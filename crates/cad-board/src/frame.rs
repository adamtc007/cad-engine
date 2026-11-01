//! The frame of a sketch (V&S: The board, layer 1 Frame): where its origin is
//! and which way its axes run, in the world.
//!
//! A sketch on the XY plane has the world's axes, its origin lifted by `:at`.
//! A sketch on a face has a frame the face defines, by a rule and from the
//! kernel's facts about the face: the origin at the face's centre or at a
//! stated corner; `u` along the face's longest straight edge; `v = n × u`, where
//! `n` is the face's outward normal. Nothing here asks the kernel: the facts
//! are the shapes an oracle already reported.

use crate::topology::{Curve, FaceInfo, Shape, Surface, TOL, Vec3, dot, near};

/// A frame: an origin and three axes, `n = u × v`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub(crate) origin: Vec3,
    pub(crate) u: Vec3,
    pub(crate) v: Vec3,
    /// The normal: out of the material, for a sketch on a face.
    pub(crate) n: Vec3,
}

impl Frame {
    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn u(&self) -> Vec3 {
        self.u
    }

    pub fn v(&self) -> Vec3 {
        self.v
    }

    /// The normal: out of the material, for a sketch on a face.
    pub fn n(&self) -> Vec3 {
        self.n
    }
}

/// Where a face's frame has its origin: the face's centre, or one of its
/// corners as the face is seen from outside (`u` to the right, `v` up).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameOrigin {
    Centre,
    LowerLeft,
    LowerRight,
    UpperLeft,
    UpperRight,
}

impl FrameOrigin {
    /// The name a source gives it, as `:from` takes it.
    pub fn name(self) -> &'static str {
        match self {
            FrameOrigin::Centre => "centre",
            FrameOrigin::LowerLeft => "lower-left",
            FrameOrigin::LowerRight => "lower-right",
            FrameOrigin::UpperLeft => "upper-left",
            FrameOrigin::UpperRight => "upper-right",
        }
    }

    pub(crate) const ALL: [FrameOrigin; 5] = [
        FrameOrigin::Centre,
        FrameOrigin::LowerLeft,
        FrameOrigin::LowerRight,
        FrameOrigin::UpperLeft,
        FrameOrigin::UpperRight,
    ];

    pub fn parse(name: &str) -> Option<FrameOrigin> {
        FrameOrigin::ALL.into_iter().find(|o| o.name() == name)
    }
}

/// Why a face gives no frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoFrame {
    /// The face is not planar.
    NotPlanar,
    /// The face has no corner that is lowest (or highest) in both `u` and `v`.
    NoSuchCorner(FrameOrigin),
}

pub(crate) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn scale(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: Vec3) -> Option<Vec3> {
    let len = dot(a, a).sqrt();
    (len > TOL).then(|| scale(a, 1.0 / len))
}

/// The direction with the sign that makes its first clear component (x, then
/// y, then z) positive: an edge has no direction of its own, so the rule picks one.
fn signed(d: Vec3) -> Vec3 {
    let first = d.iter().copied().find(|c| c.abs() > 1e-9).unwrap_or(0.0);
    if first < 0.0 { scale(d, -1.0) } else { d }
}

/// Two directions square to `n` and to each other: the world axes, where `n` is one.
pub(crate) fn square_to(n: Vec3) -> (Vec3, Vec3) {
    let pick = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(sub(pick, scale(n, dot(pick, n)))).unwrap_or([1.0, 0.0, 0.0]);
    (u, cross(n, u))
}

impl Frame {
    /// The XY plane lifted by `z`: the world's axes.
    pub fn xy(z: f64) -> Frame {
        Frame {
            origin: [0.0, 0.0, z],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
            n: [0.0, 0.0, 1.0],
        }
    }

    /// The same frame moved `by` along its normal (`:at`).
    pub fn lifted(self, by: f64) -> Frame {
        Frame {
            origin: add(self.origin, scale(self.n, by)),
            ..self
        }
    }

    /// The same frame with its origin at `origin`.
    pub fn at(self, origin: Vec3) -> Frame {
        Frame { origin, ..self }
    }

    /// The point `x, y` of the sketch, in the world.
    pub fn point(self, x: f64, y: f64) -> Vec3 {
        add(self.origin, add(scale(self.u, x), scale(self.v, y)))
    }

