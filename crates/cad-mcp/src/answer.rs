//! The answers, shaped as JSON values from the typed results.

use cad_board::api::core::{Moves, Ops};
use cad_board::api::{
    assembly::{
        BomItemFacts, BoundingBox, CylinderSite, InstanceId, InterfaceGeometry, PartSource,
    },
    board::{Board, ChoiceId, Facts, PartId, Word},
    core::{Cursor, Standing},
    ledger::{Euler, KernelProfile},
    select::{RefId, Resolution},
    shape::FrameOrigin,
};
use cad_engine::api::outcome::{
    AssemblyFacts, ChoiceFacts, DimensionFacts, Executor, Failure, ForkFacts, InstanceFacts,
    InterfaceFacts, Move, Outcome, SketchDof, Source, Status, StepRecord, Verdict,
};
use cad_vocab::api::{
    brief::{
        domain::domain_delta,
        print::{delta, printed, printed_beside_later},
        sheet::sheets as drawn_sheets,
    },
    check::{ErroredSketch, Problem, QUERY_CODE, QueryItem, Report},
    lexicon::Vocab,
    program::Item,
};
use serde_json::{Map, Value, json};

pub(crate) fn word(w: Word) -> &'static str {
    w.name()
}

pub(crate) fn vocabulary(words: &[Vocab]) -> Value {
    let words: Vec<Value> = words
        .iter()
        .map(|w| {
            json!({
                "word": w.name,
                "domain": w.domain,
                "signature": w.signature,
                "gloss": w.gloss,
                "example": w.example,
                "binds": w.binds.map(word),
            })
        })
        .collect();
    json!({ "words": words })
}

pub(crate) fn problem(p: &Problem) -> Value {
    json!({
        "severity": if p.is_error() { "error" } else { "warning" },
        "code": p.kind.code(),
        "message": p.kind.message(),
        "line": p.loc.line,
        "column": p.loc.col,
        "end_line": p.loc.end_line,
        "end_column": p.loc.end_col,
    })
}

/// Every sketch on the board, with the degrees of freedom its ledger counts.
pub(crate) fn sketches(board: &Board, errored: &[ErroredSketch]) -> Vec<Value> {
    let ok = board.names().into_iter().filter_map(|name| {
        let dof = board.sketch_dof(board.find(name)?)?;
        let (geometry, constraints) = dof.counts();
        Some(json!({
            "sketch": name,
            "geometry_dof": geometry,
            "constraint_dof": constraints,
            "dof": dof.remaining(),
            "state": "Checked",
            "ledger": format!("{:?}", dof.check()),
        }))
    });
    // a sketch that errored is on no board: its state and the first problem's code stand in for DoF
    let bad = errored.iter().map(|e| {
        json!({
            "sketch": e.name(),
            "state": "Errored",
            "code": e.code(),
            "line": e.loc().line,
            "column": e.loc().col,
        })
    });
    ok.chain(bad).collect()
}

/// Put the solver's DoF beside the ledger's, for the sketches the kernel ran.
fn with_solver(mut list: Vec<Value>, dof: &[SketchDof]) -> Vec<Value> {
    for entry in &mut list {
        let found = dof
            .iter()
            .find(|d| entry["sketch"].as_str() == Some(d.label.as_str()));
        if let Some(d) = found {
            entry["solver_dof"] = json!(d.solver);
        }
    }
    list
}

/// Every reference on the board, what it asks, and what became of it.
pub(crate) fn references(board: &Board) -> Vec<Value> {
    board
        .iter::<RefId>()
        .into_iter()
        .map(|id| {
            let (state, elements) = match board.resolution(id) {
                // a re-exposed interface stands as its instance's part's does
                None => match board.standing(id) {
                    Some(Standing::Resolved) => ("Resolved", Value::Null),
                    Some(Standing::Ambiguous) => ("Ambiguous", Value::Null),
                    Some(Standing::Lost) => ("Lost", Value::Null),
                    Some(Standing::Pending) => ("Pending", Value::Null),
                    None => ("Unresolved", Value::Null),
                },
                Some(Resolution::Resolved(s)) => (
                    "Resolved",
                    json!(s.names().iter().map(|n| n.as_str()).collect::<Vec<_>>()),
                ),
                Some(Resolution::Ambiguous(c)) => (
                    "Ambiguous",
                    json!(
                        c.as_slice()
                            .iter()
                            .map(|s| s.names().iter().map(|n| n.as_str()).collect::<Vec<_>>())
                            .collect::<Vec<_>>()
                    ),
                ),
                Some(Resolution::Lost(_)) => ("Lost", Value::Null),
                Some(Resolution::Pending(_)) => ("Pending", Value::Null),
            };
            json!({
                "reference": board.describe_ref(id),
                "state": state,
                "elements": elements,
                "detail": board.describe_resolution(id),
            })
        })
        .collect()
}

