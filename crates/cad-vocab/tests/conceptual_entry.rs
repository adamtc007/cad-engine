//! T8.8 entry, re-scoped as the conceptual level (cad-core-046): what today's
//! checker does with a node nobody has drawn and with two alternatives inside
//! a node. Nothing here is a requirement: each test is today's answer, so it
//! turns red when the item that lands the conceptual level changes it, and
//! that item rewrites it. Check only; no kernel is asked.
//!
//! Ignored: an entry builds nothing for keeps (run with `--ignored`).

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

/// The proa as boxes: the main hull and the ama drawn as placeholders; the
/// main beam assembly not drawn at all.
const BOXES: &str = "brief \"b.cad\"
tbd part :as main-hull :envelope 8000 mm 900 mm 1500 mm
main-hull expose :kind face :as ama-side
tbd part :as ama :envelope 5850 mm 550 mm 600 mm
ama expose :kind face :as hull-side
main-hull instance :as main-hull-1
main-hull-1 ground
ama instance :as ama-1
ama-1 place :at 0 mm 4000 mm 0 mm
";

fn with(brief: &str, design: &str) -> Report {
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("b.cad", brief);
    check(design, &lex)
}

fn problems(r: &Report) -> Vec<String> {
    r.problems()
        .iter()
        .map(|p| format!("{} {}", p.kind.code(), p.kind.message()))
        .collect()
}

/// A node the brief names that the design does not draw. `define` takes
/// `:kind product` only, so an assembly cannot be stated; a limit on a node's
/// envelope is no path; a measure from a node nobody drew is refused as no
/// part of the design: today a missing node is an error, not a placeholder.
#[test]
#[ignore = "T8.8 conceptual entry fixture (cad-core-046): today's behaviour, not a requirement"]
fn a_node_nobody_drew_is_refused_not_carried() {
    for (line, code, says) in [
        (
            "define proa.main-beam :kind assembly",
            "C0097",
            "`:kind` names a noun-kind",
        ),
        (
            "limit proa.main-beam.external-envelope.width :at-most 300 mm",
            "C0097",
            "`proa.main-beam.external-envelope.width` is no path of this brief",
        ),
        (
            "define proa.beam-span :from main-beam.hull-end :to ama.hull-side",
            "C0097",
            "`main-beam` is no part of this design",
        ),
    ] {
        let r = with(&format!("define proa :kind product\n{line}\n"), BOXES);
        let got = problems(&r);
        println!("{line}\n  -> {got:?}");
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        assert!(got[0].starts_with(code) && got[0].contains(says), "{got:?}");
    }
}

/// Two alternatives of the main beam, and the states. `variant` has one
/// axis: a line belongs to one name, so the checker reading the text whole
/// refuses a second name (C0092) and the build splits it into one design per
/// name (cad-engine `variant.rs`). Twin beams sailing is a seventh name, not
/// `twin` crossed with `sailing`.
#[test]
#[ignore = "T8.8 conceptual entry fixture (cad-core-046): today's behaviour, not a requirement"]
fn two_alternatives_and_a_state_are_one_axis() {
    let design = format!(
        "{BOXES}
variant :as twin
tbd part :as beam :envelope 3500 mm 160 mm 200 mm
beam instance :as fore-beam
beam instance :as aft-beam

variant :as single
tbd part :as beam :envelope 3500 mm 300 mm 300 mm
beam instance :as only-beam

variant :as sailing
ama-1 place :at 0 mm 4000 mm 0 mm
"
    );
    let r = with("define proa :kind product\n", &design);
    let got = problems(&r);
    println!("{got:?}");
    let c0092: Vec<&String> = got.iter().filter(|p| p.starts_with("C0092")).collect();
    assert_eq!(c0092.len(), 2, "{got:?}");
    assert!(
        c0092[0].contains("twin") && c0092[0].contains("single"),
        "{got:?}"
    );
    assert!(
        c0092[1].contains("twin") && c0092[1].contains("sailing"),
        "{got:?}"
    );
    // read whole, the alternatives' parts share one namespace; the build,
    // variant by variant, would not see the clash
    assert!(
        got.iter()
            .any(|p| p == "C0019 the name `beam` is already in use"),
        "{got:?}"
    );
    assert_eq!(got.len(), 3, "{got:?}");
}
