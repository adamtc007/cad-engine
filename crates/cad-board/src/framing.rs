//! The frame a face gives a sketch drawn on it, stated by the board from
//! source, before the kernel has shaped the face (T5.0, cad-core-007 ruling
//! 2): `legal_moves` offers a face sketch only where the board can state
//! the face's frame, and a face it cannot frame is the kernel's to say,
//! not a move the kernel then refuses. The frame is the one the kernel's
//! face will give (`face_frame`, on the face the pad's prism has), while
//! nothing after the pad can have changed that face's boundary.

use board_core::api::Order;

use crate::board::Cursor;
use crate::board::{Board, NodeId};
use crate::footprint::Region;
use crate::frame::{Frame, FrameOrigin, face_frame};
use crate::kinds::FeatureKind;
use crate::topology::{Curve, EdgeInfo, ElementName, FaceInfo, Origin, Shape, Surface, TOL, Vec3};
use crate::word::Word;

impl Board {
    /// The frame a sketch drawn on `face` (`top-of`, `bottom-of`,
    /// `front-of`, `back-of`, `left-of`, `right-of`) of the pad `sweep`
    /// takes from the corner `from`, at the cursor, and the face's size
    /// along its u and v: where the board can state them before the kernel
    /// speaks. That is a pad of one rectangle whose prism is on the board,
    /// and after it in its body nothing but cuts strictly inside its
    /// outline and bosses standing on it (a dress-up may round the face's
    /// corners; anything else may move its edges). `None` otherwise: the
    /// face sketch is `NeedsRehearsal`, the kernel's to frame.
    pub fn sketch_frame(
        &self,
        sweep: NodeId,
        face: Word,
        from: FrameOrigin,
        at: Cursor,
    ) -> Option<(Frame, [f64; 2])> {
        if self.feature_kind(sweep) != Ok(FeatureKind::Pad) || !self.stands(sweep, at) {
            return None;
        }
        let prism = self.footprint(sweep)?;
        let [Region::Rect { corner, w, h }] = prism.outlines.as_slice() else {
            return None;
        };
        let n = self.frame(self.profile_sketch(sweep)?)?.n();
        let k = prism.axis;
        let up = n.get(k).copied()?;
        if (up.abs() - 1.0).abs() > TOL || !self.untouched(sweep, at, |r| r.inside(*corner, *w, *h))
        {
            return None;
        }
        // the world axes across the prism, as its outlines are written
        let (a, b) = match k {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let (lo, hi) = prism.span;
        let point = |pa: f64, pb: f64, pk: f64| {
            let mut p = [0.0; 3];
            for (i, v) in [(a, pa), (b, pb), (k, pk)] {
                if let Some(c) = p.get_mut(i) {
                    *c = v;
                }
            }
            p
        };
        let (a0, a1, b0, b1) = (corner.0, corner.0 + w, corner.1, corner.1 + h);
        let axis = |i: usize, s: f64| {
            let mut d = [0.0; 3];
            if let Some(c) = d.get_mut(i) {
                *c = s;
            }
            d
        };
        // the face's four corners in order round it, and its outward normal
        let (corners, normal) = if matches!(face, Word::TopOf | Word::BottomOf) {
            let top = face == Word::TopOf;
            // the end the pad was swept to is its top
            let level = if (up > 0.0) == top { hi } else { lo };
            let out = if (up > 0.0) == top { 1.0 } else { -1.0 };
            (
                [
                    point(a0, b0, level),
                    point(a1, b0, level),
                    point(a1, b1, level),
                    point(a0, b1, level),
                ],
                axis(k, out),
            )
        } else {
            let (world, out) = side_of(face)?;
            if world == k {
                return None;
            }
            let across_a = world == a;
            let at_side = match (across_a, out > 0.0) {
                (true, true) => a1,
                (true, false) => a0,
                (false, true) => b1,
                (false, false) => b0,
            };
            let side = |along: f64, pk: f64| {
                if across_a {
                    point(at_side, along, pk)
                } else {
                    point(along, at_side, pk)
                }
            };
            let (s0, s1) = if across_a { (b0, b1) } else { (a0, a1) };
            (
                [side(s0, lo), side(s1, lo), side(s1, hi), side(s0, hi)],
                axis(world, out),
            )
        };
        let frame = face_frame_of(corners, normal, from)?;
        let extent = |f: fn((f64, f64)) -> f64| {
            corners
                .iter()
                .map(|p| f(frame.local(*p)))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(least, most), x| {
                    (least.min(x), most.max(x))
                })
        };
        let (u, v) = (extent(|c| c.0), extent(|c| c.1));
        Some((frame, [u.1 - u.0, v.1 - v.0]))
    }

