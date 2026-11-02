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

use cad_board::api::assembly::Thread;
use cad_board::api::ledger::KernelProfile;
use cad_board::api::shape::{Curve, ElementName, FaceInfo, Origin, Shape, Surface};
use cad_engine::api::build::{Kernel, build_file, build_file_with, build_with};
use cad_engine::api::outcome::{Failure, Outcome, Status};
use cad_fusion::api::{FusionKernel, Worker, port_file};
use cad_inspect::api::inspect;
use cad_lower::api::kernel::{NOT_EMITTED, Report as KernelReport, RunError};
use cad_lower::api::part::{Body, Cons, Feature, Geom};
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

/// `cube-drawing`: its two dimensions read faces, resolved by geometry; its
/// sheet a fact.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_dimension_reads_faces_by_geometry() {
    if reachable() {
        let o = built("cube-drawing");
        eprintln!("cube-drawing: not emitted {:?}", o.not_emitted());
        assert_eq!(o.not_emitted(), ["drawing"]);
    }
}

/// A chamfer's two ruled classes, a loop round a pad's top and a hole's rim:
/// `around` and the dress-up checks from the before-and-after shapes per step,
/// Fusion keeping no history (ruling R8.1).
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_chamfer_on_its_own_design() {
    if reachable() {
        let o = built("lead-in");
        let at = |l: &str| {
            o.features()
                .iter()
                .find(|f| f.label == l)
                .unwrap()
                .facts
                .euler
        };
        let (bevel, lead_in) = (at("bevel"), at("lead-in"));
        assert_eq!(
            (bevel.vertices, bevel.edges, bevel.faces, bevel.loops),
            (12, 20, 10, 10)
        );
        assert_eq!(
            (
                lead_in.vertices,
                lead_in.edges,
                lead_in.faces,
                lead_in.loops
            ),
            (15, 23, 12, 16)
        );
        // the marks from before and after are the ones OCCT's history gives,
        // face by face, step by step
        let occt = build_file(
            &root().join("examples/lead-in.cad"),
            &root().join("target/fusion-out/loop/lead-in-occt"),
        );
        assert_eq!(occt.status(), Status::Built, "{:?}", occt.failures());
        let marks = |s: &Shape| {
            let mut m: Vec<String> = s
                .faces
                .iter()
                .map(|f| {
                    let c = f.centre;
                    // adding 0.0 turns a negative zero positive
                    let n = |v: f64| (v * 100.0).round() / 100.0 + 0.0;
                    format!("{:?},{:?},{:?} {}", n(c[0]), n(c[1]), n(c[2]), f.carved)
                })
                .collect();
            m.sort();
            m
        };
        let rims = |s: &Shape| {
            s.edges
                .iter()
                .filter(|e| matches!(e.curve, Curve::Circle { .. }) && e.origin == Origin::Cut)
                .count()
        };
        let (ours, theirs) = (o.shapes().unwrap(), occt.shapes().unwrap());
        for step in ["block", "bevel", "bored", "lead-in"] {
            let Some(theirs) = theirs.shape(step) else {
                eprintln!("lead-in: OCCT reports {step} by counts only");
                continue;
            };
            let ours = ours.shape(step).unwrap();
            eprintln!("lead-in: {step} marks {:?}", marks(ours));
            assert_eq!(marks(ours), marks(theirs), "{step}");
            if step == "bored" {
                assert_eq!((rims(ours), rims(theirs)), (2, 2));
            }
        }
        on_the_table(
            &o,
            "lead-in",
            &[
                ("block", "pad", "rectangle"),
                ("bevel", "chamfer", "loop of 4 lines"),
                ("bored", "pocket through", "circle"),
                ("lead-in", "chamfer", "hole's rim"),
            ],
            "cad-core-035-R3",
        );
    }
}

/// Each step's three readings, as the profile table holds them.
fn on_the_table(o: &Outcome, design: &str, steps: &[(&str, &str, &str)], receipt: &str) {
    let dir = root().join("target/fusion-out/loop").join(design);
    let table = std::fs::read_to_string(root().join("substrate/fusion-2706.1.17.profile")).unwrap();
    let t = |v: [u32; 6]| format!("({},{},{},{},{},{})", v[0], v[1], v[2], v[3], v[4], v[5]);
    let mut off = Vec::new();
    for (label, word, shape) in steps {
        let text =
            std::fs::read_to_string(dir.join(format!("{}.step", label.replace(['-', '.'], "_"))))
                .unwrap();
        let c = inspect(&text).unwrap().counts;
        let e = o
            .features()
            .iter()
            .find(|f| f.label == *label)
            .unwrap()
            .facts
            .euler;
        let b = [e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus];
        let s = [
            c.vertices,
            c.edges,
            c.faces,
            c.loops,
            c.shells,
            c.genus.unwrap(),
        ];
        let term: Vec<String> = b
            .iter()
            .zip(s)
            .map(|(b, s)| match i64::from(*b) - i64::from(s) {
                0 => "0".to_owned(),
                d if d > 0 => format!("+{d}"),
                d => d.to_string(),
            })
            .collect();
        let row = format!(
            "{design}\t{label}\t{word}\t{shape}\t{}\t{}\t({})\t{receipt}",
            t(b),
            t(s),
            term.join(",")
        );
        eprintln!("{row}");
        if !table.contains(&row) {
            off.push(row);
        }
    }
    assert!(off.is_empty(), "off the profile table: {off:#?}");
}

/// Datum planes on their own design: each where the board says by what Fusion
/// reads of the plane, each sketch on one in the board's frame; the plane read
/// again from the script, so the check cannot pass by a report that is silent.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn datum_planes_on_their_own_design() {
    if reachable() {
        let o = built("datum-planes");
        for s in o.features() {
            assert_eq!(format!("{:?}", s.source), "Predicted", "{}", s.label);
        }
        on_the_table(
            &o,
            "datum-planes",
            &[
                ("block", "pad", "rectangle"),
                ("drilled", "pocket through", "circle, sketched on a datum"),
                ("crossed", "pocket through", "circle, sketched on a datum"),
            ],
            "cad-core-035-R4",
        );
        let script =
            std::fs::read_to_string(root().join("target/fusion-out/loop/datum-planes/sent.py"))
                .unwrap();
        let reply = Worker::new(port_file())
            .send(&script, std::time::Duration::from_secs(60))
            .unwrap();
        let report = reply.results();
        for (name, origin, normal) in [
            ("above", [60.0, 40.0, 70.0], [0.0, 0.0, 1.0]),
            ("beside", [-5.0, 40.0, 30.0], [1.0, 0.0, 0.0]),
            ("centre_plane", [60.0, 40.0, 30.0], [0.0, 1.0, 0.0]),
        ] {
            let frame = cad_lower::api::kernel::datum_frame(&report, name)
                .unwrap_or_else(|| panic!("no frame of {name}"));
            let near =
                |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(p, q)| (p - q).abs() < 1e-6);
            assert!(near(frame.origin, origin), "{name}: {frame:?}");
            let n = report[&format!("datum.{name}.normal")].clone();
            let n: Vec<f64> = n
                .split(',')
                .map(|c| c.parse::<f64>().unwrap().abs())
                .collect();
            assert!(near([n[0], n[1], n[2]], normal), "{name}: {n:?}");
        }
    }
}

/// The revolve, on the smallest turned design in the corpus: a profile of
/// shoulders and journals with a bore, turned about its x axis.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_revolve_on_its_own_design() {
    if reachable() {
        let o = built("spigot-cap");
        let cap = o.features().iter().find(|f| f.label == "cap").unwrap();
        assert_eq!(format!("{:?}", cap.source), "Predicted");
        on_the_table(
            &o,
            "spigot-cap",
            &[("cap", "revolve", "profile of shoulders and journals, bored")],
            "cad-core-035-R6",
        );
        let o = built("taper-shaft");
        let shaft = o.features().iter().find(|f| f.label == "shaft").unwrap();
        assert_eq!(format!("{:?}", shaft.source), "Predicted");
        on_the_table(
            &o,
            "taper-shaft",
            &[("shaft", "revolve", "profile of a taper between journals")],
            "cad-core-035-R6",
        );
    }
}

