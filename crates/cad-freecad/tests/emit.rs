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
    assert!(r.is_clean(), "{:?}", r.problems);
    let mut b = lower(&r.board, &r.program).expect("lowers");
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

/// A fillet and a chamfer are transport: the object, the base with its edge
/// names, the number. No logic and no edge that was not named.
#[test]
fn dress_ups_are_emitted_as_the_base_the_edges_and_the_number() {
    use cad_lower::api::{Body, Feature, Mm};
    let b = Body {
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
