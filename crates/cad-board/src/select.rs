//! Semantic selectors over a feature's realised topology, and their resolution
//! (V&S: The board, the reference type; Law 10).
//!
//! A selector is an expression recorded on the board (`top-of block`), never a
//! kernel index. Resolving it is a two-stage query against the shapes an oracle
//! reported: stage one reads *provenance* (how the kernel says an element came
//! about, in the producing feature's own shape); stage two evaluates a
//! *geometric predicate* over the same shape. They must agree. The result is
//! carried to the shape the next word acts on (the tip when the reference was
//! made) by geometric coincidence, and comes out as one of
//! Resolved / Ambiguous / Lost. Nothing here picks one of several candidates,
//! and nothing re-binds a reference to a different set.

use crate::assembly::InstanceId;
use crate::board::{Board, Cursor, FeatureState, NodeId, PartId};
use crate::datum::DatumId;
use crate::element::{ElementGeom, SketchElement};
use crate::frame::{Frame, add, scale, sub};
use crate::kinds::DatumKind;
use crate::kinds::{FeatureKind, TopologyKind};
use crate::operand::TurnAxis;
use crate::reference::{LostReason, Resolution};
use crate::topology::{
    Curve, EdgeInfo, ElementName, FaceInfo, Origin, Shape, Surface, Topology, UP, Vec3, dot, near,
};
use crate::turned::{Sweeps, sweep};
use board_core::api::{Ops, Order};

/// A reference on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RefId(pub(crate) usize);

impl RefId {
    pub fn index(self) -> usize {
        self.0
    }

    /// The reference at `index`, as the reader of a report names it.
    pub fn from_index(index: usize) -> RefId {
        RefId(index)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    /// Along the build direction.
    Vertical,
    /// Across it.
    Horizontal,
}

/// What a reference asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefExpr {
    /// The face a pad ends on.
    TopOf(NodeId),
    /// The face a pad starts from.
    BottomOf(NodeId),
    /// The faces a pad's profile sweeps out.
    SidesOf(NodeId),
    /// The edges that bound a set of faces.
    EdgesOf(RefId),
    Filter(RefId, Orientation),
    /// The rim a cut leaves on the face it enters.
    Around(NodeId),
    /// The faces a cut makes round its profile: the wall of a bore.
    WallsOf(NodeId),
    /// The one face a pad sweeps out that faces a side of the world: the front,
    /// back, left or right of it.
    Facing(NodeId, Side),
    /// A placeholder part as a whole (`tbd part`): pending, wherever it is asked.
    Tbd(PartId),
    /// An instance of a sub-assembly, at one of its part's interfaces, exposed
    /// outward (`cap-1 interface top expose`): what it is, the instance's part
    /// says, placed where the instance is; it resolves to no topology here.
    Exposed(InstanceId),
    /// The faces a feature swept from elements of its sketch (T4.2): the
    /// `count` elements from place `first` (an element, or a set a repeat
    /// made), each face named by the element it was swept from; `one` where
    /// the word asks for exactly one face (`face-of`).
    Swept {
        feature: NodeId,
        first: u32,
        count: u32,
        one: bool,
    },
    /// The edges where two faces of a set meet: the ridges between lobes.
    RidgesOf(RefId),
    /// The edges where two sets of faces meet each other.
    Between(RefId, RefId),
    /// Of a set of faces, the one nearest a face or a datum.
    Nearest(RefId, Near),
    /// Of a set of faces, the one of the largest (`true`) or the smallest area.
    Extreme(RefId, bool),
    /// Of a set of faces, the `n`th counting out from a face, from one.
    Nth(RefId, RefId, u32),
    /// The faces a fillet or a chamfer made: its rounds, its bevels.
    DressedBy(NodeId),
    /// The floor of a blind cut: the face at its depth, facing out of it.
    FloorOf(NodeId),
    /// Two sets of faces as one: a composite site (a seat of several faces).
    Union(RefId, RefId),
    /// The faces a boolean kept of its tool (`a b between` of two solids,
    /// T4.3): a cut's walls where the tool went, a fuse's or a common's
    /// faces from the tool.
    Made(NodeId),
    /// Every face of a solid read from a file (T4.3): it has no history to
    /// name them by, so they are adopted by the geometric selectors.
    Imported(NodeId),
    /// Of a set of faces, those of a kind of surface: the cylinders, the planes.
    OfKind(RefId, FaceKind),
    /// Of a set of faces, the cylinders of a diameter, in micrometres (a
    /// whole number, so the expression stays comparable).
    OfDiameter(RefId, u64),
}

/// The kinds of surface `cylinders` and `planes` keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceKind {
    Plane,
    Cylinder,
}

/// What `nearest` measures from: the faces of a reference (an end), or a datum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Near {
    Faces(RefId),
    Datum(DatumId),
}

/// The sides of a part as a drawing names them: the front faces −y, the right +x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    Back,
    Left,
    Right,
}

impl Side {
    /// The outward normal of a face on this side.
    pub(crate) fn normal(self) -> Vec3 {
        match self {
            Side::Front => [0.0, -1.0, 0.0],
            Side::Back => [0.0, 1.0, 0.0],
            Side::Left => [-1.0, 0.0, 0.0],
            Side::Right => [1.0, 0.0, 0.0],
        }
    }

    /// The word that asks for it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Side::Front => "front-of",
            Side::Back => "back-of",
            Side::Left => "left-of",
            Side::Right => "right-of",
        }
    }
}

impl RefExpr {
    pub fn kind(self) -> TopologyKind {
        match self {
            RefExpr::TopOf(_)
            | RefExpr::BottomOf(_)
            | RefExpr::SidesOf(_)
            | RefExpr::Facing(..)
            | RefExpr::WallsOf(_)
            | RefExpr::Tbd(_)
            | RefExpr::Exposed(_)
            | RefExpr::Swept { .. }
            | RefExpr::Nearest(..)
            | RefExpr::Extreme(..)
            | RefExpr::Nth(..)
            | RefExpr::DressedBy(_)
            | RefExpr::FloorOf(_)
            | RefExpr::Union(..)
            | RefExpr::Made(_)
            | RefExpr::Imported(_)
            | RefExpr::OfKind(..)
            | RefExpr::OfDiameter(..) => TopologyKind::Face,
            RefExpr::EdgesOf(_)
            | RefExpr::Filter(..)
            | RefExpr::Around(_)
            | RefExpr::RidgesOf(_)
            | RefExpr::Between(..) => TopologyKind::Edge,
        }
    }

    /// Selectors that name one element and are ambiguous if there are several.
    fn single(self) -> bool {
        matches!(
            self,
            RefExpr::TopOf(_)
                | RefExpr::BottomOf(_)
                | RefExpr::Facing(..)
                | RefExpr::Swept { one: true, .. }
                | RefExpr::Nearest(..)
                | RefExpr::Extreme(..)
                | RefExpr::Nth(..)
        )
    }
}

/// The elements a reference resolved to, in the shape of `base`.
#[derive(Clone, Debug)]
pub struct ElementSet {
    pub(crate) kind: TopologyKind,
    /// The feature whose shape these names belong to.
    pub(crate) base: NodeId,
    pub(crate) names: Vec<ElementName>,
    /// What the oracle said of each element, for the word that consumes them.
    pub(crate) faces: Vec<FaceInfo>,
    pub(crate) edges: Vec<EdgeInfo>,
    /// The face is one the feature's own fused into, coplanar with a face
    /// made before it (the coplanar-merge row, cad-core-023 P1): reported.
    pub(crate) merged: bool,
}

impl ElementSet {
    pub fn names(&self) -> &[ElementName] {
        &self.names
    }

    /// What the oracle said of each element, for the word that consumes them.
    pub fn faces(&self) -> &[FaceInfo] {
        &self.faces
    }

    pub fn edges(&self) -> &[EdgeInfo] {
        &self.edges
    }

    /// The feature whose shape these names belong to.
    pub fn base(&self) -> NodeId {
        self.base
    }
}

/// Sets are the same when they name the same elements of the same shape; the
/// descriptions (an area, a centre) move when a dimension changes.
impl PartialEq for ElementSet {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.base == other.base && self.names == other.names
    }
}

impl ElementSet {
    pub(crate) fn of_faces(base: NodeId, mut faces: Vec<FaceInfo>) -> ElementSet {
        faces.sort_by(|a, b| a.name.cmp(&b.name));
        faces.dedup_by(|a, b| a.name == b.name);
        ElementSet {
            kind: TopologyKind::Face,
            base,
            names: faces.iter().map(|f| f.name.clone()).collect(),
            faces,
            edges: Vec::new(),
            merged: false,
        }
    }

    pub(crate) fn of_edges(base: NodeId, mut edges: Vec<EdgeInfo>) -> ElementSet {
        edges.sort_by(|a, b| a.name.cmp(&b.name));
        edges.dedup_by(|a, b| a.name == b.name);
        ElementSet {
            kind: TopologyKind::Edge,
            base,
            names: edges.iter().map(|e| e.name.clone()).collect(),
            faces: Vec::new(),
            edges,
            merged: false,
        }
    }

    fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

type Outcome = Resolution<ElementSet>;

fn lost(reason: LostReason) -> Outcome {
    Resolution::Lost(reason)
}

fn horizontal_normal(n: [f64; 3]) -> bool {
    near(dot(n, UP), 0.0)
}

/// Resolve reference `id` against the shapes the oracle reported.
pub fn resolve(board: &Board, id: RefId, topology: &Topology) -> Outcome {
    match board.ref_at(id) {
        Some(at) => resolve_at(board, id, at, topology),
        None => lost(LostReason::NoMatch),
    }
}

/// Resolve reference `id` in the shape of the tip at `at`, which may be later
/// than where it was made: an interface is resolved at the finished piece.
pub fn resolve_at(board: &Board, id: RefId, at: Cursor, topology: &Topology) -> Outcome {
    let Some(expr) = board.ref_expr(id) else {
        return lost(LostReason::NoMatch);
    };
    // a placeholder part, or a solid built on a value not given, cannot be
    // asked yet: pending, with the question it waits on (Law 12)
    let waits = match expr {
        RefExpr::Tbd(p) => board.part_query(p),
        // an instance's interface is the instance's part's to say, not topology's
        RefExpr::Exposed(_) => return lost(LostReason::ProducerGone),
        RefExpr::TopOf(_)
        | RefExpr::BottomOf(_)
        | RefExpr::SidesOf(_)
        | RefExpr::Facing(..)
        | RefExpr::EdgesOf(_)
        | RefExpr::Filter(..)
        | RefExpr::WallsOf(_)
        | RefExpr::Around(_)
        | RefExpr::Swept { .. }
        | RefExpr::RidgesOf(_)
        | RefExpr::Between(..)
        | RefExpr::Union(..)
        | RefExpr::Made(_)
        | RefExpr::Nearest(..)
        | RefExpr::Extreme(..)
        | RefExpr::Nth(..)
        | RefExpr::DressedBy(_)
        | RefExpr::FloorOf(_)
        | RefExpr::Imported(_)
        | RefExpr::OfKind(..)
        | RefExpr::OfDiameter(..) => board
            .producer(id)
            .and_then(|f| board.blocked_by(f))
            .or_else(|| board.tip(at).and_then(|t| board.blocked_by(t))),
    };
    if let Some(query) = waits {
        return Resolution::Pending(query);
    }
    let Some(base) = board.tip(at) else {
        return lost(LostReason::ProducerGone);
    };
    let Some(base_shape) = shape_of(board, topology, base) else {
        return lost(LostReason::ProducerGone);
    };
    match expr {
        RefExpr::TopOf(f) | RefExpr::BottomOf(f) | RefExpr::SidesOf(f) | RefExpr::Facing(f, _) => {
            let Some(own) = shape_of(board, topology, f) else {
                return lost(LostReason::ProducerGone);
            };
            let before = board
                .tip(crate::board::before(f))
                .and_then(|b| shape_of(board, topology, b));
            faces_of_sweep(expr, f, own, before, base, base_shape)
        }
        RefExpr::EdgesOf(inner) => {
            let Some(faces) = inner_set(board, topology, inner, at, TopologyKind::Face) else {
                return lost(LostReason::InputNotResolved);
            };
            edges_of_faces(&faces, base, base_shape)
        }
        RefExpr::Filter(inner, orientation) => {
            let Some(edges) = inner_set(board, topology, inner, at, TopologyKind::Edge) else {
                return lost(LostReason::InputNotResolved);
            };
            filter_edges(&edges, orientation, base)
        }
        RefExpr::WallsOf(f) => {
            let Some(own) = shape_of(board, topology, f) else {
                return lost(LostReason::ProducerGone);
            };
            // a pattern's walls are its cut's and every copy's
            let Some(root) = board.cut_root(f) else {
                return lost(LostReason::InputNotResolved);
            };
            let Some(n) = board
                .profile_sketch(root)
                .and_then(|s| board.frame(s))
                .map(|frame| frame.n)
            else {
                return lost(LostReason::InputNotResolved);
            };
            // the shape it cut: the tip before the cut
            let before = board
                .tip(crate::board::before(root))
                .and_then(|b| shape_of(board, topology, b));
            walls_of_cut(f, n, own, before, base, base_shape)
        }
        // a placeholder was answered above: it is always pending
        RefExpr::Tbd(_) | RefExpr::Exposed(_) => lost(LostReason::ProducerGone),
        RefExpr::Around(f) => {
            let Some(own) = shape_of(board, topology, f) else {
                return lost(LostReason::ProducerGone);
            };
            // the face it enters faces the way its sketch does
            let Some(n) = board
                .profile_sketch(f)
                .and_then(|s| board.frame(s))
                .map(|frame| frame.n)
            else {
                return lost(LostReason::InputNotResolved);
            };
            rim_of_cut(f, n, own, base, base_shape)
        }
        RefExpr::Swept {
            feature,
            first,
            count,
            ..
        } => {
            let Some(own) = shape_of(board, topology, feature) else {
                return lost(LostReason::ProducerGone);
            };
            faces_swept(board, expr, feature, (first, count), own, base, base_shape)
        }
        RefExpr::FloorOf(f) => {
            let Some(own) = shape_of(board, topology, f) else {
                return lost(LostReason::ProducerGone);
            };
            faces_floor(board, f, own, base, base_shape)
        }
        RefExpr::DressedBy(f) => {
            let Some(own) = shape_of(board, topology, f) else {
                return lost(LostReason::ProducerGone);
            };
            let before = board
                .tip(crate::board::before(f))
                .and_then(|b| shape_of(board, topology, b));
            let chamfer = matches!(board.feature_kind(f), Ok(FeatureKind::Chamfer));
            faces_dressed(f, chamfer, own, before, base, base_shape)
        }
        RefExpr::RidgesOf(inner) => {
            let Some(faces) = inner_set(board, topology, inner, at, TopologyKind::Face) else {
                return lost(LostReason::InputNotResolved);
            };
            meeting(base, base_shape, |e| {
                e.faces.iter().filter(|f| faces.names.contains(f)).count() >= 2
            })
        }
        RefExpr::Between(a, b) => {
            let (Some(a), Some(b)) = (
                inner_set(board, topology, a, at, TopologyKind::Face),
                inner_set(board, topology, b, at, TopologyKind::Face),
            ) else {
                return lost(LostReason::InputNotResolved);
            };
            meeting(base, base_shape, |e| {
                e.faces.iter().any(|f| a.names.contains(f))
                    && e.faces.iter().any(|f| b.names.contains(f))
            })
        }
        RefExpr::Made(op) => {
            let Some(own) = shape_of(board, topology, op) else {
                return lost(LostReason::ProducerGone);
            };
            let Some((of, tool)) = board.operands(op) else {
                return lost(LostReason::InputNotResolved);
            };
            let (Some(label), Some(tool_shape), Some(of_shape)) = (
                board.label(tool),
                shape_of(board, topology, tool),
                shape_of(board, topology, of),
            ) else {
                return lost(LostReason::InputNotResolved);
            };
            faces_made(op, own, label, tool_shape, of_shape, base, base_shape)
        }
        RefExpr::Union(a, b) => {
            let (Some(a), Some(b)) = (
                inner_set(board, topology, a, at, TopologyKind::Face),
                inner_set(board, topology, b, at, TopologyKind::Face),
            ) else {
                return lost(LostReason::InputNotResolved);
            };
            // each face once, in the order the two name them
            let mut faces = a.faces;
            for f in b.faces {
                if !faces.iter().any(|g| g.name == f.name) {
                    faces.push(f);
                }
            }
            Resolution::Resolved(ElementSet::of_faces(base, faces))
        }
        // an import's faces, every one: carried to the piece as it stands
        RefExpr::Imported(f) => {
            let Some(own) = shape_of(board, topology, f) else {
                return lost(LostReason::ProducerGone);
            };
            carry_swept(false, &own.faces, f, base, base_shape)
        }
        RefExpr::OfKind(inner, kind) => {
            let Some(faces) = inner_set(board, topology, inner, at, TopologyKind::Face) else {
                return lost(LostReason::InputNotResolved);
            };
            keeping(faces, |f| match (kind, f.surface) {
                (FaceKind::Plane, Surface::Plane { .. })
                | (FaceKind::Cylinder, Surface::Cylinder { .. }) => true,
                (
                    FaceKind::Plane | FaceKind::Cylinder,
                    Surface::Plane { .. }
                    | Surface::Cylinder { .. }
                    | Surface::Cone { .. }
                    | Surface::Other,
                ) => false,
            })
        }
        RefExpr::OfDiameter(inner, micrometres) => {
            let Some(faces) = inner_set(board, topology, inner, at, TopologyKind::Face) else {
                return lost(LostReason::InputNotResolved);
            };
            // to the micrometre the expression holds the diameter to
            let d = f64::from(u32::try_from(micrometres).unwrap_or(u32::MAX)) / 1000.0;
            keeping(
                faces,
                |f| matches!(f.surface, Surface::Cylinder { radius, .. } if (2.0 * radius - d).abs() < 5e-4),
            )
        }
        RefExpr::Nearest(inner, near) => {
            let Some(faces) = inner_set(board, topology, inner, at, TopologyKind::Face) else {
                return lost(LostReason::InputNotResolved);
            };
            let Some(from) = measure(board, topology, near, at) else {
                return lost(LostReason::InputNotResolved);
            };
            nth_by(&faces, 1, |f| from.distance(f.centre))
        }
        RefExpr::Extreme(inner, largest) => {
            let Some(faces) = inner_set(board, topology, inner, at, TopologyKind::Face) else {
                return lost(LostReason::InputNotResolved);
            };
            nth_by(&faces, 1, |f| if largest { -f.area } else { f.area })
        }
        RefExpr::Nth(inner, from, n) => {
            let Some(faces) = inner_set(board, topology, inner, at, TopologyKind::Face) else {
                return lost(LostReason::InputNotResolved);
            };
            let Some(from) = measure(board, topology, Near::Faces(from), at) else {
                return lost(LostReason::InputNotResolved);
            };
            nth_by(&faces, n, |f| from.distance(f.centre))
        }
    }
}

// ---- picks: the selector that picks each candidate ----------------------------

/// For a reference that resolved Ambiguous, the selectors that would have
/// picked each candidate uniquely, as source text (V&S Selection, layer 3:
/// the answer is written back as a selector, never as a pick): of the set
/// the reference narrows (`spindle.collar faces-of` for `spindle.collar
/// face-of`), the largest or the smallest, the one nearest an element of
/// the feature's sketch, or the nth from it. Each is the candidate's index
/// and the text; a candidate no selector picks alone has none (it is asked
/// for by its balloon). Only a reference to faces swept from elements has a
/// set to narrow.
pub fn picks(board: &Board, id: RefId, topology: &Topology) -> Vec<(usize, String)> {
    let Some(at) = board.ref_at(id) else {
        return Vec::new();
    };
    let Some(Resolution::Ambiguous(candidates)) = board.resolution(id) else {
        return Vec::new();
    };
    let Some(RefExpr::Swept {
        feature,
        first,
        count,
        ..
    }) = board.ref_expr(id)
    else {
        return Vec::new();
    };
    let candidates: Vec<&ElementSet> = candidates.as_slice().iter().collect();
    let (Some(base), Some(own)) = (board.tip(at), shape_of(board, topology, feature)) else {
        return Vec::new();
    };
    let Some(base_shape) = shape_of(board, topology, base) else {
        return Vec::new();
    };
    let set_text = board
        .describe_ref(id)
        .strip_suffix(" face-of")
        .map(|t| format!("{t} faces-of"));
    let Some(set_text) = set_text else {
        return Vec::new();
    };
    // the set the candidates are of: every face swept from those elements
    let set = faces_swept(
        board,
        RefExpr::Swept {
            feature,
            first,
            count,
            one: false,
        },
        feature,
        (first, count),
        own,
        base,
        base_shape,
    );
    let Resolution::Resolved(set) = set else {
        return Vec::new();
    };
    let which = |picked: &Outcome| -> Option<usize> {
        let Resolution::Resolved(one) = picked else {
            return None;
        };
        candidates.iter().position(|c| c.names == one.names)
    };
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut note = |picked: Outcome, text: String| {
        if let Some(k) = which(&picked)
            && !out.iter().any(|(c, t)| *c == k && *t == text)
        {
            out.push((k, text));
        }
    };
    note(nth_by(&set, 1, |f| -f.area), format!("{set_text} largest"));
    note(nth_by(&set, 1, |f| f.area), format!("{set_text} smallest"));
    // the ends a turner counts from: every named element of the sketch
    // whose face is one face at the tip
    let name = board.label(feature).unwrap_or("?").to_owned();
    let elements = board
        .profile_sketch(feature)
        .map(|s| board.elements(s))
        .unwrap_or_default();
    for e in elements
        .iter()
        .filter(|e| e.name().is_some() || e.set().is_some())
    {
        let end = faces_swept(
            board,
            RefExpr::Swept {
                feature,
                first: e.place(),
                count: 1,
                one: true,
            },
            feature,
            (e.place(), 1),
            own,
            base,
            base_shape,
        );
        let Resolution::Resolved(end) = end else {
            continue;
        };
        if set.names.iter().any(|n| end.names.contains(n)) {
            continue;
        }
        let from = From::Points(end.faces.iter().map(|f| f.centre).collect());
        let end_text = format!("{name}.{} face-of", e.label());
        note(
            nth_by(&set, 1, |f| from.distance(f.centre)),
            format!("{set_text} {end_text} nearest"),
        );
        for n in 2..=u32::try_from(candidates.len()).unwrap_or(0) {
            note(
                nth_by(&set, n, |f| from.distance(f.centre)),
                format!("{set_text} {end_text} from :nth {n} off"),
            );
        }
    }
    out
}

// ---- the faces a dress-up made ------------------------------------------------

/// The faces a fillet (`chamfer` false) or a chamfer made: stage one the
/// element map's tag (a face it generated, `FLT` or `CHF`), stage two the
/// geometry (a face on no surface of the shape it dressed: a fillet's a
/// cylinder or a blend, a chamfer's a plane or a cone); they must agree, and
/// the faces are carried to the base as swept faces are.
fn faces_dressed(
    feature: NodeId,
    chamfer: bool,
    own: &Shape,
    before: Option<&Shape>,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let by_tag: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| f.origin == Origin::Dressed)
        .cloned()
        .collect();
    let fits = |f: &FaceInfo| match f.surface {
        Surface::Plane { .. } | Surface::Cone { .. } => chamfer,
        Surface::Cylinder { .. } | Surface::Other => !chamfer,
    };
    let new =
        |f: &FaceInfo| before.is_none_or(|b| !b.faces.iter().any(|g| g.surface.same(&f.surface)));
    let by_geometry: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| fits(f) && new(f))
        .cloned()
        .collect();
    let a = ElementSet::of_faces(feature, by_tag);
    let b = ElementSet::of_faces(feature, by_geometry);
    if a.is_empty() && b.is_empty() {
        return lost(LostReason::NoMatch);
    }
    if a != b {
        return Resolution::from_matches(vec![a, b]);
    }
    carry_swept(false, &a.faces, feature, base, base_shape)
}

