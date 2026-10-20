//! What `build` returns: structured, with nothing left to parse.

use cad_board::api::{Board, Facts, Word};
use cad_freecad::api::Counts;
use cad_lower::api::LowerError;
use cad_vocab::api::{ErroredSketch, Problem};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Every step checked, ran, and agreed with its prediction.
    Built,
    Failed,
}

/// Where a feature's facts came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The board predicted them and the kernel agreed.
    Predicted,
    /// The board could not predict them; the kernel's report was recorded.
    Settled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureFacts {
    pub label: String,
    pub facts: Facts,
    pub source: Source,
}

/// What the kernel said of the body as a whole.
#[derive(Clone, Debug, PartialEq)]
pub struct KernelFacts {
    pub valid: bool,
    pub solids: u32,
    pub volume: f64,
    /// Bounding box lengths in x, y, z, in mm.
    pub bbox: [f64; 3],
    pub version: Option<String>,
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
    /// A sketch did not solve, or is not fully constrained.
    Sketch {
        label: String,
        solve: String,
        fully_constrained: String,
    },
    /// A feature is not healthy in the kernel.
    Feature { label: String, state: String },
    /// The body is not one valid solid.
    Body { valid: String, solids: String },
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
    /// Features whose facts the kernel could not settle in the rounds allowed.
    Unsettled(Vec<String>),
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

#[derive(Clone, Debug)]
pub struct Outcome {
    pub status: Status,
    pub failures: Vec<Failure>,
    /// Everything the checker found, warnings included.
    pub problems: Vec<Problem>,
    /// The board, with the kernel's facts recorded where it settled them.
    pub board: Board,
    pub features: Vec<FeatureFacts>,
    pub kernel: Option<KernelFacts>,
    /// Features at the end with neither a prediction nor a kernel fact. A feature
    /// the board could not predict but the kernel settled is counted under
    /// `settled`, never here. Never silent: zero on a clean build.
    pub unpredicted: usize,
    /// Features the board could not predict whose facts the kernel supplied
    /// (disjoint from `unpredicted`).
    pub settled: Vec<String>,
    /// Sketches that errored: named, with the code of their first problem.
    pub errored: Vec<ErroredSketch>,
    /// Per sketch on the board, the ledger's DoF beside the solver's, where a kernel ran.
    pub dof: Vec<SketchDof>,
    /// The words legal at the end of the history, from the board.
    pub legal_moves: Vec<Move>,
    /// How many times the source was checked.
    pub rounds: usize,
}

pub fn word_name(w: Word) -> &'static str {
    match w {
        Word::Sketch => "sketch",
        Word::Pad => "pad",
        Word::Pocket => "pocket",
        Word::Fillet => "fillet",
        Word::Chamfer => "chamfer",
        Word::Pattern => "pattern",
    }
}