/// A groove on its own design: the quill's bores (a socket's cone, a drift, a
/// thread's bore, turned out of the barrel from the axis) as a revolve cut, Fusion
/// and OCCT counting the same volume; the board holds no prediction for the
/// bore on either kernel (settled on both), and the cut's marks from the shapes
/// before and after are OCCT's history-derived ones, face by face.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_groove_on_its_own_design() {
    if reachable() {
        let o = built("tailstock-quill");
        let occt = build_file(
            &root().join("examples/tailstock-quill.cad"),
            &root().join("target/fusion-out/loop/tailstock-quill-occt"),
        );
        assert_eq!(occt.status(), Status::Built, "{:?}", occt.failures());
        let source = |o: &Outcome, l: &str| {
            format!(
                "{:?}",
                o.features().iter().find(|f| f.label == l).unwrap().source
            )
        };
        for step in ["quill", "bored", "keyed"] {
            eprintln!(
                "quill: {step} {} on Fusion, {} on OCCT",
                source(&o, step),
                source(&occt, step)
            );
            assert_eq!(source(&o, step), source(&occt, step), "{step}");
        }
        let marks = |s: &Shape| {
            let mut m: Vec<String> = s
                .faces
                .iter()
                .map(|f| {
                    let c = f.centre;
                    let n = |v: f64| (v * 100.0).round() / 100.0 + 0.0;
                    format!("{:?},{:?},{:?} {}", n(c[0]), n(c[1]), n(c[2]), f.carved)
                })
                .collect();
            m.sort();
            m
        };
        let (ours, theirs) = (o.shapes().unwrap(), occt.shapes().unwrap());
        for step in ["quill", "bored", "keyed"] {
            let Some(theirs) = theirs.shape(step) else {
                eprintln!("quill: OCCT reports {step} by counts only");
                continue;
            };
            let ours = ours.shape(step).unwrap();
            eprintln!("quill: {step} marks {:?}", marks(ours));
            eprintln!("quill: {step} OCCT marks {:?}", marks(theirs));
            if step == "quill" {
                assert_eq!(marks(ours), marks(theirs), "{step}");
                continue;
            }
            // every wall a cut made is carved by the shapes before and after: the bores'
            // five (the socket's cone, the annulus where it ends, the drift, the annulus
            // where the thread bore begins, the thread bore) and the keyway's five (floor,
            // two sides, two ends). OCCT's history marks fewer (2 of the 5, and 6 of the 10:
            // not the drift, the annuli or the keyway's floor): a gap in the history,
            // not in the geometry, so its marks are held to be among Fusion's, no more.
            let carved = |s: &Shape| -> Vec<String> {
                marks(s)
                    .into_iter()
                    .filter(|m| m.ends_with("true"))
                    .collect()
            };
            assert!(
                carved(theirs).iter().all(|m| carved(ours).contains(m)),
                "{step}"
            );
            let counts = (carved(ours).len(), carved(theirs).len());
            assert_eq!(
                counts,
                if step == "bored" { (5, 2) } else { (10, 6) },
                "{step}"
            );
        }
        on_the_table(
            &o,
            "tailstock-quill",
            &[
                ("quill", "revolve", "profile of a barrel"),
                (
                    "bored",
                    "groove",
                    "profile from the axis: socket cone, drift, thread bore",
                ),
                ("keyed", "pocket blind", "rectangle across the barrel"),
            ],
            "cad-core-035-R7",
        );
    }
}

/// The other turned designs the groove opens: the two pulleys are Built, their
/// keyways predicted on the no-seam profile.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_pulleys_are_built() {
    if reachable() {
        for design in ["drive-pulley", "motor-pulley"] {
            let o = built(design);
            let keyed = o.features().iter().find(|f| f.label == "keyed").unwrap();
            assert_eq!(format!("{:?}", keyed.source), "Predicted", "{design}");
            on_the_table(
                &o,
                design,
                &[
                    ("pulley", "revolve", "profile of a hub, web and rim"),
                    ("bored", "groove", "profile from the axis: the bore"),
                    (
                        "recessed",
                        "groove",
                        "profile from the axis: the web's recess",
                    ),
                    ("grooved", "groove", "profile from the axis: the belt's vee"),
                    (
                        "keyed",
                        "pocket blind",
                        "rectangle along the bore, open at both ends",
                    ),
                ],
                "cad-core-035-R7",
            );
        }
    }
}

/// A kernel that moves one sketch's lines before Fusion draws them.
struct Moving {
    kernel: FusionKernel,
    sketch: &'static str,
    by: (f64, f64),
}

impl Kernel for Moving {
    fn profile(&self) -> KernelProfile {
        self.kernel.profile()
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        let mut moved = body.clone();
        for sk in moved.sketches.iter_mut().filter(|s| s.name == self.sketch) {
            for g in &mut sk.geom {
                if let Geom::Line { a, b } = g {
                    *a = (a.0 + self.by.0, a.1 + self.by.1);
                    *b = (b.0 + self.by.0, b.1 + self.by.1);
                }
            }
        }
        self.kernel.run(&moved, out_dir)
    }

    fn draws(&self) -> bool {
        self.kernel.draws()
    }

    fn drafts(&self) -> bool {
        self.kernel.drafts()
    }

    fn step_file(&self, out_dir: &Path, feature: &str) -> Option<PathBuf> {
        self.kernel.step_file(out_dir, feature)
    }
}

/// The spindle, the proving case's own part, from unchanged source to `Built` on
/// Fusion: the slot a rectangle of lines on the nose end (a turned frame), the
/// bolts and the 24 drive slots polar patterns of pockets on a turned body. Each
/// step on its row; the steps the board predicts predicted, the volume the
/// OCCT's and the hand figure's.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_spindle_is_built_on_fusion() {
    if reachable() {
        let o = built("spindle");
        let occt = build_file(
            &root().join("examples/spindle.cad"),
            &root().join("target/fusion-out/loop/spindle-occt"),
        );
        assert_eq!(occt.status(), Status::Built, "{:?}", occt.failures());
        for step in [
            "spindle",
            "relieved",
            "keyed",
            "bolted",
            "slotted",
            "drive-slots",
        ] {
            let source = |o: &Outcome| {
                format!(
                    "{:?}",
                    o.features()
                        .iter()
                        .find(|f| f.label == step)
                        .unwrap()
                        .source
                )
            };
            eprintln!(
                "spindle: {step} {} on Fusion, {} on OCCT",
                source(&o),
                source(&occt)
            );
            assert_eq!(source(&o), source(&occt), "{step}");
        }
        on_the_table(
            &o,
            "spindle",
            &[
                ("spindle", "revolve", "profile of the whole spindle"),
                (
                    "relieved",
                    "groove",
                    "ring relief off the axis, a rectangle of lines",
                ),
                ("keyed", "pocket blind", "rectangle tangent to a journal"),
                (
                    "bolted",
                    "pocket through",
                    "circle on the flange face, polar of 8",
                ),
                (
                    "slotted",
                    "pocket blind",
                    "rectangle of lines on the nose end",
                ),
                ("drive-slots", "polar", "24 copies of the slot"),
            ],
            "cad-core-035-R8",
        );
    }
}

/// A slot drawn 30 mm out of place is not the slot declared: Fusion's counts
/// are not the board's and the build fails at the step, by name.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_slot_off_the_nose_end_is_not_the_slot_declared() {
    if reachable() {
        let kernel = Moving {
            kernel: FusionKernel::new(Worker::new(port_file())),
            sketch: "slot",
            by: (30.0, 0.0),
        };
        let o = build_file_with(
            &root().join("examples/spindle.cad"),
            &kernel,
            &root().join("target/fusion-out/loop/spindle-moved"),
        );
        eprintln!("moved slot: {:?} {:?}", o.status(), o.failures());
        assert_ne!(o.status(), Status::Built);
        assert!(
            format!("{:?}", o.failures()).contains("slotted"),
            "{:?}",
            o.failures()
        );
    }
}

/// A sketch with an inner loop: the cover's disc with its clearance hole drawn
/// inside it as a second circle, padded as a ring. Both caps, from unchanged
/// source; the inner loop's wall is a periodic face, so its seam is on the row.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_ring_on_its_own_designs() {
    if reachable() {
        // (design, rim, clearance, bolt hole) in mm
        for (design, outer, hole, bolt) in [
            ("drive-cap", 120.0_f64, 42.0_f64, 6.6_f64),
            ("nose-cap", 150.0, 62.0, 8.4),
        ] {
            let o = built(design);
            let cover = o.features().iter().find(|f| f.label == "cover").unwrap();
            eprintln!("{design}: cover {:?} {:?}", cover.facts.euler, cover.source);
            assert_eq!(format!("{:?}", cover.source), "Predicted", "{design}");
            // the ring, not the disc and a second body: the hole is in the volume
            let f = o.kernel().unwrap();
            let ring = std::f64::consts::PI * (outer * outer - hole * hole) / 4.0 * 10.0;
            let bolts = 4.0 * std::f64::consts::PI * bolt * bolt / 4.0 * 10.0;
            assert!(
                (f.volume - (ring - bolts)).abs() < 1e-2,
                "{design}: {} vs {}",
                f.volume,
                ring - bolts
            );
            on_the_table(
                &o,
                design,
                &[
                    ("cover", "pad", "ring: a circle with a circle inside it"),
                    ("bolted", "pocket through", "four circles on the ring"),
                ],
                "cad-core-035-R9",
            );
        }
    }
}

