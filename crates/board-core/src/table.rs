//! The board's one table (V&S DAG requirements, rows 1 and 3): every node of
//! every layer is a row of one kind, holding the record its layer declared,
//! the facts recorded on it since, and its resolution once an oracle has
//! spoken; the typed edges between rows are one edge list. The order (a
//! feature history, an event time) is an order inside the table over the
//! rows of the ordered kinds.

use std::collections::BTreeMap;

use crate::schema::{Dependence, EdgeKind, Fact, Kind, Record, Schema};

/// A row of the table, by the place its handle numbers: in the order, or
/// among the nodes of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Key<K> {
    Ordered(usize),
    Node(K, usize),
}

impl<K> Key<K> {
    /// The place it names.
    pub fn index(self) -> usize {
        match self {
            Key::Ordered(i) | Key::Node(_, i) => i,
        }
    }
}

/// A row: the record a node was declared with, the facts recorded on it in
/// canonical order, and what it resolved to.
#[derive(Clone, Debug, PartialEq)]
pub struct Row<S: Schema> {
    record: S::Record,
    facts: Vec<S::Fact>,
    resolution: Option<S::Resolved>,
}

impl<S: Schema> Row<S> {
    pub fn record(&self) -> &S::Record {
        &self.record
    }

    pub fn facts(&self) -> &[S::Fact] {
        &self.facts
    }

    pub fn resolution(&self) -> Option<&S::Resolved> {
        self.resolution.as_ref()
    }

    /// A fact the record carries writes it; any other replaces one of its
    /// sort or takes its place by rank.
    fn apply(&mut self, fact: S::Fact) {
        let Some(fact) = fact.apply(&mut self.record) else {
            return;
        };
        match self.facts.iter_mut().find(|f| fact.replaces(f)) {
            Some(f) => *f = fact,
            None => {
                let at = self
                    .facts
                    .iter()
                    .position(|f| f.rank() > fact.rank())
                    .unwrap_or(self.facts.len());
                self.facts.insert(at, fact);
            }
        }
    }
}

/// A typed edge between two rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Edge<S: Schema> {
    kind: S::EdgeKind,
    from: Key<S::Kind>,
    to: Key<S::Kind>,
}

impl<S: Schema> Edge<S> {
    pub fn kind(&self) -> S::EdgeKind {
        self.kind
    }

    pub fn from(&self) -> Key<S::Kind> {
        self.from
    }

    pub fn to(&self) -> Key<S::Kind> {
        self.to
    }

    /// The row this edge says `key` rests on, if it carries dependence and
    /// starts at `key`'s end.
    fn rests(&self, key: Key<S::Kind>) -> Option<Key<S::Kind>> {
        match self.kind.carries_dependence()? {
            Dependence::FromOnTo => (self.from == key).then_some(self.to),
            Dependence::ToOnFrom => (self.to == key).then_some(self.from),
        }
    }
}

/// The table: its rows, each numbered where its handle says, and its edges.
/// Rows of different kinds, and edges of different kinds, are not ordered
/// against each other: two boards holding the same nodes, facts and edges
/// are equal whatever order the layers were written in.
#[derive(Clone, Debug, PartialEq)]
pub struct Table<S: Schema> {
    /// The rows of the ordered kinds, in order: a handle's place here.
    ordered: Vec<Row<S>>,
    /// The rows of each other kind, in the order made.
    kinds: BTreeMap<S::Kind, Vec<Row<S>>>,
    /// The edges, by kind in `EdgeKind::ALL` order, each kind's in the order made.
    edges: Vec<Edge<S>>,
}

impl<S: Schema> Default for Table<S> {
    fn default() -> Self {
        Table::new()
    }
}

impl<S: Schema> Table<S> {
    pub(crate) fn new() -> Self {
        Table {
            ordered: Vec::new(),
            kinds: BTreeMap::new(),
            edges: Vec::new(),
        }
    }

