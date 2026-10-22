//! Layer 9, an assembly drawing's annotations (T3.4): a balloon on an
//! instance in a view of the assembly, naming the instance's item in the bill
//! of materials, and the bill drawn as a table on a sheet.
//!
//! A balloon is placed by the board: its leader's tip on the instance's
//! projected centroid (the centre of the box the board predicts the instance
//! fills, projected into the view about the centre the kernel drew the view
//! about), its bubble up and to the right of it by 20 mm on the sheet, as the
//! drawing office's GUI places one (`QGSPage::createBalloon`). Both are in the
//! view's own coordinates, unscaled, as the kernel holds them. What the kernel
//! reports of it once drawn is read back and held against that: a balloon the
//! kernel has moved is a fact to report, not a balloon to move (Law 6).

use std::convert::Infallible;

use crate::assembly::InstanceId;
use crate::board::{Board, BoardError};
use crate::bom::BomId;
use crate::drawing::{SheetId, ViewGeometry, ViewId};
use crate::kinds::EdgeKind;
use crate::table::{Fact, Handle, Key, Node, Stored, no_facts, stored_common, unresolved};
use crate::topology::{Vec3, dot};

/// How far a balloon's bubble stands from its leader's tip, up and to the
/// right, in mm on the sheet: as the GUI places one.
pub const BUBBLE_OFFSET: f64 = 20.0;

/// How near the kernel's balloon is to the board's, in mm: the report's
/// four places.
const BALLOON_TOL: f64 = 1e-3;

/// A balloon: the view of the assembly it is drawn in, the instance it
/// points at, its item in the bill of materials, where the board placed it
/// (its leader's tip and its bubble, in the view's coordinates) once the view
/// is drawn, and where the kernel reports it, once it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Balloon {
    pub(crate) name: String,
    pub(crate) view: ViewId,
    pub(crate) instance: InstanceId,
    pub(crate) item: u32,
    pub(crate) placed: Option<([f64; 2], [f64; 2])>,
    pub(crate) reported: Option<([f64; 2], [f64; 2])>,
}

