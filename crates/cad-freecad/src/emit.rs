//! Lowers the typed model to FreeCAD Python. The emitted script is deliberately
//! dumb: create objects, set properties, recompute, report. No logic lives in it.

use cad_lower::api::{assembly::*, drawing::*, part::*};
use std::fmt::Write;
use std::path::Path;

/// Append one line to a script: `emitln!(w, "x = {}", 1)`, as `writeln!`
/// with nothing to unwrap (see `push_line`).
macro_rules! emitln {
    ($w:expr) => {
        $crate::emit::push_line($w, format_args!(""))
    };
    ($w:expr, $($arg:tt)*) => {
        $crate::emit::push_line($w, format_args!($($arg)*))
    };
}
pub(crate) use emitln;

/// Append one formatted line to a script held in a `String`.
#[expect(
    clippy::expect_used,
    reason = "AGENTS rule 7: a justified library expect, its invariant in the message"
)]
pub(crate) fn push_line(w: &mut String, line: std::fmt::Arguments<'_>) {
    w.write_fmt(line).expect(
        "writing to a String never fails: its fmt::Write only grows the string, and every \
         argument here is a number, a str or a path (the emit and golden tests write every line)",
    );
    w.push('\n');
}

/// FreeCAD's number for a point of a piece of sketch geometry.
fn pos_index(p: Pos) -> i32 {
    match p {
        Pos::Start => 1,
        Pos::End => 2,
        Pos::Centre => 3,
    }
}

fn cons_py(c: &Cons) -> String {
    match c {
        Cons::Coincident(g1, p1, g2, p2) => {
            format!(
                "'Coincident',{g1},{},{g2},{}",
                pos_index(*p1),
                pos_index(*p2)
            )
        }
        Cons::Horizontal(g) => format!("'Horizontal',{g}"),
        Cons::Vertical(g) => format!("'Vertical',{g}"),
        // -1,1 is the sketch root point in FreeCAD's numbering.
        Cons::AtOrigin(g, p) => format!("'Coincident',-1,1,{g},{}", pos_index(*p)),
        Cons::LengthX(g, Mm(v)) => format!("'DistanceX',{g},{v:?}"),
        Cons::LengthY(g, Mm(v)) => format!("'DistanceY',{g},{v:?}"),
        Cons::OffsetX(g, p, Mm(v)) => format!("'DistanceX',-1,1,{g},{},{v:?}", pos_index(*p)),
        Cons::OffsetY(g, p, Mm(v)) => format!("'DistanceY',-1,1,{g},{},{v:?}", pos_index(*p)),
        // -1 is the sketch's horizontal axis, -2 its vertical one.
        Cons::OnAxisX(g, p) => format!("'PointOnObject',{g},{},-1", pos_index(*p)),
        Cons::OnAxisY(g, p) => format!("'PointOnObject',{g},{},-2", pos_index(*p)),
        Cons::Radius(g, Mm(v)) => format!("'Radius',{g},{v:?}"),
        Cons::Diameter(g, Mm(v)) => format!("'Diameter',{g},{v:?}"),
    }
}

fn geom_py(g: &Geom) -> String {
    match g {
        Geom::Line { a, b } => format!(
            "Part.LineSegment(V({:?},{:?},0),V({:?},{:?},0))",
            a.0, a.1, b.0, b.1
        ),
        Geom::Circle { c, r } => {
            format!("Part.Circle(V({:?},{:?},0),V(0,0,1),{:?})", c.0, c.1, r.0)
        }
        Geom::Arc { c, r, from, to } => format!(
            "Part.ArcOfCircle(Part.Circle(V({:?},{:?},0),V(0,0,1),{:?}),{from:?},{to:?})",
            c.0, c.1, r.0
        ),
    }
}

fn emit_sketch(w: &mut String, sk: &Sketch) {
    emitln!(
        w,
        "s = body.newObject('Sketcher::SketchObject', '{}')",
        sk.name
    );
    // every sketch hangs off the body's XY plane, placed by the frame the board
    // recorded; the kernel's own frame for a face is not the one the language defines
    emitln!(w, "s.AttachmentSupport = (xy, [''])");
    emitln!(w, "s.MapMode = 'FlatFace'");
    emitln!(w, "s.AttachmentOffset = {}", placement_py(&sk.frame));
    for g in &sk.geom {
        emitln!(w, "s.addGeometry({}, False)", geom_py(g));
    }
    for c in &sk.cons {
        emitln!(w, "s.addConstraint(Sketcher.Constraint({}))", cons_py(c));
    }
    emitln!(w, "sk.append(s)");
}

fn placement_py(f: &Placement) -> String {
    let v = |a: [f64; 3]| format!("V({:?},{:?},{:?})", a[0], a[1], a[2]);
    format!(
        "App.Placement({}, App.Rotation({}, {}, {}, 'ZXY'))",
        v(f.origin),
        v(f.x),
        v(f.y),
        v(f.z)
    )
}

/// A datum, placed by the numbers the board recorded, attached to nothing.
fn emit_datum(w: &mut String, d: &Datum) {
    let kind = match d.shape {
        DatumShape::Line => "PartDesign::Line",
        DatumShape::Plane => "PartDesign::Plane",
    };
    emitln!(w, "d = body.newObject('{kind}', '{}')", d.name);
    emitln!(w, "d.MapMode = 'Deactivated'");
    emitln!(w, "d.Placement = {}", placement_py(&d.placement));
    emitln!(w, "dm.append(d)");
}

/// A body the history starts (T4.3): the next features are made in it, on
/// the feature it goes on from, if any; it hangs off its own XY plane.
fn emit_body(w: &mut String, b: &BodyStart) {
    emitln!(w, "body = doc.addObject('PartDesign::Body', '{}')", b.name);
    if let Some(base) = &b.base {
        emitln!(w, "body.BaseFeature = doc.getObject('{base}')");
    }
    emitln!(
        w,
        "xy = [f for f in body.Origin.OriginFeatures if f.Role == 'XY_Plane'][0]"
    );
    emitln!(w, "bodies.append(body)");
}

