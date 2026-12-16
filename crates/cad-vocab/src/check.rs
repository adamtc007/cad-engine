//! The checker: symbolic execution of the word stream against a cad-board Board.
//!
//! Every word has a declared signature, held in the lexicon or in a definition.
//! The checker verifies stack effects against it, and at each word asks the
//! board whether the word is legal here and, if not, reports the board's Why.
//! A definition's declared signature is checked against the effect inferred
//! from its body; a stack comment is checked against the word it follows.
//!
//! The Board returned is the *predicted* board (intent tier, Law 5): a sketch
//! whose DoF ledger balances is recorded as solved to zero, and a pad or
//! pocket as built with the facts the board predicts for it. Nothing here asks
//! the kernel or the solver; rehearsal replaces these predictions with facts.
//!
//! Nothing is hidden state. A word's inputs are on the stack; its named
//! values (`:at 10 mm`, `:as hole`) follow it and belong to it.

use cad_board::api::core::{Moves, Ops, Order};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use cad_board::api::ledger::KernelProfile;
use cad_board::api::{
    assembly::{
        Envelope, InstanceId, InterfaceId, Mate, MateId, PartFacts, PartInterface, Placement,
    },
    board::{Board, Facts, NodeFact, NodeId, PartId, TurnAxis, Verdict},
    core::Cursor,
    drawing::{DimensionId, GroupId, GroupSlot, Projection, SheetId, ViewGeometry, ViewId},
    kinds::{ConstraintKind, DatumKind, FeatureKind, SketchGeometryKind},
    ledger::{ProfileShape, SketchDof, Unsupported},
    select::{DatumId, Query, RefId, Resolution},
    shape::{Footprint, Frame, FrameOrigin, Region, Topology, Vec3},
};
use dsl_diagnostics::DiagnosticSeverity;
#[cfg(any(test, feature = "test-fixtures"))]
use dsl_diagnostics::{Diagnostic, DiagnosticBag};

use crate::geom::{Profile, ProfileKind};
use crate::lexicon::{Entry, Lexicon, Op, Vocab};
use crate::pack::Turn;
use crate::problem::{Missing, NamedWhy, Problem, ProblemKind};
use crate::program::{Axis, PatternKind, Program};
use crate::reader::{self, StackComment, Token, TokenKind};
use crate::types::{Literal, Loc, Param, Plane, Signature, Terminator, Ty, Unit};
// what the tests below name, which the machine itself no longer does
#[cfg(test)]
use crate::program::Item;
#[cfg(test)]
use cad_board::api::board::{FeatureState, SketchState};

/// Words about this long are factored (V&S: Vocabulary discipline).
pub(crate) const LONG_DEFINITION: usize = 7;
/// More than this many different kinds of input take named values (rule 11 as
/// amended 2026-10-19: like-unit groups stay positional).
pub(crate) const MAX_INPUT_KINDS: usize = 2;

/// What `check` returns: the predicted board, the problems found, the types
/// left on the stack, and how many builds could not be predicted.
#[derive(Debug)]
pub struct Report {
    pub(crate) board: Board,
    /// The numbers the tokens gave, in history order, for lowering.
    pub(crate) program: Program,
    /// The features whose solids are left on the stack, bottom first: what the
    /// source produced, by identity (read by tests only, as `stack` is).
    #[cfg(any(test, feature = "test-fixtures"))]
    pub(crate) solids: Vec<NodeId>,
    /// The interfaces left on the stack: what the part exposes, by identity.
    pub(crate) exposed: Vec<InterfaceId>,
    pub(crate) problems: Vec<Problem>,
    /// The words the source defined, in the order written, as `vocabulary`
    /// serves them (their pack given at [`Report::vocabulary`]), then the
    /// words its libraries brought in, each under its library's name.
    pub(crate) definitions: Vec<Vocab>,
    /// The libraries the source names, in order, each with the content hash
    /// of the source it was read from (`None` for one not read).
    pub(crate) libraries: Vec<(String, Option<cad_board::api::core::Hash>)>,
    /// The files the source imports, as written, in order (T4.3).
    pub(crate) imports: Vec<String>,
    #[cfg(any(test, feature = "test-fixtures"))]
    pub(crate) stack: Vec<Ty>,
    /// Builds the board could not predict and `known` does not cover: the
    /// kernel's word is still needed. A feature `known` settles is in `settled`.
    pub(crate) unpredicted: usize,
    /// Features the board could not predict whose facts came from `known`.
    pub(crate) settled: Vec<String>,
    /// Sketches that errored, in the order written: each is on no board, but
    /// still has a name, the code of its first problem, and a place.
    pub(crate) errored: Vec<ErroredSketch>,
    /// The holes in the design (Law 12), in the order written: open
    /// questions, not errors.
    pub(crate) queries: Vec<QueryItem>,
    /// The parts made in files of their own that `part` named, in the order
    /// written: what the runtime builds, each as its own design.
    pub(crate) part_files: Vec<PartFile>,
    /// Each view put on a sheet, where the source made it: held against its
    /// sheet again once the part's box is a fact.
    pub(crate) sheet_views: Vec<(cad_board::api::drawing::ViewId, Loc)>,
    pub(crate) section_views: Vec<(cad_board::api::drawing::ViewId, Loc)>,
    /// Each `frame-at`, placed where the mates left the instances (T7.3).
    pub(crate) frames: Vec<cad_board::api::assembly::FrameFacts>,
    /// The part's density in kg/m³, from `density` or an `adopt :density`.
    pub(crate) density: Option<f64>,
    /// The statements of the brief the design brings in (T8.10), checked
    /// against it, in the order written; the product's own not among them.
    pub(crate) brief: Vec<crate::brief::Statement>,
    /// The brief's conceptual level (T8.8): the tree, its connections, where
    /// the design stands and its open questions; `None` where no brief is
    /// checked or brought in, or it states no product.
    pub(crate) concept: Option<crate::brief::Concept>,
    /// The paths of the brief the design realises, as its `realise` lines
    /// say (cad-core-058), each checked.
    pub(crate) realised: Vec<crate::brief::realise::Realised>,
}

/// A part made in a file of its own, as `part` names it: the file as written
/// (relative to the file that names it), the name it is known by here, and
/// where. Opaque: made only through `PartFile::new` (cad-asm-001b ruling 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartFile {
    file: String,
    name: String,
    loc: Loc,
}

impl PartFile {
    /// A part made in `file`, known here as `name`, named at `loc`; refused,
    /// with why, unless `file` is a relative `.cad` path (cad-asm-001 ruling 4).
    pub(crate) fn new(file: String, name: String, loc: Loc) -> Result<PartFile, String> {
        match part_file_refusal(&file) {
            Some(why) => Err(why),
            None => Ok(PartFile { file, name, loc }),
        }
    }

    /// The file it is made in, as written.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The name it is known by here.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn loc(&self) -> Loc {
        self.loc
    }
}

/// The recorded facts of the parts made in files of their own, by the file
/// as `part` writes it: what their own builds gave.
pub type Parts = BTreeMap<String, PartFacts>;

/// The interfaces the parts made in files of their own declare, by the file
/// as `part` writes it: what their own checks found, before any build.
pub type Offers = BTreeMap<String, Vec<PartInterface>>;

/// A hole in the design (Law 12), as `check` lists it: the node that holds
/// it, what is missing, the kind of value that would fill it, the later steps
/// and interfaces that wait on it, and where the `?` or the `tbd` was written.
#[derive(Clone, Debug, PartialEq)]
pub struct QueryItem {
    pub node: String,
    pub missing: String,
    pub kind: &'static str,
    pub blocks: Vec<String>,
    /// What would fill the hole: a literal of its unit, the words that make a
    /// value of its kind, or for a part the words that draw one.
    pub fills: Vec<String>,
    /// What the steps predicted past it hold while: the bound on the number
    /// that keeps each in the shape class its word sets out (`Ø < 80 mm, so
    /// `bored` stays strictly inside the face it enters`). Empty where nothing
    /// past it is predicted, or nothing needs a bound.
    pub holds_while: Vec<String>,
    pub loc: Loc,
}

/// The code of the information diagnostic a query is shown as, at its span
/// (cad-ref-004 ruling 6): a hole is not a problem, so not a C-code.
pub const QUERY_CODE: &str = "Q0001";

impl QueryItem {
    /// The query as one line, for a diagnostic at its span.
    pub fn message(&self) -> String {
        let mut m = format!(
            "pending (Law 12): {}; filled by {}",
            self.missing,
            self.fills.join(" or ")
        );
        if !self.blocks.is_empty() {
            m.push_str(&format!("; waiting on it: {}", self.blocks.join(", ")));
        }
        if !self.holds_while.is_empty() {
            m.push_str(&format!(
                "; predicted while {}",
                self.holds_while.join("; ")
            ));
        }
        m
    }
}

impl Report {
    /// The holes in the design, each with what it blocks.
    pub fn queries(&self) -> &[QueryItem] {
        &self.queries
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    /// The board, the report done with.
    pub fn into_board(self) -> Board {
        self.board
    }

    /// The numbers the tokens gave, in history order, for lowering.
    pub fn program(&self) -> &Program {
        &self.program
    }

    /// The features whose solids are left on the stack, bottom first: what the
    /// source produced, by identity.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn solids(&self) -> &[NodeId] {
        &self.solids
    }

    /// The interfaces left on the stack: what the part exposes, by identity.
    pub fn exposed(&self) -> &[InterfaceId] {
        &self.exposed
    }

    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn stack(&self) -> &[Ty] {
        &self.stack
    }

    /// Builds the board could not predict and `known` does not cover: the
    /// kernel's word is still needed. A feature `known` settles is in `settled`.
    pub fn unpredicted(&self) -> usize {
        self.unpredicted
    }

    /// Features the board could not predict whose facts came from `known`.
    pub fn settled(&self) -> &[String] {
        &self.settled
    }

    /// Sketches that errored, in the order written: each is on no board, but
    /// still has a name, the code of its first problem, and a place.
    pub fn errored(&self) -> &[ErroredSketch] {
        &self.errored
    }

    /// The interfaces this design offers, as it declares them (their
    /// geometry is its build's): what an assembly that names it as a part
    /// may mate at, before it is built. An assembly (a sub-assembly, from
    /// above) offers only what it exposes outward from its instances, placed
    /// where they are; its tbd parts' interfaces are its own business.
    pub fn offers(&self) -> Vec<PartInterface> {
        let ids = self.board.iter::<InterfaceId>();
        if self.board.iter::<InstanceId>().is_empty() {
            return ids
                .into_iter()
                .filter_map(|i| {
                    self.board
                        .get(i)
                        .map(cad_board::api::assembly::Interface::offer)
                })
                .collect();
        }
        ids.into_iter()
            .filter_map(|i| self.board.offer_through(i))
            .collect()
    }

    /// The parts made in files of their own that `part` named, in the order
    /// written: what the runtime builds, each as its own design.
    pub fn part_files(&self) -> &[PartFile] {
        &self.part_files
    }

    /// Each frame `frame-at` named, in the order written, placed where the
    /// mates left the instances; one whose interfaces are not yet known is
    /// not here (Law 12).
    /// The part's density in kg/m³ (T7.3): what `density` said, or an
    /// import's `adopt :density`; `None` where the part states none.
    pub fn density(&self) -> Option<f64> {
        self.density
    }

    pub fn frames(&self) -> &[cad_board::api::assembly::FrameFacts] {
        &self.frames
    }

    /// The statements of the brief the design brings in (`brief`, T8.10),
    /// checked against it: what the build gives a verdict.
    pub fn brief(&self) -> &[crate::brief::Statement] {
        &self.brief
    }

    /// The conceptual level of the brief checked, or brought in (T8.8,
    /// cad-core-047): reported with no kernel.
    pub fn concept(&self) -> Option<&crate::brief::Concept> {
        self.concept.as_ref()
    }

    /// The paths of the brief the design realises (`realise`, cad-core-058),
    /// each with the box each of its instances stands in: what the build
    /// judges.
    pub fn realised(&self) -> &[crate::brief::realise::Realised] {
        &self.realised
    }

    /// Each view of the part's solid held against its sheet with `solid`,
    /// the part's box as the kernel reported it (cad-asm-005 ruling 3): a
    /// refusal naming each overrun (C0089), as the check gives for a view of
    /// an assembly before anything is built.
    pub fn views_off_sheet(&self, solid: &cad_board::api::assembly::BoundingBox) -> Vec<Problem> {
        self.sheet_views
            .iter()
            .chain(&self.section_views)
            .filter_map(|(view, loc)| {
                let over = tenths(self.board.off_sheet(*view, Some(solid)));
                let v = self.board.get(*view)?;
                let sheet = self.board.get(v.sheet())?.name().to_owned();
                let item = v.name().to_owned();
                (!over.is_empty())
                    .then(|| Problem::new(ProblemKind::OffSheet { sheet, item, over }, *loc))
            })
            .collect()
    }
}

/// Each overrun with its amount as the refusal says it, in mm to a tenth.
fn tenths(
    over: Vec<(cad_board::api::drawing::OffSheet, f64)>,
) -> Vec<(cad_board::api::drawing::OffSheet, String)> {
    over.into_iter()
        .map(|(o, by)| (o, format!("{by:.1}")))
        .collect()
}

/// A sketch with an error in it: named, with the first problem's code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroredSketch {
    pub(crate) name: String,
    pub(crate) code: &'static str,
    pub(crate) loc: Loc,
}

impl ErroredSketch {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The code of its first problem.
    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn loc(&self) -> Loc {
        self.loc
    }
}

impl Report {
    /// The source's own words (rule 11: signature, gloss and example, as
    /// the base words'), served under `pack`: the file's own name, its
    /// scope (a definition is not shared beyond its file).
    pub fn vocabulary(&self, pack: &str) -> Vec<Vocab> {
        self.definitions
            .iter()
            .map(|v| Vocab {
                domain: if v.domain.is_empty() {
                    pack.to_owned()
                } else {
                    v.domain.clone()
                },
                ..v.clone()
            })
            .collect()
    }

    /// The libraries the source names (`library "<file>"`), in order, as
    /// written, each with the content hash of what was read from it: what
    /// to read beside the design, and what its build depends on.
    pub fn libraries(&self) -> &[(String, Option<cad_board::api::core::Hash>)] {
        &self.libraries
    }

    /// The files the source imports (`import "<file>"`), in order, as
    /// written: what to read beside the design (T4.3).
    pub fn imports(&self) -> &[String] {
        &self.imports
    }

    /// The report with a problem found beside the source, in a file it
    /// names (a part's own file, REG-E1), in its place among the rest.
    pub fn with_problem(mut self, problem: Problem) -> Report {
        self.problems.push(problem);
        self.problems.sort_by_key(|p| (p.loc.line, p.loc.col));
        self
    }

    pub fn has_errors(&self) -> bool {
        self.problems
            .iter()
            .any(|p| p.kind.severity() == DiagnosticSeverity::Error)
    }

    /// No problem of any severity.
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
    }

    /// The problems as dsl-diagnostics, with line and column, and each query
    /// as a note at its span.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn diagnostics(&self, file: &str) -> DiagnosticBag {
        let mut bag = DiagnosticBag::new();
        for p in &self.problems {
            bag.push(p.diagnostic(file));
        }
        for q in &self.queries {
            bag.push(Diagnostic {
                severity: DiagnosticSeverity::Note,
                message: q.message(),
                span: Some(q.loc.span(file)),
                code: Some(QUERY_CODE.to_owned()),
            });
        }
        bag
    }
}

/// Facts the kernel reported, by board label. A feature whose result the board
/// cannot predict is recorded as built with these, when they are given.
pub type Known = HashMap<String, Facts>;

/// The shapes an oracle reported, and how much of the history they cover. A
/// reference made within that cover is resolved against them as it is made.
#[derive(Clone, Copy, Debug)]
pub struct Oracle<'a> {
    pub topology: &'a Topology,
    /// The number of nodes (sketches and features, in order) the shapes cover.
    pub nodes: usize,
    /// What the kernel drew of each view, by the view's label, once it has
    /// drawn them: a dimension in a view is resolved against these.
    pub views: &'a Views,
}

/// The views the kernel drew, by label.
pub type Views = BTreeMap<String, ViewGeometry>;

/// Read and check `src` against the lexicon.
pub fn check(src: &str, lexicon: &Lexicon) -> Report {
    check_on(
        KernelProfile::Occt,
        src,
        lexicon,
        &Known::new(),
        None,
        &Choose::new(),
    )
}

/// Read and check `src`, taking the kernel's facts for the features the board
/// cannot predict (the execution loop: V&S, Planning and rehearsal).
#[cfg(any(test, feature = "test-fixtures"))]
pub fn check_with(src: &str, lexicon: &Lexicon, known: &Known) -> Report {
    check_resolved(src, lexicon, known, None)
}

/// As `check_with`, and the references are resolved against the shapes an
/// oracle reported: an Ambiguous or Lost one is recorded on the board and
/// refuses the words that consume it.
#[cfg(any(test, feature = "test-fixtures"))]
pub fn check_resolved<'a>(
    src: &str,
    lexicon: &'a Lexicon,
    known: &Known,
    oracle: Option<Oracle<'a>>,
) -> Report {
    check_chosen(src, lexicon, known, oracle, &Choose::new())
}

/// The alternative taken at each choice point, in written order (V&S:
/// Limits on rehearsal); a choice point past its end takes its first.
pub type Choose = Vec<usize>;

/// As `check_resolved`, taking the alternatives `choose` names at the choice
/// points (`5 mm :or 3 mm`): a fork of the design, as rehearsal plays it.
#[cfg(any(test, feature = "test-fixtures"))]
pub fn check_chosen<'a>(
    src: &str,
    lexicon: &'a Lexicon,
    known: &Known,
    oracle: Option<Oracle<'a>>,
    choose: &Choose,
) -> Report {
    check_on(KernelProfile::Occt, src, lexicon, known, oracle, choose)
}

/// As `check_chosen`, the board predicting on `profile`: what the kernel it
/// will be held against reports of itself (T5.4a box iii).
pub fn check_on<'a>(
    profile: KernelProfile,
    src: &str,
    lexicon: &'a Lexicon,
    known: &Known,
    oracle: Option<Oracle<'a>>,
    choose: &Choose,
) -> Report {
    let mut m = Machine::new(lexicon, Mode::Check, HashMap::new());
    m.board = Board::on(profile);
    m.choose = Rc::new(choose.clone());
    run_all(m, src, known, oracle, &Parts::new(), &Offers::new())
}

/// Read and check an assembly's source, with the interfaces its parts'
/// own files declare and the recorded facts their own builds gave, by file:
/// a part named and not among the facts is on the board with no facts yet (a
/// check builds nothing), and its interfaces are the ones declared.
pub fn check_assembly(src: &str, lexicon: &Lexicon, parts: &Parts, offers: &Offers) -> Report {
    check_all(src, lexicon, &Known::new(), None, parts, offers)
}

/// As `check_assembly`, with what the kernel drew of the assembly's views,
/// by label (T3.4): each balloon is placed on its instance's centroid and
/// each dimension between two instances' interfaces resolved in its view,
/// once the mates have placed the instances.
pub fn check_assembly_drawn(
    src: &str,
    lexicon: &Lexicon,
    parts: &Parts,
    offers: &Offers,
    views: &Views,
) -> Report {
    let topology = Topology::new();
    let oracle = Oracle {
        topology: &topology,
        nodes: 0,
        views,
    };
    check_all(src, lexicon, &Known::new(), Some(oracle), parts, offers)
}

pub(crate) fn check_all<'a>(
    src: &str,
    lexicon: &'a Lexicon,
    known: &Known,
    oracle: Option<Oracle<'a>>,
    parts: &Parts,
    offers: &Offers,
) -> Report {
    run_all(
        Machine::new(lexicon, Mode::Check, HashMap::new()),
        src,
        known,
        oracle,
        parts,
        offers,
    )
}

