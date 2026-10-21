//! Parts as units (T3.1 step 2; ruling 7 on cad-asm-000): `part "<file>"
//! :as <name>` puts a part made in a file of its own on the board, with the
//! facts its own build recorded when they are given and never its history;
//! a word that works inside a part, given one, is refused (C0062). `tbd part`
//! takes an optional `:envelope`.

use cad_board::api::{BoundingBox, Envelope, PartFacts, PartSource};
use cad_vocab::api::{Lexicon, Parts, Report, check, check_assembly};

fn lexicon() -> Lexicon {
    Lexicon::base().expect("lexicon")
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

fn source(r: &Report, name: &str) -> PartSource {
    let b = r.board();
    b.parts()
        .into_iter()
        .filter_map(|id| b.part(id))
        .find(|p| p.name == name)
        .map(|p| p.source.clone())
        .unwrap_or_else(|| panic!("no part {name}"))
}

const HOUSING: &str = "part \"spindle-housing-interfaces.cad\" :as housing\n";

#[test]
fn a_part_is_on_the_board_by_its_file_and_its_name() {
    let r = check(HOUSING, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.part_files().len(), 1);
    assert_eq!(r.part_files()[0].file, "spindle-housing-interfaces.cad");
    assert_eq!(r.part_files()[0].name, "housing");
    // a check builds nothing: no facts yet, and no query (it is not a hole)
    assert_eq!(
        source(&r, "housing"),
        PartSource::Made {
            file: "spindle-housing-interfaces.cad".to_owned(),
            facts: None
        }
    );
    assert!(r.queries().is_empty(), "{:?}", r.queries());
}

#[test]
fn a_parts_facts_are_the_ones_its_build_recorded() {
    let facts = PartFacts {
        hash: "fnv1a64:0123456789abcdef".to_owned(),
        complete: true,
        envelope: BoundingBox {
            min: [0.0; 3],
            max: [120.0, 80.0, 60.0],
        },
        volume: 488_000.0,
        interfaces: Vec::new(),
    };
    let mut parts = Parts::new();
    parts.insert("spindle-housing-interfaces.cad".to_owned(), facts.clone());
    let r = check_assembly(HOUSING, &lexicon(), &parts);
    assert!(r.is_clean(), "{:?}", r.problems());
    match source(&r, "housing") {
        PartSource::Made { facts: Some(f), .. } => assert_eq!(f, facts),
        other @ (PartSource::Made { .. } | PartSource::Tbd { .. }) => panic!("{other:?}"),
    }
}

/// A part's faces, edges and features are its own file's: `top-of housing`
/// is not a part's word, nor is any word that works inside one, and a made
/// part's interfaces are not exposed here.
#[test]
fn a_word_that_works_inside_a_part_is_not_a_parts_word() {
    for word in [
        "top-of",
        "walls-of",
        "edges-of",
        "sketch s",
        "expose :kind face :as top",
    ] {
        let r = check(&format!("{HOUSING}housing {word}\n"), &lexicon());
        assert!(codes(&r).contains(&"C0062"), "{word}: {:?}", r.problems());
        let m = r
            .problems()
            .iter()
            .find(|p| p.kind.code() == "C0062")
            .map(|p| p.kind.message())
            .unwrap_or_default();
        assert!(m.contains("not a part's word"), "{m}");
    }
    // a tbd part still exposes what it will offer
    let r = check(
        "tbd part :as spindle\nspindle expose :kind journal :nominal Ø40 mm :as journal\n",
        &lexicon(),
    );
    assert!(!codes(&r).contains(&"C0062"), "{:?}", r.problems());
}

#[test]
fn a_part_is_named_by_a_relative_cad_file_and_by_as() {
    for (src, code) in [
        ("part :as housing\n", "C0061"),
        ("part \"/abs/housing.cad\" :as housing\n", "C0061"),
        ("part \"~/housing.cad\" :as housing\n", "C0061"),
        ("part \"housing.txt\" :as housing\n", "C0061"),
        ("part \"parts//housing.cad\" :as housing\n", "C0061"),
        ("part \"housing.cad\"\n", "C0036"),
        (
            "part \"housing.cad\" :as a\npart \"cap.cad\" :as a\n",
            "C0019",
        ),
    ] {
        let r = check(src, &lexicon());
        assert!(codes(&r).contains(&code), "{src}: {:?}", r.problems());
    }
    let r = check("part \"../parts/bearing-cap.cad\" :as cap\n", &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
}

#[test]
fn a_tbd_part_takes_an_envelope_a_cylinder_or_a_box() {
    let tbd = |envelope: &str| check(&format!("tbd part :as spindle {envelope}\n"), &lexicon());
    let r = tbd(":envelope Ø50 mm 300 mm");
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(
        source(&r, "spindle"),
        PartSource::Tbd {
            envelope: Some(Envelope::Cylinder {
                diameter: 50.0,
                length: 300.0
            })
        }
    );
    // still a hole in the design (Law 12)
    assert_eq!(r.queries().len(), 1);
    let r = tbd(":envelope 100 mm 80 mm 20 mm");
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(
        source(&r, "spindle"),
        PartSource::Tbd {
            envelope: Some(Envelope::Box {
                x: 100.0,
                y: 80.0,
                z: 20.0
            })
        }
    );
    assert_eq!(
        source(&tbd(""), "spindle"),
        PartSource::Tbd { envelope: None }
    );
    for bad in [
        ":envelope 50 mm 300 mm",
        ":envelope Ø50 mm",
        ":envelope Ø50 mm 0 mm",
        ":envelope ? mm 300 mm",
        ":envelope 10 deg 1 mm 1 mm",
    ] {
        let r = tbd(bad);
        assert!(
            r.problems()
                .iter()
                .any(|p| p.kind.code() == "C0010" && p.kind.message().contains("envelope")),
            "{bad}: {:?}",
            r.problems()
        );
    }
}
