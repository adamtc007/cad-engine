//! The boundary representation the data section carries, resolved: the
//! solids (`MANIFOLD_SOLID_BREP`, `BREP_WITH_VOIDS`), their shells, faces
//! (`ADVANCED_FACE`, `FACE_SURFACE`, `ORIENTED_FACE`), bounds (`FACE_BOUND`,
//! `FACE_OUTER_BOUND`, an `EDGE_LOOP` or a `VERTEX_LOOP`), the edges each
//! loop uses (`ORIENTED_EDGE` of an `EDGE_CURVE`) and their vertices
//! (`VERTEX_POINT`); the geometry of the curves (`LINE`, `CIRCLE`,
//! `ELLIPSE`, a `SURFACE_CURVE`'s or `SEAM_CURVE`'s own curve) and surfaces
//! (`PLANE`, `CYLINDRICAL_SURFACE`, `CONICAL_SURFACE`, `SPHERICAL_SURFACE`,
//! `TOROIDAL_SURFACE`), placed by `AXIS2_PLACEMENT_3D`, `CARTESIAN_POINT`,
//! `DIRECTION` and `VECTOR`; any other curve or surface is kept by its
//! entity name, as other. Lengths are in millimetres, angles in radians,
//! from the file's units (`SI_UNIT`, `CONVERSION_BASED_UNIT`). An edge or a
//! vertex shared by faces is one entity, so counts are of entities.

use std::collections::BTreeMap;

use crate::part21::{Exchange, Instance, Param, Record};

pub(crate) type Vec3 = [f64; 3];

pub(crate) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn scale(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub(crate) fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn norm(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: Vec3) -> Option<Vec3> {
    let n = norm(a);
    (n > 0.0).then(|| scale(a, 1.0 / n))
}

/// A right-handed frame: an origin, its axis `z` and reference `x` (made
/// square to `z`), and `y = z × x`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) origin: Vec3,
    pub(crate) x: Vec3,
    pub(crate) y: Vec3,
    pub(crate) z: Vec3,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Curve {
    Line {
        point: Vec3,
        direction: Vec3,
    },
    Circle {
        frame: Frame,
        radius: f64,
    },
    Ellipse {
        frame: Frame,
        major: f64,
        minor: f64,
    },
    Other(String),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Surface {
    Plane {
        frame: Frame,
    },
    Cylinder {
        frame: Frame,
        radius: f64,
    },
    Cone {
        frame: Frame,
        radius: f64,
        semi_angle: f64,
    },
    Sphere {
        frame: Frame,
        radius: f64,
    },
    Torus {
        frame: Frame,
        major: f64,
        minor: f64,
    },
    Other(String),
}

/// An edge: from vertex `start` to `end`, along `curve` in its own sense
/// where `same_sense`, against it otherwise.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Edge {
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) curve: Curve,
    pub(crate) same_sense: bool,
}

/// An edge as a loop uses it: from its start to its end where `forward`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Use {
    pub(crate) edge: u64,
    pub(crate) forward: bool,
}

/// A face's bound: its loop's edges in order, or the one vertex of a vertex
/// loop; walked as written where `orientation`, reversed otherwise.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bound {
    pub(crate) uses: Vec<Use>,
    pub(crate) vertex: Option<u64>,
    pub(crate) orientation: bool,
}

/// A face: its surface, whether its normal is the surface's (`sense`), and
/// its bounds, each walked counter-clockwise seen from the side the face's
/// normal points to.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Face {
    pub(crate) id: u64,
    pub(crate) surface: Surface,
    pub(crate) sense: bool,
    pub(crate) bounds: Vec<Bound>,
}

/// A solid: its name (its own where the file gives it one, else the
/// product's it is the shape of, else empty) and its shells, the outer first.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Solid {
    pub(crate) name: String,
    pub(crate) shells: Vec<Vec<Face>>,
}

/// The file's solids, and the vertices and edges their faces use.
#[derive(Clone, Debug, Default)]
pub(crate) struct Model {
    pub(crate) schema: String,
    pub(crate) solids: Vec<Solid>,
    pub(crate) vertices: BTreeMap<u64, Vec3>,
    pub(crate) edges: BTreeMap<u64, Edge>,
}

impl Model {
    pub(crate) fn faces(&self) -> impl Iterator<Item = &Face> {
        self.solids
            .iter()
            .flat_map(|s| s.shells.iter())
            .flat_map(|sh| sh.iter())
    }

