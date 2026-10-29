//! The feature pack (layer 5): `pad`, `pocket`, the terminators `through`,
//! `to-depth` and `up-to`, the patterns `linear` and `polar`, and the dress-ups
//! `fillet` and `chamfer` (`feature.dsl`), and what each does: the feature on
//! the board, its base, its delta's inputs, and where it takes material away.

use cad_board::api::core::{Ops, Order};
use cad_board::api::{
    board::{Cut, FeatureState, NodeFact, NodeId, Pattern, Reference, TurnAxis},
    kinds::{EdgeKind, FeatureKind, Number},
    ledger::Gap,
    select::{Datum, DatumId, Query, Resolution},
    shape::{ElementGeom, Footprint, Frame, Region},
};

use crate::geom::Profile;
use crate::lexicon::{Entry, Op};
use crate::problem::{NamedWhy, ProblemKind};
use crate::program::{Axis, FeatureItem, Item, PatternItem, PatternKind, SketchItem};
use crate::types::{Count, Loc, Terminator, Ty};

use crate::check::*;

/// How far a groove's profile turned about its axis reaches: the world axis
/// it lies along, its span there, where the axis crosses the plane square to
/// it, and how far out the profile reaches.
pub(crate) struct GrooveReach {
    axis: usize,
    span: (f64, f64),
    centre: (f64, f64),
    out: f64,
}

