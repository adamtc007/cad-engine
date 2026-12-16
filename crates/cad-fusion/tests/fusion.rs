//! The plate through a live Fusion (T5.4), from unchanged source: emitted,
//! sent by the worker to the cad-transport add-in, realised as facts on the
//! plate's board, its STEP read by cad-inspect, and all of it held beside
//! OCCT's facts for the same file and against the ShapeManager profile table.
//! Ignored: run by check-exit only (dispatch T5, standing ruling 3), and
//! even then only where `CAD_FUSION=1` and the add-in's port file exists;
//! otherwise it says why and stops.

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

use cad_board::api::board::{Board, Facts};
use cad_board::api::core::{Handle, Oracle, Order};
use cad_document::api::assembly::{Assembly, Link, LinkTarget, PartDocument};
use cad_document::api::kernel::Kernel;
use cad_fusion::api::{Fusion, FusionKernel, Plan, Worker, port_file, sheets_not_emitted};
use cad_inspect::api::inspect;
use cad_lower::api::lower::lower;
use cad_vocab::api::{check::check, lexicon::Lexicon, program::Item};
use std::path::Path;

const FUSION: &str = "2707.1.23";

fn reachable() -> bool {
    if std::env::var("CAD_FUSION").as_deref() != Ok("1") {
        eprintln!("skipped: CAD_FUSION is not 1");
        return false;
    }
    if !port_file().is_file() {
        eprintln!(
            "skipped: no {} (is the cad-transport add-in running?)",
            port_file().display()
        );
        return false;
    }
    true
}

/// A fact of `design` in OCCT's conformance record.
fn occt(design: &str, key: &str) -> String {
    let facts = std::fs::read_to_string("../../conformance/1.1.4.facts").unwrap();
    let prefix = format!("{design}\t{key}\t");
    facts
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no {key} of {design}"))
        .to_owned()
}

/// The ShapeManager profile's row for a step of a design: B-rep, STEP, seam term.
fn profile_row(design: &str, step: &str) -> Option<[String; 3]> {
    let table =
        std::fs::read_to_string(format!("../../substrate/fusion-{FUSION}.profile")).unwrap();
    table
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|c| c[0] == design && c[1] == step)
        .map(|c| [c[4].to_owned(), c[5].to_owned(), c[6].to_owned()])
}

fn tuple(t: [u32; 6]) -> String {
    format!("({},{},{},{},{},{})", t[0], t[1], t[2], t[3], t[4], t[5])
}

fn of_facts(f: Facts) -> [u32; 6] {
    let e = f.euler;
    [e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus]
}

/// B-rep minus STEP, each term signed as the row writes it.
fn seam_term(brep: [u32; 6], step: [u32; 6]) -> String {
    let terms: Vec<String> = brep
        .iter()
        .zip(step)
        .map(|(b, s)| match i64::from(*b) - i64::from(s) {
            0 => "0".to_owned(),
            d if d > 0 => format!("+{d}"),
            d => d.to_string(),
        })
        .collect();
    format!("({})", terms.join(","))
}

/// Build `design` from its file, unchanged, and hold it: validity by the
/// board's reads, shared facts beside OCCT's, each step against its profile row.
fn built_beside_occt(design: &str) {
    let path = Path::new("../../examples").join(format!("{design}.cad"));
    built(design, &std::fs::read_to_string(&path).unwrap(), true);
}

