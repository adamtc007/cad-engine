//! `floor-of ( feature -- faces )` (T4.3 step 1; cad-core-002 ruling 6;
//! V&S Selection, the provenance table): the floor of a blind pocket or
//! hole, the kernel's history (a cap of the cut's own sketch, the floor
//! the only one left) and the geometry (the plane at the cut's depth,
//! facing back out) agreeing; a cut through has none, and the word is
//! refused there.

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
    core::Ops,
    select::{RefId, Resolution},
    shape::Surface,
};
use cad_engine::api::{
    build::build,
    outcome::{Outcome, Status},
};
use std::path::Path;

fn built(name: &str, src: &str) -> Outcome {
    let o = build(src, &Path::new("target/floor-out").join(name));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

/// The one face a reference resolves to: its plane's normal and level.
fn floor(o: &Outcome, text: &str) -> ([f64; 3], f64) {
    let b = o.board();
    let r = b
        .iter::<RefId>()
        .into_iter()
        .find(|r| b.describe_ref(*r) == text)
        .unwrap_or_else(|| panic!("{text}"));
    match b.resolution(r) {
        Some(Resolution::Resolved(set)) => match set.faces() {
            [f] => match f.surface {
                Surface::Plane { normal, offset } => (normal, offset),
                Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => {
                    panic!("{text}: {f:?}")
                }
            },
            other => panic!("{text}: {other:?}"),
        },
        other => panic!("{text}: {other:?}"),
    }
}

/// A blind pocket in a block: its floor 6 below the top, facing up; and
/// still the floor once a hole is cut beside it.
#[test]
fn a_blind_pockets_floor_is_the_face_at_its_depth() {
    let o = built(
        "block",
        "\
xy sketch outline :at 0 mm
  origin 80 mm 60 mm rect
end-sketch
outline 20 mm pad :as block
block top-of sketch recess :at 0 mm
  -20 mm -10 mm at 20 mm 20 mm rect
end-sketch
recess 6 mm to-depth pocket :as pocketed
xy sketch bore :at 20 mm
  60 mm 30 mm at Ø8 mm circle
end-sketch
bore through pocket :as holed
pocketed floor-of
",
    );
    let (n, level) = floor(&o, "pocketed floor-of");
    assert!(
        (n[2] - 1.0).abs() < 1e-9 && (level - 14.0).abs() < 1e-6,
        "{n:?} {level}"
    );
}

/// On a solid of revolution: the keyway's floor 5 below its sketch, the
/// centre drill's 20 into the end, each by the half-section's judgement
/// that the cut is blind.
#[test]
fn a_turned_cuts_floor_is_named_too() {
    let o = built(
        "shaft",
        "\
xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  60 mm journal :as journal
  Ø50 mm shoulder :as step
  60 mm journal :as body
  Ø0 mm shoulder :as end-2
  origin line :as core
end-sketch
profile revolve :about x :as shaft
xy sketch key :at 21 mm
  10 mm -3 mm at 30 mm 6 mm rect
end-sketch
key 5 mm to-depth pocket :as keyed
keyed floor-of
shaft.end-1 face-of sketch drill :at 0 mm
  origin Ø10 mm circle
end-sketch
drill 20 mm to-depth pocket :as drilled
drilled floor-of
",
    );
    let (n, level) = floor(&o, "keyed floor-of");
    assert!(
        (n[2] - 1.0).abs() < 1e-9 && (level - 16.0).abs() < 1e-6,
        "{n:?} {level}"
    );
    let (n, level) = floor(&o, "drilled floor-of");
    assert!(
        (n[0] + 1.0).abs() < 1e-9 && (level + 20.0).abs() < 1e-6,
        "{n:?} {level}"
    );
}

/// A cut through has no floor: refused at check, with what it asks for.
#[test]
fn a_through_cut_has_no_floor() {
    let r = cad_vocab::api::check::check(
        "\
xy sketch outline :at 0 mm
  origin 80 mm 60 mm rect
end-sketch
outline 20 mm pad :as block
xy sketch bore :at 20 mm
  40 mm 30 mm at Ø8 mm circle
end-sketch
bore through pocket :as holed
holed floor-of
",
        &cad_vocab::api::lexicon::Lexicon::base().unwrap(),
    );
    assert!(
        r.problems()
            .iter()
            .any(|p| p.is_error() && p.kind.message().contains("floor-of")),
        "{:?}",
        r.problems()
    );
}
