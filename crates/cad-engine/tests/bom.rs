//! The bill of materials, built (T3.4 step 2; on the lathe's headstock and
//! the lathe since T4.6 step 0): `bom` on the headstock lists its instances
//! by part with each made part's volume from its own build (a tbd part's
//! none), and the build's answer carries it; the lathe, which holds the
//! headstock as a sub-assembly, lists it as one item with its own bill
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

use cad_board::api::assembly::BomItemFacts;
use cad_engine::api::{
    build::{Persistent, build_file_with, build_file_within},
    outcome::Status,
};
use std::path::{Path, PathBuf};

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// An example's file built where it is, into an output directory of its own.
fn example(file: &str, out: &str) -> cad_engine::api::outcome::Outcome {
    let out = Path::new("target/engine-out/bom").join(out);
    let _ = std::fs::remove_dir_all(&out);
    build_file_with(&examples().join(file), &Persistent::new(), &out)
}

fn rows(bom: &[BomItemFacts]) -> Vec<(u32, &str, u32, bool, bool)> {
    bom.iter()
        .map(|i| (i.item, i.part.as_str(), i.count, i.tbd, i.volume.is_some()))
        .collect()
}

/// The headstock's five parts, as its bill lists them.
const HEADSTOCK_ROWS: [(u32, &str, u32, bool, bool); 5] = [
    (1, "housing", 1, false, true),
    (2, "lobed-shell", 2, false, true),
    (3, "lathe-spindle", 1, false, true),
    (4, "drive-cap", 1, false, true),
    (5, "nose-cap", 1, false, true),
];

/// The headstock's bill (examples/headstock.cad, since T4.6 step 0): the
/// housing, the shell twice, the spindle and the two caps; each part's
/// volume its own build's.
#[test]
fn the_headstocks_bill_lists_its_parts_with_their_volumes() {
    let o = example("headstock.cad", "headstock");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let bom = o.assembly().unwrap().bom.as_ref().expect("the bill");
    assert_eq!(rows(bom), HEADSTOCK_ROWS);
    for (i, file) in [
        "headstock-housing.cad",
        "bearing-shell.cad",
        "spindle.cad",
        "drive-cap.cad",
        "nose-cap.cad",
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(bom[i].file.as_deref(), Some(file));
        let alone = example(file, &format!("alone-{file}"))
            .kernel()
            .unwrap()
            .volume;
        assert!((bom[i].volume.unwrap() - alone).abs() < 1e-3, "{file}");
    }
    assert!(bom.iter().all(|i| i.nested.is_empty()));
}

/// From above (examples/lathe.cad), the headstock is one item, its own bill
/// nested one level, and so are the tailstock (T6.1), the carriage (T6.2),
/// the feed (T6.3) and the drive (T6.4); the spindle's pulley, a part of the
/// lathe's own, is an item with its file and no bill under it.
#[test]
fn a_sub_assembly_is_one_item_with_its_bill_nested() {
    let o = example("lathe.cad", "lathe");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let bom = o.assembly().unwrap().bom.as_ref().expect("the bill");
    assert_eq!(
        rows(bom),
        [
            (1, "lathe-bed", 1, false, true),
            (2, "headstock", 1, false, true),
            (3, "tailstock", 1, false, true),
            (4, "carriage", 1, false, true),
            (5, "feed", 1, false, true),
            (6, "drive", 1, false, true),
            (7, "drive-pulley", 1, false, true),
            (8, "drive-key", 1, false, true),
        ]
    );
    assert_eq!(bom[5].file.as_deref(), Some("drive.cad"));
    assert_eq!(bom[5].nested.len(), 3);
    assert_eq!(bom[6].file.as_deref(), Some("drive-pulley.cad"));
    assert!(bom[6].nested.is_empty());
    assert_eq!(bom[2].file.as_deref(), Some("tailstock.cad"));
    assert_eq!(bom[2].nested.len(), 4);
    assert_eq!(bom[3].file.as_deref(), Some("carriage.cad"));
    assert_eq!(bom[3].nested.len(), 3);
    assert_eq!(bom[4].file.as_deref(), Some("feed.cad"));
    assert_eq!(bom[4].nested.len(), 3);
    assert_eq!(rows(&bom[1].nested), HEADSTOCK_ROWS);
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