// ---- a boolean's faces from its tool -------------------------------------------

/// The faces a boolean kept of its tool: stage one the kernel's history (a
/// face whose history names the tool first), stage two the geometry (a face
/// on a surface of the tool's, where it was in the tool, on none of the
/// base's); they must agree, and the faces are carried to the base of the
/// reference as swept faces are.
fn faces_made(
    op: NodeId,
    own: &Shape,
    tool: &str,
    tool_shape: &Shape,
    of_shape: &Shape,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let by_history: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| f.from.as_deref() == Some(tool))
        .cloned()
        .collect();
    let on = |shape: &Shape, f: &FaceInfo| {
        shape.faces.iter().any(|g| {
            g.surface.same_either_side(&f.surface)
                && match (g.bounds, f.bounds) {
                    (Some(a), Some(b)) => boxes_meet(a, b),
                    (None, _) | (_, None) => true,
                }
        })
    };
    let by_geometry: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| on(tool_shape, f) && !on(of_shape, f))
        .cloned()
        .collect();
    let a = ElementSet::of_faces(op, by_history);
    let b = ElementSet::of_faces(op, by_geometry);
    if a.is_empty() && b.is_empty() {
        return lost(LostReason::NoMatch);
    }
    if a != b {
        return Resolution::from_matches(vec![a, b]);
    }
    carry_swept(false, &a.faces, op, base, base_shape)
}

// ---- the floor of a blind cut ------------------------------------------------

/// The floor of a blind pocket or hole: stage one the kernel's history (a
/// cap of the cut's own sketch: the kernel names a prism's cap by its
/// sketch's first edge, and of a blind cut's two caps only the floor is
/// left in the shape), stage two the geometry (the plane square to the
/// sketch at the cut's depth, facing back out of it); they must agree, and
/// the face is carried to the base as swept faces are.
fn faces_floor(
    board: &Board,
    feature: NodeId,
    own: &Shape,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let sketch = board
        .profile_sketch(feature)
        .and_then(|s| board.label(s))
        .unwrap_or_default();
    let by_history: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| {
            f.source
                .as_ref()
                .is_some_and(|s| !s.tool() && s.sketch() == sketch)
                && !matches!(f.origin, Origin::Lateral | Origin::Cut)
        })
        .cloned()
        .collect();
    let (Some(frame), Some(print)) = (
        board.profile_sketch(feature).and_then(|s| board.frame(s)),
        board.footprint(feature),
    ) else {
        return lost(LostReason::InputNotResolved);
    };
    let (lo, hi) = print.span;
    if !(lo.is_finite() && hi.is_finite()) {
        return lost(LostReason::KindChanged);
    }
    let level = dot(frame.n, frame.origin) - (hi - lo);
    // a face at the floor's level inside the cut's outlines: another cut's
    // floor at the same depth beside it is not this one's
    let (u, v) = crate::footprint::Footprint::plane(print.axis);
    let inside = |c: crate::topology::Vec3| {
        let (Some(cu), Some(cv)) = (c.get(u), c.get(v)) else {
            return false;
        };
        print.outlines.iter().any(|r| {
            let ((u0, v0), (u1, v1)) = r.bounds();
            (u0 - 1e-6..=u1 + 1e-6).contains(cu) && (v0 - 1e-6..=v1 + 1e-6).contains(cv)
        })
    };
    let by_geometry: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| {
            matches!(f.surface, Surface::Plane { normal, offset }
                if close(dot(normal, frame.n), 1.0) && close(offset, level))
                && inside(f.centre)
        })
        .cloned()
        .collect();
    let a = ElementSet::of_faces(feature, by_history);
    let b = ElementSet::of_faces(feature, by_geometry);
    if a.is_empty() && b.is_empty() {
        return lost(LostReason::NoMatch);
    }
    if a != b {
        return Resolution::from_matches(vec![a, b]);
    }
    carry_swept(false, &a.faces, feature, base, base_shape)
}

// ---- the turner's selectors ---------------------------------------------------

/// The faces of a resolved set `keep` holds of; Lost where none does.
fn keeping(set: ElementSet, keep: impl Fn(&FaceInfo) -> bool) -> Outcome {
    let faces: Vec<FaceInfo> = set.faces.into_iter().filter(|f| keep(f)).collect();
    non_empty(ElementSet::of_faces(set.base, faces))
}

/// The edges of the base's shape `meets` holds of: where faces meet.
fn meeting(base: NodeId, base_shape: &Shape, meets: impl Fn(&EdgeInfo) -> bool) -> Outcome {
    let edges: Vec<EdgeInfo> = base_shape
        .edges
        .iter()
        .filter(|e| meets(e))
        .cloned()
        .collect();
    non_empty(ElementSet::of_edges(base, edges))
}

/// What a distance is measured from: the centres of faces, a plane or a line.
enum From {
    Points(Vec<Vec3>),
    Plane(Vec3, Vec3),
    Line(Vec3, Vec3),
}

impl From {
    fn distance(&self, p: Vec3) -> f64 {
        match self {
            From::Points(ps) => ps
                .iter()
                .map(|q| {
                    let d = sub(p, *q);
                    dot(d, d).sqrt()
                })
                .fold(f64::INFINITY, f64::min),
            From::Plane(o, n) => dot(sub(p, *o), *n).abs(),
            From::Line(o, a) => off_line(*o, *a, p),
        }
    }
}

/// What `near` measures from at `at`: the resolved faces' centres, or a
/// datum's plane or axis.
fn measure(board: &Board, topology: &Topology, near: Near, at: Cursor) -> Option<From> {
    match near {
        Near::Faces(r) => {
            let set = inner_set(board, topology, r, at, TopologyKind::Face)?;
            Some(From::Points(set.faces.iter().map(|f| f.centre).collect()))
        }
        Near::Datum(d) => {
            let frame = board.datum_frame(d)?;
            match Ops::get(board, d)?.kind {
                DatumKind::Plane => Some(From::Plane(frame.origin, frame.n)),
                DatumKind::Axis => Some(From::Line(frame.origin, frame.n)),
                DatumKind::Origin | DatumKind::CoordinateSystem => {
                    Some(From::Points(vec![frame.origin]))
                }
            }
        }
    }
}

/// The `n`th of a set's faces, by `key` from the least, one face: faces the
/// key cannot tell apart at that place are candidates, never one picked.
fn nth_by(faces: &ElementSet, n: u32, key: impl Fn(&FaceInfo) -> f64) -> Outcome {
    let mut keyed: Vec<(f64, &FaceInfo)> = faces.faces.iter().map(|f| (key(f), f)).collect();
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    // the faces grouped by key, ties together
    let mut groups: Vec<Vec<&FaceInfo>> = Vec::new();
    let mut last: Option<f64> = None;
    for (k, f) in keyed {
        match (last, groups.last_mut()) {
            (Some(l), Some(g)) if close(l, k) => g.push(f),
            (Some(_) | None, Some(_) | None) => groups.push(vec![f]),
        }
        last = Some(k);
    }
    let at = usize::try_from(n).ok().and_then(|n| n.checked_sub(1));
    match at.and_then(|i| groups.get(i)) {
        None => lost(LostReason::NoMatch),
        Some(group) => Resolution::from_matches(
            group
                .iter()
                .map(|f| ElementSet::of_faces(faces.base, vec![(*f).clone()]))
                .collect(),
        ),
    }
}

/// The features whose shapes resolving `id` reads, wherever it is resolved
/// (where it was made, or where `resolves_at` moves it): the tip there, the
/// feature it names, a cut's tip before it, and the same of the reference it
/// is made from. A build has the kernel report these in full and only counts
/// for the rest (cad-asm-007 ruling 5); an interface resolved at the finished
/// piece reads the tip, which a build always reports.
pub fn shapes_read(board: &Board, id: RefId) -> Vec<NodeId> {
    let mut read: Vec<NodeId> = [board.ref_at(id), board.resolves_at(id)]
        .into_iter()
        .flatten()
        .filter_map(|at| board.tip(at))
        .collect();
    match board.ref_expr(id) {
        Some(
            RefExpr::Around(f)
            | RefExpr::Swept { feature: f, .. }
            | RefExpr::FloorOf(f)
            | RefExpr::Imported(f),
        ) => {
            read.push(f);
        }
        // a boolean's faces from its tool: its own shape, the tool's, the base's
        Some(RefExpr::Made(op)) => {
            read.push(op);
            if let Some((of, tool)) = board.operands(op) {
                read.extend([of, tool]);
            }
        }
        // a cap, a side or a dress-up's face is one the feature made: what
        // was there before it is read too, to tell (T4.3)
        Some(
            RefExpr::TopOf(f)
            | RefExpr::BottomOf(f)
            | RefExpr::SidesOf(f)
            | RefExpr::Facing(f, _)
            | RefExpr::DressedBy(f),
        ) => {
            read.push(f);
            read.extend(board.tip(crate::board::before(f)));
        }
        Some(RefExpr::WallsOf(f)) => {
            read.push(f);
            read.extend(
                board
                    .cut_root(f)
                    .and_then(|root| board.tip(crate::board::before(root))),
            );
        }
        Some(
            RefExpr::EdgesOf(inner)
            | RefExpr::Filter(inner, _)
            | RefExpr::RidgesOf(inner)
            | RefExpr::Extreme(inner, _)
            | RefExpr::OfKind(inner, _)
            | RefExpr::OfDiameter(inner, _)
            | RefExpr::Nearest(inner, Near::Datum(_)),
        ) => {
            read.extend(shapes_read(board, inner));
        }
        Some(
            RefExpr::Between(a, b)
            | RefExpr::Union(a, b)
            | RefExpr::Nth(a, b, _)
            | RefExpr::Nearest(a, Near::Faces(b)),
        ) => {
            read.extend(shapes_read(board, a));
            read.extend(shapes_read(board, b));
        }
        Some(RefExpr::Tbd(_) | RefExpr::Exposed(_)) | None => {}
    }
    read
}

/// The shape of a feature, if the feature is on the board, not suppressed, and the oracle gave one.
fn shape_of<'a>(board: &Board, topology: &'a Topology, feature: NodeId) -> Option<&'a Shape> {
    let end = board.cursors().last()?;
    match board.feature_state(feature, end)? {
        FeatureState::Suppressed | FeatureState::Failed(_) => None,
        FeatureState::Declared | FeatureState::Built(_) | FeatureState::Unpredicted(_) => {
            topology.shape(board.label(feature)?)
        }
    }
}

