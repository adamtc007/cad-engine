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
}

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
}

impl Arrangement {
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
    pub fn clearances(&self) -> Vec<(&str, f64)> {
        self.clearances
            .iter()
            .map(|(p, x)| (p.as_str(), *x))
            .collect()
    }

    /// How many connections holding in this state neither place their box
    /// nor close, and how many are released.
    pub(crate) fn every_one_closes(&self) -> (usize, usize) {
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
}

/// One box of an arrangement: a node, and which copy of its row (0 for a
/// node one off).
#[derive(Clone, Copy, PartialEq)]
struct Instance {
    node: usize,
    copy: u32,
}

/// Where a box stands: its centre, and which of its own axes lies along x, y
/// and z (a quarter-turn swaps two).
#[derive(Clone, Copy)]
struct Standing {
    centre: [f64; 3],
    axes: [usize; 3],
}

const UPRIGHT: [usize; 3] = [0, 1, 2];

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
        self.row.map_or(1, |(n, ..)| n)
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
        if self.row.is_some() {
            format!("{}[{}]", self.path, i.saturating_add(1))
        } else {
            self.path.to_owned()
        }
    }
}

/// Every arrangement of the concept: each state (one, unnamed, where none
/// is declared) with each combination of the alternatives taken. `None` to
/// arrange where the brief defines no part or assembly.
pub(super) fn arrange(c: &Concept, drafts: &[Draft]) -> Vec<Arrangement> {
    let boxy = |kind: &str| kind == "part" || kind == "assembly";
    if !c.nodes.iter().any(|n| boxy(n.kind)) {
        return Vec::new();
    }
    let mut states: Vec<String> = c
        .nodes
        .iter()
        .filter(|n| n.kind == "state")
        .map(|n| n.path.rsplit('.').next().unwrap_or_default().to_owned())
        .collect();
    if states.is_empty() {
        states.push(String::new());
    }
    let mut out = Vec::new();
    for state in &states {
        for taking in combinations(c) {
            out.push(arrangement(c, drafts, state, taking));
        }
    }
    not_fitted_here(&mut out);
    out
}

/// Each combination of the alternatives taken: per assembly not set aside,
/// the one chosen, else each still weighed in turn; the alternatives an
/// arrangement takes are those not inside one it does not take.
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

