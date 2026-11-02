# The schema probe, sent through cad-transport (T5.3 step 1): Fusion's
# version, and for each API type the emitter will set or read, its
# properties, each with the first line of its documentation (which names
# its type). Printed as one RESULT line; the client writes it to
# substrate/fusion-<version>.json, as cad-freecad's probe does FreeCAD's.
import json
TYPES = [
    "adsk.fusion.Design", "adsk.fusion.Component", "adsk.fusion.Sketches", "adsk.fusion.Sketch",
    "adsk.fusion.SketchCurves", "adsk.fusion.SketchLines", "adsk.fusion.SketchCircles",
    "adsk.fusion.Profiles", "adsk.fusion.Profile", "adsk.fusion.Features",
    "adsk.fusion.ExtrudeFeatures", "adsk.fusion.ExtrudeFeatureInput", "adsk.fusion.ExtrudeFeature",
    "adsk.fusion.HoleFeatures", "adsk.fusion.HoleFeatureInput", "adsk.fusion.HoleFeature",
    "adsk.fusion.BRepBodies", "adsk.fusion.BRepBody", "adsk.fusion.BRepLump", "adsk.fusion.BRepShell",
    "adsk.fusion.BRepFace", "adsk.fusion.BRepLoop", "adsk.fusion.BRepEdge", "adsk.fusion.BRepVertex",
    "adsk.fusion.PhysicalProperties", "adsk.fusion.ExportManager", "adsk.fusion.STEPExportOptions",
    "adsk.fusion.ConstructionPlane", "adsk.core.ValueInput", "adsk.core.Point3D",
    "adsk.core.BoundingBox3D", "adsk.core.Application",
    # the names the scripts use that the first probe (T5.1) did not pin: the
    # assembly path and the cut/pad directions came after it (cad-core-036-R5)
    "adsk.core.Matrix3D", "adsk.core.ObjectCollection", "adsk.core.Vector3D",
    "adsk.fusion.TemporaryBRepManager", "adsk.fusion.BooleanTypes", "adsk.fusion.DesignTypes",
    "adsk.fusion.DimensionOrientations", "adsk.fusion.ExtentDirections",
    "adsk.fusion.FeatureOperations", "adsk.fusion.PatternDistanceType",
    "adsk.fusion.DistanceExtentDefinition", "adsk.core.Curve3DTypes", "adsk.core.SurfaceTypes",
    # and the add-in's own
    "adsk.core.CustomEventHandler", "adsk.core.DocumentTypes",
]
def resolve(path):
    mod, _, name = path.rpartition(".")
    return getattr(__import__(mod, fromlist=[name]), name, None)
types = {}
for path in TYPES:
    cls = resolve(path)
    if cls is None:
        types[path] = None
        continue
    members = {}
    for n in sorted(dir(cls)):
        if n.startswith("_") or n in ("thisown", "this"):
            continue
        a = getattr(cls, n, None)
        kind = "property" if isinstance(a, property) else "method" if callable(a) else "value"
        doc = ((getattr(a, "__doc__", None) or "").strip().splitlines() or [""])[0]
        members[n] = f"{kind}: {doc}"
    types[path] = members
print("RESULT probe=" + json.dumps({"fusion": app.version, "types": types}, sort_keys=True))