impl Machine<'_> {
    pub(crate) fn pad(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        let [sketch, length] = args else {
            return None;
        };
        if !self.positive(&e.name, "length", length, loc) {
            return None;
        }
        let reach = match length.value.hole() {
            Some(at) => Reach::Pending("length", at),
            None => Reach::Pad(length.value.num()),
        };
        self.feature(e, loc, FeatureKind::Pad, label, sketch, reach)
    }

    pub(crate) fn pocket(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        let [sketch, terminator] = args else {
            return None;
        };
        if terminator.value.is_poison() {
            return Some(vec![Value::Poison]);
        }
        let reach = match terminator.value.hole() {
            Some(at) => Reach::Pending("depth", at),
            None => Reach::Pocket(terminator.value.terminator()),
        };
        self.feature(e, loc, FeatureKind::Pocket, label, sketch, reach)
    }

    /// `revolve`, `groove`: the profile turned a full turn about the
    /// sketch's x or y axis (`:about x`), made a solid or cut away.
    pub(crate) fn revolve(
        &mut self,
        e: &Entry,
        kind: FeatureKind,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        let [sketch] = args else {
            return None;
        };
        let refused = |why| ProblemKind::NamedValue {
            word: e.name.clone(),
            key: "about".to_owned(),
            why,
        };
        let axis = match named_name(named, "about") {
            Some("x") => TurnAxis::X,
            Some("y") => TurnAxis::Y,
            Some(other) => {
                // z is the sketch's normal: a profile turned about it is no solid
                self.problem(refused(NamedWhy::NotAnAxis(other.to_owned())), loc);
                return None;
            }
            None => {
                self.problem(refused(NamedWhy::Missing), loc);
                return None;
            }
        };
        self.feature(e, loc, kind, label, sketch, Reach::Turn(axis))
    }

    /// Where a groove takes material away: the box about the axis its
    /// profile turns through, as far out as the profile reaches; a box
    /// over-approximates the ring, so a cut near it is the kernel's to say.
    pub(crate) fn groove_footprint(&self, sketch: NodeId, axis: TurnAxis) -> Option<Footprint> {
        let r = self.groove_reach(sketch, axis)?;
        Footprint::new(
            r.axis,
            r.span,
            vec![Region::Circle {
                centre: r.centre,
                d: 2.0 * r.out,
            }],
        )
    }

    /// The reach of a groove's profile turned about its axis.
    pub(crate) fn groove_reach(&self, sketch: NodeId, axis: TurnAxis) -> Option<GrooveReach> {
        let frame = self.board.frame(sketch)?;
        let elements = self.board.elements(sketch);
        let mut along = (f64::INFINITY, f64::NEG_INFINITY);
        let mut out: f64 = 0.0;
        for e in &elements {
            let ElementGeom::Line { a, b } = e.geom()? else {
                return None;
            };
            for p in [a, b] {
                let [u, v] = p;
                let (t, r) = match axis {
                    TurnAxis::X => (u, v),
                    TurnAxis::Y => (v, u),
                };
                along = (along.0.min(t), along.1.max(t));
                out = out.max(r.abs());
            }
        }
        // the world axis the sketch's axis lies along, and where it crosses
        // the plane square to it
        let dir = match axis {
            TurnAxis::X => frame.u(),
            TurnAxis::Y => frame.v(),
        };
        let world = dir.iter().position(|c| (c.abs() - 1.0).abs() < 1e-9)?;
        let o = frame.origin();
        let start = o.get(world).copied()?;
        let rest: Vec<f64> = o
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != world)
            .map(|(_, c)| *c)
            .collect();
        let [c0, c1] = rest.as_slice() else {
            return None;
        };
        let sign = dir.get(world).copied()?.signum();
        let (s0, s1) = (start + sign * along.0, start + sign * along.1);
        Some(GrooveReach {
            axis: world,
            span: (s0.min(s1), s0.max(s1)),
            centre: (*c0, *c1),
            out,
        })
    }

    pub(crate) fn blind_depth(&mut self, e: &Entry, args: &[Slot], loc: Loc) -> Option<Vec<Value>> {
        let [depth] = args else {
            return None;
        };
        if !self.positive(&e.name, "depth", depth, loc) {
            return None;
        }
        Some(vec![match depth.value.num() {
            Some(d) => Value::Terminator(Terminator::Depth(d)),
            None if depth.value.is_poison() => Value::Poison,
            None => depth.value.hole().map_or(Value::Unknown, Value::Pending),
        }])
    }

    pub(crate) fn up_to(&mut self, e: &Entry, args: &[Slot], loc: Loc) -> Option<Vec<Value>> {
        let [site] = args else {
            return None;
        };
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        if site.value.is_poison() {
            return Some(vec![Value::Poison]);
        }
        let Some(face) = site.value.faces() else {
            return Some(vec![Value::Unknown]);
        };
        if !self.check_face(e, face, loc, true) {
            return None;
        }
        Some(vec![Value::Terminator(Terminator::UpTo(face))])
    }

    pub(crate) fn through(&mut self) -> Option<Vec<Value>> {
        Some(vec![Value::Terminator(Terminator::Through)])
    }

    /// A fillet or chamfer: the solid is the one the edges belong to, which must
    /// be the tip; the size is the number written.
    pub(crate) fn local(
        &mut self,
        e: &Entry,
        kind: FeatureKind,
        label: Option<String>,
        args: &[Slot],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let [edges, size] = args else {
            return None;
        };
        let operand = match kind {
            FeatureKind::Chamfer => "size",
            FeatureKind::Fillet
            | FeatureKind::Pad
            | FeatureKind::Pocket
            | FeatureKind::Revolve
            | FeatureKind::Groove
            | FeatureKind::Loft
            | FeatureKind::Sweep
            | FeatureKind::Hole
            | FeatureKind::Pattern
            | FeatureKind::Mirror
            | FeatureKind::Boolean
            | FeatureKind::Import => "radius",
        };
        if !self.positive(&e.name, operand, size, loc) {
            return None;
        }
        self.labelled = true;
        let bind = label.as_ref().map(|n| self.path(n));
        if let Some(path) = &bind
            && let Some(clash) = self.clash(path)
        {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Unknown,
                    },
                );
            }
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let Some(reference) = edges.value.edges() else {
            return Some(vec![Value::Unknown]);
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
        // the edges were found in the shape of the tip as it was; they are only
        // good for the tip as it is
        let at = end(&self.board);
        let made_at = self.board.get(reference).map(Reference::at)?;
        if self.board.tip(made_at) != self.board.tip(at) {
            self.problem(
                ProblemKind::StaleReference {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(reference),
                },
                loc,
            );
            return None;
        }
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        if let Some(clash) = self.clash(&name) {
            let problem = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(problem, loc);
            return None;
        }
        // a fillet across a wall at half its thickness or more (REG-B1):
        // refused, the step still on the board, so a choice point that sized
        // it is there for the alternative that does not
        if kind == FeatureKind::Fillet
            && let Some(problem) = self.across_wall(&e.name, &name, reference, size.value.num())
        {
            self.problem(problem, loc);
        }
        let tip = self.board.tip(at);
        let id = self.board.add_feature(name.clone(), kind);
        let linked = tip
            .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
            .and_then(|()| self.board.link(EdgeKind::ReferencesEdge, id, reference))
            .and_then(|()| {
                size.value
                    .num()
                    .map_or(Ok(()), |by| self.board.set_dress_footprint(id, by))
            })
            .and_then(|()| {
                self.dressed(reference, size.value.num())
                    .map_or(Ok(()), |d| self.board.record_fact(id, NodeFact::Dressed(d)))
            });
        if let Err(err) = linked {
            self.board_problem(err, loc);
            return None;
        }
        if let Some(hole_at) = size.value.hole() {
            let what = if kind == FeatureKind::Fillet {
                "radius"
            } else {
                "size"
            };
            if !self.hold(
                id,
                format!("the {what} of {} `{name}`", e.name),
                Ty::Length,
                hole_at,
            ) {
                return None;
            }
        }
        self.settle(id, &name, e, loc)?;
        if self.board.blocked_by(id).is_some() {
            self.program.complete = false;
        } else {
            self.program.items.push(Item::Feature(FeatureItem {
                label: name,
                kind,
                profile: String::new(),
                length: size.value.num(),
                edges: Some(reference),
                up_to: None,
                pattern: None,
                turn: None,
                blank: false,
                operands: None,
                import: None,
            }));
        }
        if let Some(path) = bind {
            self.names.insert(
                path,
                Slot {
                    ty: Ty::Solid,
                    value: Value::Solid(id),
                },
            );
        }
        Some(vec![Value::Solid(id)])
    }

    /// Check rule REG-B1 (register v0.3, accepted on cad-core-008): a fillet
    /// of radius `r` round both ends of the sides of a pad `t` long is
    /// refused where r/t ≥ 0.5, the step record's ratio across the wall (the
    /// radius over the length of the pad the edges start from): the two
    /// roundings meet across the wall. A radius or a length not given is
    /// not judged.
    fn across_wall(
        &self,
        word: &str,
        step: &str,
        edges: cad_board::api::select::RefId,
        r: Option<f64>,
    ) -> Option<ProblemKind> {
        let r = r?;
        let named = self.board.wall_across(edges).and_then(|pad| {
            let wall = self.board.label(pad)?;
            let t = self.program.items.iter().find_map(|i| match i {
                Item::Feature(f) if f.label == wall && f.kind == FeatureKind::Pad => f.length,
                Item::Feature(_) | Item::Sketch(_) => None,
            })?;
            Some((wall.to_owned(), t))
        });
        // edges named any other way, on the kernel's shape once it has
        // given it (cad-core-009 ruling 2): the face they bound on both
        // sides, the step that made it
        let (wall, t) = match named {
            Some(w) => w,
            None => {
                let Some(Resolution::Resolved(set)) = self.board.resolution(edges) else {
                    return None;
                };
                let shape = self
                    .board
                    .label(set.base())
                    .and_then(|l| self.oracle?.topology.shape(l))?;
                let (face, t) = crate::dressed::wall_between(set.edges(), shape)?;
                let wall = match &face.from {
                    Some(from) => format!("{from}'s face {}", face.name.as_str()),
                    None => format!("the face {}", face.name.as_str()),
                };
                (wall, t)
            }
        };
        let ratio = r / t;
        (t > 0.0 && ratio >= 0.5).then(|| ProblemKind::FilletAcrossWall {
            word: word.to_owned(),
            step: step.to_owned(),
            wall,
            r: format!("{r} mm"),
            t: format!("{} mm", (t * 1e6).round() / 1e6),
            ratio: format!("{}", (ratio * 1e4).round() / 1e4),
        })
    }

    /// Whether a step that waits on a `?` is predicted all the same: the
    /// ledger carries the number symbolically (cad-ref-004 ruling 2). Its own
    /// number: where its delta does not depend on it (a pad's length, a
    /// fillet's radius, a chamfer's size, a cut's depth while a bound keeps it
    /// blind), and nothing above it waits. Past another's number: its own
    /// delta is as written, and what it meets was judged where the bound
    /// leaves the number's step (a cut's crossings are in the postcondition; a
    /// dress-up's edges must be clear of every cut it is made after). Anything
    /// the board cannot carry needs the value; never a guess.
    pub(crate) fn carries(&self, id: NodeId, op: &Op) -> bool {
        let kind = if matches!(op, Op::Pad) {
            FeatureKind::Pad
        } else if matches!(op, Op::Pocket) {
            FeatureKind::Pocket
        } else if matches!(op, Op::Fillet) {
            FeatureKind::Fillet
        } else if matches!(op, Op::Chamfer) {
            FeatureKind::Chamfer
        } else if matches!(op, Op::Linear | Op::Polar) {
            FeatureKind::Pattern
        } else {
            return false;
        };
        match (self.board.pending(id), self.board.blocked_upstream(id)) {
            (Some(q), None) => {
                let Some(n) = Number::of_kind(q.kind) else {
                    return false;
                };
                let bounded = || self.bounds.iter().any(|(m, _)| *m == id);
                !kind.depends_on(n)
                    && match kind {
                        FeatureKind::Pad | FeatureKind::Fillet | FeatureKind::Chamfer => true,
                        FeatureKind::Pocket | FeatureKind::Hole => bounded(),
                        FeatureKind::Pattern
                        | FeatureKind::Revolve
                        | FeatureKind::Groove
                        | FeatureKind::Loft
                        | FeatureKind::Sweep
                        | FeatureKind::Mirror
                        | FeatureKind::Boolean
                        | FeatureKind::Import => false,
                    }
            }
            (None, Some(_)) => match kind {
                FeatureKind::Fillet | FeatureKind::Chamfer => self.board.crossing(id).is_none(),
                FeatureKind::Pad
                | FeatureKind::Pocket
                | FeatureKind::Hole
                | FeatureKind::Pattern
                | FeatureKind::Revolve
                | FeatureKind::Groove
                | FeatureKind::Loft
                | FeatureKind::Sweep
                | FeatureKind::Mirror
                | FeatureKind::Boolean
                | FeatureKind::Import => true,
            },
            (Some(_), Some(_)) | (None, None) => false,
        }
    }

    /// Where a pad of `sketch`, `length` long, stands, if it stands on a face
    /// of the one pad before it (REG-A4 of register v0.2, under the REG-A1
    /// conditions): one outline and no hole, on the face and facing out of
    /// it, strictly inside it. Whether it is apart from every cut and
    /// dress-up before it is the board's to judge by this footprint.
    pub(crate) fn boss(&self, sketch: NodeId, length: f64) -> Option<Footprint> {
        let label = self.sketch_labels.get(&sketch)?;
        let item = self.sketch_item(label)?;
        if item.profiles.len() != 1 || item.parents.iter().any(Option::is_some) {
            return None;
        }
        let pad = self.base_pad()?;
        if pad.held.is_some() || length <= 0.0 {
            return None;
        }
        let (frame, outlines) = self.outlines_of(label)?;
        pad.inside(frame, &outlines)?;
        standing(frame, &outlines, length)
    }

    /// Whether a pocket of `sketch`, `depth` deep, is a blind cut into a face
    /// of an import (REG-A5 of register v0.2, under the REG-A1 conditions):
    /// the sketch on one planar face of a body that begins with an import,
    /// its outlines circles with no holes, each strictly inside the face and
    /// its cylinder clear of every other face of the kernel's shape.
    pub(crate) fn blind_into_import(
        &self,
        sketch: NodeId,
        frame: Frame,
        outlines: &[Profile],
        depth: f64,
    ) -> bool {
        let Some(item) = self
            .sketch_labels
            .get(&sketch)
            .and_then(|l| self.sketch_item(l))
        else {
            return false;
        };
        let Some(Resolution::Resolved(set)) = item.support.and_then(|f| self.board.resolution(f))
        else {
            return false;
        };
        let ([face], false) = (set.faces(), item.parents.iter().any(Option::is_some)) else {
            return false;
        };
        let mut root = set.base();
        while let Some(b) = Order::base(&self.board, root) {
            root = b;
        }
        if self.kind_of(root) != Some(FeatureKind::Import) {
            return false;
        }
        let Some(shape) = self
            .board
            .label(set.base())
            .and_then(|l| self.oracle?.topology.shape(l))
        else {
            return false;
        };
        let circles: Option<Vec<_>> = outlines
            .iter()
            .map(|p| match p.kind {
                crate::geom::ProfileKind::Circle { d } => {
                    Some((frame.point(p.at.0, p.at.1), d / 2.0))
                }
                crate::geom::ProfileKind::Rect { .. } | crate::geom::ProfileKind::Chain(_) => None,
            })
            .collect();
        circles.is_some_and(|c| crate::dressed::blind_into(face, shape, &c, depth))
    }

    /// A sketch of one circle drawn on one planar face of `tip`, the solid
    /// the step goes into, on the kernel's shape of it (T5.1, register v0.3
    /// as ruled on cad-core-008): the face, the shape, the circle's centre
    /// and radius there, and the sketch's frame and outline. `None` until
    /// the kernel has shaped it, where the sketch's face is of another
    /// solid than the tip, or where it holds anything else.
    fn circle_on_face(&self, sketch: NodeId, tip: Option<NodeId>) -> Option<OnFace<'_>> {
        let label = self.sketch_labels.get(&sketch)?;
        let item = self.sketch_item(label)?;
        if item.parents.iter().any(Option::is_some) {
            return None;
        }
        let Resolution::Resolved(set) = self.board.resolution(item.support?)? else {
            return None;
        };
        let [face] = set.faces() else {
            return None;
        };
        if Some(set.base()) != tip {
            return None;
        }
        let shape = self
            .board
            .label(set.base())
            .and_then(|l| self.oracle?.topology.shape(l))?;
        let (frame, outlines) = self.outlines_of(label)?;
        let [circle] = outlines.as_slice() else {
            return None;
        };
        let crate::geom::ProfileKind::Circle { d } = circle.kind else {
            return None;
        };
        let centre = frame.point(circle.at.0, circle.at.1);
        Some(OnFace {
            face,
            shape,
            centre,
            r: d / 2.0,
            frame,
            outlines,
        })
    }

    /// A through pocket of one circle judged on the kernel's shape (REG-A1
    /// as ruled): its footprint, entry to exit, where it leaves by one plane
    /// face with nothing else in its way.
    fn through_clear(&self, sketch: NodeId, tip: Option<NodeId>) -> Option<Footprint> {
        let on = self.circle_on_face(sketch, tip)?;
        let depth = crate::dressed::through_from(on.face, on.shape, on.centre, on.r)?;
        footprint(on.frame, &on.outlines, Some(depth))
    }

    /// A boss of one circle judged on the kernel's shape (REG-A3 as ruled):
    /// where it stands, `length` out of a planar face, strictly inside it,
    /// with nothing else in its way.
    fn boss_clear(&self, sketch: NodeId, tip: Option<NodeId>, length: f64) -> Option<Footprint> {
        let on = self.circle_on_face(sketch, tip)?;
        crate::dressed::stands_on(on.face, on.shape, on.centre, on.r, length)
            .then(|| standing(on.frame, &on.outlines, length))
            .flatten()
    }

    /// What a dress-up's edges are, on the kernel's shape of the solid they
    /// were found in (T5.0): `None` until the kernel has shaped it.
    pub(crate) fn dressed(
        &self,
        reference: cad_board::api::select::RefId,
        by: Option<f64>,
    ) -> Option<cad_board::api::board::Dressed> {
        let Some(Resolution::Resolved(set)) = self.board.resolution(reference) else {
            return None;
        };
        let shape = self
            .board
            .label(set.base())
            .and_then(|l| self.oracle?.topology.shape(l))?;
        Some(crate::dressed::dress(set.edges(), shape, by))
    }

    /// Record what the board predicts a new feature makes, or that it cannot;
    /// or, where the kernel has already said, take its word.
    pub(crate) fn settle(&mut self, id: NodeId, name: &str, e: &Entry, loc: Loc) -> Option<()> {
        // A feature that waits on a `?` (Law 12) is an open question: the
        // ledger carries the value symbolically where the delta does not depend
        // on it (a pad's length, a fillet's radius, a chamfer's size, with
        // nothing upstream waiting), and otherwise the step needs the value.
        // Either way it is listed by its query, not warned about.
        if self.board.blocked_by(id).is_some() {
            let state = match self.board.postcondition(id) {
                Ok(facts) if self.carries(id, &e.op) => FeatureState::Built(facts),
                Ok(_) | Err(_) => FeatureState::Unpredicted(Gap::NeedsValue),
            };
            if let Err(err) = self.board.record_build(id, state) {
                self.board_problem(err, loc);
                return None;
            }
            return Some(());
        }
        match self.board.postcondition(id) {
            Ok(facts) => {
                if let Err(err) = self.board.record_build(id, FeatureState::Built(facts)) {
                    self.board_problem(err, loc);
                    return None;
                }
            }
            Err(_) if self.known.contains_key(name) => {
                // the kernel has said what this made: the board takes its word
                if let Some(facts) = self.known.get(name).copied() {
                    if let Err(err) = self.board.record_build(id, FeatureState::Built(facts)) {
                        self.board_problem(err, loc);
                        return None;
                    }
                    self.settled.push(name.to_owned());
                }
            }
            Err(gap) => {
                // one per feature written: never saturates
                self.unpredicted = self.unpredicted.saturating_add(1);
                if let Err(err) = self.board.record_build(id, FeatureState::Unpredicted(gap)) {
                    self.board_problem(err, loc);
                    return None;
                }
                let crossing = if matches!(gap, Gap::NeedsRehearsal(_)) {
                    self.board
                        .crossing(id)
                        .and_then(|c| self.board.label(c))
                        .map(str::to_owned)
                } else {
                    None
                };
                self.problem(
                    ProblemKind::Unpredicted {
                        word: e.name.clone(),
                        gap,
                        crossing,
                    },
                    loc,
                );
            }
        }
        Some(())
    }

    /// The one pad the history rests on, and its outline: what a pocket or a
    /// pattern is judged against. `None` where there is more than one pad, or
    /// where a number is the kernel's (a face, the centre of a face).
    pub(crate) fn base_pad(&self) -> Option<BasePad> {
        // the body the history is in: its tip and the base each rests on,
        // so a blank's or a boolean's body is judged on its own (T4.3)
        let mut body = Vec::new();
        let mut at = self.board.tip(end(&self.board));
        while let Some(f) = at {
            body.push(f);
            at = Order::base(&self.board, f);
        }
        let mine = |n: Option<NodeId>| body.is_empty() || n.is_some_and(|n| body.contains(&n));
        // the pads written: lowered, with their length, or held on a `?` length
        let lowered = self.program.items.iter().filter_map(|i| match i {
            Item::Feature(f) if f.kind == FeatureKind::Pad => Some((
                f.profile.as_str(),
                f.length,
                None,
                self.board.find(&f.label),
            )),
            Item::Feature(_) | Item::Sketch(_) => None,
        });
        let waiting = self
            .held_pads
            .iter()
            .map(|(n, profile)| (profile.as_str(), None, Some(*n), Some(*n)));
        let lowered: Vec<_> = lowered.filter(|(_, _, _, n)| mine(*n)).collect();
        let waiting: Vec<_> = waiting.filter(|(_, _, _, n)| mine(*n)).collect();
        let (lowered, waiting) = (lowered.into_iter(), waiting.into_iter());
        let mut pads = lowered.chain(waiting);
        let (Some((profile, length, held, node)), None) = (pads.next(), pads.next()) else {
            return None;
        };
        let base = self.sketch_item(profile)?;
        if held.is_none() && length.is_none() {
            return None;
        }
        if base.support.is_some() || base.profiles.iter().any(|p| p.centre_of.is_some()) {
            return None;
        }
        let outlines = base
            .profiles
            .iter()
            .zip(&base.parents)
            .filter(|(_, parent)| parent.is_none())
            .map(|(p, _)| p.clone())
            .collect();
        Some(BasePad {
            bottom: base.offset,
            top: length.map(|l| base.offset + l),
            outlines,
            held,
            node,
        })
    }

    pub(crate) fn sketch_item(&self, label: &str) -> Option<&crate::program::SketchItem> {
        self.program.items.iter().find_map(|i| match i {
            Item::Sketch(s) if s.label == label => Some(s),
            Item::Sketch(_) | Item::Feature(_) => None,
        })
    }

    /// A sketch's profiles where they lie in its frame: a profile placed by the
    /// centre of a face is placed there once the kernel has shaped the face.
    pub(crate) fn profiles_in_frame(
        &self,
        sketch: &SketchItem,
        frame: Frame,
    ) -> Option<Vec<Profile>> {
        sketch
            .profiles
            .iter()
            .map(|p| match p.centre_of {
                None => Some(p.clone()),
                Some(r) => match self.board.resolution(r)? {
                    Resolution::Resolved(set) => match set.faces() {
                        [face] => Some(Profile {
                            at: frame.local(face.centre),
                            centre_of: None,
                            ..p.clone()
                        }),
                        _ => None,
                    },
                    Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_) => None,
                },
            })
            .collect()
    }

    /// A sketch's outlines (not its holes) where they lie, with its frame.
    pub(crate) fn outlines_of(&self, label: &str) -> Option<(Frame, Vec<Profile>)> {
        let sketch = self.sketch_item(label)?;
        let frame = self.board.find(label).and_then(|id| self.board.frame(id))?;
        let profiles = self.profiles_in_frame(sketch, frame)?;
        Some((
            frame,
            profiles
                .into_iter()
                .zip(&sketch.parents)
                .filter(|(_, parent)| parent.is_none())
                .map(|(p, _)| p)
                .collect(),
        ))
    }

    /// The footprint of a pocket by `sketch`, as far as the numbers say.
    pub(crate) fn pocket_footprint(
        &self,
        sketch: NodeId,
        terminator: Option<Terminator>,
    ) -> Option<Footprint> {
        let depth = match terminator? {
            Terminator::Through => None,
            Terminator::Depth(d) => Some(d),
            Terminator::UpTo(_) => return None,
        };
        let (frame, outlines) = self.outlines_of(self.sketch_labels.get(&sketch)?)?;
        footprint(frame, &outlines, depth)
    }

    /// The footprint of a pattern: every copy, to the depth of the pocket it repeats.
    pub(crate) fn pattern_footprint(
        &self,
        source: &str,
        count: u32,
        kind: &PatternKind,
    ) -> Option<Footprint> {
        let (frame, set) = self.placed(source)?;
        let centre = self.turn_centre(kind, frame)?;
        let all: Vec<Profile> = copies(&set, count, kind, centre)?
            .into_iter()
            .flatten()
            .collect();
        // the pocket at the root of the patterns: its depth, or through
        let mut root = source.to_owned();
        let pocket = loop {
            let item = self.program.items.iter().find_map(|i| match i {
                Item::Feature(f) if f.label == root => Some(f),
                Item::Feature(_) | Item::Sketch(_) => None,
            })?;
            match &item.pattern {
                Some(p) => root = p.source.clone(),
                None => break item,
            }
        };
        if pocket.up_to.is_some() {
            return None;
        }
        footprint(frame, &all, pocket.length)
    }

    /// Where the profiles of a pocket, or of the copies a pattern makes of it, lie
    /// in the frame of the pocket's sketch; `None` where a place is the kernel's.
    pub(crate) fn placed(&self, label: &str) -> Option<(Frame, Vec<Profile>)> {
        let item = self.program.items.iter().find_map(|i| match i {
            Item::Feature(f) if f.label == label => Some(f),
            Item::Feature(_) | Item::Sketch(_) => None,
        })?;
        match (&item.pattern, item.kind) {
            (Some(p), FeatureKind::Pattern) => {
                let (frame, source) = self.placed(&p.source)?;
                let centre = self.turn_centre(&p.kind, frame)?;
                Some((
                    frame,
                    copies(&source, p.count, &p.kind, centre)?
                        .into_iter()
                        .flatten()
                        .collect(),
                ))
            }
            (None, FeatureKind::Pocket) => {
                let sketch = self.sketch_item(&item.profile)?;
                let frame = self
                    .board
                    .find(&item.profile)
                    .and_then(|id| self.board.frame(id))?;
                let mut out = Vec::new();
                for (p, parent) in sketch.profiles.iter().zip(&sketch.parents) {
                    if p.centre_of.is_some() {
                        return None;
                    }
                    if parent.is_none() {
                        out.push(p.clone());
                    }
                }
                Some((frame, out))
            }
            _ => None,
        }
    }

    /// Whether the copies of a pattern lie apart from each other and from what it
    /// repeats, and inside the face they enter: then each is the source's delta again.
    pub(crate) fn copies_are_disjoint(&self, source: &str, count: u32, kind: &PatternKind) -> bool {
        let (Some(pad), Some((frame, set))) = (self.base_pad(), self.placed(source)) else {
            return false;
        };
        let Some(copies) = self
            .turn_centre(kind, frame)
            .and_then(|centre| copies(&set, count, kind, centre))
        else {
            return false;
        };
        let all: Vec<Profile> = copies.into_iter().flatten().collect();
        // each copy against every one after it
        let mut rest = all.as_slice();
        let apart = std::iter::from_fn(|| {
            let (a, later) = rest.split_first()?;
            rest = later;
            Some((a, later))
        })
        .all(|(a, later)| later.iter().all(|b| a.apart(b)));
        apart && pad.inside(frame, &all).is_some()
    }

    /// The point of a sketch drawn in `frame` a turn is about: its origin, or
    /// where a datum axis parallel to its normal passes through it. `None` for
    /// an axis that is not resolved, or not square to the sketch.
    pub(crate) fn turn_centre(&self, kind: &PatternKind, frame: Frame) -> Option<(f64, f64)> {
        match kind {
            PatternKind::Linear { .. } | PatternKind::Polar { about: None } => Some((0.0, 0.0)),
            PatternKind::Polar { about: Some(label) } => {
                let d = self
                    .board
                    .iter::<DatumId>()
                    .into_iter()
                    .find(|d| self.board.get(*d).map(Datum::name) == Some(label.as_str()))?;
                let axis = self.board.datum_frame(d)?;
                let along = axis.n()[0] * frame.n()[0]
                    + axis.n()[1] * frame.n()[1]
                    + axis.n()[2] * frame.n()[2];
                ((along.abs() - 1.0).abs() <= 1e-9).then(|| frame.local(axis.origin()))
            }
        }
    }

    /// `linear` and `polar`: repeat a feature. The count, the spacing and the
    /// direction are named values; the feature is the solid it is given, and
    /// it must be the tip, or the copies may meet what came after it.
    pub(crate) fn pattern(
        &mut self,
        e: &Entry,
        polar: bool,
        label: Option<String>,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        if args.len() == 2 {
            return self.repeat(e, polar, args, named, loc);
        }
        let [repeated] = args else {
            return None;
        };
        // `:from` turns a sketch's set; a feature's copies are turned by their datum
        if named.iter().any(|n| n.key == "from") {
            self.problem(
                ProblemKind::NamedValue {
                    word: e.name.clone(),
                    key: "from".to_owned(),
                    why: NamedWhy::Unknown,
                },
                loc,
            );
            return None;
        }
        // a feature's copies are counted (`:count`): only a repeat in the
        // sketch takes its count from the stack
        if !named.iter().any(|n| n.key == "count") {
            self.problem(
                ProblemKind::NamedValue {
                    word: e.name.clone(),
                    key: "count".to_owned(),
                    why: NamedWhy::Missing,
                },
                loc,
            );
        }
        self.labelled = true;
        let bind = label.as_ref().map(|n| self.path(n));
        if let Some(path) = &bind
            && let Some(clash) = self.clash(path)
        {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Unknown,
                    },
                );
            }
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let Some(source) = repeated.value.solid() else {
            return Some(vec![Value::Unknown]);
        };
        // a number given as `?`, or an axis that waits on one: the pattern is an
        // open question on the board (Law 12), and the step needs the value
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        let about = named_name(named, "about")
            .filter(|_| polar)
            .and_then(|n| self.datum_axis(n));
        let hole = named_hole(named)
            .map(|(key, ty, at)| {
                (
                    Query {
                        node: name.clone(),
                        missing: format!("the `:{key}` of {} `{name}`", e.name),
                        kind: ty.name(),
                    },
                    at,
                )
            })
            .or_else(|| match about.and_then(|d| self.board.resolution(d)) {
                Some(Resolution::Pending(q)) => Some((q.clone(), loc)),
                Some(Resolution::Resolved(_) | Resolution::Ambiguous(_) | Resolution::Lost(_))
                | None => None,
            });
        if let Some((query, at)) = hole {
            if let Some(clash) = self.clash(&name) {
                self.problem(clash, loc);
                return None;
            }
            let tip = self.board.tip(end(&self.board));
            let id = self.board.add_feature(name.clone(), FeatureKind::Pattern);
            let done = tip
                .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
                .and_then(|()| self.board.record_fact(id, NodeFact::Pending(query)));
            if let Err(err) = done {
                self.board_problem(err, loc);
                return None;
            }
            self.hole_locs.push((id, at));
            self.settle(id, &name, e, loc)?;
            self.program.complete = false;
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Solid(id),
                    },
                );
            }
            return Some(vec![Value::Solid(id)]);
        }
        // the numbers: how many, how far apart, along which axis
        // a whole number of copies, one or more, that a count can hold
        let count = match named_num(named, "count").map(Count::parse) {
            Some(None) => {
                self.problem(
                    ProblemKind::NotACount {
                        word: e.name.clone(),
                    },
                    loc,
                );
                return None;
            }
            Some(Some(c)) => Some(c),
            None => None,
        };
        let spacing = named_num(named, "spacing");
        if let Some(s) = spacing
            && s <= 0.0
        {
            self.problem(
                ProblemKind::NotAMagnitude {
                    word: e.name.clone(),
                    operand: "spacing",
                },
                loc,
            );
            return None;
        }
        let key = if polar { "about" } else { "along" };
        let given = named_name(named, key);
        // a row runs along x or y; a turn is about z, or a datum axis by name
        let kind = match (polar, given, spacing) {
            (false, Some("x"), Some(spacing)) => Some(PatternKind::Linear {
                along: Axis::X,
                spacing,
            }),
            (false, Some("y"), Some(spacing)) => Some(PatternKind::Linear {
                along: Axis::Y,
                spacing,
            }),
            (true, Some("z"), _) => Some(PatternKind::Polar { about: None }),
            (true, Some(n), _) if n != "x" && n != "y" => match self.datum_axis(n) {
                Some(d) => {
                    if let Some(why) = self.board.datum_refusal(d) {
                        let face = self.board.get(d).and_then(Datum::from)?;
                        self.problem(
                            ProblemKind::ReferenceRefused {
                                word: e.name.clone(),
                                reference: self.board.describe_ref(face),
                                why,
                                detail: self.board.describe_resolution(face),
                            },
                            loc,
                        );
                        return None;
                    }
                    Some(PatternKind::Polar {
                        about: self.board.get(d).map(Datum::name).map(str::to_owned),
                    })
                }
                None => None,
            },
            _ => None,
        };
        let (Some(count), Some(kind)) = (count, kind) else {
            // a missing or wrong named value was reported with the word's named values,
            // and `z` for a row or `x` for a turn is refused here
            if count.is_some()
                && let Some(n) = given
                && (matches!(n, "x" | "y" | "z") || (!polar && self.datum_axis(n).is_some()))
            {
                self.problem(
                    ProblemKind::NamedValue {
                        word: e.name.clone(),
                        key: key.to_owned(),
                        why: NamedWhy::NotAnAxis(n.to_owned()),
                    },
                    loc,
                );
            }
            return None;
        };
        if let Some(clash) = self.clash(&name) {
            let problem = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(problem, loc);
            return None;
        }
        let count = count.get();
        let source_label = self.board.label(source)?.to_owned();
        let disjoint = self.copies_are_disjoint(&source_label, count, &kind);
        let print = self.pattern_footprint(&source_label, count, &kind);
        let tip = self.board.tip(end(&self.board));
        let id = self.board.add_feature(name.clone(), FeatureKind::Pattern);
        let done = tip
            .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
            .and_then(|()| {
                self.board
                    .record_fact(id, NodeFact::Pattern(Pattern::new(source, count, disjoint)))
            })
            .and_then(|()| {
                print.map_or(Ok(()), |fp| {
                    self.board.record_fact(id, NodeFact::Footprint(fp))
                })
            });
        if let Err(err) = done {
            self.board_problem(err, loc);
            return None;
        }
        self.settle(id, &name, e, loc)?;
        if self.board.blocked_by(id).is_some() {
            self.program.complete = false;
        } else {
            self.program.items.push(Item::Feature(FeatureItem {
                label: name,
                kind: FeatureKind::Pattern,
                profile: String::new(),
                length: spacing,
                edges: None,
                up_to: None,
                pattern: Some(PatternItem {
                    source: source_label,
                    count,
                    kind,
                }),
                turn: None,
                blank: false,
                operands: None,
                import: None,
            }));
        }
        if let Some(path) = bind {
            self.names.insert(
                path,
                Slot {
                    ty: Ty::Solid,
                    value: Value::Solid(id),
                },
            );
        }
        Some(vec![Value::Solid(id)])
    }

    /// How far a pocket goes, as far as the numbers written say.
    ///
    /// Through is taken as it was written. To a depth, the solid below must be
    /// the one pad of the history, the sketch must lie on a face of it (the top,
    /// the bottom, or a side of a rectangular pad) facing out, and every outline
    /// of the profile must lie strictly inside that face: then the pocket is
    /// blind if the depth is short of the material behind the face and through
    /// if it is not. Anything else (a face the kernel names, a profile that may
    /// reach the edge of the face, a pad not alone) is the kernel's to say.
    ///
    /// Through a pad whose length is `?`, from a sketch facing up, it goes all
    /// the way through while the pad's top stays at or below the sketch: that
    /// bound is returned with the cut, by the pad's node; from a sketch facing
    /// down at or below the pad's bottom, it goes through whatever the length.
    pub(crate) fn pocket_cut(
        &self,
        sketch: NodeId,
        terminator: Option<Terminator>,
        name: &str,
    ) -> (Cut, Option<(NodeId, String)>) {
        let outlines = || {
            self.sketch_labels
                .get(&sketch)
                .and_then(|l| self.outlines_of(l))
        };
        let depth = match terminator {
            Some(Terminator::Through) | None => {
                // a profile that reaches the edge of the pad notches it rather
                // than piercing it: not the through entry, the kernel's to say
                let pad = self.base_pad();
                let notch = pad
                    .as_ref()
                    .zip(outlines())
                    .and_then(|(pad, (frame, o))| pad.reaches_the_edge(frame, &o));
                if notch == Some(true) {
                    return (Cut::Unknown, None);
                }
                let Some((pad, n)) = pad.and_then(|p| p.held.map(|n| (p, n))) else {
                    // through only where the profile is judged inside the
                    // faces it passes (gen-33, cad-core-007 ruling 1)
                    return if notch == Some(false) {
                        (Cut::Through, None)
                    } else {
                        (Cut::Unknown, None)
                    };
                };
                let Some((frame, _)) = outlines() else {
                    return (Cut::Unknown, None);
                };
                return match world_axis(frame.n()) {
                    Some((2, sign)) if sign > 0.0 && frame.level() > pad.bottom + 1e-7 => (
                        Cut::Through,
                        Some((
                            n,
                            format!(
                                "the length ≤ {} mm, so `{name}` goes through it",
                                frame.level() - pad.bottom
                            ),
                        )),
                    ),
                    Some((2, sign)) if sign < 0.0 && -frame.level() <= pad.bottom + 1e-7 => {
                        (Cut::Through, None)
                    }
                    Some(_) | None => (Cut::Unknown, None),
                };
            }
            Some(Terminator::UpTo(_)) => return (Cut::Unknown, None),
            Some(Terminator::Depth(d)) => d,
        };
        // into a face of an import, where its shape says the material is
        // there (REG-A5)
        if let (None, Some((frame, outlines))) = (self.base_pad(), outlines())
            && self.blind_into_import(sketch, frame, &outlines, depth)
        {
            return (Cut::Blind, None);
        }
        let (Some(pad), Some((frame, outlines))) = (self.base_pad(), outlines()) else {
            return (Cut::Unknown, None);
        };
        let Some(face) = pad.inside(frame, &outlines) else {
            return (Cut::Unknown, None);
        };
        let Some(thickness) = face.thickness else {
            return (Cut::Unknown, None);
        };
        if depth < thickness - 1e-7 {
            (Cut::Blind, None)
        } else {
            (Cut::Through, None)
        }
    }

    /// A through pocket by a sketch whose one circle's diameter is `?`: it is
    /// a through hole while the circle stays strictly inside the face it
    /// enters, so its diameter below twice the room from its centre to the
    /// face's edge, the bound returned by the sketch's node. Its footprint is
    /// the circle at that bound, which holds every circle short of it, so a
    /// later cut is judged against all of them. Anything else (to a depth, a
    /// sketch with more in it, a centre the kernel has not placed, a sketch
    /// not on the face) is the kernel's to say once the value is given.
    pub(crate) fn held_cut(
        &self,
        sketch: NodeId,
        item: &crate::program::SketchItem,
        terminator: Option<Terminator>,
        name: &str,
    ) -> (Option<Footprint>, Cut, Option<(NodeId, String)>) {
        let unknown = (None, Cut::Unknown, None);
        if terminator != Some(Terminator::Through) {
            return unknown;
        }
        let Some(frame) = self.board.frame(sketch) else {
            return unknown;
        };
        let (Some(profiles), Some(pad)) = (self.profiles_in_frame(item, frame), self.base_pad())
        else {
            return unknown;
        };
        let ([circle], None) = (profiles.as_slice(), pad.held) else {
            return unknown;
        };
        // on the face it enters, facing out of it
        let Some(face) = pad.entry(frame) else {
            return unknown;
        };
        let Some(centre) = in_world(circle, frame, face.a, face.b).map(|w| w.at) else {
            return unknown;
        };
        let room = face
            .region
            .iter()
            .filter_map(|r| r.room(centre))
            .fold(0.0, f64::max);
        if room <= 1e-7 {
            return unknown;
        }
        let d = 2.0 * room;
        let bounded = Profile::circle(circle.at, d);
        (
            footprint(frame, &[bounded], None),
            Cut::Through,
            Some((
                sketch,
                format!("Ø < {d} mm, so `{name}` stays strictly inside the face it enters"),
            )),
        )
    }

    /// A pocket to a depth given as `?`: blind while the depth is short of the
    /// material behind the face it enters, every outline strictly inside the
    /// face; that bound is returned by the pocket's node, and its footprint is
    /// the cut at the bound. Anything else needs the value.
    pub(crate) fn held_depth(
        &self,
        id: NodeId,
        sketch: NodeId,
        name: &str,
    ) -> (Option<Footprint>, Cut, Option<(NodeId, String)>) {
        let unknown = (None, Cut::Unknown, None);
        let Some((frame, outlines)) = self
            .sketch_labels
            .get(&sketch)
            .and_then(|l| self.outlines_of(l))
        else {
            return unknown;
        };
        let Some(face) = self.base_pad().and_then(|p| p.inside(frame, &outlines)) else {
            return unknown;
        };
        let Some(thickness) = face.thickness else {
            return unknown;
        };
        (
            footprint(frame, &outlines, Some(thickness)),
            Cut::Blind,
            Some((
                id,
                format!("the depth < {thickness} mm, so `{name}` stays blind"),
            )),
        )
    }

    /// Add a feature on the profile: based on the tip, built as the board predicts.
    /// Its label is `:as <name>` or the word, scoped like any name; labels are
    /// unique, so a second default label is `NameRequired`, and `:as` also binds
    /// the result as a name.
    pub(crate) fn feature(
        &mut self,
        e: &Entry,
        loc: Loc,
        kind: FeatureKind,
        label: Option<String>,
        profile: &Slot,
        reach: Reach,
    ) -> Option<Vec<Value>> {
        let (length, terminator, hole) = match reach {
            Reach::Pad(length) | Reach::Blank(length) => (length, None, None),
            Reach::Pocket(Some(Terminator::Depth(d))) => {
                (Some(d), Some(Terminator::Depth(d)), None)
            }
            Reach::Pocket(t) => (None, t, None),
            Reach::Pending(what, at) => (None, None, Some((what, at))),
            Reach::Turn(_) => (None, None, None),
        };
        let turn = match reach {
            Reach::Turn(axis) => Some(axis),
            Reach::Pad(_) | Reach::Pocket(_) | Reach::Pending(..) | Reach::Blank(_) => None,
        };
        // a blank stands on nothing: a body of its own (T4.3)
        let blank = matches!(reach, Reach::Blank(_));
        self.labelled = true;
        let bind = label.as_ref().map(|n| self.path(n));
        if let Some(path) = &bind
            && let Some(clash) = self.clash(path)
        {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            if let Some(path) = bind {
                self.names.insert(
                    path,
                    Slot {
                        ty: Ty::Solid,
                        value: Value::Unknown,
                    },
                );
            }
            return Some(vec![Value::Unknown]);
        }
        let sketch = self.free_sketch(profile, loc)?;
        let name = self.path(label.as_deref().unwrap_or(&e.name));
        if let Some(clash) = self.clash(&name) {
            let problem = if label.is_none() {
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                }
            } else {
                clash
            };
            self.problem(problem, loc);
            return None;
        }
        // through, a ring would cut its core free: two solids, never left to the kernel
        if kind == FeatureKind::Pocket
            && terminator == Some(Terminator::Through)
            && let Some(sketch_label) = self.sketch_labels.get(&sketch)
            && self
                .sketch_item(sketch_label)
                .is_some_and(|s| s.parents.iter().any(Option::is_some))
        {
            self.problem(
                ProblemKind::WouldSplitSolid {
                    word: e.name.clone(),
                    sketch: sketch_label.clone(),
                },
                loc,
            );
            return None;
        }
        let tip = self.board.tip(end(&self.board)).filter(|_| !blank);
        // a pocket cuts against its sketch's normal: with all the material on
        // the other side of the plane, it cuts nothing (cad-core-023 P2)
        if kind == FeatureKind::Pocket
            && let Some(t) = tip
            && let Some(sketch_label) = self.sketch_labels.get(&sketch)
            && let Some(detail) = self.cuts_nothing(sketch_label, t)
        {
            self.problem(
                ProblemKind::CutsNothing {
                    word: e.name.clone(),
                    sketch: sketch_label.clone(),
                    detail,
                },
                loc,
            );
            return None;
        }
        // a groove whose section ends level with a face of the solid it cuts
        // (a blind socket's mouth on the face it enters): built, but the
        // kernel's faces there are not byte-stable (Appendix A, cad-core-026
        // finding 2), so it is said where it is written
        if kind == FeatureKind::Groove
            && let (Some(t), Some(axis)) = (tip, turn)
            && let Some(r) = self.groove_reach(sketch, axis)
            && let Some(at) = self.face_at_end(t, r.axis, r.span, r.centre, r.out)
        {
            self.problem(
                ProblemKind::SectionOnFace {
                    name: name.clone(),
                    axis: ["x", "y", "z"].get(r.axis).copied().unwrap_or("?"),
                    at: format!("{at}"),
                },
                loc,
            );
        }
        let id = self.board.add_feature(name.clone(), kind);
        let linked = tip
            .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
            .and_then(|()| self.board.link(EdgeKind::ProfileOf, sketch, id))
            .and_then(|()| {
                if blank {
                    self.board.record_fact(id, NodeFact::Blank)
                } else {
                    Ok(())
                }
            });
        if let Err(err) = linked {
            self.board_problem(err, loc);
            return None;
        }
        if let Some(axis) = turn {
            if let Err(err) = self.board.record_fact(id, NodeFact::Turn(axis)) {
                self.board_problem(err, loc);
                return None;
            }
            if kind == FeatureKind::Groove
                && let Some(fp) = self.groove_footprint(sketch, axis)
                && let Err(err) = self.board.record_fact(id, NodeFact::Footprint(fp))
            {
                self.board_problem(err, loc);
                return None;
            }
        }
        if let Some((what, at)) = hole
            && !self.hold(
                id,
                format!("the {what} of {} `{name}`", e.name),
                Ty::Length,
                at,
            )
        {
            return None;
        }
        // a pad of `?` length is a base whose outline is known
        if kind == FeatureKind::Pad
            && hole.is_some()
            && let Some(sketch_label) = self.sketch_labels.get(&sketch)
        {
            self.held_pads.push((id, sketch_label.clone()));
        }
        // a pad's prism, where its sketch's frame and outlines give it (what
        // a face sketch's frame is stated from, T5.0); and whether it stands
        // on a face of the one pad before it (REG-A4)
        if kind == FeatureKind::Pad
            && hole.is_none()
            && let Some(l) = length
        {
            // judged on the kernel's shape first (REG-A3), then on the pad
            // before it (REG-A4)
            let clear = if !blank && tip.is_some() {
                self.boss_clear(sketch, tip, l)
            } else {
                None
            };
            let judged = clear.is_some();
            let boss = clear.or_else(|| {
                if !blank && tip.is_some() {
                    self.boss(sketch, l)
                } else {
                    None
                }
            });
            let stood = boss.is_some();
            let print = boss.or_else(|| {
                let (frame, outlines) = self.outlines_of(self.sketch_labels.get(&sketch)?)?;
                standing(frame, &outlines, l)
            });
            let recorded = print
                .map_or(Ok(()), |p| {
                    self.board.record_fact(id, NodeFact::Footprint(p))
                })
                .and_then(|()| {
                    if stood {
                        self.board.record_fact(id, NodeFact::Boss)
                    } else {
                        Ok(())
                    }
                })
                .and_then(|()| {
                    if judged {
                        self.board.record_fact(id, NodeFact::Clear)
                    } else {
                        Ok(())
                    }
                });
            if let Err(err) = recorded {
                self.board_problem(err, loc);
                return None;
            }
        }
        if kind == FeatureKind::Pocket {
            let held = self
                .held_sketches
                .iter()
                .find(|(n, _)| *n == sketch)
                .map(|(_, item)| item.clone());
            // a circle through, judged on the kernel's shape (REG-A1 as
            // ruled on cad-core-008): through, entry to exit
            let clear = match (hole, &held, terminator) {
                (None, None, Some(Terminator::Through) | None) => self.through_clear(sketch, tip),
                (None, None, Some(Terminator::Depth(_) | Terminator::UpTo(_)))
                | (None, Some(_), _)
                | (Some(_), _, _) => None,
            };
            let on_shape = clear.is_some();
            let (print, cut, bound) = match (hole, held, clear) {
                (None, None, Some(print)) => (Some(print), Cut::Through, None),
                (None, Some(item), _) => self.held_cut(sketch, &item, terminator, &name),
                (None, None, None) => {
                    let (cut, bound) = self.pocket_cut(sketch, terminator, &name);
                    (self.pocket_footprint(sketch, terminator), cut, bound)
                }
                (Some(_), _, _) => self.held_depth(id, sketch, &name),
            };
            if on_shape && let Err(err) = self.board.record_fact(id, NodeFact::Clear) {
                self.board_problem(err, loc);
                return None;
            }
            if let Some(fp) = print
                && let Err(err) = self.board.record_fact(id, NodeFact::Footprint(fp))
            {
                self.board_problem(err, loc);
                return None;
            }
            if cut != Cut::Through
                && let Err(err) = self.board.record_fact(id, NodeFact::Cut(cut))
            {
                self.board_problem(err, loc);
                return None;
            }
            // what the cut is was judged against the pad it goes into (its
            // depth against the material behind the face), or carried past a
            // value another step waits on: it `depends-on` that step
            // (cad-asm-005 ruling 2, as edges)
            let judged = matches!(
                (terminator, hole, cut),
                (Some(Terminator::Depth(_)), _, Cut::Blind | Cut::Through)
                    | (_, Some(_), Cut::Blind)
            );
            let on: Vec<NodeId> = judged
                .then(|| self.base_pad().and_then(|p| p.node))
                .flatten()
                .into_iter()
                .chain(
                    bound
                        .as_ref()
                        .map(|(m, _)| *m)
                        .filter(|m| *m != id && *m != sketch),
                )
                .collect();
            for m in on {
                if let Err(err) = self.board.link(EdgeKind::DependsOn, id, m) {
                    self.board_problem(err, loc);
                    return None;
                }
            }
            self.bounds.extend(bound);
        }
        self.settle(id, &name, e, loc)?;
        let up_to = match terminator {
            Some(Terminator::UpTo(face)) => Some(face),
            Some(Terminator::Through | Terminator::Depth(_)) | None => None,
        };
        // a feature that holds or waits on a `?` is not lowered: the program has a hole
        let waits = self.board.blocked_by(id).is_some();
        match (self.sketch_labels.get(&sketch), kind, length) {
            _ if waits => self.program.complete = false,
            (Some(sketch_label), FeatureKind::Pad, Some(_))
            | (Some(sketch_label), FeatureKind::Pocket, _)
            | (Some(sketch_label), FeatureKind::Revolve | FeatureKind::Groove, _) => {
                self.program.items.push(Item::Feature(FeatureItem {
                    label: name,
                    kind,
                    profile: sketch_label.clone(),

                    length,
                    edges: None,
                    up_to,
                    pattern: None,
                    turn,
                    blank,
                    operands: None,
                    import: None,
                }));
            }
            _ => self.program.complete = false,
        }
        if let Some(path) = bind {
            self.names.insert(
                path,
                Slot {
                    ty: Ty::Solid,
                    value: Value::Solid(id),
                },
            );
        }
        Some(vec![Value::Solid(id)])
    }
}

/// A sketch of one circle on a planar face, on the kernel's shape of the
/// solid the step goes into (T5.1): what a through cut or a boss of it is
/// judged by.
struct OnFace<'a> {
    face: &'a cad_board::api::shape::FaceInfo,
    shape: &'a cad_board::api::shape::Shape,
    centre: [f64; 3],
    r: f64,
    frame: Frame,
    outlines: Vec<Profile>,
}
