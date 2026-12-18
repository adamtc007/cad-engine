//! Boxes placed from the brief alone (T8.8, cad-core-048; the owner's ruling
//! of 2026-12-02, "named connection is the interface", and the sandbox's
//! rulings 3 and 4 under it): plain arithmetic on boxes, no kernel and no
//! solver. For each state, and each combination of the alternatives taken,
//! each part's box is placed along its connections, breadth first from the
//! first box of the tree, the connections in the order written: the first
//! connection that reaches a box places it; any other is verified, and one
//! that does not close is reported with its gap. A loop is verified, not
//! solved (the ruling of 2026-10-24 stands). A box is never turned: a
//! landing's two faces face each other. A part with a `?` in its envelope is
//! not placed. Boxes that overlap are reported, a node and what lies under
//! it aside; the external envelope of the boxes gives a `limit` on it a
//! verdict when every part is placed.
//!
//! A design that folds (cad-core-049; rulings on cad-core-048): a
//! connection `:released` in a state places nothing and is not verified; a
//! connection `:turned` by quarter-turns stands the part it comes from
//! turned from how it stands on the part it goes to, so its extents swap and
//! it stays a box (its axes are tracked as a permutation of x, y and z, and a
//! connection verified against boxes standing otherwise is `Misaligned`); a
//! part several off is that many boxes, its copies standing evenly about
//! where the landing puts the row, `:spaced` apart, each a plain copy of
//! the first (`:handed` withdrawn, owner 2026-12-02), and two rows joined
//! copy to copy. Each row reports the clear space between its copies.
//!
//! A connection is a part with a foot in both camps (the owner's ruling of
//! 2026-12-02; cad-core-060): one that says its envelope has a box of its
//! own, standing on the face it lands on, at the landing's place, one box to each pair of boxes it joins; the part it
//! comes from lands on its far face, so stands off by its size along that
//! direction. Its box stands with the part that brings it, turned with it
//! where it lands turned (cad-core-068, reversing rulings on cad-core-060,
//! point 2, first half). Its box is drawn and counted in the external envelope; a `?`
//! in it places nothing across it. A stated interface is placed on its host
//! whatever is behind it (cad-core-068; V&S Q16, ruled 2026-12-15): where the
//! part it comes from has no box, its own box is drawn on its host all the
//! same, and that part, and what hangs beyond it, is not placed.
//!
//! A part declares its interfaces; a design clicks them together (T9.2,
//! cad-core-070; the owner's "yes" of 2026-12-15 to the form of
//! cad-core-069). Each copy of an interface stands on its own part's face,
//! at its place, its box outward from that face, and moves and turns with
//! its part: placing either places the other. A click joins two sides face
//! to face; its sides several off are paired in copy order, and each copy of
//! the part that comes is placed by its first pair and checked by the rest,
//! a pair that does not meet a gap. A side is placed through its click while
//! its part is not, and the report says so of the side.

use super::{Bound, Concept, Connection, Draft, Face, Holding, Mark, Spacing, extent_of, under};
use std::fmt;

/// Two figures within this, in mm, are the same place.
const TOLERANCE: f64 = 0.001;

/// What one connection does in an arrangement.
#[derive(Clone, Debug, PartialEq)]
pub enum Closure {
    /// It placed the box at its other end, by path.
    Places(String),
    /// Both ends were placed by other connections, and it meets.
    Closes,
    /// Both ends were placed by other connections, and it does not meet: how
    /// far the part it comes from stands from where the landing puts it,
    /// along x, y and z, in mm.
    Gap([f64; 3]),
    /// Neither placed nor verified: why.
    NotPlaced(String),
    /// Let go in this state: it places nothing and is not verified
    /// (cad-core-049).
    Released,
    /// Both ends were placed by other connections, and the part it comes
    /// from stands turned otherwise than it says: how.
    Misaligned(String),
}

/// A `limit`'s verdict from the boxes alone.
#[derive(Clone, Debug, PartialEq)]
pub enum FromBoxes {
    /// Met, at this figure in mm.
    Met(f64),
    /// Not met: the figure, and by how much, in mm.
    NotMet { figure: f64, by: f64 },
    /// Met by the boxes placed so far, at this figure in mm, while the
    /// parts named, each once, are not yet in (cad-core-059): judged on what
    /// is placed so far when something is not yet placed.
    MetSoFar {
        figure: f64,
        not_yet_in: Vec<String>,
    },
    /// Not yet testable from the boxes: why.
    NotYetTestable(String),
    /// Not met, by no figure: what is drawn realises an alternative the
    /// brief has set aside by `choose` (ruling 3 on cad-core-058); the
    /// choice and its reason are the verdict's reason. A limit is never
    /// this.
    SetAside,
}

/// A `require`'s verdict from the boxes alone (cad-core-066), a limit's
/// three: met, with what was found; not met, with what was found and by how
/// much; not yet testable, with why. A requirement that needs loads or a
/// trial is never met.
#[derive(Clone, Debug, PartialEq)]
pub enum Required {
    Met(String),
    NotMet(String),
    NotYetTestable(String),
    /// In a domain, its way runs through a capability whose variation each
    /// design chooses, none taken here (rulings on cad-core-093, open
    /// question 4).
    EachDesigns(String),
}

/// Where the layout starts (cad-core-108): the part, by path, and whether
/// it is the stated datum; or why nothing is placed.
pub(super) type Ground = Result<(String, bool), String>;

/// One state of the product with one combination of its alternatives, in
/// boxes: where each is placed, what each connection does, what overlaps,
/// the external envelope and each limit's verdict from it.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrangement {
    state: String,
    taking: Vec<String>,
    boxes: Vec<(String, [f64; 3], [f64; 3])>,
    closures: Vec<(String, Closure)>,
    unplaced: Vec<(String, String)>,
    overlaps: Vec<(String, String)>,
    clearances: Vec<(String, f64)>,
    envelope: Option<[f64; 3]>,
    /// Each limit as written, its verdict, and the size it limits (0 along,
    /// 1 across, 2 up), where it limits one of the envelope's.
    verdicts: Vec<(String, FromBoxes, Option<usize>)>,
    /// Each requirement that holds in this state, as written, with its
    /// verdict (cad-core-066).
    requirements: Vec<(String, Required)>,
    /// Each connection that does not close, by name: where the part it
    /// comes from should stand on the part it goes to (the middle of the
    /// landing's face), and where that point of it stands, in mm
    /// (cad-core-051, for the sheet).
    gaps: Vec<(String, [f64; 3], [f64; 3])>,
    /// Each box carried across a connection that allows a movement in this
    /// state, by label, and why (ruling 1 on cad-core-058).
    free: Vec<(String, String)>,
    /// Each connection not reached from the first box, by name, and the
    /// end it does not reach, by label: for the closure said again where
    /// that end is fitted only in another state.
    unreached: Vec<(String, String)>,
    /// The label of each box that is a connection's own (cad-core-060).
    joints: Vec<String>,
    /// Each connection with a size whose box is not drawn here, by label:
    /// not yet in, as a part not placed is.
    undrawn: Vec<String>,
    /// The label of each box that is an interface's (cad-core-070).
    sides: Vec<String>,
    /// Each interface placed while its part is not (cad-core-070): the
    /// connection, the interface's label, what it is placed on, its part,
    /// by label, and what that is (a part, or a capability: cad-core-096);
    /// the report says it in the connection's place.
    afloat: Vec<(String, String, String, String, &'static str)>,
    /// Each part several off whose interfaces, clicked, put its copies
    /// other than its own `:spaced` (cad-core-071): its path, its spacing
    /// and the axis it is along, and where they put its copies apart, in mm.
    spacing: Vec<(String, f64, usize, f64)>,
    /// Each box landed inside another and not wholly within it (cad-core-096,
    /// B2; cad-core-097): its label, the other's, and each face of the other
    /// it is past, by how much in mm.
    outside: Vec<(String, String, Past)>,
    /// Each pair of parts both landed inside and joined directly whose
    /// boxes overlap here (ruling 4 on cad-core-096): by path, in the order
    /// of their boxes, and the connection joining them; reported once for
    /// the pair, not in this arrangement's lines.
    joined: Vec<(String, String, String)>,
    /// The label of each box landed inside another, or of an interface an
    /// inner part carries (cad-core-097): drawn dashed on the sheets.
    inside: Vec<String>,
    /// Where each interface's first copy stands, placed, by path, in mm:
    /// what a rope's reach is read over (cad-core-101).
    sites: Vec<(String, [f64; 3])>,
    /// Each slideway click whose two sides are placed here, by name: what
    /// slides, by path (its side where the side's envelope is given, else
    /// its part), the track's length and the slider's along it, in mm, and
    /// whether the freedom runs against the track's own direction, so that
    /// the slider rests at the far end (rulings on cad-core-106 and
    /// cad-core-107): what its stops are judged by, nought to the one less
    /// the other, in the freedom's sense.
    tracks: Vec<(String, String, f64, f64, bool)>,
    /// The part the layout starts from, by path, and whether it is the
    /// stated datum; or why nothing is placed; `None` where nothing has a
    /// box (cad-core-108).
    ground: Option<Ground>,
}

impl Arrangement {
    /// Where an interface's first copy stands here, where placed
    /// (cad-core-101).
    pub(super) fn site(&self, path: &str) -> Option<[f64; 3]> {
        self.sites.iter().find(|(p, _)| p == path).map(|(_, x)| *x)
    }

    /// A slideway click's track here, where both its sides are placed
    /// (cad-core-107; cad-core-105): what slides, by path, the track's
    /// length and the slider's along it, in mm, and whether the freedom
    /// runs against the track's own direction.
    pub(super) fn track(&self, click: &str) -> Option<(&str, f64, f64, bool)> {
        self.tracks
            .iter()
            .find(|(k, ..)| k == click)
            .map(|(_, p, t, s, x)| (p.as_str(), *t, *s, *x))
    }

    /// The state, by name; empty where the brief declares none.
    pub fn state(&self) -> &str {
        &self.state
    }

    /// The alternatives taken, by path, in the tree's order.
    pub fn taking(&self) -> &[String] {
        &self.taking
    }

    /// Each box placed, by path, its lower and upper corners in mm, in the
    /// tree's order.
    pub fn boxes(&self) -> Vec<(&str, [f64; 3], [f64; 3])> {
        self.boxes
            .iter()
            .map(|(p, lo, hi)| (p.as_str(), *lo, *hi))
            .collect()
    }

    /// What each connection holding in this state does, in the order written.
    pub fn closures(&self) -> Vec<(&str, Closure)> {
        self.closures
            .iter()
            .map(|(n, c)| (n.as_str(), c.clone()))
            .collect()
    }

    /// Each pair of boxes that overlap, neither under the other.
    pub fn overlaps(&self) -> Vec<(&str, &str)> {
        self.overlaps
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect()
    }

    /// Each part several off with every copy placed, by path, and the
    /// clear space between neighbouring copies along its row, in mm (the
    /// least, where there are more than two; less than 0 where they
    /// overlap).
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn clearances(&self) -> Vec<(&str, f64)> {
        self.clearances
            .iter()
            .map(|(p, x)| (p.as_str(), *x))
            .collect()
    }

    /// How many connections holding in this state neither place their box
    /// nor close, and how many are released.
    pub(super) fn every_one_closes(&self) -> (usize, usize) {
        let released = self
            .closures
            .iter()
            .filter(|(_, c)| *c == Closure::Released)
            .count();
        let open = self
            .closures
            .iter()
            .filter(|(_, c)| !matches!(c, Closure::Places(_) | Closure::Closes | Closure::Released))
            .count();
        (open, released)
    }

    /// The external envelope, along x, across y and up z, in mm: `None`
    /// until every part is placed.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn envelope(&self) -> Option<[f64; 3]> {
        self.envelope
    }

    /// Each limit that holds in this state, as written, with its verdict
    /// from the boxes.
    pub fn verdicts(&self) -> Vec<(&str, FromBoxes)> {
        self.verdicts
            .iter()
            .map(|(t, v, _)| (t.as_str(), v.clone()))
            .collect()
    }

    /// Each requirement that holds in this state, as written, with its
    /// verdict from the boxes (cad-core-066).
    pub fn requirements(&self) -> Vec<(&str, Required)> {
        self.requirements
            .iter()
            .map(|(t, v)| (t.as_str(), v.clone()))
            .collect()
    }

    /// Each limit's verdict with the size it limits (0 along, 1 across, 2
    /// up), where it limits one of the external envelope's.
    pub(super) fn verdicts_on_sizes(
        &self,
    ) -> impl Iterator<Item = (&str, &FromBoxes, Option<usize>)> {
        self.verdicts.iter().map(|(t, v, a)| (t.as_str(), v, *a))
    }

    /// Each connection that does not close: where the part it comes from
    /// should meet the part it goes to, and where it stands, in mm.
    pub(super) fn gaps(&self) -> &[(String, [f64; 3], [f64; 3])] {
        &self.gaps
    }

    /// Why the box of `label` is free to move in this state, where it is
    /// carried across a connection that allows a movement in it.
    pub(super) fn free_to_move(&self, label: &str) -> Option<&str> {
        self.free
            .iter()
            .find(|(l, _)| l == label)
            .map(|(_, why)| why.as_str())
    }

    /// The external envelope of the boxes placed so far, in mm; `None`
    /// where none is.
    fn so_far(&self) -> Option<[f64; 3]> {
        let lo = self.boxes.iter().map(|(_, lo, _)| *lo).reduce(|a, b| {
            let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
            [a0.min(b0), a1.min(b1), a2.min(b2)]
        });
        let hi = self.boxes.iter().map(|(_, _, hi)| *hi).reduce(|a, b| {
            let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
            [a0.max(b0), a1.max(b1), a2.max(b2)]
        });
        lo.zip(hi).map(|(lo, hi)| sub(hi, lo).map(clean))
    }

    /// Each part, or copy of one, not placed, by label, once; then each
    /// connection with a size whose box is not drawn.
    fn not_yet_in(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for p in self
            .unplaced
            .iter()
            .map(|(p, _)| p)
            .chain(self.undrawn.iter())
        {
            if !out.contains(&p.as_str()) {
                out.push(p);
            }
        }
        out
    }

    /// Whether the box of `label` is a connection's own (cad-core-060).
    pub(super) fn is_joint(&self, label: &str) -> bool {
        self.joints.iter().any(|j| j == label)
    }

    /// The part the layout starts from, and whether it is the stated datum;
    /// or why nothing is placed (cad-core-108).
    pub(super) fn ground(&self) -> Option<&Ground> {
        self.ground.as_ref()
    }

    /// Whether the box of `label` lies inside another (cad-core-097).
    pub(super) fn is_inside(&self, label: &str) -> bool {
        self.inside.iter().any(|j| j == label)
    }

    /// Whether the box of `label` is an interface's (cad-core-070).
    pub(super) fn is_side(&self, label: &str) -> bool {
        self.sides.iter().any(|j| j == label)
    }

    /// Each pair of parts inside, joined directly, whose boxes overlap here
    /// (ruling 4 on cad-core-096): by path, and the connection joining them.
    pub(super) fn joined(&self) -> &[(String, String, String)] {
        &self.joined
    }

    /// Each part, or copy of one, not placed, and why.
    pub(super) fn unplaced(&self) -> &[(String, String)] {
        &self.unplaced
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a0 + b0, a1 + b1, a2 + b2]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a0 - b0, a1 - b1, a2 - b2]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    let [a0, a1, a2] = a;
    [a0 * k, a1 * k, a2 * k]
}

/// The extent of `e` along the direction `n` (a unit axis, either way).
/// Where a slider clicked to a slideway rests (cad-core-107; cad-core-105):
/// how far along the track it is moved from where the click puts the two
/// sides' middles level, the direction travel leaves its start in, the
/// track's length and the slider's along it, whether the freedom runs
/// against the track's own direction, and what slides, by path.
struct Rest {
    shift: f64,
    dir: [f64; 3],
    track: f64,
    slider: f64,
    against: bool,
    named: String,
}

