//! The proa's fold joint (T8.4, cad-core-038; EOP-VS-PROA-001 4.2, "What it
//! must do", items 1–3): two knuckles interleaved on a hinge pin, with a lock
//! pin beside it, in two states of one design (`examples/proa/fold-joint.cad`).
//! The hinge pin is held so it can be withdrawn, not pressed in (owner,
//! 2026-11-17; cad-core-039): a sliding fit in all five leaves, kept by its
//! head on the top leaf and a clip through its tip under the lowest.
//! Sailing, both pins in: the two halves have no freedom between them.
//! Folding, the lock pin out: one freedom, a turn about the hinge pin through
//! 180 degrees, at the end of which the halves lie side by side; nothing
//! clashes through the turn. The board reads interference at a travel's two
//! ends; the turn between them is read by building the same source with its
//! travel's ends stepped through it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use cad_engine::api::{
    build::build_file,
    outcome::{AssemblyFacts, Outcome, Status},
};

/// The travel line the folding state is written with.
const TRAVEL: &str = "ama-knuckle-1 place :travel 0 deg 180 deg";

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// The fold joint, built once for the file's tests.
fn joint() -> &'static Outcome {
    static BUILT: OnceLock<Outcome> = OnceLock::new();
    BUILT.get_or_init(|| {
        build_file(
            &examples().join("proa/fold-joint.cad"),
            Path::new("target/proa-fold/joint"),
        )
    })
}

/// A state of the joint: built, every mate met, with its assembly's facts.
fn state<'a>(o: &'a Outcome, name: &str) -> &'a AssemblyFacts {
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["sailing", "folding"], "the joint's states");
    let (_, v) = o.variants().iter().find(|(n, _)| n == name).unwrap();
    // the beam halves are tbd: the state is partial, never failed
    assert_eq!(v.status(), Status::Partial, "{name}: {:?}", v.failures());
    assert!(v.failures().is_empty(), "{name}: {:?}", v.failures());
    let a = v.assembly().unwrap();
    for m in &a.mates {
        assert!(
            ["solved", "consistent", "pending"].contains(&m.state),
            "{name}: {m:?}"
        );
    }
    let clashes: Vec<_> = a.interference.iter().filter(|i| i.interferes).collect();
    assert!(clashes.is_empty(), "{name} at rest: {clashes:?}");
    a
}

/// Each body that moves, with its freedoms and how many it has.
fn moving(a: &AssemblyFacts) -> Vec<(String, Vec<String>, u32)> {
    a.dof
        .nested
        .iter()
        .map(|l| (l.body.clone(), l.freedoms.clone(), l.dof))
        .collect()
}

/// Sailing, both pins in: the ama half's knuckle turns on the hinge's axis
/// and the two pins' holes lock that turn at 0; nothing between the halves is
/// free. The two pins' own spins in their holes are the only freedoms left,
/// and move neither half.
#[test]
fn sailing_both_pins_in_leaves_the_halves_no_freedom() {
    let a = state(joint(), "sailing");
    assert_eq!(
        moving(a),
        [
            (
                "ama-knuckle-1".to_owned(),
                vec!["about z, locked at 0 deg".to_owned()],
                0
            ),
            ("hinge-pin-1".to_owned(), vec!["about z".to_owned()], 1),
            ("lock-pin-1".to_owned(), vec!["about z".to_owned()], 1),
        ]
    );
    for i in &a.dof.each {
        if !["hinge-pin-1", "lock-pin-1"].contains(&i.name.as_str()) {
            assert_eq!(i.dof, 0, "{i:?}");
        }
    }
    let lock = a.mates.iter().find(|m| m.name == "pins-in").unwrap();
    assert_eq!(lock.state, "consistent", "{lock:?}");
    assert!(a.travel.is_empty(), "{:?}", a.travel);
}

