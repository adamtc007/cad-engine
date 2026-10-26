//! A solid of revolution's half-section (T4.3 step 1; cad-core-002 ruling
//! 5): the region its profile turns, in the half-plane about the axis, as
//! points (along the axis, out from it). A cut into a turned solid is judged
//! against it as a cut into a pad is judged against the pad's outline: a
//! groove about the same axis takes its own region away and the solid is the
//! difference turned (the kernel refines what then runs on in one line into
//! one face, so the difference's outline is merged where it runs straight);
//! a prism's band (the radii it reaches, over the span along the axis it
//! takes) must lie where the section says what it meets. Anything the
//! section cannot place is the kernel's to say (Law 14).

use crate::delta::{Gap, Turned};
use crate::footprint::{Footprint, Region};
use crate::frame::Frame;
use crate::operand::TurnAxis;
use crate::topology::{TOL, Vec3};

/// A point of the half-section: along the axis, out from it.
pub(crate) type At = (f64, f64);

/// A box in the half-section: from and to along, from and to out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Band {
    pub(crate) along: (f64, f64),
    pub(crate) out: (f64, f64),
}

impl Band {
    fn lo(&self) -> At {
        (self.along.0.min(self.along.1), self.out.0.min(self.out.1))
    }

    fn hi(&self) -> At {
        (self.along.0.max(self.along.1), self.out.0.max(self.out.1))
    }

    fn centre(&self) -> At {
        (
            (self.along.0 + self.along.1) / 2.0,
            (self.out.0 + self.out.1) / 2.0,
        )
    }

    fn holds(&self, p: At) -> bool {
        let (lo, hi) = (self.lo(), self.hi());
        p.0 >= lo.0 - TOL && p.0 <= hi.0 + TOL && p.1 >= lo.1 - TOL && p.1 <= hi.1 + TOL
    }
}

/// The half-section of a turned solid: its outline, closed, in order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Section {
    pts: Vec<At>,
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOL
}

fn same(a: At, b: At) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

/// Whether `b` lies on the straight run from `a` to `c`, going on the same way.
fn runs_on(a: At, b: At, c: At) -> bool {
    let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
    let cross = u.0 * v.1 - u.1 * v.0;
    let dot = u.0 * v.0 + u.1 * v.1;
    cross.abs() <= TOL * (1.0 + u.0.hypot(u.1) * v.0.hypot(v.1)) && dot > 0.0
}

/// The segments of a closed outline, each from a point to the next.
fn segments(pts: &[At]) -> impl Iterator<Item = (At, At)> + '_ {
    pts.iter().copied().zip(pts.iter().copied().cycle().skip(1))
}

/// The segments that are faces of the solid: a line on the axis turns to
/// nothing, and the material runs on across it.
fn faces(pts: &[At]) -> impl Iterator<Item = (At, At)> + '_ {
    segments(pts).filter(|(a, b)| !(near(a.1, 0.0) && near(b.1, 0.0)))
}