fn along(n: [f64; 3], e: [f64; 3]) -> f64 {
    let ([n0, n1, n2], [e0, e1, e2]) = (n, e);
    n0.abs() * e0 + n1.abs() * e1 + n2.abs() * e2
}

fn length(a: [f64; 3]) -> f64 {
    let [a0, a1, a2] = a;
    (a0 * a0 + a1 * a1 + a2 * a2).sqrt()
}

/// A face's outward direction, in the brief's frame: x along, y across, z up.
fn normal(f: Face) -> [f64; 3] {
    match f {
        Face::Top => [0.0, 0.0, 1.0],
        Face::Bottom => [0.0, 0.0, -1.0],
        Face::Back => [0.0, 1.0, 0.0],
        Face::Front => [0.0, -1.0, 0.0],
        Face::Right => [1.0, 0.0, 0.0],
        Face::Left => [-1.0, 0.0, 0.0],
    }
}

/// The face's own two axes, in x, y, z order: what `:at`'s two figures are
/// along.
fn plane(f: Face) -> ([f64; 3], [f64; 3]) {
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    match f {
        Face::Top | Face::Bottom => (x, y),
        Face::Front | Face::Back => (x, z),
        Face::Left | Face::Right => (y, z),
    }
}

/// Where the centre of the part a connection comes from stands from the
/// centre of the part it goes to, by its landing: across the face it goes
/// to, face to face, then along that face by `:at`; `between` is the
/// connection's own size across the face, what comes standing off by it
/// (cad-core-060), 0 where it has none.
fn offset(
    on: Face,
    at: [f64; 2],
    from_extent: [f64; 3],
    to_extent: [f64; 3],
    between: f64,
) -> [f64; 3] {
    let n = normal(on);
    let (u, v) = plane(on);
    let [au, av] = at;
    let across = scale(
        n,
        (along(n, to_extent) + along(n, from_extent)) / 2.0 + between,
    );
    add(across, add(scale(u, au), scale(v, av)))
}

/// Where the centre of a part landed inside another stands from that
/// one's centre (cad-core-096, B2; cad-core-097): its like face flush on the
/// face it goes to, from within, then along that face by `:at`; `between`,
/// the connection's own size across the face, stands it further in.
fn inward(
    on: Face,
    at: [f64; 2],
    from_extent: [f64; 3],
    to_extent: [f64; 3],
    between: f64,
) -> [f64; 3] {
    let n = normal(on);
    let (u, v) = plane(on);
    let [au, av] = at;
    let across = scale(
        n,
        (along(n, to_extent) - along(n, from_extent)) / 2.0 - between,
    );
    add(across, add(scale(u, au), scale(v, av)))
}

/// Each face of a box a box inside it is past, and by how much, in mm.
type Past = Vec<(Face, f64)>;

/// Where a box past another it lies inside stands past it: each of that
/// one's faces it crosses, by how much, in mm (cad-core-096, B2).
fn past(inner: ([f64; 3], [f64; 3]), outer: ([f64; 3], [f64; 3])) -> Past {
    let ((lo, hi), (olo, ohi)) = (inner, outer);
    let mut out = Vec::new();
    for (axis, (low, high)) in [
        (0, (Face::Left, Face::Right)),
        (1, (Face::Front, Face::Back)),
        (2, (Face::Bottom, Face::Top)),
    ] {
        let below = pick(olo, axis) - pick(lo, axis);
        let above = pick(hi, axis) - pick(ohi, axis);
        if below > TOLERANCE {
            out.push((low, clean(below)));
        }
        if above > TOLERANCE {
            out.push((high, clean(above)));
        }
    }
    out
}

/// A figure for the report: to the thousandth of a mm, and no negative
/// zero.
fn clean(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0 + 0.0
}

/// A node as the arrangements read it: its path, whether it is a part (an
/// assembly's box is its own envelope, where it has one), its box, or why it
/// has none, and its row, where it is several off.
struct Boxed<'a> {
    path: &'a str,
    part: bool,
    extent: Result<[f64; 3], String>,
    row: Option<(u32, f64, usize)>,
    /// An interface (cad-core-070): the part it stands on.
    side: Option<SideOf>,
}

/// What an interface's box stands on: the node of its part, each copy of
/// it by label (the interface is counted once for each), the face and the
/// place on it from its centre, and whether it has a box of its own.
struct SideOf {
    part: usize,
    parts: Vec<String>,
    face: Face,
    at: [f64; 2],
    sized: bool,
}

/// One box of an arrangement: a node, and which copy of its row (0 for a
/// node one off).
#[derive(Clone, Copy, PartialEq)]
struct Instance {
    node: usize,
    copy: u32,
}

/// Where a box stands: its centre, which of its own axes lies along x, y
/// and z (a quarter-turn swaps two), and the turn itself, signed, from its
/// own frame to the brief's: what carries an interface's place and face
/// round with its part (cad-core-070).
#[derive(Clone, Copy)]
struct Standing {
    centre: [f64; 3],
    axes: [usize; 3],
    rot: Rot,
}

const UPRIGHT: [usize; 3] = [0, 1, 2];

/// A turn by quarter-turns, as a matrix from a box's own frame to the
/// brief's, rows x, y, z; each figure 0, 1 or -1.
type Rot = [[f64; 3]; 3];

const IDENTITY: Rot = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The turn a connection says, signed (right-handed about its axis); none
/// where it says none or `?` (a turn of `?` places nothing, read first).
fn turned(t: Option<&super::Turn>) -> Rot {
    let Some((degrees, about)) = t.and_then(|t| t.degrees.map(|d| (d, t.about.as_str()))) else {
        return IDENTITY;
    };
    let q = (degrees / 90.0).round().rem_euclid(4.0);
    let (c, s) = if q < 0.5 {
        (1.0, 0.0)
    } else if q < 1.5 {
        (0.0, 1.0)
    } else if q < 2.5 {
        (-1.0, 0.0)
    } else {
        (0.0, -1.0)
    };
    match about {
        "x" => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        "y" => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}

fn row(r: Rot, i: usize) -> [f64; 3] {
    let [r0, r1, r2] = r;
    match i {
        0 => r0,
        1 => r1,
        _ => r2,
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    a0 * b0 + a1 * b1 + a2 * b2
}

fn transpose(r: Rot) -> Rot {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| pick(row(r, j), i)))
}

fn mul(a: Rot, b: Rot) -> Rot {
    let bt = transpose(b);
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| dot(row(a, i), row(bt, j))))
}

fn apply(r: Rot, v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| dot(row(r, i), v))
}

/// The face of the brief's frame a direction is, as the report names it.
fn facing(n: [f64; 3]) -> &'static str {
    [
        Face::Top,
        Face::Bottom,
        Face::Back,
        Face::Front,
        Face::Right,
        Face::Left,
    ]
    .into_iter()
    .find(|f| length(sub(normal(*f), n)) < TOLERANCE)
    .map_or("no face", Face::name)
}

fn pick(v: [f64; 3], i: usize) -> f64 {
    let [v0, v1, v2] = v;
    match i {
        0 => v0,
        1 => v1,
        _ => v2,
    }
}

/// The extent as the box stands: along x, y and z, its own sides swapped by
/// its axes.
fn standing_extent(axes: [usize; 3], e: [f64; 3]) -> [f64; 3] {
    axes.map(|i| pick(e, i))
}

/// The axes of a box standing at `inner`, then turned within it by `turn`.
fn compose(outer: [usize; 3], turn: [usize; 3]) -> [usize; 3] {
    outer.map(|i| {
        let [t0, t1, t2] = turn;
        match i {
            0 => t0,
            1 => t1,
            _ => t2,
        }
    })
}

/// The turn undone.
fn inverse(turn: [usize; 3]) -> [usize; 3] {
    let [t0, t1, _] = turn;
    let at = |i: usize| {
        if t0 == i {
            0
        } else if t1 == i {
            1
        } else {
            2
        }
    };
    [at(0), at(1), at(2)]
}

