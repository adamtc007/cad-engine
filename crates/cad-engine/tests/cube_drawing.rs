//! The T2.4a smoke test, `examples/cube-drawing.cad`: a 50 mm cube on one A4
//! sheet, a third-angle projection group from the front, top and right at 1:1
//! (re-expressed with `views` in T2.4, ruling 1 on cad-ref-005), the width
//! dimensioned across the front view and the height up the right view, the
//! sheet written out as DXF.
//! It checks clean, builds Built with both dimensions read back from the
//! kernel as 50, exports DXF headless, and regenerates byte-stable: built
//! twice from the same source, the .FCStd's entries and the DXF are equal once
//! what FreeCAD makes up afresh each run is taken out (see `normalise`).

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
    build::build,
    outcome::{Executor, Outcome, Source, Status},
};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use common::normalised;
use std::path::{Path, PathBuf};

const SOURCE: &str = include_str!("../../../examples/cube-drawing.cad");

fn dir(name: &str) -> PathBuf {
    Path::new("target/engine-out").join(name)
}

/// A dimension as the smoke test reads it: name, view, kind, the board's
/// number and the kernel's.
type Dimensioned<'a> = (&'a str, &'a str, &'a str, Option<f64>, Option<f64>);

fn built(name: &str) -> (Outcome, PathBuf) {
    let out = dir(name);
    let _ = std::fs::remove_dir_all(&out);
    let o = build(SOURCE, &out);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    (o, out)
}

#[test]
fn the_cube_drawing_checks_clean() {
    let r = check(SOURCE, &Lexicon::base().expect("lexicon"));
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.unpredicted(), 0);
    assert!(r.queries().is_empty());
    let b = r.board();
    assert_eq!(
        (
            b.sheets().len(),
            b.view_groups().len(),
            b.views().len(),
            b.dimensions().len(),
            b.exports().len()
        ),
        (1, 1, 3, 2, 1)
    );
    // one group, its three items the views, the front the anchor
    let group = b.view_group(b.view_groups()[0]).expect("the group");
    let items: Vec<&str> = group
        .items()
        .iter()
        .filter_map(|v| b.view(*v).map(|v| v.name()))
        .collect();
    assert_eq!(
        items,
        ["cube-views.front", "cube-views.top", "cube-views.right"]
    );
}

#[test]
fn the_cube_drawing_builds_with_its_dimensions_read_from_the_kernel_and_regenerates_byte_stable() {
    let (o, first) = built("cube-drawing-1");
    // the cube: predicted, and the kernel agreed
    let [cube] = o.features() else {
        panic!("{:?}", o.features());
    };
    let e = cube.facts.euler;
    assert_eq!(
        (
            cube.label.as_str(),
            cube.source,
            (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
        ),
        ("cube", Source::Predicted, (8, 12, 6, 6, 1, 0))
    );
    let k = o.kernel().expect("kernel facts");
    assert!((k.volume - 125_000.0).abs() < 1e-6, "{}", k.volume);
    // both dimensions: the board's own number, and the kernel's, 50
    let dims: Vec<Dimensioned> = o
        .dimensions()
        .iter()
        .map(|d| {
            (
                d.name.as_str(),
                d.view.as_str(),
                d.kind,
                d.predicted,
                d.measured,
            )
        })
        .collect();
    assert_eq!(
        dims,
        [
            (
                "width",
                "cube-views.front",
                "distance-x",
                Some(50.0),
                Some(50.0)
            ),
            (
                "height",
                "cube-views.right",
                "distance-y",
                Some(50.0),
                Some(50.0)
            ),
        ]
    );
    // the DXF, headless
    let [x] = o.exports() else {
        panic!("{:?}", o.exports());
    };
    assert_eq!(
        (x.format, x.path.as_str(), x.executor),
        ("dxf", "cube-drawing.dxf", Executor::Headless)
    );
    eprintln!("cube {:?}", cube.facts);
    for d in o.dimensions() {
        eprintln!("dimension {d:?}");
    }
    eprintln!("export {x:?}");

    // the same source again, in another directory: the same document and DXF
    let (_, second) = built("cube-drawing-2");
    let (a, b) = (
        normalised(&first.join("Part.FCStd")),
        normalised(&second.join("Part.FCStd")),
    );
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "the document's entries"
    );
    for (name, text) in &a {
        assert_eq!(Some(text), b.get(name), "{name} differs between builds");
    }
    let dxf = |d: &Path| std::fs::read(d.join("cube-drawing.dxf")).expect("the DXF");
    assert_eq!(dxf(&first), dxf(&second), "the DXF differs between builds");
    eprintln!(
        "byte-stable: {} entries of the document and {} bytes of DXF",
        a.len(),
        dxf(&first).len()
    );
    // and the comparison has teeth: a 60 mm cube is another document (its
    // group lower, its top view inside the frame)
    let other = dir("cube-drawing-60");
    let sixty = SOURCE
        .replace("50 mm", "60 mm")
        .replace(":at 80 mm 110 mm", ":at 80 mm 90 mm");
    let o = build(&sixty, &other);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_ne!(normalised(&other.join("Part.FCStd")), a);
    assert_ne!(dxf(&other), dxf(&first));
}

/// cad-core-017 F4: the angle between two edges in a part's view, drawn by
/// the kernel. A plate of a trapezoid's outline seen from the top: its base
/// and its slope, two faces the top view draws as lines, rising 30 over 20;
/// predicted from the view and read back as TechDraw measures it.
#[test]
fn an_angle_between_two_edges_of_a_parts_view_is_read_back() {
    let src = "xy sketch outline :at 0 mm
  0 mm 0 mm at 60 mm 0 mm at line :as base
  60 mm 0 mm at 40 mm 30 mm at line :as slope
  40 mm 30 mm at 0 mm 30 mm at line
  0 mm 30 mm at 0 mm 0 mm at line
end-sketch
outline 10 mm pad :as plate
sheet :size A4 :as drawing
plate drawing views :from front top right :scale 1:1 :at 80 mm 120 mm :as plate-views
plate.base face-of plate.slope face-of union plate-views top-of dimension :kind angle :as slope-angle
";
    let out = dir("part-angle");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(src, &out);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "slope-angle")
        .expect("the angle");
    let rise = 30f64.atan2(20.0).to_degrees();
    let (p, m) = (
        d.predicted.expect("predicted"),
        d.measured.expect("measured"),
    );
    assert!(
        (p - rise).abs() < 1e-9 || (p - (180.0 - rise)).abs() < 1e-9,
        "{d:?}"
    );
    assert!((m - p).abs() < 1e-6, "{d:?}");
}
