//! The assembly's document on Fusion (T5.5 box 1): occurrences in one design,
//! each part a component built from its own program by the same script its own
//! build sent (read back from the part's directory, so a part's facts in the
//! assembly are the facts it has alone), each placed by the transform the board
//! solved. Fusion's joints are not used: a placement is a number the board owns
//! (Law 3: the script is transport; the mates were solved before it was written).
//! A sub-assembly is its own script run in a component of its own, one level down.

use cad_board::api::core::Hash;
use cad_document::api::assembly::{Assembly, LinkTarget, PlaceholderShape};
use cad_document::api::kernel::NOT_EMITTED;
use std::path::Path;

use super::{Unemittable, push_line, quoted};

/// The file a part's own build left the script it sent in, beside its STEPs.
const SENT: &str = "sent.py";

/// What the assembly's script needs from Fusion, and the report under the
/// `Kernel` trait's keys: `assembly.links`, `link.<l>.{state,bbox,volume}`,
/// `common.<a>.<b>` and `distance.<a>.<b>`. Lengths in centimetres in, millimetres out.
const HELPERS: &str = r#"
import math, os, time
LAPS = {}
def LAP(k, t0):
    LAPS[k] = LAPS.get(k, 0.0) + time.perf_counter() - t0
def R(k, v):
    print(f"RESULT {globals().get('PFX', '')}{k}={v}", flush=True)
def MOVE(at, axis, deg):
    m = adsk.core.Matrix3D.create()
    if deg != 0.0 and (axis[0] or axis[1] or axis[2]):
        m.setToRotation(math.radians(deg), V3(*axis), P(0.0, 0.0, 0.0))
    m.translation = V3(*at)
    return m
def PLACED(o, m):
    t0 = time.perf_counter()
    n = root.occurrences.addExistingComponent(o.component, m)
    o.deleteMe()
    LAP("place", t0)
    return n
def PART(k, comp):
    ns = {"adsk": adsk, "app": app, "doc": doc, "design": design, "root": comp,
          "PFX": globals().get("PFX", "") + f"part.{k}.", "OUT_AS": f"{OUT}/part-{k}"}
    kept = f"{CACHE}/{KEYS[k]}.smt"
    if LEAF[k] and os.path.exists(kept):
        # built before in this run: its bodies, not its history (the file is in
        # millimetres and read as centimetres)
        t0 = time.perf_counter()
        m = adsk.core.Matrix3D.create()
        for i in range(3):
            m.setCell(i, i, 0.1)
        bf = comp.features.baseFeatures.add()
        bf.startEdit()
        for b in tm.createFromFile(kept):
            tm.transform(b, m)
            comp.bRepBodies.add(b, bf)
        bf.finishEdit()
        LAP("reused", t0)
        return
    os.makedirs(ns["OUT_AS"], exist_ok=True)
    t0 = time.perf_counter()
    exec(compile(SRC[k], f"<part {k}>", "exec"), ns)
    LAP("parts", t0)
    if LEAF[k] and comp.bRepBodies.count:
        t0 = time.perf_counter()
        tmp = kept[:-4] + ".tmp.smt"
        design.exportManager.execute(design.exportManager.createSMTExportOptions(tmp, comp))
        os.replace(tmp, kept)
        LAP("kept", t0)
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
    t0 = time.perf_counter()
    total = 0.0
    for x in xs:
        for y in ys:
            a, b = tm.copy(x), tm.copy(y)
            if tm.booleanOperation(a, b, adsk.fusion.BooleanTypes.IntersectionBooleanType):
                total += a.volume
    LAP("common", t0)
    return round(total * 1000.0, 4)
def APART(xs, ys):
    # measured on copies: a sub-assembly's bodies are proxies in its component's
    # context, which the measure refuses; a copy is geometry in that same space
    t0 = time.perf_counter()
    cx, cy = [tm.copy(x) for x in xs], [tm.copy(y) for y in ys]
    d = round(min(app.measureManager.measureMinimumDistance(x, y).value for x in cx for y in cy) * 10.0, 4)
    LAP("apart", t0)
    return d
"#;

/// The script that makes the assembly's document in the design it is run in.
/// The parts' scripts are read from `out`, under the directory their
/// documents are named in.
pub(crate) fn assembly_script(
    a: &Assembly,
    out: &Path,
    cache: &Path,
) -> Result<String, Unemittable> {
    let mut sources = Vec::with_capacity(a.parts.len());
    // each part's key: the hash of its script with the directory it was written
    // in taken out, so the same content in another variant's directory is one
    // part; and whether it is a body (kept for the run) or a sub-assembly
    let mut keys = Vec::with_capacity(a.parts.len());
    for p in &a.parts {
        let dir = Path::new(&p.document).parent().unwrap_or(Path::new(""));
        let at = out.join(dir).join(SENT);
        let text = std::fs::read_to_string(&at).map_err(|e| {
            Unemittable::new(
                &a.name,
                format!("no script of the part in {}: {e}", at.display()),
            )
        })?;
        let here = out.join(dir);
        let mut bare = text.replace(&here.to_string_lossy().into_owned(), "");
        if let Ok(c) = here.canonicalize() {
            bare = bare.replace(&c.to_string_lossy().into_owned(), "");
        }
        keys.push((Hash::of(bare.as_bytes()).hex(), !text.contains("\nSRC = [")));
        sources.push(text);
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
    push_line(
        s,
        format_args!("CACHE = {}", quoted(&cache.to_string_lossy())),
    );
    let hexes: Vec<String> = keys.iter().map(|(k, _)| quoted(k)).collect();
    push_line(s, format_args!("KEYS = [{}]", hexes.join(", ")));
    let leaves: Vec<&str> = keys
        .iter()
        .map(|(_, leaf)| if *leaf { "True" } else { "False" })
        .collect();
    push_line(s, format_args!("LEAF = [{}]", leaves.join(", ")));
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
    push_line(s, format_args!("T_LINKS = time.perf_counter()"));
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
                "R({}, \"{{}},{{}},{{}}\".format(sum(b.faces.count for b in bs), sum(b.edges.count for b in bs), sum(b.vertices.count for b in bs)))",
                quoted(&format!("link.{n}.topology"))
            ),
        );
        push_line(
            s,
            format_args!(
                "R({}, round(sum(b.volume for b in bs) * 1000.0, 4))",
                quoted(&format!("link.{n}.volume"))
            ),
        );
    }
    // the top document's bodies as a STEP, for the loop to read through cad-inspect
    // (a sub-assembly is inside its parent's, so it writes none)
    push_line(s, format_args!("if not globals().get(\"PFX\"):"));
    push_line(s, format_args!("    t0 = time.perf_counter()"));
    push_line(
        s,
        format_args!(
            "    R(\"assembly.step_written\", design.exportManager.execute(design.exportManager.createSTEPExportOptions(f\"{{OUT}}/{}.step\", root)))",
            a.name.replace(['\\', '"', '{', '}'], "_")
        ),
    );
    push_line(s, format_args!("    LAP(\"step\", t0)"));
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
    // where the request's seconds went, informational (never compared): the parts
    // built, the occurrences placed, the facts of the links, interference, distance
    push_line(
        s,
        format_args!(
            "LAPS[\"links\"] = time.perf_counter() - T_LINKS - LAPS.get(\"common\", 0.0) - LAPS.get(\"apart\", 0.0)"
        ),
    );
    push_line(
        s,
        format_args!("for k, v in sorted(LAPS.items()): R(f\"seconds.{{k}}\", round(v, 2))"),
    );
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
