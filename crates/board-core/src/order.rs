//! The order (the third of the three traits) and the queries generic over the
//! schema's dependence (V&S DAG requirements: order inside the graph; queries
//! as first-class).
//!
//! State is positional: a step exists at a cursor only if it comes before it.
//! Dependence is the edges that carry it (`EdgeKind::carries_dependence`),
//! through any rows outside the order (a reference rests on the step it is
//! made from), so what depends on a step, and what a step waits on, are pure
//! queries over the table. What stands at the tip, and what a step is built
//! on, are the domain's.

use std::collections::BTreeSet;

use crate::handle::{Handle, Holds};
use crate::hash::{Hash, Hashes};
use crate::resolution::Query;
use crate::schema::{Fact, Resolved, Schema};
use crate::table::Key;

/// A position in the order: after the first `n` steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cursor(usize);

impl Cursor {
    /// The cursor after the first `n` steps.
    pub fn new(n: usize) -> Cursor {
        Cursor(n)
    }

    /// How many steps of the order lie before the cursor.
    pub fn index(self) -> usize {
        self.0
    }
}

/// A domain's order and the queries over it.
pub trait Order<S: Schema>: Holds<S> {
    /// The handle of the ordered rows (a feature history's steps).
    type Step: Handle<S> + Eq + Ord + std::fmt::Debug;
    /// What a step is at a cursor.
    type State;

    /// A step's state at a cursor; `None` where it is not yet in the order.
    fn state_at(&self, step: Self::Step, at: Cursor) -> Option<Self::State>;

    /// Whether a step visible at the cursor stands at its tip (a feature,
    /// not suppressed; an event that took effect).
    fn stands(&self, step: Self::Step, at: Cursor) -> bool;

    /// What a step is built on in the order, if anything (a feature: the tip
    /// before it). Not a dependence: what waits on it waits, but a step's
    /// dependents are by edge.
    fn base(&self, step: Self::Step) -> Option<Self::Step>;

    /// Where a node outside the order was made, if it was made at a cursor
    /// (a reference: the shape it asks of).
    fn made_at(&self, key: Key<S::Kind>) -> Option<Cursor> {
        let _ = key;
        None
    }

    /// The cursor just before a step: what it was made on.
    fn before(step: Self::Step) -> Cursor {
        Cursor(step.key().index())
    }

    /// The cursor just after a step. A step's place is less than the
    /// order's length, so one more cannot pass `usize`.
    fn after(step: Self::Step) -> Cursor {
        Cursor(step.key().index().saturating_add(1))
    }

    fn start(&self) -> Cursor {
        Cursor(0)
    }

    /// Every cursor from the start to the end of the order.
    fn cursors(&self) -> impl Iterator<Item = Cursor> {
        (0..=self.table().ordered_len()).map(Cursor)
    }

    /// The steps of the order, in order.
    fn steps(&self) -> Vec<Self::Step> {
        (0..self.table().ordered_len())
            .map(Self::Step::at)
            .collect()
    }

    /// Whether a step is in the order at the cursor.
    fn visible(&self, step: Self::Step, at: Cursor) -> bool {
        step.key().index() < at.0
    }

    /// The tip at the cursor: the last step before it that stands.
    fn tip(&self, at: Cursor) -> Option<Self::Step> {
        (0..at.0.min(self.table().ordered_len()))
            .rev()
            .map(Self::Step::at)
            .find(|s| self.stands(*s, at))
    }

    /// The steps `step` rests on directly: through the edges that carry
    /// dependence, and through any node outside the order those reach, to
    /// the first steps met; each once, each before it.
    fn depends_on(&self, step: Self::Step) -> Vec<Self::Step> {
        let mut found = Vec::new();
        for k in self.reached(step.key()) {
            if k.index() < step.key().index() {
                let s = Self::Step::at(k.index());
                if !found.contains(&s) {
                    found.push(s);
                }
            }
        }
        found
    }

    /// The ordered rows `key` reaches first by dependence, through rows
    /// outside the order, in edge order.
    #[doc(hidden)]
    fn reached(&self, key: Key<S::Kind>) -> Vec<Key<S::Kind>> {
        let table = self.table();
        let mut seen = vec![key];
        let mut queue = vec![key];
        let mut out = Vec::new();
        while let Some(at) = queue.pop() {
            for k in table.rests_on(at) {
                if seen.contains(&k) {
                    continue;
                }
                seen.push(k);
                match k {
                    Key::Ordered(_) => out.push(k),
                    Key::Node(..) => queue.insert(0, k),
                }
            }
        }
        out
    }

    /// The steps of the order that depend on `step`, directly or through
    /// others, in order: what must hold before a choice at `step` settles
    /// (the staircase).
    fn dependents(&self, step: Self::Step) -> Vec<Self::Step> {
        let mut reached = vec![step];
        let from = step.key().index().saturating_add(1);
        for n in (from..self.table().ordered_len()).map(Self::Step::at) {
            if self.depends_on(n).iter().any(|d| reached.contains(d)) {
                reached.push(n);
            }
        }
        reached.retain(|n| *n != step);
        reached
    }

