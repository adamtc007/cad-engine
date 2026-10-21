//! Parts as units (T3.1 step 2; ruling 7 on cad-asm-000): `part "<file>"
//! :as <name>` puts a part made in a file of its own on the board, with the
//! facts its own build recorded when they are given and never its history;
//! a word that works inside a part, given one, is refused (C0062). `tbd part`
//! takes an optional `:envelope`.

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
        .find(|p| p.name() == name)
        .map(|p| p.source().clone())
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

/// `instance` puts the part on the assembly where its own frame is; `place`
/// sets where it is, `:at x y z` and `:rotate` about x, y or z (T3.1 step 3).
#[test]
fn an_instance_is_where_its_part_is_until_it_is_placed() {
    use cad_board::api::Placement;
    let src = format!(
        "{HOUSING}housing instance :as housing-1\nhousing instance :as housing-2\nhousing-2 place :at 200 mm 0 mm 80 mm :rotate x 180 deg\n"
    );
    let r = check(&src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let placed: Vec<(String, Placement)> = b
        .instances()
        .into_iter()
        .filter_map(|id| b.instance(id))
        .map(|i| (i.name().to_owned(), i.placement()))
        .collect();
    assert_eq!(
        placed,
        [
            ("housing-1".to_owned(), Placement::default()),
            (
                "housing-2".to_owned(),
                Placement::new([200.0, 0.0, 80.0], [1.0, 0.0, 0.0], 180.0)
            )
        ]
    );
    // :at alone leaves it unturned
    let r = check(
        &format!("{HOUSING}housing instance :as h\nh place :at 1 mm 2 mm 3 mm\n"),
        &lexicon(),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let i = r.board().instances()[0];
    assert_eq!(
        r.board().instance(i).map(|i| i.placement()),
        Some(Placement::new([1.0, 2.0, 3.0], [0.0, 0.0, 1.0], 0.0))
    );
}

#[test]
fn an_instance_is_named_and_placed_in_full() {
    let with = |rest: &str| {
        check(
            &format!("{HOUSING}housing instance :as h\n{rest}"),
            &lexicon(),
        )
    };
    for (rest, code, says) in [
        ("h place :at 1 mm 2 mm\n", "C0010", "three lengths"),
        ("h place :at 1 mm 2 mm ? mm\n", "C0010", "three lengths"),
        ("h place :at 1 deg 2 mm 3 mm\n", "C0010", "three lengths"),
        (
            "h place :at 0 mm 0 mm 0 mm :rotate w 90 deg\n",
            "C0010",
            "an axis",
        ),
        (
            "h place :at 0 mm 0 mm 0 mm :rotate z 90 mm\n",
            "C0010",
            "an axis",
        ),
        ("h place :rotate z 90 deg\n", "C0010", "needs `:at`"),
        ("h top-of\n", "C0062", "not a part's word"),
    ] {
        let r = with(rest);
        assert!(
            r.problems()
                .iter()
                .any(|p| p.kind.code() == code && p.kind.message().contains(says)),
            "{rest}: {:?}",
            r.problems()
        );
    }
    let r = check(&format!("{HOUSING}housing instance\n"), &lexicon());
    assert!(codes(&r).contains(&"C0036"), "{:?}", r.problems());
    // an instance is of a part, not of a solid
    let r = check(
        "xy sketch s :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\ns 10 mm pad :as block\nblock instance :as b\n",
        &lexicon(),
    );
    assert!(codes(&r).contains(&"C0006"), "{:?}", r.problems());
}
