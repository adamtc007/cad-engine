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

use cad_board::api::{Fit, InstanceId, InterfaceKind, MateId, Mating, PartInterface};
use cad_vocab::api::{Lexicon, Offers, Parts, Report, check, check_assembly};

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
        ["bore", "top", "feet"]
    );
    assert_eq!(names("bearing-cap.cad"), ["bore", "seat", "bolt-holes"]);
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
            "{PARTS}tbd part :as thin\nthin expose :kind journal :nominal Ø38 mm :as thin-journal\nthin instance :as thin-1\nthin-1 interface thin-journal housing-1 interface bore mate :as thin-in-bore\n"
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
            "housing-1 interface bottom\n",
            "C0063",
            "offers no interface `bottom`: it offers bore, top, feet",
        ),
        (
            "journal housing-1 interface bore mate :as m\n",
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
