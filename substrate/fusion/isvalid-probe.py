# What BRepBody.isValid says (T5.4 step 1; cad-core-011 OQ1). Sent through
# cad-transport. For each body: a valid one, self-intersecting ones,
# zero-thickness ones, and a reference to a deleted body. A way of making
# one that Fusion refuses is reported as that way's fact, not raised. Prints
# what Fusion says; it concludes nothing.
import adsk.core, adsk.fusion, traceback
P = adsk.core.Point3D.create
V = adsk.core.ValueInput
tb = adsk.fusion.TemporaryBRepManager.get()

print("DOC BRepBody.isValid =", adsk.fusion.BRepBody.isValid.__doc__)
print("DOC core.Base.isValid =", getattr(adsk.core.Base, "isValid").__doc__ if hasattr(adsk.core.Base, "isValid") else None)
print("DOC BRepBody.isSolid =", adsk.fusion.BRepBody.isSolid.__doc__)
print("DOC Feature.healthState =", adsk.fusion.ExtrudeFeature.healthState.__doc__)
print("MEMBERS with check/valid/heal =", sorted(n for c in (adsk.fusion.BRepBody, adsk.fusion.TemporaryBRepManager, adsk.fusion.Design) for n in dir(c) if any(w in n.lower() for w in ("check", "valid", "heal", "repair"))))

def body_facts(b):
    d = {"isValid": b.isValid, "isSolid": b.isSolid, "isTemporary": b.isTemporary}
    if not b.isValid:
        return d
    d.update(volume_cm3=b.volume, lumps=b.lumps.count, shells=b.shells.count, faces=b.faces.count, edges=b.edges.count, vertices=b.vertices.count)
    d["shell.isClosed"] = [s.isClosed for s in b.shells]
    d["shell.isVoid"] = [s.isVoid for s in b.shells]
    d["face.isValid"] = sorted(set(f.isValid for f in b.faces))
    return d

def report(name, comp, feature=None):
    bodies = list(comp.bRepBodies)
    health = None
    if feature is not None:
        health = (str(feature.healthState), feature.errorOrWarningMessage)
    print("CASE", name, "health=", health, "bodies=", len(bodies))
    for b in bodies:
        print("  BODY", b.name, body_facts(b))

def fresh(name):
    occ = root.occurrences.addNewComponent(adsk.core.Matrix3D.create())
    occ.component.name = name
    return occ.component

def attempt(name, fn):
    comp = fresh(name)
    try:
        fn(name, comp)
    except Exception as e:
        print("CASE", name, "REFUSED", type(e).__name__, str(e).strip().splitlines()[0] if str(e).strip() else "")

def rect(comp, x0, y0, x1, y1, plane=None):
    s = comp.sketches.add(plane or comp.xYConstructionPlane)
    s.sketchCurves.sketchLines.addTwoPointRectangle(P(x0, y0, 0), P(x1, y1, 0))
    return s

def extrude(comp, profile, d, op=adsk.fusion.FeatureOperations.NewBodyFeatureOperation, solid=True):
    i = comp.features.extrudeFeatures.createInput(profile, op)
    i.setDistanceExtent(False, V.createByReal(d))
    i.isSolid = solid
    return comp.features.extrudeFeatures.add(i)

def add_temp(comp, temp):
    bf = comp.features.baseFeatures.add()
    bf.startEdit()
    comp.bRepBodies.add(temp, bf)
    bf.finishEdit()
    return bf

# --- valid
def valid_box(name, c):
    f = extrude(c, rect(c, 0, 0, 4, 2).profiles.item(0), 1.0)
    report(name, c, f)
attempt("valid.box", valid_box)

# --- a reference to a deleted body: what the documentation line describes
def deleted(name, c):
    f = extrude(c, rect(c, 0, 0, 4, 2).profiles.item(0), 1.0)
    b = c.bRepBodies.item(0)
    before = b.isValid
    c.features.removeFeatures.add(b)
    print("CASE", name, "before=", before, "after_remove=", b.isValid, "bodies_left=", c.bRepBodies.count)
attempt("reference.deleted", deleted)

def undone(name, c):
    f = extrude(c, rect(c, 0, 0, 4, 2).profiles.item(0), 1.0)
    b = c.bRepBodies.item(0)
    before = b.isValid
    f.deleteMe()
    print("CASE", name, "before=", before, "after_feature_delete=", b.isValid, "bodies_left=", c.bRepBodies.count)
attempt("reference.feature_deleted", undone)