fn arrangement(c: &Concept, drafts: &[Draft], state: &str, taking: Vec<String>) -> Arrangement {
    let when = (!state.is_empty()).then_some(state);
    let nodes: Vec<Boxed<'_>> = c
        .nodes
        .iter()
        .filter(|n| (n.kind == "part" || n.kind == "assembly") && included(c, &n.path, &taking))
        .map(|n| Boxed {
            path: &n.path,
            part: n.kind == "part",
            extent: match (n.envelope, n.kind, n.row) {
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
            },
            row: row_of(n),
        })
        .collect();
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
    let uncarried = |ki: usize| held.get(ki).and_then(|(_, why)| why.clone());
    // each connection's edges, box to box
    let edges: Vec<Vec<Edge>> = active
        .iter()
        .enumerate()
        .map(|(ki, k)| {
            if uncarried(ki).is_some() {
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
    let turn = |k: &Connection| k.turn_in(when).map_or(UPRIGHT, super::Turn::axes);
    // the landing's offset, cA − cB, with A and B standing as given
    let landed = |k: &Connection, e: &Edge, axes_a: [usize; 3], axes_b: [usize; 3]| {
        // a figure of `?` places nothing (cad-core-056-R2)
        if k.open_in(when).is_some() {
            return None;
        }
        let (on, _from, at) = k.landing_in(when).and_then(|l| l.faces())?;
        let ea = standing_extent(axes_a, extent(e.a));
        let eb = standing_extent(axes_b, extent(e.b));
        // the connection's own size, standing as the part that brings it
        // stands (cad-core-068, reversing rulings on cad-core-060, point 2)
        let between = k
            .envelope()
            .flatten()
            .map_or(0.0, |size| along(normal(on), standing_extent(axes_a, size)));
        Some(e.expected(offset(on, at, ea, eb, between)))
    };

    // breadth first from the tree's first box
    let mut placed: Vec<Option<Standing>> = vec![None; instances.len()];
    let mut order: Vec<usize> = Vec::new();
    // (connection, edge, the box it placed)
    let mut placed_by: Vec<(usize, usize, usize)> = Vec::new();
    let root = nodes.iter().position(|b| b.extent.is_ok());
    let root_name = root.and_then(|r| nodes.get(r)).map_or("", |b| b.path);
    if let Some((r, b)) = root.and_then(|r| nodes.get(r).map(|b| (r, b))) {
        let half = scale(b.extent.as_ref().ok().copied().unwrap_or_default(), 0.5);
        for copy in 0..b.count() {
            if let (Some(i), Some(slot)) =
                (inst(r, copy), inst(r, copy).and_then(|i| placed.get_mut(i)))
            {
                *slot = Some(Standing {
                    centre: add(half, b.copy_at(copy)),
                    axes: UPRIGHT,
                });
                order.push(i);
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
                let standing = if other == e.a {
                    Standing {
                        centre: add(from.centre, d),
                        axes: axes_a,
                    }
                } else {
                    Standing {
                        centre: sub(from.centre, d),
                        axes: axes_b,
                    }
                };
                if let Some(slot) = placed.get_mut(other) {
                    *slot = Some(standing);
                }
                order.push(other);
                placed_by.push((ki, ei, other));
            }
        }
    }
    let at = |i: usize| placed.get(i).copied().flatten();
    let named_states: Vec<&str> = states_of(c);
    let free_at = free_to_move(
        &active,
        &edges,
        when,
        &named_states,
        |ki| uncarried(ki).is_some(),
        root.map(|r| {
            (0..nodes.get(r).map_or(0, Boxed::count)).filter_map(move |copy| inst(r, copy))
        })
        .into_iter()
        .flatten()
        .collect(),
        instances.len(),
    );
    let mut free: Vec<(String, String)> = free_at
        .iter()
        .filter(|(i, _)| at(*i).is_some())
        .filter_map(|(i, why)| {
            let x = instances.get(*i)?;
            Some((nodes.get(x.node)?.label(x.copy), why.clone()))
        })
        .collect();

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
                            if found.is_none() {
                                let short = if at(e.a).is_none() { e.a } else { e.b };
                                if let Some(l) = instances
                                    .get(short)
                                    .and_then(|x| Some(nodes.get(x.node)?.label(x.copy)))
                                {
                                    unreached.push((k.name.clone(), l));
                                }
                            }
                            found = found.or(Some(Closure::NotPlaced(format!(
                                "no connection with a landing reaches it from `{root_name}`"
                            ))));
                            continue;
                        };
                        let t = turn(k);
                        if sa.axes != compose(sb.axes, t) {
                            let said = k
                                .turn_in(when)
                                .map_or_else(|| "not turned".to_owned(), ToString::to_string);
                            found = found.or(Some(Closure::Misaligned(format!(
                                "it says `{a}` stands {said} on `{b}`, and the boxes another connection placed stand otherwise"
                            ))));
                            continue;
                        }
                        let Some(d) = landed(k, e, sa.axes, sb.axes) else {
                            continue;
                        };
                        let [g0, g1, g2] = sub(sub(sa.centre, sb.centre), d);
                        if [g0, g1, g2].iter().any(|g| g.abs() > TOLERANCE) && found.is_none() {
                            // the middle of the face the part comes from
                            // lands with, where it should be and where it is
                            if let Some((on, ..)) = k.landing_in(when).and_then(|l| l.faces()) {
                                let n = normal(on);
                                let foot =
                                    scale(n, along(n, standing_extent(sa.axes, extent(e.a))) / 2.0);
                                gaps.push((
                                    k.name.clone(),
                                    sub(add(sb.centre, d), foot).map(clean),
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

    let mut boxes: Vec<(String, [f64; 3], [f64; 3])> = Vec::new();
    // the base path of each box, for what lies under what
    let mut of: Vec<&str> = Vec::new();
    let mut unplaced = Vec::new();
    let mut clearances = Vec::new();
    for (ni, b) in nodes.iter().enumerate() {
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
                    // the figure of `?` that keeps it from its place, where
                    // one does (cad-core-056-R2)
                    active
                        .iter()
                        .filter(|k| k.ends.0 == b.path || k.ends.1 == b.path)
                        .find_map(|k| k.open_in(when).map(|why| format!("`{}`: {why}", k.name)))
                        .unwrap_or_else(|| {
                            format!("no connection with a landing reaches it from `{root_name}`")
                        }),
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
    // each connection's own box, where it says its size (cad-core-060): on
    // the face it lands on, as the part that brings it stands (cad-core-068),
    // one to each pair of boxes it joins; free to move where the part it
    // lands on is
    let mut joints: Vec<String> = Vec::new();
    let mut undrawn: Vec<String> = Vec::new();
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
        let mut drawn_on_host = false;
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
            let centre = add(
                add(sb.centre, foot),
                add(
                    scale(n, (along(n, eb) + along(n, ec)) / 2.0),
                    add(scale(u, au), scale(v, av)),
                ),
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
            joints.push(label);
            drawn_on_host |= on_host;
        }
        // placed on its host, it places nothing across it: said so
        if drawn_on_host && let Some((_, Closure::NotPlaced(why))) = closures.get_mut(ki) {
            *why = format!("{why}; its own box stands on `{}`", k.ends.1);
        }
    }
    let mut overlaps = Vec::new();
    for (i, ((p, lo, hi), pp)) in boxes.iter().zip(&of).enumerate() {
        for ((q, lo2, hi2), qq) in boxes.iter().zip(&of).skip(i.saturating_add(1)) {
            if under(pp, qq) || under(qq, pp) {
                continue;
            }
            let ([l0, l1, l2], [h0, h1, h2]) = (*lo, *hi);
            let ([m0, m1, m2], [k0, k1, k2]) = (*lo2, *hi2);
            let deep = |lo_a: f64, hi_a: f64, lo_b: f64, hi_b: f64| {
                hi_a.min(hi_b) - lo_a.max(lo_b) > TOLERANCE
            };
            if deep(l0, h0, m0, k0) && deep(l1, h1, m1, k1) && deep(l2, h2, m2, k2) {
                overlaps.push((p.clone(), q.clone()));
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
    for d in drafts.iter().filter(|d| d.verb == "limit") {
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
        .filter(|d| d.verb == "require" && holds_in(d, when))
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

/// The product's states, by name, in the order declared.
fn states_of(c: &Concept) -> Vec<&str> {
    c.nodes
        .iter()
        .filter(|n| n.kind == "state")
        .map(|n| n.path.rsplit('.').next().unwrap_or_default())
        .collect()
}

/// What is carried across a connection that allows a movement in this
/// state (ruling 1 on cad-core-058), by instance, with why: what holds still
/// is what the first box reaches through connections holding still, not
/// let go; anything else reached is free to move, named by the moving
/// connection nearest it on the way out from what holds still. A movement
/// allowed in every one of the product's `states` is no state's own: it
/// holds still here, what it carries drawn at the station its landing says
/// (the owner's ruling of 2026-12-05, cad-core-060).
fn free_to_move(
    active: &[&Connection],
    edges: &[Vec<Edge>],
    when: Option<&str>,
    states: &[&str],
    uncarried: impl Fn(usize) -> bool,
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
    let joins: Vec<(usize, bool, &Edge)> = active
        .iter()
        .enumerate()
        .filter(|(ki, k)| !k.released_in(when) && !uncarried(*ki))
        .flat_map(|(ki, k)| {
            let moves = k.moves_in(when).is_some() && !k.moves_in_every(states);
            edges
                .get(ki)
                .into_iter()
                .flatten()
                .map(move |e| (ki, moves, e))
        })
        .collect();
    // still first, then free, each to a fixed point
    for still_only in [true, false] {
        let mut changed = true;
        while changed {
            changed = false;
            for (ki, moves, e) in &joins {
                if still_only && *moves {
                    continue;
                }
                for (from, to) in [(e.a, e.b), (e.b, e.a)] {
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
                Closure::NotPlaced(why) => writeln!(f, "  {:16}  {k}: {why}", "not placed")?,
                Closure::Released => writeln!(f, "  {:16}  {k}", "released")?,
                Closure::Misaligned(why) => writeln!(f, "  {:16}  {k}: {why}", "misaligned")?,
            }
        }
        for (p, x) in &self.clearances {
            writeln!(f, "  {:16}  {p}: {x} mm between copies", "clear")?;
        }
        for (a, b) in &self.overlaps {
            writeln!(f, "  {:16}  {a} and {b}", "overlap")?;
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
    for (ki, (k, why)) in placed.held.iter().enumerate() {
        if let Some(why) = why {
            uncarried.push(format!("`{}`: {why}", k.name));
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
