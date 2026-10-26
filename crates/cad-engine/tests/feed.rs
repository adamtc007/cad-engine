//! The feed (T6.3): the leadscrew, its two bearing blocks and the half-nut,
//! each its own file, built on the kernel; and before them the helical row
//! on two small parts, a threaded rod and a nut, built and mated.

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

use cad_board::api::assembly::InterfaceId;
use cad_board::api::core::{Ops, Phase};
use cad_engine::api::{
    build::build_file,
    outcome::{Outcome, Status},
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
        &Path::new("target/feed-out").join(file.trim_end_matches(".cad")),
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

/// Each interface's thread, by name, as the build's facts carry it (T6.5,
/// cad-core-014 ruling 5), and as the part offers it on its board: one.
fn threads(o: &Outcome) -> Vec<(String, Option<String>)> {
    let b = o.board();
    let offered: Vec<(String, Option<String>)> = b
        .iter::<InterfaceId>()
        .into_iter()
        .filter_map(|id| b.get(id))
        .map(|i| {
            let offer = i.offer();
            (offer.name, offer.thread.map(|t| t.designation()))
        })
        .collect();
    let facts: Vec<(String, Option<String>)> = o
        .interfaces()
        .iter()
        .map(|i| (i.name.clone(), i.thread.clone()))
        .collect();
    assert_eq!(facts, offered);
    facts
}

/// `files` written to a scratch directory of their own, and `top` built.
fn scratch(name: &str, files: &[(&str, &str)], top: &str) -> Outcome {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (file, src) in files {
        std::fs::write(dir.join(file), src).unwrap();
    }
    build_file(&dir.join(top), &dir.join("out"))
}

const ROD: &str = "xy sketch profile :at 0 mm
  origin Ø16 mm shoulder :as end-1
  100 mm journal :as span
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as rod
rod.span face-of expose :kind journal :nominal Ø16 mm :thread Tr16x4 :as screw
";

const NUT: &str = "xy sketch outline :at -15 mm
  0 mm -15 mm at 20 mm 30 mm rect
end-sketch
outline 30 mm pad :as block
block left-of sketch hole :from lower-left :at 0 mm
  15 mm 15 mm at Ø16 mm circle
end-sketch
hole through pocket :as bored
bored walls-of expose :kind bore :nominal Ø16 mm :thread Tr16x4 :as nut
";

const ON_THE_ROD: &str = "part \"rod.cad\" :as small-rod
part \"nut.cad\" :as small-nut
small-rod instance :as rod-1
rod-1 ground
small-nut instance :as nut-1
nut-1.nut rod-1.screw mate :as on-the-rod
";

/// The helical row on the kernel: a rod turned Ø16 and threaded Tr16x4 over
/// its span, a nut bored Ø16 through and threaded alike, each built (the
/// thread a plain cylinder at the major diameter, Law 8); the nut on the
/// rod: a threaded journal in a threaded bore, mobility 1, the nut's one
/// freedom its travel along x by the lead per turn about x; placed on the
/// rod's axis, its travel at zero from its frame.
#[test]
fn a_nut_on_a_threaded_rod_travels_by_the_lead_per_turn() {
    let o = scratch(
        "helical",
        &[
            ("rod.cad", ROD),
            ("nut.cad", NUT),
            ("on-the-rod.cad", ON_THE_ROD),
        ],
        "on-the-rod.cad",
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let a = o.assembly().unwrap();
    let m = &a.mates[0];
    assert_eq!((m.mating, m.state), ("journal-threaded-in-bore", "solved"));
    let nut = a.dof.each.iter().find(|i| i.name == "nut-1").unwrap();
    assert_eq!(
        (nut.dof, nut.freedoms.clone()),
        (1, vec!["along x by 4 mm per turn about x".to_owned()])
    );
    assert_eq!(a.dof.mobility, 1);
    let at = o.instances().iter().find(|i| i.name == "nut-1").unwrap();
    assert_eq!(at.placement.at(), [0.0, 0.0, 0.0]);
}

/// The leadscrew: turned Ø12 journals at each end, the Tr16x4 span between
/// them, the thread's start the shoulder that holds it along its axis, the
/// handwheel's end Ø10 with its flat; the thread on the span alone, its
/// geometry the plain Ø16 cylinder (Law 8).
#[test]
fn the_leadscrew_is_turned_and_threaded_over_its_span() {
    let pi = std::f64::consts::PI;
    let segment = 25.0 * 0.8_f64.acos() - 4.0 * 3.0;
    let want = pi * (36.0 * 50.0 + 64.0 * 480.0 + 36.0 * 50.0 + 25.0 * 30.0) - segment * 30.0;
    let o = part(
        "feed-leadscrew.cad",
        want,
        &[
            "journal-left",
            "thread-start",
            "screw",
            "journal-right",
            "handwheel-end",
        ],
    );
    assert_eq!(o.kernel().unwrap().bbox, [610.0, 16.0, 16.0]);
    let threaded: Vec<(String, Option<String>)> = threads(&o)
        .into_iter()
        .filter(|(_, t)| t.is_some())
        .collect();
    assert_eq!(threaded, [("screw".to_owned(), Some("Tr16x4".to_owned()))]);
}

/// The bearing block: a block bored Ø12 H7 along its length for a journal
/// of the screw, its foot on the track and four bolts through it, its inner
/// end the face the screw's thread-start bears on.
#[test]
fn the_bearing_block_is_bored_for_a_journal_and_bolted_through() {
    let pi = std::f64::consts::PI;
    let want = 40.0 * 60.0 * 28.0 - pi * 36.0 * 40.0 - 4.0 * pi * 4.5_f64.powi(2) * 28.0;
    let o = part(
        "feed-bearing-block.cad",
        want,
        &["foot", "bolts", "bore", "thrust-face"],
    );
    assert_eq!(o.kernel().unwrap().bbox, [40.0, 60.0, 28.0]);
    let kinds: Vec<&str> = o.interfaces().iter().map(|i| i.kind).collect();
    assert_eq!(kinds, ["face", "bolt-pattern", "bore", "face"]);
}

/// The half-nut: a block bored through to the screw's thread, Tr16x4, its
/// top the saddle's seat's counterpart and four bolts through it into the
/// boss; 6 of wall over the thread and 6 under it.
#[test]
fn the_half_nut_is_threaded_to_the_screw_and_bolted_to_the_seat() {
    let pi = std::f64::consts::PI;
    let want = 40.0 * 40.0 * 28.0 - pi * 64.0 * 40.0 - 4.0 * pi * 3.3_f64.powi(2) * 28.0;
    let o = part("feed-half-nut.cad", want, &["seat", "bolts", "nut"]);
    assert_eq!(o.kernel().unwrap().bbox, [40.0, 40.0, 28.0]);
    let kinds: Vec<&str> = o.interfaces().iter().map(|i| i.kind).collect();
    assert_eq!(kinds, ["face", "bolt-pattern", "bore"]);
    assert_eq!(
        threads(&o)[2],
        ("nut".to_owned(), Some("Tr16x4".to_owned()))
    );
}

fn assembled(out: &str) -> Outcome {
    let o = build_file(
        &examples().join("feed.cad"),
        &Path::new("target/feed-out").join(out),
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

/// The two blocks grounded where they are bolted, the screw running in the
/// left by its journal and held along its axis by its thread's start (a
/// journal and a face across it: revolute), its journal in the right a loop
/// mate verified, not solved; the half-nut on the screw by the helical row.
/// Mobility 2: `screw-1 about x`, and `nut-1 along x by 4 mm per turn about
/// x`, the travel the screw's turn gives it (standing ruling 4); every mate
/// solved or verified, nothing interfering, the nut at its place on the
/// thread, x 320, and the screw where its thread's start puts it, x 10.
#[test]
fn the_feed_turns_the_screw_and_the_nut_travels_by_its_lead() {
    let o = assembled("mobility");
    let a = o.assembly().unwrap();
    assert_eq!(a.instances, 4);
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
    assert_eq!(
        free,
        [
            ("screw-1", 1, vec!["about x"]),
            ("nut-1", 1, vec!["along x by 4 mm per turn about x"])
        ]
    );
    assert_eq!(a.dof.mobility, 2, "{:?}", a.dof);
    let state = |m: &str| a.mates.iter().find(|x| x.name == m).unwrap().state;
    assert_eq!(
        ["running-left", "held", "running-right", "on-the-screw"].map(state),
        ["solved", "solved", "consistent", "solved"]
    );
    let joint = |m: &str| a.mates.iter().find(|x| x.name == m).unwrap().mating;
    assert_eq!(joint("on-the-screw"), "journal-threaded-in-bore");
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    assert_eq!(at("screw-1").placement.at(), [10.0, 120.0, 126.0]);
    assert_eq!(at("nut-1").placement.at(), [320.0, 120.0, 126.0]);
    assert_eq!(at("right-block-1").placement.at(), [540.0, 120.0, 126.0]);
    let names: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "left-foot",
            "left-bolts",
            "right-foot",
            "right-bolts",
            "nut-seat",
            "nut-bolts",
            "handwheel-end"
        ]
    );
}

/// The bill: three parts, the block two off; a balloon on each instance; the
/// section through the screw's axis; the centre's height and the seat's
/// above the feet, read back; DXF.
#[test]
fn the_feed_is_billed_ballooned_sectioned_and_dimensioned() {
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
            ("feed-bearing-block", 2),
            ("feed-leadscrew", 1),
            ("feed-half-nut", 1)
        ]
    );
    assert_eq!(a.balloons.len(), 4, "{:?}", a.balloons);
    for (name, v) in [("centre-height", 16.0), ("seat-height", 30.0)] {
        let d = o.dimensions().iter().find(|d| d.name == name).unwrap();
        assert_eq!((d.predicted, d.measured), (Some(v), Some(v)), "{d:?}");
    }
    // the thread called out (T6.6): across the screw's major diameter at the
    // thread's start, its text the designation, read from the interface
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "thread-callout")
        .unwrap();
    assert_eq!((d.predicted, d.measured), (Some(16.0), Some(16.0)), "{d:?}");
    assert_eq!(d.text.as_deref(), Some("Tr16x4"), "{d:?}");
    assert!(Path::new("target/feed-out/drawn/feed.dxf").is_file());
    let doc = common::normalised(Path::new("target/feed-out/drawn/Assembly.FCStd"));
    assert!(
        doc.get("Document.xml").is_some_and(
            |x| x.contains(r#"type="TechDraw::DrawViewSection" name="screw_section""#)
        ),
        "{:?}",
        doc.keys()
    );
}

/// A section view the kernel drew, and the balloons it drew, are settled
/// in the outline, as a drawn view is (cad-core-012's finding, T6.6): red
/// while the outline left them `predicted` unless something was drawn on
/// the section.
#[test]
fn the_feeds_section_and_balloons_are_settled_in_the_outline() {
    let o = assembled("outlined");
    let t = o.outline("feed").unwrap();
    let text = t.text("").unwrap();
    for path in [
        "screw-section",
        "left-block-balloon",
        "right-block-balloon",
        "screw-balloon",
        "nut-balloon",
    ] {
        assert_eq!(
            t.at(path).map(|e| e.phase()),
            Some(Phase::Settled),
            "{path}: {text}"
        );
    }
}
