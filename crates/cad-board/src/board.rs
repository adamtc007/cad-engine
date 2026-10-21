//! The board: typed nodes carrying state, typed edges carrying meaning, an
//! ordered feature history and a cursor into it (V&S: The board; DAG
//! requirements, rows 1 and 3).
//!
//! State is positional: a node exists at a cursor only if it comes before it
//! in the history, and a sketch is Consumed only once a feature visible at the
//! cursor takes it as a profile. Realised facts are recorded from the oracle
//! and checked against the ledgers before the board accepts them (Law 9).

use crate::assembly::{Instance, InstanceId, Part, PartSource, Placement, Prediction, placed};
use crate::datum::{DatumEntry, DatumId};
use crate::delta::{Delta, Gap, Operation, ProfileShape, Step, postcondition};
use crate::drawing::{
    Dimension, DimensionEntry, DimensionId, Drawing, Export, ExportFormat, Exported, GroupId,
    GroupSlot, InView, Measure, Projection, Section, SectionSide, Sheet, SheetId, SheetSize, Stub,
    TitleBlock, View, ViewEntry, ViewGeometry, ViewGroup, ViewId,
};
use crate::footprint::Footprint;
use crate::frame::Frame;
use crate::interface::{Interface, InterfaceId, Mismatch};
use crate::kinds::{DatumKind, EdgeKind, FeatureKind, Reaction, SketchGeometryKind, TopologyKind};
use crate::ledger::{AssemblyDof, Euler, Ledger, SketchDof, Unsupported};
use crate::reference::{LostReason, Query, Resolution};
use crate::select::{ElementSet, Orientation, RefExpr, RefId, cuts, sweeps};
use crate::topology::{Curve, Vec3, near3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub(crate) usize);

/// A sketch's state at a cursor (V&S: Declared → Solved(dof n) → FullyConstrained → Consumed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchState {
    Declared,
    Solved {
        dof: i64,
    },
    /// The solver reports more freedom than the DoF ledger counts: some
    /// constraint is redundant or degenerate (the necessary-not-sufficient
    /// case, ruled 2026-10-19). Not fully constrained for any word.
    RedundantOrDegenerate {
        ledger: i64,
        solver: i64,
    },
    FullyConstrained,
    Consumed,
}

/// Realised facts the kernel returned for a built feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub solids: u32,
    pub euler: Euler,
}

/// A feature's state (V&S: Declared → Built(facts) or Failed(reason); Suppressed passes its base through).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeatureState {
    Declared,
    Built(Facts),
    /// Built as far as the board can tell, with no facts: the result cannot be
    /// predicted from the counts and the kernel has not been asked. A word
    /// that needs a solid from it is refused with the gap (ruled 2026-10-19).
    Unpredicted(Gap),
    Failed(String),
    Suppressed,
}

/// A realised topology element, as the oracle names it at one version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ElementId {
    pub(crate) kind: TopologyKind,
    pub(crate) index: u32,
}

#[derive(Clone, Debug, PartialEq)]
enum Payload {
    Sketch {
        dof: SketchDof,
        /// Each profile with the one it is a hole in: `None` for an outline.
        /// Outlines lie apart from each other; a hole lies strictly inside its
        /// outline and apart from the outline's other holes.
        profiles: Vec<(ProfileShape, Option<usize>)>,
        solver_dof: Option<i64>,
    },
    Feature {
        kind: FeatureKind,
        state: FeatureState,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct Node {
    name: String,
    payload: Payload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Edge {
    kind: EdgeKind,
    from: NodeId,
    to: NodeId,
}

/// A semantic reference to realised topology ("an edge of the Pad"), with its
/// current resolution.
#[derive(Clone, Debug, PartialEq)]
struct TopologyReference {
    producer: NodeId,
    kind: TopologyKind,
    resolution: Resolution<ElementId>,
}

/// A position in the history: after the first `n` nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cursor(usize);

impl Cursor {
    /// The cursor just before a node: what it was made on.
    pub(crate) fn before(id: NodeId) -> Cursor {
        Cursor(id.0)
    }

    /// How many nodes of the history lie before the cursor.
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoardError {
    UnknownNode(NodeId),
    NoSuchName(String),
    /// A sketch used geometry the DoF table has no count for (Law 8).
    Unsupported(SketchGeometryKind),
    NotASketch(NodeId),
    /// A profile was made a hole in one the sketch does not have.
    NoSuchProfile(NodeId, usize),
    NotAFeature(NodeId),
    /// The solver reports less freedom than the DoF ledger counts: the table
    /// or the model is wrong (Law 6, ruled 2026-10-19).
    SolverBelowLedger {
        node: NodeId,
        ledger: i64,
        solver: i64,
    },
    /// The feature was reported built but its base feature has not been.
    BaseNotBuilt(NodeId),
    /// The kernel's facts differ from the prediction `facts_before + delta`.
    EulerMismatch {
        node: NodeId,
        predicted: Facts,
        reported: Facts,
    },
    /// The kernel's counts for a built feature break Euler–Poincaré (Law 9).
    EulerLedger {
        node: NodeId,
        ledger: Ledger,
    },
    /// `top-of`, `bottom-of` and `sides-of` ask a pad.
    NotASweep(NodeId),
    /// `around` asks a pocket or a hole.
    NotACut(NodeId),
    UnknownReference(RefId),
    /// A reference was made at an earlier tip than the word using it acts on:
    /// the shape it was resolved in is no longer the shape being changed.
    StaleReference(RefId),
    /// A reference already resolved to one set would be bound to another.
    SilentRebind(RefId),
    UnknownDatum(DatumId),
    UnknownInterface(InterfaceId),
    UnknownPart(PartId),
    /// A reference into a part as a whole is a placeholder's: a made part's
    /// interfaces are its own file's, and its history is not on this board.
    MadePart(PartId),
    UnknownInstance(InstanceId),
    /// A datum already resolved to one place would be put in another.
    DatumMoved(DatumId),
    NoSuchSheet(SheetId),
    NoSuchView(ViewId),
    NoSuchGroup(GroupId),
    /// A sheet is written as DXF, SVG or PDF, a solid as STEP, STL or FCStd.
    ExportFormat {
        of: Exported,
        format: ExportFormat,
    },
    /// A section is seen square on to its plane: the side it is seen from
    /// looks along the plane's normal.
    SectionNotSquare {
        normal: Vec3,
        direction: Vec3,
    },
    /// A projection group draws each side named once, at least one.
    GroupSides(Vec<Projection>),
    /// A third-angle group anchored on one side has no place that draws
    /// another as it looks: it would be drawn turned.
    NotInGroup {
        anchor: Projection,
        side: Projection,
    },
    NoSuchDimension(DimensionId),
    /// A value was read back for a dimension not Resolved in its view.
    DimensionNotResolved(DimensionId),
    /// A stub is where a dimension that waits on a value is drawn.
    DimensionNotPending(DimensionId),
    /// The kernel shows a dimension other than the board's own number for it.
    DimensionMismatch {
        dimension: DimensionId,
        predicted: f64,
        measured: f64,
    },
}

impl From<Unsupported> for BoardError {
    fn from(u: Unsupported) -> Self {
        BoardError::Unsupported(u.0)
    }
}

/// How `record_build` checked the facts it accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    /// Balanced and equal to `facts_before + delta`.
    Predicted,
    /// Balanced, with no prediction available; the kernel's word stands, visibly.
    Unpredicted(Gap),
    /// The state carried no facts to check.
    NoFacts,
}

/// The four-word stub lexicon of T1.1. Signatures and examples arrive with
/// the reader (T1.2); the gloss is here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Sketch,
    Pad,
    Pocket,
    Fillet,
    Chamfer,
    Pattern,
}

impl Word {
    pub(crate) const ALL: [Word; 6] = [
        Word::Sketch,
        Word::Pad,
        Word::Pocket,
        Word::Fillet,
        Word::Chamfer,
        Word::Pattern,
    ];

    pub fn gloss(self) -> &'static str {
        match self {
            Word::Sketch => "draw a profile on a frame",
            Word::Pad => "raise a solid from a profile",
            Word::Pocket => "cut a profile into the solid",
            Word::Fillet => "round the referenced edges of the solid",
            Word::Chamfer => "bevel the referenced edges of the solid",
            Word::Pattern => "repeat a feature of the solid",
        }
    }
}

/// Why a word's precondition fails at a cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// No fully constrained sketch is waiting to be used.
    NoFreeProfile,
    /// The body has no single built solid at the cursor.
    NoSolid,
    /// The base feature's result could not be predicted, so there is no solid
    /// to act on until the kernel is asked: the gap, never `NoSolid`.
    Unpredicted(Gap),
    /// No edge reference resolves at the cursor.
    NoEdgeReference,
    /// The last feature is not one that can be repeated (a pocket, or a
    /// pattern of one).
    NothingToRepeat,
    /// A reference this word consumes resolved to several candidates.
    ReferenceAmbiguous(RefId),
    /// A reference this word consumes no longer resolves.
    ReferenceLost(RefId, LostReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Legal, with the nodes whose state the verdict depends on.
    Legal {
        depends_on: Vec<NodeId>,
    },
    Illegal(Why),
}

/// A selector made at a cursor, with its resolution once an oracle has spoken.
#[derive(Clone, Debug, PartialEq)]
struct RefEntry {
    expr: RefExpr,
    at: Cursor,
    resolution: Option<Resolution<ElementSet>>,
}

#[derive(Clone, Debug, PartialEq)]
struct InterfaceEntry {
    interface: Interface,
    at_tip: Option<Resolution<ElementSet>>,
    check: Option<Result<(), Mismatch>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    history: Vec<Node>,
    edges: Vec<Edge>,
    references: Vec<TopologyReference>,
    selectors: Vec<RefEntry>,
    /// The edge reference each fillet or chamfer works on.
    feature_edges: Vec<(NodeId, RefId)>,
    /// How far each pocket goes, where it is not through the solid.
    cuts: Vec<(NodeId, Cut)>,
    /// What each pattern repeats.
    patterns: Vec<(NodeId, Pattern)>,
    /// The frame of each sketch whose frame is known.
    frames: Vec<(NodeId, Frame)>,
    /// The datums (layer 3), in the order made.
    datums: Vec<DatumEntry>,
    /// Where each cut whose numbers are known takes material away.
    footprints: Vec<(NodeId, Footprint)>,
    /// The interfaces the part exposes (layer 7), each with its resolution at
    /// the tip and what checking the topology there against its kind and size
    /// found.
    interfaces: Vec<InterfaceEntry>,
    /// The holes in the design (Law 12): each node that holds a value not yet
    /// given, with its query. What is built on one is blocked by it.
    pending: Vec<(NodeId, Query)>,
    /// The parts (layer 8's units): made in files of their own, each with
    /// its recorded facts and never its history, or `tbd`.
    parts: Vec<Part>,
    /// The instances of the parts (layer 8), each placed.
    instances: Vec<Instance>,
    /// The references each node is drawn on or placed by.
    waits: Vec<(NodeId, RefId)>,
    /// Layer 9: the sheets, the views that project solids onto them and the
    /// dimensions that annotate the views.
    drawing: Drawing,
}

/// A part on the board (a made one, or a `tbd` placeholder).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartId(pub(crate) usize);

/// What a pattern feature repeats: a feature, a number of times in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pattern {
    /// The feature repeated (or the pattern, for a pattern of a pattern).
    pub(crate) source: NodeId,
    /// Copies in all, the original included.
    pub(crate) instances: u32,
    /// Whether the copies lie apart from each other and from every other feature
    /// and inside the faces they enter. The caller, which holds the numbers,
    /// says; where it cannot, the pattern is a gap.
    pub(crate) disjoint: bool,
}

