//! The assembly drawing, checked (T3.4 step 3): `assembly <sheet> views`
//! projects the assembly's links as one shape; `balloon` points at an
//! instance in such a view with its item in the bill of materials (`:item
//! auto`, the bill's, or a count the bill must agree with); `bom-table` draws
//! the bill on the sheet; a `dimension` may run between two instances'
//! interfaces. What needs the kernel's views (where a balloon goes, which
//! lines a dimension is on) waits for them; what the source gets wrong is
//! refused at check (C0078).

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
use cad_board::api::{
    assembly::BomId,
    drawing::{BalloonId, BomTableId},
};
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

const PARTS: &str = include_str!("../../../examples/headstock-parts.cad");

const SHEET: &str = "sheet :size A3 :title \"Headstock\" :as drawing\n\
                     assembly drawing views :from front right :scale 1:2 :at 100 mm 165 mm :as headstock-views\n";

fn lexicon() -> Lexicon {
    Lexicon::base().expect("lexicon")
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

fn drawn(lines: &str) -> Report {
    check(&format!("{PARTS}bom\n{SHEET}{lines}"), &lexicon())
}

/// `:item auto` is the bill's item for the instance's part; the balloon is
/// in its view on its instance; it is placed only once the kernel has drawn
/// the view.
#[test]
fn a_balloon_takes_its_item_from_the_bill() {
    let r = drawn(
        "cap-2 headstock-views front-of balloon :item auto :as cap-2-balloon\n\
         housing-1 headstock-views front-of balloon :item 1 off :as housing-balloon\n",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let ids = b.iter::<BalloonId>();
    let items: Vec<(&str, u32)> = ids
        .iter()
        .map(|id| {
            let bl = b.get(*id).unwrap();
            (bl.name(), bl.item())
        })
        .collect();
    assert_eq!(items, [("cap-2-balloon", 2), ("housing-balloon", 1)]);
    let bl = b.get(ids[0]).unwrap();
    assert_eq!(b.get(bl.instance()).unwrap().name(), "cap-2");
    assert_eq!(b.get(bl.view()).unwrap().name(), "headstock-views.front");
    assert!(bl.placed().is_none());
}

/// The source's mistakes are refused: an item before any bill (`auto` has
/// nothing to read), an item the bill does not give the instance, a balloon
/// in a view of a part, a table with no bill, an assembly with nothing in it.
#[test]
fn what_the_drawing_cannot_be_is_refused() {
    let r = check(
        &format!("{PARTS}{SHEET}cap-1 headstock-views front-of balloon :item auto :as b\n"),
        &lexicon(),
    );
    assert_eq!(codes(&r), ["C0078"]);
    assert!(
        r.problems()[0]
            .kind
            .message()
            .contains("write `bom` before")
    );

    let r = drawn("cap-1 headstock-views front-of balloon :item 3 off :as b\n");
    assert_eq!(codes(&r), ["C0078"]);
    assert!(
        r.problems()[0].kind.message().contains("item 2, not 3"),
        "{}",
        r.problems()[0].kind.message()
    );

    let r = check(
        &format!("{PARTS}{SHEET}drawing bom-table :at 120 mm 45 mm :as parts-list\n"),
        &lexicon(),
    );
    assert_eq!(codes(&r), ["C0078"]);
    assert!(r.problems()[0].kind.message().contains("write `bom` first"));

    let r = check(
        "sheet :size A3 :title \"Nothing\" :as drawing\n\
         assembly drawing views :from front right :scale 1:2 :at 100 mm 165 mm :as v\n",
        &lexicon(),
    );
    assert_eq!(codes(&r)[0], "C0078", "{:?}", r.problems());
}

/// The table tabulates the bill, centred where the source places it. (A
/// dimension between two instances' interfaces needs what their parts offer:
/// it is checked with the parts read, in cad-engine's tests.)
#[test]
fn a_table_tabulates_the_bill() {
    let r = drawn("drawing bom-table :at 120 mm 45 mm :as parts-list\n");
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = r.board();
    let t = b.get(b.iter::<BomTableId>()[0]).unwrap();
    assert_eq!((t.name(), t.at()), ("parts-list", [120.0, 45.0]));
    assert_eq!(t.bom(), b.iter::<BomId>()[0]);
}
