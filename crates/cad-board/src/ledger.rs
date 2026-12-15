//! The ledgers: conservation laws checked after every step (V&S Law 9).
//! A step that unbalances a ledger is rejected before the oracle is asked.

use crate::dof::{GeometryDof, MateKind, RIGID_PART_DOF};
use crate::kinds::{ConstraintKind, SketchGeometryKind};

/// Outcome of a ledger check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ledger {
    Balanced,
    /// Left-hand side minus right-hand side; non-zero means invalid.
    Unbalanced(i64),
}

/// Euler–Poincaré counts of a B-rep: V − E + F − (L − F) = 2(S − G).
///
/// `loops` is the total number of face loops (outer plus inner); `genus` the
/// number of through-holes. Realised-tier counts come from the kernel, never
/// from intent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Euler {
    pub vertices: u32,
    pub edges: u32,
    pub faces: u32,
    pub loops: u32,
    pub shells: u32,
    pub genus: u32,
}

impl Euler {
    pub(crate) fn check(self) -> Ledger {
        let v = i64::from(self.vertices);
        let e = i64::from(self.edges);
        let f = i64::from(self.faces);
        let l = i64::from(self.loops);
        let s = i64::from(self.shells);
        let g = i64::from(self.genus);
        // six u32 counts widened to i64 stay far from its ends, so these
        // saturating sums are exact
        let lhs = v
            .saturating_sub(e)
            .saturating_add(f)
            .saturating_sub(l.saturating_sub(f));
        let rhs = s.saturating_sub(g).saturating_mul(2);
        match lhs.saturating_sub(rhs) {
            0 => Ledger::Balanced,
            d => Ledger::Unbalanced(d),
        }
    }
}

/// Sketch degrees of freedom: Σ geometry DoF − Σ constraint DoF, read from the
/// DoF table (`dof.rs`).
///
/// Zero is necessary for a fully constrained sketch, not sufficient: rigidity
/// and degenerate tangencies are the solver's to judge (V&S: CAD fundamentals).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SketchDof {
    geometry: u32,
    constraints: u32,
}

/// A kind the DoF table has no fixed count for; the ledger refuses it (Law 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unsupported(pub(crate) SketchGeometryKind);

impl Unsupported {
    /// The kind refused.
    pub fn kind(self) -> SketchGeometryKind {
        self.0
    }
}

impl SketchDof {
    /// Add `count` pieces of geometry of one kind.
    pub fn geometry(mut self, kind: SketchGeometryKind, count: u32) -> Result<Self, Unsupported> {
        match kind.dof() {
            GeometryDof::Fixed(dof) => {
                // a sketch whose freedom passes u32 cannot be held in memory;
                // saturating keeps the count from wrapping round to a balance
                self.geometry = self.geometry.saturating_add(dof.saturating_mul(count));
                Ok(self)
            }
            GeometryDof::Unsupported => Err(Unsupported(kind)),
        }
    }

    /// Add `count` constraints of one kind.
    pub fn constraint(mut self, kind: ConstraintKind, count: u32) -> Self {
        // as for geometry: saturating, never wrapping round to a balance
        self.constraints = self
            .constraints
            .saturating_add(kind.removes().saturating_mul(count));
        self
    }

    /// The geometry DoF and the constraint DoF counted so far.
    pub fn counts(self) -> (u32, u32) {
        (self.geometry, self.constraints)
    }

    /// Remaining degrees of freedom; negative means over-constrained.
    pub fn remaining(self) -> i64 {
        // two u32 counts widened to i64: their difference is exact
        i64::from(self.geometry).saturating_sub(i64::from(self.constraints))
    }

    pub fn check(self) -> Ledger {
        match self.remaining() {
            0 => Ledger::Balanced,
            d => Ledger::Unbalanced(d),
        }
    }
}

/// Assembly degrees of freedom (Grübler–Kutzbach, spatial):
/// 6 per rigid part, less 6 per grounded part, less Σ mate DoF removed,
/// balanced against the designed mobility (0 for a structure, 1 for a spindle).
///
/// Necessary, not sufficient: over-constrained linkages that still move (the
/// parallelogram) are the mate solver's to judge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AssemblyDof {
    parts: u32,
    grounded: u32,
    removed: u32,
    designed_mobility: u32,
}

impl AssemblyDof {
    pub(crate) fn new(designed_mobility: u32) -> Self {
        AssemblyDof {
            designed_mobility,
            ..AssemblyDof::default()
        }
    }

    // the counts saturate rather than wrap: an assembly of more than u32
    // parts or mates cannot be held, and a wrapped count could balance
    pub(crate) fn parts(mut self, count: u32) -> Self {
        self.parts = self.parts.saturating_add(count);
        self
    }

    pub(crate) fn ground(mut self, count: u32) -> Self {
        self.grounded = self.grounded.saturating_add(count);
        self
    }

    pub(crate) fn mate(mut self, kind: MateKind, count: u32) -> Self {
        self.removed = self
            .removed
            .saturating_add(kind.removes().saturating_mul(count));
        self
    }

    /// How many rigid parts it counts, how many are grounded, and how many
    /// degrees of freedom its mates remove.
    pub fn counts(self) -> (u32, u32, u32) {
        (self.parts, self.grounded, self.removed)
    }

    /// Mobility the counts predict.
    pub fn mobility(self) -> i64 {
        // u32 counts widened to i64 stay far from its ends: exact
        let free = i64::from(RIGID_PART_DOF)
            .saturating_mul(i64::from(self.parts).saturating_sub(i64::from(self.grounded)));
        free.saturating_sub(i64::from(self.removed))
    }