fn emit_feature(w: &mut String, f: &Feature) {
    match f {
        // a solid read from a file, outside any body: transport, the file's
        // content named by its hash so a changed file is a changed script
        Feature::Import {
            name,
            path,
            hash,
            solid,
        } => {
            emitln!(w, "f = doc.addObject('Part::Feature', '{name}')");
            emitln!(w, "# content blake3 {hash}");
            match solid {
                // one body of several, in the file's order (T6.6)
                Some(k) => emitln!(w, "f.Shape = Part.read({path:?}).Solids[{k}].copy()"),
                None => emitln!(w, "f.Shape = Part.read({path:?})"),
            }
            emitln!(w, "ops.append(f)");
        }
        Feature::Boolean {
            name,
            op,
            base,
            tool,
        } => {
            match op {
                BooleanOp::Fuse => {
                    emitln!(w, "f = doc.addObject('Part::MultiFuse', '{name}')");
                    emitln!(
                        w,
                        "f.Shapes = [doc.getObject('{base}'), doc.getObject('{tool}')]"
                    );
                }
                BooleanOp::Common => {
                    emitln!(w, "f = doc.addObject('Part::MultiCommon', '{name}')");
                    emitln!(
                        w,
                        "f.Shapes = [doc.getObject('{base}'), doc.getObject('{tool}')]"
                    );
                }
                BooleanOp::Cut => {
                    emitln!(w, "f = doc.addObject('Part::Cut', '{name}')");
                    emitln!(w, "f.Base = doc.getObject('{base}')");
                    emitln!(w, "f.Tool = doc.getObject('{tool}')");
                }
            }
            // refined, as PartDesign's features are
            emitln!(w, "f.Refine = True");
            emitln!(w, "ops.append(f)");
        }
        Feature::Pad {
            name,
            sketch,
            length,
        } => {
            emitln!(w, "f = body.newObject('PartDesign::Pad', '{name}')");
            emitln!(w, "f.Profile = sk[{sketch}]");
            emitln!(w, "f.Length = {:?}", length.0);
        }
        Feature::Revolution {
            name,
            sketch,
            about,
        }
        | Feature::Groove {
            name,
            sketch,
            about,
        } => {
            let kind = if matches!(f, Feature::Revolution { .. }) {
                "PartDesign::Revolution"
            } else {
                "PartDesign::Groove"
            };
            let axis = match about {
                Along::X => "H_Axis",
                Along::Y => "V_Axis",
            };
            emitln!(w, "f = body.newObject('{kind}', '{name}')");
            emitln!(w, "f.Profile = sk[{sketch}]");
            emitln!(w, "f.ReferenceAxis = (sk[{sketch}], ['{axis}'])");
            emitln!(w, "f.Angle = 360.0");
        }
        Feature::PocketThrough { name, sketch } => {
            emitln!(w, "f = body.newObject('PartDesign::Pocket', '{name}')");
            emitln!(w, "f.Profile = sk[{sketch}]");
            emitln!(w, "f.Type = 'ThroughAll'");
        }
        Feature::PocketBlind {
            name,
            sketch,
            depth,
        } => {
            emitln!(w, "f = body.newObject('PartDesign::Pocket', '{name}')");
            emitln!(w, "f.Profile = sk[{sketch}]");
            emitln!(w, "f.Type = 'Length'");
            emitln!(w, "f.Length = {:?}", depth.0);
        }
        Feature::PocketUpTo {
            name,
            sketch,
            base,
            face,
        } => {
            emitln!(w, "f = body.newObject('PartDesign::Pocket', '{name}')");
            emitln!(w, "f.Profile = sk[{sketch}]");
            emitln!(w, "f.Type = 'UpToFace'");
            emitln!(w, "f.UpToFace = (doc.getObject('{base}'), [{face:?}])");
        }
        Feature::Fillet {
            name,
            base,
            edges,
            radius,
        } => {
            let list: Vec<String> = edges.iter().map(|e| format!("{e:?}")).collect();
            emitln!(w, "f = body.newObject('PartDesign::Fillet', '{name}')");
            emitln!(
                w,
                "f.Base = (doc.getObject('{base}'), [{}])",
                list.join(",")
            );
            emitln!(w, "f.Radius = {:?}", radius.0);
        }
        Feature::Chamfer {
            name,
            base,
            edges,
            size,
        } => {
            let list: Vec<String> = edges.iter().map(|e| format!("{e:?}")).collect();
            emitln!(w, "f = body.newObject('PartDesign::Chamfer', '{name}')");
            emitln!(
                w,
                "f.Base = (doc.getObject('{base}'), [{}])",
                list.join(",")
            );
            emitln!(w, "f.Size = {:?}", size.0);
        }
        Feature::LinearPattern {
            name,
            original,
            direction,
            along,
            spacing,
            occurrences,
        } => {
            emitln!(
                w,
                "f = body.newObject('PartDesign::LinearPattern', '{name}')"
            );
            emitln!(w, "f.Originals = [doc.getObject('{original}')]");
            emitln!(
                w,
                "f.Direction = (sk[{direction}], ['{}'])",
                axis_py(*along)
            );
            emitln!(w, "f.Mode = 'Spacing'");
            emitln!(w, "f.Offset = {:?}", spacing.0);
            emitln!(w, "f.Occurrences = {occurrences}");
            emitln!(w, "body.Tip = f");
        }
        Feature::PolarPattern {
            name,
            original,
            direction,
            about,
            angle,
            occurrences,
        } => {
            emitln!(
                w,
                "f = body.newObject('PartDesign::PolarPattern', '{name}')"
            );
            emitln!(w, "f.Originals = [doc.getObject('{original}')]");
            match about {
                Some(datum) => emitln!(w, "f.Axis = (doc.getObject('{datum}'), [''])"),
                None => emitln!(w, "f.Axis = (sk[{direction}], ['N_Axis'])"),
            }
            emitln!(w, "f.Angle = {angle:?}");
            emitln!(w, "f.Occurrences = {occurrences}");
            emitln!(w, "body.Tip = f");
        }
        Feature::GridPattern {
            name,
            original,
            direction,
            rows,
        } => {
            // the kernel gives a transform its support only once the feature before it is recomputed
            emitln!(w, "doc.recompute()");
            emitln!(
                w,
                "f = body.newObject('PartDesign::MultiTransform', '{name}')"
            );
            emitln!(w, "f.Originals = [doc.getObject('{original}')]");
            let mut made = Vec::new();
            for (i, row) in rows.iter().enumerate() {
                let t = format!("{name}_{i}");
                emitln!(
                    w,
                    "t{i} = body.newObject('PartDesign::LinearPattern', '{t}')"
                );
                emitln!(
                    w,
                    "t{i}.Direction = (sk[{direction}], ['{}'])",
                    axis_py(row.along)
                );
                emitln!(w, "t{i}.Mode = 'Spacing'");
                emitln!(w, "t{i}.Offset = {:?}", row.spacing.0);
                emitln!(w, "t{i}.Occurrences = {}", row.occurrences);
                made.push(format!("t{i}"));
            }
            emitln!(w, "f.Transformations = [{}]", made.join(", "));
            emitln!(w, "body.Tip = f");
        }
    }
}

/// The template of a page size, by the name FreeCAD ships it under: the ISO
/// 5457 sheet with its frame and a title block. (FreeCAD 1.1's
/// `Default_Template_A4_Landscape.svg` is a blank page, 519 bytes of
/// metadata and no frame, which is why the GUI's pages had none, cad-ref-006
/// ruling 5.)
pub(crate) fn template_file(size: PageSize) -> &'static str {
    match size {
        PageSize::A4 => "ISO/A4_Landscape_ISO5457_minimal.svg",
        PageSize::A3 => "ISO/A3_Landscape_ISO5457_minimal.svg",
    }
}

/// The texts the template lets a page fill (`freecad:editable` in its SVG),
/// each as shipped with someone else's words in it ("A. Nemesis", "Stainless
/// steel", "1 : 1", the date format). A page writes every one: the seven the
/// source and the views give, the rest blank, so nothing is left as shipped.
pub(crate) fn template_fields(size: PageSize) -> &'static [&'static str] {
    // the two sheets' templates name the same sixteen texts (1.1.4)
    match size {
        PageSize::A4 | PageSize::A3 => &[
            "legal_owner_1",
            "legal_owner_2",
            "legal_owner_3",
            "legal_owner_4",
            "drawing_number",
            "revision_index",
            "date_of_issue",
            "sheet_number",
            "language_code",
            "title",
            "approval_person",
            "creator",
            "document_type",
            "scale",
            "general_tolerances",
            "part_material",
        ],
    }
}

/// A Python string literal for `text`: ASCII as it stands, anything else as
/// an escape, so the line is the same bytes whatever the file's encoding.
fn py_str(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            ' '..='~' => out.push(c),
            c if u32::from(c) <= 0xffff => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push_str(&format!("\\U{:08x}", u32::from(c))),
        }
    }
    out.push('\'');
    out
}

fn dim_type(k: DimKind) -> &'static str {
    match k {
        DimKind::Distance => "Distance",
        DimKind::DistanceX => "DistanceX",
        DimKind::DistanceY => "DistanceY",
        DimKind::Diameter => "Diameter",
        DimKind::Radius => "Radius",
        DimKind::Angle => "Angle",
    }
}

