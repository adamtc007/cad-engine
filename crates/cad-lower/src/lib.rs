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
mod counts;
mod kernel;
mod lower;
mod model;
mod topology;

pub mod api {
    //! The lowering's surface, grouped by layer (AGENTS rule 14, clusters):
    //! the part's document model, its drawing's, the assembly's, and the
    //! lowering itself.

    /// The part document: the body, its sketches, datums and features, the
    /// placements and lengths they are given, and the solids exported.
    pub mod part {
        pub use crate::model::{
            Along, Body, BodyStart, Cons, Datum, DatumShape, Feature, Geom, Mm, Placement, Pos,
            Row, Sketch, SolidExport, SolidFormat,
        };
    }

    /// The drawing: pages, their views and groups, sections, dimensions,
    /// balloons, tables and what is exported from a page.
    pub mod drawing {
        pub use crate::lower::options_table;
        pub use crate::model::{
            Dim, DimKind, DimText, Drawing, ExportKind, GroupItem, ItemKind, Looking, MarkShape,
            Measured, OwnDrawing, Page, PageBalloon, PageExport, PageMark, PageOptions, PageSize,
            PageTable, PartView, ProjGroup, SectionCut,
        };
    }

    /// The assembly document: each part's own, linked and placed.
    pub mod assembly {
        pub use crate::assembly::{
            Assembly, BODY, CONTAINER, Link, LinkTarget, NestedPair, PartDocument, Placeholder,
            PlaceholderShape, lower_assembly,
        };
    }

    /// The executor as the build's loop sees it, what it speaks, and how its
    /// report is read.
    pub mod kernel {
        pub use crate::counts::{Counts, counts};
        pub use crate::kernel::{Kernel, NOT_EMITTED, Report, RunError};
        pub use crate::topology::{
            Frame, datum_frame, dimension_value, frame, topology, view_geometry,
        };
    }

    /// The board lowered to the document model.
    pub mod lower {
        pub use crate::lower::{LowerError, finished_body, lower, lower_prefix, object_name};
    }
}