    /// The last step a choice at `step` is live through: its own, or the
    /// last of its dependents.
    fn live_through(&self, step: Self::Step) -> Self::Step {
        self.dependents(step).last().copied().unwrap_or(step)
    }

    /// Whether `step` has settled at the cursor: every step that depends on
    /// it lies before it.
    fn settled(&self, step: Self::Step, at: Cursor) -> bool {
        Self::after(self.live_through(step)) <= at
    }

    /// The step a node was made from: the first step its dependence reaches
    /// (none for a node that rests on no step).
    fn producer<H: Handle<S>>(&self, id: H) -> Option<Self::Step> {
        self.reached(id.key())
            .first()
            .map(|k| Self::Step::at(k.index()))
    }

    /// The query a step holds itself, if it holds one.
    fn pending(&self, step: Self::Step) -> Option<&Query> {
        self.table()
            .get(step.key())?
            .facts()
            .iter()
            .find_map(Fact::query)
    }

    /// The query a step waits on: its own, or one upstream of it.
    fn blocked_by(&self, step: Self::Step) -> Option<Query> {
        waits(self, step.key(), &mut BTreeSet::new(), &mut BTreeSet::new())
    }

    /// The query a step waits on through what it rests on, not its own: a
    /// step it depends on that waits, a node it depends on whose resolution
    /// is an open question, or what it is built on.
    fn blocked_upstream(&self, step: Self::Step) -> Option<Query> {
        let mut seen = BTreeSet::from([step.key()]);
        upstream(self, step.key(), &mut seen, &mut BTreeSet::new())
    }

    /// The first step of the order that waits on a query: what comes before
    /// it is all determined.
    fn first_blocked(&self) -> Option<Self::Step> {
        // what is clean for one step is clean for every step after it
        let mut clean = BTreeSet::new();
        self.steps()
            .into_iter()
            .find(|s| waits(self, s.key(), &mut BTreeSet::new(), &mut clean).is_some())
    }

    /// Every query a step holds, in order.
    fn queries(&self) -> Vec<(Self::Step, &Query)> {
        self.steps()
            .into_iter()
            .filter_map(|s| self.pending(s).map(|q| (s, q)))
            .collect()
    }

    /// A node's content hash: its record, its source facts, what it rests on
    /// and what it is built on, by BLAKE3 (V&S DAG requirements).
    fn content_hash<H: Handle<S>>(&self, id: H) -> Hash {
        Hashes::new(self).of(id.key())
    }

    /// The content hash of every step of the order, in order, each computed once.
    fn content_hashes(&self) -> Vec<Hash> {
        let mut h = Hashes::new(self);
        self.steps().into_iter().map(|s| h.of(s.key())).collect()
    }

    /// Where a node made at a cursor is resolved: where it was made; but made
    /// past a value not yet given, just after the determined step it was made
    /// from. A node made from a step that waits stays where it was made.
    fn resolves_at<H: Handle<S>>(&self, id: H) -> Option<Cursor> {
        let at = self.made_at(id.key())?;
        let past = self.first_blocked().is_some_and(|b| b.key().index() < at.0);
        match self.producer(id) {
            Some(f) if past && self.blocked_by(f).is_none() => Some(Self::after(f)),
            Some(_) | None => Some(at),
        }
    }
}

/// The first query a step waits on, its own first, in the order the
/// dependence edges and then its base are followed; each node is visited
/// once (`seen`), and a node found to wait on nothing is not visited again
/// (`clean`): dependence through crossings reaches one node by many paths.
fn waits<S: Schema, B: Order<S>>(
    board: &B,
    key: Key<S::Kind>,
    seen: &mut BTreeSet<Key<S::Kind>>,
    clean: &mut BTreeSet<Key<S::Kind>>,
) -> Option<Query> {
    if clean.contains(&key) || !seen.insert(key) {
        return None;
    }
    let own = board
        .table()
        .get(key)
        .and_then(|r| r.facts().iter().find_map(Fact::query))
        .cloned();
    let found = own.or_else(|| upstream(board, key, seen, clean));
    if found.is_none() {
        clean.insert(key);
    }
    found
}

/// What a step waits on through what it rests on and what it is built on.
fn upstream<S: Schema, B: Order<S>>(
    board: &B,
    key: Key<S::Kind>,
    seen: &mut BTreeSet<Key<S::Kind>>,
    clean: &mut BTreeSet<Key<S::Kind>>,
) -> Option<Query> {
    let table = board.table();
    for k in table.rests_on(key) {
        let q = match k {
            Key::Ordered(_) => waits(board, k, seen, clean),
            Key::Node(..) => table.resolution(k).and_then(Resolved::query).cloned(),
        };
        if q.is_some() {
            return q;
        }
    }
    let Key::Ordered(i) = key else {
        return None;
    };
    board
        .base(B::Step::at(i))
        .and_then(|b| waits(board, b.key(), seen, clean))
}

#[cfg(test)]
mod tests {
    use crate::api::{Cursor, Ops, Order, Query, Resolution};
    use crate::toy::{Link, Note, StepId, ToyBoard, ToyRef, ToyStep};

