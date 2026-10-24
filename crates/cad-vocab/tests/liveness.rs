//! Liveness past an undecided move (cad-asm-007 ruling 7, Law 14): a word
//! the rules cannot decide is legal and waits for the kernel; what depends
//! on it waits with it; nothing is refused for it. The generator's two
//! stopping cases from cad-asm-007 (seed 1, depth 40: 181 of 300 walks
//! stopped with nothing legal), one seed of each, now walk on.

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

mod walk;

use cad_vocab::api::{check::check, lexicon::Lexicon};

/// Seed 18 stopped at 32 moves: past a boolean with its base the board
/// refused pocket, pattern, fillet and chamfer (`NeedsRehearsal`).
#[test]
fn a_walk_past_an_undecided_boolean_walks_on() {
    let lexicon = Lexicon::base().unwrap();
    let w = walk::part(18, 40, &lexicon);
    assert!(
        w.steps.len() > 32,
        "{} moves: {:?}",
        w.steps.len(),
        w.stopped
    );
    assert!(
        w.stopped.iter().all(|s| !s.contains("Unpredicted")),
        "{:?}",
        w.stopped
    );
    assert!(!check(&w.source(), &lexicon).has_errors());
}

/// Seed 7 stopped at 30 moves: past a dress-up whose edges the kernel has
/// not named, the board refused every word that acts on a solid
/// (`NeedsReference`).
#[test]
fn a_walk_past_an_unnamed_dress_up_walks_on() {
    let lexicon = Lexicon::base().unwrap();
    let w = walk::part(7, 40, &lexicon);
    assert!(
        w.steps.len() > 30,
        "{} moves: {:?}",
        w.steps.len(),
        w.stopped
    );
    assert!(
        w.stopped.iter().all(|s| !s.contains("Unpredicted")),
        "{:?}",
        w.stopped
    );
    assert!(!check(&w.source(), &lexicon).has_errors());
}

/// A pocket on a face of the plate after an undecided pocket ("may cross")
/// is legal, unpredicted and counted: a warning, never a refusal.
#[test]
fn a_face_sketch_after_an_undecided_cut_is_legal_and_waits() {
    let lexicon = Lexicon::base().unwrap();
    let mut src = String::from(
        "xy sketch outline :at 0 mm\n  origin 660 mm 220 mm rect\nend-sketch\noutline 20 mm pad :as plate\n",
    );
    for k in 0..3 {
        src.push_str(&format!(
            "plate top-of sketch holes-{k} :from lower-left :at 0 mm\n  {} mm 35 mm at Ø8 mm circle\nend-sketch\nholes-{k} through pocket :as bolted-{k}\n",
            40 + 220 * k
        ));
    }
    let r = check(&src, &lexicon);
    assert!(!r.has_errors(), "{:?}", r.problems());
    let waiting: Vec<_> = r
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0034")
        .collect();
    // all three wait: the first too, since before the kernel has framed the
    // face the board cannot judge its circle inside it (T5.0, gen-33)
    assert_eq!(waiting.len(), 3, "{:?}", r.problems());
    for k in 0..3 {
        assert!(r.board().find(&format!("bolted-{k}")).is_some());
    }
}
