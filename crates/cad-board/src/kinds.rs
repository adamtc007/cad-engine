//! Element kinds for the layers of the board (V&S: The board; CAD fundamentals).
//!
//! Every enum here is closed: a new kind is a new variant, and every `match`
//! over it must name it (wildcard arms are denied workspace-wide). Interface
//! kinds live with the interfaces, mate kinds with the assembly ledger.

/// The board's layers, bottom up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    Quantities,
    Geometry,
    Topology,
    Datums,
    Sketch,
    Feature,
    Body,
    /// Layer 7: the named mating sites a part exposes.
    Interface,
    /// Layer 8: instances, placements, mates.
    Assembly,
    /// Layer 9: sheets, views, sections, dimensions, tolerances.
    Drawing,
}

/// Which tier of state a layer's nodes live in (V&S: three tiers of state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Declared and exact.
    Intent,
    /// Computed by the kernel or solver.
    Realised,
    /// Both: intent geometry (sketch lines, datum frames) and realised geometry (face surfaces).
    Both,
    /// Declared, then solved to realised (sketches by their solver,
    /// assemblies by the mate solver).
    IntentSolved,
    /// Declared, and resolved to realised topology through a reference
    /// (interfaces).
    IntentResolved,
    /// Declared, with realised facts read back beside it (drawings: the
    /// edges a view shows, the value a dimension shows).
    IntentRealised,
}

impl Layer {
    pub const ALL: [Layer; 10] = [
        Layer::Quantities,
        Layer::Geometry,
        Layer::Topology,
        Layer::Datums,
        Layer::Sketch,
        Layer::Feature,
        Layer::Body,
        Layer::Interface,
        Layer::Assembly,
        Layer::Drawing,
    ];

    /// The layer number in the V&S board table.
    pub fn number(self) -> u8 {
        match self {
            Layer::Quantities => 0,
            Layer::Geometry => 1,
            Layer::Topology => 2,
            Layer::Datums => 3,
            Layer::Sketch => 4,
            Layer::Feature => 5,
            Layer::Body => 6,
            Layer::Interface => 7,
            Layer::Assembly => 8,
            Layer::Drawing => 9,
        }
    }

    pub fn tier(self) -> Tier {
        match self {
            Layer::Quantities | Layer::Datums | Layer::Feature | Layer::Body => Tier::Intent,
            Layer::Geometry => Tier::Both,
            Layer::Topology => Tier::Realised,
            Layer::Sketch | Layer::Assembly => Tier::IntentSolved,
            Layer::Interface => Tier::IntentResolved,
            // declared, then what the kernel draws and measures is read back
            Layer::Drawing => Tier::IntentRealised,
        }
    }
}

/// Layer 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuantityKind {
    Length,
    Angle,
    Ratio,
    Parameter,
    Expression,
}

impl QuantityKind {
    pub const ALL: [QuantityKind; 5] = [
        QuantityKind::Length,
        QuantityKind::Angle,
        QuantityKind::Ratio,
        QuantityKind::Parameter,
        QuantityKind::Expression,
    ];
}

/// Layer 1, placement elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacementKind {
    Point,
    Direction,
    Axis,
    Frame,
}

impl PlacementKind {
    pub const ALL: [PlacementKind; 4] = [
        PlacementKind::Point,
        PlacementKind::Direction,
        PlacementKind::Axis,
        PlacementKind::Frame,
    ];
}

/// Layer 1, curves (projected from ISO 10303-42 / OCCT `Geom`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CurveKind {
    Line,
    Circle,
    Ellipse,
    Parabola,
    Hyperbola,
    BSpline,
}

impl CurveKind {
    pub const ALL: [CurveKind; 6] = [
        CurveKind::Line,
        CurveKind::Circle,
        CurveKind::Ellipse,
        CurveKind::Parabola,
        CurveKind::Hyperbola,
        CurveKind::BSpline,
    ];
}

/// Layer 1, surfaces (projected from ISO 10303-42 / OCCT `Geom`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceKind {
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Torus,
    Swept,
    BSpline,
}

