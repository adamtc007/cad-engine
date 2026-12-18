//! A design beside the domain it was made from (T9.3, cad-core-079; receipt
//! cad-core-078, answers 3 and 6, ruled 2026-12-15): the design reads by its
//! own lines alone, and the domain is only ever compared against. A design's
//! node or connection is the domain's where their paths under the root are
//! the same, and by nothing else (Law 10: no nearest match, no rename
//! inferred). The comparison is reported, never refused, and is not a gap:
//! how many of the domain's kinds are here, those left out, the design's
//! own, and where it departs — a path both have where the domain states a
//! value that is not `?` and the design states another, or leaves it out
//! where leaving it out has a default (one off, rigid, the face's centre).
//! A `?` in the domain is the design's to give: any value there is not a
//! departure. What crosses an interface is a name (ruled on cad-core-078,
//! answer 9): a design naming one its domain's interface does not departs.
//! Prose (`:provides`, `:says`, `:chosen`, `:rests-on`) is carried, not read,
//! and is not compared.
//!
//! A domain's limits and requirements hold for every design of its kind
//! (rulings on cad-core-079, open question 2; cad-core-080): they are
//! compared as kinds are, by verb and path under the root (a limit's
//! measure, a requirement's subject), a requirement also by its conditions
//! and its state (cad-core-089: a design's further requirement of the same
//! thing in another state or under another condition is its own), each left
//! out, the design's own, or
//! departing where a statement of the domain at that path has no like in
//! the design's, or one of the design's none in the domain's. A `?` in the
//! domain's bound or gap is the design's to give. Departures are counted by
//! path, not by line (open question 5).
//!
//! A domain changes as a V&S does (receipt cad-core-078, answer 6; rulings
//! on it): a new version beside the old, its version in its file's name.
//! A domain checked against another version of itself, or a design against
//! another version of its domain, is answered with the delta, statement by
//! statement by verb and path under the root: each that reads differently,
//! is gone or is new, the later version by its file's name as it is and the
//! earlier as it was, whichever is asked (cad-core-097), a design's with its statements
//! at that path or "none here". A regrouping reads as gone and new, never
//! re-bound (Law 10).

use super::print::{Asking, listed};
use super::{
    Concept, Connection, Draft, Freedom, Joint, Landing, Mark, Node, Said, Spacing, limit_said,
    parent_of, printed, under,
};
use crate::check::{Report, check};
use crate::lexicon::Lexicon;
use std::fmt;
use std::path::{Path, PathBuf};

/// The report's domain section: the domain by its name and its file as the
/// design names it, and what the comparison found.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Section {
    name: String,
    file: String,
    /// How many kinds the domain has (its nodes under the root and its
    /// connections), and how many of them the design has.
    total: usize,
    here: usize,
    /// The domain's kinds the design has none of, by the design's path.
    left_out: Vec<String>,
    /// The design's kinds the domain has none of, by path.
    own: Vec<String>,
    /// The domain's limits and requirements, by verb and path, how many,
    /// how many the design has, those left out and the design's own, each
    /// by its verb and the design's path (cad-core-080).
    statements: usize,
    statements_here: usize,
    statements_left_out: Vec<String>,
    statements_own: Vec<String>,
    /// Each departure, by the design's path, and both values.
    departs: Vec<(String, String)>,
    /// Each capability's variation the design chose, or its variations
    /// not chosen yet, each compared (cad-core-092): said after the
    /// section's first line.
    chose: Vec<String>,
    /// Each capability the design has none of the domain's variations of,
    /// the domain's named once, as guidance, and not counted (cad-core-092).
    variations: Vec<String>,
    /// A later version of the domain beside it, its path (cad-core-080).
    later: Option<String>,
    /// Each statement of the domain resting on a section the design names
    /// as its own part of the V&S, said (cad-core-080): reported, never
    /// refused.
    on_own: Vec<String>,
}

/// A path under its root (`proa.skins.main-hull` → `skins.main-hull`);
/// `None` for the root itself or a path under another root.
fn under_root<'a>(path: &'a str, root: &str) -> Option<&'a str> {
    path.strip_prefix(root)?.strip_prefix('.')
}

/// A kind of the brief by its path under the root: a node of its tree, one
/// of its connections, or a freedom, a noun under its joint (rulings on
/// cad-core-110, question 1), with the joint's connection.
enum Kind<'a> {
    Node(&'a Node),
    Connection(&'a Connection),
    Freedom(&'a Connection, &'a Freedom),
}

impl Kind<'_> {
    /// The kind's name with its article, as a departure says it.
    fn said(&self) -> String {
        match self {
            Kind::Node(n) => a(n.kind),
            Kind::Connection(_) => "a connection".to_owned(),
            Kind::Freedom(..) => "a freedom".to_owned(),
        }
    }
}

/// Each kind of a concept, in the report's order (the tree, then the
/// connections, each joint's freedoms after it), by its path under the
/// root.
fn kinds(c: &Concept) -> Vec<(&str, Kind<'_>)> {
    let root = c.product.as_str();
    let mut out: Vec<(&str, Kind<'_>)> = c
        .nodes
        .iter()
        .filter_map(|n| under_root(&n.path, root).map(|p| (p, Kind::Node(n))))
        .collect();
    for k in &c.connections {
        let Some(p) = under_root(&k.name, root) else {
            continue;
        };
        out.push((p, Kind::Connection(k)));
        for f in joint_of(c, k).map_or(&[][..], |j| j.freedoms.as_slice()) {
            if let Some(q) = under_root(&f.path, root) {
                out.push((q, Kind::Freedom(k, f)));
            }
        }
    }
    out
}

/// The joint a connection is, where it says `:freedoms`.
fn joint_of<'a>(c: &'a Concept, k: &Connection) -> Option<&'a Joint> {
    k.freedoms.and(c.joints.iter().find(|j| j.name == k.name))
}

/// Whether a connection says the old word: `:allows` on a line of its own,
/// a carrier's, or either side of a click.
fn says_allows(c: &Concept, k: &Connection) -> bool {
    let said = |x: &Said| x.movement.is_some();
    k.every.as_ref().is_some_and(said)
        || k.exceptions.iter().any(|(_, x)| said(x))
        || k.position.as_ref().is_some_and(said)
        || k.carriers.iter().any(|r| {
            r.every.as_ref().is_some_and(said) || r.exceptions.iter().any(|(_, x)| said(x))
        })
        || k.sides.as_ref().is_some_and(|(a, b)| {
            [a, b].into_iter().any(|p| {
                c.nodes.iter().any(|n| {
                    n.path == *p && n.interface.as_ref().is_some_and(|i| i.movement.is_some())
                })
            })
        })
}

/// The form a connection's movement is said in, where it is said: the old
/// word, or a joint's freedoms.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Allows,
    Freedoms,
}

fn form(c: &Concept, k: &Connection) -> Option<Form> {
    if k.freedoms.is_some() {
        Some(Form::Freedoms)
    } else if says_allows(c, k) {
        Some(Form::Allows)
    } else {
        None
    }
}

impl Form {
    fn said(self) -> &'static str {
        match self {
            Form::Allows => "`:allows`",
            Form::Freedoms => "a joint's freedoms",
        }
    }
}

/// The paths under the root of the connections the two say in different
/// forms, one the old word and the other a joint's freedoms: their movement
/// is not compared (rulings on cad-core-110, question 1).
fn in_two_forms(design: &Concept, domain: &Concept) -> Vec<String> {
    let (droot, xroot) = (domain.product.as_str(), design.product.as_str());
    let mut out = Vec::new();
    for d in &domain.connections {
        let Some(p) = under_root(&d.name, droot) else {
            continue;
        };
        let Some(x) = design
            .connections
            .iter()
            .find(|x| under_root(&x.name, xroot) == Some(p))
        else {
            continue;
        };
        if let (Some(f), Some(g)) = (form(domain, d), form(design, x))
            && f != g
        {
            out.push(p.to_owned());
        }
    }
    out
}

