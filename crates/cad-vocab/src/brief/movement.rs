//! How a joint moves (row T9.6, cad-core-100; the designs of receipts
//! cad-core-098 and cad-core-099, the owner's answers of 2026-12-16 20:11
//! and 20:23): intent first, then the means, then the verdict. The intent is
//! the joint, a connection that says `:freedoms`, its freedoms, their limits
//! and what is required of them; the means are the other connections that
//! lie on a way from one of its parts to the other, found by their ends;
//! the verdict, in each state, is what the means engaged there leave free,
//! each line with its cause.
//!
//! The derivation is rank and intersection on six-vectors, no solver and no
//! iteration (098, answer 3): a movement is a twist, a turn about a line
//! (its direction, and the line's point crossed with it) or a slide along a
//! direction; what a pairing leaves is the span of its twists, by the table
//! of causes (cad-board); ways in parallel leave the intersection, links in
//! series the sum. Directions are read with every part standing as its box
//! stands, unturned, at the joint's rest: a first-order reading. A graph of
//! ways that is not series and parallel is not counted.
//!
//! One function is the seam: `movement`, the section of the report for one
//! arrangement.

use super::boxes::Arrangement;
use super::{Bound, Concept, Connection, EXTENTS, Freedom, Holding, How, Joint, spoken};
use cad_board::api::assembly::{InterfaceKind, Mating, Motion};
use std::fmt::Write as _;

/// A twist, a turn's direction then the velocity of the point at the
/// origin: `(ω, v)`.
type Twist = [f64; 6];

/// How close two figures are to count as one.
const NEAR: f64 = 1e-7;

/// The movement of each joint in the state of one arrangement, as the
/// report prints it after that arrangement's boxes; empty where the brief
/// states no joint (a brief written before this row reads as it did).
pub(super) fn movement(c: &Concept, a: &Arrangement) -> String {
    let state = a.state();
    // a joint moves state by state: "every state" only where the brief
    // names none
    if c.joints.is_empty() || (state.is_empty() && !c.states().is_empty()) {
        return String::new();
    }
    let mut out = String::new();
    let when = if state.is_empty() {
        "every state".to_owned()
    } else {
        format!("when {state}")
    };
    let _ = write!(out, "movement, {when}");
    if !a.taking().is_empty() {
        let _ = write!(out, ", taking {}", a.taking().join(", "));
    }
    out.push('\n');
    for j in &c.joints {
        let Some(k) = c.connections.iter().find(|k| k.name == j.name) else {
            continue;
        };
        if k.holding == Holding::SetAside {
            continue;
        }
        let ways = ways(c, k);
        if ways.is_empty() {
            out.push_str(&no_means(j, k, state));
            continue;
        }
        out.push_str(&judged(c, j, k, &ways, state));
    }
    out
}

// ---------------------------------------------------------------------------
// six-vectors
// ---------------------------------------------------------------------------

fn dot(a: &Twist, b: &Twist) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn norm(a: &Twist) -> f64 {
    dot(a, a).sqrt()
}

/// `a` less `k` times `b`.
fn less(a: &Twist, b: &Twist, k: f64) -> Twist {
    let mut out = [0.0; 6];
    for (o, (x, y)) in out.iter_mut().zip(a.iter().zip(b)) {
        *o = x - k * y;
    }
    out
}

fn unit(i: usize) -> Twist {
    let mut u = [0.0; 6];
    if let Some(x) = u.get_mut(i) {
        *x = 1.0;
    }
    u
}

/// An orthonormal basis of the span of `vs`, in the order given.
fn basis(vs: impl IntoIterator<Item = Twist>) -> Vec<Twist> {
    let mut out: Vec<Twist> = Vec::new();
    for v in vs {
        let mut r = v;
        for b in &out {
            r = less(&r, b, dot(&r, b));
        }
        let n = norm(&r);
        if n > NEAR {
            out.push(r.map(|x| x / n));
        }
    }
    out
}

/// What is square to the span `s` (an orthonormal basis).
fn complement(s: &[Twist]) -> Vec<Twist> {
    let all = basis(s.iter().copied().chain((0..6).map(unit)));
    all.into_iter().skip(s.len()).collect()
}

/// The movements two ways in parallel both leave.
fn intersect(a: &[Twist], b: &[Twist]) -> Vec<Twist> {
    complement(&basis(complement(a).into_iter().chain(complement(b))))
}

/// The movements two links in series leave between them.
fn sum(a: &[Twist], b: &[Twist]) -> Vec<Twist> {
    basis(a.iter().chain(b).copied())
}

