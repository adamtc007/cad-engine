//! The board: typed nodes carrying state, typed edges carrying meaning, an
//! ordered feature history and a cursor into it (V&S: The board; DAG
//! requirements, rows 1 and 3).
//!
//! State is positional: a node exists at a cursor only if it comes before it
//! in the history, and a sketch is Consumed only once a feature visible at the
//! cursor takes it as a profile. Realised facts are recorded from the oracle
//! and checked against the ledgers before the board accepts them (Law 9).

use crate::assembly::{InstanceId, PartSource, Prediction, placed};
use crate::datum::DatumId;
use crate::delta::{Delta, Gap, Operation, ProfileShape, Step, postcondition};
use crate::drawing::{
    DimensionFact, DimensionId, Export, ExportFormat, Exported, GroupId, GroupSlot, Projection,
    Section, SectionSide, SheetId, Stub, View, ViewGeometry, ViewGroup, ViewId,
};
use crate::footprint::Footprint;
use crate::frame::Frame;
use crate::interface::{InterfaceId, Mismatch, Thread};
use crate::kinds::{EdgeKind, FeatureKind, Reaction, SketchGeometryKind, TopologyKind};
use crate::ledger::{AssemblyDof, Euler, Ledger, SketchDof, Unsupported};
use crate::operand::{Cut, Dressed, Meeting, Pattern, SolidOp, TurnAxis};
use crate::reference::{LostReason, Query, Resolution};
use crate::section::{Lathe, OnTurned, Section as HalfSection};
use crate::select::{ElementSet, Orientation, RefExpr, RefId, cuts, sweeps};
use crate::table::{Cad, Fact, HistoryNode, Key, NodeKind, Record, Reference, Table};
use crate::topology::{Curve, TOL, Vec3, near3};
use crate::turned::{about, turned_profile};
use crate::word::{Verdict, Why, Word};
pub(crate) use board_core::api::Cursor;
use board_core::api::{Handle, Holds, Moves, Ops, Order};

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

/// A semantic reference to realised topology ("an edge of the Pad"), with its
/// current resolution.
#[derive(Clone, Debug, PartialEq)]
struct TopologyReference {
    producer: NodeId,
    kind: TopologyKind,
    resolution: Resolution<ElementId>,
}

/// The cursor just before a node: what it was made on.
pub(crate) fn before(id: NodeId) -> Cursor {
    Cursor::new(id.0)
}

/// The cursor just after a node. A node's place is less than the history's
/// length, so one more cannot pass `usize`.
pub(crate) fn after(id: NodeId) -> Cursor {
    Cursor::new(id.0.saturating_add(1))
}

