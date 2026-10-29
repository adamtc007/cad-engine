//! Dogs (T7.5b step 1, the dog row): a face carries a dog ring,
//! `expose :kind dog`, the plane its dogs engage in; the dog form is not
//! modelled. Checked before anything is built. Two dogs mated are an
//! engagement: the first end's turn is the second's, 1 per turn, the same
//! sense, a coupling like the mesh's that holds nothing and places nothing.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_board::api::assembly::{InterfaceKind, Mate, MateEnd, PartInterface};
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

/// A sleeve turned Ø30 × 12 about x, its end exposed as `tail` says.
fn sleeve(tail: &str) -> Report {
    check(
        &format!(
            "xy sketch profile :at 0 mm
  origin Ø30 mm shoulder :as end-1
  12 mm journal :as rim
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as sleeve
sleeve.end-1 face-of expose {tail} :as dogs
"
        ),
        &Lexicon::base().unwrap(),
    )
}

fn messages(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

/// Red before the row: no line could say a sleeve engaging a wheel.
#[test]
fn a_face_carries_a_dog_ring() {
    let r = sleeve(":kind dog");
    assert!(r.is_clean(), "{:?}", messages(&r));
    assert_eq!(r.offers()[0].kind, InterfaceKind::Dog);
}

#[test]
fn a_dog_ring_takes_no_size_fit_layout_or_thread() {
    for tail in [
        ":kind dog :nominal Ø30 mm",
        ":kind dog :fit H7",
        ":kind dog :pcd Ø30 mm",
        ":kind dog :teeth 6 off",
        ":kind dog :thread M16x2",
    ] {
        assert!(!sleeve(tail).is_clean(), "{tail}");
    }
}

fn dog() -> PartInterface {
    sleeve(":kind dog").offers()[0].clone()
}

fn pair(a: PartInterface, b: PartInterface) -> Result<Mate, cad_board::api::assembly::MateRefusal> {
    let mut board = cad_board::api::board::Board::new();
    let p = board
        .add(cad_board::api::assembly::Part::tbd("p", None))
        .unwrap();
    let x = board.add_instance("x-1", p).unwrap();
    let y = board.add_instance("y-1", p).unwrap();
    Mate::new("engaged", MateEnd::new(x, a), MateEnd::new(y, b))
}

/// A sleeve's dogs in a wheel's: the shaft the sleeve turns with turns once
/// per turn of the wheel, the same way; a mesh or a belt it is not.
#[test]
fn two_dogs_mated_are_an_engagement_turning_together() {
    let m = pair(dog(), dog()).unwrap();
    assert_eq!(m.dog(), Some(1.0));
    assert_eq!(m.coupling(), Some(1.0));
    assert_eq!(m.gear(), None);
    assert_eq!(m.belt(), None);
    assert_eq!(m.centre_distance(), None);
}

/// A dog ring engages a dog ring and nothing else.
#[test]
fn a_dog_on_a_face_is_not_a_mate() {
    let face = PartInterface {
        kind: InterfaceKind::Face,
        ..dog()
    };
    assert!(pair(dog(), face).is_err());
}
