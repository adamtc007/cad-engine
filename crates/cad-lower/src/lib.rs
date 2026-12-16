//! cad-lower: `lower`, which makes the kernel's document (cad-document) from
//! a checked board and its program, and the readers of a kernel's report into
//! the board's types. It names no kernel and writes no script. The crate root
//! exposes exactly `pub mod api;`.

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
    //! The lowering's surface (AGENTS rule 14, clusters): the board lowered
    //! to the kernel's document, and a kernel's report read into the board's
    //! types.

    /// The board lowered to the document model.
    pub mod lower {
        pub use crate::assembly::lower_assembly;
        pub use crate::lower::{
            LowerError, finished_body, lower, lower_prefix, object_name, options_table,
        };
    }

    /// How a kernel's report is read.
    pub mod report {
        pub use crate::topology::{
            Frame, datum_frame, dimension_value, frame, topology, view_geometry,
        };
    }
}
