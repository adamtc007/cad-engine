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
/// across the side, which the kernel refuses (the choice example's 5 mm,
/// refuted there; 4 mm on 8 refused by FreeCAD 1.1.4 too, 2026-10-24): the
/// kernel's to say until T5.1, refused at check from then (REG-B1, C0085).
#[test]
fn a_fillet_round_both_ends_is_predicted_while_the_roundings_stay_apart() {
    let fillet =
        |r: &str| format!("{FLANGE}flange sides-of edges-of horizontal {r} fillet :as edges\n");
    let o = agreed(build(&fillet("3 mm"), &out("fillet-3")));
    assert_eq!(step(&o, "edges"), (Source::Predicted, [8, 16, 8, 8, 0, 0]));
    let o = build(&fillet("4 mm"), &out("fillet-4"));
    assert!(
        o.failures().iter().any(|f| matches!(f, Failure::Check(p)
            if p.iter().any(|p| p.kind.code() == "C0085"))),
        "{:?}",
        o.failures()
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

// ---- T5.1: register v0.3 as ruled on cad-core-008 ---------------------------

/// A pad 30 long, its top chamfered round and its vertical edges filleted:
/// every face but the top and bottom carved or changed by a dress-up.
const DRESSED: &str = "\
xy sketch base :at 0 mm
  origin 120 mm 60 mm rect
end-sketch
base 30 mm pad :as block
block top-of edges-of horizontal 2 mm chamfer :as bevel
block sides-of edges-of vertical 3 mm fillet :as round
";

/// REG-A1/A4–A8, one row: a circle pocketed through, sketched on a framed
/// plane face (by its centre, as the generated designs place it), strictly
/// inside it, exiting through one plane face, apart from every earlier cut,
/// is predicted (+2,+3,+1,+3,0,+1) whichever face it is sketched on; the
/// dress-ups that changed the faces' edges are not cuts.
#[test]
fn a_circle_through_a_framed_face_is_predicted_whatever_the_face() {
    for side in ["back-of", "front-of", "left-of", "right-of", "bottom-of"] {
        let src = format!(
            "{DRESSED}block {side} sketch hole :at 0 mm
  block {side} centre-of Ø6 mm circle
end-sketch
hole through pocket :as bore
"
        );
        let o = agreed(build(&src, &out(&format!("through-{side}"))));
        assert_eq!(
            step(&o, "bore"),
            (Source::Predicted, [2, 3, 1, 3, 0, 1]),
            "{side}"
        );
    }
}

/// The same circle into a solid that stands on more than one pad (a boss
/// below it, apart from the hole): still one plane face in, one out.
#[test]
fn a_circle_through_a_face_of_a_bossed_block_is_predicted() {
    let src = format!(
        "{DRESSED}block front-of sketch spigot :at 0 mm
  block front-of centre-of Ø10 mm circle
end-sketch
spigot 12 mm pad :as boss
block top-of sketch hole :at 0 mm
  30 mm 20 mm at Ø6 mm circle
end-sketch
hole through pocket :as bore
"
    );
    let o = agreed(build(&src, &out("through-bossed")));
    assert_eq!(step(&o, "bore"), (Source::Predicted, [2, 3, 1, 3, 0, 1]));
}

/// Not apart from an earlier cut (REG-A9, rejected: two holes meeting are
/// the kernel's to count), or reaching past its face (the front's frame at
/// its centre, 60 mm from its end): still the kernel's.
#[test]
fn a_circle_through_meeting_an_earlier_cut_is_the_kernels() {
    let src = format!(
        "{DRESSED}block top-of sketch first :at 0 mm
  block top-of centre-of Ø20 mm circle
end-sketch
first through pocket :as one
block front-of sketch second :at 0 mm
  block front-of centre-of Ø6 mm circle
end-sketch
second through pocket :as two
"
    );
    let o = agreed(build(&src, &out("through-meeting")));
    assert_eq!(step(&o, "two").0, Source::Settled);
    let src = format!(
        "{DRESSED}block front-of sketch hole :at 0 mm
  59 mm 0 mm at Ø6 mm circle
end-sketch
hole through pocket :as bore
"
    );
    let o = agreed(build(&src, &out("through-past")));
    assert_eq!(step(&o, "bore").0, Source::Settled);
}

/// REG-A3: a boss, a circle padded strictly inside a framed plane face,
/// apart from every earlier cut, is predicted (+2,+3,+2,+3,0,0): gen-11's
/// and gen-57's, on a face a fillet changed.
#[test]
fn a_circular_boss_on_a_framed_face_is_predicted() {
    for side in ["front-of", "left-of", "bottom-of"] {
        let src = format!(
            "{DRESSED}block {side} sketch spigot :at 0 mm
  block {side} centre-of Ø10 mm circle
end-sketch
spigot 12 mm pad :as boss
"
        );
        let o = agreed(build(&src, &out(&format!("boss-{side}"))));
        assert_eq!(
            step(&o, "boss"),
            (Source::Predicted, [2, 3, 2, 3, 0, 0]),
            "{side}"
        );
    }
    // reaching past the face it stands on: the kernel's
    let src = format!(
        "{DRESSED}block front-of sketch spigot :at 0 mm
  block front-of centre-of Ø40 mm circle
end-sketch
spigot 12 mm pad :as boss
"
    );
    let o = agreed(build(&src, &out("boss-over")));
    assert_eq!(step(&o, "boss").0, Source::Settled);
}

/// REG-A2: the vertical edges of a pad whose top was chamfered round, each
/// ending on the bevel's corner, filleted with every earlier cut apart from
/// them: (+3,+4,+1,+1,0,0) an edge, at a radius under and over the bevel's.
#[test]
fn a_fillet_of_the_sides_after_the_top_is_chamfered_is_predicted() {
    let bevelled = "\
xy sketch base :at 0 mm
  origin 120 mm 60 mm rect
end-sketch
base 30 mm pad :as block
block top-of edges-of horizontal 2 mm chamfer :as bevel
block top-of sketch hole :at 0 mm
  block top-of centre-of Ø12 mm circle
end-sketch
hole through pocket :as bore
";
    for r in ["1 mm", "3 mm"] {
        let src = format!("{bevelled}block sides-of edges-of vertical {r} fillet :as round\n");
        let o = agreed(build(&src, &out(&format!("round-{}", &r[..1]))));
        assert_eq!(
            step(&o, "round"),
            (Source::Predicted, [12, 16, 4, 4, 0, 0]),
            "{r}"
        );
    }
    // an earlier cut not apart from the edges (a hole by a corner, the top's
    // frame at its centre): the board leaves the fillet to the kernel
    let near = bevelled.replace(
        "block top-of centre-of Ø12 mm circle",
        "56 mm 26 mm at Ø4 mm circle",
    );
    let src = format!("{near}block sides-of edges-of vertical 3 mm fillet :as round\n");
    let o = build(&src, &out("round-near"));
    let board = o.board();
    let round = board.find("round").expect("the fillet is on the board");
    assert!(board.postcondition(round).is_err(), "{:?}", o.features());
}

/// Register v0.5 (T6.6, gap 13), held on the kernel: REG-A1, the bearing
/// blocks' bores, a groove into a pad end to end (a through circle); REG-A2,
/// their four bolt holes apart from the bore; REG-A3 as re-ruled on
/// cad-core-018 OQ1, the pulleys' keyways from the bore into the hub, open
/// at both ends, the floor across the bore's wall (`Step::Keyway`). Each
/// was settled by the kernel at `a915f8e`, the class the same every time.
#[test]
fn register_v05_rows_are_predicted_and_the_kernel_agrees() {
    for (file, label, want) in [
        ("feed-bearing-block.cad", "bored", [2, 3, 1, 3, 0, 1]),
        ("feed-bearing-block.cad", "bolted", [8, 12, 4, 12, 0, 4]),
        ("feed-half-nut.cad", "bored", [2, 3, 1, 3, 0, 1]),
        ("feed-half-nut.cad", "bolted", [8, 12, 4, 12, 0, 4]),
        ("drive-pulley.cad", "keyed", [8, 11, 3, 3, 0, 0]),
        ("motor-pulley.cad", "keyed", [8, 11, 3, 3, 0, 0]),
    ] {
        let o = agreed(build_file(
            &examples().join(file),
            &out(&format!("reg-v05-{}", file.trim_end_matches(".cad"))),
        ));
        assert_eq!(step(&o, label), (Source::Predicted, want), "{file} {label}");
    }
    // a keyway short of the hub's end is not open at both: the kernel's
    let src = std::fs::read_to_string(examples().join("drive-pulley.cad")).unwrap();
    let short = src.replace(
        "-58 mm -4 mm at 30 mm 8 mm rect",
        "-58 mm -4 mm at 20 mm 8 mm rect",
    );
    assert_ne!(short, src);
    let o = agreed(build(&short, &out("reg-v05-short-keyway")));
    assert_eq!(step(&o, "keyed").0, Source::Settled, "{:?}", o.features());
}
