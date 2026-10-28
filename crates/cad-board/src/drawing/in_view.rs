//! Layer 9, drawing: a reference resolved in a view, the second step,
//! view-side (Appendix A, View-side references): the view's edges and
//! vertices as the kernel drew them, each 3D edge projected and matched to
//! them by geometric coincidence (split from the drawing, rule 14 clusters).

use crate::assembly::InterfaceGeometry;
use crate::board::NodeId;
use crate::frame::{cross, sub};
use crate::reference::{LostReason, Resolution};
use crate::select::ElementSet;
use crate::topology::{Curve, EdgeInfo, ElementName, Shape, Surface, TOL, Vec3, dot};

use super::*;

/// A curve as a view draws it, in the view's own coordinates: millimetres of
/// the solid (unscaled), x across the view and y up it, about its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve2 {
    Line { from: [f64; 2], to: [f64; 2] },
    Circle { centre: [f64; 2], radius: f64 },
    Other,
}

impl Curve2 {
    fn same(&self, other: &Curve2, tol: f64) -> bool {
        let near =
            |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() <= tol;
        match (self, other) {
            (Curve2::Line { from: a, to: b }, Curve2::Line { from: c, to: d }) => {
                (near(*a, *c) && near(*b, *d)) || (near(*a, *d) && near(*b, *c))
            }
            (
                Curve2::Circle {
                    centre: a,
                    radius: r,
                },
                Curve2::Circle {
                    centre: b,
                    radius: s,
                },
            ) => near(*a, *b) && (r - s).abs() <= tol,
            (Curve2::Line { .. }, Curve2::Circle { .. } | Curve2::Other)
            | (Curve2::Circle { .. }, Curve2::Line { .. } | Curve2::Other)
            | (Curve2::Other, Curve2::Line { .. } | Curve2::Circle { .. } | Curve2::Other) => false,
        }
    }
}

/// One edge of a view, as the kernel reported it: its name in the view's own
/// geometry (`Edge3`) and the curve it draws.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdge {
    pub(crate) name: ElementName,
    pub(crate) curve: Curve2,
}

/// One vertex of a view, as the kernel reported it: its name in the view's own
/// geometry (`Vertex2`) and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewVertex {
    pub(crate) name: ElementName,
    pub(crate) at: [f64; 2],
}

/// What the kernel reported of a view once it was computed: the point of the
/// solid its edges are drawn about, its edges and its vertices.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewGeometry {
    pub(crate) centre: Vec3,
    pub(crate) edges: Vec<ViewEdge>,
    pub(crate) vertices: Vec<ViewVertex>,
    /// Each instance drawn alone as the view draws it, where the kernel was
    /// asked (cad-core-007 ruling 4): what a balloon's edge is attributed by.
    pub(crate) own: Vec<OwnEdges>,
}

/// An instance drawn alone as a view draws it: its label, the centre of its
/// drawing in the assembly's frame, and the edges of it, in coordinates about
/// that centre.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OwnEdges {
    pub(crate) instance: String,
    pub(crate) centre: Vec3,
    pub(crate) edges: Vec<ViewEdge>,
}

impl ViewEdge {
    /// An edge a view draws, by the kernel's name for it.
    pub fn new(name: ElementName, curve: Curve2) -> ViewEdge {
        ViewEdge { name, curve }
    }
}

impl ViewVertex {
    /// A vertex a view draws, by the kernel's name for it, where it is in the view.
    pub fn new(name: ElementName, at: [f64; 2]) -> ViewVertex {
        ViewVertex { name, at }
    }
}

impl ViewGeometry {
    /// What the kernel reports of a view: its centre in the solid's frame,
    /// the edges it draws and the vertices it draws.
    pub fn new(centre: Vec3, edges: Vec<ViewEdge>, vertices: Vec<ViewVertex>) -> ViewGeometry {
        ViewGeometry {
            centre,
            edges,
            vertices,
            own: Vec::new(),
        }
    }

    /// The view with an instance drawn alone as it draws it (cad-core-007
    /// ruling 4): the instance's label, the centre of that drawing in the
    /// assembly's frame, and its edges about that centre.
    pub fn with_own(
        mut self,
        instance: String,
        centre: Vec3,
        edges: Vec<ViewEdge>,
    ) -> ViewGeometry {
        self.own.push(OwnEdges {
            instance,
            centre,
            edges,
        });
        self
    }

    /// The view's centre, in the solid's frame.
    pub fn centre(&self) -> Vec3 {
        self.centre
    }
}

/// A dimension resolved in its view: what it is drawn on in the view (one of
/// the view's edges, or two of its vertices: its 2D references), what each
/// depicts on the solid (the edge or vertices of the shape of `base` that a
/// true measurement reads: its 3D references), and the board's own number.
#[derive(Clone, Debug, PartialEq)]
pub struct InView {
    pub(crate) view_refs: Vec<ElementName>,
    pub(crate) base: Option<NodeId>,
    pub(crate) refs: Vec<ElementName>,
    pub(crate) value: f64,
    pub(crate) drawn_as: DimensionKind,
    /// A thread's callout: the designation it is written with.
    pub(crate) callout: Option<String>,
}

impl InView {
    /// The view's own edge or vertices, as the dimension's 2D references.
    pub fn view_refs(&self) -> &[ElementName] {
        &self.view_refs
    }

    /// The feature whose shape `refs` belong to; `None` for one measured in
    /// an assembly's view, which reads no solid's elements.
    pub fn base(&self) -> Option<NodeId> {
        self.base
    }

    /// The solid's edge or vertices the view's depict, as the 3D references.
    pub fn refs(&self) -> &[ElementName] {
        &self.refs
    }

    /// The board's own number for the dimension, in mm.
    pub fn value(&self) -> f64 {
        self.value
    }

    /// What the kernel draws it as: its own kind, but for a diameter across
    /// the two lines a section cuts through a bore, the distance across them.
    pub fn drawn_as(&self) -> DimensionKind {
        self.drawn_as
    }

    /// For a thread's callout, the designation it is written with
    /// (`Tr16x4`); `None` for any other dimension, written with its value.
    pub fn callout(&self) -> Option<&str> {
        self.callout.as_deref()
    }

    /// Measured in the view, on its 2D references alone: what a section's
    /// cut shows is not an element of the solid, so it has no 3D references.
    pub fn projected(&self) -> bool {
        self.refs.is_empty()
    }
}

/// Where a dimension that waits on a value (Law 12) is drawn: two points of
/// its view, on the axis of what it waits on, as far as the solid runs along
/// it; and once the kernel has drawn those points, the view's vertices there,
/// one each, matched by coincidence. It is drawn there with the text `?`.
#[derive(Clone, Debug, PartialEq)]
pub struct Stub {
    pub(crate) at: [[f64; 2]; 2],
    pub(crate) view_refs: Vec<ElementName>,
}

impl Stub {
    /// The two points, in the view's coordinates.
    pub fn at(&self) -> [[f64; 2]; 2] {
        self.at
    }

    /// The view's vertex at each point, once the kernel has drawn them; empty
    /// until then.
    pub fn view_refs(&self) -> &[ElementName] {
        &self.view_refs
    }

    /// What the kernel draws it as: across the view if its points lie one
    /// above the other (the axis runs up the view), else up it.
    pub fn drawn_as(&self) -> DimensionKind {
        let [a, b] = self.at;
        if (a[0] - b[0]).abs() <= (a[1] - b[1]).abs() {
            DimensionKind::DistanceX
        } else {
            DimensionKind::DistanceY
        }
    }
}

