//! What `build` returns: structured, with nothing left to parse.

use cad_board::api::core::Ops;
use cad_board::api::{
    assembly::{BomItemFacts, BoundingBox, FrameFacts, InterfaceId, MassFacts, Placement},
    board::{Board, Facts, Word},
    core::{Collision, Entry, Outline, Standing},
    drawing::DimensionId,
    select::{RefId, Resolution},
    shape::{ElementName, Topology},
};
use cad_document::api::kernel::Counts;
use cad_lower::api::lower::LowerError;
use cad_vocab::api::check::{ErroredSketch, Problem, QueryItem};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Every step checked, ran, and agreed with its prediction.
    Built,
    /// The design has holes (Law 12): everything before the first step that
    /// waits on a query was built and agreed with its prediction; the rest is
    /// pending, listed with its query, not failed. A design with a `tbd` part
    /// is Partial even when every step of its own history is built.
    Partial,
    /// Built as Built or Partial would say, and a limit of the design's
    /// brief or more not met (T8.10, ruling 5 on cad-core-044): the parts
    /// built, and the design is not read as a success.
    Breached,
    Failed,
}

/// A brief's statement's verdict in a state (T8.10; rulings 6 and 8 on
/// cad-core-044).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Within its bound (at 1e-3 mm), or, for a definition, measured.
    Met,
    /// Outside its bound: the figure, and by how much.
    NotMet,
    /// The board cannot read it yet: the reason.
    NotYetTestable,
}

/// A statement of the design's brief, judged in one state (T8.10): the
/// statement as written, the state (`None` for a design that draws none),
/// the verdict, the figure read, the bound, by how much it is over (at
/// most) or short (at least) where it is not met, and why where it cannot
/// be read. A *Facts record.
#[derive(Clone, Debug, PartialEq)]
pub struct VerdictFacts {
    pub statement: String,
    pub state: Option<String>,
    pub verdict: Verdict,
    pub figure: Option<f64>,
    pub bound: Option<f64>,
    pub by: Option<f64>,
    pub reason: Option<String>,
}

/// What one state's build gives the `realise` lines of the design
/// (cad-core-058; rulings 1, 2 and 6 on cad-core-057), beside each
/// realised instance's verdict among the brief's: the frame the brief's
/// boxes are held in, taken from the instance realising the brief's first
/// box (brief = drawn + `frame`, in mm; `None` where not taken, `from` then
/// why); the alternatives the realised paths lie under; the paths nothing
/// realises, and the instances realising no path, neither a fault. A
/// *Facts record.
#[derive(Clone, Debug, PartialEq)]
pub struct RealisedFacts {
    pub state: Option<String>,
    pub frame: Option<[f64; 3]>,
    pub from: String,
    pub draws: Vec<String>,
    pub not_drawn: Vec<String>,
    pub unanswered: Vec<String>,
}

/// Where a feature's facts came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The board predicted them and the kernel agreed.
    Predicted,
    /// The board could not predict them; the kernel's report was recorded.
    Settled,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeatureFacts {
    pub label: String,
    pub facts: Facts,
    pub source: Source,
    /// The step's class and conditions, as the board holds them
    /// (cad-core-004 ruling 5).
    pub record: StepRecord,
}

/// A step's class and conditions, written by the board that already knows
/// them, so the register reads them and parses no source (cad-core-004
/// ruling 5): the kind of feature, its profile's elements, how far it goes,
/// where its profile was sketched, and its length.
#[derive(Clone, Debug, PartialEq)]
pub struct StepRecord {
    pub(crate) kind: String,
    pub(crate) profile: String,
    pub(crate) extent: String,
    pub(crate) placed: String,
    pub(crate) length: Option<f64>,
    pub(crate) across_wall: Option<f64>,
    pub(crate) depth_over_thickness: Option<f64>,
    pub(crate) hole_over_wall: Option<f64>,
}

impl StepRecord {
    /// The kind of feature: `pad`, `pocket`, `revolve`, `fillet`, ….
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Its profile's elements by kind, `circle`, `4 line`, `1 arc 1 circle`;
    /// `-` for a step with no sketch.
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// How far it goes: `through`, `to-depth`, `up-to`; for a dress-up
    /// `edges` and the selector words naming them (`edges sides-of edges-of
    /// vertical`); the pattern's kind for a pattern; `-` otherwise.
    pub fn extent(&self) -> &str {
        &self.extent
    }

    /// The selector words its sketch was placed by (`top-of`), `plane` for a
    /// sketch on a plane, `-` for a step with no sketch.
    pub fn placed(&self) -> &str {
        &self.placed
    }

    /// The pad's length, a dress-up's size or a blind pocket's depth, mm.
    pub fn length(&self) -> Option<f64> {
        self.length
    }

    /// A dress-up's size over the wall its edges go across, r/t: the
    /// length of the pad its edges are selected from (cad-core-007 ruling 6).
    pub fn across_wall(&self) -> Option<f64> {
        self.across_wall
    }

    /// A blind pocket's depth over the thickness under the face it is
    /// sketched on: the pad's length, or what a blind cut left of it.
    pub fn depth_over_thickness(&self) -> Option<f64> {
        self.depth_over_thickness
    }

