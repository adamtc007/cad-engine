//! `between` on two solids is refused at check (cad-core-040, T8.6; owner,
//! 2026-11-17). T8.1 removed the machinery that read it, yet the form passed
//! check and built, and the interface it fed was never recorded on the part:
//! a move accepted and silently recording nothing (Law 8). The two-face-set
//! form is unchanged.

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

const TWO_SOLIDS: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as block\nxy sketch hole :at 0 mm\n  origin 10 mm 10 mm rect\nend-sketch\nhole 20 mm pad :as liner\n";

#[test]
fn between_on_two_solids_is_refused_at_check() {
    let lexicon = Lexicon::base().expect("lexicon");
    let report = check(&format!("{TWO_SOLIDS}block liner between\n"), &lexicon);
    let refused: Vec<_> = report
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0096")
        .collect();
    assert_eq!(refused.len(), 1, "{:?}", report.problems());
    let text = refused[0].kind.message();
    assert!(text.contains("between"), "{text}");
    assert!(text.contains("two solids"), "{text}");
    assert!(
        text.contains("face-of") || text.contains("faces-of"),
        "{text}"
    );
}

#[test]
fn between_on_two_face_sets_still_resolves() {
    let lexicon = Lexicon::base().expect("lexicon");
    let report = check(
        &format!("{TWO_SOLIDS}block top-of block sides-of between\n"),
        &lexicon,
    );
    assert!(
        report.problems().iter().all(|p| p.kind.code() != "C0096"),
        "{:?}",
        report.problems()
    );
    // the second pad's own rehearsal warning is the fixture's, not the form's
    assert!(
        report
            .problems()
            .iter()
            .all(|p| p.kind.message().contains("pad")),
        "{:?}",
        report.problems()
    );
}
