//! Instances (T3.1 step 3): `instance` puts a part on the assembly where its
//! own frame is, `place` sets where it is, and the assembly is lowered to its
//! own document, one link per instance to the body in its part's own
//! document (or to a placeholder of a tbd part's envelope, or to nothing).
//! The kernel's facts of each link (the box its shape fills, its volume) and
//! of the assembly (how many instances, their total volume) are held against
//! the board's prediction, and a difference refuses the build.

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

use cad_board::api::assembly::BoundingBox;
use cad_document::api::{assembly::Assembly, part::Body};
use cad_engine::api::{
    build::{Kernel, Persistent, build_file_with, build_with},
    outcome::{Failure, Outcome, Status},
};
use cad_freecad::api::{Report, RunError};
use std::path::{Path, PathBuf};

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");
const PART: &str = "part \"spindle-housing-interfaces.cad\" :as housing\n";

fn design(name: &str, assembly: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/instances").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(dir.join("spindle-housing-interfaces.cad"), HOUSING).expect("write");
    let path = dir.join("assembly.cad");
    std::fs::write(&path, assembly).expect("write");
    (path, dir.join("out"))
}

fn near(b: Option<BoundingBox>, min: [f64; 3], max: [f64; 3]) -> bool {
    b.is_some_and(|b| {
        b.min.iter().zip(min).all(|(x, y)| (x - y).abs() < 1e-3)
            && b.max.iter().zip(max).all(|(x, y)| (x - y).abs() < 1e-3)
    })
}

fn the_housings_volume() -> f64 {
    let out = Path::new("target/engine-out/instances/alone");
    let _ = std::fs::remove_dir_all(out);
    let o = build_with(HOUSING, &Persistent::new(), out);
    o.kernel().expect("kernel").volume
}

const TWO: &str = "housing instance :as housing-1\nhousing instance :as housing-2\nhousing-2 place :at 300 mm 0 mm 0 mm :rotate z 90 deg\n";

#[test]
fn each_instance_is_a_link_placed_as_the_board_says() {
    let (path, out) = design("two", &format!("{PART}{TWO}"));
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let i = o.instances();
    assert_eq!(i.len(), 2);
    assert_eq!(
        (i[0].name.as_str(), i[0].part.as_str()),
        ("housing-1", "housing")
    );
    assert!(
        near(i[0].bbox, [0.0; 3], [120.0, 80.0, 60.0]),
        "{:?}",
        i[0].bbox
    );
    // a quarter turn about z through the part's origin, then 300 along x
    assert!(
        near(i[1].bbox, [220.0, 0.0, 0.0], [300.0, 120.0, 60.0]),
        "{:?}",
        i[1].bbox
    );
    let v = the_housings_volume();
    for x in i {
        assert!((x.volume.expect("volume") - v).abs() < 1e-3, "{x:?}");
    }
    let a = o.assembly().expect("assembly facts");
    assert_eq!(a.instances, 2);
    assert!((a.volume - 2.0 * v).abs() < 2e-3, "{a:?}");
    // its own document, the links to the part's document beside it
    let doc = out.join("Assembly.FCStd");
    let entries = common::normalised(&doc);
    let xml = entries.get("Document.xml").expect("Document.xml");
    assert!(xml.matches("App::Link").count() >= 2);
    assert!(
        xml.contains("spindle-housing-interfaces/Part.FCStd"),
        "the link is to the part's own document"
    );
    let k = o.kernel().expect("the assembly's run");
    assert!(k.substrate.as_ref().is_some_and(|s| s.drift.is_empty()));
}

#[test]
fn a_tbd_instance_links_to_its_envelope_or_to_nothing() {
    let (path, out) = design(
        "tbd",
        "tbd part :as spindle :envelope Ø50 mm 300 mm\ntbd part :as cover\nspindle instance :as spindle-1\nspindle-1 place :at 60 mm 40 mm -120 mm\ncover instance :as cover-1\n",
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let i = o.instances();
    assert_eq!(i.len(), 2);
    assert!(i.iter().all(|x| x.tbd));
    assert!(
        near(i[0].bbox, [35.0, 15.0, -120.0], [85.0, 65.0, 180.0]),
        "{:?}",
        i[0].bbox
    );
    // the placeholder's shape is no part's volume: not summed
    assert_eq!(
        o.assembly().map(|a| (a.instances, a.volume)),
        Some((2, 0.0))
    );
    assert_eq!(i[1].bbox, None);
    // a tbd part with no envelope lowers to no object: counted, and pending
    // (cad-asm-001 ruling 2); the placeholder's link is healthy
    assert_eq!(i[1].state, "pending");
    assert_eq!(i[0].state, "ok");
    assert!(out.join("tbd-spindle.FCStd").is_file());
    assert!(!out.join("tbd-cover.FCStd").exists());
    assert_eq!(o.queries().len(), 2, "{:?}", o.queries());
}

/// A turn that is not by quarters: the shape lies within the box the part's
/// corners reach, which is all the board predicts.
#[test]
fn a_turn_not_by_quarters_is_held_within_its_corners_box() {
    let (path, out) = design(
        "skew",
        &format!("{PART}housing instance :as h\nh place :at 0 mm 0 mm 0 mm :rotate z 30 deg\n"),
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
}

/// A kernel that reports something else of a link than it built.
struct Lying {
    inner: Persistent,
    key: &'static str,
    value: &'static str,
}

impl Kernel for Lying {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        self.inner.run(body, out_dir)
    }

    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        let mut r = self.inner.run_assembly(a, out_dir)?;
        r.insert(self.key.to_owned(), self.value.to_owned());
        Ok(r)
    }
}

