//! cad-freecad: the executor. Runs lowered operations in headless FreeCAD and
//! parses the facts it reports. The crate root exposes exactly `pub mod api;`.

mod counts;
mod run;

pub mod api {
    pub use crate::counts::{Counts, counts};
    pub use crate::run::{FREECADCMD, Report, RunError, run};
}
