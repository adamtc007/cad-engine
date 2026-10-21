//! The persistent headless worker (T3.0): a build's rounds run in one kept
//! FreeCAD process, and what comes of it is what the per-run kernel gives, the
//! document and the files the same under the V&S normalisation. The protocol
//! errors and the fallback are tested beside the worker, in cad-freecad.

mod common;

use cad_engine::api::{Headless, Persistent, Status, build_with};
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
                // a STEP file carries a timestamp line; compare the rest
                let body = |v: &[u8]| {
                    String::from_utf8_lossy(v)
                        .lines()
                        .filter(|l| !l.starts_with("FILE_NAME"))
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                assert_eq!(body(&x), body(&y), "{name}: {file} differs");
            }
        }
    }
}
