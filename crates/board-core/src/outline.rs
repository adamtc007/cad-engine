//! The outline (V&S: The outline; Naming rules; ruled 2026-10-23): the board
//! read out as one tree from the design down to the atoms, every node with
//! its scope path, its kind, its state and the facts the oracle returned.
//! The bill of materials, the feature tree and a parts list are projections
//! of it, never kept beside it.
//!
//! The tree follows the edges the schema says nest ([`EdgeKind::nests`]);
//! what a node is called, whether it opens a scope, its atoms and how its
//! facts read are the domain's ([`Outlines`]). The printer refuses a tree it
//! cannot print unambiguously: two nodes at one path, or a name that holds
//! the qualifying dot or nothing at all. That is the naming rules' check.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::handle::Holds;
use crate::resolution::Resolution;
use crate::schema::{EdgeKind, Fact, Resolved, Schema, Tier};
use crate::table::{Edge, Key};

/// Which end of a nesting edge holds the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nesting {
    /// The edge's `from` holds its `to` (an instance holds its part).
    FromHoldsTo,
    /// The edge's `to` holds its `from` (a feature holds its profile).
    ToHoldsFrom,
}

/// Where a resolution stands (Law 10, Law 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Resolved,
    Ambiguous,
    Lost,
    Pending,
}

impl Standing {
    pub fn name(self) -> &'static str {
        match self {
            Standing::Resolved => "Resolved",
            Standing::Ambiguous => "Ambiguous",
            Standing::Lost => "Lost",
            Standing::Pending => "Pending",
        }
    }
}

impl<T> Resolution<T> {
    pub fn standing(&self) -> Standing {
        match self {
            Resolution::Resolved(_) => Standing::Resolved,
            Resolution::Ambiguous(_) => Standing::Ambiguous,
            Resolution::Lost(_) => Standing::Lost,
            Resolution::Pending(_) => Standing::Pending,
        }
    }
}

/// Whether a node is as the source predicts it, or the oracle has spoken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Predicted,
    Settled,
}

impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Phase::Predicted => "predicted",
            Phase::Settled => "settled",
        }
    }
}

/// A node of the outline: its name in its scope, its kind, whether its
/// children are named inside it (a part's interfaces, a sketch's elements)
/// or beside it (a feature's profile is named in the design), its state,
/// the facts the oracle returned, and what it holds. Its path is given once
/// the whole tree is checked ([`Outline::of`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    name: String,
    kind: String,
    opens: bool,
    /// The node it is, for the reverse lookup and for a node held twice;
    /// `None` for an atom known only by its place.
    id: Option<String>,
    phase: Phase,
    standing: Option<Standing>,
    facts: Vec<(String, String)>,
    children: Vec<Entry>,
    path: String,
    /// A node held a second time: the path it was printed at in full.
    same: Option<String>,
    /// Its children are shown when it is asked for, not in a tree above it.
    collapsed: bool,
    /// The scope it is named in, where that is not the one it is held in
    /// (a sketch made in the design, padded inside a definition's use),
    /// from the root of its board's tree.
    scope: Option<String>,
    /// What it holds is another board's tree (`graft`): a scope its nodes
    /// give from their own root is taken from here.
    grafted: bool,
}

impl Entry {
    /// A node named `name` of `kind`, predicted, holding nothing yet.
    pub fn new(name: impl Into<String>, kind: impl Into<String>) -> Entry {
        Entry {
            name: name.into(),
            kind: kind.into(),
            opens: false,
            id: None,
            phase: Phase::Predicted,
            standing: None,
            facts: Vec::new(),
            children: Vec::new(),
            path: String::new(),
            same: None,
            collapsed: false,
            scope: None,
            grafted: false,
        }
    }

    /// Its children are named inside it.
    pub fn opening(mut self) -> Entry {
        self.opens = true;
        self
    }

    /// Its children are shown when it is asked for: the text of a tree above
    /// it prints its line alone, with how many it holds (a use of a
    /// definition, its expansion beneath).
    pub fn collapsed(mut self) -> Entry {
        self.collapsed = true;
        self
    }

    /// It is named in `scope` (`""` for its board's root), wherever it is held.
    pub fn scoped(mut self, scope: impl Into<String>) -> Entry {
        self.scope = Some(scope.into());
        self
    }

