//! Parts as units (V&S: The board, layers 7–8; Validity is tiered, "mates
//! reference interfaces, and interfaces reference topology"; ruling 7 on
//! cad-asm-000). A part made in a file of its own is built there, as its own
//! design, and only its recorded facts come onto the assembly board: its
//! envelope, its volume and each interface with its resolved geometry in the
//! part's frame. Its history, sketches and features are not here, so nothing
//! on the assembly board can reference them. A `tbd` part brings its name, its
//! envelope if declared and the interfaces it declares (Law 12).

use board_core::api::Handle;
use std::convert::Infallible;

use crate::board::{Board, BoardError, PartId};
use crate::interface::{Fit, InterfaceKind, Layout, Thread};
use crate::kinds::EdgeKind;
use crate::table::{Fact, Key, no_facts};
use crate::topology::{Curve, Vec3, all3, zip3};
use board_core::api::Ops;

/// An axis-aligned box: its least and greatest corners, in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingBox {
    pub min: Vec3,
    pub max: Vec3,
}

impl BoundingBox {
    /// Its eight corners.
    pub(crate) fn corners(self) -> [Vec3; 8] {
        let (a, b) = (self.min, self.max);
        [
            [a[0], a[1], a[2]],
            [b[0], a[1], a[2]],
            [a[0], b[1], a[2]],
            [b[0], b[1], a[2]],
            [a[0], a[1], b[2]],
            [b[0], a[1], b[2]],
            [a[0], b[1], b[2]],
            [b[0], b[1], b[2]],
        ]
    }

    /// The least box holding every point.
    pub(crate) fn around(points: &[Vec3]) -> BoundingBox {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for p in points {
            min = zip3(min, *p, f64::min);
            max = zip3(max, *p, f64::max);
        }
        BoundingBox { min, max }
    }

    /// Whether `other` is this box within `tol` mm at every face.
    pub fn same(self, other: BoundingBox, tol: f64) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() <= tol;
        all3(self.min, other.min, near) && all3(self.max, other.max, near)
    }

    /// Whether the two boxes are apart by more than `gap` mm along some
    /// axis: then nothing inside one meets anything inside the other.
    pub fn apart(self, other: BoundingBox, gap: f64) -> bool {
        !all3(self.min, other.max, |lo, hi| lo <= hi + gap)
            || !all3(other.min, self.max, |lo, hi| lo <= hi + gap)
    }

    /// Whether `other` lies inside this box, within `tol` mm.
    pub fn holds(self, other: BoundingBox, tol: f64) -> bool {
        all3(other.min, self.min, |o, s| o >= s - tol)
            && all3(other.max, self.max, |o, s| o <= s + tol)
    }
}

/// The space a `tbd` part is declared to take, in its own frame: a box from
/// its origin along x, y and z, or a cylinder on its z axis from its origin.
/// Its dimensions are positive: it is opaque, and made only through
/// `Envelope::boxed` and `Envelope::cylinder`, which refuse any other
/// (cad-asm-001 ruling 4; cad-asm-001b ruling 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Envelope(Space);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Space {
    Box { x: f64, y: f64, z: f64 },
    Cylinder { diameter: f64, length: f64 },
}

