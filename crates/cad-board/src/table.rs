//! The board's schema for mechanical design (AGENTS rule 16; V&S DAG
//! requirements, rows 1 and 3): the kinds of node the core's one table holds
//! (the row tag), the record each kind is declared with, the facts recorded
//! on a node after it was made (each of its tier), what a node resolves to,
//! and the typed handles that reach them. The storage, the six operations
//! and the queries over dependence and the order are `board-core`'s.
//!
//! The layer modules keep their record types, deltas and checks; none owns
//! storage. A node is reached through a typed handle: the handle's type
//! names the kind, so `get` hands back the layer's own record.

use std::convert::Infallible;

use board_core::api as core;
use board_core::api::Tier;

use crate::assembly::Placement;
use crate::assembly::{Instance, Part};
use crate::balloon::{Balloon, BomTable};
use crate::board::{Board, BoardError, Cursor, FeatureState, NodeId};
use crate::bom::Bom;
use crate::choice::ChoicePoint;
use crate::datum::Datum;
use crate::delta::ProfileShape;
use crate::drawing::{
    Dimension, Export, InView, Sheet, Stub, TitleBlock, View, ViewGeometry, ViewGroup, ViewId,
};
use crate::footprint::Footprint;
use crate::frame::Frame;
use crate::interface::{Interface, Mismatch};
use crate::kinds::{EdgeKind, FeatureKind};
use crate::ledger::SketchDof;
use crate::mate::Mate;
use crate::operand::{Cut, Dressed, Pattern};
use crate::reference::{Query, Resolution};
use crate::select::{ElementSet, RefExpr, RefId};

/// The kinds of node the board holds, one per record type: the core's row
/// tag for CAD.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NodeKind {
    Sketch,
    Feature,
    Reference,
    Datum,
    Interface,
    Sheet,
    ViewGroup,
    View,
    Dimension,
    Export,
    Part,
    Instance,
    Mate,
    Choice,
    Bom,
    Balloon,
    BomTable,
    Mark,
    Expansion,
    Adopted,
}

/// Sketches and features are numbered by their place in the history (the
/// order); every other kind by its place among the nodes of its kind.
impl core::Kind for NodeKind {
    fn ordered(self) -> bool {
        match self {
            NodeKind::Sketch | NodeKind::Feature => true,
            NodeKind::Reference
            | NodeKind::Datum
            | NodeKind::Interface
            | NodeKind::Sheet
            | NodeKind::ViewGroup
            | NodeKind::View
            | NodeKind::Dimension
            | NodeKind::Export
            | NodeKind::Part
            | NodeKind::Instance
            | NodeKind::Mate
            | NodeKind::Choice
            | NodeKind::Bom
            | NodeKind::Balloon
            | NodeKind::BomTable
            | NodeKind::Mark
            | NodeKind::Expansion
            | NodeKind::Adopted => false,
        }
    }
}

/// The board's schema: CAD's kinds, records, facts, resolutions and edges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cad;

impl core::Schema for Cad {
    type Kind = NodeKind;
    type Record = Record;
    type Fact = Fact;
    type Resolved = Resolved;
    type EdgeKind = EdgeKind;
}

/// A row of the table, by the place its handle numbers.
pub(crate) type Key = core::Key<NodeKind>;

/// The one table, of CAD's schema.
pub(crate) type Table = core::Table<Cad>;

/// A node of the history as it was declared: a sketch whose geometry and
/// constraints add up to `dof`, or a feature of a kind.
#[derive(Clone, Debug, PartialEq)]
pub enum HistoryNode {
    Sketch { name: String, dof: SketchDof },
    Feature { name: String, kind: FeatureKind },
}

impl HistoryNode {
    pub(crate) fn name(&self) -> &str {
        match self {
            HistoryNode::Sketch { name, .. } | HistoryNode::Feature { name, .. } => name,
        }
    }
}

/// A semantic reference as it was made: what it asks, at which cursor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reference {
    pub(crate) expr: RefExpr,
    pub(crate) at: Cursor,
}

impl Reference {
    pub fn new(expr: RefExpr, at: Cursor) -> Reference {
        Reference { expr, at }
    }

    /// Where it was made.
    pub fn at(&self) -> Cursor {
        self.at
    }
}

