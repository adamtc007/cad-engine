//! The toolroom lathe's structure over envelopes (T7.0 step 2–3,
//! cad-core-024): `examples/toolroom-lathe/toolroom-lathe.cad`, every
//! sub-assembly a tbd whose envelope and nominal place are read from
//! `brief.cad`, checks clean and builds Partial; its mobility is the
//! structure's, each freedom predicted from its mates' kinds (S2) and named
//! on its instance; interference is read over the envelopes where they stand.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_engine::api::{build::build_file, outcome::Status};
use std::path::Path;

#[test]
fn the_toolroom_structure_builds_partial_with_its_freedoms_over_envelopes() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe.cad");
    let out = Path::new("target/engine-out/toolroom/structure");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let a = o.assembly().expect("the structure's facts");
    assert_eq!((a.dof.instances, a.dof.grounded), (17, 1));
    assert_eq!((a.dof.removed, a.dof.mobility), (80, 16));
    let one = |n: &str| {
        a.dof
            .each
            .iter()
            .find(|e| e.name == n)
            .map(|e| (e.dof, e.freedoms.clone(), e.pending))
            .unwrap()
    };
    let slide = vec!["along the line the faces meet in".to_owned()];
    let turn = vec!["about the axis".to_owned()];
    // Z1, X, Z2: two faces each, the slide the line they meet in
    for n in ["saddle-1", "cross-slide-1", "rear-carriage-1"] {
        assert_eq!(one(n), (1, slide.clone(), true), "{n}");
    }
    // the spindle, the table, the tilt: journal and face, revolute
    for n in ["spindle-1", "table-1", "huron-output-1"] {
        assert_eq!(one(n), (1, turn.clone(), true), "{n}");
    }
    // fixed: face and bolts
    for n in ["headstock-1", "carrier-1", "common-1"] {
        assert_eq!(one(n).0, 0, "{n}");
    }
    // the envelopes stand where the brief's lets put them, and are read for
    // interference there: the spindle through the headstock's box, the
    // alternatives in one place (S5)
    let hits: Vec<(&str, &str)> = a
        .interference
        .iter()
        .filter(|i| i.interferes)
        .map(|i| (i.a.as_str(), i.b.as_str()))
        .collect();
    assert!(hits.contains(&("headstock-1", "spindle-1")), "{hits:?}");
    assert!(hits.contains(&("huron-base-1", "common-1")), "{hits:?}");
    assert!(hits.contains(&("qsm-1", "large-wheel-1")), "{hits:?}");
    assert_eq!(hits.len(), 4, "{hits:?}");
}

/// T7.1 step 1 (cad-core-023 S4): the spindle's D1-3 nose is a taper, its
/// cone exposed by gauge and included angle, Resolved on the `taper` sketch
/// feature's face and of its size there (C0047 as a journal before it).
#[test]
fn the_spindle_nose_is_a_d1_3_taper_resolved_on_its_cone() {
    let path = Path::new("../../examples").join("toolroom-lathe/spindle.cad");
    let out = Path::new("target/engine-out/toolroom/spindle");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let nose = o
        .interfaces()
        .iter()
        .find(|i| i.name == "nose-taper")
        .expect("the nose's taper");
    assert_eq!((nose.kind, nose.nominal), ("taper", Some(53.975)));
    assert!(nose.resolved, "{}", nose.resolution);
}
