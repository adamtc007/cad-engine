//! A part file a design names is read only inside the design's project, as
//! the server's tool paths are (cad-core-000 ruling 2): the nearest ancestor
//! of the design holding `.git`, else `Cargo.toml`. Above it, or reached
//! through a link that leads out of it, the part is refused, naming the root.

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
    build::build_file,
    outcome::{Failure, Status},
};
use std::path::{Path, PathBuf};

const PART: &str = include_str!("../../../examples/bearing-cap.cad");

/// `<scratch>/project` (a project: it holds `.git`) and `<scratch>/elsewhere`
/// beside it, each holding the cap.
fn scratch(name: &str) -> PathBuf {
    let s = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("confined-{name}"));
    let _ = std::fs::remove_dir_all(&s);
    std::fs::create_dir_all(s.join("project/.git")).unwrap();
    std::fs::create_dir_all(s.join("project/parts")).unwrap();
    std::fs::create_dir_all(s.join("elsewhere")).unwrap();
    std::fs::write(s.join("project/parts/cap.cad"), PART).unwrap();
    std::fs::write(s.join("elsewhere/cap.cad"), PART).unwrap();
    s
}

fn design(s: &Path, file: &str) -> PathBuf {
    let path = s.join("project/assembly.cad");
    std::fs::write(
        &path,
        format!("part \"{file}\" :as cap\ncap instance :as c1\nc1 ground\n"),
    )
    .unwrap();
    path
}

fn refused_as_outside(failures: &[Failure]) -> bool {
    failures
        .iter()
        .any(|f| matches!(f, Failure::Part { why, .. } if why.contains("is outside the project")))
}

#[test]
fn a_part_inside_the_project_is_read() {
    let s = scratch("inside");
    let o = build_file(&design(&s, "parts/cap.cad"), &s.join("out"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
}

#[test]
fn a_part_above_the_project_is_refused() {
    let s = scratch("above");
    let o = build_file(&design(&s, "../elsewhere/cap.cad"), &s.join("out"));
    assert_eq!(o.status(), Status::Failed);
    assert!(refused_as_outside(o.failures()), "{:?}", o.failures());
    // an absolute path is refused already at check: a part's file is
    // relative to the file that names it
    let o = build_file(
        &design(&s, &s.join("elsewhere/cap.cad").display().to_string()),
        &s.join("out"),
    );
    assert_eq!(o.status(), Status::Failed);
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    // and nothing after it is refused for what it left undone
    assert_eq!(
        problems.iter().map(|p| p.kind.code()).collect::<Vec<_>>(),
        ["C0061", "C0004"],
        "{problems:?}"
    );
}

#[test]
fn a_link_out_of_the_project_is_refused() {
    let s = scratch("link");
    std::os::unix::fs::symlink(s.join("elsewhere"), s.join("project/away")).unwrap();
    let o = build_file(&design(&s, "away/cap.cad"), &s.join("out"));
    assert!(refused_as_outside(o.failures()), "{:?}", o.failures());
}
