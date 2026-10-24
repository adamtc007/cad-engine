//! Profile geometry: just enough to say that a hole lies inside the outline and
//! apart from the other holes. The board counts topology; whether one profile
//! is a hole in another is a question about these numbers, so it is asked here,
//! before the board is told (Law 5).
//!
//! A profile is a rectangle, a circle, or a closed chain of elements (lines,
//! and the arcs of a ring) drawn one after another (T4.2: identity at the
//! sketch element). A chain's questions are answered on its exact elements
//! where that is a formula (the distance of a point from a line or an arc),
//! and otherwise on points laid along them close enough that the gap between
//! is below what a drawing gives (`ALONG`).

#[cfg(test)]
use cad_board::api::ledger::ProfileShape;
use cad_board::api::select::RefId;
use std::rc::Rc;

/// Strictness of "inside" and "apart", in mm: touching is neither. This is the
/// kernel's coincidence tolerance (V&S: equality is never bitwise), so a hole
/// closer to an edge than the kernel can tell apart is refused here, not left
/// to the kernel to merge.
const EPS: f64 = 1e-7;

/// The points laid along an element to judge a chain against another
/// profile: enough that an arc's chord between two of them strays from the
/// arc by less than a ten-thousandth of its radius.
const ALONG: u32 = 128;

/// A point in the sketch plane.
pub(crate) type Point = (f64, f64);

/// One element of a chain, as drawn: a line from `a` to `b`; or an arc of the
/// circle about `c` of radius `r`, from `a` to `b`, the way round `ccw` says
/// (counter-clockwise if true).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Line {
        a: Point,
        b: Point,
    },
    Arc {
        c: Point,
        r: f64,
        a: Point,
        b: Point,
        ccw: bool,
    },
}

impl Seg {
    /// Where it starts.
    pub(crate) fn start(self) -> Point {
        match self {
            Seg::Line { a, .. } | Seg::Arc { a, .. } => a,
        }
    }

    /// Where it ends.
    pub(crate) fn end(self) -> Point {
        match self {
            Seg::Line { b, .. } | Seg::Arc { b, .. } => b,
        }
    }

    fn map(self, f: impl Fn(Point) -> Point, flips: bool) -> Seg {
        match self {
            Seg::Line { a, b } => Seg::Line { a: f(a), b: f(b) },
            Seg::Arc { c, r, a, b, ccw } => Seg::Arc {
                c: f(c),
                r,
                a: f(a),
                b: f(b),
                ccw: ccw != flips,
            },
        }
    }

    /// The angle an arc turns through from its start to its end, in radians,
    /// the way it runs (0 for a line).
    fn sweep(self) -> f64 {
        match self {
            Seg::Line { .. } => 0.0,
            Seg::Arc { c, a, b, ccw, .. } => {
                let start = (a.1 - c.1).atan2(a.0 - c.0);
                let end = (b.1 - c.1).atan2(b.0 - c.0);
                let turn = if ccw { end - start } else { start - end };
                turn.rem_euclid(std::f64::consts::TAU)
            }
        }
    }

    /// Whether the direction `angle` (about an arc's centre) lies on it.
    fn spans(self, angle: f64) -> bool {
        match self {
            Seg::Line { .. } => false,
            Seg::Arc { c, a, ccw, .. } => {
                let start = (a.1 - c.1).atan2(a.0 - c.0);
                let from = if ccw { angle - start } else { start - angle };
                from.rem_euclid(std::f64::consts::TAU) <= self.sweep()
            }
        }
    }

    /// Whether an arc passes the direction of the point `p` from its centre.
    pub(crate) fn passes(self, p: Point) -> bool {
        match self {
            Seg::Line { .. } => false,
            Seg::Arc { c, .. } => self.spans((p.1 - c.1).atan2(p.0 - c.0)),
        }
    }

