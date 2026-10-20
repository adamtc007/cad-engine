//! Layer 9, drawing: sheets, the views projected on them and the dimensions
//! that annotate the views (V&S: The board, layer 9; Appendix A, View-side
//! references).
//!
//! A view `projects` a solid; a dimension `annotates` a view. A dimension's
//! reference is resolved twice: to the solid's 3D elements (layer 2, as every
//! reference is), and then to the view's own 2D edges, by projecting each 3D
//! edge with the view's direction and matching what the kernel reported of the
//! view by geometric coincidence, never by an index. Resolved / Ambiguous /
//! Lost as everywhere else: an edge hidden in the view, or seen end-on, is
//! Lost-in-view, not an error of the model. The value a dimension shows is a
//! realised fact; the board's own number is what the projection gives, and the
//! two are asserted equal (Law 6).

use crate::board::NodeId;
use crate::frame::{cross, sub};
use crate::reference::{LostReason, Resolution};
use crate::select::ElementSet;
use crate::topology::{Curve, EdgeInfo, ElementName, Shape, Surface, TOL, Vec3, dot};

/// A sheet on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SheetId(pub(crate) usize);

/// A view on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ViewId(pub(crate) usize);

/// A dimension on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DimensionId(pub(crate) usize);

/// The sizes of sheet the language draws on: ISO 216, landscape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SheetSize {
    A4,
}

impl SheetSize {
    pub const ALL: [SheetSize; 1] = [SheetSize::A4];

    pub fn name(self) -> &'static str {
        match self {
            SheetSize::A4 => "A4",
        }
    }

    pub fn parse(s: &str) -> Option<SheetSize> {
        SheetSize::ALL.into_iter().find(|k| k.name() == s)
    }
}

/// Which way a view looks at the solid: the drawing office's names for the
/// three principal views (third angle; the build axis is up).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Projection {
    /// Looking at the front (-y side), the x axis to the right, z up.
    Front,
    /// Looking down on the top (+z side), x to the right, y up the sheet.
    Top,
    /// Looking at the right (+x side), y to the right, z up.
    Right,
}

impl Projection {
    pub const ALL: [Projection; 3] = [Projection::Front, Projection::Top, Projection::Right];

    pub fn name(self) -> &'static str {
        match self {
            Projection::Front => "front",
            Projection::Top => "top",
            Projection::Right => "right",
        }
    }

    pub fn parse(s: &str) -> Option<Projection> {
        Projection::ALL.into_iter().find(|p| p.name() == s)
    }

    /// From the solid towards the viewer.
    pub fn direction(self) -> Vec3 {
        match self {
            Projection::Front => [0.0, -1.0, 0.0],
            Projection::Top => [0.0, 0.0, 1.0],
            Projection::Right => [1.0, 0.0, 0.0],
        }
    }

    /// The direction that runs to the right across the view.
    pub fn x_direction(self) -> Vec3 {
        match self {
            Projection::Front | Projection::Top => [1.0, 0.0, 0.0],
            Projection::Right => [0.0, 1.0, 0.0],
        }
    }

    /// The direction that runs up the view: direction × x direction.
    pub fn y_direction(self) -> Vec3 {
        cross(self.direction(), self.x_direction())
    }
}

/// What a dimension measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DimensionKind {
    /// The true length of one edge, or the distance between two parallel ones.
    Distance,
    /// Across the view, along its x direction.
    DistanceX,
    /// Up the view, along its y direction.
    DistanceY,
    Diameter,
    Radius,
}

impl DimensionKind {
    pub const ALL: [DimensionKind; 5] = [
        DimensionKind::Distance,
        DimensionKind::DistanceX,
        DimensionKind::DistanceY,
        DimensionKind::Diameter,
        DimensionKind::Radius,
    ];

    pub fn name(self) -> &'static str {
        match self {
            DimensionKind::Distance => "distance",
            DimensionKind::DistanceX => "distance-x",
            DimensionKind::DistanceY => "distance-y",
            DimensionKind::Diameter => "diameter",
            DimensionKind::Radius => "radius",
        }
    }

    pub fn parse(s: &str) -> Option<DimensionKind> {
        DimensionKind::ALL.into_iter().find(|k| k.name() == s)
    }
}

