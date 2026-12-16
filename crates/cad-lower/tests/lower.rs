//! Lowering the checked plate: the typed model and the numbers that reach the
//! kernel, which are the tokens.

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

use cad_board::api::shape::{
    Curve, EdgeInfo, ElementName, FaceInfo, Origin, Shape, Surface, Topology,
};
use cad_document::api::part::{Body, Cons, Feature, Geom, Mm, Placement, Pos};
use cad_lower::api::lower::{LowerError, lower, lower_prefix};
use cad_vocab::api::{
    check::{Known, Oracle, Report, Views, check},
    fixtures::check_resolved,
    lexicon::Lexicon,
};

const PLATE: &str = include_str!("../../../examples/plate.cad");

fn lexicon() -> Lexicon {
    match Lexicon::base() {
        Ok(l) => l,
        Err(e) => panic!("{e:?}"),
    }
}

fn checked(src: &str) -> Report {
    let r = check(src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems());
    r
}

fn plate() -> Body {
    let r = checked(PLATE);
    match lower(r.board(), r.program()) {
        Ok(b) => b,
        Err(e) => panic!("{e:?}"),
    }
}

#[test]
fn the_plate_lowers_to_two_sketches_and_two_features() {
    let b = plate();
    assert_eq!(b.name, "Part");
    let names: Vec<&str> = b.sketches.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["outline", "bore"]);
    assert_eq!(b.sketches[0].frame, Placement::xy(Mm(0.0)));
    assert_eq!(b.sketches[1].frame, Placement::xy(Mm(10.0)));
    assert_eq!(
        b.features,
        vec![
            Feature::Pad {
                name: "pad".into(),
                sketch: 0,
                length: Mm(10.0)
            },
            Feature::PocketThrough {
                name: "hole".into(),
                sketch: 1
            },
        ]
    );
}

/// Every constraint value is a number the tokens gave.
#[test]
fn constraint_values_are_the_tokens_verbatim() {
    let b = plate();
    let rect = &b.sketches[0];
    assert!(rect.cons.contains(&Cons::LengthX(0, Mm(40.0))));
    assert!(rect.cons.contains(&Cons::LengthY(1, Mm(20.0))));
    assert!(rect.cons.contains(&Cons::AtOrigin(0, Pos::Start)));
    let bore = &b.sketches[1];
    assert_eq!(
        bore.cons,
        vec![
            Cons::Diameter(0, Mm(10.0)),
            Cons::OffsetX(0, Pos::Centre, Mm(12.0)),
            Cons::OffsetY(0, Pos::Centre, Mm(10.0)),
        ]
    );
    // the diameter is not halved on the way: only the starting circle is
    assert_eq!(
        bore.geom,
        vec![Geom::Circle {
            c: (12.0, 10.0),
            r: Mm(5.0)
        }]
    );
}

#[test]
fn a_multi_profile_sketch_lowers_each_profile_with_its_own_indices() {
    let src = "xy sketch slab :at 0 mm\n  origin 40 mm 20 mm rect\n  12 mm 10 mm at Ø6 mm circle\n  28 mm 10 mm at Ø6 mm circle\nend-sketch\nslab 10 mm pad :as body\n";
    let r = checked(src);
    let b = match lower(r.board(), r.program()) {
        Ok(b) => b,
        Err(e) => panic!("{e:?}"),
    };
    let s = &b.sketches[0];
    assert_eq!(s.geom.len(), 6);
    assert!(s.cons.contains(&Cons::Diameter(4, Mm(6.0))));
    assert!(s.cons.contains(&Cons::Diameter(5, Mm(6.0))));
    assert!(s.cons.contains(&Cons::OffsetX(5, Pos::Centre, Mm(28.0))));
    assert_eq!(
        b.features,
        vec![Feature::Pad {
            name: "body".into(),
            sketch: 0,
            length: Mm(10.0)
        }]
    );
}

