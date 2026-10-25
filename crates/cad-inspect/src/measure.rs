//! The volume, by the divergence theorem, V = ⅓ Σ ∫_F x·n dA, and the
//! bounding box of the edges: both in closed form, never approximated.
//!
//! A plane's integral is its offset times its area, ½ ∮ (x × dx)·n round
//! its loops, exact along lines, circles and ellipses. A curved face's is
//! taken in its surface's own parameters (ISO 10303-42: `u` round the axis,
//! `v` along it or across the tube), where x·(∂x/∂u × ∂x/∂v) = f(u, v), by
//! Green's theorem as ∮ L du with L = −∫ f dv: a curve along which `u` does
//! not move (a line of a cylinder or a cone, a meridian of a sphere or a
//! torus, a seam) adds nothing, and one round the axis (a circle square to
//! it, an ellipse a plane cuts from a cylinder) adds a sum of sines and
//! cosines of its ends. `v` is counted from where its degenerate edge would
//! add nothing (a cone's apex, the pole a sphere's face reaches); a torus's
//! `v` is lifted continuously round each loop. Any other curve or surface
//! leaves the volume unmeasured, saying which face and why.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::brep::{
    Bound, Curve, Face, Frame, Model, Surface, Vec3, add, cross, dot, norm, scale, sub,
};

/// How far a point may lie from where it should, mm: the files' points are
/// written to twelve figures or so.
const TOL: f64 = 1e-6;
/// How far from square or parallel two unit directions may be.
const ANGLE: f64 = 1e-9;

/// An edge as a loop walks it: its curve, where the walk starts and ends,
/// whether it goes the curve's own way, and whether it closes on itself.
struct Walk<'a> {
    curve: &'a Curve,
    from: Vec3,
    to: Vec3,
    along: bool,
    closed: bool,
}

/// `(b − a)` taken counter-clockwise, in [0, 2π).
fn ccw(a: f64, b: f64) -> f64 {
    (b - a).rem_euclid(TAU)
}

/// The signed sweep of a walk from angle `s` to `e`: counter-clockwise
/// where `sign` is positive, the whole turn for a closed curve.
fn sweep(s: f64, e: f64, sign: bool, closed: bool) -> f64 {
    match (closed, sign) {
        (true, true) => TAU,
        (true, false) => -TAU,
        (false, true) => ccw(s, e),
        (false, false) => -ccw(e, s),
    }
}

/// A point's angle in a frame's plane, the second axis scaled by `k`
/// (an ellipse's ratio; 1 for a circle).
fn angle_in(f: &Frame, p: Vec3, k: f64) -> f64 {
    let q = sub(p, f.origin);
    (dot(q, f.y) * k).atan2(dot(q, f.x))
}

/// The walks of a bound, in the order and the way it is walked.
fn walks<'m>(model: &'m Model, b: &Bound, face: u64) -> Result<Vec<Walk<'m>>, String> {
    let mut out = Vec::new();
    let uses: Vec<_> = if b.orientation {
        b.uses.iter().map(|u| (u.edge, u.forward)).collect()
    } else {
        b.uses.iter().rev().map(|u| (u.edge, !u.forward)).collect()
    };
    for (id, forward) in uses {
        let e = model
            .edges
            .get(&id)
            .ok_or_else(|| format!("#{face}: edge #{id} not read"))?;
        let at = |v: u64| {
            model
                .vertices
                .get(&v)
                .copied()
                .ok_or_else(|| format!("#{face}: vertex #{v} not read"))
        };
        let (from, to) = if forward {
            (at(e.start)?, at(e.end)?)
        } else {
            (at(e.end)?, at(e.start)?)
        };
        out.push(Walk {
            curve: &e.curve,
            from,
            to,
            along: forward == e.same_sense,
            closed: e.start == e.end,
        });
    }
    Ok(out)
}

fn curve_name(c: &Curve) -> &str {
    match c {
        Curve::Line { .. } => "line",
        Curve::Circle { .. } => "circle",
        Curve::Ellipse { .. } => "ellipse",
        Curve::Other(name) => name,
    }
}

