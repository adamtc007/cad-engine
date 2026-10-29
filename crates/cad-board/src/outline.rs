//! The design's outline (V&S: The outline; Naming rules; ruled 2026-10-23):
//! what each node of the board is called in it, the atoms a sketch holds,
//! and the facts each shows. The tree, its paths and the naming rules'
//! check are `board-core`'s.
//!
//! In the namespace: the history (sketches and features), datums,
//! interfaces, parts, instances, mates, choice points and the drawing's
//! nodes, each by the name the source gave it. Not in it: references
//! (selectors, resolved at use and never stored) and exports (an action on
//! a file, named by its path). A sketch's elements are its atoms, named by
//! their place in it (`outline.1`), from the profiles it holds; a part's
//! interfaces, as its own build recorded them, are the atoms of a part made
//! in a file of its own, until the engine grafts that file's own outline in
//! their place.

use board_core::api::{Entry, Handle, Ops, Outlines};

use crate::board::{Board, FeatureState, NodeId};
use crate::delta::ProfileShape;
use crate::select::{ElementSet, RefId};
use crate::table::{Cad, Fact, HistoryNode, Key, Record};
use crate::topology::ElementName;

/// A point or a direction as the outline prints it: to the micron, no `-0`.
fn triple(a: crate::topology::Vec3) -> String {
    let one = |c: f64| {
        let r = (c * 1e6).round() / 1e6;
        if r == 0.0 {
            "0".to_owned()
        } else {
            r.to_string()
        }
    };
    format!("{},{},{}", one(a[0]), one(a[1]), one(a[2]))
}

/// A node's identity in the outline: its kind and its place.
pub(crate) fn id_of(key: Key) -> String {
    match key {
        Key::Ordered(i) => format!("history/{i}"),
        Key::Node(kind, i) => format!("{kind:?}/{i}"),
    }
}

/// How an element set reads: the feature whose shape it is of, its names.
/// A sketch's elements as the outline's atoms, in place order: each by its
/// name in the sketch's scope, the instances a repeat made held by their set
/// (`lobe` holds `1` … `5`, read `bore.lobe.3`).
fn element_atoms(elements: &[&crate::element::SketchElement]) -> Vec<Entry> {
    let atom = |e: &crate::element::SketchElement, name: String| {
        Entry::new(name, e.kind().name()).fact("profile", e.profile().to_string())
    };
    // each element alone, or the set it is in, in the order first met
    let mut groups: Vec<(Option<String>, Vec<Entry>)> = Vec::new();
    for e in elements {
        match e.set() {
            Some((set, index)) => {
                let member = atom(e, index.to_string());
                match groups.iter_mut().find(|(s, _)| s.as_deref() == Some(set)) {
                    Some((_, members)) => members.push(member),
                    None => groups.push((Some(set.to_owned()), vec![member])),
                }
            }
            None => groups.push((None, vec![atom(e, e.label())])),
        }
    }
    groups
        .into_iter()
        .flat_map(|(set, members)| match set {
            Some(name) => {
                let kind = members.first().map_or("element", Entry::kind).to_owned();
                let n = members.len();
                vec![
                    Entry::new(name, kind)
                        .opening()
                        .fact("instances", n.to_string())
                        .holding(members),
                ]
            }
            None => members,
        })
        .collect()
}

fn elements(board: &Board, set: &ElementSet) -> String {
    let names: Vec<&str> = set.names().iter().map(ElementName::as_str).collect();
    format!(
        "{}:{}",
        board.label(set.base()).unwrap_or("?"),
        names.join(",")
    )
}

