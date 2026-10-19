//! cad-mcp: the language server of the V&S (MCP interface for Zed).
//!
//! Four tools, none of which writes a source file: `vocabulary` serves the
//! lexicon, `check` reports diagnostics and per-sketch DoF, `build` runs the
//! execution loop and returns the outcome as JSON, `legal_moves` names the
//! words the board allows at a cursor. The crate root exposes exactly
//! `pub mod api;`.

mod answer;
mod server;

pub mod api {
    pub use crate::server::CadServer;
}
