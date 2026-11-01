//! What a dress-up's edges are, and whether a hole into an import's face
//! stays in its material, judged on the kernel's shape of the solid before
//! them (T5.0: register v0.2's REG-A1–A5 under the REG-A1 conditions, the
//! edges or profile strictly inside the face and apart from every earlier
//! dress-up and cut; cad-core-007 ruling 1). The checker reads the oracle's
//! shape and records what it finds on the board, which predicts by it.

use cad_board::api::{
    board::Dressed,
    shape::{Curve, EdgeInfo, ElementName, FaceInfo, Shape, Surface, Vec3},
};

const TOL: f64 = 1e-6;

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

fn near3(a: Vec3, b: Vec3) -> bool {
    norm(sub(a, b)) <= TOL
}

/// Whether `p` lies on the circle of `centre`, `axis` (a unit vector) and `radius`.
fn on_circle(p: Vec3, centre: Vec3, axis: Vec3, radius: f64) -> bool {
    let d = sub(p, centre);
    let along = dot(d, axis);
    let across = sub(d, [along * axis[0], along * axis[1], along * axis[2]]);
    along.abs() <= TOL && (norm(across) - radius).abs() <= TOL
}

/// Where an edge ends: a line's two ends, a circle's vertices in the shape
/// (one where its seam meets a full circle, two for an arc).
fn ends(e: &EdgeInfo, shape: &Shape) -> Vec<Vec3> {
    match e.curve {
        Curve::Line { from, to } => vec![from, to],
        Curve::Circle {
            centre,
            axis,
            radius,
        } => shape
            .vertices
            .iter()
            .map(|v| v.point)
            .filter(|p| on_circle(*p, centre, axis, radius))
            .collect(),
        Curve::Other => Vec::new(),
    }
}

/// A full circle: one vertex on it, where the seam meets it.
fn full_circle(e: &EdgeInfo, shape: &Shape) -> bool {
    matches!(e.curve, Curve::Circle { .. }) && ends(e, shape).len() == 1
}

fn face<'s>(shape: &'s Shape, name: &ElementName) -> Option<&'s FaceInfo> {
    shape.faces.iter().find(|f| f.name == *name)
}

/// The faces an edge touches: its own two, and every face of an edge of the
/// shape that ends where it does.
fn touching<'s>(e: &'s EdgeInfo, shape: &'s Shape) -> Vec<&'s ElementName> {
    let mine = ends(e, shape);
    let mut out: Vec<&ElementName> = e.faces.iter().collect();
    for g in &shape.edges {
        if ends(g, shape)
            .iter()
            .any(|p| mine.iter().any(|q| near3(*p, *q)))
        {
            out.extend(g.faces.iter());
        }
    }
    out.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    out.dedup();
    out
}

/// The least and greatest corners of the box an edge fills, grown by `by`.
fn edge_box(e: &EdgeInfo, by: f64) -> Option<[Vec3; 2]> {
    let (a, b) = match e.curve {
        Curve::Line { from, to } => (from, to),
        Curve::Circle { centre, radius, .. } => {
            (centre.map(|c| c - radius), centre.map(|c| c + radius))
        }
        Curve::Other => return None,
    };
    Some([
        [
            a[0].min(b[0]) - by,
            a[1].min(b[1]) - by,
            a[2].min(b[2]) - by,
        ],
        [
            a[0].max(b[0]) + by,
            a[1].max(b[1]) + by,
            a[2].max(b[2]) + by,
        ],
    ])
}

fn union(a: [Vec3; 2], b: [Vec3; 2]) -> [Vec3; 2] {
    [
        [
            a[0][0].min(b[0][0]),
            a[0][1].min(b[0][1]),
            a[0][2].min(b[0][2]),
        ],
        [
            a[1][0].max(b[1][0]),
            a[1][1].max(b[1][1]),
            a[1][2].max(b[1][2]),
        ],
    ]
}

/// Whether two boxes lie strictly apart along some axis: touching is not apart.
fn apart(a: [Vec3; 2], b: [Vec3; 2]) -> bool {
    let ([alo, ahi], [blo, bhi]) = (a, b);
    alo.iter()
        .zip(ahi)
        .zip(blo.iter().zip(bhi))
        .any(|((al, ah), (bl, bh))| ah < bl - TOL || bh < al - TOL)
}