    /// The model of one of its solids alone: that solid, and the vertices
    /// and edges its faces use.
    pub(crate) fn only(&self, solid: &Solid) -> Model {
        let mut m = Model {
            schema: self.schema.clone(),
            solids: vec![solid.clone()],
            ..Model::default()
        };
        let faces = solid.shells.iter().flat_map(|sh| sh.iter());
        for b in faces.flat_map(|f| f.bounds.iter()) {
            if let Some((v, p)) = b.vertex.and_then(|v| Some((v, self.vertices.get(&v)?))) {
                m.vertices.insert(v, *p);
            }
            for u in &b.uses {
                if let Some(e) = self.edges.get(&u.edge) {
                    for v in [e.start, e.end] {
                        if let Some(p) = self.vertices.get(&v) {
                            m.vertices.insert(v, *p);
                        }
                    }
                    m.edges.insert(u.edge, e.clone());
                }
            }
        }
        m
    }
}

/// Why an entity cannot be read: its number where it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntityError {
    pub(crate) id: Option<u64>,
    pub(crate) why: String,
}

fn fail<T>(id: u64, why: impl Into<String>) -> Result<T, EntityError> {
    Err(EntityError {
        id: Some(id),
        why: why.into(),
    })
}

struct Reader<'a> {
    ex: &'a Exchange,
    length: f64,
    angle: f64,
    model: Model,
}

fn param(r: &Record, k: usize) -> Option<&Param> {
    r.params.get(k)
}

