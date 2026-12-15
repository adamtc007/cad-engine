//! Layer 9, a drawing's marks (T7.5 step 4, cad-core-029-R3): a surface
//! finish on a face in a view (ISO 1302), a datum feature on a face in a view
//! (ISO 5459), and a note of text on a sheet. A mark is placed where the
//! source places it: a finish's or a datum's in its view's coordinates about
//! the centre the view is drawn about, as a dimension's label offset is; a
//! note's in mm on the sheet from its lower left. What a finish or a datum is
//! on is the face or interface the source names, checked where it is said.

use board_core::api::{Handle, Ops};
use std::convert::Infallible;

use crate::board::{Board, BoardError};
use crate::drawing::{SheetId, ViewId};
use crate::kinds::EdgeKind;
use crate::table::{Key, no_facts};

/// What a mark says.
#[derive(Clone, Debug, PartialEq)]
pub enum MarkKind {
    /// A surface finish (ISO 1302): material removal required, its text
    /// `ground` (the process) or `Ra 0.8` (the roughness in µm).
    Finish(String),
    /// A datum feature (ISO 5459): its letter in the frame, the triangle on
    /// the face.
    Datum(String),
    /// A note: its text.
    Note(String),
    /// The design's configurations as a table on the sheet, one row each:
    /// its TCP, its whole mass and its least support margin, read from each
    /// configuration's build (T7.5, cad-core-029-R5; filled at render).
    Options,
}

impl MarkKind {
    /// The text the mark draws.
    pub fn text(&self) -> &str {
        match self {
            MarkKind::Finish(t) | MarkKind::Datum(t) | MarkKind::Note(t) => t,
            MarkKind::Options => "",
        }
    }

    /// The word that says it.
    pub(crate) fn word(&self) -> &'static str {
        match self {
            MarkKind::Finish(_) => "finish",
            MarkKind::Datum(_) => "datum-mark",
            MarkKind::Note(_) => "note",
            MarkKind::Options => "options-table",
        }
    }
}

/// A mark on a sheet: its sheet, the view it is in (none for a note on the
/// sheet), what it says, where it stands, and what it is on as the source
/// names it (a finish's or a datum's face or interface).
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub(crate) name: String,
    pub(crate) sheet: SheetId,
    pub(crate) view: Option<ViewId>,
    pub(crate) kind: MarkKind,
    pub(crate) at: [f64; 2],
    pub(crate) on: Option<String>,
}

impl Mark {
    /// A mark in `view` on `sheet` (or on the sheet alone), at `at`.
    pub fn new(
        name: impl Into<String>,
        sheet: SheetId,
        view: Option<ViewId>,
        kind: MarkKind,
        at: [f64; 2],
        on: Option<String>,
    ) -> Mark {
        Mark {
            name: name.into(),
            sheet,
            view,
            kind,
            at,
            on,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sheet(&self) -> SheetId {
        self.sheet
    }

    pub fn view(&self) -> Option<ViewId> {
        self.view
    }

    pub fn kind(&self) -> &MarkKind {
        &self.kind
    }

    pub fn at(&self) -> [f64; 2] {
        self.at
    }

    /// The face or interface it is on, as the source names it.
    pub fn on(&self) -> Option<&str> {
        self.on.as_deref()
    }
}

/// A mark on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MarkId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for MarkId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownMark(self)
    }
    /// Its sheet and its view are on the board, and the view is on its sheet.
    fn admit(board: &Board, m: &Mark) -> Result<(), BoardError> {
        board.get(m.sheet).ok_or(BoardError::NoSuchSheet(m.sheet))?;
        if let Some(view) = m.view {
            let v = board.get(view).ok_or(BoardError::NoSuchView(view))?;
            if v.sheet() != m.sheet {
                return Err(BoardError::NoSuchView(view));
            }
        }
        Ok(())
    }
    /// A mark in a view annotates it.
    fn edges(_: &crate::board::Board, m: &Mark) -> Vec<(EdgeKind, Key)> {
        m.view
            .map(|v| (EdgeKind::Annotates, v.key()))
            .into_iter()
            .collect()
    }
    no_facts!();
}

impl board_core::api::Handle<crate::table::Cad> for MarkId {
    type Record = Mark;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(MarkId, Mark, Mark);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Mark {
    type Id = MarkId;
}
