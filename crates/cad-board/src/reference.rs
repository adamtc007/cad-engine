//! The reference result type: the bridge from intent to realised topology
//! (V&S: The board; Law 10, Law 12). The type is the board core's; what a
//! reference resolves to (`ElementSet`, `Frame`, `InView`), and how it is
//! found, is this crate's.

pub use board_core::api::{Binding, Candidates, LostReason, Query, Rebind, Resolution};