/// The domain's variations a design does not take (cad-core-092; receipt
/// cad-core-090, answer 4; the owner's ruling of 2026-12-16), each by its
/// path under the root, with the names `:when` takes its positions by: what
/// belongs to one is not compared. And the lines saying, of each capability
/// with variations in the domain, what the design took: the variation it
/// chose, the domain's or its own; the domain's it weighs, not chosen yet,
/// each compared; or, where it has none of them, the domain's, as guidance.
struct Taken<'a> {
    not_taken: Vec<&'a str>,
    positions: Vec<String>,
    chose: Vec<String>,
    variations: Vec<String>,
}

impl Taken<'_> {
    /// Whether a path under the root lies in a variation not taken.
    fn outside(&self, p: &str) -> bool {
        self.not_taken.iter().any(|t| p == *t || under(p, t))
    }

    /// Whether a connection belongs to a variation not taken: either end in
    /// one, or every line it holds by held only in one's positions.
    fn connection_outside(&self, k: &Connection, root: &str) -> bool {
        let end = |e: &str| under_root(e, root).is_some_and(|p| self.outside(p));
        end(&k.ends.0)
            || end(&k.ends.1)
            || (k.every.is_none()
                && k.position.is_none()
                && !k.exceptions.is_empty()
                && k.exceptions.iter().all(|(w, _)| self.positions.contains(w)))
    }

    /// Whether a limit or a requirement belongs to a variation not taken:
    /// its subject or a condition's node in one, or its state one's
    /// position.
    fn statement_outside(&self, d: &Draft, root: &str) -> bool {
        let node = |n: &str| under_root(n, root).is_some_and(|p| self.outside(p));
        node(&d.subject)
            || d.conditions().into_iter().any(|(_, n)| node(n))
            || d.when.as_ref().is_some_and(|w| self.positions.contains(w))
    }
}

/// What the design takes of the domain's variations (cad-core-092).
fn taken<'a>(design: &Concept, domain: &'a Concept) -> Taken<'a> {
    let (droot, xroot) = (domain.product.as_str(), design.product.as_str());
    // the domain's variations, by assembly, each by its path under the root
    let mut by: Vec<(&str, Vec<&str>)> = Vec::new();
    for n in domain.nodes.iter().filter(|n| n.kind == "alternative") {
        let (Some(alt), Some(assembly)) = (
            under_root(&n.path, droot),
            under_root(parent_of(&n.path), droot),
        ) else {
            continue;
        };
        match by.iter_mut().find(|(a, _)| *a == assembly) {
            Some((_, alts)) => alts.push(alt),
            None => by.push((assembly, vec![alt])),
        }
    }
    let weighed = design.unchosen();
    let last = |p: &str| p.rsplit('.').next().unwrap_or(p).to_owned();
    let names = |all: &[&str]| all.iter().map(|a| last(a)).collect::<Vec<_>>().join(", ");
    let mut taking: Vec<&str> = Vec::new();
    let (mut chose, mut variations) = (Vec::new(), Vec::new());
    for (assembly, alts) in &by {
        let mine: Vec<&Node> = design
            .nodes
            .iter()
            .filter(|n| {
                n.kind == "alternative" && under_root(parent_of(&n.path), xroot) == Some(*assembly)
            })
            .collect();
        let at = format!("{xroot}.{assembly}");
        let chosen = mine
            .iter()
            .find(|n| matches!(n.mark, Some(Mark::Chosen(_))))
            .and_then(|n| under_root(&n.path, xroot));
        if let Some(c) = chosen {
            match alts.iter().find(|a| **a == c) {
                Some(a) => {
                    taking.push(a);
                    chose.push((
                        *assembly,
                        format!("chose      {xroot}.{c}, the domain's variation of {at}"),
                    ));
                }
                None => chose.push((
                    *assembly,
                    format!("chose      {xroot}.{c}, this design's own variation of {at}"),
                )),
            }
            continue;
        }
        let here: Vec<&str> = alts
            .iter()
            .copied()
            .filter(|a| {
                mine.iter().any(|n| {
                    under_root(&n.path, xroot) == Some(*a) && weighed.contains(&n.path.as_str())
                })
            })
            .collect();
        if here.is_empty() {
            variations.push((
                *assembly,
                format!(
                    "variations {at}: the domain's {} ({}); this design has none of them",
                    alts.len(),
                    names(alts)
                ),
            ));
            continue;
        }
        taking.extend(&here);
        let said = match (here.len(), alts.len()) {
            (1, 1) => format!(
                "the domain's variation ({}) is here, compared",
                names(&here)
            ),
            (h, n) if h == n => format!(
                "the domain's {n} variations ({}) are here, each compared",
                names(&here)
            ),
            (h, n) => format!(
                "{h} of the domain's {n} variations ({}) here, each compared",
                names(&here)
            ),
        };
        chose.push((*assembly, format!("not chosen {at}: {said}")));
    }
    let not_taken: Vec<&str> = by
        .iter()
        .flat_map(|(_, alts)| alts.iter().copied())
        .filter(|a| !taking.contains(a))
        .collect();
    let positions = domain
        .states()
        .into_iter()
        .filter(|(_, alt)| {
            alt.and_then(|a| under_root(a, droot))
                .is_some_and(|a| not_taken.contains(&a))
        })
        .map(|(w, _)| w)
        .collect();
    let mut t = Taken {
        not_taken,
        positions,
        chose: Vec::new(),
        variations: Vec::new(),
    };
    // a capability inside a variation not taken is not spoken of
    t.chose = chose
        .into_iter()
        .filter(|(a, _)| !t.outside(a))
        .map(|(_, l)| l)
        .collect();
    t.variations = variations
        .into_iter()
        .filter(|(a, _)| !t.outside(a))
        .map(|(_, l)| l)
        .collect();
    t
}

/// Each kind of a concept, as `kinds` gives them, less those of a
/// variation not taken (cad-core-092).
fn kept<'a>(c: &'a Concept, t: &Taken<'_>) -> Vec<(&'a str, Kind<'a>)> {
    let root = c.product.as_str();
    kinds(c)
        .into_iter()
        .filter(|(p, k)| match k {
            Kind::Node(_) => !t.outside(p),
            Kind::Connection(k) | Kind::Freedom(k, _) => !t.connection_outside(k, root),
        })
        .collect()
}

/// Each limit and requirement of a concept, as `statements` gives them,
/// less those of a variation not taken (cad-core-092).
fn statements_kept<'a>(c: &'a Concept, t: &Taken<'_>) -> Vec<(Key<'a>, &'a Draft)> {
    let root = c.product.as_str();
    statements(c)
        .into_iter()
        .filter(|(_, d)| !t.statement_outside(d, root))
        .collect()
}