fn surface_name(s: &Surface) -> &str {
    match s {
        Surface::Plane { .. } => "plane",
        Surface::Cylinder { .. } => "cylinder",
        Surface::Cone { .. } => "cone",
        Surface::Sphere { .. } => "sphere",
        Surface::Torus { .. } => "torus",
        Surface::Other(name) => name,
    }
}

/// ∫ x·n dA over a plane face: its offset times its signed area.
fn plane(model: &Model, face: &Face, frame: &Frame) -> Result<f64, String> {
    let n = if face.sense {
        frame.z
    } else {
        scale(frame.z, -1.0)
    };
    let mut twice_area = 0.0;
    for b in &face.bounds {
        for w in walks(model, b, face.id)? {
            twice_area += match w.curve {
                Curve::Line { .. } => dot(cross(w.from, w.to), n),
                Curve::Circle { frame: f, radius } => {
                    let s = angle_in(f, w.from, 1.0);
                    let d = sweep(s, angle_in(f, w.to, 1.0), w.along, w.closed);
                    let chord = add(
                        scale(f.x, radius * ((s + d).cos() - s.cos())),
                        scale(f.y, radius * ((s + d).sin() - s.sin())),
                    );
                    dot(
                        add(cross(f.origin, chord), scale(f.z, radius * radius * d)),
                        n,
                    )
                }
                Curve::Ellipse {
                    frame: f,
                    major,
                    minor,
                } => {
                    let k = major / minor;
                    let s = angle_in(f, w.from, k);
                    let d = sweep(s, angle_in(f, w.to, k), w.along, w.closed);
                    let chord = add(
                        scale(f.x, major * ((s + d).cos() - s.cos())),
                        scale(f.y, minor * ((s + d).sin() - s.sin())),
                    );
                    dot(
                        add(cross(f.origin, chord), scale(f.z, major * minor * d)),
                        n,
                    )
                }
                Curve::Other(name) => {
                    return Err(format!(
                        "#{}: a {name} bounds a plane, which is not integrated exactly",
                        face.id
                    ));
                }
            };
        }
    }
    Ok(dot(n, frame.origin) * twice_area / 2.0)
}

/// F(v) = ∫ f dv from where it starts, as A + B cos u + C sin u.
#[derive(Clone, Copy)]
struct Abc {
    a: f64,
    b: f64,
    c: f64,
}

/// ∫ −F du from `u` over `du`.
fn round_axis(f: Abc, u: f64, du: f64) -> f64 {
    let e = u + du;
    -(f.a * du + f.b * (e.sin() - u.sin()) - f.c * (e.cos() - u.cos()))
}

/// What a walk on a curved face is to its parameters.
enum Role {
    /// `u` does not move along it.
    Along,
    /// Round the axis at one `v`; the sign of its axis on the surface's.
    Round { v: f64, up: bool },
    /// Round a cylinder's axis, `v` = a0 + a1 cos u + a2 sin u (an
    /// ellipse a plane cuts from it); the sign of its axis on the surface's.
    Cut { a0: f64, a1: f64, a2: f64, up: bool },
    /// A torus's meridian at one `u`: `v` grows the curve's own way where
    /// `up`.
    Meridian { up: bool },
}

struct Local {
    q: Vec3,
    x: f64,
    y: f64,
    z: f64,
}

fn local(f: &Frame, p: Vec3) -> Local {
    let q = sub(p, f.origin);
    Local {
        q,
        x: dot(q, f.x),
        y: dot(q, f.y),
        z: dot(q, f.z),
    }
}

fn on_axis(l: &Local) -> bool {
    l.x.hypot(l.y) <= TOL
}

fn square(k: Vec3, a: Vec3) -> bool {
    (dot(k, a).abs() - 1.0).abs() <= ANGLE
}