/// What a fillet's or chamfer's `edges` are, on the kernel's `shape` of the
/// solid before it, `by` its radius or size where given. An edge touching
/// a face a cut or a dress-up made (a hole's own wall aside, for its rim)
/// is [`Dressed::OnEarlier`]; then isolated lines, closed loops round one
/// planar face each, or a hole's rim; anything else [`Dressed::Other`].
pub(crate) fn dress(edges: &[EdgeInfo], shape: &Shape, by: Option<f64>) -> Dressed {
    if edges.is_empty() || edges.iter().any(|e| matches!(e.curve, Curve::Other)) {
        return Dressed::Other;
    }
    // a rim: one full circle between a plane square to it and a hole's wall
    let rim = match edges {
        [e] if full_circle(e, shape) => rim(e, shape),
        _ => None,
    };
    for e in edges {
        for name in touching(e, shape) {
            let Some(f) = face(shape, name) else {
                return Dressed::Other;
            };
            if f.carved && rim.as_ref().is_none_or(|(wall, _)| wall.name != f.name) {
                return on_bevels(edges, shape).unwrap_or(Dressed::OnEarlier);
            }
        }
    }
    if let (Some((wall, plane)), [e], Some(by)) = (rim, edges, by) {
        return if rim_clear(e, wall, plane, shape, by) {
            Dressed::Rim
        } else {
            Dressed::Other
        };
    }
    let lines: Vec<(Vec3, Vec3)> = edges
        .iter()
        .filter_map(|e| match e.curve {
            Curve::Line { from, to } => Some((from, to)),
            Curve::Circle { .. } | Curve::Other => None,
        })
        .collect();
    if lines.len() != edges.len() {
        return Dressed::Other;
    }
    let meet = |a: &(Vec3, Vec3), b: &(Vec3, Vec3)| {
        near3(a.0, b.0) || near3(a.0, b.1) || near3(a.1, b.0) || near3(a.1, b.1)
    };
    let isolated = lines
        .iter()
        .enumerate()
        .all(|(i, a)| lines.iter().skip(i.saturating_add(1)).all(|b| !meet(a, b)));
    if isolated {
        return Dressed::Isolated;
    }
    by.and_then(|by| loops(edges, shape, by))
        .unwrap_or(Dressed::Other)
}

/// The narrowest wall a fillet's `edges` go round both ends of, on the
/// kernel's `shape` (REG-B1 as ruled on cad-core-009, ruling 2: however the
/// edges are named): a face two of the edges bound on opposite sides, two
/// parallel lines on a plane or two coaxial circles on a cylinder, with
/// how far apart they are across it, the wall's thickness `t`.
pub(crate) fn wall_between<'s>(
    edges: &[EdgeInfo],
    shape: &'s Shape,
) -> Option<(&'s FaceInfo, f64)> {
    let mut best: Option<(&FaceInfo, f64)> = None;
    for (i, a) in edges.iter().enumerate() {
        for b in edges.iter().skip(i.saturating_add(1)) {
            for name in a.faces.iter().filter(|n| b.faces.contains(n)) {
                let Some(f) = face(shape, name) else {
                    continue;
                };
                let t = match (a.curve, b.curve, f.surface) {
                    (
                        Curve::Line { from, to },
                        Curve::Line { from: p, to: q },
                        Surface::Plane { .. },
                    ) => {
                        let d = sub(to, from);
                        let e = sub(q, p);
                        let (ld, le) = (norm(d), norm(e));
                        if ld <= TOL
                            || le <= TOL
                            || (dot(d, e).abs() - ld * le).abs() > TOL * ld * le
                        {
                            continue;
                        }
                        // the distance from the second line to the first
                        let w = sub(p, from);
                        let along = dot(w, d) / (ld * ld);
                        norm(sub(w, [along * d[0], along * d[1], along * d[2]]))
                    }
                    (
                        Curve::Circle {
                            centre: c, axis: x, ..
                        },
                        Curve::Circle {
                            centre: k, axis: y, ..
                        },
                        Surface::Cylinder { axis: w, .. },
                    ) => {
                        let gap = sub(k, c);
                        let along = dot(gap, w);
                        let off = sub(gap, [along * w[0], along * w[1], along * w[2]]);
                        if (dot(x, w).abs() - 1.0).abs() > TOL
                            || (dot(y, w).abs() - 1.0).abs() > TOL
                            || norm(off) > TOL
                        {
                            continue;
                        }
                        along.abs()
                    }
                    (Curve::Line { .. } | Curve::Circle { .. } | Curve::Other, _, _) => continue,
                };
                if t > TOL && best.is_none_or(|(_, least)| t < least) {
                    best = Some((f, t));
                }
            }
        }
    }
    best
}