impl Board {
    /// The design's tree, each part made in a file of its own holding that
    /// file's own tree (`own(file)`, the children of its root) in place of
    /// the interfaces its build recorded: the taxonomy across files, from
    /// the assembly down to each part's sketch elements.
    ///
    /// A sketch or feature is settled where `realised(label)` says the
    /// kernel ran it: what the board holds for it is its prediction or the
    /// kernel's fact, and the board alone cannot tell which.
    pub fn tree_with(
        &self,
        design: &str,
        own: &dyn Fn(&str) -> Option<Vec<Entry>>,
        realised: &dyn Fn(&str) -> bool,
    ) -> Entry {
        let ran: Vec<String> = self
            .history()
            .filter(|(_, n)| realised(n.name()))
            .map(|(id, _)| id_of(id.key()))
            .collect();
        let files: Vec<(String, String)> = self
            .iter::<crate::board::PartId>()
            .into_iter()
            .filter_map(|p| match self.get(p)?.source() {
                crate::assembly::PartSource::Made { file, .. } => {
                    Some((id_of(p.key()), file.clone()))
                }
                crate::assembly::PartSource::Tbd { .. } => None,
            })
            .collect();
        Outlines::tree(self, design)
            .settling(&|id| ran.iter().any(|r| r == id))
            .grafting(&|id| {
                let (_, file) = files.iter().find(|(i, _)| i == id)?;
                own(file).map(|children| (file.clone(), children))
            })
    }

    /// The reference an outline node resolves through, for one that does.
    /// An interface's own resolution, at the finished piece, once it has one.
    fn finished(
        &self,
        key: Key,
    ) -> Option<&crate::reference::Resolution<crate::select::ElementSet>> {
        match self.table.get(key)?.record() {
            Record::Interface(_) => match self.table.resolution(key)? {
                crate::table::Resolved::Elements(r) => Some(r),
                crate::table::Resolved::Frame(_) | crate::table::Resolved::InView(_) => None,
            },
            Record::History(_)
            | Record::Reference(_)
            | Record::Datum(_)
            | Record::Sheet(_)
            | Record::ViewGroup(_)
            | Record::View(_)
            | Record::Dimension(_)
            | Record::Export(_)
            | Record::Part(_)
            | Record::Instance(_)
            | Record::Mate(_)
            | Record::Choice(_)
            | Record::Bom(_)
            | Record::Balloon(_)
            | Record::BomTable(_)
            | Record::Mark(_)
            | Record::Expansion(_)
            | Record::Adopted(_) => None,
        }
    }

    fn reference_of(&self, key: Key) -> Option<RefId> {
        match self.table.get(key)?.record() {
            Record::Interface(i) => Some(i.reference),
            Record::Adopted(a) => Some(a.reference),
            Record::Datum(d) => d.from,
            Record::History(_)
            | Record::Reference(_)
            | Record::Sheet(_)
            | Record::ViewGroup(_)
            | Record::View(_)
            | Record::Dimension(_)
            | Record::Export(_)
            | Record::Part(_)
            | Record::Instance(_)
            | Record::Mate(_)
            | Record::Choice(_)
            | Record::Bom(_)
            | Record::Balloon(_)
            | Record::BomTable(_)
            | Record::Mark(_)
            | Record::Expansion(_) => None,
        }
    }

    /// The outline's node a kernel element is located at (the reverse
    /// lookup): a named node whose resolution holds element `name` of the
    /// shape of `base`, else the feature of whose shape it is an element
    /// (provenance stated as a location; a face no name holds is known by
    /// the shape it is in, not by a name of its own, until sketch elements
    /// carry identity, T4.2).
    pub fn locate(&self, base: NodeId, name: &ElementName) -> String {
        self.table
            .keys()
            .find(|k| {
                self.reference_of(*k)
                    .and_then(|r| self.resolution(r))
                    .is_some_and(|res| {
                        matches!(res, crate::reference::Resolution::Resolved(set)
                            if set.base() == base && set.names().contains(name))
                    })
            })
            .map_or_else(|| id_of(base.key()), id_of)
    }
}

