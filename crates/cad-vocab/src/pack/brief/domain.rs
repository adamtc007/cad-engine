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

use super::{Bound, Concept, Connection, Draft, Landing, Node, Said, Spacing};
use std::fmt;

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
    /// Each departure, its path and both values.
    departs: Vec<String>,
}

/// A path under its root (`proa.skins.main-hull` → `skins.main-hull`);
/// `None` for the root itself or a path under another root.
fn under_root<'a>(path: &'a str, root: &str) -> Option<&'a str> {
    path.strip_prefix(root)?.strip_prefix('.')
}

/// A kind of the brief by its path under the root: a node of its tree or
/// one of its connections.
enum Kind<'a> {
    Node(&'a Node),
    Connection(&'a Connection),
}

/// Each kind of a concept, in the report's order (the tree, then the
/// connections), by its path under the root.
fn kinds(c: &Concept) -> Vec<(&str, Kind<'_>)> {
    let root = c.product.as_str();
    c.nodes
        .iter()
        .filter_map(|n| under_root(&n.path, root).map(|p| (p, Kind::Node(n))))
        .chain(
            c.connections
                .iter()
                .filter_map(|k| under_root(&k.name, root).map(|p| (p, Kind::Connection(k)))),
        )
        .collect()
}

/// The design beside its domain, compared by path under the root.
pub(super) fn compared(design: &Concept, domain: &Concept, file: &str) -> Section {
    let mine = kinds(design);
    let theirs = kinds(domain);
    let root = design.product.as_str();
    let at = |p: &str| format!("{root}.{p}");
    let mut s = Section {
        name: domain.product.clone(),
        file: file.to_owned(),
        total: theirs.len(),
        here: 0,
        left_out: Vec::new(),
        own: Vec::new(),
        departs: Vec::new(),
    };
    for (p, d) in &theirs {
        let Some((_, x)) = mine.iter().find(|(q, _)| q == p) else {
            s.left_out.push(at(p));
            continue;
        };
        s.here = s.here.saturating_add(1);
        let said = match (d, x) {
            (Kind::Node(d), Kind::Node(x)) => node_departs(d, x),
            (Kind::Connection(d), Kind::Connection(x)) => connection_departs(d, x, design, domain),
            (Kind::Node(d), Kind::Connection(_)) => {
                vec![format!("the domain's is {}; here, a connection", a(d.kind))]
            }
            (Kind::Connection(_), Kind::Node(x)) => {
                vec![format!("the domain's is a connection; here, {}", a(x.kind))]
            }
        };
        s.departs
            .extend(said.into_iter().map(|w| format!("{}: {w}", at(p))));
    }
    for (p, _) in &mine {
        if !theirs.iter().any(|(q, _)| q == p) {
            s.own.push(at(p));
        }
    }
    s.departs.extend(limits_depart(design, domain));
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
fn node_departs(d: &Node, x: &Node) -> Vec<String> {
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
        // the movement it permits: left out is rigid
        let moves = |m: &Option<super::Movement>| m.as_ref().map(ToString::to_string);
        if moves(&di.movement) != moves(&xi.movement) {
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
    let mut states: Vec<Option<&str>> = vec![None];
    for k in [d, x] {
        for (w, s) in &k.exceptions {
            if !s.position && !states.contains(&Some(w.as_str())) {
                states.push(Some(w.as_str()));
            }
        }
    }
    for state in states {
        let when = state.map_or_else(|| "in every state".to_owned(), |w| format!("when {w}"));
        let Some(theirs) = line_in(d, state).and_then(holds) else {
            continue;
        };
        let here = line_in(x, state)
            .map_or_else(|| Some("not said".to_owned()), holds)
            .unwrap_or_else(|| "turned ? deg".to_owned());
        if theirs != here {
            out.push(format!(
                "the domain's is {theirs} {when}; here, {here} {when}"
            ));
        }
        if let (Some(l), Some(m)) = (d.landing_in(state), x.landing_in(state))
            && lands_apart(l, m)
        {
            out.push(format!("the domain's lands {l} {when}; here, {m} {when}"));
        }
    }
    out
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

/// Each limit both have, by its measure under the root, its state and its
/// bound, whose bound the domain states and the design states otherwise.
fn limits_depart(design: &Concept, domain: &Concept) -> Vec<String> {
    let (droot, xroot) = (domain.product.as_str(), design.product.as_str());
    let key = |l: &Draft, root: &str| {
        (
            under_root(&l.subject, root).map(str::to_owned),
            l.when.clone(),
            l.bound.map(|(b, _)| b),
        )
    };
    let mut out = Vec::new();
    for d in &domain.limits {
        let Some((b, Some(theirs))) = d.bound else {
            continue;
        };
        let Some(x) = design
            .limits
            .iter()
            .find(|x| key(x, xroot) == key(d, droot))
        else {
            continue;
        };
        let here = x.bound.and_then(|(_, v)| v);
        if here.is_some_and(|h| (h - theirs).abs() < f64::EPSILON) {
            continue;
        }
        let how = match b {
            Bound::AtMost => "at most",
            Bound::AtLeast => "at least",
        };
        let when = d
            .when
            .as_ref()
            .map(|w| format!(" when {w}"))
            .unwrap_or_default();
        out.push(format!(
            "{}: the domain's is {how} {theirs} mm{when}; here, {how} {}{when}",
            x.subject,
            figure(here)
        ));
    }
    out
}

impl fmt::Display for Section {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "domain  {} ({}): ", self.name, self.file)?;
        if self.left_out.is_empty() && self.own.is_empty() && self.departs.is_empty() {
            return writeln!(f, "every kind here; nothing departs");
        }
        let (n, kinds) = (
            self.departs.len(),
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
        for d in &self.departs {
            writeln!(f, "  departs    {d}")?;
        }
        Ok(())
    }
}