/// Whether `v` lies in the span `s`.
fn contains(s: &[Twist], v: &Twist) -> bool {
    let mut r = *v;
    for b in s {
        r = less(&r, b, dot(&r, b));
    }
    norm(&r) <= NEAR * norm(v).max(1.0)
}

fn turn(d: [f64; 3], p: [f64; 3]) -> Twist {
    let [a, b, c] = p;
    let [x, y, z] = d;
    [x, y, z, b * z - c * y, c * x - a * z, a * y - b * x]
}

fn slide(d: [f64; 3]) -> Twist {
    let [x, y, z] = d;
    [0.0, 0.0, 0.0, x, y, z]
}

fn axis(i: usize) -> [f64; 3] {
    let mut u = [0.0; 3];
    if let Some(x) = u.get_mut(i) {
        *x = 1.0;
    }
    u
}

/// A direction of a part: an extent, leaning `tilt` degrees toward
/// another.
fn direction(of: usize, tilt: Option<(f64, usize)>) -> [f64; 3] {
    let base = axis(of);
    let Some((deg, toward)) = tilt else {
        return base;
    };
    let (s, c) = deg.to_radians().sin_cos();
    let t = axis(toward);
    let mut out = [0.0; 3];
    for (o, (b, w)) in out.iter_mut().zip(base.iter().zip(t)) {
        *o = c * b + s * w;
    }
    out
}

/// Two directions square to `d`.
fn across(d: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let t = basis(std::iter::once(slide(d)).chain([0, 1, 2].map(|i| slide(axis(i)))));
    let pick = |i: usize| {
        t.get(i).map_or([0.0; 3], |v| {
            let [_, _, _, x, y, z] = *v;
            [x, y, z]
        })
    };
    (pick(1), pick(2))
}

// ---------------------------------------------------------------------------
// the means
// ---------------------------------------------------------------------------

/// The connections that are the joint's means: every other connection, not
/// set aside, on a way from one of its parts to the other that passes no
/// part twice; a plain joint is intent and is no one's means (099, answer
/// 3); a click joint is its own.
fn ways<'a>(c: &'a Concept, k: &Connection) -> Vec<&'a Connection> {
    let candidates: Vec<&Connection> = c
        .connections
        .iter()
        .filter(|m| m.holding != Holding::SetAside)
        .filter(|m| !(m.freedoms.is_some() && m.sides.is_none()))
        .collect();
    let mut on: Vec<bool> = vec![false; candidates.len()];
    let mut path: Vec<usize> = Vec::new();
    let mut seen: Vec<&str> = vec![k.ends.0.as_str()];
    walk(
        &candidates,
        k.ends.0.as_str(),
        k.ends.1.as_str(),
        &mut seen,
        &mut path,
        &mut on,
    );
    candidates
        .into_iter()
        .zip(on)
        .filter_map(|(m, on)| on.then_some(m))
        .collect()
}

/// Each way from `at` to `to` passing no part twice: the connections on
/// one are marked.
fn walk<'a>(
    all: &[&'a Connection],
    at: &str,
    to: &str,
    seen: &mut Vec<&'a str>,
    path: &mut Vec<usize>,
    on: &mut [bool],
) {
    if at == to {
        for i in path.iter() {
            if let Some(x) = on.get_mut(*i) {
                *x = true;
            }
        }
        return;
    }
    for (i, m) in all.iter().copied().enumerate() {
        let next: &'a str = if m.ends.0 == at {
            m.ends.1.as_str()
        } else if m.ends.1 == at {
            m.ends.0.as_str()
        } else {
            continue;
        };
        if seen.contains(&next) || path.contains(&i) {
            continue;
        }
        seen.push(next);
        path.push(i);
        walk(all, next, to, seen, path, on);
        path.pop();
        seen.pop();
    }
}

/// What one way, or a reduction of several, leaves, and why.
#[derive(Clone, Debug)]
enum Reading {
    /// The movements it leaves, by rank.
    Known(Vec<Twist>),
    /// Not yet testable: why.
    Unknown(String),
}

/// A way between two parts in the reduction: its reading and its causes.
#[derive(Clone, Debug)]
struct Way {
    ends: (String, String),
    reading: Reading,
    causes: Vec<String>,
}

impl Way {
    fn other(&self, end: &str) -> Option<&str> {
        if self.ends.0 == end {
            Some(&self.ends.1)
        } else if self.ends.1 == end {
            Some(&self.ends.0)
        } else {
            None
        }
    }