/// What a row holds: the record its layer declared. Reached only through
/// the typed handles (not re-exported).
#[derive(Clone, Debug, PartialEq)]
pub enum Record {
    History(HistoryNode),
    Reference(Reference),
    Datum(Datum),
    Interface(Interface),
    Sheet(Sheet),
    ViewGroup(ViewGroup),
    View(View),
    Dimension(Dimension),
    Export(Export),
    Part(Part),
    Instance(Instance),
    Mate(Mate),
    Choice(ChoicePoint),
    Bom(Bom),
    Balloon(Balloon),
    BomTable(BomTable),
    Mark(crate::mark::Mark),
    Expansion(crate::expansion::Expansion),
    Adopted(crate::adopt::Adopted),
}

impl core::Record for Record {
    type Kind = NodeKind;

    fn kind(&self) -> NodeKind {
        match self {
            Record::History(HistoryNode::Sketch { .. }) => NodeKind::Sketch,
            Record::History(HistoryNode::Feature { .. }) => NodeKind::Feature,
            Record::Reference(_) => NodeKind::Reference,
            Record::Datum(_) => NodeKind::Datum,
            Record::Interface(_) => NodeKind::Interface,
            Record::Sheet(_) => NodeKind::Sheet,
            Record::ViewGroup(_) => NodeKind::ViewGroup,
            Record::View(_) => NodeKind::View,
            Record::Dimension(_) => NodeKind::Dimension,
            Record::Export(_) => NodeKind::Export,
            Record::Part(_) => NodeKind::Part,
            Record::Instance(_) => NodeKind::Instance,
            Record::Mate(_) => NodeKind::Mate,
            Record::Choice(_) => NodeKind::Choice,
            Record::Bom(_) => NodeKind::Bom,
            Record::Balloon(_) => NodeKind::Balloon,
            Record::BomTable(_) => NodeKind::BomTable,
            Record::Mark(_) => NodeKind::Mark,
            Record::Expansion(_) => NodeKind::Expansion,
            Record::Adopted(_) => NodeKind::Adopted,
        }
    }
}

/// A fact recorded on a node after it was made: by the source (a sketch's
/// profiles, a pocket's depth, a sheet's title block, where an instance is)
/// or by an oracle (a solver's freedom, a feature's built state, what a view
/// shows). One of each, but profiles, which accumulate in order. Recorded
/// only through the typed handles' checks (not re-exported).
#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    /// A profile of a sketch, with the one it is a hole in.
    Profile(ProfileShape, Option<usize>),
    /// An element of a sketch, in the order made.
    Element(crate::element::SketchElement),
    Solved(i64),
    State(FeatureState),
    Cut(Cut),
    /// What a dress-up's edges are, judged on the kernel's shape (T5.0).
    Dressed(Dressed),
    /// A pad standing on a face of the one pad before it, its outline
    /// strictly inside that face (REG-A4, T5.0).
    Boss,
    /// A cut or a pad judged clear on the kernel's shape (T5.1).
    Clear,
    Pattern(Pattern),
    /// The axis a revolve or a groove turns about.
    Turn(crate::operand::TurnAxis),
    Frame(Frame),
    Footprint(Footprint),
    /// The node holds a value not yet given (Law 12).
    Pending(Query),
    /// A pad on nothing: a new body's first solid (T4.3).
    Blank,
    /// A boolean's operation, and how its two solids lie (T4.3).
    Boolean(crate::operand::SolidOp, crate::operand::Meeting),
    /// An import's file, by the content hash of what was read (T4.3).
    Imported(board_core::api::Hash),
    /// What checking an interface against its resolution found; `None` once
    /// it is resolved again.
    Check(Option<Result<(), Mismatch>>),
    Geometry(ViewGeometry),
    /// The value the kernel shows for a dimension, once read back and agreed;
    /// `None` once it is resolved again elsewhere.
    Measured(Option<f64>),
    Stub(Stub),
    TitleBlock(TitleBlock),
    Placement(Placement),
    /// The instance is fixed where it is (`ground`).
    Ground,
    /// Where the mate solver placed the instance.
    Placed(Placement),
    /// The range its one freedom travels, from and to, in the freedom's
    /// unit (mm along a slide, degrees about a turn): `place :travel` (M4).
    Travel([f64; 2]),
    /// A point of a section's cut plane, placed after its word: a plane
    /// from an instance's interface, once the mates have placed it (T5.0).
    SectionPlane(crate::topology::Vec3),
    /// The views a projection group laid out.
    Items(Vec<ViewId>),
    /// The alternative a choice point was settled by.
    Settled(usize),
    /// Where the board placed a balloon: its leader's tip and its bubble.
    BalloonPlaced([f64; 2], [f64; 2], Option<crate::topology::ElementName>),
    /// Where the kernel reports a balloon, held against where it was placed.
    BalloonReported([f64; 2], [f64; 2]),
}

impl core::Fact for Fact {
    type Record = Record;

