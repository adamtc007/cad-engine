//! The plate through a live Fusion (T5.4), from unchanged source: emitted,
//! sent by the worker to the cad-transport add-in, realised as facts on the
//! plate's board, its STEP read by cad-inspect, and all of it held beside
//! OCCT's facts for the same file and against the Parasolid profile table.
//! Ignored: run by check-exit only (dispatch T5, standing ruling 3), and
//! even then only where `CAD_FUSION=1` and the add-in's port file exists;
//! otherwise it says why and stops.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

use cad_board::api::board::Board;
use cad_board::api::core::{Handle, Oracle, Order};
use cad_fusion::api::{Fusion, Plan, Worker, port_file};
use cad_lower::api::lower::lower;
use cad_vocab::api::{check::check, lexicon::Lexicon, program::Item};
use std::path::Path;

fn reachable() -> bool {
    if std::env::var("CAD_FUSION").as_deref() != Ok("1") {
        eprintln!("skipped: CAD_FUSION is not 1");
        return false;
    }
    if !port_file().is_file() {
        eprintln!(
            "skipped: no {} (is the cad-transport add-in running?)",
            port_file().display()
        );
        return false;
    }
    true
}

/// A fact of `design` in OCCT's conformance record.
fn occt(design: &str, key: &str) -> String {
    let facts = std::fs::read_to_string("../../conformance/1.1.4.facts").unwrap();
    let prefix = format!("{design}\t{key}\t");
    facts
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no {key} of {design}"))
        .to_owned()
}

/// The Parasolid profile's row for a step of a design: its B-rep and its STEP.
fn profile_row(design: &str, step: &str) -> (String, String) {
    let table =
        std::fs::read_to_string(format!("../../substrate/fusion-{}.profile", "2706.1.17")).unwrap();
    table
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|c| c[0] == design && c[1] == step)
        .map(|c| (c[4].to_owned(), c[5].to_owned()))
        .unwrap_or_else(|| panic!("no profile row {design} {step}"))
}

fn tuple(f: cad_board::api::board::Facts) -> String {
    let e = f.euler;
    format!(
        "({},{},{},{},{},{})",
        e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus
    )
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_plate_from_unchanged_source_beside_occts_facts() {
    if !reachable() {
        return;
    }
    let lexicon = Lexicon::base().unwrap();
    let source = std::fs::read_to_string("../../examples/plate.cad").unwrap();
    let r = check(&source, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    let body = lower(r.board(), r.program()).unwrap();
    let labels: Vec<String> = r
        .program()
        .items()
        .iter()
        .filter_map(|i| match i {
            Item::Feature(f) => Some(f.label().to_owned()),
            Item::Sketch(_) => None,
        })
        .collect();
    assert_eq!(labels, ["pad", "hole"]);
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fusion-out/plate");
    std::fs::create_dir_all(&out).unwrap();
    let out = out.canonicalize().unwrap();
    let step = format!("{}.step", body.name);
    let mut fusion = Fusion::new(Worker::new(port_file()), &out);
    let upto = r.board().cursors().last().unwrap();
    let facts = fusion
        .realise(r.board(), &Plan::new(body, labels), upto)
        .unwrap();
    let reply = fusion.reply().unwrap();
    assert!(reply.ok(), "{:?}\n{}", reply.error(), reply.stderr());
    let res = reply.results();

    // validity is the board's reads (T5 rulings on cad-core-034-R2, ruling 1)
    assert_eq!(res["body.count"], "1");
    assert_eq!(res["body.isSolid"], "True");
    assert_eq!(res["body.shells_closed"], "True");
    assert_eq!(facts.len(), 2, "{res:?}");
    let read = |label: &str| {
        let key = Handle::key(r.board().find(label).unwrap());
        facts
            .iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, f)| Board::built_counts(f))
            .unwrap()
    };

    let volume = res["body.volume_cm3"].parse::<f64>().unwrap() * 1000.0;
    let occt_volume = occt("plate", "body.volume").parse::<f64>().unwrap();
    let i = cad_inspect::api::inspect(&std::fs::read_to_string(out.join(step)).unwrap()).unwrap();
    let b = |k: usize| {
        res["body.bounds_cm"]
            .split(',')
            .nth(k)
            .unwrap()
            .parse::<f64>()
            .unwrap()
            * 10.0
    };
    let bbox = format!("{:.4},{:.4},{:.4}", b(3) - b(0), b(4) - b(1), b(5) - b(2));
    let step_counts = format!(
        "({},{},{},{},{},{})",
        i.counts.vertices,
        i.counts.edges,
        i.counts.faces,
        i.counts.loops,
        i.counts.shells,
        i.counts.genus.unwrap()
    );
    for (what, on_fusion, on_occt) in [
        (
            "volume",
            format!("{volume:.4}"),
            occt("plate", "body.volume"),
        ),
        ("bbox", bbox.clone(), occt("plate", "body.bbox")),
        (
            "pad B-rep",
            tuple(read("pad")),
            occt("plate", "feature.pad"),
        ),
        (
            "hole B-rep",
            tuple(read("hole")),
            occt("plate", "feature.hole"),
        ),
        (
            "tip STEP",
            step_counts.clone(),
            occt("plate", "inspect.counts"),
        ),
        (
            "tip STEP seams",
            i.seams.to_string(),
            occt("plate", "inspect.seams"),
        ),
        (
            "tip STEP volume",
            format!("{:.4}", i.volume.unwrap()),
            occt("plate", "inspect.volume"),
        ),
    ] {
        eprintln!("{what:16} Fusion {on_fusion:32} OCCT {on_occt}");
    }

    assert!((volume - occt_volume).abs() < 1e-3, "{volume} mm3");
    assert!((i.volume.unwrap() - occt_volume).abs() < 1e-3);
    assert_eq!(bbox, occt("plate", "body.bbox"));
    for (step_name, brep) in [("pad", tuple(read("pad"))), ("hole", tuple(read("hole")))] {
        assert_eq!(profile_row("plate", step_name).0, brep, "{step_name}");
    }
    assert_eq!(profile_row("plate", "hole").1, step_counts);
}