/// Straight edges, no two meeting, each between two planes no cut or
/// dress-up made, ending at one end on exactly two carved planes (a
/// chamfer's two bevels at a corner) and at the other on planes no cut or
/// dress-up made (T5.1, REG-A2): `OnBevels`, or `None`.
fn on_bevels(edges: &[EdgeInfo], shape: &Shape) -> Option<Dressed> {
    let plane =
        |n: &ElementName| face(shape, n).filter(|f| matches!(f.surface, Surface::Plane { .. }));
    let mut seen: Vec<(Vec3, Vec3)> = Vec::new();
    for e in edges {
        let Curve::Line { from, to } = e.curve else {
            return None;
        };
        let meets = |p: Vec3| seen.iter().any(|(a, b)| near3(*a, p) || near3(*b, p));
        if meets(from) || meets(to) {
            return None;
        }
        seen.push((from, to));
        let own: Vec<&FaceInfo> = e.faces.iter().map(plane).collect::<Option<_>>()?;
        if own.len() != 2 || own.iter().any(|f| f.carved) {
            return None;
        }
        // the faces met at each end, past the edge's own two
        let at = |p: Vec3| -> Option<Vec<&FaceInfo>> {
            let mut met: Vec<&ElementName> = shape
                .edges
                .iter()
                .filter(|g| ends(g, shape).iter().any(|q| near3(*q, p)))
                .flat_map(|g| g.faces.iter())
                .filter(|n| !e.faces.contains(n))
                .collect();
            met.sort_by(|a, b| a.as_str().cmp(b.as_str()));
            met.dedup();
            met.into_iter().map(plane).collect()
        };
        let (a, b) = (at(from)?, at(to)?);
        let bevels = |m: &[&FaceInfo]| m.len() == 2 && m.iter().all(|f| f.carved);
        let plain = |m: &[&FaceInfo]| !m.is_empty() && m.iter().all(|f| !f.carved);
        if !((bevels(&a) && plain(&b)) || (plain(&a) && bevels(&b))) {
            return None;
        }
    }
    Some(Dressed::OnBevels {
        edges: u32::try_from(edges.len()).ok()?,
    })
}

/// The hole's wall a full circle bounds (a cylinder about the circle's
/// axis, of its radius, the material outside it) and the plane square to
/// the axis it lies on.
fn rim<'s>(e: &EdgeInfo, shape: &'s Shape) -> Option<(&'s FaceInfo, &'s FaceInfo)> {
    let Curve::Circle {
        centre,
        axis,
        radius,
    } = e.curve
    else {
        return None;
    };
    let [a, b] = e.faces.as_slice() else {
        return None;
    };
    let (a, b) = (face(shape, a)?, face(shape, b)?);
    let is_wall = |f: &FaceInfo| match f.surface {
        Surface::Cylinder {
            axis: w,
            radius: r,
            point,
        } => {
            let d = sub(centre, point);
            let off = sub(d, [dot(d, w) * w[0], dot(d, w) * w[1], dot(d, w) * w[2]]);
            f.inward
                && (dot(w, axis).abs() - 1.0).abs() <= TOL
                && (r - radius).abs() <= TOL
                && norm(off) <= TOL
        }
        Surface::Plane { .. } | Surface::Cone { .. } | Surface::Other => false,
    };
    let is_plane = |f: &FaceInfo| match f.surface {
        Surface::Plane { normal, .. } => (dot(normal, axis).abs() - 1.0).abs() <= TOL,
        Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => false,
    };
    if is_wall(a) && is_plane(b) {
        Some((a, b))
    } else if is_wall(b) && is_plane(a) {
        Some((b, a))
    } else {
        None
    }
}