/// Why a dimension of a kind cannot be drawn on what its reference resolved
/// to in the view: a defect of the source, not of the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmeasurable {
    /// A distance is drawn on one edge or between two; the view shows this
    /// many.
    EdgeCount(usize),
    /// A distance across or up the view between two edges that do not both
    /// run square to it.
    NotSquare,
    /// A diameter or radius is drawn on one circle seen face-on.
    NotACircle,
    /// A distance across a face seen face-on is along the view's x or y.
    FaceOnNeedsAnAxis,
    /// A true distance between two edges is between parallel lines.
    NotParallel,
    /// A true distance between two parallel lines is drawn between their ends
    /// on the side it is placed, and those ends are not opposite each other.
    FeetNotOpposite,
    /// The side named is not an end of the lines the dimension is drawn
    /// between: below or above for lines up the view, left or right across.
    SideNotAlongTheLines,
    /// A side places a dimension drawn between two lines; this one is drawn
    /// on one element.
    SideOnOneElement,
    /// In a section a dimension is drawn on the cut of a bore: a cylinder
    /// whose axis lies square to the section's normal.
    NotCut,
    /// In an assembly's view an interface is dimensioned where the view
    /// draws it as one thing: a face seen edge-on (a line), a bore or journal
    /// seen end-on (its circle's centre).
    NotDrawnAsOne,
    /// Between two instances' interfaces a dimension is a distance across
    /// or up the view, or the angle between them.
    BetweenNeedsAnAxis,
    /// An angle is between two straight lines the view draws that meet:
    /// these are not two, not straight, or parallel.
    NoAngle,
    /// A thread's callout is on one instance's threaded journal or bore,
    /// seen side-on in a view of the assembly, its axis across or up it.
    NoCallout,
}

/// A 3D edge as the view would draw it, how near the viewer it lies, and for
/// a line each end in the solid and in the view.
struct Projected {
    edge: ElementName,
    curve: Curve2,
    depth: f64,
    ends: Option<[(Vec3, [f64; 2]); 2]>,
    length: f64,
    /// A line the board computed, not one of the solid's edges: a turned
    /// face seen edge-on, its circles projected (cad-core-005 ruling 7). Its
    /// ends are no vertices of the solid, so it is measured in the view.
    computed: bool,
}

fn project(e: &EdgeInfo, view: &View, centre: Vec3, tol: f64) -> Option<Projected> {
    let (d, x, y) = (view.direction(), view.x_direction(), view.y_direction());
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    match e.curve {
        Curve::Line { from, to } => {
            let (a, b) = (at(from), at(to));
            // an edge running along the direction of view is a point: not drawn
            if (a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() <= tol {
                return None;
            }
            let mid = [
                (from[0] + to[0]) / 2.0,
                (from[1] + to[1]) / 2.0,
                (from[2] + to[2]) / 2.0,
            ];
            let span = sub(to, from);
            Some(Projected {
                edge: e.name.clone(),
                curve: Curve2::Line { from: a, to: b },
                depth: dot(mid, d),
                ends: Some([(from, a), (to, b)]),
                length: dot(span, span).sqrt(),
                computed: false,
            })
        }
        // a circle is drawn as a circle only seen square on; edge-on it is a line
        // whose ends the report does not carry: not drawn, so Lost if asked for
        Curve::Circle {
            centre: c,
            axis,
            radius,
        } if (dot(axis, d).abs() - 1.0).abs() <= TOL => Some(Projected {
            edge: e.name.clone(),
            curve: Curve2::Circle {
                centre: at(c),
                radius,
            },
            depth: dot(c, d),
            ends: None,
            length: 0.0,
            computed: false,
        }),
        Curve::Circle { .. } | Curve::Other => None,
    }
}

/// A turned face (a shoulder, an end) seen edge-on in a general view, as the
/// view draws it: a line across the axis, as far either way as its circles
/// reach (each circle's centre as far either way as its radius, square to the
/// axis in the plane of the view), its ends computed (cad-core-005 ruling 7,
/// as sections have it since T4.5). A slot or a bolt hole in the face lies
/// within its outer circle and draws nothing further. `None` for any other
/// face: one not plane, not seen edge-on, with no circle about its normal,
/// with straight edges reaching past its circles, or with a boundary the
/// report draws no curve of.
fn turned_edge_on(
    shape: &Shape,
    face: &crate::topology::FaceInfo,
    view: &View,
    centre: Vec3,
) -> Option<Projected> {
    let Surface::Plane { normal, .. } = face.surface else {
        return None;
    };
    let d = view.direction();
    if dot(normal, d).abs() > TOL {
        return None;
    }
    let across = cross(normal, d);
    let k = dot(across, across).sqrt();
    if k <= TOL {
        return None;
    }
    let u = [across[0] / k, across[1] / k, across[2] / k];
    // each edge's reach along the line across, from a point on the face: a
    // circle's and a line's apart, for the face is turned only if its circles
    // reach as far as anything in its boundary
    let mut origin: Option<Vec3> = None;
    let mut circles: Vec<(f64, f64)> = Vec::new();
    let mut lines: Vec<(f64, f64)> = Vec::new();
    for e in boundary(shape, &face.name) {
        let at = *origin.get_or_insert(match e.curve {
            Curve::Circle { centre: c, .. } => c,
            Curve::Line { from, .. } => from,
            Curve::Other => return None,
        });
        match e.curve {
            Curve::Circle {
                centre: c,
                axis,
                radius,
            } if (dot(axis, normal).abs() - 1.0).abs() <= TOL => {
                let s = dot(sub(c, at), u);
                circles.push((s - radius, s + radius));
            }
            Curve::Line { from, to } => {
                let (s, t) = (dot(sub(from, at), u), dot(sub(to, at), u));
                lines.push((s.min(t), s.max(t)));
            }
            Curve::Circle { .. } | Curve::Other => return None,
        }
    }
    let origin = origin?;
    let extent = |reach: &[(f64, f64)]| {
        reach
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &(a, b)| {
                (lo.min(a), hi.max(b))
            })
    };
    let ((low, high), (line_low, line_high)) = (extent(&circles), extent(&lines));
    // a face whose straight edges reach its ends (a block's top with holes in
    // it) is drawn by those edges, which are the solid's
    if circles.is_empty() || line_low < low - TOL || line_high > high + TOL {
        return None;
    }
    let (x, y) = (view.x_direction(), view.y_direction());
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    let end = |s: f64| {
        let q = [
            origin[0] + u[0] * s,
            origin[1] + u[1] * s,
            origin[2] + u[2] * s,
        ];
        (q, at(q))
    };
    let (a, b) = (end(low), end(high));
    Some(Projected {
        edge: face.name.clone(),
        curve: Curve2::Line { from: a.1, to: b.1 },
        depth: dot(origin, d),
        ends: Some([a, b]),
        length: high - low,
        computed: true,
    })
}

/// The edges of `shape` that bound the face named.
fn boundary<'a>(shape: &'a Shape, face: &ElementName) -> impl Iterator<Item = &'a EdgeInfo> {
    shape.edges.iter().filter(move |e| e.faces.contains(face))
}

/// One reference of a dimension: what in the view, and what on the solid,
/// lies there. One of each is Resolved; none is Lost; more is Ambiguous.
struct Pick {
    view: Vec<ElementName>,
    solid: Vec<ElementName>,
}

