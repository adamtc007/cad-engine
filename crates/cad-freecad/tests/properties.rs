//! Tier-2 properties of lowering (V&S "Fuzzing is designed in"; Laws 1 and
//! 3): the generated programs of `cad-vocab/tests/walk`, every prefix of
//! each, checked and lowered twice with no kernel give the same script byte
//! for byte, and the script is dumb transport: no `if`, `for`, `while` or
//! `try` outside the fixed prelude the emitter writes into every script
//! (asserted here by its exact text, so a change to it is a reviewed diff).
//! Here rather than in cad-vocab because it reads the emitted script, which
//! only this crate may name (AGENTS rule 8).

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

#[path = "../../cad-vocab/tests/walk/mod.rs"]
mod walk;

use cad_freecad::api::body_to_python;
use cad_lower::api::lower::lower;
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::collections::BTreeMap;

const SEED: u64 = 20_261_022;
const PARTS: u64 = 200;
const DEPTH: usize = 30;

/// The prelude's lines that branch, as the emitter writes them into every
/// body's script: the XY plane found among the body's origin features, and
/// the report that reads the facts back (with the settings and the drawing's
/// report inside it). Transport by ruling: each is a read, not logic
/// (cad-ref-004 ruling 3).
const XY: &str = "xy = [f for f in body.Origin.OriginFeatures if f.Role == 'XY_Plane'][0]\n";
const REPORT: &str = r##"doc.recompute()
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
R('settings.file', App.ConfigGet('UserParameter'))
R('settings.pinned', App.ParamGet('User parameter:BaseApp/Preferences/CadEngine').GetString('Settings', ''))
R('settings.system', App.ConfigGet('SystemParameter'))
R('settings.system_pinned', App.ParamGet('System parameter:CadEngine').GetString('Settings', ''))
for k, x in pg + gr + vw + dd + bl + tb:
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
"##;

/// The script a source lowers to, or why it does not lower.
fn lowered(src: &str, lexicon: &Lexicon) -> Result<String, String> {
    let rep = check(src, lexicon);
    let body = lower(rep.board(), rep.program()).map_err(|e| format!("{e:?}"))?;
    Ok(body_to_python(&body, "out/Part.FCStd", "out/Part.step"))
}

/// Each line outside the prelude that branches: a word `if`, `for`, `while`
/// or `try` in it.
fn branches(script: &str) -> Result<Vec<String>, String> {
    let once = |s: &str, what: &str| -> Result<String, String> {
        match s.matches(what).count() {
            1 => Ok(s.replacen(what, "", 1)),
            n => Err(format!(
                "the prelude's {} is in the script {n} times",
                what.lines().next().unwrap_or("")
            )),
        }
    };
    let rest = once(&once(script, XY)?, REPORT)?;
    Ok(rest
        .lines()
        .filter(|l| {
            l.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|w| matches!(w, "if" | "for" | "while" | "try"))
        })
        .map(str::to_owned)
        .collect())
}

/// Each prefix of the walk lowered twice: where the two differ or the script
/// branches outside its prelude, and how each prefix fared, counted.
fn lowering_violations(
    seed: u64,
    w: &walk::Walk,
    lexicon: &Lexicon,
    outcome: &mut BTreeMap<String, usize>,
) -> Vec<String> {
    let mut v = Vec::new();
    for n in 1..=w.steps.len() {
        let src = w.prefix(n);
        let (one, two) = (lowered(&src, lexicon), lowered(&src, lexicon));
        if one != two {
            v.push(format!("seed {seed} step {n}: two lowerings differ"));
        }
        match one {
            Ok(script) => {
                *outcome.entry("lowered".to_owned()).or_default() += 1;
                match branches(&script) {
                    Ok(b) if b.is_empty() => {}
                    Ok(b) => v.push(format!("seed {seed} step {n}: branches {b:?}")),
                    Err(e) => v.push(format!("seed {seed} step {n}: {e}")),
                }
            }
            Err(e) => {
                let why = e.split(['(', ' ', '{']).next().unwrap_or("").to_owned();
                *outcome.entry(why).or_default() += 1;
            }
        }
    }
    v
}

#[test]
fn lowering_twice_is_byte_identical_and_the_script_branches_only_in_its_prelude() {
    let lexicon = Lexicon::base().expect("the base lexicon");
    let mut v = Vec::new();
    let mut outcome: BTreeMap<String, usize> = BTreeMap::new();
    // as generated, and drawn on the xy plane throughout: with no kernel a
    // sketch on a face has no frame and a fillet no edges, so only the
    // second lowers far
    let walks = (0..PARTS).flat_map(|k| {
        let seed = SEED + k;
        [
            (seed, walk::part(seed, DEPTH, &lexicon)),
            (seed, walk::part_on_xy(seed, DEPTH, &lexicon)),
        ]
    });
    for (seed, w) in walks {
        v.extend(lowering_violations(seed, &w, &lexicon, &mut outcome));
    }
    eprintln!("tier 2 lowering: {outcome:?}");
    assert!(v.is_empty(), "{}", v.join("\n"));
    assert!(
        outcome.get("lowered").copied().unwrap_or(0) >= 1_000,
        "{outcome:?}"
    );
}

/// Tier 2 lowering at volume (a tranche exit only): as above, for
/// `CAD_TIER2_SECONDS` (600 by default) from seed `CAD_TIER2_SEED`, deeper.
#[test]
#[ignore = "volume run: at a tranche exit only"]
fn volume_generated_programs_lower_deterministically_and_without_branches() {
    let lexicon = Lexicon::base().expect("the base lexicon");
    let secs = std::env::var("CAD_TIER2_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    let base: u64 = std::env::var("CAD_TIER2_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1_000_000);
    let started = std::time::Instant::now();
    let mut v = Vec::new();
    let mut outcome: BTreeMap<String, usize> = BTreeMap::new();
    let (mut programs, mut deepest) = (0_u64, 0_usize);
    while started.elapsed().as_secs() < secs {
        let seed = base + programs / 2;
        let w = if programs.is_multiple_of(2) {
            walk::part(seed, 60, &lexicon)
        } else {
            walk::part_on_xy(seed, 60, &lexicon)
        };
        deepest = deepest.max(w.steps.len());
        v.extend(lowering_violations(seed, &w, &lexicon, &mut outcome));
        programs += 1;
    }
    eprintln!(
        "tier 2 lowering volume: {secs} s from seed {base}: {programs} programs, deepest {deepest}; {outcome:?}; {} violations",
        v.len()
    );
    assert!(v.is_empty(), "{}", v.join("\n"));
}
