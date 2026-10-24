//! Cuts into a turned solid, judged against its half-section (T4.3 step 1;
//! cad-core-002 ruling 5): a groove about the same axis is the profile
//! less its box, turned; a cut square to the axis goes into the face that
//! covers its radii and out through the one that does, or to a floor in
//! the material; a keyway from the side opens through one cylinder clear of
//! its ends and its seam. Each predicted before the kernel runs it, and the
//! build compares the prediction with the kernel's counts (a mismatch fails
//! it); what the section cannot place is the kernel's to settle.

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
    build::{Persistent, build, build_file_with},
    outcome::{Outcome, Source, Status},
};
use std::path::Path;

fn source(o: &Outcome, label: &str) -> Source {
    o.features()
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("{label}"))
        .source
}

/// The spindle: before, the relief, the keyway, the bolt holes and the
/// drive slots were the kernel's (five steps, cad-core-002); now only the
/// pattern of the slots is, its copies turned off the axes a footprint
/// holds.
#[test]
fn the_spindle_leaves_the_kernel_only_its_pattern() {
    let o = build_file_with(
        Path::new("../../examples/spindle.cad"),
        &Persistent::new(),
        Path::new("target/lathe-out/spindle"),
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    for step in ["spindle", "relieved", "keyed", "bolted", "slotted"] {
        assert_eq!(source(&o, step), Source::Predicted, "{step}");
    }
    let settled: Vec<&str> = o
        .liveness()
        .needs_rehearsal
        .iter()
        .map(|(s, _)| s.as_str())
        .collect();
    assert_eq!(settled, ["drive-slots"]);
}

const SHAFT: &str = "\
xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  60 mm journal :as journal
  Ø50 mm shoulder :as step
  60 mm journal :as body
  Ø0 mm shoulder :as end-2
  origin line :as core
end-sketch
profile revolve :about x :as shaft
";

/// A groove clear of both ends of the body, a keyway sketched clear above
/// the journal, a centre drill into the tail end: each the section's to
/// say, each said, and the kernel agreeing.
#[test]
fn a_groove_a_keyway_and_a_centre_drill_are_predicted() {
    let src = format!(
        "{SHAFT}\
xy sketch ring :at 0 mm
  80 mm 22 mm at 90 mm 22 mm at line :as floor
  90 mm 22 mm at 90 mm 27 mm at line
  90 mm 27 mm at 80 mm 27 mm at line
  80 mm 27 mm at 80 mm 22 mm at line :as wall
end-sketch
ring groove :about x :as grooved
xy sketch key :at 21 mm
  10 mm -3 mm at 30 mm 6 mm rect
end-sketch
key 5 mm to-depth pocket :as keyed
shaft.end-1 face-of sketch drill :at 0 mm
  origin Ø10 mm circle
end-sketch
drill 20 mm to-depth pocket :as drilled
"
    );
    let o = build(&src, Path::new("target/lathe-out/shaft"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    for step in ["shaft", "grooved", "keyed", "drilled"] {
        assert_eq!(source(&o, step), Source::Predicted, "{step}");
    }
    let e = |l: &str| {
        let f = o.features().iter().find(|f| f.label == l).unwrap();
        let x = f.facts.euler;
        (x.vertices, x.edges, x.faces, x.loops, x.shells, x.genus)
    };
    // two cylinders with their seams, a shoulder, two end discs
    assert_eq!(e("shaft"), (4, 6, 5, 6, 1, 0));
    // the body split in two by the groove, its two walls and its floor
    assert_eq!(e("grooved"), (8, 12, 9, 12, 1, 0));
    // a blind rectangle opening through the journal: four walls, a floor
    assert_eq!(e("keyed"), (16, 24, 14, 18, 1, 0));
    // a blind circle in the end disc: its wall with its seam, its floor
    assert_eq!(e("drilled"), (18, 27, 16, 21, 1, 0));
    assert!(o.liveness().needs_rehearsal.is_empty());
}

/// A keyway sketched below the top of the body cuts the cylinder twice:
/// the section does not say what that leaves, so the kernel does, and the
/// build goes on.
#[test]
fn a_cut_the_section_cannot_place_is_the_kernels() {
    let src = format!(
        "{SHAFT}\
xy sketch key :at 24 mm
  80 mm -3 mm at 30 mm 6 mm rect
end-sketch
key 4 mm to-depth pocket :as keyed
"
    );
    let o = build(&src, Path::new("target/lathe-out/below"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_eq!(source(&o, "keyed"), Source::Settled);
    assert_eq!(
        o.liveness().needs_rehearsal,
        [(
            "keyed".to_owned(),
            "NeedsRehearsal(BooleanWithBase)".to_owned()
        )]
    );
}
