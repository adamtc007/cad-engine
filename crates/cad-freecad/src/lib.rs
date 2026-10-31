//! cad-freecad: the executor. Runs lowered operations in headless FreeCAD and
//! parses the facts it reports. The crate root exposes exactly `pub mod api;`.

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

mod counts;
mod emit;
mod kernel;
mod picture;
mod run;
mod substrate;
mod topology;
mod worker;

pub mod api {
    pub use crate::counts::{Counts, counts};
    pub use crate::emit::body_to_python;
    pub use crate::kernel::{Headless, Persistent};
    pub use crate::picture::{Picture, Rendered, render_png};
    pub use crate::run::{Report, RunError, render, render_assembly, run, run_assembly};
    pub use crate::substrate::{Substrate, kernel_version, substrate};
    pub use crate::topology::{
        Frame, datum_frame, dimension_value, frame, topology, view_geometry,
    };
    pub use crate::worker::Session;
}