impl Pattern {
    pub fn new(source: NodeId, instances: u32, disjoint: bool) -> Pattern {
        Pattern {
            source,
            instances,
            disjoint,
        }
    }
}

/// How far a pocket goes. A pocket not listed on the board goes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// All the way through the solid, the profile inside both end faces.
    Through,
    /// Into the solid from an end face, the floor short of the far face.
    Blind,
    /// Where it ends depends on something the board does not hold (a face the
    /// kernel names, a profile that may reach the face's edge): the kernel's to say.
    Unknown,
}

impl Board {
    pub fn new() -> Self {
        Board::default()
    }

    fn push(&mut self, name: String, payload: Payload) -> NodeId {
        self.history.push(Node { name, payload });
        NodeId(self.history.len() - 1)
    }

    /// Append a sketch whose geometry and constraints add up to `dof`.
    pub fn add_sketch(&mut self, name: impl Into<String>, dof: SketchDof) -> NodeId {
        self.push(
            name.into(),
            Payload::Sketch {
                dof,
                profiles: Vec::new(),
                solver_dof: None,
            },
        )
    }

    /// Add a profile to a sketch, for Euler prediction. The first profile is
    /// the outline; each later one is a hole in it (that nesting is the
    /// caller's to have checked). For disjoint profiles use `add_profile_in`.
    pub fn add_profile(&mut self, id: NodeId, shape: ProfileShape) -> Result<(), BoardError> {
        let parent = match self.history.get(id.0).map(|n| &n.payload) {
            Some(Payload::Sketch { profiles, .. }) if !profiles.is_empty() => Some(0),
            Some(Payload::Sketch { .. } | Payload::Feature { .. }) | None => None,
        };
        self.add_profile_in(id, shape, parent)
    }

    /// Add a profile to a sketch: an outline (`None`), or a hole in the
    /// profile at index `parent` (that nesting is the caller's to have checked).
    pub fn add_profile_in(
        &mut self,
        id: NodeId,
        shape: ProfileShape,
        parent: Option<usize>,
    ) -> Result<(), BoardError> {
        let node = self
            .history
            .get_mut(id.0)
            .ok_or(BoardError::UnknownNode(id))?;
        match &mut node.payload {
            Payload::Sketch { profiles, .. } => {
                if let Some(p) = parent.filter(|p| *p >= profiles.len()) {
                    return Err(BoardError::NoSuchProfile(id, p));
                }
                profiles.push((shape, parent));
                Ok(())
            }
            Payload::Feature { .. } => Err(BoardError::NotASketch(id)),
        }
    }

    pub fn add_feature(&mut self, name: impl Into<String>, kind: FeatureKind) -> NodeId {
        self.push(
            name.into(),
            Payload::Feature {
                kind,
                state: FeatureState::Declared,
            },
        )
    }

    pub fn link(&mut self, kind: EdgeKind, from: NodeId, to: NodeId) -> Result<(), BoardError> {
        self.node(from)?;
        self.node(to)?;
        self.edges.push(Edge { kind, from, to });
        Ok(())
    }

    /// Declare a reference to realised topology produced by `producer`.
    #[cfg(test)]
    pub(crate) fn reference(
        &mut self,
        producer: NodeId,
        kind: TopologyKind,
        resolution: Resolution<ElementId>,
    ) -> Result<(), BoardError> {
        self.feature_kind(producer)?;
        self.references.push(TopologyReference {
            producer,
            kind,
            resolution,
        });
        Ok(())
    }

    /// Make a semantic reference at `at`: what is asked, of which feature, with
    /// no resolution yet. The operands must be what the selector can be asked of.
    pub fn add_ref(&mut self, expr: RefExpr, at: Cursor) -> Result<RefId, BoardError> {
        let feature = |board: &Board, f: NodeId| -> Result<FeatureKind, BoardError> {
            if !board.visible(f, at) {
                return Err(BoardError::UnknownNode(f));
            }
            board.feature_kind(f)
        };
        match expr {
            RefExpr::TopOf(f)
            | RefExpr::BottomOf(f)
            | RefExpr::SidesOf(f)
            | RefExpr::Facing(f, _) => {
                if !sweeps(feature(self, f)?) {
                    return Err(BoardError::NotASweep(f));
                }
            }
            RefExpr::Tbd(p) => {
                let part = self.parts.get(p.0).ok_or(BoardError::UnknownPart(p))?;
                if !part.is_tbd() {
                    return Err(BoardError::MadePart(p));
                }
            }
            RefExpr::Around(f) => {
                if !cuts(feature(self, f)?) {
                    return Err(BoardError::NotACut(f));
                }
            }
            RefExpr::WallsOf(f) => {
                feature(self, f)?;
                if self.cut_root(f).is_none() {
                    return Err(BoardError::NotACut(f));
                }
            }
            RefExpr::EdgesOf(r) | RefExpr::Filter(r, _) => {
                let was = self.ref_at(r).ok_or(BoardError::UnknownReference(r))?;
                if self.tip(was) != self.tip(at) {
                    return Err(BoardError::StaleReference(r));
                }
            }
        }
        // a placeholder part is pending from the start, whatever is asked of it
        let resolution = match expr {
            RefExpr::Tbd(p) => self.part_query(p).map(Resolution::Pending),
            RefExpr::TopOf(_)
            | RefExpr::BottomOf(_)
            | RefExpr::SidesOf(_)
            | RefExpr::Facing(..)
            | RefExpr::EdgesOf(_)
            | RefExpr::Filter(..)
            | RefExpr::WallsOf(_)
            | RefExpr::Around(_) => None,
        };
        self.selectors.push(RefEntry {
            expr,
            at,
            resolution,
        });
        Ok(RefId(self.selectors.len() - 1))
    }

    /// Say which edges a fillet or chamfer works on.
    pub fn set_feature_edges(&mut self, feature: NodeId, edges: RefId) -> Result<(), BoardError> {
        self.feature_kind(feature)?;
        if self.ref_expr(edges).is_none() {
            return Err(BoardError::UnknownReference(edges));
        }
        self.feature_edges.push((feature, edges));
        Ok(())
    }

