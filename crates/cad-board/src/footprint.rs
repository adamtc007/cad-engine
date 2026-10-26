//! The footprint of a cut (V&S: The board, layer 5): where it takes material
//! away, as the numbers written say. Two cuts whose footprints touch or
//! overlap interact, and the counts of the second are then not the sum of the
//! two deltas: that is the kernel's to say, a gap and never a mismatch.
//!
//! A fillet or chamfer has one too: the bounding box of each edge it dresses,
//! grown by its radius or size, since that is as far as it reaches into the
//! material (cad-ref-003 ruling 4).
//!
//! A footprint is a prism: outlines in the plane square to one world axis,
//! swept over a span along it. The test is conservative: cuts along one axis
//! cross where an outline of one is not strictly apart from an outline of the
//! other and their spans meet; cuts along different axes cross where the
//! bounding boxes of an outline of each meet.

use crate::topology::{Curve, EdgeInfo, TOL, all3};

/// A profile's outline in the two world axes square to a footprint's axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Region {
    Rect { corner: (f64, f64), w: f64, h: f64 },
    Circle { centre: (f64, f64), d: f64 },
}

/// The material a cut takes away.
#[derive(Clone, Debug, PartialEq)]
pub struct Footprint {
    /// The world axis the cut runs along: 0, 1 or 2 for x, y, z.
    pub(crate) axis: usize,
    /// From and to along the axis; a cut through all is unbounded.
    pub(crate) span: (f64, f64),
    pub(crate) outlines: Vec<Region>,
}