fn run_all<'a>(
    mut m: Machine<'a>,
    src: &str,
    known: &Known,
    oracle: Option<Oracle<'a>>,
    parts: &Parts,
    offers: &Offers,
) -> Report {
    let read = reader::read(src);
    m.known = Rc::new(known.clone());
    m.parts = Rc::new(parts.clone());
    m.offers = Rc::new(offers.clone());
    m.oracle = oracle;
    m.problems = read.problems;
    // each library's named values in place, where they are read (T7.0)
    // a brief checked alone: its statements' form (T8.10)
    let tokens = match crate::brief::as_brief(&read.tokens, src, m.lex, &mut m.problems) {
        Some((rest, concept)) => {
            m.concept = concept;
            rest
        }
        None => {
            let tokens = crate::brief::copies_read(read.tokens, src, &mut m.problems);
            crate::pack::with_lets(tokens, m.lex, &mut m.problems)
        }
    };
    m.run(&tokens);
    m.finish();
    let mut problems = m.problems;
    problems.sort_by_key(|p| (p.loc.line, p.loc.col));
    let definitions = m
        .defined
        .iter()
        .chain(&m.brought)
        .filter_map(|n| m.defs.get(n))
        .map(|d| Vocab {
            name: d.name.clone(),
            signature: d.signature.render_named(),
            gloss: d.gloss.clone(),
            example: d.example.clone(),
            binds: None,
            domain: d.library.clone().unwrap_or_default(),
        })
        .collect();
    Report {
        definitions,
        libraries: m.libraries,
        imports: m.imports,
        board: m.board,
        #[cfg(any(test, feature = "test-fixtures"))]
        solids: m.stack.iter().filter_map(|s| s.value.solid()).collect(),
        exposed: m.stack.iter().filter_map(|s| s.value.interface()).collect(),
        program: m.program,
        problems,
        #[cfg(any(test, feature = "test-fixtures"))]
        stack: m.stack.iter().map(|s| s.ty).collect(),
        unpredicted: m.unpredicted,
        settled: m.settled,
        errored: m.errored,
        queries: m.queries,
        part_files: m.part_files,
        sheet_views: m.sheet_views,
        section_views: m.section_views.clone(),
        frames: m.frames,
        density: m.density,
        brief: m.statements,
        concept: m.concept,
        realised: m.realised,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Types, legality and the board.
    Check,
    /// Types only: the body of a definition, whose inputs are not yet known.
    Infer,
}

/// The one pad a history rests on: where it lies and its outlines.
pub(crate) struct BasePad {
    pub(crate) bottom: f64,
    /// Its top; `None` for a pad whose length is `?`.
    pub(crate) top: Option<f64>,
    pub(crate) outlines: Vec<Profile>,
    /// The pad, if its length is `?`: the node a bound on it is the query of.
    pub(crate) held: Option<NodeId>,
    /// The pad's node on the board, once it is there: what a cut's depth is
    /// judged against depends on it.
    pub(crate) node: Option<NodeId>,
}

/// A face of the base pad a sketch lies on, facing out the way the sketch
/// does: the face's region in two world axes `a` and `b`, and how much material
/// lies behind it.
pub(crate) struct EntryFace {
    pub(crate) a: usize,
    pub(crate) b: usize,
    pub(crate) region: Vec<Profile>,
    /// `None` where it is the pad's length, not given.
    pub(crate) thickness: Option<f64>,
}

/// The token index `n` on from `i`. An index is at most the token count, so it
/// never saturates; past the end, `get` finds nothing.
fn after(i: usize, n: usize) -> usize {
    i.saturating_add(n)
}

/// The world axis a direction runs along, and which way, if it runs along one.
pub(crate) fn world_axis(d: Vec3) -> Option<(usize, f64)> {
    d.iter()
        .enumerate()
        .find(|(_, c)| (c.abs() - 1.0).abs() <= 1e-9)
        .map(|(i, c)| (i, c.signum()))
}

/// A profile drawn in `frame`, in the two world axes `a` and `b` of the plane it
/// lies in; `None` for a rectangle whose sides do not run along them.
pub(crate) fn in_world(p: &Profile, frame: Frame, a: usize, b: usize) -> Option<Profile> {
    let (x, y) = p.at;
    match &p.kind {
        ProfileKind::Circle { d } => {
            let c = frame.point(x, y);
            Some(Profile::circle((*c.get(a)?, *c.get(b)?), *d))
        }
        ProfileKind::Rect { w, h } => {
            let along = |d: Vec3| world_axis(d).is_some_and(|(i, _)| i == a || i == b);
            if !(along(frame.u()) && along(frame.v())) {
                return None;
            }
            let (p0, p1) = (frame.point(x, y), frame.point(x + w, y + h));
            let (a0, a1) = (*p0.get(a)?, *p1.get(a)?);
            let (b0, b1) = (*p0.get(b)?, *p1.get(b)?);
            Some(Profile::rect(
                (a0.min(a1), b0.min(b1)),
                (a1 - a0).abs(),
                (b1 - b0).abs(),
            ))
        }
        // a chain, each point carried into the two world axes; turned over
        // where they run the other way round from the sketch's own
        ProfileKind::Chain(_) => {
            let (u, v) = (frame.u(), frame.v());
            let (ua, ub, va, vb) = (*u.get(a)?, *u.get(b)?, *v.get(a)?, *v.get(b)?);
            let det = ua * vb - ub * va;
            if (det.abs() - 1.0).abs() > 1e-9 {
                return None;
            }
            let o = frame.point(0.0, 0.0);
            let (oa, ob) = (*o.get(a)?, *o.get(b)?);
            p.mapped(
                |(px, py)| (oa + px * ua + py * va, ob + px * ub + py * vb),
                det < 0.0,
            )
        }
    }
}

/// What a cut drawn in `frame` takes away: its outlines in the world axes square
/// to its normal, from the sketch plane into the material by `depth`, or all
/// the way through. `None` for a frame not square to a world axis, or a
/// rectangle not along its axes.
pub(crate) fn footprint(
    frame: Frame,
    outlines: &[Profile],
    depth: Option<f64>,
) -> Option<Footprint> {
    let (k, sign, c, regions) = world_regions(frame, outlines)?;
    let span = match depth {
        None => (f64::NEG_INFINITY, f64::INFINITY),
        Some(d) if sign > 0.0 => (c - d, c),
        Some(d) => (c, c + d),
    };
    Footprint::new(k, span, regions)
}

/// What a pad drawn in `frame` stands in: its outlines, from the sketch
/// plane out along its normal by `length` (REG-A4).
pub(crate) fn standing(frame: Frame, outlines: &[Profile], length: f64) -> Option<Footprint> {
    let (k, sign, c, regions) = world_regions(frame, outlines)?;
    let span = if sign > 0.0 {
        (c, c + length)
    } else {
        (c - length, c)
    };
    Footprint::new(k, span, regions)
}

/// The world axis a frame's normal runs along, which way, where its plane
/// lies along it, and its outlines in the other two axes.
fn world_regions(frame: Frame, outlines: &[Profile]) -> Option<(usize, f64, f64, Vec<Region>)> {
    let (k, sign) = world_axis(frame.n())?;
    let (a, b) = match k {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let regions = outlines
        .iter()
        .map(|p| {
            in_world(p, frame, a, b).map(|w| match &w.kind {
                ProfileKind::Rect { w: width, h } => Region::Rect {
                    corner: w.at,
                    w: *width,
                    h: *h,
                },
                ProfileKind::Circle { d } => Region::Circle {
                    centre: w.at,
                    d: *d,
                },
                // a chain's footprint is the box it fills (boxes over-approximate)
                ProfileKind::Chain(_) => {
                    let (lo, hi) = w.bounds();
                    Region::Rect {
                        corner: lo,
                        w: hi.0 - lo.0,
                        h: hi.1 - lo.1,
                    }
                }
            })
        })
        .collect::<Option<Vec<Region>>>()?;
    let c = *frame.origin().get(k)?;
    Some((k, sign, c, regions))
}

impl BasePad {
    /// The face of the pad a sketch in `frame` lies on and faces out of: the
    /// top or the bottom (its outlines), or a side of a rectangular pad.
    pub(crate) fn entry(&self, frame: Frame) -> Option<EntryFace> {
        self.facing(frame, true)
    }

    /// The face of the pad square to a sketch in `frame` and facing the way it
    /// does, at whatever level the sketch lies: what a cut through from it
    /// passes. With `on_face`, only if the sketch lies on that face.
    pub(crate) fn facing(&self, frame: Frame, on_face: bool) -> Option<EntryFace> {
        let (k, sign) = world_axis(frame.n())?;
        let level = frame.level();
        let near = |a: f64, b: f64| !on_face || (a - b).abs() <= 1e-7;
        let height = self.top.map(|t| t - self.bottom);
        if k == 2 {
            // a top not given is no face a sketch is known to lie on
            let face = if sign > 0.0 {
                self.top
            } else {
                Some(-self.bottom)
            };
            let on = match face {
                Some(face) => near(level, face),
                None => !on_face,
            };
            return on.then(|| EntryFace {
                a: 0,
                b: 1,
                region: self.outlines.clone(),
                thickness: height,
            });
        }
        let height = height?;
        let [only] = self.outlines.as_slice() else {
            return None;
        };
        let ProfileKind::Rect { w, h } = only.kind else {
            return None;
        };
        let (ox, oy) = only.at;
        // across the wall (k), and along it (the other horizontal axis)
        let (lo, hi, along_lo, along_len, a) = if k == 0 {
            (ox, ox + w, oy, h, 1)
        } else {
            (oy, oy + h, ox, w, 0)
        };
        let face = if sign > 0.0 { hi } else { -lo };
        near(level, face).then(|| EntryFace {
            a,
            b: 2,
            region: vec![Profile::rect((along_lo, self.bottom), along_len, height)],
            thickness: Some(hi - lo),
        })
    }

    /// Whether every profile, drawn in `frame`, lies strictly inside the face it enters.
    pub(crate) fn inside(&self, frame: Frame, profiles: &[Profile]) -> Option<EntryFace> {
        let face = self.entry(frame)?;
        within(&face, frame, profiles).then_some(face)
    }

    /// Whether a profile, drawn in `frame`, reaches the edge of the faces a cut
    /// through from it passes: `Some(true)` if one does, `None` where the pad
    /// has no face square to the sketch to tell by.
    pub(crate) fn reaches_the_edge(&self, frame: Frame, profiles: &[Profile]) -> Option<bool> {
        let face = self.facing(frame, false)?;
        Some(!within(&face, frame, profiles))
    }
}

/// Every profile, drawn in `frame`, lies strictly inside the face's region.
pub(crate) fn within(face: &EntryFace, frame: Frame, profiles: &[Profile]) -> bool {
    profiles.iter().all(|p| {
        in_world(p, frame, face.a, face.b).is_some_and(|w| face.region.iter().any(|r| w.inside(r)))
    })
}

impl BasePad {}

/// The copies of a set of profiles a pattern makes, the original first; a turn
/// is about the point `centre` of the sketch.
/// The most copies the checker lays out to judge them apart and inside: more
/// than this, and the pattern is the kernel's to settle (its copies are
/// compared pairwise, so laying out millions would not finish). Found by the
/// reader fuzz at the T2 exit (`:count 12345678901234567890 off`).
pub(crate) const MOST_COPIES_LAID_OUT: u32 = 4096;

pub(crate) fn copies(
    set: &[Profile],
    count: u32,
    kind: &PatternKind,
    centre: (f64, f64),
) -> Option<Vec<Vec<Profile>>> {
    if count > MOST_COPIES_LAID_OUT {
        return None;
    }
    (0..count)
        .map(|k| {
            let k = f64::from(k);
            match kind {
                PatternKind::Linear { along, spacing } => {
                    let (dx, dy) = match along {
                        Axis::X => (k * spacing, 0.0),
                        Axis::Y => (0.0, k * spacing),
                        Axis::Z => return None,
                    };
                    Some(set.iter().map(|p| p.shifted(dx, dy)).collect())
                }
                PatternKind::Polar => set
                    .iter()
                    .map(|p| p.turned_about(360.0 * k / f64::from(count), centre))
                    .collect(),
            }
        })
        .collect()
}

/// How far a pad or pocket goes, as written.
#[derive(Clone, Copy)]
pub(crate) enum Reach {
    /// A pad's length, if known.
    Pad(Option<f64>),
    /// A pocket's terminator, if known.
    Pocket(Option<Terminator>),
    /// Given as `?` (Law 12): what it is (`length`, `depth`) and where.
    Pending(&'static str, Loc),
    /// A revolve's or a groove's axis: a full turn about it.
    Turn(TurnAxis),
}

#[derive(Clone, Debug)]
pub(crate) enum Value {
    Num(f64),
    /// A Point2: x and y in mm.
    Point(f64, f64),
    Terminator(Terminator),
    Plane(Plane),
    /// The handle `sketch` leaves for `end-sketch`.
    OpenSketch,
    Sketch(NodeId),
    /// The feature that made it: `:as` binds this identity.
    Solid(NodeId),
    /// The centre of a face, by the reference that names it: a point once the kernel has shaped it.
    Centre(RefId),
    /// A set of faces, by the reference that names them.
    Faces(RefId),
    /// A set of edges, likewise.
    Edges(RefId),
    /// A datum axis or plane on the board.
    Datum(DatumId),
    /// An interface the part exposes.
    Interface(InterfaceId),
    /// A part, made in a file of its own or a placeholder, as `tbd` makes it.
    Part(PartId),
    /// An instance of a part on the assembly.
    Instance(InstanceId),
    /// An interface of an instance's part, by its name, as `interface`
    /// gives it: what a mate joins.
    Site(InstanceId, String),
    /// A drawing sheet on the board.
    Sheet(SheetId),
    /// A projection group on the board.
    Views(GroupId),
    /// A view on the board.
    View(ViewId),
    /// The assembly the file makes, as `assembly` gives it.
    Assembly,
    /// An element of the open sketch, by its place among what it has drawn.
    Element(usize),
    /// Elements a feature swept, by the feature and the places of the
    /// elements in its sketch (`spindle.journal-2`, `shell.lobe`): what
    /// `face-of` and `faces-of` name the faces of.
    Swept(NodeId, u32, u32),
    /// A typed unknown (`? mm`, Law 12), written at the place given: what
    /// takes it type-checks, and holds a query on the board.
    Pending(Loc),
    /// A stand-in in a definition body, whose value is not known.
    Unknown,
    /// Follows an error already reported, so it is not reported again.
    Poison,
}

impl Value {
    pub(crate) fn num(&self) -> Option<f64> {
        if let Value::Num(v) = self {
            Some(*v)
        } else {
            None
        }
    }

    pub(crate) fn point(&self) -> Option<(f64, f64)> {
        if let Value::Point(x, y) = self {
            Some((*x, *y))
        } else {
            None
        }
    }

    pub(crate) fn solid(&self) -> Option<NodeId> {
        if let Value::Solid(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    pub(crate) fn centre(&self) -> Option<RefId> {
        if let Value::Centre(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    pub(crate) fn faces(&self) -> Option<RefId> {
        if let Value::Faces(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    pub(crate) fn edges(&self) -> Option<RefId> {
        if let Value::Edges(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    pub(crate) fn interface(&self) -> Option<InterfaceId> {
        if let Value::Interface(i) = self {
            Some(*i)
        } else {
            None
        }
    }

    pub(crate) fn datum(&self) -> Option<DatumId> {
        if let Value::Datum(d) = self {
            Some(*d)
        } else {
            None
        }
    }

    pub(crate) fn terminator(&self) -> Option<Terminator> {
        if let Value::Terminator(t) = self {
            Some(*t)
        } else {
            None
        }
    }

    pub(crate) fn is_poison(&self) -> bool {
        matches!(self, Value::Poison)
    }

    /// Where the `?` this value stands for was written, if it is one.
    pub(crate) fn hole(&self) -> Option<Loc> {
        if let Value::Pending(at) = self {
            Some(*at)
        } else {
            None
        }
    }

    pub(crate) fn part(&self) -> Option<PartId> {
        if let Value::Part(p) = self {
            Some(*p)
        } else {
            None
        }
    }

    pub(crate) fn instance(&self) -> Option<InstanceId> {
        if let Value::Instance(i) = self {
            Some(*i)
        } else {
            None
        }
    }

    pub(crate) fn sheet(&self) -> Option<SheetId> {
        if let Value::Sheet(s) = self {
            Some(*s)
        } else {
            None
        }
    }

    pub(crate) fn view(&self) -> Option<ViewId> {
        if let Value::View(v) = self {
            Some(*v)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Slot {
    pub(crate) ty: Ty,
    pub(crate) value: Value,
}

impl Slot {
    pub(crate) fn poison(ty: Ty) -> Slot {
        Slot {
            ty,
            value: Value::Poison,
        }
    }
}

pub(crate) struct Open {
    /// The name's path, scope included.
    pub(crate) name: String,
    pub(crate) loc: Loc,
    pub(crate) dof: SketchDof,
    /// The profiles in the order written. The geometry is `None` where the
    /// numbers were not known.
    pub(crate) profiles: Vec<(ProfileShape, Option<Profile>)>,
    /// For each profile, the outline it is a hole in, or `None` for an outline.
    pub(crate) parents: Vec<Option<usize>>,
    /// The offset of its plane (`:at`), if known.
    pub(crate) offset: Option<f64>,
    /// A problem was reported inside it; its close and its name stay quiet.
    pub(crate) broken: bool,
    /// How many problems were reported before it opened; its own come after.
    pub(crate) problems_from: usize,
    /// The face it is drawn on, if not on the plane.
    pub(crate) support: Option<RefId>,
    /// The frame of the face it is drawn on, before `:at` lifts it, once the
    /// kernel has shaped the face; the XY plane's for a sketch on the plane.
    pub(crate) frame: Option<Frame>,
    /// The first value in it given as `?` (Law 12), as a query, and where;
    /// or the query of the datum plane it is drawn on.
    pub(crate) hole: Option<(Query, Loc)>,
    /// Where the circle whose diameter is that `?` is centred, if it is: a
    /// point of the sketch, or the centre of a face.
    pub(crate) hole_centre: Option<HoleCentre>,
    /// The elements drawn in it, in the order drawn (T4.2).
    pub(crate) drawn: Vec<Drawn>,
    /// The lines of the chain being drawn, by their place in `drawn`, until
    /// it closes into a profile.
    pub(crate) chain: Vec<usize>,
    /// The datum plane it is drawn on, if it is: what it is attached to and
    /// rests on (cad-core-001 ruling 7).
    pub(crate) datum: Option<DatumId>,
}

/// An element drawn in the open sketch: what it is, where it lies where the
/// numbers say, its name, the set and index a repeat gave it, the profile it
/// bounds once that profile is made, and an arc's circle until a repeat
/// rings it round.
#[derive(Clone, Debug)]
pub(crate) struct Drawn {
    pub(crate) kind: cad_board::api::shape::ElementKind,
    pub(crate) geom: Option<cad_board::api::shape::ElementGeom>,
    pub(crate) name: Option<String>,
    pub(crate) set: Option<(String, u32)>,
    pub(crate) profile: Option<usize>,
    pub(crate) seed: Option<((f64, f64), f64)>,
    pub(crate) loc: Loc,
}

/// The centre of a circle whose diameter is not yet given.
#[derive(Clone, Copy, Debug)]
pub(crate) enum HoleCentre {
    At(f64, f64),
    Of(RefId),
}

pub(crate) enum NamedValue {
    Lit(Literal),
    Name(String),
    /// Two literals of one unit, like-unit and positional (`:at 100 mm 150 mm`).
    Pair(Literal, Literal),
    /// Several names of one kind (`:from front top right`).
    Names(Vec<String>),
    /// A line of text (`:title "Spindle housing"`).
    Text(String),
    /// Several literals, as many as the value takes (`:envelope Ø50 mm 300 mm`).
    Lits(Vec<Literal>),
    /// A turn: an axis named, and an angle (`:rotate z 90 deg`).
    Turn(String, Literal),
    /// The value was missing or bare; that was reported already.
    Skip,
}

pub(crate) struct Named {
    pub(crate) key: String,
    pub(crate) value: NamedValue,
    pub(crate) loc: Loc,
}

pub(crate) fn label_of(named: &[Named]) -> Option<String> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Name(s) if n.key == "as" => Some(s.clone()),
        NamedValue::Name(_)
        | NamedValue::Lit(_)
        | NamedValue::Pair(..)
        | NamedValue::Names(_)
        | NamedValue::Text(_)
        | NamedValue::Lits(_)
        | NamedValue::Turn(..)
        | NamedValue::Skip => None,
    })
}

pub(crate) fn named_name<'a>(named: &'a [Named], key: &str) -> Option<&'a str> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Name(s) if n.key == key => Some(s.as_str()),
        NamedValue::Name(_)
        | NamedValue::Lit(_)
        | NamedValue::Pair(..)
        | NamedValue::Names(_)
        | NamedValue::Text(_)
        | NamedValue::Lits(_)
        | NamedValue::Turn(..)
        | NamedValue::Skip => None,
    })
}

pub(crate) fn named_text(named: &[Named], key: &str) -> Option<String> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Text(t) if n.key == key => Some(t.clone()),
        NamedValue::Text(_)
        | NamedValue::Lit(_)
        | NamedValue::Name(_)
        | NamedValue::Pair(..)
        | NamedValue::Names(_)
        | NamedValue::Lits(_)
        | NamedValue::Turn(..)
        | NamedValue::Skip => None,
    })
}

/// Whether two names are two spellings of one: equal but for case and the
/// joiners `-` and `_`, where more than case differs (that is C0039's):
/// `journal_1`, `journal1` and `Journal-1` beside `journal-1`. A word
/// inflected (`bore`, `bored`) is another name.
pub(crate) fn spelled_near(a: &str, b: &str) -> bool {
    if a == b || a.to_lowercase() == b.to_lowercase() {
        return false;
    }
    let squash = |s: &str| -> String {
        s.chars()
            .filter(|c| *c != '-' && *c != '_')
            .flat_map(char::to_lowercase)
            .collect()
    };
    squash(a) == squash(b)
}

pub(crate) fn named_num(named: &[Named], key: &str) -> Option<f64> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Lit(l) if n.key == key => l.value,
        NamedValue::Lit(_)
        | NamedValue::Name(_)
        | NamedValue::Pair(..)
        | NamedValue::Names(_)
        | NamedValue::Text(_)
        | NamedValue::Lits(_)
        | NamedValue::Turn(..)
        | NamedValue::Skip => None,
    })
}

pub(crate) fn named_names<'a>(named: &'a [Named], key: &str) -> Option<&'a [String]> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Names(v) if n.key == key => Some(v.as_slice()),
        NamedValue::Names(_)
        | NamedValue::Pair(..)
        | NamedValue::Lit(_)
        | NamedValue::Name(_)
        | NamedValue::Text(_)
        | NamedValue::Lits(_)
        | NamedValue::Turn(..)
        | NamedValue::Skip => None,
    })
}

/// The envelope given, if it is well formed (validated with the named values).
pub(crate) fn named_envelope(named: &[Named], key: &str) -> Option<Envelope> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Lits(ls) if n.key == key => envelope_of(ls),
        NamedValue::Turn(..)
        | NamedValue::Lits(_)
        | NamedValue::Lit(_)
        | NamedValue::Name(_)
        | NamedValue::Pair(..)
        | NamedValue::Names(_)
        | NamedValue::Text(_)
        | NamedValue::Skip => None,
    })
}

/// Three lengths, each given: a point in the assembly's frame.
pub(crate) fn point3_of(lits: &[Literal]) -> Option<Vec3> {
    match lits {
        [x, y, z] if lits.iter().all(|l| l.ty() == Ty::Length) => {
            Some([x.value?, y.value?, z.value?])
        }
        _ => None,
    }
}

/// An axis, x, y or z, as a unit vector.
pub(crate) fn world_axis_named(name: &str) -> Option<Vec3> {
    match name {
        "x" => Some([1.0, 0.0, 0.0]),
        "y" => Some([0.0, 1.0, 0.0]),
        "z" => Some([0.0, 0.0, 1.0]),
        _ => None,
    }
}

/// The placement `place` was given: where, and the turn, if one.
pub(crate) fn named_placement(named: &[Named]) -> Option<Placement> {
    let mut at = None;
    let mut turn = None;
    for n in named {
        match &n.value {
            NamedValue::Lits(ls) if n.key == "at" => at = point3_of(ls),
            NamedValue::Turn(axis, angle) if n.key == "rotate" => {
                turn = Some((world_axis_named(axis)?, angle.value?));
            }
            NamedValue::Lits(_)
            | NamedValue::Turn(..)
            | NamedValue::Lit(_)
            | NamedValue::Name(_)
            | NamedValue::Pair(..)
            | NamedValue::Names(_)
            | NamedValue::Text(_)
            | NamedValue::Skip => {}
        }
    }
    let (axis, angle) = turn.unwrap_or(([0.0, 0.0, 1.0], 0.0));
    Some(Placement::new(at?, axis, angle))
}

/// A diameter and a length, a cylinder on z; three lengths, a box; each given
/// and greater than zero.
pub(crate) fn envelope_of(lits: &[Literal]) -> Option<Envelope> {
    let values: Vec<f64> = lits
        .iter()
        .map(|l| l.value.filter(|v| *v > 0.0))
        .collect::<Option<_>>()?;
    let tys: Vec<Ty> = lits.iter().map(|l| l.ty()).collect();
    match (tys.as_slice(), values.as_slice()) {
        ([Ty::Diameter, Ty::Length], [d, l]) => Envelope::cylinder(*d, *l),
        ([Ty::Length, Ty::Length, Ty::Length], [x, y, z]) => Envelope::boxed(*x, *y, *z),
        _ => None,
    }
}

/// Why a file cannot be a part's: a part is named by a relative `.cad` file
/// (relative to the file that names it).
pub(crate) fn part_file_refusal(file: &str) -> Option<String> {
    file_refusal(file, "part")
}

/// Why `file` cannot be the file a `what` reads (a part, a library): it is
/// a relative `.cad` path, or refused (cad-asm-001 ruling 4).
pub(crate) fn file_refusal(file: &str, what: &str) -> Option<String> {
    if file.starts_with('/') || file.starts_with('~') || file.contains('\\') {
        return Some(format!(
            "a {what}'s file is relative to the file that names it"
        ));
    }
    if file.split('/').any(str::is_empty) {
        return Some(format!("a {what}'s file has no empty part in its path"));
    }
    if !file.ends_with(".cad") || file.rsplit('/').next() == Some(".cad") {
        return Some(match what {
            "part" => "a part is made in a `.cad` file".to_owned(),
            _ => format!("a {what} is a `.cad` file"),
        });
    }
    None
}

pub(crate) fn named_pair(named: &[Named], key: &str) -> Option<(f64, f64)> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Pair(a, b) if n.key == key => Some((a.value?, b.value?)),
        NamedValue::Pair(..)
        | NamedValue::Lit(_)
        | NamedValue::Name(_)
        | NamedValue::Names(_)
        | NamedValue::Text(_)
        | NamedValue::Lits(_)
        | NamedValue::Turn(..)
        | NamedValue::Skip => None,
    })
}

/// Why a file named in source cannot be written: it is written only inside
/// the build's output directory, so a path is relative and never climbs out.
pub(crate) fn path_refusal(path: &str) -> Option<String> {
    if path.is_empty() || path.starts_with('/') || path.starts_with('~') || path.contains('\\') {
        return Some("a path is relative to the build's output directory".to_owned());
    }
    if path.split('/').any(|c| c == ".." || c.is_empty()) {
        return Some("a path stays inside the build's output directory".to_owned());
    }
    None
}

/// Why a projection group cannot be drawn from the sides named: each side
/// once, and each in a place of a third-angle group about the first, where
/// it is drawn as it looks (`GroupSlot::of`).
pub(crate) fn group_refusal(from: &[Projection]) -> Option<String> {
    for (i, p) in from.iter().enumerate() {
        if from.iter().take(i).any(|seen| seen == p) {
            return Some(format!("it names the {} side twice", p.name()));
        }
    }
    let anchor = *from.first()?;
    from.iter()
        .find(|p| GroupSlot::of(anchor, **p).is_none())
        .map(|p| {
            format!(
                "a third-angle group anchored on the {} view draws the {} view turned, so it cannot be one of its views; anchor it on the front, or draw it as a view of its own",
                anchor.name(),
                p.name()
            )
        })
}

/// The first named value given as `?` (Law 12): its key, its type and where.
pub(crate) fn named_hole(named: &[Named]) -> Option<(&str, Ty, Loc)> {
    named.iter().find_map(|n| match &n.value {
        NamedValue::Lit(l) if l.value.is_none() => Some((n.key.as_str(), l.ty(), n.loc)),
        NamedValue::Lit(_)
        | NamedValue::Name(_)
        | NamedValue::Pair(..)
        | NamedValue::Names(_)
        | NamedValue::Text(_)
        | NamedValue::Lits(_)
        | NamedValue::Turn(..)
        | NamedValue::Skip => None,
    })
}

/// A definition's named values from its signature's `:key type` items:
/// `None` where one is malformed, of a type no literal is written in, or
/// written twice.
fn named_params(items: &[String]) -> Option<Vec<Param>> {
    let mut params: Vec<Param> = Vec::new();
    for pair in items.chunks(2) {
        let [key, ty] = pair else {
            return None;
        };
        let label = key.strip_prefix(':').filter(|k| !k.is_empty())?;
        let ty = Ty::parse(ty).filter(|t| {
            matches!(
                t,
                Ty::Length
                    | Ty::Diameter
                    | Ty::Angle
                    | Ty::Count
                    | Ty::Density
                    | Ty::Point2
                    | Ty::Points
            )
        })?;
        if params.iter().any(|p| p.label == label) {
            return None;
        }
        params.push(Param {
            label: label.to_owned(),
            ty,
        });
    }
    Some(params)
}

/// The literals a named value of `ty` is written in, each unknown (`? mm`).
fn unknown_literals(ty: Ty) -> Vec<Literal> {
    let lit = |unit, diameter| Literal {
        value: None,
        unit,
        diameter,
    };
    if matches!(ty, Ty::Point2 | Ty::Points) {
        vec![lit(Unit::Mm, false), lit(Unit::Mm, false)]
    } else if ty == Ty::Angle {
        vec![lit(Unit::Deg, false)]
    } else if ty == Ty::Count {
        vec![lit(Unit::Off, false)]
    } else if ty == Ty::Density {
        vec![lit(Unit::Density, false)]
    } else {
        vec![lit(Unit::Mm, ty == Ty::Diameter)]
    }
}

/// The keys of a signature's lists of points.
fn lists_of(sig: &Signature) -> Vec<&str> {
    sig.named
        .iter()
        .filter(|p| p.ty == Ty::Points)
        .map(|p| p.label.as_str())
        .collect()
}

/// A list of points as written, `x y x y …`: each two lengths, at least one,
/// no two the same (cad-core-005 ruling 1); else why not.
pub(crate) fn points_of(ls: &[Literal]) -> Result<Vec<(Literal, Literal)>, &'static str> {
    if ls.is_empty() {
        return Err("none is given");
    }
    if ls.iter().any(|l| l.ty() != Ty::Length) {
        return Err("each coordinate is a length");
    }
    let mut points: Vec<(Literal, Literal)> = Vec::new();
    let mut it = ls.chunks(2);
    for pair in &mut it {
        let [x, y] = pair else {
            return Err("an odd number of lengths is given");
        };
        let same = |a: &Literal, b: &Literal| a.value.is_some() && a.value == b.value;
        if points.iter().any(|(px, py)| same(px, x) && same(py, y)) {
            return Err("two points are the same");
        }
        points.push((*x, *y));
    }
    Ok(points)
}

/// The literals the caller gave a named value, if given and of its type.
fn given_literals(p: &Param, named: &[Named]) -> Option<Vec<Literal>> {
    match (&named.iter().find(|n| n.key == p.label)?.value, p.ty) {
        (NamedValue::Lits(ls), Ty::Points) if points_of(ls).is_ok() => Some(ls.clone()),
        (NamedValue::Pair(a, b), Ty::Point2) if a.ty() == Ty::Length && b.ty() == Ty::Length => {
            Some(vec![*a, *b])
        }
        (NamedValue::Lit(l), ty) if ty != Ty::Point2 && ty.takes(l.ty()) => Some(vec![*l]),
        (
            NamedValue::Pair(..)
            | NamedValue::Lit(_)
            | NamedValue::Name(_)
            | NamedValue::Names(_)
            | NamedValue::Text(_)
            | NamedValue::Lits(_)
            | NamedValue::Turn(..)
            | NamedValue::Skip,
            _,
        ) => None,
    }
}

/// A definition's body with each named value written where its key is: the
/// literals given, a point2 made of its two (`a b at`) except as a named
/// value passed on (`:centre centre`), where the two stand alone. A list of
/// points (`lists` names its keys) passed on stands as its literals; where it
/// stands as a point, the word that takes it (the next word not itself a
/// named value's key) is said once per point, each with its point (`a b at`)
/// and the words between: a pattern's repeats, labelled by place.
fn bound(
    body: &[Token],
    values: &[(String, Vec<Literal>)],
    lists: &[&str],
    loc: Loc,
) -> Vec<Token> {
    let lit = |l: &Literal| Token {
        kind: TokenKind::Literal(*l),
        loc,
    };
    let at = || Token {
        kind: TokenKind::Word("at".to_owned()),
        loc,
    };
    let value_of = |t: &Token| match &t.kind {
        TokenKind::Word(w) => values.iter().find(|(k, _)| k == w),
        TokenKind::Literal(_)
        | TokenKind::Choice(_)
        | TokenKind::BareNumber
        | TokenKind::Named(_)
        | TokenKind::Text(_)
        | TokenKind::Comment(_)
        | TokenKind::Stack(_)
        | TokenKind::DefStart
        | TokenKind::DefEnd => None,
    };
    // one token, its named value written in
    let one = |t: &Token, after_key: bool, out: &mut Vec<Token>| match value_of(t) {
        Some((_, lits)) => {
            out.extend(lits.iter().map(lit));
            if lits.len() == 2 && !after_key {
                out.push(at());
            }
        }
        None => out.push(t.clone()),
    };
    let mut out = Vec::with_capacity(body.len());
    let mut after_key = false;
    let mut i = 0usize;
    while let Some(t) = body.get(i) {
        let list = value_of(t).filter(|(k, _)| lists.contains(&k.as_str()));
        match list {
            Some((_, lits)) if !after_key => {
                // the word that takes the point, and what is between
                let rest = body.get(i.saturating_add(1)..).unwrap_or_default();
                let n = rest
                    .iter()
                    .position(|r| matches!(r.kind, TokenKind::Word(_)) && value_of(r).is_none())
                    .map_or(rest.len(), |k| k.saturating_add(1));
                let said = rest.get(..n).unwrap_or_default();
                for pair in lits.chunks(2) {
                    out.extend(pair.iter().map(lit));
                    out.push(at());
                    let mut key_before = false;
                    for r in said {
                        one(r, key_before, &mut out);
                        key_before = matches!(r.kind, TokenKind::Named(_));
                    }
                }
                i = i.saturating_add(1).saturating_add(n);
                after_key = false;
                continue;
            }
            Some(_) | None => one(t, after_key, &mut out),
        }
        after_key = matches!(t.kind, TokenKind::Named(_));
        i = i.saturating_add(1);
    }
    out
}

