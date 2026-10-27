//! The second executor mode: the FreeCAD GUI binary renders a page as SVG or
//! PDF (template, views, dimensions), which headless FreeCAD cannot (V&S
//! Appendix A). It starts the GUI, so it runs only where `FREECAD_GUI` is set
//! (the `freecad_gui` cfg, from build.rs); otherwise the test is ignored.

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
    build::build,
    outcome::{Executor, Status},
};
use std::path::Path;

/// The cube as a third-angle projection group, front, top and right.
const CUBE: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\ncube drawing views :from front top right :scale 1:1 :at 80 mm 110 mm :as cube-views\ncube front-of cube-views front-of dimension :kind distance-x :as width\ncube right-of cube-views right-of dimension :kind distance-y :as height\n";

/// SVG and PDF are drawn only by the GUI's renderer, run only for them and
/// reported as such; the DXF beside them is still the headless run's.
#[test]
#[cfg_attr(not(freecad_gui), ignore = "starts the FreeCAD GUI: set FREECAD_GUI")]
fn a_sheet_exports_as_svg_and_pdf_through_the_gui_renderer() {
    let out = Path::new("target/fc-out/render-cube");
    let o = build(
        &format!(
            "{CUBE}drawing export :as svg :to cube-drawing.svg\ndrawing export :as pdf :to cube-drawing.pdf\ndrawing export :as dxf :to cube-drawing.dxf\n"
        ),
        out,
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let made: Vec<(&str, Executor)> = o.exports().iter().map(|e| (e.format, e.executor)).collect();
    assert_eq!(
        made,
        [
            ("svg", Executor::Gui),
            ("pdf", Executor::Gui),
            ("dxf", Executor::Headless)
        ]
    );
    let svg = std::fs::read_to_string(out.join("cube-drawing.svg")).expect("the SVG");
    // the views drawn, and both dimensions' text
    assert_eq!(svg.matches(">50").count(), 2, "{svg}");
    // on the A4 sheet's frame and title block (ruling 5 on cad-ref-006)
    for id in ["id=\"drawing_space_frame\"", "id=\"title_block_frame\""] {
        assert!(svg.contains(id), "{id} not in the SVG");
    }
    // the title block is blank but for the scale: nothing the template shipped
    assert!(!svg.contains("A. Nemesis") && !svg.contains("ISO 5457 template"));
    assert!(svg.contains(">1:1<"), "the scale is not in the SVG");
    let pdf = std::fs::read(out.join("cube-drawing.pdf")).expect("the PDF");
    assert!(pdf.starts_with(b"%PDF"));
}

/// `render` of a sheet: the GUI's renderer draws the page, rasterised as PNG
/// by the first tool found (rsvg-convert, cairosvg, else macOS's sips from
/// the page's PDF), and says so.
#[test]
#[cfg_attr(not(freecad_gui), ignore = "starts the FreeCAD GUI: set FREECAD_GUI")]
fn a_sheet_renders_as_a_png_through_the_gui_renderer() {
    let out = Path::new("target/fc-out/render-png");
    let _ = std::fs::remove_dir_all(out);
    let png = out.join("drawing.png");
    let design = Path::new("target/fc-out/designs").join("cube.cad");
    std::fs::create_dir_all(design.parent().unwrap()).unwrap();
    std::fs::write(&design, CUBE).unwrap();
    let o = cad_engine::api::build::render(
        &design,
        &cad_engine::api::build::Persistent::new(),
        out,
        "drawing",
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
    assert_eq!((r.of.as_str(), r.executor), ("drawing", Executor::Gui));
    let bytes = std::fs::read(&png).expect("the PNG");
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "not a PNG");
    eprintln!("rendered {r:?}");
}

const HOUSING_DRAWING: &str = include_str!("../../../examples/spindle-housing-drawing.cad");

/// Each dimension label the GUI drew, its text and its box on the page (in
/// the SVG's units, tenths of a millimetre): the `<text>` in its group, the
/// group's matrix applied to the text's box (a character about 0.6 of the
/// font size across, the line its size and a margin high).
fn label_boxes(svg: &str) -> Vec<(String, [f64; 4])> {
    let mut out = Vec::new();
    let mut matrix = None;
    for line in svg.lines() {
        if let Some(m) = line.split("transform=\"matrix(").nth(1) {
            let v: Vec<f64> = m
                .split(')')
                .next()
                .unwrap_or_default()
                .split(',')
                .filter_map(|n| n.trim().parse().ok())
                .collect();
            matrix = (v.len() == 6).then_some(v);
        }
        let Some(text) = line.split("<text").nth(1) else {
            continue;
        };
        let Some(m) = &matrix else {
            continue;
        };
        let label = text
            .split('>')
            .nth(1)
            .and_then(|t| t.split('<').next())
            .unwrap_or_default()
            .to_owned();
        let size: f64 = text
            .split("font-size=\"")
            .nth(1)
            .and_then(|t| t.split('"').next())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0.0);
        let (w, h) = (label.chars().count() as f64 * 0.6 * size + 8.0, size * 1.4);
        let corners = [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)]
            .map(|(x, y)| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]));
        let xs = corners.map(|c| c.0);
        let ys = corners.map(|c| c.1);
        let min = |v: [f64; 4]| v.into_iter().fold(f64::INFINITY, f64::min);
        let max = |v: [f64; 4]| v.into_iter().fold(f64::NEG_INFINITY, f64::max);
        out.push((label, [min(xs), min(ys), max(xs), max(ys)]));
    }
    out
}