    /// The point a fraction `t` of the way along it.
    fn at(self, t: f64) -> Point {
        match self {
            Seg::Line { a, b } => (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)),
            Seg::Arc { c, r, a, ccw, .. } => {
                let start = (a.1 - c.1).atan2(a.0 - c.0);
                let turn = self.sweep() * t;
                let angle = if ccw { start + turn } else { start - turn };
                (c.0 + r * angle.cos(), c.1 + r * angle.sin())
            }
        }
    }

    /// How far the point is from it.
    fn distance(self, p: Point) -> f64 {
        match self {
            Seg::Line { a, b } => {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len2 = dx * dx + dy * dy;
                if len2 <= 0.0 {
                    return dist(p, a);
                }
                let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
                dist(p, (a.0 + t * dx, a.1 + t * dy))
            }
            Seg::Arc { c, r, a, b, .. } => {
                let angle = (p.1 - c.1).atan2(p.0 - c.0);
                if self.spans(angle) {
                    (dist(p, c) - r).abs()
                } else {
                    dist(p, a).min(dist(p, b))
                }
            }
        }
    }

    /// The points that bound it in x and y: its ends, and an arc's furthest
    /// points along the axes where it reaches them.
    fn extremes(self) -> Vec<Point> {
        match self {
            Seg::Line { a, b } => vec![a, b],
            Seg::Arc { c, r, a, b, .. } => {
                let quarter = std::f64::consts::FRAC_PI_2;
                let mut out = vec![a, b];
                for k in [0.0, 1.0, 2.0, 3.0] {
                    let angle = k * quarter;
                    if self.spans(angle) {
                        out.push((c.0 + r * angle.cos(), c.1 + r * angle.sin()));
                    }
                }
                out
            }
        }
    }
}

/// A closed chain of elements, each starting where the one before ends and
/// the last ending where the first starts.
pub(crate) type Chain = Rc<[Seg]>;

/// A profile as written: its place and size, from the tokens.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub(crate) kind: ProfileKind,
    /// The corner of a rectangle, the centre of a circle, the first point of
    /// a chain. Where `centre_of` is set this is a placeholder: the place is
    /// the centre of that face, which only the kernel's shapes can give.
    pub(crate) at: Point,
    /// The reference to the face whose centre is the place of this profile.
    pub(crate) centre_of: Option<RefId>,
}

impl Profile {
    pub fn kind(&self) -> &ProfileKind {
        &self.kind
    }

    /// The corner of a rectangle, the centre of a circle, the first point of
    /// a chain. Where `centre_of` is set this is a placeholder: the place is
    /// the centre of that face, which only the kernel's shapes can give.
    pub fn at(&self) -> Point {
        self.at
    }