/// A dimension an envelope can have: positive and finite.
fn positive(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

impl Envelope {
    /// A box `x` by `y` by `z`; `None` unless each is positive.
    pub fn boxed(x: f64, y: f64, z: f64) -> Option<Envelope> {
        [x, y, z]
            .into_iter()
            .all(positive)
            .then_some(Envelope(Space::Box { x, y, z }))
    }

    /// A cylinder of `diameter` and `length`; `None` unless both are positive.
    pub fn cylinder(diameter: f64, length: f64) -> Option<Envelope> {
        (positive(diameter) && positive(length))
            .then_some(Envelope(Space::Cylinder { diameter, length }))
    }

    /// A box's `x`, `y` and `z`; `None` for a cylinder.
    pub fn as_box(self) -> Option<Vec3> {
        match self.0 {
            Space::Box { x, y, z } => Some([x, y, z]),
            Space::Cylinder { .. } => None,
        }
    }

    /// A cylinder's diameter and length; `None` for a box.
    pub fn as_cylinder(self) -> Option<(f64, f64)> {
        match self.0 {
            Space::Cylinder { diameter, length } => Some((diameter, length)),
            Space::Box { .. } => None,
        }
    }

    pub fn bbox(self) -> BoundingBox {
        match self.0 {
            Space::Box { x, y, z } => BoundingBox {
                min: [0.0; 3],
                max: [x, y, z],
            },
            Space::Cylinder { diameter, length } => {
                let r = diameter / 2.0;
                BoundingBox {
                    min: [-r, -r, 0.0],
                    max: [r, r, length],
                }
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn volume(self) -> f64 {
        match self.0 {
            Space::Box { x, y, z } => x * y * z,
            Space::Cylinder { diameter, length } => {
                std::f64::consts::PI * diameter * diameter / 4.0 * length
            }
        }
    }
}

/// A cylinder an interface resolved to, in the part's frame: where its axis
/// starts (the end of the cylinder whose position along the axis is least),
/// the axis's direction (its first clear component positive), its diameter,
/// and how far it runs along the axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CylinderSite {
    pub point: Vec3,
    pub direction: Vec3,
    pub diameter: f64,
    pub length: f64,
}

/// A planar face an interface resolved to, in the part's frame: the centroid
/// of its outline, its normal out of the material, and the edges that bound it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneSite {
    pub origin: Vec3,
    pub normal: Vec3,
    pub outline: Vec<Curve>,
}

/// What an interface resolved to inside its part: bore and journal, one
/// cylinder; face and shoulder, one plane; bolt circle and bolt pattern, the
/// holes' cylinders; taper, one cone (cad-core-023 S4): `point` where the
/// gauge diameter (`diameter`) crosses its axis, `direction` the way the cone
/// narrows (unsigned: a taper seats in a taper narrowing the same way).
#[derive(Clone, Debug, PartialEq)]
pub enum InterfaceGeometry {
    Cylinder(CylinderSite),
    Plane(PlaneSite),
    Holes(Vec<CylinderSite>),
    Cone(CylinderSite),
}

/// A frame named on an assembly (`frame-at`, T7.3): a point and two
/// directions where the mates have put the instances. `origin` is where the
/// axis of the first interface meets the plane of the second, moved `offset`
/// along that plane's normal (out of the material); `normal` is that
/// normal, the tool vector; `axis` the interface's axis, unsigned as
/// `InterfaceGeometry` holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameFacts {
    pub name: String,
    pub origin: Vec3,
    pub normal: Vec3,
    pub axis: Vec3,
}

/// A mass and where its centre lies (T7.3): in kilograms and in mm, in the
/// frame of what it belongs to (a part's own; an assembly's). Read from the
/// kernel's volume and centre of volume and a part's density, never
/// estimated; a body with no density has none (Law 12).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassFacts {
    pub kg: f64,
    pub centre: Vec3,
}

/// An axis with its first clear component positive, so that it reads the
/// same whichever way it was turned to (as a part's own build reports one).
pub(crate) fn signed(a: Vec3) -> Vec3 {
    match a.iter().find(|c| c.abs() > 1e-9) {
        Some(first) if *first < 0.0 => a.map(|c| -c),
        Some(_) | None => a,
    }
}