/// A hole in the design as an information diagnostic at its span, so the
/// editor shows it inline (cad-ref-004 ruling 6).
fn query_diagnostic(q: &QueryItem) -> Value {
    json!({
        "severity": "info",
        "code": QUERY_CODE,
        "message": q.message(),
        "line": q.loc.line,
        "column": q.loc.col,
        "end_line": q.loc.end_line,
        "end_column": q.loc.end_col,
    })
}

pub(crate) fn check(
    problems: &[Problem],
    queries: &[QueryItem],
    board: &Board,
    errored: &[ErroredSketch],
    unpredicted: usize,
) -> Value {
    let errors = problems.iter().filter(|p| p.is_error()).count();
    let mut diagnostics: Vec<(u32, u32, Value)> = problems
        .iter()
        .map(|p| (p.loc.line, p.loc.col, problem(p)))
        .chain(
            queries
                .iter()
                .map(|q| (q.loc.line, q.loc.col, query_diagnostic(q))),
        )
        .collect();
    diagnostics.sort_by_key(|(line, col, _)| (*line, *col));
    json!({
        "ok": errors == 0,
        "errors": errors,
        "diagnostics": diagnostics.into_iter().map(|(_, _, d)| d).collect::<Vec<_>>(),
        "queries": queries.iter().map(query).collect::<Vec<_>>(),
        "sketches": sketches(board, errored),
        "references": references(board),
        "unpredicted": unpredicted,
    })
}

/// The check's answer on a brief standing by itself (T8.8, cad-core-050):
/// under `brief`, the report `scripts/check-brief.sh` prints, word for word
/// (a limit not met is in it, and leaves `ok` as it was), or the refusal. A
/// source that is no brief is answered as before. A brief that checks has its
/// sheets named under `brief_sheets`, one per state and alternative; the
/// drawing itself is `render`'s to give (cad-core-052).
///
/// `vs` is the text of the V&S the product names, where the server read it
/// (cad-core-056); `domain` the domain the design names, read and checked
/// by the server, beside the brief and within the project (cad-core-079);
/// `later` a later version of it beside it, as the design would name it
/// (cad-core-080, cad-core-081).
pub(crate) fn on_brief(
    mut answer: Value,
    report: &Report,
    vs: Option<&str>,
    domain: Option<&Report>,
    later: Option<&str>,
) -> Value {
    if report.concept().is_none() {
        return answer;
    }
    let checks = printed_beside_later(report, vs, domain, later);
    let named: Option<Vec<String>> = match (&checks, report.concept()) {
        (Ok(_), Some(c)) => Some(drawn_sheets(c).into_iter().map(|(name, _)| name).collect()),
        _ => None,
    };
    let text = checks.unwrap_or_else(|refused| refused);
    if let Some(o) = answer.as_object_mut() {
        o.insert("brief".to_owned(), json!(text));
        if let Some(named) = named {
            o.insert("brief_sheets".to_owned(), json!(named));
        }
    }
    answer
}

/// The delta asked of a brief standing by itself (cad-core-061), as
/// `scripts/check-brief.sh --against` prints it: `named` is the text of the
/// V&S its product names where the server read it, `against` the text of
/// the version given and `against_name` its path. A brief that names a V&S
/// not read has no delta, and says so; a refused brief answers its refusal.
pub(crate) fn brief_delta(
    report: &Report,
    named: Option<&str>,
    against: &str,
    against_name: &str,
    in_full: bool,
) -> String {
    let names = report.concept().and_then(|c| c.vision_and_scope());
    if let (Some(v), None, Ok(_)) = (names, named, printed(report, None)) {
        return format!("no delta\n  `{v}`, the V&S the brief names, is not found beside it\n");
    }
    delta(report, named.unwrap_or(""), against, against_name)
        .map(|d| d.printed(None, in_full))
        .unwrap_or_else(|refused| refused)
}

/// The delta asked of a design against another version of the domain it
/// names (cad-core-080), as `scripts/check-brief.sh --against <domain.cad>`
/// prints it: `named` the domain it names, read and checked by the server
/// where it was found, `against` the version given, checked, and
/// `against_name` its path; `path` is where the design or domain asked is
/// (cad-core-097: the later version by its file's name reads as it is). A
/// design whose domain was not read has no delta,
/// and says so; a refused design answers its refusal.
pub(crate) fn domain_delta_of(
    report: &Report,
    path: &str,
    named: Option<&Report>,
    against: &Report,
    against_name: &str,
) -> String {
    let names = report.concept().and_then(|c| c.domain());
    match (names, named) {
        (Some(d), None) => {
            format!("no delta\n  `{d}`, the domain the design names, is not found beside it\n")
        }
        // a design naming no domain is answered why there is no delta
        (_, Some(n)) => domain_delta(report, path, n, against, against_name).unwrap_or_else(|r| r),
        (None, None) => {
            domain_delta(report, path, against, against, against_name).unwrap_or_else(|r| r)
        }
    }
}

