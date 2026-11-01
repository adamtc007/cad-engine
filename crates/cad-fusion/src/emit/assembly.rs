//! The assembly's document on Fusion (T5.5 box 1): occurrences in one design,
//! each part a component built from its own program by the same script its own
//! build sent (read back from the part's directory, so a part's facts in the
//! assembly are the facts it has alone), each placed by the transform the board
//! solved. Fusion's joints are not used: a placement is a number the board owns
//! (Law 3: the script is transport; the mates were solved before it was written).
//! A sub-assembly is its own script run in a component of its own, one level down.

use cad_lower::api::assembly::{Assembly, LinkTarget, PlaceholderShape};
use cad_lower::api::kernel::NOT_EMITTED;
use std::path::Path;

use super::{Unemittable, push_line, quoted};

/// The file a part's own build left the script it sent in, beside its STEPs.
const SENT: &str = "sent.py";

/// What the assembly's script needs from Fusion, and the report under the
/// `Kernel` trait's keys: `assembly.links`, `link.<l>.{state,bbox,volume}`,
/// `common.<a>.<b>` and `distance.<a>.<b>`. Lengths in centimetres in, millimetres out.
const HELPERS: &str = r#"
import math, os
def R(k, v):
    print(f"RESULT {globals().get('PFX', '')}{k}={v}", flush=True)
def MOVE(at, axis, deg):
    m = adsk.core.Matrix3D.create()
    if deg != 0.0 and (axis[0] or axis[1] or axis[2]):
        m.setToRotation(math.radians(deg), V3(*axis), P(0.0, 0.0, 0.0))
    m.translation = V3(*at)
    return m
def PLACED(o, m):
    n = root.occurrences.addExistingComponent(o.component, m)
    o.deleteMe()
    return n
def PART(k, comp):
    ns = {"adsk": adsk, "app": app, "doc": doc, "design": design, "root": comp,
          "PFX": globals().get("PFX", "") + f"part.{k}.", "OUT_AS": f"{OUT}/part-{k}"}
    os.makedirs(ns["OUT_AS"], exist_ok=True)
    exec(compile(SRC[k], f"<part {k}>", "exec"), ns)
def PLACE(comp, shape, a, b):
    sk = comp.sketches.add(comp.xYConstructionPlane)
    if shape == "box":
        sk.sketchCurves.sketchLines.addTwoPointRectangle(P(0.0, 0.0, 0.0), P(a, b[0], 0.0))
        h = b[1]
    else:
        sk.sketchCurves.sketchCircles.addByCenterRadius(P(0.0, 0.0, 0.0), a)
        h = b[0]
    fs = comp.features.extrudeFeatures
    i = fs.createInput(sk.profiles.item(0), adsk.fusion.FeatureOperations.NewBodyFeatureOperation)
    i.setDistanceExtent(False, V(h))
    fs.add(i)
def BODIES(o):
    out = list(o.bRepBodies)
    for c in o.childOccurrences:
        out.extend(BODIES(c))
    return out
def WALK(o, sub):
    for seg in sub.split("."):
        if seg:
            # Fusion makes a name its own where another component has it: `screw_1 (1)`
            kids = [c for c in o.childOccurrences if c.component.name.split(" (")[0] == seg]
            if not kids:
                raise LookupError(f"no {seg!r} in {o.component.name!r}: " + ", ".join(c.component.name for c in o.childOccurrences))
            o = kids[0]
    return o
def BOX(bs):
    lo = [min(getattr(b.boundingBox.minPoint, a) for b in bs) for a in "xyz"]
    hi = [max(getattr(b.boundingBox.maxPoint, a) for b in bs) for a in "xyz"]
    return ",".join(f"{v * 10.0:.4f}" for v in lo + hi)
tm = adsk.fusion.TemporaryBRepManager.get()
def COMMON(xs, ys):
    total = 0.0
    for x in xs:
        for y in ys:
            a, b = tm.copy(x), tm.copy(y)
            if tm.booleanOperation(a, b, adsk.fusion.BooleanTypes.IntersectionBooleanType):
                total += a.volume
    return round(total * 1000.0, 4)
def APART(xs, ys):
    # measured on copies: a sub-assembly's bodies are proxies in its component's
    # context, which the measure refuses; a copy is geometry in that same space
    cx, cy = [tm.copy(x) for x in xs], [tm.copy(y) for y in ys]
    return round(min(app.measureManager.measureMinimumDistance(x, y).value for x in cx for y in cy) * 10.0, 4)
"#;

