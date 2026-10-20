//! cad-lower: the typed document model, and `lower`, which makes it from a
//! checked board and its program. It names no kernel and writes no script.
//! The crate root exposes exactly `pub mod api;`.

mod lower;
mod model;

pub mod api {
    pub use crate::lower::{LowerError, lower, lower_prefix};
    pub use crate::model::{
        Along, Body, Cons, Datum, DatumShape, Dim, DimKind, Drawing, ExportKind, Feature, Geom,
        GroupItem, ItemKind, Mm, Page, PageExport, PageSize, PartView, Placement, Pos, ProjGroup,
        Row, Sketch,
    };
}
