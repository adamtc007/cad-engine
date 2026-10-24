//! The headstock's parts (T3.1 step 5): the spindle housing and two bearing
//! caps, made parts in files of their own, and a tbd spindle with its
//! envelope, placed by hand clear of each other. It checks clean, builds
//! Partial (the spindle is tbd), has four instances, their volumes summed (the
//! made parts': the spindle's envelope is no part's volume), no interference,
//! and its documents are byte-stable.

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

use cad_engine::api::{
    build::{Persistent, build_file_with, build_with},
    outcome::Status,
};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::path::Path;

const EXAMPLES: &str = "../../examples";

fn volume_alone(file: &str) -> f64 {
    let src = std::fs::read_to_string(Path::new(EXAMPLES).join(file)).expect("source");
    let out = Path::new("target/engine-out/headstock/alone").join(file);
    let _ = std::fs::remove_dir_all(&out);
    let o = build_with(&src, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Built, "{file}: {:?}", o.failures());
    o.kernel().expect("kernel").volume
}

#[test]
fn the_headstocks_parts_check_clean_and_build_partial_with_four_instances() {
    let path = Path::new(EXAMPLES).join("headstock-parts.cad");
    let src = std::fs::read_to_string(&path).expect("source");
    let r = check(&src, &Lexicon::base().expect("lexicon"));
    assert!(r.is_clean(), "{:?}", r.problems());
    let out = Path::new("target/engine-out/headstock/a");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file_with(&path, &Persistent::new(), out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    assert!(o.failures().is_empty());
    // the spindle is the one hole
    assert_eq!(o.queries().len(), 1, "{:?}", o.queries());
    assert_eq!(o.queries()[0].node, "spindle");
    let a = o.assembly().expect("the assembly's facts");
    assert_eq!(a.instances, 4);
    let names: Vec<&str> = o.instances().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["housing-1", "cap-1", "cap-2", "spindle-1"]);
    let summed =
        volume_alone("spindle-housing-interfaces.cad") + 2.0 * volume_alone("bearing-cap.cad");
    assert!(
        (a.volume - summed).abs() < 1e-3,
        "{} against {summed}",
        a.volume
    );
    assert_eq!(a.dof.mobility, 24);
    assert_eq!(a.interference.len(), 6);
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    // the cap's interfaces are on the assembly board, with their geometry
    let cap = o
        .board()
        .parts()
        .into_iter()
        .filter_map(|id| o.board().part(id))
        .find(|p| p.name() == "cap")
        .expect("cap");
    match cap.source() {
        cad_board::api::assembly::PartSource::Made { facts: Some(f), .. } => {
            let named: Vec<&str> = f.interfaces.iter().map(|i| i.name.as_str()).collect();
            assert_eq!(named, ["bore", "seat", "top", "bolt-holes"]);
            assert!(f.interfaces.iter().all(|i| i.geometry.is_some()));
        }
        other @ (cad_board::api::assembly::PartSource::Made { .. }
        | cad_board::api::assembly::PartSource::Tbd { .. }) => {
            panic!("{other:?}")
        }
    }
}

#[test]
fn the_headstocks_documents_are_byte_stable() {
    let path = Path::new(EXAMPLES).join("headstock-parts.cad");
    let (a, b) = (
        Path::new("target/engine-out/headstock/stable-a"),
        Path::new("target/engine-out/headstock/stable-b"),
    );
    for out in [a, b] {
        let _ = std::fs::remove_dir_all(out);
        let o = build_file_with(&path, &Persistent::new(), out);
        assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    }
    for doc in [
        "Assembly.FCStd",
        "tbd-spindle.FCStd",
        "spindle-housing-interfaces/Part.FCStd",
        "bearing-cap/Part.FCStd",
    ] {
        assert_eq!(
            common::normalised(&a.join(doc)),
            common::normalised(&b.join(doc)),
            "{doc} differs"
        );
    }
}