/// As `built_beside_occt`, of `source`; `recorded` whether OCCT's conformance
/// record holds it.
fn built(design: &str, source: &str, recorded: bool) {
    let mut lexicon = Lexicon::base().unwrap();
    for (file, _) in check(source, &lexicon).libraries().to_vec() {
        let text = std::fs::read_to_string(Path::new("../../examples").join(&file)).unwrap();
        lexicon.add_library(file, text);
    }
    let r = check(source, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    let body = lower(r.board(), r.program()).unwrap();
    let names: Vec<String> = body.features.iter().map(|f| f.name().to_owned()).collect();
    let labels: Vec<String> = r
        .program()
        .items()
        .iter()
        .filter_map(|i| match i {
            Item::Feature(f) => Some(f.label().to_owned()),
            Item::Sketch(_) => None,
        })
        .collect();
    assert_eq!(names.len(), labels.len());
    let tip = format!("{}.step", body.name);
    for sheet in sheets_not_emitted(&body) {
        eprintln!("{sheet}");
    }
    let out = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/fusion-out")
        .join(design);
    std::fs::create_dir_all(&out).unwrap();
    let out = out.canonicalize().unwrap();
    let mut fusion = Fusion::new(Worker::new(port_file()), &out);
    let upto = r.board().cursors().last().unwrap();
    let facts = fusion
        .realise(r.board(), &Plan::new(body, labels.clone()), upto)
        .unwrap();
    let reply = fusion.reply().unwrap();
    assert!(reply.ok(), "{:?}\n{}", reply.error(), reply.stderr());
    assert_eq!(reply.fusion(), FUSION);
    let res = reply.results();

    // validity is the board's reads (T5 rulings on cad-core-034-R2, ruling 1)
    assert_eq!(res["body.count"], "1");
    assert_eq!(res["body.isSolid"], "True");
    assert_eq!(res["body.shells_closed"], "True");

    let i = inspect(&std::fs::read_to_string(out.join(tip)).unwrap()).unwrap();
    let volume = res["body.volume"].parse::<f64>().unwrap();
    let bbox = res["body.bbox"].clone();
    eprintln!("{design:30} {:18} Fusion {volume:.4}", "volume");
    eprintln!("{design:30} {:18} Fusion {bbox}", "bbox");
    if recorded {
        let occt_volume: f64 = occt(design, "body.volume").parse().unwrap();
        eprintln!("{design:30} {:18} OCCT {occt_volume}", "volume");
        eprintln!(
            "{design:30} {:18} OCCT {}",
            "bbox",
            occt(design, "body.bbox")
        );
        assert!((volume - occt_volume).abs() < 1e-3, "{volume} mm3");
        assert!((i.volume.unwrap() - occt_volume).abs() < 1e-3);
        assert_eq!(bbox, occt(design, "body.bbox"));
    }

    let mut off = Vec::new();
    for (name, label) in names.iter().zip(&labels) {
        let key = Handle::key(r.board().find(label).unwrap());
        let brep = facts
            .iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, f)| Board::built_counts(f))
            .map(of_facts)
            .unwrap_or_else(|| panic!("no fact of {name}: {res:?}"));
        let at =
            inspect(&std::fs::read_to_string(out.join(format!("{name}.step"))).unwrap()).unwrap();
        let c = at.counts;
        let step = [
            c.vertices,
            c.edges,
            c.faces,
            c.loops,
            c.shells,
            c.genus.unwrap(),
        ];
        let row = [tuple(brep), tuple(step), seam_term(brep, step)];
        eprintln!(
            "{design:30} {name:18} B-rep {:20} STEP {:20} seam {:18} OCCT {}",
            row[0],
            row[1],
            row[2],
            if recorded {
                occt(design, &format!("feature.{name}"))
            } else {
                String::new()
            }
        );
        if profile_row(design, name).as_ref() != Some(&row) {
            off.push(format!("{design} {name}: {row:?}"));
        }
    }
    assert!(off.is_empty(), "off the profile table: {off:#?}");
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_plate_from_unchanged_source_beside_occts_facts() {
    if reachable() {
        built_beside_occt("plate");
    }
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_housing_from_unchanged_source_beside_occts_facts() {
    if reachable() {
        built_beside_occt("spindle-housing");
    }
}

/// The plate with its bore stopped 3 deep: a design of the blind cut's Appendix
/// B class, in no example yet that lowers without a kernel round.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_blind_circle() {
    if reachable() {
        built(
            "blind-circle",
            "xy sketch outline :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\noutline 10 mm pad\nxy sketch bore :at 10 mm\n  12 mm 10 mm at \u{d8}10 mm circle\nend-sketch\nbore 3 mm to-depth pocket :as hole\n",
            false,
        );
    }
}

