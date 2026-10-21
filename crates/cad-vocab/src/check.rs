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

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use cad_board::api::{
    Board, BoardError, ConstraintKind, Cursor, Cut, Datum, DatumId, DatumKind, Dimension,
    DimensionFact, DimensionId, DimensionKind, DimensionSide, EdgeKind, ElementSet, Envelope,
    Export, ExportFormat, Exported, Facts, FeatureKind, FeatureState, Fit, Footprint, Frame,
    FrameOrigin, Gap, GroupId, GroupSlot, Instance, InstanceId, Interface, InterfaceId,
    InterfaceKind, Layout, LostReason, Measure, NoFrame, NodeFact, NodeId, Number, Outline, Part,
    PartFacts, PartId, Pattern, Placement, ProfileShape, Projection, Query, RefExpr, RefId,
    Reference, Resolution, Sheet, SheetId, SheetSize, SketchDof, SketchGeometryKind, SketchState,
    Surface, TitleBlock, Topology, TopologyKind, Unmeasurable, Unsupported, Vec3, Verdict, View,
    ViewGeometry, ViewId, face_frame, resolve_at, resolve_in_view,
};
use dsl_diagnostics::{Diagnostic, DiagnosticBag, DiagnosticSeverity};

use crate::geom::{Misplaced, Profile, ProfileKind};
use crate::lexicon::{Entry, Lexicon, Op, Select};
use crate::problem::{Missing, NamedWhy, Problem, ProblemKind};
use crate::program::{
    Axis, DatumItem, FeatureItem, Item, PatternItem, PatternKind, Program, SketchItem,
};
use crate::reader::{self, StackComment, Token, TokenKind};
use crate::types::{Literal, Loc, Param, Plane, Signature, Terminator, Ty};

/// Words about this long are factored (V&S: Vocabulary discipline).
const LONG_DEFINITION: usize = 7;
/// More than this many different kinds of input take named values (rule 11 as
/// amended 2026-10-19: like-unit groups stay positional).
const MAX_INPUT_KINDS: usize = 2;

/// What `check` returns: the predicted board, the problems found, the types
/// left on the stack, and how many builds could not be predicted.
#[derive(Debug)]
pub struct Report {
    pub(crate) board: Board,
    /// The numbers the tokens gave, in history order, for lowering.
    pub(crate) program: Program,
    /// The features whose solids are left on the stack, bottom first: what the
    /// source produced, by identity.
    pub(crate) solids: Vec<NodeId>,
    /// The interfaces left on the stack: what the part exposes, by identity.
    pub(crate) exposed: Vec<InterfaceId>,
    pub(crate) problems: Vec<Problem>,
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
}

/// A part made in a file of its own, as `part` names it: the file as written
/// (relative to the file that names it), the name it is known by here, and
/// where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartFile {
    pub file: String,
    pub name: String,
    pub loc: Loc,
}

/// The recorded facts of the parts made in files of their own, by the file
/// as `part` writes it: what their own builds gave.
pub type Parts = BTreeMap<String, PartFacts>;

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

    /// The parts made in files of their own that `part` named, in the order
    /// written: what the runtime builds, each as its own design.
    pub fn part_files(&self) -> &[PartFile] {
        &self.part_files
    }
}

/// A sketch with an error in it: named, with the first problem's code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroredSketch {
    pub name: String,
    pub code: &'static str,
    pub loc: Loc,
}

impl Report {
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
    check_with(src, lexicon, &Known::new())
}

/// Read and check `src`, taking the kernel's facts for the features the board
/// cannot predict (the execution loop: V&S, Planning and rehearsal).
pub fn check_with(src: &str, lexicon: &Lexicon, known: &Known) -> Report {
    check_resolved(src, lexicon, known, None)
}

/// As `check_with`, and the references are resolved against the shapes an
/// oracle reported: an Ambiguous or Lost one is recorded on the board and
/// refuses the words that consume it.
pub fn check_resolved<'a>(
    src: &str,
    lexicon: &'a Lexicon,
    known: &Known,
    oracle: Option<Oracle<'a>>,
) -> Report {
    check_all(src, lexicon, known, oracle, &Parts::new())
}

/// Read and check an assembly's source, with the recorded facts its parts'
/// own builds gave, by file: a part named and not among them is on the board
/// with no facts yet (a check builds nothing).
pub fn check_assembly(src: &str, lexicon: &Lexicon, parts: &Parts) -> Report {
    check_all(src, lexicon, &Known::new(), None, parts)
}

fn check_all<'a>(
    src: &str,
    lexicon: &'a Lexicon,
    known: &Known,
    oracle: Option<Oracle<'a>>,
    parts: &Parts,
) -> Report {
    let read = reader::read(src);
    let mut m = Machine::new(lexicon, Mode::Check, HashMap::new());
    m.known = Rc::new(known.clone());
    m.parts = Rc::new(parts.clone());
    m.oracle = oracle;
    m.problems = read.problems;
    m.run(&read.tokens);
    m.finish();
    let mut problems = m.problems;
    problems.sort_by_key(|p| (p.loc.line, p.loc.col));
    Report {
        board: m.board,
        solids: m.stack.iter().filter_map(|s| s.value.solid()).collect(),
        exposed: m.stack.iter().filter_map(|s| s.value.interface()).collect(),
        program: m.program,
        problems,
        stack: m.stack.iter().map(|s| s.ty).collect(),
        unpredicted: m.unpredicted,
        settled: m.settled,
        errored: m.errored,
        queries: m.queries,
        part_files: m.part_files,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Types, legality and the board.
    Check,
    /// Types only: the body of a definition, whose inputs are not yet known.
    Infer,
}

/// The one pad a history rests on: where it lies and its outlines.
struct BasePad {
    bottom: f64,
    /// Its top; `None` for a pad whose length is `?`.
    top: Option<f64>,
    outlines: Vec<Profile>,
    /// The pad, if its length is `?`: the node a bound on it is the query of.
    held: Option<NodeId>,
}

/// A face of the base pad a sketch lies on, facing out the way the sketch
/// does: the face's region in two world axes `a` and `b`, and how much material
/// lies behind it.
struct EntryFace {
    a: usize,
    b: usize,
    region: Vec<Profile>,
    /// `None` where it is the pad's length, not given.
    thickness: Option<f64>,
}

/// The world axis a direction runs along, and which way, if it runs along one.
fn world_axis(d: Vec3) -> Option<(usize, f64)> {
    (0..3)
        .find(|i| (d[*i].abs() - 1.0).abs() <= 1e-9)
        .map(|i| (i, d[i].signum()))
}

/// A profile drawn in `frame`, in the two world axes `a` and `b` of the plane it
/// lies in; `None` for a rectangle whose sides do not run along them.
fn in_world(p: Profile, frame: Frame, a: usize, b: usize) -> Option<Profile> {
    let (x, y) = p.at;
    match p.kind {
        ProfileKind::Circle { d } => {
            let c = frame.point(x, y);
            Some(Profile::circle((c[a], c[b]), d))
        }
        ProfileKind::Rect { w, h } => {
            let along = |d: Vec3| world_axis(d).is_some_and(|(i, _)| i == a || i == b);
            if !(along(frame.u()) && along(frame.v())) {
                return None;
            }
            let (p0, p1) = (frame.point(x, y), frame.point(x + w, y + h));
            Some(Profile::rect(
                (p0[a].min(p1[a]), p0[b].min(p1[b])),
                (p1[a] - p0[a]).abs(),
                (p1[b] - p0[b]).abs(),
            ))
        }
    }
}

/// What a cut drawn in `frame` takes away: its outlines in the world axes square
/// to its normal, from the sketch plane into the material by `depth`, or all
/// the way through. `None` for a frame not square to a world axis, or a
/// rectangle not along its axes.
fn footprint(frame: Frame, outlines: &[Profile], depth: Option<f64>) -> Option<Footprint> {
    let (k, sign) = world_axis(frame.n())?;
    let (a, b) = match k {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let outlines = outlines
        .iter()
        .map(|p| {
            in_world(*p, frame, a, b).map(|w| match w.kind {
                ProfileKind::Rect { w: width, h } => Outline::Rect {
                    corner: w.at,
                    w: width,
                    h,
                },
                ProfileKind::Circle { d } => Outline::Circle { centre: w.at, d },
            })
        })
        .collect::<Option<Vec<Outline>>>()?;
    let c = frame.origin()[k];
    let span = match depth {
        None => (f64::NEG_INFINITY, f64::INFINITY),
        Some(d) if sign > 0.0 => (c - d, c),
        Some(d) => (c, c + d),
    };
    Some(Footprint {
        axis: k,
        span,
        outlines,
    })
}

impl BasePad {
    /// The face of the pad a sketch in `frame` lies on and faces out of: the
    /// top or the bottom (its outlines), or a side of a rectangular pad.
    fn entry(&self, frame: Frame) -> Option<EntryFace> {
        self.facing(frame, true)
    }

    /// The face of the pad square to a sketch in `frame` and facing the way it
    /// does, at whatever level the sketch lies: what a cut through from it
    /// passes. With `on_face`, only if the sketch lies on that face.
    fn facing(&self, frame: Frame, on_face: bool) -> Option<EntryFace> {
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
    fn inside(&self, frame: Frame, profiles: &[Profile]) -> Option<EntryFace> {
        let face = self.entry(frame)?;
        within(&face, frame, profiles).then_some(face)
    }

    /// Whether a profile, drawn in `frame`, reaches the edge of the faces a cut
    /// through from it passes: `Some(true)` if one does, `None` where the pad
    /// has no face square to the sketch to tell by.
    fn reaches_the_edge(&self, frame: Frame, profiles: &[Profile]) -> Option<bool> {
        let face = self.facing(frame, false)?;
        Some(!within(&face, frame, profiles))
    }
}

/// Every profile, drawn in `frame`, lies strictly inside the face's region.
fn within(face: &EntryFace, frame: Frame, profiles: &[Profile]) -> bool {
    profiles.iter().all(|p| {
        in_world(*p, frame, face.a, face.b)
            .is_some_and(|w| face.region.iter().any(|r| w.inside(*r)))
    })
}

impl BasePad {}

/// The copies of a set of profiles a pattern makes, the original first; a turn
/// is about the point `centre` of the sketch.
/// The most copies the checker lays out to judge them apart and inside: more
/// than this, and the pattern is the kernel's to settle (its copies are
/// compared pairwise, so laying out millions would not finish). Found by the
/// reader fuzz at the T2 exit (`:count 12345678901234567890 off`).
const MOST_COPIES_LAID_OUT: u32 = 4096;

fn copies(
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
                PatternKind::Polar { .. } => set
                    .iter()
                    .map(|p| p.turned_about(360.0 * k / f64::from(count), centre))
                    .collect(),
            }
        })
        .collect()
}

/// How far a pad or pocket goes, as written.
#[derive(Clone, Copy)]
enum Reach {
    /// A pad's length, if known.
    Pad(Option<f64>),
    /// A pocket's terminator, if known.
    Pocket(Option<Terminator>),
    /// Given as `?` (Law 12): what it is (`length`, `depth`) and where.
    Pending(&'static str, Loc),
}

#[derive(Clone, Debug)]
enum Value {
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
    /// A drawing sheet on the board.
    Sheet(SheetId),
    /// A projection group on the board.
    Views(GroupId),
    /// A view on the board.
    View(ViewId),
    /// A typed unknown (`? mm`, Law 12), written at the place given: what
    /// takes it type-checks, and holds a query on the board.
    Pending(Loc),
    /// A stand-in in a definition body, whose value is not known.
    Unknown,
    /// Follows an error already reported, so it is not reported again.
    Poison,
}

impl Value {
    fn num(&self) -> Option<f64> {
        if let Value::Num(v) = self {
            Some(*v)
        } else {
            None
        }
    }

    fn point(&self) -> Option<(f64, f64)> {
        if let Value::Point(x, y) = self {
            Some((*x, *y))
        } else {
            None
        }
    }

