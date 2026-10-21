//! AGENTS rule 8: FreeCAD is reached only through `cad-freecad`. No other
//! crate names the kernel or its scripting language in an identifier or a
//! string (comments are exempt). A scan of every other crate's sources,
//! tests and manifest.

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

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 2] = ["freecad", "python"];

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "target" && name != "golden" {
                files(&p, out);
            }
        } else if matches!(
            p.extension().and_then(|x| x.to_str()),
            Some("rs" | "toml" | "dsl" | "cad")
        ) {
            out.push(p);
        }
    }
}

/// The code of a line: everything before a `//` that is not inside a string.
fn code(line: &str) -> &str {
    let mut in_str = false;
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'/' if !in_str && b.get(i + 1) == Some(&b'/') => return &line[..i],
            _ => {}
        }
        i += 1;
    }
    line
}

#[test]
fn only_cad_freecad_names_the_kernel() {
    let crates = Path::new("..");
    let mut hits = Vec::new();
    for c in fs::read_dir(crates).expect("crates dir").flatten() {
        if c.file_name() == "cad-freecad" || !c.path().is_dir() {
            continue;
        }
        let mut fs_ = Vec::new();
        files(&c.path(), &mut fs_);
        for f in fs_ {
            let text = fs::read_to_string(&f).unwrap_or_default();
            for (n, line) in text.lines().enumerate() {
                let c = if f.extension().is_some_and(|x| x == "toml") {
                    line.split('#').next().unwrap_or("")
                } else {
                    code(line)
                };
                // the gateway's own name is how the others reach the kernel
                let lower = c
                    .to_lowercase()
                    .replace("cad-freecad", "")
                    .replace("cad_freecad", "");
                if FORBIDDEN.iter().any(|w| lower.contains(w)) {
                    hits.push(format!("{}:{}: {}", f.display(), n + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "the kernel is named outside cad-freecad:\n{}",
        hits.join("\n")
    );
}

/// The scan does see strings: a mention in a string literal is a hit. The
/// gateway crate's name is not: depending on `cad-freecad` is the way in.
#[test]
fn the_scan_reads_strings_and_skips_comments() {
    assert_eq!(code("let a = 1; // FreeCAD"), "let a = 1; ");
    assert!(code("let a = \"FreeCAD // x\";").contains("FreeCAD"));
    assert!(code("/// FreeCAD").is_empty());
}