impl<'a> Reader<'a> {
    fn instance(&self, id: u64) -> Result<&'a Instance, EntityError> {
        match self.ex.data.get(&id) {
            Some((i, _)) => Ok(i),
            None => fail(id, "is referred to and not defined"),
        }
    }

    /// The simple record `id` is, of one of the types `names`.
    fn record(&self, id: u64, names: &[&str]) -> Result<&'a Record, EntityError> {
        match self.instance(id)? {
            Instance::Simple(r) if names.contains(&r.name.as_str()) => Ok(r),
            other @ (Instance::Simple(_) | Instance::Complex(_)) => fail(
                id,
                format!(
                    "is {}, where {} was expected",
                    other.name(),
                    names.join(" or ")
                ),
            ),
        }
    }

    fn reference(&self, id: u64, r: &Record, k: usize) -> Result<u64, EntityError> {
        match param(r, k) {
            Some(Param::Ref(n)) => Ok(*n),
            _ => fail(id, format!("{}: parameter {k} is not a reference", r.name)),
        }
    }

    fn real(&self, id: u64, r: &Record, k: usize) -> Result<f64, EntityError> {
        match param(r, k) {
            Some(Param::Real(x)) => Ok(*x),
            Some(Param::Integer(n)) => {
                Ok(f64::from(i32::try_from(*n).map_err(|_| EntityError {
                    id: Some(id),
                    why: format!("{}: parameter {k} is out of range", r.name),
                })?))
            }
            Some(Param::Typed(_, inner)) => match inner.as_slice() {
                [Param::Real(x)] => Ok(*x),
                _ => fail(id, format!("{}: parameter {k} is not a number", r.name)),
            },
            _ => fail(id, format!("{}: parameter {k} is not a number", r.name)),
        }
    }

    fn boolean(&self, id: u64, r: &Record, k: usize) -> Result<bool, EntityError> {
        match param(r, k) {
            Some(Param::Enum(e)) if e == "T" => Ok(true),
            Some(Param::Enum(e)) if e == "F" => Ok(false),
            _ => fail(id, format!("{}: parameter {k} is not .T. or .F.", r.name)),
        }
    }

    fn refs(&self, id: u64, r: &Record, k: usize) -> Result<Vec<u64>, EntityError> {
        match param(r, k) {
            Some(Param::List(items)) => items
                .iter()
                .map(|p| {
                    if let Param::Ref(n) = p {
                        Ok(*n)
                    } else {
                        fail(
                            id,
                            format!("{}: parameter {k} holds a non-reference", r.name),
                        )
                    }
                })
                .collect(),
            _ => fail(id, format!("{}: parameter {k} is not a list", r.name)),
        }
    }

    fn point(&self, id: u64) -> Result<Vec3, EntityError> {
        let r = self.record(id, &["CARTESIAN_POINT"])?;
        match param(r, 1) {
            Some(Param::List(c)) => {
                let mut p = [0.0; 3];
                for (k, slot) in p.iter_mut().enumerate() {
                    *slot = match c.get(k) {
                        Some(Param::Real(x)) => *x * self.length,
                        Some(Param::Integer(n)) => {
                            f64::from(i32::try_from(*n).map_err(|_| EntityError {
                                id: Some(id),
                                why: "a coordinate out of range".to_owned(),
                            })?) * self.length
                        }
                        None if k == 2 => 0.0,
                        _ => return fail(id, "a coordinate is not a number"),
                    };
                }
                Ok(p)
            }
            _ => fail(id, "has no coordinates"),
        }
    }

    fn direction(&self, id: u64) -> Result<Vec3, EntityError> {
        let r = self.record(id, &["DIRECTION"])?;
        let Some(Param::List(c)) = param(r, 1) else {
            return fail(id, "has no direction ratios");
        };
        let mut d = [0.0; 3];
        for (k, slot) in d.iter_mut().enumerate() {
            *slot = match c.get(k) {
                Some(Param::Real(x)) => *x,
                Some(Param::Integer(n)) => f64::from(i32::try_from(*n).unwrap_or(0)),
                None if k == 2 => 0.0,
                _ => return fail(id, "a ratio is not a number"),
            };
        }
        unit(d).map_or_else(|| fail(id, "is of zero length"), Ok)
    }

    fn placement(&self, id: u64) -> Result<Frame, EntityError> {
        let r = self.record(id, &["AXIS2_PLACEMENT_3D"])?;
        let origin = self.point(self.reference(id, r, 1)?)?;
        let z = match param(r, 2) {
            Some(Param::Ref(n)) => self.direction(*n)?,
            _ => [0.0, 0.0, 1.0],
        };
        let x0 = match param(r, 3) {
            Some(Param::Ref(n)) => self.direction(*n)?,
            _ => [1.0, 0.0, 0.0],
        };
        // the reference direction made square to the axis
        let x = unit(sub(x0, scale(z, dot(x0, z))))
            .or_else(|| unit(sub([0.0, 1.0, 0.0], scale(z, z[1]))))
            .map_or_else(|| fail(id, "its reference lies along its axis"), Ok)?;
        Ok(Frame {
            origin,
            x,
            y: cross(z, x),
            z,
        })
    }

    fn curve(&self, id: u64) -> Result<Curve, EntityError> {
        let i = self.instance(id)?;
        let Instance::Simple(r) = i else {
            return Ok(Curve::Other(i.name()));
        };
        Ok(match r.name.as_str() {
            "LINE" => {
                let point = self.point(self.reference(id, r, 1)?)?;
                let v = self.reference(id, r, 2)?;
                let vector = self.record(v, &["VECTOR"])?;
                Curve::Line {
                    point,
                    direction: self.direction(self.reference(v, vector, 1)?)?,
                }
            }
            "CIRCLE" => Curve::Circle {
                frame: self.placement(self.reference(id, r, 1)?)?,
                radius: self.real(id, r, 2)? * self.length,
            },
            "ELLIPSE" => Curve::Ellipse {
                frame: self.placement(self.reference(id, r, 1)?)?,
                major: self.real(id, r, 2)? * self.length,
                minor: self.real(id, r, 3)? * self.length,
            },
            // a curve on a surface, or a seam: its own 3D curve
            "SURFACE_CURVE" | "SEAM_CURVE" => self.curve(self.reference(id, r, 1)?)?,
            other => Curve::Other(other.to_owned()),
        })
    }

    fn surface(&self, id: u64) -> Result<Surface, EntityError> {
        let i = self.instance(id)?;
        let Instance::Simple(r) = i else {
            return Ok(Surface::Other(i.name()));
        };
        let frame = || self.placement(self.reference(id, r, 1)?);
        let length = |k| Ok::<f64, EntityError>(self.real(id, r, k)? * self.length);
        Ok(match r.name.as_str() {
            "PLANE" => Surface::Plane { frame: frame()? },
            "CYLINDRICAL_SURFACE" => Surface::Cylinder {
                frame: frame()?,
                radius: length(2)?,
            },
            "CONICAL_SURFACE" => Surface::Cone {
                frame: frame()?,
                radius: length(2)?,
                semi_angle: self.real(id, r, 3)? * self.angle,
            },
            "SPHERICAL_SURFACE" => Surface::Sphere {
                frame: frame()?,
                radius: length(2)?,
            },
            "TOROIDAL_SURFACE" => Surface::Torus {
                frame: frame()?,
                major: length(2)?,
                minor: length(3)?,
            },
            other => Surface::Other(other.to_owned()),
        })
    }

    fn vertex(&mut self, id: u64) -> Result<u64, EntityError> {
        if !self.model.vertices.contains_key(&id) {
            let r = self.record(id, &["VERTEX_POINT"])?;
            let p = self.point(self.reference(id, r, 1)?)?;
            self.model.vertices.insert(id, p);
        }
        Ok(id)
    }

    fn edge(&mut self, id: u64) -> Result<u64, EntityError> {
        if !self.model.edges.contains_key(&id) {
            let r = self.record(id, &["EDGE_CURVE"])?;
            let start = self.vertex(self.reference(id, r, 1)?)?;
            let end = self.vertex(self.reference(id, r, 2)?)?;
            let curve = self.curve(self.reference(id, r, 3)?)?;
            let same_sense = self.boolean(id, r, 4)?;
            self.model.edges.insert(
                id,
                Edge {
                    start,
                    end,
                    curve,
                    same_sense,
                },
            );
        }
        Ok(id)
    }

    fn bound(&mut self, id: u64) -> Result<Bound, EntityError> {
        let r = self.record(id, &["FACE_BOUND", "FACE_OUTER_BOUND"])?;
        let orientation = self.boolean(id, r, 2)?;
        let l = self.reference(id, r, 1)?;
        let lr = self.record(l, &["EDGE_LOOP", "VERTEX_LOOP"])?;
        if lr.name == "VERTEX_LOOP" {
            let v = self.vertex(self.reference(l, lr, 1)?)?;
            return Ok(Bound {
                uses: Vec::new(),
                vertex: Some(v),
                orientation,
            });
        }
        let mut uses = Vec::new();
        for oe in self.refs(l, lr, 1)? {
            let o = self.record(oe, &["ORIENTED_EDGE"])?;
            let edge = self.edge(self.reference(oe, o, 3)?)?;
            uses.push(Use {
                edge,
                forward: self.boolean(oe, o, 4)?,
            });
        }
        Ok(Bound {
            uses,
            vertex: None,
            orientation,
        })
    }

    fn face(&mut self, id: u64) -> Result<Face, EntityError> {
        let r = self.record(id, &["ADVANCED_FACE", "FACE_SURFACE", "ORIENTED_FACE"])?;
        if r.name == "ORIENTED_FACE" {
            // a face used the other way round: its normal and bounds reversed
            let mut f = self.face(self.reference(id, r, 2)?)?;
            if !self.boolean(id, r, 3)? {
                f.sense = !f.sense;
                for b in &mut f.bounds {
                    b.orientation = !b.orientation;
                }
            }
            return Ok(f);
        }
        let mut bounds = Vec::new();
        for b in self.refs(id, r, 1)? {
            bounds.push(self.bound(b)?);
        }
        Ok(Face {
            id,
            surface: self.surface(self.reference(id, r, 2)?)?,
            sense: self.boolean(id, r, 3)?,
            bounds,
        })
    }

    fn shell(&mut self, id: u64) -> Result<Vec<Face>, EntityError> {
        let r = self.record(id, &["CLOSED_SHELL", "OPEN_SHELL", "ORIENTED_CLOSED_SHELL"])?;
        if r.name == "ORIENTED_CLOSED_SHELL" {
            let mut faces = self.shell(self.reference(id, r, 2)?)?;
            if !self.boolean(id, r, 3)? {
                for f in &mut faces {
                    f.sense = !f.sense;
                    for b in &mut f.bounds {
                        b.orientation = !b.orientation;
                    }
                }
            }
            return Ok(faces);
        }
        let mut faces = Vec::new();
        for f in self.refs(id, r, 1)? {
            faces.push(self.face(f)?);
        }
        Ok(faces)
    }
}

