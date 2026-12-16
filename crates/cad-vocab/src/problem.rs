//! Problems found while reading and checking: typed kinds, each with a code,
//! a severity and a message, each carrying a source location.

use cad_board::api::{
    assembly::MateRefusal,
    board::{SketchState, Why},
    drawing::Unmeasurable,
    kinds::SketchGeometryKind,
    ledger::Gap,
};
#[cfg(any(test, feature = "test-fixtures"))]
use dsl_diagnostics::Diagnostic;
use dsl_diagnostics::DiagnosticSeverity;

use crate::types::{Loc, Ty};

/// What a definition lacks (rule 11: signature, gloss and example are mandatory).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    Name,
    Signature,
    Gloss,
    Example,
}

/// What is wrong with a named value (`:at 10 mm`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NamedWhy {
    /// The word does not take it.
    Unknown,
    /// The word needs it and it is absent.
    Missing,
    Duplicate,
    /// A key with no value after it.
    NoValue,
    /// A key with no word before it.
    NoWord,
    /// A value of the wrong type: each type by its printed name.
    Wrong {
        expected: &'static str,
        found: &'static str,
    },
    /// An axis was asked for and the word given is not one the word takes.
    NotAnAxis(String),
    /// A corner of a face was asked for and the word given is not one.
    NotACorner(String),
    /// A datum plane was asked for and the name given is not one.
    NotAPlane(String),
    /// A list of points, as a definition's `[point2…]` takes, that is not
    /// one: why (none given, an odd number of lengths, one not a length, two
    /// the same).
    NotAPointList(String),
    /// The word given is not one of those the value takes.
    NotOneOf {
        given: String,
        /// The type, by its printed name.
        ty: &'static str,
        /// The words it is written as.
        names: &'static [&'static str],
    },
    /// An envelope is a diameter and a length, or three lengths.
    NotAnEnvelope,
    /// A point in the assembly is three lengths, x y z.
    NotAPoint3,
    /// A turn is an axis, x, y or z, and an angle.
    NotARotation,
    /// An instance's interface exposed outward carries its part's layout.
    Carried,
    /// A thread was asked for and the word given is not a designation, or
    /// not the interface's (T6.3): what was given, and why.
    NotAThread {
        given: String,
        why: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    // reader
    /// A number with no unit after it.
    BareNumber,
    BadUnit(String),
    BadStackComment(String),
    /// A `"text"` that does not close on its line.
    BadText(String),
    /// A `"text"` that is no named value's.
    StrayText(String),
    /// `part` names no file it can be made from: none given, or one that is
    /// not a relative `.cad` file.
    PartFile {
        file: String,
        why: String,
    },
    /// A word that works inside a part (on its faces, edges, features or
    /// sketches) given a part: a part is a unit on the assembly board, its
    /// recorded facts and interfaces, never its history (ruling 7 on cad-asm-000).
    NotAPartWord {
        word: String,
    },
    /// An instance's part offers no interface of the name given.
    NoSuchInterface {
        instance: String,
        interface: String,
        offered: Vec<String>,
    },
    /// A mate given an interface of a part, not of an instance of it.
    NotAnInstancesInterface {
        word: String,
    },
    /// Two interfaces that do not mate (V&S: Validity is tiered, "Do two
    /// interfaces fit"): the code the refusal is reported under, and why.
    Mate {
        what: String,
        code: &'static str,
        why: String,
    },
    // words and stack
    UnknownWord(String),
    /// The word takes `wants` values and the stack has `has`.
    StackUnderflow {
        word: String,
        wants: usize,
        has: usize,
    },
    /// Each type by its printed name.
    TypeMismatch {
        word: String,
        expected: &'static str,
        found: &'static str,
    },
    /// The board says the word is not legal here, and why.
    Illegal {
        word: String,
        why: Why,
    },
    CommentMismatch {
        word: String,
        declared: String,
        actual: String,
    },
    OrphanComment,
    NamedValue {
        word: String,
        key: String,
        why: NamedWhy,
    },
    // definitions
    IncompleteDefinition {
        word: String,
        missing: Missing,
    },
    SignatureMismatch {
        word: String,
        declared: String,
        inferred: String,
    },
    /// A definition that makes sketches or features must be called with `:as <name>`.
    NameRequired {
        word: String,
    },
    TooManyInputs {
        word: String,
        count: usize,
    },
    LongDefinition {
        word: String,
        words: usize,
    },
    /// A library's own warnings, shown once at the design's `library` line:
    /// how many of each code (cad-core-003 ruling 4).
    LibraryWarnings {
        file: String,
        codes: Vec<(&'static str, usize)>,
    },
    NestedDefinition,
    StrayDefinitionEnd,
    UnterminatedDefinition,
    // names
    NameMissing {
        word: String,
    },
    NameTaken(String),
    /// A reference word was given a feature of the wrong kind.
    RefersTo {
        word: String,
        name: String,
        expected: &'static str,
    },
    /// A word consumes a reference that is Ambiguous or Lost; says which and what it found.
    ReferenceRefused {
        word: String,
        reference: String,
        why: Why,
        detail: String,
    },
    /// A word that works on one planar face was given something else.
    NotOnePlanarFace {
        word: String,
        reference: String,
        detail: String,
    },
    /// A reference was made at an earlier tip than the word acting on it.
    StaleReference {
        word: String,
        reference: String,
    },
    /// A new name differs from an existing one only by case (Law 10: one name, one thing).
    NameDiffersByCase {
        name: String,
        existing: String,
    },
    ReservedName(String),
    // sketch context
    SketchOpen(String),
    /// A datum word (layer 3) inside an open sketch (layer 4): datum words are
    /// not sketch words.
    DatumInSketch {
        word: String,
        sketch: String,
    },
    /// `tbd` given something other than `part` to stand in for.
    NotAPlaceholder {
        word: String,
        given: String,
    },
    NoOpenSketch {
        word: String,
    },
    UnclosedSketch(String),
    /// The sketch handle was not the one currently open.
    SketchClosed,
    /// A profile touches or overlaps one it is not inside, surrounds one
    /// already drawn, or sits in a hole: a sketch is outlines that lie apart,
    /// and holes strictly inside an outline and apart from its other holes.
    ProfilesOverlap,
    EmptySketch(String),
    /// A count of copies must be a whole number, at least one.
    NotACount {
        word: String,
    },
    /// A size where the word needs a magnitude is not greater than zero
    /// (only an offset or a coordinate is signed): the word and its operand.
    NotAMagnitude {
        word: String,
        operand: &'static str,
    },
    /// A pad or pocket was given a sketch that is still open.
    SketchStillOpen,
    /// A pad or pocket was given a sketch that is not free and fully constrained.
    SketchNotFree {
        state: Option<SketchState>,
    },
    Unsupported(SketchGeometryKind),
    /// The result could not be predicted; the kernel's word will be needed.
    Unpredicted {
        word: String,
        gap: Gap,
        /// The earlier cut it crosses, or may cross, where that is why.
        crossing: Option<String>,
    },
    /// An interface's tolerance class is for the other member of the fit: a
    /// hole's class on a journal, a shaft's on a bore, or a class on a kind
    /// that takes none.
    FitNotForKind {
        interface: String,
        kind: &'static str,
        fit: &'static str,
    },
    /// The topology an interface resolved to is not of its kind or size.
    InterfaceMismatch {
        interface: String,
        kind: &'static str,
        expected: String,
        found: String,
    },
    /// An interface the finished piece no longer has: it resolves Lost at the
    /// tip, so the claim it makes is false (cad-ref-004 ruling 1). Pending is
    /// not this: an open question is a valid state (Law 12).
    InterfaceLost {
        interface: String,
        detail: String,
    },
    /// An interface that names several things in the finished piece: it
    /// resolves Ambiguous at the tip, and a claim names one thing (ruling 4
    /// on cad-ref-005).
    InterfaceAmbiguous {
        interface: String,
        detail: String,
    },
    /// A dimension's reference resolves on the solid, but not to one reading
    /// in its view: Ambiguous there, or Lost-in-view (hidden, seen end-on).
    DimensionNotInView {
        dimension: String,
        reference: String,
        detail: String,
    },
    /// A dimension of a kind cannot be drawn on what its reference shows in
    /// the view: a diameter on a line, a distance on four edges.
    Unmeasurable {
        dimension: String,
        kind: &'static str,
        why: Unmeasurable,
    },
    /// A projection group that cannot be drawn as named: a side twice, a side
    /// its anchor would draw turned, or a side asked of it that it has not.
    ViewGroup {
        group: String,
        detail: String,
    },
    /// `mid-plane` of two faces that are not a parallel pair.
    NotAFacePair {
        word: String,
        detail: String,
    },
    /// A section that cannot be cut as written: its plane is not placed, or
    /// it would not be seen square on from the side named.
    SectionPlane {
        section: String,
        detail: String,
    },
    /// A file `export` cannot write: outside the build's output directory, or
    /// named for another format.
    ExportPath {
        path: String,
        why: String,
    },
    /// A fillet round both ends of a pad's sides whose radius is half the
    /// pad's length or more: the two roundings meet across the wall (check
    /// rule REG-B1 of register v0.3, T5.1), r/t the step record's ratio.
    FilletAcrossWall {
        word: String,
        /// The fillet's label.
        step: String,
        wall: String,
        r: String,
        t: String,
        ratio: String,
    },
    /// A pocket through the solid by a ring would cut the core free: two solids.
    WouldSplitSolid {
        word: String,
        sketch: String,
    },
    /// A pocket whose sketch plane bounds the solid on the side it cuts
    /// toward: it cuts nothing (Law 5; ruled 2026-10-27 on cad-core-023 P2).
    CutsNothing {
        word: String,
        sketch: String,
        detail: String,
    },
    /// A `place :travel` its instance's mates do not take: not one turn or
    /// slide, or a range in the other's unit (M4, T7.2).
    Travel {
        instance: String,
        why: String,
    },
    /// A `frame-at` whose axis and face name no point (T7.3).
    Frame {
        name: String,
        why: String,
    },
    /// `between` of two solids: the form T8.1 removed the machinery of,
    /// refused at check so no move is accepted and records nothing (Law 8).
    BetweenOfSolids,
    /// A drawing's mark (`finish`, `datum-mark`, `note`) that says what its
    /// standard does not (T7.5).
    Mark {
        word: String,
        name: String,
        why: String,
    },
    /// Two variants in one text, or one with no `:as`: a design of
    /// alternatives is built variant by variant, each its own text (T7.3).
    Variants {
        first: String,
        second: String,
    },
    /// The board refused something the checker thought legal.
    Board(String),
    /// A choice point not written as one: `5 mm :or 3 mm`, two or three
    /// literals of one unit, each a number (V&S: Limits on rehearsal).
    BadChoice(String),
    /// A third choice point before the two in flight are settled.
    ChoicesInFlight {
        third: String,
        in_flight: Vec<String>,
    },
    /// A bill of materials that cannot be made where it is written.
    Bom(String),
    /// An assembly drawing's word that cannot act where it is written.
    AssemblyDrawing {
        word: String,
        why: String,
    },
    /// A view or a table whose predicted extent runs over its sheet's title
    /// block or out of its drawing space, each by how much in mm: refused
    /// (the frame-fit row, ruled 2026-10-27 on cad-core-020; a warning from
    /// cad-asm-004 ruling 7 until then).
    OffSheet {
        sheet: String,
        item: String,
        /// what it runs over, and by how much (mm, to a tenth)
        over: Vec<(cad_board::api::drawing::OffSheet, String)>,
    },
    /// A profile drawn element by element that does not make one (T4.2): a
    /// chain that does not join or close, an arc no repeat rings round, a
    /// repeat of what it cannot repeat; the word, and why.
    Profile {
        word: String,
        why: String,
    },
    /// `library "<file>"` that cannot bring its definitions in: the file
    /// as written, and why.
    Library {
        file: String,
        why: String,
    },
    /// A brief's statement refused (T8.10): `brief "<file>"` that cannot
    /// bring it in, or a statement of the file that is not a brief's or
    /// names a path to nothing; the file as written (empty for a brief
    /// checked alone), and why, by the statement's line.
    Brief {
        file: String,
        why: String,
    },
    /// A part named N whose own file labels a node N (REG-E1, cad-core-004):
    /// in an instance's scope, which is transparent (cad-core-001 ruling 3),
    /// `<instance>.N` would answer to both, and one name is one node. The
    /// problem is at the `part` word; `at` is where the part's file labels
    /// the other, `what` what that is.
    PartNameInItsFile {
        name: String,
        file: String,
        what: String,
        at: Loc,
    },
    /// `import "<file>"` or `adopt` that cannot be made: the file as
    /// written (or the word), and why (T4.3).
    Import {
        file: String,
        why: String,
    },
    /// A name given with a dot in it: the dot is qualification's and a
    /// set's index's (`profile.journal-2`, `lobe.3`), so a user name may not
    /// contain one (V&S naming rules).
    DottedName(String),
    /// A name that is another spelling of one in use (`journal_1` or
    /// `journal1` beside `journal-1`): a warning, the names distinct, but a
    /// second spelling of one name is a slip worth seeing.
    NearDuplicate {
        name: String,
        existing: String,
    },
    /// An interface an assembly exposes outward is not what the instance's
    /// part offers there: another kind, nominal or fit.
    ExposedMismatch {
        interface: String,
        instance: String,
        through: String,
        why: String,
    },
    /// The carried centre of gravity outside the support polygon at a
    /// position the build swept (brief §5.9.2; cad-core-027-R4 ruling OQ3):
    /// a warning naming the instance, the position and the margin (mm, as
    /// the build reported it), never a refusal — the owner holds the design
    /// to the brief's "shall", and studies the design that breaks it.
    SupportMargin {
        instance: String,
        at: String,
        margin: String,
    },
    /// A groove's section ending level with a face of the solid it cuts
    /// (T7.5 step 5; the Law 8 row of cad-core-026 finding 2): a warning.
    SectionOnFace {
        name: String,
        axis: &'static str,
        at: String,
    },
}

/// A mate or a ground refused, as a problem: what was refused (`mate
/// \`cap-on-top\``, `ground \`cap-1\``), its code by why, and why.
pub(crate) fn mate_problem(what: String, refusal: &MateRefusal) -> ProblemKind {
    ProblemKind::Mate {
        what,
        code: match refusal {
            MateRefusal::SameInstance => "C0065",
            MateRefusal::Kinds { .. } | MateRefusal::NotPressed { .. } => "C0066",
            MateRefusal::Nominal { .. } | MateRefusal::Taper { .. } => "C0067",
            MateRefusal::Layout { .. } => "C0068",
            MateRefusal::Joint { .. } => "C0095",
            MateRefusal::OverConstrained { .. } => "C0069",
            MateRefusal::Unsolved { .. } => "C0071",
            MateRefusal::PlacedTwice { .. } => "C0072",
            MateRefusal::PlacedOff { .. } => "C0086",
            MateRefusal::Threads { .. } => "C0087",
            MateRefusal::BeltOpen { .. } => "C0088",
            MateRefusal::Unmet { .. } => "C0073",
            MateRefusal::Inconsistent { .. } => "C0070",
        },
        why: refusal.message(),
    }
}

impl NamedWhy {
    /// A value of type `found` where `expected` is taken, each by its
    /// printed name (`Ty` is the crate's own; cad-core-084).
    pub(crate) fn wrong(expected: Ty, found: Ty) -> NamedWhy {
        NamedWhy::Wrong {
            expected: expected.name(),
            found: found.name(),
        }
    }

    /// A word `given` that is none of those `ty` is written as.
    pub(crate) fn not_one_of(given: String, ty: Ty) -> NamedWhy {
        NamedWhy::NotOneOf {
            given,
            ty: ty.name(),
            names: ty.names().unwrap_or_default(),
        }
    }
}

impl ProblemKind {
    /// `word` expects a value of type `expected` and the stack holds a
    /// `found`, each by its printed name (cad-core-084).
    pub(crate) fn type_mismatch(word: String, expected: Ty, found: Ty) -> ProblemKind {
        ProblemKind::TypeMismatch {
            word,
            expected: expected.name(),
            found: found.name(),
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            ProblemKind::BareNumber => "C0001",
            ProblemKind::BadUnit(_) => "C0002",
            ProblemKind::BadStackComment(_) => "C0003",
            ProblemKind::UnknownWord(_) => "C0004",
            ProblemKind::StackUnderflow { .. } => "C0005",
            ProblemKind::TypeMismatch { .. } => "C0006",
            ProblemKind::Illegal { .. } => "C0007",
            ProblemKind::CommentMismatch { .. } => "C0008",
            ProblemKind::OrphanComment => "C0009",
            ProblemKind::NamedValue { .. } => "C0010",
            ProblemKind::IncompleteDefinition { .. } => "C0011",
            ProblemKind::SignatureMismatch { .. } => "C0012",
            ProblemKind::TooManyInputs { .. } => "C0013",
            ProblemKind::NestedDefinition => "C0015",
            ProblemKind::StrayDefinitionEnd => "C0016",
            ProblemKind::UnterminatedDefinition => "C0017",
            ProblemKind::NameMissing { .. } => "C0018",
            ProblemKind::NameTaken(_) => "C0019",
            ProblemKind::RefersTo { .. } => "C0040",
            ProblemKind::ReferenceRefused { .. } => "C0041",
            ProblemKind::StaleReference { .. } => "C0042",
            ProblemKind::NotOnePlanarFace { .. } => "C0043",
            ProblemKind::NameDiffersByCase { .. } => "C0039",
            ProblemKind::ReservedName(_) => "C0020",
            ProblemKind::SketchOpen(_) => "C0024",
            ProblemKind::NoOpenSketch { .. } => "C0025",
            ProblemKind::UnclosedSketch(_) => "C0026",
            ProblemKind::SketchClosed => "C0027",
            ProblemKind::ProfilesOverlap => "C0038",
            ProblemKind::EmptySketch(_) => "C0029",
            ProblemKind::NotACount { .. } => "C0044",
            ProblemKind::WouldSplitSolid { .. } => "C0045",
            ProblemKind::CutsNothing { .. } => "C0090",
            ProblemKind::Travel { .. } => "C0091",
            ProblemKind::Variants { .. } => "C0092",
            ProblemKind::Frame { .. } => "C0093",
            ProblemKind::Mark { .. } => "C0094",
            ProblemKind::BetweenOfSolids => "C0096",
            ProblemKind::FitNotForKind { .. } => "C0046",
            ProblemKind::InterfaceMismatch { .. } => "C0047",
            ProblemKind::DatumInSketch { .. } => "C0048",
            ProblemKind::NotAPlaceholder { .. } => "C0049",
            ProblemKind::InterfaceLost { .. } => "C0050",
            ProblemKind::DimensionNotInView { .. } => "C0051",
            ProblemKind::Unmeasurable { .. } => "C0052",
            ProblemKind::ExportPath { .. } => "C0053",
            ProblemKind::InterfaceAmbiguous { .. } => "C0054",
            ProblemKind::ViewGroup { .. } => "C0055",
            ProblemKind::NotAFacePair { .. } => "C0056",
            ProblemKind::SectionPlane { .. } => "C0057",
            ProblemKind::NotAMagnitude { .. } => "C0058",
            ProblemKind::BadText(_) => "C0059",
            ProblemKind::StrayText(_) => "C0060",
            ProblemKind::PartFile { .. } => "C0061",
            ProblemKind::NotAPartWord { .. } => "C0062",
            ProblemKind::NoSuchInterface { .. } => "C0063",
            ProblemKind::NotAnInstancesInterface { .. } => "C0064",
            ProblemKind::BadChoice(_) => "C0074",
            ProblemKind::ChoicesInFlight { .. } => "C0075",
            ProblemKind::ExposedMismatch { .. } => "C0076",
            ProblemKind::Bom(_) => "C0077",
            ProblemKind::AssemblyDrawing { .. } => "C0078",
            ProblemKind::Profile { .. } => "C0079",
            ProblemKind::DottedName(_) => "C0080",
            ProblemKind::Library { .. } => "C0082",
            ProblemKind::Brief { .. } => "C0097",
            ProblemKind::Import { .. } => "C0083",
            ProblemKind::PartNameInItsFile { .. } => "C0084",
            ProblemKind::FilletAcrossWall { .. } => "C0085",
            ProblemKind::NearDuplicate { .. } => "W0002",
            // rule 11: a long definition is factored, but the source is sound
            ProblemKind::LongDefinition { .. } => "W0003",
            ProblemKind::LibraryWarnings { .. } => "W0004",
            ProblemKind::SupportMargin { .. } => "W0005",
            ProblemKind::SectionOnFace { .. } => "W0006",
            // the checker's red pencil: a warning, its own letter
            ProblemKind::OffSheet { .. } => "C0089",
            ProblemKind::Mate { code, .. } => code,
            ProblemKind::SketchStillOpen => "C0031",
            ProblemKind::SketchNotFree { .. } => "C0032",
            ProblemKind::Unsupported(_) => "C0033",
            ProblemKind::Unpredicted { .. } => "C0034",
            ProblemKind::Board(_) => "C0035",
            ProblemKind::NameRequired { .. } => "C0036",
        }
    }

    /// A long definition and an unpredicted result are warnings: the source is
    /// still sound, but a reviewer should see them. Everything else is an error.
    pub(crate) fn severity(&self) -> DiagnosticSeverity {
        match self {
            ProblemKind::LongDefinition { .. }
            | ProblemKind::LibraryWarnings { .. }
            | ProblemKind::SupportMargin { .. }
            | ProblemKind::SectionOnFace { .. }
            | ProblemKind::Unpredicted { .. }
            | ProblemKind::NearDuplicate { .. } => DiagnosticSeverity::Warning,
            // not an error: the word waits for the kernel to say what the word before it made
            ProblemKind::Illegal {
                why: Why::Unpredicted(_),
                ..
            } => DiagnosticSeverity::Warning,
            ProblemKind::BareNumber
            | ProblemKind::BadUnit(_)
            | ProblemKind::BadStackComment(_)
            | ProblemKind::BadText(_)
            | ProblemKind::StrayText(_)
            | ProblemKind::PartFile { .. }
            | ProblemKind::NotAPartWord { .. }
            | ProblemKind::NoSuchInterface { .. }
            | ProblemKind::NotAnInstancesInterface { .. }
            | ProblemKind::BadChoice(_)
            | ProblemKind::ChoicesInFlight { .. }
            | ProblemKind::ExposedMismatch { .. }
            | ProblemKind::Bom(_)
            | ProblemKind::AssemblyDrawing { .. }
            | ProblemKind::OffSheet { .. }
            | ProblemKind::Profile { .. }
            | ProblemKind::Library { .. }
            | ProblemKind::Brief { .. }
            | ProblemKind::PartNameInItsFile { .. }
            | ProblemKind::Import { .. }
            | ProblemKind::DottedName(_)
            | ProblemKind::Mate { .. }
            | ProblemKind::UnknownWord(_)
            | ProblemKind::StackUnderflow { .. }
            | ProblemKind::TypeMismatch { .. }
            | ProblemKind::Illegal { .. }
            | ProblemKind::CommentMismatch { .. }
            | ProblemKind::OrphanComment
            | ProblemKind::NamedValue { .. }
            | ProblemKind::IncompleteDefinition { .. }
            | ProblemKind::SignatureMismatch { .. }
            | ProblemKind::TooManyInputs { .. }
            | ProblemKind::NestedDefinition
            | ProblemKind::StrayDefinitionEnd
            | ProblemKind::UnterminatedDefinition
            | ProblemKind::NameMissing { .. }
            | ProblemKind::NameTaken(_)
            | ProblemKind::RefersTo { .. }
            | ProblemKind::ReferenceRefused { .. }
            | ProblemKind::StaleReference { .. }
            | ProblemKind::NotOnePlanarFace { .. }
            | ProblemKind::NameDiffersByCase { .. }
            | ProblemKind::ReservedName(_)
            | ProblemKind::SketchOpen(_)
            | ProblemKind::DatumInSketch { .. }
            | ProblemKind::NotAPlaceholder { .. }
            | ProblemKind::NoOpenSketch { .. }
            | ProblemKind::UnclosedSketch(_)
            | ProblemKind::SketchClosed
            | ProblemKind::ProfilesOverlap
            | ProblemKind::EmptySketch(_)
            | ProblemKind::NotACount { .. }
            | ProblemKind::WouldSplitSolid { .. }
            | ProblemKind::CutsNothing { .. }
            | ProblemKind::Travel { .. }
            | ProblemKind::Variants { .. }
            | ProblemKind::Frame { .. }
            | ProblemKind::Mark { .. }
            | ProblemKind::BetweenOfSolids
            | ProblemKind::FilletAcrossWall { .. }
            | ProblemKind::FitNotForKind { .. }
            | ProblemKind::InterfaceMismatch { .. }
            | ProblemKind::InterfaceLost { .. }
            | ProblemKind::InterfaceAmbiguous { .. }
            | ProblemKind::ViewGroup { .. }
            | ProblemKind::NotAFacePair { .. }
            | ProblemKind::SectionPlane { .. }
            | ProblemKind::DimensionNotInView { .. }
            | ProblemKind::Unmeasurable { .. }
            | ProblemKind::ExportPath { .. }
            | ProblemKind::NotAMagnitude { .. }
            | ProblemKind::SketchStillOpen
            | ProblemKind::SketchNotFree { .. }
            | ProblemKind::Unsupported(_)
            | ProblemKind::NameRequired { .. }
            | ProblemKind::Board(_) => DiagnosticSeverity::Error,
        }
    }

    pub fn message(&self) -> String {
        match self {
            ProblemKind::BareNumber => {
                "a number needs its unit (write `10 mm` or `5 deg`)".to_owned()
            }
            ProblemKind::BadUnit(why) => format!("bad unit literal: {why}"),
            ProblemKind::BadStackComment(why) => format!("bad stack comment: {why}"),
            ProblemKind::BadText(why) => format!("bad text: {why}"),
            ProblemKind::StrayText(t) => format!(
                "\"{t}\" is text with no key before it; text is a named value, as in `:title \"…\"`"
            ),
            ProblemKind::PartFile { file, why } if file.is_empty() => format!("`part` names no file: {why}"),
            ProblemKind::PartFile { file, why } => {
                format!("`part` cannot be made from \"{file}\": {why}")
            }
            ProblemKind::NotAPartWord { word } => format!(
                "`{word}` is not a part's word: a part is a unit on the assembly board, its recorded facts and interfaces; its faces, edges, features and sketches are its own file's and cannot be referenced from here"
            ),
            ProblemKind::NoSuchInterface {
                instance,
                interface,
                offered,
            } if offered.is_empty() => format!(
                "`{instance}`'s part offers no interface `{interface}`: it offers none"
            ),
            ProblemKind::NoSuchInterface {
                instance,
                interface,
                offered,
            } => format!(
                "`{instance}`'s part offers no interface `{interface}`: it offers {}",
                offered.join(", ")
            ),
            ProblemKind::NotAnInstancesInterface { word } => format!(
                "`{word}` joins instances at their parts' interfaces: name the instance and its interface (`spindle-1 interface journal`), not the part's"
            ),
            ProblemKind::Mate { what, why, .. } => format!("{what}: {why}"),
            ProblemKind::BadChoice(why) => format!("not a choice point: {why}"),
            ProblemKind::ChoicesInFlight { third, in_flight } => format!(
                "choice point `{third}` would be a third in flight: `{}` are not settled before it (two choice points in flight at most; each is settled by its part's build)",
                in_flight.join("` and `")
            ),
            ProblemKind::Bom(why) => format!("`bom`: {why}"),
            ProblemKind::AssemblyDrawing { word, why } => format!("`{word}`: {why}"),
            ProblemKind::Profile { word, why } => format!("`{word}`: {why}"),
            ProblemKind::Library { file, why } => format!("library \"{file}\": {why}"),
            ProblemKind::Brief { file, why } if file.is_empty() => format!("brief: {why}"),
            ProblemKind::Brief { file, why } => format!("brief \"{file}\": {why}"),
            ProblemKind::Import { file, why } => format!("import \"{file}\": {why}"),
            ProblemKind::PartNameInItsFile {
                name,
                file,
                what,
                at,
            } => {
                let a = if what.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                };
                format!(
                    "the part `{name}` has the name of {a} {what} in its own file (\"{file}\" line {}, column {}): an instance's scope holds both, so `<instance>.{name}` would answer to two nodes; one name is one node, so rename the part or the {what}",
                    at.line, at.col
                )
            }
            ProblemKind::DottedName(name) => format!(
                "the name `{name}` has a dot in it: the dot qualifies a name (`profile.journal-2`) and indexes a set (`lobe.3`), so a name may not contain one"
            ),
            ProblemKind::NearDuplicate { name, existing } => format!(
                "the name `{name}` is another spelling of `{existing}`: one thing is one name, and two things are named apart"
            ),
            ProblemKind::OffSheet { sheet, item, over } => format!(
                "`{item}` on the sheet `{sheet}`, as the board predicts it, runs {}: a larger sheet, a smaller scale, another place or another sheet",
                over.iter()
                    .map(|(o, by)| match o {
                        cad_board::api::drawing::OffSheet::TitleBlock => {
                            format!("over the title block by {by} mm")
                        }
                        cad_board::api::drawing::OffSheet::Frame => {
                            format!("out of the frame by {by} mm")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
            ProblemKind::ExposedMismatch {
                interface,
                instance,
                through,
                why,
            } => format!(
                "`{interface}` exposes `{instance}`'s interface `{through}`, and {why}: an assembly offers what its instance's part offers, as it is"
            ),
            ProblemKind::UnknownWord(w) => format!("unknown word `{w}`"),
            ProblemKind::StackUnderflow { word, wants, has } => {
                format!("`{word}` takes {wants} values and the stack has {has}")
            }
            ProblemKind::TypeMismatch {
                word,
                expected,
                found,
            } => format!("`{word}` expects a {expected} here, found a {found}"),
            ProblemKind::Illegal { word, why } => {
                format!("`{word}` is not legal here: {}", why_text(*why))
            }
            ProblemKind::CommentMismatch {
                word,
                declared,
                actual,
            } => format!(
                "the stack comment {declared} does not describe `{word}`, which is {actual}"
            ),
            ProblemKind::OrphanComment => {
                "a stack comment must follow the word it describes, on the same line".to_owned()
            }
            ProblemKind::NamedValue { word, key, why } => match why {
                NamedWhy::Unknown => format!("`{word}` takes no `:{key}`"),
                NamedWhy::NotAnEnvelope => format!(
                    "`:{key}` of `{word}` is a diameter and a length (`Ø50 mm 300 mm`, a cylinder on the part's z axis) or three lengths (`100 mm 80 mm 20 mm`, a box along x, y and z), from the part's origin"
                ),
                NamedWhy::NotAPointList(why) => format!(
                    "`:{key}` of `{word}` is one or more points, each two lengths (`:{key} 0 mm 0 mm 20 mm 0 mm`), no two the same: {why}"
                ),
                NamedWhy::NotAPoint3 => format!(
                    "`:{key}` of `{word}` is three lengths, x y z in the assembly's frame (`:{key} 0 mm 0 mm 80 mm`), each given"
                ),
                NamedWhy::NotARotation => format!(
                    "`:{key}` of `{word}` is an axis, x, y or z, and an angle (`:{key} z 90 deg`), given"
                ),
                NamedWhy::Missing => format!("`{word}` needs `:{key}`"),
                NamedWhy::Carried => format!(
                    "an instance's interface is exposed as its part offers it: `{word}` takes no `:{key}` for one, the layout is carried"
                ),
                NamedWhy::Duplicate => format!("`:{key}` is given twice to `{word}`"),
                NamedWhy::NoValue => format!("`:{key}` has no value after it"),
                NamedWhy::NoWord => format!("`:{key}` has no word before it"),
                NamedWhy::NotAnAxis(given) => {
                    format!("`:{key}` of `{word}` takes `x`, `y` or `z`, found `{given}`")
                }
                NamedWhy::NotAThread { given, why } => format!(
                    "`:{key}` of `{word}` takes a thread, `M<major>x<pitch>` (ISO metric, `M16x2`) or `Tr<major>x<pitch>` (trapezoidal, `Tr16x4`), in mm, found `{given}`: {why}"
                ),
                NamedWhy::NotOneOf { given, ty, names } => format!(
                    "`:{key}` of `{word}` takes a {ty} ({}), found `{given}`",
                    names.join(", ")
                ),
                NamedWhy::NotAPlane(given) => format!(
                    "`:{key}` of `{word}` takes the name of a datum plane (`plane-at` or `mid-plane`), or in an assembly an instance's interface (`shell-1 interface bearing`), found `{given}`"
                ),
                NamedWhy::NotACorner(given) => format!(
                    "`:{key}` of `{word}` takes `centre`, `lower-left`, `lower-right`, `upper-left` or `upper-right`, found `{given}`"
                ),
                NamedWhy::Wrong { expected, found } => {
                    format!("`:{key}` of `{word}` takes a {expected}, found a {found}")
                }
            },
            ProblemKind::IncompleteDefinition { word, missing } => {
                let what = match missing {
                    Missing::Name => "a name",
                    Missing::Signature => "a signature `( ... -- ... )`",
                    Missing::Gloss => "a one-line gloss `gloss \"...\"`",
                    Missing::Example => "an example `example \"...\"` after its gloss",
                };
                format!("the definition `{word}` has no {what}; the reader refuses it")
            }
            ProblemKind::SignatureMismatch {
                word,
                declared,
                inferred,
            } => format!("`{word}` declares {declared} but its body is {inferred}"),
            ProblemKind::TooManyInputs { word, count } => format!(
                "`{word}` takes {count} different kinds of input; more than two take named values"
            ),
            ProblemKind::NameRequired { word } => format!(
                "`{word}` makes sketches or features and must be called with a name: `{word} :as <name>`"
            ),
            ProblemKind::LongDefinition { word, words } => {
                format!("`{word}` is {words} words long; factor it (about seven at most)")
            }
            ProblemKind::LibraryWarnings { file, codes } => {
                let count: usize = codes.iter().map(|(_, n)| n).sum();
                let each: Vec<String> = codes.iter().map(|(c, n)| format!("{c} ×{n}")).collect();
                format!(
                    "library \"{file}\": {count} warning{} of its own ({}); check `{file}` for each",
                    if count == 1 { "" } else { "s" },
                    each.join(", ")
                )
            }
            ProblemKind::SupportMargin {
                instance,
                at,
                margin,
            } => format!(
                "what `{instance}` carries stands with its centre of gravity {margin} mm outside the support polygon at {at} (brief §5.9.2): a warning, not a refusal"
            ),
            ProblemKind::SectionOnFace { name, axis, at } => format!(
                "the section of `{name}` ends on a face of the solid it cuts, at {axis} {at} mm: built, but the kernel's faces there are not byte-stable run to run (Appendix A); run the section 1 mm past the face"
            ),
            ProblemKind::NestedDefinition => "definitions do not nest".to_owned(),
            ProblemKind::StrayDefinitionEnd => "`;` with no definition open".to_owned(),
            ProblemKind::UnterminatedDefinition => "definition has no closing `;`".to_owned(),
            ProblemKind::NameMissing { word } => format!("`{word}` must be followed by a name"),
            ProblemKind::NameTaken(n) => format!("the name `{n}` is already in use"),
            ProblemKind::RefersTo {
                word,
                name,
                expected,
            } => format!("`{word}` asks {expected}; `{name}` is not one"),
            ProblemKind::ReferenceRefused {
                word,
                reference,
                why,
                detail,
            } => format!(
                "`{word}` is not legal here: {}; `{reference}` {detail}",
                why_text(*why)
            ),
            ProblemKind::NotOnePlanarFace {
                word,
                reference,
                detail,
            } => format!("`{word}` works on one planar face, and `{reference}` is not: {detail}"),
            ProblemKind::StaleReference { word, reference } => format!(
                "`{word}` acts on the solid as it is now, but `{reference}` was made before a later feature changed it; derive it again"
            ),
            ProblemKind::NameDiffersByCase { name, existing } => format!(
                "the name `{name}` differs from `{existing}` only by case; one name names one thing"
            ),
            ProblemKind::ReservedName(n) => format!("`{n}` is a word and cannot be a name"),
            ProblemKind::SketchOpen(n) => format!("sketch `{n}` is still open"),
            ProblemKind::NotAPlaceholder { word, given } => format!(
                "`{word}` stands in for a `part` (`{word} part :as <name>`); `{given}` is not something it stands in for"
            ),
            ProblemKind::DatumInSketch { word, sketch } => format!(
                "datum words are not sketch words: `{word}` makes a datum, and sketch `{sketch}` is open; make the datum before `sketch` or after `end-sketch`"
            ),
            ProblemKind::NoOpenSketch { word } => {
                format!("`{word}` needs an open sketch (`sketch name` ... `end-sketch`)")
            }
            ProblemKind::UnclosedSketch(n) => format!("sketch `{n}` is never closed"),
            ProblemKind::SketchClosed => "that sketch is not the one open".to_owned(),
            ProblemKind::ProfilesOverlap => {
                "this profile touches or overlaps another; outlines must lie apart, and a hole must lie strictly inside its outline (drawn first) and apart from its other holes".to_owned()
            }
            ProblemKind::NotACount { word } => {
                format!("`{word}` needs a whole number of copies, one or more, written `3 off`")
            }
            ProblemKind::EmptySketch(n) => format!("sketch `{n}` has no profile"),
            ProblemKind::NotAMagnitude { word, operand } => format!(
                "`{word}` needs its {operand} greater than zero: a size is a magnitude (only an offset or a coordinate is signed)"
            ),
            ProblemKind::SketchStillOpen => {
                "that sketch is still open; close it with `end-sketch`".to_owned()
            }
            ProblemKind::SketchNotFree { state } => match state {
                Some(s) => format!("the sketch is not free and fully constrained: {s:?}"),
                None => "the sketch is not on the board".to_owned(),
            },
            ProblemKind::Unsupported(k) => format!("{k:?} has no DoF count yet (explicit gap)"),
            ProblemKind::Unpredicted {
                word,
                gap,
                crossing,
            } => match crossing {
                Some(other) => format!(
                    "the result of `{word}` cannot be predicted ({gap:?}): it crosses `{other}`, or may; the kernel will be needed"
                ),
                None => format!(
                    "the result of `{word}` cannot be predicted ({gap:?}); the kernel will be needed"
                ),
            },
            ProblemKind::FitNotForKind {
                interface,
                kind,
                fit,
            } => format!(
                "the interface `{interface}` is a {kind}, and `{fit}` is not a class for one (a bore takes a hole's class, H7; a journal a shaft's, g6; other kinds none)"
            ),
            ProblemKind::InterfaceMismatch {
                interface,
                kind,
                expected,
                found,
            } => format!(
                "the interface `{interface}` ({kind}) declares {expected}, and what it resolved to is {found}"
            ),
            ProblemKind::InterfaceLost { interface, detail } => format!(
                "the interface `{interface}` is a claim about the finished piece, and the piece no longer has it: {detail}"
            ),
            ProblemKind::InterfaceAmbiguous { interface, detail } => format!(
                "the interface `{interface}` is a claim about the finished piece, and a claim names one thing; the piece has several it could be: {detail}"
            ),
            ProblemKind::DimensionNotInView {
                dimension,
                reference,
                detail,
            } => format!("the dimension `{dimension}` is drawn on `{reference}`, and {detail}"),
            ProblemKind::Unmeasurable {
                dimension,
                kind,
                why,
            } => {
                let why = match why {
                    Unmeasurable::EdgeCount(n) => format!(
                        "a distance is drawn on one edge or between two, and the view shows {n}"
                    ),
                    Unmeasurable::NotSquare => {
                        "the edges do not both run square to the way it measures".to_owned()
                    }
                    Unmeasurable::NotACircle => "it is drawn on one circle seen face-on".to_owned(),
                    Unmeasurable::FaceOnNeedsAnAxis => "a face seen face-on is dimensioned across it, `distance-x`, or up it, `distance-y`".to_owned(),
                    Unmeasurable::NotParallel => "a true distance between two edges is between parallel lines, and these are not".to_owned(),
                    Unmeasurable::FeetNotOpposite => "it is drawn between the lines' ends on its side, and those are not opposite each other, so they do not measure the lines' distance apart; draw it on the other side".to_owned(),
                    Unmeasurable::SideNotAlongTheLines => "its side is not an end of the lines it is drawn between: `below` or `above` for lines up the view (a distance across), `left` or `right` for lines across it (a distance up)".to_owned(),
                    Unmeasurable::SideOnOneElement => "a side places a dimension drawn between two lines, and this one is drawn on one element".to_owned(),
                    Unmeasurable::NotCut => "in a section it is drawn on the cut of a bore, a cylinder whose axis lies in the section's plane".to_owned(),
                    Unmeasurable::NotDrawnAsOne => "in a view of the assembly an interface is dimensioned where the view draws it as one thing: a face seen edge-on, a bore or journal seen end-on".to_owned(),
                    Unmeasurable::BetweenNeedsAnAxis => "between two instances' interfaces it is a distance across or up the view (`distance-x`, `distance-y`), or the angle between two faces seen edge-on (`angle`)".to_owned(),
                    Unmeasurable::NoAngle => "an angle is between two straight lines the view draws that meet, and these are not two, not straight, or parallel".to_owned(),
                    Unmeasurable::NoCallout => "a thread's callout is on one instance's threaded journal or bore (`:thread` on its `expose`), seen side-on in a view of the assembly, its axis across or up the view".to_owned(),
                };
                let a = if kind.starts_with('a') { "an" } else { "a" };
                format!("the dimension `{dimension}` is {a} {kind}, and {why}")
            }
            ProblemKind::NotAFacePair { word, detail } => {
                format!("`{word}` is midway between two parallel planar faces: {detail}")
            }
            ProblemKind::SectionPlane { section, detail } => {
                format!("the section `{section}` cannot be cut: {detail}")
            }
            ProblemKind::ViewGroup { group, detail } => {
                format!("the projection group `{group}` cannot be drawn: {detail}")
            }
            ProblemKind::ExportPath { path, why } => {
                format!("`export` cannot write `{path}`: {why}")
            }
            ProblemKind::Frame { name, why } => format!("frame `{name}` names no point: {why}"),
            ProblemKind::Mark { word, name, why } => format!("`{word}` `{name}`: {why}"),
            ProblemKind::BetweenOfSolids => "`between` of two solids is not available; name the faces of each (`top-of`, `faces-of` or `face-of`) and take `between` of the two face sets".to_owned(),
            ProblemKind::Variants { first, second } if first.is_empty() || second.is_empty() => {
                "a `variant` is named by `:as <name>`".to_owned()
            }
            ProblemKind::Variants { first, second } => format!(
                "`{first}` and `{second}` are two variants in one text: a design of alternatives is built variant by variant, each with its own lines and no other's"
            ),
            ProblemKind::Travel { instance, why } => format!(
                "`{instance}` cannot travel as `place :travel` says: {why}; a travel is the range of the one turn (in deg) or slide (in mm) its mates leave it"
            ),
            ProblemKind::CutsNothing {
                word,
                sketch,
                detail,
            } => format!(
                "`{word}` by `{sketch}` cuts nothing: {detail}; a cut meets material: sketch it on the face it enters (`top-of sketch`), or where the body is"
            ),
            ProblemKind::WouldSplitSolid { word, sketch } => format!(
                "`{word}` through the solid by `{sketch}` would cut the core of the ring free, leaving two solids; cut it to a depth (a groove) or draw the ring as two pockets"
            ),
            ProblemKind::FilletAcrossWall {
                word,
                step,
                wall,
                r,
                t,
                ratio,
            } => format!(
                "`{step}`, a `{word}` of r {r} round both ends of the sides of `{wall}`, t {t} long: r/t {ratio} ≥ 0.5, so the two roundings meet across the wall and the kernel refuses it (REG-B1): give a radius under half the wall, or round one end"
            ),
            ProblemKind::Board(e) => format!("the board refused: {e}"),
        }
    }
}

fn why_text(why: Why) -> &'static str {
    match why {
        Why::NoFreeProfile => "no fully constrained sketch is waiting to be used",
        Why::NoSolid => "there is no single built solid yet",
        Why::Unpredicted(_) => {
            "the base feature's result cannot be predicted, so there is no solid until the kernel is asked"
        }
        Why::NoFace => "no sweep has the face it names",
        Why::NoCut => "no cut leaves the walls or the rim it names",
        Why::NoSheet => "there is no sheet to draw on",
        Why::NoView => "there is no view to draw on",
        Why::NoPart => "there is no part to take an instance of",
        Why::NoInstance => "there is no instance",
        Why::NoBom => "there is no bill of materials",
        Why::OneBom => "an assembly has one bill of materials, and it is written already",
        Why::NothingToRepeat => "the last feature cannot be repeated",
        Why::ReferenceAmbiguous(_) => "the reference it consumes names several candidates",
        Why::ReferenceLost(..) => "the reference it consumes no longer resolves",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub kind: ProblemKind,
    pub loc: Loc,
}

impl Problem {
    pub(crate) fn new(kind: ProblemKind, loc: Loc) -> Problem {
        Problem { kind, loc }
    }

    /// Whether this is an error, as opposed to a warning.
    pub fn is_error(&self) -> bool {
        self.kind.severity() == DiagnosticSeverity::Error
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub(crate) fn diagnostic(&self, file: &str) -> Diagnostic {
        Diagnostic {
            severity: self.kind.severity(),
            message: self.kind.message(),
            span: Some(self.loc.span(file)),
            code: Some(self.kind.code().to_owned()),
        }
    }
}