/// The unit vector along axis `i`.
fn unit(i: usize) -> [f64; 3] {
    match i {
        0 => [1.0, 0.0, 0.0],
        1 => [0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    }
}

/// One leg of a joint's movement, in the frame of the part it goes to: a
/// turn, about the line through where the joint lands where it is a
/// freedom's one leg (a hinge, as a door turns; the owner, 2026-12-16
/// 22:06), or about the part's own centre, as it stands, where it is one of
/// several legs (a linkage, the legs along saying where it ends; rulings on
/// cad-core-104); or a slide.
#[derive(Clone, Copy)]
enum Step {
    Turn { by: Rot, about_landing: bool },
    Slide([f64; 3]),
}

/// Where a joint's freedoms put the part it comes from, in a state, from
/// where it rests (cad-core-101; the owner, 2026-12-16 20:35 to 20:39): its
/// legs in order, each in the frame of the part it goes to; or why it
/// cannot be placed.
struct Moved {
    /// The joint's path.
    name: String,
    /// The part the joint comes from, and the one it goes to.
    from: String,
    to: String,
    how: Result<Vec<Step>, String>,
}

/// The turn by `deg` about the unit direction `d`, right-handed.
fn turn_about(d: [f64; 3], deg: f64) -> Rot {
    let (s, c) = deg.to_radians().sin_cos();
    let [x, y, z] = d;
    let k = 1.0 - c;
    [
        [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
    ]
}

/// A turn that is a quarter-turn arrangement, each figure made exactly 0,
/// 1 or -1; `None` where it is not (the boxes turn only by quarter turns).
fn quarter(r: Rot) -> Option<Rot> {
    let snap = |v: f64| {
        [-1.0, 0.0, 1.0]
            .into_iter()
            .find(|q: &f64| (v - q).abs() < 1e-9)
    };
    let rows = r.map(|row| row.map(snap));
    let mut out = IDENTITY;
    for (o, row) in out.iter_mut().zip(rows) {
        let [a, b, c] = row;
        *o = [a?, b?, c?];
    }
    Some(out)
}

/// Which of a box's own axes lies along x, y and z, from its turn.
fn axes_of(r: Rot) -> [usize; 3] {
    r.map(|row| {
        let [a, b, _] = row;
        if a.abs() > 0.5 {
            0
        } else if b.abs() > 0.5 {
            1
        } else {
            2
        }
    })
}

/// Each joint's movement in `state`, from the values its freedoms are set
/// at there (`require … :at`, said `:when` the state or in every state): a
/// freedom of one leg goes its value along or about its direction; one of
/// several, each leg in step with the first; a freedom with no value here
/// stands where it rests. Joints none of whose freedoms has a value here
/// are left out.
fn motions(c: &Concept, state: &str) -> Vec<Moved> {
    let mut out = Vec::new();
    for j in &c.joints {
        let Some(k) = c.connections.iter().find(|k| k.name == j.name) else {
            continue;
        };
        let mut rot = IDENTITY;
        let mut steps: Vec<Step> = Vec::new();
        let mut said = false;
        let mut why: Option<String> = None;
        for f in &j.freedoms {
            let Some(r) = j.required.iter().find(|r| {
                r.subject == f.path
                    && r.figure.is_some()
                    && r.when.as_deref().is_none_or(|w| w == state)
            }) else {
                continue;
            };
            said = true;
            let Some(v) = r.figure.flatten() else {
                why = why.or_else(|| Some(format!("where `{}` stands is `?`", f.path)));
                continue;
            };
            // several legs move in step with the first
            let step = match f.legs.as_slice() {
                [_] => Some(v),
                [first, ..] => match first.distance.flatten() {
                    Some(d) if d.abs() > f64::EPSILON => Some(v / d),
                    Some(_) | None => None,
                },
                [] => None,
            };
            let Some(step) = step else {
                why = why.or_else(|| {
                    Some(format!(
                        "`{}`: its first leg's distance is `?`, so where the others stand is not known",
                        f.path
                    ))
                });
                continue;
            };
            for l in &f.legs {
                let d = super::movement::direction(l.axis, f.tilt);
                let by = if f.legs.len() == 1 {
                    Some(step)
                } else {
                    l.distance.flatten().map(|x| x * step)
                };
                let Some(by) = by else {
                    why = why.or_else(|| Some(format!("a leg of `{}` is `?`", f.path)));
                    continue;
                };
                if l.turn {
                    let by = turn_about(d, by);
                    rot = mul(by, rot);
                    steps.push(Step::Turn {
                        // a turn that is a quarter turn, made exact
                        by: quarter(by).unwrap_or(by),
                        about_landing: f.legs.len() == 1,
                    });
                } else {
                    steps.push(Step::Slide(scale(d, by)));
                }
            }
        }
        if !said {
            continue;
        }
        let how = match why {
            Some(w) => Err(w),
            None => quarter(rot).map(|_| steps).ok_or_else(|| {
                let set: Vec<String> = j
                    .required
                    .iter()
                    .filter(|r| {
                        matches!(r.figure, Some(Some(_)))
                            && r.when.as_deref().is_none_or(|w| w == state)
                    })
                    .map(|r| {
                        let unit = if r.angle { "deg" } else { "mm" };
                        format!(
                            "`{}` at {} {unit}",
                            r.subject,
                            r.figure.flatten().unwrap_or_default()
                        )
                    })
                    .collect();
                format!(
                    "{} is not a quarter turn: the boxes turn only by quarter turns",
                    set.join(" and ")
                )
            }),
        };
        out.push(Moved {
            name: j.name.clone(),
            from: k.ends.0.clone(),
            to: k.ends.1.clone(),
            how,
        });
    }
    out
}

/// A node's row, read from its line: count, spacing, axis.
fn row_of(n: &super::Node) -> Option<(u32, f64, usize)> {
    let r = n.row?;
    match (r.count, r.spacing) {
        (Some(count), Spacing::Said(spaced, axis)) => Some((count, spaced, axis)),
        (_, _) => None,
    }
}

impl Boxed<'_> {
    fn count(&self) -> u32 {
        let own = self.row.map_or(1, |(n, ..)| n);
        match &self.side {
            Some(x) => u32::try_from(x.parts.len()).map_or(0, |m| own.saturating_mul(m)),
            None => own,
        }
    }

    /// An interface's copy `i`: which copy of its part, and which of its own
    /// row on that copy.
    fn split(&self, i: u32) -> (u32, u32) {
        let own = self.row.map_or(1, |(n, ..)| n).max(1);
        (
            i.checked_div(own).unwrap_or_default(),
            i.checked_rem(own).unwrap_or_default(),
        )
    }

    /// Where copy `i` stands from where the row's landing puts it: the
    /// copies stand evenly about the landing, `:spaced` apart.
    fn copy_at(&self, i: u32) -> [f64; 3] {
        let Some((n, spaced, axis)) = self.row else {
            return [0.0; 3];
        };
        let from_middle = f64::from(i) - (f64::from(n) - 1.0) / 2.0;
        scale(unit(axis), from_middle * spaced)
    }

    fn label(&self, i: u32) -> String {
        if let Some(x) = &self.side {
            let (p, j) = self.split(i);
            let part = usize::try_from(p)
                .ok()
                .and_then(|p| x.parts.get(p))
                .map_or("", String::as_str);
            let name = self.path.rsplit('.').next().unwrap_or_default();
            return match self.row {
                Some(_) => format!("{part}.{name}[{}]", j.saturating_add(1)),
                None => format!("{part}.{name}"),
            };
        }
        if self.row.is_some() {
            format!("{}[{}]", self.path, i.saturating_add(1))
        } else {
            self.path.to_owned()
        }
    }
}

/// Every arrangement of the concept: each of the product's states (one,
/// unnamed, where none is declared) with each combination of the
/// alternatives taken; then, for each combination, each position of each
/// variation it takes, one arrangement each, not crossed with the product's
/// states or with each other (cad-core-091; receipt cad-core-090, answer
/// 2 (c)). `None` to arrange where the brief defines no part or assembly.
pub(super) fn arrange(c: &Concept, drafts: &[Draft]) -> Vec<Arrangement> {
    let boxy = |kind: &str| kind == "part" || kind == "assembly";
    if !c.nodes.iter().any(|n| boxy(n.kind)) {
        return Vec::new();
    }
    let all = c.states();
    let mut states: Vec<&str> = all
        .iter()
        .filter(|(_, a)| a.is_none())
        .map(|(s, _)| s.as_str())
        .collect();
    if states.is_empty() {
        states.push("");
    }
    let combos = combinations(c);
    let mut out = Vec::new();
    for state in &states {
        for taking in &combos {
            out.push(arrangement(c, drafts, state, taking.clone()));
        }
    }
    for taking in &combos {
        for (position, _) in all
            .iter()
            .filter(|(_, a)| a.is_some_and(|a| taking.iter().any(|t| t == a)))
        {
            out.push(arrangement(c, drafts, position, taking.clone()));
        }
    }
    not_fitted_here(&mut out);
    out
}

/// Each combination of the alternatives taken: per assembly not set aside,
/// the one chosen, else each still weighed in turn; the alternatives an
/// arrangement takes are those not inside one it does not take. A domain's
/// are each taken alone, not crossed (cad-core-092).
fn combinations(c: &Concept) -> Vec<Vec<String>> {
    let mut options: Vec<Vec<&str>> = Vec::new();
    let mut assemblies: Vec<&str> = Vec::new();
    for n in c.nodes.iter().filter(|n| n.kind == "alternative") {
        let parent = super::parent_of(&n.path);
        if !assemblies.contains(&parent) && c.holding(parent) != Holding::SetAside {
            assemblies.push(parent);
        }
    }
    for a in &assemblies {
        let under_a = c
            .nodes
            .iter()
            .filter(|n| n.kind == "alternative" && super::parent_of(&n.path) == *a);
        let chosen: Vec<&str> = under_a
            .clone()
            .filter(|n| matches!(n.mark, Some(Mark::Chosen(_))))
            .map(|n| n.path.as_str())
            .collect();
        if chosen.is_empty() {
            options.push(
                under_a
                    .filter(|n| matches!(n.mark, Some(Mark::Open(_))))
                    .map(|n| n.path.as_str())
                    .collect(),
            );
        } else {
            options.push(chosen);
        }
    }
    // a domain's variations, each alone with the alternatives it lies in,
    // not crossed (cad-core-092)
    if c.domain && !options.is_empty() {
        let mut out: Vec<Vec<String>> = Vec::new();
        for alt in options.iter().flatten() {
            let mut taken: Vec<String> = c
                .nodes
                .iter()
                .filter(|n| n.kind == "alternative" && under(alt, &n.path))
                .map(|n| n.path.clone())
                .collect();
            taken.push((*alt).to_owned());
            if !out.contains(&taken) {
                out.push(taken);
            }
        }
        return out;
    }
    let mut combos: Vec<Vec<&str>> = vec![Vec::new()];
    for opts in options {
        let mut next = Vec::new();
        for combo in &combos {
            for o in &opts {
                let mut one = combo.clone();
                one.push(*o);
                next.push(one);
            }
        }
        combos = next;
    }
    let mut out: Vec<Vec<String>> = Vec::new();
    for combo in combos {
        // an alternative inside one not taken is not taken either
        let taken: Vec<String> = combo
            .iter()
            .filter(|alt| {
                c.nodes
                    .iter()
                    .filter(|n| n.kind == "alternative" && under(alt, &n.path))
                    .all(|n| combo.contains(&n.path.as_str()))
            })
            .map(|s| (*s).to_owned())
            .collect();
        if !out.contains(&taken) {
            out.push(taken);
        }
    }
    out
}

/// Whether `path` is in an arrangement taking `taking`: every alternative it
/// lies in, itself included, is taken.
fn included(c: &Concept, path: &str, taking: &[String]) -> bool {
    c.nodes
        .iter()
        .filter(|n| n.kind == "alternative" && (n.path == path || under(path, &n.path)))
        .all(|n| taking.contains(&n.path))
}

/// One edge of a connection between two boxes: copy to copy, or each copy
/// of a row to the one box at the other end. `cA − cB = row + d` where `d`
/// is the landing's offset as the two boxes stand.
struct Edge {
    a: usize,
    b: usize,
    /// The row's offset of the copy, from A's side.
    row: [f64; 3],
    /// Where on B the connection's own box stands from B's centre, along
    /// the face: under A's copy where A is the row, else at the landing.
    foot: [f64; 3],
}

impl Edge {
    fn expected(&self, d: [f64; 3]) -> [f64; 3] {
        add(self.row, d)
    }
}

/// A part's or an assembly's own box, or why it has none: nothing guessed
/// (cad-core-056-R2), a count of `?` is not one, a spacing of `?` is not
/// zero. A part with a box is a sized part (cad-core-108; rulings on
/// cad-core-105): the first written is where the layout starts where no
/// `:datum` is stated.
fn own_extent(n: &super::Node) -> Result<[f64; 3], String> {
    match (n.envelope, n.kind, n.row) {
        // nothing guessed (cad-core-056-R2): a count of `?` is not
        // one, a spacing of `?` is not zero
        (_, _, Some(super::Row { count: None, .. })) => {
            Err(format!("`{}`: how many off is `?`", n.path))
        }
        (
            _,
            _,
            Some(super::Row {
                count: Some(count),
                spacing: Spacing::NotSaid,
            }),
        ) => Err(format!(
            "`{}` is {count} off: its spacing is not said yet",
            n.path
        )),
        (
            _,
            _,
            Some(super::Row {
                count: Some(count),
                spacing: Spacing::Open(_),
            }),
        ) => Err(format!("`{}` is {count} off: its spacing is `?`", n.path)),
        (Some([Some(l), Some(w), Some(h)]), _, _) => Ok([l, w, h]),
        (Some(_), _, _) => Err(format!("`{}` has a `?` in its envelope", n.path)),
        (None, "part", _) => Err(format!("`{}` has no envelope yet", n.path)),
        (None, _, _) => Err(format!(
            "`{}` is an assembly with no envelope of its own",
            n.path
        )),
    }
}

/// The paths of the parts and assemblies that have a box of their own
/// (`own_extent`), in the tree's order: what the nested print keeps the
/// layout's start first among (rulings on cad-core-108).
pub(super) fn sized(c: &Concept) -> Vec<&str> {
    c.nodes
        .iter()
        .filter(|n| (n.kind == "part" || n.kind == "assembly") && own_extent(n).is_ok())
        .map(|n| n.path.as_str())
        .collect()
}

fn arrangement(c: &Concept, drafts: &[Draft], state: &str, taking: Vec<String>) -> Arrangement {
    let when = (!state.is_empty()).then_some(state);
    // each connection holding, its carried end put as the carrier taken
    // (cad-core-054-R1), or why nothing carries it here
    let held: Vec<(Connection, Option<String>)> = c
        .connections
        .iter()
        .filter(|k| {
            k.holds_in(when) && included(c, &k.ends.0, &taking) && included(c, &k.ends.1, &taking)
        })
        .map(|k| match k.carried(&taking) {
            Ok(k) => (k, None),
            Err(why) => (k.clone(), Some(why)),
        })
        .collect();
    let active: Vec<&Connection> = held.iter().map(|(k, _)| k).collect();
    // each node in the tree's order, each interface after its part
    // (cad-core-070)
    let mut nodes: Vec<Boxed<'_>> = Vec::new();
    // an assembly's or a capability's interface after every part, on the
    // part that carries it (cad-core-071; cad-core-093, answer 2)
    let on_assembly = |n: &super::Node| {
        n.kind == "interface"
            && c.nodes.iter().any(|p| {
                p.path == super::parent_of(&n.path) && (p.kind == "assembly" || p.kind == "module")
            })
    };
    let in_order = c
        .nodes
        .iter()
        .filter(|n| included(c, &n.path, &taking) && !on_assembly(n))
        .chain(
            c.nodes
                .iter()
                .filter(|n| included(c, &n.path, &taking) && on_assembly(n)),
        );
    for n in in_order {
        if n.kind == "part" || n.kind == "assembly" {
            let extent = own_extent(n);
            nodes.push(Boxed {
                path: &n.path,
                part: n.kind == "part",
                extent,
                row: row_of(n),
                side: None,
            });
            continue;
        }
        let Some(spec) = n.interface.as_ref().filter(|_| n.kind == "interface") else {
            continue;
        };
        // the carrier taken of a click made to it, where it is an
        // assembly's: the part it stands on, and where on it
        let carrier = active
            .iter()
            .filter(|k| {
                k.sides
                    .as_ref()
                    .is_some_and(|(a, b)| *a == n.path || *b == n.path)
            })
            .flat_map(|k| k.by.iter())
            .find(|x| x.assembly == super::parent_of(&n.path));
        let carried = carrier.and_then(|x| {
            let (own, every) = super::said_in(x.every.as_ref(), &x.exceptions, when);
            own.and_then(|s| s.landing)
                .or_else(|| every.and_then(|s| s.landing))
        });
        let on = carried.and_then(|l| l.on).or(spec.on);
        let parent = carrier.map_or(super::parent_of(&n.path), |x| x.part.as_str());
        let Some((pi, pb)) = nodes
            .iter()
            .enumerate()
            .find(|(_, b)| b.path == parent && b.side.is_none())
        else {
            continue;
        };
        let parent_row = c
            .nodes
            .iter()
            .find(|p| p.path == parent)
            .and_then(|p| p.row);
        // where on its part's face: its own `:at`, else the click's that
        // brings a side to it (its position), else the face's centre
        let place: Result<[f64; 2], String> = match (carried.and_then(|l| l.at), spec.at) {
            (Some([Some(u), Some(v)]), _) | (None, Some([Some(u), Some(v)])) => Ok([u, v]),
            (Some(_), _) => Err(format!(
                "`{}`: where it sits on `{parent}` is `?` (`:at`)",
                n.path
            )),
            (None, Some(_)) => Err(format!("`{}`: {}", n.path, spec.open().unwrap_or_default())),
            (None, None) => active
                .iter()
                .filter(|k| k.sides.as_ref().is_some_and(|(_, b)| *b == n.path))
                .find_map(|k| k.host_at(when).map(|at| (k, at)))
                .map_or(Ok([0.0, 0.0]), |(k, at)| match at {
                    [Some(u), Some(v)] => Ok([u, v]),
                    [_, _] => Err(format!(
                        "`{}`: where `{}` sits on its part is `?` (`:at`)",
                        k.name, n.path
                    )),
                }),
        };
        let extent = match (
            parent_row,
            pb.row,
            &pb.extent,
            on,
            place.clone(),
            n.envelope,
            n.row,
        ) {
            // nothing guessed: how many there are is how many its part is
            (Some(_), None, Err(why), ..) => Err(why.clone()),
            (_, _, _, None, ..) => Err(format!(
                "where `{}` sits on its part is not said yet (`:on`)",
                n.path
            )),
            (_, _, _, _, Err(why), ..) => Err(why),
            (.., Some(super::Row { count: None, .. })) => {
                Err(format!("`{}`: how many off is `?`", n.path))
            }
            (
                ..,
                Some(super::Row {
                    count: Some(count),
                    spacing: Spacing::NotSaid,
                }),
            ) => Err(format!(
                "`{}` is {count} off: its spacing is not said yet",
                n.path
            )),
            (
                ..,
                Some(super::Row {
                    count: Some(count),
                    spacing: Spacing::Open(_),
                }),
            ) => Err(format!("`{}` is {count} off: its spacing is `?`", n.path)),
            (.., Some([Some(l), Some(w), Some(h)]), _) => Ok([l, w, h]),
            (.., Some(_), _) => Err(format!("`{}` has a `?` in its envelope", n.path)),
            (.., None, _) => Ok([0.0; 3]),
        };
        // an assembly's side carried by one part is labelled by its own
        // path, the public name (cad-core-071)
        let parts: Vec<String> = match carrier {
            Some(x) if pb.count() == 1 => vec![x.assembly.clone()],
            Some(_) | None => (0..pb.count()).map(|i| pb.label(i)).collect(),
        };
        nodes.push(Boxed {
            path: &n.path,
            part: false,
            extent,
            row: row_of(n),
            side: Some(SideOf {
                part: pi,
                parts,
                // where `:on` is not said its extent says why, and the face
                // is never read
                face: on.unwrap_or(Face::Top),
                at: place.unwrap_or_default(),
                sized: n.envelope.is_some(),
            }),
        });
    }
    let node_of = |p: &str| nodes.iter().position(|b| b.path == p);
    let mut instances: Vec<Instance> = Vec::new();
    for (i, b) in nodes.iter().enumerate() {
        if b.extent.is_ok() {
            for copy in 0..b.count() {
                instances.push(Instance { node: i, copy });
            }
        }
    }
    let inst = |node: usize, copy: u32| {
        instances
            .iter()
            .position(|x| x.node == node && x.copy == copy)
    };
    let extent = |i: usize| -> [f64; 3] {
        instances
            .get(i)
            .and_then(|x| nodes.get(x.node))
            .and_then(|b| b.extent.as_ref().ok().copied())
            .unwrap_or_default()
    };
    let uncarried = |ki: usize| held.get(ki).and_then(|(_, why)| why.clone());
    // each connection's edges, box to box
    let edges: Vec<Vec<Edge>> = active
        .iter()
        .enumerate()
        .map(|(ki, k)| {
            // a click's are its sides', paired below (cad-core-070)
            if uncarried(ki).is_some() || k.sides.is_some() {
                return Vec::new();
            }
            let (Some(na), Some(nb)) = (node_of(&k.ends.0), node_of(&k.ends.1)) else {
                return Vec::new();
            };
            let (Some(ba), Some(bb)) = (nodes.get(na), nodes.get(nb)) else {
                return Vec::new();
            };
            let mut out = Vec::new();
            match (ba.row.is_some(), bb.row.is_some()) {
                (true, true) => {
                    for i in 0..ba.count().min(bb.count()) {
                        if let (Some(a), Some(b)) = (inst(na, i), inst(nb, i)) {
                            out.push(Edge {
                                a,
                                b,
                                row: [0.0; 3],
                                foot: [0.0; 3],
                            });
                        }
                    }
                }
                (true, false) => {
                    for i in 0..ba.count() {
                        let row = ba.copy_at(i);
                        if let (Some(a), Some(b)) = (inst(na, i), inst(nb, 0)) {
                            out.push(Edge {
                                a,
                                b,
                                row,
                                foot: row,
                            });
                        }
                    }
                }
                (false, true) => {
                    for j in 0..bb.count() {
                        let row = bb.copy_at(j);
                        if let (Some(a), Some(b)) = (inst(na, 0), inst(nb, j)) {
                            out.push(Edge {
                                a,
                                b,
                                row: scale(row, -1.0),
                                foot: [0.0; 3],
                            });
                        }
                    }
                }
                (false, false) => {
                    if let (Some(a), Some(b)) = (inst(na, 0), inst(nb, 0)) {
                        out.push(Edge {
                            a,
                            b,
                            row: [0.0; 3],
                            foot: [0.0; 3],
                        });
                    }
                }
            }
            out
        })
        .collect();
    // each click's pairs of sides, in copy order along their rows
    // (cad-core-070): the side it comes from, then the one it goes to
    let clicks: Vec<Vec<(usize, usize)>> = active
        .iter()
        .map(|k| {
            let Some((sa, sb)) = &k.sides else {
                return Vec::new();
            };
            let (Some(na), Some(nb)) = (node_of(sa), node_of(sb)) else {
                return Vec::new();
            };
            let (Some(ba), Some(bb)) = (nodes.get(na), nodes.get(nb)) else {
                return Vec::new();
            };
            if ba.extent.is_err() || bb.extent.is_err() {
                return Vec::new();
            }
            (0..ba.count().min(bb.count()))
                .filter_map(|i| inst(na, i).zip(inst(nb, i)))
                .collect()
        })
        .collect();
    // each interface's copy tied to its part's copy, rigid: where it stands
    // from the part's centre in the part's own frame, on its face at its
    // place, its box outward, its own row about that place (cad-core-070)
    let mut mounts: Vec<(usize, usize, [f64; 3])> = Vec::new();
    for (ni, b) in nodes.iter().enumerate() {
        let (Some(x), Ok(e)) = (&b.side, &b.extent) else {
            continue;
        };
        let Some(Ok(pe)) = nodes.get(x.part).map(|p| p.extent.as_ref()) else {
            continue;
        };
        let n = normal(x.face);
        let (u, v) = plane(x.face);
        let [au, av] = x.at;
        let place = add(
            scale(n, (along(n, *pe) + along(n, *e)) / 2.0),
            add(scale(u, au), scale(v, av)),
        );
        for copy in 0..b.count() {
            let (p, j) = b.split(copy);
            if let (Some(si), Some(pi)) = (inst(ni, copy), inst(x.part, p)) {
                mounts.push((si, pi, add(place, b.copy_at(j))));
            }
        }
    }
    let turn = |k: &Connection| k.turn_in(when).map_or(UPRIGHT, super::Turn::axes);
    // where a joint's freedoms put its part in this state (cad-core-101)
    // a joint's value moves the part that carries it, as it moves a part
    // joined directly (rulings on cad-core-110, question 3): its ends as
    // the carriers taken put them
    let moved: Vec<Moved> = motions(c, state)
        .into_iter()
        .map(|mut m| {
            if let Some(k) = active.iter().find(|k| k.name == m.name) {
                m.from.clone_from(&k.ends.0);
                m.to.clone_from(&k.ends.1);
            }
            m
        })
        .collect();
    // the part an instance is of, and where it stands from that part's
    // centre in the part's own frame
    let part_local = |i: usize| -> Option<(&str, [f64; 3])> {
        let x = instances.get(i)?;
        let b = nodes.get(x.node)?;
        match &b.side {
            Some(side) => {
                let local = mounts.iter().find(|(si, ..)| *si == i).map(|(.., l)| *l)?;
                Some((nodes.get(side.part)?.path, local))
            }
            None => Some((b.path, [0.0; 3])),
        }
    };
    // where the joint `m` lands, in the frame of the part it goes to
    // standing at `rb`, the part it comes from standing at `ra`, its centre
    // `apart` from that part's: the place where the two parts meet, which
    // the line a turn of one leg is about passes through (the owner,
    // 2026-12-16 22:06; cad-core-106); `None` where it is not said
    let landing_of = |m: &Moved, ra: Rot, rb: Rot, apart: [f64; 3]| -> Option<[f64; 3]> {
        let k = active
            .iter()
            .copied()
            .find(|k| k.name == m.name)
            .or_else(|| c.connections.iter().find(|k| k.name == m.name))?;
        // a click: where the side it goes to stands on its part
        if let Some((_, to_side)) = &k.sides {
            let i = inst(node_of(to_side)?, 0)?;
            return part_local(i).map(|(_, l)| l);
        }
        if k.open_in(when).is_some() {
            return None;
        }
        let landing = k.landing_in(when)?;
        let (on, ..) = landing.faces()?;
        let n = normal(on);
        let axes_a = axes_of(ra);
        let ea = nodes
            .get(node_of(&m.from)?)?
            .extent
            .as_ref()
            .ok()
            .copied()?;
        let between = k
            .envelope()
            .flatten()
            .map_or(0.0, |size| along(n, standing_extent(axes_a, size)));
        let back = scale(n, along(n, standing_extent(axes_a, ea)) / 2.0 + between);
        // on the face of the part it goes to: the part it comes from stands
        // off it, or, inside, flush on it from within
        let meet = if landing.inside {
            add(apart, back)
        } else {
            sub(apart, back)
        };
        Some(apply(transpose(rb), meet))
    };
    // where `other` stands, read from `from` standing at `st`, `rest`
    // being where it would stand at rest: moved as the joint between their
    // two parts is in this state, leg by leg in the frame of the part it
    // goes to, a turn of one leg about where the joint lands and one of
    // several about the part's own centre; or why it cannot be placed;
    // `rest` itself where no joint between them moves
    let relate = |from: usize,
                  st: Standing,
                  other: usize,
                  rest: Standing|
     -> Result<Standing, (String, String)> {
        let (Some((pf, lf)), Some((po, lo))) = (part_local(from), part_local(other)) else {
            return Ok(rest);
        };
        let Some(m) = moved
            .iter()
            .find(|m| pf != po && ((m.from == po && m.to == pf) || (m.from == pf && m.to == po)))
        else {
            return Ok(rest);
        };
        let steps = m.how.clone().map_err(|why| (m.name.clone(), why))?;
        let pose = |x: Standing, local: [f64; 3]| (x.rot, sub(x.centre, apply(x.rot, local)));
        let other_comes = m.from == po;
        let ((ra, ca), (rb, cb)) = if other_comes {
            (pose(rest, lo), pose(st, lf))
        } else {
            (pose(st, lf), pose(rest, lo))
        };
        // the part it comes from, in the frame of the part it goes to, at
        // rest and then moved leg by leg
        let mut r_rel = mul(transpose(rb), ra);
        let mut p_rel = apply(transpose(rb), sub(ca, cb));
        for step in steps {
            match step {
                Step::Turn { by, about_landing } => {
                    r_rel = mul(by, r_rel);
                    if about_landing && by != IDENTITY {
                        let at = landing_of(m, ra, rb, sub(ca, cb)).ok_or_else(|| {
                            (
                                m.name.clone(),
                                "where it lands is not said yet: a turn is about the line through the place where its two parts meet".to_owned(),
                            )
                        })?;
                        p_rel = add(at, apply(by, sub(p_rel, at)));
                    }
                }
                Step::Slide(d) => p_rel = add(p_rel, d),
            }
        }
        let r_rel = quarter(r_rel).unwrap_or(r_rel);
        let (rot, centre) = if other_comes {
            let r = mul(rb, r_rel);
            (r, add(cb, apply(rb, p_rel)))
        } else {
            let r = mul(ra, transpose(r_rel));
            (r, sub(ca, apply(r, p_rel)))
        };
        Ok(Standing {
            centre: add(centre, apply(rot, lo)),
            axes: axes_of(rot),
            rot,
        })
    };
    // each instance a joint's movement keeps from its place, and why
    let mut kept: Vec<(usize, String)> = Vec::new();
    // the landing's offset, cA − cB, with A and B standing as given
    let landed = |k: &Connection, e: &Edge, axes_a: [usize; 3], axes_b: [usize; 3]| {
        // a figure of `?` places nothing (cad-core-056-R2)
        if k.open_in(when).is_some() {
            return None;
        }
        let landing = k.landing_in(when)?;
        let (on, _from, at) = landing.faces()?;
        let ea = standing_extent(axes_a, extent(e.a));
        let eb = standing_extent(axes_b, extent(e.b));
        // the connection's own size, standing as the part that brings it
        // stands (cad-core-068, reversing rulings on cad-core-060, point 2)
        let between = k
            .envelope()
            .flatten()
            .map_or(0.0, |size| along(normal(on), standing_extent(axes_a, size)));
        // inside the part it goes to (cad-core-097)
        if landing.inside {
            return Some(e.expected(inward(on, at, ea, eb, between)));
        }
        Some(e.expected(offset(on, at, ea, eb, between)))
    };
    let face_of = |i: usize| {
        instances
            .get(i)
            .and_then(|x| nodes.get(x.node))
            .and_then(|n| n.side.as_ref())
            .map(|x| x.face)
    };
    // a slider clicked to a slideway rests with its own end at the track's
    // start, the end that positive travel leaves from: the freedom's nought
    // (the owner, 2026-12-17 10:00; rulings on cad-core-106): from where the
    // click puts the two sides' middles level, how far along the track the
    // slider is to move, the track's direction as it stands, the track's
    // length and the slider's part's along it, and that part's instance;
    // `None` where the pair is not slideway in slideway. Where the joint
    // between the two parts has a freedom written against the track's own
    // direction, the start is the far end, the end positive travel leaves
    // from by the freedom (rulings on cad-core-107, 1); the slider's length
    // is its side's own envelope where one is given, its part's where not
    // (rulings on cad-core-107, 2), and the slider is named by that
    let at_start =
        |k: &Connection, (a, b): (usize, usize), sa: Standing, sb: Standing| -> Option<Rest> {
            let (pa, pb) = k.sides.as_ref()?;
            let spec = |p: &str| {
                c.nodes
                    .iter()
                    .find(|n| n.path == p)
                    .and_then(|n| n.interface.as_ref())
            };
            let slideway = |p: &str| spec(p).and_then(|s| s.offers) == Some("slideway");
            if !(slideway(pa) && slideway(pb)) {
                return None;
            }
            let track_dir = apply(sb.rot, super::movement::interface_axis(spec(pb)?)?);
            let track = along(track_dir, standing_extent(sb.axes, extent(b)));
            let (_, part, local) = mounts.iter().copied().find(|(si, ..)| *si == a)?;
            let path_of = |i: usize| {
                instances
                    .get(i)
                    .and_then(|x| nodes.get(x.node))
                    .map(|n| n.path)
            };
            let sized = instances
                .get(a)
                .and_then(|x| nodes.get(x.node))
                .and_then(|n| n.side.as_ref())
                .is_some_and(|x| x.sized);
            let (slider, named) = if sized {
                (
                    along(track_dir, standing_extent(sa.axes, extent(a))),
                    pa.clone(),
                )
            } else {
                (
                    along(track_dir, standing_extent(sa.axes, extent(part))),
                    path_of(part)?.to_owned(),
                )
            };
            let against = {
                let slider_part = path_of(part)?;
                let track_part = mounts
                    .iter()
                    .find(|(si, ..)| *si == b)
                    .and_then(|(_, p, _)| path_of(*p))?;
                c.joints.iter().find_map(|j| {
                    let jk = c.connections.iter().find(|x| x.name == j.name)?;
                    // the freedom moves the joint's subject against the part it
                    // goes to: where the slider is that part, the other way
                    let (rot, flip) = if jk.ends == (slider_part.to_owned(), track_part.to_owned())
                    {
                        (sb.rot, 1.0)
                    } else if jk.ends == (track_part.to_owned(), slider_part.to_owned()) {
                        (sa.rot, -1.0)
                    } else {
                        return None;
                    };
                    j.freedoms.iter().find_map(|f| {
                        let [leg] = f.legs.as_slice() else {
                            return None;
                        };
                        if leg.turn {
                            return None;
                        }
                        let along_track = dot(
                            apply(rot, super::movement::direction(leg.axis, f.tilt)),
                            track_dir,
                        );
                        if along_track.abs() < 0.5 {
                            return None;
                        }
                        let sense = match leg.distance {
                            Some(Some(d)) if d < 0.0 => -1.0,
                            Some(_) | None => 1.0,
                        };
                        Some(sense * flip * along_track < 0.0)
                    })
                })
            }
            .unwrap_or(false);
            let dir = if against {
                scale(track_dir, -1.0)
            } else {
                track_dir
            };
            let centre = if sized {
                sa.centre
            } else {
                sub(sa.centre, apply(sa.rot, local))
            };
            let shift = dot(sb.centre, dir) - track / 2.0 + slider / 2.0 - dot(centre, dir);
            Some(Rest {
                shift,
                dir,
                track,
                slider,
                against,
                named,
            })
        };
    // two sides of a click face to face (cad-core-070): where the one not
    // yet placed stands from `from`, the one that is (the side gone to,
    // where `from_b`), as the part that comes stands turned on the other;
    // a slider at rest at its track's start (cad-core-107); or why they do
    // not meet
    let meet = |k: &Connection,
                (a, b): (usize, usize),
                from_b: bool,
                from: Standing|
     -> Result<Standing, String> {
        let (Some(fa), Some(fb)) = (face_of(a), face_of(b)) else {
            return Err("a click joins two sides".to_owned());
        };
        let r = turned(k.turn_in(when));
        let t = turn(k);
        let (ra, rb, axes_a, axes_b) = if from_b {
            (mul(from.rot, r), from.rot, compose(from.axes, t), from.axes)
        } else {
            (
                from.rot,
                mul(from.rot, transpose(r)),
                from.axes,
                compose(from.axes, inverse(t)),
            )
        };
        let (na, nb) = (apply(ra, normal(fa)), apply(rb, normal(fb)));
        if length(add(na, nb)) > TOLERANCE {
            let (pa, pb) = k
                .sides
                .as_ref()
                .map(|(x, y)| (x.as_str(), y.as_str()))
                .unwrap_or_default();
            return Err(format!(
                "`{pa}` faces {} and `{pb}` faces {} as their parts stand: the two sides do not meet face to face",
                facing(na),
                facing(nb)
            ));
        }
        let (ea, eb) = (
            standing_extent(axes_a, extent(a)),
            standing_extent(axes_b, extent(b)),
        );
        let d = scale(nb, (along(nb, eb) + along(nb, ea)) / 2.0);
        let (sa, sb) = if from_b {
            (
                Standing {
                    centre: add(from.centre, d),
                    axes: axes_a,
                    rot: ra,
                },
                from,
            )
        } else {
            (
                from,
                Standing {
                    centre: sub(from.centre, d),
                    axes: axes_b,
                    rot: rb,
                },
            )
        };
        let shift =
            at_start(k, (a, b), sa, sb).map_or([0.0; 3], |rest| scale(rest.dir, rest.shift));
        Ok(if from_b {
            Standing {
                centre: add(sa.centre, shift),
                ..sa
            }
        } else {
            Standing {
                centre: sub(sb.centre, shift),
                ..sb
            }
        })
    };

    // breadth first from the datum where one is stated, whatever the order
    // written, else from the tree's first box (cad-core-108; rulings on
    // cad-core-105); a datum with no box places nothing, and says why
    let mut placed: Vec<Option<Standing>> = vec![None; instances.len()];
    let mut order: Vec<usize> = Vec::new();
    // (connection, edge, the box it placed)
    let mut placed_by: Vec<(usize, usize, usize)> = Vec::new();
    let (root, ground): (Option<usize>, Option<Ground>) = match c.datum.as_deref() {
        Some(p) => match nodes
            .iter()
            .position(|b| b.path == p && b.side.is_none())
            .map(|r| (r, nodes.get(r).map(|b| &b.extent)))
        {
            Some((r, Some(Ok(_)))) => (Some(r), Some(Ok((p.to_owned(), true)))),
            Some((_, Some(Err(why)))) => (
                None,
                Some(Err(format!("the datum {why}, so nothing is placed"))),
            ),
            Some((_, None)) | None => (
                None,
                Some(Err(format!(
                    "the datum `{p}` is not in this arrangement, so nothing is placed"
                ))),
            ),
        },
        None => {
            let r = nodes
                .iter()
                .position(|b| b.extent.is_ok() && b.side.is_none());
            let first = r
                .and_then(|r| nodes.get(r))
                .map(|b| Ok((b.path.to_owned(), false)));
            (r, first)
        }
    };
    let root_name = root.and_then(|r| nodes.get(r)).map_or("", |b| b.path);
    // why nothing reaches a box: the datum that places nothing, or no
    // connection from where the layout starts
    let unreached_why = || match &ground {
        Some(Err(why)) => why.clone(),
        Some(Ok(_)) | None => {
            format!("no connection with a landing reaches it from `{root_name}`")
        }
    };
    // a datum inside another part (rulings on cad-core-108): it stands
    // where the part it lies inside would put it, that part standing as the
    // first box does, and so on outward through each `:inside` landing; the
    // outer is then placed from it by the same landing read the other way,
    // so every box stands where it does with the outer as the start
    let lies_inside = |i: usize| -> Option<(usize, usize)> {
        active.iter().enumerate().find_map(|(ki, k)| {
            if k.released_in(when) || !k.landing_in(when).is_some_and(|l| l.inside) {
                return None;
            }
            let at = edges.get(ki)?.iter().position(|e| e.a == i)?;
            Some((ki, at))
        })
    };
    let seed = |i: usize| -> Option<Standing> {
        let mut chain: Vec<(usize, usize)> = Vec::new();
        let mut at = i;
        while let Some((ki, ei)) = lies_inside(at) {
            let e = edges.get(ki)?.get(ei)?;
            if chain.len() >= instances.len() || e.b == i {
                return None;
            }
            chain.push((ki, ei));
            at = e.b;
        }
        let mut from = Standing {
            centre: scale(extent(at), 0.5),
            axes: UPRIGHT,
            rot: IDENTITY,
        };
        for (ki, ei) in chain.into_iter().rev() {
            let (k, e) = (active.get(ki)?, edges.get(ki)?.get(ei)?);
            let axes_a = compose(from.axes, turn(k));
            let d = landed(k, e, axes_a, from.axes)?;
            let rest = Standing {
                centre: add(from.centre, d),
                axes: axes_a,
                rot: mul(from.rot, turned(k.turn_in(when))),
            };
            from = relate(e.b, from, e.a, rest).ok()?;
        }
        (at != i).then_some(from)
    };
    if let Some((r, b)) = root.and_then(|r| nodes.get(r).map(|b| (r, b))) {
        let half = scale(b.extent.as_ref().ok().copied().unwrap_or_default(), 0.5);
        let inner = (c.datum.is_some() && b.count() == 1)
            .then(|| inst(r, 0).and_then(seed))
            .flatten();
        for copy in 0..b.count() {
            if let (Some(i), Some(slot)) =
                (inst(r, copy), inst(r, copy).and_then(|i| placed.get_mut(i)))
            {
                *slot = Some(inner.unwrap_or(Standing {
                    centre: add(half, b.copy_at(copy)),
                    axes: UPRIGHT,
                    rot: IDENTITY,
                }));
                order.push(i);
                flood(i, &mut placed, &mut order, &mounts);
            }
        }
    }
    let mut next = 0;
    while let Some(u) = order.get(next).copied() {
        next = next.saturating_add(1);
        for (ki, k) in active.iter().enumerate() {
            if k.released_in(when) {
                continue;
            }
            for (ei, e) in edges.get(ki).into_iter().flatten().enumerate() {
                let other = if e.a == u {
                    e.b
                } else if e.b == u {
                    e.a
                } else {
                    continue;
                };
                if placed.get(other).copied().flatten().is_some() {
                    continue;
                }
                let Some(from) = placed.get(u).copied().flatten() else {
                    continue;
                };
                let t = turn(k);
                let (axes_a, axes_b) = if other == e.a {
                    (compose(from.axes, t), from.axes)
                } else {
                    (from.axes, compose(from.axes, inverse(t)))
                };
                let Some(d) = landed(k, e, axes_a, axes_b) else {
                    continue;
                };
                let r = turned(k.turn_in(when));
                let standing = if other == e.a {
                    Standing {
                        centre: add(from.centre, d),
                        axes: axes_a,
                        rot: mul(from.rot, r),
                    }
                } else {
                    Standing {
                        centre: sub(from.centre, d),
                        axes: axes_b,
                        rot: mul(from.rot, transpose(r)),
                    }
                };
                let standing = match relate(u, from, other, standing) {
                    Ok(s) => s,
                    Err((name, why)) => {
                        let why = format!("`{name}`: {why}");
                        for (_, part, _) in mounts.iter().filter(|(si, ..)| *si == other) {
                            kept.push((*part, why.clone()));
                        }
                        kept.push((other, why));
                        continue;
                    }
                };
                if let Some(slot) = placed.get_mut(other) {
                    *slot = Some(standing);
                }
                order.push(other);
                placed_by.push((ki, ei, other));
                flood(other, &mut placed, &mut order, &mounts);
            }
            // a click: its pairs of sides, face to face (cad-core-070)
            for (pi, (a, b)) in clicks.get(ki).into_iter().flatten().copied().enumerate() {
                let other = if a == u {
                    b
                } else if b == u {
                    a
                } else {
                    continue;
                };
                if placed.get(other).copied().flatten().is_some() {
                    continue;
                }
                let Some(from) = placed.get(u).copied().flatten() else {
                    continue;
                };
                let Ok(standing) = meet(k, (a, b), u == b, from) else {
                    continue;
                };
                let standing = match relate(u, from, other, standing) {
                    Ok(s) => s,
                    Err((name, why)) => {
                        let why = format!("`{name}`: {why}");
                        for (_, part, _) in mounts.iter().filter(|(si, ..)| *si == other) {
                            kept.push((*part, why.clone()));
                        }
                        kept.push((other, why));
                        continue;
                    }
                };
                if let Some(slot) = placed.get_mut(other) {
                    *slot = Some(standing);
                }
                order.push(other);
                placed_by.push((ki, pi, other));
                flood(other, &mut placed, &mut order, &mounts);
            }
        }
    }
    let at = |i: usize| placed.get(i).copied().flatten();
    let every = every_state(c, &taking);
    let named_states: Vec<&str> = every.iter().map(String::as_str).collect();
    // what is joined to what, each by its connection and whether it moves
    // in this state; an interface tied to its part, rigid (cad-core-070)
    let mut joins: Vec<(usize, bool, usize, usize)> = Vec::new();
    for (ki, k) in active.iter().enumerate() {
        if k.released_in(when) || uncarried(ki).is_some() {
            continue;
        }
        let moves = k.moves_in(when).is_some() && !k.moves_in_every(&named_states);
        for e in edges.get(ki).into_iter().flatten() {
            joins.push((ki, moves, e.a, e.b));
        }
        for (a, b) in clicks.get(ki).into_iter().flatten().copied() {
            joins.push((ki, moves, a, b));
        }
    }
    joins.extend(mounts.iter().map(|(si, pi, _)| (0, false, *si, *pi)));
    let free_at = free_to_move(
        &active,
        &joins,
        when,
        root.map(|r| {
            (0..nodes.get(r).map_or(0, Boxed::count)).filter_map(move |copy| inst(r, copy))
        })
        .into_iter()
        .flatten()
        .collect(),
        instances.len(),
    );
    // a brief that states a joint: what the derivation finds free, not
    // what the old word allows (cad-core-101 S7)
    let derived = (!c.joints.is_empty()).then(|| super::movement::free_parts(c, state));
    let mut free: Vec<(String, String)> = free_at
        .iter()
        .filter(|(i, _)| at(*i).is_some())
        .filter_map(|(i, why)| {
            let x = instances.get(*i)?;
            Some((nodes.get(x.node)?.label(x.copy), why.clone()))
        })
        .collect();
    if let Some(derived) = derived {
        free = derived
            .into_iter()
            .filter(|(p, _)| node_of(p).is_some_and(|n| inst(n, 0).and_then(at).is_some()))
            .collect();
    }

    // why a joint's movement keeps an instance from its place
    // (cad-core-101)
    let kept_why = |i: usize| kept.iter().find(|(x, _)| *x == i).map(|(_, w)| w.clone());
    // a side that cannot stand, the side gone to first: why
    let side_why = |k: &Connection| -> Option<String> {
        let (sa, sb) = k.sides.as_ref()?;
        [sb, sa].into_iter().find_map(|p| {
            node_of(p)
                .and_then(|i| nodes.get(i))
                .and_then(|b| b.extent.clone().err())
        })
    };
    // the part a side's instance stands on, by path and by label
    let part_of = |i: usize| -> Option<(&str, String)> {
        let x = instances.get(i)?;
        let b = nodes.get(x.node)?;
        let side = b.side.as_ref()?;
        let (p, _) = b.split(x.copy);
        let label = side.parts.get(usize::try_from(p).ok()?)?.clone();
        Some((nodes.get(side.part)?.path, label))
    };
    let label_of = |i: usize| {
        instances
            .get(i)
            .and_then(|x| Some(nodes.get(x.node)?.label(x.copy)))
            .unwrap_or_default()
    };
    // what a click does (cad-core-070): its first pair places what comes,
    // the rest are checked, face to face; a side that cannot stand, or a
    // part with no box, places nothing across it
    let click_closure = |ki: usize,
                         k: &Connection,
                         unreached: &mut Vec<(String, String)>,
                         gaps: &mut Vec<(String, [f64; 3], [f64; 3])>|
     -> Closure {
        if let Some(why) = side_why(k) {
            return Closure::NotPlaced(why);
        }
        let end = |p: &str| node_of(p).and_then(|n| nodes.get(n)).map(|b| &b.extent);
        match (end(&k.ends.0), end(&k.ends.1)) {
            (Some(Err(why)), _) | (_, Some(Err(why))) => return Closure::NotPlaced(why.clone()),
            (Some(Ok(_)), Some(Ok(_))) => {}
            (_, _) => return Closure::NotPlaced("an end is not in this arrangement".to_owned()),
        }
        let mut places: Option<String> = None;
        let mut found: Option<Closure> = None;
        for (pi, (a, b)) in clicks.get(ki).into_iter().flatten().copied().enumerate() {
            if let Some((.., i)) = placed_by.iter().find(|(j, f, _)| (*j, *f) == (ki, pi)) {
                places = places.or_else(|| part_of(*i).map(|(p, _)| p.to_owned()));
                continue;
            }
            match (at(a), at(b)) {
                (Some(sa), Some(sb)) => match meet(k, (a, b), true, sb)
                    .and_then(|x| relate(b, sb, a, x).map_err(|(n, why)| format!("`{n}`: {why}")))
                {
                    Err(why) => {
                        found = found.or(Some(Closure::Misaligned(why)));
                    }
                    Ok(expected) => {
                        let same = (0..3)
                            .all(|i| length(sub(row(sa.rot, i), row(expected.rot, i))) < TOLERANCE);
                        if !same {
                            let said = k
                                .turn_in(when)
                                .map_or_else(|| "not turned".to_owned(), ToString::to_string);
                            found = found.or(Some(Closure::Misaligned(format!(
                                "it says `{}` stands {said} on `{}`, and the boxes another connection placed stand otherwise",
                                k.ends.0, k.ends.1
                            ))));
                            continue;
                        }
                        let [g0, g1, g2] = sub(sa.centre, expected.centre);
                        if [g0, g1, g2].iter().any(|g| g.abs() > TOLERANCE) && found.is_none() {
                            gaps.push((
                                k.name.clone(),
                                expected.centre.map(clean),
                                sa.centre.map(clean),
                            ));
                            found = Some(Closure::Gap([clean(g0), clean(g1), clean(g2)]));
                        }
                    }
                },
                (Some(placed_side), None) | (None, Some(placed_side)) => {
                    // why the other did not follow: the two do not meet, a
                    // joint's movement keeps it from its place
                    // (cad-core-101), or nothing reaches it
                    let short = if at(a).is_none() { a } else { b };
                    let why = meet(k, (a, b), at(b).is_some(), placed_side)
                        .err()
                        .or_else(|| kept_why(short));
                    if found.is_none()
                        && why.is_none()
                        && let Some((_, l)) = part_of(short)
                    {
                        unreached.push((k.name.clone(), l));
                    }
                    found = found.or(Some(Closure::NotPlaced(why.unwrap_or_else(unreached_why))));
                }
                (None, None) => {
                    if let Some(why) = kept_why(a).or_else(|| kept_why(b)) {
                        found = found.or(Some(Closure::NotPlaced(why)));
                        continue;
                    }
                    if found.is_none()
                        && let Some((_, l)) = part_of(a)
                    {
                        unreached.push((k.name.clone(), l));
                    }
                    found = found.or(Some(Closure::NotPlaced(unreached_why())));
                }
            }
        }
        found.unwrap_or_else(|| places.map_or(Closure::Closes, Closure::Places))
    };
    let mut closures = Vec::new();
    let mut gaps = Vec::new();
    // each connection not reached, by name, and the end it does not reach
    let mut unreached: Vec<(String, String)> = Vec::new();
    for (ki, k) in active.iter().enumerate() {
        let (a, b) = (k.ends.0.as_str(), k.ends.1.as_str());
        let end = |p: &str| {
            node_of(p)
                .and_then(|n| nodes.get(n))
                .map(|nb| nb.extent.clone())
        };
        let closure = if let Some(why) = uncarried(ki) {
            Closure::NotPlaced(why)
        } else if k.released_in(when) {
            Closure::Released
        } else if let Some(why) = k.open_in(when) {
            Closure::NotPlaced(why)
        } else if k.sides.is_some() {
            click_closure(ki, k, &mut unreached, &mut gaps)
        } else if k.landing_in(when).and_then(|l| l.faces()).is_none() {
            Closure::NotPlaced("where it lands is not said yet".to_owned())
        } else {
            match (end(a), end(b)) {
                (Some(Err(why)), _) | (_, Some(Err(why))) => Closure::NotPlaced(why),
                (Some(Ok(_)), Some(Ok(_))) => {
                    let mut places: Option<String> = None;
                    let mut found: Option<Closure> = None;
                    for (ei, e) in edges.get(ki).into_iter().flatten().enumerate() {
                        if let Some((.., i)) =
                            placed_by.iter().find(|(j, f, _)| (*j, *f) == (ki, ei))
                        {
                            let path = instances
                                .get(*i)
                                .and_then(|x| nodes.get(x.node))
                                .map(|nb| nb.path.to_owned());
                            places = places.or(path);
                            continue;
                        }
                        let (Some(sa), Some(sb)) = (at(e.a), at(e.b)) else {
                            let short = if at(e.a).is_none() { e.a } else { e.b };
                            if let Some(why) = kept_why(short) {
                                found = found.or(Some(Closure::NotPlaced(why)));
                                continue;
                            }
                            if found.is_none()
                                && let Some(l) = instances
                                    .get(short)
                                    .and_then(|x| Some(nodes.get(x.node)?.label(x.copy)))
                            {
                                unreached.push((k.name.clone(), l));
                            }
                            found = found.or(Some(Closure::NotPlaced(unreached_why())));
                            continue;
                        };
                        let t = turn(k);
                        let axes_a = compose(sb.axes, t);
                        let Some(d) = landed(k, e, axes_a, sb.axes) else {
                            continue;
                        };
                        // where it would stand from the other, moved as a
                        // joint between the two is here (cad-core-101)
                        let rest = Standing {
                            centre: add(sb.centre, d),
                            axes: axes_a,
                            rot: mul(sb.rot, turned(k.turn_in(when))),
                        };
                        let Ok(expected) = relate(e.b, sb, e.a, rest) else {
                            continue;
                        };
                        if sa.axes != expected.axes {
                            let said = k
                                .turn_in(when)
                                .map_or_else(|| "not turned".to_owned(), ToString::to_string);
                            found = found.or(Some(Closure::Misaligned(format!(
                                "it says `{a}` stands {said} on `{b}`, and the boxes another connection placed stand otherwise"
                            ))));
                            continue;
                        }
                        let [g0, g1, g2] = sub(sa.centre, expected.centre);
                        if [g0, g1, g2].iter().any(|g| g.abs() > TOLERANCE) && found.is_none() {
                            // the middle of the face the part comes from
                            // lands with, where it should be and where it is
                            if let Some((on, ..)) = k.landing_in(when).and_then(|l| l.faces()) {
                                // inside, the face it lands with faces as
                                // the face it lands on does (cad-core-097)
                                let n = if k.inside_in(when) {
                                    scale(normal(on), -1.0)
                                } else {
                                    normal(on)
                                };
                                let foot =
                                    scale(n, along(n, standing_extent(sa.axes, extent(e.a))) / 2.0);
                                gaps.push((
                                    k.name.clone(),
                                    sub(expected.centre, foot).map(clean),
                                    sub(sa.centre, foot).map(clean),
                                ));
                            }
                            found = Some(Closure::Gap([clean(g0), clean(g1), clean(g2)]));
                        }
                    }
                    found.unwrap_or_else(|| places.map_or(Closure::Closes, Closure::Places))
                }
                (_, _) => Closure::NotPlaced("an end is not in this arrangement".to_owned()),
            }
        };
        closures.push((k.name.clone(), closure));
    }

    // where each interface's first copy stands (cad-core-101)
    let sites: Vec<(String, [f64; 3])> = nodes
        .iter()
        .enumerate()
        .filter(|(_, b)| b.side.is_some())
        .filter_map(|(ni, b)| Some((b.path.to_owned(), inst(ni, 0).and_then(at)?.centre)))
        .collect();
    // each slideway click's track and slider, both placed (cad-core-107)
    let tracks: Vec<(String, String, f64, f64, bool)> = active
        .iter()
        .enumerate()
        .filter(|(_, k)| !k.released_in(when))
        .filter_map(|(ki, k)| {
            let (a, b) = clicks.get(ki)?.first().copied()?;
            let rest = at_start(k, (a, b), at(a)?, at(b)?)?;
            Some((
                k.name.clone(),
                rest.named,
                clean(rest.track),
                clean(rest.slider),
                rest.against,
            ))
        })
        .collect();
    let mut boxes: Vec<(String, [f64; 3], [f64; 3])> = Vec::new();
    // the base path of each box, for what lies under what
    let mut of: Vec<&str> = Vec::new();
    let mut unplaced = Vec::new();
    let mut clearances = Vec::new();
    let mut side_boxes: Vec<String> = Vec::new();
    let part_placed = |p: usize| {
        (0..nodes.get(p).map_or(0, Boxed::count)).any(|i| inst(p, i).and_then(at).is_some())
    };
    for (ni, b) in nodes.iter().enumerate() {
        // an interface (cad-core-070): each copy placed, drawn where it has
        // a box; where it cannot stand while its part is placed, said so
        if let Some(x) = &b.side {
            match &b.extent {
                Err(why) => {
                    if part_placed(x.part) {
                        unplaced.push((b.path.to_owned(), why.clone()));
                    }
                }
                Ok(e) => {
                    for copy in 0..b.count() {
                        let Some(st) = inst(ni, copy).and_then(at) else {
                            continue;
                        };
                        if !x.sized {
                            continue;
                        }
                        let half = scale(standing_extent(st.axes, *e), 0.5);
                        let label = b.label(copy);
                        boxes.push((
                            label.clone(),
                            sub(st.centre, half).map(clean),
                            add(st.centre, half).map(clean),
                        ));
                        of.push(b.path);
                        side_boxes.push(label);
                    }
                }
            }
            continue;
        }
        let Ok(e) = &b.extent else {
            if b.part
                && let Err(why) = &b.extent
            {
                unplaced.push((b.path.to_owned(), why.clone()));
            }
            continue;
        };
        let mut spans: Vec<([f64; 3], [f64; 3])> = Vec::new();
        for copy in 0..b.count() {
            match inst(ni, copy).and_then(at) {
                Some(st) => {
                    let half = scale(standing_extent(st.axes, *e), 0.5);
                    let lo = sub(st.centre, half).map(clean);
                    let hi = add(st.centre, half).map(clean);
                    boxes.push((b.label(copy), lo, hi));
                    of.push(b.path);
                    spans.push((lo, hi));
                }
                None => unplaced.push((
                    b.label(copy),
                    // a joint's movement that keeps it from its place
                    // (cad-core-101); the figure of `?` that does, where one
                    // does (cad-core-056-R2)
                    inst(ni, copy)
                        .and_then(|i| kept.iter().find(|(x, _)| *x == i))
                        .map(|(_, why)| why.clone())
                        .or_else(|| {
                            active
                                .iter()
                                .filter(|k| k.ends.0 == b.path || k.ends.1 == b.path)
                                .find_map(|k| {
                                    k.open_in(when)
                                        .or_else(|| side_why(k))
                                        .map(|why| format!("`{}`: {why}", k.name))
                                })
                        })
                        .unwrap_or_else(unreached_why),
                )),
            }
        }
        if let Some((n, _, axis)) = b.row
            && usize::try_from(n).is_ok_and(|n| n == spans.len())
        {
            spans.sort_by(|p, q| pick(p.0, axis).total_cmp(&pick(q.0, axis)));
            let clear = spans
                .windows(2)
                .filter_map(|w| match w {
                    [p, q] => Some(pick(q.0, axis) - pick(p.1, axis)),
                    _ => None,
                })
                .reduce(f64::min);
            if let Some(clear) = clear {
                clearances.push((b.path.to_owned(), clean(clear)));
            }
        }
    }
    // a part several off whose copies its interfaces place, by a click:
    // where they put its copies against its own `:spaced` (cad-core-071)
    let mut spacing: Vec<(String, f64, usize, f64)> = Vec::new();
    for (ni, b) in nodes.iter().enumerate() {
        let Some((n, spaced, axis)) = b.row.filter(|(n, ..)| *n > 1 && b.side.is_none()) else {
            continue;
        };
        let clicked = active.iter().any(|k| {
            k.sides.as_ref().is_some_and(|(sa, sb)| {
                [sa, sb].into_iter().any(|p| {
                    node_of(p)
                        .and_then(|i| nodes.get(i))
                        .and_then(|x| x.side.as_ref())
                        .is_some_and(|x| x.part == ni)
                })
            })
        });
        let centres: Vec<[f64; 3]> = (0..n)
            .filter_map(|copy| inst(ni, copy).and_then(at).map(|st| st.centre))
            .collect();
        if !clicked || usize::try_from(n).ok() != Some(centres.len()) {
            continue;
        }
        let put = centres
            .windows(2)
            .filter_map(|w| match w {
                [p, q] => Some(length(sub(*q, *p))),
                _ => None,
            })
            .find(|d| (d - spaced).abs() > TOLERANCE);
        if let Some(d) = put {
            spacing.push((b.path.to_owned(), spaced, axis, clean(d)));
        }
    }
    // each connection's own box, where it says its size (cad-core-060): on
    // the face it lands on, as the part that brings it stands (cad-core-068),
    // one to each pair of boxes it joins; free to move where the part it
    // lands on is
    let mut joints: Vec<String> = Vec::new();
    let mut undrawn: Vec<String> = Vec::new();
    // each side a click places while its part is not (cad-core-070)
    let mut afloat: Vec<(String, String, String, String, &'static str)> = Vec::new();
    // what an interface's own is, as the report names it: a module's is its
    // capability's (cad-core-096, A2)
    let whose = |path: &str| {
        if c.nodes.iter().any(|n| n.path == path && n.kind == "module") {
            "capability"
        } else {
            "part"
        }
    };
    for (ki, k) in active.iter().enumerate() {
        if !matches!(closures.get(ki), Some((_, Closure::NotPlaced(_)))) {
            continue;
        }
        for (a, b) in clicks.get(ki).into_iter().flatten().copied() {
            for (side, other) in [(a, b), (b, a)] {
                let Some((_, part)) = part_of(side) else {
                    continue;
                };
                let part_stands = instances
                    .get(side)
                    .and_then(|x| nodes.get(x.node))
                    .and_then(|n| n.side.as_ref())
                    .is_some_and(|x| part_placed(x.part));
                if at(side).is_some() && !part_stands {
                    // the side's own by its label: a capability's interface
                    // is labelled by its module, though its carrier stands
                    let what = whose(&part);
                    afloat.push((k.name.clone(), label_of(side), label_of(other), part, what));
                }
            }
        }
    }
    for (ki, k) in active.iter().enumerate() {
        let Some(size) = k.envelope() else {
            continue;
        };
        if uncarried(ki).is_some() || k.released_in(when) {
            continue;
        }
        // each box it stands on, with where on it: one to each pair of
        // boxes it joins; or, where the part that brings it has no box, one
        // to each box of its host all the same (cad-core-068: a stated
        // interface is placed on its host whatever is behind it)
        let mut pairs: Vec<(usize, [f64; 3])> = edges
            .get(ki)
            .into_iter()
            .flatten()
            .map(|e| (e.b, e.foot))
            .collect();
        let on_host = pairs.is_empty();
        if on_host {
            pairs = host_feet(c, &nodes, &k.ends, &inst);
        }
        if pairs.is_empty() {
            undrawn.push(k.name.clone());
            continue;
        }
        let several = pairs.len() > 1;
        let mut drawn_on_host: Vec<(String, String)> = Vec::new();
        for (ei, (eb_i, foot)) in pairs.iter().copied().enumerate() {
            let label = if several {
                format!("{}[{}]", k.name, ei.saturating_add(1))
            } else {
                k.name.clone()
            };
            let stands = size
                .filter(|_| k.open_in(when).is_none())
                .zip(at(eb_i))
                .zip(k.landing_in(when).and_then(|l| l.faces()));
            let Some(((joint, sb), (on, _, [au, av]))) = stands else {
                undrawn.push(label);
                continue;
            };
            let n = normal(on);
            let (u, v) = plane(on);
            let eb = standing_extent(sb.axes, extent(eb_i));
            // standing with the part that brings it, turned with it
            // (cad-core-068): as its host stands, then by the turn
            let ec = standing_extent(compose(sb.axes, turn(k)), joint);
            // inside, it stands on the face from within (cad-core-097)
            let across = if k.inside_in(when) {
                (along(n, eb) - along(n, ec)) / 2.0
            } else {
                (along(n, eb) + along(n, ec)) / 2.0
            };
            let centre = add(
                add(sb.centre, foot),
                add(scale(n, across), add(scale(u, au), scale(v, av))),
            );
            let half = scale(ec, 0.5);
            if let Some((_, why)) = free_at.iter().find(|(i, _)| *i == eb_i) {
                free.push((label.clone(), why.clone()));
            }
            boxes.push((
                label.clone(),
                sub(centre, half).map(clean),
                add(centre, half).map(clean),
            ));
            of.push(k.name.as_str());
            if on_host {
                let host = instances
                    .get(eb_i)
                    .and_then(|x| Some(nodes.get(x.node)?.label(x.copy)))
                    .unwrap_or_default();
                drawn_on_host.push((label.clone(), host));
            }
            joints.push(label);
        }
        // placed on its host while the part it comes from is not: said of
        // it, in the closure's place (cad-core-070, deviation 1 of
        // cad-core-068)
        if let Some((_, Closure::NotPlaced(_))) = closures.get(ki) {
            for (label, host) in drawn_on_host {
                afloat.push((
                    k.name.clone(),
                    label,
                    host,
                    k.ends.0.clone(),
                    whose(&k.ends.0),
                ));
            }
        }
    }
    // each box landed inside another (cad-core-096, B2; cad-core-097): the
    // pair exempt from overlap, and each face of the other it is past
    let mut within: Vec<(String, String)> = Vec::new();
    // each part landed inside another here, by path
    let mut inners: Vec<&str> = Vec::new();
    let mut outside: Vec<(String, String, Past)> = Vec::new();
    for (ki, k) in active.iter().enumerate() {
        if !k.inside_in(when) || k.released_in(when) || uncarried(ki).is_some() {
            continue;
        }
        if !inners.contains(&k.ends.0.as_str()) {
            inners.push(&k.ends.0);
        }
        for e in edges.get(ki).into_iter().flatten() {
            let (Some(sa), Some(sb)) = (at(e.a), at(e.b)) else {
                continue;
            };
            let span = |st: Standing, i: usize| {
                let half = scale(standing_extent(st.axes, extent(i)), 0.5);
                (
                    sub(st.centre, half).map(clean),
                    add(st.centre, half).map(clean),
                )
            };
            let (inner, outer) = (label_of(e.a), label_of(e.b));
            let by = past(span(sa, e.a), span(sb, e.b));
            if !by.is_empty() {
                outside.push((inner.clone(), outer.clone(), by));
            }
            within.push((inner, outer.clone()));
            // each box of an interface the inner part carries (B3): on its
            // face, inside, exempt from the part it lies inside and checked
            // to end within it; not a part's own interface, which B2 does
            // not name
            for (si, ..) in mounts.iter().filter(|(_, pi, _)| *pi == e.a) {
                let carried = instances
                    .get(*si)
                    .and_then(|x| nodes.get(x.node))
                    .and_then(|n| {
                        let x = n.side.as_ref().filter(|x| x.sized)?;
                        let host = nodes.get(x.part)?;
                        (super::parent_of(n.path) != host.path).then_some(())
                    })
                    .is_some();
                let Some(st) = at(*si).filter(|_| carried) else {
                    continue;
                };
                let side = label_of(*si);
                let beyond = past(span(st, *si), span(sb, e.b));
                if !beyond.is_empty() {
                    outside.push((side.clone(), outer.clone(), beyond));
                }
                within.push((side, outer.clone()));
            }
        }
    }
    let exempt = |p: &str, q: &str| {
        within
            .iter()
            .any(|(a, b)| (a == p && b == q) || (a == q && b == p))
    };
    // two parts inside, joined directly by a connection holding here: the
    // connection, by name (ruling 4 on cad-core-096)
    let joining = |a: &str, b: &str| {
        if !inners.contains(&a) || !inners.contains(&b) {
            return None;
        }
        active
            .iter()
            .enumerate()
            .filter(|(ki, k)| uncarried(*ki).is_none() && !k.released_in(when))
            .find(|(_, k)| (k.ends.0 == a && k.ends.1 == b) || (k.ends.0 == b && k.ends.1 == a))
            .map(|(_, k)| k.name.clone())
    };
    let mut joined: Vec<(String, String, String)> = Vec::new();
    let mut inside: Vec<String> = Vec::new();
    for (a, _) in &within {
        if !inside.contains(a) {
            inside.push(a.clone());
        }
    }
    let mut overlaps = Vec::new();
    for (i, ((p, lo, hi), pp)) in boxes.iter().zip(&of).enumerate() {
        for ((q, lo2, hi2), qq) in boxes.iter().zip(&of).skip(i.saturating_add(1)) {
            if under(pp, qq) || under(qq, pp) || exempt(p, q) {
                continue;
            }
            let ([l0, l1, l2], [h0, h1, h2]) = (*lo, *hi);
            let ([m0, m1, m2], [k0, k1, k2]) = (*lo2, *hi2);
            let deep = |lo_a: f64, hi_a: f64, lo_b: f64, hi_b: f64| {
                hi_a.min(hi_b) - lo_a.max(lo_b) > TOLERANCE
            };
            if deep(l0, h0, m0, k0) && deep(l1, h1, m1, k1) && deep(l2, h2, m2, k2) {
                match joining(pp, qq) {
                    Some(k) => {
                        let pair = ((*pp).to_owned(), (*qq).to_owned(), k);
                        if !joined.contains(&pair) {
                            joined.push(pair);
                        }
                    }
                    None => overlaps.push((p.clone(), q.clone())),
                }
            }
        }
    }
    let so_far = {
        let lo = boxes.iter().map(|(_, lo, _)| *lo).reduce(|a, b| {
            let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
            [a0.min(b0), a1.min(b1), a2.min(b2)]
        });
        let hi = boxes.iter().map(|(_, _, hi)| *hi).reduce(|a, b| {
            let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
            [a0.max(b0), a1.max(b1), a2.max(b2)]
        });
        lo.zip(hi).map(|(lo, hi)| sub(hi, lo).map(clean))
    };
    let envelope = so_far.filter(|_| unplaced.is_empty() && undrawn.is_empty());
    // what is not yet in, each part once (cad-core-059), then each
    // connection's box not drawn (cad-core-060)
    let mut not_yet_in: Vec<String> = Vec::new();
    for p in unplaced.iter().map(|(p, _)| p).chain(&undrawn) {
        if !not_yet_in.contains(p) {
            not_yet_in.push(p.clone());
        }
    }

    let mut verdicts = Vec::new();
    // a joint's own limits are the movement's (cad-core-100)
    for d in drafts.iter().filter(|d| d.verb == "limit" && !d.of_joint) {
        let holds = match (&d.when, when) {
            (None, _) => true,
            (Some(w), Some(s)) => w == s,
            (Some(_), None) => false,
        };
        if !holds {
            continue;
        }
        let verdict = judge(extent_of(&d.subject), so_far, d.bound, &not_yet_in);
        verdicts.push((d.text.clone(), verdict, extent_of(&d.subject)));
    }
    let requirements = drafts
        .iter()
        .filter(|d| d.verb == "require" && !d.of_joint && holds_in(d, when))
        .filter(|d| {
            included(c, &d.subject, &taking)
                && d.conditions().iter().all(|(_, o)| included(c, o, &taking))
        })
        .map(|d| {
            let laid = Placed {
                boxes: &boxes,
                of: &of,
                joints: &joints,
                unplaced: &unplaced,
                concept: c,
                held: &held,
                when,
                taking: &taking,
            };
            (d.text.clone(), required(d, Some(&laid)))
        })
        .collect();

    Arrangement {
        state: state.to_owned(),
        taking,
        boxes,
        closures,
        unreached,
        unplaced,
        overlaps,
        clearances,
        envelope,
        verdicts,
        requirements,
        gaps,
        free,
        joints,
        undrawn,
        sides: side_boxes,
        afloat,
        spacing,
        outside,
        joined,
        inside,
        sites,
        tracks,
        ground,
    }
}

/// Placing a part places each copy of its interfaces, and placing an
/// interface places its part and so its other interfaces (cad-core-070):
/// rigid, and at once, so a click's pairs after the first are checked, not
/// placed.
fn flood(
    start: usize,
    placed: &mut [Option<Standing>],
    order: &mut Vec<usize>,
    mounts: &[(usize, usize, [f64; 3])],
) {
    let mut stack = vec![start];
    while let Some(i) = stack.pop() {
        let Some(st) = placed.get(i).copied().flatten() else {
            continue;
        };
        for (si, pi, local) in mounts.iter().copied() {
            let (other, centre) = if pi == i {
                (si, add(st.centre, apply(st.rot, local)))
            } else if si == i {
                (pi, sub(st.centre, apply(st.rot, local)))
            } else {
                continue;
            };
            if let Some(slot) = placed.get_mut(other)
                && slot.is_none()
            {
                *slot = Some(Standing {
                    centre,
                    axes: st.axes,
                    rot: st.rot,
                });
                order.push(other);
                stack.push(other);
            }
        }
    }
}

/// Where a connection's own box stands on its host when the part that
/// brings it has no box (cad-core-068): one to each box of the host it would
/// join, by instance, with where on it from its centre, as the edges would
/// put it. None where the host has no box, or where how many of the part
/// that brings it there are is not known (nothing guessed: a count of `?`
/// is not one).
fn host_feet(
    c: &Concept,
    nodes: &[Boxed<'_>],
    ends: &(String, String),
    inst: &dyn Fn(usize, u32) -> Option<usize>,
) -> Vec<(usize, [f64; 3])> {
    let (Some(na), Some(nb)) = (
        nodes.iter().position(|b| b.path == ends.0),
        nodes.iter().position(|b| b.path == ends.1),
    ) else {
        return Vec::new();
    };
    let (Some(ba), Some(bb)) = (nodes.get(na), nodes.get(nb)) else {
        return Vec::new();
    };
    if ba.extent.is_ok() || bb.extent.is_err() {
        return Vec::new();
    }
    let counted = ba.row.is_some()
        || c.nodes
            .iter()
            .find(|n| n.path == ends.0)
            .is_some_and(|n| n.row.is_none());
    if !counted {
        return Vec::new();
    }
    let mut out = Vec::new();
    match (ba.row.is_some(), bb.row.is_some()) {
        (true, true) => {
            for i in 0..ba.count().min(bb.count()) {
                out.extend(inst(nb, i).map(|b| (b, [0.0; 3])));
            }
        }
        (true, false) => {
            for i in 0..ba.count() {
                out.extend(inst(nb, 0).map(|b| (b, ba.copy_at(i))));
            }
        }
        (false, _) => {
            for j in 0..bb.count() {
                out.extend(inst(nb, j).map(|b| (b, [0.0; 3])));
            }
        }
    }
    out
}

/// A limit on the external envelope judged from the boxes (cad-core-059):
/// with every part placed, met or not met; with some placed, an at-most
/// limit they already pass is not met (a box added never shrinks the
/// envelope), one they keep within is met so far, naming what is not yet
/// in; an at-least limit they already reach is met so far, one they fall
/// short of not yet testable; with nothing placed, not yet testable.
fn judge(
    axis: Option<usize>,
    so_far: Option<[f64; 3]>,
    bound: Option<(Bound, Option<f64>)>,
    not_yet_in: &[String],
) -> FromBoxes {
    let Some(axis) = axis else {
        return FromBoxes::NotYetTestable(
            "a measure between sides is read from the build's facts, not from boxes".to_owned(),
        );
    };
    let Some([x, y, z]) = so_far else {
        return FromBoxes::NotYetTestable("no box is placed".to_owned());
    };
    let Some((bound, Some(f))) = bound else {
        return FromBoxes::NotYetTestable("its bound is `? mm`".to_owned());
    };
    let figure = match axis {
        0 => x,
        1 => y,
        _ => z,
    };
    let over = match bound {
        Bound::AtMost => figure - f,
        Bound::AtLeast => f - figure,
    };
    let named = || {
        not_yet_in
            .iter()
            .map(|p| format!("`{p}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match (over <= TOLERANCE, not_yet_in.is_empty(), bound) {
        (true, true, _) => FromBoxes::Met(figure),
        (true, false, _) => FromBoxes::MetSoFar {
            figure,
            not_yet_in: not_yet_in.to_vec(),
        },
        (false, true, _) | (false, false, Bound::AtMost) => FromBoxes::NotMet {
            figure,
            by: clean(over),
        },
        (false, false, Bound::AtLeast) => FromBoxes::NotYetTestable(format!(
            "{figure} mm so far, {} mm short of its bound; not yet in: {}",
            clean(over),
            named()
        )),
    }
}

/// Whether a statement holds in the state named (`None`: the brief
/// declares none): in every state, or in the one its `:when` names.
fn holds_in(d: &Draft, when: Option<&str>) -> bool {
    match (&d.when, when) {
        (None, _) => true,
        (Some(w), Some(s)) => w == s,
        (Some(_), None) => false,
    }
}

/// The boxes of one arrangement as a requirement reads them: each placed,
/// by label, with the path it is a box of; which are connections' own; and
/// what is not placed, and why.
pub(super) struct Placed<'a> {
    boxes: &'a [(String, [f64; 3], [f64; 3])],
    of: &'a [&'a str],
    joints: &'a [String],
    unplaced: &'a [(String, String)],
    /// The tree, and each connection holding in this state with why
    /// nothing carries it here, where nothing does: what `:locked-to` reads.
    concept: &'a Concept,
    held: &'a [(Connection, Option<String>)],
    when: Option<&'a str>,
    taking: &'a [String],
}

/// A box, by label, and its corners.
type Span<'a> = (&'a str, [f64; 3], [f64; 3]);

impl Placed<'_> {
    /// The boxes of `path` and what lies under it, a connection's own aside.
    fn of_node(&self, path: &str) -> Vec<Span<'_>> {
        self.boxes
            .iter()
            .zip(self.of)
            .filter(|((l, ..), base)| {
                !self.joints.contains(l) && (**base == path || under(base, path))
            })
            .map(|((l, lo, hi), _)| (l.as_str(), *lo, *hi))
            .collect()
    }

    /// Why a box of `path`, or of what lies under it, is not placed.
    fn waiting(&self, path: &str) -> Option<&str> {
        self.unplaced
            .iter()
            .find(|(l, _)| {
                let base = l.split('[').next().unwrap_or(l);
                base == path || under(base, path)
            })
            .map(|(_, why)| why.as_str())
    }
}

