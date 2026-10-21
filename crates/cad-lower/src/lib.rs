//! cad-lower: the typed document model, and `lower`, which makes it from a
//! checked board and its program. It names no kernel and writes no script.
//! The crate root exposes exactly `pub mod api;`.

mod assembly;
mod lower;
mod model;

pub mod api {
    pub use crate::assembly::{
        Assembly, Link, LinkTarget, PartDocument, Placeholder, PlaceholderShape, lower_assembly,
    };
    pub use crate::lower::{LowerError, lower, lower_prefix, object_name};
    pub use crate::model::{
        Along, Body, Cons, Datum, DatumShape, Dim, DimKind, DimText, Drawing, ExportKind, Feature,
        Geom, GroupItem, ItemKind, Looking, Measured, Mm, Page, PageExport, PageSize, PartView,
        Placement, Pos, ProjGroup, Row, SectionCut, Sketch, SolidExport, SolidFormat,
    };
}