impl InterfaceGeometry {
    /// The geometry in the frame of an assembly that holds the part at `at`:
    /// points placed, directions turned. A cylinder still starts at its least
    /// end along its axis, read the same way as the part's own build reads it.
    pub(crate) fn placed(&self, at: &Placement) -> InterfaceGeometry {
        let cylinder = |c: &CylinderSite| {
            let turned = at.turn(c.direction);
            let direction = signed(turned);
            // turned end for end: the axis starts at the other end now
            let flipped = turned != direction;
            let end = if flipped {
                zip3(c.point, c.direction, |p, d| p + d * c.length)
            } else {
                c.point
            };
            CylinderSite {
                point: at.apply(end),
                direction,
                ..*c
            }
        };
        let curve = |k: &Curve| match *k {
            Curve::Line { from, to } => Curve::Line {
                from: at.apply(from),
                to: at.apply(to),
            },
            Curve::Circle {
                centre,
                axis,
                radius,
            } => Curve::Circle {
                centre: at.apply(centre),
                axis: at.turn(axis),
                radius,
            },
            Curve::Other => Curve::Other,
        };
        match self {
            InterfaceGeometry::Cylinder(c) => InterfaceGeometry::Cylinder(cylinder(c)),
            InterfaceGeometry::Cone(c) => InterfaceGeometry::Cone(CylinderSite {
                point: at.apply(c.point),
                direction: at.turn(c.direction),
                ..*c
            }),
            InterfaceGeometry::Holes(hs) => {
                InterfaceGeometry::Holes(hs.iter().map(cylinder).collect())
            }
            InterfaceGeometry::Plane(p) => InterfaceGeometry::Plane(PlaneSite {
                origin: at.apply(p.origin),
                normal: at.turn(p.normal),
                outline: p.outline.iter().map(curve).collect(),
            }),
        }
    }
}

/// An interface a part offers, as its own file declares it (its kind, its
/// nominal, its fit and a bolt layout's holes), and its geometry where its
/// own build resolved it, of its kind and size; `None` before a build, or
/// where the part's build left it pending or did not resolve it.
#[derive(Clone, Debug, PartialEq)]
pub struct PartInterface {
    pub name: String,
    pub kind: InterfaceKind,
    pub nominal: Option<f64>,
    pub fit: Option<Fit>,
    /// A journal's or bore's thread, if it is threaded (T6.3).
    pub thread: Option<Thread>,
    pub layout: Option<Layout>,
    pub geometry: Option<InterfaceGeometry>,
}

/// A made part's recorded facts, from its own build: the hash of its source,
/// whether that build was complete (`false`: it was Partial, and these are the
/// facts of what it determined), the box it fills and its volume, in its own
/// frame, and its interfaces.
#[derive(Clone, Debug, PartialEq)]
pub struct PartFacts {
    pub hash: String,
    pub complete: bool,
    pub envelope: BoundingBox,
    pub volume: f64,
    /// Its mass and centre of mass in its own frame, where it states a
    /// density (`density`, or an import's `adopt :density`); `None` where not.
    pub mass: Option<MassFacts>,
    pub interfaces: Vec<PartInterface>,
    /// For a sub-assembly (a part file that names parts of its own): what its
    /// own build recorded of it as an assembly; `None` for a part.
    pub assembly: Option<Box<SubAssemblyFacts>>,
}

/// What a sub-assembly's own build recorded of it beyond what any part has
/// (cad-asm-001 ruling 6): how many instances it holds, the mobility its own
/// mates leave (its own ledger, read and never solved again here), the
/// volume its placeholders take, which its link shows beside the made parts'
/// (`PartFacts::volume` is the made parts' alone), and its own bill of
/// materials. From above it is one unit: its instances are not addressable,
/// only the interfaces it exposes.
#[derive(Clone, Debug, PartialEq)]
pub struct SubAssemblyFacts {
    pub instances: usize,
    pub mobility: i64,
    pub placeholders: f64,
    pub bom: Vec<crate::bom::BomItemFacts>,
    /// Its own report, nested (T6.5): each body that moves in it, named
    /// through its own sub-assemblies, and what it is free to do.
    pub freedoms: Vec<FreedomFacts>,
    /// Each interface it exposes, and the body in it that interface rides
    /// on, in its own names; `None` where that is its ground.
    pub rides: Vec<(String, Option<String>)>,
    /// The pairs of its instances its own build asked the kernel about (their
    /// boxes not apart), in its own names: asked again inside a parent's
    /// build, where the parent stands it (T6.6, cad-core-016).
    pub pairs: Vec<(String, String)>,
}

