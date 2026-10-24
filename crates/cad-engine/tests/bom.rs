//! The bill of materials, built (T3.4 step 2): `bom` on the headstock lists
//! its instances by part with each made part's volume from its own build (a
//! tbd part's none), and the build's answer carries it; a lathe that holds
//! the headstock as a sub-assembly lists it as one item with its own bill
//! nested one level. An interface's `:nominal` written as a choice point is
//! settled by the kernel's facts: the bore is checked of its size at the tip,
//! and the alternative it is not is refuted there.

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

use cad_board::api::BomItemFacts;
use cad_engine::api::{Persistent, Status, build_file_with, build_file_within, build_with};
use std::path::{Path, PathBuf};

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");
const CAP: &str = include_str!("../../../examples/bearing-cap.cad");
const HEADSTOCK: &str = include_str!("../../../examples/headstock-capped.cad");

fn design(name: &str, headstock: &str, top: Option<&str>) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/bom").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (f, src) in [
        ("spindle-housing-interfaces.cad", HOUSING),
        ("bearing-cap.cad", CAP),
        ("headstock.cad", headstock),
    ] {
        std::fs::write(dir.join(f), src).unwrap();
    }
    let path = match top {
        Some(src) => {
            std::fs::write(dir.join("lathe.cad"), src).unwrap();
            dir.join("lathe.cad")
        }
        None => dir.join("headstock.cad"),
    };
    (path, dir.join("out"))
}

/// The example as the gate builds it: its drawing's SVG and PDF, which only
/// the GUI renderer writes, left out.
fn headless(src: &str) -> String {
    src.lines()
        .filter(|l| !l.contains("export :as svg") && !l.contains("export :as pdf"))
        .map(|l| format!("{l}\n"))
        .collect()
}

fn volume_alone(src: &str, name: &str) -> f64 {
    let out = Path::new("target/engine-out/bom/alone").join(name);
    let _ = std::fs::remove_dir_all(&out);
    let o = build_with(src, &Persistent::new(), &out);
    o.kernel().unwrap().volume
}

fn rows(bom: &[BomItemFacts]) -> Vec<(u32, &str, u32, bool, bool)> {
    bom.iter()
        .map(|i| (i.item, i.part.as_str(), i.count, i.tbd, i.volume.is_some()))
        .collect()
}

/// The headstock's bill: the housing, two caps, the tbd spindle; each made
/// part's volume its own build's.
#[test]
fn the_headstocks_bill_lists_its_parts_with_their_volumes() {
    let (path, out) = design("headstock", &headless(HEADSTOCK), None);
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let bom = o.assembly().unwrap().bom.as_ref().expect("the bill");
    assert_eq!(
        rows(bom),
        [
            (1, "housing", 1, false, true),
            (2, "cap", 2, false, true),
            (3, "spindle", 1, true, false),
        ]
    );
    assert!((bom[0].volume.unwrap() - volume_alone(HOUSING, "housing")).abs() < 1e-3);
    assert!((bom[1].volume.unwrap() - volume_alone(CAP, "cap")).abs() < 1e-3);
    assert_eq!(bom[1].file.as_deref(), Some("bearing-cap.cad"));
    assert_eq!(bom[2].file, None);
    assert!(bom.iter().all(|i| i.nested.is_empty()));
}

/// From above, the headstock is one item, its own bill nested one level.
#[test]
fn a_sub_assembly_is_one_item_with_its_bill_nested() {
    let headstock = headless(HEADSTOCK);
    let lathe = "part \"headstock.cad\" :as headstock
tbd part :as bed :envelope 1000 mm 200 mm 100 mm
bed expose :kind face :as top
bed instance :as bed-1
bed-1 ground
headstock instance :as headstock-1
headstock-1 place :at 0 mm 0 mm 115 mm
headstock-1 interface base bed-1 interface top mate :as on-the-bed
bom
";
    let (path, out) = design("lathe", &headstock, Some(lathe));
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let bom = o.assembly().unwrap().bom.as_ref().expect("the bill");
    assert_eq!(
        rows(bom),
        [(1, "bed", 1, true, false), (2, "headstock", 1, false, true)]
    );
    assert_eq!(
        rows(&bom[1].nested),
        [
            (1, "housing", 1, false, true),
            (2, "cap", 2, false, true),
            (3, "spindle", 1, true, false),
        ]
    );
    // the headstock's volume each is its made parts'
    let made: f64 = bom[1]
        .nested
        .iter()
        .filter_map(|i| i.volume.map(|v| v * f64::from(i.count)))
        .sum();
    assert!((bom[1].volume.unwrap() - made).abs() < 1e-3);
}

/// A bore's nominal written `Ø42 mm :or Ø40 mm`: the kernel's bore is Ø40,
/// so the first is refuted at the tip and the second settles it.
#[test]
fn an_interfaces_nominal_choice_is_settled_by_the_kernels_bore() {
    let src = HOUSING.replace(
        "bored walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore",
        "bored walls-of expose :kind bore :nominal Ø42 mm :or Ø40 mm :fit H7 :as bore",
    );
    let dir = Path::new("target/engine-out/bom/nominal");
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join("housing.cad");
    std::fs::write(&path, &src).unwrap();
    let o = build_file_within(&path, &Persistent::new(), &dir.join("out"), 50);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let r = o.rehearsal().expect("rehearsed");
    let c = &r.choices[0];
    assert_eq!(c.name, "bore");
    assert_eq!(c.step, "bored");
    assert_eq!(c.chosen.map(|n| c.alternatives[n].as_str()), Some("Ø40 mm"));
    assert_eq!(c.refutations.len(), 1);
    assert_eq!(c.refutations[0].0, "Ø42 mm");
    assert!(
        c.refutations[0].1.contains("bore") && c.refutations[0].1.contains("42"),
        "{:?}",
        c.refutations
    );
    // the nominal changes no body: the second fork's every round is the
    // first's, served from its runs (4 calls in all, of 50)
    let calls: Vec<(u32, u32)> = r.forks.iter().map(|f| (f.kernel_calls, f.shared)).collect();
    assert_eq!(calls, [(4, 0), (0, 5)]);
    assert_eq!(r.budget, (4, 50));
    // the interface the build offers is the settled one
    let bore = o.interfaces().iter().find(|i| i.name == "bore").unwrap();
    assert_eq!(bore.nominal, Some(40.0));
}
