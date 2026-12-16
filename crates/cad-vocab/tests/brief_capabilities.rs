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

// ---------------------------------------------------------------------------
// S3: arrangements. A capability's joint is put as the carrier taken; one no
// part carries, where there are no variations, places nothing and is an open
// question; positions are per variation under the module as under an
// assembly; in a domain, a requirement whose way runs through a capability
// with no variation taken is each design's.
// ---------------------------------------------------------------------------

/// Each arrangement by its state and the alternatives it takes, by path.
fn arranged(r: &Report) -> Vec<(String, Vec<String>)> {
    r.concept()
        .expect("a concept")
        .arrangements()
        .iter()
        .map(|a| (a.state().to_owned(), a.taking().to_vec()))
        .collect()
}

/// The report's section headed `heading`, whole, or `None`.
fn section<'a>(report: &'a str, heading: &str) -> Option<&'a str> {
    let start = report.find(&format!("\n{heading}\n"))? + 1;
    let rest = &report[start..];
    let end = rest
        .char_indices()
        .skip(1)
        .find(|(i, c)| *c != ' ' && rest[..*i].ends_with('\n'))
        .map_or(rest.len(), |(i, _)| i);
    Some(&rest[..end])
}

/// The kit in the new form as a design with its figures given.
fn boat() -> String {
    KIT2.replace("kit.", "boat.")
        .replacen("define kit :kind domain", "define boat :kind product", 1)
        .replacen(
            "boat.hull.hull :kind part :envelope ? ? ?",
            "boat.hull.hull :kind part :envelope 4000 mm 1000 mm 600 mm",
            1,
        )
        .replacen(
            "boat.float.float :kind part :envelope ? ? ?",
            "boat.float.float :kind part :envelope 3000 mm 400 mm 400 mm",
            1,
        )
        .replacen(
            "boat.beam.fixed.bar :kind part :envelope ? ? ?",
            "boat.beam.fixed.bar :kind part :envelope 400 mm 2400 mm 200 mm",
            1,
        )
        .replacen(
            "boat.beam.folding.inner :kind part :envelope ? ? ?",
            "boat.beam.folding.inner :kind part :envelope 400 mm 1200 mm 200 mm",
            1,
        )
        .replacen(
            "boat.beam.folding.outer :kind part :envelope ? ? ?",
            "boat.beam.folding.outer :kind part :envelope 400 mm 1200 mm 200 mm",
            1,
        )
        .replace(" :at ? ?", "")
        .replacen(":at-most ? mm", ":at-most 2500 mm", 1)
}

/// The kit as a domain: each variation alone, the folding beam in each of
/// its positions.
#[test]
fn the_kits_arrangements_are_one_a_variation_and_one_a_position() {
    let r = checked(KIT2);
    let fixed = vec!["kit.beam.fixed".to_owned()];
    let folding = vec!["kit.beam.folding".to_owned()];
    assert_eq!(
        arranged(&r),
        vec![
            ("sailing".to_owned(), fixed),
            ("sailing".to_owned(), folding.clone()),
            ("deployed".to_owned(), folding.clone()),
            ("folded".to_owned(), folding),
        ]
    );
}

