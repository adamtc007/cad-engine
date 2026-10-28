//! `polar :from <angle>` and the C0047 message's radius error (T7.3 step 5,
//! audit row P4): a bolt circle whose first hole is off the x axis is drawn
//! with its first hole on the axis and turned `from` degrees, and a ring
//! that is a hair off its declared pitch circle says by how much.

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

use std::path::PathBuf;

use cad_engine::api::{build::build_file, outcome::Outcome, outcome::Status};

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from("target/engine-out").join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A plate with four Ø8 holes on a Ø120 circle, the first at (`hole`), the
/// ring made by `ring`, and the circle exposed as the 45-degree bolt circle.
fn plate(name: &str, hole: &str, ring: &str) -> Outcome {
    let d = dir(name);
    std::fs::write(
        d.join("plate.cad"),
        format!(
            "xy sketch outline :at 0 mm
  -100 mm -100 mm at 200 mm 200 mm rect
end-sketch
outline 20 mm pad :as plate
plate top-of sketch holes :at 0 mm
  {hole} at Ø8 mm circle :as hole
  hole 4 off polar :about z{ring}
end-sketch
holes through pocket :as drilled
drilled walls-of expose :kind bolt-circle :nominal Ø8 mm :count 4 off :pcd Ø120 mm :at 45 deg :as ring
"
        ),
    )
    .unwrap();
    build_file(&d.join("plate.cad"), &d.join("out"))
}

#[test]
fn a_ring_drawn_first_on_the_axis_and_turned_from_is_exact_at_its_angle() {
    let o = plate("polar-from", "60 mm 0 mm", " :from 45 deg");
    assert_eq!(o.status(), Status::Built, "{:?}", o.problems());
    assert!(o.problems().is_empty(), "{:?}", o.problems());
}

#[test]
fn a_ring_a_hair_off_its_pitch_circle_says_by_how_much() {
    let o = plate("polar-hair", "42.4264 mm 42.4264 mm", "");
    let said: Vec<String> = o
        .problems()
        .iter()
        .map(|p| format!("{} {}", p.kind.code(), p.kind.message()))
        .collect();
    let said = said.join("\n");
    assert!(said.contains("C0047"), "{said}");
    // 42.4264 x sqrt(2) = 59.9999903: the radius is 0.00000972 mm short of Ø120's
    assert!(
        said.contains("-0.00000972 mm"),
        "the message hides the error: {said}"
    );
}
