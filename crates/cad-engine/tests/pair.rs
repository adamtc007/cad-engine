//! The pair (T4.2 step 5): examples/spindle.cad, a turned spindle of 150
//! faces and more with every journal and shoulder exposed, its two journals
//! of one size told apart by the elements they were swept from;
//! examples/bearing-shell.cad, the five-lobe shell whose bore is one
//! interface; examples/spindle-in-shell.cad, journal-1 running in the bore
//! with shoulder-1 on the shell's end, a revolute; and each one's drawing,
//! every dimension the board predicts read back the same.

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

use cad_board::api::{assembly::InterfaceId, core::Ops, select::Resolution, shape::Surface};
use cad_engine::api::{
    build::{Persistent, build_file_with},
    outcome::{Outcome, Status},
};
use std::path::Path;

fn built(file: &str) -> Outcome {
    let o = build_file_with(
        &Path::new("../../examples").join(file),
        &Persistent::new(),
        &Path::new("target/pair-out").join(file.trim_end_matches(".cad")),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{file}: {:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert!(o.problems().is_empty(), "{file}: {:?}", o.problems());
    o
}

/// Every dimension on the drawing: predicted, drawn, and read back as predicted.
fn drawn_as_predicted(o: &Outcome, count: usize) {
    let dims = o.dimensions();
    assert_eq!(dims.len(), count, "{dims:?}");
    for d in dims {
        let (p, m) = (d.predicted.unwrap(), d.measured.unwrap());
        assert!(
            (p - m).abs() < 1e-6,
            "{}: {p} predicted, {m} read back",
            d.name
        );
        assert!(d.text.is_some(), "{} not drawn", d.name);
    }
}

#[test]
fn the_spindle_is_its_elements_with_every_journal_and_shoulder_exposed() {
    let o = built("spindle.cad");
    let tip = o.features().last().unwrap();
    assert!(tip.facts.euler.faces >= 150, "{:?}", tip.facts.euler);
    // the revolve predicted, the kernel agreeing: 16 elements off the axis
    let spindle = o.features().iter().find(|f| f.label == "spindle").unwrap();
    assert_eq!(spindle.facts.euler.faces, 17);
    // every journal and every shoulder exposed and resolved at the finished
    // piece, its axis (T6.1, for the tailstock's centre) and its keyway's
    // floor, side and end (T6.4, for the drive's key)
    assert_eq!(o.interfaces().len(), 16);
    for i in o.interfaces() {
        assert!(i.resolved, "{}: {}", i.name, i.resolution);
    }
    // the two journals: one cylinder, two faces, each by its own element
    let b = o.board();
    let face = |name: &str| {
        let id = b
            .iter::<InterfaceId>()
            .into_iter()
            .find(|i| b.get(*i).is_some_and(|f| f.name() == name))
            .unwrap();
        match b.resolution(id) {
            Some(Resolution::Resolved(set)) => set.faces()[0].clone(),
            other => panic!("{name}: {other:?}"),
        }
    };
    let (one, two) = (face("bearing-1"), face("bearing-2"));
    assert_ne!(one.name, two.name);
    let (
        Surface::Cylinder {
            radius: r1,
            axis: a1,
            ..
        },
        Surface::Cylinder {
            radius: r2,
            axis: a2,
            ..
        },
    ) = (one.surface, two.surface)
    else {
        panic!("{one:?} {two:?}");
    };
    assert!((r1 - r2).abs() < 1e-9 && (a1[0].abs() - a2[0].abs()).abs() < 1e-9);
    // told apart by provenance, not position: each is the face its own
    // element swept, journal-1 nearer the tail, journal-2 nearer the nose
    assert!(
        one.centre[0] < 100.0 && two.centre[0] > 200.0,
        "{one:?} {two:?}"
    );
    // six as before, and the body's length and the overall length in the section (T4.5)
    drawn_as_predicted(&o, 8);
}

#[test]
fn the_shell_offers_its_five_lobes_as_one_bore() {
    let o = built("bearing-shell.cad");
    let bearing = o.interfaces().iter().find(|i| i.name == "bearing").unwrap();
    assert!(bearing.resolved, "{bearing:?}");
    assert_eq!(bearing.resolution.matches("Face").count(), 5);
    assert_eq!(bearing.nominal, Some(40.0));
    drawn_as_predicted(&o, 2);
}

/// The journal in the bore and the shoulder on the end face: a revolute,
/// five freedoms removed, the spindle free only to turn, the H7/g6 a
/// clearance fit, and nothing of one in the other.
#[test]
fn the_spindle_runs_in_the_shell_free_only_to_turn() {
    let o = built("spindle-in-shell.cad");
    let a = o.assembly().unwrap();
    assert_eq!(
        a.mates
            .iter()
            .map(|m| (m.name.as_str(), m.state))
            .collect::<Vec<_>>(),
        [("running", "solved"), ("seated", "solved")]
    );
    assert_eq!((a.dof.removed, a.dof.mobility), (5, 1), "{:?}", a.dof);
    let spindle = a.dof.each.iter().find(|i| i.name == "spindle-1").unwrap();
    // named in the frame's axes, its axis along z (cad-core-012 ruling 2)
    assert_eq!(spindle.freedoms, ["about z"]);
    assert!(
        a.mates[0]
            .fit
            .as_deref()
            .is_some_and(|f| f.contains("H7/g6") && f.contains("clearance")),
        "{:?}",
        a.mates[0].fit
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    assert_eq!(a.balloons.len(), 2);
}