    fn row_mut(&mut self, key: Key<S::Kind>) -> Option<&mut Row<S>> {
        match key {
            Key::Ordered(i) => self.ordered.get_mut(i),
            Key::Node(kind, i) => self.kinds.get_mut(&kind)?.get_mut(i),
        }
    }

    /// Put a node on the table: its key.
    pub fn add(&mut self, record: S::Record) -> Key<S::Kind> {
        let kind = record.kind();
        let row = Row {
            record,
            facts: Vec::new(),
            resolution: None,
        };
        if kind.ordered() {
            self.ordered.push(row);
            Key::Ordered(self.ordered.len().saturating_sub(1))
        } else {
            let list = self.kinds.entry(kind).or_default();
            list.push(row);
            Key::Node(kind, list.len().saturating_sub(1))
        }
    }

    pub fn get(&self, key: Key<S::Kind>) -> Option<&Row<S>> {
        match key {
            Key::Ordered(i) => self.ordered.get(i),
            Key::Node(kind, i) => self.kinds.get(&kind)?.get(i),
        }
    }

    /// The nodes of a kind, in the order made (the ordered kinds in order).
    pub fn iter(&self, kind: S::Kind) -> impl Iterator<Item = Key<S::Kind>> + '_ {
        let (list, ordered) = if kind.ordered() {
            (self.ordered.as_slice(), true)
        } else {
            (self.kinds.get(&kind).map_or(&[][..], Vec::as_slice), false)
        };
        list.iter().enumerate().filter_map(move |(i, row)| {
            (row.record.kind() == kind).then_some(if ordered {
                Key::Ordered(i)
            } else {
                Key::Node(kind, i)
            })
        })
    }

    /// Every row: the order's, then each other kind's in turn.
    pub fn keys(&self) -> impl Iterator<Item = Key<S::Kind>> + '_ {
        (0..self.ordered.len()).map(Key::Ordered).chain(
            self.kinds
                .iter()
                .flat_map(|(k, rows)| (0..rows.len()).map(|i| Key::Node(*k, i))),
        )
    }

    /// Every edge, by kind in `EdgeKind::ALL` order.
    pub fn all_edges(&self) -> impl Iterator<Item = &Edge<S>> + '_ {
        self.edges.iter()
    }

    /// How many rows the order holds.
    pub fn ordered_len(&self) -> usize {
        self.ordered.len()
    }

    /// Record a fact on a node: `false` if there is no such node.
    pub fn record_fact(&mut self, key: Key<S::Kind>, fact: S::Fact) -> bool {
        let Some(row) = self.row_mut(key) else {
            return false;
        };
        row.apply(fact);
        true
    }

    pub fn resolution(&self, key: Key<S::Kind>) -> Option<&S::Resolved> {
        self.get(key)?.resolution.as_ref()
    }

    /// Record a node's resolution: `false` if there is no such node.
    pub(crate) fn set_resolution(&mut self, key: Key<S::Kind>, resolution: S::Resolved) -> bool {
        let Some(row) = self.row_mut(key) else {
            return false;
        };
        row.resolution = Some(resolution);
        true
    }

    /// A typed edge; one already there is not made twice.
    pub fn link(&mut self, kind: S::EdgeKind, from: Key<S::Kind>, to: Key<S::Kind>) {
        let edge = Edge { kind, from, to };
        if self.edges.contains(&edge) {
            return;
        }
        let rank = |k: S::EdgeKind| S::EdgeKind::ALL.iter().position(|e| *e == k);
        let at = self
            .edges
            .iter()
            .position(|e| rank(e.kind) > rank(kind))
            .unwrap_or(self.edges.len());
        self.edges.insert(at, edge);
    }

    /// The edges of a kind from a node are these and no others: what a node
    /// derives from facts that may change (an edge not known until a later
    /// fact narrows it).
    pub fn relink(&mut self, kind: S::EdgeKind, from: Key<S::Kind>, to: &[Key<S::Kind>]) {
        self.edges.retain(|e| !(e.kind == kind && e.from == from));
        for t in to {
            self.link(kind, from, *t);
        }
    }

    /// The edges of a kind, in the order made.
    pub fn edges(&self, kind: S::EdgeKind) -> impl Iterator<Item = &Edge<S>> + '_ {
        self.edges.iter().filter(move |e| e.kind == kind)
    }

    /// The rows `key` rests on directly, by the edges that carry dependence,
    /// in edge order.
    pub(crate) fn rests_on(&self, key: Key<S::Kind>) -> Vec<Key<S::Kind>> {
        self.edges.iter().filter_map(|e| e.rests(key)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Cursor;
    use crate::toy::{Link, Note, StepId, Toy, ToyKind, ToyRecord, ToyRef, ToyStep};

    fn step(name: &str) -> ToyRecord {
        ToyRecord::Step(ToyStep(name.to_owned()))
    }

    fn reference() -> ToyRecord {
        ToyRecord::Ref(ToyRef(StepId(0), Cursor::new(1)))
    }

    /// Ordered rows are numbered in the order, the others among their kind;
    /// edges are kept by kind, so two tables made in a different layer order
    /// are equal.
    #[test]
    fn rows_are_numbered_by_their_order_or_their_kind_and_tables_compare_by_content() {
        let mut a = Table::<Toy>::new();
        let s0 = a.add(step("a"));
        let r0 = a.add(reference());
        let s1 = a.add(step("b"));
        assert_eq!((s0, s1), (Key::Ordered(0), Key::Ordered(1)));
        assert_eq!(r0, Key::Node(ToyKind::Ref, 0));
        assert_eq!(a.iter(ToyKind::Step).collect::<Vec<_>>(), [s0, s1]);
        assert_eq!(a.ordered_len(), 2);
        a.link(Link::Uses, s1, r0);
        a.link(Link::Next, s0, s1);
        let mut b = Table::<Toy>::new();
        b.add(step("a"));
        b.add(reference());
        b.add(step("b"));
        b.link(Link::Next, s0, s1);
        b.link(Link::Uses, s1, r0);
        b.link(Link::Uses, s1, r0);
        assert_eq!(a, b);
        assert_eq!(a.edges(Link::Uses).count(), 1);
    }

    /// Facts are kept in rank order and replace their own sort; one the
    /// record carries is written into it and not kept.
    #[test]
    fn facts_replace_their_sort_and_keep_rank_and_some_write_the_record() {
        let mut t = Table::<Toy>::new();
        let s = t.add(step("a"));
        assert!(t.record_fact(s, Note::Count(2)));
        assert!(t.record_fact(s, Note::Built));
        assert!(t.record_fact(s, Note::Count(3)));
        assert_eq!(t.get(s).unwrap().facts(), &[Note::Built, Note::Count(3)]);
        assert!(t.record_fact(s, Note::Rename("z".to_owned())));
        assert_eq!(t.get(s).unwrap().record(), &step("z"));
        assert_eq!(t.get(s).unwrap().facts().len(), 2);
        assert!(!t.record_fact(Key::Ordered(9), Note::Built));
    }

    /// Dependence is read off the edges that carry it, either way round;
    /// relinking replaces a node's edges of a kind.
    #[test]
    fn dependence_follows_the_edges_that_carry_it() {
        let mut t = Table::<Toy>::new();
        let a = t.add(step("a"));
        let b = t.add(step("b"));
        let c = t.add(step("c"));
        let r = t.add(reference());
        t.link(Link::Uses, c, r);
        t.link(Link::Feeds, a, c);
        t.link(Link::Next, b, c);
        assert_eq!(t.rests_on(c), [a, r]);
        t.relink(Link::Uses, c, &[b]);
        assert_eq!(t.rests_on(c), [a, b]);
        t.relink(Link::Uses, c, &[]);
        assert_eq!(t.rests_on(c), [a]);
    }
}
