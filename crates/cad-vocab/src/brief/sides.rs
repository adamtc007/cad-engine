//! The other side has to match (T9.2, cad-core-071; answer 3 of
//! cad-core-069; the owner, 2026-12-15: "an interface has a matching 'other
//! side' … they have to match"). The two sides of every click are held to
//! each other, in this order: kind, where both say what they offer, by the
//! board's mate table; footprint, each side's two extents in the plane of the
//! face it sits on, as each stands after the click; how many, each side's
//! count for every copy of its part; the movement each permits, as it stands;
//! what crosses. Each line of the click (every state, each `:when`, each
//! carrier's) allows no movement its sides do not; rigid or released always
//! may. A `?`, or a kind not said, leaves that part open: matched so far.
//!
//! A report, never a refusal (rulings on cad-core-069, open question 2): the
//! click still places what it can. The interfaces no connection joins, and
//! the sides left over where a click's counts differ, are said once each:
//! no other side, which is not a gap and does not change where the design
//! stands (ruled on cad-core-069, open question 1). A side joined only in
//! an alternative set aside has no other side either, set aside not being in
//! the design, and its line names the alternative that would have joined it
//! (rulings on cad-core-071, open question 4; cad-core-085).

use super::{Concept, Connection, Holding, Mark, Node, Said, parent_of, under};
use cad_board::api::assembly::{InterfaceKind, Motion};

/// Two figures within this, in mm, are the same size (the brief's 0.001).
const TOLERANCE: f64 = 0.001;

/// The axes by name, 0 x, 1 y, 2 z.
const AXES: [&str; 3] = ["x", "y", "z"];

/// A side as the match reads it: its node, and its part's.
struct Side<'a> {
    node: &'a Node,
    part: Option<&'a Node>,
}

