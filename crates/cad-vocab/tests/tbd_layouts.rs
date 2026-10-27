//! A tbd part's interfaces take every optional slot a made site does (T7.0
//! step 0a; ruled 2026-10-27 on cad-core-023 S1, the owner's note in
//! interface.dsl): a bolt layout's `:count :pcd :at :across :by`, a face's
//! pitch circle. None is required of a placeholder: what it declares is held
//! to its mate (C0068, as for made sites), what it leaves out stays open, and
//! the belt row reads a tbd pitch circle.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_board::api::assembly::{Layout, MateId};
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

fn lexicon() -> Lexicon {
    Lexicon::base().expect("lexicon")
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

/// A tbd base and a tbd foot, each offering a bolt layout as written.
fn bolted(base: &str, foot: &str) -> Report {
    check(
        &format!(
            "tbd part :as base :envelope 300 mm 200 mm 40 mm
base expose :kind face :as seat
base expose {base} :as seat-bolts
tbd part :as foot :envelope 100 mm 100 mm 20 mm
foot expose :kind face :as underside
foot expose {foot} :as feet
base instance :as base-1
base-1 ground
foot instance :as foot-1
foot-1.underside base-1.seat mate :as on-seat
foot-1.feet base-1.seat-bolts mate :as bolted
"
        ),
        &lexicon(),
    )
}

/// Red before T7.0: refused C0010, "a tbd part offers … only".
#[test]
fn a_tbd_bolt_layout_is_offered_with_its_layout() {
    let r = bolted(
        ":kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 120 mm",
        ":kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 120 mm",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = check(
        "tbd part :as carrier\ncarrier expose :kind bolt-circle :nominal Ø9 mm :count 6 off :pcd Ø140 mm :at 30 deg :as bolts\n",
        &lexicon(),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(
        r.offers()[0].layout,
        Some(Layout::Circle {
            count: 6,
            pcd: 140.0,
            at: Some(30.0)
        })
    );
}

/// What a placeholder declares is held to its mate, as a made site's is.
#[test]
fn a_tbd_layout_is_held_to_its_mate() {
    let r = bolted(
        ":kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 160 mm",
        ":kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 120 mm",
    );
    assert_eq!(codes(&r), ["C0068"], "{:?}", r.problems());
    // what it leaves out is open, not wrong
    let r = bolted(
        ":kind bolt-pattern :nominal Ø13 mm",
        ":kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 120 mm",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
}

/// A slot no made site of the kind takes is refused on a tbd as on a made site.
#[test]
fn a_slot_the_kind_does_not_take_is_refused_as_for_a_made_site() {
    let r = check(
        "tbd part :as spindle\nspindle expose :kind journal :nominal Ø40 mm :count 4 off :as journal\n",
        &lexicon(),
    );
    assert_eq!(codes(&r), ["C0010"], "{:?}", r.problems());
    assert!(
        r.problems()[0].kind.message().contains("takes no `:count`"),
        "{}",
        r.problems()[0].kind.message()
    );
    // a face takes no nominal, tbd or made (S1b ruled no)
    let r = check(
        "tbd part :as bed\nbed expose :kind face :nominal 200 mm :as way\n",
        &lexicon(),
    );
    assert_eq!(codes(&r), ["C0010"], "{:?}", r.problems());
}

/// The belt row reads a tbd pitch circle: two tbd faces with pitch circles,
/// face on face, closing a loop through the ground, are a belt.
#[test]
fn the_belt_row_reads_a_tbd_pitch_circle() {
    let r = check(
        "tbd part :as bed :envelope 600 mm 200 mm 200 mm
bed expose :kind face :as seat
bed expose :kind face :as end
tbd part :as spindle :envelope Ø90 mm 400 mm
spindle expose :kind face :as base
spindle expose :kind face :pcd Ø80 mm :as groove
tbd part :as drive :envelope 200 mm 200 mm 200 mm
drive expose :kind face :as foot
drive expose :kind face :pcd Ø160 mm :as groove
bed instance :as bed-1
bed-1 ground
spindle instance :as spindle-1
spindle-1.base bed-1.seat mate :as on-seat
drive instance :as drive-1
drive-1.foot bed-1.end mate :as on-end
spindle-1.groove drive-1.groove mate :as belted
",
        &lexicon(),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let belt = b
        .iter::<MateId>()
        .into_iter()
        .filter_map(|id| b.get(id))
        .find(|m| m.name() == "belted")
        .expect("the belt");
    assert_eq!(belt.belt(), Some(2.0));
}
