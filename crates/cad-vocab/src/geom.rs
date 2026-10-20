//! Profile geometry: just enough to say that a hole lies inside the outline and
//! apart from the other holes. The board counts topology; whether one profile
//! is a hole in another is a question about these numbers, so it is asked here,
//! before the board is told (Law 5).

#[cfg(test)]
use cad_board::api::ProfileShape;
use cad_board::api::RefId;

/// Strictness of "inside" and "apart", in mm: touching is neither. This is the
/// kernel's coincidence tolerance (V&S: equality is never bitwise), so a hole
/// closer to an edge than the kernel can tell apart is refused here, not left
/// to the kernel to merge.
const EPS: f64 = 1e-7;

/// A profile as written: its place and size, from the tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub(crate) kind: ProfileKind,
    /// The corner of a rectangle, the centre of a circle. Where `centre_of` is
    /// set this is a placeholder: the place is the centre of that face, which
    /// only the kernel's shapes can give.
    pub(crate) at: (f64, f64),
    /// The reference to the face whose centre is the place of this profile.
    pub(crate) centre_of: Option<RefId>,
}

impl Profile {
    pub fn kind(&self) -> ProfileKind {
        self.kind
    }

    /// The corner of a rectangle, the centre of a circle. Where `centre_of` is
    /// set this is a placeholder: the place is the centre of that face, which
    /// only the kernel's shapes can give.
    pub fn at(&self) -> (f64, f64) {
        self.at
    }

