//! The ledger over a structure of tbd parts (T7.0 step 0b; ruled 2026-10-27
//! on cad-core-023 S2): a pending mate's freedom removal is predicted from
//! its two interfaces' kinds (Law 12: the same joint reading the bare check
//! uses for C0069), so a design of envelopes has a mobility and names the
//! freedoms it leaves; placement stays Pending until the parts are made.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_board::api::assembly::InstanceId;
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

const STRUCTURE: &str = "tbd part :as bed :envelope 1200 mm 200 mm 200 mm
bed expose :kind face :as seat
bed expose :kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 120 mm :as seat-bolts
bed expose :kind face :as way
bed expose :kind face :as way-side
tbd part :as headstock :envelope 300 mm 200 mm 250 mm
headstock expose :kind face :as base
headstock expose :kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 120 mm :as feet
headstock expose :kind bore :nominal Ø60 mm :fit H7 :as bearing
headstock expose :kind face :as thrust-face
tbd part :as spindle :envelope Ø90 mm 400 mm
spindle expose :kind journal :nominal Ø60 mm :fit g6 :as journal
spindle expose :kind shoulder :nominal Ø90 mm :as collar
tbd part :as saddle :envelope 300 mm 400 mm 60 mm
saddle expose :kind face :as on-way
saddle expose :kind face :as tongue
bed instance :as bed-1
bed-1 ground
headstock instance :as headstock-1
headstock-1.base bed-1.seat mate :as on-seat
headstock-1.feet bed-1.seat-bolts mate :as bolted
spindle instance :as spindle-1
spindle-1.journal headstock-1.bearing mate :as in-bearing
spindle-1.collar headstock-1.thrust-face mate :as thrust
saddle instance :as saddle-1
saddle-1.on-way bed-1.way mate :as on-way
saddle-1.tongue bed-1.way-side mate :as on-rail
";

fn structure() -> Report {
    let r = check(STRUCTURE, &Lexicon::base().expect("lexicon"));
    assert!(r.is_clean(), "{:?}", r.problems());
    r
}

/// Red before T7.0: removed 0, mobility 24 (four instances, one grounded, 3 × 6).
#[test]
fn a_pending_mates_removal_is_predicted_from_its_kinds() {
    let r = structure();
    let dof = r.board().assembly_dof();
    // fixed 6 (face + bolts), revolute 5 (journal + shoulder), prismatic 5 (two faces)
    assert_eq!(dof.counts(), (4, 1, 16));
    assert_eq!(dof.mobility(), 2);
}

/// Each instance's freedoms named by the joint its mates' kinds make; still
/// pending: the instance is not placed until its parts are made.
#[test]
fn the_freedoms_over_envelopes_are_named_and_still_pending() {
    let r = structure();
    let b = r.board();
    let name = |i: InstanceId| b.get(i).map(|i| i.name().to_owned()).unwrap();
    let each: Vec<(String, u32, Vec<String>, bool)> = b
        .mobility()
        .iter()
        .map(|m| (name(m.instance()), m.dof(), m.freedoms(), m.pending()))
        .collect();
    let find = |n: &str| each.iter().find(|e| e.0 == n).cloned().unwrap();
    assert_eq!(find("bed-1").1, 0);
    assert_eq!(
        find("headstock-1"),
        ("headstock-1".to_owned(), 0, vec![], true)
    );
    assert_eq!(
        find("spindle-1"),
        (
            "spindle-1".to_owned(),
            1,
            vec!["about the axis".to_owned()],
            true
        )
    );
    assert_eq!(
        find("saddle-1"),
        (
            "saddle-1".to_owned(),
            1,
            vec!["along the line the faces meet in".to_owned()],
            true
        )
    );
    // and the solver places none of them
    assert!(
        b.iter::<InstanceId>()
            .iter()
            .filter_map(|i| b.get(*i))
            .all(|i| i.grounded() || !i.solved()),
    );
}
