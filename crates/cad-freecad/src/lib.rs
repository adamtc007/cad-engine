//! cad-freecad: the executor. Runs lowered operations in headless FreeCAD and
//! parses the facts it reports. The crate root exposes exactly `pub mod api;`.

mod counts;
mod emit;
mod picture;
mod run;
mod substrate;
mod topology;
mod worker;

pub mod api {
    pub use crate::counts::{Counts, counts};
    pub use crate::emit::body_to_python;
    pub use crate::picture::{Picture, Rendered, render_png};
    pub use crate::run::{Report, RunError, render, run, run_assembly};
    pub use crate::substrate::{Substrate, substrate};
    pub use crate::topology::{
        Frame, datum_frame, dimension_value, frame, topology, view_geometry,
    };
    pub use crate::worker::Session;
}
