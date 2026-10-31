//! cad-fusion: the second substrate's transport (T5.3). Fusion is reached
//! through the cad-transport add-in (`substrate/fusion/`), which runs what
//! it is sent in a live Fusion and reports what it printed (Law 3); this
//! crate sends the script, waits, re-sends once if the socket drops, and
//! decodes the reply. A `Fusion` oracle stands behind the board's `Oracle`
//! trait, running what the emitter writes from the lowered document model
//! (T5.4). Fusion is named here only (rule 8, as cad-freecad names
//! FreeCAD). Nothing in check-step or check-item reaches Fusion: its tests
//! that do are ignored, and run by check-exit with `CAD_FUSION=1`. The
//! crate root exposes exactly `pub mod api;`.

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

mod emit;
mod oracle;
mod reply;
mod worker;

pub mod api {
    //! The worker, the add-in's reply, the emitter and the Fusion oracle.
    pub use crate::emit::{
        SHEET_NOT_EMITTED, SheetNotEmitted, Unemittable, body_script, sheets_not_emitted,
    };
    pub use crate::oracle::{Fusion, FusionKernel, Plan, RealiseError};
    pub use crate::reply::{Reply, ScriptError};
    pub use crate::worker::{FusionError, Worker, port_file};
}
