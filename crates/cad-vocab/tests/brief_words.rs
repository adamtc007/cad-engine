//! The brief's first words (T8.10, cad-core-045; rulings on cad-core-044):
//! `brief`, `define`, `limit`. A brief is a file of statements, each verb,
//! subject, named values, brought into a design by `brief "<file>"`; the
//! check reads each against the design. Refused at check (C0097): a path to
//! nothing, a size in the wrong unit, a limit with no bound. Not refused
//! (Law 12): what cannot be told yet, which is the statement's reason.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    brief::concept::Bound,
    check::{Report, check},
    lexicon::Lexicon,
};

const PROA: &str = "define proa :kind product
define proa.folded :kind state
define proa.sailing :kind state
limit proa.external-envelope.width :at-most 2550 mm :when folded
limit proa.external-envelope.length :at-most 8000 mm
define proa.sailing-beam :from hull-body.lee-side :to ama.outer-side
limit proa.sailing-beam :at-least 5000 mm :when sailing
";

/// A design of two placeholders, one instance each: the hull body exposes
/// its lee side, the ama nothing yet.
const DESIGN: &str = "brief \"b.cad\"
tbd part :as hull-body :envelope 8000 mm 900 mm 1500 mm
hull-body expose :kind face :as lee-side
tbd part :as ama :envelope 5850 mm 550 mm 600 mm
hull-body instance :as hull-1
hull-1 ground
ama instance :as ama-1
ama-1 place :at 0 mm 4000 mm 0 mm
";

fn with(brief: &str, design: &str) -> Report {
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("b.cad", brief);
    check(design, &lex)
}

/// Each refusal's message, C0097 only.
fn refused(r: &Report) -> Vec<String> {
    r.problems()
        .iter()
        .filter(|p| p.kind.code() == "C0097")
        .map(|p| p.kind.message())
        .collect()
}

fn errors(r: &Report) -> Vec<String> {
    r.problems()
        .iter()
        .filter(|p| p.is_error())
        .map(|p| format!("{} {}", p.kind.code(), p.kind.message()))
        .collect()
}

/// The proa's four statements check clean; each is given with its state,
/// its bound and how the board reads its measure; the product's own line is
/// not a statement with a verdict.
#[test]
fn the_proa_s_statements_check_clean_and_are_read() {
    let r = with(PROA, DESIGN);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    let s = r.brief();
    let texts: Vec<&str> = s.iter().map(|s| s.text()).collect();
    assert_eq!(
        texts,
        [
            "limit proa.external-envelope.width :at-most 2550 mm :when folded",
            "limit proa.external-envelope.length :at-most 8000 mm",
            "define proa.sailing-beam :from hull-body.lee-side :to ama.outer-side",
            "limit proa.sailing-beam :at-least 5000 mm :when sailing",
        ]
    );
    assert_eq!(s[0].when(), Some("folded"));
    assert_eq!(s[0].bound(), Some((Bound::AtMost, Some(2550.0))));
    assert_eq!(s[0].reading(), Ok(1), "width: across, y");
    assert_eq!(s[1].when(), None, "every state");
    assert_eq!(s[1].reading(), Ok(0), "length: along, x");
    assert_eq!(s[2].bound(), None);
    assert_eq!(s[3].bound(), Some((Bound::AtLeast, Some(5000.0))));
    // a placeholder's side has no place until T8.8; the ama exposes no
    // outer side yet: not refused, the reason the build gives
    for st in &s[2..] {
        let why = st.reading().unwrap_err();
        assert!(
            why.contains(
                "`hull-body.lee-side` is a side of a placeholder, which has no place until T8.8"
            ),
            "{why}"
        );
        assert!(
            why.contains("`ama` does not expose `outer-side` yet"),
            "{why}"
        );
    }
}

/// Both sides exposed: both placeholders' sides, the one reason.
#[test]
fn two_placeholders_sides_are_one_reason() {
    let design = DESIGN.replace(
        "ama instance",
        "ama expose :kind face :as outer-side\nama instance",
    );
    let r = with(PROA, &design);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    assert_eq!(
        r.brief()[2].reading(),
        Err(
            "`hull-body.lee-side` and `ama.outer-side` are sides of placeholders, which have no place until T8.8"
        )
    );
}

