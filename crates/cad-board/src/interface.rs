//! Interfaces (V&S: The board, layer 7; Validity is tiered): the named mating
//! sites a part exposes, each with a kind, a nominal size and a tolerance
//! class, resolving to topology inside the part through a reference. Mates
//! (T3) reference interfaces, and interfaces reference topology: assembly
//! never touches a raw face.
//!
//! What the board can say of an interface from the facts: whether the
//! topology it resolved to is of its kind and its size. A bore declared Ø40
//! whose face is Ø38 is a mismatch, named, never a guess.

use crate::board::{Board, BoardError};
use crate::datum::DatumId;
use crate::kinds::EdgeKind;
use crate::reference::Resolution;
use crate::select::{ElementSet, RefExpr, RefId};
use crate::table::{Fact, Key};
use crate::topology::{Curve, Shape, Surface, Vec3, dot, near};
use board_core::api::Handle;
use board_core::api::Ops;

/// What an interface is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceKind {
    /// An outside cylinder that runs in a bore.
    Journal,
    /// An inside cylinder a journal runs in.
    Bore,
    /// A planar face square to an axis, that locates along it.
    Shoulder,
    /// Equal holes equally spaced on a pitch circle.
    BoltCircle,
    /// Equal holes with their centres on a rectangle.
    BoltPattern,
    /// A planar face that mates with another.
    Face,
    /// The axis of a round face or edge, inside or outside, at no size: what
    /// lines up with another axis.
    Axis,
    /// A cone, outside or inside, by its gauge diameter and its included
    /// angle: a taper in a taper seats on the axis and along it (ruled
    /// 2026-10-27 on cad-core-023 S4).
    Taper,
    /// A gear's cylinder, outside, by its pitch circle and tooth count: two
    /// whose axes are parallel at half the sum of their pitch circles mesh
    /// (the gear row, T7.4). The tooth form is not modelled.
    Gear,
    /// A dog ring: the plane its dogs engage in, square to the turn's axis;
    /// two whose planes are one are engaged (the dog row, T7.5b). The dog
    /// form is not modelled.
    Dog,
    /// Two leaves on one pin: a turn about the pin (the seven kinds of a
    /// brief, passed provisionally by the owner, 2026-12-16 20:11;
    /// cad-core-100). Said in a brief; no drawn interface is one yet.
    Hinge,
    /// Ways, a track, a cassette: a slide along it.
    Slideway,
    /// Teeth along a shaft: a slide along it, the turn among them.
    Spline,
    /// What holds an axis where it is set, engaged or let go.
    Clamp,
    /// An eye a rope's end is made fast to: a shackle, a ring.
    Eye,
    /// A rope's end, spliced or shackled to an eye.
    RopeEnd,
    /// A rope's run, over a sheave or made fast on a cleat.
    Rope,
    /// A grooved wheel on a pin a rope runs over.
    Sheave,
    /// What a rope is made fast on.
    Cleat,
}

impl InterfaceKind {
    pub(crate) const ALL: [InterfaceKind; 19] = [
        InterfaceKind::Journal,
        InterfaceKind::Bore,
        InterfaceKind::Shoulder,
        InterfaceKind::BoltCircle,
        InterfaceKind::BoltPattern,
        InterfaceKind::Face,
        InterfaceKind::Axis,
        InterfaceKind::Taper,
        InterfaceKind::Gear,
        InterfaceKind::Dog,
        InterfaceKind::Hinge,
        InterfaceKind::Slideway,
        InterfaceKind::Spline,
        InterfaceKind::Clamp,
        InterfaceKind::Eye,
        InterfaceKind::RopeEnd,
        InterfaceKind::Rope,
        InterfaceKind::Sheave,
        InterfaceKind::Cleat,
    ];

    pub fn name(self) -> &'static str {
        match self {
            InterfaceKind::Journal => "journal",
            InterfaceKind::Bore => "bore",
            InterfaceKind::Shoulder => "shoulder",
            InterfaceKind::BoltCircle => "bolt-circle",
            InterfaceKind::BoltPattern => "bolt-pattern",
            InterfaceKind::Face => "face",
            InterfaceKind::Axis => "axis",
            InterfaceKind::Taper => "taper",
            InterfaceKind::Gear => "gear",
            InterfaceKind::Dog => "dog",
            InterfaceKind::Hinge => "hinge",
            InterfaceKind::Slideway => "slideway",
            InterfaceKind::Spline => "spline",
            InterfaceKind::Clamp => "clamp",
            InterfaceKind::Eye => "eye",
            InterfaceKind::RopeEnd => "rope-end",
            InterfaceKind::Rope => "rope",
            InterfaceKind::Sheave => "sheave",
            InterfaceKind::Cleat => "cleat",
        }
    }

    pub fn parse(name: &str) -> Option<InterfaceKind> {
        InterfaceKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Whether it is sized by a diameter.
    pub fn sized(self) -> bool {
        match self {
            InterfaceKind::Journal
            | InterfaceKind::Bore
            | InterfaceKind::Shoulder
            | InterfaceKind::BoltCircle
            | InterfaceKind::BoltPattern
            | InterfaceKind::Taper => true,
            InterfaceKind::Face
            | InterfaceKind::Axis
            | InterfaceKind::Gear
            | InterfaceKind::Dog
            | InterfaceKind::Hinge
            | InterfaceKind::Slideway
            | InterfaceKind::Spline
            | InterfaceKind::Clamp
            | InterfaceKind::Eye
            | InterfaceKind::RopeEnd
            | InterfaceKind::Rope
            | InterfaceKind::Sheave
            | InterfaceKind::Cleat => false,
        }
    }
}