/// `render` on a brief (cad-core-052): the SVG of the sheet named, or why
/// there is none: the brief's refusal, or the names it does have. `None`
/// where the source is no brief.
pub(crate) fn brief_sheet(report: &Report, name: &str) -> Option<Result<String, String>> {
    let concept = report.concept()?;
    Some(printed(report, None).and_then(|_| {
        let mut sheets = drawn_sheets(concept);
        match sheets.iter().position(|(n, _)| n == name) {
            Some(at) => Ok(sheets.swap_remove(at).1),
            None => {
                let names: Vec<&str> = sheets.iter().map(|(n, _)| n.as_str()).collect();
                Err(format!(
                    "no sheet {name}: the brief's sheets are {}",
                    names.join(", ")
                ))
            }
        }
    }))
}

/// The check's answer on a profile it was asked for: the profile named, and
/// what the board predicts of each feature on it (T5.4a box v). A feature the
/// board cannot predict has no line.
pub(crate) fn on_profile(mut answer: Value, profile: KernelProfile, report: &Report) -> Value {
    let board = report.board();
    let predicted: Vec<Value> = report
        .program()
        .items()
        .iter()
        .filter_map(|i| match i {
            Item::Feature(f) => Some(f.label()),
            Item::Sketch(_) => None,
        })
        .filter_map(|label| {
            let f = board.postcondition(board.find(label)?).ok()?;
            Some(json!({ "feature": label, "facts": facts(f) }))
        })
        .collect();
    if let Some(o) = answer.as_object_mut() {
        o.insert("profile".to_owned(), json!(profile.name()));
        o.insert("predicted".to_owned(), json!(predicted));
    }
    answer
}

fn euler(e: Euler) -> Value {
    json!({
        "vertices": e.vertices, "edges": e.edges, "faces": e.faces,
        "loops": e.loops, "shells": e.shells, "genus": e.genus,
    })
}

fn facts(f: Facts) -> Value {
    json!({ "solids": f.solids, "euler": euler(f.euler) })
}

fn failure(f: &Failure) -> Value {
    let (kind, feature) = match f {
        Failure::Lexicon(_) => ("lexicon", None),
        Failure::Check(_) => ("check", None),
        Failure::Lower(_) => ("lower", None),
        Failure::Kernel(_) => ("kernel", None),
        Failure::SubstrateDrift(drift) => ("substrate_drift", drift.first().cloned()),
        Failure::Sketch { label, .. } => ("sketch", Some(label.clone())),
        Failure::Frame { label, .. } => ("frame", Some(label.clone())),
        Failure::Feature { label, .. } => ("feature", Some(label.clone())),
        Failure::Body { at, .. } => ("body", at.clone()),
        Failure::NoCounts { label } => ("no_counts", Some(label.clone())),
        Failure::Unbalanced { label, .. } => ("unbalanced", Some(label.clone())),
        Failure::Mismatch { feature, .. } => ("mismatch", Some(feature.clone())),
        Failure::StepContradicts { feature, .. } => ("step_contradicts", Some(feature.clone())),
        Failure::Unsettled(names) => ("unsettled", names.first().cloned()),
        Failure::Drawing { label, .. } => ("drawing", Some(label.clone())),
        Failure::Export { path, .. } => ("export", Some(path.clone())),
        Failure::DimensionMismatch { dimension, .. } => {
            ("dimension_mismatch", Some(dimension.clone()))
        }
        Failure::Read { path, .. } => ("read", Some(path.clone())),
        Failure::Part { name, .. } => ("part", Some(name.clone())),
        Failure::Instance { name, .. } => ("instance", Some(name.clone())),
        Failure::NoSurvivor { choice, .. } => ("no_survivor", Some(choice.clone())),
        Failure::LoopOpen { mate, .. } => ("loop_open", Some(mate.clone())),
        Failure::RehearsalBudget { choice, .. } => ("rehearsal_budget", Some(choice.clone())),
    };
    let mut v = Map::new();
    v.insert("kind".to_owned(), json!(kind));
    v.insert("feature".to_owned(), json!(feature));
    v.insert("detail".to_owned(), json!(format!("{f:?}")));
    if let Failure::Mismatch {
        predicted,
        reported,
        ..
    } = f
    {
        v.insert("predicted".to_owned(), facts(*predicted));
        v.insert("reported".to_owned(), facts(*reported));
    }
    // a part's own build's failures, each as its own
    if let Failure::Part {
        file,
        why,
        failures,
        ..
    } = f
    {
        v.insert("file".to_owned(), json!(file));
        v.insert("why".to_owned(), json!(why));
        v.insert(
            "failures".to_owned(),
            json!(failures.iter().map(failure).collect::<Vec<_>>()),
        );
    }
    Value::Object(v)
}

