//! Typed handles and the six operations (AGENTS rule 16): a node is reached
//! through a handle whose type names its kind, so `get` hands back the
//! layer's own record; the layer's checks are hooks the operations call
//! before they change the table (Law 9: a step the ledgers refuse never
//! reaches it).

use crate::resolution::Resolution;
use crate::schema::Schema;
use crate::table::{Edge, Key, Table};

/// A domain's board: it holds the table, and says what its errors are.
pub trait Holds<S: Schema>: Sized {
    type Error;

    fn table(&self) -> &Table<S>;

    fn table_mut(&mut self) -> &mut Table<S>;

    /// The error for a resolution recorded on a kind that does not resolve.
    fn does_not_resolve() -> Self::Error;

    /// Whether an edge of this kind may be made between two nodes on the
    /// board (both are there: the operation has checked).
    fn admit_edge(
        &self,
        kind: S::EdgeKind,
        from: Key<S::Kind>,
        to: Key<S::Kind>,
    ) -> Result<(), Self::Error> {
        let _ = (kind, from, to);
        Ok(())
    }
}

/// A handle on a node of one kind: its type names the kind, the record the
/// layer declared it with, the facts recorded on it after, and what it
/// resolves to (`Infallible` where a kind takes no facts or does not
/// resolve).
pub trait Handle<S: Schema>: Copy {
    type Record;
    type Fact;
    type Resolved;

    fn key(self) -> Key<S::Kind>;

    /// The handle at a place its kind numbers.
    fn at(index: usize) -> Self;

    /// The nodes the handle numbers, in order.
    fn keys(table: &Table<S>) -> Vec<Key<S::Kind>>;

    fn wrap(record: Self::Record) -> S::Record;

    fn record(record: &S::Record) -> Option<&Self::Record>;

    fn wrap_resolution(resolution: Resolution<Self::Resolved>) -> Option<S::Resolved>;

    fn resolution(resolved: &S::Resolved) -> Option<&Resolution<Self::Resolved>>;
}

/// A record that makes a node of one kind: its handle.
pub trait Node<S: Schema>: Sized {
    type Id: Handle<S, Record = Self>;
}

/// A handle's layer checks, called by the operations on board `B` before
/// they change its table.
pub trait Stored<S: Schema, B: Holds<S>>: Handle<S> {
    /// The error for a handle that names no node on the board.
    fn unknown(self) -> B::Error;

    /// Whether the record may be put on the board as it stands.
    fn admit(board: &B, record: &Self::Record) -> Result<(), B::Error> {
        let _ = (board, record);
        Ok(())
    }

    /// The edges a node of this kind has from the moment it is made.
    fn edges(board: &B, record: &Self::Record) -> Vec<(S::EdgeKind, Key<S::Kind>)> {
        let _ = (board, record);
        Vec::new()
    }

    /// The edges to a node of this kind from others, from the moment it is made.
    fn incoming(board: &B, record: &Self::Record) -> Vec<(S::EdgeKind, Key<S::Kind>)> {
        let _ = (board, record);
        Vec::new()
    }

    /// What a node of this kind resolves to from the moment it is made.
    fn initial(board: &B, record: &Self::Record) -> Option<S::Resolved> {
        let _ = (board, record);
        None
    }

    /// What the board derives once the node is on it (edges from facts it
    /// holds, kept in step).
    fn added(board: &mut B, id: Self) {
        let _ = (board, id);
    }

    /// The fact to record, once the layer has checked it.
    fn fact(board: &B, id: Self, fact: Self::Fact) -> Result<S::Fact, B::Error>;

    /// What the board derives once a fact is recorded on the node.
    fn recorded(board: &mut B, id: Self) {
        let _ = (board, id);
    }

    /// Whether the resolution may be recorded, and the facts it makes stale.
    fn resolve(
        board: &B,
        id: Self,
        resolution: &Resolution<Self::Resolved>,
    ) -> Result<Vec<S::Fact>, B::Error> {
        let _ = (board, id, resolution);
        Ok(Vec::new())
    }
}

/// The table's six operations and its edges, on any board that holds one.
pub trait Ops<S: Schema>: Holds<S> {
    /// Put a node on the board, once its layer has checked it may be: its
    /// handle. The edges a record names are made with it.
    fn add<N: Node<S>>(&mut self, record: N) -> Result<N::Id, Self::Error>
    where
        N::Id: Stored<S, Self>,
    {
        <N::Id as Stored<S, Self>>::admit(self, &record)?;
        let edges = <N::Id as Stored<S, Self>>::edges(self, &record);
        let incoming = <N::Id as Stored<S, Self>>::incoming(self, &record);
        let initial = <N::Id as Stored<S, Self>>::initial(self, &record);
        let table = self.table_mut();
        let key = table.add(<N::Id as Handle<S>>::wrap(record));
        for (kind, to) in edges {
            table.link(kind, key, to);
        }
        for (kind, from) in incoming {
            table.link(kind, from, key);
        }
        if let Some(r) = initial {
            table.set_resolution(key, r);
        }
        let id = <N::Id as Handle<S>>::at(key.index());
        <N::Id as Stored<S, Self>>::added(self, id);
        Ok(id)
    }