/// The drawing, as TechDraw's document objects with their properties set, as
/// the GUI sets them (V&S Appendix A, object recipes); no TechDraw Python
/// helper and no GUI command. A dimension measures true: its 2D references
/// are the view's edge or vertices, its 3D references the solid's they depict.
/// `source` is what each view projects, as the objects it names: a part's
/// body, or an assembly's links (T3.4: the links themselves, not their
/// container, whose shape the GUI reads as empty, its children hidden by a
/// document the headless run saved; probed on 1.1.4).
fn emit_drawing(w: &mut String, d: &Drawing, source: &[&str]) {
    let source = source
        .iter()
        .map(|o| format!("doc.getObject('{o}')"))
        .collect::<Vec<_>>()
        .join(", ");
    for p in &d.pages {
        let template = crate::run::templates().join(template_file(p.size));
        emitln!(w, "p = doc.addObject('TechDraw::DrawPage', '{}')", p.name);
        emitln!(
            w,
            "t = doc.addObject('TechDraw::DrawSVGTemplate', '{}_template')",
            p.name
        );
        emitln!(w, "t.Template = {:?}", template.to_string_lossy());
        let fields: Vec<String> = template_fields(p.size)
            .iter()
            .map(|f| {
                let text = match *f {
                    "title" => &p.title,
                    "drawing_number" => &p.number,
                    "creator" => &p.drawn_by,
                    "scale" => &p.scale,
                    "revision_index" => &p.revision,
                    "date_of_issue" => &p.date,
                    "part_material" => &p.material,
                    "sheet_number" => &p.page,
                    _ => "",
                };
                format!("'{f}': {}", py_str(text))
            })
            .collect();
        emitln!(w, "t.EditableTexts = {{{}}}", fields.join(", "));
        emitln!(w, "p.Template = t");
        emitln!(w, "pg.append(('{}', p))", p.name);
    }
    let v3 = |a: [f64; 3]| format!("V({:?},{:?},{:?})", a[0], a[1], a[2]);
    // a projection group: its source, third angle, its scale and where its
    // anchor stands; its items are added to it by kind, the anchor first
    for g in &d.groups {
        emitln!(
            w,
            "g = doc.addObject('TechDraw::DrawProjGroup', '{}')",
            g.name
        );
        emitln!(w, "doc.getObject('{}').addView(g)", g.page);
        emitln!(w, "g.Source = [{source}]");
        emitln!(w, "g.ProjectionType = 'Third angle'");
        emitln!(w, "g.ScaleType = 'Custom'");
        emitln!(w, "g.Scale = {:?}", g.scale);
        emitln!(w, "g.X = {:?}", g.x);
        emitln!(w, "g.Y = {:?}", g.y);
        emitln!(w, "gr.append(('{}', g))", g.name);
    }
    for v in &d.views {
        match &v.in_group {
            Some(item) => {
                emitln!(
                    w,
                    "v = doc.getObject('{}').addProjection('{}')",
                    item.group,
                    item_kind(item.kind)
                );
                emitln!(w, "v.Label = '{}'", v.name);
                // the anchor looks as the board says; the group turns the rest
                if item.kind == ItemKind::Front {
                    emitln!(w, "v.Direction = {}", v3(v.direction));
                    emitln!(w, "v.XDirection = {}", v3(v.x_direction));
                }
            }
            None => {
                let ty = if v.section.is_some() {
                    "DrawViewSection"
                } else {
                    "DrawViewPart"
                };
                emitln!(w, "v = doc.addObject('TechDraw::{ty}', '{}')", v.name);
                // a section: cut from its base view on the board's plane, the
                // arrows on the base pointing the way it looks
                if let Some(cut) = &v.section {
                    emitln!(w, "v.BaseView = views['{}']", cut.base);
                    emitln!(w, "v.SectionNormal = {}", v3(cut.normal));
                    emitln!(w, "v.SectionOrigin = {}", v3(cut.origin));
                    emitln!(w, "v.SectionDirection = '{}'", looking(cut.looking));
                }
                emitln!(w, "v.Source = [{source}]");
                emitln!(w, "v.Direction = {}", v3(v.direction));
                emitln!(w, "v.XDirection = {}", v3(v.x_direction));
                emitln!(w, "v.ScaleType = 'Custom'");
                emitln!(w, "v.Scale = {:?}", v.scale);
                // placed after it is added: a page puts a view it adds that
                // has no owner at its centre (DrawPage::addView, App C++)
                emitln!(w, "doc.getObject('{}').addView(v)", v.page);
                emitln!(w, "v.X = {:?}", v.x);
                emitln!(w, "v.Y = {:?}", v.y);
            }
        }
        emitln!(w, "vw.append(('{}', v))", v.name);
        emitln!(w, "views['{}'] = v", v.name);
    }
    // TechDraw reads a dimension's 2D references when they are set: the views
    // must be drawn first, and the points they mark
    let marked = d.views.iter().any(|v| !v.marks.is_empty());
    if !d.dims.is_empty() || marked {
        emitln!(w, "doc.recompute()");
    }
    for v in d.views.iter().filter(|v| !v.marks.is_empty()) {
        for [x, y] in &v.marks {
            emitln!(
                w,
                "views['{}'].makeCosmeticVertex(V({x:?},{y:?},0.0))",
                v.name
            );
        }
    }
    if marked {
        emitln!(w, "doc.recompute()");
    }
    for m in &d.dims {
        let refs = |obj: &str, names: &[String]| {
            names
                .iter()
                .map(|n| format!("({obj}, {n:?})"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        emitln!(
            w,
            "m = doc.addObject('TechDraw::DrawViewDimension', '{}')",
            m.name
        );
        emitln!(w, "m.Type = '{}'", dim_type(m.kind));
        // true from the solid's elements, or in the view where the cut shows
        // what is not an element of the solid
        match m.measured {
            Measured::True => emitln!(w, "m.MeasureType = 'True'"),
            Measured::Projected => emitln!(w, "m.MeasureType = 'Projected'"),
        }
        emitln!(
            w,
            "m.References2D = [{}]",
            refs(&format!("views['{}']", m.view), &m.view_refs)
        );
        if m.measured == Measured::True {
            emitln!(
                w,
                "m.References3D = [{}]",
                refs(&format!("doc.getObject('{}')", m.base), &m.refs)
            );
        }
        // the text: the value, as a diameter, or `?` for a value not yet given
        match &m.text {
            DimText::Value => {}
            DimText::Diameter => emitln!(w, "m.FormatSpec = '⌀%.2w'"),
            DimText::Unknown => {
                emitln!(w, "m.Arbitrary = True");
                emitln!(w, "m.FormatSpec = '?'");
            }
            DimText::Callout(designation) => {
                emitln!(w, "m.Arbitrary = True");
                emitln!(w, "m.FormatSpec = {}", py_str(designation));
            }
        }
        // the label, from the view's centre on the sheet, where the source places it
        if let Some([x, y]) = m.label {
            emitln!(w, "m.X = {x:?}");
            emitln!(w, "m.Y = {y:?}");
        }
        emitln!(w, "doc.getObject('{}').addView(m)", m.page);
        emitln!(w, "dd.append(('{}', m))", m.name);
    }
    // a balloon: in its view's coordinates, unscaled, its tip on the
    // instance and its bubble where the board placed them (Appendix A)
    for b in &d.balloons {
        emitln!(
            w,
            "bn = doc.addObject('TechDraw::DrawViewBalloon', '{}')",
            b.name
        );
        emitln!(w, "bn.SourceView = views['{}']", b.view);
        emitln!(w, "bn.OriginX = {:?}", b.tip[0]);
        emitln!(w, "bn.OriginY = {:?}", b.tip[1]);
        emitln!(w, "bn.Text = {}", py_str(&b.text));
        emitln!(w, "bn.X = {:?}", b.bubble[0]);
        emitln!(w, "bn.Y = {:?}", b.bubble[1]);
        // a tbd part's item is marked: its bubble square, not round
        if b.tbd {
            emitln!(w, "bn.BubbleShape = 'Square'");
        }
        emitln!(w, "doc.getObject('{}').addView(bn)", b.page);
        emitln!(w, "bl.append(('{}', bn))", b.name);
    }
    // the bill of materials: its cells, then the table that draws them
    // (TechDraw's spreadsheet view of a sheet of cells, both App C++)
    for t in &d.tables {
        emitln!(
            w,
            "c = doc.addObject('Spreadsheet::Sheet', '{}_cells')",
            t.name
        );
        for (cell, text) in &t.cells {
            emitln!(w, "c.set('{cell}', {})", py_str(text));
        }
        for (column, px) in &t.widths {
            emitln!(w, "c.setColumnWidth('{column}', {px})");
        }
        emitln!(
            w,
            "tv = doc.addObject('TechDraw::DrawViewSpreadsheet', '{}')",
            t.name
        );
        emitln!(w, "tv.Source = c");
        emitln!(w, "tv.CellEnd = '{}'", t.last);
        emitln!(w, "tv.ScaleType = 'Custom'");
        emitln!(w, "tv.Scale = {:?}", t.scale);
        emitln!(w, "doc.getObject('{}').addView(tv)", t.page);
        emitln!(w, "tv.X = {:?}", t.x);
        emitln!(w, "tv.Y = {:?}", t.y);
        emitln!(w, "tb.append(('{}', tv))", t.name);
    }
    // a mark (T7.5): a note on the page; a datum in its view as a balloon
    // drawn square with a filled triangle on the face (ISO 5459); a finish
    // as the ISO 1302 symbol, put on the page where its view's point is
    if !d.marks.is_empty() {
        emitln!(w, "mk = []");
        emitln!(w, "def on_sheet(v, dx, dy):");
        emitln!(w, "    x, y = float(v.X), float(v.Y)");
        // a view's InList names its group once a link: twice for a group's
        // item (cad-core-029-R5: the finish was put off the page)
        emitln!(w, "    for g in {{g.Name: g for g in v.InList}}.values():");
        emitln!(w, "        if g.isDerivedFrom('TechDraw::DrawProjGroup'):");
        emitln!(w, "            x, y = x + float(g.X), y + float(g.Y)");
        emitln!(w, "    s = float(v.getScale())");
        emitln!(w, "    return x + dx * s, y + dy * s");
    }
    for m in &d.marks {
        let [x, y] = m.at;
        match (m.shape, &m.view) {
            (MarkShape::Datum, Some(view)) => {
                emitln!(
                    w,
                    "mk_ = doc.addObject('TechDraw::DrawViewBalloon', '{}')",
                    m.name
                );
                emitln!(w, "mk_.SourceView = views['{view}']");
                emitln!(w, "mk_.OriginX = {x:?}");
                emitln!(w, "mk_.OriginY = {y:?}");
                emitln!(w, "mk_.Text = {}", py_str(&m.text));
                emitln!(w, "mk_.BubbleShape = 'Square'");
                emitln!(w, "mk_.EndType = 'Filled triangle'");
                emitln!(w, "mk_.X = {x:?}");
                emitln!(w, "mk_.Y = {:?}", y + DATUM_FRAME_RISE);
                emitln!(w, "doc.getObject('{}').addView(mk_)", m.page);
            }
            (MarkShape::Finish, Some(view)) => {
                emitln!(
                    w,
                    "mk_ = doc.addObject('TechDraw::DrawViewSymbol', '{}')",
                    m.name
                );
                emitln!(w, "mk_.Symbol = {}", py_str(&finish_svg(&m.text)));
                emitln!(w, "doc.getObject('{}').addView(mk_)", m.page);
                emitln!(w, "mk_.X, mk_.Y = on_sheet(views['{view}'], {x:?}, {y:?})");
            }
            (MarkShape::Note | MarkShape::Datum | MarkShape::Finish, _) => {
                emitln!(
                    w,
                    "mk_ = doc.addObject('TechDraw::DrawViewAnnotation', '{}')",
                    m.name
                );
                emitln!(w, "mk_.Text = {}", py_str(&m.text));
                emitln!(w, "doc.getObject('{}').addView(mk_)", m.page);
                // the kernel centres an annotation on its X: its first
                // line's start at :at, half its width to the right
                emitln!(
                    w,
                    "mk_dx = {NOTE_ADVANCE} * float(mk_.TextSize) * {} / 2",
                    m.text.chars().count()
                );
                emitln!(w, "mk_.X = {x:?} + mk_dx");
                emitln!(w, "mk_.Y = {y:?}");
            }
        }
        if m.shape != MarkShape::Note {
            emitln!(w, "mk_dx = 0.0");
        }
        emitln!(w, "mk.append(('{}', mk_, mk_dx))", m.name);
    }
}

/// A character's advance in the kernel's drawing font (osifont), as a part
/// of its size: measured off a rendered note (cad-core-029-R5).
const NOTE_ADVANCE: f64 = 0.58;

/// How far a datum's frame stands above the triangle on its face, in the
/// view's coordinates.
const DATUM_FRAME_RISE: f64 = 10.0;

/// The ISO 1302 symbol, material removal required (the V closed by its
/// bar), the long arm extended and the text over it, as an SVG in mm. The
/// text is a process or `Ra <n>`, checked: nothing in it to escape.
fn finish_svg(text: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"26mm\" height=\"14mm\" viewBox=\"0 0 26 14\">\
<path d=\"M0,8 L3.5,14 L10.5,2 L26,2 M0,8 L7,8\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.35\"/>\
<text x=\"11\" y=\"1.6\" font-size=\"3.5\" font-family=\"osifont\">{text}</text></svg>"
    )
}

/// The views and dimensions a page draws, by their labels.
fn on_page(d: &Drawing, page: &str) -> (Vec<String>, Vec<String>) {
    let views = d.views.iter().filter(|v| v.page == page);
    let dims = d.dims.iter().filter(|m| m.page == page);
    (
        views.map(|v| v.name.clone()).collect(),
        dims.map(|m| m.name.clone()).collect(),
    )
}

/// The way a section looks across its base view, as its `SectionDirection`.
fn looking(l: Looking) -> &'static str {
    match l {
        Looking::Up => "Up",
        Looking::Down => "Down",
        Looking::Left => "Left",
        Looking::Right => "Right",
    }
}

/// A place in a projection group, by the name the group adds it by.
fn item_kind(k: ItemKind) -> &'static str {
    match k {
        ItemKind::Front => "Front",
        ItemKind::Top => "Top",
        ItemKind::Bottom => "Bottom",
        ItemKind::Left => "Left",
        ItemKind::Right => "Right",
        ItemKind::Rear => "Rear",
    }
}

