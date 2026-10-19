//! cad-board: the board for mechanical design.
//!
//! Typed nodes carrying state, typed edges carrying meaning, the three ledgers
//! (Euler–Poincaré, sketch DoF, assembly DoF) and the reference result type.
//! Knows no FreeCAD. The crate root exposes exactly `pub mod api;`.
//!
//! T1 entry gate (V&S): element kinds, DoF table, the Euler operator subset in
//! use, the three ledgers and the reference result type exist here and pass
//! red-then-green on the plate before any parser work starts.

mod ledger;

pub mod api {
    pub use crate::ledger::{Euler, Ledger, SketchDof};
}
