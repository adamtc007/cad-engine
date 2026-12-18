//! `:allows` rewritten as a joint's freedoms (cad-core-110 S1; T9's
//! definition of done, the `:allows` refactor planned, part (a); the owner,
//! 2026-12-16 21:35; rulings on cad-core-101, open question 1). The printer
//! (`--print flat|nested`) writes a brief that says `:allows` in the form
//! that replaces it, by one rule, case by case: on a connection, with
//! `:when`, beside a `:turned` position line, on a click, on an interface's
//! side, on a joint carried by a part. A use that maps to none of the cases
//! is left as written and listed with its line and why. A brief that says
//! no `:allows` is printed byte for byte.
//!
//! Each fixture is a small brief, a thing that could be made: a box and its
//! lid, in three states. No test reads `briefs/` or `domains/`
//! (cad-core-089).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    brief::print::{in_flat_form, in_nested_form, printed},
    check::{Report, check},
    lexicon::Lexicon,
};

/// A box and its lid, in three states.
const BOX: &str = "define t :kind product
define t.open :kind state
define t.shut :kind state
define t.stowed :kind state
define t.box :kind part :envelope 400 mm 400 mm 200 mm
define t.lid :kind part :envelope 400 mm 400 mm 20 mm
";

/// The box, its top an assembly carried by a part of each alternative.
const CARRIED: &str = "define t :kind product
define t.open :kind state
define t.shut :kind state
define t.stowed :kind state
define t.box :kind part :envelope 400 mm 400 mm 200 mm
define t.top :kind assembly
define t.top.plain :kind alternative
define t.top.plain.lid :kind part :envelope 400 mm 400 mm 20 mm
define t.top.split :kind alternative
define t.top.split.flap :kind part :envelope 400 mm 200 mm 20 mm
connect t.top :to t.box :as hinge
connect t.hinge :allows turn :about z :when open
connect t.hinge :carried-by t.top.plain.lid :on top :from bottom
connect t.hinge :carried-by t.top.split.flap :on top :from bottom :at 0 mm 100 mm
";

fn lex() -> Lexicon {
    Lexicon::base().unwrap()
}

fn checked(brief: &str) -> Report {
    check(brief, &lex())
}

