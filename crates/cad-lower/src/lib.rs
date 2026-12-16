//! cad-lower: `lower`, which makes the kernel's document (cad-document) from
//! a checked board and its program, and the readers of a kernel's report into
//! the board's types. It names no kernel and writes no script. The document's
//! names are re-exported at their old paths until cad-core-077 moves the
//! consumers (cad-core-076). The crate root exposes exactly `pub mod api;`.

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
mod topology;

pub mod api {
    //! The lowering's surface, grouped by layer (AGENTS rule 14, clusters):
    //! the part's document model, its drawing's, the assembly's, and the
    //! lowering itself.

    /// The part document: the body, its sketches, datums and features, the
    /// placements and lengths they are given, and the solids exported.
    pub mod part {
        pub use cad_document::api::part::{
            Along, Body, BodyStart, Cons, Datum, DatumShape, Feature, Geom, Mm, Placement, Pos,
            Row, Sketch, SolidExport, SolidFormat,
        };
    }

    /// The drawing: pages, their views and groups, sections, dimensions,
    /// balloons, tables and what is exported from a page.
    pub mod drawing {
        pub use crate::lower::options_table;
        pub use cad_document::api::drawing::{
            Dim, DimKind, DimText, Drawing, ExportKind, GroupItem, ItemKind, Looking, MarkShape,
            Measured, OwnDrawing, Page, PageBalloon, PageExport, PageMark, PageOptions, PageSize,
            PageTable, PartView, ProjGroup, SectionCut,
        };
    }

    /// The assembly document: each part's own, linked and placed.
    pub mod assembly {
        pub use crate::assembly::lower_assembly;
        pub use cad_document::api::assembly::{
            Assembly, BODY, CONTAINER, Link, LinkTarget, NestedPair, PartDocument, Placeholder,
            PlaceholderShape,
        };
    }

    /// The executor as the build's loop sees it, what it speaks, and how its
    /// report is read.
    pub mod kernel {
        pub use crate::topology::{
            Frame, datum_frame, dimension_value, frame, topology, view_geometry,
        };
        pub use cad_document::api::kernel::{
            Counts, Kernel, NOT_EMITTED, Report, RunError, counts,
        };
    }

    /// The board lowered to the document model.
    pub mod lower {
        pub use crate::lower::{LowerError, finished_body, lower, lower_prefix, object_name};
    }
}
