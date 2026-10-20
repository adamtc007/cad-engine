//! The emitted script: byte-stable against a reviewed golden file, and dumb.

use cad_freecad::api::body_to_python;
use cad_lower::api::lower;
use cad_vocab::api::{Lexicon, check};

const PLATE: &str = include_str!("../../../examples/plate.cad");
const GOLDEN: &str = "tests/golden/plate.py";

// ---- the emitted script ---------------------------------------------------------------

fn emitted() -> String {
    let lexicon = Lexicon::base().expect("the base lexicon");
    let r = check(PLATE, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    let mut b = lower(r.board(), r.program()).expect("lowers");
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
            "dm = []",
            "d = body.newObject(",
            "d.MapMode = ",
            "d.Placement = ",
            "dm.append(d)",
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
            "f.Size = ",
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

/// A datum is transport: the object, attached to nothing, placed by the board's numbers;
/// a turn about it names it.
#[test]
fn a_datum_axis_is_placed_by_numbers_and_a_turn_names_it() {
    use cad_lower::api::{Body, Datum, DatumShape, Feature, Mm, Placement, Sketch};
    let b = Body {
        name: "Part".into(),
        datums: vec![Datum {
            name: "spindle".into(),
            shape: DatumShape::Line,
            placement: Placement {
                origin: [60.0, 40.0, 0.0],
                ..Placement::xy(Mm(0.0))
            },
            after: 1,
        }],
        sketches: vec![
            Sketch::rectangle("outline", Mm(0.0), Mm(120.0), Mm(80.0)),
            Sketch::circle("bolt", Mm(60.0), Mm(90.0), Mm(40.0), Mm(3.0)),
        ],
        features: vec![
            Feature::Pad {
                name: "block".into(),
                sketch: 0,
                length: Mm(60.0),
            },
            Feature::PocketThrough {
                name: "hole1".into(),
                sketch: 1,
            },
            Feature::PolarPattern {
                name: "bolts".into(),
                original: "hole1".into(),
                direction: 1,
                about: Some("spindle".into()),
                angle: 360.0,
                occurrences: 6,
            },
        ],
    };
    let py = body_to_python(&b, "out/a.FCStd", "out/a.step");
    for line in [
        "d = body.newObject('PartDesign::Line', 'spindle')",
        "d.MapMode = 'Deactivated'",
        "d.Placement = App.Placement(V(60.0,40.0,0.0), App.Rotation(V(1.0,0.0,0.0), V(0.0,1.0,0.0), V(0.0,0.0,1.0), 'ZXY'))",
        "f.Axis = (doc.getObject('spindle'), [''])",
    ] {
        assert!(py.contains(line), "missing {line}\n{py}");
    }
    // made after the pad, before the sketch of the hole
    assert!(py.find("'PartDesign::Pad', 'block'") < py.find("'PartDesign::Line', 'spindle'"));
}

/// A fillet and a chamfer are transport: the object, the base with its edge
/// names, the number. No logic and no edge that was not named.
#[test]
fn dress_ups_are_emitted_as_the_base_the_edges_and_the_number() {
    use cad_lower::api::{Body, Feature, Mm};
    let b = Body {
        datums: Vec::new(),
        name: "Part".into(),
        sketches: Vec::new(),
        features: vec![
            Feature::Fillet {
                name: "corners".into(),
                base: "bore".into(),
                edges: vec!["Edge1".into(), "Edge2".into()],
                radius: Mm(5.0),
            },
            Feature::Chamfer {
                name: "lead_in".into(),
                base: "corners".into(),
                edges: vec!["Edge22".into()],
                size: Mm(1.0),
            },
        ],
    };
    let py = cad_freecad::api::body_to_python(&b, "out/a.FCStd", "out/a.step");
    for line in [
        "f = body.newObject('PartDesign::Fillet', 'corners')",
        "f.Base = (doc.getObject('bore'), [\"Edge1\",\"Edge2\"])",
        "f.Radius = 5.0",
        "f = body.newObject('PartDesign::Chamfer', 'lead_in')",
        "f.Base = (doc.getObject('corners'), [\"Edge22\"])",
        "f.Size = 1.0",
    ] {
        assert!(py.contains(line), "missing {line}\n{py}");
    }
}

/// A sketch on a face is made after the feature that owns the face, and placed by its frame.
#[test]
fn a_sketch_on_a_face_is_made_after_its_base_and_placed_by_its_frame() {
    use cad_lower::api::{Body, Feature, Mm, Placement, Sketch};
    let mut seat = Sketch::circle("seat", Mm(2.0), Mm(20.0), Mm(10.0), Mm(2.0));
    // the front of the block: facing -y, drawn along x with v up
    seat.frame = Placement {
        origin: [20.0, 0.0, 5.0],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 0.0, 1.0],
        z: [0.0, -1.0, 0.0],
    };
    seat.after = 1;
    let b = Body {
        datums: Vec::new(),
        name: "Part".into(),
        sketches: vec![
            Sketch::rectangle("outline", Mm(0.0), Mm(40.0), Mm(20.0)),
            seat,
        ],
        features: vec![
            Feature::Pad {
                name: "block".into(),
                sketch: 0,
                length: Mm(10.0),
            },
            Feature::PocketThrough {
                name: "bore".into(),
                sketch: 1,
            },
        ],
    };
    let py = cad_freecad::api::body_to_python(&b, "out/a.FCStd", "out/a.step");
    let at = |needle: &str| {
        py.find(needle)
            .unwrap_or_else(|| panic!("missing {needle}\n{py}"))
    };
    let (outline, pad, seat_at, pocket) = (
        at("'Sketcher::SketchObject', 'outline'"),
        at("'PartDesign::Pad', 'block'"),
        at("'Sketcher::SketchObject', 'seat'"),
        at("'PartDesign::Pocket', 'bore'"),
    );
    assert!(outline < pad && pad < seat_at && seat_at < pocket, "{py}");
    assert!(py.contains("s.AttachmentSupport = (xy, [''])"), "{py}");
    assert!(
        py.contains("s.AttachmentOffset = App.Placement(V(20.0,0.0,5.0), App.Rotation(V(1.0,0.0,0.0), V(0.0,0.0,1.0), V(0.0,-1.0,0.0), 'ZXY'))"),
        "{py}"
    );
    assert!(py.contains("f.Profile = sk[1]"), "{py}");
}

#[test]
fn a_blind_pocket_is_a_length_and_an_up_to_pocket_names_its_resolved_face() {
    use cad_lower::api::{Body, Feature, Mm, Sketch};
    let b = Body {
        datums: Vec::new(),
        name: "Part".into(),
        sketches: vec![
            Sketch::rectangle("outline", Mm(0.0), Mm(40.0), Mm(20.0)),
            Sketch::rectangle("a", Mm(10.0), Mm(5.0), Mm(5.0)),
            Sketch::rectangle("b", Mm(10.0), Mm(5.0), Mm(5.0)),
        ],
        features: vec![
            Feature::Pad {
                name: "block".into(),
                sketch: 0,
                length: Mm(10.0),
            },
            Feature::PocketBlind {
                name: "blind".into(),
                sketch: 1,
                depth: Mm(4.0),
            },
            Feature::PocketUpTo {
                name: "upto".into(),
                sketch: 2,
                base: "block".into(),
                face: "Face3".into(),
            },
        ],
    };
    let py = cad_freecad::api::body_to_python(&b, "out/a.FCStd", "out/a.step");
    assert!(py.contains("f.Type = 'Length'\nf.Length = 4.0"), "{py}");
    assert!(
        py.contains("f.Type = 'UpToFace'\nf.UpToFace = (doc.getObject('block'), [\"Face3\"])"),
        "{py}"
    );
}

#[test]
fn patterns_are_emitted_as_the_original_the_direction_and_the_numbers() {
    use cad_lower::api::{Along, Body, Feature, Mm, Row, Sketch};
    let b = Body {
        datums: Vec::new(),
        name: "Part".into(),
        sketches: vec![
            Sketch::rectangle("outline", Mm(0.0), Mm(40.0), Mm(20.0)),
            Sketch::circle("bolt", Mm(10.0), Mm(5.0), Mm(5.0), Mm(1.0)),
        ],
        features: vec![
            Feature::Pad {
                name: "block".into(),
                sketch: 0,
                length: Mm(10.0),
            },
            Feature::PocketThrough {
                name: "hole1".into(),
                sketch: 1,
            },
            Feature::LinearPattern {
                name: "row".into(),
                original: "hole1".into(),
                direction: 1,
                along: Along::Y,
                spacing: Mm(7.0),
                occurrences: 3,
            },
            Feature::PolarPattern {
                about: None,
                name: "ring".into(),
                original: "hole1".into(),
                direction: 1,
                angle: 360.0,
                occurrences: 6,
            },
            Feature::GridPattern {
                name: "grid".into(),
                original: "hole1".into(),
                direction: 1,
                rows: vec![
                    Row {
                        along: Along::X,
                        spacing: Mm(8.0),
                        occurrences: 2,
                    },
                    Row {
                        along: Along::Y,
                        spacing: Mm(9.0),
                        occurrences: 4,
                    },
                ],
            },
        ],
    };
    let py = cad_freecad::api::body_to_python(&b, "out/a.FCStd", "out/a.step");
    for line in [
        "f = body.newObject('PartDesign::LinearPattern', 'row')",
        "f.Originals = [doc.getObject('hole1')]",
        "f.Direction = (sk[1], ['V_Axis'])",
        "f.Mode = 'Spacing'",
        "f.Offset = 7.0",
        "f.Occurrences = 3",
        "f = body.newObject('PartDesign::PolarPattern', 'ring')",
        "f.Axis = (sk[1], ['N_Axis'])",
        "f.Angle = 360.0",
        "f.Occurrences = 6",
        "f = body.newObject('PartDesign::MultiTransform', 'grid')",
        "t0 = body.newObject('PartDesign::LinearPattern', 'grid_0')",
        "t0.Offset = 8.0",
        "t1.Direction = (sk[1], ['V_Axis'])",
        "t1.Offset = 9.0",
        "t1.Occurrences = 4",
        "f.Transformations = [t0, t1]",
    ] {
        assert!(py.contains(line), "missing {line}\n{py}");
    }
}
