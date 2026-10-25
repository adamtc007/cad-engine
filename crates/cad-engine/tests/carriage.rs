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
    let want = 72000.0 + 72000.0 + 504_000.0 + 16000.0 - slot;
    let o = part(
        "carriage-saddle.cad",
        want,
        &[
            "way-face",
            "tongue-side",
            "dovetail",
            "dovetail-floor",
            "nut-seat",
        ],
    );
    // the tongue 20 into the track, the bridge 10 in front of the bed and
    // to 200 across it, its top 30 above the way
    assert_eq!(o.kernel().unwrap().bbox, [120.0, 210.0, 50.0]);
    for i in o.interfaces() {
        assert_eq!(i.kind, "face", "{i:?}");
    }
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
