//! The loop: check, lower, execute, compare, record, check again.

use cad_board::api::core::{Handle, Moves, Ops, Oracle as _, Order};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use cad_board::api::{
    assembly::{BoundingBox, InstanceId, InterfaceId},
    board::{Board, BoardError, Facts, FeatureState, Reference, Why},
    core::Hash,
    drawing::{DimensionFact, DimensionId, ExportId, Exported, ViewId},
    ledger::KernelProfile,
    select::{Datum, DatumId, RefId, Resolution, shapes_read},
    shape::{Curve, EdgeInfo, FaceInfo, Shape, Surface, Topology},
};
use cad_document::api::kernel::{NOT_EMITTED, Report as KernelReport, RunError, counts};
use cad_document::api::part::{Body, Feature};
use cad_lower::api::lower::{lower_prefix, object_name};
use cad_lower::api::report::{Frame, datum_frame, dimension_value, frame, topology, view_geometry};
use cad_vocab::api::{
    brief::{
        boxes::FromBoxes,
        concept::{Bound, Statement},
    },
    check::{Choose, Known, Oracle, Problem, ProblemKind, QueryItem, Report, Views, check_on},
    lexicon::Lexicon,
    program::Item,
};

use crate::cache::{Budget, Counted};
use crate::outcome::{
    BudgetFacts, Executor, ExportFacts, Failure, FeatureFacts, KernelFacts, LivenessFacts, Move,
    Outcome, RealisedFacts, SketchDof, Source, Status, SubstrateFacts, Verdict, VerdictFacts,
    dimensions, interfaces,
};
use crate::realise::{Kernelled, Round};
use crate::rehearse::rehearse;
use cad_document::api::kernel::Kernel;
use cad_freecad::api::Persistent;

/// Rounds of check, run and record before giving up on settling, at the
/// least: a longer history may take a round for each of its nodes.
const MAX_ROUNDS: usize = 8;

/// Build `source` in the headless kernel, writing its files under `out_dir`.
/// A part it names is read relative to the current directory; build the file
/// (`build_file`) to read them relative to it.
pub fn build(source: &str, out_dir: &Path) -> Outcome {
    build_with(source, &Persistent::new(), out_dir)
}

/// Build the design in the file at `path`, the parts it names read relative
/// to it, in the headless kernel, writing its files under `out_dir`.
#[cfg(any(test, feature = "test-fixtures"))]
pub fn build_file(path: &Path, out_dir: &Path) -> Outcome {
    build_file_with(path, &Persistent::new(), out_dir)
}

/// As `build_file`, with a given kernel.
pub fn build_file_with(path: &Path, kernel: &dyn Kernel, out_dir: &Path) -> Outcome {
    file(path, kernel, out_dir, &Budget::from_env())
}

/// As `build_file_with`, each round's facts read from the STEP the run
/// exported, by cad-inspect, not from the kernel's report (V&S "Snapshot and
/// intent"; T5.2 step 4): a round ends at the first step the board cannot
/// predict, so each such step is a round's tip and its facts the STEP's; a
/// predicted step before the tip stands on the tip's agreeing.
#[cfg(any(test, feature = "test-fixtures"))]
pub fn build_file_from_step(path: &Path, kernel: &dyn Kernel, out_dir: &Path) -> Outcome {
    file(path, kernel, out_dir, &Budget::from_env().facts_from_step())
}

/// As `build_file_with`, its runs kept on disk beside what they wrote and
/// answered from there by a later build of the same content, unless
/// `CAD_RUN_CACHE=off`: the MCP server's (cad-core-001 ruling 5), which
/// builds a design into a directory of its own across calls.
pub fn build_file_kept(path: &Path, kernel: &dyn Kernel, out_dir: &Path) -> Outcome {
    file(path, kernel, out_dir, &Budget::from_env().kept_unless_off())
}

/// As `build_file_with`, rehearsing the choice points within `budget`
/// kernel calls, whatever `CAD_REHEARSAL_BUDGET` says.
#[cfg(any(test, feature = "test-fixtures"))]
pub fn build_file_within(path: &Path, kernel: &dyn Kernel, out_dir: &Path, budget: u32) -> Outcome {
    file(path, kernel, out_dir, &Budget::new(budget))
}

fn file(path: &Path, kernel: &dyn Kernel, out_dir: &Path, budget: &Budget) -> Outcome {
    match read_design(path) {
        Ok(source) => design(&source, base_of(path), kernel, out_dir, budget, None),
        Err(o) => *o,
    }
}

/// The source of the design at `path`, or the outcome that it cannot be read.
pub(crate) fn read_design(path: &Path) -> Result<String, Box<Outcome>> {
    std::fs::read_to_string(path).map_err(|e| {
        Box::new(failed_without_a_check(vec![Failure::Read {
            path: path.display().to_string(),
            why: e.to_string(),
        }]))
    })
}

/// Where what a design at `path` names (parts, libraries, imports) is read from.
pub(crate) fn base_of(path: &Path) -> &Path {
    path.parent().unwrap_or_else(|| Path::new("."))
}

/// What a drawn design's brief rests on, asked of the design (cad-core-058;
/// ruling 6 on cad-core-057), with no kernel: the brief's own list, as
/// `scripts/check-brief.sh` gives it of the brief; and, asked a section,
/// what is drawn under it — each `realise` line whose path rests on a
/// statement resting on the section, its own line or any line above it,
/// with the states it is drawn in — the part files those instances are made
/// from, and the designs to rebuild and prove: this one, and each design
/// beside it that brings one of those part files in. `Err` with the
/// refusal where the design, in any state, does not check, or brings in no
/// brief.
pub fn brief_list(
    path: &Path,
    asking: &cad_vocab::api::brief::print::Asking,
) -> Result<String, String> {
    use cad_vocab::api::brief::print::{Asking, listed};
    let d = Designed::checked(path)?;
    let mut out = listed(d.first()?, asking)?;
    let Asking::RestsOn(section) = asking else {
        return Ok(out);
    };
    out.push_str(&d.drawn_under(section));
    Ok(out)
}

/// The delta between the V&S a drawn design's brief names and another
/// version of it, `against` (cad-core-061), with no kernel: as
/// `scripts/check-brief.sh` gives it of the brief, and under each section
/// that reads differently what is drawn under it, the part files and the
/// designs to rebuild, as `brief_list` gives them for that section. The
/// brief is the one the design brings in (`brief "<file>"`), and its V&S is
/// read from beside it. `Err` with the refusal where the design does not
/// check or brings in no brief, or where either V&S is not read.
pub fn brief_delta(path: &Path, against: &Path, in_full: bool) -> Result<String, String> {
    let d = Designed::checked(path)?;
    let first = d.first()?;
    let named = first
        .concept()
        .and_then(|c| c.vision_and_scope())
        .map(str::to_owned);
    let brief = d
        .source
        .lines()
        .find_map(|l| {
            l.trim_start()
                .strip_prefix("brief \"")
                .and_then(|r| r.split('"').next())
        })
        .map(|b| d.base.join(b));
    let named_text = match (&named, &brief) {
        (Some(v), Some(b)) => {
            let at = base_of(b).join(v);
            Some(std::fs::read_to_string(&at).map_err(|e| {
                format!(
                    "no delta\n  {}, the V&S the brief names, is not read: {e}\n",
                    at.display()
                )
            })?)
        }
        _ => None,
    };
    let against_text = std::fs::read_to_string(against)
        .map_err(|e| format!("no delta\n  {}: {e}\n", against.display()))?;
    let delta = cad_vocab::api::brief::print::delta(
        first,
        named_text.as_deref().unwrap_or(""),
        &against_text,
        &against.display().to_string(),
    )?;
    Ok(delta.printed(
        Some(&|section| (d.lines_under(section).len(), d.drawn_under(section))),
        in_full,
    ))
}

/// A drawn design checked in each of its states, with no kernel, for what
/// its brief rests on (cad-core-058, cad-core-061).
struct Designed {
    source: String,
    base: PathBuf,
    name: String,
    reports: Vec<(Option<String>, Report)>,
}

impl Designed {
    /// `Err` with the refusal where the design, in any state, does not
    /// check, or brings in no brief.
    fn checked(path: &Path) -> Result<Self, String> {
        use cad_vocab::api::brief::print::printed;
        let source = std::fs::read_to_string(path)
            .map_err(|e| format!("refused\n  {}: {e}\n", path.display()))?;
        let base = base_of(path).to_path_buf();
        let lexicon = Lexicon::base().map_err(|e| format!("refused\n  the lexicon: {e:?}\n"))?;
        let mut texts: Vec<(Option<String>, String)> = crate::variant::variants(&source)
            .into_iter()
            .map(|(n, t)| (Some(n), t))
            .collect();
        if texts.is_empty() {
            texts.push((None, source.clone()));
        }
        let reports: Vec<(Option<String>, Report)> = texts
            .into_iter()
            .map(|(n, t)| {
                let r = crate::assembly::check_design(&t, &lexicon, &base);
                (n, r)
            })
            .collect();
        let name = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let Some((_, first)) = reports.first() else {
            return Err("refused\n  nothing to check\n".to_owned());
        };
        if first.concept().is_none() {
            return Err(format!(
                "refused\n  {name} brings in no brief: rests_on and chosen are asked of a brief, or of a design that brings one in\n"
            ));
        }
        for (state, r) in &reports {
            if let Err(refused) = printed(r, None) {
                return Err(match state {
                    Some(s) => format!("{s}: {refused}"),
                    None => refused,
                });
            }
        }
        Ok(Self {
            source,
            base,
            name,
            reports,
        })
    }

    /// The first state's report, which carries the brief.
    fn first(&self) -> Result<&Report, String> {
        self.reports
            .first()
            .map(|(_, r)| r)
            .ok_or_else(|| "refused\n  nothing to check\n".to_owned())
    }

    /// Each line drawn under a section, in the order written: its number, its
    /// text, the part files it is made from and the states it is drawn in.
    fn lines_under(&self, section: &str) -> Vec<(u32, String, Vec<String>, Vec<String>)> {
        use cad_vocab::api::brief::realise::drawn_under;
        let mut drawn: Vec<(u32, String, Vec<String>, Vec<String>)> = Vec::new();
        for (state, r) in &self.reports {
            for (line, text, files) in drawn_under(r, section) {
                match drawn.iter_mut().find(|(l, ..)| *l == line) {
                    Some((_, _, _, states)) => states.extend(state.clone()),
                    None => drawn.push((line, text, files, state.clone().into_iter().collect())),
                }
            }
        }
        drawn.sort_by_key(|(l, ..)| *l);
        drawn
    }

    /// What is drawn under a section (cad-core-058): each `realise` line
    /// whose path rests on it, its own line or any line above it, with the
    /// states it is drawn in; the part files those instances are made from;
    /// and the designs to rebuild and prove: this one, and each design
    /// beside it that brings one of those part files in.
    fn drawn_under(&self, section: &str) -> String {
        let (name, base) = (&self.name, &self.base);
        let mut out = String::new();
        let drawn = self.lines_under(section);
        let every = self.reports.len();
        out.push_str(&format!("drawn under it, in {name}\n"));
        if drawn.is_empty() {
            out.push_str("  none\n");
        }
        let mut files: Vec<String> = Vec::new();
        for (line, text, made, states) in &drawn {
            let only = if states.len() < every && !states.is_empty() {
                format!(" ({} only)", states.join(", "))
            } else {
                String::new()
            };
            out.push_str(&format!("  line {line}  {text}{only}\n"));
            files.extend(made.iter().cloned());
        }
        files.sort();
        files.dedup();
        out.push_str("part files\n");
        if files.is_empty() {
            out.push_str("  none\n");
        }
        for f in &files {
            out.push_str(&format!("  {f}\n"));
        }
        // the designs to rebuild: this one, and each beside it that names one
        // of those part files
        let mut designs: Vec<String> = Vec::new();
        if let Ok(dir) = std::fs::read_dir(base) {
            for e in dir.flatten() {
                let p = e.path();
                let file = p
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                if p.extension().is_none_or(|x| x != "cad") || &file == name {
                    continue;
                }
                let text = std::fs::read_to_string(&p).unwrap_or_default();
                let names_one = text.lines().any(|l| {
                    let mut w = l.split_whitespace();
                    w.next() == Some("part")
                        && w.next()
                            .map(|q| q.trim_matches('"'))
                            .is_some_and(|q| files.iter().any(|f| f == q))
                });
                if names_one {
                    designs.push(file);
                }
            }
        }
        designs.sort();
        out.push_str("designs to rebuild\n");
        if !drawn.is_empty() {
            out.push_str(&format!("  {name}\n"));
        } else if designs.is_empty() {
            out.push_str("  none\n");
        }
        for d in designs {
            out.push_str(&format!("  {d}\n"));
        }
        out
    }
}

