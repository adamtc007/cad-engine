//! An assembly's build (T3.1; ruling 7 on cad-asm-000). Each part it names is
//! checked and built from its own file as its own design, into a directory of
//! its own under the build's (`parts::part_dir`); then the assembly is checked
//! again with what those builds recorded, and only that is on its board. A part
//! whose own build is Partial makes the assembly Partial; one that failed makes
//! it Failed, with that build's failures.
//!
//! A part file that names parts of its own is a sub-assembly (T3.4;
//! cad-asm-001 ruling 6): it is built the same way, as an assembly of its
//! own, into its own directory, and comes onto this board as one unit with
//! what its build recorded: its envelope, its made parts' volume, how many
//! instances it holds, its mobility, and the interfaces it exposes outward,
//! placed where its instances are. Its mates are not solved again here, and
//! its instances are not addressable from above.

use std::collections::BTreeMap;
use std::path::Path;

use std::collections::BTreeSet;
use std::path::PathBuf;

use cad_board::api::{
    Board, BomId, BoundingBox, InstanceId, MateId, NECESSARY_NOT_SUFFICIENT, PartSource,
};
use cad_freecad::api::{Report, RunError};
use cad_lower::api::{Assembly, BODY, CONTAINER, LinkTarget, PartDocument, lower_assembly};
use cad_vocab::api::{Lexicon, Offers, Parts, Problem, Report as Checked, check, check_assembly};

use crate::build::{bounds, failed, is_gap_refusal, legal_moves, substrate_facts};
use crate::kernel::Kernel;
use crate::outcome::{
    AssemblyDofFacts, AssemblyFacts, Failure, InstanceDofFacts, InstanceFacts, InterferenceFacts,
    KernelFacts, MateFacts, Outcome, Status, dimensions, interfaces,
};
use crate::parts::{part_dir, part_facts, sub_facts};
use crate::rehearse::{Budget, rehearse};