impl SurfaceKind {
    pub const ALL: [SurfaceKind; 7] = [
        SurfaceKind::Plane,
        SurfaceKind::Cylinder,
        SurfaceKind::Cone,
        SurfaceKind::Sphere,
        SurfaceKind::Torus,
        SurfaceKind::Swept,
        SurfaceKind::BSpline,
    ];
}

/// Layer 2 (projected from ISO 10303-42 / OCCT `TopoDS`). Realised only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TopologyKind {
    Vertex,
    Edge,
    Wire,
    Face,
    Shell,
    Solid,
    /// A container, not an element: it carries no Euler count of its own.
    Compound,
}

impl TopologyKind {
    pub const ALL: [TopologyKind; 7] = [
        TopologyKind::Vertex,
        TopologyKind::Edge,
        TopologyKind::Wire,
        TopologyKind::Face,
        TopologyKind::Shell,
        TopologyKind::Solid,
        TopologyKind::Compound,
    ];

    /// The six element kinds of the periodic table; `Compound` is not one.
    pub fn is_element(self) -> bool {
        match self {
            TopologyKind::Vertex
            | TopologyKind::Edge
            | TopologyKind::Wire
            | TopologyKind::Face
            | TopologyKind::Shell
            | TopologyKind::Solid => true,
            TopologyKind::Compound => false,
        }
    }
}

/// Layer 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DatumKind {
    Origin,
    Plane,
    Axis,
    CoordinateSystem,
}

impl DatumKind {
    pub const ALL: [DatumKind; 4] = [
        DatumKind::Origin,
        DatumKind::Plane,
        DatumKind::Axis,
        DatumKind::CoordinateSystem,
    ];
}

/// Layer 4, sketch geometry. DoF per kind is in the board's DoF table (`dof.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SketchGeometryKind {
    Point,
    Line,
    Circle,
    Arc,
    Ellipse,
    Spline,
}

impl SketchGeometryKind {
    pub const ALL: [SketchGeometryKind; 6] = [
        SketchGeometryKind::Point,
        SketchGeometryKind::Line,
        SketchGeometryKind::Circle,
        SketchGeometryKind::Arc,
        SketchGeometryKind::Ellipse,
        SketchGeometryKind::Spline,
    ];
}

/// Layer 4, sketch constraints. DoF removed per kind is in the board's DoF table (`dof.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConstraintKind {
    /// Two points made one.
    Coincident,
    /// A point held on a curve.
    PointOnObject,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    /// Curve-to-curve tangency (not endpoint-to-endpoint, which is coincident plus tangent).
    Tangent,
    Equal,
    /// Two points symmetric about a line or a point.
    Symmetric,
    /// A point pinned in place (both coordinates), e.g. to the sketch origin.
    Lock,
    Distance,
    DistanceX,
    DistanceY,
    Radius,
    Diameter,
    Angle,
}

impl ConstraintKind {
    pub const ALL: [ConstraintKind; 16] = [
        ConstraintKind::Coincident,
        ConstraintKind::PointOnObject,
        ConstraintKind::Horizontal,
        ConstraintKind::Vertical,
        ConstraintKind::Parallel,
        ConstraintKind::Perpendicular,
        ConstraintKind::Tangent,
        ConstraintKind::Equal,
        ConstraintKind::Symmetric,
        ConstraintKind::Lock,
        ConstraintKind::Distance,
        ConstraintKind::DistanceX,
        ConstraintKind::DistanceY,
        ConstraintKind::Radius,
        ConstraintKind::Diameter,
        ConstraintKind::Angle,
    ];
}

/// Layer 5. The open set of compounds, closed per tranche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeatureKind {
    Pad,
    Pocket,
    Revolve,
    /// A revolve that cuts: a profile turned about an axis and taken away
    /// (T4.2: the thread relief).
    Groove,
    Loft,
    Sweep,
    Hole,
    Fillet,
    Chamfer,
    Pattern,
    Mirror,
    /// A solid operation (T4.3): two solids fused, one cut from the other, or
    /// what they have in common; outside any body's history, the history
    /// going on from its result.
    Boolean,
    /// A solid read from a file (T4.3: a STEP), with no history: a body of
    /// its own, its faces named only by adoption.
    Import,
}

/// The four reactions every feature reduces to (Shah and Mäntylä 1995).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reaction {
    SweepProfile,
    BooleanWithBase,
    LocalOperation,
    Transform,
}

