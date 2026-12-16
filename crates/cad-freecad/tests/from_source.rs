//! Source to kernel: `examples/plate.cad` is read, checked, lowered and run
//! headless, and what the kernel reports is compared with what the board
//! predicted. Prediction against fact, Law 6 and Law 9 meeting.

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

use cad_board::api::{
    board::{Facts, FeatureState},
    ledger::Euler,
};
use cad_document::api::kernel::counts;
use cad_document::api::part::Body;
use cad_freecad::api::{Report, run};
use cad_lower::api::lower::lower;
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::f64::consts::PI;
use std::path::Path;

const PLATE: &str = include_str!("../../../examples/plate.cad");

fn num(r: &Report, k: &str) -> f64 {
    r.get(k)
        .unwrap_or_else(|| panic!("missing {k}: {r:#?}"))
        .parse()
        .unwrap_or_else(|_| panic!("{k} is not a number: {r:#?}"))
}

/// Read, check, lower and run `src` as a body named `name`.
fn rehearse(src: &str, name: &str) -> (cad_vocab::api::check::Report, Report) {
    let lexicon = Lexicon::base().expect("the base lexicon");
    let checked = check(src, &lexicon);
    assert!(checked.is_clean(), "{:?}", checked.problems());
    let mut body: Body = lower(checked.board(), checked.program()).expect("lowers");
    body.name = name.to_owned();
    let report = run(&body, Path::new("target/fc-out")).expect("freecad run");
    (checked, report)
}

/// The facts the board predicted for a feature.
fn predicted(checked: &cad_vocab::api::check::Report, label: &str) -> Facts {
    let id = checked.board().find(label).expect("feature on the board");
    let at = checked.board().cursor_after(label).expect("cursor");
    match checked.board().feature_state(id, at) {
        Some(FeatureState::Built(f)) => *f,
        other => panic!("{label} is not predicted: {other:?}"),
    }
}

/// The facts the kernel reported for a feature, genus from Euler–Poincaré.
fn reported(report: &Report, label: &str) -> Facts {
    let c = counts(report, label).unwrap_or_else(|| panic!("no counts for {label}: {report:#?}"));
    let genus = c
        .genus()
        .unwrap_or_else(|| panic!("{label}: the kernel's counts do not balance: {c:?}"));
    Facts {
        solids: c.solids,
        euler: Euler {
            vertices: c.vertices,
            edges: c.edges,
            faces: c.faces,
            loops: c.wires,
            shells: c.shells,
            genus,
        },
    }
}

fn healthy(r: &Report, sketches: &[&str], features: &[&str]) {
    for s in sketches {
        assert_eq!(r[&format!("sketch.{s}.solve")], "0", "{s} failed to solve");
        assert_eq!(
            r[&format!("sketch.{s}.fully_constrained")],
            "True",
            "{s} has free DoF"
        );
    }
    for f in features {
        assert_eq!(r[&format!("feature.{f}.state")], "ok", "{f}");
    }
    assert_eq!(r["body.valid"], "True");
    assert_eq!(r["body.solids"], "1");
}

#[test]
fn the_plate_from_source_runs_and_the_prediction_holds() {
    let (checked, r) = rehearse(PLATE, "PlateFromSource");
    healthy(&r, &["outline", "bore"], &["pad", "hole"]);

    let expected = 40.0 * 20.0 * 10.0 - PI * 5.0 * 5.0 * 10.0;
    assert!(
        (num(&r, "body.volume") - expected).abs() < 1e-3,
        "volume {r:#?}"
    );
    assert_eq!(r["body.bbox"], "40.0000,20.0000,10.0000");

    // prediction against fact, feature by feature
    for f in ["pad", "hole"] {
        assert_eq!(reported(&r, f), predicted(&checked, f), "{f}");
    }
    // and the recorded counts: the box, then the plate after the Hole
    assert_eq!(
        reported(&r, "pad").euler,
        Euler {
            vertices: 8,
            edges: 12,
            faces: 6,
            loops: 6,
            shells: 1,
            genus: 0
        }
    );
    assert_eq!(
        reported(&r, "hole").euler,
        Euler {
            vertices: 10,
            edges: 15,
            faces: 7,
            loops: 9,
            shells: 1,
            genus: 1
        }
    );
}

/// A rectangle and two circles in one sketch: one solid, two through holes.
/// Derived by hand before the run: V=12 E=18 F=8 L=12 S=1 G=2.
#[test]
fn a_multi_profile_sketch_runs_and_the_prediction_holds() {
    let src = "xy sketch slab :at 0 mm\n  origin 40 mm 20 mm rect\n  12 mm 10 mm at Ø6 mm circle\n  28 mm 10 mm at Ø6 mm circle\nend-sketch\nslab 10 mm pad :as body\n";
    let (checked, r) = rehearse(src, "TwoHoles");
    healthy(&r, &["slab"], &["body"]);
    let expected = 40.0 * 20.0 * 10.0 - 2.0 * PI * 3.0 * 3.0 * 10.0;
    assert!((num(&r, "body.volume") - expected).abs() < 1e-3, "{r:#?}");
    assert_eq!(reported(&r, "body"), predicted(&checked, "body"));
    assert_eq!(
        reported(&r, "body").euler,
        Euler {
            vertices: 12,
            edges: 18,
            faces: 8,
            loops: 12,
            shells: 1,
            genus: 2
        }
    );
}

/// A rectangular hole in a rectangle, and a circle with a circle in it:
/// the other two shapes the board derives for a pad with a hole.
#[test]
fn a_frame_and_a_tube_run_and_the_prediction_holds() {
    let frame = "xy sketch frame :at 0 mm\n  origin 40 mm 20 mm rect\n  5 mm 5 mm at 10 mm 5 mm rect\nend-sketch\nframe 4 mm pad :as f\n";
    let (checked, r) = rehearse(frame, "FrameBody");
    healthy(&r, &["frame"], &["f"]);
    assert_eq!(reported(&r, "f"), predicted(&checked, "f"));
    assert_eq!(
        (
            reported(&r, "f").euler.vertices,
            reported(&r, "f").euler.genus
        ),
        (16, 1)
    );

    let tube = "xy sketch ring :at 0 mm\n  origin Ø20 mm circle\n  3 mm 3 mm at Ø4 mm circle\nend-sketch\nring 5 mm pad :as tube\n";
    let (checked, r) = rehearse(tube, "TubeBody");
    healthy(&r, &["ring"], &["tube"]);
    assert_eq!(reported(&r, "tube"), predicted(&checked, "tube"));
    assert_eq!(reported(&r, "tube").euler.edges, 6);
}

/// Red: a prediction the kernel does not bear out is caught. Ask for a
/// rectangle hole and compare with the counts of a circle hole.
#[test]
fn a_prediction_against_the_wrong_facts_differs() {
    let frame = "xy sketch frame :at 0 mm\n  origin 40 mm 20 mm rect\n  5 mm 5 mm at 10 mm 5 mm rect\nend-sketch\nframe 4 mm pad :as f\n";
    let round = "xy sketch frame :at 0 mm\n  origin 40 mm 20 mm rect\n  12 mm 10 mm at Ø6 mm circle\nend-sketch\nframe 4 mm pad :as f\n";
    let (_, r_frame) = rehearse(frame, "FrameRed");
    let (checked_round, _) = rehearse(round, "RoundRed");
    assert_ne!(reported(&r_frame, "f"), predicted(&checked_round, "f"));
}
