//! Belts (T6.5, the belt row; ruling 1 on cad-core-015): a face carries a
//! groove's pitch circle as a named value, `expose :kind face :pcd Ø120 mm`
//! (the owner's note in interface.dsl), the face in the groove's mid-plane.
//! Checked before anything is built: a pitch circle on any other kind but a
//! bolt circle is still refused, as is one of no size. Two such faces mated
//! face on face are a belt: the ratio the first turns by per turn of the
//! second, the second's pitch circle over the first's.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_board::api::assembly::{Layout, Mate, MateEnd};
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

/// A disc turned Ø120 × 10 about x, its end face exposed as `tail` says.
fn disc(tail: &str) -> Report {
    check(
        &format!(
            "xy sketch profile :at 0 mm
  origin Ø120 mm shoulder :as end-1
  10 mm journal :as rim
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as disc
disc.end-1 face-of expose {tail} :as groove
"
        ),
        &Lexicon::base().unwrap(),
    )
}

/// A face with a pitch circle: offered with it; without, as before.
#[test]
fn a_face_carries_a_grooves_pitch_circle() {
    let r = disc(":kind face :pcd Ø120 mm");
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.offers()[0].layout, Some(Layout::Pitch { pcd: 120.0 }));
    assert_eq!(r.offers()[0].layout.and_then(Layout::pitch), Some(120.0));
    let r = disc(":kind face");
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.offers()[0].layout, None);
}

/// Red: a pitch circle on a journal, or of no size, is refused.
#[test]
fn a_pitch_circle_off_a_face_or_of_no_size_is_refused() {
    let r = check(
        "xy sketch profile :at 0 mm
  origin Ø120 mm shoulder :as end-1
  10 mm journal :as rim
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as disc
disc.rim face-of expose :kind journal :nominal Ø120 mm :pcd Ø120 mm :as pitch
",
        &Lexicon::base().unwrap(),
    );
    let m: Vec<String> = r.problems().iter().map(|p| p.kind.message()).collect();
    assert!(m.iter().any(|m| m.contains("pcd")), "{m:?}");
    let r = disc(":kind face :pcd Ø0 mm");
    assert!(!r.is_clean());
}

/// Two faces with pitch circles, face on face: a belt, the first turning
/// by the second's pitch circle over its own per turn of the second; a face
/// with one and a face without: a plain face on a face.
#[test]
fn two_pitch_circle_faces_mated_are_a_belt() {
    let spindle = disc(":kind face :pcd Ø120 mm").offers()[0].clone();
    let motor = cad_board::api::assembly::PartInterface {
        layout: Some(Layout::Pitch { pcd: 60.0 }),
        ..spindle.clone()
    };
    let plain = cad_board::api::assembly::PartInterface {
        layout: None,
        ..spindle.clone()
    };
    let mut b = cad_board::api::board::Board::new();
    let p = b
        .add(cad_board::api::assembly::Part::tbd("p", None))
        .unwrap();
    let x = b.add_instance("x-1", p).unwrap();
    let y = b.add_instance("y-1", p).unwrap();
    let belt = Mate::new(
        "belted",
        MateEnd::new(x, spindle.clone()),
        MateEnd::new(y, motor),
    )
    .unwrap();
    assert_eq!(belt.belt(), Some(0.5));
    let face = Mate::new("faced", MateEnd::new(x, spindle), MateEnd::new(y, plain)).unwrap();
    assert_eq!(face.belt(), None);
}
