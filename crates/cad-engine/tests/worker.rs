//! The persistent headless worker (T3.0): a build's rounds run in one kept
//! FreeCAD process, and what comes of it is what the per-run kernel gives, the
//! document and the files the same under the V&S normalisation. The protocol
//! errors and the fallback are tested beside the worker, in cad-freecad.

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

mod common;

use cad_engine::api::{
    build::{Headless, Persistent, build_with},
    outcome::Status,
};
use std::path::Path;

const PLATE: &str = include_str!("../../../examples/plate.cad");
const HOUSING: &str = include_str!("../../../examples/spindle-housing-drawing.cad");

#[test]
fn the_rounds_after_the_first_reuse_the_worker() {
    let out = Path::new("target/engine-out/worker-reuse");
    let _ = std::fs::remove_dir_all(out);
    let o = build_with(HOUSING, &Persistent::new(), out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.rounds() > 1, "{} rounds", o.rounds());
    assert_eq!(o.kernel().expect("kernel").worker, "reused");
    // a build of one round has started the worker and not yet reused it
    let one = Path::new("target/engine-out/worker-one");
    let _ = std::fs::remove_dir_all(one);
    let o = build_with(PLATE, &Persistent::new(), one);
    assert_eq!((o.status(), o.rounds()), (Status::Built, 1));
    assert_eq!(o.kernel().expect("kernel").worker, "started");
}

/// What the kernel writes to stderr is in the build's facts, the worker's
/// as the per-run kernel's (cad-asm-000 ruling 6), and nothing of the
/// protocol's is taken for the kernel's (its end marker, the marker's own
/// line). The two need not be equal: what FreeCAD writes at start-up goes with
/// the worker's first round (seen: a preferences file it could not read while
/// another FreeCAD was writing it). What a script writes there, and a failing
/// one's, is tested beside the worker, in cad-freecad.
#[test]
fn a_rounds_stderr_is_in_the_build_facts() {
    for (name, kernel) in [
        (
            "worker",
            &Persistent::new() as &dyn cad_engine::api::build::Kernel,
        ),
        ("per-run", &Headless),
    ] {
        let out = Path::new("target/engine-out/worker-stderr").join(name);
        let _ = std::fs::remove_dir_all(&out);
        let o = build_with(PLATE, kernel, &out);
        assert_eq!(o.status(), Status::Built, "{name}: {:?}", o.failures());
        let stderr = o.kernel().expect("kernel").stderr.clone();
        assert!(!stderr.contains("@@END@@"), "{name}: {stderr:?}");
        assert!(!stderr.starts_with('\n'), "{name}: {stderr:?}");
    }
}

#[test]
fn the_worker_gives_what_the_per_run_kernel_gives() {
    let (a, b) = (
        Path::new("target/engine-out/worker-a"),
        Path::new("target/engine-out/worker-b"),
    );
    for (name, src) in [("plate", PLATE), ("housing", HOUSING)] {
        let _ = std::fs::remove_dir_all(a);
        let _ = std::fs::remove_dir_all(b);
        let worker = build_with(src, &Persistent::new(), a);
        let per_run = build_with(src, &Headless, b);
        assert_eq!(worker.status(), Status::Built, "{name}");
        assert_eq!(per_run.status(), Status::Built, "{name}");
        assert_eq!(worker.rounds(), per_run.rounds(), "{name}");
        assert_eq!(
            worker
                .kernel()
                .map(|k| (k.valid, k.solids, k.volume.to_bits())),
            per_run
                .kernel()
                .map(|k| (k.valid, k.solids, k.volume.to_bits())),
            "{name}"
        );
        assert_eq!(
            common::normalised(&a.join("Part.FCStd")),
            common::normalised(&b.join("Part.FCStd")),
            "{name}: the documents differ"
        );
        for file in ["Part.step", "spindle-housing-drawing.dxf"] {
            if let (Ok(x), Ok(y)) = (std::fs::read(a.join(file)), std::fs::read(b.join(file))) {
                // a STEP file carries a timestamp line; and the id OCCT gives
                // each step's product's usage is a counter the process keeps
                // across exports, as FreeCAD's object ids are (V&S "What the
                // same document means"): compare the rest
                let body = |v: &[u8]| {
                    String::from_utf8_lossy(v)
                        .lines()
                        .filter(|l| !l.starts_with("FILE_NAME"))
                        .map(|l| match l.split_once("NEXT_ASSEMBLY_USAGE_OCCURRENCE('") {
                            Some((head, tail)) => format!(
                                "{head}NEXT_ASSEMBLY_USAGE_OCCURRENCE('{}",
                                tail.split_once('\'').map_or(tail, |(_, rest)| rest)
                            ),
                            None => l.to_owned(),
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                assert_eq!(body(&x), body(&y), "{name}: {file} differs");
            }
        }
    }
}
