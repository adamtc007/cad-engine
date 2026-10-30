//! What a build delivers (T2.4 step 5): a solid written out as STEP, STL or
//! the kernel's document, headless; `export` and `render`, the MCP tools'
//! engine, each saying which executor did the work.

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
    build::{Persistent, build, export, render},
    outcome::{Executor, Status},
};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::path::{Path, PathBuf};

fn dir(name: &str) -> PathBuf {
    let d = Path::new("target/engine-out").join(name);
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// `source` written as the design `design.cad` in a directory of its own.
fn design(name: &str, source: &str) -> PathBuf {
    let d = Path::new("target/engine-out/designs").join(name);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("design.cad");
    std::fs::write(&p, source).unwrap();
    p
}

/// The housing: the block, its Ø40 bore, four Ø8 bolt holes on 80 × 50 in one pocket.
const HOUSING: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bored\nxy sketch bolts :at 60 mm\n  20 mm 15 mm at Ø8 mm circle\n  100 mm 15 mm at Ø8 mm circle\n  20 mm 65 mm at Ø8 mm circle\n  100 mm 65 mm at Ø8 mm circle\nend-sketch\nbolts through pocket :as holes\n";

/// `export ( solid -- ) :as step|stl|fcstd`: headless, each a file of its kind.
#[test]
fn a_solid_is_written_out_as_step_stl_and_fcstd_headless() {
    let out = dir("deliver-solid");
    let o = build(
        &format!(
            "{HOUSING}holes export :as step :to housing.step\nholes export :as stl :to housing.stl\nholes export :as fcstd :to housing.FCStd\n"
        ),
        &out,
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let made: Vec<(&str, &str, &str, Executor)> = o
        .exports()
        .iter()
        .map(|e| (e.of.as_str(), e.format, e.path.as_str(), e.executor))
        .collect();
    assert_eq!(
        made,
        [
            ("holes", "step", "housing.step", Executor::Headless),
            ("holes", "stl", "housing.stl", Executor::Headless),
            ("holes", "fcstd", "housing.FCStd", Executor::Headless),
        ]
    );
    let read = |f: &str| std::fs::read(out.join(f)).expect(f);
    assert!(String::from_utf8_lossy(&read("housing.step")).starts_with("ISO-10303-21;"));
    // a binary STL: an 80-byte header, then the count of its triangles
    let stl = read("housing.stl");
    let triangles = u32::from_le_bytes([stl[80], stl[81], stl[82], stl[83]]);
    assert_eq!(stl.len(), 84 + 50 * triangles as usize, "not a binary STL");
    assert!(read("housing.FCStd").starts_with(b"PK"), "not a zip");
}

/// A sheet is written as a drawing, a solid as a model: the other way round
/// is refused at check, C0053.
#[test]
fn a_sheet_is_not_written_as_a_model_nor_a_solid_as_a_drawing() {
    let lexicon = Lexicon::base().expect("lexicon");
    for tail in [
        "holes export :as dxf :to housing.dxf\n",
        "sheet :size A4 :as drawing\ndrawing export :as step :to drawing.step\n",
    ] {
        let r = check(&format!("{HOUSING}{tail}"), &lexicon);
        let codes: Vec<&str> = r.problems().iter().map(|p| p.kind.code()).collect();
        assert_eq!(codes, ["C0053"], "{tail}: {:?}", r.problems());
    }
}

/// `export` (the MCP tool's engine): the finished part, the last feature, as
/// the format asked; a sheet format needs the one sheet.
#[test]
fn export_writes_the_finished_part_or_the_one_sheet() {
    let out = dir("deliver-export");
    let o = export(
        &design("housing", HOUSING),
        &Persistent::new(),
        &out,
        None,
        &[("step", "design.step")],
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let e = o.exports().last().expect("an export");
    assert_eq!(
        (e.of.as_str(), e.format, e.executor),
        ("holes", "step", Executor::Headless)
    );
    assert!(out.join("design.step").is_file());
    let o = export(
        &design("housing", HOUSING),
        &Persistent::new(),
        &dir("deliver-export-nosheet"),
        None,
        &[("dxf", "design.dxf")],
    );
    assert_eq!(o.status(), Status::Failed);
    assert!(
        format!("{:?}", o.failures()).contains("no sheet"),
        "{:?}",
        o.failures()
    );
}

/// T6.7 step 1 (`cad-mcp render`): a source of two sheets writes the one
/// named, in each format asked, from the one build; unnamed, or named for
/// no sheet, it is refused.
#[test]
fn export_writes_the_sheet_named_in_each_format_from_one_build() {
    let two = format!(
        "{HOUSING}sheet :size A4 :as plan-sheet\nholes plan-sheet views :from top :scale 1:2 :at 100 mm 120 mm :as plan\nsheet :size A4 :as front-sheet\nholes front-sheet views :from front :scale 1:2 :at 100 mm 120 mm :as front\n"
    );
    let path = design("housing-two-sheets", &two);
    let out = dir("deliver-export-named");
    let o = export(
        &path,
        &Persistent::new(),
        &out,
        Some("front-sheet"),
        &[("dxf", "front.dxf"), ("dxf", "again.dxf")],
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let made: Vec<(&str, &str)> = o
        .exports()
        .iter()
        .map(|e| (e.of.as_str(), e.path.as_str()))
        .collect();
    assert_eq!(
        made,
        [("front-sheet", "front.dxf"), ("front-sheet", "again.dxf")]
    );
    assert!(out.join("front.dxf").is_file() && out.join("again.dxf").is_file());
    for (sheet, says) in [
        (None, "more than one sheet"),
        (Some("nowhere"), "no sheet named `nowhere`"),
    ] {
        let o = export(
            &path,
            &Persistent::new(),
            &dir("deliver-export-unnamed"),
            sheet,
            &[("dxf", "x.dxf")],
        );
        assert_eq!(o.status(), Status::Failed);
        assert!(
            format!("{:?}", o.failures()).contains(says),
            "{:?}",
            o.failures()
        );
    }
}

/// `render` (the MCP tool's engine) of a view: its own projection, drawn
/// headless, rasterised by the first tool found, a PNG.
#[test]
fn render_draws_a_view_headless_as_a_png() {
    let out = dir("deliver-render-view");
    let png = out.join("plan.png");
    let o = render(
        &design(
            "housing-plan",
            &format!(
                "{HOUSING}sheet :size A4 :as drawing\nholes drawing views :from top :scale 1:2 :at 100 mm 120 mm :as plan\n"
            ),
        ),
        &Persistent::new(),
        &out,
        "plan.top",
        &png,
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let r = o.rendered().expect("a picture");
    assert_eq!(
        (r.of.as_str(), r.executor),
        ("plan.top", Executor::Headless)
    );
    let bytes = std::fs::read(&png).expect("the PNG");
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "not a PNG");
    assert_eq!(r.bytes, bytes.len() as u64);
    eprintln!("rendered {r:?}");
    // a name that is no sheet or view is refused
    let o = render(
        &design("housing", HOUSING),
        &Persistent::new(),
        &dir("deliver-render-none"),
        "nowhere",
        &png,
    );
    assert_eq!(o.status(), Status::Failed);
}

/// cad-core-003 ruling 2: `export` and `render` read what a design names
/// (its library here, `library "shop.cad"`) relative to the design's file,
/// as `build_file` does, wherever they are run from.
#[test]
fn export_and_render_read_what_a_design_names_beside_its_file() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/spindle-housing-shop.cad");
    let o = export(
        &path,
        &Persistent::new(),
        &dir("deliver-export-library"),
        None,
        &[("step", "design.step")],
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(Path::new("target/engine-out/deliver-export-library/design.step").is_file());
    let out = dir("deliver-render-library");
    let o = render(
        &path,
        &Persistent::new(),
        &out,
        "nowhere",
        &out.join("x.png"),
    );
    // built from beside its file: refused only for the name, no sheet or view
    assert!(
        format!("{:?}", o.failures()).contains("no sheet or view named `nowhere`"),
        "{:?}",
        o.failures()
    );
}