/// T5.5 box 1: a part in the assembly's document is built from its own program
/// by the same script its own build sent, so its facts there are the facts it
/// has alone: every key the part's run reported is reported again under the
/// part's prefix with the same value, the STEP's paths and the version aside.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_parts_facts_in_the_assembly_equal_its_facts_alone() {
    if !reachable() {
        return;
    }
    let source = std::fs::read_to_string("../../examples/plate.cad").unwrap();
    let lexicon = Lexicon::base().unwrap();
    let r = check(&source, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    let body = lower(r.board(), r.program()).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fusion-out/in-assembly");
    let _ = std::fs::remove_dir_all(&root);
    let kernel = FusionKernel::new(Worker::new(port_file()));
    // the part alone, in the directory its document is named in
    let alone = kernel.run(&body, &root.join("plate")).unwrap();
    let asm = Assembly {
        name: "pair".to_owned(),
        parts: vec![PartDocument {
            document: "plate/Part.FCStd".to_owned(),
            body: "Part".to_owned(),
        }],
        placeholders: Vec::new(),
        links: vec![Link {
            name: "plate_1".to_owned(),
            instance: "plate-1".to_owned(),
            target: LinkTarget::Part(0),
            at: [30.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            angle: 90.0,
        }],
        asked: Vec::new(),
        nested: Vec::new(),
        drawing: Default::default(),
    };
    let together = kernel.run_assembly(&asm, &root).unwrap();
    let mut compared = 0;
    for (k, v) in &alone {
        if k.starts_with("kernel.") || k.ends_with(".step_written") {
            continue;
        }
        assert_eq!(together.get(&format!("part.0.{k}")), Some(v), "{k}");
        compared += 1;
    }
    assert!(compared > 40, "{compared} facts compared");
    // placed by the board's transform: the plate turned a quarter and moved
    // 30 mm along x, so its box is the turned plate's
    assert_eq!(
        together.get("assembly.links").map(String::as_str),
        Some("1")
    );
    assert_eq!(
        together.get("link.plate_1.state").map(String::as_str),
        Some("ok")
    );
    assert_eq!(
        together.get("link.plate_1.volume"),
        alone.get("body.volume")
    );
    eprintln!("plate_1 box {:?}", together.get("link.plate_1.bbox"));
    eprintln!("plate alone {:?}", alone.get("body.bounds"));
}

/// T5.5 R2: a part built before in the run is read back into the next assembly
/// as its bodies, and what the assembly reports of it is what it reported when the
/// part was built there, and what the part has alone: volume, box, faces, edges,
/// vertices. The second assembly is also the quicker.
#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn a_part_built_before_in_the_run_has_the_facts_it_had() {
    if !reachable() {
        return;
    }
    let source = std::fs::read_to_string("../../examples/plate.cad").unwrap();
    let lexicon = Lexicon::base().unwrap();
    let r = check(&source, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    let body = lower(r.board(), r.program()).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fusion-out/reused");
    let _ = std::fs::remove_dir_all(&root);
    let kernel = FusionKernel::new(Worker::new(port_file()));
    let (a, b) = (root.join("variant-a"), root.join("variant-b"));
    let alone = kernel.run(&body, &a.join("plate")).unwrap();
    // asked again in another variant's directory: not sent again, the same report
    assert_eq!(kernel.run(&body, &b.join("plate")).unwrap(), alone);
    let asm = |at: [f64; 3]| Assembly {
        name: "pair".to_owned(),
        parts: vec![PartDocument {
            document: "plate/Part.FCStd".to_owned(),
            body: "Part".to_owned(),
        }],
        placeholders: Vec::new(),
        links: vec![Link {
            name: "plate_1".to_owned(),
            instance: "plate-1".to_owned(),
            target: LinkTarget::Part(0),
            at,
            axis: [0.0, 0.0, 1.0],
            angle: 0.0,
        }],
        asked: Vec::new(),
        nested: Vec::new(),
        drawing: Default::default(),
    };
    let built = kernel.run_assembly(&asm([0.0, 0.0, 0.0]), &a).unwrap();
    assert!(
        built.keys().any(|k| k.starts_with("part.0.")),
        "the first assembly builds the part"
    );
    let read = kernel.run_assembly(&asm([0.0, 0.0, 0.0]), &b).unwrap();
    assert!(
        !read.keys().any(|k| k.starts_with("part.0.")),
        "the second reads its bodies back"
    );
    assert!(read.contains_key("seconds.reused"), "{read:?}");
    for k in ["state", "bbox", "volume", "topology"] {
        let key = format!("link.plate_1.{k}");
        assert_eq!(read.get(&key), built.get(&key), "{key}");
    }
    assert_eq!(
        read.get("link.plate_1.volume"),
        alone.get("body.volume"),
        "the part alone"
    );
    let n = |k: &str| alone.get(k).cloned().unwrap_or_default();
    assert_eq!(
        read.get("link.plate_1.topology")
            .cloned()
            .unwrap_or_default(),
        format!(
            "{},{},{}",
            n("body.faces"),
            n("body.edges"),
            n("body.vertices")
        )
    );
    // placed where the board says, the bodies read back move with the component
    let moved = kernel.run_assembly(&asm([30.0, 0.0, 0.0]), &b).unwrap();
    assert_ne!(
        moved.get("link.plate_1.bbox"),
        read.get("link.plate_1.bbox")
    );
    assert_eq!(
        moved.get("link.plate_1.volume"),
        read.get("link.plate_1.volume")
    );
}