/// A face's rounded centre and whether it is carved, sorted.
fn marks(s: &Shape) -> Vec<String> {
    let mut m: Vec<String> = s
        .faces
        .iter()
        .map(|f| {
            let c = f.centre;
            let n = |v: f64| (v * 100.0).round() / 100.0 + 0.0;
            format!("{:?},{:?},{:?} {}", n(c[0]), n(c[1]), n(c[2]), f.carved)
        })
        .collect();
    m.sort();
    m
}

/// A fillet on a housing: the four corners of the block rounded (a cylinder
/// segment each) after the bore and the holes, and the bore's rim chamfered.
/// Each step on its row, every step predicted, the marks the ones OCCT's
/// history gives.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_fillet_on_a_housing() {
    if reachable() {
        let design = "spindle-housing-interfaces";
        let o = built(design);
        for step in ["block", "bored", "holes", "corners", "lead-in"] {
            let s = o.features().iter().find(|f| f.label == step).unwrap();
            assert_eq!(format!("{:?}", s.source), "Predicted", "{step}");
        }
        let occt = build_file(
            &root().join(format!("examples/{design}.cad")),
            &root().join("target/fusion-out/loop/housing-interfaces-occt"),
        );
        assert_eq!(occt.status(), Status::Built, "{:?}", occt.failures());
        for step in ["block", "bored", "holes", "corners", "lead-in"] {
            let (ours, theirs) = (
                o.shapes().unwrap().shape(step).unwrap(),
                occt.shapes().unwrap().shape(step),
            );
            let Some(theirs) = theirs else { continue };
            eprintln!("fillet: {step} marks {:?}", marks(ours));
            eprintln!("fillet: {step} OCCT marks {:?}", marks(theirs));
            assert_eq!(marks(ours), marks(theirs), "{step}");
        }
        on_the_table(
            &o,
            design,
            &[
                ("block", "pad", "rectangle"),
                ("bored", "pocket through", "circle"),
                ("holes", "pocket through", "four circles"),
                ("corners", "fillet", "the block's four vertical edges"),
                ("lead-in", "chamfer", "the bore's rim"),
            ],
            "cad-core-035-R10",
        );
    }
}

/// The other housings the fillet opens: `dressed` and `drawing` are Built
/// (the drawing's sheet a fact); `plugged` and `choice` go as far as a pad onto
/// a body; R11 takes those two (`the_pad_onto_a_body_housings`).
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_dressed_and_drawing_housings_are_built() {
    if reachable() {
        let steps = |holes: &[&'static str]| -> Vec<(&'static str, &'static str, &'static str)> {
            let mut v = vec![("block", "pad", "rectangle")];
            v.extend(holes.iter().map(|h| (*h, "pocket through", "circles")));
            v.extend([
                ("corners", "fillet", "the block's four vertical edges"),
                ("lead-in", "chamfer", "the bore's rim"),
            ]);
            v
        };
        let o = built("spindle-housing-dressed");
        on_the_table(
            &o,
            "spindle-housing-dressed",
            &steps(&["bore.hole", "hole1", "hole2", "hole3", "hole4"]),
            "cad-core-035-R10",
        );
        let o = built("spindle-housing-drawing");
        on_the_table(
            &o,
            "spindle-housing-drawing",
            &steps(&["bored", "holes"]),
            "cad-core-035-R10",
        );
    }
}

/// `choice` Built on Fusion, volume as OCCT's. `plugged` is refused by the
/// board's own check on both kernels (its chamfer's reference is Lost, Law 10)
/// and that is the design's point; the plug's pad is shown on the design
/// without the two lines that name the lost rim, the plug filling the bore it
/// was cut for.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_pad_onto_a_body_housings() {
    if reachable() {
        let o = built("spindle-housing-choice");
        on_the_table(
            &o,
            "spindle-housing-choice",
            &[
                ("flange", "pad", "rectangle"),
                ("flange-edges", "fillet", "the flange's four vertical edges"),
                ("block", "pad onto a face", "rectangle"),
                ("bore", "pocket through", "circle"),
            ],
            "cad-core-035-R11",
        );

        let design = "spindle-housing-plugged";
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let refused = build_file_with(
            &root().join(format!("examples/{design}.cad")),
            &kernel,
            &root().join("target/fusion-out/loop").join(design),
        );
        eprintln!("{design}: {:?} {:?}", refused.status(), refused.failures());
        assert_eq!(refused.status(), Status::Failed);
        assert!(
            format!("{:?}", refused.failures()).contains("ReferenceLost"),
            "{:?}",
            refused.failures()
        );

        let text = std::fs::read_to_string(root().join(format!("examples/{design}.cad"))).unwrap();
        let source: String = text
            .lines()
            .filter(|l| !l.starts_with("bored around") && !l.starts_with("bored walls-of"))
            .map(|l| format!("{l}\n"))
            .collect();
        let ours = build_with(
            &source,
            &kernel,
            &root().join("target/fusion-out/loop/plug-without-the-rim"),
        );
        let theirs = cad_engine::api::build::build(
            &source,
            &root().join("target/fusion-out/loop/plug-without-the-rim-occt"),
        );
        assert_eq!(ours.status(), Status::Built, "{:?}", ours.failures());
        let (f, t) = (ours.kernel().unwrap(), theirs.kernel().unwrap());
        eprintln!("plug: Fusion volume {} OCCT volume {}", f.volume, t.volume);
        for s in ours.features() {
            eprintln!("plug: {} {:?} {:?}", s.label, s.facts, s.source);
        }
        assert!((f.volume - t.volume).abs() < 1e-3);
        let faces = |o: &Outcome| o.shapes().unwrap().shape("plug").unwrap().faces.len();
        eprintln!(
            "plug: faces Fusion {} OCCT {}",
            faces(&ours),
            faces(&theirs)
        );
        assert_eq!(faces(&ours), faces(&theirs));
    }
}

/// A pad onto a body there: the drive's mount is three pads (a foot, a base
/// and a plate, each joined to what stands), then pockets in the foot and the
/// plate. Built against OCCT's volume, a profile row per step.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_pad_joins_the_body_it_stands_on() {
    if reachable() {
        let o = built("drive-mount");
        // the sign: a pad adds material and is not a dress-up, so what it makes
        // is not carved; the pockets after it carve theirs. OCCT's history
        // says the same, face by face.
        let occt = build_file(
            &root().join("examples/drive-mount.cad"),
            &root().join("target/fusion-out/loop/drive-mount-occt"),
        );
        assert_eq!(occt.status(), Status::Built, "{:?}", occt.failures());
        for step in [
            "foot-plate",
            "base",
            "plate",
            "foot-bolted",
            "shaft-clear",
            "motor-bolted",
        ] {
            let ours = o.shapes().unwrap().shape(step).unwrap();
            let theirs = occt.shapes().unwrap().shape(step).unwrap();
            eprintln!("mount: {step} marks {:?}", marks(ours));
            eprintln!("mount: {step} OCCT marks {:?}", marks(theirs));
            assert_eq!(marks(ours), marks(theirs), "{step}");
            let carved = ours.faces.iter().filter(|f| f.carved).count();
            eprintln!(
                "mount: {step} carved faces {carved} of {}",
                ours.faces.len()
            );
            if step == "plate" {
                assert_eq!(carved, 0, "a pad carves nothing");
            }
        }
        on_the_table(
            &o,
            "drive-mount",
            &[
                ("foot-plate", "pad", "rectangle"),
                ("base", "pad onto a body", "rectangle"),
                ("plate", "pad onto a body", "rectangle"),
                ("foot-bolted", "pocket to depth", "circles"),
                ("shaft-clear", "pocket to depth", "circle"),
                ("motor-bolted", "pocket to depth", "polar circles"),
            ],
            "cad-core-035-R11",
        );
    }
}

/// A concave round adds material: a rectangular pocket in a block, the edges
/// of its floor rounded. The rounds are made by a dress-up and carved, as
/// OCCT's history marks them, though the step did not cut (the volume rose
/// across it); with the sign taken from the volume alone they read as not
/// carved. OCCT does not mark the floor the round touched, where Fusion's
/// derivation keeps the mark the cut gave it: the history's gap, as the quill's.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_concave_round_is_carved_though_it_adds_material() {
    if reachable() {
        const SOURCE: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch cavity :at 60 mm\n  30 mm 20 mm at 60 mm 40 mm rect\nend-sketch\ncavity 30 mm to-depth pocket :as cut\ncut floor-of edges-of horizontal 3 mm fillet :as inner-round\n";
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let ours = build_with(
            SOURCE,
            &kernel,
            &root().join("target/fusion-out/loop/concave"),
        );
        let theirs = cad_engine::api::build::build(
            SOURCE,
            &root().join("target/fusion-out/loop/concave-occt"),
        );
        assert_eq!(ours.status(), Status::Built, "{:?}", ours.failures());
        let volume = |o: &Outcome, step: &str| {
            let s = o.shapes().unwrap().shape(step).unwrap();
            s.faces.len()
        };
        eprintln!(
            "concave: faces {} / {}",
            volume(&ours, "inner-round"),
            volume(&theirs, "inner-round")
        );
        let rounds = |o: &Outcome| -> Vec<bool> {
            o.shapes()
                .unwrap()
                .shape("inner-round")
                .unwrap()
                .faces
                .iter()
                .filter(|f| matches!(f.surface, Surface::Cylinder { .. }))
                .map(|f| f.carved)
                .collect()
        };
        eprintln!(
            "concave: rounds Fusion {:?}, OCCT {:?}",
            rounds(&ours),
            rounds(&theirs)
        );
        assert_eq!(rounds(&ours), vec![true; 4]);
        assert_eq!(rounds(&theirs), vec![true; 4]);
        // the floor: Fusion keeps the cut's mark, OCCT's history loses it
        let floor = |o: &Outcome| {
            marks(o.shapes().unwrap().shape("inner-round").unwrap())
                .into_iter()
                .filter(|m| m.starts_with("60.0,40.0,30.0"))
                .collect::<Vec<_>>()
        };
        eprintln!(
            "concave: floor Fusion {:?}, OCCT {:?}",
            floor(&ours),
            floor(&theirs)
        );
        assert_eq!(floor(&ours), vec!["60.0,40.0,30.0 true".to_owned()]);
        assert_eq!(floor(&theirs), vec!["60.0,40.0,30.0 false".to_owned()]);
    }
}