/// Where the holes of a bolt layout are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    /// `count` holes equally spaced on a pitch circle of diameter `pcd`, the
    /// first `at` degrees from x (from u of the plane square to their axis).
    Circle {
        count: u32,
        pcd: f64,
        at: Option<f64>,
    },
    /// `count` holes whose centres span `across` × `by`, in either order.
    Pattern { count: u32, across: f64, by: f64 },
    /// `count` holes in one line, each `pitch` from the next: a bolt-pattern
    /// with no `:by` (ruled 2026-10-28 on cad-core-025-R2 OQ1(a)).
    Row { count: u32, pitch: f64 },
    /// No holes: a face in a groove's mid-plane, and the groove's pitch
    /// circle, of diameter `pcd` (the belt row, cad-core-015 ruling 1).
    Pitch { pcd: f64 },
    /// No holes: a taper's cone, its included angle in degrees (cad-core-023
    /// S4); the gauge diameter is the interface's nominal.
    Cone { angle: f64 },
    /// No holes: a gear's pitch circle, of diameter `pcd`, and its `teeth`.
    Gear { pcd: f64, teeth: u32 },
}

impl Layout {
    fn count(self) -> Option<u32> {
        match self {
            Layout::Circle { count, .. }
            | Layout::Pattern { count, .. }
            | Layout::Row { count, .. } => Some(count),
            Layout::Pitch { .. } | Layout::Cone { .. } | Layout::Gear { .. } => None,
        }
    }

    /// A gear's pitch circle in mm and its tooth count: the mesh's ratio.
    pub fn gear(self) -> Option<(f64, u32)> {
        match self {
            Layout::Gear { pcd, teeth } => Some((pcd, teeth)),
            Layout::Circle { .. }
            | Layout::Pattern { .. }
            | Layout::Row { .. }
            | Layout::Pitch { .. }
            | Layout::Cone { .. } => None,
        }
    }

    /// A face's pitch circle, in mm: a belt's, where two such faces mate.
    pub fn pitch(self) -> Option<f64> {
        match self {
            Layout::Pitch { pcd } => Some(pcd),
            Layout::Circle { .. }
            | Layout::Pattern { .. }
            | Layout::Row { .. }
            | Layout::Cone { .. }
            | Layout::Gear { .. } => None,
        }
    }

    /// A taper's included angle, in degrees.
    pub(crate) fn cone(self) -> Option<f64> {
        match self {
            Layout::Cone { angle } => Some(angle),
            Layout::Circle { .. }
            | Layout::Pattern { .. }
            | Layout::Row { .. }
            | Layout::Pitch { .. }
            | Layout::Gear { .. } => None,
        }
    }
}

/// The common ISO 286 classes: a fundamental deviation (capital for a hole,
/// small for a shaft) and an IT grade.
pub const FIT_CLASSES: [&str; 34] = [
    // holes
    "H6", "H7", "H8", "H9", "H11", "G6", "G7", "F7", "F8", "E8", "E9", "D9", "D10", "C11", "JS7",
    "K7", "M7", "N7", "P7", // shafts
    "h6", "h7", "h8", "h9", "h11", "g6", "f7", "e8", "d9", "c11", "js6", "k6", "m6", "n6", "p6",
];

/// A tolerance class from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fit(&'static str);

impl Fit {
    /// The class written, if the table holds it.
    pub fn parse(class: &str) -> Option<Fit> {
        FIT_CLASSES.iter().find(|c| **c == class).map(|c| Fit(c))
    }

    pub fn class(self) -> &'static str {
        self.0
    }

    /// A hole's class (capital letter) or a shaft's.
    pub fn for_hole(self) -> bool {
        self.0.starts_with(|c: char| c.is_ascii_uppercase())
    }

    /// The IT grade.
    #[cfg(test)]
    pub(crate) fn grade(self) -> u32 {
        self.0
            .trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .parse()
            .unwrap_or(0)
    }
}

/// A thread's designation (T6.3, the ruling on cad-core-014): ISO metric
/// `M16x2` or trapezoidal `Tr16x4`, its major diameter and its pitch in mm,
/// single start, so the lead is the pitch. The helix is not modelled (Law 8):
/// the geometry is a plain cylinder at the major diameter, and the thread is
/// this nominal on the journal or bore that carries it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    trapezoidal: bool,
    major: f64,
    pitch: f64,
}

impl Thread {
    /// The designation written, or why it is not one: `M` or `Tr`, the major
    /// diameter, `x`, the pitch, each more than 0.
    pub fn parse(designation: &str) -> Result<Thread, &'static str> {
        let (trapezoidal, rest) = match designation.strip_prefix("Tr") {
            Some(rest) => (true, rest),
            None => match designation.strip_prefix('M') {
                Some(rest) => (false, rest),
                None => return Err("a thread is ISO metric (`M`) or trapezoidal (`Tr`)"),
            },
        };
        let number = |s: &str| {
            s.parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && s.starts_with(|c: char| c.is_ascii_digit()))
        };
        let Some((major, pitch)) = rest
            .split_once('x')
            .and_then(|(m, p)| number(m).zip(number(p)))
        else {
            return Err("its major diameter and its pitch are numbers in mm, `x` between them");
        };
        if major <= 0.0 {
            return Err("its major diameter is more than 0");
        }
        if pitch <= 0.0 {
            return Err("its pitch is more than 0");
        }
        Ok(Thread {
            trapezoidal,
            major,
            pitch,
        })
    }

    /// As the drawing office writes it: `Tr16x4`.
    pub fn designation(self) -> String {
        let form = if self.trapezoidal { "Tr" } else { "M" };
        format!("{form}{}x{}", self.major, self.pitch)
    }

    /// The major diameter, in mm: the cylinder's.
    pub fn major(self) -> f64 {
        self.major
    }

    /// The pitch, in mm; single start, so the travel per turn (the lead).
    pub fn pitch(self) -> f64 {
        self.pitch
    }
}