/// Build `source` as the design in `base`: what it names read from there.
pub(crate) fn build_in(source: &str, base: &Path, kernel: &dyn Kernel, out_dir: &Path) -> Outcome {
    design(source, base, kernel, out_dir, &Budget::from_env(), None)
}

/// As `build_in`, an options table's rows the facts of `facts`'s
/// configurations (`render`, T7.5: filled at render, cad-core-029-R4 OQ1).
pub(crate) fn build_in_with_options(
    source: &str,
    base: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
    facts: &Outcome,
) -> Outcome {
    let rows = crate::options::rows(facts);
    design(
        source,
        base,
        kernel,
        out_dir,
        &Budget::from_env(),
        Some(&rows),
    )
}

/// A design: a part, built in rounds; or an assembly (one that names parts
/// or places instances), whose parts (named by `part`, relative to `base`)
/// are each built as their own design first.
fn design(
    source: &str,
    base: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
    budget: &Budget,
    facts: Option<&[[String; 4]]>,
) -> Outcome {
    // a design of alternatives (`variant`, T7.2): each built as a design of
    // its own, into a directory of its own; the outcome is the first's, each
    // under its name beside it, the status the worst of them
    let alternatives = crate::variant::variants(source);
    // an options table's rows: a configuration each, its facts as `render`
    // gives them, else its name alone
    let names: Vec<String> = alternatives.iter().map(|(n, _)| n.clone()).collect();
    let rows = crate::options::for_names(&names, facts);
    if !alternatives.is_empty() {
        let mut built: Vec<(String, Outcome)> = alternatives
            .iter()
            .map(|(name, src)| {
                let dir = out_dir.join(format!("variant-{name}"));
                // each variant is its own build, with its own budget
                budget.begin_variant();
                (
                    name.clone(),
                    alternative(src, base, kernel, &dir, budget, &rows, Some(name)),
                )
            })
            .collect();
        let worst = built
            .iter()
            .map(|(_, o)| o.status)
            .max_by_key(|s| match s {
                Status::Built => 0,
                Status::Partial => 1,
                Status::Breached => 2,
                Status::Failed => 3,
            })
            .unwrap_or(Status::Failed);
        let Some((_, first)) = built.first().cloned() else {
            return failed_without_a_check(Vec::new());
        };
        let mut o = first;
        o.status = worst;
        // a variant after the first that failed says so in the outcome's own
        o.failures.extend(
            built
                .iter()
                .skip(1)
                .filter(|(_, v)| !v.failures.is_empty())
                .map(|(name, v)| Failure::Part {
                    name: format!("variant {name}"),
                    file: String::new(),
                    why: "its own build failed".to_owned(),
                    failures: v.failures.clone(),
                }),
        );
        o.variants = std::mem::take(&mut built);
        // the design's kernel calls, every variant's, beside each one's own
        o.budget.total = budget.total();
        brief_verdicts(&mut o);
        return o;
    }
    let mut o = alternative(source, base, kernel, out_dir, budget, &rows, None);
    brief_verdicts(&mut o);
    o
}

/// Figures are held against a brief's bounds at 1e-3 mm (ruling 8 on
/// cad-core-044), the board's length tolerance: a figure at its bound is met.
const BRIEF_TOL: f64 = 1e-3;

/// The design's brief judged (T8.10; rulings 5 to 8 on cad-core-044): each
/// statement in the state its `:when` names, else in every state the
/// design draws (a design that draws none is its one state). A state not
/// drawn is not yet testable and an open question on the design, not an
/// error. A limit not met leaves the parts built and sets the design's
/// status to `Breached`, which is not read as success.
fn brief_verdicts(o: &mut Outcome) {
    let states: Vec<(Option<String>, Vec<Statement>, Outcome)> = if o.variants.is_empty() {
        vec![(None, o.statements.clone(), o.clone())]
    } else {
        o.variants
            .iter()
            .map(|(n, v)| (Some(n.clone()), v.statements.clone(), v.clone()))
            .collect()
    };
    let Some((_, first, _)) = states.first() else {
        return;
    };
    let drawn: Vec<String> = states.iter().filter_map(|(n, _, _)| n.clone()).collect();
    let mut verdicts = Vec::new();
    let mut queries = Vec::new();
    for (i, s) in first.iter().enumerate() {
        match s.when() {
            Some(when) => match states.iter().find(|(n, _, _)| n.as_deref() == Some(when)) {
                Some((name, own, v)) => {
                    verdicts.push(verdict(own.get(i).unwrap_or(s), name.clone(), v));
                }
                None => {
                    let drawn_list = if drawn.is_empty() {
                        "the design draws no states".to_owned()
                    } else {
                        format!("the design draws {}", drawn.join(", "))
                    };
                    let why = format!("no state `{when}` is drawn: {drawn_list}");
                    verdicts.push(VerdictFacts {
                        statement: s.text().to_owned(),
                        state: Some(when.to_owned()),
                        verdict: Verdict::NotYetTestable,
                        figure: None,
                        bound: s.bound().and_then(|(_, b)| b),
                        by: None,
                        reason: Some(why),
                    });
                    queries.push(QueryItem {
                        node: "brief".to_owned(),
                        missing: format!(
                            "the state `{when}` the brief's `{}` names ({drawn_list})",
                            s.text()
                        ),
                        kind: "state",
                        blocks: vec![s.text().to_owned()],
                        fills: vec![format!("variant :as {when}")],
                        holds_while: Vec::new(),
                        loc: s.loc(),
                    });
                }
            },
            None => {
                for (name, own, v) in &states {
                    verdicts.push(verdict(own.get(i).unwrap_or(s), name.clone(), v));
                }
            }
        }
    }
    // what the design realises of its brief, state by state (cad-core-058)
    let mut realised = Vec::new();
    for (name, _, v) in &states {
        let Some(j) = &v.judged else {
            continue;
        };
        for (statement, from_boxes, reason) in j.verdicts() {
            verdicts.push(realise_verdict(statement, name.clone(), from_boxes, reason));
        }
        let (frame, from) = match j.frame() {
            Ok(t) => (Some(t), format!("from {}", j.root())),
            Err(why) => (None, why.to_owned()),
        };
        realised.push(RealisedFacts {
            state: name.clone(),
            frame,
            from,
            draws: j.draws().to_vec(),
            not_drawn: j.not_drawn().to_vec(),
            unanswered: j.unanswered().to_vec(),
        });
    }
    o.realised = realised;
    if verdicts.iter().any(|v| v.verdict == Verdict::NotMet) && o.status != Status::Failed {
        o.status = Status::Breached;
    }
    o.queries.extend(queries);
    o.brief = verdicts;
}

/// A realised instance's verdict in one state (cad-core-058): inside its
/// box at its place, met; outside, not met by how far, and where; or not
/// yet testable, why. Not met is breached, as a limit's is.
fn realise_verdict(
    statement: &str,
    state: Option<String>,
    judged: &FromBoxes,
    reason: &Option<String>,
) -> VerdictFacts {
    let mut out = VerdictFacts {
        statement: statement.to_owned(),
        state,
        verdict: Verdict::NotYetTestable,
        figure: None,
        bound: None,
        by: None,
        reason: reason.clone(),
    };
    match judged {
        FromBoxes::Met(_) => out.verdict = Verdict::Met,
        FromBoxes::NotMet { by, .. } => {
            out.verdict = Verdict::NotMet;
            out.by = Some(*by);
        }
        FromBoxes::NotYetTestable(why) => out.reason = Some(why.clone()),
        // the reason is the choice's, as the judgement gives it
        FromBoxes::SetAside => out.verdict = Verdict::NotMet,
        // a limit's verdict only, never a realised instance's; read as met
        // with what is not yet in as its reason, never as a fault
        FromBoxes::MetSoFar { not_yet_in, .. } => {
            out.verdict = Verdict::Met;
            out.reason = Some(format!("so far; not yet in: {}", not_yet_in.join(", ")));
        }
    }
    out
}

/// One statement judged in one state: the whole's extent along its axis, a
/// fold over every instance's box (a placeholder's its envelope), or square
/// between two realised instances' faces (cad-core-058), held against its
/// bound.
fn verdict(s: &Statement, state: Option<String>, v: &Outcome) -> VerdictFacts {
    let bound = s.bound();
    let mut out = VerdictFacts {
        statement: s.text().to_owned(),
        state,
        verdict: Verdict::NotYetTestable,
        figure: None,
        bound: bound.and_then(|(_, b)| b),
        by: None,
        reason: None,
    };
    let not_yet = |mut judged: VerdictFacts, why: String| {
        judged.reason = Some(why);
        judged
    };
    let mut boxes: Vec<(&str, [f64; 3], [f64; 3])> = Vec::new();
    for i in &v.instances {
        let Some(b) = i.bbox else {
            return not_yet(
                out,
                format!("`{}` has no box (Law 12: never a guess)", i.name),
            );
        };
        boxes.push((i.name.as_str(), b.min, b.max));
    }
    let figure = match s.measure(&boxes) {
        Ok(f) => f,
        Err(why) => return not_yet(out, why),
    };
    out.figure = Some(figure);
    let (over, short) = match bound {
        // a definition: measured
        None => (None, None),
        Some((_, None)) => return not_yet(out, "its bound is not yet given (`? mm`)".to_owned()),
        Some((Bound::AtMost, Some(b))) => (Some(figure - b), None),
        Some((Bound::AtLeast, Some(b))) => (None, Some(b - figure)),
    };
    match over.or(short) {
        Some(by) if by > BRIEF_TOL => {
            out.verdict = Verdict::NotMet;
            out.by = Some(by);
        }
        Some(_) | None => out.verdict = Verdict::Met,
    }
    out
}

/// A design with no alternatives, or one variant of a design of them: its
/// text holds its own `variant` lines, which the checker reads, and is not
/// split again.
fn alternative(
    source: &str,
    base: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
    budget: &Budget,
    options: &[[String; 4]],
    state: Option<&str>,
) -> Outcome {
    let lexicon = match Lexicon::base() {
        Ok(l) => l,
        Err(e) => return failed_without_a_check(vec![Failure::Lexicon(format!("{e:?}"))]),
    };
    let started = std::time::Instant::now();
    let on = |l| {
        check_on(
            kernel.profile(),
            source,
            l,
            &Known::new(),
            None,
            &Choose::new(),
        )
    };
    let mut first = on(&lexicon);
    // the libraries it names, read beside it, in scope from where it names them
    let lexicon = match crate::library::with_libraries(&first, base) {
        Some(l) => {
            first = on(&l);
            l
        }
        None => lexicon,
    };
    // the brief it brings in, checked against it: judged once every state is built
    let statements = first.brief().to_vec();
    // an assembly names parts made in files of their own, or places instances
    let mut o = if first.part_files().is_empty() && first.board().iter::<InstanceId>().is_empty() {
        rehearse(source, &first, &lexicon, None, kernel, out_dir, budget)
    } else {
        crate::assembly::build(
            source,
            &first,
            &lexicon,
            base,
            kernel,
            out_dir,
            crate::options::Within { budget, options },
        )
    };
    // every build reports its kernel calls; past its budget it fails so
    // (rehearsal names the choice point it was at)
    let (used, limit) = budget.used();
    let (shared, repeated) = budget.served();
    o.budget = BudgetFacts {
        used,
        limit,
        shared,
        repeated,
        kept: budget.kept(),
        total: used,
    };
    // the liveness ledger: its own, and an assembly's parts' (put there by
    // the assembly's build), with the whole build's kernel calls and time
    let parts = std::mem::take(&mut o.liveness);
    let mut liveness = LivenessFacts::of(&o.board, &o.settled);
    liveness.resolved = liveness.resolved.saturating_add(parts.resolved);
    liveness.ambiguous = liveness.ambiguous.saturating_add(parts.ambiguous);
    liveness.lost = liveness.lost.saturating_add(parts.lost);
    liveness.pending = liveness.pending.saturating_add(parts.pending);
    liveness.needs_rehearsal.extend(parts.needs_rehearsal);
    liveness.kernel_calls = used;
    liveness.wall_clock_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    o.liveness = liveness;
    o.statements = statements;
    // what the design realises of its brief, held against the brief's
    // boxes in this state, from the instances' boxes as built (cad-core-058)
    let boxes: Vec<(&str, [f64; 3], [f64; 3])> = o
        .instances
        .iter()
        .filter_map(|i| i.bbox.map(|b| (i.name.as_str(), b.min, b.max)))
        .collect();
    o.judged = cad_vocab::api::brief::realise::judged(&first, state, &boxes);
    if budget.exceeded()
        && !o
            .failures
            .iter()
            .any(|f| matches!(f, Failure::RehearsalBudget { .. }))
    {
        o.status = Status::Failed;
        o.failures = vec![Failure::RehearsalBudget {
            choice: String::new(),
            used,
            limit,
        }];
    }
    o
}