/// Folding, the lock pin out: one freedom between the halves, the ama half's
/// knuckle about the hinge pin (z), travelling 0 to 180 degrees; clear at
/// both ends; at 180 the knuckle stands turned half round the hinge pin's
/// centre (0, 100), beside the hull half's. The hinge pin's own spin is the
/// other freedom, and moves neither half.
#[test]
fn folding_lock_pin_out_leaves_one_turn_of_180_degrees() {
    let a = state(joint(), "folding");
    assert_eq!(
        moving(a),
        [
            ("ama-knuckle-1".to_owned(), vec!["about z".to_owned()], 1),
            ("hinge-pin-1".to_owned(), vec!["about z".to_owned()], 1),
        ]
    );
    assert_eq!(a.dof.mobility, 2);
    assert!(a.dof.each.iter().all(|i| i.name != "lock-pin-1"));
    let ends: Vec<(f64, &str)> = a.travel.iter().map(|t| (t.at, t.unit.as_str())).collect();
    assert_eq!(ends, [(0.0, "deg"), (180.0, "deg")]);
    for t in &a.travel {
        assert_eq!(t.instance, "ama-knuckle-1");
        assert!(t.not_swept.is_none(), "{t:?}");
        assert!(
            t.interferes.is_empty(),
            "at {} deg: {:?}",
            t.at,
            t.interferes
        );
    }
    let [c0, c1] = [&a.travel[0], &a.travel[1]].map(|t| t.carried.unwrap().centre);
    assert!((c1[0] + c0[0]).abs() < 1e-6, "{c0:?} {c1:?}");
    assert!((c1[1] - (200.0 - c0[1])).abs() < 1e-6, "{c0:?} {c1:?}");
    assert!((c1[2] - c0[2]).abs() < 1e-6, "{c0:?} {c1:?}");
}

/// The hinge pin held so it can be withdrawn (owner, 2026-11-17): in both
/// states no mate on it is pressed, its shank runs in the hull knuckle's bore
/// with clearance, and its head is down on the top leaf.
#[test]
fn the_hinge_pin_is_held_so_it_can_be_withdrawn() {
    for name in ["sailing", "folding"] {
        let a = state(joint(), name);
        let on_pin: Vec<_> = a
            .mates
            .iter()
            .filter(|m| m.ends.iter().any(|e| e.starts_with("hinge-pin-1")))
            .collect();
        assert_eq!(on_pin.len(), 3, "{name}: {on_pin:?}");
        for m in &on_pin {
            assert_ne!(m.mating, "journal-pressed-in-bore", "{name}: {m:?}");
        }
        let held = on_pin.iter().find(|m| m.name == "hinge-pin-in").unwrap();
        assert_eq!(held.mating, "journal-in-bore", "{name}: {held:?}");
        let fit = held.fit.as_deref().unwrap();
        assert!(fit.contains("clearance"), "{name}: {fit}");
        let head = on_pin.iter().find(|m| m.name == "hinge-pin-head").unwrap();
        assert_eq!(head.mating, "face-on-face", "{name}: {head:?}");
    }
}

/// The turn swept clear: the folding state built again from the same source
/// with its travel's ends stepped through the turn, each step's interference
/// read at both its ends; with the source's own 0 and 180, every 30 degrees.
#[test]
fn folding_the_turn_is_clear_every_30_degrees() {
    let source = std::fs::read_to_string(examples().join("proa/fold-joint.cad")).unwrap();
    assert!(source.contains(TRAVEL), "the folding state's travel");
    for (from, to) in [(30, 60), (90, 120), (150, 180)] {
        let d = PathBuf::from(format!("target/proa-fold/turn-{from}-{to}"));
        std::fs::create_dir_all(&d).unwrap();
        for e in std::fs::read_dir(examples().join("proa")).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "cad") {
                std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
            }
        }
        let stepped = source.replace(
            TRAVEL,
            &format!("ama-knuckle-1 place :travel {from} deg {to} deg"),
        );
        std::fs::write(d.join("fold-joint.cad"), stepped).unwrap();
        let o = build_file(&d.join("fold-joint.cad"), &d.join("out"));
        let a = state(&o, "folding");
        let ends: Vec<f64> = a.travel.iter().map(|t| t.at).collect();
        assert_eq!(ends, [f64::from(from), f64::from(to)]);
        for t in &a.travel {
            assert!(t.not_swept.is_none(), "{t:?}");
            assert!(
                t.interferes.is_empty(),
                "at {} deg: {:?}",
                t.at,
                t.interferes
            );
        }
    }
}
