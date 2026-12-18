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

use super::boxes::{Arrangement, Required};
use super::{Bound, Concept, Connection, EXTENTS, Freedom, Holding, Joint, spoken};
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
        } else {
            out.push_str(&judged(c, a, (j, k), &ways, state));
        }
        for line in contradicted(c, k) {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

/// `require <a> :locked-to <b>` in a brief that states a joint, judged by
/// the derivation and not by the old word (cad-core-101 S7): the means
/// engaged between the two in the state leave nothing, or what they leave,
/// with the cause; `None` where nothing joins them, for the boxes to say.
pub(super) fn locked(c: &Concept, state: &str, a: &str, b: &str) -> Option<Required> {
    let st = (!state.is_empty()).then_some(state);
    // a joint on a way between them, free in the state and with no means
    // said, is not yet testable, as the derivation reads it (rulings on
    // cad-core-110, question 2); where none is, the reading is as before
    let through = on_ways(c, a, b, true);
    let plain = |k: &Connection| k.freedoms.is_some() && k.sides.is_none();
    let bare: Vec<(&Joint, &Connection)> = through
        .iter()
        .copied()
        .filter(|k| plain(k) && !k.released_in(st) && k.holds_in(st) && ways(c, k).is_empty())
        .filter_map(|k| Some((c.joints.iter().find(|j| j.name == k.name)?, k)))
        .collect();
    let open = bare.iter().any(|(j, _)| free_in(j, state));
    let ways = if open {
        through.into_iter().filter(|k| !plain(k)).collect()
    } else {
        ways_between(c, a, b)
    };
    if ways.is_empty() && !open {
        return None;
    }
    let engaged: Vec<&Connection> = ways
        .into_iter()
        .filter(|m| !m.released_in(st) && m.holds_in(st))
        .collect();
    let mut read: Vec<Way> = engaged.iter().map(|m| self::read(c, m, &[])).collect();
    // the free joints' own reason, said first where the reading is unknown
    let free_why: Vec<String> = bare
        .iter()
        .filter(|(j, _)| free_in(j, state))
        .map(|(j, k)| {
            format!(
                "across `{}`, free in this state: {}",
                k.name,
                no_means_why(j, k)
            )
        })
        .collect();
    if open {
        // each such joint a way of its own: free, not yet testable; held,
        // holding
        read.extend(bare.iter().map(|(j, k)| {
            let (reading, why) = if free_in(j, state) {
                let why = format!("across `{}`, free in this state", k.name);
                (Reading::Unknown(why.clone()), why)
            } else {
                (Reading::Known(Vec::new()), format!("`{}`, held,", k.name))
            };
            Way {
                ends: (k.ends.0.clone(), k.ends.1.clone()),
                reading,
                causes: vec![why],
                takes_each: 0,
                ropes: Vec::new(),
            }
        }));
    }
    let found = found_in(read, (a, b));
    // the means the reduction keeps as causes, in the order written
    let by: Vec<String> = engaged
        .iter()
        .map(|m| format!("`{}`", m.name))
        .filter(|n| {
            found
                .as_ref()
                .is_ok_and(|f| f.causes.iter().any(|x| x.contains(&format!("{n},"))))
        })
        .collect();
    Some(match found {
        Err(_) if open => Required::NotYetTestable(free_why.join("; ")),
        Err(why) => Required::NotYetTestable(why),
        Ok(f) if f.nothing => Required::NotMet(format!(
            "nothing engaged joins `{a}` to `{b}` in this state: 6 free"
        )),
        Ok(f) if f.space.is_empty() => Required::Met(format!(
            "nothing between them is free to move in this state, by {}",
            and(&by)
        )),
        Ok(f) => {
            let against = Against {
                part: &spoken(b),
                words: &[],
                axis: None,
            };
            let said = against.described(&f.space);
            let left = said.strip_prefix("leaves ").unwrap_or(&said);
            let verb = if by.len() == 1 { "leaves" } else { "leave" };
            Required::NotMet(format!(
                "`{a}` is free to move against `{b}` in this state: {} {verb} {left}",
                and(&by)
            ))
        }
    })
}

/// Each part a joint brings that the derivation finds free to move in
/// `state` and no value of its freedoms sets there, with why: what realise
/// reads in a brief that states a joint (cad-core-101 S7).
pub(super) fn free_parts(c: &Concept, state: &str) -> Vec<(String, String)> {
    let st = (!state.is_empty()).then_some(state);
    let mut out = Vec::new();
    for j in &c.joints {
        let Some(k) = c.connections.iter().find(|k| k.name == j.name) else {
            continue;
        };
        let set = j
            .required
            .iter()
            .any(|r| matches!(r.figure, Some(Some(_))) && holds_in(r.when.as_deref(), state));
        if set || k.holding == Holding::SetAside {
            continue;
        }
        let engaged: Vec<&Connection> = ways(c, k)
            .into_iter()
            .filter(|m| !m.released_in(st) && m.holds_in(st))
            .collect();
        let (x, y) = (k.ends.0.as_str(), k.ends.1.as_str());
        let Ok(f) = found_by(c, &engaged, (x, y), &words_of(j)) else {
            continue;
        };
        let free: Vec<String> = j
            .freedoms
            .iter()
            .filter(|fr| leaves_freedom(&f.space, fr))
            .map(|fr| format!("`{}`", fr.name()))
            .collect();
        if free.is_empty() && !f.nothing {
            continue;
        }
        let why = if f.nothing {
            format!("free to move in this state: nothing engaged holds it to `{y}`")
        } else {
            format!(
                "free to move in this state: `{}` leaves {} free",
                j.name,
                and(&free)
            )
        };
        out.push((x.to_owned(), why));
    }
    out
}

/// Each freedom found that no stated intent covers (cad-core-101 S8; the
/// owner, 2026-12-16 20:11, answer 3): in a brief that states a joint, two
/// parts a click joins directly, neither the pair of a joint nor any of the
/// joints' means, that what is engaged between them leaves free to move in
/// a state; one line to a pair, with its states. It is an open question,
/// and the design does not stand fixed. A brief that states no joint has
/// none (099, answer 6, S8: the owner's before and after first).
pub(super) fn uncovered(c: &Concept) -> Vec<String> {
    if c.joints.is_empty() {
        return Vec::new();
    }
    let joined: Vec<(&str, &str)> = c
        .joints
        .iter()
        .filter_map(|j| c.connections.iter().find(|k| k.name == j.name))
        .map(|k| (k.ends.0.as_str(), k.ends.1.as_str()))
        .collect();
    let means: Vec<&str> = c
        .joints
        .iter()
        .filter_map(|j| c.connections.iter().find(|k| k.name == j.name))
        .flat_map(|k| ways(c, k))
        .map(|m| m.name.as_str())
        .collect();
    let states: Vec<String> = {
        let named: Vec<String> = c.states().into_iter().map(|(s, _)| s).collect();
        if named.is_empty() {
            vec![String::new()]
        } else {
            named
        }
    };
    // each pair, its first finding, and the states it holds in
    let mut found: Vec<((String, String), String, Vec<String>)> = Vec::new();
    for k in c
        .connections
        .iter()
        .filter(|k| k.sides.is_some() && k.holding != Holding::SetAside)
    {
        let (p, q) = (k.ends.0.as_str(), k.ends.1.as_str());
        let covered = |a: &str, b: &str| {
            joined
                .iter()
                .any(|(x, y)| (*x == a && *y == b) || (*x == b && *y == a))
        };
        if p == q || covered(p, q) || means.contains(&k.name.as_str()) {
            continue;
        }
        if found
            .iter()
            .any(|((x, y), ..)| (x == p && y == q) || (x == q && y == p))
        {
            continue;
        }
        for state in &states {
            let st = (!state.is_empty()).then_some(state.as_str());
            let direct: Vec<&Connection> = c
                .connections
                .iter()
                .filter(|m| m.sides.is_some() && m.holding != Holding::SetAside)
                .filter(|m| (m.ends.0 == p && m.ends.1 == q) || (m.ends.0 == q && m.ends.1 == p))
                .filter(|m| !m.released_in(st) && m.holds_in(st))
                .collect();
            if direct.is_empty() {
                continue;
            }
            let Ok(f) = found_by(c, &direct, (p, q), &[]) else {
                continue;
            };
            if f.space.is_empty() || f.nothing {
                continue;
            }
            let when = if state.is_empty() {
                "every state".to_owned()
            } else {
                format!("when {state}")
            };
            match found.iter_mut().find(|((x, y), ..)| x == p && y == q) {
                Some((.., whens)) => whens.push(when),
                None => {
                    let by: Vec<String> = direct.iter().map(|m| format!("`{}`", m.name)).collect();
                    let against = Against {
                        part: &spoken(q),
                        words: &[],
                        axis: None,
                    };
                    let said = against.described(&f.space);
                    let left = said.strip_prefix("leaves ").unwrap_or(&said).to_owned();
                    let verb = if by.len() == 1 { "leaves" } else { "leave" };
                    found.push((
                        (p.to_owned(), q.to_owned()),
                        format!("{} {verb} {left}", and(&by)),
                        vec![when],
                    ));
                }
            }
        }
    }
    found
        .into_iter()
        .map(|((p, q), what, whens)| {
            format!(
                "`{p}` is free against `{q}` {}: {what}; no joint states it: say what it is meant to do (`connect … :freedoms`)",
                and(&whens)
            )
        })
        .collect()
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
pub(super) fn direction(of: usize, tilt: Option<(f64, usize)>) -> [f64; 3] {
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
/// 3); a click joint is its own. A means that says the joints it serves
/// (`:serves`, cad-core-109) is a means of those only: of this joint where
/// it names it and lies on such a way, else not; one naming it that lies on
/// no way is reported (`contradicted`), not counted.
fn ways<'a>(c: &'a Concept, k: &Connection) -> Vec<&'a Connection> {
    ways_between(c, k.ends.0.as_str(), k.ends.1.as_str())
        .into_iter()
        .filter(|m| stated(c, m).is_none_or(|js| js.contains(&k.name.as_str())))
        .collect()
}

/// The joints a connection is found to serve by its ends, where it says
/// none (`--trail`, cad-core-109): each joint, not itself, whose means it
/// is.
pub(super) fn served(c: &Concept, m: &Connection) -> Vec<String> {
    c.joints
        .iter()
        .filter_map(|j| c.connections.iter().find(|k| k.name == j.name))
        .filter(|k| k.name != m.name && k.holding != Holding::SetAside)
        .filter(|k| ways(c, k).iter().any(|w| w.name == m.name))
        .map(|k| k.name.clone())
        .collect()
}

/// The joints a means says it serves (`:serves`, cad-core-109): on the line
/// that makes it, and on the `define` of either side of a click, together;
/// `None` where nothing says.
fn stated<'a>(c: &'a Concept, m: &Connection) -> Option<Vec<&'a str>> {
    let mut paths: Vec<&str> = vec![m.name.as_str()];
    if let Some((a, b)) = &m.sides {
        paths.push(a);
        paths.push(b);
    }
    let mut out: Vec<&str> = Vec::new();
    let mut said = false;
    for (path, joints) in &c.serves {
        if paths.contains(&path.as_str()) {
            said = true;
            for j in joints {
                if !out.contains(&j.as_str()) {
                    out.push(j);
                }
            }
        }
    }
    said.then_some(out)
}