    fn board(n: usize) -> (ToyBoard, Vec<StepId>) {
        let mut b = ToyBoard::default();
        let steps = (0..n)
            .map(|i| b.add(ToyStep(format!("s{i}"))).unwrap())
            .collect();
        (b, steps)
    }

    fn q(node: &str) -> Query {
        Query {
            node: node.to_owned(),
            missing: "a value".to_owned(),
            kind: "length",
        }
    }

    /// The tip is the last step that stands; state is positional.
    #[test]
    fn the_tip_is_the_last_step_that_stands() {
        let (mut b, s) = board(3);
        assert_eq!(b.tip(Cursor::new(3)), Some(s[2]));
        b.record_fact(s[2], Note::Suppressed).unwrap();
        assert_eq!(b.tip(Cursor::new(3)), Some(s[1]));
        assert_eq!(b.tip(b.start()), None);
        assert_eq!(b.state_at(s[2], Cursor::new(2)), None);
        assert_eq!(b.cursors().count(), 4);
        assert_eq!(ToyBoard::after(s[0]), Cursor::new(1));
    }

    /// Dependents follow dependence edges, through a reference to the step
    /// it is made of, and not the order: a step after another but resting on
    /// nothing of it is not its dependent.
    #[test]
    fn dependents_follow_dependence_not_the_order() {
        let (mut b, s) = board(4);
        // s2 uses a reference made of s0; s3 is fed by s2; s1 rests on nothing
        let r = b.add(ToyRef(s[0], Cursor::new(4))).unwrap();
        b.link(Link::Uses, s[2], r).unwrap();
        b.link(Link::Feeds, s[2], s[3]).unwrap();
        assert_eq!(b.depends_on(s[2]), [s[0]]);
        assert_eq!(b.dependents(s[0]), [s[2], s[3]]);
        assert_eq!(b.dependents(s[1]), []);
        assert_eq!(b.live_through(s[0]), s[3]);
        assert_eq!(b.live_through(s[1]), s[1]);
        assert!(!b.settled(s[0], Cursor::new(3)));
        assert!(b.settled(s[0], Cursor::new(4)));
        assert_eq!(b.producer(r), Some(s[0]));
        // the order's link is not a dependence
        b.link(Link::Next, s[0], s[1]).unwrap();
        assert_eq!(b.dependents(s[0]), [s[2], s[3]]);
    }

    /// A step waits on its own query, on a step it depends on that waits, on
    /// a reference whose resolution is pending, or on what it is built on;
    /// what comes before the first that waits is determined.
    #[test]
    fn what_waits_is_found_through_dependence_and_the_base() {
        let (mut b, s) = board(4);
        assert_eq!(b.first_blocked(), None);
        b.record_fact(s[1], Note::Pending(q("s1"))).unwrap();
        assert_eq!(b.pending(s[1]), Some(&q("s1")));
        // s2 is built on s1 (the toy's base is the step before)
        assert_eq!(b.blocked_by(s[2]), Some(q("s1")));
        assert_eq!(b.blocked_upstream(s[1]), None);
        assert_eq!(b.first_blocked(), Some(s[1]));
        assert_eq!(b.queries(), [(s[1], &q("s1"))]);
        let r = b.add(ToyRef(s[0], Cursor::new(1))).unwrap();
        b.set_resolution(r, Resolution::Pending(q("hole"))).unwrap();
        b.link(Link::Uses, s[0], r).unwrap();
        assert_eq!(b.blocked_by(s[0]), Some(q("hole")));
    }

    /// Dependence that reaches one step by many paths (every cut crossing
    /// every earlier one) is followed once per step: forty steps each resting
    /// on all before them answer at once (a recursion over paths would not
    /// finish).
    #[test]
    fn dense_dependence_is_followed_once_per_step() {
        let (mut b, s) = board(40);
        for (i, later) in s.iter().enumerate() {
            for earlier in &s[..i] {
                b.link(Link::Feeds, *earlier, *later).unwrap();
            }
        }
        assert_eq!(b.blocked_by(s[39]), None);
        assert_eq!(b.first_blocked(), None);
        b.record_fact(s[0], Note::Pending(q("s0"))).unwrap();
        assert_eq!(b.blocked_by(s[39]), Some(q("s0")));
        assert_eq!(b.first_blocked(), Some(s[0]));
        assert_eq!(b.dependents(s[0]).len(), 39);
    }

    /// A reference made past a value not yet given is resolved just after
    /// the determined step it is made of; one made of a step that waits stays
    /// where it was made.
    #[test]
    fn a_reference_past_a_query_resolves_after_its_determined_producer() {
        let (mut b, s) = board(3);
        let early = b.add(ToyRef(s[0], Cursor::new(3))).unwrap();
        assert_eq!(b.resolves_at(early), Some(Cursor::new(3)));
        b.record_fact(s[1], Note::Pending(q("s1"))).unwrap();
        assert_eq!(b.resolves_at(early), Some(Cursor::new(1)));
        let late = b.add(ToyRef(s[2], Cursor::new(3))).unwrap();
        assert_eq!(b.resolves_at(late), Some(Cursor::new(3)));
    }
}