    fn joins(&self, a: &str, b: &str) -> bool {
        (self.ends.0 == a && self.ends.1 == b) || (self.ends.0 == b && self.ends.1 == a)
    }
}

/// An interface's spec, by path.
fn spec<'a>(c: &'a Concept, path: &str) -> Option<&'a super::Spec> {
    c.nodes
        .iter()
        .find(|n| n.path == path)
        .and_then(|n| n.interface.as_ref())
}

/// How many off a node is, where said.
fn off(c: &Concept, path: &str) -> Option<u32> {
    c.nodes
        .iter()
        .find(|n| n.path == path)
        .and_then(|n| n.off)
        .flatten()
}

/// An interface's axis in its part's frame: its `:about`, leaning as it
/// says, or square to the face it sits `:on`; `None` where neither is said.
fn interface_axis(x: &super::Spec) -> Option<[f64; 3]> {
    let by_name = |a: &str| match a {
        "length" | "x" => Some(0),
        "width" | "y" => Some(1),
        "height" | "z" => Some(2),
        _ => None,
    };
    if let Some(a) = x.axis.as_deref().and_then(by_name) {
        return Some(direction(a, x.tilt));
    }
    x.on.map(|f| axis(f.axis()))
}

/// An axis as a sentence says it, in the words of the part it is of.
fn axis_said(x: &super::Spec, part: &str) -> Option<String> {
    let a = x.axis.as_deref()?;
    let name = match a {
        "x" => "length",
        "y" => "width",
        "z" => "height",
        other => other,
    };
    let tilt = x.tilt.map_or_else(String::new, |(deg, toward)| {
        let t = EXTENTS
            .iter()
            .find(|(_, i)| *i == toward)
            .map_or("", |(e, _)| *e);
        format!(" tilted {deg} deg toward its {t}")
    });
    Some(format!("about the {part}'s {name}{tilt}"))
}

/// Whether two directions lie on one line.
fn parallel(a: [f64; 3], b: [f64; 3]) -> bool {
    let [p, q, r] = a;
    let [x, y, z] = b;
    let c = [q * z - r * y, r * x - p * z, p * y - q * x];
    c.iter().map(|v| v * v).sum::<f64>().sqrt() <= NEAR
}

/// The twists a pairing leaves, its axis `d` through `p`.
fn leaves(motions: &[Motion], d: [f64; 3], p: [f64; 3]) -> Vec<Twist> {
    let (u, w) = across(d);
    let mut out: Vec<Twist> = Vec::new();
    for m in motions {
        match m {
            Motion::TurnAbout => out.push(turn(d, p)),
            Motion::SlideAlong => out.push(slide(d)),
            Motion::TurnsAcross => {
                out.push(turn(u, p));
                out.push(turn(w, p));
            }
            Motion::SlidesAcross => {
                out.push(slide(u));
                out.push(slide(w));
            }
            Motion::Screw => {
                let t = turn(d, p);
                let s = slide(d);
                let mut both = [0.0; 6];
                for (o, (a, b)) in both.iter_mut().zip(t.iter().zip(s)) {
                    *o = a + b;
                }
                out.push(both);
            }
        }
    }
    basis(out)
}

