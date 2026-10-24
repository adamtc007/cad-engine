//! cad-engine: the execution loop of the V&S (Planning and rehearsal).
//!
//! `build` checks the source, lowers it, runs it in the kernel, compares what
//! the kernel reported with what the board predicted, records the kernel's
//! facts for the features the board could not predict, and checks again with
//! those facts, so that what was illegal for want of a fact can now be legal.
//! The outcome is structured: facts, the problems found, the words legal at
//! the end, and how many builds were settled by the kernel and how many are
//! still unpredicted. The crate root exposes exactly `pub mod api;`.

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

mod assembly;
mod build;
mod cache;
mod candidates;
mod conformance;
mod deliver;
mod kernel;
mod library;
mod outcome;
mod parts;
mod rehearse;

pub mod api {
    pub use crate::assembly::check_design;
    pub use crate::build::{build, build_file, build_file_with, build_file_within, build_with};
    pub use crate::candidates::Candidate;
    pub use crate::conformance::{
        ConformanceFacts, FactDifferenceFacts, conformance_facts, differences, normalised_document,
        read_facts,
    };
    pub use crate::deliver::{export, render};
    pub use crate::kernel::{Headless, Kernel, Persistent};
    pub use crate::outcome::{
        AssemblyDofFacts, AssemblyFacts, BalloonFacts, BudgetFacts, ChoiceFacts, DimensionFacts,
        Executor, ExportFacts, Failure, FeatureFacts, ForkFacts, InstanceDofFacts, InstanceFacts,
        InterfaceFacts, InterferenceFacts, KernelFacts, LivenessFacts, MateFacts, Move, Outcome,
        RehearsalFacts, RenderFacts, SketchDof, Source, Status, SubstrateFacts, dimensions,
        interfaces,
    };
}
