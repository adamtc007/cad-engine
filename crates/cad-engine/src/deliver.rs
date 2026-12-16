//! What a build delivers beyond its report: the design written out as a file
//! (`export`), and drawn as a picture (`render`), each through the executor
//! it needs and saying which (V&S Appendix A: a page as SVG or PDF is the
//! GUI's renderer's; everything else is headless).

use cad_board::api::core::Ops;
use std::path::Path;

use cad_board::api::drawing::{MarkId, MarkKind, SheetId, ViewId};
use cad_freecad::api::{Picture, render_png};
use cad_lower::api::lower::object_name;
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
    program::Item,
};

use crate::build::{base_of, build_in, build_in_with_options, failed_without_a_check, read_design};
use crate::outcome::{Executor, Failure, Outcome, RenderFacts, Status};
use cad_document::api::kernel::Kernel;

/// Build the design at `path` in `out_dir` (the parts, libraries and imports
/// it names read relative to it, cad-core-003 ruling 2) and write it out as
/// each `(format, file)` of `files`, inside `out_dir`, from the one build: a
/// solid format (step, stl, fcstd) writes the finished part, the history's
/// last feature; a sheet format (dxf, svg, pdf) the sheet named `sheet`, or
/// the source's one sheet where none is named. The export is the `export`
/// word, run on the source with it appended (in memory: the source file is
/// not touched), so it is checked, built and reported as any word is (a page
/// by the GUI's renderer with its balloons' fill read back, cad-asm-006); its
/// facts are the outcome's exports, in `files`' order. Built with `kernel`
/// (one held across calls, as the MCP server holds its worker).
pub fn export(
    path: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
    sheet: Option<&str>,
    files: &[(&str, &str)],
) -> Outcome {
    let source = match read_design(path) {
        Ok(s) => s,
        Err(o) => return *o,
    };
    let source = source.as_str();
    let refused = |file: &str, detail: String| {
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
    let mut words = String::new();
    for (format, file) in files {
        match target(&r, sheet, format) {
            Ok(target) => words.push_str(&format!("{target} export :as {format} :to {file}\n")),
            Err(detail) => return refused(file, detail),
        }
    }
    if words.is_empty() {
        return refused("", "there is nothing to write out".to_owned());
    }
    // an options table (T7.5, cad-core-029-R5) is filled from every
    // configuration's facts, known only once each is built: the design is
    // built first, as any build of it is (its runs the store's), and its
    // configurations' facts are the table's rows in the build that exports
    // a page builds only what it draws (T7 exit, ruled on cad-core-030-R2):
    // only a table on a sheet this call writes out asks for the facts
    let written: Vec<String> = files
        .iter()
        .filter(|(format, _)| matches!(*format, "dxf" | "svg" | "pdf"))
        .filter_map(|(format, _)| target(&r, sheet, format).ok())
        .collect();
    let tabled = r
        .board()
        .iter::<MarkId>()
        .into_iter()
        .filter_map(|m| r.board().get(m))
        .filter(|m| *m.kind() == MarkKind::Options)
        .filter_map(|m| r.board().get(m.sheet()))
        .any(|s| written.iter().any(|w| w == s.name()));
    if tabled {
        let facts = build_in(
            source,
            base_of(path),
            kernel,
            &out_dir.join("options-facts"),
        );
        return build_in_with_options(
            &format!("{source}\n{words}"),
            base_of(path),
            kernel,
            out_dir,
            &facts,
        );
    }
    build_in(
        &format!("{source}\n{words}"),
        base_of(path),
        kernel,
        out_dir,
    )
}

/// What `export` writes as `format`: the finished part's label, or the sheet's.
fn target(r: &Report, sheet: Option<&str>, format: &str) -> Result<String, String> {
    match (format, sheet) {
        ("step" | "stl" | "fcstd" | "native", _) => r
            .program()
            .items()
            .iter()
            .rev()
            .find_map(|i| match i {
                Item::Feature(f) => Some(f.label().to_owned()),
                Item::Sketch(_) => None,
            })
            .ok_or_else(|| "there is no solid to write out".to_owned()),
        ("dxf" | "svg" | "pdf", Some(name)) => r
            .board()
            .iter::<SheetId>()
            .into_iter()
            .filter_map(|s| r.board().get(s))
            .any(|s| s.name() == name)
            .then(|| name.to_owned())
            .ok_or_else(|| format!("there is no sheet named `{name}`")),
        ("dxf" | "svg" | "pdf", None) => match r.board().iter::<SheetId>().as_slice() {
            [one] => r
                .board()
                .get(*one)
                .map(|s| s.name().to_owned())
                .ok_or_else(|| "the sheet is not on the board".to_owned()),
            [] => Err("there is no sheet to write out".to_owned()),
            _ => Err("there is more than one sheet: name the one to write out".to_owned()),
        },
        (other, _) => Err(format!(
            "`{other}` is not a format: a sheet is written as dxf, svg or pdf, a solid as step, stl or native"
        )),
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
    // a design that missed its brief is drawn: refinement needs to see it
    if !matches!(o.status, Status::Built | Status::Partial | Status::Breached) {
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
