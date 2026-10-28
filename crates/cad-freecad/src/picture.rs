//! A picture of a design, as a PNG: a page drawn by the GUI's renderer, or
//! one view's own projection drawn headless (TechDraw's hidden-line removal,
//! `viewPartAsSvg`). FreeCAD's GUI writes a page only as SVG or PDF, so the
//! PNG is rasterised from one of them by the first of these found on the
//! machine: `rsvg-convert`, `cairosvg` (from the SVG), then macOS's own
//! `sips` (from a page's PDF) or Quick Look's `qlmanage` (from a view's SVG).
//! The tools are named here only (rule 8).

use crate::emit::emitln;
use crate::run::{RETRY_PAUSE_MS, RunError, facts_of, run_gui, run_headless, settled};
use std::path::{Path, PathBuf};
use std::process::Command;

/// What to draw: a page, or one view, by the label the build gave its kernel
/// object (an item of a projection group is named by its group, and labelled).
/// A page names the views and dimensions on it, which the GUI must have drawn
/// before the page is written. A view may carry marks: a candidate's letter
/// ballooned where it is in the view (its own coordinates, unscaled, about
/// the centre it is drawn about), the view drawn at `scale`.
#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Page {
        page: String,
        views: Vec<String>,
        dims: Vec<String>,
    },
    View {
        view: String,
        marks: Vec<(String, [f64; 2])>,
        scale: f64,
    },
}

/// What was drawn: by the GUI's renderer or headless, rasterised by which
/// tool, and how many bytes of PNG; whether the GUI needed a second, longer
/// settle to draw the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    pub gui: bool,
    pub retried: bool,
    pub rasteriser: &'static str,
    pub bytes: u64,
}

/// An executable on `PATH`, or in `/usr/bin` where macOS keeps its own.
fn found(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain([PathBuf::from("/usr/bin")])
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

fn ran(cmd: &mut Command, tool: &str) -> Result<(), RunError> {
    let out = cmd.output().map_err(RunError::Launch)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(RunError::Incomplete(format!(
            "{tool}: {}",
            String::from_utf8_lossy(&out.stderr)
        )))
    }
}

/// Rasterise an SVG with `rsvg-convert` or `cairosvg`, if either is found.
fn from_svg(svg: &Path, png: &Path) -> Option<Result<&'static str, RunError>> {
    if let Some(rsvg) = found("rsvg-convert") {
        let done = ran(
            Command::new(rsvg).arg("-o").arg(png).arg(svg),
            "rsvg-convert",
        );
        return Some(done.map(|()| "rsvg-convert"));
    }
    let cairo = found("cairosvg")?;
    let done = ran(Command::new(cairo).arg(svg).arg("-o").arg(png), "cairosvg");
    Some(done.map(|()| "cairosvg"))
}

/// Draw `what` of the document `fcstd` (saved by a build) as a PNG at `png`.
/// Working files go beside the document.
pub fn render_png(fcstd: &Path, what: &Picture, png: &Path) -> Result<Rendered, RunError> {
    let fcstd = std::fs::canonicalize(fcstd).map_err(RunError::Io)?;
    let dir = fcstd
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let _ = std::fs::remove_file(png);
    let (gui, retried, rasteriser) = match what {
        Picture::Page { page, views, dims } => {
            let (svg, pdf) = (dir.join("picture.svg"), dir.join("picture.pdf"));
            let (script, result) = (dir.join("picture.py"), dir.join("picture.txt"));
            let forget = || {
                let _ = std::fs::remove_file(&svg);
                let _ = std::fs::remove_file(&pdf);
            };
            let attempt = |retry: bool| {
                forget();
                let pause_ms = if retry { RETRY_PAUSE_MS } else { 0 };
                let py = page_script(&fcstd, page, views, dims, &svg, &pdf, &result, pause_ms);
                std::fs::write(&script, py).map_err(RunError::Io)?;
                run_gui(&script, &result)
            };
            let report = settled(attempt, forget)?;
            let retried = report.contains_key("render.retried");
            let rasteriser = match from_svg(&svg, png) {
                Some(r) => r?,
                None => {
                    let sips = found("sips").ok_or_else(|| {
                        RunError::Incomplete(
                            "no rasteriser found: rsvg-convert, cairosvg or sips".to_owned(),
                        )
                    })?;
                    ran(
                        Command::new(sips)
                            .args(["-s", "format", "png"])
                            .arg(&pdf)
                            .arg("--out")
                            .arg(png),
                        "sips",
                    )?;
                    "sips"
                }
            };
            (true, retried, rasteriser)
        }
        Picture::View { view, marks, scale } => {
            let (fragment, svg) = (dir.join("picture.fragment"), dir.join("picture.svg"));
            let script = dir.join("picture.py");
            let py = view_script(&fcstd, view, &fragment, &facts_of(&script));
            std::fs::write(&script, py).map_err(RunError::Io)?;
            run_headless(&script)?;
            let g = std::fs::read_to_string(&fragment).map_err(RunError::Io)?;
            let ballooned = format!("{g}{}", balloons(marks, *scale));
            std::fs::write(&svg, standalone(&ballooned)).map_err(RunError::Io)?;
            let rasteriser = match from_svg(&svg, png) {
                Some(r) => r?,
                None => {
                    let ql = found("qlmanage").ok_or_else(|| {
                        RunError::Incomplete(
                            "no rasteriser found: rsvg-convert, cairosvg or qlmanage".to_owned(),
                        )
                    })?;
                    ran(
                        Command::new(ql)
                            .args(["-t", "-s", "1024", "-o"])
                            .arg(&dir)
                            .arg(&svg),
                        "qlmanage",
                    )?;
                    std::fs::rename(dir.join("picture.svg.png"), png).map_err(RunError::Io)?;
                    "qlmanage"
                }
            };
            (false, false, rasteriser)
        }
    };
    let bytes = std::fs::metadata(png).map(|m| m.len()).unwrap_or(0);
    if bytes == 0 {
        return Err(RunError::Incomplete("no PNG was written".to_owned()));
    }
    Ok(Rendered {
        gui,
        retried,
        rasteriser,
        bytes,
    })
}

