//! cad-board: the board for mechanical design.
//!
//! Typed nodes carrying state, typed edges carrying meaning, the three ledgers
//! (Euler–Poincaré, sketch DoF, assembly DoF) and the reference result type.
//! Knows no kernel. The crate root exposes exactly `pub mod api;`.
//!
//! T1 entry gate (V&S): element kinds, DoF table, the Euler delta per reaction,
//! the three ledgers and the reference result type exist here and pass
//! red-then-green on the plate before any parser work starts.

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

mod adopt;
mod assembly;
mod balloon;
mod board;
mod bom;
mod choice;
mod datum;
mod delta;
mod dof;
mod drawing;
mod element;
mod expansion;
mod footprint;
mod frame;
mod framing;
mod freedom;
mod interface;
mod iso286;
mod kinds;
mod ledger;
mod mark;
mod mate;
mod nested;
mod operand;
mod outline;
#[cfg(any(test, feature = "test-fixtures"))]
mod plate;
mod reference;
mod rigid;
mod section;
mod select;
mod solve;
mod table;
mod topology;
mod turned;
mod word;

pub mod api {
    //! The board's surface, grouped by layer (AGENTS rule 14, clusters): the
    //! board and its history, the ledgers, the kinds, the kernel's report of
    //! a shape, references and selection, the assembly, the drawing, and the
    //! board core's operations.

    /// The board: its nodes and history, the words it rules on, what an
    /// operation is given, the choice points and the expansions of
    /// definitions.
    pub mod board {
        pub use crate::board::{
            Board, BoardError, Checked, Facts, FeatureState, NodeFact, NodeId, NodeState, PartId,
            SketchState,
        };
        pub use crate::choice::{ChoiceFact, ChoiceId, ChoicePoint, IN_FLIGHT};
        pub use crate::expansion::{Expansion, ExpansionId, Mark};
        pub use crate::operand::{Cut, Dressed, Pattern, TurnAxis};
        pub use crate::table::{Cad, HistoryNode, NodeKind, Reference};
        pub use crate::word::{Verdict, Why, Word};
    }

    /// The three ledgers (Law 9): the Euler delta per reaction, the sketch's
    /// degrees of freedom, the assembly's.
    pub mod ledger {
        pub use crate::delta::{
            Delta, Gap, Operation, ProfileShape, Step, Turned, postcondition, postcondition_on,
        };
        pub use crate::dof::{GeometryDof, MateKind, RIGID_PART_DOF, mate_table};
        pub use crate::ledger::{AssemblyDof, Euler, Ledger, SketchDof, Unsupported};
        /// What a kernel says of itself, from the kernel's document (ruled (i)
        /// on cad-core-075): re-exported here at the path it has always had.
        pub use cad_document::api::kernel::KernelProfile;
    }

    /// The closed kinds every layer is typed by.
    pub mod kinds {
        pub use crate::kinds::{
            BodyKind, ConstraintKind, CurveKind, DatumKind, DrawingKind, EdgeKind, FeatureKind,
            Layer, Number, PlacementKind, QuantityKind, Reaction, SketchGeometryKind, SurfaceKind,
            Tier, TopologyKind,
        };
    }

    /// A shape as the kernel reports it, the sketch elements it is swept
    /// from, the frames on its faces and the footprints of its features.
    pub mod shape {
        pub use crate::element::{ElementGeom, ElementKind, SketchElement};
        pub use crate::footprint::{Footprint, Region};
        pub use crate::frame::{Frame, FrameOrigin, NoFrame, face_frame};
        pub use crate::topology::{
            Curve, EdgeInfo, ElementName, FaceInfo, Origin, Shape, Surface, Swept, Topology, Vec3,
            VertexInfo,
        };
    }

    /// References and their resolution (Law 10), the selectors, datums and
    /// an import's adopted faces.
    pub mod select {
        pub use crate::adopt::{Adopted, AdoptedId};
        pub use crate::datum::{Datum, DatumId};
        pub use crate::reference::{Binding, Candidates, LostReason, Query, Rebind, Resolution};
        pub use crate::select::{
            ElementSet, FaceKind, Near, Orientation, RefExpr, RefId, Side, picks, resolve_at,
            shapes_read,
        };
    }

    /// Parts, instances and their interfaces, the mates and their solve, the
    /// bill of materials.
    pub mod assembly {
        pub use crate::assembly::{
            BoundingBox, CylinderSite, DrivenFacts, Envelope, FrameFacts, FreedomFacts, Instance,
            InstanceFact, InstanceId, InterfaceGeometry, MassFacts, Part, PartFacts, PartInterface,
            PartSource, Placement, PlaneSite, Prediction, SubAssemblyFacts,
        };
        pub use crate::bom::{Bom, BomId, BomItemFacts, TABLE_SCALE};
        /// What a pairing leaves free: the table of causes (cad-core-100).
        pub use crate::freedom::{MateFreedoms, Motion};
        pub use crate::interface::{
            FIT_CLASSES, Fit, Interface, InterfaceId, InterfaceKind, Layout, Mismatch, Thread,
        };
        pub use crate::mate::{FitReport, Mate, MateEnd, MateId, MateRefusal, Mating};
        pub use crate::solve::{Mobility, NECESSARY_NOT_SUFFICIENT, Verification};
    }

    /// Layer 9: sheets, views, dimensions, a reference resolved in a view,
    /// balloons and the bill's table.
    pub mod drawing {
        pub use crate::balloon::{
            BUBBLE_OFFSET, Balloon, BalloonFact, BalloonId, BomTable, BomTableId,
        };
        pub use crate::drawing::dimension::{
            Dimension, DimensionFact, DimensionId, DimensionKind, DimensionSide, Measure,
        };
        pub use crate::drawing::in_view::{
            Curve2, InView, Stub, Unmeasurable, ViewEdge, ViewGeometry, ViewVertex,
            resolve_between, resolve_callout, resolve_in_view,
        };
        pub use crate::drawing::sheet::{
            Export, ExportFormat, ExportId, Exported, OffSheet, Sheet, SheetId, SheetSize,
            TitleBlock,
        };
        pub use crate::drawing::{
            GroupId, GroupSlot, Projection, Section, SectionSide, View, ViewGroup, ViewId,
        };
        pub use crate::mark::{Mark, MarkId, MarkKind};
    }

    /// The board core's operations, order and moves, on the board.
    pub mod core {
        pub use board_core::api::{
            Collision, Cursor, Entry, Handle, Hash, Key, Moves, Ops, Oracle, Order, Outline,
            Outlines, Phase, Realised, Schema, Standing, Validity,
        };
    }

    /// The plate T1.1 built by hand, for the tests of the crates above
    /// (feature `test-fixtures`, enabled only as a dev-dependency).
    #[cfg(any(test, feature = "test-fixtures"))]
    pub mod fixtures {
        pub use crate::plate::{
            HOLE_EULER, PAD_EULER, bore_element, hole_footprint, outline_elements, pad_footprint,
            plate, plate_declared,
        };
    }
}
