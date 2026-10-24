//! Footprints: every cut records where it takes material away. A cut or a
//! pattern copy that crosses an earlier cut is the kernel's to say (a gap with
//! the crossing named), never a prediction the kernel contradicts. A ring
//! through the solid is refused at check; a blind ring is a groove, predicted.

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
    outcome::{Failure, Outcome, Source, Status},
};
use cad_vocab::api::{
    check::{ProblemKind, check},
    lexicon::Lexicon,
};
use std::f64::consts::PI;
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

const BLOCK: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\n";
const BORE: &str = "xy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bore\n";

fn feature<'a>(o: &'a Outcome, label: &str) -> &'a cad_engine::api::outcome::FeatureFacts {
    o.features()
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("{label}: {:?}", o.failures()))
}

fn euler(o: &Outcome, label: &str) -> (u32, u32, u32, u32, u32, u32) {
    let e = feature(o, label).facts.euler;
    (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
}

/// The crossing `check` names for a word: why the kernel is needed. (Once the
/// kernel has settled the feature, `build` lists it under `settled`.)
fn crossing(src: &str, word: &str) -> Option<String> {
    let r = check(src, &Lexicon::base().expect("lexicon"));
    r.problems().iter().find_map(|p| {
        if let ProblemKind::Unpredicted {
            word: w, crossing, ..
        } = &p.kind
            && w == word
        {
            crossing.clone()
        } else {
            None
        }
    })
}

#[test]
fn a_hole_patterned_across_the_bore_is_the_kernels_to_say_not_a_mismatch() {
    // the copy at (42, 40) cuts into the bore's wall
    let src = format!(
        "{BLOCK}{BORE}xy sketch bolt :at 60 mm\n  30 mm 40 mm at Ø8 mm circle\nend-sketch\nbolt through pocket :as hole1\nhole1 linear :count 2 off :spacing 12 mm :along x :as row\n"
    );
    assert_eq!(crossing(&src, "linear").as_deref(), Some("bore"));
    let o = build(&src, &dir("footprint-pattern"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(o.settled(), ["row"]);
    assert_eq!(feature(&o, "row").source, Source::Settled);
    assert_eq!(feature(&o, "hole1").source, Source::Predicted);
    // the copy merged with the bore: one hole fewer than the sum would say
    assert_eq!(euler(&o, "row").5, 2);
}

#[test]
fn a_side_hole_into_the_bore_is_the_kernels_to_say() {
    // 30 mm deep from the front at x = 60 reaches y = 30, inside the bore (y 20..60)
    let src = format!(
        "{BLOCK}{BORE}block front-of sketch side :at 0 mm\n  origin Ø10 mm circle\nend-sketch\nside 30 mm to-depth pocket :as oilway\n"
    );
    let o = build(&src, &dir("footprint-side"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(feature(&o, "oilway").source, Source::Settled);
    // short of it, 15 mm deep, it is predicted
    let o = build(
        &src.replace("30 mm to-depth", "15 mm to-depth"),
        &dir("footprint-side-short"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(feature(&o, "oilway").source, Source::Predicted);
}

const RING: &str = "xy sketch ring :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\n  60 mm 40 mm at Ø20 mm circle\nend-sketch\n";

#[test]
fn a_ring_through_the_solid_is_refused_at_check() {
    let o = build(
        &format!("{BLOCK}{RING}ring through pocket :as holed\n"),
        &dir("footprint-ring-through"),
    );
    assert_eq!(o.status(), Status::Failed);
    match o.failures() {
        [Failure::Check(problems)] => assert!(
            matches!(&problems[0].kind, ProblemKind::WouldSplitSolid { sketch, .. } if sketch == "ring"),
            "{problems:?}"
        ),
        other => panic!("{other:?}"),
    }
    assert!(o.kernel().is_none());
}

#[test]
fn a_blind_ring_is_a_groove_predicted_and_borne_out() {
    let o = build(
        &format!("{BLOCK}{RING}ring 20 mm to-depth pocket :as groove\n"),
        &dir("footprint-ring-blind"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(feature(&o, "groove").source, Source::Predicted);
    // the box (8,12,6,6,1,0) and (4,6,4,6,0,0): floor, two walls, their rims and seams, the island's top
    assert_eq!(euler(&o, "groove"), (12, 18, 10, 12, 1, 0));
    let v = o.kernel().expect("kernel").volume;
    assert!((v - (576000.0 - 300.0 * PI * 20.0)).abs() < 1e-3, "{v}");
}

const CORNERS: &str = "block sides-of edges-of vertical 5 mm fillet :as corners\n";

/// A fillet's footprint is the box round the edges it dresses, grown by its
/// radius: a later cut into it is the kernel's to say, naming the fillet; a
/// cut clear of it is predicted.
#[test]
fn a_cut_into_a_fillet_is_the_kernels_to_say_naming_the_fillet() {
    let nick = |x: f64, y: f64| {
        format!(
            "{BLOCK}{BORE}{CORNERS}xy sketch nick :at 60 mm\n  {x} mm {y} mm at Ø3 mm circle\nend-sketch\nnick through pocket :as notch\n"
        )
    };
    // the corner's fillet runs 5 mm in from x = 0 and y = 0: a Ø3 hole at (2, 2) breaks into it
    let o = build(&nick(2.0, 2.0), &dir("footprint-fillet-into"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(feature(&o, "corners").source, Source::Predicted);
    assert_eq!(feature(&o, "notch").source, Source::Settled);
    assert_eq!(crossed(&o, "notch").as_deref(), Some("corners"));
    // at (12, 12) the hole is clear of the box: the board predicts it, and the kernel agrees
    let o = build(&nick(12.0, 12.0), &dir("footprint-fillet-clear"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(feature(&o, "notch").source, Source::Predicted);
    assert_eq!(crossed(&o, "notch"), None);
    assert_eq!(o.unpredicted(), 0);
}

/// What the board, with the kernel's facts, says a cut crosses.
fn crossed(o: &Outcome, label: &str) -> Option<String> {
    let b = o.board();
    let c = b.crossing(b.find(label)?)?;
    b.label(c).map(str::to_owned)
}