#[derive(Clone)]
pub(crate) struct Definition {
    pub(crate) name: String,
    pub(crate) signature: Signature,
    pub(crate) gloss: String,
    pub(crate) example: String,
    pub(crate) body: Vec<Token>,
    /// The body makes sketches or features, so a call needs `:as <name>`.
    pub(crate) labelled: bool,
    /// The library it was brought in from, by its pack name; `None` for the
    /// design's own.
    pub(crate) library: Option<String>,
}

pub(crate) struct Last {
    pub(crate) word: String,
    pub(crate) signature: Signature,
    pub(crate) line: u32,
}

pub(crate) struct Machine<'a> {
    pub(crate) lex: &'a Lexicon,
    pub(crate) mode: Mode,
    pub(crate) board: Board,
    pub(crate) stack: Vec<Slot>,
    /// Inputs a definition body reached for below its own values, deepest first.
    pub(crate) inferred: Vec<Ty>,
    pub(crate) defs: HashMap<String, Rc<Definition>>,
    /// The definitions this source made, in the order written.
    pub(crate) defined: Vec<String>,
    /// The libraries named, in order, each with its content hash once read.
    pub(crate) libraries: Vec<(String, Option<cad_board::api::core::Hash>)>,
    /// The definitions the libraries brought in, in order.
    pub(crate) brought: Vec<String>,
    /// The files the source imports, as written, in order (T4.3).
    pub(crate) imports: Vec<String>,
    pub(crate) names: HashMap<String, Slot>,
    pub(crate) open: Option<Open>,
    pub(crate) last: Option<Last>,
    /// The `:as` names of the definition calls being expanded.
    pub(crate) scope: Vec<String>,
    /// Something labelled on the board was made (a sketch or a feature).
    pub(crate) labelled: bool,
    /// Placeholder scopes handed out after a refused call.
    pub(crate) placeholders: usize,
    /// The board label of each sketch put on the board.
    pub(crate) sketch_labels: HashMap<NodeId, String>,
    /// Depth of definition expansion; comments in a body were checked when it was defined.
    pub(crate) depth: usize,
    pub(crate) problems: Vec<Problem>,
    pub(crate) unpredicted: usize,
    pub(crate) program: Program,
    pub(crate) known: Rc<Known>,
    pub(crate) oracle: Option<Oracle<'a>>,
    pub(crate) settled: Vec<String>,
    pub(crate) errored: Vec<ErroredSketch>,
    /// Each interface made, and where `expose` made it: they are resolved and
    /// checked at the tip once the source has run.
    pub(crate) exposed_at: Vec<(InterfaceId, Loc)>,
    /// Where each node's `?` was written.
    pub(crate) hole_locs: Vec<(NodeId, Loc)>,
    /// The axis of each circle whose diameter is `?`, by its sketch: a point
    /// on it and its direction, where a dimension waiting on it is drawn.
    pub(crate) hole_axes: Vec<(String, Vec3, Vec3)>,
    /// The query list, made when the source has run.
    pub(crate) queries: Vec<QueryItem>,
    /// The queries held off the history: a datum's, a placeholder part's, an
    /// interface's nominal; each with where it was written.
    pub(crate) extra_queries: Vec<(Query, Loc)>,
    /// Each pad whose length is `?`, by its node and its profile's label: a
    /// base whose outline is known and whose top is not.
    pub(crate) held_pads: Vec<(NodeId, String)>,
    /// Each sketch whose one circle's diameter is `?`, as written, that circle
    /// placed at its centre with no size: what bounds the diameter is asked of it.
    pub(crate) held_sketches: Vec<(NodeId, crate::program::SketchItem)>,
    /// What the predictions carried past each query hold while (cad-ref-004
    /// ruling 2): the bound on the number that keeps each step in its shape
    /// class, by the query's node.
    pub(crate) bounds: Vec<(NodeId, String)>,
    /// The recorded facts of the parts' own builds, by file.
    pub(crate) parts: Rc<Parts>,
    /// The interfaces the parts' own files declare, by file.
    pub(crate) offers: Rc<Offers>,
    /// The mates made, and where.
    pub(crate) mated_at: Vec<(MateId, Loc)>,
    /// Each `place :travel`: the instance, whether its range is in degrees,
    /// and where (M4).
    pub(crate) travels: Vec<(InstanceId, bool, Loc)>,
    /// The variant this text is (`variant :as <name>`, T7.3): one design of
    /// alternatives is checked variant by variant, each its own text.
    pub(crate) variant: Option<String>,
    /// The part's density in kg/m³ (`density`, or `adopt :density`).
    pub(crate) density: Option<f64>,
    /// The brief the design brings in, as read (`brief`, T8.10).
    pub(crate) brief: Option<crate::brief::Brought>,
    /// Its statements checked against the design, once it is read whole.
    pub(crate) statements: Vec<crate::brief::Statement>,
    /// The brief's conceptual level, as its statements state it (T8.8).
    pub(crate) concept: Option<crate::brief::Concept>,
    /// Each `realise` line as written (cad-core-058), checked once the
    /// design is read whole.
    pub(crate) realises: Vec<crate::brief::Written>,
    /// The `realise` lines checked: what each realises, its instances' boxes.
    pub(crate) realised: Vec<crate::brief::realise::Realised>,
    /// Each `frame-at` as written, resolved once the mates have placed the
    /// instances (T7.3): the name, the axis and the face (an instance and the
    /// name of its interface each), the offset and where.
    pub(crate) frame_specs: Vec<FrameSpec>,
    /// The frames placed, in the order written.
    pub(crate) frames: Vec<cad_board::api::assembly::FrameFacts>,
    /// The balloons and the dimensions between instances' interfaces made in
    /// views of the assembly, and where: placed and resolved once the mates
    /// have placed the instances.
    pub(crate) assembly_drawn: Vec<(AssemblyDrawn, Loc)>,
    /// The sections cut on an instance's interface (cad-core-007 ruling 3),
    /// each with the instance and the interface's name, and where: their
    /// planes placed once the mates have placed the instances.
    pub(crate) sections_through: Vec<SectionThrough>,
    /// Each view put on a sheet, where the source made it: held against its
    /// sheet once the instances are placed (cad-asm-004 ruling 7).
    pub(crate) sheet_views: Vec<(cad_board::api::drawing::ViewId, Loc)>,
    pub(crate) sheet_tables: Vec<(cad_board::api::drawing::BomTableId, Loc)>,
    /// Each section view, where the source made it: a fact once the kernel
    /// has drawn it, as a sheet's views are.
    pub(crate) section_views: Vec<(cad_board::api::drawing::ViewId, Loc)>,
    /// The parts `part` named, in the order written.
    pub(crate) part_files: Vec<PartFile>,
    /// The alternative to take at each choice point, in written order; the
    /// first where none is given.
    pub(crate) choose: Rc<Choose>,
    /// The choice points read, in written order, until their steps are known.
    pub(crate) choices_read: Vec<ReadChoice>,
    /// The least the stack has been since the word running began: what it
    /// took is everything from here up.
    pub(crate) low: usize,
}

/// What an assembly drawing waits on the mates for.
#[derive(Clone, Copy, Debug)]
pub(crate) enum AssemblyDrawn {
    Balloon(cad_board::api::drawing::BalloonId),
    Between(DimensionId),
}

/// A `frame-at` as written: its name, the instance and interface of its
/// axis and of its face, the offset along the face's normal, and where.
pub(crate) struct FrameSpec {
    pub(crate) name: String,
    pub(crate) axis: (InstanceId, String),
    pub(crate) face: (InstanceId, String),
    pub(crate) offset: f64,
    pub(crate) loc: Loc,
}

/// A section cut on an instance's interface: the section, the view it is
/// cut from and the side it is seen from, the instance and the interface,
/// and where the source cut it.
pub(crate) struct SectionThrough {
    pub(crate) section: cad_board::api::drawing::ViewId,
    pub(crate) base: cad_board::api::drawing::ViewId,
    pub(crate) side: cad_board::api::drawing::SectionSide,
    pub(crate) instance: cad_board::api::assembly::InstanceId,
    pub(crate) interface: String,
    pub(crate) loc: Loc,
}

/// A choice point as it was read: its alternatives, where, and the value it
/// put on the stack, followed until a step takes it.
pub(crate) struct ReadChoice {
    pub(crate) alternatives: Vec<Literal>,
    pub(crate) loc: Loc,
    /// Where on the stack its value is, until a step takes it.
    pub(crate) slot: Option<usize>,
    /// The step that took it, by name.
    pub(crate) step: Option<String>,
    /// What it is named on the board, where not after its step: an
    /// interface's `:nominal` is named for the interface (cad-asm-003
    /// ruling 3).
    pub(crate) name: Option<String>,
    /// Written as a named value (`:nominal Ø40 mm :or Ø42 mm`): the word
    /// that takes it says its step.
    pub(crate) named: bool,
}

pub(crate) fn end(board: &Board) -> Cursor {
    board.cursors().last().unwrap_or_else(|| board.start())
}

/// A point is pinned either on the sketch origin (one lock) or by two
/// distances from it; the DoF it removes is two either way.
pub(crate) fn pin(d: SketchDof, at_origin: bool) -> SketchDof {
    use ConstraintKind::{DistanceX, DistanceY, Lock};
    if at_origin {
        d.constraint(Lock, 1)
    } else {
        d.constraint(DistanceX, 1).constraint(DistanceY, 1)
    }
}

pub(crate) fn rect_dof(d: SketchDof, at_origin: bool) -> Result<SketchDof, Unsupported> {
    use ConstraintKind::{Coincident, DistanceX, DistanceY, Horizontal, Vertical};
    let d = d
        .geometry(SketchGeometryKind::Line, 4)?
        .constraint(Coincident, 4)
        .constraint(Horizontal, 2)
        .constraint(Vertical, 2)
        .constraint(DistanceX, 1)
        .constraint(DistanceY, 1);
    Ok(pin(d, at_origin))
}

/// A chain of lines closed round its corners: each line's four, less a
/// coincidence at each corner and each corner pinned (T4.2).
pub(crate) fn chain_dof(d: SketchDof, corners: &[(f64, f64)]) -> Result<SketchDof, Unsupported> {
    let n = u32::try_from(corners.len()).unwrap_or(u32::MAX);
    let d = d
        .geometry(SketchGeometryKind::Line, n)?
        .constraint(ConstraintKind::Coincident, n);
    Ok(corners.iter().fold(d, |d, c| pin(d, *c == (0.0, 0.0))))
}

/// A ring of arcs: each arc's five, less its centre pinned and its diameter,
/// and a coincidence where each meets the next (T4.2).
pub(crate) fn ring_dof(d: SketchDof, at_origin: &[bool]) -> Result<SketchDof, Unsupported> {
    let n = u32::try_from(at_origin.len()).unwrap_or(u32::MAX);
    let d = d
        .geometry(SketchGeometryKind::Arc, n)?
        .constraint(ConstraintKind::Diameter, n)
        .constraint(ConstraintKind::Coincident, n);
    Ok(at_origin.iter().fold(d, |d, o| pin(d, *o)))
}

pub(crate) fn circle_dof(d: SketchDof, at_origin: bool) -> Result<SketchDof, Unsupported> {
    let d = d
        .geometry(SketchGeometryKind::Circle, 1)?
        .constraint(ConstraintKind::Diameter, 1);
    Ok(pin(d, at_origin))
}

impl<'a> Machine<'a> {
    pub(crate) fn new(lex: &'a Lexicon, mode: Mode, defs: HashMap<String, Rc<Definition>>) -> Self {
        Machine {
            lex,
            mode,
            board: Board::new(),
            stack: Vec::new(),
            inferred: Vec::new(),
            defs,
            defined: Vec::new(),
            libraries: Vec::new(),
            brought: Vec::new(),
            imports: Vec::new(),
            names: HashMap::new(),
            open: None,
            last: None,
            scope: Vec::new(),
            labelled: false,
            placeholders: 0,
            sketch_labels: HashMap::new(),
            depth: 0,
            problems: Vec::new(),
            unpredicted: 0,
            program: Program::new(),
            known: Rc::new(Known::new()),
            oracle: None,
            settled: Vec::new(),
            errored: Vec::new(),
            exposed_at: Vec::new(),
            hole_locs: Vec::new(),
            hole_axes: Vec::new(),
            held_pads: Vec::new(),
            held_sketches: Vec::new(),
            bounds: Vec::new(),
            queries: Vec::new(),
            extra_queries: Vec::new(),
            parts: Rc::new(Parts::new()),
            offers: Rc::new(Offers::new()),
            mated_at: Vec::new(),
            travels: Vec::new(),
            variant: None,
            brief: None,
            realises: Vec::new(),
            realised: Vec::new(),
            statements: Vec::new(),
            concept: None,
            frame_specs: Vec::new(),
            frames: Vec::new(),
            density: None,
            assembly_drawn: Vec::new(),
            sections_through: Vec::new(),
            sheet_views: Vec::new(),
            sheet_tables: Vec::new(),
            section_views: Vec::new(),
            part_files: Vec::new(),
            choose: Rc::new(Choose::new()),
            choices_read: Vec::new(),
            low: 0,
        }
    }

    pub(crate) fn problem(&mut self, kind: ProblemKind, loc: Loc) {
        self.problems.push(Problem::new(kind, loc));
    }

    pub(crate) fn board_problem(&mut self, e: impl std::fmt::Debug, loc: Loc) {
        self.problem(ProblemKind::Board(format!("{e:?}")), loc);
    }

    /// A name as bound: `inner` inside the definition calls being expanded, `a.b.inner`.
    pub(crate) fn path(&self, name: &str) -> String {
        if self.scope.is_empty() {
            name.to_owned()
        } else {
            format!("{}.{name}", self.scope.join("."))
        }
    }

    /// Whether `path` is taken, or differs from a name in use only by case.
    pub(crate) fn clash(&self, path: &str) -> Option<ProblemKind> {
        let drawn = self.drawing_names();
        if self.names.contains_key(path) || self.board.find(path).is_some() || drawn.contains(&path)
        {
            return Some(ProblemKind::NameTaken(path.to_owned()));
        }
        let lower = path.to_lowercase();
        self.names
            .keys()
            .map(String::as_str)
            .chain(self.board.names())
            .chain(drawn.iter().copied())
            .find(|n| n.to_lowercase() == lower)
            .map(|existing| ProblemKind::NameDiffersByCase {
                name: path.to_owned(),
                existing: existing.to_owned(),
            })
    }

    /// A name in use that `name` is another spelling of, if one is: the
    /// same but for case and the joiners `-` and `_`, where more than case
    /// differs (that is C0039's).
    pub(crate) fn near_duplicate(&self, name: &str) -> Option<String> {
        let drawn = self.drawing_names();
        let elements: Vec<&str> = self
            .open
            .iter()
            .flat_map(|o| o.drawn.iter())
            .filter_map(|d| {
                d.name
                    .as_deref()
                    .or(d.set.as_ref().map(|(s, _)| s.as_str()))
            })
            .collect();
        self.names
            .keys()
            .map(String::as_str)
            .chain(self.board.names())
            .chain(drawn.iter().copied())
            .chain(elements)
            .map(|n| n.rsplit('.').next().unwrap_or(n))
            .find(|n| spelled_near(name, n))
            .map(str::to_owned)
    }

    /// The names of the sheets, views and dimensions drawn so far: one
    /// namespace with everything else (Law 10).
    pub(crate) fn drawing_names(&self) -> Vec<&str> {
        let b = &self.board;
        let sheets = b
            .iter::<SheetId>()
            .into_iter()
            .filter_map(|i| b.get(i).map(|s| s.name()));
        let views = b
            .iter::<ViewId>()
            .into_iter()
            .filter_map(|i| b.get(i).map(|v| v.name()));
        let dims = b
            .iter::<DimensionId>()
            .into_iter()
            .filter_map(|i| b.get(i).map(|d| d.name()));
        let mates = b
            .iter::<MateId>()
            .into_iter()
            .filter_map(|i| b.get(i).map(Mate::name));
        sheets.chain(views).chain(dims).chain(mates).collect()
    }

    pub(crate) fn finish(&mut self) {
        if let Some(open) = self.open.take() {
            if !open.broken {
                self.problem(ProblemKind::UnclosedSketch(open.name.clone()), open.loc);
            }
            self.record_errored(&open);
        }
        self.resolve_interfaces();
        self.solve_mates();
        self.place_frames();
        self.place_sections();
        self.views_on_their_sheets();
        self.record_drawn_views();
        self.resolve_assembly_drawing();
        self.record_choices();
        self.resolve_brief();
        if self.mode == Mode::Check {
            self.queries = self.list_queries();
        }
    }

    /// Each view's predicted extent at its scale, and each table's, held
    /// against its sheet's drawing space and title block (the frame-fit row,
    /// cad-core-021): an overrun is refused, naming the sheet, the item and
    /// by how much.
    fn views_on_their_sheets(&mut self) {
        if self.mode != Mode::Check {
            return;
        }
        let sheet_of =
            |b: &Board, s: SheetId| b.get(s).map(|s| s.name().to_owned()).unwrap_or_default();
        let views: Vec<_> = self
            .sheet_views
            .iter()
            .chain(&self.section_views)
            .copied()
            .collect();
        for (view, loc) in views {
            let over = tenths(self.board.off_sheet(view, None));
            let Some(v) = self.board.get(view) else {
                continue;
            };
            if over.is_empty() {
                continue;
            }
            let (sheet, item) = (sheet_of(&self.board, v.sheet()), v.name().to_owned());
            self.problem(ProblemKind::OffSheet { sheet, item, over }, loc);
        }
        for (table, loc) in self.sheet_tables.clone() {
            let over = tenths(self.board.table_off_sheet(table));
            let Some(t) = self.board.get(table) else {
                continue;
            };
            if over.is_empty() {
                continue;
            }
            let (sheet, item) = (sheet_of(&self.board, t.sheet()), t.name().to_owned());
            self.problem(ProblemKind::OffSheet { sheet, item, over }, loc);
        }
    }

    /// What fills a hole of a kind: a literal of its unit, the words whose
    /// outputs are of that kind, and for a part the words that draw one.
    pub(crate) fn fills(&self, kind: &str) -> Vec<String> {
        let literal = match kind {
            "length" => Some("<n> mm"),
            "diameter" => Some("Ø<n> mm"),
            "angle" => Some("<n> deg"),
            "count" => Some("<n> off"),
            _ => None,
        };
        let words = self.lex.entries_iter().filter(|e| {
            if kind == Ty::Part.name() {
                matches!(e.op, Op::PushPlane(_) | Op::OpenSketch | Op::Pad | Op::Part)
            } else {
                e.signature.outputs.iter().any(|p| p.ty.name() == kind)
            }
        });
        literal
            .map(str::to_owned)
            .into_iter()
            .chain(words.map(|e| e.name.clone()))
            .collect()
    }

    /// Every query on the board and off it, once each, in the order written,
    /// with the steps and interfaces that wait on it.
    pub(crate) fn list_queries(&self) -> Vec<QueryItem> {
        let held = self.board.queries().into_iter().filter_map(|(n, q)| {
            let at = self.hole_locs.iter().find(|(m, _)| *m == n)?.1;
            Some((q.clone(), at))
        });
        let mut out: Vec<QueryItem> = Vec::new();
        for (query, at) in held.chain(self.extra_queries.iter().cloned()) {
            if out
                .iter()
                .any(|i| i.node == query.node && i.missing == query.missing)
            {
                continue;
            }
            let steps = self.board.names().into_iter().filter(|label| {
                *label != query.node
                    && self
                        .board
                        .find(label)
                        .and_then(|n| self.board.blocked_by(n))
                        .as_ref()
                        == Some(&query)
            });
            let interfaces =
                self.board
                    .iter::<InterfaceId>()
                    .into_iter()
                    .filter_map(|i| match self.board.resolution(i) {
                        Some(Resolution::Pending(q)) if *q == query => {
                            self.board.get(i).map(|i| i.name())
                        }
                        Some(
                            Resolution::Pending(_)
                            | Resolution::Resolved(_)
                            | Resolution::Ambiguous(_)
                            | Resolution::Lost(_),
                        )
                        | None => None,
                    });
            let dimensions =
                self.board
                    .iter::<DimensionId>()
                    .into_iter()
                    .filter_map(|d| match self.board.resolution(d) {
                        Some(Resolution::Pending(q)) if *q == query => {
                            self.board.get(d).map(|d| d.name())
                        }
                        Some(
                            Resolution::Pending(_)
                            | Resolution::Resolved(_)
                            | Resolution::Ambiguous(_)
                            | Resolution::Lost(_),
                        )
                        | None => None,
                    });
            out.push(QueryItem {
                blocks: steps
                    .chain(interfaces)
                    .chain(dimensions)
                    .map(str::to_owned)
                    .collect(),
                fills: self.fills(query.kind),
                holds_while: self
                    .board
                    .find(&query.node)
                    .map(|n| {
                        self.bounds
                            .iter()
                            .filter(|(m, _)| *m == n)
                            .map(|(_, b)| b.clone())
                            .collect()
                    })
                    .unwrap_or_default(),
                node: query.node,
                missing: query.missing,
                kind: query.kind,
                loc: at,
            });
        }
        out.sort_by_key(|i| (i.loc.line, i.loc.col));
        out
    }

    /// Note a sketch that errored, with the code of its first problem.
    pub(crate) fn record_errored(&mut self, open: &Open) {
        if self.mode != Mode::Check || open.name.is_empty() {
            return;
        }
        let first = self
            .problems
            .iter()
            .skip(open.problems_from)
            .find(|p| p.is_error());
        if let Some(p) = first {
            self.errored.push(ErroredSketch {
                name: open.name.clone(),
                code: p.kind.code(),
                loc: open.loc,
            });
        }
    }

    pub(crate) fn run(&mut self, toks: &[Token]) {
        let mut i = 0;
        while let Some(t) = toks.get(i) {
            match &t.kind {
                TokenKind::Comment(_) => i = after(i, 1),
                TokenKind::Text(text) => {
                    self.problem(ProblemKind::StrayText(text.clone()), t.loc);
                    i = after(i, 1);
                }
                TokenKind::Literal(l) => {
                    self.stack.push(Slot {
                        ty: l.ty(),
                        value: l.value.map_or(Value::Pending(t.loc), Value::Num),
                    });
                    i = after(i, 1);
                }
                TokenKind::Choice(alternatives) => {
                    self.choice(alternatives, t.loc);
                    i = after(i, 1);
                }
                TokenKind::BareNumber => {
                    self.stack.push(Slot::poison(Ty::Length));
                    i = after(i, 1);
                }
                TokenKind::Named(key) => {
                    self.problem(
                        ProblemKind::NamedValue {
                            word: String::new(),
                            key: key.clone(),
                            why: NamedWhy::NoWord,
                        },
                        t.loc,
                    );
                    i = after(i, 1);
                }
                TokenKind::Stack(sc) => {
                    self.annotate(sc, t.loc);
                    i = after(i, 1);
                }
                TokenKind::DefStart => i = self.define(toks, i),
                TokenKind::DefEnd => {
                    self.problem(ProblemKind::StrayDefinitionEnd, t.loc);
                    i = after(i, 1);
                }
                TokenKind::Word(_) => i = self.word(toks, i),
            }
        }
    }

    // ---- stack ------------------------------------------------------------

    pub(crate) fn pop(&mut self, ty: Ty) -> Option<Slot> {
        if let Some(s) = self.stack.pop() {
            self.low = self.low.min(self.stack.len());
            return Some(s);
        }
        match self.mode {
            Mode::Infer => {
                self.inferred.insert(0, ty);
                Some(Slot {
                    ty,
                    value: Value::Unknown,
                })
            }
            Mode::Check => None,
        }
    }

    /// Pop a word's inputs, top first, checking each against the signature.
    /// `None` after any problem; the inputs are consumed either way.
    pub(crate) fn pop_args(&mut self, word: &str, params: &[Param], loc: Loc) -> Option<Vec<Slot>> {
        if self.mode == Mode::Check && self.stack.len() < params.len() {
            self.problem(
                ProblemKind::StackUnderflow {
                    word: word.to_owned(),
                    wants: params.len(),
                    has: self.stack.len(),
                },
                loc,
            );
            self.stack.clear();
            self.low = 0;
            return None;
        }
        // the two-solid `between` T8.1 removed: refused with what to write,
        // not as a type mismatch (T8.6)
        if self.mode == Mode::Check
            && word == "between"
            && self
                .stack
                .iter()
                .rev()
                .take(params.len())
                .all(|s| s.ty == Ty::Solid)
        {
            self.stack
                .truncate(self.stack.len().saturating_sub(params.len()));
            self.low = self.low.min(self.stack.len());
            self.problem(ProblemKind::BetweenOfSolids, loc);
            return None;
        }
        let mut got = Vec::with_capacity(params.len());
        let mut ok = true;
        for p in params.iter().rev() {
            let slot = self.pop(p.ty)?;
            if !slot.value.is_poison() && slot.ty != p.ty {
                // a part's history is not on this board (ruling 7 on cad-asm-000)
                let kind = if matches!(slot.ty, Ty::Part | Ty::Instance) {
                    ProblemKind::NotAPartWord {
                        word: word.to_owned(),
                    }
                } else {
                    ProblemKind::TypeMismatch {
                        word: word.to_owned(),
                        expected: p.ty,
                        found: slot.ty,
                    }
                };
                self.problem(kind, loc);
                ok = false;
            }
            got.push(slot);
        }
        got.reverse();
        ok.then_some(got)
    }

