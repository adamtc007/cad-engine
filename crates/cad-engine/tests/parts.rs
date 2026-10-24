//! Parts as units (T3.1 step 2; ruling 7 on cad-asm-000): the runtime builds
//! each part an assembly names from its own file, as its own design, into its
//! own document under the build's output directory, and brings onto the
//! assembly board only the facts that build recorded: name, source hash,
//! envelope, volume and each interface with its geometry in the part's frame.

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

use cad_board::api::assembly::{InterfaceGeometry, InterfaceKind, PartFacts, PartSource};
use cad_engine::api::{
    build::{Headless, Persistent, build_file_with, build_with},
    outcome::{Failure, Outcome, Status},
};
use std::path::{Path, PathBuf};

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");

/// A scratch design directory holding `files`, and the assembly in it.
fn design(name: &str, files: &[(&str, &str)], assembly: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/parts").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    for (f, src) in files {
        let path = dir.join(f);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(path, src).expect("write");
    }
    let path = dir.join("assembly.cad");
    std::fs::write(&path, assembly).expect("write");
    (path, dir.join("out"))
}

fn facts<'a>(o: &'a Outcome, name: &str) -> Option<&'a PartFacts> {
    let b = o.board();
    b.parts().into_iter().find_map(|id| {
        let p = b.part(id)?;
        match p.source() {
            PartSource::Made { facts, .. } if p.name() == name => facts.as_ref(),
            PartSource::Made { .. } | PartSource::Tbd { .. } => None,
        }
    })
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6)
}