    /// A world point, in the sketch's coordinates (projected onto its plane).
    pub fn local(self, p: Vec3) -> (f64, f64) {
        let d = sub(p, self.origin);
        (dot(d, self.u), dot(d, self.v))
    }

    /// How far the plane of the frame lies along its normal from the world origin.
    pub fn level(self) -> f64 {
        dot(self.n, self.origin)
    }
}

/// The frame a planar face gives a sketch drawn on it, from the facts the
/// oracle reported about the shape the face belongs to.
pub fn face_frame(face: &FaceInfo, shape: &Shape, from: FrameOrigin) -> Result<Frame, NoFrame> {
    let Surface::Plane { normal, .. } = face.surface else {
        return Err(NoFrame::NotPlanar);
    };
    let n = unit(normal).ok_or(NoFrame::NotPlanar)?;
    let lines: Vec<(Vec3, Vec3)> = shape
        .edges
        .iter()
        .filter(|e| e.faces.contains(&face.name))
        .filter_map(|e| match e.curve {
            Curve::Line { from: start, to } => Some((start, to)),
            Curve::Circle { .. } | Curve::Other => None,
        })
        .collect();
    // u: along the longest straight edge; of edges equally long, the one most
    // along x, then y, then z. A face with no straight edge takes x (or y) in its plane.
    let length = |(a, b): &(Vec3, Vec3)| dot(sub(*b, *a), sub(*b, *a)).sqrt();
    let longest = lines.iter().map(length).fold(0.0, f64::max);
    let mut along: Vec<Vec3> = lines
        .iter()
        .filter(|l| near(length(l), longest))
        .filter_map(|(a, b)| unit(sub(*b, *a)).map(signed))
        .collect();
    along.sort_by(|a, b| {
        let key = |d: &Vec3| [-d[0].abs(), -d[1].abs(), -d[2].abs()];
        key(a)
            .partial_cmp(&key(b))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let in_plane = |d: Vec3| unit(sub(d, scale(n, dot(d, n)))).map(signed);
    let u = along
        .first()
        .copied()
        .or_else(|| in_plane([1.0, 0.0, 0.0]))
        .or_else(|| in_plane([0.0, 1.0, 0.0]))
        .ok_or(NoFrame::NotPlanar)?;
    let v = cross(n, u);
    let centre = Frame {
        origin: face.boundary,
        u,
        v,
        n,
    };
    let origin = match from {
        FrameOrigin::Centre => face.boundary,
        corner @ (FrameOrigin::LowerLeft
        | FrameOrigin::LowerRight
        | FrameOrigin::UpperLeft
        | FrameOrigin::UpperRight) => {
            let (low_u, low_v) = match corner {
                FrameOrigin::LowerLeft => (true, true),
                FrameOrigin::LowerRight => (false, true),
                FrameOrigin::UpperLeft => (true, false),
                FrameOrigin::UpperRight | FrameOrigin::Centre => (false, false),
            };
            let pick = |x: f64, low: bool| if low { -x } else { x };
            let points: Vec<Vec3> = lines.iter().flat_map(|(a, b)| [*a, *b]).collect();
            let best = |axis: fn((f64, f64)) -> f64, low: bool| {
                points
                    .iter()
                    .map(|p| pick(axis(centre.local(*p)), low))
                    .fold(f64::NEG_INFINITY, f64::max)
            };
            let (bu, bv) = (best(|c| c.0, low_u), best(|c| c.1, low_v));
            *points
                .iter()
                .find(|p| {
                    let c = centre.local(**p);
                    near(pick(c.0, low_u), bu) && near(pick(c.1, low_v), bv)
                })
                .ok_or(NoFrame::NoSuchCorner(corner))?
        }
    };
    Ok(Frame { origin, ..centre })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::{EdgeInfo, ElementName, Origin};

    fn wall(name: &str, normal: Vec3, centre: Vec3, corners: [Vec3; 4]) -> Shape {
        let face = FaceInfo {
            name: ElementName::new(name),
            surface: Surface::Plane {
                normal,
                offset: dot(normal, centre),
            },
            centre,
            boundary: centre,
            area: 1.0,
            origin: Origin::Lateral,
            inward: false,
            bounds: None,
            source: None,
            from: None,
            carved: false,
        };
        let edges = (0..4)
            .map(|i| EdgeInfo {
                name: ElementName::new(format!("Edge{i}")),
                curve: Curve::Line {
                    from: corners[i],
                    to: corners[(i + 1) % 4],
                },
                faces: vec![ElementName::new(name)],
                origin: Origin::Other,
                ends: [corners[i], corners[(i + 1) % 4]],
            })
            .collect();
        Shape {
            faces: vec![face],
            edges,
            vertices: Vec::new(),
            tool: Vec::new(),
            geometry_only: false,
        }
    }

    /// The front of a 120 x 80 x 60 block: y = 0, facing -y.
    fn front() -> Shape {
        wall(
            "Face1",
            [0.0, -1.0, 0.0],
            [60.0, 0.0, 30.0],
            [
                [0.0, 0.0, 0.0],
                [120.0, 0.0, 0.0],
                [120.0, 0.0, 60.0],
                [0.0, 0.0, 60.0],
            ],
        )
    }

    fn frame(s: &Shape, from: FrameOrigin) -> Result<Frame, NoFrame> {
        face_frame(&s.faces[0], s, from)
    }

    #[test]
    fn a_wall_is_drawn_along_its_longest_edge_with_v_up() {
        let f = frame(&front(), FrameOrigin::Centre).unwrap();
        assert_eq!(f.origin, [60.0, 0.0, 30.0]);
        assert_eq!(f.u, [1.0, 0.0, 0.0]);
        // v = n × u = (-y) × x = +z
        assert_eq!(f.v, [0.0, 0.0, 1.0]);
        assert_eq!(f.point(-30.0, 10.0), [30.0, 0.0, 40.0]);
        assert_eq!(f.local([30.0, 0.0, 40.0]), (-30.0, 10.0));
    }

    #[test]
    fn a_corner_is_lowest_or_highest_in_both_axes() {
        let s = front();
        assert_eq!(
            frame(&s, FrameOrigin::LowerLeft).unwrap().origin,
            [0.0, 0.0, 0.0]
        );
        assert_eq!(
            frame(&s, FrameOrigin::UpperRight).unwrap().origin,
            [120.0, 0.0, 60.0]
        );
        assert_eq!(
            frame(&s, FrameOrigin::LowerRight).unwrap().origin,
            [120.0, 0.0, 0.0]
        );
    }

    #[test]
    fn the_bottom_is_drawn_from_below() {
        let s = wall(
            "Face5",
            [0.0, 0.0, -1.0],
            [60.0, 40.0, 0.0],
            [
                [0.0, 0.0, 0.0],
                [120.0, 0.0, 0.0],
                [120.0, 80.0, 0.0],
                [0.0, 80.0, 0.0],
            ],
        );
        let f = frame(&s, FrameOrigin::Centre).unwrap();
        assert_eq!((f.u, f.v), ([1.0, 0.0, 0.0], [0.0, -1.0, 0.0]));
        // seen from below, lower-left is the corner at +y
        assert_eq!(
            frame(&s, FrameOrigin::LowerLeft).unwrap().origin,
            [0.0, 80.0, 0.0]
        );
    }

    #[test]
    fn a_square_face_takes_the_edge_most_along_x() {
        let s = wall(
            "Face6",
            [0.0, 0.0, 1.0],
            [5.0, 5.0, 10.0],
            [
                [0.0, 10.0, 10.0],
                [0.0, 0.0, 10.0],
                [10.0, 0.0, 10.0],
                [10.0, 10.0, 10.0],
            ],
        );
        let f = frame(&s, FrameOrigin::Centre).unwrap();
        assert_eq!((f.u, f.v), ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
    }

    #[test]
    fn a_face_without_corners_has_no_corner_origin() {
        let mut s = front();
        s.edges.clear();
        let f = frame(&s, FrameOrigin::Centre).unwrap();
        assert_eq!(f.u, [1.0, 0.0, 0.0]);
        assert_eq!(
            frame(&s, FrameOrigin::LowerLeft),
            Err(NoFrame::NoSuchCorner(FrameOrigin::LowerLeft))
        );
    }

    #[test]
    fn xy_is_the_world_lifted() {
        let f = Frame::xy(60.0);
        assert_eq!(f.lifted(5.0).origin, [0.0, 0.0, 65.0]);
        assert_eq!(f.level(), 60.0);
        assert_eq!(cross(f.u, f.v), f.n);
    }
}