impl Outlines<Cad> for Board {
    fn member(&self, key: Key) -> Option<Entry> {
        // a node made in a definition's expansion is named in its use's scope
        let named = |name: &str, kind: &str| {
            let local = self.local(name).map_or(name, |(_, n)| n);
            Some(Entry::new(local, kind).of(id_of(key)))
        };
        // the history and the uses are named in the design or a use, where
        // they were made, wherever they are held (a sketch made outside a
        // use and padded inside it is the design's)
        let made = |name: &str, kind: &str| {
            let scope = self.local(name).map(|(s, _)| s).unwrap_or_default();
            named(name, kind).map(|e| e.scoped(scope))
        };
        match self.table.get(key)?.record() {
            Record::History(HistoryNode::Sketch { name, .. }) => {
                made(name, "sketch").map(Entry::opening)
            }
            // an import holds the names adopted for its faces, named in it
            Record::History(HistoryNode::Feature {
                name,
                kind: crate::kinds::FeatureKind::Import,
            }) => made(name, "import").map(Entry::opening),
            Record::History(HistoryNode::Feature { name, kind }) => {
                made(name, &format!("{kind:?}").to_lowercase())
            }
            Record::Datum(d) => named(d.name(), "datum"),
            Record::Interface(i) => named(i.name(), "interface"),
            Record::Sheet(s) => named(s.name(), "sheet"),
            Record::ViewGroup(g) => named(g.name(), "view-group").map(Entry::opening),
            // a group's view is named in the group: `housing-views.front`
            Record::View(v) => {
                let name = v
                    .group
                    .and_then(|(g, _)| self.get(g))
                    .and_then(|g| v.name().strip_prefix(&format!("{}.", g.name())))
                    .unwrap_or(v.name());
                named(name, "view")
            }
            Record::Dimension(d) => named(d.name(), "dimension"),
            // a part is transparent in its instance's scope: what it holds
            // is named in the instance's (`cap-1.seat`, as the language
            // writes `cap-1 interface seat`; cad-core-001 ruling 3); a part
            // no instance holds opens a scope of its own
            Record::Part(p) => {
                let held = self
                    .table
                    .edges(crate::kinds::EdgeKind::InstanceOf)
                    .any(|e| e.to() == key);
                named(p.name(), "part").map(|e| if held { e } else { e.opening() })
            }
            Record::Instance(i) => named(i.name(), "instance").map(Entry::opening),
            Record::Mate(m) => named(m.name(), "mate"),
            Record::Bom(b) => named(b.name(), "bom"),
            Record::Balloon(b) => named(b.name(), "balloon"),
            Record::BomTable(t) => named(t.name(), "bom-table"),
            Record::Mark(m) => named(m.name(), m.kind().word()),
            // a use of a definition: of its word, what it made inside it, shut
            // until it is asked for
            Record::Expansion(e) => made(e.name(), e.word()).map(|e| e.opening().collapsed()),
            // a name adopted for an import's faces is the import's: `cap.od` is `od` in it
            Record::Adopted(a) => {
                let local = self
                    .label(a.import)
                    .and_then(|i| a.name().strip_prefix(i))
                    .and_then(|n| n.strip_prefix('.'))
                    .unwrap_or(a.name());
                Some(Entry::new(local, "adopted").of(id_of(key)))
            }
            // a choice point is its step's, and shows on it
            Record::Reference(_) | Record::Export(_) | Record::Choice(_) => None,
        }
    }

