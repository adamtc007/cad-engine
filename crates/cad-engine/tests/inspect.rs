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
    let out = PathBuf::from("target/inspect-out").join(file.trim_end_matches(".cad"));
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
