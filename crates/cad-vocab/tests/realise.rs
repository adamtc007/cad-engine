//! `realise <path> :by <instances or mates>` (cad-core-058; rulings on
//! cad-core-057, option A): a drawn design says which box of its brief each
//! of its instances realises, and for a connection which instances or mates
//! make it. Refused at check, with no kernel (C0097): a path that is no
//! part, assembly or connection of the brief; a name that is no instance or
//! mate; an instance realising two paths; a count that is not the part's
//! `:off`; two alternatives of one assembly drawn; a connection's foot that
//! lands on what does not realise one of its ends, or crosses into a third.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

/// A small product: a hull with a pod on its back, and a beam of two
/// alternatives, each a row of two, joined to the hull by a pair of
/// sockets the alternative's part carries.
const BRIEF: &str = "define p :kind product
define p.open :kind state
define p.shut :kind state
define p.hulls :kind module :provides \"floats\"
define p.hulls.hull :kind part :envelope 1000 mm 200 mm 100 mm
define p.hulls.hull.pod :kind part :envelope 400 mm 100 mm 50 mm
define p.beam :kind assembly
define p.beam.twin :kind alternative
define p.beam.twin.half :kind part :envelope 50 mm 300 mm 50 mm :off 2 :spaced 600 mm :along length
define p.beam.solid :kind alternative
define p.beam.solid.bar :kind part :envelope 50 mm 600 mm 50 mm :off 2 :spaced 600 mm :along length
connect p.hulls.hull.pod :to p.hulls.hull :as pod-joint :on back :from front
connect p.beam :to p.hulls.hull :as sockets
connect p.sockets :carried-by p.beam.twin.half :on top :from bottom
connect p.sockets :carried-by p.beam.solid.bar :on top :from bottom
limit p.external-envelope.length :at-most 1000 mm
";

/// The drawing: the hull's body, its pod mated on, two halves each on a
/// seat on the body's deck; every part a placeholder.
const DESIGN: &str = "brief \"b.cad\"
tbd part :as body :envelope 1000 mm 200 mm 100 mm
body expose :kind face :as back
body expose :kind face :as deck-a
body expose :kind face :as deck-b
tbd part :as pod :envelope 400 mm 100 mm 50 mm
pod expose :kind face :as front
tbd part :as half :envelope 50 mm 300 mm 50 mm
half expose :kind face :as under
tbd part :as seat :envelope 50 mm 50 mm 20 mm
seat expose :kind face :as base
seat expose :kind face :as top
body instance :as body-1
body-1 ground
pod instance :as pod-1
pod-1 place :at 300 mm 200 mm 0 mm
pod-1.front body-1.back mate :as pod-on-body
seat instance :as seat-a
seat-a place :at 200 mm 0 mm 100 mm
seat-a.base body-1.deck-a mate :as seat-a-on-deck
seat instance :as seat-b
seat-b place :at 800 mm 0 mm 100 mm
seat-b.base body-1.deck-b mate :as seat-b-on-deck
half instance :as half-a
half-a place :at 200 mm 0 mm 120 mm
half-a.under seat-a.top mate :as half-a-on-seat
half instance :as half-b
half-b place :at 800 mm 0 mm 120 mm
half-b.under seat-b.top mate :as half-b-on-seat
realise p.hulls.hull :by body-1
realise p.hulls.hull.pod :by pod-1
realise p.beam.twin.half :by half-a half-b
realise p.pod-joint :by pod-on-body
realise p.sockets :copy 1 :by seat-a
realise p.sockets :copy 2 :by seat-b
";

fn with(brief: &str, design: &str) -> Report {
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("b.cad", brief);
    check(design, &lex)
}

fn errors(r: &Report) -> Vec<String> {
    r.problems()
        .iter()
        .filter(|p| p.is_error())
        .map(|p| {
            format!(
                "{} {} (line {})",
                p.kind.code(),
                p.kind.message(),
                p.loc.line
            )
        })
        .collect()
}

/// The design with `from` replaced by `to`, checked: its first refusal,
/// every error a C0097 (a foot on an instance the change left realising
/// nothing is refused after it).
fn refused(from: &str, to: &str) -> String {
    assert!(DESIGN.contains(from), "{from}");
    let r = with(BRIEF, &DESIGN.replacen(from, to, 1));
    let e = errors(&r);
    assert!(!e.is_empty(), "{from} -> {to}: nothing refused");
    assert!(e.iter().all(|e| e.starts_with("C0097 ")), "{e:?}");
    e[0].clone()
}

