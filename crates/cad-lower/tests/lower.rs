//! Lowering the checked plate: the typed model, the numbers that reach the
//! kernel, and the emitted script, byte for byte against a reviewed golden file.

use cad_lower::api::{Body, Cons, Feature, Geom, LowerError, Mm, Pos, body_to_python, lower};
use cad_vocab::api::{Lexicon, Program, Report, check};

const PLATE: &str = include_str!("../../../examples/plate.cad");
const GOLDEN: &str = "tests/golden/plate.py";

fn lexicon() -> Lexicon {
    match Lexicon::base() {
        Ok(l) => l,
        Err(e) => panic!("{e:?}"),
    }
}

fn checked(src: &str) -> Report {
    let r = check(src, &lexicon());
    assert!(r.is_clean(), "{:?}", r.problems);
    r
}

fn plate() -> Body {
    let r = checked(PLATE);
    match lower(&r.board, &r.program) {
        Ok(b) => b,
        Err(e) => panic!("{e:?}"),
    }
}

#[test]
fn the_plate_lowers_to_two_sketches_and_two_features() {
    let b = plate();
    assert_eq!(b.name, "Part");
    let names: Vec<&str> = b.sketches.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["Outline", "Bore"]);
    assert_eq!(b.sketches[0].z, Mm(0.0));
    assert_eq!(b.sketches[1].z, Mm(10.0));
    assert_eq!(
        b.features,
        vec![
            Feature::Pad {
                name: "Pad".into(),
                sketch: 0,
                length: Mm(10.0)
            },
            Feature::PocketThrough {
                name: "Hole".into(),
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
    let b = match lower(&r.board, &r.program) {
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
            name: "Body".into(),
            sketch: 0,
            length: Mm(10.0)
        }]
    );
}

#[test]
fn a_rectangle_off_the_origin_is_pinned_by_two_offsets() {
    let r = checked("xy sketch s :at 0 mm 5 mm 5 mm at 30 mm 10 mm rect end-sketch\ns 3 mm pad\n");
    let b = lower(&r.board, &r.program).expect("lowers");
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
    let src = ": blank ( -- sketch )\n  \\ the blank\n  \\ example: blank :as base\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\nblank :as left\nleft 3 mm pad\n";
    let r = checked(src);
    let b = lower(&r.board, &r.program).expect("lowers");
    assert_eq!(b.sketches[0].name, "Left_b");
}

// ---- refusals -----------------------------------------------------------------------

#[test]
fn a_board_and_program_that_disagree_are_refused() {
    let r = checked(PLATE);
    let other = checked("xy sketch s :at 0 mm origin 10 mm 10 mm rect end-sketch\ns 3 mm pad\n");
    assert!(matches!(
        lower(&r.board, &other.program),
        Err(LowerError::Mismatch { .. })
    ));
}

#[test]
fn an_incomplete_program_is_refused() {
    let r = checked(PLATE);
    let mut p: Program = r.program.clone();
    p.complete = false;
    assert_eq!(lower(&r.board, &p), Err(LowerError::Incomplete));
}

#[test]
fn a_point_on_one_axis_is_an_explicit_gap() {
    let r = checked("xy sketch s :at 0 mm 0 mm 5 mm at 10 mm 10 mm rect end-sketch\ns 3 mm pad\n");
    assert_eq!(
        lower(&r.board, &r.program),
        Err(LowerError::PointOnOneAxis { label: "S".into() })
    );
}

#[test]
fn an_unpredicted_pad_still_lowers() {
    // a pad onto an existing solid is unpredicted (warning), but it is still a pad to build
    let src = "xy sketch a :at 0 mm origin 40 mm 20 mm rect end-sketch\nxy sketch b :at 0 mm 5 mm 5 mm at 10 mm 10 mm rect end-sketch\na 10 mm pad\nb 5 mm pad :as second\n";
    let r = check(src, &lexicon());
    assert_eq!(r.unpredicted, 1);
    assert!(!r.has_errors());
    let body = lower(&r.board, &r.program).expect("lowers");
    assert_eq!(body.features.len(), 2);
}

// ---- the emitted script ---------------------------------------------------------------

fn emitted() -> String {
    let mut b = plate();
    b.name = "Plate".into();
    body_to_python(&b, "out/Plate.FCStd", "out/Plate.step")
}

/// The script for the plate is byte-stable. Regenerate with `CAD_UPDATE_GOLDEN=1`
/// and review the diff; the receipt carries the reviewed text.
#[test]
fn the_plates_script_is_byte_stable() {
    let got = emitted();
    if std::env::var_os("CAD_UPDATE_GOLDEN").is_some() {
        std::fs::write(GOLDEN, &got).expect("write golden");
    }
    let want = std::fs::read_to_string(GOLDEN).expect("golden file");
    assert_eq!(
        got, want,
        "the emitted script changed; review and regenerate"
    );
}

/// Law 3: the part of the script that builds the document only creates
/// objects and sets properties: no branching, no loops, no definitions, and
/// every statement is one of the known shapes. (The report half after
/// `doc.recompute()` reads facts back; it is T0's and has its own loop.)
#[test]
fn the_building_half_of_the_script_holds_no_logic() {
    let py = emitted();
    // T0's one lookup, the origin plane by its role, is the only comprehension
    let building: String = py
        .split("doc.recompute()")
        .next()
        .expect("a building half")
        .lines()
        .filter(|l| !l.starts_with("xy = [f for f in body.Origin.OriginFeatures if f.Role =="))
        .map(|l| format!("{l}\n"))
        .collect();
    for banned in [
        " if ",
        "for ",
        "while ",
        "lambda",
        "try:",
        "def ",
        "import os",
        "import sys",
    ] {
        assert!(
            !building.contains(banned),
            "{banned:?} in the building half"
        );
    }
    for line in building.lines() {
        let known = [
            "import ",
            "V = ",
            "doc = ",
            "body = ",
            "sk = []",
            "s = body.newObject(",
            "s.AttachmentSupport = ",
            "s.MapMode = ",
            "s.AttachmentOffset = ",
            "s.addGeometry(",
            "s.addConstraint(",
            "sk.append(s)",
            "f = body.newObject(",
            "f.Profile = ",
            "f.Length = ",
            "f.Type = ",
            "f.Base = ",
            "f.Radius = ",
            "f.Originals = ",
            "f.Direction = ",
            "f.Occurrences = ",
        ];
        assert!(
            known.iter().any(|k| line.starts_with(k)),
            "an unknown statement shape in the building half: {line}"
        );
    }
}

/// A sketch the board does not hold as fully constrained is not lowered,
/// whatever the program says (check before execute, Law 5).
#[test]
fn a_sketch_that_is_not_fully_constrained_is_refused() {
    use cad_board::api::{
        Board, ConstraintKind::Coincident, ProfileShape, SketchDof, SketchGeometryKind, SketchState,
    };
    use cad_vocab::api::{Item, Profile, SketchItem};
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
    let mut p = Program::new();
    p.items.push(Item::Sketch(SketchItem {
        label: "Loose".into(),
        offset: 0.0,
        profiles: vec![Profile::rect((0.0, 0.0), 10.0, 10.0)],
    }));
    assert_eq!(
        lower(&b, &p),
        Err(LowerError::SketchNotConstrained {
            label: "Loose".into(),
            state: Some(SketchState::Solved { dof: 8 })
        })
    );
}