/// What lies at a line's foot: the view's vertices there, and the solid's
/// vertices at that end of each edge the view shows there.
/// A point of a view along one of its axes: 0 across, 1 up (the only two a
/// view has).
fn coord(p: [f64; 2], axis: usize) -> f64 {
    if axis == 0 { p[0] } else { p[1] }
}

/// The view's other axis.
fn other_axis(axis: usize) -> usize {
    usize::from(axis == 0)
}

fn foot_pick(
    front: &[&Projected],
    foot: [f64; 2],
    geometry: &ViewGeometry,
    shape: &Shape,
    tol: f64,
) -> Pick {
    let at = |p: [f64; 2]| (p[0] - foot[0]).abs() <= tol && (p[1] - foot[1]).abs() <= tol;
    let solid = front
        .iter()
        .filter_map(|q| q.ends)
        .flat_map(|ends| ends.into_iter())
        .filter(|(_, p)| at(*p))
        .flat_map(|(point, _)| {
            shape
                .vertices
                .iter()
                .filter(move |v| crate::topology::near3(v.point, point))
                .map(|v| v.name.clone())
        })
        .fold(Vec::new(), |mut acc: Vec<ElementName>, n| {
            if !acc.contains(&n) {
                acc.push(n);
            }
            acc
        });
    let view = geometry
        .vertices
        .iter()
        .filter(|v| at(v.at))
        .map(|v| v.name.clone())
        .collect();
    Pick { view, solid }
}