/// The axes, as the brief's frame names them.
const AXES: [&str; 3] = ["along x", "across y", "up z"];

/// How far two boxes overlap along each axis (less than 0 where they stand
/// apart along it).
fn overlap(a: Span<'_>, b: Span<'_>) -> [f64; 3] {
    let ((_, la, ha), (_, lb, hb)) = (a, b);
    [0, 1, 2].map(|i| pick(ha, i).min(pick(hb, i)) - pick(la, i).max(pick(lb, i)))
}

/// Into each other: the least depth and its axis, where they overlap.
fn into(a: Span<'_>, b: Span<'_>) -> Option<(f64, usize)> {
    let o = overlap(a, b);
    if o.iter().all(|x| *x > TOLERANCE) {
        let axis = (0..3)
            .min_by(|i, j| pick(o, *i).total_cmp(&pick(o, *j)))
            .unwrap_or(0);
        Some((clean(pick(o, axis)), axis))
    } else {
        None
    }
}

/// The clear distance between two boxes that do not overlap, in mm.
fn apart(a: Span<'_>, b: Span<'_>) -> f64 {
    let o = overlap(a, b);
    clean(length(o.map(|x| (-x).max(0.0))))
}

/// A requirement judged from the boxes (cad-core-066): one that needs loads
/// or a trial is not yet testable, in every state, and never met; a
/// condition is judged on the boxes placed, `None` where there are none.
pub(super) fn required(d: &Draft, placed: Option<&Placed<'_>>) -> Required {
    if let Some(referee) = d.needs {
        return Required::NotYetTestable(format!("needs {referee}"));
    }
    let Some(placed) = placed else {
        return Required::NotYetTestable("no box is placed".to_owned());
    };
    let s = d.subject.as_str();
    if let Some(o) = &d.locked_to {
        return locked_to(placed, s, o);
    }
    if let Some(o) = &d.clear_of {
        return clear_of(placed, s, o, d.by);
    }
    if let Some(o) = &d.bears_on {
        return bears_on(placed, s, o);
    }
    Required::NotYetTestable("it states no condition the boxes can judge".to_owned())
}

