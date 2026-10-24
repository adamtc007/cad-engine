//! The catalogue rows of T5.0 (register v0.2's REG-A1–A5, accepted
//! 2026-10-24 under the REG-A1 conditions: the edges or the profile strictly
//! inside the face, apart from every earlier dress-up and cut), each held on
//! the real kernel: the step the register found settled alike is now
//! predicted, and the kernel agrees. Red at `b109a22`, where each was
//! `NeedsRehearsal`; green once its row landed (V&S Appendix B). The four
//! tier-3 contradictions, two of them ruled catalogue bugs fixed with these
//! rows, are `contradictions.rs`.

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

use cad_engine::api::{
    build::{build, build_file},
    outcome::{Failure, Outcome, Source, Status},
};
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn out(name: &str) -> PathBuf {
    Path::new("target/catalogue-out").join(name)
}

/// Built, and nothing the board predicted contradicted by the kernel.
fn agreed(o: Outcome) -> Outcome {
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert!(
        !o.failures()
            .iter()
            .any(|f| matches!(f, Failure::Mismatch { .. })),
        "{:?}",
        o.failures()
    );
    o
}

/// The feature's source and its change in the counts from the feature
/// before it: (V, E, F, L, S, G).
fn step(o: &Outcome, label: &str) -> (Source, [i64; 6]) {
    let features = o.features();
    let at = features
        .iter()
        .position(|f| f.label == label)
        .unwrap_or_else(|| panic!("no feature {label}: {features:?}"));
    let counts = |k: usize| {
        let e = features[k].facts.euler;
        [e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus].map(i64::from)
    };
    let (after, before) = (counts(at), counts(at - 1));
    (
        features[at].source,
        std::array::from_fn(|i| after[i] - before[i]),
    )
}

const FLANGE: &str = "\
xy sketch base :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
base 8 mm pad :as flange
";

/// REG-A1: a chamfer round a pad's top, its four edges one loop round one
/// planar face, is predicted (+4,+8,+4,+4,0,0), and the kernel agrees.
#[test]
fn a_chamfer_round_the_top_is_predicted() {
    let o = agreed(build(
        &format!("{FLANGE}flange top-of edges-of horizontal 2 mm chamfer :as edge\n"),
        &out("chamfer-top"),
    ));
    assert_eq!(step(&o, "edge"), (Source::Predicted, [4, 8, 4, 4, 0, 0]));
}

/// REG-A2: a chamfer of a hole's rim, its circle strictly inside the face
/// and apart from every other cut and dress-up (the corners' fillets, the
/// bolt holes), is predicted (+1,+2,+1,+1,0,0): the spindle housing's
/// lead-in, which the kernel had settled since T2.
#[test]
fn a_chamfer_of_a_holes_rim_is_predicted() {
    let o = agreed(build_file(
        &examples().join("spindle-housing-drawing.cad"),
        &out("lead-in"),
    ));
    assert_eq!(step(&o, "lead-in"), (Source::Predicted, [1, 2, 1, 1, 0, 0]));
    assert!(o.settled().is_empty(), "{:?}", o.settled());
}

/// REG-A3: a fillet round both ends of a pad's sides, the two loops apart
/// (2r < t), is predicted (+8,+16,+8,+8,0,0); at r ≥ t/2 the roundings meet
/// across the side and it stays the kernel's (the choice example's 5 mm,
/// refuted there).
#[test]
fn a_fillet_round_both_ends_is_predicted_while_the_roundings_stay_apart() {
    let fillet =
        |r: &str| format!("{FLANGE}flange sides-of edges-of horizontal {r} fillet :as edges\n");
    let o = agreed(build(&fillet("3 mm"), &out("fillet-3")));
    assert_eq!(step(&o, "edges"), (Source::Predicted, [8, 16, 8, 8, 0, 0]));
    let o = build(&fillet("4 mm"), &out("fillet-4"));
    assert!(
        o.features()
            .iter()
            .all(|f| f.label != "edges" || f.source == Source::Settled),
        "{:?}",
        o.features()
    );
}

/// REG-A4: a pad standing on the top of the pad before it, its outline
/// strictly inside the top and apart from the fillet before it, is the
/// blind cut of its profile turned out, (+8,+12,+5,+6,0,0): the choice
/// example's block.
#[test]
fn a_block_standing_on_the_flange_is_predicted() {
    let src = format!(
        "{FLANGE}flange sides-of edges-of horizontal 3 mm fillet :as edges
xy sketch footprint :at 8 mm
  20 mm 10 mm at 120 mm 80 mm rect
end-sketch
footprint 52 mm pad :as block
"
    );
    let o = agreed(build(&src, &out("block")));
    assert_eq!(step(&o, "block"), (Source::Predicted, [8, 12, 5, 6, 0, 0]));
    // a block reaching past the top's edge is still the kernel's
    let over = src.replace(
        "20 mm 10 mm at 120 mm 80 mm rect",
        "50 mm 10 mm at 120 mm 80 mm rect",
    );
    let o = agreed(build(&over, &out("block-over")));
    assert_eq!(step(&o, "block").0, Source::Settled);
}

/// REG-A5: a blind circle into a planar face of an import, strictly inside
/// it and its cylinder clear of every other face, is predicted
/// (+2,+3,+2,+3,0,0): the spigot cap's dowel hole.
#[test]
fn a_blind_hole_into_an_imports_face_is_predicted() {
    let o = agreed(build_file(
        &examples().join("spigot-cap-import.cad"),
        &out("spigot-cap-import"),
    ));
    assert_eq!(
        step(&o, "doweled.hole"),
        (Source::Predicted, [2, 3, 2, 3, 0, 0])
    );
}