/// The factor a unit entity takes a value in it to millimetres, or to
/// radians: an `SI_UNIT` with its prefix, or a `CONVERSION_BASED_UNIT` by
/// the measure it is defined with.
fn unit_factor(ex: &Exchange, id: u64, depth: u32) -> Result<f64, EntityError> {
    let Some((i, _)) = ex.data.get(&id) else {
        return fail(id, "a unit referred to and not defined");
    };
    if let Some(si) = i.part("SI_UNIT") {
        let prefix = match si.params.first() {
            Some(Param::Enum(p)) => match p.as_str() {
                "MILLI" => 1e-3,
                "CENTI" => 1e-2,
                "DECI" => 1e-1,
                "MICRO" => 1e-6,
                "KILO" => 1e3,
                other => return fail(id, format!("the unit prefix .{other}. is not read")),
            },
            _ => 1.0,
        };
        return match si.params.get(1) {
            Some(Param::Enum(n)) if n == "METRE" => Ok(prefix * 1e3),
            Some(Param::Enum(n)) if n == "RADIAN" || n == "STERADIAN" => Ok(prefix),
            _ => fail(id, "an SI unit neither of length nor of angle"),
        };
    }
    if let Some(cb) = i.part("CONVERSION_BASED_UNIT") {
        let Some(Param::Ref(m)) = cb.params.get(1) else {
            return fail(id, "a conversion-based unit with no measure");
        };
        let Some((Instance::Simple(mr), _)) = ex.data.get(m) else {
            return fail(*m, "a unit's measure is not a simple entity");
        };
        let value = match mr.params.first() {
            Some(Param::Typed(_, v)) => match v.as_slice() {
                [Param::Real(x)] => *x,
                _ => return fail(*m, "a unit's measure is not a number"),
            },
            Some(Param::Real(x)) => *x,
            _ => return fail(*m, "a unit's measure is not a number"),
        };
        let Some(Param::Ref(base)) = mr.params.get(1) else {
            return fail(*m, "a unit's measure has no unit");
        };
        if depth > 8 {
            return fail(id, "units defined in a cycle");
        }
        return Ok(value * unit_factor(ex, *base, depth.saturating_add(1))?);
    }
    fail(id, format!("{} is not a unit read here", i.name()))
}

