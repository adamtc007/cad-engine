//! T8.10 entry (cad-core-044): what today's facts already hold for the six
//! kinds of statement a brief would make (the receipt's question 2), read from
//! the proa's platform (`examples/proa/platform.cad`) and its fold joint
//! (`examples/proa/fold-joint.cad`) as they build today. Nothing here is a
//! requirement: each test is the figure or the absence the board's facts give
//! now, so each turns red when an item changes what the board holds, and that
//! item rewrites it. The records are destructured whole, so a field added to
//! them breaks this file at compile time, on purpose.
//!
//! Ignored: an entry builds nothing for keeps (run with `--ignored`).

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
    outcome::{AssemblyFacts, InstanceFacts, Outcome, TravelFacts},
};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn platform() -> &'static Outcome {
    static BUILT: OnceLock<Outcome> = OnceLock::new();
    BUILT.get_or_init(|| {
        build_file(
            &examples().join("proa/platform.cad"),
            Path::new("target/brief-entry/platform"),
        )
    })
}

fn joint() -> &'static Outcome {
    static BUILT: OnceLock<Outcome> = OnceLock::new();
    BUILT.get_or_init(|| {
        build_file(
            &examples().join("proa/fold-joint.cad"),
            Path::new("target/brief-entry/joint"),
        )
    })
}

fn state<'a>(o: &'a Outcome, name: &str) -> &'a Outcome {
    &o.variants().iter().find(|(n, _)| n == name).unwrap().1
}

fn assembly(v: &Outcome) -> &AssemblyFacts {
    v.assembly().unwrap()
}

/// The whole's extent along an axis (0 x, 1 y, 2 z): every instance's box.
fn extent(v: &Outcome, axis: usize) -> f64 {
    let lo = v
        .instances()
        .iter()
        .map(|i| i.bbox.unwrap().min[axis])
        .fold(f64::INFINITY, f64::min);
    let hi = v
        .instances()
        .iter()
        .map(|i| i.bbox.unwrap().max[axis])
        .fold(f64::NEG_INFINITY, f64::max);
    hi - lo
}

fn near(a: f64, b: f64, why: &str) {
    assert!((a - b).abs() < 1e-3, "{why}: {a} against {b}");
}

// ---- a. a limit on a measured size in a state

/// Held today: every instance's box in the assembly's frame, a placeholder's
/// its envelope, in each state. The whole's extent is a fold over them; which
/// axis is "width" is the frame's convention (x along, y across, z up), not a
/// fact the board holds.
#[test]
#[ignore = "T8.10 entry fixture: today's facts, not a requirement"]
fn a_the_whole_s_extent_in_each_state_is_a_fold_over_the_instances_boxes() {
    let o = platform();
    let mut read = Vec::new();
    for name in ["sailing", "folding", "folded"] {
        let v = state(o, name);
        assert!(v.instances().iter().all(|i| i.bbox.is_some()), "{name}");
        read.push((name, extent(v, 0), extent(v, 1)));
    }
    println!("{read:?}");
    // length overall, every state: the hull body's envelope, 8000
    for (name, length, _) in &read {
        near(*length, 8000.0, name);
    }
    // overall width: sailing 5774 (the lee pod included), folded 2550
    near(read[0].2, 5774.0, "sailing");
    near(read[2].2, 2550.0, "folded");
}

/// Held today: no place for an interface on an instance. The brief's "the
/// hull body's lee side" is a face the placeholder exposes (`hull-1.lee-side`)
/// and has no site (cad-core-042, 1e); the instance's facts carry its box and
/// nothing of its interfaces. The box side stands in for it only by the
/// frame's convention: 4974 from the hull's least y to the ama's greatest.
#[test]
#[ignore = "T8.10 entry fixture: today's facts, not a requirement"]
fn a_the_hull_s_lee_side_is_read_only_as_its_box_side() {
    let v = state(platform(), "sailing");
    let find = |n: &str| v.instances().iter().find(|i| i.name == n).unwrap();
    let InstanceFacts {
        name: _,
        part: _,
        tbd,
        placement: _,
        state: _,
        bbox,
        volume: _,
        mass,
    } = find("hull-1");
    assert!(*tbd && mass.is_none());
    let hull = bbox.unwrap();
    let ama = find("ama-1").bbox.unwrap();
    near(ama.max[1] - hull.min[1], 4974.0, "the box sides apart");
    assert!(
        assembly(v).frames.is_empty(),
        "no interface placed as a frame"
    );
}

