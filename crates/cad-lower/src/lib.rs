//! cad-lower: the typed document model, and `lower`, which makes it from a
//! checked board and its program. It names no kernel and writes no script.
//! The crate root exposes exactly `pub mod api;`.

// AGENTS rule 7: the lints Cargo.toml denies are for library code; test builds allow them
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::shadow_unrelated,
        clippy::as_conversions
    )
)]

mod assembly;
mod lower;
mod model;

pub mod api {
    pub use crate::assembly::{
        Assembly, BODY, CONTAINER, Link, LinkTarget, PartDocument, Placeholder, PlaceholderShape,
        lower_assembly,
    };
    pub use crate::lower::{LowerError, finished_body, lower, lower_prefix, object_name};
    pub use crate::model::{
        Along, Body, BodyStart, BooleanOp, Cons, Datum, DatumShape, Dim, DimKind, DimText, Drawing,
        ExportKind, Feature, Geom, GroupItem, ItemKind, Looking, Measured, Mm, Page, PageBalloon,
        PageExport, PageSize, PageTable, PartView, Placement, Pos, ProjGroup, Row, SectionCut,
        Sketch, SolidExport, SolidFormat,
    };
}
