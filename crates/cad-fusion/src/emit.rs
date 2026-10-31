//! The emitter (T5.4): the lowered document model to Fusion API Python. The
//! script is dumb, as cad-freecad's is (Law 3): make the objects, report what
//! Fusion says of them, one `RESULT key=value` a fact, under the keys the
//! `Kernel` trait's contract names, in its millimetres; this module's numbers
//! are converted to Fusion's centimetres on the way in. Word by word,
//! in the order the corpus needs them; a word not yet written is
//! `Unemittable`, named, never approximated (Law 8).

use cad_lower::api::kernel::NOT_EMITTED;
use cad_lower::api::part::{Body, Cons, Feature, Geom, Mm, Placement, Pos, Sketch};
use std::fmt::Write;
use std::path::Path;

/// What the emitter cannot yet write, by the object it stopped at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unemittable {
    object: String,
    why: String,
}

impl Unemittable {
    fn new(object: &str, why: impl Into<String>) -> Unemittable {
        Unemittable {
            object: object.to_owned(),
            why: why.into(),
        }
    }

    /// The sketch, feature or body's object name.
    pub fn object(&self) -> &str {
        &self.object
    }
}

impl std::fmt::Display for Unemittable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is not emitted: {}", self.object, self.why)
    }
}

impl std::error::Error for Unemittable {}

/// The code of a sheet Fusion does not draw (T5 rulings on cad-core-034-R3,
/// ruling 2): a warning of the `W` class, counted per sheet.
pub const SHEET_NOT_EMITTED: &str = "W0007";

/// A sheet of the body's drawing that the build on Fusion does not make: the
/// solid is built and this is reported, neither refused nor silent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetNotEmitted {
    sheet: String,
}

impl SheetNotEmitted {
    /// The sheet's name.
    pub fn sheet(&self) -> &str {
        &self.sheet
    }
}

impl std::fmt::Display for SheetNotEmitted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{SHEET_NOT_EMITTED} {}: drawing not emitted (fusion: no drawing office)",
            self.sheet
        )
    }
}

/// One fact for each sheet of `b`'s drawing.
pub fn sheets_not_emitted(b: &Body) -> Vec<SheetNotEmitted> {
    b.drawing
        .pages
        .iter()
        .map(|p| SheetNotEmitted {
            sheet: p.name.clone(),
        })
        .collect()
}

/// Append one line to a script: `emitln!(w, "x = {}", 1)`.
macro_rules! emitln {
    ($w:expr, $($arg:tt)*) => {
        push_line($w, format_args!($($arg)*))
    };
}

/// Append one formatted line to a script held in a `String`.
#[expect(
    clippy::expect_used,
    reason = "AGENTS rule 7: a justified library expect, its invariant in the message"
)]
fn push_line(w: &mut String, line: std::fmt::Arguments<'_>) {
    w.write_fmt(line).expect(
        "writing to a String never fails: its fmt::Write only grows the string, and every \
         argument here is a number or a str (the emit tests write every line)",
    );
    w.push('\n');
}

/// Millimetres, the model's, in centimetres, Fusion API's.
fn cm(mm: f64) -> f64 {
    mm / 10.0
}

/// A point of the sketch's plane, in centimetres.
fn point(p: (f64, f64)) -> String {
    format!("P({:?}, {:?}, 0.0)", cm(p.0), cm(p.1))
}

/// A Python string.
fn quoted(text: &str) -> String {
    serde_json::Value::String(text.to_owned()).to_string()
}

/// The sketch point `pos` of geometry `g`.
fn sketch_point(g: usize, pos: Pos) -> String {
    let point = match pos {
        Pos::Start => "startSketchPoint",
        Pos::End => "endSketchPoint",
        Pos::Centre => "centerSketchPoint",
    };
    format!("g[{g}].{point}")
}

/// A distance dimension along the sketch's x or y, its value `v` set.
fn distance(w: &mut String, from: &str, to: &str, orientation: &str, v: Mm) {
    emitln!(
        w,
        "s.sketchDimensions.addDistanceDimension({from}, {to}, adsk.fusion.DimensionOrientations.{orientation}, P(0.0, 0.0, 0.0)).parameter.value = {:?}",
        cm(v.0.abs())
    );
}