/// The means that say they serve the joint and lie on no way between its
/// two parts: each reported in the movement section, not counted
/// (cad-core-109; rulings on cad-core-102 and its R2).
fn contradicted(c: &Concept, k: &Connection) -> Vec<String> {
    let found = ways_between(c, k.ends.0.as_str(), k.ends.1.as_str());
    c.connections
        .iter()
        .filter(|m| m.name != k.name && m.holding != Holding::SetAside)
        .filter(|m| stated(c, m).is_some_and(|js| js.contains(&k.name.as_str())))
        .filter(|m| !found.iter().any(|f| f.name == m.name))
        .map(|m| {
            format!(
                "    {:10}  `{}` says it serves `{}`, and lies on no way from `{}` to `{}`: not counted",
                "serves", m.name, k.name, k.ends.0, k.ends.1
            )
        })
        .collect()
}

/// The connections on a way from `x` to `y` passing no part twice: every
/// connection not set aside but a plain joint, which is intent.
fn ways_between<'a>(c: &'a Concept, x: &str, y: &str) -> Vec<&'a Connection> {
    on_ways(c, x, y, false)
}

/// The connections not set aside on a way from `x` to `y` passing no part
/// twice; a plain joint among them only where `joints` is asked.
fn on_ways<'a>(c: &'a Concept, x: &str, y: &str, joints: bool) -> Vec<&'a Connection> {
    let candidates: Vec<&Connection> = c
        .connections
        .iter()
        .filter(|m| m.holding != Holding::SetAside)
        .filter(|m| joints || !(m.freedoms.is_some() && m.sides.is_none()))
        .collect();
    let mut on: Vec<bool> = vec![false; candidates.len()];
    let mut path: Vec<usize> = Vec::new();
    let mut seen: Vec<&str> = vec![x];
    walk(&candidates, x, y, &mut seen, &mut path, &mut on);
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