#[test]
fn a_rectangle_off_the_origin_is_pinned_by_two_offsets() {
    let r = checked("xy sketch s :at 0 mm 5 mm 5 mm at 30 mm 10 mm rect end-sketch\ns 3 mm pad\n");
    let b = lower(r.board(), r.program()).expect("lowers");
    assert!(
        b.sketches[0]
            .cons
            .contains(&Cons::OffsetX(0, Pos::Start, Mm(5.0)))
    );
    assert!(
        b.sketches[0]
            .cons
            .contains(&Cons::OffsetY(0, Pos::Start, Mm(5.0)))
    );
}

/// Object names are safe: a scoped label has no dot.
#[test]
fn scoped_labels_become_safe_object_names() {
    let src = ": slab ( -- sketch )\n  gloss \"the slab\" example \"slab :as base\"\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\nslab :as left\nleft 3 mm pad\n";
    let r = checked(src);
    let b = lower(r.board(), r.program()).expect("lowers");
    assert_eq!(b.sketches[0].name, "left_b");
}

// ---- refusals -----------------------------------------------------------------------

#[test]
fn a_board_and_program_that_disagree_are_refused() {
    let r = checked(PLATE);
    let other = checked("xy sketch s :at 0 mm origin 10 mm 10 mm rect end-sketch\ns 3 mm pad\n");
    assert!(matches!(
        lower(r.board(), other.program()),
        Err(LowerError::Mismatch { .. })
    ));
}

#[test]
fn an_incomplete_program_is_refused() {
    // a sketch with no `:at` has no plane: its numbers are not all known
    let r = check(
        "xy sketch s origin 10 mm 10 mm rect end-sketch\ns 5 mm pad\n",
        &lexicon(),
    );
    assert!(r.has_errors());
    assert!(!r.program().complete());
    assert_eq!(lower(r.board(), r.program()), Err(LowerError::Incomplete));
}

#[test]
fn a_point_on_one_axis_is_on_it_at_a_distance() {
    let r = checked("xy sketch s :at 0 mm 0 mm 5 mm at 10 mm 10 mm rect end-sketch\ns 3 mm pad\n");
    let body = lower(r.board(), r.program()).expect("lowers");
    let cons = &body.sketches[0].cons;
    assert!(cons.contains(&Cons::OnAxisY(0, Pos::Start)), "{cons:?}");
    assert!(
        cons.contains(&Cons::OffsetY(0, Pos::Start, Mm(5.0))),
        "{cons:?}"
    );
}

#[test]
fn an_unpredicted_pad_still_lowers() {
    // a pad onto an existing solid is unpredicted (warning), but it is still a pad to build
    let src = "xy sketch a :at 0 mm origin 40 mm 20 mm rect end-sketch\nxy sketch b :at 0 mm 5 mm 5 mm at 10 mm 10 mm rect end-sketch\na 10 mm pad\nb 5 mm pad :as second\n";
    let r = check(src, &lexicon());
    assert_eq!(r.unpredicted(), 1);
    assert!(!r.has_errors());
    let body = lower(r.board(), r.program()).expect("lowers");
    assert_eq!(body.features.len(), 2);
}

/// A sketch the board does not hold as fully constrained is not lowered,
/// whatever the program says (check before execute, Law 5).
#[test]
fn a_sketch_that_is_not_fully_constrained_is_refused() {
    use cad_board::api::{
        board::{Board, SketchState},
        kinds::{ConstraintKind::Coincident, SketchGeometryKind},
        ledger::{ProfileShape, SketchDof},
    };
    let dof = SketchDof::default()
        .geometry(SketchGeometryKind::Line, 4)
        .expect("lines have a count")
        .constraint(Coincident, 4);
    let mut b = Board::new();
    let s = b.add_sketch("Loose", dof);
    b.add_profile(s, ProfileShape::Polygon { sides: 4 })
        .expect("sketch");
    b.record_solve(s, dof.remaining())
        .expect("solver at the ledger");
    // the program of the same sketch, checked fully constrained
    let r = checked("xy sketch Loose :at 0 mm origin 10 mm 10 mm rect end-sketch\n");
    assert_eq!(
        lower(&b, r.program()),
        Err(LowerError::SketchNotConstrained {
            label: "Loose".into(),
            state: Some(SketchState::Solved { dof: 8 })
        })
    );
}

