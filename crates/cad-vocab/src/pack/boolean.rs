//! The solid operations (T4.3 step 2; V&S Lexicon model, solid ops): `fuse`,
//! `cut` and `common` of two solids, each the last made of its body, and
//! `blank`, a pad on nothing that starts a body of its own. How the two
//! solids lie is judged from the numbers written, as a pocket is against
//! the pad it goes into: apart, one strictly inside the other's pad, or a
//! prism through or into the base's pad as a pocket would go; anything else
//! is the kernel's to say (Law 14).

use crate::check::{Machine, Mode, Reach, Slot, Value, end, in_world, world_axis};
use crate::geom::{Profile, ProfileKind};
use crate::lexicon::Entry;
use crate::problem::ProblemKind;
use crate::program::{FeatureItem, Item};
use crate::types::{Loc, Ty};
use cad_board::api::{
    board::{HistoryNode, Meeting, NodeFact, NodeId, SolidOp},
    core::{Ops, Order},
    kinds::{EdgeKind, FeatureKind},
    shape::{Footprint, Region},
};

/// The material a pad makes, in the world: along world axis `k` over
/// `span`, its outlines in the two other axes (a box over-approximates
/// nothing here: the prism is the pad).
pub(crate) struct Prism {
    k: usize,
    span: (f64, f64),
    outlines: Vec<Profile>,
}

const TOL: f64 = 1e-7;

impl Prism {
    /// The box it fills: least and greatest corners, world axes.
    fn bounds(&self) -> ([f64; 3], [f64; 3]) {
        let (a, b) = plane(self.k);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in &self.outlines {
            let ((x0, y0), (x1, y1)) = p.bounds();
            for (i, l, h) in [(a, x0, x1), (b, y0, y1)] {
                if let Some(v) = lo.get_mut(i) {
                    *v = v.min(l);
                }
                if let Some(v) = hi.get_mut(i) {
                    *v = v.max(h);
                }
            }
        }
        if let (Some(l), Some(h)) = (lo.get_mut(self.k), hi.get_mut(self.k)) {
            *l = self.span.0;
            *h = self.span.1;
        }
        (lo, hi)
    }

    /// Whether a box lies strictly inside the prism's material: its span
    /// along the axis strictly inside, its extent in the plane strictly
    /// inside the one outline.
    fn holds_box(&self, (lo, hi): ([f64; 3], [f64; 3])) -> bool {
        let (a, b) = plane(self.k);
        let [outline] = self.outlines.as_slice() else {
            return false;
        };
        let get = |v: [f64; 3], i: usize| v.get(i).copied().unwrap_or(f64::NAN);
        let along = get(lo, self.k) > self.span.0 + TOL && get(hi, self.k) < self.span.1 - TOL;
        let face = Profile::rect(
            (get(lo, a), get(lo, b)),
            get(hi, a) - get(lo, a),
            get(hi, b) - get(lo, b),
        );
        along && face.inside(outline)
    }
}

/// The two world axes square to axis `k`, in order.
fn plane(k: usize) -> (usize, usize) {
    match k {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    }
}

/// Whether two boxes lie strictly apart along some axis.
fn apart(a: ([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3])) -> bool {
    (0..3).any(|i| {
        let g = |v: [f64; 3]| v.get(i).copied().unwrap_or(f64::NAN);
        g(a.1) < g(b.0) - TOL || g(b.1) < g(a.0) - TOL
    })
}

