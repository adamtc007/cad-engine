//! The proa's beam socket (T8.5, cad-core-039; EOP-VS-PROA-001 4.2, "The beam
//! socket"): a round tapered seat lined with polyurethane, the beam end's
//! plug in the liner, and a vertical draw bolt on the taper's axis that pulls
//! the plug down, in two states of one design (`examples/proa/socket.cad`).
//! Seated, the bolt tight: the plug neither lifts nor moves sideways; its
//! turn about the axis is what a round taper leaves (the brief's crossed
//! stays hold it, not the socket). Lifted, the bolt eased: the plug stands
//! the lift higher and turns about the vertical axis through 90 degrees,
//! swept clear. The board reads interference at a travel's two ends; the
//! turn between them is read by building the same source with its travel's
//! ends stepped through it.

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

/// The travel line the lifted state is written with.
const TRAVEL: &str = "plug-1 place :travel 0 deg 90 deg";

/// The lift (socket-sizes.cad `lift`): how far the eased bolt lets the plug rise.
const LIFT: f64 = 10.0;

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// The socket, built once for the file's tests.
fn socket() -> &'static Outcome {
    static BUILT: OnceLock<Outcome> = OnceLock::new();
    BUILT.get_or_init(|| {
        build_file(
            &examples().join("proa/socket.cad"),
            Path::new("target/proa-socket/socket"),
        )
    })
}

/// A state of the socket: built, every mate met, nothing interfering at rest.
fn state<'a>(o: &'a Outcome, name: &str) -> &'a Outcome {
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["seated", "lifted"], "the socket's states");
    let (_, v) = o.variants().iter().find(|(n, _)| n == name).unwrap();
    // the pod and the beam half are tbd: the state is partial, never failed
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
    v
}

/// Each body that moves, with its freedoms and how many it has.
fn moving(a: &AssemblyFacts) -> Vec<(String, Vec<String>, u32)> {
    a.dof
        .nested
        .iter()
        .map(|l| (l.body.clone(), l.freedoms.clone(), l.dof))
        .collect()
}

/// Where an instance's centre of mass stands in a state.
fn centre(v: &Outcome, instance: &str) -> [f64; 3] {
    let i = v.instances().iter().find(|i| i.name == instance).unwrap();
    i.mass.unwrap().centre
}

/// Seated, the bolt tight: the plug's cone in the liner's is taper in taper,
/// and the tight bolt is one piece with the seat; the plug has no freedom
/// along the axis or across it. What the board reports is the one turn a
/// round taper cannot stop: the plug about z. Nothing else moves.
#[test]
#[ignore = "red until step 3 (cad-core-039): examples/proa/socket.cad is not drawn yet"]
fn seated_the_plug_neither_lifts_nor_moves_sideways() {
    let v = state(socket(), "seated");
    let a = v.assembly().unwrap();
    assert_eq!(
        moving(a),
        [("plug-1".to_owned(), vec!["about z".to_owned()], 1)]
    );
    assert_eq!(a.dof.mobility, 1);
    for i in &a.dof.each {
        if i.name != "plug-1" {
            assert_eq!(i.dof, 0, "{i:?}");
        }
    }
    let seated = a.mates.iter().find(|m| m.name == "plug-seated").unwrap();
    assert_eq!(seated.mating, "taper-in-taper", "{seated:?}");
    assert_eq!(seated.state, "solved", "{seated:?}");
    let tight = a.mates.iter().find(|m| m.name == "bolt-tight").unwrap();
    assert_eq!(tight.mating, "journal-pressed-in-bore", "{tight:?}");
    let head = a.mates.iter().find(|m| m.name == "bolt-on-plug").unwrap();
    assert_eq!(head.state, "consistent", "{head:?}");
    assert!(a.travel.is_empty(), "{:?}", a.travel);
    let c = centre(v, "plug-1");
    assert!(c[0].abs() < 1e-6 && c[1].abs() < 1e-6, "on the axis: {c:?}");
}

/// Lifted, the bolt eased: the bolt runs in its thread (the helical row) and
/// the plug turns on it, about z, travelling 0 to 90 degrees, clear at both
/// ends; the plug and the bolt stand the lift higher than seated, on the axis.
#[test]
#[ignore = "red until step 3 (cad-core-039): examples/proa/socket.cad is not drawn yet"]
fn lifted_the_plug_rises_by_the_lift_and_turns_90_degrees() {
    let v = state(socket(), "lifted");
    let a = v.assembly().unwrap();
    assert_eq!(
        moving(a),
        [
            (
                "draw-bolt-1".to_owned(),
                vec!["along z by 2 mm per turn about z".to_owned()],
                1
            ),
            ("plug-1".to_owned(), vec!["about z".to_owned()], 1),
        ]
    );
    assert_eq!(a.dof.mobility, 2);
    assert!(a.mates.iter().all(|m| m.name != "plug-seated"));
    let ends: Vec<(f64, &str)> = a.travel.iter().map(|t| (t.at, t.unit.as_str())).collect();
    assert_eq!(ends, [(0.0, "deg"), (90.0, "deg")]);
    for t in &a.travel {
        assert_eq!(t.instance, "plug-1");
        assert!(t.not_swept.is_none(), "{t:?}");
        assert!(
            t.interferes.is_empty(),
            "at {} deg: {:?}",
            t.at,
            t.interferes
        );
    }
    let seated = state(socket(), "seated");
    for body in ["plug-1", "draw-bolt-1"] {
        let (s, l) = (centre(seated, body), centre(v, body));
        assert!((l[0] - s[0]).abs() < 1e-6, "{body}: {s:?} {l:?}");
        assert!((l[1] - s[1]).abs() < 1e-6, "{body}: {s:?} {l:?}");
        assert!((l[2] - s[2] - LIFT).abs() < 1e-6, "{body}: {s:?} {l:?}");
    }
}

/// The turn swept clear: the lifted state built again from the same source
/// with its travel's ends stepped through the turn; with the source's own 0
/// and 90, every 30 degrees.
#[test]
#[ignore = "red until step 3 (cad-core-039): examples/proa/socket.cad is not drawn yet"]
fn lifted_the_turn_is_clear_every_30_degrees() {
    let source = std::fs::read_to_string(examples().join("proa/socket.cad")).unwrap();
    assert!(source.contains(TRAVEL), "the lifted state's travel");
    let d = PathBuf::from("target/proa-socket/turn-30-60");
    std::fs::create_dir_all(&d).unwrap();
    for e in std::fs::read_dir(examples().join("proa")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad") {
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
    }
    let stepped = source.replace(TRAVEL, "plug-1 place :travel 30 deg 60 deg");
    std::fs::write(d.join("socket.cad"), stepped).unwrap();
    let o = build_file(&d.join("socket.cad"), &d.join("out"));
    let a = state(&o, "lifted").assembly().unwrap();
    let ends: Vec<f64> = a.travel.iter().map(|t| t.at).collect();
    assert_eq!(ends, [30.0, 60.0]);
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