/// What one connection, engaged, leaves between its two parts, and why
/// (098, answer 3, point 1).
fn read(c: &Concept, k: &Connection, words: &[(String, [f64; 3])]) -> Way {
    let ends = (k.ends.0.clone(), k.ends.1.clone());
    let unknown = |why: String, cause: String| Way {
        ends: ends.clone(),
        reading: Reading::Unknown(why),
        causes: vec![cause],
    };
    if let Some(what) = &k.considered {
        let why = format!("`{}` is still considered (\"{what}\")", k.name);
        return unknown(why.clone(), why);
    }
    let Some((from, to)) = &k.sides else {
        let why = format!("no means said: `{}` says no interface", k.name);
        return unknown(why.clone(), why);
    };
    let (Some(a), Some(b)) = (spec(c, from), spec(c, to)) else {
        let why = format!("`{}`: a side is no interface", k.name);
        return unknown(why.clone(), why);
    };
    let kind = |x: &super::Spec| x.offers.and_then(InterfaceKind::parse);
    let pairing = c.pairing(k).unwrap_or_else(|| "a click".to_owned());
    let (Some(ka), Some(kb)) = (kind(a), kind(b)) else {
        let side = if kind(a).is_none() { from } else { to };
        let why = format!("`{side}` does not say what it offers");
        return unknown(why.clone(), format!("`{}`: {why}", k.name));
    };
    let Some(mating) = ka.mates_with(kb) else {
        let why = format!("`{}`: {pairing} make no pair", k.name);
        return unknown(why.clone(), why);
    };
    let row = mating.freedoms();
    let host = spoken(&k.ends.1);
    let mut head = format!("`{}`, {pairing}", k.name);
    let count = off(c, to).or_else(|| off(c, from)).filter(|n| *n > 1);
    // a pairing that leaves nothing, or everything, has no axis to read
    let needs_axis = !(row.leaves().is_empty() || row.leaves().len() == 4);
    // the side it goes to says the axis: the part it comes from may stand
    // turned on it, as no `:turned` can say (F3's inclined seat); the other
    // side's only where the host says none
    let d = interface_axis(b).or_else(|| interface_axis(a));
    let distinct = needs_axis
        && count.is_some()
        && d.zip(b.on.or(a.on))
            .is_some_and(|(d, f)| parallel(d, axis(f.axis())));
    if let Some(n) = count {
        let _ = write!(head, ", {n} off");
        if distinct {
            head.push_str(" on parallel axes");
        }
    }
    if let Some(said) = axis_said(b, &host).or_else(|| axis_said(a, &spoken(&k.ends.0))) {
        let _ = write!(head, ", {said}");
    }
    if matches!(mating, Mating::Clamps | Mating::Dogs | Mating::RopeOnCleat) {
        head.push_str(", engaged");
    }
    if !row.counted() {
        let why = format!(
            "`{}`, {pairing}: a rope pulls one way; what it holds is read with its reach (cad-core-101)",
            k.name
        );
        return unknown(why.clone(), why);
    }
    let Some(d) = d.or((!needs_axis).then_some([0.0, 0.0, 1.0])) else {
        let why = format!("`{}`: the axis of `{to}` is not said (`:about`)", k.name);
        return unknown(why.clone(), why);
    };
    // dogs engaged tie the two turns one to one, the same sense: the turn
    // between them is taken (098, answer 2: the verdict's reading beside
    // the board's)
    let motions: Vec<Motion> = row
        .leaves()
        .iter()
        .copied()
        .filter(|m| !(mating == Mating::Dogs && *m == Motion::TurnAbout))
        .collect();
    let copies = if distinct { count.unwrap_or(1) } else { 1 };
    let face = b.on.or(a.on).map_or(0, |f| match f.axis() {
        0 => 1,
        _ => 0,
    });
    let mut space: Option<Vec<Twist>> = None;
    for i in 0..copies {
        let mut p = [0.0; 3];
        if let Some(x) = p.get_mut(face) {
            *x = 100.0 * f64::from(i);
        }
        let one = leaves(&motions, d, p);
        space = Some(match space {
            Some(s) => intersect(&s, &one),
            None => one,
        });
    }
    let space = space.unwrap_or_default();
    let mut cause = format!("{head}: {}", described(&space, &host, words));
    if mating == Mating::Dogs {
        cause.push_str(
            " (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense)",
        );
    } else if mating == Mating::Gears {
        cause
            .push_str(" (from the table: the teeth tie the two turns, reversed; a tie not judged)");
    } else if let Some(why) = row.ruled() {
        let _ = write!(cause, " (from the table, not the geometry: {why})");
    }
    Way {
        ends,
        reading: Reading::Known(space),
        causes: vec![cause],
    }
}

/// The movements a span leaves, said in the words of `part` (`the slide
/// along the shaft's length`), or what it takes where it leaves most.
fn described(space: &[Twist], part: &str, words: &[(String, [f64; 3])]) -> String {
    match space.len() {
        0 => "takes all six".to_owned(),
        6 => "leaves all six".to_owned(),
        4 | 5 => format!("leaves all but {}", named(&complement(space), part, words)),
        _ => format!("leaves {}", named(space, part, words)),
    }
}

