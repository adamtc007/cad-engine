//! The executor, as the loop sees it: something that runs a body and reports.
//! A trait so that the loop can be driven by a stand-in in tests; the real one
//! is the headless run of `cad-freecad`.

use std::path::Path;

use cad_freecad::api::{Report, RunError, Session, render, run};
use cad_lower::api::Body;

pub trait Kernel {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError>;

    /// Write the pages the body exports as SVG or PDF, from the document `run`
    /// saved: the GUI renderer, the second executor mode (V&S Appendix A).
    fn render(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        render(body, out_dir)
    }
}

/// The headless kernel.
pub struct Headless;

impl Kernel for Headless {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        run(body, out_dir)
    }
}

/// The headless kernel with one FreeCAD process kept alive for the build
/// session: the rounds after the first skip the process start-up. The same
/// scripts run in it as per-run, and a protocol error retires it for per-run,
/// reported in the round's facts (`KernelFacts::worker`). `build` uses one
/// per call; `CAD_WORKER=off` runs every round per-run.
#[derive(Default)]
pub struct Persistent {
    session: Session,
}

impl Persistent {
    pub fn new() -> Persistent {
        Persistent::default()
    }
}

impl Kernel for Persistent {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        self.session.run(body, out_dir)
    }
}
