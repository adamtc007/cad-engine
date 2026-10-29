//! The gear row (T7.4 step 1; V&S "Joints by mate pair"): a pinion of 20
//! teeth on Ø40 and a wheel of 40 on Ø80, each running in a bore of a
//! frame, are a mesh when the bores stand half the sum of the pitch circles
//! (60 mm) apart: the mesh couples the wheel's turn to the pinion's by the
//! teeth, the sense reversed, removes no freedom and places nothing; at 70 mm
//! the check refuses it (C0070) and says by how much.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use std::path::PathBuf;

use cad_engine::api::{build::build_file, outcome::Outcome};

fn gear(od: u32, pcd: u32, teeth: u32) -> String {
    format!(
        "xy sketch rim :at 0 mm
  origin Ø{od} mm circle
end-sketch
rim 10 mm pad :as disc
xy sketch hub :at -20 mm
  origin Ø20 mm circle
end-sketch
hub 20 mm pad :as stem
stem sides-of expose :kind journal :nominal Ø20 mm :fit g6 :as shaft
disc sides-of expose :kind gear :pcd Ø{pcd} mm :teeth {teeth} off :as teeth
"
    )
}

fn meshed(name: &str, centres: u32) -> Outcome {
    let d = PathBuf::from("target/engine-out").join(name);
    std::fs::create_dir_all(&d).unwrap();
    let w = |f: &str, s: String| std::fs::write(d.join(f), s).unwrap();
    w("pinion.cad", gear(44, 40, 20));
    w("wheel.cad", gear(84, 80, 40));
    w(
        "frame.cad",
        format!(
            "xy sketch outline :at 0 mm
  -50 mm -30 mm at 200 mm 60 mm rect
end-sketch
outline 20 mm pad :as plate
plate top-of sketch hole-a :at 0 mm
  origin Ø20 mm circle
end-sketch
hole-a through pocket :as bored-a
plate top-of sketch hole-b :at 0 mm
  {centres} mm 0 mm at Ø20 mm circle
end-sketch
hole-b through pocket :as bored-b
bored-a walls-of expose :kind bore :nominal Ø20 mm :fit H7 :as pinion-bore
bored-b walls-of expose :kind bore :nominal Ø20 mm :fit H7 :as wheel-bore
"
        ),
    );
    w(
        "train.cad",
        "part \"frame.cad\" :as frame
part \"pinion.cad\" :as pinion
part \"wheel.cad\" :as wheel
frame instance :as frame-1
frame-1 ground
pinion instance :as pinion-1
pinion-1.shaft frame-1.pinion-bore mate :as pinion-runs
wheel instance :as wheel-1
wheel-1.shaft frame-1.wheel-bore mate :as wheel-runs
pinion-1.teeth wheel-1.teeth mate :as meshed
"
        .to_owned(),
    );
    build_file(&d.join("train.cad"), &d.join("out"))
}

#[test]
fn two_gears_at_half_the_sum_of_their_pitch_circles_are_a_mesh() {
    let o = meshed("gear-row-60", 60);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let a = o.assembly().unwrap();
    let m = a.mates.iter().find(|m| m.name == "meshed").unwrap();
    assert_eq!(m.state, "consistent", "{m:?}");
    // the mesh removes nothing and places nothing: the wheel keeps its
    // cylindrical joint's two freedoms, and the pinion's turn is its, by the
    // teeth, reversed, counted 0
    let line = |b: &str| {
        a.dof
            .nested
            .iter()
            .find(|l| l.body == b)
            .unwrap_or_else(|| panic!("{:?}", a.dof.nested))
    };
    assert_eq!(
        (line("wheel-1").line().as_str(), line("wheel-1").dof),
        ("wheel-1 along z, about z", 2)
    );
    assert_eq!(line("pinion-1").dof, 0);
    assert_eq!(
        line("pinion-1").line(),
        "pinion-1 along z, about z by -2 per turn of wheel-1 along z, about z"
    );
}

/// Red: bores 70 apart do not seat gears whose pitch circles stand 60.
#[test]
fn bores_at_the_wrong_centres_do_not_mesh_and_the_build_says_by_how_much() {
    let o = meshed("gear-row-70", 70);
    let text = format!("{:?}", o.failures());
    assert!(
        text.contains("C0070") && text.contains("70.000 mm apart") && text.contains("60.000 mm"),
        "{text}"
    );
}
