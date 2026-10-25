//! Rigid motions for the mate solver: a rotation as a matrix and a move,
//! read from and written to a `Placement` (turned about an axis through the
//! part's origin, then moved). Closed form throughout: the turn taking one
//! direction onto another, a turn about an axis, and the matrix's axis and
//! angle back. A value within 1e-12 of a whole number is that number, so a
//! turn by quarters stays exact and a solved placement is the same every run.

use crate::assembly::Placement;
use crate::topology::{Vec3, dot, zip3};

/// A rotation, row by row.
pub(crate) type Mat = [[f64; 3]; 3];

pub(crate) const IDENTITY: Mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// How near two unit vectors are to parallel, as the cosine between them.
const PARALLEL: f64 = 1e-9;

pub(crate) fn add(a: Vec3, b: Vec3) -> Vec3 {
    zip3(a, b, |x, y| x + y)
}

pub(crate) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    zip3(a, b, |x, y| x - y)
}

pub(crate) fn scale(a: Vec3, k: f64) -> Vec3 {
    a.map(|x| x * k)
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0]
}

pub(crate) fn length(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` made a unit vector; `None` where it has no length.
pub(crate) fn unit(a: Vec3) -> Option<Vec3> {
    let l = length(a);
    (l > 1e-12).then(|| scale(a, 1.0 / l))
}

/// Whether two unit vectors lie on one line, either way.
pub(crate) fn parallel(a: Vec3, b: Vec3) -> bool {
    dot(a, b).abs() >= 1.0 - PARALLEL
}

/// The part of `a` square to the unit vector `n`.
pub(crate) fn across(a: Vec3, n: Vec3) -> Vec3 {
    sub(a, scale(n, dot(a, n)))
}

fn snap(x: f64) -> f64 {
    if (x - x.round()).abs() < 1e-12 {
        x.round()
    } else {
        x
    }
}

pub(crate) fn apply(m: Mat, v: Vec3) -> Vec3 {
    m.map(|row| dot(row, v))
}

pub(crate) fn compose(a: Mat, b: Mat) -> Mat {
    let column = |j: usize| b.map(|row| row.get(j).copied().unwrap_or(0.0));
    a.map(|row| {
        [
            dot(row, column(0)),
            dot(row, column(1)),
            dot(row, column(2)),
        ]
    })
    .map(|row| row.map(snap))
}

/// The turn of `angle` radians about the unit vector `k` (Rodrigues).
pub(crate) fn turn(k: Vec3, angle: f64) -> Mat {
    let (s, c) = angle.sin_cos();
    let (s, c) = (snap(s), snap(c));
    let [x, y, z] = k;
    let t = 1.0 - c;
    [
        [c + x * x * t, x * y * t - z * s, x * z * t + y * s],
        [y * x * t + z * s, c + y * y * t, y * z * t - x * s],
        [z * x * t - y * s, z * y * t + x * s, c + z * z * t],
    ]
    .map(|row| row.map(snap))
}

/// An axis square to the unit vector `v`: the first of x, y and z least
/// along it, made square to it.
fn square_to(v: Vec3) -> Vec3 {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let least = axes
        .into_iter()
        .reduce(|a, b| {
            if dot(b, v).abs() < dot(a, v).abs() {
                b
            } else {
                a
            }
        })
        .unwrap_or([1.0, 0.0, 0.0]);
    unit(across(least, v)).unwrap_or([1.0, 0.0, 0.0])
}

/// The least turn taking the unit vector `u` onto the unit vector `v`; a
/// half turn about `square_to(v)` where they are opposed.
pub(crate) fn onto(u: Vec3, v: Vec3) -> Mat {
    let c = dot(u, v);
    if c >= 1.0 - PARALLEL {
        return IDENTITY;
    }
    if c <= -1.0 + PARALLEL {
        return turn(square_to(v), std::f64::consts::PI);
    }
    match unit(cross(u, v)) {
        Some(k) => turn(k, c.clamp(-1.0, 1.0).acos()),
        None => IDENTITY,
    }
}

/// The signed angle, in radians, that turns `a` onto `b` about the unit
/// vector `n` (both square to it).
pub(crate) fn angle_about(a: Vec3, b: Vec3, n: Vec3) -> f64 {
    dot(cross(a, b), n).atan2(dot(a, b))
}

/// The rotation a placement turns by.
pub(crate) fn of_placement(p: &Placement) -> Mat {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let columns = axes.map(|e| sub(p.apply(e), p.at()));
    let [c0, c1, c2] = columns;
    [
        [c0[0], c1[0], c2[0]],
        [c0[1], c1[1], c2[1]],
        [c0[2], c1[2], c2[2]],
    ]
}

/// The placement that turns by `m` about the part's origin, then moves to
/// `at`: its axis (its first clear component positive) and angle in degrees,
/// read from the matrix.
pub(crate) fn to_placement(m: Mat, at: Vec3) -> Placement {
    let [[r00, r01, r02], [r10, r11, r12], [r20, r21, r22]] = m;
    let cos = ((r00 + r11 + r22 - 1.0) / 2.0).clamp(-1.0, 1.0);
    let angle = cos.acos();
    // a move to the nanometre: what the board predicts is the same every run
    // (and no move is minus nothing: `+ 0.0` makes −0 plain 0)
    let at = at.map(|x| (x * 1e9).round() / 1e9 + 0.0);
    if angle < 1e-12 {
        return Placement::new(at, [0.0, 0.0, 1.0], 0.0);
    }
    let axis = if std::f64::consts::PI - angle < 1e-9 {
        // a half turn: the axis from the diagonal, its signs from the rest
        let k = [r00, r11, r22].map(|d| ((d + 1.0) / 2.0).max(0.0).sqrt());
        let [kx, ky, kz] = k;
        let signed = if kx >= ky && kx >= kz {
            [kx, (r01 + r10).signum() * ky, (r02 + r20).signum() * kz]
        } else if ky >= kz {
            [(r01 + r10).signum() * kx, ky, (r12 + r21).signum() * kz]
        } else {
            [(r02 + r20).signum() * kx, (r12 + r21).signum() * ky, kz]
        };
        signed.map(|c| if c.abs() < 1e-12 { 0.0 } else { c })
    } else {
        [r21 - r12, r02 - r20, r10 - r01]
    };
    let axis = unit(axis).unwrap_or([0.0, 0.0, 1.0]).map(snap);
    let mut degrees = angle.to_degrees();
    if (degrees - degrees.round()).abs() < 1e-9 {
        degrees = degrees.round();
    }
    // the axis with its first clear component positive: about −k by θ is about k by −θ
    match axis.iter().find(|c| c.abs() > 1e-12) {
        Some(c) if *c < 0.0 && degrees < 180.0 => Placement::new(at, scale(axis, -1.0), -degrees),
        Some(c) if *c < 0.0 => Placement::new(at, scale(axis, -1.0), degrees),
        Some(_) | None => Placement::new(at, axis, degrees),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec3, b: Vec3) -> bool {
        length(sub(a, b)) < 1e-9
    }

    #[test]
    fn a_placement_reads_back_from_its_matrix() {
        for p in [
            Placement::new([1.0, 2.0, 3.0], [0.0, 0.0, 1.0], 90.0),
            Placement::new([0.0, 80.0, 0.0], [1.0, 0.0, 0.0], 180.0),
            Placement::new([120.0, 0.0, 0.0], [0.0, 1.0, 0.0], 180.0),
            Placement::new([5.0, -5.0, 0.0], [1.0, 1.0, 0.0], 30.0),
            Placement::new([0.0; 3], [0.0, 0.0, 1.0], 0.0),
        ] {
            let m = of_placement(&p);
            let back = to_placement(m, p.at());
            for v in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [3.0, -2.0, 7.0]] {
                assert!(near(back.apply(v), p.apply(v)), "{p:?} {back:?}");
            }
        }
        // a half turn about x reads back as one, exactly
        let flip = to_placement(
            of_placement(&Placement::new([0.0; 3], [1.0, 0.0, 0.0], 180.0)),
            [0.0; 3],
        );
        assert_eq!((flip.axis(), flip.angle()), ([1.0, 0.0, 0.0], 180.0));
    }

    #[test]
    fn the_least_turn_takes_one_direction_onto_another() {
        let z = [0.0, 0.0, 1.0];
        assert_eq!(onto(z, z), IDENTITY);
        // opposed: a half turn about x, the first axis square to z
        let flip = onto(scale(z, -1.0), z);
        assert_eq!(apply(flip, scale(z, -1.0)), z);
        assert_eq!(apply(flip, [1.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);
        let quarter = onto([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(apply(quarter, [1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]);
        assert_eq!(apply(quarter, z), z);
        let a = angle_about([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], z);
        assert!((a - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }
}
