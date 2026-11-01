//! What a STEP file says of its solid: the facts `inspect` returns.

use std::collections::BTreeSet;

use crate::brep::{Model, Surface, Vec3, dot, scale, sub};

/// A face's kind, by its surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceKind {
    Plane,
    Cylinder,
    Cone,
    Torus,
    Sphere,
    /// Any other surface: a B-spline, a surface of revolution or extrusion, ….
    Other,
}

impl FaceKind {
    /// Its name: `plane`, `cylinder`, `cone`, `torus`, `sphere`, `other`.
    pub fn name(self) -> &'static str {
        match self {
            FaceKind::Plane => "plane",
            FaceKind::Cylinder => "cylinder",
            FaceKind::Cone => "cone",
            FaceKind::Torus => "torus",
            FaceKind::Sphere => "sphere",
            FaceKind::Other => "other",
        }
    }
}

/// The topology counts: the vertices, edges and faces the solids' faces
/// use (each entity once, however many faces share it), the faces' bounds
/// (loops), the shells and the solids, and the genus Euler–Poincaré gives
/// them, V − E + F − (L − F) = 2(S − G), where they balance to a whole one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountFacts {
    pub vertices: u32,
    pub edges: u32,
    pub faces: u32,
    pub loops: u32,
    pub shells: u32,
    pub solids: u32,
    pub genus: Option<u32>,
}

/// A face: its kind; its surface's parameters, canonical and rounded to
/// 1e-9 mm (a plane: its outward normal and offset along it; a cylinder:
/// its axis, made to point to positive, the point of the axis nearest the
/// origin, its radius; a cone: its axis from the apex outward, the apex,
/// its half-angle in radians; a sphere: its centre and radius; a torus: its
/// axis as a cylinder's, its centre, its major and minor radii; other:
/// none); and its identity, a content hash of those parameters with its
/// vertices, rounded alike, so the same face in another file, numbered
/// otherwise, has the same identity.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceFacts {
    pub kind: FaceKind,
    pub parameters: Vec<f64>,
    pub identity: String,
}

/// What a STEP file says of its solid: its schema as the header names it;
/// the counts; each face in the file's order; the bounding box of its
/// edges, least then greatest corner (a sphere's or a torus's face may
/// bulge past its edges: `bulging` says whether any such face is there);
/// the volume by the divergence theorem over its faces, exact where every
/// face is a plane, cylinder, cone, sphere or torus bounded by curves it
/// can be integrated along in closed form, else `None` and `unmeasured`
/// saying which face and why (never approximated); and how many seams its
/// faces have, an edge one face's loops use both ways (OCCT closes a
/// periodic face with one; a kernel that does not, has none); and the
/// body's content hash, BLAKE3 over its faces' identities in sorted order
/// (T7.5, `import :hash`): the same body in another file, written by another
/// kernel, its entities numbered and its faces ordered otherwise, has the
/// same hash, and a body changed in any face has another.
#[derive(Clone, Debug, PartialEq)]
pub struct InspectFacts {
    pub schema: String,
    pub counts: CountFacts,
    pub faces: Vec<FaceFacts>,
    pub bounds: Option<[f64; 6]>,
    pub bulging: bool,
    pub volume: Option<f64>,
    pub unmeasured: Option<String>,
    pub seams: u32,
    /// Every vertex's point, rounded, in the file's order of ids.
    pub vertices: Vec<[f64; 3]>,
    /// The points a seam's two ends stand at: where a kernel that closes a
    /// periodic face with a seam ends it, the vertices a seam-free B-rep may
    /// not have (a seam ending inside an edge splits that edge there).
    pub seam_ends: Vec<[f64; 3]>,
    pub hash: String,
}

/// Why a text cannot be inspected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InspectError {
    /// It is not ISO 10303-21: what was expected, and the line.
    Syntax { line: usize, why: String },
    /// An entity is not one this reader can resolve, or holds no solid.
    Entity { id: Option<u64>, why: String },
    /// A count past what the facts hold.
    TooLarge(String),
}

