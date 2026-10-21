//! Lowers the typed model to FreeCAD Python. The emitted script is deliberately
//! dumb: create objects, set properties, recompute, report. No logic lives in it.

use cad_lower::api::*;
use std::fmt::Write;
use std::path::Path;

fn cons_py(c: &Cons) -> String {
    match c {
        Cons::Coincident(g1, p1, g2, p2) => {
            format!("'Coincident',{g1},{},{g2},{}", *p1 as i32, *p2 as i32)
        }
        Cons::Horizontal(g) => format!("'Horizontal',{g}"),
        Cons::Vertical(g) => format!("'Vertical',{g}"),
        // -1,1 is the sketch root point in FreeCAD's numbering.
        Cons::AtOrigin(g, p) => format!("'Coincident',-1,1,{g},{}", *p as i32),
        Cons::LengthX(g, Mm(v)) => format!("'DistanceX',{g},{v:?}"),
        Cons::LengthY(g, Mm(v)) => format!("'DistanceY',{g},{v:?}"),
        Cons::OffsetX(g, p, Mm(v)) => format!("'DistanceX',-1,1,{g},{},{v:?}", *p as i32),
        Cons::OffsetY(g, p, Mm(v)) => format!("'DistanceY',-1,1,{g},{},{v:?}", *p as i32),
        // -1 is the sketch's horizontal axis, -2 its vertical one.
        Cons::OnAxisX(g, p) => format!("'PointOnObject',{g},{},-1", *p as i32),
        Cons::OnAxisY(g, p) => format!("'PointOnObject',{g},{},-2", *p as i32),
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
    }
}

fn emit_sketch(w: &mut String, sk: &Sketch) {
    writeln!(
        w,
        "s = body.newObject('Sketcher::SketchObject', '{}')",
        sk.name
    )
    .unwrap();
    // every sketch hangs off the body's XY plane, placed by the frame the board
    // recorded; the kernel's own frame for a face is not the one the language defines
    writeln!(w, "s.AttachmentSupport = (xy, [''])").unwrap();
    writeln!(w, "s.MapMode = 'FlatFace'").unwrap();
    writeln!(w, "s.AttachmentOffset = {}", placement_py(&sk.frame)).unwrap();
    for g in &sk.geom {
        writeln!(w, "s.addGeometry({}, False)", geom_py(g)).unwrap();
    }
    for c in &sk.cons {
        writeln!(w, "s.addConstraint(Sketcher.Constraint({}))", cons_py(c)).unwrap();
    }
    writeln!(w, "sk.append(s)").unwrap();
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
    writeln!(w, "d = body.newObject('{kind}', '{}')", d.name).unwrap();
    writeln!(w, "d.MapMode = 'Deactivated'").unwrap();
    writeln!(w, "d.Placement = {}", placement_py(&d.placement)).unwrap();
    writeln!(w, "dm.append(d)").unwrap();
}