/// The file's length and angle units: each the one every unit assignment
/// names, millimetres and radians where it names none.
fn units(ex: &Exchange) -> Result<(f64, f64), EntityError> {
    let mut length: Option<f64> = None;
    let mut angle: Option<f64> = None;
    for (id, (i, _)) in &ex.data {
        let Some(ctx) = i.part("GLOBAL_UNIT_ASSIGNED_CONTEXT") else {
            continue;
        };
        let Some(Param::List(us)) = ctx.params.first() else {
            return fail(*id, "a unit assignment with no units");
        };
        for u in us {
            let Param::Ref(u) = u else {
                continue;
            };
            let Some((ui, _)) = ex.data.get(u) else {
                return fail(*u, "a unit referred to and not defined");
            };
            let slot = if ui.part("LENGTH_UNIT").is_some() {
                &mut length
            } else if ui.part("PLANE_ANGLE_UNIT").is_some() {
                &mut angle
            } else {
                continue;
            };
            let f = unit_factor(ex, *u, 0)?;
            match slot {
                Some(g) if (*g - f).abs() > 1e-12 * g.abs() => {
                    return fail(*u, "the file assigns two different units of one kind");
                }
                Some(_) => {}
                None => *slot = Some(f),
            }
        }
    }
    Ok((length.unwrap_or(1.0), angle.unwrap_or(1.0)))
}

/// The file's schema, as its header names it.
fn schema(ex: &Exchange) -> String {
    ex.header
        .iter()
        .find(|r| r.name == "FILE_SCHEMA")
        .and_then(|r| match r.params.first() {
            Some(Param::List(s)) => s.iter().find_map(|p| {
                if let Param::Text(t) = p {
                    Some(t.clone())
                } else {
                    None
                }
            }),
            _ => None,
        })
        .unwrap_or_default()
}

/// A simple record's text parameter `k`, where it is one and not empty.
fn text(r: &Record, k: usize) -> Option<&str> {
    match param(r, k) {
        Some(Param::Text(t)) if !t.is_empty() => Some(t.as_str()),
        Some(_) | None => None,
    }
}

/// The simple record `id` is, of type `name`.
fn simple<'e>(ex: &'e Exchange, id: u64, name: &str) -> Option<&'e Record> {
    match ex.data.get(&id) {
        Some((Instance::Simple(r), _)) if r.name == name => Some(r),
        Some(_) | None => None,
    }
}