/// What keeps a requirement from its verdict: a box not placed, or a node
/// with no box here.
fn not_yet(placed: &Placed<'_>, ends: [&str; 2]) -> Option<Required> {
    for end in ends {
        if let Some(why) = placed.waiting(end) {
            return Some(Required::NotYetTestable(format!("not placed: {why}")));
        }
    }
    for end in ends {
        if placed.of_node(end).is_empty() {
            return Some(Required::NotYetTestable(format!(
                "`{end}` has no box in this state"
            )));
        }
    }
    None
}

/// `:clear-of`: no box of the one overlaps a box of the other, and with
/// `:by` the least clear distance between them is at least that. What is
/// placed already overlapping, or already too near, is not met whatever is
/// still to be placed.
fn clear_of(placed: &Placed<'_>, s: &str, o: &str, by: Option<Option<f64>>) -> Required {
    let (mine, theirs) = (placed.of_node(s), placed.of_node(o));
    let mut least: Option<f64> = None;
    for a in &mine {
        for b in &theirs {
            if let Some((depth, axis)) = into(*a, *b) {
                return Required::NotMet(format!(
                    "`{}` and `{}` overlap, by {depth} mm {}",
                    a.0,
                    b.0,
                    AXES.get(axis).unwrap_or(&"")
                ));
            }
            let d = apart(*a, *b);
            least = Some(least.map_or(d, |l: f64| l.min(d)));
        }
    }
    if let (Some(d), Some(Some(gap))) = (least, by)
        && gap - d > TOLERANCE
    {
        return Required::NotMet(format!(
            "{d} mm apart, {} mm short of {gap} mm",
            clean(gap - d)
        ));
    }
    if let Some(waits) = not_yet(placed, [s, o]) {
        return waits;
    }
    let d = least.unwrap_or_default();
    match by {
        None => Required::Met(format!("{d} mm apart")),
        Some(Some(gap)) => Required::Met(format!("{d} mm apart, at least {gap} mm")),
        Some(None) => {
            Required::NotYetTestable(format!("{d} mm apart, and the least gap is `? mm`"))
        }
    }
}

