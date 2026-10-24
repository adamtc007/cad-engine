//! Turned parts' lengths in drawings (T4.5 step 2; cad-core-002 ruling 4): in
//! a section through a turned part's axis, a shoulder or an end is a face
//! seen edge-on, cut where its circles reach: each circle seen edge-on is a
//! line whose ends are computed, so the length between two shoulders, or
//! end to end, is drawn between their feet, and the kernel reads it back
//! (the cases of the cut, both sides of the axis and a plane that misses, are
//! cad-board's: `a_shoulder_seen_edge_on_in_a_section_is_cut_where_its_circles_reach`).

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
    outcome::{DimensionFacts, Outcome, Status},
};
use std::path::Path;

fn dimension<'a>(o: &'a Outcome, name: &str) -> &'a DimensionFacts {
    o.dimensions()
        .iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("{name}: {:?}", o.dimensions()))
}

/// The spindle's section: the body 120 between its shoulders (the bearings'
/// spacing) and 308 end to end, each the board's number and the kernel's.
#[test]
fn the_spindles_lengths_resolve_in_its_section_and_read_back() {
    let o = build_file(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/spindle.cad"),
        Path::new("target/turned-lengths-out/spindle"),
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    for (name, length) in [("body-length", 120.0), ("overall-length", 308.0)] {
        let d = dimension(&o, name);
        assert_eq!(
            (d.view.as_str(), d.predicted, d.measured),
            ("section-a", Some(length), Some(length)),
            "{d:?}"
        );
        assert_eq!(
            d.text.as_deref(),
            Some(format!("{length:.2} mm").as_str()),
            "{d:?}"
        );
        eprintln!("{d:?}");
    }
    // drawn on the sheet: no label off it
    assert!(
        !o.problems().iter().any(|p| p.kind.code() == "W0001"),
        "{:?}",
        o.problems()
    );
}

/// cad-core-005 (edge-on circles in general views): in the spindle's front
/// view, not a section, its two ends are faces seen edge-on whose boundaries
/// are circles about the axis; each is projected as a line across, its ends
/// computed, so the overall length resolves on the view's vertices and is
/// measured along the view's axis (Projected), the board's 308 and the
/// kernel's.
#[test]
fn a_turned_length_resolves_in_a_general_view_on_its_ends_seen_edge_on() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let src = std::fs::read_to_string(examples.join("spindle.cad")).unwrap();
    let line = "spindle.tail-end face-of spindle.nose-end face-of union section-a dimension :kind distance-x :offset 0 mm -42 mm :as overall-length";
    assert!(src.contains(line));
    let front = "spindle.tail-end face-of spindle.nose-end face-of union spindle-views front-of dimension :kind distance-x :offset 0 mm -60 mm :as overall-length";
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("spindle-front-length");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("spindle.cad"), src.replace(line, front)).unwrap();
    let o = build_file(&dir.join("spindle.cad"), &dir.join("out"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let d = dimension(&o, "overall-length");
    assert_eq!(
        (d.view.as_str(), d.predicted, d.measured),
        ("spindle-views.front", Some(308.0), Some(308.0)),
        "{d:?}"
    );
    assert!(d.view_refs.iter().all(|r| r.starts_with("Vertex")), "{d:?}");
    let py = std::fs::read_to_string(dir.join("out/Part.py")).unwrap();
    let (_, after) = py
        .split_once("addObject('TechDraw::DrawViewDimension', 'overall_length')")
        .unwrap();
    let (block, _) = after.split_once(".addView(m)").unwrap();
    assert!(block.contains("m.MeasureType = 'Projected'"), "{block}");
}