/// What a sheet is written out as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExportFormat {
    Dxf,
    Svg,
    Pdf,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 3] = [ExportFormat::Dxf, ExportFormat::Svg, ExportFormat::Pdf];

    pub fn name(self) -> &'static str {
        match self {
            ExportFormat::Dxf => "dxf",
            ExportFormat::Svg => "svg",
            ExportFormat::Pdf => "pdf",
        }
    }

    pub fn parse(s: &str) -> Option<ExportFormat> {
        ExportFormat::ALL.into_iter().find(|f| f.name() == s)
    }

    /// A page as SVG or PDF (template, views, dimensions) is drawn only by
    /// the GUI's renderer (V&S Appendix A); DXF is written headless.
    pub fn needs_gui(self) -> bool {
        match self {
            ExportFormat::Dxf => false,
            ExportFormat::Svg | ExportFormat::Pdf => true,
        }
    }
}

/// A sheet to be written out: as what, and where, relative to the build's
/// output directory.
#[derive(Clone, Debug, PartialEq)]
pub struct Export {
    pub(crate) sheet: SheetId,
    pub(crate) format: ExportFormat,
    pub(crate) path: String,
}

impl Export {
    pub fn sheet(&self) -> SheetId {
        self.sheet
    }

    pub fn format(&self) -> ExportFormat {
        self.format
    }

    /// Relative to the build's output directory, and inside it.
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// A sheet: a name and a size.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub(crate) name: String,
    pub(crate) size: SheetSize,
}

impl Sheet {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn size(&self) -> SheetSize {
        self.size
    }
}

/// A view: the solid it projects, the sheet it is on, which way it looks, at
/// what scale and where on the sheet (its centre, mm from the lower left).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub(crate) name: String,
    pub(crate) sheet: SheetId,
    pub(crate) projects: NodeId,
    pub(crate) projection: Projection,
    pub(crate) scale: f64,
    pub(crate) at: [f64; 2],
}

impl View {
    pub fn new(
        name: impl Into<String>,
        sheet: SheetId,
        projects: NodeId,
        projection: Projection,
        scale: f64,
        at: [f64; 2],
    ) -> View {
        View {
            name: name.into(),
            sheet,
            projects,
            projection,
            scale,
            at,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sheet(&self) -> SheetId {
        self.sheet
    }

    /// The solid the view projects (the `projects` edge).
    pub fn projects(&self) -> NodeId {
        self.projects
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }

    /// Drawn size over true size: 1:2 is 0.5.
    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn at(&self) -> [f64; 2] {
        self.at
    }

    /// Two points of a view coincide within OCCT's tolerance on the sheet:
    /// 1e-7 mm drawn, so 1e-7 / scale in the solid's own millimetres.
    fn tolerance(&self) -> f64 {
        TOL / self.scale
    }
}

/// A dimension: the view it annotates, what it measures, and the reference
/// to the solid's elements it is drawn on.
#[derive(Clone, Debug, PartialEq)]
pub struct Dimension {
    pub(crate) name: String,
    pub(crate) view: ViewId,
    pub(crate) kind: DimensionKind,
    pub(crate) reference: crate::select::RefId,
}

impl Dimension {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The view the dimension is drawn in (the `annotates` edge).
    pub fn annotates(&self) -> ViewId {
        self.view
    }

    pub fn kind(&self) -> DimensionKind {
        self.kind
    }

    pub fn reference(&self) -> crate::select::RefId {
        self.reference
    }
}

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
    pub name: ElementName,
    pub curve: Curve2,
}

/// One vertex of a view, as the kernel reported it: its name in the view's own
/// geometry (`Vertex2`) and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewVertex {
    pub name: ElementName,
    pub at: [f64; 2],
}

/// What the kernel reported of a view once it was computed: the point of the
/// solid its edges are drawn about, its edges and its vertices.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewGeometry {
    pub centre: Vec3,
    pub edges: Vec<ViewEdge>,
    pub vertices: Vec<ViewVertex>,
}

/// A dimension resolved in its view: what it is drawn on in the view (one of
/// the view's edges, or two of its vertices: its 2D references), what each
/// depicts on the solid (the edge or vertices of the shape of `base` that a
/// true measurement reads: its 3D references), and the board's own number.
#[derive(Clone, Debug, PartialEq)]
pub struct InView {
    pub(crate) view_refs: Vec<ElementName>,
    pub(crate) base: NodeId,
    pub(crate) refs: Vec<ElementName>,
    pub(crate) value: f64,
}

