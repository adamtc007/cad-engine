//! The tailstock (T6.1), a sub-assembly in the lathe's frame: its parts each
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
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// A part built on the kernel: Built, its volume `want`, its interfaces
/// `names` each resolved, nothing Lost or Ambiguous.
fn part(file: &str, want: f64, names: &[&str]) -> Outcome {
    let o = build_file(
        &examples().join(file),
        &Path::new("target/tailstock-out").join(file.trim_end_matches(".cad")),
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

#[test]
fn the_base_rides_the_rear_way_and_seats_the_body() {
    let want = 96000.0 + 96000.0 + 1_152_000.0
        - 20480.0
        - 4.0 * PI * 5.1_f64.powi(2) * 20.0
        - 4.0 * PI * 6.5_f64.powi(2) * 50.0;
    let o = part(
        "tailstock-base.cad",
        want,
        &["way-face", "clamp", "seat", "seat-bolts"],
    );
    // its frame the tailstock's: the way at z 0, the tongue 20 into the
    // track, the casting 180 across from y 60 to the bed's back
    let k = o.kernel().unwrap();
    assert_eq!(k.bbox, [160.0, 180.0, 70.0]);
}

#[test]
fn the_body_is_bored_for_the_quill_and_split_to_clamp_it() {
    // the split less what the bore took of it, a segment 3 across its top
    let (a, r) = (1.5_f64, 20.0_f64);
    let taken = 40.0 * (a * (r * r - a * a).sqrt() + r * r * (a / r).asin() - 15.0);
    let want = 1_440_000.0 + 384_000.0 + 7680.0
        - PI * 400.0 * 120.0
        - PI * 4.25_f64.powi(2) * 97.0
        - (6600.0 - taken)
        - 4.0 * PI * 6.5_f64.powi(2) * 20.0;
    let o = part(
        "tailstock-body.cad",
        want,
        &["base", "bolts", "quill-bore", "clamp", "clamp-face"],
    );
    let k = o.kernel().unwrap();
    assert_eq!(k.bbox, [160.0, 120.0, 146.0]);
}

#[test]
fn the_quill_is_turned_with_a_taper_socket_and_keyed() {
    let socket = PI * 76.0 / 3.0 * (8.9_f64.powi(2) + 8.9 * 7.0 + 7.0_f64.powi(2));
    let keyway = 100.0 * (4.0 * 384.0_f64.sqrt() + 400.0 * 0.2_f64.asin() - 128.0);
    let want = PI * 400.0 * 160.0 - socket - PI * 25.0 * 44.0 - PI * 49.0 * 40.0 - keyway;
    let o = part("tailstock-quill.cad", want, &["barrel", "socket", "key"]);
    let k = o.kernel().unwrap();
    assert_eq!(k.bbox, [160.0, 40.0, 40.0]);
    // the socket's axis is the one circle its cone meets the nose in
    let socket = o.interfaces().iter().find(|i| i.name == "socket").unwrap();
    assert_eq!(socket.kind, "axis");
    assert!(socket.resolution.contains("Edge"), "{socket:?}");
}

#[test]
fn the_clamp_screw_is_a_head_on_a_shank() {
    let want = PI * 100.0 * 12.0 + PI * 16.0 * 100.0;
    let o = part("tailstock-clamp.cad", want, &["shank", "seat"]);
    assert_eq!(o.kernel().unwrap().bbox, [112.0, 20.0, 20.0]);
}
