//! The execution loop, against the headless kernel and against stand-ins.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

use cad_board::api::board::{Facts, Word};
use cad_board::api::core::Order;
use cad_document::api::part::Body;
use cad_engine::api::{
    build::{Headless, Kernel, build, build_with},
    outcome::{Failure, Outcome, SketchDof, Source, Status},
};
use cad_freecad::api::{Report, RunError};
use cad_vocab::api::{
    check::{ProblemKind, check},
    lexicon::Lexicon,
};
use std::path::Path;

const PLATE: &str = include_str!("../../../examples/plate.cad");

/// A pad of a rectangle with a hole in it, onto the plate, then a pocket.
/// The pad onto an existing solid is `NeedsRehearsal`: the counts do not say
/// what the kernel will make, so the pocket after it waits until the kernel
/// has said (legal, unpredicted: cad-asm-007 ruling 7).
const BOSS: &str = "xy sketch base :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\nbase 10 mm pad :as plate\nxy sketch boss :at 10 mm\n  10 mm 5 mm at 20 mm 10 mm rect\n  20 mm 10 mm at Ø4 mm circle\nend-sketch\nboss 5 mm pad :as lug\nxy sketch notch :at 10 mm\n  5 mm 10 mm at Ø4 mm circle\nend-sketch\nnotch through pocket :as hole\n";

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

fn moves(o: &Outcome) -> Vec<&'static str> {
    o.legal_moves().iter().map(|m| m.word.name()).collect()
}

fn facts_of(o: &Outcome, label: &str) -> Option<Facts> {
    o.features()
        .iter()
        .find(|f| f.label == label)
        .map(|f| f.facts)
}

// ---- the plate ----------------------------------------------------------------------

#[test]
fn the_plate_builds_with_nothing_unpredicted() {
    let o = build(PLATE, &dir("plate"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.failures().is_empty());
    assert_eq!(o.unpredicted(), 0);
    assert!(o.settled().is_empty());
    assert_eq!(o.rounds(), 1);
    let labels: Vec<&str> = o.features().iter().map(|f| f.label.as_str()).collect();
    assert_eq!(labels, vec!["pad", "hole"]);
    assert!(o.features().iter().all(|f| f.source == Source::Predicted));
    let k = o.kernel().expect("kernel facts");
    assert!(k.valid);
    assert_eq!(k.solids, 1);
    assert!((k.volume - (8000.0 - 250.0 * std::f64::consts::PI)).abs() < 1e-3);
    assert_eq!(k.bbox, [40.0, 20.0, 10.0]);
    assert!(
        k.version.as_deref().is_some_and(|v| v.starts_with("1.")),
        "{:?}",
        k.version
    );
}

/// The feature layer's words among the legal moves.
fn feature_moves(o: &Outcome) -> Vec<&'static str> {
    moves(o)
        .into_iter()
        .filter(|w| ["sketch", "pad", "pocket", "fillet", "chamfer", "pattern"].contains(w))
        .collect()
}