impl InView {
    /// The view's own edge or vertices, as the dimension's 2D references.
    pub fn view_refs(&self) -> &[ElementName] {
        &self.view_refs
    }

    /// The feature whose shape `refs` belong to.
    pub fn base(&self) -> NodeId {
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
}

/// Why a dimension of a kind cannot be drawn on what its reference resolved
/// to in the view: a defect of the source, not of the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmeasurable {
    /// A true distance is drawn on one edge, a distance across or up on one
    /// edge or between two; the view shows this many.
    EdgeCount(usize),
    /// A distance across or up the view between two edges that do not both
    /// run square to it.
    NotSquare,
    /// A diameter or radius is drawn on one circle seen face-on.
    NotACircle,
    /// A distance across a face seen face-on is along the view's x or y.
    FaceOnNeedsAnAxis,
}

/// A 3D edge as the view would draw it, how near the viewer it lies, and for
/// a line each end in the solid and in the view.
struct Projected {
    edge: ElementName,
    curve: Curve2,
    depth: f64,
    ends: Option<[(Vec3, [f64; 2]); 2]>,
    length: f64,
}

fn project(e: &EdgeInfo, p: Projection, centre: Vec3, tol: f64) -> Option<Projected> {
    let (d, x, y) = (p.direction(), p.x_direction(), p.y_direction());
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
        }),
        Curve::Circle { .. } | Curve::Other => None,
    }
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