/// A number a reaction is made with, by the kind of value it is (as a query
/// names what it waits on: a length, a diameter, a count).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Number {
    Length,
    Diameter,
    Count,
}

impl Number {
    pub const ALL: [Number; 3] = [Number::Length, Number::Diameter, Number::Count];

    /// The number a query of this kind waits on, if it is one.
    pub fn of_kind(kind: &str) -> Option<Number> {
        match kind {
            "length" => Some(Number::Length),
            "diameter" => Some(Number::Diameter),
            "count" => Some(Number::Count),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Number::Length => "length",
            Number::Diameter => "diameter",
            Number::Count => "count",
        }
    }
}

impl Reaction {
    pub const ALL: [Reaction; 4] = [
        Reaction::SweepProfile,
        Reaction::BooleanWithBase,
        Reaction::LocalOperation,
        Reaction::Transform,
    ];

    /// Whether the reaction's delta depends on a number it is made with
    /// (cad-ref-004 ruling 2), within the shape class its word sets out: a
    /// sweep's length or a cut's depth, a profile's diameter, a fillet's
    /// radius or a chamfer's size change no count while a through hole stays
    /// strictly inside, a blind cut short of the far face, a dress-up's edges
    /// apart; a transform's count is the number of copies.
    pub fn depends_on(self, n: Number) -> bool {
        match self {
            Reaction::Transform => n == Number::Count,
            Reaction::SweepProfile | Reaction::BooleanWithBase | Reaction::LocalOperation => false,
        }
    }
}

impl FeatureKind {
    /// A class the register found undecided at the intent tier (settled or
    /// refuted) in half its steps or more, over three steps or more in two
    /// families or more: `legal_moves` lists it after the decided ones and
    /// rehearsal turns its choice points slowest (REG-D1, cad-core-004,
    /// accepted 2026-10-24 as ordering, not a split budget). The list is
    /// the register's, recomputed at each tranche exit and ruled before it
    /// changes here.
    pub(crate) fn undecided(self) -> bool {
        matches!(self, FeatureKind::Fillet)
    }

    pub const ALL: [FeatureKind; 13] = [
        FeatureKind::Pad,
        FeatureKind::Pocket,
        FeatureKind::Revolve,
        FeatureKind::Groove,
        FeatureKind::Loft,
        FeatureKind::Sweep,
        FeatureKind::Hole,
        FeatureKind::Fillet,
        FeatureKind::Chamfer,
        FeatureKind::Pattern,
        FeatureKind::Mirror,
        FeatureKind::Boolean,
        FeatureKind::Import,
    ];

    /// The reactions a feature is compounded from, in the order they happen.
    pub fn reactions(self) -> &'static [Reaction] {
        use Reaction::*;
        match self {
            FeatureKind::Pad
            | FeatureKind::Pocket
            | FeatureKind::Revolve
            | FeatureKind::Groove
            | FeatureKind::Loft
            | FeatureKind::Sweep
            | FeatureKind::Hole => &[SweepProfile, BooleanWithBase],
            FeatureKind::Fillet | FeatureKind::Chamfer => &[LocalOperation],
            FeatureKind::Pattern | FeatureKind::Mirror => &[Transform, BooleanWithBase],
            FeatureKind::Boolean => &[BooleanWithBase],
            // read, not made: no reaction, the file's counts the kernel's to say
            FeatureKind::Import => &[],
        }
    }

    /// Whether the feature's delta depends on the number: if any of its
    /// reactions' does.
    pub fn depends_on(self, n: Number) -> bool {
        self.reactions().iter().any(|r| r.depends_on(n))
    }
}

/// Layer 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BodyKind {
    /// Ordered feature history yielding one solid.
    Body,
    Material,
}

impl BodyKind {
    pub const ALL: [BodyKind; 2] = [BodyKind::Body, BodyKind::Material];
}

/// Layer 9, the drawing's nodes (V&S board table: sheet, view, section,
/// dimension, tolerance).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawingKind {
    Sheet,
    View,
    Section,
    Dimension,
    Tolerance,
}

impl DrawingKind {
    pub const ALL: [DrawingKind; 5] = [
        DrawingKind::Sheet,
        DrawingKind::View,
        DrawingKind::Section,
        DrawingKind::Dimension,
        DrawingKind::Tolerance,
    ];
}

