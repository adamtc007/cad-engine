//! The program: what the checker retained from the tokens, in history order.
//!
//! The board holds topology and states; it holds no numbers. Lowering needs
//! the numbers, and they come from here, exactly as written, so that no
//! number that reaches the kernel is recomputed (V&S law 3). Each item carries
//! the board label of the node it belongs to.

use cad_board::api::{
    board::TurnAxis,
    kinds::{DatumKind, FeatureKind},
    select::RefId,
};

use crate::geom::Profile;

#[derive(Clone, Debug, PartialEq)]
pub struct SketchItem {
    /// The board label of the sketch.
    pub(crate) label: String,
    /// The offset of its plane, `:at`, in mm.
    pub(crate) offset: f64,
    /// The profiles as written.
    pub(crate) profiles: Vec<Profile>,
    /// For each profile, the outline it is a hole in (an index into `profiles`),
    /// or `None` for an outline.
    pub(crate) parents: Vec<Option<usize>>,
    /// The face it is drawn on, if not on the plane: its offset is then along
    /// the face's normal.
    pub(crate) support: Option<RefId>,
}

impl SketchItem {
    /// The board label of the sketch.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The offset of its plane, `:at`, in mm.
    pub fn offset(&self) -> f64 {
        self.offset
    }

    /// The profiles as written.
    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    /// For each profile, the outline it is a hole in (an index into `profiles`),
    /// or `None` for an outline.
    pub fn parents(&self) -> &[Option<usize>] {
        &self.parents
    }

    /// The face it is drawn on, if not on the plane: its offset is then along
    /// the face's normal.
    pub fn support(&self) -> Option<RefId> {
        self.support
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeatureItem {
    /// The board label of the feature.
    pub(crate) label: String,
    pub(crate) kind: FeatureKind,
    /// The board label of the sketch it takes as its profile.
    pub(crate) profile: String,
    /// The pad length in mm, or the radius or length of a fillet or chamfer, or
    /// the depth of a blind pocket; a through pocket has none.
    pub(crate) length: Option<f64>,
    /// The reference a fillet or chamfer works on.
    pub(crate) edges: Option<RefId>,
    /// The face a pocket cuts up to, if it is not through or to a depth.
    pub(crate) up_to: Option<RefId>,
    /// What a pattern repeats.
    pub(crate) pattern: Option<PatternItem>,
    /// The sketch axis a revolve or a groove turns about.
    pub(crate) turn: Option<TurnAxis>,
    /// A pad on nothing: the first solid of a body of its own (T4.3).
    pub(crate) blank: bool,
    /// A boolean's operation, its base and its tool, by board label (T4.3).
    pub(crate) operands: Option<(cad_board::api::board::SolidOp, String, String)>,
    /// An import's file: where it was read from, the content hash of what
    /// was read, in hex (T4.3), and in a file of several bodies, which one,
    /// in the file's order (T6.6).
    pub(crate) import: Option<(String, String, Option<usize>)>,
}

impl FeatureItem {
    /// The board label of the feature.
    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn kind(&self) -> FeatureKind {
        self.kind
    }

    /// The board label of the sketch it takes as its profile.
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// Whether it is a pad on nothing: the first solid of a body of its
    /// own, lowered in a body of its own (T4.3).
    pub fn blank(&self) -> bool {
        self.blank
    }

    /// An import's file, where it was read from, and the content hash of
    /// what was read, in hex (T4.3).
    pub fn import(&self) -> Option<(&str, &str)> {
        self.import
            .as_ref()
            .map(|(p, h, _)| (p.as_str(), h.as_str()))
    }

    /// In an import of a file of several bodies, the one it brings in, by
    /// its place in the file's order (T6.6); `None` for a file of one.
    pub fn import_body(&self) -> Option<usize> {
        self.import.as_ref().and_then(|(_, _, k)| *k)
    }

    /// A boolean's operation, its base and its tool, by board label (T4.3).
    pub fn operands(&self) -> Option<(cad_board::api::board::SolidOp, &str, &str)> {
        self.operands
            .as_ref()
            .map(|(op, a, b)| (*op, a.as_str(), b.as_str()))
    }

    /// The pad length in mm, or the radius or length of a fillet or chamfer, or
    /// the depth of a blind pocket; a through pocket has none.
    pub fn length(&self) -> Option<f64> {
        self.length
    }

    /// The reference a fillet or chamfer works on.
    pub fn edges(&self) -> Option<RefId> {
        self.edges
    }

    /// The face a pocket cuts up to, if it is not through or to a depth.
    pub fn up_to(&self) -> Option<RefId> {
        self.up_to
    }

    /// What a pattern repeats.
    pub fn pattern(&self) -> Option<&PatternItem> {
        self.pattern.as_ref()
    }

    /// The sketch axis a revolve or a groove turns about.
    pub fn turn(&self) -> Option<TurnAxis> {
        self.turn
    }
}

/// A direction or an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PatternKind {
    /// Copies in a row along `along`, `spacing` mm apart.
    Linear { along: Axis, spacing: f64 },
    /// Copies equally spaced in a full turn: about the normal of the sketch
    /// through its origin, or about the datum axis of that label.
    Polar { about: Option<String> },
}

/// A pattern: the feature it repeats, and how often.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternItem {
    /// The board label of the feature repeated (a pattern, for a pattern of a pattern).
    pub(crate) source: String,
    /// Copies in all, the original included.
    pub(crate) count: u32,
    pub(crate) kind: PatternKind,
}

impl PatternItem {
    pub fn kind(&self) -> &PatternKind {
        &self.kind
    }

    /// The board label of the feature repeated (a pattern, for a pattern of a pattern).
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Copies in all, the original included.
    pub fn count(&self) -> u32 {
        self.count
    }
}

/// A datum the source declared: lowered as an object of its own, placed where
/// the board says it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct DatumItem {
    pub(crate) label: String,
    pub(crate) kind: DatumKind,
    /// How many items of the history come before it.
    pub(crate) before: usize,
}

impl DatumItem {
    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn kind(&self) -> DatumKind {
        self.kind
    }

    /// How many items of the history come before it.
    pub fn before(&self) -> usize {
        self.before
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Sketch(SketchItem),
    Feature(FeatureItem),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Program {
    pub(crate) items: Vec<Item>,
    /// The datums, in the order made.
    pub(crate) datums: Vec<DatumItem>,
    /// False if a number was missing where an error was reported: such a
    /// program is not lowered.
    pub(crate) complete: bool,
}

impl Program {
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The datums, in the order made.
    pub fn datums(&self) -> &[DatumItem] {
        &self.datums
    }

    /// False if a number was missing where an error was reported: such a
    /// program is not lowered.
    pub fn complete(&self) -> bool {
        self.complete
    }

    pub(crate) fn new() -> Program {
        Program {
            items: Vec::new(),
            datums: Vec::new(),
            complete: true,
        }
    }

    pub fn labels(&self) -> Vec<&str> {
        self.items
            .iter()
            .map(|i| match i {
                Item::Sketch(s) => s.label.as_str(),
                Item::Feature(f) => f.label.as_str(),
            })
            .collect()
    }
}
