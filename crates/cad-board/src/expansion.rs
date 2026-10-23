//! A use of a definition (V&S Lexicon model, derived words; T4.3 step 3):
//! the call `slab :as left` as one node of the outline, named for its `:as`
//! name, of the definition's word, holding what its expansion made that
//! nothing else holds (`left.b`, `left.top`). It carries no lowering and no
//! fact: a derived word has no substrate of its own; it is how the source
//! reads, kept beside what the base words made.

use std::collections::BTreeSet;
use std::convert::Infallible;

use crate::board::{Board, BoardError};
use crate::kinds::EdgeKind;
use crate::table::{Key, no_facts};
use board_core::api::{EdgeKind as _, Ops, Outlines};

/// The board as it stood before a call expanded: what was on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark(BTreeSet<Key>);

/// One call of a definition: its scope path (`left`, or `left.inner` for a
/// call inside another's body), the definition's word, and the nodes its
/// expansion made that nothing else holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Expansion {
    pub(crate) name: String,
    pub(crate) word: String,
    pub(crate) members: Vec<Key>,
}

impl Expansion {
    /// Its scope path.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The definition it calls.
    pub(crate) fn word(&self) -> &str {
        &self.word
    }
}

/// A use of a definition on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExpansionId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, Board> for ExpansionId {
    fn unknown(self) -> BoardError {
        BoardError::UnknownExpansion(self)
    }
    /// A use holds what its expansion made.
    fn edges(_: &Board, e: &Expansion) -> Vec<(EdgeKind, Key)> {
        e.members.iter().map(|k| (EdgeKind::Contains, *k)).collect()
    }
    no_facts!();
}

impl board_core::api::Handle<crate::table::Cad> for ExpansionId {
    type Record = Expansion;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(ExpansionId, Expansion, Expansion);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Expansion {
    type Id = ExpansionId;
}

impl Board {
    /// Where the board stands, for a call about to expand.
    pub fn mark(&self) -> Mark {
        Mark(self.table.keys().collect())
    }

    /// The call `name` of definition `word`, expanded since `since`: a use
    /// holding each node made since that the outline names and nothing
    /// holds yet (an inner call's own use holds its nodes).
    pub fn expanded(
        &mut self,
        name: impl Into<String>,
        word: impl Into<String>,
        since: &Mark,
    ) -> Result<ExpansionId, BoardError> {
        let held: BTreeSet<Key> = self
            .table
            .all_edges()
            .filter_map(|e| match e.kind().nests()? {
                board_core::api::Nesting::FromHoldsTo => Some(e.to()),
                board_core::api::Nesting::ToHoldsFrom => Some(e.from()),
            })
            .collect();
        let members = self
            .table
            .keys()
            .filter(|k| !since.0.contains(k) && !held.contains(k))
            .filter(|k| self.member(*k).is_some())
            .collect();
        self.add(Expansion {
            name: name.into(),
            word: word.into(),
            members,
        })
    }

    /// The scope a node was made in and its name there: the path of the
    /// innermost use whose expansion made it, and its label less that
    /// (`left.b` is `b` in `left`); `None` for a label no use's scope holds.
    pub(crate) fn local<'a>(&self, label: &'a str) -> Option<(String, &'a str)> {
        self.iter::<ExpansionId>()
            .into_iter()
            .filter_map(|id| {
                let e = self.get(id)?;
                let rest = label
                    .strip_prefix(e.name.as_str())
                    .and_then(|rest| rest.strip_prefix('.'))?;
                Some((e.name.clone(), rest))
            })
            .min_by_key(|(_, rest)| rest.len())
    }
}