/// A step's class and conditions (cad-core-004 ruling 5).
fn record(r: &StepRecord) -> Value {
    json!({
        "kind": r.kind(),
        "profile": r.profile(),
        "extent": r.extent(),
        "placed": r.placed(),
        "length": r.length(),
        // the ratios across a wall (cad-core-007 ruling 6)
        "across_wall": r.across_wall(),
        "depth_over_thickness": r.depth_over_thickness(),
        "hole_over_wall": r.hole_over_wall(),
    })
}

fn moves(ms: &[Move]) -> Vec<Value> {
    ms.iter()
        .map(|m| json!({ "word": word(m.word), "depends_on": m.depends_on }))
        .collect()
}

pub(crate) fn build(o: &Outcome) -> Value {
    json!({
        "status": status(o.status()),
        "failures": o.failures().iter().map(failure).collect::<Vec<_>>(),
        "diagnostics": o.problems().iter().map(problem).collect::<Vec<_>>(),
        "sketches": with_solver(sketches(o.board(), o.errored()), o.dof()),
        "features": o.features().iter().map(|f| json!({
            "feature": f.label,
            "facts": facts(f.facts),
            "source": match f.source { Source::Predicted => "predicted", Source::Settled => "settled" },
            // the step's class and conditions (cad-core-004 ruling 5)
            "record": record(&f.record),
        })).collect::<Vec<_>>(),
        // an assembly's parts' own steps, each under the names of the parts
        // that hold it (cad-core-009 ruling 1)
        "part_features": o.part_features().iter().map(|(part, f)| json!({
            "part": part,
            "feature": f.label,
            "source": match f.source { Source::Predicted => "predicted", Source::Settled => "settled" },
            "record": record(&f.record),
        })).collect::<Vec<_>>(),
        "volume": o.kernel().map(|k| k.volume),
        "bbox": o.kernel().map(|k| k.bbox),
        "valid": o.kernel().map(|k| k.valid),
        "solids": o.kernel().map(|k| k.solids),
        "kernel_version": o.kernel().and_then(|k| k.version.clone()),
        "worker": o.kernel().map(|k| k.worker.clone()),
        // the worker's process and how many the server has started: two
        // builds in one session show the one worker (cad-asm-000 ruling 4)
        "worker_pid": o.kernel().and_then(|k| k.worker_pid),
        "worker_starts": o.kernel().and_then(|k| k.worker_starts),
        "stderr": o.kernel().map(|k| k.stderr.clone()),
        // the header: the substrate the run stood on (V&S Substrate change detection)
        "substrate": o.kernel().and_then(|k| k.substrate.as_ref()).map(|s| json!({
            "kernel": s.kernel,
            "revision": s.revision,
            "occt": s.occt,
            "set_hash": s.set_hash,
            "schema": s.schema,
            "pinned": s.pinned,
            "drift": s.drift,
            "chain_drift": s.chain_drift,
        })),
        "references": references(o.board()),
        "unpredicted": o.unpredicted(),
        "settled": o.settled(),
        "legal_moves": moves(o.legal_moves()),
        // a reference still Ambiguous: its candidates, lettered as `render`
        // balloons them, each with the selectors that pick it alone, the
        // text to write back (V&S Selection, layer 3)
        "candidates": o.candidates().iter().map(|c| json!({
            "letter": c.letter(),
            "reference": c.reference(),
            "elements": c.elements(),
            "picks": c.picks(),
        })).collect::<Vec<_>>(),
        "interfaces": o.interfaces().iter().map(interface).collect::<Vec<_>>(),
        "queries": o.queries().iter().map(query).collect::<Vec<_>>(),
        "dimensions": o.dimensions().iter().map(dimension).collect::<Vec<_>>(),
        "exports": o.exports().iter().map(|e| json!({
            "of": e.of,
            "format": e.format,
            "path": e.path,
            "executor": match e.executor { Executor::Headless => "headless", Executor::Gui => "gui" },
            "bytes": e.bytes,
        })).collect::<Vec<_>>(),
        // an assembly: each instance with its link's facts, and the whole
        "instances": o.instances().iter().map(instance).collect::<Vec<_>>(),
        "assembly": o.assembly().map(assembly),
        // rehearsal at the choice points (V&S: Limits on rehearsal)
        "choices": o.rehearsal().map(|r| r.choices.iter().map(choice).collect::<Vec<_>>()),
        "forks": o.rehearsal().map(|r| r.forks.iter().map(fork).collect::<Vec<_>>()),
        "rehearsal_budget": o.rehearsal().map(|r| format!("{}/{}", r.budget.0, r.budget.1)),
        // every build's kernel calls against its budget, and the rounds
        // answered from an earlier run of the same content (cad-asm-003
        // rulings 4 and 5)
        // the liveness ledger beside the three (T4.2): how the references
        // and interfaces stand, the steps the kernel settled and why, the
        // kernel calls and the wall-clock
        "liveness": json!({
            "resolved": o.liveness().resolved,
            "ambiguous": o.liveness().ambiguous,
            "lost": o.liveness().lost,
            "pending": o.liveness().pending,
            "needs_rehearsal": o.liveness().needs_rehearsal.iter().map(|(step, why)| json!({
                "step": step,
                "why": why,
            })).collect::<Vec<_>>(),
            "kernel_calls": o.liveness().kernel_calls,
            "wall_clock_ms": o.liveness().wall_clock_ms,
        }),
        "kernel_budget": format!("{}/{}", o.budget().used, o.budget().limit),
        // a design of alternatives spends the budget per variant; its total
        "kernel_calls_design": o.budget().total,
        "shared_rounds": o.budget().shared,
        "repeated_rounds": o.budget().repeated,
        "kept_rounds": o.budget().kept,
        "rounds": o.rounds(),
        // the brief's verdicts, each statement and each realised instance in
        // each state it holds in (T8.10, cad-core-058); and each state's
        // frame, alternatives drawn, paths not drawn and instances answering
        // to no path
        "brief": verdicts(o),
        "realised": realised(o),
    })
}

