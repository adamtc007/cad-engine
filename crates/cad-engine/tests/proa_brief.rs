//! The brief's first words on the proa (T8.10, cad-core-045; rulings on
//! cad-core-044): `examples/proa/proa-brief.cad`, brought into the platform
//! by `brief`, states the product once and four statements of
//! EOP-VS-PROA-001 section 2, verb, subject, named values. The board gives
//! each a verdict in each state it holds in: met; not met, with the figure
//! and by how much; or not yet testable, with the reason. A limit not met
//! does not stop the build: the parts build, and the design carries a status
//! that cannot be read as success. A `:when` naming a state the design does
//! not draw is an open question, not an error.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use cad_engine::api::{
    build::build_file,
    outcome::{Outcome, Status, Verdict, VerdictFacts},
};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

const WIDTH: &str = "limit proa.external-envelope.width :at-most 2550 mm :when folded";
const LENGTH: &str = "limit proa.external-envelope.length :at-most 8000 mm";
const BEAM: &str = "define proa.sailing-beam :from hull-body.lee-side :to ama.outer-side";
const BEAM_LIMIT: &str = "limit proa.sailing-beam :at-least 5000 mm :when sailing";

/// The platform as written, built once for the file's tests.
fn platform() -> &'static Outcome {
    static BUILT: OnceLock<Outcome> = OnceLock::new();
    BUILT.get_or_init(|| {
        build_file(
            &examples().join("proa/platform.cad"),
            Path::new("target/proa-brief/platform"),
        )
    })
}

/// The proa's files copied, the brief's lines edited by `edit`, built.
fn built_with(dir: &str, edit: impl Fn(String) -> String) -> Outcome {
    let d = PathBuf::from(format!("target/proa-brief/{dir}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for e in std::fs::read_dir(examples().join("proa")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad") {
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
    }
    let brief = std::fs::read_to_string(d.join("proa-brief.cad")).unwrap();
    std::fs::write(d.join("proa-brief.cad"), edit(brief)).unwrap();
    build_file(&d.join("platform.cad"), &d.join("out"))
}

/// The verdicts of one statement, by the state each is for.
fn verdicts<'a>(o: &'a Outcome, statement: &str) -> Vec<&'a VerdictFacts> {
    o.brief()
        .iter()
        .filter(|v| v.statement == statement)
        .collect()
}

fn near(a: f64, b: f64, why: &str) {
    assert!((a - b).abs() < 1e-3, "{why}: {a} against {b}");
}

/// Every state built as it was before the brief: partial (its envelopes
/// tbd), nothing failed.
fn parts_built(o: &Outcome) {
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["sailing", "folding", "folded"]);
    for (name, v) in o.variants() {
        assert_eq!(v.status(), Status::Partial, "{name}: {:?}", v.failures());
        assert!(v.failures().is_empty(), "{name}: {:?}", v.failures());
    }
}

/// Folded, the whole's width is 2550, met exactly at its bound (1e-3 mm).
#[test]
fn the_folded_width_is_met_at_2550() {
    let o = platform();
    let v = verdicts(o, WIDTH);
    assert_eq!(v.len(), 1, "{:?}", o.brief());
    assert_eq!(v[0].state.as_deref(), Some("folded"));
    assert_eq!(v[0].verdict, Verdict::Met, "{:?}", v[0]);
    near(v[0].figure.unwrap(), 2550.0, "the whole's width, folded");
    assert_eq!(v[0].by, None);
}

/// No `:when`: every state the design draws, each met at 8000.
#[test]
fn the_length_is_met_at_8000_in_all_three_states() {
    let o = platform();
    let v = verdicts(o, LENGTH);
    let states: Vec<Option<&str>> = v.iter().map(|v| v.state.as_deref()).collect();
    assert_eq!(
        states,
        [Some("sailing"), Some("folding"), Some("folded")],
        "{:?}",
        o.brief()
    );
    for v in v {
        assert_eq!(v.verdict, Verdict::Met, "{v:?}");
        near(v.figure.unwrap(), 8000.0, "the whole's length");
    }
}

/// Between sides of placeholders, which have no place until T8.8: not yet
/// testable, the define and the limit on it, each naming that reason.
#[test]
fn the_sailing_beam_is_not_yet_testable_for_want_of_a_placeholder_s_place() {
    let o = platform();
    // the define has no `:when`: every state the design draws; the limit
    // on it, sailing
    for (statement, states) in [
        (BEAM, &["sailing", "folding", "folded"][..]),
        (BEAM_LIMIT, &["sailing"][..]),
    ] {
        let v = verdicts(o, statement);
        let got: Vec<&str> = v.iter().filter_map(|v| v.state.as_deref()).collect();
        assert_eq!(got, states, "{statement}: {:?}", o.brief());
        for v in v {
            assert_eq!(v.verdict, Verdict::NotYetTestable, "{v:?}");
            assert_eq!(v.figure, None);
            let reason = v.reason.as_deref().unwrap();
            assert!(
                reason.contains("`hull-body.lee-side` is a side of a placeholder")
                    && reason.contains("no place until T8.8"),
                "{reason}"
            );
        }
    }
    // the brief met where it can be tested: the design reads as it did
    assert_eq!(o.brief().len(), 8, "{:?}", o.brief());
    assert_eq!(o.status(), Status::Partial);
    parts_built(o);
}

/// 2549 for 2550: not met, 1 over; the parts built; the status set, and it
/// is not the status of a design that built.
#[test]
fn a_width_limit_of_2549_is_not_met_by_1_and_the_status_says_so() {
    let o = built_with("narrower", |b| {
        b.replace(
            ":at-most 2550 mm :when folded",
            ":at-most 2549 mm :when folded",
        )
    });
    let statement = "limit proa.external-envelope.width :at-most 2549 mm :when folded";
    let v = verdicts(&o, statement);
    assert_eq!(v.len(), 1, "{:?}", o.brief());
    assert_eq!(v[0].verdict, Verdict::NotMet, "{:?}", v[0]);
    near(v[0].figure.unwrap(), 2550.0, "the figure");
    near(v[0].by.unwrap(), 1.0, "over by");
    parts_built(&o);
    assert_eq!(o.status(), Status::Breached, "{:?}", o.failures());
    assert!(o.failures().is_empty(), "{:?}", o.failures());
}

/// A state the design does not draw: not yet testable, and an open question
/// on the board (a query), not an error.
#[test]
fn a_state_the_design_does_not_draw_is_an_open_question() {
    let o = built_with("aground", |b| {
        format!("{b}limit proa.external-envelope.length :at-most 8000 mm :when aground\n")
    });
    let statement = "limit proa.external-envelope.length :at-most 8000 mm :when aground";
    let v = verdicts(&o, statement);
    assert_eq!(v.len(), 1, "{:?}", o.brief());
    assert_eq!(v[0].verdict, Verdict::NotYetTestable);
    assert_eq!(v[0].state.as_deref(), Some("aground"));
    assert!(v[0].reason.as_deref().unwrap().contains("aground"));
    assert!(
        o.queries().iter().any(|q| q.missing.contains("aground")),
        "{:?}",
        o.queries()
    );
    assert_eq!(o.status(), Status::Partial);
    parts_built(&o);
}