/// A way between two parts in the reduction: its reading and its causes;
/// how many movements its means take, each counted alone, where they lie
/// side by side between its two ends (098, answer 5: held more than once);
/// and the ropes read in tension on it, by name.
#[derive(Clone, Debug)]
struct Way {
    ends: (String, String),
    reading: Reading,
    causes: Vec<String>,
    takes_each: usize,
    ropes: Vec<String>,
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
pub(super) fn interface_axis(x: &super::Spec) -> Option<[f64; 3]> {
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
        takes_each: 0,
        ropes: Vec::new(),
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
    let said = axis_said(b, &host).or_else(|| axis_said(a, &spoken(&k.ends.0)));
    if let Some(said) = &said {
        let _ = write!(head, ", {said}");
    }
    if matches!(mating, Mating::Clamps | Mating::Dogs | Mating::RopeOnCleat) {
        head.push_str(", engaged");
    }
    // a rope is read in tension, by rank as any pairing, and said so: it
    // pulls, it does not push (cad-core-101 S5b)
    let rope = !row.counted();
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
    let name = |i: usize| {
        EXTENTS
            .iter()
            .find(|(_, x)| *x == i)
            .map_or("", |(e, _)| *e)
            .to_owned()
    };
    // the click's axis, as its line says it or as the face it sits on does
    let axis_words = match (&said, b.axis.as_deref().or(a.axis.as_deref())) {
        (Some(_), _) => Some((d, String::new(), true)),
        (None, _) => b.on.or(a.on).map(|f| (d, name(f.axis()), false)),
    };
    let against = Against {
        part: &host,
        words,
        axis: axis_words,
    };
    let mut cause = format!("{head}: {}", against.described(&space));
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
    if rope {
        cause.push_str(" (a rope, read in tension: it pulls, it does not push)");
    }
    Way {
        ends,
        takes_each: 6_usize.saturating_sub(space.len()),
        reading: Reading::Known(space),
        causes: vec![cause],
        ropes: if rope {
            vec![k.name.clone()]
        } else {
            Vec::new()
        },
    }
}

/// What a span is said against: the part's extents and the directions a
/// joint's freedoms say, in the words of `part`; and the click's axis, where
/// it has one, said on its line (then "it") or read from the face it sits
/// on (then named once, by the extent). A direction is named once on a line
/// (cad-core-101: "do not repeat 'the shaft's length'").
struct Against<'a> {
    part: &'a str,
    words: &'a [(String, [f64; 3])],
    axis: Option<([f64; 3], String, bool)>,
}