/// A cut whose wall is flush with a face of the block (a notch in a corner,
/// its two walls on the block's side faces): the wall is that face, not a new
/// one, on both kernels, and keeps that face's mark.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_cut_wall_flush_with_a_face_is_that_face() {
    if reachable() {
        const SOURCE: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch notch :at 60 mm\n  0 mm 0 mm at 30 mm 20 mm rect\nend-sketch\nnotch 30 mm to-depth pocket :as cut\n";
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let ours = build_with(
            SOURCE,
            &kernel,
            &root().join("target/fusion-out/loop/notch"),
        );
        let theirs = cad_engine::api::build::build(
            SOURCE,
            &root().join("target/fusion-out/loop/notch-occt"),
        );
        assert_eq!(ours.status(), Status::Built, "{:?}", ours.failures());
        let (a, b) = (
            marks(ours.shapes().unwrap().shape("cut").unwrap()),
            marks(theirs.shapes().unwrap().shape("cut").unwrap()),
        );
        eprintln!("notch: {a:?}");
        assert_eq!(a, b);
        assert_eq!(a.len(), 9, "the two flush walls are the block's own faces");
        assert_eq!(a.iter().filter(|m| m.ends_with("true")).count(), 3);
    }
}

/// A kernel that keeps the body it was last run on, to run it again.
struct Keeping {
    kernel: FusionKernel,
    last: std::cell::RefCell<Option<Body>>,
}

impl Kernel for Keeping {
    fn profile(&self) -> KernelProfile {
        self.kernel.profile()
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        *self.last.borrow_mut() = Some(body.clone());
        self.kernel.run(body, out_dir)
    }

    fn draws(&self) -> bool {
        self.kernel.draws()
    }

    fn drafts(&self) -> bool {
        self.kernel.drafts()
    }

    fn step_file(&self, out_dir: &Path, feature: &str) -> Option<PathBuf> {
        self.kernel.step_file(out_dir, feature)
    }
}

/// The two-state revolve (Appendix A): on FreeCAD a turned profile whose
/// slanted line meets the next at a coincident point came out in one of two
/// states under load. Here the same turned profile is run on Fusion, quiet and
/// with every core busy, and the report and the STEP are compared run to run.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_turned_taper_comes_out_in_one_state_on_fusion() {
    if reachable() {
        const SOURCE: &str = "xy sketch profile :at 0 mm\n  origin Ø30 mm shoulder :as left\n  20 mm journal :as neck\n  taper :to Ø50 mm :over 30 mm :as cone\n  25 mm journal :as body\n  Ø0 mm shoulder :as right\n  origin line :as axis\nend-sketch\nprofile revolve :about x :as shaft\n";
        let kernel = Keeping {
            kernel: FusionKernel::new(Worker::new(port_file())),
            last: std::cell::RefCell::new(None),
        };
        let o = build_with(
            SOURCE,
            &kernel,
            &root().join("target/fusion-out/loop/taper"),
        );
        eprintln!("taper: {:?} {:?}", o.status(), o.failures());
        assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
        let body = kernel.last.borrow().clone().unwrap();
        // what a run gives, without what only this run is: the STEP after its header
        let state = |k: usize| {
            let dir = root().join(format!("target/fusion-out/loop/taper-{k}"));
            let report = kernel.kernel.run(&body, &dir).unwrap();
            let step = std::fs::read_to_string(dir.join("shaft.step")).unwrap();
            // all but the two lines that carry the moment of the export
            let data: Vec<String> = step
                .split_once("DATA;")
                .map(|(_, d)| d)
                .unwrap()
                .lines()
                .filter(|l| !l.contains("=PRODUCT(") && !l.contains("=PRODUCT_DEFINITION("))
                .map(str::to_owned)
                .collect();
            (report, data)
        };
        let first = state(0);
        let mut runs: Vec<(bool, _)> = (1..12).map(|k| (false, state(k))).collect();
        // then every core busy, as the trap came under load
        let busy = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let spinners: Vec<_> = (0..std::thread::available_parallelism().map_or(8, usize::from))
            .map(|_| {
                let on = busy.clone();
                std::thread::spawn(move || {
                    let mut x = 1u64;
                    while on.load(std::sync::atomic::Ordering::Relaxed) {
                        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                        std::hint::black_box(x);
                    }
                })
            })
            .collect();
        runs.extend((12..24).map(|k| (true, state(k))));
        busy.store(false, std::sync::atomic::Ordering::Relaxed);
        for s in spinners {
            s.join().unwrap();
        }
        let mut differing = 0;
        for (loaded, run) in &runs {
            if *run != first {
                differing += 1;
                eprintln!("taper: a run (busy {loaded}) differs from the first");
            }
        }
        eprintln!("taper: 24 runs, {differing} differ from the first");
        assert_eq!(differing, 0);
    }
}

/// The faces an interface resolved to on the part's tip, as (kind, a number
/// that places them, the box along the axis): a cylinder by its diameter, a
/// plane by where along x it lies.
fn turned_frames(o: &Outcome, tip: &str) -> Vec<(String, String, String)> {
    let shape = o.shapes().unwrap().shape(tip).unwrap();
    let mut out = Vec::new();
    for i in o.interfaces() {
        assert!(i.resolved, "{i:?}");
        let named = i.resolution.strip_prefix("resolved to ").unwrap();
        let names: Vec<ElementName> = named.split(' ').map(ElementName::new).collect();
        let r = |v: f64| (v * 1e3).round() / 1e3 + 0.0;
        for f in shape.faces.iter().filter(|f| names.contains(&f.name)) {
            let (kind, at) = match f.surface {
                Surface::Cylinder { axis, radius, .. } => (
                    "cylinder",
                    format!(
                        "axis {:?} diameter {}",
                        axis.map(|a| r(a.abs())),
                        r(2.0 * radius)
                    ),
                ),
                Surface::Plane { normal, offset } => (
                    "plane",
                    format!(
                        "normal {:?} at {}",
                        normal.map(|a| r(a.abs())),
                        r(offset * normal[0])
                    ),
                ),
                Surface::Cone { .. } | Surface::Other => ("other", String::new()),
            };
            let along = f.bounds.map_or(String::new(), |b| {
                format!("x {}..{}", r(b[0][0]), r(b[1][0]))
            });
            out.push((i.name.clone(), kind.to_owned(), format!("{at} {along}")));
        }
    }
    out
}

/// The same turned profile with its thread's radius 1 mm too large: every
/// vertex at y 8 is drawn and dimensioned at 9.
struct Fatter(FusionKernel);

impl Kernel for Fatter {
    fn profile(&self) -> KernelProfile {
        self.0.profile()
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        let mut fat = body.clone();
        for sk in fat.sketches.iter_mut().filter(|s| s.name == "profile") {
            let up = |y: &mut f64| {
                if (*y - 8.0).abs() < 1e-9 {
                    *y = 9.0;
                }
            };
            for g in &mut sk.geom {
                if let Geom::Line { a, b } = g {
                    up(&mut a.1);
                    up(&mut b.1);
                }
            }
            for c in &mut sk.cons {
                if let Cons::OffsetY(_, _, v) = c {
                    up(&mut v.0);
                }
            }
        }
        self.0.run(&fat, out_dir)
    }

    fn draws(&self) -> bool {
        self.0.draws()
    }

    fn drafts(&self) -> bool {
        self.0.drafts()
    }

    fn step_file(&self, out_dir: &Path, feature: &str) -> Option<PathBuf> {
        self.0.step_file(out_dir, feature)
    }
}