pub(crate) fn legal_moves(board: &Board) -> Vec<Move> {
    let end = board.cursors().last().unwrap_or_else(|| board.start());
    board
        .legal_moves(end)
        .into_iter()
        .map(|(word, deps)| Move {
            word,
            depends_on: deps
                .into_iter()
                .filter_map(|d| board.label(d).map(str::to_owned))
                .collect(),
        })
        .collect()
}

/// An outcome with no kernel facts: a failure at some stage.
pub(crate) fn failed(rep: Report, failures: Vec<Failure>, rounds: usize) -> Outcome {
    Outcome {
        status: Status::Failed,
        failures,
        legal_moves: legal_moves(rep.board()),
        interfaces: interfaces(rep.board()),
        queries: rep.queries().to_vec(),
        problems: rep.problems().to_vec(),
        features: Vec::new(),
        kernel: None,
        density: rep.density(),
        unpredicted: rep.unpredicted(),
        settled: rep.settled().to_vec(),
        errored: rep.errored().to_vec(),
        dimensions: dimensions(rep.board()),
        exports: Vec::new(),
        board: rep.into_board(),
        dof: Vec::new(),
        rounds,
        rendered: None,
        topology: None,
        instances: Vec::new(),
        assembly: None,
        rehearsal: None,
        budget: BudgetFacts::default(),
        parts: Vec::new(),
        part_features: Vec::new(),
        candidates: Vec::new(),
        liveness: LivenessFacts::default(),
        variants: Vec::new(),
        statements: Vec::new(),
        brief: Vec::new(),
        judged: None,
        realised: Vec::new(),
        not_emitted: Vec::new(),
    }
}

/// An outcome with the candidates of every reference still Ambiguous, in
/// the shapes and views the kernel reported (V&S Selection, layer 3).
fn with_candidates(
    mut o: Outcome,
    shapes: Option<&Topology>,
    views: &cad_vocab::api::check::Views,
) -> Outcome {
    if let Some(t) = shapes {
        o.candidates = crate::candidates::candidates(&o.board, t, views);
    }
    o
}

/// A failure before any source was checked.
pub(crate) fn failed_without_a_check(failures: Vec<Failure>) -> Outcome {
    Outcome {
        status: Status::Failed,
        failures,
        problems: Vec::new(),
        board: Board::new(),
        features: Vec::new(),
        kernel: None,
        density: None,
        unpredicted: 0,
        settled: Vec::new(),
        errored: Vec::new(),
        dof: Vec::new(),
        legal_moves: Vec::new(),
        interfaces: Vec::new(),
        queries: Vec::new(),
        dimensions: Vec::new(),
        exports: Vec::new(),
        rounds: 0,
        rendered: None,
        topology: None,
        instances: Vec::new(),
        assembly: None,
        rehearsal: None,
        budget: BudgetFacts::default(),
        parts: Vec::new(),
        part_features: Vec::new(),
        candidates: Vec::new(),
        liveness: LivenessFacts::default(),
        variants: Vec::new(),
        statements: Vec::new(),
        brief: Vec::new(),
        judged: None,
        realised: Vec::new(),
        not_emitted: Vec::new(),
    }
}

/// The centre of a body's volume from its solids' `volume:x,y,z`, joined by
/// `;`: the volume-weighted mean (a compound has no centre of its own, and
/// the script decides nothing, Law 3).
fn centre_of(solids: &str) -> Option<[f64; 3]> {
    let each: Vec<(f64, [f64; 3])> = solids
        .split(';')
        .filter_map(|s| {
            let (v, c) = s.split_once(':')?;
            let c: Vec<f64> = c.split(',').filter_map(|x| x.parse().ok()).collect();
            match c.as_slice() {
                [x, y, z] => Some((v.parse().ok()?, [*x, *y, *z])),
                _ => None,
            }
        })
        .collect();
    let total: f64 = each.iter().map(|(v, _)| v).sum();
    if each.is_empty() || total <= 0.0 {
        return None;
    }
    let at = |i: usize| {
        each.iter()
            .map(|(v, c)| v * c.get(i).copied().unwrap_or(0.0))
            .sum::<f64>()
            / total
    };
    Some([at(0), at(1), at(2)])
}

fn kernel_facts(r: &KernelReport) -> Option<KernelFacts> {
    let bbox: Vec<f64> = r
        .get("body.bbox")?
        .split(',')
        .filter_map(|x| x.parse().ok())
        .collect();
    Some(KernelFacts {
        valid: r.get("body.valid")? == "True",
        solids: r.get("body.solids")?.parse().ok()?,
        volume: r.get("body.volume")?.parse().ok()?,
        centre: r.get("body.coms").and_then(|c| centre_of(c)),
        bbox: [*bbox.first()?, *bbox.get(1)?, *bbox.get(2)?],
        bounds: r.get("body.bounds").and_then(|b| bounds(b)),
        version: r.get("kernel.version").cloned(),
        worker: r.get("kernel.worker").cloned().unwrap_or_default(),
        worker_pid: r.get("kernel.worker_pid").and_then(|p| p.parse().ok()),
        worker_starts: r.get("kernel.worker_starts").and_then(|p| p.parse().ok()),
        stderr: r.get("kernel.stderr").cloned().unwrap_or_default(),
        substrate: substrate_facts(r),
    })
}

/// A box as the kernel reports one: its least corner, then its greatest.
pub(crate) fn bounds(text: &str) -> Option<BoundingBox> {
    let v: Vec<f64> = text.split(',').filter_map(|x| x.parse().ok()).collect();
    match v.as_slice() {
        [a, b, c, d, e, f] => Some(BoundingBox {
            min: [*a, *b, *c],
            max: [*d, *e, *f],
        }),
        _ => None,
    }
}

/// The substrate a run stood on, from its report's header.
pub(crate) fn substrate_facts(r: &KernelReport) -> Option<SubstrateFacts> {
    r.get("substrate.kernel").map(|kernel| SubstrateFacts {
        kernel: kernel.clone(),
        revision: r.get("substrate.revision").cloned().unwrap_or_default(),
        occt: r.get("substrate.occt").cloned().unwrap_or_default(),
        set_hash: r.get("substrate.set_hash").cloned().unwrap_or_default(),
        schema: r.get("substrate.schema").cloned().unwrap_or_default(),
        pinned: r.get("substrate.pinned").cloned().unwrap_or_default(),
        drift: listed(r.get("substrate.drift")),
        chain_drift: listed(r.get("substrate.chain_drift")),
    })
}

/// A `; `-joined list in the kernel's report.
fn listed(joined: Option<&String>) -> Vec<String> {
    joined
        .filter(|d| !d.is_empty())
        .map(|d| d.split("; ").map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Each sketch's ledger DoF beside the solver's, which the kernel reports.
fn sketch_dofs(rep: &Report, body: &Body, r: &KernelReport) -> Vec<SketchDof> {
    let labels = rep.program().items().iter().filter_map(|i| match i {
        Item::Sketch(s) => Some(s.label()),
        Item::Feature(_) => None,
    });
    labels
        .zip(&body.sketches)
        .filter_map(|(label, s)| {
            let ledger = rep
                .board()
                .sketch_dof(rep.board().find(label)?)?
                .remaining();
            Some(SketchDof {
                label: label.to_owned(),
                ledger,
                solver: r
                    .get(&format!("sketch.{}.dof", s.name))
                    .and_then(|v| v.parse().ok()),
            })
        })
        .collect()
}

/// The failures in the kernel's health report for the body just run; each
/// feature is held to the solids the board predicts it makes (one, but for
/// a fuse of two apart: two, T4.3), the body to its tip's.
fn health(body: &Body, r: &KernelReport, predicted: &BTreeMap<String, u32>) -> Vec<Failure> {
    let solids_of = |name: &str| predicted.get(name).copied().unwrap_or(1).to_string();
    let mut out = Vec::new();
    for s in &body.sketches {
        let solve = r
            .get(&format!("sketch.{}.solve", s.name))
            .cloned()
            .unwrap_or_default();
        let fully = r
            .get(&format!("sketch.{}.fully_constrained", s.name))
            .cloned()
            .unwrap_or_default();
        if solve != "0" || fully != "True" {
            out.push(Failure::Sketch {
                label: s.name.clone(),
                solve,
                fully_constrained: fully,
            });
        }
    }
    // every sketch and datum is where the board put it
    let placed = body
        .sketches
        .iter()
        .map(|s| (&s.name, &s.frame, frame(r, &s.name)))
        .chain(
            body.datums
                .iter()
                .map(|d| (&d.name, &d.placement, datum_frame(r, &d.name))),
        );
    for (name, want, found) in placed {
        let Some(found) = found else {
            continue;
        };
        let expected = Frame {
            origin: want.origin,
            x: want.x,
            y: want.y,
        };
        let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(p, q)| (p - q).abs() <= 1e-6);
        if !(near(found.origin, expected.origin)
            && near(found.x, expected.x)
            && near(found.y, expected.y))
        {
            out.push(Failure::Frame {
                label: name.clone(),
                expected: format!("{expected:?}"),
                found: format!("{found:?}"),
            });
        }
    }
    for f in &body.features {
        let name = f.name();
        let state = r
            .get(&format!("feature.{name}.state"))
            .cloned()
            .unwrap_or_default();
        if state != "ok" {
            out.push(Failure::Feature {
                label: name.to_owned(),
                state,
            });
        }
    }
    let d = &body.drawing;
    let drawn = d
        .pages
        .iter()
        .map(|p| &p.name)
        .chain(d.groups.iter().map(|g| &g.name))
        .chain(d.views.iter().map(|v| &v.name))
        .chain(d.dims.iter().map(|m| &m.name))
        .chain(d.marks.iter().map(|m| &m.name));
    for name in drawn {
        let state = r
            .get(&format!("drawing.{name}.state"))
            .cloned()
            .unwrap_or_default();
        // a kernel with no drawing office says so: a fact, never a failure
        if state != "ok" && state != NOT_EMITTED {
            out.push(Failure::Drawing {
                label: name.clone(),
                state,
            });
        }
    }
    if !d.marks.iter().any(|m| {
        r.get(&format!("drawing.{}.state", m.name))
            .is_some_and(|s| s == NOT_EMITTED)
    }) {
        out.extend(marks_read_back(d, r));
    }
    // each feature's own shape, read after the recompute (Law 6): the first
    // that is not one valid solid is where the body went wrong
    let first_invalid = body.features.iter().map(Feature::name).find_map(|name| {
        let valid = r.get(&format!("feature.{name}.valid"))?.clone();
        let solids = r.get(&format!("feature.{name}.solids"))?.clone();
        (valid != "True" || solids != solids_of(name)).then(|| (name.to_owned(), valid, solids))
    });
    let body_valid = r.get("body.valid").cloned().unwrap_or_default();
    let body_solids = r.get("body.solids").cloned().unwrap_or_default();
    let tip = body.features.last().map(Feature::name).unwrap_or_default();
    match first_invalid {
        Some((at, valid, solids)) => out.push(Failure::Body {
            valid,
            solids,
            at: Some(at),
        }),
        None if body_valid != "True" || body_solids != solids_of(tip) => out.push(Failure::Body {
            valid: body_valid,
            solids: body_solids,
            at: None,
        }),
        None => {}
    }
    out
}

/// The solids a STEP holds where it holds more than the B-rep the kernel reported:
/// Fusion joins a boss that touches the body along an edge only (a pad on a hole's
/// mouth) into one body its API calls one lump, and writes it as two solids. The
/// STEP is the witness; OCCT reports the two as a `Failure::Body` (T5.5 R4 box 3).
fn step_solids_over(file: &Path, reported: u32) -> Option<u32> {
    let text = std::fs::read_to_string(file).ok()?;
    let i = cad_inspect::api::inspect(&text).ok()?;
    (i.counts.solids > reported).then_some(i.counts.solids)
}

/// How near a step's volume on the B-rep is to its STEP's, in mm³.
const STEP_VOLUME_TOL: f64 = 1e-3;

/// A step's B-rep counts and volume against the STEP the kernel wrote of it,
/// read by cad-inspect: the same solid, the difference only the seams a profile
/// without them leaves out of the B-rep and the STEP writes (profile rows,
/// cad-core-034-R3). A volume cad-inspect cannot compute (a bulging face) is not
/// compared.
fn step_agrees(
    file: &Path,
    brep: Facts,
    profile: KernelProfile,
    report: &KernelReport,
    name: &str,
    shape: impl FnOnce() -> Shape,
) -> Result<(), String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let i = cad_inspect::api::inspect(&text).map_err(|e| e.to_string())?;
    let c = i.counts;
    let seams = match profile {
        KernelProfile::Occt => 0,
        KernelProfile::Unseamed => i.seams,
    };
    let e = brep.euler;
    // a seam that ends inside an edge splits it there in the STEP, a vertex and an
    // edge more that the B-rep has not (measured on Fusion 2706.1.17, cad-core-035-R12);
    // V − E is unmoved, so the genus is. Read from the geometry (cad-core-036): each
    // STEP vertex the B-rep lacks must be a seam's end and lie inside a B-rep edge
    let splits = match profile {
        KernelProfile::Occt => 0,
        KernelProfile::Unseamed if c.vertices == e.vertices => 0,
        KernelProfile::Unseamed => split_edges(&i, &shape())?,
    };
    let same = c.vertices == e.vertices.saturating_add(splits)
        && c.faces == e.faces
        && c.shells == e.shells
        && c.solids == brep.solids
        && c.genus == Some(e.genus)
        && c.edges == e.edges.saturating_add(seams).saturating_add(splits)
        && c.loops.saturating_add(seams) == e.loops;
    if !same {
        return Err(format!("B-rep {brep:?}, STEP {c:?} with {seams} seams"));
    }
    let reported: Option<f64> = report
        .get(&format!("feature.{name}.volume"))
        .and_then(|v| v.parse().ok());
    if let (Some(v), Some(s)) = (reported, i.volume)
        && (v - s).abs() > STEP_VOLUME_TOL
    {
        return Err(format!("volume: B-rep {v}, STEP {s}"));
    }
    Ok(())
}