    /// Say how far a pocket goes (a pocket with no entry goes through).
    pub fn set_cut(&mut self, feature: NodeId, cut: Cut) -> Result<(), BoardError> {
        self.feature_kind(feature)?;
        self.cuts.retain(|(f, _)| *f != feature);
        self.cuts.push((feature, cut));
        Ok(())
    }

    pub(crate) fn cut(&self, feature: NodeId) -> Cut {
        self.cuts
            .iter()
            .find(|(f, _)| *f == feature)
            .map_or(Cut::Through, |(_, c)| *c)
    }

    /// Say what a pattern repeats.
    pub fn set_pattern(&mut self, feature: NodeId, pattern: Pattern) -> Result<(), BoardError> {
        self.feature_kind(feature)?;
        self.feature_kind(pattern.source)?;
        self.patterns.retain(|(f, _)| *f != feature);
        self.patterns.push((feature, pattern));
        Ok(())
    }

    /// Record where a sketch lies: its frame in the world.
    pub fn set_frame(&mut self, sketch: NodeId, frame: Frame) -> Result<(), BoardError> {
        match self.history.get(sketch.0).map(|n| &n.payload) {
            Some(Payload::Sketch { .. }) => {
                self.frames.retain(|(s, _)| *s != sketch);
                self.frames.push((sketch, frame));
                Ok(())
            }
            Some(Payload::Feature { .. }) => Err(BoardError::NotASketch(sketch)),
            None => Err(BoardError::UnknownNode(sketch)),
        }
    }

    /// The frame of a sketch, once it is known.
    pub fn frame(&self, sketch: NodeId) -> Option<Frame> {
        self.frames
            .iter()
            .find(|(s, _)| *s == sketch)
            .map(|(_, f)| *f)
    }

    /// Declare an interface the part exposes.
    pub fn add_interface(&mut self, interface: Interface) -> Result<InterfaceId, BoardError> {
        self.ref_expr(interface.reference)
            .ok_or(BoardError::UnknownReference(interface.reference))?;
        self.interfaces.push(InterfaceEntry {
            interface,
            at_tip: None,
            check: None,
        });
        Ok(InterfaceId(self.interfaces.len() - 1))
    }

    /// Record what checking an interface against its resolved topology found.
    pub fn record_interface_check(
        &mut self,
        id: InterfaceId,
        result: Result<(), Mismatch>,
    ) -> Result<(), BoardError> {
        let entry = self
            .interfaces
            .get_mut(id.0)
            .ok_or(BoardError::UnknownInterface(id))?;
        entry.check = Some(result);
        Ok(())
    }

    /// Record what an interface's reference resolved to at the tip: an
    /// interface is a claim about the finished piece, whatever cursor it was
    /// made at (cad-ref-003 ruling 5). A check made before is dropped.
    pub fn record_interface_resolution(
        &mut self,
        id: InterfaceId,
        resolution: Resolution<ElementSet>,
    ) -> Result<(), BoardError> {
        let entry = self
            .interfaces
            .get_mut(id.0)
            .ok_or(BoardError::UnknownInterface(id))?;
        entry.at_tip = Some(resolution);
        entry.check = None;
        Ok(())
    }

    /// What an interface resolved to at the tip, once the kernel has said.
    pub fn interface_resolution(&self, id: InterfaceId) -> Option<&Resolution<ElementSet>> {
        self.interfaces.get(id.0)?.at_tip.as_ref()
    }

    /// An interface's resolution at the tip, in words (as `describe_resolution`).
    pub fn describe_interface(&self, id: InterfaceId) -> String {
        let Some(entry) = self.interfaces.get(id.0) else {
            return "no such interface".to_owned();
        };
        self.describe(entry.interface.reference, entry.at_tip.as_ref())
    }

    pub fn interfaces(&self) -> Vec<InterfaceId> {
        (0..self.interfaces.len()).map(InterfaceId).collect()
    }

    pub fn interface(&self, id: InterfaceId) -> Option<&Interface> {
        self.interfaces.get(id.0).map(|e| &e.interface)
    }

    /// What checking the interface against its topology found, once it was checked.
    pub fn interface_check(&self, id: InterfaceId) -> Option<&Result<(), Mismatch>> {
        self.interfaces.get(id.0).and_then(|e| e.check.as_ref())
    }

    /// Record where a cut (a pocket, or a pattern of one) takes material away.
    pub fn set_footprint(&mut self, cut: NodeId, footprint: Footprint) -> Result<(), BoardError> {
        self.feature_kind(cut)?;
        self.footprints.retain(|(f, _)| *f != cut);
        self.footprints.push((cut, footprint));
        Ok(())
    }