fn axis_py(a: Along) -> &'static str {
    match a {
        Along::X => "H_Axis",
        Along::Y => "V_Axis",
    }
}

/// The drawing's report, after the recompute: each page's, group's, view's,
/// dimension's, balloon's and table's state; where each group and view is,
/// its centre and every edge and vertex it draws; each dimension's value,
/// text and label; each balloon's tip, bubble and text. Reads, one per object
/// named (the lists `pg`, `gr`, `vw`, `dd`, `bl`, `tb`), with `R` and `V`.
const DRAWING_REPORT: &str = r#"for k, x in pg + gr + vw + dd + bl + tb:
    bad = [s for s in x.State if s in ("Invalid", "Error", "Touched")]
    R(f"drawing.{k}.state", "|".join(bad) or "ok")
for k, g in gr:
    R(f"view.{k}.at", f"{float(g.X):.4f},{float(g.Y):.4f}")
for k, v in vw:
    R(f"view.{k}.centre", P(v.getGeometricCenter()))
    R(f"view.{k}.at", f"{float(v.X):.4f},{float(v.Y):.4f}")
    i = 0
    while True:
        try: e = v.getEdgeByIndex(i)
        except Exception: break
        c = e.Curve
        R(f"view.{k}.Edge{i}", "|".join([type(c).__name__, P(e.Vertexes[0].Point), P(e.Vertexes[-1].Point), P(getattr(c, 'Center', App.Vector())), repr(getattr(c, 'Radius', 0.0))]))
        i += 1
    i = 0
    while True:
        try: x = v.getVertexByIndex(i)
        except Exception: break
        R(f"view.{k}.Vertex{i}", P(x.Point))
        i += 1
for k, m in dd:
    R(f"dim.{k}.value", repr(m.getRawValue()))
    R(f"dim.{k}.text", m.getText())
    R(f"dim.{k}.label", f"{float(m.X):.4f},{float(m.Y):.4f}")
for k, b in bl:
    R(f"balloon.{k}.tip", f"{float(b.OriginX):.4f},{float(b.OriginY):.4f}")
    R(f"balloon.{k}.bubble", f"{float(b.X):.4f},{float(b.Y):.4f}")
    R(f"balloon.{k}.text", b.Text)
for k, t in tb:
    R(f"table.{k}.cells", "|".join("<rect" + s.split(">")[0] for s in t.Symbol.split("<rect")[1:]))
"#;

/// A drawing's marks' report (T7.5), written only where there are marks so
/// that a script without one is the script it was: each one's state, where
/// it stands and its text.
const MARK_REPORT: &str = r#"for k, m, dx in mk:
    bad = [s for s in m.State if s in ("Invalid", "Error", "Touched")]
    R(f"drawing.{k}.state", "|".join(bad) or "ok")
    R(f"mark.{k}.at", f"{float(m.X) - dx:.4f},{float(m.Y):.4f}")
    pg = [p for p in m.InList if p.isDerivedFrom("TechDraw::DrawPage")]
    if pg and not m.isDerivedFrom("TechDraw::DrawViewBalloon"):
        t = pg[0].Template
        x, y = float(m.X), float(m.Y)
        R(f"mark.{k}.on-page", x - dx >= 0 and x + dx <= float(t.Width) and 0 <= y <= float(t.Height))
    t = getattr(m, "Text", "")
    R(f"mark.{k}.text", "|".join(t) if isinstance(t, list) else str(t))
"#;

/// Each instance drawn alone as a view of the assembly draws it
/// (cad-core-007 ruling 4), in a document of its own that is never saved:
/// its placed shape, a view of it with the view's direction, x direction
/// and scale, and for a section the cut on the section's plane from that
/// view; then each one's centre and edges, as the view's are read. The
/// board attributes a balloon's edge by them.
fn emit_own(w: &mut String, d: &Drawing) {
    let Some(page) = d.pages.first() else {
        return;
    };
    if d.own.is_empty() {
        return;
    }
    let v3 = |a: [f64; 3]| format!("V({:?},{:?},{:?})", a[0], a[1], a[2]);
    let template = crate::run::templates().join(template_file(page.size));
    emitln!(w, "ad = App.newDocument('own')");
    emitln!(
        w,
        "t = ad.addObject('TechDraw::DrawSVGTemplate', 'own_template')"
    );
    emitln!(w, "t.Template = {:?}", template.to_string_lossy());
    emitln!(w, "op = ad.addObject('TechDraw::DrawPage', 'own_page')");
    emitln!(w, "op.Template = t");
    emitln!(w, "own = []");
    let look = |out: &mut String, x: &str, v: &PartView| {
        emitln!(out, "{x}.Direction = {}", v3(v.direction));
        emitln!(out, "{x}.XDirection = {}", v3(v.x_direction));
        emitln!(out, "{x}.ScaleType = 'Custom'");
        emitln!(out, "{x}.Scale = {:?}", v.scale);
    };
    for (k, o) in d.own.iter().enumerate() {
        let Some(view) = d.views.iter().find(|v| v.name == o.view) else {
            continue;
        };
        // the view a section is cut from looks as the section's base does
        let base = view
            .section
            .as_ref()
            .and_then(|s| d.views.iter().find(|v| v.name == s.base))
            .unwrap_or(view);
        emitln!(w, "s = ad.addObject('Part::Feature', 'own{k}')");
        emitln!(w, "s.Shape = Part.getShape(doc.getObject('{}'))", o.link);
        emitln!(
            w,
            "b = ad.addObject('TechDraw::DrawViewPart', 'own{k}_view')"
        );
        emitln!(w, "b.Source = [s]");
        look(w, "b", base);
        emitln!(w, "op.addView(b)");
        match &view.section {
            Some(cut) => {
                emitln!(
                    w,
                    "c = ad.addObject('TechDraw::DrawViewSection', 'own{k}_cut')"
                );
                emitln!(w, "c.BaseView = b");
                emitln!(w, "c.Source = [s]");
                emitln!(w, "c.SectionNormal = {}", v3(cut.normal));
                emitln!(w, "c.SectionOrigin = {}", v3(cut.origin));
                emitln!(w, "c.SectionDirection = '{}'", looking(cut.looking));
                look(w, "c", view);
                emitln!(w, "op.addView(c)");
                emitln!(w, "own.append(('{}', '{}', c))", o.view, o.instance);
            }
            None => emitln!(w, "own.append(('{}', '{}', b))", o.view, o.instance),
        }
    }
    w.push_str(OWN_REPORT);
    emitln!(w, "App.closeDocument('own')");
}

