//! The layout's starting part, `:datum` (cad-core-108; the rulings on
//! cad-core-105 and the owner on the datum, 2026-12-17 12:05 to 12:06). A
//! flag on a part's `define`: the part the layout starts from, what the rest
//! is measured from; one in a design. Stated, the layout starts there
//! whatever order the brief is written in; not stated, it starts from the
//! first sized part written, as before, and the report names that part and
//! says it was not stated.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

fn checked(brief: &str) -> Report {
    check(brief, &Lexicon::base().expect("lexicon"))
}

fn problems(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

fn printed(r: &Report) -> String {
    cad_vocab::api::brief::print::printed(r, None).unwrap()
}

/// The lines of a report's boxes, each state's: what is placed and where.
fn boxes(report: &str) -> Vec<String> {
    report
        .lines()
        .filter(|l| l.starts_with("  bench.") && l.contains(" x "))
        .map(str::to_owned)
        .collect()
}

/// A bench: a top on a leg frame, a vice bolted to the top at its back right
/// corner. Written top first.
const TOP_FIRST: &str = "define bench :kind product
define bench.top :kind part :envelope 1800 mm 700 mm 40 mm
define bench.frame :kind part :envelope 1700 mm 600 mm 860 mm
define bench.vice :kind part :envelope 300 mm 200 mm 150 mm
connect bench.frame :to bench.top :as top-fixing :on bottom
connect bench.vice :to bench.top :as vice-bolts :on top :at 700 mm 150 mm
";

/// The same statements, the vice written first.
const VICE_FIRST: &str = "define bench :kind product
define bench.vice :kind part :envelope 300 mm 200 mm 150 mm
define bench.frame :kind part :envelope 1700 mm 600 mm 860 mm
define bench.top :kind part :envelope 1800 mm 700 mm 40 mm
connect bench.frame :to bench.top :as top-fixing :on bottom
connect bench.vice :to bench.top :as vice-bolts :on top :at 700 mm 150 mm
";

fn with_datum(brief: &str) -> String {
    brief.replace(
        "define bench.top :kind part :envelope 1800 mm 700 mm 40 mm",
        "define bench.top :kind part :envelope 1800 mm 700 mm 40 mm :datum",
    )
}

// ---------------------------------------------------------------------------
// S1: the flag read and checked; the layout starts from it
// ---------------------------------------------------------------------------

/// Stated, the layout starts from the datum whichever order the brief is
/// written in: the same boxes both ways, the top at the origin.
#[test]
fn a_stated_datum_gives_the_same_boxes_in_either_order() {
    let a = checked(&with_datum(TOP_FIRST));
    let b = checked(&with_datum(VICE_FIRST));
    assert!(a.problems().is_empty(), "{:?}", problems(&a));
    assert!(b.problems().is_empty(), "{:?}", problems(&b));
    let (ra, rb) = (printed(&a), printed(&b));
    let (mut ba, mut bb) = (boxes(&ra), boxes(&rb));
    ba.sort();
    bb.sort();
    assert_eq!(
        ba,
        vec![
            "  bench.frame  x 50..1750  y 50..650  z -860..0".to_owned(),
            "  bench.top  x 0..1800  y 0..700  z 0..40".to_owned(),
            "  bench.vice  x 1450..1750  y 400..600  z 40..190".to_owned(),
        ],
        "{ra}"
    );
    assert_eq!(ba, bb, "{rb}");
    for r in [&ra, &rb] {
        assert!(
            r.contains("laid out from  bench.top, the datum (`:datum`)\n"),
            "{r}"
        );
    }
}

/// Not stated, the layout starts from the first sized part written, as
/// before: the boxes stand from it, and the report reads as before.
#[test]
fn with_no_datum_the_layout_starts_from_the_first_sized_part() {
    let a = printed(&checked(TOP_FIRST));
    let b = printed(&checked(VICE_FIRST));
    assert!(!a.contains("laid out from"), "{a}");
    assert!(!b.contains("laid out from"), "{b}");
    assert!(
        boxes(&a).contains(&"  bench.top  x 0..1800  y 0..700  z 0..40".to_owned()),
        "{a}"
    );
    assert!(
        boxes(&b).contains(&"  bench.vice  x 0..300  y 0..200  z 0..150".to_owned()),
        "{b}"
    );
    assert!(
        boxes(&b).contains(&"  bench.top  x -1450..350  y -400..300  z -40..0".to_owned()),
        "{b}"
    );
}

/// Not stated, the report names the starting part and says it was not
/// stated: the ruled line, held, both frozen briefs gaining it (the halt of
/// cad-core-108; its receipt gives the line and where).
#[test]
#[ignore = "held: the not-stated line would change both frozen briefs' reports (cad-core-108 halt)"]
fn with_no_datum_the_report_names_the_starting_part() {
    let a = printed(&checked(TOP_FIRST));
    let b = printed(&checked(VICE_FIRST));
    assert!(
        a.contains(
            "laid out from  bench.top, the first sized part written: no `:datum` is stated\n"
        ),
        "{a}"
    );
    assert!(
        b.contains(
            "laid out from  bench.vice, the first sized part written: no `:datum` is stated\n"
        ),
        "{b}"
    );
    assert!(
        boxes(&b).contains(&"  bench.vice  x 0..300  y 0..200  z 0..150".to_owned()),
        "{b}"
    );
    assert!(
        boxes(&b).contains(&"  bench.top  x -1450..350  y -400..300  z -40..0".to_owned()),
        "{b}"
    );
}

/// A datum with a `?` in its envelope: nothing is placed, and the report
/// says why.
#[test]
fn an_unsized_datum_places_nothing_and_says_why() {
    let brief = with_datum(TOP_FIRST).replace("1800 mm 700 mm 40 mm", "1800 mm 700 mm ?");
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r);
    assert!(
        report.contains(
            "laid out from  nothing: the datum `bench.top` has a `?` in its envelope, so nothing is placed\n"
        ),
        "{report}"
    );
    assert!(boxes(&report).is_empty(), "{report}");
    assert!(
        report.contains(
            "  not placed        bench.frame: the datum `bench.top` has a `?` in its envelope, so nothing is placed\n"
        ),
        "{report}"
    );
}

/// One datum in a design: a second is refused, naming the first.
#[test]
fn a_second_datum_is_refused_naming_the_first() {
    let brief = with_datum(TOP_FIRST).replace(
        "define bench.frame :kind part :envelope 1700 mm 600 mm 860 mm",
        "define bench.frame :kind part :envelope 1700 mm 600 mm 860 mm :datum",
    );
    let r = checked(&brief);
    assert_eq!(
        problems(&r).first().map(String::as_str),
        Some(
            "brief: line 3: `bench.frame`: the datum is `bench.top` already (line 2): a design starts from one part"
        ),
        "{:?}",
        problems(&r)
    );
}

/// The datum is a part's: refused on anything else.
#[test]
fn a_datum_is_a_part_s() {
    let brief = TOP_FIRST.replace(
        "define bench :kind product\n",
        "define bench :kind product\ndefine bench.base :kind assembly :datum\n",
    );
    let r = checked(&brief);
    assert_eq!(
        problems(&r).first().map(String::as_str),
        Some(
            "brief: line 2: `:datum` is said on a part's `define`: the part the layout starts from"
        ),
        "{:?}",
        problems(&r)
    );
}
