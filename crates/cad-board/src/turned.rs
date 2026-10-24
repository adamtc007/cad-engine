//! What a revolve's profile elements sweep (T4.2; V&S Selection, "a revolve
//! maps each profile edge to exactly one face"): each element of the one
//! profile, read about the axis the profile turns about, sweeps one face of
//! a kind its ends decide; its Euler delta is the sum (Appendix B), and what
//! it sweeps is the geometric half of resolving `face-of` (the kernel's
//! history is the other half, and they must agree).

use crate::delta::{Gap, Turned};
use crate::element::{ElementGeom, SketchElement};
use crate::operand::TurnAxis;
use crate::topology::TOL;

/// What one element sweeps, about the axis: positions along the axis from
/// the sketch's origin, distances out from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sweeps {
    /// A line on the axis: nothing.
    Nothing,
    /// A line along the axis at `r` from it, from `from` to `to` along it.
    Cylinder { r: f64, from: f64, to: f64 },
    /// A slanted line, its ends at (along, out).
    Cone { a: (f64, f64), b: (f64, f64) },
    /// A line square to the axis at `at` along it, from `inner` to `outer`.
    Annulus { at: f64, inner: f64, outer: f64 },
    /// A line square to the axis from it, at `at` along it, out to `r`.
    Disc { at: f64, r: f64 },
}

/// A point of the sketch read about the axis: how far along it, how far out
/// (signed: a profile lies on one side).
pub(crate) fn about(axis: TurnAxis, p: [f64; 2]) -> (f64, f64) {
    match axis {
        TurnAxis::X => (p[0], p[1]),
        TurnAxis::Y => (p[1], p[0]),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOL
}

/// What an element sweeps about the axis; an arc, a circle, a slanted line
/// from the axis (a cone to a point) or an element whose numbers are not
/// given is the kernel's to say.
pub(crate) fn sweep(e: &SketchElement, axis: TurnAxis) -> Result<Sweeps, Gap> {
    let Some(ElementGeom::Line { a, b }) = e.geom() else {
        return Err(Gap::NotModelled);
    };
    let (ta, ra) = about(axis, a);
    let (tb, rb) = about(axis, b);
    let (ra, rb) = (ra.abs(), rb.abs());
    let swept = if near(ra, 0.0) && near(rb, 0.0) {
        Sweeps::Nothing
    } else if near(ta, tb) {
        if near(ra, 0.0) || near(rb, 0.0) {
            Sweeps::Disc {
                at: ta,
                r: ra.max(rb),
            }
        } else {
            Sweeps::Annulus {
                at: ta,
                inner: ra.min(rb),
                outer: ra.max(rb),
            }
        }
    } else if near(ra, rb) {
        Sweeps::Cylinder {
            r: ra,
            from: ta.min(tb),
            to: ta.max(tb),
        }
    } else if near(ra, 0.0) || near(rb, 0.0) {
        return Err(Gap::NotModelled);
    } else {
        Sweeps::Cone {
            a: (ta, ra),
            b: (tb, rb),
        }
    };
    Ok(swept)
}

/// The profile's elements, read about the axis, as the counts the revolve's
/// delta takes: a profile that crosses the axis is no solid of revolution.
pub(crate) fn turned_profile(elements: &[&SketchElement], axis: TurnAxis) -> Result<Turned, Gap> {
    if elements.is_empty() {
        return Err(Gap::NoProfile);
    }
    let mut out = Turned::new(0, 0, 0, 0, false);
    let (mut above, mut below) = (false, false);
    for e in elements {
        let Some(ElementGeom::Line { a, .. }) = e.geom() else {
            return Err(Gap::NotModelled);
        };
        // each corner once: where each element starts
        let (_, r) = about(axis, a);
        if near(r, 0.0) {
            out.touches = true;
        } else {
            out.corners = out.corners.saturating_add(1);
            above |= r > 0.0;
            below |= r < 0.0;
        }
        match sweep(e, axis)? {
            Sweeps::Nothing => {}
            Sweeps::Cylinder { .. } | Sweeps::Cone { .. } => {
                out.periodic = out.periodic.saturating_add(1);
            }
            Sweeps::Annulus { .. } => out.annuli = out.annuli.saturating_add(1),
            Sweeps::Disc { .. } => out.discs = out.discs.saturating_add(1),
        }
    }
    if above && below {
        return Err(Gap::DegenerateProfile);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::ElementKind;

    fn lines(pts: &[[f64; 2]]) -> Vec<SketchElement> {
        pts.iter()
            .zip(pts.iter().cycle().skip(1))
            .zip(1..)
            .map(|((a, b), place)| {
                SketchElement::new(
                    ElementKind::Line,
                    place,
                    1,
                    Some(ElementGeom::Line { a: *a, b: *b }),
                )
            })
            .collect()
    }

    /// The half-section probed on the kernel (FreeCAD 1.1.4): a line on the
    /// axis, two end discs, two cylinders and the annulus between them.
    #[test]
    fn a_stepped_shaft_is_its_elements_by_kind() {
        let e = lines(&[
            [0.0, 0.0],
            [100.0, 0.0],
            [100.0, 20.0],
            [60.0, 20.0],
            [60.0, 25.0],
            [0.0, 25.0],
        ]);
        let refs: Vec<&SketchElement> = e.iter().collect();
        assert_eq!(
            turned_profile(&refs, TurnAxis::X),
            Ok(Turned::new(2, 1, 2, 4, true))
        );
        assert_eq!(sweep(&e[0], TurnAxis::X), Ok(Sweeps::Nothing));
        assert_eq!(
            sweep(&e[2], TurnAxis::X),
            Ok(Sweeps::Cylinder {
                r: 20.0,
                from: 60.0,
                to: 100.0
            })
        );
        assert_eq!(
            sweep(&e[3], TurnAxis::X),
            Ok(Sweeps::Annulus {
                at: 60.0,
                inner: 20.0,
                outer: 25.0
            })
        );
        // about y, the same lines are other faces: the first is a disc
        assert_eq!(
            sweep(&e[0], TurnAxis::Y),
            Ok(Sweeps::Disc { at: 0.0, r: 100.0 })
        );
    }

    /// A ring clear of the axis is genus one; a profile across it is none.
    #[test]
    fn a_ring_clears_the_axis_and_a_crossing_is_refused() {
        let ring = lines(&[[0.0, 10.0], [5.0, 10.0], [5.0, 20.0], [0.0, 20.0]]);
        let refs: Vec<&SketchElement> = ring.iter().collect();
        assert_eq!(
            turned_profile(&refs, TurnAxis::X),
            Ok(Turned::new(2, 2, 0, 4, false))
        );
        let across = lines(&[[0.0, -10.0], [5.0, -10.0], [5.0, 20.0], [0.0, 20.0]]);
        let refs: Vec<&SketchElement> = across.iter().collect();
        assert_eq!(
            turned_profile(&refs, TurnAxis::X),
            Err(Gap::DegenerateProfile)
        );
    }
}
