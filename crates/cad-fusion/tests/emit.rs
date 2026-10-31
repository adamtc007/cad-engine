//! The emitted script, without Fusion: what each word writes, and what is
//! refused. Fusion's own answer is `tests/fusion.rs`'s, live.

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

use cad_fusion::api::{SHEET_NOT_EMITTED, Unemittable, body_script, sheets_not_emitted};
use cad_lower::api::{
    lower::{lower, lower_prefix},
    part::Body,
};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::path::Path;

const PLATE: &str = include_str!("../../../examples/plate.cad");

/// The design in `examples/`, its libraries read beside it, lowered whole.
fn design(name: &str) -> Body {
    let dir = Path::new("../../examples");
    let source = std::fs::read_to_string(dir.join(format!("{name}.cad"))).unwrap();
    let mut lexicon = Lexicon::base().unwrap();
    for (file, _) in check(&source, &lexicon).libraries().to_vec() {
        let text = std::fs::read_to_string(dir.join(&file)).unwrap();
        lexicon.add_library(file, text);
    }
    let r = check(&source, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    lower(r.board(), r.program()).unwrap()
}

/// The plate's first `count` features, lowered.
fn plate(count: usize) -> Body {
    let lexicon = Lexicon::base().unwrap();
    let r = check(PLATE, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    lower_prefix(r.board(), r.program(), count).unwrap()
}

fn script(count: usize) -> Result<String, Unemittable> {
    body_script(&plate(count), Path::new("/out"))
}

#[test]
fn the_sketch_is_emitted_in_centimetres_on_its_plane() {
    let s = script(1).unwrap();
    assert!(s.contains("s.name = \"outline\""), "{s}");
    assert!(
        s.contains("addByTwoPoints(P(0.0, 0.0, 0.0), P(4.0, 0.0, 0.0))"),
        "{s}"
    );
    assert!(s.contains("g[1].endSketchPoint"), "{s}");
}

#[test]
fn the_pad_goes_along_the_sketch_normal_and_starts_the_body() {
    let s = script(2).unwrap();
    assert!(s.contains("NewBodyFeatureOperation"), "{s}");
    assert!(s.contains("i.setDistanceExtent(False, V(1.0))"), "{s}");
    assert!(s.contains("f.name = \"pad\""), "{s}");
    assert!(s.contains("OUT = \"/out\""), "{s}");
    assert!(s.contains("{OUT}/Part.step"), "{s}");
}

#[test]
fn the_pocket_goes_through_against_the_sketch_normal_from_a_lifted_plane() {
    let s = script(4).unwrap();
    assert!(
        s.contains("i.setByOffset(root.xYConstructionPlane, V(1.0))"),
        "{s}"
    );
    assert!(
        s.contains("addByCenterRadius(P(1.2, 1.0, 0.0), 0.5)"),
        "{s}"
    );
    assert!(s.contains("CutFeatureOperation"), "{s}");
    assert!(s.contains("NegativeExtentDirection"), "{s}");
    assert!(s.contains("f.name = \"hole\""), "{s}");
}

const BLIND: &str = "xy sketch outline :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\noutline 10 mm pad\nxy sketch bore :at 10 mm\n  12 mm 10 mm at \u{d8}10 mm circle\nend-sketch\nbore 3 mm to-depth pocket :as hole\n";

/// Red until written: refused by name, then a cut that stops at its depth,
/// against the sketch's normal.
#[test]
fn a_blind_pocket_stops_at_its_depth() {
    let lexicon = Lexicon::base().unwrap();
    let r = check(BLIND, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = lower(r.board(), r.program()).unwrap();
    let s = body_script(&b, Path::new("/out")).unwrap();
    assert!(
        s.contains("i.setOneSideExtent(adsk.fusion.DistanceExtentDefinition.create(V(0.3)), adsk.fusion.ExtentDirections.NegativeExtentDirection)"),
        "{s}"
    );
}

/// The next word the corpus asks for is still refused, by name.
#[test]
fn a_word_not_written_is_refused_by_name() {
    let e = body_script(&design("bearing-shell"), Path::new("/out")).unwrap_err();
    assert_eq!(e.object(), "section");
}

/// A drawing is neither refused nor silent (T5 rulings on cad-core-034-R3,
/// ruling 2): the body emits, and each sheet is a W fact.
#[test]
fn a_bodys_sheets_are_each_a_w_fact() {
    assert!(sheets_not_emitted(&plate(4)).is_empty());
    let source = format!(
        "{PLATE}\nsheet :size A4 :title \"Plate\" :number \"P-1\" :drawn-by \"cad-engine\" :as drawing\n"
    );
    let lexicon = Lexicon::base().unwrap();
    let r = check(&source, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = lower(r.board(), r.program()).unwrap();
    let facts = sheets_not_emitted(&b);
    assert_eq!(facts.len(), 1);
    assert_eq!(
        facts[0].to_string(),
        format!(
            "{SHEET_NOT_EMITTED} {}: drawing not emitted (fusion: no drawing office)",
            facts[0].sheet()
        )
    );
    assert!(body_script(&b, Path::new("/out")).is_ok());
}