/// Resolve a dimension's reference, already Resolved to `set` on the solid
/// whose shape is `shape`, in a view the kernel has computed.
///
/// A face seen face-on is dimensioned across: by its two boundary edges
/// furthest apart along the view axis the kind names, each running square to
/// it. Anything else (edges, a face seen edge-on) is what its elements project
/// onto; where several of the solid's edges project onto one place in the
/// view, the one nearest the viewer is the one the view shows. A dimension on
/// one line is drawn on that edge; one between two is drawn between their
/// feet, each line's end lowest across the axis it measures (below the view
/// for a distance across, to its left for one up), which a true measurement
/// reads as the solid's vertices there. Each must match exactly one of the
/// view's edges or vertices, and one of the solid's: none is Lost-in-view
/// (hidden, or not drawn), several is Ambiguous.
pub fn resolve_in_view(
    view: &View,
    geometry: &ViewGeometry,
    kind: DimensionKind,
    set: &ElementSet,
    shape: &Shape,
) -> Result<Resolution<InView>, Unmeasurable> {
    let tol = view.tolerance();
    let p = view.projection;
    let centre = geometry.centre;
    let project = |e: &EdgeInfo| project(e, p, centre, tol);
    // the solid's edges the dimension is drawn on, as the view would draw them
    let face_on = match set.faces() {
        [only] => match only.surface {
            Surface::Plane { normal, .. } => (dot(normal, p.direction()).abs() - 1.0).abs() <= TOL,
            Surface::Cylinder { .. } | Surface::Other => false,
        },
        _ => false,
    };
    let drawn: Vec<Projected> = if face_on {
        let face = &set.faces()[0];
        let across = match kind {
            DimensionKind::DistanceX => 0,
            DimensionKind::DistanceY => 1,
            DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => {
                return Err(Unmeasurable::FaceOnNeedsAnAxis);
            }
        };
        // edges square to the axis measured along, each at one place on it
        let square: Vec<(f64, Projected)> = boundary(shape, &face.name)
            .filter_map(project)
            .filter_map(|q| match q.curve {
                Curve2::Line { from, to } if (from[across] - to[across]).abs() <= tol => {
                    Some((from[across], q))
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
                .flat_map(|f| boundary(shape, &f.name))
                .filter_map(project)
                .collect(),
        }
    };
    // what projects onto one place is one line of the view: the nearest is shown
    let mut groups: Vec<Vec<Projected>> = Vec::new();
    for q in drawn {
        match groups.iter_mut().find(|g| g[0].curve.same(&q.curve, tol)) {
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
        let nearest = everything
            .iter()
            .filter(|q| q.curve.same(&g[0].curve, tol))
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
            .filter(|v| v.curve.same(&front[0].curve, tol))
            .map(|v| v.name.clone())
            .collect(),
        solid: front.iter().map(|q| q.edge.clone()).collect(),
    };
    let (picks, value) = match (kind, shown.as_slice()) {
        (DimensionKind::Diameter | DimensionKind::Radius, [front]) => match front[0].curve {
            Curve2::Circle { radius, .. } => (
                vec![on_edge(front)],
                if kind == DimensionKind::Diameter {
                    2.0 * radius
                } else {
                    radius
                },
            ),
            Curve2::Line { .. } | Curve2::Other => return Err(Unmeasurable::NotACircle),
        },
        (DimensionKind::Diameter | DimensionKind::Radius, _) => {
            return Err(Unmeasurable::NotACircle);
        }
        (
            DimensionKind::Distance | DimensionKind::DistanceX | DimensionKind::DistanceY,
            [front],
        ) => {
            let Curve2::Line { from, to } = front[0].curve else {
                return Err(Unmeasurable::EdgeCount(1));
            };
            let value = match kind {
                // a true length is the solid's, whatever the view foreshortens
                DimensionKind::Distance => front[0].length,
                DimensionKind::DistanceX => (to[0] - from[0]).abs(),
                DimensionKind::DistanceY | DimensionKind::Diameter | DimensionKind::Radius => {
                    (to[1] - from[1]).abs()
                }
            };
            (vec![on_edge(front)], value)
        }
        (DimensionKind::DistanceX | DimensionKind::DistanceY, [one, two]) => {
            let k = usize::from(kind == DimensionKind::DistanceY);
            let other = 1 - k;
            // each line runs square to the axis; its foot is its end lowest across it
            let mut feet = Vec::with_capacity(2);
            for front in [one, two] {
                let Some(ends) = front[0].ends else {
                    return Err(Unmeasurable::NotSquare);
                };
                let [(_, a), (_, b)] = ends;
                if (a[k] - b[k]).abs() > tol {
                    return Err(Unmeasurable::NotSquare);
                }
                let foot = if a[other] <= b[other] { a } else { b };
                // the solid's vertex there, for each edge the view shows there
                let solid = front
                    .iter()
                    .filter_map(|q| q.ends)
                    .flat_map(|ends| ends.into_iter())
                    .filter(|(_, at)| {
                        (at[0] - foot[0]).abs() <= tol && (at[1] - foot[1]).abs() <= tol
                    })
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
                    .filter(|v| {
                        (v.at[0] - foot[0]).abs() <= tol && (v.at[1] - foot[1]).abs() <= tol
                    })
                    .map(|v| v.name.clone())
                    .collect();
                feet.push((foot, Pick { view, solid }));
            }
            let value = (feet[0].0[k] - feet[1].0[k]).abs();
            (feet.into_iter().map(|(_, p)| p).collect(), value)
        }
        (_, many) => return Err(Unmeasurable::EdgeCount(many.len())),
    };
    let base = set.base();
    if picks
        .iter()
        .any(|p| p.view.is_empty() || p.solid.is_empty())
    {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    }
    let first = |p: &Pick| (p.view[0].clone(), p.solid[0].clone());
    let (view_refs, refs): (Vec<ElementName>, Vec<ElementName>) = picks.iter().map(first).unzip();
    if let Some(i) = picks
        .iter()
        .position(|p| p.view.len() > 1 || p.solid.len() > 1)
    {
        // each way of reading the one place that is not one element
        let mut candidates = Vec::new();
        for v in &picks[i].view {
            for s in &picks[i].solid {
                let (mut vr, mut sr) = (view_refs.clone(), refs.clone());
                vr[i] = v.clone();
                sr[i] = s.clone();
                candidates.push(InView {
                    view_refs: vr,
                    base,
                    refs: sr,
                    value,
                });
            }
        }
        return Ok(Resolution::from_matches(candidates));
    }
    Ok(Resolution::Resolved(InView {
        view_refs,
        base,
        refs,
        value,
    }))
}

/// The drawing on a board: what each view and dimension is, and what the
/// kernel made of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Drawing {
    pub(crate) sheets: Vec<Sheet>,
    pub(crate) views: Vec<ViewEntry>,
    pub(crate) dimensions: Vec<DimensionEntry>,
    pub(crate) exports: Vec<Export>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ViewEntry {
    pub(crate) view: View,
    pub(crate) geometry: Option<ViewGeometry>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DimensionEntry {
    pub(crate) dimension: Dimension,
    pub(crate) in_view: Option<Resolution<InView>>,
    /// The value the kernel shows, once it has been read back and agreed.
    pub(crate) measured: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::select::ElementSet;
    use crate::topology::{FaceInfo, Origin, VertexInfo};

    fn name(s: &str) -> ElementName {
        ElementName::new(s)
    }

    /// The 50 mm cube from the origin, as the kernel names it after a pad:
    /// Face1 front (-y), Face2 right (+x), Face3 back, Face4 left, Face5
    /// bottom, Face6 top; its twelve edges with the faces they bound; its
    /// vertices round the bottom from the origin, then round the top.
    fn cube() -> Shape {
        let n = 50.0;
        let face = |i: usize, normal: Vec3, centre: Vec3| FaceInfo {
            name: name(&format!("Face{i}")),
            surface: Surface::Plane {
                normal,
                offset: dot(normal, centre),
            },
            centre,
            boundary: centre,
            area: n * n,
            origin: Origin::Other,
            inward: false,
        };
        let faces = vec![
            face(1, [0.0, -1.0, 0.0], [25.0, 0.0, 25.0]),
            face(2, [1.0, 0.0, 0.0], [50.0, 25.0, 25.0]),
            face(3, [0.0, 1.0, 0.0], [25.0, 50.0, 25.0]),
            face(4, [-1.0, 0.0, 0.0], [0.0, 25.0, 25.0]),
            face(5, [0.0, 0.0, -1.0], [25.0, 25.0, 0.0]),
            face(6, [0.0, 0.0, 1.0], [25.0, 25.0, 50.0]),
        ];
        let edge = |i: usize, from: Vec3, to: Vec3, f: [usize; 2]| EdgeInfo {
            name: name(&format!("Edge{i}")),
            curve: Curve::Line { from, to },
            faces: f.iter().map(|k| name(&format!("Face{k}"))).collect(),
            origin: Origin::Other,
        };
        let edges = vec![
            edge(1, [0.0, 0.0, 0.0], [0.0, 0.0, n], [1, 4]),
            edge(2, [n, 0.0, 0.0], [n, 0.0, n], [1, 2]),
            edge(3, [0.0, 0.0, 0.0], [n, 0.0, 0.0], [1, 5]),
            edge(4, [0.0, 0.0, n], [n, 0.0, n], [1, 6]),
            edge(5, [n, n, 0.0], [n, n, n], [2, 3]),
            edge(6, [n, 0.0, 0.0], [n, n, 0.0], [2, 5]),
            edge(7, [n, 0.0, n], [n, n, n], [2, 6]),
            edge(8, [0.0, n, 0.0], [0.0, n, n], [3, 4]),
            edge(9, [n, n, 0.0], [0.0, n, 0.0], [3, 5]),
            edge(10, [n, n, n], [0.0, n, n], [3, 6]),
            edge(11, [0.0, n, 0.0], [0.0, 0.0, 0.0], [4, 5]),
            edge(12, [0.0, n, n], [0.0, 0.0, n], [4, 6]),
        ];
        let corners = [[0.0, 0.0], [n, 0.0], [n, n], [0.0, n]];
        let vertices = [0.0, n]
            .iter()
            .flat_map(|z| corners.iter().map(move |c| [c[0], c[1], *z]))
            .enumerate()
            .map(|(i, point)| VertexInfo {
                name: name(&format!("Vertex{}", i + 1)),
                point,
            })
            .collect();
        Shape {
            faces,
            edges,
            vertices,
        }
    }

    /// A view of the cube as the kernel draws it: its outline square about the
    /// cube's centre, edges and vertices in the order the kernel numbered them.
    fn view_of_cube(p: Projection, scale: f64) -> (View, ViewGeometry) {
        let line = |i: usize, from: [f64; 2], to: [f64; 2]| ViewEdge {
            name: name(&format!("Edge{i}")),
            curve: Curve2::Line { from, to },
        };
        let h = 25.0;
        let vertex = |i: usize, at: [f64; 2]| ViewVertex {
            name: name(&format!("Vertex{i}")),
            at,
        };
        let geometry = ViewGeometry {
            centre: [25.0, 25.0, 25.0],
            edges: vec![
                line(0, [-h, -h], [-h, h]),
                line(1, [h, -h], [h, h]),
                line(2, [-h, -h], [h, -h]),
                line(3, [-h, h], [h, h]),
            ],
            vertices: vec![
                vertex(0, [-h, -h]),
                vertex(1, [-h, h]),
                vertex(2, [h, -h]),
                vertex(3, [h, h]),
            ],
        };
        (
            View::new("v", SheetId(0), NodeId(1), p, scale, [100.0, 100.0]),
            geometry,
        )
    }

    fn faces(shape: &Shape, names: &[&str]) -> ElementSet {
        ElementSet::of_faces(
            NodeId(1),
            shape
                .faces
                .iter()
                .filter(|f| names.contains(&f.name.as_str()))
                .cloned()
                .collect(),
        )
    }

    fn edges(shape: &Shape, names: &[&str]) -> ElementSet {
        ElementSet::of_edges(
            NodeId(1),
            shape
                .edges
                .iter()
                .filter(|e| names.contains(&e.name.as_str()))
                .cloned()
                .collect(),
        )
    }

    fn resolved(r: Result<Resolution<InView>, Unmeasurable>) -> InView {
        match r {
            Ok(Resolution::Resolved(v)) => v,
            other => panic!("{other:?}"),
        }
    }

    fn names(v: &[ElementName]) -> Vec<&str> {
        v.iter().map(ElementName::as_str).collect()
    }

    /// Across the front face in the front view: between its left and right
    /// edges, at their feet, the view's lower corners and the cube's front
    /// bottom corners, 50 apart.
    #[test]
    fn across_a_face_seen_face_on_is_between_the_feet_of_its_two_extreme_edges() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face1"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex0", "Vertex2"]);
        assert_eq!(names(v.refs()), ["Vertex1", "Vertex2"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
        // up the right face in the right view: its bottom and top edges, at their left ends
        let (view, geometry) = view_of_cube(Projection::Right, 0.5);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceY,
            &faces(&shape, &["Face2"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex0", "Vertex1"]);
        assert_eq!(names(v.refs()), ["Vertex2", "Vertex6"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
    }

    /// The top seen edge-on in the front view is the view's top line; of the
    /// two cube edges that project onto it, the view shows the front one.
    #[test]
    fn what_projects_onto_one_line_is_the_edge_nearest_the_viewer() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face6"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Edge3"]);
        assert_eq!(names(v.refs()), ["Edge4"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
        // the right face's edges: its vertical ones are one line, its others points
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceY,
            &edges(&shape, &["Edge2", "Edge5", "Edge6", "Edge7"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Edge1"]);
        assert_eq!(names(v.refs()), ["Edge2"]);
        // between two edges: at their feet
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &edges(&shape, &["Edge1", "Edge2"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex0", "Vertex2"]);
        assert_eq!(names(v.refs()), ["Vertex1", "Vertex2"]);
    }

    /// An edge the view does not draw is Lost-in-view; a view drawn twice over
    /// is Ambiguous; and no index stands in for either.
    #[test]
    fn not_drawn_is_lost_and_drawn_twice_is_ambiguous() {
        let shape = cube();
        // the back of the cube, behind its front in the front view: hidden
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        for back in [faces(&shape, &["Face3"]), edges(&shape, &["Edge10"])] {
            assert_eq!(
                resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &back, &shape),
                Ok(Resolution::Lost(LostReason::NoMatch)),
                "{back:?}"
            );
        }
        let (view, mut geometry) = view_of_cube(Projection::Front, 1.0);
        let lost = geometry.edges.remove(3);
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &faces(&shape, &["Face6"]),
                &shape
            ),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
        geometry.edges.push(ViewEdge {
            name: name("Edge7"),
            ..lost.clone()
        });
        geometry.edges.push(ViewEdge {
            name: name("Edge8"),
            ..lost
        });
        match resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face6"]),
            &shape,
        ) {
            Ok(Resolution::Ambiguous(c)) => assert_eq!(c.as_slice().len(), 2),
            other => panic!("{other:?}"),
        }
        // a foot the view has no vertex at is lost too
        let (view, mut geometry) = view_of_cube(Projection::Front, 1.0);
        geometry.vertices.remove(0);
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &faces(&shape, &["Face1"]),
                &shape
            ),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
    }

    /// The coincidence tolerance is OCCT's on the sheet: at 1:2 a drawn
    /// 1e-7 is 2e-7 of the solid, and more than that is not the same place.
    #[test]
    fn coincidence_is_within_the_tolerance_scaled_by_the_view_scale() {
        let shape = cube();
        let (view, mut geometry) = view_of_cube(Projection::Front, 0.5);
        let shift = |g: &mut ViewGeometry, by: f64| {
            if let Curve2::Line { from, to } = &mut g.edges[3].curve {
                from[1] += by;
                to[1] += by;
            }
        };
        shift(&mut geometry, 1.5e-7);
        let top = faces(&shape, &["Face6"]);
        assert!(matches!(
            resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &top, &shape),
            Ok(Resolution::Resolved(_))
        ));
        shift(&mut geometry, 1e-6);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &top, &shape),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
    }

    #[test]
    fn a_kind_is_drawn_only_on_what_it_measures() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let front = faces(&shape, &["Face1"]);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::Diameter, &front, &shape),
            Err(Unmeasurable::FaceOnNeedsAnAxis)
        );
        // the front face's four edges are four lines: no distance on four
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &edges(&shape, &["Edge1", "Edge2", "Edge3", "Edge4"]),
                &shape
            ),
            Err(Unmeasurable::EdgeCount(4))
        );
        // two lines, one across and one up: not square to x together
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &edges(&shape, &["Edge1", "Edge3"]),
                &shape
            ),
            Err(Unmeasurable::NotSquare)
        );
        // a true distance is one edge's length
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::Distance,
                &edges(&shape, &["Edge1", "Edge2"]),
                &shape
            ),
            Err(Unmeasurable::EdgeCount(2))
        );
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::Distance,
            &edges(&shape, &["Edge3"]),
            &shape,
        ));
        assert!((v.value() - 50.0).abs() < 1e-9);
    }

    /// The board takes the value the kernel shows for a dimension only if it
    /// is the board's own number; and none for one not Resolved in its view.
    #[test]
    fn a_value_read_back_is_asserted_against_the_boards_own_number() {
        use crate::board::{Board, BoardError};
        use crate::kinds::FeatureKind;
        use crate::select::{RefExpr, Side};
        let mut b = Board::new();
        let cube = b.add_feature("cube", FeatureKind::Pad);
        let sheet = b.add_sheet("drawing", SheetSize::A4);
        let view = b
            .add_view(View::new(
                "front",
                sheet,
                cube,
                Projection::Front,
                1.0,
                [80.0, 150.0],
            ))
            .expect("a view");
        let face = b
            .add_ref(
                RefExpr::Facing(cube, Side::Front),
                b.cursors().last().expect("a cursor"),
            )
            .expect("a reference");
        let d = b
            .add_dimension("width", view, DimensionKind::DistanceX, face)
            .expect("a dimension");
        assert_eq!(
            b.record_dimension_value(d, 50.0),
            Err(BoardError::DimensionNotResolved(d))
        );
        let shape = cube_shape();
        let (_, geometry) = view_of_cube(Projection::Front, 1.0);
        let r = resolve_in_view(
            b.view(view).expect("the view"),
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face1"]),
            &shape,
        )
        .expect("measurable");
        b.record_dimension_resolution(d, r).expect("recorded");
        assert_eq!(
            b.record_dimension_value(d, 49.0),
            Err(BoardError::DimensionMismatch {
                dimension: d,
                predicted: 50.0,
                measured: 49.0
            })
        );
        assert_eq!(b.dimension_value(d), None);
        assert_eq!(b.record_dimension_value(d, 50.0), Ok(()));
        assert_eq!(b.dimension_value(d), Some(50.0));
    }

    fn cube_shape() -> Shape {
        cube()
    }

    #[test]
    fn projections_are_right_handed_and_name_round_trip() {
        for p in Projection::ALL {
            assert_eq!(Projection::parse(p.name()), Some(p));
            assert_eq!(dot(p.y_direction(), p.direction()), 0.0);
        }
        assert_eq!(Projection::Front.y_direction(), [0.0, 0.0, 1.0]);
        assert_eq!(Projection::Top.y_direction(), [0.0, 1.0, 0.0]);
        assert_eq!(Projection::Right.y_direction(), [0.0, 0.0, 1.0]);
        for k in DimensionKind::ALL {
            assert_eq!(DimensionKind::parse(k.name()), Some(k));
        }
        assert_eq!(SheetSize::parse("A4"), Some(SheetSize::A4));
    }
}