/// The role of a walk's curve on a curved surface, or why it has none.
fn role(s: &Surface, c: &Curve, from: Vec3, to: Vec3) -> Option<Role> {
    match (s, c) {
        (Surface::Cylinder { frame, .. }, Curve::Line { direction, .. }) => {
            square(*direction, frame.z).then_some(Role::Along)
        }
        (Surface::Cone { frame, .. }, Curve::Line { .. }) => {
            // a line of the cone: from the apex outward, at one `u`
            let (a, b) = (local(frame, from), local(frame, to));
            let still = on_axis(&a)
                || on_axis(&b)
                || (a.y.atan2(a.x) - b.y.atan2(b.x))
                    .rem_euclid(TAU)
                    .min(TAU - (a.y.atan2(a.x) - b.y.atan2(b.x)).rem_euclid(TAU))
                    <= ANGLE.sqrt();
            still.then_some(Role::Along)
        }
        (
            Surface::Cylinder { frame, radius },
            Curve::Circle {
                frame: k,
                radius: r,
            },
        ) => {
            let l = local(frame, k.origin);
            (square(k.z, frame.z) && on_axis(&l) && (r - radius).abs() <= TOL).then(|| {
                Role::Round {
                    v: l.z,
                    up: dot(k.z, frame.z) > 0.0,
                }
            })
        }
        (
            Surface::Cylinder { frame, radius },
            Curve::Ellipse {
                frame: k,
                major,
                minor,
            },
        ) => {
            let am = dot(frame.z, k.z);
            let l = local(frame, k.origin);
            (am.abs() > ANGLE
                && on_axis(&l)
                && (minor - radius).abs() <= TOL
                && (major * am.abs() - radius).abs() <= TOL)
                .then(|| Role::Cut {
                    a0: dot(l.q, k.z) / am,
                    a1: -radius * dot(frame.x, k.z) / am,
                    a2: -radius * dot(frame.y, k.z) / am,
                    up: am > 0.0,
                })
        }
        (
            Surface::Cone {
                frame,
                radius,
                semi_angle,
            },
            Curve::Circle {
                frame: k,
                radius: r,
            },
        ) => {
            let l = local(frame, k.origin);
            (square(k.z, frame.z)
                && on_axis(&l)
                && (radius + semi_angle.tan() * l.z - r).abs() <= TOL)
                .then(|| Role::Round {
                    v: l.z,
                    up: dot(k.z, frame.z) > 0.0,
                })
        }
        (
            Surface::Sphere { frame, radius },
            Curve::Circle {
                frame: k,
                radius: r,
            },
        ) => {
            let l = local(frame, k.origin);
            if square(k.z, frame.z) && on_axis(&l) && (r.hypot(l.z) - radius).abs() <= TOL {
                Some(Role::Round {
                    v: (l.z / radius).clamp(-1.0, 1.0).asin(),
                    up: dot(k.z, frame.z) > 0.0,
                })
            } else if dot(k.z, frame.z).abs() <= ANGLE
                && norm(l.q) <= TOL
                && (r - radius).abs() <= TOL
            {
                Some(Role::Along)
            } else {
                None
            }
        }
        (
            Surface::Torus {
                frame,
                major,
                minor,
            },
            Curve::Circle {
                frame: k,
                radius: r,
            },
        ) => {
            let l = local(frame, k.origin);
            if square(k.z, frame.z) && on_axis(&l) {
                Some(Role::Round {
                    v: l.z.atan2(r - major),
                    up: dot(k.z, frame.z) > 0.0,
                })
            } else {
                // a meridian: in the plane of the axis, round a point of the
                // spine, of the tube's radius
                let spine = l.x.hypot(l.y);
                if spine <= TOL {
                    return None;
                }
                let radial = add(scale(frame.x, l.x / spine), scale(frame.y, l.y / spine));
                let normal = cross(radial, frame.z);
                (dot(k.z, frame.z).abs() <= ANGLE
                    && l.z.abs() <= TOL
                    && (spine - major).abs() <= TOL
                    && (r - minor).abs() <= TOL
                    && square(k.z, normal))
                .then(|| Role::Meridian {
                    up: dot(k.z, normal) > 0.0,
                })
            }
        }
        (
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Torus { .. }
            | Surface::Other(_),
            Curve::Line { .. } | Curve::Circle { .. } | Curve::Ellipse { .. } | Curve::Other(_),
        ) => None,
    }
}