impl<'a> Side<'a> {
    fn of(c: &'a Concept, path: &str) -> Option<Side<'a>> {
        let node = c.nodes.iter().find(|n| n.path == path)?;
        let part = c.nodes.iter().find(|n| n.path == parent_of(path));
        Some(Side { node, part })
    }

    fn path(&self) -> &str {
        &self.node.path
    }

    /// How many copies its part has: `None` where written `?`.
    fn parts(&self) -> Option<u32> {
        match self.part.and_then(|p| p.off) {
            None => Some(1),
            Some(off) => off,
        }
    }

    /// Its count, once for each copy of its part: `None` where either is
    /// `?`.
    fn count(&self) -> Option<u32> {
        let own = match self.node.off {
            None => Some(1),
            Some(off) => off,
        }?;
        own.checked_mul(self.parts()?)
    }

    /// What it offers, where said.
    fn offers(&self) -> Option<InterfaceKind> {
        self.node
            .interface
            .as_ref()
            .and_then(|x| x.offers)
            .and_then(InterfaceKind::parse)
    }

    /// The movement it permits, its axis as it stands turned by `axes` (the
    /// click's turn, its own axis `i` along the frame's axis `j` where
    /// `axes[j] == i`): `None` where rigid.
    fn movement(&self, axes: [usize; 3]) -> Option<String> {
        let m = self.node.interface.as_ref()?.movement.as_ref()?;
        Some(match &m.about {
            Some(about) => {
                let own = AXES.iter().position(|a| a == about);
                let stands = own
                    .and_then(|i| axes.iter().position(|j| *j == i))
                    .and_then(|j| AXES.get(j))
                    .map_or(about.as_str(), |a| *a);
                format!("{} about {stands}", m.allows)
            }
            None => m.allows.clone(),
        })
    }

    fn crosses(&self) -> &[String] {
        self.node
            .interface
            .as_ref()
            .map_or(&[], |x| x.crosses.as_slice())
    }

    /// The label of its copy `i` (counted from 0), as the boxes label it:
    /// its part's copy, then its own.
    fn label(&self, i: u32) -> String {
        let own = match self.node.off {
            Some(Some(n)) => n,
            Some(None) | None => 1,
        }
        .max(1);
        let (p, j) = (
            i.checked_div(own).unwrap_or_default(),
            i.checked_rem(own).unwrap_or_default(),
        );
        let part = parent_of(&self.node.path);
        let part = match self.parts() {
            Some(m) if m > 1 => format!("{part}[{}]", p.saturating_add(1)),
            Some(_) | None => part.to_owned(),
        };
        let name = self.node.path.rsplit('.').next().unwrap_or_default();
        if own > 1 {
            format!("{part}.{name}[{}]", j.saturating_add(1))
        } else {
            format!("{part}.{name}")
        }
    }

    /// Its footprint: its two extents along the frame's axes other than
    /// `square` (the axis of the face the two meet on), as it stands turned
    /// by `axes`; `Err` with why where it has none to compare.
    fn footprint(&self, axes: [usize; 3], square: usize) -> Result<[f64; 2], String> {
        let Some(e) = self.node.envelope else {
            return Err(format!("the size of `{}` is not said", self.path()));
        };
        let stands = axes.map(|i| e.get(i).copied().flatten());
        let mut plane = (0..3)
            .filter(|a| *a != square)
            .map(|a| stands.get(a).copied().flatten());
        match (plane.next().flatten(), plane.next().flatten()) {
            (Some(u), Some(v)) => Ok([u, v]),
            (_, _) => Err(format!("the size of `{}` is `?`", self.path())),
        }
    }
}

/// A figure as the report writes it.
fn mm(x: f64) -> String {
    format!("{} mm", (x * 1000.0).round() / 1000.0 + 0.0)
}

/// What crosses, as said: `load crosses`, `load and power cross`.
fn crossing(what: &[String]) -> String {
    match what {
        [] => "nothing crosses".to_owned(),
        [one] => format!("{one} crosses"),
        many => format!("{} cross", many.join(" and ")),
    }
}

/// What a pairing leaves by the table, about its own axis (cad-core-101
/// S7): the match line's reading in a brief that states a joint.
fn table_reading(leaves: &[Motion]) -> String {
    if leaves.len() >= 4 {
        return "by the table leaves all six".to_owned();
    }
    let said: Vec<&str> = leaves
        .iter()
        .map(|m| match m {
            Motion::TurnAbout => "the turn about its axis",
            Motion::SlideAlong => "the slide along it",
            Motion::TurnsAcross => "the turns across it",
            Motion::SlidesAcross => "the slides across it",
            Motion::Screw => "the turn and the slide along its axis as one",
        })
        .collect();
    match said.as_slice() {
        [] => "by the table leaves nothing".to_owned(),
        [one] => format!("by the table leaves {one}"),
        [init @ .., last] => format!("by the table leaves {} and {last}", init.join(", ")),
    }
}

/// A kind with its article, as a drawing office says it.
fn article(kind: InterfaceKind) -> String {
    let name = kind.name().replace('-', " ");
    if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
        format!("an {name}")
    } else {
        format!("a {name}")
    }
}

