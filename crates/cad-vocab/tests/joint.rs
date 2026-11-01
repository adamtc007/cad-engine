//! The bolted joint, checked (T5.5, the joint rule of cad-core-035-R5 OQ2): a
//! bolt layout tapped, mated to one cleared, is the bolt's own: the tapped holes
//! the thread's tap drill (the major less the pitch), the cleared holes one of
//! ISO 273's series for the major. A board rule on the interfaces' facts, kernel
//! neutral, so it is a check (C0095) and not a test of one kernel's build.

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

/// A tapped base and a cover with clearance, a bolt circle each, as written.
fn joined(tapped: &str, cleared: &str) -> Report {
    check(
        &format!(
            "tbd part :as base :envelope 300 mm 200 mm 40 mm
base expose :kind bolt-circle {tapped} :count 4 off :pcd Ø50 mm :as ring
tbd part :as cover :envelope 300 mm 200 mm 12 mm
cover expose :kind bolt-circle {cleared} :count 4 off :pcd Ø50 mm :as ring
base instance :as base-1
base-1 ground
cover instance :as cover-1
cover-1.ring base-1.ring mate :as bolted
"
        ),
        &Lexicon::base().expect("lexicon"),
    )
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

#[test]
fn the_tap_drill_and_the_clearance_make_the_bolt() {
    // the shop's M6: Ø5 tapped, Ø6.6 (medium) cleared
    let r = joined(":nominal Ø5 mm :thread M6x1", ":nominal Ø6.6 mm");
    assert!(r.is_clean(), "{:?}", r.problems());
    // the tap drill Ø5.5, or a clearance of no series, is refused with the thread named
    let r = joined(":nominal Ø5.5 mm :thread M6x1", ":nominal Ø6.6 mm");
    assert_eq!(codes(&r), ["C0095"]);
    assert!(
        format!("{:?}", r.problems()[0]).contains("M6x1"),
        "{:?}",
        r.problems()
    );
    let r = joined(":nominal Ø5 mm :thread M6x1", ":nominal Ø6.5 mm");
    assert_eq!(codes(&r), ["C0095"]);
}
