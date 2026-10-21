//! An assembly's build (T3.1; ruling 7 on cad-asm-000). Each part it names is
//! checked and built from its own file as its own design, into a directory of
//! its own under the build's (`parts::part_dir`); then the assembly is checked
//! again with what those builds recorded, and only that is on its board. A part
//! whose own build is Partial makes the assembly Partial; one that failed makes
//! it Failed, with that build's failures.

use std::collections::BTreeMap;
use std::path::Path;

use cad_board::api::{Board, BoundingBox, InstanceId};
use cad_freecad::api::{Report, RunError};
use cad_lower::api::{Assembly, LinkTarget, lower_assembly};
use cad_vocab::api::{Lexicon, Parts, Problem, Report as Checked, check, check_assembly};

use crate::build::{bounds, failed, is_gap_refusal, legal_moves, rounds, substrate_facts};
use crate::kernel::Kernel;
use crate::outcome::{
    AssemblyDofFacts, AssemblyFacts, Failure, InstanceFacts, InterferenceFacts, KernelFacts,
    Outcome, Status, dimensions, interfaces,
};
use crate::parts::{part_dir, part_facts};

pub(crate) fn build(
    source: &str,
    first: &Checked,
    lexicon: &Lexicon,
    base: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
) -> Outcome {
    let mut parts = Parts::new();
    let mut failures = Vec::new();
    // each file once, however many parts are made from it
    let mut built: BTreeMap<&str, Status> = BTreeMap::new();
    for pf in first.part_files() {
        if built.contains_key(pf.file.as_str()) {
            continue;
        }
        let failure = |why: String, its_own: Vec<Failure>| Failure::Part {
            name: pf.name.clone(),
            file: pf.file.clone(),
            why,
            failures: its_own,
        };
        let path = base.join(&pf.file);
        let src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                failures.push(failure(
                    format!("cannot read {}: {e}", path.display()),
                    Vec::new(),
                ));
                continue;
            }
        };
        if !check(&src, lexicon).part_files().is_empty() {
            failures.push(failure(
                "it names parts of its own: a sub-assembly, which is not yet a word (an explicit gap)"
                    .to_owned(),
                Vec::new(),
            ));
            continue;
        }
        let o = rounds(&src, kernel, &part_dir(out_dir, &pf.file));
        built.insert(pf.file.as_str(), o.status());
        match part_facts(&o, &src) {
            Some(facts) => {
                parts.insert(pf.file.clone(), facts);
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
    let rep = check_assembly(source, lexicon, &parts);
    let errors: Vec<Problem> = rep
        .problems()
        .iter()
        .filter(|p| p.is_error() || is_gap_refusal(p))
        .cloned()
        .collect();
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
        let documents: BTreeMap<String, String> = parts
            .keys()
            .map(|f| {
                let dir = part_dir(Path::new(""), f);
                (
                    f.clone(),
                    dir.join("Part.FCStd").to_string_lossy().into_owned(),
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
    }
}

/// The state FreeCAD 1.1.4 gives a link to nothing, placed and recomputed
/// (it reports "Link broken!"): a kernel fact, recorded on cad-asm-001.
const EMPTY_LINK_STATE: &str = "Touched|Invalid";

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
    let count: Option<usize> = report.get("assembly.links").and_then(|n| n.parse().ok());
    if count != Some(ids.len()) {
        failures.push(differs(
            "assembly",
            "instances",
            ids.len().to_string(),
            format!("{count:?}"),
        ));
    }
    let (mut total, mut predicted_total) = (0.0, 0.0);
    for (id, link) in ids.into_iter().zip(&asm.links) {
        let (Some(i), Some(p)) = (
            board.get(id),
            board.get(id).and_then(|i| board.get(i.part())),
        ) else {
            continue;
        };
        let key = |what: &str| format!("link.{}.{what}", link.name);
        let state = report.get(&key("state")).cloned().unwrap_or_default();
        // a link to nothing is, to FreeCAD 1.1.4, a broken link once it is
        // placed and recomputed ("Link broken!"): that is what is predicted
        // of it, and anything else of any link is a difference
        let expected = match link.target {
            LinkTarget::Empty => EMPTY_LINK_STATE,
            LinkTarget::Part(_) | LinkTarget::Placeholder(_) => "ok",
        };
        if state != expected {
            failures.push(differs(
                i.name(),
                "state",
                expected.to_owned(),
                state.clone(),
            ));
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
                match volume {
                    Some(v) if (v - pv).abs() <= volume_tol(pv) => {
                        total += v;
                        predicted_total += pv;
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
    // interference, a pair at a time, of the links with a shape: reported
    let shaped: Vec<(&cad_lower::api::Link, bool)> = asm
        .links
        .iter()
        .filter(|l| l.target != LinkTarget::Empty)
        .map(|l| (l, matches!(l.target, LinkTarget::Placeholder(_))))
        .collect();
    let mut interference = Vec::new();
    let mut rest = shaped.as_slice();
    while let Some(((x, xe), after)) = rest.split_first() {
        rest = after;
        for (y, ye) in after {
            let key = format!("common.{}.{}", x.name, y.name);
            match report.get(&key).and_then(|v| v.parse::<f64>().ok()) {
                Some(v) => interference.push(InterferenceFacts {
                    a: x.instance.clone(),
                    b: y.instance.clone(),
                    volume: v,
                    interferes: v > INTERFERENCE_TOL,
                    envelope: *xe || *ye,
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
    let (instances, grounded, removed) = board.assembly_dof().counts();
    if failures.is_empty() {
        Ok((
            out,
            AssemblyFacts {
                instances: count.unwrap_or_default(),
                volume: total,
                dof: AssemblyDofFacts {
                    instances,
                    grounded,
                    removed,
                    mobility: board.assembly_dof().mobility(),
                },
                interference,
            },
        ))
    } else {
        Err(failures)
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
