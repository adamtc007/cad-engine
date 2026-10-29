//! Gears (T7.4 step 1, the gear row): a cylinder carries a gear as named
//! values, `expose :kind gear :pcd Ø40 mm :teeth 20 off`, the tooth form not
//! modelled. Checked before anything is built. Two gears mated are a mesh:
//! the ratio the first turns by per turn of the second, the second's teeth
//! over the first's, negative (the sense reversed), a coupling like the belt's
//! that holds nothing; gears of two modules do not mesh.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_board::api::assembly::{Layout, Mate, MateEnd, PartInterface};
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

/// A blank turned Ø44 × 10 about x, its rim exposed as `tail` says.
fn blank(tail: &str) -> Report {
    check(
        &format!(
            "xy sketch profile :at 0 mm
  origin Ø44 mm shoulder :as end-1
  10 mm journal :as rim
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as blank
blank.rim face-of expose {tail} :as gear
"
        ),
        &Lexicon::base().unwrap(),
    )
}

fn messages(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

#[test]
fn a_cylinder_carries_a_gear_by_its_pitch_circle_and_teeth() {
    let r = blank(":kind gear :pcd Ø40 mm :teeth 20 off");
    assert!(r.is_clean(), "{:?}", messages(&r));
    assert_eq!(
        r.offers()[0].layout,
        Some(Layout::Gear {
            pcd: 40.0,
            teeth: 20
        })
    );
    assert_eq!(
        r.offers()[0].layout.and_then(Layout::gear),
        Some((40.0, 20))
    );
}

#[test]
fn a_gear_without_its_teeth_or_pitch_circle_or_a_teeth_count_off_a_gear_is_refused() {
    for tail in [
        ":kind gear :pcd Ø40 mm",
        ":kind gear :teeth 20 off",
        ":kind gear :pcd Ø40 mm :teeth 2.5 off",
        ":kind journal :nominal Ø44 mm :teeth 20 off",
    ] {
        let r = blank(tail);
        assert!(!r.is_clean(), "{tail}");
    }
    let m = messages(&blank(":kind gear :pcd Ø40 mm"));
    assert!(m.iter().any(|m| m.contains("teeth")), "{m:?}");
}

fn gear(pcd: f64, teeth: u32) -> PartInterface {
    PartInterface {
        layout: Some(Layout::Gear { pcd, teeth }),
        ..blank(":kind gear :pcd Ø40 mm :teeth 20 off").offers()[0].clone()
    }
}

fn pair(a: PartInterface, b: PartInterface) -> Result<Mate, cad_board::api::assembly::MateRefusal> {
    let mut board = cad_board::api::board::Board::new();
    let p = board
        .add(cad_board::api::assembly::Part::tbd("p", None))
        .unwrap();
    let x = board.add_instance("x-1", p).unwrap();
    let y = board.add_instance("y-1", p).unwrap();
    Mate::new("meshed", MateEnd::new(x, a), MateEnd::new(y, b))
}

/// 20 teeth on Ø40 driving 40 on Ø80: the pinion turns twice per turn of the
/// wheel, the other way; the centres stand 60 apart; a belt it is not.
#[test]
fn two_gears_mated_are_a_mesh_turning_the_other_way_by_the_teeth() {
    let m = pair(gear(40.0, 20), gear(80.0, 40)).unwrap();
    assert_eq!(m.gear(), Some(-2.0));
    assert_eq!(m.coupling(), Some(-2.0));
    assert_eq!(m.centre_distance(), Some(60.0));
    assert_eq!(m.belt(), None);
}

/// Red: two modules do not mesh.
#[test]
fn gears_of_two_modules_do_not_mesh() {
    let why = pair(gear(40.0, 20), gear(90.0, 40)).unwrap_err();
    let text = why.message();
    assert!(
        text.contains("20 teeth") || text.contains("gear of"),
        "{text}"
    );
}