// ---- dress-ups -----------------------------------------------------------------

/// The shape an oracle gives a 40 x 20 x 10 pad: six faces and twelve edges.
fn pad_shape() -> Shape {
    let plane = |name: &str, normal: [f64; 3], offset: f64, origin| FaceInfo {
        name: ElementName::new(name),
        surface: Surface::Plane { normal, offset },
        centre: [0.0; 3],
        boundary: [0.0; 3],
        area: 1.0,
        origin,
        inward: false,
        bounds: None,
        source: None,
        from: None,
        carved: false,
    };
    let faces = vec![
        plane("Face1", [0.0, -1.0, 0.0], 0.0, Origin::Lateral),
        plane("Face2", [1.0, 0.0, 0.0], 40.0, Origin::Lateral),
        plane("Face3", [0.0, 1.0, 0.0], 20.0, Origin::Lateral),
        plane("Face4", [-1.0, 0.0, 0.0], 0.0, Origin::Lateral),
        plane("Face5", [0.0, 0.0, -1.0], 0.0, Origin::StartCap),
        plane("Face6", [0.0, 0.0, 1.0], 10.0, Origin::EndCap),
    ];
    let c = [[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]];
    let sides = ["Face1", "Face2", "Face3", "Face4"];
    let line = |name: String, a: [f64; 3], b: [f64; 3], f: [&str; 2]| EdgeInfo {
        name: ElementName::new(name),
        curve: Curve::Line { from: a, to: b },
        faces: f.iter().map(|x| ElementName::new(*x)).collect(),
        origin: Origin::Other,
        ends: [a, b],
    };
    let mut edges = Vec::new();
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        edges.push(line(
            format!("Edge{}", 1 + i),
            [a[0], a[1], 0.0],
            [a[0], a[1], 10.0],
            [sides[(i + 3) % 4], sides[i]],
        ));
        edges.push(line(
            format!("Edge{}", 5 + i),
            [a[0], a[1], 0.0],
            [b[0], b[1], 0.0],
            [sides[i], "Face5"],
        ));
        edges.push(line(
            format!("Edge{}", 9 + i),
            [a[0], a[1], 10.0],
            [b[0], b[1], 10.0],
            [sides[i], "Face6"],
        ));
    }
    Shape {
        faces,
        edges,
        vertices: Vec::new(),
        tool: Vec::new(),
        geometry_only: false,
    }
}

const DRESSED: &str = "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\noutline 10 mm pad :as block\nblock sides-of edges-of vertical 5 mm fillet :as corners\n";

fn resolved(src: &str) -> Report {
    let l = lexicon();
    let mut t = Topology::new();
    t.insert("block", pad_shape());
    // the fillet's own shape is not needed to lower it
    let r = check_resolved(
        src,
        &l,
        &Known::new(),
        Some(Oracle {
            topology: &t,
            nodes: usize::MAX,
            views: &Views::new(),
        }),
    );
    assert!(!r.has_errors(), "{:?}", r.problems());
    r
}

#[test]
fn a_fillet_lowers_to_the_names_of_its_resolved_edges_and_the_number_written() {
    let r = resolved(DRESSED);
    let body = lower(r.board(), r.program()).expect("lowers");
    assert_eq!(
        body.features[1],
        Feature::Fillet {
            name: "corners".into(),
            base: "block".into(),
            edges: ["Edge1", "Edge2", "Edge3", "Edge4"]
                .map(String::from)
                .to_vec(),
            radius: Mm(5.0),
        }
    );
}