/// The plate leaves no sketch free, so a pocket is not legal at its end; the
/// board says so. Add one free sketch and it is. A dress-up is legal on the
/// solid (its phrase names the edges), and every layer's words are ruled on
/// (cad-core-000 ruling 4). The fillet, a class the register found
/// undecided, is listed after the decided ones (REG-D1).
#[test]
fn legal_moves_at_the_end_follow_the_board() {
    let o = build(PLATE, &dir("plate-end"));
    assert_eq!(
        feature_moves(&o),
        vec!["sketch", "chamfer", "pattern", "fillet"]
    );
    let all = moves(&o);
    for w in [
        "top-of", "walls-of", "plane-at", "expose", "sheet", "export",
    ] {
        assert!(all.contains(&w), "{w}: {all:?}");
    }
    for w in ["view", "dimension", "instance", "mate", "bom"] {
        assert!(!all.contains(&w), "{w}: {all:?}");
    }

    let spare =
        format!("{PLATE}xy sketch spare :at 10 mm\n  5 mm 5 mm at Ø2 mm circle\nend-sketch\n");
    let o = build(&spare, &dir("plate-spare"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let m = moves(&o);
    assert!(m.contains(&"pocket"), "{m:?}");
    assert!(m.contains(&"pad"), "{m:?}");
    assert!(m.contains(&"fillet"), "its phrase names the edges: {m:?}");
    // and pocket says what it rests on
    let pocket = o
        .legal_moves()
        .iter()
        .find(|m| m.word == Word::Pocket)
        .expect("pocket");
    assert_eq!(
        pocket.depends_on,
        vec!["hole".to_owned(), "spare".to_owned()]
    );
}

// ---- the loop: a feature the board cannot predict -----------------------------------

#[test]
fn a_pad_onto_a_solid_and_the_pocket_after_it_are_settled_by_the_kernel() {
    // as the checker alone sees it: the pad is unpredicted, and the pocket on
    // it is legal and waits with it (cad-asm-007 ruling 7), never refused
    let lexicon = Lexicon::base().expect("lexicon");
    let alone = check(BOSS, &lexicon);
    assert_eq!(alone.unpredicted(), 2);
    assert!(!alone.problems().iter().any(|p| matches!(
        p.kind,
        ProblemKind::Illegal {
            why: cad_board::api::board::Why::Unpredicted(_),
            ..
        }
    )));

    // through the loop
    let o = build(BOSS, &dir("boss"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_eq!(o.rounds(), 2);
    assert_eq!(o.settled(), vec!["lug".to_owned(), "hole".to_owned()]);
    assert_eq!(o.unpredicted(), 0);
    let source = |l: &str| o.features().iter().find(|f| f.label == l).map(|f| f.source);
    assert_eq!(source("plate"), Some(Source::Predicted));
    assert_eq!(source("lug"), Some(Source::Settled));
    // through a solid of two pads the board cannot judge the pocket's circle
    // inside both faces it passes: the kernel's too (T5.0, gen-33)
    assert_eq!(source("hole"), Some(Source::Settled));
    assert_eq!(o.kernel().map(|k| k.solids), Some(1));
    // the board now holds the kernel's facts for the pad
    let lug = o.board().find("lug").expect("lug");
    let end = o.board().cursors().last().expect("end");
    assert!(matches!(
        o.board().feature_state(lug, end),
        Some(cad_board::api::board::FeatureState::Built(f)) if Some(*f) == facts_of(&o, "lug")
    ));
    println!(
        "boss: Lug {:?}\n      Hole {:?}",
        facts_of(&o, "lug"),
        facts_of(&o, "hole")
    );
}

// ---- stand-in kernels ---------------------------------------------------------------------

/// Runs the real kernel and then misreports one feature, as a prediction
/// that does not hold would look: one more side on the prism.
struct Tamper(&'static str);

impl Kernel for Tamper {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out: &Path) -> Result<Report, RunError> {
        let mut r = Headless.run(body, out)?;
        for (k, d) in [("vertices", 2), ("edges", 3), ("faces", 1), ("wires", 1)] {
            let key = format!("feature.{}.{k}", self.0);
            let v: i64 = r[&key].parse().expect("a count");
            r.insert(key, (v + d).to_string());
        }
        Ok(r)
    }
}

struct Refuses;

impl Kernel for Refuses {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, _: &Body, _: &Path) -> Result<Report, RunError> {
        Err(RunError::Incomplete("no kernel here".into()))
    }
}

struct Never;

impl Kernel for Never {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, _: &Body, _: &Path) -> Result<Report, RunError> {
        panic!("the kernel must not be asked about a source that does not check");
    }
}

struct Unsolved;

impl Kernel for Unsolved {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out: &Path) -> Result<Report, RunError> {
        let mut r = Headless.run(body, out)?;
        r.insert("sketch.bore.fully_constrained".into(), "False".into());
        Ok(r)
    }
}

/// Red: a prediction the kernel does not bear out fails, naming the feature.
#[test]
fn a_wrong_prediction_fails_with_the_feature_named() {
    let o = build_with(PLATE, &Tamper("pad"), &dir("tamper"));
    assert_eq!(o.status(), Status::Failed);
    let [
        Failure::Mismatch {
            feature,
            predicted,
            reported,
        },
    ] = o.failures()
    else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(feature, "pad");
    assert_eq!(predicted.euler.vertices, 8);
    assert_eq!(reported.euler.vertices, 10);
    assert_ne!(predicted, reported);
}

#[test]
fn a_source_that_does_not_check_never_reaches_the_kernel() {
    let o = build_with(
        "xy sketch s :at 0 mm origin 40 20 rect end-sketch\n",
        &Never,
        &dir("never"),
    );
    assert_eq!(o.status(), Status::Failed);
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert!(problems.iter().all(|p| p.is_error()));
    assert!(problems.iter().any(|p| p.kind == ProblemKind::BareNumber));
}

#[test]
fn a_kernel_that_does_not_run_is_a_typed_failure() {
    let o = build_with(PLATE, &Refuses, &dir("refuses"));
    assert_eq!(o.status(), Status::Failed);
    assert!(matches!(
        o.failures(),
        [Failure::Kernel(m)] if m.contains("no kernel here")
    ));
    // the board is still the checker's, and still answers
    assert_eq!(
        feature_moves(&o),
        vec!["sketch", "chamfer", "pattern", "fillet"]
    );
}

#[test]
fn a_sketch_the_kernel_finds_free_is_a_typed_failure() {
    let o = build_with(PLATE, &Unsolved, &dir("unsolved"));
    assert!(matches!(
        o.failures(),
        [Failure::Sketch { label, fully_constrained, .. }] if label == "bore" && fully_constrained == "False"
    ));
}

/// The refusals the kernel can settle are the only ones the loop retries: a
/// source with a real error is not re-run.
#[test]
fn only_refusals_that_rest_on_a_gap_are_retried() {
    let src = format!("{BOSS}hole hole\nxy sketch bore :at 0 mm\n");
    let o = build_with(&src, &Never, &dir("not-retried"));
    assert!(matches!(o.failures(), [Failure::Check(_)]));
}

/// The solver's DoF, from the kernel's report, beside the ledger's.
#[test]
fn the_plate_reports_the_solvers_dof_beside_the_ledgers() {
    let o = build(PLATE, &dir("plate-dof"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let dof = |l: &str, s| SketchDof {
        label: l.into(),
        ledger: 0,
        solver: s,
    };
    assert_eq!(o.dof(), vec![dof("outline", Some(0)), dof("bore", Some(0))]);
}

/// Red: the figure is the kernel's, not a copy of the ledger's.
struct SolverSays(&'static str);

impl Kernel for SolverSays {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out: &Path) -> Result<Report, RunError> {
        let mut r = Headless.run(body, out)?;
        r.insert("sketch.bore.dof".into(), self.0.into());
        Ok(r)
    }
}

#[test]
fn the_solvers_figure_is_the_kernels_own() {
    let o = build_with(PLATE, &SolverSays("2"), &dir("solver-says"));
    assert_eq!(o.dof()[1].label, "bore");
    assert_eq!(o.dof()[1].solver, Some(2));
    assert_eq!(o.dof()[1].ledger, 0);
    let o = build_with(PLATE, &SolverSays("not a number"), &dir("solver-nan"));
    assert_eq!(o.dof()[1].solver, None);
}

#[test]
fn a_sketch_the_kernel_finds_free_still_reports_its_dof() {
    let o = build_with(PLATE, &Unsolved, &dir("unsolved-dof"));
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(o.dof().len(), 2, "{:?}", o.dof());
}