    /// A pocket of circles only: the largest circle's diameter over the
    /// thickness of the wall it is cut into.
    pub fn hole_over_wall(&self) -> Option<f64> {
        self.hole_over_wall
    }
}

/// What the kernel said of the body as a whole.
#[derive(Clone, Debug, PartialEq)]
pub struct KernelFacts {
    pub valid: bool,
    pub solids: u32,
    pub volume: f64,
    /// The centre of the body's volume in the part's frame, in mm.
    pub centre: Option<[f64; 3]>,
    /// Bounding box lengths in x, y, z, in mm.
    pub bbox: [f64; 3],
    /// The bounding box itself, its least and greatest corners, in mm: a
    /// part's envelope in its own frame. `None` from a kernel that does not say.
    pub bounds: Option<BoundingBox>,
    pub version: Option<String>,
    /// How the last round was run: `started`, `reused` or `restarted: why`
    /// (the session's worker, started again after a protocol error or
    /// idling), `per-run`, or `fallback: why` (run per-run after a protocol
    /// error, or because no worker could be started); empty from a kernel
    /// that does not say.
    pub worker: String,
    /// The worker's process id and how many workers its session has started
    /// (one held across calls shows the same id, one start), where the round
    /// was run in a worker.
    pub worker_pid: Option<u32>,
    pub worker_starts: Option<u32>,
    /// What the last round's process wrote to stderr (the kernel's own
    /// messages and its progress), as it wrote it; empty from a kernel that
    /// does not say. A failing round's carries it in `Failure::Kernel`.
    pub stderr: String,
    /// The substrate the run stood on, the build report's header: `None` from
    /// a kernel that does not say (a stand-in).
    pub substrate: Option<SubstrateFacts>,
}

/// The substrate a run stood on (V&S "Substrate change detection", the
/// runtime schema level): the FreeCAD version and revision, the OCCT it was
/// built with, two hashes over the lowering's types (the set hash, over the
/// properties the lowering sets; the chain hash, `schema`, over every property
/// of the types), the pinned schema it was compared with, and the drift: the
/// set-level drift a run was let go on with (the conformance runner's; a build
/// refuses on it), and the chain-level drift, reported and never a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubstrateFacts {
    /// The kernel's version (`1.1.4`).
    pub kernel: String,
    pub revision: String,
    pub occt: String,
    /// The set hash: over the properties the lowering sets.
    pub set_hash: String,
    /// The chain hash: over every property of the lowering's types.
    pub schema: String,
    pub pinned: String,
    pub drift: Vec<String>,
    pub chain_drift: Vec<String>,
}

/// A word legal at the end of the history, and the nodes its legality rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub word: Word,
    pub depends_on: Vec<String>,
}

/// A typed reason a build did not complete; each names what failed.
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// The base lexicon could not be built.
    Lexicon(String),
    /// The source has errors the kernel cannot settle.
    Check(Vec<Problem>),
    /// The checked program could not be lowered.
    Lower(LowerError),
    /// The kernel did not run to the end.
    Kernel(String),
    /// The installed FreeCAD is not the pinned substrate for a type the
    /// design touches, or its version has none pinned: each difference.
    SubstrateDrift(Vec<String>),
    /// A sketch did not solve, or is not fully constrained.
    Sketch {
        label: String,
        solve: String,
        fully_constrained: String,
    },
    /// A feature is not healthy in the kernel.
    Feature { label: String, state: String },
    /// The body is not one valid solid; `at` the first feature of the
    /// history whose own shape is not (the step a refutation is placed at,
    /// its validity and solid count then that feature's), where the kernel's
    /// per-feature facts name one.
    Body {
        valid: String,
        solids: String,
        at: Option<String>,
    },
    /// A sketch is not where the lowering assumed: a sketch on a face has the
    /// frame the face's plane gives, and the kernel says otherwise.
    Frame {
        label: String,
        expected: String,
        found: String,
    },
    /// The kernel's report for a feature is missing or malformed.
    NoCounts { label: String },
    /// The kernel's counts do not balance (Euler–Poincaré): not a solid.
    Unbalanced { label: String, counts: Counts },
    /// The board predicted one thing and the kernel reported another.
    Mismatch {
        feature: String,
        predicted: Facts,
        reported: Facts,
    },
    /// A step's B-rep and the STEP the kernel wrote of it, read by cad-inspect,
    /// are not one solid; or the file could not be read.
    StepContradicts { feature: String, why: String },
    /// Features whose facts the kernel could not settle in the rounds allowed,
    /// or dimensions never resolved in their views.
    Unsettled(Vec<String>),
    /// A sheet, view or dimension is not healthy in the kernel, or reported nothing.
    Drawing { label: String, state: String },
    /// A sheet was not written out: the executor failed, or left no file.
    Export {
        path: String,
        executor: Executor,
        detail: String,
    },
    /// The kernel's facts of an instance, or of the assembly, are not what the
    /// board predicted: its link's state, the box it fills, its volume; the
    /// number of instances, their total volume (`name` is the assembly's
    /// then).
    Instance {
        name: String,
        what: &'static str,
        predicted: String,
        reported: String,
    },
    /// A file could not be read.
    Read { path: String, why: String },
    /// A part the assembly names did not give its facts: its file could not
    /// be read, it is itself an assembly (not yet: an explicit gap), or its
    /// own build failed, with that build's failures.
    Part {
        name: String,
        file: String,
        why: String,
        failures: Vec<Failure>,
    },
    /// A dimension shows another value than the board's own number for it.
    DimensionMismatch {
        dimension: String,
        predicted: f64,
        reported: f64,
    },
    /// No alternative of a choice point verified: each alternative written,
    /// with what refuted it (V&S: Limits on rehearsal).
    NoSurvivor {
        choice: String,
        refutations: Vec<String>,
    },
    /// A mate closing a loop is not met where a travel's end stands
    /// (cad-core-043, T8.9): the sweep carries the travelling instance and
    /// what is mated beyond it in the tree and leaves the rest, so the loop
    /// is verified there as it is at rest (C0070), and an open one fails
    /// the build, never refused at check (the positions say whether it
    /// opens). `at` is the end, `30 deg` or `40 mm`; `gap` how far apart.
    LoopOpen {
        mate: String,
        instance: String,
        at: String,
        gap: String,
    },
    /// The build would need more kernel calls than its budget (200, or 50
    /// while rehearsing, unless `CAD_REHEARSAL_BUDGET` or the build says):
    /// the choice point rehearsal was at, empty where it was not rehearsing.
    RehearsalBudget {
        choice: String,
        used: u32,
        limit: u32,
    },
}

