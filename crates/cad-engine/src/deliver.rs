//! What a build delivers beyond its report: the design written out as a file
//! (`export`), and drawn as a picture (`render`), each through the executor
//! it needs and saying which (V&S Appendix A: a page as SVG or PDF is the
//! GUI's renderer's; everything else is headless).

use cad_board::api::core::Ops;
use std::path::Path;

use cad_board::api::drawing::{SheetId, ViewId};
use cad_freecad::api::{Picture, render_png};
use cad_lower::api::lower::object_name;
use cad_vocab::api::{check::check, lexicon::Lexicon, program::Item};

use crate::build::{base_of, build_in, failed_without_a_check, read_design};
use crate::kernel::Kernel;
use crate::outcome::{Executor, Failure, Outcome, RenderFacts, Status};

/// Build the design at `path` in `out_dir` (the parts, libraries and imports
/// it names read relative to it, cad-core-003 ruling 2) and write it out as
/// `format` to `file`, inside `out_dir`: a solid format (step, stl, fcstd) writes the
/// finished part, the history's last feature; a sheet format (dxf, svg, pdf)
/// the source's one sheet. The export is the `export` word, run on the
/// source with it appended (in memory: the source file is not touched), so it
/// is checked, built and reported as any word is; its facts are the outcome's
/// last export. Built with `kernel` (one held across calls, as the MCP
/// server holds its worker).
pub fn export(
    path: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
    format: &str,
    file: &str,
) -> Outcome {
    let source = match read_design(path) {
        Ok(s) => s,
        Err(o) => return *o,
    };
    let source = source.as_str();
    let refused = |detail: String| {
        failed_without_a_check(vec![Failure::Export {
            path: file.to_owned(),
            executor: Executor::Headless,
            detail,
        }])
    };
    let lexicon = match Lexicon::base() {
        Ok(l) => l,
        Err(e) => return failed_without_a_check(vec![Failure::Lexicon(format!("{e:?}"))]),
    };
    let r = check(source, &lexicon);
    let target = match format {
        "step" | "stl" | "fcstd" => r
            .program()
            .items()
            .iter()
            .rev()
            .find_map(|i| match i {
                Item::Feature(f) => Some(f.label().to_owned()),
                Item::Sketch(_) => None,
            })
            .ok_or_else(|| "there is no solid to write out".to_owned()),
        "dxf" | "svg" | "pdf" => match r.board().iter::<SheetId>().as_slice() {
            [one] => r
                .board()
                .get(*one)
                .map(|s| s.name().to_owned())
                .ok_or_else(|| "the sheet is not on the board".to_owned()),
            [] => Err("there is no sheet to write out".to_owned()),
            _ => Err("there is more than one sheet: export it in the source, by name".to_owned()),
        },
        other => Err(format!(
            "`{other}` is not a format: a sheet is written as dxf, svg or pdf, a solid as step, stl or fcstd"
        )),
    };
    match target {
        Ok(target) => build_in(
            &format!("{source}\n{target} export :as {format} :to {file}\n"),
            base_of(path),
            kernel,
            out_dir,
        ),
        Err(detail) => refused(detail),
    }
}

/// Build the design at `path` in `out_dir` (what it names read relative to
/// it) and draw the sheet or view `name` as a PNG at
/// `png`: a sheet by the GUI's renderer, a view by its own projection,
/// headless. The outcome is the build's, with the picture's facts; a name
/// that is neither, or a picture not drawn, fails it. Built with `kernel`.
pub fn render(path: &Path, kernel: &dyn Kernel, out_dir: &Path, name: &str, png: &Path) -> Outcome {
    let mut o = match read_design(path) {
        Ok(source) => build_in(&source, base_of(path), kernel, out_dir),
        Err(o) => return *o,
    };
    if !matches!(o.status, Status::Built | Status::Partial) {
        return o;
    }
    let board = &o.board;
    let sheet = board
        .iter::<SheetId>()
        .into_iter()
        .filter_map(|s| board.get(s))
        .any(|s| s.name() == name);
    let view = board
        .iter::<ViewId>()
        .into_iter()
        .filter_map(|v| board.get(v))
        .any(|v| v.name() == name);
    let (what, executor) = match (sheet, view) {
        (true, _) => {
            // what the page must have drawn: its views, and each dimension the
            // build drew in one of them
            let on: Vec<&str> = board
                .iter::<ViewId>()
                .into_iter()
                .filter_map(|v| board.get(v))
                .filter(|v| board.get(v.sheet()).is_some_and(|s| s.name() == name))
                .map(|v| v.name())
                .collect();
            let page = Picture::Page {
                page: object_name(name),
                views: on.iter().map(|v| object_name(v)).collect(),
                dims: o
                    .dimensions
                    .iter()
                    .filter(|d| d.text.is_some() && on.contains(&d.view.as_str()))
                    .map(|d| object_name(&d.name))
                    .collect(),
            };
            (page, Executor::Gui)
        }
        (false, true) => {
            // an Ambiguous reference's candidates ballooned where each is
            // in the view (V&S Selection, layer 3)
            let marks = o
                .candidates
                .iter()
                .filter_map(|c| c.mark(name).map(|p| (c.letter().to_owned(), p)))
                .collect();
            let scale = board
                .iter::<ViewId>()
                .into_iter()
                .filter_map(|v| board.get(v))
                .find(|v| v.name() == name)
                .map_or(1.0, |v| v.scale());
            (
                Picture::View {
                    view: object_name(name),
                    marks,
                    scale,
                },
                Executor::Headless,
            )
        }
        (false, false) => {
            o.status = Status::Failed;
            o.failures.push(Failure::Export {
                path: png.to_string_lossy().into_owned(),
                executor: Executor::Headless,
                detail: format!("there is no sheet or view named `{name}`"),
            });
            return o;
        }
    };
    match render_png(&out_dir.join("Part.FCStd"), &what, png) {
        Ok(r) => {
            o.rendered = Some(RenderFacts {
                of: name.to_owned(),
                png: png.to_path_buf(),
                executor: if r.gui { Executor::Gui } else { executor },
                rasteriser: r.rasteriser,
                retried: r.retried,
                bytes: r.bytes,
            });
        }
        Err(e) => {
            o.status = Status::Failed;
            o.failures.push(Failure::Export {
                path: png.to_string_lossy().into_owned(),
                executor,
                detail: e.to_string(),
            });
        }
    }
    o
}
