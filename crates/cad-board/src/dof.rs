//! The DoF tables as data (V&S: CAD fundamentals, sketch and assembly rows).
//!
//! Each table is a total function over a closed kind enum, so adding a kind
//! without its DoF entry does not compile. `table()` lists the rows for
//! `vocabulary` and for review. The ledgers in [`crate::ledger`] read these.

use crate::kinds::{ConstraintKind, SketchGeometryKind};

/// DoF a sketch geometry kind contributes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryDof {
    Fixed(u32),
    /// No fixed count (a spline's DoF depends on its poles and weights); the
    /// ledger refuses it rather than guess (Law 8).
    Unsupported,
}

impl SketchGeometryKind {
    pub(crate) fn dof(self) -> GeometryDof {
        match self {
            SketchGeometryKind::Point => GeometryDof::Fixed(2),
            SketchGeometryKind::Line => GeometryDof::Fixed(4),
            SketchGeometryKind::Circle => GeometryDof::Fixed(3),
            SketchGeometryKind::Arc => GeometryDof::Fixed(5),
            // centre (2), major radius, minor radius, orientation
            SketchGeometryKind::Ellipse => GeometryDof::Fixed(5),
            SketchGeometryKind::Spline => GeometryDof::Unsupported,
        }
    }
}

impl ConstraintKind {
    /// DoF the constraint removes, for the argument shape named in its gloss.
    pub(crate) fn removes(self) -> u32 {
        match self {
            ConstraintKind::Coincident | ConstraintKind::Symmetric | ConstraintKind::Lock => 2,
            ConstraintKind::PointOnObject
            | ConstraintKind::Horizontal
            | ConstraintKind::Vertical
            | ConstraintKind::Parallel
            | ConstraintKind::Perpendicular
            | ConstraintKind::Tangent
            | ConstraintKind::Equal
            | ConstraintKind::Distance
            | ConstraintKind::DistanceX
            | ConstraintKind::DistanceY
            | ConstraintKind::Radius
            | ConstraintKind::Diameter
            | ConstraintKind::Angle => 1,
        }
    }
}

/// Assembly mate kinds (layer 8; ~8 kinds in the V&S periodic table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MateKind {
    Fixed,
    Revolute,
    Prismatic,
    Screw,
    Cylindrical,
    Planar,
    Ball,
    PointOnPlane,
}

impl MateKind {
    pub(crate) const ALL: [MateKind; 8] = [
        MateKind::Fixed,
        MateKind::Revolute,
        MateKind::Prismatic,
        MateKind::Screw,
        MateKind::Cylindrical,
        MateKind::Planar,
        MateKind::Ball,
        MateKind::PointOnPlane,
    ];

    /// DoF the mate removes between two rigid parts (6 minus the freedom it leaves).
    pub(crate) fn removes(self) -> u32 {
        match self {
            MateKind::Fixed => 6,
            MateKind::Revolute | MateKind::Prismatic | MateKind::Screw => 5,
            MateKind::Cylindrical => 4,
            MateKind::Planar | MateKind::Ball => 3,
            MateKind::PointOnPlane => 1,
        }
    }
}

/// DoF of a free rigid part in space.
pub const RIGID_PART_DOF: u32 = 6;

/// The tables as rows, for listing.
#[cfg(test)]
pub(crate) fn sketch_geometry_table() -> Vec<(SketchGeometryKind, GeometryDof)> {
    SketchGeometryKind::ALL
        .iter()
        .map(|k| (*k, k.dof()))
        .collect()
}

#[cfg(test)]
pub(crate) fn constraint_table() -> Vec<(ConstraintKind, u32)> {
    ConstraintKind::ALL
        .iter()
        .map(|k| (*k, k.removes()))
        .collect()
}

pub fn mate_table() -> Vec<(MateKind, u32)> {
    MateKind::ALL.iter().map(|k| (*k, k.removes())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The V&S row: point 2, line 4, circle 3, arc 5; spline is an explicit gap.
    #[test]
    fn sketch_geometry_table_matches_v_and_s() {
        use GeometryDof::*;
        use SketchGeometryKind::*;
        assert_eq!(
            sketch_geometry_table(),
            vec![
                (Point, Fixed(2)),
                (Line, Fixed(4)),
                (Circle, Fixed(3)),
                (Arc, Fixed(5)),
                (Ellipse, Fixed(5)),
                (Spline, Unsupported),
            ]
        );
    }

    #[test]
    fn constraint_table_removes_one_or_two() {
        let t = constraint_table();
        assert_eq!(t.len(), 16);
        let two: Vec<ConstraintKind> = t.iter().filter(|r| r.1 == 2).map(|r| r.0).collect();
        assert_eq!(
            two,
            vec![
                ConstraintKind::Coincident,
                ConstraintKind::Symmetric,
                ConstraintKind::Lock
            ]
        );
        assert!(t.iter().all(|r| r.1 == 1 || r.1 == 2));
    }

    /// The V&S row: fixed 6, revolute 5, cylindrical 4, planar 3, ball 3.
    #[test]
    fn mate_table_matches_v_and_s() {
        use MateKind::*;
        assert_eq!(Fixed.removes(), 6);
        assert_eq!(Revolute.removes(), 5);
        assert_eq!(Cylindrical.removes(), 4);
        assert_eq!(Planar.removes(), 3);
        assert_eq!(Ball.removes(), 3);
        assert_eq!(mate_table().len(), 8);
        assert!(
            mate_table()
                .iter()
                .all(|r| r.1 >= 1 && r.1 <= RIGID_PART_DOF)
        );
    }
}