/// A sketch's degrees of freedom twice: as the board's ledger counts them from
/// the geometry and constraints, and as the kernel's solver reports them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchDof {
    pub label: String,
    pub ledger: i64,
    /// `None` where the kernel did not say.
    pub solver: Option<i64>,
}

/// An interface the part exposes, with what became of it: the reference it
/// resolves through, and whether the topology there is of its kind and size.
#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceFacts {
    pub name: String,
    pub kind: &'static str,
    /// The nominal diameter, in mm, for a kind sized by one.
    pub nominal: Option<f64>,
    pub fit: Option<&'static str>,
    /// A journal's or a bore's thread, its designation (`Tr16x4`; T6.5,
    /// cad-core-014 ruling 5).
    pub thread: Option<String>,
    /// The reference as it reads in source.
    pub reference: String,
    /// Resolved / Ambiguous / Lost, in words, with the elements.
    pub resolution: String,
    /// Resolved, and of its kind and size.
    pub resolved: bool,
}

/// An instance on the assembly, with what became of it: its part, whether
/// that part is tbd, where it is, and what the kernel reported of its link
/// (its state, the box its shape fills in the assembly's frame, and its
/// volume), each held against the board's prediction. An instance of a tbd
/// part with no envelope lowers to no object: its state is `pending`, and it
/// has no box or volume (cad-asm-001 ruling 2).
#[derive(Clone, Debug, PartialEq)]
pub struct InstanceFacts {
    pub name: String,
    pub part: String,
    pub tbd: bool,
    pub placement: Placement,
    pub state: String,
    pub bbox: Option<BoundingBox>,
    pub volume: Option<f64>,
    /// Its mass and centre of mass where it stands, from its part's (T7.3);
    /// `None` where the part states no density or is a placeholder.
    pub mass: Option<MassFacts>,
}

/// The assembly as a whole, from the kernel: how many instances its document
/// holds, and the total volume of the made parts' instances (a placeholder's
/// envelope is no part's volume, Law 12), each held against the board's; and
/// from the board, its mates, its DoF ledger and its interference.
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyFacts {
    pub instances: usize,
    pub volume: f64,
    /// The mates, in the order written.
    pub mates: Vec<MateFacts>,
    /// The assembly's DoF ledger, from the board.
    pub dof: AssemblyDofFacts,
    /// Each pair of placed shapes, with the volume they have in common.
    pub interference: Vec<InterferenceFacts>,
    /// The bill of materials `bom` recorded on the board, if it did: the
    /// instances by part, a sub-assembly's own bill nested one level.
    pub bom: Option<Vec<BomItemFacts>>,
    /// The balloons its drawing draws, each where the kernel reports it.
    pub balloons: Vec<BalloonFacts>,
    /// The bill tables its drawing draws, each at the size the kernel draws it.
    pub tables: Vec<TableFacts>,
    /// Each end of each `place :travel` (M4, T7.2): the assembly built with
    /// the instance there, what moves with it moved, and what interferes.
    pub travel: Vec<TravelFacts>,
    /// Each frame `frame-at` named, placed where the mates left the
    /// instances (T7.3).
    pub frames: Vec<FrameFacts>,
    /// The mass and centre of mass of the made instances that state a density,
    /// summed through the instances (T7.3); `None` where none states one.
    pub mass: Option<MassFacts>,
    /// The made instances that state no density, which the mass leaves out.
    pub massless: Vec<String>,
}

