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
    brief::{
        boxes::FromBoxes,
        concept::Concept,
        domain::{designs_of, nouns, started},
        print::{printed, printed_beside},
        realise::judged,
        sheet::sheets,
    },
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

/// A product state and a position sharing a last name (rulings on
/// cad-core-091, open question 1; cad-core-092): the product's state keeps
/// its bare name, and the position is named by its path under the root.
#[test]
fn a_product_state_keeps_its_bare_name_where_a_position_shares_it() {
    let shared = KIT.replacen(
        "define kit.sailing :kind state",
        "define kit.sailing :kind state\ndefine kit.folded :kind state",
        1,
    );
    let r = checked(&shared);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    // `:when folded` names the product's state; the position, its path
    let states: Vec<String> = arranged(&r).into_iter().map(|(s, _)| s).collect();
    assert_eq!(
        states,
        [
            "sailing",
            "sailing",
            "folded",
            "folded",
            "deployed",
            "beam.beam.folding.folded"
        ]
    );
    let by_path = shared.replace(":when folded", ":when beam.beam.folding.folded");
    let r = checked(&by_path);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    // the position declared first and named `:when folded` above: a product
    // state of that name declared after would change what the line names
    let r = checked(&format!("{KIT}define kit.folded :kind state\n"));
    assert_eq!(
        problems(&r),
        vec!["brief: line 26: `kit.folded` shares its last name with `kit.beam.beam.folding.folded`, and a line above names it `:when folded`: declare both before any line names either".to_owned()]
    );
    // the product's state declared first and named above: a position of
    // that name declared after changes nothing it names
    let first = "define kit :kind domain\ndefine kit.folded :kind state\nlimit kit.external-envelope.length :at-most ? mm :when folded\n";
    let r = checked(&KIT.replacen("define kit :kind domain\n", first, 1));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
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

// ---------------------------------------------------------------------------
// Slice 4: positions as arrangements. For each variation a design takes,
// one arrangement for each of its positions, holding what is said in every
// state and what is said `:when` that position; not crossed with the
// product's states or with each other. A statement `:when` a position of a
// variation the design does not take is not judged, and says so in one line.
// A connection every line of which holds only in one variation's positions
// is that variation's own.
// ---------------------------------------------------------------------------

/// The kit as a design, its figures given: the hull, the float, the fixed
/// bar 2400 mm across, the folding beam two halves of 1200 mm; the folded
/// width limited to 2500 mm. `choose` is added by each case.
const BOAT: &str = "define boat :kind product
define boat.sailing :kind state
define boat.hull :kind module :provides \"floats the crew\"
define boat.hull.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define boat.float :kind module :provides \"steadies the hull\"
define boat.float.float :kind part :envelope 3000 mm 400 mm 400 mm
define boat.beam :kind module :provides \"joins the float to the hull\"
define boat.beam.beam :kind assembly
connect boat.beam.beam :to boat.hull.hull :as beam-root
connect boat.float.float :to boat.beam.beam :as float-root
define boat.beam.beam.fixed :kind alternative
define boat.beam.beam.fixed.bar :kind part :envelope 400 mm 2400 mm 200 mm
connect boat.beam-root :carried-by boat.beam.beam.fixed.bar :on back :from front
connect boat.float-root :carried-by boat.beam.beam.fixed.bar :on bottom :from top
define boat.beam.beam.folding :kind alternative
define boat.beam.beam.folding.deployed :kind state
define boat.beam.beam.folding.folded :kind state
define boat.beam.beam.folding.inner :kind part :envelope 400 mm 1200 mm 200 mm
define boat.beam.beam.folding.outer :kind part :envelope 400 mm 1200 mm 200 mm
connect boat.beam-root :carried-by boat.beam.beam.folding.inner :on back :from front
connect boat.float-root :carried-by boat.beam.beam.folding.outer :on bottom :from top
connect boat.beam.beam.folding.outer :to boat.beam.beam.folding.inner :as hinge :on back :from front
connect boat.hinge :turned 180 deg :about x :on top :from bottom :when folded
limit boat.external-envelope.width :at-most 2500 mm :when folded
require boat.float.float :locked-to boat.hull.hull :when sailing
";

const FOLDING: &str = "choose boat.beam.beam.folding :because \"it folds to trailer\"\n";
const FIXED: &str = "choose boat.beam.beam.fixed :because \"it is simplest\"\n";

/// Each arrangement by its state and the alternatives it takes, by last name.
fn arranged(r: &Report) -> Vec<(String, Vec<String>)> {
    concept(r)
        .arrangements()
        .iter()
        .map(|a| {
            (
                a.state().to_owned(),
                a.taking()
                    .iter()
                    .map(|t| t.rsplit('.').next().unwrap().to_owned())
                    .collect(),
            )
        })
        .collect()
}

fn pairs(all: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    all.iter()
        .map(|(s, t)| ((*s).to_owned(), t.iter().map(|x| (*x).to_owned()).collect()))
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

/// A design that chose the folding beam is judged in each of its
/// positions, each holding what is said in every state and what is said
/// when in that position; the product's state beside them.
#[test]
fn a_design_that_chose_the_folding_beam_is_judged_in_each_position() {
    let r = checked(&format!("{BOAT}{FOLDING}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        arranged(&r),
        pairs(&[
            ("sailing", &["folding"]),
            ("deployed", &["folding"]),
            ("folded", &["folding"]),
        ])
    );
    let report = printed(&r, None).unwrap();
    eprintln!("{report}");
    assert!(section(&report, "not judged").is_none(), "{report}");
    // the folded limit is judged in `folded` alone
    let folded = concept(&r)
        .arrangements()
        .iter()
        .find(|a| a.state() == "folded")
        .unwrap();
    assert_eq!(folded.verdicts().len(), 1);
    for a in concept(&r)
        .arrangements()
        .iter()
        .filter(|a| a.state() != "folded")
    {
        assert!(a.verdicts().is_empty(), "{}", a.state());
    } // each position a sheet of its own
    let names: Vec<String> = sheets(concept(&r)).into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        ["sailing--folding", "deployed--folding", "folded--folding"]
    );
}

/// A design that chose the fixed beam is not judged in `folded`: no
/// arrangement in either of the folding beam's positions, and each
/// statement outside the folding beam said only `:when folded` reads, in one
/// line, which variation it holds with and which the design takes; the
/// folding beam's own lines (its hinge) are left unsaid (rulings on
/// cad-core-091, open question 2). Its folded-width limit is no longer "not
/// met".
#[test]
fn a_design_that_chose_the_fixed_beam_is_not_judged_in_folded() {
    let r = checked(&format!("{BOAT}{FIXED}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(arranged(&r), pairs(&[("sailing", &["fixed"])]));
    let report = printed(&r, None).unwrap();
    eprintln!("{report}");
    assert_eq!(
        section(&report, "not judged"),
        Some(
            "not judged
  limit boat.external-envelope.width :at-most 2500 mm :when folded: held only with boat.beam.beam.folding; this design takes boat.beam.beam.fixed
"
        ),
        "{report}"
    );
    assert!(!report.contains("not met"), "{report}");
    // the folding beam deleted with its positions and its lines: nothing
    // left to say
    let deleted: String = BOAT
        .lines()
        .filter(|l| !l.contains("folding") && !l.contains("hinge") && !l.contains(":when folded"))
        .map(|l| format!("{l}\n"))
        .collect();
    let r = checked(&format!("{deleted}{FIXED}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert!(section(&printed(&r, None).unwrap(), "not judged").is_none());
}

/// A design that has chosen neither weighs both: the product's state with
/// each, and the folding beam's positions with the folding beam alone.
#[test]
fn a_design_that_chose_neither_has_the_positions_with_their_variation_alone() {
    let r = checked(BOAT);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        arranged(&r),
        pairs(&[
            ("sailing", &["fixed"]),
            ("sailing", &["folding"]),
            ("deployed", &["folding"]),
            ("folded", &["folding"]),
        ])
    );
    assert!(section(&printed(&r, None).unwrap(), "not judged").is_none());
}

/// A rudder that kicks up, a second capability with positions of its own.
const RUDDER: &str = "define boat.rudder :kind module :provides \"steers\"
define boat.rudder.rudder :kind assembly
connect boat.rudder.rudder :to boat.hull.hull :as rudder-root
define boat.rudder.rudder.kick-up :kind alternative
define boat.rudder.rudder.kick-up.raised :kind state
define boat.rudder.rudder.kick-up.down :kind state
define boat.rudder.rudder.kick-up.blade :kind part :envelope 300 mm 50 mm 900 mm
connect boat.rudder-root :carried-by boat.rudder.rudder.kick-up.blade :on right :from left
choose boat.rudder.rudder.kick-up :because \"it lifts over the ground\"
";

/// Two capabilities with positions give their sum, not their product: each
/// position judged by itself with the rest of the product as it always
/// stands, and no pairing named.
#[test]
fn two_capabilities_with_positions_give_their_sum() {
    let r = checked(&format!("{BOAT}{FOLDING}{RUDDER}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let both: &[&str] = &["folding", "kick-up"];
    assert_eq!(
        arranged(&r),
        pairs(&[
            ("sailing", both),
            ("deployed", both),
            ("folded", both),
            ("raised", both),
            ("down", both),
        ])
    );
}

/// A connection every line of which holds only in the folding beam's
/// positions is that variation's own: not one the fixed beam is faulted for
/// not carrying (the proa's `ama-stow`, receipt cad-core-090, answer 2 (e)).
#[test]
fn a_connection_held_only_in_one_variations_positions_is_its_own() {
    let stow = "connect kit.float.float :to kit.beam.beam.folding.outer :as float-stow :on top :from bottom :when folded\n";
    let r = checked(&format!("{KIT}{stow}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, None).unwrap();
    assert!(
        !report.contains("do not carry the same connections"),
        "{report}"
    );
    // held in every state as well, it is public: the fixed beam does not carry it
    let every = stow.replace(" :when folded", "");
    let r = checked(&format!("{KIT}{every}"));
    let report = printed(&r, None).unwrap();
    assert!(
        report.contains(
            "`kit.beam.beam`'s alternatives do not carry the same connections (`kit.beam.beam.fixed` does not carry `kit.float-stow`)"
        ),
        "{report}"
    );
}

/// A drawn design of the boat: the hull, the float and the fixed bar, every
/// part a placeholder, each realising its path.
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
realise boat.beam.beam.fixed.bar :by bar-1
";

/// A drawn design checked with `brief` its brief, as `b.cad`.
fn drawn_with(brief: &str, design: &str) -> Report {
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("b.cad", brief);
    check(design, &lex)
}

/// The float's verdict, drawn where the brief's boxes put it, in `state`.
fn float_in(brief: &str, design: &str, state: &str) -> FromBoxes {
    let r = drawn_with(brief, design);
    let b = concept_of_brief(brief);
    let float = b
        .arrangements()
        .iter()
        .find(|a| a.state() == state)
        .and_then(|a| {
            a.boxes()
                .into_iter()
                .find(|(p, ..)| *p == "boat.float.float")
        })
        .map(|(_, lo, hi)| (lo, hi))
        .expect("the float placed");
    let hull = b
        .arrangements()
        .iter()
        .find(|a| a.state() == state)
        .and_then(|a| a.boxes().into_iter().find(|(p, ..)| *p == "boat.hull.hull"))
        .map(|(_, lo, hi)| (lo, hi))
        .unwrap();
    // the drawing's frame: the hull's middle at the origin
    let mid = |lo: [f64; 3], hi: [f64; 3]| [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
    let o = mid(hull.0, hull.1);
    let at = |v: [f64; 3]| [0, 1, 2].map(|i| v[i] - o[i]);
    let drawn = vec![
        ("hull-1", at(hull.0), at(hull.1)),
        ("float-1", at(float.0), at(float.1)),
    ];
    let j = judged(&r, Some(state), &drawn).expect("the design realises its brief");
    j.verdicts()
        .iter()
        .find(|(s, ..)| s.starts_with("realise boat.float.float"))
        .map(|(_, v, _)| v.clone())
        .expect("the float judged")
}

fn concept_of_brief(brief: &str) -> Concept {
    concept(&checked(brief)).clone()
}

/// "Every state" is the product's states and the positions of the
/// variations taken (cad-core-060's rule, read so by cad-core-091): a
/// movement allowed when sailing is no state's own where the design takes
/// the fixed beam, whose only state is sailing, so what it carries is judged
/// at its station; where the brief takes the folding beam, also deployed and
/// folded, it is sailing's own, and the float is free to move when sailing.
#[test]
fn every_state_takes_in_the_positions_taken() {
    let turn = "connect boat.float-root :allows turn :about y :when sailing\n";
    let fixed = format!("{BOAT}{FIXED}{turn}");
    assert!(checked(&fixed).problems().is_empty());
    assert_eq!(
        float_in(&fixed, DRAWN_FIXED, "sailing"),
        FromBoxes::Met(0.0)
    );
    // the same, the folding beam weighed beside it: in the arrangement
    // taking the fixed beam, the folding beam's positions are not its states
    let weighed = format!("{BOAT}{turn}");
    assert_eq!(
        float_in(&weighed, DRAWN_FIXED, "sailing"),
        FromBoxes::Met(0.0)
    );
}

/// The same boat drawn with the folding beam.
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
realise boat.beam.beam.folding.inner :by inner-1
realise boat.beam.beam.folding.outer :by outer-1
";

/// A drawn design's state is matched to a position by its last name, as to
/// a product state: one drawing the folding beam in `folded` stands in the
/// brief's `folded`; one drawing the fixed beam has no `folded`, and is
/// told whose position it is; a last name two states share names neither.
#[test]
fn a_drawn_state_is_matched_to_a_position_by_its_last_name() {
    let none = [("hull-1", [-2000.0, -500.0, -300.0], [2000.0, 500.0, 300.0])];
    let r = drawn_with(BOAT, DRAWN_FOLDING);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let j = judged(&r, Some("folded"), &none).unwrap();
    assert!(j.frame().is_ok(), "{:?}", j.frame());
    let r = drawn_with(BOAT, DRAWN_FIXED);
    let j = judged(&r, Some("folded"), &none).unwrap();
    assert_eq!(
        j.frame(),
        Err("`folded` is a position of `boat.beam.beam.folding`, which this design does not draw")
    );
    let j = judged(&r, Some("aground"), &none).unwrap();
    assert_eq!(
        j.frame(),
        Err("the brief has no state `aground` (its states: sailing, deployed, folded)")
    );
    // two states of one last name: the drawn state names neither alone
    let both = BOAT
        .replacen(
            "define boat.beam.beam.fixed.bar :kind part",
            "define boat.beam.beam.fixed.folded :kind state\ndefine boat.beam.beam.fixed.bar :kind part",
            1,
        )
        .replace(":when folded", ":when beam.beam.folding.folded");
    assert!(
        checked(&both).problems().is_empty(),
        "{:?}",
        problems(&checked(&both))
    );
    let r = drawn_with(&both, DRAWN_FOLDING);
    let j = judged(&r, Some("folded"), &none).unwrap();
    assert_eq!(
        j.frame(),
        Err(
            "the brief has two states whose last name is `folded`, `boat.beam.beam.fixed.folded` and `boat.beam.beam.folding.folded`: a drawn state is matched by its last name, and this one names neither alone"
        )
    );
}

// ---------------------------------------------------------------------------
// cad-core-092, slice 1: the comparison by variation (receipt cad-core-090,
// answer 4; the owner's ruling of 2026-12-16: "when a design chooses one
// variation, then that's the current design decision: the comparison doesn't
// then do anything"). The domain's kinds and statements that belong to a
// variation are compared only where the design takes it; the totals count
// the domain's common kinds and those of the variations taken; nothing is
// said of the others.
// ---------------------------------------------------------------------------

const KIT_FILE: &str = "../domains/kit_v1.cad";

/// A design made from the kit, as the start text gives it, under `name`.
fn made(name: &str) -> String {
    KIT.replace("kit.", &format!("{name}.")).replacen(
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

/// The report's domain section: its line, and the lines under it.
fn domain_section(report: &str) -> String {
    let start = report.find("\ndomain  kit").expect("a domain section") + 1;
    let mut lines = report[start..].lines();
    let mut out = format!("{}\n", lines.next().unwrap());
    for l in lines.take_while(|l| l.starts_with("  ")) {
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// The design beside the kit: its domain section, and its line in the
/// `domain` tool's list of designs.
fn beside_kit(design: &str) -> (String, String) {
    let (r, kit) = (checked(design), checked(KIT));
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let report = printed_beside(&r, None, Some(&kit)).unwrap();
    let listed = designs_of(&[("boats/b.cad", &r, Some(&kit))], &[]);
    (domain_section(&report), listed)
}

/// Chose a variation the domain has: every kind of the common part and of
/// the variation taken is here, and the other variation is not spoken of,
/// kept or deleted.
#[test]
fn a_design_that_chose_the_folding_beam_is_compared_with_it_alone() {
    let chose = "choose folds.beam.beam.folding :because \"it folds to trailer\"\n";
    let (kept, listed) = beside_kit(&format!("{}{chose}", made("folds")));
    assert_eq!(
        kept,
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      folds.beam.beam.folding, the domain's variation of folds.beam.beam
"
    );
    assert!(
        listed.contains("folds  boats/b.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 0 depart\n"),
        "{listed}"
    );
    // the fixed beam deleted: the same
    let deleted = without(&format!("{}{chose}", made("folds")), &["beam.beam.fixed"]);
    assert_eq!(beside_kit(&deleted).0, kept);
}

/// Chose the fixed beam: the folding beam's parts, hinge, positions and the
/// limit held only when folded are not compared, kept or deleted.
#[test]
fn a_design_that_chose_the_fixed_beam_is_compared_with_it_alone() {
    let chose = "choose fixed.beam.beam.fixed :because \"it is simplest\"\n";
    let (kept, listed) = beside_kit(&format!("{}{chose}", made("fixed")));
    assert_eq!(
        kept,
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      fixed.beam.beam.fixed, the domain's variation of fixed.beam.beam
"
    );
    assert!(
        listed.contains(": outline; 0 left out, 0 its own, 0 depart\n"),
        "{listed}"
    );
    let deleted = without(
        &format!("{}{chose}", made("fixed")),
        &["beam.beam.folding", "hinge", ":when folded"],
    );
    assert_eq!(beside_kit(&deleted).0, kept);
}

/// Chose none yet: the domain's variations here, each compared.
#[test]
fn a_design_that_chose_none_has_each_of_the_domains_variations_compared() {
    let (section, _) = beside_kit(&made("neither"));
    assert_eq!(
        section,
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  not chosen neither.beam.beam: the domain's 2 variations (fixed, folding) are here, each compared
"
    );
}

/// A variation of its own: the domain's common kinds are counted, its
/// variations are not, and the design's variation is its own.
#[test]
fn a_design_with_a_variation_of_its_own_counts_the_common_kinds_alone() {
    let own = format!(
        "{}define own.beam.beam.telescopic :kind alternative
define own.beam.beam.telescopic.tube :kind part :envelope ? ? ?
connect own.beam-root :carried-by own.beam.beam.telescopic.tube :on back :from front
connect own.float-root :carried-by own.beam.beam.telescopic.tube :on bottom :from top :at ? ?
choose own.beam.beam.telescopic :because \"it slides\"
",
        without(
            &made("own"),
            &[
                "beam.beam.fixed",
                "beam.beam.folding",
                "hinge",
                ":when folded"
            ]
        )
    );
    let (section, listed) = beside_kit(&own);
    assert_eq!(
        section,
        "domain  kit (../domains/kit_v1.cad): 9 of its 9 kinds here, 0 left out, 2 this design's own, 0 depart
  chose      own.beam.beam.telescopic, this design's own variation of own.beam.beam
  its own    own.beam.beam.telescopic, own.beam.beam.telescopic.tube
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
"
    );
    assert!(
        listed.contains(": outline; 0 left out, 2 its own, 0 depart\n"),
        "{listed}"
    );
}

/// Silent on the capability: its common kinds left out, the domain's
/// variations named once, as guidance, and not counted.
#[test]
fn a_design_silent_on_a_capability_is_given_the_domains_variations_once() {
    let silent = without(
        &made("silent"),
        &[
            "beam.beam",
            "beam-root",
            "float-root",
            "hinge",
            ":when folded",
        ],
    );
    let (section, listed) = beside_kit(&silent);
    assert_eq!(
        section,
        "domain  kit (../domains/kit_v1.cad): 6 of its 9 kinds here, 3 left out, 0 this design's own, 0 depart
  left out   silent.beam.beam, silent.beam-root, silent.float-root: the domain's; this design has none
  variations silent.beam.beam: the domain's 2 (fixed, folding); this design has none of them
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
"
    );
    assert!(
        listed.contains(": outline; 3 left out, 0 its own, 0 depart\n"),
        "{listed}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-092, slice 2: a domain's variations are each design's to choose,
// not an open question; they are judged each alone and not crossed, so the
// cap on combinations does not apply to a domain. A design's unchosen
// alternatives stay crossed and capped.
// ---------------------------------------------------------------------------

/// The lines of the report's section headed `heading`, less the heading.
fn lines_of(report: &str, heading: &str) -> Vec<String> {
    section(report, heading)
        .map(|s| s.lines().skip(1).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// In a domain, which variation is each design's to choose: said under
/// "each design gives it", not under open questions.
#[test]
fn a_domains_variations_are_each_designs_to_choose_not_an_open_question() {
    let r = checked(KIT);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, None).unwrap();
    let chooses = "  `kit.beam.beam`: which variation, each design chooses it (kit.beam.beam.fixed; kit.beam.beam.folding)";
    assert!(
        lines_of(&report, "each design gives it").contains(&chooses.to_owned()),
        "{report}"
    );
    assert_eq!(lines_of(&report, "open questions"), ["  none"], "{report}");
    // a design made from it still has the choice open
    let design = printed(&checked(&made("neither")), None).unwrap();
    assert!(
        lines_of(&design, "open questions").contains(
            &"  `neither.beam.beam`: which alternative is not chosen yet, a private choice (neither.beam.beam.fixed; neither.beam.beam.folding)".to_owned()
        ),
        "{design}"
    );
}

/// Five capabilities of two variations each, as a domain or as a design.
fn five(kind: &str) -> String {
    let mut out = format!(
        "define five :kind {kind}\ndefine five.sailing :kind state\ndefine five.hull :kind module :provides \"floats\"\ndefine five.hull.hull :kind part :envelope 4000 mm 1000 mm 600 mm\n"
    );
    for m in ["beam", "rudder", "rig", "board", "seat"] {
        out.push_str(&format!(
            "define five.{m} :kind module :provides \"the {m}\"
define five.{m}.{m} :kind assembly
connect five.{m}.{m} :to five.hull.hull :as {m}-root
define five.{m}.{m}.plain :kind alternative
define five.{m}.{m}.plain.p :kind part :envelope 100 mm 100 mm 100 mm
connect five.{m}-root :carried-by five.{m}.{m}.plain.p :on top :from bottom
define five.{m}.{m}.fancy :kind alternative
define five.{m}.{m}.fancy.f :kind part :envelope 100 mm 100 mm 100 mm
connect five.{m}-root :carried-by five.{m}.{m}.fancy.f :on top :from bottom
"
        ));
    }
    out
}

/// A domain of five two-way capabilities, refused before (32 combinations,
/// the cap 16), checks: each variation is judged alone, ten arrangements,
/// not thirty-two.
#[test]
fn a_domain_of_five_two_way_capabilities_checks_each_variation_alone() {
    let r = checked(&five("domain"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let all = arranged(&r);
    assert_eq!(all.len(), 10, "{all:?}");
    for (state, taking) in &all {
        assert_eq!(state, "sailing");
        assert_eq!(taking.len(), 1, "{taking:?}");
    }
    let report = printed(&r, None).unwrap();
    eprintln!("{report}");
    assert!(
        lines_of(&report, "each design gives it").contains(
            &"  `five.seat.seat`: which variation, each design chooses it (five.seat.seat.plain; five.seat.seat.fancy)".to_owned()
        ),
        "{report}"
    );
    assert_eq!(lines_of(&report, "open questions"), ["  none"], "{report}");
}

/// A design's unchosen alternatives stay crossed and capped: the same five,
/// as a design, refused in the same words as before.
#[test]
fn a_designs_unchosen_alternatives_stay_crossed_and_capped() {
    let r = checked(&five("product"));
    assert_eq!(
        problems(&r),
        vec!["brief: line 47: `five` has 32 combinations of alternatives not chosen, and at most 16 are weighed at once: choose an alternative of one assembly first".to_owned()]
    );
    // one chosen: 16, crossed
    let r = checked(&format!(
        "{}choose five.seat.seat.plain :because \"it is cheapest\"\n",
        five("product")
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(arranged(&r).len(), 16);
}

// ---------------------------------------------------------------------------
// cad-core-092, slice 3: the start text is unchanged, every variation, none
// chosen; `nouns` shows each capability's variations and each variation's
// positions.
// ---------------------------------------------------------------------------

/// A design started from the kit has every variation, none chosen, and its
/// positions under the variation whose they are.
#[test]
fn the_start_text_has_every_variation_none_chosen() {
    let text = started(&checked(KIT), "skiff", KIT_FILE, None).unwrap();
    assert_eq!(text, made("skiff").replace("limit   ", "limit "));
    assert!(!text.contains("choose"), "{text}");
    let r = checked(&text);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
}

/// A domain's nouns name each capability's variations, each with its
/// positions, as `:when` takes them; a domain with none has no such section.
#[test]
fn nouns_show_each_capabilitys_variations_and_their_positions() {
    let said = nouns(&checked(KIT), None).unwrap();
    assert_eq!(
        section(&said, "variations"),
        Some(
            "variations
  kit.beam.beam, of beam: each design chooses one
    fixed  no positions
    folding  positions deployed, folded
"
        ),
        "{said}"
    );
    // before what each statement rests on
    assert!(
        said.contains("    folding  positions deployed, folded\nrests on\n"),
        "{said}"
    );
    let plain = without(
        KIT,
        &["alternative", "beam.beam.f", "hinge", ":when folded"],
    );
    let said = nouns(&checked(&plain), None).unwrap();
    assert!(section(&said, "variations").is_none(), "{said}");
}