#[test]
fn a_part_brings_its_recorded_facts_and_nothing_of_its_history() {
    let (path, out) = design(
        "housing",
        &[("spindle-housing-interfaces.cad", HOUSING)],
        "part \"spindle-housing-interfaces.cad\" :as housing\n",
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let f = facts(&o, "housing").expect("the housing's facts");
    assert!(f.complete);
    assert!(f.hash.starts_with("fnv1a64:"), "{}", f.hash);
    assert!(near(f.envelope.min, [0.0; 3]), "{:?}", f.envelope);
    assert!(
        near(f.envelope.max, [120.0, 80.0, 60.0]),
        "{:?}",
        f.envelope
    );
    // the part built alone gives the same volume: the facts are its own build's
    let alone = build_with(HOUSING, &Headless, &out.join("alone"));
    assert_eq!(alone.status(), Status::Built);
    assert_eq!(f.volume, alone.kernel().expect("kernel").volume);
    // each interface, its kind, nominal and fit, and what it resolved to
    let named: Vec<(&str, InterfaceKind)> = f
        .interfaces
        .iter()
        .map(|i| (i.name.as_str(), i.kind))
        .collect();
    assert_eq!(
        named,
        [
            ("bore", InterfaceKind::Bore),
            ("top", InterfaceKind::Face),
            ("feet", InterfaceKind::BoltPattern),
            ("bottom", InterfaceKind::Face)
        ]
    );
    match &f.interfaces[0].geometry {
        Some(InterfaceGeometry::Cylinder(c)) => {
            assert!(near(c.direction, [0.0, 0.0, 1.0]), "{c:?}");
            assert!(near(c.point, [60.0, 40.0, 0.0]), "{c:?}");
            assert!((c.diameter - 40.0).abs() < 1e-6, "{c:?}");
            // the lead-in chamfer takes the last millimetre of the bore
            assert!((c.length - 59.0).abs() < 1e-6, "{c:?}");
        }
        other => panic!("the bore: {other:?}"),
    }
    assert_eq!(f.interfaces[0].nominal, Some(40.0));
    assert_eq!(f.interfaces[0].fit.map(|x| x.class()), Some("H7"));
    match &f.interfaces[1].geometry {
        Some(InterfaceGeometry::Plane(p)) => {
            assert!(near(p.normal, [0.0, 0.0, 1.0]), "{p:?}");
            assert!(near(p.origin, [60.0, 40.0, 60.0]), "{p:?}");
            // the top's outline: its four sides and four filleted corners,
            // and the rim of the chamfer in it
            assert!(p.outline.len() >= 9, "{:?}", p.outline);
        }
        other => panic!("the top: {other:?}"),
    }
    match &f.interfaces[2].geometry {
        Some(InterfaceGeometry::Holes(h)) => {
            assert_eq!(h.len(), 4);
            for hole in h {
                assert!((hole.diameter - 8.0).abs() < 1e-6, "{hole:?}");
                assert!((hole.length - 60.0).abs() < 1e-6, "{hole:?}");
                assert!(near(hole.direction, [0.0, 0.0, 1.0]), "{hole:?}");
                assert!((hole.point[2]).abs() < 1e-6, "{hole:?}");
            }
        }
        other => panic!("the feet: {other:?}"),
    }
    // nothing of its history is on the assembly board
    for label in ["footprint", "block", "bored", "holes", "corners", "lead-in"] {
        assert!(o.board().find(label).is_none(), "{label} is the part's own");
    }
    assert!(o.board().interfaces().is_empty());
    // its own document, under the build's output directory, as built alone
    let own = out.join("spindle-housing-interfaces/Part.FCStd");
    assert_eq!(
        common::normalised(&own),
        common::normalised(&out.join("alone/Part.FCStd")),
        "the part's document is the part built alone"
    );
}

/// `top-of housing` is a check error: a part's history is not on the board.
#[test]
fn a_parts_faces_cannot_be_referenced_from_the_assembly() {
    let (path, out) = design(
        "top-of",
        &[("spindle-housing-interfaces.cad", HOUSING)],
        "part \"spindle-housing-interfaces.cad\" :as housing\nhousing top-of\n",
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Failed);
    let codes: Vec<&str> = o.problems().iter().map(|p| p.kind.code()).collect();
    assert!(codes.contains(&"C0062"), "{codes:?}");
}

#[test]
fn a_part_that_fails_its_own_build_fails_the_assembly() {
    let (path, out) = design(
        "failing",
        &[(
            "broken.cad",
            "xy sketch s :at 0 mm\n  origin 40 mm rect\nend-sketch\n",
        )],
        "part \"broken.cad\" :as broken\n",
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Failed);
    match o.failures() {
        [Failure::Part { name, failures, .. }] => {
            assert_eq!(name, "broken");
            assert!(
                matches!(failures.as_slice(), [Failure::Check(_)]),
                "{failures:?}"
            );
        }
        other => panic!("{other:?}"),
    }
    // a part not there, and a sub-assembly whose own part is not there
    // (cad-asm-001 ruling 6: a part file may name parts, T3.4)
    let (path, out) = design(
        "missing",
        &[("sub.cad", "part \"other.cad\" :as other\n")],
        "part \"absent.cad\" :as absent\npart \"sub.cad\" :as sub\n",
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Failed);
    let why: Vec<(&str, &[Failure])> = o
        .failures()
        .iter()
        .filter_map(|f| {
            if let Failure::Part { why, failures, .. } = f {
                Some((why.as_str(), failures.as_slice()))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(why.len(), 2, "{:?}", o.failures());
    assert!(why[0].0.starts_with("cannot read"), "{why:?}");
    assert_eq!(why[1].0, "its own parts could not be read", "{why:?}");
    assert!(
        matches!(why[1].1, [Failure::Part { name, why, .. }] if name == "other" && why.starts_with("cannot read")),
        "{why:?}"
    );
}

/// A part whose own build is Partial makes the assembly Partial, its facts
/// those of what it determined; a tbd part brings its name, its envelope and
/// the interfaces it declares, and is a query.
#[test]
fn a_partial_part_or_a_tbd_part_makes_the_assembly_partial() {
    let block = "xy sketch footprint :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\nfootprint 10 mm pad :as block\ntbd part :as insert\n";
    let (path, out) = design(
        "partial",
        &[("block.cad", block)],
        "part \"block.cad\" :as slab\ntbd part :as spindle :envelope Ø50 mm 300 mm\nspindle expose :kind journal :nominal Ø40 mm :as journal\n",
    );
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let f = facts(&o, "slab").expect("the block's facts");
    assert!(!f.complete);
    assert!(near(f.envelope.max, [40.0, 20.0, 10.0]), "{:?}", f.envelope);
    assert!((f.volume - 8000.0).abs() < 1e-6);
    let spindle = o
        .board()
        .parts()
        .into_iter()
        .filter_map(|id| o.board().part(id))
        .find(|p| p.name() == "spindle")
        .expect("spindle");
    assert!(matches!(
        spindle.source(),
        PartSource::Tbd {
            envelope: Some(e)
        } if e.as_cylinder().is_some()
    ));
    assert_eq!(o.interfaces().len(), 1);
    assert_eq!(o.interfaces()[0].name, "journal");
    assert!(o.queries().iter().any(|q| q.node == "spindle"));
}
