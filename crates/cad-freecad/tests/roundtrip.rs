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

use cad_lower::api::*;
use std::f64::consts::PI;
use std::path::Path;

/// 40 x 20 x 10 plate, 5 mm radius through-hole at (12, 10).
fn plate() -> Body {
    Body {
        datums: Vec::new(),
        drawing: Drawing::default(),
        name: "Plate".into(),
        sketches: vec![
            Sketch::rectangle("Outline", Mm(0.0), Mm(40.0), Mm(20.0)),
            Sketch::circle("Bore", Mm(10.0), Mm(12.0), Mm(10.0), Mm(5.0)),
        ],
        features: vec![
            Feature::Pad {
                name: "Pad".into(),
                sketch: 0,
                length: Mm(10.0),
            },
            Feature::PocketThrough {
                name: "Hole".into(),
                sketch: 1,
            },
        ],
    }
}

fn num(r: &cad_freecad::api::Report, k: &str) -> f64 {
    r.get(k)
        .unwrap_or_else(|| panic!("missing {k}: {r:#?}"))
        .parse()
        .unwrap()
}

#[test]
fn plate_with_hole_round_trips() {
    let r = cad_freecad::api::run(&plate(), Path::new("target/fc-out")).expect("freecad run");

    for s in ["Outline", "Bore"] {
        assert_eq!(r[&format!("sketch.{s}.solve")], "0", "{s} failed to solve");
        assert_eq!(
            r[&format!("sketch.{s}.fully_constrained")],
            "True",
            "{s} has free DoF"
        );
    }
    assert_eq!(r["feature.Pad.state"], "ok");
    assert_eq!(r["feature.Hole.state"], "ok");
    assert_eq!(r["body.valid"], "True");
    assert_eq!(r["body.solids"], "1");

    let expected = 40.0 * 20.0 * 10.0 - PI * 5.0 * 5.0 * 10.0;
    assert!(
        (num(&r, "body.volume") - expected).abs() < 1e-3,
        "volume {r:#?}"
    );
    assert_eq!(r["body.bbox"], "40.0000,20.0000,10.0000");
}

/// Red test: drop one dimension and the harness must say the intent is incomplete.
#[test]
fn under_constrained_sketch_is_caught() {
    let mut b = plate();
    b.name = "PlateLoose".into();
    b.sketches[0]
        .cons
        .retain(|c| !matches!(c, Cons::LengthX(..)));
    let r = cad_freecad::api::run(&b, Path::new("target/fc-out")).expect("freecad run");
    assert_eq!(r["sketch.Outline.fully_constrained"], "False");
}