/// The inner reference's resolved set, if it resolved to one of `kind`.
fn inner_set(
    board: &Board,
    topology: &Topology,
    inner: RefId,
    at: Cursor,
    kind: TopologyKind,
) -> Option<ElementSet> {
    match resolve_at(board, inner, at, topology) {
        Resolution::Resolved(set) if set.kind == kind => Some(set),
        Resolution::Resolved(_)
        | Resolution::Ambiguous(_)
        | Resolution::Lost(_)
        | Resolution::Pending(_) => None,
    }
}

// ---- faces of a sweep -------------------------------------------------------

fn faces_of_sweep(
    expr: RefExpr,
    producer: NodeId,
    own: &Shape,
    before: Option<&Shape>,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    // stage one: provenance, from the producer's own element map
    let wanted = match expr {
        RefExpr::TopOf(_) => Origin::EndCap,
        RefExpr::BottomOf(_) => Origin::StartCap,
        RefExpr::SidesOf(_)
        | RefExpr::Facing(..)
        | RefExpr::EdgesOf(_)
        | RefExpr::Filter(..)
        | RefExpr::WallsOf(_)
        | RefExpr::Around(_)
        | RefExpr::Tbd(_)
        | RefExpr::Exposed(_)
        | RefExpr::Swept { .. }
        | RefExpr::RidgesOf(_)
        | RefExpr::Between(..)
        | RefExpr::Union(..)
        | RefExpr::Made(_)
        | RefExpr::Nearest(..)
        | RefExpr::Extreme(..)
        | RefExpr::Nth(..)
        | RefExpr::DressedBy(_)
        | RefExpr::FloorOf(_)
        | RefExpr::Imported(_)
        | RefExpr::OfKind(..)
        | RefExpr::OfDiameter(..) => Origin::Lateral,
    };
    // a side is one of the swept faces: the ones that face that way
    let facing = |f: &FaceInfo| match expr {
        RefExpr::Facing(_, side) => {
            matches!(f.surface, Surface::Plane { normal, .. } if near(dot(normal, side.normal()), 1.0))
        }
        RefExpr::TopOf(_)
        | RefExpr::BottomOf(_)
        | RefExpr::SidesOf(_)
        | RefExpr::EdgesOf(_)
        | RefExpr::Filter(..)
        | RefExpr::WallsOf(_)
        | RefExpr::Around(_)
        | RefExpr::Tbd(_)
        | RefExpr::Exposed(_)
        | RefExpr::Swept { .. }
        | RefExpr::RidgesOf(_)
        | RefExpr::Between(..)
        | RefExpr::Union(..)
        | RefExpr::Made(_)
        | RefExpr::Nearest(..)
        | RefExpr::Extreme(..)
        | RefExpr::Nth(..)
        | RefExpr::DressedBy(_)
        | RefExpr::FloorOf(_)
        | RefExpr::Imported(_)
        | RefExpr::OfKind(..)
        | RefExpr::OfDiameter(..) => true,
    };
    let by_origin: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| f.origin == wanted && facing(f))
        .cloned()
        .collect();
    // stage two: geometry, over the same shape, of the faces the feature
    // made: not one that was there before it (a foot's top beside another's),
    // and of those the one furthest out, so a side of a pad fused on a wider
    // base is not lost behind the base's own (a rail's inner side, T6.2)
    let made: Vec<&FaceInfo> = own
        .faces
        .iter()
        .filter(|f| before.is_none_or(|b| !b.faces.iter().any(|g| was(g, f))))
        .collect();
    let by_geometry: Vec<FaceInfo> = faces_by_geometry(expr, &made);
    let a = ElementSet::of_faces(producer, by_origin);
    let b = ElementSet::of_faces(producer, by_geometry);
    if a.is_empty() && b.is_empty() {
        return merged(expr, producer, own, before, base, base_shape);
    }
    if a != b {
        // provenance and geometry disagree: neither is taken
        return Resolution::from_matches(vec![a, b]);
    }
    carry_faces(expr.single(), &a.faces, producer, base, base_shape)
}

/// The coplanar-merge row (cad-core-023 P1, ruled 2026-10-27): a plate's
/// face flush with a face made before it fuses into one face, which is
/// neither the plate's own (its history is the earlier face's) nor new. It
/// resolves from any feature it is made from: the face the asked way that
/// grew where the feature was added, the merge reported; none, Lost.
fn merged(
    expr: RefExpr,
    producer: NodeId,
    own: &Shape,
    before: Option<&Shape>,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let Some(before) = before else {
        return lost(LostReason::NoMatch);
    };
    let grown: Vec<&FaceInfo> = own
        .faces
        .iter()
        .filter(|f| {
            before
                .faces
                .iter()
                .any(|g| was(g, f) && f.area > g.area + LOOSE)
        })
        .collect();
    let faces = faces_by_geometry(expr, &grown);
    if faces.is_empty() {
        return lost(LostReason::NoMatch);
    }
    match carry_faces(expr.single(), &faces, producer, base, base_shape) {
        Resolution::Resolved(mut set) => {
            set.merged = true;
            Resolution::Resolved(set)
        }
        other @ (Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_)) => other,
    }
}

fn faces_by_geometry(expr: RefExpr, own: &[&FaceInfo]) -> Vec<FaceInfo> {
    let planes = |dir: Vec3| -> Vec<&FaceInfo> {
        own.iter()
            .copied()
            .filter(|f| matches!(f.surface, Surface::Plane { normal, .. } if near(dot(normal, dir), 1.0)))
            .collect()
    };
    let level = |faces: Vec<&FaceInfo>| -> Vec<FaceInfo> {
        let height = |f: &FaceInfo| match f.surface {
            Surface::Plane { offset, .. } => offset,
            Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => f64::NEG_INFINITY,
        };
        // the plane furthest out the way it faces (offset = normal · point)
        let best = faces
            .iter()
            .map(|f| height(f))
            .fold(f64::NEG_INFINITY, f64::max);
        faces
            .into_iter()
            .filter(|f| near(height(f), best))
            .cloned()
            .collect()
    };
    match expr {
        RefExpr::TopOf(_) => level(planes(UP)),
        RefExpr::BottomOf(_) => level(planes([0.0, 0.0, -1.0])),
        RefExpr::Facing(_, side) => level(planes(side.normal())),
        RefExpr::SidesOf(_) => own
            .iter()
            .copied()
            .filter(|f| match f.surface {
                Surface::Plane { normal, .. } => horizontal_normal(normal),
                Surface::Cylinder { axis, .. } => near(dot(axis, UP).abs(), 1.0),
                Surface::Cone { .. } | Surface::Other => false,
            })
            .cloned()
            .collect(),
        RefExpr::EdgesOf(_)
        | RefExpr::Filter(..)
        | RefExpr::WallsOf(_)
        | RefExpr::Around(_)
        | RefExpr::Tbd(_)
        | RefExpr::Exposed(_)
        | RefExpr::Swept { .. }
        | RefExpr::RidgesOf(_)
        | RefExpr::Between(..)
        | RefExpr::Union(..)
        | RefExpr::Made(_)
        | RefExpr::Nearest(..)
        | RefExpr::Extreme(..)
        | RefExpr::Nth(..)
        | RefExpr::DressedBy(_)
        | RefExpr::FloorOf(_)
        | RefExpr::Imported(_)
        | RefExpr::OfKind(..)
        | RefExpr::OfDiameter(..) => Vec::new(),
    }
}

/// Carry faces found in the producer's shape to the base's shape, by surface.
fn carry_faces(
    single: bool,
    faces: &[FaceInfo],
    producer: NodeId,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let matches_of = |f: &FaceInfo| -> Vec<FaceInfo> {
        base_shape
            .faces
            .iter()
            .filter(|g| {
                if producer == base {
                    g.name == f.name
                } else {
                    // on the same surface and, where both boxes are given,
                    // where the face was: a face carried on is never one
                    // apart from it on its plane (two feet's tops, T4.3)
                    g.surface.same(&f.surface)
                        && match (g.bounds, f.bounds) {
                            (Some(a), Some(b)) => boxes_meet(a, b),
                            (None, _) | (_, None) => true,
                        }
                }
            })
            .cloned()
            .collect()
    };
    let per_face: Vec<Vec<FaceInfo>> = faces.iter().map(matches_of).collect();
    if single {
        let all: Vec<ElementSet> = per_face
            .into_iter()
            .flatten()
            .map(|g| ElementSet::of_faces(base, vec![g]))
            .collect();
        return Resolution::from_matches(all);
    }
    if per_face.iter().any(Vec::is_empty) {
        return lost(LostReason::NoMatch);
    }
    if per_face.iter().any(|m| m.len() > 1) {
        let many: Vec<ElementSet> = per_face
            .into_iter()
            .filter(|m| m.len() > 1)
            .flatten()
            .map(|g| ElementSet::of_faces(base, vec![g]))
            .collect();
        return Resolution::from_matches(many);
    }
    Resolution::Resolved(ElementSet::of_faces(
        base,
        per_face.into_iter().flatten().collect(),
    ))
}

// ---- faces swept from elements ----------------------------------------------

/// How near a reported number must be to the predicted one: a face's box is
/// the kernel's, which may be looser than the face.
const LOOSE: f64 = 1e-3;

/// What a face swept from an element is, in the world: turned about the
/// axis through `origin` along `axis`, or swept along the sketch's normal.
#[derive(Clone, Copy, Debug)]
enum Expect {
    Turned {
        origin: Vec3,
        axis: Vec3,
        sweeps: Sweeps,
        /// A groove's: its face is what the solid holds of the sweep, so
        /// within the element's span, not the whole of it.
        cut: bool,
    },
    Swept {
        frame: Frame,
        geom: ElementGeom,
    },
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= LOOSE
}

/// The distance of `q` from the line through `p` along the unit `a`.
fn off_line(p: Vec3, a: Vec3, q: Vec3) -> f64 {
    let d = sub(q, p);
    let t = dot(d, a);
    let perp = sub(d, scale(a, t));
    dot(perp, perp).sqrt()
}

/// How far along `axis` from `origin` a face's box runs, where the report
/// gives its box (over all eight corners: exact for a box square to the axis).
fn span(face: &FaceInfo, origin: Vec3, axis: Vec3) -> Option<(f64, f64)> {
    let [lo, hi] = face.bounds?;
    let corners = (0..8u8).map(|k| {
        let pick = |bit: u8, i: usize| {
            let (l, h) = (lo.get(i).copied(), hi.get(i).copied());
            if k & bit == 0 { l } else { h }
        };
        [pick(1, 0), pick(2, 1), pick(4, 2)]
    });
    let along: Vec<f64> = corners
        .map(|c| match c {
            [Some(x), Some(y), Some(z)] => Some(dot(sub([x, y, z], origin), axis)),
            [_, _, _] => None,
        })
        .collect::<Option<Vec<f64>>>()?;
    let min = along.iter().copied().fold(f64::INFINITY, f64::min);
    let max = along.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Some((min, max))
}