/// One line of an assembly's report, nested through its sub-assemblies
/// (T6.5): a body that moves, named by the instances it is in
/// (`headstock-1's spindle-1`), the body it moves against nearer the ground
/// (`None` where that is the ground), its freedoms named, how many it
/// counts, and, where its motion is another's turn carried through a loop
/// or a belt, what drives it: the driver's body and freedom, and by how much
/// per turn (a lead in mm, or a ratio). A driven line counts 0: its freedom
/// is its driver's, counted once there.
#[derive(Clone, Debug, PartialEq)]
pub struct FreedomFacts {
    pub body: String,
    pub against: Option<String>,
    pub freedoms: Vec<String>,
    pub dof: u32,
    /// A helical joint's lead against `against`, in mm per turn.
    pub lead: Option<f64>,
    pub driven: Option<DrivenFacts>,
}

/// What drives a line of the report: the driver's body and the freedom it
/// turns by, and by how much per turn of it.
#[derive(Clone, Debug, PartialEq)]
pub struct DrivenFacts {
    pub by: String,
    pub driver: String,
    pub about: Option<String>,
    /// Through a loop, the travel by the screw's lead (`, by 4 mm per turn
    /// of …`); by a belt, the turn by the pitch circles' ratio (` by 0.5 per
    /// turn of …`).
    pub belt: bool,
}

impl FreedomFacts {
    /// The line as the report reads: `carriage-1 along x, by 4 mm per turn
    /// of feed-1's screw-1 about x`.
    pub fn line(&self) -> String {
        let free = self.freedoms.join(", ");
        match &self.driven {
            None => format!("{} {free}", self.body),
            Some(d) => {
                let about = d
                    .about
                    .as_ref()
                    .map_or_else(String::new, |a| format!(" {a}"));
                let sep = if d.belt { "" } else { "," };
                format!(
                    "{} {free}{sep} by {} per turn of {}{about}",
                    self.body, d.by, d.driver
                )
            }
        }
    }
}

/// Where a part on the board comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum PartSource {
    /// Made in a file of its own (as written, relative to the file that names
    /// it); its facts once its own build has given them, `None` before (a
    /// check runs no build).
    Made {
        file: String,
        facts: Option<PartFacts>,
    },
    /// Not yet designed (`tbd part`): the space it takes, if declared.
    Tbd { envelope: Option<Envelope> },
}

/// A part on the board: the name it is known by here, and where it comes from.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub(crate) name: String,
    pub(crate) source: PartSource,
}

impl Part {
    /// A part made in `file` (as written), with its recorded facts once its
    /// own build has given them.
    pub fn made(
        name: impl Into<String>,
        file: impl Into<String>,
        facts: Option<PartFacts>,
    ) -> Part {
        Part {
            name: name.into(),
            source: PartSource::Made {
                file: file.into(),
                facts,
            },
        }
    }

    /// A part not yet designed, taking the space `envelope` declares if one.
    pub fn tbd(name: impl Into<String>, envelope: Option<Envelope>) -> Part {
        Part {
            name: name.into(),
            source: PartSource::Tbd { envelope },
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn source(&self) -> &PartSource {
        &self.source
    }

    pub fn is_tbd(&self) -> bool {
        matches!(self.source, PartSource::Tbd { .. })
    }
}

/// Where an instance is in the assembly's frame: its part's frame turned by
/// `angle` degrees about `axis` (a unit vector, through the part's origin),
/// then moved to `at`. The default is where the part's own frame is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    at: Vec3,
    axis: Vec3,
    angle: f64,
}

impl Default for Placement {
    fn default() -> Self {
        Placement {
            at: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            angle: 0.0,
        }
    }
}

impl Placement {
    /// Turned `angle` degrees about `axis` (made a unit vector; the default
    /// axis, z, where it has no length), then moved to `at`.
    pub fn new(at: Vec3, axis: Vec3, angle: f64) -> Placement {
        let len = axis.iter().map(|c| c * c).sum::<f64>().sqrt();
        let axis = if len > 1e-12 {
            axis.map(|c| c / len)
        } else {
            [0.0, 0.0, 1.0]
        };
        Placement { at, axis, angle }
    }