    /// Two facts of one sort replace each other; profiles and elements never do.
    fn replaces(&self, other: &Fact) -> bool {
        !matches!(self, Fact::Profile(..) | Fact::Element(_))
            && std::mem::discriminant(self) == std::mem::discriminant(other)
    }

    /// Where a fact of this sort stands among a node's facts: a node's
    /// facts are kept in this order, whatever order they were recorded in,
    /// so two boards holding the same facts are equal.
    fn rank(&self) -> u8 {
        match self {
            Fact::Profile(..) => 0,
            Fact::Element(_) => 0,
            Fact::Solved(_) => 1,
            Fact::State(_) => 2,
            Fact::Cut(_) | Fact::Dressed(_) | Fact::Boss | Fact::Clear => 3,
            Fact::Pattern(_) => 4,
            Fact::Turn(_) => 4,
            Fact::Blank | Fact::Boolean(..) | Fact::Imported(_) => 4,
            Fact::Frame(_) => 5,
            Fact::Footprint(_) => 6,
            Fact::Pending(_) => 7,
            Fact::Check(_) => 8,
            Fact::Geometry(_) => 9,
            Fact::Measured(_) => 10,
            Fact::Stub(_) => 11,
            Fact::TitleBlock(_) => 12,
            Fact::Placement(_) => 13,
            Fact::Items(_) => 14,
            Fact::Ground => 15,
            Fact::Placed(_) | Fact::SectionPlane(_) => 16,
            Fact::Settled(_) => 17,
            Fact::BalloonPlaced(..) => 18,
            Fact::BalloonReported(..) => 19,
            Fact::Travel(_) => 20,
        }
    }

    /// Given by the source (a profile, a cut's depth, a pattern, a sketch's
    /// plane, a footprint, a hole, a title block, where an instance is, a
    /// group's layout, the alternative a choice settled by), or the realised
    /// tier's: what the kernel or a solver said (a sketch's freedom, a
    /// feature's state, a check against topology, what a view shows, a value
    /// read back, where a stub or a balloon is drawn and reported, where the
    /// mate solver placed an instance).
    fn tier(&self) -> Tier {
        match self {
            Fact::Profile(..)
            | Fact::Element(_)
            | Fact::Cut(_)
            | Fact::Dressed(_)
            | Fact::Boss
            | Fact::Clear
            | Fact::Pattern(_)
            | Fact::Turn(_)
            | Fact::Blank
            | Fact::Boolean(..)
            | Fact::Imported(_)
            | Fact::Frame(_)
            | Fact::Footprint(_)
            | Fact::Pending(_)
            | Fact::TitleBlock(_)
            | Fact::Placement(_)
            | Fact::Travel(_)
            | Fact::Ground
            | Fact::Items(_)
            | Fact::Settled(_) => Tier::Source,
            Fact::Solved(_)
            | Fact::State(_)
            | Fact::Check(_)
            | Fact::Geometry(_)
            | Fact::Measured(_)
            | Fact::Stub(_)
            | Fact::Placed(_)
            | Fact::SectionPlane(_)
            | Fact::BalloonPlaced(..)
            | Fact::BalloonReported(..) => Tier::Oracle,
        }
    }

    /// The record's own fields a fact sets, where the record carries it.
    fn apply(self, record: &mut Record) -> Option<Fact> {
        match (record, self) {
            (Record::Sheet(s), Fact::TitleBlock(t)) => s.title_block = t,
            (Record::Instance(i), Fact::Placement(p)) => {
                i.placement = p;
                i.placed = true;
            }
            (Record::Instance(i), Fact::Ground) => i.grounded = true,
            (Record::Instance(i), Fact::Travel(t)) => i.travel = Some(t),
            (Record::Instance(i), Fact::Placed(p)) => {
                i.placement = p;
                i.solved = true;
            }
            (Record::ViewGroup(g), Fact::Items(items)) => g.items = items,
            (Record::View(v), Fact::SectionPlane(origin)) => {
                if let Some(s) = v.section.as_mut() {
                    s.origin = Some(origin);
                }
            }
            (Record::Choice(c), Fact::Settled(n)) => crate::choice::settle(c, n),
            (Record::Balloon(b), Fact::BalloonPlaced(tip, bubble, edge)) => {
                b.placed = Some((tip, bubble));
                b.edge = edge;
            }
            (Record::Balloon(b), Fact::BalloonReported(tip, bubble)) => {
                b.reported = Some((tip, bubble));
            }
            (_, fact) => return Some(fact),
        }
        None
    }

    /// A value not yet given (Law 12).
    fn query(&self) -> Option<&Query> {
        if let Fact::Pending(q) = self {
            Some(q)
        } else {
            None
        }
    }
}