/// Resolve a dimension's reference, already Resolved to `set` on the solid
/// whose shape is `shape`, in a view the kernel has computed.
///
/// A face seen face-on is dimensioned across: by its two boundary edges
/// furthest apart along the view axis the kind names, each running square to
/// it. Anything else (edges, a face seen edge-on) is what its elements project
/// onto; where several of the solid's edges project onto one place in the
/// view, the one nearest the viewer is the one the view shows. A dimension on
/// one line is drawn on that edge; one between two is drawn between their
/// feet, each line's end on the side it is placed (by default lowest across
/// the axis the lines run along: below the view for lines up it, to its left
/// for lines across it), which a true measurement reads as the solid's
/// vertices there. A true distance between two lines is between parallel
/// ones, the board's number their distance apart, and their feet must be
/// opposite each other so that the vertices measure it. Each must match
/// exactly one of the view's edges or vertices, and one of the solid's: none
/// is Lost-in-view (hidden, or not drawn), several is Ambiguous.
pub fn resolve_in_view(
    view: &View,
    geometry: &ViewGeometry,
    measure: impl Into<Measure>,
    set: &ElementSet,
    shape: &Shape,
) -> Result<Resolution<InView>, Unmeasurable> {
    let Measure { kind, side } = measure.into();
    if let Some(section) = &view.section {
        return resolve_in_section(view, section, geometry, kind, side, set, shape);
    }
    let tol = view.tolerance();
    let centre = geometry.centre;
    let project = |e: &EdgeInfo| project(e, view, centre, tol);
    // the solid's edges the dimension is drawn on, as the view would draw them
    let face_on = match set.faces() {
        [only] => match only.surface {
            Surface::Plane { normal, .. } => {
                (dot(normal, view.direction()).abs() - 1.0).abs() <= TOL
            }
            Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => false,
        },
        _ => false,
    };
    let drawn: Vec<Projected> = if let (true, [face]) = (face_on, set.faces()) {
        let across = match kind {
            DimensionKind::DistanceX => 0,
            DimensionKind::DistanceY => 1,
            DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => {
                return Err(Unmeasurable::FaceOnNeedsAnAxis);
            }
            DimensionKind::Angle => return Err(Unmeasurable::NoAngle),
            DimensionKind::Thread => return Err(Unmeasurable::NoCallout),
        };
        // edges square to the axis measured along, each at one place on it
        let square: Vec<(f64, Projected)> = boundary(shape, &face.name)
            .filter_map(project)
            .filter_map(|q| match q.curve {
                Curve2::Line { from, to }
                    if (coord(from, across) - coord(to, across)).abs() <= tol =>
                {
                    Some((coord(from, across), q))
                }
                Curve2::Line { .. } | Curve2::Circle { .. } | Curve2::Other => None,
            })
            .collect();
        let low = square.iter().map(|(a, _)| *a).fold(f64::INFINITY, f64::min);
        let high = square
            .iter()
            .map(|(a, _)| *a)
            .fold(f64::NEG_INFINITY, f64::max);
        if square.is_empty() || (high - low).abs() <= tol {
            return Err(Unmeasurable::NotSquare);
        }
        square
            .into_iter()
            .filter(|(a, _)| (a - low).abs() <= tol || (a - high).abs() <= tol)
            .map(|(_, q)| q)
            .collect()
    } else {
        match set.faces() {
            [] => set.edges().iter().filter_map(project).collect(),
            faces => faces
                .iter()
                .flat_map(|f| match turned_edge_on(shape, f, view, centre) {
                    Some(line) => vec![line],
                    None => boundary(shape, &f.name).filter_map(project).collect(),
                })
                .collect(),
        }
    };
    // what projects onto one place is one line of the view: the nearest is shown
    let mut groups: Vec<Vec<Projected>> = Vec::new();
    for q in drawn {
        match groups
            .iter_mut()
            .find(|g| g.first().is_some_and(|f| f.curve.same(&q.curve, tol)))
        {
            Some(g) => {
                if !g.iter().any(|o| o.edge == q.edge) {
                    g.push(q);
                }
            }
            None => groups.push(vec![q]),
        }
    }
    // the view shows what is nearest of everything in the solid that projects
    // there: an edge of the reference behind another is hidden, Lost-in-view
    let everything: Vec<Projected> = shape.edges.iter().filter_map(project).collect();
    let mut shown: Vec<Vec<&Projected>> = Vec::with_capacity(groups.len());
    for g in &groups {
        // each group is made with its first projection
        let Some(first) = g.first() else {
            continue;
        };
        let nearest = everything
            .iter()
            .filter(|q| q.curve.same(&first.curve, tol))
            .map(|q| q.depth)
            .chain(g.iter().map(|q| q.depth))
            .fold(f64::NEG_INFINITY, f64::max);
        let front: Vec<&Projected> = g
            .iter()
            .filter(|q| (q.depth - nearest).abs() <= tol)
            .collect();
        if front.is_empty() {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        shown.push(front);
    }
    let on_edge = |front: &[&Projected]| Pick {
        view: geometry
            .edges
            .iter()
            .filter(|v| front.first().is_some_and(|f| v.curve.same(&f.curve, tol)))
            .map(|v| v.name.clone())
            .collect(),
        solid: front.iter().map(|q| q.edge.clone()).collect(),
    };
    if side.is_some() && shown.len() == 1 {
        return Err(Unmeasurable::SideOnOneElement);
    }
    // across or up a set of circles (a bolt pattern seen square on): between
    // the centres furthest apart along the axis measured
    let circles: Option<Vec<[f64; 2]>> = shown
        .iter()
        .map(|front| match front.first()?.curve {
            Curve2::Circle { centre: c, .. } => Some(c),
            Curve2::Line { .. } | Curve2::Other => None,
        })
        .collect();
    if let (Some(centres), DimensionKind::DistanceX | DimensionKind::DistanceY) = (circles, kind)
        && centres.len() >= 2
    {
        return between_centres(view, geometry, kind, side, &centres, set.base());
    }
    let (picks, value) = match (kind, shown.as_slice()) {
        (DimensionKind::Diameter | DimensionKind::Radius, [front]) => {
            match front.first().map(|f| f.curve) {
                Some(Curve2::Circle { radius, .. }) => (
                    vec![on_edge(front)],
                    if kind == DimensionKind::Diameter {
                        2.0 * radius
                    } else {
                        radius
                    },
                ),
                Some(Curve2::Line { .. } | Curve2::Other) | None => {
                    return Err(Unmeasurable::NotACircle);
                }
            }
        }
        (DimensionKind::Diameter | DimensionKind::Radius, _) => {
            return Err(Unmeasurable::NotACircle);
        }
        (
            DimensionKind::Distance | DimensionKind::DistanceX | DimensionKind::DistanceY,
            [front],
        ) => {
            let Some(&line) = front.first() else {
                return Err(Unmeasurable::EdgeCount(0));
            };
            let Curve2::Line { from, to } = line.curve else {
                return Err(Unmeasurable::EdgeCount(1));
            };
            let value = match kind {
                // a true length is the solid's, whatever the view foreshortens
                DimensionKind::Distance => line.length,
                DimensionKind::DistanceX => (to[0] - from[0]).abs(),
                DimensionKind::DistanceY
                | DimensionKind::Diameter
                | DimensionKind::Radius
                | DimensionKind::Angle
                | DimensionKind::Thread => (to[1] - from[1]).abs(),
            };
            (vec![on_edge(front)], value)
        }
        (
            DimensionKind::Distance | DimensionKind::DistanceX | DimensionKind::DistanceY,
            [one, two],
        ) => {
            let ends = |front: &[&Projected]| match front.first().and_then(|q| q.ends) {
                Some(ends) => Ok(ends),
                None if kind == DimensionKind::Distance => Err(Unmeasurable::NotParallel),
                None => Err(Unmeasurable::NotSquare),
            };
            let lines = [ends(one)?, ends(two)?];
            // the axis of the view the lines run along
            let along = match kind {
                DimensionKind::DistanceX | DimensionKind::DistanceY => {
                    let k = usize::from(kind == DimensionKind::DistanceY);
                    // each line runs square to the axis it measures along
                    if lines
                        .iter()
                        .any(|[(_, a), (_, b)]| (coord(*a, k) - coord(*b, k)).abs() > tol)
                    {
                        return Err(Unmeasurable::NotSquare);
                    }
                    other_axis(k)
                }
                DimensionKind::Distance
                | DimensionKind::Diameter
                | DimensionKind::Radius
                | DimensionKind::Angle
                | DimensionKind::Thread => {
                    let unit = |[(a, _), (b, _)]: [(Vec3, [f64; 2]); 2]| {
                        let d = sub(b, a);
                        let n = dot(d, d).sqrt();
                        [d[0] / n, d[1] / n, d[2] / n]
                    };
                    let [first, second] = lines;
                    let c = cross(unit(first), unit(second));
                    if dot(c, c).sqrt() > TOL {
                        return Err(Unmeasurable::NotParallel);
                    }
                    let [(_, a), (_, b)] = first;
                    usize::from((b[1] - a[1]).abs() >= (b[0] - a[0]).abs())
                }
            };
            let (axis, high) = side.map_or((along, false), DimensionSide::end);
            if axis != along {
                return Err(Unmeasurable::SideNotAlongTheLines);
            }
            let foot = |[a, b]: [(Vec3, [f64; 2]); 2]| {
                if (coord(a.1, axis) <= coord(b.1, axis)) != high {
                    a
                } else {
                    b
                }
            };
            let [first, second] = lines;
            let (f, g) = (foot(first), foot(second));
            let feet = [
                (f, foot_pick(one, f.1, geometry, shape, tol)),
                (g, foot_pick(two, g.1, geometry, shape, tol)),
            ];
            let value = match kind {
                DimensionKind::DistanceX => (f.1[0] - g.1[0]).abs(),
                DimensionKind::DistanceY => (f.1[1] - g.1[1]).abs(),
                DimensionKind::Distance
                | DimensionKind::Diameter
                | DimensionKind::Radius
                | DimensionKind::Angle
                | DimensionKind::Thread => {
                    // parallel lines: the feet measure their distance apart
                    // only if the one is square across from the other
                    let [(a, _), (b, _)] = first;
                    let span = sub(b, a);
                    let u = {
                        let n = dot(span, span).sqrt();
                        [span[0] / n, span[1] / n, span[2] / n]
                    };
                    let w = sub(g.0, f.0);
                    if dot(w, u).abs() > tol {
                        return Err(Unmeasurable::FeetNotOpposite);
                    }
                    dot(w, w).sqrt()
                }
            };
            (feet.into_iter().map(|(_, p)| p).collect(), value)
        }
        // two edges the view draws as lines, the angle between them where
        // they meet
        (DimensionKind::Angle, [one, two]) => {
            let line = |front: &[&Projected]| match front.first().map(|q| q.curve) {
                Some(Curve2::Line { from, to }) => Ok([from, to]),
                Some(Curve2::Circle { .. } | Curve2::Other) | None => Err(Unmeasurable::NoAngle),
            };
            let value = angle([line(one)?, line(two)?], tol)?;
            (vec![on_edge(one), on_edge(two)], value)
        }
        (DimensionKind::Angle, _) => return Err(Unmeasurable::NoAngle),
        (DimensionKind::Thread, _) => return Err(Unmeasurable::NoCallout),
        (_, many) => return Err(Unmeasurable::EdgeCount(many.len())),
    };
    let base = set.base();
    // a line the board computed has no vertex of the solid at its feet: the
    // dimension is measured in the view, on the view's vertices alone
    if shown.iter().flatten().any(|q| q.computed) {
        if picks.iter().any(|p| p.view.is_empty()) {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        let mut candidates = vec![Vec::new()];
        for p in &picks {
            candidates = candidates
                .into_iter()
                .flat_map(|c: Vec<ElementName>| {
                    p.view.iter().map(move |v| {
                        let mut c = c.clone();
                        c.push(v.clone());
                        c
                    })
                })
                .collect();
        }
        let mut found: Vec<InView> = candidates
            .into_iter()
            .map(|view_refs| InView {
                view_refs,
                base: Some(base),
                refs: Vec::new(),
                value,
                drawn_as: kind,
                callout: None,
            })
            .collect();
        return Ok(if found.len() == 1 {
            match found.pop() {
                Some(one) => Resolution::Resolved(one),
                None => Resolution::Lost(LostReason::NoMatch),
            }
        } else {
            Resolution::from_matches(found)
        });
    }
    if picks
        .iter()
        .any(|p| p.view.is_empty() || p.solid.is_empty())
    {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    }
    // every pick has a view element and a solid one (just above)
    let first = |p: &Pick| Some((p.view.first()?.clone(), p.solid.first()?.clone()));
    let Some((view_refs, refs)): Option<(Vec<ElementName>, Vec<ElementName>)> = picks
        .iter()
        .map(first)
        .collect::<Option<Vec<_>>>()
        .map(|v| v.into_iter().unzip())
    else {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    };
    if let Some((i, pick)) = picks
        .iter()
        .enumerate()
        .find(|(_, p)| p.view.len() > 1 || p.solid.len() > 1)
    {
        // each way of reading the one place that is not one element
        let mut candidates = Vec::new();
        for v in &pick.view {
            for s in &pick.solid {
                let (mut vr, mut sr) = (view_refs.clone(), refs.clone());
                if let (Some(vi), Some(si)) = (vr.get_mut(i), sr.get_mut(i)) {
                    vi.clone_from(v);
                    si.clone_from(s);
                }
                candidates.push(InView {
                    view_refs: vr,
                    base: Some(base),
                    refs: sr,
                    value,
                    drawn_as: kind,
                    callout: None,
                });
            }
        }
        return Ok(Resolution::from_matches(candidates));
    }
    Ok(Resolution::Resolved(InView {
        view_refs,
        base: Some(base),
        refs,
        value,
        drawn_as: kind,
        callout: None,
    }))
}

/// A distance across or up a set of circles, centre to centre: between the
/// two furthest apart along the axis measured; of the centres at either
/// extreme, the one on the side the dimension is placed (by default the
/// lowest across the axis: below for a distance across, left for one up).
/// The view draws a vertex at each circle's centre, and each centre must be
/// exactly one of them, by coincidence. A centre is no element of the solid,
/// so the dimension is measured in the view.
fn between_centres(
    view: &View,
    geometry: &ViewGeometry,
    kind: DimensionKind,
    side: Option<DimensionSide>,
    centres: &[[f64; 2]],
    base: NodeId,
) -> Result<Resolution<InView>, Unmeasurable> {
    let tol = view.tolerance();
    let k = usize::from(kind == DimensionKind::DistanceY);
    let (axis, high) = side.map_or((other_axis(k), false), DimensionSide::end);
    if axis == k {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let extreme = |pick_max: bool| {
        let along = centres.iter().map(|c| coord(*c, k)).fold(
            if pick_max {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            },
            |m, v| {
                if pick_max { m.max(v) } else { m.min(v) }
            },
        );
        centres
            .iter()
            .filter(|c| (coord(**c, k) - along).abs() <= tol)
            .copied()
            .fold(None, |best: Option<[f64; 2]>, c| match best {
                Some(b) if (coord(b, axis) <= coord(c, axis)) != high => Some(b),
                Some(_) | None => Some(c),
            })
    };
    let (Some(a), Some(b)) = (extreme(false), extreme(true)) else {
        return Err(Unmeasurable::EdgeCount(centres.len()));
    };
    if (coord(a, k) - coord(b, k)).abs() <= tol {
        return Err(Unmeasurable::NotSquare);
    }
    let mut view_refs = Vec::with_capacity(2);
    for c in [a, b] {
        let there: Vec<&ViewVertex> = geometry
            .vertices
            .iter()
            .filter(|v| (v.at[0] - c[0]).abs() <= tol && (v.at[1] - c[1]).abs() <= tol)
            .collect();
        match there.as_slice() {
            [] => return Ok(Resolution::Lost(LostReason::NoMatch)),
            [v] => view_refs.push(v.name.clone()),
            many => {
                return Ok(Resolution::from_matches(
                    many.iter()
                        .map(|v| InView {
                            view_refs: vec![v.name.clone()],
                            base: Some(base),
                            refs: Vec::new(),
                            value: 0.0,
                            drawn_as: kind,
                            callout: None,
                        })
                        .collect(),
                ));
            }
        }
    }
    Ok(Resolution::Resolved(InView {
        view_refs,
        base: Some(base),
        refs: Vec::new(),
        value: (coord(a, k) - coord(b, k)).abs(),
        drawn_as: kind,
        callout: None,
    }))
}

/// A dimension resolved in a section: on what the cut shows of the faces it
/// names. A bore (a cylinder whose axis lies square to the section's normal)
/// is cut in two lines, parallel to its axis, either side of it, as far apart
/// as the chord the plane cuts (its diameter where the plane holds the axis),
/// as long as the face runs along its axis. A dimension is drawn on one line
/// or between the two, at their feet on its side, as anywhere else; a
/// diameter across the two is the distance across them (drawn as one, across
/// or up the view). Every line must be one of the view's edges and every foot
/// one of its vertices, matched by coincidence; what the cut shows is not an
/// element of the solid, so the dimension is measured in the view.
/// What an interface draws in a view, its geometry placed in the
/// assembly's frame: a face seen edge-on, a line (its ends in the view); a
/// cylinder seen end-on, its circle's centre.
enum Drawn {
    Line([f64; 2], [f64; 2]),
    Centre([f64; 2]),
}

fn drawn(view: &View, centre: Vec3, g: &InterfaceGeometry, tol: f64) -> Option<Drawn> {
    let (d, x, y) = (view.direction(), view.x_direction(), view.y_direction());
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    match g {
        InterfaceGeometry::Plane(p) => {
            // seen edge-on: its normal square to the direction of view
            if dot(p.normal, d).abs() > TOL {
                return None;
            }
            let points: Vec<[f64; 2]> = p
                .outline
                .iter()
                .flat_map(|c| match *c {
                    Curve::Line { from, to } => vec![at(from), at(to)],
                    Curve::Circle {
                        centre: c,
                        axis,
                        radius,
                    } => {
                        // a round edge of an edge-on face reaches its radius
                        // either way along the face, across the view
                        let u = cross(axis, d);
                        let n = dot(u, u).sqrt();
                        if n <= TOL {
                            return Vec::new();
                        }
                        let u = u.map(|v| v / n * radius);
                        vec![at(crate::topology::zip3(c, u, |a, b| a + b)), at(sub(c, u))]
                    }
                    Curve::Other => Vec::new(),
                })
                .collect();
            let first = *points.first()?;
            // the axis the line runs along: the one its points spread over
            let spread = |k: usize| {
                let (lo, hi) = points
                    .iter()
                    .map(|q| coord(*q, k))
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
                        (l.min(v), h.max(v))
                    });
                hi - lo
            };
            let along = usize::from(spread(1) > spread(0));
            let end = |high: bool| {
                points.iter().copied().fold(first, |best, q| {
                    let further = if high {
                        coord(q, along) > coord(best, along)
                    } else {
                        coord(q, along) < coord(best, along)
                    };
                    if further { q } else { best }
                })
            };
            let (a, b) = (end(false), end(true));
            if (coord(a, along) - coord(b, along)).abs() <= tol {
                return None;
            }
            Some(Drawn::Line(a, b))
        }
        InterfaceGeometry::Cylinder(c) | InterfaceGeometry::Cone(c) => {
            ((dot(c.direction, d).abs() - 1.0).abs() <= TOL).then(|| Drawn::Centre(at(c.point)))
        }
        InterfaceGeometry::Holes(_) => None,
    }
}

/// Resolve a dimension in a view of the assembly between an interface of
/// each of two instances, their geometry placed where the instances are
/// (T3.4: the centre distance of two caps' seats). Each must be drawn as
/// one thing: a face seen edge-on is a line, which a distance across or up
/// measures square to (the line runs the other way), from its end on the
/// side the dimension is placed (by default the lowest along it, as between
/// two of a part's lines); a bore seen end-on is its centre. Each end is
/// one of the view's vertices, matched by coincidence: none is Lost-in-view,
/// several Ambiguous. Measured in the view: an assembly's view reads no
/// solid's elements, so the dimension has only 2D references.
pub fn resolve_between(
    view: &View,
    geometry: &ViewGeometry,
    measure: impl Into<Measure>,
    ends: [&InterfaceGeometry; 2],
) -> Result<Resolution<InView>, Unmeasurable> {
    let Measure { kind, side } = measure.into();
    // the report's precision, at the least: placed geometry is a sum of turns
    let tol = view.tolerance().max(1e-6);
    let k = match kind {
        DimensionKind::DistanceX => 0,
        DimensionKind::DistanceY => 1,
        DimensionKind::Angle => return angle_between(view, geometry, ends, tol),
        DimensionKind::Thread => return Err(Unmeasurable::NoCallout),
        DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => {
            return Err(Unmeasurable::BetweenNeedsAnAxis);
        }
    };
    let along = other_axis(k);
    let (axis, high) = side.map_or((along, false), DimensionSide::end);
    if axis != along {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let [a, b] = ends;
    let mut points = Vec::with_capacity(2);
    for g in [a, b] {
        let point = match drawn(view, geometry.centre, g, tol) {
            Some(Drawn::Centre(c)) => c,
            Some(Drawn::Line(p, q)) => {
                // square to the axis measured along
                if (coord(p, k) - coord(q, k)).abs() > tol {
                    return Err(Unmeasurable::NotSquare);
                }
                if (coord(p, axis) <= coord(q, axis)) != high {
                    p
                } else {
                    q
                }
            }
            None => return Err(Unmeasurable::NotDrawnAsOne),
        };
        points.push(point);
    }
    let picks: Vec<Vec<ElementName>> = points
        .iter()
        .map(|p| {
            geometry
                .vertices
                .iter()
                .filter(|v| (v.at[0] - p[0]).abs() <= tol && (v.at[1] - p[1]).abs() <= tol)
                .map(|v| v.name.clone())
                .collect()
        })
        .collect();
    let value = match points.as_slice() {
        [p, q] => (coord(*p, k) - coord(*q, k)).abs(),
        _ => return Err(Unmeasurable::NotDrawnAsOne),
    };
    if picks.iter().any(Vec::is_empty) {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    }
    let reading = |view_refs: Vec<ElementName>| InView {
        view_refs,
        base: None,
        refs: Vec::new(),
        value,
        drawn_as: kind,
        callout: None,
    };
    match picks.as_slice() {
        [one, two] if one.len() == 1 && two.len() == 1 => Ok(Resolution::Resolved(reading(
            one.iter().chain(two).cloned().collect(),
        ))),
        [one, two] => Ok(Resolution::from_matches(
            one.iter()
                .flat_map(|v| two.iter().map(move |w| reading(vec![v.clone(), w.clone()])))
                .collect(),
        )),
        _ => Err(Unmeasurable::NotDrawnAsOne),
    }
}

/// The angle, in degrees, between two lines of a view where they meet, as
/// TechDraw's `Angle` measures it between two edges: from the point the
/// lines meet out to each line's further end. Refused for parallel lines.
fn angle([a, b]: [[[f64; 2]; 2]; 2], tol: f64) -> Result<f64, Unmeasurable> {
    let dir = |[p, q]: [[f64; 2]; 2]| [q[0] - p[0], q[1] - p[1]];
    let (u, v) = (dir(a), dir(b));
    let det = u[0] * v[1] - u[1] * v[0];
    let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
    if lu <= tol || lv <= tol || (det / (lu * lv)).abs() <= TOL {
        return Err(Unmeasurable::NoAngle);
    }
    // where the lines meet: a[0] + t u on b's line
    let w = [b[0][0] - a[0][0], b[0][1] - a[0][1]];
    let t = (w[0] * v[1] - w[1] * v[0]) / det;
    let apex = [a[0][0] + t * u[0], a[0][1] + t * u[1]];
    let out = |[p, q]: [[f64; 2]; 2]| {
        let far = |e: [f64; 2]| (e[0] - apex[0]).hypot(e[1] - apex[1]);
        let e = if far(q) >= far(p) { q } else { p };
        [e[0] - apex[0], e[1] - apex[1]]
    };
    let (x, y) = (out(a), out(b));
    let cos = (x[0] * y[0] + x[1] * y[1]) / (x[0].hypot(x[1]) * y[0].hypot(y[1]));
    Ok(cos.clamp(-1.0, 1.0).acos().to_degrees())
}

/// The angle between an interface of each of two instances, each a face
/// seen edge-on (T6.6, cad-core-013 ruling 1): the line each draws in the
/// view runs square to its normal in the view's plane, and the board's
/// number is the angle between the two lines where they meet. It is drawn
/// on the view's edges that lie along each line and share some of its
/// length (an edge the view draws further, where another instance's face
/// runs on in line with it, reads the same angle), matched by coincidence:
/// none is Lost-in-view; several that draw the one curve (two instances'
/// edges drawn over each other, a part flush with another) are one line of
/// the drawing, read by the first the view names; several different ones,
/// Ambiguous. Measured in the view.
fn angle_between(
    view: &View,
    geometry: &ViewGeometry,
    ends: [&InterfaceGeometry; 2],
    tol: f64,
) -> Result<Resolution<InView>, Unmeasurable> {
    let mut lines = Vec::with_capacity(2);
    for g in ends {
        match drawn(view, geometry.centre, g, tol) {
            Some(Drawn::Line(p, q)) => lines.push([p, q]),
            Some(Drawn::Centre(_)) | None => return Err(Unmeasurable::NotDrawnAsOne),
        }
    }
    let [one, two] = lines.as_slice() else {
        return Err(Unmeasurable::NotDrawnAsOne);
    };
    let value = angle([*one, *two], tol)?;
    let picks: Vec<Vec<ElementName>> = [one, two]
        .iter()
        .map(|l| {
            geometry
                .edges
                .iter()
                .filter(|e| overlaps(&e.curve, **l, tol))
                .fold(Vec::<&ViewEdge>::new(), |mut kept, e| {
                    if !kept.iter().any(|o| o.curve.same(&e.curve, tol)) {
                        kept.push(e);
                    }
                    kept
                })
                .into_iter()
                .map(|e| e.name.clone())
                .collect()
        })
        .collect();
    if picks.iter().any(Vec::is_empty) {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    }
    let reading = |view_refs: Vec<ElementName>| InView {
        view_refs,
        base: None,
        refs: Vec::new(),
        value,
        drawn_as: DimensionKind::Angle,
        callout: None,
    };
    match picks.as_slice() {
        [a, b] => Ok(Resolution::from_matches(
            a.iter()
                .flat_map(|v| b.iter().map(move |w| reading(vec![v.clone(), w.clone()])))
                .collect(),
        )),
        _ => Err(Unmeasurable::NotDrawnAsOne),
    }
}

/// Whether a view's edge is a line on the line through `ab` sharing some
/// of the segment's length.
fn overlaps(curve: &Curve2, [a, b]: [[f64; 2]; 2], tol: f64) -> bool {
    let Curve2::Line { from, to } = *curve else {
        return false;
    };
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = d[0].hypot(d[1]);
    if len <= tol {
        return false;
    }
    let at = |p: [f64; 2]| {
        let w = [p[0] - a[0], p[1] - a[1]];
        (
            (w[0] * d[0] + w[1] * d[1]) / len,
            (w[0] * d[1] - w[1] * d[0]).abs() / len,
        )
    };
    let ((s, off_s), (t, off_t)) = (at(from), at(to));
    off_s <= tol && off_t <= tol && s.max(t).min(len) - s.min(t).max(0.0) > tol
}

/// Resolve a thread's callout in a view of the assembly (T6.6, cad-core-014
/// ruling 2): on one instance's threaded journal or bore, its geometry
/// placed where the instance is, seen side-on (its axis square to the
/// direction of view, across or up it). The view draws its two outline
/// lines, either side of the axis at the major diameter; the callout is
/// drawn across them between their ends on its side (by default the lower
/// along the axis: the thread's start, for a screw drawn left to right),
/// each one of the view's vertices, matched by coincidence: none is
/// Lost-in-view, several Ambiguous. Its number is the major diameter, its
/// text the designation. Measured in the view.
pub fn resolve_callout(
    view: &View,
    geometry: &ViewGeometry,
    side: Option<DimensionSide>,
    on: &InterfaceGeometry,
    thread: crate::interface::Thread,
) -> Result<Resolution<InView>, Unmeasurable> {
    let InterfaceGeometry::Cylinder(c) = on else {
        return Err(Unmeasurable::NoCallout);
    };
    let tol = view.tolerance().max(1e-6);
    let (d, x, y) = (view.direction(), view.x_direction(), view.y_direction());
    if dot(c.direction, d).abs() > TOL {
        return Err(Unmeasurable::NoCallout);
    }
    let centre = geometry.centre;
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    // the axis runs across the view or up it
    let run = [dot(c.direction, x), dot(c.direction, y)];
    let along = match (run[0].abs() >= 1.0 - TOL, run[1].abs() >= 1.0 - TOL) {
        (true, _) => 0,
        (false, true) => 1,
        (false, false) => return Err(Unmeasurable::NoCallout),
    };
    let (axis, high) = side.map_or((along, false), DimensionSide::end);
    if axis != along {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let u = cross(d, c.direction);
    let r = c.diameter / 2.0;
    let end = crate::topology::zip3(c.point, c.direction, |p, v| p + v * c.length);
    let mut feet = Vec::with_capacity(2);
    for k in [-r, r] {
        let off = |p: Vec3| crate::topology::zip3(p, u, |p, v| p + v * k);
        let (a, b) = (at(off(c.point)), at(off(end)));
        feet.push(if (coord(a, axis) <= coord(b, axis)) != high {
            a
        } else {
            b
        });
    }
    let picks: Vec<Vec<ElementName>> = feet
        .iter()
        .map(|p| {
            geometry
                .vertices
                .iter()
                .filter(|v| (v.at[0] - p[0]).abs() <= tol && (v.at[1] - p[1]).abs() <= tol)
                .map(|v| v.name.clone())
                .collect()
        })
        .collect();
    if picks.iter().any(Vec::is_empty) {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    }
    let drawn_as = if along == 0 {
        DimensionKind::DistanceY
    } else {
        DimensionKind::DistanceX
    };
    let reading = |view_refs: Vec<ElementName>| InView {
        view_refs,
        base: None,
        refs: Vec::new(),
        value: c.diameter,
        drawn_as,
        callout: Some(thread.designation()),
    };
    match picks.as_slice() {
        [a, b] => Ok(Resolution::from_matches(
            a.iter()
                .flat_map(|v| b.iter().map(move |w| reading(vec![v.clone(), w.clone()])))
                .collect(),
        )),
        _ => Err(Unmeasurable::NoCallout),
    }
}

/// A line of a view: each end in the solid and in the view.
type Cut = [(Vec3, [f64; 2]); 2];

/// Whether a view's edge is a line lying along the segment `ab`, within it.
fn lies_in(curve: &Curve2, [a, b]: [[f64; 2]; 2], tol: f64) -> bool {
    let Curve2::Line { from, to } = *curve else {
        return false;
    };
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = d[0].hypot(d[1]);
    if len <= tol {
        return false;
    }
    let on = |p: [f64; 2]| {
        let w = [p[0] - a[0], p[1] - a[1]];
        let t = (w[0] * d[0] + w[1] * d[1]) / len;
        let off = (w[0] * d[1] - w[1] * d[0]).abs() / len;
        off <= tol && t >= -tol && t <= len + tol
    };
    on(from) && on(to)
}

/// The line a face seen edge-on in a section, on the plane through `origin`
/// with normal `n`, is cut along (T4.5, cad-core-002
/// ruling 4): a turned shoulder or end, square to the cut, bounded by circles
/// about its own normal. Each circle seen edge-on projects as a line whose
/// ends are computed: its centre brought onto the plane, and as far either
/// way across the axis as the circle reaches there. The face is cut between
/// its outer circle's ends and its inner's, on each side of the axis: the
/// half the dimension is placed on (`side`, by default the lower end along
/// the line), or for a disc the whole of it. `None` where its circles do not
/// reach the plane; refused where it has no circle about its normal.
fn edge_on_cut(
    shape: &Shape,
    face: &ElementName,
    normal: Vec3,
    (n, origin): (Vec3, Vec3),
    side: Option<DimensionSide>,
    at: &dyn Fn(Vec3) -> [f64; 2],
    tol: f64,
) -> Result<Option<Cut>, Unmeasurable> {
    let circles: Vec<(Vec3, f64)> = boundary(shape, face)
        .filter_map(|e| match e.curve {
            Curve::Circle {
                centre,
                axis,
                radius,
            } if (dot(axis, normal).abs() - 1.0).abs() <= TOL => Some((centre, radius)),
            Curve::Circle { .. } | Curve::Line { .. } | Curve::Other => None,
        })
        .collect();
    let Some(&(c, outer)) = circles.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
        // no circle about its normal: a planar wall (T6.6)
        return Ok(planar_cut(shape, face, normal, (n, origin), at, tol));
    };
    let inner = circles
        .iter()
        .filter(|(o, _)| crate::topology::near3(*o, c))
        .map(|(_, r)| *r)
        .fold(outer, f64::min);
    let off = dot(sub(c, origin), n);
    if off.abs() >= outer - tol {
        return Ok(None);
    }
    let reach = |r: f64| {
        if off.abs() < r - tol {
            (r * r - off * off).sqrt()
        } else {
            0.0
        }
    };
    let (big, small) = (reach(outer), reach(inner));
    let foot = sub(c, [n[0] * off, n[1] * off, n[2] * off]);
    let across = cross(n, normal);
    let point = |k: f64| {
        let q = [
            foot[0] + across[0] * k,
            foot[1] + across[1] * k,
            foot[2] + across[2] * k,
        ];
        (q, at(q))
    };
    if small <= tol || (inner - outer).abs() <= tol {
        return Ok(Some([point(-big), point(big)]));
    }
    // the half on the side placed: along the line, the lower end by default
    let [(_, a), (_, b)] = [point(-big), point(big)];
    let run = usize::from((b[1] - a[1]).abs() >= (b[0] - a[0]).abs());
    let (axis, high) = side.map_or((run, false), DimensionSide::end);
    if axis != run {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let lower_first = coord(a, run) <= coord(b, run);
    Ok(Some(if lower_first != high {
        [point(-big), point(-small)]
    } else {
        [point(small), point(big)]
    }))
}

/// The line a planar face seen edge-on in a section is cut along, where it
/// has no circle about its normal (a wall, a rail's side; T6.6, the V&S gaps
/// table, cad-ref-006 ruling 4): the line the section's plane and the face's
/// meet in, from the furthest to the furthest point either way along it at
/// which the plane crosses the face's straight edges (or holds an end of
/// one). `None` where the plane misses the face.
fn planar_cut(
    shape: &Shape,
    face: &ElementName,
    normal: Vec3,
    (n, origin): (Vec3, Vec3),
    at: &dyn Fn(Vec3) -> [f64; 2],
    tol: f64,
) -> Option<Cut> {
    let off = |q: Vec3| dot(sub(q, origin), n);
    let mut points: Vec<Vec3> = Vec::new();
    for e in boundary(shape, face) {
        let Curve::Line { from, to } = e.curve else {
            continue;
        };
        let (a, b) = (off(from), off(to));
        if a.abs() <= tol {
            points.push(from);
        }
        if b.abs() <= tol {
            points.push(to);
        }
        if (a < -tol && b > tol) || (a > tol && b < -tol) {
            let t = a / (a - b);
            points.push(crate::topology::zip3(from, to, |p, q| p + (q - p) * t));
        }
    }
    let along = cross(n, normal);
    let first = *points.first()?;
    let param = |q: Vec3| dot(sub(q, first), along);
    let low = points
        .iter()
        .copied()
        .min_by(|p, q| param(*p).total_cmp(&param(*q)))?;
    let high = points
        .iter()
        .copied()
        .max_by(|p, q| param(*p).total_cmp(&param(*q)))?;
    (param(high) - param(low) > tol).then(|| [(low, at(low)), (high, at(high))])
}

fn resolve_in_section(
    view: &View,
    section: &Section,
    geometry: &ViewGeometry,
    kind: DimensionKind,
    side: Option<DimensionSide>,
    set: &ElementSet,
    shape: &Shape,
) -> Result<Resolution<InView>, Unmeasurable> {
    let tol = view.tolerance();
    let (x, y) = (view.x_direction(), view.y_direction());
    let centre = geometry.centre;
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    let n = section.normal;
    let scaled = |v: Vec3, k: f64| [v[0] * k, v[1] * k, v[2] * k];
    let add = |a: Vec3, b: Vec3| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    if set.faces().is_empty() {
        return Err(Unmeasurable::NotCut);
    }
    let mut lines: Vec<[(Vec3, [f64; 2]); 2]> = Vec::new();
    // which of the lines are faces seen edge-on, whose cut the view may draw
    // in pieces (a slot let into an end face)
    let mut edge_on: Vec<bool> = Vec::new();
    for f in set.faces() {
        // a face square to the cut (a turned shoulder or end): seen edge-on
        if let Surface::Plane { normal, .. } = f.surface
            && dot(normal, n).abs() <= TOL
        {
            let Some(origin) = section.origin else {
                return Ok(Resolution::Lost(LostReason::NoMatch));
            };
            let Some(line) = edge_on_cut(shape, &f.name, normal, (n, origin), side, &at, tol)?
            else {
                return Ok(Resolution::Lost(LostReason::NoMatch));
            };
            lines.push(line);
            edge_on.push(true);
            continue;
        }
        let Surface::Cylinder {
            axis,
            radius,
            point,
        } = f.surface
        else {
            return Err(Unmeasurable::NotCut);
        };
        if dot(axis, n).abs() > TOL {
            return Err(Unmeasurable::NotCut);
        }
        // how far the axis lies from the plane: the plane misses or grazes it
        let Some(origin) = section.origin else {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        };
        let off = dot(sub(point, origin), n);
        if off.abs() >= radius - tol {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        let half = (radius * radius - off * off).sqrt();
        let foot = sub(point, scaled(n, off));
        let across = cross(n, axis);
        // the face's run along its axis, from what bounds it
        let along = |q: Vec3| dot(sub(q, point), axis);
        let ts: Vec<f64> = boundary(shape, &f.name)
            .flat_map(|e| match e.curve {
                Curve::Line { from, to } => vec![along(from), along(to)],
                Curve::Circle { centre: c, .. } => vec![along(c)],
                Curve::Other => vec![],
            })
            .collect();
        let (t0, t1) = (
            ts.iter().copied().fold(f64::INFINITY, f64::min),
            ts.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        );
        if ts.is_empty() || t1 - t0 <= tol {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        for k in [-half, half] {
            let a = add(add(foot, scaled(across, k)), scaled(axis, t0));
            let b = add(add(foot, scaled(across, k)), scaled(axis, t1));
            lines.push([(a, at(a)), (b, at(b))]);
            edge_on.push(false);
        }
    }
    // each line the cut shows is drawn: one of the view's edges lies on it,
    // or for a face seen edge-on, in it (the feet, not the lines, are what
    // the dimension is drawn on)
    for ([(_, a), (_, b)], whole) in lines.iter().zip(edge_on.iter().map(|e| !e)) {
        let line = Curve2::Line { from: *a, to: *b };
        let drawn = geometry.edges.iter().any(|e| {
            if whole {
                e.curve.same(&line, tol)
            } else {
                lies_in(&e.curve, [*a, *b], tol)
            }
        });
        if !drawn {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
    }
    if side.is_some() && lines.len() == 1 {
        return Err(Unmeasurable::SideOnOneElement);
    }
    let [one, two] = lines.as_slice() else {
        return Err(Unmeasurable::EdgeCount(lines.len()));
    };
    let run = |l: &[(Vec3, [f64; 2]); 2]| {
        let [(_, a), (_, b)] = l;
        usize::from((b[1] - a[1]).abs() >= (b[0] - a[0]).abs())
    };
    let along = run(one);
    let (drawn_as, k) = match kind {
        DimensionKind::DistanceX => (kind, 0),
        DimensionKind::DistanceY => (kind, 1),
        DimensionKind::Diameter | DimensionKind::Distance => (
            if along == 1 {
                DimensionKind::DistanceX
            } else {
                DimensionKind::DistanceY
            },
            other_axis(along),
        ),
        DimensionKind::Radius => return Err(Unmeasurable::NotACircle),
        DimensionKind::Angle => return Err(Unmeasurable::NoAngle),
        DimensionKind::Thread => return Err(Unmeasurable::NoCallout),
    };
    if k == along || run(two) != along {
        return Err(Unmeasurable::NotSquare);
    }
    let (axis, high) = side.map_or((along, false), DimensionSide::end);
    if axis != along {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let mut view_refs = Vec::with_capacity(2);
    let mut feet = Vec::with_capacity(2);
    for [a, b] in [one, two] {
        let foot = if (coord(a.1, axis) <= coord(b.1, axis)) != high {
            a.1
        } else {
            b.1
        };
        let there: Vec<&ViewVertex> = geometry
            .vertices
            .iter()
            .filter(|v| (v.at[0] - foot[0]).abs() <= tol && (v.at[1] - foot[1]).abs() <= tol)
            .collect();
        match there.as_slice() {
            [] => return Ok(Resolution::Lost(LostReason::NoMatch)),
            [v] => view_refs.push(v.name.clone()),
            many => {
                return Ok(Resolution::from_matches(
                    many.iter()
                        .map(|v| InView {
                            view_refs: vec![v.name.clone()],
                            base: Some(set.base()),
                            refs: Vec::new(),
                            value: 0.0,
                            drawn_as,
                            callout: None,
                        })
                        .collect(),
                ));
            }
        }
        feet.push(foot);
    }
    // a foot for each of the two lines (the loop above)
    let [f, g] = feet.as_slice() else {
        return Err(Unmeasurable::EdgeCount(feet.len()));
    };
    let value = match kind {
        DimensionKind::Distance => {
            // parallel lines in the plane, which the view sees square on
            let w = [g[0] - f[0], g[1] - f[1]];
            if coord(w, along).abs() > tol {
                return Err(Unmeasurable::FeetNotOpposite);
            }
            coord(w, k).abs()
        }
        DimensionKind::DistanceX
        | DimensionKind::DistanceY
        | DimensionKind::Diameter
        | DimensionKind::Radius
        | DimensionKind::Angle
        | DimensionKind::Thread => (coord(*f, k) - coord(*g, k)).abs(),
    };
    Ok(Resolution::Resolved(InView {
        view_refs,
        base: Some(set.base()),
        refs: Vec::new(),
        value,
        drawn_as,
        callout: None,
    }))
}
