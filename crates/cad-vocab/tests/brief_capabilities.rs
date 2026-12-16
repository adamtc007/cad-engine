//! A capability's variations under its module; a joint carried by a part
//! (T9.5, cad-core-095; the design of receipt cad-core-093, ruled 2026-12-16,
//! and the rulings on cad-core-094). The owner: "so beam.folding or
//! beam.fixed - i see it as a taxonomy." A variation is an alternative
//! directly under the capability's module (`kit.beam.folding`); the
//! capability's joint is written once, on the capability, and `:carried-by`
//! says privately which part carries it: through the variation taken where
//! there are variations, directly where there are none. Public connection,
//! private parts. The alternative under an assembly stays beside it
//! (`tests/brief_variations.rs` is its proof).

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

/// The proa trial of the owner's session (target/proa-trial/kit_v1.cad, as
/// cad-core-093 measured it): refused at line 8 before, an alternative
/// directly under a module.
const TRIAL: &str = "define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides \"floats the crew\"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.float :kind module :provides \"steadies the hull\"
define kit.float.float :kind part :envelope ? ? ?
define kit.beam :kind module :provides \"joins the float to the hull\"
define kit.beam.fixed :kind alternative
define kit.beam.fixed.bar :kind part :envelope ? ? ?
define kit.beam.folding :kind alternative
define kit.beam.folding.deployed :kind state
define kit.beam.folding.folded :kind state
define kit.beam.folding.inner :kind part :envelope ? ? ?
define kit.beam.folding.outer :kind part :envelope ? ? ?
connect kit.beam :to kit.hull.hull :as beam-root
connect kit.beam-root :carried-by kit.beam.fixed.bar :on back :from front
connect kit.beam-root :carried-by kit.beam.folding.inner :on back :from front
";

/// The kit of cad-core-091 in the new form (receipt cad-core-093, answer 5):
/// `kit.beam.beam` is `kit.beam`, and its assembly's line is gone.
const KIT2: &str = "define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides \"floats the crew\"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.float :kind module :provides \"steadies the hull\"
define kit.float.float :kind part :envelope ? ? ?
define kit.beam :kind module :provides \"joins the float to the hull\"
connect kit.beam :to kit.hull.hull :as beam-root
connect kit.float.float :to kit.beam :as float-root
define kit.beam.fixed :kind alternative
define kit.beam.fixed.bar :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.fixed.bar :on back :from front
connect kit.float-root :carried-by kit.beam.fixed.bar :on bottom :from top :at ? ?
define kit.beam.folding :kind alternative
define kit.beam.folding.deployed :kind state
define kit.beam.folding.folded :kind state
define kit.beam.folding.inner :kind part :envelope ? ? ?
define kit.beam.folding.outer :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.folding.inner :on back :from front
connect kit.float-root :carried-by kit.beam.folding.outer :on bottom :from top :at ? ?
connect kit.beam.folding.outer :to kit.beam.folding.inner :as hinge :on back :from front
connect kit.hinge :turned 180 deg :about x :on top :from bottom :when folded
limit   kit.external-envelope.width :at-most ? mm :when folded
require kit.float.float :locked-to kit.hull.hull :when sailing
";