impl Machine<'_> {
    /// `blank`: a pad on nothing, a body of its own.
    pub(crate) fn blank(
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
        self.feature(
            e,
            loc,
            FeatureKind::Pad,
            label,
            sketch,
            Reach::Blank(length.value.num()),
        )
    }

    /// The prism a pad makes, where its numbers are given: its sketch's
    /// outlines where they lie, swept the pad's length out of the sketch.
    fn prism(&self, pad: NodeId) -> Option<Prism> {
        let label = self.board.label(pad)?;
        let item = self.program.items.iter().find_map(|i| match i {
            Item::Feature(f) if f.label == label && f.kind == FeatureKind::Pad => Some(f),
            Item::Feature(_) | Item::Sketch(_) => None,
        })?;
        let length = item.length?;
        let sketch = self.sketch_item(&item.profile)?;
        if sketch.parents.iter().any(Option::is_some) {
            return None;
        }
        let (frame, outlines) = self.outlines_of(&item.profile)?;
        let (k, sign) = world_axis(frame.n())?;
        let (a, b) = plane(k);
        let outlines = outlines
            .iter()
            .map(|p| in_world(p, frame, a, b))
            .collect::<Option<Vec<Profile>>>()?;
        let c = *frame.origin().get(k)?;
        let span = if sign > 0.0 {
            (c, c + length)
        } else {
            (c - length, c)
        };
        Some(Prism { k, span, outlines })
    }

    /// A feature's kind, if it is a feature.
    pub(crate) fn kind_of(&self, id: NodeId) -> Option<FeatureKind> {
        match self.board.get(id)? {
            HistoryNode::Feature { kind, .. } => Some(*kind),
            HistoryNode::Sketch { .. } => None,
        }
    }

    /// The features of the body a solid ends, from its first, through the
    /// base each rests on.
    fn chain(&self, solid: NodeId) -> Vec<NodeId> {
        let mut chain = vec![solid];
        let mut at = Order::base(&self.board, solid);
        while let Some(f) = at {
            chain.push(f);
            at = Order::base(&self.board, f);
        }
        chain.reverse();
        chain
    }

    /// The prisms a solid's material is made of, its body's first pad
    /// first: each pad of its history, and what a fuse in it added (the
    /// tool's own); a cut or a common takes away, never adds. `None` where
    /// one is not a pad whose numbers are given.
    fn members(&self, solid: NodeId) -> Option<Vec<Prism>> {
        let mut out = Vec::new();
        for f in self.chain(solid) {
            match self.kind_of(f)? {
                FeatureKind::Pad => out.push(self.prism(f)?),
                FeatureKind::Pocket
                | FeatureKind::Hole
                | FeatureKind::Groove
                | FeatureKind::Pattern
                | FeatureKind::Fillet
                | FeatureKind::Chamfer => {}
                FeatureKind::Boolean => {
                    let (_, tool) = self.board.operands(f)?;
                    let label = self.board.label(f)?;
                    let op = self.program.items.iter().find_map(|i| match i {
                        Item::Feature(item) if item.label == label => item.operands.as_ref(),
                        Item::Feature(_) | Item::Sketch(_) => None,
                    })?;
                    if op.0 == SolidOp::Fuse {
                        out.extend(self.members(tool)?);
                    }
                }
                FeatureKind::Revolve
                | FeatureKind::Loft
                | FeatureKind::Sweep
                | FeatureKind::Mirror
                | FeatureKind::Import => return None,
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// Why a pocket of the sketch `label` into `solid` cuts nothing, if it
    /// does: its plane square to a world axis, the solid's material all on
    /// the side its normal points, where a pocket cuts the other way. Judged
    /// where the solid's pads are given by numbers; else not judged.
    pub(crate) fn cuts_nothing(&self, label: &str, solid: NodeId) -> Option<String> {
        let (frame, _) = self.outlines_of(label)?;
        let (k, sign) = world_axis(frame.n())?;
        let level = *frame.origin().get(k)?;
        let (lo, hi) = self.body_box(solid)?;
        let (lo, hi) = (*lo.get(k)?, *hi.get(k)?);
        let axis = ["x", "y", "z"].get(k)?;
        let (into, beyond) = if sign > 0.0 {
            (
                lo < level - TOL,
                format!(
                    "the material is from {axis} {lo} mm up to {hi} mm, above the sketch at {axis} {level} mm, and a pocket cuts down from it"
                ),
            )
        } else {
            (
                hi > level + TOL,
                format!(
                    "the material is from {axis} {lo} mm up to {hi} mm, below the sketch at {axis} {level} mm, and a pocket cuts up from it"
                ),
            )
        };
        (!into).then_some(beyond)
    }

    /// Where a turned cut's section ends level with a face of `solid` square
    /// to its axis: a pad's end or side plane on world axis `k` at either
    /// end of `span`, where that pad lies across the ring (centre `c`,
    /// radius `r`, in the two other axes). Judged where the solid's pads are
    /// given by numbers; else not judged.
    pub(crate) fn face_at_end(
        &self,
        solid: NodeId,
        k: usize,
        span: (f64, f64),
        c: (f64, f64),
        r: f64,
    ) -> Option<f64> {
        let (a, b) = plane(k);
        let get = |p: &[f64; 3], i: usize| p.get(i).copied().unwrap_or(f64::NAN);
        self.members(solid)?.iter().find_map(|m| {
            let (lo, hi) = m.bounds();
            let across = [(a, c.0), (b, c.1)]
                .iter()
                .all(|&(i, x)| get(&lo, i) < x + r - TOL && get(&hi, i) > x - r + TOL);
            if !across {
                return None;
            }
            [span.0, span.1]
                .into_iter()
                .find(|end| (get(&lo, k) - end).abs() <= TOL || (get(&hi, k) - end).abs() <= TOL)
        })
    }

    /// The box a solid's material fills: its members', together.
    fn body_box(&self, solid: NodeId) -> Option<([f64; 3], [f64; 3])> {
        let members = self.members(solid)?;
        let mut boxes = members.iter().map(Prism::bounds);
        let first = boxes.next()?;
        Some(boxes.fold(first, |(lo, hi), (l, h)| {
            (
                std::array::from_fn(|i| {
                    lo.get(i)
                        .copied()
                        .unwrap_or(f64::NAN)
                        .min(l.get(i).copied().unwrap_or(f64::NAN))
                }),
                std::array::from_fn(|i| {
                    hi.get(i)
                        .copied()
                        .unwrap_or(f64::NAN)
                        .max(h.get(i).copied().unwrap_or(f64::NAN))
                }),
            )
        }))
    }

    /// The pad a judgement of containment is made against: a solid's
    /// first, where a box lies apart from all the rest of its members.
    fn pad_around(&self, solid: NodeId, b: ([f64; 3], [f64; 3])) -> Option<Prism> {
        let mut members = self.members(solid)?.into_iter();
        let first = members.next()?;
        members.all(|m| apart(m.bounds(), b)).then_some(first)
    }

    /// A solid's material is one pad, nothing added: its prism.
    fn lone(&self, solid: NodeId) -> Option<Prism> {
        let mut members = self.members(solid)?.into_iter();
        match (members.next(), members.next()) {
            (Some(p), None) => Some(p),
            (Some(_), Some(_)) | (None, _) => None,
        }
    }

    /// How the base and the tool lie, and the tool's footprint: the material
    /// it may take away or add, for the crossings of the cuts before it.
    fn meeting(&self, base: NodeId, tool: NodeId) -> (Meeting, Option<Footprint>) {
        let unknown = (Meeting::Unknown, None);
        let (Some(base_box), Some(tool_prism)) = (self.body_box(base), self.lone(tool)) else {
            return unknown;
        };
        let tool_box = tool_prism.bounds();
        let regions: Option<Vec<Region>> = tool_prism
            .outlines
            .iter()
            .map(|p| match &p.kind {
                ProfileKind::Rect { w, h } => Some(Region::Rect {
                    corner: p.at,
                    w: *w,
                    h: *h,
                }),
                ProfileKind::Circle { d } => Some(Region::Circle {
                    centre: p.at,
                    d: *d,
                }),
                ProfileKind::Chain(_) => {
                    let (lo, hi) = p.bounds();
                    Some(Region::Rect {
                        corner: lo,
                        w: hi.0 - lo.0,
                        h: hi.1 - lo.1,
                    })
                }
            })
            .collect();
        let print = regions.and_then(|r| Footprint::new(tool_prism.k, tool_prism.span, r));
        if apart(base_box, tool_box) {
            return (Meeting::Apart, print);
        }
        let base_prism = self.pad_around(base, tool_box);
        if base_prism.as_ref().is_some_and(|p| p.holds_box(tool_box)) {
            return (Meeting::Inside, print);
        }
        if tool_prism.holds_box(base_box) {
            return (Meeting::Around, print);
        }
        // a prism along the base's axis, its outlines strictly inside the
        // base's one: through, or into one face to a floor short of the other
        let Some(base_prism) = base_prism else {
            return (Meeting::Unknown, print);
        };
        let [outline] = base_prism.outlines.as_slice() else {
            return (Meeting::Unknown, print);
        };
        if base_prism.k != tool_prism.k || !tool_prism.outlines.iter().all(|p| p.inside(outline)) {
            return (Meeting::Unknown, print);
        }
        let ((b0, b1), (t0, t1)) = (base_prism.span, tool_prism.span);
        let below = t0 < b0 - TOL;
        let above = t1 > b1 + TOL;
        let within = |t: f64| t > b0 + TOL && t < b1 - TOL;
        let meeting = match (below, above) {
            (true, true) => Meeting::Through,
            (false, true) if within(t0) => Meeting::Blind,
            (true, false) if within(t1) => Meeting::Blind,
            (true | false, true | false) => Meeting::Unknown,
        };
        (meeting, print)
    }

    /// `fuse`, `cut`, `common`: two solids, each the last made of its body,
    /// made one by the operation; the history goes on from what it makes.
    pub(crate) fn boolean(
        &mut self,
        e: &Entry,
        op: SolidOp,
        args: &[Slot],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        let [base, tool] = args else {
            return None;
        };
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
        if base.value.is_poison() || tool.value.is_poison() {
            return Some(vec![Value::Poison]);
        }
        let (Some(a), Some(b)) = (base.value.solid(), tool.value.solid()) else {
            return Some(vec![Value::Unknown]);
        };
        let refused = |why: String| ProblemKind::Boolean {
            word: e.name.clone(),
            why,
        };
        if a == b {
            self.problem(refused("a solid with itself".to_owned()), loc);
            return None;
        }
        let tips = self.board.body_tips(end(&self.board));
        for s in [a, b] {
            if !tips.contains(&s) {
                let name = self.board.label(s).unwrap_or("?").to_owned();
                self.problem(
                    refused(format!(
                        "`{name}` is not the last made of its body: a boolean takes each solid as its body ends"
                    )),
                    loc,
                );
                return None;
            }
        }
        let (meeting, print) = self.meeting(a, b);
        // what would leave nothing is refused, never asked of the kernel
        match (op, meeting) {
            (SolidOp::Cut, Meeting::Around) => {
                self.problem(
                    refused("the tool holds all of the base: nothing is left".to_owned()),
                    loc,
                );
                return None;
            }
            (SolidOp::Common, Meeting::Apart) => {
                self.problem(
                    refused("the two lie apart: they have nothing in common".to_owned()),
                    loc,
                );
                return None;
            }
            (
                SolidOp::Fuse | SolidOp::Cut | SolidOp::Common,
                Meeting::Apart
                | Meeting::Inside
                | Meeting::Around
                | Meeting::Through
                | Meeting::Blind
                | Meeting::Unknown,
            ) => {}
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
        let id = self.board.add_feature(name.clone(), FeatureKind::Boolean);
        let done = self
            .board
            .link(EdgeKind::BaseOf, a, id)
            .and_then(|()| self.board.link(EdgeKind::ToolOf, b, id))
            .and_then(|()| self.board.link(EdgeKind::DependsOn, id, a))
            .and_then(|()| self.board.record_fact(id, NodeFact::Boolean(op, meeting)))
            .and_then(|()| {
                print.map_or(Ok(()), |p| {
                    self.board.record_fact(id, NodeFact::Footprint(p))
                })
            });
        if let Err(err) = done {
            self.board_problem(err, loc);
            return None;
        }
        self.settle(id, &name, e, loc)?;
        let (Some(base_label), Some(tool_label)) = (self.board.label(a), self.board.label(b))
        else {
            return None;
        };
        let operands = Some((op, base_label.to_owned(), tool_label.to_owned()));
        if self.board.blocked_by(id).is_some() {
            self.program.complete = false;
        } else {
            self.program.items.push(Item::Feature(FeatureItem {
                label: name,
                kind: FeatureKind::Boolean,
                profile: String::new(),
                length: None,
                edges: None,
                up_to: None,
                pattern: None,
                turn: None,
                blank: false,
                operands,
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
}