/// The brief's verdicts, each statement and each realised instance in each
/// state it holds in (T8.10, cad-core-058).
fn verdicts(o: &Outcome) -> Vec<Value> {
    o.brief()
        .iter()
        .map(|v| {
            json!({
                "statement": v.statement,
                "state": v.state,
                "verdict": match v.verdict {
                    Verdict::Met => "met",
                    Verdict::NotMet => "not met",
                    Verdict::NotYetTestable => "not yet testable",
                },
                "figure": v.figure,
                "bound": v.bound,
                "by": v.by,
                "reason": v.reason,
            })
        })
        .collect()
}

/// Each state's frame, alternatives drawn, paths not drawn and instances
/// answering to no path, where the design realises its brief (cad-core-058).
fn realised(o: &Outcome) -> Vec<Value> {
    o.realised()
        .iter()
        .map(|r| {
            json!({
                "state": r.state,
                "frame": r.frame,
                "from": r.from,
                "draws": r.draws,
                "not_drawn": r.not_drawn,
                "answers_to_no_path": r.unanswered,
            })
        })
        .collect()
}

/// A choice point: its alternatives, the one chosen, and what refuted the others.
fn choice(c: &ChoiceFacts) -> Value {
    json!({
        "choice": c.name,
        "step": c.step,
        "part": c.part,
        "alternatives": c.alternatives,
        "chosen": c.chosen.and_then(|n| c.alternatives.get(n)),
        "refutations": c.refutations.iter().map(|(a, why)| json!({
            "alternative": a,
            "refuted_by": why,
        })).collect::<Vec<_>>(),
    })
}

/// A fork played, with its facts: chosen, or kept as evidence.
fn fork(f: &ForkFacts) -> Value {
    json!({
        "alternatives": f.alternatives,
        "verified": f.verified,
        "chosen": f.chosen,
        "tier": f.tier,
        "refutation": f.refutation,
        "features": f.features.iter().map(|x| json!({
            "feature": x.label,
            "facts": facts(x.facts),
        })).collect::<Vec<_>>(),
        "volume": f.volume,
        "kernel_calls": f.kernel_calls,
        "shared_rounds": f.shared,
        "repeated_rounds": f.repeated,
    })
}

fn bounding(b: BoundingBox) -> Value {
    json!({ "min": b.min, "max": b.max })
}

fn instance(i: &InstanceFacts) -> Value {
    let p = i.placement;
    json!({
        "instance": i.name,
        "part": i.part,
        "tbd": i.tbd,
        "at": p.at(),
        "axis": p.axis(),
        "angle": p.angle(),
        "state": i.state,
        "bbox": i.bbox.map(bounding),
        "volume": i.volume,
    })
}

fn assembly(a: &AssemblyFacts) -> Value {
    json!({
        "instances": a.instances,
        "volume": a.volume,
        "mates": a.mates.iter().map(|m| json!({
            "mate": m.name,
            "mating": m.mating,
            "ends": m.ends,
            "state": m.state,
            "fit": m.fit,
        })).collect::<Vec<_>>(),
        "dof": {
            "instances": a.dof.instances,
            "grounded": a.dof.grounded,
            "removed": a.dof.removed,
            "mobility": a.dof.mobility,
            "pending": a.dof.pending,
            "after": a.dof.after.iter().map(|(m, n)| json!({ "mate": m, "mobility": n })).collect::<Vec<_>>(),
            "each": a.dof.each.iter().map(|i| json!({
                "instance": i.name,
                "dof": i.dof,
                "freedoms": i.freedoms,
                "pending": i.pending,
            })).collect::<Vec<_>>(),
            "note": a.dof.note,
        },
        "interference": a.interference.iter().map(|x| json!({
            "a": x.a,
            "b": x.b,
            "volume": x.volume,
            "clear_by_bounds": x.clear_by_bounds,
            "interferes": x.interferes,
            "envelope": x.envelope,
        })).collect::<Vec<_>>(),
        "bom": a.bom.as_deref().map(bom_items),
        "balloons": a.balloons.iter().map(|b| json!({
            "name": b.name,
            "view": b.view,
            "instance": b.instance,
            "item": b.item,
            "tip": b.tip,
            "bubble": b.bubble,
            "edge": b.edge,
        })).collect::<Vec<_>>(),
    })
}