/// The report of each instance drawn alone: its centre and every edge, as a
/// view's are read (`DRAWING_REPORT`).
const OWN_REPORT: &str = r#"ad.recompute()
for k, i, v in own:
    R(f"own.{k}.{i}.centre", P(v.getGeometricCenter()))
    n = 0
    while True:
        try: e = v.getEdgeByIndex(n)
        except Exception: break
        c = e.Curve
        R(f"own.{k}.{i}.Edge{n}", "|".join([type(c).__name__, P(e.Vertexes[0].Point), P(e.Vertexes[-1].Point), P(getattr(c, 'Center', App.Vector())), repr(getattr(c, 'Radius', 0.0))]))
        n += 1
"#;

/// A headless run keeps no backup of a document it saves over (cad-asm-004
/// ruling 5): a two-round build would otherwise leave the first round's as
/// `.FCBak` beside the second. A parameter set is configuration, not logic;
/// it lands in the engine's own settings file (`run::headless`), never the
/// user's.
/// The first lines of every script: what it is, for a reader who opens one.
const HEADER: &str = "# Written by cad-engine from a .cad design: do not edit; edit the design and build again.\n\
# The script decides nothing (Law 3): every name, number and choice in it was fixed before it was written.";

const NO_BACKUPS: &str = "App.ParamGet('User parameter:BaseApp/Preferences/Document').SetBool('CreateBackupFiles', False)";

/// The file the script's facts go to, opened first: a file of their own, so
/// no kernel noise on stdout can land inside a fact line (ruling 1 on
/// cad-core-025-R4).
fn open_facts(w: &mut String, facts: &Path) {
    emitln!(w, "_facts = open({:?}, 'w')", facts.to_string_lossy());
}

/// The settings the process runs with, as facts: the files it was started
/// with (`-u`, `-s`) and what the pinned files say they are (cad-asm-005
/// ruling 4, cad-asm-006 ruling 2).
const SETTINGS: &str = "R('settings.file', App.ConfigGet('UserParameter'))
R('settings.pinned', App.ParamGet('User parameter:BaseApp/Preferences/CadEngine').GetString('Settings', ''))
R('settings.system', App.ConfigGet('SystemParameter'))
R('settings.system_pinned', App.ParamGet('System parameter:CadEngine').GetString('Settings', ''))
";

/// The GUI renderer's read-back of a written page's balloons (cad-asm-006
/// ruling 3): of the balloons the page's scene holds (TechDraw's
/// `QGIViewBalloon`, user type 36 of `QGIUserTypes.h`), how many have their
/// bubble (the child drawn one above the balloon) painted with a visible
/// fill, against the `n` the drawing places. Transport: a count read, judged
/// by the renderer (`run::unsettled`).
const BUBBLES: &str = "def bubbles(page, n):
    scenes = [v.scene() for v in Gui.getMainWindow().findChildren(QtWidgets.QGraphicsView) if v.scene() is not None and v.scene().objectName() == page]
    filled = [c for s in scenes[:1] for b in s.items() if b.type() == 65536 + 36 for c in b.childItems() if c.zValue() == b.zValue() + 1 and c.brush().style() != QtCore.Qt.NoBrush and c.brush().color().alpha() > 0]
    return f'{len(filled)}/{n}'
";

pub fn body_to_python(b: &Body, fcstd: &str, step: &str) -> String {
    body_script(b, fcstd, step, &crate::run::facts_of(Path::new(fcstd)))
}