    /// A sketch's elements, from its profiles: a polygon's sides, a circle;
    /// a made part's interfaces, as its own build recorded them.
    fn atoms(&self, key: Key) -> Vec<Entry> {
        let Some(row) = self.table.get(key) else {
            return Vec::new();
        };
        match row.record() {
            Record::History(HistoryNode::Sketch { .. }) => {
                let elements: Vec<&crate::element::SketchElement> = row
                    .facts()
                    .iter()
                    .filter_map(|f| {
                        if let Fact::Element(e) = f {
                            Some(e)
                        } else {
                            None
                        }
                    })
                    .collect();
                if !elements.is_empty() {
                    return element_atoms(&elements);
                }
                let mut out = Vec::new();
                let profiles = row.facts().iter().filter_map(|f| {
                    if let Fact::Profile(shape, _) = f {
                        Some(shape)
                    } else {
                        None
                    }
                });
                for (p, shape) in profiles.enumerate() {
                    let (kind, n) = match shape {
                        ProfileShape::Polygon { sides } => ("line", *sides),
                        ProfileShape::Circle => ("circle", 1),
                    };
                    for _ in 0..n {
                        let place = out.len().saturating_add(1);
                        out.push(
                            Entry::new(place.to_string(), kind)
                                .fact("profile", p.saturating_add(1).to_string()),
                        );
                    }
                }
                out
            }
            Record::Part(part) => match part.source() {
                crate::assembly::PartSource::Made {
                    facts: Some(facts), ..
                } => facts
                    .interfaces
                    .iter()
                    .map(|i| {
                        let e = Entry::new(i.name.clone(), "interface")
                            .fact("kind", i.kind.name())
                            .settled(i.geometry.is_some());
                        match i.nominal {
                            Some(n) => e.fact("nominal", format!("Ø{n}")),
                            None => e,
                        }
                    })
                    .collect(),
                crate::assembly::PartSource::Made { facts: None, .. }
                | crate::assembly::PartSource::Tbd { .. } => Vec::new(),
            },
            Record::History(HistoryNode::Feature { .. })
            | Record::Reference(_)
            | Record::Datum(_)
            | Record::Interface(_)
            | Record::Sheet(_)
            | Record::ViewGroup(_)
            | Record::View(_)
            | Record::Dimension(_)
            | Record::Export(_)
            | Record::Instance(_)
            | Record::Mate(_)
            | Record::Choice(_)
            | Record::Bom(_)
            | Record::Balloon(_)
            | Record::BomTable(_)
            | Record::Mark(_)
            | Record::Expansion(_)
            | Record::Adopted(_) => Vec::new(),
        }
    }

