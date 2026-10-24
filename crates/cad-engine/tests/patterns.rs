//! Patterns: one hole repeated, predicted by the Transform delta and borne out by the kernel.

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

use cad_board::api::ledger::Gap;
use cad_engine::api::{
    build::{build, build_file},
    outcome::{Outcome, Source, Status},
};
use cad_vocab::api::check::ProblemKind;
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

const FIVE: &str = include_str!("../../../examples/spindle-housing.cad");

const DISC: &str = "xy sketch disc :at 0 mm\n  origin Ø100 mm circle\nend-sketch\ndisc 20 mm pad :as plate\nxy sketch h :at 20 mm\n  30 mm 10 mm at Ø8 mm circle\nend-sketch\nh through pocket :as hole\n";

fn euler(o: &Outcome, label: &str) -> (u32, u32, u32, u32, u32, u32) {
    let e = o
        .features()
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("{label}: {:?} {:?}", o.failures(), o.problems()))
        .facts
        .euler;
    (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
}

fn source_of(o: &Outcome, label: &str) -> Source {
    o.features()
        .iter()
        .find(|f| f.label == label)
        .expect(label)
        .source
}

#[test]
fn one_hole_patterned_two_by_two_is_predicted_and_equals_the_five_pocket_part() {
    // read beside the shop library (`drill-through`)
    let o = build_file(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/spindle-housing-patterned.cad"),
        &dir("patterned"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(o.unpredicted(), 0);
    assert!(o.settled().is_empty());
    for l in ["bore.hole", "hole1.hole", "row", "holes"] {
        assert_eq!(source_of(&o, l), Source::Predicted, "{l}");
    }
    // the hole: one more through cut (2,3,1,3,0,1) on the bore; the row doubles it; the grid doubles the row
    assert_eq!(euler(&o, "hole1.hole"), (12, 18, 8, 12, 1, 2));
    assert_eq!(euler(&o, "row"), (14, 21, 9, 15, 1, 3));
    assert_eq!(euler(&o, "holes"), (18, 27, 11, 21, 1, 5));
    let five = build(FIVE, &dir("five-for-patterns"));
    let (a, b) = (o.kernel().expect("kernel"), five.kernel().expect("kernel"));
    assert!(
        (a.volume - b.volume).abs() < 1e-3,
        "{} vs {}",
        a.volume,
        b.volume
    );
    let pi = std::f64::consts::PI;
    assert!((a.volume - (576000.0 - 27840.0 * pi)).abs() < 1e-3);
    assert_eq!(a.bbox, b.bbox);
}

#[test]
fn a_polar_pattern_of_six_holes_about_the_origin_is_predicted() {
    let src = format!("{DISC}hole polar :count 6 off :about z :as ring\n");
    let o = build(&src, &dir("polar"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(source_of(&o, "ring"), Source::Predicted);
    // the disc is (4,6,3,3? ...) with one hole; each copy adds the hole's delta
    let hole = euler(&o, "hole");
    let ring = euler(&o, "ring");
    assert_eq!(ring.5, hole.5 + 5, "genus: five more holes");
    assert_eq!(ring.2, hole.2 + 5, "faces: five more walls");
    let pi = std::f64::consts::PI;
    let k = o.kernel().expect("kernel");
    assert!((k.volume - (pi * 2500.0 * 20.0 - 6.0 * pi * 16.0 * 20.0)).abs() < 1e-3);
}

/// Copies that would touch the next one are not predicted: the kernel is asked.
#[test]
fn copies_that_would_touch_are_a_gap() {
    let src = format!("{PATTERNED_BASE}hole1 linear :count 2 off :spacing 6 mm :along x :as row\n");
    let r = cad_vocab::api::check::check(
        &src,
        &cad_vocab::api::lexicon::Lexicon::base().expect("lexicon"),
    );
    assert!(
        r.problems().iter().any(|p| matches!(
            p.kind,
            ProblemKind::Unpredicted {
                gap: Gap::NeedsRehearsal(_),
                ..
            }
        )),
        "{:?}",
        r.problems()
    );
    assert_eq!(r.unpredicted(), 1);
}

const PATTERNED_BASE: &str = "xy sketch block :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nblock 60 mm pad\nxy sketch bolt :at 60 mm\n  20 mm 15 mm at Ø8 mm circle\nend-sketch\nbolt through pocket :as hole1\n";
