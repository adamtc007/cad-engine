//! Adoption (T4.3 step 5; V&S Selection, adoption): a solid read from a file
//! has no history, so its faces have no names until the design gives them
//! one, by the geometric selectors (`cylinders`, `planes`, `of-diameter`,
//! `largest`, `smallest`, `nearest`). `adopt :as od` names what a selector
//! found, inside the import's scope (`cap.od`); the name is a node of the
//! outline, held by the import, standing as its reference does. A changed
//! file runs every selector again: each name is Resolved, or Lost, never
//! bound to another face in silence (Law 10).

use std::convert::Infallible;

use crate::board::{Board, BoardError, NodeId};
use crate::kinds::EdgeKind;
use crate::select::{RefExpr, RefId};
use crate::table::{Key, no_facts};
use board_core::api::{Handle, Ops};

/// A name given to faces of an import: its path (`cap.od`), the import, and
/// the reference that found the faces.
#[derive(Clone, Debug, PartialEq)]
pub struct Adopted {
    pub(crate) name: String,
    pub(crate) import: NodeId,
    pub(crate) reference: RefId,
}

impl Adopted {
    /// `name` for the faces `reference` finds of `import`.
    pub fn new(name: impl Into<String>, import: NodeId, reference: RefId) -> Adopted {
        Adopted {
            name: name.into(),
            import,
            reference,
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }
}

/// An adopted name on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AdoptedId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, Board> for AdoptedId {
    fn unknown(self) -> BoardError {
        BoardError::UnknownAdopted(self)
    }
    /// It names faces of an import, by a reference on the board.
    fn admit(board: &Board, a: &Adopted) -> Result<(), BoardError> {
        board
            .get(a.reference)
            .ok_or(BoardError::UnknownReference(a.reference))?;
        if !board.imported(a.import) {
            return Err(BoardError::NotAFeature(a.import));
        }
        Ok(())
    }
    /// The import holds the names given to its faces.
    fn incoming(_: &Board, a: &Adopted) -> Vec<(EdgeKind, Key)> {
        vec![(EdgeKind::Contains, a.import.key())]
    }
    no_facts!();
}

impl Handle<crate::table::Cad> for AdoptedId {
    type Record = Adopted;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(AdoptedId, Adopted, Adopted);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Adopted {
    type Id = AdoptedId;
}

impl Board {
    /// The import a set of faces was found of, through the selectors that
    /// narrowed it; `None` for faces of anything else.
    pub fn import_of(&self, r: RefId) -> Option<NodeId> {
        match self.ref_expr(r)? {
            RefExpr::Imported(f) => Some(f),
            RefExpr::OfKind(inner, _)
            | RefExpr::OfDiameter(inner, _)
            | RefExpr::Extreme(inner, _)
            | RefExpr::Nearest(inner, _)
            | RefExpr::Nth(inner, _, _)
            | RefExpr::Union(inner, _) => self.import_of(inner),
            RefExpr::TopOf(_)
            | RefExpr::BottomOf(_)
            | RefExpr::SidesOf(_)
            | RefExpr::EdgesOf(_)
            | RefExpr::Filter(..)
            | RefExpr::Around(_)
            | RefExpr::WallsOf(_)
            | RefExpr::Facing(..)
            | RefExpr::Tbd(_)
            | RefExpr::Exposed(_)
            | RefExpr::Swept { .. }
            | RefExpr::RidgesOf(_)
            | RefExpr::Between(..)
            | RefExpr::DressedBy(_)
            | RefExpr::FloorOf(_)
            | RefExpr::Made(_) => None,
        }
    }
}