    /// The node it is.
    pub fn of(mut self, id: impl Into<String>) -> Entry {
        self.id = Some(id.into());
        self
    }

    pub fn settled(mut self, settled: bool) -> Entry {
        self.phase = if settled {
            Phase::Settled
        } else {
            Phase::Predicted
        };
        self
    }

    pub fn standing_as(mut self, standing: Option<Standing>) -> Entry {
        self.standing = standing;
        self
    }

    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> Entry {
        self.facts.push((name.into(), value.into()));
        self
    }

    pub fn holding(mut self, children: impl IntoIterator<Item = Entry>) -> Entry {
        self.children.extend(children);
        self
    }

    /// What it holds is `children`, the tree of another board (a part's
    /// own file), their ids taken under `prefix` to keep them apart from
    /// this board's; what it held before (the facts that board's build
    /// recorded of them) gives way.
    pub fn graft(mut self, prefix: &str, children: Vec<Entry>) -> Entry {
        fn under(prefix: &str, mut e: Entry) -> Entry {
            e.id = e.id.map(|id| format!("{prefix}/{id}"));
            e.children = e.children.into_iter().map(|c| under(prefix, c)).collect();
            e
        }
        self.children = children.into_iter().map(|c| under(prefix, c)).collect();
        self.grafted = true;
        self
    }

    /// The tree with every node whose id `own` names grafted with the tree
    /// it gives (`graft`, under the prefix it gives).
    pub fn grafting(mut self, own: &Own<'_>) -> Entry {
        if let Some((prefix, children)) = self.id.as_deref().and_then(own) {
            return self.graft(&prefix, children);
        }
        self.children = self.children.into_iter().map(|c| c.grafting(own)).collect();
        self
    }

    /// The tree with every node `realised` names by id settled, and the
    /// atoms it holds with it: what the oracle realised, where the board
    /// alone cannot tell its prediction from the oracle's fact.
    pub fn settling(mut self, realised: &dyn Fn(&str) -> bool) -> Entry {
        if self.id.as_deref().is_some_and(realised) {
            self.phase = Phase::Settled;
            for c in self.children.iter_mut().filter(|c| c.id.is_none()) {
                c.phase = Phase::Settled;
            }
        }
        self.children = self
            .children
            .into_iter()
            .map(|c| c.settling(realised))
            .collect();
        // a collapsed node has no facts of its own: it stands as what it holds
        if self.collapsed
            && !self.children.is_empty()
            && self.children.iter().all(|c| c.phase == Phase::Settled)
        {
            self.phase = Phase::Settled;
        }
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Its scope path: its name qualified by every scope it is inside.
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn standing(&self) -> Option<Standing> {
        self.standing
    }

    pub fn facts(&self) -> &[(String, String)] {
        &self.facts
    }

    pub fn children(&self) -> &[Entry] {
        &self.children
    }

    /// Held a second time: where it is printed in full.
    pub fn same(&self) -> Option<&str> {
        self.same.as_deref()
    }

    /// The nodes it holds at `path`, itself among them.
    fn find(&self, path: &str) -> Option<&Entry> {
        if self.path == path && self.same.is_none() {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(path))
    }
}

/// For a node's id, the tree another board gives it, and the prefix its
/// ids are taken under.
pub type Own<'a> = dyn Fn(&str) -> Option<(String, Vec<Entry>)> + 'a;

/// Why the printer refused a tree (the naming rules' check).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Collision {
    /// Two nodes answer to one path.
    Path { path: String, kinds: [String; 2] },
    /// A name holds the qualifying dot, so a reader could not split its path.
    Dotted { path: String },
    /// A node with no name.
    Unnamed { kind: String, under: String },
}

impl std::fmt::Display for Collision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Collision::Path { path, kinds } => write!(
                f,
                "two nodes answer to `{path}`: a {} and a {}",
                kinds[0], kinds[1]
            ),
            Collision::Dotted { path } => write!(
                f,
                "`{path}` holds a name with a dot, which is kept for qualification"
            ),
            Collision::Unnamed { kind, under } => {
                write!(f, "a {kind} under `{under}` has no name")
            }
        }
    }
}

/// A checked tree: every node at one path, every path one node.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    root: Entry,
}