/// The proa's beam as the owner's words call for it (receipt cad-core-093,
/// answer 1), in a domain of its own: the capability's two roots are
/// interfaces under its module, clicked to the main hull's and the ama's;
/// the shrouds a plain connection to the module; each variation carries
/// each joint on a part of its own.
const PROA_BEAM: &str = "define proa :kind domain
define proa.sailing :kind state
define proa.main-hull :kind module :provides \"floats the crew\"
define proa.main-hull.main-hull :kind assembly
define proa.main-hull.main-hull.beam-root :kind interface :crosses load
define proa.ama :kind module :provides \"steadies the main hull\"
define proa.ama.ama :kind part :envelope ? ? ?
define proa.ama.ama.ama-root :kind interface :crosses load
define proa.rig :kind module :provides \"drives the proa by wind\"
define proa.rig.mast :kind part :envelope ? ? ?
define proa.beam :kind module :provides \"joins the ama to the main hull\"
define proa.beam.beam-root :kind interface :crosses load
define proa.beam.ama-root  :kind interface :crosses load
connect proa.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root
connect proa.ama.ama.ama-root :to proa.beam.ama-root :as ama-root
connect proa.rig.mast :to proa.beam :as ama-side-shrouds
define proa.beam.fixed :kind alternative
define proa.beam.fixed.beam :kind part :envelope ? ? ?
connect proa.beam-root :carried-by proa.beam.fixed.beam :on front
connect proa.ama-root :carried-by proa.beam.fixed.beam :on back
connect proa.ama-side-shrouds :carried-by proa.beam.fixed.beam
define proa.beam.folding :kind alternative
define proa.beam.folding.deployed :kind state
define proa.beam.folding.folded   :kind state
define proa.beam.folding.pod-beam :kind part :envelope ? ? ?
define proa.beam.folding.ama-beam :kind part :envelope ? ? ?
connect proa.beam-root :carried-by proa.beam.folding.pod-beam :on front
connect proa.ama-root :carried-by proa.beam.folding.ama-beam :on back
connect proa.ama-side-shrouds :carried-by proa.beam.folding.ama-beam
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold :on back :from front
connect proa.fold :turned ? deg :about x :on top :from bottom :when folded
limit   proa.external-envelope.width :at-most ? mm :when folded
";

// ---------------------------------------------------------------------------
// S1: the checks. An alternative and an interface may sit under a module; a
// module may be a connection's end, crossing it only.
// ---------------------------------------------------------------------------

/// The trial refused at line 8 before now checks: an alternative directly
/// under the capability's module.
#[test]
fn the_trial_with_its_variations_under_the_module_checks() {
    let r = checked(TRIAL);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
}

/// The kit in the new form checks, as a domain and as a design.
#[test]
fn the_kit_in_the_new_form_checks() {
    let r = checked(KIT2);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let design = checked(&KIT2.replacen(":kind domain", ":kind product", 1));
    assert!(design.problems().is_empty(), "{:?}", problems(&design));
}

/// The proa's beam checks: its roots interfaces under the module, the
/// shrouds a plain connection to it.
#[test]
fn the_proa_beam_with_its_roots_on_the_capability_checks() {
    let r = checked(PROA_BEAM);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
}

/// A capability's public side is what crosses it: a connection, or a click,
/// from the module to what lies inside it is refused.
#[test]
fn a_connection_from_a_capability_to_its_own_inside_is_refused() {
    for (line, inside) in [
        (
            "connect kit.beam :to kit.beam.fixed.bar :as inner-seat",
            "kit.beam.fixed.bar",
        ),
        (
            "connect kit.beam.folding.inner :to kit.beam :as inner-seat",
            "kit.beam.folding.inner",
        ),
    ] {
        let r = checked(&format!("{KIT2}{line}\n"));
        assert_eq!(
            problems(&r),
            vec![format!(
                "brief: line 25: `connect` joins a capability to what lies outside it, and `{inside}` lies inside `kit.beam`: a capability's public side is what crosses it"
            )],
            "{line}"
        );
    }
    let click = "define kit.beam.seat :kind interface :crosses load
define kit.beam.fixed.bar.seat :kind interface :crosses load
connect kit.beam.seat :to kit.beam.fixed.bar.seat :as bar-seat
";
    let r = checked(&format!("{KIT2}{click}"));
    assert_eq!(
        problems(&r),
        vec![
            "brief: line 27: `connect` joins a capability to what lies outside it, and `kit.beam.fixed.bar.seat` lies inside `kit.beam`: a capability's public side is what crosses it".to_owned()
        ]
    );
}

/// The refusals reworded: an alternative is a capability's or an
/// assembly's; an interface a part's, an assembly's or a capability's; one
/// variation chosen under a capability.
#[test]
fn the_reworded_refusals() {
    for (line, says) in [
        (
            "define kit.hull.hull.light :kind alternative",
            "brief: line 25: an alternative is a capability's or an assembly's: `kit.hull.hull` is a part",
        ),
        (
            "define kit.seat :kind interface :crosses load",
            "brief: line 25: an interface is a part's, an assembly's or a capability's: `kit` is the product",
        ),
        (
            "choose kit.beam.fixed :because \"simplest\"\nchoose kit.beam.folding :because \"folds\"",
            "brief: line 26: `kit.beam` has `kit.beam.fixed` chosen already: one variation is chosen under a capability",
        ),
    ] {
        let r = checked(&format!("{KIT2}{line}\n"));
        assert_eq!(problems(&r), vec![says.to_owned()], "{line}");
    }
}