/// Turned frames: a lead screw's journals and shoulders, exposed as
/// interfaces, read back from the geometry Fusion built as the frames the
/// profile draws: each journal a cylinder about x of its diameter over its
/// stretch, the shoulder a plane square to x where it steps. The same
/// frames as OCCT builds. And the thread and the fits are facts.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_turned_parts_interfaces_are_frames_read_from_the_geometry() {
    if reachable() {
        let o = built("feed-leadscrew");
        let theirs = build_file(
            &root().join("examples/feed-leadscrew.cad"),
            &root().join("target/fusion-out/loop/feed-leadscrew-occt"),
        );
        assert_eq!(theirs.status(), Status::Built, "{:?}", theirs.failures());
        on_the_table(
            &o,
            "feed-leadscrew",
            &[
                ("leadscrew", "revolve", "profile of shoulders and journals"),
                (
                    "flatted",
                    "pocket to depth",
                    "rectangle on the plane a journal touches",
                ),
            ],
            "cad-core-035-R6",
        );
        let axis = "axis [1.0, 0.0, 0.0] diameter";
        let hand = [
            ("journal-left", "cylinder", format!("{axis} 12 x 0..50")),
            (
                "thread-start",
                "plane",
                "normal [1.0, 0.0, 0.0] at 50 x 50..50".to_owned(),
            ),
            ("screw", "cylinder", format!("{axis} 16 x 50..530")),
            ("journal-right", "cylinder", format!("{axis} 12 x 530..580")),
            ("handwheel-end", "cylinder", format!("{axis} 10 x 580..610")),
        ]
        .map(|(n, k, a)| (n.to_owned(), k.to_owned(), a));
        let ours = turned_frames(&o, "flatted");
        eprintln!("frames: {ours:?}");
        assert_eq!(ours, hand);
        // the same frames as the other kernel's: no mark of either in them
        assert_eq!(turned_frames(&theirs, "flatted"), ours);
        // the facts the interfaces carry
        let fact = |n: &str| o.interfaces().iter().find(|i| i.name == n).unwrap();
        assert_eq!(fact("screw").thread.as_deref(), Some("Tr16x4"));
        assert_eq!(fact("journal-left").fit, Some("g6"));
        assert_eq!(fact("journal-right").fit, Some("g6"));
        assert_eq!(fact("handwheel-end").nominal, Some(10.0));
    }
}

/// The counts cannot tell a thread 1 mm too fat from the right one; the
/// interface, which reads the frame off the geometry, does.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_turned_thread_too_fat_is_not_the_frame_declared() {
    if reachable() {
        let kernel = Fatter(FusionKernel::new(Worker::new(port_file())));
        let o = build_file_with(
            &root().join("examples/feed-leadscrew.cad"),
            &kernel,
            &root().join("target/fusion-out/loop/feed-leadscrew-fat"),
        );
        let failures = format!("{:?}", o.failures());
        eprintln!("fat: {:?} {failures}", o.status());
        assert_eq!(o.status(), Status::Failed);
        // the shoulder is seen at Ø18 where Ø16 is declared, and the thread's own
        // face, no longer of the size it was drawn to, is lost
        assert!(
            failures.contains("interface: \"thread-start\"")
                && failures.contains("expected: \"Ø16\", found: \"Ø18\""),
            "{failures}"
        );
        assert!(
            failures.contains("leadscrew.thread-span face-of"),
            "{failures}"
        );
    }
}

/// A bolt layout read back from the geometry Fusion built: the walls the
/// interface resolved to, each a cylinder, as (radius, axis, x, y), sorted.
fn walls_of(o: &Outcome, tip: &str, interface: &str) -> Vec<(f64, [f64; 3], f64, f64)> {
    let i = o.interfaces().iter().find(|i| i.name == interface).unwrap();
    assert!(i.resolved, "{i:?}");
    let named = i.resolution.strip_prefix("resolved to ").unwrap();
    let names: Vec<ElementName> = named.split(' ').map(ElementName::new).collect();
    let mut walls: Vec<_> = o
        .shapes()
        .unwrap()
        .shape(tip)
        .unwrap()
        .faces
        .iter()
        .filter(|f| names.contains(&f.name))
        .map(|f| {
            let Surface::Cylinder {
                axis,
                radius,
                point,
            } = f.surface
            else {
                panic!("{interface}: {f:?}");
            };
            let r = |v: f64| (v * 1e4).round() / 1e4;
            (
                r(radius),
                axis.map(|a| r(a.abs())),
                r(point[0]),
                r(point[1]),
            )
        })
        .collect();
    walls.sort_by(|a, b| a.partial_cmp(b).unwrap());
    walls
}

/// The bolt layout, whole: a bolt layout is the position of the holes and the
/// spec of the bolt body and head (the owner, 2026-11-01). Two parts, each
/// built on Fusion from its own file: the tapped one, the one with the
/// clearance. The positions of the holes are read from the walls Fusion built;
/// the thread and the clearance are the interfaces' facts, and the clearance
/// the bolt body has is worked out from them.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_bolted_joint_across_its_two_parts() {
    if reachable() {
        let base = built("bolted-base");
        let cover = built("bolted-cover");
        for o in [&base, &cover] {
            for s in o.features() {
                assert_eq!(format!("{:?}", s.source), "Predicted", "{}", s.label);
            }
        }
        on_the_table(
            &base,
            "bolted-base",
            &[
                ("block", "pad", "rectangle"),
                ("ring-hole.hole", "pocket to depth", "circle"),
                ("ring-tapped", "polar pattern", "4 copies of a blind circle"),
                ("grid-hole.hole", "pocket to depth", "circle"),
                ("grid-row", "linear pattern", "2 copies of a blind circle"),
                (
                    "grid-tapped",
                    "linear pattern of a linear",
                    "2 x 2 copies of a blind circle",
                ),
            ],
            "cad-core-035-R5",
        );
        on_the_table(
            &cover,
            "bolted-cover",
            &[
                ("plate", "pad", "rectangle"),
                (
                    "ring-clear",
                    "pocket through",
                    "4 circles, polar in the sketch",
                ),
                ("grid-hole.hole", "pocket through", "circle"),
                ("grid-row", "linear pattern", "2 copies of a through circle"),
                (
                    "grid-clear",
                    "linear pattern of a linear",
                    "2 x 2 copies of a through circle",
                ),
            ],
            "cad-core-035-R5",
        );
        // the face's centre, from which both parts measure their holes
        let (cx, cy) = (80.0, 50.0);
        let ring = |r: f64| -> Vec<(f64, [f64; 3], f64, f64)> {
            let mut w: Vec<_> = [(25.0, 0.0), (0.0, 25.0), (-25.0, 0.0), (0.0, -25.0)]
                .iter()
                .map(|(x, y)| (r, [0.0, 0.0, 1.0], cx + x, cy + y))
                .collect();
            w.sort_by(|a, b| a.partial_cmp(b).unwrap());
            w
        };
        let grid = |r: f64| -> Vec<(f64, [f64; 3], f64, f64)> {
            let mut w: Vec<_> = [(-60.0, -30.0), (60.0, -30.0), (-60.0, 30.0), (60.0, 30.0)]
                .iter()
                .map(|(x, y)| (r, [0.0, 0.0, 1.0], cx + x, cy + y))
                .collect();
            w.sort_by(|a, b| a.partial_cmp(b).unwrap());
            w
        };
        // where the holes are: the layout as declared, read from the walls built
        assert_eq!(walls_of(&base, "grid-tapped", "ring-bolts"), ring(2.5));
        assert_eq!(walls_of(&base, "grid-tapped", "grid-bolts"), grid(2.5));
        assert_eq!(walls_of(&cover, "grid-clear", "ring-bolts"), ring(3.3));
        assert_eq!(walls_of(&cover, "grid-clear", "grid-bolts"), grid(3.3));
        // the bolt body: the thread, and the tap drill it has (major less pitch)
        // against the nominal the tapped part exposes
        for name in ["ring-bolts", "grid-bolts"] {
            let tapped = base.interfaces().iter().find(|i| i.name == name).unwrap();
            let clear = cover.interfaces().iter().find(|i| i.name == name).unwrap();
            let thread = Thread::parse(tapped.thread.as_deref().unwrap()).unwrap();
            let tap_drill = thread.major() - thread.pitch();
            let over = clear.nominal.unwrap() - thread.major();
            eprintln!(
                "joint: {name}: {} {} on {}: tap drill {tap_drill} (the base's nominal {:?}), clearance {:?} = {over:.2} over the major",
                tapped.kind,
                tapped.thread.as_deref().unwrap(),
                tapped.reference,
                tapped.nominal,
                clear.nominal
            );
            assert_eq!(tapped.kind, clear.kind);
            assert_eq!(tapped.nominal, Some(tap_drill));
            assert!(clear.thread.is_none());
            // ISO 273's medium series for M6 is Ø6.6
            assert!((over - 0.6).abs() < 1e-9, "{over}");
        }
    }
}

/// Fusion given the grid's rows 5 mm too far apart.
struct Spread(FusionKernel);