/// The board's typed edges. An edge's meaning is its kind, never a property name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EdgeKind {
    DependsOn,
    LiesInFrame,
    Bounds,
    UsesGeometry,
    Orientation,
    AttachedTo,
    /// A sketch constraint acting on sketch geometry.
    Constrains,
    ProfileOf,
    BaseOf,
    ReferencesFace,
    ReferencesEdge,
    /// A cut or dress-up crosses, or may cross, an earlier one: their
    /// footprints touch or overlap, or one has none to rule it out.
    Crosses,
    Contains,
    Tip,
    /// A part exposes an interface.
    Exposes,
    /// An instance is an instance of a part.
    InstanceOf,
    /// A mate joins an instance at one of its part's interfaces.
    MatesWith,
    /// A view projects a solid.
    Projects,
    /// A dimension annotates a view.
    Annotates,
    /// A section is cut from a view.
    SectionOf,
    /// A choice point is a choice for a step of the history.
    ChoiceFor,
    /// A balloon identifies an instance by its item in the bill of materials.
    Identifies,
    /// A table draws a bill of materials on a sheet.
    Tabulates,
    /// A solid is the tool of a boolean: what is fused on, cut away or kept
    /// in common with the base (T4.3).
    ToolOf,
}

impl EdgeKind {
    pub const ALL: [EdgeKind; 24] = [
        EdgeKind::DependsOn,
        EdgeKind::LiesInFrame,
        EdgeKind::Bounds,
        EdgeKind::UsesGeometry,
        EdgeKind::Orientation,
        EdgeKind::AttachedTo,
        EdgeKind::Constrains,
        EdgeKind::ProfileOf,
        EdgeKind::BaseOf,
        EdgeKind::ReferencesFace,
        EdgeKind::ReferencesEdge,
        EdgeKind::Crosses,
        EdgeKind::Contains,
        EdgeKind::Tip,
        EdgeKind::Exposes,
        EdgeKind::InstanceOf,
        EdgeKind::MatesWith,
        EdgeKind::Projects,
        EdgeKind::Annotates,
        EdgeKind::SectionOf,
        EdgeKind::ChoiceFor,
        EdgeKind::Identifies,
        EdgeKind::Tabulates,
        EdgeKind::ToolOf,
    ];

    /// The layer whose table row declares the edge.
    pub fn layer(self) -> Layer {
        match self {
            EdgeKind::DependsOn | EdgeKind::ChoiceFor => Layer::Quantities,
            EdgeKind::LiesInFrame => Layer::Geometry,
            EdgeKind::Bounds | EdgeKind::UsesGeometry | EdgeKind::Orientation => Layer::Topology,
            EdgeKind::AttachedTo => Layer::Datums,
            EdgeKind::Constrains => Layer::Sketch,
            EdgeKind::ProfileOf
            | EdgeKind::BaseOf
            | EdgeKind::ReferencesFace
            | EdgeKind::ReferencesEdge
            | EdgeKind::Crosses
            | EdgeKind::ToolOf => Layer::Feature,
            EdgeKind::Contains | EdgeKind::Tip => Layer::Body,
            EdgeKind::Exposes => Layer::Interface,
            EdgeKind::InstanceOf | EdgeKind::MatesWith => Layer::Assembly,
            EdgeKind::Projects
            | EdgeKind::Annotates
            | EdgeKind::SectionOf
            | EdgeKind::Identifies
            | EdgeKind::Tabulates => Layer::Drawing,
        }
    }

    /// Edges that cross from the intent tier into realised topology (the bridge).
    pub fn crosses_tiers(self) -> bool {
        match self {
            EdgeKind::ReferencesFace | EdgeKind::ReferencesEdge => true,
            EdgeKind::DependsOn
            | EdgeKind::LiesInFrame
            | EdgeKind::Bounds
            | EdgeKind::UsesGeometry
            | EdgeKind::Orientation
            | EdgeKind::AttachedTo
            | EdgeKind::Constrains
            | EdgeKind::ProfileOf
            | EdgeKind::BaseOf
            | EdgeKind::Crosses
            | EdgeKind::Contains
            | EdgeKind::Tip
            | EdgeKind::Exposes
            | EdgeKind::InstanceOf
            | EdgeKind::MatesWith
            | EdgeKind::Projects
            | EdgeKind::Annotates
            | EdgeKind::SectionOf
            | EdgeKind::ChoiceFor
            | EdgeKind::Identifies
            | EdgeKind::Tabulates
            | EdgeKind::ToolOf => false,
        }
    }
}

