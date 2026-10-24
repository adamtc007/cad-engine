//! The frame model: a sketch on any planar face has the frame the face gives it
//! (origin at the centre or a stated corner, u along the longest edge, v = n × u),
//! recorded on the board and checked against where the kernel put the sketch;
//! `to-depth` cuts into the material from the face, and `around` is the rim there.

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

use cad_board::api::{
    select::Resolution,
    shape::{Curve, Frame},
};
use cad_engine::api::{
    build::build,
    outcome::{Outcome, Source, Status},
};
use std::f64::consts::PI;
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

/// The 120 x 80 x 60 housing with its Ø40 bore through, and what follows.
fn housing(tail: &str) -> String {
    format!(
        "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bore\n{tail}"
    )
}

fn euler(o: &Outcome, label: &str) -> (u32, u32, u32, u32, u32, u32) {
    let e = o
        .features()
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("{label}: {:?}", o.failures()))
        .facts
        .euler;
    (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
}

fn source(o: &Outcome, label: &str) -> Source {
    o.features()
        .iter()
        .find(|f| f.label == label)
        .expect(label)
        .source
}

fn frame(o: &Outcome, sketch: &str) -> Frame {
    let id = o.board().find(sketch).expect(sketch);
    o.board().frame(id).expect("a frame")
}

fn volume(o: &Outcome) -> f64 {
    o.kernel().expect("kernel facts").volume
}

/// The housing after its bore, (10,15,7,9,1,1); a blind circle adds a floor and a wall.
const BLIND_AFTER_BORE: (u32, u32, u32, u32, u32, u32) = (12, 18, 9, 12, 1, 1);