/// What a candidate movement is said against.
#[derive(Clone, PartialEq)]
enum Target {
    Axis,
    Named(String),
}

impl Against<'_> {
    /// The movements a span leaves, or what it takes where it leaves most.
    fn described(&self, space: &[Twist]) -> String {
        match space.len() {
            0 => "takes all six".to_owned(),
            6 => "leaves all six".to_owned(),
            4 | 5 => format!("leaves all but {}", self.named(&complement(space))),
            _ => format!("leaves {}", self.named(space)),
        }
    }

    /// The movements of a span by name, as many as span it: about and along
    /// the click's axis and across it, then the part's extents and the
    /// freedoms' directions; each direction once, its movements together
    /// (`the turn about and the slide along it`).
    fn named(&self, space: &[Twist]) -> String {
        let mut candidates: Vec<(&str, Target, Vec<Twist>)> = Vec::new();
        if let Some((d, _, _)) = &self.axis {
            let (u, w) = across(*d);
            let o = [0.0; 3];
            candidates.push(("the turn about", Target::Axis, vec![turn(*d, o)]));
            candidates.push(("the slide along", Target::Axis, vec![slide(*d)]));
            candidates.push(("the slides across", Target::Axis, vec![slide(u), slide(w)]));
            candidates.push((
                "the turns across",
                Target::Axis,
                vec![turn(u, o), turn(w, o)],
            ));
        }
        for (name, d) in self
            .words
            .iter()
            .cloned()
            .chain(EXTENTS.iter().map(|(e, i)| ((*e).to_owned(), axis(*i))))
        {
            candidates.push((
                "the turn about",
                Target::Named(name.clone()),
                vec![turn(d, [0.0; 3])],
            ));
            candidates.push(("the slide along", Target::Named(name), vec![slide(d)]));
        }
        let mut chosen: Vec<Twist> = Vec::new();
        let mut said: Vec<(&str, Target)> = Vec::new();
        for (what, target, ts) in candidates {
            if chosen.len() >= space.len() {
                break;
            }
            let with = basis(chosen.iter().copied().chain(ts.iter().copied()));
            if ts.iter().all(|t| contains(space, t))
                && with.len() == chosen.len().saturating_add(ts.len())
            {
                chosen = with;
                said.push((what, target));
            }
        }
        // each direction once: its movements together, the part named once
        let mut groups: Vec<(Vec<&str>, Target)> = Vec::new();
        for (what, target) in said {
            match groups.last_mut() {
                Some((whats, t)) if *t == target => whats.push(what),
                _ => groups.push((vec![what], target)),
            }
        }
        let mut part_named = false;
        let mut axis_named = self.axis.as_ref().is_some_and(|(_, _, on_line)| *on_line);
        let mut out: Vec<String> = groups
            .into_iter()
            .map(|(whats, target)| {
                let movements = and(&whats.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>());
                let to = match target {
                    Target::Axis if axis_named => "it".to_owned(),
                    Target::Axis => {
                        axis_named = true;
                        part_named = true;
                        let name = self.axis.as_ref().map_or("", |(_, n, _)| n.as_str());
                        format!("the {}'s {name}", self.part)
                    }
                    Target::Named(n) if part_named => format!("its {n}"),
                    Target::Named(n) => {
                        part_named = true;
                        format!("the {}'s {n}", self.part)
                    }
                };
                format!("{movements} {to}")
            })
            .collect();
        if let Some(more) = space.len().checked_sub(chosen.len()).filter(|m| *m > 0) {
            out.push(format!("{more} more"));
        }
        if out.is_empty() {
            return "nothing".to_owned();
        }
        and(&out)
    }
}