/// The design beside its domain, compared by path under the root: of a
/// capability with variations, only the variations the design takes
/// (cad-core-092).
pub(super) fn compared(design: &Concept, domain: &Concept, file: &str) -> Section {
    let t = taken(design, domain);
    // a joint's freedoms are not compared where the other says the old word
    let two = in_two_forms(design, domain);
    let compared_here = |(p, k): &(&str, Kind<'_>)| match k {
        Kind::Freedom(..) => !two.iter().any(|j| under(p, j)),
        Kind::Node(_) | Kind::Connection(_) => true,
    };
    let mine: Vec<_> = kept(design, &t).into_iter().filter(compared_here).collect();
    let theirs: Vec<_> = kept(domain, &t).into_iter().filter(compared_here).collect();
    let root = design.product.as_str();
    let at = |p: &str| format!("{root}.{p}");
    let mut s = Section {
        name: domain.product.clone(),
        file: file.to_owned(),
        total: theirs.len(),
        here: 0,
        left_out: Vec::new(),
        own: Vec::new(),
        statements: 0,
        statements_here: 0,
        statements_left_out: Vec::new(),
        statements_own: Vec::new(),
        departs: Vec::new(),
        chose: t.chose.clone(),
        variations: t.variations.clone(),
        later: None,
        on_own: Vec::new(),
    };
    for (p, d) in &theirs {
        let Some((_, x)) = mine.iter().find(|(q, _)| q == p) else {
            s.left_out.push(at(p));
            continue;
        };
        s.here = s.here.saturating_add(1);
        let said = match (d, x) {
            (Kind::Node(d), Kind::Node(x)) => node_departs(d, x, design, domain),
            (Kind::Connection(d), Kind::Connection(x)) => {
                connection_departs(d, x, design, domain, &t.positions)
            }
            (Kind::Freedom(_, d), Kind::Freedom(_, x)) => freedom_departs(d, x),
            (Kind::Node(_), Kind::Connection(_) | Kind::Freedom(..))
            | (Kind::Connection(_), Kind::Node(_) | Kind::Freedom(..))
            | (Kind::Freedom(..), Kind::Node(_) | Kind::Connection(_)) => {
                vec![format!("the domain's is {}; here, {}", d.said(), x.said())]
            }
        };
        s.departs.extend(said.into_iter().map(|w| (at(p), w)));
    }
    for (p, _) in &mine {
        if !theirs.iter().any(|(q, _)| q == p) {
            s.own.push(at(p));
        }
    }
    statements_compared(design, domain, &t, &mut s);
    // the domain's statements resting on the design's own part of the V&S
    for x in &domain.sources {
        for r in &x.rests_on {
            if let Some(o) = design.own.iter().find(|o| r == *o || under(r, o)) {
                s.on_own.push(format!(
                    "line {} of the domain rests on {r}, this design's own part of the V&S ({o}): {}",
                    x.line,
                    domain.shown(x)
                ));
            }
        }
    }
    s
}

/// A kind's name with its article.
fn a(kind: &str) -> String {
    if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        format!("an {kind}")
    } else {
        format!("a {kind}")
    }
}

fn figure(v: Option<f64>) -> String {
    v.map_or_else(|| "?".to_owned(), |x| format!("{x} mm"))
}

/// Whether the design's figures depart from the domain's: a figure the
/// domain states (not `?`) that the design does not state the same.
fn figures_depart(domain: &[Option<f64>], design: &[Option<f64>]) -> bool {
    domain
        .iter()
        .zip(design)
        .any(|(d, x)| d.is_some() && d != x)
}

fn envelope(e: Option<&[Option<f64>; 3]>) -> String {
    e.map_or_else(
        || "none".to_owned(),
        |e| e.iter().map(|v| figure(*v)).collect::<Vec<_>>().join(" "),
    )
}

/// Where a node departs from the domain's at the same path.
fn node_departs(d: &Node, x: &Node, design: &Concept, domain: &Concept) -> Vec<String> {
    let mut out = Vec::new();
    if d.kind != x.kind {
        out.push(format!(
            "the domain's is {}; here, {}",
            a(d.kind),
            a(x.kind)
        ));
        return out;
    }
    // how many off: left out is one
    let off = |o: Option<Option<u32>>| o.unwrap_or(Some(1));
    if let Some(n) = off(d.off)
        && off(x.off) != Some(n)
    {
        let here = off(x.off).map_or_else(|| "?".to_owned(), |m| m.to_string());
        out.push(format!("the domain's is {n} off; here, {here} off"));
    }
    if let Some(e) = &d.envelope {
        let mine = x.envelope.unwrap_or([None; 3]);
        if figures_depart(e, &mine) {
            out.push(format!(
                "the domain's envelope is {}; here, {}",
                envelope(Some(e)),
                envelope(x.envelope.as_ref())
            ));
        }
    }
    if let Some(Spacing::Said(spaced, axis)) = d.row.map(|r| r.spacing) {
        let here = match x.row.map(|r| r.spacing) {
            Some(Spacing::Said(s, a)) if a == axis && (s - spaced).abs() < f64::EPSILON => None,
            Some(Spacing::Said(s, a)) => Some(format!("{s} mm along {}", side(a))),
            Some(Spacing::Open(_)) => Some("? mm".to_owned()),
            Some(Spacing::NotSaid) | None => Some("not said".to_owned()),
        };
        if let Some(here) = here {
            out.push(format!(
                "the domain's is spaced {spaced} mm along {}; here, {here}",
                side(axis)
            ));
        }
    }
    if let (Some(di), Some(xi)) = (&d.interface, &x.interface) {
        if let (Some(k), Some(m)) = (di.offers, xi.offers)
            && k != m
        {
            out.push(format!("the domain's offers {k}; here, {m}"));
        }
        if let (Some(f), Some(g)) = (di.on, xi.on)
            && f != g
        {
            out.push(format!(
                "the domain's sits on its part's {}; here, its {}",
                f.name(),
                g.name()
            ));
        }
        // where it sits on its face: left out is the face's centre
        let centre = [Some(0.0), Some(0.0)];
        let (dat, xat) = (di.at.unwrap_or(centre), xi.at.unwrap_or(centre));
        if di.on.is_some() && di.on == xi.on && figures_depart(&dat, &xat) {
            out.push(format!(
                "the domain's sits at {} {}; here, at {} {}",
                figure(dat[0]),
                figure(dat[1]),
                figure(xat[0]),
                figure(xat[1])
            ));
        }
        // the movement it permits: left out is rigid; not compared where
        // the side without the old word is a side of a joint, its movement
        // said in the other form (rulings on cad-core-110, question 1)
        let moves = |m: &Option<super::Movement>| m.as_ref().map(ToString::to_string);
        let of_a_joint = |c: &Concept, path: &str| {
            c.connections.iter().any(|k| {
                k.freedoms.is_some()
                    && k.sides
                        .as_ref()
                        .is_some_and(|(a, b)| a == path || b == path)
            })
        };
        let two_forms =
            (di.movement.is_some() && xi.movement.is_none() && of_a_joint(design, &x.path))
                || (xi.movement.is_some() && di.movement.is_none() && of_a_joint(domain, &d.path));
        if !two_forms && moves(&di.movement) != moves(&xi.movement) {
            let said = |m: Option<String>| m.unwrap_or_else(|| "rigid".to_owned());
            out.push(format!(
                "the domain's allows {}; here, {}",
                said(moves(&di.movement)),
                said(moves(&xi.movement))
            ));
        }
        // what crosses: names, the domain's to say (ruled on cad-core-078)
        if !di.crosses.is_empty() {
            let mut a: Vec<&str> = di.crosses.iter().map(String::as_str).collect();
            let mut b: Vec<&str> = xi.crosses.iter().map(String::as_str).collect();
            a.sort_unstable();
            b.sort_unstable();
            if a != b {
                let here = if b.is_empty() {
                    "nothing said".to_owned()
                } else {
                    xi.crosses.join(" and ")
                };
                out.push(format!(
                    "the domain's crosses {}; here, {here}",
                    di.crosses.join(" and ")
                ));
            }
        }
    }
    out
}

fn side(axis: usize) -> &'static str {
    super::EXTENTS
        .iter()
        .find(|(_, a)| *a == axis)
        .map_or("", |(s, _)| *s)
}

/// How one line of a connection holds: let go, a movement, turned or
/// rigid; `None` where how far it is turned is `?`, the design's to give.
fn holds(s: &Said) -> Option<String> {
    if s.released {
        return Some("released".to_owned());
    }
    if let Some(m) = &s.movement {
        return Some(m.to_string());
    }
    match &s.turn {
        Some(t) if t.open() => None,
        Some(t) => Some(format!("rigid, {t}")),
        None => Some("rigid".to_owned()),
    }
}

/// The line a connection holds by in a state: its own line there, else its
/// line in every state.
fn line_in<'a>(k: &'a Connection, state: Option<&str>) -> Option<&'a Said> {
    state
        .and_then(|w| {
            k.exceptions
                .iter()
                .find(|(s, x)| s == w && !x.position)
                .map(|(_, x)| x)
        })
        .or(k.every.as_ref())
}

