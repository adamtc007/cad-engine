import FreeCAD as App, Part, Sketcher, Import
V = App.Vector
doc = App.newDocument('rt')
body = doc.addObject('PartDesign::Body', 'Plate')
xy = [f for f in body.Origin.OriginFeatures if f.Role == 'XY_Plane'][0]
sk = []
s = body.newObject('Sketcher::SketchObject', 'outline')
s.AttachmentSupport = (xy, [''])
s.MapMode = 'FlatFace'
s.AttachmentOffset = App.Placement(V(0,0,0.0), App.Rotation())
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
s = body.newObject('Sketcher::SketchObject', 'bore')
s.AttachmentSupport = (xy, [''])
s.MapMode = 'FlatFace'
s.AttachmentOffset = App.Placement(V(0,0,10.0), App.Rotation())
s.addGeometry(Part.Circle(V(12.0,10.0,0),V(0,0,1),5.0), False)
s.addConstraint(Sketcher.Constraint('Diameter',0,10.0))
s.addConstraint(Sketcher.Constraint('DistanceX',-1,1,0,3,12.0))
s.addConstraint(Sketcher.Constraint('DistanceY',-1,1,0,3,10.0))
sk.append(s)
f = body.newObject('PartDesign::Pad', 'pad')
f.Profile = sk[0]
f.Length = 10.0
f = body.newObject('PartDesign::Pocket', 'hole')
f.Profile = sk[1]
f.Type = 'ThroughAll'
doc.recompute()
def R(k, v): print(f"RESULT {k}={v}", flush=True)
for s in sk:
    R(f"sketch.{s.Name}.solve", s.solve())
    R(f"sketch.{s.Name}.fully_constrained", bool(s.FullyConstrained))
    R(f"sketch.{s.Name}.dof", s.DoF)
for o in body.Group:
    if o.TypeId.startswith('PartDesign::') and hasattr(o, 'Shape'):
        bad = [x for x in o.State if x in ("Invalid", "Error", "Touched")]
        R(f"feature.{o.Name}.state", "|".join(bad) or "ok")
        sh = o.Shape
        R(f"feature.{o.Name}.vertices", len(sh.Vertexes))
        R(f"feature.{o.Name}.edges", len(sh.Edges))
        R(f"feature.{o.Name}.faces", len(sh.Faces))
        R(f"feature.{o.Name}.wires", len(sh.Wires))
        R(f"feature.{o.Name}.shells", len(sh.Shells))
        R(f"feature.{o.Name}.solids", len(sh.Solids))
v = App.Version()
R("kernel.version", f"{v[0]}.{v[1]}.{v[2]}")
shp = body.Shape
R("body.valid", shp.isValid())
R("body.solids", len(shp.Solids))
R("body.volume", round(shp.Volume, 4))
bb = shp.BoundBox
R("body.bbox", f"{bb.XLength:.4f},{bb.YLength:.4f},{bb.ZLength:.4f}")
doc.saveAs("out/Plate.FCStd")
Import.export([body], "out/Plate.step")
R('done', True)