/// A rim chamfered `by` stays inside its face and its hole: every other
/// edge of the plane apart from the bevel's reach, and the wall longer than
/// the bevel along it.
fn rim_clear(e: &EdgeInfo, wall: &FaceInfo, plane: &FaceInfo, shape: &Shape, by: f64) -> bool {
    let (Some(reach), Some([lo, hi]), Curve::Circle { axis, .. }) =
        (edge_box(e, by), wall.bounds, e.curve)
    else {
        return false;
    };
    let long = dot(sub(hi, lo), axis).abs();
    long > by + TOL
        && shape
            .edges
            .iter()
            .filter(|g| g.name != e.name && g.faces.contains(&plane.name))
            .all(|g| edge_box(g, 0.0).is_some_and(|b| apart(b, reach)))
}

/// Closed loops of lines, each round one planar face, every edge convex
/// between two planes, the loops' reaches apart: `Loops`, or `None`.
fn loops(edges: &[EdgeInfo], shape: &Shape, by: f64) -> Option<Dressed> {
    // every end shared by exactly two of the edges
    let end_points: Vec<(Vec3, Vec3)> = edges
        .iter()
        .map(|e| match e.curve {
            Curve::Line { from, to } => Some((from, to)),
            Curve::Circle { .. } | Curve::Other => None,
        })
        .collect::<Option<_>>()?;
    let at = |p: Vec3| {
        end_points
            .iter()
            .filter(|(a, b)| near3(*a, p) || near3(*b, p))
            .count()
    };
    if !end_points.iter().all(|(a, b)| at(*a) == 2 && at(*b) == 2) {
        return None;
    }
    // walk each loop from an edge not yet taken
    let mut taken = vec![false; edges.len()];
    let mut reaches: Vec<[Vec3; 2]> = Vec::new();
    while let Some(start) = taken.iter().position(|t| !t) {
        let mut members = vec![start];
        *taken.get_mut(start)? = true;
        let (first, mut at_end) = *end_points.get(start)?;
        while !near3(at_end, first) {
            let next = (0..edges.len()).find(|i| {
                !taken.get(*i).copied().unwrap_or(true)
                    && end_points
                        .get(*i)
                        .is_some_and(|(a, b)| near3(*a, at_end) || near3(*b, at_end))
            })?;
            *taken.get_mut(next)? = true;
            let (a, b) = *end_points.get(next)?;
            at_end = if near3(a, at_end) { b } else { a };
            members.push(next);
        }
        let ring: Vec<&EdgeInfo> = members.iter().filter_map(|i| edges.get(*i)).collect();
        // the one face every edge of the loop bounds: a plane
        let common = ring
            .first()?
            .faces
            .iter()
            .find(|n| ring.iter().all(|e| e.faces.contains(n)))?;
        let round = face(shape, common)?;
        let Surface::Plane { normal: nf, .. } = round.surface else {
            return None;
        };
        for e in &ring {
            let other = e.faces.iter().find(|n| *n != common)?;
            let side = face(shape, other)?;
            let Surface::Plane { normal: ns, .. } = side.surface else {
                return None;
            };
            let (a, b) = match e.curve {
                Curve::Line { from, to } => (from, to),
                Curve::Circle { .. } | Curve::Other => return None,
            };
            let mid = [
                (a[0] + b[0]) / 2.0,
                (a[1] + b[1]) / 2.0,
                (a[2] + b[2]) / 2.0,
            ];
            // convex: each face lies behind the other's plane
            if dot(nf, sub(side.boundary, mid)) >= -TOL || dot(ns, sub(round.boundary, mid)) >= -TOL
            {
                return None;
            }
        }
        let reach = ring
            .iter()
            .map(|e| edge_box(e, by))
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .reduce(union)?;
        reaches.push(reach);
    }
    let apart_all = reaches.iter().enumerate().all(|(i, a)| {
        reaches
            .iter()
            .skip(i.saturating_add(1))
            .all(|b| apart(*a, *b))
    });
    apart_all.then_some(Dressed::Loops {
        loops: u32::try_from(reaches.len()).ok()?,
        edges: u32::try_from(edges.len()).ok()?,
    })
}

/// Whether blind holes of `circles` (each a centre on `entry` and a radius),
/// `depth` deep behind the planar face `entry` of `shape`, stay in its
/// material (REG-A5): each circle strictly inside the face, and no other
/// face of the shape meeting the cylinder each would take away, so that
/// cylinder is all material and the cut is the blind cut of the catalogue.
pub(crate) fn blind_into(
    entry: &FaceInfo,
    shape: &Shape,
    circles: &[(Vec3, f64)],
    depth: f64,
) -> bool {
    let Surface::Plane { normal: n, .. } = entry.surface else {
        return false;
    };
    !circles.is_empty()
        && depth > TOL
        && circles.iter().all(|(c, r)| {
            inside_face(entry, shape, *c, *r)
                && shape
                    .faces
                    .iter()
                    .filter(|g| g.name != entry.name)
                    .all(|g| clear_of(g, *c, *r, n, depth))
        })
}

