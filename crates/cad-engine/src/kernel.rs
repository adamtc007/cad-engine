//! The executor, as the loop sees it: something that runs a body and reports.
//! A trait so that the loop can be driven by a stand-in in tests; the real one
//! is the headless run of `cad-freecad`.

use std::path::Path;

use cad_freecad::api::{Report, RunError, run};
use cad_lower::api::Body;

pub trait Kernel {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError>;
}

/// The headless kernel.
pub struct Headless;

impl Kernel for Headless {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        run(body, out_dir)
    }
}
