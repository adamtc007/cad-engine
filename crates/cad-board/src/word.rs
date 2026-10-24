//! The words the board rules on, and why one is refused at a cursor
//! (`Moves::verdict`; split from the board, rule 14 clusters).

use crate::board::NodeId;
use crate::delta::Gap;
use crate::kinds::FeatureKind;
use crate::reference::LostReason;
use crate::select::RefId;

/// The words the board rules on: every word of the lexicon that puts a node
/// on the board or records on one, each with its precondition over the
/// board (`Moves::verdict`). The words that only make a value the stack
/// holds (a plane, a point, a profile in the sketch being drawn, a
/// terminator) are ruled by their signature alone: there is nothing on the
/// board for them to need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Sketch,
    Pad,
    Pocket,
    Fillet,
    Chamfer,
    Pattern,
    TopOf,
    BottomOf,
    SidesOf,
    FrontOf,
    BackOf,
    LeftOf,
    RightOf,
    WallsOf,
    Around,
    EdgesOf,
    Vertical,
    Horizontal,
    CentreOf,
    AxisThrough,
    PlaneAt,
    MidPlane,
    Expose,
    Sheet,
    View,
    Views,
    SectionView,
    Dimension,
    Export,
    Tbd,
    Part,
    Instance,
    Place,
    Interface,
    Mate,
    Ground,
    Bom,
    Assembly,
    Balloon,
    BomTable,
    Revolve,
    Groove,
    FaceOf,
    FacesOf,
    RidgesOf,
    Between,
    Nearest,
    Largest,
    Smallest,
    From,
    FilletOf,
    FloorOf,
    Union,
    Blank,
    Fuse,
    Cut,
    Common,
    Import,
    Cylinders,
    Planes,
    OfDiameter,
    Adopt,
}

impl Word {
    pub(crate) const ALL: [Word; 62] = [
        Word::Sketch,
        Word::Pad,
        Word::Pocket,
        Word::Fillet,
        Word::Chamfer,
        Word::Pattern,
        Word::TopOf,
        Word::BottomOf,
        Word::SidesOf,
        Word::FrontOf,
        Word::BackOf,
        Word::LeftOf,
        Word::RightOf,
        Word::WallsOf,
        Word::Around,
        Word::EdgesOf,
        Word::Vertical,
        Word::Horizontal,
        Word::CentreOf,
        Word::AxisThrough,
        Word::PlaneAt,
        Word::MidPlane,
        Word::Expose,
        Word::Sheet,
        Word::View,
        Word::Views,
        Word::SectionView,
        Word::Dimension,
        Word::Export,
        Word::Tbd,
        Word::Part,
        Word::Instance,
        Word::Place,
        Word::Interface,
        Word::Mate,
        Word::Ground,
        Word::Bom,
        Word::Assembly,
        Word::Balloon,
        Word::BomTable,
        Word::Revolve,
        Word::Groove,
        Word::FaceOf,
        Word::FacesOf,
        Word::RidgesOf,
        Word::Between,
        Word::Nearest,
        Word::Largest,
        Word::Smallest,
        Word::From,
        Word::FilletOf,
        Word::FloorOf,
        Word::Union,
        Word::Blank,
        Word::Fuse,
        Word::Cut,
        Word::Common,
        Word::Import,
        Word::Cylinders,
        Word::Planes,
        Word::OfDiameter,
        Word::Adopt,
    ];

