//! The kernel's report per round (cad-asm-007 ruling 5): full topology for
//! the tip and for what the board's references read, counts for every other
//! feature; the build's facts as they were.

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
    build::{Headless, Kernel, build_file_with, build_with},
    outcome::{Source, Status},
};
use cad_freecad::api::{Report, RunError};
use std::cell::RefCell;
use std::path::Path;

/// The headless kernel, keeping each round's body and report.
#[derive(Default)]
struct Kept(RefCell<Vec<(Body, Report)>>);

impl Kernel for Kept {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        let r = Headless.run(body, out_dir)?;
        self.0.borrow_mut().push((body.clone(), r.clone()));
        Ok(r)
    }
}

/// Each round's report holds counts for every feature it built and topology
/// for exactly the objects it was told to report in full.
fn reported_as_told(rounds: &[(Body, Report)]) {
    for (body, report) in rounds {
        for f in &body.features {
            assert!(
                report.contains_key(&format!("feature.{}.faces", f.name())),
                "no counts for {}",
                f.name()
            );
            let topo = report
                .keys()
                .any(|k| k.starts_with(&format!("topo.{}.", f.name())));
            assert_eq!(
                topo,
                body.in_full.iter().any(|n| n == f.name()),
                "{}: topology reported {topo}, told {:?}",
                f.name(),
                body.in_full
            );
        }
    }
}

/// The spindle housing references nothing: the tip alone is in full, and
/// every feature is predicted as before.
#[test]
fn a_history_without_references_reports_only_its_tip_in_full() {
    let src = include_str!("../../../examples/spindle-housing.cad");
    let kernel = Kept::default();
    let o = build_with(src, &kernel, Path::new("target/report-out/housing"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let rounds = kernel.0.borrow();
    reported_as_told(&rounds);
    let (body, _) = rounds.last().unwrap();
    assert_eq!(body.features.len(), 6);
    assert_eq!(
        body.in_full,
        vec![body.features.last().unwrap().name().to_owned()]
    );
    assert_eq!(o.features().len(), 6);
    assert!(o.features().iter().all(|f| f.source == Source::Predicted));
}

/// The dressed housing's chamfers and interfaces read earlier features: those
/// are in full beside the tip, the rest by counts, and it builds as before.
#[test]
fn what_the_references_read_is_reported_in_full_and_the_rest_by_counts() {
    // read beside the shop library (`drill-through`)
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/spindle-housing-dressed.cad");
    let kernel = Kept::default();
    let o = build_file_with(&path, &kernel, Path::new("target/report-out/dressed"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let rounds = kernel.0.borrow();
    reported_as_told(&rounds);
    let (body, _) = rounds.last().unwrap();
    let tip = body.features.last().unwrap().name();
    assert!(body.in_full.iter().any(|n| n == tip));
    assert!(
        body.in_full.len() < body.features.len(),
        "{:?} of {}",
        body.in_full,
        body.features.len()
    );
}
