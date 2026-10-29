//! The assembly pack (layer 8): `tbd`, `part`, `instance`, `place`,
//! `interface`, `mate` and `ground` (`assembly.dsl`), and what each does:
//! parts as units, made or `tbd`, their instances, and the mates between
//! instances at their parts' interfaces (V&S: Validity is tiered, "mates
//! reference interfaces, and interfaces reference topology").

use cad_board::api::core::Ops;
use cad_board::api::{
    assembly::{
        Fit, Instance, InstanceFact, InstanceId, Interface, InterfaceKind, Mate, MateEnd, MateId,
        MateRefusal, Part, PartInterface, PartSource, Thread, Verification,
    },
    board::{BoardError, Reference},
    select::{Query, RefExpr},
};

use crate::lexicon::Entry;
use crate::problem::{NamedWhy, ProblemKind, mate_problem};
use crate::types::{Loc, Ty};

use crate::check::*;

impl Machine<'_> {
    pub(crate) fn tbd(
        &mut self,
        e: &Entry,
        name: Option<(String, Loc)>,
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        match name {
            Some((n, _)) if n == "part" => {}
            Some((given, at)) => {
                self.problem(
                    ProblemKind::NotAPlaceholder {
                        word: e.name.clone(),
                        given,
                    },
                    at,
                );
                return None;
            }
            None => {
                self.problem(
                    ProblemKind::NameMissing {
                        word: e.name.clone(),
                    },
                    loc,
                );
                return None;
            }
        }
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        let value = match self.mode {
            Mode::Infer => Value::Unknown,
            Mode::Check => {
                let id = match self
                    .board
                    .add(Part::tbd(path.clone(), named_envelope(named, "envelope")))
                {
                    Ok(id) => id,
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                };
                self.extra_queries.push((
                    Query {
                        node: path.clone(),
                        missing: format!("the part itself: `{path}` is tbd"),
                        kind: Ty::Part.name(),
                    },
                    loc,
                ));
                Value::Part(id)
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Part,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `part "<file>" :as <name>`: a part made in a file of its own (ruling 7
    /// on cad-asm-000), on the board with the facts its own build recorded, if
    /// they are given (a check builds nothing), and never its history.
    pub(crate) fn part(
        &mut self,
        e: &Entry,
        file: Option<(String, Loc)>,
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        let Some((file, at)) = file else {
            self.problem(
                ProblemKind::PartFile {
                    file: String::new(),
                    why: "write the file it is made in after it, in quotes: `part \"housing.cad\" :as housing`".to_owned(),
                },
                loc,
            );
            return None;
        };
        if let Some(why) = part_file_refusal(&file) {
            self.problem(ProblemKind::PartFile { file, why }, at);
            return None;
        }
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        let value = match self.mode {
            Mode::Infer => Value::Unknown,
            Mode::Check => {
                let id = match self.board.add(Part::made(
                    path.clone(),
                    file.clone(),
                    self.parts.get(&file).cloned(),
                )) {
                    Ok(id) => id,
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                };
                match PartFile::new(file, path.clone(), loc) {
                    Ok(pf) => self.part_files.push(pf),
                    // refused above, before anything was put on the board
                    Err(why) => {
                        self.problem(
                            ProblemKind::PartFile {
                                file: String::new(),
                                why,
                            },
                            loc,
                        );
                        return None;
                    }
                }
                Value::Part(id)
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Part,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `instance :as <name>`: an instance of the part on the assembly
    /// (layer 8), where the part's own frame is until it is placed.
    pub(crate) fn instance(
        &mut self,
        e: &Entry,
        args: &[Slot],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let value = match (self.mode, args.first()?.value.part()) {
            (Mode::Check, Some(part)) => match self.board.add(Instance::new(path.clone(), part)) {
                Ok(id) => Value::Instance(id),
                Err(err) => {
                    self.board_problem(err, loc);
                    return None;
                }
            },
            (Mode::Check | Mode::Infer, _) => Value::Unknown,
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Instance,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `place :at x y z :rotate axis angle`: where the instance is, set
    /// explicitly (mates place instances from T3.2).
    pub(crate) fn place(&mut self, args: &[Slot], named: &[Named], loc: Loc) -> Option<Vec<Value>> {
        let instance = args.first()?;
        let Some(id) = instance.value.instance() else {
            return Some(vec![instance.value.clone()]);
        };

        // `:at` is given, or the instance only states its travel (a mated one
        // is not hand-placed, C0072); with neither it has nothing to say
        let states_at = named.iter().any(|n| n.key == "at");
        let states_travel = named.iter().any(|n| n.key == "travel");
        if !states_at && !states_travel {
            self.problem(
                ProblemKind::NamedValue {
                    word: "place".to_owned(),
                    key: "at".to_owned(),
                    why: NamedWhy::Missing,
                },
                loc,
            );
            return None;
        }
        if states_at {
            // a placement not well formed was reported with the named values
            let at = named_placement(named)?;
            if let Err(err) = self.board.record_fact(id, InstanceFact::Place(at)) {
                self.board_problem(err, loc);
                return None;
            }
        }
        // `:travel <from> <to>` (M4): the range its freedom travels, checked
        // against its mates once they are made (`solve_mates`)
        let travel = named.iter().find_map(|n| match &n.value {
            NamedValue::Pair(a, b) if n.key == "travel" => Some((*a, *b)),
            NamedValue::Pair(..)
            | NamedValue::Lit(_)
            | NamedValue::Name(_)
            | NamedValue::Names(_)
            | NamedValue::Text(_)
            | NamedValue::Lits(_)
            | NamedValue::Turn(..)
            | NamedValue::Skip => None,
        });
        if let Some((a, b)) = travel
            && let (Some(from), Some(to)) = (a.value, b.value)
        {
            if let Err(err) = self.board.record_fact(id, InstanceFact::Travel([from, to])) {
                self.board_problem(err, loc);
                return None;
            }
            self.travels.push((id, a.ty() == Ty::Angle, loc));
        }
        Some(vec![Value::Instance(id)])
    }

    /// `frame-at <axis> <face> :offset <length> :as <name>` (T7.3): a frame
    /// on the assembly, named, from an axis and a face of the instances. It
    /// is placed once the mates have placed them (`place_frames`).
    pub(crate) fn frame_at(
        &mut self,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: "frame-at".to_owned(),
                },
                loc,
            );
            return None;
        };
        let name = self.path(&label);
        if let Some(clash) = self.clash(&name) {
            self.problem(clash, loc);
            return None;
        }
        self.names.insert(
            name.clone(),
            Slot {
                ty: Ty::Interface,
                value: Value::Unknown,
            },
        );
        if self.mode == Mode::Infer {
            return Some(Vec::new());
        }
        let [axis, face] = args else {
            return None;
        };
        if let (Value::Site(a, an), Value::Site(f, fname)) = (&axis.value, &face.value) {
            self.frame_specs.push(FrameSpec {
                name,
                axis: (*a, an.clone()),
                face: (*f, fname.clone()),
                offset: named_num(named, "offset").unwrap_or(0.0),
                loc,
            });
        }
        Some(Vec::new())
    }

    /// Each `frame-at` placed where the mates left the instances: the
    /// origin where the axis meets the face's plane, moved the offset
    /// along the plane's normal, which is the tool vector. One whose
    /// interfaces have no geometry yet (a tbd part, a build not made) waits;
    /// an axis lying in the plane has no point to name and is refused.
    pub(crate) fn place_frames(&mut self) {
        use cad_board::api::assembly::{FrameFacts, InterfaceGeometry};
        if self.mode != Mode::Check {
            return;
        }
        for s in std::mem::take(&mut self.frame_specs) {
            let (axis, face) = (
                self.board.interface_at(s.axis.0, &s.axis.1),
                self.board.interface_at(s.face.0, &s.face.1),
            );
            let (
                Some(InterfaceGeometry::Cylinder(c) | InterfaceGeometry::Cone(c)),
                Some(InterfaceGeometry::Plane(p)),
            ) = (axis, face)
            else {
                continue;
            };
            let along: f64 = c.direction.iter().zip(&p.normal).map(|(a, b)| a * b).sum();
            if along.abs() < 1e-9 {
                self.problem(
                    ProblemKind::Frame {
                        name: s.name,
                        why: "its axis lies in the face's plane: no point on the face to name"
                            .to_owned(),
                    },
                    s.loc,
                );
                continue;
            }
            let to: f64 = p
                .origin
                .iter()
                .zip(&c.point)
                .zip(&p.normal)
                .map(|((o, a), n)| (o - a) * n)
                .sum::<f64>()
                / along;
            let origin = [0, 1, 2].map(|k| {
                c.point.get(k).copied().unwrap_or(0.0)
                    + to * c.direction.get(k).copied().unwrap_or(0.0)
                    + s.offset * p.normal.get(k).copied().unwrap_or(0.0)
            });
            self.frames.push(FrameFacts {
                name: s.name,
                origin,
                normal: p.normal,
                axis: c.direction,
            });
        }
    }

    /// The interfaces an instance's part offers, as declared: a tbd part's
    /// on this board (its `exposes` edges), a made part's from its own
    /// build's facts or, before a build, from its own file's check; `None`
    /// where neither is known here (a check of this file alone).
    pub(crate) fn offers_of(&self, instance: InstanceId) -> Option<Vec<PartInterface>> {
        let part_id = self.board.part_of(instance)?;
        let part = self.board.get(part_id)?;
        match part.source() {
            PartSource::Tbd { .. } => Some(
                self.board
                    .exposed(part_id)
                    .into_iter()
                    .filter_map(|i| self.board.get(i).map(|i| i.offer()))
                    .collect(),
            ),
            PartSource::Made { facts: Some(f), .. } => Some(f.interfaces.clone()),
            PartSource::Made { file, facts: None } => self.offers.get(file).cloned(),
        }
    }

    /// `expose` of an instance's interface, in an assembly (cad-asm-001
    /// ruling 6): the assembly offers it outward under its own name, as the
    /// instance's part offers it (its kind, nominal, fit and layout carried),
    /// placed where the instance is once its part's facts are here. A kind,
    /// nominal or fit written that is not the part's is refused; a layout is
    /// the part's and is not written again. The assembly's own instances are
    /// not addressable from above: only what it exposes is.
    pub(crate) fn expose_site(
        &mut self,
        e: &Entry,
        (instance, through): (InstanceId, &str),
        named: &[Named],
        (name, scoped): (String, String),
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let Some(of) = self
            .offers_of(instance)
            .and_then(|o| o.into_iter().find(|o| o.name == through))
        else {
            // a made part whose file this check has not read
            return Some(vec![Value::Unknown]);
        };
        let instance_name = self
            .board
            .get(instance)
            .map(|i| i.name().to_owned())
            .unwrap_or_default();
        let mismatch = |why: String| ProblemKind::ExposedMismatch {
            interface: name.clone(),
            instance: instance_name.clone(),
            through: through.to_owned(),
            why,
        };
        let mut wrong = Vec::new();
        let kind = named_name(named, "kind").and_then(InterfaceKind::parse)?;
        if kind != of.kind {
            wrong.push(mismatch(format!(
                "that is a {}, not a {}",
                of.kind.name(),
                kind.name()
            )));
        }
        if let Some(n) = named_num(named, "nominal")
            && of.nominal.is_none_or(|o| (o - n).abs() > 1e-9)
        {
            wrong.push(mismatch(match of.nominal {
                Some(o) => format!("its nominal is Ø{o} mm, not Ø{n} mm"),
                None => format!("it has no nominal, and Ø{n} mm is written"),
            }));
        }
        if let Some(f) = named_name(named, "fit").and_then(Fit::parse)
            && of.fit != Some(f)
        {
            wrong.push(mismatch(match of.fit {
                Some(o) => format!("its fit is {}, not {}", o.class(), f.class()),
                None => format!("it has no fit, and {} is written", f.class()),
            }));
        }
        if let Some(t) = named_name(named, "thread").and_then(|t| Thread::parse(t).ok())
            && of.thread != Some(t)
        {
            wrong.push(mismatch(match of.thread {
                Some(o) => format!("its thread is {}, not {}", o.designation(), t.designation()),
                None => format!("it is not threaded, and {} is written", t.designation()),
            }));
        }
        for key in ["count", "pcd", "at", "across", "by", "teeth"] {
            if named.iter().any(|n| n.key == key) {
                wrong.push(ProblemKind::NamedValue {
                    word: e.name.clone(),
                    key: key.to_owned(),
                    why: NamedWhy::Carried,
                });
            }
        }
        if !wrong.is_empty() {
            for w in wrong {
                self.problem(w, loc);
            }
            return None;
        }
        let reference = match self
            .board
            .add(Reference::new(RefExpr::Exposed(instance), end(&self.board)))
        {
            Ok(r) => r,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        let id = match self.board.add(Interface::exposing(name, reference, &of)) {
            Ok(id) => id,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        self.names.insert(
            scoped,
            Slot {
                ty: Ty::Interface,
                value: Value::Interface(id),
            },
        );
        Some(vec![Value::Interface(id)])
    }

    /// Whether the instance's part is made and its own build's facts are
    /// here: what it offers is what that build resolved.
    fn built(&self, instance: InstanceId) -> bool {
        self.board
            .part_of(instance)
            .and_then(|p| self.board.get(p))
            .is_some_and(|p| matches!(p.source(), PartSource::Made { facts: Some(_), .. }))
    }

    /// `interface <name>`: the interface of the instance's part of that name,
    /// as the part offers it.
    pub(crate) fn interface_of(
        &mut self,
        e: &Entry,
        args: &[Slot],
        name: Option<(String, Loc)>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let Some((name, at)) = name else {
            self.problem(
                ProblemKind::NameMissing {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let Some(id) = args.first()?.value.instance() else {
            return Some(vec![Value::Unknown]);
        };
        let Some(offers) = self.offers_of(id) else {
            // a made part whose file this check has not read
            return Some(vec![Value::Unknown]);
        };
        if offers.iter().any(|o| o.name == name) {
            return Some(vec![Value::Site(id, name)]);
        }
        self.problem(
            ProblemKind::NoSuchInterface {
                instance: self
                    .board
                    .get(id)
                    .map(|i| i.name().to_owned())
                    .unwrap_or_default(),
                interface: name,
                offered: offers.into_iter().map(|o| o.name).collect(),
            },
            at,
        );
        None
    }

    /// One end of a mate, from what `interface` left on the stack: `None`
    /// where it is not known (refused already, or a part not read here).
    fn mate_end(&mut self, e: &Entry, slot: &Slot, loc: Loc) -> Option<Option<MateEnd>> {
        match &slot.value {
            Value::Site(id, name) => {
                let offer = self.offers_of(*id)?.into_iter().find(|o| o.name == *name)?;
                Some(Some(MateEnd::new(*id, offer)))
            }
            Value::Interface(_) => {
                self.problem(
                    ProblemKind::NotAnInstancesInterface {
                        word: e.name.clone(),
                    },
                    loc,
                );
                None
            }
            Value::Num(_)
            | Value::Point(..)
            | Value::Terminator(_)
            | Value::Plane(_)
            | Value::OpenSketch
            | Value::Sketch(_)
            | Value::Faces(_)
            | Value::Edges(_)
            | Value::Centre(_)
            | Value::Solid(_)
            | Value::Datum(_)
            | Value::Part(_)
            | Value::Instance(_)
            | Value::Sheet(_)
            | Value::View(_)
            | Value::Assembly
            | Value::Element(_)
            | Value::Swept(..)
            | Value::Views(_)
            | Value::Pending(_)
            | Value::Unknown
            | Value::Poison => Some(None),
        }
    }

    /// `mate :as <name>`: two instances joined at an interface of each, if
    /// the interfaces fit (V&S: Validity is tiered, "Do two interfaces fit");
    /// `pressed`, a journal pressed into a bore, fixed.
    pub(crate) fn mate(
        &mut self,
        e: &Entry,
        args: &[Slot],
        label: Option<String>,
        loc: Loc,
        pressed: bool,
    ) -> Option<Vec<Value>> {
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
        let name = self.path(&label);
        if let Some(clash) = self.clash(&name) {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            return Some(Vec::new());
        }
        let [first, second] = args else {
            return None;
        };
        let (a, b) = (
            self.mate_end(e, first, loc)?,
            self.mate_end(e, second, loc)?,
        );
        // what is not known here is checked where it is
        let (Some(a), Some(b)) = (a, b) else {
            return Some(Vec::new());
        };
        // an end its made part's own build left unresolved: the mate is an
        // open question, asked of that part (Law 12; ruling 3 on cad-asm-002)
        let unresolved: Vec<Query> = [&a, &b]
            .into_iter()
            .filter(|end| end.interface().geometry.is_none() && self.built(end.instance()))
            .map(|end| {
                let instance = self
                    .board
                    .get(end.instance())
                    .map_or("?", Instance::name);
                let interface = &end.interface().name;
                Query {
                    node: name.clone(),
                    missing: format!(
                        "where interface `{interface}` of `{instance}` is: its part's own build left it unresolved"
                    ),
                    kind: Ty::Interface.name(),
                }
            })
            .collect();
        let made = if pressed {
            Mate::pressed(name.clone(), a, b)
        } else {
            Mate::new(name.clone(), a, b)
        };
        let mate = match made {
            Ok(m) => m,
            Err(refusal) => {
                self.problem(mate_problem(format!("mate `{name}`"), &refusal), loc);
                return None;
            }
        };
        match self.board.add(mate) {
            Ok(id) => {
                self.mated_at.push((id, loc));
                self.extra_queries
                    .extend(unresolved.into_iter().map(|q| (q, loc)));
                Some(Vec::new())
            }
            Err(BoardError::Mate(refusal)) => {
                self.problem(mate_problem(format!("mate `{name}`"), &refusal), loc);
                None
            }
            Err(err) => {
                self.board_problem(err, loc);
                None
            }
        }
    }

    /// Place the mated instances (Law 7), once every word has run: outward
    /// from the ground, each from its mates, by the board's solver. An
    /// instance placed by hand and by mates that leave it no freedom is
    /// refused (C0072); one placed by hand where its mates leave a freedom
    /// keeps its place, refused if the mates do not meet there (C0086); a pair
    /// whose mates cannot be met together by their geometry is refused at
    /// its first mate (C0073). Before the parts are built there is no
    /// geometry, and nothing is placed.
    pub(crate) fn solve_mates(&mut self) {
        if self.mode != Mode::Check || self.mated_at.is_empty() {
            return;
        }
        // every mate on the board was made by `mate`, at a place
        let at = |m: &Machine<'_>, id: MateId| {
            m.mated_at.iter().find(|(n, _)| *n == id).map(|(_, l)| *l)
        };
        let mut twice = Vec::new();
        for m in self.board.mobility() {
            let Some(i) = self.board.get(m.instance()) else {
                continue;
            };
            // where the mates leave a freedom, the place is its nominal
            // (T6.1): the solver keeps it, and refuses it off the mates
            // (C0086); a freedom locked by a clamp or cams is one (S3c)
            if m.parent().is_some()
                && !m.pending()
                && i.placed()
                && m.dof() == 0
                && !m.locked()
                && let Some(first) = m.mates().first()
            {
                twice.push((*first, i.name().to_owned()));
            }
        }
        if !twice.is_empty() {
            for (mate, instance) in twice {
                let what = self.mate_what(mate);
                if let Some(loc) = at(self, mate) {
                    self.problem(
                        mate_problem(what, &MateRefusal::PlacedTwice { instance }),
                        loc,
                    );
                }
            }
            return;
        }
        if let Err((mate, refusal)) = self.board.solve() {
            let what = self.mate_what(mate);
            if let Some(loc) = at(self, mate) {
                self.problem(mate_problem(what, &refusal), loc);
            }
            return;
        }
        // each mate closing a loop, verified where the tree placed its
        // instances (cad-core-005 ruling 3): one not met there is refused
        for mate in self.board.redundant_mates() {
            if let Some(Verification::Inconsistent(why)) = self.board.verify(mate) {
                let what = self.mate_what(mate);
                if let Some(loc) = at(self, mate) {
                    self.problem(mate_problem(what, &MateRefusal::Inconsistent { why }), loc);
                }
            }
        }
        self.check_travels();
    }

    /// Each `place :travel` against the freedom its mates leave its
    /// instance (M4): one turn, its range in degrees, or one slide, in mm;
    /// a locked one travels as a free one (the sweep moves it).
    fn check_travels(&mut self) {
        let tree = self.board.mobility();
        for (id, angle, loc) in self.travels.clone() {
            let instance = self
                .board
                .get(id)
                .map(|i| i.name().to_owned())
                .unwrap_or_default();
            let m = tree.iter().find(|m| m.instance() == id);
            let free = m
                .map(cad_board::api::assembly::Mobility::freedoms)
                .unwrap_or_default();
            // a turn or a slide is known once its mates' sites are: before a
            // made part is built a key on a flat reads as a shoulder (the dog
            // row's sleeve, T7.5b), so the unit waits for the drawn check
            let sited = m.is_some_and(|m| {
                m.mates().iter().all(|mate| {
                    self.board.get(*mate).is_some_and(|x| {
                        x.ends().iter().all(|e| {
                            // a tbd part's sites are never known: the row's reading stands
                            let tbd = self
                                .board
                                .part_of(e.instance())
                                .and_then(|p| self.board.get(p))
                                .is_none_or(cad_board::api::assembly::Part::is_tbd);
                            tbd || e.interface().geometry.is_some()
                        })
                    })
                })
            });
            let why = match (
                m.and_then(cad_board::api::assembly::Mobility::parent),
                free.as_slice(),
            ) {
                (None, _) => Some("it is grounded, or the first of its group".to_owned()),
                (Some(_), [_]) if !sited => None,
                (Some(_), [one]) if one.starts_with("about") && !angle => Some(format!(
                    "its freedom is a turn ({one}): its range is in deg"
                )),
                (Some(_), [one]) if one.starts_with("along") && angle => Some(format!(
                    "its freedom is a slide ({one}): its range is in mm"
                )),
                (Some(_), [_]) => None,
                (Some(_), more) => Some(format!(
                    "its mates leave it {} freedoms, not one",
                    more.len()
                )),
            };
            if let Some(why) = why {
                self.problem(ProblemKind::Travel { instance, why }, loc);
            }
        }
    }

    fn mate_what(&self, mate: MateId) -> String {
        format!(
            "mate `{}`",
            self.board
                .get(mate)
                .map_or("?", cad_board::api::assembly::Mate::name)
        )
    }

    /// `bom`: the bill of materials of the instances made so far, recorded
    /// on the board (T3.4): by part, an item each in the order of its first
    /// instance, a sub-assembly's own bill nested. One to an assembly, and
    /// of an assembly: with no instance before it there is nothing to list.
    pub(crate) fn bom(&mut self, loc: Loc) -> Option<Vec<Value>> {
        if self.mode != Mode::Check {
            return Some(Vec::new());
        }
        // none before it, or one already, the board refused (`Word::Bom`)
        let bill = self.board.bill("bom");
        if let Err(err) = self.board.add(bill) {
            self.board_problem(err, loc);
            return None;
        }
        Some(Vec::new())
    }

    /// `assembly`: the assembly this file makes, to draw (T3.4): its
    /// instances where they are placed. With none before it there is nothing
    /// to draw.
    pub(crate) fn assembly(&mut self, e: &Entry, loc: Loc) -> Option<Vec<Value>> {
        // with no instance before it, the board refused it (`Word::Assembly`)
        let _ = (e, loc);
        Some(vec![Value::Assembly])
    }

    /// `ground`: the instance fixed where it is placed.
    pub(crate) fn ground(&mut self, args: &[Slot], loc: Loc) -> Option<Vec<Value>> {
        let Some(id) = args.first()?.value.instance() else {
            return Some(Vec::new());
        };
        match self.board.record_fact(id, InstanceFact::Ground) {
            Ok(()) => Some(Vec::new()),
            Err(BoardError::Mate(refusal)) => {
                let name = self.board.get(id).map(|i| i.name().to_owned());
                let what = format!("ground `{}`", name.unwrap_or_default());
                self.problem(mate_problem(what, &refusal), loc);
                None
            }
            Err(err) => {
                self.board_problem(err, loc);
                None
            }
        }
    }
}