impl Kernel for Spread {
    fn profile(&self) -> KernelProfile {
        self.0.profile()
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        let mut spread = body.clone();
        for f in &mut spread.features {
            if let Feature::LinearPattern { spacing, .. } = f {
                spacing.0 += 5.0;
            } else if let Feature::GridPattern { rows, .. } = f {
                for r in rows {
                    r.spacing.0 += 5.0;
                }
            }
        }
        self.0.run(&spread, out_dir)
    }

    fn draws(&self) -> bool {
        self.0.draws()
    }

    fn drafts(&self) -> bool {
        self.0.drafts()
    }

    fn step_file(&self, out_dir: &Path, feature: &str) -> Option<PathBuf> {
        self.0.step_file(out_dir, feature)
    }
}

/// The counts cannot tell a pattern too wide from the right one; the
/// interface, which reads the layout off the walls, does: holes 5 mm too far
/// apart are not the layout it declares.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_pattern_too_wide_is_not_the_layout_declared() {
    if reachable() {
        let kernel = Spread(FusionKernel::new(Worker::new(port_file())));
        let o = build_file_with(
            &root().join("examples/bolted-base.cad"),
            &kernel,
            &root().join("target/fusion-out/loop/bolted-spread"),
        );
        let find = |name: &str| o.interfaces().iter().find(|i| i.name == name).unwrap();
        let grid = find("grid-bolts");
        eprintln!("spread: {:?} {:?}", o.status(), grid);
        assert!(!grid.resolved, "{grid:?}");
        assert!(
            grid.resolution
                .contains("declares centres on 120 × 60 and is centres on 125 × 65"),
            "{grid:?}"
        );
    }
}

/// Fusion handed a datum plane 10 mm from where the board says.
struct Misplaced(FusionKernel);

impl Kernel for Misplaced {
    fn profile(&self) -> KernelProfile {
        self.0.profile()
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        let mut moved = body.clone();
        for d in moved.datums.iter_mut().filter(|d| d.name == "above") {
            d.placement.origin[2] += 10.0;
        }
        self.0.run(&moved, out_dir)
    }

    fn draws(&self) -> bool {
        self.0.draws()
    }

    fn drafts(&self) -> bool {
        self.0.drafts()
    }

    fn step_file(&self, out_dir: &Path, feature: &str) -> Option<PathBuf> {
        self.0.step_file(out_dir, feature)
    }
}

/// A plane Fusion holds elsewhere than the board says fails the build by
/// name: the frame is read from the plane, not echoed from the board.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_datum_plane_off_the_boards_place_fails_the_build() {
    if reachable() {
        let kernel = Misplaced(FusionKernel::new(Worker::new(port_file())));
        let o = build_file_with(
            &root().join("examples/datum-planes.cad"),
            &kernel,
            &root().join("target/fusion-out/loop/datum-misplaced"),
        );
        eprintln!("misplaced: {:?} {:?}", o.status(), o.failures());
        assert_eq!(o.status(), Status::Failed);
        assert!(
            o.failures()
                .iter()
                .any(|f| matches!(f, Failure::Frame { label, .. } if label == "above")),
            "{:?}",
            o.failures()
        );
    }
}

/// The dress-up checks read the marks: a chamfer of edges that end on a bevel
/// is no class the catalogue predicts, so the kernel settles it, as on OCCT.
/// With no marks it would read as isolated edges and be predicted wrongly.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_chamfer_on_a_bevel_is_settled_not_predicted() {
    if reachable() {
        const SOURCE: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nblock top-of edges-of horizontal 2 mm chamfer :as bevel\nblock sides-of edges-of vertical 1 mm chamfer :as corners\n";
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let ours = build_with(
            SOURCE,
            &kernel,
            &root().join("target/fusion-out/loop/on-bevel"),
        );
        let theirs = cad_engine::api::build::build(
            SOURCE,
            &root().join("target/fusion-out/loop/on-bevel-occt"),
        );
        let corners = |o: &Outcome| {
            eprintln!("on-bevel: {:?} {:?}", o.status(), o.failures());
            let s = o.features().iter().find(|f| f.label == "corners").unwrap();
            eprintln!("on-bevel: {:?} {:?}", s.facts, s.source);
            format!("{:?}", s.source)
        };
        assert_eq!(ours.status(), Status::Built, "{:?}", ours.failures());
        assert_eq!(corners(&ours), corners(&theirs));
        assert_ne!(corners(&ours), "Predicted");
    }
}

/// The first of the 17 files that need a kernel round, from unchanged source.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_headstock_housing() {
    if reachable() {
        let o = built("headstock-housing");
        let topology = o.shapes().unwrap();
        let tip = topology.shape("feet-holes").unwrap();
        // what each interface names, by the geometry it stands for
        let faces = |name: &str| -> Vec<&FaceInfo> {
            let i = o.interfaces().iter().find(|i| i.name == name).unwrap();
            assert!(i.resolved, "{i:?}");
            let named = i.resolution.strip_prefix("resolved to ").unwrap();
            let names: Vec<ElementName> = named.split(' ').map(ElementName::new).collect();
            tip.faces
                .iter()
                .filter(|f| names.contains(&f.name))
                .collect()
        };
        let plane = |name: &str, n: [f64; 3], at: f64| {
            let f = faces(name);
            assert_eq!(f.len(), 1, "{name}");
            let Surface::Plane { normal, offset } = f[0].surface else {
                panic!("{name}: {f:?}");
            };
            let same = normal.iter().zip(n).all(|(a, b)| (a - b).abs() < 1e-6);
            assert!(
                same && (offset - at).abs() < 1e-6,
                "{name}: {normal:?} {offset}"
            );
        };
        plane("drive-end", [-1.0, 0.0, 0.0], 0.0);
        plane("nose-end", [1.0, 0.0, 0.0], 220.0);
        plane("bottom", [0.0, 0.0, -1.0], 0.0);
        // a seat's floor faces out of its bore, at its depth
        plane("drive-shell-seat", [-1.0, 0.0, 0.0], -40.0);
        plane("nose-shell-seat", [1.0, 0.0, 0.0], 160.0);
        let holes = |name: &str, r: f64, axis: usize| {
            let f = faces(name);
            assert_eq!(f.len(), 4, "{name}");
            for w in f {
                let Surface::Cylinder {
                    axis: a, radius, ..
                } = w.surface
                else {
                    panic!("{name}: {w:?}");
                };
                assert!(
                    (radius - r).abs() < 1e-6 && (a[axis].abs() - 1.0).abs() < 1e-6,
                    "{name}: {w:?}"
                );
                assert!(w.inward, "{name}: {w:?}");
            }
        };
        holes("drive-shell-bolts", 2.5, 0);
        holes("nose-shell-bolts", 2.5, 0);
        holes("drive-cap-bolts", 2.5, 0);
        holes("nose-cap-bolts", 3.4, 0);
        holes("feet", 6.5, 2);
        // each step's three readings: as the profile table holds them
        let dir = root().join("target/fusion-out/loop/headstock-housing");
        let table =
            std::fs::read_to_string(root().join("substrate/fusion-2706.1.17.profile")).unwrap();
        let mut off = Vec::new();
        for s in o.features().iter().filter(|s| s.label != "casting") {
            let text = std::fs::read_to_string(
                dir.join(format!("{}.step", s.label.replace(['-', '.'], "_"))),
            )
            .unwrap();
            let c = inspect(&text).unwrap().counts;
            let e = s.facts.euler;
            let t =
                |v: [u32; 6]| format!("({},{},{},{},{},{})", v[0], v[1], v[2], v[3], v[4], v[5]);
            let d = e.loops - c.loops;
            let row = format!(
                "headstock-housing\t{}\tpocket\tcircles\t{}\t{}\t(0,-{d},0,+{d},0,0)",
                s.label,
                t([e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus]),
                t([
                    c.vertices,
                    c.edges,
                    c.faces,
                    c.loops,
                    c.shells,
                    c.genus.unwrap()
                ]),
            );
            eprintln!("{row}");
            if !table.contains(&row) {
                off.push(row);
            }
        }
        assert!(off.is_empty(), "off the profile table: {off:#?}");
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

/// An arc in a section: the five-lobe bearing shell, a circle with five arcs
/// closed end to start inside it. The ring of the arcs is the bore, five
/// cylinder faces; each step on its row, the marks OCCT's.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn an_arc_in_a_section_is_the_lobed_shell() {
    if reachable() {
        let design = "bearing-shell";
        let o = built(design);
        let occt = build_file(
            &root().join(format!("examples/{design}.cad")),
            &root().join("target/fusion-out/loop/bearing-shell-occt"),
        );
        assert_eq!(occt.status(), Status::Built, "{:?}", occt.failures());
        for step in ["shell", "bolted"] {
            let (ours, theirs) = (
                o.shapes().unwrap().shape(step).unwrap(),
                occt.shapes().unwrap().shape(step).unwrap(),
            );
            eprintln!(
                "shell: {step} faces Fusion {} OCCT {}",
                ours.faces.len(),
                theirs.faces.len()
            );
            assert_eq!(marks(ours), marks(theirs), "{step}");
        }
        on_the_table(
            &o,
            design,
            &[
                ("shell", "pad", "a circle and five arcs"),
                ("bolted", "pocket through", "circles"),
            ],
            "cad-core-035-R11",
        );
    }
}