impl Expect {
    /// Whether a face of the producer's own shape is the one this element
    /// sweeps: the surface it predicts, and where the report gives the box,
    /// the span along the axis.
    fn fits(self, face: &FaceInfo) -> bool {
        match self {
            Expect::Turned {
                origin,
                axis,
                sweeps,
                cut,
            } => {
                // a groove's section may run past the solid (its ends then cut
                // nothing, and no face lies on the solid's): the face is the
                // part of the sweep the solid held (cad-core-025-R2)
                let spans = |from: f64, to: f64| {
                    span(face, origin, axis).is_none_or(|(lo, hi)| {
                        if cut {
                            lo >= from - LOOSE && hi <= to + LOOSE && hi > lo
                        } else {
                            close(lo, from) && close(hi, to)
                        }
                    })
                };
                match (sweeps, face.surface) {
                    (
                        Sweeps::Cylinder { r, from, to },
                        Surface::Cylinder {
                            axis: b,
                            radius,
                            point,
                        },
                    ) => {
                        close(dot(axis, b).abs(), 1.0)
                            && close(radius, r)
                            && off_line(origin, axis, point) <= LOOSE
                            && spans(from, to)
                    }
                    (Sweeps::Cone { a, b }, Surface::Cone { axis: c, point, .. }) => {
                        close(dot(axis, c).abs(), 1.0)
                            && off_line(origin, axis, point) <= LOOSE
                            && spans(a.0.min(b.0), a.0.max(b.0))
                    }
                    (
                        Sweeps::Annulus { at, .. } | Sweeps::Disc { at, .. },
                        Surface::Plane { normal, offset },
                    ) => {
                        close(dot(axis, normal).abs(), 1.0)
                            && close(dot(normal, add(origin, scale(axis, at))), offset)
                    }
                    (
                        Sweeps::Nothing,
                        Surface::Plane { .. }
                        | Surface::Cylinder { .. }
                        | Surface::Cone { .. }
                        | Surface::Other,
                    )
                    | (
                        Sweeps::Cylinder { .. },
                        Surface::Plane { .. } | Surface::Cone { .. } | Surface::Other,
                    )
                    | (
                        Sweeps::Cone { .. },
                        Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Other,
                    )
                    | (
                        Sweeps::Annulus { .. } | Sweeps::Disc { .. },
                        Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other,
                    ) => false,
                }
            }
            Expect::Swept { frame, geom } => {
                let n = frame.n;
                match (geom, face.surface) {
                    (ElementGeom::Line { a, b }, Surface::Plane { normal, offset }) => {
                        let (p, q) = (frame.point(a[0], a[1]), frame.point(b[0], b[1]));
                        close(dot(normal, n), 0.0)
                            && close(dot(normal, p), offset)
                            && close(dot(normal, q), offset)
                    }
                    (
                        ElementGeom::Arc { c, r, .. } | ElementGeom::Circle { c, r },
                        Surface::Cylinder {
                            axis,
                            radius,
                            point,
                        },
                    ) => {
                        close(dot(axis, n).abs(), 1.0)
                            && close(radius, r)
                            && off_line(frame.point(c[0], c[1]), n, point) <= LOOSE
                    }
                    (
                        ElementGeom::Line { .. },
                        Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other,
                    )
                    | (
                        ElementGeom::Arc { .. } | ElementGeom::Circle { .. },
                        Surface::Plane { .. } | Surface::Cone { .. } | Surface::Other,
                    ) => false,
                }
            }
        }
    }

    /// Whether the face is of the kind the element sweeps: what picks, of
    /// the two elements that meet at a corner the kernel names a face by,
    /// the one it was swept from.
    fn kind_fits(self, face: &FaceInfo) -> bool {
        let planar = matches!(face.surface, Surface::Plane { .. });
        let round = matches!(face.surface, Surface::Cylinder { .. });
        let conic = matches!(face.surface, Surface::Cone { .. });
        match self {
            Expect::Turned { sweeps, .. } => match sweeps {
                Sweeps::Nothing => false,
                Sweeps::Cylinder { .. } => round,
                Sweeps::Cone { .. } => conic,
                Sweeps::Annulus { .. } | Sweeps::Disc { .. } => planar,
            },
            Expect::Swept { geom, .. } => match geom {
                ElementGeom::Line { .. } => planar,
                ElementGeom::Arc { .. } | ElementGeom::Circle { .. } => round,
            },
        }
    }
}

/// What the element sweeps in `feature`'s world, where its numbers are
/// given: about the axis a revolve or a groove turns about, or along the
/// normal of the sketch a pad or a pocket sweeps.
fn expect(board: &Board, feature: NodeId, e: &SketchElement) -> Option<Expect> {
    let sketch = board.profile_sketch(feature)?;
    let frame = board.frame(sketch)?;
    let geom = e.geom()?;
    match board.feature_kind(feature).ok()? {
        FeatureKind::Revolve | FeatureKind::Groove => {
            let turn = board.turn(feature)?;
            let axis = match turn {
                TurnAxis::X => frame.u,
                TurnAxis::Y => frame.v,
            };
            Some(Expect::Turned {
                origin: frame.origin,
                axis,
                sweeps: sweep(e, turn).ok()?,
                cut: matches!(board.feature_kind(feature), Ok(FeatureKind::Groove)),
            })
        }
        FeatureKind::Pad | FeatureKind::Pocket => Some(Expect::Swept { frame, geom }),
        FeatureKind::Loft
        | FeatureKind::Sweep
        | FeatureKind::Hole
        | FeatureKind::Fillet
        | FeatureKind::Chamfer
        | FeatureKind::Pattern
        | FeatureKind::Mirror
        | FeatureKind::Boolean
        | FeatureKind::Import => None,
    }
}

/// Which element of its profile a face the kernel names by a corner was
/// swept from: the element the corner is an end of, or the one it meets
/// there, whichever sweeps a face of its kind.
fn by_corner(
    board: &Board,
    feature: NodeId,
    elements: &[&SketchElement],
    named: u32,
    at_end: bool,
    face: &FaceInfo,
) -> Option<u32> {
    let e = elements.iter().find(|e| e.place() == named)?;
    let ring: Vec<&&SketchElement> = elements
        .iter()
        .filter(|o| o.profile() == e.profile())
        .collect();
    let k = ring.iter().position(|o| o.place() == named)?;
    let n = ring.len();
    let other = if at_end {
        k.checked_add(1).and_then(|j| j.checked_rem(n))
    } else {
        k.checked_add(n.saturating_sub(1))
            .and_then(|j| j.checked_rem(n))
    }
    .and_then(|j| ring.get(j))?;
    [*e, **other]
        .into_iter()
        .find(|c| expect(board, feature, c).is_some_and(|x| x.kind_fits(face)))
        .map(SketchElement::place)
}

/// The faces `feature` swept from its sketch's elements at places `first`
/// on (`count` of them): stage one the kernel's history (each face's
/// source), stage two the geometry each element sweeps; they must agree,
/// and the faces are carried to the base by surface and box. A cut's
/// history stops at its tool shape's face, which is the sweep of one
/// element alone (the report gives the tool's faces): the same equality.
fn faces_swept(
    board: &Board,
    expr: RefExpr,
    feature: NodeId,
    (first, count): (u32, u32),
    own: &Shape,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let Some(sketch) = board.profile_sketch(feature) else {
        return lost(LostReason::InputNotResolved);
    };
    let Some(sketch_label) = board.label(sketch) else {
        return lost(LostReason::InputNotResolved);
    };
    let elements = board.elements(sketch);
    let last = first.saturating_add(count);
    let wanted: Vec<&SketchElement> = elements
        .iter()
        .copied()
        .filter(|e| e.place() >= first && e.place() < last)
        .collect();
    // stage one: what the kernel's history says each face was swept from;
    // a pad's or a pocket's cap is named by the sketch's first edge too, so
    // only a face the element map tags as swept (lateral, or a cut's wall)
    // is an element's there
    let prism = matches!(
        board.feature_kind(feature),
        Ok(FeatureKind::Pad | FeatureKind::Pocket)
    );
    let from_history = |f: &FaceInfo| -> Option<u32> {
        let src = f.source.as_ref()?;
        if src.tool() || src.sketch() != sketch_label {
            return None;
        }
        if prism && !matches!(f.origin, Origin::Lateral | Origin::Cut) {
            return None;
        }
        match src.corner() {
            None => Some(src.element()),
            Some(at_end) => by_corner(board, feature, &elements, src.element(), at_end, f),
        }
    };
    // a cut face's history stops at the tool shape's face (cad-core-002
    // ruling 2): the element is the one whose sweep that tool face is, the
    // one alone, the cut face on the tool face's surface
    let from_tool = |f: &FaceInfo| -> Option<u32> {
        let src = f.source.as_ref()?;
        if !src.tool() {
            return None;
        }
        let at = usize::try_from(src.element()).ok()?.checked_sub(1)?;
        let tool = own.tool.get(at)?;
        if !tool.surface.same_either_side(&f.surface) {
            return None;
        }
        let mut owners = elements
            .iter()
            .filter(|e| expect(board, feature, e).is_some_and(|x| x.fits(tool)));
        match (owners.next(), owners.next()) {
            (Some(e), None) => Some(e.place()),
            (Some(_), Some(_)) | (None, _) => None,
        }
    };
    let by_history: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| {
            from_history(f)
                .or_else(|| from_tool(f))
                .is_some_and(|p| p >= first && p < last)
        })
        .cloned()
        .collect();
    // stage two: the faces each element sweeps, by geometry
    let expected: Vec<Expect> = wanted
        .iter()
        .filter_map(|e| expect(board, feature, e))
        .collect();
    let by_geometry: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| expected.iter().any(|x| x.fits(f)))
        .cloned()
        .collect();
    let a = ElementSet::of_faces(feature, by_history);
    let b = ElementSet::of_faces(feature, by_geometry);
    if a.is_empty() && b.is_empty() {
        return lost(LostReason::NoMatch);
    }
    if a != b {
        return Resolution::from_matches(vec![a, b]);
    }
    carry_swept(expr.single(), &b.faces, feature, base, base_shape)
}

/// Whether `g`, a face of an earlier shape, is `f` as it was: on the same
/// surface, where both boxes are given where `f` is.
fn was(g: &FaceInfo, f: &FaceInfo) -> bool {
    g.surface.same(&f.surface)
        && match (g.bounds, f.bounds) {
            (Some(a), Some(b)) => boxes_meet(a, b),
            (None, _) | (_, None) => true,
        }
}

/// Whether two boxes meet, give or take the kernel's looseness.
fn boxes_meet(a: [Vec3; 2], b: [Vec3; 2]) -> bool {
    let [alo, ahi] = a;
    let [blo, bhi] = b;
    alo.iter()
        .zip(ahi.iter())
        .zip(blo.iter().zip(bhi.iter()))
        .all(|((al, ah), (bl, bh))| *al <= bh + LOOSE && *bl <= ah + LOOSE)
}

/// Carry faces swept from elements to the base's shape: on the same
/// surface, and where both boxes are given, where the face was (two
/// journals of one size lie on one cylinder; their boxes are apart). A face
/// a later cut split is its pieces; asked for one face, they are candidates:
/// ambiguous, never one picked.
fn carry_swept(
    single: bool,
    faces: &[FaceInfo],
    producer: NodeId,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let matches_of = |f: &FaceInfo| -> Vec<FaceInfo> {
        base_shape
            .faces
            .iter()
            .filter(|g| {
                if producer == base {
                    g.name == f.name
                } else {
                    g.surface.same(&f.surface)
                        && match (g.bounds, f.bounds) {
                            (Some(x), Some(y)) => boxes_meet(x, y),
                            (Some(_) | None, None) | (None, Some(_)) => true,
                        }
                }
            })
            .cloned()
            .collect()
    };
    let per_face: Vec<Vec<FaceInfo>> = faces.iter().map(matches_of).collect();
    if per_face.iter().any(Vec::is_empty) {
        return lost(LostReason::NoMatch);
    }
    // a face a later cut split is its pieces: all of them where all the
    // element's faces are asked for, candidates where one is
    let split = per_face.iter().any(|m| m.len() > 1);
    if single && (split || per_face.len() > 1) {
        let all: Vec<ElementSet> = per_face
            .into_iter()
            .flatten()
            .map(|g| ElementSet::of_faces(base, vec![g]))
            .collect();
        return Resolution::from_matches(all);
    }
    Resolution::Resolved(ElementSet::of_faces(
        base,
        per_face.into_iter().flatten().collect(),
    ))
}

