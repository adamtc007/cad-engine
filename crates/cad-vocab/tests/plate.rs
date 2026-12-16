//! examples/plate.cad reads and checks clean, and yields the board T1.1 built
//! by hand for the plate.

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

use cad_board::api::core::Ops;
use cad_board::api::fixtures::{
    HOLE_EULER, PAD_EULER, bore_element, hole_footprint, outline_elements, pad_footprint, plate,
    plate_declared,
};
use cad_board::api::{
    board::{Board, Facts, FeatureState},
    kinds::{ConstraintKind::*, EdgeKind, FeatureKind, SketchGeometryKind},
    ledger::{ProfileShape, SketchDof},
    shape::Frame,
};
use cad_vocab::api::{
    check::check,
    lexicon::Lexicon,
    read::{StackComment, TokenKind, read},
};

const PLATE: &str = include_str!("../../../examples/plate.cad");

fn lexicon() -> Lexicon {
    match Lexicon::base() {
        Ok(l) => l,
        Err(e) => panic!("{e:?}"),
    }
}

#[test]
fn the_example_reads_without_a_problem() {
    let r = read(PLATE);
    assert!(r.problems().is_empty(), "{:?}", r.problems());
    let words: Vec<String> = r
        .tokens()
        .iter()
        .filter_map(|t| match &t.kind() {
            TokenKind::Word(w) => Some(w.clone()),
            TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Comment(_)
            | TokenKind::Text(_)
            | TokenKind::Stack(_)
            | TokenKind::Open(_)
            | TokenKind::Close
            | TokenKind::DefStart
            | TokenKind::DefEnd => None,
        })
        .collect();
    assert_eq!(
        words,
        vec![
            "xy",
            "sketch",
            "outline",
            "origin",
            "rect",
            "end-sketch",
            "outline",
            "pad",
            "xy",
            "sketch",
            "bore",
            "at",
            "circle",
            "end-sketch",
            "bore",
            "through",
            "pocket",
            "hole"
        ]
    );
    let comments: Vec<&StackComment> = r
        .tokens()
        .iter()
        .filter_map(|t| match &t.kind() {
            TokenKind::Stack(s) => Some(s),
            TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Comment(_)
            | TokenKind::Text(_)
            | TokenKind::Open(_)
            | TokenKind::Close
            | TokenKind::DefStart
            | TokenKind::DefEnd => None,
        })
        .collect();
    assert_eq!(comments.len(), 6);
}

