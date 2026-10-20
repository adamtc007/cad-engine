//! Datums (V&S: The board, layer 3): an axis or a plane the source declares,
//! attached to what it was made from. A datum made from a face resolves when
//! the face does, and as the face does: Resolved to one frame, or Ambiguous or
//! Lost with it (Law 10). A datum made from a point in a plane is resolved as
//! it is made: its numbers are the tokens.

use crate::board::Cursor;
use crate::frame::Frame;
use crate::kinds::DatumKind;
use crate::reference::Resolution;
use crate::select::RefId;

/// A datum on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DatumId(pub(crate) usize);

impl DatumId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// A datum, with its provenance: what it was made from and where in the history.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DatumEntry {
    pub(crate) name: String,
    pub(crate) kind: DatumKind,
    pub(crate) at: Cursor,
    /// The face it was made from, if it was made from one.
    pub(crate) from: Option<RefId>,
    /// Where it lies: an axis through the origin along `n`; a plane spanned by
    /// `u` and `v`. `None` until what it was made from has resolved.
    pub(crate) geometry: Option<Resolution<Frame>>,
}