/// `:bears-on`: a box of the one has its bottom on a box of the other's top,
/// their footprints overlapping, and none of it is into the other.
fn bears_on(placed: &Placed<'_>, s: &str, o: &str) -> Required {
    let (mine, theirs) = (placed.of_node(s), placed.of_node(o));
    for a in &mine {
        for b in &theirs {
            if let Some((depth, axis)) = into(*a, *b) {
                return Required::NotMet(format!(
                    "`{}` is into `{}`, by {depth} mm {}",
                    a.0,
                    b.0,
                    AXES.get(axis).unwrap_or(&"")
                ));
            }
        }
    }
    if let Some(waits) = not_yet(placed, [s, o]) {
        return waits;
    }
    let mut on: Option<String> = None;
    let mut above: Option<f64> = None;
    let mut beside: Option<f64> = None;
    let mut below = false;
    for a in &mine {
        for b in &theirs {
            let ov = overlap(*a, *b);
            let (ox, oy) = (pick(ov, 0), pick(ov, 1));
            if ox <= TOLERANCE || oy <= TOLERANCE {
                let d = clean(length([(-ox).max(0.0), (-oy).max(0.0), 0.0]));
                beside = Some(beside.map_or(d, |x: f64| x.min(d)));
                continue;
            }
            let gap = pick(a.1, 2) - pick(b.2, 2);
            if gap.abs() <= TOLERANCE {
                on = on.or_else(|| {
                    Some(format!(
                        "its bottom on `{}`'s top at z {} mm, over {} mm by {} mm",
                        b.0,
                        clean(pick(b.2, 2)),
                        clean(ox),
                        clean(oy)
                    ))
                });
            } else if gap > 0.0 {
                above = Some(above.map_or(clean(gap), |x: f64| x.min(clean(gap))));
            } else {
                below = true;
            }
        }
    }
    match (on, above, below, beside) {
        (Some(found), ..) => Required::Met(found),
        (None, Some(gap), _, _) => {
            Required::NotMet(format!("`{s}`'s bottom stands {gap} mm above `{o}`'s top"))
        }
        (None, None, true, _) => Required::NotMet(format!("`{s}` stands under `{o}`, not on it")),
        (None, None, false, d) => Required::NotMet(format!(
            "`{s}` does not stand over `{o}`: their footprints are {} mm apart",
            d.unwrap_or_default()
        )),
    }
}

