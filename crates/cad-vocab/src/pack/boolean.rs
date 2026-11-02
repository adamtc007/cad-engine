//! The solid operations (T4.3 step 2; V&S Lexicon model, solid ops): `fuse`,
//! `cut` and `common` of two solids, each the last made of its body, and
//! `blank`, a pad on nothing that starts a body of its own. How the two
//! solids lie is judged from the numbers written, as a pocket is against
//! the pad it goes into: apart, one strictly inside the other's pad, or a
//! prism through or into the base's pad as a pocket would go; anything else
//! is the kernel's to say (Law 14).

use crate::check::{Machine, in_world, world_axis};
use crate::geom::Profile;
use crate::geom::ProfileKind;
use crate::program::Item;
use crate::types::Terminator;
use cad_board::api::{
    board::{HistoryNode, NodeId},
    core::{Ops, Order},
    kinds::FeatureKind,
    shape::Surface,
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
}

/// A hole already cut, whole round: its wall's axis (a world axis), a point
/// on it, its radius and the box its wall fills.
struct Hole {
    axis: usize,
    point: [f64; 3],
    radius: f64,
    lo: [f64; 3],
    hi: [f64; 3],
}

impl Hole {
    /// The stretch of world axis `k` it leaves in air for a tool circle of
    /// radius `r` about the line through `c` along `k`: all the wall's own
    /// span when it is coaxial and as wide; when it runs across (a bore the
    /// tool crosses), the span within which the whole disc of the tool is
    /// inside it, where its axis meets the line and it reaches both sides.
    fn covers(&self, k: usize, c: [f64; 3], r: f64) -> Option<(f64, f64)> {
        let get = |p: &[f64; 3], i: usize| p.get(i).copied().unwrap_or(f64::NAN);
        let (a, b) = plane(k);
        if self.radius < r - TOL {
            return None;
        }
        if self.axis == k {
            let off = (get(&self.point, a) - get(&c, a)).hypot(get(&self.point, b) - get(&c, b));
            return (off <= TOL).then(|| (get(&self.lo, k), get(&self.hi, k)));
        }
        let j = self.axis;
        let m = if j == a { b } else { a };
        let meets = (get(&self.point, m) - get(&c, m)).abs() <= TOL;
        let reaches =
            get(&self.lo, j) <= get(&c, j) - r + TOL && get(&self.hi, j) >= get(&c, j) + r - TOL;
        let half = (self.radius * self.radius - r * r).max(0.0).sqrt();
        (meets && reaches).then(|| (get(&self.point, k) - half, get(&self.point, k) + half))
    }
}

