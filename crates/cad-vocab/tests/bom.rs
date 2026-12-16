//! The bill of materials and the title block's other fields (T3.4 step 2):
//! `bom ( -- )` collects an assembly's instances by part, an item each in the
//! order of its first instance, and records it on the board; `sheet` takes
//! `:revision`, `:date` (the source's text) and `:material` (cad-asm-000
//! ruling 2); and an interface's `:nominal` may be a choice point
//! (cad-asm-003 ruling 3), belonging to the feature its faces are of.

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
use cad_board::api::{assembly::BomId, board::ChoiceId, drawing::SheetId};
use cad_vocab::api::{
    check::{Report, check},
    fixtures::check_chosen,
    lexicon::Lexicon,
};

const PARTS: &str = include_str!("../../../examples/headstock-parts.cad");
const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");

fn lexicon() -> Lexicon {
    Lexicon::base().expect("lexicon")
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

/// By part, in the order of the first instance, counted; a made part's file,
/// a tbd part's none; no volume before the parts are built (a check builds
/// nothing).
#[test]
fn a_bill_lists_the_instances_by_part_in_the_order_first_made() {
    let r = check(&format!("{PARTS}bom ( -- )\n"), &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let ids = b.iter::<BomId>();
    assert_eq!(ids.len(), 1);
    let rows: Vec<(u32, &str, Option<&str>, u32, bool)> = b
        .get(ids[0])
        .unwrap()
        .items()
        .iter()
        .map(|i| (i.item, i.part.as_str(), i.file.as_deref(), i.count, i.tbd))
        .collect();
    assert_eq!(
        rows,
        [
            (
                1,
                "housing",
                Some("spindle-housing-interfaces.cad"),
                1,
                false
            ),
            (2, "cap", Some("bearing-cap.cad"), 2, false),
            (3, "spindle", None, 1, true),
        ]
    );
    assert!(
        b.get(ids[0])
            .unwrap()
            .items()
            .iter()
            .all(|i| i.volume.is_none())
    );
}

/// A bill of materials lists an assembly's instances: none before it, or a
/// second, is refused (C0077).
#[test]
fn a_bill_with_nothing_to_list_or_written_twice_is_refused() {
    let r = check("bom\n", &lexicon());
    assert_eq!(codes(&r), ["C0077"]);
    assert!(r.problems()[0].kind.message().contains("none before it"));
    let r = check(&format!("{PARTS}bom\nbom\n"), &lexicon());
    assert_eq!(codes(&r), ["C0077"]);
    assert!(r.problems()[0].kind.message().contains("written already"));
}

/// The title block's revision, date and material are the source's text.
#[test]
fn a_sheet_carries_its_revision_date_and_material_as_written() {
    let src = "sheet :size A4 :title \"Headstock\" :number \"SH-ASM-001\" :revision \"A\" :date \"2026-10-22\" :material \"cast iron\" :drawn-by \"cad-engine\" :as drawing\n";
    let r = check(src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let block = b.get(b.iter::<SheetId>()[0]).unwrap().title_block().clone();
    assert_eq!(block.revision.as_deref(), Some("A"));
    assert_eq!(block.date.as_deref(), Some("2026-10-22"));
    assert_eq!(block.material.as_deref(), Some("cast iron"));
    assert_eq!(block.number.as_deref(), Some("SH-ASM-001"));
    assert_eq!(block.page, None);
}

/// A sheet's `:page` is which sheet of the drawing it is, as written
/// (cad-core-021-R4 ruling 3).
#[test]
fn a_sheet_carries_its_page_as_written() {
    let src =
        "sheet :size A3 :title \"Lathe\" :number \"LA-ASM-001\" :page \"1 of 2\" :as drawing\n";
    let r = check(src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let block = b.get(b.iter::<SheetId>()[0]).unwrap().title_block().clone();
    assert_eq!(block.page.as_deref(), Some("1 of 2"));
}

/// An interface's nominal may be the author's choice: a choice point named
/// for the interface, belonging to the feature its faces are of, the
/// alternative chosen its nominal. In an assembly (a tbd part's interface)
/// it has no step of the history and is refused.
#[test]
fn an_interfaces_nominal_may_be_a_choice_point() {
    let src = HOUSING.replace(
        "bored walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore",
        "bored walls-of expose :kind bore :nominal Ø42 mm :or Ø40 mm :fit H7 :as bore",
    );
    assert_ne!(src, HOUSING);
    let lex = lexicon();
    let r = check(&src, &lex);
    // the housing waits on the kernel as it always did; the choice is no problem
    assert!(
        r.problems()
            .iter()
            .all(|p| !p.kind.code().starts_with("C007")),
        "{:?}",
        r.problems()
    );
    assert_eq!(
        codes(&r),
        codes(&check(HOUSING, &lex)),
        "the same problems as with one nominal"
    );
    let b = r.board();
    let [c] = b.iter::<ChoiceId>()[..] else {
        panic!("one choice point");
    };
    let c = b.get(c).unwrap();
    assert_eq!(c.name(), "bore");
    assert_eq!(b.label(c.step()), Some("bored"));
    assert_eq!(
        (c.unit(), c.alternatives()),
        ("diameter", &[42.0, 40.0][..])
    );
    // the alternative chosen is the interface's nominal
    let nominal = |r: &Report| {
        r.offers()
            .into_iter()
            .find(|o| o.name == "bore")
            .and_then(|o| o.nominal)
    };
    assert_eq!(nominal(&r), Some(42.0));
    let second = check_chosen(&src, &lex, &Default::default(), None, &vec![1]);
    assert_eq!(nominal(&second), Some(40.0));
    // a tbd part's interface has no history to fork
    let tbd = PARTS.replace(
        "spindle expose :kind journal :nominal Ø40 mm :as journal",
        "spindle expose :kind journal :nominal Ø40 mm :or Ø42 mm :as journal",
    );
    let r = check(&tbd, &lex);
    assert_eq!(codes(&r), ["C0074"], "{:?}", r.problems());
    // any other named value still takes one value
    let r = check(
        &HOUSING.replace(
            ":count 4 off :across 80 mm",
            ":count 4 off :across 80 mm :or 82 mm",
        ),
        &lex,
    );
    assert!(codes(&r).contains(&"C0074"), "{:?}", r.problems());
}