    /// The reference to the face whose centre is the place of this profile.
    pub fn centre_of(&self) -> Option<RefId> {
        self.centre_of
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProfileKind {
    /// Width and height.
    Rect { w: f64, h: f64 },
    /// Diameter.
    Circle { d: f64 },
}

/// A profile that touches or overlaps one it is not inside, or surrounds one
/// already placed, or sits in a hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Misplaced;

impl Profile {
    pub fn rect(at: (f64, f64), w: f64, h: f64) -> Profile {
        Profile {
            kind: ProfileKind::Rect { w, h },
            at,
            centre_of: None,
        }
    }

    pub fn circle(at: (f64, f64), d: f64) -> Profile {
        Profile {
            kind: ProfileKind::Circle { d },
            at,
            centre_of: None,
        }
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
    pub(crate) fn shape(self) -> ProfileShape {
        match self.kind {
            ProfileKind::Rect { .. } => ProfileShape::Polygon { sides: 4 },
            ProfileKind::Circle { .. } => ProfileShape::Circle,
        }
    }

    /// How far a point lies inside the profile, from its edge: the radius of
    /// the largest circle about it that the profile holds. `None` if it is
    /// not inside.
    pub(crate) fn room(self, (x, y): (f64, f64)) -> Option<f64> {
        let (ox, oy) = self.at;
        let room = match self.kind {
            ProfileKind::Rect { w, h } => (x - ox).min(ox + w - x).min(y - oy).min(oy + h - y),
            ProfileKind::Circle { d } => d / 2.0 - dist((x, y), (ox, oy)),
        };
        (room > EPS).then_some(room)
    }

    /// Whether `self` lies strictly inside `outer`.
    pub(crate) fn inside(self, outer: Profile) -> bool {
        let (x, y) = self.at;
        let (ox, oy) = outer.at;
        match (self.kind, outer.kind) {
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
        }
    }

    /// Where this profile goes among the ones already in a sketch (`parents[i]`
    /// is the outline profile `i` is a hole in, `None` for an outline): a new
    /// outline, apart from every outline so far; or a hole, strictly inside an
    /// outline and apart from that outline's other holes. A profile that is
    /// neither, or that surrounds one already placed, is `Err`.
    pub fn place(
        self,
        placed: &[Profile],
        parents: &[Option<usize>],
    ) -> Result<Option<usize>, Misplaced> {
        let outer = placed
            .iter()
            .enumerate()
            .find(|(i, p)| parents[*i].is_none() && self.inside(**p))
            .map(|(i, _)| i);
        match outer {
            Some(o) => {
                let clear = placed
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| parents[*i] == Some(o))
                    .all(|(_, h)| self.apart(*h));
                if clear { Ok(Some(o)) } else { Err(Misplaced) }
            }
            None => {
                let clear = placed
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| parents[*i].is_none())
                    .all(|(_, p)| self.apart(*p));
                if clear { Ok(None) } else { Err(Misplaced) }
            }
        }
    }

    /// The profile at `at` in the sketch plane: where the kernel's face centre
    /// puts a profile drawn about it.
    pub fn placed(self, at: (f64, f64)) -> Profile {
        Profile { at, ..self }
    }

    /// The profile moved by `dx`, `dy` in the sketch plane.
    pub(crate) fn shifted(self, dx: f64, dy: f64) -> Profile {
        Profile {
            at: (self.at.0 + dx, self.at.1 + dy),
            ..self
        }
    }

    /// A circle turned `degrees` about the origin of the sketch; a rectangle
    /// would no longer lie along the axes, so it has no such profile.
    pub(crate) fn turned(self, degrees: f64) -> Option<Profile> {
        match self.kind {
            ProfileKind::Circle { .. } => {
                let (s, c) = degrees.to_radians().sin_cos();
                let (x, y) = self.at;
                Some(Profile {
                    at: (x * c - y * s, x * s + y * c),
                    ..self
                })
            }
            ProfileKind::Rect { .. } => None,
        }
    }

    /// A circle turned `degrees` about the point `c` of the sketch.
    pub(crate) fn turned_about(self, degrees: f64, c: (f64, f64)) -> Option<Profile> {
        self.shifted(-c.0, -c.1)
            .turned(degrees)
            .map(|p| p.shifted(c.0, c.1))
    }

    /// Whether `self` and `other` are strictly apart.
    pub(crate) fn apart(self, other: Profile) -> bool {
        let (x, y) = self.at;
        let (ox, oy) = other.at;
        match (self.kind, other.kind) {
            (ProfileKind::Rect { w, h }, ProfileKind::Rect { w: ow, h: oh }) => {
                x + w < ox - EPS || ox + ow < x - EPS || y + h < oy - EPS || oy + oh < y - EPS
            }
            (ProfileKind::Circle { d }, ProfileKind::Circle { d: od }) => {
                dist((x, y), (ox, oy)) > d / 2.0 + od / 2.0 + EPS
            }
            (ProfileKind::Circle { d }, ProfileKind::Rect { w, h }) => {
                circle_apart_from_rect((x, y), d / 2.0, (ox, oy), w, h)
            }
            (ProfileKind::Rect { w, h }, ProfileKind::Circle { d }) => {
                circle_apart_from_rect((ox, oy), d / 2.0, (x, y), w, h)
            }
        }
    }
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn circle_apart_from_rect(c: (f64, f64), r: f64, corner: (f64, f64), w: f64, h: f64) -> bool {
    let nearest = (
        c.0.clamp(corner.0, corner.0 + w),
        c.1.clamp(corner.1, corner.1 + h),
    );
    dist(c, nearest) > r + EPS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plate() -> Profile {
        Profile::rect((0.0, 0.0), 40.0, 20.0)
    }

    #[test]
    fn a_circle_inside_a_rectangle() {
        assert!(Profile::circle((12.0, 10.0), 10.0).inside(plate()));
        // touching the edge is not inside
        assert!(!Profile::circle((5.0, 10.0), 10.0).inside(plate()));
        assert!(!Profile::circle((2.0, 10.0), 10.0).inside(plate()));
        assert!(!Profile::circle((38.0, 10.0), 10.0).inside(plate()));
    }

    #[test]
    fn a_rectangle_inside_a_rectangle_or_a_circle() {
        assert!(Profile::rect((5.0, 5.0), 10.0, 5.0).inside(plate()));
        assert!(!Profile::rect((0.0, 5.0), 10.0, 5.0).inside(plate()));
        assert!(!Profile::rect((35.0, 5.0), 10.0, 5.0).inside(plate()));
        let disc = Profile::circle((20.0, 10.0), 40.0);
        assert!(Profile::rect((15.0, 8.0), 10.0, 4.0).inside(disc));
        assert!(!Profile::rect((0.0, 0.0), 10.0, 10.0).inside(disc));
    }

    #[test]
    fn a_circle_inside_a_circle() {
        let outer = Profile::circle((0.0, 0.0), 20.0);
        assert!(Profile::circle((0.0, 0.0), 10.0).inside(outer));
        assert!(Profile::circle((3.0, 0.0), 10.0).inside(outer));
        assert!(!Profile::circle((5.0, 0.0), 10.0).inside(outer));
    }

    #[test]
    fn holes_apart_and_not() {
        let a = Profile::circle((12.0, 10.0), 10.0);
        assert!(a.apart(Profile::circle((28.0, 10.0), 10.0)));
        assert!(!a.apart(Profile::circle((20.0, 10.0), 10.0)));
        // tangent circles touch: not apart
        assert!(!a.apart(Profile::circle((22.0, 10.0), 10.0)));
        assert!(Profile::rect((0.0, 0.0), 5.0, 5.0).apart(Profile::rect((10.0, 0.0), 5.0, 5.0)));
        assert!(!Profile::rect((0.0, 0.0), 5.0, 5.0).apart(Profile::rect((5.0, 0.0), 5.0, 5.0)));
        assert!(Profile::circle((20.0, 0.0), 4.0).apart(Profile::rect((0.0, -2.0), 10.0, 4.0)));
        assert!(!Profile::circle((11.0, 0.0), 4.0).apart(Profile::rect((0.0, -2.0), 10.0, 4.0)));
        // and symmetric
        assert!(Profile::rect((0.0, -2.0), 10.0, 4.0).apart(Profile::circle((20.0, 0.0), 4.0)));
    }

    /// Closer than the kernel's tolerance is touching.
    #[test]
    fn within_the_kernels_tolerance_is_touching() {
        // a Ø10 hole whose edge is 5e-8 mm inside the plate's edge
        let almost = Profile::circle((5.0 + 5e-8, 10.0), 10.0);
        assert!(!almost.inside(plate()));
        let clear = Profile::circle((5.0 + 1e-3, 10.0), 10.0);
        assert!(clear.inside(plate()));
        // and two circles 5e-8 mm apart
        let a = Profile::circle((0.0, 0.0), 10.0);
        assert!(!a.apart(Profile::circle((10.0 + 5e-8, 0.0), 10.0)));
        assert!(a.apart(Profile::circle((10.0 + 1e-3, 0.0), 10.0)));
    }

    #[test]
    fn shapes() {
        assert_eq!(plate().shape(), ProfileShape::Polygon { sides: 4 });
        assert_eq!(
            Profile::circle((0.0, 0.0), 1.0).shape(),
            ProfileShape::Circle
        );
    }
}
