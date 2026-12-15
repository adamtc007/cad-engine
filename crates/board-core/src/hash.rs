//! Content addressing (V&S DAG requirements: "node hash over content and
//! dependency hashes"; cad-asm-001 ruling 8, cad-asm-005 ruling 1): a node's
//! hash is BLAKE3 over its kind, its record, the facts the source gave it, the
//! hashes of what it rests on and, for a step of the order, of what it is
//! built on. What the oracle reported is not content: it is what a content
//! hash keys. "Upstream unchanged" is then a hash compare.

use std::collections::BTreeMap;

use crate::handle::Handle;
use crate::order::Order;
use crate::schema::{Fact, Schema, Tier};
use crate::table::Key;

/// A BLAKE3 hash of a node's content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hash([u8; 32]);

impl Hash {
    /// The hash of some bytes.
    pub fn of(bytes: &[u8]) -> Hash {
        Hash(*blake3::hash(bytes).as_bytes())
    }

    /// A hash read back (from its bytes, as a cache keeps it).
    pub fn from_bytes(bytes: [u8; 32]) -> Hash {
        Hash(bytes)
    }

    pub(crate) fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Lower-case hex, 64 digits.
    pub fn hex(&self) -> String {
        blake3::Hash::from_bytes(self.0).to_hex().to_string()
    }
}

/// The content hashes of a board's nodes, each computed once.
pub(crate) struct Hashes<'a, S: Schema, B: Order<S>> {
    board: &'a B,
    known: BTreeMap<Key<S::Kind>, Hash>,
    /// The nodes being hashed: a cycle (none is made by a schema whose
    /// dependence runs to earlier steps) hashes the repeat as nothing.
    open: Vec<Key<S::Kind>>,
}

impl<'a, S: Schema, B: Order<S>> Hashes<'a, S, B> {
    pub(crate) fn new(board: &'a B) -> Self {
        Hashes {
            board,
            known: BTreeMap::new(),
            open: Vec::new(),
        }
    }

    pub(crate) fn of(&mut self, key: Key<S::Kind>) -> Hash {
        if let Some(h) = self.known.get(&key) {
            return *h;
        }
        if self.open.contains(&key) {
            return Hash::of(b"");
        }
        self.open.push(key);
        let table = self.board.table();
        let mut h = blake3::Hasher::new();
        if let Some(row) = table.get(key) {
            h.update(format!("{:?}", row.record()).as_bytes());
            for f in row.facts().iter().filter(|f| f.tier() == Tier::Source) {
                h.update(b"\x1ffact ");
                h.update(format!("{f:?}").as_bytes());
            }
        }
        for dep in table.rests_on(key) {
            h.update(b"\x1frests ");
            h.update(self.of(dep).as_bytes());
        }
        if let Key::Ordered(i) = key
            && let Some(base) = self.board.base(B::Step::at(i))
        {
            h.update(b"\x1fbase ");
            h.update(self.of(base.key()).as_bytes());
        }
        self.open.retain(|k| *k != key);
        let hash = Hash(*h.finalize().as_bytes());
        self.known.insert(key, hash);
        hash
    }
}

#[cfg(test)]
mod tests {
    use crate::api::{Cursor, Hash, Ops, Order};
    use crate::toy::{Link, Note, ToyBoard, ToyRef, ToyStep};

    fn board() -> ToyBoard {
        let mut b = ToyBoard::default();
        for n in ["a", "b", "c"] {
            b.add(ToyStep(n.to_owned())).unwrap();
        }
        b
    }

    /// A node's hash covers its record, its source facts, what it rests on
    /// and what it is built on; an oracle's fact is not content.
    #[test]
    fn a_hash_moves_with_content_and_upstream_and_not_with_oracle_facts() {
        let b = board();
        let s = b.steps();
        let before = b.content_hashes();
        assert_eq!(before.len(), 3);
        assert_eq!(board().content_hashes(), before, "deterministic");
        // an oracle's fact changes no hash
        let mut built = board();
        built.record_fact(s[1], Note::Built).unwrap();
        assert_eq!(built.content_hashes(), before);
        // a source fact on the second changes it and the step built on it, not the first
        let mut counted = board();
        counted.record_fact(s[1], Note::Count(4)).unwrap();
        let after = counted.content_hashes();
        assert_eq!(after[0], before[0]);
        assert_ne!(after[1], before[1]);
        assert_ne!(after[2], before[2]);
        // a reference's hash follows the step it is made of
        let mut r = board();
        let a = r.add(ToyRef(s[0], Cursor::new(3))).unwrap();
        let h = r.content_hash(a);
        r.record_fact(s[0], Note::Count(1)).unwrap();
        assert_ne!(r.content_hash(a), h);
        // and a step that uses it rests on it
        let mut u = board();
        let x = u.add(ToyRef(s[0], Cursor::new(3))).unwrap();
        u.link(Link::Uses, s[2], x).unwrap();
        assert_ne!(u.content_hashes()[2], before[2]);
        assert_eq!(Hash::of(b"abc").hex().len(), 64);
    }
}