    /// Record where a fillet or chamfer may reach, from the edges it dresses as
    /// they resolved and its radius or size `by`. Nothing is recorded while the
    /// edges are not resolved: the dress-up then may cross anything.
    pub fn set_dress_footprint(&mut self, dress: NodeId, by: f64) -> Result<(), BoardError> {
        let edges = self
            .feature_edges(dress)
            .ok_or(BoardError::NotAFeature(dress))?;
        let print = match self.ref_resolution(edges) {
            Some(Resolution::Resolved(set)) => Footprint::of_edges(&set.edges, by),
            Some(Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_))
            | None => None,
        };
        match print {
            Some(p) => self.set_footprint(dress, p),
            None => Ok(()),
        }
    }

    pub(crate) fn footprint(&self, cut: NodeId) -> Option<&Footprint> {
        self.footprints
            .iter()
            .find(|(f, _)| *f == cut)
            .map(|(_, p)| p)
    }

    /// The earlier cut or dress-up a cut crosses, or may: one whose footprint
    /// touches or overlaps its own, or one of them without a footprint, so that
    /// it cannot be ruled out. A pattern is not judged against what it repeats.
    pub fn crossing(&self, id: NodeId) -> Option<NodeId> {
        let mut repeated = Vec::new();
        let mut root = id;
        while let Some(p) = self.pattern(root) {
            repeated.push(p.source);
            root = p.source;
        }
        let own = self.footprint(id);
        (0..id.0)
            .map(NodeId)
            .filter(|f| {
                matches!(
                    self.feature_kind(*f),
                    Ok(FeatureKind::Pocket
                        | FeatureKind::Hole
                        | FeatureKind::Pattern
                        | FeatureKind::Fillet
                        | FeatureKind::Chamfer)
                ) && !repeated.contains(f)
                    && !matches!(
                        self.feature_state(*f, Cursor(id.0)),
                        Some(FeatureState::Suppressed)
                    )
            })
            .find(|f| match (own, self.footprint(*f)) {
                (Some(a), Some(b)) => a.crosses(b),
                (None, _) | (_, None) => true,
            })
    }

    /// Record that `node` holds a value not yet given (Law 12): it is pending,
    /// and what is built on it is blocked, until the source gives the value.
    pub fn set_pending(&mut self, node: NodeId, query: Query) -> Result<(), BoardError> {
        self.node(node)?;
        self.pending.retain(|(n, _)| *n != node);
        self.pending.push((node, query));
        Ok(())
    }

    /// The query a node holds itself, if it holds one.
    pub fn pending(&self, node: NodeId) -> Option<&Query> {
        self.pending
            .iter()
            .find(|(n, _)| *n == node)
            .map(|(_, q)| q)
    }

    /// The query a node waits on: its own, its sketch's, a reference's it is
    /// made from, or one the solid it is built on waits on.
    pub fn blocked_by(&self, node: NodeId) -> Option<Query> {
        self.pending(node)
            .cloned()
            .or_else(|| self.blocked_upstream(node))
    }

    /// The query a node waits on through what it is made from, not its own.
    pub fn blocked_upstream(&self, node: NodeId) -> Option<Query> {
        let waiting = |r: RefId| match self.ref_resolution(r) {
            Some(Resolution::Pending(q)) => Some(q.clone()),
            Some(Resolution::Resolved(_) | Resolution::Ambiguous(_) | Resolution::Lost(_))
            | None => None,
        };
        let own = self
            .waits
            .iter()
            .filter(|(n, _)| *n == node)
            .find_map(|(_, r)| waiting(*r));
        if own.is_some() {
            return own;
        }
        match &self.node(node).ok()?.payload {
            Payload::Sketch { .. } => None,
            Payload::Feature { .. } => self
                .profile_sketch(node)
                .and_then(|s| self.blocked_by(s))
                .or_else(|| self.feature_edges(node).and_then(waiting))
                .or_else(|| {
                    self.tip(Cursor(node.0))
                        .and_then(|base| self.blocked_by(base))
                }),
        }
    }

    /// Record that `node` is drawn on, or placed by, the faces `reference`
    /// names: a sketch's face, a centre it is drawn about, a face a cut runs up to.
    pub fn wait_on(&mut self, node: NodeId, reference: RefId) -> Result<(), BoardError> {
        self.node(node)?;
        self.ref_expr(reference)
            .ok_or(BoardError::UnknownReference(reference))?;
        self.waits.push((node, reference));
        Ok(())
    }

    /// The first node of the history that waits on a query: what comes before
    /// it is all determined, and can be built.
    pub fn first_blocked(&self) -> Option<NodeId> {
        (0..self.history.len())
            .map(NodeId)
            .find(|n| self.blocked_by(*n).is_some())
    }

    /// Every query on the board, in history order.
    pub fn queries(&self) -> Vec<(NodeId, &Query)> {
        let mut q: Vec<(NodeId, &Query)> = self.pending.iter().map(|(n, q)| (*n, q)).collect();
        q.sort_by_key(|(n, _)| *n);
        q
    }

    /// Put a placeholder part on the board (`tbd part`): a name and nothing
    /// else, pending everywhere a reference into it would resolve.
    /// A sheet to draw on (layer 9).
    pub fn add_sheet(&mut self, name: impl Into<String>, size: SheetSize) -> SheetId {
        self.drawing.sheets.push(Sheet {
            name: name.into(),
            size,
            title_block: TitleBlock::default(),
        });
        SheetId(self.drawing.sheets.len() - 1)
    }

    /// Write a sheet's title block (`sheet :title :number :drawn-by`).
    pub fn set_title_block(&mut self, id: SheetId, title_block: TitleBlock) {
        if let Some(s) = self.drawing.sheets.get_mut(id.0) {
            s.title_block = title_block;
        }
    }

    pub fn sheets(&self) -> Vec<SheetId> {
        (0..self.drawing.sheets.len()).map(SheetId).collect()
    }

    pub fn sheet(&self, id: SheetId) -> Option<&Sheet> {
        self.drawing.sheets.get(id.0)
    }

    /// A view of a solid on a sheet: it `projects` the feature node named,
    /// which must be a feature of the history, onto a sheet already made.
    pub fn add_view(&mut self, view: View) -> Result<ViewId, BoardError> {
        self.feature_kind(view.projects)?;
        if self.drawing.sheets.get(view.sheet.0).is_none() {
            return Err(BoardError::NoSuchSheet(view.sheet));
        }
        self.drawing.views.push(ViewEntry {
            view,
            geometry: None,
        });
        Ok(ViewId(self.drawing.views.len() - 1))
    }

    /// A third-angle projection group of `projects` on `sheet`: an item for
    /// each side named, the first the anchor, each a view of its own in its
    /// place about the anchor (`GroupSlot::of`), the group's scale and place.
    pub fn add_view_group(
        &mut self,
        name: impl Into<String>,
        sheet: SheetId,
        projects: NodeId,
        from: &[Projection],
        scale: f64,
        at: [f64; 2],
    ) -> Result<GroupId, BoardError> {
        self.feature_kind(projects)?;
        if self.drawing.sheets.get(sheet.0).is_none() {
            return Err(BoardError::NoSuchSheet(sheet));
        }
        let repeated = from.iter().enumerate().any(|(i, p)| from[..i].contains(p));
        let Some(&anchor) = from.first().filter(|_| !repeated) else {
            return Err(BoardError::GroupSides(from.to_vec()));
        };
        let slots = from
            .iter()
            .map(|&side| GroupSlot::of(anchor, side).ok_or(BoardError::NotInGroup { anchor, side }))
            .collect::<Result<Vec<_>, _>>()?;
        let name = name.into();
        let id = GroupId(self.drawing.groups.len());
        let mut items = Vec::with_capacity(from.len());
        for (&side, slot) in from.iter().zip(slots) {
            let mut view = View::new(
                format!("{name}.{}", side.name()),
                sheet,
                projects,
                side,
                scale,
                at,
            );
            view.group = Some((id, slot));
            self.drawing.views.push(ViewEntry {
                view,
                geometry: None,
            });
            items.push(ViewId(self.drawing.views.len() - 1));
        }
        self.drawing.groups.push(ViewGroup {
            name,
            sheet,
            projects,
            scale,
            at,
            items,
        });
        Ok(id)
    }

    /// A section cut from `base` on a plane (a point of it and its normal,
    /// once it is known), seen from `side` of the base view: the side must
    /// look along the plane's normal (a section is seen square on), and the
    /// normal is then taken pointing at the viewer. The section is a view of
    /// the base's solid on its sheet, with the `sections-of` edge to the base.
    pub fn add_section_view(
        &mut self,
        name: impl Into<String>,
        base: ViewId,
        plane: Option<(Vec3, Vec3)>,
        side: SectionSide,
        scale: f64,
        at: [f64; 2],
    ) -> Result<ViewId, BoardError> {
        let b = self.view(base).ok_or(BoardError::NoSuchView(base))?.clone();
        let (direction, x_direction) = side.frame(&b);
        if let Some((_, normal)) = plane {
            let along = crate::topology::dot(normal, direction);
            let length = crate::topology::dot(normal, normal).sqrt();
            if ((along.abs() / length) - 1.0).abs() > crate::topology::TOL {
                return Err(BoardError::SectionNotSquare { normal, direction });
            }
        }
        let mut view = View::new(name, b.sheet, b.projects, b.projection, scale, at);
        view.section = Some(Section {
            base,
            origin: plane.map(|(o, _)| o),
            normal: direction,
            side,
            x_direction,
        });
        self.drawing.views.push(ViewEntry {
            view,
            geometry: None,
        });
        Ok(ViewId(self.drawing.views.len() - 1))
    }

    pub fn view_groups(&self) -> Vec<GroupId> {
        (0..self.drawing.groups.len()).map(GroupId).collect()
    }

    pub fn view_group(&self, id: GroupId) -> Option<&ViewGroup> {
        self.drawing.groups.get(id.0)
    }

    /// The item of a group that draws one side, if the group has it.
    pub fn group_item(&self, id: GroupId, side: Projection) -> Option<ViewId> {
        self.view_group(id)?
            .items
            .iter()
            .copied()
            .find(|v| self.view(*v).is_some_and(|v| v.projection == side))
    }

    pub fn views(&self) -> Vec<ViewId> {
        (0..self.drawing.views.len()).map(ViewId).collect()
    }

    pub fn view(&self, id: ViewId) -> Option<&View> {
        self.drawing.views.get(id.0).map(|e| &e.view)
    }

    /// What the kernel reported of a view once it computed it.
    pub fn record_view_geometry(
        &mut self,
        id: ViewId,
        geometry: ViewGeometry,
    ) -> Result<(), BoardError> {
        let entry = self
            .drawing
            .views
            .get_mut(id.0)
            .ok_or(BoardError::NoSuchView(id))?;
        entry.geometry = Some(geometry);
        Ok(())
    }

    /// A dimension that `annotates` a view, drawn on what a reference names.
    pub fn add_dimension(
        &mut self,
        name: impl Into<String>,
        view: ViewId,
        measure: impl Into<Measure>,
        offset: Option<(f64, f64)>,
        reference: RefId,
    ) -> Result<DimensionId, BoardError> {
        let Measure { kind, side } = measure.into();
        if self.drawing.views.get(view.0).is_none() {
            return Err(BoardError::NoSuchView(view));
        }
        self.ref_at(reference)
            .ok_or(BoardError::UnknownReference(reference))?;
        self.drawing.dimensions.push(DimensionEntry {
            dimension: Dimension {
                name: name.into(),
                view,
                kind,
                side,
                offset,
                reference,
            },
            in_view: None,
            measured: None,
            stub: None,
        });
        Ok(DimensionId(self.drawing.dimensions.len() - 1))
    }

    pub fn dimensions(&self) -> Vec<DimensionId> {
        (0..self.drawing.dimensions.len())
            .map(DimensionId)
            .collect()
    }

    pub fn dimension(&self, id: DimensionId) -> Option<&Dimension> {
        self.drawing.dimensions.get(id.0).map(|e| &e.dimension)
    }

    /// Record what a dimension's reference resolved to in its view: the second
    /// resolution step, view-side. Resolving again forgets a value read back.
    pub fn record_dimension_resolution(
        &mut self,
        id: DimensionId,
        resolution: Resolution<InView>,
    ) -> Result<(), BoardError> {
        let entry = self
            .drawing
            .dimensions
            .get_mut(id.0)
            .ok_or(BoardError::NoSuchDimension(id))?;
        if entry.in_view.as_ref() != Some(&resolution) {
            entry.measured = None;
        }
        entry.in_view = Some(resolution);
        Ok(())
    }

    /// Where a dimension that waits on a value is drawn: two points of its
    /// view. Each is matched to the view's vertices the kernel drew there (the
    /// view's recorded geometry), by coincidence within the view's tolerance;
    /// until each matches exactly one, the stub has no references and is not
    /// drawn. A dimension not pending has no stub.
    pub fn record_dimension_stub(
        &mut self,
        id: DimensionId,
        at: [[f64; 2]; 2],
    ) -> Result<(), BoardError> {
        let entry = self
            .drawing
            .dimensions
            .get(id.0)
            .ok_or(BoardError::NoSuchDimension(id))?;
        if !matches!(entry.in_view, Some(Resolution::Pending(_))) {
            return Err(BoardError::DimensionNotPending(id));
        }
        let view = entry.dimension.view;
        let tol = self
            .view(view)
            .map_or(crate::topology::TOL, |v| crate::topology::TOL / v.scale);
        let refs: Vec<crate::topology::ElementName> = match self
            .drawing
            .views
            .get(view.0)
            .and_then(|v| v.geometry.as_ref())
        {
            Some(g) => {
                at.iter()
                    .map(|p| {
                        let mut there = g.vertices.iter().filter(|v| {
                            (v.at[0] - p[0]).abs() <= tol && (v.at[1] - p[1]).abs() <= tol
                        });
                        match (there.next(), there.next()) {
                            (Some(v), None) => Some(v.name.clone()),
                            (Some(_), Some(_)) | (None, _) => None,
                        }
                    })
                    .collect::<Option<Vec<_>>>()
                    .unwrap_or_default()
            }
            None => Vec::new(),
        };
        if let Some(entry) = self.drawing.dimensions.get_mut(id.0) {
            entry.stub = Some(Stub {
                at,
                view_refs: refs,
            });
        }
        Ok(())
    }

    pub fn dimension_stub(&self, id: DimensionId) -> Option<&Stub> {
        self.drawing.dimensions.get(id.0)?.stub.as_ref()
    }

    pub fn dimension_resolution(&self, id: DimensionId) -> Option<&Resolution<InView>> {
        self.drawing.dimensions.get(id.0)?.in_view.as_ref()
    }

    /// Record the value the kernel shows for a dimension. The board accepts it
    /// only if it is the board's own number for the dimension, within OCCT's
    /// tolerance (Law 6, prediction against fact): a dimension not resolved in
    /// its view has no number to be read against.
    pub fn record_dimension_value(
        &mut self,
        id: DimensionId,
        measured: f64,
    ) -> Result<(), BoardError> {
        let entry = self
            .drawing
            .dimensions
            .get_mut(id.0)
            .ok_or(BoardError::NoSuchDimension(id))?;
        let Some(Resolution::Resolved(in_view)) = &entry.in_view else {
            return Err(BoardError::DimensionNotResolved(id));
        };
        if (in_view.value - measured).abs() > crate::topology::TOL {
            return Err(BoardError::DimensionMismatch {
                dimension: id,
                predicted: in_view.value,
                measured,
            });
        }
        entry.measured = Some(measured);
        Ok(())
    }

    /// A sheet to be written out as `format` to `path`, relative to the
    /// build's output directory.
    /// A sheet or a solid to be written out: a sheet as DXF, SVG or PDF, a
    /// solid as STEP, STL or the kernel's document.
    pub fn add_export(
        &mut self,
        of: Exported,
        format: ExportFormat,
        path: impl Into<String>,
    ) -> Result<(), BoardError> {
        match of {
            Exported::Sheet(sheet) => {
                if self.drawing.sheets.get(sheet.0).is_none() {
                    return Err(BoardError::NoSuchSheet(sheet));
                }
            }
            Exported::Solid(node) => {
                self.feature_kind(node)?;
            }
        }
        if format.of_a_solid() != matches!(of, Exported::Solid(_)) {
            return Err(BoardError::ExportFormat { of, format });
        }
        self.drawing.exports.push(Export {
            of,
            format,
            path: path.into(),
        });
        Ok(())
    }

    /// The sheets and solids to be written out, in the order asked.
    pub fn exports(&self) -> &[Export] {
        &self.drawing.exports
    }

    /// The value the kernel showed, once it was read back and agreed.
    pub fn dimension_value(&self, id: DimensionId) -> Option<f64> {
        self.drawing.dimensions.get(id.0)?.measured
    }

    /// Put a part on the board: one made in a file of its own, with its
    /// recorded facts once its build has given them, or a `tbd` placeholder.
    pub fn add_part(&mut self, part: Part) -> PartId {
        self.parts.push(part);
        PartId(self.parts.len() - 1)
    }

    pub fn part(&self, id: PartId) -> Option<&Part> {
        self.parts.get(id.0)
    }

    /// The parts, in the order put on the board.
    pub fn parts(&self) -> Vec<PartId> {
        (0..self.parts.len()).map(PartId).collect()
    }

    /// Put an instance of a part on the board, where the part's own frame is.
    pub fn add_instance(
        &mut self,
        name: impl Into<String>,
        part: PartId,
    ) -> Result<InstanceId, BoardError> {
        self.parts
            .get(part.0)
            .ok_or(BoardError::UnknownPart(part))?;
        self.instances.push(Instance {
            name: name.into(),
            part,
            placement: Placement::default(),
        });
        Ok(InstanceId(self.instances.len() - 1))
    }

    /// Set where an instance is (`place`).
    pub fn place_instance(&mut self, id: InstanceId, at: Placement) -> Result<(), BoardError> {
        let i = self
            .instances
            .get_mut(id.0)
            .ok_or(BoardError::UnknownInstance(id))?;
        i.placement = at;
        Ok(())
    }

    pub fn instance(&self, id: InstanceId) -> Option<&Instance> {
        self.instances.get(id.0)
    }

    /// The instances, in the order put on the board.
    pub fn instances(&self) -> Vec<InstanceId> {
        (0..self.instances.len()).map(InstanceId).collect()
    }

    /// The assembly's DoF ledger (V&S periodic table, the assembly tier): six
    /// for each instance, a rigid part, less what each mate removes by the
    /// mate table; nothing is grounded and no mate is made yet (T3.2), so
    /// every instance is free.
    pub fn assembly_dof(&self) -> AssemblyDof {
        let instances = u32::try_from(self.instances.len()).unwrap_or(u32::MAX);
        AssemblyDof::new(0).parts(instances)
    }

    /// What the board predicts of an instance: the box its part fills,
    /// placed, and a made part's volume; `None` where its part has no facts
    /// yet, or is a tbd part with no envelope.
    pub fn predict_instance(&self, id: InstanceId) -> Option<Prediction> {
        let i = self.instances.get(id.0)?;
        let (envelope, volume) = match &self.parts.get(i.part.0)?.source {
            PartSource::Made { facts, .. } => {
                let f = facts.as_ref()?;
                (f.envelope, Some(f.volume))
            }
            PartSource::Tbd { envelope } => ((*envelope)?.bbox(), None),
        };
        Some(Prediction {
            bbox: placed(envelope, &i.placement),
            exact: i.placement.quarter_turn(),
            volume,
        })
    }

    pub(crate) fn part_name(&self, id: PartId) -> Option<&str> {
        self.parts.get(id.0).map(|p| p.name.as_str())
    }

    /// The query a placeholder part stands for; a made part stands for none.
    pub(crate) fn part_query(&self, id: PartId) -> Option<Query> {
        let name = self.part_name(id)?;
        if !self.parts.get(id.0)?.is_tbd() {
            return None;
        }
        Some(Query {
            node: name.to_owned(),
            missing: format!("the part itself: `{name}` is tbd"),
            kind: "part",
        })
    }

    /// Declare a datum at `at`, made from the face `from` if it was made from one.
    pub fn add_datum(
        &mut self,
        name: impl Into<String>,
        kind: DatumKind,
        at: Cursor,
        from: Option<RefId>,
    ) -> Result<DatumId, BoardError> {
        if let Some(r) = from {
            self.ref_expr(r).ok_or(BoardError::UnknownReference(r))?;
        }
        self.datums.push(DatumEntry {
            name: name.into(),
            kind,
            at,
            from,
            geometry: None,
        });
        Ok(DatumId(self.datums.len() - 1))
    }

    /// Record where a datum lies, once what it was made from has resolved. A
    /// datum resolved to one place is never put in another (Law 10).
    pub fn record_datum(
        &mut self,
        id: DatumId,
        geometry: Resolution<Frame>,
    ) -> Result<(), BoardError> {
        let entry = self
            .datums
            .get_mut(id.0)
            .ok_or(BoardError::UnknownDatum(id))?;
        if let Some(Resolution::Resolved(was)) = &entry.geometry
            && geometry != Resolution::Resolved(*was)
        {
            return Err(BoardError::DatumMoved(id));
        }
        entry.geometry = Some(geometry);
        Ok(())
    }

    pub fn datums(&self) -> Vec<DatumId> {
        (0..self.datums.len()).map(DatumId).collect()
    }

    pub fn datum_name(&self, id: DatumId) -> Option<&str> {
        self.datums.get(id.0).map(|d| d.name.as_str())
    }

    /// The face a datum was made from, if any.
    pub fn datum_from(&self, id: DatumId) -> Option<RefId> {
        self.datums.get(id.0).and_then(|d| d.from)
    }

    /// Where a datum lies, once it is resolved.
    pub fn datum_geometry(&self, id: DatumId) -> Option<&Resolution<Frame>> {
        self.datums.get(id.0).and_then(|d| d.geometry.as_ref())
    }

    /// The frame of a datum that resolved to one place.
    pub fn datum_frame(&self, id: DatumId) -> Option<Frame> {
        match self.datum_geometry(id)? {
            Resolution::Resolved(f) => Some(*f),
            Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => None,
        }
    }

    /// Why a word may not use a datum: the face it was made from is Ambiguous or Lost.
    pub fn datum_refusal(&self, id: DatumId) -> Option<Why> {
        self.datum_from(id).and_then(|r| self.ref_refusal(r))
    }

    /// The sketch a feature takes as its profile.
    pub(crate) fn profile_sketch(&self, feature: NodeId) -> Option<NodeId> {
        self.edges
            .iter()
            .find(|e| e.kind == EdgeKind::ProfileOf && e.to == feature)
            .map(|e| e.from)
    }

    /// The cut a feature is, or a pattern repeats (through patterns of
    /// patterns); none for anything else.
    pub(crate) fn cut_root(&self, feature: NodeId) -> Option<NodeId> {
        let kind = self.feature_kind(feature).ok()?;
        if kind == FeatureKind::Pattern {
            self.cut_root(self.pattern(feature)?.source)
        } else {
            cuts(kind).then_some(feature)
        }
    }

    pub(crate) fn pattern(&self, feature: NodeId) -> Option<Pattern> {
        self.patterns
            .iter()
            .find(|(f, _)| *f == feature)
            .map(|(_, p)| *p)
    }

    pub(crate) fn feature_edges(&self, feature: NodeId) -> Option<RefId> {
        self.feature_edges
            .iter()
            .find(|(f, _)| *f == feature)
            .map(|(_, r)| *r)
    }

    pub(crate) fn ref_expr(&self, id: RefId) -> Option<RefExpr> {
        self.selectors.get(id.0).map(|r| r.expr)
    }

    pub fn ref_at(&self, id: RefId) -> Option<Cursor> {
        self.selectors.get(id.0).map(|r| r.at)
    }

    pub fn ref_resolution(&self, id: RefId) -> Option<&Resolution<ElementSet>> {
        self.selectors.get(id.0)?.resolution.as_ref()
    }

    /// Every reference made, in the order made.
    pub fn refs(&self) -> Vec<RefId> {
        (0..self.selectors.len()).map(RefId).collect()
    }

    /// Record what an oracle's shapes resolved a reference to. A reference
    /// resolved once is not bound again to a different set: that is a
    /// `SilentRebind`, an error. Resolving again to the same thing is accepted.
    pub fn record_resolution(
        &mut self,
        id: RefId,
        resolution: Resolution<ElementSet>,
    ) -> Result<(), BoardError> {
        let entry = self
            .selectors
            .get_mut(id.0)
            .ok_or(BoardError::UnknownReference(id))?;
        if let Some(Resolution::Resolved(was)) = &entry.resolution
            && resolution != Resolution::Resolved(was.clone())
        {
            return Err(BoardError::SilentRebind(id));
        }
        entry.resolution = Some(resolution);
        Ok(())
    }

    /// Why a word may not consume this reference, if it may not: it resolved
    /// to several candidates, or to none. An unresolved reference (no oracle
    /// yet) is not refused; it is symbolic. Nor is a pending one: it is an
    /// open question (Law 12), and what consumes it is pending too.
    pub fn ref_refusal(&self, id: RefId) -> Option<Why> {
        match self.ref_resolution(id)? {
            Resolution::Resolved(_) | Resolution::Pending(_) => None,
            Resolution::Ambiguous(_) => Some(Why::ReferenceAmbiguous(id)),
            Resolution::Lost(reason) => Some(Why::ReferenceLost(id, *reason)),
        }
    }

    /// The reference as it reads in source, postfix: `block sides-of edges-of vertical`.
    pub fn describe_ref(&self, id: RefId) -> String {
        let name = |n: NodeId| self.label(n).unwrap_or("?").to_owned();
        match self.ref_expr(id) {
            None => "?".to_owned(),
            Some(RefExpr::TopOf(f)) => format!("{} top-of", name(f)),
            Some(RefExpr::BottomOf(f)) => format!("{} bottom-of", name(f)),
            Some(RefExpr::SidesOf(f)) => format!("{} sides-of", name(f)),
            Some(RefExpr::Around(f)) => format!("{} around", name(f)),
            Some(RefExpr::WallsOf(f)) => format!("{} walls-of", name(f)),
            Some(RefExpr::Facing(f, side)) => format!("{} {}", name(f), side.word()),
            Some(RefExpr::EdgesOf(r)) => format!("{} edges-of", self.describe_ref(r)),
            Some(RefExpr::Tbd(p)) => format!("{} (tbd)", self.part_name(p).unwrap_or("?")),
            Some(RefExpr::Filter(r, o)) => format!(
                "{} {}",
                self.describe_ref(r),
                match o {
                    Orientation::Vertical => "vertical",
                    Orientation::Horizontal => "horizontal",
                }
            ),
        }
    }

    /// Where a reference is resolved: where it was made; but made past a
    /// value not yet given, where the determined feature it asks of was made
    /// (ruling 2 on cad-ref-006). A reference into a node that waits stays
    /// where it was made, and resolving it there is Pending.
    pub fn resolves_at(&self, id: RefId) -> Option<Cursor> {
        let at = self.ref_at(id)?;
        let past = self.first_blocked().is_some_and(|b| b.0 < at.0);
        match self.ref_producer(id) {
            Some(f) if past && self.blocked_by(f).is_none() => Some(Cursor(f.0 + 1)),
            Some(_) | None => Some(at),
        }
    }

    /// The feature a reference was ultimately made from.
    pub(crate) fn ref_producer(&self, id: RefId) -> Option<NodeId> {
        match self.ref_expr(id)? {
            RefExpr::TopOf(f)
            | RefExpr::BottomOf(f)
            | RefExpr::SidesOf(f)
            | RefExpr::Facing(f, _)
            | RefExpr::WallsOf(f)
            | RefExpr::Around(f) => Some(f),
            RefExpr::EdgesOf(r) | RefExpr::Filter(r, _) => self.ref_producer(r),
            RefExpr::Tbd(_) => None,
        }
    }

    /// What became of a reference, in words: `resolved to Face6`, `ambiguous: Face6 or Face7`,
    /// `lost: its producer `bore` is gone or suppressed`; `not resolved yet` before an oracle spoke.
    pub fn describe_resolution(&self, id: RefId) -> String {
        self.describe(id, self.ref_resolution(id))
    }

    fn describe(&self, id: RefId, resolution: Option<&Resolution<ElementSet>>) -> String {
        let list = |s: &ElementSet| {
            s.names
                .iter()
                .map(|n| n.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        };
        match resolution {
            None => "not resolved yet".to_owned(),
            Some(Resolution::Pending(q)) => format!("pending: {} (`{}`)", q.missing, q.node),
            Some(Resolution::Resolved(s)) => format!("resolved to {}", list(s)),
            Some(Resolution::Ambiguous(c)) => format!(
                "ambiguous: {}",
                c.as_slice()
                    .iter()
                    .map(|s| format!("{{{}}}", list(s)))
                    .collect::<Vec<_>>()
                    .join(" or ")
            ),
            Some(Resolution::Lost(reason)) => {
                let producer = self
                    .ref_producer(id)
                    .and_then(|p| self.label(p))
                    .unwrap_or("?");
                match reason {
                    LostReason::NoMatch => {
                        format!("lost: nothing in the shape matches (made from `{producer}`)")
                    }
                    LostReason::ProducerGone => {
                        format!(
                            "lost: its producer `{producer}` is gone, suppressed or has no shape"
                        )
                    }
                    LostReason::KindChanged => format!(
                        "lost: what it names is no longer the same kind (made from `{producer}`)"
                    ),
                    LostReason::InputNotResolved => {
                        "lost: a reference it is built from did not resolve".to_owned()
                    }
                }
            }
        }
    }

    /// Record the solver's DoF for a sketch, against the ledger's count.
    /// Solver greater than ledger is accepted and surfaces as
    /// [`SketchState::RedundantOrDegenerate`]; solver less than ledger is refused.
    pub fn record_solve(&mut self, id: NodeId, solver_dof: i64) -> Result<(), BoardError> {
        let node = self
            .history
            .get_mut(id.0)
            .ok_or(BoardError::UnknownNode(id))?;
        match &mut node.payload {
            Payload::Sketch {
                dof, solver_dof: s, ..
            } => {
                let ledger = dof.remaining();
                if solver_dof < ledger {
                    return Err(BoardError::SolverBelowLedger {
                        node: id,
                        ledger,
                        solver: solver_dof,
                    });
                }
                *s = Some(solver_dof);
                Ok(())
            }
            Payload::Feature { .. } => Err(BoardError::NotASketch(id)),
        }
    }

    /// The facts a feature starts from: those of the tip before it, or nothing.
    fn facts_before(&self, id: NodeId) -> Result<Facts, Gap> {
        let at = Cursor(id.0);
        match self.tip(at) {
            None => Ok(Facts {
                solids: 0,
                euler: Euler {
                    vertices: 0,
                    edges: 0,
                    faces: 0,
                    loops: 0,
                    shells: 0,
                    genus: 0,
                },
            }),
            Some(tip) => match self.feature_state(tip, at) {
                Some(FeatureState::Built(facts)) => Ok(*facts),
                Some(FeatureState::Unpredicted(gap)) => Err(*gap),
                Some(
                    FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed,
                )
                | None => Err(Gap::BaseNotBuilt),
            },
        }
    }

    /// The profiles of the sketch feeding a feature, each with the profile it is a hole in.
    fn profiles(&self, id: NodeId) -> Vec<(ProfileShape, Option<usize>)> {
        self.edges
            .iter()
            .filter(|e| e.kind == EdgeKind::ProfileOf && e.to == id)
            .find_map(|e| match &self.history.get(e.from.0)?.payload {
                Payload::Sketch { profiles, .. } => Some(profiles.clone()),
                Payload::Feature { .. } => None,
            })
            .unwrap_or_default()
    }

    /// A feature's postcondition: `facts_before + delta`, or the gap that
    /// stops it being predicted. Pad, pocket and hole are modelled; the rest
    /// of the feature set is a gap until its delta is derived.
    pub fn postcondition(&self, id: NodeId) -> Result<Facts, Gap> {
        let kind = self.feature_kind(id).map_err(|_| Gap::NotModelled)?;
        let op = match kind {
            FeatureKind::Pad => Operation::Additive,
            FeatureKind::Pocket | FeatureKind::Hole => match self.cut(id) {
                Cut::Through => Operation::SubtractiveThrough,
                Cut::Blind => Operation::SubtractiveBlind,
                Cut::Unknown => return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase)),
            },
            FeatureKind::Pattern => return self.pattern_op(id),
            FeatureKind::Revolve | FeatureKind::Loft | FeatureKind::Sweep | FeatureKind::Mirror => {
                return Err(Gap::NotModelled);
            }
            FeatureKind::Fillet | FeatureKind::Chamfer => return self.local_op(id),
        };
        let profiles = self.profiles(id);
        if profiles.is_empty() {
            return Err(Gap::NoProfile);
        }
        // the sketch is a set of outlines, each with its holes; the word composes
        // the delta of each group, and a group the board cannot derive is a gap
        let mut steps = Vec::new();
        let mut outlines = 0;
        for (i, (shape, parent)) in profiles.iter().enumerate() {
            if parent.is_some() {
                continue;
            }
            outlines += 1;
            let shape = *shape;
            let holes = profiles.iter().filter(|(_, p)| *p == Some(i));
            steps.push(Step::Sweep { shape, op });
            steps.push(Step::Boolean { shape, op });
            match op {
                // the holes of a swept outline are through holes in the solid it makes
                Operation::Additive => {
                    steps.extend(holes.map(|(h, _)| Step::InteriorThrough { shape: *h }));
                }
                // a blind cut round a hole leaves an island standing: its walls,
                // its top, and a loop on the floor (a groove, one solid)
                Operation::SubtractiveBlind => {
                    steps.extend(holes.map(|(h, _)| Step::Island { shape: *h }));
                }
                // through, the island would fall out: a second solid, refused at check
                Operation::SubtractiveThrough => {
                    if holes.count() > 0 {
                        return Err(Gap::ManyProfiles);
                    }
                }
            }
        }
        // disjoint outlines swept onto nothing are more than one solid
        if op == Operation::Additive && outlines > 1 {
            return Err(Gap::ManyProfiles);
        }
        let before = self.facts_before(id)?;
        // a cut that meets an earlier one is not the sum of the two
        if op != Operation::Additive && self.crossing(id).is_some() {
            return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
        }
        postcondition(before, &steps)
    }

    /// A pattern: `instances − 1` more copies of what its source added, each
    /// the source's delta (Transform; verified against the kernel,
    /// `cad-freecad/tests/rehearsal.rs`). The copies must be disjoint, and the
    /// source must be the tip, or the copies may meet other features: then the
    /// kernel is asked.
    fn pattern_op(&self, id: NodeId) -> Result<Facts, Gap> {
        let p = self.pattern(id).ok_or(Gap::NotModelled)?;
        if !p.disjoint || self.tip(Cursor(id.0)) != Some(p.source) {
            return Err(Gap::NeedsRehearsal(Reaction::Transform));
        }
        let source = self.added_by(p.source, Cursor(id.0))?;
        let before = self.facts_before(id)?;
        if self.crossing(id).is_some() {
            return Err(Gap::NeedsRehearsal(Reaction::Transform));
        }
        postcondition(
            before,
            &[Step::Transform {
                source,
                instances: p.instances,
            }],
        )
    }

    /// Everything a feature added to the facts, as one delta: from the facts
    /// before the feature it repeats (through any patterns of patterns) to its own.
    fn added_by(&self, feature: NodeId, at: Cursor) -> Result<Delta, Gap> {
        let mut root = feature;
        while let Some(p) = self.pattern(root) {
            root = p.source;
        }
        let built = |id: NodeId| match self.feature_state(id, at) {
            Some(FeatureState::Built(f)) => Ok(*f),
            Some(FeatureState::Unpredicted(gap)) => Err(*gap),
            Some(FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed)
            | None => Err(Gap::BaseNotBuilt),
        };
        let before = match self.tip(Cursor(root.0)) {
            None => Facts {
                solids: 0,
                euler: Euler {
                    vertices: 0,
                    edges: 0,
                    faces: 0,
                    loops: 0,
                    shells: 0,
                    genus: 0,
                },
            },
            Some(base) => built(base)?,
        };
        Ok(Delta::between(before, built(feature)?))
    }

    /// A fillet or chamfer: `n` isolated line edges change the counts by `n`
    /// local operations (verified, `cad-freecad/tests/rehearsal.rs`). Anything
    /// else (a circle, edges that meet at a vertex) is the kernel's to say.
    fn local_op(&self, id: NodeId) -> Result<Facts, Gap> {
        let reference = self.feature_edges(id).ok_or(Gap::NotModelled)?;
        let set = match self.ref_resolution(reference) {
            Some(Resolution::Resolved(set)) => set,
            Some(Resolution::Pending(_)) => return Err(Gap::NeedsValue),
            Some(Resolution::Ambiguous(_) | Resolution::Lost(_)) | None => {
                return Err(Gap::NeedsReference);
            }
        };
        let lines: Vec<(crate::topology::Vec3, crate::topology::Vec3)> = set
            .edges
            .iter()
            .filter_map(|e| match e.curve {
                Curve::Line { from, to } => Some((from, to)),
                Curve::Circle { .. } | Curve::Other => None,
            })
            .collect();
        let meet = |a: &(crate::topology::Vec3, crate::topology::Vec3),
                    b: &(crate::topology::Vec3, crate::topology::Vec3)| {
            near3(a.0, b.0) || near3(a.0, b.1) || near3(a.1, b.0) || near3(a.1, b.1)
        };
        let isolated = lines.len() == set.edges.len()
            && lines
                .iter()
                .enumerate()
                .all(|(i, a)| lines.iter().skip(i + 1).all(|b| !meet(a, b)));
        if !isolated || lines.is_empty() {
            return Err(Gap::NeedsRehearsal(Reaction::LocalOperation));
        }
        let edges = u32::try_from(lines.len()).map_err(|_| Gap::Underflow)?;
        postcondition(self.facts_before(id)?, &[Step::LocalOp { edges }])
    }

    /// Record the kernel's verdict on a feature. Built facts must balance
    /// (Law 9) and match the prediction where there is one (Law 6).
    pub fn record_build(&mut self, id: NodeId, state: FeatureState) -> Result<Checked, BoardError> {
        self.feature_kind(id)?;
        let checked = match &state {
            FeatureState::Built(facts) => {
                let ledger = facts.euler.check();
                if ledger != Ledger::Balanced {
                    return Err(BoardError::EulerLedger { node: id, ledger });
                }
                match self.postcondition(id) {
                    Ok(predicted) if predicted == *facts => Checked::Predicted,
                    Ok(predicted) => {
                        return Err(BoardError::EulerMismatch {
                            node: id,
                            predicted,
                            reported: *facts,
                        });
                    }
                    Err(Gap::BaseNotBuilt) => return Err(BoardError::BaseNotBuilt(id)),
                    Err(gap) => Checked::Unpredicted(gap),
                }
            }
            FeatureState::Unpredicted(gap) => Checked::Unpredicted(*gap),
            FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed => {
                Checked::NoFacts
            }
        };
        let node = self
            .history
            .get_mut(id.0)
            .ok_or(BoardError::UnknownNode(id))?;
        match &mut node.payload {
            Payload::Feature { state: s, .. } => {
                *s = state;
                Ok(checked)
            }
            Payload::Sketch { .. } => Err(BoardError::NotAFeature(id)),
        }
    }

    fn node(&self, id: NodeId) -> Result<&Node, BoardError> {
        self.history.get(id.0).ok_or(BoardError::UnknownNode(id))
    }

    fn feature_kind(&self, id: NodeId) -> Result<FeatureKind, BoardError> {
        match &self.node(id)?.payload {
            Payload::Feature { kind, .. } => Ok(*kind),
            Payload::Sketch { .. } => Err(BoardError::NotAFeature(id)),
        }
    }

    pub fn find(&self, name: &str) -> Option<NodeId> {
        self.history.iter().position(|n| n.name == name).map(NodeId)
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub(crate) fn node_named(&self, name: &str) -> Result<NodeId, BoardError> {
        self.find(name)
            .ok_or_else(|| BoardError::NoSuchName(name.to_owned()))
    }

    /// A sketch's DoF ledger as counted from its geometry and constraints.
    pub fn sketch_dof(&self, id: NodeId) -> Option<SketchDof> {
        match &self.history.get(id.0)?.payload {
            Payload::Sketch { dof, .. } => Some(*dof),
            Payload::Feature { .. } => None,
        }
    }

    /// The label of a node.
    pub fn label(&self, id: NodeId) -> Option<&str> {
        self.history.get(id.0).map(|n| n.name.as_str())
    }

    /// Node names in history order.
    pub fn names(&self) -> Vec<&str> {
        self.history.iter().map(|n| n.name.as_str()).collect()
    }

    pub fn start(&self) -> Cursor {
        Cursor(0)
    }

    pub fn cursor_after(&self, name: &str) -> Option<Cursor> {
        self.find(name).map(|id| Cursor(id.0 + 1))
    }

    /// Every cursor from the start to the end of the history.
    pub fn cursors(&self) -> impl Iterator<Item = Cursor> {
        (0..=self.history.len()).map(Cursor)
    }

    fn visible(&self, id: NodeId, at: Cursor) -> bool {
        id.0 < at.0
    }

    /// A sketch's state at the cursor; `None` if it is not a sketch or not yet in the history.
    pub fn sketch_state(&self, id: NodeId, at: Cursor) -> Option<SketchState> {
        if !self.visible(id, at) {
            return None;
        }
        match &self.history.get(id.0)?.payload {
            Payload::Sketch {
                dof, solver_dof, ..
            } => {
                let consumed = self.edges.iter().any(|e| {
                    e.kind == EdgeKind::ProfileOf && e.from == id && self.visible(e.to, at)
                });
                Some(match (consumed, solver_dof) {
                    (true, _) => SketchState::Consumed,
                    (false, None) => SketchState::Declared,
                    (false, Some(n)) if *n > dof.remaining() => {
                        SketchState::RedundantOrDegenerate {
                            ledger: dof.remaining(),
                            solver: *n,
                        }
                    }
                    (false, Some(0)) => SketchState::FullyConstrained,
                    (false, Some(n)) => SketchState::Solved { dof: *n },
                })
            }
            Payload::Feature { .. } => None,
        }
    }

    pub fn feature_state(&self, id: NodeId, at: Cursor) -> Option<&FeatureState> {
        if !self.visible(id, at) {
            return None;
        }
        match &self.history.get(id.0)?.payload {
            Payload::Feature { state, .. } => Some(state),
            Payload::Sketch { .. } => None,
        }
    }

    /// The tip at the cursor: the last feature that is not suppressed.
    pub fn tip(&self, at: Cursor) -> Option<NodeId> {
        (0..at.0.min(self.history.len()))
            .rev()
            .map(NodeId)
            .find(|id| match self.feature_state(*id, at) {
                Some(FeatureState::Suppressed) | None => false,
                Some(
                    FeatureState::Declared
                    | FeatureState::Built(_)
                    | FeatureState::Unpredicted(_)
                    | FeatureState::Failed(_),
                ) => true,
            })
    }

    /// The single solid at the cursor, with the tip that produced it.
    pub(crate) fn solid(&self, at: Cursor) -> Option<(NodeId, Facts)> {
        let tip = self.tip(at)?;
        match self.feature_state(tip, at)? {
            FeatureState::Built(facts) if facts.solids == 1 => Some((tip, *facts)),
            FeatureState::Built(_)
            | FeatureState::Declared
            | FeatureState::Unpredicted(_)
            | FeatureState::Failed(_)
            | FeatureState::Suppressed => None,
        }
    }

    /// The solid a word acts on at the cursor: the predicted one, or one whose
    /// counts wait on a value not given (Law 12), which a word may still act on
    /// and is then an open question too.
    fn acted_on(&self, at: Cursor) -> Option<NodeId> {
        self.solid(at).map(|(tip, _)| tip).or_else(|| {
            (self.base_gap(at) == Some(Gap::NeedsValue))
                .then(|| self.tip(at))
                .flatten()
        })
    }

    /// The gap that leaves the tip without a predicted solid, if that is why.
    fn base_gap(&self, at: Cursor) -> Option<Gap> {
        let tip = self.tip(at)?;
        match self.feature_state(tip, at)? {
            FeatureState::Unpredicted(gap) => Some(*gap),
            FeatureState::Built(_)
            | FeatureState::Declared
            | FeatureState::Failed(_)
            | FeatureState::Suppressed => None,
        }
    }

    /// Why there is no solid at the cursor: the gap if the base is unpredicted, else none built.
    fn no_solid(&self, at: Cursor) -> Why {
        self.base_gap(at).map_or(Why::NoSolid, Why::Unpredicted)
    }

    /// The latest fully constrained sketch not yet consumed at the cursor.
    fn free_profile(&self, at: Cursor) -> Option<NodeId> {
        (0..at.0.min(self.history.len()))
            .rev()
            .map(NodeId)
            .find(|id| self.sketch_state(*id, at) == Some(SketchState::FullyConstrained))
    }

    /// A resolved edge reference whose producer exists at the cursor.
    fn edge_reference(&self, at: Cursor) -> Option<NodeId> {
        // a semantic reference made at this tip that has not been refused
        if let Some(r) = self.selectors.iter().find(|r| {
            r.expr.kind() == TopologyKind::Edge
                && r.at <= at
                && self.tip(r.at) == self.tip(at)
                && !matches!(
                    r.resolution,
                    Some(Resolution::Ambiguous(_) | Resolution::Lost(_))
                )
        }) {
            return self.tip(r.at);
        }
        self.references
            .iter()
            .find(|r| {
                r.kind == TopologyKind::Edge
                    && self.visible(r.producer, at)
                    && match r.resolution {
                        Resolution::Resolved(_) => true,
                        Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => {
                            false
                        }
                    }
            })
            .map(|r| r.producer)
    }

    /// A word's contract evaluated at the cursor.
    pub fn verdict(&self, word: Word, at: Cursor) -> Verdict {
        let legal = |depends_on: Vec<NodeId>| Verdict::Legal { depends_on };
        match word {
            Word::Sketch => legal(vec![]),
            Word::Pad => match self.free_profile(at) {
                Some(p) => legal(vec![p]),
                None => Verdict::Illegal(Why::NoFreeProfile),
            },
            Word::Pocket => match (self.acted_on(at), self.free_profile(at)) {
                (None, _) => Verdict::Illegal(self.no_solid(at)),
                (Some(_), None) => Verdict::Illegal(Why::NoFreeProfile),
                (Some(tip), Some(p)) => legal(vec![tip, p]),
            },
            Word::Pattern => match self.acted_on(at) {
                Some(tip) => match self.feature_kind(tip) {
                    Ok(FeatureKind::Pocket | FeatureKind::Hole | FeatureKind::Pattern) => {
                        legal(vec![tip])
                    }
                    Ok(_) | Err(_) => Verdict::Illegal(Why::NothingToRepeat),
                },
                None => Verdict::Illegal(self.no_solid(at)),
            },
            Word::Fillet | Word::Chamfer => match (self.acted_on(at), self.edge_reference(at)) {
                (None, _) => Verdict::Illegal(self.no_solid(at)),
                (Some(_), None) => Verdict::Illegal(Why::NoEdgeReference),
                (Some(tip), Some(r)) => legal(vec![tip, r]),
            },
        }
    }

    /// Every word with its verdict at the cursor.
    pub(crate) fn moves(&self, at: Cursor) -> Vec<(Word, Verdict)> {
        Word::ALL
            .iter()
            .map(|w| (*w, self.verdict(*w, at)))
            .collect()
    }

    /// The lexicon filtered by preconditions at the cursor.
    pub fn legal_moves(&self, at: Cursor) -> Vec<(Word, Vec<NodeId>)> {
        self.moves(at)
            .into_iter()
            .filter_map(|(w, v)| match v {
                Verdict::Legal { depends_on } => Some((w, depends_on)),
                Verdict::Illegal(_) => None,
            })
            .collect()
    }
}