/// A resolution of one of the three kinds that resolve (not re-exported).
#[derive(Clone, Debug, PartialEq)]
pub enum Resolved {
    Elements(Resolution<ElementSet>),
    Frame(Resolution<Frame>),
    InView(Resolution<InView>),
}

impl core::Resolved for Resolved {
    fn standing(&self) -> core::Standing {
        match self {
            Resolved::Elements(r) => r.standing(),
            Resolved::Frame(r) => r.standing(),
            Resolved::InView(r) => r.standing(),
        }
    }

    /// An open question (Law 12): what it resolves in waits on a value.
    fn query(&self) -> Option<&Query> {
        match self {
            Resolved::Elements(Resolution::Pending(q))
            | Resolved::Frame(Resolution::Pending(q))
            | Resolved::InView(Resolution::Pending(q)) => Some(q),
            Resolved::Elements(_) | Resolved::Frame(_) | Resolved::InView(_) => None,
        }
    }
}

/// The handles of a kind, by their key.
pub(crate) fn keys_of(table: &Table, kind: NodeKind) -> Vec<Key> {
    table.iter(kind).collect()
}

/// No fact is recorded on a kind whose `Fact` is `Infallible`.
pub(crate) fn no_fact(fact: Infallible) -> Fact {
    match fact {}
}

/// Nor does a kind whose `Resolved` is `Infallible` resolve.
pub(crate) fn no_resolution(resolution: Resolution<Infallible>) -> Option<Resolved> {
    match resolution {
        Resolution::Resolved(never) => match never {},
        Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => None,
    }
}

/// The `Handle` items every kind numbered among its own has alike.
macro_rules! handle_common {
    ($id:ident, $kind:ident, $record:ident) => {
        fn key(self) -> crate::table::Key {
            crate::table::Key::Node(crate::table::NodeKind::$kind, self.0)
        }
        fn at(index: usize) -> Self {
            $id(index)
        }
        fn keys(table: &crate::table::Table) -> Vec<crate::table::Key> {
            crate::table::keys_of(table, crate::table::NodeKind::$kind)
        }
        fn wrap(record: $record) -> crate::table::Record {
            crate::table::Record::$kind(record)
        }
        fn record(record: &crate::table::Record) -> Option<&$record> {
            if let crate::table::Record::$kind(r) = record {
                Some(r)
            } else {
                None
            }
        }
    };
}
pub(crate) use handle_common;

/// `Stored::fact` for a kind that takes no fact.
macro_rules! no_facts {
    () => {
        fn fact(
            _: &crate::board::Board,
            _: Self,
            fact: std::convert::Infallible,
        ) -> Result<crate::table::Fact, crate::board::BoardError> {
            Ok(crate::table::no_fact(fact))
        }
    };
}
pub(crate) use no_facts;

/// `Handle`'s resolution items for a kind that does not resolve.
macro_rules! unresolved {
    () => {
        fn wrap_resolution(
            resolution: crate::reference::Resolution<std::convert::Infallible>,
        ) -> Option<crate::table::Resolved> {
            crate::table::no_resolution(resolution)
        }
        fn resolution(
            _: &crate::table::Resolved,
        ) -> Option<&crate::reference::Resolution<std::convert::Infallible>> {
            None
        }
    };
}
pub(crate) use unresolved;

/// `Handle`'s resolution items for a kind that resolves to `$t`, held as
/// `Resolved::$variant`.
macro_rules! resolves {
    ($variant:ident, $t:ty) => {
        fn wrap_resolution(
            resolution: crate::reference::Resolution<$t>,
        ) -> Option<crate::table::Resolved> {
            Some(crate::table::Resolved::$variant(resolution))
        }
        fn resolution(
            resolved: &crate::table::Resolved,
        ) -> Option<&crate::reference::Resolution<$t>> {
            if let crate::table::Resolved::$variant(r) = resolved {
                Some(r)
            } else {
                None
            }
        }
    };
}
pub(crate) use resolves;

impl core::Handle<Cad> for RefId {
    type Record = Reference;
    type Fact = Infallible;
    type Resolved = ElementSet;
    handle_common!(RefId, Reference, Reference);
    resolves!(Elements, ElementSet);
}