/// A bill of materials' items: each with its number, the part, its file
/// (none for a tbd part), how many, tbd or made, its volume each, and for a
/// sub-assembly its own items nested.
fn bom_items(items: &[BomItemFacts]) -> Vec<Value> {
    items
        .iter()
        .map(|i| {
            json!({
                "item": i.item,
                "part": i.part,
                "file": i.file,
                "count": i.count,
                "tbd": i.tbd,
                "volume": i.volume,
                "nested": bom_items(&i.nested),
            })
        })
        .collect()
}

/// The `bom` answer: the bill of materials the design records, built (each
/// made part's volume its own build's); or, for an assembly that writes no
/// `bom`, its instances collected by part all the same, marked unrecorded.
pub(crate) fn bom(o: &Outcome) -> Value {
    let recorded = o.assembly().and_then(|a| a.bom.as_deref());
    let assembly = !o.board().iter::<InstanceId>().is_empty();
    let items = match recorded {
        Some(items) => Some(bom_items(items)),
        None if assembly => Some(bom_items(o.board().bill("bom").items())),
        None => None,
    };
    json!({
        "status": status(o.status()),
        "failures": o.failures().iter().map(failure).collect::<Vec<_>>(),
        "recorded": recorded.is_some(),
        "bom": items,
    })
}

fn site(c: &CylinderSite) -> Value {
    json!({
        "point": c.point,
        "direction": c.direction,
        "diameter": c.diameter,
        "length": c.length,
    })
}

fn geometry(g: &InterfaceGeometry) -> Value {
    match g {
        InterfaceGeometry::Cylinder(c) => json!({ "cylinder": site(c) }),
        InterfaceGeometry::Plane(p) => json!({ "plane": {
            "origin": p.origin,
            "normal": p.normal,
            "outline_edges": p.outline.len(),
        } }),
        InterfaceGeometry::Holes(h) => json!({ "holes": h.iter().map(site).collect::<Vec<_>>() }),
        InterfaceGeometry::Cone(c) => json!({ "cone": site(c) }),
    }
}

/// The parts on an assembly's board: each made one with the facts its own
/// build recorded (its interfaces with their geometry in its frame), each tbd
/// one with its envelope.
fn parts(board: &Board) -> Vec<Value> {
    board
        .iter::<PartId>()
        .into_iter()
        .filter_map(|id| board.get(id))
        .map(|p| match p.source() {
            PartSource::Made { file, facts } => json!({
                "part": p.name(),
                "file": file,
                "built": facts.is_some(),
                // a sub-assembly: what its own build recorded of it as one
                "sub_assembly": facts.as_ref().and_then(|f| f.assembly.as_ref()).map(|a| json!({
                    "instances": a.instances,
                    "mobility": a.mobility,
                    "placeholders": a.placeholders,
                })),
                "complete": facts.as_ref().map(|f| f.complete),
                "hash": facts.as_ref().map(|f| f.hash.clone()),
                "envelope": facts.as_ref().map(|f| bounding(f.envelope)),
                "volume": facts.as_ref().map(|f| f.volume),
                "interfaces": facts.as_ref().map(|f| f.interfaces.iter().map(|i| json!({
                    "interface": i.name,
                    "kind": i.kind.name(),
                    "nominal": i.nominal,
                    "fit": i.fit.map(|x| x.class()),
                    "geometry": i.geometry.as_ref().map(geometry),
                })).collect::<Vec<_>>()).unwrap_or_default(),
            }),
            PartSource::Tbd { envelope } => json!({
                "part": p.name(),
                "tbd": true,
                "envelope": envelope.map(|e| bounding(e.bbox())),
            }),
        })
        .collect()
}

/// A dimension on the drawing: where it is drawn, and its value predicted by
/// the board and read back from the kernel.
fn dimension(d: &DimensionFacts) -> Value {
    json!({
        "dimension": d.name,
        "view": d.view,
        "kind": d.kind,
        "resolution": d.resolution,
        "view_refs": d.view_refs,
        "refs": d.refs,
        "predicted": d.predicted,
        "measured": d.measured,
    })
}

fn status(s: Status) -> &'static str {
    match s {
        Status::Built => "built",
        Status::Partial => "partial",
        Status::Breached => "breached",
        Status::Failed => "failed",
    }
}

/// A hole in the design (Law 12): what holds it, what is missing, what would
/// fill it, what waits on it, and what the steps predicted past it hold while.
fn query(q: &QueryItem) -> Value {
    json!({
        "node": q.node,
        "missing": q.missing,
        "kind": q.kind,
        "fills": q.fills,
        "blocks": q.blocks,
        "holds_while": q.holds_while,
        "line": q.loc.line,
        "column": q.loc.col,
    })
}