/// As [`body_to_python`], its facts written to `facts`.
pub(crate) fn body_script(b: &Body, fcstd: &str, step: &str, facts: &Path) -> String {
    let mut s = String::new();
    let w = &mut s;
    emitln!(w, "{HEADER}");
    emitln!(w, "import FreeCAD as App, Part, Sketcher, Import");
    emitln!(w, "{NO_BACKUPS}");
    open_facts(w, facts);
    if !b.drawing.pages.is_empty() {
        emitln!(w, "import TechDraw");
    }
    if b.drawing
        .solid_exports
        .iter()
        .any(|e| e.kind == SolidFormat::Stl)
    {
        emitln!(w, "import Mesh");
    }
    emitln!(w, "V = App.Vector");
    emitln!(
        w,
        "# The part: one object or one property per line, in the design's history order."
    );
    emitln!(w, "doc = App.newDocument('rt')");
    emitln!(w, "body = doc.addObject('PartDesign::Body', '{}')", b.name);
    emitln!(
        w,
        "xy = [f for f in body.Origin.OriginFeatures if f.Role == 'XY_Plane'][0]"
    );
    emitln!(
        w,
        "# What the facts below are read from, filled as each is made: sketches, datums, pages, view groups,"
    );
    emitln!(w, "# views, dimensions, balloons and tables.");
    emitln!(w, "bodies = [body]");
    emitln!(w, "ops = []");
    emitln!(w, "sk = []");
    emitln!(w, "dm = []");
    emitln!(w, "pg = []");
    emitln!(w, "gr = []");
    emitln!(w, "vw = []");
    emitln!(w, "views = {{}}");
    emitln!(w, "dd = []");
    emitln!(w, "bl = []");
    emitln!(w, "tb = []");

    // History order: a sketch is made after the features before it, so a sketch
    // on a face finds the feature that owns the face.
    for k in 0..=b.features.len() {
        for start in b.bodies.iter().filter(|started| started.at == k) {
            emit_body(w, start);
        }
        for d in b.datums.iter().filter(|d| d.after == k) {
            emit_datum(w, d);
        }
        for sk in b.sketches.iter().filter(|sketch| sketch.after == k) {
            emit_sketch(w, sk);
        }
        if let Some(f) = b.features.get(k) {
            emit_feature(w, f);
        }
    }
    emit_drawing(w, &b.drawing, &[b.name.as_str()]);
    // the objects whose topology is reported in full; every feature is
    // reported by counts (cad-asm-007 ruling 5)
    let full: Vec<String> = b
        .in_full
        .iter()
        .map(|n| format!("doc.getObject({})", py_str(n)))
        .collect();
    emitln!(w, "full = [{}]", full.join(", "));
    // a groove's tool shape keeps no history to its sketch: its faces are
    // reported, which a cut face's history stops at (cad-core-002 ruling 2)
    let tools: Vec<String> = b
        .features
        .iter()
        .filter(|f| matches!(f, Feature::Groove { .. }) && b.in_full.iter().any(|n| n == f.name()))
        .map(|f| format!("doc.getObject({})", py_str(f.name())))
        .collect();
    emitln!(w, "tools = [{}]", tools.join(", "));
    // the features whose own validity is read: the body's (the tip's) is read
    // every round (cad-core-000 ruling 1)
    let checked: Vec<String> = b
        .valid_of
        .iter()
        .map(|n| format!("doc.getObject({})", py_str(n)))
        .collect();
    emitln!(w, "chk = [{}]", checked.join(", "));

    // Report: one RESULT line per fact, parsed back on the Rust side. A planar
    // face's outline centroid (B) is read from a face made of its outer wire:
    // making a face to read a property is a read, not logic (cad-ref-004
    // ruling 3). Only a planar face has a frame; any other reports its centre
    // of mass there, which nothing reads as a frame. The faces that bound an
    // edge are read from one map of each face's edges, made once per shape
    // (cad-asm-007 ruling 5: asking every face of every edge was the cost of
    // a long history, n³ in its features).
    w.push_str(
        r#"doc.recompute()
# The facts, read back: one RESULT line each, to the run's facts file (never the kernel's stdout), which cad-freecad parses and the board holds against its predictions.
def R(k, v): _facts.write(f"RESULT {k}={v}\n"); _facts.flush()
def P(p): return f"{p.x!r},{p.y!r},{p.z!r}"
def N(f):
    try: return P(f.normalAt(0, 0))
    except Exception: return "0.0,0.0,0.0"
def B(f):
    if type(f.Surface).__name__ != 'Plane': return P(f.CenterOfMass)
    return P(Part.Face(f.OuterWire).CenterOfMass)
ids = {x.ID: x.Name for x in doc.Objects}
def H(sh, ns):
    for n in ns:
        try: h = sh.getElementHistory(n)
        except Exception: h = None
        if h: return f"{ids.get(h[0], '')}:{h[1]}|{' '.join(h[2])}"
    return "|"
for s in sk:
    R(f"sketch.{s.Name}.solve", s.solve())
    R(f"sketch.{s.Name}.fully_constrained", bool(s.FullyConstrained))
    R(f"sketch.{s.Name}.dof", s.DoF)
    R(f"sketch.{s.Name}.frame", "|".join([P(s.Placement.Base), P(s.Placement.Rotation.multVec(App.Vector(1, 0, 0))), P(s.Placement.Rotation.multVec(App.Vector(0, 1, 0)))]))
for d in dm:
    R(f"datum.{d.Name}.frame", "|".join([P(d.Placement.Base), P(d.Placement.Rotation.multVec(App.Vector(1, 0, 0))), P(d.Placement.Rotation.multVec(App.Vector(0, 1, 0)))]))
for o in [x for bd in bodies for x in bd.Group if x.TypeId.startswith('PartDesign::')] + ops:
    if hasattr(o, 'Shape') and o not in dm:
        bad = [x for x in o.State if x in ("Invalid", "Error", "Touched")]
        R(f"feature.{o.Name}.state", "|".join(bad) or "ok")
        sh = o.Shape
        R(f"feature.{o.Name}.vertices", len(sh.Vertexes))
        R(f"feature.{o.Name}.edges", len(sh.Edges))
        R(f"feature.{o.Name}.faces", len(sh.Faces))
        R(f"feature.{o.Name}.wires", len(sh.Wires))
        R(f"feature.{o.Name}.shells", len(sh.Shells))
        R(f"feature.{o.Name}.solids", len(sh.Solids))
        if o in chk:
            R(f"feature.{o.Name}.valid", (not sh.isNull()) and sh.isValid())
for o in full:
    sh = o.Shape
    inv = {}
    for k, v in sh.ElementMap.items():
        inv.setdefault(v, []).append(k)
    for i, f in enumerate(sh.Faces, 1):
        u = f.Surface
        m = inv.get(f"Face{i}", [])
        b = f.BoundBox
        R(f"topo.{o.Name}.Face{i}", "|".join([type(u).__name__, N(f), P(f.CenterOfMass), B(f), repr(f.Area), P(getattr(u, 'Axis', App.Vector())), repr(getattr(u, 'Radius', 0.0)), P(getattr(u, 'Center', getattr(u, 'Position', App.Vector()))), P(f.valueAt(0, 0)), " ".join(m), P(App.Vector(b.XMin, b.YMin, b.ZMin)), P(App.Vector(b.XMax, b.YMax, b.ZMax)), repr(getattr(u, 'SemiAngle', 0.0)), H(sh, m)]))
    bound = {}
    for j, g in enumerate(sh.Faces, 1):
        for a in g.Edges:
            bound.setdefault(a.hashCode(), []).append((j, a))
    for i, e in enumerate(sh.Edges, 1):
        c = e.Curve
        adj = sorted({j for j, a in bound.get(e.hashCode(), []) if a.isSame(e)})
        R(f"topo.{o.Name}.Edge{i}", "|".join([type(c).__name__, P(e.Vertexes[0].Point), P(e.Vertexes[-1].Point), P(getattr(c, 'Center', App.Vector())), P(getattr(c, 'Axis', App.Vector())), repr(getattr(c, 'Radius', 0.0)), " ".join(f"Face{j}" for j in adj), " ".join(inv.get(f"Edge{i}", []))]))
    for i, x in enumerate(sh.Vertexes, 1):
        R(f"topo.{o.Name}.Vertex{i}", P(x.Point))
for o in tools:
    t = o.AddSubShape
    ti = {}
    for k, v in t.ElementMap.items():
        ti.setdefault(v, []).append(k)
    for i, f in enumerate(t.Faces, 1):
        u = f.Surface
        b = f.BoundBox
        R(f"tool.{o.Name}.Face{i}", "|".join([type(u).__name__, N(f), P(f.CenterOfMass), B(f), repr(f.Area), P(getattr(u, 'Axis', App.Vector())), repr(getattr(u, 'Radius', 0.0)), P(getattr(u, 'Center', getattr(u, 'Position', App.Vector()))), P(f.valueAt(0, 0)), " ".join(ti.get(f"Face{i}", [])), P(App.Vector(b.XMin, b.YMin, b.ZMin)), P(App.Vector(b.XMax, b.YMax, b.ZMax)), repr(getattr(u, 'SemiAngle', 0.0)), "|"]))
v = App.Version()
R("kernel.version", f"{v[0]}.{v[1]}.{v[2]}")
shp = body.Shape
R("body.valid", shp.isValid())
R("body.solids", len(shp.Solids))
R("body.volume", round(shp.Volume, 4))
R("body.coms", ";".join(f"{s.Volume:.6f}:{s.CenterOfMass.x:.6f},{s.CenterOfMass.y:.6f},{s.CenterOfMass.z:.6f}" for s in shp.Solids))
bb = shp.BoundBox
R("body.bbox", f"{bb.XLength:.4f},{bb.YLength:.4f},{bb.ZLength:.4f}")
R("body.bounds", f"{bb.XMin:.4f},{bb.YMin:.4f},{bb.ZMin:.4f},{bb.XMax:.4f},{bb.YMax:.4f},{bb.ZMax:.4f}")
"#,
    );
    w.push_str(SETTINGS);
    w.push_str(DRAWING_REPORT);
    if !b.drawing.marks.is_empty() {
        w.push_str(MARK_REPORT);
    }
    emitln!(w, "doc.saveAs({fcstd:?})");
    // the STEP: one file, one solid a step, each the shape its feature made
    // and named by it, so every step has a fact a STEP reader can read
    // (cad-core-010 ruling 1)
    let steps: Vec<String> = b
        .features
        .iter()
        .map(|f| format!("doc.getObject({})", py_str(f.name())))
        .collect();
    emitln!(w, "Import.export([{}], {step:?})", steps.join(", "));
    // a page as DXF is written headless, by TechDraw's own App code (Appendix A)
    let out = Path::new(fcstd).parent().unwrap_or_else(|| Path::new("."));
    for e in b
        .drawing
        .exports
        .iter()
        .filter(|e| e.kind == ExportKind::Dxf)
    {
        let to = out.join(&e.path);
        emitln!(
            w,
            "TechDraw.writeDXFPage(doc.getObject('{}'), {:?})",
            e.page,
            to.to_string_lossy()
        );
    }
    // a solid is written headless: STEP and STL from its feature's shape,
    // the document as it was saved
    for e in &b.drawing.solid_exports {
        let to = out.join(&e.path);
        let to = to.to_string_lossy();
        match e.kind {
            SolidFormat::Step => {
                emitln!(w, "Import.export([doc.getObject('{}')], {to:?})", e.object)
            }
            SolidFormat::Stl => {
                emitln!(w, "Mesh.export([doc.getObject('{}')], {to:?})", e.object)
            }
            SolidFormat::Fcstd => emitln!(w, "doc.saveCopy({to:?})"),
        }
    }
    emitln!(w, "R('done', True)");
    s
}

