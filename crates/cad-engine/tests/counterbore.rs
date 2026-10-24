//! REG-A1 (cad-core-004, accepted 2026-10-24; V&S Appendix B): a circle cut
//! through from the floor of a blind circular cut, its outline strictly
//! inside that floor, is predicted as a through hole is,
//! (+2,+3,+1,+3,0,+1), where the floor's cut is predicted and apart from
//! every cut before it. The register found six such steps settled alike in
//! two families; the checker now says it before the kernel does, and the
//! kernel agrees. A circle that reaches the floor's wall, or a floor whose
//! cut meets another, is still the kernel's to say.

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
    build::{build, build_file},
    outcome::{Outcome, Status},
};
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn built(o: Outcome) -> Outcome {
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

/// The fixture plate's four shanks are predicted: what the kernel settles
/// is the T-slot's two cuts and the dovetail across them, 7 down to 3.
#[test]
fn the_fixture_plates_shanks_are_predicted() {
    let o = built(build_file(
        &examples().join("fixture-plate.cad"),
        Path::new("target/counterbore-out/fixture-plate"),
    ));
    assert_eq!(
        o.settled(),
        ["slot.neck.cut-in", "slot.foot.cut-in", "slide.slot"],
        "{:?}",
        o.settled()
    );
}

/// The shop's housing: its two shanks predicted too, nothing settled.
#[test]
fn the_shop_housings_shanks_are_predicted() {
    let o = built(build_file(
        &examples().join("spindle-housing-shop.cad"),
        Path::new("target/counterbore-out/spindle-housing-shop"),
    ));
    assert!(
        !o.settled().iter().any(|s| s.contains("shank")),
        "{:?}",
        o.settled()
    );
}

/// A counterbore in base words: the head Ø11 6.5 deep, the shank `dia`
/// through from its floor, `off` from its centre.
fn counterbore(dia: &str, off: &str) -> String {
    format!(
        "\
xy sketch outline :at 0 mm
  origin 60 mm 40 mm rect
end-sketch
outline 20 mm pad :as block
xy sketch head :at 20 mm
  30 mm 20 mm at Ø11 mm circle
end-sketch
head 6.5 mm to-depth pocket :as recess
recess floor-of sketch shank :at 0 mm
  {off} 0 mm at {dia} circle
end-sketch
shank through pocket :as hole
"
    )
}

#[test]
fn a_shank_strictly_inside_the_floor_is_predicted() {
    let o = built(build(
        &counterbore("Ø6.6 mm", "0 mm"),
        Path::new("target/counterbore-out/inside"),
    ));
    assert!(o.settled().is_empty(), "{:?}", o.settled());
    // the hole adds a through hole's counts to the recessed block
    let hole = o.features().iter().find(|f| f.label == "hole").unwrap();
    let e = hole.facts.euler;
    assert_eq!(
        (e.vertices, e.edges, e.faces, e.loops, e.genus),
        (8 + 2 + 2, 12 + 3 + 3, 6 + 2 + 1, 6 + 3 + 3, 1),
        "{e:?}"
    );
}

/// Off centre so far that it reaches the floor's wall (3 + 3.3 > 5.5): the
/// two cuts meet beyond the floor, and the kernel says what they make.
#[test]
fn a_shank_reaching_the_floors_wall_is_the_kernels_to_say() {
    let o = built(build(
        &counterbore("Ø6.6 mm", "3 mm"),
        Path::new("target/counterbore-out/reaching"),
    ));
    assert_eq!(o.settled(), ["hole"], "{:?}", o.settled());
}

/// A floor whose cut meets an earlier one: the head bored across a slot
/// cut before it, so the floor is not the clean disc the row holds for.
#[test]
fn a_floor_whose_cut_meets_another_is_the_kernels_to_say() {
    let src = counterbore("Ø6.6 mm", "0 mm").replace(
        "xy sketch head :at 20 mm",
        "xy sketch slot :at 20 mm\n  26 mm 0 mm at 8 mm 40 mm rect\nend-sketch\nslot 3 mm to-depth pocket :as slotted\nxy sketch head :at 20 mm",
    );
    let o = built(build(&src, Path::new("target/counterbore-out/crossed")));
    assert!(o.settled().iter().any(|s| s == "hole"), "{:?}", o.settled());
}