fn problems(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

/// The brief printed flat, and each use left as written.
fn flat(brief: &str) -> (String, Vec<String>) {
    in_flat_form(brief, &lex())
}

/// Each case that maps: the brief as written, and as printed.
fn mapped() -> Vec<(&'static str, String, String)> {
    vec![
        (
            "on a connection, a turn in every state",
            format!("{BOX}connect t.lid :to t.box :as hinge :on top :from bottom :allows turn :about z\n"),
            format!(
                "{BOX}connect t.lid :to t.box :as hinge :freedoms 1 :on top :from bottom\ndefine t.hinge.turn :kind freedom :about height\n"
            ),
        ),
        (
            "on a connection, a slide: x is the length of the part moved against",
            format!("{BOX}connect t.lid :to t.box :as ways :on top :from bottom :allows slide :about x\n"),
            format!(
                "{BOX}connect t.lid :to t.box :as ways :freedoms 1 :on top :from bottom\ndefine t.ways.travel :kind freedom :along length\n"
            ),
        ),
        (
            "on a connection, a turn and a slide: two freedoms on the one direction",
            format!(
                "{BOX}connect t.lid :to t.box :as spigot :on top :from bottom :allows turn-and-slide :about y\n"
            ),
            format!(
                "{BOX}connect t.lid :to t.box :as spigot :freedoms 2 :on top :from bottom\ndefine t.spigot.turn :kind freedom :about width\ndefine t.spigot.travel :kind freedom :along width\n"
            ),
        ),
        (
            "with `:when`: the line becomes the freedom, held in each other state but where it is let go",
            format!(
                "{BOX}connect t.lid :to t.box :as hinge :on top :from bottom :rests-on \"2\"\nconnect t.hinge :allows turn :about z :when open :rests-on \"2.1\" :chosen \"lifted to fill\"\nconnect t.hinge :released :when stowed\n"
            ),
            format!(
                "{BOX}connect t.lid :to t.box :as hinge :freedoms 1 :on top :from bottom :rests-on \"2\"\ndefine t.hinge.turn :kind freedom :about height :rests-on \"2.1\" :chosen \"lifted to fill\"\nrequire t.hinge.turn :held :when shut\nconnect t.hinge :released :when stowed\n"
            ),
        ),
        (
            "beside a `:turned` position line: its value there, held, every box where it stood",
            format!(
                "{BOX}connect t.lid :to t.box :as hinge :on top :from bottom\nconnect t.hinge :allows turn :about z :when open\nconnect t.hinge :turned 90 deg :about z :when shut :chosen \"a quarter round\"\n"
            ),
            format!(
                "{BOX}connect t.lid :to t.box :as hinge :freedoms 1 :on top :from bottom\ndefine t.hinge.turn :kind freedom :about height\nrequire t.hinge.turn :held :when stowed\nrequire t.hinge.turn :held :at 90 deg :when shut :chosen \"a quarter round\"\n"
            ),
        ),
        (
            "on a click: the click is the joint; each side loses `:allows`, its axis in its own part's extents",
            format!(
                "{BOX}define t.box.seat :kind interface :offers face :on top :allows turn :about z\ndefine t.lid.foot :kind interface :offers face :on bottom :allows turn :about z\nconnect t.lid.foot :to t.box.seat :as pivot :allows turn :about z\n"
            ),
            format!(
                "{BOX}define t.box.seat :kind interface :offers face :on top :about height\ndefine t.lid.foot :kind interface :offers face :on bottom :about height\nconnect t.lid.foot :to t.box.seat :as pivot :freedoms 1\ndefine t.pivot.turn :kind freedom :about height\n"
            ),
        ),
        (
            "on an interface's side, its kind the cause: a taper said to turn",
            format!(
                "{BOX}define t.box.socket :kind interface :offers taper :on top :allows turn :about z\ndefine t.lid.shank :kind interface :offers taper :on bottom :allows turn :about z\nconnect t.lid.shank :to t.box.socket :as seat :allows turn :about z\n"
            ),
            format!(
                "{BOX}define t.box.socket :kind interface :offers taper :on top :about height\ndefine t.lid.shank :kind interface :offers taper :on bottom :about height\nconnect t.lid.shank :to t.box.socket :as seat :freedoms 1\ndefine t.seat.turn :kind freedom :about height\n"
            ),
        ),
        (
            "on a joint carried by a part: the carriers as written",
            CARRIED.to_owned(),
            CARRIED
                .replace(
                    "connect t.top :to t.box :as hinge\n",
                    "connect t.top :to t.box :as hinge :freedoms 1\n",
                )
                .replace(
                    "connect t.hinge :allows turn :about z :when open\n",
                    "define t.hinge.turn :kind freedom :about height\nrequire t.hinge.turn :held :when shut\nrequire t.hinge.turn :held :when stowed\n",
                ),
        ),
    ]
}

/// Each case that maps is printed by the rule, nothing left.
#[test]
fn each_case_of_the_rule_is_printed_so() {
    for (case, written, expected) in mapped() {
        let r = checked(&written);
        assert!(r.problems().is_empty(), "{case}: {:?}", problems(&r));
        let (text, left) = flat(&written);
        assert_eq!(text, expected, "{case}");
        assert!(left.is_empty(), "{case}: {left:?}");
    }
}

/// Read back, each print checks, says no `:allows`, and every box, each
/// connection's place and each limit is where the old lines put them: the
/// boxes' lines of the two reports are the same.
#[test]
fn each_print_reads_back_with_the_same_boxes() {
    let boxes = |report: &str| -> Vec<String> {
        report
            .lines()
            .filter(|l| {
                l.starts_with("boxes")
                    || (l.starts_with("  t.") && l.contains("  x "))
                    || l.starts_with("  places")
                    || l.starts_with("  envelope")
            })
            .map(str::to_owned)
            .collect()
    };
    for (case, written, _) in mapped() {
        let (text, _) = flat(&written);
        assert!(!text.contains(":allows"), "{case}: {text}");
        let r = checked(&text);
        assert!(r.problems().is_empty(), "{case}: {:?}", problems(&r));
        let was = printed(&checked(&written), None).unwrap();
        let is = printed(&r, None).unwrap();
        assert_eq!(boxes(&is), boxes(&was), "{case}");
    }
}

/// The taper said to turn: the rewritten joint states the turn as it was
/// said, and the report judges it, a true finding: a taper driven home is
/// fixed (the owner, 2026-12-16 20:11, answer 2).
#[test]
fn a_taper_said_to_turn_is_judged_by_the_report() {
    let taper = &mapped()[6];
    let (text, _) = flat(&taper.1);
    let report = printed(&checked(&text), None).unwrap();
    assert!(
        report.contains("    turn        a freedom about the box's height; found taken: not met, it is meant to be free here\n"),
        "{report}"
    );
    assert!(
        report.contains("a taper driven home is fixed, held one way along its axis"),
        "{report}"
    );
}

/// A use that maps to none of the cases is left as written, the whole
/// joint's lines with it, and listed with its line and why.
#[test]
fn a_use_that_maps_to_no_case_is_left_and_listed() {
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "a turn about where the joint lands does not put the part where the line put it",
            format!(
                "{BOX}define t.flap :kind part :envelope 100 mm 300 mm 20 mm\nconnect t.flap :to t.box :as flap-hinge :on top :from bottom :at 0 mm 50 mm\nconnect t.flap-hinge :allows turn :about z :when open\nconnect t.flap-hinge :turned 90 deg :about z :on top :from bottom :at 50 mm 0 mm :when shut\n"
            ),
            "not rewritten: line 9: connect t.flap-hinge :allows turn :about z :when open: in `shut`, `t.flap` would stand at x 50..350  y 200..300  z 200..220 where the old lines put it at x 100..400  y 150..250  z 200..220",
        ),
        (
            "a carrier turned in a state: a joint's value moves the part that carries it (cad-core-111 S3), and the flap would still stand elsewhere",
            format!(
                "{CARRIED}connect t.hinge :carried-by t.top.split.flap :turned 90 deg :about z :on top :from bottom :at 100 mm 0 mm :when shut\n"
            ),
            "not rewritten: line 12: connect t.hinge :allows turn :about z :when open: in `shut`, `t.top.split.flap` would stand at x 100..300  y 100..500  z 200..220 where the old lines put it at x 200..400  y 0..400  z 200..220",
        ),
        (
            "a landing of its own in a state, no turn",
            format!(
                "{BOX}connect t.lid :to t.box :as hinge :on top :from bottom\nconnect t.hinge :allows turn :about z :when open\nconnect t.hinge :on top :from bottom :at 100 mm 0 mm :when shut\n"
            ),
            "not rewritten: line 8: connect t.hinge :allows turn :about z :when open: line 9, `connect t.hinge :on top :from bottom :at 100 mm 0 mm :when shut`: `t.hinge` is placed in `shut` by a landing of its own; a joint's place in a state comes from its freedom's value, and no turn or slide that puts it there is said",
        ),
        (
            "the part moved against stands turned about another axis",
            format!(
                "{BOX}define t.base :kind part :envelope 400 mm 400 mm 400 mm\nconnect t.box :to t.base :as mount :turned 90 deg :about x :on top :from bottom\nconnect t.lid :to t.box :as hinge :on top :from bottom :allows turn :about z\n"
            ),
            "not rewritten: line 9: connect t.lid :to t.box :as hinge :on top :from bottom :allows turn :about z: `t.box`, the part moved against, stands turned about another axis in a state: its length, width and height are not the world's x, y and z there",
        ),
        (
            "the line that makes it is said in one state",
            format!(
                "{BOX}connect t.lid :to t.box :as hinge :on top :from bottom :allows turn :about z :when open\n"
            ),
            "not rewritten: line 7: connect t.lid :to t.box :as hinge :on top :from bottom :allows turn :about z :when open: the line that makes `t.hinge` is said `:when open`: a joint is made in every state, and this one is made in that state only",
        ),
    ];
    for (case, written, says) in cases {
        let r = checked(&written);
        assert!(r.problems().is_empty(), "{case}: {:?}", problems(&r));
        let (text, left) = flat(&written);
        assert_eq!(text, written, "{case}");
        assert_eq!(left, [says.to_owned()], "{case}");
        // the nested print says so too
        let (_, said) = in_nested_form(&written, &lex());
        assert!(said.contains(&says.to_owned()), "{case}: {said:?}");
    }
}