/// The movements of a span by name: turns about and slides along the
/// part's extents and the directions a joint's freedoms say, as many as
/// span it.
fn named(space: &[Twist], part: &str, words: &[(String, [f64; 3])]) -> String {
    let mut candidates: Vec<(String, Twist)> = Vec::new();
    for (name, d) in words
        .iter()
        .cloned()
        .chain(EXTENTS.iter().map(|(e, i)| ((*e).to_owned(), axis(*i))))
    {
        candidates.push((
            format!("the turn about the {part}'s {name}"),
            turn(d, [0.0; 3]),
        ));
        candidates.push((format!("the slide along the {part}'s {name}"), slide(d)));
    }
    let mut chosen: Vec<Twist> = Vec::new();
    let mut said: Vec<String> = Vec::new();
    for (name, t) in candidates {
        if chosen.len() == space.len() {
            break;
        }
        if contains(space, &t) && !contains(&basis(chosen.iter().copied()), &t) {
            chosen.push(t);
            said.push(name);
        }
    }
    if let Some(more) = space.len().checked_sub(said.len()).filter(|m| *m > 0) {
        said.push(format!("{more} more"));
    }
    match said.as_slice() {
        [] => "nothing".to_owned(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// Two ways in parallel: what both leave.
fn parallel_ways(a: Way, b: Way) -> Way {
    let free = |w: &Way| matches!(&w.reading, Reading::Known(s) if s.len() == 6);
    let ends = a.ends.clone();
    // a way that leaves all six holds nothing, and is no cause
    if free(&a) {
        return Way { ends, ..b };
    }
    if free(&b) {
        return a;
    }
    let mut causes = a.causes.clone();
    causes.extend(b.causes.clone());
    let reading = match (a.reading, b.reading) {
        (Reading::Known(x), Reading::Known(y)) => Reading::Known(intersect(&x, &y)),
        (Reading::Known(x), Reading::Unknown(_)) if x.is_empty() => Reading::Known(x),
        (Reading::Unknown(_), Reading::Known(y)) if y.is_empty() => Reading::Known(y),
        (Reading::Unknown(w), Reading::Known(_)) | (Reading::Known(_), Reading::Unknown(w)) => {
            Reading::Unknown(w)
        }
        (Reading::Unknown(v), Reading::Unknown(w)) => Reading::Unknown(format!("{v}; {w}")),
    };
    Way {
        ends,
        reading,
        causes,
    }
}

/// Two links in series through `node`: what either leaves.
fn series(a: Way, b: Way, node: &str, from: &str) -> Way {
    let (first, second) = if b.other(node) == Some(from) {
        (b, a)
    } else {
        (a, b)
    };
    let ends = (
        first.other(node).unwrap_or_default().to_owned(),
        second.other(node).unwrap_or_default().to_owned(),
    );
    let reading = match (first.reading, second.reading) {
        (Reading::Known(x), Reading::Known(y)) => Reading::Known(sum(&x, &y)),
        (Reading::Unknown(w), _) | (_, Reading::Unknown(w)) => Reading::Unknown(w),
    };
    let mut through = format!("through `{}`: ", spoken(node).replace(' ', "-"));
    let all: Vec<String> = first.causes.into_iter().chain(second.causes).collect();
    through.push_str(&all.join("; "));
    Way {
        ends,
        reading,
        causes: vec![through],
    }
}

/// The ways between `x` and `y`, reduced in series and in parallel to one;
/// `None` where they do not reduce (098, answer 5), or nothing joins them.
fn reduce(mut ways: Vec<Way>, x: &str, y: &str) -> Result<Way, Option<String>> {
    loop {
        let mut changed = false;
        // in parallel
        'merge: for i in 0..ways.len() {
            for j in i.saturating_add(1)..ways.len() {
                let (Some(p), Some(q)) = (ways.get(i), ways.get(j)) else {
                    continue;
                };
                if p.joins(&q.ends.0, &q.ends.1) {
                    let b = ways.remove(j);
                    let a = ways.remove(i);
                    // in the order written: the merged way where the first was
                    ways.insert(i, parallel_ways(a, b));
                    changed = true;
                    break 'merge;
                }
            }
        }
        if changed {
            continue;
        }
        // in series, through a part that is neither end
        let mut parts: Vec<String> = Vec::new();
        for w in &ways {
            for e in [&w.ends.0, &w.ends.1] {
                if e != x && e != y && !parts.contains(e) {
                    parts.push(e.clone());
                }
            }
        }
        for n in parts {
            let at: Vec<usize> = ways
                .iter()
                .enumerate()
                .filter(|(_, w)| w.ends.0 == n || w.ends.1 == n)
                .map(|(i, _)| i)
                .collect();
            match at.as_slice() {
                [only] => {
                    ways.remove(*only);
                    changed = true;
                }
                [i, j] => {
                    let b = ways.remove(*j);
                    let a = ways.remove(*i);
                    ways.push(series(a, b, &n, x));
                    changed = true;
                }
                _ => continue,
            }
            break;
        }
        if !changed {
            break;
        }
    }
    if ways.len() == 1 && ways.first().is_some_and(|w| w.joins(x, y)) {
        return ways.pop().ok_or(None);
    }
    if ways.is_empty() {
        return Err(None);
    }
    Err(Some(
        "the ways between them close a loop through three parts or more: not counted".to_owned(),
    ))
}

// ---------------------------------------------------------------------------
// the verdict
// ---------------------------------------------------------------------------

/// What a freedom is meant to be in a state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Meant {
    Free,
    Held,
    Carried,
}

impl Meant {
    fn of(j: &Joint, f: &Freedom, state: &str) -> Meant {
        if f.carried {
            Meant::Carried
        } else if held_in(j, f, state) {
            Meant::Held
        } else {
            Meant::Free
        }
    }

    fn said(self) -> &'static str {
        match self {
            Meant::Free => "free here",
            Meant::Held => "held here",
            Meant::Carried => "carried",
        }
    }
}