/// One end of a freedom's travel (`place :travel`, M4): the instance, the
/// end (in its freedom's unit, mm or deg), and the pairs whose shapes have
/// volume in common there, as the kernel read them; or why it was not built
/// there (its line not known until its parts are made, a build refused).
#[derive(Clone, Debug, PartialEq)]
pub struct TravelFacts {
    pub instance: String,
    pub at: f64,
    /// The unit `at` is in, the freedom's (cad-core-029 ruling OQ3): `deg`
    /// about a turn, `mm` along a slide.
    pub unit: String,
    pub interferes: Vec<(String, String)>,
    pub not_swept: Option<String>,
    /// What the freedom carries (the instance and each beyond it), the mass
    /// and centre of gravity of those that state a density, where they stand
    /// at this end (§5.9.2); `None` where none does or it was not swept.
    pub carried: Option<MassFacts>,
    /// The carried instances that state no density, left out of it.
    pub carried_massless: Vec<String>,
    /// How far the carried centre of gravity stands inside the support
    /// polygon, the hull of the clamped faces seen from above, in mm
    /// (negative: outside); `None` where there is no polygon or no centre.
    pub support_margin: Option<f64>,
    /// The support polygon's corners (x, y), counter-clockwise.
    pub support: Vec<[f64; 2]>,
    /// The dog rings the instance engages at this end, each with the ring
    /// it engages (`sleeve-1.dogs`, `wheel-1.dogs`): a sleeve's other
    /// selections (the dog row, T7.5b); empty where it carries none.
    pub engaged: Vec<(String, String)>,
}

/// A bill of materials table on an assembly drawing (cad-core-021 ruling 2):
/// its sheet, and how wide and high the kernel draws it in mm, its cells'
/// extent, which is the size the board predicted (the frame fit's).
#[derive(Clone, Debug, PartialEq)]
pub struct TableFacts {
    pub name: String,
    pub sheet: String,
    pub extent: [f64; 2],
}

/// A balloon on an assembly drawing (T3.4): the view it is drawn in, the
/// instance it points at, the item it shows, and where the kernel reports its
/// leader's tip and its bubble (the view's coordinates, unscaled), which is
/// where the board placed them.
#[derive(Clone, Debug, PartialEq)]
pub struct BalloonFacts {
    pub name: String,
    pub view: String,
    pub instance: String,
    pub item: u32,
    pub tip: [f64; 2],
    pub bubble: [f64; 2],
    /// The view's edge the tip is on (the instance's visible edge nearest
    /// its projected centre, cad-asm-004 ruling 3), by the kernel's name.
    pub edge: Option<String>,
}

/// A mate: its name, how it mates, its two ends (`instance.interface`), its
/// state (`solved` where the solver placed the instance it holds, `pending`
/// where it waits on a tbd part's interface, else `mated`),
/// and for a journal in a bore its fit (`Ø40 H7/g6: a clearance fit, …`) or
/// why the fit is open.
#[derive(Clone, Debug, PartialEq)]
pub struct MateFacts {
    pub name: String,
    pub mating: &'static str,
    pub ends: [String; 2],
    pub state: &'static str,
    pub fit: Option<String>,
}

/// The assembly's DoF ledger (Grübler–Kutzbach, V&S periodic table): six
/// per instance, a rigid part, less six for each grounded, less what the
/// joint each mated pair makes removes by the mate table; a pair whose mates
/// wait on a tbd part removes nothing yet (`pending` counts those mates).
/// `after` is the mobility after each mate, in the order written; `each`
/// the freedom each instance has left, named; `note` says the ledger is
/// necessary, not sufficient.
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyDofFacts {
    pub instances: u32,
    pub grounded: u32,
    pub removed: u32,
    pub mobility: i64,
    pub pending: u32,
    pub after: Vec<(String, i64)>,
    pub each: Vec<InstanceDofFacts>,
    /// The report nested through its sub-assemblies (T6.5): each body that
    /// moves, named by the instances it is in, a driven one counted 0.
    pub nested: Vec<cad_board::api::assembly::FreedomFacts>,
    pub note: &'static str,
}

/// An instance's freedom left, against the instance it is mated to nearer
/// the ground: how many, which, and whether it waits on a tbd part.
#[derive(Clone, Debug, PartialEq)]
pub struct InstanceDofFacts {
    pub name: String,
    pub dof: u32,
    pub freedoms: Vec<String>,
    pub pending: bool,
}

/// Two placed shapes and whether they meet. Where their predicted boxes are
/// apart they are clear by bounds, a sound prediction from recorded facts,
/// and the kernel is not asked (`volume` is `None`; cad-asm-001 ruling 9);
/// otherwise `volume` is the volume they have in common, a kernel fact, and
/// `interferes` where it is more than the tolerance; `distance` how far apart
/// the kernel finds them, and `touching` where they have nothing in common
/// and no distance between them (in contact: a saddle on its way), as
/// against apart, their boxes merely meeting (T6.6). `envelope` where one of
/// them is a tbd part's placeholder, not a part.
#[derive(Clone, Debug, PartialEq)]
pub struct InterferenceFacts {
    pub a: String,
    pub b: String,
    pub volume: Option<f64>,
    pub clear_by_bounds: bool,
    pub interferes: bool,
    pub distance: Option<f64>,
    pub touching: bool,
    pub envelope: bool,
}

/// Which executor wrote a file: the headless kernel, or the GUI's renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Executor {
    Headless,
    Gui,
}