/// F(v) on a cylinder of radius `r`, from v = 0: f = r(r + cx cos u + cy sin u).
fn cylinder_f(r: f64, cx: f64, cy: f64, v: f64) -> Abc {
    Abc {
        a: r * r * v,
        b: r * cx * v,
        c: r * cy * v,
    }
}

/// F(v) on a cone, from its apex: f = ρ(cx cos u + cy sin u + ρ − t(ca + v)),
/// ρ = r + t v.
fn cone_f(r: f64, t: f64, c: Vec3, v: f64) -> Abc {
    let g1 = |w: f64| r * w + t * w * w / 2.0;
    let g2 = |w: f64| r * r * w + r * t * w * w + t * t * w * w * w / 3.0;
    let g3 = |w: f64| r * w * w / 2.0 + t * w * w * w / 3.0;
    let apex = -r / t;
    let (d1, d2, d3) = (g1(v) - g1(apex), g2(v) - g2(apex), g3(v) - g3(apex));
    Abc {
        a: d2 - t * c[2] * d1 - t * d3,
        b: c[0] * d1,
        c: c[1] * d1,
    }
}

/// F(v) on a sphere, from `from`: f = R² cos v (R + cos v (cx cos u + cy
/// sin u) + ca sin v).
fn sphere_f(r: f64, c: Vec3, from: f64, v: f64) -> Abc {
    let s1 = |w: f64| w.sin();
    let s2 = |w: f64| w / 2.0 + (2.0 * w).sin() / 4.0;
    let s3 = |w: f64| w.sin() * w.sin() / 2.0;
    let (d1, d2, d3) = (s1(v) - s1(from), s2(v) - s2(from), s3(v) - s3(from));
    Abc {
        a: r * r * r * d1 + r * r * c[2] * d3,
        b: r * r * c[0] * d2,
        c: r * r * c[1] * d2,
    }
}

/// F(v) on a torus, from v = 0: f = r ρ (cos v (cx cos u + cy sin u) + ca
/// sin v + R cos v + r), ρ = R + r cos v.
fn torus_f(major: f64, minor: f64, c: Vec3, v: f64) -> Abc {
    let (big, r) = (major, minor);
    let t1 = |w: f64| big * w.sin() + r * (w / 2.0 + (2.0 * w).sin() / 4.0);
    let t2 = |w: f64| -big * w.cos() + r * w.sin() * w.sin() / 2.0;
    let t3 = |w: f64| {
        (big * big + r * r) * w.sin() + big * r * w + big * r * (w / 2.0 + (2.0 * w).sin() / 4.0)
    };
    let d1 = t1(v) - t1(0.0);
    Abc {
        a: r * (c[2] * (t2(v) - t2(0.0)) + t3(v) - t3(0.0)),
        b: r * c[0] * d1,
        c: r * c[1] * d1,
    }
}

/// ∫ −v(u) f(u) du on a cylinder, v = a0 + a1 cos u + a2 sin u, from `u`
/// over `du`.
fn cut(r: f64, cx: f64, cy: f64, (a0, a1, a2): (f64, f64, f64), u: f64, du: f64) -> f64 {
    let e = u + du;
    let k0 = a0 * r * r;
    let k1 = a0 * r * cx + a1 * r * r;
    let k2 = a0 * r * cy + a2 * r * r;
    let k3 = a1 * r * cx;
    let k4 = a2 * r * cy;
    let k5 = a1 * r * cy + a2 * r * cx;
    let cos2 = |w: f64| w / 2.0 + (2.0 * w).sin() / 4.0;
    let sin2 = |w: f64| w / 2.0 - (2.0 * w).sin() / 4.0;
    let sincos = |w: f64| w.sin() * w.sin() / 2.0;
    -(k0 * du + k1 * (e.sin() - u.sin()) - k2 * (e.cos() - u.cos())
        + k3 * (cos2(e) - cos2(u))
        + k4 * (sin2(e) - sin2(u))
        + k5 * (sincos(e) - sincos(u)))
}