/// An interface on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InterfaceId(pub(crate) usize);

/// An interface as declared.
#[derive(Clone, Debug, PartialEq)]
pub struct Interface {
    pub(crate) name: String,
    pub(crate) kind: InterfaceKind,
    /// The reference it resolves through.
    pub(crate) reference: RefId,
    /// The nominal diameter, in mm, for a kind sized by one.
    pub(crate) nominal: Option<f64>,
    pub(crate) fit: Option<Fit>,
    /// For a journal or bore: the thread it carries, if it is threaded.
    pub(crate) thread: Option<Thread>,
    /// For a bolt circle or pattern: where its holes are.
    pub(crate) layout: Option<Layout>,
    /// Exposed outward by an assembly: the name of the interface of the
    /// instance's part it is (its reference is `RefExpr::Exposed`).
    pub(crate) through: Option<String>,
    /// For a face exposed on a datum plane (`plane-at`, `mid-plane`): the
    /// datum it lies in, its normal the plane's; its reference is the face
    /// the datum was made from, so it resolves as that face does
    /// (cad-core-017 ruling OQ1).
    pub(crate) datum: Option<DatumId>,
}

impl Interface {
    /// An interface offered at `reference`: for a bolt circle or pattern,
    /// holes of Ø`nominal` laid out as `layout` says.
    pub fn new(
        name: String,
        kind: InterfaceKind,
        reference: RefId,
        nominal: Option<f64>,
        fit: Option<Fit>,
        layout: Option<Layout>,
    ) -> Interface {
        Interface {
            name,
            kind,
            reference,
            nominal,
            fit,
            thread: None,
            layout,
            through: None,
            datum: None,
        }
    }

    /// The interface, threaded (a journal or bore: the check says which).
    pub fn with_thread(self, thread: Option<Thread>) -> Interface {
        Interface { thread, ..self }
    }

    /// The interface, lying in the datum plane `datum` (its reference the
    /// face the datum was made from).
    pub fn in_datum(self, datum: DatumId) -> Interface {
        Interface {
            datum: Some(datum),
            ..self
        }
    }

    /// The datum plane it lies in, if it was exposed on one.
    pub fn datum(&self) -> Option<DatumId> {
        self.datum
    }

    /// An assembly's interface, named `name`, that is the interface `of` its
    /// instance's part offers, exposed outward at `reference` (an
    /// `Exposed` reference to the instance): its kind, nominal, fit and
    /// layout are the part's, carried.
    pub fn exposing(
        name: String,
        reference: RefId,
        of: &crate::assembly::PartInterface,
    ) -> Interface {
        Interface {
            name,
            kind: of.kind,
            reference,
            nominal: of.nominal,
            fit: of.fit,
            thread: of.thread,
            layout: of.layout,
            through: Some(of.name.clone()),
            datum: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> InterfaceKind {
        self.kind
    }

    /// The reference it resolves through.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// The nominal diameter, in mm, for a kind sized by one.
    pub fn nominal(&self) -> Option<f64> {
        self.nominal
    }

    pub fn fit(&self) -> Option<Fit> {
        self.fit
    }

    /// What it offers, as declared: its geometry is its part's build's.
    pub fn offer(&self) -> crate::assembly::PartInterface {
        crate::assembly::PartInterface {
            name: self.name.clone(),
            kind: self.kind,
            nominal: self.nominal,
            fit: self.fit,
            thread: self.thread,
            layout: self.layout,
            geometry: None,
        }
    }
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for InterfaceId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownInterface(self)
    }
    fn admit(board: &Board, record: &Interface) -> Result<(), BoardError> {
        board
            .get(record.reference)
            .ok_or(BoardError::UnknownReference(record.reference))?;
        Ok(())
    }
    /// A tbd part `exposes` the interface offered on it as a whole.
    fn incoming(board: &Board, record: &Interface) -> Vec<(EdgeKind, Key)> {
        match board.ref_expr(record.reference) {
            Some(RefExpr::Tbd(part)) => vec![(EdgeKind::Exposes, part.key())],
            Some(_) | None => Vec::new(),
        }
    }
    /// What checking the interface against its resolved topology found.
    fn fact(_: &Board, _: Self, check: Result<(), Mismatch>) -> Result<Fact, BoardError> {
        Ok(Fact::Check(Some(check)))
    }
    /// What an interface's reference resolved to at the tip: an interface is
    /// a claim about the finished piece, whatever cursor it was made at
    /// (cad-ref-003 ruling 5). A check made before is dropped.
    fn resolve(_: &Board, _: Self, _: &Resolution<ElementSet>) -> Result<Vec<Fact>, BoardError> {
        Ok(vec![Fact::Check(None)])
    }
}

impl board_core::api::Handle<crate::table::Cad> for InterfaceId {
    type Record = Interface;
    type Fact = Result<(), Mismatch>;
    type Resolved = ElementSet;
    crate::table::handle_common!(InterfaceId, Interface, Interface);
    crate::table::resolves!(Elements, ElementSet);
}

impl board_core::api::Node<crate::table::Cad> for Interface {
    type Id = InterfaceId;
}

/// How the topology an interface resolved to differs from what it declares.
#[derive(Clone, Debug, PartialEq)]
pub struct Mismatch {
    pub(crate) expected: String,
    pub(crate) found: String,
}

impl Mismatch {
    /// What the interface declares.
    pub fn expected(&self) -> &str {
        &self.expected
    }

