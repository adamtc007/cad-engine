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

use cad_document::api::{drawing::*, part::*};
use std::f64::consts::PI;
use std::path::Path;

/// 40 x 20 x 10 plate, 5 mm radius through-hole at (12, 10).
fn plate() -> Body {
    Body {
        datums: Vec::new(),
        bodies: Vec::new(),
        drawing: Drawing::default(),
        in_full: vec!["Pad".into(), "Hole".into()],
        valid_of: vec!["Pad".into(), "Hole".into()],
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

/// The headless process runs on the settings pinned in the repository
/// (cad-asm-005 ruling 4, cad-asm-006 ruling 2): started with the cache's
/// copies of `substrate/headless-user.cfg` (`-u`) and
/// `substrate/headless-system.cfg` (`-s`), it reads the values only the
/// pinned files hold; the user's own FreeCAD settings are neither read nor
/// written, the system file (which FreeCAD rewrites each run) included.
#[test]
fn a_run_uses_the_pinned_settings_file() {
    let own = std::env::var_os("HOME").map(|h| {
        let dir = Path::new(&h).join("Library/Preferences/FreeCAD/v1-1");
        [dir.join("user.cfg"), dir.join("system.cfg")]
    });
    let stamp = |files: &[std::path::PathBuf; 2]| {
        files
            .iter()
            .map(|f| std::fs::metadata(f).and_then(|m| m.modified()).ok())
            .collect::<Vec<_>>()
    };
    let before = own.as_ref().map(stamp);
    let r = cad_freecad::api::run(&plate(), Path::new("target/fc-out-settings")).expect("run");
    let cache = std::env::var_os("CAD_CACHE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(&std::env::var_os("HOME").unwrap()).join(".cache/cad-engine"));
    assert_eq!(
        Path::new(&r["settings.file"]),
        cache.join("headless-user.cfg"),
        "{r:#?}"
    );
    assert_eq!(r["settings.pinned"], "substrate/headless-user.cfg");
    assert_eq!(
        Path::new(&r["settings.system"]),
        cache.join("headless-system.cfg"),
        "{r:#?}"
    );
    assert_eq!(r["settings.system_pinned"], "substrate/headless-system.cfg");
    let pinned = std::fs::read_to_string("../../substrate/headless-user.cfg").unwrap();
    assert!(pinned.contains("<FCText Name=\"Settings\">substrate/headless-user.cfg</FCText>"));
    assert_eq!(
        own.as_ref().map(stamp),
        before,
        "the user's own settings are untouched"
    );
}
