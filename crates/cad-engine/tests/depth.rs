//! Depth terminators: a blind pocket, a pocket to a depth that reaches the far face, a
//! pocket up to a face, and the split of a face by a blind slot that makes `top-of` Ambiguous.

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

use cad_board::api::{board::Why, select::Resolution};
use cad_engine::api::{
    build::{build, build_file},
    outcome::{Outcome, Source, Status},
};
use cad_vocab::api::check::ProblemKind;
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

const BLOCK: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\n";

fn euler(o: &Outcome, label: &str) -> (u32, u32, u32, u32, u32, u32) {
    let e = o
        .features()
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("{label}: {:?}", o.failures()))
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
fn a_blind_bore_is_predicted_to_the_kernels_counts_and_the_volume_is_the_hand_value() {
    // read beside the shop library (`blind-bore`)
    let o = build_file(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/spindle-housing-blind.cad"),
        &dir("blind"),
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
    assert_eq!(source_of(&o, "bore.hole"), Source::Predicted);
    // the box (8,12,6,6,1,0) and a blind circle: a floor and a wall, genus unchanged
    assert_eq!(euler(&o, "bore.hole"), (10, 15, 8, 9, 1, 0));
    // then four through holes
    assert_eq!(source_of(&o, "holes"), Source::Predicted);
    assert_eq!(euler(&o, "holes"), (18, 27, 12, 21, 1, 4));
    let pi = std::f64::consts::PI;
    let k = o.kernel().expect("kernel");
    assert!(
        (k.volume - (576000.0 - 400.0 * pi * 40.0 - 4.0 * 16.0 * pi * 60.0)).abs() < 1e-3,
        "{}",
        k.volume
    );
}

#[test]
fn a_depth_that_reaches_the_far_face_is_a_through_cut() {
    for depth in ["60 mm", "75 mm"] {
        let src = format!(
            "{BLOCK}xy sketch c :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\nc {depth} to-depth pocket :as bore\n"
        );
        let o = build(&src, &dir("deep"));
        assert_eq!(
            o.status(),
            Status::Built,
            "{depth}: {:?} {:?}",
            o.failures(),
            o.problems()
        );
        assert_eq!(source_of(&o, "bore"), Source::Predicted, "{depth}");
        assert_eq!(euler(&o, "bore"), (10, 15, 7, 9, 1, 1), "{depth}");
    }
}

/// A slot across the whole top, blind: the top face of the block is cut in two.
const SLOT: &str = "xy sketch slot :at 60 mm\n  -10 mm 30 mm at 140 mm 20 mm rect\nend-sketch\nslot 10 mm to-depth pocket :as groove\n";

#[test]
fn a_blind_slot_across_the_top_splits_it_and_top_of_is_ambiguous_from_source() {
    // the slot reaches the face's edges, so the board does not predict it: the kernel does
    let src = format!(
        "{BLOCK}{SLOT}block top-of sketch lid :at 0 mm\n  block top-of centre-of Ø10 mm circle\nend-sketch\n"
    );
    let o = build(&src, &dir("split"));
    assert_eq!(o.status(), Status::Failed);
    // the groove is the kernel's word: a slot is the kernel's to say
    assert!(
        o.settled().contains(&"groove".to_owned()),
        "{:?}",
        o.settled()
    );
    // the top is two faces, both listed; nothing was chosen
    let r = o.board().refs()[0];
    let Some(Resolution::Ambiguous(_)) = o.board().ref_resolution(r) else {
        panic!("{:?} {:?}", o.board().ref_resolution(r), o.failures());
    };
    let detail = o.board().describe_resolution(r);
    assert!(
        detail.starts_with("ambiguous: {Face") && detail.contains(" or {Face"),
        "{detail}"
    );
    // and `sketch` on it is refused with that Why
    let refused = o.problems().iter().find_map(|p| {
        if let ProblemKind::ReferenceRefused { word, why, .. } = &p.kind
            && word == "sketch"
        {
            Some(*why)
        } else {
            None
        }
    });
    assert_eq!(refused, Some(Why::ReferenceAmbiguous(r)));
}

#[test]
fn a_pocket_up_to_a_resolved_face_is_lowered_with_that_face() {
    let src = format!(
        "{BLOCK}xy sketch c :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\nc block bottom-of up-to pocket :as bore\n"
    );
    let o = build(&src, &dir("upto"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // up to the far face is the kernel's to say; it settles as the through bore
    assert_eq!(source_of(&o, "bore"), Source::Settled);
    assert_eq!(euler(&o, "bore"), (10, 15, 7, 9, 1, 1));
    let pi = std::f64::consts::PI;
    let k = o.kernel().expect("kernel");
    assert!(
        (k.volume - (576000.0 - 24000.0 * pi)).abs() < 1e-3,
        "{}",
        k.volume
    );
}