    pub fn at(&self) -> Vec3 {
        self.at
    }

    /// The axis it turns about, a unit vector.
    pub fn axis(&self) -> Vec3 {
        self.axis
    }

    /// How far it turns, in degrees.
    pub fn angle(&self) -> f64 {
        self.angle
    }

    /// Where a point of the part's frame is in the assembly's (Rodrigues).
    pub(crate) fn apply(&self, p: Vec3) -> Vec3 {
        zip3(self.turn(p), self.at, |t, at| t + at)
    }

    /// A direction of the part's frame, turned as the part is (not moved).
    pub(crate) fn turn(&self, p: Vec3) -> Vec3 {
        let (s, c) = self.angle.to_radians().sin_cos();
        let k = self.axis;
        let kxp = [
            k[1] * p[2] - k[2] * p[1],
            k[2] * p[0] - k[0] * p[2],
            k[0] * p[1] - k[1] * p[0],
        ];
        let kp = k[0] * p[0] + k[1] * p[1] + k[2] * p[2];
        // a turn by a whole quarter is exact: no rounding of sin and cos
        let snap = |x: f64| {
            if (x.round() - x).abs() < 1e-12 {
                x.round()
            } else {
                x
            }
        };
        let (s, c) = if self.quarter_turn() {
            (snap(s), snap(c))
        } else {
            (s, c)
        };
        // Rodrigues: p cos + (k × p) sin + k (k·p)(1 − cos)
        zip3(zip3(p, kxp, |p, kxp| p * c + kxp * s), k, |t, k| {
            t + k * kp * (1.0 - c)
        })
    }

    /// A turn by a whole number of quarter turns about x, y or z: a box stays
    /// a box along the axes, so the box it fills is known exactly.
    pub(crate) fn quarter_turn(&self) -> bool {
        let along = self
            .axis
            .iter()
            .filter(|c| (c.abs() - 1.0).abs() < 1e-12)
            .count()
            == 1
            && self.axis.iter().filter(|c| c.abs() < 1e-12).count() == 2;
        along && (self.angle / 90.0 - (self.angle / 90.0).round()).abs() < 1e-12
    }
}

/// An instance of a part on the assembly board (layer 8): its name and where
/// it is. The part it is of is the `instance-of` edge it is made with
/// (`Board::part_of`).
#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub(crate) name: String,
    pub(crate) part: PartId,
    pub(crate) placement: Placement,
    /// Placed by hand (`place`).
    pub(crate) placed: bool,
    /// Fixed where it is (`ground`).
    pub(crate) grounded: bool,
    /// Placed by the mate solver.
    pub(crate) solved: bool,
    /// The range its freedom travels (`place :travel`, M4).
    pub(crate) travel: Option<[f64; 2]>,
}

/// What is recorded on an instance: where it is placed by hand, or that it
/// is fixed there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InstanceFact {
    Place(Placement),
    Ground,
    /// The range its one freedom travels, from and to: mm along a slide,
    /// degrees about a turn (`place :travel`, M4).
    Travel([f64; 2]),
}

impl Instance {
    /// An instance of `part`, where the part's own frame is until it is placed.
    pub fn new(name: impl Into<String>, part: PartId) -> Instance {
        Instance {
            name: name.into(),
            part,
            placement: Placement::default(),
            placed: false,
            grounded: false,
            solved: false,
            travel: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn placement(&self) -> Placement {
        self.placement
    }

    /// Whether it is fixed where it is (`ground`).
    pub fn grounded(&self) -> bool {
        self.grounded
    }

    /// Whether it is placed by hand (`place`).
    pub fn placed(&self) -> bool {
        self.placed
    }

    /// Whether the mate solver placed it.
    pub fn solved(&self) -> bool {
        self.solved
    }

    /// The range its freedom travels, from and to (`place :travel`, M4):
    /// what the sweep builds it at, beside its nominal.
    pub fn travel(&self) -> Option<[f64; 2]> {
        self.travel
    }
}

/// An instance on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InstanceId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for PartId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownPart(self)
    }
    no_facts!();
}

