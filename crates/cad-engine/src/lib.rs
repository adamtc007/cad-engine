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
mod library;
mod options;
mod outcome;
mod parts;
mod realise;
mod rehearse;
mod support;
mod variant;

pub mod api {
    //! The engine's surface, grouped (AGENTS rule 14, clusters): building a
    //! design, what a build answers, and conformance.

    /// Checking and building a design, on a kernel, and what is exported
    /// or rendered from it.
    pub mod build {
        pub use crate::assembly::{check_design, check_design_on};
        pub use crate::build::{
            brief_delta, brief_list, build, build_file_kept, build_file_with, build_with,
        };
        #[cfg(feature = "test-fixtures")]
        pub use crate::build::{build_file, build_file_from_step, build_file_within};
        pub use crate::deliver::{export, render};
        pub use cad_document::api::kernel::Kernel;
        pub use cad_freecad::api::{Headless, Persistent};
    }

    /// What a build answers: the outcome and its facts records.
    pub mod outcome {
        pub use crate::candidates::Candidate;
        pub use crate::outcome::{
            AssemblyDofFacts, AssemblyFacts, BalloonFacts, BudgetFacts, ChoiceFacts,
            DimensionFacts, Executor, ExportFacts, Failure, FeatureFacts, ForkFacts,
            InstanceDofFacts, InstanceFacts, InterfaceFacts, InterferenceFacts, KernelFacts,
            LivenessFacts, MateFacts, Move, Outcome, RealisedFacts, RehearsalFacts, RenderFacts,
            SketchDof, Source, Status, StepRecord, SubstrateFacts, TableFacts, TravelFacts,
            Verdict, VerdictFacts,
        };
    }

    /// An example's facts as conformance records them, and how two records
    /// differ.
    pub mod conformance {
        pub use crate::conformance::{
            ConformanceFacts, FactDifferenceFacts, conformance_facts, conformance_facts_on,
            corpus_designs, differences, fusion_corpus_replaced, fusion_record,
            normalised_document, read_facts,
        };
    }
}