/// Where a connection departs from the domain's at the same path: what it
/// joins, how it holds in every state and in each state a line of either
/// names, and where it lands.
fn connection_departs(
    d: &Connection,
    x: &Connection,
    design: &Concept,
    domain: &Concept,
    not_taken: &[String],
) -> Vec<String> {
    let mut out = Vec::new();
    let (droot, xroot) = (domain.product.as_str(), design.product.as_str());
    let joins = |k: &Connection, root: &str| {
        let (a, b) = k.sides.as_ref().unwrap_or(&k.ends);
        (
            under_root(a, root).unwrap_or(a).to_owned(),
            under_root(b, root).unwrap_or(b).to_owned(),
        )
    };
    if joins(d, droot) != joins(x, xroot) {
        let (a, b) = d.sides.as_ref().unwrap_or(&d.ends);
        let (c, e) = x.sides.as_ref().unwrap_or(&x.ends);
        out.push(format!("the domain's joins {a} to {b}; here, {c} to {e}"));
        return out;
    }
    // the movement in two forms is not compared, and the printer named
    // (rulings on cad-core-110, question 1)
    let (df, xf) = (form(domain, d), form(design, x));
    let two_forms = matches!((df, xf), (Some(f), Some(g)) if f != g);
    if let (true, Some(f), Some(g)) = (two_forms, df, xf) {
        out.push(format!(
            "the movement cannot be compared until both are in one form: the domain's says {}, here {}; print the other in the new form (`scripts/check-brief.sh <file> --print flat`)",
            f.said(),
            g.said()
        ));
    }
    // a joint's count of freedoms, where the domain's says it: a connection
    // that is no joint and says no old word leaves none
    if !two_forms && (df == Some(Form::Freedoms) || xf == Some(Form::Freedoms)) {
        let theirs = joint_leaves(domain, d);
        let here = joint_leaves(design, x);
        if let (Some((Some(n), said)), Some((m, here))) = (theirs, here)
            && m != Some(n)
        {
            out.push(format!("the domain's leaves {said}; here, {here}"));
        }
    }
    let mut states: Vec<Option<&str>> = vec![None];
    for k in [d, x] {
        for (w, s) in &k.exceptions {
            // a position of a variation not taken is not compared
            if !s.position && !states.contains(&Some(w.as_str())) && !not_taken.contains(w) {
                states.push(Some(w.as_str()));
            }
        }
    }
    for state in states {
        let when = state.map_or_else(|| "in every state".to_owned(), |w| format!("when {w}"));
        let theirs = line_in(d, state).and_then(holds).filter(|_| !two_forms);
        if let Some(theirs) = theirs {
            let here = line_in(x, state)
                .map_or_else(|| Some("not said".to_owned()), holds)
                .unwrap_or_else(|| "turned ? deg".to_owned());
            if theirs != here {
                out.push(format!(
                    "the domain's is {theirs} {when}; here, {here} {when}"
                ));
            }
        } else if !two_forms {
            continue;
        }
        if let (Some(l), Some(m)) = (d.landing_in(state), x.landing_in(state))
            && lands_apart(l, m)
        {
            out.push(format!("the domain's lands {l} {when}; here, {m} {when}"));
        }
    }
    out
}

/// How many freedoms a connection leaves and how each goes, as the
/// comparison says it: `Some(n)` the count, `None` where written `?`; a
/// connection that is no joint and says no old word leaves none; `None`
/// where it says the old word.
fn joint_leaves(c: &Concept, k: &Connection) -> Option<(Option<usize>, String)> {
    let Some(count) = k.freedoms else {
        return (!says_allows(c, k)).then(|| (Some(0), "none".to_owned()));
    };
    let left: Vec<&Freedom> = joint_of(c, k)
        .map(|j| j.freedoms.iter().filter(|f| !f.driven).collect())
        .unwrap_or_default();
    let n = count.map(super::FreedomCount::get);
    let mut said = match n {
        Some(0) => "no freedom".to_owned(),
        Some(1) => "1 freedom".to_owned(),
        Some(m) => format!("{m} freedoms"),
        None => "? freedoms".to_owned(),
    };
    if !left.is_empty() {
        let each: Vec<String> = left.iter().map(|f| going(f)).collect();
        said.push_str(", ");
        said.push_str(&each.join(" and "));
    }
    Some((n, said))
}

/// How a freedom goes, as the comparison says it, in the words of the part
/// moved against: `a turn about its width 90 deg`, a further leg after a
/// comma.
fn going(f: &Freedom) -> String {
    let legs: Vec<String> = f
        .legs
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let how = match (i, l.turn) {
                (0, true) => "a turn about",
                (0, false) => "a slide along",
                (_, true) => "about",
                (_, false) => "along",
            };
            let tilt = match (i, f.tilt) {
                (0, Some((deg, toward))) => {
                    format!(" tilted {deg} deg toward its {}", side(toward))
                }
                _ => String::new(),
            };
            let far = match l.distance {
                Some(Some(v)) => format!(" {v} {}", if l.turn { "deg" } else { "mm" }),
                Some(None) => format!(" ? {}", if l.turn { "deg" } else { "mm" }),
                None => String::new(),
            };
            format!("{how} its {}{tilt}{far}", side(l.axis))
        })
        .collect();
    legs.join(", ")
}

/// Where a freedom departs from the domain's at the same path: how it goes,
/// about or along, its direction and its distance, where both say; a `?`
/// in the domain the design's to give (rulings on cad-core-110, question
/// 1).
fn freedom_departs(d: &Freedom, x: &Freedom) -> Vec<String> {
    let ways = d.legs.len() != x.legs.len()
        || d.legs
            .iter()
            .zip(&x.legs)
            .any(|(p, q)| p.turn != q.turn || p.axis != q.axis);
    let far = d.legs.iter().zip(&x.legs).any(|(p, q)| {
        matches!((p.distance, q.distance), (Some(Some(u)), Some(Some(v))) if (u - v).abs() > f64::EPSILON)
    });
    let tilt = matches!((d.tilt, x.tilt), (Some(u), Some(v)) if u != v);
    if ways || far || tilt {
        vec![format!("the domain's is {}; here, {}", going(d), going(x))]
    } else {
        Vec::new()
    }
}

/// Whether two landings differ where the domain's says: its faces, and its
/// place on the face (left out, the face's centre), figure by figure.
fn lands_apart(d: Landing, x: Landing) -> bool {
    let faces = |a: Option<super::Face>, b: Option<super::Face>| a.is_some() && a != b;
    let centre = [Some(0.0), Some(0.0)];
    faces(d.on, x.on)
        || faces(d.from, x.from)
        || figures_depart(&d.at.unwrap_or(centre), &x.at.unwrap_or(centre))
}

/// What a limit or a requirement is matched to the domain's by
/// (cad-core-089, the dispatch's finding 1): its verb and its path under the
/// root (a limit's measure, a requirement's subject), and of a requirement
/// also its conditions, each by its key and its node under the root; and of
/// both, its state. A limit is matched by its measure and its state, so a
/// design's further limit on the same measure in another state is its own
/// (cad-core-091, rulings on cad-core-089 open question 1).
#[derive(Clone, PartialEq)]
struct Key<'a> {
    verb: &'static str,
    path: &'a str,
    conditions: Vec<(&'static str, String)>,
    when: Option<&'a str>,
}

impl Key<'_> {
    /// The key as the section lists it, each path under the design's root
    /// (`xroot`): `limit raft.external-envelope.width`, `require
    /// raft.beams.float locked to raft.hulls.hull when sailing`.
    fn said(&self, xroot: &str) -> String {
        let mut out = format!("{} {xroot}.{}", self.verb, self.path);
        let conditions: Vec<String> = self
            .conditions
            .iter()
            .map(|(k, n)| format!("{} {xroot}.{n}", k.replace('-', " ")))
            .collect();
        if !conditions.is_empty() {
            out.push_str(&format!(" {}", conditions.join(", ")));
        }
        if let Some(w) = self.when {
            out.push_str(&format!(" when {w}"));
        }
        out
    }
}