/// The drawing maps onto the brief and checks clean: each instance with the
/// box it stands in, a row's copies in the order written.
#[test]
fn the_design_realises_its_brief_and_checks_clean() {
    let r = with(BRIEF, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let got: Vec<(&str, Vec<(String, String)>)> = r
        .realisations()
        .iter()
        .map(|x| (x.text(), x.instances().to_vec()))
        .collect();
    let pair = |i: &str, l: &str| (i.to_owned(), l.to_owned());
    assert_eq!(
        got,
        [
            (
                "realise p.hulls.hull :by body-1",
                vec![pair("body-1", "p.hulls.hull")]
            ),
            (
                "realise p.hulls.hull.pod :by pod-1",
                vec![pair("pod-1", "p.hulls.hull.pod")]
            ),
            (
                "realise p.beam.twin.half :by half-a half-b",
                vec![
                    pair("half-a", "p.beam.twin.half[1]"),
                    pair("half-b", "p.beam.twin.half[2]")
                ]
            ),
            ("realise p.pod-joint :by pod-on-body", vec![]),
            (
                "realise p.sockets :copy 1 :by seat-a",
                vec![pair("seat-a", "p.sockets[1]")]
            ),
            (
                "realise p.sockets :copy 2 :by seat-b",
                vec![pair("seat-b", "p.sockets[2]")]
            ),
        ]
    );
}

/// A path that is no part, assembly or connection of the brief.
#[test]
fn a_path_not_in_the_brief_is_refused() {
    let e = refused("realise p.hulls.hull :by", "realise p.hulls.keel :by");
    assert!(
        e.starts_with("C0097 brief: realise: `p.hulls.keel` is no path of the brief"),
        "{e}"
    );
    let e = refused("realise p.hulls.hull :by", "realise p.hulls :by");
    assert!(
        e.contains("`p.hulls` is a module: a design realises a part, an assembly, an interface or a connection"),
        "{e}"
    );
}

/// A name that is no instance or mate; a mate for a part.
#[test]
fn a_name_not_drawn_is_refused() {
    let e = refused(":by body-1", ":by body-2");
    assert!(
        e.contains("`body-2` is no instance or mate of this design"),
        "{e}"
    );
    let e = refused(":by pod-1", ":by pod-on-body");
    assert!(
        e.contains("`pod-on-body` is a mate, and a part is realised by instances"),
        "{e}"
    );
}

/// An instance realises one path.
#[test]
fn an_instance_realising_two_paths_is_refused() {
    let e = refused(":copy 2 :by seat-b", ":copy 2 :by seat-b pod-1");
    assert!(
        e.contains(
            "`pod-1` realises `p.hulls.hull.pod` already (line 31): an instance realises one path"
        ),
        "{e}"
    );
}

/// A part several off takes as many instances, or one with `:copy`.
#[test]
fn a_count_not_the_part_s_off_is_refused() {
    let e = refused(":by half-a half-b", ":by half-a");
    assert!(
        e.contains("`p.beam.twin.half` is 2 off, and `:by` names 1"),
        "{e}"
    );
    let e = refused(":by half-a half-b", ":copy 3 :by half-a");
    assert!(
        e.contains("`p.beam.twin.half` is 2 off: `:copy 3` is none of them"),
        "{e}"
    );
    let e = refused(
        "realise p.hulls.hull :by body-1",
        "realise p.hulls.hull :copy 1 :by body-1",
    );
    assert!(
        e.contains("`p.hulls.hull` is one off: `:copy` names one of several"),
        "{e}"
    );
    let e = refused(
        "realise p.sockets :copy 1 :by seat-a",
        "realise p.sockets :by seat-a",
    );
    assert!(
        e.contains("`p.sockets` joins rows of 2: say which copy it is"),
        "{e}"
    );
    // a copy in its own line is the same as in the row's
    let r = with(
        BRIEF,
        &DESIGN.replace(
            "realise p.beam.twin.half :by half-a half-b",
            "realise p.beam.twin.half :copy 2 :by half-b\nrealise p.beam.twin.half :copy 1 :by half-a",
        ),
    );
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
}

/// One design draws one alternative of an assembly.
#[test]
fn two_alternatives_of_one_assembly_are_refused() {
    let design = DESIGN
        .replace(
            "body-1 ground",
            "body-1 ground\ntbd part :as bar :envelope 50 mm 600 mm 50 mm\nbar instance :as bar-a\nbar-a place :at 0 mm 0 mm 500 mm\nbar instance :as bar-b\nbar-b place :at 600 mm 0 mm 500 mm",
        )
        .replace(
            "realise p.pod-joint",
            "realise p.beam.solid.bar :by bar-a bar-b\nrealise p.pod-joint",
        );
    let r = with(BRIEF, &design);
    let e = errors(&r);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(
        e[0].contains("`p.beam.solid` and `p.beam.twin` (line 37) are alternatives of `p.beam`: a design draws one"),
        "{e:?}"
    );
}

/// A connection's feet land on what realises its ends, copy by copy, and
/// nowhere else.
#[test]
fn a_foot_landing_elsewhere_is_refused() {
    // the seat of copy 1 under the half of copy 2
    let e = refused(
        "realise p.beam.twin.half :by half-a half-b",
        "realise p.beam.twin.half :by half-b half-a",
    );
    assert!(
        e.contains("`p.sockets`: copy 1's foot `half-a-on-seat` lands on `half-a`, which is `p.beam.twin.half[2]`"),
        "{e}"
    );
    // the pod joint made by a mate between the halves and the seats
    let e = refused(
        "realise p.pod-joint :by pod-on-body",
        "realise p.pod-joint :by half-a-on-seat",
    );
    assert!(
        e.contains("`p.pod-joint`: it crosses into `p.beam.twin.half`: its foot `half-a-on-seat` lands on `half-a`"),
        "{e}"
    );
    // a seat mated to the pod, which the sockets do not join
    let design = DESIGN
        .replace(
            "pod expose :kind face :as front",
            "pod expose :kind face :as front\npod expose :kind face :as side",
        )
        .replace(
            "seat-b.base body-1.deck-b mate :as seat-b-on-deck",
            "seat-b.base pod-1.side mate :as seat-b-on-pod",
        );
    let r = with(BRIEF, &design);
    let e = errors(&r);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(
        e[0].contains("`p.sockets`: it crosses into `p.hulls.hull.pod`: its foot `seat-b-on-pod` lands on `pod-1`"),
        "{e:?}"
    );
    // an instance that realises nothing
    let e = refused("realise p.hulls.hull.pod :by pod-1\n", "");
    assert!(
        e.contains("`p.pod-joint`: its foot `pod-on-body` lands on `pod-1`, which realises no path of the brief"),
        "{e}"
    );
}

/// `realise` needs a brief, and is a design's line.
#[test]
fn realise_without_a_brief_is_refused() {
    let r = check(
        &DESIGN.replace("brief \"b.cad\"\n", ""),
        &Lexicon::base().unwrap(),
    );
    let e = errors(&r);
    assert!(
        e.iter()
            .all(|e| e.contains("a design realises a path of its brief, and brings none in")),
        "{e:?}"
    );
    assert_eq!(e.len(), 6, "{e:?}");
}

// ---------------------------------------------------------------------------
// Judged on a build (cad-core-058 slice 3): each realised instance inside its
// box at its place, in the brief's frame from the instance realising its
// first box; the alternative drawn; not drawn; answering to no path.
// ---------------------------------------------------------------------------

use cad_vocab::api::brief::{boxes::FromBoxes, realise::judged};

/// The instances' boxes as a build in `open` would give them, in the
/// drawing's frame (the body's middle at the origin): the pod and half a
/// where the brief puts them, half b 20 high, and one stray instance.
fn drawn() -> Vec<(&'static str, [f64; 3], [f64; 3])> {
    vec![
        ("body-1", [-500.0, -100.0, -50.0], [500.0, 100.0, 50.0]),
        ("pod-1", [-200.0, 100.0, -25.0], [200.0, 200.0, 25.0]),
        ("seat-a", [-325.0, -25.0, 50.0], [-275.0, 25.0, 70.0]),
        ("seat-b", [275.0, -25.0, 50.0], [325.0, 25.0, 70.0]),
        ("half-a", [-325.0, -150.0, 50.0], [-275.0, 150.0, 100.0]),
        ("half-b", [275.0, -150.0, 70.0], [325.0, 150.0, 120.0]),
        ("stray", [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
    ]
}

#[test]
fn each_realised_instance_is_held_inside_its_box_at_its_place() {
    let r = with(BRIEF, DESIGN);
    let j = judged(&r, Some("open"), &drawn()).expect("the design realises its brief");
    // the frame: from the body, realising the brief's first box
    assert_eq!(j.frame(), Ok([500.0, 100.0, 50.0]));
    assert_eq!(j.root(), "`body-1`, realising `p.hulls.hull`");
    let got: Vec<(&str, &FromBoxes)> = j
        .verdicts()
        .iter()
        .map(|(s, v, _)| (s.as_str(), v))
        .collect();
    assert_eq!(
        got,
        [
            ("realise p.hulls.hull :by body-1", &FromBoxes::Met(0.0)),
            ("realise p.hulls.hull.pod :by pod-1", &FromBoxes::Met(0.0)),
            (
                "realise p.beam.twin.half[1] :by half-a",
                &FromBoxes::Met(0.0)
            ),
            (
                "realise p.beam.twin.half[2] :by half-b",
                &FromBoxes::NotMet {
                    figure: 20.0,
                    by: 20.0
                }
            ),
        ]
    );
    assert_eq!(
        j.verdicts()[3].2.as_deref(),
        Some(
            "outside its box by 20 mm up z (drawn z 120..170; box z 100..150); it stands on `p.sockets`'s fittings, whose height the brief does not carry yet (a connection's envelope follows)"
        )
    );
    assert_eq!(j.draws(), ["p.beam.twin; solid not drawn"]);
    assert_eq!(j.not_drawn(), ["p.beam.solid", "p.beam.solid.bar"]);
    assert_eq!(j.unanswered(), ["stray"]);
}

/// A state the brief does not have, or a design that draws none, places no
/// box: every verdict not yet testable, with why; the frame not taken.
#[test]
fn a_state_the_brief_lacks_is_not_yet_testable() {
    let r = with(BRIEF, DESIGN);
    let j = judged(&r, Some("aground"), &drawn()).unwrap();
    assert_eq!(
        j.frame(),
        Err("the brief has no state `aground` (its states: open, shut)")
    );
    assert!(j.verdicts().iter().all(
        |(_, v, _)| matches!(v, FromBoxes::NotYetTestable(w) if w.contains("no state `aground`"))
    ));
    let j = judged(&r, None, &drawn()).unwrap();
    assert!(
        j.frame()
            .unwrap_err()
            .starts_with("the design draws no state")
    );
    // nothing realises the first box: no frame, so nothing is placed
    let r = with(
        BRIEF,
        &DESIGN.replace("realise p.hulls.hull :by body-1\n", ""),
    );
    assert!(
        errors(&r).iter().all(|e| e.contains("realises no path")),
        "{:?}",
        errors(&r)
    );
}

/// What is drawn under a section (cad-core-058; ruling 6 on cad-core-057):
/// a realise line whose path rests on a statement resting on it, its own or
/// one above it; a connection's by the line that makes it, not by the line's
/// first end.
#[test]
fn what_is_drawn_under_a_section_rests_on_its_line_or_one_above_it() {
    use cad_vocab::api::brief::realise::drawn_under;
    let brief = BRIEF
        .replace(
            "define p.beam.twin :kind alternative",
            "define p.beam.twin :kind alternative :rests-on \"4.2\"",
        )
        .replace(
            "connect p.hulls.hull.pod :to p.hulls.hull :as pod-joint :on back :from front",
            "connect p.hulls.hull.pod :to p.hulls.hull :as pod-joint :on back :from front :rests-on \"4.1\"",
        );
    let r = with(&brief, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let lines = |section: &str| -> Vec<(u32, String)> {
        drawn_under(&r, section)
            .into_iter()
            .map(|(l, t, files)| {
                assert!(files.is_empty(), "placeholders: no part file");
                (l, t)
            })
            .collect()
    };
    // the halves, under twin-jointed
    assert_eq!(
        lines("4.2"),
        [(32, "realise p.beam.twin.half :by half-a half-b".to_owned())]
    );
    // the pod joint, by the line that makes it; not the pod, its first end
    assert_eq!(
        lines("4"),
        [
            (32, "realise p.beam.twin.half :by half-a half-b".to_owned()),
            (33, "realise p.pod-joint :by pod-on-body".to_owned())
        ]
    );
    assert!(lines("2").is_empty());
}

/// In a state where a connection allows a movement (ruling 1 on
/// cad-core-058), what is carried across it is free to move and its box
/// cannot say where it stands: not yet testable. What stands on the first
/// box by connections that hold still is judged as before.
#[test]
fn a_part_carried_across_a_connection_free_to_move_is_not_yet_testable() {
    let brief = format!("{BRIEF}connect p.sockets :allows turn :about z :when shut\n");
    let r = with(&brief, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let verdicts = |state: &str| -> Vec<(String, FromBoxes)> {
        judged(&r, Some(state), &drawn())
            .unwrap()
            .verdicts()
            .iter()
            .map(|(s, v, _)| (s.clone(), v.clone()))
            .collect()
    };
    let free = FromBoxes::NotYetTestable(
        "free to move in this state: across `p.sockets`, which allows turn about z".to_owned(),
    );
    assert_eq!(
        verdicts("shut"),
        [
            (
                "realise p.hulls.hull :by body-1".to_owned(),
                FromBoxes::Met(0.0)
            ),
            (
                "realise p.hulls.hull.pod :by pod-1".to_owned(),
                FromBoxes::Met(0.0)
            ),
            (
                "realise p.beam.twin.half[1] :by half-a".to_owned(),
                free.clone()
            ),
            ("realise p.beam.twin.half[2] :by half-b".to_owned(), free),
        ]
    );
    // open, the sockets hold still: half b is 20 high, as before
    assert!(matches!(verdicts("open")[3].1, FromBoxes::NotMet { .. }));
}

/// A drawing of an alternative the brief has set aside by `choose` is not
/// met, with the choice's reason (ruling 3 on cad-core-058); the rest is
/// judged against the boxes of the alternative chosen. `prefer` alone is no
/// fault.
#[test]
fn a_drawing_of_an_alternative_set_aside_is_not_met_and_one_not_preferred_is_no_fault() {
    let chosen = format!("{BRIEF}choose p.beam.solid :because \"one bar is stiffer\"\n");
    let r = with(&chosen, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let j = judged(&r, Some("open"), &drawn()).unwrap();
    let why =
        "the brief set `p.beam.twin` aside: it chose `p.beam.solid`, because one bar is stiffer";
    let got: Vec<(&str, &FromBoxes, Option<&str>)> = j
        .verdicts()
        .iter()
        .map(|(s, v, w)| (s.as_str(), v, w.as_deref()))
        .collect();
    assert_eq!(
        got,
        [
            (
                "realise p.hulls.hull :by body-1",
                &FromBoxes::Met(0.0),
                None
            ),
            (
                "realise p.hulls.hull.pod :by pod-1",
                &FromBoxes::Met(0.0),
                None
            ),
            (
                "realise p.beam.twin.half[1] :by half-a",
                &FromBoxes::SetAside,
                Some(why)
            ),
            (
                "realise p.beam.twin.half[2] :by half-b",
                &FromBoxes::SetAside,
                Some(why)
            ),
        ]
    );
    assert_eq!(j.frame(), Ok([500.0, 100.0, 50.0]));
    // preferred the other way: no fault, judged as before
    let preferred = format!("{BRIEF}prefer p.beam.solid\n");
    let r = with(&preferred, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let j = judged(&r, Some("open"), &drawn()).unwrap();
    assert_eq!(j.verdicts()[2].1, FromBoxes::Met(0.0));
    assert!(matches!(j.verdicts()[3].1, FromBoxes::NotMet { .. }));
}

/// The brief with the sockets' size said (cad-core-060): each 50 by 50 and
/// 20 high, standing on the hull's deck under each half.
fn with_sockets_sized() -> String {
    BRIEF.replace(
        "connect p.beam :to p.hulls.hull :as sockets\n",
        "connect p.beam :to p.hulls.hull :as sockets :envelope 50 mm 50 mm 20 mm\n",
    )
}

/// Fittings that realise a connection with an envelope are judged inside
/// its box, all of one copy's in that copy's box, as a part's instances are
/// inside theirs (cad-core-060). What stands on the connection now stands
/// off by its height: half b, seated on its fitting, is met; half a, drawn
/// on the deck, is not, by the 20 mm the brief now carries, and nothing is
/// said of a height the brief does not carry.
#[test]
fn fittings_realising_a_connection_are_judged_inside_its_box() {
    let brief = with_sockets_sized();
    let r = with(&brief, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let j = judged(&r, Some("open"), &drawn()).unwrap();
    let got: Vec<(&str, &FromBoxes, Option<&str>)> = j
        .verdicts()
        .iter()
        .map(|(s, v, w)| (s.as_str(), v, w.as_deref()))
        .collect();
    assert_eq!(
        got,
        [
            (
                "realise p.hulls.hull :by body-1",
                &FromBoxes::Met(0.0),
                None
            ),
            (
                "realise p.hulls.hull.pod :by pod-1",
                &FromBoxes::Met(0.0),
                None
            ),
            (
                "realise p.beam.twin.half[1] :by half-a",
                &FromBoxes::NotMet {
                    figure: 20.0,
                    by: 20.0
                },
                Some("outside its box by 20 mm up z (drawn z 100..150; box z 120..170)")
            ),
            (
                "realise p.beam.twin.half[2] :by half-b",
                &FromBoxes::Met(0.0),
                None
            ),
            (
                "realise p.sockets[1] :by seat-a",
                &FromBoxes::Met(0.0),
                None
            ),
            (
                "realise p.sockets[2] :by seat-b",
                &FromBoxes::Met(0.0),
                None
            ),
        ]
    );
    // a fitting drawn taller than the connection's box is outside it
    let mut tall = drawn();
    tall[3] = ("seat-b", [275.0, -25.0, 50.0], [325.0, 25.0, 80.0]);
    let j = judged(&r, Some("open"), &tall).unwrap();
    assert_eq!(
        j.verdicts()[5],
        (
            "realise p.sockets[2] :by seat-b".to_owned(),
            FromBoxes::NotMet {
                figure: 10.0,
                by: 10.0
            },
            Some("outside its box by 10 mm up z (drawn z 100..130; box z 100..120)".to_owned())
        )
    );
}

/// Where the connection allows a movement, what is carried across it is
/// free to move; its own box stands on the part it lands on, which holds
/// still, so its fittings are judged.
#[test]
fn a_connection_s_fittings_stand_with_the_part_it_lands_on() {
    let brief = format!(
        "{}connect p.sockets :allows turn :about z :when shut\n",
        with_sockets_sized()
    );
    let r = with(&brief, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let j = judged(&r, Some("shut"), &drawn()).unwrap();
    let got: Vec<(&str, &FromBoxes)> = j
        .verdicts()
        .iter()
        .map(|(s, v, _)| (s.as_str(), v))
        .collect();
    let free = FromBoxes::NotYetTestable(
        "free to move in this state: across `p.sockets`, which allows turn about z".to_owned(),
    );
    assert_eq!(
        got[2..],
        [
            ("realise p.beam.twin.half[1] :by half-a", &free),
            ("realise p.beam.twin.half[2] :by half-b", &free),
            ("realise p.sockets[1] :by seat-a", &FromBoxes::Met(0.0)),
            ("realise p.sockets[2] :by seat-b", &FromBoxes::Met(0.0)),
        ]
    );
}

/// A saddle on ways that slide in every state, and an arm on a pivot that
/// turns only when stowed (the owner's ruling of 2026-12-05: "free to move"
/// is a state's own movement).
const SLIDES: &str = "define m :kind product
define m.working :kind state
define m.stowed :kind state
define m.bed :kind part :envelope 1000 mm 200 mm 100 mm
define m.saddle :kind part :envelope 200 mm 200 mm 50 mm
define m.arm :kind part :envelope 50 mm 50 mm 300 mm
connect m.saddle :to m.bed :as ways :on top :from bottom :at -200 mm 0 mm :allows slide :about x
connect m.arm :to m.saddle :as pivot :on top :from bottom
connect m.pivot :allows turn :about y :when stowed
";

const SLID: &str = "brief \"b.cad\"
tbd part :as bed-body :envelope 1000 mm 200 mm 100 mm
tbd part :as saddle-body :envelope 200 mm 200 mm 50 mm
tbd part :as arm-body :envelope 50 mm 50 mm 300 mm
bed-body instance :as bed-1
bed-1 ground
saddle-body instance :as saddle-1
arm-body instance :as arm-1
realise m.bed :by bed-1
realise m.saddle :by saddle-1
realise m.arm :by arm-1
";

/// What a connection carries is free to move, and not judged, only where
/// it allows the movement in that state and not in every state. The ways
/// slide in every state: the saddle is drawn at a station, which its
/// landing says, and is judged there. The pivot turns only when stowed: the
/// arm is free to move then, and judged when working.
#[test]
fn free_to_move_only_in_a_state_whose_own_movement_it_is() {
    let r = with(SLIDES, SLID);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let drawn = [
        ("bed-1", [0.0, 0.0, 0.0], [1000.0, 200.0, 100.0]),
        ("saddle-1", [200.0, 0.0, 100.0], [400.0, 200.0, 150.0]),
        ("arm-1", [275.0, 75.0, 150.0], [325.0, 125.0, 450.0]),
    ];
    let verdicts = |state: &str| -> Vec<(String, FromBoxes)> {
        judged(&r, Some(state), &drawn)
            .unwrap()
            .verdicts()
            .iter()
            .map(|(s, v, _)| (s.clone(), v.clone()))
            .collect()
    };
    let met = |s: &str| (s.to_owned(), FromBoxes::Met(0.0));
    assert_eq!(
        verdicts("working"),
        [
            met("realise m.bed :by bed-1"),
            met("realise m.saddle :by saddle-1"),
            met("realise m.arm :by arm-1"),
        ]
    );
    assert_eq!(
        verdicts("stowed"),
        [
            met("realise m.bed :by bed-1"),
            met("realise m.saddle :by saddle-1"),
            (
                "realise m.arm :by arm-1".to_owned(),
                FromBoxes::NotYetTestable(
                    "free to move in this state: across `m.pivot`, which allows turn about y"
                        .to_owned()
                )
            ),
        ]
    );
}

/// The lathe's brief (the app's test of 2026-12-03): its slideways (z1, the
/// cross-slide's ways, z2) and the table's bearing move in every state, so
/// what they carry is judged at the station their landings say. A design
/// drawn exactly at the brief's boxes is met in every state.
#[test]
fn the_lathe_s_brief_judges_what_its_slideways_carry() {
    let brief = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/toolroom-lathe-brief.cad"),
    )
    .expect("the lathe's brief");
    let carried = [
        ("bed", "toolroom-lathe.bed"),
        ("saddle", "toolroom-lathe.main-saddle"),
        ("slide", "toolroom-lathe.rotary-cross-slide.slide"),
        ("table", "toolroom-lathe.rotary-cross-slide.flush-table"),
        ("rear", "toolroom-lathe.rear-carriage"),
    ];
    let mut design = "brief \"b.cad\"\ntbd part :as body :envelope 10 mm 10 mm 10 mm\n".to_owned();
    for (i, _) in carried {
        design.push_str(&format!("body instance :as {i}-1\n"));
    }
    design.push_str("bed-1 ground\n");
    for (i, p) in carried {
        design.push_str(&format!("realise {p} :by {i}-1\n"));
    }
    let r = with(&brief, &design);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let c = r.concept().expect("the brief");
    for state in [
        "turning",
        "milling",
        "large-wheel-grinding",
        "small-tool-grinding",
        "orienting",
    ] {
        // drawn where the brief's boxes stand in the state
        let a = c
            .arrangements()
            .iter()
            .find(|a| a.state() == state)
            .unwrap();
        let boxes = a.boxes();
        let drawn: Vec<(&str, [f64; 3], [f64; 3])> = carried
            .iter()
            .map(|(i, p)| {
                let (_, lo, hi) = boxes.iter().find(|(l, ..)| l == p).unwrap();
                (
                    match *i {
                        "bed" => "bed-1",
                        "saddle" => "saddle-1",
                        "slide" => "slide-1",
                        "table" => "table-1",
                        _ => "rear-1",
                    },
                    *lo,
                    *hi,
                )
            })
            .collect();
        let j = judged(&r, Some(state), &drawn).unwrap();
        for (s, v, _) in j.verdicts() {
            println!("{state}: {s}: {v:?}");
            assert_eq!(*v, FromBoxes::Met(0.0), "{state}: {s}");
        }
        assert_eq!(j.verdicts().len(), 5, "{state}");
    }
}

// ---------------------------------------------------------------------------
// A brief's interface tied to the drawn one (cad-core-071 slice 3; answer 7
// of cad-core-069): `realise <interface> :by <instance>.<interface>`, in copy
// order or one with `:copy n`; refused where the instance does not realise
// the side's part (or its copy), where the drawn interface's kind is not the
// side's `:offers`, where the count named is not the side's. A mate that
// realises a click joins two drawn interfaces realising its two sides.
// ---------------------------------------------------------------------------

/// A hull with two seats on its deck, two beams each with a socket under
/// it, one click.
const CLICK_BRIEF: &str = "define p :kind product
define p.hull :kind part :envelope 1000 mm 200 mm 100 mm
define p.hull.seat :kind interface :offers face :on top :off 2 :spaced 600 mm :along length :envelope 50 mm 50 mm 20 mm
define p.beam :kind part :envelope 50 mm 300 mm 50 mm :off 2 :spaced 600 mm :along length
define p.beam.socket :kind interface :offers face :on bottom :envelope 50 mm 50 mm 20 mm
connect p.beam.socket :to p.hull.seat :as beam-seats
";

/// The drawing, on the platform's pattern: placeholders, each instance
/// placed by hand on its pending mate, each drawn box and interface saying
/// what of the brief it realises.
const CLICK_DESIGN: &str = "brief \"b.cad\"
tbd part :as body :envelope 1000 mm 200 mm 100 mm
body expose :kind face :as deck-a
body expose :kind face :as deck-b
body expose :kind axis :as keel
body expose :kind face :as stern
tbd part :as half :envelope 50 mm 300 mm 50 mm
half expose :kind face :as under
body instance :as body-1
body-1 ground
half instance :as half-a
half-a place :at 175 mm -50 mm 140 mm
half-a.under body-1.deck-a mate :as half-a-on-deck
half instance :as half-b
half-b place :at 775 mm -50 mm 140 mm
half-b.under body-1.deck-b mate :as half-b-on-deck
half instance :as half-c
half-c place :at 400 mm -50 mm 300 mm
half-c.under body-1.stern mate :as half-c-on-stern
realise p.hull :by body-1
realise p.beam :by half-a half-b
realise p.hull.seat :by body-1.deck-a body-1.deck-b
realise p.beam.socket :by half-a.under half-b.under
realise p.beam-seats :copy 1 :by half-a-on-deck
realise p.beam-seats :copy 2 :by half-b-on-deck
";

/// The click's design with `from` replaced by `to`: its first refusal, a
/// C0097.
fn click_refused(from: &str, to: &str) -> String {
    assert!(CLICK_DESIGN.contains(from), "{from}");
    let r = with(CLICK_BRIEF, &CLICK_DESIGN.replacen(from, to, 1));
    let e = errors(&r);
    assert!(!e.is_empty(), "{from} -> {to}: nothing refused");
    assert!(e.iter().all(|e| e.starts_with("C0097 ")), "{e:?}");
    e[0].clone()
}

/// The right interfaces: each drawn interface with the side's copy it
/// realises, in copy order.
#[test]
fn a_drawn_interface_realises_its_side() {
    let r = with(CLICK_BRIEF, CLICK_DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let got: Vec<(&str, Vec<(String, String)>)> = r
        .realisations()
        .iter()
        .map(|x| (x.text(), x.instances().to_vec()))
        .collect();
    let pair = |i: &str, l: &str| (i.to_owned(), l.to_owned());
    assert_eq!(
        got[2..4],
        [
            (
                "realise p.hull.seat :by body-1.deck-a body-1.deck-b",
                vec![
                    pair("body-1.deck-a", "p.hull.seat[1]"),
                    pair("body-1.deck-b", "p.hull.seat[2]")
                ]
            ),
            (
                "realise p.beam.socket :by half-a.under half-b.under",
                vec![
                    pair("half-a.under", "p.beam[1].socket"),
                    pair("half-b.under", "p.beam[2].socket")
                ]
            ),
        ]
    );
    // one of several by its copy
    let one = CLICK_DESIGN.replace(
        "realise p.hull.seat :by body-1.deck-a body-1.deck-b",
        "realise p.hull.seat :copy 1 :by body-1.deck-a\nrealise p.hull.seat :copy 2 :by body-1.deck-b",
    );
    let r = with(CLICK_BRIEF, &one);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
}

/// A drawn interface of another kind than the side offers.
#[test]
fn a_drawn_interface_of_the_wrong_kind_is_refused() {
    let e = click_refused(
        ":by body-1.deck-a body-1.deck-b",
        ":by body-1.deck-a body-1.keel",
    );
    assert!(
        e.contains("`p.hull.seat`: `body-1.keel` is an axis, and `p.hull.seat` offers a face"),
        "{e}"
    );
}

/// A count that is not the side's, in all.
#[test]
fn a_count_not_the_side_s_is_refused() {
    let e = click_refused(":by body-1.deck-a body-1.deck-b", ":by body-1.deck-a");
    assert!(
        e.contains("`p.hull.seat` is 2 off, and `:by` names 1: an interface several off takes the drawn interfaces in copy order, or one with `:copy n`"),
        "{e}"
    );
}

/// The instance does not realise the side's part, or its copy; a name
/// that is no drawn interface.
#[test]
fn a_drawn_interface_on_another_part_is_refused() {
    let e = click_refused(
        ":by half-a.under half-b.under",
        ":by half-b.under half-a.under",
    );
    assert!(
        e.contains("`p.beam.socket`: `half-b.under` is on `half-b`, which realises `p.beam[2]`, and `p.beam[1].socket` stands on `p.beam[1]`"),
        "{e}"
    );
    let e = click_refused(
        ":by half-a.under half-b.under",
        ":by half-a.under body-1.stern",
    );
    assert!(
        e.contains("`body-1.stern` is on `body-1`, which realises `p.hull`, and `p.beam[2].socket` stands on `p.beam[2]`"),
        "{e}"
    );
    let e = click_refused(":by half-a.under half-b.under", ":by half-a.under half-b");
    assert!(
        e.contains(
            "`half-b` is no drawn interface: an interface is realised by `<instance>.<interface>`"
        ),
        "{e}"
    );
    let e = click_refused(
        ":by half-a.under half-b.under",
        ":by half-a.under half-b.over",
    );
    assert!(e.contains("`half-b`'s part offers no `over`"), "{e}");
}

/// A mate that realises a click joins two drawn interfaces that realise
/// its two sides, of its copy.
#[test]
fn a_mate_that_realises_no_side_is_refused() {
    let e = click_refused(
        "realise p.beam-seats :copy 1 :by half-a-on-deck",
        "realise p.beam-seats :copy 1 :by half-c-on-stern",
    );
    assert!(
        e.contains("`p.beam-seats`: `half-c-on-stern` joins `half-c.under` and `body-1.stern`, which realise no side of `p.beam-seats`"),
        "{e}"
    );
    let e = click_refused(
        "realise p.beam-seats :copy 1 :by half-a-on-deck",
        "realise p.beam-seats :copy 1 :by half-b-on-deck",
    );
    assert!(
        e.contains("`p.beam-seats`: copy 1 is `p.beam[1].socket` to `p.hull.seat[1]`, and `half-b-on-deck` joins `p.beam[2].socket` to `p.hull.seat[2]`"),
        "{e}"
    );
}

/// On every build each realising interface is judged as an instance in its
/// box: a placeholder's has no site, and waits (Law 12).
#[test]
fn a_realising_interface_is_judged_at_its_site() {
    let r = with(CLICK_BRIEF, CLICK_DESIGN);
    let drawn = [
        ("body-1", [0.0, 0.0, 0.0], [1000.0, 200.0, 100.0]),
        ("half-a", [175.0, -50.0, 140.0], [225.0, 250.0, 190.0]),
        ("half-b", [775.0, -50.0, 140.0], [825.0, 250.0, 190.0]),
    ];
    let j = judged(&r, None, &drawn).unwrap();
    let said: Vec<(String, String)> = j
        .verdicts()
        .iter()
        .map(|(s, v, _)| (s.clone(), format!("{v:?}")))
        .collect();
    assert!(
        said.contains(&(
            "realise p.hull.seat[1] :by body-1.deck-a".to_owned(),
            "NotYetTestable(\"`body-1.deck-a` has no site: its part is a placeholder, whose interfaces are declared and not found (Law 12: never a guess)\")".to_owned()
        )),
        "{said:?}"
    );
    assert!(
        said.contains(&(
            "realise p.hull :by body-1".to_owned(),
            "Met(0.0)".to_owned()
        )),
        "{said:?}"
    );
}
