//! The emitter (T5.4): the lowered document model to Fusion API Python. The
//! script is dumb, as cad-freecad's is (Law 3): make the objects, report what
//! Fusion says of them, one `RESULT key=value` a fact, under the keys the
//! `Kernel` trait's contract names, in its millimetres; this module's numbers
//! are converted to Fusion's centimetres on the way in. Word by word,
//! in the order the corpus needs them; a word not yet written is
//! `Unemittable`, named, never approximated (Law 8).

use cad_document::api::kernel::NOT_EMITTED;
use cad_document::api::part::{
    Along, Body, Cons, Datum, DatumShape, Feature, Geom, Mm, Placement, Pos, Row, Sketch,
    SolidFormat,
};
use std::fmt::Write;
use std::path::Path;

/// What the emitter cannot yet write, by the object it stopped at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unemittable {
    object: String,
    why: String,
}

impl Unemittable {
    pub(crate) fn new(object: &str, why: impl Into<String>) -> Unemittable {
        Unemittable {
            object: object.to_owned(),
            why: why.into(),
        }
    }

    /// The sketch, feature or body's object name.
    #[cfg(test)]
    pub(crate) fn object(&self) -> &str {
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
    #[cfg(any(test, feature = "test-fixtures"))]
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

mod assembly;
pub(crate) use assembly::assembly_script;

/// Millimetres, the model's, in centimetres, Fusion API's.
fn cm(mm: f64) -> f64 {
    mm / 10.0
}

/// A point of the sketch's plane, in centimetres.
fn point(p: (f64, f64)) -> String {
    format!("P({:?}, {:?}, 0.0)", cm(p.0), cm(p.1))
}

/// A Python string.
pub(crate) fn quoted(text: &str) -> String {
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
        // a point on the horizontal axis is level with the origin; on the vertical, plumb over it
        Cons::OnAxisX(g, p) => emitln!(
            w,
            "s.geometricConstraints.addHorizontalPoints({}, s.originPoint)",
            sketch_point(*g, *p)
        ),
        Cons::OnAxisY(g, p) => emitln!(
            w,
            "s.geometricConstraints.addVerticalPoints({}, s.originPoint)",
            sketch_point(*g, *p)
        ),
        Cons::Radius(..) => {
            return Err(Unemittable::new(sketch, format!("the constraint {c:?}")));
        }
    }
    Ok(())
}

/// The XY plane, or a frame's seat: a principal plane's normal is +z, +x, +y
/// (measured, Fusion 2706.1.17, cad-core-034-R8), and it is lifted along it.
const PRINCIPAL: [(&str, usize); 3] = [
    ("xYConstructionPlane", 2),
    ("yZConstructionPlane", 0),
    ("xZConstructionPlane", 1),
];

/// A frame is flat where its axes and origin are the XY plane's, lifted.
fn is_flat(f: &Placement) -> bool {
    f.x == [1.0, 0.0, 0.0]
        && f.y == [0.0, 1.0, 0.0]
        && f.z == [0.0, 0.0, 1.0]
        && f.origin[0] == 0.0
        && f.origin[1] == 0.0
}

/// The principal plane a frame's normal lies along, and which way along it.
fn principal(f: &Placement) -> Option<(&'static str, usize, f64)> {
    PRINCIPAL.iter().find_map(|(name, axis)| {
        let along = *f.z.get(*axis)?;
        ((along.abs() - 1.0).abs() < 1e-9).then_some((*name, *axis, along))
    })
}

/// The plane a frame lies on: a principal plane or a construction plane lifted
/// from it. A frame not square to the principal planes is not emitted yet.
fn emit_plane(w: &mut String, sketch: &str, f: &Placement) -> Result<(), Unemittable> {
    let Some((name, axis, _)) = principal(f) else {
        return Err(Unemittable::new(sketch, format!("the frame {f:?}")));
    };
    let lift = f.origin.get(axis).copied().unwrap_or(0.0);
    if lift == 0.0 {
        emitln!(w, "plane = root.{name}");
    } else {
        emitln!(w, "i = root.constructionPlanes.createInput()");
        emitln!(w, "i.setByOffset(root.{name}, V({:?}))", cm(lift));
        emitln!(w, "plane = root.constructionPlanes.add(i)");
    }
    Ok(())
}

/// A datum plane: a construction plane where the board says, with what the
/// report needs to hold it there. A datum line is not written yet.
fn emit_datum(w: &mut String, d: &Datum) -> Result<(), Unemittable> {
    match d.shape {
        DatumShape::Line => Err(Unemittable::new(&d.name, "a datum line")),
        DatumShape::Plane => {
            emit_plane(w, &d.name, &d.placement)?;
            let [o, x, y] = [d.placement.origin, d.placement.x, d.placement.y];
            emitln!(
                w,
                "datums.append(({}, plane, P({:?}, {:?}, {:?}), V3({:?}, {:?}, {:?}), V3({:?}, {:?}, {:?})))",
                quoted(&d.name),
                cm(o[0]),
                cm(o[1]),
                cm(o[2]),
                x[0],
                x[1],
                x[2],
                y[0],
                y[1],
                y[2]
            );
            Ok(())
        }
    }
}

/// A point of the frame, by its own coordinates in mm, in the model's cm.
fn on_frame(f: &Placement, a: f64, b: f64) -> String {
    let at = |i: usize| {
        let (o, x, y) = (
            f.origin.get(i).copied().unwrap_or(0.0),
            f.x.get(i).copied().unwrap_or(0.0),
            f.y.get(i).copied().unwrap_or(0.0),
        );
        cm(o + x * a + y * b)
    };
    format!("P({:?}, {:?}, {:?})", at(0), at(1), at(2))
}

/// A sketch on a frame Fusion's own axes do not match. `Sketch.transform` is
/// not settable in a parametric design, so what is drawn is placed in the
/// model and held there: each circle's centre fixed, its diameter dimensioned.
/// Three fixed points mark the frame, which the report reads back. The word's
/// other constraints are not carried; a line has both its ends fixed and the
/// lines that meet are made coincident.
fn emit_placed(w: &mut String, sk: &Sketch) -> Result<(), Unemittable> {
    emitln!(w, "frames[s.name] = []");
    for (a, b) in [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)] {
        emitln!(
            w,
            "p = s.sketchPoints.add(s.modelToSketchSpace({}))",
            on_frame(&sk.frame, a, b)
        );
        emitln!(w, "p.isFixed = True");
        emitln!(w, "frames[s.name].append(p)");
    }
    for (n, geom) in sk.geom.iter().enumerate() {
        match geom {
            Geom::Circle { c, r } => {
                emitln!(
                    w,
                    "g.append(s.sketchCurves.sketchCircles.addByCenterRadius(s.modelToSketchSpace({}), {:?}))",
                    on_frame(&sk.frame, c.0, c.1),
                    cm(r.0)
                );
                emitln!(w, "g[{n}].centerSketchPoint.isFixed = True");
                // the text stands at the origin, but not on a circle's own centre: a circle
                // centred on the origin is refused there (measured, Fusion 2706.1.17:
                // "Some input argument is invalid"), so it stands off by its radius
                let text = if *c == (0.0, 0.0) {
                    point((r.0, r.0))
                } else {
                    point((0.0, 0.0))
                };
                emitln!(
                    w,
                    "s.sketchDimensions.addDiameterDimension(g[{n}], {text}).parameter.value = {:?}",
                    cm(2.0 * r.0)
                );
            }
            Geom::Line { a, b } => {
                // a line that starts where an earlier one ends takes that end's point, so the
                // two are one; one that ends where an earlier one starts is joined to it below
                // and left to it. Two fixed points made coincident are over-constrained
                // (VCS_SKETCH_OVER_CONSTRAINTS, measured on Fusion 2706.1.17, cad-core-035-R8).
                let from = joined(&sk.cons, n);
                let to = sk.cons.iter().any(|c| {
                    matches!(c, Cons::Coincident(g, Pos::End, h, Pos::Start) if *g == n && *h < n)
                });
                let start = match from {
                    Some(m) => format!("g[{m}].endSketchPoint"),
                    None => format!("s.modelToSketchSpace({})", on_frame(&sk.frame, a.0, a.1)),
                };
                emitln!(
                    w,
                    "g.append(s.sketchCurves.sketchLines.addByTwoPoints({start}, s.modelToSketchSpace({})))",
                    on_frame(&sk.frame, b.0, b.1)
                );
                if from.is_none() {
                    emitln!(w, "g[{n}].startSketchPoint.isFixed = True");
                }
                if !to {
                    emitln!(w, "g[{n}].endSketchPoint.isFixed = True");
                }
            }
            Geom::Arc { .. } => return Err(Unemittable::new(&sk.name, "an arc on a turned frame")),
        }
    }
    // a profile closes where the lines meet; the rest of the word's constraints are
    // not carried, the points being fixed where the board has them
    for c in &sk.cons {
        if matches!(c, Cons::Coincident(g, Pos::End, h, Pos::Start) if h < g) {
            emit_constraint(w, &sk.name, c)?;
        }
    }
    Ok(())
}