    pub(crate) fn push_outputs(&mut self, sig: &Signature, values: Option<Vec<Value>>) {
        match values {
            Some(vs) if vs.len() == sig.outputs.len() => {
                for (p, value) in sig.outputs.iter().zip(vs) {
                    self.stack.push(Slot { ty: p.ty, value });
                }
            }
            Some(_) | None => {
                for p in &sig.outputs {
                    self.stack.push(Slot::poison(p.ty));
                }
            }
        }
    }

    // ---- words ------------------------------------------------------------

    pub(crate) fn word(&mut self, toks: &[Token], i: usize) -> usize {
        let Some(Token {
            kind: TokenKind::Word(w),
            loc,
        }) = toks.get(i)
        else {
            return after(i, 1);
        };
        let loc = *loc;
        let lex = self.lex;
        let entry = lex.get(w);
        let def = if entry.is_none() {
            self.defs.get(w).cloned()
        } else {
            None
        };
        // The word reads ahead: its name operand, then its named values. They
        // belong to it, and nothing is carried to the word after (ruled 2026-10-19).
        let mut j = after(i, 1);
        let mut name = None;
        if entry.is_some_and(|e| e.takes_name)
            && let Some(Token {
                kind: TokenKind::Word(n),
                loc: name_loc,
            }) = toks.get(j)
        {
            name = Some((n.clone(), *name_loc));
            j = after(j, 1);
        }
        // or the file it reads, in quotes (`part "housing.cad"`)
        if entry.is_some_and(|e| e.takes_file)
            && let Some(Token {
                kind: TokenKind::Text(f),
                loc: file_loc,
            }) = toks.get(j)
        {
            name = Some((f.clone(), *file_loc));
            j = after(j, 1);
        }
        let mut named = Vec::new();
        while let Some(Token {
            kind: TokenKind::Named(key),
            loc: key_loc,
        }) = toks.get(j)
        {
            // the names a brief's path is realised by (cad-core-058): as many
            // words as follow on the key's line
            let realisers = entry.is_some_and(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .any(|p| p.label == *key && p.ty == Ty::Names)
            });
            if realisers {
                let mut k = after(j, 1);
                let mut given = Vec::new();
                let mut last = *key_loc;
                while let Some(Token {
                    kind: TokenKind::Word(n),
                    loc: l,
                }) = toks.get(k)
                    && l.line == key_loc.line
                {
                    given.push(n.clone());
                    last = *l;
                    k = after(k, 1);
                }
                if !given.is_empty() {
                    named.push(Named {
                        key: key.clone(),
                        value: NamedValue::Names(given),
                        loc: key_loc.through(last),
                    });
                    j = k;
                    continue;
                }
            }
            // as many literals as an envelope takes: two or three
            let several = entry.is_some_and(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .any(|p| p.label == *key && matches!(p.ty, Ty::Envelope | Ty::Point3))
            });
            if several {
                let mut k = after(j, 1);
                let mut lits = Vec::new();
                let mut last = *key_loc;
                while lits.len() < 3
                    && let Some(Token {
                        kind: TokenKind::Literal(l),
                        loc: l_loc,
                    }) = toks.get(k)
                {
                    lits.push(*l);
                    last = *l_loc;
                    k = after(k, 1);
                }
                if !lits.is_empty() {
                    named.push(Named {
                        key: key.clone(),
                        value: NamedValue::Lits(lits),
                        loc: key_loc.through(last),
                    });
                    j = k;
                    continue;
                }
            }
            // a turn: the axis named, then the angle
            let turn = entry.is_some_and(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .any(|p| p.label == *key && p.ty == Ty::Rotation)
            });
            if turn
                && let (
                    Some(Token {
                        kind: TokenKind::Word(axis),
                        ..
                    }),
                    Some(Token {
                        kind: TokenKind::Literal(angle),
                        loc: l,
                    }),
                ) = (toks.get(after(j, 1)), toks.get(after(j, 2)))
            {
                named.push(Named {
                    key: key.clone(),
                    value: NamedValue::Turn(axis.clone(), *angle),
                    loc: key_loc.through(*l),
                });
                j = after(j, 3);
                continue;
            }
            // a definition's list of points: as many lengths as follow
            let points = def.as_ref().is_some_and(|d| {
                d.signature
                    .named
                    .iter()
                    .any(|p| p.label == *key && p.ty == Ty::Points)
            });
            if points {
                let mut k = after(j, 1);
                let mut lits = Vec::new();
                let mut last = *key_loc;
                while let Some(Token {
                    kind: TokenKind::Literal(l),
                    loc: l_loc,
                }) = toks.get(k)
                {
                    lits.push(*l);
                    last = *l_loc;
                    k = after(k, 1);
                }
                if !lits.is_empty() {
                    named.push(Named {
                        key: key.clone(),
                        value: NamedValue::Lits(lits),
                        loc: key_loc.through(last),
                    });
                    j = k;
                    continue;
                }
            }
            let pair = entry.is_some_and(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .any(|p| p.label == *key && matches!(p.ty, Ty::Position | Ty::Travel))
            }) || def.as_ref().is_some_and(|d| {
                d.signature
                    .named
                    .iter()
                    .any(|p| p.label == *key && p.ty == Ty::Point2)
            });
            let pair_value = match (toks.get(after(j, 1)), toks.get(after(j, 2))) {
                (
                    Some(Token {
                        kind: TokenKind::Literal(a),
                        ..
                    }),
                    Some(Token {
                        kind: TokenKind::Literal(b),
                        loc: l,
                    }),
                ) if pair => Some((NamedValue::Pair(*a, *b), *l)),
                _ => None,
            };
            if let Some((value, value_loc)) = pair_value {
                named.push(Named {
                    key: key.clone(),
                    value,
                    loc: key_loc.through(value_loc),
                });
                j = after(j, 3);
                continue;
            }
            // several names of one kind: as many words as are among its names
            let list = entry.and_then(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .find(|p| p.label == *key && p.ty == Ty::Projections)
                    .and_then(|p| p.ty.names())
            });
            if let Some(names) = list {
                let mut k = after(j, 1);
                let mut given = Vec::new();
                while let Some(Token {
                    kind: TokenKind::Word(n),
                    loc: l,
                }) = toks.get(k)
                    && names.contains(&n.as_str())
                {
                    given.push((n.clone(), *l));
                    k = after(k, 1);
                }
                if let Some(&(_, last)) = given.last() {
                    named.push(Named {
                        key: key.clone(),
                        value: NamedValue::Names(given.into_iter().map(|(n, _)| n).collect()),
                        loc: key_loc.through(last),
                    });
                    j = k;
                    continue;
                }
            }
            // a plane from an instance's interface (cad-core-007 ruling 3):
            // `:through shell-1 interface bearing`, read as `shell-1.bearing`
            let plane = entry.is_some_and(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .any(|p| p.label == *key && p.ty == Ty::Plane)
            });
            if plane
                && let (
                    Some(Token {
                        kind: TokenKind::Word(instance),
                        ..
                    }),
                    Some(Token {
                        kind: TokenKind::Word(word),
                        ..
                    }),
                    Some(Token {
                        kind: TokenKind::Word(interface),
                        loc: l,
                    }),
                ) = (
                    toks.get(after(j, 1)),
                    toks.get(after(j, 2)),
                    toks.get(after(j, 3)),
                )
                && word == "interface"
            {
                named.push(Named {
                    key: key.clone(),
                    value: NamedValue::Name(format!("{instance}.{interface}")),
                    loc: key_loc.through(*l),
                });
                j = after(j, 4);
                continue;
            }
            let value = match toks.get(after(j, 1)) {
                Some(Token {
                    kind: TokenKind::Word(n),
                    loc: l,
                }) if key == "as"
                    || entry.is_some_and(|e| {
                        e.signature.named.iter().chain(&e.optional).any(|p| {
                            p.label == *key
                                && (p.ty.names().is_some()
                                    || matches!(
                                        p.ty,
                                        Ty::Path
                                            | Ty::Plane
                                            | Ty::Thread
                                            | Ty::Side
                                            | Ty::State
                                            | Ty::Node
                                            | Ty::Connection
                                    ))
                        })
                    }) =>
                {
                    Some((NamedValue::Name(n.clone()), *l))
                }
                Some(Token {
                    kind: TokenKind::Literal(lit),
                    loc: l,
                }) if key != "as" => Some((NamedValue::Lit(*lit), *l)),
                Some(Token {
                    kind: TokenKind::Text(t),
                    loc: l,
                }) if key != "as" => Some((NamedValue::Text(t.clone()), *l)),
                Some(Token {
                    kind: TokenKind::BareNumber,
                    loc: l,
                }) => Some((NamedValue::Skip, *l)),
                // an interface's nominal is a design choice (cad-asm-003
                // ruling 3): `expose :nominal Ø40 mm :or Ø42 mm`
                Some(Token {
                    kind: TokenKind::Choice(alternatives),
                    loc: l,
                }) if key == "nominal" && entry.is_some_and(|e| e.name == "expose") => self
                    .named_choice(alternatives, *l)
                    .map(|lit| (NamedValue::Lit(lit), *l)),
                // any other named value is one value: a choice point is a
                // number a word takes from the stack
                Some(Token {
                    kind: TokenKind::Choice(_),
                    loc: l,
                }) => {
                    self.problem(
                        ProblemKind::BadChoice(format!(
                            "`:{key}` takes one value; a choice point is written where a word takes the number from the stack (`5 mm :or 3 mm fillet`)"
                        )),
                        *l,
                    );
                    Some((NamedValue::Skip, *l))
                }
                Some(_) | None => None,
            };
            match value {
                Some((value, value_loc)) => {
                    named.push(Named {
                        key: key.clone(),
                        value,
                        loc: key_loc.through(value_loc),
                    });
                    j = after(j, 2);
                }
                None => {
                    self.problem(
                        ProblemKind::NamedValue {
                            word: w.clone(),
                            key: key.clone(),
                            why: NamedWhy::NoValue,
                        },
                        *key_loc,
                    );
                    named.push(Named {
                        key: key.clone(),
                        value: NamedValue::Skip,
                        loc: *key_loc,
                    });
                    j = after(j, 1);
                }
            }
        }
        let made = self.board.names().len();
        let low = std::mem::replace(&mut self.low, self.stack.len());
        let label = named.iter().find_map(|n| match &n.value {
            NamedValue::Name(l) if n.key == "as" => Some(l.clone()),
            NamedValue::Lit(_)
            | NamedValue::Name(_)
            | NamedValue::Pair(..)
            | NamedValue::Names(_)
            | NamedValue::Text(_)
            | NamedValue::Lits(_)
            | NamedValue::Turn(..)
            | NamedValue::Skip => None,
        });
        // the naming rules (V&S Selection): the dot is qualification's, and a
        // second spelling of a name in use is flagged
        let given = name
            .as_ref()
            .filter(|_| entry.is_some_and(|e| e.takes_name))
            .map(|(n, at)| (n.clone(), *at))
            .into_iter()
            .chain(label.clone().map(|l| (l, loc)));
        // a brief's statement takes a path as its subject (T8.10); in a design
        // it is refused whole, at the word
        let statement = entry.is_some_and(|e| {
            matches!(
                e.op,
                Op::Define
                    | Op::Limit
                    | Op::Require
                    | Op::Connect
                    | Op::Prefer
                    | Op::Choose
                    | Op::Realise
            )
        });
        for (n, at) in given.filter(|_| !statement) {
            if n.contains('.') {
                self.problem(ProblemKind::DottedName(n), at);
            } else if let Some(existing) = self.near_duplicate(&n) {
                self.problem(ProblemKind::NearDuplicate { name: n, existing }, at);
            }
        }
        if let Some(entry) = entry {
            self.exec(entry, loc, &named, name);
            self.follow_choices(made, label);
            self.low = low.min(self.low);
        } else if let Some(def) = def {
            self.call(&def, loc, &named);
        } else if let Some(slot) = self.names.get(&self.path(w)).cloned() {
            self.validate_named(w, (&[], &[]), false, &named, loc);
            self.stack.push(slot);
            self.last = None;
        } else if let Some(value) = self.qualified_site(w) {
            // an interface of an instance's part, through the instance: the
            // part transparent in its instance's scope (cad-core-001 ruling 3)
            self.validate_named(w, (&[], &[]), false, &named, loc);
            self.stack.push(Slot {
                ty: Ty::Interface,
                value,
            });
            self.last = None;
        } else if let Some(value) = self.swept_element(w) {
            // an element a feature swept, by the feature's name and its own
            self.validate_named(w, (&[], &[]), false, &named, loc);
            self.stack.push(Slot {
                ty: Ty::Element,
                value,
            });
            self.last = None;
        } else if let Some(at) = self.open.as_ref().and_then(|o| {
            o.drawn.iter().position(|d| {
                d.name.as_deref() == Some(w.as_str())
                    || d.set.as_ref().is_some_and(|(s, k)| s == w && *k == 1)
            })
        }) {
            // an element of the sketch being drawn, by its name
            self.validate_named(w, (&[], &[]), false, &named, loc);
            self.stack.push(Slot {
                ty: Ty::Element,
                value: Value::Element(at),
            });
            self.last = None;
        } else {
            self.problem(ProblemKind::UnknownWord(w.clone()), loc);
        }
        j
    }

    /// `cap-1.seat`: the interface `seat` the part of instance `cap-1`
    /// offers, as `cap-1 interface seat` writes it (cad-core-001 ruling 3).
    /// Of a made part whose file this check has not read (it could not be),
    /// unknown, as the worded form has it: the part's failure is its own,
    /// and the reference adds nothing to it (cad-core-006 ruling 6).
    pub(crate) fn qualified_site(&self, w: &str) -> Option<Value> {
        let (head, interface) = w.split_once('.')?;
        let Some(Value::Instance(id)) = self.names.get(&self.path(head)).map(|s| &s.value) else {
            return None;
        };
        let Some(offers) = self.offers_of(*id) else {
            return Some(Value::Unknown);
        };
        offers
            .iter()
            .any(|o| o.name == interface)
            .then(|| Value::Site(*id, interface.to_owned()))
    }

    /// An element of a sketch a feature was made from, named in the
    /// feature's scope or the sketch's (`spindle.journal-2`,
    /// `profile.journal-2`, `shell.lobe`, `shell.lobe.3`, `outline.4`): the
    /// feature, and the places of the element, or of a set's elements.
    pub(crate) fn swept_element(&self, w: &str) -> Option<Value> {
        let (head, element) = w.split_once('.')?;
        // the feature and the sketch it was made from, as the program has them
        let made = |f: &crate::program::FeatureItem| -> Option<(NodeId, NodeId)> {
            let feature = self.board.find(f.label())?;
            let sketch = self.board.find(f.profile())?;
            Some((feature, sketch))
        };
        let features = self.program.items.iter().filter_map(|i| {
            if let crate::program::Item::Feature(f) = i {
                Some(f)
            } else {
                None
            }
        });
        let (feature, sketch) = match self.names.get(&self.path(head)).map(|s| &s.value) {
            Some(Value::Solid(f)) => {
                let label = self.board.label(*f)?;
                features
                    .clone()
                    .find(|i| i.label() == label)
                    .and_then(made)?
            }
            Some(Value::Sketch(s)) => {
                let label = self.board.label(*s)?;
                features
                    .clone()
                    .find(|i| i.profile() == label)
                    .and_then(made)?
            }
            Some(_) | None => return None,
        };
        let elements = self.board.elements(sketch);
        if let Some(e) = elements.iter().find(|e| e.label() == element) {
            return Some(Value::Swept(feature, e.place(), 1));
        }
        let set: Vec<u32> = elements
            .iter()
            .filter(|e| e.set().is_some_and(|(s, _)| s == element))
            .map(|e| e.place())
            .collect();
        let first = *set.first()?;
        let count = u32::try_from(set.len()).ok()?;
        // a set's elements were drawn one after another
        let contiguous = set
            .iter()
            .zip(first..)
            .all(|(place, expected)| *place == expected);
        contiguous.then_some(Value::Swept(feature, first, count))
    }

    /// Check the named values given to a word against what it declares.
    /// `labels`: the word also takes an optional `:as <name>`.
    pub(crate) fn validate_named(
        &mut self,
        word: &str,
        (declared, optional): (&[Param], &[Param]),
        labels: bool,
        given: &[Named],
        loc: Loc,
    ) {
        let mut seen: Vec<&str> = Vec::new();
        for g in given {
            let problem = |why| ProblemKind::NamedValue {
                word: word.to_owned(),
                key: g.key.clone(),
                why,
            };
            if seen.contains(&g.key.as_str()) {
                self.problem(problem(NamedWhy::Duplicate), g.loc);
                continue;
            }
            seen.push(&g.key);
            if g.key == "as" && labels {
                continue;
            }
            match declared.iter().chain(optional).find(|p| p.label == g.key) {
                None => self.problem(problem(NamedWhy::Unknown), g.loc),
                Some(p) => match (&g.value, p.ty) {
                    (NamedValue::Lit(l), ty) if !ty.takes(l.ty()) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: l.ty(),
                        }),
                        g.loc,
                    ),
                    (NamedValue::Name(n), Ty::Axis) => {
                        if !matches!(n.as_str(), "x" | "y" | "z") {
                            self.problem(problem(NamedWhy::NotAnAxis(n.clone())), g.loc);
                        }
                    }
                    (NamedValue::Name(n), Ty::Corner) => {
                        if FrameOrigin::parse(n).is_none() {
                            self.problem(problem(NamedWhy::NotACorner(n.clone())), g.loc);
                        }
                    }
                    (NamedValue::Name(n), Ty::Plane) => {
                        // a datum plane, or an instance's interface (`shell-1
                        // interface bearing`, cad-core-007 ruling 3), whose
                        // plane the word that takes it places
                        let instance = n.split_once('.').is_some_and(|(i, _)| {
                            self.board
                                .iter::<cad_board::api::assembly::InstanceId>()
                                .into_iter()
                                .any(|x| self.board.get(x).is_some_and(|x| x.name() == i))
                        });
                        if self.datum_plane(n).is_none() && !instance {
                            self.problem(problem(NamedWhy::NotAPlane(n.clone())), g.loc);
                        }
                    }
                    (NamedValue::Name(n), Ty::Path) => {
                        if let Some(why) = path_refusal(n) {
                            self.problem(
                                ProblemKind::ExportPath {
                                    path: n.clone(),
                                    why,
                                },
                                g.loc,
                            );
                        }
                    }
                    (NamedValue::Pair(a, b), Ty::Travel) => {
                        let one = a.ty() == b.ty() && matches!(a.ty(), Ty::Length | Ty::Angle);
                        if !one {
                            self.problem(
                                problem(NamedWhy::Wrong {
                                    expected: Ty::Travel,
                                    found: b.ty(),
                                }),
                                g.loc,
                            );
                        }
                    }
                    (NamedValue::Pair(a, b), Ty::Position | Ty::Point2) => {
                        for l in [a, b] {
                            if l.ty() != Ty::Length {
                                self.problem(
                                    problem(NamedWhy::Wrong {
                                        expected: Ty::Length,
                                        found: l.ty(),
                                    }),
                                    g.loc,
                                );
                                break;
                            }
                        }
                    }
                    (NamedValue::Lits(ls), Ty::Points) => {
                        if let Err(why) = points_of(ls) {
                            self.problem(problem(NamedWhy::NotAPointList(why.to_owned())), g.loc);
                        }
                    }
                    (NamedValue::Lits(ls), Ty::Envelope) => {
                        if envelope_of(ls).is_none() {
                            self.problem(problem(NamedWhy::NotAnEnvelope), g.loc);
                        }
                    }
                    (NamedValue::Lits(ls), Ty::Point3) => {
                        if point3_of(ls).is_none() {
                            self.problem(problem(NamedWhy::NotAPoint3), g.loc);
                        }
                    }
                    (NamedValue::Turn(axis, angle), Ty::Rotation) => {
                        if world_axis_named(axis).is_none()
                            || angle.ty() != Ty::Angle
                            || angle.value.is_none()
                        {
                            self.problem(problem(NamedWhy::NotARotation), g.loc);
                        }
                    }
                    (NamedValue::Turn(..), ty) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: Ty::Rotation,
                        }),
                        g.loc,
                    ),
                    (NamedValue::Lit(_) | NamedValue::Name(_), Ty::Rotation) => {
                        self.problem(problem(NamedWhy::NotARotation), g.loc);
                    }
                    (NamedValue::Lit(_), Ty::Point3) => {
                        self.problem(problem(NamedWhy::NotAPoint3), g.loc);
                    }
                    (NamedValue::Lits(_), ty) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: Ty::Envelope,
                        }),
                        g.loc,
                    ),
                    (NamedValue::Text(_), Ty::Text) => {}
                    (NamedValue::Text(_), ty) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: Ty::Text,
                        }),
                        g.loc,
                    ),
                    (NamedValue::Pair(..), ty) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: Ty::Position,
                        }),
                        g.loc,
                    ),
                    (NamedValue::Lit(l), Ty::Position) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: Ty::Position,
                            found: l.ty(),
                        }),
                        g.loc,
                    ),
                    (
                        NamedValue::Name(n),
                        ty @ (Ty::InterfaceKind
                        | Ty::Fit
                        | Ty::Projection
                        | Ty::Projections
                        | Ty::SheetSize
                        | Ty::DimensionKind
                        | Ty::DimensionSide
                        | Ty::SectionSide
                        | Ty::ExportFormat
                        | Ty::Item
                        | Ty::NounKind
                        | Ty::Movement
                        | Ty::Face
                        | Ty::Referee),
                    ) => {
                        if !ty.names().is_some_and(|ns| ns.contains(&n.as_str())) {
                            self.problem(
                                problem(NamedWhy::NotOneOf {
                                    given: n.clone(),
                                    ty,
                                }),
                                g.loc,
                            );
                        }
                    }
                    // a brief's side and state: read against the design by `brief`
                    (NamedValue::Name(_), Ty::Side | Ty::State | Ty::Node | Ty::Connection) => {}
                    (NamedValue::Name(n), Ty::Thread) => {
                        if let Err(why) = cad_board::api::assembly::Thread::parse(n) {
                            self.problem(
                                problem(NamedWhy::NotAThread {
                                    given: n.clone(),
                                    why: why.to_owned(),
                                }),
                                g.loc,
                            );
                        }
                    }
                    (NamedValue::Name(_), ty) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: Ty::Axis,
                        }),
                        g.loc,
                    ),
                    // read only as far as the words are among its names
                    (NamedValue::Names(_), Ty::Projections | Ty::Names) => {}
                    (NamedValue::Names(_), ty) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: Ty::Projections,
                        }),
                        g.loc,
                    ),
                    (NamedValue::Lit(_), _) | (NamedValue::Skip, _) => {}
                },
            }
        }
        for p in declared {
            if !seen.contains(&p.label.as_str()) {
                self.problem(
                    ProblemKind::NamedValue {
                        word: word.to_owned(),
                        key: p.label.clone(),
                        why: NamedWhy::Missing,
                    },
                    loc,
                );
            }
        }
    }

    pub(crate) fn exec(
        &mut self,
        e: &Entry,
        loc: Loc,
        named: &[Named],
        name: Option<(String, Loc)>,
    ) {
        // a word with a second set of inputs takes it when the top of the stack is of that type
        let also;
        // the inputs that fit the top of the stack whole; failing that, the set
        // whose last input is of the top's type, so the error names that set
        let fits = |params: &[Param]| {
            params.len() <= self.stack.len()
                && params
                    .iter()
                    .rev()
                    .zip(self.stack.iter().rev())
                    .all(|(p, s)| p.ty == s.ty)
        };
        let alt = if fits(&e.signature.inputs) {
            None
        } else {
            e.also
                .iter()
                .enumerate()
                .find(|(_, alt)| fits(alt))
                .or_else(|| {
                    self.stack.last().and_then(|top| {
                        e.also
                            .iter()
                            .enumerate()
                            .find(|(_, alt)| alt.last().is_some_and(|p| p.ty == top.ty))
                    })
                })
        };
        let e = match alt {
            Some((i, inputs)) => {
                // a repeat in the sketch rules nothing on the board: its
                // contract is the sketch's (T4.2)
                let in_sketch = inputs.iter().any(|p| p.ty == Ty::Element);
                also = Entry {
                    signature: Signature {
                        inputs: inputs.clone(),
                        outputs: e
                            .also_outputs
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| e.signature.outputs.clone()),
                        ..e.signature.clone()
                    },
                    binds: if in_sketch { None } else { e.binds },
                    ..e.clone()
                };
                &also
            }
            None => e,
        };
        self.validate_named(
            &e.name,
            (&e.signature.named, &e.optional),
            e.labels,
            named,
            loc,
        );
        let label = label_of(named);
        let name_text = name.as_ref().map(|(n, _)| n.clone());
        let mut ok = true;
        // an operand already poisoned by a reported error explains the refusal
        let poisoned = self
            .stack
            .iter()
            .rev()
            .take(e.signature.inputs.len())
            .any(|s| s.value.is_poison());
        // A dress-up given a reference that is Ambiguous or Lost says so, with the
        // reference and its producer named, before the board's general verdict.
        let refused = if self.mode == Mode::Check && matches!(e.op, Op::Fillet | Op::Chamfer) {
            self.refused_edges(e)
        } else {
            None
        };
        if let Some(kind) = refused {
            if !poisoned {
                self.problem(kind, loc);
            }
            ok = false;
        } else if self.mode == Mode::Check
            && let Some(w) = e.binds.filter(|w| ruled_before_operands(*w))
            && let Verdict::Illegal(why) = self.board.verdict(w, end(&self.board))
        {
            if !poisoned {
                self.problem(
                    ProblemKind::Illegal {
                        word: e.name.clone(),
                        why,
                    },
                    loc,
                );
            }
            ok = false;
        }
        let args = self.pop_args(&e.name, &e.signature.inputs, loc);
        // every other word the board rules on is asked once its operands have
        // their types: the board's precondition, the one legal_moves offers by
        // (a stand-in left by a word refused before says nothing of the board)
        if ok
            && !poisoned
            && args.as_ref().is_some_and(|a| {
                a.iter()
                    .all(|s| !matches!(s.value, Value::Poison | Value::Unknown))
            })
            && self.mode == Mode::Check
            && let Some(w) = e.binds.filter(|w| !ruled_before_operands(*w))
            && let Verdict::Illegal(why) = self.board.verdict(w, end(&self.board))
        {
            self.problem(refusal(&e.name, w, why), loc);
            ok = false;
        }
        let outputs = match (ok, args) {
            (true, Some(args)) => self.effect(e, &args, loc, name, label, named),
            (false, Some(_)) | (true | false, None) => None,
        };
        if outputs.is_none() {
            match e.op {
                // what follows a failed profile or sketch belongs to it
                Op::Rect
                | Op::Circle
                | Op::Line
                | Op::Arc
                | Op::Shoulder
                | Op::Journal
                | Op::Taper
                | Op::Relief => {
                    if let Some(open) = self.open.as_mut() {
                        open.broken = true;
                    }
                }
                Op::OpenSketch => {
                    if self.open.is_none() {
                        let n = name_text.map(|n| self.path(&n)).unwrap_or_default();
                        self.open_broken(n, loc);
                    }
                }
                Op::PushPlane(_)
                | Op::CloseSketch
                | Op::Pad
                | Op::Pocket
                | Op::Revolve
                | Op::Groove
                | Op::PushOrigin
                | Op::MakePoint
                | Op::Through
                | Op::Linear
                | Op::Polar
                | Op::ToDepth
                | Op::PlaneAt
                | Op::MidPlane
                | Op::Expose
                | Op::Tbd
                | Op::Part
                | Op::Library
                | Op::Let
                | Op::Variant
                | Op::Brief
                | Op::Define
                | Op::Limit
                | Op::Require
                | Op::Connect
                | Op::Prefer
                | Op::Choose
                | Op::Realise
                | Op::Density
                | Op::FrameAt
                | Op::Import
                | Op::Adopt
                | Op::Instance
                | Op::Place
                | Op::InterfaceOf
                | Op::Mate
                | Op::Pressed
                | Op::Ground
                | Op::Bom
                | Op::Assembly
                | Op::Balloon
                | Op::BomTable
                | Op::Finish
                | Op::DatumMark
                | Op::Note
                | Op::OptionsTable
                | Op::Sheet
                | Op::Views
                | Op::SectionView
                | Op::Dimension
                | Op::Export
                | Op::Select(_)
                | Op::CentreOf
                | Op::Fillet
                | Op::Chamfer => {}
            }
        }
        self.push_outputs(&e.signature, outputs);
        self.last = Some(Last {
            word: e.name.clone(),
            signature: e.signature.clone(),
            line: loc.line,
        });
    }

    /// `variant :as <name>`: this text is that variant. A second name in
    /// one text is a design of alternatives read whole, not as the engine
    /// builds it (C0092).
    fn variant(&mut self, label: Option<String>, loc: Loc) {
        let name = label.unwrap_or_default();
        match &self.variant {
            None if !name.is_empty() => self.variant = Some(name),
            Some(first) if *first == name => {}
            None | Some(_) => {
                let first = self.variant.clone().unwrap_or_default();
                self.problem(
                    ProblemKind::Variants {
                        first,
                        second: name,
                    },
                    loc,
                );
            }
        }
    }

    /// A call of a definition: its body runs here. One that makes sketches or
    /// features is called `:as <name>`, and what it makes is `<name>.<inner>`.
    pub(crate) fn call(&mut self, def: &Rc<Definition>, loc: Loc, named: &[Named]) {
        self.validate_named(
            &def.name,
            (&def.signature.named, &[]),
            def.labelled,
            named,
            loc,
        );
        // each named value the caller wrote, standing where the body names
        // it; one missing or of the wrong type is refused above, and nothing
        // is made
        let given: Option<Vec<(String, Vec<Literal>)>> = def
            .signature
            .named
            .iter()
            .map(|p| given_literals(p, named).map(|ls| (p.label.clone(), ls)))
            .collect();
        let Some(given) = given else {
            self.push_outputs(&def.signature, None);
            return;
        };
        let body = if given.is_empty() {
            def.body.clone()
        } else {
            bound(&def.body, &given, &lists_of(&def.signature), loc)
        };
        let mut label = label_of(named).filter(|_| def.labelled);
        if def.labelled && label.is_none() {
            self.problem(
                ProblemKind::NameRequired {
                    word: def.name.clone(),
                },
                loc,
            );
        }
        // `:as <name>` also binds the result, so the name must be free.
        let mut bind = label.as_ref().map(|n| self.path(n));
        if let Some(path) = &bind
            && let Some(clash) = self.clash(path)
        {
            self.problem(clash, loc);
            bind = None;
            label = None;
        }
        if def.labelled && label.is_none() {
            // Expand under a placeholder so the words after the call are not
            // reported for what this one mistake left undone.
            // one per call expanded, bounded by the source's tokens: never saturates
            self.placeholders = self.placeholders.saturating_add(1);
            label = Some(format!("_{}", self.placeholders));
        }
        self.labelled |= def.labelled;
        let scoped = label.is_some();
        // a use named in the source is a node of the outline, holding what
        // its expansion makes; a placeholder's is not
        let used = bind.clone().map(|path| (path, self.board.mark()));
        if let Some(n) = label {
            self.scope.push(n);
        }
        // one level per definition expanding, bounded by the definitions: never saturates
        self.depth = self.depth.saturating_add(1);
        let raised = self.problems.len();
        self.run(&body);
        self.depth = self.depth.saturating_sub(1);
        // a library's body is in another file: what it raises is the call's
        if def.library.is_some() {
            for p in self.problems.iter_mut().skip(raised) {
                p.loc = loc;
            }
        }
        if scoped {
            self.scope.pop();
        }
        if let Some((path, mark)) = used
            && let Err(e) = self.board.expanded(path, def.name.clone(), &mark)
        {
            self.board_problem(e, loc);
        }
        if let (Some(path), [_]) = (bind, def.signature.outputs.as_slice())
            && let Some(top) = self.stack.last().cloned()
        {
            self.names.insert(path, top);
        }
        self.last = Some(Last {
            word: def.name.clone(),
            signature: def.signature.clone(),
            line: loc.line,
        });
    }

    pub(crate) fn annotate(&mut self, sc: &StackComment, loc: Loc) {
        if self.depth > 0 {
            return;
        }
        let verdict = match &self.last {
            Some(last) if last.line == loc.line => {
                if last.signature.matches_comment(&sc.inputs, &sc.outputs) {
                    None
                } else {
                    Some(ProblemKind::CommentMismatch {
                        word: last.word.clone(),
                        declared: crate::types::render_effect(
                            sc.inputs.iter().map(String::as_str),
                            sc.outputs.iter().map(String::as_str),
                        ),
                        actual: last.signature.render(),
                    })
                }
            }
            Some(_) | None => Some(ProblemKind::OrphanComment),
        };
        if let Some(kind) = verdict {
            self.problem(kind, loc);
        }
    }

    // ---- what the base words do ---------------------------------------------

    /// A size where the word needs a magnitude: greater than zero, or refused
    /// naming the word and the operand (C0058). The caller refuses the word,
    /// so nothing is drawn or made with it.
    pub(crate) fn positive(
        &mut self,
        word: &str,
        operand: &'static str,
        slot: &Slot,
        loc: Loc,
    ) -> bool {
        match slot.value.num() {
            Some(v) if v <= 0.0 => {
                self.problem(
                    ProblemKind::NotAMagnitude {
                        word: word.to_owned(),
                        operand,
                    },
                    loc,
                );
                false
            }
            Some(_) | None => true,
        }
    }

    /// The outputs of a base word, or `None` after a problem.
    pub(crate) fn effect(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        name: Option<(String, Loc)>,
        label: Option<String>,
        named: &[Named],
    ) -> Option<Vec<Value>> {
        match e.op {
            Op::PushPlane(plane) => self.push_plane(plane),
            Op::OpenSketch => self.open_sketch(e, args, loc, name, named),
            Op::CloseSketch => self.close_sketch(e, args, loc),
            Op::Rect => self.rect(e, args, loc),
            Op::Circle => self.circle(e, args, loc, label),
            Op::Line => self.line(e, args, loc, label),
            Op::Shoulder => self.turned(e, Turn::Shoulder, args, named, loc, label),
            Op::Journal => self.turned(e, Turn::Journal, args, named, loc, label),
            Op::Taper => self.turned(e, Turn::Taper, args, named, loc, label),
            Op::Relief => self.turned(e, Turn::Relief, args, named, loc, label),
            Op::Revolve => self.revolve(e, FeatureKind::Revolve, args, named, loc, label),
            Op::Groove => self.revolve(e, FeatureKind::Groove, args, named, loc, label),
            Op::Arc => self.arc(e, args, loc, label),
            Op::Pad => self.pad(e, args, loc, label),
            Op::Pocket => self.pocket(e, args, loc, label),
            Op::Linear => self.pattern(e, false, label, args, named, loc),
            Op::Polar => self.pattern(e, true, label, args, named, loc),
            Op::ToDepth => self.blind_depth(e, args, loc),
            Op::PushOrigin => self.push_origin(),
            Op::MakePoint => self.make_point(args),
            Op::Through => self.through(),
            Op::PlaneAt | Op::MidPlane => self.datum(e, DatumKind::Plane, args, label, loc),
            Op::Expose => self.expose(e, args, named, label, loc),
            Op::Tbd => self.tbd(e, name, named, label, loc),
            Op::Part => self.part(e, name, label, loc),
            Op::Library => {
                self.library(name, loc);
                Some(Vec::new())
            }
            // a named value is a library's line, read where the library is
            // brought in (T7.0): in a design it is refused
            Op::Let => {
                self.problem(
                    ProblemKind::Library {
                        file: String::new(),
                        why: "a `let` is written in a library file and read by every file that brings the library in: `library \"brief.cad\"`".to_owned(),
                    },
                    loc,
                );
                None
            }
            // a design's alternative (T7.3): the engine builds each variant as
            // its own text, so a text holds one; two are a design read whole
            Op::Variant => {
                self.variant(label, loc);
                Some(Vec::new())
            }
            // a design's brief, its statements read from the file it names (T8.10)
            Op::Brief => {
                self.brief(name, loc);
                Some(Vec::new())
            }
            // a drawn design's instances realising a path of its brief
            // (cad-core-058): resolved once the design is read whole
            Op::Realise => {
                self.realise(name, named, loc);
                Some(Vec::new())
            }
            // a brief's statement is a line of a brief file: in a design it is refused
            Op::Define | Op::Limit | Op::Require | Op::Connect | Op::Prefer | Op::Choose => {
                self.problem(
                    ProblemKind::Brief {
                        file: String::new(),
                        why: format!(
                            "`{}` is a statement of a brief, written in a brief file and brought in by `brief \"../../briefs/proa.cad\"`",
                            e.name
                        ),
                    },
                    loc,
                );
                None
            }
            Op::FrameAt => self.frame_at(args, named, label, loc),
            Op::Density => {
                if let [
                    Slot {
                        value: Value::Num(rho),
                        ..
                    },
                ] = args
                {
                    self.density = Some(*rho);
                }
                Some(Vec::new())
            }
            Op::Import => self.import(e, name, label, named_text(named, "hash"), loc),
            Op::Adopt => self.adopt(e, args, named, label, loc),
            Op::Instance => self.instance(e, args, label, loc),
            Op::Place => self.place(args, named, loc),
            Op::InterfaceOf => self.interface_of(e, args, name, loc),
            Op::Mate => self.mate(e, args, label, loc, false),
            Op::Pressed => self.mate(e, args, label, loc, true),
            Op::Ground => self.ground(args, loc),
            Op::Bom => self.bom(loc),
            Op::Assembly => self.assembly(e, loc),
            Op::Balloon => self.balloon(e, args, named, label, loc),
            Op::BomTable => self.bom_table(e, args, named, label, loc),
            Op::Finish | Op::DatumMark | Op::Note | Op::OptionsTable => {
                self.mark(e, args, named, label, loc)
            }
            Op::Sheet => self.sheet(e, named, label, loc),
            Op::Views => self.views(e, args, named, label, loc),
            Op::SectionView => self.section_view(e, args, named, label, loc),
            Op::Dimension => self.dimension(e, args, named, label, loc),
            Op::Export => self.export(args, named, loc),
            Op::Select(sel) => self.select(e, sel, args, named, loc),
            Op::CentreOf => self.centre_of(e, args, loc),
            Op::Fillet => self.local(e, FeatureKind::Fillet, label, args, loc),
            Op::Chamfer => self.local(e, FeatureKind::Chamfer, label, args, loc),
        }
    }

    /// Add a profile to the open sketch: its geometry and constraints. The
    /// first is the outline; each later one is a hole, strictly inside it and
    /// apart from the other holes (islands are an explicit gap, Law 8).
    /// Put a query on the board: `node` holds a value given as `?` at `at`.
    pub(crate) fn hold(&mut self, node: NodeId, missing: String, ty: Ty, at: Loc) -> bool {
        let query = Query {
            node: self.board.label(node).unwrap_or("?").to_owned(),
            missing,
            kind: ty.name(),
        };
        match self.board.record_fact(node, NodeFact::Pending(query)) {
            Ok(()) => {
                self.hole_locs.push((node, at));
                true
            }
            Err(err) => {
                self.board_problem(err, at);
                false
            }
        }
    }

    // ---- definitions --------------------------------------------------------

    /// `: name ( sig ) gloss "…" example "…" body ;` Returns the index after `;`.
    pub(crate) fn define(&mut self, toks: &[Token], i: usize) -> usize {
        let Some((first, rest)) = toks.get(i..).and_then(<[Token]>::split_first) else {
            return toks.len();
        };
        let start = first.loc;
        let Some((header, _)) = rest
            .iter()
            .position(|t| matches!(t.kind, TokenKind::DefEnd))
            .and_then(|rel| rest.split_at_checked(rel))
        else {
            self.problem(ProblemKind::UnterminatedDefinition, start);
            return toks.len();
        };
        self.define_from(header, start);
        // past the `:`, the header and the `;`
        after(i, header.len().saturating_add(2))
    }

    pub(crate) fn define_from(&mut self, header: &[Token], start: Loc) {
        let Some(Token {
            kind: TokenKind::Word(name),
            loc: name_loc,
        }) = header.first()
        else {
            self.problem(
                ProblemKind::IncompleteDefinition {
                    word: String::new(),
                    missing: Missing::Name,
                },
                start,
            );
            return;
        };
        let incomplete = |missing| ProblemKind::IncompleteDefinition {
            word: name.clone(),
            missing,
        };
        let Some(Token {
            kind: TokenKind::Stack(sc),
            loc: sig_loc,
        }) = header.get(1)
        else {
            self.problem(incomplete(Missing::Signature), *name_loc);
            return;
        };
        // `gloss "…"` and `example "…"`, each a keyword and its text, in that order
        let text = |at: usize, key: &str| match header.get(at..) {
            Some(
                [
                    Token {
                        kind: TokenKind::Word(w),
                        ..
                    },
                    Token {
                        kind: TokenKind::Text(t),
                        ..
                    },
                    ..,
                ],
            ) if w == key && !t.trim().is_empty() => Some(t.clone()),
            Some(_) | None => None,
        };
        let Some(gloss) = text(2, "gloss") else {
            self.problem(incomplete(Missing::Gloss), *name_loc);
            return;
        };
        let Some(example) = text(4, "example") else {
            self.problem(incomplete(Missing::Example), *name_loc);
            return;
        };
        let types = |items: &[String]| -> Result<Vec<Ty>, String> {
            items
                .iter()
                .map(|s| Ty::parse(s).ok_or_else(|| s.clone()))
                .collect()
        };
        // the inputs, then its named values: `:key type` each (REG-C2)
        let split = sc
            .inputs
            .iter()
            .position(|s| s.starts_with(':'))
            .unwrap_or(sc.inputs.len());
        let (positional, keyed) = sc.inputs.split_at(split);
        let Some(params) = named_params(keyed) else {
            self.problem(
                ProblemKind::BadStackComment(
                    "a definition's named values follow its inputs, each `:key type` with a type a literal is written in (length, diameter, angle, count) or a point2, its key written once"
                        .to_owned(),
                ),
                *sig_loc,
            );
            return;
        };
        let (Ok(inputs), Ok(outputs)) = (types(positional), types(&sc.outputs)) else {
            self.problem(
                ProblemKind::BadStackComment(
                    "a definition's signature names types: length, angle, diameter, point2, terminator, plane, sketch, solid"
                        .to_owned(),
                ),
                *sig_loc,
            );
            return;
        };
        if self.lex.get(name).is_some()
            || self.defs.contains_key(name)
            || self.names.contains_key(name)
        {
            self.problem(ProblemKind::ReservedName(name.clone()), *name_loc);
            return;
        }
        // a named value's key is a word of the body: never one with a meaning
        if let Some(taken) = params.iter().find(|p| {
            p.label == *name
                || self.lex.get(&p.label).is_some()
                || self.defs.contains_key(&p.label)
                || self.names.contains_key(&p.label)
        }) {
            self.problem(ProblemKind::ReservedName(taken.label.clone()), *sig_loc);
            return;
        }
        let mut kinds = inputs.clone();
        kinds.sort_by_key(|t| t.name());
        kinds.dedup();
        if kinds.len() > MAX_INPUT_KINDS {
            self.problem(
                ProblemKind::TooManyInputs {
                    word: name.clone(),
                    count: kinds.len(),
                },
                *sig_loc,
            );
            return;
        }
        let mut body = Vec::new();
        for t in header.iter().skip(6) {
            match &t.kind {
                TokenKind::Comment(_) => {}
                TokenKind::DefStart => self.problem(ProblemKind::NestedDefinition, t.loc),
                TokenKind::Choice(_) => self.problem(
                    ProblemKind::BadChoice(
                        "a choice point is written where it is used, not inside a definition"
                            .to_owned(),
                    ),
                    t.loc,
                ),
                TokenKind::Word(_)
                | TokenKind::Literal(_)
                | TokenKind::BareNumber
                | TokenKind::Named(_)
                | TokenKind::Text(_)
                | TokenKind::Stack(_)
                | TokenKind::DefEnd => body.push(t.clone()),
            }
        }
        // a named value written in the body stands for the caller's literal
        let words = body
            .iter()
            .filter(
                |t| matches!(&t.kind, TokenKind::Word(w) if !params.iter().any(|p| p.label == *w)),
            )
            .count();
        if words > LONG_DEFINITION {
            self.problem(
                ProblemKind::LongDefinition {
                    word: name.clone(),
                    words,
                },
                *name_loc,
            );
        }
        // the body runs on the inputs declared, their values unknown, so a
        // word with another set of inputs takes the one declared (`sketch`
        // on a face); what it reaches for below them is inferred
        let mut sub = Machine::new(self.lex, Mode::Infer, self.defs.clone());
        sub.stack = inputs
            .iter()
            .map(|ty| Slot {
                ty: *ty,
                value: Value::Unknown,
            })
            .collect();
        // its named values unknown, of their types (Law 12), where written
        let unknowns: Vec<(String, Vec<Literal>)> = params
            .iter()
            .map(|p| (p.label.clone(), unknown_literals(p.ty)))
            .collect();
        let lists: Vec<&str> = params
            .iter()
            .filter(|p| p.ty == Ty::Points)
            .map(|p| p.label.as_str())
            .collect();
        sub.run(&bound(&body, &unknowns, &lists, *sig_loc));
        sub.finish();
        let sub_failed = sub
            .problems
            .iter()
            .any(|p| p.kind.severity() == DiagnosticSeverity::Error);
        let got_in: Vec<Ty> = sub.inferred.iter().chain(&inputs).copied().collect();
        let got_out: Vec<Ty> = sub.stack.iter().map(|s| s.ty).collect();
        let labelled = sub.labelled;
        self.problems.append(&mut sub.problems);
        if sub_failed {
            return;
        }
        let inferred = Signature::of_types(&got_in, &got_out);
        let mut declared = Signature::of_types(&inputs, &outputs);
        if inferred != declared {
            self.problem(
                ProblemKind::SignatureMismatch {
                    word: name.clone(),
                    declared: declared.render(),
                    inferred: inferred.render(),
                },
                *sig_loc,
            );
            return;
        }
        declared.named = params;
        self.defined.push(name.clone());
        self.defs.insert(
            name.clone(),
            Rc::new(Definition {
                name: name.clone(),
                signature: declared,
                gloss,
                example,
                body,
                labelled,
                library: None,
            }),
        );
    }
}