fn emit_constraint(w: &mut String, sketch: &str, c: &Cons) -> Result<(), Unemittable> {
    const HORIZONTAL: &str = "HorizontalDimensionOrientation";
    const VERTICAL: &str = "VerticalDimensionOrientation";
    match c {
        Cons::Coincident(g1, p1, g2, p2) => emitln!(
            w,
            "s.geometricConstraints.addCoincident({}, {})",
            sketch_point(*g1, *p1),
            sketch_point(*g2, *p2)
        ),
        Cons::Horizontal(g) => emitln!(w, "s.geometricConstraints.addHorizontal(g[{g}])"),
        Cons::Vertical(g) => emitln!(w, "s.geometricConstraints.addVertical(g[{g}])"),
        Cons::AtOrigin(g, p) => emitln!(
            w,
            "s.geometricConstraints.addCoincident({}, s.originPoint)",
            sketch_point(*g, *p)
        ),
        Cons::LengthX(g, v) => distance(
            w,
            &format!("g[{g}].startSketchPoint"),
            &format!("g[{g}].endSketchPoint"),
            HORIZONTAL,
            *v,
        ),
        Cons::LengthY(g, v) => distance(
            w,
            &format!("g[{g}].startSketchPoint"),
            &format!("g[{g}].endSketchPoint"),
            VERTICAL,
            *v,
        ),
        Cons::OffsetX(g, p, v) => {
            distance(w, "s.originPoint", &sketch_point(*g, *p), HORIZONTAL, *v);
        }
        Cons::OffsetY(g, p, v) => {
            distance(w, "s.originPoint", &sketch_point(*g, *p), VERTICAL, *v);
        }
        Cons::Diameter(g, v) => emitln!(
            w,
            "s.sketchDimensions.addDiameterDimension(g[{g}], P(0.0, 0.0, 0.0)).parameter.value = {:?}",
            cm(v.0)
        ),
        Cons::OnAxisX(..) | Cons::OnAxisY(..) | Cons::Radius(..) => {
            return Err(Unemittable::new(sketch, format!("the constraint {c:?}")));
        }
    }
    Ok(())
}

/// The plane a frame lies on: the XY plane, or one parallel to it lifted by
/// a construction plane. A frame turned off XY is not emitted yet.
fn emit_plane(w: &mut String, sketch: &str, f: &Placement) -> Result<(), Unemittable> {
    let flat = f.x == [1.0, 0.0, 0.0] && f.y == [0.0, 1.0, 0.0] && f.z == [0.0, 0.0, 1.0];
    let [ox, oy, oz] = f.origin;
    if !flat || ox != 0.0 || oy != 0.0 {
        return Err(Unemittable::new(sketch, format!("the frame {f:?}")));
    }
    if oz == 0.0 {
        emitln!(w, "plane = root.xYConstructionPlane");
    } else {
        emitln!(w, "i = root.constructionPlanes.createInput()");
        emitln!(
            w,
            "i.setByOffset(root.xYConstructionPlane, V({:?}))",
            cm(oz)
        );
        emitln!(w, "plane = root.constructionPlanes.add(i)");
    }
    Ok(())
}

fn emit_sketch(w: &mut String, sk: &Sketch) -> Result<(), Unemittable> {
    emit_plane(w, &sk.name, &sk.frame)?;
    emitln!(w, "s = root.sketches.add(plane)");
    emitln!(w, "s.name = {}", quoted(&sk.name));
    emitln!(w, "g = []");
    for geom in &sk.geom {
        match geom {
            Geom::Line { a, b } => emitln!(
                w,
                "g.append(s.sketchCurves.sketchLines.addByTwoPoints({}, {}))",
                point(*a),
                point(*b)
            ),
            Geom::Circle { c, r } => emitln!(
                w,
                "g.append(s.sketchCurves.sketchCircles.addByCenterRadius({}, {:?}))",
                point(*c),
                cm(r.0)
            ),
            Geom::Arc { .. } => return Err(Unemittable::new(&sk.name, "an arc")),
        }
    }
    for c in &sk.cons {
        emit_constraint(w, &sk.name, c)?;
    }
    emitln!(w, "sketches.append(s)");
    Ok(())
}

/// The one profile a feature takes: a sketch of several loops splits into
/// several in Fusion, and which of them a word means is not written yet.
fn single_loop(f: &Feature, sk: &Sketch) -> Result<(), Unemittable> {
    let circles = sk
        .geom
        .iter()
        .filter(|g| matches!(g, Geom::Circle { .. }))
        .count();
    if circles == 0 || (circles == 1 && sk.geom.len() == 1) {
        Ok(())
    } else {
        Err(Unemittable::new(f.name(), "a sketch of several loops"))
    }
}

