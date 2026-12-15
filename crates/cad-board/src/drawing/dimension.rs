//! Layer 9, drawing: the dimensions that annotate the views, what they
//! measure and on which side they are drawn (split from the drawing, rule 14
//! clusters).

use crate::assembly::InstanceId;
use crate::board::{Board, BoardError};
use crate::kinds::EdgeKind;
use crate::reference::Resolution;
use crate::table::{Fact, Key};
use board_core::api::{Handle, Ops};

use super::*;

/// A dimension on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DimensionId(pub(crate) usize);

/// What a dimension measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DimensionKind {
    /// The true length of one edge, or the distance between two parallel ones.
    Distance,
    /// Across the view, along its x direction.
    DistanceX,
    /// Up the view, along its y direction.
    DistanceY,
    Diameter,
    Radius,
    /// The angle between two lines the view draws, in degrees: two faces
    /// seen edge-on (T6.6, cad-core-013 ruling 1).
    Angle,
    /// A thread's callout: its designation, written across the major
    /// diameter of the one threaded journal or bore it is on (T6.6,
    /// cad-core-014 ruling 2; the helix is not modelled).
    Thread,
}

impl DimensionKind {
    pub const ALL: [DimensionKind; 7] = [
        DimensionKind::Distance,
        DimensionKind::DistanceX,
        DimensionKind::DistanceY,
        DimensionKind::Diameter,
        DimensionKind::Radius,
        DimensionKind::Angle,
        DimensionKind::Thread,
    ];

    pub fn name(self) -> &'static str {
        match self {
            DimensionKind::Distance => "distance",
            DimensionKind::DistanceX => "distance-x",
            DimensionKind::DistanceY => "distance-y",
            DimensionKind::Diameter => "diameter",
            DimensionKind::Radius => "radius",
            DimensionKind::Angle => "angle",
            DimensionKind::Thread => "thread",
        }
    }

    pub fn parse(s: &str) -> Option<DimensionKind> {
        DimensionKind::ALL.into_iter().find(|k| k.name() == s)
    }
}

/// Where a dimension between two lines is drawn: at the ends of the lines on
/// that side of the view (ruling 2 on cad-ref-005). Below or above for lines
/// that run up the view, left or right for lines that run across it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DimensionSide {
    Below,
    Above,
    Left,
    Right,
}

impl DimensionSide {
    pub const ALL: [DimensionSide; 4] = [
        DimensionSide::Below,
        DimensionSide::Above,
        DimensionSide::Left,
        DimensionSide::Right,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            DimensionSide::Below => "below",
            DimensionSide::Above => "above",
            DimensionSide::Left => "left",
            DimensionSide::Right => "right",
        }
    }

    pub fn parse(s: &str) -> Option<DimensionSide> {
        DimensionSide::ALL.into_iter().find(|k| k.name() == s)
    }

    /// The view axis the side is an end of (0 across, 1 up), and whether it
    /// is that axis's high end.
    pub(crate) fn end(self) -> (usize, bool) {
        match self {
            DimensionSide::Below => (1, false),
            DimensionSide::Above => (1, true),
            DimensionSide::Left => (0, false),
            DimensionSide::Right => (0, true),
        }
    }

    /// Whether a dimension of `kind` can be drawn on this side: one across
    /// is between lines that run up the view, one up between lines across
    /// it; a true distance, a diameter or a radius depends on the lines; an
    /// angle is drawn where its two lines meet, on no side.
    pub fn suits(self, kind: DimensionKind) -> bool {
        let (axis, _) = self.end();
        match kind {
            DimensionKind::DistanceX => axis == 1,
            DimensionKind::DistanceY => axis == 0,
            DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => true,
            DimensionKind::Angle | DimensionKind::Thread => false,
        }
    }
}

/// How a dimension measures: its kind, and the side it is drawn on if the
/// source names one (default: the lines' ends lowest across the axis they
/// run along, below for lines up the view, left for lines across it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure {
    pub(crate) kind: DimensionKind,
    pub(crate) side: Option<DimensionSide>,
}

impl Measure {
    pub fn new(kind: DimensionKind, side: Option<DimensionSide>) -> Measure {
        Measure { kind, side }
    }
}

impl From<DimensionKind> for Measure {
    fn from(kind: DimensionKind) -> Measure {
        Measure { kind, side: None }
    }
}

/// A dimension: the view it annotates, what it measures, and the reference
/// to the solid's elements it is drawn on.
#[derive(Clone, Debug, PartialEq)]
pub struct Dimension {
    pub(crate) name: String,
    pub(crate) view: ViewId,
    pub(crate) kind: DimensionKind,
    pub(crate) side: Option<DimensionSide>,
    pub(crate) offset: Option<(f64, f64)>,
    /// What it is drawn on: a reference to a solid's elements, or in an
    /// assembly's view, an interface of each of two instances.
    pub(crate) on: DimensionOn,
}

/// What a dimension is drawn on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DimensionOn {
    Reference(crate::select::RefId),
    Interfaces([(InstanceId, String); 2]),
    /// One instance's interface: a thread's callout (T6.6).
    Interface((InstanceId, String)),
}

