# Written by cad-engine from a .cad design: do not edit; edit the design and build again.
# The script decides nothing (Law 3): every name, number and choice in it was fixed before it was written.
import FreeCAD as App, Part, Sketcher, Import
App.ParamGet('User parameter:BaseApp/Preferences/Document').SetBool('CreateBackupFiles', False)
_facts = open("out/Plate.facts", 'w')
V = App.Vector
# The part: one object or one property per line, in the design's history order.
doc = App.newDocument('rt')
body = doc.addObject('PartDesign::Body', 'Plate')
xy = [f for f in body.Origin.OriginFeatures if f.Role == 'XY_Plane'][0]
# What the facts below are read from, filled as each is made: sketches, datums, pages, view groups,
# views, dimensions, balloons and tables.
bodies = [body]
ops = []
sk = []
dm = []
pg = []
gr = []
vw = []
views = {}
dd = []
bl = []
tb = []
s = body.newObject('Sketcher::SketchObject', 'outline')
s.AttachmentSupport = (xy, [''])
s.MapMode = 'FlatFace'
s.AttachmentOffset = App.Placement(V(0.0,0.0,0.0), App.Rotation(V(1.0,0.0,0.0), V(0.0,1.0,0.0), V(0.0,0.0,1.0), 'ZXY'))
s.addGeometry(Part.LineSegment(V(0.0,0.0,0),V(40.0,0.0,0)), False)
s.addGeometry(Part.LineSegment(V(40.0,0.0,0),V(40.0,20.0,0)), False)
s.addGeometry(Part.LineSegment(V(40.0,20.0,0),V(0.0,20.0,0)), False)
s.addGeometry(Part.LineSegment(V(0.0,20.0,0),V(0.0,0.0,0)), False)
s.addConstraint(Sketcher.Constraint('Coincident',0,2,1,1))
s.addConstraint(Sketcher.Constraint('Coincident',1,2,2,1))
s.addConstraint(Sketcher.Constraint('Coincident',2,2,3,1))
s.addConstraint(Sketcher.Constraint('Coincident',3,2,0,1))
s.addConstraint(Sketcher.Constraint('Horizontal',0))
s.addConstraint(Sketcher.Constraint('Horizontal',2))
s.addConstraint(Sketcher.Constraint('Vertical',1))
s.addConstraint(Sketcher.Constraint('Vertical',3))
s.addConstraint(Sketcher.Constraint('Coincident',-1,1,0,1))
s.addConstraint(Sketcher.Constraint('DistanceX',0,40.0))
s.addConstraint(Sketcher.Constraint('DistanceY',1,20.0))
sk.append(s)
f = body.newObject('PartDesign::Pad', 'pad')
f.Profile = sk[0]
f.Length = 10.0
s = body.newObject('Sketcher::SketchObject', 'bore')
s.AttachmentSupport = (xy, [''])
s.MapMode = 'FlatFace'
s.AttachmentOffset = App.Placement(V(0.0,0.0,10.0), App.Rotation(V(1.0,0.0,0.0), V(0.0,1.0,0.0), V(0.0,0.0,1.0), 'ZXY'))
s.addGeometry(Part.Circle(V(12.0,10.0,0),V(0,0,1),5.0), False)
s.addConstraint(Sketcher.Constraint('Diameter',0,10.0))
s.addConstraint(Sketcher.Constraint('DistanceX',-1,1,0,3,12.0))
s.addConstraint(Sketcher.Constraint('DistanceY',-1,1,0,3,10.0))
sk.append(s)
f = body.newObject('PartDesign::Pocket', 'hole')
f.Profile = sk[1]
f.Type = 'ThroughAll'
full = [doc.getObject('pad'), doc.getObject('hole')]
tools = []
chk = [doc.getObject('pad'), doc.getObject('hole')]
doc.recompute()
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
doc.saveAs("out/Plate.FCStd")
Import.export([doc.getObject('pad'), doc.getObject('hole')], "out/Plate.step")
R('done', True)
