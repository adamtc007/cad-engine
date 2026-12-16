//! A capability's variations: states and positions (T9.5, cad-core-091; the
//! form of receipt cad-core-090, answers 2 and 3, accepted by the ruler and
//! given the owner's "yes" on 2026-12-16). A variation is an alternative of
//! the capability's assembly (`kit.beam.beam.folding`: the capability, the
//! thing, the variation), and a state may sit under it, a position
//! (`kit.beam.beam.folding.folded`). `:when <name>` finds a state by its last
//! name; a last name two states share is refused, naming both, and the path
//! under the root is then accepted.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    brief::{concept::Concept, print::printed},
    check::{Report, check},
    lexicon::Lexicon,
};

fn checked(brief: &str) -> Report {
    check(brief, &Lexicon::base().expect("lexicon"))
}

fn problems(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

fn concept(r: &Report) -> &Concept {
    r.concept()
        .expect("a brief checked alone reports its concept")
}

/// The receipt's kit (cad-core-090, answer 3): a beam capability whose one
/// assembly has two variations, `fixed`, one part, and `folding`, two parts
/// and a hinge turned when folded, with two positions of its own, `deployed`
/// and `folded`; one product state, `sailing`.
const KIT: &str = "define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides \"floats the crew\"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.float :kind module :provides \"steadies the hull\"
define kit.float.float :kind part :envelope ? ? ?
define kit.beam :kind module :provides \"joins the float to the hull\"
define kit.beam.beam :kind assembly
connect kit.beam.beam :to kit.hull.hull :as beam-root
connect kit.float.float :to kit.beam.beam :as float-root
define kit.beam.beam.fixed :kind alternative
define kit.beam.beam.fixed.bar :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.beam.fixed.bar :on back :from front
connect kit.float-root :carried-by kit.beam.beam.fixed.bar :on bottom :from top :at ? ?
define kit.beam.beam.folding :kind alternative
define kit.beam.beam.folding.deployed :kind state
define kit.beam.beam.folding.folded :kind state
define kit.beam.beam.folding.inner :kind part :envelope ? ? ?
define kit.beam.beam.folding.outer :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.beam.folding.inner :on back :from front
connect kit.float-root :carried-by kit.beam.beam.folding.outer :on bottom :from top :at ? ?
connect kit.beam.beam.folding.outer :to kit.beam.beam.folding.inner :as hinge :on back :from front
connect kit.hinge :turned 180 deg :about x :on top :from bottom :when folded
limit   kit.external-envelope.width :at-most ? mm :when folded
require kit.float.float :locked-to kit.hull.hull :when sailing
";

// ---------------------------------------------------------------------------
// Slice 3: a state may sit under a variation.
// ---------------------------------------------------------------------------

/// A state under an alternative is admitted, a position of that variation;
/// the tree shows it there, and `:when folded` finds it by its last name.
#[test]
fn a_state_may_sit_under_a_variation() {
    let r = checked(KIT);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, None).unwrap();
    assert!(
        report.contains(
            "        folding  alternative
          deployed  state
          folded  state
"
        ),
        "{report}"
    );
    // a design as well as a domain
    let design = checked(&KIT.replacen(":kind domain", ":kind product", 1));
    assert!(design.problems().is_empty(), "{:?}", problems(&design));
    assert!(
        concept(&design)
            .nodes()
            .iter()
            .any(|(n, k)| *n == "kit.beam.beam.folding.folded" && *k == "state")
    );
}

/// A state is still neither a part's nor an assembly's nor a module's: only
/// the product's or a variation's.
#[test]
fn a_state_under_anything_but_the_product_or_a_variation_is_refused() {
    for (parent, kind) in [
        ("kit.beam.beam", "an assembly"),
        ("kit.hull.hull", "a part"),
        ("kit.beam", "a module"),
    ] {
        let r = checked(&format!("{KIT}define {parent}.stowed :kind state\n"));
        assert_eq!(
            problems(&r),
            vec![format!(
                "brief: line 26: a state is the product's, one name under it (`kit.folded`), or a variation's, one name under an alternative (`kit.beam.beam.folding.folded`), and `{parent}` is {kind}"
            )],
            "{parent}"
        );
    }
}

/// A last name two states share is refused at a `:when` naming it, naming
/// both; the path under the root is then accepted. A path is not taken
/// where the last name is no other's.
#[test]
fn a_last_name_two_states_share_is_refused_and_the_path_then_taken() {
    // a second variation with a position of the same last name
    let both = KIT.replacen(
        "define kit.beam.beam.fixed.bar :kind part",
        "define kit.beam.beam.fixed.folded :kind state\ndefine kit.beam.beam.fixed.bar :kind part",
        1,
    );
    let r = checked(&both);
    assert_eq!(
        problems(&r),
        vec![
            "brief: line 24: `:when folded` is the last name of two states, `kit.beam.beam.fixed.folded` and `kit.beam.beam.folding.folded`: name the one meant by its path under the root (`:when beam.beam.fixed.folded`)".to_owned(),
            "brief: line 25: `:when folded` is the last name of two states, `kit.beam.beam.fixed.folded` and `kit.beam.beam.folding.folded`: name the one meant by its path under the root (`:when beam.beam.fixed.folded`)".to_owned(),
        ]
    );
    let by_path = both.replace(":when folded", ":when beam.beam.folding.folded");
    let r = checked(&by_path);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    // a path where the last name is no other's: written by its last name
    let r = checked(&KIT.replacen(
        "180 deg :about x :on top :from bottom :when folded",
        "180 deg :about x :on top :from bottom :when beam.beam.folding.folded",
        1,
    ));
    assert_eq!(
        problems(&r),
        vec!["brief: line 23: `:when beam.beam.folding.folded`: no other state is `folded`, so it is named by its last name (`:when folded`)".to_owned()]
    );
    // a path naming no state is no state
    let r = checked(&KIT.replacen(
        "width :at-most ? mm :when folded",
        "width :at-most ? mm :when beam.beam.fixed.folded",
        1,
    ));
    assert_eq!(
        problems(&r),
        vec![
            "brief: line 24: `:when beam.beam.fixed.folded` names no state declared above it"
                .to_owned()
        ]
    );
}

/// A product state and a position sharing a last name: the same refusal,
/// naming both.
#[test]
fn a_product_state_and_a_position_sharing_a_last_name_are_refused_at_the_when() {
    let r = checked(&KIT.replacen(
        "define kit.sailing :kind state",
        "define kit.sailing :kind state\ndefine kit.folded :kind state",
        1,
    ));
    let all = problems(&r).join("\n");
    assert!(
        all.contains(
            "`:when folded` is the last name of two states, `kit.folded` and `kit.beam.beam.folding.folded`"
        ),
        "{all}"
    );
}

/// A state declared after a line has named its last name would change what
/// that line names: refused at its define.
#[test]
fn a_state_sharing_a_last_name_already_named_by_a_when_is_refused() {
    let r = checked(&format!(
        "{KIT}define kit.beam.beam.fixed.folded :kind state\n"
    ));
    assert_eq!(
        problems(&r),
        vec!["brief: line 26: `kit.beam.beam.fixed.folded` shares its last name with `kit.beam.beam.folding.folded`, and a line above names it `:when folded`: declare both before any line names either".to_owned()]
    );
}