/// The housing drawing (T2.4 step 6) as SVG and PDF by the GUI's renderer:
/// the group, the section and the six dimensions, each with its number.
#[test]
#[cfg_attr(not(freecad_gui), ignore = "starts the FreeCAD GUI: set FREECAD_GUI")]
fn the_housing_drawing_renders_as_svg_and_pdf() {
    let out = Path::new("target/fc-out/render-housing");
    let _ = std::fs::remove_dir_all(out);
    let o = build(
        &format!(
            "{HOUSING_DRAWING}drawing export :as svg :to housing.svg\ndrawing export :as pdf :to housing.pdf\n"
        ),
        out,
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let made: Vec<(&str, Executor)> = o.exports().iter().map(|e| (e.format, e.executor)).collect();
    assert_eq!(
        made,
        [
            ("dxf", Executor::Headless),
            ("svg", Executor::Gui),
            ("pdf", Executor::Gui)
        ]
    );
    let svg = std::fs::read_to_string(out.join("housing.svg")).expect("the SVG");
    for text in [">⌀40", ">120", ">80", ">60", ">50"] {
        assert!(svg.contains(text), "{text} not in the SVG");
    }
    for id in ["id=\"drawing_space_frame\"", "id=\"title_block_frame\""] {
        assert!(svg.contains(id), "{id} not in the SVG");
    }
    // each label placed by its :offset, clear of every other (ruling 1 on cad-ref-006)
    let boxes = label_boxes(&svg);
    assert_eq!(boxes.len(), 6, "{boxes:?}");
    for (i, (a, p)) in boxes.iter().enumerate() {
        for (b, q) in &boxes[i + 1..] {
            let apart = p[2] < q[0] || q[2] < p[0] || p[3] < q[1] || q[3] < p[1];
            assert!(apart, "the labels {a} {p:?} and {b} {q:?} overlap");
        }
    }
    // the title block says the drawing's title, number and scale, and nothing the template shipped
    for text in [">Spindle housing<", ">SH-001<", ">cad-engine<", ">1:2<"] {
        assert!(svg.contains(text), "{text} not in the SVG");
    }
    for shipped in [
        "A. Nemesis",
        "B. Hecate",
        "ISO 5457 template",
        "Stainless steel",
        "Component Drawing",
        "ISO 2768-m",
        "YYYY-MM-DD",
        "X / Y",
        ">DN<",
        ">AAA<",
    ] {
        assert!(!svg.contains(shipped), "{shipped} is in the SVG as shipped");
    }
    let pdf = std::fs::read(out.join("housing.pdf")).expect("the PDF");
    assert!(pdf.starts_with(b"%PDF"));
    let png = out.join("housing.png");
    let design = Path::new("target/fc-out/designs").join("housing_drawing.cad");
    std::fs::create_dir_all(design.parent().unwrap()).unwrap();
    std::fs::write(&design, HOUSING_DRAWING).unwrap();
    let o = cad_engine::api::build::render(
        &design,
        &cad_engine::api::build::Persistent::new(),
        &out.join("png"),
        "drawing",
        &png,
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.rendered().is_some());
}

/// Each file under the user's FreeCAD preferences, with when it last changed.
fn preferences() -> Vec<(std::path::PathBuf, Option<std::time::SystemTime>)> {
    fn walk(d: &Path, out: &mut Vec<(std::path::PathBuf, Option<std::time::SystemTime>)>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            }
            out.push((p.clone(), e.metadata().and_then(|m| m.modified()).ok()));
        }
    }
    let mut out = Vec::new();
    if let Some(h) = std::env::var_os("HOME") {
        walk(&Path::new(&h).join("Library/Preferences/FreeCAD"), &mut out);
    }
    out.sort();
    out
}

/// The GUI renderer runs on the pinned settings, user and system, as the
/// headless runs do (cad-asm-006 rulings 2, 3): a GUI render leaves every
/// file under the user's FreeCAD preferences as it was.
#[test]
#[cfg_attr(not(freecad_gui), ignore = "starts the FreeCAD GUI: set FREECAD_GUI")]
fn a_gui_render_leaves_the_users_preferences_as_they_were() {
    let before = preferences();
    let out = Path::new("target/fc-out/render-preferences");
    let o = build(
        &format!("{CUBE}drawing export :as svg :to cube-drawing.svg\n"),
        out,
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_eq!(
        o.exports().iter().map(|e| e.executor).collect::<Vec<_>>(),
        [Executor::Gui]
    );
    assert_eq!(preferences(), before, "the user's preferences changed");
}