/// A walk round the axis on one loop, its `v` as lifted.
struct Round {
    u: f64,
    du: f64,
    v: f64,
}

/// ∫ x·n dA over a curved face, by ∮ L du round its loops.
fn curved(model: &Model, face: &Face, frame: &Frame) -> Result<f64, String> {
    let unmeasured = |c: &Curve| {
        format!(
            "#{}: a {} on a {} is not integrated exactly",
            face.id,
            curve_name(c),
            surface_name(&face.surface)
        )
    };
    let u_of = |p: Vec3| {
        let l = local(frame, p);
        l.y.atan2(l.x)
    };
    let c = [
        dot(frame.origin, frame.x),
        dot(frame.origin, frame.y),
        dot(frame.origin, frame.z),
    ];
    // a sphere's `v` from the pole its face reaches; both is not read but
    // where the face is the whole sphere, every edge it uses a seam it uses
    // both ways (or none, a vertex loop alone): x·n over it is 4πr³
    let from = match face.surface {
        Surface::Sphere { radius, .. } => {
            let mut used: Vec<u64> = face
                .bounds
                .iter()
                .flat_map(|b| b.uses.iter().map(|u| u.edge))
                .collect();
            used.sort_unstable();
            // sorted, each edge twice and no more: pairs alike, pairs apart
            let whole = used.chunks(2).all(|pair| matches!(pair, [p, q] if p == q))
                && used
                    .chunks(2)
                    .zip(used.chunks(2).skip(1))
                    .all(|(p, q)| p != q);
            if whole {
                let sign = if face.sense { 1.0 } else { -1.0 };
                return Ok(sign * 4.0 * PI * radius * radius * radius);
            }
            let mut poles = [false, false];
            for b in &face.bounds {
                let mut points: Vec<Vec3> = b
                    .vertex
                    .and_then(|v| model.vertices.get(&v))
                    .into_iter()
                    .copied()
                    .collect();
                for w in walks(model, b, face.id)? {
                    points.push(w.from);
                }
                for p in points {
                    let l = local(frame, p);
                    if on_axis(&l) {
                        if (l.z - radius).abs() <= TOL {
                            poles[0] = true;
                        } else if (l.z + radius).abs() <= TOL {
                            poles[1] = true;
                        }
                    }
                }
            }
            match poles {
                [true, true] => {
                    return Err(format!(
                        "#{}: a sphere's face reaching both poles is not integrated",
                        face.id
                    ));
                }
                [true, false] => FRAC_PI_2,
                [false, true] => -FRAC_PI_2,
                [false, false] => 0.0,
            }
        }
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::Cone { .. }
        | Surface::Torus { .. }
        | Surface::Other(_) => 0.0,
    };
    let mut total = 0.0;
    // each loop's walks round the axis, with `v` lifted along it, and the
    // span of `v` it covers (a torus's)
    let mut loops: Vec<(Vec<Round>, f64, f64)> = Vec::new();
    for b in &face.bounds {
        let ws = walks(model, b, face.id)?;
        let v_at = |p: Vec3| match face.surface {
            Surface::Torus { major, .. } => {
                let l = local(frame, p);
                l.z.atan2(l.x.hypot(l.y) - major)
            }
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Other(_) => 0.0,
        };
        let mut lifted = ws.first().map_or(0.0, |w| v_at(w.from));
        let (mut lo, mut hi) = (lifted, lifted);
        let mut rounds = Vec::new();
        for w in &ws {
            let r =
                role(&face.surface, w.curve, w.from, w.to).ok_or_else(|| unmeasured(w.curve))?;
            match r {
                Role::Along => {}
                Role::Meridian { up } => {
                    let (s, e) = (v_at(w.from), v_at(w.to));
                    lifted += sweep(s, e, up == w.along, w.closed);
                    lo = lo.min(lifted);
                    hi = hi.max(lifted);
                }
                Role::Round { v, up } => {
                    let u = u_of(w.from);
                    let du = sweep(u, u_of(w.to), up == w.along, w.closed);
                    let v = match face.surface {
                        Surface::Torus { .. } => lifted,
                        Surface::Plane { .. }
                        | Surface::Cylinder { .. }
                        | Surface::Cone { .. }
                        | Surface::Sphere { .. }
                        | Surface::Other(_) => v,
                    };
                    rounds.push(Round { u, du, v });
                }
                Role::Cut { a0, a1, a2, up } => {
                    let Surface::Cylinder { radius, .. } = face.surface else {
                        return Err(unmeasured(w.curve));
                    };
                    let u = u_of(w.from);
                    let du = sweep(u, u_of(w.to), up == w.along, w.closed);
                    total += cut(radius, c[0], c[1], (a0, a1, a2), u, du);
                }
            }
        }
        loops.push((rounds, lo, hi));
    }
    // a torus's loops lifted into one turn of `v`: each moved by whole
    // turns to lie nearest the first
    let first_mid = loops.first().map_or(0.0, |(_, lo, hi)| (lo + hi) / 2.0);
    for (rounds, lo, hi) in &loops {
        let shift = match face.surface {
            Surface::Torus { .. } => {
                if hi - lo > TAU + ANGLE && loops.len() > 1 {
                    return Err(format!(
                        "#{}: a torus's face whose loops each go round the tube is not integrated",
                        face.id
                    ));
                }
                ((first_mid - (lo + hi) / 2.0) / TAU).round() * TAU
            }
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Other(_) => 0.0,
        };
        for r in rounds {
            let f = match face.surface {
                Surface::Cylinder { radius, .. } => cylinder_f(radius, c[0], c[1], r.v),
                Surface::Cone {
                    radius, semi_angle, ..
                } => {
                    let t = semi_angle.tan();
                    if t.abs() <= ANGLE {
                        cylinder_f(radius, c[0], c[1], r.v)
                    } else {
                        cone_f(radius, t, c, r.v)
                    }
                }
                Surface::Sphere { radius, .. } => sphere_f(radius, c, from, r.v),
                Surface::Torus { major, minor, .. } => torus_f(major, minor, c, r.v + shift),
                Surface::Plane { .. } | Surface::Other(_) => {
                    return Err(format!("#{}: not a curved face", face.id));
                }
            };
            total += round_axis(f, r.u, r.du);
        }
    }
    Ok(total)
}

