//! The board's one table (AGENTS rule 16; V&S DAG requirements, rows 1 and
//! 3): every node of every layer is a row of one kind, holding the record its
//! layer declared, the facts recorded on it since, and its resolution once an
//! oracle has spoken; the typed edges between rows are one edge list over an
//! [`EdgeKind`]. The history (the sketches and features in the order made) is
//! an order inside the table over a subset of its rows.
//!
//! The layer modules keep their record types, deltas and checks; none owns
//! storage. A node is reached through a typed handle ([`Handle`]): the
//! handle's type names the kind, so `get` hands back the layer's own record.

use std::collections::BTreeMap;
use std::convert::Infallible;

use crate::assembly::Placement;
use crate::assembly::{Instance, Part};
use crate::balloon::{Balloon, BomTable};
use crate::board::{Cursor, Cut, FeatureState, NodeId, Pattern};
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
use crate::reference::{Query, Resolution};
use crate::select::{ElementSet, RefExpr, RefId};

/// The kinds of node the table holds, one per record type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum NodeKind {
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
}

impl NodeKind {
    /// Sketches and features are numbered by their place in the history;
    /// every other kind by its place among the nodes of its kind.
    fn in_history(self) -> bool {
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
            | NodeKind::BomTable => false,
        }
    }
}

/// A row of the table, by the place its handle numbers: in the history, or
/// among the nodes of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Key {
    History(usize),
    Node(NodeKind, usize),
}

impl Key {
    /// The place it names.
    pub(crate) fn index(self) -> usize {
        match self {
            Key::History(i) | Key::Node(_, i) => i,
        }
    }
}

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

/// What a row holds: the record its layer declared.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Record {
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
}

impl Record {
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
        }
    }
}

/// A fact recorded on a node after it was made: by the source (a sketch's
/// profiles, a pocket's depth, a sheet's title block, where an instance is)
/// or by an oracle (a solver's freedom, a feature's built state, what a view
/// shows). One of each, but profiles, which accumulate in order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Fact {
    /// A profile of a sketch, with the one it is a hole in.
    Profile(ProfileShape, Option<usize>),
    Solved(i64),
    State(FeatureState),
    Cut(Cut),
    Pattern(Pattern),
    Frame(Frame),
    Footprint(Footprint),
    /// The node holds a value not yet given (Law 12).
    Pending(Query),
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
    /// The views a projection group laid out.
    Items(Vec<ViewId>),
    /// The alternative a choice point was settled by.
    Settled(usize),
    /// Where the board placed a balloon: its leader's tip and its bubble.
    BalloonPlaced([f64; 2], [f64; 2], Option<crate::topology::ElementName>),
    /// Where the kernel reports a balloon, held against where it was placed.
    BalloonReported([f64; 2], [f64; 2]),
}

impl Fact {
    /// Two facts of one sort replace each other; profiles never do.
    fn replaces(&self, other: &Fact) -> bool {
        !matches!(self, Fact::Profile(..))
            && std::mem::discriminant(self) == std::mem::discriminant(other)
    }

    /// Where a fact of this sort stands among a node's facts: a node's
    /// facts are kept in this order, whatever order they were recorded in,
    /// so two boards holding the same facts are equal.
    fn rank(&self) -> u8 {
        match self {
            Fact::Profile(..) => 0,
            Fact::Solved(_) => 1,
            Fact::State(_) => 2,
            Fact::Cut(_) => 3,
            Fact::Pattern(_) => 4,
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
            Fact::Placed(_) => 16,
            Fact::Settled(_) => 17,
            Fact::BalloonPlaced(..) => 18,
            Fact::BalloonReported(..) => 19,
        }
    }
}

/// A resolution of one of the three kinds that resolve.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Resolved {
    Elements(Resolution<ElementSet>),
    Frame(Resolution<Frame>),
    InView(Resolution<InView>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub(crate) record: Record,
    pub(crate) facts: Vec<Fact>,
    pub(crate) resolution: Option<Resolved>,
}

impl Row {
    /// The record's own fields a fact sets, where the record carries it.
    fn apply(&mut self, fact: Fact) {
        match (&mut self.record, fact) {
            (Record::Sheet(s), Fact::TitleBlock(t)) => s.title_block = t,
            (Record::Instance(i), Fact::Placement(p)) => {
                i.placement = p;
                i.placed = true;
            }
            (Record::Instance(i), Fact::Ground) => i.grounded = true,
            (Record::Instance(i), Fact::Placed(p)) => {
                i.placement = p;
                i.solved = true;
            }
            (Record::ViewGroup(g), Fact::Items(items)) => g.items = items,
            (Record::Choice(c), Fact::Settled(n)) => crate::choice::settle(c, n),
            (Record::Balloon(b), Fact::BalloonPlaced(tip, bubble, edge)) => {
                b.placed = Some((tip, bubble));
                b.edge = edge;
            }
            (Record::Balloon(b), Fact::BalloonReported(tip, bubble)) => {
                b.reported = Some((tip, bubble));
            }
            (_, fact) => match self.facts.iter_mut().find(|f| fact.replaces(f)) {
                Some(f) => *f = fact,
                None => {
                    let at = self
                        .facts
                        .iter()
                        .position(|f| f.rank() > fact.rank())
                        .unwrap_or(self.facts.len());
                    self.facts.insert(at, fact);
                }
            },
        }
    }
}