impl board_core::api::Handle<crate::table::Cad> for PartId {
    type Record = Part;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(PartId, Part, Part);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Part {
    type Id = PartId;
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for InstanceId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownInstance(self)
    }
    fn admit(board: &Board, record: &Instance) -> Result<(), BoardError> {
        board
            .get(record.part)
            .ok_or(BoardError::UnknownPart(record.part))?;
        Ok(())
    }
    /// An instance is an `instance-of` its part.
    fn edges(_: &crate::board::Board, record: &Instance) -> Vec<(EdgeKind, Key)> {
        vec![(EdgeKind::InstanceOf, record.part.key())]
    }
    /// Where the instance is (`place`), or that it is fixed there (`ground`).
    fn fact(board: &Board, id: Self, fact: InstanceFact) -> Result<Fact, BoardError> {
        Ok(match fact {
            InstanceFact::Place(at) => Fact::Placement(at),
            InstanceFact::Ground => {
                board.admit_ground(id).map_err(BoardError::Mate)?;
                Fact::Ground
            }
            InstanceFact::Travel(t) => Fact::Travel(t),
        })
    }
}

impl board_core::api::Handle<crate::table::Cad> for InstanceId {
    type Record = Instance;
    type Fact = InstanceFact;
    type Resolved = Infallible;
    crate::table::handle_common!(InstanceId, Instance, Instance);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Instance {
    type Id = InstanceId;
}

/// What the board predicts of an instance from its part's facts and its
/// placement: the box it fills in the assembly's frame (`exact` for a turn by
/// quarters about an axis; otherwise the kernel's box lies within it, the
/// corners of the part's box turned being the most it can reach), and its
/// volume, for a made part (a placeholder's envelope is no part's volume).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prediction {
    pub(crate) bbox: BoundingBox,
    pub(crate) exact: bool,
    pub(crate) volume: Option<f64>,
}

impl Prediction {
    /// The box the instance fills, in the assembly's frame.
    pub fn bbox(&self) -> BoundingBox {
        self.bbox
    }

    /// Whether the box is exact (a turn by quarters about an axis), or the
    /// most the turned corners reach, which the shape lies within.
    pub fn exact(&self) -> bool {
        self.exact
    }

    /// A made part's volume; `None` for a placeholder.
    pub fn volume(&self) -> Option<f64> {
        self.volume
    }
}

/// The box `envelope` fills once placed.
pub(crate) fn placed(envelope: BoundingBox, at: &Placement) -> BoundingBox {
    let corners = envelope.corners().map(|c| at.apply(c));
    BoundingBox::around(&corners)
}

#[cfg(test)]
mod tests {
    use super::*;
    use board_core::api::{Ops, Order};

    #[test]
    fn an_envelope_is_a_box_from_the_origin_or_a_cylinder_on_z() {
        let b = Envelope::boxed(100.0, 80.0, 20.0).unwrap();
        assert_eq!(
            b.bbox(),
            BoundingBox {
                min: [0.0; 3],
                max: [100.0, 80.0, 20.0]
            }
        );
        assert_eq!(b.volume(), 160_000.0);
        let c = Envelope::cylinder(50.0, 300.0).unwrap();
        assert_eq!(
            c.bbox(),
            BoundingBox {
                min: [-25.0, -25.0, 0.0],
                max: [25.0, 25.0, 300.0]
            }
        );
        assert!((c.volume() - 589_048.622_548_086_2).abs() < 1e-6);
    }

