//! One pocket, several profiles: disjoint profiles are separate through-holes, proved
//! against the kernel and against the same part cut five pockets at a time.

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
    build::build,
    outcome::{Source, Status},
};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

const JOINED: &str = include_str!("../../../examples/spindle-housing-joined.cad");
const FIVE: &str = include_str!("../../../examples/spindle-housing.cad");

#[test]
fn the_bore_and_four_bolt_holes_in_one_pocket_are_predicted_and_equal_the_five_pocket_part() {
    let one = build(JOINED, &dir("joined"));
    assert_eq!(
        one.status(),
        Status::Built,
        "{:?} {:?}",
        one.failures(),
        one.problems()
    );
    assert_eq!(one.unpredicted(), 0);
    assert!(one.settled().is_empty());
    let holes = one
        .features()
        .iter()
        .find(|f| f.label == "holes")
        .expect("holes");
    assert_eq!(holes.source, Source::Predicted);
    let e = holes.facts.euler;
    // the block (8,12,6,6,1,0) plus five through cuts of (2,3,1,3,0,1)
    assert_eq!(
        (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus),
        (18, 27, 11, 21, 1, 5)
    );

    let five = build(FIVE, &dir("five"));
    assert_eq!(five.status(), Status::Built, "{:?}", five.failures());
    let (a, b) = (
        one.kernel().expect("kernel"),
        five.kernel().expect("kernel"),
    );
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
