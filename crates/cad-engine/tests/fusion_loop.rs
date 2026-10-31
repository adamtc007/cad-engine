//! The build's loop on Fusion (T5.4a box ii): unchanged source, the rounds of
//! check, run and record, Fusion the kernel. The board predicts with the OCCT
//! profile until box (iii), so Fusion's B-rep contradicts it at each cylinder's
//! wall by the seam term, which is what the first test holds. The second reads
//! each step's counts by cad-inspect from the STEP Fusion wrote, which is what
//! OCCT counts, and holds the loop to the end. Ignored: run by check-exit, and
//! only where `CAD_FUSION=1` and the add-in's port file exists.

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

use cad_engine::api::build::{Kernel, build_file_with};
use cad_engine::api::outcome::{Failure, Outcome, Status};
use cad_fusion::api::{FusionKernel, Worker, port_file};
use cad_inspect::api::inspect;
use cad_lower::api::kernel::{Report, RunError};
use cad_lower::api::part::Body;
use std::path::{Path, PathBuf};

fn reachable() -> bool {
    let up = std::env::var("CAD_FUSION").as_deref() == Ok("1") && port_file().is_file();
    if !up {
        eprintln!("skipped: CAD_FUSION is not 1, or no add-in's port file");
    }
    up
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn occt(design: &str, key: &str) -> String {
    let facts = std::fs::read_to_string(root().join("conformance/1.1.4.facts")).unwrap();
    let prefix = format!("{design}\t{key}\t");
    facts
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no {key} of {design}"))
        .to_owned()
}

fn build(design: &str, how: &str, kernel: &dyn Kernel) -> Outcome {
    let out = root().join("target/fusion-out/loop").join(how).join(design);
    let file = root().join("examples").join(format!("{design}.cad"));
    build_file_with(&file, kernel, &out)
}

/// Fusion, each step's counts in its report replaced by cad-inspect's reading
/// of the STEP Fusion wrote for that step.
struct StepCounts(FusionKernel);

impl Kernel for StepCounts {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        let mut r = self.0.run(body, out_dir)?;
        for f in &body.features {
            let n = f.name();
            let text =
                std::fs::read_to_string(out_dir.join(format!("{n}.step"))).map_err(RunError::Io)?;
            let c = inspect(&text).unwrap().counts;
            for (k, v) in [
                ("vertices", c.vertices),
                ("edges", c.edges),
                ("faces", c.faces),
                ("wires", c.loops),
                ("shells", c.shells),
                ("solids", c.solids),
            ] {
                r.insert(format!("feature.{n}.{k}"), v.to_string());
            }
        }
        Ok(r)
    }

    fn draws(&self) -> bool {
        false
    }
}

fn the_brep_differs_by_the_seam_term(design: &str, walls: &[(&str, u32)]) {
    let o = build(design, "brep", &FusionKernel::new(Worker::new(port_file())));
    eprintln!("{design} B-rep: {:?} rounds {}", o.status(), o.rounds());
    for f in o.failures() {
        eprintln!("{design} B-rep: {f:?}");
    }
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(o.failures().len(), walls.len(), "{:?}", o.failures());
    for (failure, (step, seams)) in o.failures().iter().zip(walls) {
        let Failure::Mismatch {
            feature,
            predicted,
            reported,
        } = failure
        else {
            panic!("{failure:?}");
        };
        assert_eq!(feature, step);
        let (p, r) = (predicted.euler, reported.euler);
        assert_eq!(
            (r.vertices, r.faces, r.shells, r.genus),
            (p.vertices, p.faces, p.shells, p.genus)
        );
        assert_eq!((p.edges - r.edges, r.loops - p.loops), (*seams, *seams));
    }
}

fn the_step_goes_through(design: &str) {
    let k = StepCounts(FusionKernel::new(Worker::new(port_file())));
    let o = build(design, "step", &k);
    eprintln!(
        "{design} STEP: {:?} rounds {} failures {:?}",
        o.status(),
        o.rounds(),
        o.failures()
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let f = o.kernel().unwrap();
    let occt_volume: f64 = occt(design, "body.volume").parse().unwrap();
    eprintln!(
        "{design} STEP: valid {} solids {} volume {} bbox {:?}, OCCT volume {occt_volume} bbox {}, kernel {:?}",
        f.valid,
        f.solids,
        f.volume,
        f.bbox,
        occt(design, "body.bbox"),
        f.version
    );
    for s in o.features() {
        eprintln!("{design} STEP: {} {:?} {:?}", s.label, s.facts, s.source);
    }
    assert!(f.valid);
    assert!((f.volume - occt_volume).abs() < 1e-3);
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_plate_on_the_b_rep_stops_at_its_wall() {
    if reachable() {
        the_brep_differs_by_the_seam_term("plate", &[("hole", 1)]);
    }
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_housing_on_the_b_rep_stops_at_its_walls() {
    if reachable() {
        the_brep_differs_by_the_seam_term(
            "spindle-housing",
            &[
                ("bore", 1),
                ("hole1", 2),
                ("hole2", 3),
                ("hole3", 4),
                ("hole4", 5),
            ],
        );
    }
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_plate_through_the_loop_on_its_step() {
    if reachable() {
        the_step_goes_through("plate");
    }
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_housing_through_the_loop_on_its_step() {
    if reachable() {
        the_step_goes_through("spindle-housing");
    }
}
