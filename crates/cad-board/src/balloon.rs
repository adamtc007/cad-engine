//! Layer 9, an assembly drawing's annotations (T3.4): a balloon on an
//! instance in a view of the assembly, naming the instance's item in the bill
//! of materials, and the bill drawn as a table on a sheet.
//!
//! A balloon is placed by the board: its leader's tip on a visible edge of
//! the instance in the view (cad-asm-004 ruling 3), the point of it nearest
//! the instance's projected centre (the centre of the box the board predicts
//! the instance fills, projected into the view about the centre the kernel
//! drew the view about), so that it never points at empty space or at
//! another instance; its bubble up and to the right of it by 20 mm on the
//! sheet, as the drawing office's GUI places one (`QGSPage::createBalloon`).
//! An edge is the instance's if it lies within the instance's projected box
//! and within no other instance's; where none does, one within its own box;
//! where none is drawn there at all, the centre itself. Both are in the
//! view's own coordinates, unscaled, as the kernel holds them. What the
//! kernel reports of it once drawn is read back and held against that: a
//! balloon the kernel has moved is a fact to report, not a balloon to move
//! (Law 6).

use board_core::api::Handle;
use std::convert::Infallible;

use crate::assembly::InstanceId;
use crate::board::{Board, BoardError};
use crate::bom::BomId;
use crate::drawing::{Curve2, SheetId, ViewGeometry, ViewId};
use crate::kinds::EdgeKind;
use crate::table::{Fact, Key, no_facts};
use crate::topology::{ElementName, Vec3, dot};
use board_core::api::Ops;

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
    pub(crate) edge: Option<ElementName>,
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
            edge: None,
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

    /// The view's edge its tip is on, by the kernel's name for it, once
    /// placed (none where nothing of the instance is drawn).
    pub fn edge(&self) -> Option<&ElementName> {
        self.edge.as_ref()
    }
}

/// What is recorded on a balloon: where the board places it, and where the
/// kernel reports it (held against where it was placed).
#[derive(Clone, Debug, PartialEq)]
pub enum BalloonFact {
    Placed {
        tip: [f64; 2],
        bubble: [f64; 2],
        edge: Option<ElementName>,
    },
    Reported {
        tip: [f64; 2],
        bubble: [f64; 2],
    },
}