impl std::fmt::Display for InspectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InspectError::Syntax { line, why } => write!(f, "line {line}: {why}"),
            InspectError::Entity { id: Some(id), why } => write!(f, "#{id}: {why}"),
            InspectError::Entity { id: None, why } => write!(f, "{why}"),
            InspectError::TooLarge(what) => write!(f, "too many {what}"),
        }
    }
}

impl std::error::Error for InspectError {}

/// A number rounded to 1e-9 (the conformance normaliser's), without `-0`.
pub(crate) fn round9(x: f64) -> f64 {
    let r = (x * 1e9).round() / 1e9;
    if r == 0.0 { 0.0 } else { r }
}

/// An axis made to point to positive: its first component off zero is.
fn positive(a: Vec3) -> Vec3 {
    let first = a.iter().copied().find(|c| c.abs() > 1e-12).unwrap_or(1.0);
    if first < 0.0 { scale(a, -1.0) } else { a }
}

/// The point of the line through `p` along unit `a` nearest the origin.
fn nearest(p: Vec3, a: Vec3) -> Vec3 {
    sub(p, scale(a, dot(p, a)))
}

fn kind_and_parameters(s: &Surface, sense: bool) -> (FaceKind, Vec<f64>) {
    let (kind, p): (FaceKind, Vec<f64>) = match s {
        Surface::Plane { frame } => {
            let n = if sense { frame.z } else { scale(frame.z, -1.0) };
            (
                FaceKind::Plane,
                vec![n[0], n[1], n[2], dot(n, frame.origin)],
            )
        }
        Surface::Cylinder { frame, radius } => {
            let a = positive(frame.z);
            let o = nearest(frame.origin, a);
            (
                FaceKind::Cylinder,
                vec![a[0], a[1], a[2], o[0], o[1], o[2], *radius],
            )
        }
        Surface::Cone {
            frame,
            radius,
            semi_angle,
        } => {
            // the apex, where the radius runs out; the axis from it outward
            let t = semi_angle.tan();
            let apex = crate::brep::add(frame.origin, scale(frame.z, -radius / t));
            let a = if t > 0.0 {
                frame.z
            } else {
                scale(frame.z, -1.0)
            };
            (
                FaceKind::Cone,
                vec![
                    a[0],
                    a[1],
                    a[2],
                    apex[0],
                    apex[1],
                    apex[2],
                    semi_angle.abs(),
                ],
            )
        }
        Surface::Sphere { frame, radius } => {
            let c = frame.origin;
            (FaceKind::Sphere, vec![c[0], c[1], c[2], *radius])
        }
        Surface::Torus {
            frame,
            major,
            minor,
        } => {
            let a = positive(frame.z);
            let c = frame.origin;
            (
                FaceKind::Torus,
                vec![a[0], a[1], a[2], c[0], c[1], c[2], *major, *minor],
            )
        }
        Surface::Other(_) => (FaceKind::Other, Vec::new()),
    };
    (kind, p.into_iter().map(round9).collect())
}

fn count(n: usize, what: &str) -> Result<u32, InspectError> {
    u32::try_from(n).map_err(|_| InspectError::TooLarge(what.to_owned()))
}

/// The genus V − E + F − (L − F) = 2(S − G) gives, where it is whole.
fn genus(c: &CountFacts) -> Option<u32> {
    let lhs = i64::from(c.vertices)
        .checked_sub(i64::from(c.edges))?
        .checked_add(i64::from(c.faces).checked_mul(2)?)?
        .checked_sub(i64::from(c.loops))?;
    let twice = i64::from(c.shells).checked_mul(2)?.checked_sub(lhs)?;
    if twice < 0 || twice % 2 != 0 {
        return None;
    }
    u32::try_from(twice / 2).ok()
}

/// Read a STEP file's text and say what its solid is.
pub fn inspect(text: &str) -> Result<InspectFacts, InspectError> {
    facts(&read(text)?)
}

fn read(text: &str) -> Result<Model, InspectError> {
    let ex = crate::part21::parse(text).map_err(|e| InspectError::Syntax {
        line: e.line,
        why: e.why,
    })?;
    crate::brep::read(&ex).map_err(|e| InspectError::Entity {
        id: e.id,
        why: e.why,
    })
}

