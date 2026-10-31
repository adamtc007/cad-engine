//! The executor, as the build's loop sees it (T5 rulings on cad-core-034-R4,
//! ruling 1): something that runs a lowered document and reports. The trait and
//! the types it speaks live here, on the document model's layer, so that each
//! substrate implements it without depending on another, or on the loop.

use std::collections::BTreeMap;
use std::path::Path;

use cad_board::api::ledger::KernelProfile;

use crate::assembly::Assembly;
use crate::model::Body;

/// A drawing object's `state` from a kernel with no drawing office: a typed
/// fact (W0007), not a failure (T5 rulings on cad-core-034-R6, ruling 2).
pub const NOT_EMITTED: &str = "not-emitted";

/// Facts reported back by the kernel, keyed as emitted (`body.volume`, ...).
/// See [`Kernel`]: the keys are the contract.
pub type Report = BTreeMap<String, String>;

/// Why a kernel gave no report.
#[derive(Debug)]
pub enum RunError {
    Io(std::io::Error),
    Launch(std::io::Error),
    /// The kernel ran but never wrote `RESULT done=True` to its facts;
    /// carries what it printed and the facts it wrote.
    Incomplete(String),
    /// The GUI wrote a page before it had drawn all of it, twice: each view
    /// with no geometry and each dimension with no value, named.
    Unsettled(Vec<String>),
    /// The installed kernel's schema is not the pinned one for a type the
    /// document touches (or the version has none pinned): each difference.
    SubstrateDrift(Vec<String>),
    /// This kernel does not do what was asked of it, named: a kernel says
    /// so, it does not guess (Law 8).
    NotOffered(&'static str),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Io(e) => write!(f, "io: {e}"),
            RunError::Launch(e) => write!(f, "launch the kernel: {e}"),
            RunError::Incomplete(out) => write!(f, "the kernel's run did not complete:\n{out}"),
            RunError::SubstrateDrift(drift) => write!(
                f,
                "the installed kernel is not the pinned substrate: {}",
                drift.join("; ")
            ),
            RunError::Unsettled(missing) => write!(
                f,
                "the GUI wrote the page before it was drawn, after a longer settle too: {}",
                missing.join(", ")
            ),
            RunError::NotOffered(what) => write!(f, "this kernel does not offer {what}"),
        }
    }
}

impl std::error::Error for RunError {}

/// A substrate, as the loop asks it: **the report's keys are the contract**
/// (T5 rulings on cad-core-034-R5, ruling 2). The loop and the parsers beside
/// this trait (`counts`, `frame`, `datum_frame`, `topology`, `view_geometry`,
/// `dimension_value`) read a report by these keys and no other; a kernel's
/// script prints them, lengths in millimetres, whatever its own units. A key
/// a kernel cannot say truly it does not print, and the loop says what that
/// costs: nothing is translated on the way back.
///
/// - `sketch.<object>.{solve,fully_constrained,dof,frame}`: `solve` 0 where the
///   kernel's solver took the sketch; `frame` is `origin|x|y`.
/// - `datum.<object>.frame`, as a sketch's.
/// - `feature.<object>.{state,vertices,edges,faces,wires,shells,solids,valid}`:
///   `state` is `ok` where the kernel holds nothing against the feature.
/// - `body.{valid,solids,volume,bbox,bounds,coms}`: `bbox` is the three
///   lengths, `bounds` the least corner then the greatest, `coms` each solid's
///   `volume:x,y,z`, joined by `;`.
/// - `kernel.version`, and `kernel.*` and `substrate.*` of what the run stood on.
/// - `topo.<object>.{Face,Edge,Vertex}<n>` and `tool.<object>.Face<n>`, one
///   line an element, as `topology` reads them. Its origin and history fields
///   are the element map of the first substrate.
/// - `topo.history`: `none` where the kernel keeps no history of its elements;
///   those fields are empty, and identity is decided by geometry per step.
/// - `view.*`, `own.*`, `dim.*`, `mark.*`, `drawing.*`: a drawing's, where the
///   kernel `drafts`; where not, `drawing.<object>.state` is [`NOT_EMITTED`].
///
/// The counts under `feature.*` are the kernel's own B-rep, held to the
/// prediction on its `profile`.
pub trait Kernel {
    /// The conventions of this kernel's boundary representation, which the
    /// board predicts on. No default: a substrate says what it is, and a
    /// wrapper says what it wraps.
    fn profile(&self) -> KernelProfile;

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError>;

    /// Write the pages the body exports as SVG or PDF, from the document `run`
    /// saved.
    fn render(&self, _body: &Body, _out_dir: &Path) -> Result<Report, RunError> {
        Err(RunError::NotOffered("rendering a body's pages"))
    }

    /// Run an assembly's document: its links to the parts' documents their
    /// own builds saved (T3.1). Per-run unless the kernel keeps a worker.
    fn run_assembly(&self, _a: &Assembly, _out_dir: &Path) -> Result<Report, RunError> {
        Err(RunError::NotOffered("an assembly's document"))
    }

    /// Write the pages an assembly's drawing exports as SVG or PDF, from the
    /// document `run_assembly` saved (T3.4).
    fn render_assembly(&self, _a: &Assembly, _out_dir: &Path) -> Result<Report, RunError> {
        Err(RunError::NotOffered("rendering an assembly's pages"))
    }

    /// Whether this kernel draws with a renderer at all. One that does not
    /// leaves the SVG and PDF a design asks for unwritten and out of its
    /// exports, and builds the rest: the conformance runner's default, which
    /// claims byte-stability for headless artefacts only (cad-asm-007 ruling 1).
    fn draws(&self) -> bool {
        true
    }

    /// Whether this kernel has a drawing office at all. One that does not
    /// builds the solid, reports each drawing object [`NOT_EMITTED`], and the
    /// loop holds nothing drawn against it.
    fn drafts(&self) -> bool {
        true
    }

    /// The STEP file this kernel wrote of one step, feature by feature, where
    /// it writes one: the loop holds each step to it through cad-inspect, as
    /// well as to the prediction.
    fn step_file(&self, _out_dir: &Path, _feature: &str) -> Option<std::path::PathBuf> {
        None
    }

    /// Whether this kernel is the pinned substrate as it is, so that a run of
    /// the same content kept in the shared store (`CAD_RUN_CACHE_DIR`) is what
    /// it would give. A kernel that wraps, doctors or counts another does not
    /// say so, and its builds are never answered from the store.
    fn keeps_runs(&self) -> bool {
        false
    }
}