/// The T5.4 census: every design of both corpora built on Fusion, one at a
/// time, written as a table, `Built` (volume as OCCT's) or the word it stops at.
/// It asserts nothing about a stop; the table is the evidence. Run on its own:
/// it builds a hundred designs.
#[test]
#[ignore = "drives a live Fusion for every design: CAD_FUSION=1, run alone"]
fn the_census() {
    if reachable() {
        let mut table = String::from("corpus\tdesign\tstatus\tvolume (Fusion / OCCT)\tstops at\n");
        for (corpus, dir, facts) in [
            ("t6", "examples", "conformance/1.1.4.facts"),
            (
                "toolroom",
                "examples/toolroom-lathe",
                "conformance/1.1.4.toolroom.facts",
            ),
        ] {
            let text = std::fs::read_to_string(root().join(facts)).unwrap();
            let mut files: Vec<_> = std::fs::read_dir(root().join(dir))
                .unwrap()
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "cad"))
                .collect();
            files.sort();
            for file in files {
                let design = file.file_stem().unwrap().to_string_lossy().into_owned();
                let kernel = FusionKernel::new(Worker::new(port_file()));
                let o = build_file_with(
                    &file,
                    &kernel,
                    &root()
                        .join("target/fusion-out/census")
                        .join(corpus)
                        .join(&design),
                );
                let occt = text
                    .lines()
                    .find_map(|l| l.strip_prefix(&format!("{design}\tbody.volume\t")))
                    .unwrap_or("-")
                    .to_owned();
                let ours = o
                    .kernel()
                    .map_or("-".to_owned(), |f| format!("{:.4}", f.volume));
                let stop = format!("{:?}", o.failures())
                    .replace(['\n', '\t'], " ")
                    .chars()
                    .take(400)
                    .collect::<String>();
                let row = format!(
                    "{corpus}\t{design}\t{:?}\t{ours} / {occt}\t{}\n",
                    o.status(),
                    if o.failures().is_empty() { "-" } else { &stop }
                );
                eprint!("CENSUS {row}");
                table.push_str(&row);
            }
        }
        std::fs::write(root().join("target/fusion-out/census.tsv"), table).unwrap();
    }
}

/// Built on Fusion, volume as OCCT's in `facts`, the steps printed.
fn built_in(dir: &str, facts: &str, design: &str) -> Outcome {
    let text = std::fs::read_to_string(root().join(facts)).unwrap();
    let kernel = FusionKernel::new(Worker::new(port_file()));
    let o = build_file_with(
        &root().join(dir).join(format!("{design}.cad")),
        &kernel,
        &root().join("target/fusion-out/loop").join(design),
    );
    eprintln!("{design}: {:?} failures {:?}", o.status(), o.failures());
    assert_eq!(o.status(), Status::Built, "{design}: {:?}", o.failures());
    let want: f64 = text
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{design}\tbody.volume\t")))
        .unwrap()
        .parse()
        .unwrap();
    let f = o.kernel().unwrap();
    eprintln!("{design}: volume {} OCCT {want}", f.volume);
    assert!((f.volume - want).abs() < 1e-3, "{design}");
    for s in o.features() {
        eprintln!("{design}: {} {:?} {:?}", s.label, s.facts.euler, s.source);
    }
    o
}

/// Two seam terms, each found from a mismatch: a slot through a bore's top
/// (`tailstock-body` at `split`) and a key padded onto a turned body
/// (`qsm-spindle` at `key-pad`) have a seam end inside an edge, which Fusion's
/// STEP splits and its B-rep does not. The two parts and the three designs that
/// hold them are Built, volumes as OCCT's.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_seam_ending_in_an_edge_is_a_term() {
    if reachable() {
        const T6: &str = "conformance/1.1.4.facts";
        const TOOLROOM: &str = "conformance/1.1.4.toolroom.facts";
        let o = built_in("examples", T6, "tailstock-body");
        on_the_table(
            &o,
            "tailstock-body",
            &[
                ("block", "pad", "rectangle"),
                ("bore.hole", "drill through", "circle"),
                ("split", "pocket to depth", "rectangle across a bore's top"),
                ("clamp-hole", "pocket through", "circle"),
                ("dog", "pad onto a body", "rectangle"),
                ("flange", "pad onto a body", "rectangle"),
                ("bolted", "pocket through", "four circles"),
                ("key", "pad onto a body", "rectangle"),
            ],
            "cad-core-035-R12",
        );
        let o = built_in("examples/toolroom-lathe", TOOLROOM, "qsm-spindle");
        on_the_table(
            &o,
            "qsm-spindle",
            &[
                ("spindle", "revolve", "a turned profile"),
                ("collet-seat", "revolve", "a turned profile"),
                ("bored", "groove", "a turned profile"),
                ("key-pad", "pad onto a body", "rectangle on a turned body"),
            ],
            "cad-core-035-R12",
        );
        // the assemblies that hold them are Built, now that the assembly's document
        // is Fusion's (T5.5): the parts through their own scripts, no step contradicted
        for (dir, design) in [
            ("examples", "tailstock"),
            ("examples/toolroom-lathe", "qsm-cassette"),
            ("examples/toolroom-lathe", "qsm-gearbox"),
        ] {
            let kernel = FusionKernel::new(Worker::new(port_file()));
            let o = build_file_with(
                &root().join(dir).join(format!("{design}.cad")),
                &kernel,
                &root().join("target/fusion-out/loop").join(design),
            );
            let why = format!("{:?}", o.failures());
            eprintln!("{design}: {:?} {why}", o.status());
            assert!(!why.contains("StepContradicts"), "{design}: {why}");
        }
    }
}

/// A second body in one part file: the parts that bring a solid in from a STEP
/// (`import … :as`), the motor's two bodies by their place in its file.
/// The solid is copied into the design's own body and the imported component
/// dropped; its facts are read as any other's.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn an_import_is_the_designs_own_body() {
    if reachable() {
        const T6: &str = "conformance/1.1.4.facts";
        const TOOLROOM: &str = "conformance/1.1.4.toolroom.facts";
        let o = built_in("examples", T6, "motor-stator");
        on_the_table(
            &o,
            "motor-stator",
            &[("stator", "import", "the file's first solid")],
            "cad-core-035-R12",
        );
        let o = built_in("examples", T6, "motor-rotor");
        on_the_table(
            &o,
            "motor-rotor",
            &[("rotor", "import", "the file's second solid")],
            "cad-core-035-R12",
        );
        let o = built_in("examples", T6, "spigot-cap-import");
        on_the_table(
            &o,
            "spigot-cap-import",
            &[
                ("cap", "import", "the file's one solid"),
                (
                    "doweled.hole",
                    "pocket to depth",
                    "circle on an adopted face",
                ),
            ],
            "cad-core-035-R12",
        );
        let o = built_in("examples/toolroom-lathe", TOOLROOM, "carrier-motor");
        on_the_table(
            &o,
            "carrier-motor",
            &[("stator", "import", "the file's first solid")],
            "cad-core-035-R12",
        );
    }
}

/// The smallest assembly that stopped at the assembly's document (T5.5 box 1):
/// `spindle-in-shell`, two parts mated, the bearing shell grounded and the
/// spindle placed by the board's solved mates. One Fusion document holds the
/// two as occurrences; Built, the shell's and the spindle's volumes as OCCT's.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_smallest_assembly_is_one_document() {
    if reachable() {
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let o = build_file_with(
            &root().join("examples/spindle-in-shell.cad"),
            &kernel,
            &root().join("target/fusion-out/loop/spindle-in-shell"),
        );
        eprintln!("spindle-in-shell: {:?} {:?}", o.status(), o.failures());
        assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    }
}

/// The seventeen designs that stopped at the assembly's document (T5.4 exit
/// census), by directory and conformance record.
const ASSEMBLIES: [(&str, &str, &str); 17] = [
    ("examples", "conformance/1.1.4.facts", "spindle-in-shell"),
    ("examples", "conformance/1.1.4.facts", "headstock-parts"),
    ("examples", "conformance/1.1.4.facts", "motor"),
    ("examples", "conformance/1.1.4.facts", "headstock"),
    ("examples", "conformance/1.1.4.facts", "tailstock"),
    ("examples", "conformance/1.1.4.facts", "carriage"),
    ("examples", "conformance/1.1.4.facts", "feed"),
    ("examples", "conformance/1.1.4.facts", "drive"),
    ("examples", "conformance/1.1.4.facts", "lathe"),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "bed",
    ),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "qsm-gearbox",
    ),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "qsm-cassette",
    ),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "large-wheel-cassette",
    ),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "small-tool-cassette",
    ),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "powered-carrier",
    ),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "toolroom-lathe",
    ),
    (
        "examples/toolroom-lathe",
        "conformance/1.1.4.toolroom.facts",
        "toolroom-lathe-made",
    ),
];