/// The GUI renderer's script: open the document, open the page's view so the
/// GUI draws it, write it as SVG and PDF, and quit whatever happens.
#[allow(clippy::too_many_arguments)]
fn page_script(
    fcstd: &Path,
    page: &str,
    views: &[String],
    dims: &[String],
    svg: &Path,
    pdf: &Path,
    result: &Path,
    pause_ms: u32,
) -> String {
    let mut s = String::new();
    let w = &mut s;
    emitln!(
        w,
        "import FreeCAD as App, FreeCADGui as Gui, TechDrawGui, os"
    );
    emitln!(w, "from PySide import QtWidgets, QtCore");
    emitln!(w, "out = open({:?}, 'w')", result.to_string_lossy());
    emitln!(
        w,
        "def R(k, v): out.write(f\"RESULT {{k}}={{v}}\\n\"); out.flush()"
    );
    emitln!(w, "try:");
    emitln!(
        w,
        "    doc = App.openDocument({:?})",
        fcstd.to_string_lossy()
    );
    emitln!(w, "    doc.recompute()");
    emitln!(w, "    p = doc.getObjectsByLabel('{page}')[0]");
    emitln!(w, "    p.ViewObject.doubleClicked()");
    crate::emit::settle(w, pause_ms);
    crate::emit::settled_report(w, views, dims);
    emitln!(
        w,
        "    TechDrawGui.exportPageAsSvg(p, {:?})",
        svg.to_string_lossy()
    );
    emitln!(
        w,
        "    TechDrawGui.exportPageAsPdf(p, {:?})",
        pdf.to_string_lossy()
    );
    emitln!(w, "    R('render.mode', 'gui')");
    emitln!(w, "    R('done', True)");
    emitln!(w, "finally:");
    emitln!(w, "    out.close()");
    emitln!(w, "    os._exit(0)");
    s
}

/// The headless script: open the document and write the view's own
/// projection, its visible edges as SVG paths about its centre.
fn view_script(fcstd: &Path, view: &str, fragment: &Path, facts: &Path) -> String {
    let mut s = String::new();
    let w = &mut s;
    emitln!(w, "import FreeCAD as App, TechDraw");
    emitln!(w, "doc = App.openDocument({:?})", fcstd.to_string_lossy());
    emitln!(w, "doc.recompute()");
    emitln!(
        w,
        "open({:?}, 'w').write(TechDraw.viewPartAsSvg(doc.getObjectsByLabel('{view}')[0]))",
        fragment.to_string_lossy()
    );
    emitln!(
        w,
        "open({:?}, 'w').write('RESULT done=True\\n')",
        facts.to_string_lossy()
    );
    s
}

/// Each mark as a balloon: a circle with its letter, where the mark is in
/// the view as its SVG draws it (scaled, and y down: the kernel's view
/// coordinates have y up).
fn balloons(marks: &[(String, [f64; 2])], scale: f64) -> String {
    if marks.is_empty() {
        return String::new();
    }
    let mut g = String::from(
        "<g id=\"candidates\" stroke=\"#c00000\" stroke-width=\"0.5\" font-family=\"sans-serif\">\n",
    );
    for (letter, [x, y]) in marks {
        let (cx, cy) = (x * scale, -y * scale);
        let _ = std::fmt::Write::write_fmt(
            &mut g,
            format_args!(
                "<circle id=\"candidate-{letter}\" cx=\"{cx:.3}\" cy=\"{cy:.3}\" r=\"4\" fill=\"#ffffff\"/><text x=\"{cx:.3}\" y=\"{:.3}\" font-size=\"5\" text-anchor=\"middle\" fill=\"#c00000\" stroke=\"none\">{letter}</text>\n",
                cy + 1.75
            ),
        );
    }
    g.push_str("</g>\n");
    g
}

/// The view's SVG group made a document of its own: square about the view's
/// centre, as far out as its paths reach and a tenth more, on white.
fn standalone(group: &str) -> String {
    let reach = group
        .split("d=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .flat_map(|d| {
            d.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
                .filter_map(|n| n.parse::<f64>().ok())
                .collect::<Vec<_>>()
        })
        .fold(0.0_f64, |m, v| m.max(v.abs()));
    let r = (reach * 1.1).max(1.0);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1024\" height=\"1024\" viewBox=\"{} {} {} {}\">\n<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#ffffff\"/>\n{group}</svg>\n",
        -r,
        -r,
        2.0 * r,
        2.0 * r,
        -r,
        -r,
        2.0 * r,
        2.0 * r
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_views_group_is_made_a_square_document_about_its_centre() {
        let g = "<g fill=\"none\">\n<path id= \"1\" d=\" M -25 25 L -25 -25 \" />\n<path id= \"2\" d=\" M 60 30 L 60 -30 \" />\n</g>\n";
        let s = standalone(g);
        assert!(
            s.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
            "{s}"
        );
        assert!(s.contains("viewBox=\"-66 -66 132 132\""), "{s}");
        assert!(s.contains(g));
    }
}
