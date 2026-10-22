//! The assembly drawing, built (T3.4 step 3): the headstock's links
//! projected as one shape in a third-angle group at 1:2 on an A3 sheet; a
//! balloon on each instance, its leader's tip on the instance's projected
//! centroid, its text the bill's item, the kernel's report of where it is
//! held against where the board placed it; the bill drawn as a table (a sheet
//! of cells drawn by `TechDraw::DrawViewSpreadsheet`); the centre distance of
//! the two caps' seats dimensioned between the two instances' interfaces,
//! resolved in the view as T2.4's are and measured 60. The DXF is written
//! headless (it carries the views and the dimension; TechDraw's DXF writer
//! writes no balloon and no table); SVG and PDF under the GUI. Byte-stable.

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

mod common;

use cad_engine::api::{Executor, Failure, Outcome, Persistent, Status, build_file_with};
use std::path::{Path, PathBuf};

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");
const CAP: &str = include_str!("../../../examples/bearing-cap.cad");
const HEADSTOCK: &str = include_str!("../../../examples/headstock.cad");

const DRAWING: &str = "bom
sheet :size A3 :title \"Headstock\" :number \"SH-ASM-001\" :revision \"A\" :date \"2026-10-22\" :drawn-by \"cad-engine\" :as drawing
assembly drawing views :from front right :scale 1:2 :at 100 mm 165 mm :as headstock-views
housing-1 headstock-views front-of balloon :item auto :as housing-balloon
cap-1 headstock-views front-of balloon :item auto :as cap-1-balloon
cap-2 headstock-views front-of balloon :item auto :as cap-2-balloon
spindle-1 headstock-views front-of balloon :item auto :as spindle-balloon
drawing bom-table :at 120 mm 45 mm :as parts-list
cap-1 interface seat cap-2 interface seat headstock-views front-of dimension :kind distance-y :offset -45 mm -56 mm :as seat-centres
drawing export :as dxf :to headstock.dxf
";

/// A scratch design directory holding the headstock, drawn, and its parts.
fn design(name: &str, headstock: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/assembly-drawing").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (f, src) in [
        ("spindle-housing-interfaces.cad", HOUSING),
        ("bearing-cap.cad", CAP),
        ("headstock.cad", headstock),
    ] {
        std::fs::write(dir.join(f), src).unwrap();
    }
    (dir.join("headstock.cad"), dir.join("out"))
}

fn built(name: &str, tail: &str) -> (Outcome, PathBuf) {
    let (path, out) = design(name, &format!("{HEADSTOCK}{DRAWING}{tail}"));
    let o = build_file_with(&path, &Persistent::new(), &out);
    (o, out)
}

/// Partial (the spindle is tbd) and nothing failed; each balloon where the
/// board placed it, its item the bill's; the seats' centre distance 60, the
/// board's number and the kernel's; the DXF headless.
#[test]
fn the_headstock_is_drawn_with_its_balloons_table_and_seat_dimension() {
    let (o, out) = built("drawn", "");
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let a = o.assembly().unwrap();
    let balloons: Vec<(&str, &str, u32)> = a
        .balloons
        .iter()
        .map(|b| (b.name.as_str(), b.instance.as_str(), b.item))
        .collect();
    assert_eq!(
        balloons,
        [
            ("housing-balloon", "housing-1", 1),
            ("cap-1-balloon", "cap-1", 2),
            ("cap-2-balloon", "cap-2", 2),
            ("spindle-balloon", "spindle-1", 3),
        ]
    );
    // the bubble 20 mm up and right on the sheet: 40 in the view at 1:2
    for b in &a.balloons {
        assert_eq!(b.view, "headstock-views.front");
        assert!((b.bubble[0] - b.tip[0] - 40.0).abs() < 1e-6, "{b:?}");
        assert!((b.bubble[1] - b.tip[1] - 40.0).abs() < 1e-6, "{b:?}");
    }
    // the board's tips, held against the kernel's report in the build: the
    // caps' seats 60 apart in the view, the housing between them
    let tip = |n: &str| a.balloons.iter().find(|b| b.name == n).unwrap().tip;
    assert!(tip("cap-1-balloon")[1] > tip("housing-balloon")[1]);
    assert!(tip("cap-2-balloon")[1] < tip("housing-balloon")[1]);
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "seat-centres")
        .unwrap();
    assert!(d.resolution.starts_with("resolved"), "{d:?}");
    assert_eq!(d.view_refs.len(), 2, "{d:?}");
    assert!((d.predicted.unwrap() - 60.0).abs() < 1e-6, "{d:?}");
    assert!((d.measured.unwrap() - 60.0).abs() < 1e-3, "{d:?}");
    let x = &o.exports()[0];
    assert_eq!(
        (x.of.as_str(), x.format, x.executor),
        ("drawing", "dxf", Executor::Headless)
    );
    assert!(x.bytes > 0);
    // the document holds a balloon per instance and the table, drawn from a
    // sheet of cells
    let doc = common::normalised(&out.join("Assembly.FCStd"))["Document.xml"].clone();
    for ty in [
        "TechDraw::DrawViewBalloon",
        "TechDraw::DrawViewSpreadsheet",
        "Spreadsheet::Sheet",
    ] {
        assert!(doc.contains(ty), "{ty}");
    }
    assert_eq!(doc.matches("type=\"TechDraw::DrawViewBalloon\"").count(), 4);
}

/// A tbd part with no envelope is drawn as nothing: a balloon on it has
/// nothing to point at, and says so once the views are drawn.
#[test]
fn a_balloon_on_an_instance_drawn_as_nothing_is_refused() {
    let headstock = HEADSTOCK.replace(
        "tbd part :as spindle :envelope Ø50 mm 300 mm",
        "tbd part :as spindle",
    );
    assert_ne!(headstock, HEADSTOCK);
    let (path, out) = design("nothing", &format!("{headstock}{DRAWING}"));
    let o = build_file_with(&path, &Persistent::new(), &out);
    let why: Vec<String> = o
        .failures()
        .iter()
        .filter_map(|f| {
            if let Failure::Check(p) = f {
                Some(p.iter().map(|p| p.kind.message()).collect::<Vec<_>>())
            } else {
                None
            }
        })
        .flatten()
        .collect();
    assert!(
        why.iter().any(|m| m.contains("drawn as nothing")),
        "{:?}",
        o.failures()
    );
}

/// Two builds, one document.
#[test]
fn the_drawn_headstocks_document_is_byte_stable() {
    for name in ["stable-a", "stable-b"] {
        let (o, _) = built(name, "");
        assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/assembly-drawing");
    assert_eq!(
        common::normalised(&root.join("stable-a/out/Assembly.FCStd")),
        common::normalised(&root.join("stable-b/out/Assembly.FCStd")),
    );
}

/// SVG and PDF, by the GUI: the balloons and the table drawn with the views.
#[test]
#[ignore = "starts the GUI renderer: run with --ignored"]
fn the_headstock_drawing_is_rendered_by_the_gui() {
    let (o, out) = built(
        "rendered",
        "drawing export :as svg :to headstock.svg\ndrawing export :as pdf :to headstock.pdf\n",
    );
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let made: Vec<(&str, Executor)> = o.exports().iter().map(|x| (x.format, x.executor)).collect();
    assert_eq!(
        made,
        [
            ("dxf", Executor::Headless),
            ("svg", Executor::Gui),
            ("pdf", Executor::Gui)
        ]
    );
    let svg = std::fs::read_to_string(out.join("headstock.svg")).unwrap();
    assert!(svg.len() > 1000);
}