/// A sheet written out: as what, where (relative to the output directory),
/// by which executor, and how many bytes it came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportFacts {
    /// The sheet or the solid written out, by name.
    pub of: String,
    pub format: &'static str,
    pub path: String,
    pub executor: Executor,
    pub bytes: u64,
}

/// A dimension on the drawing, with what became of it: the view's edge or
/// vertices it is drawn on and the solid's they depict, the board's own number
/// and the value the kernel shows, read back.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionFacts {
    pub name: String,
    pub view: String,
    pub kind: &'static str,
    /// Resolved / Ambiguous / Lost in the view, in words.
    pub resolution: String,
    pub view_refs: Vec<String>,
    pub refs: Vec<String>,
    /// The board's own number, once the dimension is Resolved in its view.
    pub predicted: Option<f64>,
    /// The value the kernel shows, once read back and agreed.
    pub measured: Option<f64>,
    /// The text the kernel draws it with (`50.00 mm`, `⌀40.00 mm`, `?`), once
    /// it has drawn it.
    pub text: Option<String>,
    /// Where the kernel placed its label: millimetres on the sheet from the
    /// view's centre, x across and y up, once it has drawn it.
    pub label: Option<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub(crate) status: Status,
    pub(crate) failures: Vec<Failure>,
    /// Everything the checker found, warnings included.
    pub(crate) problems: Vec<Problem>,
    /// The board, with the kernel's facts recorded where it settled them.
    pub(crate) board: Board,
    pub(crate) features: Vec<FeatureFacts>,
    pub(crate) kernel: Option<KernelFacts>,
    /// The density the part stated, kg/m³ (T7.3).
    pub(crate) density: Option<f64>,
    /// Features at the end with neither a prediction nor a kernel fact. A feature
    /// the board could not predict but the kernel settled is counted under
    /// `settled`, never here. Never silent: zero on a clean build.
    pub(crate) unpredicted: usize,
    /// Features the board could not predict whose facts the kernel supplied
    /// (disjoint from `unpredicted`).
    pub(crate) settled: Vec<String>,
    /// Sketches that errored: named, with the code of their first problem.
    pub(crate) errored: Vec<ErroredSketch>,
    /// Per sketch on the board, the ledger's DoF beside the solver's, where a kernel ran.
    pub(crate) dof: Vec<SketchDof>,
    /// The words legal at the end of the history, from the board.
    pub(crate) legal_moves: Vec<Move>,
    /// The interfaces the part exposes, each with its resolution.
    pub(crate) interfaces: Vec<InterfaceFacts>,
    /// The holes in the design, each with what it blocks (Law 12).
    pub(crate) queries: Vec<QueryItem>,
    /// The dimensions on the drawing, each with its value predicted and read back.
    pub(crate) dimensions: Vec<DimensionFacts>,
    /// The sheets written out, each with the executor that wrote it.
    pub(crate) exports: Vec<ExportFacts>,
    /// How many times the source was checked.
    pub(crate) rounds: usize,
    /// The picture drawn, where one was asked for (`render`).
    pub(crate) rendered: Option<RenderFacts>,
    /// The shapes the kernel reported in the last round, by feature label: what
    /// a part's interfaces resolved to is read from them (a built design only).
    pub(crate) topology: Option<Topology>,
    /// The instances on the assembly, each with its link's facts.
    pub(crate) instances: Vec<InstanceFacts>,
    /// The assembly's own facts, where it was run.
    pub(crate) assembly: Option<AssemblyFacts>,
    /// What rehearsal did at the choice points, where the design has any.
    pub(crate) rehearsal: Option<RehearsalFacts>,
    /// The build's kernel calls against its budget, and the rounds answered
    /// from earlier runs.
    pub(crate) budget: BudgetFacts,
    /// Each part file's own tree, by the file as the design names it, from
    /// its own build: what the outline grafts under the part.
    pub(crate) parts: Vec<(String, Entry)>,
    /// An assembly's parts' own steps, each with its record, under the
    /// names of the parts that hold it, outermost first (`headstock.housing`;
    /// cad-core-009 ruling 1): a part file's once, by the first part made
    /// of it.
    pub(crate) part_features: Vec<(String, FeatureFacts)>,
    /// The candidates of every reference still Ambiguous once the kernel has
    /// said what the shape is, lettered, with the selectors that pick each
    /// (V&S Selection, layer 3).
    pub(crate) candidates: Vec<crate::candidates::Candidate>,
    /// The liveness ledger, beside the three (T4.2).
    pub(crate) liveness: LivenessFacts,
    /// A design of alternatives (`variant`, T7.2): each variant by its name,
    /// built as a design of its own — its instances, mobility, interference
    /// and bill its own. This outcome is the first's; empty where the design
    /// has none.
    pub(crate) variants: Vec<(String, Outcome)>,
    pub(crate) not_emitted: Vec<String>,
    /// The statements of the brief the design brings in, as its check gave
    /// them (T8.10): what `brief_verdicts` judges.
    pub(crate) statements: Vec<cad_vocab::api::brief::concept::Statement>,
    /// Each statement's verdict in each state it holds in, in the order
    /// written (T8.10), then each realised instance's in each state
    /// (cad-core-058); empty where the design brings in no brief.
    pub(crate) brief: Vec<VerdictFacts>,
    /// This build's `realise` lines judged against the brief's boxes in its
    /// state (cad-core-058), what `brief_verdicts` gathers.
    pub(crate) judged: Option<cad_vocab::api::brief::realise::Judged>,
    /// Each state's frame, alternatives drawn, paths not drawn and
    /// instances answering to no path (cad-core-058); empty where the
    /// design realises nothing.
    pub(crate) realised: Vec<RealisedFacts>,
}

