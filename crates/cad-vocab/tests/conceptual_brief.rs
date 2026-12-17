//! The conceptual level, first slice (T8.8, cad-core-047; rulings on
//! cad-core-046): a brief of nodes and the connections between them,
//! checked with no kernel. `define` states the product and its assemblies,
//! parts, alternatives and states by full path; `connect` joins one assembly
//! or part to another, directly; `prefer` marks an alternative as the
//! working assumption and `choose` settles one with its reason. The check
//! reports the tree, each connection `fixed` or `considered`, the design
//! `conceptual` or with its `outline`, and each part with no envelope or a
//! `?` in it as an open question. Nothing is built.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    brief::concept::{Concept, Holding, Stage},
    check::{Report, check},
    lexicon::Lexicon,
};

/// The proa's brief at the conceptual level, as the prompt rules it.
const PROA: &str = "define  proa :kind product
define  proa.sailing :kind state
define  proa.folding :kind state
define  proa.folded  :kind state
define  proa.main-hull :kind part :envelope 8000 mm 4100 mm ?
define  proa.ama       :kind part :envelope ? 550 mm ?
define  proa.main-beam :kind assembly
connect proa.main-beam :to proa.main-hull :as hull-socket
connect proa.hull-socket :allows turn :about z :when folding
connect proa.main-beam :to proa.ama :as ama-socket
connect proa.ama-socket :allows turn :about z :when folding
connect proa.ama :to proa.main-hull :as ama-clamp :when folded
define  proa.main-beam.twin :kind alternative
define  proa.main-beam.twin.beam :kind assembly :off 2
define  proa.main-beam.single :kind alternative
define  proa.main-beam.single.beam :kind assembly
prefer  proa.main-beam.twin
";

const CHOSEN: &str = "choose proa.main-beam.twin :because \"two thin beams fold under the deck\"\n";

fn checked(brief: &str) -> Report {
    check(brief, &Lexicon::base().expect("lexicon"))
}