    fn solid(&self) -> Option<NodeId> {
        if let Value::Solid(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    fn centre(&self) -> Option<RefId> {
        if let Value::Centre(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    fn faces(&self) -> Option<RefId> {
        if let Value::Faces(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    fn edges(&self) -> Option<RefId> {
        if let Value::Edges(id) = self {
            Some(*id)
        } else {
            None
        }
    }

    fn interface(&self) -> Option<InterfaceId> {
        if let Value::Interface(i) = self {
            Some(*i)
        } else {
            None
        }
    }

    fn datum(&self) -> Option<DatumId> {
        if let Value::Datum(d) = self {
            Some(*d)
        } else {
            None
        }
    }

    fn terminator(&self) -> Option<Terminator> {
        if let Value::Terminator(t) = self {
            Some(*t)
        } else {
            None
        }
    }

    fn is_poison(&self) -> bool {
        matches!(self, Value::Poison)
    }

    /// Where the `?` this value stands for was written, if it is one.
    fn hole(&self) -> Option<Loc> {
        if let Value::Pending(at) = self {
            Some(*at)
        } else {
            None
        }
    }

    fn part(&self) -> Option<PartId> {
        if let Value::Part(p) = self {
            Some(*p)
        } else {
            None
        }
    }

    fn instance(&self) -> Option<InstanceId> {
        if let Value::Instance(i) = self {
            Some(*i)
        } else {
            None
        }
    }

    fn sheet(&self) -> Option<SheetId> {
        if let Value::Sheet(s) = self {
            Some(*s)
        } else {
            None
        }
    }

    fn view(&self) -> Option<ViewId> {
        if let Value::View(v) = self {
            Some(*v)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
struct Slot {
    ty: Ty,
    value: Value,
}

impl Slot {
    fn poison(ty: Ty) -> Slot {
        Slot {
            ty,
            value: Value::Poison,
        }
    }
}

struct Open {
    /// The name's path, scope included.
    name: String,
    loc: Loc,
    dof: SketchDof,
    /// The profiles in the order written. The geometry is `None` where the
    /// numbers were not known.
    profiles: Vec<(ProfileShape, Option<Profile>)>,
    /// For each profile, the outline it is a hole in, or `None` for an outline.
    parents: Vec<Option<usize>>,
    /// The offset of its plane (`:at`), if known.
    offset: Option<f64>,
    /// A problem was reported inside it; its close and its name stay quiet.
    broken: bool,
    /// How many problems were reported before it opened; its own come after.
    problems_from: usize,
    /// The face it is drawn on, if not on the plane.
    support: Option<RefId>,
    /// The frame of the face it is drawn on, before `:at` lifts it, once the
    /// kernel has shaped the face; the XY plane's for a sketch on the plane.
    frame: Option<Frame>,
    /// The first value in it given as `?` (Law 12), as a query, and where;
    /// or the query of the datum plane it is drawn on.
    hole: Option<(Query, Loc)>,
    /// Where the circle whose diameter is that `?` is centred, if it is: a
    /// point of the sketch, or the centre of a face.
    hole_centre: Option<HoleCentre>,
}

/// The centre of a circle whose diameter is not yet given.
#[derive(Clone, Copy, Debug)]
enum HoleCentre {
    At(f64, f64),
    Of(RefId),
}

enum NamedValue {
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

struct Named {
    key: String,
    value: NamedValue,
    loc: Loc,
}

fn label_of(named: &[Named]) -> Option<String> {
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

fn named_name<'a>(named: &'a [Named], key: &str) -> Option<&'a str> {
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

fn named_text(named: &[Named], key: &str) -> Option<String> {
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

fn named_num(named: &[Named], key: &str) -> Option<f64> {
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

fn named_names<'a>(named: &'a [Named], key: &str) -> Option<&'a [String]> {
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
fn named_envelope(named: &[Named], key: &str) -> Option<Envelope> {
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
fn point3_of(lits: &[Literal]) -> Option<Vec3> {
    match lits {
        [x, y, z] if lits.iter().all(|l| l.ty() == Ty::Length) => {
            Some([x.value?, y.value?, z.value?])
        }
        _ => None,
    }
}

/// An axis, x, y or z, as a unit vector.
fn world_axis_named(name: &str) -> Option<Vec3> {
    match name {
        "x" => Some([1.0, 0.0, 0.0]),
        "y" => Some([0.0, 1.0, 0.0]),
        "z" => Some([0.0, 0.0, 1.0]),
        _ => None,
    }
}

/// The placement `place` was given: where, and the turn, if one.
fn named_placement(named: &[Named]) -> Option<Placement> {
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
fn envelope_of(lits: &[Literal]) -> Option<Envelope> {
    let values: Vec<f64> = lits
        .iter()
        .map(|l| l.value.filter(|v| *v > 0.0))
        .collect::<Option<_>>()?;
    let tys: Vec<Ty> = lits.iter().map(|l| l.ty()).collect();
    match (tys.as_slice(), values.as_slice()) {
        ([Ty::Diameter, Ty::Length], [d, l]) => Some(Envelope::Cylinder {
            diameter: *d,
            length: *l,
        }),
        ([Ty::Length, Ty::Length, Ty::Length], [x, y, z]) => Some(Envelope::Box {
            x: *x,
            y: *y,
            z: *z,
        }),
        _ => None,
    }
}

/// Why a file cannot be a part's: a part is named by a relative `.cad` file
/// (relative to the file that names it).
fn part_file_refusal(file: &str) -> Option<String> {
    if file.starts_with('/') || file.starts_with('~') || file.contains('\\') {
        return Some("a part's file is relative to the file that names it".to_owned());
    }
    if file.split('/').any(str::is_empty) {
        return Some("a part's file has no empty part in its path".to_owned());
    }
    if !file.ends_with(".cad") || file.rsplit('/').next() == Some(".cad") {
        return Some("a part is made in a `.cad` file".to_owned());
    }
    None
}

fn named_pair(named: &[Named], key: &str) -> Option<(f64, f64)> {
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
fn path_refusal(path: &str) -> Option<String> {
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
fn group_refusal(from: &[Projection]) -> Option<String> {
    for (i, p) in from.iter().enumerate() {
        if from[..i].contains(p) {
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
fn named_hole(named: &[Named]) -> Option<(&str, Ty, Loc)> {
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

struct Definition {
    name: String,
    signature: Signature,
    body: Vec<Token>,
    /// The body makes sketches or features, so a call needs `:as <name>`.
    labelled: bool,
}

struct Last {
    word: String,
    signature: Signature,
    line: u32,
}

struct Machine<'a> {
    lex: &'a Lexicon,
    mode: Mode,
    board: Board,
    stack: Vec<Slot>,
    /// Inputs a definition body reached for below its own values, deepest first.
    inferred: Vec<Ty>,
    defs: HashMap<String, Rc<Definition>>,
    names: HashMap<String, Slot>,
    open: Option<Open>,
    last: Option<Last>,
    /// The `:as` names of the definition calls being expanded.
    scope: Vec<String>,
    /// Something labelled on the board was made (a sketch or a feature).
    labelled: bool,
    /// Placeholder scopes handed out after a refused call.
    placeholders: usize,
    /// The board label of each sketch put on the board.
    sketch_labels: HashMap<NodeId, String>,
    /// Depth of definition expansion; comments in a body were checked when it was defined.
    depth: usize,
    problems: Vec<Problem>,
    unpredicted: usize,
    program: Program,
    known: Rc<Known>,
    oracle: Option<Oracle<'a>>,
    settled: Vec<String>,
    errored: Vec<ErroredSketch>,
    /// Each interface made, and where `expose` made it: they are resolved and
    /// checked at the tip once the source has run.
    exposed_at: Vec<(InterfaceId, Loc)>,
    /// Where each node's `?` was written.
    hole_locs: Vec<(NodeId, Loc)>,
    /// The axis of each circle whose diameter is `?`, by its sketch: a point
    /// on it and its direction, where a dimension waiting on it is drawn.
    hole_axes: Vec<(String, Vec3, Vec3)>,
    /// The query list, made when the source has run.
    queries: Vec<QueryItem>,
    /// The queries held off the history: a datum's, a placeholder part's, an
    /// interface's nominal; each with where it was written.
    extra_queries: Vec<(Query, Loc)>,
    /// Each pad whose length is `?`, by its node and its profile's label: a
    /// base whose outline is known and whose top is not.
    held_pads: Vec<(NodeId, String)>,
    /// Each sketch whose one circle's diameter is `?`, as written, that circle
    /// placed at its centre with no size: what bounds the diameter is asked of it.
    held_sketches: Vec<(NodeId, crate::program::SketchItem)>,
    /// What the predictions carried past each query hold while (cad-ref-004
    /// ruling 2): the bound on the number that keeps each step in its shape
    /// class, by the query's node.
    bounds: Vec<(NodeId, String)>,
    /// The recorded facts of the parts' own builds, by file.
    parts: Rc<Parts>,
    /// The parts `part` named, in the order written.
    part_files: Vec<PartFile>,
}

fn end(board: &Board) -> Cursor {
    board.cursors().last().unwrap_or_else(|| board.start())
}

/// A point is pinned either on the sketch origin (one lock) or by two
/// distances from it; the DoF it removes is two either way.
fn pin(d: SketchDof, at_origin: bool) -> SketchDof {
    use ConstraintKind::{DistanceX, DistanceY, Lock};
    if at_origin {
        d.constraint(Lock, 1)
    } else {
        d.constraint(DistanceX, 1).constraint(DistanceY, 1)
    }
}

fn rect_dof(d: SketchDof, at_origin: bool) -> Result<SketchDof, Unsupported> {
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

fn circle_dof(d: SketchDof, at_origin: bool) -> Result<SketchDof, Unsupported> {
    let d = d
        .geometry(SketchGeometryKind::Circle, 1)?
        .constraint(ConstraintKind::Diameter, 1);
    Ok(pin(d, at_origin))
}

impl<'a> Machine<'a> {
    fn new(lex: &'a Lexicon, mode: Mode, defs: HashMap<String, Rc<Definition>>) -> Self {
        Machine {
            lex,
            mode,
            board: Board::new(),
            stack: Vec::new(),
            inferred: Vec::new(),
            defs,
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
            part_files: Vec::new(),
        }
    }

    fn problem(&mut self, kind: ProblemKind, loc: Loc) {
        self.problems.push(Problem::new(kind, loc));
    }

    fn board_problem(&mut self, e: impl std::fmt::Debug, loc: Loc) {
        self.problem(ProblemKind::Board(format!("{e:?}")), loc);
    }

    /// A name as bound: `inner` inside the definition calls being expanded, `a.b.inner`.
    fn path(&self, name: &str) -> String {
        if self.scope.is_empty() {
            name.to_owned()
        } else {
            format!("{}.{name}", self.scope.join("."))
        }
    }

    /// Whether `path` is taken, or differs from a name in use only by case.
    fn clash(&self, path: &str) -> Option<ProblemKind> {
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

    /// The names of the sheets, views and dimensions drawn so far: one
    /// namespace with everything else (Law 10).
    fn drawing_names(&self) -> Vec<&str> {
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
        sheets.chain(views).chain(dims).collect()
    }

    fn finish(&mut self) {
        if let Some(open) = self.open.take() {
            if !open.broken {
                self.problem(ProblemKind::UnclosedSketch(open.name.clone()), open.loc);
            }
            self.record_errored(&open);
        }
        self.resolve_interfaces();
        if self.mode == Mode::Check {
            self.queries = self.list_queries();
        }
    }

    /// What fills a hole of a kind: a literal of its unit, the words whose
    /// outputs are of that kind, and for a part the words that draw one.
    fn fills(&self, kind: &str) -> Vec<String> {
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
    fn list_queries(&self) -> Vec<QueryItem> {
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

    /// Resolve every interface at the tip and check it there, once the kernel
    /// has said what the whole piece is: an interface is a claim about the
    /// finished piece, whatever cursor `expose` ran at (cad-ref-003 ruling 5).
    /// One the tip has lost is listed as lost; a size or kind the topology
    /// there is not is an error naming it.
    fn resolve_interfaces(&mut self) {
        if self.mode != Mode::Check {
            return;
        }
        let at = end(&self.board);
        let covered = self.oracle.filter(|o| at.index() <= o.nodes);
        let empty = Topology::new();
        for (id, loc) in std::mem::take(&mut self.exposed_at) {
            let Some(interface) = self.board.get(id).cloned() else {
                continue;
            };
            // one whose own nominal is `?` stays pending on it
            if matches!(self.board.resolution(id), Some(Resolution::Pending(_))) {
                continue;
            }
            let topology = covered.map_or(&empty, |o| o.topology);
            let resolution = resolve_at(&self.board, interface.reference(), at, topology);
            // until the kernel has said what the whole piece is, only an open
            // question can be answered: the tip waits on a value, or the part is tbd
            if covered.is_none() && !matches!(resolution, Resolution::Pending(_)) {
                continue;
            }
            let checked = match &resolution {
                Resolution::Resolved(set) => {
                    Some(interface.check(set, self.largest_circle(set, topology)))
                }
                Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => None,
            };
            let recorded = self.board.set_resolution(id, resolution).and_then(|()| {
                checked
                    .clone()
                    .map_or(Ok(()), |c| self.board.record_fact(id, c))
            });
            if let Err(err) = recorded {
                self.board_problem(err, loc);
                continue;
            }
            // a false claim is a defect, not a note (cad-ref-004 ruling 1)
            // and so is one that names several things (ruling 4 on cad-ref-005)
            match self.board.resolution(id) {
                Some(Resolution::Lost(_)) => self.problem(
                    ProblemKind::InterfaceLost {
                        interface: interface.name().to_owned(),
                        detail: self.board.describe_interface(id),
                    },
                    loc,
                ),
                Some(Resolution::Ambiguous(_)) => self.problem(
                    ProblemKind::InterfaceAmbiguous {
                        interface: interface.name().to_owned(),
                        detail: self.board.describe_interface(id),
                    },
                    loc,
                ),
                Some(Resolution::Resolved(_) | Resolution::Pending(_)) | None => {}
            }
            if let Some(Err(m)) = checked {
                self.problem(
                    ProblemKind::InterfaceMismatch {
                        interface: interface.name().to_owned(),
                        kind: interface.kind().name(),
                        expected: m.expected,
                        found: m.found,
                    },
                    loc,
                );
            }
        }
    }

    /// Note a sketch that errored, with the code of its first problem.
    fn record_errored(&mut self, open: &Open) {
        if self.mode != Mode::Check || open.name.is_empty() {
            return;
        }
        let first = self.problems[open.problems_from.min(self.problems.len())..]
            .iter()
            .find(|p| p.is_error());
        if let Some(p) = first {
            self.errored.push(ErroredSketch {
                name: open.name.clone(),
                code: p.kind.code(),
                loc: open.loc,
            });
        }
    }

    fn run(&mut self, toks: &[Token]) {
        let mut i = 0;
        while i < toks.len() {
            let t = &toks[i];
            match &t.kind {
                TokenKind::Comment(_) => i += 1,
                TokenKind::Text(text) => {
                    self.problem(ProblemKind::StrayText(text.clone()), t.loc);
                    i += 1;
                }
                TokenKind::Literal(l) => {
                    self.stack.push(Slot {
                        ty: l.ty(),
                        value: l.value.map_or(Value::Pending(t.loc), Value::Num),
                    });
                    i += 1;
                }
                TokenKind::BareNumber => {
                    self.stack.push(Slot::poison(Ty::Length));
                    i += 1;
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
                    i += 1;
                }
                TokenKind::Stack(sc) => {
                    self.annotate(sc, t.loc);
                    i += 1;
                }
                TokenKind::DefStart => i = self.define(toks, i),
                TokenKind::DefEnd => {
                    self.problem(ProblemKind::StrayDefinitionEnd, t.loc);
                    i += 1;
                }
                TokenKind::Word(_) => i = self.word(toks, i),
            }
        }
    }

    // ---- stack ------------------------------------------------------------

    fn pop(&mut self, ty: Ty) -> Option<Slot> {
        if let Some(s) = self.stack.pop() {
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
    fn pop_args(&mut self, word: &str, params: &[Param], loc: Loc) -> Option<Vec<Slot>> {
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

    fn push_outputs(&mut self, sig: &Signature, values: Option<Vec<Value>>) {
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

    fn word(&mut self, toks: &[Token], i: usize) -> usize {
        let TokenKind::Word(w) = &toks[i].kind else {
            return i + 1;
        };
        let loc = toks[i].loc;
        let lex = self.lex;
        let entry = lex.get(w);
        let def = if entry.is_none() {
            self.defs.get(w).cloned()
        } else {
            None
        };
        // The word reads ahead: its name operand, then its named values. They
        // belong to it, and nothing is carried to the word after (ruled 2026-10-19).
        let mut j = i + 1;
        let mut name = None;
        if entry.is_some_and(|e| e.takes_name)
            && let Some(Token {
                kind: TokenKind::Word(n),
                loc: name_loc,
            }) = toks.get(j)
        {
            name = Some((n.clone(), *name_loc));
            j += 1;
        }
        // or the file it reads, in quotes (`part "housing.cad"`)
        if entry.is_some_and(|e| e.takes_file)
            && let Some(Token {
                kind: TokenKind::Text(f),
                loc: file_loc,
            }) = toks.get(j)
        {
            name = Some((f.clone(), *file_loc));
            j += 1;
        }
        let mut named = Vec::new();
        while let Some(Token {
            kind: TokenKind::Named(key),
            loc: key_loc,
        }) = toks.get(j)
        {
            // as many literals as an envelope takes: two or three
            let several = entry.is_some_and(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .any(|p| p.label == *key && matches!(p.ty, Ty::Envelope | Ty::Point3))
            });
            if several {
                let mut k = j + 1;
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
                    k += 1;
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
                ) = (toks.get(j + 1), toks.get(j + 2))
            {
                named.push(Named {
                    key: key.clone(),
                    value: NamedValue::Turn(axis.clone(), *angle),
                    loc: key_loc.through(*l),
                });
                j += 3;
                continue;
            }
            let pair = entry.is_some_and(|e| {
                e.signature
                    .named
                    .iter()
                    .chain(&e.optional)
                    .any(|p| p.label == *key && p.ty == Ty::Position)
            });
            let value = match (toks.get(j + 1), toks.get(j + 2)) {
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
            if let Some((value, value_loc)) = value {
                named.push(Named {
                    key: key.clone(),
                    value,
                    loc: key_loc.through(value_loc),
                });
                j += 3;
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
                let mut k = j + 1;
                let mut given = Vec::new();
                while let Some(Token {
                    kind: TokenKind::Word(n),
                    loc: l,
                }) = toks.get(k)
                    && names.contains(&n.as_str())
                {
                    given.push((n.clone(), *l));
                    k += 1;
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
            let value = match toks.get(j + 1) {
                Some(Token {
                    kind: TokenKind::Word(n),
                    loc: l,
                }) if key == "as"
                    || entry.is_some_and(|e| {
                        e.signature.named.iter().chain(&e.optional).any(|p| {
                            p.label == *key
                                && (p.ty.names().is_some() || matches!(p.ty, Ty::Path | Ty::Plane))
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
                Some(_) | None => None,
            };
            match value {
                Some((value, value_loc)) => {
                    named.push(Named {
                        key: key.clone(),
                        value,
                        loc: key_loc.through(value_loc),
                    });
                    j += 2;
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
                    j += 1;
                }
            }
        }
        if let Some(entry) = entry {
            self.exec(entry, loc, &named, name);
        } else if let Some(def) = def {
            self.call(&def, loc, &named);
        } else if let Some(slot) = self.names.get(&self.path(w)).cloned() {
            self.validate_named(w, (&[], &[]), false, &named, loc);
            self.stack.push(slot);
            self.last = None;
        } else {
            self.problem(ProblemKind::UnknownWord(w.clone()), loc);
        }
        j
    }

    /// Check the named values given to a word against what it declares.
    /// `labels`: the word also takes an optional `:as <name>`.
    fn validate_named(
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
                        if !matches!(n.as_str(), "x" | "y" | "z") && self.datum_axis(n).is_none() {
                            self.problem(problem(NamedWhy::NotAnAxis(n.clone())), g.loc);
                        }
                    }
                    (NamedValue::Name(n), Ty::Corner) => {
                        if FrameOrigin::parse(n).is_none() {
                            self.problem(problem(NamedWhy::NotACorner(n.clone())), g.loc);
                        }
                    }
                    (NamedValue::Name(n), Ty::Plane) => {
                        if self.datum_plane(n).is_none() {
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
                    (NamedValue::Pair(a, b), Ty::Position) => {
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
                        | Ty::ExportFormat),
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
                    (NamedValue::Name(_), ty) => self.problem(
                        problem(NamedWhy::Wrong {
                            expected: ty,
                            found: Ty::Axis,
                        }),
                        g.loc,
                    ),
                    // read only as far as the words are among its names
                    (NamedValue::Names(_), Ty::Projections) => {}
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

    fn exec(&mut self, e: &Entry, loc: Loc, named: &[Named], name: Option<(String, Loc)>) {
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
            e.also.iter().position(|alt| fits(alt)).or_else(|| {
                self.stack.last().and_then(|top| {
                    e.also
                        .iter()
                        .position(|alt| alt.last().is_some_and(|p| p.ty == top.ty))
                })
            })
        };
        let e = match alt {
            Some(i) => {
                also = Entry {
                    signature: Signature {
                        inputs: e.also[i].clone(),
                        outputs: e
                            .also_outputs
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| e.signature.outputs.clone()),
                        ..e.signature.clone()
                    },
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
            && let Some(w) = e.binds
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
        let outputs = match (ok, args) {
            (true, Some(args)) => self.effect(e, &args, loc, name, label, named),
            (false, Some(_)) | (true | false, None) => None,
        };
        if outputs.is_none() {
            match e.op {
                // what follows a failed profile or sketch belongs to it
                Op::Rect | Op::Circle => {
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
                | Op::PushOrigin
                | Op::MakePoint
                | Op::Through
                | Op::Linear
                | Op::Polar
                | Op::ToDepth
                | Op::UpTo
                | Op::AxisThrough
                | Op::PlaneAt
                | Op::MidPlane
                | Op::Expose
                | Op::Tbd
                | Op::Part
                | Op::Instance
                | Op::Place
                | Op::Sheet
                | Op::View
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

    /// A face a word works on: not refused, made at the tip if the word draws on it, and,
    /// once the kernel has resolved it, one planar face.
    fn check_face(&mut self, e: &Entry, face: RefId, loc: Loc, at_tip: bool) -> bool {
        if let Some(why) = self.board.ref_refusal(face) {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(face),
                    why,
                    detail: self.board.describe_resolution(face),
                },
                loc,
            );
            return false;
        }
        let now = end(&self.board);
        if at_tip
            && self
                .board
                .get(face)
                .map(Reference::at)
                .is_some_and(|made| self.board.tip(made) != self.board.tip(now))
        {
            self.problem(
                ProblemKind::StaleReference {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(face),
                },
                loc,
            );
            return false;
        }
        if let Some(Resolution::Resolved(set)) = self.board.resolution(face) {
            let detail = match set.faces() {
                [only] => match only.surface {
                    Surface::Plane { .. } => None,
                    Surface::Cylinder { .. } | Surface::Other => {
                        Some("it is not planar".to_owned())
                    }
                },
                many => Some(format!("it resolved to {} faces", many.len())),
            };
            if let Some(detail) = detail {
                self.problem(
                    ProblemKind::NotOnePlanarFace {
                        word: e.name.clone(),
                        reference: self.board.describe_ref(face),
                        detail,
                    },
                    loc,
                );
                return false;
            }
        }
        true
    }

    /// The frame a face gives a sketch, once the kernel has shaped the face:
    /// `None` until then. The facts are the shapes the oracle reported.
    fn frame_of(&self, face: RefId, from: FrameOrigin) -> Result<Option<Frame>, NoFrame> {
        let (Some(Resolution::Resolved(set)), Some(oracle)) =
            (self.board.resolution(face), self.oracle)
        else {
            return Ok(None);
        };
        let shape = self
            .board
            .label(set.base())
            .and_then(|l| oracle.topology.shape(l));
        match (set.faces(), shape) {
            ([only], Some(shape)) => face_frame(only, shape, from).map(Some),
            _ => Ok(None),
        }
    }

    /// The refusal of a dress-up's edges operand, if it is Ambiguous or Lost.
    fn refused_edges(&self, e: &Entry) -> Option<ProblemKind> {
        let n = self.stack.len();
        let edges = self.stack.get(n.checked_sub(e.signature.inputs.len())?)?;
        let reference = edges.value.edges()?;
        let why = self.board.ref_refusal(reference)?;
        Some(ProblemKind::ReferenceRefused {
            word: e.name.clone(),
            reference: self.board.describe_ref(reference),
            why,
            detail: self.board.describe_resolution(reference),
        })
    }

    /// A call of a definition: its body runs here. One that makes sketches or
    /// features is called `:as <name>`, and what it makes is `<name>.<inner>`.
    fn call(&mut self, def: &Rc<Definition>, loc: Loc, named: &[Named]) {
        self.validate_named(&def.name, (&[], &[]), def.labelled, named, loc);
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
            self.placeholders += 1;
            label = Some(format!("_{}", self.placeholders));
        }
        self.labelled |= def.labelled;
        let scoped = label.is_some();
        if let Some(n) = label {
            self.scope.push(n);
        }
        self.depth += 1;
        self.run(&def.body);
        self.depth -= 1;
        if scoped {
            self.scope.pop();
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

    fn annotate(&mut self, sc: &StackComment, loc: Loc) {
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
    fn positive(&mut self, word: &str, operand: &'static str, slot: &Slot, loc: Loc) -> bool {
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
    fn effect(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        name: Option<(String, Loc)>,
        label: Option<String>,
        named: &[Named],
    ) -> Option<Vec<Value>> {
        match e.op {
            Op::PushPlane(plane) => Some(vec![Value::Plane(plane)]),
            Op::OpenSketch => {
                if let Some(open) = &self.open {
                    let n = open.name.clone();
                    self.problem(ProblemKind::SketchOpen(n), loc);
                    return None;
                }
                let Some((name, name_loc)) = name else {
                    self.problem(
                        ProblemKind::NameMissing {
                            word: e.name.clone(),
                        },
                        loc,
                    );
                    self.open_broken(String::new(), loc);
                    return None;
                };
                let path = self.path(&name);
                if self.lex.get(&name).is_some() || self.defs.contains_key(&name) {
                    self.open_broken(path, name_loc);
                    self.problem(ProblemKind::ReservedName(name), name_loc);
                    return None;
                }
                if let Some(clash) = self.clash(&path) {
                    self.open_broken(path.clone(), name_loc);
                    self.problem(clash, name_loc);
                    return None;
                }
                // on a face: it must be one planar face, made at the tip; its frame
                // is the face's, from its centre or the corner `:from` states
                let datum = args[0].value.datum();
                if let Some(d) = datum
                    && let Some(why) = self.board.datum_refusal(d)
                {
                    let face = self.board.get(d).and_then(Datum::from)?;
                    self.problem(
                        ProblemKind::ReferenceRefused {
                            word: e.name.clone(),
                            reference: self.board.describe_ref(face),
                            why,
                            detail: self.board.describe_resolution(face),
                        },
                        loc,
                    );
                    self.open_broken(path, name_loc);
                    return None;
                }
                // on a datum plane, the face it was made from is what the sketch waits on
                let support = args[0]
                    .value
                    .faces()
                    .or_else(|| datum.and_then(|d| self.board.get(d).and_then(Datum::from)));
                let from = named_name(named, "from").and_then(FrameOrigin::parse);
                let frame = match (support, datum) {
                    (_, Some(d)) => self.board.datum_frame(d),
                    (support, None) => match support {
                        Some(face) => {
                            if !self.check_face(e, face, loc, true) {
                                self.open_broken(path, name_loc);
                                return None;
                            }
                            match self.frame_of(face, from.unwrap_or(FrameOrigin::Centre)) {
                                Ok(frame) => frame,
                                Err(why) => {
                                    let detail = match why {
                                        NoFrame::NotPlanar => "it is not planar".to_owned(),
                                        NoFrame::NoSuchCorner(c) => {
                                            format!("it has no {} corner", c.name())
                                        }
                                    };
                                    self.problem(
                                        ProblemKind::NotOnePlanarFace {
                                            word: e.name.clone(),
                                            reference: self.board.describe_ref(face),
                                            detail,
                                        },
                                        loc,
                                    );
                                    self.open_broken(path, name_loc);
                                    return None;
                                }
                            }
                        }
                        None => {
                            if from.is_some() {
                                // a plane has no corners: its frame is its own
                                self.problem(
                                    ProblemKind::NamedValue {
                                        word: e.name.clone(),
                                        key: "from".to_owned(),
                                        why: NamedWhy::Unknown,
                                    },
                                    loc,
                                );
                            }
                            Some(Frame::xy(0.0))
                        }
                    },
                };
                self.labelled = true;
                self.open = Some(Open {
                    name: path,
                    loc: name_loc,
                    dof: SketchDof::default(),
                    profiles: Vec::new(),
                    parents: Vec::new(),
                    offset: named_num(named, "at"),
                    broken: false,
                    problems_from: self.problems.len(),
                    support,
                    frame,
                    hole_centre: None,
                    hole: named_hole(named)
                        .map(|(key, ty, at)| {
                            let sketch = self.path(&name);
                            (
                                Query {
                                    missing: format!("the `:{key}` of sketch `{sketch}`"),
                                    node: sketch,
                                    kind: ty.name(),
                                },
                                at,
                            )
                        })
                        .or_else(|| match datum.and_then(|d| self.board.resolution(d)) {
                            Some(Resolution::Pending(q)) => Some((q.clone(), loc)),
                            Some(
                                Resolution::Resolved(_)
                                | Resolution::Ambiguous(_)
                                | Resolution::Lost(_),
                            )
                            | None => None,
                        }),
                });
                Some(vec![Value::OpenSketch])
            }
            Op::CloseSketch => {
                if self.open.is_none() {
                    self.problem(
                        ProblemKind::NoOpenSketch {
                            word: e.name.clone(),
                        },
                        loc,
                    );
                    return None;
                }
                if matches!(args[0].value, Value::Sketch(_)) {
                    self.problem(ProblemKind::SketchClosed, loc);
                    return None;
                }
                let open = self.open.take()?;
                if open.broken {
                    self.record_errored(&open);
                    if !open.name.is_empty() {
                        self.names
                            .entry(open.name)
                            .or_insert_with(|| Slot::poison(Ty::Sketch));
                    }
                    return Some(Vec::new());
                }
                if open.profiles.is_empty() {
                    self.problem(ProblemKind::EmptySketch(open.name), loc);
                    return None;
                }
                let value = match self.mode {
                    Mode::Infer => Value::Unknown,
                    Mode::Check => Value::Sketch(self.put_sketch(&open, loc)?),
                };
                self.names.insert(
                    open.name,
                    Slot {
                        ty: Ty::Sketch,
                        value,
                    },
                );
                Some(Vec::new())
            }
            Op::Rect => {
                self.note_hole(e, args, &["corner", "width", "height"]);
                let w = self.positive(&e.name, "width", &args[1], loc);
                let h = self.positive(&e.name, "height", &args[2], loc);
                if !(w && h) {
                    return None;
                }
                let at = args[0].value.point();
                let centre = args[0].value.centre();
                let geom = match (at, centre, args[1].value.num(), args[2].value.num()) {
                    (Some(at), _, Some(w), Some(h)) => Some(Profile::rect(at, w, h)),
                    (None, Some(face), Some(w), Some(h)) => Some(Profile::rect_at(face, w, h)),
                    _ => None,
                };
                let at_origin = centre.is_none() && at.is_none_or(|(x, y)| x == 0.0 && y == 0.0);
                self.profile(e, loc, ProfileShape::Polygon { sides: 4 }, geom, |d| {
                    rect_dof(d, at_origin)
                })
            }
            Op::Circle => {
                self.note_hole(e, args, &["centre", "diameter"]);
                if args[1].value.hole().is_some()
                    && let Some(open) = self.open.as_mut()
                    && open.hole_centre.is_none()
                {
                    open.hole_centre = match (args[0].value.point(), args[0].value.centre()) {
                        (Some((x, y)), _) => Some(HoleCentre::At(x, y)),
                        (None, Some(face)) => Some(HoleCentre::Of(face)),
                        (None, None) => None,
                    };
                }
                if !self.positive(&e.name, "diameter", &args[1], loc) {
                    return None;
                }
                let at = args[0].value.point();
                let centre = args[0].value.centre();
                let geom = match (at, centre, args[1].value.num()) {
                    (Some(at), _, Some(d)) => Some(Profile::circle(at, d)),
                    (None, Some(face), Some(d)) => Some(Profile::circle_about(face, d)),
                    _ => None,
                };
                let at_origin = centre.is_none() && at.is_none_or(|(x, y)| x == 0.0 && y == 0.0);
                self.profile(e, loc, ProfileShape::Circle, geom, |d| {
                    circle_dof(d, at_origin)
                })
            }
            Op::Pad => {
                if !self.positive(&e.name, "length", &args[1], loc) {
                    return None;
                }
                let reach = match args[1].value.hole() {
                    Some(at) => Reach::Pending("length", at),
                    None => Reach::Pad(args[1].value.num()),
                };
                self.feature(e, loc, FeatureKind::Pad, label, &args[0], reach)
            }
            Op::Pocket => {
                if args[1].value.is_poison() {
                    return Some(vec![Value::Poison]);
                }
                let reach = match args[1].value.hole() {
                    Some(at) => Reach::Pending("depth", at),
                    None => Reach::Pocket(args[1].value.terminator()),
                };
                self.feature(e, loc, FeatureKind::Pocket, label, &args[0], reach)
            }
            Op::Linear => self.pattern(e, false, label, args, named, loc),
            Op::Polar => self.pattern(e, true, label, args, named, loc),
            Op::ToDepth => {
                if !self.positive(&e.name, "depth", &args[0], loc) {
                    return None;
                }
                Some(vec![match args[0].value.num() {
                    Some(d) => Value::Terminator(Terminator::Depth(d)),
                    None if args[0].value.is_poison() => Value::Poison,
                    None => args[0].value.hole().map_or(Value::Unknown, Value::Pending),
                }])
            }
            Op::UpTo => {
                if self.mode == Mode::Infer {
                    return Some(vec![Value::Unknown]);
                }
                if args[0].value.is_poison() {
                    return Some(vec![Value::Poison]);
                }
                let Some(face) = args[0].value.faces() else {
                    return Some(vec![Value::Unknown]);
                };
                if !self.check_face(e, face, loc, true) {
                    return None;
                }
                Some(vec![Value::Terminator(Terminator::UpTo(face))])
            }
            Op::PushOrigin => Some(vec![Value::Point(0.0, 0.0)]),
            Op::MakePoint => Some(vec![match (args[0].value.num(), args[1].value.num()) {
                (Some(x), Some(y)) => Value::Point(x, y),
                _ if args.iter().any(|a| a.value.is_poison()) => Value::Poison,
                // a point with a coordinate not given is a point not given
                _ => match args.iter().find_map(|a| a.value.hole()) {
                    Some(at) => Value::Pending(at),
                    None => Value::Unknown,
                },
            }]),
            Op::Through => Some(vec![Value::Terminator(Terminator::Through)]),
            Op::AxisThrough => self.datum(e, DatumKind::Axis, args, label, loc),
            Op::PlaneAt | Op::MidPlane => self.datum(e, DatumKind::Plane, args, label, loc),
            Op::Expose => self.expose(e, args, named, label, loc),
            Op::Tbd => self.tbd(e, name, named, label, loc),
            Op::Part => self.part(e, name, label, loc),
            Op::Instance => self.instance(e, args, label, loc),
            Op::Place => self.place(args, named, loc),
            Op::Sheet => self.sheet(e, named, label, loc),
            Op::View => self.view(e, args, named, label, loc),
            Op::Views => self.views(e, args, named, label, loc),
            Op::SectionView => self.section_view(e, args, named, label, loc),
            Op::Dimension => self.dimension(e, args, named, label, loc),
            Op::Export => self.export(args, named, loc),
            Op::Select(sel) => self.select(e, sel, args, loc),
            Op::CentreOf => {
                if self.mode == Mode::Infer {
                    return Some(vec![Value::Unknown]);
                }
                if args.iter().any(|a| a.value.is_poison()) {
                    return Some(vec![Value::Poison]);
                }
                let Some(face) = args[0].value.faces() else {
                    return Some(vec![Value::Unknown]);
                };
                if !self.check_face(e, face, loc, false) {
                    return None;
                }
                Some(vec![Value::Centre(face)])
            }
            Op::Fillet => self.local(e, FeatureKind::Fillet, label, args, loc),
            Op::Chamfer => self.local(e, FeatureKind::Chamfer, label, args, loc),
        }
    }

    /// A fillet or chamfer: the solid is the one the edges belong to, which must
    /// be the tip; the size is the number written.
    fn local(
        &mut self,
        e: &Entry,
        kind: FeatureKind,
        label: Option<String>,
        args: &[Slot],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let operand = match kind {
            FeatureKind::Chamfer => "size",
            FeatureKind::Fillet
            | FeatureKind::Pad
            | FeatureKind::Pocket
            | FeatureKind::Revolve
            | FeatureKind::Loft
            | FeatureKind::Sweep
            | FeatureKind::Hole
            | FeatureKind::Pattern
            | FeatureKind::Mirror => "radius",
        };
        if !self.positive(&e.name, operand, &args[1], loc) {
            return None;
        }
        self.labelled = true;
        let bind = label.as_ref().map(|n| self.path(n));
        if let Some(path) = &bind
            && let Some(clash) = self.clash(path)
        {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Unknown,
                    },
                );
            }
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let Some(reference) = args[0].value.edges() else {
            return Some(vec![Value::Unknown]);
        };
        if let Some(why) = self.board.ref_refusal(reference) {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(reference),
                    why,
                    detail: self.board.describe_resolution(reference),
                },
                loc,
            );
            return None;
        }
        // the edges were found in the shape of the tip as it was; they are only
        // good for the tip as it is
        let at = end(&self.board);
        let made_at = self.board.get(reference).map(Reference::at)?;
        if self.board.tip(made_at) != self.board.tip(at) {
            self.problem(
                ProblemKind::StaleReference {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(reference),
                },
                loc,
            );
            return None;
        }
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        if let Some(clash) = self.clash(&name) {
            let problem = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(problem, loc);
            return None;
        }
        let tip = self.board.tip(at);
        let id = self.board.add_feature(name.clone(), kind);
        let linked = tip
            .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
            .and_then(|()| self.board.link(EdgeKind::ReferencesEdge, id, reference))
            .and_then(|()| {
                args[1]
                    .value
                    .num()
                    .map_or(Ok(()), |by| self.board.set_dress_footprint(id, by))
            });
        if let Err(err) = linked {
            self.board_problem(err, loc);
            return None;
        }
        if let Some(at) = args[1].value.hole() {
            let what = if kind == FeatureKind::Fillet {
                "radius"
            } else {
                "size"
            };
            if !self.hold(
                id,
                format!("the {what} of {} `{name}`", e.name),
                Ty::Length,
                at,
            ) {
                return None;
            }
        }
        self.settle(id, &name, e, loc)?;
        if self.board.blocked_by(id).is_some() {
            self.program.complete = false;
        } else {
            self.program.items.push(Item::Feature(FeatureItem {
                label: name,
                kind,
                profile: String::new(),
                length: args[1].value.num(),
                edges: Some(reference),
                up_to: None,
                pattern: None,
            }));
        }
        if let Some(path) = bind {
            self.names.insert(
                path,
                Slot {
                    ty: Ty::Solid,
                    value: Value::Solid(id),
                },
            );
        }
        Some(vec![Value::Solid(id)])
    }

    /// Whether a step that waits on a `?` is predicted all the same: the
    /// ledger carries the number symbolically (cad-ref-004 ruling 2). Its own
    /// number: where its delta does not depend on it (a pad's length, a
    /// fillet's radius, a chamfer's size, a cut's depth while a bound keeps it
    /// blind), and nothing above it waits. Past another's number: its own
    /// delta is as written, and what it meets was judged where the bound
    /// leaves the number's step (a cut's crossings are in the postcondition; a
    /// dress-up's edges must be clear of every cut it is made after). Anything
    /// the board cannot carry needs the value; never a guess.
    fn carries(&self, id: NodeId, op: &Op) -> bool {
        let kind = if matches!(op, Op::Pad) {
            FeatureKind::Pad
        } else if matches!(op, Op::Pocket) {
            FeatureKind::Pocket
        } else if matches!(op, Op::Fillet) {
            FeatureKind::Fillet
        } else if matches!(op, Op::Chamfer) {
            FeatureKind::Chamfer
        } else if matches!(op, Op::Linear | Op::Polar) {
            FeatureKind::Pattern
        } else {
            return false;
        };
        match (self.board.pending(id), self.board.blocked_upstream(id)) {
            (Some(q), None) => {
                let Some(n) = Number::of_kind(q.kind) else {
                    return false;
                };
                let bounded = || self.bounds.iter().any(|(m, _)| *m == id);
                !kind.depends_on(n)
                    && match kind {
                        FeatureKind::Pad | FeatureKind::Fillet | FeatureKind::Chamfer => true,
                        FeatureKind::Pocket | FeatureKind::Hole => bounded(),
                        FeatureKind::Pattern
                        | FeatureKind::Revolve
                        | FeatureKind::Loft
                        | FeatureKind::Sweep
                        | FeatureKind::Mirror => false,
                    }
            }
            (None, Some(_)) => match kind {
                FeatureKind::Fillet | FeatureKind::Chamfer => self.board.crossing(id).is_none(),
                FeatureKind::Pad
                | FeatureKind::Pocket
                | FeatureKind::Hole
                | FeatureKind::Pattern
                | FeatureKind::Revolve
                | FeatureKind::Loft
                | FeatureKind::Sweep
                | FeatureKind::Mirror => true,
            },
            (Some(_), Some(_)) | (None, None) => false,
        }
    }

    /// Record what the board predicts a new feature makes, or that it cannot;
    /// or, where the kernel has already said, take its word.
    fn settle(&mut self, id: NodeId, name: &str, e: &Entry, loc: Loc) -> Option<()> {
        // A feature that waits on a `?` (Law 12) is an open question: the
        // ledger carries the value symbolically where the delta does not depend
        // on it (a pad's length, a fillet's radius, a chamfer's size, with
        // nothing upstream waiting), and otherwise the step needs the value.
        // Either way it is listed by its query, not warned about.
        if self.board.blocked_by(id).is_some() {
            let state = match self.board.postcondition(id) {
                Ok(facts) if self.carries(id, &e.op) => FeatureState::Built(facts),
                Ok(_) | Err(_) => FeatureState::Unpredicted(Gap::NeedsValue),
            };
            if let Err(err) = self.board.record_build(id, state) {
                self.board_problem(err, loc);
                return None;
            }
            return Some(());
        }
        match self.board.postcondition(id) {
            Ok(facts) => {
                if let Err(err) = self.board.record_build(id, FeatureState::Built(facts)) {
                    self.board_problem(err, loc);
                    return None;
                }
            }
            Err(_) if self.known.contains_key(name) => {
                // the kernel has said what this made: the board takes its word
                if let Some(facts) = self.known.get(name).copied() {
                    if let Err(err) = self.board.record_build(id, FeatureState::Built(facts)) {
                        self.board_problem(err, loc);
                        return None;
                    }
                    self.settled.push(name.to_owned());
                }
            }
            Err(gap) => {
                self.unpredicted += 1;
                if let Err(err) = self.board.record_build(id, FeatureState::Unpredicted(gap)) {
                    self.board_problem(err, loc);
                    return None;
                }
                let crossing = if matches!(gap, Gap::NeedsRehearsal(_)) {
                    self.board
                        .crossing(id)
                        .and_then(|c| self.board.label(c))
                        .map(str::to_owned)
                } else {
                    None
                };
                self.problem(
                    ProblemKind::Unpredicted {
                        word: e.name.clone(),
                        gap,
                        crossing,
                    },
                    loc,
                );
            }
        }
        Some(())
    }

    /// A reference word: record what is asked of which feature, and push a
    /// handle to it. The kernel resolves it later; a reference that earlier
    /// resolved to several candidates, or to none, is not consumed.
    fn select(&mut self, e: &Entry, sel: Select, args: &[Slot], loc: Loc) -> Option<Vec<Value>> {
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let Some(arg) = args.first() else {
            return Some(vec![Value::Unknown]);
        };
        // of a projection group: the item that draws that side
        if arg.ty == Ty::Views {
            return Some(vec![self.group_item(sel, &arg.value, loc)]);
        }
        let inner = match sel {
            Select::EdgesOf => arg.value.faces(),
            Select::Filter(_) => arg.value.edges(),
            Select::TopOf
            | Select::BottomOf
            | Select::SidesOf
            | Select::Around
            | Select::WallsOf
            | Select::Facing(_) => None,
        };
        if let Some(inner) = inner
            && let Some(why) = self.board.ref_refusal(inner)
        {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(inner),
                    why,
                    detail: self.board.describe_resolution(inner),
                },
                loc,
            );
            return None;
        }
        let expr = match (sel, arg.value.solid(), inner) {
            (Select::TopOf, Some(f), _) => RefExpr::TopOf(f),
            (Select::BottomOf, Some(f), _) => RefExpr::BottomOf(f),
            (Select::SidesOf, Some(f), _) => RefExpr::SidesOf(f),
            (Select::Around, Some(f), _) => RefExpr::Around(f),
            (Select::Facing(side), Some(f), _) => RefExpr::Facing(f, side),
            (Select::WallsOf, Some(f), _) => RefExpr::WallsOf(f),
            (Select::EdgesOf, _, Some(r)) => RefExpr::EdgesOf(r),
            (Select::Filter(o), _, Some(r)) => RefExpr::Filter(r, o),
            // the operand has no value to refer to (an unknown stand-in)
            (
                Select::TopOf
                | Select::BottomOf
                | Select::SidesOf
                | Select::Around
                | Select::WallsOf
                | Select::Facing(_)
                | Select::EdgesOf
                | Select::Filter(_),
                _,
                _,
            ) => return Some(vec![Value::Unknown]),
        };
        let at = end(&self.board);
        match self.board.add(Reference::new(expr, at)) {
            Ok(id) => {
                // what it names waits on a value (Law 12): so does it, whatever
                // the kernel has drawn
                let waits = match expr {
                    RefExpr::TopOf(f)
                    | RefExpr::BottomOf(f)
                    | RefExpr::SidesOf(f)
                    | RefExpr::Around(f)
                    | RefExpr::WallsOf(f)
                    | RefExpr::Facing(f, _) => self.board.blocked_by(f),
                    RefExpr::EdgesOf(r) | RefExpr::Filter(r, _) => match self.board.resolution(r) {
                        Some(Resolution::Pending(q)) => Some(q.clone()),
                        Some(
                            Resolution::Resolved(_)
                            | Resolution::Ambiguous(_)
                            | Resolution::Lost(_),
                        )
                        | None => None,
                    },
                    RefExpr::Tbd(_) => None,
                };
                if let Some(q) = waits {
                    if let Err(err) = self.board.set_resolution(id, Resolution::Pending(q)) {
                        self.board_problem(err, loc);
                        return None;
                    }
                } else if let Some(o) = self.oracle
                    && let Some(base) = self.board.resolves_at(id)
                    && base.index() <= o.nodes
                {
                    let resolution = resolve_at(&self.board, id, base, o.topology);
                    if let Err(err) = self.board.set_resolution(id, resolution) {
                        self.board_problem(err, loc);
                        return None;
                    }
                }
                Some(vec![match expr.kind() {
                    TopologyKind::Face => Value::Faces(id),
                    TopologyKind::Vertex
                    | TopologyKind::Edge
                    | TopologyKind::Wire
                    | TopologyKind::Shell
                    | TopologyKind::Solid
                    | TopologyKind::Compound => Value::Edges(id),
                }])
            }
            Err(BoardError::NotASweep(n)) | Err(BoardError::NotACut(n)) => {
                let expected = match sel {
                    Select::Around => "a pocket or a hole",
                    Select::WallsOf => "a pocket or a hole, or a pattern of one",
                    Select::TopOf
                    | Select::BottomOf
                    | Select::SidesOf
                    | Select::Facing(_)
                    | Select::EdgesOf
                    | Select::Filter(_) => "a pad",
                };
                self.problem(
                    ProblemKind::RefersTo {
                        word: e.name.clone(),
                        name: self.board.label(n).unwrap_or("?").to_owned(),
                        expected,
                    },
                    loc,
                );
                None
            }
            Err(BoardError::StaleReference(r)) => {
                self.problem(
                    ProblemKind::StaleReference {
                        word: e.name.clone(),
                        reference: self.board.describe_ref(r),
                    },
                    loc,
                );
                None
            }
            Err(err) => {
                self.board_problem(err, loc);
                None
            }
        }
    }

    /// Open a sketch that swallows what follows it, after its `sketch` was refused.
    fn open_broken(&mut self, name: String, loc: Loc) {
        if self.open.is_none() {
            self.open = Some(Open {
                name,
                loc,
                dof: SketchDof::default(),
                profiles: Vec::new(),
                parents: Vec::new(),
                offset: None,
                hole: None,
                hole_centre: None,
                broken: true,
                problems_from: self.problems.len(),
                support: None,
                frame: None,
            });
        }
    }

    /// Add a profile to the open sketch: its geometry and constraints. The
    /// first is the outline; each later one is a hole, strictly inside it and
    /// apart from the other holes (islands are an explicit gap, Law 8).
    /// Put a query on the board: `node` holds a value given as `?` at `at`.
    fn hold(&mut self, node: NodeId, missing: String, ty: Ty, at: Loc) -> bool {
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

    /// A profile word given a `?`: the open sketch holds the first such hole,
    /// named by what it is (`the diameter of circle 1 in sketch `centre``).
    fn note_hole(&mut self, e: &Entry, args: &[Slot], what: &[&str]) {
        let Some((i, at)) = args
            .iter()
            .enumerate()
            .find_map(|(i, a)| a.value.hole().map(|at| (i, at)))
        else {
            return;
        };
        let Some(open) = self.open.as_mut() else {
            return;
        };
        if open.hole.is_none() {
            open.hole = Some((
                Query {
                    node: open.name.clone(),
                    missing: format!(
                        "the {} of {} {} in sketch `{}`",
                        what.get(i).copied().unwrap_or("value"),
                        e.name,
                        open.profiles.len() + 1,
                        open.name
                    ),
                    kind: args[i].ty.name(),
                },
                at,
            ));
        }
    }

    fn profile(
        &mut self,
        e: &Entry,
        loc: Loc,
        shape: ProfileShape,
        geom: Option<Profile>,
        dof: impl FnOnce(SketchDof) -> Result<SketchDof, Unsupported>,
    ) -> Option<Vec<Value>> {
        let Some(open) = self.open.as_ref() else {
            self.problem(
                ProblemKind::NoOpenSketch {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        // where it goes among the profiles so far: a new outline, or a hole in one.
        // A profile placed by the centre of a face has no place to compare until
        // the kernel has shaped it: it is taken as a hole in the first outline,
        // and lowering looks again.
        let known: Option<Vec<Profile>> = open.profiles.iter().map(|(_, g)| *g).collect();
        let parent = match (geom, known) {
            (Some(g), Some(placed))
                if g.centre_of.is_none() && placed.iter().all(|p| p.centre_of.is_none()) =>
            {
                match g.place(&placed, &open.parents) {
                    Ok(parent) => parent,
                    Err(Misplaced) => {
                        self.problem(ProblemKind::ProfilesOverlap, loc);
                        return None;
                    }
                }
            }
            _ => (!open.profiles.is_empty()).then_some(0),
        };
        match dof(open.dof) {
            Ok(d) => {
                if let Some(open) = self.open.as_mut() {
                    open.dof = d;
                    open.profiles.push((shape, geom));
                    open.parents.push(parent);
                }
                Some(Vec::new())
            }
            Err(Unsupported(kind)) => {
                self.problem(ProblemKind::Unsupported(kind), loc);
                None
            }
        }
    }

    /// A closed sketch goes on the board, predicted solved by its DoF ledger.
    fn put_sketch(&mut self, open: &Open, loc: Loc) -> Option<NodeId> {
        let label = open.name.clone();
        if self.board.find(&label).is_some() {
            self.problem(ProblemKind::NameTaken(label), loc);
            return None;
        }
        let id = self.board.add_sketch(label.clone(), open.dof);
        // a `?` in it is a query on the board; what it is drawn on or about, it waits on
        let mut done = match &open.hole {
            Some((query, at)) => {
                self.hole_locs.push((id, *at));
                self.board.record_fact(id, NodeFact::Pending(query.clone()))
            }
            None => Ok(()),
        };
        let placed_by = open.support.into_iter().chain(
            open.profiles
                .iter()
                .filter_map(|(_, g)| g.and_then(|p| p.centre_of)),
        );
        for r in placed_by.collect::<Vec<_>>() {
            done = done.and_then(|()| self.board.link(EdgeKind::ReferencesFace, id, r));
        }
        for ((shape, _), parent) in open.profiles.iter().zip(&open.parents) {
            done = done.and_then(|()| {
                self.board.record_fact(
                    id,
                    NodeFact::Profile {
                        shape: *shape,
                        hole_in: *parent,
                    },
                )
            });
        }
        let done = done.and_then(|()| self.board.record_solve(id, open.dof.remaining()));
        // the axis of a circle whose diameter waits on a value: where a
        // dimension waiting on it is drawn
        if open.hole.is_some()
            && let (Some(frame), Some(lift)) = (open.frame, open.offset)
        {
            let frame = frame.lifted(lift);
            let centre = match open.hole_centre {
                Some(HoleCentre::At(x, y)) => Some(frame.point(x, y)),
                Some(HoleCentre::Of(face)) => self
                    .frame_of(face, FrameOrigin::Centre)
                    .ok()
                    .flatten()
                    .map(|f| f.origin()),
                None => None,
            };
            if let Some(point) = centre {
                self.hole_axes.push((label.clone(), point, frame.n()));
            }
        }
        // where it lies: its face's frame (or the plane's), lifted by `:at`
        let done = match (open.frame, open.offset) {
            (Some(frame), Some(at)) => done.and_then(|()| {
                self.board
                    .record_fact(id, NodeFact::Frame(frame.lifted(at)))
            }),
            _ => done,
        };
        match done {
            Ok(()) => {
                let profiles: Option<Vec<Profile>> =
                    open.profiles.iter().map(|(_, g)| *g).collect();
                // a circle whose diameter is the `?`, its place known and the
                // rest of the sketch given: what bounds the diameter is asked of it
                if let (Some((q, _)), Some(centre), Some(offset)) =
                    (&open.hole, open.hole_centre, open.offset)
                    && q.kind == Ty::Diameter.name()
                {
                    let held: Option<Vec<Profile>> = open
                        .profiles
                        .iter()
                        .map(|(_, g)| match (g, centre) {
                            (Some(g), _) => Some(*g),
                            (None, HoleCentre::At(x, y)) => Some(Profile::circle((x, y), 0.0)),
                            (None, HoleCentre::Of(face)) => Some(Profile::circle_about(face, 0.0)),
                        })
                        .collect();
                    let unknowns = open.profiles.iter().filter(|(_, g)| g.is_none()).count();
                    if let (Some(profiles), 1) = (held, unknowns) {
                        self.held_sketches.push((
                            id,
                            SketchItem {
                                label: label.clone(),
                                offset,
                                profiles,
                                parents: open.parents.clone(),
                                support: open.support,
                            },
                        ));
                    }
                }
                match (open.offset, profiles) {
                    _ if open.hole.is_some() => self.program.complete = false,
                    (Some(offset), Some(profiles)) => {
                        self.program.items.push(Item::Sketch(SketchItem {
                            label: label.clone(),
                            offset,
                            profiles,
                            parents: open.parents.clone(),
                            support: open.support,
                        }));
                    }
                    _ => self.program.complete = false,
                }
                self.sketch_labels.insert(id, label);
                Some(id)
            }
            Err(e) => {
                self.board_problem(e, loc);
                None
            }
        }
    }

    /// The sketch a pad or pocket was given, if it is free and fully constrained.
    fn free_sketch(&mut self, slot: &Slot, loc: Loc) -> Option<NodeId> {
        match &slot.value {
            Value::Sketch(id) => match self.board.sketch_state(*id, end(&self.board)) {
                Some(SketchState::FullyConstrained) => Some(*id),
                other @ (Some(
                    SketchState::Declared
                    | SketchState::Solved { .. }
                    | SketchState::RedundantOrDegenerate { .. }
                    | SketchState::Consumed,
                )
                | None) => {
                    self.problem(ProblemKind::SketchNotFree { state: other }, loc);
                    None
                }
            },
            Value::OpenSketch => {
                self.problem(ProblemKind::SketchStillOpen, loc);
                None
            }
            Value::Num(_)
            | Value::Point(..)
            | Value::Terminator(_)
            | Value::Plane(_)
            | Value::Faces(_)
            | Value::Edges(_)
            | Value::Centre(_)
            | Value::Solid(_)
            | Value::Datum(_)
            | Value::Interface(_)
            | Value::Part(_)
            | Value::Instance(_)
            | Value::Sheet(_)
            | Value::View(_)
            | Value::Views(_)
            | Value::Pending(_)
            | Value::Unknown
            | Value::Poison => None,
        }
    }

    /// The one pad the history rests on, and its outline: what a pocket or a
    /// pattern is judged against. `None` where there is more than one pad, or
    /// where a number is the kernel's (a face, the centre of a face).
    fn base_pad(&self) -> Option<BasePad> {
        // the pads written: lowered, with their length, or held on a `?` length
        let lowered = self.program.items.iter().filter_map(|i| match i {
            Item::Feature(f) if f.kind == FeatureKind::Pad => {
                Some((f.profile.as_str(), f.length, None))
            }
            Item::Feature(_) | Item::Sketch(_) => None,
        });
        let held = self
            .held_pads
            .iter()
            .map(|(n, profile)| (profile.as_str(), None, Some(*n)));
        let mut pads = lowered.chain(held);
        let (Some((profile, length, held)), None) = (pads.next(), pads.next()) else {
            return None;
        };
        let base = self.sketch_item(profile)?;
        if held.is_none() && length.is_none() {
            return None;
        }
        if base.support.is_some() || base.profiles.iter().any(|p| p.centre_of.is_some()) {
            return None;
        }
        let outlines = base
            .profiles
            .iter()
            .zip(&base.parents)
            .filter_map(|(p, parent)| parent.is_none().then_some(*p))
            .collect();
        Some(BasePad {
            bottom: base.offset,
            top: length.map(|l| base.offset + l),
            outlines,
            held,
        })
    }

    fn sketch_item(&self, label: &str) -> Option<&crate::program::SketchItem> {
        self.program.items.iter().find_map(|i| match i {
            Item::Sketch(s) if s.label == label => Some(s),
            Item::Sketch(_) | Item::Feature(_) => None,
        })
    }

    /// A sketch's profiles where they lie in its frame: a profile placed by the
    /// centre of a face is placed there once the kernel has shaped the face.
    fn profiles_in_frame(&self, sketch: &SketchItem, frame: Frame) -> Option<Vec<Profile>> {
        sketch
            .profiles
            .iter()
            .map(|p| match p.centre_of {
                None => Some(*p),
                Some(r) => match self.board.resolution(r)? {
                    Resolution::Resolved(set) => match set.faces() {
                        [face] => Some(Profile {
                            at: frame.local(face.centre),
                            centre_of: None,
                            ..*p
                        }),
                        _ => None,
                    },
                    Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => None,
                },
            })
            .collect()
    }

    /// A sketch's outlines (not its holes) where they lie, with its frame.
    fn outlines_of(&self, label: &str) -> Option<(Frame, Vec<Profile>)> {
        let sketch = self.sketch_item(label)?;
        let frame = self.board.find(label).and_then(|id| self.board.frame(id))?;
        let profiles = self.profiles_in_frame(sketch, frame)?;
        Some((
            frame,
            profiles
                .into_iter()
                .zip(&sketch.parents)
                .filter(|(_, parent)| parent.is_none())
                .map(|(p, _)| p)
                .collect(),
        ))
    }

    /// The footprint of a pocket by `sketch`, as far as the numbers say.
    fn pocket_footprint(
        &self,
        sketch: NodeId,
        terminator: Option<Terminator>,
    ) -> Option<Footprint> {
        let depth = match terminator? {
            Terminator::Through => None,
            Terminator::Depth(d) => Some(d),
            Terminator::UpTo(_) => return None,
        };
        let (frame, outlines) = self.outlines_of(self.sketch_labels.get(&sketch)?)?;
        footprint(frame, &outlines, depth)
    }

    /// The footprint of a pattern: every copy, to the depth of the pocket it repeats.
    fn pattern_footprint(&self, source: &str, count: u32, kind: &PatternKind) -> Option<Footprint> {
        let (frame, set) = self.placed(source)?;
        let centre = self.turn_centre(kind, frame)?;
        let all: Vec<Profile> = copies(&set, count, kind, centre)?
            .into_iter()
            .flatten()
            .collect();
        // the pocket at the root of the patterns: its depth, or through
        let mut root = source.to_owned();
        let pocket = loop {
            let item = self.program.items.iter().find_map(|i| match i {
                Item::Feature(f) if f.label == root => Some(f),
                Item::Feature(_) | Item::Sketch(_) => None,
            })?;
            match &item.pattern {
                Some(p) => root = p.source.clone(),
                None => break item,
            }
        };
        if pocket.up_to.is_some() {
            return None;
        }
        footprint(frame, &all, pocket.length)
    }

    /// Where the profiles of a pocket, or of the copies a pattern makes of it, lie
    /// in the frame of the pocket's sketch; `None` where a place is the kernel's.
    fn placed(&self, label: &str) -> Option<(Frame, Vec<Profile>)> {
        let item = self.program.items.iter().find_map(|i| match i {
            Item::Feature(f) if f.label == label => Some(f),
            Item::Feature(_) | Item::Sketch(_) => None,
        })?;
        match (&item.pattern, item.kind) {
            (Some(p), FeatureKind::Pattern) => {
                let (frame, source) = self.placed(&p.source)?;
                let centre = self.turn_centre(&p.kind, frame)?;
                Some((
                    frame,
                    copies(&source, p.count, &p.kind, centre)?
                        .into_iter()
                        .flatten()
                        .collect(),
                ))
            }
            (None, FeatureKind::Pocket) => {
                let sketch = self.sketch_item(&item.profile)?;
                let frame = self
                    .board
                    .find(&item.profile)
                    .and_then(|id| self.board.frame(id))?;
                let mut out = Vec::new();
                for (p, parent) in sketch.profiles.iter().zip(&sketch.parents) {
                    if p.centre_of.is_some() {
                        return None;
                    }
                    if parent.is_none() {
                        out.push(*p);
                    }
                }
                Some((frame, out))
            }
            _ => None,
        }
    }

    /// Whether the copies of a pattern lie apart from each other and from what it
    /// repeats, and inside the face they enter: then each is the source's delta again.
    fn copies_are_disjoint(&self, source: &str, count: u32, kind: &PatternKind) -> bool {
        let (Some(pad), Some((frame, set))) = (self.base_pad(), self.placed(source)) else {
            return false;
        };
        let Some(copies) = self
            .turn_centre(kind, frame)
            .and_then(|centre| copies(&set, count, kind, centre))
        else {
            return false;
        };
        let all: Vec<Profile> = copies.into_iter().flatten().collect();
        let apart = all
            .iter()
            .enumerate()
            .all(|(i, a)| all[i + 1..].iter().all(|b| a.apart(*b)));
        apart && pad.inside(frame, &all).is_some()
    }

    /// The point of a sketch drawn in `frame` a turn is about: its origin, or
    /// where a datum axis parallel to its normal passes through it. `None` for
    /// an axis that is not resolved, or not square to the sketch.
    fn turn_centre(&self, kind: &PatternKind, frame: Frame) -> Option<(f64, f64)> {
        match kind {
            PatternKind::Linear { .. } | PatternKind::Polar { about: None } => Some((0.0, 0.0)),
            PatternKind::Polar { about: Some(label) } => {
                let d = self
                    .board
                    .iter::<DatumId>()
                    .into_iter()
                    .find(|d| self.board.get(*d).map(Datum::name) == Some(label.as_str()))?;
                let axis = self.board.datum_frame(d)?;
                let along = axis.n()[0] * frame.n()[0]
                    + axis.n()[1] * frame.n()[1]
                    + axis.n()[2] * frame.n()[2];
                ((along.abs() - 1.0).abs() <= 1e-9).then(|| frame.local(axis.origin()))
            }
        }
    }

    /// The diameter of the largest circle bounding a resolved face, from the
    /// shape the oracle reported: what a shoulder is sized by.
    fn largest_circle(&self, set: &ElementSet, topology: &Topology) -> Option<f64> {
        let [face] = set.faces() else {
            return None;
        };
        let shape = self
            .board
            .label(set.base())
            .and_then(|l| topology.shape(l))?;
        shape
            .edges
            .iter()
            .filter(|e| e.faces.contains(&face.name))
            .filter_map(|e| match e.curve {
                cad_board::api::Curve::Circle { radius, .. } => Some(2.0 * radius),
                cad_board::api::Curve::Line { .. } | cad_board::api::Curve::Other => None,
            })
            .reduce(f64::max)
    }

    /// `expose`: an interface of the part, named by `:as`, resolving to the faces
    /// or edges it is given. Its kind says what else it needs: a diameter for
    /// a bore, journal, shoulder or bolt circle; a hole's fit class for a bore
    /// and a shaft's for a journal; how many holes and on what centres for a
    /// bolt circle. Once the reference has resolved, the topology is checked
    /// against the kind and the size: a mismatch is an error naming the interface.
    fn expose(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let name = self.path(&label);
        if let Some(clash) = self.clash(&name) {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            self.names.insert(
                name,
                Slot {
                    ty: Ty::Interface,
                    value: Value::Unknown,
                },
            );
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        // a placeholder part is offered as a whole: pending wherever it is
        // asked; a made part's interfaces are its own file's
        let tbd = args[0].value.part();
        if tbd.is_some_and(|p| self.board.get(p).is_some_and(|p| !p.is_tbd())) {
            self.problem(
                ProblemKind::NotAPartWord {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        }
        let reference = match tbd {
            Some(part) => match self
                .board
                .add(Reference::new(RefExpr::Tbd(part), end(&self.board)))
            {
                Ok(r) => r,
                Err(err) => {
                    self.board_problem(err, loc);
                    return None;
                }
            },
            None => match args[0].value.faces().or_else(|| args[0].value.edges()) {
                Some(r) => r,
                None => return Some(vec![Value::Unknown]),
            },
        };
        if let Some(why) = self.board.ref_refusal(reference) {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(reference),
                    why,
                    detail: self.board.describe_resolution(reference),
                },
                loc,
            );
            return None;
        }
        // the kind was checked with the named values; what it needs is checked here
        let kind = named_name(named, "kind").and_then(InterfaceKind::parse)?;
        let fit = named_name(named, "fit").and_then(Fit::parse);
        let nominal = named.iter().find_map(|n| match &n.value {
            NamedValue::Lit(l) if n.key == "nominal" => Some(*l),
            NamedValue::Lit(_)
            | NamedValue::Name(_)
            | NamedValue::Pair(..)
            | NamedValue::Names(_)
            | NamedValue::Text(_)
            | NamedValue::Lits(_)
            | NamedValue::Turn(..)
            | NamedValue::Skip => None,
        });
        let named_problem = |key: &str, why: NamedWhy| ProblemKind::NamedValue {
            word: e.name.clone(),
            key: key.to_owned(),
            why,
        };
        let mut wrong = Vec::new();
        match (kind.sized(), nominal) {
            (true, None) => wrong.push(named_problem("nominal", NamedWhy::Missing)),
            (true, Some(l)) if l.ty() != Ty::Diameter => wrong.push(named_problem(
                "nominal",
                NamedWhy::Wrong {
                    expected: Ty::Diameter,
                    found: l.ty(),
                },
            )),
            (false, Some(_)) => wrong.push(named_problem("nominal", NamedWhy::Unknown)),
            (true, Some(_)) | (false, None) => {}
        }
        // what each kind takes, beyond its size and fit; a tbd part, its kind and nominal only
        let (needs, may): (&[&str], &[&str]) = match kind {
            _ if tbd.is_some() => (&[], &[]),
            InterfaceKind::BoltCircle => (&["count", "pcd"], &["at"]),
            InterfaceKind::BoltPattern => (&["count", "across", "by"], &[]),
            InterfaceKind::Journal
            | InterfaceKind::Bore
            | InterfaceKind::Shoulder
            | InterfaceKind::Face => (&[], &[]),
        };
        for key in needs {
            if !named.iter().any(|n| n.key == *key) {
                wrong.push(named_problem(key, NamedWhy::Missing));
            }
        }
        if tbd.is_some() {
            for key in ["fit", "count", "pcd", "at", "across", "by"] {
                if named.iter().any(|n| n.key == key) {
                    wrong.push(named_problem(key, NamedWhy::NotForTbd));
                }
            }
        }
        for key in ["count", "pcd", "at", "across", "by"] {
            if tbd.is_none()
                && !needs.contains(&key)
                && !may.contains(&key)
                && named.iter().any(|n| n.key == key)
            {
                wrong.push(named_problem(key, NamedWhy::Unknown));
            }
        }
        if let Some(f) = fit {
            let fits = match kind {
                InterfaceKind::Bore => f.for_hole(),
                InterfaceKind::Journal => !f.for_hole(),
                InterfaceKind::Shoulder
                | InterfaceKind::BoltCircle
                | InterfaceKind::BoltPattern
                | InterfaceKind::Face => false,
            };
            if !fits {
                wrong.push(ProblemKind::FitNotForKind {
                    interface: name.clone(),
                    kind: kind.name(),
                    fit: f.class(),
                });
            }
        }
        if !wrong.is_empty() {
            for w in wrong {
                self.problem(w, loc);
            }
            return None;
        }
        // a nominal, a pitch circle and a pattern's spacings are sizes
        let sizes = [
            ("nominal", nominal.and_then(|l| l.value)),
            ("pcd", named_num(named, "pcd")),
            ("across", named_num(named, "across")),
            ("by", named_num(named, "by")),
        ];
        let mut refused = false;
        for (operand, v) in sizes {
            if v.is_some_and(|v| v <= 0.0) {
                self.problem(
                    ProblemKind::NotAMagnitude {
                        word: e.name.clone(),
                        operand,
                    },
                    loc,
                );
                refused = true;
            }
        }
        if refused {
            return None;
        }
        let count = named_num(named, "count").map(|c| c as u32);
        let layout = match kind {
            InterfaceKind::BoltCircle => {
                count
                    .zip(named_num(named, "pcd"))
                    .map(|(count, pcd)| Layout::Circle {
                        count,
                        pcd,
                        at: named_num(named, "at"),
                    })
            }
            InterfaceKind::BoltPattern => count
                .zip(named_num(named, "across").zip(named_num(named, "by")))
                .map(|(count, (across, by))| Layout::Pattern { count, across, by }),
            InterfaceKind::Journal
            | InterfaceKind::Bore
            | InterfaceKind::Shoulder
            | InterfaceKind::Face => None,
        };
        let interface = Interface::new(
            name.clone(),
            kind,
            reference,
            nominal.and_then(|l| l.value),
            fit,
            layout,
        );
        let id = match self.board.add(interface) {
            Ok(id) => id,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        self.exposed_at.push((id, loc));
        // a value given as `?` (its nominal, a pitch circle, an angle) leaves the
        // interface an open question (Law 12)
        if let Some((key, ty, at)) = named_hole(named) {
            let query = Query {
                node: name.clone(),
                missing: format!("the `:{key}` of interface `{name}`"),
                kind: ty.name(),
            };
            self.extra_queries.push((query.clone(), at));
            if let Err(err) = self.board.set_resolution(id, Resolution::Pending(query)) {
                self.board_problem(err, loc);
                return None;
            }
        }
        self.names.insert(
            name,
            Slot {
                ty: Ty::Interface,
                value: Value::Interface(id),
            },
        );
        Some(vec![Value::Interface(id)])
    }

    /// `tbd part :as <name>`: a placeholder part (Law 12) on the board, a name
    /// and nothing else; it may expose interfaces by kind and nominal, and is
    /// pending wherever a reference into it would resolve.
    /// A label a drawing word requires (`:as`), as a path, or the problem
    /// reported for want of one or for a clash.
    fn drawing_label(&mut self, e: &Entry, label: Option<String>, loc: Loc) -> Option<String> {
        self.labelled = true;
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        Some(path)
    }

    /// `sheet`: a drawing sheet of a size, named.
    fn sheet(
        &mut self,
        e: &Entry,
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let value = match (
            self.mode,
            named_name(named, "size").and_then(SheetSize::parse),
        ) {
            (Mode::Infer, _) | (Mode::Check, None) => Value::Unknown,
            (Mode::Check, Some(size)) => {
                let title_block = TitleBlock {
                    title: named_text(named, "title"),
                    number: named_text(named, "number"),
                    drawn_by: named_text(named, "drawn-by"),
                };
                let made = self.board.add(Sheet::new(path.clone(), size));
                match made.and_then(|id| self.board.record_fact(id, title_block).map(|()| id)) {
                    Ok(id) => Value::Sheet(id),
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                }
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Sheet,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `view`: the finished part, as seen from one side, on a sheet.
    fn view(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let made = match self.mode {
            Mode::Infer => None,
            Mode::Check => {
                let solid = args[0].value.solid();
                let sheet = args[1].value.sheet();
                let from = named_name(named, "from").and_then(Projection::parse);
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                match (solid, sheet, from, scale, at) {
                    (Some(solid), Some(sheet), Some(from), Some(scale), Some((x, y))) => {
                        let view = View::new(path.clone(), sheet, solid, from, scale, [x, y]);
                        match self.board.add(view) {
                            Ok(id) => Some(id),
                            Err(err) => {
                                self.board_problem(err, loc);
                                return None;
                            }
                        }
                    }
                    _ => None,
                }
            }
        };
        let value = made.map_or(Value::Unknown, Value::View);
        self.names.insert(
            path,
            Slot {
                ty: Ty::View,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `views`: the finished part on a sheet as a third-angle projection
    /// group, an item for each side named, the first the anchor.
    fn views(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let made = match self.mode {
            Mode::Infer => None,
            Mode::Check => {
                let solid = args[0].value.solid();
                let sheet = args[1].value.sheet();
                let from: Option<Vec<Projection>> = named_names(named, "from")
                    .map(|ns| ns.iter().filter_map(|n| Projection::parse(n)).collect());
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                match (solid, sheet, from, scale, at) {
                    (Some(solid), Some(sheet), Some(from), Some(scale), Some((x, y))) => {
                        if let Some(detail) = group_refusal(&from) {
                            self.problem(
                                ProblemKind::ViewGroup {
                                    group: path,
                                    detail,
                                },
                                loc,
                            );
                            return None;
                        }
                        match self.board.add_view_group(
                            path.clone(),
                            sheet,
                            solid,
                            &from,
                            scale,
                            [x, y],
                        ) {
                            Ok(id) => Some(id),
                            Err(err) => {
                                self.board_problem(err, loc);
                                return None;
                            }
                        }
                    }
                    _ => None,
                }
            }
        };
        let value = made.map_or(Value::Unknown, Value::Views);
        self.names.insert(
            path,
            Slot {
                ty: Ty::Views,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `front-of`, `top-of`, `right-of` a projection group: the item that
    /// draws that side, or the problem that it has none.
    fn group_item(&mut self, sel: Select, group: &Value, loc: Loc) -> Value {
        let Value::Views(id) = group else {
            return Value::Unknown;
        };
        let side = match sel {
            Select::Facing(cad_board::api::Side::Front) => Projection::Front,
            Select::TopOf => Projection::Top,
            Select::Facing(cad_board::api::Side::Right) => Projection::Right,
            Select::BottomOf
            | Select::SidesOf
            | Select::EdgesOf
            | Select::Filter(_)
            | Select::Around
            | Select::Facing(cad_board::api::Side::Back | cad_board::api::Side::Left)
            | Select::WallsOf => return Value::Poison,
        };
        match self.board.group_item(*id, side) {
            Some(v) => Value::View(v),
            None => {
                let group = self
                    .board
                    .get(*id)
                    .map(|g| g.name().to_owned())
                    .unwrap_or_default();
                self.problem(
                    ProblemKind::ViewGroup {
                        detail: format!("it draws no {} view", side.name()),
                        group,
                    },
                    loc,
                );
                Value::Poison
            }
        }
    }

    /// `section-view`: the view cut on a datum plane, seen from a side of it,
    /// square on. The plane is placed once its face is: until then the
    /// section is on the board without it, and is drawn once it is known.
    fn section_view(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let made = match self.mode {
            Mode::Infer => None,
            Mode::Check => {
                let base = args[0].value.view();
                let through = named_name(named, "through").and_then(|n| self.datum_plane(n));
                let side = named_name(named, "from").and_then(cad_board::api::SectionSide::parse);
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                match (base, through, side, scale, at) {
                    (Some(base), Some(plane), Some(side), Some(scale), Some((x, y))) => {
                        let placed = match self.board.resolution(plane) {
                            Some(Resolution::Resolved(f)) => Some((f.origin(), f.n())),
                            Some(Resolution::Ambiguous(_) | Resolution::Lost(_)) => {
                                let detail =
                                    self.board.get(plane).and_then(Datum::from).map_or_else(
                                        || "its plane did not resolve".to_owned(),
                                        |f| self.board.describe_resolution(f),
                                    );
                                self.problem(
                                    ProblemKind::SectionPlane {
                                        section: path,
                                        detail: format!("its plane is not placed: {detail}"),
                                    },
                                    loc,
                                );
                                return None;
                            }
                            Some(Resolution::Pending(_)) | None => None,
                        };
                        match self.board.add_section_view(
                            path.clone(),
                            base,
                            placed,
                            side,
                            scale,
                            [x, y],
                        ) {
                            Ok(id) => Some(id),
                            Err(BoardError::SectionNotSquare { .. }) => {
                                self.problem(
                                    ProblemKind::SectionPlane {
                                        section: path,
                                        detail: format!(
                                            "seen from the {} of its view it is not seen square on: the plane's normal does not run the way it looks",
                                            side.name()
                                        ),
                                    },
                                    loc,
                                );
                                return None;
                            }
                            Err(err) => {
                                self.board_problem(err, loc);
                                return None;
                            }
                        }
                    }
                    _ => None,
                }
            }
        };
        let value = made.map_or(Value::Unknown, Value::View);
        self.names.insert(
            path,
            Slot {
                ty: Ty::View,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `dimension`: what a reference names, as a view shows it. The reference
    /// is resolved on the solid as any is; once the kernel has drawn the view
    /// it is resolved again, in the view, and a dimension that is Ambiguous or
    /// Lost there, or that its kind cannot be drawn on, is refused.
    fn dimension(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        if self.mode == Mode::Infer || args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![]);
        }
        let (Some(reference), Some(view)) = (
            args[0].value.faces().or_else(|| args[0].value.edges()),
            args[1].value.view(),
        ) else {
            return Some(vec![]);
        };
        if let Some(why) = self.board.ref_refusal(reference) {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(reference),
                    why,
                    detail: self.board.describe_resolution(reference),
                },
                loc,
            );
            return None;
        }
        let kind = named_name(named, "kind").and_then(DimensionKind::parse)?;
        let side = named_name(named, "on").and_then(DimensionSide::parse);
        // a side is an end of the lines a dimension across or up is drawn between
        if let Some(side) = side
            && !side.suits(kind)
        {
            self.problem(
                ProblemKind::Unmeasurable {
                    dimension: path,
                    kind: kind.name(),
                    why: Unmeasurable::SideNotAlongTheLines,
                },
                loc,
            );
            return None;
        }
        let measure = Measure { kind, side };
        let offset = named_pair(named, "offset");
        let id = match self
            .board
            .add(Dimension::new(path, view, measure, offset, reference))
        {
            Ok(id) => id,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        self.resolve_dimension(id, loc);
        Some(vec![])
    }

    /// `export`: the sheet written out, as what and where. The file's name
    /// says what it is, as the format does.
    fn export(&mut self, args: &[Slot], named: &[Named], loc: Loc) -> Option<Vec<Value>> {
        if self.mode == Mode::Infer || args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![]);
        }
        let of = match (args[0].value.sheet(), args[0].value.solid()) {
            (Some(sheet), _) => Exported::Sheet(sheet),
            (None, Some(solid)) => Exported::Solid(solid),
            (None, None) => return Some(vec![]),
        };
        let (Some(format), Some(path)) = (
            named_name(named, "as").and_then(ExportFormat::parse),
            named_name(named, "to"),
        ) else {
            return Some(vec![]);
        };
        if path_refusal(path).is_some() {
            return None;
        }
        // a sheet is a drawing, a solid a model: each written as its kind is
        if format.of_a_solid() != matches!(of, Exported::Solid(_)) {
            self.problem(
                ProblemKind::ExportPath {
                    path: path.to_owned(),
                    why: format!(
                        "a sheet is written as dxf, svg or pdf, a solid as step, stl or fcstd, and this is a {} written as {}",
                        if matches!(of, Exported::Solid(_)) { "solid" } else { "sheet" },
                        format.name()
                    ),
                },
                loc,
            );
            return None;
        }
        // named for its format, as the format is spelt in any case (`.FCStd`)
        if !path
            .to_lowercase()
            .ends_with(&format!(".{}", format.name()))
        {
            self.problem(
                ProblemKind::ExportPath {
                    path: path.to_owned(),
                    why: format!(
                        "a file written as {} is named `.{}`",
                        format.name(),
                        format.name()
                    ),
                },
                loc,
            );
            return None;
        }
        if let Err(err) = self.board.add(Export::new(of, format, path)) {
            self.board_problem(err, loc);
            return None;
        }
        Some(vec![])
    }

    /// Resolve a dimension in its view, once the kernel has drawn the view and
    /// the reference has resolved on the solid.
    fn resolve_dimension(&mut self, id: DimensionId, loc: Loc) {
        let Some(d) = self.board.get(id).cloned() else {
            return;
        };
        // a dimension on what waits on a value waits on it too (Law 12): it is
        // listed under the query, and drawn with `?` where the board knows
        if let Some(Resolution::Pending(q)) = self.board.resolution(d.reference()).cloned() {
            let stub = self.stub(&d, &q);
            let done = self
                .board
                .set_resolution(id, Resolution::Pending(q))
                .and_then(|()| {
                    stub.map_or(Ok(()), |at| {
                        self.board.record_fact(id, DimensionFact::Stub(at))
                    })
                });
            if let Err(err) = done {
                self.board_problem(err, loc);
            }
            return;
        }
        let Some(oracle) = self.oracle else {
            return;
        };
        let Some(view) = self.board.get(d.annotates()).cloned() else {
            return;
        };
        let Some(geometry) = oracle.views.get(view.name()) else {
            return;
        };
        if let Err(err) = self.board.record_fact(d.annotates(), geometry.clone()) {
            self.board_problem(err, loc);
            return;
        }
        let Some(Resolution::Resolved(set)) = self.board.resolution(d.reference()) else {
            return;
        };
        let Some(shape) = self
            .board
            .label(set.base())
            .and_then(|l| oracle.topology.shape(l))
        else {
            return;
        };
        let resolution = match resolve_in_view(&view, geometry, d.measure(), set, shape) {
            Ok(r) => r,
            Err(why) => {
                self.problem(
                    ProblemKind::Unmeasurable {
                        dimension: d.name().to_owned(),
                        kind: d.kind().name(),
                        why,
                    },
                    loc,
                );
                return;
            }
        };
        let detail = match &resolution {
            Resolution::Resolved(_) | Resolution::Pending(_) => None,
            Resolution::Ambiguous(c) => Some(format!(
                "it can be read {} ways in view `{}`: several of the view's edges, or several of the solid's at one depth, lie where it projects",
                c.as_slice().len(),
                view.name()
            )),
            Resolution::Lost(_) => Some(format!(
                "it is lost in view `{}`: it projects onto no edge the view draws (hidden, or seen end-on)",
                view.name()
            )),
        };
        if let Err(err) = self.board.set_resolution(id, resolution) {
            self.board_problem(err, loc);
            return;
        }
        if let Some(detail) = detail {
            self.problem(
                ProblemKind::DimensionNotInView {
                    dimension: d.name().to_owned(),
                    reference: self.board.describe_ref(d.reference()),
                    detail,
                },
                loc,
            );
        }
    }

    /// Where a dimension waiting on `q` is drawn in its view, once the
    /// kernel has drawn the view: on the axis of the circle whose diameter is
    /// the value waited on, from where the solid as built begins along it to
    /// where it ends, in the view's coordinates. None where the board does not
    /// know the axis, or the view sees it end-on (both points one place).
    fn stub(&mut self, d: &cad_board::api::Dimension, q: &Query) -> Option<[[f64; 2]; 2]> {
        let oracle = self.oracle?;
        let view = self.board.get(d.annotates())?.clone();
        let geometry = oracle.views.get(view.name())?;
        self.board
            .record_fact(d.annotates(), geometry.clone())
            .ok()?;
        let &(_, point, axis) = self.hole_axes.iter().find(|(n, _, _)| *n == q.node)?;
        // the solid as built so far: the last shape the kernel reported
        let shape = self
            .board
            .names()
            .into_iter()
            .rev()
            .find_map(|l| oracle.topology.shape(l))?;
        let dot = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let sub = |a: Vec3, b: Vec3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let ts = shape
            .vertices
            .iter()
            .map(|v| dot(sub(v.point, point), axis));
        let (t0, t1) = ts.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| {
            (lo.min(t), hi.max(t))
        });
        if t0 > t1 {
            return None;
        }
        let (x, y, c) = (view.x_direction(), view.y_direction(), geometry.centre);
        let at = |t: f64| {
            let q = [
                point[0] + axis[0] * t,
                point[1] + axis[1] * t,
                point[2] + axis[2] * t,
            ];
            [dot(sub(q, c), x), dot(sub(q, c), y)]
        };
        let (a, b) = (at(t0), at(t1));
        let tol = 1e-7 / view.scale();
        ((a[0] - b[0]).abs() > tol || (a[1] - b[1]).abs() > tol).then_some([a, b])
    }

    fn tbd(
        &mut self,
        e: &Entry,
        name: Option<(String, Loc)>,
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        match name {
            Some((n, _)) if n == "part" => {}
            Some((given, at)) => {
                self.problem(
                    ProblemKind::NotAPlaceholder {
                        word: e.name.clone(),
                        given,
                    },
                    at,
                );
                return None;
            }
            None => {
                self.problem(
                    ProblemKind::NameMissing {
                        word: e.name.clone(),
                    },
                    loc,
                );
                return None;
            }
        }
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        let value = match self.mode {
            Mode::Infer => Value::Unknown,
            Mode::Check => {
                let id = match self
                    .board
                    .add(Part::tbd(path.clone(), named_envelope(named, "envelope")))
                {
                    Ok(id) => id,
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                };
                self.extra_queries.push((
                    Query {
                        node: path.clone(),
                        missing: format!("the part itself: `{path}` is tbd"),
                        kind: Ty::Part.name(),
                    },
                    loc,
                ));
                Value::Part(id)
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Part,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `part "<file>" :as <name>`: a part made in a file of its own (ruling 7
    /// on cad-asm-000), on the board with the facts its own build recorded, if
    /// they are given (a check builds nothing), and never its history.
    fn part(
        &mut self,
        e: &Entry,
        file: Option<(String, Loc)>,
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        let Some((file, at)) = file else {
            self.problem(
                ProblemKind::PartFile {
                    file: String::new(),
                    why: "write the file it is made in after it, in quotes: `part \"housing.cad\" :as housing`".to_owned(),
                },
                loc,
            );
            return None;
        };
        if let Some(why) = part_file_refusal(&file) {
            self.problem(ProblemKind::PartFile { file, why }, at);
            return None;
        }
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        let value = match self.mode {
            Mode::Infer => Value::Unknown,
            Mode::Check => {
                let id = match self.board.add(Part::made(
                    path.clone(),
                    file.clone(),
                    self.parts.get(&file).cloned(),
                )) {
                    Ok(id) => id,
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                };
                self.part_files.push(PartFile {
                    file,
                    name: path.clone(),
                    loc,
                });
                Value::Part(id)
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Part,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `instance :as <name>`: an instance of the part on the assembly
    /// (layer 8), where the part's own frame is until it is placed.
    fn instance(
        &mut self,
        e: &Entry,
        args: &[Slot],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let value = match (self.mode, args[0].value.part()) {
            (Mode::Check, Some(part)) => match self.board.add(Instance::new(path.clone(), part)) {
                Ok(id) => Value::Instance(id),
                Err(err) => {
                    self.board_problem(err, loc);
                    return None;
                }
            },
            (Mode::Check | Mode::Infer, _) => Value::Unknown,
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Instance,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `place :at x y z :rotate axis angle`: where the instance is, set
    /// explicitly (mates place instances from T3.2).
    fn place(&mut self, args: &[Slot], named: &[Named], loc: Loc) -> Option<Vec<Value>> {
        let Some(id) = args[0].value.instance() else {
            return Some(vec![args[0].value.clone()]);
        };
        // a placement not well formed was reported with the named values
        let at = named_placement(named)?;
        if let Err(err) = self.board.record_fact(id, at) {
            self.board_problem(err, loc);
            return None;
        }
        Some(vec![Value::Instance(id)])
    }

    /// The datum axis a name is bound to, if it is bound to one.
    /// The datum plane a name gives, as `:through` takes it.
    fn datum_plane(&self, name: &str) -> Option<DatumId> {
        let slot = self.names.get(&self.path(name))?;
        if slot.ty == Ty::Plane {
            slot.value.datum()
        } else {
            None
        }
    }

    fn datum_axis(&self, name: &str) -> Option<DatumId> {
        let slot = self.names.get(&self.path(name))?;
        if slot.ty == Ty::Axis {
            slot.value.datum()
        } else {
            None
        }
    }

    /// Where a datum made from a face lies: the face's frame (from its centre)
    /// lifted by `offset`, once the kernel has shaped the face; Lost with it if
    /// the face is Ambiguous or Lost (a word using it is refused with the face's Why).
    fn face_datum(&self, face: RefId, offset: f64) -> Option<Resolution<Frame>> {
        match self.board.resolution(face)? {
            Resolution::Resolved(_) => match self.frame_of(face, FrameOrigin::Centre) {
                Ok(Some(f)) => Some(Resolution::Resolved(f.lifted(offset))),
                Ok(None) => None,
                Err(_) => Some(Resolution::Lost(LostReason::KindChanged)),
            },
            Resolution::Ambiguous(_) | Resolution::Lost(_) => {
                Some(Resolution::Lost(LostReason::InputNotResolved))
            }
            // the face waits on a value: so does the datum made from it
            Resolution::Pending(q) => Some(Resolution::Pending(q.clone())),
        }
    }

    /// Where the plane midway between two faces lies, once the kernel has
    /// shaped them: the first face's frame lifted half way to the second
    /// along its normal. The faces must be parallel; waiting on either, it
    /// waits; Lost with either.
    fn mid_datum(&self, a: RefId, b: RefId) -> Result<Option<Resolution<Frame>>, String> {
        match (self.face_datum(a, 0.0), self.face_datum(b, 0.0)) {
            (Some(Resolution::Resolved(fa)), Some(Resolution::Resolved(fb))) => {
                let (n, m) = (fa.n(), fb.n());
                let c = n[0] * m[0] + n[1] * m[1] + n[2] * m[2];
                if (c.abs() - 1.0).abs() > 1e-9 {
                    return Err("the two faces are not parallel".to_owned());
                }
                let (o, p) = (fa.origin(), fb.origin());
                let gap = (p[0] - o[0]) * n[0] + (p[1] - o[1]) * n[1] + (p[2] - o[2]) * n[2];
                Ok(Some(Resolution::Resolved(fa.lifted(gap / 2.0))))
            }
            (Some(Resolution::Pending(q)), _) | (_, Some(Resolution::Pending(q))) => {
                Ok(Some(Resolution::Pending(q)))
            }
            (Some(Resolution::Ambiguous(_) | Resolution::Lost(_)), _)
            | (_, Some(Resolution::Ambiguous(_) | Resolution::Lost(_))) => {
                Ok(Some(Resolution::Lost(LostReason::InputNotResolved)))
            }
            (None | Some(Resolution::Resolved(_)), None | Some(Resolution::Resolved(_))) => {
                Ok(None)
            }
        }
    }

    /// `axis-through` and `plane-at`: a datum on the board, named by `:as` or by
    /// its word, made from a point or a face. An axis through a point drawn
    /// with `at` outside a sketch lies on the XY plane, square to it; inside a
    /// sketch, square to the sketch's plane; through a face's centre, along the
    /// face's normal.
    fn datum(
        &mut self,
        e: &Entry,
        kind: DatumKind,
        args: &[Slot],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        if let Some(open) = &self.open {
            let sketch = open.name.clone();
            self.problem(
                ProblemKind::DatumInSketch {
                    word: e.name.clone(),
                    sketch,
                },
                loc,
            );
            return None;
        }
        let ty = match kind {
            DatumKind::Plane => Ty::Plane,
            DatumKind::Axis | DatumKind::Origin | DatumKind::CoordinateSystem => Ty::Axis,
        };
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        if let Some(clash) = self.clash(&name) {
            let problem = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(problem, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            self.names.insert(
                name,
                Slot {
                    ty,
                    value: Value::Unknown,
                },
            );
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        // a number given as `?`: the datum is placed once it is given (Law 12)
        let hole = args.iter().enumerate().find_map(|(i, a)| {
            a.value.hole().map(|at| {
                let what = match (kind, i) {
                    (DatumKind::Plane, _) => "offset",
                    (DatumKind::Axis | DatumKind::Origin | DatumKind::CoordinateSystem, _) => {
                        "point"
                    }
                };
                (
                    Query {
                        node: name.clone(),
                        missing: format!("the {what} of {} `{name}`", e.name),
                        kind: a.ty.name(),
                    },
                    at,
                )
            })
        });
        let (from, geometry) = if let Some((query, at)) = hole {
            self.extra_queries.push((query.clone(), at));
            (
                args[0].value.faces().filter(|_| kind == DatumKind::Plane),
                Some(Resolution::Pending(query)),
            )
        } else if e.op == Op::MidPlane {
            let (Some(a), Some(b)) = (args[0].value.faces(), args[1].value.faces()) else {
                return Some(vec![Value::Unknown]);
            };
            if !self.check_face(e, a, loc, false) || !self.check_face(e, b, loc, false) {
                return None;
            }
            match self.mid_datum(a, b) {
                Ok(geometry) => (Some(a), geometry),
                Err(detail) => {
                    self.problem(
                        ProblemKind::NotAFacePair {
                            word: e.name.clone(),
                            detail,
                        },
                        loc,
                    );
                    return None;
                }
            }
        } else if kind == DatumKind::Plane {
            let (Some(face), Some(offset)) = (args[0].value.faces(), args[1].value.num()) else {
                return Some(vec![Value::Unknown]);
            };
            if !self.check_face(e, face, loc, false) {
                return None;
            }
            (Some(face), self.face_datum(face, offset))
        } else if let Some(face) = args[0].value.centre() {
            (Some(face), self.face_datum(face, 0.0))
        } else if let Some((x, y)) = args[0].value.point() {
            // no sketch is open: a point given by numbers is on the XY plane
            let plane = Frame::xy(0.0);
            (
                None,
                Some(Resolution::Resolved(plane.at(plane.point(x, y)))),
            )
        } else {
            return Some(vec![Value::Unknown]);
        };
        let at = end(&self.board);
        let id = match self.board.add(Datum::new(name.clone(), kind, at, from)) {
            Ok(id) => id,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        if let Some(g) = geometry
            && let Err(err) = self.board.set_resolution(id, g)
        {
            self.board_problem(err, loc);
            return None;
        }
        if matches!(self.board.resolution(id), Some(Resolution::Pending(_))) {
            self.program.complete = false;
        } else {
            self.program.datums.push(DatumItem {
                label: name.clone(),
                kind,
                before: self.program.items.len(),
            });
        }
        self.names.insert(
            name,
            Slot {
                ty,
                value: Value::Datum(id),
            },
        );
        Some(vec![Value::Datum(id)])
    }

    /// `linear` and `polar`: repeat a feature. The count, the spacing and the
    /// direction are named values; the feature is the solid it is given, and
    /// it must be the tip, or the copies may meet what came after it.
    fn pattern(
        &mut self,
        e: &Entry,
        polar: bool,
        label: Option<String>,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        let bind = label.as_ref().map(|n| self.path(n));
        if let Some(path) = &bind
            && let Some(clash) = self.clash(path)
        {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Unknown,
                    },
                );
            }
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let Some(source) = args[0].value.solid() else {
            return Some(vec![Value::Unknown]);
        };
        // a number given as `?`, or an axis that waits on one: the pattern is an
        // open question on the board (Law 12), and the step needs the value
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        let about = named_name(named, "about")
            .filter(|_| polar)
            .and_then(|n| self.datum_axis(n));
        let hole = named_hole(named)
            .map(|(key, ty, at)| {
                (
                    Query {
                        node: name.clone(),
                        missing: format!("the `:{key}` of {} `{name}`", e.name),
                        kind: ty.name(),
                    },
                    at,
                )
            })
            .or_else(|| match about.and_then(|d| self.board.resolution(d)) {
                Some(Resolution::Pending(q)) => Some((q.clone(), loc)),
                Some(Resolution::Resolved(_) | Resolution::Ambiguous(_) | Resolution::Lost(_))
                | None => None,
            });
        if let Some((query, at)) = hole {
            if let Some(clash) = self.clash(&name) {
                self.problem(clash, loc);
                return None;
            }
            let tip = self.board.tip(end(&self.board));
            let id = self.board.add_feature(name.clone(), FeatureKind::Pattern);
            let done = tip
                .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
                .and_then(|()| self.board.record_fact(id, NodeFact::Pending(query)));
            if let Err(err) = done {
                self.board_problem(err, loc);
                return None;
            }
            self.hole_locs.push((id, at));
            self.settle(id, &name, e, loc)?;
            self.program.complete = false;
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Solid(id),
                    },
                );
            }
            return Some(vec![Value::Solid(id)]);
        }
        // the numbers: how many, how far apart, along which axis
        let count = named_num(named, "count");
        // a whole number of copies, one or more, that a count can hold
        if let Some(c) = count
            && (c < 1.0 || c.fract() != 0.0 || c > f64::from(u32::MAX))
        {
            self.problem(
                ProblemKind::NotACount {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        }
        let spacing = named_num(named, "spacing");
        if let Some(s) = spacing
            && s <= 0.0
        {
            self.problem(
                ProblemKind::NotAMagnitude {
                    word: e.name.clone(),
                    operand: "spacing",
                },
                loc,
            );
            return None;
        }
        let key = if polar { "about" } else { "along" };
        let given = named_name(named, key);
        // a row runs along x or y; a turn is about z, or a datum axis by name
        let kind = match (polar, given, spacing) {
            (false, Some("x"), Some(spacing)) => Some(PatternKind::Linear {
                along: Axis::X,
                spacing,
            }),
            (false, Some("y"), Some(spacing)) => Some(PatternKind::Linear {
                along: Axis::Y,
                spacing,
            }),
            (true, Some("z"), _) => Some(PatternKind::Polar { about: None }),
            (true, Some(n), _) if n != "x" && n != "y" => match self.datum_axis(n) {
                Some(d) => {
                    if let Some(why) = self.board.datum_refusal(d) {
                        let face = self.board.get(d).and_then(Datum::from)?;
                        self.problem(
                            ProblemKind::ReferenceRefused {
                                word: e.name.clone(),
                                reference: self.board.describe_ref(face),
                                why,
                                detail: self.board.describe_resolution(face),
                            },
                            loc,
                        );
                        return None;
                    }
                    Some(PatternKind::Polar {
                        about: self.board.get(d).map(Datum::name).map(str::to_owned),
                    })
                }
                None => None,
            },
            _ => None,
        };
        let (Some(count), Some(kind)) = (count, kind) else {
            // a missing or wrong named value was reported with the word's named values,
            // and `z` for a row or `x` for a turn is refused here
            if count.is_some()
                && let Some(n) = given
                && (matches!(n, "x" | "y" | "z") || (!polar && self.datum_axis(n).is_some()))
            {
                self.problem(
                    ProblemKind::NamedValue {
                        word: e.name.clone(),
                        key: key.to_owned(),
                        why: NamedWhy::NotAnAxis(n.to_owned()),
                    },
                    loc,
                );
            }
            return None;
        };
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        if let Some(clash) = self.clash(&name) {
            let problem = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(problem, loc);
            return None;
        }
        let count = count as u32;
        let source_label = self.board.label(source)?.to_owned();
        let disjoint = self.copies_are_disjoint(&source_label, count, &kind);
        let print = self.pattern_footprint(&source_label, count, &kind);
        let tip = self.board.tip(end(&self.board));
        let id = self.board.add_feature(name.clone(), FeatureKind::Pattern);
        let done = tip
            .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
            .and_then(|()| {
                self.board
                    .record_fact(id, NodeFact::Pattern(Pattern::new(source, count, disjoint)))
            })
            .and_then(|()| {
                print.map_or(Ok(()), |fp| {
                    self.board.record_fact(id, NodeFact::Footprint(fp))
                })
            });
        if let Err(err) = done {
            self.board_problem(err, loc);
            return None;
        }
        self.settle(id, &name, e, loc)?;
        if self.board.blocked_by(id).is_some() {
            self.program.complete = false;
        } else {
            self.program.items.push(Item::Feature(FeatureItem {
                label: name,
                kind: FeatureKind::Pattern,
                profile: String::new(),
                length: spacing,
                edges: None,
                up_to: None,
                pattern: Some(PatternItem {
                    source: source_label,
                    count,
                    kind,
                }),
            }));
        }
        if let Some(path) = bind {
            self.names.insert(
                path,
                Slot {
                    ty: Ty::Solid,
                    value: Value::Solid(id),
                },
            );
        }
        Some(vec![Value::Solid(id)])
    }

    /// How far a pocket goes, as far as the numbers written say.
    ///
    /// Through is taken as it was written. To a depth, the solid below must be
    /// the one pad of the history, the sketch must lie on a face of it (the top,
    /// the bottom, or a side of a rectangular pad) facing out, and every outline
    /// of the profile must lie strictly inside that face: then the pocket is
    /// blind if the depth is short of the material behind the face and through
    /// if it is not. Anything else (a face the kernel names, a profile that may
    /// reach the edge of the face, a pad not alone) is the kernel's to say.
    ///
    /// Through a pad whose length is `?`, from a sketch facing up, it goes all
    /// the way through while the pad's top stays at or below the sketch: that
    /// bound is returned with the cut, by the pad's node; from a sketch facing
    /// down at or below the pad's bottom, it goes through whatever the length.
    fn pocket_cut(
        &self,
        sketch: NodeId,
        terminator: Option<Terminator>,
        name: &str,
    ) -> (Cut, Option<(NodeId, String)>) {
        let outlines = || {
            self.sketch_labels
                .get(&sketch)
                .and_then(|l| self.outlines_of(l))
        };
        let depth = match terminator {
            Some(Terminator::Through) | None => {
                // a profile that reaches the edge of the pad notches it rather
                // than piercing it: not the through entry, the kernel's to say
                let pad = self.base_pad();
                let notch = pad
                    .as_ref()
                    .zip(outlines())
                    .and_then(|(pad, (frame, o))| pad.reaches_the_edge(frame, &o));
                if notch == Some(true) {
                    return (Cut::Unknown, None);
                }
                let Some((pad, n)) = pad.and_then(|p| p.held.map(|n| (p, n))) else {
                    return (Cut::Through, None);
                };
                let Some((frame, _)) = outlines() else {
                    return (Cut::Unknown, None);
                };
                return match world_axis(frame.n()) {
                    Some((2, sign)) if sign > 0.0 && frame.level() > pad.bottom + 1e-7 => (
                        Cut::Through,
                        Some((
                            n,
                            format!(
                                "the length ≤ {} mm, so `{name}` goes through it",
                                frame.level() - pad.bottom
                            ),
                        )),
                    ),
                    Some((2, sign)) if sign < 0.0 && -frame.level() <= pad.bottom + 1e-7 => {
                        (Cut::Through, None)
                    }
                    Some(_) | None => (Cut::Unknown, None),
                };
            }
            Some(Terminator::UpTo(_)) => return (Cut::Unknown, None),
            Some(Terminator::Depth(d)) => d,
        };
        let (Some(pad), Some((frame, outlines))) = (self.base_pad(), outlines()) else {
            return (Cut::Unknown, None);
        };
        let Some(face) = pad.inside(frame, &outlines) else {
            return (Cut::Unknown, None);
        };
        let Some(thickness) = face.thickness else {
            return (Cut::Unknown, None);
        };
        if depth < thickness - 1e-7 {
            (Cut::Blind, None)
        } else {
            (Cut::Through, None)
        }
    }

    /// A through pocket by a sketch whose one circle's diameter is `?`: it is
    /// a through hole while the circle stays strictly inside the face it
    /// enters, so its diameter below twice the room from its centre to the
    /// face's edge, the bound returned by the sketch's node. Its footprint is
    /// the circle at that bound, which holds every circle short of it, so a
    /// later cut is judged against all of them. Anything else (to a depth, a
    /// sketch with more in it, a centre the kernel has not placed, a sketch
    /// not on the face) is the kernel's to say once the value is given.
    fn held_cut(
        &self,
        sketch: NodeId,
        item: &crate::program::SketchItem,
        terminator: Option<Terminator>,
        name: &str,
    ) -> (Option<Footprint>, Cut, Option<(NodeId, String)>) {
        let unknown = (None, Cut::Unknown, None);
        if terminator != Some(Terminator::Through) {
            return unknown;
        }
        let Some(frame) = self.board.frame(sketch) else {
            return unknown;
        };
        let (Some(profiles), Some(pad)) = (self.profiles_in_frame(item, frame), self.base_pad())
        else {
            return unknown;
        };
        let ([circle], None) = (profiles.as_slice(), pad.held) else {
            return unknown;
        };
        // on the face it enters, facing out of it
        let Some(face) = pad.entry(frame) else {
            return unknown;
        };
        let Some(centre) = in_world(*circle, frame, face.a, face.b).map(|w| w.at) else {
            return unknown;
        };
        let room = face
            .region
            .iter()
            .filter_map(|r| r.room(centre))
            .fold(0.0, f64::max);
        if room <= 1e-7 {
            return unknown;
        }
        let d = 2.0 * room;
        let bounded = Profile::circle(circle.at, d);
        (
            footprint(frame, &[bounded], None),
            Cut::Through,
            Some((
                sketch,
                format!("Ø < {d} mm, so `{name}` stays strictly inside the face it enters"),
            )),
        )
    }

    /// A pocket to a depth given as `?`: blind while the depth is short of the
    /// material behind the face it enters, every outline strictly inside the
    /// face; that bound is returned by the pocket's node, and its footprint is
    /// the cut at the bound. Anything else needs the value.
    fn held_depth(
        &self,
        id: NodeId,
        sketch: NodeId,
        name: &str,
    ) -> (Option<Footprint>, Cut, Option<(NodeId, String)>) {
        let unknown = (None, Cut::Unknown, None);
        let Some((frame, outlines)) = self
            .sketch_labels
            .get(&sketch)
            .and_then(|l| self.outlines_of(l))
        else {
            return unknown;
        };
        let Some(face) = self.base_pad().and_then(|p| p.inside(frame, &outlines)) else {
            return unknown;
        };
        let Some(thickness) = face.thickness else {
            return unknown;
        };
        (
            footprint(frame, &outlines, Some(thickness)),
            Cut::Blind,
            Some((
                id,
                format!("the depth < {thickness} mm, so `{name}` stays blind"),
            )),
        )
    }

    /// Add a feature on the profile: based on the tip, built as the board predicts.
    /// Its label is `:as <name>` or the word, scoped like any name; labels are
    /// unique, so a second default label is `NameRequired`, and `:as` also binds
    /// the result as a name.
    fn feature(
        &mut self,
        e: &Entry,
        loc: Loc,
        kind: FeatureKind,
        label: Option<String>,
        profile: &Slot,
        reach: Reach,
    ) -> Option<Vec<Value>> {
        let (length, terminator, hole) = match reach {
            Reach::Pad(length) => (length, None, None),
            Reach::Pocket(Some(Terminator::Depth(d))) => {
                (Some(d), Some(Terminator::Depth(d)), None)
            }
            Reach::Pocket(t) => (None, t, None),
            Reach::Pending(what, at) => (None, None, Some((what, at))),
        };
        self.labelled = true;
        let bind = label.as_ref().map(|n| self.path(n));
        if let Some(path) = &bind
            && let Some(clash) = self.clash(path)
        {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Unknown,
                    },
                );
            }
            return Some(vec![Value::Unknown]);
        }
        let sketch = self.free_sketch(profile, loc)?;
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        if let Some(clash) = self.clash(&name) {
            let kind = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(kind, loc);
            return None;
        }
        // through, a ring would cut its core free: two solids, never left to the kernel
        if kind == FeatureKind::Pocket
            && terminator == Some(Terminator::Through)
            && let Some(label) = self.sketch_labels.get(&sketch)
            && self
                .sketch_item(label)
                .is_some_and(|s| s.parents.iter().any(Option::is_some))
        {
            self.problem(
                ProblemKind::WouldSplitSolid {
                    word: e.name.clone(),
                    sketch: label.clone(),
                },
                loc,
            );
            return None;
        }
        let tip = self.board.tip(end(&self.board));
        let id = self.board.add_feature(name.clone(), kind);
        let linked = tip
            .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
            .and_then(|()| self.board.link(EdgeKind::ProfileOf, sketch, id));
        if let Err(err) = linked {
            self.board_problem(err, loc);
            return None;
        }
        if let Some((what, at)) = hole
            && !self.hold(
                id,
                format!("the {what} of {} `{name}`", e.name),
                Ty::Length,
                at,
            )
        {
            return None;
        }
        // a pad of `?` length is a base whose outline is known
        if kind == FeatureKind::Pad
            && hole.is_some()
            && let Some(profile) = self.sketch_labels.get(&sketch)
        {
            self.held_pads.push((id, profile.clone()));
        }
        if kind == FeatureKind::Pocket {
            let held = self
                .held_sketches
                .iter()
                .find(|(n, _)| *n == sketch)
                .map(|(_, item)| item.clone());
            let (print, cut, bound) = match (hole, held) {
                (None, Some(item)) => self.held_cut(sketch, &item, terminator, &name),
                (None, None) => {
                    let (cut, bound) = self.pocket_cut(sketch, terminator, &name);
                    (self.pocket_footprint(sketch, terminator), cut, bound)
                }
                (Some(_), _) => self.held_depth(id, sketch, &name),
            };
            if let Some(fp) = print
                && let Err(err) = self.board.record_fact(id, NodeFact::Footprint(fp))
            {
                self.board_problem(err, loc);
                return None;
            }
            if cut != Cut::Through
                && let Err(err) = self.board.record_fact(id, NodeFact::Cut(cut))
            {
                self.board_problem(err, loc);
                return None;
            }
            self.bounds.extend(bound);
        }
        self.settle(id, &name, e, loc)?;
        let up_to = match terminator {
            Some(Terminator::UpTo(face)) => Some(face),
            Some(Terminator::Through | Terminator::Depth(_)) | None => None,
        };
        // a feature that holds or waits on a `?` is not lowered: the program has a hole
        let waits = self.board.blocked_by(id).is_some();
        match (self.sketch_labels.get(&sketch), kind, length) {
            _ if waits => self.program.complete = false,
            (Some(profile), FeatureKind::Pad, Some(_))
            | (Some(profile), FeatureKind::Pocket, _) => {
                self.program.items.push(Item::Feature(FeatureItem {
                    label: name,
                    kind,
                    profile: profile.clone(),
                    length,
                    edges: None,
                    up_to,
                    pattern: None,
                }));
            }
            _ => self.program.complete = false,
        }
        if let Some(path) = bind {
            self.names.insert(
                path,
                Slot {
                    ty: Ty::Solid,
                    value: Value::Solid(id),
                },
            );
        }
        Some(vec![Value::Solid(id)])
    }

    // ---- definitions --------------------------------------------------------

    /// `: name ( sig ) \ gloss \ example: ... body ;` Returns the index after `;`.
    fn define(&mut self, toks: &[Token], i: usize) -> usize {
        let start = toks[i].loc;
        let Some(rel) = toks[i + 1..]
            .iter()
            .position(|t| matches!(t.kind, TokenKind::DefEnd))
        else {
            self.problem(ProblemKind::UnterminatedDefinition, start);
            return toks.len();
        };
        let end = i + 1 + rel;
        self.define_from(&toks[i + 1..end], start);
        end + 1
    }

    fn define_from(&mut self, header: &[Token], start: Loc) {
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
        let gloss = match header.get(2) {
            Some(Token {
                kind: TokenKind::Comment(c),
                ..
            }) if !c.is_empty() && !c.starts_with("example:") => Some(c),
            Some(_) | None => None,
        };
        if gloss.is_none() {
            self.problem(incomplete(Missing::Gloss), *name_loc);
            return;
        }
        let example = match header.get(3) {
            Some(Token {
                kind: TokenKind::Comment(c),
                ..
            }) => c
                .strip_prefix("example:")
                .map(str::trim)
                .filter(|rest| !rest.is_empty()),
            Some(_) | None => None,
        };
        if example.is_none() {
            self.problem(incomplete(Missing::Example), *name_loc);
            return;
        }
        let types = |items: &[String]| -> Result<Vec<Ty>, String> {
            items
                .iter()
                .map(|s| Ty::parse(s).ok_or_else(|| s.clone()))
                .collect()
        };
        let (Ok(inputs), Ok(outputs)) = (types(&sc.inputs), types(&sc.outputs)) else {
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
        for t in &header[4..] {
            match &t.kind {
                TokenKind::Comment(_) => {}
                TokenKind::DefStart => self.problem(ProblemKind::NestedDefinition, t.loc),
                TokenKind::Word(_)
                | TokenKind::Literal(_)
                | TokenKind::BareNumber
                | TokenKind::Named(_)
                | TokenKind::Text(_)
                | TokenKind::Stack(_)
                | TokenKind::DefEnd => body.push(t.clone()),
            }
        }
        let words = body
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::Word(_)))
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
        let mut sub = Machine::new(self.lex, Mode::Infer, self.defs.clone());
        sub.run(&body);
        sub.finish();
        let sub_failed = sub
            .problems
            .iter()
            .any(|p| p.kind.severity() == DiagnosticSeverity::Error);
        let got_in = sub.inferred.clone();
        let got_out: Vec<Ty> = sub.stack.iter().map(|s| s.ty).collect();
        let labelled = sub.labelled;
        self.problems.append(&mut sub.problems);
        if sub_failed {
            return;
        }
        let inferred = Signature::of_types(&got_in, &got_out);
        let declared = Signature::of_types(&inputs, &outputs);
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
        self.defs.insert(
            name.clone(),
            Rc::new(Definition {
                name: name.clone(),
                signature: declared,
                body,
                labelled,
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_board::api::{
        ElementName, FaceInfo, Facts, Gap, LostReason, Operation, Origin, Reaction, Shape, Step,
        Surface, Topology, Why, postcondition,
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
    /// A 10 × 5 rectangle strictly inside the 40 × 20 outline.
    const CUT: &str = "xy sketch cut :at 10 mm 5 mm 5 mm at 10 mm 5 mm rect end-sketch\n";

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

    const BLANK: &str = ": blank ( -- sketch )\n  \\ the 40 x 20 blank outline\n  \\ example: blank :as base\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\n";
    const SLAB: &str = ": slab ( -- solid )\n  \\ a 40 x 20 slab, 10 thick\n  \\ example: slab :as base\n  blank :as b 10 mm pad ;\n";

    #[test]
    fn a_definition_checks_and_is_usable() {
        let r = run(&format!("{BLANK}blank :as base 10 mm pad\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid]);
        assert_eq!(r.board.names(), vec!["base.b", "pad"]);
    }

    /// Red: a definition that makes sketches or features needs `:as` at the call.
    #[test]
    fn calling_a_naming_definition_without_as_is_an_error_with_a_span() {
        let r = run(&format!("{BLANK}blank 10 mm pad\n"));
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::NameRequired {
                word: "blank".into()
            }]
        );
        assert_eq!(at(&r), vec![(5, 1)]);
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

    #[test]
    fn one_call_of_a_nested_definition_is_clean() {
        let r = run(&format!("{BLANK}{SLAB}slab :as left\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.board.names(), vec!["left.b.b", "left.pad"]);
    }

    #[test]
    fn a_definition_calling_a_naming_definition_must_say_as_too() {
        let r = run(&format!(
            "{BLANK}: bad ( -- solid )\n  \\ forgets the name\n  \\ example: bad\n  blank 10 mm pad ;\n"
        ));
        assert!(kinds(&r).contains(&ProblemKind::NameRequired {
            word: "blank".into()
        }));
    }

    #[test]
    fn the_same_as_twice_collides_on_the_inner_name() {
        let r = run(&format!("{BLANK}blank :as a\nblank :as a\n"));
        assert_eq!(kinds(&r), vec![ProblemKind::NameTaken("a".into())]);
    }

    #[test]
    fn a_scoped_name_is_reachable_by_its_path() {
        let r = run(&format!("{BLANK}blank :as a\na.b 10 mm pad\n"));
        // `blank` leaves a sketch; `a.b` is another reference to it
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.board.names(), vec!["a.b", "pad"]);
    }

    #[test]
    fn a_definition_that_makes_nothing_takes_no_as() {
        let src = ": points ( -- point2 )\n  \\ the origin\n  \\ example: points\n  origin ;\npoints :as x\n";
        assert!(has(src, named("points", "as", NamedWhy::Unknown)));
        let plain = run(
            ": points ( -- point2 )\n  \\ the origin\n  \\ example: points\n  origin ;\npoints\n",
        );
        assert!(plain.is_clean(), "{:?}", plain.problems);
        assert_eq!(plain.stack, vec![Ty::Point2]);
    }

    // ---- definitions ----------------------------------------------------------------

    /// Red (rule 11): a definition with no example is refused, and not defined.
    #[test]
    fn a_definition_without_an_example_is_refused() {
        let r = run(
            ": blank ( -- sketch )\n  \\ the blank\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\nblank :as x\n",
        );
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::IncompleteDefinition {
                    word: "blank".into(),
                    missing: Missing::Example
                },
                ProblemKind::UnknownWord("blank".into()),
            ]
        );
        assert_eq!(at(&r)[0], (1, 3));
    }

    #[test]
    fn a_definition_without_a_gloss_or_signature_is_refused() {
        let no_gloss = run(": w ( -- point2 )\n  \\ example: w\n  origin ;\n");
        assert_eq!(
            kinds(&no_gloss),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Gloss
            }]
        );
        let no_sig = run(": w\n  \\ a word\n  \\ example: w\n  origin ;\n");
        assert_eq!(
            kinds(&no_sig),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Signature
            }]
        );
        let empty_example = run(": w ( -- point2 )\n  \\ a word\n  \\ example:\n  origin ;\n");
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
            ": blank ( -- solid )\n  \\ the blank\n  \\ example: blank :as x\n  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;\nblank :as x\n",
        );
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::SignatureMismatch {
                    word: "blank".into(),
                    declared: "( -- solid )".into(),
                    inferred: "( -- sketch )".into()
                },
                ProblemKind::UnknownWord("blank".into()),
            ]
        );
        assert_eq!(at(&r)[0], (1, 9));
    }

    #[test]
    fn inputs_are_inferred_from_the_body() {
        let ok = run(
            ": thick ( sketch length -- solid )\n  \\ pad it\n  \\ example: outline 5 mm thick :as slab\n  pad ;\n",
        );
        assert!(ok.is_clean(), "{:?}", ok.problems);
        let wrong =
            run(": thick ( length -- solid )\n  \\ pad it\n  \\ example: 5 mm thick\n  pad ;\n");
        assert!(matches!(
            kinds(&wrong).as_slice(),
            [ProblemKind::SignatureMismatch { .. }]
        ));
    }

    /// Rule 11 as amended: more than two *kinds* of input take named values.
    #[test]
    fn a_definition_with_three_kinds_of_input_is_refused() {
        let r = run(
            ": three ( length angle sketch -- )\n  \\ eats three kinds\n  \\ example: three\n  rect ;\n",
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
            ": lens ( length length length -- )\n  \\ eats three lengths\n  \\ example: lens\n  origin ;\n",
        );
        assert!(
            !kinds(&r)
                .iter()
                .any(|k| matches!(k, ProblemKind::TooManyInputs { .. }))
        );
        // two kinds, however many of each, are fine too
        let two = run(
            ": mix ( length length point2 -- )\n  \\ w h anchor\n  \\ example: mix\n  origin ;\n",
        );
        assert!(
            !kinds(&two)
                .iter()
                .any(|k| matches!(k, ProblemKind::TooManyInputs { .. }))
        );
    }

    #[test]
    fn a_definition_names_types_not_labels() {
        let r = run(": w ( -- thing )\n  \\ a word\n  \\ example: w\n  origin ;\n");
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::BadStackComment(_)]
        ));
        let plane = run(": p ( -- plane )\n  \\ the plane\n  \\ example: p\n  xy ;\np\n");
        assert!(plane.is_clean(), "{:?}", plane.problems);
        assert_eq!(plane.stack, vec![Ty::Plane]);
    }

    /// Rule 11: a word of more than about seven words is factored; a warning, and still defined.
    #[test]
    fn a_long_definition_is_a_warning() {
        let r = run(
            ": eight ( -- point2 point2 point2 point2 point2 point2 point2 point2 )\n  \\ eight origins\n  \\ example: eight\n  origin origin origin origin origin origin origin origin ;\neight\n",
        );
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::LongDefinition {
                word: "eight".into(),
                words: 8
            }]
        );
        assert!(!r.has_errors());
        assert!(!r.is_clean());
        assert_eq!(r.stack.len(), 8);
    }

    #[test]
    fn definitions_cannot_nest_or_dangle() {
        let nested = run(": a ( -- point2 )\n  \\ g\n  \\ example: a\n  : b origin ; ;\n");
        assert!(!nested.problems.is_empty());
        assert_eq!(kinds(&run(";\n")), vec![ProblemKind::StrayDefinitionEnd]);
        assert_eq!(
            kinds(&run(": a ( -- point2 )\n origin\n")),
            vec![ProblemKind::UnterminatedDefinition]
        );
    }

    #[test]
    fn a_definition_cannot_take_a_word_or_name_already_used() {
        let r = run(": pad ( -- point2 )\n  \\ g\n  \\ example: pad\n  origin ;\n");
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
            euler: cad_board::api::Euler {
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
            "{OUTLINE}outline 10 mm pad\nxy sketch holes :at 10 mm\n  10 mm 10 mm at Ø4 mm circle\n  20 mm 10 mm at Ø4 mm circle\n  30 mm 10 mm at Ø4 mm circle\nend-sketch\nholes through pocket :as cut\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        // box (8,12,6,6,1,0) plus three cuts
        assert_eq!(facts_of(&r, "cut"), counts(14, 21, 9, 15, 1, 3));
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
                "{OUTLINE}outline 10 mm pad\nxy sketch b :at 10 mm 12 mm 10 mm at Ø10 mm circle end-sketch\nb {d} to-depth pocket :as cut\n"
            )
        };
        let blind = run(&src("4 mm"));
        assert!(blind.is_clean(), "{:?}", blind.problems);
        assert_eq!(facts_of(&blind, "cut"), counts(10, 15, 8, 9, 1, 0));
        for d in ["10 mm", "12 mm"] {
            let through = run(&src(d));
            assert!(through.is_clean(), "{:?}", through.problems);
            assert_eq!(facts_of(&through, "cut"), counts(10, 15, 7, 9, 1, 1), "{d}");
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

    /// Law 8: a pad onto an existing solid cannot be predicted from the counts.
    /// It is reported and counted, never silent.
    #[test]
    fn a_second_pad_is_unpredicted_and_counted() {
        let r = run(&format!(
            "{OUTLINE}{BORE}outline 10 mm pad\nbore 5 mm pad :as second\n"
        ));
        assert_eq!(r.unpredicted, 1);
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::Unpredicted { word, .. }] if word == "pad"
        ));
        assert!(!r.has_errors());
    }

    /// Ruling 8: a word that needs the solid of an unpredicted base is refused
    /// with the gap, never with `NoSolid`.
    #[test]
    fn a_pocket_after_an_unpredicted_pad_is_refused_with_the_gap() {
        let gap = Gap::NeedsRehearsal(Reaction::BooleanWithBase);
        let r = run(&format!(
            "{OUTLINE}{BORE}{CUT}outline 10 mm pad\nbore 5 mm pad :as second\ncut through pocket\n"
        ));
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::Unpredicted {
                    word: "pad".into(),
                    gap,
                    crossing: None,
                },
                ProblemKind::Illegal {
                    word: "pocket".into(),
                    why: Why::Unpredicted(gap)
                },
            ]
        );
        assert_eq!(at(&r), vec![(5, 11), (6, 13)]);
        assert!(!kinds(&r).contains(&ProblemKind::Illegal {
            word: "pocket".into(),
            why: Why::NoSolid
        }));
        assert_eq!(r.unpredicted, 1);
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
            "{OUTLINE}outline 10 mm pad\n{CUT}cut through pocket\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.unpredicted, 0);
    }

    /// A rectangle that reaches the edge of the outline notches the plate: no
    /// hole through it, so not the through entry; the kernel says what it is.
    #[test]
    fn a_through_pocket_that_reaches_the_edge_is_the_kernels_to_say() {
        for notch in [
            "xy sketch cut :at 10 mm origin 10 mm 5 mm rect end-sketch\n",
            "xy sketch cut :at 10 mm 35 mm 15 mm at 10 mm 10 mm rect end-sketch\n",
        ] {
            let r = run(&format!(
                "{OUTLINE}outline 10 mm pad\n{notch}cut through pocket\n"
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

    /// Until the kernel has said what the fillet made, nothing may act on the solid it makes.
    #[test]
    fn a_word_after_an_unresolved_fillet_waits_for_the_kernel() {
        let r = run(&format!(
            "{BLOCK}block sides-of edges-of vertical 5 mm fillet :as corners\nblock sides-of edges-of horizontal 1 mm chamfer\n"
        ));
        assert!(
            kinds(&r).contains(&ProblemKind::Illegal {
                word: "chamfer".into(),
                why: Why::Unpredicted(Gap::NeedsReference)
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
            edges.push(cad_board::api::EdgeInfo {
                name: ElementName::new(format!("Edge{}", 1 + i)),
                curve: cad_board::api::Curve::Line {
                    from: [a[0], a[1], 10.0],
                    to: [b[0], b[1], 10.0],
                },
                faces: vec![ElementName::new("Face6")],
                origin: Origin::EndRim,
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
                        "{BLOCK}block {word} sketch s :at 0 mm\n  origin Ø4 mm circle\nend-sketch\ns {depth} to-depth pocket :as cut\n"
                    ),
                    &block_shapes(1),
                );
                assert!(r.is_clean(), "{word} {depth}: {:?}", r.problems);
                assert_eq!(facts_of(&r, "cut"), want, "{word} {depth}");
            }
        }
        // a hole that reaches the edge of the side is the kernel's to say
        let r = with_oracle(
            &format!(
                "{BLOCK}block front-of sketch s :at 0 mm\n  18 mm 0 mm at Ø4 mm circle\nend-sketch\ns 5 mm to-depth pocket :as cut\n"
            ),
            &block_shapes(1),
        );
        assert_eq!(facts_of(&r, "cut"), None);
    }

    #[test]
    fn a_datum_is_a_named_board_node_and_an_ambiguous_face_makes_none() {
        let r = with_oracle(
            &format!(
                "{BLOCK}20 mm 10 mm at axis-through :as spindle\nblock top-of 5 mm plane-at :as above\n"
            ),
            &block_shapes(1),
        );
        assert!(r.is_clean(), "{:?}", r.problems);
        let names: Vec<&str> = r
            .board
            .datums()
            .iter()
            .filter_map(|d| r.board.datum_name(*d))
            .collect();
        assert_eq!(names, ["spindle", "above"]);
        assert_eq!(r.stack, [Ty::Solid, Ty::Axis, Ty::Plane]);
        let above = r.board.datums()[1];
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
        let taken = run(&format!("{BLOCK}20 mm 10 mm at axis-through :as block\n"));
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
        for datum in [
            "20 mm 10 mm at axis-through :as spindle",
            "block top-of 5 mm plane-at :as above",
        ] {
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
        let r = run(": w ( -- anchor )\n  \\ a word\n  \\ example: w\n  origin ;\n");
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