#[test]
fn a_link_the_kernel_reports_otherwise_refuses_the_build() {
    let (path, out) = design("lying", &format!("{PART}{TWO}"));
    for (key, value, what) in [
        ("link.housing_2.volume", "1.0", "volume"),
        (
            "link.housing_2.bbox",
            "220.0000,0.0000,0.0000,300.0000,120.0000,61.0000",
            "bounding box",
        ),
        ("link.housing_1.state", "Invalid", "state"),
        ("assembly.links", "3", "instances"),
    ] {
        let o: Outcome = build_file_with(
            &path,
            &Lying {
                inner: Persistent::new(),
                key,
                value,
            },
            &out,
        );
        assert_eq!(o.status(), Status::Failed, "{key}");
        assert!(
            o.failures()
                .iter()
                .any(|f| matches!(f, Failure::Instance { what: w, .. } if *w == what)),
            "{key}: {:?}",
            o.failures()
        );
    }
}

#[test]
fn an_assembly_that_makes_features_of_its_own_is_an_explicit_gap() {
    let (path, out) = design(
        "mixed",
        &format!(
            "{PART}housing instance :as h\nxy sketch s :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\ns 10 mm pad :as block\n"
        ),
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Failed);
    assert!(
        matches!(
            o.failures(),
            [Failure::Lower(
                cad_lower::api::lower::LowerError::MixedDesign { .. }
            )]
        ),
        "{:?}",
        o.failures()
    );
}

#[test]
fn the_assemblys_document_is_byte_stable() {
    let src = format!(
        "{PART}{TWO}tbd part :as spindle :envelope Ø50 mm 300 mm\nspindle instance :as s\n"
    );
    let (path, a) = design("stable-a", &src);
    let (path_b, b) = design("stable-b", &src);
    let one = build_file_with(&path, &Persistent::new(), &a);
    let two = build_file_with(&path_b, &Persistent::new(), &b);
    assert_eq!(one.status(), Status::Partial, "{:?}", one.failures());
    assert_eq!(two.status(), Status::Partial);
    for doc in ["Assembly.FCStd", "tbd-spindle.FCStd"] {
        assert_eq!(
            common::normalised(&a.join(doc)),
            common::normalised(&b.join(doc)),
            "{doc} differs"
        );
    }
}

/// The assembly's ledgers (T3.1 step 4): the DoF ledger from the board, six
/// per instance with no mates; interference per pair of placed shapes, clear
/// by bounds where their boxes are apart, else a kernel fact (their common
/// volume).
#[test]
fn the_assemblys_ledgers_are_its_free_instances_and_its_interference() {
    let (path, out) = design(
        "ledgers",
        &format!(
            "{PART}{TWO}housing instance :as housing-3\nhousing-3 place :at 60 mm 0 mm 0 mm\ntbd part :as spindle :envelope Ø50 mm 300 mm\nspindle instance :as spindle-1\nspindle-1 place :at 60 mm 40 mm -120 mm\n"
        ),
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let a = o.assembly().expect("assembly facts");
    assert_eq!(
        (
            a.dof.instances,
            a.dof.grounded,
            a.dof.removed,
            a.dof.mobility
        ),
        (4, 0, 0, 24)
    );
    // six pairs of four placed shapes
    assert_eq!(a.interference.len(), 6);
    let pair = |x: &str, y: &str| {
        a.interference
            .iter()
            .find(|i| i.a == x && i.b == y)
            .unwrap_or_else(|| panic!("no {x} {y}: {:?}", a.interference))
    };
    // clear of each other by their boxes: the kernel is not asked (ruling 9)
    let clear = pair("housing-1", "housing-2");
    assert!(
        clear.clear_by_bounds && clear.volume.is_none() && !clear.interferes,
        "{clear:?}"
    );
    // half of one housing over the other: asked, and they share material
    let over = pair("housing-1", "housing-3");
    assert!(!over.clear_by_bounds, "{over:?}");
    assert!(
        over.interferes && over.volume.is_some_and(|v| v > 100_000.0),
        "{over:?}"
    );
    assert!(!over.envelope);
    // the spindle's Ø50 envelope through the Ø40 bore: interference, against an envelope
    let s = pair("housing-1", "spindle-1");
    assert!(s.interferes && s.envelope, "{s:?}");
}
