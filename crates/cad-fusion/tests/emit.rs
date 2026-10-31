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

/// Red until the word is written: the plate's pad refused, by name.
#[test]
fn the_pad_is_refused_until_written() {
    assert_eq!(script(2).unwrap_err().object(), "pad");
}