/// A limit or a requirement by its key, in the order written: the limits,
/// then the requirements. A condition's node not under the root is kept as
/// written; one under it is said from the root.
fn statements(c: &Concept) -> Vec<(Key<'_>, &Draft)> {
    let root = c.product.as_str();
    c.limits
        .iter()
        .chain(&c.required)
        .filter_map(|d| {
            let path = under_root(&d.subject, root)?;
            let required = d.verb != "limit";
            let conditions = if required {
                d.conditions()
                    .into_iter()
                    .map(|(k, n)| (k, under_root(n, root).unwrap_or(n).to_owned()))
                    .collect()
            } else {
                Vec::new()
            };
            let when = d.when.as_deref();
            Some((
                Key {
                    verb: d.verb,
                    path,
                    conditions,
                    when,
                },
                d,
            ))
        })
        .collect()
}

/// Each key once, in the order first written.
fn grouped<'a>(all: &[(Key<'a>, &Draft)]) -> Vec<Key<'a>> {
    let mut out: Vec<Key<'a>> = Vec::new();
    for (k, _) in all {
        if !out.contains(k) {
            out.push(k.clone());
        }
    }
    out
}

/// A requirement as the comparison says it: its conditions, what it needs
/// and its state; its prose (`:says`) is not compared.
fn required_said(d: &Draft) -> String {
    let mut said: Vec<String> = Vec::new();
    for (key, node) in d.conditions() {
        let mut one = format!("{} {node}", key.replace('-', " "));
        if key == "clear-of"
            && let Some(by) = d.by
        {
            let by = by.map_or_else(|| "?".to_owned(), |v| v.to_string());
            one.push_str(&format!(" by {by} mm"));
        }
        said.push(one);
    }
    if let Some(n) = d.needs {
        said.push(format!("needs {n}"));
    }
    if said.is_empty() {
        said.push("as said".to_owned());
    }
    let when = d
        .when
        .as_ref()
        .map(|w| format!(" when {w}"))
        .unwrap_or_default();
    format!("{}{when}", said.join(", "))
}

/// Whether the design's statement is like the domain's at the same verb and
/// path: the same in all the domain states, a `?` there the design's to give.
fn alike(d: &Draft, x: &Draft, droot: &str, xroot: &str) -> bool {
    let node = |n: &str, root: &str| under_root(n, root).unwrap_or(n).to_owned();
    let conditions = |k: &Draft, root: &str| -> Vec<(&'static str, String)> {
        k.conditions()
            .into_iter()
            .map(|(key, n)| (key, node(n, root)))
            .collect()
    };
    let given = |a: Option<f64>, b: Option<f64>| {
        a.is_none_or(|v| b.is_some_and(|w| (v - w).abs() < f64::EPSILON))
    };
    d.when == x.when
        && match (d.bound, x.bound) {
            (Some((b, v)), Some((c, w))) => b == c && given(v, w),
            (None, None) => true,
            (Some(_), None) | (None, Some(_)) => false,
        }
        && d.needs == x.needs
        && conditions(d, droot) == conditions(x, xroot)
        && match d.by {
            Some(Some(v)) => given(Some(v), x.by.flatten()),
            Some(None) | None => true,
        }
}

/// The design's limits and requirements beside the domain's, by key (verb,
/// path and state; of a requirement, also its conditions): those left
/// out, its own, and where they depart.
fn statements_compared(design: &Concept, domain: &Concept, t: &Taken<'_>, s: &mut Section) {
    let (droot, xroot) = (domain.product.as_str(), design.product.as_str());
    // of a variation not taken, neither side's is compared (cad-core-092)
    let (theirs, mine) = (statements_kept(domain, t), statements_kept(design, t));
    let (their_groups, my_groups) = (grouped(&theirs), grouped(&mine));
    s.statements = their_groups.len();
    let said = |d: &Draft| {
        if d.verb == "limit" {
            limit_said(d)
        } else {
            required_said(d)
        }
    };
    for k in &their_groups {
        if !my_groups.contains(k) {
            s.statements_left_out.push(k.said(xroot));
            continue;
        }
        s.statements_here = s.statements_here.saturating_add(1);
        let of = |all: &[(Key<'_>, &Draft)]| -> Vec<Draft> {
            all.iter()
                .filter(|(j, _)| j == k)
                .map(|(_, d)| (*d).clone())
                .collect()
        };
        let (ds, xs) = (of(&theirs), of(&mine));
        let unlike_d: Vec<String> = ds
            .iter()
            .filter(|d| !xs.iter().any(|x| alike(d, x, droot, xroot)))
            .map(said)
            .collect();
        let unlike_x: Vec<String> = xs
            .iter()
            .filter(|x| !ds.iter().any(|d| alike(d, x, droot, xroot)))
            .map(said)
            .collect();
        let verb = if k.verb == "limit" { "is" } else { "requires" };
        let what = match (unlike_d.is_empty(), unlike_x.is_empty()) {
            (true, true) => continue,
            (false, false) => format!(
                "the domain's {verb} {}; here, {}",
                unlike_d.join(" and "),
                unlike_x.join(" and ")
            ),
            (false, true) => format!(
                "the domain's {verb} {}; here, none like it",
                unlike_d.join(" and ")
            ),
            (true, false) => format!(
                "here, also {}; the domain's has none like it",
                unlike_x.join(" and ")
            ),
        };
        s.departs.push((format!("{xroot}.{}", k.path), what));
    }
    for k in &my_groups {
        if !their_groups.contains(k) {
            s.statements_own.push(k.said(xroot));
        }
    }
}

impl Section {
    /// The section, saying where a later version of the domain is beside it.
    pub(super) fn later(mut self, later: Option<&str>) -> Self {
        self.later = later.map(str::to_owned);
        self
    }

    /// The lines under the section's first: a later version beside the
    /// domain, and each statement of it resting on the design's own part.
    fn noted(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(l) = &self.later {
            writeln!(f, "  a later version of its domain is beside it: {l}")?;
        }
        for x in &self.on_own {
            writeln!(f, "  on its own  {x}")?;
        }
        Ok(())
    }

    /// How many paths depart: a path departing on several lines counts once
    /// (rulings on cad-core-079, open question 5).
    fn departing(&self) -> usize {
        let mut paths: Vec<&str> = Vec::new();
        for (p, _) in &self.departs {
            if !paths.contains(&p.as_str()) {
                paths.push(p);
            }
        }
        paths.len()
    }
}

impl fmt::Display for Section {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "domain  {} ({}): ", self.name, self.file)?;
        if self.left_out.is_empty()
            && self.own.is_empty()
            && self.departs.is_empty()
            && self.statements_left_out.is_empty()
            && self.statements_own.is_empty()
        {
            writeln!(f, "every kind here; nothing departs")?;
            self.noted(f)?;
            for l in self.chose.iter().chain(&self.variations) {
                writeln!(f, "  {l}")?;
            }
            return Ok(());
        }
        let (n, kinds) = (
            self.departing(),
            if self.total == 1 { "kind" } else { "kinds" },
        );
        writeln!(
            f,
            "{} of its {} {kinds} here, {} left out, {} this design's own, {n} {}",
            self.here,
            self.total,
            self.left_out.len(),
            self.own.len(),
            if n == 1 { "departs" } else { "depart" }
        )?;
        self.noted(f)?;
        for l in &self.chose {
            writeln!(f, "  {l}")?;
        }
        if !self.left_out.is_empty() {
            writeln!(
                f,
                "  left out   {}: the domain's; this design has none",
                self.left_out.join(", ")
            )?;
        }
        if !self.own.is_empty() {
            writeln!(f, "  its own    {}", self.own.join(", "))?;
        }
        for l in &self.variations {
            writeln!(f, "  {l}")?;
        }
        if self.statements > 0 || !self.statements_own.is_empty() {
            writeln!(
                f,
                "  limits and requirements: {} of its {} here, {} left out, {} this design's own",
                self.statements_here,
                self.statements,
                self.statements_left_out.len(),
                self.statements_own.len()
            )?;
        }
        if !self.statements_left_out.is_empty() {
            writeln!(
                f,
                "  left out   {}: the domain's; this design has none",
                self.statements_left_out.join(", ")
            )?;
        }
        if !self.statements_own.is_empty() {
            writeln!(f, "  its own    {}", self.statements_own.join(", "))?;
        }
        for (p, d) in &self.departs {
            writeln!(f, "  departs    {p}: {d}")?;
        }
        Ok(())
    }
}

