//! The kernel held to cad-inspect (T5.2 step 3): the STEP a build exports,
//! read by the kernel-neutral reader, is a conformance fact beside the
//! kernel's own report: its counts, face kinds, volume and seams, and
//! whether they agree with the report (`inspect.agrees`). A part's is its
//! `Part.step`; an assembly's, each made part's in its own directory.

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

use cad_engine::api::{
    build::{Persistent, build_file_with},
    conformance::conformance_facts,
    outcome::Status,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn facts(file: &str) -> BTreeMap<String, String> {
    // a directory of its own per test: with the run cache off (a tranche exit) two tests
    // building one example at once must not write into the same documents
    let test = std::thread::current()
        .name()
        .unwrap_or("test")
        .replace("::", "-");
    let out = PathBuf::from("target/inspect-out")
        .join(test)
        .join(file.trim_end_matches(".cad"));
    let o = build_file_with(
        &Path::new("../../examples").join(file),
        &Persistent::new(),
        &out,
    );
    assert_eq!(o.status(), Status::Built, "{file}: {:?}", o.failures());
    conformance_facts(&o, &out).facts
}

#[test]
fn a_parts_step_export_is_read_and_agrees_with_the_report() {
    let f = facts("plate.cad");
    assert_eq!(f["inspect.agrees"], "yes", "{f:?}");
    assert_eq!(f["inspect.counts"], "(10,15,7,9,1,1) solids 1");
    assert_eq!(f["inspect.faces"], "cylinder 1, plane 6");
    assert_eq!(f["inspect.volume"], f["body.volume"]);
    // the hole's wall, closed by one seam
    assert_eq!(f["inspect.seams"], "1");
}

#[test]
fn an_assemblys_parts_step_exports_are_each_read_and_agree() {
    let f = facts("spindle-in-shell.cad");
    for part in ["bearing-shell", "spindle"] {
        assert_eq!(f[&format!("inspect.{part}.agrees")], "yes", "{part}: {f:?}");
    }
    // the spindle's 152 faces, a cone among them, read as the kernel counts
    assert_eq!(
        f["inspect.spindle.counts"],
        "(236,353,152,201,1,8) solids 1"
    );
    assert_eq!(f["inspect.spindle.faces"], "cone 1, cylinder 16, plane 135");
}

#[test]
fn each_step_of_a_build_is_a_solid_of_its_own_in_the_step_file() {
    let f = facts("plate.cad");
    assert_eq!(f["inspect.step.pad.counts"], "(8,12,6,6,1,0) solids 1");
    assert_eq!(f["inspect.step.pad.faces"], "plane 6");
    assert_eq!(f["inspect.step.pad.volume"], "8000.0000");
    assert_eq!(f["inspect.step.pad.agrees"], "yes", "{f:?}");
    assert_eq!(f["inspect.step.hole.counts"], f["inspect.counts"]);
    assert_eq!(f["inspect.step.hole.agrees"], "yes", "{f:?}");
    // a box of planes is exact either way
    assert_eq!(f["inspect.bbox"], f["body.bbox"]);
    assert!(!f.keys().any(|k| k.ends_with(".missing")), "{f:?}");
}

#[test]
fn each_step_of_an_assemblys_parts_is_read_from_its_step_file() {
    let f = facts("spindle-in-shell.cad");
    let steps: Vec<&String> = f
        .keys()
        .filter(|k| k.starts_with("inspect.spindle.step.") && k.ends_with(".agrees"))
        .collect();
    assert!(steps.len() > 1, "{steps:?}");
    for k in steps {
        assert_eq!(f[k], "yes", "{k}");
    }
    assert!(f.contains_key("inspect.bearing-shell.bbox"), "{f:?}");
}
