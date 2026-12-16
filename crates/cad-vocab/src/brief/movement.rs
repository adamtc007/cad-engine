//! How a joint moves (row T9.6, cad-core-100; the designs of receipts
//! cad-core-098 and cad-core-099, the owner's answers of 2026-12-16 20:11
//! and 20:23): intent first, then the means, then the verdict. The intent is
//! the joint, a connection that says `:freedoms`, its freedoms, their limits
//! and what is required of them; the means are the other connections that
//! lie on a way from one of its parts to the other, found by their ends;
//! the verdict, in each state, is what the means engaged there leave free,
//! each line with its cause.
//!
//! One function is the seam: `movement`, the section of the report for one
//! arrangement.

use super::boxes::Arrangement;
use super::{Concept, Connection, Freedom, Holding, Joint, spoken};
use std::fmt::Write as _;

/// The movement of each joint in the state of one arrangement, as the
/// report prints it after that arrangement's boxes; empty where the brief
/// states no joint (a brief written before this row reads as it did).
pub(super) fn movement(c: &Concept, a: &Arrangement) -> String {
    if c.joints.is_empty() {
        return String::new();
    }
    let state = a.state();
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
        if means(c, k).is_empty() {
            out.push_str(&no_means(j, k, state));
        }
    }
    out
}

/// The connections that could be the joint's means: every other connection,
/// not set aside, that lies on a way from one of its parts to the other,
/// directly or through other parts; a plain joint is intent and is no one's
/// means (099, answer 3).
fn means<'a>(c: &'a Concept, k: &Connection) -> Vec<&'a Connection> {
    let (x, y) = (&k.ends.0, &k.ends.1);
    let candidates: Vec<&Connection> = c
        .connections
        .iter()
        .filter(|m| m.holding != Holding::SetAside)
        .filter(|m| !(m.freedoms.is_some() && m.sides.is_none()))
        .collect();
    let from_x = reach(x, &candidates);
    if !from_x.contains(&y.as_str()) {
        return Vec::new();
    }
    let from_y = reach(y, &candidates);
    candidates
        .into_iter()
        .filter(|m| from_x.contains(&m.ends.0.as_str()) && from_y.contains(&m.ends.1.as_str()))
        .collect()
}

/// The parts reachable from `from` through the connections `through`.
fn reach<'a>(from: &'a str, through: &[&'a Connection]) -> Vec<&'a str> {
    let mut seen: Vec<&str> = vec![from];
    let mut grew = true;
    while grew {
        grew = false;
        for m in through {
            let (a, b) = (m.ends.0.as_str(), m.ends.1.as_str());
            for (p, q) in [(a, b), (b, a)] {
                if seen.contains(&p) && !seen.contains(&q) {
                    seen.push(q);
                    grew = true;
                }
            }
        }
    }
    seen
}

/// A joint's two parts as its header says them, the part it comes from to
/// the part it goes to.
fn header(j: &Joint, k: &Connection) -> String {
    format!(
        "  {}, {} to {}: {}",
        j.name,
        spoken(&k.ends.0).replace(' ', "-"),
        spoken(&k.ends.1).replace(' ', "-"),
        leaves(j)
    )
}

/// How many it leaves, as its header says it.
fn leaves(j: &Joint) -> String {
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
        let carried = if f.carried { ", carried" } else { "" };
        let _ = writeln!(
            out,
            "    {:10}  a freedom {}{carried}; not yet testable: {why}",
            f.name(),
            f.said(&part)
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