/// The second line of a click's entry under `connections`: matched;
/// matched so far, and what is open; or do not match, each difference
/// named, the coming side's first, then the host's. `None` for a
/// connection between two parts or assemblies.
pub(super) fn matched(c: &Concept, k: &Connection) -> Option<String> {
    let (from, to) = k.sides.as_ref()?;
    let (a, b) = (Side::of(c, from)?, Side::of(c, to)?);
    let mut same: Vec<String> = Vec::new();
    let mut differ: Vec<String> = Vec::new();
    let mut open: Vec<String> = Vec::new();
    // kind, where both say what they offer
    match (a.offers(), b.offers()) {
        (Some(x), Some(y)) => match x.mates_with(y) {
            Some(m) => same.push(m.name().replace('-', " ")),
            None => differ.push(format!("{} and {} make no pair", article(x), article(y))),
        },
        (None, _) => open.push(format!("`{from}` does not say what it offers")),
        (Some(_), None) => open.push(format!("`{to}` does not say what it offers")),
    }
    // the footprint, in the plane of the host side's face, the coming side
    // turned as the click turns it
    let turn = k.turn_in(None);
    // its own face, else the one every carrier gives; where both are said
    // and differ, the carrier's governs and both are named (finding 4 of
    // cad-core-096, as ruled)
    let own = b.node.interface.as_ref().and_then(|x| x.on);
    let carrying = c.carrying(to);
    let governs = carrying
        .iter()
        .find_map(|(part, f)| f.map(|f| (*part, f)))
        .filter(|_| own.is_some() || c.carried_face(to).is_some());
    let mut both: Option<String> = None;
    if let (Some(f), Some((part, g))) = (own, governs)
        && f != g
    {
        both = Some(format!(
            "`{to}` says it sits on its part's {}, and `{part}` carries it on its {}, which governs",
            f.name(),
            g.name()
        ));
    }
    let square = governs.map(|(_, g)| g).or(own).map(super::Face::axis);
    match (turn.filter(|t| t.open()), square) {
        (Some(_), _) => open.push(format!("how far `{}` is turned is `?`", k.name)),
        (None, None) => open.push(format!("where `{to}` sits on its part is not said")),
        (None, Some(square)) => {
            let axes = turn.map_or([0, 1, 2], super::Turn::axes);
            match (a.footprint(axes, square), b.footprint([0, 1, 2], square)) {
                (Err(why), _) | (_, Err(why)) => open.push(why),
                (Ok([au, av]), Ok([bu, bv])) => {
                    if (au - bu).abs() <= TOLERANCE && (av - bv).abs() <= TOLERANCE {
                        same.push(format!("{} by {}", mm(au), mm(av)));
                    } else {
                        differ.push(format!(
                            "{} by {} to {} by {}",
                            mm(au),
                            mm(av),
                            mm(bu),
                            mm(bv)
                        ));
                    }
                }
            }
        }
    }
    // how many
    match (a.count(), b.count()) {
        (Some(x), Some(y)) if x == y => same.push(format!("{x} to {y}")),
        (Some(x), Some(y)) => differ.push(format!("{x} off to {y}")),
        (None, _) => open.push(format!("how many `{from}` is is `?`")),
        (Some(_), None) => open.push(format!("how many `{to}` is is `?`")),
    }
    // the movement each permits, as it stands
    let axes = turn
        .filter(|t| !t.open())
        .map_or([0, 1, 2], super::Turn::axes);
    let (ma, mb) = (a.movement(axes), b.movement([0, 1, 2]));
    let said = |m: &Option<String>| m.clone().unwrap_or_else(|| "rigid".to_owned());
    // a brief that states a joint reads the pair by the table, not by the
    // old word, where neither side says it (cad-core-101 S7)
    let table = a
        .offers()
        .zip(b.offers())
        .and_then(|(x, y)| x.mates_with(y))
        .filter(|_| !c.joints.is_empty() && ma.is_none() && mb.is_none());
    if let Some(m) = table {
        same.push(table_reading(m.freedoms().leaves()));
    } else if ma == mb {
        same.push(said(&ma));
    } else {
        differ.push(format!("{} to {}", said(&ma), said(&mb)));
    }
    // each line of the click allows nothing its sides do not
    let allows = |m: &Option<String>| m.clone().unwrap_or_else(|| "none".to_owned());
    for (when, line) in lines(k) {
        let Some(m) = line.movement.as_ref().filter(|_| !line.released) else {
            continue;
        };
        let m = m.to_string();
        if ma.as_deref() == Some(m.as_str()) && mb.as_deref() == Some(m.as_str()) {
            continue;
        }
        let sides = if ma == mb {
            format!("its sides allow {}", allows(&ma))
        } else {
            format!("`{from}` allows {} and `{to}` {}", allows(&ma), allows(&mb))
        };
        differ.push(format!("{when} it allows {m}, {sides}"));
    }
    // what crosses
    let mut xa: Vec<&str> = a.crosses().iter().map(String::as_str).collect();
    let mut xb: Vec<&str> = b.crosses().iter().map(String::as_str).collect();
    xa.sort_unstable();
    xb.sort_unstable();
    if xa == xb {
        same.push(crossing(a.crosses()));
    } else {
        differ.push(format!(
            "{} `{from}`, {} `{to}`",
            crossing(a.crosses()),
            crossing(b.crosses())
        ));
    }
    let mut open = if open.is_empty() {
        String::new()
    } else {
        format!("; open: {}", open.join("; "))
    };
    if let Some(both) = both {
        open.push_str(&format!("; {both}"));
    }
    Some(if !differ.is_empty() {
        format!("do not match: {}{open}", differ.join("; "))
    } else if open.is_empty() {
        format!("matched: {}", same.join(", "))
    } else {
        format!("matched so far: {}{open}", same.join(", "))
    })
}