    /// What the kernel, the solvers and the source's own declarations say
    /// of a node, by name.
    fn shown(&self, key: Key) -> Vec<(String, String)> {
        let Some(row) = self.table.get(key) else {
            return Vec::new();
        };
        let mut out: Vec<(String, String)> = Vec::new();
        let mut put = |k: &str, v: String| out.push((k.to_owned(), v));
        match row.record() {
            Record::Interface(i) => {
                put("kind", i.kind().name().to_owned());
                if let Some(n) = i.nominal() {
                    put("nominal", format!("Ø{n}"));
                }
                if let Some(f) = i.fit() {
                    put("fit", f.class().to_owned());
                }
            }
            Record::Part(p) => match p.source() {
                crate::assembly::PartSource::Made { file, facts } => {
                    put("file", file.clone());
                    if let Some(f) = facts {
                        put("complete", f.complete.to_string());
                        put("volume", format!("{:.3}", f.volume));
                    }
                }
                crate::assembly::PartSource::Tbd { .. } => put("source", "tbd".to_owned()),
            },
            Record::Instance(i) => {
                if i.grounded {
                    put("grounded", "true".to_owned());
                }
                if i.solved || i.placed {
                    let p = i.placement;
                    let v = |a: [f64; 3]| format!("{},{},{}", a[0], a[1], a[2]);
                    put("at", v(p.at()));
                    put("axis", v(p.axis()));
                    put("angle", p.angle().to_string());
                }
            }
            Record::History(HistoryNode::Feature { .. }) => {
                for c in self.iter::<crate::choice::ChoiceId>() {
                    let Some(c) = self.get(c) else { continue };
                    if c.step().key() != key {
                        continue;
                    }
                    let alts: Vec<String> = c.alternatives().iter().map(f64::to_string).collect();
                    put("choice", format!("{} {}", c.unit(), alts.join("|")));
                    if let Some(v) = c.settled().and_then(|n| c.alternatives().get(n)) {
                        put("settled", v.to_string());
                    }
                }
            }
            Record::History(HistoryNode::Sketch { .. })
            | Record::Reference(_)
            | Record::Datum(_)
            | Record::Sheet(_)
            | Record::ViewGroup(_)
            | Record::View(_)
            | Record::Dimension(_)
            | Record::Export(_)
            | Record::Mate(_)
            | Record::Choice(_)
            | Record::Bom(_)
            | Record::Balloon(_)
            | Record::BomTable(_)
            | Record::Mark(_)
            | Record::Expansion(_)
            | Record::Adopted(_) => {}
        }
        if let Some(set) = self
            .finished(key)
            .or_else(|| self.reference_of(key).and_then(|r| self.resolution(r)))
            .and_then(|r| match r {
                crate::reference::Resolution::Resolved(set) => Some(set),
                crate::reference::Resolution::Ambiguous(_)
                | crate::reference::Resolution::Lost(_)
                | crate::reference::Resolution::Pending(_) => None,
            })
        {
            put("elements", elements(self, set));
        }
        for f in row.facts() {
            match f {
                Fact::Solved(dof) => put("dof", dof.to_string()),
                Fact::State(s) => match s {
                    FeatureState::Declared => put("state", "declared".to_owned()),
                    FeatureState::Built(facts) => {
                        put("state", "built".to_owned());
                        put("solids", facts.solids.to_string());
                        let e = facts.euler;
                        put(
                            "euler",
                            format!(
                                "V{} E{} F{} L{} S{} G{}",
                                e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus
                            ),
                        );
                    }
                    FeatureState::Unpredicted(gap) => put("state", format!("unpredicted {gap:?}")),
                    FeatureState::Failed(why) => put("state", format!("failed: {why}")),
                    FeatureState::Suppressed => put("state", "suppressed".to_owned()),
                },
                Fact::Check(Some(Ok(()))) => put("check", "ok".to_owned()),
                Fact::Check(Some(Err(m))) => put("check", format!("{m:?}")),
                Fact::Measured(Some(v)) => put("measured", format!("{v}")),
                Fact::Settled(n) => put("settled", n.saturating_add(1).to_string()),
                Fact::Travel([from, to]) => put("travel", format!("{from} {to}")),
                Fact::Pending(q) => put("pending", q.missing.clone()),
                Fact::Blank => put("body", "its own".to_owned()),
                // the file's content, as it was read: the first twelve hex digits
                Fact::Imported(h) => put("file", h.hex().chars().take(12).collect()),
                Fact::Boolean(op, meeting) => {
                    put("op", format!("{op:?}").to_lowercase());
                    put("meeting", format!("{meeting:?}").to_lowercase());
                }
                // where a sketch lies, in the part's frame, when its axes are
                // not the part's own x and y: a face's or a datum plane's
                // (P3, cad-core-023 — on a downward face u is the part's y)
                Fact::Frame(f) if f.u() != [1.0, 0.0, 0.0] || f.v() != [0.0, 1.0, 0.0] => {
                    put("origin", triple(f.origin()));
                    put("u", triple(f.u()));
                    put("v", triple(f.v()));
                    put("normal", triple(f.n()));
                }
                Fact::Profile(..)
                | Fact::Element(_)
                | Fact::Turn(_)
                | Fact::Cut(_)
                | Fact::Dressed(_)
                | Fact::Boss
                | Fact::Clear
                | Fact::Pattern(_)
                | Fact::Frame(_)
                | Fact::Footprint(_)
                | Fact::Check(None)
                | Fact::Geometry(_)
                | Fact::Measured(None)
                | Fact::Stub(_)
                | Fact::TitleBlock(_)
                | Fact::Placement(_)
                | Fact::Ground
                | Fact::Placed(_)
                | Fact::SectionPlane(_)
                | Fact::Items(_)
                | Fact::BalloonPlaced(..)
                | Fact::BalloonReported(..) => {}
            }
        }
        out
    }

    /// Where an interface or datum's reference stands, or the node's own:
    /// an interface's own, where it has one, since it is a claim about the
    /// finished piece and resolved there; its reference was resolved where
    /// it was made (a face a later edit removes is Lost there, not Resolved
    /// where it was swept).
    fn standing(&self, key: Key) -> Option<board_core::api::Standing> {
        if let Some(own) = self.finished(key) {
            return Some(own.standing());
        }
        match self.reference_of(key) {
            Some(r) => self.standing(r),
            None => self
                .table
                .resolution(key)
                .map(board_core::api::Resolved::standing),
        }
    }