/// A reference parameter `k` of a record.
fn refer(r: &Record, k: usize) -> Option<u64> {
    match param(r, k) {
        Some(Param::Ref(id)) => Some(*id),
        Some(_) | None => None,
    }
}

/// The products the file's shape representations are the shapes of, each
/// representation by its number: through a `SHAPE_DEFINITION_REPRESENTATION`,
/// its product definition's shape, definition, formation and product; and a
/// representation related to one (`SHAPE_REPRESENTATION_RELATIONSHIP`, the
/// way a writer may put the solids beside the product's shape) takes its
/// product too.
fn products(ex: &Exchange) -> BTreeMap<u64, String> {
    let mut of: BTreeMap<u64, String> = BTreeMap::new();
    for (i, _) in ex.data.values() {
        let Instance::Simple(r) = i else {
            continue;
        };
        if r.name != "SHAPE_DEFINITION_REPRESENTATION" {
            continue;
        }
        let name = refer(r, 0)
            .and_then(|pds| simple(ex, pds, "PRODUCT_DEFINITION_SHAPE"))
            .and_then(|pds| simple(ex, refer(pds, 2)?, "PRODUCT_DEFINITION"))
            .and_then(|pd| simple(ex, refer(pd, 2)?, "PRODUCT_DEFINITION_FORMATION"))
            .and_then(|f| simple(ex, refer(f, 2)?, "PRODUCT"))
            .and_then(|p| text(p, 1).or_else(|| text(p, 0)));
        if let (Some(rep), Some(name)) = (refer(r, 1), name) {
            of.insert(rep, name.to_owned());
        }
    }
    for (i, _) in ex.data.values() {
        let Instance::Simple(r) = i else {
            continue;
        };
        if r.name != "SHAPE_REPRESENTATION_RELATIONSHIP" {
            continue;
        }
        if let (Some(a), Some(b)) = (refer(r, 2), refer(r, 3)) {
            for (from, to) in [(a, b), (b, a)] {
                if let Some(name) = of.get(&from).filter(|_| !of.contains_key(&to)).cloned() {
                    of.insert(to, name);
                }
            }
        }
    }
    of
}

/// The name of solid `id`: its own, else its product's.
fn solid_name(ex: &Exchange, of: &BTreeMap<u64, String>, id: u64, r: &Record) -> String {
    if let Some(own) = text(r, 0) {
        return own.to_owned();
    }
    ex.data
        .iter()
        .find_map(|(rep, (i, _))| match i {
            Instance::Simple(x)
                if x.name.ends_with("SHAPE_REPRESENTATION")
                    && matches!(param(x, 1), Some(Param::List(items)) if items.contains(&Param::Ref(id))) =>
            {
                of.get(rep).cloned()
            }
            Instance::Simple(_) | Instance::Complex(_) => None,
        })
        .unwrap_or_default()
}

/// The model the exchange structure carries.
pub(crate) fn read(ex: &Exchange) -> Result<Model, EntityError> {
    let (length, angle) = units(ex)?;
    let mut rd = Reader {
        ex,
        length,
        angle,
        model: Model {
            schema: schema(ex),
            ..Model::default()
        },
    };
    let solids: Vec<(u64, String)> = ex
        .data
        .iter()
        .filter_map(|(id, (i, _))| match i {
            Instance::Simple(r)
                if r.name == "MANIFOLD_SOLID_BREP" || r.name == "BREP_WITH_VOIDS" =>
            {
                Some((*id, r.name.clone()))
            }
            Instance::Simple(_) | Instance::Complex(_) => None,
        })
        .collect();
    if solids.is_empty() {
        return Err(EntityError {
            id: None,
            why: "no solid (MANIFOLD_SOLID_BREP or BREP_WITH_VOIDS) in the file".to_owned(),
        });
    }
    let of = products(ex);
    for (id, kind) in solids {
        let r = rd.record(id, &[kind.as_str()])?;
        let mut shells = vec![rd.shell(rd.reference(id, r, 1)?)?];
        if kind == "BREP_WITH_VOIDS" {
            for v in rd.refs(id, r, 2)? {
                shells.push(rd.shell(v)?);
            }
        }
        let name = solid_name(ex, &of, id, r);
        rd.model.solids.push(Solid { name, shells });
    }
    Ok(rd.model)
}