pub(crate) fn build(
    source: &str,
    first: &Checked,
    lexicon: &Lexicon,
    base: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
    budget: &Budget,
) -> Outcome {
    // each part's own file, read and checked once, however many parts are
    // made from it: the interfaces it declares are what the mates are
    // checked against before anything is built (Law 5)
    let Read {
        sources,
        offers,
        assemblies,
        mut failures,
    } = read_parts(first, lexicon, base, &[]);
    if failures.is_empty() {
        let rep = check_assembly(source, lexicon, &Parts::new(), &offers);
        let errors = check_errors(&rep);
        if !errors.is_empty() {
            return failed(rep, vec![Failure::Check(errors)], 1);
        }
    }
    let mut parts = Parts::new();
    let mut built: BTreeMap<&str, Status> = BTreeMap::new();
    let mut rehearsals = Vec::new();
    for pf in first.part_files() {
        let Some(src) = sources.get(pf.file()) else {
            continue;
        };
        if built.contains_key(pf.file()) {
            continue;
        }
        let failure = |why: String, its_own: Vec<Failure>| Failure::Part {
            name: pf.name().to_owned(),
            file: pf.file().to_owned(),
            why,
            failures: its_own,
        };
        // a part's choice points are settled in its own build, never across
        // the sub-assembly boundary; the budget is the whole build's
        let sub = assemblies.contains(pf.file());
        let o = if sub {
            // a sub-assembly: built as an assembly of its own, its parts read
            // relative to it
            let at = base.join(pf.file());
            let own_base = at.parent().unwrap_or(base);
            build(
                src,
                &check(src, lexicon),
                lexicon,
                own_base,
                kernel,
                &part_dir(out_dir, pf.file()),
                budget,
            )
        } else {
            rehearse(
                src,
                &check(src, lexicon),
                Some(pf.file()),
                kernel,
                &part_dir(out_dir, pf.file()),
                budget,
            )
        };
        if let Some(r) = o.rehearsal() {
            rehearsals.push(r.clone());
        }
        built.insert(pf.file(), o.status());
        let facts = if sub {
            sub_facts(&o, src)
        } else {
            part_facts(&o, src)
        };
        match facts {
            Some(facts) => {
                parts.insert(pf.file().to_owned(), facts);
            }
            None if o.status() == Status::Failed => failures.push(failure(
                "its own build failed".to_owned(),
                o.failures().to_vec(),
            )),
            None => failures.push(failure(
                "its own build reported no body".to_owned(),
                Vec::new(),
            )),
        }
    }
    let rep = check_assembly(source, lexicon, &parts, &offers);
    let errors = check_errors(&rep);
    if !errors.is_empty() {
        failures.insert(0, Failure::Check(errors));
    }
    if !failures.is_empty() {
        return failed(rep, failures, 1);
    }
    // the assembly's own document: a link per instance, run in the kernel,
    // and what it reports of each held against the board's prediction
    let (instances, assembly, kernel_facts) = if rep.board().iter::<InstanceId>().is_empty() {
        (Vec::new(), None, None)
    } else {
        // a part's body in its document, or a sub-assembly's container in its
        let documents: BTreeMap<String, PartDocument> = parts
            .iter()
            .map(|(f, facts)| {
                let dir = part_dir(Path::new(""), f);
                let (document, body) = match facts.assembly {
                    Some(_) => ("Assembly.FCStd", CONTAINER),
                    None => ("Part.FCStd", BODY),
                };
                (
                    f.clone(),
                    PartDocument {
                        document: dir.join(document).to_string_lossy().into_owned(),
                        body: body.to_owned(),
                    },
                )
            })
            .collect();
        let asm = match lower_assembly(rep.board(), rep.program(), &documents) {
            Ok(a) => a,
            Err(e) => return failed(rep, vec![Failure::Lower(e)], 1),
        };
        let report = match kernel.run_assembly(&asm, out_dir) {
            Ok(r) => r,
            Err(RunError::SubstrateDrift(drift)) => {
                return failed(rep, vec![Failure::SubstrateDrift(drift)], 1);
            }
            Err(e) => return failed(rep, vec![Failure::Kernel(e.to_string())], 1),
        };
        match read(rep.board(), &asm, &report) {
            Ok((instances, assembly)) => {
                let k = facts_of(&instances, &assembly, &report);
                (instances, Some(assembly), Some(k))
            }
            Err(read_failures) => return failed(rep, read_failures, 1),
        }
    };
    // `Built` means the whole design is built: a part whose own build is
    // Partial, a tbd part, or any other open question makes it Partial
    let partial = built.values().any(|s| *s == Status::Partial);
    let status = if partial || !rep.queries().is_empty() {
        Status::Partial
    } else {
        Status::Built
    };
    Outcome {
        status,
        failures: Vec::new(),
        legal_moves: legal_moves(rep.board()),
        interfaces: interfaces(rep.board()),
        dimensions: dimensions(rep.board()),
        exports: Vec::new(),
        queries: rep.queries().to_vec(),
        kernel: kernel_facts,
        features: Vec::new(),
        problems: rep.problems().to_vec(),
        unpredicted: rep.unpredicted(),
        settled: rep.settled().to_vec(),
        errored: rep.errored().to_vec(),
        board: rep.into_board(),
        dof: Vec::new(),
        rounds: 1,
        rendered: None,
        topology: None,
        instances,
        assembly,
        rehearsal: crate::rehearse::merged(rehearsals, budget),
    }
}

/// Check a design without building anything (Law 5): a part as `check`
/// does; an assembly against the interfaces its parts' own files declare,
/// read relative to `base`, so a mate that does not fit, over-constrains or
/// closes a loop is found before any kernel runs. A part file that cannot be
/// read leaves its interfaces unknown here; its build says why.
pub fn check_design(source: &str, lexicon: &Lexicon, base: &Path) -> Checked {
    let first = check(source, lexicon);
    if first.part_files().is_empty() {
        return first;
    }
    let offers = read_parts(&first, lexicon, base, &[]).offers;
    check_assembly(source, lexicon, &Parts::new(), &offers)
}

/// Whether a checked design is an assembly: it names parts made in files of
/// their own, or places instances.
pub(crate) fn is_assembly(rep: &Checked) -> bool {
    !rep.part_files().is_empty() || !rep.board().iter::<InstanceId>().is_empty()
}

/// The problems that refuse a build: errors, and the explicit gaps refused.
fn check_errors(rep: &Checked) -> Vec<Problem> {
    rep.problems()
        .iter()
        .filter(|p| p.is_error() || is_gap_refusal(p))
        .cloned()
        .collect()
}

