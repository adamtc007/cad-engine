//! The build's loop on Fusion (T5.4a boxes ii, iii): unchanged source, the
//! rounds of check, run and record, Fusion the kernel. The board predicts on
//! the profile Fusion reports; each step is held to that prediction on the
//! B-rep and to the STEP Fusion wrote of it, through cad-inspect. A design with
//! a sheet builds, the sheet a fact (W0007). Ignored: run by check-exit, and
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

use cad_board::api::ledger::KernelProfile;
use cad_engine::api::build::{Kernel, build_file_with, build_with};
use cad_engine::api::outcome::{Failure, Outcome, Status};
use cad_fusion::api::{FusionKernel, Worker, port_file};
use cad_lower::api::kernel::{NOT_EMITTED, Report as KernelReport, RunError};
use cad_lower::api::part::Body;
use cad_vocab::api::check::{Choose, Known, Report, check, check_on};
use cad_vocab::api::lexicon::Lexicon;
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

fn built(design: &str) -> Outcome {
    let out = root().join("target/fusion-out/loop").join(design);
    let file = root().join("examples").join(format!("{design}.cad"));
    let kernel = FusionKernel::new(Worker::new(port_file()));
    let o = build_file_with(&file, &kernel, &out);
    eprintln!(
        "{design}: {:?} rounds {} failures {:?}",
        o.status(),
        o.rounds(),
        o.failures()
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let f = o.kernel().unwrap();
    let occt_volume: f64 = occt(design, "body.volume").parse().unwrap();
    eprintln!(
        "{design}: valid {} solids {} volume {} bbox {:?}; OCCT volume {occt_volume} bbox {}; kernel {:?}",
        f.valid,
        f.solids,
        f.volume,
        f.bbox,
        occt(design, "body.bbox"),
        f.version
    );
    for s in o.features() {
        eprintln!("{design}: {} {:?} {:?}", s.label, s.facts, s.source);
    }
    assert!(f.valid);
    assert!((f.volume - occt_volume).abs() < 1e-3);
    o
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_plate_built_on_its_own_b_rep() {
    if reachable() {
        let o = built("plate");
        let hole = o.features().iter().find(|f| f.label == "hole").unwrap();
        assert_eq!((hole.facts.euler.edges, hole.facts.euler.loops), (14, 10));
    }
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_housing_built_on_its_own_b_rep() {
    if reachable() {
        let o = built("spindle-housing");
        let tip = o.features().iter().find(|f| f.label == "hole4").unwrap();
        assert_eq!((tip.facts.euler.edges, tip.facts.euler.loops), (22, 26));
    }
}

/// A cube on a sheet with its views, no dimension: the first drawn design
/// through the loop, its sheet a fact, never a failure.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_sheet_is_a_fact_not_a_failure() {
    if reachable() {
        let out = root().join("target/fusion-out/loop/sheet");
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let o = build_with(SHEETED, &kernel, &out);
        eprintln!(
            "sheet: {:?} rounds {} failures {:?} not emitted {:?} problems {:?}",
            o.status(),
            o.rounds(),
            o.failures(),
            o.not_emitted(),
            o.problems()
        );
        assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
        assert_eq!(o.not_emitted(), ["drawing"]);
    }
}

/// `cube-drawing`'s dimensions read a face, and Fusion reports no faces before
/// box (iv): refused by name, not guessed. This flips there.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_dimension_waits_for_the_faces() {
    if reachable() {
        let out = root().join("target/fusion-out/loop/cube-drawing");
        let file = root().join("examples/cube-drawing.cad");
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let o = build_file_with(&file, &kernel, &out);
        eprintln!("cube-drawing: {:?} {:?}", o.status(), o.failures());
        assert_eq!(o.status(), Status::Failed);
        assert!(
            matches!(o.failures(), [Failure::Check(_)]),
            "{:?}",
            o.failures()
        );
    }
}

const SHEETED: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\ncube drawing views :from front top right :scale 1:1 :at 80 mm 110 mm :as cube-views\ndrawing export :as dxf :to cube-drawing.dxf\n";

const PLATE: &str = "xy sketch outline :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\noutline 10 mm pad\nxy sketch bore :at 10 mm\n  12 mm 10 mm at \u{d8}10 mm circle\nend-sketch\nbore through pocket :as hole\n";

/// The board predicts on the profile it is given; told OCCT's, or told nothing,
/// it predicts what it always has (the OCCT path, held by conformance as well).
#[test]
fn the_board_predicts_on_the_profile_it_is_given() {
    let lexicon = Lexicon::base().unwrap();
    let hole = |r: &Report| {
        let id = r.board().find("hole").unwrap();
        let e = r.board().postcondition(id).unwrap().euler;
        (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
    };
    let on = |p| check_on(p, PLATE, &lexicon, &Known::new(), None, &Choose::new());
    assert_eq!(hole(&check(PLATE, &lexicon)), (10, 15, 7, 9, 1, 1));
    assert_eq!(hole(&on(KernelProfile::Occt)), (10, 15, 7, 9, 1, 1));
    assert_eq!(hole(&on(KernelProfile::Unseamed)), (10, 14, 7, 10, 1, 1));
}

/// A kernel with no drawing office and no seams, reporting what it is told,
/// no Fusion behind it.
struct Stub {
    volume: Option<&'static str>,
    step: Option<PathBuf>,
}

impl Kernel for Stub {
    fn profile(&self) -> KernelProfile {
        KernelProfile::Unseamed
    }

    fn run(&self, body: &Body, _: &Path) -> Result<KernelReport, RunError> {
        let mut r = KernelReport::new();
        let mut put = |k: String, v: String| {
            r.insert(k, v);
        };
        for s in &body.sketches {
            put(format!("sketch.{}.solve", s.name), "0".into());
            put(
                format!("sketch.{}.fully_constrained", s.name),
                "True".into(),
            );
        }
        for f in &body.features {
            let n = f.name();
            for (k, v) in [
                ("state", "ok".to_owned()),
                ("vertices", "8".to_owned()),
                ("edges", "12".to_owned()),
                ("faces", "6".to_owned()),
                ("wires", "6".to_owned()),
                ("shells", "1".to_owned()),
                ("solids", "1".to_owned()),
            ] {
                put(format!("feature.{n}.{k}"), v);
            }
            if let Some(v) = self.volume {
                put(format!("feature.{n}.volume"), v.to_owned());
            }
        }
        for p in &body.drawing.pages {
            put(format!("drawing.{}.state", p.name), NOT_EMITTED.into());
        }
        for g in &body.drawing.groups {
            put(format!("drawing.{}.state", g.name), NOT_EMITTED.into());
        }
        for v in &body.drawing.views {
            put(format!("drawing.{}.state", v.name), NOT_EMITTED.into());
        }
        put("body.valid".into(), "True".into());
        put("body.solids".into(), "1".into());
        put("body.volume".into(), "125000".into());
        put("body.bbox".into(), "50.0,50.0,50.0".into());
        Ok(r)
    }

    fn draws(&self) -> bool {
        false
    }

    fn drafts(&self) -> bool {
        false
    }

    fn step_file(&self, _: &Path, _: &str) -> Option<PathBuf> {
        self.step.clone()
    }
}

fn stub_build(volume: Option<&'static str>, step: Option<PathBuf>) -> Outcome {
    let dir = root().join("target/fusion-out/stub");
    build_with(SHEETED, &Stub { volume, step }, &dir)
}

fn fixture(name: &str) -> Option<PathBuf> {
    Some(root().join("crates/cad-inspect/tests/fixtures").join(name))
}

/// With no Fusion: a sheet from a kernel with no drawing office is a fact on
/// the outcome, not a failure of the loop.
#[test]
fn a_kernel_with_no_drawing_office_builds_and_says_so() {
    let o = stub_build(None, None);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_eq!(o.not_emitted(), ["drawing"]);
}

/// A step's STEP is read as well as its prediction: the same solid passes; a
/// file of another solid, one that cannot be read, or another volume fails the
/// step by name, though the B-rep met its prediction.
#[test]
fn a_step_is_held_to_its_step_file() {
    let o = stub_build(None, fixture("box.step"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    for o in [
        stub_build(None, fixture("cylinder.step")),
        stub_build(None, fixture("no-such.step")),
        stub_build(Some("1.0"), fixture("box.step")),
    ] {
        assert_eq!(o.status(), Status::Failed);
        assert!(
            matches!(o.failures(), [Failure::StepContradicts { feature, .. }] if feature == "cube"),
            "{:?}",
            o.failures()
        );
    }
}