# --- self-intersecting
def bowtie(z):
    pts = [P(0, 0, z), P(2, 2, z), P(2, 0, z), P(0, 2, z)]
    return [adsk.core.Line3D.create(pts[k], pts[(k + 1) % 4]) for k in range(4)]

def bowtie_sketch(name, c):
    s = c.sketches.add(c.xYConstructionPlane)
    pts = [P(0, 0, 0), P(2, 2, 0), P(2, 0, 0), P(0, 2, 0)]
    for k in range(4):
        s.sketchCurves.sketchLines.addByTwoPoints(pts[k], pts[(k + 1) % 4])
    print("CASE", name, "profiles=", s.profiles.count)
    f = extrude(c, s.profiles.item(0), 1.0)
    report(name, c, f)
attempt("self.bowtie_sketch_extrude", bowtie_sketch)

def bowtie_ruled(name, c):
    w0, _ = tb.createWireFromCurves(bowtie(0), True)
    w1, _ = tb.createWireFromCurves(bowtie(1), True)
    t = tb.createRuledSurface(w0.wires.item(0), w1.wires.item(0))
    print("CASE", name, "temp", body_facts(t))
    add_temp(c, t)
    report(name, c)
attempt("self.bowtie_ruled_sheet", bowtie_ruled)

def sweep_tight(name, c):
    # a radius-1.5 circle swept round a radius-0.2 bend: the sweep folds through itself
    s = c.sketches.add(c.xYConstructionPlane)
    arc = s.sketchCurves.sketchArcs.addByCenterStartSweep(P(5, 0.2, 0), P(5, 0, 0), 3.14159265358979)
    a = s.sketchCurves.sketchLines.addByTwoPoints(P(0, 0, 0), arc.startSketchPoint)
    s.sketchCurves.sketchLines.addByTwoPoints(arc.endSketchPoint, P(0, 0.4, 0))
    path = c.features.createPath(a)
    print("CASE", name, "path_curves=", path.count)
    ps = c.sketches.add(c.yZConstructionPlane)
    ps.sketchCurves.sketchCircles.addByCenterRadius(P(0, 0, 0), 1.5)
    i = c.features.sweepFeatures.createInput(ps.profiles.item(0), path, adsk.fusion.FeatureOperations.NewBodyFeatureOperation)
    f = c.features.sweepFeatures.add(i)
    report(name, c, f)
attempt("self.sweep_tight_bend", sweep_tight)

def helix_tight(name, c):
    h = tb.createHelixWire(P(0, 0, 0), adsk.core.Vector3D.create(0, 0, 1), P(1, 0, 0), 0.1, 5, 0)
    h2 = tb.createHelixWire(P(0, 0, 0), adsk.core.Vector3D.create(0, 0, 1), P(1, 0, 1), 0.1, 5, 0)
    t = tb.createRuledSurface(h.wires.item(0), h2.wires.item(0))
    print("CASE", name, "temp", body_facts(t))
    add_temp(c, t)
    report(name, c)
attempt("self.helix_ruled_overlap", helix_tight)

def spindle_torus(name, c):
    # minor radius past the major: the surface passes through itself at the axis
    t = tb.createTorus(P(0, 0, 0), adsk.core.Vector3D.create(0, 0, 1), 0.5, 1.0)
    print("CASE", name, "temp", body_facts(t))
    add_temp(c, t)
    report(name, c)
attempt("self.spindle_torus", spindle_torus)

