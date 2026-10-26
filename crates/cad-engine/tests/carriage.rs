//! The carriage (T6.2), a sub-assembly in the lathe's frame: its parts each
//! its own file, built on the kernel, the volume the hand value in each
//! file's header, every interface resolved and of its kind, nothing Lost or
//! Ambiguous; then the sub-assembly mated, drawn and billed.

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

use cad_engine::api::{
    build::{Persistent, build_file, build_file_with},
    outcome::{Failure, Outcome, Status},
};
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// A part built on the kernel: Built, its volume `want`, its interfaces
/// `names` each resolved, nothing Lost or Ambiguous.
fn part(file: &str, want: f64, names: &[&str]) -> Outcome {
    let o = build_file(
        &examples().join(file),
        &Path::new("target/carriage-out").join(file.trim_end_matches(".cad")),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{file}: {:?} {:?}",
        o.failures(),
        o.problems()
    );
    let k = o.kernel().unwrap();
    assert!(
        (k.volume - want).abs() < 1e-3,
        "{file}: {} {want}",
        k.volume
    );
    let got: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(got, names, "{file}");
    assert!(
        o.interfaces().iter().all(|i| i.resolved),
        "{file}: {:?}",
        o.interfaces()
    );
    assert_eq!(
        (o.liveness().lost, o.liveness().ambiguous),
        (0, 0),
        "{file}"
    );
    o
}

/// The saddle: a shoe on the front way, a tongue against the front rail's
/// inner side, the bridge across the bed with the shop's dovetail through it,
/// and the half-nut's seat under it; its dovetail's left flank and floor
/// framed before the kernel speaks.
#[test]
fn the_saddle_rides_the_front_way_and_carries_the_dovetail_across_it() {
    // the dovetail where it cuts the bridge: 24 at its floor, 17 at the
    // bridge's top 7 above, through the bridge's 210
    let slot = (24.0 + 17.0) / 2.0 * 7.0 * 210.0;
    // and the half-nut's four tapped holes, Ø5 12 deep (T6.3)
    let tapped = 4.0 * std::f64::consts::PI * 2.5_f64.powi(2) * 12.0;
    let want = 72000.0 + 72000.0 + 504_000.0 + 16000.0 - slot - tapped;
    let o = part(
        "carriage-saddle.cad",
        want,
        &[
            "way-face",
            "tongue-side",
            "dovetail",
            "dovetail-floor",
            "nut-seat",
            "nut-bolts",
        ],
    );
    // the tongue 20 into the track, the bridge 10 in front of the bed and
    // to 200 across it, its top 30 above the way
    assert_eq!(o.kernel().unwrap().bbox, [120.0, 210.0, 50.0]);
    let kinds: Vec<&str> = o.interfaces().iter().map(|i| i.kind).collect();
    assert_eq!(
        kinds,
        ["face", "face", "face", "face", "face", "bolt-pattern"]
    );
}

/// The cross-slide: the dovetail's counterpart under it, its left flank and
/// its foot framed before the kernel speaks; the T-slot along its top, and in
/// it the T-nut, clamped, tapped for the tool post's two bolts.
#[test]
fn the_cross_slide_rides_the_dovetail_and_carries_the_t_slot() {
    let shoulders = 2.0 * (18.0 + 22.0) / 2.0 * 8.0 * 120.0;
    let slot = 12.0 * 100.0 * 8.0 + 22.0 * 100.0 * 6.0;
    let nut = 20.0 * 40.0 * 5.0 - 2.0 * std::f64::consts::PI * 4.25_f64.powi(2) * 4.0;
    let want = 60.0 * 120.0 * 28.0 - shoulders - slot + nut;
    let o = part(
        "carriage-cross-slide.cad",
        want,
        &["dovetail", "dovetail-flat", "t-slot", "top"],
    );
    assert_eq!(o.kernel().unwrap().bbox, [60.0, 120.0, 28.0]);
    let kinds: Vec<&str> = o.interfaces().iter().map(|i| i.kind).collect();
    assert_eq!(kinds, ["face", "face", "bolt-circle", "face"]);
}

/// The tool post: a block on the cross-slide's top, its two bolts' holes on
/// the T-nut's, a step at its front whose floor is the tool's seat, 118 up,
/// so a 12 mm tool's top is at the centre's height, 130 above the way.
#[test]
fn the_tool_post_seats_its_tool_on_centre() {
    let pi = std::f64::consts::PI;
    let want = 40.0 * 60.0 * 90.0
        - 40.0 * 20.0 * 23.0
        - 2.0 * pi * 5.5_f64.powi(2) * 90.0
        - 2.0 * pi * 3.4_f64.powi(2) * 15.0;
    let o = part(
        "carriage-tool-post.cad",
        want,
        &["foot", "t-bolt", "tool-seat"],
    );
    assert_eq!(o.kernel().unwrap().bbox, [40.0, 60.0, 90.0]);
    let kinds: Vec<&str> = o.interfaces().iter().map(|i| i.kind).collect();
    assert_eq!(kinds, ["face", "bolt-circle", "face"]);
}