/// Read a STEP file's text and say what each of its solids is, with its
/// name: its own where it has one, else the product's it is the shape of.
pub fn inspect_solids(text: &str) -> Result<Vec<(String, InspectFacts)>, InspectError> {
    let model = read(text)?;
    model
        .solids
        .iter()
        .map(|s| Ok((s.name.clone(), facts(&model.only(s))?)))
        .collect()
}

fn facts(model: &Model) -> Result<InspectFacts, InspectError> {
    let mut vertices: BTreeSet<u64> = BTreeSet::new();
    let mut edges: BTreeSet<u64> = BTreeSet::new();
    let mut faces = Vec::new();
    let (mut loops, mut seams) = (0usize, 0usize);
    let mut seam_edges: BTreeSet<u64> = BTreeSet::new();
    let mut bulging = false;
    for face in model.faces() {
        let mut own: BTreeSet<u64> = BTreeSet::new();
        let mut used: Vec<u64> = Vec::new();
        for b in &face.bounds {
            loops = loops.saturating_add(1);
            if let Some(v) = b.vertex {
                vertices.insert(v);
                own.insert(v);
            }
            for u in &b.uses {
                used.push(u.edge);
                edges.insert(u.edge);
                if let Some(e) = model.edges.get(&u.edge) {
                    for v in [e.start, e.end] {
                        vertices.insert(v);
                        own.insert(v);
                    }
                }
            }
        }
        used.sort_unstable();
        for w in used.windows(2) {
            if let (Some(a), Some(b)) = (w.first(), w.get(1))
                && a == b
            {
                seams = seams.saturating_add(1);
                seam_edges.insert(*a);
            }
        }
        let (kind, parameters) = kind_and_parameters(&face.surface, face.sense);
        bulging |= matches!(kind, FaceKind::Sphere | FaceKind::Torus | FaceKind::Other);
        // the identity: the kind, the parameters and the vertices, rounded
        let mut corners: Vec<String> = own
            .iter()
            .filter_map(|v| model.vertices.get(v))
            .map(|p| format!("{} {} {}", round9(p[0]), round9(p[1]), round9(p[2])))
            .collect();
        corners.sort();
        let content = format!(
            "{}|{}|{}",
            kind.name(),
            parameters
                .iter()
                .map(|x| format!("{x}"))
                .collect::<Vec<_>>()
                .join(" "),
            corners.join(";")
        );
        faces.push(FaceFacts {
            kind,
            parameters,
            identity: blake3::hash(content.as_bytes()).to_hex().to_string(),
        });
    }
    let shells: usize = model.solids.iter().map(|s| s.shells.len()).sum();
    let mut counts = CountFacts {
        vertices: count(vertices.len(), "vertices")?,
        edges: count(edges.len(), "edges")?,
        faces: count(faces.len(), "faces")?,
        loops: count(loops, "loops")?,
        shells: count(shells, "shells")?,
        solids: count(model.solids.len(), "solids")?,
        genus: None,
    };
    counts.genus = genus(&counts);
    let (volume, unmeasured) = match crate::measure::volume(model) {
        Ok(v) => (Some(v), None),
        Err(why) => (None, Some(why)),
    };
    let mut identities: Vec<&str> = faces.iter().map(|f| f.identity.as_str()).collect();
    identities.sort_unstable();
    let hash = blake3::hash(identities.join("\n").as_bytes())
        .to_hex()
        .to_string();
    Ok(InspectFacts {
        schema: model.schema.clone(),
        counts,
        faces,
        bounds: crate::measure::bounds(model),
        bulging,
        volume,
        unmeasured,
        seams: count(seams, "seams")?,
        vertices: vertices
            .iter()
            .filter_map(|v| model.vertices.get(v))
            .map(|p| p.map(round9))
            .collect(),
        seam_ends: seam_edges
            .iter()
            .filter_map(|e| model.edges.get(e))
            .flat_map(|e| [e.start, e.end])
            .filter_map(|v| model.vertices.get(&v))
            .map(|p| p.map(round9))
            .collect(),
        hash,
    })
}