/// The model moved by `-o`: the integrals are taken about a point of the
/// solid, so a part far from the origin loses no figures.
fn moved(model: &Model, o: Vec3) -> Model {
    let mv = |f: &Frame| Frame {
        origin: sub(f.origin, o),
        ..*f
    };
    let curve = |c: &Curve| match c {
        Curve::Line { point, direction } => Curve::Line {
            point: sub(*point, o),
            direction: *direction,
        },
        Curve::Circle { frame, radius } => Curve::Circle {
            frame: mv(frame),
            radius: *radius,
        },
        Curve::Ellipse {
            frame,
            major,
            minor,
        } => Curve::Ellipse {
            frame: mv(frame),
            major: *major,
            minor: *minor,
        },
        Curve::Other(n) => Curve::Other(n.clone()),
    };
    let surface = |s: &Surface| match s {
        Surface::Plane { frame } => Surface::Plane { frame: mv(frame) },
        Surface::Cylinder { frame, radius } => Surface::Cylinder {
            frame: mv(frame),
            radius: *radius,
        },
        Surface::Cone {
            frame,
            radius,
            semi_angle,
        } => Surface::Cone {
            frame: mv(frame),
            radius: *radius,
            semi_angle: *semi_angle,
        },
        Surface::Sphere { frame, radius } => Surface::Sphere {
            frame: mv(frame),
            radius: *radius,
        },
        Surface::Torus {
            frame,
            major,
            minor,
        } => Surface::Torus {
            frame: mv(frame),
            major: *major,
            minor: *minor,
        },
        Surface::Other(n) => Surface::Other(n.clone()),
    };
    Model {
        schema: model.schema.clone(),
        solids: model
            .solids
            .iter()
            .map(|s| crate::brep::Solid {
                name: s.name.clone(),
                shells: s
                    .shells
                    .iter()
                    .map(|sh| {
                        sh.iter()
                            .map(|f| Face {
                                surface: surface(&f.surface),
                                ..f.clone()
                            })
                            .collect()
                    })
                    .collect(),
            })
            .collect(),
        vertices: model
            .vertices
            .iter()
            .map(|(k, p)| (*k, sub(*p, o)))
            .collect(),
        edges: model
            .edges
            .iter()
            .map(|(k, e)| {
                (
                    *k,
                    crate::brep::Edge {
                        curve: curve(&e.curve),
                        ..e.clone()
                    },
                )
            })
            .collect(),
    }
}