/// A step's state at a cursor (`Order::state_at`): a sketch's or a feature's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeState {
    Sketch(SketchState),
    Feature(FeatureState),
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
    /// `floor-of` asks a blind cut: one through has no floor.
    NoFloor(NodeId),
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
    UnknownMate(crate::mate::MateId),
    UnknownChoice(crate::choice::ChoiceId),
    UnknownBom(crate::bom::BomId),
    /// A choice point is settled by one of its own alternatives.
    NoSuchAlternative {
        choice: crate::choice::ChoiceId,
        alternative: usize,
    },
    /// A mate or a ground the fit check or the ledger refuses.
    Mate(crate::mate::MateRefusal),
    UnknownExport(crate::drawing::ExportId),
    /// A resolution was recorded on a kind of node that does not resolve.
    DoesNotResolve,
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
    UnknownBalloon(crate::balloon::BalloonId),
    UnknownBomTable(crate::balloon::BomTableId),
    UnknownMark(crate::mark::MarkId),
    UnknownExpansion(crate::expansion::ExpansionId),
    UnknownAdopted(crate::adopt::AdoptedId),
    /// The kernel reports a balloon elsewhere than the board placed it: its
    /// tip and bubble placed (none yet), and as reported.
    BalloonMoved {
        balloon: crate::balloon::BalloonId,
        placed: Option<([f64; 2], [f64; 2])>,
        reported: ([f64; 2], [f64; 2]),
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

/// Whether a feature left unpredicted by `gap` is one the rules cannot
/// decide and the kernel settles (Law 14): a boolean with its base or a
/// transform's overlap, edges not yet named, an island that may stand, a
/// kind with no delta yet, or a base that itself waits. A word after it is
/// legal and waits for the kernel (cad-asm-007 ruling 7); the other gaps say
/// what the rules know is wrong with the base, and refuse.
fn undecided(gap: Gap) -> bool {
    match gap {
        Gap::NeedsRehearsal(_)
        | Gap::NeedsReference
        | Gap::ManyProfiles
        | Gap::NotModelled
        | Gap::BaseNotBuilt
        | Gap::Imported => true,
        Gap::DegenerateProfile
        | Gap::NoProfile
        | Gap::NoBaseSolid
        | Gap::ManySolids
        | Gap::NoInstances
        | Gap::Underflow
        | Gap::NeedsValue => false,
    }
}

/// What a fact recorded on a sketch or feature after it was made is
/// (`record_fact`): a profile of a sketch, how far a pocket goes, what a
/// pattern repeats, where a sketch lies, where a cut takes material away, or
/// a value not yet given (Law 12: the node is pending, and what is built on
/// it blocked, until the source gives the value).
#[derive(Clone, Debug, PartialEq)]
pub enum NodeFact {
    /// A profile of a sketch, for Euler prediction: an outline (`hole_in`
    /// `None`), or a hole in the profile at that index (that nesting is the
    /// caller's to have checked).
    Profile {
        shape: ProfileShape,
        hole_in: Option<usize>,
    },
    /// An element of a sketch, in the order made (T4.2): the outline's atom,
    /// and what the faces swept from it are named by.
    Element(crate::element::SketchElement),
    Cut(Cut),
    /// What a fillet's or chamfer's edges are, judged on the kernel's shape
    /// of the solid before it (T5.0).
    Dressed(Dressed),
    /// A pad standing on a face of the one pad before it, its outline
    /// strictly inside that face, apart from every cut and dress-up before
    /// it (REG-A4, T5.0).
    Boss,
    /// A cut or a pad of one circle judged on the kernel's shape of the
    /// solid before it (T5.1, register v0.3 REG-A1/A3 as ruled on
    /// cad-core-008): sketched on a framed plane face, strictly inside it,
    /// a through cut leaving by one plane face and a boss standing out of
    /// it, no other face meeting what it takes away or adds. A dress-up
    /// that changed the face's edges is in the shape it was judged on, so
    /// it is judged apart from the earlier cuts alone.
    Clear,
    Pattern(Pattern),
    /// The axis a revolve or a groove turns about.
    Turn(TurnAxis),
    Frame(Frame),
    Footprint(Footprint),
    Pending(Query),
    /// A pad on nothing: a new body's first solid, its own piece (T4.3).
    Blank,
    /// A boolean's operation, and how its two solids lie.
    Boolean(SolidOp, Meeting),
    /// An import's file, by the content hash of what was read from it: a
    /// changed file is a changed step (T4.3).
    Imported(board_core::api::Hash),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    /// Every node of every layer, the facts recorded on it, its resolution,
    /// and the typed edges between them (AGENTS rule 16).
    pub(crate) table: Table,
    /// T1.1's references to realised elements by index, made by tests only.
    references: Vec<TopologyReference>,
}

/// A part on the board (a made one, or a `tbd` placeholder).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartId(pub(crate) usize);

impl Board {
    pub fn new() -> Self {
        Board::default()
    }

    /// Append a sketch whose geometry and constraints add up to `dof` (a node
    /// of the history, which the board takes as it is: `add` with no check).
    pub fn add_sketch(&mut self, name: impl Into<String>, dof: SketchDof) -> NodeId {
        NodeId(
            self.table
                .add(Record::History(HistoryNode::Sketch {
                    name: name.into(),
                    dof,
                }))
                .index(),
        )
    }

    /// Append a feature of a kind to the history (as `add`, with the
    /// crossings a cut or dress-up has until its footprint says otherwise).
    pub fn add_feature(&mut self, name: impl Into<String>, kind: FeatureKind) -> NodeId {
        let id = NodeId(
            self.table
                .add(Record::History(HistoryNode::Feature {
                    name: name.into(),
                    kind,
                }))
                .index(),
        );
        self.relink_crossings(id);
        id
    }

    /// The facts recorded on a node.
    fn facts(&self, key: Key) -> &[Fact] {
        self.table.get(key).map_or(&[][..], |r| r.facts())
    }

    /// The node an edge of a kind runs to from `from`, the first made.
    fn edge_from(&self, kind: EdgeKind, from: Key) -> Option<Key> {
        self.table
            .edges(kind)
            .find(|e| e.from() == from)
            .map(|e| e.to())
    }

    /// A cut or a dress-up: what has a footprint to cross.
    pub(crate) fn is_cut(&self, node: NodeId) -> bool {
        matches!(
            self.feature_kind(node),
            Ok(FeatureKind::Pocket
                | FeatureKind::Hole
                | FeatureKind::Groove
                | FeatureKind::Pattern
                | FeatureKind::Fillet
                | FeatureKind::Chamfer
                | FeatureKind::Boolean)
        )
    }

    /// The `crosses` edges of a cut or dress-up and of every one after it
    /// (cad-asm-003 ruling 2's footprint crossing, as edges): each earlier
    /// cut whose footprint touches or overlaps its own, or either without
    /// one, so it cannot be ruled out.
    pub(crate) fn relink_crossings(&mut self, from: NodeId) {
        for n in (from.0..self.table.ordered_len()).map(NodeId) {
            let crossed: Vec<Key> = if self.is_cut(n) {
                let own = self.footprint(n);
                (0..n.0)
                    .map(NodeId)
                    .filter(|f| {
                        self.is_cut(*f)
                            && match (own, self.footprint(*f)) {
                                (Some(a), Some(b)) => a.crosses(b),
                                (None, _) | (_, None) => true,
                            }
                    })
                    .map(NodeId::key)
                    .collect()
            } else {
                Vec::new()
            };
            self.table.relink(EdgeKind::Crosses, n.key(), &crossed);
        }
    }

    /// What a node's facts make it depend on, as edges: a pattern
    /// `depends-on` the feature it repeats; a footprint narrows what it, and
    /// what comes after it, crosses.
    pub(crate) fn derive_dependence(&mut self, id: NodeId) {
        if let Some(p) = self.pattern(id) {
            self.table
                .link(EdgeKind::DependsOn, id.key(), p.source.key());
        }
        self.relink_crossings(id);
    }

    /// The fact to record on a sketch or feature, once checked.
    pub(crate) fn node_fact(&self, id: NodeId, fact: NodeFact) -> Result<Fact, BoardError> {
        let sketch = matches!(self.get(id), Some(HistoryNode::Sketch { .. }));
        Ok(match fact {
            NodeFact::Profile { shape, hole_in } => {
                if !sketch {
                    return Err(BoardError::NotASketch(id));
                }
                let n = self.profiles_of(id).len();
                if let Some(p) = hole_in.filter(|p| *p >= n) {
                    return Err(BoardError::NoSuchProfile(id, p));
                }
                Fact::Profile(shape, hole_in)
            }
            NodeFact::Element(e) => {
                if !sketch {
                    return Err(BoardError::NotASketch(id));
                }
                Fact::Element(e)
            }
            NodeFact::Cut(c) => {
                self.feature_kind(id)?;
                Fact::Cut(c)
            }
            NodeFact::Dressed(d) => {
                if !matches!(
                    self.feature_kind(id)?,
                    FeatureKind::Fillet | FeatureKind::Chamfer
                ) {
                    return Err(BoardError::NotAFeature(id));
                }
                Fact::Dressed(d)
            }
            NodeFact::Boss => {
                if self.feature_kind(id)? != FeatureKind::Pad {
                    return Err(BoardError::NotAFeature(id));
                }
                Fact::Boss
            }
            NodeFact::Clear => {
                if !matches!(
                    self.feature_kind(id)?,
                    FeatureKind::Pad | FeatureKind::Pocket | FeatureKind::Hole
                ) {
                    return Err(BoardError::NotAFeature(id));
                }
                Fact::Clear
            }
            NodeFact::Pattern(p) => {
                self.feature_kind(id)?;
                self.feature_kind(p.source)?;
                Fact::Pattern(p)
            }
            NodeFact::Turn(a) => {
                if !matches!(
                    self.feature_kind(id)?,
                    FeatureKind::Revolve | FeatureKind::Groove
                ) {
                    return Err(BoardError::NotAFeature(id));
                }
                Fact::Turn(a)
            }
            NodeFact::Frame(f) => {
                if !sketch {
                    return Err(BoardError::NotASketch(id));
                }
                Fact::Frame(f)
            }
            NodeFact::Footprint(f) => {
                self.feature_kind(id)?;
                Fact::Footprint(self.within_lathe(id, f))
            }
            NodeFact::Pending(q) => Fact::Pending(q),
            NodeFact::Blank => {
                if self.feature_kind(id)? != FeatureKind::Pad {
                    return Err(BoardError::NotAFeature(id));
                }
                Fact::Blank
            }
            NodeFact::Boolean(op, meeting) => {
                if self.feature_kind(id)? != FeatureKind::Boolean {
                    return Err(BoardError::NotAFeature(id));
                }
                Fact::Boolean(op, meeting)
            }
            NodeFact::Imported(hash) => {
                if self.feature_kind(id)? != FeatureKind::Import {
                    return Err(BoardError::NotAFeature(id));
                }
                Fact::Imported(hash)
            }
        })
    }

    /// The elements of a sketch, in place order (T4.2).
    pub fn elements(&self, sketch: NodeId) -> Vec<&crate::element::SketchElement> {
        self.facts(sketch.key())
            .iter()
            .filter_map(|f| {
                if let Fact::Element(e) = f {
                    Some(e)
                } else {
                    None
                }
            })
            .collect()
    }

    /// The profiles of a sketch, each with the one it is a hole in.
    fn profiles_of(&self, sketch: NodeId) -> Vec<(ProfileShape, Option<usize>)> {
        self.facts(sketch.key())
            .iter()
            .filter_map(|f| {
                if let Fact::Profile(shape, parent) = f {
                    Some((*shape, *parent))
                } else {
                    None
                }
            })
            .collect()
    }

    /// A reference may be made of what its selector can be asked of, at
    /// `at`; one into a placeholder part is pending from the start.
    pub(crate) fn admit_reference(&self, r: &Reference) -> Result<(), BoardError> {
        let at = r.at;
        let feature = |board: &Board, f: NodeId| -> Result<FeatureKind, BoardError> {
            if !board.visible(f, at) {
                return Err(BoardError::UnknownNode(f));
            }
            board.feature_kind(f)
        };
        match r.expr {
            RefExpr::TopOf(f)
            | RefExpr::BottomOf(f)
            | RefExpr::SidesOf(f)
            | RefExpr::Facing(f, _) => {
                if !sweeps(feature(self, f)?) {
                    return Err(BoardError::NotASweep(f));
                }
            }
            RefExpr::Tbd(p) => {
                let part = self.get(p).ok_or(BoardError::UnknownPart(p))?;
                if !part.is_tbd() {
                    return Err(BoardError::MadePart(p));
                }
            }
            RefExpr::Exposed(i) => {
                self.get(i).ok_or(BoardError::UnknownInstance(i))?;
            }
            RefExpr::Around(f) => {
                if !cuts(feature(self, f)?) {
                    return Err(BoardError::NotACut(f));
                }
            }
            RefExpr::DressedBy(f) => {
                if !matches!(
                    feature(self, f)?,
                    FeatureKind::Fillet | FeatureKind::Chamfer
                ) {
                    return Err(BoardError::NotASweep(f));
                }
            }
            RefExpr::Made(op) => {
                if feature(self, op)? != FeatureKind::Boolean {
                    return Err(BoardError::NotACut(op));
                }
            }
            RefExpr::Imported(f) => {
                if feature(self, f)? != FeatureKind::Import {
                    return Err(BoardError::NotASweep(f));
                }
            }
            RefExpr::FloorOf(f) => {
                feature(self, f)?;
                if !self.floored(f) {
                    return Err(BoardError::NoFloor(f));
                }
            }
            RefExpr::WallsOf(f) => {
                feature(self, f)?;
                if self.cut_root(f).is_none() {
                    return Err(BoardError::NotACut(f));
                }
            }
            RefExpr::Swept {
                feature: f,
                first,
                count,
                ..
            } => {
                if !matches!(
                    feature(self, f)?,
                    FeatureKind::Pad
                        | FeatureKind::Pocket
                        | FeatureKind::Revolve
                        | FeatureKind::Groove
                ) {
                    return Err(BoardError::NotASweep(f));
                }
                let places: Vec<u32> = self
                    .profile_sketch(f)
                    .map(|s| self.elements(s).iter().map(|e| e.place()).collect())
                    .unwrap_or_default();
                let last = first.saturating_add(count);
                if count == 0 || (first..last).any(|p| !places.contains(&p)) {
                    return Err(BoardError::NotASweep(f));
                }
            }
            RefExpr::EdgesOf(e) | RefExpr::Filter(e, _) => {
                let was = self.ref_at(e).ok_or(BoardError::UnknownReference(e))?;
                if self.tip(was) != self.tip(at) {
                    return Err(BoardError::StaleReference(e));
                }
            }
            // the turner's selectors narrow sets made at this tip
            RefExpr::RidgesOf(a)
            | RefExpr::Extreme(a, _)
            | RefExpr::OfKind(a, _)
            | RefExpr::OfDiameter(a, _)
            | RefExpr::Nearest(a, crate::select::Near::Datum(_)) => {
                let was = self.ref_at(a).ok_or(BoardError::UnknownReference(a))?;
                if self.tip(was) != self.tip(at) {
                    return Err(BoardError::StaleReference(a));
                }
            }
            RefExpr::Between(a, b)
            | RefExpr::Union(a, b)
            | RefExpr::Nth(a, b, _)
            | RefExpr::Nearest(a, crate::select::Near::Faces(b)) => {
                for e in [a, b] {
                    let was = self.ref_at(e).ok_or(BoardError::UnknownReference(e))?;
                    if self.tip(was) != self.tip(at) {
                        return Err(BoardError::StaleReference(e));
                    }
                }
            }
        }
        Ok(())
    }

    /// A reference into a placeholder part is pending from the start,
    /// whatever is asked of it.
    pub(crate) fn initial_reference(&self, r: &Reference) -> Option<Resolution<ElementSet>> {
        match r.expr {
            RefExpr::Tbd(p) => self.part_query(p).map(Resolution::Pending),
            RefExpr::Exposed(_)
            | RefExpr::TopOf(_)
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
            | RefExpr::OfDiameter(..) => None,
        }
    }

    pub(crate) fn cut(&self, feature: NodeId) -> Cut {
        self.facts(feature.key())
            .iter()
            .find_map(|f| if let Fact::Cut(c) = f { Some(*c) } else { None })
            .unwrap_or(Cut::Through)
    }

    /// What a dress-up's edges were judged to be, where they were.
    pub(crate) fn dressed(&self, dress: NodeId) -> Option<Dressed> {
        self.facts(dress.key()).iter().find_map(|f| {
            if let Fact::Dressed(d) = f {
                Some(*d)
            } else {
                None
            }
        })
    }

    /// Whether a pad was judged to stand on a face of the pad before it.
    pub(crate) fn boss(&self, pad: NodeId) -> bool {
        self.facts(pad.key())
            .iter()
            .any(|f| matches!(f, Fact::Boss))
    }

    /// Whether a cut or a pad was judged clear on the kernel's shape (T5.1).
    pub(crate) fn clear(&self, feature: NodeId) -> bool {
        self.facts(feature.key())
            .iter()
            .any(|f| matches!(f, Fact::Clear))
    }

    /// The frame of a sketch, once it is known.
    pub fn frame(&self, sketch: NodeId) -> Option<Frame> {
        self.facts(sketch.key()).iter().find_map(|f| {
            if let Fact::Frame(frame) = f {
                Some(*frame)
            } else {
                None
            }
        })
    }

    /// An interface's resolution at the tip, in words (as `describe_resolution`).
    pub fn describe_interface(&self, id: InterfaceId) -> String {
        let Some(interface) = self.get(id) else {
            return "no such interface".to_owned();
        };
        self.describe(interface.reference, self.resolution(id))
    }

    /// What checking the interface against its topology found, once it was checked.
    pub fn interface_check(&self, id: InterfaceId) -> Option<&Result<(), Mismatch>> {
        self.facts(id.key()).iter().find_map(|f| {
            if let Fact::Check(c) = f {
                c.as_ref()
            } else {
                None
            }
        })
    }

    /// Record where a fillet or chamfer may reach, from the edges it dresses as
    /// they resolved and its radius or size `by`. Nothing is recorded while the
    /// edges are not resolved: the dress-up then may cross anything.
    pub fn set_dress_footprint(&mut self, dress: NodeId, by: f64) -> Result<(), BoardError> {
        let edges = self
            .feature_edges(dress)
            .ok_or(BoardError::NotAFeature(dress))?;
        let print = match self.resolution(edges) {
            Some(Resolution::Resolved(set)) => Footprint::of_edges(&set.edges, by),
            Some(Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_))
            | None => None,
        };
        match print {
            Some(p) => self.record_fact(dress, NodeFact::Footprint(p)),
            None => Ok(()),
        }
    }

    pub(crate) fn footprint(&self, cut: NodeId) -> Option<&Footprint> {
        self.facts(cut.key()).iter().find_map(|f| {
            if let Fact::Footprint(p) = f {
                Some(p)
            } else {
                None
            }
        })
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
        self.crossing_past(id, &repeated)
    }

    /// As `crossing`, past the cuts in `past`: those the cut is not judged
    /// against.
    fn crossing_past(&self, id: NodeId, past: &[NodeId]) -> Option<NodeId> {
        self.crossings(id, past).next()
    }

    /// The earlier cuts and dress-ups a cut crosses or may, past those in
    /// `past`, first made first.
    fn crossings<'a>(
        &'a self,
        id: NodeId,
        past: &'a [NodeId],
    ) -> impl Iterator<Item = NodeId> + 'a {
        let own = self.footprint(id);
        (0..id.0)
            .map(NodeId)
            .filter(move |f| {
                self.is_cut(*f)
                    && !past.contains(f)
                    && !matches!(
                        self.feature_state(*f, before(id)),
                        Some(FeatureState::Suppressed)
                    )
            })
            .filter(move |f| match (own, self.footprint(*f)) {
                (Some(a), Some(b)) => a.crosses(b),
                (None, _) | (_, None) => true,
            })
    }

    /// As `crossing`, of the earlier cuts alone: what a step judged clear on
    /// the kernel's shape is still judged apart from (T5.1), a dress-up's
    /// change to the faces being in the shape it was judged on.
    fn crossing_cut(&self, id: NodeId) -> Option<NodeId> {
        self.crossings(id, &[]).find(|f| !self.is_dress_up(*f))
    }

    fn is_dress_up(&self, node: NodeId) -> bool {
        matches!(
            self.feature_kind(node),
            Ok(FeatureKind::Fillet | FeatureKind::Chamfer)
        )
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
        self.make_view_group(name.into(), sheet, Some(projects), from, scale, at)
    }

    /// A third-angle projection group of the assembly the file makes (T3.4):
    /// its instances where they are placed, as one shape; as
    /// `add_view_group` otherwise.
    pub fn add_assembly_view_group(
        &mut self,
        name: impl Into<String>,
        sheet: SheetId,
        from: &[Projection],
        scale: f64,
        at: [f64; 2],
    ) -> Result<GroupId, BoardError> {
        self.make_view_group(name.into(), sheet, None, from, scale, at)
    }

    fn make_view_group(
        &mut self,
        name: String,
        sheet: SheetId,
        projects: Option<NodeId>,
        from: &[Projection],
        scale: f64,
        at: [f64; 2],
    ) -> Result<GroupId, BoardError> {
        if self.get(sheet).is_none() {
            return Err(BoardError::NoSuchSheet(sheet));
        }
        let repeated = from
            .iter()
            .enumerate()
            .any(|(i, p)| from.iter().take(i).any(|q| q == p));
        let Some(&anchor) = from.first().filter(|_| !repeated) else {
            return Err(BoardError::GroupSides(from.to_vec()));
        };
        let slots = from
            .iter()
            .map(|&side| GroupSlot::of(anchor, side).ok_or(BoardError::NotInGroup { anchor, side }))
            .collect::<Result<Vec<_>, _>>()?;
        let key = self.table.add(Record::ViewGroup(ViewGroup {
            name: name.clone(),
            sheet,
            projects,
            scale,
            at,
            items: Vec::new(),
        }));
        if let Some(p) = projects {
            self.table.link(EdgeKind::Projects, key, Key::Ordered(p.0));
        }
        let id = GroupId(key.index());
        let mut items = Vec::with_capacity(from.len());
        for (&side, slot) in from.iter().zip(slots) {
            let item = format!("{name}.{}", side.name());
            let mut view = match projects {
                Some(p) => View::new(item, sheet, p, side, scale, at),
                None => View::of_assembly(item, sheet, side, scale, at),
            };
            view.group = Some((id, slot));
            items.push(self.add(view)?);
        }
        self.table.record_fact(key, Fact::Items(items));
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
        let b = self.get(base).ok_or(BoardError::NoSuchView(base))?.clone();
        let (direction, x_direction) = side.frame(&b);
        if let Some((_, normal)) = plane {
            let along = crate::topology::dot(normal, direction);
            let length = crate::topology::dot(normal, normal).sqrt();
            if ((along.abs() / length) - 1.0).abs() > crate::topology::TOL {
                return Err(BoardError::SectionNotSquare { normal, direction });
            }
        }
        let mut view = View {
            name: name.into(),
            scale,
            at,
            group: None,
            ..b
        };
        view.section = Some(Section {
            base,
            origin: plane.map(|(o, _)| o),
            normal: direction,
            side,
            x_direction,
        });
        self.add(view)
    }

    /// Place a section's cut plane where its word could not (cad-core-007
    /// ruling 3: a plane from an instance's interface, placed once the mates
    /// have placed the instance): through `origin`, its normal square to the
    /// way the section looks, or refused as `add_section_view` refuses one.
    pub fn place_section(
        &mut self,
        view: ViewId,
        origin: Vec3,
        normal: Vec3,
    ) -> Result<(), BoardError> {
        let direction = self
            .get(view)
            .and_then(|v| v.section.as_ref())
            .ok_or(BoardError::NoSuchView(view))?
            .normal;
        let along = crate::topology::dot(normal, direction);
        let length = crate::topology::dot(normal, normal).sqrt();
        if ((along.abs() / length) - 1.0).abs() > crate::topology::TOL {
            return Err(BoardError::SectionNotSquare { normal, direction });
        }
        self.table
            .record_fact(view.key(), Fact::SectionPlane(origin));
        Ok(())
    }

    /// The item of a group that draws one side, if the group has it.
    pub fn group_item(&self, id: GroupId, side: Projection) -> Option<ViewId> {
        self.get(id)?
            .items
            .iter()
            .copied()
            .find(|v| self.get(*v).is_some_and(|v| v.projection == side))
    }

    /// What the kernel reported of a view once it computed it.
    pub(crate) fn view_geometry(&self, id: ViewId) -> Option<&ViewGeometry> {
        self.facts(id.key()).iter().find_map(|f| {
            if let Fact::Geometry(g) = f {
                Some(g)
            } else {
                None
            }
        })
    }

    /// The fact to record on a dimension, once checked. A stub is where a
    /// dimension that waits on a value is drawn: two points of its view, each
    /// matched to the view's vertices the kernel drew there (the view's
    /// recorded geometry) by coincidence within the view's tolerance; until
    /// each matches exactly one, the stub has no references and is not drawn.
    /// A dimension not pending has no stub. A value the kernel shows is
    /// accepted only if it is the board's own number for the dimension,
    /// within OCCT's tolerance (Law 6, prediction against fact): a dimension
    /// not resolved in its view has no number to be read against.
    pub(crate) fn dimension_fact(
        &self,
        id: DimensionId,
        fact: DimensionFact,
    ) -> Result<Fact, BoardError> {
        let dimension = self.get(id).ok_or(BoardError::NoSuchDimension(id))?;
        match fact {
            DimensionFact::Stub(at) => {
                if !matches!(self.resolution(id), Some(Resolution::Pending(_))) {
                    return Err(BoardError::DimensionNotPending(id));
                }
                let view = dimension.view;
                let tol = self
                    .get(view)
                    .map_or(crate::topology::TOL, |v| crate::topology::TOL / v.scale);
                let refs: Vec<crate::topology::ElementName> = match self.view_geometry(view) {
                    Some(g) => at
                        .iter()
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
                        .unwrap_or_default(),
                    None => Vec::new(),
                };
                Ok(Fact::Stub(Stub {
                    at,
                    view_refs: refs,
                }))
            }
            DimensionFact::Value(measured) => {
                let Some(Resolution::Resolved(in_view)) = self.resolution(id) else {
                    return Err(BoardError::DimensionNotResolved(id));
                };
                if (in_view.value - measured).abs() > crate::topology::TOL {
                    return Err(BoardError::DimensionMismatch {
                        dimension: id,
                        predicted: in_view.value,
                        measured,
                    });
                }
                Ok(Fact::Measured(Some(measured)))
            }
        }
    }

    /// Where a dimension that waits on a value is drawn, once it is placed.
    pub fn dimension_stub(&self, id: DimensionId) -> Option<&Stub> {
        self.facts(id.key())
            .iter()
            .find_map(|f| if let Fact::Stub(s) = f { Some(s) } else { None })
    }

    /// The value the kernel showed, once it was read back and agreed.
    pub fn dimension_value(&self, id: DimensionId) -> Option<f64> {
        self.facts(id.key())
            .iter()
            .find_map(|f| if let Fact::Measured(m) = f { *m } else { None })
    }

    /// A sheet or a solid may be written out: a sheet as DXF, SVG or PDF, a
    /// solid as STEP, STL or the kernel's document.
    pub(crate) fn admit_export(&self, e: &Export) -> Result<(), BoardError> {
        match e.of {
            Exported::Sheet(sheet) => {
                if self.get(sheet).is_none() {
                    return Err(BoardError::NoSuchSheet(sheet));
                }
            }
            Exported::Solid(node) => {
                self.feature_kind(node)?;
            }
        }
        if e.format.of_a_solid() != matches!(e.of, Exported::Solid(_)) {
            return Err(BoardError::ExportFormat {
                of: e.of,
                format: e.format,
            });
        }
        Ok(())
    }

    /// The assembly's DoF ledger (V&S periodic table, the assembly tier): six
    /// for each instance, a rigid part, less six for each grounded, less what
    /// the joint each mated pair makes removes by the mate table; a pair
    /// whose mates wait on a tbd part removes nothing yet (a gap counted).
    pub fn assembly_dof(&self) -> AssemblyDof {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let tree = self.mobility();
        let grounded = tree
            .iter()
            .filter(|m| m.dof() == 0 && m.parent().is_none())
            .count();
        let mut dof = AssemblyDof::new(0)
            .parts(count(self.iter::<InstanceId>().len()))
            .ground(count(grounded));
        // a pending joint counts its predicted removal (cad-core-023 S2); a
        // locked one what its lock takes too (S3c)
        for m in tree.iter().filter(|m| m.parent().is_some()) {
            if let Some(j) = m.removal() {
                dof = dof.mate(j, 1);
            }
        }
        dof
    }

    /// What the board predicts of an instance: the box its part fills,
    /// placed, and a made part's volume; `None` where its part has no facts
    /// yet, or is a tbd part with no envelope.
    pub fn predict_instance(&self, id: InstanceId) -> Option<Prediction> {
        let i = self.get(id)?;
        let (envelope, volume) = match &self.get(self.part_of(id)?)?.source {
            PartSource::Made { facts, .. } => {
                let f = facts.as_ref()?;
                // a sub-assembly's link shows its placeholders beside its made parts
                let shown = f.assembly.as_ref().map_or(0.0, |a| a.placeholders);
                (f.envelope, Some(f.volume + shown))
            }
            PartSource::Tbd { envelope } => ((*envelope)?.bbox(), None),
        };
        Some(Prediction {
            bbox: placed(envelope, &i.placement),
            exact: i.placement.quarter_turn(),
            volume,
        })
    }

    /// The part an instance is of: its `instance-of` edge.
    pub fn part_of(&self, id: InstanceId) -> Option<PartId> {
        match self.edge_from(EdgeKind::InstanceOf, id.key())? {
            Key::Node(NodeKind::Part, p) => Some(PartId(p)),
            Key::Node(..) | Key::Ordered(_) => None,
        }
    }

    /// The interfaces a tbd part exposes: its `exposes` edges, in the order
    /// offered.
    pub fn exposed(&self, part: PartId) -> Vec<InterfaceId> {
        self.table
            .edges(EdgeKind::Exposes)
            .filter(|e| e.from() == part.key())
            .filter_map(|e| match e.to() {
                Key::Node(NodeKind::Interface, i) => Some(InterfaceId(i)),
                Key::Node(..) | Key::Ordered(_) => None,
            })
            .collect()
    }

    /// Where a reference stands: as it resolved, or, for an interface an
    /// assembly exposes from an instance (`cap-2 interface top expose`), as
    /// the instance's part's does (cad-core-004 OQ6, ruled 2026-10-24): a
    /// placeholder's is pending, its question; a made part's is resolved
    /// where its own build resolved and checked it (its geometry recorded),
    /// lost where that build was complete and left it unresolved, pending
    /// where the build was partial. None before an oracle spoke, or before
    /// the part's facts are on the board.
    pub fn standing(&self, id: RefId) -> Option<board_core::api::Standing> {
        use board_core::api::Standing;
        if let Some(r) = self.resolution(id) {
            return Some(r.standing());
        }
        let RefExpr::Exposed(instance) = self.ref_expr(id)? else {
            return None;
        };
        let through = self
            .iter::<InterfaceId>()
            .into_iter()
            .filter_map(|i| self.get(i))
            .find(|i| i.reference == id)?
            .through
            .clone()?;
        let part = self.get(self.part_of(instance)?)?;
        match part.source() {
            PartSource::Tbd { .. } => Some(Standing::Pending),
            PartSource::Made { facts, .. } => {
                let facts = facts.as_ref()?;
                let theirs = facts.interfaces.iter().find(|o| o.name == through)?;
                Some(match (&theirs.geometry, facts.complete) {
                    (Some(_), _) => Standing::Resolved,
                    (None, true) => Standing::Lost,
                    (None, false) => Standing::Pending,
                })
            }
        }
    }

    /// What an interface an assembly exposes outward offers (`cap-1
    /// interface top expose`): the instance's part's interface, under the
    /// assembly's name for it, its geometry placed where the instance is,
    /// in the assembly's frame (none where the part's has none: a tbd
    /// part's, or one its own build left unresolved). `None` for an
    /// interface that is not exposed from an instance.
    pub fn offer_through(&self, id: InterfaceId) -> Option<crate::assembly::PartInterface> {
        let i = self.get(id)?;
        let through = i.through.as_deref()?;
        let RefExpr::Exposed(instance) = self.ref_expr(i.reference)? else {
            return None;
        };
        Some(crate::assembly::PartInterface {
            name: i.name.clone(),
            geometry: self.interface_at(instance, through),
            ..i.offer()
        })
    }

    /// Where an interface of an instance's part is in the assembly's frame:
    /// its part's geometry for it, placed where the instance is (a made
    /// part's, from its own build; none for a tbd part's, or one its build
    /// left unresolved).
    pub fn interface_at(
        &self,
        instance: InstanceId,
        interface: &str,
    ) -> Option<crate::assembly::InterfaceGeometry> {
        let placement = self.get(instance)?.placement();
        let part = self.get(self.part_of(instance)?)?;
        let theirs = match part.source() {
            PartSource::Made { facts, .. } => facts
                .as_ref()
                .and_then(|f| f.interfaces.iter().find(|o| o.name == interface).cloned()),
            PartSource::Tbd { .. } => self
                .exposed(self.part_of(instance)?)
                .into_iter()
                .filter_map(|e| self.get(e))
                .find(|e| e.name == interface)
                .map(crate::interface::Interface::offer),
        };
        theirs?.geometry.map(|g| g.placed(&placement))
    }

    /// The thread an instance's interface carries, if it is threaded (a
    /// made part's, from its own build; a placeholder's, as it declares it).
    pub fn thread_at(&self, instance: InstanceId, interface: &str) -> Option<Thread> {
        let part = self.get(self.part_of(instance)?)?;
        match part.source() {
            PartSource::Made { facts, .. } => {
                facts
                    .as_ref()?
                    .interfaces
                    .iter()
                    .find(|o| o.name == interface)?
                    .thread
            }
            PartSource::Tbd { .. } => {
                self.exposed(self.part_of(instance)?)
                    .into_iter()
                    .filter_map(|e| self.get(e))
                    .find(|e| e.name == interface)?
                    .thread
            }
        }
    }

    pub(crate) fn part_name(&self, id: PartId) -> Option<&str> {
        self.get(id).map(|p| p.name.as_str())
    }

    /// The query a placeholder part stands for; a made part stands for none.
    pub(crate) fn part_query(&self, id: PartId) -> Option<Query> {
        let name = self.part_name(id)?;
        if !self.get(id)?.is_tbd() {
            return None;
        }
        Some(Query {
            node: name.to_owned(),
            missing: format!("the part itself: `{name}` is tbd"),
            kind: "part",
        })
    }

    /// The frame of a datum that resolved to one place.
    pub fn datum_frame(&self, id: DatumId) -> Option<Frame> {
        match self.resolution(id)? {
            Resolution::Resolved(f) => Some(*f),
            Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => None,
        }
    }

    /// Why a word may not use a datum: the face it was made from is Ambiguous or Lost.
    pub fn datum_refusal(&self, id: DatumId) -> Option<Why> {
        self.get(id)
            .and_then(|d| d.from)
            .and_then(|r| self.ref_refusal(r))
    }

    /// The sketch a feature takes as its profile.
    pub(crate) fn profile_sketch(&self, feature: NodeId) -> Option<NodeId> {
        self.table
            .edges(EdgeKind::ProfileOf)
            .find(|e| e.to() == feature.key())
            .and_then(|e| match e.from() {
                Key::Ordered(s) => Some(NodeId(s)),
                Key::Node(..) => None,
            })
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
        self.facts(feature.key()).iter().find_map(|f| {
            if let Fact::Pattern(p) = f {
                Some(*p)
            } else {
                None
            }
        })
    }

    /// The edge reference a fillet or chamfer works on (`references-edge`).
    pub(crate) fn feature_edges(&self, feature: NodeId) -> Option<RefId> {
        match self.edge_from(EdgeKind::ReferencesEdge, feature.key())? {
            Key::Node(NodeKind::Reference, r) => Some(RefId(r)),
            Key::Node(..) | Key::Ordered(_) => None,
        }
    }

    /// The pad whose wall a dress-up of `edges` goes across (check rule
    /// REG-B1 of register v0.3, T5.1): the edges of the pad's sides at both
    /// its ends, the sides' edges across the build direction or all of them,
    /// so the rounding at one end meets the other's across the wall.
    pub fn wall_across(&self, edges: RefId) -> Option<NodeId> {
        let expr = self.ref_expr(edges)?;
        let ends = if let RefExpr::Filter(inner, Orientation::Horizontal) = expr {
            self.ref_expr(inner)?
        } else {
            expr
        };
        let RefExpr::EdgesOf(faces) = ends else {
            return None;
        };
        let RefExpr::SidesOf(pad) = self.ref_expr(faces)? else {
            return None;
        };
        (self.feature_kind(pad) == Ok(FeatureKind::Pad)).then_some(pad)
    }

    pub(crate) fn ref_expr(&self, id: RefId) -> Option<RefExpr> {
        self.get(id).map(|r| r.expr)
    }

    pub(crate) fn ref_at(&self, id: RefId) -> Option<Cursor> {
        self.get(id).map(|r| r.at)
    }

    /// Why a word may not consume this reference, if it may not: it resolved
    /// to several candidates, or to none. An unresolved reference (no oracle
    /// yet) is not refused; it is symbolic. Nor is a pending one: it is an
    /// open question (Law 12), and what consumes it is pending too.
    pub fn ref_refusal(&self, id: RefId) -> Option<Why> {
        match self.resolution(id)? {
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
            Some(RefExpr::DressedBy(f)) => format!("{} fillet-of", name(f)),
            Some(RefExpr::FloorOf(f)) => format!("{} floor-of", name(f)),
            Some(RefExpr::Facing(f, side)) => format!("{} {}", name(f), side.word()),
            Some(RefExpr::Swept {
                feature,
                first,
                count,
                one,
            }) => {
                let elements = self
                    .profile_sketch(feature)
                    .map(|s| self.elements(s))
                    .unwrap_or_default();
                let all = count > 1 && usize::try_from(count).is_ok_and(|n| n == elements.len());
                let element = elements
                    .iter()
                    .find(|e| e.place() == first)
                    .map(|e| match (count > 1, e.set()) {
                        (true, Some((set, _))) => set.to_owned(),
                        (true, None) | (false, _) => e.label(),
                    })
                    .unwrap_or_else(|| "?".to_owned());
                let word = if one { "face-of" } else { "faces-of" };
                if all {
                    // every element of its sketch: the feature's faces
                    format!("{} {word}", name(feature))
                } else {
                    format!("{}.{element} {word}", name(feature))
                }
            }
            Some(RefExpr::EdgesOf(r)) => format!("{} edges-of", self.describe_ref(r)),
            Some(RefExpr::RidgesOf(r)) => format!("{} ridges-of", self.describe_ref(r)),
            Some(RefExpr::Between(a, b)) => {
                format!("{} {} between", self.describe_ref(a), self.describe_ref(b))
            }
            Some(RefExpr::Union(a, b)) => {
                format!("{} {} union", self.describe_ref(a), self.describe_ref(b))
            }
            Some(RefExpr::Made(op)) => match self.operands(op) {
                Some((a, b)) => format!("{} {} between", name(a), name(b)),
                None => format!("{} between", name(op)),
            },
            Some(RefExpr::Nearest(r, near)) => {
                let to = match near {
                    crate::select::Near::Faces(t) => self.describe_ref(t),
                    crate::select::Near::Datum(d) => self
                        .get(d)
                        .map_or("?", crate::datum::Datum::name)
                        .to_owned(),
                };
                format!("{} {to} nearest", self.describe_ref(r))
            }
            Some(RefExpr::Imported(f)) => format!("{} faces-of", name(f)),
            Some(RefExpr::OfKind(r, kind)) => format!(
                "{} {}",
                self.describe_ref(r),
                match kind {
                    crate::select::FaceKind::Plane => "planes",
                    crate::select::FaceKind::Cylinder => "cylinders",
                }
            ),
            Some(RefExpr::OfDiameter(r, micrometres)) => format!(
                "{} Ø{} mm of-diameter",
                self.describe_ref(r),
                f64::from(u32::try_from(micrometres).unwrap_or(u32::MAX)) / 1000.0
            ),
            Some(RefExpr::Extreme(r, largest)) => format!(
                "{} {}",
                self.describe_ref(r),
                if largest { "largest" } else { "smallest" }
            ),
            Some(RefExpr::Nth(r, from, n)) => format!(
                "{} {} from :nth {n} off",
                self.describe_ref(r),
                self.describe_ref(from)
            ),
            Some(RefExpr::Tbd(p)) => format!("{} (tbd)", self.part_name(p).unwrap_or("?")),
            Some(RefExpr::Exposed(i)) => format!(
                "{} (exposed)",
                self.get(i).map_or("?", crate::assembly::Instance::name)
            ),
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

    /// What became of a reference, in words: `resolved to Face6`, `ambiguous: Face6 or Face7`,
    /// `lost: its producer `bore` is gone or suppressed`; `not resolved yet` before an oracle spoke;
    /// `exposed from `cap-2`` for an instance's interface an assembly exposes outward.
    pub fn describe_resolution(&self, id: RefId) -> String {
        self.describe(id, self.resolution(id))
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
            // an instance's interface exposed outward is the instance's
            // part's, resolved in that part's own build
            None => {
                if let Some(RefExpr::Exposed(i)) = self.ref_expr(id) {
                    let from = self.get(i).map(|x| x.name()).unwrap_or_default();
                    match self.standing(id) {
                        Some(s) => format!(
                            "exposed from `{from}`: {} in its part's own build",
                            s.name().to_lowercase()
                        ),
                        None => format!("exposed from `{from}`"),
                    }
                } else {
                    "not resolved yet".to_owned()
                }
            }
            Some(Resolution::Pending(q)) => format!("pending: {} (`{}`)", q.missing, q.node),
            Some(Resolution::Resolved(s)) if s.merged => format!(
                "resolved to {}, merged: the feature's face fused with one made before it on its plane",
                list(s)
            ),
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
                let producer = self.producer(id).and_then(|p| self.label(p)).unwrap_or("?");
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
        match self.node(id)? {
            HistoryNode::Sketch { dof, .. } => {
                let ledger = dof.remaining();
                if solver_dof < ledger {
                    return Err(BoardError::SolverBelowLedger {
                        node: id,
                        ledger,
                        solver: solver_dof,
                    });
                }
                self.table.record_fact(id.key(), Fact::Solved(solver_dof));
                Ok(())
            }
            HistoryNode::Feature { .. } => Err(BoardError::NotASketch(id)),
        }
    }

    /// The facts a feature starts from: those of the tip before it, or nothing.
    fn facts_before(&self, id: NodeId) -> Result<Facts, Gap> {
        let at = before(id);
        match Order::base(self, id) {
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
        self.table
            .edges(EdgeKind::ProfileOf)
            .filter(|e| e.to() == id.key())
            .find_map(|e| match e.from() {
                Key::Ordered(s) => match self.get(NodeId(s))? {
                    HistoryNode::Sketch { .. } => Some(self.profiles_of(NodeId(s))),
                    HistoryNode::Feature { .. } => None,
                },
                Key::Node(..) => None,
            })
            .unwrap_or_default()
    }

    /// A feature's postcondition: `facts_before + delta`, or the gap that
    /// stops it being predicted. Pad, pocket and hole are modelled; the rest
    /// of the feature set is a gap until its delta is derived.
    pub fn postcondition(&self, id: NodeId) -> Result<Facts, Gap> {
        let kind = self.feature_kind(id).map_err(|_| Gap::NotModelled)?;
        // a cut into a solid of revolution is judged against its
        // half-section, never against the outline of a pad it does not have
        if matches!(kind, FeatureKind::Pocket | FeatureKind::Hole)
            && let Some(lathe) = self.lathe(id)
        {
            if kind == FeatureKind::Pocket && self.bore_keyway(id).is_some() {
                return postcondition(self.facts_before(id)?, &[Step::Keyway]);
            }
            return self.turned_cut(id, lathe);
        }
        let op = match kind {
            FeatureKind::Pad => Operation::Additive,
            FeatureKind::Pocket | FeatureKind::Hole => match self.cut(id) {
                Cut::Through => Operation::SubtractiveThrough,
                Cut::Blind => Operation::SubtractiveBlind,
                Cut::Unknown => return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase)),
            },
            FeatureKind::Pattern => return self.pattern_op(id),
            FeatureKind::Revolve => return self.revolution(id),
            // a turned cut takes its box from the solid's half-section where
            // the section can say what it meets; else the kernel's (Law 14)
            FeatureKind::Groove => return self.groove_op(id),
            FeatureKind::Loft | FeatureKind::Sweep | FeatureKind::Mirror => {
                return Err(Gap::NotModelled);
            }
            FeatureKind::Fillet | FeatureKind::Chamfer => return self.local_op(id),
            FeatureKind::Boolean => return self.boolean_op(id),
            // read, not made: the kernel says what the file holds
            FeatureKind::Import => return Err(Gap::Imported),
        };
        let profiles = self.profiles(id);
        if profiles.is_empty() {
            return Err(Gap::NoProfile);
        }
        // a pad standing on a face, its one outline strictly inside it and
        // apart from every cut and dress-up before it (REG-A4)
        if kind == FeatureKind::Pad && self.boss(id) {
            let [(shape, None)] = profiles.as_slice() else {
                return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
            };
            let crossed = if self.clear(id) {
                self.crossing_cut(id)
            } else {
                self.crossing(id)
            };
            if crossed.is_some() {
                return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
            }
            return postcondition(self.facts_before(id)?, &[Step::Boss { shape: *shape }]);
        }
        // the sketch is a set of outlines, each with its holes; the word composes
        // the delta of each group, and a group the board cannot derive is a gap
        let mut steps = Vec::new();
        let mut outlines: usize = 0;
        for (i, (shape, parent)) in profiles.iter().enumerate() {
            if parent.is_some() {
                continue;
            }
            outlines = outlines.saturating_add(1);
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
        // a cut that meets an earlier one is not the sum of the two, but for
        // a circle on through from a blind circular cut's floor (REG-A1)
        let crossed = match self.on_floor(id) {
            Some(floor) => self.crossing_past(id, &[floor]),
            None if self.clear(id) => self.crossing_cut(id),
            None => self.crossing(id),
        };
        if op != Operation::Additive && crossed.is_some() {
            return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
        }
        postcondition(before, &steps)
    }

    /// The blind cut whose floor a through cut starts from, where the
    /// board can say what the two make (REG-A1, cad-core-004; Appendix B):
    /// a pocket or hole of one circle, through, sketched on the floor of the
    /// cut before it (`floor-of`), its outline strictly inside that floor;
    /// the floor's cut blind, of one circle, predicted, and apart from every
    /// cut before it. The two together are a counterbore, and the second adds
    /// what a through hole adds: the floor is a face the hole leaves by the
    /// pad's far face from, as a through hole from the top would. Anything
    /// else it crosses is still the kernel's to say.
    fn on_floor(&self, id: NodeId) -> Option<NodeId> {
        let one_circle =
            |f: NodeId| matches!(self.profiles(f).as_slice(), [(ProfileShape::Circle, None)]);
        let cut = |f: NodeId| {
            matches!(
                self.feature_kind(f),
                Ok(FeatureKind::Pocket | FeatureKind::Hole)
            )
        };
        if !cut(id) || self.cut(id) != Cut::Through || !one_circle(id) {
            return None;
        }
        let sketch = self.profile_sketch(id)?;
        let floor = self
            .table
            .edges(EdgeKind::ReferencesFace)
            .filter(|e| e.from() == sketch.key())
            .find_map(|e| match e.to() {
                Key::Node(NodeKind::Reference, r) => {
                    if let RefExpr::FloorOf(f) = self.ref_expr(RefId(r))? {
                        Some(f)
                    } else {
                        None
                    }
                }
                Key::Node(..) | Key::Ordered(_) => None,
            })?;
        let inside = match (self.footprint(id), self.footprint(floor)) {
            (Some(own), Some(theirs)) if own.axis == theirs.axis => own.outlines.iter().all(|a| {
                theirs
                    .outlines
                    .iter()
                    .any(|b| crate::footprint::Region::strictly_in(*a, *b))
            }),
            _ => false,
        };
        (inside
            && cut(floor)
            && floor < id
            && self.cut(floor) == Cut::Blind
            && one_circle(floor)
            && self.postcondition(floor).is_ok()
            && self.crossing(floor).is_none())
        .then_some(floor)
    }

    /// A pocket or a hole that may stop short of the far side, so has a
    /// floor: all but one proved through (by its terminator or its depth
    /// against a pad, or by the half-section on a solid of revolution).
    /// Where the board cannot say, it is allowed and the kernel's shape
    /// says (Law 14): a floor that is not there is Lost, never guessed.
    pub(crate) fn floored(&self, feature: NodeId) -> bool {
        if !matches!(
            self.feature_kind(feature),
            Ok(FeatureKind::Pocket | FeatureKind::Hole)
        ) {
            return false;
        }
        let judged = self
            .lathe(feature)
            .flatten()
            .and_then(|l| self.on_turned(feature, feature, &l));
        match judged {
            Some(OnTurned::Through) => false,
            Some(OnTurned::Blind | OnTurned::Tangent) => true,
            None => self.cut(feature) != Cut::Through,
        }
    }

    /// The solid of revolution a feature cuts into (T4.3 step 1): `Some`
    /// where the history rests on a revolve, with what the board can say of
    /// it there: its half-section with every groove before the feature taken
    /// away, or `None` where something before it (a pad, a dress-up, a groove
    /// the section cannot place) leaves the section unsaid.
    pub(crate) fn lathe(&self, id: NodeId) -> Option<Option<Lathe>> {
        // the features of its own body, from the first, through the base
        // each rests on (a blank starts a body; a boolean's base is its own)
        let mut chain = Vec::new();
        let mut at = Order::base(self, id);
        while let Some(f) = at {
            chain.push(f);
            at = Order::base(self, f);
        }
        chain.reverse();
        let mut features = chain.into_iter();
        let first = features.next()?;
        if self.feature_kind(first) != Ok(FeatureKind::Revolve) {
            return None;
        }
        let rest: Vec<NodeId> = features.collect();
        Some(self.lathe_of(first).and_then(|mut lathe| {
            for f in rest {
                match self.feature_kind(f).ok()? {
                    FeatureKind::Pocket | FeatureKind::Hole | FeatureKind::Pattern => {}
                    FeatureKind::Groove => {
                        let (along, out) = self.groove_box(&lathe, f)?;
                        lathe.section = lathe.section.grooved(along, out)?;
                    }
                    FeatureKind::Pad
                    | FeatureKind::Revolve
                    | FeatureKind::Loft
                    | FeatureKind::Sweep
                    | FeatureKind::Fillet
                    | FeatureKind::Chamfer
                    | FeatureKind::Mirror
                    | FeatureKind::Boolean
                    | FeatureKind::Import => return None,
                }
            }
            Some(lathe)
        }))
    }

    /// A through cut into a solid of revolution takes material only between
    /// the face it enters and the one it leaves by: its footprint bounded
    /// there, where the half-section says so (beyond is clear).
    fn within_lathe(&self, id: NodeId, print: Footprint) -> Footprint {
        if !matches!(
            self.feature_kind(id),
            Ok(FeatureKind::Pocket | FeatureKind::Hole)
        ) {
            return print;
        }
        let span = self
            .lathe(id)
            .flatten()
            .zip(self.profile_sketch(id).and_then(|s| self.frame(s)))
            .and_then(|(l, frame)| l.taken(&frame, &print));
        match span {
            Some(span) => Footprint { span, ..print },
            None => print,
        }
    }

    /// A revolve's solid in the world: its profile's half-section, the
    /// world axis its sketch axis runs along, the seam's half-plane.
    fn lathe_of(&self, revolve: NodeId) -> Option<Lathe> {
        let turn = self.turn(revolve)?;
        let sketch = self.profile_sketch(revolve)?;
        let frame = self.frame(sketch)?;
        let starts: Vec<(f64, f64)> = self
            .elements(sketch)
            .iter()
            .map(|e| match e.geom()? {
                crate::element::ElementGeom::Line { a, .. } => Some(about(turn, a)),
                crate::element::ElementGeom::Arc { .. }
                | crate::element::ElementGeom::Circle { .. } => None,
            })
            .collect::<Option<_>>()?;
        let side = if starts.iter().all(|p| p.1 > -TOL) {
            1.0
        } else if starts.iter().all(|p| p.1 < TOL) {
            -1.0
        } else {
            return None;
        };
        let (dir, out) = match turn {
            TurnAxis::X => (frame.u(), frame.v()),
            TurnAxis::Y => (frame.v(), frame.u()),
        };
        let (axis, sign) = dir
            .iter()
            .enumerate()
            .find(|(_, c)| (c.abs() - 1.0).abs() <= TOL)
            .map(|(i, c)| (i, c.signum()))?;
        Some(Lathe {
            section: HalfSection::of(&starts)?,
            origin: frame.origin(),
            axis,
            sign,
            seam: out.map(|c| c * side),
            frame,
            turn,
            side,
        })
    }

    /// A groove's box about the axis, along and out: four lines square and
    /// along it, drawn on the revolve's own sketch plane on the profile's
    /// side and turned about the same axis; anything else the section does
    /// not take.
    fn groove_box(&self, lathe: &Lathe, groove: NodeId) -> Option<((f64, f64), (f64, f64))> {
        if self.turn(groove)? != lathe.turn {
            return None;
        }
        let sketch = self.profile_sketch(groove)?;
        let frame = self.frame(sketch)?;
        if !(near3(frame.origin(), lathe.frame.origin())
            && near3(frame.u(), lathe.frame.u())
            && near3(frame.v(), lathe.frame.v()))
        {
            return None;
        }
        let (along, out) = self.turned_rect(sketch, lathe.turn, lathe.side)?;
        (out.0 > TOL).then_some((along, out))
    }

    /// A rectangle of four lines square to the axis `turn` and along it,
    /// as its box along and out, read on the side `side` of the axis.
    fn turned_rect(
        &self,
        sketch: NodeId,
        turn: TurnAxis,
        side: f64,
    ) -> Option<((f64, f64), (f64, f64))> {
        let elements = self.elements(sketch);
        let mut ends = Vec::new();
        for e in &elements {
            let crate::element::ElementGeom::Line { a, b } = e.geom()? else {
                return None;
            };
            let (p, q) = (about(turn, a), about(turn, b));
            // square to the axis or along it
            if (p.0 - q.0).abs() > TOL && (p.1 - q.1).abs() > TOL {
                return None;
            }
            ends.push((p.0, p.1 * side));
        }
        if elements.len() != 4 {
            return None;
        }
        let along = ends
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| {
                (l.min(p.0), h.max(p.0))
            });
        let out = ends
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| {
                (l.min(p.1), h.max(p.1))
            });
        // every end a corner of the box: a rectangle
        let corner = |p: &(f64, f64)| {
            ((p.0 - along.0).abs() <= TOL || (p.0 - along.1).abs() <= TOL)
                && ((p.1 - out.0).abs() <= TOL || (p.1 - out.1).abs() <= TOL)
        };
        ends.iter().all(corner).then_some((along, out))
    }

    /// A groove into a pad (REG-A1, register v0.5): a rectangle with one
    /// side on the axis, the axis a frame axis, turns to a cylinder; strictly
    /// inside the box's two end faces and spanning it, apart from every
    /// earlier cut, it is a through circle. `None` where the history is not
    /// one box with cuts in it, or the groove is not such a cylinder.
    fn pad_bore(&self, id: NodeId) -> Option<[Step; 2]> {
        let (lo, hi) = self.pad_box(id)?;
        let turn = self.turn(id)?;
        let sketch = self.profile_sketch(id)?;
        let (_, out) = self
            .turned_rect(sketch, turn, 1.0)
            .filter(|(_, out)| out.1 > TOL)
            .or_else(|| self.turned_rect(sketch, turn, -1.0))?;
        if out.0.abs() > TOL || out.1 <= TOL {
            return None;
        }
        // the cylinder in the world: its footprint, along a frame axis
        let print = self.footprint(id)?;
        let [crate::footprint::Region::Circle { centre, d }] = print.outlines.as_slice() else {
            return None;
        };
        let (k, (a, b)) = (print.axis, Footprint::plane(print.axis));
        let r = d / 2.0;
        let inside = |c: f64, i: usize| {
            lo.get(i).is_some_and(|l| c - r > l + TOL) && hi.get(i).is_some_and(|h| c + r < h - TOL)
        };
        let (s0, s1) = (
            print.span.0.min(print.span.1),
            print.span.0.max(print.span.1),
        );
        let spans =
            lo.get(k).is_some_and(|l| s0 <= l + TOL) && hi.get(k).is_some_and(|h| s1 >= h - TOL);
        let op = Operation::SubtractiveThrough;
        (inside(centre.0, a) && inside(centre.1, b) && spans).then_some([
            Step::Sweep {
                shape: ProfileShape::Circle,
                op,
            },
            Step::Boolean {
                shape: ProfileShape::Circle,
                op,
            },
        ])
    }

    /// The box a feature cuts into, lowest corner and highest, where its
    /// body is one pad of one rectangle with nothing after it but cuts.
    fn pad_box(&self, id: NodeId) -> Option<([f64; 3], [f64; 3])> {
        let mut first = Order::base(self, id)?;
        while let Some(f) = Order::base(self, first) {
            match self.feature_kind(first).ok()? {
                FeatureKind::Pocket
                | FeatureKind::Hole
                | FeatureKind::Groove
                | FeatureKind::Pattern => {}
                FeatureKind::Pad
                | FeatureKind::Revolve
                | FeatureKind::Loft
                | FeatureKind::Sweep
                | FeatureKind::Fillet
                | FeatureKind::Chamfer
                | FeatureKind::Mirror
                | FeatureKind::Boolean
                | FeatureKind::Import => return None,
            }
            first = f;
        }
        if self.feature_kind(first) != Ok(FeatureKind::Pad) {
            return None;
        }
        let print = self.footprint(first)?;
        let [crate::footprint::Region::Rect { .. }] = print.outlines.as_slice() else {
            return None;
        };
        (print.span.0.is_finite() && print.span.1.is_finite()).then(|| print.bounds())
    }

    /// A pocket or hole into a solid of revolution: what the half-section
    /// says it is, each outline cut as into a pad's face; the kernel's where
    /// it cannot say.
    fn turned_cut(&self, id: NodeId, lathe: Option<Lathe>) -> Result<Facts, Gap> {
        let rehearse = Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
        let Some(class) = lathe.and_then(|l| self.on_turned(id, id, &l)) else {
            return rehearse;
        };
        let profiles = self.profiles(id);
        if profiles.is_empty() {
            return Err(Gap::NoProfile);
        }
        if profiles.iter().any(|(_, parent)| parent.is_some()) {
            return rehearse;
        }
        let op = match class {
            OnTurned::Through => Operation::SubtractiveThrough,
            OnTurned::Blind | OnTurned::Tangent => Operation::SubtractiveBlind,
        };
        let mut steps: Vec<Step> = profiles
            .iter()
            .flat_map(|(shape, _)| {
                [
                    Step::Sweep { shape: *shape, op },
                    Step::Boolean { shape: *shape, op },
                ]
            })
            .collect();
        if class == OnTurned::Tangent {
            steps.push(Step::Touch { arcs: 2 });
        }
        let before = self.facts_before(id)?;
        if self.crossing(id).is_some() {
            return rehearse;
        }
        postcondition(before, &steps)
    }

    /// A keyway in a turned part's bore (REG-A3 as re-ruled on cad-core-018
    /// OQ1): one rectangle along the axis, sketched on a plane off it and
    /// cut toward it to a depth, from the bore into the hub: the bore an
    /// earlier groove from the axis drawn on the revolve's plane, the
    /// keyway's length the bore's and the solid's there (open at both
    /// ends), its walls inside the bore and its floor across the bore's
    /// wall, its top in the revolve's material, clear of the seam, and apart
    /// from every other earlier cut. The bore it opens from, or `None`.
    fn bore_keyway(&self, id: NodeId) -> Option<NodeId> {
        use crate::footprint::Region;
        use crate::section::{Band, meets};
        let [(ProfileShape::Polygon { sides: 4 }, None)] = self.profiles(id).as_slice() else {
            return None;
        };
        let print = self.footprint(id)?;
        let [Region::Rect { corner, w, h }] = print.outlines.as_slice() else {
            return None;
        };
        if !(print.span.0.is_finite() && print.span.1.is_finite()) {
            return None;
        }
        let frame = self.frame(self.profile_sketch(id)?)?;
        let mut first = id;
        while let Some(f) = Order::base(self, first) {
            first = f;
        }
        if self.feature_kind(first) != Ok(FeatureKind::Revolve) {
            return None;
        }
        let lathe = self.lathe_of(first)?;
        let k = print.axis;
        let (a, b) = Footprint::plane(k);
        let ((u0, u1), (v0, v1), c) = if a == lathe.axis {
            ((corner.0, corner.0 + w), (corner.1, corner.1 + h), b)
        } else if b == lathe.axis {
            ((corner.1, corner.1 + h), (corner.0, corner.0 + w), a)
        } else {
            return None;
        };
        let (oc, ok) = (*lathe.origin.get(c)?, *lathe.origin.get(k)?);
        let (v0, v1) = (v0 - oc, v1 - oc);
        let level = *frame.origin().get(k)? - ok;
        let toward = -*frame.n().get(k)?;
        let floor = level + toward * (print.span.1 - print.span.0);
        // from off the axis toward it, the floor on the same side
        if level * toward >= 0.0 || floor * level <= TOL {
            return None;
        }
        let (e0, e1) = (lathe.along(u0)?, lathe.along(u1)?);
        let along = (e0.min(e1), e0.max(e1));
        // the bore: a groove from the axis on the revolve's plane, over the
        // keyway's whole length
        let (bore, rb) = (first.0..id.0).map(NodeId).find_map(|g| {
            if self.feature_kind(g) != Ok(FeatureKind::Groove)
                || self.turn(g)? != lathe.turn
                || matches!(
                    self.feature_state(g, before(id)),
                    Some(FeatureState::Suppressed)
                )
            {
                return None;
            }
            let sketch = self.profile_sketch(g)?;
            let f = self.frame(sketch)?;
            if !(near3(f.origin(), lathe.frame.origin())
                && near3(f.u(), lathe.frame.u())
                && near3(f.v(), lathe.frame.v()))
            {
                return None;
            }
            let (ga, out) = self.turned_rect(sketch, lathe.turn, lathe.side)?;
            (out.0.abs() <= TOL && ga.0 <= along.0 + TOL && ga.1 >= along.1 - TOL)
                .then_some((g, out.1))
        })?;
        let half = v0.abs().max(v1.abs());
        if half >= rb - TOL || floor.abs() >= (rb * rb - half * half).sqrt() - TOL {
            return None;
        }
        let outer = half.hypot(level);
        let band = |over: (f64, f64)| Band {
            along: over,
            out: (rb + 1e-4, outer + 1e-4),
        };
        let s = &lathe.section;
        if !(s.solid(&band((along.0 + 1e-4, along.1 - 1e-4)))
            && s.clear(&band((along.1 + 1e-4, along.1 + 1.0)))
            && s.clear(&band((along.0 - 1.0, along.0 - 1e-4))))
        {
            return None;
        }
        let seam = (*lathe.seam.get(c)?, *lathe.seam.get(k)?);
        let across = Band {
            along: (v0.min(v1), v0.max(v1)),
            out: (level.min(floor), level.max(floor)),
        };
        if meets(
            (0.0, 0.0),
            (seam.0 * 2.0 * outer, seam.1 * 2.0 * outer),
            &across,
        ) {
            return None;
        }
        let apart = |g: NodeId| {
            self.ring(g, &lathe).is_some_and(|(ga, r)| {
                ga.1 < along.0 - TOL || ga.0 > along.1 + TOL || r.0 > outer + TOL
            })
        };
        self.crossings(id, &[bore]).all(apart).then_some(bore)
    }

    /// Where a groove about a turned solid's own axis, drawn on its plane,
    /// takes material: along, and its radii from least to most (a line's
    /// radii lie between its ends').
    fn ring(&self, groove: NodeId, lathe: &Lathe) -> Option<((f64, f64), (f64, f64))> {
        if self.feature_kind(groove) != Ok(FeatureKind::Groove) || self.turn(groove)? != lathe.turn
        {
            return None;
        }
        let sketch = self.profile_sketch(groove)?;
        let f = self.frame(sketch)?;
        if !(near3(f.origin(), lathe.frame.origin())
            && near3(f.u(), lathe.frame.u())
            && near3(f.v(), lathe.frame.v()))
        {
            return None;
        }
        let mut along = (f64::INFINITY, f64::NEG_INFINITY);
        let mut out = (f64::INFINITY, f64::NEG_INFINITY);
        for e in self.elements(sketch) {
            let crate::element::ElementGeom::Line { a, b } = e.geom()? else {
                return None;
            };
            for p in [a, b] {
                let (t, r) = about(lathe.turn, p);
                let r = r * lathe.side;
                if r < -TOL {
                    return None;
                }
                along = (along.0.min(t), along.1.max(t));
                out = (out.0.min(r), out.1.max(r));
            }
        }
        along.0.is_finite().then_some((along, out))
    }

    /// What the half-section says a cut is: the footprint of `print`, from
    /// the sketch of the cut at its root `root`.
    fn on_turned(&self, root: NodeId, print: NodeId, lathe: &Lathe) -> Option<OnTurned> {
        let frame = self.frame(self.profile_sketch(root)?)?;
        lathe.judge(&frame, self.footprint(print)?)
    }

    /// A groove into a solid of revolution about its own axis: the solid
    /// with the groove's box taken from its half-section, turned. Into a
    /// pad, a bore end to end is a through circle (REG-A1).
    fn groove_op(&self, id: NodeId) -> Result<Facts, Gap> {
        let rehearse = Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
        let lathe = match self.lathe(id) {
            Some(Some(lathe)) => lathe,
            Some(None) => return rehearse,
            None => {
                let Some(steps) = self.pad_bore(id) else {
                    return rehearse;
                };
                let before = self.facts_before(id)?;
                if self.crossing(id).is_some() {
                    return rehearse;
                }
                return postcondition(before, &steps);
            }
        };
        let Some((along, out)) = self.groove_box(&lathe, id) else {
            return rehearse;
        };
        let Some(after) = lathe.section.grooved(along, out) else {
            return rehearse;
        };
        let before = self.facts_before(id)?;
        if self.crossing(id).is_some() {
            return rehearse;
        }
        postcondition(
            before,
            &[Step::Groove {
                from: lathe.section.turned()?,
                to: after.turned()?,
            }],
        )
    }

    /// Whether a pad stands on nothing: a new body's first solid.
    pub(crate) fn blank(&self, feature: NodeId) -> bool {
        self.facts(feature.key()).contains(&Fact::Blank)
    }

    /// Whether a feature is a solid read from a file: a new body's first.
    pub(crate) fn imported(&self, feature: NodeId) -> bool {
        self.feature_kind(feature) == Ok(FeatureKind::Import)
    }

    /// A boolean's operation and how its two solids lie.
    pub(crate) fn boolean(&self, feature: NodeId) -> Option<(SolidOp, Meeting)> {
        self.facts(feature.key()).iter().find_map(|f| {
            if let Fact::Boolean(op, m) = f {
                Some((*op, *m))
            } else {
                None
            }
        })
    }

    /// A boolean's base and tool: the solids it was made of (`base-of`,
    /// `tool-of`).
    pub fn operands(&self, feature: NodeId) -> Option<(NodeId, NodeId)> {
        let from = |kind: EdgeKind| {
            self.table
                .edges(kind)
                .find(|e| e.to() == feature.key())
                .and_then(|e| match e.from() {
                    Key::Ordered(s) => Some(NodeId(s)),
                    Key::Node(..) => None,
                })
        };
        if self.feature_kind(feature) != Ok(FeatureKind::Boolean) {
            return None;
        }
        Some((from(EdgeKind::BaseOf)?, from(EdgeKind::ToolOf)?))
    }

    /// The solids that end their bodies at `at`: no standing feature rests on
    /// them, and no boolean took them (what a boolean may take).
    pub fn body_tips(&self, at: Cursor) -> Vec<NodeId> {
        let features: Vec<NodeId> = (0..at.index().min(self.table.ordered_len()))
            .map(NodeId)
            .filter(|f| {
                matches!(self.get(*f), Some(HistoryNode::Feature { .. })) && self.stands(*f, at)
            })
            .collect();
        features
            .iter()
            .copied()
            .filter(|f| {
                !features.iter().any(|g| {
                    Order::base(self, *g) == Some(*f)
                        || self.operands(*g).is_some_and(|(_, t)| t == *f)
                })
            })
            .collect()
    }

    /// A boolean's postcondition, from how its two solids lie: apart, a
    /// fuse is both (two solids) and a cut or a common leaves the base or
    /// nothing; one strictly inside the other, a fuse is the outer, a common
    /// the inner, and a cut of a tool inside leaves a void (its faces a
    /// second shell); a prism through the base or into it is the through or
    /// the blind cut of its profile. The rest is the kernel's to say.
    fn boolean_op(&self, id: NodeId) -> Result<Facts, Gap> {
        let rehearse = Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
        let (Some((op, meeting)), Some((base, tool))) = (self.boolean(id), self.operands(id))
        else {
            return Err(Gap::NotModelled);
        };
        let at = before(id);
        let built = |f: NodeId| match self.feature_state(f, at) {
            Some(FeatureState::Built(facts)) => Ok(*facts),
            Some(FeatureState::Unpredicted(gap)) => Err(*gap),
            Some(FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed)
            | None => Err(Gap::BaseNotBuilt),
        };
        let (a, b) = (built(base)?, built(tool)?);
        let both = |shells: u32| -> Result<Facts, Gap> {
            let add = |x: u32, y: u32| x.checked_add(y).ok_or(Gap::Underflow);
            Ok(Facts {
                solids: match op {
                    SolidOp::Fuse => add(a.solids, b.solids)?,
                    SolidOp::Cut | SolidOp::Common => a.solids,
                },
                euler: Euler {
                    vertices: add(a.euler.vertices, b.euler.vertices)?,
                    edges: add(a.euler.edges, b.euler.edges)?,
                    faces: add(a.euler.faces, b.euler.faces)?,
                    loops: add(a.euler.loops, b.euler.loops)?,
                    shells,
                    genus: add(a.euler.genus, b.euler.genus)?,
                },
            })
        };
        let shells = a
            .euler
            .shells
            .checked_add(b.euler.shells)
            .ok_or(Gap::Underflow)?;
        let facts = match (op, meeting) {
            (SolidOp::Fuse, Meeting::Apart) => both(shells)?,
            // a void: the tool's faces turned inward, a second shell
            (SolidOp::Cut, Meeting::Inside) => both(shells)?,
            (SolidOp::Fuse, Meeting::Inside)
            | (SolidOp::Cut, Meeting::Apart)
            | (SolidOp::Common, Meeting::Around) => a,
            (SolidOp::Fuse, Meeting::Around) | (SolidOp::Common, Meeting::Inside) => b,
            (SolidOp::Cut, Meeting::Through | Meeting::Blind) => {
                return self.tool_cut(id, tool, meeting, a);
            }
            (SolidOp::Cut, Meeting::Around)
            | (SolidOp::Common, Meeting::Apart)
            | (_, Meeting::Unknown)
            | (SolidOp::Fuse | SolidOp::Common, Meeting::Through | Meeting::Blind) => {
                return rehearse;
            }
        };
        // what the base held where the tool lies is the base's own pad,
        // unless a cut before crosses the tool's footprint
        if !matches!(meeting, Meeting::Apart) && self.crossing(id).is_some() {
            return rehearse;
        }
        Ok(facts)
    }

    /// A prism tool cut through the base or into it: its pad's profiles cut
    /// as a through or a blind pocket would, a cut before crossing its
    /// footprint the kernel's to say.
    fn tool_cut(
        &self,
        id: NodeId,
        tool: NodeId,
        meeting: Meeting,
        base: Facts,
    ) -> Result<Facts, Gap> {
        let op = match meeting {
            Meeting::Through => Operation::SubtractiveThrough,
            Meeting::Blind => Operation::SubtractiveBlind,
            Meeting::Apart | Meeting::Inside | Meeting::Around | Meeting::Unknown => {
                return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
            }
        };
        let profiles = self.profiles(tool);
        if profiles.is_empty() || profiles.iter().any(|(_, parent)| parent.is_some()) {
            return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
        }
        let steps: Vec<Step> = profiles
            .iter()
            .flat_map(|(shape, _)| {
                [
                    Step::Sweep { shape: *shape, op },
                    Step::Boolean { shape: *shape, op },
                ]
            })
            .collect();
        if self.crossing(id).is_some() {
            return Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase));
        }
        postcondition(base, &steps)
    }

    /// The axis a revolve or a groove turns about.
    pub(crate) fn turn(&self, feature: NodeId) -> Option<TurnAxis> {
        self.facts(feature.key()).iter().find_map(|f| {
            if let Fact::Turn(a) = f {
                Some(*a)
            } else {
                None
            }
        })
    }

    /// A revolve: its one profile turned a full turn about its sketch's x or
    /// y axis, each element sweeping one face by its kind (T4.2): along the
    /// axis off it a cylinder, slanted a cone, square to it an annulus or
    /// from the axis a disc; on the axis nothing. An arc, a slanted line
    /// from the axis (a point), a profile with holes or a revolve onto a
    /// solid is the kernel's to say.
    fn revolution(&self, id: NodeId) -> Result<Facts, Gap> {
        let axis = self.turn(id).ok_or(Gap::NotModelled)?;
        let sketch = self.profile_sketch(id).ok_or(Gap::NoProfile)?;
        match self.profiles_of(sketch).as_slice() {
            [(_, None)] => {}
            [] => return Err(Gap::NoProfile),
            _ => return Err(Gap::ManyProfiles),
        }
        let turned = turned_profile(&self.elements(sketch), axis)?;
        postcondition(self.facts_before(id)?, &[Step::Revolve(turned)])
    }

    /// A pattern: `instances − 1` more copies of what its source added, each
    /// the source's delta (Transform; verified against the kernel,
    /// `cad-freecad/tests/rehearsal.rs`). The copies must be disjoint, and the
    /// source must be the tip, or the copies may meet other features: then the
    /// kernel is asked.
    fn pattern_op(&self, id: NodeId) -> Result<Facts, Gap> {
        let p = self.pattern(id).ok_or(Gap::NotModelled)?;
        if !p.disjoint || Order::base(self, id) != Some(p.source) {
            return Err(Gap::NeedsRehearsal(Reaction::Transform));
        }
        // on a solid of revolution every copy must be what the one it
        // repeats is, judged against the section the same way
        if let Some(lathe) = self.lathe(id) {
            let root = self.cut_root(id);
            let judged = lathe.zip(root).and_then(|(l, r)| {
                let own = self.on_turned(r, r, &l)?;
                (self.on_turned(r, id, &l)? == own).then_some(())
            });
            if judged.is_none() {
                return Err(Gap::NeedsRehearsal(Reaction::Transform));
            }
        }
        let source = self.added_by(p.source, before(id))?;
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
        let before = match self.tip(before(root)) {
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

    /// A fillet or chamfer, by what its edges were judged to be on the
    /// kernel's shape of the solid before it (T5.0): `n` isolated line edges
    /// change the counts by `n` local operations (verified,
    /// `cad-freecad/tests/rehearsal.rs`); a chamfer round one planar face,
    /// or a fillet round both ends of a prism's sides, by its loops
    /// (REG-A1, REG-A3); a chamfer of a hole's rim by the rim (REG-A2).
    /// Each apart from every earlier cut and dress-up, by footprint and by
    /// the faces it touches (cad-core-007 ruling 1), the rim's own cut
    /// aside. Anything else (a circle not a rim, edges that meet otherwise,
    /// an edge ending on a face an earlier cut or dress-up made) is the
    /// kernel's to say.
    fn local_op(&self, id: NodeId) -> Result<Facts, Gap> {
        let reference = self.feature_edges(id).ok_or(Gap::NotModelled)?;
        let set = match self.resolution(reference) {
            Some(Resolution::Resolved(set)) => set,
            Some(Resolution::Pending(_)) => return Err(Gap::NeedsValue),
            Some(Resolution::Ambiguous(_) | Resolution::Lost(_)) | None => {
                return Err(Gap::NeedsReference);
            }
        };
        let rehearse = Err(Gap::NeedsRehearsal(Reaction::LocalOperation));
        let kind = self.feature_kind(id).map_err(|_| Gap::NotModelled)?;
        let step = match self.dressed(id) {
            Some(Dressed::Isolated) => {
                let lines: Vec<(crate::topology::Vec3, crate::topology::Vec3)> = set
                    .edges
                    .iter()
                    .filter_map(|e| match e.curve {
                        Curve::Line { from, to } => Some((from, to)),
                        Curve::Circle { .. } | Curve::Other => None,
                    })
                    .collect();
                let meet =
                    |a: &(crate::topology::Vec3, crate::topology::Vec3),
                     b: &(crate::topology::Vec3, crate::topology::Vec3)| {
                        near3(a.0, b.0) || near3(a.0, b.1) || near3(a.1, b.0) || near3(a.1, b.1)
                    };
                let isolated = lines.len() == set.edges.len()
                    && lines
                        .iter()
                        .enumerate()
                        .all(|(i, a)| lines.iter().skip(i.saturating_add(1)).all(|b| !meet(a, b)));
                if !isolated || lines.is_empty() {
                    return rehearse;
                }
                let edges = u32::try_from(lines.len()).map_err(|_| Gap::Underflow)?;
                Step::LocalOp { edges }
            }
            // the classes the register's v0.2 found and the owner ruled:
            // a chamfer round one face, a fillet round both ends of the sides
            Some(Dressed::Loops { loops, edges })
                if matches!(
                    (kind, loops),
                    (FeatureKind::Chamfer, 1) | (FeatureKind::Fillet, 2)
                ) && usize::try_from(edges).ok() == Some(set.edges.len()) =>
            {
                Step::Loops { edges }
            }
            // the rim of the cut it is written round (`around`), apart from
            // every other cut and dress-up before it
            Some(Dressed::Rim) if kind == FeatureKind::Chamfer && set.edges.len() == 1 => {
                let Some(RefExpr::Around(cut)) = self.ref_expr(reference) else {
                    return rehearse;
                };
                if !self.is_cut(cut) || self.crossing_past(id, &[cut]).is_some() {
                    return rehearse;
                }
                return postcondition(self.facts_before(id)?, &[Step::Rim]);
            }
            // a pad's sides after its top was chamfered round (REG-A2 of
            // register v0.3): every dress-up the round meets that chamfer,
            // predicted, and every earlier cut apart from the edges
            Some(Dressed::OnBevels { edges })
                if kind == FeatureKind::Fillet
                    && usize::try_from(edges).ok() == Some(set.edges.len()) =>
            {
                let mut met = self.crossings(id, &[]).peekable();
                met.peek()
                    .ok_or(Gap::NeedsRehearsal(Reaction::LocalOperation))?;
                let bevels = met.all(|f| {
                    self.feature_kind(f) == Ok(FeatureKind::Chamfer)
                        && matches!(self.dressed(f), Some(Dressed::Loops { loops: 1, .. }))
                        && self.postcondition(f).is_ok()
                });
                if !bevels {
                    return rehearse;
                }
                return postcondition(self.facts_before(id)?, &[Step::OnBevels { edges }]);
            }
            Some(
                Dressed::Loops { .. }
                | Dressed::Rim
                | Dressed::OnBevels { .. }
                | Dressed::OnEarlier
                | Dressed::Other,
            )
            | None => return rehearse,
        };
        if self.crossing(id).is_some() {
            return rehearse;
        }
        postcondition(self.facts_before(id)?, &[step])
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
        match self.node(id)? {
            HistoryNode::Feature { .. } => {
                self.table.record_fact(id.key(), Fact::State(state));
                Ok(checked)
            }
            HistoryNode::Sketch { .. } => Err(BoardError::NotAFeature(id)),
        }
    }

    fn node(&self, id: NodeId) -> Result<&HistoryNode, BoardError> {
        self.get(id).ok_or(BoardError::UnknownNode(id))
    }

    /// The fact an oracle realises of a feature the kernel built, `facts`
    /// its counts, typed for the board (cad-core-001 ruling 1): on the
    /// feature's node, of the oracle's tier; refused for a node that is not
    /// a feature, or counts that do not balance.
    pub fn built_fact(&self, id: NodeId, facts: Facts) -> Result<(Key, Fact), BoardError> {
        self.feature_kind(id)?;
        let ledger = facts.euler.check();
        if ledger != Ledger::Balanced {
            return Err(BoardError::EulerLedger { node: id, ledger });
        }
        Ok((id.key(), Fact::State(FeatureState::Built(facts))))
    }

    /// The counts a fact an oracle realised says a feature was built with;
    /// `None` for any other fact.
    pub fn built_counts(fact: &Fact) -> Option<Facts> {
        if let Fact::State(FeatureState::Built(facts)) = fact {
            Some(*facts)
        } else {
            None
        }
    }

    /// Whether a step is of a class the register found undecided at the
    /// intent tier, so rehearsal plays it last (REG-D1; `FeatureKind::undecided`).
    pub fn undecided(&self, step: NodeId) -> bool {
        self.feature_kind(step).is_ok_and(FeatureKind::undecided)
    }

    pub(crate) fn feature_kind(&self, id: NodeId) -> Result<FeatureKind, BoardError> {
        match self.node(id)? {
            HistoryNode::Feature { kind, .. } => Ok(*kind),
            HistoryNode::Sketch { .. } => Err(BoardError::NotAFeature(id)),
        }
    }

    /// The nodes of the history, in order.
    pub(crate) fn history(&self) -> impl Iterator<Item = (NodeId, &HistoryNode)> + '_ {
        (0..self.table.ordered_len()).filter_map(|i| Some((NodeId(i), self.get(NodeId(i))?)))
    }

    pub fn find(&self, name: &str) -> Option<NodeId> {
        self.history()
            .find(|(_, n)| n.name() == name)
            .map(|(id, _)| id)
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub(crate) fn node_named(&self, name: &str) -> Result<NodeId, BoardError> {
        self.find(name)
            .ok_or_else(|| BoardError::NoSuchName(name.to_owned()))
    }

    /// A sketch's DoF ledger as counted from its geometry and constraints.
    pub fn sketch_dof(&self, id: NodeId) -> Option<SketchDof> {
        match self.get(id)? {
            HistoryNode::Sketch { dof, .. } => Some(*dof),
            HistoryNode::Feature { .. } => None,
        }
    }

    /// The label of a node.
    pub fn label(&self, id: NodeId) -> Option<&str> {
        self.get(id).map(HistoryNode::name)
    }

    /// Node names in history order.
    pub fn names(&self) -> Vec<&str> {
        self.history().map(|(_, n)| n.name()).collect()
    }

    pub fn cursor_after(&self, name: &str) -> Option<Cursor> {
        self.find(name).map(after)
    }

    /// A sketch's state at the cursor; `None` if it is not a sketch or not yet in the history.
    pub fn sketch_state(&self, id: NodeId, at: Cursor) -> Option<SketchState> {
        if !self.visible(id, at) {
            return None;
        }
        match self.get(id)? {
            HistoryNode::Sketch { dof, .. } => {
                let solver_dof = self.facts(id.key()).iter().find_map(|f| {
                    if let Fact::Solved(n) = f {
                        Some(n)
                    } else {
                        None
                    }
                });
                let consumed = self.table.edges(EdgeKind::ProfileOf).any(|e| {
                    e.from() == id.key()
                        && matches!(e.to(), Key::Ordered(f) if self.visible(NodeId(f), at))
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
            HistoryNode::Feature { .. } => None,
        }
    }

    pub fn feature_state(&self, id: NodeId, at: Cursor) -> Option<&FeatureState> {
        if !self.visible(id, at) {
            return None;
        }
        match self.get(id)? {
            HistoryNode::Feature { .. } => Some(
                self.facts(id.key())
                    .iter()
                    .find_map(|f| {
                        if let Fact::State(s) = f {
                            Some(s)
                        } else {
                            None
                        }
                    })
                    .unwrap_or(&FeatureState::Declared),
            ),
            HistoryNode::Sketch { .. } => None,
        }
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

    /// The solid a word acts on at the cursor: the predicted one; or one whose
    /// counts wait on a value not given (Law 12), which a word may still act on
    /// and is then an open question too; or one the rules cannot decide and
    /// the kernel settles (Law 14), which a word acts on and waits with it
    /// (cad-asm-007 ruling 7).
    fn acted_on(&self, at: Cursor) -> Option<NodeId> {
        self.solid(at).map(|(tip, _)| tip).or_else(|| {
            self.base_gap(at)
                .is_some_and(|g| g == Gap::NeedsValue || undecided(g))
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
        (0..at.index().min(self.table.ordered_len()))
            .rev()
            .map(NodeId)
            .find(|id| self.sketch_state(*id, at) == Some(SketchState::FullyConstrained))
    }

    /// A resolved edge reference whose producer exists at the cursor.
    fn edge_reference(&self, at: Cursor) -> Option<NodeId> {
        // a semantic reference made at this tip that has not been refused
        if let Some(r) = self.iter::<RefId>().into_iter().find_map(|id| {
            let r = self.get(id)?;
            (r.expr.kind() == TopologyKind::Edge
                && r.at <= at
                && self.tip(r.at) == self.tip(at)
                && !matches!(
                    self.resolution(id),
                    Some(Resolution::Ambiguous(_) | Resolution::Lost(_))
                ))
            .then_some(r)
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

    /// A word that needs a node of a kind on the board: legal once there is one.
    fn some<H: Handle<Cad>>(&self, why: Why) -> Verdict {
        if self.iter::<H>().is_empty() {
            Verdict::Illegal(why)
        } else {
            Verdict::Legal {
                depends_on: Vec::new(),
            }
        }
    }

    /// A word that names a face of a sweep: legal where a sweep stands at
    /// the cursor, resting on those `has` says have the face (the board
    /// telling a move generator which faces exist, cad-core-000 ruling 4).
    fn faces(&self, at: Cursor, has: impl Fn(NodeId) -> bool) -> Verdict {
        let swept: Vec<NodeId> = (0..at.index().min(self.table.ordered_len()))
            .map(NodeId)
            .filter(|f| self.stands(*f, at) && self.feature_kind(*f).is_ok_and(sweeps))
            .collect();
        // with no sweep, a placeholder part's faces or a projection group's
        // views are what the word names (`spindle front-of`, `views top-of`)
        if swept.is_empty() {
            return if self.iter::<PartId>().is_empty() && self.iter::<GroupId>().is_empty() {
                Verdict::Illegal(Why::NoFace)
            } else {
                Verdict::Legal {
                    depends_on: Vec::new(),
                }
            };
        }
        Verdict::Legal {
            depends_on: swept.into_iter().filter(|f| has(*f)).collect(),
        }
    }

    /// The features standing at the cursor whose faces a word may name by
    /// the sketch element they were swept or turned from (`face-of`).
    fn faced(&self, at: Cursor) -> Vec<NodeId> {
        (0..at.index().min(self.table.ordered_len()))
            .map(NodeId)
            .filter(|f| {
                self.stands(*f, at)
                    && self.feature_kind(*f).is_ok_and(|k| {
                        matches!(
                            k,
                            FeatureKind::Pad
                                | FeatureKind::Pocket
                                | FeatureKind::Revolve
                                | FeatureKind::Groove
                                | FeatureKind::Import
                        )
                    })
            })
            .collect()
    }

    /// A sweep made from nothing: its start face is a face of the solid (a
    /// pad onto a solid fuses its start into the face below, the kernel's to
    /// say).
    fn made_from_nothing(&self, f: NodeId) -> bool {
        self.tip(before(f)).is_none()
    }

    /// A sweep of one four-sided outline drawn square to z: its walls face
    /// front, back, left and right.
    fn squared(&self, f: NodeId) -> bool {
        let Some(sketch) = self.profile_sketch(f) else {
            return false;
        };
        let profiles = self.profiles_of(sketch);
        let square_to_z = self
            .frame(sketch)
            .is_some_and(|fr| (fr.n()[2].abs() - 1.0).abs() < crate::topology::TOL);
        square_to_z
            && matches!(
                profiles.as_slice(),
                [(ProfileShape::Polygon { sides: 4 }, None)]
            )
    }

    /// A word's contract evaluated at the cursor (`Moves::verdict`).
    fn word_verdict(&self, word: Word, at: Cursor) -> Verdict {
        let legal = |depends_on: Vec<NodeId>| Verdict::Legal { depends_on };
        match word {
            Word::Sketch => legal(vec![]),
            Word::Pad => match self.free_profile(at) {
                Some(p) => legal(vec![p]),
                None => Verdict::Illegal(Why::NoFreeProfile),
            },
            // a file read: nothing on the board before it is needed
            Word::Import => legal(vec![]),
            Word::Revolve | Word::Blank => match self.free_profile(at) {
                Some(p) => legal(vec![p]),
                None => Verdict::Illegal(Why::NoFreeProfile),
            },
            // two solids each at the end of its body
            Word::Fuse | Word::Cut | Word::Common => {
                let tips = self.body_tips(at);
                if tips.len() >= 2 {
                    legal(tips)
                } else {
                    Verdict::Illegal(Why::NoSolid)
                }
            }
            Word::FilletOf => {
                let dressed: Vec<NodeId> = (0..at.index().min(self.table.ordered_len()))
                    .map(NodeId)
                    .filter(|f| {
                        self.stands(*f, at)
                            && self.feature_kind(*f).is_ok_and(|k| {
                                matches!(k, FeatureKind::Fillet | FeatureKind::Chamfer)
                            })
                    })
                    .collect();
                if dressed.is_empty() {
                    Verdict::Illegal(Why::NoFace)
                } else {
                    legal(dressed)
                }
            }
            Word::FloorOf => {
                let blind: Vec<NodeId> = (0..at.index().min(self.table.ordered_len()))
                    .map(NodeId)
                    .filter(|f| self.stands(*f, at) && self.floored(*f))
                    .collect();
                if blind.is_empty() {
                    Verdict::Illegal(Why::NoFace)
                } else {
                    legal(blind)
                }
            }
            // a name for faces of an import, and only of one
            Word::Adopt => {
                let read: Vec<NodeId> = (0..at.index().min(self.table.ordered_len()))
                    .map(NodeId)
                    .filter(|f| self.stands(*f, at) && self.imported(*f))
                    .collect();
                if read.is_empty() {
                    Verdict::Illegal(Why::NoFace)
                } else {
                    legal(read)
                }
            }
            Word::FaceOf | Word::FacesOf => {
                let swept = self.faced(at);
                if swept.is_empty() {
                    Verdict::Illegal(Why::NoFace)
                } else {
                    legal(swept)
                }
            }
            Word::Pocket | Word::Groove => match (self.acted_on(at), self.free_profile(at)) {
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
            // the phrase before it names the edges (`… edges-of … fillet`):
            // the reference is checked as it is made, and where one is already
            // made at this tip the verdict rests on it too
            Word::Fillet | Word::Chamfer => match self.acted_on(at) {
                None => Verdict::Illegal(self.no_solid(at)),
                Some(tip) => legal(
                    std::iter::once(tip)
                        .chain(self.edge_reference(at))
                        .collect(),
                ),
            },
            Word::EdgesOf
            | Word::Vertical
            | Word::Horizontal
            | Word::RidgesOf
            | Word::Between
            | Word::Union
            | Word::Nearest
            | Word::Largest
            | Word::Smallest
            | Word::Cylinders
            | Word::Planes
            | Word::OfDiameter
            | Word::From => match self.acted_on(at) {
                Some(tip) => legal(vec![tip]),
                None if !self.iter::<PartId>().is_empty() => legal(vec![]),
                None => Verdict::Illegal(self.no_solid(at)),
            },
            // a face of a sweep: legal wherever a sweep is (a reference that
            // finds nothing is Lost when it is resolved, Law 10, never refused
            // here), resting on the sweeps known to have that face
            Word::TopOf | Word::SidesOf | Word::CentreOf => self.faces(at, |_| true),
            // a datum plane on a face named before it: legal wherever a face
            // is named, a turned part's (a groove's wall) as a pad's, before
            // the kernel speaks (T6.6, cad-core-005 OQ6); whether the face is
            // planar is the datum's own check
            Word::PlaneAt | Word::MidPlane => match self.faced(at).as_slice() {
                [] => self.faces(at, |_| true),
                faced => legal(faced.to_vec()),
            },
            Word::BottomOf => self.faces(at, |f| self.made_from_nothing(f)),
            Word::FrontOf | Word::BackOf | Word::LeftOf | Word::RightOf => {
                self.faces(at, |f| self.squared(f))
            }
            Word::WallsOf | Word::Around => {
                let cut: Vec<NodeId> = (0..at.index().min(self.table.ordered_len()))
                    .map(NodeId)
                    .filter(|f| self.stands(*f, at) && self.cut_root(*f).is_some())
                    .collect();
                if cut.is_empty() {
                    Verdict::Illegal(Why::NoCut)
                } else {
                    legal(cut)
                }
            }
            Word::AxisThrough | Word::Sheet | Word::Tbd | Word::Part => legal(vec![]),
            Word::Expose => match self.tip(at) {
                Some(tip) => legal(vec![tip]),
                None if !self.iter::<PartId>().is_empty() => legal(vec![]),
                None => Verdict::Illegal(Why::NoSolid),
            },
            Word::View | Word::Views => match (self.iter::<SheetId>().is_empty(), self.tip(at)) {
                (true, _) => Verdict::Illegal(Why::NoSheet),
                (false, Some(tip)) => legal(vec![tip]),
                (false, None) if !self.iter::<InstanceId>().is_empty() => legal(vec![]),
                (false, None) => Verdict::Illegal(Why::NoSolid),
            },
            Word::SectionView | Word::Dimension => self.some::<ViewId>(Why::NoView),
            Word::Export => match (self.iter::<SheetId>().is_empty(), self.tip(at)) {
                (_, Some(tip)) => legal(vec![tip]),
                (false, None) => legal(vec![]),
                (true, None) => Verdict::Illegal(Why::NoSolid),
            },
            Word::Instance => self.some::<PartId>(Why::NoPart),
            Word::Place | Word::Interface | Word::Mate | Word::Ground | Word::Assembly => {
                self.some::<InstanceId>(Why::NoInstance)
            }
            Word::Bom => match (
                self.iter::<InstanceId>().is_empty(),
                self.iter::<crate::bom::BomId>().is_empty(),
            ) {
                (true, _) => Verdict::Illegal(Why::NoInstance),
                (false, false) => Verdict::Illegal(Why::OneBom),
                (false, true) => legal(vec![]),
            },
            // its item may be given or the bill's (`:item auto`, which needs one)
            Word::Balloon => match (
                self.iter::<InstanceId>().is_empty(),
                self.iter::<ViewId>().is_empty(),
            ) {
                (true, _) => Verdict::Illegal(Why::NoInstance),
                (false, true) => Verdict::Illegal(Why::NoView),
                (false, false) => legal(vec![]),
            },
            Word::BomTable => match (
                self.iter::<crate::bom::BomId>().is_empty(),
                self.iter::<SheetId>().is_empty(),
            ) {
                (true, _) => Verdict::Illegal(Why::NoBom),
                (false, true) => Verdict::Illegal(Why::NoSheet),
                (false, false) => legal(vec![]),
            },
        }
    }
}

/// The board holds the core's one table of CAD's schema.
impl Holds<Cad> for Board {
    type Error = BoardError;

    fn table(&self) -> &Table {
        &self.table
    }

    fn table_mut(&mut self) -> &mut Table {
        &mut self.table
    }

    fn does_not_resolve() -> BoardError {
        BoardError::DoesNotResolve
    }

    /// A fillet or chamfer `references-edge` the reference it works on; a
    /// node `references-face` the faces it is drawn on or placed by.
    fn admit_edge(&self, kind: EdgeKind, from: Key, _: Key) -> Result<(), BoardError> {
        if kind == EdgeKind::ReferencesEdge
            && let Key::Ordered(f) = from
        {
            self.feature_kind(NodeId(f))?;
        }
        Ok(())
    }
}

/// The feature history is the board's order: a feature stands at the tip
/// unless it is suppressed; a feature is built on the tip before it, a
/// sketch on nothing; a reference was made at its cursor.
impl Order<Cad> for Board {
    type Step = NodeId;
    type State = NodeState;

    fn state_at(&self, step: NodeId, at: Cursor) -> Option<NodeState> {
        match self.get(step)? {
            HistoryNode::Sketch { .. } => self.sketch_state(step, at).map(NodeState::Sketch),
            HistoryNode::Feature { .. } => self
                .feature_state(step, at)
                .cloned()
                .map(NodeState::Feature),
        }
    }

    fn stands(&self, step: NodeId, at: Cursor) -> bool {
        match self.feature_state(step, at) {
            Some(FeatureState::Suppressed) | None => false,
            Some(
                FeatureState::Declared
                | FeatureState::Built(_)
                | FeatureState::Unpredicted(_)
                | FeatureState::Failed(_),
            ) => true,
        }
    }

    /// What a feature is built on: the tip before it; nothing for a
    /// blank, which starts a body; a boolean's own base, which it names.
    fn base(&self, step: NodeId) -> Option<NodeId> {
        match self.get(step)? {
            HistoryNode::Sketch { .. } => None,
            HistoryNode::Feature { .. } if self.blank(step) || self.imported(step) => None,
            HistoryNode::Feature { .. } => match self.operands(step) {
                Some((base, _)) => Some(base),
                None => self.tip(before(step)),
            },
        }
    }

    fn made_at(&self, key: Key) -> Option<Cursor> {
        match key {
            Key::Node(NodeKind::Reference, r) => self.ref_at(RefId(r)),
            Key::Node(..) | Key::Ordered(_) => None,
        }
    }
}

/// The words the board rules on, and their preconditions (the checker asks
/// the same verdict).
impl Moves<Cad> for Board {
    type Word = Word;
    type Why = Why;

    const WORDS: &'static [Word] = &Word::ALL;

    fn verdict(&self, word: Word, at: Cursor) -> Verdict {
        self.word_verdict(word, at)
    }

    /// The words legal at the cursor, those of a class the register found
    /// undecided after the rest, each group in the lexicon's order (REG-D1).
    fn legal_moves(&self, at: Cursor) -> Vec<(Word, Vec<NodeId>)> {
        let mut moves: Vec<(Word, Vec<NodeId>)> = self
            .moves(at)
            .into_iter()
            .filter_map(|(w, v)| match v {
                Verdict::Legal { depends_on } => Some((w, depends_on)),
                Verdict::Illegal(_) => None,
            })
            .collect();
        moves.sort_by_key(|(w, _)| w.makes().is_some_and(FeatureKind::undecided));
        moves
    }
}

/// The per-layer calls the tests were written against, each a thin shim
/// over the table's operations (test builds and the `test-fixtures` feature
/// only: never public surface, AGENTS rule 14). The library goes through the
/// table itself.
#[cfg(any(test, feature = "test-fixtures"))]
impl Board {
    /// Add a profile to a sketch: the first is the outline, each later one a
    /// hole in it.
    pub fn add_profile(&mut self, id: NodeId, shape: ProfileShape) -> Result<(), BoardError> {
        let hole_in = (!self.profiles_of(id).is_empty()).then_some(0);
        self.record_fact(id, NodeFact::Profile { shape, hole_in })
    }

    /// Add an element to a sketch, as the checker records one (T4.2).
    pub fn add_element(
        &mut self,
        id: NodeId,
        element: crate::element::SketchElement,
    ) -> Result<(), BoardError> {
        self.record_fact(id, NodeFact::Element(element))
    }

    pub fn set_frame(&mut self, sketch: NodeId, frame: Frame) -> Result<(), BoardError> {
        self.record_fact(sketch, NodeFact::Frame(frame))
    }

    pub fn set_footprint(&mut self, cut: NodeId, footprint: Footprint) -> Result<(), BoardError> {
        self.record_fact(cut, NodeFact::Footprint(footprint))
    }

    pub fn set_feature_edges(&mut self, feature: NodeId, edges: RefId) -> Result<(), BoardError> {
        self.link(EdgeKind::ReferencesEdge, feature, edges)
    }

    pub fn add_ref(&mut self, expr: RefExpr, at: Cursor) -> Result<RefId, BoardError> {
        self.add(Reference::new(expr, at))
    }

    pub fn record_resolution(
        &mut self,
        id: RefId,
        resolution: Resolution<ElementSet>,
    ) -> Result<(), BoardError> {
        self.set_resolution(id, resolution)
    }

    pub fn refs(&self) -> Vec<RefId> {
        self.iter()
    }

    pub fn ref_resolution(&self, id: RefId) -> Option<&Resolution<ElementSet>> {
        self.resolution(id)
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

    pub fn add_sheet(
        &mut self,
        name: impl Into<String>,
        size: crate::drawing::SheetSize,
    ) -> SheetId {
        SheetId(
            self.table
                .add(Record::Sheet(crate::drawing::Sheet::new(name, size)))
                .index(),
        )
    }

    pub fn sheets(&self) -> Vec<SheetId> {
        self.iter()
    }

    pub fn sheet(&self, id: SheetId) -> Option<&crate::drawing::Sheet> {
        self.get(id)
    }

    pub fn add_view(&mut self, view: View) -> Result<ViewId, BoardError> {
        self.add(view)
    }

    pub fn views(&self) -> Vec<ViewId> {
        self.iter()
    }

    pub fn view(&self, id: ViewId) -> Option<&View> {
        self.get(id)
    }

    pub fn view_groups(&self) -> Vec<GroupId> {
        self.iter()
    }

    pub fn view_group(&self, id: GroupId) -> Option<&ViewGroup> {
        self.get(id)
    }

    pub fn record_view_geometry(
        &mut self,
        id: ViewId,
        geometry: ViewGeometry,
    ) -> Result<(), BoardError> {
        self.record_fact(id, geometry)
    }

    pub fn add_dimension(
        &mut self,
        name: impl Into<String>,
        view: ViewId,
        measure: impl Into<crate::drawing::Measure>,
        offset: Option<(f64, f64)>,
        reference: RefId,
    ) -> Result<DimensionId, BoardError> {
        self.add(crate::drawing::Dimension::new(
            name, view, measure, offset, reference,
        ))
    }

    pub fn dimensions(&self) -> Vec<DimensionId> {
        self.iter()
    }

    pub fn record_dimension_resolution(
        &mut self,
        id: DimensionId,
        resolution: Resolution<crate::drawing::InView>,
    ) -> Result<(), BoardError> {
        self.set_resolution(id, resolution)
    }

    pub fn record_dimension_stub(
        &mut self,
        id: DimensionId,
        at: [[f64; 2]; 2],
    ) -> Result<(), BoardError> {
        self.record_fact(id, DimensionFact::Stub(at))
    }

    pub fn record_dimension_value(
        &mut self,
        id: DimensionId,
        measured: f64,
    ) -> Result<(), BoardError> {
        self.record_fact(id, DimensionFact::Value(measured))
    }

    pub fn add_part(&mut self, part: crate::assembly::Part) -> PartId {
        PartId(self.table.add(Record::Part(part)).index())
    }

    pub fn parts(&self) -> Vec<PartId> {
        self.iter()
    }

    pub fn part(&self, id: PartId) -> Option<&crate::assembly::Part> {
        self.get(id)
    }

    pub fn add_instance(
        &mut self,
        name: impl Into<String>,
        part: PartId,
    ) -> Result<InstanceId, BoardError> {
        self.add(crate::assembly::Instance::new(name, part))
    }

    pub fn instance(&self, id: InstanceId) -> Option<&crate::assembly::Instance> {
        self.get(id)
    }

    pub fn instances(&self) -> Vec<InstanceId> {
        self.iter()
    }

    pub fn interfaces(&self) -> Vec<InterfaceId> {
        self.iter()
    }

    pub fn exports(&self) -> Vec<&Export> {
        self.iter::<crate::drawing::ExportId>()
            .into_iter()
            .filter_map(|e| self.get(e))
            .collect()
    }

    pub fn datums(&self) -> Vec<DatumId> {
        self.iter()
    }

    pub fn datum_name(&self, id: DatumId) -> Option<&str> {
        self.get(id).map(crate::datum::Datum::name)
    }

    pub fn datum_from(&self, id: DatumId) -> Option<RefId> {
        self.get(id).and_then(crate::datum::Datum::from)
    }

    pub fn datum_geometry(&self, id: DatumId) -> Option<&Resolution<Frame>> {
        self.resolution(id)
    }
}