/// A part no connection reaches in one arrangement that is placed in
/// another of the same alternatives is fitted only in another state
/// (cad-core-059; the app's test of 2026-12-03, point 2): said so, of the
/// part and of each connection that does not reach it.
fn not_fitted_here(arrangements: &mut [Arrangement]) {
    const UNREACHED: &str = "no connection with a landing reaches it";
    let placed: Vec<(Vec<String>, Vec<String>)> = arrangements
        .iter()
        .map(|a| {
            (
                a.taking.clone(),
                a.boxes.iter().map(|(p, ..)| p.clone()).collect(),
            )
        })
        .collect();
    for a in arrangements.iter_mut() {
        let elsewhere = |label: &str| {
            placed
                .iter()
                .any(|(t, b)| *t == a.taking && b.iter().any(|p| p == label))
        };
        let fitted: Vec<bool> = a
            .unplaced
            .iter()
            .map(|(p, why)| why.starts_with(UNREACHED) && elsewhere(p))
            .collect();
        let closures: Vec<Option<String>> = a
            .closures
            .iter()
            .map(|(k, c)| match c {
                Closure::NotPlaced(why) if why.starts_with(UNREACHED) => a
                    .unreached
                    .iter()
                    .find(|(n, l)| n == k && elsewhere(l))
                    .map(|(_, l)| format!("`{l}` is not fitted in this state")),
                Closure::NotPlaced(_)
                | Closure::Places(_)
                | Closure::Closes
                | Closure::Gap(_)
                | Closure::Released
                | Closure::Misaligned(_) => None,
            })
            .collect();
        for ((_, why), f) in a.unplaced.iter_mut().zip(fitted) {
            if f {
                *why = "not fitted in this state".to_owned();
            }
        }
        for ((_, c), said) in a.closures.iter_mut().zip(closures) {
            if let Some(said) = said {
                *c = Closure::NotPlaced(said);
            }
        }
    }
}

