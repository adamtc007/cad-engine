//! The second executor mode: the FreeCAD GUI binary renders a page as SVG or
//! PDF (template, views, dimensions), which headless FreeCAD cannot (V&S
//! Appendix A). It starts the GUI, so it runs only where `FREECAD_GUI` is set
//! (the `freecad_gui` cfg, from build.rs); otherwise the test is ignored.

use cad_engine::api::{Executor, Status, build};
use std::path::Path;

/// The cube as a third-angle projection group, front, top and right.
const CUBE: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\ncube drawing views :from front top right :scale 1:1 :at 80 mm 120 mm :as cube-views\ncube front-of cube-views front-of dimension :kind distance-x :as width\ncube right-of cube-views right-of dimension :kind distance-y :as height\n";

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
    let o = cad_engine::api::render(CUBE, out, "drawing", &png);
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
    let pdf = std::fs::read(out.join("housing.pdf")).expect("the PDF");
    assert!(pdf.starts_with(b"%PDF"));
    let png = out.join("housing.png");
    let o = cad_engine::api::render(HOUSING_DRAWING, &out.join("png"), "drawing", &png);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.rendered().is_some());
}