// ---- b. two named bodies do not move on each other in a state

/// Held today, between made bodies: the nested freedom report names the body,
/// the body it moves against nearer the ground (`None`: the ground itself),
/// and the freedoms left by name; a pair not on one branch of the tree is
/// not a line of it.
/// Across a placeholder it is pending, and in a loop it counts the tree.
#[test]
#[ignore = "T8.10 entry fixture: today's facts, not a requirement"]
fn b_the_freedom_report_names_a_body_against_its_parent_and_pends_on_a_placeholder() {
    let a = assembly(state(joint(), "sailing"));
    let knuckle = a
        .dof
        .nested
        .iter()
        .find(|l| l.body == "ama-knuckle-1")
        .unwrap();
    println!("{knuckle:?}");
    assert_eq!(knuckle.dof, 0);
    assert_eq!(knuckle.freedoms, ["about z, locked at 0 deg"]);
    // against the ground (`None`), the body hull-knuckle-1 is grounded in: the
    // report names the other body only where it is not the ground
    assert_eq!(knuckle.against, None);
    // the platform: the ama against the hull is through the tbd halves
    let p = assembly(state(platform(), "sailing"));
    let ama = p.dof.each.iter().find(|i| i.name == "ama-1").unwrap();
    assert!(ama.pending, "{ama:?}");
}

// ---- c. one body turns on another about an axis through a stated range

/// Held today: the freedom by name ("about z", in the parent's frame, not
/// a located line that could be compared with a named axis), and the travel's
/// two ends as written.
#[test]
#[ignore = "T8.10 entry fixture: today's facts, not a requirement"]
fn c_a_turn_is_held_as_a_named_freedom_and_its_travel_s_two_ends() {
    let a = assembly(state(joint(), "folding"));
    let knuckle = a
        .dof
        .nested
        .iter()
        .find(|l| l.body == "ama-knuckle-1")
        .unwrap();
    assert_eq!(knuckle.freedoms, ["about z"]);
    assert_eq!(knuckle.against, None, "the ground: hull-knuckle-1's body");
    let ends: Vec<(f64, &str)> = a.travel.iter().map(|t| (t.at, t.unit.as_str())).collect();
    assert_eq!(ends, [(0.0, "deg"), (180.0, "deg")]);
}

// ---- d. a distance at the end of a travel that should meet a target

/// Held today at a travel's end: what interferes, the carried mass's centre,
/// the support margin and the dog rings engaged. No instance's box or place:
/// a distance between two named bodies at the end cannot be read.
#[test]
#[ignore = "T8.10 entry fixture: today's facts, not a requirement"]
fn d_at_a_travel_s_end_only_the_carried_centre_is_located() {
    let a = assembly(state(joint(), "folding"));
    let TravelFacts {
        instance,
        at,
        unit: _,
        interferes,
        not_swept,
        carried,
        carried_massless: _,
        support_margin: _,
        support: _,
        engaged,
    } = &a.travel[1];
    assert_eq!((instance.as_str(), *at), ("ama-knuckle-1", 180.0));
    assert!(interferes.is_empty() && not_swept.is_none() && engaged.is_empty());
    println!("{carried:?}");
    assert!(
        carried.is_some(),
        "the carried centre, the one located fact"
    );
}

// ---- e. nothing clashes through a motion, read at stations

/// Held today: interference at rest in each state and at a travel's two ends;
/// no station between them (the tests step the source and rebuild). The
/// platform's fold is no travel at all: three states placed by hand.
#[test]
#[ignore = "T8.10 entry fixture: today's facts, not a requirement"]
fn e_clash_is_read_at_rest_and_at_a_travel_s_two_ends_only() {
    let a = assembly(state(joint(), "folding"));
    assert_eq!(a.travel.len(), 2);
    assert!(a.interference.iter().all(|i| !i.interferes));
    let p = assembly(state(platform(), "folding"));
    assert!(p.travel.is_empty(), "{:?}", p.travel);
    let envelopes = p.interference.iter().filter(|i| i.envelope).count();
    println!("platform folding: {envelopes} pairs read against an envelope");
    assert!(envelopes > 0);
}

// ---- f. a requirement the engine cannot test: nothing to read (no word, no
// record); the receipt says so, and there is no test for an absence of source.
