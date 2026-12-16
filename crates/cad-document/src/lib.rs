//! cad-document: the kernel's document. The part, its drawing and the
//! assembly a kernel is handed to build; the report and the counts it hands
//! back; the profile it says it is; and the contract between them, the
//! `Kernel` trait. It depends on no workspace crate, so no board type can
//! become a field of a document (ruled on cad-core-075). It names no
//! kernel's objects and writes no script. The crate root exposes exactly
//! `pub mod api;`.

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
mod model;
mod profile;

pub mod api {
    //! The kernel's document, grouped by layer (AGENTS rule 14, clusters):
    //! the part, its drawing, the assembly, and the kernel's contract.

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
            PlaceholderShape,
        };
    }

    /// The executor as the build's loop sees it, what it speaks, what it says
    /// of itself, and the counts its report gives.
    pub mod kernel {
        pub use crate::counts::{Counts, counts};
        pub use crate::kernel::{Kernel, NOT_EMITTED, Report, RunError};
        pub use crate::profile::KernelProfile;
    }
}
