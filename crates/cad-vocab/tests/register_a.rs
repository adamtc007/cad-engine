//! Register v0.5's A rows (T6.6, gap 13): steps the corpus settled the same
//! way every time, promoted from `NeedsRehearsal(BooleanWithBase)` to
//! predicted under each row's stated condition, read on the examples the row
//! names, before the kernel speaks.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

fn example(name: &str) -> Report {
    let path = format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"));
    let src = std::fs::read_to_string(&path).unwrap();
    check(&src, &Lexicon::base().unwrap())
}

/// The counts the board predicts for the feature `label`, as
/// (V, E, F, L, S, G).
fn predicted(r: &Report, label: &str) -> (u32, u32, u32, u32, u32, u32) {
    let b = r.board();
    let id = b.find(label).unwrap();
    let f = b
        .postcondition(id)
        .unwrap_or_else(|g| panic!("{label}: {g:?}"));
    let e = f.euler;
    (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
}

/// REG-A1: a groove of a rectangle with one side on the axis, the axis a
/// frame axis, into a pad: the cylinder it turns strictly inside the box's
/// end faces and spanning it, apart from every earlier cut, is a through
/// circle (+2,+3,+1,+3,0,+1). The bearing block's bore: the 40 × 60 × 28
/// block (8,12,6,6,1,0) bored Ø12 end to end.
#[test]
fn reg_a1_the_bearing_blocks_bore_is_predicted() {
    let r = example("feed-bearing-block.cad");
    assert!(
        !r.problems()
            .iter()
            .any(|p| format!("{:?}", p.kind).contains("\"groove\"")),
        "{:?}",
        r.problems()
    );
    assert_eq!(predicted(&r, "block"), (8, 12, 6, 6, 1, 0));
    assert_eq!(predicted(&r, "bored"), (10, 15, 7, 9, 1, 1));
}

/// REG-A1 on its second design, the half-nut's thread bore (Ø16 in the
/// 40 × 40 × 28 block); and outside the condition the kernel's still: a bore
/// short of the far end (not spanning), or one breaking the block's top.
#[test]
fn reg_a1_holds_on_the_half_nut_and_nowhere_past_its_condition() {
    let r = example("feed-half-nut.cad");
    assert_eq!(predicted(&r, "bored"), (10, 15, 7, 9, 1, 1));
    let path = format!(
        "{}/../../examples/feed-bearing-block.cad",
        env!("CARGO_MANIFEST_DIR")
    );
    let src = std::fs::read_to_string(&path).unwrap();
    for (from, to) in [
        ("40 mm journal :as bore", "30 mm journal :as bore"),
        (
            "origin Ø12 mm shoulder :as mouth",
            "origin Ø24 mm shoulder :as mouth",
        ),
    ] {
        assert!(src.contains(from));
        let r = check(&src.replace(from, to), &Lexicon::base().unwrap());
        let b = r.board();
        assert!(
            b.postcondition(b.find("bored").unwrap()).is_err(),
            "{to}: predicted past the condition"
        );
    }
}

/// REG-A2: four through circles into the grooved block, each apart from the
/// bore: the groove's footprint is the cylinder it turns, so a later cut's
/// crossings are counted outline by outline, not over the box round all
/// four (+8,+12,+4,+12,0,+4). Both blocks then check clean.
#[test]
fn reg_a2_the_bolt_holes_through_the_bored_block_are_predicted() {
    for ex in ["feed-bearing-block.cad", "feed-half-nut.cad"] {
        let r = example(ex);
        // T7.5 step 5 (cad-core-029-R4): each block's bore is turned flush
        // with its end face, so W0006 says so (a warning, nothing else)
        let said: Vec<&str> = r.problems().iter().map(|p| p.kind.code()).collect();
        assert_eq!(said, ["W0006"], "{ex}: {:?}", r.problems());
        assert_eq!(predicted(&r, "bolted"), (18, 27, 11, 21, 1, 5), "{ex}");
    }
}