impl Outline {
    /// The tree rooted at `root` (the design, named by its file), its paths
    /// given and checked. A node held a second time is printed in full once,
    /// and as a pointer to that place after.
    pub fn of(mut root: Entry) -> Result<Outline, Collision> {
        // the design is settled when everything in it is
        root.phase = if root.children.iter().all(|e| e.phase == Phase::Settled) {
            Phase::Settled
        } else {
            Phase::Predicted
        };
        let mut seen: BTreeMap<String, (Option<String>, String)> = BTreeMap::new();
        let mut first: BTreeMap<String, String> = BTreeMap::new();
        for c in &mut root.children {
            place(c, ("", ""), &root.name, &mut seen, &mut first)?;
        }
        Ok(Outline { root })
    }

    pub fn root(&self) -> &Entry {
        &self.root
    }

    /// The subtree at a scope path; the whole design at `""`.
    pub fn at(&self, path: &str) -> Option<&Entry> {
        if path.is_empty() {
            return Some(&self.root);
        }
        self.root.children.iter().find_map(|c| c.find(path))
    }

    /// Where the node `id` is printed in full: its path (the reverse lookup).
    pub fn path_of(&self, id: &str) -> Option<&str> {
        fn walk<'a>(e: &'a Entry, id: &str) -> Option<&'a str> {
            if e.id.as_deref() == Some(id) && e.same.is_none() {
                return Some(&e.path);
            }
            e.children.iter().find_map(|c| walk(c, id))
        }
        self.root.children.iter().find_map(|c| walk(c, id))
    }

    /// The tree as text: one node a line, indented by depth, with its
    /// path, kind, state and facts.
    pub fn text(&self, path: &str) -> Option<String> {
        // `asked`: the node the text is read from, shown open even if collapsed
        fn line(e: &Entry, depth: usize, asked: bool, out: &mut String) {
            let indent = "  ".repeat(depth);
            let shown = if e.path.is_empty() { &e.name } else { &e.path };
            let _ = write!(out, "{indent}{shown}  {}", e.kind);
            if let Some(same) = &e.same {
                let _ = writeln!(out, "  = {same}");
                return;
            }
            let _ = write!(out, "  {}", e.phase.name());
            if let Some(s) = e.standing {
                let _ = write!(out, " {}", s.name());
            }
            for (k, v) in &e.facts {
                let _ = write!(out, "  {k}={v}");
            }
            if e.collapsed && !asked {
                let _ = writeln!(out, "  [{} inside]", e.children.len());
                return;
            }
            out.push('\n');
            for c in &e.children {
                line(c, depth.saturating_add(1), false, out);
            }
        }
        let e = self.at(path)?;
        let mut out = String::new();
        line(e, 0, true, &mut out);
        Some(out)
    }

    /// The tree as JSON: each node an object with its path, name, kind,
    /// phase, standing (or null), facts (an object) and children; a node
    /// held a second time carries `same` and nothing below it.
    pub fn json(&self, path: &str) -> Option<String> {
        fn node(e: &Entry, out: &mut String) {
            out.push('{');
            let _ = write!(
                out,
                "\"path\":{},\"name\":{},\"kind\":{}",
                quoted(&e.path),
                quoted(&e.name),
                quoted(&e.kind)
            );
            if let Some(same) = &e.same {
                let _ = write!(out, ",\"same\":{}}}", quoted(same));
                return;
            }
            let _ = write!(out, ",\"phase\":{}", quoted(e.phase.name()));
            if e.collapsed {
                out.push_str(",\"collapsed\":true");
            }
            match e.standing {
                Some(s) => {
                    let _ = write!(out, ",\"standing\":{}", quoted(s.name()));
                }
                None => out.push_str(",\"standing\":null"),
            }
            out.push_str(",\"facts\":{");
            for (i, (k, v)) in e.facts.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}:{}", quoted(k), quoted(v));
            }
            out.push_str("},\"children\":[");
            for (i, c) in e.children.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                node(c, out);
            }
            out.push_str("]}");
        }
        let e = self.at(path)?;
        let mut out = String::new();
        node(e, &mut out);
        Some(out)
    }
}