/// A freedom's direction in the frame of the part the joint goes to.
fn freedom_twists(f: &Freedom) -> Option<(bool, [f64; 3])> {
    match f.how {
        How::About(a) => Some((true, direction(a, f.tilt))),
        How::Along(a) => Some((false, direction(a, f.tilt))),
        How::Path => None,
    }
}

/// Whether a span leaves a freedom: a turn about its direction, about any
/// line; a slide along it; a path, any movement at all.
fn leaves_freedom(space: &[Twist], f: &Freedom) -> bool {
    match freedom_twists(f) {
        Some((true, [x, y, z])) => {
            let turns = basis(space.iter().map(|t| {
                let [a, b, c, ..] = *t;
                [a, b, c, 0.0, 0.0, 0.0]
            }));
            contains(&turns, &[x, y, z, 0.0, 0.0, 0.0])
        }
        Some((false, d)) => contains(space, &slide(d)),
        None => !space.is_empty(),
    }
}

/// The words a joint's freedoms add to a part's extents: a tilted
/// direction by how it is said.
fn words_of(j: &Joint) -> Vec<(String, [f64; 3])> {
    j.freedoms
        .iter()
        .filter_map(|f| {
            let (deg, toward) = f.tilt?;
            let (_, d) = freedom_twists(f)?;
            let from = match f.how {
                How::About(a) | How::Along(a) => a,
                How::Path => return None,
            };
            let name = |i: usize| {
                EXTENTS
                    .iter()
                    .find(|(_, x)| *x == i)
                    .map_or("", |(e, _)| *e)
            };
            Some((
                format!(
                    "{} tilted {deg} deg toward its {}",
                    name(from),
                    name(toward)
                ),
                d,
            ))
        })
        .collect()
}

/// How a freedom goes, with a path's two ends where its limit says them.
fn freedom_said(j: &Joint, f: &Freedom, part: &str) -> String {
    let mut out = format!("a freedom {}", f.said(part));
    if f.how == How::Path
        && let Some(l) = j
            .limits
            .iter()
            .find(|l| l.subject == f.path && l.from.is_some() && l.to.is_some())
    {
        let _ = write!(
            out,
            ", from {} to {}",
            l.from.as_deref().unwrap_or_default(),
            l.to.as_deref().unwrap_or_default()
        );
    }
    if f.carried {
        out.push_str(", carried");
    }
    out
}