    /// The record a node was declared with, as its layer reads it.
    fn get<H: Handle<S>>(&self, id: H) -> Option<&H::Record> {
        H::record(self.table().get(id.key())?.record())
    }

    /// The nodes of the handle's kind, in the order made.
    fn iter<H: Handle<S>>(&self) -> Vec<H> {
        H::keys(self.table())
            .into_iter()
            .map(|k| H::at(k.index()))
            .collect()
    }

    /// Record a fact on a node, once its layer has checked it.
    fn record_fact<H: Stored<S, Self>>(&mut self, id: H, fact: H::Fact) -> Result<(), Self::Error> {
        if self.table().get(id.key()).is_none() {
            return Err(id.unknown());
        }
        let fact = H::fact(self, id, fact)?;
        self.table_mut().record_fact(id.key(), fact);
        H::recorded(self, id);
        Ok(())
    }

    /// What a node resolved to, once an oracle has spoken.
    fn resolution<H: Handle<S>>(&self, id: H) -> Option<&Resolution<H::Resolved>> {
        H::resolution(self.table().resolution(id.key())?)
    }

    /// Record what a node resolved to, once its layer has checked it may be
    /// (Law 10: never bound elsewhere silently). What the new resolution
    /// makes stale is recorded with it.
    fn set_resolution<H: Stored<S, Self>>(
        &mut self,
        id: H,
        resolution: Resolution<H::Resolved>,
    ) -> Result<(), Self::Error> {
        if self.table().get(id.key()).is_none() {
            return Err(id.unknown());
        }
        let stale = H::resolve(self, id, &resolution)?;
        let resolved = H::wrap_resolution(resolution).ok_or_else(Self::does_not_resolve)?;
        let table = self.table_mut();
        table.set_resolution(id.key(), resolved);
        for f in stale {
            table.record_fact(id.key(), f);
        }
        Ok(())
    }

    /// A typed edge between two nodes that are on the board.
    fn link<A: Stored<S, Self>, B: Stored<S, Self>>(
        &mut self,
        kind: S::EdgeKind,
        from: A,
        to: B,
    ) -> Result<(), Self::Error> {
        if self.table().get(from.key()).is_none() {
            return Err(from.unknown());
        }
        if self.table().get(to.key()).is_none() {
            return Err(to.unknown());
        }
        self.admit_edge(kind, from.key(), to.key())?;
        self.table_mut().link(kind, from.key(), to.key());
        Ok(())
    }

    /// The edges of a kind, in the order made.
    fn edges(&self, kind: S::EdgeKind) -> impl Iterator<Item = &Edge<S>> {
        self.table().edges(kind)
    }
}

impl<S: Schema, B: Holds<S>> Ops<S> for B {}

#[cfg(test)]
mod tests {
    use crate::api::{Cursor, Ops, Resolution};
    use crate::toy::{Link, Note, RefId, StepId, ToyBoard, ToyError, ToyRef, ToyStep};

    /// The six operations through typed handles; the layer's checks run
    /// before the table changes, and what they refuse leaves it as it was.
    #[test]
    fn the_operations_go_through_the_layer_checks() {
        let mut b = ToyBoard::default();
        let a = b.add(ToyStep("a".to_owned())).unwrap();
        let r = b.add(ToyRef(a, Cursor::new(1))).unwrap();
        assert_eq!(b.get(a).map(|s| s.0.as_str()), Some("a"));
        assert_eq!(b.iter::<StepId>(), [a]);
        assert_eq!(b.iter::<RefId>(), [r]);
        // a reference to a step not on the board is refused, and not made
        let before = b.clone();
        assert_eq!(
            b.add(ToyRef(StepId(7), Cursor::new(1))),
            Err(ToyError::Unknown)
        );
        assert_eq!(b, before);
        // a reference depends on the step it is made of from the start
        assert_eq!(b.edges(Link::Of).count(), 1);
        b.record_fact(a, Note::Count(2)).unwrap();
        assert_eq!(
            b.record_fact(StepId(9), Note::Built),
            Err(ToyError::Unknown)
        );
        b.set_resolution(r, Resolution::Resolved(4)).unwrap();
        assert_eq!(b.resolution(r), Some(&Resolution::Resolved(4)));
        // resolved once, never to another (Law 10)
        assert_eq!(
            b.set_resolution(r, Resolution::Resolved(5)),
            Err(ToyError::Rebind)
        );
        assert_eq!(b.resolution(r), Some(&Resolution::Resolved(4)));
        assert_eq!(b.link(Link::Next, a, StepId(3)), Err(ToyError::Unknown));
    }
}