/// Items said as a list: `a`, `a and b`, `a, b and c`.
fn and(items: &[String]) -> String {
    match items {
        [] => String::new(),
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
    let takes_each = a.takes_each.saturating_add(b.takes_each);
    let mut ropes = a.ropes.clone();
    ropes.extend(b.ropes.clone());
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
        takes_each,
        ropes,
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
    // a way in series is one means where it lies beside others
    let takes_each = match &reading {
        Reading::Known(s) => 6_usize.saturating_sub(s.len()),
        Reading::Unknown(_) => 0,
    };
    let ropes: Vec<String> = first.ropes.iter().chain(&second.ropes).cloned().collect();
    let mut through = format!("through `{}`: ", spoken(node).replace(' ', "-"));
    let all: Vec<String> = first.causes.into_iter().chain(second.causes).collect();
    through.push_str(&all.join("; "));
    Way {
        ends,
        reading,
        causes: vec![through],
        takes_each,
        ropes,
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
    Driven,
}

impl Meant {
    fn of(j: &Joint, f: &Freedom, state: &str) -> Meant {
        if f.driven {
            Meant::Driven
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
            Meant::Driven => "driven",
        }
    }
}

/// A freedom's direction in the frame of the part the joint goes to, where
/// it has one leg; one of several legs has no single direction.
fn freedom_twists(f: &Freedom) -> Option<(bool, [f64; 3])> {
    f.single().map(|(turn, a)| (turn, direction(a, f.tilt)))
}

/// Whether a span leaves a freedom: a turn about its direction, about any
/// line; a slide along it; a movement of several legs, any movement at all
/// (where it ends is said, not its route: cad-core-101).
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
            let (_, from) = f.single()?;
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

/// How a freedom goes, each leg its direction and distance.
fn freedom_said(f: &Freedom, part: &str) -> String {
    let mut out = format!("a freedom {}", f.said(part, false));
    if f.driven {
        out.push_str(", driven");
    }
    out
}

/// What the means engaged leave between a joint's two parts: the causes,
/// the movements left, how many they take more than once, and the ropes
/// read in tension; or why it cannot be told.
struct Found {
    causes: Vec<String>,
    space: Vec<Twist>,
    over: usize,
    ropes: Vec<String>,
    /// Nothing is engaged between them.
    nothing: bool,
}

/// What `engaged` leave between `x` and `y`.
fn found_by(
    c: &Concept,
    engaged: &[&Connection],
    (x, y): (&str, &str),
    words: &[(String, [f64; 3])],
) -> Result<Found, String> {
    found_in(engaged.iter().map(|m| read(c, m, words)).collect(), (x, y))
}

/// What the ways read leave between `x` and `y`.
fn found_in(read: Vec<Way>, (x, y): (&str, &str)) -> Result<Found, String> {
    match reduce(read, x, y) {
        Ok(w) => match w.reading {
            Reading::Known(space) => {
                let over = w
                    .takes_each
                    .saturating_sub(6_usize.saturating_sub(space.len()));
                Ok(Found {
                    causes: w.causes,
                    space,
                    over,
                    ropes: w.ropes,
                    nothing: false,
                })
            }
            Reading::Unknown(why) => Err(why),
        },
        // nothing engaged: all six free
        Err(None) => Ok(Found {
            causes: Vec::new(),
            space: (0..6).map(unit).collect(),
            over: 0,
            ropes: Vec::new(),
            nothing: true,
        }),
        Err(Some(why)) => Err(why),
    }
}

/// Whether two readings differ: one told and the other not, or two spans
/// that are not the same.
fn differ(a: &Result<Found, String>, b: &Result<Found, String>) -> bool {
    match (a, b) {
        (Ok(p), Ok(q)) => {
            p.space.len() != q.space.len() || !p.space.iter().all(|t| contains(&q.space, t))
        }
        (Err(_), Err(_)) => false,
        (Ok(_), Err(_)) | (Err(_), Ok(_)) => true,
    }
}

/// The verdict on one joint in one state, from its means.
fn judged(
    c: &Concept,
    a: &Arrangement,
    (j, k): (&Joint, &Connection),
    ways: &[&Connection],
    state: &str,
) -> String {
    let st = (!state.is_empty()).then_some(state);
    let words = words_of(j);
    let (x, y) = (k.ends.0.as_str(), k.ends.1.as_str());
    let engaged: Vec<&Connection> = ways
        .iter()
        .copied()
        .filter(|m| !m.released_in(st) && m.holds_in(st))
        .collect();
    let part = spoken(y);
    let meant: Vec<(&Freedom, Meant)> = j
        .freedoms
        .iter()
        .map(|f| (f, Meant::of(j, f, state)))
        .collect();
    let free_here = meant.iter().any(|(_, m)| *m == Meant::Free);
    let found = found_by(c, &engaged, (x, y), &words);
    // let go here: only those whose engaging would change what is found
    // (rulings on cad-core-100, open question 4)
    let released: Vec<String> = ways
        .iter()
        .copied()
        .filter(|m| m.released_in(st))
        .filter(|m| {
            let mut with = engaged.clone();
            with.push(m);
            differ(&found, &found_by(c, &with, (x, y), &words))
        })
        .map(|m| format!("`{}`", m.name))
        .collect();
    let mut lines: Vec<String> = Vec::new();
    let mut verdict = "met";
    let mut found_free: Vec<&str> = Vec::new();
    match &found {
        Ok(f) => {
            for (i, (fr, m)) in meant.iter().enumerate() {
                let free = leaves_freedom(&f.space, fr);
                // held where it is meant held; else taken (099, answer 4)
                let is = match (free, m) {
                    (true, _) => "free",
                    (false, Meant::Held) => "held",
                    (false, Meant::Free | Meant::Driven) => "taken",
                };
                if free {
                    found_free.push(fr.name());
                }
                let ok = free == (*m == Meant::Free);
                let mut line = format!(
                    "    {:10}  {}; found {is}",
                    fr.name(),
                    freedom_said(fr, &part)
                );
                if !ok {
                    verdict = "not met";
                    let _ = write!(line, ": not met, it is meant to be {}", m.said());
                }
                lines.push(line);
                // the causes, once, under the first freedom
                if i == 0 {
                    for (n, cause) in f.causes.iter().enumerate() {
                        let lead = if n == 0 { "because" } else { "and" };
                        lines.push(format!("                {lead} {cause}"));
                    }
                }
            }
            let extra = f.space.len().saturating_sub(found_free.len());
            if extra > 0 {
                verdict = "not met";
                if f.nothing {
                    let intended = j.freedoms.iter().filter(|fr| !fr.driven).count();
                    lines.push(format!(
                        "    {:10}  6 free: the {} is not attached to the {part}: not met, 6 found, {intended} intended",
                        "found",
                        spoken(x),
                    ));
                } else {
                    let against = Against {
                        part: &part,
                        words: &words,
                        axis: None,
                    };
                    lines.push(format!(
                        "    {:10}  {extra} more free, not intended: {}: not met",
                        "found",
                        against.described(&f.space)
                    ));
                }
            }
        }
        Err(why) => {
            verdict = "not yet testable";
            for (fr, _) in &meant {
                lines.push(format!(
                    "    {:10}  {}; not yet testable: {why}",
                    fr.name(),
                    freedom_said(fr, &part)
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
        let Some((fr, _)) = meant.iter().find(|(f, _)| f.path == r.subject) else {
            continue;
        };
        let (is, why) = match &found {
            Err(why) => ("not yet testable", why.clone()),
            Ok(_) => {
                let free = found_free.contains(&fr.name());
                if r.driven {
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
                    within(j, fr, r.figure.flatten())
                }
            }
        };
        if is == "not met" {
            verdict = "not met";
        }
        lines.push(format!("    {is:10}  {}: {why}", r.text));
    }
    // the stops, from the means where they give them (cad-core-101 S5b)
    for (fr, _) in &meant {
        if let Some((is, line)) = stops(c, a, j, fr, &engaged, (x, y)) {
            if is == "not met" {
                verdict = "not met";
            }
            lines.push(format!("    {:10}  {line}", "stops"));
        }
    }
    // a rope's reach, one way: at most its length (cad-core-101 S5b)
    for (is, line) in reach(c, a, ways) {
        if is == "not met" {
            verdict = "not met";
        }
        lines.push(format!("    {:10}  {line}", "reach"));
    }
    if let Ok(f) = &found {
        let holds = meant.iter().any(|(fr, _)| !found_free.contains(&fr.name()));
        if !f.ropes.is_empty() && holds {
            let ropes: Vec<String> = f.ropes.iter().map(|r| format!("`{r}`")).collect();
            lines.push(format!(
                "    {:10}  held one way by {}: a rope holds only while it is in tension",
                "note",
                and(&ropes)
            ));
        }
        // only where a freedom is held (ruling 3 on cad-core-106)
        if f.over > 0 && holds {
            lines.push(format!(
                "    {:10}  held more than once: {} more than needed",
                "note", f.over
            ));
        }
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

/// A freedom's stops, from where it rests: its distance's two ends, or its
/// limits; `None` where it has none, goes all round, or has several legs.
fn stops_of(j: &Joint, f: &Freedom) -> Option<(Option<f64>, Option<f64>)> {
    let [leg] = f.legs.as_slice() else {
        return None;
    };
    if f.all_round {
        return None;
    }
    if let Some(d) = leg.distance {
        let d = d?;
        return Some((Some(d.min(0.0)), Some(d.max(0.0))));
    }
    let bound = |b: Bound| {
        j.limits
            .iter()
            .filter(|l| l.subject == f.path)
            .find_map(|l| l.bound.filter(|(x, _)| *x == b).and_then(|(_, v)| v))
    };
    let (lo, hi) = (bound(Bound::AtLeast), bound(Bound::AtMost));
    (lo.is_some() || hi.is_some()).then_some((lo, hi))
}

/// Where the means stop a freedom (cad-core-101 S5b): a slideway's two
/// ends, judged from where the slider rests, its own end at the track's
/// start: nought to the travel, the track's length less the slider's along
/// it (rulings on cad-core-106; cad-core-107); else nothing in the means
/// says what stops it.
fn stops(
    c: &Concept,
    a: &Arrangement,
    j: &Joint,
    f: &Freedom,
    engaged: &[&Connection],
    (x, y): (&str, &str),
) -> Option<(&'static str, String)> {
    let (lo, hi) = stops_of(j, f)?;
    let (turn, _) = f.single()?;
    let unit = if turn { "deg" } else { "mm" };
    let fig = |v: Option<f64>| v.map_or_else(|| "none".to_owned(), |v| format!("{v} {unit}"));
    let said = format!("{} and {}", fig(lo), fig(hi));
    let click = engaged.iter().find_map(|m| {
        let (sa, sb) = m.sides.as_ref()?;
        let between = (m.ends.0 == x && m.ends.1 == y) || (m.ends.0 == y && m.ends.1 == x);
        let slideway = |p: &str| spec(c, p).and_then(|s| s.offers) == Some("slideway");
        (between && !turn && slideway(sa) && slideway(sb)).then_some((m, sb))
    });
    let Some((m, sb)) = click else {
        return Some((
            "not yet testable",
            format!("{said}: nothing in the means says what stops it: not yet testable"),
        ));
    };
    let Some((slider, long, short, against)) = a.track(&m.name) else {
        return Some((
            "not yet testable",
            format!(
                "{said}: where `{sb}` and what slides in it stand is not placed here: not yet testable"
            ),
        ));
    };
    let travel = long - short;
    let ends = format!("the ends of `{sb}`, {long} mm long, less the {short} mm of `{slider}`");
    let (Some(lo), Some(hi)) = (lo, hi) else {
        return Some((
            "not yet testable",
            format!(
                "{said}: `{sb}` runs {travel} mm from where `{slider}` rests; the intent's other end is not said: not yet testable"
            ),
        ));
    };
    // in the freedom's sense, from where the slider rests: written against
    // the track, it rests at the far end and its values run down from nought
    // (rulings on cad-core-107, 1)
    let (sense, lo, hi) = if against {
        (-1.0, -hi, -lo)
    } else {
        (1.0, lo, hi)
    };
    let far = sense * travel;
    Some(if lo < -NEAR {
        (
            "not met",
            format!(
                "{said}: {ends}, stop it at 0 mm, where it rests at the track's start: not met"
            ),
        )
    } else if hi > travel + NEAR {
        (
            "not met",
            format!("{said}: {ends}, stop it at {far} mm of travel: not met"),
        )
    } else if lo <= NEAR && (hi - travel).abs() <= NEAR {
        ("met", format!("{said}: {ends}: met"))
    } else {
        (
            "not yet testable",
            format!(
                "{said}: `{sb}` runs {far} mm from where `{slider}` rests; nothing in the means stops it at {}: not yet testable",
                if lo > NEAR {
                    fig(Some(sense * lo))
                } else {
                    fig(Some(sense * hi))
                }
            ),
        )
    })
}

/// Each rope among a joint's means, read for its reach (cad-core-101 S5b; 098,
/// answer 5): a part with a side that offers a rope or a rope's end; its
/// sides in the order defined, each where the side it is made to stands
/// here; the run between them against the rope's length, its envelope's;
/// one way: a rope reaches at most its length.
fn reach(c: &Concept, a: &Arrangement, ways: &[&Connection]) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let mut ropes: Vec<&str> = Vec::new();
    for m in ways {
        let Some((sa, _)) = &m.sides else {
            continue;
        };
        let rope = matches!(
            spec(c, sa).and_then(|s| s.offers),
            Some("rope" | "rope-end")
        );
        let part = super::parent_of(sa);
        if rope && !ropes.contains(&part) {
            ropes.push(part);
        }
    }
    for rope in ropes {
        let Some(length) = c
            .nodes
            .iter()
            .find(|n| n.path == rope)
            .and_then(|n| n.envelope)
            .and_then(|e| e.first().copied().flatten())
        else {
            continue;
        };
        // its sides in the order defined, each to the side it is made to
        let ends: Vec<&str> = c
            .nodes
            .iter()
            .filter(|n| super::parent_of(&n.path) == rope && n.interface.is_some())
            .filter_map(|n| {
                ways.iter()
                    .find_map(|m| m.sides.as_ref().filter(|(sa, _)| *sa == n.path))
                    .map(|(_, sb)| sb.as_str())
            })
            .collect();
        if ends.len() < 2 {
            continue;
        }
        let named: Vec<String> = ends.iter().map(|e| format!("`{e}`")).collect();
        let over = match named.as_slice() {
            [first, middle @ .., last] if !middle.is_empty() => {
                format!("from {first} over {} to {last}", middle.join(", "))
            }
            [first, .., last] => format!("from {first} to {last}"),
            _ => String::new(),
        };
        let at: Vec<Option<[f64; 3]>> = ends.iter().map(|e| a.site(e)).collect();
        if let Some(i) = at.iter().position(Option::is_none) {
            out.push((
                "not yet testable",
                format!(
                    "`{rope}`, {length} mm, {over}: `{}` is not placed: not yet testable",
                    ends.get(i).copied().unwrap_or_default()
                ),
            ));
            continue;
        }
        let points: Vec<[f64; 3]> = at.into_iter().flatten().collect();
        let run: f64 = points
            .windows(2)
            .map(|w| match w {
                [[p, q, r], [u, v, z]] => {
                    ((u - p).powi(2) + (v - q).powi(2) + (z - r).powi(2)).sqrt()
                }
                _ => 0.0,
            })
            .sum();
        let run = run.round();
        out.push(if run <= length + NEAR {
            (
                "met",
                format!("`{rope}`, {length} mm, runs {run} mm {over}: met"),
            )
        } else {
            (
                "not met",
                format!(
                    "`{rope}`, {length} mm, runs {run} mm {over}: not met, {} mm short",
                    run - length
                ),
            )
        })
    }
    out
}

/// Where a freedom is set, against its stops (`require … :at`): within
/// them, or past one; met where no limit says otherwise.
fn within(j: &Joint, f: &Freedom, at: Option<f64>) -> (&'static str, String) {
    let Some(at) = at else {
        return ("not yet testable", "where it stands is `?`".to_owned());
    };
    // its limits, or its distance's two ends (cad-core-101)
    let mut stops: Vec<(Bound, f64)> = j
        .limits
        .iter()
        .filter(|l| l.subject == f.path)
        .filter_map(|l| l.bound.and_then(|(b, v)| v.map(|v| (b, v))))
        .collect();
    if let Some((lo, hi)) = stops_of(j, f).filter(|_| stops.is_empty()) {
        stops.extend(lo.map(|v| (Bound::AtLeast, v)));
        stops.extend(hi.map(|v| (Bound::AtMost, v)));
    }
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
    let left = j.freedoms.iter().filter(|f| !f.driven).count();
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

/// Why a joint with no means is not yet testable.
fn no_means_why(j: &Joint, k: &Connection) -> String {
    if k.lands() {
        format!(
            "no means said: `{}` places the {} and says no interface",
            j.name,
            spoken(&k.ends.0)
        )
    } else {
        "nothing joins them: no means said".to_owned()
    }
}

/// Whether a joint with no means reads free in `state`: a freedom neither
/// driven nor held there, or none said.
fn free_in(j: &Joint, state: &str) -> bool {
    j.freedoms.is_empty()
        || j.freedoms
            .iter()
            .any(|f| !f.driven && !held_in(j, f, state))
}

/// A joint with nothing between its parts but itself: its movement not yet
/// testable, no means said (the ruler's ruling on cad-core-098).
fn no_means(j: &Joint, k: &Connection, state: &str) -> String {
    let part = spoken(&k.ends.1);
    let why = no_means_why(j, k);
    let mut out = format!(
        "{}, {} here: not yet testable\n",
        header(j, k),
        if free_in(j, state) { "free" } else { "held" }
    );
    for f in &j.freedoms {
        let _ = writeln!(
            out,
            "    {:10}  {}; not yet testable: {why}",
            f.name(),
            freedom_said(f, &part)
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

    /// What realise reads in a brief that states a joint (cad-core-101
    /// S7): a part free by the derivation and set by no value, not one the
    /// means hold or a value places.
    #[test]
    fn realise_reads_the_derivation() {
        let brief = include_str!("../../tests/movement/f6_dog_clutch.cad");
        let lex = crate::api::lexicon::Lexicon::base().expect("lexicon");
        let report = crate::api::check::check(brief, &lex);
        let c = report.concept().expect("a concept");
        let neutral = free_parts(c, "neutral");
        assert!(
            neutral.iter().any(|(p, why)| p == "box.first-gear"
                && why == "free to move in this state: `box.first-on-shaft` leaves `turn` free"),
            "{neutral:?}"
        );
        // the clutch's travel is set in every state: placed, not free
        assert!(
            !neutral.iter().any(|(p, _)| p == "box.clutch"),
            "{neutral:?}"
        );
        // in first the first gear is held through the dogs
        let first = free_parts(c, "first");
        assert!(
            !first.iter().any(|(p, _)| p == "box.first-gear"),
            "{first:?}"
        );
    }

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
