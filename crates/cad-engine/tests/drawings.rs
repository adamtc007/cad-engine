//! Drawings (layer 9): a sheet, views of the finished part on it, and
//! dimensions drawn in a view on what a reference names. A dimension is
//! resolved twice, on the solid and then in the view, by geometric coincidence
//! with the edges the kernel drew; its value is read back from the kernel and
//! asserted against the board's own number.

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
    build::build,
    outcome::{DimensionFacts, Executor, Failure, Outcome, Status},
};
use cad_vocab::api::{
    check::{ProblemKind, check},
    lexicon::Lexicon,
};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

const CUBE: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\ncube drawing views :from front top right :scale 1:1 :at 80 mm 100 mm :as cube-views\n";

const DIMENSIONS: &str = "cube front-of cube-views front-of dimension :kind distance-x :as width\ncube right-of cube-views right-of dimension :kind distance-y :as height\n";

fn dimension<'a>(o: &'a Outcome, name: &str) -> &'a DimensionFacts {
    o.dimensions()
        .iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("{name}: {:?}", o.dimensions()))
}

#[test]
fn the_cube_drawing_checks_clean() {
    let r = check(
        &format!("{CUBE}{DIMENSIONS}"),
        &Lexicon::base().expect("lexicon"),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.board().views().len(), 3);
    assert_eq!(r.board().dimensions().len(), 2);
}

