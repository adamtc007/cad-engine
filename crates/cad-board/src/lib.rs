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
mod interface;
mod iso286;
mod kinds;
mod ledger;
mod mate;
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

pub mod api {
    pub use crate::adopt::{Adopted, AdoptedId};
    pub use crate::assembly::{
        BoundingBox, CylinderSite, Envelope, Instance, InstanceFact, InstanceId, InterfaceGeometry,
        Part, PartFacts, PartInterface, PartSource, Placement, PlaneSite, Prediction,
        SubAssemblyFacts,
    };
    pub use crate::balloon::{
        BUBBLE_OFFSET, Balloon, BalloonFact, BalloonId, BomTable, BomTableId,
    };
    pub use crate::board::{
        Board, BoardError, Checked, Cut, Facts, FeatureState, Meeting, NodeFact, NodeId, NodeState,
        PartId, Pattern, SketchState, SolidOp, TurnAxis, Verdict, Why, Word,
    };
    pub use crate::bom::{Bom, BomId, BomItemFacts};
    pub use crate::choice::{ChoiceFact, ChoiceId, ChoicePoint, IN_FLIGHT};
    pub use crate::datum::{Datum, DatumId};
    pub use crate::delta::{
        Delta, Gap, KernelProfile, Operation, ProfileShape, Step, Turned, postcondition,
        postcondition_on,
    };
    pub use crate::dof::{
        GeometryDof, MateKind, RIGID_PART_DOF, constraint_table, mate_table, sketch_geometry_table,
    };
    pub use crate::drawing::{
        Curve2, Dimension, DimensionFact, DimensionId, DimensionKind, DimensionSide, Export,
        ExportFormat, ExportId, Exported, GroupId, GroupSlot, InView, Measure, OffSheet,
        Projection, Section, SectionSide, Sheet, SheetId, SheetSize, Stub, TitleBlock,
        Unmeasurable, View, ViewEdge, ViewGeometry, ViewGroup, ViewId, ViewVertex, resolve_between,
        resolve_in_view,
    };
    pub use crate::element::{ElementGeom, ElementKind, SketchElement};
    pub use crate::expansion::{Expansion, ExpansionId, Mark};
    pub use crate::footprint::{Footprint, Region};
    pub use crate::frame::{Frame, FrameOrigin, NoFrame, face_frame};
    pub use crate::interface::{
        FIT_CLASSES, Fit, Interface, InterfaceId, InterfaceKind, Layout, Mismatch,
    };
    pub use crate::kinds::{
        BodyKind, ConstraintKind, CurveKind, DatumKind, DrawingKind, EdgeKind, FeatureKind, Layer,
        Number, PlacementKind, QuantityKind, Reaction, SketchGeometryKind, SurfaceKind, Tier,
        TopologyKind,
    };
    pub use crate::ledger::{AssemblyDof, Euler, Ledger, SketchDof, Unsupported};
    pub use crate::mate::{FitReport, Mate, MateEnd, MateId, MateRefusal, Mating};
    pub use crate::reference::{Binding, Candidates, LostReason, Query, Rebind, Resolution};
    pub use crate::select::{
        ElementSet, FaceKind, Near, Orientation, RefExpr, RefId, Side, picks, resolve, resolve_at,
        shapes_read,
    };
    pub use crate::solve::{Mobility, NECESSARY_NOT_SUFFICIENT, Verification};
    pub use crate::table::{Cad, HistoryNode, NodeKind, Reference};
    pub use crate::topology::{
        Curve, EdgeInfo, ElementName, FaceInfo, Origin, Shape, Surface, Swept, Topology, Vec3,
        VertexInfo,
    };
    /// The board core's operations, order and moves, on the board.
    pub use board_core::api::{
        Collision, Cursor, Entry, Hash, Moves, Ops, Order, Outline, Outlines, Phase, Standing,
    };

    /// The plate T1.1 built by hand, for the tests of the crates above
    /// (feature `test-fixtures`, enabled only as a dev-dependency).
    #[cfg(any(test, feature = "test-fixtures"))]
    pub mod fixtures {
        pub use crate::plate::{
            HOLE_EULER, PAD_EULER, bore_element, hole_footprint, outline_elements, plate,
            plate_declared,
        };
    }
}