impl Balloon {
    /// A balloon in `view` on `instance`, showing `item`.
    pub fn new(name: impl Into<String>, view: ViewId, instance: InstanceId, item: u32) -> Balloon {
        Balloon {
            name: name.into(),
            view,
            instance,
            item,
            placed: None,
            reported: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The view it is drawn in (the `annotates` edge).
    pub fn view(&self) -> ViewId {
        self.view
    }

    /// The instance it points at (the `identifies` edge).
    pub fn instance(&self) -> InstanceId {
        self.instance
    }

    /// The item of the bill of materials it shows.
    pub fn item(&self) -> u32 {
        self.item
    }

    /// Where the board placed it: its leader's tip and its bubble, in the
    /// view's coordinates, once the view is drawn.
    pub fn placed(&self) -> Option<([f64; 2], [f64; 2])> {
        self.placed
    }

    /// Where the kernel reports it, once drawn: its tip and its bubble.
    pub fn reported(&self) -> Option<([f64; 2], [f64; 2])> {
        self.reported
    }
}

/// What is recorded on a balloon: where the board places it, and where the
/// kernel reports it (held against where it was placed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BalloonFact {
    Placed { tip: [f64; 2], bubble: [f64; 2] },
    Reported { tip: [f64; 2], bubble: [f64; 2] },
}

/// A balloon on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BalloonId(pub(crate) usize);

impl Stored for BalloonId {
    stored_common!(BalloonId, Balloon, Balloon, BoardError::UnknownBalloon);
    /// Its view and its instance are on the board.
    fn admit(board: &Board, b: &Balloon) -> Result<(), BoardError> {
        board.get(b.view).ok_or(BoardError::NoSuchView(b.view))?;
        board
            .get(b.instance)
            .ok_or(BoardError::UnknownInstance(b.instance))?;
        Ok(())
    }
    /// A balloon annotates its view and identifies its instance.
    fn edges(b: &Balloon) -> Vec<(EdgeKind, Key)> {
        vec![
            (EdgeKind::Annotates, b.view.key()),
            (EdgeKind::Identifies, b.instance.key()),
        ]
    }
    /// Reported where it was placed, within the report's four places;
    /// anywhere else is refused, naming both.
    fn fact(board: &Board, id: Self, fact: BalloonFact) -> Result<Fact, BoardError> {
        Ok(match fact {
            BalloonFact::Placed { tip, bubble } => Fact::BalloonPlaced(tip, bubble),
            BalloonFact::Reported { tip, bubble } => {
                let placed = board.get(id).and_then(|b| b.placed);
                let near = |a: [f64; 2], b: [f64; 2]| {
                    (a[0] - b[0]).abs() <= BALLOON_TOL && (a[1] - b[1]).abs() <= BALLOON_TOL
                };
                match placed {
                    Some((t, b)) if near(t, tip) && near(b, bubble) => {}
                    other => {
                        return Err(BoardError::BalloonMoved {
                            balloon: id,
                            placed: other,
                            reported: (tip, bubble),
                        });
                    }
                }
                Fact::BalloonReported(tip, bubble)
            }
        })
    }
    unresolved!();
}

impl Handle for BalloonId {
    type Record = Balloon;
    type Fact = BalloonFact;
    type Resolved = Infallible;
}

impl Node for Balloon {
    type Id = BalloonId;
}

/// The bill of materials drawn on a sheet as a table, its centre
/// where the source places it (mm on the sheet from its lower left).
#[derive(Clone, Debug, PartialEq)]
pub struct BomTable {
    pub(crate) name: String,
    pub(crate) sheet: SheetId,
    pub(crate) bom: BomId,
    pub(crate) at: [f64; 2],
}

impl BomTable {
    /// The bill `bom` drawn on `sheet` at `at`.
    pub fn new(name: impl Into<String>, sheet: SheetId, bom: BomId, at: [f64; 2]) -> BomTable {
        BomTable {
            name: name.into(),
            sheet,
            bom,
            at,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sheet(&self) -> SheetId {
        self.sheet
    }

    /// The bill it draws (the `tabulates` edge).
    pub fn bom(&self) -> BomId {
        self.bom
    }

    pub fn at(&self) -> [f64; 2] {
        self.at
    }
}

/// A bill of materials table on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BomTableId(pub(crate) usize);

impl Stored for BomTableId {
    stored_common!(BomTableId, BomTable, BomTable, BoardError::UnknownBomTable);
    /// Its sheet and its bill are on the board.
    fn admit(board: &Board, t: &BomTable) -> Result<(), BoardError> {
        board.get(t.sheet).ok_or(BoardError::NoSuchSheet(t.sheet))?;
        board.get(t.bom).ok_or(BoardError::UnknownBom(t.bom))?;
        Ok(())
    }
    /// A table tabulates its bill.
    fn edges(t: &BomTable) -> Vec<(EdgeKind, Key)> {
        vec![(EdgeKind::Tabulates, t.bom.key())]
    }
    no_facts!();
    unresolved!();
}

impl Handle for BomTableId {
    type Record = BomTable;
    type Fact = Infallible;
    type Resolved = Infallible;
}

impl Node for BomTable {
    type Id = BomTableId;
}

impl Board {
    /// Where a balloon on `instance` in `view` goes, once the kernel has
    /// drawn the view (its `geometry`): its leader's tip on the instance's
    /// projected centroid, the centre of the box the board predicts it fills,
    /// in the view's coordinates about the centre the view is drawn about;
    /// its bubble `BUBBLE_OFFSET` mm on the sheet up and to the right. `None`
    /// where the board predicts no box for the instance (a tbd part with no
    /// envelope).
    pub fn balloon_place(
        &self,
        view: ViewId,
        geometry: &ViewGeometry,
        instance: InstanceId,
    ) -> Option<([f64; 2], [f64; 2])> {
        let v = self.get(view)?;
        let b = self.predict_instance(instance)?.bbox();
        let mid: Vec3 = crate::topology::zip3(b.min, b.max, |lo, hi| (lo + hi) / 2.0);
        let c = geometry.centre();
        let rel = crate::topology::zip3(mid, c, |m, c| m - c);
        let tip = [dot(rel, v.x_direction()), dot(rel, v.y_direction())];
        let off = BUBBLE_OFFSET / v.scale();
        Some((tip, [tip[0] + off, tip[1] + off]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::{Envelope, Part};
    use crate::drawing::{Projection, Sheet, SheetSize, View};

    /// A balloon's tip is on the instance's projected centroid; its bubble
    /// 20 mm up and right on the sheet (40 in the view at 1:2); the kernel's
    /// report is held against them.
    #[test]
    fn a_balloon_is_placed_on_its_instances_centroid_and_held_there() {
        let mut b = Board::new();
        let box_part = b.add_part(Part::tbd("crate", Envelope::boxed(100.0, 80.0, 20.0)));
        let i = b.add_instance("crate-1", box_part).unwrap();
        let sheet = b.add(Sheet::new("drawing", SheetSize::A4)).unwrap();
        let view = b
            .add(View::of_assembly(
                "front",
                sheet,
                Projection::Front,
                0.5,
                [100.0, 100.0],
            ))
            .unwrap();
        // the view drawn about (50, 40, 0): the crate's centre is (50, 40, 10)
        let g = ViewGeometry::new([50.0, 40.0, 0.0], Vec::new(), Vec::new());
        let (tip, bubble) = b.balloon_place(view, &g, i).unwrap();
        assert_eq!(tip, [0.0, 10.0]);
        assert_eq!(bubble, [40.0, 50.0]);
        let id = b.add(Balloon::new("crate-balloon", view, i, 1)).unwrap();
        b.record_fact(id, BalloonFact::Placed { tip, bubble })
            .unwrap();
        assert!(matches!(
            b.record_fact(
                id,
                BalloonFact::Reported {
                    tip,
                    bubble: [41.0, 50.0]
                }
            ),
            Err(BoardError::BalloonMoved { .. })
        ));
        b.record_fact(id, BalloonFact::Reported { tip, bubble })
            .unwrap();
        assert_eq!(b.get(id).unwrap().reported(), Some((tip, bubble)));
    }
}
