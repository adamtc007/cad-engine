//! The brief's verdicts on the proa (T8.10, cad-core-045; rulings on
//! cad-core-044): the platform (`examples/proa/platform.cad`) brings in the
//! conceptual brief itself, `briefs/proa.cad`, read upward from it within
//! the project (cad-core-058; `examples/proa/proa-brief.cad` retired). The
//! board gives each limit and measure a verdict in each state it holds in:
//! met; not met, with the figure and by how much; or not yet testable, with
//! the reason. A limit not met does not stop the build: the parts build, and
//! the design carries a status that cannot be read as success. A `:when`
//! naming a state the design does not draw is an open question, not an
//! error.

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

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn examples() -> PathBuf {
    root().join("examples")
}

const WIDTH: &str = "limit proa.external-envelope.width :at-most 2550 mm :when folded";
const LENGTH: &str = "limit proa.external-envelope.length :at-most 8000 mm";
const SPAN: &str = "define proa.sailing-span :from main-hull.front :to ama.back";
const SPAN_LIMIT: &str = "limit proa.sailing-span :at-least 5000 mm :when sailing";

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

/// The proa's files and its brief copied as the project lays them out
/// (`examples/proa/`, `briefs/`), the brief's lines edited by `edit`, built.
fn built_with(dir: &str, edit: impl Fn(String) -> String) -> Outcome {
    let d = PathBuf::from(format!("target/proa-brief/{dir}"));
    let _ = std::fs::remove_dir_all(&d);
    let proa = d.join("examples/proa");
    std::fs::create_dir_all(&proa).unwrap();
    std::fs::create_dir_all(d.join("briefs")).unwrap();
    for e in std::fs::read_dir(examples().join("proa")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad") {
            std::fs::copy(&p, proa.join(p.file_name().unwrap())).unwrap();
        }
    }
    let brief = std::fs::read_to_string(root().join("briefs/proa.cad")).unwrap();
    std::fs::write(d.join("briefs/proa.cad"), edit(brief)).unwrap();
    build_file(&proa.join("platform.cad"), &d.join("out"))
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

/// The sailing span, from the main hull's front to the ama's back, read
/// between the boxes of the instances realising them (`realise`,
/// cad-core-058): measured in every state the design draws, and the limit
/// on it sailing not met, 4974 against 5000, 26 short. The design is
/// breached, not failed: every part built.
#[test]
fn the_sailing_span_is_read_through_what_realises_its_parts() {
    let o = platform();
    let span = verdicts(o, SPAN);
    let got: Vec<(&str, f64)> = span
        .iter()
        .map(|v| (v.state.as_deref().unwrap(), v.figure.unwrap()))
        .collect();
    assert_eq!(got.len(), 3, "{:?}", o.brief());
    for ((state, figure), (want_state, want)) in got.iter().zip([
        ("sailing", 4974.0),
        ("folding", 4112.555),
        ("folded", 1750.0),
    ]) {
        assert_eq!(*state, want_state);
        near(*figure, want, state);
    }
    let limit = verdicts(o, SPAN_LIMIT);
    assert_eq!(limit.len(), 1, "{:?}", o.brief());
    assert_eq!(limit[0].state.as_deref(), Some("sailing"));
    assert_eq!(limit[0].verdict, Verdict::NotMet, "{:?}", limit[0]);
    near(limit[0].figure.unwrap(), 4974.0, "the span, sailing");
    near(limit[0].by.unwrap(), 26.0, "short by");
    // the brief's eight statements, then the realised instances' verdicts:
    // eight boxes in each of three states
    let realised = o
        .brief()
        .iter()
        .filter(|v| v.statement.starts_with("realise "))
        .count();
    assert_eq!((o.brief().len(), realised), (32, 24), "{:?}", o.brief());
    assert_eq!(o.status(), Status::Breached);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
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
    // a state the brief declares, and the platform does not draw
    let o = built_with("aground", |b| {
        b.replace(
            "define  proa.folded  :kind state",
            "define  proa.folded  :kind state\ndefine  proa.aground :kind state",
        ) + "limit proa.external-envelope.length :at-most 8000 mm :when aground\n"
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
    // breached by what is drawn outside its box, not by the open question
    assert_eq!(o.status(), Status::Breached);
    parts_built(&o);
}