def bowtie_step():
    # a prism on a bow-tie, written by hand: no kernel vouches for this file
    base = [(0, 0), (20, 20), (20, 0), (0, 20)]
    L, n = [], [0]
    def e(t):
        n[0] += 1
        L.append("#%d=%s;" % (n[0], t))
        return n[0]
    pt = lambda x, y, z: e("CARTESIAN_POINT('',(%g,%g,%g))" % (x, y, z))
    dr = lambda x, y, z: e("DIRECTION('',(%g,%g,%g))" % (x, y, z))
    def plane(o, nrm, ref):
        return e("PLANE('',#%d)" % e("AXIS2_PLACEMENT_3D('',#%d,#%d,#%d)" % (pt(*o), dr(*nrm), dr(*ref))))
    v = {}
    for z in (0, 10):
        for k, (x, y) in enumerate(base):
            v[(k, z)] = e("VERTEX_POINT('',#%d)" % pt(x, y, z))
    def edge(a, b):
        d = (b[0] - a[0], b[1] - a[1], b[2] - a[2])
        ln = sum(c * c for c in d) ** 0.5
        vec = e("VECTOR('',#%d,%g)" % (dr(d[0] / ln, d[1] / ln, d[2] / ln), ln))
        return e("LINE('',#%d,#%d)" % (pt(*a), vec))
    xyz = lambda k, z: (base[k][0], base[k][1], z)
    ec = {}
    for k in range(4):
        m = (k + 1) % 4
        for z in (0, 10):
            ec[("h", k, z)] = e("EDGE_CURVE('',#%d,#%d,#%d,.T.)" % (v[(k, z)], v[(m, z)], edge(xyz(k, z), xyz(m, z))))
        ec[("v", k)] = e("EDGE_CURVE('',#%d,#%d,#%d,.T.)" % (v[(k, 0)], v[(k, 10)], edge(xyz(k, 0), xyz(k, 10))))
    def face(items, surf):
        oes = ",".join("#%d" % e("ORIENTED_EDGE('',*,*,#%d,%s)" % (i, ".T." if f else ".F.")) for i, f in items)
        loop = e("EDGE_LOOP('',(%s))" % oes)
        bound = e("FACE_OUTER_BOUND('',#%d,.T.)" % loop)
        return e("ADVANCED_FACE('',(#%d),#%d,.T.)" % (bound, surf))
    fs = [face([(ec[("h", k, 10)], True) for k in range(4)], plane((0, 0, 10), (0, 0, 1), (1, 0, 0))),
          face([(ec[("h", k, 0)], False) for k in reversed(range(4))], plane((0, 0, 0), (0, 0, -1), (1, 0, 0)))]
    for k in range(4):
        m = (k + 1) % 4
        d = (base[m][0] - base[k][0], base[m][1] - base[k][1])
        ln = (d[0] ** 2 + d[1] ** 2) ** 0.5
        items = [(ec[("h", k, 0)], True), (ec[("v", m)], True), (ec[("h", k, 10)], False), (ec[("v", k)], False)]
        fs.append(face(items, plane(xyz(k, 0), (d[1] / ln, -d[0] / ln, 0), (d[0] / ln, d[1] / ln, 0))))
    shell = e("CLOSED_SHELL('',(%s))" % ",".join("#%d" % f for f in fs))
    brep = e("MANIFOLD_SOLID_BREP('bowtie',#%d)" % shell)
    ctx = e("(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#%d))GLOBAL_UNIT_ASSIGNED_CONTEXT((#%d,#%d,#%d))REPRESENTATION_CONTEXT('',''))" % (
        e("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),#%d,'','')" % (n[0] + 2)), n[0] + 2, n[0] + 3, n[0] + 4))
    e("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))")
    e("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))")
    e("(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())")
    srep = e("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#%d),#%d)" % (brep, ctx))
    appc = e("APPLICATION_CONTEXT('')")
    prod = e("PRODUCT('bowtie','bowtie','',(#%d))" % e("PRODUCT_CONTEXT('',#%d,'mechanical')" % appc))
    pdf = e("PRODUCT_DEFINITION_FORMATION('','',#%d)" % prod)
    pd = e("PRODUCT_DEFINITION('design','',#%d,#%d)" % (pdf, e("PRODUCT_DEFINITION_CONTEXT('',#%d,'design')" % appc)))
    e("SHAPE_DEFINITION_REPRESENTATION(#%d,#%d)" % (e("PRODUCT_DEFINITION_SHAPE('','',#%d)" % pd), srep))
    return "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('bowtie','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n" + "\n".join(L) + "\nENDSEC;\nEND-ISO-10303-21;\n"

def step_cases():
    import os, tempfile
    d = tempfile.mkdtemp(prefix="cad-isvalid-")
    path = os.path.join(d, "bowtie.step")
    with open(path, "w") as f:
        f.write(bowtie_step())
    def temp_read(name, c):
        got = tb.createFromFile(path)
        print("CASE", name, "temp_bodies=", got.count)
        for k in range(got.count):
            print("  TEMP", body_facts(got.item(k)))
    attempt("self.bowtie_step_temp", temp_read)
    def imported(name, c):
        o = app.importManager.createSTEPImportOptions(path)
        app.importManager.importToTarget(o, c)
        print("CASE", name, "occurrences=", c.occurrences.count)
        report(name, c)
        for occ in c.allOccurrences:
            report(name + "/" + occ.component.name, occ.component)
    attempt("self.bowtie_step_import", imported)
    os.remove(path)
    os.rmdir(d)
