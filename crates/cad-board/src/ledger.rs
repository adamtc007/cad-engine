//! The ledgers: conservation laws checked after every step (V&S Law 9).
//! A step that unbalances a ledger is rejected before the oracle is asked.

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
    pub fn check(self) -> Ledger {
        let v = i64::from(self.vertices);
        let e = i64::from(self.edges);
        let f = i64::from(self.faces);
        let l = i64::from(self.loops);
        let s = i64::from(self.shells);
        let g = i64::from(self.genus);
        let lhs = v - e + f - (l - f);
        let rhs = 2 * (s - g);
        match lhs - rhs {
            0 => Ledger::Balanced,
            d => Ledger::Unbalanced(d),
        }
    }
}

/// Sketch degrees of freedom: Σ geometry DoF − Σ constraint DoF.
///
/// Zero is necessary for a fully constrained sketch, not sufficient: rigidity
/// and degenerate tangencies are the solver's to judge (V&S: CAD fundamentals).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SketchDof {
    pub geometry: u32,
    pub constraints: u32,
}

impl SketchDof {
    pub const POINT: u32 = 2;
    pub const LINE: u32 = 4;
    pub const CIRCLE: u32 = 3;
    pub const ARC: u32 = 5;

    pub fn geometry(mut self, dof: u32) -> Self {
        self.geometry += dof;
        self
    }

    pub fn constraint(mut self, removes: u32) -> Self {
        self.constraints += removes;
        self
    }

    /// Remaining degrees of freedom; negative means over-constrained.
    pub fn remaining(self) -> i64 {
        i64::from(self.geometry) - i64::from(self.constraints)
    }

    pub fn check(self) -> Ledger {
        match self.remaining() {
            0 => Ledger::Balanced,
            d => Ledger::Unbalanced(d),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test plate after the Hole, as FreeCAD 1.1.4 reported it on 2026-10-19:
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

    /// The Outline rectangle: 4 lines; 4 coincidents, 4 horizontal/vertical,
    /// one origin lock, two lengths.
    #[test]
    fn rectangle_is_fully_constrained() {
        let dof = SketchDof::default()
            .geometry(4 * SketchDof::LINE)
            .constraint(4 * 2) // coincident
            .constraint(4) // horizontal / vertical
            .constraint(2) // origin lock
            .constraint(2); // DistanceX, DistanceY
        assert_eq!(dof.check(), Ledger::Balanced);
    }

    /// Red: drop one length and one DoF remains, matching what FreeCAD reports.
    #[test]
    fn rectangle_missing_length_has_one_dof() {
        let dof = SketchDof::default()
            .geometry(4 * SketchDof::LINE)
            .constraint(8)
            .constraint(4)
            .constraint(2)
            .constraint(1);
        assert_eq!(dof.remaining(), 1);
        assert_eq!(dof.check(), Ledger::Unbalanced(1));
    }
}