/// The part files an assembly names, read: each one's source and what it
/// offers, by the file as written; which of them are sub-assemblies; and the
/// failures.
struct Read {
    sources: BTreeMap<String, String>,
    offers: Offers,
    assemblies: BTreeSet<String>,
    failures: Vec<Failure>,
}

/// Each part's own file, read and checked: its source and the interfaces it
/// declares, by the file as written. A file that names parts of its own is a
/// sub-assembly: what it offers is what it exposes outward from its
/// instances, checked against its own parts' files, read relative to it. A
/// file that cannot be read, whose own parts fail, or that names itself
/// through its parts (`within`, the sub-assemblies being read) is a failure.
fn read_parts(first: &Checked, lexicon: &Lexicon, base: &Path, within: &[PathBuf]) -> Read {
    let mut read = Read {
        sources: BTreeMap::new(),
        offers: Offers::new(),
        assemblies: BTreeSet::new(),
        failures: Vec::new(),
    };
    for pf in first.part_files() {
        if read.sources.contains_key(pf.file()) {
            continue;
        }
        let failure = |why: String, its_own: Vec<Failure>| Failure::Part {
            name: pf.name().to_owned(),
            file: pf.file().to_owned(),
            why,
            failures: its_own,
        };
        let path = base.join(pf.file());
        let src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                read.failures.push(failure(
                    format!("cannot read {}: {e}", path.display()),
                    Vec::new(),
                ));
                continue;
            }
        };
        let own = check(&src, lexicon);
        if is_assembly(&own) {
            let at = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if within.contains(&at) {
                read.failures.push(failure(
                    "it names itself through its parts: a sub-assembly holds what it is made of, not itself"
                        .to_owned(),
                    Vec::new(),
                ));
                continue;
            }
            let mut inside = within.to_vec();
            inside.push(at);
            let own_base = path.parent().unwrap_or(base);
            let theirs = read_parts(&own, lexicon, own_base, &inside);
            if !theirs.failures.is_empty() {
                read.failures.push(failure(
                    "its own parts could not be read".to_owned(),
                    theirs.failures,
                ));
                continue;
            }
            let exposed = check_assembly(&src, lexicon, &Parts::new(), &theirs.offers).offers();
            read.offers.insert(pf.file().to_owned(), exposed);
            read.assemblies.insert(pf.file().to_owned());
        } else {
            read.offers.insert(pf.file().to_owned(), own.offers());
        }
        read.sources.insert(pf.file().to_owned(), src);
    }
    read
}

/// The state of an instance lowered to no object (a `tbd` part with no
/// envelope, cad-asm-001 ruling 2): the kernel has nothing of it to report.
const PENDING: &str = "pending";

/// The common volume, in mm³, above which two placed shapes interfere: the
/// report's four places.
const INTERFERENCE_TOL: f64 = 1e-3;

/// How near the kernel's box for a link is to the board's, in mm: the
/// report's four places.
const BOX_TOL: f64 = 1e-3;

/// How near a link's volume is to its part's, in mm³: the report's four
/// places, and a turned shape's rounding.
fn volume_tol(v: f64) -> f64 {
    1e-3 + v.abs() * 1e-9
}