#[test]
fn a_chamfer_lowers_the_same_way() {
    let r = resolved(
        &DRESSED
            .replace("5 mm fillet", "1 mm chamfer")
            .replace("corners", "bevel"),
    );
    let body = lower(r.board(), r.program()).expect("lowers");
    assert!(
        matches!(&body.features[1], Feature::Chamfer { name, size, .. } if name == "bevel" && *size == Mm(1.0))
    );
}

/// No edge reaches the kernel except as a Resolved set.
#[test]
fn a_dress_up_whose_edges_are_not_resolved_is_not_lowered() {
    let r = check(DRESSED, &lexicon());
    assert!(!r.has_errors(), "{:?}", r.problems());
    assert_eq!(
        lower(r.board(), r.program()),
        Err(LowerError::UnresolvedEdges {
            label: "corners".into()
        })
    );
}

#[test]
fn the_part_before_a_dress_up_lowers_by_itself() {
    let r = check(DRESSED, &lexicon());
    let body = lower_prefix(r.board(), r.program(), 2).expect("the sketch and the pad");
    assert_eq!(body.sketches.len(), 1);
    assert_eq!(body.features.len(), 1);
    assert_eq!(
        lower_prefix(r.board(), r.program(), 4),
        Err(LowerError::PrefixTooLong { wanted: 4, have: 3 })
    );
}

// ---- a sketch on a face -----------------------------------------------------------

const ON_A_FACE: &str = "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\noutline 10 mm pad :as block\nblock top-of sketch seat :at 2 mm\n  block top-of centre-of Ø4 mm circle\nend-sketch\nseat through pocket\n";

/// The shapes for `ON_A_FACE`: the pad's, with its top face's centre (and the
/// centre of its boundary) where the kernel puts it.
fn shapes_with_a_centred_top() -> Topology {
    let mut shape = pad_shape();
    for f in &mut shape.faces {
        if f.name == ElementName::new("Face6") {
            f.centre = [20.0, 10.0, 10.0];
            f.boundary = [20.0, 10.0, 10.0];
        }
    }
    let mut t = Topology::new();
    t.insert("block", shape);
    t
}

#[test]
fn a_sketch_on_a_face_lowers_to_the_faces_frame_and_the_centre_the_kernel_gave() {
    let t = shapes_with_a_centred_top();
    let l = lexicon();
    let r = check_resolved(
        ON_A_FACE,
        &l,
        &Known::new(),
        Some(Oracle {
            topology: &t,
            nodes: usize::MAX,
            views: &Views::new(),
        }),
    );
    assert!(!r.has_errors(), "{:?}", r.problems());
    let body = lower(r.board(), r.program()).expect("lowers");
    let seat = &body.sketches[1];
    // made after the pad; its frame is the face's, its origin at the face's
    // centre (a fact the kernel gave) lifted 2 mm along the face's normal
    assert_eq!(seat.after, 1);
    assert_eq!(
        seat.frame,
        Placement {
            origin: [20.0, 10.0, 12.0],
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            z: [0.0, 0.0, 1.0],
        }
    );
    // the centre of the face is the origin of that frame; the diameter is the token
    assert_eq!(
        seat.cons,
        vec![Cons::Diameter(0, Mm(4.0)), Cons::AtOrigin(0, Pos::Centre)]
    );
    // the plane sketch keeps its place in the history too
    assert_eq!(
        (body.sketches[0].after, body.sketches[0].frame),
        (0, Placement::xy(Mm(0.0)))
    );
}

#[test]
fn a_sketch_whose_face_is_not_resolved_is_not_lowered() {
    let r = check(ON_A_FACE, &lexicon());
    assert!(!r.has_errors(), "{:?}", r.problems());
    assert_eq!(
        lower(r.board(), r.program()),
        Err(LowerError::NoFrame {
            label: "seat".into()
        })
    );
    // what comes before it lowers by itself
    assert!(lower_prefix(r.board(), r.program(), 2).is_ok());
}