/// The liveness ledger (T4.2; V&S, the T4 entry gate), beside the three:
/// how the build's references and interfaces stand once the kernel has said
/// what the shape is, Resolved, Ambiguous, Lost or Pending; the steps the
/// board could not predict and the kernel settled, each by its label and
/// why (bounded, and explained step by step); the kernel calls made and the
/// wall-clock the build took. An assembly's counts its parts' own builds
/// with its own, a part's steps named by the part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LivenessFacts {
    pub resolved: u32,
    pub ambiguous: u32,
    pub lost: u32,
    pub pending: u32,
    pub needs_rehearsal: Vec<(String, String)>,
    pub kernel_calls: u32,
    pub wall_clock_ms: u64,
}

impl LivenessFacts {
    /// The references and interfaces of `board`, and the steps of `settled`
    /// (the features the kernel settled), each with the gap the board met.
    pub(crate) fn of(board: &Board, settled: &[String]) -> LivenessFacts {
        let mut out = LivenessFacts::default();
        let mut count = |s: Option<Standing>| match s {
            Some(Standing::Resolved) => {
                out.resolved = out.resolved.saturating_add(1);
            }
            Some(Standing::Ambiguous) => {
                out.ambiguous = out.ambiguous.saturating_add(1);
            }
            Some(Standing::Lost) => out.lost = out.lost.saturating_add(1),
            Some(Standing::Pending) => {
                out.pending = out.pending.saturating_add(1);
            }
            None => {}
        };
        // a re-exposed interface stands as its instance's part's does (OQ6)
        for r in board.iter::<RefId>() {
            count(board.standing(r));
        }
        for i in board.iter::<InterfaceId>() {
            count(board.resolution(i).map(Resolution::standing));
        }
        out.needs_rehearsal = settled
            .iter()
            .map(|label| {
                let why = board
                    .find(label)
                    .map(|id| match board.postcondition(id) {
                        Err(gap) => format!("{gap:?}"),
                        Ok(_) => "settled by the kernel".to_owned(),
                    })
                    .unwrap_or_default();
                (label.clone(), why)
            })
            .collect();
        out
    }

    /// These and a part's, its steps named by the part.
    pub(crate) fn with_part(mut self, part: &str, other: &LivenessFacts) -> LivenessFacts {
        self.resolved = self.resolved.saturating_add(other.resolved);
        self.ambiguous = self.ambiguous.saturating_add(other.ambiguous);
        self.lost = self.lost.saturating_add(other.lost);
        self.pending = self.pending.saturating_add(other.pending);
        self.needs_rehearsal.extend(
            other
                .needs_rehearsal
                .iter()
                .map(|(l, why)| (format!("{part}.{l}"), why.clone())),
        );
        self
    }
}

/// A build's kernel calls (cad-asm-003 rulings 4 and 5): the calls made and
/// the most allowed (`used/limit`, always reported), and the rounds answered
/// from an earlier run of the same content into the same place, `shared`
/// with a fork before and `repeated` of the round's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BudgetFacts {
    pub used: u32,
    pub limit: u32,
    pub shared: u32,
    pub repeated: u32,
    /// Rounds answered from a run an earlier build kept on disk
    /// (`CAD_RUN_CACHE=on`).
    pub kept: u32,
    /// The design's kernel calls: every variant's where it has them (each
    /// spends `limit` of its own, cad-core-028 ruling OQ3), else `used`.
    pub total: u32,
}

/// What rehearsal did at a design's choice points (V&S: Planning and
/// rehearsal, "Limits on rehearsal"): each choice point with the alternative
/// that settled it and what refuted the others; every fork played, the
/// chosen one marked and the discarded kept as evidence, each with its
/// facts; and the kernel calls made against the build's budget
/// (`rehearsal_budget: used/limit`). The proof-carrying runbook.
#[derive(Clone, Debug, PartialEq)]
pub struct RehearsalFacts {
    pub choices: Vec<ChoiceFacts>,
    pub forks: Vec<ForkFacts>,
    /// Kernel calls made in the build, and the most it may make.
    pub budget: (u32, u32),
}

/// A choice point: its name, the step it belongs to, the part file it is
/// in (an assembly's part; `None` for the design built), the alternatives
/// as written, the one that settled it (`None` where none did), and each
/// alternative refuted, with what refuted it.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceFacts {
    pub name: String,
    pub step: String,
    pub part: Option<String>,
    pub alternatives: Vec<String>,
    pub chosen: Option<usize>,
    pub refutations: Vec<(String, String)>,
}