/// What the kernel reported of the assembly's links, held against what the
/// board predicts: each link's state, its box (exact for a turn by quarters
/// about an axis, else within the box the part's corners reach), its volume
/// (a made part's), how many there are and their total volume. Every
/// difference is a failure, named.
fn read(
    board: &Board,
    asm: &Assembly,
    report: &Report,
) -> Result<(Vec<InstanceFacts>, AssemblyFacts), Vec<Failure>> {
    let mut failures = Vec::new();
    let mut out = Vec::new();
    let differs =
        |name: &str, what: &'static str, predicted: String, reported: String| Failure::Instance {
            name: name.to_owned(),
            what,
            predicted,
            reported,
        };
    let ids = board.iter::<InstanceId>();
    // one link for each instance that lowered to an object
    let count: Option<usize> = report.get("assembly.links").and_then(|n| n.parse().ok());
    if count != Some(asm.links.len()) {
        failures.push(differs(
            "assembly",
            "instances",
            asm.links.len().to_string(),
            format!("{count:?}"),
        ));
    }
    let (mut total, mut predicted_total) = (0.0, 0.0);
    for id in ids.iter().copied() {
        let (Some(i), Some(p)) = (board.get(id), board.part_of(id).and_then(|p| board.get(p)))
        else {
            continue;
        };
        let Some(link) = asm.links.iter().find(|l| l.instance == i.name()) else {
            // lowered to no object: counted, pending, nothing to read back
            out.push(InstanceFacts {
                name: i.name().to_owned(),
                part: p.name().to_owned(),
                tbd: p.is_tbd(),
                placement: i.placement(),
                state: PENDING.to_owned(),
                bbox: None,
                volume: None,
            });
            continue;
        };
        let key = |what: &str| format!("link.{}.{what}", link.name);
        let state = report.get(&key("state")).cloned().unwrap_or_default();
        if state != "ok" {
            failures.push(differs(i.name(), "state", "ok".to_owned(), state.clone()));
        }
        let bbox = report.get(&key("bbox")).and_then(|b| bounds(b));
        let volume: Option<f64> = report.get(&key("volume")).and_then(|v| v.parse().ok());
        let prediction = board.predict_instance(id);
        if let Some(predicted) = prediction {
            let agrees = bbox.is_some_and(|b| {
                if predicted.exact() {
                    predicted.bbox().same(b, BOX_TOL)
                } else {
                    predicted.bbox().holds(b, BOX_TOL)
                }
            });
            if !agrees {
                failures.push(differs(
                    i.name(),
                    if predicted.exact() {
                        "bounding box"
                    } else {
                        "bounding box (within)"
                    },
                    format!("{:?}", predicted.bbox()),
                    format!("{bbox:?}"),
                ));
            }
            if let Some(pv) = predicted.volume() {
                // a sub-assembly's link shows its placeholders too: the
                // total is of made parts
                let shown = match p.source() {
                    PartSource::Made { facts: Some(f), .. } => {
                        f.assembly.as_ref().map_or(0.0, |a| a.placeholders)
                    }
                    PartSource::Made { facts: None, .. } | PartSource::Tbd { .. } => 0.0,
                };
                match volume {
                    Some(v) if (v - pv).abs() <= volume_tol(pv) => {
                        total += v - shown;
                        predicted_total += pv - shown;
                    }
                    other => failures.push(differs(
                        i.name(),
                        "volume",
                        pv.to_string(),
                        format!("{other:?}"),
                    )),
                }
            }
        }
        out.push(InstanceFacts {
            name: i.name().to_owned(),
            part: p.name().to_owned(),
            tbd: p.is_tbd(),
            placement: i.placement(),
            state,
            bbox,
            volume,
        });
    }
    if failures.is_empty() && (total - predicted_total).abs() > volume_tol(predicted_total) {
        failures.push(differs(
            "assembly",
            "total volume",
            predicted_total.to_string(),
            total.to_string(),
        ));
    }
    // interference, a pair at a time, of the links with a shape: clear by
    // bounds where the lowering held their boxes apart, else the kernel's
    let shaped: Vec<(&cad_lower::api::Link, bool)> = asm
        .links
        .iter()
        .map(|l| (l, matches!(l.target, LinkTarget::Placeholder(_))))
        .collect();
    let mut interference = Vec::new();
    for (i, (x, xe)) in shaped.iter().enumerate() {
        for (j, (y, ye)) in shaped.iter().enumerate().skip(i.saturating_add(1)) {
            let envelope = *xe || *ye;
            if !asm.asked.contains(&(i, j)) {
                interference.push(InterferenceFacts {
                    a: x.instance.clone(),
                    b: y.instance.clone(),
                    volume: None,
                    clear_by_bounds: true,
                    interferes: false,
                    envelope,
                });
                continue;
            }
            let key = format!("common.{}.{}", x.name, y.name);
            match report.get(&key).and_then(|v| v.parse::<f64>().ok()) {
                Some(v) => interference.push(InterferenceFacts {
                    a: x.instance.clone(),
                    b: y.instance.clone(),
                    volume: Some(v),
                    clear_by_bounds: false,
                    interferes: v > INTERFERENCE_TOL,
                    envelope,
                }),
                None => failures.push(differs(
                    &x.instance,
                    "interference",
                    format!("a common volume with `{}`", y.instance),
                    "none reported".to_owned(),
                )),
            }
        }
    }
    if failures.is_empty() {
        Ok((
            out,
            AssemblyFacts {
                instances: ids.len(),
                volume: total,
                mates: mates(board),
                dof: ledger(board),
                interference,
                bom: board
                    .iter::<BomId>()
                    .first()
                    .and_then(|b| board.get(*b))
                    .map(|b| b.items().to_vec()),
            },
        ))
    } else {
        Err(failures)
    }
}

