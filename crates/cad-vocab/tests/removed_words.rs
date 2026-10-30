//! The nine words removed at T8.0 (cad-core-032; owner, 2026-10-30): no
//! corpus drew them, so each is refused as unknown (C0004) and the lexicon
//! does not hold it. A part that needs one brings it back with a pack line,
//! with that part as its test.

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

use cad_vocab::api::{check::check, lexicon::Lexicon};

const BLOCK: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as block\n";

#[test]
fn each_removed_word_is_refused_as_unknown() {
    let lexicon = Lexicon::base().expect("lexicon");
    for (word, use_it) in [
        ("blank", "outline 50 mm blank :as slug\n"),
        ("fuse", "block block fuse :as both\n"),
        ("cut", "block block cut :as less\n"),
        ("common", "block block common :as shared\n"),
        ("up-to", "block top-of up-to\n"),
        ("axis-through", "20 mm 10 mm at axis-through :as spindle\n"),
        ("ridges-of", "block top-of faces-of ridges-of\n"),
        ("fillet-of", "block fillet-of\n"),
        (
            "view",
            "sheet :size A4 :as drawing\nblock drawing view :from front :scale 1:1 :at 80 mm 150 mm :as v\n",
        ),
    ] {
        assert!(
            lexicon.vocabulary(None).iter().all(|w| w.name != word),
            "`{word}` is still in the lexicon"
        );
        let report = check(&format!("{BLOCK}{use_it}"), &lexicon);
        assert!(
            report
                .problems()
                .iter()
                .any(|p| p.kind.code() == "C0004" && p.kind.message().contains(word)),
            "{word}: {:?}",
            report.problems()
        );
    }
}