/// The earlier line whose end the line `n` starts from, by the word's own constraint.
fn joined(cons: &[Cons], n: usize) -> Option<usize> {
    cons.iter().find_map(|c| match c {
        Cons::Coincident(g, Pos::End, h, Pos::Start) if *h == n && *g < n => Some(*g),
        Cons::Coincident(..)
        | Cons::Horizontal(_)
        | Cons::Vertical(_)
        | Cons::AtOrigin(..)
        | Cons::LengthX(..)
        | Cons::LengthY(..)
        | Cons::OnAxisX(..)
        | Cons::OnAxisY(..)
        | Cons::Radius(..)
        | Cons::Diameter(..)
        | Cons::OffsetX(..)
        | Cons::OffsetY(..) => None,
    })
}

/// How far, in mm, a point is drawn off for each earlier dimension it would
/// repeat.
const NUDGE_MM: f64 = 0.01;

/// The points to draw off, as (geometry, position, dx, dy) in mm: those a
/// distance dimension from the origin fixes at a distance an earlier one in
/// the same direction has, which Fusion refuses as over-constraining
/// (`VCS_SKETCH_OVER_CONSTRAINTS`, measured on Fusion 2706.1.17, cad-core-035-R6:
/// two circles of one y, two shoulders of one radius). Drawn off by a step
/// for each repeat, away from the origin, the dimension's value brings the
/// point to where it belongs.
fn nudges(cons: &[Cons]) -> Vec<(usize, Pos, f64, f64)> {
    let mut seen: Vec<(bool, f64)> = Vec::new();
    let mut out = Vec::new();
    for c in cons {
        let (g, pos, along_x, v) = match c {
            Cons::OffsetX(g, pos, v) => (*g, *pos, true, v.0),
            Cons::OffsetY(g, pos, v) => (*g, *pos, false, v.0),
            Cons::Coincident(..)
            | Cons::Horizontal(_)
            | Cons::Vertical(_)
            | Cons::AtOrigin(..)
            | Cons::LengthX(..)
            | Cons::LengthY(..)
            | Cons::OnAxisX(..)
            | Cons::OnAxisY(..)
            | Cons::Radius(..)
            | Cons::Diameter(..) => continue,
        };
        let repeats = seen
            .iter()
            .filter(|(x, d)| *x == along_x && (d - v.abs()).abs() < 1e-6)
            .count();
        seen.push((along_x, v.abs()));
        if repeats > 0 {
            let by = v.signum() * NUDGE_MM * f64::from(u32::try_from(repeats).unwrap_or(u32::MAX));
            out.push((
                g,
                pos,
                if along_x { by } else { 0.0 },
                if along_x { 0.0 } else { by },
            ));
        }
    }
    out
}

fn emit_sketch(w: &mut String, sk: &Sketch) -> Result<(), Unemittable> {
    emit_plane(w, &sk.name, &sk.frame)?;
    emitln!(w, "s = root.sketches.add(plane)");
    emitln!(w, "s.name = {}", quoted(&sk.name));
    emitln!(w, "g = []");
    // Several circles dimensioned from the origin are refused as over-
    // constrained at the second circle's second dimension (VCS_SKETCH_OVER_CONSTRAINTS,
    // measured on headstock-housing's holding-down, cad-core-034-R8), so they are placed.
    let circles = sk
        .geom
        .iter()
        .filter(|g| matches!(g, Geom::Circle { .. }))
        .count();
    if !is_flat(&sk.frame) || circles > 1 {
        emit_placed(w, sk)?;
        emitln!(w, "sketches.append(s)");
        return Ok(());
    }
    let off = nudges(&sk.cons);
    let shifted = |g: usize, pos: Pos, p: (f64, f64)| {
        let (dx, dy) = off
            .iter()
            .filter(|(n, q, ..)| *n == g && *q == pos)
            .fold((0.0, 0.0), |(x, y), (.., ex, ey)| (x + ex, y + ey));
        (p.0 + dx, p.1 + dy)
    };
    let drawn = |g: usize, pos: Pos, p: (f64, f64)| point(shifted(g, pos, p));
    for (n, geom) in sk.geom.iter().enumerate() {
        match geom {
            Geom::Line { a, b } => emitln!(
                w,
                "g.append(s.sketchCurves.sketchLines.addByTwoPoints({}, {}))",
                drawn(n, Pos::Start, *a),
                drawn(n, Pos::End, *b)
            ),
            Geom::Circle { c, r } => emitln!(
                w,
                "g.append(s.sketchCurves.sketchCircles.addByCenterRadius({}, {:?}))",
                drawn(n, Pos::Centre, *c),
                cm(r.0)
            ),
            // the arc is drawn from its centre and its start, swept as the board has it;
            // its ends are then held to its neighbours' by the sketch's own constraints
            Geom::Arc { c, r, from, to } => {
                let centre = shifted(n, Pos::Centre, *c);
                let start = (centre.0 + r.0 * from.cos(), centre.1 + r.0 * from.sin());
                emitln!(
                    w,
                    "g.append(s.sketchCurves.sketchArcs.addByCenterStartSweep({}, {}, {:?}))",
                    point(centre),
                    point(start),
                    to - from
                );
            }
        }
    }
    for c in &sk.cons {
        // the text stands off the centre of a circle on the origin, and of an arc
        // (measured on Fusion 2706.1.17, cad-core-035-R11: refused at the origin)
        let off_centre = match c {
            Cons::Diameter(g, v) => match sk.geom.get(*g) {
                Some(Geom::Arc { c: at, r, .. }) => Some((v, *at, r.0)),
                Some(Geom::Circle { c: at, r }) if *at == (0.0, 0.0) => Some((v, *at, r.0)),
                Some(Geom::Circle { .. } | Geom::Line { .. }) | None => None,
            }
            .map(|(v, at, r)| (*g, *v, at, r)),
            Cons::Coincident(..)
            | Cons::Horizontal(_)
            | Cons::Vertical(_)
            | Cons::AtOrigin(..)
            | Cons::LengthX(..)
            | Cons::LengthY(..)
            | Cons::OffsetX(..)
            | Cons::OffsetY(..)
            | Cons::OnAxisX(..)
            | Cons::OnAxisY(..)
            | Cons::Radius(..) => None,
        };
        match off_centre {
            Some((g, v, at, r)) => emitln!(
                w,
                "s.sketchDimensions.addDiameterDimension(g[{g}], {}).parameter.value = {:?}",
                point((at.0 + r, at.1 + r)),
                cm(v.0)
            ),
            None => emit_constraint(w, &sk.name, c)?,
        }
    }
    emitln!(w, "sketches.append(s)");
    Ok(())
}

/// The way into the solid: against the frame's normal, as a pocket is, which
/// is against Fusion's sketch normal or along it.
fn into_solid(sk: &Sketch) -> &'static str {
    match principal(&sk.frame) {
        Some((_, _, along)) if along < 0.0 => "PositiveExtentDirection",
        Some(_) | None => "NegativeExtentDirection",
    }
}

/// The Fusion axis a row of a pattern runs along: the sketch's own x or y,
/// where that is a world axis, with the sign its spacing takes to run the way
/// the sketch's axis does. A sketch turned off the world's axes has no such
/// axis here yet.
fn row_axis(f: &Feature, sk: &Sketch, row: &Row) -> Result<(&'static str, f64), Unemittable> {
    let along = match row.along {
        Along::X => sk.frame.x,
        Along::Y => sk.frame.y,
    };
    [("xConstructionAxis", 0), ("yConstructionAxis", 1)]
        .iter()
        .find_map(|(axis, i)| {
            let v = *along.get(*i)?;
            ((v.abs() - 1.0).abs() < 1e-9).then_some((*axis, v.signum()))
        })
        .ok_or_else(|| Unemittable::new(f.name(), "a row of a pattern off the world's x and y"))
}

/// `ax`: the construction axis along a frame's normal through its origin. A
/// parametric design takes no axis from a bare line (measured, Fusion
/// 2706.1.17: `Environment is not supported`), so it is where two planes
/// meet, each offset from a principal plane along its own normal.
fn emit_axis(w: &mut String, feature: &str, f: &Placement) -> Result<(), Unemittable> {
    let Some((_, along, _)) = principal(f) else {
        return Err(Unemittable::new(
            feature,
            format!("an axis along {:?}", f.z),
        ));
    };
    axis_along(w, along, f.origin);
    Ok(())
}

/// `ax`: the construction axis along the world's axis number `along` (x, y, z
/// as 0, 1, 2) through `origin`: the world's own where it lies on it, else the
/// meeting of two planes offset from the other two principal planes.
fn axis_along(w: &mut String, along: usize, origin: [f64; 3]) {
    let named = [
        "xConstructionAxis",
        "yConstructionAxis",
        "zConstructionAxis",
    ];
    let others_at_zero = PRINCIPAL
        .iter()
        .filter(|(_, i)| *i != along)
        .all(|(_, i)| origin.get(*i).copied().unwrap_or(0.0) == 0.0);
    if let (true, Some(axis)) = (others_at_zero, named.get(along)) {
        emitln!(w, "ax = root.{axis}");
        return;
    }
    emitln!(w, "planes = []");
    for (name, i) in PRINCIPAL.iter().filter(|(_, i)| *i != along) {
        let lift = origin.get(*i).copied().unwrap_or(0.0);
        if lift == 0.0 {
            emitln!(w, "planes.append(root.{name})");
        } else {
            emitln!(w, "q = root.constructionPlanes.createInput()");
            emitln!(w, "q.setByOffset(root.{name}, V({:?}))", cm(lift));
            emitln!(w, "planes.append(root.constructionPlanes.add(q))");
        }
    }
    emitln!(w, "ai = root.constructionAxes.createInput()");
    emitln!(w, "ai.setByTwoPlanes(planes[0], planes[1])");
    emitln!(w, "ax = root.constructionAxes.add(ai)");
}

