//! What a feature's operation is given beside its profile: what a pattern
//! repeats, the axis a turn is about, a solid operation and how its solids
//! meet, how far a pocket goes (split from the board, rule 14 clusters).

use crate::board::NodeId;

/// What a pattern feature repeats: a feature, a number of times in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pattern {
    /// The feature repeated (or the pattern, for a pattern of a pattern).
    pub(crate) source: NodeId,
    /// Copies in all, the original included.
    pub(crate) instances: u32,
    /// Whether the copies lie apart from each other and from every other feature
    /// and inside the faces they enter. The caller, which holds the numbers,
    /// says; where it cannot, the pattern is a gap.
    pub(crate) disjoint: bool,
}

impl Pattern {
    pub fn new(source: NodeId, instances: u32, disjoint: bool) -> Pattern {
        Pattern {
            source,
            instances,
            disjoint,
        }
    }
}

/// Which of its sketch's own axes a revolve or a groove turns its profile
/// about (T4.2): the sketch's x axis, or its y.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnAxis {
    X,
    Y,
}

/// A solid operation (T4.3; V&S Lexicon model, solid ops): on two bodies'
/// tips, outside any history, the history going on from its result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolidOp {
    /// The two made one.
    Fuse,
    /// The tool taken away from the base.
    Cut,
    /// What the two have in common.
    Common,
}

/// How a boolean's two solids lie, as far as the numbers written say: what
/// its delta is predicted from, or that it is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meeting {
    /// Their boxes strictly apart: nothing of one touches the other.
    Apart,
    /// The tool strictly inside the base's material.
    Inside,
    /// The base strictly inside the tool's material.
    Around,
    /// The tool, a prism, through the base as a through cut goes: its
    /// profile strictly inside both the faces it passes.
    Through,
    /// The tool, a prism, into the base from one face as a blind cut goes:
    /// its profile strictly inside that face, its end short of the far one.
    Blind,
    /// Anything else: they meet, and the kernel says how (Law 14).
    Unknown,
}

/// What a fillet's or chamfer's edges are, judged by the checker on the
/// kernel's shape of the solid before it (T5.0: REG-A1–A3 of register v0.2
/// under the REG-A1 conditions; cad-core-007 ruling 1): the class its delta
/// is predicted by, or that it is the kernel's to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dressed {
    /// Straight edges, no two meeting, none touching a face a cut or a
    /// dress-up made.
    Isolated,
    /// `loops` closed loops of straight edges, `edges` in all, each loop
    /// round one planar face, every edge convex between two planes, the
    /// loops apart by more than the size, none touching a face a cut or a
    /// dress-up made.
    Loops { loops: u32, edges: u32 },
    /// One full circle on a planar face, the rim of the wall of a hole it
    /// bounds, strictly inside the face by more than the size, and touching
    /// no other face a cut or a dress-up made.
    Rim,
    /// `edges` straight edges, no two meeting, each with its own two faces
    /// planes no cut or dress-up made, ending at one end on two bevels (the
    /// corner of a chamfer round a face) and at the other on planes no cut
    /// or dress-up made (T5.1, register v0.3 REG-A2). Which chamfer, and
    /// that every earlier cut is apart from the edges, is the board's to
    /// judge.
    OnBevels { edges: u32 },
    /// An edge that ends on, or lies on, a face an earlier cut or dress-up
    /// made (ruling 1): the kernel's to say until the case is catalogued.
    OnEarlier,
    /// Anything else: edges that meet otherwise, a curve, a circle that is
    /// not a rim, a size not given.
    Other,
}

/// How far a pocket goes. A pocket not listed on the board goes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// All the way through the solid, the profile inside both end faces.
    Through,
    /// Into the solid from an end face, the floor short of the far face.
    Blind,
    /// Where it ends depends on something the board does not hold (a face the
    /// kernel names, a profile that may reach the face's edge): the kernel's to say.
    Unknown,
}