// ---- edges ------------------------------------------------------------------

fn edges_of_faces(faces: &ElementSet, base: NodeId, base_shape: &Shape) -> Outcome {
    // stage one: the kernel's incidence (which faces bound which edge)
    let by_incidence: Vec<EdgeInfo> = base_shape
        .edges
        .iter()
        .filter(|e| e.faces.iter().any(|f| faces.names.contains(f)))
        .cloned()
        .collect();
    // stage two: geometry: a line on a planar face has both ends in its plane
    let planar: Vec<&Surface> = faces.faces.iter().map(|f| &f.surface).collect();
    let all_planar = planar.iter().all(|s| matches!(s, Surface::Plane { .. }));
    if all_planar {
        let on_plane = |p: [f64; 3]| {
            planar.iter().any(|s| match s {
                Surface::Plane { normal, offset } => near(dot(*normal, p), *offset),
                Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => false,
            })
        };
        let by_geometry: Vec<EdgeInfo> = base_shape
            .edges
            .iter()
            .filter(|e| match e.curve {
                Curve::Line { from, to } => on_plane(from) && on_plane(to),
                // a circle lies in a plane if its centre does and its axis is the normal
                Curve::Circle { centre, axis, .. } => planar.iter().any(|s| match s {
                    Surface::Plane { normal, offset } => {
                        near(dot(*normal, centre), *offset) && near(dot(*normal, axis).abs(), 1.0)
                    }
                    Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => false,
                }),
                Curve::Other => false,
            })
            .cloned()
            .collect();
        let a = ElementSet::of_edges(base, by_incidence);
        let b = ElementSet::of_edges(base, by_geometry);
        if a != b {
            return Resolution::from_matches(vec![a, b]);
        }
        return non_empty(a);
    }
    non_empty(ElementSet::of_edges(base, by_incidence))
}

fn non_empty(set: ElementSet) -> Outcome {
    if set.is_empty() {
        lost(LostReason::NoMatch)
    } else {
        Resolution::Resolved(set)
    }
}

fn filter_edges(edges: &ElementSet, orientation: Orientation, base: NodeId) -> Outcome {
    let keep = |e: &EdgeInfo| match (e.curve, orientation) {
        (Curve::Line { from, to }, Orientation::Vertical | Orientation::Horizontal) => {
            let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
            let len = dot(d, d).sqrt();
            if len <= 0.0 {
                return false;
            }
            let along = dot(d, UP) / len;
            match orientation {
                Orientation::Vertical => near(along.abs(), 1.0),
                Orientation::Horizontal => near(along, 0.0),
            }
        }
        (Curve::Circle { axis, .. }, Orientation::Horizontal) => near(dot(axis, UP).abs(), 1.0),
        (Curve::Circle { .. } | Curve::Other, Orientation::Vertical)
        | (Curve::Other, Orientation::Horizontal) => false,
    };
    non_empty(ElementSet::of_edges(
        base,
        edges.edges.iter().filter(|e| keep(e)).cloned().collect(),
    ))
}

/// The rim a cut leaves where it enters: the ring of edges the cut made that
/// lies furthest out along `n`, the normal of the face it enters.
fn rim_of_cut(producer: NodeId, n: Vec3, own: &Shape, base: NodeId, base_shape: &Shape) -> Outcome {
    let level = |e: &EdgeInfo| match e.curve {
        Curve::Circle { centre, axis, .. } if near(dot(axis, n).abs(), 1.0) => Some(dot(centre, n)),
        Curve::Line { from, to } if near(dot(from, n), dot(to, n)) => Some(dot(from, n)),
        Curve::Circle { .. } | Curve::Line { .. } | Curve::Other => None,
    };
    let cut: Vec<&EdgeInfo> = own
        .edges
        .iter()
        .filter(|e| e.origin == Origin::Cut)
        .collect();
    let top = cut
        .iter()
        .filter_map(|e| level(e))
        .fold(f64::NEG_INFINITY, f64::max);
    // stage one: edges the cut made, at the level it enters
    let by_origin: Vec<EdgeInfo> = cut
        .iter()
        .filter(|e| level(e).is_some_and(|z| near(z, top)))
        .map(|e| (*e).clone())
        .collect();
    // stage two: edges between a face facing out along n that the cut entered
    // (some edge of it the cut did not make; a floor faces that way too, but the
    // cut made every edge of it) and a wall
    let entry = |f: &ElementName| {
        let entered = own
            .edges
            .iter()
            .any(|e| e.faces.contains(f) && e.origin != Origin::Cut);
        entered
            && own.face(f).is_some_and(
                |f| matches!(f.surface, Surface::Plane { normal, .. } if near(dot(normal, n), 1.0)),
            )
    };
    let wall = |f: &ElementName| {
        own.face(f).is_some_and(|f| match f.surface {
            Surface::Plane { normal, .. } => near(dot(normal, n), 0.0),
            Surface::Cylinder { axis, .. } => near(dot(axis, n).abs(), 1.0),
            Surface::Cone { .. } | Surface::Other => false,
        })
    };
    let by_geometry: Vec<EdgeInfo> = own
        .edges
        .iter()
        .filter(|e| {
            e.faces.iter().any(&entry) && e.faces.iter().any(&wall) && e.origin == Origin::Cut
        })
        .cloned()
        .collect();
    let a = ElementSet::of_edges(producer, by_origin);
    let b = ElementSet::of_edges(producer, by_geometry);
    if a.is_empty() && b.is_empty() {
        return lost(LostReason::NoMatch);
    }
    if a != b {
        return Resolution::from_matches(vec![a, b]);
    }
    // carry the rim to the base's shape, edge by edge, by curve
    let per_edge: Vec<Vec<EdgeInfo>> = a
        .edges
        .iter()
        .map(|e| {
            base_shape
                .edges
                .iter()
                .filter(|g| {
                    if producer == base {
                        g.name == e.name
                    } else {
                        g.curve.same(&e.curve)
                    }
                })
                .cloned()
                .collect()
        })
        .collect();
    if per_edge.iter().any(Vec::is_empty) {
        return lost(LostReason::NoMatch);
    }
    if per_edge.iter().any(|m| m.len() > 1) {
        return Resolution::from_matches(
            per_edge
                .into_iter()
                .filter(|m| m.len() > 1)
                .flatten()
                .map(|g| ElementSet::of_edges(base, vec![g]))
                .collect(),
        );
    }
    Resolution::Resolved(ElementSet::of_edges(
        base,
        per_edge.into_iter().flatten().collect(),
    ))
}

/// The walls a cut made: faces square to the face it entered (cylinders along
/// `n`, planes across it), counted by history (cad-core-005 ruling 4): the
/// faces the kernel's element history says the cut's own step made, so the
/// second of two equal coaxial holes has walls of its own though its
/// cylinder is the first's surface. Where the kernel's history names none,
/// the walls in its shape that were not in the shape it cut. Carried to the
/// base's shape by surface.
fn walls_of_cut(
    producer: NodeId,
    n: Vec3,
    own: &Shape,
    before: Option<&Shape>,
    base: NodeId,
    base_shape: &Shape,
) -> Outcome {
    let wall = |f: &FaceInfo| match f.surface {
        Surface::Plane { normal, .. } => near(dot(normal, n), 0.0),
        Surface::Cylinder { axis, .. } => near(dot(axis, n).abs(), 1.0),
        Surface::Cone { .. } | Surface::Other => false,
    };
    let by_origin: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| f.origin == Origin::Cut && wall(f))
        .cloned()
        .collect();
    let by_geometry: Vec<FaceInfo> = own
        .faces
        .iter()
        .filter(|f| {
            wall(f) && before.is_none_or(|b| !b.faces.iter().any(|g| g.surface.same(&f.surface)))
        })
        .cloned()
        .collect();
    let a = ElementSet::of_faces(producer, by_origin);
    let b = ElementSet::of_faces(producer, by_geometry);
    let walls = if a.is_empty() { b } else { a };
    if walls.is_empty() {
        return lost(LostReason::NoMatch);
    }
    carry_faces(false, &walls.faces, producer, base, base_shape)
}

/// A reference's feature kind is what it can be asked of.
pub(crate) fn sweeps(kind: FeatureKind) -> bool {
    kind == FeatureKind::Pad
}