/// The assembly's script (T3.1 step 3): write each placeholder's document,
/// open each part's document (as its own build saved it), make the assembly's
/// document and save it first (a link to another document is made from a
/// saved one, FreeCAD 1.1.4), then one link per instance with its placement;
/// report each link's state, the box its shape fills and its volume, and how
/// many links there are; save. `out` is the build's output directory,
/// absolute; documents are named relative to it.
pub(crate) fn assembly_to_python(a: &Assembly, out: &Path, fcstd: &str, facts: &Path) -> String {
    let mut s = String::new();
    let w = &mut s;
    let at = |doc: &str| out.join(doc).to_string_lossy().into_owned();
    emitln!(w, "{HEADER}");
    emitln!(w, "import FreeCAD as App, Part");
    emitln!(w, "{NO_BACKUPS}");
    open_facts(w, facts);
    if !a.drawing.pages.is_empty() {
        emitln!(w, "import TechDraw");
    }
    emitln!(w, "V = App.Vector");
    for (k, p) in a.placeholders.iter().enumerate() {
        emitln!(w, "ph{k} = App.newDocument('ph{k}')");
        match p.shape {
            PlaceholderShape::Box { x, y, z } => {
                emitln!(w, "e = ph{k}.addObject('Part::Box', '{}')", p.object);
                emitln!(w, "e.Length = {x:?}");
                emitln!(w, "e.Width = {y:?}");
                emitln!(w, "e.Height = {z:?}");
            }
            PlaceholderShape::Cylinder { radius, height } => {
                emitln!(w, "e = ph{k}.addObject('Part::Cylinder', '{}')", p.object);
                emitln!(w, "e.Radius = {radius:?}");
                emitln!(w, "e.Height = {height:?}");
            }
        }
        emitln!(w, "ph{k}.recompute()");
        emitln!(w, "ph{k}.saveAs({:?})", at(&p.document));
    }
    for (k, p) in a.parts.iter().enumerate() {
        emitln!(w, "pd{k} = App.openDocument({:?})", at(&p.document));
    }
    emitln!(w, "doc = App.newDocument('rt')");
    emitln!(w, "doc.saveAs({fcstd:?})");
    for l in &a.links {
        emitln!(w, "l = doc.addObject('App::Link', '{}')", l.name);
        match l.target {
            // a target the model does not hold stops the run, and the run reports it
            LinkTarget::Part(k) => match a.parts.get(k) {
                Some(p) => emitln!(w, "l.LinkedObject = pd{k}.getObject('{}')", p.body),
                None => emitln!(w, "raise LookupError('{}: no part document {k}')", l.name),
            },
            LinkTarget::Placeholder(k) => match a.placeholders.get(k) {
                Some(p) => emitln!(w, "l.LinkedObject = ph{k}.getObject('{}')", p.object),
                None => emitln!(w, "raise LookupError('{}: no placeholder {k}')", l.name),
            },
        }
        let [x, y, z] = l.at;
        let [i, j, k] = l.axis;
        emitln!(
            w,
            "l.Placement = App.Placement(V({x:?}, {y:?}, {z:?}), App.Rotation(V({i:?}, {j:?}, {k:?}), {:?}))",
            l.angle
        );
    }
    // the links in one container: what a link to this assembly from above is
    // to. A link group, not an App::Part: it holds whether each element is
    // shown in a property of its own (`VisibilityList`), where an App::Part
    // asks each child's `Visibility`, which the GUI resets to hidden on
    // opening a document saved headless (probed on 1.1.4), so that a link
    // to it from above would draw as nothing
    emitln!(w, "a = doc.addObject('App::LinkGroup', '{}')", a.name);
    let held: Vec<String> = a
        .links
        .iter()
        .map(|l| format!("doc.getObject('{}')", l.name))
        .collect();
    emitln!(w, "a.ElementList = [{}]", held.join(", "));
    // the assembly's drawing (T3.4): its views are of the container
    if !a.drawing.pages.is_empty() {
        for list in ["pg", "gr", "vw", "dd", "bl", "tb"] {
            emitln!(w, "{list} = []");
        }
        emitln!(w, "views = {{}}");
        let links: Vec<&str> = a.links.iter().map(|l| l.name.as_str()).collect();
        emit_drawing(w, &a.drawing, &links);
    }
    emitln!(w, "doc.recompute()");
    // the report: one RESULT line per fact, read back on the Rust side
    w.push_str(
        r#"def R(k, v): _facts.write(f"RESULT {k}={v}\n"); _facts.flush()
def B(s):
    b = s.BoundBox
    return f"{b.XMin:.4f},{b.YMin:.4f},{b.ZMin:.4f},{b.XMax:.4f},{b.YMax:.4f},{b.ZMax:.4f}"
def S(o): return "|".join([x for x in o.State if x in ("Invalid", "Error", "Touched")]) or "ok"
"#,
    );
    w.push_str(SETTINGS);
    emitln!(
        w,
        "R('assembly.links', len([o for o in doc.Objects if o.TypeId == 'App::Link']))"
    );
    for l in &a.links {
        emitln!(w, "R('link.{0}.state', S(doc.getObject('{0}')))", l.name);
        emitln!(w, "s = Part.getShape(doc.getObject('{}'))", l.name);
        emitln!(w, "R('link.{}.bbox', B(s))", l.name);
        emitln!(w, "R('link.{}.volume', round(s.Volume, 4))", l.name);
    }
    // interference: the volume two placed shapes have in common, for each
    // pair the board could not hold apart by their boxes, named here, and
    // how far apart they are (0 where they touch or overlap; T6.6)
    for (x, y) in a
        .asked
        .iter()
        .filter_map(|(i, j)| a.links.get(*i).zip(a.links.get(*j)))
    {
        emitln!(
            w,
            "R('common.{0}.{1}', round(Part.getShape(doc.getObject('{0}')).common(Part.getShape(doc.getObject('{1}'))).Volume, 4))",
            x.name,
            y.name
        );
        emitln!(
            w,
            "R('distance.{0}.{1}', round(Part.getShape(doc.getObject('{0}')).distToShape(Part.getShape(doc.getObject('{1}')))[0], 4))",
            x.name,
            y.name
        );
    }
    // a sub-assembly's own pairs, through its link, where this assembly
    // stands it: each instance's shape by its subname in the link (T6.6)
    for (n, x, y) in a.nested.iter().filter_map(|p| {
        let l = a.links.get(p.link)?;
        Some((&l.name, &p.a_sub, &p.b_sub))
    }) {
        // the report's key names them by their subnames, the last dot dropped
        let key = format!(
            "{n}.{}.{}",
            x.trim_end_matches('.'),
            y.trim_end_matches('.')
        );
        emitln!(
            w,
            "x, y = Part.getShape(doc.getObject('{n}'), '{x}'), Part.getShape(doc.getObject('{n}'), '{y}')"
        );
        emitln!(w, "R('common.{key}', round(x.common(y).Volume, 4))");
        emitln!(w, "R('distance.{key}', round(x.distToShape(y)[0], 4))");
    }
    if !a.drawing.pages.is_empty() {
        emitln!(w, "def P(p): return f\"{{p.x!r}},{{p.y!r}},{{p.z!r}}\"");
        w.push_str(DRAWING_REPORT);
        if !a.drawing.marks.is_empty() {
            w.push_str(MARK_REPORT);
        }
        emit_own(w, &a.drawing);
    }
    emitln!(w, "v = App.Version()");
    emitln!(w, "R('kernel.version', f\"{{v[0]}}.{{v[1]}}.{{v[2]}}\")");
    emitln!(w, "doc.save()");
    // a page as DXF is written headless, by TechDraw's own App code
    for e in a
        .drawing
        .exports
        .iter()
        .filter(|e| e.kind == ExportKind::Dxf)
    {
        emitln!(
            w,
            "TechDraw.writeDXFPage(doc.getObject('{}'), {:?})",
            e.page,
            out.join(&e.path).to_string_lossy()
        );
    }
    emitln!(w, "R('done', True)");
    s
}

/// The throwaway first write of the page exported to `path`, when the GUI
/// renderer primes it (see [`render_to_python`]).
pub(crate) fn primer(path: &str) -> String {
    format!("{path}.primer.svg")
}

/// Let the GUI finish drawing a page it has just opened, before it is written
/// out. With the GUI up, TechDraw draws each view (hidden-line removal, then
/// its faces) on Qt's thread pool and finishes on the event loop, and a
/// dimension once its view is (observed on 1.1.4, cad-ref-006: written at
/// once, the section had no geometry and its dimension was not drawn). So the
/// script pauses `pause_ms` (0 the first time), blocks on the pool, processes
/// what it posted, recomputes the dimensions on what was drawn and does so
/// again. Whether that was enough is not decided here: [`settled_report`]
/// reports what each view and dimension has, and the renderer in Rust refuses
/// the page if anything is missing (ruling 6 on cad-ref-006). Transport.
pub(crate) fn settle(w: &mut String, pause_ms: u32) {
    emitln!(w, "    QtWidgets.QApplication.processEvents()");
    emitln!(w, "    QtCore.QThread.msleep({pause_ms})");
    emitln!(w, "    QtCore.QThreadPool.globalInstance().waitForDone()");
    emitln!(w, "    QtWidgets.QApplication.processEvents()");
    emitln!(w, "    doc.recompute()");
    emitln!(w, "    QtCore.QThreadPool.globalInstance().waitForDone()");
    emitln!(w, "    QtWidgets.QApplication.processEvents()");
}

/// What a settled page has, read for the renderer to judge: per view, how
/// many visible edges it has drawn (`settled.view.<label>`), per dimension
/// the value it shows (`settled.dim.<label>`). Reads, one per object named.
pub(crate) fn settled_report(w: &mut String, views: &[String], dims: &[String]) {
    for v in views {
        emitln!(
            w,
            "    R('settled.view.{v}', len(doc.getObjectsByLabel('{v}')[0].getVisibleEdges()))"
        );
    }
    for d in dims {
        emitln!(
            w,
            "    R('settled.dim.{d}', repr(doc.getObjectsByLabel('{d}')[0].getRawValue()))"
        );
    }
}

/// The script the GUI renderer runs: open the document the headless run
/// saved, open each page's view so the GUI draws it, and write it out as SVG or
/// PDF by the page view's own export (`MDIViewPage::saveSVG`, the printer);
/// then report and quit. Transport, as the headless script is: the one guard
/// is that the GUI quits whatever happens, so a failed render cannot hang it.
///
/// `prime` (the retry, cad-asm-007 ruling 1): each page is first written once
/// to `<file>.primer.svg` and settled again before the write that is kept.
/// On 1.1.4 the first export of a page after it is opened may write its
/// balloons' bubbles unfilled (their brush not yet set: 4 of 20 renders of
/// the headstock), however long the settle; a later export of the same page
/// fills them (60 of 60). The primer is thrown away by the renderer in Rust.
pub(crate) fn render_to_python(
    d: &Drawing,
    fcstd: &str,
    result: &str,
    out: &Path,
    pause_ms: u32,
    prime: bool,
) -> String {
    let mut s = String::new();
    let w = &mut s;
    emitln!(
        w,
        "import FreeCAD as App, FreeCADGui as Gui, TechDrawGui, os"
    );
    emitln!(w, "from PySide import QtWidgets, QtCore");
    emitln!(w, "out = open({result:?}, 'w')");
    emitln!(
        w,
        "def R(k, v): out.write(f\"RESULT {{k}}={{v}}\\n\"); out.flush()"
    );
    w.push_str(BUBBLES);
    emitln!(w, "try:");
    for l in SETTINGS.lines() {
        emitln!(w, "    {l}");
    }
    emitln!(w, "    doc = App.openDocument({fcstd:?})");
    emitln!(w, "    doc.recompute()");
    for e in &d.exports {
        let call = match e.kind {
            ExportKind::Svg => "exportPageAsSvg",
            ExportKind::Pdf => "exportPageAsPdf",
            ExportKind::Dxf => continue,
        };
        let to = out.join(&e.path);
        emitln!(w, "    p = doc.getObject('{}')", e.page);
        emitln!(w, "    p.ViewObject.doubleClicked()");
        settle(w, pause_ms);
        if prime {
            let primer = out.join(primer(&e.path));
            emitln!(
                w,
                "    TechDrawGui.exportPageAsSvg(p, {:?})",
                primer.to_string_lossy()
            );
            settle(w, 0);
        }
        let (views, dims) = on_page(d, &e.page);
        settled_report(w, &views, &dims);
        emitln!(w, "    TechDrawGui.{call}(p, {:?})", to.to_string_lossy());
        // a datum's frame is a balloon too, its square bubble filled
        // (T7.5 step 4): counted with the page's balloons
        let datums = d
            .marks
            .iter()
            .filter(|m| m.page == e.page && m.shape == MarkShape::Datum && m.view.is_some())
            .count();
        let balloons = d
            .balloons
            .iter()
            .filter(|b| b.page == e.page)
            .count()
            .saturating_add(datums);
        emitln!(
            w,
            "    R('settled.bubbles.{}', bubbles('{}', {balloons}))",
            e.path,
            e.page
        );
    }
    emitln!(w, "    R('render.mode', 'gui')");
    emitln!(w, "    R('done', True)");
    emitln!(w, "finally:");
    emitln!(w, "    out.close()");
    emitln!(w, "    os._exit(0)");
    s
}