impl Dimension {
    /// A dimension that `annotates` a view, drawn on what a reference names.
    pub fn new(
        name: impl Into<String>,
        view: ViewId,
        measure: impl Into<Measure>,
        offset: Option<(f64, f64)>,
        reference: crate::select::RefId,
    ) -> Dimension {
        let Measure { kind, side } = measure.into();
        Dimension {
            name: name.into(),
            view,
            kind,
            side,
            offset,
            on: DimensionOn::Reference(reference),
        }
    }

    /// A dimension in a view of the assembly between an interface of each of
    /// two instances (T3.4): the centre distance of two caps' seats.
    pub fn between(
        name: impl Into<String>,
        view: ViewId,
        measure: impl Into<Measure>,
        offset: Option<(f64, f64)>,
        interfaces: [(InstanceId, String); 2],
    ) -> Dimension {
        let Measure { kind, side } = measure.into();
        Dimension {
            name: name.into(),
            view,
            kind,
            side,
            offset,
            on: DimensionOn::Interfaces(interfaces),
        }
    }

    /// A dimension in a view of the assembly on one instance's interface
    /// (T6.6): a thread's callout on the screw's threaded span.
    pub fn on_interface(
        name: impl Into<String>,
        view: ViewId,
        measure: impl Into<Measure>,
        offset: Option<(f64, f64)>,
        interface: (InstanceId, String),
    ) -> Dimension {
        let Measure { kind, side } = measure.into();
        Dimension {
            name: name.into(),
            view,
            kind,
            side,
            offset,
            on: DimensionOn::Interface(interface),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The view the dimension is drawn in (the `annotates` edge).
    pub fn annotates(&self) -> ViewId {
        self.view
    }

    pub fn kind(&self) -> DimensionKind {
        self.kind
    }

    /// The side the source places it on, if it names one.
    pub fn side(&self) -> Option<DimensionSide> {
        self.side
    }

    /// Where the source places its label, if it does: millimetres on the
    /// sheet from the view's centre, x across and y up (default: the kernel's).
    pub fn offset(&self) -> Option<(f64, f64)> {
        self.offset
    }

    pub fn measure(&self) -> Measure {
        Measure {
            kind: self.kind,
            side: self.side,
        }
    }

    /// The reference to a solid's elements it is drawn on; `None` for one
    /// between two instances' interfaces.
    pub fn reference(&self) -> Option<crate::select::RefId> {
        match self.on {
            DimensionOn::Reference(r) => Some(r),
            DimensionOn::Interfaces(_) | DimensionOn::Interface(_) => None,
        }
    }

    /// The two instances' interfaces it is drawn between, in an assembly's
    /// view; `None` for one on a reference.
    pub fn interfaces(&self) -> Option<[(InstanceId, &str); 2]> {
        match &self.on {
            DimensionOn::Interfaces([(a, x), (b, y)]) => Some([(*a, x.as_str()), (*b, y.as_str())]),
            DimensionOn::Reference(_) | DimensionOn::Interface(_) => None,
        }
    }

    /// The one instance's interface it is drawn on, in an assembly's view;
    /// `None` for one on a reference or between two.
    pub fn interface(&self) -> Option<(InstanceId, &str)> {
        match &self.on {
            DimensionOn::Interface((i, n)) => Some((*i, n.as_str())),
            DimensionOn::Reference(_) | DimensionOn::Interfaces(_) => None,
        }
    }
}

/// The drawing on a board: what each view and dimension is, and what the
/// kernel made of them.
/// What is recorded on a dimension after it is made: where it is drawn while
/// it waits on a value (two points of its view), or the value the kernel
/// shows for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DimensionFact {
    Stub([[f64; 2]; 2]),
    Value(f64),
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for DimensionId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::NoSuchDimension(self)
    }
    fn admit(board: &Board, d: &Dimension) -> Result<(), BoardError> {
        if board.get(d.view).is_none() {
            return Err(BoardError::NoSuchView(d.view));
        }
        match &d.on {
            DimensionOn::Reference(r) => {
                board.get(*r).ok_or(BoardError::UnknownReference(*r))?;
            }
            DimensionOn::Interfaces(ends) => {
                for (i, _) in ends {
                    board.get(*i).ok_or(BoardError::UnknownInstance(*i))?;
                }
            }
            DimensionOn::Interface((i, _)) => {
                board.get(*i).ok_or(BoardError::UnknownInstance(*i))?;
            }
        }
        Ok(())
    }
    fn edges(_: &crate::board::Board, d: &Dimension) -> Vec<(EdgeKind, Key)> {
        vec![(EdgeKind::Annotates, d.view.key())]
    }
    fn fact(board: &Board, id: Self, fact: DimensionFact) -> Result<Fact, BoardError> {
        board.dimension_fact(id, fact)
    }
    /// What the reference resolved to in the view: the second resolution
    /// step, view-side. Resolving again elsewhere forgets a value read back.
    fn resolve(
        board: &Board,
        id: Self,
        resolution: &Resolution<InView>,
    ) -> Result<Vec<Fact>, BoardError> {
        Ok(if board.resolution(id) == Some(resolution) {
            Vec::new()
        } else {
            vec![Fact::Measured(None)]
        })
    }
}

impl board_core::api::Handle<crate::table::Cad> for DimensionId {
    type Record = Dimension;
    type Fact = DimensionFact;
    type Resolved = InView;
    crate::table::handle_common!(DimensionId, Dimension, Dimension);
    crate::table::resolves!(InView, InView);
}

impl board_core::api::Node<crate::table::Cad> for Dimension {
    type Id = DimensionId;
}
