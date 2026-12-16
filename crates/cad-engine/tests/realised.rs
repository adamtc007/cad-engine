//! cad-inspect behind the oracle (T5.2 step 4; V&S "Snapshot and intent"):
//! a build may take its realised facts from the STEP each run exports
//! instead of the kernel's report, the board holding them the same way, so
//! the ledgers, the liveness ledger among them, read either. Built both
//! ways, the plate says the same; and a transport that misreports a count is
//! caught by the STEP, which it did not write.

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
    build::{Kernel, Persistent, build_file_from_step, build_file_with},
    outcome::{Failure, Outcome, Status},
};
use cad_freecad::api::{Report, RunError};
use std::path::Path;

fn plate(how: &str, kernel: &dyn Kernel, from_step: bool) -> Outcome {
    let path = Path::new("../../examples/plate.cad");
    let out = Path::new("target/realised-out").join(how);
    if from_step {
        build_file_from_step(path, kernel, &out)
    } else {
        build_file_with(path, kernel, &out)
    }
}

/// The plate built twice, its facts from the report and from STEP: the same
/// status, the same steps with the same counts from the same source, the
/// same body, the same liveness ledger.
#[test]
fn the_plate_built_from_its_report_and_from_its_step_agrees() {
    let kernel = Persistent::new();
    let report = plate("report", &kernel, false);
    let step = plate("step", &kernel, true);
    assert_eq!(report.status(), Status::Built, "{:?}", report.failures());
    assert_eq!(step.status(), Status::Built, "{:?}", step.failures());
    let steps = |o: &Outcome| {
        o.features()
            .iter()
            .map(|f| (f.label.clone(), f.facts, f.source))
            .collect::<Vec<_>>()
    };
    assert_eq!(steps(&report), steps(&step));
    assert_eq!(steps(&step).len(), 2);
    let (a, b) = (report.kernel().unwrap(), step.kernel().unwrap());
    assert_eq!(
        (a.valid, a.solids, a.volume, a.bbox),
        (b.valid, b.solids, b.volume, b.bbox)
    );
    assert_eq!(report.liveness().resolved, step.liveness().resolved);
    assert_eq!(report.liveness().lost, step.liveness().lost);
    assert_eq!(
        report.liveness().needs_rehearsal,
        step.liveness().needs_rehearsal
    );
}

/// A transport that misreports the faces of every feature it ran: the
/// build that believes the report finds the board contradicted; the build
/// whose facts are the STEP's does not, since the STEP is what the kernel
/// wrote, not what the transport said of it.
struct Misreporting(Persistent);

impl Kernel for Misreporting {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        let mut r = self.0.run(body, out_dir)?;
        for f in &body.features {
            let key = format!("feature.{}.faces", f.name());
            if let Some(n) = r.get(&key).and_then(|v| v.parse::<u32>().ok()) {
                r.insert(key, (n + 2).to_string());
            }
        }
        Ok(r)
    }
}

#[test]
fn a_transport_that_misreports_is_caught_by_the_step() {
    let liar = Misreporting(Persistent::new());
    let believed = plate("believed", &liar, false);
    assert_eq!(believed.status(), Status::Failed);
    assert!(
        believed
            .failures()
            .iter()
            .any(|f| matches!(f, Failure::Mismatch { .. } | Failure::Unbalanced { .. })),
        "{:?}",
        believed.failures()
    );
    let read = plate("read", &liar, true);
    assert_eq!(read.status(), Status::Built, "{:?}", read.failures());
}

/// A design with steps the board cannot predict: from STEP, each step's
/// solid is in the file, so the rounds are the report's own (cad-core-010
/// ruling 1: no round is cut at an unpredicted step), and the build says
/// what the report's does.
#[test]
fn a_design_the_kernel_settles_is_built_the_same_from_its_step() {
    let kernel = Persistent::new();
    let path = Path::new("../../examples/fixture-plate.cad");
    let report = build_file_with(
        path,
        &kernel,
        Path::new("target/realised-out/fixture-report"),
    );
    let step = build_file_from_step(path, &kernel, Path::new("target/realised-out/fixture-step"));
    assert_eq!(report.status(), Status::Built, "{:?}", report.failures());
    assert_eq!(step.status(), Status::Built, "{:?}", step.failures());
    let steps = |o: &Outcome| {
        o.features()
            .iter()
            .map(|f| (f.label.clone(), f.facts, f.source))
            .collect::<Vec<_>>()
    };
    assert_eq!(steps(&report), steps(&step));
    assert_eq!(step.rounds(), report.rounds());
    assert_eq!(
        report.liveness().needs_rehearsal,
        step.liveness().needs_rehearsal
    );
}