fn problems(r: &Report) -> Vec<String> {
    r.problems()
        .iter()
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

fn concept(r: &Report) -> &Concept {
    r.concept()
        .expect("a brief checked alone reports its concept")
}

/// The brief checks clean, with no kernel; its tree is every node it
/// defines, by path and kind, in the tree's order.
#[test]
fn the_proa_s_conceptual_brief_checks_and_reads_as_a_tree() {
    let t = std::time::Instant::now();
    let r = checked(PROA);
    let took = t.elapsed();
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    println!("checked in {took:?}");
    assert_eq!(
        c.nodes(),
        [
            ("proa", "product"),
            ("proa.sailing", "state"),
            ("proa.folding", "state"),
            ("proa.folded", "state"),
            ("proa.main-hull", "part"),
            ("proa.ama", "part"),
            ("proa.main-beam", "assembly"),
            ("proa.main-beam.twin", "alternative"),
            ("proa.main-beam.twin.beam", "assembly"),
            ("proa.main-beam.single", "alternative"),
            ("proa.main-beam.single.beam", "assembly"),
        ]
    );
}

/// Its three connections, beam to hull, beam to ama and ama to hull, belong
/// to no alternative: each is `fixed`. A line on a connection's name with
/// `:when` is that connection in that state, not a connection of its own
/// (cad-core-048: the connections are named).
#[test]
fn three_connections_under_no_alternative_are_fixed() {
    let r = checked(PROA);
    let c = concept(&r);
    let got: Vec<((&str, &str), Holding)> = c
        .connections()
        .iter()
        .map(|k| (k.ends(), k.holding()))
        .collect();
    assert_eq!(
        got,
        [
            (("proa.main-beam", "proa.main-hull"), Holding::Fixed),
            (("proa.main-beam", "proa.ama"), Holding::Fixed),
            (("proa.ama", "proa.main-hull"), Holding::Fixed),
        ]
    );
}

/// Where the design stands is read from its public side (the owner's
/// ruling of 2026-12-03, cad-core-054-R1): two alternatives of the main
/// beam, neither chosen, behind the same connections (both sockets made to
/// the beam): `outline`, the choice private. Chosen, with its reason, the
/// other stays in the record.
#[test]
fn outline_with_alternatives_unchosen_behind_the_same_connections() {
    let r = checked(PROA);
    let c = concept(&r);
    assert_eq!(c.stage(), Stage::Outline);
    assert!(c.to_string().contains("design  outline: every connection fixed; 2 alternatives not chosen behind them, private (proa.main-beam.twin, preferred; proa.main-beam.single)"), "{c}");
    assert_eq!(
        c.unchosen(),
        ["proa.main-beam.twin", "proa.main-beam.single"]
    );
    assert_eq!(c.preferred(), ["proa.main-beam.twin"]);

    let r = checked(&format!("{PROA}{CHOSEN}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(c.stage(), Stage::Outline);
    assert!(c.unchosen().is_empty());
    assert_eq!(
        c.nodes().len(),
        11,
        "the alternative not chosen stays in the record"
    );
}

/// The two parts with a `?` in their envelopes are open questions; a part
/// with no envelope is one too; so is each connection whose landing is not
/// said (cad-core-048).
#[test]
fn a_part_with_a_question_mark_or_no_envelope_is_an_open_question() {
    let r = checked(PROA);
    assert_eq!(
        concept(&r).questions(),
        [
            "`proa.main-hull`: its envelope's height is `?`",
            "`proa.ama`: its envelope's length and height are `?`",
            "`proa.hull-socket`: where it lands is not said yet (`:on`, `:from`, `:at`)",
            "`proa.ama-socket`: where it lands is not said yet (`:on`, `:from`, `:at`)",
            "`proa.ama-clamp`: where it lands is not said yet (`:on`, `:from`, `:at`)",
            "`proa.main-beam`: which alternative is not chosen yet, a private choice (proa.main-beam.twin, preferred; proa.main-beam.single)",
            // made to the main beam, whose alternatives neither carry
            // (rulings on cad-core-054-R1, point 2; cad-core-055)
            "`proa.hull-socket` is made to `proa.main-beam`, and no alternative of it carries it (`:carried-by`)",
            "`proa.ama-socket` is made to `proa.main-beam`, and no alternative of it carries it (`:carried-by`)",
        ]
    );
    let r = checked(&PROA.replace(" :envelope 8000 mm 4100 mm ?", ""));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        concept(&r).questions()[0],
        "`proa.main-hull` has no envelope yet"
    );
}

/// A connection inside an alternative is `private` until its alternative
/// is chosen, then `fixed`; one inside the alternative not chosen is set
/// aside, kept in the record (cad-core-054-R1: `considered` is a connection
/// said undecided).
#[test]
fn a_connection_inside_an_alternative_is_private_until_chosen() {
    let brief = format!(
        "{PROA}connect proa.main-beam.twin.beam :to proa.main-hull :as twin-socket\nconnect proa.main-beam.single.beam :to proa.main-hull :as single-socket\n"
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let held: Vec<Holding> = concept(&r)
        .connections()
        .iter()
        .map(|k| k.holding())
        .collect();
    assert_eq!(held[3..], [Holding::Private, Holding::Private], "{held:?}");

    let r = checked(&format!("{brief}{CHOSEN}"));
    let c = concept(&r);
    let held: Vec<Holding> = c.connections().iter().map(|k| k.holding()).collect();
    assert_eq!(held[3..], [Holding::Fixed, Holding::SetAside], "{held:?}");
    assert_eq!(c.stage(), Stage::Outline);
}

/// Each refusal, a C0097 at its own line, and only that.
#[test]
fn each_refusal_is_given_at_its_line() {
    let base = "define proa :kind product
define proa.folded :kind state
define proa.main-hull :kind part
define proa.ama :kind part
define proa.main-beam :kind assembly
define proa.main-beam.twin :kind alternative
define proa.main-beam.single :kind alternative
";
    for (line, says) in [
        (
            "define proa.deck.hatch :kind part",
            "`proa.deck.hatch`: its parent `proa.deck` is not defined above it",
        ),
        (
            "define proa.main-hull :kind assembly",
            "`proa.main-hull` is defined twice",
        ),
        (
            "connect proa.main-beam :to proa.mast :as mast-step",
            "`proa.mast` is not defined above it",
        ),
        (
            "define proa.main-hull.light :kind alternative",
            "an alternative is a capability's or an assembly's: `proa.main-hull` is a part",
        ),
        (
            "choose proa.main-beam.twin :because \"lighter\"\nchoose proa.main-beam.single :because \"cheaper\"",
            "`proa.main-beam` has `proa.main-beam.twin` chosen already: one alternative is chosen under an assembly",
        ),
        (
            "connect proa.ama :to proa.main-hull :as clamp :when sailing",
            "`:when sailing` names no state declared above it",
        ),
        (
            "connect proa.ama :to proa.main-hull :as clamp :when twin",
            "`:when` takes a state, and `twin` is an alternative",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + line.lines().count();
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

/// More than 16 combinations of alternatives not chosen: three assemblies
/// of three alternatives each are 27, refused; choose one and they are 9.
#[test]
fn more_than_sixteen_combinations_are_refused() {
    let mut brief = String::from("define proa :kind product\n");
    for a in ["a", "b", "c"] {
        brief.push_str(&format!("define proa.{a} :kind assembly\n"));
        for alt in ["x", "y", "z"] {
            brief.push_str(&format!("define proa.{a}.{alt} :kind alternative\n"));
        }
    }
    let r = checked(&brief);
    let got = problems(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("27 combinations of alternatives not chosen, and at most 16"),
        "{got:?}"
    );
    let r = checked(&format!("{brief}choose proa.a.x :because \"first\"\n"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(concept(&r).unchosen().len(), 6);
}

// ---------------------------------------------------------------------------
// Named connections, boxes placed from the brief alone (T8.8, cad-core-048;
// the owner's ruling of 2026-12-02, "named connection is the interface").
// ---------------------------------------------------------------------------

use cad_vocab::api::brief::boxes::{Closure, FromBoxes};

/// The proa in boxes. Figures from EOP-VS-PROA-001 v0.19 where it gives them
/// (length 8000, ama width 550, the one-piece beam about 3500, the folded
/// width 2550, the lee side to the ama's outer side at least 5000 sailing);
/// every other figure chosen, and listed in the receipt. The frame: x along
/// the hull, y across it towards the ama, z up; `front` is the face towards
/// -y (the lee side), `back` towards +y (the ama side).
const BOXES: &str = "define  proa :kind product
define  proa.sailing :kind state
define  proa.folding :kind state
define  proa.folded  :kind state
define  proa.main-hull :kind part :envelope 8000 mm 1100 mm 1200 mm
define  proa.main-hull.lee-pod  :kind part :envelope 2400 mm 300 mm 600 mm
define  proa.main-hull.seat-pod :kind part :envelope 4000 mm 900 mm 600 mm
define  proa.ama :kind part :envelope 6000 mm 550 mm 600 mm
define  proa.main-beam :kind assembly
define  proa.main-beam.one-piece :kind alternative
define  proa.main-beam.one-piece.beam :kind part :envelope 200 mm 3500 mm 200 mm
connect proa.main-hull.lee-pod :to proa.main-hull :as lee-pod-joint :on front :from back :at 0 mm 300 mm
connect proa.main-hull.seat-pod :to proa.main-hull :as seat-pod-joint :on back :from front :at 0 mm 300 mm
connect proa.main-beam.one-piece.beam :to proa.main-hull.seat-pod :as beam-socket :on back :from front :at 0 mm 0 mm
connect proa.beam-socket :allows turn :about z :when folding
connect proa.main-beam.one-piece.beam :to proa.ama :as ama-socket :on top :from bottom :at 0 mm -1475 mm
connect proa.ama :to proa.main-hull.seat-pod :as ama-clamp :on bottom :from top :at 0 mm 425 mm :when folded
limit   proa.external-envelope.length :at-most 8000 mm
limit   proa.external-envelope.width :at-most 2550 mm :when folded
";

type Span = (&'static str, [f64; 3], [f64; 3]);

const HULL: Span = ("proa.main-hull", [0.0, 0.0, 0.0], [8000.0, 1100.0, 1200.0]);
const LEE: Span = (
    "proa.main-hull.lee-pod",
    [2800.0, -300.0, 600.0],
    [5200.0, 0.0, 1200.0],
);
const SEAT: Span = (
    "proa.main-hull.seat-pod",
    [2000.0, 1100.0, 600.0],
    [6000.0, 2000.0, 1200.0],
);
const BEAM: Span = (
    "proa.main-beam.one-piece.beam",
    [3900.0, 2000.0, 800.0],
    [4100.0, 5500.0, 1000.0],
);

fn arrangement<'a>(c: &'a Concept, state: &str) -> &'a cad_vocab::api::brief::boxes::Arrangement {
    c.arrangements()
        .iter()
        .find(|a| a.state() == state)
        .unwrap_or_else(|| panic!("no arrangement in {state}"))
}

/// Sailing, and folding (whose beam socket allows a turn, the boxes standing
/// where the landings put them): every connection places a box or closes;
/// nothing overlaps; the envelope is 8000 by 5800 by 1200, and the length
/// limit is met from the boxes alone.
#[test]
fn sailing_every_connection_closes_and_the_limits_report_from_boxes() {
    let t = std::time::Instant::now();
    let r = checked(BOXES);
    let took = t.elapsed();
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    println!("checked in {took:?}");
    assert_eq!(
        c.arrangements()
            .iter()
            .map(|a| (a.state(), a.taking().to_vec()))
            .collect::<Vec<_>>(),
        [
            ("sailing", vec!["proa.main-beam.one-piece".to_owned()]),
            ("folding", vec!["proa.main-beam.one-piece".to_owned()]),
            ("folded", vec!["proa.main-beam.one-piece".to_owned()]),
        ]
    );
    let ama = ("proa.ama", [1000.0, 4950.0, 200.0], [7000.0, 5500.0, 800.0]);
    for state in ["sailing", "folding"] {
        let a = arrangement(c, state);
        assert_eq!(a.boxes(), [HULL, LEE, SEAT, ama, BEAM], "{state}");
        assert_eq!(
            a.closures(),
            [
                (
                    "proa.lee-pod-joint",
                    Closure::Places("proa.main-hull.lee-pod".to_owned())
                ),
                (
                    "proa.seat-pod-joint",
                    Closure::Places("proa.main-hull.seat-pod".to_owned())
                ),
                (
                    "proa.beam-socket",
                    Closure::Places("proa.main-beam.one-piece.beam".to_owned())
                ),
                ("proa.ama-socket", Closure::Places("proa.ama".to_owned())),
            ],
            "{state}"
        );
        assert!(a.overlaps().is_empty(), "{state}: {:?}", a.overlaps());
        assert_eq!(a.envelope(), Some([8000.0, 5800.0, 1200.0]));
        assert_eq!(
            a.verdicts(),
            [(
                "limit proa.external-envelope.length :at-most 8000 mm",
                FromBoxes::Met(8000.0)
            )],
            "{state}"
        );
    }
    // the sailing beam, lee side of the hull to the ama's outer side: 5500
    let a = arrangement(c, "sailing");
    let outer = a.boxes()[3].2[1];
    let lee = a.boxes()[0].1[1];
    assert!(outer - lee >= 5000.0);
}

/// Folded: the ama is clamped under the seat pod, 300 mm of it under the
/// pod's edge; the one-piece beam, still seated in its socket on the pod, no
/// longer meets the ama: its connection does not close, by 0, 3250 and 200
/// mm. The folded width is read from the boxes: the beam stands out to 5500.
#[test]
fn folded_the_ama_sits_under_the_seat_pod_and_the_one_piece_beam_does_not_close() {
    let r = checked(BOXES);
    let c = concept(&r);
    let a = arrangement(c, "folded");
    let ama = ("proa.ama", [1000.0, 1700.0, 0.0], [7000.0, 2250.0, 600.0]);
    assert_eq!(a.boxes(), [HULL, LEE, SEAT, ama, BEAM]);
    assert_eq!(
        a.closures(),
        [
            (
                "proa.lee-pod-joint",
                Closure::Places("proa.main-hull.lee-pod".to_owned())
            ),
            (
                "proa.seat-pod-joint",
                Closure::Places("proa.main-hull.seat-pod".to_owned())
            ),
            (
                "proa.beam-socket",
                Closure::Places("proa.main-beam.one-piece.beam".to_owned())
            ),
            ("proa.ama-socket", Closure::Gap([0.0, 3250.0, 200.0])),
            ("proa.ama-clamp", Closure::Places("proa.ama".to_owned())),
        ]
    );
    assert!(a.overlaps().is_empty(), "{:?}", a.overlaps());
    assert_eq!(a.envelope(), Some([8000.0, 5800.0, 1200.0]));
    assert_eq!(
        a.verdicts(),
        [
            (
                "limit proa.external-envelope.length :at-most 8000 mm",
                FromBoxes::Met(8000.0)
            ),
            (
                "limit proa.external-envelope.width :at-most 2550 mm :when folded",
                FromBoxes::NotMet {
                    figure: 5800.0,
                    by: 3250.0
                }
            ),
        ]
    );
}

/// Named connections: each by its path, the product then its name; a line
/// against the name is that connection's state, not a connection of its
/// own.
#[test]
fn a_connection_is_named_and_a_state_line_is_written_against_the_name() {
    let r = checked(BOXES);
    let c = concept(&r);
    let names: Vec<&str> = c.connections().iter().map(|k| k.name()).collect();
    assert_eq!(
        names,
        [
            "proa.lee-pod-joint",
            "proa.seat-pod-joint",
            "proa.beam-socket",
            "proa.ama-socket",
            "proa.ama-clamp",
        ]
    );
    assert_eq!(
        c.connections()[2].ends(),
        ("proa.main-beam.one-piece.beam", "proa.main-hull.seat-pod")
    );
    assert_eq!(c.connections()[3].holding(), Holding::Private);
}

/// A part with a `?` in its envelope is not placed and stays an open
/// question; what it would have placed is not placed either, and a limit
/// on the envelope is judged on what is placed so far, naming what is not
/// yet in (cad-core-059).
#[test]
fn a_part_with_a_question_mark_is_not_placed() {
    let brief = BOXES.replace(
        ":kind part :envelope 6000 mm 550 mm 600 mm",
        ":kind part :envelope ? 550 mm ?",
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    assert!(
        c.questions()
            .contains(&"`proa.ama`: its envelope's length and height are `?`".to_owned()),
        "{:?}",
        c.questions()
    );
    let a = arrangement(c, "sailing");
    assert!(a.boxes().iter().all(|b| b.0 != "proa.ama"));
    assert_eq!(
        a.closures()[3],
        (
            "proa.ama-socket",
            Closure::NotPlaced("`proa.ama` has a `?` in its envelope".to_owned())
        )
    );
    assert_eq!(
        a.verdicts()[0].1,
        FromBoxes::MetSoFar {
            figure: 8000.0,
            not_yet_in: vec!["proa.ama".to_owned()]
        }
    );
}

/// Limits judged on what is placed so far (cad-core-059; the app's test of
/// 2026-12-03, point 1): an at-most limit the boxes placed already pass is
/// not met, whatever is still to come in; one they keep within is met so
/// far, naming each part not yet in once; with nothing placed it is not yet
/// testable.
#[test]
fn a_limit_is_judged_on_what_is_placed_so_far() {
    let unplaced = BOXES.replace(
        ":kind part :envelope 6000 mm 550 mm 600 mm",
        ":kind part :envelope ? 550 mm ?",
    );
    let over = unplaced.replace(
        "external-envelope.length :at-most 8000 mm",
        "external-envelope.length :at-most 7000 mm",
    );
    let r = checked(&over);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = arrangement(concept(&r), "sailing");
    assert_eq!(
        a.verdicts()[0].1,
        FromBoxes::NotMet {
            figure: 8000.0,
            by: 1000.0
        }
    );
    let r = checked(&unplaced);
    let printed = arrangement(concept(&r), "sailing").to_string();
    assert!(
        printed.contains(
            "  envelope          so far 8000 mm 5800 mm 1200 mm; not yet in: `proa.ama`\n"
        ),
        "{printed}"
    );
    assert!(
        printed.contains(
            "  met so far        limit proa.external-envelope.length :at-most 8000 mm: 8000 mm\n"
        ),
        "{printed}"
    );
    // nothing placed: the one part has a `?`
    let r = checked(
        "define  boat :kind product\ndefine  boat.hull :kind part :envelope ? 1000 mm 500 mm\nlimit   boat.external-envelope.length :at-most 4000 mm\n",
    );
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = &concept(&r).arrangements()[0];
    assert!(
        matches!(&a.verdicts()[0].1, FromBoxes::NotYetTestable(w) if w == "no box is placed"),
        "{:?}",
        a.verdicts()
    );
}

/// The toolroom lathe's brief (cad-core-059): milling, with the single-tilt
/// holder, the boxes placed stand 1200 by 400 by 610 and each envelope limit
/// is met so far, the parts not yet in named once each; a part fitted only
/// in another state is said so, not as unreached.
#[test]
fn the_lathe_s_limits_are_met_so_far_and_a_part_of_another_state_is_not_fitted() {
    let r = checked(&brief_file("toolroom-lathe.cad"));
    let c = concept(&r);
    let milling = taking(
        c,
        "milling",
        "toolroom-lathe.articulated-holder.single-tilt",
    );
    let waiting: Vec<String> = [
        "toolroom-lathe.headstock.main-spindle",
        "toolroom-lathe.workholding",
        "toolroom-lathe.turning-holder",
        "toolroom-lathe.large-wheel-cassette",
        "toolroom-lathe.small-tool-cassette",
    ]
    .map(str::to_owned)
    .to_vec();
    let got: Vec<FromBoxes> = milling.verdicts().into_iter().map(|(_, v)| v).collect();
    assert_eq!(
        got,
        [1200.0, 400.0, 610.0].map(|figure| FromBoxes::MetSoFar {
            figure,
            not_yet_in: waiting.clone()
        })
    );
    let printed = milling.to_string();
    for (p, why) in [
        ("turning-holder", "not fitted in this state"),
        ("large-wheel-cassette", "not fitted in this state"),
        (
            "headstock.main-spindle",
            "`toolroom-lathe.headstock.main-spindle` has a `?` in its envelope",
        ),
    ] {
        let line = format!("  not placed        toolroom-lathe.{p}: {why}\n");
        assert!(printed.contains(&line), "{line}\n{printed}");
    }
    // turning, the articulated holder is off the table: not fitted
    let turning = taking(
        c,
        "turning",
        "toolroom-lathe.articulated-holder.single-tilt",
    )
    .to_string();
    assert!(
        turning.contains(
            "  not placed        toolroom-lathe.articulated-holder.base: not fitted in this state\n"
        ),
        "{turning}"
    );
    assert!(
        !turning.contains("no connection with a landing reaches it"),
        "{turning}"
    );
}

/// Boxes that overlap are reported, by pair.
#[test]
fn boxes_that_overlap_are_reported() {
    let brief = BOXES.replace(
        ":as seat-pod-joint :on back :from front :at 0 mm 300 mm",
        ":as seat-pod-joint :on top :from bottom :at 0 mm 300 mm",
    );
    let brief = brief.replace(
        ":as lee-pod-joint :on front :from back :at 0 mm 300 mm",
        ":as lee-pod-joint :on top :from bottom :at 0 mm 300 mm",
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = arrangement(concept(&r), "sailing");
    assert_eq!(
        a.overlaps(),
        [("proa.main-hull.lee-pod", "proa.main-hull.seat-pod")]
    );
}

/// A connection with no landing is an open question, not an error, and
/// places nothing.
#[test]
fn a_connection_with_no_landing_is_an_open_question() {
    let brief = BOXES.replace(" :on front :from back :at 0 mm 300 mm", "");
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    assert!(
        c.questions().contains(
            &"`proa.lee-pod-joint`: where it lands is not said yet (`:on`, `:from`, `:at`)"
                .to_owned()
        ),
        "{:?}",
        c.questions()
    );
    let a = arrangement(c, "sailing");
    assert_eq!(
        a.closures()[0],
        (
            "proa.lee-pod-joint",
            Closure::NotPlaced("where it lands is not said yet".to_owned())
        )
    );
    // judged on what is placed so far (cad-core-059)
    assert!(matches!(a.verdicts()[0].1, FromBoxes::MetSoFar { .. }));
}

/// The three refusals of named connections, each a C0097 at its own line.
#[test]
fn a_connection_unnamed_a_name_twice_or_a_face_not_one_of_six_is_refused() {
    let base = "define proa :kind product
define proa.main-hull :kind part
define proa.ama :kind part
define proa.main-beam :kind part
";
    for (line, says) in [
        (
            "connect proa.ama :to proa.main-hull",
            "`connect` names the connection it makes",
        ),
        (
            "connect proa.ama :to proa.main-hull :as clamp\nconnect proa.main-beam :to proa.ama :as clamp",
            "`proa.clamp` is named twice",
        ),
        (
            "connect proa.ama :to proa.main-hull :as clamp :on side",
            "`:on` names a face: top, bottom, front, back, left, right",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + line.lines().count();
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// A design that folds, two alternatives against the same limits (T8.8,
// cad-core-049; rulings on cad-core-048): a connection released in a state,
// a part turned in quarter-turns, a part several off placed as that many
// boxes, two connections between one pair, and each alternative's verdicts
// side by side.
// ---------------------------------------------------------------------------

/// The proa in boxes, cad-core-048's brief with a second alternative under
/// the main beam. `one-piece` is the rigid beam as it was. `twin-jointed` is
/// two beams 3700 apart (V&S 4.1), each in two halves of 1753 (the prompt's
/// figure) joined by elbows that allow a turn when folding; folded, each
/// inner half turns 90 deg in its socket on the seat pod to lie along the
/// hull, both beams the same way (plain copies: `:handed` withdrawn, owner
/// 2026-12-02, cad-core-050), the outer half
/// folds back 180 deg beside it, the ama-side sockets are let go and the
/// ama is clamped under the seat pod. Every figure not in the V&S is listed
/// in the receipt.
const FOLDS: &str = "define  proa :kind product
define  proa.sailing :kind state
define  proa.folding :kind state
define  proa.folded  :kind state
define  proa.main-hull :kind part :envelope 8000 mm 1100 mm 1200 mm
define  proa.main-hull.lee-pod  :kind part :envelope 2400 mm 300 mm 600 mm
define  proa.main-hull.seat-pod :kind part :envelope 4000 mm 900 mm 600 mm
define  proa.ama :kind part :envelope 6000 mm 550 mm 600 mm
define  proa.main-beam :kind assembly
define  proa.main-beam.one-piece :kind alternative
define  proa.main-beam.one-piece.beam :kind part :envelope 200 mm 3500 mm 200 mm
define  proa.main-beam.twin-jointed :kind alternative
define  proa.main-beam.twin-jointed.inner-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2 :spaced 3700 mm :along length
define  proa.main-beam.twin-jointed.outer-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2 :spaced 3700 mm :along length
connect proa.main-hull.lee-pod :to proa.main-hull :as lee-pod-joint :on front :from back :at 0 mm 300 mm
connect proa.main-hull.seat-pod :to proa.main-hull :as seat-pod-joint :on back :from front :at 0 mm 300 mm
connect proa.main-beam.one-piece.beam :to proa.main-hull.seat-pod :as beam-socket :on back :from front :at 0 mm 0 mm
connect proa.beam-socket :allows turn :about z :when folding
connect proa.main-beam.one-piece.beam :to proa.ama :as ama-socket :on top :from bottom :at 0 mm -1475 mm
connect proa.main-beam.twin-jointed.inner-half :to proa.main-hull.seat-pod :as hull-sockets :on back :from front :at 0 mm 0 mm
connect proa.hull-sockets :allows turn :about z :when folding
connect proa.hull-sockets :turned 90 deg :about z :on back :from front :at 776.5 mm 0 mm :when folded
connect proa.main-beam.twin-jointed.outer-half :to proa.main-beam.twin-jointed.inner-half :as elbows :on back :from front
connect proa.elbows :allows turn :about z :when folding
connect proa.elbows :turned 180 deg :about z :when folded
connect proa.main-beam.twin-jointed.outer-half :to proa.ama :as ama-sockets :on top :from bottom :at 0 mm -601.5 mm
connect proa.ama-sockets :released :when folded
connect proa.ama :to proa.main-hull.seat-pod :as ama-clamp :on bottom :from top :at 0 mm 425 mm :when folded
limit   proa.external-envelope.length :at-most 8000 mm
limit   proa.external-envelope.width :at-most 2550 mm :when folded
";

const ONE_PIECE: &str = "proa.main-beam.one-piece";
const TWIN: &str = "proa.main-beam.twin-jointed";

fn taking<'a>(
    c: &'a Concept,
    state: &str,
    alt: &str,
) -> &'a cad_vocab::api::brief::boxes::Arrangement {
    c.arrangements()
        .iter()
        .find(|a| a.state() == state && a.taking() == [alt.to_owned()])
        .unwrap_or_else(|| panic!("no arrangement in {state} taking {alt}"))
}

const LENGTH_LIMIT: &str = "limit proa.external-envelope.length :at-most 8000 mm";
const WIDTH_LIMIT: &str = "limit proa.external-envelope.width :at-most 2550 mm :when folded";

/// The brief checks clean; each state is arranged once with each
/// alternative, the one-piece beam first, in the order written.
#[test]
fn the_folding_brief_checks_and_arranges_each_alternative_in_each_state() {
    let t = std::time::Instant::now();
    let r = checked(FOLDS);
    let took = t.elapsed();
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    println!("checked in {took:?}");
    let got: Vec<(&str, Vec<String>)> = c
        .arrangements()
        .iter()
        .map(|a| (a.state(), a.taking().to_vec()))
        .collect();
    let mut want = Vec::new();
    for s in ["sailing", "folding", "folded"] {
        for alt in [ONE_PIECE, TWIN] {
            want.push((s, vec![alt.to_owned()]));
        }
    }
    assert_eq!(got, want);
    // the one gap is the private choice not made (cad-core-054-R1)
    assert_eq!(
        c.questions(),
        [
            "`proa.main-beam`: which alternative is not chosen yet, a private choice (proa.main-beam.one-piece; proa.main-beam.twin-jointed)"
        ]
    );
}

const INNER: &str = "proa.main-beam.twin-jointed.inner-half";
const OUTER: &str = "proa.main-beam.twin-jointed.outer-half";

/// Sailing, twin-jointed: each half is two boxes 3700 apart, centred on the
/// seat pod; every connection places or closes (the second ama-side socket
/// closes on the ama the first placed); the lee side to the ama's outer side
/// is at least 5000; the length limit is met.
#[test]
fn sailing_the_twin_jointed_beams_are_two_boxes_each_and_every_connection_closes() {
    let r = checked(FOLDS);
    let c = concept(&r);
    for state in ["sailing", "folding"] {
        let a = taking(c, state, TWIN);
        assert_eq!(
            a.boxes(),
            [
                HULL,
                LEE,
                SEAT,
                ("proa.ama", [1000.0, 4956.0, 200.0], [7000.0, 5506.0, 800.0]),
                (
                    "proa.main-beam.twin-jointed.inner-half[1]",
                    [2050.0, 2000.0, 800.0],
                    [2250.0, 3753.0, 1000.0]
                ),
                (
                    "proa.main-beam.twin-jointed.inner-half[2]",
                    [5750.0, 2000.0, 800.0],
                    [5950.0, 3753.0, 1000.0]
                ),
                (
                    "proa.main-beam.twin-jointed.outer-half[1]",
                    [2050.0, 3753.0, 800.0],
                    [2250.0, 5506.0, 1000.0]
                ),
                (
                    "proa.main-beam.twin-jointed.outer-half[2]",
                    [5750.0, 3753.0, 800.0],
                    [5950.0, 5506.0, 1000.0]
                ),
            ],
            "{state}"
        );
        assert_eq!(
            a.closures(),
            [
                (
                    "proa.lee-pod-joint",
                    Closure::Places("proa.main-hull.lee-pod".to_owned())
                ),
                (
                    "proa.seat-pod-joint",
                    Closure::Places("proa.main-hull.seat-pod".to_owned())
                ),
                ("proa.hull-sockets", Closure::Places(INNER.to_owned())),
                ("proa.elbows", Closure::Places(OUTER.to_owned())),
                ("proa.ama-sockets", Closure::Places("proa.ama".to_owned())),
            ],
            "{state}"
        );
        assert!(a.overlaps().is_empty(), "{state}: {:?}", a.overlaps());
        assert_eq!(a.envelope(), Some([8000.0, 5806.0, 1200.0]), "{state}");
        assert_eq!(a.clearances(), [(INNER, 3500.0), (OUTER, 3500.0)]);
        assert_eq!(a.verdicts(), [(LENGTH_LIMIT, FromBoxes::Met(8000.0))]);
    }
    let a = taking(c, "sailing", TWIN);
    let outer = a.boxes()[3].2[1];
    assert!(outer - a.boxes()[0].1[1] >= 5000.0, "{outer}");
}

/// Folded, one-piece, as cad-core-048 found: the beam's ama-side socket does
/// not close by 0, 3250 and 200 mm, and the folded width is not met, 5800 by
/// 3250.
#[test]
fn folded_the_one_piece_beam_still_does_not_fold() {
    let r = checked(FOLDS);
    let a = taking(concept(&r), "folded", ONE_PIECE);
    assert_eq!(
        a.closures()[3],
        ("proa.ama-socket", Closure::Gap([0.0, 3250.0, 200.0]))
    );
    assert_eq!(
        a.verdicts(),
        [
            (LENGTH_LIMIT, FromBoxes::Met(8000.0)),
            (
                WIDTH_LIMIT,
                FromBoxes::NotMet {
                    figure: 5800.0,
                    by: 3250.0
                }
            ),
        ]
    );
}

/// Folded, twin-jointed: each inner half turned 90 deg in its socket lies
/// along the hull, both beams the same way (plain copies, cad-core-050), the
/// outer half folded back 180 deg beside it; the ama-side sockets are
/// released, and every other connection places its box; the clear space
/// between the two copies of each half is 3700 less a half's 1753, 1947 mm
/// (394 while the beams were a handed pair). The folded width
/// has its verdict from the boxes: the halves side by side stand 400 out
/// from the seat pod, 150 past the ama, so 2700 against 2550, not met by
/// 150.
#[test]
fn folded_the_twin_jointed_beams_fold_and_the_width_has_its_verdict() {
    let r = checked(FOLDS);
    let a = taking(concept(&r), "folded", TWIN);
    assert_eq!(
        a.boxes(),
        [
            HULL,
            LEE,
            SEAT,
            ("proa.ama", [1000.0, 1700.0, 0.0], [7000.0, 2250.0, 600.0]),
            (
                "proa.main-beam.twin-jointed.inner-half[1]",
                [2050.0, 2000.0, 800.0],
                [3803.0, 2200.0, 1000.0]
            ),
            (
                "proa.main-beam.twin-jointed.inner-half[2]",
                [5750.0, 2000.0, 800.0],
                [7503.0, 2200.0, 1000.0]
            ),
            (
                "proa.main-beam.twin-jointed.outer-half[1]",
                [2050.0, 2200.0, 800.0],
                [3803.0, 2400.0, 1000.0]
            ),
            (
                "proa.main-beam.twin-jointed.outer-half[2]",
                [5750.0, 2200.0, 800.0],
                [7503.0, 2400.0, 1000.0]
            ),
        ]
    );
    assert_eq!(
        a.closures(),
        [
            (
                "proa.lee-pod-joint",
                Closure::Places("proa.main-hull.lee-pod".to_owned())
            ),
            (
                "proa.seat-pod-joint",
                Closure::Places("proa.main-hull.seat-pod".to_owned())
            ),
            ("proa.hull-sockets", Closure::Places(INNER.to_owned())),
            ("proa.elbows", Closure::Places(OUTER.to_owned())),
            ("proa.ama-sockets", Closure::Released),
            ("proa.ama-clamp", Closure::Places("proa.ama".to_owned())),
        ]
    );
    assert!(a.overlaps().is_empty(), "{:?}", a.overlaps());
    assert_eq!(a.clearances(), [(INNER, 1947.0), (OUTER, 1947.0)]);
    assert_eq!(a.envelope(), Some([8000.0, 2700.0, 1200.0]));
    assert_eq!(
        a.verdicts(),
        [
            (LENGTH_LIMIT, FromBoxes::Met(8000.0)),
            (
                WIDTH_LIMIT,
                FromBoxes::NotMet {
                    figure: 2700.0,
                    by: 150.0
                }
            ),
        ]
    );
}

/// For each state, each alternative's verdicts side by side against the
/// same limits.
#[test]
fn each_state_gives_each_alternative_s_verdicts_side_by_side() {
    let r = checked(FOLDS);
    let c = concept(&r);
    let sides = c.side_by_side();
    let row = |state: &str, limit: &str| {
        sides
            .iter()
            .find(|(s, l, _)| *s == state && *l == limit)
            .map(|(_, _, v)| {
                v.iter()
                    .map(|(t, f)| (t.join(", "), f.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| panic!("no row for {limit} in {state}"))
    };
    for state in ["sailing", "folding", "folded"] {
        assert_eq!(
            row(state, LENGTH_LIMIT),
            [
                (ONE_PIECE.to_owned(), FromBoxes::Met(8000.0)),
                (TWIN.to_owned(), FromBoxes::Met(8000.0)),
            ]
        );
    }
    assert_eq!(
        row("folded", WIDTH_LIMIT),
        [
            (
                ONE_PIECE.to_owned(),
                FromBoxes::NotMet {
                    figure: 5800.0,
                    by: 3250.0
                }
            ),
            (
                TWIN.to_owned(),
                FromBoxes::NotMet {
                    figure: 2700.0,
                    by: 150.0
                }
            ),
        ]
    );
    assert_eq!(sides.len(), 4, "length in three states, width folded");
    let shown = c.to_string();
    assert!(shown.contains("side by side, folded"), "{shown}");
}

/// Two named connections between one pair are allowed: the name tells them
/// apart (ruling 3 on cad-core-048). The second, landing where the first
/// put the box, closes.
#[test]
fn two_named_connections_between_one_pair_are_allowed() {
    let brief = FOLDS.replace(
        "connect proa.ama :to proa.main-hull.seat-pod :as ama-clamp :on bottom :from top :at 0 mm 425 mm :when folded\n",
        "connect proa.ama :to proa.main-hull.seat-pod :as fore-pad :on bottom :from top :at 0 mm 425 mm :when folded\nconnect proa.ama :to proa.main-hull.seat-pod :as aft-pad :on bottom :from top :at 0 mm 425 mm :when folded\n",
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = taking(concept(&r), "folded", TWIN);
    let got = a.closures();
    assert_eq!(
        got[got.len() - 2..],
        [
            ("proa.fore-pad", Closure::Places("proa.ama".to_owned())),
            ("proa.aft-pad", Closure::Closes),
        ]
    );
}

/// A turn a connection says, against a box another connection placed
/// unturned, is reported: the box stands otherwise than it says.
#[test]
fn a_turn_that_does_not_agree_is_reported() {
    let brief = "define proa :kind product
define proa.hull :kind part :envelope 1000 mm 200 mm 200 mm
define proa.post :kind part :envelope 100 mm 400 mm 100 mm
connect proa.post :to proa.hull :as step :on top :from bottom
connect proa.post :to proa.hull :as brace :on top :from bottom :turned 90 deg :about z
";
    let r = checked(brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = &concept(&r).arrangements()[0];
    assert_eq!(
        a.closures()[0],
        ("proa.step", Closure::Places("proa.post".to_owned()))
    );
    assert!(
        matches!(&a.closures()[1].1, Closure::Misaligned(why) if why.contains("turned")),
        "{:?}",
        a.closures()
    );
}

/// A part several off with no spacing said is not placed: an open
/// question, not an error.
#[test]
fn a_part_several_off_with_no_spacing_is_an_open_question() {
    let brief = FOLDS.replace(
        "inner-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2 :spaced 3700 mm :along length",
        "inner-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2",
    );
    let brief = brief.replace(
        "outer-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2 :spaced 3700 mm :along length",
        "outer-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2",
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    assert!(
        c.questions().contains(
            &"`proa.main-beam.twin-jointed.inner-half` is 2 off: its spacing is not said yet (`:spaced`, `:along`)"
                .to_owned()
        ),
        "{:?}",
        c.questions()
    );
    let a = taking(c, "sailing", TWIN);
    assert!(a.boxes().iter().all(|b| !b.0.contains("half")));
    // judged on what is placed so far (cad-core-059)
    assert!(matches!(a.verdicts()[0].1, FromBoxes::MetSoFar { .. }));
}

/// The refusals of a fold, each a C0097 at its own line.
#[test]
fn a_turn_not_a_quarter_turn_and_the_other_refusals_of_a_fold() {
    let base = "define proa :kind product
define proa.folded :kind state
define proa.main-hull :kind part :envelope 8000 mm 1100 mm 1200 mm
define proa.ama :kind part :envelope 6000 mm 550 mm 600 mm
define proa.half :kind part :envelope 200 mm 1753 mm 200 mm :off 2 :spaced 3700 mm :along length
connect proa.ama :to proa.main-hull :as clamp :on bottom
";
    for (line, says) in [
        (
            "connect proa.clamp :turned 45 deg :about z :when folded",
            "a box stays a box: `:turned` is a quarter-turn, a multiple of 90 deg, and 45 deg is not",
        ),
        (
            "connect proa.clamp :turned 90 deg :when folded",
            "`:turned` says the axis it turns about, `:about x`, `y` or `z`",
        ),
        (
            "connect proa.clamp :turned 90 deg :allows turn :about z :when folded",
            "a line says a movement or a turn, not both",
        ),
        (
            "connect proa.half :to proa.ama :as stay :released",
            "a connection is released in a state, on a line on its path: `connect proa.stay :released :when <state>`",
        ),
        (
            "connect proa.clamp :released :on top :when folded",
            "a released connection holds nothing in that state: no landing, movement or turn",
        ),
        (
            "define proa.pad :kind part :envelope 100 mm 100 mm 100 mm :spaced 3700 mm :along length",
            "`:spaced` is the spacing of a part several off (`:off 2`)",
        ),
        (
            "define proa.pad :kind part :envelope 100 mm 100 mm 100 mm :off 2 :spaced 3700 mm",
            "`:spaced` says the side it is along: `:along length`, `width` or `height`",
        ),
        (
            // withdrawn by the owner, 2026-12-02 (cad-core-050)
            "define proa.pad :kind part :envelope 100 mm 100 mm 100 mm :off 2 :spaced 1000 mm :along length :handed",
            "`define` takes no `:handed`",
        ),
        (
            "define proa.pad :kind part :envelope 100 mm 100 mm 100 mm :off 3 :spaced 1000 mm :along length\nconnect proa.pad :to proa.half :as fixing",
            "`proa.pad` and `proa.half` are joined copy to copy: rows of the same count, spacing and side",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + line.lines().count();
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// The brief as a file, tried in seconds (T8.8, cad-core-050): the command
// `scripts/check-brief.sh <path>` (the example `check_brief`) prints what
// `printed` gives. A brief that checks prints its report and exits 0, a
// limit not met included: a breach is a report, not an error. A refused
// brief prints its refusals and exits 1.
// ---------------------------------------------------------------------------

/// A small brief: a hull and a float clamped beside it, with one limit the
/// boxes do not meet.
const SMALL: &str = "define  boat :kind product
define  boat.folded :kind state
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.float :kind part :envelope 3000 mm 400 mm 400 mm
connect boat.float :to boat.hull :as clamp :on back :from front
limit   boat.external-envelope.width :at-most 1200 mm :when folded
";

/// The report, as the command prints it.
const SMALL_PRINTED: &str = "tree
  boat  product
    folded  state
    hull  part, envelope 4000 mm 1000 mm 500 mm
    float  part, envelope 3000 mm 400 mm 400 mm
connections
  fixed       boat.clamp, boat.float to boat.hull: rigid in every state, on its back from the front at 0 mm 0 mm
design  outline
sources  of 5 statements, 0 rest on the V&S, 0 hold something chosen, 5 say neither
laid out from  boat.hull, the first sized part written: no `:datum` is stated
boxes, folded
  boat.hull  x 0..4000  y 0..1000  z 0..500
  boat.float  x 500..3500  y 1000..1400  z 50..450
  places            boat.clamp: boat.float
  envelope          4000 mm 1400 mm 500 mm
  not met           limit boat.external-envelope.width :at-most 1200 mm :when folded: 1400 mm, by 200 mm
open questions
  none
";

/// A brief that checks prints its report, a limit not met in it: exit 0.
#[test]
fn the_command_prints_a_brief_s_report_and_a_limit_not_met_is_not_an_error() {
    let r = checked(SMALL);
    let printed = cad_vocab::api::brief::print::printed(&r, None);
    assert_eq!(printed.as_deref(), Ok(SMALL_PRINTED));
}

/// A refused brief prints each refusal with its line and code: exit 1. A
/// source that states no product is not a brief, and is refused too.
#[test]
fn the_command_refuses_a_refused_brief_and_a_source_that_is_no_brief() {
    let bad = SMALL.replace(
        "connect boat.float :to boat.hull",
        "connect boat.float :to boat.mast",
    );
    let r = checked(&bad);
    assert_eq!(
        cad_vocab::api::brief::print::printed(&r, None),
        Err("refused
  line 5  C0097 brief: line 5: `boat.mast` is not defined above it: `connect` joins two nodes the brief defines
"
        .to_owned())
    );
    let r = checked("define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm\n");
    let got = cad_vocab::api::brief::print::printed(&r, None);
    assert!(got.is_err(), "{got:?}");
}

/// The proa's 8 m brief as a file (`examples/proa/proa-brief.cad`, the copy
/// kept as the engine's proof, cad-core-061; cad-core-050),
/// outside every corpus: it checks, the command prints its report, each
/// state is arranged with each alternative, and every limit on the external
/// envelope has its verdict from the boxes. The figures are the brief's to
/// change; this holds that the file keeps checking, so it cannot rot.
#[test]
fn the_proa_s_brief_file_checks_and_reports() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/proa/proa-brief.cad");
    let source = std::fs::read_to_string(&path).expect("examples/proa/proa-brief.cad");
    let r = checked(&source);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    println!("{printed}");
    let c = concept(&r);
    let got: Vec<(&str, Vec<String>)> = c
        .arrangements()
        .iter()
        .map(|a| (a.state(), a.taking().to_vec()))
        .collect();
    let mut want = Vec::new();
    for s in ["sailing", "folding", "folded"] {
        for alt in [FILE_ONE_PIECE, FILE_TWIN] {
            want.push((s, vec![alt.to_owned()]));
        }
    }
    assert_eq!(got, want);
    for a in c.arrangements() {
        for (limit, verdict) in a.verdicts() {
            if limit.starts_with("limit proa.external-envelope") {
                assert!(
                    !matches!(verdict, FromBoxes::NotYetTestable(_)),
                    "{} {:?}: {limit}: {verdict:?}",
                    a.state(),
                    a.taking()
                );
            }
        }
    }
}

// ---- the connection is public (cad-core-054-R1; the owner's ruling of
// 2026-12-03 and the rulings on cad-core-054): a connection is written once,
// to the assembly; each alternative says, privately, which of its parts
// carries it, where it lands and how it stands, state by state.

/// A rig whose arm is short (one link) or long (a root and a tip): one
/// socket, written once to the arm, carried by the short link and by the
/// long root, the long root standing turned a quarter when stowed.
const RIG: &str = "define  rig :kind product
define  rig.deployed :kind state
define  rig.stowed :kind state
define  rig.base :kind part :envelope 1000 mm 1000 mm 100 mm
define  rig.arm :kind assembly
define  rig.arm.short :kind alternative
define  rig.arm.short.link :kind part :envelope 200 mm 400 mm 100 mm
define  rig.arm.long :kind alternative
define  rig.arm.long.root :kind part :envelope 300 mm 200 mm 100 mm
define  rig.arm.long.tip :kind part :envelope 200 mm 600 mm 100 mm
prefer  rig.arm.long
connect rig.arm :to rig.base :as arm-socket
connect rig.arm-socket :allows turn :about z :when stowed
connect rig.arm-socket :carried-by rig.arm.short.link :on top :from bottom :at 0 mm 0 mm
connect rig.arm-socket :carried-by rig.arm.long.root :on top :from bottom :at 0 mm 100 mm
connect rig.arm-socket :carried-by rig.arm.long.root :turned 90 deg :about z :on top :from bottom :at 100 mm 0 mm :when stowed
connect rig.arm.long.tip :to rig.arm.long.root :as elbow :on back :from front
";

fn boxes_of(c: &Concept, state: &str, alt: &str) -> Vec<(String, [f64; 3], [f64; 3])> {
    c.arrangements()
        .iter()
        .find(|a| a.state() == state && a.taking() == [alt.to_owned()])
        .unwrap_or_else(|| panic!("no arrangement in {state} taking {alt}"))
        .boxes()
        .into_iter()
        .map(|(p, lo, hi)| (p.to_owned(), lo, hi))
        .collect()
}

/// The socket is one connection, from the arm; each alternative places its
/// own carrier by its own landing, in each state: the short link the same in
/// both, the long root moved and turned when stowed, its tip with it.
#[test]
fn a_connection_to_an_assembly_is_carried_by_each_alternative_in_each_state() {
    let r = checked(RIG);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    let socket: Vec<(&str, (&str, &str))> = c
        .connections()
        .iter()
        .map(|k| (k.name(), k.ends()))
        .collect();
    assert_eq!(
        socket,
        [
            ("rig.arm-socket", ("rig.arm", "rig.base")),
            ("rig.elbow", ("rig.arm.long.tip", "rig.arm.long.root")),
        ]
    );
    let base = (
        "rig.base".to_owned(),
        [0.0, 0.0, 0.0],
        [1000.0, 1000.0, 100.0],
    );
    let link = (
        "rig.arm.short.link".to_owned(),
        [400.0, 300.0, 100.0],
        [600.0, 700.0, 200.0],
    );
    for state in ["deployed", "stowed"] {
        assert_eq!(
            boxes_of(c, state, "rig.arm.short"),
            [base.clone(), link.clone()],
            "{state}"
        );
    }
    assert_eq!(
        boxes_of(c, "deployed", "rig.arm.long"),
        [
            base.clone(),
            (
                "rig.arm.long.root".to_owned(),
                [350.0, 500.0, 100.0],
                [650.0, 700.0, 200.0]
            ),
            (
                "rig.arm.long.tip".to_owned(),
                [400.0, 700.0, 100.0],
                [600.0, 1300.0, 200.0]
            ),
        ]
    );
    assert_eq!(
        boxes_of(c, "stowed", "rig.arm.long"),
        [
            base,
            (
                "rig.arm.long.root".to_owned(),
                [500.0, 350.0, 100.0],
                [700.0, 650.0, 200.0]
            ),
            (
                "rig.arm.long.tip".to_owned(),
                [300.0, 650.0, 100.0],
                [900.0, 850.0, 200.0]
            ),
        ]
    );
    for a in c.arrangements() {
        for (k, closure) in a.closures() {
            assert!(
                matches!(closure, Closure::Places(_)),
                "{} {:?}: {k}: {closure:?}",
                a.state(),
                a.taking()
            );
        }
    }
    assert!(c.not_carried().is_empty(), "{:?}", c.not_carried());
}

/// A third alternative that does not carry the socket: it is reported, by
/// name, and in its arrangements the socket places nothing.
#[test]
fn an_alternative_that_does_not_carry_a_connection_is_reported() {
    let brief = format!(
        "{RIG}define  rig.arm.none :kind alternative\ndefine  rig.arm.none.stub :kind part :envelope 100 mm 100 mm 100 mm\n"
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    assert_eq!(c.not_carried(), [("rig.arm.none", "rig.arm-socket")]);
    let a = c
        .arrangements()
        .iter()
        .find(|a| a.state() == "deployed" && a.taking() == ["rig.arm.none".to_owned()])
        .expect("an arrangement taking none");
    assert_eq!(
        a.closures(),
        [(
            "rig.arm-socket",
            Closure::NotPlaced("`rig.arm.none` does not carry it".to_owned())
        )]
    );
    assert!(c.to_string().contains("does not carry it"), "{c}");
}

/// A brief that writes no `:carried-by` means what it meant: the fixture
/// proa, its sockets on the beam assembly with no carrier, reads as before.
#[test]
fn a_brief_with_no_carrier_is_read_as_before() {
    let r = checked(PROA);
    let c = concept(&r);
    assert!(c.not_carried().is_empty());
    for a in c.arrangements() {
        for (k, closure) in a.closures() {
            if k.ends_with("socket") {
                assert_eq!(
                    closure,
                    Closure::NotPlaced("where it lands is not said yet".to_owned()),
                    "{k}"
                );
            }
        }
    }
}

/// `:carried-by`'s refusals, each a C0097 at its own line.
#[test]
fn a_carrier_line_s_refusals() {
    let head = RIG
        .lines()
        .filter(|l| !l.contains(":carried-by") && !l.contains("as elbow"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    for (line, says) in [
        (
            "connect rig.arm-socket :carried-by rig.arm.short.wing :on top",
            "`rig.arm.short.wing` is not defined above it",
        ),
        (
            "connect rig.base-socket :carried-by rig.arm.short.link :on top",
            "`:carried-by` is said on a connection's path",
        ),
        (
            "connect rig.arm-socket :carried-by rig.base :on top",
            "`rig.base` lies inside neither end of `rig.arm-socket` that is an assembly",
        ),
        (
            "connect rig.arm-socket :carried-by rig.arm.short.link :allows turn :about z",
            "what a connection allows and whether it is released are public",
        ),
        (
            "connect rig.arm-socket :carried-by rig.arm.short.link :released :when stowed",
            "what a connection allows and whether it is released are public",
        ),
        (
            "connect rig.arm-socket :carried-by rig.arm.short.link :on top\nconnect rig.arm-socket :carried-by rig.arm.short.link :on top",
            "`rig.arm.short` carries `rig.arm-socket` once in every state",
        ),
        (
            "connect rig.arm-socket :carried-by rig.arm.long.root :on top\nconnect rig.arm-socket :carried-by rig.arm.long.tip :on top :when stowed",
            "`rig.arm.long` carries `rig.arm-socket` on `rig.arm.long.root`",
        ),
        (
            "connect rig.arm-socket :carried-by rig.arm.short.link :on top\nconnect rig.arm-socket :on top :when stowed",
            "where it lands and how it stands are said by each carrier",
        ),
        (
            "connect rig.arm-socket :carried-by rig.arm.short.link :on top :as other",
            "a line on it says how it holds in a state, or which part carries it",
        ),
    ] {
        let r = checked(&format!("{head}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = head.lines().count() + line.lines().count();
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
    // a carrier where the public line already lands is refused too
    let landed = head.replace(
        "connect rig.arm :to rig.base :as arm-socket",
        "connect rig.arm :to rig.base :as arm-socket :on top",
    );
    let r = checked(&format!(
        "{landed}connect rig.arm-socket :carried-by rig.arm.short.link :on top\n"
    ));
    let got = problems(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("where it lands and how it stands are said by each carrier"),
        "{got:?}"
    );
}

/// A connection said still considered, on its own path, with what is
/// undecided: placed and verified as before; its standing is `considered`;
/// it is an open question with its text. An inner joint of an alternative
/// not chosen is `private`.
#[test]
fn a_connection_considered_is_placed_as_before_and_is_an_open_question() {
    let before = concept(&checked(RIG)).arrangements().to_vec();
    let brief = format!("{RIG}connect rig.arm-socket :considered \"a pin or a bolted flange\"\n");
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    let held: Vec<(&str, Holding)> = c
        .connections()
        .iter()
        .map(|k| (k.name(), k.holding()))
        .collect();
    assert_eq!(
        held,
        [
            ("rig.arm-socket", Holding::Considered),
            ("rig.elbow", Holding::Private),
        ]
    );
    assert_eq!(c.arrangements(), before.as_slice());
    assert_eq!(
        c.questions(),
        [
            "`rig.arm`: which alternative is not chosen yet, a private choice (rig.arm.short; rig.arm.long, preferred)",
            "`rig.arm-socket` is considered: a pin or a bolted flange",
        ]
    );
    assert!(
        c.to_string()
            .contains("  considered  rig.arm-socket, rig.arm to rig.base"),
        "{c}"
    );
}

/// The three kinds of gap, each said one way, are all open questions: a
/// figure not known (`?`), a private choice not made, an interface not
/// decided. Chosen, the private choice is no longer one.
#[test]
fn open_questions_list_the_three_kinds_of_gap() {
    let brief = RIG.replace(
        "rig.arm.long.tip :kind part :envelope 200 mm 600 mm 100 mm",
        "rig.arm.long.tip :kind part :envelope ? 600 mm 100 mm",
    ) + "connect rig.arm-socket :considered \"a pin or a bolted flange\"\n";
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        concept(&r).questions(),
        [
            "`rig.arm.long.tip`: its envelope's length is `?`",
            "`rig.arm`: which alternative is not chosen yet, a private choice (rig.arm.short; rig.arm.long, preferred)",
            "`rig.arm-socket` is considered: a pin or a bolted flange",
        ]
    );
    let r = checked(&format!(
        "{brief}choose rig.arm.long :because \"it reaches\"\n"
    ));
    assert_eq!(
        concept(&r).questions(),
        [
            "`rig.arm.long.tip`: its envelope's length is `?`",
            "`rig.arm-socket` is considered: a pin or a bolted flange",
        ]
    );
}

/// `:considered`'s refusals, each a C0097 at its own line.
#[test]
fn a_considered_line_s_refusals() {
    for (line, says) in [
        (
            "connect rig.arm-socket :considered \"a pin\" :when stowed",
            "a connection is considered in every state",
        ),
        (
            "connect rig.arm-socket :considered \"a pin\" :allows turn :about z",
            "a line that says a connection is considered says only what is undecided",
        ),
        (
            "connect rig.arm :to rig.base :as other-socket :considered \"a pin\"",
            "a connection is said considered on a line on its own path",
        ),
        (
            "connect rig.arm-socket :considered \"a pin\"\nconnect rig.arm-socket :considered \"a bolt\"",
            "`rig.arm-socket` is said considered once",
        ),
        (
            "connect rig.arm-socket :considered \" \"",
            "`:considered` is what is undecided, in quotes",
        ),
    ] {
        let r = checked(&format!("{RIG}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = RIG.lines().count() + line.lines().count();
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

/// Conceptual where any connection is considered, or where an assembly's
/// alternatives do not all carry the same connections; the report says
/// which (cad-core-054-R1). A connection made from outside the assembly to
/// a part inside one alternative is one that alternative carries.
#[test]
fn conceptual_where_a_connection_is_considered_or_the_alternatives_differ() {
    let r = checked(RIG);
    assert_eq!(concept(&r).stage(), Stage::Outline);

    let r = checked(&format!(
        "{RIG}connect rig.arm-socket :considered \"a pin or a bolted flange\"\n"
    ));
    let c = concept(&r);
    assert_eq!(c.stage(), Stage::Conceptual);
    assert!(
        c.to_string()
            .contains("design  conceptual: 1 connection considered (rig.arm-socket)"),
        "{c}"
    );

    // a third alternative that does not carry the socket
    let r = checked(&format!(
        "{RIG}define  rig.arm.none :kind alternative\ndefine  rig.arm.none.stub :kind part :envelope 100 mm 100 mm 100 mm\n"
    ));
    let c = concept(&r);
    assert_eq!(c.stage(), Stage::Conceptual);
    assert!(
        c.to_string().contains(
            "design  conceptual: `rig.arm`'s alternatives do not carry the same connections (`rig.arm.none` does not carry `rig.arm-socket`)"
        ),
        "{c}"
    );

    // a connection from outside the arm straight to the long root: only the
    // long arm carries it
    let r = checked(&format!(
        "{RIG}connect rig.arm.long.root :to rig.base :as root-stay\n"
    ));
    let c = concept(&r);
    assert_eq!(c.stage(), Stage::Conceptual);
    assert!(
        c.to_string().contains(
            "design  conceptual: `rig.arm`'s alternatives do not carry the same connections (`rig.arm.short` does not carry `rig.root-stay`)"
        ),
        "{c}"
    );
    // chosen, the others set aside, nothing is weighed against it
    let r = checked(&format!(
        "{RIG}connect rig.arm.long.root :to rig.base :as root-stay\nchoose rig.arm.long :because \"it reaches\"\n"
    ));
    assert_eq!(concept(&r).stage(), Stage::Outline);
}

/// The proa's alternatives and beam halves as its brief file paths them,
/// under its beams module (cad-core-055).
const FILE_ONE_PIECE: &str = "proa.beams.main-beam.one-piece";
const FILE_TWIN: &str = "proa.beams.main-beam.twin-jointed";
const FILE_INNER: &str = "proa.beams.main-beam.twin-jointed.inner-half";
const FILE_OUTER: &str = "proa.beams.main-beam.twin-jointed.outer-half";

/// A brief file pinned outside the owner's live briefs (cad-core-061): the
/// proa's beside its platform, the lathe's beside these tests.
fn brief_file(name: &str) -> String {
    let at = match name {
        "proa.cad" => "../../examples/proa/proa-brief.cad",
        "toolroom-lathe.cad" => "tests/toolroom-lathe-brief.cad",
        other => panic!("no pinned brief {other}"),
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(at);
    std::fs::read_to_string(&path).expect("a brief file")
}

/// The proa's brief file, its sockets written once to the main beam and
/// carried by each alternative: it stands at outline with its two
/// alternatives unchosen, because both carry the same connections; the fold
/// joints are private.
#[test]
fn the_proa_s_brief_stands_at_outline_its_beam_choice_private() {
    let r = checked(&brief_file("proa.cad"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    assert_eq!(c.stage(), Stage::Outline);
    assert!(c.not_carried().is_empty(), "{:?}", c.not_carried());
    assert_eq!(c.unchosen(), [FILE_ONE_PIECE, FILE_TWIN]);
    let held: Vec<(&str, (&str, &str), Holding)> = c
        .connections()
        .iter()
        .map(|k| (k.name(), k.ends(), k.holding()))
        .collect();
    let socket =
        |n: &'static str, to: &'static str| (n, ("proa.beams.main-beam", to), Holding::Fixed);
    assert!(
        held.contains(&socket(
            "proa.hull-side-sockets",
            "proa.hulls.main-hull.seat-pod"
        )),
        "{held:?}"
    );
    assert!(
        held.contains(&socket("proa.ama-side-sockets", "proa.hulls.ama")),
        "{held:?}"
    );
    assert!(
        held.contains(&(
            "proa.fold-joints",
            (FILE_OUTER, FILE_INNER),
            Holding::Private
        )),
        "{held:?}"
    );
    assert!(
        held.iter().all(|(n, ..)| !n.starts_with("proa.beam-")),
        "{held:?}"
    );
}

/// The toolroom lathe's brief file, its carrier's seat written once and its
/// two undecided interfaces said considered: it stands conceptual, naming
/// the two.
#[test]
fn the_lathe_s_brief_stands_conceptual_naming_its_two_considered_connections() {
    let r = checked(&brief_file("toolroom-lathe.cad"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    assert_eq!(c.stage(), Stage::Conceptual);
    let printed = c.to_string();
    assert!(
        printed.contains("design  conceptual: 2 connections considered (toolroom-lathe.table-bearing; toolroom-lathe.rear-cassette-interface)"),
        "{printed}"
    );
    assert!(c.not_carried().is_empty(), "{:?}", c.not_carried());
    let q = c.questions();
    assert!(
        q.contains(
            &"`toolroom-lathe.table-bearing` is considered: rotary or quartering".to_owned()
        ),
        "{q:?}"
    );
    assert!(q.contains(&"`toolroom-lathe.rear-cassette-interface` is considered: a vertical cassette or Radford-derived interface".to_owned()), "{q:?}");
    let names: Vec<&str> = c.connections().iter().map(|k| k.name()).collect();
    assert!(names.contains(&"toolroom-lathe.carrier-seat"), "{names:?}");
    assert!(
        names
            .iter()
            .all(|n| !n.starts_with("toolroom-lathe.carrier-on-")),
        "{names:?}"
    );
}

// ---- modules (cad-core-055; the owner's rulings of 2026-12-03, "modules"
// and "the V&S is the overarching intent"): a module groups assemblies under
// the capability it provides; it has no box and no connections of its own,
// and its public side is derived, every connection that crosses it.

/// A cart of two modules: the body's tray seated on its frame (private to
/// the body), and the running gear's axle mounted under the frame (crossing
/// from the running gear to the body).
const CART: &str = "define  cart :kind product
define  cart.body :kind module :provides \"carries the load\"
define  cart.body.frame :kind part :envelope 1000 mm 600 mm 50 mm
define  cart.body.tray :kind part :envelope 1000 mm 600 mm 100 mm
define  cart.running :kind module :provides \"rolls it over the floor\"
define  cart.running.axle :kind part :envelope 100 mm 600 mm 50 mm
connect cart.body.tray :to cart.body.frame :as tray-seat :on top :from bottom
connect cart.running.axle :to cart.body.frame :as axle-mount :on bottom :from top
";

/// The report shows the product by its modules, before the tree: each
/// module, the capability it provides, and its public side, each crossing
/// connection by name and by the module at the other end; a connection with
/// both ends in one module is said private to it. The modules are in the
/// tree as nodes with no box.
#[test]
fn a_product_reads_by_its_modules_and_what_crosses_between_them() {
    let r = checked(CART);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    println!("{printed}");
    let modules = "modules
  body  provides \"carries the load\"
    public   cart.axle-mount, to running
    private  cart.tray-seat
  running  provides \"rolls it over the floor\"
    public   cart.axle-mount, to body
tree
";
    assert!(printed.starts_with(modules), "{printed}");
    assert_eq!(
        c.nodes(),
        [
            ("cart", "product"),
            ("cart.body", "module"),
            ("cart.body.frame", "part"),
            ("cart.body.tray", "part"),
            ("cart.running", "module"),
            ("cart.running.axle", "part"),
        ]
    );
    // a module has no box: only parts and assemblies are placed
    for a in c.arrangements() {
        let placed: Vec<&str> = a.boxes().into_iter().map(|(p, ..)| p).collect();
        assert!(
            placed
                .iter()
                .all(|p| *p != "cart.body" && *p != "cart.running"),
            "{placed:?}"
        );
    }
    assert!(c.questions().is_empty(), "{:?}", c.questions());
}

/// A brief with no module reads as before: no modules section.
#[test]
fn a_brief_with_no_module_has_no_modules_section() {
    let r = checked(PROA);
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    assert!(printed.starts_with("tree\n"), "{printed}");
    assert!(!printed.contains("modules"), "{printed}");
}

/// The refusals of a module, each a C0097 at its own line: a module is the
/// product's, one name under it, and not a box; it has no connections of its
/// own; `:provides` is a module's, and says something.
#[test]
fn the_refusals_of_a_module() {
    let base = "define cart :kind product
define cart.body :kind module :provides \"carries the load\"
define cart.body.frame :kind part :envelope 1000 mm 600 mm 50 mm
define cart.body.wheels :kind assembly
";
    for (line, says) in [
        (
            "define cart.rig :kind module :envelope 100 mm 100 mm 100 mm",
            "a module is not a box: no `:off` or `:envelope`",
        ),
        (
            "define cart.rig :kind module :off 2",
            "a module is not a box: no `:off` or `:envelope`",
        ),
        (
            "define cart.body.trim :kind module",
            "a module is the product's, one name under it (`cart.rig`), and `cart.body` is not the product",
        ),
        (
            "define cart.body.wheels.hub :kind module",
            "a module is the product's, one name under it (`cart.rig`), and `cart.body.wheels` is not the product",
        ),
        (
            "define cart.body.lid :kind part :provides \"closes it\"",
            "`:provides` is the capability a module provides, said on the module (`define cart.rig :kind module :provides \"…\"`): `cart.body.lid` is a part",
        ),
        (
            "define cart.body.wheels.one :kind alternative :provides \"rolls\"",
            "`:provides` is the capability a module provides, said on the module (`define cart.rig :kind module :provides \"…\"`): `cart.body.wheels.one` is an alternative",
        ),
        (
            "define cart.width :from frame.front :to frame.back :provides \"wide\"",
            "`:provides` is the capability a module provides, said on the module (`define cart.rig :kind module :provides \"…\"`): `cart.width` is a measure",
        ),
        (
            "define cart.rig :kind module :provides \"\"",
            "`:provides` is the capability the module provides, in quotes: `define cart.rig :kind module :provides \"drives the hull by wind\"`",
        ),
        (
            "connect cart.body :to cart.body.frame :as body-seat",
            "`connect` joins a capability to what lies outside it, and `cart.body.frame` lies inside `cart.body`: a capability's public side is what crosses it",
        ),
        (
            "connect cart.body.frame :to cart.body :as body-seat",
            "`connect` joins a capability to what lies outside it, and `cart.body.frame` lies inside `cart.body`: a capability's public side is what crosses it",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + line.lines().count();
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
    // the product says no capability: the V&S is its intent
    let r = checked("define cart :kind product :provides \"carries things\"\n");
    let got = problems(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].starts_with("C0097")
            && got[0].contains("`:provides` is the capability a module provides")
            && got[0].contains("`cart` is the product"),
        "{got:?}"
    );
}

/// The open questions a module adds: a module that says no capability; a
/// module nothing crosses, not yet part of the product; once there is any
/// module, an assembly or part directly under the product, in none.
#[test]
fn a_module_with_no_capability_or_nothing_crossing_and_a_node_in_none_are_open_questions() {
    let brief = format!(
        "{CART}define  cart.brakes :kind module
define  cart.handle :kind part :envelope 50 mm 600 mm 50 mm
connect cart.handle :to cart.body.frame :as handle-mount :on back :from front
define  cart.cover :kind assembly
"
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    let printed = c.to_string();
    println!("{printed}");
    assert!(
        printed.contains(
            "  brakes  provides nothing said yet\n    nothing crosses it: not connected\n"
        ),
        "{printed}"
    );
    assert!(
        printed.contains("    public   cart.handle-mount, to cart.handle, in no module\n"),
        "{printed}"
    );
    let q = c.questions();
    for want in [
        "`cart.brakes` provides nothing said yet (`:provides \"<the capability>\"`)",
        "`cart.brakes` is not connected: not yet part of `cart`",
        "`cart.handle` is in no module: a part directly under `cart` once it has modules",
        "`cart.cover` is in no module: an assembly directly under `cart` once it has modules",
    ] {
        assert!(q.contains(&want.to_owned()), "{want}\n{q:?}");
    }
    assert_eq!(q.len(), 4, "{q:?}");
    // with no module, a node directly under the product is no question
    let r = checked(
        &brief
            .replace(":kind module", ":kind assembly")
            .replace(" :provides \"carries the load\"", "")
            .replace(" :provides \"rolls it over the floor\"", ""),
    );
    let q = concept(&r).questions().to_vec();
    assert!(q.iter().all(|x| !x.contains("module")), "{q:?}");
}

/// A connection made to an assembly with alternatives that no alternative
/// carries is an open question by name (rulings on cad-core-054-R1, point 2).
#[test]
fn a_connection_to_an_assembly_no_alternative_carries_is_an_open_question() {
    let r = checked(&format!("{RIG}connect rig.arm :to rig.base :as arm-stay\n"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let q = concept(&r).questions();
    assert!(
        q.contains(
            &"`rig.arm-stay` is made to `rig.arm`, and no alternative of it carries it (`:carried-by`)"
                .to_owned()
        ),
        "{q:?}"
    );
    // carried by one, it is no longer this question
    let r = checked(&format!(
        "{RIG}connect rig.arm :to rig.base :as arm-stay\nconnect rig.arm-stay :carried-by rig.arm.long.tip :on top :from bottom\n"
    ));
    let q = concept(&r).questions();
    assert!(
        q.iter()
            .all(|x| !x.contains("no alternative of it carries it")),
        "{q:?}"
    );
    // an assembly with no alternatives carries its connections itself
    let r = checked(
        CART.replace(
            "define  cart.running.axle :kind part",
            "define  cart.running.axle :kind assembly",
        )
        .as_str(),
    );
    let q = concept(&r).questions();
    assert!(q.iter().all(|x| !x.contains("carries it")), "{q:?}");
}

/// The proa's brief regrouped by its modules (cad-core-055): the hulls and
/// the beams joined by the two sockets; the pods' joints, the ama clamp and
/// the diagonal stays private to the hulls; the fold joints private to the
/// beams; the rig and the boards each not connected, placeholders, their
/// open questions. Where it stands is as before: outline.
#[test]
fn the_proa_reads_by_its_modules() {
    let r = checked(&brief_file("proa.cad"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    println!("{printed}");
    let modules = "modules
  hulls  provides \"floats and carries the crew, their stores and the helm\"
    public   proa.hull-side-sockets, to beams
    public   proa.ama-side-sockets, to beams
    private  proa.lee-pod-joint
    private  proa.seat-pod-joint
    private  proa.ama-clamp
    private  proa.diagonal-stays
  beams  provides \"holds the ama at sailing width and folds it in, afloat\"
    public   proa.hull-side-sockets, to hulls
    public   proa.ama-side-sockets, to hulls
    private  proa.fold-joints
  rig  provides \"drives the hull by wind\"
    nothing crosses it: not connected
  boards  provides \"steers and resists leeway\"
    nothing crosses it: not connected
tree
";
    assert!(printed.starts_with(modules), "{printed}");
    let c = concept(&r);
    assert_eq!(c.stage(), Stage::Outline);
    assert_eq!(
        c.questions(),
        [
            "`proa.diagonal-stays`: where it lands is not said yet (`:on`, `:from`, `:at`)",
            "`proa.beams.main-beam`: which alternative is not chosen yet, a private choice (proa.beams.main-beam.one-piece; proa.beams.main-beam.twin-jointed, preferred)",
            "`proa.rig` is not connected: not yet part of `proa`",
            "`proa.boards` is not connected: not yet part of `proa`",
        ]
    );
}

/// What each statement rests on (cad-core-056): `:rests-on` names sections
/// of the product's V&S by number, `:chosen` says what was chosen and why;
/// a module's `:rests-on` is its capability's.
const SOURCED: &str = "define  boat :kind product
define  boat.folded :kind state :rests-on \"4\"
define  boat.hulls :kind module :provides \"floats\" :rests-on \"3, 4.1\"
define  boat.hulls.hull  :kind part :envelope 4000 mm 1000 mm 500 mm :rests-on \"2, 4.1.2\" :chosen \"1000 across, from the width budget\"
define  boat.hulls.float :kind part :envelope 3000 mm 400 mm 400 mm :chosen \"a float of 400, as drawn\"
connect boat.hulls.float :to boat.hulls.hull :as clamp :on back :from front
limit   boat.external-envelope.width :at-most 1200 mm :when folded :rests-on \"2\"
";

/// The report gains one line after where the design stands: how many
/// statements rest on the V&S, how many hold something chosen, how many say
/// neither. The product's own line is not counted. The float, naming no
/// section, rests on its module's by its path (cad-core-109 S4).
#[test]
fn the_report_says_how_many_statements_rest_on_the_v_and_s() {
    let r = checked(SOURCED);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    assert!(
        printed.contains(
            "design  outline\nsources  of 6 statements, 5 rest on the V&S, 2 hold something chosen, 1 says neither\n"
        ),
        "{printed}"
    );
}

/// Asked, the check lists the statements resting on a section (and on the
/// sections under it), and the modules whose capability does; the float by
/// its module's, inherited by its path (cad-core-109 S4).
#[test]
fn the_statements_resting_on_a_section_are_listed() {
    use cad_vocab::api::brief::print::{Asking, listed};
    let r = checked(SOURCED);
    assert_eq!(
        listed(&r, &Asking::RestsOn("4.1".to_owned())).as_deref(),
        Ok("resting on 4.1
  line 4  define boat.hulls.hull :kind part :envelope 4000 mm 1000 mm 500 mm
  line 5  define boat.hulls.float :kind part :envelope 3000 mm 400 mm 400 mm
modules whose capability rests on 4.1
  line 3  boat.hulls provides \"floats\": what is under it rests on its capability
")
    );
    assert_eq!(
        listed(&r, &Asking::RestsOn("2".to_owned())).as_deref(),
        Ok("resting on 2
  line 4  define boat.hulls.hull :kind part :envelope 4000 mm 1000 mm 500 mm
  line 7  limit boat.external-envelope.width :at-most 1200 mm :when folded
modules whose capability rests on 2
  none
")
    );
    assert_eq!(
        listed(&r, &Asking::Nothing).as_deref(),
        Ok("resting on nothing
  line 6  connect boat.hulls.float :to boat.hulls.hull :as clamp :on back :from front
")
    );
    assert_eq!(
        listed(&r, &Asking::Chosen).as_deref(),
        Ok("chosen
  line 4  boat.hulls.hull: 1000 across, from the width budget
  line 5  boat.hulls.float: a float of 400, as drawn
")
    );
}

/// An assembly of two alternatives, one preferred and one chosen, each of
/// the two lines saying where it comes from (cad-core-056-R1).
const WEIGHED: &str = "define  boat :kind product
define  boat.beam :kind assembly
define  boat.beam.one :kind alternative
define  boat.beam.two :kind alternative
prefer  boat.beam.one :rests-on \"4.1\" :chosen \"one, until weighed\"
choose  boat.beam.two :because \"it folds\" :rests-on \"4\"
";

/// `prefer` and `choose` are statements too: counted in the sources line and
/// listed, a choice's `:because` being what it holds chosen.
#[test]
fn prefer_and_choose_say_where_they_come_from() {
    use cad_vocab::api::brief::print::{Asking, listed};
    let r = checked(WEIGHED);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    assert!(
        printed.contains(
            "sources  of 5 statements, 2 rest on the V&S, 2 hold something chosen, 3 say neither\n"
        ),
        "{printed}"
    );
    assert_eq!(
        listed(&r, &Asking::RestsOn("4".to_owned())).as_deref(),
        Ok("resting on 4
  line 5  prefer boat.beam.one
  line 6  choose boat.beam.two :because \"it folds\"
modules whose capability rests on 4
  none
")
    );
    assert_eq!(
        listed(&r, &Asking::Chosen).as_deref(),
        Ok("chosen
  line 5  boat.beam.one: one, until weighed
  line 6  boat.beam.two: it folds
")
    );
}

/// The proa's preference rests on V&S 4.1, and a change to it reaches it.
#[test]
fn the_proas_preference_rests_on_its_section() {
    use cad_vocab::api::brief::print::{Asking, listed};
    let r = checked(&brief_file("proa.cad"));
    let list = listed(&r, &Asking::RestsOn("4.1".to_owned())).expect("the brief checks");
    assert!(
        list.contains("  prefer proa.beams.main-beam.twin-jointed\n"),
        "{list}"
    );
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    assert!(
        printed.contains("sources  of 41 statements, 41 rest on the V&S, 18 hold something chosen, 0 say neither\n"),
        "{printed}"
    );
}

/// A brief that says neither reads as today but for the line.
#[test]
fn a_brief_that_says_neither_reads_as_before_but_for_the_line() {
    let r = checked(SMALL);
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    assert_eq!(printed, SMALL_PRINTED);
    let before: String = SMALL_PRINTED
        .lines()
        .filter(|l| !l.starts_with("sources  "))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(before.lines().count(), SMALL_PRINTED.lines().count() - 1);
}

/// The form is checked: sections are numbers; the product takes neither,
/// its intent being its V&S; `choose` takes no `:chosen`, its `:because`
/// being its reason.
#[test]
fn rests_on_names_sections_by_number_and_not_on_the_product() {
    for (line, want) in [
        (
            "define  boat.hull :kind part :rests-on \"three\"",
            "`:rests-on` names sections of the product's V&S by number",
        ),
        (
            "define  boat.hull :kind part :rests-on \"\"",
            "`:rests-on` names sections of the product's V&S by number",
        ),
        (
            "define  boat.hull :kind part :chosen \"\"",
            "`:chosen` is what was chosen and why, in quotes",
        ),
        (
            "choose  boat.hull :because \"x\" :chosen \"y\"",
            "`choose` takes no `:chosen`",
        ),
    ] {
        let r = checked(&format!("define  boat :kind product\n{line}\n"));
        let p = problems(&r);
        assert!(p.iter().any(|x| x.contains(want)), "{line}: {p:?}");
    }
    let r = checked("define  boat :kind product :rests-on \"2\"\n");
    let p = problems(&r);
    assert!(
        p.iter()
            .any(|x| x.contains("the product rests on nothing: it is its V&S")),
        "{p:?}"
    );
}

/// A small V&S: numbered headings, and one that is not.
const BOAT_VS: &str = "# EOP-VS-BOAT-001 — a boat

## 1. Vision

A boat.

## 2. Limits

### 2.1 Width

Not more than 1200.

## Revision record
";

/// The product names its V&S, by its path from the brief's file.
const NAMED: &str = "define  boat :kind product :vision-and-scope \"boat-vs.md\"
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm :rests-on \"2.1, 7\"
limit   boat.external-envelope.width :at-most 1200 mm :rests-on \"2, 7\"
";

/// Each section a statement rests on is a numbered heading of the V&S the
/// product names (`## 2. …`, `### 2.1 …`); one that is not is an open
/// question by name, with the lines that name it. Not a refusal.
#[test]
fn each_section_rested_on_is_a_numbered_heading_of_the_v_and_s() {
    let r = checked(NAMED);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(concept(&r).vision_and_scope(), Some("boat-vs.md"));
    let printed =
        cad_vocab::api::brief::print::printed(&r, Some(BOAT_VS)).expect("the brief checks");
    assert!(
        printed.ends_with(
            "open questions\n  `7` is no numbered heading of `boat-vs.md` (line 2, line 3)\n"
        ),
        "{printed}"
    );
    // every section found: no question
    let all = NAMED.replace(", 7\"", "\"");
    let r = checked(&all);
    let printed =
        cad_vocab::api::brief::print::printed(&r, Some(BOAT_VS)).expect("the brief checks");
    assert!(printed.ends_with("open questions\n  none\n"), "{printed}");
}

/// A V&S named and not found is reported by name; sections rested on with
/// no V&S named are not checked, and that is said.
#[test]
fn a_v_and_s_not_found_or_not_named_is_said() {
    let r = checked(NAMED);
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    assert!(
        printed.ends_with(
            "open questions\n  `boat-vs.md`, the V&S `boat` names, is not found: the sections its statements rest on are not checked\n"
        ),
        "{printed}"
    );
    let r = checked(&NAMED.replace(" :vision-and-scope \"boat-vs.md\"", ""));
    let printed = cad_vocab::api::brief::print::printed(&r, None).expect("the brief checks");
    assert!(
        printed.ends_with(
            "open questions\n  `boat` names no V&S (`:vision-and-scope`): the sections its statements rest on are not checked\n"
        ),
        "{printed}"
    );
    // a brief resting on nothing names no V&S and is asked nothing of it
    let r = checked(SMALL);
    assert_eq!(
        cad_vocab::api::brief::print::printed(&r, None).as_deref(),
        Ok(SMALL_PRINTED)
    );
}

/// `:vision-and-scope` is said on the product, a path in quotes.
#[test]
fn the_v_and_s_is_named_on_the_product() {
    for (brief, want) in [
        (
            "define  boat :kind product\ndefine  boat.hull :kind part :vision-and-scope \"boat-vs.md\"\n",
            "`:vision-and-scope` names the product's V&S, said on the product",
        ),
        (
            "define  boat :kind product :vision-and-scope \"\"\n",
            "`:vision-and-scope` is the path of the product's V&S from the brief's file, in quotes",
        ),
    ] {
        let p = problems(&checked(brief));
        assert!(p.iter().any(|x| x.contains(want)), "{brief}: {p:?}");
    }
}

// ---------------------------------------------------------------------------
// A figure not known is `?`, everywhere (cad-core-056-R2; rulings on
// cad-core-056-R1, the owner's of 2026-12-03): a landing's place, a row's
// spacing, a count and a turn take `?` as an envelope's size and a limit's
// bound do. Each is an open question by name and by which figure; what cannot
// be placed for want of it is not placed, with that reason; nothing is
// guessed, and the rest of the brief places as before.
// ---------------------------------------------------------------------------

/// A hull and a float clamped to it, placed; then five things each wanting
/// one figure.
const GAPS: &str = "define  boat :kind product
define  boat.hull  :kind part :envelope 1000 mm 400 mm 300 mm
define  boat.float :kind part :envelope 500 mm 200 mm 200 mm
define  boat.stud  :kind part :envelope 50 mm 50 mm 50 mm :off ?
define  boat.pad   :kind part :envelope 100 mm 100 mm 20 mm :off 2 :spaced ?
define  boat.cleat :kind part :envelope 80 mm 40 mm 40 mm
define  boat.fin   :kind part :envelope 300 mm 20 mm 200 mm
connect boat.float :to boat.hull :as float-clamp :on back :at 0 mm 0 mm
connect boat.stud  :to boat.hull :as stud-fix :on top
connect boat.pad   :to boat.hull :as pad-fix :on bottom
connect boat.cleat :to boat.hull :as cleat-fix :on top :at ? 100 mm
connect boat.fin   :to boat.hull :as fin-mount :on bottom :turned ? :about z
limit   boat.external-envelope.length :at-most ?
";

#[test]
fn a_figure_not_known_is_an_open_question_and_places_nothing_that_wants_it() {
    let r = checked(GAPS);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!(
        "{}",
        cad_vocab::api::brief::print::printed(&r, None).unwrap()
    );
    for q in [
        "`boat.stud`: how many off is `?` (`:off`)",
        "`boat.pad` is 2 off: its spacing is `?` (`:spaced`)",
        "`boat.cleat-fix`: where it lands on the top face is `?` along x (`:at`)",
        "`boat.fin-mount`: how far it is turned is `?` (`:turned`)",
    ] {
        assert!(
            c.questions().contains(&q.to_owned()),
            "{q}: {:?}",
            c.questions()
        );
    }
    let a = &c.arrangements()[0];
    assert_eq!(
        a.closures(),
        [
            ("boat.float-clamp", Closure::Places("boat.float".to_owned())),
            (
                "boat.stud-fix",
                Closure::NotPlaced("`boat.stud`: how many off is `?`".to_owned())
            ),
            (
                "boat.pad-fix",
                Closure::NotPlaced("`boat.pad` is 2 off: its spacing is `?`".to_owned())
            ),
            (
                "boat.cleat-fix",
                Closure::NotPlaced("where it lands on the top face is `?` along x".to_owned())
            ),
            (
                "boat.fin-mount",
                Closure::NotPlaced("how far it is turned is `?`".to_owned())
            ),
        ]
    );
    // nothing guessed: a count of `?` is not one, a spacing of `?` not zero
    let placed: Vec<&str> = a.boxes().iter().map(|(p, ..)| *p).collect();
    assert_eq!(placed, ["boat.hull", "boat.float"]);
    assert!(matches!(a.verdicts()[0].1, FromBoxes::NotYetTestable(_)));
    // each part not placed says the `?` it waits on
    let printed = cad_vocab::api::brief::print::printed(&r, None).unwrap();
    for line in [
        "not placed        boat.cleat: `boat.cleat-fix`: where it lands on the top face is `?` along x\n",
        "not placed        boat.fin: `boat.fin-mount`: how far it is turned is `?`\n",
    ] {
        assert!(printed.contains(line), "{line}{printed}");
    }
    // the rest places as before: the hull and the float alone
    let alone = GAPS
        .lines()
        .filter(|l| {
            !["boat.stud", "boat.pad", "boat.cleat", "boat.fin", "limit"]
                .iter()
                .any(|w| l.contains(w))
        })
        .collect::<Vec<_>>()
        .join("\n");
    let r0 = checked(&format!("{alone}\n"));
    assert!(r0.problems().is_empty(), "{:?}", problems(&r0));
    assert_eq!(concept(&r0).arrangements()[0].boxes(), a.boxes());
}

/// The tree says `?` where it was written.
#[test]
fn the_tree_shows_a_count_and_a_spacing_not_known() {
    let printed = cad_vocab::api::brief::print::printed(&checked(GAPS), None).unwrap();
    assert!(
        printed.contains("  stud  part, ? off, envelope 50 mm 50 mm 50 mm\n"),
        "{printed}"
    );
    assert!(
        printed.contains("  pad  part, 2 off, ? mm apart, envelope 100 mm 100 mm 20 mm\n"),
        "{printed}"
    );
    assert!(
        printed.contains(
            "rigid, turned ? deg about z in every state, on its bottom from the top at 0 mm 0 mm"
        ),
        "{printed}"
    );
    assert!(
        printed.contains("on its top from the bottom at ? 100 mm"),
        "{printed}"
    );
}

/// Each spelling of `?` a figure takes, with its unit or without, is taken.
#[test]
fn a_figure_not_known_is_taken_with_its_unit_or_without() {
    let base = "define  boat :kind product
define  boat.hull  :kind part :envelope 1000 mm 400 mm 300 mm
define  boat.state :kind state
";
    for (line, question) in [
        (
            "define boat.pad :kind part :off ? off",
            "`boat.pad`: how many off is `?` (`:off`)",
        ),
        (
            "define boat.pad :kind part :off ? :spaced ? mm :along width",
            "`boat.pad`: its spacing is `?` (`:spaced`)",
        ),
        (
            "define boat.pad :kind part :off 3 :spaced ? mm :along width",
            "`boat.pad` is 3 off: its spacing is `?` (`:spaced`)",
        ),
        (
            "define boat.pad :kind part\nconnect boat.pad :to boat.hull :as fix :on top :at ? ?",
            "`boat.fix`: where it lands on the top face is `?` along x and y (`:at`)",
        ),
        (
            "define boat.pad :kind part\nconnect boat.pad :to boat.hull :as fix :from top :at 0 mm ? mm",
            "`boat.fix`: where it lands on the bottom face is `?` along y (`:at`)",
        ),
        (
            "define boat.pad :kind part\nconnect boat.pad :to boat.hull :as fix :on front\nconnect boat.fix :on front :at ? mm 0 mm :when state",
            "`boat.fix`: where it lands on the front face is `?` along x when state (`:at`)",
        ),
        (
            "define boat.pad :kind part\nconnect boat.pad :to boat.hull :as fix :on top :turned ? deg :about x",
            "`boat.fix`: how far it is turned is `?` (`:turned`)",
        ),
        ("limit boat.external-envelope.width :at-least ? mm", ""),
        ("limit boat.external-envelope.width :at-most ?", ""),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        assert!(r.problems().is_empty(), "{line}: {:?}", problems(&r));
        if !question.is_empty() {
            let qs = concept(&r).questions();
            assert!(qs.contains(&question.to_owned()), "{line}: {qs:?}");
        }
    }
}

/// `?` stands for a figure and nothing else: a place is still two of them,
/// a row is still several off, a count is still at least one.
#[test]
fn a_question_mark_is_a_figure_and_the_form_still_holds() {
    let base = "define  boat :kind product
define  boat.hull  :kind part :envelope 1000 mm 400 mm 300 mm
";
    for (line, says) in [
        (
            "define boat.pad :kind part\nconnect boat.pad :to boat.hull :as fix :on top :at ?",
            "`:at` is a place on the face from its centre, two lengths along it",
        ),
        (
            "define boat.pad :kind part :spaced ?",
            "`:spaced` is the spacing of a part several off (`:off 2`)",
        ),
        (
            "define boat.pad :kind part :off 0",
            "`:off` is how many, a whole number of at least one",
        ),
        (
            "define boat.pad :kind part :off 2 :spaced 0 mm :along length",
            "`:spaced` is the spacing of the row, a figure in mm more than 0",
        ),
        (
            "define boat.pad :kind part :off 2 :spaced 100 mm",
            "`:spaced` says the side it is along",
        ),
        (
            "define boat.pad :kind part\nconnect boat.pad :to boat.hull :as fix :at ? ?",
            "`:at` is a place on the face `:on` names",
        ),
        (
            "define boat.pad :kind part\nconnect boat.pad :to boat.hull :as fix :on top :turned 45 deg :about z",
            "a box stays a box",
        ),
    ] {
        let got = problems(&checked(&format!("{base}{line}\n")));
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        assert!(
            got[0].starts_with("C0097") && got[0].contains(says),
            "{line}: {got:?}"
        );
    }
}

/// A connection that says its envelope (cad-core-060; the owner's ruling of
/// 2026-12-02, a connection is a part with a foot in both camps): a plinth
/// 150 high between a hull and a deck. Its box stands on the face it lands
/// on, the hull's top, at the landing's place; the deck lands on its far
/// face, so it stands 150 higher than it would with no envelope.
const PLINTH: &str = "define  boat :kind product
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.deck :kind part :envelope 1000 mm 600 mm 100 mm
connect boat.deck :to boat.hull :as plinth :on top :from bottom :at 500 mm 0 mm :envelope 400 mm 200 mm 150 mm
limit   boat.external-envelope.height :at-most 700 mm
";

#[test]
fn a_connection_s_envelope_stands_off_what_comes_and_is_a_box_of_its_own() {
    let r = checked(PLINTH);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    let a = arrangement(c, "");
    assert_eq!(
        a.boxes(),
        [
            ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 500.0]),
            ("boat.deck", [2000.0, 200.0, 650.0], [3000.0, 800.0, 750.0]),
            (
                "boat.plinth",
                [2300.0, 400.0, 500.0],
                [2700.0, 600.0, 650.0]
            ),
        ]
    );
    assert_eq!(
        a.closures(),
        [("boat.plinth", Closure::Places("boat.deck".to_owned()))]
    );
    assert!(a.overlaps().is_empty(), "{:?}", a.overlaps());
    // counted in the external envelope
    assert_eq!(a.envelope(), Some([4000.0, 1000.0, 750.0]));
    assert_eq!(
        a.verdicts(),
        [(
            "limit boat.external-envelope.height :at-most 700 mm",
            FromBoxes::NotMet {
                figure: 750.0,
                by: 50.0
            }
        )]
    );
    // the report says the connection's size on its line
    let printed = c.to_string();
    assert!(
        printed.contains(
            "  fixed       boat.plinth, boat.deck to boat.hull: rigid in every state, on its top from the bottom at 500 mm 0 mm, envelope 400 mm 200 mm 150 mm\n"
        ),
        "{printed}"
    );
    // with no envelope the connection has no size, as before
    let bare = checked(&PLINTH.replace(" :envelope 400 mm 200 mm 150 mm", ""));
    let a = arrangement(concept(&bare), "");
    assert_eq!(
        a.boxes(),
        [
            ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 500.0]),
            ("boat.deck", [2000.0, 200.0, 500.0], [3000.0, 800.0, 600.0]),
        ]
    );
}

/// An interface's box stands with the part that brings it (cad-core-068,
/// item 3; reversing rulings on cad-core-060, point 2, first half): a
/// quarter-turn landing turns what comes and its connection's box with it,
/// the plinth's 400 along now lying across y. A connection landing on a part
/// that is itself turned, brought by a part standing as that one stands,
/// stands as they do.
#[test]
fn a_connection_s_box_stands_with_the_part_that_brings_it() {
    let about_z = PLINTH.replace(":at 500 mm 0 mm", ":at 500 mm 0 mm :turned 90 deg :about z");
    let r = checked(&about_z);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.boxes(),
        [
            ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 500.0]),
            ("boat.deck", [2200.0, 0.0, 650.0], [2800.0, 1000.0, 750.0]),
            (
                "boat.plinth",
                [2400.0, 300.0, 500.0],
                [2600.0, 700.0, 650.0]
            ),
        ]
    );
    // a step on the turned deck, brought by a cabin standing as the deck
    // stands: its 300 along lies across y, and it is 20 high
    let stepped = format!(
        "{about_z}define  boat.cabin :kind part :envelope 200 mm 200 mm 100 mm
connect boat.cabin :to boat.deck :as step :on top :from bottom :envelope 300 mm 100 mm 20 mm
"
    );
    let r = checked(&stepped);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.boxes()[2..],
        [
            ("boat.cabin", [2400.0, 400.0, 770.0], [2600.0, 600.0, 870.0]),
            (
                "boat.plinth",
                [2400.0, 300.0, 500.0],
                [2600.0, 700.0, 650.0]
            ),
            ("boat.step", [2450.0, 350.0, 750.0], [2550.0, 650.0, 770.0]),
        ]
    );
}

/// Turned about an axis along the face it lands on, what comes stands off
/// by its connection's size as it stands with it: the plinth's 200 across
/// stands up, so the deck stands 200 off the hull and not 150.
#[test]
fn turned_about_x_what_comes_stands_off_by_the_connection_as_it_stands() {
    let about_x = PLINTH.replace(":at 500 mm 0 mm", ":at 500 mm 0 mm :turned 90 deg :about x");
    let r = checked(&about_x);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.boxes(),
        [
            ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 500.0]),
            ("boat.deck", [2000.0, 450.0, 700.0], [3000.0, 550.0, 1300.0]),
            (
                "boat.plinth",
                [2300.0, 425.0, 500.0],
                [2700.0, 575.0, 700.0]
            ),
        ]
    );
    assert_eq!(
        a.closures(),
        [("boat.plinth", Closure::Places("boat.deck".to_owned()))]
    );
}

/// A part not yet designed, landing turned: its interface's box is placed on
/// the host turned with it, though the part itself is not placed.
#[test]
fn an_interface_on_its_host_is_turned_with_the_part_not_yet_designed() {
    let turned = FLANGE.replace(
        ":at 1000 mm 0 mm :envelope 300 mm 300 mm 50 mm",
        ":at 1000 mm 0 mm :turned 90 deg :about z :envelope 400 mm 200 mm 50 mm",
    );
    let r = checked(&turned);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.boxes()[2],
        ("boat.flange", [2900.0, 300.0, -50.0], [3100.0, 700.0, 0.0])
    );
    assert!(
        a.to_string()
            .contains("  not placed        boat.drive: `boat.drive` has a `?` in its envelope\n"),
        "{a}"
    );
}

/// A `?` in a connection's envelope is an open question, by which figure;
/// nothing is placed across it, with that reason, and a limit is judged on
/// what is placed so far.
#[test]
fn a_question_mark_in_a_connection_s_envelope_is_an_open_question() {
    let open = PLINTH.replace("200 mm 150 mm", "200 mm ?");
    let r = checked(&open);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let c = concept(&r);
    assert!(
        c.questions()
            .contains(&"`boat.plinth`: its envelope's height is `?`".to_owned()),
        "{:?}",
        c.questions()
    );
    let a = arrangement(c, "");
    assert_eq!(
        a.boxes(),
        [("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 500.0])]
    );
    assert_eq!(
        a.closures(),
        [(
            "boat.plinth",
            Closure::NotPlaced("its envelope's height is `?`".to_owned())
        )]
    );
    assert!(
        a.to_string().contains(
            "  not placed        boat.deck: `boat.plinth`: its envelope's height is `?`\n"
        ),
        "{a}"
    );
    assert_eq!(
        a.verdicts()[0].1,
        FromBoxes::MetSoFar {
            figure: 500.0,
            not_yet_in: vec!["boat.deck".to_owned(), "boat.plinth".to_owned()]
        }
    );
}

/// A connection's envelope is public, said once, on the line that makes it:
/// not on a line about it in a state, not on a carrier's line.
#[test]
fn a_connection_s_envelope_is_said_once_on_the_line_that_makes_it() {
    let states = "define  boat :kind product
define  boat.afloat :kind state
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.deck :kind part :envelope 1000 mm 600 mm 100 mm
connect boat.deck :to boat.hull :as plinth :on top :from bottom
connect boat.plinth :allows turn :about z :when afloat :envelope 400 mm 200 mm 150 mm
";
    let r = checked(states);
    let p = problems(&r);
    assert!(
        p.iter().any(|e| e.contains(
            "a connection's envelope is public, said once, on the line that makes it: `connect boat.deck :to boat.hull :as plinth … :envelope l w h`"
        ) && e.ends_with("(line 6)")),
        "{p:?}"
    );
}

// ---------------------------------------------------------------------------
// `require` (cad-core-066; rulings on cad-core-065, option A): what a brief
// requires of a thing, one statement to one verdict, judged from the boxes
// where the engine can and recorded where it cannot. One that cannot be
// judged is never met.
// ---------------------------------------------------------------------------

use cad_vocab::api::brief::{
    boxes::Required,
    print::{Asking, listed, printed},
};

/// A small brief: a hull in two states, one requirement that needs loads,
/// one that needs a trial.
const REQUIRED: &str = "define  boat :kind product :vision-and-scope \"vs.md\"
define  boat.afloat  :kind state
define  boat.aground :kind state
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm :rests-on \"6\"
require boat.hull :needs loads :says \"the bottom takes the ground\" :rests-on \"6\"
require boat :needs trials :says \"crosses the Atlantic\" :when afloat
";

const NEEDS_LOADS: &str = "require boat.hull :needs loads :says \"the bottom takes the ground\"";
const NEEDS_TRIALS: &str = "require boat :needs trials :says \"crosses the Atlantic\" :when afloat";

/// Recorded, not judged: in every state it holds in, "not yet testable:
/// needs loads" (or trials), never met; each in the state `:when` names, else
/// in every state.
#[test]
fn a_requirement_that_needs_loads_or_trials_is_recorded_and_never_met() {
    let r = checked(REQUIRED);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    let afloat = arrangement(c, "afloat");
    assert_eq!(
        afloat.requirements(),
        [
            (
                NEEDS_LOADS,
                Required::NotYetTestable("needs loads".to_owned())
            ),
            (
                NEEDS_TRIALS,
                Required::NotYetTestable("needs trials".to_owned())
            ),
        ]
    );
    assert_eq!(
        arrangement(c, "aground").requirements(),
        [(
            NEEDS_LOADS,
            Required::NotYetTestable("needs loads".to_owned())
        )]
    );
    for a in c.arrangements() {
        assert!(
            a.requirements()
                .iter()
                .all(|(_, v)| !matches!(v, Required::Met(_))),
            "never met"
        );
    }
    // the report lists them with the limits, each state's
    let printed = c.to_string();
    assert!(
        printed.contains(&format!(
            "boxes, afloat\n  boat.hull  x 0..4000  y 0..1000  z 0..500\n  envelope          4000 mm 1000 mm 500 mm\n  not yet testable  {NEEDS_LOADS}: needs loads\n  not yet testable  {NEEDS_TRIALS}: needs trials\n"
        )),
        "{printed}"
    );
    // counted in the sources line
    assert!(
        printed.contains(
            "sources  of 5 statements, 2 rest on the V&S, 0 hold something chosen, 3 say neither\n"
        ),
        "{printed}"
    );
}

/// A requirement rests on a section as any statement does: listed under it,
/// and by the delta when the section reads differently.
#[test]
fn a_requirement_is_listed_by_what_it_rests_on_and_by_the_delta() {
    let r = checked(REQUIRED);
    let said = listed(&r, &Asking::RestsOn("6".to_owned())).unwrap();
    assert!(
        said.contains(&format!("  line 5  {NEEDS_LOADS}\n")),
        "{said}"
    );
    let d = cad_vocab::api::brief::print::delta(
        &r,
        "## 6. Uses\nit dries out\n",
        "## 6. Uses\nit dries out and is beached\n",
        "vs-next.md",
    )
    .unwrap();
    let full = d.printed(None, true);
    assert!(
        full.contains(&format!("      line 5  {NEEDS_LOADS}\n")),
        "{full}"
    );
}

/// A brief with no box to arrange still lists what it requires.
#[test]
fn a_brief_with_no_box_lists_its_requirements() {
    let r = checked(
        "define  boat :kind product\nrequire boat :needs trials :says \"crosses the Atlantic\"\n",
    );
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let out = printed(&r, None).unwrap();
    assert!(
        out.contains(
            "requirements\n  not yet testable  require boat :needs trials :says \"crosses the Atlantic\": needs trials\n"
        ),
        "{out}"
    );
}

/// `require`'s refusals, each a C0097 at its own line.
#[test]
fn require_s_refusals_are_each_given_at_their_line() {
    let base = "define  boat :kind product
define  boat.afloat :kind state
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
";
    for (line, says) in [
        (
            "require boat.hull :needs loads",
            "`:needs` goes with what is required, in words: `:says \"…\"`",
        ),
        (
            "require boat.hull :says \"it floats\"",
            "a requirement says what is required",
        ),
        (
            "require boat.hull :needs wind :says \"it floats\"",
            "`:needs` names a referee: loads, trials",
        ),
        (
            "require boat.hull :needs loads :says \"\"",
            "`:says` is what is required, in quotes",
        ),
        (
            "require boat.deck :needs loads :says \"it floats\"",
            "`boat.deck` is not defined above it",
        ),
        (
            "require boat.afloat :needs loads :says \"it floats\"",
            "`boat.afloat` is a state: a state is said with `:when`",
        ),
        (
            "require boat.hull :needs loads :says \"it floats\" :when sailing",
            "`:when sailing` names no state declared above it",
        ),
        (
            "require boat.hull :needs loads :says \"it floats\" :needs trials",
            "`:needs` is given twice",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + 1;
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

/// A brief that states no requirement reads as it did: nothing of
/// `require` in its report.
#[test]
fn a_brief_with_no_requirement_reads_as_before() {
    let r = checked(BOXES);
    let printed = concept(&r).to_string();
    assert!(!printed.contains("require"), "{printed}");
    assert!(!printed.contains("requirements"), "{printed}");
    for a in concept(&r).arrangements() {
        assert!(a.requirements().is_empty());
    }
}

/// Where alternatives are weighed, each requirement stands side by side
/// with the limits, one verdict for each alternative taken.
#[test]
fn a_requirement_stands_side_by_side_where_alternatives_are_weighed() {
    let line = "require proa.ama :needs loads :says \"the ama takes a wave\"";
    let r = checked(&format!("{PROA}{line}\n"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let printed = concept(&r).to_string();
    let block = printed
        .split("side by side, sailing\n")
        .nth(1)
        .expect("weighed in sailing");
    let rows = format!(
        "  {line}\n    {:40}  not yet testable: needs loads\n    {:40}  not yet testable: needs loads\n",
        "proa.main-beam.twin", "proa.main-beam.single"
    );
    assert!(block.contains(&rows), "{printed}");
}

/// A small brief for the conditions judged from boxes: a hull, a float
/// clamped beside it (touching at y 1000), a deck on the hull's top, a hatch
/// landed where the deck is (so into it by 50 up), and a mast whose height
/// is `?`, so not placed. Boxes: hull x 0..4000 y 0..1000 z 0..500; float
/// x 500..3500 y 1000..1400 z 50..450; deck x 1500..2500 y 200..800
/// z 500..600; hatch x 1900..2100 y 400..600 z 500..550.
const CONDITIONS: &str = "define  boat :kind product
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.float :kind part :envelope 3000 mm 400 mm 400 mm
define  boat.deck  :kind part :envelope 1000 mm 600 mm 100 mm
define  boat.hatch :kind part :envelope 200 mm 200 mm 50 mm
define  boat.mast  :kind part :envelope 100 mm 100 mm ?
connect boat.float :to boat.hull :as clamp :on back :from front
connect boat.deck  :to boat.hull :as step :on top :from bottom
connect boat.hatch :to boat.hull :as hatch-step :on top :from bottom
connect boat.mast  :to boat.deck :as mast-step :on top :from bottom
";

/// `:clear-of` and `:bears-on`, from the boxes with no kernel: met with what
/// was found; not met with the figure and by how much; not yet testable
/// where a box is not placed.
#[test]
fn clear_of_and_bears_on_are_judged_from_the_boxes() {
    let lines = [
        (
            "require boat.deck :bears-on boat.hull",
            Required::Met(
                "its bottom on `boat.hull`'s top at z 500 mm, over 1000 mm by 600 mm".to_owned(),
            ),
        ),
        (
            "require boat.float :clear-of boat.hull",
            Required::Met("0 mm apart".to_owned()),
        ),
        (
            "require boat.float :clear-of boat.hull :by 50 mm",
            Required::NotMet("0 mm apart, 50 mm short of 50 mm".to_owned()),
        ),
        (
            "require boat.deck :clear-of boat.float :by 100 mm",
            Required::Met("206.155 mm apart, at least 100 mm".to_owned()),
        ),
        (
            "require boat.float :bears-on boat.hull",
            Required::NotMet(
                "`boat.float` does not stand over `boat.hull`: their footprints are 0 mm apart"
                    .to_owned(),
            ),
        ),
        (
            "require boat.hatch :clear-of boat.deck",
            Required::NotMet("`boat.hatch` and `boat.deck` overlap, by 50 mm up z".to_owned()),
        ),
        (
            "require boat.hatch :bears-on boat.deck",
            Required::NotMet("`boat.hatch` is into `boat.deck`, by 50 mm up z".to_owned()),
        ),
        (
            "require boat.deck :bears-on boat.float",
            Required::NotMet(
                "`boat.deck` does not stand over `boat.float`: their footprints are 200 mm apart"
                    .to_owned(),
            ),
        ),
        (
            "require boat.mast :clear-of boat.hull",
            Required::NotYetTestable(
                "not placed: `boat.mast` has a `?` in its envelope".to_owned(),
            ),
        ),
        (
            "require boat.mast :bears-on boat.deck",
            Required::NotYetTestable(
                "not placed: `boat.mast` has a `?` in its envelope".to_owned(),
            ),
        ),
        (
            "require boat.float :clear-of boat.deck :by ? mm",
            Required::NotYetTestable("206.155 mm apart, and the least gap is `? mm`".to_owned()),
        ),
    ];
    let brief: String = std::iter::once(CONDITIONS.to_owned())
        .chain(lines.iter().map(|(l, _)| format!("{l}\n")))
        .collect();
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    let a = arrangement(c, "");
    let got = a.requirements();
    for ((line, want), (said, verdict)) in lines.iter().zip(&got) {
        assert_eq!((said, verdict), (line, want));
    }
    assert_eq!(got.len(), lines.len());
    // the report's lines, as a limit's
    let printed = c.to_string();
    for want in [
        "  met               require boat.float :clear-of boat.hull: 0 mm apart\n",
        "  not met           require boat.float :clear-of boat.hull :by 50 mm: 0 mm apart, 50 mm short of 50 mm\n",
        "  not yet testable  require boat.mast :clear-of boat.hull: not placed: `boat.mast` has a `?` in its envelope\n",
    ] {
        assert!(printed.contains(want), "{want}\n{printed}");
    }
}

/// A condition's refusals, each a C0097 at its own line.
#[test]
fn a_condition_s_refusals_are_each_given_at_their_line() {
    let base = "define  boat :kind product
define  boat.afloat :kind state
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.deck :kind part :envelope 1000 mm 600 mm 100 mm
define  boat.hull.keel :kind part :envelope 1000 mm 100 mm 100 mm
";
    for (line, says) in [
        (
            "require boat.deck :clear-of boat.hull :bears-on boat.hull",
            "a requirement states one condition",
        ),
        (
            "require boat.deck :clear-of boat.hull :needs loads :says \"x\"",
            "`:needs` is said of what cannot be judged yet, and a condition is judged",
        ),
        (
            "require boat.deck :bears-on boat.hull :by 10 mm",
            "`:by` is the least gap `:clear-of` keeps",
        ),
        (
            "require boat.deck :clear-of boat.hull :by -10 mm",
            "`:by` is the least gap, a figure in mm of at least 0",
        ),
        (
            "require boat.deck :clear-of boat.mast",
            "`boat.mast` is not defined above it",
        ),
        (
            "require boat.deck :clear-of boat.afloat",
            "`:clear-of` is between two parts or assemblies, and `boat.afloat` is a state",
        ),
        (
            "require boat :bears-on boat.hull",
            "`:bears-on` is between two parts or assemblies, and `boat` is the product",
        ),
        (
            "require boat.deck :clear-of boat.deck",
            "`boat.deck` is required of itself",
        ),
        (
            "require boat.hull.keel :clear-of boat.hull",
            "`boat.hull.keel` lies under `boat.hull`",
        ),
        ("require boat.hull", "a requirement says what is required"),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + 1;
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

/// `:says` beside a condition (rulings on cad-core-066, point 1): the
/// designer's own words, carried on the line and not read into; the
/// condition is judged as it is without them.
#[test]
fn says_may_stand_beside_a_condition_and_is_not_read_into() {
    let bare = "require boat.hatch :bears-on boat.deck";
    let said =
        "require boat.hatch :bears-on boat.deck :says \"the hatch sits on the deck, not in it\"";
    let verdict = |line: &str| {
        let r = checked(&format!("{CONDITIONS}{line}\n"));
        assert!(r.problems().is_empty(), "{line}: {:?}", problems(&r));
        let c = concept(&r);
        let got = arrangement(c, "").requirements();
        let [(text, v)] = got.as_slice() else {
            panic!("{line}: {got:?}");
        };
        assert_eq!(*text, line);
        (v.clone(), c.to_string())
    };
    let (alone, _) = verdict(bare);
    let (beside, printed) = verdict(said);
    assert_eq!(beside, alone);
    assert_eq!(
        alone,
        Required::NotMet("`boat.hatch` is into `boat.deck`, by 50 mm up z".to_owned())
    );
    assert!(
        printed.contains(&format!("  not met           {said}: ")),
        "{printed}"
    );
    // still one condition to a line, and `:says` is still in quotes
    for (line, refused) in [
        (
            "require boat.hatch :bears-on boat.deck :clear-of boat.hull :says \"x\"",
            "a requirement states one condition",
        ),
        (
            "require boat.hatch :bears-on boat.deck :says \"\"",
            "`:says` is what is required, in quotes",
        ),
    ] {
        let got = problems(&checked(&format!("{CONDITIONS}{line}\n")));
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        assert!(
            got[0].starts_with("C0097") && got[0].contains(refused),
            "{line}: {got:?}"
        );
    }
}

/// `limit … :when` names a declared state, as `require` does (rulings on
/// cad-core-066, point 5): an undeclared state, or an alternative, refused
/// at its line.
#[test]
fn a_limit_s_when_names_a_declared_state() {
    let base = "define proa :kind product
define proa.folded :kind state
define proa.main-beam :kind assembly
define proa.main-beam.twin :kind alternative
";
    let fine = format!("{base}limit proa.external-envelope.width :at-most 2550 mm :when folded\n");
    let r = checked(&fine);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    for (line, says) in [
        (
            "limit proa.external-envelope.width :at-most 2550 mm :when sailing",
            "`:when sailing` names no state declared above it",
        ),
        (
            "limit proa.external-envelope.width :at-most 2550 mm :when twin",
            "`:when` takes a state, and `twin` is an alternative",
        ),
    ] {
        let got = problems(&checked(&format!("{base}{line}\n")));
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + 1;
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

/// A beam socketed to a hull, an ama on the beam: rigid sailing, the socket
/// turning while folding, the ama let go when trailering; a stay with no
/// connection yet.
const LOCKED: &str = "define  rig :kind product
define  rig.sailing :kind state
define  rig.folding :kind state
define  rig.trailering :kind state
define  rig.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define  rig.beam :kind part :envelope 200 mm 2000 mm 200 mm
define  rig.ama  :kind part :envelope 3000 mm 400 mm 400 mm
define  rig.stay :kind part :envelope 100 mm 100 mm 100 mm
connect rig.beam :to rig.hull :as socket :on back :from front
connect rig.socket :allows turn :about z :when folding
connect rig.ama :to rig.beam :as ama-socket :on back :from front
connect rig.ama-socket :released :when trailering
require rig.ama :locked-to rig.hull
require rig.stay :locked-to rig.hull :when sailing
";

/// `:locked-to`, from the connections in the state: locked where every
/// connection between the two is rigid; not met where one allows a
/// movement, or is let go; not yet testable where nothing joins them yet.
#[test]
fn locked_to_is_judged_from_the_connections_in_each_state() {
    let r = checked(LOCKED);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    let ama = "require rig.ama :locked-to rig.hull";
    let stay = "require rig.stay :locked-to rig.hull :when sailing";
    assert_eq!(
        arrangement(c, "sailing").requirements(),
        [
            (
                ama,
                Required::Met("nothing between them is free to move in this state".to_owned())
            ),
            (
                stay,
                Required::NotYetTestable(
                    "nothing joins `rig.stay` to `rig.hull` in this state: how it is held is not said yet"
                        .to_owned()
                )
            ),
        ]
    );
    assert_eq!(
        arrangement(c, "folding").requirements(),
        [(
            ama,
            Required::NotMet(
                "free to move in this state: across `rig.socket`, which allows turn about z"
                    .to_owned()
            )
        )]
    );
    assert_eq!(
        arrangement(c, "trailering").requirements(),
        [(
            ama,
            Required::NotMet("let go in this state: `rig.ama-socket` is released".to_owned())
        )]
    );
}

/// Where a loop of connections is what would lock the two (a stay from the
/// ama to the hull, each end turning, beside the turning socket), the boxes
/// do not count freedoms: not yet testable, never met.
#[test]
fn locked_to_through_a_loop_is_not_yet_testable() {
    let looped = format!(
        "{LOCKED}connect rig.stay :to rig.hull :as stay-foot
connect rig.stay-foot :allows turn :about z :when folding
connect rig.ama :to rig.stay :as stay-head
connect rig.stay-head :allows turn :about z :when folding
"
    );
    let r = checked(&looped);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let c = concept(&r);
    assert_eq!(
        arrangement(c, "folding").requirements(),
        [(
            "require rig.ama :locked-to rig.hull",
            Required::NotYetTestable(
                "a loop of connections is what would lock it (`rig.socket`, `rig.stay-foot`, `rig.stay-head`): the boxes do not count freedoms"
                    .to_owned()
            )
        )]
    );
    // rigid in sailing, through either way round the loop
    assert!(matches!(
        &arrangement(c, "sailing").requirements()[0].1,
        Required::Met(_)
    ));
}

/// `:locked-to` is a condition as the others are: one to a line, between
/// two parts or assemblies.
#[test]
fn locked_to_is_refused_as_the_other_conditions_are() {
    for (line, says) in [
        (
            "require rig.ama :locked-to rig.hull :clear-of rig.hull",
            "a requirement states one condition",
        ),
        (
            "require rig.ama :locked-to rig.sailing",
            "`:locked-to` is between two parts or assemblies, and `rig.sailing` is a state",
        ),
        (
            "require rig.ama :locked-to rig.hull :needs trials :says \"x\"",
            "`:needs` is said of what cannot be judged yet",
        ),
    ] {
        let got = problems(&checked(&format!("{LOCKED}{line}\n")));
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        assert!(
            got[0].starts_with("C0097") && got[0].contains(says),
            "{line}: {got:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// The known unknown (T9.1, cad-core-068; V&S Q16, ruled 2026-12-15, option
// (b)): an interface is a specification and belongs to its part; where it
// attaches is its position, and stays free. A stated interface is placed on
// its host whatever is behind it.
// ---------------------------------------------------------------------------

/// A hull, a drive not yet designed (`? ? ?`), its flange specified with a
/// box of its own landing on the hull's underside, a propeller hanging off
/// the drive and a skeg on the hull beside the flange.
const FLANGE: &str = "define  boat :kind product
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.drive :kind part :envelope ? ? ?
define  boat.prop  :kind part :envelope 300 mm 300 mm 300 mm
define  boat.skeg  :kind part :envelope 400 mm 100 mm 200 mm
connect boat.drive :to boat.hull :as flange :on bottom :from top :at 1000 mm 0 mm :envelope 300 mm 300 mm 50 mm
connect boat.prop :to boat.drive :as shaft :on bottom :from top
connect boat.skeg :to boat.hull :as skeg-root :on bottom :from top :at 1100 mm 0 mm
limit   boat.external-envelope.height :at-most 900 mm
";

/// The flange is placed on the hull though the drive is `? ? ?`: drawn,
/// counted in the external envelope and judged for clearance (it overlaps
/// the skeg). The drive is not placed, its size not known, and the
/// propeller hanging off it still waits on it; nothing is guessed.
#[test]
fn a_stated_interface_is_placed_on_its_host_whatever_is_behind_it() {
    let r = checked(FLANGE);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let c = concept(&r);
    println!("{c}");
    let a = arrangement(c, "");
    assert_eq!(
        a.boxes(),
        [
            ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 500.0]),
            ("boat.skeg", [2900.0, 450.0, -200.0], [3300.0, 550.0, 0.0]),
            ("boat.flange", [2850.0, 350.0, -50.0], [3150.0, 650.0, 0.0]),
        ]
    );
    assert_eq!(
        a.closures(),
        [
            (
                "boat.flange",
                Closure::NotPlaced("`boat.drive` has a `?` in its envelope".to_owned())
            ),
            (
                "boat.shaft",
                Closure::NotPlaced("`boat.drive` has a `?` in its envelope".to_owned())
            ),
            ("boat.skeg-root", Closure::Places("boat.skeg".to_owned())),
        ]
    );
    // judged for clearance
    assert_eq!(a.overlaps(), [("boat.skeg", "boat.flange")]);
    // counted in the envelope so far; the flange is in, the drive and what
    // hangs off it are not
    let printed = a.to_string();
    for line in [
        "  not placed        boat.drive: `boat.drive` has a `?` in its envelope\n",
        "  interface         boat.flange: placed, on `boat.hull`; its part `boat.drive` is not: `boat.drive` has a `?` in its envelope\n",
        "  not placed        boat.prop: no connection with a landing reaches it from `boat.hull`\n",
        "  envelope          so far 4000 mm 1000 mm 700 mm; not yet in: `boat.drive`, `boat.prop`\n",
    ] {
        assert!(printed.contains(line), "{line}\n{printed}");
    }
    // the interface line takes the place of the closure's (cad-core-070)
    assert!(
        !printed.contains("  not placed        boat.flange"),
        "{printed}"
    );
    assert_eq!(
        a.verdicts(),
        [(
            "limit boat.external-envelope.height :at-most 900 mm",
            FromBoxes::MetSoFar {
                figure: 700.0,
                not_yet_in: vec!["boat.drive".to_owned(), "boat.prop".to_owned()]
            }
        )]
    );
    // the drive is still an open question, by its figures
    assert!(
        c.questions()
            .contains(&"`boat.drive`: its envelope's length, width and height are `?`".to_owned()),
        "{:?}",
        c.questions()
    );
}

/// The flange's brief with its specification and its position said apart
/// (cad-core-068, item 2): the line that makes the connection says what it
/// is, its size and what it allows; a line of its own says where it lands.
/// Each rests on its own section of the V&S.
const FLANGE_APART: &str = "define  boat :kind product :vision-and-scope \"vs.md\"
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.drive :kind part :envelope ? ? ?
define  boat.prop  :kind part :envelope 300 mm 300 mm 300 mm
define  boat.skeg  :kind part :envelope 400 mm 100 mm 200 mm
connect boat.drive :to boat.hull :as flange :envelope 300 mm 300 mm 50 mm :rests-on \"4\"
connect boat.flange :on bottom :from top :at 1000 mm 0 mm :rests-on \"5\" :chosen \"aft of the skeg's root\"
connect boat.prop :to boat.drive :as shaft :on bottom :from top
connect boat.skeg :to boat.hull :as skeg-root :on bottom :from top :at 1100 mm 0 mm
limit   boat.external-envelope.height :at-most 900 mm
";

const FLANGE_V1: &str =
    "## 4. The drive\nits flange 300 square, 50 deep\n## 5. Where it goes\naft, under the hull\n";
const FLANGE_V2: &str = "## 4. The drive\nits flange 300 square, 50 deep\n## 5. Where it goes\nforward, under the hull\n";

/// Said apart, the brief reads as it does said on one line: the same boxes,
/// the same closures; the report shows the interface and its position on
/// lines of their own.
#[test]
fn an_interface_and_its_position_are_said_apart() {
    let one = checked(FLANGE);
    let r = checked(FLANGE_APART);
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        problems(&r)
    );
    let c = concept(&r);
    println!("{c}");
    let (a, b) = (arrangement(c, ""), arrangement(concept(&one), ""));
    assert_eq!(a.boxes(), b.boxes());
    assert_eq!(a.closures(), b.closures());
    let printed = c.to_string();
    assert!(
        printed.contains(
            "  fixed       boat.flange, boat.drive to boat.hull: rigid in every state, envelope 300 mm 300 mm 50 mm\n              position in every state, on its bottom from the top at 1000 mm 0 mm\n"
        ),
        "{printed}"
    );
    // said on one line, it reads as before: no line of position
    assert!(!concept(&one).to_string().contains("position"));
    // each line has its own sources
    let rests = |s: &str| listed(&r, &Asking::RestsOn(s.to_owned())).unwrap();
    assert!(
        rests("4").contains(
            "  line 6  the interface `boat.flange`: connect boat.drive :to boat.hull :as flange :envelope 300 mm 300 mm 50 mm\n"
        ),
        "{}",
        rests("4")
    );
    assert!(
        rests("5").contains(
            "  line 7  the position of `boat.flange`: connect boat.flange :on bottom :from top :at 1000 mm 0 mm\n"
        ),
        "{}",
        rests("5")
    );
    assert!(!rests("5").contains("line 6"), "{}", rests("5"));
    let chosen = listed(&r, &Asking::Chosen).unwrap();
    assert!(
        chosen.contains("  line 7  boat.flange: aft of the skeg's root\n"),
        "{chosen}"
    );
}

/// The position moved: the flange's box, and nothing of the interface,
/// moves. The report's interface line reads the same, its position line
/// differently; the delta lists the position under the section that reads
/// differently and the interface under none.
#[test]
fn a_position_moved_moves_the_box_and_leaves_the_interface_untouched() {
    let moved = FLANGE_APART.replace(":at 1000 mm 0 mm", ":at -1000 mm 0 mm");
    let (was, is) = (checked(FLANGE_APART), checked(&moved));
    let (cw, ci) = (concept(&was), concept(&is));
    let flange = |c: &Concept| {
        arrangement(c, "")
            .boxes()
            .into_iter()
            .find(|(p, ..)| *p == "boat.flange")
            .map(|(_, lo, hi)| (lo, hi))
    };
    assert_eq!(
        flange(cw),
        Some(([2850.0, 350.0, -50.0], [3150.0, 650.0, 0.0]))
    );
    assert_eq!(
        flange(ci),
        Some(([850.0, 350.0, -50.0], [1150.0, 650.0, 0.0]))
    );
    // moved clear of the skeg
    assert!(arrangement(ci, "").overlaps().is_empty());
    let line = |c: &Concept, starts: &str| {
        c.to_string()
            .lines()
            .find(|l| l.trim_start().starts_with(starts))
            .map(ToOwned::to_owned)
    };
    let interface = "fixed       boat.flange,";
    assert_eq!(line(cw, interface), line(ci, interface));
    assert_eq!(
        line(ci, "position").as_deref(),
        Some("              position in every state, on its bottom from the top at -1000 mm 0 mm")
    );
    let d = cad_vocab::api::brief::print::delta(&is, FLANGE_V1, FLANGE_V2, "vs-next.md").unwrap();
    let summary = d.printed(None, false);
    assert!(
        summary.contains("  4  The drive: the same, 1 statement rests on it\n"),
        "{summary}"
    );
    assert!(
        summary.contains("  5  Where it goes: reads differently, 1 statement rests on it\n"),
        "{summary}"
    );
    let full = d.printed(None, true);
    assert!(
        full.contains(
            "  5  Where it goes\n    resting on 5\n      line 7  the position of `boat.flange`: connect boat.flange :on bottom :from top :at -1000 mm 0 mm\n"
        ),
        "{full}"
    );
    assert!(!full.contains("the interface"), "{full}");
}

/// A position is said once: on the line that makes the connection, or on a
/// line of its own in every state, not both; a line of its own in every
/// state says the position and nothing else. A carried connection's
/// position is its carrier's, as before.
#[test]
fn a_position_is_said_once_and_a_line_of_its_own_says_only_it() {
    let base = "define  boat :kind product
define  boat.afloat :kind state
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.deck :kind part :envelope 1000 mm 600 mm 100 mm
";
    for (lines, says) in [
        (
            "connect boat.deck :to boat.hull :as plinth :on top :from bottom\nconnect boat.plinth :on top :from bottom :at 100 mm 0 mm",
            "where `boat.plinth` lands is said on the line that makes it: its position is said once",
        ),
        (
            "connect boat.deck :to boat.hull :as plinth\nconnect boat.plinth :on top :from bottom\nconnect boat.plinth :on top :from bottom :at 100 mm 0 mm",
            "`boat.plinth`'s position in every state is said once",
        ),
        (
            "connect boat.deck :to boat.hull :as plinth\nconnect boat.plinth :on top :from bottom :allows slide :about x",
            "a line on the connection `boat.plinth` says the state it holds in",
        ),
    ] {
        let got = problems(&checked(&format!("{base}{lines}\n")));
        assert_eq!(got.len(), 1, "{lines}: {got:?}");
        assert!(
            got[0].starts_with("C0097") && got[0].contains(says),
            "{lines}: {got:?}"
        );
    }
    // in a state, a line of its own says how it holds there, as before
    let r = checked(&format!(
        "{base}connect boat.deck :to boat.hull :as plinth\nconnect boat.plinth :on top :from bottom\nconnect boat.plinth :on top :from bottom :at 100 mm 0 mm :when afloat\n"
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        arrangement(concept(&r), "afloat").boxes()[1],
        ("boat.deck", [1600.0, 200.0, 500.0], [2600.0, 800.0, 600.0])
    );
}