// ---------------------------------------------------------------------------
// S2: the carrier widened. A part with no alternative between it and its end
// carries it, the end itself carrying it in every arrangement; a click may
// be carried at both ends, each by a part inside it; a plain connection at
// one; an end is carried once in an arrangement and state.
// ---------------------------------------------------------------------------

/// The main hull spine-first (receipt cad-core-093, answer 2 (b)): its side
/// of `beam-root` carried by the spine, no alternative between them.
const SPINE: &str =
    "define proa.main-hull.main-hull.spine :kind part :envelope 7200 mm 300 mm 400 mm
connect proa.beam-root :carried-by proa.main-hull.main-hull.spine :on back :at ? ?
";

/// `text`'s lines holding `what`.
fn lines_with(text: &str, what: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains(what))
        .map(|l| l.trim().to_owned())
        .collect()
}

/// One click, `beam-root`, carried at its hull end by the spine (no
/// alternative) and at its beam end by the variation's part: the pod beam
/// when folding, the beam when fixed.
#[test]
fn the_spine_and_the_pod_beam_carry_one_click_at_its_two_ends() {
    let r = checked(&format!("{PROA_BEAM}{SPINE}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    eprintln!("{report}");
    let carried = lines_with(&report, "carried by");
    for by in [
        "carried by proa.beam.fixed.beam: in every state, on its front from the back at 0 mm 0 mm",
        "carried by proa.beam.folding.pod-beam: in every state, on its front from the back at 0 mm 0 mm",
        "carried by proa.main-hull.main-hull.spine: in every state, on its back from the front at ? ?",
    ] {
        assert!(carried.iter().any(|l| l == by), "{by}\n{carried:#?}");
    }
}

/// A plain connection is carried at one end: its landing is one line.
#[test]
fn a_plain_connection_carried_at_both_ends_is_refused() {
    let r = checked(&format!(
        "{KIT2}define kit.hull.deck :kind assembly
define kit.hull.deck.bed :kind part :envelope ? ? ?
connect kit.beam :to kit.hull.deck :as deck-root
connect kit.deck-root :carried-by kit.beam.fixed.bar :on top :from bottom
connect kit.deck-root :carried-by kit.beam.folding.inner :on top :from bottom
connect kit.deck-root :carried-by kit.hull.deck.bed :on bottom :from top
"
    ));
    assert_eq!(
        problems(&r),
        vec![
            "brief: line 30: `kit.deck-root` is carried at one end, and `kit.beam.fixed.bar` carries it at the other".to_owned()
        ]
    );
}

/// An end is carried once in an arrangement and state: two parts with no
/// alternative between them and the end, or one such and a variation's, are
/// refused; two variations of one capability each carrying it are not.
#[test]
fn two_carriers_of_one_end_in_one_arrangement_are_refused() {
    let second = "define proa.main-hull.main-hull.keel :kind part :envelope ? ? ?
connect proa.beam-root :carried-by proa.main-hull.main-hull.keel :on back :at ? ?
";
    let r = checked(&format!("{PROA_BEAM}{SPINE}{second}"));
    assert_eq!(
        problems(&r),
        vec![
            "brief: line 36: `proa.main-hull.main-hull` carries `proa.beam-root` on `proa.main-hull.main-hull.spine`: an end carries a connection on one part in an arrangement".to_owned()
        ]
    );
    // a common part of the capability beside its variations
    let common = "define proa.beam.saddle :kind part :envelope ? ? ?
connect proa.beam-root :carried-by proa.beam.saddle :on front
";
    let r = checked(&format!("{PROA_BEAM}{common}"));
    assert_eq!(
        problems(&r),
        vec![
            "brief: line 34: `proa.beam` carries `proa.beam-root` on `proa.beam.fixed.beam`: an end carries a connection on one part in an arrangement".to_owned()
        ]
    );
}
