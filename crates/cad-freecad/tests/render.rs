//! The second executor mode: the FreeCAD GUI binary renders a page as SVG or
//! PDF (template, views, dimensions), which headless FreeCAD cannot (V&S
//! Appendix A). It starts the GUI, so it runs only where `FREECAD_GUI` is set
//! (the `freecad_gui` cfg, from build.rs); otherwise the test is ignored.

use cad_engine::api::{Executor, Status, build};
use std::path::Path;

const CUBE: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\ncube drawing view :from front :scale 1:1 :at 80 mm 150 mm :as front-view\ncube drawing view :from top :scale 1:1 :at 80 mm 60 mm :as top-view\ncube drawing view :from right :scale 1:1 :at 180 mm 150 mm :as right-view\ncube front-of front-view dimension :kind distance-x :as width\ncube right-of right-view dimension :kind distance-y :as height\n";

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
