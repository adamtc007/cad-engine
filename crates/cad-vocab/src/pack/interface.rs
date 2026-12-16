//! The interface pack (layer 7): `expose` (`interface.dsl`), and what it does:
//! an interface on the board, checked against what its reference resolves to
//! at the tip.

use cad_board::api::core::{Ops, Order};
use cad_board::api::{
    assembly::{Fit, Interface, InterfaceKind, Layout, Thread},
    board::Reference,
    select::{ElementSet, Query, RefExpr, Resolution, resolve_at},
    shape::Topology,
};

use crate::lexicon::Entry;
use crate::problem::{NamedWhy, ProblemKind};
use crate::types::{Count, Loc, Ty};

use crate::check::*;

impl Machine<'_> {
    /// Resolve every interface at the tip and check it there, once the kernel
    /// has said what the whole piece is: an interface is a claim about the
    /// finished piece, whatever cursor `expose` ran at (cad-ref-003 ruling 5).
    /// One the tip has lost is listed as lost; a size or kind the topology
    /// there is not is an error naming it.
    pub(crate) fn resolve_interfaces(&mut self) {
        if self.mode != Mode::Check {
            return;
        }
        let at = end(&self.board);
        let covered = self.oracle.filter(|o| at.index() <= o.nodes);
        let empty = Topology::new();
        for (id, loc) in std::mem::take(&mut self.exposed_at) {
            let Some(interface) = self.board.get(id).cloned() else {
                continue;
            };
            // one whose own nominal is `?` stays pending on it
            if matches!(self.board.resolution(id), Some(Resolution::Pending(_))) {
                continue;
            }
            let topology = covered.map_or(&empty, |o| o.topology);
            let resolution = resolve_at(&self.board, interface.reference(), at, topology);
            // until the kernel has said what the whole piece is, only an open
            // question can be answered: the tip waits on a value, or the part is tbd
            if covered.is_none() && !matches!(resolution, Resolution::Pending(_)) {
                continue;
            }
            let checked = match &resolution {
                Resolution::Resolved(set) => Some(
                    interface
                        .check(set, self.largest_circle(set, topology))
                        .and_then(|()| match self.shape_of(set, topology) {
                            Some(shape) => interface.check_pitch(
                                set,
                                shape,
                                interface
                                    .datum()
                                    .and_then(|d| self.board.datum_frame(d))
                                    .map(|f| (f.origin(), f.n())),
                            ),
                            None => Ok(()),
                        }),
                ),
                Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => None,
            };
            let recorded = self.board.set_resolution(id, resolution).and_then(|()| {
                checked
                    .clone()
                    .map_or(Ok(()), |c| self.board.record_fact(id, c))
            });
            if let Err(err) = recorded {
                self.board_problem(err, loc);
                continue;
            }
            // a false claim is a defect, not a note (cad-ref-004 ruling 1)
            // and so is one that names several things (ruling 4 on cad-ref-005)
            match self.board.resolution(id) {
                Some(Resolution::Lost(_)) => self.problem(
                    ProblemKind::InterfaceLost {
                        interface: interface.name().to_owned(),
                        detail: self.board.describe_interface(id),
                    },
                    loc,
                ),
                Some(Resolution::Ambiguous(_)) => self.problem(
                    ProblemKind::InterfaceAmbiguous {
                        interface: interface.name().to_owned(),
                        detail: self.board.describe_interface(id),
                    },
                    loc,
                ),
                Some(Resolution::Resolved(_) | Resolution::Pending(_)) | None => {}
            }
            if let Some(Err(m)) = checked {
                self.problem(
                    ProblemKind::InterfaceMismatch {
                        interface: interface.name().to_owned(),
                        kind: interface.kind().name(),
                        expected: m.expected().to_owned(),
                        found: m.found().to_owned(),
                    },
                    loc,
                );
            }
        }
    }

    /// The shape of the feature a resolved set's names belong to, as the
    /// oracle reported it.
    fn shape_of<'t>(
        &self,
        set: &ElementSet,
        topology: &'t Topology,
    ) -> Option<&'t cad_board::api::shape::Shape> {
        self.board.label(set.base()).and_then(|l| topology.shape(l))
    }

    /// The diameter of the largest circle bounding a resolved face, from the
    /// shape the oracle reported: what a shoulder is sized by.
    pub(crate) fn largest_circle(&self, set: &ElementSet, topology: &Topology) -> Option<f64> {
        let [face] = set.faces() else {
            return None;
        };
        let shape = self
            .board
            .label(set.base())
            .and_then(|l| topology.shape(l))?;
        shape
            .edges
            .iter()
            .filter(|e| e.faces.contains(&face.name))
            .filter_map(|e| match e.curve {
                cad_board::api::shape::Curve::Circle { radius, .. } => Some(2.0 * radius),
                cad_board::api::shape::Curve::Line { .. } | cad_board::api::shape::Curve::Other => {
                    None
                }
            })
            .reduce(f64::max)
    }

    /// `expose`: an interface of the part, named by `:as`, resolving to the faces
    /// or edges it is given. Its kind says what else it needs: a diameter for
    /// a bore, journal, shoulder or bolt circle; a hole's fit class for a bore
    /// and a shaft's for a journal; how many holes and on what centres for a
    /// bolt circle. Once the reference has resolved, the topology is checked
    /// against the kind and the size: a mismatch is an error naming the interface.
    pub(crate) fn expose(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let [site] = args else {
            return None;
        };
        self.labelled = true;
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        // a tbd part's interface is named within the part that exposes it
        // (ruling 4 on cad-asm-002): two parts may both offer `journal`
        let scoped = match site.value.part().and_then(|p| self.board.get(p)) {
            Some(part) => format!("{}.{label}", part.name()),
            None => self.path(&label),
        };
        if let Some(clash) = self.clash(&scoped) {
            self.problem(clash, loc);
            return None;
        }
        let name = match site.value.part() {
            Some(_) => label,
            None => scoped.clone(),
        };
        if self.mode == Mode::Infer {
            self.names.insert(
                scoped,
                Slot {
                    ty: Ty::Interface,
                    value: Value::Unknown,
                },
            );
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        // in an assembly, an instance's interface exposed outward
        if let Value::Site(instance, through) = &site.value {
            return self.expose_site(e, (*instance, through), named, (name, scoped), loc);
        }
        // a placeholder part is offered as a whole: pending wherever it is
        // asked; a made part's interfaces are its own file's
        let tbd = site.value.part();
        if tbd.is_some_and(|p| self.board.get(p).is_some_and(|p| !p.is_tbd())) {
            self.problem(
                ProblemKind::NotAPartWord {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        }
        let datum = site.value.datum();
        let reference = match tbd {
            Some(part) => match self
                .board
                .add(Reference::new(RefExpr::Tbd(part), end(&self.board)))
            {
                Ok(r) => r,
                Err(err) => {
                    self.board_problem(err, loc);
                    return None;
                }
            },
            None => match site.value.faces().or_else(|| site.value.edges()) {
                Some(r) => r,
                // a datum plane: the interface lies in it, resolving as the
                // face it was made from (cad-core-017 ruling OQ1)
                None => match datum.and_then(|d| self.board.get(d)) {
                    Some(d) => match d.from() {
                        Some(r) => r,
                        None => {
                            self.problem(
                                ProblemKind::InterfaceMismatch {
                                    interface: name.clone(),
                                    kind: "face",
                                    expected: "a datum plane made from a face".to_owned(),
                                    found: format!("`{}`, made from no face", d.name()),
                                },
                                loc,
                            );
                            return None;
                        }
                    },
                    None => return Some(vec![Value::Unknown]),
                },
            },
        };
        if let Some(why) = self.board.ref_refusal(reference) {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(reference),
                    why,
                    detail: self.board.describe_resolution(reference),
                },
                loc,
            );
            return None;
        }
        // the kind was checked with the named values; what it needs is checked here
        // a drawn kind only: the seven a brief says (cad-core-100) are not
        // drawn yet, and the named values refused them
        let kind = named_name(named, "kind")
            .filter(|n| Ty::InterfaceKind.names().is_some_and(|ns| ns.contains(n)))
            .and_then(InterfaceKind::parse)?;
        let fit = named_name(named, "fit").and_then(Fit::parse);
        // the designation was checked with the named values (T6.3)
        let thread = named_name(named, "thread").and_then(|t| Thread::parse(t).ok());
        let nominal = named.iter().find_map(|n| match &n.value {
            NamedValue::Lit(l) if n.key == "nominal" => Some(*l),
            NamedValue::Lit(_)
            | NamedValue::Name(_)
            | NamedValue::Pair(..)
            | NamedValue::Names(_)
            | NamedValue::Text(_)
            | NamedValue::Lits(_)
            | NamedValue::Turn(..)
            | NamedValue::Skip => None,
        });
        let named_problem = |key: &str, why: NamedWhy| ProblemKind::NamedValue {
            word: e.name.clone(),
            key: key.to_owned(),
            why,
        };
        let mut wrong = Vec::new();
        // a datum plane is a plane: only a face lies in it
        if datum.is_some() && kind != InterfaceKind::Face {
            wrong.push(ProblemKind::InterfaceMismatch {
                interface: name.clone(),
                kind: kind.name(),
                expected: "faces or edges".to_owned(),
                found: "a datum plane, which only a face lies in".to_owned(),
            });
        }
        match (kind.sized(), nominal) {
            (true, None) => wrong.push(named_problem("nominal", NamedWhy::Missing)),
            (true, Some(l)) if l.ty() != Ty::Diameter => wrong.push(named_problem(
                "nominal",
                NamedWhy::wrong(Ty::Diameter, l.ty()),
            )),
            (false, Some(_)) => wrong.push(named_problem("nominal", NamedWhy::Unknown)),
            (true, Some(_)) | (false, None) => {}
        }
        // what each kind takes, beyond its size and fit; a tbd part takes every
        // slot a made site does and needs none: what it declares is held to its
        // mate, what it leaves out is open (ruled 2026-10-27 on cad-core-023 S1)
        let (required, may): (&[&str], &[&str]) = match kind {
            InterfaceKind::BoltCircle => (&["count", "pcd"], &["at"]),
            // with no :by, one row of :count holes :across apart (ruled
            // 2026-10-28 on cad-core-025-R2 OQ1(a))
            InterfaceKind::BoltPattern => (&["count", "across"], &["by"]),
            // a groove's pitch circle, the face in its mid-plane (the belt
            // row, cad-core-015 ruling 1)
            InterfaceKind::Face => (&[], &["pcd"]),
            // a cone by its gauge diameter and included angle (cad-core-023 S4)
            InterfaceKind::Taper => (&["angle"], &[]),
            // a gear by its pitch circle and its teeth (the gear row, T7.4)
            InterfaceKind::Gear => (&["pcd", "teeth"], &[]),
            // a dog ring is its plane alone (the dog row, T7.5b)
            InterfaceKind::Journal
            | InterfaceKind::Bore
            | InterfaceKind::Shoulder
            | InterfaceKind::Axis
            | InterfaceKind::Dog
            | InterfaceKind::Hinge
            | InterfaceKind::Slideway
            | InterfaceKind::Spline
            | InterfaceKind::Clamp
            | InterfaceKind::Eye
            | InterfaceKind::RopeEnd
            | InterfaceKind::Rope
            | InterfaceKind::Sheave
            | InterfaceKind::Cleat => (&[], &[]),
        };
        let needs: &[&str] = if tbd.is_some() { &[] } else { required };
        for key in needs {
            if !named.iter().any(|n| n.key == *key) {
                wrong.push(named_problem(key, NamedWhy::Missing));
            }
        }
        // a thread is a journal's or a bore's, at its major diameter, or a
        // bolt layout's, its holes tapped
        if let Some(t) = thread {
            match (kind, nominal.and_then(|l| l.value)) {
                (InterfaceKind::Journal | InterfaceKind::Bore, Some(d))
                    if (d - t.major()).abs() > 1e-9 =>
                {
                    wrong.push(named_problem(
                        "thread",
                        NamedWhy::NotAThread {
                            given: t.designation(),
                            why: format!(
                                "its major diameter is Ø{}, and the interface's nominal Ø{d}",
                                t.major()
                            ),
                        },
                    ));
                }
                (InterfaceKind::Journal | InterfaceKind::Bore, _) => {}
                // a bolt layout tapped to the designation (cad-core-023 P5):
                // its holes drawn at the drill or the major, never wider
                (InterfaceKind::BoltCircle | InterfaceKind::BoltPattern, Some(d))
                    if d > t.major() + 1e-9 =>
                {
                    wrong.push(named_problem(
                        "thread",
                        NamedWhy::NotAThread {
                            given: t.designation(),
                            why: format!(
                                "its major diameter is Ø{}, and the holes are Ø{d}: wider than the thread, they hold none",
                                t.major()
                            ),
                        },
                    ));
                }
                (InterfaceKind::BoltCircle | InterfaceKind::BoltPattern, _) => {}
                (
                    InterfaceKind::Shoulder
                    | InterfaceKind::Face
                    | InterfaceKind::Axis
                    | InterfaceKind::Taper
                    | InterfaceKind::Gear
                    | InterfaceKind::Dog
                    | InterfaceKind::Hinge
                    | InterfaceKind::Slideway
                    | InterfaceKind::Spline
                    | InterfaceKind::Clamp
                    | InterfaceKind::Eye
                    | InterfaceKind::RopeEnd
                    | InterfaceKind::Rope
                    | InterfaceKind::Sheave
                    | InterfaceKind::Cleat,
                    _,
                ) => wrong.push(named_problem("thread", NamedWhy::Unknown)),
            }
        }
        for key in ["count", "pcd", "at", "across", "by", "angle", "teeth"] {
            if !required.contains(&key) && !may.contains(&key) && named.iter().any(|n| n.key == key)
            {
                wrong.push(named_problem(key, NamedWhy::Unknown));
            }
        }
        if let Some(f) = fit {
            let fits = match kind {
                InterfaceKind::Bore => f.for_hole(),
                InterfaceKind::Journal => !f.for_hole(),
                InterfaceKind::Shoulder
                | InterfaceKind::BoltCircle
                | InterfaceKind::BoltPattern
                | InterfaceKind::Face
                | InterfaceKind::Axis
                | InterfaceKind::Taper
                | InterfaceKind::Gear
                | InterfaceKind::Dog
                | InterfaceKind::Hinge
                | InterfaceKind::Slideway
                | InterfaceKind::Spline
                | InterfaceKind::Clamp
                | InterfaceKind::Eye
                | InterfaceKind::RopeEnd
                | InterfaceKind::Rope
                | InterfaceKind::Sheave
                | InterfaceKind::Cleat => false,
            };
            if !fits {
                wrong.push(ProblemKind::FitNotForKind {
                    interface: name.clone(),
                    kind: kind.name(),
                    fit: f.class(),
                });
            }
        }
        if !wrong.is_empty() {
            for w in wrong {
                self.problem(w, loc);
            }
            return None;
        }
        // a nominal, a pitch circle and a pattern's spacings are sizes
        let sizes = [
            ("nominal", nominal.and_then(|l| l.value)),
            ("pcd", named_num(named, "pcd")),
            ("across", named_num(named, "across")),
            ("by", named_num(named, "by")),
        ];
        let mut refused = false;
        for (operand, v) in sizes {
            if v.is_some_and(|v| v <= 0.0) {
                self.problem(
                    ProblemKind::NotAMagnitude {
                        word: e.name.clone(),
                        operand,
                    },
                    loc,
                );
                refused = true;
            }
        }
        // a whole number of fasteners, one or more, that a count can hold
        let mut counted = |key: &str| match named_num(named, key).map(Count::parse) {
            Some(None) => {
                self.problem(
                    ProblemKind::NotACount {
                        word: e.name.clone(),
                    },
                    loc,
                );
                refused = true;
                None
            }
            Some(Some(c)) => Some(c.get()),
            None => None,
        };
        let count = counted("count");
        let teeth = counted("teeth");
        if refused {
            return None;
        }
        // across and by, a rectangle: four holes. A clamp matrix over many
        // footprint positions is one 4-hole feature at each, never one
        // interface (P6, ruled 2026-10-27 on cad-core-023; T7.2)
        if kind == InterfaceKind::BoltPattern
            && named_num(named, "by").is_some()
            && let Some(n) = count.filter(|n| *n != 4)
        {
            self.problem(
                ProblemKind::InterfaceMismatch {
                    interface: name.clone(),
                    kind: kind.name(),
                    expected: "four holes on a rectangle, :across by :by".to_owned(),
                    found: format!(
                        "{n} holes: a clamp matrix is one 4-hole feature at each footprint position (P6), not one interface"
                    ),
                },
                loc,
            );
            return None;
        }

        let layout = match kind {
            InterfaceKind::BoltCircle => {
                count
                    .zip(named_num(named, "pcd"))
                    .map(|(count, pcd)| Layout::Circle {
                        count,
                        pcd,
                        at: named_num(named, "at"),
                    })
            }
            InterfaceKind::BoltPattern => {
                count
                    .zip(named_num(named, "across"))
                    .map(|(count, across)| match named_num(named, "by") {
                        Some(by) => Layout::Pattern { count, across, by },
                        None => Layout::Row {
                            count,
                            pitch: across,
                        },
                    })
            }
            InterfaceKind::Face => named_num(named, "pcd").map(|pcd| Layout::Pitch { pcd }),
            InterfaceKind::Taper => named_num(named, "angle").map(|angle| Layout::Cone { angle }),
            InterfaceKind::Gear => teeth
                .zip(named_num(named, "pcd"))
                .map(|(teeth, pcd)| Layout::Gear { pcd, teeth }),
            InterfaceKind::Journal
            | InterfaceKind::Bore
            | InterfaceKind::Shoulder
            | InterfaceKind::Axis
            | InterfaceKind::Dog
            | InterfaceKind::Hinge
            | InterfaceKind::Slideway
            | InterfaceKind::Spline
            | InterfaceKind::Clamp
            | InterfaceKind::Eye
            | InterfaceKind::RopeEnd
            | InterfaceKind::Rope
            | InterfaceKind::Sheave
            | InterfaceKind::Cleat => None,
        };
        let interface = Interface::new(
            name.clone(),
            kind,
            reference,
            nominal.and_then(|l| l.value),
            fit,
            layout,
        )
        .with_thread(thread);
        let interface = match datum {
            Some(d) => interface.in_datum(d),
            None => interface,
        };
        let id = match self.board.add(interface) {
            Ok(id) => id,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        self.exposed_at.push((id, loc));
        // a nominal written as a choice point belongs to the feature the
        // interface's faces are of: what the kernel's facts verify it against
        let step = self
            .board
            .producer(reference)
            .and_then(|f| self.board.label(f))
            .map(str::to_owned);
        self.place_named_choice(step, &scoped);
        // a value given as `?` (its nominal, a pitch circle, an angle) leaves the
        // interface an open question (Law 12)
        if let Some((key, ty, at)) = named_hole(named) {
            let query = Query {
                node: scoped.clone(),
                missing: format!("the `:{key}` of interface `{scoped}`"),
                kind: ty.name(),
            };
            self.extra_queries.push((query.clone(), at));
            if let Err(err) = self.board.set_resolution(id, Resolution::Pending(query)) {
                self.board_problem(err, loc);
                return None;
            }
        }
        self.names.insert(
            scoped,
            Slot {
                ty: Ty::Interface,
                value: Value::Interface(id),
            },
        );
        Some(vec![Value::Interface(id)])
    }
}