fn assembled(out: &str) -> Outcome {
    let o = build_file(
        &examples().join("carriage.cad"),
        &Path::new("target/carriage-out").join(out),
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

/// The saddle grounded, the cross-slide on the dovetail (the flat and a
/// flank: prismatic, row (i)), the tool post clamped on the T-slot (a face
/// and a bolt layout: fixed): mobility 1, `cross-slide-1 along y`, the
/// carriage's real freedom inside it and only that (standing ruling 4);
/// every mate solved, nothing interfering, each part where it is drawn.
#[test]
fn the_carriage_leaves_the_cross_slide_only_its_travel() {
    let o = assembled("mobility");
    let a = o.assembly().unwrap();
    assert_eq!(a.instances, 3);
    let free: Vec<(&str, u32, Vec<&str>)> = a
        .dof
        .each
        .iter()
        .filter(|i| i.dof > 0)
        .map(|i| {
            (
                i.name.as_str(),
                i.dof,
                i.freedoms.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(free, [("cross-slide-1", 1, vec!["along y"])]);
    assert_eq!(a.dof.mobility, 1, "{:?}", a.dof);
    assert!(a.mates.iter().all(|m| m.state == "solved"), "{:?}", a.mates);
    let joint = |m: &str| a.mates.iter().find(|x| x.name == m).unwrap().mating;
    assert_eq!(joint("on-the-flank"), "face-on-face");
    assert_eq!(joint("post-bolted"), "bolt-circle-on-bolt-circle");
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    for i in o.instances() {
        assert_eq!(i.placement.at(), [0.0, 0.0, 0.0], "{}", i.name);
    }
    let names: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "saddle",
            "tongue-side",
            "nut-seat",
            "nut-bolts",
            "tool-seat"
        ]
    );
}

/// The bill: three parts; a balloon on each; the section across the
/// dovetail; the slide's height and the tool's seat, read back; DXF.
#[test]
fn the_carriage_is_billed_ballooned_sectioned_and_dimensioned() {
    let o = assembled("drawn");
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
            ("carriage-saddle", 1),
            ("carriage-cross-slide", 1),
            ("carriage-tool-post", 1)
        ]
    );
    assert_eq!(a.balloons.len(), 3, "{:?}", a.balloons);
    for (name, v) in [("slide-height", 28.0), ("seat-height", 118.0)] {
        let d = o.dimensions().iter().find(|d| d.name == name).unwrap();
        assert_eq!((d.predicted, d.measured), (Some(v), Some(v)), "{d:?}");
    }
    // the dovetail's angle (T6.6): its floor to its flank, rising 8 over 4,
    // predicted from the two faces as the view draws them and read back
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "dovetail-angle")
        .unwrap();
    let flank = 8f64.atan2(4.0).to_degrees();
    let near = |v: Option<f64>, tol: f64| v.is_some_and(|v| (v - flank).abs() <= tol);
    assert!(near(d.predicted, 1e-9) && near(d.measured, 1e-6), "{d:?}");
    assert!(Path::new("target/carriage-out/drawn/carriage.dxf").is_file());
    let doc = common::normalised(Path::new("target/carriage-out/drawn/Assembly.FCStd"));
    assert!(
        doc.get("Document.xml").is_some_and(
            |x| x.contains(r#"type="TechDraw::DrawViewSection" name="dovetail_section""#)
        ),
        "{:?}",
        doc.keys()
    );
}

/// The cross-slide's place by hand is its nominal along the dovetail (40
/// back: kept, the mates met there); set 5 along the bed, off the flank, it
/// is refused (C0086), never moved onto it.
#[test]
fn the_cross_slide_is_placed_along_its_travel_and_refused_off_it() {
    let src = std::fs::read_to_string(examples().join("carriage.cad")).unwrap();
    let after = src
        .lines()
        .find(|l| l.starts_with("carriage-tool-post instance :as tool-post-1"))
        .unwrap();
    let with = |place: &str| src.replacen(after, &format!("{after}\n{place}"), 1);
    let o = in_project("back-40", &with("cross-slide-1 place :at 0 mm 40 mm 0 mm"));
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    assert_eq!(at("cross-slide-1").placement.at(), [0.0, 40.0, 0.0]);
    let o = in_project("along-5", &with("cross-slide-1 place :at 5 mm 0 mm 0 mm"));
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(problems[0].kind.code(), "C0086", "{problems:?}");
    assert!(
        problems[0].kind.message().contains("`cross-slide-1`"),
        "{problems:?}"
    );
}

/// The carriage built from `src` in a scratch copy of the examples.
fn in_project(name: &str, src: &str) -> Outcome {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(examples()).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    std::fs::write(dir.join("carriage.cad"), src).unwrap();
    build_file_with(
        &dir.join("carriage.cad"),
        &Persistent::new(),
        &dir.join("out"),
    )
}
