//! cad-mcp: the language server of the V&S (MCP interface for Zed).
//!
//! Six tools, none of which writes a source file: `vocabulary` serves the
//! lexicon, `check` reports diagnostics and per-sketch DoF, `build` runs the
//! execution loop and returns the outcome as JSON, `interfaces` lists what the
//! part offers, `queries` lists the holes in the design (Law 12), and
//! `legal_moves` names the words the board allows at a cursor, and inside a
//! hole the words that would fill it. The crate root exposes exactly
//! `pub mod api;`.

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

mod answer;
mod server;
mod transport;

pub mod api {
    pub use crate::server::{CadServer, inspect_cli};
    pub use crate::transport::stdio_transport;
}
