//! The headstock laid out for the lathe (T4.5 step 4), examples/headstock.cad:
//! the housing grounded; a five-lobe shell seated and bolted in each end of
//! its bore (fixed); the spindle running in the drive-end shell (revolute);
//! a cap bolted over each end (fixed). Mobility 1: the spindle turns. The
//! spindle's second journal in the nose-end shell closes a loop: the tree
//! places the spindle from the drive-end shell and the second bearing is
//! verified against that placement, consistent, never used to place
//! (cad-core-005 ruling 3); the interference check agrees.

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

use cad_engine::api::{
    build::build_file,
    outcome::{Failure, Outcome, Status},
};
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// The headstock's files, copied into a scratch project, `headstock` its
/// own source.
fn project(name: &str, headstock: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in [
        "shop.cad",
        "headstock-housing.cad",
        "bearing-shell.cad",
        "spindle.cad",
        "drive-cap.cad",
        "nose-cap.cad",
    ] {
        std::fs::copy(examples().join(f), dir.join(f)).unwrap();
    }
    std::fs::write(dir.join("headstock.cad"), headstock).unwrap();
    dir
}

fn built(out: &str) -> Outcome {
    let o = build_file(
        &examples().join("headstock.cad"),
        &Path::new("target/headstock-layout-out").join(out),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

#[test]
fn the_headstock_leaves_the_spindle_free_only_to_turn() {
    let o = built("mobility");
    let a = o.assembly().unwrap();
    assert_eq!(a.instances, 6);
    assert_eq!(a.dof.mobility, 1, "{:?}", a.dof);
    let free: Vec<(&str, u32)> = a
        .dof
        .each
        .iter()
        .filter(|i| i.dof > 0)
        .map(|i| (i.name.as_str(), i.dof))
        .collect();
    assert_eq!(free, [("spindle-1", 1)]);
    let spindle = a.dof.each.iter().find(|i| i.name == "spindle-1").unwrap();
    // named in the frame's axes, its axis along x (cad-core-012 ruling 2)
    assert_eq!(spindle.freedoms, ["about x"]);
    // every mate solved, but the second bearing: verified, consistent
    let states: Vec<(&str, &str)> = a
        .mates
        .iter()
        .filter(|m| m.state != "solved")
        .map(|m| (m.name.as_str(), m.state))
        .collect();
    assert_eq!(states, [("running-2", "consistent")], "{:?}", a.mates);
    // the joints: each shell and each cap fixed, the spindle revolute
    let joint = |m: &str| a.mates.iter().find(|x| x.name == m).unwrap().mating;
    assert_eq!(joint("running"), "journal-in-bore");
    assert_eq!(joint("shell-2-bolted"), "bolt-circle-on-bolt-circle");
    // nothing interferes with anything: touching is not interfering
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    // the spindle on the bore's axis, its drive end 58 out of the housing,
    // its second journal (218 to 258 along it) in the nose-end shell (160 to 200)
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    let s = at("spindle-1");
    assert_eq!(s.placement.at(), [-58.0, 80.0, 110.0]);
    let shell = at("shell-2").bbox.unwrap();
    assert!(
        (shell.min[0] - (218.0 - 58.0)).abs() < 1e-6
            && (shell.max[0] - (258.0 - 58.0)).abs() < 1e-6,
        "{shell:?}"
    );
    let pair = a
        .interference
        .iter()
        .find(|i| i.a == "shell-2" && i.b == "spindle-1")
        .unwrap();
    assert_eq!(pair.volume, Some(0.0), "{pair:?}");
}

/// The second journal mated into the nose-end shell closes a loop through
/// the housing: made, and verified where the tree placed the spindle, never
/// placed by (cad-core-005 ruling 3); the mobility is the tree's. Red: a mate
/// closing a loop that the tree's placement does not meet (the spindle's
/// nose-side seat against the nose cap's, 60 apart) is refused, C0070.
#[test]
fn the_second_bearing_closes_a_loop_and_is_verified_not_placed_by() {
    let src = std::fs::read_to_string(examples().join("headstock.cad")).unwrap();
    assert!(src.contains("spindle-1.bearing-2 shell-2.bearing mate :as running-2"));
    let o = built("verified");
    let a = o.assembly().unwrap();
    let running = a.mates.iter().find(|m| m.name == "running-2").unwrap();
    assert_eq!(
        (running.mating, running.state),
        ("journal-in-bore", "consistent")
    );
    // never counted: the ledger is the tree's, unchanged by it
    let after: Vec<(&str, i64)> = a.dof.after.iter().map(|(m, n)| (m.as_str(), *n)).collect();
    assert!(
        after.contains(&("located", 13)) && after.contains(&("running-2", 13)),
        "{after:?}"
    );
    assert_eq!(a.dof.mobility, 1);
    let wrong = src.replace(
        "spindle-1.bearing-2 shell-2.bearing mate :as running-2",
        "spindle-1.bearing-2 shell-2.bearing mate :as running-2\nspindle-1.seat-2 cap-2.seat mate :as against-the-cap",
    );
    assert_ne!(wrong, src);
    let dir = project("headstock-loop", &wrong);
    let o = build_file(&dir.join("headstock.cad"), &dir.join("out"));
    assert_eq!(o.status(), Status::Failed);
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(problems[0].kind.code(), "C0070");
    let m = problems[0].kind.message();
    assert!(
        m.contains("mate `against-the-cap`") && m.contains("the two faces are 60.000 mm apart"),
        "{m}"
    );
}

/// The bill: five parts, the shell twice; a balloon on each of the six
/// instances; the housing's length and the centre height, read back; DXF.
#[test]
fn the_headstock_is_billed_ballooned_and_dimensioned() {
    let o = built("drawn");
    let a = o.assembly().unwrap();
    let bill: Vec<(&str, u32)> = a
        .bom
        .as_ref()
        .unwrap()
        .iter()
        .map(|i| (i.part.as_str(), i.count))
        .collect();
    assert_eq!(
        bill,
        [
            ("housing", 1),
            ("lobed-shell", 2),
            ("lathe-spindle", 1),
            ("drive-cap", 1),
            ("nose-cap", 1)
        ]
    );
    // a balloon on each instance: the shells, inside the housing, show no
    // edge in the group's views (cad-core-006 ruling 3) and are ballooned in
    // the section through the spindle's axis (cad-core-007 ruling 3)
    assert_eq!(a.balloons.len(), 6, "{:?}", a.balloons);
    assert!(
        a.balloons
            .iter()
            .filter(|b| b.instance.starts_with("shell"))
            .all(|b| b.view == "bearing-section" && b.edge.is_some()),
        "{:?}",
        a.balloons
    );
    for (name, v) in [("housing-length", 220.0), ("centre-height", 110.0)] {
        let d = o.dimensions().iter().find(|d| d.name == name).unwrap();
        assert_eq!((d.predicted, d.measured), (Some(v), Some(v)), "{d:?}");
    }
    assert!(Path::new("target/headstock-layout-out/drawn/headstock.dxf").is_file());
    // what it stands on the bed by, exposed outward as the housing has them,
    // and the spindle's keyway, where the drive's key seats (T6.4), and the
    // step its pulley is home on (T6.6)
    let names: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "base",
            "feet",
            "drive-end",
            "drive-step",
            "spindle-axis",
            "key-floor",
            "key-side",
            "key-end"
        ]
    );
}
