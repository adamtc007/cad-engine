//! The program: what the checker retained from the tokens, in history order.
//!
//! The board holds topology and states; it holds no numbers. Lowering needs
//! the numbers, and they come from here, exactly as written, so that no
//! number that reaches the kernel is recomputed (V&S law 3). Each item carries
//! the board label of the node it belongs to.

use cad_board::api::{DatumKind, FeatureKind, RefId};

use crate::geom::Profile;

#[derive(Clone, Debug, PartialEq)]
pub struct SketchItem {
    /// The board label of the sketch.
    pub label: String,
    /// The offset of its plane, `:at`, in mm.
    pub offset: f64,
    /// The profiles as written.
    pub profiles: Vec<Profile>,
    /// For each profile, the outline it is a hole in (an index into `profiles`),
    /// or `None` for an outline.
    pub parents: Vec<Option<usize>>,
    /// The face it is drawn on, if not on the plane: its offset is then along
    /// the face's normal.
    pub support: Option<RefId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeatureItem {
    /// The board label of the feature.
    pub label: String,
    pub kind: FeatureKind,
    /// The board label of the sketch it takes as its profile.
    pub profile: String,
    /// The pad length in mm, or the radius or length of a fillet or chamfer, or
    /// the depth of a blind pocket; a through pocket has none.
    pub length: Option<f64>,
    /// The reference a fillet or chamfer works on.
    pub edges: Option<RefId>,
    /// The face a pocket cuts up to, if it is not through or to a depth.
    pub up_to: Option<RefId>,
    /// What a pattern repeats.
    pub pattern: Option<PatternItem>,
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
    pub source: String,
    /// Copies in all, the original included.
    pub count: u32,
    pub kind: PatternKind,
}

/// A datum the source declared: lowered as an object of its own, placed where
/// the board says it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct DatumItem {
    pub label: String,
    pub kind: DatumKind,
    /// How many items of the history come before it.
    pub before: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Sketch(SketchItem),
    Feature(FeatureItem),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
    /// The datums, in the order made.
    pub datums: Vec<DatumItem>,
    /// False if a number was missing where an error was reported: such a
    /// program is not lowered.
    pub complete: bool,
}

impl Program {
    pub fn new() -> Program {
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