/// The board core's edge kinds for CAD: which carry dependence, and which
/// way. A sketch is the profile of the feature that rests on it; a node rests
/// on what it references, on what it depends on (a pattern's source, the pad
/// a cut is blind into, a value carried past a query), on the cuts it
/// crosses, and on what it is attached to (a sketch on a datum rests on the
/// datum, the datum on the face it was made from: cad-core-001 ruling 7).
/// The base a feature is built on is the order, not a dependence.
impl board_core::api::EdgeKind for EdgeKind {
    const ALL: &'static [EdgeKind] = &EdgeKind::ALL;

    fn carries_dependence(self) -> Option<board_core::api::Dependence> {
        use board_core::api::Dependence;
        match self {
            EdgeKind::ProfileOf | EdgeKind::ToolOf => Some(Dependence::ToOnFrom),
            EdgeKind::DependsOn
            | EdgeKind::ReferencesFace
            | EdgeKind::ReferencesEdge
            | EdgeKind::Crosses
            | EdgeKind::AttachedTo => Some(Dependence::FromOnTo),
            EdgeKind::LiesInFrame
            | EdgeKind::Bounds
            | EdgeKind::UsesGeometry
            | EdgeKind::Orientation
            | EdgeKind::Constrains
            | EdgeKind::BaseOf
            | EdgeKind::Contains
            | EdgeKind::Tip
            | EdgeKind::Exposes
            | EdgeKind::InstanceOf
            | EdgeKind::MatesWith
            | EdgeKind::Projects
            | EdgeKind::Annotates
            | EdgeKind::SectionOf
            | EdgeKind::ChoiceFor
            | EdgeKind::Identifies
            | EdgeKind::Tabulates => None,
        }
    }

