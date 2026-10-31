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

use cad_fusion::api::{Unemittable, body_script};
use cad_lower::api::{lower::lower_prefix, part::Body};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::path::Path;

const PLATE: &str = include_str!("../../../examples/plate.cad");

/// The plate's first `count` features, lowered.
fn plate(count: usize) -> Body {
    let lexicon = Lexicon::base().unwrap();
    let r = check(PLATE, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    lower_prefix(r.board(), r.program(), count).unwrap()
}

fn script(count: usize) -> Result<String, Unemittable> {
    body_script(&plate(count), Path::new("/out/Part.step"))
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
    assert!(s.contains("/out/Part.step"), "{s}");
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

/// The next word the corpus asks for is still refused, by name: a blind
/// pocket from the bearing cap's history.
#[test]
fn a_word_not_written_is_refused_by_name() {
    let lexicon = Lexicon::base().unwrap();
    let r = check(
        "xy sketch outline :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\noutline 10 mm pad\nxy sketch bore :at 10 mm\n  12 mm 10 mm at \u{d8}10 mm circle\nend-sketch\nbore 3 mm to-depth pocket :as hole\n",
        &lexicon,
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let b = lower_prefix(r.board(), r.program(), 4).unwrap();
    assert_eq!(
        body_script(&b, Path::new("/out/Part.step"))
            .unwrap_err()
            .object(),
        "hole"
    );
}