/// A fork played: the alternative taken at each choice point, in order;
/// whether every step verified (predicted == facts, no failure) and whether
/// it is the one chosen; the tier it was refuted at (`intent`, by the
/// checker, no kernel call; `realised`, by the kernel's facts) and what
/// refuted it; the facts it built; its kernel calls; the rounds it was
/// served from the prefix it shares with a fork before it; and the rounds
/// that asked again of a body it had run itself (the round after a fact is
/// learned), answered from that run (one source, one kernel, one result).
#[derive(Clone, Debug, PartialEq)]
pub struct ForkFacts {
    pub alternatives: Vec<String>,
    pub verified: bool,
    pub chosen: bool,
    pub tier: &'static str,
    pub refutation: Option<String>,
    pub features: Vec<FeatureFacts>,
    pub volume: Option<f64>,
    pub kernel_calls: u32,
    pub shared: u32,
    pub repeated: u32,
}

/// A picture of a design, drawn as a PNG: of which sheet or view, where, by
/// which executor, rasterised by which tool, and how many bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderFacts {
    pub of: String,
    pub png: std::path::PathBuf,
    pub executor: Executor,
    pub rasteriser: &'static str,
    /// Whether the GUI needed a second, longer settle to draw the page.
    pub retried: bool,
    pub bytes: u64,
}

impl Outcome {
    /// Each variant of a design of alternatives, by name, as it built (T7.2,
    /// `variant`); empty where the design has none.
    /// The shapes the kernel reported on the last round, by board label.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn shapes(&self) -> Option<&cad_board::api::shape::Topology> {
        self.topology.as_ref()
    }

    /// The sheets this kernel has no drawing office to draw (W0007), by name.
    pub fn not_emitted(&self) -> &[String] {
        &self.not_emitted
    }

    /// The verdicts on the design's brief (`brief`, T8.10): each statement
    /// in each state it holds in, in the order written.
    pub fn brief(&self) -> &[VerdictFacts] {
        &self.brief
    }

    /// Each state's frame, alternatives drawn, paths not drawn and
    /// instances answering to no path, where the design says what it
    /// realises of its brief (cad-core-058).
    pub fn realised(&self) -> &[RealisedFacts] {
        &self.realised
    }

    pub fn variants(&self) -> &[(String, Outcome)] {
        &self.variants
    }

    /// The interfaces the part exposes, each with its resolution.
    pub fn interfaces(&self) -> &[InterfaceFacts] {
        &self.interfaces
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn failures(&self) -> &[Failure] {
        &self.failures
    }

    /// Everything the checker found, warnings included.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// The board, with the kernel's facts recorded where it settled them.
    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn features(&self) -> &[FeatureFacts] {
        &self.features
    }

    /// An assembly's parts' own steps, each with its record, under the
    /// names of the parts that hold it (`headstock.housing`), so the register
    /// reads a part's steps as it reads a design's (cad-core-009 ruling 1).
    pub fn part_features(&self) -> &[(String, FeatureFacts)] {
        &self.part_features
    }

    pub fn kernel(&self) -> Option<&KernelFacts> {
        self.kernel.as_ref()
    }

    /// The part's mass and where its centre lies in its own frame: the
    /// kernel's volume and centre of volume at the density the part stated
    /// (T7.3); `None` where it states none or the kernel said no centre.
    /// An assembly's is the sum through its instances.
    pub fn mass(&self) -> Option<MassFacts> {
        if let Some(a) = self.assembly() {
            return a.mass;
        }
        let (k, rho) = (self.kernel()?, self.density?);
        Some(MassFacts {
            kg: k.volume * rho * 1e-9,
            centre: k.centre?,
        })
    }

    /// Features at the end with neither a prediction nor a kernel fact. A feature
    /// the board could not predict but the kernel settled is counted under
    /// `settled`, never here. Never silent: zero on a clean build.
    pub fn unpredicted(&self) -> usize {
        self.unpredicted
    }

    /// Features the board could not predict whose facts the kernel supplied
    /// (disjoint from `unpredicted`).
    pub fn settled(&self) -> &[String] {
        &self.settled
    }

    /// Sketches that errored: named, with the code of their first problem.
    pub fn errored(&self) -> &[ErroredSketch] {
        &self.errored
    }

    /// Per sketch on the board, the ledger's DoF beside the solver's, where a kernel ran.
    pub fn dof(&self) -> &[SketchDof] {
        &self.dof
    }

    /// The words legal at the end of the history, from the board.
    pub fn legal_moves(&self) -> &[Move] {
        &self.legal_moves
    }

    /// How many times the source was checked.
    pub fn rounds(&self) -> usize {
        self.rounds
    }

    /// The liveness ledger: how the references and interfaces stand, the
    /// steps the kernel settled and why, the kernel calls and the wall-clock.
    pub fn liveness(&self) -> &LivenessFacts {
        &self.liveness
    }

    /// The candidates of every reference still Ambiguous, lettered A, B, C
    /// …, each with the selectors that would pick it alone: what `render`
    /// balloons on a view, and what is written back as the answer.
    pub fn candidates(&self) -> &[crate::candidates::Candidate] {
        &self.candidates
    }

    /// The picture drawn, where one was asked for.
    pub fn rendered(&self) -> Option<&RenderFacts> {
        self.rendered.as_ref()
    }

    /// The holes in the design, each with what it blocks (Law 12).
    pub fn queries(&self) -> &[QueryItem] {
        &self.queries
    }

    /// The dimensions on the drawing, each with its value predicted and read back.
    pub fn dimensions(&self) -> &[DimensionFacts] {
        &self.dimensions
    }

    /// The sheets written out, each with the executor that wrote it.
    pub fn exports(&self) -> &[ExportFacts] {
        &self.exports
    }

    /// The instances on the assembly, each with its link's facts.
    pub fn instances(&self) -> &[InstanceFacts] {
        &self.instances
    }

    /// The assembly's own facts, where it was run.
    pub fn assembly(&self) -> Option<&AssemblyFacts> {
        self.assembly.as_ref()
    }

    /// What rehearsal did at the choice points; `None` for a design with none.
    pub fn rehearsal(&self) -> Option<&RehearsalFacts> {
        self.rehearsal.as_ref()
    }

    /// The build's kernel calls against its budget, and the rounds
    /// answered from earlier runs.
    /// The design's outline (V&S: The outline), `design` its root's name:
    /// every node with its scope path, kind, state and the facts the kernel
    /// returned, each part made in a file of its own holding that file's
    /// own outline; refused where the tree cannot be printed unambiguously.
    pub fn outline(&self, design: &str) -> Result<Outline, Collision> {
        Outline::of(self.tree(design))
    }

    /// The reverse lookup (V&S: The outline): the outline node a kernel
    /// element of the shape of `feature` is located at, as its id (for
    /// `Outline::path_of`): the named node whose resolution holds it, else
    /// the feature whose shape it is in. `None` for no feature so labelled.
    pub fn locate(&self, feature: &str, element: &str) -> Option<String> {
        let base = self.board.find(feature)?;
        Some(self.board.locate(base, &ElementName::new(element)))
    }

    /// The design's tree, unchecked, for a design that names this one.
    pub(crate) fn tree(&self, design: &str) -> Entry {
        // what the kernel ran: each feature it reported, each sketch it solved
        let realised = |label: &str| {
            self.features.iter().any(|f| f.label == label)
                || self
                    .dof
                    .iter()
                    .any(|d| d.label == label && d.solver.is_some())
        };
        self.board.tree_with(
            design,
            &|file| {
                self.parts
                    .iter()
                    .find(|(f, _)| f == file)
                    .map(|(_, e)| e.children().to_vec())
            },
            &realised,
        )
    }

    pub fn budget(&self) -> BudgetFacts {
        self.budget
    }
}