/// The latest version of the domain `named` (a path, `../domains/kit_v1.cad`)
/// among the files beside it (`beside`, their names), by the version in the
/// file's name, `<name>_v<n>.cad`: its path as `named` is written, where one
/// is later; `None` where none is, or `named` carries no version.
pub fn later_version(named: &str, beside: &[String]) -> Option<String> {
    let (dir, file) = named.rsplit_once('/').map_or(("", named), |(d, f)| (d, f));
    let version = |f: &str| -> Option<(String, u64)> {
        let (stem, n) = f.strip_suffix(".cad")?.rsplit_once("_v")?;
        let n = (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            .then(|| n.parse::<u64>().ok())
            .flatten()?;
        Some((stem.to_owned(), n))
    };
    let (stem, mine) = version(file)?;
    let latest = beside
        .iter()
        .filter_map(|f| version(f).map(|(s, n)| (s, n, f)))
        .filter(|(s, n, _)| *s == stem && *n > mine)
        .max_by_key(|(_, n, _)| *n)?;
    Some(if dir.is_empty() {
        latest.2.clone()
    } else {
        format!("{dir}/{}", latest.2)
    })
}

/// A statement's words, each path under the root (`kit.hulls.hull` →
/// `hulls.hull`): two versions of one domain are compared by these.
fn rooted(text: &str, root: &str) -> String {
    text.split(' ')
        .map(|w| under_root(w, root).unwrap_or(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Each verb and path under the root once, in the order first written,
/// with the statements at it as written.
fn by_path(c: &Concept) -> Vec<((&'static str, String), Vec<&str>)> {
    let root = c.product.as_str();
    let mut out: Vec<((&'static str, String), Vec<&str>)> = Vec::new();
    for (verb, path, text) in &c.lines {
        let key = (*verb, under_root(path, root).unwrap_or("").to_owned());
        match out.iter_mut().find(|(k, _)| *k == key) {
            Some((_, said)) => said.push(text),
            None => out.push((key, vec![text])),
        }
    }
    out
}

/// A version of a domain checked, as the delta takes it: refused where it is
/// refused or is no domain.
fn a_domain<'a>(r: &'a Report, path: &str) -> Result<&'a Concept, String> {
    match r.concept() {
        _ if r.problems().iter().any(crate::problem::Problem::is_error) => Err(format!(
            "refused\n  `{path}` is refused: check it by itself\n"
        )),
        Some(t) if t.domain => Ok(t),
        Some(_) | None => Err(format!(
            "refused\n  `{path}` is no domain: a domain says so in its product's place (`define <name> :kind domain`)\n"
        )),
    }
}

/// The delta between a domain and another version of it (`against`,
/// checked; `against_path` its path as the caller was given it), cad-core-080
/// and cad-core-096: statement by statement by verb and path under the root,
/// each that reads differently (`was`, `is`), is gone (`was`) or is new
/// (`is`), then how many read the same. The later version by its file's
/// name is "is" and the earlier "was", whichever is asked against which
/// (cad-core-097, S0); where neither is later by its name, the domain asked
/// is "is" (cad-core-096, A1). `design_path` is where the design or domain
/// asked is, as the caller has it. Asked of a domain (`design` is one;
/// `named` is not read), the domain itself. Asked of a design, the domain it names (`named`, checked), each
/// line with the design's statements at that path (`here`) or "none here",
/// and, where the version given is a later one by its file's name or either
/// carries no version, what the design must do to name it. `Err` with the
/// refusal `printed` gives where the design is refused or is no brief; with
/// why there is no delta where it names no domain; refused where either
/// version is refused or is no domain. api::brief is given checked text,
/// never a path to open.
pub fn domain_delta(
    design: &Report,
    design_path: &str,
    named: &Report,
    against: &Report,
    against_path: &str,
) -> Result<String, String> {
    printed(design, None)?;
    let c = design
        .concept()
        .ok_or_else(|| "refused\n  not a brief\n".to_owned())?;
    if c.domain {
        let given = a_domain(against, against_path)?;
        let head = format!(
            "delta  `{}`, the domain asked, against {against_path}\n",
            c.product
        );
        let (is, was) = forward(c, design_path, given, against_path);
        return Ok(delta(is, was, &head, None, None));
    }
    let Some(file) = c.domain() else {
        return Err(format!(
            "no delta\n  `{}` names no domain (`:domain`): there is nothing to compare\n",
            c.product
        ));
    };
    let (asked, given) = (a_domain(named, file)?, a_domain(against, against_path)?);
    let (is, was) = forward(asked, file, given, against_path);
    let head = format!("delta  {file}, the domain the design names, against {against_path}\n");
    let closing = (!earlier(against_path, file)).then(|| as_the_design_names(file, against_path));
    Ok(delta(is, was, &head, Some(c), closing))
}

/// The two versions as a delta reads them, forward in time: `(is, was)`,
/// the version given "is" where the one asked is the earlier by its file's
/// name, else the one asked (cad-core-097, S0).
fn forward<'a>(
    asked: &'a Concept,
    asked_path: &str,
    given: &'a Concept,
    given_path: &str,
) -> (&'a Concept, &'a Concept) {
    if earlier(asked_path, given_path) {
        (given, asked)
    } else {
        (asked, given)
    }
}

/// Whether the version at `this` is earlier than the one at `that`, both
/// carrying a version in their file's name (`<name>_v<n>.cad`, one name):
/// a design is never told to name an earlier version of its domain.
fn earlier(this: &str, that: &str) -> bool {
    let version = |p: &str| -> Option<(String, u64)> {
        let f = p.rsplit('/').next().unwrap_or(p);
        let (stem, n) = f.strip_suffix(".cad")?.rsplit_once("_v")?;
        let n = (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            .then(|| n.parse::<u64>().ok())
            .flatten()?;
        Some((stem.to_owned(), n))
    };
    matches!(
        (version(this), version(that)),
        (Some((a, m)), Some((b, n))) if a == b && m < n
    )
}

/// The delta of `is` against `was`, under `head`: with a design (`mine`),
/// each line with its statements at that path; with `closing`, the version
/// the design would then name.
fn delta(
    is: &Concept,
    was: &Concept,
    head: &str,
    mine: Option<&Concept>,
    closing: Option<String>,
) -> String {
    let (old, new) = (by_path(was), by_path(is));
    let mine = mine.map(by_path);
    let same_text = |a: &[&str], ra: &str, b: &[&str], rb: &str| {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| rooted(x, ra) == rooted(y, rb))
    };
    let here = |key: &(&'static str, String), out: &mut String| {
        let Some(mine) = &mine else {
            return;
        };
        match mine.iter().find(|(k, _)| k == key) {
            Some((_, said)) => {
                for t in said {
                    out.push_str(&format!("    here  {t}\n"));
                }
            }
            None => out.push_str("    here  none here\n"),
        }
    };
    let shown = |key: &(&'static str, String), root: &str| {
        let path = if key.1.is_empty() {
            root
        } else {
            key.1.as_str()
        };
        format!("  {} {path}\n", key.0)
    };
    let (mut changed, mut gone, mut added, mut same) =
        (String::new(), String::new(), String::new(), 0usize);
    let (mut n_changed, mut n_gone, mut n_new) = (0usize, 0usize, 0usize);
    for (key, now) in &new {
        let Some((_, then)) = old.iter().find(|(k, _)| k == key) else {
            n_new = n_new.saturating_add(1);
            added.push_str(&shown(key, &is.product));
            for t in now {
                added.push_str(&format!("    is    {t}\n"));
            }
            here(key, &mut added);
            continue;
        };
        if same_text(then, &was.product, now, &is.product) {
            same = same.saturating_add(1);
            continue;
        }
        n_changed = n_changed.saturating_add(1);
        changed.push_str(&shown(key, &is.product));
        for t in then {
            changed.push_str(&format!("    was   {t}\n"));
        }
        for t in now {
            changed.push_str(&format!("    is    {t}\n"));
        }
        here(key, &mut changed);
    }
    for (key, then) in &old {
        if new.iter().any(|(k, _)| k == key) {
            continue;
        }
        n_gone = n_gone.saturating_add(1);
        gone.push_str(&shown(key, &was.product));
        for t in then {
            gone.push_str(&format!("    was   {t}\n"));
        }
        here(key, &mut gone);
    }
    let mut out = head.to_owned();
    out.push_str(&format!(
        "statements  {n_changed} {}, {n_gone} gone, {n_new} new, {same} {}\n",
        if n_changed == 1 {
            "reads differently"
        } else {
            "read differently"
        },
        if same == 1 {
            "reads the same"
        } else {
            "read the same"
        }
    ));
    for (title, body) in [
        ("reads differently", changed),
        ("gone", gone),
        ("new", added),
    ] {
        if !body.is_empty() {
            out.push_str(&format!("{title}\n{body}"));
        }
    }
    if same > 0 && mine.is_some() {
        out.push_str(&format!(
            "reads the same\n  {same} {}: the design's at {} stand\n",
            if same == 1 { "statement" } else { "statements" },
            if same == 1 { "it" } else { "them" }
        ));
    }
    if let Some(version) = closing.filter(|_| n_changed > 0 || n_gone > 0 || n_new > 0) {
        out.push_str(&format!(
            "each is changed or said to stand; only then does the design name {version}\n"
        ));
    }
    out
}

/// The version given (`against`, a path as the caller has it) as the design
/// would write it, from its own file (rulings on cad-core-080, open
/// question 3): a version of the domain it names lies beside that domain
/// (ruled on cad-core-078: a new version beside the old), so its file's name
/// under the directory the design names; any other path as given.
fn as_the_design_names(named: &str, against: &str) -> String {
    let file = |p: &str| p.rsplit('/').next().unwrap_or(p).to_owned();
    let stem = |f: &str| {
        f.strip_suffix(".cad")
            .and_then(|s| s.rsplit_once("_v"))
            .map(|(s, _)| s.to_owned())
    };
    let (mine, theirs) = (file(named), file(against));
    match (stem(&mine), stem(&theirs)) {
        (Some(a), Some(b)) if a == b => match named.rsplit_once('/') {
            Some((dir, _)) => format!("{dir}/{theirs}"),
            None => theirs,
        },
        _ => against.to_owned(),
    }
}

/// The designs made from a domain in the project, as the `domain` tool
/// lists them (cad-core-081; receipt cad-core-078, answer 7): each given by
/// its file as the caller names it, its report checked and the domain it
/// names, checked, where the caller read it (`None` where not). Each by its
/// root's name, its file and the version of the domain it names, where it
/// stands, and its counts beside that domain: left out and its own (kinds,
/// limits and requirements together) and the paths that depart. A design
/// statement resting on a section another design names as its own part of
/// the V&S is said under it (rulings on cad-core-080, open question 1).
/// Two designs of one root name are both listed and said to be ambiguous;
/// neither is chosen (Law 10). A design naming an older version than the
/// latest among the files beside the domain (`beside`, their names, as
/// `later_version` reads them) is marked, with the latest as it would name
/// it (rulings on cad-core-081, open question 1; cad-core-085). The caller
/// finds them by each file's own product line; api::brief opens no file.
pub fn designs_of(each: &[(&str, &Report, Option<&Report>)], beside: &[String]) -> String {
    let refused = |r: &Report| r.problems().iter().any(crate::problem::Problem::is_error);
    let mut out = match each.len() {
        0 => "designs  none made from it in the project\n".to_owned(),
        n => format!("designs  {n} made from it in the project\n"),
    };
    let concepts: Vec<(&str, Option<&Concept>)> = each
        .iter()
        .map(|(f, r, _)| (*f, if refused(r) { None } else { r.concept() }))
        .collect();
    for (i, (file, report, domain)) in each.iter().enumerate() {
        let Some(c) = report.concept() else {
            out.push_str(&format!("  ?  {file}: no brief\n"));
            continue;
        };
        let named = c.domain().unwrap_or("no domain");
        out.push_str(&format!("  {}  {file}, on {named}: ", c.product));
        // a design naming an older version than the latest beside it
        let older = c.domain().and_then(|n| later_version(n, beside)).map(|l| {
            format!("    older  it names an older version of its domain; the latest is {l}\n")
        });
        if refused(report) {
            out.push_str("refused: check it by itself\n");
            out.push_str(older.as_deref().unwrap_or_default());
            continue;
        }
        let standing = match c.stage() {
            super::Stage::Outline => "outline",
            super::Stage::Conceptual => "conceptual",
        };
        let theirs = domain
            .filter(|d| !refused(d))
            .and_then(|d| d.concept())
            .filter(|d| d.domain);
        match theirs {
            None => out.push_str(&format!("{standing}; its domain is not read\n")),
            Some(d) => {
                let s = compared(c, d, named);
                let n = s.departing();
                out.push_str(&format!(
                    "{standing}; {} left out, {} its own, {n} {}\n",
                    s.left_out.len().saturating_add(s.statements_left_out.len()),
                    s.own.len().saturating_add(s.statements_own.len()),
                    if n == 1 { "departs" } else { "depart" }
                ));
            }
        }
        out.push_str(older.as_deref().unwrap_or_default());
        // resting on another design's own part of the V&S
        for x in &c.sources {
            for r in &x.rests_on {
                if c.own.iter().any(|o| r == o || under(r, o)) {
                    continue;
                }
                for (j, (_, other)) in concepts.iter().enumerate() {
                    let Some(other) = other.filter(|_| j != i) else {
                        continue;
                    };
                    if let Some(o) = other.own.iter().find(|o| r == *o || under(r, o)) {
                        out.push_str(&format!(
                            "    on another's  line {} rests on {r}, {}'s own part of the V&S ({o}): {}\n",
                            x.line,
                            other.product,
                            c.shown(x)
                        ));
                    }
                }
            }
        }
    }
    // two designs of one root name: both listed, neither chosen
    let mut seen: Vec<&str> = Vec::new();
    for (_, c) in &concepts {
        let Some(name) = c.map(|c| c.product.as_str()) else {
            continue;
        };
        if seen.contains(&name) {
            continue;
        }
        seen.push(name);
        let files: Vec<&str> = each
            .iter()
            .filter(|(_, r, _)| r.concept().is_some_and(|k| k.product == name))
            .map(|(f, ..)| *f)
            .collect();
        if files.len() > 1 {
            out.push_str(&format!(
                "ambiguous  {name}: {} name the same root; neither is chosen\n",
                and_list(&files)
            ));
        }
    }
    out
}

/// A domain's file's family: its name less its version (`kit_v2.cad` →
/// `kit`), or its whole name where it carries none.
fn family(file: &Path) -> Option<String> {
    let name = file.file_name()?.to_str()?.strip_suffix(".cad")?;
    Some(match name.rsplit_once("_v") {
        Some((stem, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => {
            stem.to_owned()
        }
        Some(_) | None => name.to_owned(),
    })
}

/// Each `.cad` file under `root`, in no order: hidden directories and
/// `target/` left out.
fn cad_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let (p, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if name.starts_with('.') {
                continue;
            }
            match e.file_type() {
                Ok(t) if t.is_dir() && name != "target" => stack.push(p),
                Ok(t) if t.is_file() && name.ends_with(".cad") => out.push(p),
                Ok(_) | Err(_) => {}
            }
        }
    }
    out
}

/// The designs made from the domain at `domain` in the project at `root`
/// (cad-core-081; one scan, cad-core-089, for the server's `domain` and
/// `check` and the check-brief example): each `.cad` file under the root,
/// hidden directories and `target/` left out, whose own product line names
/// this domain, or a version of it beside it (the same directory, the same
/// name less its version; ruled on cad-core-078), by its path from the root;
/// each checked, with the version it names, checked, where read; in the
/// order of their paths. Unlike the rest of api::brief, this reads files:
/// the caller says where the project is and how the root was found. It
/// writes nothing.
pub fn designs_made_from(
    domain: &Path,
    root: &Path,
    lexicon: &Lexicon,
) -> Vec<(String, Report, Option<Report>)> {
    let canonical = |p: &Path| std::fs::canonicalize(p).ok();
    let (Some(here), Some(top)) = (canonical(domain), canonical(root)) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for file in cad_files(&top) {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        if !text.contains(":domain") {
            continue;
        }
        let design = check(&text, lexicon);
        let Some(named) = design.concept().and_then(|c| c.domain()) else {
            continue;
        };
        let at = file.parent().unwrap_or(&top).join(named);
        let same_dir = at
            .parent()
            .and_then(canonical)
            .is_some_and(|d| Some(d.as_path()) == here.parent());
        if !same_dir || family(&at).is_none() || family(&at) != family(&here) {
            continue;
        }
        let theirs = canonical(&at)
            .and_then(|a| std::fs::read_to_string(a).ok())
            .map(|t| check(&t, lexicon));
        let by = file
            .strip_prefix(&top)
            .map_or_else(|_| file.display().to_string(), |q| q.display().to_string());
        found.push((by, design, theirs));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Names joined as a sentence says them: `a`, `a and b`, `a, b and c`.
fn and_list(all: &[&str]) -> String {
    match all.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// A domain checked, as `nouns` and `started` take it: its refusal where it
/// is refused or no brief, and why where it is no domain.
fn the_domain(r: &Report) -> Result<&Concept, String> {
    printed(r, None)?;
    match r.concept() {
        Some(c) if c.domain => Ok(c),
        Some(c) => Err(format!(
            "refused\n  `{}` is no domain: a domain says so in its product's place (`define <name> :kind domain`)\n",
            c.product
        )),
        None => Err("refused\n  not a brief\n".to_owned()),
    }
}

/// A domain's nouns, as the `domain` tool gives them (cad-core-081;
/// receipt cad-core-078, answer 7): its report as `printed` gives it (its
/// modules and what each provides, its tree with each interface's offer,
/// face, movement and crossings, its measures and limits, its clicks, its
/// structural verdicts and the figures each design gives), then what each
/// statement rests on, by its line, as written in the domain; between them,
/// where it has any, each capability's variations, each with its positions
/// (cad-core-092). `vs` is the
/// text of the V&S it names, where the caller read it. `Err` with the
/// refusal where it is refused, no brief, or no domain.
pub fn nouns(domain: &Report, vs: Option<&str>) -> Result<String, String> {
    let c = the_domain(domain)?;
    let mut out = printed(domain, vs)?;
    out.push_str(&variations(c));
    out.push_str("rests on\n");
    if c.sources.is_empty() {
        out.push_str("  none\n");
    }
    for x in &c.sources {
        let what = x.connection.as_deref().unwrap_or(&x.subject);
        let on = if x.rests_on.is_empty() {
            "nothing said".to_owned()
        } else {
            x.rests_on.join(", ")
        };
        out.push_str(&format!("  line {}  {what}: {on}\n", x.line));
    }
    Ok(out)
}

/// A domain's variations, as `nouns` gives them (cad-core-092): each
/// assembly with alternatives, its module's name, each design choosing one;
/// under it each variation by its last name, with its positions by the
/// names `:when` takes them by. Empty where the domain has none.
fn variations(c: &Concept) -> String {
    let mut assemblies: Vec<&str> = Vec::new();
    for n in c.nodes.iter().filter(|n| n.kind == "alternative") {
        let a = parent_of(&n.path);
        if !assemblies.contains(&a) {
            assemblies.push(a);
        }
    }
    if assemblies.is_empty() {
        return String::new();
    }
    let states = c.states();
    let last = |p: &str| p.rsplit('.').next().unwrap_or(p).to_owned();
    let mut out = "variations\n".to_owned();
    for a in assemblies {
        // where the variations sit directly under the capability, its path
        // names it already (cad-core-093, answer 1)
        let of = c
            .module_of(a)
            .filter(|m| *m != a)
            .map(|m| format!(", of {}", last(m)))
            .unwrap_or_default();
        out.push_str(&format!("  {a}{of}: each design chooses one\n"));
        for n in c
            .nodes
            .iter()
            .filter(|n| n.kind == "alternative" && parent_of(&n.path) == a)
        {
            let positions: Vec<&str> = states
                .iter()
                .filter(|(_, alt)| *alt == Some(n.path.as_str()))
                .map(|(w, _)| w.as_str())
                .collect();
            let said = if positions.is_empty() {
                "no positions".to_owned()
            } else {
                format!("positions {}", positions.join(", "))
            };
            out.push_str(&format!("    {}  {said}\n", last(&n.path)));
        }
    }
    out
}

/// Whether a design's name is one: a lowercase letter, then lowercase
/// letters, digits and single hyphens.
fn a_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-')
        && !name.contains("--")
}

/// The text of a new design made from a domain, as the `domain` tool gives
/// it with `start` (cad-core-081; receipt cad-core-078, answer 7): the
/// product line naming the domain (`:domain`, `domain_file` its path from
/// the design's file) and the V&S (`vs_file`, the same, where the domain
/// names one), then every statement of the domain in the order written,
/// each path under the new root, each `?` kept, its `:rests-on` and
/// `:chosen` carried. A copy made once; nothing is inherited, and the
/// caller writes the file. `Err` with the refusal where the domain is
/// refused or no domain, or the name is no name.
pub fn started(
    domain: &Report,
    name: &str,
    domain_file: &str,
    vs_file: Option<&str>,
) -> Result<String, String> {
    let c = the_domain(domain)?;
    if !a_name(name) {
        return Err(format!(
            "refused\n  `{name}` is no design's name: a lowercase letter, then lowercase letters, digits and single hyphens\n"
        ));
    }
    let root = c.product.as_str();
    let renamed = |text: &str| -> String {
        text.split(' ')
            .map(|w| match under_root(w, root) {
                Some(rest) => format!("{name}.{rest}"),
                None if w == root => name.to_owned(),
                None => w.to_owned(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut out = format!("define {name} :kind product :domain \"{domain_file}\"");
    if let Some(v) = vs_file {
        out.push_str(&format!(" :vision-and-scope \"{v}\""));
    }
    out.push('\n');
    for x in &c.sources {
        out.push_str(&renamed(&x.said));
        if !x.rests_on.is_empty() {
            out.push_str(&format!(" :rests-on \"{}\"", x.rests_on.join(", ")));
        }
        if let Some(h) = &x.held {
            out.push_str(&format!(" :chosen \"{h}\""));
        }
        out.push('\n');
    }
    Ok(out)
}

/// What a domain rests on, as asked, with the designs made from it in hand
/// (cad-core-085; rulings on cad-core-081, open question 4): the list
/// `listed` gives, and asked a section, one line more for each design whose
/// own part of the V&S that section is (it names the section, or one above
/// it, on its product line), by its root's name and file. `designs` are the
/// designs made from the domain, each by its file as the caller names it;
/// api::brief opens no file. Of a design, or asked anything else, the list
/// as `listed` gives it.
pub fn listed_with_designs(
    report: &Report,
    asking: &Asking,
    designs: &[(&str, &Report)],
) -> Result<String, String> {
    let mut out = listed(report, asking)?;
    let (Some(c), Asking::RestsOn(section)) = (report.concept(), asking) else {
        return Ok(out);
    };
    if !c.domain {
        return Ok(out);
    }
    for (file, r) in designs {
        let Some(d) = r.concept() else {
            continue;
        };
        if let Some(o) = d.own.iter().find(|o| section == *o || under(section, o)) {
            let at = d.made_from.as_ref().map_or(0, |(_, l)| *l);
            out.push_str(&format!(
                "whose own part  {}  {file}: its product's line (line {at}) names {o} as its own (:rests-on); each statement naming no section rests on it\n",
                d.product
            ));
        }
    }
    Ok(out)
}