    /// The reference to the face whose centre is the place of this profile.
    pub fn centre_of(&self) -> Option<RefId> {
        self.centre_of
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProfileKind {
    /// Width and height.
    Rect { w: f64, h: f64 },
    /// Diameter.
    Circle { d: f64 },
    /// Its elements in order round it.
    Chain(Chain),
}

/// A profile that touches or overlaps one it is not inside, or surrounds one
/// already placed, or sits in a hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Misplaced;

impl Profile {
    pub fn rect(at: Point, w: f64, h: f64) -> Profile {
        Profile {
            kind: ProfileKind::Rect { w, h },
            at,
            centre_of: None,
        }
    }

    pub fn circle(at: Point, d: f64) -> Profile {
        Profile {
            kind: ProfileKind::Circle { d },
            at,
            centre_of: None,
        }
    }

    /// A closed chain of elements; `None` for one with no elements, or whose
    /// elements do not each start where the one before ends, round to the
    /// first, within the kernel's tolerance.
    pub(crate) fn chain(segs: Vec<Seg>) -> Option<Profile> {
        let first = segs.first()?.start();
        let last = segs.last()?.end();
        let joined = segs
            .iter()
            .zip(segs.iter().skip(1))
            .all(|(a, b)| dist(a.end(), b.start()) <= EPS);
        (joined && dist(first, last) <= EPS).then(|| Profile {
            kind: ProfileKind::Chain(segs.into()),
            at: first,
            centre_of: None,
        })
    }

    /// A circle about the centre of a face.
    pub(crate) fn circle_about(face: RefId, d: f64) -> Profile {
        Profile {
            kind: ProfileKind::Circle { d },
            at: (0.0, 0.0),
            centre_of: Some(face),
        }
    }

    /// A rectangle with its corner at the centre of a face.
    pub(crate) fn rect_at(face: RefId, w: f64, h: f64) -> Profile {
        Profile {
            kind: ProfileKind::Rect { w, h },
            at: (0.0, 0.0),
            centre_of: Some(face),
        }
    }

    #[cfg(test)]
    pub(crate) fn shape(&self) -> ProfileShape {
        match &self.kind {
            ProfileKind::Rect { .. } => ProfileShape::Polygon { sides: 4 },
            ProfileKind::Circle { .. } => ProfileShape::Circle,
            ProfileKind::Chain(segs) => ProfileShape::Polygon {
                sides: u32::try_from(segs.len()).unwrap_or(u32::MAX),
            },
        }
    }

    /// The least and greatest corners of the box it fills.
    pub(crate) fn bounds(&self) -> (Point, Point) {
        let (x, y) = self.at;
        match &self.kind {
            ProfileKind::Rect { w, h } => ((x, y), (x + w, y + h)),
            ProfileKind::Circle { d } => ((x - d / 2.0, y - d / 2.0), (x + d / 2.0, y + d / 2.0)),
            ProfileKind::Chain(segs) => {
                let pts: Vec<Point> = segs.iter().flat_map(|s| s.extremes()).collect();
                let lo = pts.iter().fold((f64::INFINITY, f64::INFINITY), |m, p| {
                    (m.0.min(p.0), m.1.min(p.1))
                });
                let hi = pts
                    .iter()
                    .fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| {
                        (m.0.max(p.0), m.1.max(p.1))
                    });
                (lo, hi)
            }
        }
    }

    /// Points laid round its edge, close enough together to judge it against
    /// a chain by.
    fn edge_points(&self) -> Vec<Point> {
        let (x, y) = self.at;
        let n = f64::from(ALONG);
        let steps = |s: Seg| (0..ALONG).map(move |k| s.at(f64::from(k) / n));
        match &self.kind {
            ProfileKind::Rect { w, h } => {
                let c = [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)];
                c.iter()
                    .zip(c.iter().skip(1))
                    .flat_map(|(a, b)| steps(Seg::Line { a: *a, b: *b }))
                    .collect()
            }
            ProfileKind::Circle { d } => {
                let r = d / 2.0;
                let m = 4.0 * n;
                (0..ALONG.saturating_mul(4))
                    .map(|k| {
                        let t = std::f64::consts::TAU * f64::from(k) / m;
                        (x + r * t.cos(), y + r * t.sin())
                    })
                    .collect()
            }
            ProfileKind::Chain(segs) => segs.iter().flat_map(|s| steps(*s)).collect(),
        }
    }