/// Whether a segment meets a closed box.
pub(crate) fn meets(a: At, b: At, band: &Band) -> bool {
    let (lo, hi) = (band.lo(), band.hi());
    // clip the segment's parameter to the box, slab by slab (Liang–Barsky)
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, d, l, h) in [
        (a.0, b.0 - a.0, lo.0 - TOL, hi.0 + TOL),
        (a.1, b.1 - a.1, lo.1 - TOL, hi.1 + TOL),
    ] {
        if d.abs() <= f64::EPSILON {
            if p < l || p > h {
                return false;
            }
        } else {
            let (s0, s1) = ((l - p) / d, (h - p) / d);
            let (s0, s1) = (s0.min(s1), s0.max(s1));
            t0 = t0.max(s0);
            t1 = t1.min(s1);
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

impl Section {
    /// The outline of a profile of lines, each element's start read about
    /// the axis; out is taken as a distance (a profile lies on one side).
    pub(crate) fn of(starts: &[At]) -> Option<Section> {
        (starts.len() >= 3).then(|| Section {
            pts: starts.iter().map(|(t, r)| (*t, r.abs())).collect(),
        })
    }

    /// The same outline with every straight run merged into one line and
    /// nothing of no length: what the kernel's refine leaves.
    fn merged(&self) -> Section {
        let mut pts: Vec<At> = Vec::new();
        for p in &self.pts {
            if pts.last().is_none_or(|q| !same(*q, *p)) {
                pts.push(*p);
            }
        }
        while pts.len() > 1
            && pts
                .first()
                .zip(pts.last())
                .is_some_and(|(a, b)| same(*a, *b))
        {
            pts.pop();
        }
        // drop a point the line runs straight through, until none is left
        loop {
            let n = pts.len();
            if n < 3 {
                break;
            }
            let straight = (0..n).find(|i| {
                let prev = pts.get(i.checked_sub(1).unwrap_or(n.saturating_sub(1)));
                let next = pts.get(i.saturating_add(1).checked_rem(n).unwrap_or(0));
                match (prev, pts.get(*i), next) {
                    (Some(a), Some(b), Some(c)) => runs_on(*a, *b, *c),
                    _ => false,
                }
            });
            match straight {
                Some(i) => {
                    pts.remove(i);
                }
                None => break,
            }
        }
        Section { pts }
    }

    /// The counts the revolve's delta takes, for this outline merged: each
    /// line off the axis one face by its kind, each corner off it one circle.
    pub(crate) fn turned(&self) -> Result<Turned, Gap> {
        let m = self.merged();
        if m.pts.len() < 3 {
            return Err(Gap::DegenerateProfile);
        }
        let mut out = Turned::new(0, 0, 0, 0, false);
        for (a, b) in segments(&m.pts) {
            if near(a.1, 0.0) {
                out.touches = true;
            } else {
                out.corners = out.corners.saturating_add(1);
            }
            let (on_a, on_b) = (near(a.1, 0.0), near(b.1, 0.0));
            if on_a && on_b {
                continue;
            }
            if near(a.0, b.0) {
                if on_a || on_b {
                    out.discs = out.discs.saturating_add(1);
                } else {
                    out.annuli = out.annuli.saturating_add(1);
                }
            } else if on_a || on_b {
                // a slanted line from the axis is a cone to a point
                return Err(Gap::NotModelled);
            } else {
                out.periodic = out.periodic.saturating_add(1);
            }
        }
        Ok(out)
    }

    /// Whether a point lies inside the outline (on it is neither).
    pub(crate) fn holds(&self, p: At) -> bool {
        let mut inside = false;
        for (a, b) in segments(&self.pts) {
            if (a.1 > p.1) != (b.1 > p.1) {
                let x = a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0);
                if p.0 < x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// Whether the outline runs through or touches a closed box.
    fn touches(&self, band: &Band) -> bool {
        faces(&self.pts).any(|(a, b)| meets(a, b, band))
    }

    /// The box lies strictly in the material, touching no face.
    pub(crate) fn solid(&self, band: &Band) -> bool {
        !self.touches(band) && self.holds(band.centre())
    }

    /// The box lies strictly clear of the material, touching no face.
    pub(crate) fn clear(&self, band: &Band) -> bool {
        !self.touches(band) && !self.holds(band.centre())
    }

    /// The line square to the axis at `at` that strictly covers the radii
    /// `out`, with the material on the side `toward` (+1 or −1 along).
    pub(crate) fn square_face(&self, at: f64, out: (f64, f64), toward: f64) -> bool {
        segments(&self.pts).any(|(a, b)| {
            near(a.0, at)
                && near(b.0, at)
                // a disc covers what is about the axis; an annulus what is clear of its hole
                && (a.1.min(b.1) < out.0 - TOL || (near(out.0, 0.0) && near(a.1.min(b.1), 0.0)))
                && a.1.max(b.1) > out.1 + TOL
                && self.holds((at + toward * 1e-4, (out.0 + out.1) / 2.0))
                && !self.holds((at - toward * 1e-4, (out.0 + out.1) / 2.0))
        })
    }

    /// The line along the axis at its radius that strictly covers `along`
    /// with the material under it and none over it: the cylinder a cut
    /// from the side opens through, by its radius.
    pub(crate) fn cylinder_over(&self, along: (f64, f64)) -> Option<f64> {
        let (lo, hi) = (along.0.min(along.1), along.0.max(along.1));
        let mid = (lo + hi) / 2.0;
        segments(&self.pts).find_map(|(a, b)| {
            (near(a.1, b.1)
                && !near(a.1, 0.0)
                && a.0.min(b.0) < lo - TOL
                && a.0.max(b.0) > hi + TOL
                && self.holds((mid, a.1 - 1e-4))
                && !self.holds((mid, a.1 + 1e-4)))
            .then_some(a.1)
        })
    }

    /// Along the axis from `from` the way `toward` goes (+1 or −1), the
    /// first place a face meets the radii `out`, if one does.
    pub(crate) fn first_face(&self, from: f64, toward: f64, out: (f64, f64)) -> Option<f64> {
        let far = from + toward * 1e9;
        let band = Band {
            along: (from + toward * 1e-4, far),
            out,
        };
        let (lo, hi) = (band.lo(), band.hi());
        faces(&self.pts)
            .filter(|(a, b)| meets(*a, *b, &band))
            .filter_map(|(a, b)| {
                // where along the segment first lies within the radii
                let ts = [a, b]
                    .into_iter()
                    .filter(|p| band.holds(*p))
                    .map(|p| p.0)
                    .chain([lo.1, hi.1].into_iter().filter_map(|r| {
                        let d = b.1 - a.1;
                        if d.abs() <= f64::EPSILON {
                            return None;
                        }
                        let s = (r - a.1) / d;
                        (-TOL..=1.0 + TOL)
                            .contains(&s)
                            .then_some(a.0 + s * (b.0 - a.0))
                    }));
                ts.filter(|t| (*t - from) * toward > 0.0)
                    .min_by(|x, y| ((x - from) * toward).total_cmp(&((y - from) * toward)))
            })
            .min_by(|x, y| ((x - from) * toward).total_cmp(&((y - from) * toward)))
    }

    /// The section with a groove's box taken from it: along `along`, from
    /// `inner` out past the material. The section must be one profile from
    /// the axis to the axis whose outline runs one way along it, the groove
    /// clear of its ends and of the axis and open to the outside; anything
    /// else is the kernel's to say.
    pub(crate) fn grooved(&self, along: (f64, f64), out: (f64, f64)) -> Option<Section> {
        let (x0, x1) = (along.0.min(along.1), along.0.max(along.1));
        let (r0, r1) = (out.0.min(out.1), out.0.max(out.1));
        let chain = self.outer()?;
        let (first, last) = (chain.first()?, chain.last()?);
        if !(r0 > TOL && x0 > first.0 + TOL && x1 < last.0 - TOL) {
            return None;
        }
        // open to the outside: the groove reaches past the material between
        // its walls (a face at a wall is met, not covered)
        let highest = chain
            .windows(2)
            .filter_map(|w| {
                let [a, b] = w else { return None };
                let (lo, hi) = (a.0.max(x0), b.0.min(x1));
                if near(a.0, b.0) {
                    return (a.0 > x0 + TOL && a.0 < x1 - TOL).then(|| a.1.max(b.1));
                }
                (lo < hi - TOL).then(|| {
                    let r = |x: f64| a.1 + (x - a.0) / (b.0 - a.0) * (b.1 - a.1);
                    r(lo).max(r(hi))
                })
            })
            .fold(0.0f64, f64::max);
        if r1 <= highest + TOL {
            return None;
        }
        // split the chain where it crosses the groove's ends and its floor
        let mut split: Vec<At> = Vec::new();
        for pair in chain.windows(2) {
            let [a, b] = pair else { continue };
            split.push(*a);
            let mut cuts: Vec<f64> = Vec::new();
            if !near(a.0, b.0) {
                for x in [x0, x1] {
                    let s = (x - a.0) / (b.0 - a.0);
                    if s > TOL && s < 1.0 - TOL {
                        cuts.push(s);
                    }
                }
            }
            if !near(a.1, b.1) {
                let s = (r0 - a.1) / (b.1 - a.1);
                if s > TOL && s < 1.0 - TOL {
                    cuts.push(s);
                }
            }
            cuts.sort_by(f64::total_cmp);
            split.extend(
                cuts.into_iter()
                    .map(|s| (a.0 + s * (b.0 - a.0), a.1 + s * (b.1 - a.1))),
            );
        }
        split.push(*last);
        // inside the groove's span the outline is the lower of it and the
        // floor, with a wall up at each end
        let within = |p: At| p.0 > x0 - TOL && p.0 < x1 + TOL;
        if !split.iter().any(|p| within(*p) && p.1 > r0 + TOL) {
            // it takes nothing away: no groove the board rules on
            return None;
        }
        let mut chain_out: Vec<At> = Vec::new();
        // the last point within the span as the outline had it: where the
        // groove's far wall rises back to
        let mut raw: Option<At> = None;
        for p in split {
            if within(p) {
                if raw.is_none() {
                    chain_out.push(p);
                }
                chain_out.push((p.0, p.1.min(r0)));
                raw = Some(p);
            } else {
                if let Some(q) = raw.take() {
                    chain_out.push(q);
                }
                chain_out.push(p);
            }
        }
        // close it along the axis
        let mut pts = chain_out;
        if !near(last.1, 0.0) || !near(first.1, 0.0) {
            return None;
        }
        pts.dedup_by(|b, a| same(*a, *b));
        Some(Section { pts }.merged())
    }

    /// The outline off the axis, from one end on the axis to the other,
    /// along it the one way; `None` for a section that is not one such.
    fn outer(&self) -> Option<Vec<At>> {
        let n = self.pts.len();
        // the line on the axis: the one segment with both ends on it
        let axis = (0..n).find(|i| {
            let a = self.pts.get(*i);
            let b = self
                .pts
                .get(i.saturating_add(1).checked_rem(n).unwrap_or(0));
            a.zip(b)
                .is_some_and(|(a, b)| near(a.1, 0.0) && near(b.1, 0.0))
        })?;
        // from the axis line's end round to its start
        let start = axis.saturating_add(1).checked_rem(n)?;
        let chain: Vec<At> = (0..n)
            .filter_map(|k| {
                self.pts
                    .get(start.saturating_add(k).checked_rem(n)?)
                    .copied()
            })
            .collect();
        // only the ends on the axis
        if chain
            .iter()
            .skip(1)
            .take(n.saturating_sub(2))
            .any(|p| near(p.1, 0.0))
        {
            return None;
        }
        let up = chain
            .windows(2)
            .all(|w| matches!(w, [a, b] if b.0 >= a.0 - TOL));
        let down = chain
            .windows(2)
            .all(|w| matches!(w, [a, b] if b.0 <= a.0 + TOL));
        match (up, down) {
            (true, _) => Some(chain),
            (false, true) => Some(chain.into_iter().rev().collect()),
            (false, false) => None,
        }
    }
}

/// What a cut into a turned solid is, judged against its half-section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OnTurned {
    /// Square to the axis, in through one face square to it and out through
    /// another, each covering the radii it reaches, nothing beyond.
    Through,
    /// Square to the axis into one face covering its radii, or from the side
    /// into one cylinder clear of its ends and its seam, the floor in the
    /// material.
    Blind,
    /// From the side, blind as above, its sketch on the plane that touches
    /// the cylinder along the line across its profile: the kernel leaves a
    /// vertex where that line meets each end wall's arc (FreeCAD 1.1.4, the
    /// spindle's keyway), two more vertices and edges.
    Tangent,
}

/// A turned solid in the world: its half-section, the axis it turns about
/// (a point on it, the world axis it runs along and which way), and the
/// half-plane the profile lay in, where each periodic face has its seam.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lathe {
    pub(crate) section: Section,
    pub(crate) origin: Vec3,
    pub(crate) axis: usize,
    pub(crate) sign: f64,
    pub(crate) seam: Vec3,
    /// The revolve's sketch frame, the sketch axis it turned about, and the
    /// side of it the profile lay (+1 or −1): a groove the board rules on is
    /// drawn the same.
    pub(crate) frame: Frame,
    pub(crate) turn: TurnAxis,
    pub(crate) side: f64,
}

/// The distance of a box in a plane from a point of it, nearest and farthest.
fn reach(lo: (f64, f64), hi: (f64, f64), o: (f64, f64)) -> (f64, f64) {
    let gap = |l: f64, h: f64, c: f64| {
        if c < l {
            l - c
        } else if c > h {
            c - h
        } else {
            0.0
        }
    };
    let far = |l: f64, h: f64, c: f64| (l - c).abs().max((h - c).abs());
    (
        gap(lo.0, hi.0, o.0).hypot(gap(lo.1, hi.1, o.1)),
        far(lo.0, hi.0, o.0).hypot(far(lo.1, hi.1, o.1)),
    )
}

impl Lathe {
    /// Along the axis, in the section's measure.
    pub(crate) fn along(&self, world: f64) -> Option<f64> {
        Some((world - self.origin.get(self.axis)?) * self.sign)
    }

    /// A cut by a sketch in `frame` taking `print` away: what it is, or
    /// `None` where the section cannot say.
    pub(crate) fn judge(&self, frame: &Frame, print: &Footprint) -> Option<OnTurned> {
        let k = print.axis;
        let n = *frame.n.get(k)?;
        if (n.abs() - 1.0).abs() > TOL {
            return None;
        }
        // a pocket cuts against its sketch's normal
        let toward = -n;
        let depth = if print.span.0.is_finite() && print.span.1.is_finite() {
            Some(print.span.1 - print.span.0)
        } else {
            None
        };
        if k == self.axis {
            self.square(frame, print, toward * self.sign, depth)
        } else {
            self.side(frame, print, toward, depth?)
        }
    }

    /// A cut square to the axis: each outline's band of radii into the face
    /// it enters, to its floor or out through the face it leaves.
    fn square(
        &self,
        frame: &Frame,
        print: &Footprint,
        toward: f64,
        depth: Option<f64>,
    ) -> Option<OnTurned> {
        self.square_reach(frame, print, toward, depth)
            .map(|(c, _)| c)
    }

    /// The material a cut by a sketch in `frame` takes away along the axis,
    /// in the world, where the section says it goes through: from the face
    /// it enters to the farthest it leaves by (beyond is clear, proved by
    /// [`Lathe::judge`]); `None` for anything else.
    pub(crate) fn taken(&self, frame: &Frame, print: &Footprint) -> Option<(f64, f64)> {
        let k = print.axis;
        let n = *frame.n.get(k)?;
        if k != self.axis || (n.abs() - 1.0).abs() > TOL {
            return None;
        }
        let depth = (print.span.0.is_finite() && print.span.1.is_finite())
            .then_some(print.span.1 - print.span.0);
        let (class, far) = self.square_reach(frame, print, -n * self.sign, depth)?;
        let entry = *frame.origin.get(k)?;
        let o = *self.origin.get(k)?;
        let exit = o + far? * self.sign;
        (class == OnTurned::Through).then(|| (entry.min(exit), entry.max(exit)))
    }

    /// As [`Lathe::square`], with the farthest face a through cut leaves by.
    fn square_reach(
        &self,
        frame: &Frame,
        print: &Footprint,
        toward: f64,
        depth: Option<f64>,
    ) -> Option<(OnTurned, Option<f64>)> {
        let k = print.axis;
        let (a, b) = Footprint::plane(k);
        let o = (*self.origin.get(a)?, *self.origin.get(b)?);
        let e = self.along(*frame.origin.get(k)?)?;
        let mut class = None;
        let mut far: Option<f64> = None;
        for region in &print.outlines {
            let (lo, hi) = region.bounds();
            // the radii it reaches; a circle about the axis (a centre drill)
            // or a rectangle round it reaches from the axis
            let out = match region {
                Region::Circle { centre, d } => {
                    let c = (centre.0 - o.0).hypot(centre.1 - o.1);
                    if c <= TOL {
                        (0.0, d / 2.0)
                    } else if c - d / 2.0 > TOL {
                        (c - d / 2.0, c + d / 2.0)
                    } else {
                        return None;
                    }
                }
                Region::Rect { .. } => {
                    let (inner, outer) = reach(lo, hi, o);
                    let round = o.0 > lo.0 + TOL
                        && o.0 < hi.0 - TOL
                        && o.1 > lo.1 + TOL
                        && o.1 < hi.1 - TOL;
                    if inner <= TOL && !round {
                        return None;
                    }
                    (if round { 0.0 } else { inner }, outer)
                }
            };
            if !self.section.square_face(e, out, toward) {
                return None;
            }
            let near_side = e + toward * 1e-4;
            let exit = self.section.first_face(e, toward, out);
            // how far past the face it leaves by the cut still reaches: all
            // the way for a cut through all; nothing for one to that face
            let beyond = |x: f64| {
                let end = depth.map_or(x + toward * 1e6, |d| e + toward * d);
                ((end - x) * toward > 1e-4).then_some(end)
            };
            let this = match (depth, exit) {
                // the floor short of whatever face is next
                (Some(d), next)
                    if next.is_none_or(|x| (x - e) * toward > d + TOL)
                        && self.section.solid(&Band {
                            along: (near_side, e + toward * d),
                            out,
                        }) =>
                {
                    OnTurned::Blind
                }
                (_, Some(x))
                    if self.section.square_face(x, out, -toward)
                        && self.section.solid(&Band {
                            along: (near_side, x - toward * 1e-4),
                            out,
                        })
                        && beyond(x).is_none_or(|end| {
                            self.section.clear(&Band {
                                along: (x + toward * 1e-4, end),
                                out,
                            })
                        }) =>
                {
                    far = Some(far.map_or(x, |f: f64| if (x - f) * toward > 0.0 { x } else { f }));
                    OnTurned::Through
                }
                _ => return None,
            };
            match class {
                None => class = Some(this),
                Some(c) if c == this => {}
                Some(_) => return None,
            }
        }
        class.map(|c| (c, far))
    }

    /// A cut from the side, square to a plane the axis lies in: one
    /// rectangle along the axis, into one cylinder clear of its ends, its
    /// seam and the axis, its sketch outside the cylinder or touching it.
    fn side(&self, frame: &Frame, print: &Footprint, toward: f64, depth: f64) -> Option<OnTurned> {
        let k = print.axis;
        let (a, b) = Footprint::plane(k);
        let [Region::Rect { corner, w, h }] = print.outlines.as_slice() else {
            return None;
        };
        // which of the plane's two is the axis, and which runs across it
        let ((u0, u1), (v0, v1), c) = if a == self.axis {
            ((corner.0, corner.0 + w), (corner.1, corner.1 + h), b)
        } else if b == self.axis {
            ((corner.1, corner.1 + h), (corner.0, corner.0 + w), a)
        } else {
            return None;
        };
        let along = (self.along(u0)?, self.along(u1)?);
        let (oc, ok) = (*self.origin.get(c)?, *self.origin.get(k)?);
        let (v0, v1) = (v0 - oc, v1 - oc);
        let level = *frame.origin.get(k)? - ok;
        let floor = level + toward * depth;
        // from outside toward the axis, the floor on the same side of it
        if level * toward >= 0.0 || floor * level <= TOL {
            return None;
        }
        let r = self.section.cylinder_over(along)?;
        let tangent = (level.abs() - r).abs() <= TOL;
        if level.abs() < r - TOL || (tangent && !(v0 < -TOL && v1 > TOL)) {
            return None;
        }
        let across = if v0 < 0.0 && v1 > 0.0 {
            0.0
        } else {
            v0.abs().min(v1.abs())
        };
        let inner = across.hypot(floor);
        let outer = v0.abs().max(v1.abs()).hypot(floor);
        if inner <= TOL || outer >= r - TOL {
            return None;
        }
        if !self.section.solid(&Band {
            along,
            out: (inner, r - 1e-4),
        }) {
            return None;
        }
        // the seam: the half-plane the profile lay in, out from the axis
        let seam = (*self.seam.get(c)?, *self.seam.get(k)?);
        let crossing = Band {
            along: (v0, v1),
            out: (level.min(floor), level.max(floor)),
        };
        if meets((0.0, 0.0), (seam.0 * r, seam.1 * r), &crossing) {
            return None;
        }
        Some(if tangent {
            OnTurned::Tangent
        } else {
            OnTurned::Blind
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The spindle's tail as the kernel turned it (FreeCAD 1.1.4): the
    /// drive Ø30 × 30, the thread Ø36 × 25, then Ø40 on.
    fn tail() -> Section {
        Section::of(&[
            (0.0, 0.0),
            (0.0, 15.0),
            (30.0, 15.0),
            (30.0, 18.0),
            (55.0, 18.0),
            (55.0, 20.0),
            (100.0, 20.0),
            (100.0, 0.0),
        ])
        .unwrap()
    }

    #[test]
    fn a_section_turns_to_the_revolve_counts() {
        // three cylinders, two annuli, two end discs, six corners off the axis
        assert_eq!(tail().turned(), Ok(Turned::new(3, 2, 2, 6, true)));
        // a corner the line runs straight through is no corner
        let run_on = Section::of(&[
            (0.0, 0.0),
            (0.0, 15.0),
            (10.0, 15.0),
            (30.0, 15.0),
            (30.0, 0.0),
        ])
        .unwrap();
        assert_eq!(run_on.turned(), Ok(Turned::new(1, 0, 2, 2, true)));
    }

    /// The thread relief, 51 to 55 and down to r 16.5, at the root of the
    /// shoulder: the kernel made one cylinder and one annulus more, the
    /// relief's far wall one face with the shoulder (refined), so
    /// (+2,+3,+2,+3) on the spindle (the conformance facts, `relieved`).
    #[test]
    fn a_groove_at_a_shoulder_runs_on_into_it() {
        let g = tail().grooved((51.0, 55.0), (16.5, 19.0)).unwrap();
        assert_eq!(g.turned(), Ok(Turned::new(4, 3, 2, 8, true)));
        // a groove clear of both ends of a cylinder splits it in two
        let mid = tail().grooved((60.0, 70.0), (18.0, 25.0)).unwrap();
        assert_eq!(mid.turned(), Ok(Turned::new(5, 4, 2, 10, true)));
        // not open to the outside, at the axis, or at an end: the kernel's
        assert_eq!(tail().grooved((60.0, 70.0), (18.0, 19.0)), None);
        assert_eq!(tail().grooved((60.0, 70.0), (0.0, 25.0)), None);
        assert_eq!(tail().grooved((-1.0, 5.0), (10.0, 25.0)), None);
    }

    #[test]
    fn faces_and_boxes_are_found_where_the_section_says() {
        let s = tail();
        // the shoulder at 55 faces the tail, the material behind it
        assert!(s.square_face(55.0, (18.5, 19.5), 1.0));
        assert!(!s.square_face(55.0, (17.0, 19.5), 1.0));
        assert!(!s.square_face(55.0, (18.5, 19.5), -1.0));
        assert_eq!(s.cylinder_over((5.0, 25.0)), Some(15.0));
        assert_eq!(s.cylinder_over((25.0, 35.0)), None);
        assert_eq!(s.first_face(100.0, -1.0, (16.0, 17.0)), Some(30.0));
        assert_eq!(s.first_face(100.0, -1.0, (19.0, 19.5)), Some(55.0));
        assert!(s.solid(&Band {
            along: (60.0, 90.0),
            out: (5.0, 19.0)
        }));
        assert!(!s.solid(&Band {
            along: (60.0, 90.0),
            out: (5.0, 20.0)
        }));
        assert!(s.clear(&Band {
            along: (10.0, 20.0),
            out: (16.0, 30.0)
        }));
    }

    fn lathe(seam: Vec3) -> Lathe {
        Lathe {
            section: tail(),
            origin: [0.0, 0.0, 0.0],
            axis: 0,
            sign: 1.0,
            seam,
            frame: Frame::xy(0.0),
            turn: TurnAxis::X,
            side: 1.0,
        }
    }

    fn sketch(origin: Vec3, n: Vec3) -> Frame {
        Frame {
            origin,
            u: [0.0, 1.0, 0.0],
            v: [0.0, 0.0, 1.0],
            n,
        }
    }

    fn keyway(level: f64, floor: f64, along: (f64, f64)) -> (Frame, Footprint) {
        (
            Frame::xy(level),
            Footprint::new(
                2,
                (floor, level),
                vec![Region::Rect {
                    corner: (along.0, -4.0),
                    w: along.1 - along.0,
                    h: 8.0,
                }],
            )
            .unwrap(),
        )
    }

    /// A keyway from the side into the drive (r 15, 0 to 30): from above
    /// it, blind; from the plane touching it, the tangent case; from below
    /// its top (the plane cuts the cylinder), over a shoulder, too deep,
    /// or over the seam, the kernel's.
    #[test]
    fn a_keyway_is_judged_against_the_cylinder_it_opens_through() {
        let up = lathe([0.0, 1.0, 0.0]);
        let judge = |(f, p): (Frame, Footprint)| up.judge(&f, &p);
        assert_eq!(
            judge(keyway(16.0, 11.0, (5.0, 25.0))),
            Some(OnTurned::Blind)
        );
        assert_eq!(
            judge(keyway(15.0, 11.0, (5.0, 25.0))),
            Some(OnTurned::Tangent)
        );
        assert_eq!(judge(keyway(14.9, 11.0, (5.0, 25.0))), None);
        assert_eq!(judge(keyway(16.0, 11.0, (20.0, 40.0))), None);
        assert_eq!(judge(keyway(16.0, -1.0, (5.0, 25.0))), None);
        let (f, p) = keyway(16.0, 11.0, (5.0, 25.0));
        assert_eq!(lathe([0.0, 0.0, 1.0]).judge(&f, &p), None, "over the seam");
    }

    /// Square to the axis: a centre drill into the tail end, blind and
    /// through; a hole through the shoulder at 55 out through the far end;
    /// one from the far end out through the step at 30; one whose radii a
    /// face covers only in part, the kernel's.
    #[test]
    fn a_cut_square_to_the_axis_is_judged_by_the_faces_its_radii_meet() {
        let l = lathe([0.0, 1.0, 0.0]);
        let circle = |c: (f64, f64), d: f64, span: (f64, f64)| {
            Footprint::new(0, span, vec![Region::Circle { centre: c, d }]).unwrap()
        };
        let tail_end = sketch([0.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
        let all = (f64::NEG_INFINITY, f64::INFINITY);
        assert_eq!(
            l.judge(&tail_end, &circle((0.0, 0.0), 10.0, (0.0, 20.0))),
            Some(OnTurned::Blind)
        );
        assert_eq!(
            l.judge(&tail_end, &circle((0.0, 0.0), 10.0, all)),
            Some(OnTurned::Through)
        );
        let shoulder = sketch([55.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
        let hole = circle((19.0, 0.0), 1.0, all);
        assert_eq!(l.judge(&shoulder, &hole), Some(OnTurned::Through));
        assert_eq!(l.taken(&shoulder, &hole), Some((55.0, 100.0)));
        assert_eq!(
            l.judge(&shoulder, &circle((19.0, 0.0), 1.0, (55.0, 65.0))),
            Some(OnTurned::Blind)
        );
        let far_end = sketch([100.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!(
            l.judge(&far_end, &circle((0.0, 16.5), 1.0, all)),
            Some(OnTurned::Through)
        );
        assert_eq!(l.judge(&far_end, &circle((0.0, 15.0), 2.0, all)), None);
        // facing into the material, cutting away from it: no face entered
        let inward = sketch([55.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!(
            l.judge(&inward, &circle((19.0, 0.0), 1.0, (45.0, 55.0))),
            None
        );
    }
}