    #[test]
    fn a_box_round_points_holds_them_and_is_the_same_as_itself() {
        let b = BoundingBox::around(&[[1.0, 5.0, -2.0], [-3.0, 2.0, 4.0]]);
        assert_eq!(b.min, [-3.0, 2.0, -2.0]);
        assert_eq!(b.max, [1.0, 5.0, 4.0]);
        assert_eq!(BoundingBox::around(&b.corners()), b);
        assert!(b.same(b, 0.0));
        let inner = BoundingBox {
            min: [-1.0, 3.0, 0.0],
            max: [0.0, 4.0, 1.0],
        };
        assert!(b.holds(inner, 0.0));
        assert!(!inner.holds(b, 0.0));
        // apart along one axis is apart; touching is not
        let beside = BoundingBox {
            min: [1.5, 2.0, -2.0],
            max: [3.0, 5.0, 4.0],
        };
        assert!(b.apart(beside, 0.1) && beside.apart(b, 0.1));
        assert!(!b.apart(beside, 0.5));
        let touching = BoundingBox {
            min: [1.0, 2.0, -2.0],
            max: [3.0, 5.0, 4.0],
        };
        assert!(!b.apart(touching, 1e-3));
        assert!(!b.apart(inner, 0.0));
    }

    /// A quarter turn about z then a move: a 100 × 80 × 20 box from the
    /// origin, turned 90° and moved 200 along x, fills −80…0 + 200 in x and
    /// 0…100 in y, exactly.
    #[test]
    fn a_placed_box_is_its_corners_turned_and_moved() {
        let b = Envelope::boxed(100.0, 80.0, 20.0).unwrap().bbox();
        let at = Placement::new([200.0, 0.0, 0.0], [0.0, 0.0, 1.0], 90.0);
        assert!(at.quarter_turn());
        let p = placed(b, &at);
        assert_eq!(p.min, [120.0, 0.0, 0.0]);
        assert_eq!(p.max, [200.0, 100.0, 20.0]);
        // the identity leaves it where it is; a half turn about x turns it over
        assert_eq!(placed(b, &Placement::default()), b);
        let over = Placement::new([0.0, 0.0, 20.0], [1.0, 0.0, 0.0], 180.0);
        let p = placed(b, &over);
        assert_eq!((p.min, p.max), ([0.0, -80.0, 0.0], [100.0, 0.0, 20.0]));
        // 45° is no quarter turn: the box reached by the corners holds the shape
        let skew = Placement::new([0.0; 3], [0.0, 0.0, 2.0], 45.0);
        assert_eq!(skew.axis(), [0.0, 0.0, 1.0]);
        assert!(!skew.quarter_turn());
        let p = placed(b, &skew);
        assert!(p.holds(placed(b, &Placement::default()), 100.0));
    }

    /// An interface's geometry, placed where an instance is: points moved and
    /// turned, directions turned; a cylinder turned end for end starts at its
    /// other end, its axis read the same way as before.
    #[test]
    fn an_interfaces_geometry_is_placed_where_its_instance_is() {
        let hole = CylinderSite {
            point: [20.0, 15.0, 0.0],
            direction: [0.0, 0.0, 1.0],
            diameter: 8.0,
            length: 15.0,
        };
        // turned over about x, then moved 80 along y: (x, y, z) to (x, 80 − y, −z)
        let over = Placement::new([0.0, 80.0, 0.0], [1.0, 0.0, 0.0], 180.0);
        let InterfaceGeometry::Holes(hs) = InterfaceGeometry::Holes(vec![hole]).placed(&over)
        else {
            panic!("holes stay holes");
        };
        assert_eq!(hs[0].point, [20.0, 65.0, -15.0]);
        assert_eq!(hs[0].direction, [0.0, 0.0, 1.0]);
        assert_eq!((hs[0].diameter, hs[0].length), (8.0, 15.0));
        // a quarter turn about z: the axis turns, nothing flips
        let side = CylinderSite {
            point: [0.0, 0.0, 10.0],
            direction: [1.0, 0.0, 0.0],
            diameter: 40.0,
            length: 60.0,
        };
        let quarter = Placement::new([100.0, 0.0, 0.0], [0.0, 0.0, 1.0], 90.0);
        let InterfaceGeometry::Cylinder(c) = InterfaceGeometry::Cylinder(side).placed(&quarter)
        else {
            panic!("a cylinder stays a cylinder");
        };
        assert_eq!(c.direction, [0.0, 1.0, 0.0]);
        assert_eq!(c.point, [100.0, 0.0, 10.0]);
        // a face: its centre placed, its normal turned, its outline placed
        let face = PlaneSite {
            origin: [60.0, 40.0, 0.0],
            normal: [0.0, 0.0, -1.0],
            outline: vec![Curve::Line {
                from: [0.0, 0.0, 0.0],
                to: [120.0, 0.0, 0.0],
            }],
        };
        let InterfaceGeometry::Plane(p) = InterfaceGeometry::Plane(face).placed(&over) else {
            panic!("a face stays a face");
        };
        assert_eq!(p.origin, [60.0, 40.0, 0.0]);
        assert_eq!(p.normal, [0.0, 0.0, 1.0]);
        assert_eq!(
            p.outline,
            [Curve::Line {
                from: [0.0, 80.0, 0.0],
                to: [120.0, 80.0, 0.0],
            }]
        );
    }