#[test]
fn a_blind_pocket_in_the_side_wall_is_predicted_and_the_kernel_agrees() {
    let o = build(
        &housing(
            "block front-of sketch side :at 0 mm\n  -30 mm 0 mm at Ø10 mm circle\nend-sketch\nside 15 mm to-depth pocket :as tapping\ntapping around\n",
        ),
        &dir("frame-side"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // the front's frame: its centre, along the 120 mm edge, v = (-y) × x = +z
    let f = frame(&o, "side");
    assert_eq!(
        (f.origin(), f.u(), f.v(), f.n()),
        (
            [60.0, 0.0, 30.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, -1.0, 0.0]
        )
    );
    assert_eq!(source(&o, "tapping"), Source::Predicted);
    assert_eq!(euler(&o, "tapping"), BLIND_AFTER_BORE);
    assert_eq!(o.unpredicted(), 0);
    assert!(
        (volume(&o) - (576000.0 - 24000.0 * PI - 25.0 * PI * 15.0)).abs() < 1e-3,
        "{}",
        volume(&o)
    );
    // the rim is the circle on the front, at (30, 0, 30), not the one on the floor
    let rim = o.board().refs().last().copied().expect("the rim");
    let Some(Resolution::Resolved(set)) = o.board().ref_resolution(rim) else {
        panic!("{}", o.board().describe_resolution(rim));
    };
    match set.edges() {
        [only] => match only.curve {
            Curve::Circle { centre, .. } => {
                assert!(
                    (centre[0] - 30.0).abs() < 1e-6 && centre[1].abs() < 1e-6,
                    "{centre:?}"
                );
                assert!((centre[2] - 30.0).abs() < 1e-6, "{centre:?}");
            }
            other @ (Curve::Line { .. } | Curve::Other) => panic!("{other:?}"),
        },
        many => panic!("{many:?}"),
    }
}

#[test]
fn a_pocket_from_the_bottom_is_drawn_as_the_bottom_is_seen_from_below() {
    // seen from below, v runs to -y: (40, 25) is the corner hole's place, (100, 15)
    let o = build(
        &housing(
            "block bottom-of sketch under :at 0 mm\n  40 mm 25 mm at Ø16 mm circle\nend-sketch\nunder 10 mm to-depth pocket :as counterbore\n",
        ),
        &dir("frame-bottom"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let f = frame(&o, "under");
    assert_eq!(
        (f.origin(), f.u(), f.v()),
        ([60.0, 40.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0])
    );
    assert_eq!(source(&o, "counterbore"), Source::Predicted);
    assert_eq!(euler(&o, "counterbore"), BLIND_AFTER_BORE);
    assert!(
        (volume(&o) - (576000.0 - 24000.0 * PI - 64.0 * PI * 10.0)).abs() < 1e-3,
        "{}",
        volume(&o)
    );
    let bb = o.kernel().expect("kernel").bbox;
    assert_eq!(bb, [120.0, 80.0, 60.0]);
}

#[test]
fn a_corner_origin_is_a_corner_of_the_face() {
    // the right side (+x), from its lower-left as seen from outside: (120, 0, 0)
    let o = build(
        &housing(
            "block right-of sketch slot :from lower-left :at 0 mm\n  20 mm 10 mm at 30 mm 20 mm rect\nend-sketch\nslot 5 mm to-depth pocket :as recess\n",
        ),
        &dir("frame-corner"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let f = frame(&o, "slot");
    assert_eq!(
        (f.origin(), f.u(), f.v()),
        ([120.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
    );
    // a blind rectangle: (8,12,5,6,0,0) on top of the bored housing
    assert_eq!(source(&o, "recess"), Source::Predicted);
    assert_eq!(euler(&o, "recess"), (18, 27, 12, 15, 1, 1));
    assert!(
        (volume(&o) - (576000.0 - 24000.0 * PI - 30.0 * 20.0 * 5.0)).abs() < 1e-3,
        "{}",
        volume(&o)
    );
}

/// A frame is a datum: its origin is the centre of the face's outer boundary,
/// not its centre of mass, so a hole made in the face does not move it.
#[test]
fn a_hole_in_the_face_does_not_move_its_frame() {
    let spot = "block top-of sketch mark :at 0 mm\n  0 mm 30 mm at Ø6 mm circle\nend-sketch\nmark 5 mm to-depth pocket :as spot\n";
    let plain = build(&housing(spot), &dir("frame-plain"));
    let holed = build(
        &housing(&format!(
            "xy sketch off :at 60 mm\n  20 mm 15 mm at Ø8 mm circle\nend-sketch\noff through pocket :as hole\n{spot}"
        )),
        &dir("frame-holed"),
    );
    for o in [&plain, &holed] {
        assert_eq!(
            o.status(),
            Status::Built,
            "{:?} {:?}",
            o.failures(),
            o.problems()
        );
        assert_eq!(source(o, "spot"), Source::Predicted);
    }
    assert_eq!(frame(&holed, "mark"), frame(&plain, "mark"));
    assert_eq!(frame(&holed, "mark").origin(), [60.0, 40.0, 60.0]);
}

/// A frame's origin is the area centroid of the face's outline (cad-ref-004
/// ruling 3), not the outer wire's length-weighted centre: they differ on an
/// L-shaped face, and a draughtsman puts the datum at the centroid. The top of
/// the block with a 30 × 30 corner notched out through it is such a face.
#[test]
fn an_l_shaped_face_has_its_frame_at_the_centroid_of_its_outline() {
    let notched = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch notch :at 60 mm\n  90 mm 50 mm at 40 mm 40 mm rect\nend-sketch\nnotch through pocket :as corner\nblock top-of sketch mark :at 0 mm\n  origin Ø6 mm circle\nend-sketch\nmark 5 mm to-depth pocket :as spot\n";
    let o = build(notched, &dir("frame-l-shaped"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // the L: 120 × 80 less 30 × 30 at the (120, 80) corner, area 8700
    let area = 120.0 * 80.0 - 30.0 * 30.0;
    let centroid = [
        (120.0 * 80.0 * 60.0 - 900.0 * 105.0) / area,
        (120.0 * 80.0 * 40.0 - 900.0 * 65.0) / area,
    ];
    // the outer wire's centre, each edge weighted by its length (perimeter 400)
    let wire = [23100.0 / 400.0, 15100.0 / 400.0];
    let origin = frame(&o, "mark").origin();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    assert!(
        near(origin[0], centroid[0]) && near(origin[1], centroid[1]) && near(origin[2], 60.0),
        "{origin:?} is not the centroid {centroid:?}"
    );
    assert!(
        (origin[0] - wire[0]).abs() > 1.0,
        "the wire centre {wire:?} and the centroid are not told apart"
    );
    // a profile that reaches the edge of the pad notches it: not the through
    // entry (+1 genus), the kernel's to say (12,18,8,8,1,0)
    assert_eq!(source(&o, "corner"), Source::Settled);
    assert_eq!(euler(&o, "corner"), (12, 18, 8, 8, 1, 0));
    let expected = 120.0 * 80.0 * 60.0 - 900.0 * 60.0 - PI * 9.0 * 5.0;
    assert!((volume(&o) - expected).abs() < 1e-3, "{}", volume(&o));
}