    #[cfg(test)]
    pub(crate) fn check(self) -> Ledger {
        match self
            .mobility()
            .saturating_sub(i64::from(self.designed_mobility))
        {
            0 => Ledger::Balanced,
            d => Ledger::Unbalanced(d),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test plate after the Hole, as the T0 rehearsal reported it on 2026-10-19:
    /// V=10 E=15 F=7 L=9 (wires), S=1, one through-hole. Includes the cylinder's seam edge.
    #[test]
    fn plate_with_hole_balances() {
        let plate = Euler {
            vertices: 10,
            edges: 15,
            faces: 7,
            loops: 9,
            shells: 1,
            genus: 1,
        };
        assert_eq!(plate.check(), Ledger::Balanced);
    }

    /// The plate after the Pad only: a plain box. V=8 E=12 F=6 L=6 S=1 G=0.
    #[test]
    fn box_balances() {
        let b = Euler {
            vertices: 8,
            edges: 12,
            faces: 6,
            loops: 6,
            shells: 1,
            genus: 0,
        };
        assert_eq!(b.check(), Ledger::Balanced);
    }

    /// Red: lose one edge from the box and the ledger must reject it.
    #[test]
    fn missing_edge_is_rejected() {
        let b = Euler {
            vertices: 8,
            edges: 11,
            faces: 6,
            loops: 6,
            shells: 1,
            genus: 0,
        };
        assert_eq!(b.check(), Ledger::Unbalanced(1));
    }

    use ConstraintKind::*;
    use SketchGeometryKind::{Circle, Line, Spline};

    /// The Outline rectangle: 4 lines; 4 coincidents, 4 horizontal/vertical,
    /// one origin lock, two lengths.
    #[test]
    fn rectangle_is_fully_constrained() -> Result<(), Unsupported> {
        let dof = SketchDof::default()
            .geometry(Line, 4)?
            .constraint(Coincident, 4)
            .constraint(Horizontal, 2)
            .constraint(Vertical, 2)
            .constraint(Lock, 1)
            .constraint(DistanceX, 1)
            .constraint(DistanceY, 1);
        assert_eq!(dof.check(), Ledger::Balanced);
        Ok(())
    }

    /// Red: drop one length and one DoF remains, matching what the solver reports.
    #[test]
    fn rectangle_missing_length_has_one_dof() -> Result<(), Unsupported> {
        let dof = SketchDof::default()
            .geometry(Line, 4)?
            .constraint(Coincident, 4)
            .constraint(Horizontal, 2)
            .constraint(Vertical, 2)
            .constraint(Lock, 1)
            .constraint(DistanceX, 1);
        assert_eq!(dof.remaining(), 1);
        assert_eq!(dof.check(), Ledger::Unbalanced(1));
        Ok(())
    }

    /// The Bore circle: 3 DoF less a radius and two offsets.
    #[test]
    fn bore_circle_is_fully_constrained() -> Result<(), Unsupported> {
        let dof = SketchDof::default()
            .geometry(Circle, 1)?
            .constraint(Radius, 1)
            .constraint(DistanceX, 1)
            .constraint(DistanceY, 1);
        assert_eq!(dof.check(), Ledger::Balanced);
        Ok(())
    }

    /// Red: an extra constraint over-constrains, reported as negative.
    #[test]
    fn over_constrained_circle_is_negative() -> Result<(), Unsupported> {
        let dof = SketchDof::default()
            .geometry(Circle, 1)?
            .constraint(Radius, 1)
            .constraint(Diameter, 1)
            .constraint(Lock, 1);
        assert_eq!(dof.check(), Ledger::Unbalanced(-1));
        Ok(())
    }

    /// Red: a spline has no fixed DoF in the table; the ledger refuses it.
    #[test]
    fn spline_is_an_explicit_gap() {
        assert_eq!(
            SketchDof::default().geometry(Spline, 1),
            Err(Unsupported(Spline))
        );
    }

    /// A grounded housing and a cover fixed to it: a structure, mobility 0.
    #[test]
    fn fixed_pair_is_a_structure() {
        let a = AssemblyDof::new(0)
            .parts(2)
            .ground(1)
            .mate(MateKind::Fixed, 1);
        assert_eq!(a.mobility(), 0);
        assert_eq!(a.check(), Ledger::Balanced);
    }

    /// A spindle in a grounded headstock on a revolute: designed mobility 1.
    #[test]
    fn spindle_turns_once() {
        let a = AssemblyDof::new(1)
            .parts(2)
            .ground(1)
            .mate(MateKind::Revolute, 1);
        assert_eq!(a.check(), Ledger::Balanced);
    }

    /// Red: a cylindrical mate where a revolute was meant leaves the spindle
    /// free to slide; one DoF more than designed.
    #[test]
    fn spindle_on_cylindrical_slides() {
        let a = AssemblyDof::new(1)
            .parts(2)
            .ground(1)
            .mate(MateKind::Cylindrical, 1);
        assert_eq!(a.check(), Ledger::Unbalanced(1));
    }

    /// Red: nothing grounded, the whole assembly floats (6 DoF too many).
    #[test]
    fn ungrounded_assembly_floats() {
        let a = AssemblyDof::new(0).parts(2).mate(MateKind::Fixed, 1);
        assert_eq!(a.check(), Ledger::Unbalanced(6));
    }

    /// Necessary, not sufficient: a planar four-bar (ground plus three links,
    /// four revolutes) moves once, but the spatial count says −2. The ledger
    /// reports it; the mate solver is the oracle.
    #[test]
    fn four_bar_is_the_counter_example() {
        let a = AssemblyDof::new(1)
            .parts(4)
            .ground(1)
            .mate(MateKind::Revolute, 4);
        assert_eq!(a.mobility(), -2);
        assert_eq!(a.check(), Ledger::Unbalanced(-3));
    }
}