    /// `instance-of` and `exposes` are typed edges in the table (cad-asm-001b
    /// ruling 1): the part an instance is of, and the interfaces a tbd part
    /// offers, are read from them.
    #[test]
    fn instance_of_and_exposes_are_edges() {
        use crate::board::Board;
        use crate::interface::{Interface, InterfaceId};
        use crate::select::RefExpr;
        use crate::table::Reference;
        use board_core::api::Handle;
        let mut b = Board::new();
        let housing = b.add_part(Part::made("housing", "housing.cad", None));
        let spindle = b.add_part(Part::tbd("spindle", None));
        let h1 = b.add_instance("h1", housing).unwrap();
        let s1 = b.add_instance("s1", spindle).unwrap();
        assert_eq!(
            (b.part_of(h1), b.part_of(s1)),
            (Some(housing), Some(spindle))
        );
        let instance_of: Vec<_> = b.table.edges(EdgeKind::InstanceOf).collect();
        assert_eq!(instance_of.len(), 2);
        assert_eq!(
            (instance_of[0].from(), instance_of[0].to()),
            (h1.key(), housing.key())
        );
        let at = b.start();
        let r = b.add(Reference::new(RefExpr::Tbd(spindle), at)).unwrap();
        let journal = b
            .add(Interface::new(
                "journal".to_owned(),
                InterfaceKind::Journal,
                r,
                Some(40.0),
                None,
                None,
            ))
            .unwrap();
        assert_eq!(b.exposed(spindle), vec![journal]);
        assert_eq!(b.exposed(housing), Vec::<InterfaceId>::new());
        let exposes: Vec<_> = b.table.edges(EdgeKind::Exposes).collect();
        assert_eq!(
            (exposes[0].from(), exposes[0].to()),
            (spindle.key(), journal.key())
        );
    }

    /// The assembly's DoF ledger: six per instance (a rigid part) and nothing
    /// removed, until mates are made (T3.2); a tbd part's instance is a rigid
    /// part like any other (Law 12: layout proceeds against it).
    #[test]
    fn every_instance_is_free_until_it_is_mated() {
        use crate::board::Board;
        use crate::ledger::Ledger;
        let mut b = Board::new();
        let housing = b.add_part(Part::made("housing", "housing.cad", None));
        let spindle = b.add_part(Part::tbd("spindle", None));
        assert_eq!(b.assembly_dof().mobility(), 0);
        for (name, part) in [("h1", housing), ("h2", housing), ("s1", spindle)] {
            b.add_instance(name, part).expect("instance");
        }
        let dof = b.assembly_dof();
        assert_eq!(dof.counts(), (3, 0, 0));
        assert_eq!(dof.mobility(), 18);
        // a structure is designed with no mobility: unbalanced by all 18
        assert_eq!(dof.check(), Ledger::Unbalanced(18));
    }
}