/// The verdict on one joint in one state, from its means.
fn judged(c: &Concept, j: &Joint, k: &Connection, ways: &[&Connection], state: &str) -> String {
    let st = (!state.is_empty()).then_some(state);
    let words = words_of(j);
    let (x, y) = (k.ends.0.as_str(), k.ends.1.as_str());
    let engaged: Vec<&&Connection> = ways
        .iter()
        .filter(|m| !m.released_in(st) && m.holds_in(st))
        .collect();
    let released: Vec<String> = ways
        .iter()
        .filter(|m| m.released_in(st))
        .map(|m| format!("`{}`", m.name))
        .collect();
    let read: Vec<Way> = engaged.iter().map(|m| read(c, m, &words)).collect();
    let part = spoken(y);
    let reduced = reduce(read, x, y);
    let meant: Vec<(&Freedom, Meant)> = j
        .freedoms
        .iter()
        .map(|f| (f, Meant::of(j, f, state)))
        .collect();
    let free_here = meant.iter().any(|(_, m)| *m == Meant::Free);
    let mut lines: Vec<String> = Vec::new();
    let mut verdict = "met";
    // what each freedom is found, or why it cannot be told
    let found: Result<(Vec<String>, Vec<Twist>), String> = match &reduced {
        Ok(w) => match &w.reading {
            Reading::Known(s) => Ok((w.causes.clone(), s.clone())),
            Reading::Unknown(why) => Err(why.clone()),
        },
        // nothing engaged: all six free
        Err(None) => Ok((Vec::new(), (0..6).map(unit).collect())),
        Err(Some(why)) => Err(why.clone()),
    };
    let mut found_free: Vec<&str> = Vec::new();
    match &found {
        Ok((causes, space)) => {
            for (i, (f, m)) in meant.iter().enumerate() {
                let free = leaves_freedom(space, f);
                // held where it is meant held; else taken (099, answer 4)
                let is = match (free, m) {
                    (true, _) => "free",
                    (false, Meant::Held) => "held",
                    (false, Meant::Free | Meant::Carried) => "taken",
                };
                if free {
                    found_free.push(f.name());
                }
                let ok = free == (*m == Meant::Free);
                let mut line = format!(
                    "    {:10}  {}; found {is}",
                    f.name(),
                    freedom_said(j, f, &part)
                );
                if !ok {
                    verdict = "not met";
                    let _ = write!(line, ": not met, it is meant to be {}", m.said());
                }
                lines.push(line);
                // the causes, once, under the first freedom
                if i == 0 {
                    for (n, cause) in causes.iter().enumerate() {
                        let lead = if n == 0 { "because" } else { "and" };
                        lines.push(format!("                {lead} {cause}"));
                    }
                }
            }
            let extra = space.len().saturating_sub(found_free.len());
            if extra > 0 {
                verdict = "not met";
                if reduced.is_err() {
                    let intended = j.freedoms.iter().filter(|f| !f.carried).count();
                    lines.push(format!(
                        "    {:10}  6 free: the {} is not attached to the {part}: not met, 6 found, {intended} intended",
                        "found",
                        spoken(x),
                    ));
                } else {
                    lines.push(format!(
                        "    {:10}  {extra} more free, not intended: {}: not met",
                        "found",
                        described(space, &part, &words)
                    ));
                }
            }
        }
        Err(why) => {
            verdict = "not yet testable";
            for (f, _) in &meant {
                lines.push(format!(
                    "    {:10}  {}; not yet testable: {why}",
                    f.name(),
                    freedom_said(j, f, &part)
                ));
            }
        }
    }
    // what is required of its freedoms in this state
    for r in j
        .required
        .iter()
        .filter(|r| holds_in(r.when.as_deref(), state))
    {
        let Some((f, _)) = meant.iter().find(|(f, _)| f.path == r.subject) else {
            continue;
        };
        let (is, why) = match &found {
            Err(why) => ("not yet testable", why.clone()),
            Ok(_) => {
                let free = found_free.contains(&f.name());
                if r.carried {
                    if free {
                        ("not met", "found free".to_owned())
                    } else {
                        ("met", "found taken".to_owned())
                    }
                } else if r.held {
                    if free {
                        ("not met", "found free".to_owned())
                    } else {
                        ("met", "found held".to_owned())
                    }
                } else {
                    within(j, f, r.figure.flatten())
                }
            }
        };
        if is == "not met" {
            verdict = "not met";
        }
        lines.push(format!("    {is:10}  {}: {why}", r.text));
    }
    if !released.is_empty() {
        let nothing = if engaged.is_empty() {
            ": nothing engaged"
        } else {
            ""
        };
        lines.push(format!(
            "    {:10}  {}{nothing}",
            "released",
            released.join(", ")
        ));
    }
    let mut out = format!(
        "{}, {}: {verdict}\n",
        header(j, k),
        if free_here { "free here" } else { "held here" }
    );
    for l in lines {
        out.push_str(&l);
        out.push('\n');
    }
    out
}

/// Where a freedom is set, against its stops (`require … :at`): within
/// them, or past one; met where no limit says otherwise.
fn within(j: &Joint, f: &Freedom, at: Option<f64>) -> (&'static str, String) {
    let Some(at) = at else {
        return ("not yet testable", "where it stands is `?`".to_owned());
    };
    let stops: Vec<(Bound, f64)> = j
        .limits
        .iter()
        .filter(|l| l.subject == f.path)
        .filter_map(|l| l.bound.and_then(|(b, v)| v.map(|v| (b, v))))
        .collect();
    if stops.is_empty() {
        return ("met", "set here; no limit says otherwise".to_owned());
    }
    let past = stops.iter().find(|(b, v)| match b {
        Bound::AtMost => at > *v + NEAR,
        Bound::AtLeast => at < *v - NEAR,
    });
    match past {
        Some((Bound::AtMost, v)) => ("not met", format!("past its stop, at most {v}")),
        Some((Bound::AtLeast, v)) => ("not met", format!("past its stop, at least {v}")),
        None => ("met", "within its limits".to_owned()),
    }
}