/// A typed edge between two rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Edge {
    pub(crate) kind: EdgeKind,
    pub(crate) from: Key,
    pub(crate) to: Key,
}

/// The table: its rows, each numbered where its handle says, and its edges.
/// Rows of different kinds, and edges of different kinds, are not ordered
/// against each other: two boards holding the same nodes, facts and edges
/// are equal whatever order the layers were written in.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Table {
    /// The sketches and features, in history order: a handle's place here.
    history: Vec<Row>,
    /// The rows of each other kind, in the order made.
    kinds: BTreeMap<NodeKind, Vec<Row>>,
    /// The edges, by kind in `EdgeKind::ALL` order, each kind's in the order made.
    edges: Vec<Edge>,
}

impl Table {
    fn rows(&self, key: Key) -> Option<&Row> {
        match key {
            Key::History(i) => self.history.get(i),
            Key::Node(kind, i) => self.kinds.get(&kind)?.get(i),
        }
    }

    fn rows_mut(&mut self, key: Key) -> Option<&mut Row> {
        match key {
            Key::History(i) => self.history.get_mut(i),
            Key::Node(kind, i) => self.kinds.get_mut(&kind)?.get_mut(i),
        }
    }

    /// Put a node on the table; its handle's place.
    pub(crate) fn add(&mut self, record: Record) -> Key {
        let kind = record.kind();
        let row = Row {
            record,
            facts: Vec::new(),
            resolution: None,
        };
        if kind.in_history() {
            self.history.push(row);
            Key::History(self.history.len().saturating_sub(1))
        } else {
            let list = self.kinds.entry(kind).or_default();
            list.push(row);
            Key::Node(kind, list.len().saturating_sub(1))
        }
    }

    pub(crate) fn get(&self, key: Key) -> Option<&Row> {
        self.rows(key)
    }

    /// The nodes of a kind, in the order made (sketches and features in
    /// history order).
    pub(crate) fn iter(&self, kind: NodeKind) -> impl Iterator<Item = Key> + '_ {
        let (list, history) = if kind.in_history() {
            (self.history.as_slice(), true)
        } else {
            (self.kinds.get(&kind).map_or(&[][..], Vec::as_slice), false)
        };
        list.iter().enumerate().filter_map(move |(i, row)| {
            (row.record.kind() == kind).then_some(if history {
                Key::History(i)
            } else {
                Key::Node(kind, i)
            })
        })
    }

    /// Record a fact on a node: `false` if there is no such node.
    pub(crate) fn record_fact(&mut self, key: Key, fact: Fact) -> bool {
        let Some(row) = self.rows_mut(key) else {
            return false;
        };
        row.apply(fact);
        true
    }

    pub(crate) fn resolution(&self, key: Key) -> Option<&Resolved> {
        self.get(key)?.resolution.as_ref()
    }

    /// Record a node's resolution: `false` if there is no such node.
    pub(crate) fn set_resolution(&mut self, key: Key, resolution: Resolved) -> bool {
        let Some(row) = self.rows_mut(key) else {
            return false;
        };
        row.resolution = Some(resolution);
        true
    }

    /// How many nodes the history holds.
    pub(crate) fn history_len(&self) -> usize {
        self.history.len()
    }

    pub(crate) fn link(&mut self, kind: EdgeKind, from: Key, to: Key) {
        let rank = |k: EdgeKind| EdgeKind::ALL.iter().position(|e| *e == k);
        let at = self
            .edges
            .iter()
            .position(|e| rank(e.kind) > rank(kind))
            .unwrap_or(self.edges.len());
        self.edges.insert(at, Edge { kind, from, to });
    }

    /// The edges of a kind, in the order made.
    pub(crate) fn edges(&self, kind: EdgeKind) -> impl Iterator<Item = &Edge> + '_ {
        self.edges.iter().filter(move |e| e.kind == kind)
    }
}

/// A handle on a node of one kind: its type names the kind, the record the
/// layer declared it with, the facts recorded on it after and what it
/// resolves to (`Infallible` where a kind takes no facts or does not resolve).
/// Implemented by the board's ids only.
#[allow(private_bounds)] // sealed: `Stored` is the crate's own, so no other crate implements a handle
pub trait Handle: Stored {
    type Record;
    type Fact;
    type Resolved;
}

/// A record that makes a node of one kind: its handle.
pub trait Node: Sized {
    type Id: Handle<Record = Self>;
}

