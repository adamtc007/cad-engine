//! Datums (layer 3): `axis-through` and `plane-at` are board nodes with
//! provenance, resolved like references; `polar :about` takes a datum axis.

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

use cad_board::api::select::Resolution;
use cad_engine::api::{
    build::build,
    outcome::{Outcome, Source, Status},
};
use std::f64::consts::PI;
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

/// The 120 x 80 x 60 housing with its Ø40 bore through at (60, 40).
const HOUSING: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bore\n";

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

fn volume(o: &Outcome) -> f64 {
    o.kernel().expect("kernel facts").volume
}

/// Six Ø6 holes on a 60 mm circle about the bore: 576000 − 400π·60 − 6·9π·60.
const SIX_ROUND_THE_BORE: f64 = 576000.0 - 24000.0 * PI - 3240.0 * PI;

const ONE_HOLE: &str = "xy sketch bolt :at 60 mm\n  90 mm 40 mm at Ø6 mm circle\nend-sketch\nbolt through pocket :as hole1\n";

#[test]
fn six_bolt_holes_polar_about_the_bores_centre_are_predicted() {
    let src = format!(
        "{HOUSING}60 mm 40 mm at axis-through :as spindle\n{ONE_HOLE}hole1 polar :count 6 off :about spindle :as bolts\n"
    );
    let o = build(&src, &dir("datum-polar"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // the axis is on the board, where the tokens put it, square to the XY plane
    let d = o.board().datums()[0];
    assert_eq!(o.board().datum_name(d), Some("spindle"));
    let Some(Resolution::Resolved(axis)) = o.board().datum_geometry(d) else {
        panic!("{:?}", o.board().datum_geometry(d));
    };
    assert_eq!(
        (axis.origin(), axis.n()),
        ([60.0, 40.0, 0.0], [0.0, 0.0, 1.0])
    );
    // the hole is (2,3,1,3,0,1) on the bored housing, and five more copies of it
    assert_eq!(euler(&o, "hole1"), (12, 18, 8, 12, 1, 2));
    assert_eq!(source(&o, "bolts"), Source::Predicted);
    assert_eq!(euler(&o, "bolts"), (22, 33, 13, 27, 1, 7));
    assert_eq!(o.unpredicted(), 0);
    assert!(
        (volume(&o) - SIX_ROUND_THE_BORE).abs() < 1e-3,
        "{} vs {SIX_ROUND_THE_BORE}",
        volume(&o)
    );
}

#[test]
fn an_axis_through_a_faces_centre_resolves_with_the_face() {
    // the top of the bored block: its centre is the bore's, (60, 40, 60)
    let src = format!(
        "{HOUSING}block top-of centre-of axis-through :as spindle\n{ONE_HOLE}hole1 polar :count 6 off :about spindle :as bolts\n"
    );
    let o = build(&src, &dir("datum-face-axis"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let d = o.board().datums()[0];
    let face = o.board().datum_from(d).expect("made from a face");
    assert!(
        matches!(
            o.board().ref_resolution(face),
            Some(Resolution::Resolved(_))
        ),
        "{}",
        o.board().describe_resolution(face)
    );
    let axis = o.board().datum_frame(d).expect("resolved");
    assert!(
        (axis.origin()[0] - 60.0).abs() < 1e-6 && (axis.origin()[1] - 40.0).abs() < 1e-6,
        "{:?}",
        axis.origin()
    );
    assert_eq!(source(&o, "bolts"), Source::Predicted);
    assert!(
        (volume(&o) - SIX_ROUND_THE_BORE).abs() < 1e-3,
        "{}",
        volume(&o)
    );
}

#[test]
fn a_plane_at_an_offset_from_a_face_is_a_place_to_sketch() {
    // 10 mm above the top: a through pocket from there is the same hole
    let src = format!(
        "{HOUSING}block top-of 10 mm plane-at :as above\nabove sketch lug :at 0 mm\n  30 mm 0 mm at Ø6 mm circle\nend-sketch\nlug through pocket :as hole\n"
    );
    let o = build(&src, &dir("datum-plane"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let d = o.board().datums()[0];
    let plane = o.board().datum_frame(d).expect("resolved");
    assert_eq!(plane.origin(), [60.0, 40.0, 70.0]);
    let lug = o.board().find("lug").expect("lug");
    assert_eq!(
        o.board().frame(lug).map(|f| f.origin()),
        Some([60.0, 40.0, 70.0])
    );
    assert_eq!(source(&o, "hole"), Source::Predicted);
    assert_eq!(euler(&o, "hole"), (12, 18, 8, 12, 1, 2));
    assert!(
        (volume(&o) - (576000.0 - 24000.0 * PI - 540.0 * PI)).abs() < 1e-3,
        "{}",
        volume(&o)
    );
}

/// A datum on a turned part's cut faces (T6.6, cad-core-005 OQ6): the plane
/// midway between a groove's two walls, 4 apart at x 51 and 55 on a shaft
/// turned about x, checked before the kernel speaks and placed once it has,
/// on the axis at x 53, square to it.
#[test]
fn a_mid_plane_between_a_grooves_walls_lies_on_the_axis_between_them() {
    let src = "xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  100 mm journal :as body
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as shaft
xy sketch thread-relief :at 0 mm
  51 mm 16.5 mm at 55 mm 16.5 mm at line :as floor
  55 mm 16.5 mm at 55 mm 21 mm at line :as far-wall
  55 mm 21 mm at 51 mm 21 mm at line
  51 mm 21 mm at 51 mm 16.5 mm at line :as wall
end-sketch
thread-relief groove :about x :as relieved
relieved.wall face-of relieved.far-wall face-of mid-plane :as mid-groove
";
    let o = build(src, &dir("turned-mid-plane"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let d = o.board().datums()[0];
    let plane = o.board().datum_frame(d).expect("resolved");
    let at = plane.origin();
    assert!(
        (at[0] - 53.0).abs() < 1e-9 && at[1].abs() < 1e-9 && at[2].abs() < 1e-9,
        "{at:?}"
    );
    assert!((plane.n()[0].abs() - 1.0).abs() < 1e-9, "{:?}", plane.n());
}
