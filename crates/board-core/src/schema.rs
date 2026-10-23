//! What a domain's board is made of (the first of the three traits): its
//! node kinds, the record each node is declared with, the facts recorded on a
//! node after it is made, what a node resolves to, and its edge kinds.

use std::fmt::Debug;
use std::hash::Hash;

use crate::outline::{Nesting, Standing};
use crate::resolution::Query;

/// Where a fact comes from (V&S DAG requirements, "two graphs, one bridge"):
/// given by the source (intent, owned by us), or reported by the oracle
/// (realised, derived from it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    Source,
    Oracle,
}

/// The kinds of node a schema has: the table's row tag.
pub trait Kind: Copy + Ord + Hash + Debug + 'static {
    /// Whether nodes of this kind are numbered by their place in the order
    /// (a feature history, an event time); every other kind is numbered by
    /// its place among the nodes of its kind.
    fn ordered(self) -> bool;
}

/// A node's record: what it was declared as.
pub trait Record: Clone + Debug + PartialEq {
    type Kind: Kind;

    fn kind(&self) -> Self::Kind;
}

/// A fact recorded on a node after it was made.
pub trait Fact: Clone + Debug + PartialEq + Sized {
    type Record;

    /// Whether this fact replaces `other` on a node (one of a sort), or both
    /// are kept (facts that accumulate).
    fn replaces(&self, other: &Self) -> bool;

    /// Where a fact of this sort stands among a node's facts: they are kept
    /// in this order whatever order they were recorded in, so two boards
    /// holding the same facts are equal.
    fn rank(&self) -> u8;

    fn tier(&self) -> Tier;

    /// A fact that writes the record's own fields does so and is absorbed
    /// (`None`); any other is handed back to be kept among the node's facts.
    fn apply(self, record: &mut Self::Record) -> Option<Self> {
        let _ = record;
        Some(self)
    }

    /// The open question a fact says the node holds (Law 12), if it does.
    fn query(&self) -> Option<&Query> {
        None
    }
}

/// What a node resolved to, once an oracle spoke.
pub trait Resolved: Clone + Debug + PartialEq {
    /// The open question the resolution is, if it is one (`Pending`).
    fn query(&self) -> Option<&Query> {
        None
    }

    /// Where it stands: Resolved, Ambiguous, Lost or Pending.
    fn standing(&self) -> Standing;
}

/// Which end of an edge depends on the other, for an edge that carries
/// dependence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dependence {
    /// The edge's `from` rests on its `to` (a feature references a face).
    FromOnTo,
    /// The edge's `to` rests on its `from` (a sketch is the profile of a feature).
    ToOnFrom,
}

/// The kinds of edge a schema has.
pub trait EdgeKind: Copy + Eq + Debug + 'static {
    /// Every kind, in the order the table keeps edges of different kinds.
    const ALL: &'static [Self];

    /// Whether an edge of this kind is a dependence, and which way: what the
    /// generic queries (dependents, live-through, what blocks a step, a
    /// node's content hash) follow.
    fn carries_dependence(self) -> Option<Dependence>;

    /// Whether an edge of this kind places one node inside another in the
    /// outline (the taxonomy), and which holds which.
    fn nests(self) -> Option<Nesting> {
        None
    }
}

/// A domain's board, as data. The bounds on the schema itself are for the
/// table's derives; a schema is a marker type.
pub trait Schema: Clone + Debug + Default + PartialEq + 'static {
    type Kind: Kind;
    type Record: Record<Kind = Self::Kind>;
    type Fact: Fact<Record = Self::Record>;
    type Resolved: Resolved;
    type EdgeKind: EdgeKind;
}
