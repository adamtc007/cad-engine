//! The headstock laid out for the lathe (T4.5 step 4), examples/headstock.cad:
//! the housing grounded; a five-lobe shell seated and bolted in each end of
//! its bore (fixed); the spindle running in the drive-end shell (revolute);
//! a cap bolted over each end (fixed). Mobility 1: the spindle turns. The
//! spindle's second journal in the nose-end shell would close a loop, which
//! the solver does not place: refused when it is written (Law 8), and the
//! layout puts the journal in that shell's bore regardless, which the
//! interference check confirms.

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

use cad_engine::api::{Failure, Outcome, Status, build_file};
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
    assert_eq!(spindle.freedoms, ["about the axis"]);
    assert!(a.mates.iter().all(|m| m.state == "solved"), "{:?}", a.mates);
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
/// the housing: refused when it is written, the loop named (Law 8).
#[test]
fn the_second_bearing_is_a_closed_loop_the_solver_refuses() {
    let src = std::fs::read_to_string(examples().join("headstock.cad")).unwrap();
    let looped = src.replace(
        "spindle-1.seat-1 shell-1.end-face mate :as located",
        "spindle-1.seat-1 shell-1.end-face mate :as located\nspindle-1.bearing-2 shell-2.bearing mate :as running-2",
    );
    assert_ne!(looped, src);
    let dir = project("headstock-loop", &looped);
    let o = build_file(&dir.join("headstock.cad"), &dir.join("out"));
    assert_eq!(o.status(), Status::Failed);
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    let m = problems[0].kind.message();
    assert!(
        m.contains("closed loops") && m.contains("`spindle-1` and `shell-2` are joined already"),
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
    assert_eq!(a.balloons.len(), 6, "{:?}", a.balloons);
    for (name, v) in [("housing-length", 220.0), ("centre-height", 110.0)] {
        let d = o.dimensions().iter().find(|d| d.name == name).unwrap();
        assert_eq!((d.predicted, d.measured), (Some(v), Some(v)), "{d:?}");
    }
    assert!(Path::new("target/headstock-layout-out/drawn/headstock.dxf").is_file());
    // what it stands on the bed by, exposed outward as the housing has them
    let names: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["base", "feet", "drive-end"]);
}
