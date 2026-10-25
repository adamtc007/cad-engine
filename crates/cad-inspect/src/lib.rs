//! cad-inspect: a STEP file read as a snapshot (V&S "Snapshot and intent"),
//! the realised tier's second fact source beside the kernel's own report,
//! and the reader for any kernel that exports STEP. It parses ISO 10303-21,
//! resolves the boundary representation the AP214/AP242 geometry and
//! topology entities carry, and says what the solid is: topology counts and
//! genus, each face's kind and parameters, the bounding box, the volume
//! where every face can be integrated exactly ("unmeasured" otherwise, never
//! a guess), and each face's identity by the content of its geometry. It
//! names no kernel and runs none. The crate root exposes exactly `pub mod api;`.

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

mod brep;
mod inspect;
mod measure;
mod part21;

pub mod api {
    //! What a STEP file says of its solid, and why it cannot be read.
    pub use crate::inspect::{
        CountFacts, FaceFacts, FaceKind, InspectError, InspectFacts, inspect, inspect_solids,
    };
}
