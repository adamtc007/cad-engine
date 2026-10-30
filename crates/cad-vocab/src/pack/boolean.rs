//! The solid operations (T4.3 step 2; V&S Lexicon model, solid ops): `fuse`,
//! `cut` and `common` of two solids, each the last made of its body, and
//! `blank`, a pad on nothing that starts a body of its own. How the two
//! solids lie is judged from the numbers written, as a pocket is against
//! the pad it goes into: apart, one strictly inside the other's pad, or a
//! prism through or into the base's pad as a pocket would go; anything else
//! is the kernel's to say (Law 14).

use crate::check::{Machine, in_world, world_axis};
use crate::geom::Profile;
use crate::program::Item;
use cad_board::api::{
    board::{HistoryNode, NodeId},
    core::{Ops, Order},
    kinds::FeatureKind,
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
                | FeatureKind::Boolean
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
}