impl Footprint {
    /// The material a cut along world axis `axis` (0, 1 or 2 for x, y, z)
    /// takes away between `span`'s ends, through `outlines`; `None` for an
    /// axis the world does not have.
    pub fn new(axis: usize, span: (f64, f64), outlines: Vec<Region>) -> Option<Footprint> {
        (axis < 3).then_some(Footprint {
            axis,
            span,
            outlines,
        })
    }
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl Region {
    /// Whether a circle lies strictly inside another: touching is not inside.
    pub(crate) fn strictly_in(self, outer: Region) -> bool {
        match (self, outer) {
            (Region::Circle { centre: a, d: da }, Region::Circle { centre: b, d: db }) => {
                dist(a, b) + da / 2.0 < db / 2.0 - TOL
            }
            (Region::Circle { .. } | Region::Rect { .. }, _) => false,
        }
    }

    /// The bounding box: lowest corner and highest.
    pub(crate) fn bounds(self) -> ((f64, f64), (f64, f64)) {
        match self {
            Region::Rect { corner, w, h } => (corner, (corner.0 + w, corner.1 + h)),
            Region::Circle { centre, d } => {
                let r = d / 2.0;
                ((centre.0 - r, centre.1 - r), (centre.0 + r, centre.1 + r))
            }
        }
    }

    /// Whether the two lie strictly apart: touching is not apart.
    pub(crate) fn apart(self, other: Region) -> bool {
        match (self, other) {
            (Region::Circle { centre: a, d: da }, Region::Circle { centre: b, d: db }) => {
                dist(a, b) > da / 2.0 + db / 2.0 + TOL
            }
            (Region::Circle { centre, d }, Region::Rect { corner, w, h })
            | (Region::Rect { corner, w, h }, Region::Circle { centre, d }) => {
                let nearest = (
                    centre.0.clamp(corner.0, corner.0 + w),
                    centre.1.clamp(corner.1, corner.1 + h),
                );
                dist(centre, nearest) > d / 2.0 + TOL
            }
            (Region::Rect { .. }, Region::Rect { .. }) => {
                let ((a0, a1), (a2, a3)) = self.bounds();
                let ((b0, b1), (b2, b3)) = other.bounds();
                a2 < b0 - TOL || b2 < a0 - TOL || a3 < b1 - TOL || b3 < a1 - TOL
            }
        }
    }
}

impl Footprint {
    /// What a dress-up of `edges` by `by` (a radius or a size) may touch: the
    /// box round each edge, grown by `by` every way, swept over the span of
    /// them all. None for an edge whose extent is unknown.
    pub(crate) fn of_edges(edges: &[EdgeInfo], by: f64) -> Option<Footprint> {
        let mut span = (f64::INFINITY, f64::NEG_INFINITY);
        let mut outlines = Vec::new();
        for e in edges {
            let (a, b) = match e.curve {
                Curve::Line { from, to } => (from, to),
                // a circle lies within its radius of its centre, every way
                Curve::Circle { centre, radius, .. } => {
                    (centre.map(|c| c - radius), centre.map(|c| c + radius))
                }
                Curve::Other => return None,
            };
            let (lo, hi) = (
                [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
                [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
            );
            span = (span.0.min(lo[2] - by), span.1.max(hi[2] + by));
            outlines.push(Region::Rect {
                corner: (lo[0] - by, lo[1] - by),
                w: hi[0] - lo[0] + 2.0 * by,
                h: hi[1] - lo[1] + 2.0 * by,
            });
        }
        (!outlines.is_empty()).then_some(Footprint {
            axis: 2,
            span,
            outlines,
        })
    }

    /// The other two world axes, in order.
    pub(crate) fn plane(axis: usize) -> (usize, usize) {
        match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        }
    }

    /// The bounding box in the world: lowest corner and highest.
    pub(crate) fn bounds(&self) -> ([f64; 3], [f64; 3]) {
        let (a, b) = Footprint::plane(self.axis);
        // the axis and the plane's two are each one of 0, 1, 2
        let set = |v: &mut [f64; 3], i: usize, f: &dyn Fn(f64) -> f64| {
            if let Some(x) = v.get_mut(i) {
                *x = f(*x);
            }
        };
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for o in &self.outlines {
            let ((l0, l1), (h0, h1)) = o.bounds();
            set(&mut lo, a, &|x| x.min(l0));
            set(&mut lo, b, &|x| x.min(l1));
            set(&mut hi, a, &|x| x.max(h0));
            set(&mut hi, b, &|x| x.max(h1));
        }
        set(&mut lo, self.axis, &|_| self.span.0.min(self.span.1));
        set(&mut hi, self.axis, &|_| self.span.0.max(self.span.1));
        (lo, hi)
    }

    /// Whether the two cuts touch or overlap, or may: conservative.
    pub(crate) fn crosses(&self, other: &Footprint) -> bool {
        if self.axis == other.axis {
            let (s0, s1) = (self.span.0.min(self.span.1), self.span.0.max(self.span.1));
            let (o0, o1) = (
                other.span.0.min(other.span.1),
                other.span.0.max(other.span.1),
            );
            let spans_meet = s0 <= o1 + TOL && o0 <= s1 + TOL;
            return spans_meet
                && self
                    .outlines
                    .iter()
                    .any(|a| other.outlines.iter().any(|b| !a.apart(*b)));
        }
        // outline by outline: four holes round a bore are apart from it
        // though the box round all four is not (REG-A2)
        self.each().any(|a| {
            let (a_lo, a_hi) = a.bounds();
            other.each().any(|b| {
                let (b_lo, b_hi) = b.bounds();
                all3(a_lo, b_hi, |l, h| l <= h + TOL) && all3(b_lo, a_hi, |l, h| l <= h + TOL)
            })
        })
    }

    /// Each outline's own prism, over the same span.
    fn each(&self) -> impl Iterator<Item = Footprint> + '_ {
        self.outlines.iter().map(|o| Footprint {
            outlines: vec![*o],
            ..*self
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bore() -> Footprint {
        Footprint {
            axis: 2,
            span: (f64::NEG_INFINITY, f64::INFINITY),
            outlines: vec![Region::Circle {
                centre: (60.0, 40.0),
                d: 40.0,
            }],
        }
    }

    fn hole(x: f64, y: f64) -> Footprint {
        Footprint {
            axis: 2,
            span: (f64::NEG_INFINITY, f64::INFINITY),
            outlines: vec![Region::Circle {
                centre: (x, y),
                d: 8.0,
            }],
        }
    }

    #[test]
    fn holes_apart_from_the_bore_do_not_cross_it() {
        assert!(!hole(20.0, 15.0).crosses(&bore()));
        // across its wall, or tangent to it, they do
        assert!(hole(42.0, 40.0).crosses(&bore()));
        assert!(hole(36.0, 40.0).crosses(&bore()));
    }

    #[test]
    fn a_blind_cut_short_of_another_does_not_cross_it() {
        let top = Footprint {
            axis: 2,
            span: (50.0, 60.0),
            outlines: vec![Region::Circle {
                centre: (60.0, 40.0),
                d: 40.0,
            }],
        };
        let under = Footprint {
            axis: 2,
            span: (0.0, 10.0),
            ..top.clone()
        };
        assert!(!top.crosses(&under));
        assert!(top.crosses(&Footprint {
            span: (0.0, 50.0),
            ..under
        }));
    }

    #[test]
    fn cuts_along_different_axes_cross_where_their_boxes_meet() {
        // a Ø10 hole into the front, 15 deep at x = 30: clear of the bore; 30 deep at x = 60: into it
        let side = |x: f64, depth: f64| Footprint {
            axis: 1,
            span: (0.0, depth),
            outlines: vec![Region::Circle {
                centre: (x, 30.0),
                d: 10.0,
            }],
        };
        assert!(!side(30.0, 15.0).crosses(&bore()));
        assert!(side(60.0, 30.0).crosses(&bore()));
    }

    /// REG-A2: the bearing block's four bolt holes down z, round the Ø12
    /// bore along x: the box round all four meets the bore, no hole does;
    /// a fifth over the bore does.
    #[test]
    fn cuts_along_different_axes_cross_outline_by_outline() {
        let bore = Footprint {
            axis: 0,
            span: (0.0, 40.0),
            outlines: vec![Region::Circle {
                centre: (0.0, 0.0),
                d: 12.0,
            }],
        };
        let at = |x: f64, y: f64| Region::Circle {
            centre: (x, y),
            d: 9.0,
        };
        let mut holes = Footprint {
            axis: 2,
            span: (f64::NEG_INFINITY, f64::INFINITY),
            outlines: vec![
                at(8.0, -24.0),
                at(32.0, -24.0),
                at(8.0, 24.0),
                at(32.0, 24.0),
            ],
        };
        assert!(!holes.crosses(&bore) && !bore.crosses(&holes));
        holes.outlines.push(at(20.0, 0.0));
        assert!(holes.crosses(&bore));
    }

    #[test]
    fn rectangles_touching_are_not_apart() {
        let a = Region::Rect {
            corner: (0.0, 0.0),
            w: 5.0,
            h: 5.0,
        };
        assert!(!a.apart(Region::Rect {
            corner: (5.0, 0.0),
            w: 5.0,
            h: 5.0
        }));
        assert!(a.apart(Region::Rect {
            corner: (6.0, 0.0),
            w: 5.0,
            h: 5.0
        }));
    }
}
