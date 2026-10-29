//! The emitted script: byte-stable against a reviewed golden file, and dumb.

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

use cad_freecad::api::body_to_python;
use cad_lower::api::lower::lower;
use cad_vocab::api::{check::check, lexicon::Lexicon};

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
            // a comment for the reader: what the script is, and what each half does
            "# ",
            // configuration, not logic: no backup of a document saved over
            "App.ParamGet('User parameter:BaseApp/Preferences/Document').SetBool('CreateBackupFiles', False)",
            // where the facts go: a file of their own, opened, not decided
            "_facts = open(",
            "V = ",
            "doc = ",
            "body = ",
            "bodies = [body]",
            "ops = []",
            "sk = []",
            "dm = []",
            "pg = []",
            "gr = []",
            "vw = []",
            "views = {}",
            "dd = []",
            "bl = []",
            "tb = []",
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
            // which objects the report gives in full: told, not decided
            "full = [",
            "tools = [",
            "chk = [",
            // a body the history starts, and a solid operation (T4.3)
            "body = doc.addObject('PartDesign::Body', ",
            "body.BaseFeature = ",
            "xy = [f for f in body.Origin.OriginFeatures",
            "bodies.append(body)",
            "f = doc.addObject('Part::",
            "f.Shapes = ",
            "f.Base = ",
            "f.Tool = ",
            "f.Refine = ",
            "ops.append(f)",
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
    use cad_lower::api::{
        drawing::Drawing,
        part::{Body, Datum, DatumShape, Feature, Mm, Placement, Sketch},
    };
    let b = Body {
        in_full: Vec::new(),
        valid_of: Vec::new(),
        name: "Part".into(),
        bodies: Vec::new(),
        datums: vec![Datum {
            name: "spindle".into(),
            shape: DatumShape::Line,
            placement: Placement {
                origin: [60.0, 40.0, 0.0],
                ..Placement::xy(Mm(0.0))
            },
            after: 1,
        }],
        drawing: Drawing::default(),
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
    use cad_lower::api::{
        drawing::Drawing,
        part::{Body, Feature, Mm},
    };
    let b = Body {
        in_full: Vec::new(),
        valid_of: Vec::new(),
        datums: Vec::new(),
        bodies: Vec::new(),
        drawing: Drawing::default(),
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
    use cad_lower::api::{
        drawing::Drawing,
        part::{Body, Feature, Mm, Placement, Sketch},
    };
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
        in_full: Vec::new(),
        valid_of: Vec::new(),
        datums: Vec::new(),
        bodies: Vec::new(),
        drawing: Drawing::default(),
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
    use cad_lower::api::{
        drawing::Drawing,
        part::{Body, Feature, Mm, Sketch},
    };
    let b = Body {
        in_full: Vec::new(),
        valid_of: Vec::new(),
        datums: Vec::new(),
        bodies: Vec::new(),
        drawing: Drawing::default(),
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
    use cad_lower::api::{
        drawing::Drawing,
        part::{Along, Body, Feature, Mm, Row, Sketch},
    };
    let b = Body {
        in_full: Vec::new(),
        valid_of: Vec::new(),
        datums: Vec::new(),
        bodies: Vec::new(),
        drawing: Drawing::default(),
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

/// Law 3 for drawings: TechDraw's document objects with their properties set
/// as the GUI sets them, every name a string the board resolved; nothing of
/// TechDraw's Python helper paths, no GUI module, no command.
#[test]
fn a_drawing_is_objects_and_properties_and_nothing_of_techdraws_helpers() {
    use cad_lower::api::{
        drawing::{
            Dim, DimKind, DimText, Drawing, ExportKind, GroupItem, ItemKind, Looking, Measured,
            Page, PageBalloon, PageExport, PageSize, PageTable, PartView, ProjGroup, SectionCut,
        },
        part::{Body, Feature, Mm, Sketch, SolidExport, SolidFormat},
    };
    let b = Body {
        in_full: Vec::new(),
        valid_of: Vec::new(),
        name: "Part".into(),
        datums: Vec::new(),
        bodies: Vec::new(),
        sketches: vec![Sketch::rectangle("outline", Mm(0.0), Mm(50.0), Mm(50.0))],
        features: vec![Feature::Pad {
            name: "cube".into(),
            sketch: 0,
            length: Mm(50.0),
        }],
        drawing: Drawing {
            pages: vec![Page {
                name: "drawing".into(),
                size: PageSize::A4,
                title: "Cube".into(),
                number: "C-1".into(),
                drawn_by: "Ø 'AT'".into(),
                scale: "AS SHOWN".into(),
                revision: "A".into(),
                date: "2026-10-22".into(),
                material: String::new(),
                page: "1 of 1".into(),
            }],
            groups: vec![ProjGroup {
                name: "views".into(),
                page: "drawing".into(),
                scale: 0.5,
                x: 100.0,
                y: 120.0,
            }],
            views: vec![
                PartView {
                    name: "front_view".into(),
                    page: "drawing".into(),
                    direction: [0.0, -1.0, 0.0],
                    x_direction: [1.0, 0.0, 0.0],
                    scale: 0.5,
                    x: 80.0,
                    y: 150.0,
                    in_group: None,
                    section: None,
                    marks: Vec::new(),
                },
                PartView {
                    name: "views_front".into(),
                    page: "drawing".into(),
                    direction: [0.0, -1.0, 0.0],
                    x_direction: [1.0, 0.0, 0.0],
                    scale: 0.5,
                    x: 100.0,
                    y: 120.0,
                    in_group: Some(GroupItem {
                        group: "views".into(),
                        kind: ItemKind::Front,
                    }),
                    section: None,
                    marks: Vec::new(),
                },
                PartView {
                    name: "views_top".into(),
                    page: "drawing".into(),
                    direction: [0.0, 0.0, 1.0],
                    x_direction: [1.0, 0.0, 0.0],
                    scale: 0.5,
                    x: 100.0,
                    y: 120.0,
                    in_group: Some(GroupItem {
                        group: "views".into(),
                        kind: ItemKind::Top,
                    }),
                    section: None,
                    marks: Vec::new(),
                },
                PartView {
                    name: "section_a".into(),
                    page: "drawing".into(),
                    direction: [0.0, -1.0, 0.0],
                    x_direction: [1.0, 0.0, 0.0],
                    scale: 0.5,
                    x: 200.0,
                    y: 120.0,
                    in_group: None,
                    section: Some(SectionCut {
                        base: "views_top".into(),
                        origin: [25.0, 25.0, 25.0],
                        normal: [0.0, -1.0, 0.0],
                        looking: Looking::Up,
                    }),
                    marks: vec![[0.0, 30.0], [0.0, -30.0]],
                },
            ],
            dims: vec![
                Dim {
                    name: "width".into(),
                    page: "drawing".into(),
                    view: "front_view".into(),
                    kind: DimKind::DistanceX,
                    measured: Measured::True,
                    text: DimText::Value,
                    label: None,
                    view_refs: vec!["Vertex0".into(), "Vertex2".into()],
                    base: "cube".into(),
                    refs: vec!["Vertex1".into(), "Vertex3".into()],
                },
                Dim {
                    name: "bore".into(),
                    page: "drawing".into(),
                    view: "section_a".into(),
                    kind: DimKind::DistanceX,
                    measured: Measured::Projected,
                    text: DimText::Diameter,
                    label: Some([0.0, 20.0]),
                    view_refs: vec!["Vertex7".into(), "Vertex5".into()],
                    base: "cube".into(),
                    refs: vec![],
                },
                Dim {
                    name: "unknown".into(),
                    page: "drawing".into(),
                    view: "section_a".into(),
                    kind: DimKind::DistanceX,
                    measured: Measured::Projected,
                    text: DimText::Unknown,
                    label: None,
                    view_refs: vec!["Vertex7".into(), "Vertex5".into()],
                    base: "cube".into(),
                    refs: vec![],
                },
            ],
            exports: vec![PageExport {
                page: "drawing".into(),
                kind: ExportKind::Dxf,
                path: "cube.dxf".into(),
            }],
            balloons: vec![PageBalloon {
                name: "spindle_balloon".into(),
                page: "drawing".into(),
                view: "front_view".into(),
                tip: [-30.0, 40.0],
                bubble: [10.0, 80.0],
                text: "3".into(),
                tbd: true,
            }],
            own: Vec::new(),
            marks: vec![],
            options: vec![],
            tables: vec![PageTable {
                name: "parts_list".into(),
                page: "drawing".into(),
                cells: vec![("A1".into(), "'ITEM".into()), ("A2".into(), "'2.1".into())],
                last: "A2".into(),
                widths: vec![("A".into(), 48)],
                x: 120.0,
                y: 45.0,
                scale: 0.8,
            }],
            solid_exports: vec![
                SolidExport {
                    object: "cube".into(),
                    kind: SolidFormat::Step,
                    path: "cube.step".into(),
                },
                SolidExport {
                    object: "cube".into(),
                    kind: SolidFormat::Stl,
                    path: "cube.stl".into(),
                },
                SolidExport {
                    object: "cube".into(),
                    kind: SolidFormat::Fcstd,
                    path: "copy.FCStd".into(),
                },
            ],
        },
    };
    let py = body_to_python(&b, "/tmp/x.FCStd", "/tmp/x.step");
    // T0's one lookup, the origin plane by its role, is the only comprehension
    let building: String = py
        .split("def R(")
        .next()
        .expect("a building half")
        .lines()
        .filter(|l| !l.starts_with("xy = [f for f in body.Origin.OriginFeatures if f.Role =="))
        .map(|l| format!("{l}\n"))
        .collect();
    // every drawing statement is one of the recipe's shapes
    let drawing = building
        .split("f.Length = 50.0\n")
        .nth(1)
        .expect("the drawing after the history");
    for line in drawing.lines() {
        let known = [
            "p = doc.addObject('TechDraw::DrawPage', ",
            "t = doc.addObject('TechDraw::DrawSVGTemplate', ",
            "t.Template = ",
            "t.EditableTexts = ",
            "p.Template = t",
            "pg.append(",
            "g = doc.addObject('TechDraw::DrawProjGroup', ",
            "g.Source = ",
            "g.ProjectionType = 'Third angle'",
            "g.ScaleType = 'Custom'",
            "g.Scale = ",
            "g.X = ",
            "g.Y = ",
            "gr.append(",
            "v = doc.getObject('views').addProjection(",
            "v.Label = ",
            "views[",
            "v = doc.addObject('TechDraw::DrawViewPart', ",
            "v = doc.addObject('TechDraw::DrawViewSection', ",
            "v.BaseView = ",
            "v.SectionNormal = ",
            "v.SectionOrigin = ",
            "v.SectionDirection = ",
            "v.Source = ",
            "v.Direction = ",
            "v.XDirection = ",
            "v.ScaleType = 'Custom'",
            "v.Scale = ",
            "v.X = ",
            "v.Y = ",
            "doc.getObject('drawing').addView(",
            "vw.append(",
            "doc.recompute()",
            "m = doc.addObject('TechDraw::DrawViewDimension', ",
            "m.Type = ",
            "m.MeasureType = ",
            "m.References2D = ",
            "m.References3D = ",
            "m.FormatSpec = ",
            "m.Arbitrary = True",
            "m.X = ",
            "m.Y = ",
            "views['section_a'].makeCosmeticVertex(",
            "dd.append(",
            "bn = doc.addObject('TechDraw::DrawViewBalloon', ",
            "bn.SourceView = ",
            "bn.OriginX = ",
            "bn.OriginY = ",
            "bn.Text = ",
            "bn.X = ",
            "bn.Y = ",
            "bn.BubbleShape = 'Square'",
            "doc.getObject('drawing').addView(bn)",
            "bl.append(",
            "c = doc.addObject('Spreadsheet::Sheet', ",
            "c.set(",
            "c.setColumnWidth(",
            "tv = doc.addObject('TechDraw::DrawViewSpreadsheet', ",
            "tv.Source = c",
            "tv.CellEnd = ",
            "tv.ScaleType = 'Custom'",
            "tv.Scale = ",
            "doc.getObject('drawing').addView(tv)",
            "tv.X = ",
            "tv.Y = ",
            "tb.append(",
            "full = [",
            "tools = [",
            "chk = [",
            // a comment for the reader
            "# ",
        ];
        assert!(
            known.iter().any(|k| line.starts_with(k)),
            "an unknown statement shape in the drawing: {line}"
        );
    }
    for want in [
        "import TechDraw\n",
        "p = doc.addObject('TechDraw::DrawPage', 'drawing')\n",
        "t = doc.addObject('TechDraw::DrawSVGTemplate', 'drawing_template')\n",
        "Templates/ISO/A4_Landscape_ISO5457_minimal.svg\"\n",
        // the template's texts: ours where the source and views give them, the rest blank
        "'title': 'Cube', ",
        "'drawing_number': 'C-1', ",
        "'creator': '\\u00d8 \\'AT\\'', ",
        "'scale': 'AS SHOWN', ",
        // the revision and the date as written, never the clock's (cad-asm-000 ruling 2)
        "'revision_index': 'A', ",
        "'date_of_issue': '2026-10-22', ",
        "'sheet_number': '1 of 1', ",
        "'part_material': ''}",
        "'approval_person': '', ",
        "v.Source = [doc.getObject('Part')]\n",
        "v.Direction = V(0.0,-1.0,0.0)\n",
        "v.XDirection = V(1.0,0.0,0.0)\n",
        "v.Scale = 0.5\n",
        "doc.getObject('drawing').addView(v)\n",
        "m.Type = 'DistanceX'\n",
        "m.MeasureType = 'True'\n",
        "m.References2D = [(views['front_view'], \"Vertex0\"), (views['front_view'], \"Vertex2\")]\n",
        // a group, third angle, its anchor added first and turned as the board says
        "g = doc.addObject('TechDraw::DrawProjGroup', 'views')\ndoc.getObject('drawing').addView(g)\ng.Source = [doc.getObject('Part')]\ng.ProjectionType = 'Third angle'\n",
        "v = doc.getObject('views').addProjection('Front')\nv.Label = 'views_front'\nv.Direction = V(0.0,-1.0,0.0)\nv.XDirection = V(1.0,0.0,0.0)\nvw.append(('views_front', v))\n",
        // the others the group turns itself
        "v = doc.getObject('views').addProjection('Top')\nv.Label = 'views_top'\nvw.append(('views_top', v))\n",
        // a section cut from the top item, looking up it, on the board's plane
        "v = doc.addObject('TechDraw::DrawViewSection', 'section_a')\nv.BaseView = views['views_top']\nv.SectionNormal = V(0.0,-1.0,0.0)\nv.SectionOrigin = V(25.0,25.0,25.0)\nv.SectionDirection = 'Up'\nv.Source = [doc.getObject('Part')]\nv.Direction = V(0.0,-1.0,0.0)\n",
        // measured in the section, on its 2D references alone, as a diameter
        "m.MeasureType = 'Projected'\nm.References2D = [(views['section_a'], \"Vertex7\"), (views['section_a'], \"Vertex5\")]\nm.FormatSpec = '⌀%.2w'\nm.X = 0.0\nm.Y = 20.0\ndoc.getObject('drawing').addView(m)\n",
        // a value not yet given: the text is `?`
        "m.Arbitrary = True\nm.FormatSpec = '?'\n",
        // the points a dimension waiting on a value is drawn at, marked
        "doc.recompute()\nviews['section_a'].makeCosmeticVertex(V(0.0,30.0,0.0))\nviews['section_a'].makeCosmeticVertex(V(0.0,-30.0,0.0))\ndoc.recompute()\n",
        "m.References3D = [(doc.getObject('cube'), \"Vertex1\"), (doc.getObject('cube'), \"Vertex3\")]\n",
        // a balloon: its tip and its bubble the board's, in its view; a tbd
        // part's square
        "bn = doc.addObject('TechDraw::DrawViewBalloon', 'spindle_balloon')\nbn.SourceView = views['front_view']\nbn.OriginX = -30.0\nbn.OriginY = 40.0\nbn.Text = '3'\nbn.X = 10.0\nbn.Y = 80.0\nbn.BubbleShape = 'Square'\ndoc.getObject('drawing').addView(bn)\n",
        // the bill: a sheet of cells, as text, then the view that draws it
        "c = doc.addObject('Spreadsheet::Sheet', 'parts_list_cells')\nc.set('A1', '\\'ITEM')\nc.set('A2', '\\'2.1')\nc.setColumnWidth('A', 48)\ntv = doc.addObject('TechDraw::DrawViewSpreadsheet', 'parts_list')\ntv.Source = c\ntv.CellEnd = 'A2'\ntv.ScaleType = 'Custom'\ntv.Scale = 0.8\ndoc.getObject('drawing').addView(tv)\ntv.X = 120.0\ntv.Y = 45.0\n",
    ] {
        assert!(building.contains(want), "{want:?} not in\n{building}");
    }
    for banned in [
        "TechDrawGui",
        "Gui.",
        "runCommand",
        "makeDistanceDim",
        "DrawDimHelper",
        "makeExtentDim",
        "TechDrawTools",
        "getEdgeByIndex",
        " if ",
        "for ",
        "def ",
    ] {
        assert!(
            !building.contains(banned),
            "{banned:?} in the building half"
        );
    }
    // the edges and vertices of a view are read only in the report
    assert!(py.contains("v.getEdgeByIndex(i)") && py.contains("v.getVertexByIndex(i)"));
    // DXF is written headless, beside the document, after it is saved
    let saved = py.find("doc.saveAs(").expect("saved");
    let dxf = py
        .find("TechDraw.writeDXFPage(doc.getObject('drawing'), \"/tmp/cube.dxf\")")
        .expect("the page written as DXF");
    assert!(dxf > saved);
    // a solid is written headless, after the document is saved: STEP and STL
    // from the feature's shape, the document by a copy of it
    for want in [
        "import Mesh\n",
        "Import.export([doc.getObject('cube')], \"/tmp/cube.step\")\n",
        "Mesh.export([doc.getObject('cube')], \"/tmp/cube.stl\")\n",
        "doc.saveCopy(\"/tmp/copy.FCStd\")\n",
    ] {
        let at = py
            .find(want)
            .unwrap_or_else(|| panic!("{want:?} not in the script"));
        assert!(at > saved || want == "import Mesh\n", "{want:?}");
    }
}