/// How near two points are to be one, in mm.
const POINT_TOL: f64 = 1e-6;

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= POINT_TOL)
}

/// Whether `p` lies strictly inside the edge's curve, clear of its ends.
fn inside(p: [f64; 3], curve: &Curve) -> bool {
    let d = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    match curve {
        Curve::Line { from, to } => {
            let (u, v) = (d(*to, *from), d(p, *from));
            let len2 = dot(u, u);
            let t = if len2 > 0.0 {
                dot(u, v) / len2
            } else {
                return false;
            };
            let off = d(v, [u[0] * t, u[1] * t, u[2] * t]);
            dot(off, off).sqrt() <= POINT_TOL
                && t > 0.0
                && t < 1.0
                && !near(p, *from)
                && !near(p, *to)
        }
        Curve::Circle {
            centre,
            axis,
            radius,
        } => {
            let v = d(p, *centre);
            let n = dot(*axis, *axis).sqrt();
            n > 0.0
                && (dot(v, *axis) / n).abs() <= POINT_TOL
                && (dot(v, v).sqrt() - radius).abs() <= POINT_TOL
        }
        Curve::Other => false,
    }
}

/// Whether `p`, on the circle of `edge`, lies within its arc and clear of its
/// ends: the arc runs counter-clockwise about the circle's axis from its start
/// to its end (ShapeManager's), and a closed edge, its two ends one vertex, is
/// the whole circle but for that vertex.
fn within_arc(p: [f64; 3], edge: &EdgeInfo) -> bool {
    let Curve::Circle { centre, axis, .. } = &edge.curve else {
        return false;
    };
    let [a, b] = edge.ends;
    if near(p, a) || near(p, b) {
        return false;
    }
    if near(a, b) {
        return true;
    }
    let d = |x: [f64; 3], y: [f64; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let cross = |x: [f64; 3], y: [f64; 3]| {
        [
            x[1] * y[2] - x[2] * y[1],
            x[2] * y[0] - x[0] * y[2],
            x[0] * y[1] - x[1] * y[0],
        ]
    };
    let n = dot(*axis, *axis).sqrt();
    if n <= 0.0 {
        return false;
    }
    let unit = [axis[0] / n, axis[1] / n, axis[2] / n];
    let u = d(a, *centre);
    // counter-clockwise angle from the start, in [0, tau)
    let angle = |x: [f64; 3]| {
        let w = d(x, *centre);
        let t = dot(unit, cross(u, w)).atan2(dot(u, w));
        if t < 0.0 {
            t + std::f64::consts::TAU
        } else {
            t
        }
    };
    angle(p) < angle(b)
}

/// Whether `p` lies on the surface (an `Other` surface is not read).
fn on_surface(p: [f64; 3], s: &Surface) -> bool {
    let d = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    // the distance from the axis line through `point`, and how far along it
    let about = |axis: [f64; 3], point: [f64; 3]| {
        let n = dot(axis, axis).sqrt();
        let v = d(p, point);
        let t = if n > 0.0 { dot(v, axis) / n } else { 0.0 };
        (n > 0.0).then(|| ((dot(v, v) - t * t).max(0.0).sqrt(), t))
    };
    match s {
        Surface::Plane { normal, offset } => {
            let n = dot(*normal, *normal).sqrt();
            n > 0.0 && (dot(*normal, p) / n - offset / n).abs() <= POINT_TOL
        }
        Surface::Cylinder {
            axis,
            radius,
            point,
        } => about(*axis, *point).is_some_and(|(r, _)| (r - radius).abs() <= POINT_TOL),
        Surface::Cone {
            axis,
            radius,
            point,
            half_angle,
        } => about(*axis, *point)
            .is_some_and(|(r, t)| (r - (radius + t * half_angle.tan())).abs() <= POINT_TOL),
        Surface::Other => false,
    }
}

/// Whether `p` lies within the box the face fills, where it is known.
fn within_face(p: [f64; 3], f: &FaceInfo) -> bool {
    f.bounds.is_none_or(|[lo, hi]| {
        (0..3).all(|k| {
            let (a, b) = (p.get(k), lo.get(k).zip(hi.get(k)));
            a.zip(b)
                .is_some_and(|(a, (l, h))| *a >= l - 1e-4 && *a <= h + 1e-4)
        })
    })
}

/// Whether `p` lies on the edge strictly between its ends. An edge whose curve is
/// not a line or a circle is the intersection of the two surfaces it bounds
/// (a cross-bore's saddle): `p` is on it if it is on both, within both faces,
/// and not at an end. Tested per edge, never counted (cad-core-036-R3 ruling 2).
fn splits(p: [f64; 3], edge: &EdgeInfo, shape: &Shape) -> bool {
    match edge.curve {
        Curve::Circle { .. } => inside(p, &edge.curve) && within_arc(p, edge),
        Curve::Line { .. } => inside(p, &edge.curve),
        Curve::Other => {
            let faces: Vec<&FaceInfo> = edge
                .faces
                .iter()
                .filter_map(|n| shape.faces.iter().find(|f| &f.name == n))
                .collect();
            faces.len() == 2
                && !near(p, edge.ends[0])
                && !near(p, edge.ends[1])
                && faces
                    .iter()
                    .all(|f| on_surface(p, &f.surface) && within_face(p, f))
        }
    }
}

/// Whether `p` is on the circle of `curve`.
fn on_circle(p: [f64; 3], curve: &Curve) -> bool {
    matches!(curve, Curve::Circle { .. }) && inside(p, curve)
}

/// How a STEP stands to the B-rep it was written of, at the vertices (cad-core-036):
/// a vertex the STEP has and the B-rep lacks must be where a seam ends, and is
/// either the B-rep's own vertex of a round edge moved to the seam (a closed edge's
/// vertex sits where its seam starts, and the STEP writer seams it elsewhere:
/// the pair is on one circle of the B-rep), or a vertex that splits a B-rep edge
/// there, which the B-rep does not have. The splits are returned; a vertex of
/// either that is none of these is a contradiction, named.
fn split_edges(i: &cad_inspect::api::InspectFacts, shape: &Shape) -> Result<u32, String> {
    let lacking: Vec<[f64; 3]> = i
        .vertices
        .iter()
        .copied()
        .filter(|p| !shape.vertices.iter().any(|v| near(v.point, *p)))
        .collect();
    if let Some(p) = lacking
        .iter()
        .find(|p| !i.seam_ends.iter().any(|s| near(*s, **p)))
    {
        return Err(format!(
            "STEP vertex {p:?} is neither the B-rep's nor a seam's end"
        ));
    }
    let mut unplaced = lacking;
    // the B-rep's vertices the STEP does not have: each moved to a seam end on its circle
    for q in shape
        .vertices
        .iter()
        .map(|v| v.point)
        .filter(|q| !i.vertices.iter().any(|p| near(*p, *q)))
    {
        let moved = unplaced.iter().position(|p| {
            shape
                .edges
                .iter()
                .any(|e| on_circle(*p, &e.curve) && on_circle(q, &e.curve))
        });
        match moved {
            Some(at) => {
                unplaced.swap_remove(at);
            }
            None => {
                return Err(format!(
                    "B-rep vertex {q:?} is in the STEP neither where it is nor moved along its circle to a seam's end"
                ));
            }
        }
    }
    for p in &unplaced {
        if !shape.edges.iter().any(|e| splits(*p, e, shape)) {
            return Err(format!(
                "STEP vertex {p:?} ends a seam inside no edge of the B-rep"
            ));
        }
    }
    u32::try_from(unplaced.len()).map_err(|e| e.to_string())
}

/// Write out the sheets the board asks for, and say what each came to. DXF
/// was written by the headless run; SVG and PDF are drawn by the GUI's
/// renderer from the document that run saved, where the kernel `draws`.
pub(crate) fn write_exports(
    render: &dyn Fn() -> Result<KernelReport, RunError>,
    draws: bool,
    drafts: bool,
    out_dir: &Path,
    board: &Board,
) -> Result<Vec<ExportFacts>, Failure> {
    let asked: Vec<_> = board
        .iter::<ExportId>()
        .into_iter()
        .filter_map(|e| board.get(e))
        .filter(|e| draws || !e.format().needs_gui())
        .filter(|e| drafts || !matches!(e.of(), Exported::Sheet(_)))
        .collect();
    if asked.iter().any(|e| e.format().needs_gui())
        && let Err(why) = render()
    {
        let first = asked.iter().find(|e| e.format().needs_gui());
        return Err(Failure::Export {
            path: first.map(|e| e.path().to_owned()).unwrap_or_default(),
            executor: Executor::Gui,
            detail: why.to_string(),
        });
    }
    let mut out = Vec::with_capacity(asked.len());
    for e in asked {
        let executor = if e.format().needs_gui() {
            Executor::Gui
        } else {
            Executor::Headless
        };
        let written = e.written(board.kernel_profile());
        let bytes = std::fs::metadata(out_dir.join(&written))
            .map(|m| m.len())
            .unwrap_or(0);
        if bytes == 0 {
            return Err(Failure::Export {
                path: written,
                executor,
                detail: "no file was written".to_owned(),
            });
        }
        out.push(ExportFacts {
            of: match e.of() {
                Exported::Sheet(s) => board.get(s).map(|s| s.name().to_owned()),
                Exported::Solid(n) => board.label(n).map(str::to_owned),
            }
            .unwrap_or_default(),
            format: e.format().name(),
            path: written,
            executor,
            bytes,
        });
    }
    Ok(out)
}

pub(crate) fn is_gap_refusal(p: &Problem) -> bool {
    matches!(
        p.kind,
        ProblemKind::Illegal {
            why: Why::Unpredicted(_),
            ..
        }
    )
}

/// A check rule's refusal of a value as written (REG-B1, T5.1): at a
/// choice point it refutes the alternative that gives it, in its fork.
pub(crate) fn is_value_refusal(p: &Problem) -> bool {
    matches!(p.kind, ProblemKind::FilletAcrossWall { .. })
}

/// The class and conditions of the step `label` as the board and the
/// program hold them (cad-core-004 ruling 5).
fn step_record(
    board: &cad_board::api::board::Board,
    program: &cad_vocab::api::program::Program,
    label: &str,
) -> crate::outcome::StepRecord {
    use cad_board::api::kinds::FeatureKind;
    let feature = program.items().iter().find_map(|i| match i {
        Item::Feature(f) if f.label() == label => Some(f),
        Item::Feature(_) | Item::Sketch(_) => None,
    });
    let sketch = feature.and_then(|f| {
        program.items().iter().find_map(|i| match i {
            Item::Sketch(s) if s.label() == f.profile() => Some(s),
            Item::Sketch(_) | Item::Feature(_) => None,
        })
    });
    let profile = sketch.and_then(|s| board.find(s.label())).map_or_else(
        || "-".to_owned(),
        |id| {
            let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
            for e in board.elements(id) {
                let k = format!("{:?}", e.kind()).to_lowercase();
                let n = kinds.entry(k).or_insert(0);
                *n = n.saturating_add(1);
            }
            let each: Vec<String> = kinds
                .into_iter()
                .map(|(k, n)| if n > 1 { format!("{n} {k}") } else { k })
                .collect();
            if each.is_empty() {
                "empty".to_owned()
            } else {
                each.join(" ")
            }
        },
    );
    // the selector words of a reference, not the feature they start from
    let words = |r: cad_board::api::select::RefId| {
        let all = board.describe_ref(r);
        all.split_once(' ')
            .map_or_else(|| all.clone(), |(_, w)| w.to_owned())
    };
    let extent = feature.map_or_else(
        || "-".to_owned(),
        |f| match f.kind() {
            FeatureKind::Pocket if f.length().is_some() => "to-depth".to_owned(),
            FeatureKind::Pocket => "through".to_owned(),
            // a dress-up's edges as its selector names them
            FeatureKind::Fillet | FeatureKind::Chamfer => f
                .edges()
                .map_or_else(|| "edges".to_owned(), |e| format!("edges {}", words(e))),
            FeatureKind::Pattern => {
                match f.pattern().map(cad_vocab::api::program::PatternItem::kind) {
                    Some(cad_vocab::api::program::PatternKind::Linear { .. }) => "linear",
                    Some(cad_vocab::api::program::PatternKind::Polar) => "polar",
                    None => "-",
                }
                .to_owned()
            }
            FeatureKind::Pad
            | FeatureKind::Revolve
            | FeatureKind::Groove
            | FeatureKind::Loft
            | FeatureKind::Sweep
            | FeatureKind::Hole
            | FeatureKind::Mirror
            | FeatureKind::Import => "-".to_owned(),
        },
    );
    let placed = match sketch {
        None => "-".to_owned(),
        Some(s) => s.support().map_or_else(|| "plane".to_owned(), words),
    };
    // the ratios across a wall (cad-core-007 ruling 6), each over the
    // thickness of the wall the reference starts from: a pad's length, or
    // under a blind cut's floor, what the cut leaves of the pad it went into
    let named = |l: &str| {
        program.items().iter().find_map(|i| match i {
            Item::Feature(f) if f.label() == l => Some(f),
            Item::Feature(_) | Item::Sketch(_) => None,
        })
    };
    let sketched_on = |f: &cad_vocab::api::program::FeatureItem| {
        program.items().iter().find_map(|i| match i {
            Item::Sketch(s) if s.label() == f.profile() => s.support(),
            Item::Sketch(_) | Item::Feature(_) => None,
        })
    };
    let root = |r: cad_board::api::select::RefId| {
        let all = board.describe_ref(r);
        all.split_once(' ').map(|(f, _)| f.to_owned())
    };
    let thickness = |r: cad_board::api::select::RefId| {
        let f = named(&root(r)?)?;
        let t = match f.kind() {
            FeatureKind::Pad => f.length(),
            FeatureKind::Pocket => {
                let pad = named(&root(sketched_on(f)?)?)?;
                match pad.kind() {
                    FeatureKind::Pad => Some(pad.length()? - f.length()?),
                    FeatureKind::Pocket
                    | FeatureKind::Revolve
                    | FeatureKind::Groove
                    | FeatureKind::Loft
                    | FeatureKind::Sweep
                    | FeatureKind::Hole
                    | FeatureKind::Fillet
                    | FeatureKind::Chamfer
                    | FeatureKind::Pattern
                    | FeatureKind::Mirror
                    | FeatureKind::Import => None,
                }
            }
            FeatureKind::Revolve
            | FeatureKind::Groove
            | FeatureKind::Loft
            | FeatureKind::Sweep
            | FeatureKind::Hole
            | FeatureKind::Fillet
            | FeatureKind::Chamfer
            | FeatureKind::Pattern
            | FeatureKind::Mirror
            | FeatureKind::Import => None,
        }?;
        (t > 0.0).then_some(t)
    };
    let over = |x: Option<f64>, r: Option<cad_board::api::select::RefId>| Some(x? / thickness(r?)?);
    let support = sketch.and_then(cad_vocab::api::program::SketchItem::support);
    let across_wall = feature.and_then(|f| match f.kind() {
        FeatureKind::Fillet | FeatureKind::Chamfer => over(f.length(), f.edges()),
        FeatureKind::Pad
        | FeatureKind::Pocket
        | FeatureKind::Revolve
        | FeatureKind::Groove
        | FeatureKind::Loft
        | FeatureKind::Sweep
        | FeatureKind::Hole
        | FeatureKind::Pattern
        | FeatureKind::Mirror
        | FeatureKind::Import => None,
    });
    let pocket = feature.filter(|f| f.kind() == FeatureKind::Pocket);
    let depth_over_thickness = pocket.and_then(|f| over(f.length(), support));
    // the largest circle of a profile of circles only
    let diameter = sketch.and_then(|s| board.find(s.label())).and_then(|id| {
        board
            .elements(id)
            .iter()
            .try_fold(None, |d: Option<f64>, e| match e.geom()? {
                cad_board::api::shape::ElementGeom::Circle { r, .. } => {
                    Some(Some(d.map_or(2.0 * r, |d| d.max(2.0 * r))))
                }
                cad_board::api::shape::ElementGeom::Line { .. }
                | cad_board::api::shape::ElementGeom::Arc { .. } => None,
            })?
    });
    let hole_over_wall = pocket.and_then(|_| over(diameter, support));
    crate::outcome::StepRecord {
        kind: feature.map_or_else(
            || "?".to_owned(),
            |f| format!("{:?}", f.kind()).to_lowercase(),
        ),
        profile,
        extent,
        placed,
        length: feature.and_then(cad_vocab::api::program::FeatureItem::length),
        across_wall,
        depth_over_thickness,
        hole_over_wall,
    }
}

/// Build with a given kernel. Each round checks the source with the facts
/// recorded so far; the kernel is asked about what the checker produced; what
/// it says of a feature the board could not predict is recorded, and the
/// source is checked again, since new facts can make later words legal.
pub fn build_with(source: &str, kernel: &dyn Kernel, out_dir: &Path) -> Outcome {
    design(
        source,
        Path::new("."),
        kernel,
        out_dir,
        &Budget::from_env(),
        None,
    )
}

/// A part's build: the rounds of check, run and record, taking the
/// alternatives `choose` names at its choice points (a fork, as rehearsal
/// plays it; the first of each where it names none).
pub(crate) fn rounds(
    source: &str,
    lexicon: &Lexicon,
    choose: &Choose,
    kernel: &Counted<'_>,
    out_dir: &Path,
) -> Outcome {
    let mut known = Known::new();
    // the shapes the kernel reported, once references have asked for them, and
    // how many nodes of the history they cover
    let mut shapes: Option<Topology> = None;
    let mut covered = 0usize;
    // what the kernel drew of each view, by label, once it has drawn them
    let mut views = Views::new();
    let mut last: Option<Report> = None;
    // A sketch on a face waits for the cut before it, so a history can need a
    // round for each of its nodes (cad-asm-007 ruling 7): the rounds are
    // bounded by its length, and the kernel's calls by the budget.
    let mut limit = MAX_ROUNDS;
    let mut round = 0usize;
    while round < limit {
        round = round.saturating_add(1);
        let oracle = shapes.as_ref().map(|topology| Oracle {
            topology,
            nodes: covered,
            views: &views,
        });
        let rep = check_on(kernel.profile(), source, lexicon, &known, oracle, choose);
        limit = limit.max(rep.program().items().len().saturating_add(2));
        let errors: Vec<Problem> = rep
            .problems()
            .iter()
            // a word waiting on the kernel is a warning to the reader, but it blocks the run
            .filter(|p| p.is_error() || is_gap_refusal(p))
            .cloned()
            .collect();
        // Refusals that rest only on an unpredicted base are the kernel's to settle.
        let only_gaps = errors.iter().all(is_gap_refusal);
        if !errors.is_empty() && !only_gaps {
            return with_candidates(
                failed(rep, vec![Failure::Check(errors)], round),
                shapes.as_ref(),
                &views,
            );
        }
        // nothing drawn and nothing made (a library of definitions): nothing
        // for the kernel to run, and nothing it could say
        if rep.program().items().is_empty() {
            let mut o = failed(rep, Vec::new(), round);
            o.status = Status::Built;
            return o;
        }
        // A word that works on edges can only be lowered once the kernel has
        // said which edges they are, so run what comes before it first.
        let cut = rep
            .program()
            .items()
            .iter()
            .position(|item| match item {
                Item::Feature(f) => f
                    .edges()
                    .into_iter()
                    .any(|r| rep.board().resolution(r).is_none()),
                Item::Sketch(sk) => sk
                    .support()
                    .into_iter()
                    .chain(sk.profiles().iter().filter_map(|p| p.centre_of()))
                    .any(|r| rep.board().resolution(r).is_none()),
            })
            .unwrap_or(rep.program().items().len());
        // a datum made from a face waits for the face, and so does what follows it
        let cut = rep
            .program()
            .datums()
            .iter()
            .filter(|d| {
                rep.board()
                    .iter::<DatumId>()
                    .into_iter()
                    .find(|id| rep.board().get(*id).map(Datum::name) == Some(d.label()))
                    .and_then(|id| rep.board().get(id).and_then(Datum::from))
                    .is_some_and(|r| rep.board().resolution(r).is_none())
            })
            .map(|d| d.before())
            .fold(cut, usize::min);
        // what waits on a query (Law 12) is not run: everything before the
        // first such node is determined, and is built and verified
        let held = rep.board().first_blocked().map(|first| {
            rep.program()
                .labels()
                .iter()
                .take_while(|l| rep.board().find(l).is_some_and(|n| n < first))
                .count()
        });
        let cut = held.map_or(cut, |h| cut.min(h));
        let mut body = match lower_prefix(rep.board(), rep.program(), cut) {
            Ok(b) => b,
            Err(e) => {
                return with_candidates(
                    failed(rep, vec![Failure::Lower(e)], round),
                    shapes.as_ref(),
                    &views,
                );
            }
        };
        // The features the program made, with the objects the kernel built for them.
        let labels: Vec<&str> = rep
            .program()
            .items()
            .iter()
            .take(cut)
            .filter_map(|i| match i {
                Item::Feature(f) => Some(f.label()),
                Item::Sketch(_) => None,
            })
            .collect();
        // the kernel reports in full the tip and what the board's references
        // read, and only counts for the rest (cad-asm-007 ruling 5)
        let referenced: BTreeSet<&str> = rep
            .board()
            .iter::<RefId>()
            .into_iter()
            .flat_map(|r| shapes_read(rep.board(), r))
            .filter_map(|n| rep.board().label(n))
            .collect();
        let tip = body.features.last().map(|f| f.name().to_owned());
        body.in_full = labels
            .iter()
            .zip(&body.features)
            .map(|(l, f)| (l, f.name().to_owned()))
            .filter(|(l, name)| referenced.contains(**l) || tip.as_ref() == Some(name))
            .map(|(_, name)| name)
            .collect();
        // validity (cad-core-000 ruling 1, Law 14 as amended): the tip's,
        // the body's own shape, is read every round; a feature's own only
        // where the tip is not valid, a round that places the step, and then
        // only one whose content has not been seen valid
        let hashes: BTreeMap<&str, Hash> = rep
            .board()
            .steps()
            .into_iter()
            .zip(rep.board().content_hashes())
            .filter_map(|(n, h)| rep.board().label(n).map(|l| (l, h)))
            .collect();
        body.valid_of = Vec::new();
        let failure = |e: RunError| {
            let said = e.to_string();
            if let RunError::SubstrateDrift(drift) = e {
                Failure::SubstrateDrift(drift)
            } else {
                Failure::Kernel(said)
            }
        };
        let run = |b: &Body| kernel.run(b, out_dir).map_err(failure);
        // the round's kernel call is the board's oracle realising its
        // history up to the cut (cad-core-001 ruling 1): a fact for each
        // feature the kernel built, and the report it read them from
        let upto = rep
            .board()
            .cursors()
            .last()
            .unwrap_or_else(|| rep.board().start());
        let mut realiser = Kernelled::new(kernel, out_dir);
        let round_input = Round {
            body: &body,
            labels: &labels,
        };
        let realised = if kernel.facts_from_step() {
            crate::realise::Stepped::new(&mut realiser).realise(rep.board(), &round_input, upto)
        } else {
            realiser.realise(rep.board(), &round_input, upto)
        };
        let realised = match realised {
            Ok(r) => r,
            Err(e) => {
                return with_candidates(
                    failed(rep, vec![failure(e)], round),
                    shapes.as_ref(),
                    &views,
                );
            }
        };
        let built: BTreeMap<&str, Facts> = labels
            .iter()
            .filter_map(|l| {
                let id = rep.board().find(l)?;
                let (_, fact) = realised.iter().find(|(k, _)| *k == id.key())?;
                Some((*l, Board::built_counts(fact)?))
            })
            .collect();
        let Some(mut report) = realiser.take_report() else {
            return with_candidates(
                failed(
                    rep,
                    vec![Failure::Kernel("the kernel reported nothing".to_owned())],
                    round,
                ),
                shapes.as_ref(),
                &views,
            );
        };
        // the solids the board predicts each feature makes, by object name
        let solids: BTreeMap<String, u32> = labels
            .iter()
            .zip(&body.features)
            .filter_map(|(l, f)| {
                let id = rep.board().find(l)?;
                match rep
                    .board()
                    .feature_state(id, rep.board().cursors().last()?)?
                {
                    FeatureState::Built(facts) => Some((f.name().to_owned(), facts.solids)),
                    FeatureState::Declared
                    | FeatureState::Unpredicted(_)
                    | FeatureState::Failed(_)
                    | FeatureState::Suppressed => None,
                }
            })
            .collect();
        let tip_solids = body
            .features
            .last()
            .and_then(|f| solids.get(f.name()))
            .copied()
            .unwrap_or(1)
            .to_string();
        let tip_valid = report.get("body.valid").is_some_and(|v| v == "True")
            && report.get("body.solids").is_some_and(|v| *v == tip_solids);
        if let Some(h) = labels.last().and_then(|l| hashes.get(l)) {
            kernel.record_validity(out_dir, *h, tip_valid);
        }
        if !tip_valid && !body.features.is_empty() {
            body.valid_of = labels
                .iter()
                .zip(&body.features)
                .filter(|(l, _)| {
                    hashes.get(**l).and_then(|h| kernel.validity(out_dir, *h)) != Some(true)
                })
                .map(|(_, f)| f.name().to_owned())
                .collect();
            report = match run(&body) {
                Ok(r) => r,
                Err(f) => {
                    return with_candidates(failed(rep, vec![f], round), shapes.as_ref(), &views);
                }
            };
        }
        for (l, f) in labels.iter().zip(&body.features) {
            if let (Some(h), Some(v)) = (
                hashes.get(*l),
                report.get(&format!("feature.{}.valid", f.name())),
            ) {
                kernel.record_validity(out_dir, *h, v == "True");
            }
        }
        // a refutation is placed at the step by its label on the board, not
        // the kernel's object name
        let unhealthy: Vec<Failure> = health(&body, &report, &solids)
            .into_iter()
            .map(|mut f| {
                if let Failure::Body {
                    at: Some(object), ..
                } = &mut f
                    && let Some(l) = rep
                        .program()
                        .labels()
                        .iter()
                        .find(|l| object_name(l) == *object)
                {
                    *object = (*l).to_owned();
                }
                f
            })
            .collect();
        if !unhealthy.is_empty() {
            let dof = sketch_dofs(&rep, &body, &report);
            return Outcome {
                dof,
                ..failed(rep, unhealthy, round)
            };
        }

        let end = rep
            .board()
            .cursors()
            .last()
            .unwrap_or_else(|| rep.board().start());
        let mut features = Vec::new();
        let mut failures = Vec::new();
        let mut learned = Known::new();
        for (label, f) in labels.iter().zip(&body.features) {
            let name = f.name();
            // what the oracle realised of it; where it realised nothing, why
            let Some(reported) = built.get(label).copied() else {
                match counts(&report, name) {
                    None => failures.push(Failure::NoCounts {
                        label: (*label).to_owned(),
                    }),
                    Some(c) => failures.push(Failure::Unbalanced {
                        label: (*label).to_owned(),
                        counts: c,
                    }),
                }
                continue;
            };
            let state = rep
                .board()
                .find(label)
                .and_then(|id| rep.board().feature_state(id, end));
            match state {
                Some(FeatureState::Built(predicted)) if *predicted == reported => {
                    let settled = rep.settled().iter().any(|s| s == label);
                    features.push(FeatureFacts {
                        label: (*label).to_owned(),
                        record: step_record(rep.board(), rep.program(), label),
                        facts: reported,
                        source: if settled {
                            Source::Settled
                        } else {
                            Source::Predicted
                        },
                    });
                }
                Some(FeatureState::Built(predicted)) => failures.push(Failure::Mismatch {
                    feature: (*label).to_owned(),
                    predicted: *predicted,
                    reported,
                }),
                Some(FeatureState::Unpredicted(_)) => {
                    learned.insert((*label).to_owned(), reported);
                }
                Some(
                    FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed,
                )
                | None => failures.push(Failure::Feature {
                    label: (*label).to_owned(),
                    state: "not built on the board".to_owned(),
                }),
            }
        }
        // each step held to the STEP the kernel wrote of it, as well as to the
        // prediction (T5 rulings on cad-core-034-R6, ruling 2)
        for (label, f) in labels.iter().zip(&body.features) {
            if let (Some(file), Some(brep)) =
                (kernel.step_file(out_dir, f.name()), built.get(label))
                && let Some(in_step) = step_solids_over(&file, brep.solids)
            {
                failures.push(Failure::Body {
                    valid: "True".to_owned(),
                    solids: in_step.to_string(),
                    at: Some(f.name().to_owned()),
                });
            } else if let (Some(file), Some(brep)) =
                (kernel.step_file(out_dir, f.name()), built.get(label))
                && let Err(why) =
                    step_agrees(&file, *brep, kernel.profile(), &report, f.name(), || {
                        let one = [((*label).to_owned(), f.name().to_owned())];
                        topology(&report, &one)
                            .shape(label)
                            .cloned()
                            .unwrap_or_default()
                    })
            {
                failures.push(Failure::StepContradicts {
                    feature: (*label).to_owned(),
                    why,
                });
            }
        }
        if !failures.is_empty() {
            return with_candidates(failed(rep, failures, round), shapes.as_ref(), &views);
        }
        // References are resolved against the shapes the kernel built, so the
        // source is checked again with them; a reference that is Ambiguous or
        // Lost then refuses the words that consume it.
        // and the sketches, which a face's history names (T4.2)
        let sketches = rep.program().items().iter().filter_map(|i| match i {
            Item::Sketch(s) => Some(s.label()),
            Item::Feature(_) => None,
        });
        let objects: Vec<(String, String)> = labels
            .iter()
            .zip(&body.features)
            .map(|(l, f)| ((*l).to_owned(), f.name().to_owned()))
            .chain(
                sketches
                    .zip(&body.sketches)
                    .map(|(l, s)| (l.to_owned(), s.name.clone())),
            )
            .collect();
        let unresolved = rep.board().iter::<RefId>().iter().any(|r| {
            rep.board().resolution(*r).is_none()
                && rep
                    .board()
                    .get(*r)
                    .map(Reference::at)
                    .is_some_and(|at| at.index() <= cut)
        });
        // an interface is resolved at the finished piece, once the shapes
        // cover it: where every reference resolved before the history ran
        // to its end (an import's adopted faces), the shapes are taken now
        let interfaces_wait = cut == rep.program().items().len()
            && covered < cut
            && rep
                .board()
                .iter::<InterfaceId>()
                .iter()
                .any(|i| rep.board().resolution(*i).is_none());
        if unresolved || interfaces_wait {
            shapes = Some(topology(&report, &objects));
            covered = cut;
        }
        // a dimension is resolved in its view once the kernel has drawn the view
        let mut drawn = false;
        for (id, v) in rep
            .board()
            .iter::<ViewId>()
            .into_iter()
            .zip(&body.drawing.views)
        {
            if let (Some(view), Some(g)) = (rep.board().get(id), view_geometry(&report, &v.name))
                && views.get(view.name()) != Some(&g)
            {
                views.insert(view.name().to_owned(), g);
                drawn = true;
            }
        }
        // not yet resolved in its view; or waiting on a value and not yet
        // drawn at its stub (which a view drawn this round may now place)
        let undrawn = rep.board().iter::<DimensionId>().into_iter().any(|d| {
            match rep.board().resolution(d) {
                None => true,
                Some(Resolution::Pending(_)) => rep
                    .board()
                    .dimension_stub(d)
                    .is_none_or(|s| s.view_refs().is_empty()),
                Some(Resolution::Resolved(_) | Resolution::Ambiguous(_) | Resolution::Lost(_)) => {
                    false
                }
            }
        });
        if drawn && undrawn {
            if shapes.is_none() {
                shapes = Some(topology(&report, &objects));
                covered = cut;
            }
            known.extend(learned);
            last = Some(rep);
            continue;
        }
        if !learned.is_empty() || unresolved || interfaces_wait {
            known.extend(learned);
            last = Some(rep);
            continue;
        }
        // the rest waits on the queries (Law 12): built as far as it is
        // determined, drawn and written out, and the outcome is Partial
        let partial = held == Some(cut);
        if cut < rep.program().items().len() && !partial {
            // part of the history was never run: the references it waits on did not resolve
            let waiting: Vec<String> = rep
                .program()
                .labels()
                .iter()
                .skip(cut)
                .map(|l| (*l).to_owned())
                .collect();
            return with_candidates(
                failed(rep, vec![Failure::Unsettled(waiting)], round),
                shapes.as_ref(),
                &views,
            );
        }
        if !errors.is_empty() {
            // refused for a gap, and the kernel had nothing new to say about it
            return with_candidates(
                failed(rep, vec![Failure::Check(errors)], round),
                shapes.as_ref(),
                &views,
            );
        }
        // a dimension the kernel has not drawn in its view never reached it;
        // one waiting on a value is a query, listed, not a failure; with no
        // drawing office, nothing was to be drawn (W0007)
        let waiting: Vec<String> = rep
            .board()
            .iter::<DimensionId>()
            .into_iter()
            .filter(|_| kernel.drafts())
            .filter(|d| {
                !matches!(
                    rep.board().resolution(*d),
                    Some(Resolution::Resolved(_) | Resolution::Pending(_))
                )
            })
            .filter_map(|d| rep.board().get(d).map(|d| d.name().to_owned()))
            .collect();
        if !waiting.is_empty() {
            return with_candidates(
                failed(rep, vec![Failure::Unsettled(waiting)], round),
                shapes.as_ref(),
                &views,
            );
        }
        let dof = sketch_dofs(&rep, &body, &report);
        let mut board = rep.board().clone();
        let mut drawing_failures = Vec::new();
        // the dimensions lowered, in the board's order: those Resolved in their
        // view, and those waiting on a value whose stub is drawn
        let lowered: Vec<_> = board
            .iter::<DimensionId>()
            .into_iter()
            .filter(|d| match board.resolution(*d) {
                Some(Resolution::Resolved(_)) => true,
                Some(Resolution::Pending(_)) => board
                    .dimension_stub(*d)
                    .is_some_and(|s| !s.view_refs().is_empty()),
                Some(Resolution::Ambiguous(_) | Resolution::Lost(_)) | None => false,
            })
            .zip(&body.drawing.dims)
            .collect();
        // each dimension's value is a fact read back, against the board's own number
        let read: Vec<_> = lowered
            .iter()
            .filter(|(id, _)| matches!(board.resolution(*id), Some(Resolution::Resolved(_))))
            .map(|(id, m)| (*id, m.name.clone(), dimension_value(&report, &m.name)))
            .collect();
        // and the text each is drawn with, by the board's name
        let texts: Vec<(String, String)> = lowered
            .iter()
            .filter_map(|(id, m)| {
                let text = report.get(&format!("dim.{}.text", m.name))?;
                Some((board.get(*id)?.name().to_owned(), text.clone()))
            })
            .collect();
        // and where its label is, as the kernel has it
        let label_at: Vec<(String, (f64, f64))> = lowered
            .iter()
            .filter_map(|(id, m)| {
                let (x, y) = report
                    .get(&format!("dim.{}.label", m.name))?
                    .split_once(',')?;
                Some((
                    board.get(*id)?.name().to_owned(),
                    (x.parse().ok()?, y.parse().ok()?),
                ))
            })
            .collect();
        // a view or group is where the source placed it on the sheet, as the
        // kernel has it (a group's items are set out about it)
        let placed = body
            .drawing
            .views
            .iter()
            .filter(|v| v.in_group.is_none())
            .map(|v| (&v.name, v.x, v.y))
            .chain(body.drawing.groups.iter().map(|g| (&g.name, g.x, g.y)))
            .filter(|_| kernel.drafts());
        for (name, x, y) in placed {
            let at = report
                .get(&format!("view.{name}.at"))
                .and_then(|p| p.split_once(','))
                .and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)));
            if !at.is_some_and(|(kx, ky)| (kx - x).abs() < 1e-3 && (ky - y).abs() < 1e-3) {
                drawing_failures.push(Failure::Drawing {
                    label: name.clone(),
                    state: format!("it is not where it was placed ({x}, {y}): {at:?}"),
                });
            }
        }
        // a label the source placed is where the kernel has it, or the build says so
        for (id, _) in &lowered {
            let Some(d) = board.get(*id) else {
                continue;
            };
            let Some((x, y)) = d.offset() else {
                continue;
            };
            let at = label_at
                .iter()
                .find(|(n, _)| n == d.name())
                .map(|(_, l)| *l);
            if !at.is_some_and(|(kx, ky)| (kx - x).abs() < 1e-3 && (ky - y).abs() < 1e-3) {
                drawing_failures.push(Failure::Drawing {
                    label: d.name().to_owned(),
                    state: format!("its label is not where it was placed ({x}, {y}): {at:?}"),
                });
            }
        }
        for (id, name, value) in read {
            let Some(value) = value else {
                drawing_failures.push(Failure::Drawing {
                    label: name,
                    state: "no value reported".to_owned(),
                });
                continue;
            };
            match board.record_fact(id, DimensionFact::Value(value)) {
                Ok(()) => {}
                Err(BoardError::DimensionMismatch {
                    predicted,
                    measured,
                    ..
                }) => drawing_failures.push(Failure::DimensionMismatch {
                    dimension: name,
                    predicted,
                    reported: measured,
                }),
                Err(e) => drawing_failures.push(Failure::Drawing {
                    label: name,
                    state: format!("{e:?}"),
                }),
            }
        }
        // each view of the part held against its sheet now that the part's
        // box is a fact (cad-asm-005 ruling 3): an overrun is refused (C0089,
        // the frame-fit row) before a sheet is written
        let off = report
            .get("body.bounds")
            .and_then(|b| bounds(b))
            .map(|solid| rep.views_off_sheet(&solid))
            .unwrap_or_default();
        if !off.is_empty() {
            drawing_failures.push(Failure::Check(off.clone()));
        }
        // the sheets written out: DXF by the headless run, SVG and PDF by the
        // GUI's renderer, run only when one is asked for
        let mut exports = Vec::new();
        if drawing_failures.is_empty() {
            match write_exports(
                &|| kernel.render(&body, out_dir),
                kernel.draws(),
                kernel.drafts(),
                out_dir,
                &board,
            ) {
                Ok(e) => exports = e,
                Err(f) => drawing_failures.push(f),
            }
        }
        if !drawing_failures.is_empty() {
            let mut o = Outcome {
                dof,
                ..failed(rep, drawing_failures, round)
            };
            o.problems.extend(off);
            return o;
        }
        // `Built` means the whole design is built: one with a tbd part in it, or
        // any other open question, is Partial (cad-ref-004 ruling 4)
        let status = if rep.queries().is_empty() && !partial {
            Status::Built
        } else {
            Status::Partial
        };
        let problems = rep.problems().to_vec();
        let mut dims_drawn = dimensions(&board);
        for d in &mut dims_drawn {
            d.text = texts
                .iter()
                .find(|(n, _)| *n == d.name)
                .map(|(_, t)| t.clone());
            d.label = label_at.iter().find(|(n, _)| *n == d.name).map(|(_, l)| *l);
        }
        let done = Outcome {
            status,
            failures: Vec::new(),
            legal_moves: legal_moves(&board),
            interfaces: interfaces(&board),
            dimensions: dims_drawn,
            exports,
            queries: rep.queries().to_vec(),
            kernel: kernel_facts(&report),
            density: rep.density(),
            features,
            problems,
            unpredicted: rep.unpredicted(),
            settled: rep.settled().to_vec(),
            errored: rep.errored().to_vec(),
            board,
            dof,
            rounds: round,
            rendered: None,
            topology: Some(topology(&report, &objects)),
            instances: Vec::new(),
            assembly: None,
            rehearsal: None,
            budget: BudgetFacts::default(),
            parts: Vec::new(),
            part_features: Vec::new(),
            candidates: Vec::new(),
            liveness: LivenessFacts::default(),
            variants: Vec::new(),
            statements: Vec::new(),
            brief: Vec::new(),
            judged: None,
            realised: Vec::new(),
            not_emitted: body
                .drawing
                .pages
                .iter()
                .filter(|p| {
                    report
                        .get(&format!("drawing.{}.state", p.name))
                        .is_some_and(|s| s == NOT_EMITTED)
                })
                .map(|p| p.name.clone())
                .collect(),
        };
        let shown = done.topology.clone();
        return with_candidates(done, shown.as_ref(), &views);
    }
    let pending: Vec<String> = known.keys().cloned().collect();
    let failures = vec![Failure::Unsettled(pending)];
    match last {
        Some(rep) => failed(rep, failures, round),
        None => failed_without_a_check(failures),
    }
}