    /// Whether nothing after `sweep` in its body, up to the cursor, can
    /// have moved the edges of its faces: each cut's footprint along the
    /// prism's axis and every outline of it `inside` the pad's, each pad a
    /// boss; no dress-up, nothing else.
    fn untouched(&self, sweep: NodeId, at: Cursor, inside: impl Fn(&Region) -> bool) -> bool {
        let Some(axis) = self.footprint(sweep).map(|p| p.axis) else {
            return false;
        };
        let mut chain = Vec::new();
        let mut step = self.tip(at);
        while let Some(f) = step {
            if f == sweep {
                break;
            }
            chain.push(f);
            step = Order::base(self, f);
        }
        if step != Some(sweep) {
            return false;
        }
        chain.into_iter().all(|f| match self.feature_kind(f) {
            Ok(FeatureKind::Pocket | FeatureKind::Hole | FeatureKind::Pattern) => self
                .footprint(f)
                .is_some_and(|p| p.axis == axis && p.outlines.iter().all(&inside)),
            Ok(FeatureKind::Pad) => self.boss(f),
            Ok(
                FeatureKind::Fillet
                | FeatureKind::Chamfer
                | FeatureKind::Revolve
                | FeatureKind::Groove
                | FeatureKind::Loft
                | FeatureKind::Sweep
                | FeatureKind::Mirror
                | FeatureKind::Import,
            )
            | Err(_) => false,
        })
    }
}

/// The world axis a side face looks along, and which way: `front-of` −y,
/// `back-of` +y, `left-of` −x, `right-of` +x; `None` for any other word.
fn side_of(face: Word) -> Option<(usize, f64)> {
    [
        (Word::FrontOf, (1, -1.0)),
        (Word::BackOf, (1, 1.0)),
        (Word::LeftOf, (0, -1.0)),
        (Word::RightOf, (0, 1.0)),
    ]
    .into_iter()
    .find_map(|(w, s)| (w == face).then_some(s))
}

impl Region {
    /// Whether the region lies strictly inside the rectangle at `corner`,
    /// `w` by `h`: touching is not inside.
    fn inside(&self, corner: (f64, f64), w: f64, h: f64) -> bool {
        let ((x0, y0), (x1, y1)) = self.bounds();
        x0 > corner.0 + TOL
            && y0 > corner.1 + TOL
            && x1 < corner.0 + w - TOL
            && y1 < corner.1 + h - TOL
    }
}