/// The feature layer's words are ruled on before their operands are taken:
/// what they act on is the board's state at the cursor (a free profile, the
/// solid), not only what the stack holds.
fn ruled_before_operands(w: cad_board::api::board::Word) -> bool {
    use cad_board::api::board::Word;
    matches!(
        w,
        Word::Sketch | Word::Pad | Word::Pocket | Word::Fillet | Word::Chamfer | Word::Pattern
    )
}

/// What the checker says of a word the board refuses: the refusal a word of
/// the assembly and its drawing has always said, else the board's own why.
fn refusal(
    word: &str,
    w: cad_board::api::board::Word,
    why: cad_board::api::board::Why,
) -> ProblemKind {
    use cad_board::api::board::{Why, Word};
    let drawing = |text: &str| ProblemKind::AssemblyDrawing {
        word: word.to_owned(),
        why: text.to_owned(),
    };
    match (w, why) {
        (Word::Bom, Why::NoInstance) => ProblemKind::Bom(
            "a bill of materials lists an assembly's instances, and there is none before it"
                .to_owned(),
        ),
        (Word::Bom, Why::OneBom) => ProblemKind::Bom(
            "an assembly has one bill of materials, and it is written already".to_owned(),
        ),
        (Word::Assembly, Why::NoInstance) => {
            drawing("an assembly is drawn from its instances, and there is none before it")
        }
        (Word::BomTable, Why::NoBom) => drawing(
            "a table draws the bill of materials, and there is none before it: write `bom` first",
        ),
        (_, other) => ProblemKind::Illegal {
            word: word.to_owned(),
            why: other,
        },
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use cad_board::api::{
        board::{Facts, Why},
        kinds::Reaction,
        ledger::{Gap, Operation, Step, postcondition},
        select::LostReason,
        shape::{ElementName, FaceInfo, Origin, Shape, Surface, Topology},
    };

    fn lex() -> Lexicon {
        match Lexicon::base() {
            Ok(l) => l,
            Err(e) => panic!("{e:?}"),
        }
    }

    fn run(src: &str) -> Report {
        check(src, &lex())
    }

    fn kinds(r: &Report) -> Vec<ProblemKind> {
        r.problems.iter().map(|p| p.kind.clone()).collect()
    }

    /// The problems but the notes that a step is the kernel's to say: a
    /// through cut on a face the kernel has not framed yet is one (T5.0,
    /// gen-33: not judged inside its faces, so not predicted).
    fn decided(r: &Report) -> Vec<ProblemKind> {
        kinds(r)
            .into_iter()
            .filter(|k| !matches!(k, ProblemKind::Unpredicted { .. }))
            .collect()
    }

    fn has(src: &str, kind: ProblemKind) -> bool {
        kinds(&run(src)).contains(&kind)
    }

    fn at(r: &Report) -> Vec<(u32, u32)> {
        r.problems.iter().map(|p| (p.loc.line, p.loc.col)).collect()
    }

    fn named(word: &str, key: &str, why: NamedWhy) -> ProblemKind {
        ProblemKind::NamedValue {
            word: word.into(),
            key: key.into(),
            why,
        }
    }

    const OUTLINE: &str = "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\n";
    const BORE: &str = "xy sketch bore :at 10 mm 12 mm 10 mm at Ø10 mm circle end-sketch\n";
    /// A Ø10 circle on the outline's top reaching past its left edge.
    const OVERHANG: &str = "xy sketch bore :at 10 mm 3 mm 10 mm at Ø10 mm circle end-sketch\n";
    /// A 10 × 5 rectangle strictly inside the 40 × 20 outline.
    const CUT: &str = "xy sketch notch :at 10 mm 5 mm 5 mm at 10 mm 5 mm rect end-sketch\n";

    #[test]
    fn the_plate_checks_clean() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket :as hole\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid, Ty::Solid]);
        assert_eq!(r.unpredicted, 0);
        assert_eq!(r.board.names(), vec!["outline", "pad", "bore", "hole"]);
    }

    /// Red: bare numbers fail with their own spans, and do not cascade.
    #[test]
    fn bare_numbers_fail_with_spans_and_no_cascade() {
        let r = run("xy sketch s :at 0 mm\n  origin 40 20 rect\nend-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::BareNumber, ProblemKind::BareNumber]
        );
        assert_eq!(at(&r), vec![(2, 10), (2, 13)]);
    }

    /// Red: pocket before pad is illegal, with the board's Why, at the word.
    #[test]
    fn pocket_before_pad_is_illegal_with_the_boards_why() {
        let r = run(&format!("{OUTLINE}{BORE}bore through pocket\n"));
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::Illegal {
                word: "pocket".into(),
                why: Why::NoSolid
            }]
        );
        assert_eq!(at(&r), vec![(3, 14)]);
        assert!(r.has_errors());
    }

    /// The literal form from the prompt: `bore pocket` is illegal and, with no
    /// terminator, also underflows.
    #[test]
    fn bore_pocket_without_a_terminator_is_illegal_and_underflows() {
        let r = run(&format!("{OUTLINE}{BORE}bore pocket\n"));
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::Illegal {
                    word: "pocket".into(),
                    why: Why::NoSolid
                },
                ProblemKind::StackUnderflow {
                    word: "pocket".into(),
                    wants: 2,
                    has: 1
                },
            ]
        );
    }

    #[test]
    fn pad_with_no_sketch_is_illegal_for_want_of_a_profile() {
        assert!(has(
            "outline 10 mm pad\n",
            ProblemKind::Illegal {
                word: "pad".into(),
                why: Why::NoFreeProfile
            }
        ));
    }

    #[test]
    fn diagnostics_carry_line_column_code_and_severity() {
        let r = run("xy sketch s :at 0 mm origin 40 20 rect end-sketch\n");
        let bag = r.diagnostics("t.cad");
        assert_eq!(bag.diagnostics.len(), 2);
        let d = &bag.diagnostics[0];
        assert_eq!(d.code.as_deref(), Some("C0001"));
        assert_eq!(d.severity, DiagnosticSeverity::Error);
        let span = d
            .span
            .as_ref()
            .map(|s| (s.file.as_str(), s.start_line, s.start_col));
        assert_eq!(span, Some(("t.cad", 1, 29)));
    }

    // ---- ruling 4: the plane is a value -----------------------------------------

    #[test]
    fn xy_pushes_a_plane_and_sketch_takes_it() {
        assert_eq!(run("xy\n").stack, vec![Ty::Plane]);
        let r = run("xy sketch s :at 0 mm origin 40 mm 20 mm rect end-sketch\n");
        assert!(r.is_clean(), "{:?}", r.problems);
        assert!(r.stack.is_empty());
    }

    /// There is no pending plane: a sketch with no plane on the stack underflows.
    #[test]
    fn a_sketch_with_no_plane_underflows_and_does_not_cascade() {
        let r = run("sketch s :at 0 mm origin 40 mm 20 mm rect end-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::StackUnderflow {
                word: "sketch".into(),
                wants: 1,
                has: 0
            }]
        );
    }

    #[test]
    fn a_sketch_wants_a_plane_not_a_length() {
        let src = "10 mm sketch s\n";
        assert!(has(
            src,
            ProblemKind::TypeMismatch {
                word: "sketch".into(),
                expected: Ty::Plane,
                found: Ty::Length
            }
        ));
    }

    /// Hidden context was the failure: a plane left on the stack is just a value.
    #[test]
    fn a_plane_can_wait_on_the_stack_and_be_used_later() {
        let r = run("xy xy sketch s :at 0 mm origin 40 mm 20 mm rect end-sketch\n");
        // the second plane is used by `sketch`; the first waits below it, as a value
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Plane]);
    }

    #[test]
    fn the_old_comment_form_is_refused_for_sketch() {
        let r = run("xy sketch s :at 0 mm ( -- sketch )\norigin 40 mm 20 mm rect end-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::CommentMismatch {
                word: "sketch".into(),
                declared: "( -- sketch )".into(),
                actual: "( plane -- sketch )".into()
            }]
        );
        let ok =
            run("xy sketch s :at 0 mm ( plane -- sketch )\norigin 40 mm 20 mm rect end-sketch\n");
        assert!(ok.is_clean(), "{:?}", ok.problems);
    }

    // ---- named values ------------------------------------------------------------

    /// Operands are postfix and the word reads ahead (ruled 2026-10-19): a
    /// named value follows its word and belongs to it; nothing is carried on.
    #[test]
    fn named_values_follow_their_word_and_belong_to_it() {
        let ok = run("xy sketch s :at 0 mm origin 40 mm 20 mm rect end-sketch\n");
        assert!(ok.is_clean(), "{:?}", ok.problems);
        // `:at` written after `xy` is xy's, which takes none; sketch then lacks its own
        let before = run("xy :at 0 mm sketch s origin 40 mm 20 mm rect end-sketch\n");
        assert!(kinds(&before).contains(&named("xy", "at", NamedWhy::Unknown)));
        assert!(kinds(&before).contains(&named("sketch", "at", NamedWhy::Missing)));
        // the name comes first, then the named values
        let swapped = run("xy sketch :at 0 mm s origin 40 mm 20 mm rect end-sketch\n");
        assert!(kinds(&swapped).contains(&ProblemKind::NameMissing {
            word: "sketch".into()
        }));
    }

    #[test]
    fn named_values_are_checked() {
        assert!(has(
            "xy sketch s\n",
            named("sketch", "at", NamedWhy::Missing)
        ));
        assert!(has(
            "xy sketch s :at 0 deg\n",
            named(
                "sketch",
                "at",
                NamedWhy::Wrong {
                    expected: Ty::Length,
                    found: Ty::Angle
                }
            )
        ));
        assert_eq!(
            kinds(&run("origin :at 1 mm\n")),
            vec![named("origin", "at", NamedWhy::Unknown)]
        );
        assert!(has(
            "xy sketch s :at 0 mm :at 1 mm\n",
            named("sketch", "at", NamedWhy::Duplicate)
        ));
        assert!(has(
            "xy :at sketch s\n",
            named("xy", "at", NamedWhy::NoValue)
        ));
        assert!(has(":at 1 mm\n", named("", "at", NamedWhy::NoWord)));
    }

    // ---- ruling 3: features take `:as <name>` -----------------------------------------

    #[test]
    fn a_feature_is_labelled_by_its_word_unless_told_otherwise() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.board.names(), vec!["outline", "pad", "bore", "pocket"]);
        let named = run(&format!(
            "{OUTLINE}outline 10 mm pad :as base\n{BORE}bore through pocket :as hole\n"
        ));
        assert!(named.is_clean(), "{:?}", named.problems);
        assert_eq!(named.board.names(), vec!["outline", "base", "bore", "hole"]);
    }

    #[test]
    fn only_features_and_labelled_definitions_take_as() {
        assert!(has("rect :as x\n", named("rect", "as", NamedWhy::Unknown)));
        assert!(has(
            "origin :as x\n",
            named("origin", "as", NamedWhy::Unknown)
        ));
        assert!(has(
            &format!("{OUTLINE}outline 10 mm pad :as 5 mm\n"),
            named("pad", "as", NamedWhy::NoValue)
        ));
        assert!(has(
            &format!("{OUTLINE}outline 10 mm pad :as a :as b\n"),
            named("pad", "as", NamedWhy::Duplicate)
        ));
    }

    #[test]
    fn a_stack_comment_may_follow_an_as() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad :as base ( sketch length -- solid )\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
    }

    // ---- ruling 6: names inside definitions are scoped ----------------------------------

    const BLANK: &str = ": outline-40 ( -- sketch )\n  gloss \"the 40 x 20 outline-40 outline\" example \"outline-40 :as base\"\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\n";
    const SLAB: &str = ": slab ( -- solid )\n  gloss \"a 40 x 20 slab, 10 thick\" example \"slab :as base\"\n  outline-40 :as b 10 mm pad ;\n";

    #[test]
    fn a_definition_checks_and_is_usable() {
        let r = run(&format!("{BLANK}outline-40 :as base 10 mm pad\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid]);
        assert_eq!(r.board.names(), vec!["base.b", "pad"]);
    }

    /// Red: a definition that makes sketches or features needs `:as` at the call.
    #[test]
    fn calling_a_naming_definition_without_as_is_an_error_with_a_span() {
        let r = run(&format!("{BLANK}outline-40 10 mm pad\n"));
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::NameRequired {
                word: "outline-40".into()
            }]
        );
        assert_eq!(at(&r), vec![(4, 1)]);
        assert_eq!(r.board.names(), vec!["_1.b", "pad"]);
    }

    /// A definition that makes a sketch and pads it, called twice under two
    /// names: what it makes is `<name>.<inner>`, and the names do not collide.
    #[test]
    fn a_definition_called_twice_under_two_names_makes_two_scoped_trees() {
        let r = run(&format!("{BLANK}{SLAB}slab :as left\nslab :as right\n"));
        assert_eq!(
            r.board.names(),
            vec!["left.b.b", "left.pad", "right.b.b", "right.pad"]
        );
        assert_eq!(r.stack, vec![Ty::Solid, Ty::Solid]);
        // the second pad lands on the first solid, which the counts cannot predict
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::Unpredicted { word, .. }] if word == "pad"
        ));
        assert_eq!(r.unpredicted, 1);
    }

    // ---- named values of a definition (REG-C2, REG-C4; rule 11) -------------------------

    const PLATE: &str =
        "xy sketch o :at 0 mm\n  origin 60 mm 40 mm rect\nend-sketch\no 20 mm pad :as plate\n";
    const SPOT: &str = ": spot ( faces :centre point2 :dia diameter -- sketch )\n  gloss \"a circle Ø dia at centre on the face\" example \"plate top-of spot :centre 0 mm 0 mm :dia Ø6 mm :as s\"\n  sketch s :at 0 mm centre dia circle end-sketch s ;\n";
    const DRILL: &str = ": drill ( faces :centre point2 :dia diameter -- solid )\n  gloss \"a hole Ø dia through at centre\" example \"plate top-of drill :centre 0 mm 0 mm :dia Ø6 mm :as h\"\n  spot :centre centre :dia dia :as s through pocket :as hole ;\n";

    /// A definition's named values are its caller's, written after it as a
    /// base word's are, and stand in its body where their names are written:
    /// the circle drawn where `:centre` says, the size `:dia` says, passed on
    /// by name to a definition inside it.
    #[test]
    fn a_definitions_named_values_stand_where_its_body_names_them() {
        let r = run(&format!(
            "{SPOT}{DRILL}{PLATE}plate top-of drill :centre 10 mm 5 mm :dia Ø6 mm :as h\n"
        ));
        assert!(decided(&r).is_empty(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid, Ty::Solid]);
        assert_eq!(r.board.names(), vec!["o", "plate", "h.s.s", "h.hole"]);
        let sketch = r.board.find("h.s.s").unwrap();
        let circle = r.board.elements(sketch);
        assert!(
            matches!(
                circle.as_slice(),
                [e] if e.geom() == Some(cad_board::api::shape::ElementGeom::Circle { c: [10.0, 5.0], r: 3.0 })
            ),
            "{circle:?}"
        );
    }

    /// The signature shows them, as the source writes them.
    #[test]
    fn a_definitions_named_values_are_served_in_its_signature() {
        let r = run(&format!("{SPOT}{DRILL}"));
        let drill = r.definitions.iter().find(|v| v.name == "drill").unwrap();
        assert_eq!(
            drill.signature,
            "( faces :centre point2 :dia diameter -- solid )"
        );
    }

    /// Red: a named value missing, unknown, of the wrong type, or given twice.
    #[test]
    fn a_definitions_named_values_are_checked_at_the_call() {
        let call = |tail: &str| {
            run(&format!(
                "{SPOT}{DRILL}{PLATE}plate top-of drill {tail} :as h\n"
            ))
        };
        let named = |key: &str, why| ProblemKind::NamedValue {
            word: "drill".into(),
            key: key.into(),
            why,
        };
        assert_eq!(
            kinds(&call(":centre 10 mm 5 mm")),
            vec![named("dia", NamedWhy::Missing)]
        );
        assert_eq!(
            decided(&call(":centre 10 mm 5 mm :dia Ø6 mm :depth 4 mm")),
            vec![named("depth", NamedWhy::Unknown)]
        );
        assert_eq!(
            kinds(&call(":centre 10 mm 5 mm :dia 6 mm")),
            vec![named(
                "dia",
                NamedWhy::Wrong {
                    expected: Ty::Diameter,
                    found: Ty::Length
                }
            )]
        );
    }

    /// Red: a named value's name is a word of its own in the body, so it may
    /// not be a word the lexicon or the design already has; and named values
    /// are not inputs: three of them leave the inputs one kind.
    #[test]
    fn a_named_values_name_must_be_free_and_does_not_count_as_an_input() {
        let r = run(
            ": w ( faces :circle diameter -- sketch )\n  gloss \"a word\" example \"w\"\n  sketch s :at 0 mm origin circle circle end-sketch s ;\n",
        );
        assert_eq!(kinds(&r), vec![ProblemKind::ReservedName("circle".into())]);
        let bore = ": bore ( faces :centre point2 :dia diameter :depth length -- solid )\n  gloss \"a hole bored to a depth\" example \"plate top-of bore :centre 0 mm 0 mm :dia Ø6 mm :depth 4 mm :as b\"\n  spot :centre centre :dia dia :as s depth to-depth pocket :as hole ;\n";
        let r = run(&format!(
            "{SPOT}{bore}{PLATE}plate top-of bore :centre 0 mm 0 mm :dia Ø6 mm :depth 4 mm :as b\n"
        ));
        // the cut on a face waits on the kernel for its frame: not an error
        assert!(
            !r.problems.iter().any(Problem::is_error),
            "{:?}",
            r.problems
        );
    }

    // ---- a list of points (cad-core-005 ruling 1) -------------------------------------

    const SPOTS: &str = ": spots ( faces :centres [point2…] :dia diameter -- sketch )\n  gloss \"a circle Ø dia at each of the centres on the face\" example \"plate top-of spots :centres 0 mm 0 mm :dia Ø6 mm :as s\"\n  sketch s :at 0 mm centres dia circle end-sketch s ;\n";
    const DRILLS: &str = ": drills ( faces :centres [point2…] :dia diameter -- solid )\n  gloss \"holes Ø dia through at each of the centres\" example \"plate top-of drills :centres 0 mm 0 mm :dia Ø6 mm :as h\"\n  spots :centres centres :dia dia :as s through pocket :as hole ;\n";

    /// `:centres` takes one or more points: the word that takes a point in
    /// the body (`circle`) is said once per point, the circles labelled by
    /// their place in the one sketch, `s.1` … `s.n`; passed on by name, the
    /// list goes whole; and the signature shows the list as written.
    #[test]
    fn a_list_of_points_draws_the_word_once_per_point() {
        let r = run(&format!(
            "{SPOTS}{DRILLS}{PLATE}plate top-of drills :centres -20 mm 0 mm 0 mm 10 mm 20 mm 0 mm :dia Ø6 mm :as h\n"
        ));
        assert!(decided(&r).is_empty(), "{:?}", r.problems);
        assert_eq!(r.board.names(), vec!["o", "plate", "h.s.s", "h.hole"]);
        let sketch = r.board.find("h.s.s").unwrap();
        let centres: Vec<[f64; 2]> = r
            .board
            .elements(sketch)
            .iter()
            .filter_map(|e| {
                if let Some(cad_board::api::shape::ElementGeom::Circle { c, r: 3.0 }) = e.geom() {
                    Some(c)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(centres, [[-20.0, 0.0], [0.0, 10.0], [20.0, 0.0]]);
        let drills = r.definitions.iter().find(|v| v.name == "drills").unwrap();
        assert_eq!(
            drills.signature,
            "( faces :centres [point2…] :dia diameter -- solid )"
        );
        // one point is a list of one
        let one = run(&format!(
            "{SPOTS}{DRILLS}{PLATE}plate top-of drills :centres 5 mm 5 mm :dia Ø6 mm :as h\n"
        ));
        assert!(decided(&one).is_empty(), "{:?}", one.problems);
        assert_eq!(
            one.board.elements(one.board.find("h.s.s").unwrap()).len(),
            1
        );
    }

    /// Red: the list's rule: at least one point, each two lengths, no two the
    /// same.
    #[test]
    fn a_list_of_points_is_checked_at_the_call() {
        let call = |centres: &str| {
            run(&format!(
                "{SPOTS}{DRILLS}{PLATE}plate top-of drills :centres {centres} :dia Ø6 mm :as h\n"
            ))
        };
        let why = |r: &Report| -> Vec<String> {
            r.problems
                .iter()
                .filter_map(|p| {
                    if let ProblemKind::NamedValue {
                        why: NamedWhy::NotAPointList(w),
                        ..
                    } = &p.kind
                    {
                        Some(w.clone())
                    } else {
                        None
                    }
                })
                .collect()
        };
        assert_eq!(
            why(&call("10 mm 5 mm 20 mm")),
            ["an odd number of lengths is given"]
        );
        assert_eq!(
            why(&call("10 mm 5 mm 10 mm 5 mm")),
            ["two points are the same"]
        );
        assert_eq!(why(&call("10 mm 5 deg")), ["each coordinate is a length"]);
        assert!(decided(&call("10 mm 5 mm 20 mm 5 mm")).is_empty());
        // none given: the key has no value
        assert!(!call("").is_clean());
    }

    #[test]
    fn one_call_of_a_nested_definition_is_clean() {
        let r = run(&format!("{BLANK}{SLAB}slab :as left\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.board.names(), vec!["left.b.b", "left.pad"]);
    }

    #[test]
    fn a_definition_calling_a_naming_definition_must_say_as_too() {
        let r = run(&format!(
            "{BLANK}: bad ( -- solid )\n  gloss \"forgets the name\" example \"bad\"\n  outline-40 10 mm pad ;\n"
        ));
        assert!(kinds(&r).contains(&ProblemKind::NameRequired {
            word: "outline-40".into()
        }));
    }

    #[test]
    fn the_same_as_twice_collides_on_the_inner_name() {
        let r = run(&format!("{BLANK}outline-40 :as a\noutline-40 :as a\n"));
        assert_eq!(kinds(&r), vec![ProblemKind::NameTaken("a".into())]);
    }

    #[test]
    fn a_scoped_name_is_reachable_by_its_path() {
        let r = run(&format!("{BLANK}outline-40 :as a\na.b 10 mm pad\n"));
        // `outline-40` leaves a sketch; `a.b` is another reference to it
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.board.names(), vec!["a.b", "pad"]);
    }

    #[test]
    fn a_definition_that_makes_nothing_takes_no_as() {
        let src = ": points ( -- point2 )\n  gloss \"the origin\" example \"points\"\n  origin ;\npoints :as x\n";
        assert!(has(src, named("points", "as", NamedWhy::Unknown)));
        let plain = run(
            ": points ( -- point2 )\n  gloss \"the origin\" example \"points\"\n  origin ;\npoints\n",
        );
        assert!(plain.is_clean(), "{:?}", plain.problems);
        assert_eq!(plain.stack, vec![Ty::Point2]);
    }

    // ---- definitions ----------------------------------------------------------------

    /// Red (rule 11): a definition with no example is refused, and not defined.
    #[test]
    fn a_definition_without_an_example_is_refused() {
        let r = run(
            ": outline-40 ( -- sketch )\n  gloss \"the outline-40\"\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\noutline-40 :as x\n",
        );
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::IncompleteDefinition {
                    word: "outline-40".into(),
                    missing: Missing::Example
                },
                ProblemKind::UnknownWord("outline-40".into()),
            ]
        );
        assert_eq!(at(&r)[0], (1, 3));
    }

    #[test]
    fn a_definition_without_a_gloss_or_signature_is_refused() {
        let no_gloss = run(": w ( -- point2 )\n  example \"w\"\n  origin ;\n");
        assert_eq!(
            kinds(&no_gloss),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Gloss
            }]
        );
        // a comment is not a gloss: what the reader serves is written as one
        let commented = run(": w ( -- point2 )\n  \\ a word\n  \\ example: w\n  origin ;\n");
        assert_eq!(
            kinds(&commented),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Gloss
            }]
        );
        let no_sig = run(": w\n  gloss \"a word\" example \"w\"\n  origin ;\n");
        assert_eq!(
            kinds(&no_sig),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Signature
            }]
        );
        let empty_example = run(": w ( -- point2 )\n  gloss \"a word\" example \"\"\n  origin ;\n");
        assert_eq!(
            kinds(&empty_example),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Example
            }]
        );
    }

    /// Red: a signature claiming ( -- solid ) on a body yielding a sketch is refused.
    #[test]
    fn a_signature_that_disagrees_with_its_body_is_refused() {
        let r = run(
            ": outline-40 ( -- solid )\n  gloss \"the outline-40\" example \"outline-40 :as x\"\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\noutline-40 :as x\n",
        );
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::SignatureMismatch {
                    word: "outline-40".into(),
                    declared: "( -- solid )".into(),
                    inferred: "( -- sketch )".into()
                },
                ProblemKind::UnknownWord("outline-40".into()),
            ]
        );
        assert_eq!(at(&r)[0], (1, 14));
    }

    #[test]
    fn inputs_are_inferred_from_the_body() {
        let ok = run(
            ": thick ( sketch length -- solid )\n  gloss \"pad it\" example \"outline 5 mm thick :as slab\"\n  pad ;\n",
        );
        assert!(ok.is_clean(), "{:?}", ok.problems);
        let wrong = run(
            ": thick ( length -- solid )\n  gloss \"pad it\" example \"5 mm thick\"\n  pad ;\n",
        );
        assert!(matches!(
            kinds(&wrong).as_slice(),
            [ProblemKind::SignatureMismatch { .. }]
        ));
    }

    /// Rule 11 as amended: more than two *kinds* of input take named values.
    #[test]
    fn a_definition_with_three_kinds_of_input_is_refused() {
        let r = run(
            ": three ( length angle sketch -- )\n  gloss \"eats three kinds\" example \"three\"\n  rect ;\n",
        );
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::TooManyInputs {
                word: "three".into(),
                count: 3
            }]
        );
    }

    /// Like-unit groups stay positional: three lengths are one kind.
    #[test]
    fn a_like_unit_group_is_not_too_many_inputs() {
        let r = run(
            ": lens ( length length length -- )\n  gloss \"eats three lengths\" example \"lens\"\n  origin ;\n",
        );
        assert!(
            !kinds(&r)
                .iter()
                .any(|k| matches!(k, ProblemKind::TooManyInputs { .. }))
        );
        // two kinds, however many of each, are fine too
        let two = run(
            ": mix ( length length point2 -- )\n  gloss \"w h anchor\" example \"mix\"\n  origin ;\n",
        );
        assert!(
            !kinds(&two)
                .iter()
                .any(|k| matches!(k, ProblemKind::TooManyInputs { .. }))
        );
    }

    #[test]
    fn a_definition_names_types_not_labels() {
        let r = run(": w ( -- thing )\n  gloss \"a word\" example \"w\"\n  origin ;\n");
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::BadStackComment(_)]
        ));
        let plane = run(": p ( -- plane )\n  gloss \"the plane\" example \"p\"\n  xy ;\np\n");
        assert!(plane.is_clean(), "{:?}", plane.problems);
        assert_eq!(plane.stack, vec![Ty::Plane]);
    }

    /// Rule 11: a word of more than about seven words is factored; a warning, and still defined.
    #[test]
    fn a_long_definition_is_a_warning() {
        let r = run(
            ": eight ( -- point2 point2 point2 point2 point2 point2 point2 point2 )\n  gloss \"eight origins\" example \"eight\"\n  origin origin origin origin origin origin origin origin ;\neight\n",
        );
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::LongDefinition {
                word: "eight".into(),
                words: 8
            }]
        );
        assert_eq!(r.problems[0].kind.code(), "W0003");
        assert!(!r.has_errors());
        assert!(!r.is_clean());
        assert_eq!(r.stack.len(), 8);
    }

    #[test]
    fn definitions_cannot_nest_or_dangle() {
        let nested = run(": a ( -- point2 )\n  gloss \"g\" example \"a\"\n  : b origin ; ;\n");
        assert!(!nested.problems.is_empty());
        assert_eq!(kinds(&run(";\n")), vec![ProblemKind::StrayDefinitionEnd]);
        assert_eq!(
            kinds(&run(": a ( -- point2 )\n origin\n")),
            vec![ProblemKind::UnterminatedDefinition]
        );
    }

    #[test]
    fn a_definition_cannot_take_a_word_or_name_already_used() {
        let r = run(": pad ( -- point2 )\n  gloss \"g\" example \"pad\"\n  origin ;\n");
        assert_eq!(kinds(&r), vec![ProblemKind::ReservedName("pad".into())]);
    }

    // ---- stack comments ---------------------------------------------------------------

    #[test]
    fn a_misdescribed_stack_comment_is_refused() {
        let r = run(&format!("{OUTLINE}outline 10 mm pad ( sketch -- solid )\n"));
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::CommentMismatch {
                word: "pad".into(),
                declared: "( sketch -- solid )".into(),
                actual: "( sketch length -- solid )".into()
            }]
        );
    }

    #[test]
    fn a_stack_comment_on_a_line_of_its_own_annotates_nothing() {
        let r = run("origin\n( -- point2 )\n");
        assert_eq!(kinds(&r), vec![ProblemKind::OrphanComment]);
    }

    // ---- types, names, contexts ----------------------------------------------------------

    #[test]
    fn a_wrong_type_is_reported() {
        assert!(has(
            "10 mm 10 mm pad\n",
            ProblemKind::TypeMismatch {
                word: "pad".into(),
                expected: Ty::Sketch,
                found: Ty::Length
            }
        ));
    }

    #[test]
    fn a_circle_takes_a_diameter_not_a_length() {
        let r = run("xy sketch s :at 0 mm 1 mm 2 mm at 3 mm circle end-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::TypeMismatch {
                word: "circle".into(),
                expected: Ty::Diameter,
                found: Ty::Length
            }]
        );
    }

    #[test]
    fn geometry_needs_an_open_sketch() {
        assert_eq!(
            kinds(&run("origin 40 mm 20 mm rect\n")),
            vec![ProblemKind::NoOpenSketch {
                word: "rect".into()
            }]
        );
    }

    #[test]
    fn a_sketch_needs_a_name() {
        assert_eq!(
            kinds(&run("xy sketch :at 0 mm\n")),
            vec![ProblemKind::NameMissing {
                word: "sketch".into()
            }]
        );
        assert_eq!(
            kinds(&run("xy sketch pad :at 0 mm end-sketch\n")),
            vec![ProblemKind::ReservedName("pad".into())]
        );
    }

    #[test]
    fn open_sketches_are_reported() {
        assert_eq!(
            kinds(&run("xy sketch s :at 0 mm origin 40 mm 20 mm rect\n")),
            vec![ProblemKind::UnclosedSketch("s".into())]
        );
        assert!(has(
            "xy sketch s :at 0 mm xy sketch t :at 0 mm\n",
            ProblemKind::SketchOpen("s".into())
        ));
    }

    #[test]
    fn an_empty_sketch_is_reported() {
        assert_eq!(
            kinds(&run("xy sketch s :at 0 mm end-sketch\n")),
            vec![ProblemKind::EmptySketch("s".into())]
        );
    }

    // ---- multi-profile sketches (ruling 7) ---------------------------------------------------

    const TWO_HOLES: &str = "xy sketch slab :at 0 mm\n  origin 40 mm 20 mm rect\n  12 mm 10 mm at Ø6 mm circle\n  28 mm 10 mm at Ø6 mm circle\nend-sketch\n";

    fn facts_of(r: &Report, name: &str) -> Option<Facts> {
        let id = r.board.find(name)?;
        let at = r.board.cursor_after(name)?;
        match r.board.feature_state(id, at)? {
            FeatureState::Built(f) => Some(*f),
            FeatureState::Declared
            | FeatureState::Unpredicted(_)
            | FeatureState::Failed(_)
            | FeatureState::Suppressed => None,
        }
    }

    fn counts(v: u32, e: u32, f: u32, l: u32, s: u32, g: u32) -> Option<Facts> {
        Some(Facts {
            solids: s,
            euler: cad_board::api::ledger::Euler {
                vertices: v,
                edges: e,
                faces: f,
                loops: l,
                shells: s,
                genus: g,
            },
        })
    }

    /// A rectangle and two circles in one sketch pad to one solid with two
    /// through holes: the box (8,12,6,6,1,0) plus two cuts of (2,3,1,3,0,1).
    #[test]
    fn a_rectangle_and_two_circles_pad_to_one_solid_with_two_holes() {
        let r = run(&format!("{TWO_HOLES}slab 10 mm pad :as body\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid]);
        assert_eq!(facts_of(&r, "body"), counts(12, 18, 8, 12, 1, 2));
    }

    #[test]
    fn a_circle_with_a_circle_inside_is_a_tube() {
        let r = run(
            "xy sketch ring :at 0 mm\n  origin Ø20 mm circle\n  3 mm 3 mm at Ø4 mm circle\nend-sketch\nring 5 mm pad :as tube\n",
        );
        // the inner circle is not centred on the outer, so it needs a point of its own
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(facts_of(&r, "tube"), counts(4, 6, 4, 6, 1, 1));
    }

    /// The T1-exit first draft: a bolt circle that crosses the bore.
    const FIRST_DRAFT: &str = "xy sketch block :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nblock 60 mm pad\nxy sketch bore :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\n  78 mm 40 mm at Ø8 mm circle\nend-sketch\nbore through pocket\n";

    #[test]
    fn a_sketch_that_errors_is_still_named_with_its_first_problems_code() {
        let r = run(FIRST_DRAFT);
        assert!(r.has_errors());
        // not on the board, but not lost either
        assert!(r.board.find("bore").is_none());
        let first = r
            .problems
            .iter()
            .find(|p| p.is_error() && p.loc.line == 7)
            .expect("the bolt circle is refused");
        assert_eq!(
            r.errored,
            vec![ErroredSketch {
                name: "bore".into(),
                code: first.kind.code(),
                loc: r.errored[0].loc,
            }]
        );
        assert_eq!(r.errored[0].code, "C0038");
        assert_eq!(r.errored[0].loc.line, 5);
    }

    #[test]
    fn a_clean_source_has_no_errored_sketch() {
        let r = run(BLANK);
        assert!(r.errored.is_empty(), "{:?}", r.errored);
    }

    #[test]
    fn an_unclosed_sketch_is_errored_too() {
        let r = run("xy sketch a :at 0 mm\n  origin 10 mm 10 mm rect\n");
        assert_eq!(r.errored.len(), 1, "{:?}", r.problems);
        assert_eq!(r.errored[0].name, "a");
    }

    #[test]
    fn a_rectangle_hole_in_a_rectangle_is_a_frame() {
        let r = run(
            "xy sketch frame :at 0 mm\n  origin 40 mm 20 mm rect\n  5 mm 5 mm at 10 mm 5 mm rect\nend-sketch\nframe 4 mm pad :as f\n",
        );
        assert!(r.is_clean(), "{:?}", r.problems);
        // outer box plus one 4-sided through hole: (2n,3n,n,n+2,0,1) with n = 4
        assert_eq!(facts_of(&r, "f"), counts(16, 24, 10, 12, 1, 1));
    }

    /// Red: a profile that touches the outline, or crosses it, is neither a hole nor apart.
    #[test]
    fn a_profile_touching_or_crossing_the_outline_is_refused() {
        let crossing = run(
            "xy sketch s :at 0 mm origin 40 mm 20 mm rect 38 mm 10 mm at Ø6 mm circle end-sketch\n",
        );
        assert_eq!(kinds(&crossing), vec![ProblemKind::ProfilesOverlap]);
        let touching = run(
            "xy sketch s :at 0 mm origin 40 mm 20 mm rect 3 mm 10 mm at Ø6 mm circle end-sketch\n",
        );
        assert_eq!(kinds(&touching), vec![ProblemKind::ProfilesOverlap]);
    }

    #[test]
    fn two_holes_that_touch_or_overlap_are_refused() {
        let overlap = run(
            "xy sketch s :at 0 mm origin 40 mm 20 mm rect 12 mm 10 mm at Ø6 mm circle 15 mm 10 mm at Ø6 mm circle end-sketch\n",
        );
        assert_eq!(kinds(&overlap), vec![ProblemKind::ProfilesOverlap]);
        let tangent = run(
            "xy sketch s :at 0 mm origin 40 mm 20 mm rect 12 mm 10 mm at Ø6 mm circle 18 mm 10 mm at Ø6 mm circle end-sketch\n",
        );
        assert_eq!(kinds(&tangent), vec![ProblemKind::ProfilesOverlap]);
    }

    /// A refused profile leaves the sketch quiet, not empty or unclosed.
    #[test]
    fn a_refused_profile_does_not_cascade() {
        let r = run(
            "xy sketch s :at 0 mm origin 40 mm 20 mm rect 38 mm 10 mm at Ø6 mm circle end-sketch\ns 10 mm pad\n",
        );
        assert_eq!(kinds(&r), vec![ProblemKind::ProfilesOverlap]);
    }

    /// A profile that surrounds one already drawn is refused: outer first.
    #[test]
    fn an_outline_drawn_after_what_it_surrounds_is_refused() {
        let r = run(
            "xy sketch s :at 0 mm 20 mm 10 mm at Ø6 mm circle origin 40 mm 20 mm rect end-sketch\n",
        );
        assert_eq!(kinds(&r), vec![ProblemKind::ProfilesOverlap]);
    }

    /// Profiles that lie apart are separate outlines; a pad of them is more than one solid.
    #[test]
    fn two_outlines_in_one_sketch_are_accepted_and_a_pad_of_them_is_a_gap() {
        let r = run(
            "xy sketch s :at 0 mm origin 10 mm 10 mm rect 20 mm 0 mm at 10 mm 10 mm rect end-sketch\ns 10 mm pad\n",
        );
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::Unpredicted { word, gap: Gap::ManyProfiles, .. }] if word == "pad"
        ));
    }

    /// k disjoint circles cut by one pocket: k through holes, k × (2,3,1,3,0,1).
    #[test]
    fn disjoint_circles_in_one_pocket_compose_k_holes() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch holes :at 10 mm\n  10 mm 10 mm at Ø4 mm circle\n  20 mm 10 mm at Ø4 mm circle\n  30 mm 10 mm at Ø4 mm circle\nend-sketch\nholes through pocket :as holed\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        // box (8,12,6,6,1,0) plus three cuts
        assert_eq!(facts_of(&r, "holed"), counts(14, 21, 9, 15, 1, 3));
    }

    /// A pocket through the solid by a ring would cut its core free: refused at
    /// check (ruled 2026-10-20 on cad-ref-002), never left to the kernel.
    #[test]
    fn a_through_pocket_by_a_ring_would_split_the_solid() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch ring :at 10 mm\n  5 mm 5 mm at 30 mm 10 mm rect\n  15 mm 10 mm at Ø4 mm circle\nend-sketch\nring through pocket\n"
        ));
        assert_eq!(
            kinds(&r),
            [ProblemKind::WouldSplitSolid {
                word: "pocket".into(),
                sketch: "ring".into()
            }]
        );
        assert_eq!(r.problems[0].kind.code(), "C0045");
    }

    /// A blind ring is a groove: the outline's blind cut, and the island its
    /// hole leaves standing; a separate profile beside it composes as before.
    #[test]
    fn a_blind_ring_is_predicted_and_composes_group_by_group() {
        let ring = "  5 mm 5 mm at 30 mm 10 mm rect\n  15 mm 10 mm at Ø4 mm circle\n";
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch ring :at 10 mm\n{ring}end-sketch\nring 5 mm to-depth pocket :as groove\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        // the box, a blind rectangle (8,12,5,6,0,0), an island of a circle (2,3,2,3,0,0)
        assert_eq!(facts_of(&r, "groove"), counts(18, 27, 13, 15, 1, 0));
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch mixed :at 10 mm\n{ring}  38 mm 10 mm at Ø2 mm circle\nend-sketch\nmixed 5 mm to-depth pocket :as groove\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(facts_of(&r, "groove"), counts(20, 30, 15, 18, 1, 0));
    }

    /// A cut that meets an earlier one is the kernel's to say, and the problem
    /// names the cut it crosses: never a prediction the kernel then contradicts.
    #[test]
    fn a_cut_across_an_earlier_one_is_a_gap_naming_it() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch a :at 10 mm\n  12 mm 10 mm at Ø10 mm circle\nend-sketch\na through pocket :as first\nxy sketch b :at 10 mm\n  20 mm 10 mm at Ø10 mm circle\nend-sketch\nb through pocket :as second\n"
        ));
        assert_eq!(
            kinds(&r),
            [ProblemKind::Unpredicted {
                word: "pocket".into(),
                gap: Gap::NeedsRehearsal(Reaction::BooleanWithBase),
                crossing: Some("first".into()),
            }]
        );
        // apart, both are predicted
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch a :at 10 mm\n  8 mm 10 mm at Ø10 mm circle\nend-sketch\na through pocket :as first\nxy sketch b :at 10 mm\n  30 mm 10 mm at Ø10 mm circle\nend-sketch\nb through pocket :as second\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        let pattern = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch a :at 10 mm\n  20 mm 10 mm at Ø10 mm circle\nend-sketch\na through pocket :as bore\nxy sketch b :at 10 mm\n  6 mm 10 mm at Ø4 mm circle\nend-sketch\nb through pocket :as hole\nhole linear :count 2 off :spacing 8 mm :along x :as row\n"
        ));
        assert!(
            matches!(pattern.problems.last().map(|p| &p.kind), Some(ProblemKind::Unpredicted { word, crossing: Some(c), .. }) if word == "linear" && c == "bore"),
            "{:?}",
            pattern.problems
        );
    }

    /// A depth short of the pad's thickness, on a profile inside its outline, is a blind
    /// pocket: (2,3,2,3,0,0) on the box. A depth that reaches the far face is through.
    #[test]
    fn to_depth_is_blind_short_of_the_far_face_and_through_at_it() {
        let src = |d: &str| {
            format!(
                "{OUTLINE}outline 10 mm pad\nxy sketch b :at 10 mm 12 mm 10 mm at Ø10 mm circle end-sketch\nb {d} to-depth pocket :as holed\n"
            )
        };
        let blind = run(&src("4 mm"));
        assert!(blind.is_clean(), "{:?}", blind.problems);
        assert_eq!(facts_of(&blind, "holed"), counts(10, 15, 8, 9, 1, 0));
        for d in ["10 mm", "12 mm"] {
            let through = run(&src(d));
            assert!(through.is_clean(), "{:?}", through.problems);
            assert_eq!(
                facts_of(&through, "holed"),
                counts(10, 15, 7, 9, 1, 1),
                "{d}"
            );
        }
    }

    /// A profile that may reach the edge of the face is not a count the board derives.
    #[test]
    fn a_blind_slot_reaching_the_edge_is_the_kernels_to_say() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch s :at 10 mm -5 mm 5 mm at 50 mm 4 mm rect end-sketch\ns 4 mm to-depth pocket\n"
        ));
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::Unpredicted {
                gap: Gap::NeedsRehearsal(_),
                ..
            }]
        ));
    }

    #[test]
    fn a_depth_must_be_greater_than_zero() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy sketch b :at 10 mm 12 mm 10 mm at Ø10 mm circle end-sketch\nb 0 mm to-depth pocket\n"
        ));
        assert!(
            kinds(&r)
                .iter()
                .any(|k| matches!(k, ProblemKind::NotAMagnitude { word, operand: "depth" } if word == "to-depth")),
            "{:?}",
            kinds(&r)
        );
    }

    const BOLTED: &str = "xy sketch outline :at 0 mm origin 120 mm 80 mm rect end-sketch\noutline 60 mm pad\nxy sketch bolt :at 60 mm 20 mm 15 mm at Ø8 mm circle end-sketch\nbolt through pocket :as hole1\n";

    /// One hole in a row of 3 off: two more through cuts, (2,3,1,3,0,1) each, on the pocket's facts.
    #[test]
    fn a_linear_pattern_adds_the_source_delta_for_each_copy() {
        let r = run(&format!(
            "{BOLTED}hole1 linear :count 3 off :spacing 30 mm :along x :as row\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        // the box and one hole (10,15,7,9,1,1); two more
        assert_eq!(facts_of(&r, "row"), counts(14, 21, 9, 15, 1, 3));
    }

    /// A pattern of a pattern: the second repeats everything the first made.
    #[test]
    fn a_pattern_of_a_pattern_multiplies() {
        let r = run(&format!(
            "{BOLTED}hole1 linear :count 2 off :spacing 80 mm :along x :as row\nrow linear :count 2 off :spacing 50 mm :along y :as grid\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(facts_of(&r, "grid"), counts(16, 24, 10, 18, 1, 4));
    }

    #[test]
    fn a_pattern_needs_its_count_spacing_and_direction() {
        let r = run(&format!("{BOLTED}hole1 linear :count 2 off :as row\n"));
        let named = |key: &str| ProblemKind::NamedValue {
            word: "linear".into(),
            key: key.into(),
            why: NamedWhy::Missing,
        };
        assert!(kinds(&r).contains(&named("spacing")), "{:?}", kinds(&r));
        assert!(kinds(&r).contains(&named("along")), "{:?}", kinds(&r));
    }

    #[test]
    fn a_count_is_a_whole_number_of_at_least_one() {
        for count in ["0 off", "2.5 off"] {
            let r = run(&format!(
                "{BOLTED}hole1 linear :count {count} :spacing 30 mm :along x :as row\n"
            ));
            assert_eq!(
                kinds(&r),
                vec![ProblemKind::NotACount {
                    word: "linear".into()
                }],
                "{count}"
            );
        }
    }

    #[test]
    fn a_direction_is_an_axis_the_word_takes() {
        let r = run(&format!(
            "{BOLTED}hole1 linear :count 2 off :spacing 30 mm :along up :as row\n"
        ));
        assert!(
            kinds(&r).iter().any(|k| matches!(
                k,
                ProblemKind::NamedValue { why: NamedWhy::NotAnAxis(w), .. } if w == "up"
            )),
            "{:?}",
            kinds(&r)
        );
        let z = run(&format!(
            "{BOLTED}hole1 linear :count 2 off :spacing 30 mm :along z :as row\n"
        ));
        assert!(z.has_errors(), "a row does not run along z");
    }

    /// Copies that would leave the face they enter are not a count the board derives.
    #[test]
    fn copies_that_leave_the_face_are_a_gap() {
        let r = run(&format!(
            "{BOLTED}hole1 linear :count 3 off :spacing 60 mm :along x :as row\n"
        ));
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::Unpredicted {
                gap: Gap::NeedsRehearsal(_),
                ..
            }]
        ));
    }

    #[test]
    fn names_are_unique() {
        let r = run(&format!("{OUTLINE}{OUTLINE}"));
        assert_eq!(kinds(&r), vec![ProblemKind::NameTaken("outline".into())]);
    }

    #[test]
    fn dimensions_must_be_positive() {
        let r = run("xy sketch s :at 0 mm origin 0 mm 20 mm rect end-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::NotAMagnitude {
                word: "rect".into(),
                operand: "width"
            }]
        );
    }

    #[test]
    fn an_unknown_word_is_reported_at_its_span() {
        let r = run("origin bevel\n");
        assert_eq!(kinds(&r), vec![ProblemKind::UnknownWord("bevel".into())]);
        assert_eq!(at(&r), vec![(1, 8)]);
    }

    // ---- ruling 9: units, spaced or attached ----------------------------------------------

    #[test]
    fn attached_and_spaced_units_check_identically() {
        let spaced = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket :as hole\n"
        ));
        let attached = run(
            "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\noutline 10mm pad\nxy sketch bore :at 10 mm 12 mm 10 mm at Ø10mm circle end-sketch\nbore through pocket :as hole\n",
        );
        assert!(attached.is_clean(), "{:?}", attached.problems);
        assert_eq!(
            format!("{:?}", spaced.board),
            format!("{:?}", attached.board)
        );
        assert_eq!(spaced.stack, attached.stack);
    }

    #[test]
    fn a_diameter_is_typed_the_same_attached() {
        let r = run("xy sketch s :at 0 mm 1 mm 2 mm at Ø3mm circle end-sketch\n");
        assert!(r.is_clean(), "{:?}", r.problems);
    }

    /// Red: bare numbers remain errors beside the attached form.
    #[test]
    fn a_bare_number_is_still_an_error() {
        let r = run("xy sketch s :at 0mm origin 40mm 20 rect end-sketch\n");
        assert_eq!(kinds(&r), vec![ProblemKind::BareNumber]);
    }

    /// Red: `10 in` is not a unit, spaced or attached.
    #[test]
    fn an_unknown_unit_is_an_error() {
        assert!(has("10 in\n", ProblemKind::BareNumber));
        assert!(has("10 in\n", ProblemKind::UnknownWord("in".into())));
        assert!(matches!(
            kinds(&run("10in\n")).as_slice(),
            [ProblemKind::BadUnit(_)]
        ));
    }

    // ---- the board decides ----------------------------------------------------------------

    /// A sketch already consumed by a pad is not free, though the board
    /// finds another to make `pad` legal.
    #[test]
    fn a_consumed_sketch_cannot_be_padded_again() {
        let r = run(&format!(
            "{OUTLINE}{BORE}outline 10 mm pad\noutline 5 mm pad\n"
        ));
        assert!(kinds(&r).contains(&ProblemKind::SketchNotFree {
            state: Some(SketchState::Consumed)
        }));
    }

    #[test]
    fn a_still_open_sketch_cannot_be_padded() {
        let r = run(&format!(
            "{OUTLINE}xy sketch t :at 5 mm origin 10 mm 10 mm rect t 5 mm pad\n"
        ));
        assert!(kinds(&r).contains(&ProblemKind::SketchStillOpen));
    }

    /// Law 8: a pad onto an existing solid that reaches past the face it
    /// stands on cannot be predicted from the counts. It is reported and
    /// counted, never silent.
    #[test]
    fn a_second_pad_is_unpredicted_and_counted() {
        let r = run(&format!(
            "{OUTLINE}{OVERHANG}outline 10 mm pad\nbore 5 mm pad :as second\n"
        ));
        assert_eq!(r.unpredicted, 1);
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::Unpredicted { word, .. }] if word == "pad"
        ));
        assert!(!r.has_errors());
    }

    /// REG-A4 (register v0.2, T5.0): a pad standing on the top of the pad
    /// before it, its one outline strictly inside the top and apart from
    /// every cut before it, is the blind cut of its profile turned out:
    /// a Ø10 boss on the 40 × 20 × 10 plate adds (2,3,2,3,0,0).
    #[test]
    fn a_boss_strictly_inside_the_top_is_predicted() {
        let r = run(&format!(
            "{OUTLINE}{BORE}outline 10 mm pad\nbore 5 mm pad :as second\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        let second = r.board.find("second").unwrap();
        let facts = r.board.postcondition(second).unwrap();
        assert_eq!(
            (
                facts.euler.vertices,
                facts.euler.edges,
                facts.euler.faces,
                facts.euler.loops
            ),
            (10, 15, 8, 9)
        );
    }

    /// cad-asm-007 ruling 7 (was ruling 8): a word that acts on the solid of a
    /// base the rules cannot decide is legal and waits for the kernel with it:
    /// unpredicted, counted and reported, never refused and never `NoSolid`.
    #[test]
    fn a_pocket_after_an_unpredicted_pad_waits_with_it() {
        let gap = Gap::NeedsRehearsal(Reaction::BooleanWithBase);
        let r = run(&format!(
            "{OUTLINE}{OVERHANG}{CUT}outline 10 mm pad\nbore 5 mm pad :as second\nnotch through pocket\n"
        ));
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::Unpredicted {
                    word: "pad".into(),
                    gap,
                    crossing: None,
                },
                ProblemKind::Unpredicted {
                    word: "pocket".into(),
                    gap,
                    crossing: None,
                },
            ]
        );
        assert_eq!(at(&r), vec![(5, 11), (6, 15)]);
        assert!(!r.has_errors());
        assert_eq!(r.unpredicted, 2);
    }

    #[test]
    fn the_board_is_built_in_history_order() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket\n"
        ));
        assert_eq!(r.board.names(), vec!["outline", "pad", "bore", "pocket"]);
    }

    #[test]
    fn a_polygon_through_pocket_is_predicted() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{CUT}notch through pocket\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.unpredicted, 0);
    }

    /// A rectangle that reaches the edge of the outline notches the plate: no
    /// hole through it, so not the through entry; the kernel says what it is.
    #[test]
    fn a_through_pocket_that_reaches_the_edge_is_the_kernels_to_say() {
        for notch in [
            "xy sketch notch :at 10 mm origin 10 mm 5 mm rect end-sketch\n",
            "xy sketch notch :at 10 mm 35 mm 15 mm at 10 mm 10 mm rect end-sketch\n",
        ] {
            let r = run(&format!(
                "{OUTLINE}outline 10 mm pad\n{notch}notch through pocket\n"
            ));
            assert_eq!(r.unpredicted, 1, "{notch}: {:?}", r.problems);
            assert!(
                r.problems.iter().all(|p| !p.is_error()),
                "{notch}: {:?}",
                r.problems
            );
        }
    }

    #[test]
    fn facts_are_the_boards_prediction() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket :as hole\n"
        ));
        let facts = |name: &str| {
            let id = r.board.find(name)?;
            let at = r.board.cursor_after(name)?;
            match r.board.feature_state(id, at)? {
                FeatureState::Built(f) => Some(*f),
                FeatureState::Declared
                | FeatureState::Unpredicted(_)
                | FeatureState::Failed(_)
                | FeatureState::Suppressed => None,
            }
        };
        let want = |e| {
            Some(Facts {
                solids: 1,
                euler: e,
            })
        };
        assert_eq!(facts("pad"), want(cad_board::api::fixtures::PAD_EULER));
        assert_eq!(facts("hole"), want(cad_board::api::fixtures::HOLE_EULER));
    }
    // ---- surface rulings of 2026-10-19 (cad-vocab-001-R2) ---------------------------------------

    /// Ruling 2: labels are unique. A second default label is `NameRequired`.
    #[test]
    fn a_second_default_label_needs_a_name() {
        let r = run(&format!(
            "{OUTLINE}{BORE}outline 10 mm pad\nbore 5 mm pad\n"
        ));
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::NameRequired { word: "pad".into() }]
        );
        assert_eq!(at(&r), vec![(4, 11)]);
        assert_eq!(r.board.names(), vec!["outline", "bore", "pad"]);
        assert_eq!(r.unpredicted, 0);
    }

    /// An explicit name that is taken is `NameTaken`, never a silent number.
    #[test]
    fn an_explicit_label_that_is_taken_is_refused() {
        let r = run(&format!("{OUTLINE}{BORE}outline 10 mm pad :as bore\n"));
        assert!(kinds(&r).contains(&ProblemKind::NameTaken("bore".into())));
        let by_label = run(&format!("{OUTLINE}{BORE}outline 10 mm pad :as outline\n"));
        assert!(kinds(&by_label).contains(&ProblemKind::NameTaken("outline".into())));
    }

    // ---- reference words ----------------------------------------------------

    const BLOCK: &str = "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\noutline 10 mm pad :as block\n";
    const HOLED: &str = "xy sketch bore :at 10 mm 12 mm 10 mm at Ø10 mm circle end-sketch\nbore through pocket :as hole\n";

    #[test]
    fn reference_words_chain_by_type_and_record_what_is_asked() {
        let r = run(&format!(
            "{BLOCK}block top-of\nblock sides-of edges-of vertical\n{HOLED}hole around\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(
            r.stack,
            vec![Ty::Solid, Ty::Faces, Ty::Edges, Ty::Solid, Ty::Edges]
        );
        let said: Vec<String> = r
            .board
            .refs()
            .iter()
            .map(|i| r.board.describe_ref(*i))
            .collect();
        assert_eq!(
            said,
            [
                "block top-of",
                "block sides-of",
                "block sides-of edges-of",
                "block sides-of edges-of vertical",
                "hole around"
            ]
        );
        // nothing is resolved without a kernel
        assert!(
            r.board
                .refs()
                .iter()
                .all(|i| r.board.ref_resolution(*i).is_none())
        );
    }

    #[test]
    fn the_types_are_checked() {
        let r = run(&format!("{BLOCK}block edges-of\n"));
        assert!(
            kinds(&r).contains(&ProblemKind::TypeMismatch {
                word: "edges-of".into(),
                expected: Ty::Faces,
                found: Ty::Solid
            }),
            "{:?}",
            kinds(&r)
        );
        let r = run(&format!("{BLOCK}block top-of vertical\n"));
        assert!(kinds(&r).iter().any(|k| matches!(
            k,
            ProblemKind::TypeMismatch {
                expected: Ty::Edges,
                found: Ty::Faces,
                ..
            }
        )));
    }

    #[test]
    fn a_reference_word_asks_the_right_kind_of_feature() {
        let r = run(&format!("{BLOCK}{HOLED}hole top-of\nblock around\n"));
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::RefersTo {
                    word: "top-of".into(),
                    name: "hole".into(),
                    expected: "a pad"
                },
                ProblemKind::RefersTo {
                    word: "around".into(),
                    name: "block".into(),
                    expected: "a pocket or a hole"
                },
            ]
        );
    }

    /// The shapes an oracle might report for `BLOCK`: a top and a bottom, and `tops` of them coplanar.
    fn block_shapes(tops: usize) -> Topology {
        // the 40 x 20 x 10 block, each face with its centre
        let face = |name: &str, normal: [f64; 3], centre: [f64; 3], origin: Origin| FaceInfo {
            name: ElementName::new(name),
            surface: Surface::Plane {
                normal,
                offset: normal[0] * centre[0] + normal[1] * centre[1] + normal[2] * centre[2],
            },
            centre,
            boundary: centre,
            area: 1.0,
            origin,
            inward: false,
            bounds: None,
            source: None,
            from: None,
            carved: false,
        };
        let mut faces = vec![
            face("Face1", [0.0, -1.0, 0.0], [20.0, 0.0, 5.0], Origin::Lateral),
            face("Face2", [1.0, 0.0, 0.0], [40.0, 10.0, 5.0], Origin::Lateral),
            face("Face3", [0.0, 1.0, 0.0], [20.0, 20.0, 5.0], Origin::Lateral),
            face("Face4", [-1.0, 0.0, 0.0], [0.0, 10.0, 5.0], Origin::Lateral),
            face(
                "Face5",
                [0.0, 0.0, -1.0],
                [20.0, 10.0, 0.0],
                Origin::StartCap,
            ),
        ];
        for i in 0..tops {
            faces.push(face(
                &format!("Face{}", 6 + i),
                [0.0, 0.0, 1.0],
                [20.0, 10.0, 10.0],
                Origin::EndCap,
            ));
        }
        let mut t = Topology::new();
        t.insert(
            "block",
            Shape {
                faces,
                edges: Vec::new(),
                vertices: Vec::new(),
                tool: Vec::new(),
                geometry_only: false,
            },
        );
        t
    }

    fn with_oracle(src: &str, topology: &Topology) -> Report {
        let l = lex();
        check_resolved(
            src,
            &l,
            &Known::new(),
            Some(Oracle {
                topology,
                nodes: usize::MAX,
                views: &Views::new(),
            }),
        )
    }

    /// Law 10: a word consuming an Ambiguous or Lost reference is refused, with the reason in Why.
    #[test]
    fn an_ambiguous_reference_is_not_consumed() {
        let r = with_oracle(&format!("{BLOCK}block top-of edges-of\n"), &block_shapes(2));
        let refused: Vec<&ProblemKind> = r.problems.iter().map(|p| &p.kind).collect();
        match refused.as_slice() {
            [
                ProblemKind::ReferenceRefused {
                    word,
                    reference,
                    why,
                    detail,
                },
            ] => {
                assert_eq!(word, "edges-of");
                assert_eq!(reference, "block top-of");
                assert_eq!(*why, Why::ReferenceAmbiguous(RefId::from_index(0)));
                assert!(detail.contains("{Face6} or {Face7}"), "{detail}");
            }
            other => panic!("{other:?}"),
        }
        // and the refused word made no reference
        assert_eq!(r.board.refs().len(), 1);
    }

    #[test]
    fn a_lost_reference_is_not_consumed_and_names_its_producer() {
        // the oracle reported no shape for `block`
        let r = with_oracle(&format!("{BLOCK}block top-of edges-of\n"), &Topology::new());
        match r.problems.first().map(|p| &p.kind) {
            Some(ProblemKind::ReferenceRefused { why, detail, .. }) => {
                assert_eq!(
                    *why,
                    Why::ReferenceLost(RefId::from_index(0), LostReason::ProducerGone)
                );
                assert!(detail.contains("`block`"), "{detail}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_resolved_reference_is_consumed_and_recorded() {
        let r = with_oracle(&format!("{BLOCK}block top-of edges-of\n"), &block_shapes(1));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(
            r.board.describe_resolution(RefId::from_index(0)),
            "resolved to Face6"
        );
    }

    #[test]
    fn a_reference_beyond_the_oracles_cover_stays_symbolic() {
        let l = lex();
        let t = block_shapes(1);
        // the shapes cover the sketch and the pad only; `hole around` is made after them
        let r = check_resolved(
            &format!("{BLOCK}{HOLED}block top-of\nhole around\n"),
            &l,
            &Known::new(),
            Some(Oracle {
                topology: &t,
                nodes: 2,
                views: &Views::new(),
            }),
        );
        assert!(r.is_clean(), "{:?}", r.problems);
        let ids = r.board.refs();
        assert_eq!(ids.len(), 2);
        // made at the tip `hole`, which the shapes do not cover: not resolved, not lost
        assert!(r.board.ref_resolution(ids[0]).is_none());
        assert!(r.board.ref_resolution(ids[1]).is_none());
    }

    // ---- fillet and chamfer ---------------------------------------------------

    #[test]
    fn a_fillet_takes_edges_and_a_size_and_makes_a_solid() {
        let r = run(&format!(
            "{BLOCK}block sides-of edges-of vertical 5 mm fillet :as corners\n"
        ));
        // no kernel yet: the fillet cannot be predicted, which is reported, not an error
        assert!(!r.has_errors(), "{:?}", r.problems);
        assert_eq!(r.unpredicted, 1);
        assert_eq!(r.board.names(), vec!["outline", "block", "corners"]);
        assert_eq!(r.stack, vec![Ty::Solid, Ty::Solid]);
        // it works on the reference it was given, and the program says so
        let items: Vec<_> = r
            .program
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Feature(f) if f.edges.is_some() => Some((f.label.as_str(), f.kind, f.length)),
                Item::Feature(_) | Item::Sketch(_) => None,
            })
            .collect();
        assert_eq!(items, vec![("corners", FeatureKind::Fillet, Some(5.0))]);
    }

    /// A word on the solid an unresolved fillet makes is legal and waits for
    /// the kernel with it (cad-asm-007 ruling 7): unpredicted, never refused.
    #[test]
    fn a_word_after_an_unresolved_fillet_waits_for_the_kernel() {
        let r = run(&format!(
            "{BLOCK}block sides-of edges-of vertical 5 mm fillet :as corners\nblock sides-of edges-of horizontal 1 mm chamfer\n"
        ));
        assert!(!r.has_errors(), "{:?}", kinds(&r));
        assert!(
            kinds(&r).contains(&ProblemKind::Unpredicted {
                word: "chamfer".into(),
                gap: Gap::NeedsReference,
                crossing: None,
            }),
            "{:?}",
            kinds(&r)
        );
    }

    #[test]
    fn a_fillet_needs_edges_and_a_positive_size() {
        let r = run(&format!("{BLOCK}block 5 mm fillet\n"));
        assert!(
            kinds(&r).iter().any(|k| matches!(
                k,
                ProblemKind::TypeMismatch {
                    expected: Ty::Edges,
                    found: Ty::Solid,
                    ..
                }
            )),
            "{:?}",
            kinds(&r)
        );
        let r = run(&format!("{BLOCK}block sides-of edges-of 0 mm fillet\n"));
        assert!(
            kinds(&r)
                .iter()
                .any(|k| matches!(k, ProblemKind::NotAMagnitude { .. })),
            "{:?}",
            kinds(&r)
        );
    }

    #[test]
    fn a_dress_up_cannot_take_a_name_in_use() {
        let r = run(&format!(
            "{BLOCK}block sides-of edges-of vertical 5 mm fillet :as block\n"
        ));
        assert!(
            kinds(&r).contains(&ProblemKind::NameTaken("block".into())),
            "{:?}",
            kinds(&r)
        );
        let r = run(&format!(
            "{BLOCK}block sides-of edges-of vertical 5 mm fillet :as BLOCK\n"
        ));
        assert!(
            kinds(&r)
                .iter()
                .any(|k| matches!(k, ProblemKind::NameDiffersByCase { .. })),
            "{:?}",
            kinds(&r)
        );
    }

    /// Law 10: a word that would act on a Lost reference is refused, with the reason and the producer named.
    #[test]
    fn a_chamfer_of_a_lost_rim_is_refused_with_the_producer_named() {
        let r = with_oracle(
            &format!("{BLOCK}{HOLED}hole around 1 mm chamfer\n"),
            &Topology::new(),
        );
        match r.problems.first().map(|p| &p.kind) {
            Some(ProblemKind::ReferenceRefused {
                word, why, detail, ..
            }) => {
                assert_eq!(word, "chamfer");
                assert!(
                    matches!(why, Why::ReferenceLost(_, LostReason::ProducerGone)),
                    "{why:?}"
                );
                assert!(detail.contains("`hole`"), "{detail}");
            }
            other => panic!("{other:?}"),
        }
        // no feature was made
        assert_eq!(r.board.names().last(), Some(&"hole"));
    }

    #[test]
    fn a_fillet_of_an_ambiguous_reference_is_refused() {
        // the shapes give two coplanar tops; `top-of edges-of` is refused at `edges-of`, so ask the fillet directly
        let mut t = block_shapes(1);
        // four edges along the top, so `top-of edges-of` resolves, and none is vertical
        let corners = [[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]];
        let mut edges = Vec::new();
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            edges.push(cad_board::api::shape::EdgeInfo {
                name: ElementName::new(format!("Edge{}", 1 + i)),
                curve: cad_board::api::shape::Curve::Line {
                    from: [a[0], a[1], 10.0],
                    to: [b[0], b[1], 10.0],
                },
                faces: vec![ElementName::new("Face6")],
                origin: Origin::EndRim,
                ends: [[a[0], a[1], 10.0], [b[0], b[1], 10.0]],
            });
        }
        let mut shape = t.shape("block").unwrap().clone();
        shape.edges = edges;
        t.insert("block", shape);
        let r = with_oracle(
            &format!("{BLOCK}block top-of edges-of vertical 1 mm fillet\n"),
            &t,
        );
        // `vertical` finds none of the horizontal top edges: Lost(NoMatch), and the fillet is refused
        match r.problems.first().map(|p| &p.kind) {
            Some(ProblemKind::ReferenceRefused { word, why, .. }) => {
                assert_eq!(word, "fillet");
                assert!(
                    matches!(why, Why::ReferenceLost(_, LostReason::NoMatch)),
                    "{why:?}"
                );
            }
            other => panic!("{other:?}"),
        }
    }

    // ---- a sketch on a face, and the centre of a face --------------------------

    const ON_TOP: &str = "block top-of sketch centre :at 0 mm\n  block top-of centre-of Ø4 mm circle\nend-sketch\ncentre through pocket :as bore\n";

    #[test]
    fn a_sketch_on_a_face_records_its_support_and_a_circle_about_a_face_centre() {
        let r = run(&format!("{BLOCK}{ON_TOP}"));
        assert!(!r.has_errors(), "{:?}", r.problems);
        assert_eq!(r.board.names(), vec!["outline", "block", "centre", "bore"]);
        let sketch = r
            .program
            .items
            .iter()
            .find_map(|i| match i {
                Item::Sketch(s) if s.label == "centre" => Some(s),
                Item::Sketch(_) | Item::Feature(_) => None,
            })
            .expect("the sketch");
        assert_eq!(sketch.support, Some(RefId::from_index(0)));
        assert_eq!(sketch.offset, 0.0);
        assert_eq!(sketch.profiles[0].centre_of, Some(RefId::from_index(1)));
        // placed by offsets, so fully constrained, and the pocket takes it
        assert_eq!(
            r.board
                .sketch_dof(r.board.find("centre").unwrap())
                .map(|d| d.remaining()),
            Some(0)
        );
    }

    #[test]
    fn the_same_sketch_checks_against_the_shapes_the_kernel_gave() {
        let r = with_oracle(&format!("{BLOCK}{ON_TOP}"), &block_shapes(1));
        assert!(!r.has_errors(), "{:?}", r.problems);
        assert_eq!(
            r.board.describe_resolution(RefId::from_index(0)),
            "resolved to Face6"
        );
    }

    #[test]
    fn a_sketch_on_a_face_needs_one_planar_face() {
        // the bottom and a side are faces like the top: the frame is the face's
        for (word, origin, v) in [
            ("bottom-of", [20.0, 10.0, -2.0], [0.0, -1.0, 0.0]),
            ("front-of", [20.0, -2.0, 5.0], [0.0, 0.0, 1.0]),
        ] {
            let r = with_oracle(
                &format!(
                    "{BLOCK}block {word} sketch s :at 2 mm\n  origin Ø4 mm circle\nend-sketch\n"
                ),
                &block_shapes(1),
            );
            assert!(r.is_clean(), "{word}: {:?}", r.problems);
            let s = r.board.find("s").unwrap();
            let f = r.board.frame(s).unwrap();
            assert_eq!(
                (f.origin(), f.u(), f.v()),
                (origin, [1.0, 0.0, 0.0], v),
                "{word}"
            );
        }
        // a corner the face does not have (no edges were reported) is refused
        let corner = with_oracle(
            &format!("{BLOCK}block front-of sketch s :from lower-left :at 0 mm\n"),
            &block_shapes(1),
        );
        assert!(
            matches!(&corner.problems[0].kind, ProblemKind::NotOnePlanarFace { detail, .. }
                if detail.contains("no lower-left corner")),
            "{:?}",
            corner.problems
        );
        let bad = run(&format!(
            "{BLOCK}block front-of sketch s :from middle :at 0 mm\n"
        ));
        assert!(
            bad.problems
                .iter()
                .any(|p| p.kind
                    == named("sketch", "from", NamedWhy::NotACorner("middle".to_owned()))),
            "{:?}",
            bad.problems
        );
        let sides = with_oracle(
            &format!("{BLOCK}block sides-of sketch s :at 0 mm\n"),
            &block_shapes(1),
        );
        assert!(
            matches!(&sides.problems[0].kind, ProblemKind::NotOnePlanarFace { detail, .. }
                if detail.contains("4 faces")),
            "{:?}",
            sides.problems
        );
        // two coplanar tops are Ambiguous, not a face
        let two = with_oracle(
            &format!("{BLOCK}block top-of sketch s :at 0 mm\n"),
            &block_shapes(2),
        );
        assert!(
            matches!(
                &two.problems[0].kind,
                ProblemKind::ReferenceRefused {
                    why: Why::ReferenceAmbiguous(_),
                    ..
                }
            ),
            "{:?}",
            two.problems
        );
    }

    #[test]
    fn to_depth_cuts_into_the_material_from_a_side_or_the_bottom() {
        // a Ø4 hole at the face's centre: 20 mm of material behind the front, 10 above the bottom
        for (word, blind, through) in [
            ("front-of", "5 mm", "25 mm"),
            ("bottom-of", "5 mm", "10 mm"),
        ] {
            for (depth, want) in [
                (blind, counts(10, 15, 8, 9, 1, 0)),
                (through, counts(10, 15, 7, 9, 1, 1)),
            ] {
                let r = with_oracle(
                    &format!(
                        "{BLOCK}block {word} sketch s :at 0 mm\n  origin Ø4 mm circle\nend-sketch\ns {depth} to-depth pocket :as holed\n"
                    ),
                    &block_shapes(1),
                );
                assert!(r.is_clean(), "{word} {depth}: {:?}", r.problems);
                assert_eq!(facts_of(&r, "holed"), want, "{word} {depth}");
            }
        }
        // a hole that reaches the edge of the side is the kernel's to say
        let r = with_oracle(
            &format!(
                "{BLOCK}block front-of sketch s :at 0 mm\n  18 mm 0 mm at Ø4 mm circle\nend-sketch\ns 5 mm to-depth pocket :as holed\n"
            ),
            &block_shapes(1),
        );
        assert_eq!(facts_of(&r, "holed"), None);
    }

    #[test]
    fn a_datum_is_a_named_board_node_and_an_ambiguous_face_makes_none() {
        let r = with_oracle(
            &format!("{BLOCK}block top-of 5 mm plane-at :as above\n"),
            &block_shapes(1),
        );
        assert!(r.is_clean(), "{:?}", r.problems);
        let names: Vec<&str> = r
            .board
            .datums()
            .iter()
            .filter_map(|d| r.board.datum_name(*d))
            .collect();
        assert_eq!(names, ["above"]);
        assert_eq!(r.stack, [Ty::Solid, Ty::Plane]);
        let above = r.board.datums()[0];
        assert_eq!(
            r.board.datum_frame(above).map(|f| f.origin()),
            Some([20.0, 10.0, 15.0])
        );
        // a face that is two faces gives no plane, and says why
        let two = with_oracle(
            &format!("{BLOCK}block top-of 5 mm plane-at :as above\n"),
            &block_shapes(2),
        );
        assert!(
            matches!(&two.problems[0].kind, ProblemKind::ReferenceRefused { word, why: Why::ReferenceAmbiguous(_), .. } if word == "plane-at"),
            "{:?}",
            two.problems
        );
        // a name is one thing
        let taken = run(&format!("{BLOCK}block top-of 5 mm plane-at :as block\n"));
        assert!(
            taken
                .problems
                .iter()
                .any(|p| p.kind == ProblemKind::NameTaken("block".to_owned())),
            "{:?}",
            taken.problems
        );
    }

    #[test]
    fn datum_words_are_not_sketch_words() {
        {
            let datum = "block top-of 5 mm plane-at :as above";
            let r = with_oracle(
                &format!(
                    "{BLOCK}xy sketch s :at 10 mm\n  {datum}\n  5 mm 5 mm at Ø2 mm circle\nend-sketch\n"
                ),
                &block_shapes(1),
            );
            let p = r
                .problems
                .iter()
                .find(|p| p.kind.code() == "C0048")
                .unwrap_or_else(|| panic!("{datum}: {:?}", r.problems));
            assert!(
                matches!(&p.kind, ProblemKind::DatumInSketch { sketch, .. } if sketch == "s"),
                "{p:?}"
            );
            // the sketch is still the open one: its circle is drawn and it closes
            assert_eq!(r.problems.len(), 1, "{datum}: {:?}", r.problems);
            assert!(r.board.datums().is_empty());
        }
    }

    #[test]
    fn the_centre_of_a_lost_face_is_not_a_point() {
        let r = with_oracle(
            &format!("{BLOCK}block top-of sketch s :at 0 mm\n"),
            &Topology::new(),
        );
        assert!(
            matches!(&r.problems[0].kind, ProblemKind::ReferenceRefused { word, why: Why::ReferenceLost(..), .. } if word == "sketch"),
            "{:?}",
            r.problems
        );
    }

    #[test]
    fn sketch_still_wants_a_plane_or_a_face() {
        let r = run(&format!("{BLOCK}block sketch s :at 0 mm\n"));
        assert!(
            kinds(&r).contains(&ProblemKind::TypeMismatch {
                word: "sketch".into(),
                expected: Ty::Plane,
                found: Ty::Solid
            }),
            "{:?}",
            kinds(&r)
        );
    }

    /// Ruling 4 (cad-t2-000): a name that differs from one in use only by case is an error.
    #[test]
    fn a_name_differing_only_by_case_is_refused() {
        let by_sketch = run(&format!(
            "{OUTLINE}{BORE}xy sketch Bore :at 0 mm\n  12 mm 10 mm at Ø4 mm circle\nend-sketch\n"
        ));
        assert!(
            kinds(&by_sketch).contains(&ProblemKind::NameDiffersByCase {
                name: "Bore".into(),
                existing: "bore".into()
            }),
            "{:?}",
            kinds(&by_sketch)
        );
        let by_label = run(&format!("{OUTLINE}{BORE}outline 10 mm pad :as BORE\n"));
        assert!(
            kinds(&by_label).contains(&ProblemKind::NameDiffersByCase {
                name: "BORE".into(),
                existing: "bore".into()
            }),
            "{:?}",
            kinds(&by_label)
        );
        // the same name twice is still `NameTaken`, and a different name is fine
        let same = run(&format!("{OUTLINE}{BORE}outline 10 mm pad :as bore\n"));
        assert!(kinds(&same).contains(&ProblemKind::NameTaken("bore".into())));
        let fine = run(&format!("{OUTLINE}{BORE}outline 10 mm pad :as base\n"));
        assert!(fine.is_clean(), "{:?}", fine.problems);
    }

    /// Ruling 3: `:as` binds the result, so the name pushes it.
    #[test]
    fn as_binds_a_feature_result_as_a_name() {
        let r = run(&format!("{OUTLINE}outline 10 mm pad :as base\nbase base\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid, Ty::Solid, Ty::Solid]);
        // an unnamed feature binds nothing
        let unnamed = run(&format!("{OUTLINE}outline 10 mm pad\npad\n"));
        assert!(
            kinds(&unnamed)
                .iter()
                .any(|k| matches!(k, ProblemKind::Illegal { .. }))
        );
    }

    #[test]
    fn as_binds_a_definitions_result_as_a_name() {
        let r = run(&format!("{BLANK}{SLAB}slab :as left\nleft\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid, Ty::Solid]);
        // the name is taken once
        let twice = run(&format!("{BLANK}{SLAB}slab :as left\nslab :as left\n"));
        assert!(kinds(&twice).contains(&ProblemKind::NameTaken("left".into())));
    }

    // ---- ruling 4: Point2 ----------------------------------------------------------------------------

    #[test]
    fn origin_and_at_push_a_point() {
        assert_eq!(run("origin\n").stack, vec![Ty::Point2]);
        assert_eq!(run("12 mm 10 mm at\n").stack, vec![Ty::Point2]);
        assert!(has(
            "12 mm Ø10 mm at\n",
            ProblemKind::TypeMismatch {
                word: "at".into(),
                expected: Ty::Length,
                found: Ty::Diameter
            }
        ));
        assert!(has(
            "12 mm at\n",
            ProblemKind::StackUnderflow {
                word: "at".into(),
                wants: 2,
                has: 1
            }
        ));
    }

    #[test]
    fn rect_and_circle_take_a_point() {
        assert!(has(
            "xy sketch s :at 0 mm 5 mm 40 mm 20 mm rect end-sketch\n",
            ProblemKind::TypeMismatch {
                word: "rect".into(),
                expected: Ty::Point2,
                found: Ty::Length
            }
        ));
        assert!(has(
            "xy sketch s :at 0 mm 12 mm Ø10 mm circle end-sketch\n",
            ProblemKind::TypeMismatch {
                word: "circle".into(),
                expected: Ty::Point2,
                found: Ty::Length
            }
        ));
        let at_a_point = run("xy sketch s :at 0 mm 5 mm 5 mm at 40 mm 20 mm rect end-sketch\n");
        assert!(at_a_point.is_clean(), "{:?}", at_a_point.problems);
    }

    /// A rectangle or circle off the origin is pinned by two distances, on it by one lock;
    /// either way the sketch balances.
    #[test]
    fn a_profile_off_the_origin_is_fully_constrained() {
        let r = run(&format!(
            "xy sketch s :at 0 mm 5 mm 5 mm at 30 mm 10 mm rect end-sketch\ns 10 mm pad\n{BORE}"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        let c = run("xy sketch s :at 0 mm origin Ø4 mm circle end-sketch\ns 3 mm pad\n");
        assert!(c.is_clean(), "{:?}", c.problems);
    }

    /// `Anchor` is retired: a definition cannot name it.
    #[test]
    fn anchor_is_retired() {
        let r = run(": w ( -- anchor )\n  gloss \"a word\" example \"w\"\n  origin ;\n");
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::BadStackComment(_)]
        ));
        assert_eq!(Ty::parse("anchor"), None);
    }

    // ---- Law 12: typed unknowns, queries, placeholders -----------------------

    fn state_of(r: &Report, name: &str) -> Option<FeatureState> {
        let id = r.board.find(name)?;
        r.board
            .feature_state(id, r.board.cursor_after(name)?)
            .cloned()
    }

    /// A pad's length given as `?`: it type-checks, the board holds the query,
    /// and the Euler ledger carries it symbolically: a box is a box whatever
    /// its height. Nothing is lowered for it.
    #[test]
    fn a_pad_of_unknown_length_is_predicted_and_held_as_a_query() {
        let r = run(
            "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\noutline ? mm pad :as block\n",
        );
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(
            facts_of(&r, "block").map(|f| f.euler),
            Some(cad_board::api::fixtures::PAD_EULER)
        );
        let [q] = r.queries.as_slice() else {
            panic!("{:?}", r.queries);
        };
        assert_eq!(
            (q.node.as_str(), q.missing.as_str(), q.kind),
            ("block", "the length of pad `block`", "length")
        );
        assert_eq!(q.fills, ["<n> mm"]);
        assert!(!r.program.complete);
        assert_eq!(r.program.labels(), ["outline"]);
        // what is built on it waits on it, and is carried (cad-ref-004 ruling
        // 2): a through hole's delta does not depend on the length, so the hole
        // is predicted, the pad's delta and the hole's, while the pad's top
        // stays at or below the sketch it is cut from; the query says so
        let r = run(&format!(
            "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\noutline ? mm pad :as block\n{HOLED}"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        let pad_and_hole = postcondition(
            Facts {
                solids: 1,
                euler: cad_board::api::fixtures::PAD_EULER,
            },
            &[
                Step::Sweep {
                    shape: ProfileShape::Circle,
                    op: Operation::SubtractiveThrough,
                },
                Step::Boolean {
                    shape: ProfileShape::Circle,
                    op: Operation::SubtractiveThrough,
                },
            ],
        )
        .expect("the hole's delta");
        assert_eq!(
            state_of(&r, "hole"),
            Some(FeatureState::Built(pad_and_hole))
        );
        assert_eq!(r.queries[0].blocks, ["hole"]);
        assert_eq!(
            r.queries[0].holds_while,
            ["the length ≤ 10 mm, so `hole` goes through it"]
        );
        assert!(
            r.queries[0]
                .message()
                .contains("predicted while the length ≤ 10 mm"),
            "{}",
            r.queries[0].message()
        );
        assert_eq!(r.unpredicted, 0);
        // cut from the pad's bottom plane facing up, it would go down and miss
        // whatever the length: no bound keeps it through, so it needs the value
        let r = run(
            "xy sketch outline :at 0 mm origin 40 mm 20 mm rect end-sketch\noutline ? mm pad :as block\nxy sketch bore :at 0 mm 12 mm 10 mm at Ø10 mm circle end-sketch\nbore through pocket :as hole\n",
        );
        assert_eq!(
            state_of(&r, "hole"),
            Some(FeatureState::Unpredicted(Gap::NeedsValue))
        );
        assert!(r.queries[0].holds_while.is_empty());
    }

    /// A circle's diameter given as `?`: the DoF ledger counts it the same (a
    /// diameter constrains whatever its value); the through pocket it makes is
    /// a through hole whatever the diameter while the circle stays strictly
    /// inside the face it enters (cad-ref-004 ruling 2): predicted, and the
    /// query says while what.
    #[test]
    fn a_circle_of_unknown_diameter_is_constrained_and_its_pocket_needs_the_value() {
        let r = run(&format!(
            "{BLOCK}xy sketch bore :at 10 mm 12 mm 10 mm at Ø? mm circle end-sketch\nbore through pocket :as hole\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        let bore = r.board.find("bore").expect("bore");
        assert_eq!(r.board.sketch_dof(bore).map(|d| d.remaining()), Some(0));
        assert_eq!(
            r.board.sketch_state(bore, end(&r.board)),
            Some(SketchState::Consumed)
        );
        let holed = run(&format!("{BLOCK}{HOLED}"));
        assert_eq!(state_of(&r, "hole"), state_of(&holed, "hole"));
        assert!(matches!(state_of(&r, "hole"), Some(FeatureState::Built(_))));
        let [q] = r.queries.as_slice() else {
            panic!("{:?}", r.queries);
        };
        assert_eq!(
            (q.node.as_str(), q.blocks.as_slice()),
            ("bore", &["hole".to_owned()][..])
        );
        // centred 12 mm from one edge of the 40 × 20 top and 10 from two others
        assert_eq!(
            q.holds_while,
            ["Ø < 20 mm, so `hole` stays strictly inside the face it enters"]
        );
        // to a depth, the diameter's circle is not bound: it needs the value
        let r = run(&format!(
            "{BLOCK}xy sketch bore :at 10 mm 12 mm 10 mm at Ø? mm circle end-sketch\nbore 4 mm to-depth pocket :as hole\n"
        ));
        assert_eq!(
            state_of(&r, "hole"),
            Some(FeatureState::Unpredicted(Gap::NeedsValue))
        );
        // a coordinate not given is a point not given
        let r = run(&format!(
            "{BLOCK}xy sketch bore :at 10 mm ? mm 10 mm at Ø4 mm circle end-sketch\nbore through pocket :as hole\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(
            r.queries[0].missing,
            "the centre of circle 1 in sketch `bore`"
        );
    }

    /// `?` wherever a value goes: a sketch's `:at`, a depth, a fillet's radius,
    /// a pattern's spacing, a datum's offset, an interface's nominal. Each is a
    /// query; none is an error, and none is a guess.
    #[test]
    fn a_question_mark_is_a_query_wherever_a_value_goes() {
        let cases = [
            (
                format!("{BLOCK}xy sketch bore :at ? mm 12 mm 10 mm at Ø4 mm circle end-sketch\n"),
                "the `:at` of sketch `bore`",
            ),
            (
                format!(
                    "{BLOCK}xy sketch bore :at 10 mm 12 mm 10 mm at Ø4 mm circle end-sketch\nbore ? mm to-depth pocket :as hole\n"
                ),
                "the depth of pocket `hole`",
            ),
            (
                format!("{BLOCK}block sides-of edges-of vertical ? mm fillet :as corners\n"),
                "the radius of fillet `corners`",
            ),
            (
                format!("{BLOCK}{HOLED}hole linear :count 2 off :spacing ? mm :along x :as row\n"),
                "the `:spacing` of linear `row`",
            ),
            (
                format!(
                    "{BLOCK}block top-of ? mm plane-at :as above\nabove sketch lug :at 0 mm 3 mm 0 mm at Ø2 mm circle end-sketch\n"
                ),
                "the offset of plane-at `above`",
            ),
            (
                format!("{BLOCK}{HOLED}hole walls-of expose :kind bore :nominal Ø? mm :as seat\n"),
                "the `:nominal` of interface `seat`",
            ),
            (
                format!(
                    "{BLOCK}{HOLED}hole linear :count 2 off :spacing 20 mm :along x :as row\nrow walls-of expose :kind bolt-circle :nominal Ø10 mm :count 2 off :pcd Ø10 mm :at ? deg :as flange\n"
                ),
                "the `:at` of interface `flange`",
            ),
        ];
        for (src, missing) in cases {
            let r = run(&src);
            assert!(r.is_clean(), "{missing}: {:?}", r.problems);
            assert!(
                r.queries.iter().any(|q| q.missing == missing),
                "{missing}: {:?}",
                r.queries
            );
        }
        // the sketch on a plane not yet placed waits on the plane's query, listed once
        let r = run(&cases_plane());
        assert_eq!(r.queries.len(), 1, "{:?}", r.queries);
        assert_eq!(r.queries[0].blocks, ["lug"]);
    }

    fn cases_plane() -> String {
        format!(
            "{BLOCK}block top-of ? mm plane-at :as above\nabove sketch lug :at 0 mm 3 mm 0 mm at Ø2 mm circle end-sketch\n"
        )
    }
}