/// A JSON string.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len().saturating_add(2));
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Give `e` and what it holds their paths inside the scope `at` gives (the
/// path of the scope it is held in, `""` for the design's, and of the root
/// of its board's tree, where a node that states its own scope is named
/// from), refusing a collision.
fn place(
    e: &mut Entry,
    at: (&str, &str),
    under: &str,
    seen: &mut BTreeMap<String, (Option<String>, String)>,
    first: &mut BTreeMap<String, String>,
) -> Result<(), Collision> {
    let (scope, root) = at;
    let scope = match e.scope.as_deref() {
        None => scope.to_owned(),
        Some("") => root.to_owned(),
        Some(s) if root.is_empty() => s.to_owned(),
        Some(s) => format!("{root}.{s}"),
    };
    let scope = scope.as_str();
    if e.name.is_empty() {
        return Err(Collision::Unnamed {
            kind: e.kind.clone(),
            under: under.to_owned(),
        });
    }
    e.path = if scope.is_empty() {
        e.name.clone()
    } else {
        format!("{scope}.{}", e.name)
    };
    if e.name.contains('.') {
        return Err(Collision::Dotted {
            path: e.path.clone(),
        });
    }
    if let Some(id) = &e.id
        && let Some(printed) = first.get(id)
    {
        // held a second time: at a path of its own, pointing at the first
        if *printed != e.path {
            e.same = Some(printed.clone());
            e.children.clear();
            e.facts.clear();
            return claim(e, seen);
        }
        // the same node at the same path (a sketch two features take as
        // their profile): printed once
        e.same = Some(printed.clone());
        e.children.clear();
        e.facts.clear();
        return Ok(());
    }
    claim(e, seen)?;
    if let Some(id) = &e.id {
        first.insert(id.clone(), e.path.clone());
    }
    let inner = if e.opens {
        e.path.clone()
    } else {
        scope.to_owned()
    };
    for c in &mut e.children {
        // a grafted board's tree is rooted where it is grafted
        let root = if e.grafted { inner.as_str() } else { root };
        place(c, (&inner, root), &e.path, seen, first)?;
    }
    Ok(())
}

/// The path is `e`'s alone.
fn claim(
    e: &Entry,
    seen: &mut BTreeMap<String, (Option<String>, String)>,
) -> Result<(), Collision> {
    if let Some((id, kind)) = seen.get(&e.path) {
        if id.is_some() && *id == e.id {
            return Ok(());
        }
        return Err(Collision::Path {
            path: e.path.clone(),
            kinds: [kind.clone(), e.kind.clone()],
        });
    }
    seen.insert(e.path.clone(), (e.id.clone(), e.kind.clone()));
    Ok(())
}

/// A domain's board read as its outline: what each node is called, its
/// atoms and the facts it shows. The tree itself (the roots, what each node
/// holds by the nesting edges, its state) is the core's.
pub trait Outlines<S: Schema>: Holds<S> {
    /// The node as the outline names it; `None` for one that is not in the
    /// namespace (a selector, resolved at use and never stored).
    fn member(&self, key: Key<S::Kind>) -> Option<Entry>;

    /// The atoms a node holds that are not rows of the table (a sketch's
    /// elements), in order.
    fn atoms(&self, key: Key<S::Kind>) -> Vec<Entry> {
        let _ = key;
        Vec::new()
    }

    /// The facts the oracle returned on a node, as they read.
    fn shown(&self, key: Key<S::Kind>) -> Vec<(String, String)> {
        self.table()
            .get(key)
            .map(|row| {
                row.facts()
                    .iter()
                    .filter(|f| f.tier() == Tier::Oracle)
                    .map(|f| ("fact".to_owned(), format!("{f:?}")))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Where the node's resolution stands, for one that resolves.
    fn standing(&self, key: Key<S::Kind>) -> Option<Standing> {
        self.table().resolution(key).map(Resolved::standing)
    }

    /// Whether the oracle has spoken on the node: a fact of its tier, or a
    /// resolution.
    fn has_settled(&self, key: Key<S::Kind>) -> bool {
        self.table().get(key).is_some_and(|row| {
            row.resolution().is_some() || row.facts().iter().any(|f| f.tier() == Tier::Oracle)
        })
    }

    /// The design's tree, checked.
    fn outline(&self, design: &str) -> Result<Outline, Collision> {
        Outline::of(self.tree(design))
    }

    /// The design's tree: every node in the namespace that nothing holds,
    /// in the table's order (the order first), each with what it holds.
    fn tree(&self, design: &str) -> Entry {
        let held: BTreeSet<Key<S::Kind>> = self
            .table()
            .all_edges()
            .filter(|e| e.kind().nests().is_some())
            .filter_map(|e| {
                let (holder, child) = ends(e)?;
                self.member(holder).map(|_| child)
            })
            .collect();
        let roots = self
            .table()
            .keys()
            .filter(|k| !held.contains(k))
            .filter_map(|k| entry(self, k, &mut Vec::new()));
        Entry::new(design, "design").holding(roots.collect::<Vec<_>>())
    }
}

/// The entry of one node and all it holds; `None` outside the namespace.
fn entry<S: Schema, B: Outlines<S>>(
    b: &B,
    key: Key<S::Kind>,
    above: &mut Vec<Key<S::Kind>>,
) -> Option<Entry> {
    let e = b.member(key)?;
    if above.contains(&key) {
        // a nesting cycle: the node is shown, not followed again
        return Some(e);
    }
    above.push(key);
    // what it holds by the nesting edges, in edge order, then its atoms
    let held: Vec<Key<S::Kind>> = b
        .table()
        .all_edges()
        .filter_map(|edge| holds(edge, key))
        .collect();
    let children: Vec<Entry> = held
        .into_iter()
        .filter_map(|c| entry(b, c, above))
        .chain(b.atoms(key))
        .collect();
    above.pop();
    Some(
        b.shown(key)
            .into_iter()
            .fold(e, |e, (k, v)| e.fact(k, v))
            .settled(b.has_settled(key))
            .standing_as(b.standing(key))
            .holding(children),
    )
}

/// The two ends of an edge: holder and held.
type Ends<S> = (Key<<S as Schema>::Kind>, Key<<S as Schema>::Kind>);

fn ends<S: Schema>(e: &Edge<S>) -> Option<Ends<S>> {
    match e.kind().nests()? {
        Nesting::FromHoldsTo => Some((e.from(), e.to())),
        Nesting::ToHoldsFrom => Some((e.to(), e.from())),
    }
}

/// What `key` holds by this edge, if it nests and `key` is its holder.
fn holds<S: Schema>(e: &Edge<S>, key: Key<S::Kind>) -> Option<Key<S::Kind>> {
    let (holder, child) = ends(e)?;
    (holder == key).then_some(child)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{Cursor, Ops};
    use crate::toy::{ToyBoard, ToyRef, ToyStep};

    fn board() -> ToyBoard {
        let mut b = ToyBoard::default();
        let a = b.add(ToyStep("base".to_owned())).unwrap();
        b.add(ToyStep("cut".to_owned())).unwrap();
        let r = b.add(ToyRef(a, Cursor::new(1))).unwrap();
        b.set_resolution(r, Resolution::Resolved(1)).unwrap();
        b
    }

    /// The tree from the design: the steps nothing holds, each with what it
    /// holds; every node with its path, kind, state and facts; the reverse
    /// lookup gives a node's path.
    #[test]
    fn the_outline_is_the_tree_of_the_nesting_edges_with_paths_and_states() {
        let mut b = board();
        b.record_fact(crate::toy::StepId(0), crate::toy::Note::Built)
            .unwrap();
        let o = b.outline("toy.design").unwrap();
        let roots: Vec<_> = o.root().children().iter().map(Entry::path).collect();
        assert_eq!(roots, ["base", "cut"]);
        let base = o.at("base").unwrap();
        assert_eq!(base.phase(), Phase::Settled);
        assert_eq!(base.facts(), [("fact".to_owned(), "Built".to_owned())]);
        // a step opens a scope: its reference is named inside it, and its
        // atom inside that
        let r = o.at("base.r0").unwrap();
        assert_eq!(r.standing(), Some(Standing::Resolved));
        assert_eq!(r.children()[0].path(), "base.r0.1");
        assert_eq!(o.at("cut").unwrap().phase(), Phase::Predicted);
        assert_eq!(o.path_of("ref/0"), Some("base.r0"));
        assert_eq!(
            o.text("").unwrap(),
            "toy.design  design  predicted\n\
             \x20 base  step  settled  fact=Built\n\
             \x20   base.r0  ref  settled Resolved\n\
             \x20     base.r0.1  element  predicted\n\
             \x20 cut  step  predicted\n"
        );
        assert_eq!(
            o.json("base.r0").unwrap(),
            "{\"path\":\"base.r0\",\"name\":\"r0\",\"kind\":\"ref\",\"phase\":\"settled\",\
             \"standing\":\"Resolved\",\"facts\":{},\"children\":[{\"path\":\"base.r0.1\",\
             \"name\":\"1\",\"kind\":\"element\",\"phase\":\"predicted\",\"standing\":null,\
             \"facts\":{},\"children\":[]}]}"
        );
        assert_eq!(o.at("nowhere"), None);
    }

    /// Red: two nodes at one path, a dotted name and a nameless node are
    /// refused, naming the path.
    #[test]
    fn the_printer_refuses_a_tree_it_cannot_print_unambiguously() {
        let mut b = board();
        b.add(ToyStep("base".to_owned())).unwrap();
        assert_eq!(
            b.outline("d"),
            Err(Collision::Path {
                path: "base".to_owned(),
                kinds: ["step".to_owned(), "step".to_owned()]
            })
        );
        let mut b = board();
        b.add(ToyStep("a.b".to_owned())).unwrap();
        assert_eq!(
            b.outline("d"),
            Err(Collision::Dotted {
                path: "a.b".to_owned()
            })
        );
        let mut b = board();
        b.add(ToyStep(String::new())).unwrap();
        assert!(matches!(b.outline("d"), Err(Collision::Unnamed { .. })));
    }

    /// A node held twice is printed in full once and pointed at after; a
    /// tree grafted from another board keeps its identities apart.
    #[test]
    fn a_node_held_twice_is_printed_once_and_a_graft_keeps_its_ids() {
        let part = Entry::new("seat", "interface").of("i/0");
        let made = |at: &str| {
            Entry::new(at, "instance")
                .opening()
                .holding([Entry::new("cap", "part")
                    .opening()
                    .of("part/0")
                    .graft("cap.cad", vec![part.clone()])])
        };
        let o = Outline::of(Entry::new("asm", "design").holding([made("c1"), made("c2")])).unwrap();
        assert_eq!(o.at("c1.cap.seat").map(Entry::kind), Some("interface"));
        let c2 = &o.root().children()[1].children()[0];
        assert_eq!(c2.path(), "c2.cap");
        assert_eq!(c2.same(), Some("c1.cap"));
        assert!(c2.children().is_empty());
        assert_eq!(o.path_of("cap.cad/i/0"), Some("c1.cap.seat"));
    }

    /// A collapsed node prints its line alone in a tree above it and opens
    /// when it is asked for; a node that states its scope is named there,
    /// from its board's root (the design, or where its tree is grafted),
    /// wherever it is held.
    #[test]
    fn a_collapsed_node_opens_when_asked_and_a_stated_scope_is_from_the_root() {
        let used = |root: &str| {
            Entry::new("left", "slab")
                .opening()
                .collapsed()
                .holding([Entry::new("top", "pad").holding([Entry::new("b", "sketch").scoped("")])])
                .scoped(root)
        };
        let o = Outline::of(Entry::new("d", "design").holding([used("")])).unwrap();
        assert_eq!(
            o.text("").unwrap(),
            "d  design  predicted\n  left  slab  predicted  [1 inside]\n"
        );
        assert_eq!(
            o.text("left").unwrap(),
            "left  slab  predicted\n  left.top  pad  predicted\n    b  sketch  predicted\n"
        );
        assert!(o.json("").unwrap().contains("\"collapsed\":true"));
        // grafted under an instance, the same tree is named from there
        let o = Outline::of(
            Entry::new("asm", "design").holding([Entry::new("c1", "instance")
                .opening()
                .holding([Entry::new("p", "part").graft("p.cad", vec![used("")])])]),
        )
        .unwrap();
        assert_eq!(o.at("c1.b").map(Entry::kind), Some("sketch"));
        assert_eq!(o.at("c1.left.top").map(Entry::kind), Some("pad"));
    }
}
