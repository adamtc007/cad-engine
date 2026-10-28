//! `density` (T7.3 step 3): a part's nominal, its mass and centre of mass from
//! the kernel's volume and centre at that density, and the sum through an
//! assembly's instances. A part with no density has no mass fact, and an
//! assembly says which of its made instances it left out.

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

use cad_engine::api::{build::build_file, outcome::Status};

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from("target/engine-out").join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const BAR: &str = "xy sketch outline :at 0 mm
  origin 10 mm 20 mm rect
end-sketch
outline 30 mm pad :as bar
";

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-4, "{a} vs {b}");
}

#[test]
fn a_part_with_a_density_has_a_mass_and_a_centre_and_one_without_has_none() {
    let d = dir("mass-part");
    std::fs::write(d.join("steel.cad"), format!("{BAR}7850 kg/m3 density\n")).unwrap();
    std::fs::write(d.join("bare.cad"), BAR).unwrap();
    let steel = build_file(&d.join("steel.cad"), &d.join("out-steel"));
    assert_eq!(steel.status(), Status::Built, "{:?}", steel.problems());
    let m = steel.mass().expect("a mass fact at a stated density");
    // 10 x 20 x 30 mm = 6000 mm3 = 6e-6 m3, at 7850 kg/m3
    near(m.kg, 0.0471);
    near(m.centre[0], 5.0);
    near(m.centre[1], 10.0);
    near(m.centre[2], 15.0);
    let bare = build_file(&d.join("bare.cad"), &d.join("out-bare"));
    assert_eq!(bare.status(), Status::Built);
    assert!(bare.mass().is_none(), "no density, no mass: Law 12");
}

#[test]
fn an_assembly_sums_its_instances_masses_and_names_the_ones_it_leaves_out() {
    let d = dir("mass-asm");
    std::fs::write(d.join("steel.cad"), format!("{BAR}7850 kg/m3 density\n")).unwrap();
    std::fs::write(d.join("bare.cad"), BAR).unwrap();
    std::fs::write(
        d.join("pair.cad"),
        "part \"steel.cad\" :as steel
part \"bare.cad\" :as bare
steel instance :as a
a ground
steel instance :as b
b place :at 100 mm 0 mm 0 mm
bare instance :as c
c place :at 0 mm 100 mm 0 mm
",
    )
    .unwrap();
    let o = build_file(&d.join("pair.cad"), &d.join("out-pair"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.problems(),
        o.failures()
    );
    let a = o.assembly().unwrap();
    let m = a.mass.expect("the two steel bars");
    near(m.kg, 0.0942);
    // the bars' centres (5,10,15) and (105,10,15): the mean is (55,10,15)
    near(m.centre[0], 55.0);
    near(m.centre[1], 10.0);
    near(m.centre[2], 15.0);
    assert_eq!(
        a.massless,
        ["c".to_owned()],
        "the bare bar is left out, named"
    );
    assert!(
        o.instances()
            .iter()
            .find(|i| i.name == "c")
            .unwrap()
            .mass
            .is_none()
    );
}

#[test]
fn an_imported_body_takes_its_density_at_adopt() {
    let d = dir("mass-import");
    std::fs::copy("../../examples/spigot-cap.step", d.join("cap.step")).unwrap();
    let body = "import \"cap.step\" :as cap\ncap faces-of planes largest adopt :as back";
    std::fs::write(d.join("with.cad"), format!("{body} :density 2700 kg/m3\n")).unwrap();
    std::fs::write(d.join("without.cad"), format!("{body}\n")).unwrap();
    let with = build_file(&d.join("with.cad"), &d.join("out-with"));
    assert_eq!(with.status(), Status::Built, "{:?}", with.problems());
    let v = with.kernel().unwrap().volume;
    near(with.mass().expect("a mass at adopt").kg, v * 2700.0 * 1e-9);
    let without = build_file(&d.join("without.cad"), &d.join("out-without"));
    assert!(without.mass().is_none());
}