/// The frame the kernel's rule gives a planar face with these four corners
/// in order round it and this outward normal (`face_frame`, on the face
/// the kernel would report).
fn face_frame_of(corners: [Vec3; 4], normal: Vec3, from: FrameOrigin) -> Option<Frame> {
    let name = ElementName::new("Face1");
    let centre = corners.iter().fold([0.0; 3], |c, p| {
        [c[0] + p[0] / 4.0, c[1] + p[1] / 4.0, c[2] + p[2] / 4.0]
    });
    let face = FaceInfo {
        name: name.clone(),
        surface: Surface::Plane {
            normal,
            offset: crate::topology::dot(normal, centre),
        },
        centre,
        boundary: centre,
        area: 0.0,
        origin: Origin::Other,
        inward: false,
        bounds: None,
        source: None,
        from: None,
        carved: false,
    };
    let edges = corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .zip(["Edge1", "Edge2", "Edge3", "Edge4"])
        .map(|((p, q), e)| EdgeInfo {
            name: ElementName::new(e),
            curve: Curve::Line { from: *p, to: *q },
            faces: vec![name.clone()],
            origin: Origin::Other,
            ends: [*p, *q],
        })
        .collect();
    let shape = Shape {
        faces: vec![face.clone()],
        edges,
        vertices: Vec::new(),
        tool: Vec::new(),
        geometry_only: false,
    };
    face_frame(&face, &shape, from).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::NodeFact;
    use crate::footprint::Footprint;
    use crate::plate::plate;
    use board_core::api::Ops;

    fn near(a: Vec3, b: Vec3) -> bool {
        crate::topology::near3(a, b)
    }

    fn end(b: &Board) -> Cursor {
        b.cursors().last().unwrap()
    }

    /// The plate's top and front, stated from its prism: the frame the
    /// kernel's face gives (u along the longest edge, v = n × u, from the
    /// lower-left corner) and the face's size in it; the hole strictly
    /// inside moves no edge of the top.
    #[test]
    fn the_plates_faces_are_framed_from_its_prism() {
        let b = plate().unwrap();
        let pad = b.find("pad").unwrap();
        let (top, size) = b
            .sketch_frame(pad, Word::TopOf, FrameOrigin::LowerLeft, end(&b))
            .unwrap();
        assert!(near(top.origin(), [0.0, 0.0, 10.0]) && near(top.u(), [1.0, 0.0, 0.0]));
        assert!(near(top.v(), [0.0, 1.0, 0.0]) && near(top.n(), [0.0, 0.0, 1.0]));
        assert_eq!(size, [40.0, 20.0]);
        let (front, size) = b
            .sketch_frame(pad, Word::FrontOf, FrameOrigin::LowerLeft, end(&b))
            .unwrap();
        assert!(near(front.origin(), [0.0, 0.0, 0.0]) && near(front.v(), [0.0, 0.0, 1.0]));
        assert_eq!(size, [40.0, 10.0]);
        let (bottom, _) = b
            .sketch_frame(pad, Word::BottomOf, FrameOrigin::LowerLeft, end(&b))
            .unwrap();
        assert!(near(bottom.n(), [0.0, 0.0, -1.0]) && bottom.origin()[2].abs() < 1e-9);
    }

    /// gen-33's top, 87 by 179: framed along its longer edge, as the kernel
    /// frames it, so its lower-left corner is at (87, 0, 70) and a sketch's
    /// x runs along y.
    #[test]
    fn a_portrait_top_is_framed_along_its_longer_edge() {
        let mut b = plate().unwrap();
        let pad = b.find("pad").unwrap();
        b.record_fact(
            pad,
            NodeFact::Footprint(Footprint {
                axis: 2,
                span: (0.0, 70.0),
                outlines: vec![Region::Rect {
                    corner: (0.0, 0.0),
                    w: 87.0,
                    h: 179.0,
                }],
            }),
        )
        .unwrap();
        let hole = b.find("hole").unwrap();
        b.record_fact(
            hole,
            NodeFact::Footprint(Footprint {
                axis: 2,
                span: (f64::NEG_INFINITY, f64::INFINITY),
                outlines: vec![Region::Circle {
                    centre: (40.0, 90.0),
                    d: 10.0,
                }],
            }),
        )
        .unwrap();
        let (top, size) = b
            .sketch_frame(pad, Word::TopOf, FrameOrigin::LowerLeft, end(&b))
            .unwrap();
        assert!(near(top.origin(), [87.0, 0.0, 70.0]), "{top:?}");
        assert!(near(top.u(), [0.0, 1.0, 0.0]) && near(top.v(), [-1.0, 0.0, 0.0]));
        assert_eq!(size, [179.0, 87.0]);
    }

    /// Ruling 2: after a dress-up the board does not state the frame (a
    /// fillet of the corners leaves the top no lower-left corner): the face
    /// sketch is the kernel's to frame. Nor where a cut reaches past the
    /// outline, or for a face the pad does not have.
    #[test]
    fn a_face_the_board_cannot_frame_is_none() {
        let mut b = plate().unwrap();
        let pad = b.find("pad").unwrap();
        let hole = b.find("hole").unwrap();
        let mut notched = b.clone();
        notched
            .record_fact(
                hole,
                NodeFact::Footprint(Footprint {
                    axis: 2,
                    span: (f64::NEG_INFINITY, f64::INFINITY),
                    outlines: vec![Region::Circle {
                        centre: (2.0, 10.0),
                        d: 10.0,
                    }],
                }),
            )
            .unwrap();
        assert_eq!(
            notched.sketch_frame(pad, Word::TopOf, FrameOrigin::LowerLeft, end(&notched)),
            None
        );
        let fillet = b.add_feature("corners", FeatureKind::Fillet);
        b.link(crate::kinds::EdgeKind::BaseOf, hole, fillet)
            .unwrap();
        assert_eq!(
            b.sketch_frame(pad, Word::TopOf, FrameOrigin::LowerLeft, end(&b)),
            None
        );
        assert_eq!(
            b.sketch_frame(pad, Word::WallsOf, FrameOrigin::LowerLeft, end(&b)),
            None
        );
    }
}
