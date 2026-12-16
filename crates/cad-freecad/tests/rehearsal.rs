//! Rehearsal of the deltas that were derived but unverified (ruling 2 on
//! cad-board-001-R2): one filleted edge, and a 2x linear pattern of the hole,
//! on a scratch plate, run through the kernel, the reported counts compared
//! with `Step::LocalOp` and `Step::Transform`.
//!
//! The edge names are the kernel's for FreeCAD 1.1.4, found by probing the
//! plate once; a different kernel version may number them differently, which
//! this test would report as a mismatch, not hide.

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
    board::Facts,
    ledger::{Euler, Operation, ProfileShape, Step, postcondition},
};
use cad_document::api::kernel::counts;
use cad_document::api::part::{Along, Body, Feature, Mm};
use cad_freecad::api::{Report, run};
use cad_lower::api::lower::lower;
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::path::Path;

const PLATE: &str = include_str!("../../../examples/plate.cad");

fn scratch(extra: Vec<Feature>, name: &str) -> (Body, Report) {
    let lexicon = Lexicon::base().expect("the base lexicon");
    let checked = check(PLATE, &lexicon);
    assert!(checked.is_clean(), "{:?}", checked.problems());
    let mut body = lower(checked.board(), checked.program()).expect("lowers");
    body.name = name.to_owned();
    body.features.extend(extra);
    let report = run(&body, Path::new("target/fc-out")).expect("freecad run");
    (body, report)
}

fn reported(report: &Report, label: &str) -> Facts {
    let c = counts(report, label).unwrap_or_else(|| panic!("no counts for {label}: {report:#?}"));
    Facts {
        solids: c.solids,
        euler: Euler {
            vertices: c.vertices,
            edges: c.edges,
            faces: c.faces,
            loops: c.wires,
            shells: c.shells,
            genus: c
                .genus()
                .unwrap_or_else(|| panic!("{label}: unbalanced {c:?}")),
        },
    }
}

fn state_ok(r: &Report, f: &str) {
    assert_eq!(r[&format!("feature.{f}.state")], "ok", "{f}: {r:#?}");
    assert_eq!(r["body.valid"], "True");
    assert_eq!(r["body.solids"], "1");
}

/// A vertical corner edge of the plate: convex, between two planar faces, its
/// ends meeting a third face each, clear of the hole.
const CORNER_EDGE: &str = "Edge8";

#[test]
fn one_filleted_edge_matches_the_local_op_delta() {
    let (_, r) = scratch(
        vec![Feature::Fillet {
            name: "Round".into(),
            base: "hole".into(),
            edges: vec![CORNER_EDGE.into()],
            radius: Mm(2.0),
        }],
        "FilletRehearsal",
    );
    state_ok(&r, "hole");
    state_ok(&r, "Round");
    let before = reported(&r, "hole");
    let after = reported(&r, "Round");
    let predicted = postcondition(before, &[Step::LocalOp { edges: 1 }]);
    println!(
        "fillet: before {before:?}\n        after  {after:?}\n        predicted {predicted:?}"
    );
    assert_eq!(predicted, Ok(after), "LocalOp delta against the kernel");
}

#[test]
fn a_two_fold_linear_pattern_of_the_hole_matches_the_transform_delta() {
    // the second hole 16 mm along X from the first: centres at x = 12 and 28
    let (_, r) = scratch(
        vec![Feature::LinearPattern {
            name: "Holes".into(),
            original: "hole".into(),
            direction: 1,
            along: Along::X,
            spacing: Mm(16.0),
            occurrences: 2,
        }],
        "PatternRehearsal",
    );
    state_ok(&r, "hole");
    state_ok(&r, "Holes");
    let pad = reported(&r, "pad");
    let before = reported(&r, "hole");
    let after = reported(&r, "Holes");
    // the delta of the Hole, as the board derives it from the box
    let cut = Step::Boolean {
        shape: ProfileShape::Circle,
        op: Operation::SubtractiveThrough,
    }
    .delta(pad)
    .expect("the cut delta");
    let predicted = postcondition(
        before,
        &[Step::Transform {
            source: cut,
            instances: 2,
        }],
    );
    println!(
        "pattern: before {before:?}\n         after  {after:?}\n         predicted {predicted:?}"
    );
    assert_eq!(predicted, Ok(after), "Transform delta against the kernel");
}

fn fillet(name: &str, edges: &[&str]) -> Feature {
    Feature::Fillet {
        name: name.into(),
        base: "hole".into(),
        edges: edges.iter().map(|e| (*e).to_owned()).collect(),
        radius: Mm(2.0),
    }
}

/// Two corner edges that share no vertex: the delta scales with the edge count.
#[test]
fn two_isolated_filleted_edges_scale_the_local_op_delta() {
    // Edge1 is the vertical edge at (0,0), Edge8 the one at (40,20)
    let (_, r) = scratch(vec![fillet("Round", &["Edge1", CORNER_EDGE])], "FilletTwo");
    state_ok(&r, "Round");
    let before = reported(&r, "hole");
    let after = reported(&r, "Round");
    let predicted = postcondition(before, &[Step::LocalOp { edges: 2 }]);
    println!("two fillets: after {after:?} predicted {predicted:?}");
    assert_eq!(predicted, Ok(after));
}

/// Red: edges that meet at a vertex are outside the delta's assumption, and
/// the kernel says so: its counts are not two isolated fillets'.
#[test]
fn edges_that_share_a_vertex_are_not_covered_by_the_delta() {
    // Edge8 (vertical) and Edge10 (top, along y) meet at (40,20,10)
    let (_, r) = scratch(
        vec![fillet("Round", &[CORNER_EDGE, "Edge10"])],
        "FilletMeet",
    );
    state_ok(&r, "Round");
    let before = reported(&r, "hole");
    let after = reported(&r, "Round");
    let isolated = postcondition(before, &[Step::LocalOp { edges: 2 }]);
    println!("meeting fillets: after {after:?} isolated-delta {isolated:?}");
    assert_ne!(isolated, Ok(after));
}
