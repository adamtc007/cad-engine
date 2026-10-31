# The spike (T5.3 step 2): the plate's pad and hole written by hand in
# Fusion's API, sent through cad-transport, and its facts printed as RESULT
# lines the way cad-freecad's scripts print theirs. The plate: a 40 x 20 mm
# rectangle padded 10 mm, and a 10 mm hole through it at (12, 10). Fusion's
# API works in centimetres: every length below is in cm, and the facts are
# printed in Fusion's own units and named so (`_cm`, `_cm3`); converting them
# is the decoder's, not the script's. `OUT`, the directory the STEP is
# written to, is set by whoever sends the script, ahead of it.
P = adsk.core.Point3D.create
V = adsk.core.ValueInput.createByReal
design.designType = adsk.fusion.DesignTypes.ParametricDesignType
xy = root.xYConstructionPlane
extrudes = root.features.extrudeFeatures

# pad: the outline, padded 1 cm
outline = root.sketches.add(xy)
outline.name = "outline"
outline.sketchCurves.sketchLines.addTwoPointRectangle(P(0, 0, 0), P(4, 2, 0))
i = extrudes.createInput(outline.profiles.item(0), adsk.fusion.FeatureOperations.NewBodyFeatureOperation)
i.setDistanceExtent(False, V(1))
pad = extrudes.add(i)
pad.name = "pad"

# hole: a 0.5 cm circle at (1.2, 1.0), cut through all
bore = root.sketches.add(xy)
bore.name = "bore"
bore.sketchCurves.sketchCircles.addByCenterRadius(P(1.2, 1.0, 0), 0.5)
i = extrudes.createInput(bore.profiles.item(0), adsk.fusion.FeatureOperations.CutFeatureOperation)
i.setAllExtent(adsk.fusion.ExtentDirections.PositiveExtentDirection)
hole = extrudes.add(i)
hole.name = "hole"

def R(k, v):
    print(f"RESULT {k}={v}", flush=True)

def body_facts(key, b):
    loops = sum(f.loops.count for f in b.faces)
    shells = sum(l.shells.count for l in b.lumps)
    # isValid is whether the reference still points at something, at most, not
    # the geometry (T5 rulings on cad-core-034-R2, ruling 1): named for that
    R(f"{key}.reference_live", b.isValid)
    R(f"{key}.isSolid", b.isSolid)
    R(f"{key}.shells_closed", all(s.isClosed for s in b.shells))
    R(f"{key}.vertices", b.vertices.count)
    R(f"{key}.edges", b.edges.count)
    R(f"{key}.faces", b.faces.count)
    R(f"{key}.loops", loops)
    R(f"{key}.shells", shells)
    R(f"{key}.lumps", b.lumps.count)
    R(f"{key}.volume_cm3", repr(b.volume))
    R(f"{key}.surfaces", " ".join(str(f.geometry.surfaceType) for f in b.faces))
    # an edge with no vertex of its own (a ring), as the B-rep has it
    R(f"{key}.rings", sum(1 for e in b.edges if e.startVertex is None))

R("fusion.version", app.version)
# each step's body, the timeline rolled back to just after it
timeline = design.timeline
for feature in (pad, hole):
    timeline.markerPosition = feature.timelineObject.index + 1
    R(f"feature.{feature.name}.bodies", root.bRepBodies.count)
    if root.bRepBodies.count:
        body_facts(f"feature.{feature.name}", root.bRepBodies.item(0))
timeline.moveToEnd()
R("body.count", root.bRepBodies.count)
body = root.bRepBodies.item(0)
body.name = "Part"
body_facts("body", body)
bb = body.boundingBox
R("body.bounds_cm", f"{bb.minPoint.x!r},{bb.minPoint.y!r},{bb.minPoint.z!r},{bb.maxPoint.x!r},{bb.maxPoint.y!r},{bb.maxPoint.z!r}")
step = f"{OUT}/Part.step"
options = design.exportManager.createSTEPExportOptions(step, root)
R("step.written", design.exportManager.execute(options))
R("step.path", step)
R("done", True)