fn emit_feature(w: &mut String, f: &Feature) {
    match f {
        Feature::Pad {
            name,
            sketch,
            length,
        } => {
            writeln!(w, "f = body.newObject('PartDesign::Pad', '{name}')").unwrap();
            writeln!(w, "f.Profile = sk[{sketch}]").unwrap();
            writeln!(w, "f.Length = {:?}", length.0).unwrap();
        }
        Feature::PocketThrough { name, sketch } => {
            writeln!(w, "f = body.newObject('PartDesign::Pocket', '{name}')").unwrap();
            writeln!(w, "f.Profile = sk[{sketch}]").unwrap();
            writeln!(w, "f.Type = 'ThroughAll'").unwrap();
        }
        Feature::PocketBlind {
            name,
            sketch,
            depth,
        } => {
            writeln!(w, "f = body.newObject('PartDesign::Pocket', '{name}')").unwrap();
            writeln!(w, "f.Profile = sk[{sketch}]").unwrap();
            writeln!(w, "f.Type = 'Length'").unwrap();
            writeln!(w, "f.Length = {:?}", depth.0).unwrap();
        }
        Feature::PocketUpTo {
            name,
            sketch,
            base,
            face,
        } => {
            writeln!(w, "f = body.newObject('PartDesign::Pocket', '{name}')").unwrap();
            writeln!(w, "f.Profile = sk[{sketch}]").unwrap();
            writeln!(w, "f.Type = 'UpToFace'").unwrap();
            writeln!(w, "f.UpToFace = (doc.getObject('{base}'), [{face:?}])").unwrap();
        }
        Feature::Fillet {
            name,
            base,
            edges,
            radius,
        } => {
            let list: Vec<String> = edges.iter().map(|e| format!("{e:?}")).collect();
            writeln!(w, "f = body.newObject('PartDesign::Fillet', '{name}')").unwrap();
            writeln!(
                w,
                "f.Base = (doc.getObject('{base}'), [{}])",
                list.join(",")
            )
            .unwrap();
            writeln!(w, "f.Radius = {:?}", radius.0).unwrap();
        }
        Feature::Chamfer {
            name,
            base,
            edges,
            size,
        } => {
            let list: Vec<String> = edges.iter().map(|e| format!("{e:?}")).collect();
            writeln!(w, "f = body.newObject('PartDesign::Chamfer', '{name}')").unwrap();
            writeln!(
                w,
                "f.Base = (doc.getObject('{base}'), [{}])",
                list.join(",")
            )
            .unwrap();
            writeln!(w, "f.Size = {:?}", size.0).unwrap();
        }
        Feature::LinearPattern {
            name,
            original,
            direction,
            along,
            spacing,
            occurrences,
        } => {
            writeln!(
                w,
                "f = body.newObject('PartDesign::LinearPattern', '{name}')"
            )
            .unwrap();
            writeln!(w, "f.Originals = [doc.getObject('{original}')]").unwrap();
            writeln!(
                w,
                "f.Direction = (sk[{direction}], ['{}'])",
                axis_py(*along)
            )
            .unwrap();
            writeln!(w, "f.Mode = 'Spacing'").unwrap();
            writeln!(w, "f.Offset = {:?}", spacing.0).unwrap();
            writeln!(w, "f.Occurrences = {occurrences}").unwrap();
            writeln!(w, "body.Tip = f").unwrap();
        }
        Feature::PolarPattern {
            name,
            original,
            direction,
            about,
            angle,
            occurrences,
        } => {
            writeln!(
                w,
                "f = body.newObject('PartDesign::PolarPattern', '{name}')"
            )
            .unwrap();
            writeln!(w, "f.Originals = [doc.getObject('{original}')]").unwrap();
            match about {
                Some(datum) => writeln!(w, "f.Axis = (doc.getObject('{datum}'), [''])").unwrap(),
                None => writeln!(w, "f.Axis = (sk[{direction}], ['N_Axis'])").unwrap(),
            }
            writeln!(w, "f.Angle = {angle:?}").unwrap();
            writeln!(w, "f.Occurrences = {occurrences}").unwrap();
            writeln!(w, "body.Tip = f").unwrap();
        }
        Feature::GridPattern {
            name,
            original,
            direction,
            rows,
        } => {
            // the kernel gives a transform its support only once the feature before it is recomputed
            writeln!(w, "doc.recompute()").unwrap();
            writeln!(
                w,
                "f = body.newObject('PartDesign::MultiTransform', '{name}')"
            )
            .unwrap();
            writeln!(w, "f.Originals = [doc.getObject('{original}')]").unwrap();
            let mut made = Vec::new();
            for (i, row) in rows.iter().enumerate() {
                let t = format!("{name}_{i}");
                writeln!(
                    w,
                    "t{i} = body.newObject('PartDesign::LinearPattern', '{t}')"
                )
                .unwrap();
                writeln!(
                    w,
                    "t{i}.Direction = (sk[{direction}], ['{}'])",
                    axis_py(row.along)
                )
                .unwrap();
                writeln!(w, "t{i}.Mode = 'Spacing'").unwrap();
                writeln!(w, "t{i}.Offset = {:?}", row.spacing.0).unwrap();
                writeln!(w, "t{i}.Occurrences = {}", row.occurrences).unwrap();
                made.push(format!("t{i}"));
            }
            writeln!(w, "f.Transformations = [{}]", made.join(", ")).unwrap();
            writeln!(w, "body.Tip = f").unwrap();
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
    }
}

/// The texts the template lets a page fill (`freecad:editable` in its SVG),
/// each as shipped with someone else's words in it ("A. Nemesis", "Stainless
/// steel", "1 : 1", the date format). A page writes every one: the four the
/// source and the views give, the rest blank, so nothing is left as shipped.
pub(crate) fn template_fields(size: PageSize) -> &'static [&'static str] {
    match size {
        PageSize::A4 => &[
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
            c if (c as u32) <= 0xffff => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push_str(&format!("\\U{:08x}", c as u32)),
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
    }
}

/// The drawing, as TechDraw's document objects with their properties set, as
/// the GUI sets them (V&S Appendix A, object recipes); no TechDraw Python
/// helper and no GUI command. A dimension measures true: its 2D references
/// are the view's edge or vertices, its 3D references the solid's they depict.
fn emit_drawing(w: &mut String, d: &Drawing, body: &str) {
    for p in &d.pages {
        let template = crate::run::templates().join(template_file(p.size));
        writeln!(w, "p = doc.addObject('TechDraw::DrawPage', '{}')", p.name).unwrap();
        writeln!(
            w,
            "t = doc.addObject('TechDraw::DrawSVGTemplate', '{}_template')",
            p.name
        )
        .unwrap();
        writeln!(w, "t.Template = {:?}", template.to_string_lossy()).unwrap();
        let fields: Vec<String> = template_fields(p.size)
            .iter()
            .map(|f| {
                let text = match *f {
                    "title" => &p.title,
                    "drawing_number" => &p.number,
                    "creator" => &p.drawn_by,
                    "scale" => &p.scale,
                    _ => "",
                };
                format!("'{f}': {}", py_str(text))
            })
            .collect();
        writeln!(w, "t.EditableTexts = {{{}}}", fields.join(", ")).unwrap();
        writeln!(w, "p.Template = t").unwrap();
        writeln!(w, "pg.append(('{}', p))", p.name).unwrap();
    }
    let v3 = |a: [f64; 3]| format!("V({:?},{:?},{:?})", a[0], a[1], a[2]);
    // a projection group: its source, third angle, its scale and where its
    // anchor stands; its items are added to it by kind, the anchor first
    for g in &d.groups {
        writeln!(
            w,
            "g = doc.addObject('TechDraw::DrawProjGroup', '{}')",
            g.name
        )
        .unwrap();
        writeln!(w, "doc.getObject('{}').addView(g)", g.page).unwrap();
        writeln!(w, "g.Source = [doc.getObject('{body}')]").unwrap();
        writeln!(w, "g.ProjectionType = 'Third angle'").unwrap();
        writeln!(w, "g.ScaleType = 'Custom'").unwrap();
        writeln!(w, "g.Scale = {:?}", g.scale).unwrap();
        writeln!(w, "g.X = {:?}", g.x).unwrap();
        writeln!(w, "g.Y = {:?}", g.y).unwrap();
        writeln!(w, "gr.append(('{}', g))", g.name).unwrap();
    }
    for v in &d.views {
        match &v.in_group {
            Some(item) => {
                writeln!(
                    w,
                    "v = doc.getObject('{}').addProjection('{}')",
                    item.group,
                    item_kind(item.kind)
                )
                .unwrap();
                writeln!(w, "v.Label = '{}'", v.name).unwrap();
                // the anchor looks as the board says; the group turns the rest
                if item.kind == ItemKind::Front {
                    writeln!(w, "v.Direction = {}", v3(v.direction)).unwrap();
                    writeln!(w, "v.XDirection = {}", v3(v.x_direction)).unwrap();
                }
            }
            None => {
                let ty = if v.section.is_some() {
                    "DrawViewSection"
                } else {
                    "DrawViewPart"
                };
                writeln!(w, "v = doc.addObject('TechDraw::{ty}', '{}')", v.name).unwrap();
                // a section: cut from its base view on the board's plane, the
                // arrows on the base pointing the way it looks
                if let Some(cut) = &v.section {
                    writeln!(w, "v.BaseView = views['{}']", cut.base).unwrap();
                    writeln!(w, "v.SectionNormal = {}", v3(cut.normal)).unwrap();
                    writeln!(w, "v.SectionOrigin = {}", v3(cut.origin)).unwrap();
                    writeln!(w, "v.SectionDirection = '{}'", looking(cut.looking)).unwrap();
                }
                writeln!(w, "v.Source = [doc.getObject('{body}')]").unwrap();
                writeln!(w, "v.Direction = {}", v3(v.direction)).unwrap();
                writeln!(w, "v.XDirection = {}", v3(v.x_direction)).unwrap();
                writeln!(w, "v.ScaleType = 'Custom'").unwrap();
                writeln!(w, "v.Scale = {:?}", v.scale).unwrap();
                // placed after it is added: a page puts a view it adds that
                // has no owner at its centre (DrawPage::addView, App C++)
                writeln!(w, "doc.getObject('{}').addView(v)", v.page).unwrap();
                writeln!(w, "v.X = {:?}", v.x).unwrap();
                writeln!(w, "v.Y = {:?}", v.y).unwrap();
            }
        }
        writeln!(w, "vw.append(('{}', v))", v.name).unwrap();
        writeln!(w, "views['{}'] = v", v.name).unwrap();
    }
    // TechDraw reads a dimension's 2D references when they are set: the views
    // must be drawn first, and the points they mark
    let marked = d.views.iter().any(|v| !v.marks.is_empty());
    if !d.dims.is_empty() || marked {
        writeln!(w, "doc.recompute()").unwrap();
    }
    for v in d.views.iter().filter(|v| !v.marks.is_empty()) {
        for [x, y] in &v.marks {
            writeln!(
                w,
                "views['{}'].makeCosmeticVertex(V({x:?},{y:?},0.0))",
                v.name
            )
            .unwrap();
        }
    }
    if marked {
        writeln!(w, "doc.recompute()").unwrap();
    }
    for m in &d.dims {
        let refs = |obj: &str, names: &[String]| {
            names
                .iter()
                .map(|n| format!("({obj}, {n:?})"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        writeln!(
            w,
            "m = doc.addObject('TechDraw::DrawViewDimension', '{}')",
            m.name
        )
        .unwrap();
        writeln!(w, "m.Type = '{}'", dim_type(m.kind)).unwrap();
        // true from the solid's elements, or in the view where the cut shows
        // what is not an element of the solid
        match m.measured {
            Measured::True => writeln!(w, "m.MeasureType = 'True'").unwrap(),
            Measured::Projected => writeln!(w, "m.MeasureType = 'Projected'").unwrap(),
        }
        writeln!(
            w,
            "m.References2D = [{}]",
            refs(&format!("views['{}']", m.view), &m.view_refs)
        )
        .unwrap();
        if m.measured == Measured::True {
            writeln!(
                w,
                "m.References3D = [{}]",
                refs(&format!("doc.getObject('{}')", m.base), &m.refs)
            )
            .unwrap();
        }
        // the text: the value, as a diameter, or `?` for a value not yet given
        match m.text {
            DimText::Value => {}
            DimText::Diameter => writeln!(w, "m.FormatSpec = '⌀%.2w'").unwrap(),
            DimText::Unknown => {
                writeln!(w, "m.Arbitrary = True").unwrap();
                writeln!(w, "m.FormatSpec = '?'").unwrap();
            }
        }
        // the label, from the view's centre on the sheet, where the source places it
        if let Some([x, y]) = m.label {
            writeln!(w, "m.X = {x:?}").unwrap();
            writeln!(w, "m.Y = {y:?}").unwrap();
        }
        writeln!(w, "doc.getObject('{}').addView(m)", m.page).unwrap();
        writeln!(w, "dd.append(('{}', m))", m.name).unwrap();
    }
}

/// The views and dimensions a page draws, by their labels.
fn on_page(b: &Body, page: &str) -> (Vec<String>, Vec<String>) {
    let views = b.drawing.views.iter().filter(|v| v.page == page);
    let dims = b.drawing.dims.iter().filter(|d| d.page == page);
    (
        views.map(|v| v.name.clone()).collect(),
        dims.map(|d| d.name.clone()).collect(),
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

pub fn body_to_python(b: &Body, fcstd: &str, step: &str) -> String {
    let mut s = String::new();
    let w = &mut s;
    writeln!(w, "import FreeCAD as App, Part, Sketcher, Import").unwrap();
    if !b.drawing.pages.is_empty() {
        writeln!(w, "import TechDraw").unwrap();
    }
    if b.drawing
        .solid_exports
        .iter()
        .any(|e| e.kind == SolidFormat::Stl)
    {
        writeln!(w, "import Mesh").unwrap();
    }
    writeln!(w, "V = App.Vector").unwrap();
    writeln!(w, "doc = App.newDocument('rt')").unwrap();
    writeln!(w, "body = doc.addObject('PartDesign::Body', '{}')", b.name).unwrap();
    writeln!(
        w,
        "xy = [f for f in body.Origin.OriginFeatures if f.Role == 'XY_Plane'][0]"
    )
    .unwrap();
    writeln!(w, "sk = []").unwrap();
    writeln!(w, "dm = []").unwrap();
    writeln!(w, "pg = []").unwrap();
    writeln!(w, "gr = []").unwrap();
    writeln!(w, "vw = []").unwrap();
    writeln!(w, "views = {{}}").unwrap();
    writeln!(w, "dd = []").unwrap();

    // History order: a sketch is made after the features before it, so a sketch
    // on a face finds the feature that owns the face.
    for k in 0..=b.features.len() {
        for d in b.datums.iter().filter(|d| d.after == k) {
            emit_datum(w, d);
        }
        for sk in b.sketches.iter().filter(|s| s.after == k) {
            emit_sketch(w, sk);
        }
        if let Some(f) = b.features.get(k) {
            emit_feature(w, f);
        }
    }
    emit_drawing(w, &b.drawing, &b.name);

    // Report: one RESULT line per fact, parsed back on the Rust side. A planar
    // face's outline centroid (B) is read from a face made of its outer wire:
    // making a face to read a property is a read, not logic (cad-ref-004
    // ruling 3). Only a planar face has a frame; any other reports its centre
    // of mass there, which nothing reads as a frame.
    w.push_str(
        r#"doc.recompute()
def R(k, v): print(f"RESULT {k}={v}", flush=True)
def V(p): return f"{p.x!r},{p.y!r},{p.z!r}"
def N(f):
    try: return V(f.normalAt(0, 0))
    except Exception: return "0.0,0.0,0.0"
def B(f):
    if type(f.Surface).__name__ != 'Plane': return V(f.CenterOfMass)
    return V(Part.Face(f.OuterWire).CenterOfMass)
for s in sk:
    R(f"sketch.{s.Name}.solve", s.solve())
    R(f"sketch.{s.Name}.fully_constrained", bool(s.FullyConstrained))
    R(f"sketch.{s.Name}.dof", s.DoF)
    R(f"sketch.{s.Name}.frame", "|".join([V(s.Placement.Base), V(s.Placement.Rotation.multVec(App.Vector(1, 0, 0))), V(s.Placement.Rotation.multVec(App.Vector(0, 1, 0)))]))
for d in dm:
    R(f"datum.{d.Name}.frame", "|".join([V(d.Placement.Base), V(d.Placement.Rotation.multVec(App.Vector(1, 0, 0))), V(d.Placement.Rotation.multVec(App.Vector(0, 1, 0)))]))
for o in body.Group:
    if o.TypeId.startswith('PartDesign::') and hasattr(o, 'Shape') and o not in dm:
        bad = [x for x in o.State if x in ("Invalid", "Error", "Touched")]
        R(f"feature.{o.Name}.state", "|".join(bad) or "ok")
        sh = o.Shape
        R(f"feature.{o.Name}.vertices", len(sh.Vertexes))
        R(f"feature.{o.Name}.edges", len(sh.Edges))
        R(f"feature.{o.Name}.faces", len(sh.Faces))
        R(f"feature.{o.Name}.wires", len(sh.Wires))
        R(f"feature.{o.Name}.shells", len(sh.Shells))
        R(f"feature.{o.Name}.solids", len(sh.Solids))
        inv = {}
        for k, v in sh.ElementMap.items():
            inv.setdefault(v, []).append(k)
        for i, f in enumerate(sh.Faces, 1):
            u = f.Surface
            R(f"topo.{o.Name}.Face{i}", "|".join([type(u).__name__, N(f), V(f.CenterOfMass), B(f), repr(f.Area), V(getattr(u, 'Axis', App.Vector())), repr(getattr(u, 'Radius', 0.0)), V(getattr(u, 'Center', getattr(u, 'Position', App.Vector()))), V(f.valueAt(0, 0)), " ".join(inv.get(f"Face{i}", []))]))
        for i, e in enumerate(sh.Edges, 1):
            c = e.Curve
            adj = [j for j, g in enumerate(sh.Faces, 1) if any(g.isSame(a) for a in sh.ancestorsOfType(e, Part.Face))]
            R(f"topo.{o.Name}.Edge{i}", "|".join([type(c).__name__, V(e.Vertexes[0].Point), V(e.Vertexes[-1].Point), V(getattr(c, 'Center', App.Vector())), V(getattr(c, 'Axis', App.Vector())), repr(getattr(c, 'Radius', 0.0)), " ".join(f"Face{j}" for j in adj), " ".join(inv.get(f"Edge{i}", []))]))
        for i, x in enumerate(sh.Vertexes, 1):
            R(f"topo.{o.Name}.Vertex{i}", V(x.Point))
v = App.Version()
R("kernel.version", f"{v[0]}.{v[1]}.{v[2]}")
shp = body.Shape
R("body.valid", shp.isValid())
R("body.solids", len(shp.Solids))
R("body.volume", round(shp.Volume, 4))
bb = shp.BoundBox
R("body.bbox", f"{bb.XLength:.4f},{bb.YLength:.4f},{bb.ZLength:.4f}")
R("body.bounds", f"{bb.XMin:.4f},{bb.YMin:.4f},{bb.ZMin:.4f},{bb.XMax:.4f},{bb.YMax:.4f},{bb.ZMax:.4f}")
for k, x in pg + gr + vw + dd:
    bad = [s for s in x.State if s in ("Invalid", "Error", "Touched")]
    R(f"drawing.{k}.state", "|".join(bad) or "ok")
for k, g in gr:
    R(f"view.{k}.at", f"{float(g.X):.4f},{float(g.Y):.4f}")
for k, v in vw:
    R(f"view.{k}.centre", V(v.getGeometricCenter()))
    R(f"view.{k}.at", f"{float(v.X):.4f},{float(v.Y):.4f}")
    i = 0
    while True:
        try: e = v.getEdgeByIndex(i)
        except Exception: break
        c = e.Curve
        R(f"view.{k}.Edge{i}", "|".join([type(c).__name__, V(e.Vertexes[0].Point), V(e.Vertexes[-1].Point), V(getattr(c, 'Center', App.Vector())), repr(getattr(c, 'Radius', 0.0))]))
        i += 1
    i = 0
    while True:
        try: x = v.getVertexByIndex(i)
        except Exception: break
        R(f"view.{k}.Vertex{i}", V(x.Point))
        i += 1
for k, m in dd:
    R(f"dim.{k}.value", repr(m.getRawValue()))
    R(f"dim.{k}.text", m.getText())
    R(f"dim.{k}.label", f"{float(m.X):.4f},{float(m.Y):.4f}")
"#,
    );
    writeln!(w, "doc.saveAs({fcstd:?})").unwrap();
    writeln!(w, "Import.export([body], {step:?})").unwrap();
    // a page as DXF is written headless, by TechDraw's own App code (Appendix A)
    let out = Path::new(fcstd).parent().unwrap_or_else(|| Path::new("."));
    for e in b
        .drawing
        .exports
        .iter()
        .filter(|e| e.kind == ExportKind::Dxf)
    {
        let to = out.join(&e.path);
        writeln!(
            w,
            "TechDraw.writeDXFPage(doc.getObject('{}'), {:?})",
            e.page,
            to.to_string_lossy()
        )
        .unwrap();
    }
    // a solid is written headless: STEP and STL from its feature's shape,
    // the document as it was saved
    for e in &b.drawing.solid_exports {
        let to = out.join(&e.path);
        let to = to.to_string_lossy();
        match e.kind {
            SolidFormat::Step => {
                writeln!(w, "Import.export([doc.getObject('{}')], {to:?})", e.object).unwrap()
            }
            SolidFormat::Stl => {
                writeln!(w, "Mesh.export([doc.getObject('{}')], {to:?})", e.object).unwrap()
            }
            SolidFormat::Fcstd => writeln!(w, "doc.saveCopy({to:?})").unwrap(),
        }
    }
    writeln!(w, "R('done', True)").unwrap();
    s
}

/// The assembly's script (T3.1 step 3): write each placeholder's document,
/// open each part's document (as its own build saved it), make the assembly's
/// document and save it first (a link to another document is made from a
/// saved one, FreeCAD 1.1.4), then one link per instance with its placement;
/// report each link's state, the box its shape fills and its volume, and how
/// many links there are; save. `out` is the build's output directory,
/// absolute; documents are named relative to it.
pub(crate) fn assembly_to_python(a: &Assembly, out: &Path, fcstd: &str) -> String {
    let mut s = String::new();
    let w = &mut s;
    let at = |doc: &str| out.join(doc).to_string_lossy().into_owned();
    writeln!(w, "import FreeCAD as App, Part").unwrap();
    writeln!(w, "V = App.Vector").unwrap();
    for (k, p) in a.placeholders.iter().enumerate() {
        writeln!(w, "ph{k} = App.newDocument('ph{k}')").unwrap();
        match p.shape {
            PlaceholderShape::Box { x, y, z } => {
                writeln!(w, "e = ph{k}.addObject('Part::Box', '{}')", p.object).unwrap();
                writeln!(w, "e.Length = {x:?}").unwrap();
                writeln!(w, "e.Width = {y:?}").unwrap();
                writeln!(w, "e.Height = {z:?}").unwrap();
            }
            PlaceholderShape::Cylinder { radius, height } => {
                writeln!(w, "e = ph{k}.addObject('Part::Cylinder', '{}')", p.object).unwrap();
                writeln!(w, "e.Radius = {radius:?}").unwrap();
                writeln!(w, "e.Height = {height:?}").unwrap();
            }
        }
        writeln!(w, "ph{k}.recompute()").unwrap();
        writeln!(w, "ph{k}.saveAs({:?})", at(&p.document)).unwrap();
    }
    for (k, p) in a.parts.iter().enumerate() {
        writeln!(w, "pd{k} = App.openDocument({:?})", at(&p.document)).unwrap();
    }
    writeln!(w, "doc = App.newDocument('rt')").unwrap();
    writeln!(w, "doc.saveAs({fcstd:?})").unwrap();
    for l in &a.links {
        writeln!(w, "l = doc.addObject('App::Link', '{}')", l.name).unwrap();
        match l.target {
            LinkTarget::Part(k) => {
                writeln!(w, "l.LinkedObject = pd{k}.getObject('{}')", a.parts[k].body).unwrap()
            }
            LinkTarget::Placeholder(k) => writeln!(
                w,
                "l.LinkedObject = ph{k}.getObject('{}')",
                a.placeholders[k].object
            )
            .unwrap(),
            LinkTarget::Empty => {}
        }
        let [x, y, z] = l.at;
        let [i, j, k] = l.axis;
        writeln!(
            w,
            "l.Placement = App.Placement(V({x:?}, {y:?}, {z:?}), App.Rotation(V({i:?}, {j:?}, {k:?}), {:?}))",
            l.angle
        )
        .unwrap();
    }
    writeln!(w, "doc.recompute()").unwrap();
    // the report: one RESULT line per fact, read back on the Rust side
    w.push_str(
        r#"def R(k, v): print(f"RESULT {k}={v}", flush=True)
def B(s):
    b = s.BoundBox
    return f"{b.XMin:.4f},{b.YMin:.4f},{b.ZMin:.4f},{b.XMax:.4f},{b.YMax:.4f},{b.ZMax:.4f}"
def S(o): return "|".join([x for x in o.State if x in ("Invalid", "Error", "Touched")]) or "ok"
"#,
    );
    writeln!(
        w,
        "R('assembly.links', len([o for o in doc.Objects if o.TypeId == 'App::Link']))"
    )
    .unwrap();
    for l in &a.links {
        writeln!(w, "R('link.{0}.state', S(doc.getObject('{0}')))", l.name).unwrap();
        if l.target != LinkTarget::Empty {
            writeln!(w, "s = Part.getShape(doc.getObject('{}'))", l.name).unwrap();
            writeln!(w, "R('link.{}.bbox', B(s))", l.name).unwrap();
            writeln!(w, "R('link.{}.volume', round(s.Volume, 4))", l.name).unwrap();
        }
    }
    // interference: the volume two placed shapes have in common, a pair at
    // a time, each pair named here (the board does not predict it)
    let shaped: Vec<&Link> = a
        .links
        .iter()
        .filter(|l| l.target != LinkTarget::Empty)
        .collect();
    for (k, x) in shaped.iter().enumerate() {
        for y in &shaped[k + 1..] {
            writeln!(
                w,
                "R('common.{0}.{1}', round(Part.getShape(doc.getObject('{0}')).common(Part.getShape(doc.getObject('{1}'))).Volume, 4))",
                x.name, y.name
            )
            .unwrap();
        }
    }
    writeln!(w, "v = App.Version()").unwrap();
    writeln!(w, "R('kernel.version', f\"{{v[0]}}.{{v[1]}}.{{v[2]}}\")").unwrap();
    writeln!(w, "doc.save()").unwrap();
    writeln!(w, "R('done', True)").unwrap();
    s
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
    writeln!(w, "    QtWidgets.QApplication.processEvents()").unwrap();
    writeln!(w, "    QtCore.QThread.msleep({pause_ms})").unwrap();
    writeln!(w, "    QtCore.QThreadPool.globalInstance().waitForDone()").unwrap();
    writeln!(w, "    QtWidgets.QApplication.processEvents()").unwrap();
    writeln!(w, "    doc.recompute()").unwrap();
    writeln!(w, "    QtCore.QThreadPool.globalInstance().waitForDone()").unwrap();
    writeln!(w, "    QtWidgets.QApplication.processEvents()").unwrap();
}

/// What a settled page has, read for the renderer to judge: per view, how
/// many visible edges it has drawn (`settled.view.<label>`), per dimension
/// the value it shows (`settled.dim.<label>`). Reads, one per object named.
pub(crate) fn settled_report(w: &mut String, views: &[String], dims: &[String]) {
    for v in views {
        writeln!(
            w,
            "    R('settled.view.{v}', len(doc.getObjectsByLabel('{v}')[0].getVisibleEdges()))"
        )
        .unwrap();
    }
    for d in dims {
        writeln!(
            w,
            "    R('settled.dim.{d}', repr(doc.getObjectsByLabel('{d}')[0].getRawValue()))"
        )
        .unwrap();
    }
}

/// The script the GUI renderer runs: open the document the headless run
/// saved, open each page's view so the GUI draws it, and write it out as SVG or
/// PDF by the page view's own export (`MDIViewPage::saveSVG`, the printer);
/// then report and quit. Transport, as the headless script is: the one guard
/// is that the GUI quits whatever happens, so a failed render cannot hang it.
pub(crate) fn render_to_python(
    b: &Body,
    fcstd: &str,
    result: &str,
    out: &Path,
    pause_ms: u32,
) -> String {
    let mut s = String::new();
    let w = &mut s;
    writeln!(
        w,
        "import FreeCAD as App, FreeCADGui as Gui, TechDrawGui, os"
    )
    .unwrap();
    writeln!(w, "from PySide import QtWidgets, QtCore").unwrap();
    writeln!(w, "out = open({result:?}, 'w')").unwrap();
    writeln!(
        w,
        "def R(k, v): out.write(f\"RESULT {{k}}={{v}}\\n\"); out.flush()"
    )
    .unwrap();
    writeln!(w, "try:").unwrap();
    writeln!(w, "    doc = App.openDocument({fcstd:?})").unwrap();
    writeln!(w, "    doc.recompute()").unwrap();
    for e in &b.drawing.exports {
        let call = match e.kind {
            ExportKind::Svg => "exportPageAsSvg",
            ExportKind::Pdf => "exportPageAsPdf",
            ExportKind::Dxf => continue,
        };
        let to = out.join(&e.path);
        writeln!(w, "    p = doc.getObject('{}')", e.page).unwrap();
        writeln!(w, "    p.ViewObject.doubleClicked()").unwrap();
        settle(w, pause_ms);
        let (views, dims) = on_page(b, &e.page);
        settled_report(w, &views, &dims);
        writeln!(w, "    TechDrawGui.{call}(p, {:?})", to.to_string_lossy()).unwrap();
    }
    writeln!(w, "    R('render.mode', 'gui')").unwrap();
    writeln!(w, "    R('done', True)").unwrap();
    writeln!(w, "finally:").unwrap();
    writeln!(w, "    out.close()").unwrap();
    writeln!(w, "    os._exit(0)").unwrap();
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
                Link {
                    name: "cover_1".to_owned(),
                    instance: "cover-1".to_owned(),
                    target: LinkTarget::Empty,
                    at: [0.0; 3],
                    axis: [0.0, 0.0, 1.0],
                    angle: 0.0,
                },
            ],
        }
    }

    /// Law 3 for an assembly: objects, properties and numbers the board
    /// gave; the document saved before the links to other documents are made
    /// (FreeCAD 1.1.4 refuses a link from an unsaved one); the report reads.
    #[test]
    fn the_assemblys_script_is_links_and_their_placements_and_no_logic() {
        let py = assembly_to_python(&assembly(), Path::new("/out"), "/out/Assembly.FCStd");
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
            "l = doc.addObject('App::Link', 'cover_1')",
        ] {
            assert!(py.lines().any(|l| l == line), "no {line:?} in:\n{py}");
        }
        let saved = py.find("doc.saveAs(").expect("saved");
        let linked = py.find("App::Link").expect("linked");
        assert!(saved < linked, "the document is saved before it links");
        // a link to nothing is made, placed, and its shape is not asked for
        assert!(!py.contains("R('link.cover_1.bbox'"));
        assert!(py.contains("R('link.cover_1.state'"));
        assert!(py.contains("R('link.spindle_1.volume'"));
        // interference, a pair at a time, of the links with a shape
        assert!(py.contains("R('common.housing_1.spindle_1', round(Part.getShape(doc.getObject('housing_1')).common(Part.getShape(doc.getObject('spindle_1'))).Volume, 4))"));
        assert_eq!(py.matches("R('common.").count(), 1);
    }
}
