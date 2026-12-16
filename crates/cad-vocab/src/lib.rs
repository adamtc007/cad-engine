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

mod brief;
mod check;
mod choice;
mod dressed;
mod geom;
mod lexicon;
mod pack;
mod problem;
mod program;
mod reader;
mod types;

pub mod api {
    //! The vocabulary's surface, grouped (AGENTS rule 14, clusters): reading
    //! source, the lexicon, the checked program, the check, and the brief.

    /// Source read into tokens, and the types and literals it is checked in.
    pub mod read {
        pub use crate::reader::{Read, StackComment, Token, TokenKind, read};
        pub use crate::types::{Literal, Loc, Plane};
    }

    /// The words, their packs and what is served of them.
    pub mod lexicon {
        pub use crate::lexicon::{Lexicon, LexiconError, Select, Vocab};
    }

    /// The program a check makes of the source, and the profiles of its
    /// sketches.
    pub mod program {
        pub use crate::geom::{Misplaced, Profile, ProfileKind, Seg};
        pub use crate::program::{
            Axis, DatumItem, FeatureItem, Item, PatternItem, PatternKind, Program, SketchItem,
        };
    }

    /// The check: its entry points, what it is given and what it reports.
    pub mod check {
        pub use crate::check::{
            Choose, ErroredSketch, Known, Offers, Oracle, PartFile, Parts, QUERY_CODE, QueryItem,
            Report, Views, check, check_assembly, check_assembly_drawn, check_on,
        };
        pub use crate::problem::{Missing, NamedWhy, Problem, ProblemKind};
    }

    /// The check's entries only tests use (feature `test-fixtures`, enabled
    /// only as a dev-dependency; cad-core-084): `check_with` the kernel's
    /// facts, `check_resolved` and an oracle's shapes, `check_chosen` and
    /// the alternatives taken. Each is `check_on` with the rest defaulted.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub mod fixtures {
        pub use crate::check::{check_chosen, check_resolved, check_with};
    }

    /// A design brief (T8.10): its statements and its conceptual level
    /// (T8.8), the tree and its connections, as the check of the design
    /// that brings them in reports them with no kernel; what is printed of
    /// it, the boxes its landings place, what the build realises and
    /// judges, the domain it was made from, and its sheets. Grouped by what
    /// a reader asks (cad-core-084): this module is the brief's only door.
    pub mod brief {
        /// The brief's nouns: its statements, its concept and connections.
        // the group's name is the ruled one (cad-core-082, answer 3); a
        // better name is an open question on cad-core-084
        #[allow(clippy::module_inception)]
        pub mod brief {
            pub use crate::brief::{Bound, Concept, Connection, Holding, Stage, Statement};
        }

        /// The brief as the check prints it, the list alone of what it rests
        /// on, and the delta between the V&S it names and another version.
        pub mod print {
            pub use crate::brief::print::{
                Asking, VsDelta, delta, listed, printed, printed_beside, printed_beside_later,
            };
        }

        /// The boxes the landings place, state by state, and their verdicts.
        pub mod boxes {
            pub use crate::brief::boxes::{Arrangement, Closure, FromBoxes, Required};
        }

        /// What the build realises of the brief, and how it is judged.
        pub mod realise {
            pub use crate::brief::realise::{Judged, Realisation, drawn_under, judged};
        }

        /// The domain a design was made from, beside the design.
        pub mod domain {
            pub use crate::brief::domain::{
                designs_of, domain_delta, later_version, listed_with_designs, nouns, started,
            };
        }

        /// The brief's boxes drawn, one sheet per state and alternative.
        pub mod sheet {
            pub use crate::brief::sheet::sheets;
        }
    }
}
