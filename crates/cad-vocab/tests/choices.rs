//! Choice points (T3.3 step 2; V&S: Planning and rehearsal, "Limits on
//! rehearsal"): `:or` on a length, diameter, angle or count literal makes a
//! choice of the author's alternatives, two or three of one unit; the checker
//! takes the one it is told to (the first by default), and records a choice
//! point on the board with its alternatives and the step it belongs to. Two
//! in flight at most: a third is refused naming them. A design with no `:or`
//! is unchanged.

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

use cad_board::api::board::{ChoiceId, ChoicePoint};
use cad_board::api::core::{Ops, Order};
use cad_vocab::api::{
    check::{Known, Report, check},
    fixtures::check_chosen,
    lexicon::Lexicon,
    program::Item,
    read::{TokenKind, read},
};

fn lexicon() -> Lexicon {
    Lexicon::base().expect("lexicon")
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

fn choices(r: &Report) -> Vec<ChoicePoint> {
    let b = r.board();
    b.iter::<ChoiceId>()
        .into_iter()
        .map(|c| b.get(c).unwrap().clone())
        .collect()
}

/// The size a feature was given, by its label.
fn size(r: &Report, label: &str) -> Option<f64> {
    r.program().items().iter().find_map(|i| match i {
        Item::Feature(f) if f.label() == label => f.length(),
        Item::Feature(_) | Item::Sketch(_) => None,
    })
}

const FLANGE: &str = "xy sketch base :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
base 8 mm pad :as flange
";

/// The reader makes one Choice token of two or three literals of one unit.
#[test]
fn the_reader_makes_a_choice_of_the_alternatives_written() {
    let r = read("5 mm :or 3 mm Ø40 mm :or Ø42 mm :or Ø45 mm 30 deg :or 45 deg 4 off :or 6 off");
    assert!(r.problems().is_empty(), "{:?}", r.problems());
    let counts: Vec<usize> = r
        .tokens()
        .iter()
        .map(|t| match t.kind() {
            TokenKind::Choice(alternatives) => alternatives.len(),
            other @ (TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Comment(_)
            | TokenKind::Stack(_)
            | TokenKind::Open(_)
            | TokenKind::Close
            | TokenKind::DefStart
            | TokenKind::DefEnd) => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(counts, [2, 3, 2, 2]);
    // a design with no `:or` reads as it did
    assert!(
        read(FLANGE)
            .tokens()
            .iter()
            .all(|t| !matches!(t.kind(), TokenKind::Choice(_)))
    );
}

/// Red: what is not a choice point is refused at the `:or` (C0074), and the
/// first literal stands alone.
#[test]
fn what_is_not_a_choice_point_is_refused() {
    for (src, says) in [
        ("5 mm :or 3 deg", "of one unit"),
        ("Ø5 mm :or 3 mm", "of one unit"),
        ("5 mm :or fillet", "followed by another alternative"),
        (":or 3 mm", "follows the first alternative"),
        ("5 mm :or 4 mm :or 3 mm :or 2 mm", "two or three"),
        ("5 mm :or ? mm", "`?` is a question"),
        ("1:2 :or 1:1", "scale is not a choice point"),
    ] {
        let r = read(src);
        assert_eq!(r.problems().len(), 1, "{src}: {:?}", r.problems());
        let p = &r.problems()[0];
        assert_eq!(p.kind.code(), "C0074", "{src}");
        assert!(
            p.kind.message().contains(says),
            "{src}: {}",
            p.kind.message()
        );
        assert!(
            !r.tokens()
                .iter()
                .any(|t| matches!(t.kind(), TokenKind::Choice(_))),
            "{src}"
        );
    }
}

/// The checker takes the first alternative, or the one it is told to, and
/// records the choice point at its step: the feature it sizes, or the
/// sketch it is drawn in.
#[test]
fn a_choice_point_is_on_the_board_at_its_step() {
    let src = format!(
        "{FLANGE}flange sides-of edges-of horizontal 5 mm :or 3 mm fillet :as flange-edges
xy sketch centre :at 8 mm
  80 mm 50 mm at Ø40 mm :or Ø42 mm circle
end-sketch
centre through pocket :as bore
"
    );
    let r = check(&src, &lexicon());
    // the first alternative, 5 mm on the 8 mm flange, is refused at check
    // (REG-B1, T5.1): a fork's to refute; nothing else is
    assert!(
        r.problems()
            .iter()
            .all(|p| !p.is_error() || p.kind.code() == "C0085"),
        "{:?}",
        r.problems()
    );
    let cs = choices(&r);
    let summary: Vec<(&str, &str, &[f64], Option<&str>)> = cs
        .iter()
        .map(|c| {
            (
                c.name(),
                c.unit(),
                c.alternatives(),
                r.board().label(c.step()),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                "flange-edges",
                "length",
                &[5.0, 3.0][..],
                Some("flange-edges")
            ),
            ("centre", "diameter", &[40.0, 42.0][..], Some("centre")),
        ]
    );
    assert!(cs.iter().all(|c| c.settled().is_none()));
    assert_eq!(size(&r, "flange-edges"), Some(5.0));
    // a fork: the second alternative of the first choice point
    let fork = check_chosen(&src, &lexicon(), &Known::new(), None, &vec![1, 0]);
    assert_eq!(size(&fork, "flange-edges"), Some(3.0));
    assert_eq!(
        choices(&fork),
        cs,
        "the same choice points, whichever is taken"
    );
}

/// Red: two choice points in flight at most; a third before they are
/// settled is refused naming them (C0075). A choice point is written where
/// a step uses it, not inside a definition nor where no step is made.
#[test]
fn a_third_choice_point_in_flight_is_refused_naming_the_two() {
    let src = format!(
        "{FLANGE}flange sides-of edges-of horizontal 5 mm :or 3 mm fillet :as flange-edges
xy sketch footprint :at 8 mm
  20 mm 10 mm at 120 mm 80 mm rect
end-sketch
footprint 52 mm :or 50 mm pad :as block
block sides-of edges-of vertical 4 mm :or 2 mm fillet :as corners
"
    );
    // a check alone has no kernel: the steps on the sides wait on it, and
    // are in flight all the same
    let r = check(&src, &lexicon());
    let third: Vec<_> = r
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0075")
        .collect();
    assert_eq!(third.len(), 1, "{:?}", r.problems());
    let m = third[0].kind.message();
    assert!(
        m.contains("`corners`") && m.contains("`flange-edges` and `block`"),
        "{m}"
    );
    assert_eq!(third[0].loc.line, 10);
    assert!(
        r.problems()
            .iter()
            .all(|p| matches!(p.kind.code(), "C0075" | "C0007" | "C0085") || !p.is_error()),
        "{:?}",
        r.problems()
    );
    assert_eq!(choices(&r).len(), 2);
    // a named value takes one value
    let r = check(
        "xy sketch base :at 0 mm :or 5 mm\n  origin 40 mm 20 mm rect\nend-sketch\n",
        &lexicon(),
    );
    assert_eq!(codes(&r), ["C0074"], "{:?}", r.problems());
    assert!(
        r.problems()[0]
            .kind
            .message()
            .contains("`:at` takes one value")
    );
    let r = check(
        ": rounded ( edges -- solid )\n  gloss \"the edges rounded\" example \"block sides-of edges-of rounded\"\n  5 mm :or 3 mm fillet ;\n",
        &lexicon(),
    );
    assert!(codes(&r).contains(&"C0074"), "{:?}", r.problems());
}

/// A design with no `:or` is unchanged in every way: the same board, the
/// same program, the same problems, whatever a rehearsal would choose.
#[test]
fn a_design_with_no_choice_point_is_unchanged() {
    let src = std::fs::read_to_string("../../examples/spindle-housing-dressed.cad").unwrap();
    // with the shop library it reads (`drill-through`)
    let mut lexicon = lexicon();
    lexicon.add_library(
        "shop.cad",
        std::fs::read_to_string("../../examples/shop.cad").unwrap(),
    );
    let plain = check(&src, &lexicon);
    let chosen = check_chosen(&src, &lexicon, &Known::new(), None, &vec![1, 2]);
    assert!(!plain.has_errors(), "{:?}", plain.problems());
    assert!(choices(&plain).is_empty());
    assert_eq!(plain.board(), chosen.board());
    assert_eq!(plain.program(), chosen.program());
    assert_eq!(plain.problems(), chosen.problems());
}

/// The staircase (cad-asm-003 ruling 2): a choice point is live from its
/// step through the last step that depends on it by the board's edges. A
/// blind pocket's dependents are the cuts that cross it; three apart are
/// each live only at their own step, and none is refused; three that cross
/// in a chain are all live at the third, which is.
#[test]
fn a_choice_point_is_live_through_its_dependents_only() {
    let pockets = |at: [(&str, &str); 3]| {
        let mut src = "xy sketch outline :at 0 mm
  origin 120 mm 80 mm rect
end-sketch
outline 60 mm pad :as block
"
        .to_owned();
        for (n, (circle, depth)) in at.iter().enumerate() {
            src.push_str(&format!(
                "xy sketch s{n} :at 60 mm\n  {circle} circle\nend-sketch\ns{n} {depth} to-depth pocket :as p{n}\n"
            ));
        }
        src
    };
    let apart = check(
        &pockets([
            ("20 mm 20 mm at Ø10 mm", "20 mm :or 15 mm"),
            ("100 mm 20 mm at Ø10 mm", "20 mm :or 15 mm"),
            ("60 mm 60 mm at Ø10 mm", "20 mm :or 15 mm"),
        ]),
        &lexicon(),
    );
    assert!(apart.is_clean(), "{:?}", apart.problems());
    let b = apart.board();
    for p in ["p0", "p1", "p2"] {
        let step = b.find(p).unwrap();
        assert!(b.dependents(step).is_empty(), "{p}");
        assert_eq!(b.live_through(step), step);
    }
    assert_eq!(choices(&apart).len(), 3);
    let crossing = check(
        &pockets([
            ("60 mm 40 mm at Ø40 mm", "30 mm :or 25 mm"),
            ("80 mm 40 mm at Ø20 mm", "20 mm :or 15 mm"),
            ("90 mm 40 mm at Ø10 mm", "10 mm :or 8 mm"),
        ]),
        &lexicon(),
    );
    // the second crosses the first; the third, on a base only the kernel
    // settles, is on the board waiting with it (cad-asm-007 ruling 7), and is
    // live with both
    let b = crossing.board();
    let (p0, p1, p2) = (
        b.find("p0").unwrap(),
        b.find("p1").unwrap(),
        b.find("p2").unwrap(),
    );
    assert_eq!(b.dependents(p0), [p1, p2]);
    assert_eq!(b.live_through(p0), p2);
    let third = crossing
        .problems()
        .iter()
        .find(|p| p.kind.code() == "C0075")
        .map(|p| p.kind.message())
        .unwrap();
    assert!(
        third.contains("`p2`") && third.contains("`p0` and `p1`"),
        "{third}"
    );
    assert!(
        codes(&crossing).contains(&"C0075"),
        "{:?}",
        crossing.problems()
    );
}

/// A pocket judged blind against the pad it goes into `depends-on` that pad,
/// even drawn on a plane of its own: its class is the pad's to keep, so a
/// choice on the pad is live through it (cad-asm-005 ruling 2, as edges).
#[test]
fn a_blind_pocket_depends_on_the_pad_it_goes_into() {
    let src = "xy sketch outline :at 0 mm\n  origin 60 mm 40 mm rect\nend-sketch\noutline 20 mm pad :as plate\nxy sketch spot :at 20 mm\n  30 mm 20 mm at Ø8 mm circle\nend-sketch\nspot 5 mm to-depth pocket :as recess\n";
    let r = check(src, &lexicon());
    assert!(!r.has_errors(), "{:?}", r.problems());
    let b = r.board();
    let (plate, recess) = (b.find("plate").unwrap(), b.find("recess").unwrap());
    // its own sketch, and the pad
    assert_eq!(b.depends_on(recess), [plate, b.find("spot").unwrap()]);
    assert_eq!(b.dependents(plate), [recess]);
}

/// A through hole carried past a pad whose length is `?` holds while the
/// pad's top stays below its sketch: it `depends-on` the pad whose value it is
/// carried past (the carried value, as an edge).
#[test]
fn a_cut_carried_past_a_value_depends_on_the_step_that_waits() {
    let src = "xy sketch outline :at 0 mm\n  origin 60 mm 40 mm rect\nend-sketch\noutline ? mm pad :as plate\nxy sketch spot :at 30 mm\n  30 mm 20 mm at Ø8 mm circle\nend-sketch\nspot through pocket :as hole\n";
    let r = check(src, &lexicon());
    assert!(!r.has_errors(), "{:?}", r.problems());
    let b = r.board();
    let (plate, hole) = (b.find("plate").unwrap(), b.find("hole").unwrap());
    assert_eq!(b.depends_on(hole), [plate, b.find("spot").unwrap()]);
    assert_eq!(b.dependents(plate), [hole]);
    assert_eq!(b.blocked_by(hole).map(|q| q.node), Some("plate".to_owned()));
}