/// The script that makes the assembly's document in the design it is run in.
/// The parts' scripts are read from `out`, under the directory their
/// documents are named in.
pub(crate) fn assembly_script(a: &Assembly, out: &Path) -> Result<String, Unemittable> {
    let mut sources = Vec::with_capacity(a.parts.len());
    for p in &a.parts {
        let dir = Path::new(&p.document).parent().unwrap_or(Path::new(""));
        let at = out.join(dir).join(SENT);
        sources.push(std::fs::read_to_string(&at).map_err(|e| {
            Unemittable::new(
                &a.name,
                format!("no script of the part in {}: {e}", at.display()),
            )
        })?);
    }
    let mut w = String::new();
    let s = &mut w;
    push_line(
        s,
        format_args!(
            "OUT = globals().get(\"OUT_AS\") or {}",
            quoted(&out.to_string_lossy())
        ),
    );
    push_line(s, format_args!("P = adsk.core.Point3D.create"));
    push_line(s, format_args!("V = adsk.core.ValueInput.createByReal"));
    push_line(s, format_args!("V3 = adsk.core.Vector3D.create"));
    push_line(
        s,
        format_args!("design.designType = adsk.fusion.DesignTypes.ParametricDesignType"),
    );
    let srcs: Vec<String> = sources.iter().map(|t| quoted(t)).collect();
    push_line(s, format_args!("SRC = [{}]", srcs.join(", ")));
    s.push_str(HELPERS);
    push_line(s, format_args!("occs = {{}}"));
    for l in &a.links {
        let name = quoted(&l.name);
        push_line(
            s,
            format_args!("o = root.occurrences.addNewComponent(adsk.core.Matrix3D.create())"),
        );
        push_line(s, format_args!("o.component.name = {name}"));
        match l.target {
            LinkTarget::Part(n) => {
                if a.parts.get(n).is_none() {
                    return Err(Unemittable::new(&l.name, format!("no part document {n}")));
                }
                push_line(s, format_args!("PART({n}, o.component)"));
            }
            LinkTarget::Placeholder(n) => {
                let Some(p) = a.placeholders.get(n) else {
                    return Err(Unemittable::new(&l.name, format!("no placeholder {n}")));
                };
                match p.shape {
                    PlaceholderShape::Box { x, y, z } => push_line(
                        s,
                        format_args!(
                            "PLACE(o.component, \"box\", {:?}, ({:?}, {:?}))",
                            x / 10.0,
                            y / 10.0,
                            z / 10.0
                        ),
                    ),
                    PlaceholderShape::Cylinder { radius, height } => push_line(
                        s,
                        format_args!(
                            "PLACE(o.component, \"cylinder\", {:?}, ({:?},))",
                            radius / 10.0,
                            height / 10.0
                        ),
                    ),
                }
            }
        }
        push_line(s, format_args!("occs[{name}] = o"));
    }
    // placed once every part is built, where the board put it: a part is built at
    // the origin (a sketch's model space is the component's own only there, and a
    // parametric design keeps no occurrence's move through a later rollback), then
    // the component is occurred again at the board's transform and the build's
    // occurrence dropped
    for l in &a.links {
        let [x, y, z] = l.at;
        let [i, j, k] = l.axis;
        push_line(
            s,
            format_args!(
                "occs[{n}] = PLACED(occs[{n}], MOVE(({:?}, {:?}, {:?}), ({i:?}, {j:?}, {k:?}), {:?}))",
                x / 10.0,
                y / 10.0,
                z / 10.0,
                l.angle,
                n = quoted(&l.name),
            ),
        );
    }
    push_line(s, format_args!("R(\"kernel.version\", app.version)"));
    push_line(s, format_args!("R(\"assembly.links\", {})", a.links.len()));
    for l in &a.links {
        let n = &l.name;
        push_line(s, format_args!("bs = BODIES(occs[{}])", quoted(n)));
        push_line(
            s,
            format_args!(
                "R({}, \"ok\" if bs and all(b.isSolid for b in bs) else \"empty\")",
                quoted(&format!("link.{n}.state"))
            ),
        );
        push_line(
            s,
            format_args!("R({}, BOX(bs))", quoted(&format!("link.{n}.bbox"))),
        );
        push_line(
            s,
            format_args!(
                "R({}, round(sum(b.volume for b in bs) * 1000.0, 4))",
                quoted(&format!("link.{n}.volume"))
            ),
        );
    }
    // interference: the volume two placed shapes have in common, for each pair
    // the board could not hold apart by their boxes, and how far apart they are
    for (x, y) in a
        .asked
        .iter()
        .filter_map(|(i, j)| a.links.get(*i).zip(a.links.get(*j)))
    {
        let (qx, qy) = (quoted(&x.name), quoted(&y.name));
        push_line(
            s,
            format_args!("xs, ys = BODIES(occs[{qx}]), BODIES(occs[{qy}])"),
        );
        push_line(
            s,
            format_args!(
                "R({}, COMMON(xs, ys))",
                quoted(&format!("common.{}.{}", x.name, y.name))
            ),
        );
        push_line(
            s,
            format_args!(
                "R({}, APART(xs, ys))",
                quoted(&format!("distance.{}.{}", x.name, y.name))
            ),
        );
    }
    // a sub-assembly's own pairs, through its link, where this assembly stands it
    for (n, x, y) in a.nested.iter().filter_map(|p| {
        let l = a.links.get(p.link)?;
        Some((&l.name, &p.a_sub, &p.b_sub))
    }) {
        let key = format!(
            "{n}.{}.{}",
            x.trim_end_matches('.'),
            y.trim_end_matches('.')
        );
        push_line(
            s,
            format_args!(
                "xs, ys = BODIES(WALK(occs[{}], {})), BODIES(WALK(occs[{}], {}))",
                quoted(n),
                quoted(x),
                quoted(n),
                quoted(y)
            ),
        );
        push_line(
            s,
            format_args!("R({}, COMMON(xs, ys))", quoted(&format!("common.{key}"))),
        );
        push_line(
            s,
            format_args!("R({}, APART(xs, ys))", quoted(&format!("distance.{key}"))),
        );
    }
    // the drawing's objects as the loop asks after them: none emitted (W0007)
    let d = &a.drawing;
    let drawn = d
        .pages
        .iter()
        .map(|p| &p.name)
        .chain(d.groups.iter().map(|g| &g.name))
        .chain(d.views.iter().map(|v| &v.name))
        .chain(d.dims.iter().map(|m| &m.name))
        .chain(d.balloons.iter().map(|b| &b.name))
        .chain(d.tables.iter().map(|t| &t.name))
        .chain(d.marks.iter().map(|m| &m.name));
    for name in drawn {
        push_line(
            s,
            format_args!(
                "R({}, {})",
                quoted(&format!("drawing.{name}.state")),
                quoted(NOT_EMITTED)
            ),
        );
    }
    Ok(w)
}
