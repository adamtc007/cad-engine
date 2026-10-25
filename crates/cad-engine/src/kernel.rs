//! The executor, as the loop sees it: something that runs a body and reports.
//! A trait so that the loop can be driven by a stand-in in tests; the real one
//! is the headless run of `cad-freecad`.

use std::path::Path;

use cad_freecad::api::{Report, RunError, Session, render, render_assembly, run, run_assembly};
use cad_lower::api::{assembly::Assembly, part::Body};

pub trait Kernel {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError>;

    /// Write the pages the body exports as SVG or PDF, from the document `run`
    /// saved: the GUI renderer, the second executor mode (V&S Appendix A).
    fn render(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        render(body, out_dir)
    }

    /// Run an assembly's document: its links to the parts' documents their
    /// own builds saved (T3.1). Per-run unless the kernel keeps a worker.
    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        run_assembly(a, out_dir)
    }

    /// Write the pages an assembly's drawing exports as SVG or PDF, from the
    /// document `run_assembly` saved, by the GUI renderer (T3.4).
    fn render_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        render_assembly(a, out_dir)
    }

    /// Whether this kernel draws with the GUI renderer at all. One that does
    /// not leaves the SVG and PDF a design asks for unwritten and out of its
    /// exports, and builds the rest: the conformance runner's default, which
    /// claims byte-stability for headless artefacts only (cad-asm-007 ruling 1).
    fn draws(&self) -> bool {
        true
    }

    /// Whether this kernel is FreeCAD as it is, so that a run of the same
    /// content kept in the shared store (`CAD_RUN_CACHE_DIR`) is what it
    /// would give. A kernel that wraps, doctors or counts another does not
    /// say so, and its builds are never answered from the store.
    fn keeps_runs(&self) -> bool {
        false
    }
}

/// The headless kernel.
pub struct Headless;

impl Kernel for Headless {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        run(body, out_dir)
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
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        self.session.run(body, out_dir)
    }

    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        self.session.run_assembly(a, out_dir)
    }

    fn draws(&self) -> bool {
        self.draws
    }

    fn keeps_runs(&self) -> bool {
        true
    }
}