/// A design that chose the fixed beam is not judged in `folded`; the path
/// it names is the shorter one.
#[test]
fn a_design_that_chose_the_fixed_beam_is_not_judged_when_folded() {
    let r = checked(&format!(
        "{}choose boat.beam.fixed :because \"it is simplest\"\n",
        boat()
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        arranged(&r),
        vec![("sailing".to_owned(), vec!["boat.beam.fixed".to_owned()])]
    );
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert_eq!(
        section(&report, "not judged"),
        Some(
            "not judged
  limit boat.external-envelope.width :at-most 2500 mm :when folded: held only with boat.beam.folding; this design takes boat.beam.fixed
"
        ),
        "{report}"
    );
}

/// The beam's boxes are its variation's: the bar when fixed; the two halves
/// when folding, in each position, every box placed.
#[test]
fn the_beams_boxes_are_the_variation_takens() {
    let r = checked(&format!(
        "{}choose boat.beam.folding :because \"it folds\"\n",
        boat()
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = r.concept().unwrap();
    assert_eq!(c.arrangements().len(), 3);
    for a in c.arrangements() {
        let boxes: Vec<&str> = a.boxes().iter().map(|(p, ..)| *p).collect();
        assert_eq!(
            boxes,
            [
                "boat.hull.hull",
                "boat.float.float",
                "boat.beam.folding.inner",
                "boat.beam.folding.outer"
            ],
            "{}",
            a.state()
        );
    }
    let r = checked(&format!(
        "{}choose boat.beam.fixed :because \"it is simplest\"\n",
        boat()
    ));
    let a = &r.concept().unwrap().arrangements()[0];
    let boxes: Vec<&str> = a.boxes().iter().map(|(p, ..)| *p).collect();
    assert_eq!(
        boxes,
        ["boat.hull.hull", "boat.float.float", "boat.beam.fixed.bar"]
    );
}

/// A capability's joint that no part inside it carries, where it has no
/// variations: an open question, not placed, not refused (rulings on
/// cad-core-093, open question 3).
#[test]
fn a_capabilitys_joint_no_part_carries_is_an_open_question() {
    let bare = "define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides \"floats\"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.beam :kind module :provides \"joins\"
define kit.beam.bar :kind part :envelope ? ? ?
connect kit.beam :to kit.hull.hull :as beam-root
";
    let r = checked(bare);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert!(
        lines_with(&report, "carries it yet")
            == ["`kit.beam-root`: no part inside `kit.beam` carries it yet"],
        "{report}"
    );
    assert!(
        section(&report, "open questions")
            .unwrap()
            .contains("  `kit.beam-root`: no part inside `kit.beam` carries it yet\n"),
        "{report}"
    );
    // carried, it is no question
    let carried =
        format!("{bare}connect kit.beam-root :carried-by kit.beam.bar :on back :from front\n");
    let r = checked(&carried);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert!(!report.contains("carries it yet"), "{report}");
}

/// A rudder with two variations of its own, beside the beam.
const RUDDER: &str = "define kit.rudder :kind module :provides \"steers\"
connect kit.rudder :to kit.hull.hull :as rudder-root
define kit.rudder.fixed-blade :kind alternative
define kit.rudder.fixed-blade.blade :kind part :envelope ? ? ?
connect kit.rudder-root :carried-by kit.rudder.fixed-blade.blade :on right :from left
define kit.rudder.kick-up :kind alternative
define kit.rudder.kick-up.blade :kind part :envelope ? ? ?
connect kit.rudder-root :carried-by kit.rudder.kick-up.blade :on right :from left
";

/// In a domain, where the rudder's variation is taken alone, the float's
/// lock to the hull runs through the beam, whose variation each design
/// chooses: each design's, not "not yet testable" (rulings on cad-core-093,
/// open question 4; cad-core-092, question 2).
#[test]
fn a_requirement_through_a_capability_with_no_variation_taken_is_each_designs() {
    let r = checked(&format!("{KIT2}{RUDDER}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    for taking in ["kit.rudder.fixed-blade", "kit.rudder.kick-up"] {
        assert_eq!(
            section(&report, &format!("requirements, sailing, taking {taking}")),
            Some(format!(
                "requirements, sailing, taking {taking}
  each design's     require kit.float.float :locked-to kit.hull.hull :when sailing: its way runs through `kit.beam`, whose variation each design chooses
"
            ).as_str()),
            "{report}"
        );
    }
    // where the beam's variation is taken, it is judged
    assert!(
        section(&report, "requirements, sailing, taking kit.beam.fixed")
            .unwrap()
            .contains("  met "),
        "{report}"
    );
}

// ---------------------------------------------------------------------------
// S4: the comparison and `nouns` (receipt cad-core-093, answers 2 and 5).
// The five designs of cad-core-092 against the kit in the new form, and a
// design whose variation carries a joint on a part it names differently;
// the kit's nouns; a domain's summary line (rulings on cad-core-093, open
// question 4).
// ---------------------------------------------------------------------------

const KIT_FILE: &str = "../domains/kit_v1.cad";

/// A design made from the kit, as the start text gives it, under `name`.
fn made(name: &str) -> String {
    KIT2.replace("kit.", &format!("{name}.")).replacen(
        "define kit :kind domain",
        &format!("define {name} :kind product :domain \"{KIT_FILE}\""),
        1,
    )
}

/// `text` less every line holding any of `gone`.
fn without(text: &str, gone: &[&str]) -> String {
    text.lines()
        .filter(|l| !gone.iter().any(|g| l.contains(g)))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// The design beside the kit: its domain section, its line in the `domain`
/// tool's list of designs, and its report whole.
fn beside_kit(design: &str) -> (String, String, String) {
    use cad_vocab::api::brief::{domain::designs_of, print::printed_beside};
    let (r, kit) = (checked(design), checked(KIT2));
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let report = printed_beside(&r, None, Some(&kit)).unwrap();
    let listed = designs_of(&[("boats/b.cad", &r, Some(&kit))], &[]);
    let start = report.find("\ndomain  kit").expect("a domain section") + 1;
    let mut lines = report[start..].lines();
    let mut section = format!("{}\n", lines.next().unwrap());
    for l in lines.take_while(|l| l.starts_with("  ")) {
        section.push_str(l);
        section.push('\n');
    }
    (section, listed, report)
}

#[test]
fn a_design_that_chose_the_folding_beam_is_compared_with_it_alone() {
    let chose = "choose folds.beam.folding :because \"it folds to trailer\"\n";
    let (kept, listed, _) = beside_kit(&format!("{}{chose}", made("folds")));
    assert_eq!(
        kept,
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      folds.beam.folding, the domain's variation of folds.beam
"
    );
    assert!(
        listed.contains("folds  boats/b.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 0 depart\n"),
        "{listed}"
    );
    let deleted = without(&format!("{}{chose}", made("folds")), &["beam.fixed"]);
    assert_eq!(beside_kit(&deleted).0, kept);
}

#[test]
fn a_design_that_chose_the_fixed_beam_is_compared_with_it_alone() {
    let chose = "choose fixed.beam.fixed :because \"it is simplest\"\n";
    let (kept, listed, _) = beside_kit(&format!("{}{chose}", made("fixed")));
    assert_eq!(
        kept,
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      fixed.beam.fixed, the domain's variation of fixed.beam
"
    );
    assert!(
        listed.contains(": outline; 0 left out, 0 its own, 0 depart\n"),
        "{listed}"
    );
    let deleted = without(
        &format!("{}{chose}", made("fixed")),
        &["beam.folding", "hinge", ":when folded"],
    );
    assert_eq!(beside_kit(&deleted).0, kept);
}

#[test]
fn a_design_that_chose_none_has_each_of_the_domains_variations_compared() {
    let (section, _, report) = beside_kit(&made("neither"));
    assert_eq!(
        section,
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  not chosen neither.beam: the domain's 2 variations (fixed, folding) are here, each compared
"
    );
    assert!(
        report.contains("  `neither.beam`: which alternative is not chosen yet, a private choice (neither.beam.fixed; neither.beam.folding)\n"),
        "{report}"
    );
}

#[test]
fn a_design_with_a_variation_of_its_own_counts_the_common_kinds_alone() {
    let own = format!(
        "{}define own.beam.telescopic :kind alternative
define own.beam.telescopic.tube :kind part :envelope ? ? ?
connect own.beam-root :carried-by own.beam.telescopic.tube :on back :from front
connect own.float-root :carried-by own.beam.telescopic.tube :on bottom :from top :at ? ?
choose own.beam.telescopic :because \"it slides\"
",
        without(
            &made("own"),
            &["beam.fixed", "beam.folding", "hinge", ":when folded"]
        )
    );
    let (section, listed, _) = beside_kit(&own);
    assert_eq!(
        section,
        "domain  kit (../domains/kit_v1.cad): 8 of its 8 kinds here, 0 left out, 2 this design's own, 0 depart
  chose      own.beam.telescopic, this design's own variation of own.beam
  its own    own.beam.telescopic, own.beam.telescopic.tube
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
"
    );
    assert!(
        listed.contains(": outline; 0 left out, 2 its own, 0 depart\n"),
        "{listed}"
    );
}

#[test]
fn a_design_silent_on_a_capability_is_given_the_domains_variations_once() {
    let silent = without(
        &made("silent"),
        &[
            "beam.fixed",
            "beam.folding",
            "beam-root",
            "float-root",
            "hinge",
            ":when folded",
        ],
    );
    let (section, listed, _) = beside_kit(&silent);
    assert_eq!(
        section,
        "domain  kit (../domains/kit_v1.cad): 6 of its 8 kinds here, 2 left out, 0 this design's own, 0 depart
  left out   silent.beam-root, silent.float-root: the domain's; this design has none
  variations silent.beam: the domain's 2 (fixed, folding); this design has none of them
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
"
    );
    assert!(
        listed.contains(": outline; 2 left out, 0 its own, 0 depart\n"),
        "{listed}"
    );
}

/// The variation taken carries the joints on a part it names differently:
/// the joints do not depart (public connection, private parts); the part
/// reads as a renamed part reads, one left out and one its own (receipt
/// cad-core-093, answer 2).
#[test]
fn a_variation_carrying_a_joint_on_a_part_named_differently_does_not_depart() {
    let renamed = format!(
        "{}choose renamed.beam.fixed :because \"it is simplest\"\n",
        made("renamed").replace("beam.fixed.bar", "beam.fixed.spar")
    );
    let (section, listed, _) = beside_kit(&renamed);
    assert_eq!(
        section,
        "domain  kit (../domains/kit_v1.cad): 9 of its 10 kinds here, 1 left out, 1 this design's own, 0 depart
  chose      renamed.beam.fixed, the domain's variation of renamed.beam
  left out   renamed.beam.fixed.bar: the domain's; this design has none
  its own    renamed.beam.fixed.spar
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
"
    );
    assert!(
        listed.contains(": outline; 1 left out, 1 its own, 0 depart\n"),
        "{listed}"
    );
}

/// The kit's nouns: the capability's variations under its own path, with
/// no ", of beam" after it.
#[test]
fn nouns_name_a_capabilitys_variations_under_its_own_path() {
    let said = cad_vocab::api::brief::domain::nouns(&checked(KIT2), None).unwrap();
    assert_eq!(
        section(&said, "variations"),
        Some(
            "variations
  kit.beam: each design chooses one
    fixed  no positions
    folding  positions deployed, folded
"
        ),
        "{said}"
    );
    assert!(
        said.contains("    folding  positions deployed, folded\nrests on\n"),
        "{said}"
    );
}

/// A domain's summary line says its variations are each design's to
/// choose, not alternatives behind it.
#[test]
fn a_domains_summary_line_says_its_variations_are_each_designs() {
    let report = cad_vocab::api::brief::print::printed(&checked(KIT2), None).unwrap();
    assert!(
        report.contains(
            "\ndomain  outline: every connection fixed; 2 variations, each design's to choose (kit.beam.fixed; kit.beam.folding)\n"
        ),
        "{report}"
    );
    // a design's is as it was
    let design = cad_vocab::api::brief::print::printed(&checked(&made("neither")), None).unwrap();
    assert!(
        design.contains(
            "\ndesign  outline: every connection fixed; 2 alternatives not chosen behind them, private (neither.beam.fixed; neither.beam.folding)\n"
        ),
        "{design}"
    );
}

// ---------------------------------------------------------------------------
// A drawn design realises a path under a capability's variation as under an
// assembly's (receipt cad-core-093, answer 6, "what could break": realise).
// ---------------------------------------------------------------------------

/// The boat drawn with the folding beam, its two halves realising the
/// variation's parts by their paths under the capability.
const DRAWN_FOLDING: &str = "brief \"b.cad\"
tbd part :as hull :envelope 4000 mm 1000 mm 600 mm
tbd part :as float :envelope 3000 mm 400 mm 400 mm
tbd part :as half :envelope 400 mm 1200 mm 200 mm
hull instance :as hull-1
hull-1 ground
float instance :as float-1
half instance :as inner-1
half instance :as outer-1
realise boat.hull.hull :by hull-1
realise boat.float.float :by float-1
realise boat.beam.folding.inner :by inner-1
realise boat.beam.folding.outer :by outer-1
";

/// The boat drawn with the fixed beam.
const DRAWN_FIXED: &str = "brief \"b.cad\"
tbd part :as hull :envelope 4000 mm 1000 mm 600 mm
tbd part :as float :envelope 3000 mm 400 mm 400 mm
tbd part :as bar :envelope 400 mm 2400 mm 200 mm
hull instance :as hull-1
hull-1 ground
float instance :as float-1
bar instance :as bar-1
realise boat.hull.hull :by hull-1
realise boat.float.float :by float-1
realise boat.beam.fixed.bar :by bar-1
";

/// A drawn design checked with `brief` its brief, as `b.cad`.
fn drawn_with(brief: &str, design: &str) -> Report {
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("b.cad", brief);
    check(design, &lex)
}

/// Each drawn design realises its paths under the module's variation; one
/// drawing the folding beam stands in `folded`, one drawing the fixed beam
/// is told whose position `folded` is.
#[test]
fn a_drawn_design_realises_a_path_under_a_capabilitys_variation() {
    use cad_vocab::api::brief::realise::judged;
    let brief = boat();
    let none = [("hull-1", [-2000.0, -500.0, -300.0], [2000.0, 500.0, 300.0])];
    let r = drawn_with(&brief, DRAWN_FOLDING);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let j = judged(&r, Some("folded"), &none).unwrap();
    assert!(j.frame().is_ok(), "{:?}", j.frame());
    let r = drawn_with(&brief, DRAWN_FIXED);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let j = judged(&r, Some("folded"), &none).unwrap();
    assert_eq!(
        j.frame(),
        Err("`folded` is a position of `boat.beam.folding`, which this design does not draw")
    );
    let j = judged(&r, Some("sailing"), &none).unwrap();
    assert!(j.frame().is_ok(), "{:?}", j.frame());
}

// ---------------------------------------------------------------------------
// cad-core-096, A2 (finding 3 of the proa's domain v2): a capability's
// interface placed on its other side while the part that carries it is not
// is said of its capability, never "its part" naming the module.
// ---------------------------------------------------------------------------

/// The ama standing, the beam's ama root placed on it; the ama beam that
/// carries the root has a `?` in its envelope.
const AFLOAT: &str = "define boat :kind product
define boat.sailing :kind state
define boat.ama :kind module :provides \"steadies the hull\"
define boat.ama.ama :kind part :envelope 3000 mm 400 mm 400 mm
define boat.ama.ama.ama-root :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
define boat.beam :kind module :provides \"joins the ama to the hull\"
define boat.beam.ama-root :kind interface :crosses load
connect boat.ama.ama.ama-root :to boat.beam.ama-root :as ama-root
define boat.beam.folding :kind alternative
define boat.beam.folding.ama-beam :kind part :envelope ? ? ?
connect boat.ama-root :carried-by boat.beam.folding.ama-beam :on bottom :at 0 mm 0 mm
choose boat.beam.folding :because \"it folds\"
";

#[test]
fn a_capabilitys_interface_placed_while_its_carrier_is_not_names_its_capability() {
    let r = checked(AFLOAT);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert_eq!(
        lines_with(&report, "  interface  "),
        vec![
            "interface         boat.beam.ama-root: placed, on `boat.ama.ama.ama-root`; its capability `boat.beam` is not: `boat.beam.folding.ama-beam` has a `?` in its envelope"
                .to_owned()
        ],
        "{report}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-097, S3 (receipt cad-core-096, B3): an interface carried by a
// part that lies inside another. The side is placed on the carrier's face,
// inside; its box stands outward from that face and is exempt from overlap
// with the part the carrier lies inside, and is checked to end within it.
// ---------------------------------------------------------------------------

/// A hull whose spine lies inside its skin, and the beam's root, the hull's
/// interface, carried by the spine on its back: the root's box runs across
/// the hull from the spine to the skin, and the beam lands just outside.
const INNER: &str = "define boat :kind product
define boat.sailing :kind state
define boat.hull :kind assembly
define boat.hull.skin :kind part :envelope 11900 mm 2440 mm 1890 mm
define boat.hull.spine :kind part :envelope 11500 mm 300 mm 1080 mm
define boat.hull.root :kind interface :offers face :on back :envelope 1250 mm 1070 mm 250 mm
define boat.beam :kind part :envelope 1000 mm 3000 mm 250 mm
define boat.beam.foot :kind interface :offers face :on front
connect boat.hull.spine :to boat.hull.skin :as spine-in-hull :inside :on bottom
connect boat.beam.foot :to boat.hull.root :as beam-root
connect boat.beam-root :carried-by boat.hull.spine :on back :at 0 mm 0 mm
";

#[test]
fn a_side_carried_by_a_part_inside_another_stands_within_it_and_overlaps_nothing() {
    let r = checked(INNER);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert!(
        report.contains(
            "  boat.hull.spine  x 200..11700  y 1070..1370  z 0..1080
  boat.beam  x 5450..6450  y 2440..5440  z 415..665
  boat.hull.root  x 5325..6575  y 1370..2440  z 415..665
  places            boat.spine-in-hull: boat.hull.spine
  places            boat.beam-root: boat.beam
  envelope          11900 mm 5440 mm 1890 mm
"
        ),
        "{report}"
    );
    assert!(!report.contains("overlap"), "{report}");
    assert!(!report.contains("outside"), "{report}");
}

/// Its box past the skin's face: an `outside` line, as a part inside is.
#[test]
fn a_carried_sides_box_past_the_part_its_carrier_lies_inside_is_reported() {
    let r = checked(&INNER.replace("1250 mm 1070 mm 250 mm", "1250 mm 1100 mm 250 mm"));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert!(
        report.contains(
            "  outside           boat.hull.root: past boat.hull.skin by 30 mm along its back\n"
        ),
        "{report}"
    );
    assert!(!report.contains("overlap"), "{report}");
}

/// Without its own box, the beam lands on the spine's face, inside the
/// skin, and that overlap is reported: true of the boxes as written.
#[test]
fn a_carried_side_with_no_box_brings_the_beam_to_the_spine_and_the_overlap_is_said() {
    let r = checked(&INNER.replace(" :envelope 1250 mm 1070 mm 250 mm", ""));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert!(
        report.contains("  boat.beam  x 5450..6450  y 1370..4370  z 415..665\n"),
        "{report}"
    );
    assert!(
        report.contains("  overlap           boat.hull.skin and boat.beam\n"),
        "{report}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-097, S4 (receipt cad-core-096, finding 4, as ruled): a carried
// side is not asked for its own `:on` where every carrier taken gives one;
// where both are said and differ, the carrier's governs and the match line
// names both.
// ---------------------------------------------------------------------------

/// The root saying no face of its own: the spine's carrier line says it.
#[test]
fn a_carried_side_is_not_asked_its_own_face_where_every_carrier_gives_one() {
    let r = checked(&INNER.replace(
        " :offers face :on back :envelope",
        " :offers face :envelope",
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert!(
        report.contains(
            "              matched so far: face on face, 1 to 1, rigid, nothing crosses; open: the size of `boat.beam.foot` is not said\n"
        ),
        "{report}"
    );
    assert!(!report.contains("sits on its part is not said"), "{report}");
    assert!(report.ends_with("open questions\n  none\n"), "{report}");
    assert!(
        report.contains("  boat.hull.root  x 5325..6575  y 1370..2440  z 415..665\n"),
        "{report}"
    );
}

/// A carrier that gives no face: the side is asked, as before.
#[test]
fn a_carried_side_is_asked_its_face_where_a_carrier_gives_none() {
    let brief = INNER
        .replace(
            " :offers face :on back :envelope",
            " :offers face :envelope",
        )
        .replace(
            "connect boat.beam-root :carried-by boat.hull.spine :on back :at 0 mm 0 mm\n",
            "connect boat.beam-root :carried-by boat.hull.spine\n",
        );
    let report = cad_vocab::api::brief::print::printed(&checked(&brief), None).unwrap();
    assert!(
        report.contains("`boat.hull.root`: where it sits on its part is not said yet (`:on`)"),
        "{report}"
    );
    assert!(
        report.contains("open: where `boat.hull.root` sits on its part is not said"),
        "{report}"
    );
}

/// Both said, and differing: the carrier's places it, and the match line
/// names both.
#[test]
fn where_a_carried_side_and_its_carrier_differ_the_carriers_governs_and_both_are_named() {
    let r = checked(&INNER.replace(
        " :offers face :on back :envelope",
        " :offers face :on top :envelope",
    ));
    let report = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    assert!(
        report.contains(
            "              matched so far: face on face, 1 to 1, rigid, nothing crosses; open: the size of `boat.beam.foot` is not said; `boat.hull.root` says it sits on its part's top, and `boat.hull.spine` carries it on its back, which governs\n"
        ),
        "{report}"
    );
    assert!(
        report.contains("  boat.hull.root  x 5325..6575  y 1370..2440  z 415..665\n"),
        "{report}"
    );
}