/// How a handle reaches its rows, and its layer's checks. The checks are the
/// layer module's; the board calls them before it changes the table.
pub(crate) trait Stored: Copy {
    fn key(self) -> Key;
    /// The handle at a place its kind numbers.
    fn at(index: usize) -> Self;
    /// The nodes the handle numbers, in order.
    fn keys(table: &Table) -> Vec<Key>;
    fn unknown(self) -> crate::board::BoardError;
    fn wrap(record: <Self as Handle>::Record) -> Record
    where
        Self: Handle;
    fn record(record: &Record) -> Option<&<Self as Handle>::Record>
    where
        Self: Handle;
    /// Whether the record may be put on the board as it stands.
    fn admit(
        _board: &crate::board::Board,
        _record: &<Self as Handle>::Record,
    ) -> Result<(), crate::board::BoardError>
    where
        Self: Handle,
    {
        Ok(())
    }
    /// The edges a node of this kind has from the moment it is made.
    fn edges(_record: &<Self as Handle>::Record) -> Vec<(EdgeKind, Key)>
    where
        Self: Handle,
    {
        Vec::new()
    }
    /// The edges to a node of this kind from others, from the moment it is
    /// made: a tbd part `exposes` the interfaces offered on it.
    fn incoming(
        _board: &crate::board::Board,
        _record: &<Self as Handle>::Record,
    ) -> Vec<(EdgeKind, Key)>
    where
        Self: Handle,
    {
        Vec::new()
    }
    /// What a node of this kind resolves to from the moment it is made.
    fn initial(_board: &crate::board::Board, _record: &<Self as Handle>::Record) -> Option<Resolved>
    where
        Self: Handle,
    {
        None
    }
    /// The fact to record, once the layer has checked it.
    fn fact(
        board: &crate::board::Board,
        id: Self,
        fact: <Self as Handle>::Fact,
    ) -> Result<Fact, crate::board::BoardError>
    where
        Self: Handle;
    fn wrap_resolution(resolution: Resolution<<Self as Handle>::Resolved>) -> Option<Resolved>
    where
        Self: Handle;
    fn resolution(resolved: &Resolved) -> Option<&Resolution<<Self as Handle>::Resolved>>
    where
        Self: Handle;
    /// Whether the resolution may be recorded, and the facts it makes stale.
    fn resolve(
        _board: &crate::board::Board,
        _id: Self,
        _resolution: &Resolution<<Self as Handle>::Resolved>,
    ) -> Result<Vec<Fact>, crate::board::BoardError>
    where
        Self: Handle,
    {
        Ok(Vec::new())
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

/// The `Stored` items every kind numbered among its own has alike.
macro_rules! stored_common {
    ($id:ident, $kind:ident, $record:ident, $unknown:expr) => {
        fn key(self) -> crate::table::Key {
            crate::table::Key::Node(crate::table::NodeKind::$kind, self.0)
        }
        fn at(index: usize) -> Self {
            $id(index)
        }
        fn keys(table: &crate::table::Table) -> Vec<crate::table::Key> {
            crate::table::keys_of(table, crate::table::NodeKind::$kind)
        }
        fn unknown(self) -> crate::board::BoardError {
            $unknown(self)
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
pub(crate) use stored_common;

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

/// `Stored`'s resolution items for a kind that does not resolve.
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

/// `Stored`'s resolution items for a kind that resolves to `$t`, held as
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

impl Stored for RefId {
    stored_common!(
        RefId,
        Reference,
        Reference,
        crate::board::BoardError::UnknownReference
    );
    fn admit(
        board: &crate::board::Board,
        record: &Reference,
    ) -> Result<(), crate::board::BoardError> {
        board.admit_reference(record)
    }
    fn initial(board: &crate::board::Board, record: &Reference) -> Option<Resolved> {
        board.initial_reference(record).map(Resolved::Elements)
    }
    no_facts!();
    resolves!(Elements, ElementSet);
    /// A reference resolved once is not bound again to a different set: that
    /// is a `SilentRebind`. Resolving again to the same thing is accepted.
    fn resolve(
        board: &crate::board::Board,
        id: Self,
        resolution: &Resolution<ElementSet>,
    ) -> Result<Vec<Fact>, crate::board::BoardError> {
        if let Some(Resolution::Resolved(was)) = board.resolution(id)
            && *resolution != Resolution::Resolved(was.clone())
        {
            return Err(crate::board::BoardError::SilentRebind(id));
        }
        Ok(Vec::new())
    }
}

impl Handle for RefId {
    type Record = Reference;
    type Fact = Infallible;
    type Resolved = ElementSet;
}

impl Node for Reference {
    type Id = RefId;
}

impl Stored for NodeId {
    fn key(self) -> Key {
        Key::History(self.0)
    }
    fn at(index: usize) -> Self {
        NodeId(index)
    }
    fn keys(table: &Table) -> Vec<Key> {
        (0..table.history_len()).map(Key::History).collect()
    }
    fn unknown(self) -> crate::board::BoardError {
        crate::board::BoardError::UnknownNode(self)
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
            | Record::BomTable(_) => None,
        }
    }
    fn fact(
        board: &crate::board::Board,
        id: Self,
        fact: crate::board::NodeFact,
    ) -> Result<Fact, crate::board::BoardError> {
        board.node_fact(id, fact)
    }
    unresolved!();
}

impl Handle for NodeId {
    type Record = HistoryNode;
    type Fact = crate::board::NodeFact;
    type Resolved = Infallible;
}

impl Node for HistoryNode {
    type Id = NodeId;
}
