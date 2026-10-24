//! The dressed spindle housing (examples/spindle-housing-dressed.cad): placement from a
//! face, references, fillet and chamfer, proved against the kernel and a hand value.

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

use cad_board::api::{
    select::{Binding, Rebind, Resolution},
    shape::Curve,
};
use cad_engine::api::{
    build::{build, build_file},
    outcome::{Outcome, Source, Status},
};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

fn resolution(o: &Outcome, id: usize) -> &Resolution<cad_board::api::select::ElementSet> {
    o.board()
        .ref_resolution(cad_board::api::select::RefId::from_index(id))
        .unwrap_or_else(|| panic!("reference {id} was not resolved: {:?}", o.failures()))
}

const DRESSED: &str = include_str!("../../../examples/spindle-housing-dressed.cad");

/// The dressed housing, as written or edited, built from a file beside the
/// shop library it reads (`drill-through`).
fn build_dressed(src: &str, name: &str) -> Outcome {
    let d = dir(name);
    std::fs::create_dir_all(&d).unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    std::fs::copy(examples.join("shop.cad"), d.join("shop.cad")).unwrap();
    std::fs::write(d.join("dressed.cad"), src).unwrap();
    build_file(&d.join("dressed.cad"), &d.join("out"))
}

/// The dressed housing, h high, by hand: the block, less the Ø40 bore, less four Ø8 bolt
/// holes (all through, so each takes a cylinder of the full height), less the four corner
/// fillets (5 mm radius: r²(1 − π/4) per unit height each), less the 1 mm chamfer on the
/// bore's rim (a triangle of area 1/2 revolved about the axis at radius 20 + 1/3).
fn dressed_volume(h: f64) -> f64 {
    let pi = std::f64::consts::PI;
    120.0 * 80.0 * h
        - pi * 20.0 * 20.0 * h
        - 4.0 * pi * 4.0 * 4.0 * h
        - 4.0 * 25.0 * (1.0 - pi / 4.0) * h
        - pi * (61.0 / 3.0)
}

fn rim_centre(o: &Outcome) -> [f64; 3] {
    let rim = o
        .board()
        .refs()
        .into_iter()
        .last()
        .expect("the rim reference");
    match o.board().ref_resolution(rim) {
        Some(Resolution::Resolved(s)) => match s.edges()[0].curve {
            Curve::Circle { centre, .. } => centre,
            Curve::Line { .. } | Curve::Other => panic!("{:?}", s.edges()[0]),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_dressed_housing_builds_with_its_bore_placed_from_the_top_face() {
    let o = build_dressed(DRESSED, "dressed");
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // nothing is left without a prediction or a fact; nothing is the
    // kernel's to settle since the lead-in, a chamfer of the bore's rim, is
    // predicted (REG-A2, T5.0)
    assert_eq!(o.unpredicted(), 0);
    assert!(o.settled().is_empty(), "{:?}", o.settled());
    let by_label = |l: &str| o.features().iter().find(|f| f.label == l).unwrap();
    let e = |l: &str| {
        let x = by_label(l).facts.euler;
        (x.vertices, x.edges, x.faces, x.loops, x.shells, x.genus)
    };
    // predicted and borne out by the kernel: the block, the bore, the four bolt holes, the four corners
    for l in [
        "block",
        "bore.hole",
        "hole1",
        "hole2",
        "hole3",
        "hole4",
        "corners",
    ] {
        assert_eq!(by_label(l).source, Source::Predicted, "{l}");
    }
    assert_eq!(e("block"), (8, 12, 6, 6, 1, 0));
    assert_eq!(e("bore.hole"), (10, 15, 7, 9, 1, 1));
    assert_eq!(e("hole4"), (18, 27, 11, 21, 1, 5));
    assert_eq!(e("corners"), (26, 39, 15, 25, 1, 5));
    // the chamfer of the bore's rim: predicted (REG-A2, T5.0), and the kernel agrees
    assert_eq!(by_label("lead-in").source, Source::Predicted);
    assert_eq!(e("lead-in"), (27, 41, 16, 26, 1, 5));
    let k = o.kernel().unwrap();
    assert!(k.valid && k.solids == 1);
    assert_eq!(k.bbox, [120.0, 80.0, 60.0]);
    assert!(
        (k.volume - dressed_volume(60.0)).abs() < 1e-3,
        "{} vs {}",
        k.volume,
        dressed_volume(60.0)
    );
    // the bore was drawn at the centre of the top face: the rim is a circle about (60, 40) at the top
    let c = rim_centre(&o);
    assert!(
        (c[0] - 60.0).abs() < 1e-6 && (c[1] - 40.0).abs() < 1e-6 && (c[2] - 60.0).abs() < 1e-6,
        "{c:?}"
    );
}

/// Law 10 across an edit: raise the block and the bore, drawn from the top face, goes with it.
#[test]
fn the_bore_follows_the_face_it_was_placed_on_when_the_block_grows() {
    let taller = DRESSED.replace(" 60 mm", " 75 mm");
    assert_ne!(taller, DRESSED);
    let was = build_dressed(DRESSED, "dressed-60");
    let now = build_dressed(&taller, "dressed-75");
    assert_eq!(
        (was.status(), now.status()),
        (Status::Built, Status::Built),
        "{:?}",
        now.failures()
    );
    assert_eq!(was.board().refs().len(), now.board().refs().len());
    for id in was.board().refs() {
        let bound = Binding::bind(resolution(&was, id.index()).clone()).expect("resolved");
        let again = bound.rebind(resolution(&now, id.index()).clone());
        assert!(
            matches!(again, Rebind::Held(_)),
            "{}: {again:?}",
            was.board().describe_ref(id)
        );
    }
    let c = rim_centre(&now);
    assert!(
        (c[0] - 60.0).abs() < 1e-6 && (c[1] - 40.0).abs() < 1e-6 && (c[2] - 75.0).abs() < 1e-6,
        "{c:?}"
    );
    let v = now.kernel().unwrap().volume;
    assert!(
        (v - dressed_volume(75.0)).abs() < 1e-3,
        "{v} vs {}",
        dressed_volume(75.0)
    );
}

/// The earlier examples are unchanged and still build, whatever the reference words have become.
#[test]
fn the_earlier_examples_still_build_unchanged() {
    for (name, path, volume) in [
        (
            "plate",
            "../../examples/plate.cad",
            8000.0 - 250.0 * std::f64::consts::PI,
        ),
        (
            "housing",
            "../../examples/spindle-housing.cad",
            576000.0 - 24000.0 * std::f64::consts::PI - 3840.0 * std::f64::consts::PI,
        ),
    ] {
        let src = std::fs::read_to_string(path).unwrap();
        let o = build(&src, &dir(name));
        assert_eq!(
            o.status(),
            Status::Built,
            "{name}: {:?} {:?}",
            o.failures(),
            o.problems()
        );
        assert_eq!(
            o.rounds(),
            1,
            "{name} has no reference, so it costs no extra round"
        );
        let v = o.kernel().unwrap().volume;
        assert!((v - volume).abs() < 1e-3, "{name}: {v} vs {volume}");
    }
    let git = std::process::Command::new("git")
        .args([
            "diff",
            "--quiet",
            "HEAD",
            "--",
            "../../examples/plate.cad",
            "../../examples/spindle-housing.cad",
        ])
        .status();
    if let Ok(status) = git {
        assert!(status.success(), "the earlier examples were edited");
    }
}