    /// How far a point is from its edge.
    fn edge_distance(&self, p: Point) -> f64 {
        let (x, y) = self.at;
        match &self.kind {
            ProfileKind::Rect { w, h } => {
                let c = [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)];
                c.iter()
                    .zip(c.iter().skip(1))
                    .map(|(a, b)| Seg::Line { a: *a, b: *b }.distance(p))
                    .fold(f64::INFINITY, f64::min)
            }
            ProfileKind::Circle { d } => (dist(p, (x, y)) - d / 2.0).abs(),
            ProfileKind::Chain(segs) => segs
                .iter()
                .map(|s| s.distance(p))
                .fold(f64::INFINITY, f64::min),
        }
    }

    /// Whether a point is inside a chain: the number of times its edge,
    /// laid out as points, winds round it.
    fn encloses(segs: &[Seg], p: Point) -> bool {
        let n = f64::from(ALONG);
        let pts: Vec<Point> = segs
            .iter()
            .flat_map(|s| (0..ALONG).map(move |k| s.at(f64::from(k) / n)))
            .collect();
        let mut inside = false;
        for (a, b) in pts.iter().zip(pts.iter().cycle().skip(1)) {
            if (a.1 > p.1) != (b.1 > p.1) {
                let x = a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0);
                if p.0 < x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// How far a point lies inside the profile, from its edge: the radius of
    /// the largest circle about it that the profile holds. `None` if it is
    /// not inside.
    pub(crate) fn room(&self, (x, y): Point) -> Option<f64> {
        let (ox, oy) = self.at;
        let room = match &self.kind {
            ProfileKind::Rect { w, h } => (x - ox).min(ox + w - x).min(y - oy).min(oy + h - y),
            ProfileKind::Circle { d } => d / 2.0 - dist((x, y), (ox, oy)),
            ProfileKind::Chain(segs) => {
                if !Profile::encloses(segs, (x, y)) {
                    return None;
                }
                self.edge_distance((x, y))
            }
        };
        (room > EPS).then_some(room)
    }

    /// Whether every point of `self`'s edge lies strictly inside `outer`, and
    /// none of `outer`'s inside `self` (so a chain bent round cannot reach in).
    fn held_by(&self, outer: &Profile) -> bool {
        self.edge_points().iter().all(|p| outer.room(*p).is_some())
            && outer
                .edge_points()
                .iter()
                .all(|p| self.room(*p).is_none() && self.edge_distance(*p) > EPS)
    }

    /// Whether `self` and `other` are strictly apart, as their edges laid out
    /// say: no point of either inside the other or on its edge.
    fn clear_of(&self, other: &Profile) -> bool {
        self.edge_points()
            .iter()
            .all(|p| other.room(*p).is_none() && other.edge_distance(*p) > EPS)
    }

    /// Whether `self` lies strictly inside `outer`.
    pub(crate) fn inside(&self, outer: &Profile) -> bool {
        let (x, y) = self.at;
        let (ox, oy) = outer.at;
        match (&self.kind, &outer.kind) {
            (ProfileKind::Rect { w, h }, ProfileKind::Rect { w: ow, h: oh }) => {
                x > ox + EPS && x + w < ox + ow - EPS && y > oy + EPS && y + h < oy + oh - EPS
            }
            (ProfileKind::Circle { d }, ProfileKind::Rect { w: ow, h: oh }) => {
                let r = d / 2.0;
                x - r > ox + EPS
                    && x + r < ox + ow - EPS
                    && y - r > oy + EPS
                    && y + r < oy + oh - EPS
            }
            (ProfileKind::Circle { d }, ProfileKind::Circle { d: od }) => {
                dist((x, y), (ox, oy)) + d / 2.0 < od / 2.0 - EPS
            }
            (ProfileKind::Rect { w, h }, ProfileKind::Circle { d: od }) => {
                let far = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)]
                    .iter()
                    .map(|c| dist(*c, (ox, oy)))
                    .fold(0.0, f64::max);
                far < od / 2.0 - EPS
            }
            // a chain inside a circle: every point of it nearer the centre than the rim
            (ProfileKind::Chain(segs), ProfileKind::Circle { d: od }) => segs
                .iter()
                .flat_map(|s| {
                    let n = f64::from(ALONG);
                    (0..=ALONG).map(move |k| s.at(f64::from(k) / n))
                })
                .chain(segs.iter().flat_map(|s| s.extremes()))
                .all(|p| dist(p, (ox, oy)) < od / 2.0 - EPS),
            // a chain inside a rectangle: the box it fills is
            (ProfileKind::Chain(_), ProfileKind::Rect { .. }) => {
                let (lo, hi) = self.bounds();
                outer.room(lo).is_some() && outer.room(hi).is_some()
            }
            (ProfileKind::Rect { .. } | ProfileKind::Circle { .. }, ProfileKind::Chain(_))
            | (ProfileKind::Chain(_), ProfileKind::Chain(_)) => self.held_by(outer),
        }
    }

    /// Where this profile goes among the ones already in a sketch (`parents[i]`
    /// is the outline profile `i` is a hole in, `None` for an outline): a new
    /// outline, apart from every outline so far; or a hole, strictly inside an
    /// outline and apart from that outline's other holes. A profile that is
    /// neither, or that surrounds one already placed, is `Err`.
    pub fn place(
        &self,
        placed: &[Profile],
        parents: &[Option<usize>],
    ) -> Result<Option<usize>, Misplaced> {
        let outer = placed
            .iter()
            .zip(parents)
            .position(|(p, parent)| parent.is_none() && self.inside(p));
        match outer {
            Some(o) => {
                let clear = placed
                    .iter()
                    .zip(parents)
                    .filter(|(_, parent)| **parent == Some(o))
                    .all(|(h, _)| self.apart(h));
                if clear { Ok(Some(o)) } else { Err(Misplaced) }
            }
            None => {
                let clear = placed
                    .iter()
                    .zip(parents)
                    .filter(|(_, parent)| parent.is_none())
                    .all(|(p, _)| self.apart(p));

                if clear { Ok(None) } else { Err(Misplaced) }
            }
        }
    }

    /// The profile at `at` in the sketch plane: where the kernel's face centre
    /// puts a profile drawn about it.
    pub fn placed(&self, at: Point) -> Profile {
        let (dx, dy) = (at.0 - self.at.0, at.1 - self.at.1);
        Profile {
            at,
            ..self.shifted(dx, dy)
        }
    }

    /// The profile moved by `dx`, `dy` in the sketch plane.
    pub(crate) fn shifted(&self, dx: f64, dy: f64) -> Profile {
        let kind = match &self.kind {
            ProfileKind::Chain(segs) => ProfileKind::Chain(
                segs.iter()
                    .map(|s| s.map(|p| (p.0 + dx, p.1 + dy), false))
                    .collect(),
            ),
            k @ (ProfileKind::Rect { .. } | ProfileKind::Circle { .. }) => k.clone(),
        };
        Profile {
            kind,
            at: (self.at.0 + dx, self.at.1 + dy),
            centre_of: self.centre_of,
        }
    }

    /// The profile with every point mapped by `f`, which turns the plane over
    /// if `flips`; `None` for a rectangle, whose sides `f` may not keep square.
    pub(crate) fn mapped(&self, f: impl Fn(Point) -> Point, flips: bool) -> Option<Profile> {
        match &self.kind {
            ProfileKind::Circle { .. } => Some(Profile {
                at: f(self.at),
                ..self.clone()
            }),
            ProfileKind::Chain(segs) => {
                let segs: Chain = segs.iter().map(|s| s.map(&f, flips)).collect();
                Some(Profile {
                    at: f(self.at),
                    kind: ProfileKind::Chain(segs),
                    centre_of: self.centre_of,
                })
            }
            ProfileKind::Rect { .. } => None,
        }
    }

    /// A circle or a chain turned `degrees` about the origin of the sketch; a
    /// rectangle would no longer lie along the axes, so it has no such profile.
    pub(crate) fn turned(&self, degrees: f64) -> Option<Profile> {
        let (s, c) = degrees.to_radians().sin_cos();
        self.mapped(|(x, y)| (x * c - y * s, x * s + y * c), false)
    }

    /// A circle or a chain turned `degrees` about the point `c` of the sketch.
    pub(crate) fn turned_about(&self, degrees: f64, c: Point) -> Option<Profile> {
        self.shifted(-c.0, -c.1)
            .turned(degrees)
            .map(|p| p.shifted(c.0, c.1))
    }

    /// Whether `self` and `other` are strictly apart.
    pub(crate) fn apart(&self, other: &Profile) -> bool {
        let (x, y) = self.at;
        let (ox, oy) = other.at;
        match (&self.kind, &other.kind) {
            (ProfileKind::Rect { w, h }, ProfileKind::Rect { w: ow, h: oh }) => {
                x + w < ox - EPS || ox + ow < x - EPS || y + h < oy - EPS || oy + oh < y - EPS
            }
            (ProfileKind::Circle { d }, ProfileKind::Circle { d: od }) => {
                dist((x, y), (ox, oy)) > d / 2.0 + od / 2.0 + EPS
            }
            (ProfileKind::Circle { d }, ProfileKind::Rect { w, h }) => {
                circle_apart_from_rect((x, y), d / 2.0, (ox, oy), *w, *h)
            }
            (ProfileKind::Rect { w, h }, ProfileKind::Circle { d }) => {
                circle_apart_from_rect((ox, oy), d / 2.0, (x, y), *w, *h)
            }
            (ProfileKind::Chain(_), _) | (_, ProfileKind::Chain(_)) => {
                let ((a0, a1), (b0, b1)) = (self.bounds(), other.bounds());
                let boxes_apart = a1.0 < b0.0 - EPS
                    || b1.0 < a0.0 - EPS
                    || a1.1 < b0.1 - EPS
                    || b1.1 < a0.1 - EPS;
                boxes_apart || (self.clear_of(other) && other.clear_of(self))
            }
        }
    }
}

