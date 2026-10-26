//! Datum words on a turned part's cut faces, before the kernel speaks (T6.6;
//! the V&S gaps table, cad-core-005 OQ6): a groove's wall is a plane square
//! to the axis, named from the sketch it is turned from, so `plane-at` and
//! `mid-plane` on it are checked, not refused for want of a face; where the
//! datum lies is the kernel's to say, as on a pad's face.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

/// A shaft Ø40 × 100 turned about x, a relief grooved into it 4 wide at x 51
/// to 55, then `tail` on its faces.
fn shaft(tail: &str) -> Report {
    check(
        &format!(
            "xy sketch profile :at 0 mm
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
{tail}
"
        ),
        &Lexicon::base().unwrap(),
    )
}

/// `plane-at` on a groove's wall, and `mid-plane` between its two walls or
/// between a wall and the shaft's end: each a datum plane at check.
#[test]
fn a_datum_plane_on_a_grooves_wall_is_checked_before_the_kernel() {
    for tail in [
        "relieved.wall face-of 2 mm plane-at :as near-wall",
        "relieved.wall face-of relieved.far-wall face-of mid-plane :as mid-groove",
        "relieved.wall face-of shaft.end-2 face-of mid-plane :as between",
    ] {
        let r = shaft(tail);
        assert!(r.is_clean(), "{tail}: {:?}", r.problems());
    }
}

/// On a plain turned shaft, no groove: a datum on its end and between its
/// two ends (the row's own example, refused NoFace before T6.6).
#[test]
fn a_datum_plane_on_a_turned_shafts_ends_is_checked_before_the_kernel() {
    for tail in [
        "shaft.end-1 face-of 10 mm plane-at :as off-the-end",
        "shaft.end-1 face-of shaft.end-2 face-of mid-plane :as halfway",
    ] {
        let r = check(
            &format!(
                "xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  100 mm journal :as body
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as shaft
{tail}
"
            ),
            &Lexicon::base().unwrap(),
        );
        assert!(r.is_clean(), "{tail}: {:?}", r.problems());
    }
}

/// `expose` on a datum plane (cad-core-017 ruling OQ1): a face lies in it,
/// checked before the kernel speaks; a kind that is no plane's is refused,
/// naming the interface.
#[test]
fn a_face_is_exposed_on_a_datum_plane_and_nothing_else_is() {
    for tail in [
        "relieved.wall face-of relieved.far-wall face-of mid-plane :as mid-groove
mid-groove expose :kind face :as groove",
        "shaft.end-1 face-of 10 mm plane-at :as off-the-end
off-the-end expose :kind face :pcd Ø40 mm :as seat",
    ] {
        let r = shaft(tail);
        assert!(r.is_clean(), "{tail}: {:?}", r.problems());
        // the interface is on the board, not left unknown
        assert_eq!(r.exposed().len(), 1, "{tail}");
    }
    let r = shaft(
        "shaft.end-1 face-of shaft.end-2 face-of mid-plane :as halfway
halfway expose :kind journal :nominal Ø40 mm :as middle",
    );
    let codes: Vec<String> = r.problems().iter().map(|p| p.kind.message()).collect();
    assert!(
        codes
            .iter()
            .any(|m| m.contains("`middle`") && m.contains("datum plane")),
        "{codes:?}"
    );
}
