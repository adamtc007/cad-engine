//! Datums (V&S: The board, layer 3): an axis or a plane the source declares,
//! attached to what it was made from. A datum made from a face resolves when
//! the face does, and as the face does: Resolved to one frame, or Ambiguous or
//! Lost with it (Law 10). A datum made from a point in a plane is resolved as
//! it is made: its numbers are the tokens.

use board_core::api::Handle;
use std::convert::Infallible;

use crate::board::{Board, BoardError, Cursor};
use crate::frame::Frame;
use crate::kinds::{DatumKind, EdgeKind};
use crate::reference::Resolution;
use crate::select::RefId;
use crate::table::{Fact, Key, no_facts};
use board_core::api::Ops;

/// A datum on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DatumId(pub(crate) usize);

/// A datum, with its provenance: what it was made from and where in the
/// history. Where it lies (an axis through the origin along `n`; a plane
/// spanned by `u` and `v`) is its resolution, once what it was made from has.
#[derive(Clone, Debug, PartialEq)]
pub struct Datum {
    pub(crate) name: String,
    pub(crate) kind: DatumKind,
    pub(crate) at: Cursor,
    /// The face it was made from, if it was made from one.
    pub(crate) from: Option<RefId>,
}

impl Datum {
    /// A datum declared at `at`, made from the face `from` if it was made from one.
    pub fn new(name: impl Into<String>, kind: DatumKind, at: Cursor, from: Option<RefId>) -> Datum {
        Datum {
            name: name.into(),
            kind,
            at,
            from,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The face it was made from, if any (the `attached-to` edge).
    pub fn from(&self) -> Option<RefId> {
        self.from
    }
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for DatumId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownDatum(self)
    }
    fn admit(board: &Board, record: &Datum) -> Result<(), BoardError> {
        if let Some(r) = record.from {
            board.get(r).ok_or(BoardError::UnknownReference(r))?;
        }
        Ok(())
    }
    fn edges(_: &crate::board::Board, record: &Datum) -> Vec<(EdgeKind, Key)> {
        record
            .from
            .map(|r| (EdgeKind::AttachedTo, r.key()))
            .into_iter()
            .collect()
    }
    no_facts!();
    /// A datum resolved to one place is never put in another (Law 10).
    fn resolve(
        board: &Board,
        id: Self,
        geometry: &Resolution<Frame>,
    ) -> Result<Vec<Fact>, BoardError> {
        if let Some(Resolution::Resolved(was)) = board.resolution(id)
            && *geometry != Resolution::Resolved(*was)
        {
            return Err(BoardError::DatumMoved(id));
        }
        Ok(Vec::new())
    }
}

impl board_core::api::Handle<crate::table::Cad> for DatumId {
    type Record = Datum;
    type Fact = Infallible;
    type Resolved = Frame;
    crate::table::handle_common!(DatumId, Datum, Datum);
    crate::table::resolves!(Frame, Frame);
}

impl board_core::api::Node<crate::table::Cad> for Datum {
    type Id = DatumId;
}