step_cases()

# --- a feature that fails on regeneration, its script having run to its end
def broken_feature(name, c):
    e1 = extrude(c, rect(c, 0, 0, 2, 2).profiles.item(0), 2.0)
    b = c.bRepBodies.item(0)
    edges = adsk.core.ObjectCollection.create()
    for f in b.faces:
        if abs(f.boundingBox.minPoint.z - 2.0) < 1e-9 and abs(f.boundingBox.maxPoint.z - 2.0) < 1e-9:
            for ed in f.edges:
                edges.add(ed)
    i = c.features.filletFeatures.createInput()
    i.addConstantRadiusEdgeSet(edges, V.createByReal(0.5), False)
    fil = c.features.filletFeatures.add(i)
    report(name + ".before", c, fil)
    held = c.bRepBodies.item(0)
    adsk.fusion.DistanceExtentDefinition.cast(e1.extentOne).distance.value = 0.1
    print("CASE", name, "after_edit extrude health=", str(e1.healthState), repr(e1.errorOrWarningMessage))
    print("CASE", name, "held_reference isValid=", held.isValid)
    report(name + ".after", c, fil)
attempt("feature.fails_on_regeneration", broken_feature)

def impossible_fillet(name, c):
    # a fillet whose radius is edited past what the block can hold
    extrude(c, rect(c, 0, 0, 2, 2).profiles.item(0), 2.0)
    b = c.bRepBodies.item(0)
    edges = adsk.core.ObjectCollection.create()
    edges.add(b.edges.item(0))
    i = c.features.filletFeatures.createInput()
    i.addConstantRadiusEdgeSet(edges, V.createByReal(0.2), False)
    fil = c.features.filletFeatures.add(i)
    report(name + ".before", c, fil)
    held = c.bRepBodies.item(0)
    try:
        adsk.fusion.ConstantRadiusFilletEdgeSet.cast(fil.edgeSets.item(0)).radius.value = 50.0
        print("CASE", name, "edit accepted")
    except Exception as e:
        print("CASE", name, "edit raised", type(e).__name__, str(e).strip().splitlines()[0])
    print("CASE", name, "held_reference isValid=", held.isValid)
    print("CASE", name, "HealthStates", {n: getattr(adsk.fusion.FeatureHealthStates, n) for n in dir(adsk.fusion.FeatureHealthStates) if n.endswith("HealthState")})
    report(name + ".after", c, fil)
attempt("feature.impossible_fillet", impossible_fillet)

# --- zero thickness
def zero_box(name, c):
    o = adsk.core.OrientedBoundingBox3D.create(P(0, 0, 0), adsk.core.Vector3D.create(1, 0, 0), adsk.core.Vector3D.create(0, 1, 0), 2, 2, 0)
    t = tb.createBox(o)
    print("CASE", name, "temp", body_facts(t))
    add_temp(c, t)
    report(name, c)
attempt("zero.box_height_0", zero_box)

def zero_extrude(name, c):
    f = extrude(c, rect(c, 0, 0, 2, 2).profiles.item(0), 0.0)
    report(name, c, f)
attempt("zero.extrude_distance_0", zero_extrude)

def zero_sheet(name, c):
    f = extrude(c, rect(c, 0, 0, 2, 2).profiles.item(0), 1.0, solid=False)
    report(name, c, f)
attempt("zero.open_surface_extrude", zero_sheet)

def zero_edge_join(name, c):
    # two boxes sharing one edge only, joined: a wall of no thickness at the edge
    f1 = extrude(c, rect(c, 0, 0, 1, 1).profiles.item(0), 1.0)
    f2 = extrude(c, rect(c, 1, 1, 2, 2).profiles.item(0), 1.0, adsk.fusion.FeatureOperations.JoinFeatureOperation)
    report(name, c, f2)
attempt("zero.edge_contact_join", zero_edge_join)

def zero_shell(name, c):
    f1 = extrude(c, rect(c, 0, 0, 2, 2).profiles.item(0), 2.0)
    b = c.bRepBodies.item(0)
    ents = adsk.core.ObjectCollection.create()
    ents.add(b)
    i = c.features.shellFeatures.createInput(ents, False)
    i.insideThickness = V.createByReal(0.0)
    f2 = c.features.shellFeatures.add(i)
    report(name, c, f2)
attempt("zero.shell_thickness_0", zero_shell)
print("RESULT probe.fusion=" + app.version)
