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
    PlaneAt,
    MidPlane,
    Expose,
    Sheet,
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
    Between,
    Nearest,
    Largest,
    Smallest,
    From,
    FloorOf,
    Union,
    Import,
    Cylinders,
    Planes,
    OfDiameter,
    Adopt,
}

impl Word {
    pub(crate) const ALL: [Word; 54] = [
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
        Word::PlaneAt,
        Word::MidPlane,
        Word::Expose,
        Word::Sheet,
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
        Word::Between,
        Word::Nearest,
        Word::Largest,
        Word::Smallest,
        Word::From,
        Word::FloorOf,
        Word::Union,
        Word::Import,
        Word::Cylinders,
        Word::Planes,
        Word::OfDiameter,
        Word::Adopt,
    ];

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
            Word::PlaneAt => "plane-at",
            Word::MidPlane => "mid-plane",
            Word::Expose => "expose",
            Word::Sheet => "sheet",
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
            Word::Between => "between",
            Word::Nearest => "nearest",
            Word::Smallest => "smallest",
            Word::From => "from",
            Word::Largest => "largest",
            Word::FloorOf => "floor-of",
            Word::Union => "union",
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