impl Hole {
    /// The stretch of world axis `k` over which the line through `c` along `k`
    /// lies inside this hole's wall: all its span when coaxial and `c` within
    /// the radius; when it runs across, the chord of the bore at `c`'s offset
    /// from its axis, where the bore reaches `c`. A convex tool whose corners
    /// are all inside one hole at a level is inside it there.
    fn covers_line(&self, k: usize, c: [f64; 3]) -> Option<(f64, f64)> {
        let get = |p: &[f64; 3], i: usize| p.get(i).copied().unwrap_or(f64::NAN);
        let (a, b) = plane(k);
        if self.axis == k {
            let off = (get(&self.point, a) - get(&c, a)).hypot(get(&self.point, b) - get(&c, b));
            return (off <= self.radius + TOL).then(|| (get(&self.lo, k), get(&self.hi, k)));
        }
        let j = self.axis;
        let m = if j == a { b } else { a };
        let off = (get(&self.point, m) - get(&c, m)).abs();
        let reaches = get(&self.lo, j) <= get(&c, j) + TOL && get(&self.hi, j) >= get(&c, j) - TOL;
        if off > self.radius + TOL || !reaches {
            return None;
        }
        let half = (self.radius * self.radius - off * off).max(0.0).sqrt();
        Some((get(&self.point, k) - half, get(&self.point, k) + half))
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

impl Machine<'_> {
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
    /// a cut or a common takes away, never adds. `None` where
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

    /// Why a pocket of the sketch `label` into `solid` meets no body, if it
    /// does, judged on the second round from the shape the kernel reported
    /// for the step before (cad-core-036-R4 ruling 1): every circle of its
    /// sketch, swept to its depth along the line it cuts, lies inside holes
    /// already cut over the whole of the span where the body has material:
    /// the wall of a hole coaxial and as wide, and, where a bore across it
    /// has taken the wall away, that bore's. Only holes whole round are read
    /// (a wall a cross-bore pierces still is), and only along a world axis;
    /// a rectangle is inside where one hole holds all four of its corner lines;
    /// anything else is not judged.
    pub(crate) fn cuts_air(&self, label: &str, solid: NodeId, depth: Terminator) -> Option<String> {
        let shape = self
            .board
            .label(solid)
            .and_then(|l| self.oracle?.topology.shape(l))?;
        let (frame, outlines) = self.outlines_of(label)?;
        let (k, sign) = world_axis(frame.n())?;
        let level = *frame.origin().get(k)?;
        let mut body = (f64::INFINITY, f64::NEG_INFINITY);
        let mut holes = Vec::new();
        for f in &shape.faces {
            let [lo, hi] = f.bounds?;
            body = (body.0.min(*lo.get(k)?), body.1.max(*hi.get(k)?));
            if let Surface::Cylinder {
                axis,
                radius,
                point,
            } = f.surface
                && f.inward
                && let Some((j, _)) = world_axis(axis)
            {
                // whole round: its box spans the diameter both ways across the
                // axis and most of the wall is there (a cross-bore through it
                // takes some away; a half-round slot end is neither)
                let (a, b) = plane(j);
                let get = |p: &[f64; 3], i: usize| p.get(i).copied().unwrap_or(f64::NAN);
                let across = |i: usize| get(&hi, i) - get(&lo, i);
                let whole = std::f64::consts::TAU * radius * across(j);
                if across(a) >= 2.0 * radius - TOL
                    && across(b) >= 2.0 * radius - TOL
                    && f.area >= 0.5 * whole
                {
                    holes.push(Hole {
                        axis: j,
                        point,
                        radius,
                        lo,
                        hi,
                    });
                }
            }
        }
        if holes.is_empty() || outlines.is_empty() {
            return None;
        }
        let reach = match depth {
            Terminator::Through => f64::INFINITY,
            Terminator::Depth(d) => d,
        };
        // along the axis, the cut runs from the sketch plane against its normal
        let span = if sign > 0.0 {
            (level - reach, level)
        } else {
            (level, level + reach)
        };
        // what of the cut lies where the body has material at all
        let (from, to) = (span.0.max(body.0), span.1.min(body.1));
        if from >= to {
            return None;
        }
        for p in &outlines {
            // the pieces of [from, to] the holes cover, for this outline
            let mut covered: Vec<(f64, f64)> = match p.kind {
                ProfileKind::Circle { d } => {
                    let c = frame.point(p.at.0, p.at.1);
                    holes
                        .iter()
                        .filter_map(|h| h.covers(k, c, d / 2.0))
                        .collect()
                }
                // the four walls of the pocket: a hole covers it where it holds
                // all four corner lines (a hole is convex, so the rectangle
                // between them is inside it); the holes' spans are then merged
                ProfileKind::Rect { w, h } => {
                    let (x, y) = p.at;
                    let corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
                        .map(|(u, v)| frame.point(u, v));
                    holes
                        .iter()
                        .filter_map(|hole| {
                            corners.iter().try_fold(
                                (f64::NEG_INFINITY, f64::INFINITY),
                                |(l, u), c| {
                                    let (cl, cu) = hole.covers_line(k, *c)?;
                                    Some((l.max(cl), u.min(cu)))
                                },
                            )
                        })
                        .filter(|(l, u)| l < u)
                        .collect()
                }
                ProfileKind::Chain(_) => return None,
            };
            covered.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut at = from;
            for (l, h) in covered {
                if l <= at + TOL {
                    at = at.max(h);
                }
            }
            if at < to - TOL {
                return None;
            }
        }
        let axis = ["x", "y", "z"].get(k)?;
        let (from, to) = ((from * 1e6).round() / 1e6, (to * 1e6).round() / 1e6);
        let many = outlines.len() > 1;
        Some(format!(
            "its outline{} lie{} inside holes already cut, between {axis} {from} mm and {axis} {to} mm, where the body has material",
            if many { "s" } else { "" },
            if many { "" } else { "s" },
        ))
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
}