/// Each line of a click that says a movement, with when it holds: in
/// every state, when a state; a carrier's as its own.
fn lines(k: &Connection) -> Vec<(String, &Said)> {
    let mut out: Vec<(String, &Said)> = Vec::new();
    let carried = k
        .carriers
        .iter()
        .map(|x| (x.every.as_ref(), x.exceptions.as_slice()));
    for (every, exceptions) in
        std::iter::once((k.every.as_ref(), k.exceptions.as_slice())).chain(carried)
    {
        out.extend(every.map(|s| ("in every state".to_owned(), s)));
        out.extend(exceptions.iter().map(|(w, s)| (format!("when {w}"), s)));
    }
    out
}

/// The lines `no other side`, after the clicks: one for each interface no
/// connection joins in any state, or joined only in an alternative set aside
/// (named), then one for each side a click leaves
/// over where its two counts differ, by its copy's label.
pub(super) fn unjoined(c: &Concept) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for n in c
        .nodes
        .iter()
        .filter(|n| n.kind == "interface" && c.holding(&n.path) != Holding::SetAside)
    {
        let joining: Vec<&Connection> = c
            .connections
            .iter()
            .filter(|k| {
                k.sides
                    .as_ref()
                    .is_some_and(|(a, b)| *a == n.path || *b == n.path)
            })
            .collect();
        if joining.iter().any(|k| k.holding != Holding::SetAside) {
            continue;
        }
        let Some(side) = Side::of(c, &n.path) else {
            continue;
        };
        let off = side
            .count()
            .map_or_else(|| "? off".to_owned(), |x| format!("{x} off"));
        // joined only in an alternative set aside (cad-core-085; rulings on
        // cad-core-071, open question 4): set aside is not in the design,
        // so the side has no other side; the line says which would have
        // joined it
        let would = set_aside_joining(c, &joining);
        let why = match would.as_slice() {
            [] => "no connection joins it".to_owned(),
            [one] => format!("joined only in `{one}`, which is set aside"),
            many => format!(
                "joined only in {}, which are set aside",
                many.iter()
                    .map(|a| format!("`{a}`"))
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
        };
        out.push(format!(
            "{}: on `{}`, {off}; {why}",
            n.path,
            parent_of(&n.path)
        ));
    }
    for k in c
        .connections
        .iter()
        .filter(|k| k.holding != Holding::SetAside)
    {
        let Some((from, to)) = &k.sides else {
            continue;
        };
        let (Some(a), Some(b)) = (Side::of(c, from), Side::of(c, to)) else {
            continue;
        };
        let (Some(x), Some(y)) = (a.count(), b.count()) else {
            continue;
        };
        let (more, many) = if x > y { (&a, x) } else { (&b, y) };
        let paired = x.min(y);
        for i in paired..many {
            let label = more.label(i);
            let part = label.rsplit_once('.').map_or("", |(p, _)| p).to_owned();
            out.push(format!(
                "{label}: on `{part}`; left over, `{}` pairs {paired} of {many}",
                k.name
            ));
        }
    }
    out
}

/// The alternatives set aside that the clicks `joining` lie in, each once,
/// in the tree's order: those that would have joined a side.
fn set_aside_joining<'a>(c: &'a Concept, joining: &[&Connection]) -> Vec<&'a str> {
    c.nodes
        .iter()
        .filter(|n| n.mark == Some(Mark::SetAside))
        .filter(|n| {
            joining.iter().any(|k| {
                k.sides.as_ref().is_some_and(|(a, b)| {
                    under(a, &n.path) || under(b, &n.path) || *a == n.path || *b == n.path
                })
            })
        })
        .map(|n| n.path.as_str())
        .collect()
}

/// What `realise` reads of a side (cad-core-071; answer 7 of cad-core-069):
/// how many it is in all (`None` where a figure is `?`), what it offers, and
/// the label of each of its copies, counted from 0, as the boxes label them.
pub(super) struct Reading<'a>(Side<'a>);

impl<'a> Reading<'a> {
    pub(super) fn of(c: &'a Concept, path: &str) -> Option<Reading<'a>> {
        Side::of(c, path)
            .filter(|s| s.node.kind == "interface")
            .map(Reading)
    }

    pub(super) fn count(&self) -> Option<u32> {
        self.0.count()
    }

    pub(super) fn offers(&self) -> Option<InterfaceKind> {
        self.0.offers()
    }

    pub(super) fn label(&self, i: u32) -> String {
        self.0.label(i)
    }
}