/// Every hole in a source, as `check` lists them.
pub(crate) fn queries(qs: &[QueryItem]) -> Value {
    json!({ "queries": qs.iter().map(query).collect::<Vec<_>>() })
}

fn interface(i: &InterfaceFacts) -> Value {
    json!({
        "interface": i.name,
        "kind": i.kind,
        "nominal": i.nominal,
        "fit": i.fit,
        "reference": i.reference,
        "resolution": i.resolution,
        "resolved": i.resolved,
    })
}

/// The interfaces a part offers, with what became of each in the build.
pub(crate) fn interfaces(o: &Outcome) -> Value {
    json!({
        "status": status(o.status()),
        "interfaces": o.interfaces().iter().map(interface).collect::<Vec<_>>(),
        // an assembly's parts, each with the interfaces it brought
        "parts": parts(o.board()),
        "failures": o.failures().iter().map(failure).collect::<Vec<_>>(),
    })
}

pub(crate) fn legal_moves(
    board: &Board,
    at: Cursor,
    label: &str,
    hole: Option<&QueryItem>,
) -> Value {
    let ms: Vec<Move> = board
        .legal_moves(at)
        .into_iter()
        .map(|(w, deps)| Move {
            word: w,
            depends_on: deps
                .into_iter()
                .filter_map(|d| board.label(d).map(str::to_owned))
                .collect(),
        })
        .collect();
    let mut v = Map::new();
    v.insert("cursor".to_owned(), json!(label));
    v.insert("legal_moves".to_owned(), json!(moves(&ms)));
    v.insert("faces".to_owned(), json!(sketch_faces(board, at)));
    // a cursor inside a hole: the words that would fill it
    if let Some(q) = hole {
        v.insert("fills".to_owned(), query(q));
    }
    // a cursor at a choice point: the alternatives the author wrote fill it,
    // and nothing else (the runtime invents none)
    let at_choice = board
        .iter::<ChoiceId>()
        .into_iter()
        .filter_map(|c| board.get(c))
        .find(|c| c.name() == label || board.label(c.step()) == Some(label));
    if let Some(c) = at_choice {
        let written: Vec<String> = c
            .alternatives()
            .iter()
            .map(|a| match c.unit() {
                "diameter" => format!("Ø{a} mm"),
                "angle" => format!("{a} deg"),
                "count" => format!("{a} off"),
                _ => format!("{a} mm"),
            })
            .collect();
        v.insert(
            "fills".to_owned(),
            json!({
                "choice": c.name(),
                "step": board.label(c.step()),
                "kind": c.unit(),
                "fills": written,
            }),
        );
    }
    Value::Object(v)
}

/// Each face a sketch may be drawn on at the cursor (cad-core-007 ruling
/// 2), with the frame the board states for it from its lower-left corner,
/// or `needs-rehearsal` where it cannot: such a face is the kernel's to
/// frame, and a sketch on it can be placed only by what the kernel says
/// (`centre-of`).
fn sketch_faces(board: &Board, at: Cursor) -> Vec<Value> {
    let mut out = Vec::new();
    for (w, on) in board.legal_moves(at) {
        if !matches!(
            w,
            Word::TopOf
                | Word::BottomOf
                | Word::FrontOf
                | Word::BackOf
                | Word::LeftOf
                | Word::RightOf
        ) {
            continue;
        }
        for sweep in on {
            let Some(name) = board.label(sweep) else {
                continue;
            };
            let frame = match board.sketch_frame(sweep, w, FrameOrigin::LowerLeft, at) {
                Some((f, size)) => json!({
                    "from": "lower-left",
                    "origin": f.origin(),
                    "u": f.u(),
                    "v": f.v(),
                    "size": size,
                }),
                None => json!("needs-rehearsal"),
            };
            out.push(json!({ "face": format!("{name} {}", w.name()), "frame": frame }));
        }
    }
    out
}

fn executor(e: Executor) -> &'static str {
    match e {
        Executor::Headless => "headless",
        Executor::Gui => "gui",
    }
}

/// `export`: the build's status and failures, and the file written, with the
/// executor that wrote it and where it was put.
pub(crate) fn export(o: &Outcome, to: &str) -> Value {
    json!({
        "status": status(o.status()),
        "failures": o.failures().iter().map(failure).collect::<Vec<_>>(),
        "queries": o.queries().iter().map(query).collect::<Vec<_>>(),
        "export": o.exports().last().filter(|_| o.status() != Status::Failed).map(|e| json!({
            "of": e.of,
            "format": e.format,
            "executor": executor(e.executor),
            "bytes": e.bytes,
            "to": to,
        })),
    })
}

