//! An assembly's document (T3.1 step 3), as a kernel is handed it: one link
//! per instance, to the body in its part's own document or to a placeholder
//! standing in for a `tbd` part's envelope, each placed. Made by cad-lower's
//! `lower_assembly`. Names no kernel.

use crate::model::Drawing;

/// The name of the body a part's own lowering makes, in its own document.
pub const BODY: &str = "Part";

/// The name of the container an assembly's document holds its links in: what
/// a link to the assembly from above, as a sub-assembly, is to.
pub const CONTAINER: &str = "Assembly";

/// A part's own document, by its path relative to the build's output
/// directory, and the object in it the links are to: a part's body, or a
/// sub-assembly's container of links.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartDocument {
    pub document: String,
    pub body: String,
}

/// What stands in for a `tbd` part with a declared envelope: a box from its
/// origin along x, y and z, or a cylinder on its z axis from its origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlaceholderShape {
    Box { x: f64, y: f64, z: f64 },
    Cylinder { radius: f64, height: f64 },
}

/// A placeholder document, written by the assembly's run: its path relative
/// to the build's output directory, the object in it, and that object's shape.
#[derive(Clone, Debug, PartialEq)]
pub struct Placeholder {
    pub document: String,
    pub object: String,
    pub shape: PlaceholderShape,
}

/// What a link is to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkTarget {
    /// The body of a part's document, by its place in `Assembly::parts`.
    Part(usize),
    /// The shape of a placeholder, by its place in `Assembly::placeholders`.
    Placeholder(usize),
}

/// One instance: its object's name, what it links to, and where it is (the
/// part's frame turned `angle` degrees about `axis`, then moved to `at`, as
/// the source wrote them).
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub name: String,
    /// The instance's name on the board.
    pub instance: String,
    pub target: LinkTarget,
    pub at: [f64; 3],
    pub axis: [f64; 3],
    pub angle: f64,
}

/// A pair of a sub-assembly's own instances its build asked the kernel
/// about, asked again inside this assembly through the link to it, where
/// this one stands it (T6.6, cad-core-016): the link, by its place in
/// `links`, and the two instances, in the sub-assembly's names
/// (`motor-1's stator-1` one deeper), each with its subname in the link
/// (`motor_1.stator_1.`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPair {
    pub link: usize,
    pub a: String,
    pub b: String,
    pub a_sub: String,
    pub b_sub: String,
}

/// The assembly's document: the parts' documents its links are to, the
/// placeholders it writes, its links, in the board's order (an instance of a
/// `tbd` part with no envelope has none), held in one container named
/// `name` (what a link to it as a sub-assembly is to), and the pairs of
/// links, by their places in `links`, whose common volume the kernel is asked
/// for: those whose predicted boxes are not apart. A pair whose boxes are
/// apart is clear by bounds and is not asked (cad-asm-001 ruling 9).
#[derive(Clone, Debug, PartialEq)]
pub struct Assembly {
    pub name: String,
    pub parts: Vec<PartDocument>,
    pub placeholders: Vec<Placeholder>,
    pub links: Vec<Link>,
    pub asked: Vec<(usize, usize)>,
    /// A sub-assembly's own pairs, asked through its link.
    pub nested: Vec<NestedPair>,
    /// The assembly's drawing (T3.4): its pages, views of the container, the
    /// dimensions resolved in them, balloons placed, tables, exports.
    pub drawing: Drawing,
}
