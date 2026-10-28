//! Mates and the fit check (T3.2 step 2; V&S: Validity is tiered, "Do two
//! interfaces fit"): `mate` joins two instances at an interface of each, by
//! the kinds' pair, checked before anything is built against what the parts'
//! own files declare: a journal in a bore of its nominal with its ISO 286
//! fit reported, a face on a face, bolt layouts alike, an axis on an axis.
//! Anything else is refused naming both kinds; a mate on a tbd part's
//! interface is pending, not an error. `ground` fixes an instance.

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

use cad_board::api::assembly::{BoundingBox, PartFacts};
use cad_board::api::assembly::{Fit, InstanceId, InterfaceKind, MateId, Mating, PartInterface};
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Offers, Parts, Report, check, check_assembly},
    lexicon::Lexicon,
};

fn lexicon() -> Lexicon {
    Lexicon::base().expect("lexicon")
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

/// What each example part's own file declares, as the runtime reads it.
fn offers() -> Offers {
    let mut o = Offers::new();
    for file in ["spindle-housing-interfaces.cad", "bearing-cap.cad"] {
        let src = std::fs::read_to_string(format!("../../examples/{file}")).expect("source");
        o.insert(file.to_owned(), check(&src, &lexicon()).offers());
    }
    // a made shaft, as its own file would declare it
    o.insert(
        "shaft.cad".to_owned(),
        vec![PartInterface {
            name: "journal".to_owned(),
            kind: InterfaceKind::Journal,
            nominal: Some(40.0),
            fit: Fit::parse("g6"),
            thread: None,
            layout: None,
            geometry: None,
        }],
    );
    o
}

const PARTS: &str = "part \"spindle-housing-interfaces.cad\" :as housing
part \"bearing-cap.cad\" :as cap
part \"shaft.cad\" :as shaft
tbd part :as spindle :envelope Ø50 mm 300 mm
spindle expose :kind journal :nominal Ø40 mm :as journal
housing instance :as housing-1
cap instance :as cap-1
shaft instance :as shaft-1
spindle instance :as spindle-1
";

fn assembly(mates: &str) -> Report {
    check_assembly(
        &format!("{PARTS}{mates}"),
        &lexicon(),
        &Parts::new(),
        &offers(),
    )
}

#[test]
fn the_parts_offer_what_their_own_files_declare() {
    let o = offers();
    let names = |f: &str| -> Vec<String> { o[f].iter().map(|i| i.name.clone()).collect() };
    assert_eq!(
        names("spindle-housing-interfaces.cad"),
        ["bore", "top", "feet", "bottom"]
    );
    assert_eq!(
        names("bearing-cap.cad"),
        ["bore", "seat", "top", "bolt-holes"]
    );
    let feet = &o["spindle-housing-interfaces.cad"][2];
    assert_eq!(feet.kind, InterfaceKind::BoltPattern);
    assert!(feet.layout.is_some() && feet.geometry.is_none());
}

/// A face on a face, holes on holes alike, a journal in a bore of its
/// nominal: three mates on the board, each joining two instances, with the
/// fit of the made journal reported and the tbd spindle's left open.
#[test]
fn interfaces_that_fit_are_mated() {
    let r = assembly(
        "housing-1 ground
cap-1 interface seat housing-1 interface top mate :as cap-on-top
cap-1 interface bolt-holes housing-1 interface feet mate :as cap-bolted
shaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore
spindle-1 interface journal cap-1 interface bore mate :as spindle-in-cap
",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let mates: Vec<_> = b
        .iter::<MateId>()
        .into_iter()
        .map(|m| b.get(m).unwrap())
        .collect();
    let kinds: Vec<Mating> = mates.iter().map(|m| m.mating()).collect();
    assert_eq!(
        kinds,
        [
            Mating::FaceOnFace,
            Mating::BoltPatterns,
            Mating::JournalInBore,
            Mating::JournalInBore
        ]
    );
    let fit = mates[2].fit().unwrap().as_ref().unwrap();
    assert_eq!(
        fit.describe(),
        "Ø40 H7/g6: a clearance fit, clearance 9 to 50 µm"
    );
    assert!(
        mates[3].fit().unwrap().is_err(),
        "a tbd journal declares no class"
    );
    let housing = b
        .iter::<InstanceId>()
        .into_iter()
        .find(|i| b.get(*i).unwrap().name() == "housing-1")
        .unwrap();
    assert!(b.get(housing).unwrap().grounded());
    assert_eq!(mates[0].ends()[1].instance(), housing);
}

/// Red: a Ø38 journal in the Ø40 H7 bore is refused with the fit named.
#[test]
fn a_journal_of_another_nominal_is_refused_with_its_fit() {
    let r = check_assembly(
        &format!(
            "{PARTS}tbd part :as thin\nthin expose :kind journal :nominal Ø38 mm :as journal\nthin instance :as thin-1\nthin-1 interface journal housing-1 interface bore mate :as thin-in-bore\n"
        ),
        &lexicon(),
        &Parts::new(),
        &offers(),
    );
    assert_eq!(codes(&r), ["C0067"], "{:?}", r.problems());
    let m = r.problems()[0].kind.message();
    assert!(
        m.contains("Ø38 journal") && m.contains("Ø40 bore") && m.contains("H7/"),
        "{m}"
    );
}

/// Red: kinds that make no pair are refused naming both; a mate joins two
/// instances; an interface not offered is named with those that are; a
/// part's own interface is not an instance's.
#[test]
fn what_does_not_mate_is_refused() {
    for (mates, code, says) in [
        (
            "cap-1 interface seat housing-1 interface bore mate :as m\n",
            "C0066",
            "a face does not mate with a bore",
        ),
        (
            "housing-1 interface top housing-1 interface top mate :as m\n",
            "C0065",
            "both its interfaces are of one",
        ),
        (
            "housing-1 interface side\n",
            "C0063",
            "offers no interface `side`: it offers bore, top, feet, bottom",
        ),
        (
            "spindle.journal housing-1 interface bore mate :as m\n",
            "C0064",
            "not the part's",
        ),
    ] {
        let r = assembly(mates);
        assert_eq!(codes(&r), [code], "{mates}: {:?}", r.problems());
        let m = r.problems()[0].kind.message();
        assert!(m.contains(says), "{mates}: {m}");
    }
    // a mate is named, like everything else, once
    let r = assembly(
        "cap-1 interface seat housing-1 interface top mate :as m\ncap-1 interface bolt-holes housing-1 interface feet mate :as m\n",
    );
    assert_eq!(codes(&r), ["C0019"], "{:?}", r.problems());
    let r = assembly("cap-1 interface seat housing-1 interface top mate\n");
    assert_eq!(codes(&r), ["C0036"], "{:?}", r.problems());
}

/// A check of the assembly's file alone has not read the made parts' files:
/// what their interfaces are is not known there, and nothing is guessed;
/// the tbd part's interfaces are on this board and are checked.
#[test]
fn a_check_of_the_file_alone_leaves_made_parts_to_their_files() {
    let r = check(
        &format!("{PARTS}cap-1 interface seat housing-1 interface top mate :as m\n"),
        &lexicon(),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    assert!(r.board().iter::<MateId>().is_empty());
    let r = check(
        &format!("{PARTS}spindle-1 interface journal spindle-1 interface journal mate :as m\n"),
        &lexicon(),
    );
    assert_eq!(codes(&r), ["C0065"], "{:?}", r.problems());
}

/// The assembly DoF ledger (T3.2 step 3): six per instance, six taken by
/// `ground`, and per pair the joint its mates make by the mate table; the
/// mobility after every mate; a pair whose mate waits on a tbd part has its
/// removal predicted from the kinds, still pending (cad-core-023 S2).
#[test]
fn the_ledger_counts_each_mate_and_reports_mobility_after_it() {
    let r = assembly(
        "housing-1 ground
cap-1 interface seat housing-1 interface top mate :as cap-on-top
cap-1 interface bolt-holes housing-1 interface feet mate :as cap-bolted
shaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore
spindle-1 interface journal cap-1 interface bore mate :as spindle-in-cap
",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let name = |i: InstanceId| b.get(i).unwrap().name().to_owned();
    let tree: Vec<(String, u32, bool)> = b
        .mobility()
        .iter()
        .map(|m| (name(m.instance()), m.dof(), m.pending()))
        .collect();
    assert_eq!(
        tree,
        [
            ("housing-1".to_owned(), 0, false),
            ("cap-1".to_owned(), 0, false),
            ("shaft-1".to_owned(), 2, false),
            ("spindle-1".to_owned(), 2, true),
        ]
    );
    let shaft = &b.mobility()[2];
    assert_eq!(shaft.freedoms(), ["along the axis", "about the axis"]);
    let after: Vec<i64> = b.mobility_after_each_mate().iter().map(|m| m.1).collect();
    assert_eq!(after, [15, 12, 8, 4]);
    let dof = b.assembly_dof();
    assert_eq!(dof.counts(), (4, 1, 14));
    assert_eq!(dof.mobility(), 4);
    let spindle = &b.mobility()[3];
    assert_eq!(spindle.freedoms(), ["along the axis", "about the axis"]);
    // a journal in a bore and a face against it on one pair: revolute, 5
    let r = assembly(
        "housing-1 ground
shaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore
cap-1 interface seat housing-1 interface top mate :as cap-on-top
",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
}

/// Red: a mate that would take an instance below 0 is over-constrained
/// (C0069), refused at check as the sketch ledger refuses; so is grounding
/// what its mates already fix, or mating two grounded instances. A further
/// fastening on a pair its mates fix already is not: it is verified
/// (cad-core-014 ruling 3, T6.5).
#[test]
fn over_constraint_is_refused_at_check() {
    let seated = "housing-1 ground
cap-1 interface seat housing-1 interface top mate :as cap-on-top
cap-1 interface bolt-holes housing-1 interface feet mate :as cap-bolted
";
    let r = assembly(&format!(
        "{seated}cap-1 interface seat housing-1 interface top mate :as cap-on-top-again\n"
    ));
    assert!(r.is_clean(), "{:?}", r.problems());
    for (more, says) in [
        (
            "shaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore\nshaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore-again\n",
            "remove 8 degrees of freedom",
        ),
        ("cap-1 ground\n", "fixed already, through its mates"),
        ("housing-1 ground\n", "grounded already"),
    ] {
        let r = assembly(&format!("{seated}{more}"));
        assert_eq!(codes(&r), ["C0069"], "{more}: {:?}", r.problems());
        let m = r.problems()[0].kind.message();
        assert!(
            m.contains("over-constrained") && m.contains(says),
            "{more}: {m}"
        );
    }
    let r = assembly(
        "housing-1 ground\ncap-1 ground\ncap-1 interface seat housing-1 interface top mate :as m\n",
    );
    assert_eq!(codes(&r), ["C0069"], "{:?}", r.problems());
    assert!(r.problems()[0].kind.message().contains("both grounded"));
}

/// A loop, an instance reachable from the ground by two mate paths, is made:
/// the second path's mate is redundant, verified once the parts are built
/// (cad-core-005 ruling 3; C0070 now the verification's refusal). Red: a pair whose mates make no
/// joint the solver places is refused (C0071).
#[test]
fn a_mate_closing_a_loop_is_made_and_verified_not_placed_by() {
    let r = assembly(
        "housing-1 ground
cap-1 interface seat housing-1 interface top mate :as cap-on-top
shaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore
shaft-1 interface journal cap-1 interface bore mate :as shaft-in-cap
",
    );
    // made (cad-core-005 ruling 3): the tree places the shaft from its first
    // path, the housing's bore; the cap's bore is the redundant mate, which
    // nothing is placed by and which, before the parts are built, is not yet
    // verified (no geometry)
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let redundant: Vec<&str> = b
        .redundant_mates()
        .into_iter()
        .filter_map(|m| b.get(m).map(|m| m.name()))
        .collect();
    assert_eq!(redundant, ["shaft-in-cap"]);
    assert!(
        b.redundant_mates()
            .into_iter()
            .all(|m| b.verify(m).is_none())
    );
    let r = assembly(
        "cap-1 interface seat housing-1 interface top mate :as a\ncap-1 interface seat housing-1 interface top mate :as b\n",
    );
    assert_eq!(codes(&r), ["C0071"], "{:?}", r.problems());
}

/// Red: an instance placed by hand and by its mates is refused (T3.2 step
/// 4, C0072): the solver places a mated instance from the grounded one; the
/// grounded one, or one whose only mate waits on a tbd part, keeps the
/// place written.
#[test]
fn an_instance_placed_by_hand_and_by_its_mates_is_refused() {
    let mates = "housing-1 ground
cap-1 interface seat housing-1 interface top mate :as cap-on-top
cap-1 interface bolt-holes housing-1 interface feet mate :as cap-bolted
spindle-1 interface journal housing-1 interface bore mate :as spindle-in-bore
";
    let r = assembly(&format!(
        "housing-1 place :at 0 mm 0 mm 10 mm\nspindle-1 place :at 0 mm 200 mm 0 mm\n{mates}"
    ));
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = assembly(&format!("cap-1 place :at 0 mm 0 mm 80 mm\n{mates}"));
    assert_eq!(codes(&r), ["C0072"], "{:?}", r.problems());
    let m = r.problems()[0].kind.message();
    assert!(
        m.contains("mate `cap-on-top`") && m.contains("placed by hand and by its mates"),
        "{m}"
    );
}

/// Interface names are scoped to the part that exposes them (ruling 4 on
/// cad-asm-002): two tbd parts may both offer `journal`, and an assembly
/// addresses each through its instance; within one part a name is still
/// taken once.
#[test]
fn interface_names_are_scoped_to_their_part() {
    let r = assembly(
        "tbd part :as tailstock :envelope Ø50 mm 200 mm
tailstock expose :kind journal :nominal Ø40 mm :as journal
tailstock instance :as tailstock-1
housing-1 ground
spindle-1 interface journal housing-1 interface bore mate :as spindle-in-bore
tailstock-1 interface journal cap-1 interface bore mate :as tailstock-in-cap
",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let ends: Vec<String> = b
        .iter::<MateId>()
        .into_iter()
        .map(|m| {
            let e = &b.get(m).unwrap().ends()[0];
            format!(
                "{} {}",
                b.get(e.instance()).unwrap().name(),
                e.interface().name
            )
        })
        .collect();
    assert_eq!(ends, ["spindle-1 journal", "tailstock-1 journal"]);
    let r = assembly("spindle expose :kind journal :nominal Ø40 mm :as journal\n");
    assert_eq!(codes(&r), ["C0019"], "{:?}", r.problems());
    assert!(r.problems()[0].kind.message().contains("spindle.journal"));
}

/// A tbd part may declare a fit class on what it exposes (ruling 5 on
/// cad-asm-002): the fit is then reported, not open; a class not for the
/// kind is refused as for a made part.
#[test]
fn a_tbd_part_may_declare_its_fit() {
    let r = assembly(
        "tbd part :as tailstock :envelope Ø50 mm 200 mm
tailstock expose :kind journal :nominal Ø40 mm :fit g6 :as journal
tailstock instance :as tailstock-1
tailstock-1 interface journal housing-1 interface bore mate :as tailstock-in-bore
",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let m = b.get(b.iter::<MateId>()[0]).unwrap();
    assert_eq!(
        m.fit().unwrap().as_ref().unwrap().describe(),
        "Ø40 H7/g6: a clearance fit, clearance 9 to 50 µm"
    );
    // still pending: the part is tbd
    assert!(b.mate_pending(m));
    let r = assembly(
        "tbd part :as tailstock\ntailstock expose :kind journal :nominal Ø40 mm :fit H7 :as journal\n",
    );
    assert_eq!(codes(&r), ["C0046"], "{:?}", r.problems());
}

/// A mate on an interface a made part's own build left unresolved is
/// Pending with a query (ruling 3 on cad-asm-002), never silently mated.
#[test]
fn a_mate_on_an_unresolved_interface_of_a_made_part_is_pending() {
    let mut parts = Parts::new();
    parts.insert(
        "shaft.cad".to_owned(),
        PartFacts {
            hash: String::new(),
            complete: true,
            envelope: BoundingBox {
                min: [0.0; 3],
                max: [40.0, 40.0, 200.0],
            },
            volume: 1.0,
            mass: None,
            interfaces: offers()["shaft.cad"].clone(),
            assembly: None,
        },
    );
    let r = check_assembly(
        &format!(
            "{PARTS}housing-1 ground\nshaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore\n"
        ),
        &lexicon(),
        &parts,
        &offers(),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let m = b.get(b.iter::<MateId>()[0]).unwrap();
    assert!(b.mate_pending(m));
    let q = r
        .queries()
        .iter()
        .find(|q| q.node == "shaft-in-bore")
        .expect("a query on the mate");
    assert!(
        q.missing.contains("`journal` of `shaft-1`") && q.missing.contains("left it unresolved"),
        "{q:?}"
    );
    let shaft = b
        .mobility()
        .into_iter()
        .find(|i| b.get(i.instance()).unwrap().name() == "shaft-1")
        .unwrap();
    // pending, its removal predicted from the kinds: a journal in a bore, 4
    assert!(shaft.pending() && shaft.dof() == 2);
    // before any build the file's offers have no geometry, and that is no question
    let r = assembly(
        "housing-1 ground\nshaft-1 interface journal housing-1 interface bore mate :as shaft-in-bore\n",
    );
    assert!(r.queries().iter().all(|q| q.node != "shaft-in-bore"));
}

/// `pressed` (cad-core-005 OQ2): a journal pressed into a bore of its
/// nominal is a fixed joint, its fit reported as a running one's is; the
/// shaft has nothing left against the housing. Red: a pair that is not a
/// journal and a bore is refused, naming `mate` for it.
#[test]
fn a_journal_pressed_into_a_bore_is_fixed() {
    let r = assembly(
        "housing-1 ground
shaft-1 interface journal housing-1 interface bore pressed :as shaft-pressed-in
",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let mates: Vec<_> = b
        .iter::<MateId>()
        .into_iter()
        .map(|m| b.get(m).unwrap())
        .collect();
    assert_eq!(mates.len(), 1);
    assert_eq!(mates[0].mating(), Mating::Pressed);
    assert_eq!(mates[0].mating().name(), "journal-pressed-in-bore");
    assert_eq!(
        mates[0].mating().joint(),
        cad_board::api::ledger::MateKind::Fixed
    );
    assert!(mates[0].fit().is_some());
    let shaft = b
        .mobility()
        .into_iter()
        .find(|m| b.get(m.instance()).is_some_and(|i| i.name() == "shaft-1"))
        .unwrap();
    assert_eq!(shaft.dof(), 0);
    let r = assembly(
        "housing-1 ground
cap-1 interface seat housing-1 interface top pressed :as cap-pressed
",
    );
    assert_eq!(codes(&r), ["C0066"]);
    let m = r.problems()[0].kind.message();
    assert!(
        m.contains("`pressed` presses a journal into a bore") && m.contains("`mate`"),
        "{m}"
    );
}

/// OQ1(a) on cad-core-025-R2 (2026-10-28): a `bolt-pattern` with no `:by` is
/// one row of `:count` holes, each `:across` from the next (a slot reading,
/// no word): a plate's edge bolted to its neighbour's in a line. Two rows
/// mate when their counts and pitches agree; a row and a rectangle never do.
#[test]
fn a_bolt_pattern_with_no_by_is_one_row() {
    let src = "xy sketch s :at 0 mm
  origin 100 mm 20 mm rect
end-sketch
s 20 mm pad :as plate
plate top-of expose :kind face :as edge
plate top-of expose :kind bolt-pattern :nominal Ø11 mm :count 3 off :across 40 mm :as row
";
    let r = check(src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let row = r.offers().into_iter().find(|o| o.name == "row").unwrap();
    assert_eq!(
        row.layout,
        Some(cad_board::api::assembly::Layout::Row {
            count: 3,
            pitch: 40.0
        })
    );
    let mut o = offers();
    o.insert("strip.cad".to_owned(), r.offers());
    let mates = |m: &str| {
        check_assembly(
            &format!(
                "{PARTS}part \"strip.cad\" :as strip
strip instance :as strip-1
strip instance :as strip-2
housing-1 ground
{m}"
            ),
            &lexicon(),
            &Parts::new(),
            &o,
        )
    };
    let r = mates("strip-1 interface row strip-2 interface row mate :as in-line\n");
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = mates("strip-1 interface row housing-1 interface feet mate :as across\n");
    assert_eq!(codes(&r), ["C0068"], "{:?}", r.problems());
}

/// `place :travel <from> <to>` (M4, T7.2): the range of the one freedom an
/// instance's mates leave it, in its unit — deg about a turn, mm along a
/// slide — recorded on the board for the build's sweep; a range in the other
/// unit, or on an instance whose mates leave it more than one freedom, is
/// refused (C0091). Before it no source line could ask for a sweep.
#[test]
fn a_travel_is_the_range_of_the_one_freedom_its_mates_leave() {
    let src = |travel: &str| {
        format!(
            "tbd part :as base :envelope 100 mm 100 mm 20 mm
base expose :kind bore :nominal Ø20 mm :as pivot
base expose :kind face :as top
tbd part :as arm :envelope 200 mm 40 mm 20 mm
arm expose :kind journal :nominal Ø20 mm :as pin
arm expose :kind face :as under
base instance :as base-1
base-1 ground
arm instance :as arm-1
arm-1 place :at 0 mm 0 mm 20 mm {travel}
arm-1.pin base-1.pivot mate :as arm-on-pin
arm-1.under base-1.top mate :as arm-seated
"
        )
    };
    let r = check(&src(":travel -45 deg 90 deg"), &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let arm = r
        .board()
        .iter::<InstanceId>()
        .into_iter()
        .find_map(|i| r.board().get(i).filter(|i| i.name() == "arm-1").cloned())
        .unwrap();
    assert_eq!(arm.travel(), Some([-45.0, 90.0]));
    let r = check(&src(":travel 0 mm 90 mm"), &lexicon());
    assert_eq!(codes(&r), ["C0091"], "{:?}", r.problems());
    assert!(
        r.problems()[0]
            .kind
            .message()
            .contains("its range is in deg"),
        "{}",
        r.problems()[0].kind.message()
    );
    let r = check(&src(":travel 0 mm 90 deg"), &lexicon());
    assert!(!r.is_clean());
}

/// `variant :as <name>` (T7.3 step 0, cad-core-026 OQ5): the checker's word.
/// The engine builds a design of alternatives variant by variant, each its
/// own text holding its own `variant` line; one text naming two is a design
/// read whole (C0092), and one with no name is refused. Before the entry the
/// checker did not know the word: only the engine's split did.
#[test]
fn a_text_is_one_variant_of_its_design() {
    let src = |second: &str| {
        format!(
            "tbd part :as base :envelope 100 mm 100 mm 20 mm
base instance :as base-1
base-1 ground

variant :as huron
base instance :as holder-1

variant :as {second}
base instance :as holder-2
"
        )
    };
    let r = check(&src("huron"), &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = check(&src("direct-mount"), &lexicon());
    assert_eq!(codes(&r), ["C0092"], "{:?}", r.problems());
    let r = check("variant\n", &lexicon());
    assert_eq!(codes(&r), ["C0092"], "{:?}", r.problems());
}

/// `frame-at <axis> <face> :offset <length> :as <name>` (T7.3, cad-core-027-R3):
/// a frame on the assembly — its origin where the axis meets the face's plane,
/// moved the offset along the plane's normal, its directions that normal and
/// the axis — resolved where the mates left the instances. An axis lying in the
/// plane names no point (C0093); a part not yet built waits (Law 12).
#[test]
fn a_frame_is_where_an_axis_meets_a_face_moved_along_its_normal() {
    use cad_board::api::assembly::{CylinderSite, InterfaceGeometry, PlaneSite};
    let iface = |name: &str, kind, geometry| PartInterface {
        name: name.to_owned(),
        kind,
        nominal: None,
        fit: None,
        thread: None,
        layout: None,
        geometry: Some(geometry),
    };
    let bore = |direction| {
        iface(
            "bore",
            InterfaceKind::Bore,
            InterfaceGeometry::Cylinder(CylinderSite {
                point: [10.0, 20.0, 0.0],
                direction,
                diameter: 40.0,
                length: 50.0,
            }),
        )
    };
    let top = iface(
        "top",
        InterfaceKind::Face,
        InterfaceGeometry::Plane(PlaneSite {
            origin: [0.0, 0.0, 50.0],
            normal: [0.0, 0.0, 1.0],
            outline: Vec::new(),
        }),
    );
    let facts = |interfaces| PartFacts {
        hash: String::new(),
        complete: true,
        envelope: BoundingBox {
            min: [0.0; 3],
            max: [60.0, 60.0, 50.0],
        },
        volume: 1.0,
        mass: None,
        interfaces,
        assembly: None,
    };
    let src = "part \"block.cad\" :as block
block instance :as block-1
block-1 place :at 100 mm 0 mm 0 mm
block-1 ground
block-1 interface bore block-1 interface top frame-at :offset 120 mm :as tcp
";
    let build = |direction| {
        let mut parts = Parts::new();
        parts.insert(
            "block.cad".to_owned(),
            facts(vec![bore(direction), top.clone()]),
        );
        let mut o = Offers::new();
        o.insert("block.cad".to_owned(), vec![bore(direction), top.clone()]);
        check_assembly(src, &lexicon(), &parts, &o)
    };
    let r = build([0.0, 0.0, 1.0]);
    assert!(r.is_clean(), "{:?}", r.problems());
    let f = &r.frames()[0];
    assert_eq!(f.name, "tcp");
    // the axis through (10, 20) met the plane z 50 at (10, 20, 50), the block
    // placed 100 along x, and 120 on: z 170
    assert_eq!(f.origin, [110.0, 20.0, 170.0]);
    assert_eq!((f.normal, f.axis), ([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]));
    let r = build([1.0, 0.0, 0.0]);
    assert_eq!(codes(&r), ["C0093"], "{:?}", r.problems());
}
