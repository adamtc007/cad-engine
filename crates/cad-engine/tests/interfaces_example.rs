//! examples/spindle-housing-interfaces.cad: the dressed housing with the four
//! interfaces it offers; check clean of errors, built predicted == facts where
//! predicted, every interface Resolved.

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

use cad_engine::api::{build::build, outcome::Status};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

const EXAMPLE: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");

#[test]
fn the_dressed_housing_with_its_interfaces_checks_builds_and_resolves() {
    let r = check(EXAMPLE, &Lexicon::base().expect("lexicon"));
    assert!(!r.has_errors(), "{:?}", r.problems());
    assert_eq!(r.exposed().len(), 4);
    let o = build(EXAMPLE, &dir("interfaces-example"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // the kernel settled the lead-in (a chamfer of a circle); everything else was predicted and agreed
    assert_eq!(o.unpredicted(), 0);
    assert_eq!(o.settled(), ["lead-in"]);
    assert!(
        o.features().iter().all(
            |f| f.label == "lead-in" || f.source == cad_engine::api::outcome::Source::Predicted
        )
    );
    let names: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["bore", "top", "feet", "bottom"]);
    assert!(
        o.interfaces().iter().all(|i| i.resolved),
        "{:?}",
        o.interfaces()
    );
}
