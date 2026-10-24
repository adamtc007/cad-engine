//! A step's record carries its ratios across a wall (cad-core-007 ruling 6),
//! so the register reads them and parses no source: a dress-up's size over
//! the wall its edges go across (r/t), a blind pocket's depth over the
//! thickness under its face, a hole's diameter over the wall it is cut into.
//! Each is over the thickness the board holds: the length of the pad the
//! reference starts from, or what a blind cut left of it under its floor;
//! where the board holds none (a sketch on a datum plane), the ratio is none.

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
    outcome::{Outcome, Status, StepRecord},
};
use std::path::Path;

fn built(name: &str, src: &str) -> Outcome {
    let o = build(src, &Path::new("target/records-out").join(name));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

fn record<'a>(o: &'a Outcome, label: &str) -> &'a StepRecord {
    &o.features()
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("no feature {label}: {:?}", o.features()))
        .record
}

/// (r/t across a wall, depth over thickness, hole diameter over wall).
fn ratios(r: &StepRecord) -> [Option<f64>; 3] {
    [
        r.across_wall(),
        r.depth_over_thickness(),
        r.hole_over_wall(),
    ]
}

fn near(got: [Option<f64>; 3], want: [Option<f64>; 3]) -> bool {
    got.iter().zip(want).all(|(g, w)| match (g, w) {
        (Some(g), Some(w)) => (g - w).abs() < 1e-9,
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    })
}

/// A fillet round both ends of a pad's sides: r over the pad's length, the
/// side the two roundings share (3 mm on 8 mm, 0.375); none of the cut's.
#[test]
fn a_dress_up_carries_its_size_over_the_wall() {
    let o = built(
        "fillet",
        "\
xy sketch base :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
base 8 mm pad :as flange
flange sides-of edges-of horizontal 3 mm fillet :as edges
",
    );
    let got = ratios(record(&o, "edges"));
    assert!(near(got, [Some(0.375), None, None]), "{got:?}");
    // the pad itself is no ratio across a wall
    let got = ratios(record(&o, "flange"));
    assert!(near(got, [None, None, None]), "{got:?}");
}

/// Pockets into a 20 mm block's top: a blind circle Ø8 4 deep (depth 0.2,
/// hole 0.4); a blind rectangle 6 deep (depth 0.3, no hole: not a circle);
/// a circle Ø7 through from that recess's floor, where 14 mm is left (hole
/// 0.5); and a circle sketched on a datum plane, the wall unknown to the
/// board, so no ratio.
#[test]
fn a_pocket_carries_its_depth_and_its_holes_diameter_over_the_wall() {
    let o = built(
        "pockets",
        "\
xy sketch outline :at 0 mm
  origin 80 mm 60 mm rect
end-sketch
outline 20 mm pad :as block
block top-of sketch dowel :at 0 mm
  20 mm 15 mm at Ø8 mm circle
end-sketch
dowel 4 mm to-depth pocket :as doweled
block top-of sketch recess :at 0 mm
  -20 mm -15 mm at 20 mm 20 mm rect
end-sketch
recess 6 mm to-depth pocket :as recessed
recessed floor-of sketch shank :at 0 mm
  0 mm 0 mm at Ø7 mm circle
end-sketch
shank through pocket :as drilled
xy sketch bore :at 20 mm
  60 mm 45 mm at Ø6 mm circle
end-sketch
bore through pocket :as bored
",
    );
    let got = ratios(record(&o, "doweled"));
    assert!(near(got, [None, Some(0.2), Some(0.4)]), "{got:?}");
    let got = ratios(record(&o, "recessed"));
    assert!(near(got, [None, Some(0.3), None]), "{got:?}");
    let got = ratios(record(&o, "drilled"));
    assert!(near(got, [None, None, Some(0.5)]), "{got:?}");
    let got = ratios(record(&o, "bored"));
    assert!(near(got, [None, None, None]), "{got:?}");
}

fn example(file: &str) -> Outcome {
    let o = build_file_with(
        &Path::new("../../examples").join(file),
        &Persistent::new(),
        &Path::new("target/records-out").join(file.trim_end_matches(".cad")),
    );
    assert_eq!(o.status(), Status::Built, "{file}: {:?}", o.failures());
    o
}

/// cad-core-009 ruling 1: an assembly's parts carry their steps' records in
/// the build answer, under the part's name, each the record its own file's
/// build gives it, so the register reads a part inside an assembly as it
/// reads the part alone.
#[test]
fn an_assemblys_parts_carry_their_step_records() {
    let pair = example("spindle-in-shell.cad");
    assert!(pair.features().is_empty(), "{:?}", pair.features());
    for (part, file) in [
        ("lobed-shell", "bearing-shell.cad"),
        ("lathe-spindle", "spindle.cad"),
    ] {
        let alone = example(file);
        let inside: Vec<(&str, &StepRecord)> = pair
            .part_features()
            .iter()
            .filter(|(p, _)| p == part)
            .map(|(_, f)| (f.label.as_str(), &f.record))
            .collect();
        let own: Vec<(&str, &StepRecord)> = alone
            .features()
            .iter()
            .map(|f| (f.label.as_str(), &f.record))
            .collect();
        assert!(!own.is_empty(), "{file}");
        assert_eq!(inside, own, "{part}");
    }
    assert_eq!(
        pair.part_features().len(),
        example("bearing-shell.cad").features().len() + example("spindle.cad").features().len()
    );
}
