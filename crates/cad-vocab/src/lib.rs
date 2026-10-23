//! cad-vocab: the lexicon, the reader and the checker.
//!
//! The words of the language are atoms of a `dsl-ast` AtomBag, each with a
//! signature, a gloss and an example. The reader turns concatenative source
//! into a word stream with spans; the checker executes it symbolically against
//! a cad-board Board, so every word's contract and every stack effect is
//! verified before anything is lowered. No lowering, no MCP, no kernel here.
//! The crate root exposes exactly `pub mod api;`.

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

mod check;
mod choice;
mod geom;
mod lexicon;
mod pack;
mod problem;
mod program;
mod reader;
mod types;

pub mod api {
    pub use crate::check::{
        Choose, ErroredSketch, Known, Offers, Oracle, PartFile, Parts, QUERY_CODE, QueryItem,
        Report, Views, check, check_assembly, check_assembly_drawn, check_chosen, check_resolved,
        check_with,
    };
    pub use crate::geom::{Misplaced, Profile, ProfileKind, Seg};
    pub use crate::lexicon::{Lexicon, LexiconError, Select, Vocab};
    pub use crate::problem::{Missing, NamedWhy, Problem, ProblemKind};
    pub use crate::program::{
        Axis, DatumItem, FeatureItem, Item, PatternItem, PatternKind, Program, SketchItem,
    };
    pub use crate::reader::{Read, StackComment, Token, TokenKind, read};
    pub use crate::types::{Literal, Loc, Plane, Ty};
}