    /// What its topology is instead.
    pub fn found(&self) -> &str {
        &self.found
    }
}

/// How near, in degrees, a cone's included angle must come to the one
/// declared: the kernel's figures, read to a thousandth of a degree.
const ANGLE_TOL: f64 = 1e-3;

fn mismatch(expected: impl Into<String>, found: impl Into<String>) -> Result<(), Mismatch> {
    Err(Mismatch {
        expected: expected.into(),
        found: found.into(),
    })
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// A cylinder or a circle: where its axis passes, which way, its radius, and
/// whether the material is outside it (for a face; unknown for an edge).
struct Round {
    point: Vec3,
    axis: Vec3,
    radius: f64,
    inward: Option<bool>,
}

fn rounds(set: &ElementSet) -> Option<Vec<Round>> {
    if !set.faces.is_empty() {
        set.faces
            .iter()
            .map(|f| match f.surface {
                Surface::Cylinder {
                    axis,
                    radius,
                    point,
                } => Some(Round {
                    point,
                    axis,
                    radius,
                    inward: Some(f.inward),
                }),
                Surface::Plane { .. } | Surface::Cone { .. } | Surface::Other => None,
            })
            .collect()
    } else {
        set.edges
            .iter()
            .map(|e| match e.curve {
                Curve::Circle {
                    centre,
                    axis,
                    radius,
                } => Some(Round {
                    point: centre,
                    axis,
                    radius,
                    inward: None,
                }),
                Curve::Line { .. } | Curve::Other => None,
            })
            .collect()
    }
}

/// Whether two rounds share one axis line.
/// The one circle round faces make as a bore or a journal: faces on one
/// axis of one radius, that cylinder; and a bore of three or more faces on
/// parallel axes round a centre (lobes, T4.2), the circle inscribed in them
/// about their axes' centre: as far out as the nearest of them reaches
/// toward it, each its radius less its axis's distance from the centre.
/// Its point on the axis, the axis, and the radius.
fn one_circle(rounds: &[Round], inside: bool) -> Result<(Vec3, Vec3, f64), Mismatch> {
    let not_one = || Mismatch {
        expected: "one cylinder".to_owned(),
        found: format!(
            "{} cylinders on different axes or of different sizes",
            rounds.len()
        ),
    };
    let first = rounds.first().ok_or_else(not_one)?;
    if rounds
        .iter()
        .all(|r| coaxial(first, r) && near(r.radius, first.radius))
    {
        return Ok((first.point, first.axis, first.radius));
    }
    let parallel = rounds
        .iter()
        .all(|r| (dot(r.axis, first.axis).abs() - 1.0).abs() < 1e-6);
    if !(inside && parallel && rounds.len() >= 3) {
        return Err(not_one());
    }
    // the axes where they cross the plane square to them through the first
    let on_plane: Vec<Vec3> = rounds
        .iter()
        .map(|r| {
            let t = dot(sub(r.point, first.point), first.axis);
            sub(
                r.point,
                [first.axis[0] * t, first.axis[1] * t, first.axis[2] * t],
            )
        })
        .collect();
    let n = f64::from(u32::try_from(on_plane.len()).map_err(|_| not_one())?);
    let sum = on_plane
        .iter()
        .fold([0.0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]);
    let centre = [sum[0] / n, sum[1] / n, sum[2] / n];
    let radius = rounds
        .iter()
        .zip(&on_plane)
        .map(|(r, p)| {
            let d = sub(*p, centre);
            r.radius - dot(d, d).sqrt()
        })
        .fold(f64::INFINITY, f64::min);
    if radius > 0.0 {
        Ok((centre, first.axis, radius))
    } else {
        Err(not_one())
    }
}

/// The plane planar faces share, if they share one: its normal and offset.
fn common_plane(set: &ElementSet) -> Option<(Vec3, f64)> {
    let planes: Vec<(Vec3, f64)> = set
        .faces
        .iter()
        .map(|f| match f.surface {
            Surface::Plane { normal, offset } => Some((normal, offset)),
            Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let (n, o) = *planes.first()?;
    planes
        .iter()
        .all(|(m, p)| (dot(*m, n) - 1.0).abs() < 1e-6 && near(*p, o))
        .then_some((n, o))
}

impl ElementSet {
    /// The one circle its round faces make as a bore (`inside`) or a
    /// journal: one cylinder's, or the circle inscribed in a lobed bore
    /// (a composite interface, T4.2); its point on the axis, the axis and
    /// the radius. `None` where they make no one circle.
    pub fn one_circle(&self, inside: bool) -> Option<(Vec3, Vec3, f64)> {
        one_circle(&rounds(self)?, inside).ok()
    }
}

fn coaxial(a: &Round, b: &Round) -> bool {
    let d = sub(b.point, a.point);
    let t = dot(d, a.axis);
    let perp = [
        d[0] - t * a.axis[0],
        d[1] - t * a.axis[1],
        d[2] - t * a.axis[2],
    ];
    near(dot(a.axis, b.axis).abs(), 1.0) && dot(perp, perp).sqrt() <= 1e-6
}

/// A length as a drawing gives it: to a ten-thousandth, no more.
fn mm(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

fn diameter(d: f64) -> String {
    format!("Ø{}", mm(d))
}

/// An axis with its first clear component positive, so that angles about it
/// read the same way whichever way the kernel reports it.
fn signed(a: Vec3) -> Vec3 {
    match a.iter().find(|c| c.abs() > 1e-9) {
        Some(c) if *c < 0.0 => [-a[0], -a[1], -a[2]],
        Some(_) | None => a,
    }
}

/// Whether the centres span `across` × `by`, in either order.
fn on_rectangle(at: &[(f64, f64)], across: f64, by: f64) -> Result<(), Mismatch> {
    let span = |coord: fn(&(f64, f64)) -> f64| {
        let max = at.iter().map(coord).fold(f64::NEG_INFINITY, f64::max);
        max - at.iter().map(coord).fold(f64::INFINITY, f64::min)
    };
    let (a, b) = (span(|p| p.0), span(|p| p.1));
    if (near(a, across) && near(b, by)) || (near(a, by) && near(b, across)) {
        Ok(())
    } else {
        mismatch(
            format!("centres on {across} × {by}"),
            format!("centres on {} × {}", mm(a), mm(b)),
        )
    }
}

/// Whether the centres lie in one line, each `pitch` from the next.
fn on_row(at: &[(f64, f64)], pitch: f64) -> Result<(), Mismatch> {
    let (Some(first), Some(last)) = (at.first(), at.last()) else {
        return mismatch("holes", "no holes");
    };
    // the line through the two centres farthest apart, and each centre's
    // place along it and off it
    let far = at
        .iter()
        .flat_map(|p| at.iter().map(move |q| (*p, *q)))
        .fold((*first, *last), |best, (p, q)| {
            let d = |(a, b): ((f64, f64), (f64, f64))| (b.0 - a.0).hypot(b.1 - a.1);
            if d((p, q)) > d(best) { (p, q) } else { best }
        });
    let (o, e) = far;
    let length = (e.0 - o.0).hypot(e.1 - o.1);
    let dir = if length > 0.0 {
        ((e.0 - o.0) / length, (e.1 - o.1) / length)
    } else {
        (1.0, 0.0)
    };
    let along = |p: &(f64, f64)| (p.0 - o.0) * dir.0 + (p.1 - o.1) * dir.1;
    let off = |p: &(f64, f64)| ((p.1 - o.1) * dir.0 - (p.0 - o.0) * dir.1).abs();
    if !at.iter().all(|p| near(off(p), 0.0)) {
        return mismatch("centres in one line", "centres off the line");
    }
    let mut places: Vec<f64> = at.iter().map(along).collect();
    places.sort_by(f64::total_cmp);
    let steps: Vec<f64> = places
        .windows(2)
        .filter_map(|w| Some(w.get(1)? - w.first()?))
        .collect();
    if steps.iter().all(|s| near(*s, pitch)) {
        Ok(())
    } else {
        let found: Vec<String> = steps.iter().map(|s| mm(*s).to_string()).collect();
        mismatch(
            format!("centres {pitch} apart in a row"),
            format!("centres {} apart", found.join(", ")),
        )
    }
}

/// Whether the centres are equally spaced on a circle of diameter `pcd`, one
/// of them `first` degrees round from u if that is given.
fn on_circle(at: &[(f64, f64)], pcd: f64, first: Option<f64>) -> Result<(), Mismatch> {
    let (Some(one), Ok(count)) = (at.first(), u32::try_from(at.len())) else {
        return mismatch("holes", "no holes, or more than a count holds");
    };
    let n = f64::from(count);
    let c = (
        at.iter().map(|p| p.0).sum::<f64>() / n,
        at.iter().map(|p| p.1).sum::<f64>() / n,
    );
    let radius = |p: &(f64, f64)| (p.0 - c.0).hypot(p.1 - c.1);
    if !at.iter().all(|p| near(radius(p), pcd / 2.0)) {
        // the whole millimetre rounds a hair away, so the message says how far (audit P4)
        let found = if at.iter().all(|p| near(radius(p), radius(one))) {
            format!(
                "on a {} pitch circle, its radius {:+} mm from the declared {}'s",
                diameter(2.0 * radius(one)),
                ((radius(one) - pcd / 2.0) * 1e8).round() / 1e8,
                diameter(pcd)
            )
        } else {
            let (lo, hi) = at
                .iter()
                .map(radius)
                .fold((f64::MAX, f64::MIN), |(lo, hi), r| (lo.min(r), hi.max(r)));
            format!("not on one circle: radii from {lo:.6} to {hi:.6} mm")
        };
        return mismatch(format!("on a {} pitch circle", diameter(pcd)), found);
    }
    let angle = |p: &(f64, f64)| (p.1 - c.1).atan2(p.0 - c.0).to_degrees();
    let step = 360.0 / n;
    let base = first.unwrap_or_else(|| angle(one));
    // each hole in its own slot, base + k·step: k is whole, and its place
    // round the circle k mod n is exact in an f64
    let mut slots: Vec<f64> = Vec::new();
    for p in at {
        let k = ((angle(p) - base) / step).round();
        let ideal = (base + k * step).to_radians();
        let off = (c.0 + pcd / 2.0 * ideal.cos() - p.0).hypot(c.1 + pcd / 2.0 * ideal.sin() - p.1);
        if !near(off, 0.0) {
            return mismatch(
                match first {
                    Some(a) => format!("equally spaced, the first at {a}°"),
                    None => "equally spaced".to_owned(),
                },
                format!("a hole at {:.3}°", angle(p)),
            );
        }
        slots.push(k.rem_euclid(n));
    }
    slots.sort_unstable_by(f64::total_cmp);
    slots.dedup();
    if slots.len() == at.len() {
        Ok(())
    } else {
        mismatch("equally spaced", "two holes in one place")
    }
}

impl Interface {
    /// For a face carrying a groove's pitch circle (`:pcd`, the belt row):
    /// whether `shape`, the solid the face is of, has the groove there, a
    /// cylinder of the pitch circle's diameter about the face's normal,
    /// through the face's centre, running across the face's plane (the
    /// groove's floor; T6.6, cad-core-016). On a datum plane, `plane` is
    /// the datum's (a point in it, its normal), not the face's it was made
    /// from. Any other interface: `Ok`.
    pub fn check_pitch(
        &self,
        set: &ElementSet,
        shape: &Shape,
        plane: Option<(Vec3, Vec3)>,
    ) -> Result<(), Mismatch> {
        let Some(Layout::Pitch { pcd }) = self.layout else {
            return Ok(());
        };
        let face = || {
            let (normal, _) = common_plane(set)?;
            Some((set.faces.first()?.centre, normal))
        };
        let Some((through, normal)) = plane.or_else(face) else {
            return Ok(());
        };
        let floors = shape.faces.iter().any(|f| {
            let Surface::Cylinder {
                axis,
                radius,
                point,
            } = f.surface
            else {
                return false;
            };
            let off = sub(through, point);
            let t = dot(off, axis);
            let perp = sub(off, [axis[0] * t, axis[1] * t, axis[2] * t]);
            let along: Vec<f64> = shape
                .edges
                .iter()
                .filter(|e| e.faces.contains(&f.name))
                .flat_map(|e| match e.curve {
                    Curve::Circle { centre, .. } => vec![dot(sub(centre, point), axis)],
                    Curve::Line { from, to } => {
                        vec![dot(sub(from, point), axis), dot(sub(to, point), axis)]
                    }
                    Curve::Other => Vec::new(),
                })
                .collect();
            let lo = along.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = along.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            near(2.0 * radius, pcd)
                && near(dot(axis, normal).abs(), 1.0)
                && dot(perp, perp).sqrt() <= 1e-6
                && lo - 1e-6 <= t
                && t <= hi + 1e-6
        });
        if floors {
            Ok(())
        } else {
            mismatch(
                format!("a groove's floor {} across the face's plane", diameter(pcd)),
                "no groove of that diameter about the face's normal",
            )
        }
    }

    /// Whether the topology the reference resolved to is of the interface's
    /// kind and size. `largest_circle`, for a shoulder, is the diameter of the
    /// largest circle bounding its face, which the caller reads from the shape.
    pub fn check(&self, set: &ElementSet, largest_circle: Option<f64>) -> Result<(), Mismatch> {
        let kind = self.kind.name();
        match self.kind {
            // the seven kinds of a brief (cad-core-100): said in a brief, no
            // drawn interface is one yet
            InterfaceKind::Hinge
            | InterfaceKind::Slideway
            | InterfaceKind::Spline
            | InterfaceKind::Clamp
            | InterfaceKind::Eye
            | InterfaceKind::RopeEnd
            | InterfaceKind::Rope
            | InterfaceKind::Sheave
            | InterfaceKind::Cleat => mismatch(
                format!("a drawn interface; a {kind} is said in a brief and is not drawn yet"),
                format!("a {kind}"),
            ),
            // a seat of several faces is their common plane (T4.2); a dog
            // ring is the plane its dogs engage in (the dog row, T7.5b)
            InterfaceKind::Face | InterfaceKind::Dog => match common_plane(set) {
                Some(_) => Ok(()),
                None => mismatch(
                    "one plane",
                    format!("{} elements, not on one plane", set.names.len()),
                ),
            },
            InterfaceKind::Shoulder => {
                let ([only], Some(d)) = (set.faces.as_slice(), largest_circle) else {
                    return mismatch("one planar face bounded by a circle", "something else");
                };
                if !matches!(only.surface, Surface::Plane { .. }) {
                    return mismatch("a planar face", "a face that is not planar");
                }
                self.size(d)
            }
            InterfaceKind::Axis => {
                let rounds = rounds(set).unwrap_or_default();
                let Some(first) = rounds.first() else {
                    return mismatch("a round face or edge", "a face or edge that is not round");
                };
                if rounds.iter().all(|r| coaxial(first, r)) {
                    Ok(())
                } else {
                    mismatch(
                        "one axis",
                        format!("{} rounds on different axes", rounds.len()),
                    )
                }
            }
            InterfaceKind::Bore | InterfaceKind::Journal => {
                let rounds = rounds(set).unwrap_or_default();
                if rounds.is_empty() {
                    return mismatch(
                        format!("the cylinder of a {kind}"),
                        "a face or edge that is not round",
                    );
                }
                let inside = self.kind == InterfaceKind::Bore;
                if rounds.iter().any(|r| r.inward.is_some_and(|i| i != inside)) {
                    return mismatch(
                        format!("a {kind}"),
                        if inside {
                            "an outside cylinder (a journal)"
                        } else {
                            "an inside cylinder (a bore)"
                        },
                    );
                }
                let (_, _, radius) = one_circle(&rounds, inside)?;
                self.size(2.0 * radius)
            }
            // a gear: one outside cylinder, its tip (or root) circle about the
            // pitch circle; the tooth form is not modelled (the helix ruling)
            InterfaceKind::Gear => {
                let rounds = rounds(set).unwrap_or_default();
                if rounds.is_empty() {
                    return mismatch("the cylinder of a gear", "a face or edge that is not round");
                }
                if rounds.iter().any(|r| r.inward == Some(true)) {
                    return mismatch("an outside cylinder", "an inside cylinder (a bore)");
                }
                let (_, _, radius) = one_circle(&rounds, false)?;
                match self.layout.and_then(Layout::gear) {
                    Some((pcd, _)) if pcd / 2.0 > radius + 1e-6 => mismatch(
                        format!("a cylinder at least the pitch circle, Ø{pcd}"),
                        format!("a cylinder of Ø{}", 2.0 * radius),
                    ),
                    Some(_) | None => Ok(()),
                }
            }
            InterfaceKind::BoltCircle | InterfaceKind::BoltPattern => {
                let rounds = rounds(set).unwrap_or_default();
                let Some(first) = rounds.first() else {
                    return mismatch("the walls of holes", "a face or edge that is not round");
                };
                if rounds.iter().any(|r| r.inward == Some(false)) {
                    return mismatch("holes", "an outside cylinder");
                }
                if let Some(n) = self.layout.and_then(Layout::count)
                    && usize::try_from(n).ok() != Some(rounds.len())
                {
                    return mismatch(format!("{n} holes"), format!("{} holes", rounds.len()));
                }
                if !rounds.iter().all(|r| near(r.radius, first.radius)) {
                    return mismatch("holes of one size", "holes of different sizes");
                }
                self.size(2.0 * first.radius)?;
                // the centres, in the plane square to the holes' axis
                let (u, v) = crate::frame::square_to(signed(first.axis));
                let at: Vec<(f64, f64)> = rounds
                    .iter()
                    .map(|r| (dot(r.point, u), dot(r.point, v)))
                    .collect();
                match self.layout {
                    Some(Layout::Pattern { across, by, .. }) => on_rectangle(&at, across, by),
                    Some(Layout::Row { pitch, .. }) => on_row(&at, pitch),
                    Some(Layout::Circle { pcd, at: from, .. }) => on_circle(&at, pcd, from),
                    Some(Layout::Pitch { .. } | Layout::Cone { .. } | Layout::Gear { .. })
                    | None => Ok(()),
                }
            }
            InterfaceKind::Taper => {
                let cones: Option<Vec<(Vec3, Vec3, f64)>> = set
                    .faces
                    .iter()
                    .map(|f| match f.surface {
                        Surface::Cone {
                            axis,
                            point,
                            half_angle,
                            ..
                        } => Some((axis, point, half_angle)),
                        Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Other => None,
                    })
                    .collect();
                let Some(cones) = cones.filter(|c| !c.is_empty()) else {
                    return mismatch("the cone of a taper", "a face that is not a cone");
                };
                let Some(&(axis, point, half)) = cones.first() else {
                    return mismatch("the cone of a taper", "a face that is not a cone");
                };
                let one = cones.iter().all(|(a, p, h)| {
                    let r = Round {
                        point: *p,
                        axis: *a,
                        radius: 0.0,
                        inward: None,
                    };
                    let first = Round {
                        point,
                        axis,
                        radius: 0.0,
                        inward: None,
                    };
                    coaxial(&first, &r) && (h.abs() - half.abs()).abs() < 1e-9
                });
                if !one {
                    return mismatch("one cone", format!("{} cones", cones.len()));
                }
                let included = 2.0 * half.abs().to_degrees();
                if let Some(angle) = self.layout.and_then(Layout::cone)
                    && (angle - included).abs() > ANGLE_TOL
                {
                    return mismatch(
                        format!("a cone of {angle}° included"),
                        format!("one of {}°", mm(included)),
                    );
                }
                // the gauge line is at the cone's large end (ISO 702-2)
                match largest_circle {
                    Some(d) => self.size(d),
                    None => mismatch("a cone bounded by a circle", "something else"),
                }
            }
        }
    }

    fn size(&self, found: f64) -> Result<(), Mismatch> {
        match self.nominal {
            Some(d) if !near(d, found) => mismatch(diameter(d), diameter(found)),
            Some(_) | None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row (cad-core-025-R2 OQ1(a)): the centres in one line, each pitch
    /// from the next, in any order; off the line, or unevenly spaced, not.
    #[test]
    fn a_row_is_centres_in_a_line_each_pitch_from_the_next() {
        assert!(on_row(&[(0.0, 0.0), (80.0, 0.0), (40.0, 0.0)], 40.0).is_ok());
        assert!(on_row(&[(0.0, 0.0), (30.0, 40.0), (60.0, 80.0)], 50.0).is_ok());
        assert!(on_row(&[(0.0, 0.0), (40.0, 0.0), (80.0, 1.0)], 40.0).is_err());
        assert!(on_row(&[(0.0, 0.0), (30.0, 0.0), (80.0, 0.0)], 40.0).is_err());
    }

    /// A thread is `M` or `Tr`, its major diameter, `x`, its pitch (T6.3);
    /// anything else is refused saying what one is, and a pitch of 0 too.
    #[test]
    fn a_thread_is_read_from_its_designation() {
        let tr = Thread::parse("Tr16x4").unwrap();
        assert_eq!((tr.major(), tr.pitch()), (16.0, 4.0));
        assert_eq!(tr.designation(), "Tr16x4");
        let m = Thread::parse("M16x1.5").unwrap();
        assert_eq!(
            (m.major(), m.pitch(), m.designation()),
            (16.0, 1.5, "M16x1.5".to_owned())
        );
        assert_ne!(Thread::parse("M16x4"), Ok(tr));
        for (bad, why) in [
            ("UNC16x4", "metric"),
            ("Acme16x4", "trapezoidal"),
            ("M16", "`x` between"),
            ("Trx4", "`x` between"),
            ("M16x-2", "`x` between"),
            ("M16xfine", "`x` between"),
            ("Tr16x0", "pitch is more than 0"),
            ("M0x2", "major diameter is more than 0"),
        ] {
            let e = Thread::parse(bad).unwrap_err();
            assert!(e.contains(why), "{bad}: {e}");
        }
    }

    #[test]
    fn the_fit_table_holds_the_common_classes() {
        let h7 = Fit::parse("H7").unwrap();
        assert!(h7.for_hole());
        assert_eq!(h7.grade(), 7);
        let g6 = Fit::parse("g6").unwrap();
        assert!(!g6.for_hole());
        assert_eq!(Fit::parse("JS7").map(Fit::grade), Some(7));
        assert_eq!(Fit::parse("H5"), None);
        assert_eq!(Fit::parse("Q7"), None);
        assert_eq!(Fit::parse("h"), None);
    }

    #[test]
    fn a_pitch_circle_is_equal_spacing_at_one_radius() {
        let six = |r: f64, from: f64| -> Vec<(f64, f64)> {
            (0..6)
                .map(|k| {
                    let a = (from + 60.0 * f64::from(k)).to_radians();
                    (10.0 + r * a.cos(), 5.0 + r * a.sin())
                })
                .collect()
        };
        assert_eq!(on_circle(&six(30.0, 0.0), 60.0, Some(0.0)), Ok(()));
        // any of the six is the first; 30° is between two
        assert_eq!(on_circle(&six(30.0, 0.0), 60.0, Some(120.0)), Ok(()));
        assert!(on_circle(&six(30.0, 0.0), 60.0, Some(30.0)).is_err());
        assert_eq!(on_circle(&six(30.0, 15.0), 60.0, None), Ok(()));
        assert_eq!(
            on_circle(&six(30.0, 0.0), 64.0, None),
            mismatch(
                "on a Ø64 pitch circle",
                "on a Ø60 pitch circle, its radius -2 mm from the declared Ø64's"
            )
        );
        // a hair off: the whole millimetre of the diameter rounds it away, so the message says how far
        assert_eq!(
            on_circle(&six(30.0, 0.0), 60.0 + 2.0e-5, None),
            mismatch(
                "on a Ø60 pitch circle",
                "on a Ø60 pitch circle, its radius -0.00001 mm from the declared Ø60's"
            )
        );
        // one hole moved round by 10° is not equal spacing
        let mut odd = six(30.0, 0.0);
        let a = 70f64.to_radians();
        odd[1] = (10.0 + 30.0 * a.cos(), 5.0 + 30.0 * a.sin());
        assert!(on_circle(&odd, 60.0, None).is_err());
        // the rectangle: its extents, in either order
        let feet = [(20.0, 15.0), (100.0, 15.0), (20.0, 65.0), (100.0, 65.0)];
        assert_eq!(on_rectangle(&feet, 50.0, 80.0), Ok(()));
        assert!(on_rectangle(&feet, 90.0, 50.0).is_err());
    }

    fn face(name: &str, surface: Surface, inward: bool) -> crate::topology::FaceInfo {
        crate::topology::FaceInfo {
            name: crate::topology::ElementName::new(name),
            surface,
            centre: [0.0; 3],
            boundary: [0.0; 3],
            area: 1.0,
            origin: crate::topology::Origin::Lateral,
            inward,
            bounds: None,
            source: None,
            from: None,
            carved: false,
        }
    }

    fn sized(kind: InterfaceKind, d: f64) -> Interface {
        Interface::new("i".into(), kind, RefId(0), Some(d), None, None)
    }

    /// A composite interface (T4.2): five lobes of Ø48, their axes 4 out
    /// from the centre, are one bore whose nominal is the circle inscribed
    /// in them, Ø40; a journal of lobes, or two lobes, is not one circle.
    #[test]
    fn a_lobed_bore_is_one_bore_of_its_inscribed_circle() {
        let lobes: Vec<_> = (0..5)
            .map(|k| {
                let a = (f64::from(k) * 72.0 - 90.0).to_radians();
                face(
                    &format!("Face{k}"),
                    Surface::Cylinder {
                        axis: [0.0, 0.0, 1.0],
                        radius: 24.0,
                        point: [4.0 * a.cos(), 4.0 * a.sin(), 0.0],
                    },
                    true,
                )
            })
            .collect();
        let set = ElementSet::of_faces(crate::board::NodeId(0), lobes.clone());
        assert_eq!(sized(InterfaceKind::Bore, 40.0).check(&set, None), Ok(()));
        let (centre, _, r) = set.one_circle(true).unwrap();
        assert!(near(r, 20.0) && centre.iter().all(|c| c.abs() < 1e-9));
        assert_eq!(
            sized(InterfaceKind::Bore, 42.0).check(&set, None),
            mismatch("Ø42", "Ø40")
        );
        let two = ElementSet::of_faces(crate::board::NodeId(0), lobes[..2].to_vec());
        assert!(sized(InterfaceKind::Bore, 40.0).check(&two, None).is_err());
        let outside: Vec<_> = lobes
            .into_iter()
            .map(|mut f| {
                f.inward = false;
                f
            })
            .collect();
        let journal = ElementSet::of_faces(crate::board::NodeId(0), outside);
        assert!(
            sized(InterfaceKind::Journal, 40.0)
                .check(&journal, None)
                .is_err()
        );
    }

    /// A seat of several faces is their common plane; faces on two planes
    /// are not one seat.
    #[test]
    fn a_seat_of_several_faces_is_their_common_plane() {
        let plane = |offset: f64| Surface::Plane {
            normal: [0.0, 0.0, 1.0],
            offset,
        };
        let seat = Interface::new("s".into(), InterfaceKind::Face, RefId(0), None, None, None);
        let two = ElementSet::of_faces(
            crate::board::NodeId(0),
            vec![
                face("Face1", plane(10.0), false),
                face("Face2", plane(10.0), false),
            ],
        );
        assert_eq!(seat.check(&two, None), Ok(()));
        let stepped = ElementSet::of_faces(
            crate::board::NodeId(0),
            vec![
                face("Face1", plane(10.0), false),
                face("Face2", plane(12.0), false),
            ],
        );
        assert!(seat.check(&stepped, None).is_err());
    }

    #[test]
    fn kinds_read_by_name() {
        for k in InterfaceKind::ALL {
            assert_eq!(InterfaceKind::parse(k.name()), Some(k));
        }
        assert!(!InterfaceKind::Face.sized());
        assert!(!InterfaceKind::Axis.sized());
    }
}