/// The dimensions on a board, with what became of each.
pub(crate) fn dimensions(board: &Board) -> Vec<DimensionFacts> {
    board
        .iter::<DimensionId>()
        .into_iter()
        .filter_map(|id| {
            let d = board.get(id)?;
            let view = board.get(d.annotates())?.name().to_owned();
            let names = |v: &[cad_board::api::shape::ElementName]| {
                v.iter().map(|n| n.as_str().to_owned()).collect::<Vec<_>>()
            };
            let (resolution, view_refs, refs, predicted) = match board.resolution(id) {
                None => ("not yet drawn".to_owned(), Vec::new(), Vec::new(), None),
                Some(Resolution::Resolved(r)) => (
                    format!("resolved in `{view}`"),
                    names(r.view_refs()),
                    names(r.refs()),
                    Some(r.value()),
                ),
                Some(Resolution::Ambiguous(c)) => (
                    format!("ambiguous in `{view}`: {} readings", c.as_slice().len()),
                    Vec::new(),
                    Vec::new(),
                    None,
                ),
                Some(Resolution::Lost(_)) => {
                    (format!("lost in `{view}`"), Vec::new(), Vec::new(), None)
                }
                Some(Resolution::Pending(q)) => (
                    format!("pending: {}", q.missing),
                    Vec::new(),
                    Vec::new(),
                    None,
                ),
            };
            Some(DimensionFacts {
                name: d.name().to_owned(),
                view,
                kind: d.kind().name(),
                resolution,
                view_refs,
                refs,
                predicted,
                measured: board.dimension_value(id),
                text: None,
                label: None,
            })
        })
        .collect()
}

/// The interfaces on a board, with what became of each.
pub(crate) fn interfaces(board: &Board) -> Vec<InterfaceFacts> {
    board
        .iter::<InterfaceId>()
        .into_iter()
        .filter_map(|id| {
            let i = board.get(id)?;
            let check = board.interface_check(id);
            // resolved at the tip, whatever cursor `expose` ran at
            let resolved = matches!(board.resolution(id), Some(Resolution::Resolved(_)))
                && matches!(check, Some(Ok(())));
            let resolution = match check {
                Some(Err(m)) => format!(
                    "{}; but it declares {} and is {}",
                    board.describe_interface(id),
                    m.expected(),
                    m.found()
                ),
                Some(Ok(())) | None => board.describe_interface(id),
            };
            Some(InterfaceFacts {
                name: i.name().to_owned(),
                kind: i.kind().name(),
                nominal: i.nominal(),
                fit: i.fit().map(|f| f.class()),
                thread: i.offer().thread.map(|t| t.designation()),
                reference: board.describe_ref(i.reference()),
                resolution,
                resolved,
            })
        })
        .collect()
}
