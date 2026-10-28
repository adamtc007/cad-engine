//! `cad-mcp render <design> --sheet <name> --out <path>` (T6.7 step 1): a
//! sheet of a design drawn by the GUI's renderer as SVG and PDF, both from the
//! one build, written beside each other at `<path>` with its extension `.svg`
//! and `.pdf`. The page is the `export` word's, so its balloons' bubbles are
//! read back filled as at check-exit's renderer (cad-asm-006): a page drawn
//! with one unfilled is a failure here, never a picture. A design of
//! alternatives (`variant`, T7.2) draws the sheet once per variant, each at
//! `<path>-<variant>` beside the others.

use cad_engine::api::{
    build::{Persistent, export},
    outcome::Status,
};
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: cad-mcp render <design.cad> --sheet <name> --out <path[.svg|.pdf]>";

/// The arguments: the design, the sheet and where to write, or `None`.
fn parse(args: &[String]) -> Option<(PathBuf, String, PathBuf)> {
    let (mut design, mut sheet, mut out) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sheet" => sheet = Some(it.next()?.clone()),
            "--out" => out = Some(PathBuf::from(it.next()?)),
            _ if design.is_none() && !a.starts_with("--") => design = Some(PathBuf::from(a)),
            _ => return None,
        }
    }
    Some((design?, sheet?, out?))
}

/// `render …`: the exit status, 0 when both files are written, 1 when the
/// build or a page fails, 2 for a usage error.
pub(crate) fn run(args: &[String]) -> i32 {
    let Some((design, sheet, out)) = parse(args) else {
        eprintln!("{USAGE}");
        return 2;
    };
    let design = std::path::absolute(&design).unwrap_or(design);
    let dir = std::env::temp_dir().join(format!("cad-mcp-render-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let o = export(
        &design,
        &Persistent::new(),
        &dir,
        Some(&sheet),
        &[("svg", "sheet.svg"), ("pdf", "sheet.pdf")],
    );
    let status = if o.status() == Status::Failed {
        for f in o.failures() {
            eprintln!("render: {f:?}");
        }
        eprintln!("render: {}: {:?}", design.display(), o.status());
        1
    } else {
        let names: Vec<String> = o.variants().iter().map(|(n, _)| n.clone()).collect();
        match pages(&out, &names).iter().try_for_each(|(from, svg, pdf)| {
            copy(&dir.join(from), &[("sheet.svg", svg), ("sheet.pdf", pdf)])
        }) {
            Ok(()) => {
                for e in o.exports() {
                    println!(
                        "render: {} as {} by the {:?} executor, {} bytes",
                        e.of, e.format, e.executor, e.bytes
                    );
                }
                for (_, svg, pdf) in pages(&out, &names) {
                    println!(
                        "render: {:?}; wrote {} and {}",
                        o.status(),
                        svg.display(),
                        pdf.display()
                    );
                }
                0
            }
            Err(e) => {
                eprintln!("render: {e}");
                1
            }
        }
    };
    let _ = std::fs::remove_dir_all(&dir);
    status
}

/// Where each page is drawn and written: the design's own, or each
/// variant's, from the directory its build wrote into to `<out>-<variant>`.
fn pages(out: &Path, variants: &[String]) -> Vec<(PathBuf, PathBuf, PathBuf)> {
    if variants.is_empty() {
        return vec![(
            PathBuf::new(),
            out.with_extension("svg"),
            out.with_extension("pdf"),
        )];
    }
    let stem = out.with_extension("");
    variants
        .iter()
        .map(|v| {
            let at = PathBuf::from(format!("{}-{v}", stem.display()));
            (
                PathBuf::from(format!("variant-{v}")),
                at.with_extension("svg"),
                at.with_extension("pdf"),
            )
        })
        .collect()
}

fn copy(dir: &Path, files: &[(&str, &Path)]) -> Result<(), String> {
    for (from, to) in files {
        if let Some(parent) = to.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::copy(dir.join(from), to)
            .map_err(|e| format!("cannot write {}: {e}", to.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A design of alternatives draws its sheet once per variant (T7.2).
    #[test]
    fn a_design_of_variants_writes_a_page_for_each() {
        let p = pages(
            Path::new("sheets/ga.svg"),
            &["huron".to_owned(), "direct-mount".to_owned()],
        );
        assert_eq!(
            p,
            [
                (
                    PathBuf::from("variant-huron"),
                    PathBuf::from("sheets/ga-huron.svg"),
                    PathBuf::from("sheets/ga-huron.pdf")
                ),
                (
                    PathBuf::from("variant-direct-mount"),
                    PathBuf::from("sheets/ga-direct-mount.svg"),
                    PathBuf::from("sheets/ga-direct-mount.pdf")
                ),
            ]
        );
        assert_eq!(
            pages(Path::new("ga.svg"), &[]),
            [(
                PathBuf::new(),
                PathBuf::from("ga.svg"),
                PathBuf::from("ga.pdf")
            )]
        );
    }

    #[test]
    fn the_arguments_name_a_design_a_sheet_and_where_to_write() {
        let args = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(
            parse(&args(
                "examples/lathe.cad --sheet drawing --out demos/lathe/ga.svg"
            )),
            Some((
                PathBuf::from("examples/lathe.cad"),
                "drawing".to_owned(),
                PathBuf::from("demos/lathe/ga.svg")
            ))
        );
        for bad in [
            "examples/lathe.cad --out x.svg",
            "examples/lathe.cad --sheet drawing",
            "--sheet drawing --out x.svg",
            "a.cad b.cad --sheet s --out x",
            "a.cad --sheet",
        ] {
            assert_eq!(parse(&args(bad)), None, "{bad}");
        }
    }
}
