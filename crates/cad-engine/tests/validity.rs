//! Validity is read where it decides something (cad-core-000 ruling 1, Law
//! 14 as amended): the tip's, the body's own shape, every round; a feature's
//! own only when the tip is not valid, in a round that places the step, and
//! never twice for content seen valid.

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

use cad_document::api::part::Body;
use cad_engine::api::{
    build::{Headless, Kernel, build_with},
    outcome::{Failure, Status},
};
use cad_freecad::api::{Report, RunError};
use std::cell::RefCell;
use std::path::Path;

const PLATE: &str = include_str!("../../../examples/plate.cad");

/// The headless kernel, keeping what each call was told to read.
#[derive(Default)]
struct Kept(RefCell<Vec<Vec<String>>>);

impl Kernel for Kept {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        self.0.borrow_mut().push(body.valid_of.clone());
        Headless.run(body, out_dir)
    }
}

/// A valid plate reads no feature's own validity: the body's alone, the tip's.
#[test]
fn a_valid_tip_reads_no_features_own_validity() {
    let k = Kept::default();
    let o = build_with(PLATE, &k, Path::new("target/validity-out/plate"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let calls = k.0.borrow();
    assert!(!calls.is_empty());
    assert!(calls.iter().all(Vec::is_empty), "{calls:?}");
}

/// A kernel whose body is not valid: the round runs again reading each
/// feature's validity, and the refutation is placed at the first that is not.
struct Breaks {
    seen: RefCell<Vec<Vec<String>>>,
}

impl Kernel for Breaks {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        self.seen.borrow_mut().push(body.valid_of.clone());
        let mut r = Headless.run(body, out_dir)?;
        r.insert("body.valid".to_owned(), "False".to_owned());
        // the last feature is where it went wrong
        let last = body
            .features
            .last()
            .map(|f| f.name().to_owned())
            .unwrap_or_default();
        let key = format!("feature.{last}.valid");
        if r.contains_key(&key) {
            r.insert(key, "False".to_owned());
        }
        Ok(r)
    }
}

#[test]
fn an_invalid_tip_reads_each_features_validity_and_places_the_step() {
    let k = Breaks {
        seen: RefCell::new(Vec::new()),
    };
    let o = build_with(PLATE, &k, Path::new("target/validity-out/breaks"));
    assert_eq!(o.status(), Status::Failed);
    assert!(
        matches!(o.failures(), [Failure::Body { at: Some(at), .. }] if at == "hole"),
        "{:?}",
        o.failures()
    );
    let seen = k.seen.borrow();
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert!(seen[0].is_empty());
    // every feature's, none seen valid yet: the pad's and the hole's
    assert_eq!(seen[1].len(), 2, "{seen:?}");
}

/// Breaks only the round that builds `n` features.
struct BreaksAt {
    seen: RefCell<Vec<(Vec<String>, Vec<String>)>>,
    n: usize,
}

impl Kernel for BreaksAt {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        let names = body.features.iter().map(|f| f.name().to_owned()).collect();
        self.seen.borrow_mut().push((names, body.valid_of.clone()));
        let mut r = Headless.run(body, out_dir)?;
        if body.features.len() == self.n {
            r.insert("body.valid".to_owned(), "False".to_owned());
        }
        Ok(r)
    }
}

/// A feature whose content was seen valid is not read again: the chamfer's
/// round finds its tip invalid and reads the pad's and the chamfer's
/// validity, not the hole's (the tip of the round before, unchanged).
#[test]
fn content_seen_valid_is_not_read_again() {
    let src = format!("{PLATE}hole around 1 mm chamfer :as lead-in\n");
    let k = BreaksAt {
        seen: RefCell::new(Vec::new()),
        n: 3,
    };
    let o = build_with(&src, &k, Path::new("target/validity-out/seen"));
    assert_eq!(o.status(), Status::Failed, "{:?}", o.failures());
    let seen = k.seen.borrow();
    let (first, _) = &seen[0];
    assert_eq!(first.len(), 2, "the round before the chamfer: {seen:?}");
    let hole = first[1].clone();
    let (names, read) = seen.last().unwrap();
    assert_eq!(names.len(), 3);
    assert_eq!(read.len(), 2, "{seen:?}");
    assert!(!read.contains(&hole), "{seen:?}");
}