impl core::Stored<Cad, Board> for RefId {
    fn unknown(self) -> BoardError {
        BoardError::UnknownReference(self)
    }
    fn admit(board: &Board, record: &Reference) -> Result<(), BoardError> {
        board.admit_reference(record)
    }
    /// A reference `depends-on` what it is made of: the feature it asks, or
    /// the reference it narrows. One into a placeholder part or an instance
    /// rests on no step of the history.
    fn edges(_: &Board, record: &Reference) -> Vec<(EdgeKind, Key)> {
        use core::Handle;
        let of = match record.expr {
            RefExpr::TopOf(f)
            | RefExpr::BottomOf(f)
            | RefExpr::SidesOf(f)
            | RefExpr::Facing(f, _)
            | RefExpr::WallsOf(f)
            | RefExpr::Around(f)
            | RefExpr::Swept { feature: f, .. }
            | RefExpr::DressedBy(f)
            | RefExpr::FloorOf(f)
            | RefExpr::Made(f)
            | RefExpr::Imported(f) => Some(f.key()),
            RefExpr::EdgesOf(r)
            | RefExpr::Filter(r, _)
            | RefExpr::RidgesOf(r)
            | RefExpr::Extreme(r, _)
            | RefExpr::OfKind(r, _)
            | RefExpr::OfDiameter(r, _) => Some(r.key()),
            RefExpr::Between(a, b)
            | RefExpr::Union(a, b)
            | RefExpr::Nth(a, b, _)
            | RefExpr::Nearest(a, crate::select::Near::Faces(b)) => {
                return vec![
                    (EdgeKind::DependsOn, a.key()),
                    (EdgeKind::DependsOn, b.key()),
                ];
            }
            RefExpr::Nearest(a, crate::select::Near::Datum(d)) => {
                return vec![
                    (EdgeKind::DependsOn, a.key()),
                    (EdgeKind::DependsOn, d.key()),
                ];
            }
            RefExpr::Tbd(_) | RefExpr::Exposed(_) => None,
        };
        of.map(|k| (EdgeKind::DependsOn, k)).into_iter().collect()
    }
    fn initial(board: &Board, record: &Reference) -> Option<Resolved> {
        board.initial_reference(record).map(Resolved::Elements)
    }
    no_facts!();
    /// A reference resolved once is not bound again to a different set: that
    /// is a `SilentRebind`. Resolving again to the same thing is accepted.
    fn resolve(
        board: &Board,
        id: Self,
        resolution: &Resolution<ElementSet>,
    ) -> Result<Vec<Fact>, BoardError> {
        use core::Ops;
        if let Some(Resolution::Resolved(was)) = board.resolution(id)
            && *resolution != Resolution::Resolved(was.clone())
        {
            return Err(BoardError::SilentRebind(id));
        }
        Ok(Vec::new())
    }
}

impl core::Node<Cad> for Reference {
    type Id = RefId;
}

impl core::Handle<Cad> for NodeId {
    type Record = HistoryNode;
    type Fact = crate::board::NodeFact;
    type Resolved = Infallible;
    fn key(self) -> Key {
        Key::Ordered(self.0)
    }
    fn at(index: usize) -> Self {
        NodeId(index)
    }
    fn keys(table: &Table) -> Vec<Key> {
        (0..table.ordered_len()).map(Key::Ordered).collect()
    }
    fn wrap(record: HistoryNode) -> Record {
        Record::History(record)
    }
    fn record(record: &Record) -> Option<&HistoryNode> {
        match record {
            Record::History(h) => Some(h),
            Record::Reference(_)
            | Record::Datum(_)
            | Record::Interface(_)
            | Record::Sheet(_)
            | Record::ViewGroup(_)
            | Record::View(_)
            | Record::Dimension(_)
            | Record::Export(_)
            | Record::Part(_)
            | Record::Instance(_)
            | Record::Mate(_)
            | Record::Choice(_)
            | Record::Bom(_)
            | Record::Balloon(_)
            | Record::BomTable(_)
            | Record::Mark(_)
            | Record::Expansion(_)
            | Record::Adopted(_) => None,
        }
    }
    unresolved!();
}

impl core::Stored<Cad, Board> for NodeId {
    fn unknown(self) -> BoardError {
        BoardError::UnknownNode(self)
    }
    /// A cut or dress-up crosses every earlier one until its footprint says
    /// otherwise.
    fn added(board: &mut Board, id: Self) {
        board.relink_crossings(id);
    }
    fn fact(board: &Board, id: Self, fact: crate::board::NodeFact) -> Result<Fact, BoardError> {
        board.node_fact(id, fact)
    }
    /// A pattern `depends-on` what it repeats; a footprint narrows what this
    /// cut, and every later one, crosses.
    fn recorded(board: &mut Board, id: Self) {
        board.derive_dependence(id);
    }
}

impl core::Node<Cad> for HistoryNode {
    type Id = NodeId;
}