#[test]
fn the_cube_drawing_builds_and_its_dimensions_are_read_back_from_the_kernel() {
    let o = build(&format!("{CUBE}{DIMENSIONS}"), &dir("drawing-cube"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    for name in ["width", "height"] {
        let d = dimension(&o, name);
        assert_eq!(d.predicted, Some(50.0), "{d:?}");
        assert_eq!(d.measured, Some(50.0), "{d:?}");
        assert_eq!(d.view_refs.len(), 2, "{d:?}");
    }
    eprintln!("{:#?}", o.dimensions());
}

/// A true distance between two parallel edges (ruling 3 on cad-ref-005):
/// the board computes their distance apart and draws it between their feet,
/// two of the solid's vertices, which the kernel measures true; the value read
/// back is the proof. Placed `:on above` (ruling 2), it is drawn at the lines'
/// top ends instead, and reads the same.
#[test]
fn a_true_distance_between_parallel_edges_is_read_back_and_a_side_places_it() {
    let o = build(
        &format!(
            "{CUBE}cube front-of edges-of vertical cube-views front-of dimension :kind distance :as across
cube front-of cube-views front-of dimension :kind distance-x :on above :as over
cube right-of cube-views right-of dimension :kind distance-y :on right :as up
"
        ),
        &dir("drawing-parallel"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    for name in ["across", "over", "up"] {
        let d = dimension(&o, name);
        assert_eq!(
            (d.predicted, d.measured, d.view_refs.len(), d.refs.len()),
            (Some(50.0), Some(50.0), 2, 2),
            "{d:?}"
        );
    }
    // above and to the right are other vertices than the default's
    let default = build(&format!("{CUBE}{DIMENSIONS}"), &dir("drawing-default-side"));
    assert_ne!(
        dimension(&o, "over").refs,
        dimension(&default, "width").refs
    );
    assert_ne!(dimension(&o, "up").refs, dimension(&default, "height").refs);
    eprintln!("{:#?}", o.dimensions());
}

/// A label placed by `:offset dx dy` (ruling 1 on cad-ref-006) is where the
/// kernel has it, millimetres on the sheet from the view's centre; one not
/// placed keeps the kernel's default. An offset is two lengths.
#[test]
fn an_offset_places_a_dimension_label_and_is_read_back() {
    let o = build(
        &format!(
            "{CUBE}cube front-of cube-views front-of dimension :kind distance-x :offset 0 mm -35 mm :as width
cube right-of cube-views right-of dimension :kind distance-y :offset 35 mm 5 mm :as height
cube top-of cube-views top-of dimension :kind distance-x :as plain
"
        ),
        &dir("drawing-offset"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(dimension(&o, "width").label, Some((0.0, -35.0)));
    assert_eq!(dimension(&o, "height").label, Some((35.0, 5.0)));
    assert_eq!(dimension(&o, "width").measured, Some(50.0));
    assert!(dimension(&o, "plain").label.is_some());
    let r = check(
        &format!(
            "{CUBE}cube front-of cube-views front-of dimension :kind distance-x :offset 3 mm :as w\n"
        ),
        &Lexicon::base().expect("lexicon"),
    );
    assert!(
        r.problems()[0].kind.message().contains("takes a position"),
        "{:?}",
        r.problems()
    );
}

/// A side that is not an end of the lines is refused before the kernel is
/// asked, C0052: a distance across is drawn below or above.
#[test]
fn a_side_across_the_lines_is_refused_at_check() {
    let r = check(
        &format!(
            "{CUBE}cube front-of cube-views front-of dimension :kind distance-x :on left :as w
"
        ),
        &Lexicon::base().expect("lexicon"),
    );
    let codes: Vec<&str> = r.problems().iter().map(|p| p.kind.code()).collect();
    assert_eq!(codes, ["C0052"], "{:?}", r.problems());
    let nowhere = check(
        &format!(
            "{CUBE}cube front-of cube-views front-of dimension :kind distance-x :on behind :as w
"
        ),
        &Lexicon::base().expect("lexicon"),
    );
    assert!(
        nowhere.problems()[0]
            .kind
            .message()
            .contains("below, above, left, right"),
        "{:?}",
        nowhere.problems()
    );
}

fn check_problems(o: &Outcome) -> &[cad_vocab::api::check::Problem] {
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    problems
}

/// The back of the cube is behind its front in the front view: the view does
/// not draw it, so a dimension on it is Lost-in-view, C0051 at the word, and
/// the build fails rather than drawing it on the front's edges.
#[test]
fn a_dimension_on_what_the_view_hides_is_lost_in_view() {
    let o = build(
        &format!("{CUBE}cube back-of cube-views front-of dimension :kind distance-x :as hidden\n"),
        &dir("drawing-hidden"),
    );
    assert_eq!(o.status(), Status::Failed);
    let [p] = check_problems(&o) else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(p.kind.code(), "C0051", "{p:?}");
    assert!(
        matches!(&p.kind, ProblemKind::DimensionNotInView { dimension, detail, .. }
            if dimension == "hidden" && detail.contains("lost in view `cube-views.front`")),
        "{p:?}"
    );
    assert_eq!(p.loc.line, 7);
    assert_eq!(
        dimension(&o, "hidden").resolution,
        "lost in `cube-views.front`"
    );
}

/// A face seen face-on is dimensioned across it or up it; a diameter is drawn
/// on a circle. Refused, C0052, once the view is drawn.
#[test]
fn a_dimension_of_a_kind_its_reference_cannot_show_is_refused() {
    let o = build(
        &format!("{CUBE}cube front-of cube-views front-of dimension :kind diameter :as round\n"),
        &dir("drawing-unmeasurable"),
    );
    assert_eq!(o.status(), Status::Failed);
    let [p] = check_problems(&o) else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(p.kind.code(), "C0052", "{p:?}");
}

#[test]
fn the_drawing_words_check_their_names_and_named_values() {
    let lexicon = Lexicon::base().expect("lexicon");
    let codes = |src: &str| -> Vec<(&'static str, String)> {
        check(src, &lexicon)
            .problems()
            .iter()
            .map(|p| (p.kind.code(), p.kind.message()))
            .collect()
    };
    let base = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\n";
    // a view is named, and looks from a side the drawing office names
    let unnamed = codes(&format!(
        "{base}cube drawing views :from front :scale 1:1 :at 80 mm 150 mm\n"
    ));
    assert_eq!(unnamed[0].0, "C0036", "{unnamed:?}");
    let left = codes(&format!(
        "{base}cube drawing views :from left :scale 1:1 :at 80 mm 150 mm :as v\n"
    ));
    assert!(left[0].1.contains("front, top, right"), "{left:?}");
    // a scale is a ratio, and a place on the sheet is two lengths
    let scale = codes(&format!(
        "{base}cube drawing views :from front :scale 2 mm :at 80 mm 150 mm :as v\n"
    ));
    assert!(scale[0].1.contains("takes a scale"), "{scale:?}");
    let place = codes(&format!(
        "{base}cube drawing views :from front :scale 1:2 :at 80 mm :as v\n"
    ));
    assert!(place[0].1.contains("takes a position"), "{place:?}");
    // a sheet is a size the template table has
    let a2 = codes("sheet :size A2 :as drawing\n");
    assert!(a2[0].1.contains("A4, A3"), "{a2:?}");
    // one name, one thing: a dimension takes no name a view has
    let clash = codes(&format!(
        "{base}cube drawing views :from front :scale 1:1 :at 80 mm 150 mm :as v\ncube front-of v front-of dimension :kind distance-x :as v\n"
    ));
    assert_eq!(clash[0].0, "C0019", "{clash:?}");
    // a view needs a solid and a sheet, in that order
    let swapped = codes(&format!(
        "{base}drawing cube views :from front :scale 1:1 :at 80 mm 150 mm :as v\n"
    ));
    assert_eq!(swapped[0].0, "C0006", "{swapped:?}");
}

const EXPORTS: &str = "drawing export :as dxf :to cube-drawing.dxf\n";

/// DXF is written headless, by the kernel's own App code, and says so.
#[test]
fn a_sheet_exports_as_dxf_headless() {
    let out = dir("drawing-dxf");
    let o = build(&format!("{CUBE}{DIMENSIONS}{EXPORTS}"), &out);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let [e] = o.exports() else {
        panic!("{:?}", o.exports());
    };
    assert_eq!(
        (e.of.as_str(), e.format, e.path.as_str(), e.executor),
        ("drawing", "dxf", "cube-drawing.dxf", Executor::Headless)
    );
    let dxf = std::fs::read_to_string(out.join("cube-drawing.dxf")).expect("the DXF");
    assert_eq!(e.bytes, dxf.len() as u64);
    // the page with its dimensions as DXF entities
    assert!(dxf.contains("DIMENSION"), "no dimension entity");
    assert!(dxf.contains("EOF"));
}

#[test]
fn an_export_writes_only_inside_the_output_directory_and_names_its_format() {
    let lexicon = Lexicon::base().expect("lexicon");
    let first = |tail: &str| {
        check(&format!("{CUBE}{tail}"), &lexicon)
            .problems()
            .first()
            .map(|p| (p.kind.code(), p.kind.message()))
    };
    for (tail, code) in [
        ("drawing export :as dxf :to /tmp/cube.dxf\n", "C0053"),
        ("drawing export :as dxf :to ../cube.dxf\n", "C0053"),
        ("drawing export :as dxf :to cube.svg\n", "C0053"),
        ("drawing export :as dwg :to cube.dwg\n", "C0010"),
        ("drawing export :as dxf\n", "C0010"),
    ] {
        let got = first(tail);
        assert_eq!(got.as_ref().map(|g| g.0), Some(code), "{tail}: {got:?}");
    }
    assert!(first(EXPORTS).is_none());
}

const GROUP: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\n";

/// `views` (ruling 1 on cad-ref-005): one third-angle projection group, an
/// item per side named, the first the anchor; a dimension annotates an item by
/// `front-of`, `top-of` or `right-of` the group, resolved in the item as in a
/// lone view. Anchored on the top, the front stands below it, and the top
/// view's width reads 50 as the front's does.
#[test]
fn a_projection_group_draws_each_side_and_a_dimension_annotates_an_item() {
    let o = build(
        &format!(
            "{GROUP}cube drawing views :from top front :scale 1:2 :at 100 mm 120 mm :as plan\ncube top-of plan top-of dimension :kind distance-x :as across\ncube front-of plan front-of dimension :kind distance-y :as tall\n"
        ),
        &dir("drawing-group-top"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    for (name, view) in [("across", "plan.top"), ("tall", "plan.front")] {
        let d = dimension(&o, name);
        assert_eq!(
            (d.view.as_str(), d.predicted, d.measured),
            (view, Some(50.0), Some(50.0)),
            "{d:?}"
        );
    }
}

/// A group is drawn from each side once, each where the third-angle group
/// draws it as it looks: anchored on the top, the right view would be turned.
/// And an item it does not have is not there to dimension. C0055, at check.
#[test]
fn a_group_that_cannot_be_drawn_as_named_is_refused_at_check() {
    let lexicon = Lexicon::base().expect("lexicon");
    let first = |tail: &str| {
        let r = check(&format!("{GROUP}{tail}"), &lexicon);
        r.problems()
            .first()
            .map(|p| (p.kind.code(), p.kind.message()))
    };
    let turned =
        first("cube drawing views :from top front right :scale 1:1 :at 100 mm 120 mm :as v\n");
    assert!(
        matches!(&turned, Some(("C0055", m)) if m.contains("anchored on the top view draws the right view turned")),
        "{turned:?}"
    );
    let twice = first("cube drawing views :from front front :scale 1:1 :at 100 mm 120 mm :as v\n");
    assert!(
        matches!(&twice, Some(("C0055", m)) if m.contains("front side twice")),
        "{twice:?}"
    );
    let missing = first(
        "cube drawing views :from front top :scale 1:1 :at 100 mm 120 mm :as v\ncube right-of v right-of dimension :kind distance-y :as h\n",
    );
    assert!(
        matches!(&missing, Some(("C0055", m)) if m.contains("draws no right view")),
        "{missing:?}"
    );
    // a side the drawing office does not name
    let left = first("cube drawing views :from front left :scale 1:1 :at 100 mm 120 mm :as v\n");
    assert!(left.is_some(), "{left:?}");
    assert!(
        first("cube drawing views :from front top right :scale 1:1 :at 100 mm 120 mm :as v\ncube front-of v front-of dimension :kind distance-x :as w\n")
            .is_none()
    );
}