/// Every state of an arrangement taking `taking`, by the name `:when` takes
/// it by, in the order declared: the product's, and the positions of the
/// variations it takes (cad-core-091).
fn every_state(c: &Concept, taking: &[String]) -> Vec<String> {
    c.states()
        .into_iter()
        .filter(|(_, a)| a.is_none_or(|a| taking.iter().any(|t| t == a)))
        .map(|(s, _)| s)
        .collect()
}

/// What is carried across a connection that allows a movement in this
/// state (ruling 1 on cad-core-058), by instance, with why: what holds still
/// is what the first box reaches through connections holding still, not
/// let go; anything else reached is free to move, named by the moving
/// connection nearest it on the way out from what holds still. `joins` are
/// each pair of instances joined, by the connection joining them and
/// whether it moves here (the caller's: a movement allowed in every one of
/// the product's states is no state's own and holds still, what it carries
/// drawn at the station its landing says, the owner's ruling of 2026-12-05,
/// cad-core-060); an interface tied to its part holds still (cad-core-070).
fn free_to_move(
    active: &[&Connection],
    joins: &[(usize, bool, usize, usize)],
    when: Option<&str>,
    root: Vec<usize>,
    count: usize,
) -> Vec<(usize, String)> {
    // None: not reached; Some(None): still; Some(Some(k)): free across k
    let mut via: Vec<Option<Option<usize>>> = vec![None; count];
    for r in root {
        if let Some(slot) = via.get_mut(r) {
            *slot = Some(None);
        }
    }
    // still first, then free, each to a fixed point
    for still_only in [true, false] {
        let mut changed = true;
        while changed {
            changed = false;
            // a join that holds still names no connection (`moves` false):
            // what it reaches is still, or free as what it comes from is
            for (ki, moves, a, b) in joins {
                if still_only && *moves {
                    continue;
                }
                for (from, to) in [(*a, *b), (*b, *a)] {
                    let (Some(Some(was)), Some(None)) =
                        (via.get(from).copied(), via.get(to).copied())
                    else {
                        continue;
                    };
                    if let Some(slot) = via.get_mut(to) {
                        *slot = Some(if *moves { Some(*ki) } else { was });
                        changed = true;
                    }
                }
            }
        }
    }
    via.iter()
        .enumerate()
        .filter_map(|(i, v)| {
            let k = active.get((*v)??)?;
            Some((
                i,
                format!(
                    "free to move in this state: across `{}`, which allows {}",
                    k.name,
                    k.moves_in(when).unwrap_or_default()
                ),
            ))
        })
        .collect()
}

impl fmt::Display for Arrangement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mm = |v: [f64; 3]| {
            let [a, b, c] = v;
            format!("{a} mm {b} mm {c} mm")
        };
        let state = if self.state.is_empty() {
            "every state"
        } else {
            self.state.as_str()
        };
        write!(f, "boxes, {state}")?;
        if !self.taking.is_empty() {
            write!(f, ", taking {}", self.taking.join(", "))?;
        }
        writeln!(f)?;
        for (p, [l0, l1, l2], [h0, h1, h2]) in &self.boxes {
            writeln!(f, "  {p}  x {l0}..{h0}  y {l1}..{h1}  z {l2}..{h2}")?;
        }
        for (p, why) in &self.unplaced {
            writeln!(f, "  {:16}  {p}: {why}", "not placed")?;
        }
        for (k, c) in &self.closures {
            match c {
                Closure::Places(p) => writeln!(f, "  {:16}  {k}: {p}", "places")?,
                Closure::Closes => writeln!(f, "  {:16}  {k}", "closes")?,
                Closure::Gap(g) => writeln!(
                    f,
                    "  {:16}  {k}: by {}, {:.1} mm apart",
                    "does not close",
                    mm(*g),
                    length(*g)
                )?,
                // an interface placed while its part is not: said of it
                // (cad-core-070)
                Closure::NotPlaced(why) if self.afloat.iter().any(|(n, ..)| n == k) => {
                    for (_, side, on, part, what) in self.afloat.iter().filter(|(n, ..)| n == k) {
                        writeln!(
                            f,
                            "  {:16}  {side}: placed, on `{on}`; its {what} `{part}` is not: {why}",
                            "interface"
                        )?;
                    }
                }
                Closure::NotPlaced(why) => writeln!(f, "  {:16}  {k}: {why}", "not placed")?,
                Closure::Released => writeln!(f, "  {:16}  {k}", "released")?,
                Closure::Misaligned(why) => writeln!(f, "  {:16}  {k}: {why}", "misaligned")?,
            }
        }
        for (p, x) in &self.clearances {
            writeln!(f, "  {:16}  {p}: {x} mm between copies", "clear")?;
        }
        for (p, spaced, axis, put) in &self.spacing {
            let side = super::EXTENTS
                .iter()
                .find(|(_, a)| a == axis)
                .map_or("", |(s, _)| *s);
            writeln!(
                f,
                "  {:16}  {p}: {spaced} mm apart along its {side}, as it says; its interfaces put its copies {put} mm apart",
                "spaced"
            )?;
        }
        for (a, b) in &self.overlaps {
            writeln!(f, "  {:16}  {a} and {b}", "overlap")?;
        }
        for (inner, outer, by) in &self.outside {
            let faces: Vec<String> = by
                .iter()
                .map(|(face, x)| format!("{x} mm along its {}", face.name()))
                .collect();
            writeln!(
                f,
                "  {:16}  {inner}: past {outer} by {}",
                "outside",
                faces.join(" and ")
            )?;
        }
        match self.envelope {
            Some(e) => writeln!(f, "  {:16}  {}", "envelope", mm(e))?,
            None => match self.so_far() {
                Some(e) => writeln!(
                    f,
                    "  {:16}  so far {}; not yet in: {}",
                    "envelope",
                    mm(e),
                    self.not_yet_in()
                        .iter()
                        .map(|p| format!("`{p}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )?,
                None => writeln!(f, "  {:16}  not yet: no box is placed", "envelope")?,
            },
        }
        for (t, v, _) in &self.verdicts {
            match v {
                FromBoxes::Met(x) => writeln!(f, "  {:16}  {t}: {x} mm", "met")?,
                FromBoxes::NotMet { figure, by } => {
                    writeln!(f, "  {:16}  {t}: {figure} mm, by {by} mm", "not met")?;
                }
                FromBoxes::NotYetTestable(why) => {
                    writeln!(f, "  {:16}  {t}: {why}", "not yet testable")?;
                }
                FromBoxes::SetAside => writeln!(f, "  {:16}  {t}: set aside", "not met")?,
                FromBoxes::MetSoFar { figure, .. } => {
                    writeln!(f, "  {:16}  {t}: {figure} mm", "met so far")?;
                }
            }
        }
        for (t, v) in &self.requirements {
            writeln!(f, "{}", RequiredLine(t, v))?;
        }
        Ok(())
    }
}

/// A requirement's line in the report, as a limit's: its verdict, the
/// statement as written, and what was found or why.
pub(super) struct RequiredLine<'a>(pub(super) &'a str, pub(super) &'a Required);

impl fmt::Display for RequiredLine<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let RequiredLine(t, v) = self;
        let (verdict, said) = match v {
            Required::Met(x) => ("met", x),
            Required::NotMet(x) => ("not met", x),
            Required::NotYetTestable(x) => ("not yet testable", x),
            Required::EachDesigns(x) => ("each design's", x),
        };
        write!(f, "  {verdict:16}  {t}: {said}")
    }
}

/// How a connection holds between two boxes in one state, for `:locked-to`.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    Rigid,
    Moves,
    Released,
    /// Still considered: how it holds is not decided.
    Undecided,
}

/// `:locked-to` (cad-core-066): nothing between the two is free to move in
/// this state. Read from the connections holding in it, box to box, a row
/// copy by copy: met where one rigid way joins every box of the two; not met
/// where a connection allowing a movement, or one let go, stands on every
/// way between them; else a loop is what would lock them, and the boxes do
/// not count freedoms: not yet testable, never met.
fn locked_to(placed: &Placed<'_>, s: &str, o: &str) -> Required {
    let c = placed.concept;
    let when = placed.when;
    // a brief that states a joint reads the derivation, not the old word
    // (cad-core-101 S7)
    if !c.joints.is_empty()
        && let Some(r) = super::movement::locked(c, when.unwrap_or_default(), s, o)
    {
        return r;
    }
    // the boxes, a row copy by copy, whatever their envelopes say
    let mut vertices: Vec<(String, String)> = Vec::new();
    let mut counts: Vec<(&str, u32, bool)> = Vec::new();
    for n in c
        .nodes
        .iter()
        .filter(|n| matches!(n.kind, "part" | "assembly") && included(c, &n.path, placed.taking))
    {
        let (count, row) = match n.row {
            None => (1, false),
            Some(super::Row {
                count: Some(count), ..
            }) => (count, true),
            Some(super::Row { count: None, .. }) => {
                if [s, o].iter().any(|e| n.path == *e || under(&n.path, e)) {
                    return Required::NotYetTestable(format!("`{}`: how many off is `?`", n.path));
                }
                (1, false)
            }
        };
        for i in 0..count {
            let label = if row {
                format!("{}[{}]", n.path, i.saturating_add(1))
            } else {
                n.path.clone()
            };
            vertices.push((n.path.clone(), label));
        }
        counts.push((n.path.as_str(), count, row));
    }
    let at = |path: &str, copy: u32| {
        vertices
            .iter()
            .filter(|(p, _)| p == path)
            .nth(usize::try_from(copy).unwrap_or(usize::MAX))
            .and_then(|v| vertices.iter().position(|w| w == v))
    };
    let count_of = |path: &str| counts.iter().find(|(p, ..)| *p == path).copied();
    // each connection's edges, box to box, and how it holds here
    let mut edges: Vec<(usize, usize, usize, Hold)> = Vec::new();
    let mut uncarried: Vec<String> = Vec::new();
    // in a domain, a capability on the way whose variation is not taken here
    let mut each: Vec<&str> = Vec::new();
    for (ki, (k, why)) in placed.held.iter().enumerate() {
        if let Some(why) = why {
            match k.untaken(placed.taking).filter(|_| c.domain) {
                Some(end) if !each.contains(&end) => each.push(end),
                Some(_) => {}
                None => uncarried.push(format!("`{}`: {why}", k.name)),
            }
            continue;
        }
        let hold = if k.released_in(when) {
            Hold::Released
        } else if k.holding == Holding::Considered {
            Hold::Undecided
        } else if k.moves_in(when).is_some() {
            Hold::Moves
        } else {
            Hold::Rigid
        };
        let (Some((a, ca, ra)), Some((b, cb, rb))) = (count_of(&k.ends.0), count_of(&k.ends.1))
        else {
            continue;
        };
        let pairs: Vec<(u32, u32)> = match (ra, rb) {
            (true, true) => (0..ca.min(cb)).map(|i| (i, i)).collect(),
            (true, false) => (0..ca).map(|i| (i, 0)).collect(),
            (false, true) => (0..cb).map(|j| (0, j)).collect(),
            (false, false) => vec![(0, 0)],
        };
        for (i, j) in pairs {
            if let (Some(u), Some(v)) = (at(a, i), at(b, j)) {
                edges.push((u, v, ki, hold));
            }
        }
    }
    let ends = |e: &str| -> Vec<usize> {
        vertices
            .iter()
            .enumerate()
            .filter(|(i, (p, _))| {
                (p == e || under(p, e))
                    && (c.nodes.iter().any(|n| n.path == *p && n.kind == "part")
                        || edges.iter().any(|(u, v, ..)| u == i || v == i))
            })
            .map(|(i, _)| i)
            .collect()
    };
    let (mine, theirs) = (ends(s), ends(o));
    let joined = |from: usize, to: usize, through: &dyn Fn(Hold, usize) -> bool| {
        let mut seen = vec![false; vertices.len()];
        let mut stack = vec![from];
        while let Some(x) = stack.pop() {
            if x == to {
                return true;
            }
            if seen.get(x).copied().unwrap_or(true) {
                continue;
            }
            if let Some(slot) = seen.get_mut(x) {
                *slot = true;
            }
            for (u, v, ki, h) in &edges {
                if through(*h, *ki) {
                    if *u == x {
                        stack.push(*v);
                    } else if *v == x {
                        stack.push(*u);
                    }
                }
            }
        }
        false
    };
    let name = |i: usize| vertices.get(i).map_or("", |(_, l)| l.as_str());
    let connection = |ki: usize| placed.held.get(ki).map_or("", |(k, _)| k.name.as_str());
    let Some(&u) = mine.first() else {
        return Required::NotYetTestable(format!("`{s}` has no box in this state"));
    };
    let rigid = |h: Hold, _: usize| h == Hold::Rigid;
    let Some(&v) = mine.iter().chain(&theirs).find(|&&x| !joined(u, x, &rigid)) else {
        if theirs.is_empty() {
            return Required::NotYetTestable(format!("`{o}` has no box in this state"));
        }
        return Required::Met("nothing between them is free to move in this state".to_owned());
    };
    let (from, to) = (name(u), name(v));
    let held = |h: Hold, _: usize| h != Hold::Released;
    if !joined(u, v, &held) {
        if let Some(end) = each.first() {
            return Required::EachDesigns(format!(
                "its way runs through `{end}`, whose variation each design chooses"
            ));
        }
        if !uncarried.is_empty() {
            return Required::NotYetTestable(uncarried.join("; "));
        }
        if joined(u, v, &|_, _| true) {
            let mut let_go: Vec<String> = Vec::new();
            for (.., ki, h) in &edges {
                let k = format!("`{}`", connection(*ki));
                if *h == Hold::Released && !let_go.contains(&k) {
                    let_go.push(k);
                }
            }
            return Required::NotMet(format!(
                "let go in this state: {} {}",
                let_go.join(", "),
                if let_go.len() == 1 {
                    "is released"
                } else {
                    "are released"
                }
            ));
        }
        return Required::NotYetTestable(format!(
            "nothing joins `{from}` to `{to}` in this state: how it is held is not said yet"
        ));
    }
    // a movement on every way between them frees them, whatever else holds
    if uncarried.is_empty() {
        for (.., ki, h) in &edges {
            if *h != Hold::Moves {
                continue;
            }
            let without = |how: Hold, k: usize| how != Hold::Released && k != *ki;
            if !joined(u, v, &without) {
                let k = placed.held.get(*ki).map(|(k, _)| k);
                return Required::NotMet(format!(
                    "free to move in this state: across `{}`, which allows {}",
                    connection(*ki),
                    k.and_then(|k| k.moves_in(when)).unwrap_or_default()
                ));
            }
        }
    } else {
        return Required::NotYetTestable(uncarried.join("; "));
    }
    let mut named: Vec<String> = Vec::new();
    for (.., ki, h) in &edges {
        let k = format!("`{}`", connection(*ki));
        if *h == Hold::Undecided && !named.contains(&k) {
            named.push(k);
        }
    }
    if !named.is_empty() {
        return Required::NotYetTestable(format!(
            "how {} {} is not decided (considered)",
            named.join(", "),
            if named.len() == 1 { "holds" } else { "hold" }
        ));
    }
    // the movements on the way, those reached from the one
    for (a, _, ki, h) in &edges {
        let k = format!("`{}`", connection(*ki));
        if *h == Hold::Moves && joined(u, *a, &held) && !named.contains(&k) {
            named.push(k);
        }
    }
    Required::NotYetTestable(format!(
        "a loop of connections is what would lock it ({}): the boxes do not count freedoms",
        named.join(", ")
    ))
}