    /// The taxonomy the outline reads (V&S: The outline): a feature holds
    /// its profile, a part what it exposes, an instance its part; `contains`
    /// is declared for the levels a later layer nests.
    fn nests(self) -> Option<board_core::api::Nesting> {
        use board_core::api::Nesting;
        match self {
            EdgeKind::ProfileOf | EdgeKind::ToolOf => Some(Nesting::ToHoldsFrom),
            EdgeKind::Exposes | EdgeKind::InstanceOf | EdgeKind::Contains => {
                Some(Nesting::FromHoldsTo)
            }
            EdgeKind::DependsOn
            | EdgeKind::ReferencesFace
            | EdgeKind::ReferencesEdge
            | EdgeKind::Crosses
            | EdgeKind::LiesInFrame
            | EdgeKind::Bounds
            | EdgeKind::UsesGeometry
            | EdgeKind::Orientation
            | EdgeKind::AttachedTo
            | EdgeKind::Constrains
            | EdgeKind::BaseOf
            | EdgeKind::Tip
            | EdgeKind::MatesWith
            | EdgeKind::Projects
            | EdgeKind::Annotates
            | EdgeKind::SectionOf
            | EdgeKind::ChoiceFor
            | EdgeKind::Identifies
            | EdgeKind::Tabulates => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn distinct<T: Eq + std::hash::Hash + Copy>(all: &[T]) -> bool {
        all.iter().copied().collect::<HashSet<_>>().len() == all.len()
    }

    #[test]
    fn layers_number_as_the_v_and_s_board_table_with_its_tiers() {
        let numbers: Vec<u8> = Layer::ALL.iter().map(|l| l.number()).collect();
        assert_eq!(numbers, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let tiers: Vec<Tier> = Layer::ALL.iter().map(|l| l.tier()).collect();
        use Tier::*;
        assert_eq!(
            tiers,
            vec![
                Intent,
                Both,
                Realised,
                Intent,
                IntentSolved,
                Intent,
                Intent,
                IntentResolved,
                IntentSolved,
                IntentRealised
            ]
        );
    }

    #[test]
    fn kind_tables_have_no_duplicates() {
        assert!(distinct(&QuantityKind::ALL));
        assert!(distinct(&PlacementKind::ALL));
        assert!(distinct(&CurveKind::ALL));
        assert!(distinct(&SurfaceKind::ALL));
        assert!(distinct(&TopologyKind::ALL));
        assert!(distinct(&DatumKind::ALL));
        assert!(distinct(&SketchGeometryKind::ALL));
        assert!(distinct(&ConstraintKind::ALL));
        assert!(distinct(&FeatureKind::ALL));
        assert!(distinct(&BodyKind::ALL));
        assert!(distinct(&EdgeKind::ALL));
        assert!(distinct(&DrawingKind::ALL));
    }

    /// The periodic table has six topology elements; Compound is a container.
    #[test]
    fn six_topology_elements() {
        let n = TopologyKind::ALL.iter().filter(|k| k.is_element()).count();
        assert_eq!(n, 6);
        assert!(!TopologyKind::Compound.is_element());
    }

    /// ~12 geometry kinds from ISO 10303-42: six curves plus seven surfaces.
    #[test]
    fn iso_10303_42_geometry_subset() {
        assert_eq!(CurveKind::ALL.len() + SurfaceKind::ALL.len(), 13);
    }

    #[test]
    fn every_feature_reduces_to_known_reactions() {
        // every feature made reduces to them; a solid read from a file is
        // not made, and reduces to none (T4.3)
        for k in FeatureKind::ALL {
            assert_eq!(
                k.reactions().is_empty(),
                k == FeatureKind::Import,
                "{k:?}: {:?}",
                k.reactions()
            );
        }
        assert_eq!(
            FeatureKind::Pad.reactions(),
            &[Reaction::SweepProfile, Reaction::BooleanWithBase]
        );
        assert_eq!(FeatureKind::Fillet.reactions(), &[Reaction::LocalOperation]);
    }

    /// Every layer on the board declares at least one edge kind, and only the feature
    /// references cross into realised topology.
    #[test]
    fn edges_cover_every_layer_and_only_references_cross_tiers() {
        let layers: HashSet<Layer> = EdgeKind::ALL.iter().map(|e| e.layer()).collect();
        assert_eq!(layers.len(), Layer::ALL.len());
        let crossing: Vec<EdgeKind> = EdgeKind::ALL
            .iter()
            .copied()
            .filter(|e| e.crosses_tiers())
            .collect();
        assert_eq!(
            crossing,
            vec![EdgeKind::ReferencesFace, EdgeKind::ReferencesEdge]
        );
    }

    #[test]
    fn profile_and_base_edges_belong_to_features() {
        assert_eq!(EdgeKind::ProfileOf.layer(), Layer::Feature);
        assert_eq!(EdgeKind::BaseOf.layer(), Layer::Feature);
    }
}

#[cfg(test)]
mod numbers {
    use super::*;

    /// The declarations of cad-ref-004 ruling 2: a pad's length, a hole's
    /// diameter, a blind depth, a fillet's radius change no delta; a
    /// pattern's count does.
    #[test]
    fn each_reaction_declares_the_numbers_its_delta_depends_on() {
        for k in [FeatureKind::Pad, FeatureKind::Pocket, FeatureKind::Hole] {
            assert!(!k.depends_on(Number::Length), "{k:?}");
            assert!(!k.depends_on(Number::Diameter), "{k:?}");
        }
        for k in [FeatureKind::Fillet, FeatureKind::Chamfer] {
            assert!(!k.depends_on(Number::Length), "{k:?}");
        }
        assert!(FeatureKind::Pattern.depends_on(Number::Count));
        assert!(!FeatureKind::Pattern.depends_on(Number::Length));
        // the catalogue lists every reaction a feature reduces to
        for k in FeatureKind::ALL {
            for r in k.reactions() {
                assert!(Reaction::ALL.contains(r), "{r:?}");
            }
        }
        assert_eq!(
            Reaction::ALL
                .iter()
                .filter(|r| r.depends_on(Number::Count))
                .count(),
            1
        );
        assert_eq!(Number::of_kind("diameter"), Some(Number::Diameter));
        assert_eq!(Number::of_kind("angle"), None);
    }
}
