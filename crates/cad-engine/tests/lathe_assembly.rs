//! The lathe (T4.5 step 5; V&S Intent, the proving case), examples/lathe.cad:
//! the bed grounded, the headstock sub-assembly fixed on the bed's seat, and
//! the tailstock, carriage, feed and drive tbd, each declaring the space it
//! takes and its interfaces, mated where they meet the bed's ways and track
//! or the spindle's drive journal, pending. It checks clean but for the tbd
//! queries, builds Partial, prints its outline, bills the headstock nested,
//! balloons every instance, and its documents are byte-stable.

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

mod common;

use cad_board::api::core::{Phase, Standing};
use cad_engine::api::{
    build::{Persistent, build_file_with, check_design},
    outcome::{Outcome, Status},
};
use cad_vocab::api::lexicon::Lexicon;
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn built(out: &str) -> Outcome {
    let o = build_file_with(
        &examples().join("lathe.cad"),
        &Persistent::new(),
        &Path::new("target/lathe-out").join(out),
    );
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    o
}

#[test]
fn the_lathe_checks_clean_but_for_its_four_tbd_sub_assemblies() {
    let src = std::fs::read_to_string(examples().join("lathe.cad")).unwrap();
    let r = check_design(&src, &Lexicon::base().unwrap(), &examples());
    assert!(r.is_clean(), "{:?}", r.problems());
    let queries: Vec<&str> = r.queries().iter().map(|q| q.node.as_str()).collect();
    assert_eq!(queries, ["tailstock", "carriage", "feed", "drive"]);
}

#[test]
fn the_lathe_builds_what_is_determined_and_waits_on_the_rest() {
    let o = built("a");
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let a = o.assembly().unwrap();
    let mates: Vec<(&str, &str)> = a.mates.iter().map(|m| (m.name.as_str(), m.state)).collect();
    assert_eq!(
        mates,
        [
            ("on-the-seat", "solved"),
            ("bolted-down", "solved"),
            ("tailstock-on-the-way", "pending"),
            ("carriage-on-the-way", "pending"),
            ("feed-in-the-track", "pending"),
            ("driven", "pending"),
        ]
    );
    // the headstock on the seat, 160 up, its spindle's drive end 58 past the bed's end
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    let h = at("headstock-1").bbox.unwrap();
    assert_eq!(
        (h.min, h.max),
        ([-58.0, 40.0, 160.0], [250.0, 200.0, 360.0])
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    // each tbd's interface is pending, its question; the headstock's re-exposed ones stand as its own build's
    let pending: Vec<&str> = o
        .interfaces()
        .iter()
        .filter(|i| i.resolution.starts_with("pending"))
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(pending, ["base", "saddle", "mount", "pulley"]);
    // the bill: the bed, the headstock with its own five nested, and the four tbd
    let bill = a.bom.as_ref().unwrap();
    let items: Vec<(&str, bool, usize)> = bill
        .iter()
        .map(|i| (i.part.as_str(), i.tbd, i.nested.len()))
        .collect();
    assert_eq!(
        items,
        [
            ("lathe-bed", false, 0),
            ("headstock", false, 5),
            ("tailstock", true, 0),
            ("carriage", true, 0),
            ("feed", true, 0),
            ("drive", true, 0)
        ]
    );
    assert_eq!(a.balloons.len(), 6, "{:?}", a.balloons);
    assert!(Path::new("target/lathe-out/a/lathe.dxf").is_file());
    // the outline: the lathe's taxonomy down through the headstock's own files
    let t = o.outline("lathe").unwrap();
    assert_eq!(t.at("headstock-1.headstock").unwrap().kind(), "part");
    let text = t.text("").unwrap();
    std::fs::write("target/lathe-out/outline.txt", &text).unwrap();
    assert_eq!(
        t.at("tailstock-1.base").and_then(|e| e.standing()),
        Some(Standing::Pending),
        "{text}"
    );
    assert!(text.contains("spindle-1"), "{text}");
    // a solved mate is settled in the outline, a pending one is not, and so
    // is a drawn view (cad-core-006 ruling 5)
    for (path, phase) in [
        ("on-the-seat", Phase::Settled),
        ("bolted-down", Phase::Settled),
        ("tailstock-on-the-way", Phase::Predicted),
        ("driven", Phase::Predicted),
        // a view the kernel drew is settled, whether or not anything is
        // dimensioned or ballooned on it, and its group with it
        ("lathe-views.right", Phase::Settled),
        ("lathe-views", Phase::Settled),
    ] {
        assert_eq!(t.at(path).map(|e| e.phase()), Some(phase), "{path}: {text}");
    }
}

#[test]
fn the_lathes_documents_are_byte_stable() {
    built("stable-a");
    built("stable-b");
    let root = Path::new("target/lathe-out");
    for doc in [
        "Assembly.FCStd",
        "headstock/Assembly.FCStd",
        "bed/Part.FCStd",
    ] {
        assert_eq!(
            common::normalised(&root.join("stable-a").join(doc)),
            common::normalised(&root.join("stable-b").join(doc)),
            "{doc} differs"
        );
    }
}