/// A pattern of a feature already made, by the name it was given: the copies
/// of a cut, as a feature of their own at the end of the timeline.
fn emit_pattern(
    w: &mut String,
    b: &Body,
    f: &Feature,
    original: &str,
    direction: usize,
    rows: &[Row],
) -> Result<(), Unemittable> {
    let sk = b
        .sketches
        .get(direction)
        .ok_or_else(|| Unemittable::new(f.name(), format!("no sketch {direction}")))?;
    if !b.features.iter().any(|o| o.name() == original) {
        return Err(Unemittable::new(f.name(), format!("no feature {original}")));
    }
    let [first, rest @ ..] = rows else {
        return Err(Unemittable::new(f.name(), "a pattern of no rows"));
    };
    emitln!(w, "c = adsk.core.ObjectCollection.create()");
    emitln!(w, "c.add(REAL(dict(ops)[{}]))", quoted(original));
    let (axis, sign) = row_axis(f, sk, first)?;
    emitln!(
        w,
        "i = root.features.rectangularPatternFeatures.createInput(c, root.{axis}, V({:?}), V({:?}), adsk.fusion.PatternDistanceType.SpacingPatternDistanceType)",
        f64::from(first.occurrences),
        cm(first.spacing.0) * sign
    );
    match rest {
        [] => {}
        [second] => {
            let (across, reach) = row_axis(f, sk, second)?;
            emitln!(
                w,
                "i.setDirectionTwo(root.{across}, V({:?}), V({:?}))",
                f64::from(second.occurrences),
                cm(second.spacing.0) * reach
            );
        }
        [_, _, ..] => return Err(Unemittable::new(f.name(), "a pattern of three rows")),
    }
    emitln!(w, "f = root.features.rectangularPatternFeatures.add(i)");
    emitln!(w, "f.name = {}", quoted(f.name()));
    emitln!(w, "ops.append(({}, f))", quoted(f.name()));
    Ok(())
}

/// The profiles a feature takes: every one of the sketch, so a sketch that
/// splits into several must mean all of them: a closed outline of lines, or
/// circles clear of each other. Which of nested loops a word means is not
/// written yet.
fn single_loop(f: &Feature, sk: &Sketch) -> Result<(), Unemittable> {
    let circles: Vec<_> = sk
        .geom
        .iter()
        .filter_map(|g| match g {
            Geom::Circle { c, r } => Some((*c, r.0)),
            Geom::Line { .. } | Geom::Arc { .. } => None,
        })
        .collect();
    // each pair apart, or one wholly inside the other (a ring): none crossing
    let clear = circles.iter().enumerate().all(|(i, (a, ra))| {
        circles.iter().skip(i.saturating_add(1)).all(|(b, rb)| {
            let d = (a.0 - b.0).hypot(a.1 - b.1);
            d > ra + rb || d < (ra - rb).abs()
        })
    });
    // arcs make a loop only closed end to start, and one inside every circle
    let arcs: Vec<_> = sk
        .geom
        .iter()
        .enumerate()
        .filter_map(|(n, g)| match g {
            Geom::Arc { c, r, .. } => Some((n, *c, r.0)),
            Geom::Line { .. } | Geom::Circle { .. } => None,
        })
        .collect();
    let closed = arcs.iter().all(|(n, ..)| {
        let held = |pos: Pos| {
            sk.cons.iter().any(|c| {
                matches!(c, Cons::Coincident(g, p, h, q)
                    if (*g == *n && *p == pos && *q != pos && arcs.iter().any(|(m, ..)| m == h))
                    || (*h == *n && *q == pos && *p != pos && arcs.iter().any(|(m, ..)| m == g)))
            })
        };
        held(Pos::Start) && held(Pos::End)
    });
    let inside = arcs.iter().all(|(_, c, r)| {
        circles
            .iter()
            .all(|(o, big)| (c.0 - o.0).hypot(c.1 - o.1) + r < *big)
    });
    let loops = circles.len().saturating_add(arcs.len()) == sk.geom.len();
    let only_circles = circles.len() == sk.geom.len() && clear;
    let ring_of_arcs = loops && closed && inside && clear;
    if (arcs.is_empty() && (circles.is_empty() || only_circles))
        || (!arcs.is_empty() && ring_of_arcs)
    {
        Ok(())
    } else {
        Err(Unemittable::new(f.name(), "a sketch of several loops"))
    }
}

/// A cut names the body it cuts: after a chamfer Fusion finds none for a
/// through-all left to find its own ("No target body found", measured,
/// Fusion 2706.1.17, cad-core-035-R3).
fn participant(w: &mut String) {
    emitln!(w, "i.participantBodies = [root.bRepBodies.item(0)]");
}