/// The census of the seventeen (T5.5 box 2): scratch, prints each design's status.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_seventeen_through_the_loop() {
    if !reachable() {
        return;
    }
    let only = std::env::var("CAD_ONLY").ok();
    for (dir, facts, design) in ASSEMBLIES {
        if only.as_deref().is_some_and(|o| o != design) {
            continue;
        }
        let text = std::fs::read_to_string(root().join(facts)).unwrap();
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let started = std::time::Instant::now();
        let o = build_file_with(
            &root().join(dir).join(format!("{design}.cad")),
            &kernel,
            &root().join("target/fusion-out/loop").join(design),
        );
        let line = text
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{design}\tassembly\t")))
            .unwrap_or_default();
        let want = line
            .split("volume ")
            .nth(1)
            .and_then(|v| v.split(',').next())
            .unwrap_or("?");
        let got = o.assembly().map(|a| a.volume);
        eprintln!(
            "CENSUS {design}: {:?} in {:.1}s; volume {got:?} OCCT {want}; {:?}",
            o.status(),
            started.elapsed().as_secs_f64(),
            o.failures().iter().take(3).collect::<Vec<_>>()
        );
    }
}

/// A pad off a face of the body, a boss: on every face of a box the boss adds its
/// cylinder to the volume and stands outside the box, on Fusion as on OCCT (T5.5
/// R4 box 3: the generated designs' pads off a side face).
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_pad_off_a_face_is_a_boss_outside_the_body() {
    if !reachable() {
        return;
    }
    let (box_v, boss_v) = (100.0 * 60.0 * 40.0, std::f64::consts::PI * 25.0 * 20.0);
    let mut bad = Vec::new();
    for face in ["top-of", "bottom-of", "left-of", "right-of", "front-of"] {
        let src = format!(
            "xy sketch sk1 :at 0 mm\n  0 mm 0 mm at 100 mm 60 mm rect\nend-sketch\nsk1 40 mm pad :as base\n\
             base {face} sketch sk2 :at 0 mm\n  base {face} centre-of Ø10 mm circle\nend-sketch\nsk2 20 mm pad :as boss\n"
        );
        let out = root().join("target/fusion-out/boss").join(face);
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let o = build_with(&src, &kernel, &out);
        let volume = o.kernel().map(|k| k.volume);
        let bbox = o.kernel().map(|k| k.bbox);
        eprintln!(
            "{face}: {:?} volume {volume:?} (box {box_v}, boss {boss_v:.3}) bbox {bbox:?} failures {:?}",
            o.status(),
            o.failures()
        );
        if o.status() != Status::Built || volume.is_none_or(|v| (v - box_v - boss_v).abs() > 1e-2) {
            bad.push(face);
        }
    }
    assert!(bad.is_empty(), "a boss absent or misplaced at: {bad:?}");
}

/// A boss padded off the bottom face under a through hole wider than the boss
/// stands on nothing: the part is two solids, which the engine refuses as a body
/// (`Failure::Body`) on any kernel. Fusion's report counted the first body's lumps
/// only, so the board saw one solid and the STEP's two contradicted it (T5.5 R4
/// box 3, gen-27, gen-24, gen-43).
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_pad_onto_air_is_two_solids_on_either_kernel() {
    if !reachable() {
        return;
    }
    let src = "xy sketch sk1 :at 0 mm\n  origin 193 mm 47 mm rect\nend-sketch\nsk1 61 mm pad :as base\n\
               base top-of sketch sk3 :from lower-left :at 0 mm\n  base top-of centre-of Ø23 mm circle\nend-sketch\n\
               sk3 through pocket :as hole\n\
               base bottom-of sketch sk5 :at 0 mm\n  base bottom-of centre-of Ø11 mm circle\nend-sketch\n\
               sk5 31 mm pad :as boss\n";
    let out = root().join("target/fusion-out/air");
    let on_fusion = build_with(src, &FusionKernel::new(Worker::new(port_file())), &out);
    let on_occt = cad_engine::api::build::build(src, &out.join("occt"));
    let two = |o: &Outcome| {
        o.failures()
            .iter()
            .any(|f| matches!(f, Failure::Body { at: Some(a), solids, .. } if a == "boss" && solids == "2"))
    };
    assert!(two(&on_occt), "{:?}", on_occt.failures());
    assert!(two(&on_fusion), "{:?}", on_fusion.failures());
    // and a boss on the mouth of a hole, touching the body along an edge only:
    // Fusion's API calls the body one lump, its STEP holds two solids
    let src = "xy sketch sk1 :at 0 mm\n  0 mm 0 mm at 107 mm 113 mm rect\nend-sketch\nsk1 18 mm pad :as base\n\
               base left-of sketch sk6 :at 0 mm\n  base left-of centre-of Ø3 mm circle\nend-sketch\n\
               sk6 through pocket :as hole\n\
               base right-of sketch sk11 :at 0 mm\n  base right-of centre-of Ø3 mm circle\nend-sketch\n\
               sk11 36 mm pad :as boss\n";
    let out = root().join("target/fusion-out/mouth");
    let on_fusion = build_with(src, &FusionKernel::new(Worker::new(port_file())), &out);
    let on_occt = cad_engine::api::build::build(src, &out.join("occt"));
    assert!(two(&on_occt), "{:?}", on_occt.failures());
    assert!(two(&on_fusion), "{:?}", on_fusion.failures());
}

/// The `export` word writes a solid's STEP and STL on Fusion as on OCCT: the
/// feature's shape as it stood at that step, the file where the design says (T5.5
/// R4 box 4).
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_solid_is_exported_as_step_and_stl() {
    if !reachable() {
        return;
    }
    let src = "xy sketch sk1 :at 0 mm\n  0 mm 0 mm at 100 mm 60 mm rect\nend-sketch\nsk1 40 mm pad :as base\n\
               base export :as step :to first.step\n\
               base top-of sketch sk2 :at 0 mm\n  base top-of centre-of Ø10 mm circle\nend-sketch\nsk2 20 mm pad :as boss\n\
               boss export :as stl :to second.stl\nboss export :as step :to second.step\n";
    let out = root().join("target/fusion-out/exports");
    let o = build_with(src, &FusionKernel::new(Worker::new(port_file())), &out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let size = |f: &str| std::fs::metadata(out.join(f)).map(|m| m.len()).unwrap_or(0);
    for f in ["first.step", "second.step", "second.stl"] {
        assert!(size(f) > 0, "{f} not written");
    }
    // the base's STEP is the base as it stood: one cylinder fewer than the boss's
    let solids = |f: &str| {
        cad_inspect::api::inspect(&std::fs::read_to_string(out.join(f)).unwrap())
            .unwrap()
            .counts
            .faces
    };
    assert_eq!(solids("first.step"), 6);
    assert_eq!(solids("second.step"), 8);
}

/// A through pocket inside the hole an earlier one already made meets no body: OCCT
/// cuts nothing and the step stands as the one before; Fusion refused it ("body not
/// found to extrude through"). The same design, the same step (T5.5 R4 box 5: the
/// six through-all refusals of the census, gen-15, 25, 38, 49, 56, 59).
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_through_pocket_in_air_is_a_step_that_cuts_nothing() {
    if !reachable() {
        return;
    }
    let src = "xy sketch sk1 :at 0 mm\n  0 mm 0 mm at 65 mm 52 mm rect\nend-sketch\nsk1 73 mm pad :as base\n\
               base top-of sketch sk3 :at 0 mm\n  base top-of centre-of Ø11 mm circle\nend-sketch\nsk3 through pocket :as hole\n\
               base bottom-of sketch sk6 :at 0 mm\n  base bottom-of centre-of Ø10 mm circle\nend-sketch\nsk6 through pocket :as again\n\
               base top-of sketch sk7 :at 0 mm\n  base top-of centre-of Ø9 mm circle\nend-sketch\nsk7 1 mm to-depth pocket :as blind\n";
    let out = root().join("target/fusion-out/air-pocket");
    let on_fusion = build_with(src, &FusionKernel::new(Worker::new(port_file())), &out);
    let on_occt = cad_engine::api::build::build(src, &out.join("occt"));
    assert_eq!(on_occt.status(), Status::Built, "{:?}", on_occt.failures());
    assert_eq!(
        on_fusion.status(),
        Status::Built,
        "{:?}",
        on_fusion.failures()
    );
    for o in [&on_occt, &on_fusion] {
        let f = |l: &str| o.features().iter().find(|f| f.label == l).unwrap().facts;
        assert_eq!(f("hole"), f("again"));
        assert_eq!(f("hole"), f("blind"));
    }
}