/// A drawing's marks as the kernel reports them, held against the source
/// (Law 6): a note's and a datum's text, and where each stands, as written;
/// a finish is a symbol whose text is in its picture, and stands where its
/// view puts it, so its state alone is read. Each one reported otherwise is
/// a failure naming both.
pub(crate) fn marks_read_back(
    d: &cad_document::api::drawing::Drawing,
    r: &BTreeMap<String, String>,
) -> Vec<Failure> {
    use cad_document::api::drawing::MarkShape;
    let mut out = Vec::new();
    // each mark on its page, where the kernel reports it (cad-core-029-R5:
    // a finish was put off the page, a note ran off its left edge)
    for m in &d.marks {
        if r.get(&format!("mark.{}.on-page", m.name))
            .map(String::as_str)
            == Some("False")
        {
            out.push(Failure::Drawing {
                label: m.name.clone(),
                state: "off its page".to_owned(),
            });
        }
    }
    for m in d.marks.iter().filter(|m| m.shape != MarkShape::Finish) {
        let text = r
            .get(&format!("mark.{}.text", m.name))
            .cloned()
            .unwrap_or_default();
        let at = r
            .get(&format!("mark.{}.at", m.name))
            .cloned()
            .unwrap_or_default();
        let x = format!("{:.4}", m.at[0]);
        if text != m.text || !at.starts_with(&format!("{x},")) {
            out.push(Failure::Drawing {
                label: m.name.clone(),
                state: format!(
                    "reported \"{text}\" at {at}, written \"{}\" at {x},{:.4}",
                    m.text, m.at[1]
                ),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(name: &str, surface: Surface) -> FaceInfo {
        FaceInfo {
            name: cad_board::api::shape::ElementName::new(name),
            surface,
            centre: [0.0; 3],
            boundary: [0.0; 3],
            area: 1.0,
            origin: cad_board::api::shape::Origin::Lateral,
            inward: true,
            bounds: None,
            source: None,
            from: None,
            carved: false,
        }
    }

    /// A seam that ends on a saddle edge (a cross-bore's intersection, a curve that
    /// is neither a line nor a circle) is still a seam end inside an edge: the
    /// vertex is tested against the two surfaces whose intersection the edge is,
    /// per edge (cad-core-036-R3 ruling 2). Two bores cross: one about x, radius 5,
    /// one about y, radius 3; (0, 4, 3) lies on both.
    #[test]
    fn a_vertex_on_the_two_surfaces_of_an_intersection_edge_splits_it() {
        let bore = |axis, radius| Surface::Cylinder {
            axis,
            radius,
            point: [0.0; 3],
        };
        let mut shape = Shape::default();
        shape.faces.push(face("Face1", bore([1.0, 0.0, 0.0], 5.0)));
        shape.faces.push(face("Face2", bore([0.0, 1.0, 0.0], 3.0)));
        let edge = |faces: &[&str], ends: [[f64; 3]; 2]| EdgeInfo {
            name: cad_board::api::shape::ElementName::new("Edge1"),
            curve: Curve::Other,
            faces: faces
                .iter()
                .map(|n| cad_board::api::shape::ElementName::new(*n))
                .collect(),
            origin: cad_board::api::shape::Origin::Lateral,
            ends,
        };
        let ends = [[3.0, 0.0, 4.0 + 1.0], [-3.0, 0.0, 5.0]];
        let saddle = edge(&["Face1", "Face2"], ends);
        assert!(splits([0.0, 4.0, 3.0], &saddle, &shape));
        // on one surface only, or on neither
        assert!(!splits([0.0, 5.0, 0.0], &saddle, &shape));
        assert!(!splits([1.0, 1.0, 1.0], &saddle, &shape));
        // an end of the edge is not inside it
        let at_end = edge(&["Face1", "Face2"], [[0.0, 4.0, 3.0], [-3.0, 0.0, 5.0]]);
        assert!(!splits([0.0, 4.0, 3.0], &at_end, &shape));
        // an edge with one face named, or a face the shape lacks, proves nothing
        assert!(!splits([0.0, 4.0, 3.0], &edge(&["Face1"], ends), &shape));
        assert!(!splits(
            [0.0, 4.0, 3.0],
            &edge(&["Face1", "Face9"], ends),
            &shape
        ));
        // a face whose box the point is outside of
        let mut boxed = shape.clone();
        boxed.faces[1].bounds = Some([[-3.0, -1.0, 0.0], [3.0, 1.0, 5.0]]);
        assert!(!splits([0.0, 4.0, 3.0], &saddle, &boxed));
        // a plane and a cone: z = 2 cuts the cone about z (radius 1 at z = 0, 45°)
        let cone = Surface::Cone {
            axis: [0.0, 0.0, 1.0],
            radius: 1.0,
            point: [0.0; 3],
            half_angle: std::f64::consts::FRAC_PI_4,
        };
        let mut shape = Shape::default();
        shape.faces.push(face("Face1", cone));
        shape.faces.push(face(
            "Face2",
            Surface::Plane {
                normal: [0.0, 0.0, 1.0],
                offset: 2.0,
            },
        ));
        let rim = edge(&["Face1", "Face2"], ends);
        assert!(splits([3.0, 0.0, 2.0], &rim, &shape));
        assert!(!splits([2.0, 0.0, 2.0], &rim, &shape));
    }

    /// A STEP Fusion wrote is its B-rep and the seams, and where a seam ends
    /// inside an edge, that edge split in two at the end: one vertex and one
    /// edge more, which add nothing to the genus. Two steps of the corpus,
    /// each with one such end (a slot through a bore's top, a key padded onto a
    /// turned body), measured on Fusion 2706.1.17 (cad-core-035-R12); a count
    /// that is not that is still a contradiction.
    #[test]
    fn a_seam_ending_in_an_edge_splits_it_in_the_step_and_nowhere_else() {
        let fixture = |n: &str| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../cad-inspect/tests/fixtures")
                .join(n)
        };
        let facts = |v, e, f, l, g| Facts {
            solids: 1,
            euler: cad_board::api::ledger::Euler {
                vertices: v,
                edges: e,
                faces: f,
                loops: l,
                shells: 1,
                genus: g,
            },
        };
        let report = KernelReport::default();
        let unseamed = KernelProfile::Unseamed;
        let x = [1.0, 0.0, 0.0];
        // the B-rep as the STEP says it with the given vertices left out, and the
        // edge each seam end splits
        let brep_of = |file: &str, out: &[[f64; 3]], edge: Curve, arc: Option<[[f64; 3]; 2]>| {
            let text = std::fs::read_to_string(fixture(file)).unwrap();
            let i = cad_inspect::api::inspect(&text).unwrap();
            let mut shape = Shape::default();
            for (n, p) in i
                .vertices
                .iter()
                .filter(|p| !out.iter().any(|o| near(*o, **p)))
                .enumerate()
            {
                shape.vertices.push(cad_board::api::shape::VertexInfo {
                    name: cad_board::api::shape::ElementName::new(format!("Vertex{n}")),
                    point: *p,
                });
            }
            // a closed edge but for an arc given: its one vertex, the first of the
            // B-rep's on the circle
            let ends = arc.unwrap_or_else(|| {
                let v = shape
                    .vertices
                    .iter()
                    .map(|v| v.point)
                    .find(|p| on_circle(*p, &edge))
                    .unwrap();
                [v, v]
            });
            shape.edges.push(cad_board::api::shape::EdgeInfo {
                name: cad_board::api::shape::ElementName::new("Edge1"),
                curve: edge,
                faces: Vec::new(),
                origin: cad_board::api::shape::Origin::Lateral,
                ends,
            });
            shape
        };
        let split_end = [60.0, 120.0, 150.0];
        let key_end = [24.0, -5.0, 0.0];
        // a vertex the B-rep lacks that is not where a seam ends
        let not_an_end = [[20.0, 70.0, 70.0], [1.0, -2.0, 3.0]];
        for (file, brep, one_short, end, edge, other) in [
            (
                "fusion-split.step",
                facts(17, 25, 10, 12, 1),
                facts(16, 24, 10, 12, 1),
                split_end,
                Curve::Circle {
                    centre: [60.0, 120.0, 130.0],
                    axis: x,
                    radius: 20.0,
                },
                not_an_end[0],
            ),
            (
                "fusion-key-pad.step",
                facts(27, 31, 25, 44, 0),
                facts(26, 30, 25, 44, 0),
                key_end,
                Curve::Circle {
                    centre: [24.0, 0.0, 0.0],
                    axis: x,
                    radius: 5.0,
                },
                not_an_end[1],
            ),
        ] {
            let at = fixture(file);
            let shape = brep_of(file, &[end], edge, None);
            assert_eq!(
                step_agrees(&at, brep, unseamed, &report, "x", || shape.clone()),
                Ok(()),
                "{file}"
            );
            // the counts alone allowed it; the geometry does not: the second vertex
            // the B-rep lacks is not a seam's end
            let short = brep_of(file, &[end, other], edge, None);
            let why = step_agrees(&at, one_short, unseamed, &report, "x", || short.clone());
            assert!(
                why.is_err_and(|w| w.contains("neither the B-rep's nor a seam's end")),
                "{file}"
            );
            // a seam end in no edge of the B-rep
            let bare = Shape {
                edges: Vec::new(),
                ..shape.clone()
            };
            assert!(step_agrees(&at, brep, unseamed, &report, "x", || bare.clone()).is_err());
            // OCCT's STEP is its own B-rep: the seam and the split are both in it
            assert!(
                step_agrees(&at, brep, KernelProfile::Occt, &report, "x", Shape::default).is_err()
            );
        }
        // an arc, not a closed edge: the seam ends inside it only if it is within the
        // arc, counter-clockwise from the arc's start to its end
        let (centre, radius) = ([60.0, 120.0, 130.0], 20.0);
        let (up, down) = (
            [centre[0], centre[1] + radius, centre[2]],
            [centre[0], centre[1] - radius, centre[2]],
        );
        let ring = Curve::Circle {
            centre,
            axis: x,
            radius,
        };
        let at = fixture("fusion-split.step");
        let with = |arc| brep_of("fusion-split.step", &[split_end], ring, Some(arc));
        // up to down over the top (+y to +z to -y) holds the seam's end; down to up does not
        let holds = with([up, down]);
        assert_eq!(
            step_agrees(
                &at,
                facts(17, 25, 10, 12, 1),
                unseamed,
                &report,
                "x",
                || holds.clone()
            ),
            Ok(())
        );
        let misses = with([down, up]);
        let why = step_agrees(
            &at,
            facts(17, 25, 10, 12, 1),
            unseamed,
            &report,
            "x",
            || misses.clone(),
        );
        assert!(
            why.is_err_and(|w| w.contains("inside no edge")),
            "an arc the seam's end is not within"
        );
    }

    /// A boss on the mouth of a hole touches the body along an edge: Fusion's API says
    /// one lump, its STEP holds two solids, and that is the part's solids.
    #[test]
    fn a_step_with_more_solids_than_the_report_is_the_part_in_two() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cad-inspect/tests/fixtures");
        assert_eq!(
            step_solids_over(&dir.join("fusion-boss-on-air.step"), 1),
            Some(2)
        );
        assert_eq!(
            step_solids_over(&dir.join("fusion-boss-on-air.step"), 2),
            None
        );
        assert_eq!(step_solids_over(&dir.join("fusion-split.step"), 1), None);
    }

    /// A closed round edge's vertex sits where ShapeManager made it and the STEP writer
    /// seams the edge elsewhere: the B-rep's vertex and the STEP's are two points of
    /// one circle, the STEP's a seam's end. Measured on `qsm-spindle` (the turned
    /// profile's vertices at +y in the B-rep, at −y in the STEP). A B-rep vertex
    /// moved off its circle is not that, and is a contradiction.
    #[test]
    fn a_vertex_moved_along_its_circle_to_the_seam_is_the_same_vertex() {
        let at = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../cad-inspect/tests/fixtures/fusion-key-pad.step");
        let text = std::fs::read_to_string(&at).unwrap();
        let i = cad_inspect::api::inspect(&text).unwrap();
        let split_end = [24.0, -5.0, 0.0];
        // the turned body's end circles: radius 5 at x = 24 and at x = 0
        let circles = [24.0, 0.0].map(|x| Curve::Circle {
            centre: [x, 0.0, 0.0],
            axis: [1.0, 0.0, 0.0],
            radius: 5.0,
        });
        let shape_with = |moved: [f64; 3]| {
            let mut shape = Shape::default();
            for p in i.vertices.iter().filter(|p| !near(**p, split_end)) {
                // the x = 0 circle's vertex is where the B-rep put it
                let point = if near(*p, [0.0, -5.0, 0.0]) {
                    moved
                } else {
                    *p
                };
                shape.vertices.push(cad_board::api::shape::VertexInfo {
                    name: cad_board::api::shape::ElementName::new("Vertex"),
                    point,
                });
            }
            for (curve, x) in circles.into_iter().zip([24.0, 0.0]) {
                shape.edges.push(cad_board::api::shape::EdgeInfo {
                    name: cad_board::api::shape::ElementName::new("Edge"),
                    curve,
                    faces: Vec::new(),
                    origin: cad_board::api::shape::Origin::Lateral,
                    ends: [[x, 5.0, 0.0]; 2],
                });
            }
            shape
        };
        let brep = Facts {
            solids: 1,
            euler: cad_board::api::ledger::Euler {
                vertices: 27,
                edges: 31,
                faces: 25,
                loops: 44,
                shells: 1,
                genus: 0,
            },
        };
        let report = KernelReport::default();
        let agrees = |moved| {
            let shape = shape_with(moved);
            step_agrees(&at, brep, KernelProfile::Unseamed, &report, "x", || shape)
        };
        assert_eq!(agrees([0.0, 5.0, 0.0]), Ok(()));
        // moved to a point on no circle of the B-rep
        assert!(agrees([0.0, 6.0, 0.0]).is_err_and(|w| w.contains("neither where it is")));
    }

    /// A design that uses the shop library: a block of the given width with a bearing seat.
    fn seated(width: u32) -> String {
        format!(
            "library \"shop.cad\"\nxy sketch block :at 0 mm\n  origin {width} mm 80 mm rect\nend-sketch\n\
             block 60 mm pad :as housing\nhousing top-of bearing-seat :as seat\n"
        )
    }

    fn plain(height: u32) -> String {
        format!(
            "xy sketch block :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\nblock {height} mm pad :as plate\n"
        )
    }

    /// cad-te-001: with the shared store, a design whose source is unchanged
    /// is answered from the store; one whose source changed rebuilds alone;
    /// a change to the library rebuilds the designs that use it and not the
    /// one that does not.
    #[test]
    fn only_what_a_change_reaches_is_rebuilt() {
        let Some(shop) = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/shop.cad"),
        )
        .ok() else {
            return;
        };
        let root = std::env::temp_dir().join(format!("cad-reuse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (src, store) = (root.join("src"), root.join("store"));
        std::fs::create_dir_all(&src).unwrap();
        let write = |name: &str, text: &str| std::fs::write(src.join(name), text).unwrap();
        write("shop.cad", &shop);
        write("seated-a.cad", &seated(120));
        write("seated-b.cad", &seated(100));
        write("plain.cad", &plain(10));
        let build = |name: &str| {
            let out = root.join("out").join(name);
            let _ = std::fs::remove_dir_all(&out);
            let budget = Budget::new(50).stored_in(&store, "salt");
            let o = file(&src.join(name), &Persistent::undrawn(), &out, &budget);
            assert!(o.failures().is_empty(), "{name}: {:?}", o.failures());
            let b = o.budget();
            (b.used, b.kept)
        };
        // answered whole: every call a hit; rebuilt: some call ran
        let answered = |n: &str| {
            let (used, kept) = build(n);
            used > 0 && used == kept
        };
        let rebuilt = |n: &str| {
            let (used, kept) = build(n);
            kept < used
        };
        let names = ["seated-a.cad", "seated-b.cad", "plain.cad"];
        // the first time, all are built
        for n in names {
            assert!(rebuilt(n), "{n} built");
        }
        // the second time, none is
        for n in names {
            assert!(answered(n), "{n} answered from the store");
        }
        // one design's source changed: it rebuilds, the others are answered
        write("plain.cad", &plain(12));
        assert!(rebuilt("plain.cad"), "plain.cad rebuilt");
        assert!(answered("seated-a.cad") && answered("seated-b.cad"));
        // the library changed: the designs that use it rebuild, the other is answered
        assert!(shop.contains("14 mm to-depth pocket"));
        write(
            "shop.cad",
            &shop.replace("14 mm to-depth pocket", "15 mm to-depth pocket"),
        );
        assert!(rebuilt("seated-a.cad"), "seated-a.cad rebuilt");
        assert!(rebuilt("seated-b.cad"), "seated-b.cad rebuilt");
        assert!(answered("plain.cad"), "plain.cad answered");
        let _ = std::fs::remove_dir_all(&root);
    }
}
