//! Names the build (cad-core-062): the commit the binary is built from and
//! whether the tracked tree was clean, as `CAD_MCP_COMMIT` and
//! `CAD_MCP_TREE` for `server.rs`, and the repository it is built in as
//! `CAD_MCP_REPO` (cad-core-063). Read from `git` when the build runs;
//! `unknown` where there is no checkout or no `git`. Nothing here reaches a
//! kernel, a run cache or a recorded fact: the cache's salt names the
//! lowering and the emitter, and this crate is in neither.

use std::path::Path;
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn main() {
    let commit = git(&["rev-parse", "--short=12", "HEAD"])
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "unknown".to_owned());
    // tracked files only: an untracked file (the owner's `.DS_Store`) is no
    // change to what was built
    let tree = match git(&["status", "--porcelain", "--untracked-files=no"]) {
        Some(s) if s.is_empty() => "clean",
        Some(_) => "modified",
        None => "unknown",
    };
    // where the source is (cad-core-063): `conduct` reads its history there
    // to say whether a later commit under `crates/` leaves the server behind;
    // empty where the build ran outside a repository
    let repo = git(&["rev-parse", "--show-toplevel"]).unwrap_or_default();
    println!("cargo:rustc-env=CAD_MCP_COMMIT={commit}");
    println!("cargo:rustc-env=CAD_MCP_TREE={tree}");
    println!("cargo:rustc-env=CAD_MCP_REPO={repo}");
    // run again when the commit moves or a source of any crate changes; the
    // crates' own directories are watched, never `target/`
    let root = Path::new("../..");
    for p in [
        ".git/HEAD",
        ".git/refs/heads",
        ".git/packed-refs",
        "Cargo.toml",
        "Cargo.lock",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(p).display());
    }
    if let Ok(crates) = std::fs::read_dir(root.join("crates")) {
        for c in crates.flatten() {
            for p in ["src", "Cargo.toml"] {
                let at = c.path().join(p);
                if at.exists() {
                    println!("cargo:rerun-if-changed={}", at.display());
                }
            }
        }
    }
}