#[test]
fn the_example_checks_clean() {
    let r = check(PLATE, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    assert!(r.diagnostics("plate.cad").diagnostics.is_empty());
    assert_eq!(r.stack(), vec!["solid", "solid"]);
    assert_eq!(r.unpredicted(), 0);
}

/// The checked board is cad-board's `plate()`, strictly: the sketches, their
/// DoF and shapes, the pad and the through pocket, the edges in order, the
/// predicted solves and facts, and the labels (`:as hole` names the pocket).
#[test]
fn the_example_yields_cad_boards_plate_strictly() {
    let r = check(PLATE, &lexicon());
    assert_eq!(*r.board(), plate().expect("plate"));
}

/// The same board, built here with cad-board's own API, so the equality above
/// does not rest on `plate()` alone.
fn by_hand() -> Result<Board, cad_board::api::board::BoardError> {
    let rectangle = SketchDof::default()
        .geometry(SketchGeometryKind::Line, 4)?
        .constraint(Coincident, 4)
        .constraint(Horizontal, 2)
        .constraint(Vertical, 2)
        .constraint(Lock, 1)
        .constraint(DistanceX, 1)
        .constraint(DistanceY, 1);
    let circle = SketchDof::default()
        .geometry(SketchGeometryKind::Circle, 1)?
        .constraint(Radius, 1)
        .constraint(DistanceX, 1)
        .constraint(DistanceY, 1);
    let mut b = Board::new();
    let outline = b.add_sketch("outline", rectangle);
    b.add_profile(outline, ProfileShape::Polygon { sides: 4 })?;
    for e in outline_elements() {
        b.add_element(outline, e)?;
    }
    b.record_solve(outline, 0)?;
    b.set_frame(outline, Frame::xy(0.0))?;
    let pad = b.add_feature("pad", FeatureKind::Pad);
    b.link(EdgeKind::ProfileOf, outline, pad)?;
    b.set_footprint(pad, pad_footprint())?;
    b.record_build(
        pad,
        FeatureState::Built(Facts {
            solids: 1,
            euler: PAD_EULER,
        }),
    )?;
    let bore = b.add_sketch("bore", circle);
    b.add_profile(bore, ProfileShape::Circle)?;
    b.add_element(bore, bore_element())?;
    b.record_solve(bore, 0)?;
    b.set_frame(bore, Frame::xy(10.0))?;
    let hole = b.add_feature("hole", FeatureKind::Pocket);
    b.link(EdgeKind::BaseOf, pad, hole)?;
    b.link(EdgeKind::ProfileOf, bore, hole)?;
    b.set_footprint(hole, hole_footprint())?;
    b.record_build(
        hole,
        FeatureState::Built(Facts {
            solids: 1,
            euler: HOLE_EULER,
        }),
    )?;
    Ok(b)
}

#[test]
fn the_example_yields_the_board_built_by_hand() {
    let r = check(PLATE, &lexicon());
    assert_eq!(*r.board(), by_hand().expect("board by hand"));
    assert_eq!(by_hand().expect("board by hand"), plate().expect("plate"));
}

/// The checker's board carries the predicted solves and builds, which the
/// declared plate (before any oracle) does not.
#[test]
fn the_declared_plate_has_no_predictions() {
    let r = check(PLATE, &lexicon());
    assert_ne!(*r.board(), plate_declared().expect("declared plate"));
}

/// Ruling 4: the sketch lines carry `( plane -- sketch )`, and `xy` pushes
/// the plane: no word of the example is a context word.
#[test]
fn the_example_uses_the_plane_comment_on_both_sketch_lines() {
    let planes = PLATE.matches("( plane -- sketch )").count();
    assert_eq!(planes, 2);
    assert!(!PLATE.contains("( -- sketch )"));
    assert!(PLATE.contains("bore through pocket :as hole"));
}

/// The program keeps the numbers the tokens gave, in history order, each
/// under the label of its board node.
#[test]
fn the_example_retains_its_numbers() {
    use cad_vocab::api::program::{Item, Profile};
    let r = check(PLATE, &lexicon());
    assert!(r.program().complete());
    let [
        Item::Sketch(outline),
        Item::Feature(pad),
        Item::Sketch(bore),
        Item::Feature(hole),
    ] = r.program().items()
    else {
        panic!("{:?}", r.program().items());
    };
    for (s, label, offset, profile) in [
        (
            outline,
            "outline",
            0.0,
            Profile::rect((0.0, 0.0), 40.0, 20.0),
        ),
        (bore, "bore", 10.0, Profile::circle((12.0, 10.0), 10.0)),
    ] {
        assert_eq!(
            (
                s.label(),
                s.offset(),
                s.profiles(),
                s.parents(),
                s.support()
            ),
            (label, offset, &[profile][..], &[None][..], None)
        );
    }
    for (f, label, kind, profile, length) in [
        (pad, "pad", FeatureKind::Pad, "outline", Some(10.0)),
        (hole, "hole", FeatureKind::Pocket, "bore", None),
    ] {
        assert_eq!(
            (f.label(), f.kind(), f.profile(), f.length()),
            (label, kind, profile, length)
        );
        assert_eq!((f.edges(), f.pattern()), (None, None));
    }
    assert_eq!(r.program().labels(), r.board().names());
}

/// A program with an error in it is incomplete, so it is not lowered.
#[test]
fn an_erroneous_source_gives_an_incomplete_program() {
    let r = check(
        "xy sketch s :at 0 mm origin 40 20 rect end-sketch\n",
        &lexicon(),
    );
    assert!(r.has_errors());
    assert!(!r.program().complete());
}

/// Ruling 4 (2026-10-19): `:as hole` binds an identity, not a bare solid. The
/// name pushes the node of the feature that made it, and the report says
/// which features the source left on the stack.
#[test]
fn as_binds_the_identity_of_the_feature() {
    let src = format!("{PLATE}hole\n");
    let r = check(&src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let pad = r.board().find("pad").expect("pad");
    let hole = r.board().find("hole").expect("hole");
    assert_ne!(pad, hole);
    // pad's solid, the pocket's solid, then the pocket's solid again by its name
    assert_eq!(r.solids(), vec![pad, hole, hole]);
}

#[test]
fn a_definition_binds_the_identity_of_its_result() {
    let src = ": outline-40 ( -- sketch )\n  gloss \"the outline-40\" example \"outline-40 :as base\"\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\n: slab ( -- solid )\n  gloss \"a slab\" example \"slab :as left\"\n  outline-40 :as s 3 mm pad :as top ;\nslab :as left\nleft\n";
    let r = check(src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let top = r.board().find("left.top").expect("left.top");
    assert_eq!(r.solids(), vec![top, top]);
}

const BOSS: &str = "xy sketch base :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\nbase 10 mm pad :as plate\nxy sketch boss :at 10 mm\n  10 mm 5 mm at 20 mm 10 mm rect\n  20 mm 10 mm at Ø4 mm circle\nend-sketch\nboss 5 mm pad :as lug\nxy sketch notch :at 10 mm\n  5 mm 10 mm at Ø4 mm circle\nend-sketch\nnotch through pocket :as hole\n";

/// The kernel's facts for a feature the board cannot predict are taken when
/// given: the feature is Built, and a word that waited on its solid is
/// predicted (before them it waits with it, legal: cad-asm-007 ruling 7).
#[test]
fn known_facts_settle_an_unpredicted_feature() {
    use cad_board::api::{board::Facts, ledger::Euler};
    use cad_vocab::api::{
        check::{Known, ProblemKind},
        fixtures::check_with,
    };
    let alone = check(BOSS, &lexicon());
    assert_eq!(alone.unpredicted(), 2);
    assert!(alone.settled().is_empty());
    assert!(!alone.has_errors(), "{:?}", alone.problems());
    assert!(
        !alone
            .problems()
            .iter()
            .any(|p| matches!(p.kind, ProblemKind::Illegal { .. }))
    );

    let mut known = Known::new();
    known.insert(
        "lug".to_owned(),
        Facts {
            solids: 1,
            euler: Euler {
                vertices: 18,
                edges: 27,
                faces: 13,
                loops: 15,
                shells: 1,
                genus: 0,
            },
        },
    );
    let r = check_with(BOSS, &lexicon(), &known);
    assert!(!r.has_errors(), "{:?}", r.problems());
    assert_eq!(r.settled(), vec!["lug".to_owned()]);
    // the pocket no longer waits on the lug, but on its own faces: through
    // a solid of two pads the board cannot judge its circle inside both
    // faces it passes, so it is the kernel's (T5.0, gen-33)
    assert_eq!(r.unpredicted(), 1);
    assert!(matches!(
        r.problems(),
        [p] if matches!(&p.kind, ProblemKind::Unpredicted { word, crossing: None, .. } if word == "pocket")
    ));
}

/// Facts for a feature the board can predict are not taken in its place.
#[test]
fn known_facts_do_not_override_a_prediction() {
    use cad_board::api::{board::Facts, ledger::Euler};
    use cad_vocab::api::{check::Known, fixtures::check_with};
    let mut known = Known::new();
    known.insert(
        "pad".to_owned(),
        Facts {
            solids: 1,
            euler: Euler {
                vertices: 99,
                edges: 99,
                faces: 99,
                loops: 99,
                shells: 1,
                genus: 0,
            },
        },
    );
    let r = check_with(PLATE, &lexicon(), &known);
    assert!(r.is_clean(), "{:?}", r.problems());
    assert!(r.settled().is_empty());
    assert_eq!(*r.board(), plate().expect("plate"));
}
