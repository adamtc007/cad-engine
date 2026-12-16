//! FreeCAD as the build's kernel: the headless run, per-run or with one process
//! kept alive for a build's session (T5 rulings on cad-core-034-R4, ruling 1).

use std::path::Path;

use cad_document::api::{
    assembly::Assembly,
    kernel::{Kernel, Report, RunError},
    part::Body,
};

use crate::run::{render, render_assembly, run, run_assembly};
use crate::worker::Session;

/// The headless kernel.
pub struct Headless;

impl Kernel for Headless {
    fn profile(&self) -> cad_document::api::kernel::KernelProfile {
        cad_document::api::kernel::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        run(body, out_dir)
    }

    fn render(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        render(body, out_dir)
    }

    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        run_assembly(a, out_dir)
    }

    fn render_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        render_assembly(a, out_dir)
    }

    fn keeps_runs(&self) -> bool {
        true
    }
}

/// The headless kernel with one FreeCAD process kept alive for the build
/// session: the rounds after the first skip the process start-up. The same
/// scripts run in it as per-run, and a protocol error retires it for per-run,
/// reported in the round's facts (`KernelFacts::worker`). `build` uses one
/// per call; `CAD_WORKER=off` runs every round per-run.
pub struct Persistent {
    session: Session,
    draws: bool,
}

impl Default for Persistent {
    fn default() -> Persistent {
        Persistent {
            session: Session::default(),
            draws: true,
        }
    }
}

impl Persistent {
    pub fn new() -> Persistent {
        Persistent::default()
    }

    /// One that never starts the GUI renderer: the SVG and PDF a design asks
    /// for are left unwritten and the rest is built (the conformance claim
    /// over headless artefacts, cad-asm-007 ruling 1; `cad-mcp demo`).
    pub fn undrawn() -> Persistent {
        Persistent {
            draws: false,
            ..Persistent::default()
        }
    }
}

impl Kernel for Persistent {
    fn profile(&self) -> cad_document::api::kernel::KernelProfile {
        cad_document::api::kernel::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        self.session.run(body, out_dir)
    }

    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        self.session.run_assembly(a, out_dir)
    }

    fn render(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        render(body, out_dir)
    }

    fn render_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        render_assembly(a, out_dir)
    }

    fn draws(&self) -> bool {
        self.draws
    }

    fn keeps_runs(&self) -> bool {
        true
    }
}