/// `c`: the edges a dress-up names, on the body as it stands. They are named on
/// the base's shape, so the base must be the step before; each name is the
/// edge's place in the body's edges, counted from 1 as the report names them.
fn emit_edges(
    w: &mut String,
    b: &Body,
    name: &str,
    base: &str,
    edges: &[String],
) -> Result<(), Unemittable> {
    let tip = b.features.iter().position(|o| o.name() == name);
    let last = tip.and_then(|k| b.features.get(k.checked_sub(1)?));
    if last.is_none_or(|o| o.name() != base) {
        return Err(Unemittable::new(name, "a dress-up of a step not the last"));
    }
    emitln!(w, "c = adsk.core.ObjectCollection.create()");
    for edge in edges {
        let at = edge
            .strip_prefix("Edge")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|n| n.checked_sub(1))
            .ok_or_else(|| Unemittable::new(name, format!("the edge {edge}")))?;
        emitln!(w, "c.add(root.bRepBodies.item(0).edges.item({at}))");
    }
    Ok(())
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
            // the first pad makes the body; a later one joins the body there
            let first = b.features.first().is_some_and(|first| first.name() == name);
            let operation = if first { "NewBody" } else { "Join" };
            emitln!(
                w,
                "i = root.features.extrudeFeatures.createInput(PROFILES(sketches[{sketch}]), adsk.fusion.FeatureOperations.{operation}FeatureOperation)"
            );
            if !first {
                participant(w);
            }
            // along the frame's normal, as a pad is: Fusion's sketch normal is +z, +x, +y,
            // so a frame turned the other way (a bottom, left or front face) pads against it
            match principal(&sketch_of(*sketch)?.frame) {
                Some((_, _, along)) if along < 0.0 => emitln!(
                    w,
                    "i.setOneSideExtent(adsk.fusion.DistanceExtentDefinition.create(V({:?})), adsk.fusion.ExtentDirections.NegativeExtentDirection)",
                    cm(length.0)
                ),
                Some(_) | None => {
                    emitln!(w, "i.setDistanceExtent(False, V({:?}))", cm(length.0));
                }
            }
            emitln!(w, "f = root.features.extrudeFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
        }
        Feature::PocketThrough { name, sketch } => {
            single_loop(f, sketch_of(*sketch)?)?;
            emitln!(
                w,
                "i = root.features.extrudeFeatures.createInput(PROFILES(sketches[{sketch}]), adsk.fusion.FeatureOperations.CutFeatureOperation)"
            );
            participant(w);
            emitln!(
                w,
                "i.setAllExtent(adsk.fusion.ExtentDirections.{})",
                into_solid(sketch_of(*sketch)?)
            );
            // a through cut in air (inside a hole already cut) is refused by Fusion
            // and cuts nothing on OCCT: the step stands as the one before it
            emitln!(w, "f = CUT(i, ops)");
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
                "i = root.features.extrudeFeatures.createInput(PROFILES(sketches[{sketch}]), adsk.fusion.FeatureOperations.CutFeatureOperation)"
            );
            participant(w);
            emitln!(
                w,
                "i.setOneSideExtent(adsk.fusion.DistanceExtentDefinition.create(V({:?})), adsk.fusion.ExtentDirections.{})",
                cm(depth.0),
                into_solid(sketch_of(*sketch)?)
            );
            emitln!(w, "f = CUT(i, ops)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
        }
        Feature::Chamfer {
            name,
            base,
            edges,
            size,
        } => {
            emit_edges(w, b, name, base, edges)?;
            emitln!(w, "i = root.features.chamferFeatures.createInput2()");
            emitln!(
                w,
                "i.chamferEdgeSets.addEqualDistanceChamferEdgeSet(c, V({:?}), False)",
                cm(size.0)
            );
            emitln!(w, "f = root.features.chamferFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            emitln!(w, "dressed.append({})", quoted(name));
            Ok(())
        }
        Feature::Fillet {
            name,
            base,
            edges,
            radius,
        } => {
            emit_edges(w, b, name, base, edges)?;
            emitln!(w, "i = root.features.filletFeatures.createInput()");
            emitln!(
                w,
                "i.addConstantRadiusEdgeSet(c, V({:?}), False)",
                cm(radius.0)
            );
            emitln!(w, "f = root.features.filletFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            emitln!(w, "dressed.append({})", quoted(name));
            Ok(())
        }
        Feature::LinearPattern {
            original,
            direction,
            along,
            spacing,
            occurrences,
            ..
        } => emit_pattern(
            w,
            b,
            f,
            original,
            *direction,
            &[Row {
                along: *along,
                spacing: *spacing,
                occurrences: *occurrences,
            }],
        ),
        Feature::GridPattern {
            original,
            direction,
            rows,
            ..
        } => emit_pattern(w, b, f, original, *direction, rows),
        Feature::PolarPattern {
            name,
            original,
            direction,
            angle,
            occurrences,
        } => {
            let sk = b
                .sketches
                .get(*direction)
                .ok_or_else(|| Unemittable::new(name, format!("no sketch {direction}")))?;
            if !b.features.iter().any(|o| o.name() == original) {
                return Err(Unemittable::new(name, format!("no feature {original}")));
            }
            // equally spaced over a full turn; a part of one is not written yet
            if (*angle - 360.0).abs() > 1e-9 {
                return Err(Unemittable::new(
                    name,
                    format!("a polar pattern over {angle}"),
                ));
            }
            emitln!(w, "c = adsk.core.ObjectCollection.create()");
            emitln!(w, "c.add(REAL(dict(ops)[{}]))", quoted(original));
            emit_axis(w, name, &sk.frame)?;
            emitln!(
                w,
                "i = root.features.circularPatternFeatures.createInput(c, ax)"
            );
            emitln!(w, "i.quantity = V({:?})", f64::from(*occurrences));
            emitln!(
                w,
                "i.totalAngle = adsk.core.ValueInput.createByString(\"360 deg\")"
            );
            emitln!(w, "f = root.features.circularPatternFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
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
            let sk = sketch_of(*sketch)?;
            let groove = matches!(f, Feature::Groove { .. });
            // a turned body is the first of the history; a revolution onto one is not measured
            let first = b.features.first().is_some_and(|first| first.name() == name);
            if groove == first {
                return Err(Unemittable::new(
                    name,
                    if groove {
                        "a groove with no body to cut"
                    } else {
                        "a revolution onto a body"
                    },
                ));
            }
            // about the sketch's own horizontal or vertical axis, which must be a world axis
            let direction = match about {
                Along::X => sk.frame.x,
                Along::Y => sk.frame.y,
            };
            let Some(along) = (0..3).find(|i| {
                direction
                    .get(*i)
                    .is_some_and(|v| (v.abs() - 1.0).abs() < 1e-9)
            }) else {
                return Err(Unemittable::new(
                    name,
                    format!("an axis along {direction:?}"),
                ));
            };
            axis_along(w, along, sk.frame.origin);
            emitln!(
                w,
                "i = root.features.revolveFeatures.createInput(PROFILES(sketches[{sketch}]), ax, adsk.fusion.FeatureOperations.{})",
                if groove {
                    "CutFeatureOperation"
                } else {
                    "NewBodyFeatureOperation"
                }
            );
            if groove {
                participant(w);
            }
            emitln!(
                w,
                "i.setAngleExtent(False, adsk.core.ValueInput.createByString(\"360 deg\"))"
            );
            emitln!(w, "f = root.features.revolveFeatures.add(i)");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
        }
        // a solid read from a file: the file brought in, the solid it names copied into
        // the design's own body and the imported component dropped, so the body is the
        // design's and its facts are read as any other's (measured, Fusion 2706.1.17,
        // cad-core-035-R12: an import arrives as an occurrence, its bodies in children)
        Feature::Import {
            name, path, solid, ..
        } => {
            if b.features.first().is_none_or(|first| first.name() != name) {
                return Err(Unemittable::new(name, "an import onto a body"));
            }
            emitln!(
                w,
                "o = app.importManager.createSTEPImportOptions({})",
                quoted(path)
            );
            emitln!(
                w,
                "top = app.importManager.importToTarget2(o, root).item(0)"
            );
            emitln!(w, "found, todo = [], [top]");
            emitln!(w, "while todo:");
            emitln!(w, "    oc = todo.pop()");
            emitln!(w, "    found += [x for x in oc.component.bRepBodies]");
            // children pushed last first, so the walk reads them in the file's order
            emitln!(
                w,
                "    todo += [oc.childOccurrences.item(k) for k in reversed(range(oc.childOccurrences.count))]"
            );
            emitln!(w, "f = root.features.baseFeatures.add()");
            emitln!(w, "f.name = {}", quoted(name));
            emitln!(w, "f.startEdit()");
            emitln!(
                w,
                "root.bRepBodies.add(adsk.fusion.TemporaryBRepManager.get().copy(found[{}]), f)",
                solid.unwrap_or(0)
            );
            emitln!(w, "f.finishEdit()");
            emitln!(w, "top.deleteMe()");
            emitln!(w, "ops.append(({}, f))", quoted(name));
            Ok(())
        }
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
    print(f"RESULT {globals().get('PFX', '')}{k}={v}", flush=True)
def MM(p):
    return f"{p.x * 10.0!r},{p.y * 10.0!r},{p.z * 10.0!r}"
def D(v):
    return f"{v.x!r},{v.y!r},{v.z!r}"
R("kernel.version", app.version)
for s in sketches:
    R(f"sketch.{s.name}.solve", 0)
    R(f"sketch.{s.name}.fully_constrained", s.isFullyConstrained)
    if s.name in frames:
        o, x, y = [p.worldGeometry for p in frames[s.name]]
        R(f"sketch.{s.name}.frame", "|".join([MM(o), D(o.vectorTo(x)), D(o.vectorTo(y))]))
    else:
        R(f"sketch.{s.name}.frame", "|".join([MM(s.origin), D(s.xDirection), D(s.yDirection)]))
    R(f"sketch.{s.name}.profiles", s.profiles.count)
    R(f"sketch.{s.name}.curves", s.sketchCurves.count)
# a construction plane has no frame of its own: what is read is the plane, so the
# board's origin and axes are reported as they fall on it, and a plane elsewhere
# or turned reads as a frame elsewhere or turned
for name, c, o, x, y in datums:
    pl = c.geometry
    n = pl.normal
    def FLAT(a):
        h = a.dotProduct(n)
        return adsk.core.Vector3D.create(a.x - n.x * h, a.y - n.y * h, a.z - n.z * h)
    off = pl.origin.vectorTo(o).dotProduct(n)
    at = adsk.core.Point3D.create(o.x - n.x * off, o.y - n.y * off, o.z - n.z * off)
    R(f"datum.{name}.frame", "|".join([MM(at), D(FLAT(x)), D(FLAT(y))]))
    R(f"datum.{name}.normal", D(n))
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
def KIND(g):
    t = g.surfaceType
    return {adsk.core.SurfaceTypes.PlaneSurfaceType: "Plane", adsk.core.SurfaceTypes.CylinderSurfaceType: "Cylinder", adsk.core.SurfaceTypes.ConeSurfaceType: "Cone"}.get(t, type(g).__name__)
def OUTLINE(f):
    # the centroid of a face made of the outer loop: a read, as the first substrate's
    if f.geometry.surfaceType != adsk.core.SurfaceTypes.PlaneSurfaceType:
        return f.centroid
    outer = [l for l in f.loops if l.isOuter][0]
    tm = adsk.fusion.TemporaryBRepManager.get()
    wire = tm.createWireFromCurves([c.edge.geometry for c in outer.coEdges], False)[0]
    return tm.createFaceFromPlanarWires([wire]).faces.item(0).centroid
def HALF(g, at):
    # Fusion's half angle is unsigned; the board's is signed to the axis: positive
    # where the radius grows along it, read at a point on the face
    h = getattr(g, "halfAngle", 0.0)
    if g.surfaceType != adsk.core.SurfaceTypes.ConeSurfaceType:
        return h
    o, a = g.origin, g.axis
    v = o.vectorTo(at)
    t = v.dotProduct(a)
    r = max(v.length ** 2 - t * t, 0.0) ** 0.5
    return h if (r - g.radius) * t >= 0.0 else -h
def TOPO(key, b):
    ids = {f.tempId: i for i, f in enumerate(b.faces, 1)}
    zero = adsk.core.Point3D.create(0.0, 0.0, 0.0)
    for i, f in enumerate(b.faces, 1):
        g = f.geometry
        at = f.pointOnFace
        n = f.evaluator.getNormalAtPoint(at)[1]
        plane = g.surfaceType == adsk.core.SurfaceTypes.PlaneSurfaceType
        axis = g.normal if plane else getattr(g, "axis", n)
        c = f.centroid
        bb = f.boundingBox
        R(f"topo.{key}.Face{i}", "|".join([KIND(g), D(n), MM(c), MM(OUTLINE(f)), repr(f.area * 100.0), D(axis), repr(getattr(g, "radius", 0.0) * 10.0), MM(getattr(g, "origin", zero)), MM(at), "", MM(bb.minPoint), MM(bb.maxPoint), repr(HALF(g, at)), ""]))
    for i, e in enumerate(b.edges, 1):
        g = e.geometry
        t = g.curveType
        round_ = t in (adsk.core.Curve3DTypes.Circle3DCurveType, adsk.core.Curve3DTypes.Arc3DCurveType)
        kind = "Circle" if round_ else ("Line" if t == adsk.core.Curve3DTypes.Line3DCurveType else type(g).__name__)
        R(f"topo.{key}.Edge{i}", "|".join([kind, MM(e.startVertex.geometry), MM(e.endVertex.geometry), MM(g.center if round_ else zero), D(g.normal) if round_ else "0.0,0.0,0.0", repr(g.radius * 10.0 if round_ else 0.0), " ".join(f"Face{ids[f.tempId]}" for f in e.faces), ""]))
    for i, v in enumerate(b.vertices, 1):
        R(f"topo.{key}.Vertex{i}", MM(v.geometry))
for name, f in ops:
    design.timeline.markerPosition = f.timelineObject.index + 1
    if name in full and root.bRepBodies.count:
        R("topo.history", "none")
        TOPO(name, root.bRepBodies.item(0))
    R(f"feature.{name}.bodies", root.bRepBodies.count)
    if name in dressed:
        R(f"feature.{name}.dress", 1)
    if isinstance(f, SAME):
        R(f"feature.{name}.cuts_nothing", True)
    R(f"feature.{name}.health", int(f.healthState))
    R(f"feature.{name}.message", f.errorOrWarningMessage)
    if root.bRepBodies.count:
        R(f"feature.{name}.volume", round(root.bRepBodies.item(0).volume * 1000.0, 4))
    R(f"feature.{name}.state", "ok" if int(f.healthState) == 0 else f"health {int(f.healthState)}: {f.errorOrWarningMessage}")
    if root.bRepBodies.count:
        counts(f"feature.{name}", root.bRepBodies.item(0))
        faces(f"feature.{name}", root.bRepBodies.item(0))
        # the part's solids, all its bodies' (a boss on nothing is a second one)
        R(f"feature.{name}.solids", sum(x.lumps.count for x in root.bRepBodies))
        o = design.exportManager.createSTEPExportOptions(f"{OUT}/{name}.step", root)
        R(f"feature.{name}.step_written", design.exportManager.execute(o))
        # the solids the design asks to be written, as this step stood
        for kind, path in exports.get(name, []):
            import os
            os.makedirs(os.path.dirname(f"{OUT}/{path}"), exist_ok=True)
            if kind == "step":
                o = design.exportManager.createSTEPExportOptions(f"{OUT}/{path}", root)
            elif kind == "f3d":
                o = design.exportManager.createFusionArchiveExportOptions(f"{OUT}/{path}", root)
            else:
                o = design.exportManager.createSTLExportOptions(root, f"{OUT}/{path}")
            R(f"export.{path}", design.exportManager.execute(o))
design.timeline.moveToEnd()
R("body.count", root.bRepBodies.count)
def body_facts(b):
    counts("body", b)
    R("body.solids", sum(x.lumps.count for x in root.bRepBodies))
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
/// The solids the design exports, by the step they are written at, as the script's
/// dictionary; the kernel's own document (`native`) is the Fusion archive.
fn exports_literal(b: &Body) -> String {
    let mut exports: Vec<String> = Vec::new();
    for f in &b.features {
        let asked: Vec<String> = b
            .drawing
            .solid_exports
            .iter()
            .filter(|e| e.object == f.name())
            .map(|e| match e.kind {
                SolidFormat::Step => format!("(\"step\", {})", quoted(&e.path)),
                SolidFormat::Stl => format!("(\"stl\", {})", quoted(&e.path)),
                SolidFormat::Fcstd => format!("(\"f3d\", {})", quoted(&e.path)),
            })
            .collect();
        if !asked.is_empty() {
            exports.push(format!("{}: [{}]", quoted(f.name()), asked.join(", ")));
        }
    }
    format!("{{{}}}", exports.join(", "))
}

pub fn body_script(b: &Body, out: &Path) -> Result<String, Unemittable> {
    // the one body an import starts, when the import is the history's first, is the
    // design's own body; any other start is a second body, not written
    let imported = match (b.bodies.as_slice(), b.features.first()) {
        ([], _) => true,
        ([start], Some(Feature::Import { name, .. })) => {
            start.at == 1 && start.base.as_deref() == Some(name.as_str())
        }
        _ => false,
    };
    if !imported {
        return Err(Unemittable::new(&b.name, "a second body"));
    }
    let mut w = String::new();
    let script = &mut w;
    // an assembly runs this same script in a component of its own, its STEPs
    // in a directory of its own (`OUT_AS`), its facts under a prefix (`PFX`)
    emitln!(
        script,
        "OUT = globals().get(\"OUT_AS\") or {}",
        quoted(&out.to_string_lossy())
    );
    emitln!(script, "P = adsk.core.Point3D.create");
    emitln!(script, "V = adsk.core.ValueInput.createByReal");
    emitln!(script, "V3 = adsk.core.Vector3D.create");
    emitln!(script, "datums = []");
    emitln!(script, "dressed = []");
    emitln!(
        script,
        "design.designType = adsk.fusion.DesignTypes.ParametricDesignType"
    );
    emitln!(script, "sketches = []");
    emitln!(script, "ops = []");
    emitln!(script, "frames = {{}}");
    emitln!(
        script,
        "class SAME:\n    def __init__(self, f):\n        self.real = f\n        self.timelineObject = f.timelineObject\n        self.healthState = f.healthState\n        self.errorOrWarningMessage = \"\"\n        self.name = \"\"\ndef REAL(f):\n    return f.real if isinstance(f, SAME) else f\ndef CUT(i, ops):\n    try:\n        f = root.features.extrudeFeatures.add(i)\n    except RuntimeError as e:\n        if \"body not found to extrude through\" not in str(e) or not ops:\n            raise\n        return SAME(ops[-1][1])\n    if int(f.healthState) != 0 and \"No target body\" in f.errorOrWarningMessage and ops:\n        f.deleteMe()\n        return SAME(ops[-1][1])\n    return f\ndef PROFILES(s):\n    ps = list(s.profiles)\n    holes = set()\n    for p in ps:\n        for l in p.profileLoops:\n            if not l.isOuter:\n                holes.add(frozenset(k.sketchEntity.entityToken for k in l.profileCurves))\n    c = adsk.core.ObjectCollection.create()\n    for p in ps:\n        if p.profileLoops.count == 1 and frozenset(k.sketchEntity.entityToken for k in p.profileLoops.item(0).profileCurves) in holes:\n            continue\n        c.add(p)\n    return c"
    );
    for (k, f) in b.features.iter().enumerate() {
        for d in b.datums.iter().filter(|d| d.after == k) {
            emit_datum(script, d)?;
        }
        for sk in b.sketches.iter().filter(|s| s.after == k) {
            emit_sketch(script, sk)?;
        }
        emit_feature(script, b, f)?;
    }
    for d in b.datums.iter().filter(|d| d.after >= b.features.len()) {
        emit_datum(script, d)?;
    }
    for sk in b.sketches.iter().filter(|s| s.after >= b.features.len()) {
        emit_sketch(script, sk)?;
    }
    // every step in full: with no history, a step's marks are read from its
    // shape and the one before (ruling on cad-core-034-R8, 1)
    let full: Vec<String> = b.features.iter().map(|f| quoted(f.name())).collect();
    emitln!(script, "full = [{}]", full.join(", "));
    emitln!(script, "exports = {}", exports_literal(b));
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

    /// A datum plane lifts from the principal plane its normal lies along; a
    /// datum line, or a plane off the principal planes, is refused by name.
    #[test]
    fn a_datum_plane_is_a_construction_plane_and_the_rest_is_refused() {
        let datum = |shape, placement| Datum {
            name: "d".to_owned(),
            shape,
            placement,
            after: 1,
        };
        let above = Placement::xy(Mm(70.0));
        let mut w = String::new();
        emit_datum(&mut w, &datum(DatumShape::Plane, above)).unwrap();
        assert!(
            w.contains("setByOffset(root.xYConstructionPlane, V(7.0))"),
            "{w}"
        );
        assert!(
            w.contains("datums.append((\"d\", plane, P(0.0, 0.0, 7.0)"),
            "{w}"
        );
        let refused = |d: Datum| {
            emit_datum(&mut String::new(), &d)
                .unwrap_err()
                .object()
                .to_owned()
        };
        assert_eq!(refused(datum(DatumShape::Line, above)), "d");
        let skew = Placement {
            z: [0.6, 0.8, 0.0],
            ..above
        };
        assert_eq!(refused(datum(DatumShape::Plane, skew)), "d");
    }

    /// Fusion refuses a second distance dimension from the sketch's origin, in
    /// the same direction, to a point at the distance of an earlier one
    /// (`VCS_SKETCH_OVER_CONSTRAINTS`, measured, 2706.1.17, cad-core-035-R6), so
    /// the point is drawn a little off and the dimension brings it home.
    #[test]
    fn a_second_offset_of_one_value_is_drawn_off_and_dimensioned_home() {
        let line = |a: (f64, f64), b: (f64, f64)| Geom::Line { a, b };
        let sk = Sketch {
            name: "profile".to_owned(),
            frame: Placement::xy(Mm(0.0)),
            geom: vec![
                line((10.0, 20.0), (10.0, 35.0)),
                line((10.0, 35.0), (16.0, 35.0)),
                line((-10.0, 5.0), (-10.0, 8.0)),
            ],
            cons: vec![
                Cons::OffsetX(0, Pos::Start, Mm(10.0)),
                Cons::OffsetY(0, Pos::Start, Mm(20.0)),
                Cons::OffsetX(1, Pos::Start, Mm(10.0)),
                Cons::OffsetY(1, Pos::Start, Mm(35.0)),
                Cons::OffsetX(2, Pos::Start, Mm(-10.0)),
                Cons::OffsetY(2, Pos::Start, Mm(5.0)),
            ],
            after: 0,
        };
        let mut w = String::new();
        emit_sketch(&mut w, &sk).unwrap();
        // the first at 1.0, the second off by 0.001 cm further out, the third (on the other
        // side of the origin) 0.002 further out the other way; the dimensions say 1.0 all the same
        assert!(
            w.contains("addByTwoPoints(P(1.0, 2.0, 0.0), P(1.0, 3.5, 0.0))"),
            "{w}"
        );
        assert!(
            w.contains("addByTwoPoints(P(1.001, 3.5, 0.0), P(1.6, 3.5, 0.0))"),
            "{w}"
        );
        assert!(
            w.contains("addByTwoPoints(P(-1.002, 0.5, 0.0), P(-1.0, 0.8, 0.0))"),
            "{w}"
        );
        assert_eq!(w.matches("parameter.value = 1.0").count(), 3, "{w}");
        // a coordinate that no earlier one shares is drawn where it is
        assert!(!w.contains("P(1.0, 3.501"), "{w}");
    }

    fn patterned(frame: Placement, pattern: Feature) -> (Body, Feature) {
        let sketch = Sketch {
            name: "spot".to_owned(),
            frame,
            geom: Vec::new(),
            cons: Vec::new(),
            after: 0,
        };
        let hole = Feature::PocketThrough {
            name: "hole".to_owned(),
            sketch: 0,
        };
        let body = Body {
            name: "Part".to_owned(),
            sketches: vec![sketch],
            features: vec![hole, pattern.clone()],
            datums: Vec::new(),
            bodies: Vec::new(),
            drawing: cad_document::api::drawing::Drawing::default(),
            in_full: Vec::new(),
            valid_of: Vec::new(),
        };
        (body, pattern)
    }

    fn written(frame: Placement, pattern: Feature) -> Result<String, Unemittable> {
        let (b, f) = patterned(frame, pattern);
        let mut w = String::new();
        emit_feature(&mut w, &b, &f).map(|()| w)
    }

    fn row(along: Along, spacing: f64, occurrences: u32) -> Row {
        Row {
            along,
            spacing: Mm(spacing),
            occurrences,
        }
    }

    /// A row of copies runs along the sketch's own x or y where that is a
    /// world axis, signed as the sketch's axis runs; two rows are one grid;
    /// what is neither is refused by name, not guessed at.
    #[test]
    fn a_linear_pattern_runs_along_the_sketchs_axes_and_a_grid_is_two_rows() {
        let top = Placement::xy(Mm(30.0));
        let linear = |along, spacing| Feature::LinearPattern {
            name: "row".to_owned(),
            original: "hole".to_owned(),
            direction: 0,
            along,
            spacing: Mm(spacing),
            occurrences: 2,
        };
        let w = written(top, linear(Along::X, 120.0)).unwrap();
        assert!(w.contains("c.add(REAL(dict(ops)[\"hole\"]))"), "{w}");
        assert!(w.contains("createInput(c, root.xConstructionAxis, V(2.0), V(12.0), adsk.fusion.PatternDistanceType.SpacingPatternDistanceType)"), "{w}");
        // a sketch drawn from underneath runs its x the other way
        let under = Placement {
            x: [-1.0, 0.0, 0.0],
            ..top
        };
        assert!(
            written(under, linear(Along::X, 120.0))
                .unwrap()
                .contains("V(-12.0)")
        );
        let grid = Feature::GridPattern {
            name: "grid".to_owned(),
            original: "hole".to_owned(),
            direction: 0,
            rows: vec![row(Along::X, 120.0, 2), row(Along::Y, 60.0, 2)],
        };
        let w = written(top, grid.clone()).unwrap();
        assert!(
            w.contains("i.setDirectionTwo(root.yConstructionAxis, V(2.0), V(6.0))"),
            "{w}"
        );
        for refused in [
            Feature::GridPattern {
                name: "grid".to_owned(),
                original: "hole".to_owned(),
                direction: 0,
                rows: vec![
                    row(Along::X, 1.0, 2),
                    row(Along::Y, 1.0, 2),
                    row(Along::X, 1.0, 2),
                ],
            },
            Feature::GridPattern {
                name: "grid".to_owned(),
                original: "hole".to_owned(),
                direction: 0,
                rows: Vec::new(),
            },
            Feature::GridPattern {
                name: "grid".to_owned(),
                original: "gone".to_owned(),
                direction: 0,
                rows: vec![row(Along::X, 1.0, 2)],
            },
        ] {
            assert_eq!(written(top, refused).unwrap_err().object(), "grid");
        }
        let skew = Placement {
            x: [0.6, 0.8, 0.0],
            y: [-0.8, 0.6, 0.0],
            ..top
        };
        assert_eq!(
            written(skew, linear(Along::X, 1.0)).unwrap_err().object(),
            "row"
        );
    }

    /// A grid of unlike counts: 3 along x, 40 apart, by 2 along y, 25 apart,
    /// each row's count and spacing its own and not the other's (cad-core-035-R5,
    /// deviation 4: a 2 x 2 grid cannot tell the rows apart).
    #[test]
    fn a_grid_of_three_by_two_keeps_each_rows_count_and_spacing() {
        let grid = Feature::GridPattern {
            name: "grid".to_owned(),
            original: "hole".to_owned(),
            direction: 0,
            rows: vec![row(Along::X, 40.0, 3), row(Along::Y, 25.0, 2)],
        };
        let w = written(Placement::xy(Mm(30.0)), grid).unwrap();
        assert!(
            w.contains("createInput(c, root.xConstructionAxis, V(3.0), V(4.0), adsk.fusion.PatternDistanceType.SpacingPatternDistanceType)"),
            "{w}"
        );
        assert!(
            w.contains("i.setDirectionTwo(root.yConstructionAxis, V(2.0), V(2.5))"),
            "{w}"
        );
        // the rows the other way about: y first, x second
        let swapped = Feature::GridPattern {
            name: "grid".to_owned(),
            original: "hole".to_owned(),
            direction: 0,
            rows: vec![row(Along::Y, 25.0, 2), row(Along::X, 40.0, 3)],
        };
        let w = written(Placement::xy(Mm(30.0)), swapped).unwrap();
        assert!(w.contains("root.yConstructionAxis, V(2.0), V(2.5)"), "{w}");
        assert!(
            w.contains("i.setDirectionTwo(root.xConstructionAxis, V(3.0), V(4.0))"),
            "{w}"
        );
    }

    /// A polar pattern is about the sketch's normal through its origin, as the
    /// axis where two offset planes meet; over a full turn only.
    #[test]
    fn a_polar_pattern_turns_about_the_sketchs_normal_through_its_origin() {
        let polar = |angle| Feature::PolarPattern {
            name: "ring".to_owned(),
            original: "hole".to_owned(),
            direction: 0,
            angle,
            occurrences: 4,
        };
        let at = Placement {
            origin: [80.0, 50.0, 30.0],
            ..Placement::xy(Mm(0.0))
        };
        let w = written(at, polar(360.0)).unwrap();
        assert!(
            w.contains("q.setByOffset(root.yZConstructionPlane, V(8.0))"),
            "{w}"
        );
        assert!(
            w.contains("q.setByOffset(root.xZConstructionPlane, V(5.0))"),
            "{w}"
        );
        assert!(w.contains("ai.setByTwoPlanes(planes[0], planes[1])"), "{w}");
        assert!(w.contains("i.quantity = V(4.0)"), "{w}");
        assert!(w.contains("createByString(\"360 deg\")"), "{w}");
        // on the world's own axis, the principal planes themselves
        let w = written(Placement::xy(Mm(30.0)), polar(360.0)).unwrap();
        assert!(!w.contains("setByOffset(root.yZ"), "{w}");
        assert_eq!(written(at, polar(180.0)).unwrap_err().object(), "ring");
        let skew = Placement {
            z: [0.6, 0.8, 0.0],
            ..at
        };
        assert_eq!(written(skew, polar(360.0)).unwrap_err().object(), "ring");
    }

    /// A pad runs along its frame's normal. Fusion's sketch normal on the principal
    /// planes is +z, +x, +y, so a frame turned the other way (a boss off a bottom,
    /// left or front face) pads against it, or the boss goes into the body and is
    /// lost (T5.5 R4 box 3).
    #[test]
    fn a_pad_runs_along_its_frames_normal_not_fusions() {
        let pad = Feature::Pad {
            name: "boss".to_owned(),
            sketch: 0,
            length: Mm(20.0),
        };
        let toward = |z: [f64; 3], x: [f64; 3], y: [f64; 3]| {
            written(
                Placement {
                    origin: [0.0; 3],
                    x,
                    y,
                    z,
                },
                pad.clone(),
            )
            .unwrap()
        };
        let up = toward([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert!(up.contains("setDistanceExtent(False, V(2.0))"), "{up}");
        for down in [
            toward([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
            toward([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            toward([0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        ] {
            assert!(
                down.contains("DistanceExtentDefinition.create(V(2.0)), adsk.fusion.ExtentDirections.NegativeExtentDirection"),
                "{down}"
            );
            assert!(!down.contains("setDistanceExtent"), "{down}");
        }
    }

    /// `export` on Fusion: the STEP and STL of the step they are asked of, named as
    /// the design names them; the kernel's own document is not Fusion's to write.
    #[test]
    fn a_solid_export_is_written_at_the_step_it_is_asked_of() {
        use cad_document::api::part::SolidExport;
        let (mut b, _) = patterned(
            Placement::xy(Mm(0.0)),
            Feature::Pad {
                name: "boss".to_owned(),
                sketch: 0,
                length: Mm(1.0),
            },
        );
        let ask = |object: &str, kind, path: &str| SolidExport {
            object: object.to_owned(),
            kind,
            path: path.to_owned(),
        };
        b.drawing.solid_exports = vec![
            ask("boss", SolidFormat::Step, "a/boss.step"),
            ask("boss", SolidFormat::Stl, "boss.stl"),
            ask("boss", SolidFormat::Fcstd, "boss.f3d"),
            ask("nowhere", SolidFormat::Step, "x.step"),
        ];
        assert_eq!(
            exports_literal(&b),
            "{\"boss\": [(\"step\", \"a/boss.step\"), (\"stl\", \"boss.stl\"), (\"f3d\", \"boss.f3d\")]}"
        );
    }

    /// A through cut inside a hole already cut meets no body: Fusion refuses it, OCCT
    /// cuts nothing. The cut goes through `CUT`, which lets exactly that refusal
    /// stand as the step before (T5.5 R4 box 5); so does a blind pocket Fusion health-flags "No target body".
    #[test]
    fn a_through_cut_in_air_is_the_step_before_it() {
        let (b, hole) = patterned(
            Placement::xy(Mm(0.0)),
            Feature::PocketThrough {
                name: "again".to_owned(),
                sketch: 0,
            },
        );
        let mut w = String::new();
        emit_feature(&mut w, &b, &hole).unwrap();
        assert!(w.contains("f = CUT(i, ops)"), "{w}");
        assert!(!w.contains("extrudeFeatures.add(i)"), "{w}");
        let blind = Feature::PocketBlind {
            name: "blind".to_owned(),
            sketch: 0,
            depth: Mm(3.0),
        };
        let mut w = String::new();
        emit_feature(&mut w, &b, &blind).unwrap();
        assert!(w.contains("f = CUT(i, ops)"), "{w}");
        let script = body_script(&b, Path::new("/out")).unwrap();
        assert!(
            script.contains("body not found to extrude through")
                && script.contains("isinstance(f, SAME)"),
            "{script}"
        );
    }

    /// A groove is the revolve's cut: the same axis, the cut operation, the
    /// body named; with no body before it, refused by name.
    #[test]
    fn a_groove_is_a_revolution_cut_from_the_body_before_it() {
        let (mut b, _) = patterned(
            Placement::xy(Mm(0.0)),
            Feature::Pad {
                name: "unused".to_owned(),
                sketch: 0,
                length: Mm(1.0),
            },
        );
        let turn = |name: &str| (name.to_owned(), 0, Along::X);
        let (rev, groove) = (turn("shaft"), turn("relief"));
        b.features = vec![
            Feature::Revolution {
                name: rev.0,
                sketch: rev.1,
                about: rev.2,
            },
            Feature::Groove {
                name: groove.0,
                sketch: groove.1,
                about: groove.2,
            },
        ];
        let mut w = String::new();
        emit_feature(&mut w, &b, &b.features[1]).unwrap();
        assert!(
            w.contains("revolveFeatures.createInput(PROFILES(sketches[0]), ax, adsk.fusion.FeatureOperations.CutFeatureOperation)"),
            "{w}"
        );
        assert!(
            w.contains("i.participantBodies = [root.bRepBodies.item(0)]"),
            "{w}"
        );
        assert!(w.contains("f.name = \"relief\""), "{w}");
        // and the revolution first is still a new body, with no participants
        let mut w = String::new();
        emit_feature(&mut w, &b, &b.features[0]).unwrap();
        assert!(w.contains("NewBodyFeatureOperation"), "{w}");
        assert!(!w.contains("participantBodies"), "{w}");
        // a groove with nothing before it has no body to cut
        b.features.remove(0);
        let e = emit_feature(&mut String::new(), &b, &b.features[0]).unwrap_err();
        assert_eq!(e.object(), "relief");
    }

    /// Arcs make a loop when they close end to start inside the circle round
    /// them; an arc left open is refused, and a closed ring is drawn by its
    /// centre, start and sweep with its dimension's text stood off the centre.
    #[test]
    fn arcs_closed_end_to_start_inside_a_circle_are_a_loop() {
        let arc = |x: f64, from: f64, to: f64| Geom::Arc {
            c: (x, 0.0),
            r: Mm(10.0),
            from,
            to,
        };
        let pad = |cons: Vec<Cons>| {
            let sketch = Sketch {
                name: "section".to_owned(),
                frame: Placement::xy(Mm(0.0)),
                geom: vec![
                    Geom::Circle {
                        c: (0.0, 0.0),
                        r: Mm(40.0),
                    },
                    arc(0.0, 0.0, 3.0),
                    arc(1.0, 3.0, 6.0),
                ],
                cons,
                after: 0,
            };
            let f = Feature::Pad {
                name: "shell".to_owned(),
                sketch: 0,
                length: Mm(10.0),
            };
            let body = Body {
                name: "Part".to_owned(),
                sketches: vec![sketch],
                features: vec![f],
                datums: Vec::new(),
                bodies: Vec::new(),
                drawing: cad_document::api::drawing::Drawing::default(),
                in_full: Vec::new(),
                valid_of: Vec::new(),
            };
            body_script(&body, Path::new("/out"))
        };
        let closed = vec![
            Cons::Diameter(1, Mm(20.0)),
            Cons::Coincident(1, Pos::End, 2, Pos::Start),
            Cons::Coincident(2, Pos::End, 1, Pos::Start),
        ];
        let w = pad(closed).unwrap();
        // the part's solids are all its bodies' lumps, not the first body's
        assert!(
            w.contains("sum(x.lumps.count for x in root.bRepBodies)"),
            "{w}"
        );
        assert!(
            w.contains("sketchArcs.addByCenterStartSweep(P(0.0, 0.0, 0.0), P(1.0, 0.0, 0.0), 3.0)"),
            "{w}"
        );
        assert!(
            w.contains("addDiameterDimension(g[1], P(1.0, 1.0, 0.0))"),
            "{w}"
        );
        let open = pad(vec![Cons::Coincident(1, Pos::End, 2, Pos::Start)]).unwrap_err();
        assert_eq!(open.object(), "shell");
    }

    /// An import first is the design's own body, the solid it names copied out of
    /// the imported component; an import after other features, or a body start
    /// that is not an import's, is a second body, not written.
    #[test]
    fn an_import_first_is_the_designs_body_and_any_other_second_body_is_refused() {
        let import = |name: &str, solid| Feature::Import {
            name: name.to_owned(),
            path: "/files/motor.step".to_owned(),
            hash: "00".to_owned(),
            solid,
        };
        let body = |features: Vec<Feature>, bodies: Vec<cad_document::api::part::BodyStart>| Body {
            name: "Part".to_owned(),
            sketches: Vec::new(),
            features,
            datums: Vec::new(),
            bodies,
            drawing: cad_document::api::drawing::Drawing::default(),
            in_full: Vec::new(),
            valid_of: Vec::new(),
        };
        let start = |at, base: &str| cad_document::api::part::BodyStart {
            at,
            name: "rotor_body".to_owned(),
            base: Some(base.to_owned()),
        };
        let w = body_script(
            &body(vec![import("rotor", Some(1))], vec![start(1, "rotor")]),
            Path::new("/out"),
        )
        .unwrap();
        assert!(
            w.contains("createSTEPImportOptions(\"/files/motor.step\")"),
            "{w}"
        );
        assert!(
            w.contains("TemporaryBRepManager.get().copy(found[1])"),
            "{w}"
        );
        assert!(w.contains("top.deleteMe()"), "{w}");
        // another body start, or an import after a feature, is refused by name
        let e = body_script(
            &body(vec![import("rotor", None)], vec![start(1, "other")]),
            Path::new("/out"),
        )
        .unwrap_err();
        assert_eq!(e.object(), "Part");
        let late = body(
            vec![
                Feature::Pad {
                    name: "base".to_owned(),
                    sketch: 0,
                    length: Mm(1.0),
                },
                import("rotor", None),
            ],
            Vec::new(),
        );
        let e = emit_feature(&mut String::new(), &late, &late.features[1]).unwrap_err();
        assert_eq!(e.object(), "rotor");
    }

    /// The first pad makes the body; a later one joins the body there, naming
    /// it as the cuts do.
    #[test]
    fn a_pad_after_the_first_joins_the_body() {
        let sketch = Sketch {
            name: "plate".to_owned(),
            frame: Placement::xy(Mm(0.0)),
            geom: vec![Geom::Circle {
                c: (0.0, 0.0),
                r: Mm(10.0),
            }],
            cons: Vec::new(),
            after: 0,
        };
        let pad = |name: &str| Feature::Pad {
            name: name.to_owned(),
            sketch: 0,
            length: Mm(10.0),
        };
        let body = Body {
            name: "Part".to_owned(),
            sketches: vec![sketch],
            features: vec![pad("base"), pad("boss")],
            datums: Vec::new(),
            bodies: Vec::new(),
            drawing: cad_document::api::drawing::Drawing::default(),
            in_full: Vec::new(),
            valid_of: Vec::new(),
        };
        let (mut first, mut second) = (String::new(), String::new());
        emit_feature(&mut first, &body, &body.features[0]).unwrap();
        emit_feature(&mut second, &body, &body.features[1]).unwrap();
        assert!(first.contains("NewBodyFeatureOperation"), "{first}");
        assert!(!first.contains("participantBodies"), "{first}");
        assert!(second.contains("JoinFeatureOperation"), "{second}");
        assert!(
            second.contains("i.participantBodies = [root.bRepBodies.item(0)]"),
            "{second}"
        );
    }

    /// A rectangle on a turned frame is four lines placed in the model, each end
    /// fixed where the board has it, the lines that meet made coincident; an arc
    /// there is refused by name.
    #[test]
    fn lines_on_a_turned_frame_are_placed_fixed_and_joined() {
        let turned = Placement {
            origin: [250.0, 0.0, 0.0],
            x: [0.0, 1.0, 0.0],
            y: [0.0, 0.0, 1.0],
            z: [1.0, 0.0, 0.0],
        };
        let line = |a, b| Geom::Line { a, b };
        let mut sk = Sketch {
            name: "slot".to_owned(),
            frame: turned,
            geom: vec![
                line((13.0, -1.0), (19.0, -1.0)),
                line((19.0, -1.0), (19.0, 1.0)),
            ],
            cons: vec![Cons::Coincident(0, Pos::End, 1, Pos::Start)],
            after: 0,
        };
        let mut w = String::new();
        emit_placed(&mut w, &sk).unwrap();
        assert_eq!(
            w.matches("sketchLines.addByTwoPoints(s.modelToSketchSpace(")
                .count(),
            1,
            "{w}"
        );
        assert!(w.contains("g[1].endSketchPoint.isFixed = True"), "{w}");
        assert!(
            w.contains("addByTwoPoints(g[0].endSketchPoint, s.modelToSketchSpace("),
            "{w}"
        );

        sk.geom.push(Geom::Arc {
            c: (0.0, 0.0),
            r: Mm(1.0),
            from: 0.0,
            to: 1.0,
        });
        assert_eq!(
            emit_placed(&mut String::new(), &sk).unwrap_err().object(),
            "slot"
        );
    }

    /// Circles one inside another are a ring, one loop with a hole, and are
    /// written; circles that cross are not; the profiles chosen leave out the
    /// disc that fills a hole; a circle on the origin has its dimension's text
    /// stood off, where Fusion refuses it on the centre.
    #[test]
    fn nested_circles_are_a_ring_and_crossing_ones_are_refused() {
        let ring = |circles: &[((f64, f64), f64)]| {
            let sketch = Sketch {
                name: "disc".to_owned(),
                frame: Placement::xy(Mm(0.0)),
                geom: circles
                    .iter()
                    .map(|(c, r)| Geom::Circle { c: *c, r: Mm(*r) })
                    .collect(),
                cons: Vec::new(),
                after: 0,
            };
            let pad = Feature::Pad {
                name: "cover".to_owned(),
                sketch: 0,
                length: Mm(10.0),
            };
            let body = Body {
                name: "Part".to_owned(),
                sketches: vec![sketch],
                features: vec![pad.clone()],
                datums: Vec::new(),
                bodies: Vec::new(),
                drawing: cad_document::api::drawing::Drawing::default(),
                in_full: Vec::new(),
                valid_of: Vec::new(),
            };
            body_script(&body, Path::new("/out"))
        };
        let w = ring(&[((0.0, 0.0), 60.0), ((0.0, 0.0), 21.0)]).unwrap();
        assert!(
            w.contains("addDiameterDimension(g[1], P(2.1, 2.1, 0.0))"),
            "{w}"
        );
        // the same centre on a circle off the origin keeps its text at the origin
        let w = ring(&[((0.0, 0.0), 60.0), ((30.0, 0.0), 5.0)]).unwrap();
        assert!(
            w.contains("addDiameterDimension(g[1], P(0.0, 0.0, 0.0))"),
            "{w}"
        );
        // one inside the other, off centre
        assert!(ring(&[((0.0, 0.0), 60.0), ((10.0, 0.0), 5.0)]).is_ok());
        // crossing: not a ring
        let e = ring(&[((0.0, 0.0), 60.0), ((50.0, 0.0), 20.0)]).unwrap_err();
        assert_eq!(e.object(), "cover");
        // the profiles drop the disc that fills a hole
        let w = ring(&[((0.0, 0.0), 60.0), ((0.0, 0.0), 21.0)]).unwrap();
        assert!(w.contains("if not l.isOuter"), "{w}");
    }

    /// A fillet is a chamfer's twin: edges named on the step before it, in
    /// Fusion's fillet with a radius, and marked as a dress-up so the report
    /// says so; a base that is not the step before is refused by name.
    #[test]
    fn a_fillet_names_its_edges_on_the_step_before_it_and_says_it_dresses() {
        let body = |base: &str| Body {
            name: "Part".to_owned(),
            sketches: Vec::new(),
            features: vec![
                Feature::Pad {
                    name: "block".to_owned(),
                    sketch: 0,
                    length: Mm(10.0),
                },
                Feature::Fillet {
                    name: "corners".to_owned(),
                    base: base.to_owned(),
                    edges: vec!["Edge2".to_owned(), "Edge4".to_owned()],
                    radius: Mm(5.0),
                },
            ],
            datums: Vec::new(),
            bodies: Vec::new(),
            drawing: cad_document::api::drawing::Drawing::default(),
            in_full: Vec::new(),
            valid_of: Vec::new(),
        };
        let emitted = |base: &str| {
            let b = body(base);
            let mut w = String::new();
            emit_feature(&mut w, &b, &b.features[1]).map(|()| w)
        };
        let w = emitted("block").unwrap();
        assert!(
            w.contains("edges.item(1)") && w.contains("edges.item(3)"),
            "{w}"
        );
        assert!(
            w.contains("i.addConstantRadiusEdgeSet(c, V(0.5), False)"),
            "{w}"
        );
        assert!(w.contains("dressed.append(\"corners\")"), "{w}");
        assert_eq!(emitted("older").unwrap_err().object(), "corners");
    }

    fn chamfer(base: &str, edge: &str) -> Vec<Feature> {
        vec![
            Feature::Pad {
                name: "block".to_owned(),
                sketch: 0,
                length: Mm(10.0),
            },
            Feature::Chamfer {
                name: "lead_in".to_owned(),
                base: base.to_owned(),
                edges: vec![edge.to_owned()],
                size: Mm(2.0),
            },
        ]
    }

    /// A chamfer is of the body as it stands, edge by edge as the report named
    /// them from 1; any other base or edge name is refused, not guessed at.
    #[test]
    fn a_chamfer_names_its_edges_on_the_step_before_it() {
        let body = |features| Body {
            name: "Part".to_owned(),
            sketches: Vec::new(),
            features,
            datums: Vec::new(),
            bodies: Vec::new(),
            drawing: cad_document::api::drawing::Drawing::default(),
            in_full: Vec::new(),
            valid_of: Vec::new(),
        };
        let emitted = |b: &Body, f: &Feature| {
            let mut w = String::new();
            emit_feature(&mut w, b, f).map(|()| w)
        };
        let good = body(chamfer("block", "Edge3"));
        let w = emitted(&good, &good.features[1]).unwrap();
        assert!(w.contains("edges.item(2)"), "{w}");
        assert!(
            w.contains("addEqualDistanceChamferEdgeSet(c, V(0.2), False)"),
            "{w}"
        );
        for bad in [
            chamfer("other", "Edge3"),
            chamfer("block", "Face3"),
            chamfer("block", "Edge0"),
        ] {
            let b = body(bad);
            assert_eq!(emitted(&b, &b.features[1]).unwrap_err().object(), "lead_in");
        }
    }

    #[test]
    fn a_length_is_centimetres_and_a_frame_off_the_principal_planes_is_refused() {
        assert_eq!(point((40.0, 25.0)), "P(4.0, 2.5, 0.0)");
        let mut w = String::new();
        let f = Placement {
            origin: [0.0, 0.0, 10.0],
            x: [0.0, 1.0, 0.0],
            y: [0.0, 0.0, 1.0],
            z: [1.0, 0.0, 0.0],
        };
        emit_plane(&mut w, "turned", &f).unwrap();
        assert!(w.contains("yZConstructionPlane"), "{w}");
        emit_plane(&mut w, "lifted", &Placement::xy(Mm(10.0))).unwrap();
        assert!(w.contains("V(1.0)"), "{w}");
        // into the solid, against the frame's normal
        assert_eq!(principal(&f).map(|(n, ..)| n), Some("yZConstructionPlane"));
        let skew = Placement {
            z: [0.6, 0.8, 0.0],
            ..f
        };
        assert_eq!(
            emit_plane(&mut w, "skew", &skew).unwrap_err().object(),
            "skew"
        );
    }
}