/// A balloon on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BalloonId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for BalloonId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownBalloon(self)
    }
    /// Its view and its instance are on the board.
    fn admit(board: &Board, b: &Balloon) -> Result<(), BoardError> {
        board.get(b.view).ok_or(BoardError::NoSuchView(b.view))?;
        board
            .get(b.instance)
            .ok_or(BoardError::UnknownInstance(b.instance))?;
        Ok(())
    }
    /// A balloon annotates its view and identifies its instance.
    fn edges(_: &crate::board::Board, b: &Balloon) -> Vec<(EdgeKind, Key)> {
        vec![
            (EdgeKind::Annotates, b.view.key()),
            (EdgeKind::Identifies, b.instance.key()),
        ]
    }
    /// Reported where it was placed, within the report's four places;
    /// anywhere else is refused, naming both.
    fn fact(board: &Board, id: Self, fact: BalloonFact) -> Result<Fact, BoardError> {
        Ok(match fact {
            BalloonFact::Placed { tip, bubble, edge } => Fact::BalloonPlaced(tip, bubble, edge),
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
}

impl board_core::api::Handle<crate::table::Cad> for BalloonId {
    type Record = Balloon;
    type Fact = BalloonFact;
    type Resolved = Infallible;
    crate::table::handle_common!(BalloonId, Balloon, Balloon);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Balloon {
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

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for BomTableId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownBomTable(self)
    }
    /// Its sheet and its bill are on the board.
    fn admit(board: &Board, t: &BomTable) -> Result<(), BoardError> {
        board.get(t.sheet).ok_or(BoardError::NoSuchSheet(t.sheet))?;
        board.get(t.bom).ok_or(BoardError::UnknownBom(t.bom))?;
        Ok(())
    }
    /// A table tabulates its bill.
    fn edges(_: &crate::board::Board, t: &BomTable) -> Vec<(EdgeKind, Key)> {
        vec![(EdgeKind::Tabulates, t.bom.key())]
    }
    no_facts!();
}

impl board_core::api::Handle<crate::table::Cad> for BomTableId {
    type Record = BomTable;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(BomTableId, BomTable, BomTable);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for BomTable {
    type Id = BomTableId;
}

/// How far outside a box an edge may run and still be within it, in mm in
/// the view: the report's rounding, and an edge on the box's own face.
const WITHIN: f64 = 1e-3;

/// A box in the view: its least and greatest corners.
type Box2 = ([f64; 2], [f64; 2]);

fn inside(b: &Box2, p: [f64; 2]) -> bool {
    p[0] >= b.0[0] - WITHIN
        && p[0] <= b.1[0] + WITHIN
        && p[1] >= b.0[1] - WITHIN
        && p[1] <= b.1[1] + WITHIN
}

/// Whether a drawn curve lies within a box: a line both its ends, a circle
/// all of it.
fn within(b: &Box2, c: &Curve2) -> bool {
    match c {
        Curve2::Line { from, to } => inside(b, *from) && inside(b, *to),
        Curve2::Circle { centre, radius } => {
            inside(b, [centre[0] - radius, centre[1] - radius])
                && inside(b, [centre[0] + radius, centre[1] + radius])
        }
        Curve2::Other => false,
    }
}

/// The point of a drawn curve nearest `p`, if it is a line or a circle.
fn nearest(c: &Curve2, p: [f64; 2]) -> Option<[f64; 2]> {
    match c {
        Curve2::Line { from, to } => {
            let d = [to[0] - from[0], to[1] - from[1]];
            let len2 = d[0] * d[0] + d[1] * d[1];
            let t = if len2 <= 0.0 {
                0.0
            } else {
                (((p[0] - from[0]) * d[0] + (p[1] - from[1]) * d[1]) / len2).clamp(0.0, 1.0)
            };
            Some([from[0] + t * d[0], from[1] + t * d[1]])
        }
        Curve2::Circle { centre, radius } => {
            let d = [p[0] - centre[0], p[1] - centre[1]];
            let n = (d[0] * d[0] + d[1] * d[1]).sqrt();
            Some(if n <= 0.0 {
                [centre[0] + radius, centre[1]]
            } else {
                [centre[0] + d[0] / n * radius, centre[1] + d[1] / n * radius]
            })
        }
        Curve2::Other => None,
    }
}

impl Board {
    /// The box an instance fills, as the board predicts it, projected into a
    /// view about the centre the kernel drew it about: its corners in the
    /// view, and its centre there.
    fn projected_box(
        &self,
        x: Vec3,
        y: Vec3,
        centre: Vec3,
        instance: InstanceId,
    ) -> Option<(Box2, [f64; 2])> {
        let b = self.predict_instance(instance)?.bbox();
        let at = |q: Vec3| {
            let rel = crate::topology::zip3(q, centre, |m, c| m - c);
            [dot(rel, x), dot(rel, y)]
        };
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for k in 0..8u8 {
            let pick = |bit: u8, axis: usize| {
                let (l, h) = (
                    b.min.get(axis).copied().unwrap_or(0.0),
                    b.max.get(axis).copied().unwrap_or(0.0),
                );
                if k & bit == 0 { l } else { h }
            };
            let p = at([pick(1, 0), pick(2, 1), pick(4, 2)]);
            for axis in 0..2 {
                if let (Some(l), Some(h), Some(v)) =
                    (lo.get_mut(axis), hi.get_mut(axis), p.get(axis))
                {
                    *l = l.min(*v);
                    *h = h.max(*v);
                }
            }
        }
        let mid: Vec3 = crate::topology::zip3(b.min, b.max, |l, h| (l + h) / 2.0);
        Some(((lo, hi), at(mid)))
    }

    /// Where a balloon on `instance` in `view` goes, once the kernel has
    /// drawn the view (its `geometry`): its leader's tip on the visible edge
    /// of the instance nearest its projected centre, at the point of it
    /// nearest that centre, in the view's coordinates about the centre the
    /// view is drawn about; its bubble `BUBBLE_OFFSET` mm on the sheet up and
    /// to the right; and the edge, by the kernel's name. `None` where the
    /// board predicts no box for the instance (a tbd part with no envelope).
    pub fn balloon_place(
        &self,
        view: ViewId,
        geometry: &ViewGeometry,
        instance: InstanceId,
    ) -> Option<([f64; 2], [f64; 2], Option<ElementName>)> {
        let v = self.get(view)?;
        let (x, y, c) = (v.x_direction(), v.y_direction(), geometry.centre());
        let (own, mid) = self.projected_box(x, y, c, instance)?;
        let others: Vec<Box2> = self
            .iter::<InstanceId>()
            .into_iter()
            .filter(|i| *i != instance)
            .filter_map(|i| self.projected_box(x, y, c, i).map(|(b, _)| b))
            .collect();
        let mine: Vec<_> = geometry
            .edges
            .iter()
            .filter(|e| within(&own, &e.curve))
            .collect();
        let alone: Vec<_> = mine
            .iter()
            .copied()
            .filter(|e| !others.iter().any(|o| within(o, &e.curve)))
            .collect();
        let candidates = if alone.is_empty() { mine } else { alone };
        let distance = |p: [f64; 2]| (p[0] - mid[0]).powi(2) + (p[1] - mid[1]).powi(2);
        let on = candidates
            .iter()
            .filter_map(|e| nearest(&e.curve, mid).map(|p| (p, &e.name)))
            .min_by(|a, b| distance(a.0).total_cmp(&distance(b.0)));
        let (tip, edge) = match on {
            Some((p, name)) => (p, Some(name.clone())),
            None => (mid, None),
        };
        let off = BUBBLE_OFFSET / v.scale();
        Some((tip, [tip[0] + off, tip[1] + off], edge))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::{Envelope, Part};
    use crate::drawing::{Projection, Sheet, SheetSize, View, ViewEdge};

    fn line(name: &str, from: [f64; 2], to: [f64; 2]) -> ViewEdge {
        ViewEdge::new(
            crate::topology::ElementName::new(name),
            Curve2::Line { from, to },
        )
    }

    /// A balloon's tip is on the visible edge of its instance nearest the
    /// instance's projected centre, at the point nearest it; an edge within
    /// another instance's box too is not its own while one that is alone is
    /// drawn; its bubble 20 mm up and right on the sheet (40 in the view at
    /// 1:2); the kernel's report is held against them.
    #[test]
    fn a_balloon_is_placed_on_its_instances_nearest_edge_and_held_there() {
        let mut b = Board::new();
        let box_part = b.add_part(Part::tbd("crate", Envelope::boxed(100.0, 80.0, 20.0)));
        let i = b.add_instance("crate-1", box_part).unwrap();
        // a lid on it: its box from 20 to 25 up, sharing the crate's top
        let lid_part = b.add_part(Part::tbd("lid", Envelope::boxed(100.0, 80.0, 5.0)));
        let lid = b.add_instance("lid-1", lid_part).unwrap();
        b.record_fact(
            lid,
            crate::assembly::InstanceFact::Place(crate::assembly::Placement::new(
                [0.0, 0.0, 20.0],
                [0.0, 0.0, 1.0],
                0.0,
            )),
        )
        .unwrap();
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
        // the view drawn about (50, 40, 0): the crate's centre is (50, 40, 10),
        // (0, 10) in the view; its top (shared with the lid) and its bottom
        // are 10 from it, its side 50
        let g = ViewGeometry::new(
            [50.0, 40.0, 0.0],
            vec![
                line("Edge1", [-50.0, 20.0], [50.0, 20.0]),
                line("Edge2", [-50.0, 0.0], [50.0, 0.0]),
                line("Edge3", [-50.0, 0.0], [-50.0, 20.0]),
                line("Edge4", [-50.0, 25.0], [50.0, 25.0]),
            ],
            Vec::new(),
        );
        let (tip, bubble, edge) = b.balloon_place(view, &g, i).unwrap();
        assert_eq!(
            (tip, edge.as_ref().map(|e| e.as_str())),
            ([0.0, 0.0], Some("Edge2"))
        );
        assert_eq!(bubble, [40.0, 40.0]);
        // the lid's own edge is its top, alone
        let (lid_tip, _, lid_edge) = b.balloon_place(view, &g, lid).unwrap();
        assert_eq!(
            (lid_tip, lid_edge.map(|e| e.as_str().to_owned())),
            ([0.0, 25.0], Some("Edge4".to_owned()))
        );
        // nothing drawn of it: its centre
        let empty = ViewGeometry::new([50.0, 40.0, 0.0], Vec::new(), Vec::new());
        assert_eq!(b.balloon_place(view, &empty, i).unwrap().0, [0.0, 10.0]);
        let id = b.add(Balloon::new("crate-balloon", view, i, 1)).unwrap();
        b.record_fact(id, BalloonFact::Placed { tip, bubble, edge })
            .unwrap();
        assert_eq!(b.get(id).unwrap().edge().map(|e| e.as_str()), Some("Edge2"));
        assert!(matches!(
            b.record_fact(
                id,
                BalloonFact::Reported {
                    tip,
                    bubble: [41.0, 40.0]
                }
            ),
            Err(BoardError::BalloonMoved { .. })
        ));
        b.record_fact(id, BalloonFact::Reported { tip, bubble })
            .unwrap();
        assert_eq!(b.get(id).unwrap().reported(), Some((tip, bubble)));
    }
}
