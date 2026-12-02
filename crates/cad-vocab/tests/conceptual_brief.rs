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
    brief::{Concept, Holding, Standing},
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

/// Two alternatives of the main beam, neither chosen: the design is
/// `conceptual`. Chosen, with its reason, it has its `outline`; the other
/// stays in the record.
#[test]
fn conceptual_until_chosen_then_its_outline() {
    let r = checked(PROA);
    let c = concept(&r);
    assert_eq!(c.standing(), Standing::Conceptual);
    assert_eq!(
        c.unchosen(),
        ["proa.main-beam.twin", "proa.main-beam.single"]
    );
    assert_eq!(c.preferred(), ["proa.main-beam.twin"]);

    let r = checked(&format!("{PROA}{CHOSEN}"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(c.standing(), Standing::Outline);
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
        ]
    );
    let r = checked(&PROA.replace(" :envelope 8000 mm 4100 mm ?", ""));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        concept(&r).questions()[0],
        "`proa.main-hull` has no envelope yet"
    );
}

/// A connection inside an alternative is `considered` until its
/// alternative is chosen, then `fixed`; one inside the alternative not
/// chosen is set aside, kept in the record.
#[test]
fn a_connection_inside_an_alternative_is_considered_until_chosen() {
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
    assert_eq!(
        held[3..],
        [Holding::Considered, Holding::Considered],
        "{held:?}"
    );

    let r = checked(&format!("{brief}{CHOSEN}"));
    let c = concept(&r);
    let held: Vec<Holding> = c.connections().iter().map(|k| k.holding()).collect();
    assert_eq!(held[3..], [Holding::Fixed, Holding::SetAside], "{held:?}");
    assert_eq!(c.standing(), Standing::Outline);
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
            "an alternative is an assembly's: `proa.main-hull` is a part",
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

/// The proa's first brief reads as it did: no tree beyond its product, no
/// connection, its outline; its four statements still the ones it gives.
#[test]
fn the_first_brief_s_form_is_unchanged() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/proa/proa-brief.cad"
    ))
    .unwrap();
    let r = checked(&src);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    assert_eq!(c.nodes(), [("proa", "product")]);
    assert!(c.connections().is_empty() && c.questions().is_empty());
    assert_eq!(c.standing(), Standing::Outline);
}

// ---------------------------------------------------------------------------
// Named connections, boxes placed from the brief alone (T8.8, cad-core-048;
// the owner's ruling of 2026-12-02, "named connection is the interface").
// ---------------------------------------------------------------------------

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
    assert_eq!(c.connections()[3].holding(), Holding::Considered);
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