/// The title block's scale is read from the sheet's views (T3.0): the one
/// scale they share as a ratio, `AS SHOWN` where they differ, blank with none;
/// the texts are the source's, and blank where it said nothing.
#[test]
fn a_sheets_title_block_is_its_texts_and_the_scale_of_its_views() {
    const BASE: &str = "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\n";
    let pages = |sheet: &str, views: &str| {
        let r = checked(&format!("{BASE}{sheet}{views}"));
        lower(r.board(), r.program()).expect("lowers").drawing.pages
    };
    let view = |scale: &str, name: &str| {
        format!("cube drawing views :from front :scale {scale} :at 80 mm 150 mm :as {name}\n")
    };
    let titled =
        "sheet :size A4 :title \"Cube, rev A\" :number \"C-1\" :drawn-by \"AT\" :as drawing\n";
    let p = pages(titled, &view("1:2", "a"));
    let [page] = p.as_slice() else {
        panic!("{p:?}")
    };
    assert_eq!(
        (
            page.title.as_str(),
            page.number.as_str(),
            page.drawn_by.as_str()
        ),
        ("Cube, rev A", "C-1", "AT")
    );
    assert_eq!(page.scale, "1:2");
    // no text given: blank, never the template's
    let bare = "sheet :size A4 :as drawing\n";
    let p = pages(bare, &view("2:1", "a"));
    assert_eq!(
        (
            p[0].title.as_str(),
            p[0].number.as_str(),
            p[0].drawn_by.as_str()
        ),
        ("", "", "")
    );
    assert_eq!(p[0].scale, "2:1");
    assert_eq!(pages(bare, &view("1:1", "a"))[0].scale, "1:1");
    assert_eq!(pages(bare, &view("1:4", "a"))[0].scale, "1:4");
    // several scales: as shown; two views at one: that scale; none: blank
    let two = format!("{}{}", view("1:2", "a"), view("1:1", "b"));
    assert_eq!(pages(bare, &two)[0].scale, "AS SHOWN");
    let same = format!("{}{}", view("1:2", "a"), view("1:2", "b"));
    assert_eq!(pages(bare, &same)[0].scale, "1:2");
    assert_eq!(pages(bare, "")[0].scale, "");
}

/// T7.3 step 0e (ruled 2026-10-28 on cad-core-027 OQ2): a slanted line's
/// end, rebuilt by the kernel from its start and a unit direction, carries
/// last-bit noise (x 9.4e-16 for 0); joined to the next line's exact start by
/// a coincidence, the solver kept one or the other run to run under load
/// (Appendix A). Where a slanted line meets a line, its end is pinned at its
/// own exact coordinate, the one the next line starts at: one vertex, and no
/// coincidence for the solver to find.
#[test]
fn a_slanted_lines_end_is_pinned_where_the_next_line_starts() {
    let r = checked(
        "xy sketch profile :at 0 mm
  -30 mm 0 mm at Ø72.5 mm shoulder :as register-end
  taper :to Ø80 mm :over 30 mm :as register
  Ø140 mm shoulder :as face
  15 mm journal :as rim
  Ø0 mm shoulder :as top
  -30 mm 0 mm at line :as axis
end-sketch
profile revolve :about x :as cassette
",
    );
    let body = lower(r.board(), r.program()).expect("lowers");
    let s = &body.sketches[0];
    // the taper: the second line, from (-30, 36.25) to (0, 40)
    assert!(
        s.cons.contains(&Cons::OnAxisY(1, Pos::End))
            && s.cons.contains(&Cons::OffsetY(1, Pos::End, Mm(40.0))),
        "{:?}",
        s.cons
    );
    assert!(
        !s.cons
            .contains(&Cons::Coincident(1, Pos::End, 2, Pos::Start)),
        "{:?}",
        s.cons
    );
    // a square corner keeps its coincidence
    assert!(
        s.cons
            .contains(&Cons::Coincident(2, Pos::End, 3, Pos::Start)),
        "{:?}",
        s.cons
    );
}