/// The nested print is the nested form of the flat print: the rewrite
/// first, then the nesting.
#[test]
fn the_nested_print_is_of_the_rewritten_brief() {
    for (case, written, _) in mapped() {
        let (text, _) = flat(&written);
        let (nested, said) = in_nested_form(&written, &lex());
        assert_eq!(nested, in_nested_form(&text, &lex()).0, "{case}");
        assert!(!nested.contains("allows"), "{case}: {nested}");
        assert!(
            said.iter().all(|s| !s.starts_with("not rewritten")),
            "{case}: {said:?}"
        );
    }
}

/// A brief that says no `:allows` is printed byte for byte, nothing listed:
/// the movement fixtures, each as written.
#[test]
fn a_brief_that_says_no_allows_is_printed_as_it_is() {
    for brief in [
        include_str!("movement/f1_folding_beam.cad"),
        include_str!("movement/f2_azimuth.cad"),
        include_str!("movement/f3_huron_head.cad"),
        include_str!("movement/f4_halyard.cad"),
        include_str!("movement/f5_cardan.cad"),
        include_str!("movement/f6_dog_clutch.cad"),
        include_str!("movement/contradiction_taper.cad"),
        include_str!("movement/hatch.cad"),
        BOX,
    ] {
        assert!(!brief.contains(":allows"));
        let (text, left) = flat(brief);
        assert_eq!(text, brief);
        assert!(left.is_empty(), "{left:?}");
    }
}

/// A hinge turned a half turn in one state and `?` in another, allowed to
/// turn in every state: in `shut` the old lines read the hinge not placed
/// (how far it is turned is `?`); so rewritten it reads not placed for
/// another reason. Not placed before and not placed after is the same
/// layout (rulings on cad-core-110, question 7), so the use maps.
#[test]
fn a_turn_not_placed_before_and_after_for_another_reason_is_the_same_layout() {
    let written = format!(
        "{BOX}connect t.lid :to t.box :as hinge :on top :from bottom :allows turn :about z\nconnect t.hinge :turned 180 deg :about z :on top :from bottom :when open\nconnect t.hinge :turned ? deg :about z :on top :from bottom :when shut\n"
    );
    let r = checked(&written);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let (text, left) = flat(&written);
    assert_eq!(left, Vec::<String>::new(), "{text}");
    assert!(!text.contains(":allows"), "{text}");
    assert!(text.contains(":freedoms 1"), "{text}");
    let after = checked(&text);
    assert!(
        after.problems().is_empty(),
        "{:?}\n{text}",
        problems(&after)
    );
}