/// The mates, in the order written, with their fits: `solved` where the
/// solver placed the instance they hold.
pub(crate) fn mates(board: &Board) -> Vec<MateFacts> {
    let solved: Vec<&str> = board
        .mobility()
        .iter()
        .filter(|m| board.get(m.instance()).is_some_and(|i| i.solved()))
        .flat_map(|m| m.mates().to_vec())
        .filter_map(|id| board.get(id).map(|m| m.name()))
        .collect();
    let end = |e: &cad_board::api::MateEnd| {
        let name = board.get(e.instance()).map_or("?", |i| i.name());
        format!("{name}.{}", e.interface().name)
    };
    board
        .iter::<MateId>()
        .into_iter()
        .filter_map(|id| board.get(id))
        .map(|m| {
            let [a, b] = m.ends();
            MateFacts {
                name: m.name().to_owned(),
                mating: m.mating().name(),
                ends: [end(a), end(b)],
                state: if board.mate_pending(m) {
                    "pending"
                } else if solved.contains(&m.name()) {
                    "solved"
                } else {
                    "mated"
                },
                fit: m.fit().map(|f| match f {
                    Ok(report) => report.describe(),
                    Err(open) => open.clone(),
                }),
            }
        })
        .collect()
}

/// The assembly's DoF ledger, from the board: the counts, the mobility after
/// each mate, and each instance's freedom left.
pub(crate) fn ledger(board: &Board) -> AssemblyDofFacts {
    let dof = board.assembly_dof();
    let (instances, grounded, removed) = dof.counts();
    let name = |i: InstanceId| board.get(i).map_or("?", |i| i.name()).to_owned();
    let mates = board.iter::<MateId>();
    let pending = mates
        .iter()
        .filter_map(|m| board.get(*m))
        .filter(|m| board.mate_pending(m))
        .count();
    AssemblyDofFacts {
        instances,
        grounded,
        removed,
        mobility: dof.mobility(),
        pending: u32::try_from(pending).unwrap_or(u32::MAX),
        after: board
            .mobility_after_each_mate()
            .into_iter()
            .map(|(m, n)| (board.get(m).map_or("?", |m| m.name()).to_owned(), n))
            .collect(),
        each: board
            .mobility()
            .iter()
            .map(|m| InstanceDofFacts {
                name: name(m.instance()),
                dof: m.dof(),
                freedoms: m.freedoms().to_vec(),
                pending: m.pending(),
            })
            .collect(),
        note: NECESSARY_NOT_SUFFICIENT,
    }
}

/// `f` of the two points, axis by axis.
fn each(p: [f64; 3], q: [f64; 3], f: impl Fn(f64, f64) -> f64) -> [f64; 3] {
    let ([px, py, pz], [qx, qy, qz]) = (p, q);
    [f(px, qx), f(py, qy), f(pz, qz)]
}

/// The kernel's facts of an assembly as a whole: valid (every link agreed),
/// the links with a shape, the made parts' total volume, the box all the
/// shapes fill, and the run's version, worker, stderr and substrate.
fn facts_of(instances: &[InstanceFacts], a: &AssemblyFacts, r: &Report) -> KernelFacts {
    let boxes: Vec<BoundingBox> = instances.iter().filter_map(|i| i.bbox).collect();
    let union = boxes.iter().copied().reduce(|p, q| BoundingBox {
        min: each(p.min, q.min, f64::min),
        max: each(p.max, q.max, f64::max),
    });
    KernelFacts {
        valid: true,
        solids: u32::try_from(boxes.len()).unwrap_or(u32::MAX),
        volume: a.volume,
        bbox: union.map_or([0.0; 3], |b| each(b.max, b.min, |hi, lo| hi - lo)),
        bounds: union,
        version: r.get("kernel.version").cloned(),
        worker: r.get("kernel.worker").cloned().unwrap_or_default(),
        stderr: r.get("kernel.stderr").cloned().unwrap_or_default(),
        substrate: substrate_facts(r),
    }
}