/// A joint's two parts as its header says them, the part it comes from to
/// the part it goes to.
fn header(j: &Joint, k: &Connection) -> String {
    format!(
        "  {}, {} to {}: {}",
        j.name,
        spoken(&k.ends.0).replace(' ', "-"),
        spoken(&k.ends.1).replace(' ', "-"),
        leaves_count(j)
    )
}

/// How many it leaves, as its header says it.
fn leaves_count(j: &Joint) -> String {
    let left = j.freedoms.iter().filter(|f| !f.carried).count();
    let n = j.count.map_or(left, |n| n.get());
    match n {
        0 => "leaves no freedom".to_owned(),
        1 => "leaves 1 freedom".to_owned(),
        n => format!("leaves {n} freedoms"),
    }
}

/// Whether a freedom is required held in `state` (or in every state).
fn held_in(j: &Joint, f: &Freedom, state: &str) -> bool {
    j.required
        .iter()
        .any(|r| r.subject == f.path && r.held && holds_in(r.when.as_deref(), state))
}

/// Whether a line said `:when` its state, or in every state, holds in
/// `state`.
fn holds_in(when: Option<&str>, state: &str) -> bool {
    when.is_none_or(|w| w == state)
}

/// A joint with nothing between its parts but itself: its movement not yet
/// testable, no means said (the ruler's ruling on cad-core-098).
fn no_means(j: &Joint, k: &Connection, state: &str) -> String {
    let part = spoken(&k.ends.1);
    let why = if k.lands() {
        format!(
            "no means said: `{}` places the {} and says no interface",
            j.name,
            spoken(&k.ends.0)
        )
    } else {
        "nothing joins them: no means said".to_owned()
    };
    let free = j
        .freedoms
        .iter()
        .any(|f| !f.carried && !held_in(j, f, state));
    let mut out = format!(
        "{}, {} here: not yet testable\n",
        header(j, k),
        if free || j.freedoms.is_empty() {
            "free"
        } else {
            "held"
        }
    );
    for f in &j.freedoms {
        let _ = writeln!(
            out,
            "    {:10}  {}; not yet testable: {why}",
            f.name(),
            freedom_said(j, f, &part)
        );
    }
    for r in j
        .required
        .iter()
        .filter(|r| holds_in(r.when.as_deref(), state))
    {
        let _ = writeln!(out, "    {:10}  {}: {why}", "not yet testable", r.text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A journal in a bore along x, and a face on a face square to x, in
    /// parallel: the turn about x alone.
    #[test]
    fn a_ring_and_a_shoulder_leave_the_turn() {
        let ring = leaves(&[Motion::TurnAbout, Motion::SlideAlong], axis(0), [0.0; 3]);
        let face = leaves(
            &[Motion::SlidesAcross, Motion::TurnAbout],
            axis(0),
            [0.0; 3],
        );
        let both = intersect(&ring, &face);
        assert_eq!(both.len(), 1);
        assert!(contains(&both, &turn(axis(0), [0.0; 3])));
    }

    /// Two journals on parallel axes leave the slide alone.
    #[test]
    fn parallel_axes_leave_the_slide() {
        let a = leaves(&[Motion::TurnAbout, Motion::SlideAlong], axis(0), [0.0; 3]);
        let b = leaves(
            &[Motion::TurnAbout, Motion::SlideAlong],
            axis(0),
            [0.0, 100.0, 0.0],
        );
        let both = intersect(&a, &b);
        assert_eq!(both.len(), 1);
        assert!(contains(&both, &slide(axis(0))));
    }

    /// Two turns in series on crossed axes: two turns, and not the third.
    #[test]
    fn a_cross_leaves_two_turns() {
        let a = leaves(&[Motion::TurnAbout], axis(1), [0.0; 3]);
        let b = leaves(&[Motion::TurnAbout], axis(2), [0.0; 3]);
        let s = sum(&a, &b);
        assert_eq!(s.len(), 2);
        assert!(!contains(&s, &turn(axis(0), [0.0; 3])));
    }

    /// A tilted direction is unit length and leans as said.
    #[test]
    fn a_tilt_leans() {
        let d = direction(2, Some((45.0, 0)));
        let [x, y, z] = d;
        assert!((x - z).abs() < 1e-12 && y.abs() < 1e-12);
        assert!(((x * x + z * z).sqrt() - 1.0).abs() < 1e-12);
    }
}