/// How deep a through hole of the circle of centre `c` and radius `r` on
/// the planar face `entry` of `shape` goes before it leaves the solid (T5.1,
/// register v0.3 REG-A1 as ruled on cad-core-008): the circle strictly
/// inside the face; the nearest plane behind it facing the other way that
/// holds the circle strictly inside it, the one face it leaves by; and no
/// other face meeting the cylinder from the entry on, past the exit too,
/// as a cut through all would go. `None` otherwise.
pub(crate) fn through_from(entry: &FaceInfo, shape: &Shape, c: Vec3, r: f64) -> Option<f64> {
    let Surface::Plane { normal: n, offset } = entry.surface else {
        return None;
    };
    if (dot(n, c) - offset).abs() > TOL || !inside_face(entry, shape, c, r) {
        return None;
    }
    let (exit, depth) = shape
        .faces
        .iter()
        .filter(|g| g.name != entry.name)
        .filter_map(|g| match g.surface {
            Surface::Plane {
                normal: m,
                offset: o,
            } if (dot(m, n) + 1.0).abs() <= TOL => {
                let d = o - dot(m, c);
                let there = [c[0] - d * n[0], c[1] - d * n[1], c[2] - d * n[2]];
                (d > TOL && inside_face(g, shape, there, r)).then_some((g, d))
            }
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Other => None,
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    // through all: nothing past the exit either
    let all = depth + BEYOND;
    shape
        .faces
        .iter()
        .filter(|g| g.name != entry.name && g.name != exit.name)
        .all(|g| clear_of(g, c, r, n, all))
        .then_some(depth)
}

/// How far past its exit a cut through all is held clear of the shape: more
/// than any part the board draws.
const BEYOND: f64 = 1.0e5;

/// Whether a boss of the circle of centre `c` and radius `r` on the planar
/// face `entry` of `shape`, standing `length` out of it, adds to the solid
/// as the catalogue's boss (T5.1, REG-A3 as ruled): the circle strictly
/// inside the face, and no other face meeting the cylinder it stands in.
pub(crate) fn stands_on(entry: &FaceInfo, shape: &Shape, c: Vec3, r: f64, length: f64) -> bool {
    let Surface::Plane { normal: n, offset } = entry.surface else {
        return false;
    };
    let out = [-n[0], -n[1], -n[2]];
    length > TOL
        && (dot(n, c) - offset).abs() <= TOL
        && inside_face(entry, shape, c, r)
        && shape
            .faces
            .iter()
            .filter(|g| g.name != entry.name)
            .all(|g| clear_of(g, c, r, out, length))
}

/// Whether a circle of centre `c` and radius `r` on the plane of `entry`
/// lies strictly inside it: clear of every edge bounding it, and inside
/// its boundary by parity (a ray from the centre crosses the boundary an
/// odd number of times; a full circle round the centre once). An arc on
/// the boundary (a corner a fillet rounded, T5.1) is cleared by its whole
/// circle, and the ray is one that misses every arc's disc, so an arc
/// crosses it nowhere; where no such ray is found it is not judged. A
/// curve on its boundary is not judged.
fn inside_face(entry: &FaceInfo, shape: &Shape, c: Vec3, r: f64) -> bool {
    let Surface::Plane { normal: n, .. } = entry.surface else {
        return false;
    };
    let boundary: Vec<&EdgeInfo> = shape
        .edges
        .iter()
        .filter(|e| e.faces.contains(&entry.name))
        .collect();
    if boundary.is_empty() {
        return false;
    }
    // two axes in the face's plane
    let seed = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let along = dot(seed, n);
    let u = sub(seed, [along * n[0], along * n[1], along * n[2]]);
    let u = u.map(|v| v / norm(u));
    let w = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    let arcs: Vec<(Vec3, f64)> = boundary
        .iter()
        .filter_map(|e| match e.curve {
            Curve::Circle { centre, radius, .. } if !full_circle(e, shape) => {
                Some((centre, radius))
            }
            Curve::Circle { .. } | Curve::Line { .. } | Curve::Other => None,
        })
        .collect();
    // a ray in the face's plane, from the centre, missing every arc's disc
    let misses = |ray: Vec3| {
        arcs.iter().all(|(centre, radius)| {
            let d = sub(*centre, c);
            let t = dot(d, ray);
            let off = norm(sub(d, [t * ray[0], t * ray[1], t * ray[2]]));
            t < -radius - TOL || off > radius + TOL
        })
    };
    let Some(ray) = (0..RAYS)
        .map(|k| {
            let a = std::f64::consts::TAU * f64::from(k) / f64::from(RAYS);
            let (s, co) = a.sin_cos();
            [
                co * u[0] + s * w[0],
                co * u[1] + s * w[1],
                co * u[2] + s * w[2],
            ]
        })
        .find(|ray| misses(*ray))
    else {
        return false;
    };
    let mut crossings = 0usize;
    for e in boundary {
        match e.curve {
            Curve::Line { from, to } => {
                if segment_distance(c, from, to) <= r + TOL {
                    return false;
                }
                if ray_crosses(c, ray, n, from, to) {
                    crossings = crossings.saturating_add(1);
                }
            }
            Curve::Circle { centre, radius, .. } => {
                let d = norm(sub(c, centre));
                if (d - radius).abs() <= r + TOL {
                    return false;
                }
                if full_circle(e, shape) && d < radius {
                    crossings = crossings.saturating_add(1);
                }
            }
            Curve::Other => return false,
        }
    }
    crossings % 2 == 1
}

/// How many directions a ray from a circle's centre is tried in.
const RAYS: u32 = 16;

fn segment_distance(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let ab = sub(b, a);
    let len2 = dot(ab, ab);
    if len2 <= TOL * TOL {
        return norm(sub(p, a));
    }
    let t = (dot(sub(p, a), ab) / len2).clamp(0.0, 1.0);
    norm(sub(
        p,
        [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]],
    ))
}

/// Whether the ray from `c` along `ray`, in the plane of normal `n`, crosses
/// the segment from `a` to `b` (an end exactly on the ray counted on one side).
fn ray_crosses(c: Vec3, ray: Vec3, n: Vec3, a: Vec3, b: Vec3) -> bool {
    // the plane's own axes: along the ray, and across it
    let across = [
        n[1] * ray[2] - n[2] * ray[1],
        n[2] * ray[0] - n[0] * ray[2],
        n[0] * ray[1] - n[1] * ray[0],
    ];
    let (ua, va) = (dot(sub(a, c), ray), dot(sub(a, c), across));
    let (ub, vb) = (dot(sub(b, c), ray), dot(sub(b, c), across));
    if (va >= 0.0) == (vb >= 0.0) {
        return false;
    }
    let u = ua + (ub - ua) * (0.0 - va) / (vb - va);
    u > 0.0
}

/// Whether face `g` stays clear of the cylinder a blind hole takes away: of
/// centre `c` on the entry face, radius `r`, `depth` deep along `-n`.
fn clear_of(g: &FaceInfo, c: Vec3, r: f64, n: Vec3, depth: f64) -> bool {
    let bottom = [
        c[0] - depth * n[0],
        c[1] - depth * n[1],
        c[2] - depth * n[2],
    ];
    // the tool's box: its two discs, each grown by r every way across n
    let grow = |p: Vec3| -> [Vec3; 2] {
        let k = |i: usize| {
            r * (1.0 - n.get(i).copied().unwrap_or(0.0).powi(2))
                .max(0.0)
                .sqrt()
        };
        [
            [p[0] - k(0), p[1] - k(1), p[2] - k(2)],
            [p[0] + k(0), p[1] + k(1), p[2] + k(2)],
        ]
    };
    let tool = union(grow(c), grow(bottom));
    let boxed = || g.bounds.is_some_and(|b| apart(b, tool));
    match g.surface {
        Surface::Plane { normal: m, offset } => {
            // the plane's signed distance over the tool: along n it runs
            // from the entry to the floor, across it ± r
            let mn = dot(m, n);
            let across = r * (1.0 - mn * mn).max(0.0).sqrt();
            let at_entry = dot(m, c) - offset;
            let at_floor = at_entry - depth * mn;
            let lo = at_entry.min(at_floor) - across;
            let hi = at_entry.max(at_floor) + across;
            lo > TOL || hi < -TOL || boxed()
        }
        Surface::Cylinder {
            axis,
            radius,
            point,
        } if (dot(axis, n).abs() - 1.0).abs() <= TOL => {
            let d = sub(c, point);
            let along = dot(d, axis);
            let rho = norm(sub(d, [along * axis[0], along * axis[1], along * axis[2]]));
            radius < rho - r - TOL || radius > rho + r + TOL || boxed()
        }
        Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => boxed(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_board::api::shape::{Origin, VertexInfo};

    fn n(s: &str) -> ElementName {
        ElementName::new(s)
    }

    fn plane(name: &str, normal: Vec3, boundary: Vec3, carved: bool) -> FaceInfo {
        FaceInfo {
            name: n(name),
            surface: Surface::Plane {
                normal,
                offset: dot(normal, boundary),
            },
            centre: boundary,
            boundary,
            area: 1.0,
            origin: Origin::Other,
            inward: false,
            bounds: None,
            source: None,
            from: None,
            carved,
        }
    }

    fn line(name: &str, from: Vec3, to: Vec3, faces: [&str; 2]) -> EdgeInfo {
        EdgeInfo {
            name: n(name),
            curve: Curve::Line { from, to },
            faces: faces.iter().map(|f| n(f)).collect(),
            origin: Origin::Other,
            ends: [from, to],
        }
    }

    /// A box 0..w by 0..d by 0..h: faces bottom, top, front, right, back, left.
    fn block(w: f64, d: f64, h: f64) -> Shape {
        let faces = vec![
            plane("Bottom", [0.0, 0.0, -1.0], [w / 2.0, d / 2.0, 0.0], false),
            plane("Top", [0.0, 0.0, 1.0], [w / 2.0, d / 2.0, h], false),
            plane("Front", [0.0, -1.0, 0.0], [w / 2.0, 0.0, h / 2.0], false),
            plane("Right", [1.0, 0.0, 0.0], [w, d / 2.0, h / 2.0], false),
            plane("Back", [0.0, 1.0, 0.0], [w / 2.0, d, h / 2.0], false),
            plane("Left", [-1.0, 0.0, 0.0], [0.0, d / 2.0, h / 2.0], false),
        ];
        let c = |x: f64, y: f64, z: f64| [x, y, z];
        let mut edges = Vec::new();
        for (z, f) in [(0.0, "Bottom"), (h, "Top")] {
            edges.push(line(
                &format!("{f}1"),
                c(0.0, 0.0, z),
                c(w, 0.0, z),
                [f, "Front"],
            ));
            edges.push(line(
                &format!("{f}2"),
                c(w, 0.0, z),
                c(w, d, z),
                [f, "Right"],
            ));
            edges.push(line(
                &format!("{f}3"),
                c(w, d, z),
                c(0.0, d, z),
                [f, "Back"],
            ));
            edges.push(line(
                &format!("{f}4"),
                c(0.0, d, z),
                c(0.0, 0.0, z),
                [f, "Left"],
            ));
        }
        edges.push(line(
            "V1",
            c(0.0, 0.0, 0.0),
            c(0.0, 0.0, h),
            ["Front", "Left"],
        ));
        edges.push(line("V2", c(w, 0.0, 0.0), c(w, 0.0, h), ["Front", "Right"]));
        edges.push(line("V3", c(w, d, 0.0), c(w, d, h), ["Back", "Right"]));
        edges.push(line("V4", c(0.0, d, 0.0), c(0.0, d, h), ["Back", "Left"]));
        let vertices = [0.0, h]
            .iter()
            .flat_map(|z| [c(0.0, 0.0, *z), c(w, 0.0, *z), c(w, d, *z), c(0.0, d, *z)])
            .enumerate()
            .map(|(i, p)| VertexInfo {
                name: n(&format!("Vertex{i}")),
                point: p,
            })
            .collect();
        Shape {
            faces,
            edges,
            vertices,
            tool: Vec::new(),
            geometry_only: false,
        }
    }

    fn picked(s: &Shape, names: &[&str]) -> Vec<EdgeInfo> {
        s.edges
            .iter()
            .filter(|e| names.contains(&e.name.as_str()))
            .cloned()
            .collect()
    }

    /// REG-A1: the top's four edges are one loop round one plane, convex.
    #[test]
    fn a_tops_edges_are_one_loop() {
        let s = block(160.0, 100.0, 8.0);
        let top = picked(&s, &["Top1", "Top2", "Top3", "Top4"]);
        assert_eq!(
            dress(&top, &s, Some(2.0)),
            Dressed::Loops { loops: 1, edges: 4 }
        );
    }

    /// REG-A3: both ends' edges are two loops, apart while 2r < t; at
    /// r ≥ t/2 the roundings meet across the side and it is no class.
    #[test]
    fn both_ends_are_two_loops_while_the_roundings_stay_apart() {
        let s = block(160.0, 100.0, 8.0);
        let ends = picked(
            &s,
            &[
                "Top1", "Top2", "Top3", "Top4", "Bottom1", "Bottom2", "Bottom3", "Bottom4",
            ],
        );
        assert_eq!(
            dress(&ends, &s, Some(3.0)),
            Dressed::Loops { loops: 2, edges: 8 }
        );
        assert_eq!(dress(&ends, &s, Some(4.0)), Dressed::Other);
        assert_eq!(dress(&ends, &s, Some(5.0)), Dressed::Other);
        assert_eq!(dress(&ends, &s, None), Dressed::Other);
    }

    /// The four vertical edges never meet: isolated.
    #[test]
    fn the_vertical_edges_are_isolated() {
        let s = block(160.0, 100.0, 8.0);
        let v = picked(&s, &["V1", "V2", "V3", "V4"]);
        assert_eq!(dress(&v, &s, Some(3.0)), Dressed::Isolated);
    }

    /// Ruling 1: an edge ending on a face a cut or a dress-up made is the
    /// kernel's to say, whatever else it is (gen-4: the verticals after a
    /// chamfer of the top).
    #[test]
    fn an_edge_ending_on_a_carved_face_is_on_earlier() {
        let mut s = block(160.0, 100.0, 8.0);
        for f in &mut s.faces {
            if f.name.as_str() == "Top" {
                f.carved = true;
            }
        }
        let v = picked(&s, &["V1", "V2", "V3", "V4"]);
        assert_eq!(dress(&v, &s, Some(3.0)), Dressed::OnEarlier);
    }

    /// Two edges meeting at a corner, not a loop: no class.
    #[test]
    fn two_edges_at_a_corner_are_no_class() {
        let s = block(160.0, 100.0, 8.0);
        let two = picked(&s, &["Top1", "Top2"]);
        assert_eq!(dress(&two, &s, Some(2.0)), Dressed::Other);
    }

    /// REG-A5: a blind hole in a slab's top stays in its material while it
    /// is short of the bottom and clear of the sides.
    #[test]
    fn a_blind_hole_stays_in_the_slab_while_it_is_short_and_clear() {
        let mut s = block(60.0, 40.0, 10.0);
        let corner = |f: &mut FaceInfo, lo: Vec3, hi: Vec3| f.bounds = Some([lo, hi]);
        for f in &mut s.faces {
            match f.name.as_str() {
                "Bottom" => corner(f, [0.0, 0.0, 0.0], [60.0, 40.0, 0.0]),
                "Top" => corner(f, [0.0, 0.0, 10.0], [60.0, 40.0, 10.0]),
                "Front" => corner(f, [0.0, 0.0, 0.0], [60.0, 0.0, 10.0]),
                "Right" => corner(f, [60.0, 0.0, 0.0], [60.0, 40.0, 10.0]),
                "Back" => corner(f, [0.0, 40.0, 0.0], [60.0, 40.0, 10.0]),
                _ => corner(f, [0.0, 0.0, 0.0], [0.0, 40.0, 10.0]),
            }
        }
        let top = s
            .faces
            .iter()
            .find(|f| f.name.as_str() == "Top")
            .unwrap()
            .clone();
        let at = |x: f64, y: f64| [x, y, 10.0];
        assert!(blind_into(&top, &s, &[(at(30.0, 20.0), 3.0)], 4.0));
        // through the bottom
        assert!(!blind_into(&top, &s, &[(at(30.0, 20.0), 3.0)], 10.0));
        // past the front
        assert!(!blind_into(&top, &s, &[(at(30.0, 2.0), 3.0)], 4.0));
        // off the face
        assert!(!blind_into(&top, &s, &[(at(70.0, 20.0), 3.0)], 4.0));
    }
}