    /// An instance the solver placed, and a mate that placed it or was
    /// verified met; a made part its own build gave facts for; an interface
    /// or datum whose reference resolved; a group whose views were all
    /// drawn; any other node
    /// the realised tier has spoken on, but the history: what the board
    /// holds of a sketch or feature is its prediction or the kernel's fact,
    /// and only the engine knows which (`tree_with`).
    fn has_settled(&self, key: Key) -> bool {
        let Some(row) = self.table.get(key) else {
            return false;
        };
        match row.record() {
            Record::Instance(i) => i.solved,
            Record::Part(p) => matches!(
                p.source(),
                crate::assembly::PartSource::Made { facts: Some(_), .. }
            ),
            Record::Interface(_) | Record::Datum(_) | Record::Adopted(_) => self
                .reference_of(key)
                .and_then(|r| self.resolution(r))
                .is_some(),
            Record::History(_) => false,
            // a mate is settled where the solver placed the instance it
            // holds, or, closing a loop, where it was verified met
            // (cad-core-006 ruling 5)
            Record::Mate(_) => self
                .iter::<crate::mate::MateId>()
                .into_iter()
                .find(|m| m.key() == key)
                .is_some_and(|m| self.mate_settled(m)),
            // a group of views is drawn when every view in it is
            Record::ViewGroup(_) => {
                let views: Vec<Key> = self
                    .iter::<crate::drawing::ViewId>()
                    .into_iter()
                    .filter(|v| {
                        self.get(*v)
                            .and_then(|v| v.group)
                            .is_some_and(|(g, _)| g.key() == key)
                    })
                    .map(Handle::key)
                    .collect();
                !views.is_empty() && views.into_iter().all(|v| self.has_settled(v))
            }
            // a balloon is drawn where the kernel's page reported it back:
            // the fact is on its record, not beside it (T6.6)
            Record::Balloon(b) => b.reported().is_some(),
            Record::Reference(_)
            | Record::Sheet(_)
            | Record::View(_)
            | Record::Dimension(_)
            | Record::Export(_)
            | Record::Choice(_)
            | Record::Bom(_)
            | Record::BomTable(_)
            | Record::Mark(_)
            | Record::Expansion(_) => {
                row.resolution().is_some()
                    || row
                        .facts()
                        .iter()
                        .any(|f| board_core::api::Fact::tier(f) == board_core::api::Tier::Oracle)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plate::plate;

    /// The plate's outline: the features in history order, each holding the
    /// sketch it is swept from, each sketch its elements, every node at its
    /// scope path; the reverse lookup of a hole face is the hole.
    #[test]
    fn the_plate_reads_as_its_feature_tree_down_to_the_sketch_elements() {
        let b = plate().unwrap();
        let o = b.outline("plate").unwrap();
        let text = o.text("").unwrap();
        let paths: Vec<&str> = text
            .lines()
            .map(|l| l.split_whitespace().next().unwrap())
            .collect();
        assert_eq!(
            paths,
            [
                "plate",
                "pad",
                "outline",
                "outline.1",
                "outline.2",
                "outline.3",
                "outline.4",
                "hole",
                "bore",
                "bore.1"
            ],
            "{text}"
        );
        assert_eq!(o.at("hole").unwrap().kind(), "pocket");
        assert_eq!(o.at("bore.1").unwrap().kind(), "circle");
        // the board alone holds predictions: its history is predicted
        assert_eq!(
            o.at("pad").unwrap().phase(),
            board_core::api::Phase::Predicted
        );
        let hole = crate::board::NodeId(3);
        assert_eq!(
            o.path_of(&b.locate(hole, &ElementName::new("Face7"))),
            Some("hole")
        );
    }

    /// Red: two nodes at one path (a sketch named as a feature, which only
    /// a board made by hand can hold: the checker refuses the second `:as`)
    /// are refused by the printer, naming the path and both kinds.
    #[test]
    fn the_printer_refuses_two_nodes_at_one_path() {
        let mut b = plate().unwrap();
        b.add_sketch("hole", crate::ledger::SketchDof::default());
        assert_eq!(
            b.outline("plate"),
            Err(board_core::api::Collision::Path {
                path: "hole".to_owned(),
                kinds: ["pocket".to_owned(), "sketch".to_owned()]
            })
        );
    }
}