/// The solid's volume, or why it is not measured.
pub(crate) fn volume(model: &Model) -> Result<f64, String> {
    let o = model.vertices.values().next().copied().unwrap_or([0.0; 3]);
    let m = moved(model, o);
    let mut total = 0.0;
    for face in m.faces() {
        total += match &face.surface {
            Surface::Plane { frame } => plane(&m, face, frame)?,
            Surface::Cylinder { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Sphere { frame, .. }
            | Surface::Torus { frame, .. } => curved(&m, face, frame)?,
            Surface::Other(name) => {
                return Err(format!("#{}: a {name} is not integrated exactly", face.id));
            }
        };
    }
    Ok(total / 3.0)
}

/// Where a circle or an ellipse of `frame` (semi-axes `a`, `b`) is
/// greatest and least along each axis of the world, by angle.
fn extremes(frame: &Frame, a: f64, b: f64) -> Vec<f64> {
    (0..3)
        .filter_map(|i| Some((*frame.x.get(i)?, *frame.y.get(i)?)))
        .flat_map(|(xi, yi)| {
            let t = (b * yi).atan2(a * xi);
            [t, t + PI]
        })
        .collect()
}

/// The box the edges fill: each edge's ends, and each arc's extremes along
/// the axes where the arc reaches them; `None` where an edge is of a curve
/// it cannot box exactly.
pub(crate) fn bounds(model: &Model) -> Option<[f64; 6]> {
    let mut points: Vec<Vec3> = model.vertices.values().copied().collect();
    for e in model.edges.values() {
        let at = |v: u64| model.vertices.get(&v).copied();
        // the arc in the curve's own sense
        let (s, t) = if e.same_sense {
            (at(e.start)?, at(e.end)?)
        } else {
            (at(e.end)?, at(e.start)?)
        };
        let (frame, a, b) = match &e.curve {
            Curve::Line { .. } => continue,
            Curve::Circle { frame, radius } => (frame, *radius, *radius),
            Curve::Ellipse {
                frame,
                major,
                minor,
            } => (frame, *major, *minor),
            Curve::Other(_) => return None,
        };
        let k = a / b;
        let from = angle_in(frame, s, k);
        let span = sweep(from, angle_in(frame, t, k), true, e.start == e.end);
        for x in extremes(frame, a, b) {
            if ccw(from, x) <= span {
                points.push(add(
                    frame.origin,
                    add(scale(frame.x, a * x.cos()), scale(frame.y, b * x.sin())),
                ));
            }
        }
    }
    let first = *points.first()?;
    let mut lo = first;
    let mut hi = first;
    for p in points {
        for i in 0..3 {
            if let (Some(l), Some(h), Some(x)) = (lo.get_mut(i), hi.get_mut(i), p.get(i)) {
                *l = l.min(*x);
                *h = h.max(*x);
            }
        }
    }
    Some([lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]])
}
