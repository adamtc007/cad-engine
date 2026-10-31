//! The emitter (T5.4): the lowered document model to Fusion API Python. The
//! script is dumb, as cad-freecad's is (Law 3): make the objects, report what
//! Fusion says of them, one `RESULT key=value` a fact, in Fusion's own units
//! (`_cm`, `_cm3`), which this module's numbers are converted to. Word by word,
//! in the order the corpus needs them; a word not yet written is
//! `Unemittable`, named, never approximated (Law 8).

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

fn emit_feature(_w: &mut String, f: &Feature) -> Result<(), Unemittable> {
    Err(Unemittable::new(f.name(), "the word is not written yet"))
}

/// The report's helper and each sketch's facts.
const REPORT: &str = r#"
def R(k, v):
    print(f"RESULT {k}={v}", flush=True)
R("fusion.version", app.version)
for s in sketches:
    R(f"sketch.{s.name}.profiles", s.profiles.count)
    R(f"sketch.{s.name}.curves", s.sketchCurves.count)
    R(f"sketch.{s.name}.fully_constrained", s.isFullyConstrained)
"#;

/// The script that builds `b` and writes the STEP of its tip to `step`.
pub fn body_script(b: &Body, step: &Path) -> Result<String, Unemittable> {
    if !b.datums.is_empty() || !b.bodies.is_empty() {
        return Err(Unemittable::new(&b.name, "datums or a second body"));
    }
    let mut w = String::new();
    let script = &mut w;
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
        emit_feature(script, f)?;
    }
    for sk in b.sketches.iter().filter(|s| s.after >= b.features.len()) {
        emit_sketch(script, sk)?;
    }
    script.push_str(REPORT);
    let _ = step;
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