pub(crate) fn dist(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn circle_apart_from_rect(c: Point, r: f64, corner: Point, w: f64, h: f64) -> bool {
    let nearest = (
        c.0.clamp(corner.0, corner.0 + w),
        c.1.clamp(corner.1, corner.1 + h),
    );
    dist(c, nearest) > r + EPS
}

/// Where two circles of radius `r` about `a` and `b` cross, the crossing
/// nearer `o` first; `None` where they do not cross at two points.
pub(crate) fn crossings(a: Point, b: Point, r: f64, o: Point) -> Option<(Point, Point)> {
    let d = dist(a, b);
    if d <= EPS || d >= 2.0 * r - EPS {
        return None;
    }
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let half = (r * r - d * d / 4.0).sqrt();
    let (ux, uy) = (-(b.1 - a.1) / d, (b.0 - a.0) / d);
    let p = (mid.0 + half * ux, mid.1 + half * uy);
    let q = (mid.0 - half * ux, mid.1 - half * uy);
    Some(if dist(p, o) <= dist(q, o) {
        (p, q)
    } else {
        (q, p)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plate() -> Profile {
        Profile::rect((0.0, 0.0), 40.0, 20.0)
    }

    #[test]
    fn a_circle_inside_a_rectangle() {
        assert!(Profile::circle((12.0, 10.0), 10.0).inside(&plate()));
        // touching the edge is not inside
        assert!(!Profile::circle((5.0, 10.0), 10.0).inside(&plate()));
        assert!(!Profile::circle((2.0, 10.0), 10.0).inside(&plate()));
        assert!(!Profile::circle((38.0, 10.0), 10.0).inside(&plate()));
    }

    #[test]
    fn a_rectangle_inside_a_rectangle_or_a_circle() {
        assert!(Profile::rect((5.0, 5.0), 10.0, 5.0).inside(&plate()));
        assert!(!Profile::rect((0.0, 5.0), 10.0, 5.0).inside(&plate()));
        assert!(!Profile::rect((35.0, 5.0), 10.0, 5.0).inside(&plate()));
        let disc = Profile::circle((20.0, 10.0), 40.0);
        assert!(Profile::rect((15.0, 8.0), 10.0, 4.0).inside(&disc));
        assert!(!Profile::rect((0.0, 0.0), 10.0, 10.0).inside(&disc));
    }

    #[test]
    fn a_circle_inside_a_circle() {
        let outer = Profile::circle((0.0, 0.0), 20.0);
        assert!(Profile::circle((0.0, 0.0), 10.0).inside(&outer));
        assert!(Profile::circle((3.0, 0.0), 10.0).inside(&outer));
        assert!(!Profile::circle((5.0, 0.0), 10.0).inside(&outer));
    }

    #[test]
    fn holes_apart_and_not() {
        let a = Profile::circle((12.0, 10.0), 10.0);
        assert!(a.apart(&Profile::circle((28.0, 10.0), 10.0)));
        assert!(!a.apart(&Profile::circle((20.0, 10.0), 10.0)));
        // tangent circles touch: not apart
        assert!(!a.apart(&Profile::circle((22.0, 10.0), 10.0)));
        assert!(Profile::rect((0.0, 0.0), 5.0, 5.0).apart(&Profile::rect((10.0, 0.0), 5.0, 5.0)));
        assert!(!Profile::rect((0.0, 0.0), 5.0, 5.0).apart(&Profile::rect((5.0, 0.0), 5.0, 5.0)));
        assert!(Profile::circle((20.0, 0.0), 4.0).apart(&Profile::rect((0.0, -2.0), 10.0, 4.0)));
        assert!(!Profile::circle((11.0, 0.0), 4.0).apart(&Profile::rect((0.0, -2.0), 10.0, 4.0)));
        // and symmetric
        assert!(Profile::rect((0.0, -2.0), 10.0, 4.0).apart(&Profile::circle((20.0, 0.0), 4.0)));
    }

    /// Closer than the kernel's tolerance is touching.
    #[test]
    fn within_the_kernels_tolerance_is_touching() {
        // a Ø10 hole whose edge is 5e-8 mm inside the plate's edge
        let almost = Profile::circle((5.0 + 5e-8, 10.0), 10.0);
        assert!(!almost.inside(&plate()));
        let clear = Profile::circle((5.0 + 1e-3, 10.0), 10.0);
        assert!(clear.inside(&plate()));
        // and two circles 5e-8 mm apart
        let a = Profile::circle((0.0, 0.0), 10.0);
        assert!(!a.apart(&Profile::circle((10.0 + 5e-8, 0.0), 10.0)));
        assert!(a.apart(&Profile::circle((10.0 + 1e-3, 0.0), 10.0)));
    }

    #[test]
    fn shapes() {
        assert_eq!(plate().shape(), ProfileShape::Polygon { sides: 4 });
        assert_eq!(
            Profile::circle((0.0, 0.0), 1.0).shape(),
            ProfileShape::Circle
        );
    }

    fn lines(pts: &[Point]) -> Vec<Seg> {
        pts.iter()
            .zip(pts.iter().cycle().skip(1))
            .map(|(a, b)| Seg::Line { a: *a, b: *b })
            .collect()
    }

    /// A chain closes only where each element starts where the one before
    /// ended, round to the first.
    #[test]
    fn a_chain_closes_round_to_its_first_point() {
        let l = lines(&[
            (0.0, 0.0),
            (30.0, 0.0),
            (30.0, 10.0),
            (10.0, 20.0),
            (0.0, 20.0),
        ]);
        let p = Profile::chain(l.clone()).unwrap();
        assert_eq!(p.shape(), ProfileShape::Polygon { sides: 5 });
        assert_eq!(p.bounds(), ((0.0, 0.0), (30.0, 20.0)));
        let mut open = l;
        open.pop();
        assert_eq!(Profile::chain(open), None);
        assert_eq!(Profile::chain(Vec::new()), None);
    }

    /// An L-shaped outline holds a hole in its foot, not one in its corner.
    #[test]
    fn a_chain_holds_what_is_inside_it_and_not_what_its_notch_leaves() {
        let l = Profile::chain(lines(&[
            (0.0, 0.0),
            (40.0, 0.0),
            (40.0, 10.0),
            (10.0, 10.0),
            (10.0, 40.0),
            (0.0, 40.0),
        ]))
        .unwrap();
        assert!(Profile::circle((30.0, 5.0), 4.0).inside(&l));
        assert!(Profile::circle((5.0, 30.0), 4.0).inside(&l));
        // in the notch, inside the box but not the chain
        assert!(!Profile::circle((25.0, 25.0), 4.0).inside(&l));
        assert!(Profile::circle((25.0, 25.0), 4.0).apart(&l));
        assert!(l.room((5.0, 5.0)).is_some());
        assert!(l.room((25.0, 25.0)).is_none());
    }

    /// Two circles cross at two points, the one nearer the point asked first.
    #[test]
    fn two_circles_cross_where_the_formula_says() {
        let (near, far) = crossings((0.0, -4.0), (4.0, 0.0), 24.0, (0.0, 0.0)).unwrap();
        for p in [near, far] {
            assert!((dist(p, (0.0, -4.0)) - 24.0).abs() < 1e-12);
            assert!((dist(p, (4.0, 0.0)) - 24.0).abs() < 1e-12);
        }
        assert!(dist(near, (0.0, 0.0)) < dist(far, (0.0, 0.0)));
        assert_eq!(crossings((0.0, 0.0), (50.0, 0.0), 24.0, (0.0, 0.0)), None);
    }

    /// An arc runs the way it is drawn: a quarter counter-clockwise from +x.
    #[test]
    fn an_arc_spans_its_turn() {
        let q = Seg::Arc {
            c: (0.0, 0.0),
            r: 10.0,
            a: (10.0, 0.0),
            b: (0.0, 10.0),
            ccw: true,
        };
        assert!((q.sweep() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert!(q.spans(0.5));
        assert!(!q.spans(-0.5));
        assert!((q.distance((20.0, 0.0)) - 10.0).abs() < 1e-12);
        assert!((q.distance((0.0, -10.0)) - 200f64.sqrt()).abs() < 1e-12);
        let back = Seg::Arc {
            c: (0.0, 0.0),
            r: 10.0,
            a: (10.0, 0.0),
            b: (0.0, 10.0),
            ccw: false,
        };
        assert!((back.sweep() - 3.0 * std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }
}