fn emit_feature(w: &mut String, b: &Body, f: &Feature) -> Result<(), Unemittable> {
    let sketch_of = |k: usize| {
        b.sketches
            .get(k)
            .ok_or_else(|| Unemittable::new(f.name(), format!("no sketch {k}")))
    };
    match f {
        Feature::Pad {
            name,
            sketch,
            length,
        } => {
            single_loop(f, sketch_of(*sketch)?)?;
            // a pad onto a body already there is not measured yet
            if b.features.first().is_none_or(|first| first.name() != name) {
                return Err(Unemittable::new(name, "a pad onto a body"));
            }
            emitln!(
                w,
                "i = root.features.extrudeFeatures.createInput(sketches[{sketch}].profiles.item(0), adsk.fusion.FeatureOperations.NewBodyFeatureOperation)"
            );
            emitln!(w, "i.setDistanceExtent(False, V({:?}))", cm(length.0));
            emitln!(w, "f = root.features.extrudeFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
        }
        Feature::PocketThrough { name, sketch } => {
            single_loop(f, sketch_of(*sketch)?)?;
            emitln!(
                w,
                "i = root.features.extrudeFeatures.createInput(sketches[{sketch}].profiles.item(0), adsk.fusion.FeatureOperations.CutFeatureOperation)"
            );
            // into the solid: against the sketch's normal, as a pocket is
            emitln!(
                w,
                "i.setAllExtent(adsk.fusion.ExtentDirections.NegativeExtentDirection)"
            );
            emitln!(w, "f = root.features.extrudeFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
        }
        Feature::PocketBlind {
            name,
            sketch,
            depth,
        } => {
            single_loop(f, sketch_of(*sketch)?)?;
            emitln!(
                w,
                "i = root.features.extrudeFeatures.createInput(sketches[{sketch}].profiles.item(0), adsk.fusion.FeatureOperations.CutFeatureOperation)"
            );
            emitln!(
                w,
                "i.setOneSideExtent(adsk.fusion.DistanceExtentDefinition.create(V({:?})), adsk.fusion.ExtentDirections.NegativeExtentDirection)",
                cm(depth.0)
            );
            emitln!(w, "f = root.features.extrudeFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
        }
        Feature::Fillet { .. }
        | Feature::Chamfer { .. }
        | Feature::LinearPattern { .. }
        | Feature::PolarPattern { .. }
        | Feature::Revolution { .. }
        | Feature::Groove { .. }
        | Feature::GridPattern { .. }
        | Feature::Import { .. } => Err(Unemittable::new(f.name(), "the word is not written yet")),
    }
}

/// The report, under the keys the `Kernel` trait's contract names, and beside
/// them what Fusion alone says. `solve` is 0 because the script got here: Fusion
/// gives no solver code, and raises on a constraint it refuses. It gives no
/// degrees of freedom, so `dof` is not printed. `valid` is the board's reads of
/// the body (T5 rulings on cad-core-034-R2, ruling 1), never `isValid`, which
/// is the reference's liveness at most and named so.
const REPORT: &str = r#"
def R(k, v):
    print(f"RESULT {k}={v}", flush=True)
def MM(p):
    return f"{p.x * 10.0!r},{p.y * 10.0!r},{p.z * 10.0!r}"
def D(v):
    return f"{v.x!r},{v.y!r},{v.z!r}"
R("kernel.version", app.version)
for s in sketches:
    R(f"sketch.{s.name}.solve", 0)
    R(f"sketch.{s.name}.fully_constrained", s.isFullyConstrained)
    R(f"sketch.{s.name}.frame", "|".join([MM(s.origin), D(s.xDirection), D(s.yDirection)]))
    R(f"sketch.{s.name}.profiles", s.profiles.count)
    R(f"sketch.{s.name}.curves", s.sketchCurves.count)
def counts(key, b):
    R(f"{key}.reference_live", b.isValid)
    R(f"{key}.isSolid", b.isSolid)
    R(f"{key}.shells_closed", all(s.isClosed for s in b.shells))
    R(f"{key}.valid", b.isSolid and all(s.isClosed for s in b.shells))
    R(f"{key}.solids", b.lumps.count)
def faces(key, b):
    R(f"{key}.vertices", b.vertices.count)
    R(f"{key}.edges", b.edges.count)
    R(f"{key}.faces", b.faces.count)
    R(f"{key}.wires", sum(f.loops.count for f in b.faces))
    R(f"{key}.shells", b.shells.count)
for name, f in ops:
    design.timeline.markerPosition = f.timelineObject.index + 1
    R(f"feature.{name}.bodies", root.bRepBodies.count)
    R(f"feature.{name}.health", int(f.healthState))
    R(f"feature.{name}.message", f.errorOrWarningMessage)
    if root.bRepBodies.count:
        R(f"feature.{name}.volume", round(root.bRepBodies.item(0).volume * 1000.0, 4))
    R(f"feature.{name}.state", "ok" if int(f.healthState) == 0 else f"health {int(f.healthState)}: {f.errorOrWarningMessage}")
    if root.bRepBodies.count:
        counts(f"feature.{name}", root.bRepBodies.item(0))
        faces(f"feature.{name}", root.bRepBodies.item(0))
        o = design.exportManager.createSTEPExportOptions(f"{OUT}/{name}.step", root)
        R(f"feature.{name}.step_written", design.exportManager.execute(o))
design.timeline.moveToEnd()
R("body.count", root.bRepBodies.count)
def body_facts(b):
    counts("body", b)
    faces("body", b)
    R("body.volume", round(b.volume * 1000.0, 4))
    pp = b.physicalProperties
    c = pp.centerOfMass
    R("body.coms", f"{b.volume * 1000.0:.6f}:{c.x * 10.0:.6f},{c.y * 10.0:.6f},{c.z * 10.0:.6f}")
    bb = b.boundingBox
    lo, hi = bb.minPoint, bb.maxPoint
    R("body.bbox", f"{(hi.x - lo.x) * 10.0:.4f},{(hi.y - lo.y) * 10.0:.4f},{(hi.z - lo.z) * 10.0:.4f}")
    R("body.bounds", f"{lo.x * 10.0:.4f},{lo.y * 10.0:.4f},{lo.z * 10.0:.4f},{hi.x * 10.0:.4f},{hi.y * 10.0:.4f},{hi.z * 10.0:.4f}")
"#;

/// The script that builds `b` and writes into `out` a STEP of each feature's
/// step, `<feature>.step`, and of its tip, `<body>.step`.
pub fn body_script(b: &Body, out: &Path) -> Result<String, Unemittable> {
    if !b.datums.is_empty() || !b.bodies.is_empty() {
        return Err(Unemittable::new(&b.name, "datums or a second body"));
    }
    let mut w = String::new();
    let script = &mut w;
    emitln!(script, "OUT = {}", quoted(&out.to_string_lossy()));
    emitln!(script, "P = adsk.core.Point3D.create");
    emitln!(script, "V = adsk.core.ValueInput.createByReal");
    emitln!(
        script,
        "design.designType = adsk.fusion.DesignTypes.ParametricDesignType"
    );
    emitln!(script, "sketches = []");
    emitln!(script, "ops = []");
    for (k, f) in b.features.iter().enumerate() {
        for sk in b.sketches.iter().filter(|s| s.after == k) {
            emit_sketch(script, sk)?;
        }
        emit_feature(script, b, f)?;
    }
    for sk in b.sketches.iter().filter(|s| s.after >= b.features.len()) {
        emit_sketch(script, sk)?;
    }
    script.push_str(REPORT);
    // the drawing's objects as the loop asks after them: none emitted (W0007)
    let d = &b.drawing;
    let drawn = d
        .pages
        .iter()
        .map(|p| &p.name)
        .chain(d.groups.iter().map(|g| &g.name))
        .chain(d.views.iter().map(|v| &v.name))
        .chain(d.dims.iter().map(|m| &m.name))
        .chain(d.marks.iter().map(|m| &m.name));
    for name in drawn {
        emitln!(
            script,
            "R({}, {})",
            quoted(&format!("drawing.{name}.state")),
            quoted(NOT_EMITTED)
        );
    }
    if !b.features.is_empty() {
        emitln!(script, "root.bRepBodies.item(0).name = {}", quoted(&b.name));
        emitln!(script, "body_facts(root.bRepBodies.item(0))");
        // the STEP of the tip, and of each step above
        emitln!(
            script,
            "o = design.exportManager.createSTEPExportOptions(f\"{{OUT}}/{}.step\", root)",
            b.name
        );
        emitln!(
            script,
            "R(\"step.written\", design.exportManager.execute(o))"
        );
    }
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_is_centimetres_and_a_frame_off_xy_is_refused() {
        assert_eq!(point((40.0, 25.0)), "P(4.0, 2.5, 0.0)");
        let mut w = String::new();
        let f = Placement {
            origin: [0.0, 0.0, 10.0],
            x: [0.0, 1.0, 0.0],
            y: [0.0, 0.0, 1.0],
            z: [1.0, 0.0, 0.0],
        };
        assert_eq!(
            emit_plane(&mut w, "turned", &f).unwrap_err().object(),
            "turned"
        );
        emit_plane(&mut w, "lifted", &Placement::xy(Mm(10.0))).unwrap();
        assert!(w.contains("V(1.0)"), "{w}");
    }
}