pub(crate) fn cuts(kind: FeatureKind) -> bool {
    matches!(kind, FeatureKind::Pocket | FeatureKind::Hole)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{BoardError, Cursor};
    use crate::kinds::FeatureKind;
    use crate::plate::plate;
    use crate::reference::{Binding, Rebind};
    use crate::word::{Verdict, Why, Word};
    use board_core::api::{Moves, Order};

    fn n(s: &str) -> ElementName {
        ElementName::new(s)
    }

    fn plane(normal: [f64; 3], offset: f64) -> Surface {
        Surface::Plane { normal, offset }
    }

    fn face(name: &str, surface: Surface, origin: Origin) -> FaceInfo {
        FaceInfo {
            name: n(name),
            surface,
            centre: [0.0; 3],
            boundary: [0.0; 3],
            area: 1.0,
            origin,
            inward: false,
            bounds: None,
            source: None,
            from: None,
            carved: false,
        }
    }

    fn line(name: &str, from: [f64; 3], to: [f64; 3], faces: &[&str], origin: Origin) -> EdgeInfo {
        EdgeInfo {
            name: n(name),
            curve: Curve::Line { from, to },
            faces: faces.iter().map(|f| n(f)).collect(),
            origin,
        }
    }

    /// cad-core-005 ruling 4: two equal coaxial holes, the second cut after
    /// the first. Its walls lie on the first's cylinder, which the shape it
    /// cut has already, so a reading by geometry finds none of its own; the
    /// kernel's history says which faces its own step made, and those are
    /// its walls, the first hole's not among them.
    #[test]
    fn the_second_of_two_coaxial_holes_has_walls_of_its_own_by_history() {
        let hole = Surface::Cylinder {
            axis: [1.0, 0.0, 0.0],
            radius: 2.5,
            point: [0.0, 115.0, 110.0],
        };
        let wall = |name: &str, origin, from: f64| FaceInfo {
            inward: true,
            bounds: Some([[from, 112.5, 107.5], [from + 12.0, 117.5, 112.5]]),
            ..face(name, hole, origin)
        };
        let shape = |faces: Vec<FaceInfo>| Shape {
            faces,
            edges: Vec::new(),
            vertices: Vec::new(),
            tool: Vec::new(),
        };
        let before = shape(vec![wall("Face7", Origin::Lateral, 40.0)]);
        let after = shape(vec![
            wall("Face7", Origin::Lateral, 40.0),
            wall("Face9", Origin::Cut, 148.0),
        ]);
        let producer = NodeId(3);
        match walls_of_cut(
            producer,
            [1.0, 0.0, 0.0],
            &after,
            Some(&before),
            producer,
            &after,
        ) {
            Resolution::Resolved(set) => {
                let names: Vec<&str> = set.faces().iter().map(|f| f.name.as_str()).collect();
                assert_eq!(names, ["Face9"]);
            }
            other @ (Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_)) => {
                panic!("{other:?}")
            }
        }
    }

    /// A rail fused on a wider base (the bed's rear rail, T6.2): its inner
    /// side faces the front as the base's own front does, further out. Read
    /// by geometry among the faces the rail made, it is the rail's side, as
    /// its history says; not lost behind the base's front (cad-core-012).
    #[test]
    fn a_side_of_a_pad_fused_on_a_wider_base_is_its_own() {
        let shape = |faces: Vec<FaceInfo>| Shape {
            faces,
            edges: Vec::new(),
            vertices: Vec::new(),
            tool: Vec::new(),
        };
        let front = [0.0, -1.0, 0.0];
        let base_front = face("Face1", plane(front, 0.0), Origin::Other);
        let before = shape(vec![base_front.clone()]);
        let after = shape(vec![
            base_front,
            face("Face6", plane(front, -180.0), Origin::Lateral),
        ]);
        let rail = NodeId(3);
        match faces_of_sweep(
            RefExpr::Facing(rail, Side::Front),
            rail,
            &after,
            Some(&before),
            rail,
            &after,
        ) {
            Resolution::Resolved(set) => {
                let names: Vec<&str> = set.faces().iter().map(|f| f.name.as_str()).collect();
                assert_eq!(names, ["Face6"]);
            }
            other @ (Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_)) => {
                panic!("{other:?}")
            }
        }
    }

    /// A pad of a w x d rectangle, h high, on the XY plane, as an oracle describes it.
    fn pad_box(w: f64, d: f64, h: f64) -> Shape {
        let side = Origin::Lateral;
        let mut faces = vec![
            face("Face1", plane([0.0, -1.0, 0.0], 0.0), side),
            face("Face2", plane([1.0, 0.0, 0.0], w), side),
            face("Face3", plane([0.0, 1.0, 0.0], d), side),
            face("Face4", plane([-1.0, 0.0, 0.0], 0.0), side),
            face("Face5", plane([0.0, 0.0, -1.0], 0.0), Origin::StartCap),
            face("Face6", plane([0.0, 0.0, 1.0], h), Origin::EndCap),
        ];
        faces.sort_by(|a, b| a.name.cmp(&b.name));
        let c = [[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]];
        let sides = ["Face1", "Face2", "Face3", "Face4"];
        let mut edges = Vec::new();
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            let (s, prev) = (sides[i], sides[(i + 3) % 4]);
            edges.push(line(
                &format!("Edge{}", 1 + i),
                [a[0], a[1], 0.0],
                [a[0], a[1], h],
                &[prev, s],
                Origin::Lateral,
            ));
            edges.push(line(
                &format!("Edge{}", 5 + i),
                [a[0], a[1], 0.0],
                [b[0], b[1], 0.0],
                &[s, "Face5"],
                Origin::Other,
            ));
            edges.push(line(
                &format!("Edge{}", 9 + i),
                [a[0], a[1], h],
                [b[0], b[1], h],
                &[s, "Face6"],
                Origin::EndRim,
            ));
        }
        Shape {
            faces,
            edges,
            vertices: Vec::new(),
            tool: Vec::new(),
        }
    }

    /// The same box with a through hole of radius r at (cx, cy): the pocket's shape.
    fn cut_box(w: f64, d: f64, h: f64, cx: f64, cy: f64, r: f64) -> Shape {
        let mut s = pad_box(w, d, h);
        // the cap faces are renamed by the cut, as the kernel does
        for f in &mut s.faces {
            f.origin = Origin::Other;
            if f.name == n("Face5") {
                f.name = n("Face4x");
            }
            if f.name == n("Face6") {
                f.name = n("Face5x");
            }
        }
        for e in &mut s.edges {
            e.origin = Origin::Other;
            for f in &mut e.faces {
                if *f == n("Face5") {
                    *f = n("Face4x");
                }
                if *f == n("Face6") {
                    *f = n("Face5x");
                }
            }
        }
        s.faces.push(face(
            "Face7",
            Surface::Cylinder {
                axis: [0.0, 0.0, 1.0],
                radius: r,
                point: [cx, cy, 0.0],
            },
            Origin::Cut,
        ));
        let circle = |name: &str, z: f64, faces: &[&str]| EdgeInfo {
            name: n(name),
            curve: Curve::Circle {
                centre: [cx, cy, z],
                axis: [0.0, 0.0, 1.0],
                radius: r,
            },
            faces: faces.iter().map(|f| n(f)).collect(),
            origin: Origin::Cut,
        };
        s.edges.push(circle("Edge12", 0.0, &["Face4x", "Face7"]));
        s.edges.push(circle("Edge14", h, &["Face5x", "Face7"]));
        s.edges.push(line(
            "Edge15",
            [cx + r, cy, h],
            [cx + r, cy, 0.0],
            &["Face7", "Face7"],
            Origin::Cut,
        ));
        s
    }

    struct Plate {
        board: Board,
        topology: Topology,
        end: Cursor,
        pad: NodeId,
        hole: NodeId,
    }

    fn plate_with(pad: Shape, hole: Shape) -> Plate {
        let board = plate().unwrap();
        let end = board.cursors().last().unwrap();
        let (pad_id, hole_id) = (board.find("pad").unwrap(), board.find("hole").unwrap());
        let mut topology = Topology::new();
        topology.insert("pad", pad);
        topology.insert("hole", hole);
        Plate {
            board,
            topology,
            end,
            pad: pad_id,
            hole: hole_id,
        }
    }

    fn standard() -> Plate {
        plate_with(
            pad_box(40.0, 20.0, 10.0),
            cut_box(40.0, 20.0, 10.0, 12.0, 10.0, 5.0),
        )
    }

    fn names(r: &Outcome) -> Vec<&str> {
        match r {
            Resolution::Resolved(s) => s.names.iter().map(ElementName::as_str).collect(),
            Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => {
                panic!("{r:?}")
            }
        }
    }

    fn ask(p: &mut Plate, expr: RefExpr) -> (RefId, Outcome) {
        let id = p.board.add_ref(expr, p.end).unwrap();
        let r = resolve(&p.board, id, &p.topology);
        (id, r)
    }

    #[test]
    fn top_bottom_and_sides_resolve_in_the_tip_shape() {
        let mut p = standard();
        let pad = p.pad;
        // carried from the pad's own shape to the pocket's, where the caps were renamed
        assert_eq!(names(&ask(&mut p, RefExpr::TopOf(pad)).1), ["Face5x"]);
        assert_eq!(names(&ask(&mut p, RefExpr::BottomOf(pad)).1), ["Face4x"]);
        assert_eq!(
            names(&ask(&mut p, RefExpr::SidesOf(pad)).1),
            ["Face1", "Face2", "Face3", "Face4"]
        );
    }

    #[test]
    fn each_side_is_one_swept_face() {
        let mut p = standard();
        let pad = p.pad;
        for (side, face) in [
            (Side::Front, "Face1"),
            (Side::Right, "Face2"),
            (Side::Back, "Face3"),
            (Side::Left, "Face4"),
        ] {
            assert_eq!(names(&ask(&mut p, RefExpr::Facing(pad, side)).1), [face]);
        }
        let (id, _) = ask(&mut p, RefExpr::Facing(pad, Side::Front));
        assert_eq!(p.board.describe_ref(id), "pad front-of");
    }

    #[test]
    fn edges_of_sides_then_vertical_is_the_four_corners() {
        let mut p = standard();
        let pad = p.pad;
        let (sides, _) = ask(&mut p, RefExpr::SidesOf(pad));
        let (edges, r) = ask(&mut p, RefExpr::EdgesOf(sides));
        assert_eq!(names(&r).len(), 12, "{r:?}");
        let (_, v) = ask(&mut p, RefExpr::Filter(edges, Orientation::Vertical));
        assert_eq!(names(&v), ["Edge1", "Edge2", "Edge3", "Edge4"]);
        let (_, h) = ask(&mut p, RefExpr::Filter(edges, Orientation::Horizontal));
        assert_eq!(names(&h).len(), 8);
    }

    #[test]
    fn around_is_the_rim_on_the_face_the_cut_enters() {
        let mut p = standard();
        let hole = p.hole;
        let (_, r) = ask(&mut p, RefExpr::Around(hole));
        // the circle at the top; not the one at the bottom, nor the seam
        assert_eq!(names(&r), ["Edge14"]);
    }

    #[test]
    fn a_rim_survives_later_features_by_its_curve() {
        let mut p = standard();
        // a later feature whose shape names the same circle differently
        let mut later = cut_box(40.0, 20.0, 10.0, 12.0, 10.0, 5.0);
        for e in &mut later.edges {
            if e.name == n("Edge14") {
                e.name = n("Edge99");
            }
        }
        p.board.add_feature("round", FeatureKind::Fillet);
        p.end = p.board.cursors().last().unwrap();
        p.topology.insert("round", later);
        let hole = p.hole;
        let (_, r) = ask(&mut p, RefExpr::Around(hole));
        assert_eq!(names(&r), ["Edge99"]);
        match &r {
            Resolution::Resolved(set) => assert_eq!(p.board.label(set.base), Some("round")),
            other @ (Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_)) => {
                panic!("{other:?}")
            }
        }
    }

    /// Law 10: a selector matching two faces is Ambiguous, and both are listed.
    #[test]
    fn two_coplanar_tops_are_ambiguous_and_listed() {
        let mut shape = pad_box(40.0, 20.0, 10.0);
        let mut second = shape
            .faces
            .iter()
            .find(|f| f.name == n("Face6"))
            .unwrap()
            .clone();
        second.name = n("Face7");
        shape.faces.push(second);
        let mut p = plate_with(shape.clone(), shape);
        let pad = p.pad;
        let (_, r) = ask(&mut p, RefExpr::TopOf(pad));
        match r {
            Resolution::Ambiguous(c) => {
                let listed: Vec<&str> = c.as_slice().iter().map(|s| s.names[0].as_str()).collect();
                assert_eq!(listed, ["Face6", "Face7"]);
            }
            other @ (Resolution::Resolved(_) | Resolution::Lost(_) | Resolution::Pending(_)) => {
                panic!("{other:?}")
            }
        }
    }

    /// Law 10: provenance and geometry disagree: neither is taken.
    #[test]
    fn provenance_and_geometry_that_disagree_are_ambiguous() {
        let mut shape = pad_box(40.0, 20.0, 10.0);
        // the kernel's map calls the bottom the end cap; geometry says the top is the top
        for f in &mut shape.faces {
            if f.name == n("Face5") {
                f.origin = Origin::EndCap;
            }
            if f.name == n("Face6") {
                f.origin = Origin::Other;
            }
        }
        let mut p = plate_with(shape.clone(), shape);
        let pad = p.pad;
        let (_, r) = ask(&mut p, RefExpr::TopOf(pad));
        match r {
            Resolution::Ambiguous(c) => {
                let sets: Vec<Vec<&str>> = c
                    .as_slice()
                    .iter()
                    .map(|s| s.names.iter().map(ElementName::as_str).collect())
                    .collect();
                assert_eq!(sets, vec![vec!["Face5"], vec!["Face6"]]);
            }
            other @ (Resolution::Resolved(_) | Resolution::Lost(_) | Resolution::Pending(_)) => {
                panic!("{other:?}")
            }
        }
    }

    /// Law 10: when the producer is gone the reference is Lost, never another face.
    #[test]
    fn a_missing_or_suppressed_producer_is_lost() {
        let mut p = standard();
        let hole = p.hole;
        // the oracle reported no shape for the pocket
        let mut topology = Topology::new();
        topology.insert("pad", pad_box(40.0, 20.0, 10.0));
        p.topology = topology;
        let (_, r) = ask(&mut p, RefExpr::Around(hole));
        assert_eq!(r, Resolution::Lost(LostReason::ProducerGone));
        // and a suppressed pocket likewise
        let mut q = standard();
        q.board
            .record_build(q.hole, FeatureState::Suppressed)
            .unwrap();
        let hole = q.hole;
        let (id, r) = ask(&mut q, RefExpr::Around(hole));
        assert_eq!(r, Resolution::Lost(LostReason::ProducerGone));
        q.board.record_resolution(id, r).unwrap();
        assert_eq!(
            q.board.ref_refusal(id),
            Some(Why::ReferenceLost(id, LostReason::ProducerGone))
        );
    }

    #[test]
    fn a_face_the_later_shape_no_longer_has_is_lost() {
        let mut later = cut_box(40.0, 20.0, 10.0, 12.0, 10.0, 5.0);
        later.faces.retain(|f| f.name != n("Face5x"));
        let mut p = plate_with(pad_box(40.0, 20.0, 10.0), later);
        let pad = p.pad;
        let (_, r) = ask(&mut p, RefExpr::TopOf(pad));
        assert_eq!(r, Resolution::Lost(LostReason::NoMatch));
    }

    #[test]
    fn an_ambiguous_input_is_not_consumed() {
        let mut shape = pad_box(40.0, 20.0, 10.0);
        let mut second = shape
            .faces
            .iter()
            .find(|f| f.name == n("Face6"))
            .unwrap()
            .clone();
        second.name = n("Face7");
        shape.faces.push(second);
        let mut p = plate_with(shape.clone(), shape);
        let pad = p.pad;
        let (top, r) = ask(&mut p, RefExpr::TopOf(pad));
        p.board.record_resolution(top, r).unwrap();
        assert_eq!(p.board.ref_refusal(top), Some(Why::ReferenceAmbiguous(top)));
        let (_, e) = ask(&mut p, RefExpr::EdgesOf(top));
        assert_eq!(e, Resolution::Lost(LostReason::InputNotResolved));
    }

    #[test]
    fn selectors_ask_the_right_features() {
        let mut p = standard();
        let (pad, hole) = (p.pad, p.hole);
        assert_eq!(
            p.board.add_ref(RefExpr::TopOf(hole), p.end),
            Err(BoardError::NotASweep(hole))
        );
        assert_eq!(
            p.board.add_ref(RefExpr::Around(pad), p.end),
            Err(BoardError::NotACut(pad))
        );
    }

    /// A reference made at an earlier tip is stale for a word acting on a later one.
    #[test]
    fn a_reference_from_an_earlier_tip_is_stale() {
        let mut p = standard();
        let pad = p.pad;
        let early = p.board.cursor_after("pad").unwrap();
        let faces = p.board.add_ref(RefExpr::SidesOf(pad), early).unwrap();
        assert_eq!(
            p.board.add_ref(RefExpr::EdgesOf(faces), p.end),
            Err(BoardError::StaleReference(faces))
        );
    }

    #[test]
    fn a_resolved_reference_is_not_bound_to_another_set() {
        let mut p = standard();
        let pad = p.pad;
        let (id, r) = ask(&mut p, RefExpr::TopOf(pad));
        p.board.record_resolution(id, r.clone()).unwrap();
        // the same again is fine
        p.board.record_resolution(id, r).unwrap();
        let (_, other) = ask(&mut p, RefExpr::BottomOf(pad));
        assert_eq!(
            p.board.record_resolution(id, other),
            Err(BoardError::SilentRebind(id))
        );
    }

    /// Law 10 across an edit: the block gets taller, the same semantic sets resolve.
    #[test]
    fn the_same_sets_resolve_after_a_height_change() {
        let build = |h: f64| {
            let mut p = plate_with(
                pad_box(40.0, 20.0, h),
                cut_box(40.0, 20.0, h, 12.0, 10.0, 5.0),
            );
            let pad = p.pad;
            let (sides, _) = ask(&mut p, RefExpr::SidesOf(pad));
            let (edges, _) = ask(&mut p, RefExpr::EdgesOf(sides));
            [
                ask(&mut p, RefExpr::TopOf(pad)).1,
                ask(&mut p, RefExpr::BottomOf(pad)).1,
                ask(&mut p, RefExpr::SidesOf(pad)).1,
                ask(&mut p, RefExpr::Filter(edges, Orientation::Vertical)).1,
            ]
        };
        let (before, after) = (build(10.0), build(25.0));
        for (was, now) in before.into_iter().zip(after) {
            let Ok(binding) = Binding::bind(was) else {
                panic!("did not resolve before");
            };
            match binding.rebind(now) {
                Rebind::Held(_) => {}
                other @ (Rebind::Moved { .. }
                | Rebind::Ambiguous { .. }
                | Rebind::Lost { .. }
                | Rebind::Pending { .. }) => {
                    panic!("moved or lost: {other:?}")
                }
            }
        }
    }

    // ---- fillet and chamfer: the postcondition from the resolved edges -------

    use crate::board::{Facts, NodeFact};
    use crate::delta::Gap;
    use crate::kinds::Reaction;
    use crate::operand::Dressed;

    /// The plate after its hole, then a dress-up of the edges reference `edges`.
    fn dressed(p: &mut Plate, kind: FeatureKind, edges: RefId) -> NodeId {
        let id = p.board.add_feature("dress", kind);
        p.board.set_feature_edges(id, edges).unwrap();
        id
    }

    fn facts(v: u32, e: u32, f: u32, l: u32, s: u32, g: u32) -> Facts {
        Facts {
            solids: s,
            euler: crate::ledger::Euler {
                vertices: v,
                edges: e,
                faces: f,
                loops: l,
                shells: s,
                genus: g,
            },
        }
    }

    fn resolved_edges(p: &mut Plate, names_of: impl Fn(&Shape) -> Vec<ElementName>) -> RefId {
        // an edge reference resolved by hand to the edges `names_of` picks out of the tip's shape
        let pad = p.pad;
        let (sides, _) = ask(p, RefExpr::SidesOf(pad));
        let (edges, _) = ask(p, RefExpr::EdgesOf(sides));
        let shape = p.topology.shape("hole").unwrap().clone();
        let names = names_of(&shape);
        let picked: Vec<EdgeInfo> = shape
            .edges
            .iter()
            .filter(|e| names.contains(&e.name))
            .cloned()
            .collect();
        let base = p.board.tip(p.end).unwrap();
        p.board
            .record_resolution(
                edges,
                Resolution::Resolved(ElementSet::of_edges(base, picked)),
            )
            .unwrap();
        edges
    }

    #[test]
    fn isolated_line_edges_are_predicted_as_local_operations() {
        for kind in [FeatureKind::Fillet, FeatureKind::Chamfer] {
            let mut p = standard();
            // the four corners: Edge1..Edge4 never meet
            let r = resolved_edges(&mut p, |_| {
                (1..=4).map(|i| n(&format!("Edge{i}"))).collect()
            });
            let id = dressed(&mut p, kind, r);
            // the checker's judgement on the kernel's shape, and the reach
            p.board
                .record_fact(id, NodeFact::Dressed(Dressed::Isolated))
                .unwrap();
            p.board.set_dress_footprint(id, 1.0).unwrap();
            // the plate with its hole is (10,15,7,9,1,1); four isolated edges add (2,3,1,1) each
            assert_eq!(p.board.postcondition(id), Ok(facts(18, 27, 11, 13, 1, 1)));
        }
    }

    /// T5.0 (cad-core-007 ruling 1): the board predicts a dress-up by what
    /// the checker judged its edges to be on the kernel's shape: not judged,
    /// or judged to touch a face an earlier cut or dress-up made, it is the
    /// kernel's to say, isolated or not.
    #[test]
    fn a_dress_up_not_judged_or_on_an_earlier_face_is_the_kernels() {
        for judged in [None, Some(Dressed::OnEarlier), Some(Dressed::Other)] {
            let mut p = standard();
            let r = resolved_edges(&mut p, |_| {
                (1..=4).map(|i| n(&format!("Edge{i}"))).collect()
            });
            let id = dressed(&mut p, FeatureKind::Fillet, r);
            if let Some(d) = judged {
                p.board.record_fact(id, NodeFact::Dressed(d)).unwrap();
            }
            p.board.set_dress_footprint(id, 1.0).unwrap();
            assert_eq!(
                p.board.postcondition(id),
                Err(Gap::NeedsRehearsal(Reaction::LocalOperation)),
                "{judged:?}"
            );
        }
    }

    /// The T1.3 finding: edges meeting at a vertex are not the isolated delta.
    #[test]
    fn edges_that_meet_are_left_to_the_kernel() {
        let mut p = standard();
        // Edge1 runs up the corner at (0,0); Edge9 runs along the top from (0,0,..) ... they share a vertex
        let r = resolved_edges(&mut p, |_| vec![n("Edge1"), n("Edge5")]);
        let id = dressed(&mut p, FeatureKind::Fillet, r);
        assert_eq!(
            p.board.postcondition(id),
            Err(Gap::NeedsRehearsal(Reaction::LocalOperation))
        );
    }

    #[test]
    fn a_circle_is_left_to_the_kernel() {
        let mut p = standard();
        let hole = p.hole;
        let (rim, r) = ask(&mut p, RefExpr::Around(hole));
        p.board.record_resolution(rim, r).unwrap();
        let id = dressed(&mut p, FeatureKind::Chamfer, rim);
        assert_eq!(
            p.board.postcondition(id),
            Err(Gap::NeedsRehearsal(Reaction::LocalOperation))
        );
    }

    #[test]
    fn edges_not_yet_resolved_are_a_gap_not_a_guess() {
        let mut p = standard();
        let hole = p.hole;
        let (rim, _) = ask(&mut p, RefExpr::Around(hole));
        let id = dressed(&mut p, FeatureKind::Chamfer, rim);
        assert_eq!(p.board.postcondition(id), Err(Gap::NeedsReference));
    }

    /// Fillet and chamfer are legal on a solid (their phrase names the
    /// edges); an edge reference live at the tip is what they rest on too,
    /// and a lost one is not.
    #[test]
    fn fillet_and_chamfer_rest_on_a_live_edge_reference() {
        let mut p = standard();
        let end = p.end;
        let tip = p.board.tip(end).unwrap();
        for w in [Word::Fillet, Word::Chamfer] {
            assert_eq!(
                p.board.verdict(w, end),
                Verdict::Legal {
                    depends_on: vec![tip]
                }
            );
        }
        let hole = p.hole;
        let (rim, r) = ask(&mut p, RefExpr::Around(hole));
        for w in [Word::Fillet, Word::Chamfer] {
            assert_eq!(
                p.board.verdict(w, end),
                Verdict::Legal {
                    depends_on: vec![tip, tip]
                },
                "{w:?}"
            );
        }
        p.board
            .record_resolution(rim, Resolution::Lost(LostReason::NoMatch))
            .unwrap();
        let _ = r;
        assert_eq!(
            p.board.verdict(Word::Chamfer, end),
            Verdict::Legal {
                depends_on: vec![tip]
            }
        );
    }
}