    pub fn gloss(self) -> &'static str {
        match self {
            Word::Sketch => "draw a profile on a frame",
            Word::Pad => "raise a solid from a profile",
            Word::Pocket => "cut a profile into the solid",
            Word::Fillet => "round the referenced edges of the solid",
            Word::Chamfer => "bevel the referenced edges of the solid",
            Word::Pattern => "repeat a feature of the solid",
            Word::TopOf => "name the far face of a sweep",
            Word::BottomOf => "name the face a sweep starts from",
            Word::SidesOf => "name the walls of a sweep",
            Word::FrontOf => "name the face of a sweep that faces the front",
            Word::BackOf => "name the face of a sweep that faces the back",
            Word::LeftOf => "name the face of a sweep that faces left",
            Word::RightOf => "name the face of a sweep that faces right",
            Word::WallsOf => "name the walls a cut leaves",
            Word::Around => "name the rim a cut leaves",
            Word::EdgesOf => "name the edges of the faces referenced",
            Word::Vertical => "keep the edges along the build direction",
            Word::Horizontal => "keep the edges across the build direction",
            Word::CentreOf => "place a point at a face's centre",
            Word::AxisThrough => "make a datum axis through a point",
            Word::PlaneAt => "make a datum plane off a face",
            Word::MidPlane => "make a datum plane midway between two faces",
            Word::Expose => "offer a mating site of the part",
            Word::Sheet => "start a drawing sheet",
            Word::View => "draw a view of the solid on a sheet",
            Word::Views => "draw a projection group of the solid on a sheet",
            Word::SectionView => "draw a section cut from a view",
            Word::Dimension => "dimension what a view shows",
            Word::Export => "write a sheet or the solid to a file",
            Word::Tbd => "declare a placeholder part by its interfaces",
            Word::Part => "bring in a part made in its own file",
            Word::Instance => "place an instance of a part",
            Word::Place => "say where an instance is",
            Word::Interface => "name an interface of an instance's part",
            Word::Mate => "join two instances at an interface of each",
            Word::Ground => "fix an instance where it is",
            Word::Bom => "list the instances by part",
            Word::Assembly => "take the assembly the file makes, to draw",
            Word::Balloon => "label an instance's item in a view of the assembly",
            Word::BomTable => "draw the bill of materials on a sheet",
            Word::Revolve => "turn a profile about an axis into a solid",
            Word::Groove => "turn a profile about an axis and cut it away",
            Word::FaceOf => "name the one face swept from an element",
            Word::FacesOf => "name the faces swept from an element or a set",
            Word::RidgesOf => "name the edges where faces of a set meet",
            Word::Between => "name the edges where two sets of faces meet",
            Word::Nearest => "pick the face of a set nearest an end or a datum",
            Word::Largest => "pick the largest face of a set",
            Word::Smallest => "pick the smallest face of a set",
            Word::From => "pick the nth face of a set counting from an end",
            Word::FilletOf => "name the faces a fillet or a chamfer made",
            Word::FloorOf => "name the floor of a blind cut",
            Word::Union => "join two sets of faces into one site",
            Word::Blank => "raise a solid of its own from a profile, on nothing",
            Word::Fuse => "make two solids one",
            Word::Cut => "take one solid away from another",
            Word::Common => "keep what two solids have in common",
            Word::Import => "bring in a solid read from a file, a body of its own",
            Word::Cylinders => "keep the cylinders of a set of faces",
            Word::Planes => "keep the planes of a set of faces",
            Word::OfDiameter => "keep the cylinders of a set of a diameter",
            Word::Adopt => "name faces of an imported solid",
        }
    }

    /// The feature a word of the feature layer makes, if it makes one.
    pub(crate) fn makes(self) -> Option<FeatureKind> {
        [
            (Word::Pad, FeatureKind::Pad),
            (Word::Pocket, FeatureKind::Pocket),
            (Word::Fillet, FeatureKind::Fillet),
            (Word::Chamfer, FeatureKind::Chamfer),
            (Word::Pattern, FeatureKind::Pattern),
            (Word::Revolve, FeatureKind::Revolve),
            (Word::Groove, FeatureKind::Groove),
        ]
        .into_iter()
        .find_map(|(w, k)| (w == self).then_some(k))
    }

    /// The lexicon's word for it (`linear` and `polar` are both `pattern`).
    pub fn name(self) -> &'static str {
        match self {
            Word::Sketch => "sketch",
            Word::Pad => "pad",
            Word::Pocket => "pocket",
            Word::Fillet => "fillet",
            Word::Chamfer => "chamfer",
            Word::Pattern => "pattern",
            Word::TopOf => "top-of",
            Word::BottomOf => "bottom-of",
            Word::SidesOf => "sides-of",
            Word::FrontOf => "front-of",
            Word::BackOf => "back-of",
            Word::LeftOf => "left-of",
            Word::RightOf => "right-of",
            Word::WallsOf => "walls-of",
            Word::Around => "around",
            Word::EdgesOf => "edges-of",
            Word::Vertical => "vertical",
            Word::Horizontal => "horizontal",
            Word::CentreOf => "centre-of",
            Word::AxisThrough => "axis-through",
            Word::PlaneAt => "plane-at",
            Word::MidPlane => "mid-plane",
            Word::Expose => "expose",
            Word::Sheet => "sheet",
            Word::View => "view",
            Word::Views => "views",
            Word::SectionView => "section-view",
            Word::Dimension => "dimension",
            Word::Export => "export",
            Word::Tbd => "tbd",
            Word::Part => "part",
            Word::Instance => "instance",
            Word::Place => "place",
            Word::Interface => "interface",
            Word::Mate => "mate",
            Word::Ground => "ground",
            Word::Bom => "bom",
            Word::Assembly => "assembly",
            Word::Balloon => "balloon",
            Word::BomTable => "bom-table",
            Word::Revolve => "revolve",
            Word::Groove => "groove",
            Word::FaceOf => "face-of",
            Word::FacesOf => "faces-of",
            Word::RidgesOf => "ridges-of",
            Word::Between => "between",
            Word::Nearest => "nearest",
            Word::Largest => "largest",
            Word::Smallest => "smallest",
            Word::From => "from",
            Word::FilletOf => "fillet-of",
            Word::FloorOf => "floor-of",
            Word::Union => "union",
            Word::Blank => "blank",
            Word::Fuse => "fuse",
            Word::Cut => "cut",
            Word::Common => "common",
            Word::Import => "import",
            Word::Cylinders => "cylinders",
            Word::Planes => "planes",
            Word::OfDiameter => "of-diameter",
            Word::Adopt => "adopt",
        }
    }
}

/// Why a word's precondition fails at a cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// No fully constrained sketch is waiting to be used.
    NoFreeProfile,
    /// The body has no single built solid at the cursor.
    NoSolid,
    /// The base feature's result could not be predicted, so there is no solid
    /// to act on until the kernel is asked: the gap, never `NoSolid`.
    Unpredicted(Gap),
    /// No sweep at the cursor has the face the word names.
    NoFace,
    /// No cut at the cursor leaves the walls or the rim the word names.
    NoCut,
    /// There is no sheet to draw on.
    NoSheet,
    /// There is no view to cut, dimension or label.
    NoView,
    /// There is no part to place an instance of.
    NoPart,
    /// There is no instance, or not the two a mate joins.
    NoInstance,
    /// There is no bill of materials to draw or label from.
    NoBom,
    /// An assembly has one bill of materials, and it is written already.
    OneBom,
    /// The last feature is not one that can be repeated (a pocket, or a
    /// pattern of one).
    NothingToRepeat,
    /// A reference this word consumes resolved to several candidates.
    ReferenceAmbiguous(RefId),
    /// A reference this word consumes no longer resolves.
    ReferenceLost(RefId, LostReason),
}

/// A word's contract at a cursor: legal, with the nodes whose state the
/// verdict depends on, or illegal and why.
pub type Verdict = board_core::api::Verdict<Why, NodeId>;