/// An unknown path: a noun the product has not, a root that is not the
/// product, a measure no `define` names, a part the design has not.
#[test]
fn an_unknown_path_is_refused() {
    for (line, says) in [
        (
            "limit proa.external-envelope.depth :at-most 1 mm",
            "`proa.external-envelope.depth` is no path of this brief",
        ),
        (
            "limit boat.external-envelope.width :at-most 1 mm",
            "`boat.external-envelope.width` is no path of this brief",
        ),
        (
            "limit proa.sailing-reach :at-least 1 mm",
            "`proa.sailing-reach` is no path of this brief",
        ),
        (
            "define proa.mast-height :from mast.foot :to hull-body.lee-side",
            "`mast` is no part of this design",
        ),
    ] {
        let r = with(&format!("define proa :kind product\n{line}\n"), DESIGN);
        let got = refused(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        assert!(
            got[0].contains("line 2") && got[0].contains(says),
            "{got:?}"
        );
    }
}

/// A size in the wrong unit, or with none.
#[test]
fn a_size_in_the_wrong_unit_is_refused() {
    let r = with(
        "define proa :kind product\nlimit proa.external-envelope.width :at-most 90 deg\n",
        DESIGN,
    );
    let got = refused(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("`:at-most` is a length, a figure in mm (`2550 mm`), not an angle"),
        "{got:?}"
    );
    let r = with(
        "define proa :kind product\nlimit proa.external-envelope.width :at-most Ø90 mm\n",
        DESIGN,
    );
    assert!(
        refused(&r)[0].contains("not a diameter"),
        "{:?}",
        refused(&r)
    );
}

/// A limit with no bound; and one with two (a range is two limits).
#[test]
fn a_limit_with_no_bound_or_two_is_refused() {
    let r = with(
        "define proa :kind product\nlimit proa.external-envelope.width :when folded\n",
        DESIGN,
    );
    let got = refused(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("a limit has a bound: `:at-most` or `:at-least` a length"),
        "{got:?}"
    );
    let r = with(
        "define proa :kind product\nlimit proa.external-envelope.width :at-most 2 mm :at-least 1 mm\n",
        DESIGN,
    );
    assert!(
        refused(&r)[0].contains("a range is two limits"),
        "{:?}",
        refused(&r)
    );
}

/// A part of two instances: which one is a guess, so refused (Law 10).
#[test]
fn a_part_of_two_instances_is_refused() {
    let design = format!("{DESIGN}ama instance :as ama-2\nama-2 place :at 0 mm -4000 mm 0 mm\n");
    let design = design.replace(
        "ama instance :as ama-1",
        "ama expose :kind face :as outer-side\nama instance :as ama-1",
    );
    let r = with(PROA, &design);
    let got = refused(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("`ama` has 2 instances (ama-1, ama-2)"),
        "{got:?}"
    );
}

/// The product is stated once, before the paths that start with it.
#[test]
fn the_product_is_stated_once_and_first() {
    let r = with("limit proa.external-envelope.width :at-most 1 mm\n", DESIGN);
    assert!(
        refused(&r)[0].contains("state the product first"),
        "{:?}",
        refused(&r)
    );
    let r = with(
        "define proa :kind product\ndefine boat :kind product\n",
        DESIGN,
    );
    assert!(
        refused(&r)[0].contains("the product is stated once, and it is `proa`"),
        "{:?}",
        refused(&r)
    );
}

/// A statement is a line of a brief: in a design it is refused, at the word.
#[test]
fn a_statement_in_a_design_is_refused() {
    let r = check(
        "tbd part :as a :envelope 1 mm 1 mm 1 mm\nlimit proa.external-envelope.width :at-most 1 mm\n",
        &Lexicon::base().unwrap(),
    );
    let got = refused(&r);
    assert_eq!(got.len(), 1, "{:?}", r.problems());
    assert!(
        got[0].contains("`limit` is a statement of a brief"),
        "{got:?}"
    );
    // and only that: its path is not a dotted name's refusal too
    assert!(r.problems().iter().all(|p| p.kind.code() != "C0080"));
}

/// A brief checked alone: its form, each refusal at its own line; its
/// paths wait for a design.
#[test]
fn a_brief_checked_alone_checks_its_form() {
    let lex = Lexicon::base().unwrap();
    let r = check(PROA, &lex);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    assert!(r.brief().is_empty(), "no design, no verdicts");
    let r = check(
        "define proa :kind product\nlimit proa.external-envelope.width :at-most 90 deg\n",
        &lex,
    );
    let got: Vec<(u32, &str)> = r
        .problems()
        .iter()
        .map(|p| (p.loc.line, p.kind.code()))
        .collect();
    assert_eq!(got, [(2, "C0097")]);
}

/// A brief not read, a second brief, and a `:when`: a state declared above
/// it, as `require`'s (rulings on cad-core-066, point 5; it was any state
/// until then), the build's to hold against the design's variants.
#[test]
fn brief_is_read_once_and_a_state_is_not_checked_here() {
    let r = check(DESIGN, &Lexicon::base().unwrap());
    assert!(
        refused(&r)[0].contains("it was not read"),
        "{:?}",
        refused(&r)
    );
    let r = with(PROA, &format!("{DESIGN}brief \"b.cad\"\n"));
    assert!(
        refused(&r)[0].contains("a design brings one brief in"),
        "{:?}",
        refused(&r)
    );
    let r = with(
        "define proa :kind product\ndefine proa.aground :kind state\nlimit proa.external-envelope.length :at-most 1 mm :when aground\n",
        DESIGN,
    );
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    assert_eq!(r.brief()[0].when(), Some("aground"));
    let r = with(
        "define proa :kind product\nlimit proa.external-envelope.length :at-most 1 mm :when aground\n",
        DESIGN,
    );
    assert!(
        refused(&r)[0].contains("`:when aground` names no state declared above it"),
        "{:?}",
        refused(&r)
    );
}

/// The brief pack lowers nothing (cad-core-048 slice 0): no word of it binds
/// a board word, and a design that brings a brief in — every statement verb
/// of the pack used in it — checks to the same program and board, the two
/// the lowering reads, as the design with no brief. That is why the
/// kernel-run cache's salt leaves `brief.dsl` out (scripts/gate-lib.sh): the
/// pack carries the `; lowers nothing` line the gate reads, and it is the
/// only pack that does.
#[test]
fn the_brief_pack_lowers_nothing() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/pack");
    let mut marked: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "dsl"))
        .filter(|p| {
            std::fs::read_to_string(p)
                .unwrap()
                .lines()
                .any(|l| l.starts_with("; lowers nothing"))
        })
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    marked.sort();
    assert_eq!(marked, ["brief.dsl"]);

    let lex = Lexicon::base().unwrap();
    let words: Vec<String> = lex
        .vocabulary(Some("brief"))
        .into_iter()
        .map(|w| {
            assert!(w.binds.is_none(), "{} binds a board word", w.name);
            w.name
        })
        .collect();

    let brief = format!(
        "{PROA}define proa.main-hull :kind part :envelope 8000 mm 900 mm ?
define proa.ama :kind part :envelope ? 550 mm ?
define proa.main-beam :kind assembly
define proa.main-beam.twin :kind alternative
define proa.main-beam.single :kind alternative
connect proa.ama :to proa.main-hull :as ama-clamp :on bottom :from top :when folded
prefer proa.main-beam.twin
choose proa.main-beam.single :because \"one beam\"
require proa.main-hull :needs loads :says \"the bottom takes the ground\"
"
    );
    // the drawn design's own brief word (cad-core-058): what it realises
    let design = format!("{DESIGN}realise proa.main-hull :by hull-1\nrealise proa.ama :by ama-1\n");
    let used: Vec<&str> = brief
        .lines()
        .chain(design.lines())
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    for w in &words {
        assert!(used.contains(&w.as_str()), "the brief here uses no `{w}`");
    }
    let r = with(&brief, &design);
    assert!(errors(&r).is_empty(), "{:?}", errors(&r));
    assert!(!r.brief().is_empty() && r.concept().is_some());
    assert_eq!(r.realisations().len(), 2);
    let without = with(&brief, &DESIGN.replace("brief \"b.cad\"", "\\ no brief"));
    assert!(errors(&without).is_empty(), "{:?}", errors(&without));
    assert!(without.brief().is_empty());
    assert_eq!(r.program(), without.program());
    assert_eq!(r.board(), without.board());
}
