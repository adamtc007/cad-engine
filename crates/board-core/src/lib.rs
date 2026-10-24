//! board-core: the board engine, with no domain in it (V&S: DAG
//! requirements; AGENTS rule 16, the cad-asm-006 audit's boundary).
//!
//! Typed rows carrying a record, facts and a resolution; typed edges
//! carrying meaning; an order over a subset of the rows and a cursor into
//! it; the queries that are generic over the schema's dependence (dependents,
//! live-through, what blocks a step, the tip, where a reference resolves).
//! A domain supplies its [`api::Schema`] (node kinds, records, facts, edges),
//! its [`api::Order`] (what stands at the tip, what a step is built on) and
//! its [`api::Oracle`] (the realised tier, and what it can say of validity).
//! CAD is the first domain (`cad-board`); CA and UBO are walked through on
//! paper (receipt cad-core-001). The crate root exposes exactly `pub mod api;`.

// AGENTS rule 7: the lints Cargo.toml denies are for library code; test builds allow them
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::shadow_unrelated,
        clippy::as_conversions
    )
)]

mod handle;
mod hash;
mod moves;
mod oracle;
mod order;
mod outline;
mod resolution;
mod schema;
mod table;
#[cfg(test)]
mod toy;

pub mod api {
    pub use crate::handle::{Handle, Holds, Node, Ops, Stored};
    pub use crate::hash::Hash;
    pub use crate::moves::{Moves, Verdict};
    pub use crate::oracle::{Oracle, Realised, Validity};
    pub use crate::order::{Cursor, Order};
    pub use crate::outline::{Collision, Entry, Nesting, Outline, Outlines, Own, Phase, Standing};
    pub use crate::resolution::{Binding, Candidates, LostReason, Query, Rebind, Resolution};
    pub use crate::schema::{Dependence, EdgeKind, Fact, Kind, Record, Resolved, Schema, Tier};
    pub use crate::table::{Edge, Key, Row, Table};
}
