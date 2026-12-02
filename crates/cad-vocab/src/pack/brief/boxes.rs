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

use super::{Bound, Concept, Connection, Draft, Face, Holding, Mark, extent_of, under};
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
}

/// A `limit`'s verdict from the boxes alone.
#[derive(Clone, Debug, PartialEq)]
pub enum FromBoxes {
    /// Met, at this figure in mm.
    Met(f64),
    /// Not met: the figure, and by how much, in mm.
    NotMet { figure: f64, by: f64 },
    /// Not yet testable from the boxes: why.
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
    envelope: Option<[f64; 3]>,
    verdicts: Vec<(String, FromBoxes)>,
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
            .map(|(t, v)| (t.as_str(), v.clone()))
            .collect()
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
/// to, face to face, then along that face by `:at`.
fn offset(on: Face, at: [f64; 2], from_extent: [f64; 3], to_extent: [f64; 3]) -> [f64; 3] {
    let n = normal(on);
    let (u, v) = plane(on);
    let [au, av] = at;
    let across = scale(n, (along(n, to_extent) + along(n, from_extent)) / 2.0);
    add(across, add(scale(u, au), scale(v, av)))
}

/// A figure for the report: to the thousandth of a mm, and no negative
/// zero.
fn clean(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0 + 0.0
}

/// A node as the arrangements read it: its path, whether it is a part (an
/// assembly's box is its own envelope, where it has one), and its box, or
/// why it has none.
struct Boxed<'a> {
    path: &'a str,
    part: bool,
    extent: Result<[f64; 3], String>,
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

fn arrangement(c: &Concept, drafts: &[Draft], state: &str, taking: Vec<String>) -> Arrangement {
    let when = (!state.is_empty()).then_some(state);
    let nodes: Vec<Boxed<'_>> = c
        .nodes
        .iter()
        .filter(|n| (n.kind == "part" || n.kind == "assembly") && included(c, &n.path, &taking))
        .map(|n| Boxed {
            path: &n.path,
            part: n.kind == "part",
            extent: match (n.envelope, n.kind) {
                (Some([Some(l), Some(w), Some(h)]), _) => Ok([l, w, h]),
                (Some(_), _) => Err(format!("`{}` has a `?` in its envelope", n.path)),
                (None, "part") => Err(format!("`{}` has no envelope yet", n.path)),
                (None, _) => Err(format!(
                    "`{}` is an assembly with no envelope of its own",
                    n.path
                )),
            },
        })
        .collect();
    let extent = |p: &str| nodes.iter().find(|b| b.path == p).map(|b| b.extent.clone());
    let active: Vec<&Connection> = c
        .connections
        .iter()
        .filter(|k| {
            k.holds_in(when) && included(c, &k.ends.0, &taking) && included(c, &k.ends.1, &taking)
        })
        .collect();

    // breadth first from the tree's first box
    let mut centre: Vec<(&str, [f64; 3])> = Vec::new();
    let mut placed_by: Vec<(usize, String)> = Vec::new();
    let root = nodes
        .iter()
        .find_map(|b| b.extent.as_ref().ok().map(|e| (b.path, *e)));
    if let Some((path, e)) = root {
        centre.push((path, scale(e, 0.5)));
    }
    let mut next = 0;
    while let Some((u, cu)) = centre.get(next).copied() {
        next = next.saturating_add(1);
        for (i, k) in active.iter().enumerate() {
            let Some((on, _from, at)) = k.landing_in(when).and_then(|l| l.faces()) else {
                continue;
            };
            let (a, b) = (k.ends.0.as_str(), k.ends.1.as_str());
            let other = if a == u {
                b
            } else if b == u {
                a
            } else {
                continue;
            };
            if centre.iter().any(|(p, _)| *p == other) {
                continue;
            }
            let (Some(Ok(ea)), Some(Ok(eb))) = (extent(a), extent(b)) else {
                continue;
            };
            let d = offset(on, at, ea, eb);
            let placed = if other == a { add(cu, d) } else { sub(cu, d) };
            centre.push((other, placed));
            placed_by.push((i, other.to_owned()));
        }
    }
    let root_name = root.map_or("", |(p, _)| p);
    let at_centre = |p: &str| centre.iter().find(|(q, _)| *q == p).map(|(_, at)| *at);

    let mut closures = Vec::new();
    for (i, k) in active.iter().enumerate() {
        let (a, b) = (k.ends.0.as_str(), k.ends.1.as_str());
        let closure = if let Some((_, other)) = placed_by.iter().find(|(j, _)| *j == i) {
            Closure::Places(other.clone())
        } else if let Some((on, _from, at)) = k.landing_in(when).and_then(|l| l.faces()) {
            match (extent(a), extent(b)) {
                (Some(Err(why)), _) | (_, Some(Err(why))) => Closure::NotPlaced(why),
                (Some(Ok(ea)), Some(Ok(eb))) => match (at_centre(a), at_centre(b)) {
                    (Some(ca), Some(cb)) => {
                        let gap = sub(sub(ca, cb), offset(on, at, ea, eb));
                        let [g0, g1, g2] = gap;
                        if [g0, g1, g2].iter().all(|g| g.abs() <= TOLERANCE) {
                            Closure::Closes
                        } else {
                            Closure::Gap([clean(g0), clean(g1), clean(g2)])
                        }
                    }
                    (_, _) => Closure::NotPlaced(format!(
                        "no connection with a landing reaches it from `{root_name}`"
                    )),
                },
                (_, _) => Closure::NotPlaced("an end is not in this arrangement".to_owned()),
            }
        } else {
            Closure::NotPlaced("where it lands is not said yet".to_owned())
        };
        closures.push((k.name.clone(), closure));
    }

    let mut boxes = Vec::new();
    let mut unplaced = Vec::new();
    for b in &nodes {
        match (&b.extent, at_centre(b.path)) {
            (Ok(e), Some(cb)) => {
                let half = scale(*e, 0.5);
                let lo = sub(cb, half).map(clean);
                let hi = add(cb, half).map(clean);
                boxes.push((b.path.to_owned(), lo, hi));
            }
            (Ok(_), None) => unplaced.push((
                b.path.to_owned(),
                format!("no connection with a landing reaches it from `{root_name}`"),
            )),
            (Err(why), _) if b.part => unplaced.push((b.path.to_owned(), why.clone())),
            (Err(_), _) => {}
        }
    }
    let mut overlaps = Vec::new();
    for (i, (p, lo, hi)) in boxes.iter().enumerate() {
        for (q, lo2, hi2) in boxes.iter().skip(i.saturating_add(1)) {
            if under(p, q) || under(q, p) {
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
    let envelope = if unplaced.is_empty() && !boxes.is_empty() {
        let lo = boxes.iter().map(|(_, lo, _)| *lo).reduce(|a, b| {
            let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
            [a0.min(b0), a1.min(b1), a2.min(b2)]
        });
        let hi = boxes.iter().map(|(_, _, hi)| *hi).reduce(|a, b| {
            let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
            [a0.max(b0), a1.max(b1), a2.max(b2)]
        });
        lo.zip(hi).map(|(lo, hi)| sub(hi, lo).map(clean))
    } else {
        None
    };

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
        let verdict = match (extent_of(&d.subject), envelope, d.bound) {
            (None, _, _) => FromBoxes::NotYetTestable(
                "a measure between sides is read from the build's facts, not from boxes".to_owned(),
            ),
            (Some(_), None, _) => FromBoxes::NotYetTestable(if boxes.is_empty() {
                "no box is placed".to_owned()
            } else {
                format!(
                    "not every part is placed: {}",
                    unplaced
                        .iter()
                        .map(|(p, why)| format!("`{p}`, {why}"))
                        .collect::<Vec<_>>()
                        .join("; ")
                )
            }),
            (Some(_), Some(_), None | Some((_, None))) => {
                FromBoxes::NotYetTestable("its bound is `? mm`".to_owned())
            }
            (Some(axis), Some([x, y, z]), Some((bound, Some(f)))) => {
                let figure = match axis {
                    0 => x,
                    1 => y,
                    _ => z,
                };
                let over = match bound {
                    Bound::AtMost => figure - f,
                    Bound::AtLeast => f - figure,
                };
                if over <= TOLERANCE {
                    FromBoxes::Met(figure)
                } else {
                    FromBoxes::NotMet {
                        figure,
                        by: clean(over),
                    }
                }
            }
        };
        verdicts.push((d.text.clone(), verdict));
    }

    Arrangement {
        state: state.to_owned(),
        taking,
        boxes,
        closures,
        unplaced,
        overlaps,
        envelope,
        verdicts,
    }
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
            }
        }
        for (a, b) in &self.overlaps {
            writeln!(f, "  {:16}  {a} and {b}", "overlap")?;
        }
        match self.envelope {
            Some(e) => writeln!(f, "  {:16}  {}", "envelope", mm(e))?,
            None => writeln!(f, "  {:16}  not yet: not every part is placed", "envelope")?,
        }
        for (t, v) in &self.verdicts {
            match v {
                FromBoxes::Met(x) => writeln!(f, "  {:16}  {t}: {x} mm", "met")?,
                FromBoxes::NotMet { figure, by } => {
                    writeln!(f, "  {:16}  {t}: {figure} mm, by {by} mm", "not met")?;
                }
                FromBoxes::NotYetTestable(why) => {
                    writeln!(f, "  {:16}  {t}: {why}", "not yet testable")?;
                }
            }
        }
        Ok(())
    }
}