/// `render`: the build's status and failures, and the picture's facts.
pub(crate) fn render(o: &Outcome) -> Value {
    json!({
        "status": status(o.status()),
        "failures": o.failures().iter().map(failure).collect::<Vec<_>>(),
        "picture": o.rendered().map(|r| json!({
            "of": r.of,
            "executor": executor(r.executor),
            "rasteriser": r.rasteriser,
            "retried": r.retried,
            "bytes": r.bytes,
            "mime": "image/png",
        })),
    })
}

/// The alphabet's letter for the low six bits of `n`.
#[expect(
    clippy::expect_used,
    reason = "masked to six bits, the index is always inside the 64-letter alphabet"
)]
fn sextet(alphabet: &[u8; 64], n: u32) -> u8 {
    usize::try_from(n & 63)
        .ok()
        .and_then(|k| alphabet.get(k).copied())
        .expect(
            "`n & 63` is below 64, the alphabet's length (base64_is_rfc_4648 checks the encoding)",
        )
}

/// Bytes as base64 (RFC 4648, padded), as an MCP image's data is carried.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    // a capacity hint: saturating only reserves less
    let mut out = String::with_capacity(bytes.len().div_ceil(3).saturating_mul(4));
    for chunk in bytes.chunks(3) {
        // a chunk of `chunks(3)` is never empty: only its tail is padded with 0
        let [b0, b1, b2] = std::array::from_fn(|i| chunk.get(i).copied().unwrap_or(0));
        let n = (u32::from(b0) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(sextet(ALPHABET, n >> shift)));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The outline (V&S: The outline) from `at`, as JSON and text, with the
/// path of `element` (`feature:Element`) where one is asked; refused, naming
/// the path, where the tree cannot be printed unambiguously.
pub(crate) fn outline(
    o: &Outcome,
    design: &str,
    at: &str,
    element: Option<&str>,
) -> Result<Value, rmcp::ErrorData> {
    let invalid = |m: String| rmcp::ErrorData::invalid_params(m, None);
    let tree = o
        .outline(design)
        .map_err(|c| invalid(format!("the outline is refused: {c}")))?;
    let (Some(json), Some(text)) = (tree.json(at), tree.text(at)) else {
        return Err(invalid(format!("no node at `{at}` in the outline")));
    };
    let located = match element {
        Some(e) => {
            let (feature, name) = e
                .split_once(':')
                .ok_or_else(|| invalid(format!("`{e}` is not `feature:Element`")))?;
            let id = o
                .locate(feature, name)
                .ok_or_else(|| invalid(format!("no feature `{feature}`")))?;
            tree.path_of(&id).map(str::to_owned)
        }
        None => None,
    };
    let outline: Value = serde_json::from_str(&json)
        .map_err(|e| rmcp::ErrorData::internal_error(format!("outline JSON: {e}"), None))?;
    Ok(json!({
        "status": status(o.status()),
        "failures": o.failures().iter().map(failure).collect::<Vec<_>>(),
        "outline": outline,
        "text": text,
        "located": located,
    }))
}

/// What cad-inspect reads of a STEP file (T7.5, `inspect`, a query beside
/// `outline` and `vocabulary`): each body by its name, with its content hash
/// (what `import :hash` pins), its counts, its faces by kind with their
/// parameters, its box, and its volume or why it is unmeasured. No kernel
/// runs; a file the reader cannot read says why.
pub(crate) fn inspect(file: &str, text: &str) -> Value {
    let solids = match cad_inspect::api::inspect_solids(text) {
        Ok(s) => s,
        Err(e) => return json!({ "file": file, "error": e.to_string() }),
    };
    let bodies: Vec<Value> = solids
        .iter()
        .map(|(name, f)| {
            let mut by_kind: Map<String, Value> = Map::new();
            for face in &f.faces {
                let n = by_kind
                    .get(face.kind.name())
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                by_kind.insert(face.kind.name().to_owned(), json!(n.saturating_add(1)));
            }
            json!({
                "name": name,
                "hash": f.hash,
                "schema": f.schema,
                "counts": {
                    "vertices": f.counts.vertices,
                    "edges": f.counts.edges,
                    "faces": f.counts.faces,
                    "loops": f.counts.loops,
                    "shells": f.counts.shells,
                    "solids": f.counts.solids,
                    "genus": f.counts.genus,
                },
                "faces_by_kind": by_kind,
                "faces": f.faces.iter().map(|face| json!({
                    "kind": face.kind.name(),
                    "parameters": face.parameters,
                    "identity": face.identity,
                })).collect::<Vec<_>>(),
                "box": f.bounds,
                "bulging": f.bulging,
                "volume": f.volume,
                "unmeasured": f.unmeasured,
                "seams": f.seams,
            })
        })
        .collect();
    json!({ "file": file, "bodies": bodies })
}

#[cfg(test)]
mod base64_tests {
    use super::base64;

    #[test]
    fn base64_is_rfc_4648() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0x89, b'P', b'N', b'G']), "iVBORw==");
    }
}