#[cfg(test)]
mod assembly_tests {
    use super::*;

    fn assembly() -> Assembly {
        Assembly {
            name: "Assembly".to_owned(),
            parts: vec![PartDocument {
                document: "housing/Part.FCStd".to_owned(),
                body: "Part".to_owned(),
            }],
            placeholders: vec![Placeholder {
                document: "tbd-spindle.FCStd".to_owned(),
                object: "Envelope".to_owned(),
                shape: PlaceholderShape::Cylinder {
                    radius: 25.0,
                    height: 300.0,
                },
            }],
            links: vec![
                Link {
                    name: "housing_1".to_owned(),
                    instance: "housing-1".to_owned(),
                    target: LinkTarget::Part(0),
                    at: [300.0, 0.0, 0.0],
                    axis: [0.0, 0.0, 1.0],
                    angle: 90.0,
                },
                Link {
                    name: "spindle_1".to_owned(),
                    instance: "spindle-1".to_owned(),
                    target: LinkTarget::Placeholder(0),
                    at: [0.0; 3],
                    axis: [0.0, 0.0, 1.0],
                    angle: 0.0,
                },
            ],
            asked: vec![(0, 1)],
            nested: Vec::new(),
            drawing: Drawing::default(),
        }
    }

    /// A datum's frame is drawn as a balloon with its bubble filled (T7.5
    /// step 4), so the page's bubbles to be filled count it with the
    /// balloons (cad-core-029-R4: a sheet with a datum and no balloon was
    /// refused as "1 of 0" drawn filled); a finish and a note are not.
    #[test]
    fn a_datums_frame_is_counted_among_the_bubbles_a_page_fills() {
        let mark = |name: &str, shape, view: Option<&str>| PageMark {
            name: name.to_owned(),
            page: "drawing".to_owned(),
            view: view.map(str::to_owned),
            shape,
            text: "A".to_owned(),
            at: [0.0, 0.0],
        };
        let d = Drawing {
            exports: vec![PageExport {
                page: "drawing".to_owned(),
                kind: ExportKind::Svg,
                path: "s.svg".to_owned(),
            }],
            marks: vec![
                mark("datum-a", MarkShape::Datum, Some("views_front")),
                mark("ground-a", MarkShape::Finish, Some("views_front")),
                mark("bond-note", MarkShape::Note, None),
            ],
            ..Drawing::default()
        };
        let py = render_to_python(&d, "/o/A.FCStd", "/o/r.txt", Path::new("/o"), 0, false);
        assert!(py.contains("bubbles('drawing', 1)"), "{py}");
    }

    /// The retry primes each page (cad-asm-007 ruling 1): written once to a
    /// primer and settled again before the write that is kept and read back;
    /// the first attempt writes each page once.
    #[test]
    fn the_retry_writes_each_page_to_a_primer_before_the_kept_write() {
        let d = Drawing {
            exports: vec![
                PageExport {
                    page: "drawing".to_owned(),
                    kind: ExportKind::Svg,
                    path: "h.svg".to_owned(),
                },
                PageExport {
                    page: "drawing".to_owned(),
                    kind: ExportKind::Pdf,
                    path: "h.pdf".to_owned(),
                },
            ],
            ..Drawing::default()
        };
        let first = render_to_python(&d, "/o/A.FCStd", "/o/r.txt", Path::new("/o"), 0, false);
        assert!(!first.contains("primer"), "{first}");
        let retry = render_to_python(&d, "/o/A.FCStd", "/o/r.txt", Path::new("/o"), 5000, true);
        for (primer, kept) in [
            (
                "TechDrawGui.exportPageAsSvg(p, \"/o/h.svg.primer.svg\")",
                "TechDrawGui.exportPageAsSvg(p, \"/o/h.svg\")",
            ),
            (
                "TechDrawGui.exportPageAsSvg(p, \"/o/h.pdf.primer.svg\")",
                "TechDrawGui.exportPageAsPdf(p, \"/o/h.pdf\")",
            ),
        ] {
            let (p, k) = (retry.find(primer), retry.find(kept));
            assert!(p.is_some() && p < k, "{primer} before {kept} in:\n{retry}");
            // settled again between the two
            let between = &retry[p.unwrap()..k.unwrap()];
            assert!(between.contains("waitForDone()"), "{between}");
        }
        assert!(retry.contains("QtCore.QThread.msleep(5000)"));
    }

    /// Law 3 for an assembly: objects, properties and numbers the board
    /// gave; the document saved before the links to other documents are made
    /// (FreeCAD 1.1.4 refuses a link from an unsaved one); the report reads.
    #[test]
    fn the_assemblys_script_is_links_and_their_placements_and_no_logic() {
        let py = assembly_to_python(
            &assembly(),
            Path::new("/out"),
            "/out/Assembly.FCStd",
            Path::new("/out/Assembly.facts"),
        );
        let building = py.split("doc.recompute()").next().expect("building half");
        for banned in [" if ", "for ", "while ", "lambda", "try:", "def "] {
            assert!(!building.contains(banned), "{banned:?} in:\n{building}");
        }
        for line in [
            "e = ph0.addObject('Part::Cylinder', 'Envelope')",
            "e.Radius = 25.0",
            "e.Height = 300.0",
            "ph0.saveAs(\"/out/tbd-spindle.FCStd\")",
            "pd0 = App.openDocument(\"/out/housing/Part.FCStd\")",
            "l = doc.addObject('App::Link', 'housing_1')",
            "l.LinkedObject = pd0.getObject('Part')",
            "l.Placement = App.Placement(V(300.0, 0.0, 0.0), App.Rotation(V(0.0, 0.0, 1.0), 90.0))",
            "l.LinkedObject = ph0.getObject('Envelope')",
        ] {
            assert!(py.lines().any(|l| l == line), "no {line:?} in:\n{py}");
        }
        let saved = py.find("doc.saveAs(").expect("saved");
        let linked = py.find("App::Link").expect("linked");
        assert!(saved < linked, "the document is saved before it links");
        assert!(py.contains("R('link.spindle_1.volume'"));
        // interference, a pair at a time, of the links
        assert!(py.contains("R('common.housing_1.spindle_1', round(Part.getShape(doc.getObject('housing_1')).common(Part.getShape(doc.getObject('spindle_1'))).Volume, 4))"));
        assert_eq!(py.matches("R('common.").count(), 1);
        // and how far apart they are: touching or apart (T6.6)
        assert!(py.contains("R('distance.housing_1.spindle_1', round(Part.getShape(doc.getObject('housing_1')).distToShape(Part.getShape(doc.getObject('spindle_1')))[0], 4))"));
        // a sub-assembly's own pair, through its link by subnames (T6.6)
        let mut nested = assembly();
        nested.nested.push(NestedPair {
            link: 0,
            a: "motor-1's stator-1".to_owned(),
            b: "pulley-1".to_owned(),
            a_sub: "motor_1.stator_1.".to_owned(),
            b_sub: "pulley_1.".to_owned(),
        });
        let py = assembly_to_python(
            &nested,
            Path::new("/out"),
            "/out/Assembly.FCStd",
            Path::new("/out/Assembly.facts"),
        );
        for line in [
            "x, y = Part.getShape(doc.getObject('housing_1'), 'motor_1.stator_1.'), Part.getShape(doc.getObject('housing_1'), 'pulley_1.')",
            "R('common.housing_1.motor_1.stator_1.pulley_1', round(x.common(y).Volume, 4))",
            "R('distance.housing_1.motor_1.stator_1.pulley_1', round(x.distToShape(y)[0], 4))",
        ] {
            assert!(py.lines().any(|l| l == line), "no {line:?} in:\n{py}");
        }
        // a pair the board holds apart by bounds is not asked
        let mut clear = assembly();
        clear.asked.clear();
        let py = assembly_to_python(
            &clear,
            Path::new("/out"),
            "/out/Assembly.FCStd",
            Path::new("/out/Assembly.facts"),
        );
        assert_eq!(py.matches("R('common.").count(), 0);
    }
}
