//! The assembly's DoF ledger (V&S: CAD fundamentals, the assembly row; Law 9)
//! over the mate tree. Six degrees of freedom per instance, a rigid part;
//! six taken by `ground`; and between each pair of instances mated, what the
//! joint their mates make together removes, by the mate table: a journal in a
//! bore or an axis on an axis 4 (cylindrical), a face on a face 3 (planar), a
//! bolt layout 5 (prismatic: the slide along the holes remains); a journal or
//! axis with a face on the same pair is a revolute joint (5), a bolt layout
//! with its seat face a fixed one (6) (V&S: Joints by mate pair); two faces
//! whose normals are not parallel a prismatic one (5), the slide along the
//! line their planes meet in, and a journal or axis with a face along it (a
//! key on a flat) a prismatic one, free along the axis only (cad-core-012
//! ruling 3, T6.2); a threaded journal in a bore threaded alike a helical
//! one (5), the turn about the axis carrying the travel along it by the lead
//! (T6.3); three faces whose normals span space a fixed one (6), a block in
//! a corner (a key in its keyway: its floor, its side, its end; T6.4). Anything
//! else on one pair is over-constrained, or not yet solved (Law 8). A mate
//! between two instances already joined through others closes a loop: the
//! tree places from its first path (nearest the ground, then in board
//! order) and the redundant mate is verified against that placement,
//! reported Consistent or Inconsistent, never used to place and never
//! counted (cad-core-005 ruling 3). A grounded instance is always a root:
//! two grounded instances a part runs between (the feed's two bearing
//! blocks) place it from the first, and its mate to the second is verified.
//!
//! Grübler–Kutzbach is necessary, not sufficient: a ledger that balances
//! says the counts are right, not that the mates can be met together.

use board_core::api::{Handle, Ops};
use std::collections::BTreeMap;

use crate::assembly::{InstanceId, InterfaceGeometry, PartSource};
use crate::board::Board;
use crate::dof::{MateKind, RIGID_PART_DOF};
use crate::interface::InterfaceKind;
use crate::mate::{Mate, MateId, MateRefusal, Mating};
use crate::rigid::{
    Mat, across, add, angle_about, apply, compose, cross, length, of_placement, onto, parallel,
    scale, sub, to_placement, turn, unit,
};
use crate::table::Fact;
use crate::topology::{Vec3, dot};

/// What the report says of the ledger: the counts are necessary, not sufficient.
pub const NECESSARY_NOT_SUFFICIENT: &str = "Grübler–Kutzbach is necessary, not sufficient: the ledger says the counts are right, not that the mates can all be met (the solver says that)";

/// How the second of a pair's two mates lies to the first, where their
/// geometry is given: a face whose normal crosses the first face's, or a face
/// along the axis (its normal square to it), runs along a freedom the other
/// leaves (T6.2); one square to it does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lie {
    /// Along the freedom the other leaves: the pair slides (prismatic).
    Along,
    /// Square to it: a face across an axis (revolute), or two faces parallel.
    Square,
    /// Two axes parallel, square to the face and apart: a dowel pair, the
    /// second pin taking the turn about the first (cad-core-023 S3).
    Apart,
    /// Not known yet: a tbd part's, or a part not built.
    Unknown,
}

/// How the mates on one pair lie, read from one instance's interfaces (both
/// in its own frame, so where it is placed does not matter).
pub(crate) fn lie(mates: &[&Mate]) -> Lie {
    let Some(of) = mates.first().map(|m| m.ends()[0].instance()) else {
        return Lie::Unknown;
    };
    let mine = |m: &&Mate| {
        m.ends()
            .iter()
            .find(|e| e.instance() == of)
            .and_then(|e| e.interface().geometry.clone())
    };
    // one face mated twice is parallel to itself, its geometry given or not
    let names: Vec<&str> = mates
        .iter()
        .filter_map(|m| m.ends().iter().find(|e| e.instance() == of))
        .map(|e| e.interface().name.as_str())
        .collect();
    if let [a, b] = names.as_slice()
        && a == b
    {
        return Lie::Square;
    }
    let normal = |g: &InterfaceGeometry| match g {
        InterfaceGeometry::Plane(p) => unit(p.normal),
        InterfaceGeometry::Cylinder(c) | InterfaceGeometry::Cone(c) => unit(c.direction),
        InterfaceGeometry::Holes(_) => None,
    };
    let Some(gs) = mates.iter().map(mine).collect::<Option<Vec<_>>>() else {
        return Lie::Unknown;
    };
    match gs.as_slice() {
        // three faces: a corner where their normals span space, else no joint
        [
            a @ InterfaceGeometry::Plane(_),
            b @ InterfaceGeometry::Plane(_),
            c @ InterfaceGeometry::Plane(_),
        ] => match (normal(a), normal(b), normal(c)) {
            (Some(x), Some(y), Some(z)) if dot(cross(x, y), z).abs() > VERIFY_TOL => Lie::Along,
            (Some(_), Some(_), Some(_)) => Lie::Square,
            _ => Lie::Unknown,
        },
        three @ [_, _, _] => dowels(three),
        [a, b] => match (normal(a), normal(b)) {
            (Some(x), Some(y)) => {
                let both_planes = matches!(
                    (a, b),
                    (InterfaceGeometry::Plane(_), InterfaceGeometry::Plane(_))
                );
                match (both_planes, parallel(x, y), dot(x, y).abs() < VERIFY_TOL) {
                    (true, false, _) | (false, _, true) => Lie::Along,
                    (true, true, _) | (false, _, false) => Lie::Square,
                }
            }
            (None, _) | (_, None) => Lie::Unknown,
        },
        _ => Lie::Unknown,
    }
}

/// How a face and two journals lie (the dowel pair, cad-core-023 S3): the
/// axes parallel, square to the face and apart; on one line, or crossing,
/// no pair of dowels.
fn dowels(gs: &[InterfaceGeometry]) -> Lie {
    let mut faces = Vec::new();
    let mut axes = Vec::new();
    for g in gs {
        match g {
            InterfaceGeometry::Plane(p) => faces.push(p.normal),
            InterfaceGeometry::Cylinder(c) => axes.push((c.point, c.direction)),
            InterfaceGeometry::Cone(_) | InterfaceGeometry::Holes(_) => return Lie::Unknown,
        }
    }
    let ([n], [(p, d), (q, e)]) = (faces.as_slice(), axes.as_slice()) else {
        return Lie::Unknown;
    };
    let (Some(n), Some(d), Some(e)) = (unit(*n), unit(*d), unit(*e)) else {
        return Lie::Unknown;
    };
    if parallel(d, e) && parallel(n, d) && length(across(sub(*q, *p), d)) > VERIFY_TOL {
        Lie::Apart
    } else {
        Lie::Square
    }
}

/// Whether `m` is a second journal in a bore on its pair, on the axis of
/// one before it there (cad-core-023 P8: a spindle's two journals in one
/// line-bored bore): verified, not counted, as a loop's mate is. On the axis:
/// one end the same interface as before (one bore holds one axis), or both
/// ends' cylinders on one line, each in its own instance's frame; both ends
/// the same as before is the one mate twice, not a second journal.
fn coaxial_again(earlier: &[&Mate], m: &Mate) -> bool {
    m.mating() == Mating::JournalInBore
        && earlier
            .iter()
            .any(|e| e.mating() == Mating::JournalInBore && one_axis(e, m))
}

fn one_axis(a: &Mate, b: &Mate) -> bool {
    let ends: Vec<(&crate::mate::MateEnd, &crate::mate::MateEnd)> = a
        .ends()
        .iter()
        .filter_map(|x| {
            b.ends()
                .iter()
                .find(|y| y.instance() == x.instance())
                .map(|y| (x, y))
        })
        .collect();
    if ends.len() != 2 {
        return false;
    }
    let same = |(x, y): &(&crate::mate::MateEnd, &crate::mate::MateEnd)| {
        x.interface().name == y.interface().name
    };
    let lined = |(x, y): &(&crate::mate::MateEnd, &crate::mate::MateEnd)| match (
        &x.interface().geometry,
        &y.interface().geometry,
    ) {
        (Some(InterfaceGeometry::Cylinder(p)), Some(InterfaceGeometry::Cylinder(q))) => {
            match (unit(p.direction), unit(q.direction)) {
                (Some(d), Some(e)) => {
                    parallel(d, e) && length(across(sub(q.point, p.point), d)) <= VERIFY_TOL
                }
                (None, _) | (_, None) => false,
            }
        }
        (Some(_) | None, _) => false,
    };
    // the same journal in the same bore again is no second journal: counted,
    // and refused where it takes the pair past six
    !ends.iter().all(same) && (ends.iter().any(same) || ends.iter().all(lined))
}

/// The joint the mates on one pair make together, by the mate table: the
/// removal, or why the pair is refused.
pub(crate) fn joint(matings: &[Mating], lie: Lie) -> Result<MateKind, Combine> {
    use Mating::*;
    let face_and = |other: Mating| {
        matings.len() == 2 && matings.contains(&FaceOnFace) && matings.contains(&other)
    };
    match matings {
        [one] => return Ok(one.joint()),
        // two faces crossing: the slide along the line their planes meet in
        // (a tongue in a track, a dovetail); parallel, no joint the solver
        // places. Not known yet, the row's reading, met or refused when placed
        [FaceOnFace, FaceOnFace] if lie != Lie::Square => return Ok(MateKind::Prismatic),
        // three faces in a corner (a key in its keyway): fixed; not known
        // yet, the row's reading, met or refused when placed (T6.4)
        [FaceOnFace, FaceOnFace, FaceOnFace] if lie != Lie::Square => {
            return Ok(MateKind::Fixed);
        }
        // a face along the axis (a key on a flat): free along the axis only;
        // across it, a shoulder on a face (revolute)
        _ if (face_and(JournalInBore) || face_and(AxisOnAxis)) && lie == Lie::Along => {
            return Ok(MateKind::Prismatic);
        }
        _ if face_and(JournalInBore) || face_and(AxisOnAxis) => return Ok(MateKind::Revolute),
        // a taper with its flange face: the D1 location, fixed (cad-core-023
        // S4); the face along the cone's axis is no flange
        _ if face_and(Tapers) && lie != Lie::Along => return Ok(MateKind::Fixed),
        _ if face_and(BoltPatterns) || face_and(BoltCircles) => return Ok(MateKind::Fixed),
        // a dowel pair on its face (cad-core-023 S3, ruled 2026-10-27): the
        // round pin locates, the relieved pin takes the turn about it, fixed;
        // a clamp layout after it is a further fastening, verified. Not known
        // yet, the row's reading, met or refused when placed
        _ if matings.len() == 3
            && matings.iter().filter(|m| **m == FaceOnFace).count() == 1
            && matings.iter().filter(|m| **m == JournalInBore).count() == 2
            && matches!(lie, Lie::Apart | Lie::Unknown) =>
        {
            return Ok(MateKind::Fixed);
        }
        // a journal pressed in against a shoulder: the face locates it along
        // the axis, and it is fixed either way
        _ if face_and(Pressed) => return Ok(MateKind::Fixed),
        _ => {}
    }
    let removes = matings
        .iter()
        .fold(0_u32, |n, m| n.saturating_add(m.joint().removes()));
    if removes > RIGID_PART_DOF {
        Err(Combine::Over(removes))
    } else {
        Err(Combine::Unsolved)
    }
}

/// Why the mates on one pair make no joint of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Combine {
    /// They remove more than the six one instance has against another.
    Over(u32),
    /// They count to six or fewer, but are not a joint the solver places.
    Unsolved,
}

/// The frame's axis a direction lies along, if it lies along one: 0, 1 or 2
/// for x, y or z.
fn frame_axis(d: Vec3) -> Option<usize> {
    d.iter().position(|c| (c.abs() - 1.0).abs() < 1e-9)
}

/// What a prismatic joint slides by: the holes of a bolt layout alone, two
/// faces crossing, or an axis and a face along it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slide {
    Holes,
    Faces,
    Axis,
}

/// What the mates on a pair would slide by, were they prismatic.
fn slide(matings: &[Mating]) -> Slide {
    if matings.iter().any(|m| {
        matches!(
            m,
            Mating::JournalInBore | Mating::AxisOnAxis | Mating::Threaded | Mating::Tapers
        )
    }) {
        Slide::Axis
    } else if matings.iter().all(|m| *m == Mating::FaceOnFace) {
        Slide::Faces
    } else {
        Slide::Holes
    }
}

/// The freedom a joint leaves, named in the assembly's axes where the line
/// it is named by is one of them, else by the face, the axis or the line:
/// a planar joint's by the face it seats on (the tailstock on the way: along
/// x, along y, about z), a cylindrical, revolute or keyed one's by its axis,
/// a slide on two faces by the line they meet in (T6.1, cad-core-012 rulings
/// 1 and 2); a bolt layout alone's along the holes; a helical one's along
/// its axis by its lead per turn about it (T6.3).
fn freedoms(
    joint: Option<MateKind>,
    line: Option<Vec3>,
    slide: Slide,
    lead: Option<f64>,
) -> Vec<String> {
    let axis = line.and_then(frame_axis);
    if let (Some(MateKind::Screw), Some(lead)) = (joint, lead) {
        let along = match axis {
            Some(0) => "x",
            Some(1) => "y",
            Some(2) => "z",
            Some(_) | None => "the axis",
        };
        return vec![format!("along {along} by {lead} mm per turn about {along}")];
    }
    named(joint, axis, slide)
        .iter()
        .map(|f| (*f).to_owned())
        .collect()
}

/// The freedoms a joint leaves, by its kind and the frame axis its line is.
fn named(joint: Option<MateKind>, axis: Option<usize>, slide: Slide) -> &'static [&'static str] {
    match joint {
        None => &[
            "along x", "along y", "along z", "about x", "about y", "about z",
        ],
        Some(MateKind::Planar) => match axis {
            Some(0) => &["along y", "along z", "about x"],
            Some(1) => &["along x", "along z", "about y"],
            Some(2) => &["along x", "along y", "about z"],
            Some(_) | None => &[
                "along the face",
                "along the face, square to that",
                "about the face's normal",
            ],
        },
        Some(MateKind::Cylindrical) => match axis {
            Some(0) => &["along x", "about x"],
            Some(1) => &["along y", "about y"],
            Some(2) => &["along z", "about z"],
            Some(_) | None => &["along the axis", "about the axis"],
        },
        Some(MateKind::Revolute) => match axis {
            Some(0) => &["about x"],
            Some(1) => &["about y"],
            Some(2) => &["about z"],
            Some(_) | None => &["about the axis"],
        },
        Some(MateKind::Prismatic) => match (slide, axis) {
            (Slide::Holes, _) => &["along the holes"],
            (Slide::Faces | Slide::Axis, Some(0)) => &["along x"],
            (Slide::Faces | Slide::Axis, Some(1)) => &["along y"],
            (Slide::Faces | Slide::Axis, Some(2)) => &["along z"],
            (Slide::Faces, Some(_) | None) => &["along the line the faces meet in"],
            (Slide::Axis, Some(_) | None) => &["along the axis"],
        },
        Some(MateKind::Screw) => &["along and about the axis together"],
        Some(MateKind::Ball) => &["about x", "about y", "about z"],
        Some(MateKind::PointOnPlane) => &[
            "along the plane",
            "along the plane, square to that",
            "about x",
            "about y",
            "about z",
        ],
        Some(MateKind::Fixed) => &[],
    }
}

/// An instance in the mate tree: how it is held, and the freedom it has left.
#[derive(Clone, Debug, PartialEq)]
pub struct Mobility {
    instance: InstanceId,
    /// The instance it is mated to, nearer the ground; `None` for the
    /// grounded one and the first of a group that is not grounded.
    parent: Option<InstanceId>,
    /// The joint with its parent; `None` where it has none.
    joint: Option<MateKind>,
    /// Fixed where it is (`ground`).
    grounded: bool,
    /// Held only by mates that wait on a tbd part's interface: not placed
    /// until it is designed, its freedoms predicted from the mates' kinds
    /// (Law 12; ruled 2026-10-27 on cad-core-023 S2).
    pending: bool,
    /// The mates between it and its parent, in the order written.
    mates: Vec<MateId>,
    /// The line its freedoms are named by, in the assembly's frame, where its
    /// parent is placed and the interfaces resolved: a planar joint's seat
    /// normal, an axis, or the line two faces meet in.
    line: Option<Vec3>,
    /// What a prismatic joint slides by.
    slide: Slide,
    /// A helical joint's lead, in mm per turn: its thread's pitch.
    lead: Option<f64>,
    /// The locked-freedom row (S3c): a revolute or prismatic joint held at
    /// its nominal by a clamp or cams after it; `Some` with the nominal where
    /// the instance and its parent are placed (`0 deg`, `600 mm`), `Some("")`
    /// before they are.
    locked: Option<String>,
}

impl Mobility {
    pub fn instance(&self) -> InstanceId {
        self.instance
    }

    /// The degrees of freedom it has left against its parent (or in space).
    pub fn dof(&self) -> u32 {
        if self.grounded {
            return 0;
        }
        // a pending joint's removal is predicted from its mates' kinds, as
        // the check's over-constraint count reads them (cad-core-023 S2)
        match self.removal() {
            Some(j) => RIGID_PART_DOF.saturating_sub(j.removes()),
            None => RIGID_PART_DOF,
        }
    }

    /// What its joint removes, as the ledger counts it: a locked joint's
    /// freedom is taken by its lock, so it removes what a fixed one does.
    pub(crate) fn removal(&self) -> Option<MateKind> {
        match (self.joint, &self.locked) {
            (Some(_), Some(_)) => Some(MateKind::Fixed),
            (j, None) | (j @ None, Some(_)) => j,
        }
    }

    /// Whether its joint's freedom is locked at its nominal by a clamp or
    /// cams (the locked-freedom row, S3c): counted removed, never placed by;
    /// a `place` along it is its nominal, as on a free one.
    pub fn locked(&self) -> bool {
        self.locked.is_some()
    }

    /// The freedoms it has left, named: by the frame axis its joint's line
    /// is where its parent is placed, else by the joint alone (a pending
    /// one's, predicted).
    pub fn freedoms(&self) -> Vec<String> {
        if self.grounded {
            return Vec::new();
        }
        let free = freedoms(self.joint, self.line, self.slide, self.lead);
        match &self.locked {
            None => free,
            Some(at) if at.is_empty() => free.into_iter().map(|f| format!("{f}, locked")).collect(),
            Some(at) => free
                .into_iter()
                .map(|f| format!("{f}, locked at {at}"))
                .collect(),
        }
    }

    /// Whether it waits on a tbd part's interface.
    pub fn pending(&self) -> bool {
        self.pending
    }

    /// The instance it is mated to nearer the ground; `None` for the
    /// grounded one and the first of a group not grounded.
    pub fn parent(&self) -> Option<InstanceId> {
        self.parent
    }

    #[cfg(test)]
    pub(crate) fn joint(&self) -> Option<MateKind> {
        self.joint
    }

    /// The mates between it and its parent, in the order written.
    pub fn mates(&self) -> &[MateId] {
        &self.mates
    }
}

/// A pair of instances, the lesser first.
fn pair(a: InstanceId, b: InstanceId) -> (InstanceId, InstanceId) {
    if a <= b { (a, b) } else { (b, a) }
}

/// Which group each instance is in, joined by the mates given and by ground.
struct Groups {
    of: BTreeMap<InstanceId, usize>,
}

impl Groups {
    fn new(board: &Board, mates: &[MateId]) -> Groups {
        let mut of: BTreeMap<InstanceId, usize> = BTreeMap::new();
        for (n, i) in board.iter::<InstanceId>().into_iter().enumerate() {
            of.insert(i, n);
        }
        // the ground is one group: every grounded instance is in it
        let ground = usize::MAX;
        let mut g = Groups { of };
        for i in board.iter::<InstanceId>() {
            if board
                .get(i)
                .is_some_and(crate::assembly::Instance::grounded)
            {
                g.join_group(i, ground);
            }
        }
        for m in mates.iter().filter_map(|m| board.get(*m)) {
            let [a, b] = m.ends();
            g.join(a.instance(), b.instance());
        }
        g
    }

    fn group(&self, i: InstanceId) -> Option<usize> {
        self.of.get(&i).copied()
    }

    fn join_group(&mut self, i: InstanceId, to: usize) {
        if let Some(from) = self.group(i) {
            for g in self.of.values_mut() {
                if *g == from {
                    *g = to;
                }
            }
        }
    }

    fn join(&mut self, a: InstanceId, b: InstanceId) {
        if let (Some(ga), Some(gb)) = (self.group(a), self.group(b)) {
            // the ground's group keeps its mark
            let (from, to) = if ga == usize::MAX { (gb, ga) } else { (ga, gb) };
            for g in self.of.values_mut() {
                if *g == from {
                    *g = to;
                }
            }
        }
    }

    fn grounded(&self, i: InstanceId) -> bool {
        self.group(i) == Some(usize::MAX)
    }
}

impl Board {
    /// The mates written between each pair, in the order written; a belt is
    /// on no pair's joint: it removes no freedom and never places, so it is
    /// always a loop's, verified (the belt row, cad-core-015 ruling 1).
    fn pairs(&self, mates: &[MateId]) -> BTreeMap<(InstanceId, InstanceId), Vec<MateId>> {
        let mut pairs: BTreeMap<_, Vec<MateId>> = BTreeMap::new();
        for id in mates {
            if let Some(m) = self.get(*id).filter(|m| m.coupling().is_none()) {
                let [a, b] = m.ends();
                pairs
                    .entry(pair(a.instance(), b.instance()))
                    .or_default()
                    .push(*id);
            }
        }
        pairs
    }

    fn instance_name(&self, i: InstanceId) -> String {
        self.get(i)
            .map_or_else(|| "?".to_owned(), |i| i.name().to_owned())
    }

    /// Whether a mate waits on what a placeholder has not declared: an
    /// interface of a tbd part, or a size its part left `?`; or on what a
    /// made part's own build left unresolved (ruling 3 on cad-asm-002).
    pub fn mate_pending(&self, mate: &Mate) -> bool {
        mate.ends().iter().any(|e| {
            let part = self.part_of(e.instance()).and_then(|p| self.get(p));
            let tbd = part.is_none_or(crate::assembly::Part::is_tbd);
            let o = e.interface();
            let unresolved = part
                .is_some_and(|p| matches!(p.source(), PartSource::Made { facts: Some(_), .. }))
                && o.geometry.is_none();
            let no_size = o.kind.sized() && o.nominal.is_none();
            let unlaid = matches!(
                o.kind,
                InterfaceKind::BoltCircle | InterfaceKind::BoltPattern
            ) && o.layout.is_none();
            tbd || no_size || unlaid || unresolved
        })
    }

    /// Whether the mate may be made: the mates on its pair make a joint of
    /// the table, within the six one instance has against another; and it
    /// closes no loop through other mates or the ground.
    pub(crate) fn admit_mate(&self, mate: &Mate) -> Result<(), MateRefusal> {
        let [a, b] = mate.ends();
        let (a, b) = (a.instance(), b.instance());
        // a belt closes a loop: its ends joined already, by other mates or
        // the ground (cad-core-016 ruling 3)
        if mate.coupling().is_some() {
            let others: Vec<MateId> = self
                .iter::<MateId>()
                .into_iter()
                .filter(|m| self.get(*m).is_some_and(|m| m.coupling().is_none()))
                .collect();
            let g = Groups::new(self, &others);
            return if g.group(a).is_some() && g.group(a) == g.group(b) {
                Ok(())
            } else {
                Err(MateRefusal::BeltOpen {
                    row: if mate.belt().is_some() {
                        "belt"
                    } else if mate.dog().is_some() {
                        "dog engagement"
                    } else {
                        "gear mesh"
                    },
                    a: self.instance_name(a),
                    b: self.instance_name(b),
                })
            };
        }
        let mates = self.iter::<MateId>();
        let pairs = self.pairs(&mates);
        if let Some(on) = pairs.get(&pair(a, b)) {
            // a second journal on the axis of one there already: verified
            // (cad-core-023 P8), and the pair's joint is read without it
            let earlier: Vec<&Mate> = on.iter().filter_map(|m| self.get(*m)).collect();
            if coaxial_again(&earlier, mate) {
                return Ok(());
            }
            let on = &self.counted(on);
            // a further fastening on a pair fixed already: verified
            if self.fastened(on) {
                return Ok(());
            }
            // a clamp or cams on a revolute or prismatic pair: its freedom
            // locked at its nominal (S3c), verified, never placed by
            if matches!(mate.mating(), Mating::BoltCircles | Mating::BoltPatterns) {
                let ms: Vec<&Mate> = on.iter().filter_map(|m| self.get(*m)).collect();
                let matings: Vec<Mating> = ms.iter().map(|m| m.mating()).collect();
                let turns_or_slides = matches!(
                    joint(&matings, lie(&ms)),
                    Ok(MateKind::Revolute | MateKind::Prismatic)
                );
                if turns_or_slides || self.locking(on).is_some() {
                    return Ok(());
                }
            }
            let mut matings: Vec<Mating> = on
                .iter()
                .filter_map(|m| self.get(*m).map(Mate::mating))
                .collect();
            matings.push(mate.mating());
            let mut ms: Vec<&Mate> = on.iter().filter_map(|m| self.get(*m)).collect();
            ms.push(mate);
            return match joint(&matings, lie(&ms)) {
                Ok(_) => Ok(()),
                Err(why) => Err(self.over(a, b, &matings, why)),
            };
        }
        let grounded = |i: InstanceId| self.get(i).is_some_and(crate::assembly::Instance::grounded);
        if grounded(a) && grounded(b) {
            return Err(MateRefusal::OverConstrained {
                instance: self.instance_name(b),
                why: format!(
                    "`{}` and `{}` are both grounded: a mate between them would take one below 0",
                    self.instance_name(a),
                    self.instance_name(b)
                ),
            });
        }
        // a mate between two instances joined already (one group) closes a
        // loop: it is made, and verified once the tree has placed them,
        // never placed by (`redundant_mates`, `verify`)
        Ok(())
    }

    /// Whether the mates on a pair fix it: a further fastening on it (the
    /// feed's right block bolted down where its left already is) removes
    /// nothing and is verified, as a loop's mate is (cad-core-014 ruling 3).
    fn fastened(&self, on: &[MateId]) -> bool {
        let ms: Vec<&Mate> = on.iter().filter_map(|m| self.get(*m)).collect();
        let matings: Vec<Mating> = ms.iter().map(|m| m.mating()).collect();
        joint(&matings, lie(&ms)) == Ok(MateKind::Fixed)
    }

    /// The mates on a pair its joint is read from: all of them, or, where
    /// they are more than a joint and the first few fix the pair, those; the
    /// rest are further fastenings, verified (`redundant_mates`).
    fn joining(&self, on: &[MateId]) -> Vec<MateId> {
        if let Some((head, _)) = self.locking(on) {
            return head;
        }
        let on = &self.counted(on);
        if self.fastened(on) {
            return on.to_vec();
        }
        (1..on.len())
            .filter_map(|k| on.get(..k))
            .find(|head| self.fastened(head))
            .unwrap_or(on)
            .to_vec()
    }

    /// The locked-freedom row (S3c): the mates on a pair that make a revolute
    /// or prismatic joint, and after them the clamps or cams (bolt layouts)
    /// that lock its freedom at its nominal; `None` where the pair is not so.
    /// The locks place nothing: each is verified where the joint put the
    /// instance, as a further fastening is (`redundant_mates`).
    fn locking(&self, on: &[MateId]) -> Option<(Vec<MateId>, Vec<MateId>)> {
        let on = self.counted(on);
        let bolted = |id: &MateId| {
            self.get(*id)
                .is_some_and(|m| matches!(m.mating(), Mating::BoltCircles | Mating::BoltPatterns))
        };
        let k = (1..on.len()).find(|k| on.get(*k..).is_some_and(|rest| rest.iter().all(bolted)))?;
        let (head, locks) = on.split_at(k);
        let ms: Vec<&Mate> = head.iter().filter_map(|m| self.get(*m)).collect();
        let matings: Vec<Mating> = ms.iter().map(|m| m.mating()).collect();
        matches!(
            joint(&matings, lie(&ms)),
            Ok(MateKind::Revolute | MateKind::Prismatic)
        )
        .then(|| (head.to_vec(), locks.to_vec()))
    }

    /// Where a locked joint holds its instance, from where it and its parent
    /// are placed: a turn's angle about the joint's axis, in degrees, or a
    /// slide's distance along its line, in mm; `None` until both are placed
    /// and the line is known.
    fn nominal(
        &self,
        parent: InstanceId,
        child: InstanceId,
        joint: Option<MateKind>,
        line: Option<Vec3>,
    ) -> Option<String> {
        let round = |v: f64| (v * 1000.0).round() / 1000.0 + 0.0;
        let (v, unit) = self.nominal_value(parent, child, joint?, line)?;
        Some(format!("{} {unit}", round(v)))
    }

    /// As [`nominal`](Board::nominal), the number and its unit (`deg`, `mm`).
    fn nominal_value(
        &self,
        parent: InstanceId,
        child: InstanceId,
        joint: MateKind,
        line: Option<Vec3>,
    ) -> Option<(f64, &'static str)> {
        let at = |i: InstanceId| {
            self.get(i)
                .filter(|i| i.grounded() || i.placed() || i.solved())
                .map(crate::assembly::Instance::placement)
        };
        let (p, c) = (at(parent)?, at(child)?);
        // the line read one way whichever way its faces' normals cross: its
        // first clear component positive, as a cone's axis is
        let Some(n) = line.and_then(unit).map(crate::assembly::signed) else {
            // an axis not known yet (a tbd's): the turn between the two
            // placements, its size; a slide's distance needs its line
            if joint != MateKind::Revolute {
                return None;
            }
            let (pm, cm) = (of_placement(&p), of_placement(&c));
            let trace: f64 = pm
                .iter()
                .zip(cm.iter())
                .flat_map(|(a, b)| a.iter().zip(b.iter()).map(|(x, y)| x * y))
                .sum();
            let angle = ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
            return Some((angle.to_degrees(), "deg"));
        };
        match joint {
            MateKind::Revolute => {
                // a direction square to the axis, as each placement turns it
                let u = unit(across(
                    if n[0].abs() < 0.9 {
                        [1.0, 0.0, 0.0]
                    } else {
                        [0.0, 1.0, 0.0]
                    },
                    n,
                ))?;
                let (pu, cu) = (apply(of_placement(&p), u), apply(of_placement(&c), u));
                Some((angle_about(pu, cu, n).to_degrees(), "deg"))
            }
            MateKind::Prismatic => Some((dot(sub(c.at(), p.at()), n), "mm")),
            MateKind::Fixed
            | MateKind::Cylindrical
            | MateKind::Planar
            | MateKind::Screw
            | MateKind::Ball
            | MateKind::PointOnPlane => None,
        }
    }

    /// A point on the axis a revolute joint turns about, where its parent
    /// is placed and its interfaces resolved.
    fn pivot(&self, parent: InstanceId, mates: &[MateId]) -> Option<Vec3> {
        let p = self.get(parent)?;
        mates
            .iter()
            .filter_map(|m| self.get(*m))
            .flat_map(|m| m.ends())
            .filter(|e| e.instance() == parent)
            .filter_map(|e| {
                site(
                    e.interface().geometry.as_ref()?,
                    of_placement(&p.placement()),
                    p.placement().at(),
                )
            })
            .find_map(|s| match s {
                Site::Axis { point, .. } | Site::Cone { point, .. } => Some(point),
                Site::Plane { .. } | Site::Holes { .. } => None,
            })
    }

    /// The board with `instance` moved along its one freedom (a turn or a
    /// slide, locked or not) to `end`, in the freedom's unit (degrees about
    /// the turn, mm along the slide, as its nominal is read), and every
    /// instance mated beyond it moved with it, rigidly: the board a travel's
    /// end is built from (`place :travel`, M4). Why not, where its mates
    /// leave it no one freedom, or its line is not known until its parts
    /// are made.
    pub fn swept(&self, instance: InstanceId, end: f64) -> Result<Board, String> {
        let tree = self.mobility();
        let m = tree
            .iter()
            .find(|m| m.instance() == instance)
            .ok_or("it is in no mate tree")?;
        let parent = m
            .parent()
            .ok_or("it is grounded, or the first of its group: no freedom travels")?;
        let joint = match m.joint {
            Some(j @ (MateKind::Revolute | MateKind::Prismatic)) => j,
            Some(_) | None => {
                return Err("its mates leave it no one turn or slide to travel".to_owned());
            }
        };
        let n = m
            .line
            .and_then(unit)
            .map(crate::assembly::signed)
            .ok_or("its freedom's line is not known until its parts are made")?;
        let (nominal, _) = self
            .nominal_value(parent, instance, joint, Some(n))
            .ok_or("it is not placed yet")?;
        let delta = end - nominal;
        let (turn_by, pivot, shift) = match joint {
            MateKind::Revolute => (
                turn(n, delta.to_radians()),
                self.pivot(parent, m.mates())
                    .ok_or("its axis is not known until its parts are made")?,
                [0.0; 3],
            ),
            MateKind::Prismatic
            | MateKind::Fixed
            | MateKind::Cylindrical
            | MateKind::Planar
            | MateKind::Screw
            | MateKind::Ball
            | MateKind::PointOnPlane => (IDENTITY, [0.0; 3], scale(n, delta)),
        };
        // it, and each instance whose parent moves, in the tree's order
        let mut moving = vec![instance];
        for t in &tree {
            if t.parent().is_some_and(|p| moving.contains(&p)) && !moving.contains(&t.instance()) {
                moving.push(t.instance());
            }
        }
        let mut b = self.clone();
        for id in moving {
            let Some(i) = self.get(id) else { continue };
            let p = i.placement();
            let at = add(add(apply(turn_by, sub(p.at(), pivot)), pivot), shift);
            let moved = to_placement(compose(turn_by, of_placement(&p)), at);
            let fact = if i.placed() {
                Fact::Placement(moved)
            } else {
                Fact::Placed(moved)
            };
            b.table.record_fact(id.key(), fact);
        }
        Ok(b)
    }

    /// The mates on a pair its joint counts: all but a second journal on the
    /// axis of one before it (cad-core-023 P8), which is verified there.
    fn counted(&self, on: &[MateId]) -> Vec<MateId> {
        let mut kept: Vec<MateId> = Vec::new();
        for id in on {
            let Some(m) = self.get(*id) else { continue };
            let earlier: Vec<&Mate> = kept.iter().filter_map(|k| self.get(*k)).collect();
            if !coaxial_again(&earlier, m) {
                kept.push(*id);
            }
        }
        kept
    }

    /// The mate placed the instance it holds (the solver solved that
    /// instance by it), or it closes a loop and was verified met there.
    pub(crate) fn mate_settled(&self, id: MateId) -> bool {
        self.mobility()
            .iter()
            .any(|m| m.mates().contains(&id) && self.get(m.instance()).is_some_and(|i| i.solved()))
            || self.verify(id) == Some(Verification::Consistent)
    }

    /// The mates the tree does not place by: each joins two instances the
    /// tree joins already, by another path (a closed loop). Verified, never
    /// used to place, never counted in the ledger.
    pub fn redundant_mates(&self) -> Vec<MateId> {
        let used: Vec<MateId> = self
            .mobility()
            .iter()
            .flat_map(|m| m.mates().to_vec())
            .collect();
        self.iter::<MateId>()
            .into_iter()
            .filter(|m| !used.contains(m))
            .collect()
    }

    /// A mate verified against where its two instances are (cad-core-005
    /// ruling 3): whether its two interfaces, placed, meet as the mate says;
    /// `None` while either is not placed (grounded, placed by hand or by the
    /// solver), waits on a tbd part, or has no geometry yet.
    pub fn verify(&self, id: MateId) -> Option<Verification> {
        let mate = self.get(id)?;
        if self.mate_pending(mate) {
            return None;
        }
        let placed = |e: &crate::mate::MateEnd| {
            let i = self.get(e.instance())?;
            if !(i.grounded() || i.placed() || i.solved()) {
                return None;
            }
            let g = e.interface().geometry.as_ref()?;
            let p = i.placement();
            site(g, of_placement(&p), p.at())
        };
        let [a, b] = mate.ends();
        let (a, b) = (placed(a)?, placed(b)?);
        // a mesh: the axes parallel at half the sum of the pitch circles
        if let Some(centres) = mate.centre_distance() {
            return Some(mesh(&a, &b, centres));
        }
        // an engagement: the two dog rings in one plane
        if mate.dog().is_some() {
            return Some(engaged(&a, &b));
        }
        Some(meet(&a, &b))
    }

    /// The dog rings of `instance` engaged where the board stands, each with
    /// the ring of another instance it lies in one plane with, named
    /// `instance.interface` (the dog row, T7.5b): read at a travel's ends, a
    /// sleeve's other selections are facts, not variants.
    pub fn engaged_dogs(&self, instance: InstanceId) -> Vec<(String, String)> {
        let rings = |i: InstanceId| -> Vec<(String, Site)> {
            let Some(inst) = self.get(i) else {
                return Vec::new();
            };
            let Some(PartSource::Made { facts: Some(f), .. }) = self
                .part_of(i)
                .and_then(|p| self.get(p))
                .map(|p| p.source())
            else {
                return Vec::new();
            };
            let p = inst.placement();
            f.interfaces
                .iter()
                .filter(|o| o.kind == InterfaceKind::Dog)
                .filter_map(|o| {
                    let g = o.geometry.as_ref()?;
                    Some((
                        format!("{}.{}", inst.name(), o.name),
                        site(g, of_placement(&p), p.at())?,
                    ))
                })
                .collect()
        };
        let mine = rings(instance);
        let mut out = Vec::new();
        if mine.is_empty() {
            return out;
        }
        for other in self.iter::<InstanceId>() {
            if other == instance {
                continue;
            }
            for (theirs, at) in rings(other) {
                for (ours, here) in &mine {
                    if engaged(here, &at) == Verification::Consistent {
                        out.push((ours.clone(), theirs.clone()));
                    }
                }
            }
        }
        out
    }

    fn over(&self, a: InstanceId, b: InstanceId, matings: &[Mating], why: Combine) -> MateRefusal {
        let names: Vec<&str> = matings.iter().map(|m| m.name()).collect();
        match why {
            Combine::Over(removes) => MateRefusal::OverConstrained {
                instance: self.instance_name(b),
                why: format!(
                    "{} between `{}` and `{}` remove {removes} degrees of freedom, and one instance has {RIGID_PART_DOF} against another",
                    names.join(" and "),
                    self.instance_name(a),
                    self.instance_name(b)
                ),
            },
            Combine::Unsolved => MateRefusal::Unsolved {
                matings: names.join(" and "),
            },
        }
    }

    /// Whether the instance may be grounded: it is not fixed already, by a
    /// `ground` or through its mates to a grounded instance.
    pub(crate) fn admit_ground(&self, i: InstanceId) -> Result<(), MateRefusal> {
        let name = self.instance_name(i);
        if self.get(i).is_some_and(crate::assembly::Instance::grounded) {
            return Err(MateRefusal::OverConstrained {
                why: format!("`{name}` is grounded already"),
                instance: name,
            });
        }
        let groups = Groups::new(self, &self.iter::<MateId>());
        if groups.grounded(i) {
            return Err(MateRefusal::OverConstrained {
                why: format!(
                    "`{name}` is fixed already, through its mates to a grounded instance: grounding it too would take it below 0"
                ),
                instance: name,
            });
        }
        Ok(())
    }

    /// The mate tree over the mates given: each instance, its parent nearer
    /// the ground (or the first of a group not grounded), the joint with it,
    /// and whether that waits on a tbd part. Outward from the ground, then
    /// from each other group's first instance, in board order.
    pub(crate) fn tree(&self, mates: &[MateId]) -> Vec<Mobility> {
        let pairs = self.pairs(mates);
        let instances = self.iter::<InstanceId>();
        let grounded = |i: InstanceId| self.get(i).is_some_and(crate::assembly::Instance::grounded);
        let mut roots: Vec<InstanceId> =
            instances.iter().copied().filter(|i| grounded(*i)).collect();
        roots.extend(instances.iter().copied().filter(|i| !grounded(*i)));
        let mut placed: BTreeMap<InstanceId, Mobility> = BTreeMap::new();
        let mut order: Vec<InstanceId> = Vec::new();
        for root in roots {
            if placed.contains_key(&root) {
                continue;
            }
            placed.insert(
                root,
                Mobility {
                    instance: root,
                    parent: None,
                    joint: None,
                    grounded: grounded(root),
                    pending: false,
                    mates: Vec::new(),
                    line: None,
                    slide: Slide::Holes,
                    lead: None,
                    locked: None,
                },
            );
            order.push(root);
            // outward, breadth first, each pair once
            let mut at = order.len().saturating_sub(1);
            while let Some(parent) = order.get(at).copied() {
                at = at.saturating_add(1);
                for ((x, y), on) in &pairs {
                    let child = match (*x == parent, *y == parent) {
                        (true, _) => *y,
                        (_, true) => *x,
                        (false, false) => continue,
                    };
                    // a grounded instance is a root, never a child: a mate
                    // to it from here closes a loop through the ground (T6.3)
                    if placed.contains_key(&child) || grounded(child) {
                        continue;
                    }
                    let locks = self.locking(on).map(|(_, locks)| locks);
                    let on = self.joining(on);
                    let ms: Vec<&Mate> = on.iter().filter_map(|m| self.get(*m)).collect();
                    let matings: Vec<Mating> = ms.iter().map(|m| m.mating()).collect();
                    let joint = joint(&matings, lie(&ms)).ok();
                    let slide = slide(&matings);
                    let line = joint.and_then(|j| self.line(parent, &ms, j, slide));
                    placed.insert(
                        child,
                        Mobility {
                            instance: child,
                            parent: Some(parent),
                            joint,
                            grounded: grounded(child),
                            pending: ms.iter().any(|m| self.mate_pending(m)),
                            mates: on.clone(),
                            line,
                            slide,
                            lead: ms.iter().find_map(|m| m.thread()).map(|t| t.pitch()),
                            locked: locks.map(|_| {
                                self.nominal(parent, child, joint, line).unwrap_or_default()
                            }),
                        },
                    );
                    order.push(child);
                }
            }
        }
        order
            .into_iter()
            .filter_map(|i| placed.remove(&i))
            .collect()
    }

    /// The line, in the assembly's frame, a joint's freedoms are named by,
    /// from what the parent offers it, where the parent is placed and its
    /// interfaces resolved: a planar joint's seat normal; a cylindrical,
    /// revolute or keyed joint's axis; the line a slide's two faces meet in.
    fn line(
        &self,
        parent: InstanceId,
        mates: &[&Mate],
        joint: MateKind,
        slide: Slide,
    ) -> Option<Vec3> {
        let p = self.get(parent)?;
        if !(p.grounded() || p.placed() || p.solved()) {
            return None;
        }
        let sites: Vec<Site> = mates
            .iter()
            .flat_map(|m| m.ends())
            .filter(|e| e.instance() == parent)
            .filter_map(|e| {
                site(
                    e.interface().geometry.as_ref()?,
                    of_placement(&p.placement()),
                    p.placement().at(),
                )
            })
            .collect();
        let normals: Vec<Vec3> = sites
            .iter()
            .filter_map(|s| match s {
                Site::Plane { normal, .. } => Some(*normal),
                Site::Axis { .. } | Site::Cone { .. } | Site::Holes { .. } => None,
            })
            .collect();
        let axis = sites.iter().find_map(|s| match s {
            Site::Axis { direction, .. } => Some(*direction),
            Site::Cone { direction, .. } => Some(crate::assembly::signed(*direction)),
            Site::Plane { .. } | Site::Holes { .. } => None,
        });
        match (joint, slide) {
            (MateKind::Planar, _) => normals.first().copied(),
            (MateKind::Cylindrical | MateKind::Revolute | MateKind::Screw, _)
            | (MateKind::Prismatic, Slide::Axis) => axis,
            (MateKind::Prismatic, Slide::Faces) => match normals.as_slice() {
                [a, b] => unit(cross(*a, *b)),
                _ => None,
            },
            (MateKind::Prismatic, Slide::Holes)
            | (MateKind::Fixed | MateKind::Ball | MateKind::PointOnPlane, _) => None,
        }
    }

    /// Each instance in the mate tree, outward from the ground: what holds
    /// it and the freedom it has left (the ledger, instance by instance).
    pub fn mobility(&self) -> Vec<Mobility> {
        self.tree(&self.iter::<MateId>())
    }

    /// The assembly's mobility after each mate, in the order written: the
    /// ledger checked after every step (Law 9).
    pub fn mobility_after_each_mate(&self) -> Vec<(MateId, i64)> {
        let mates = self.iter::<MateId>();
        (1..=mates.len())
            .filter_map(|n| {
                let upto = mates.get(..n)?;
                let total = self
                    .tree(upto)
                    .iter()
                    .fold(0_i64, |t, m| t.saturating_add(i64::from(m.dof())));
                Some((*upto.last()?, total))
            })
            .collect()
    }
}

/// A mate's geometry, in the assembly's frame: what its interface resolved
/// to, placed where its instance is.
#[derive(Clone, Debug)]
enum Site {
    Plane {
        origin: Vec3,
        normal: Vec3,
    },
    Axis {
        point: Vec3,
        direction: Vec3,
    },
    /// A cone: where its gauge diameter crosses its axis, and the way it narrows.
    Cone {
        point: Vec3,
        direction: Vec3,
    },
    Holes {
        points: Vec<Vec3>,
        direction: Vec3,
    },
}

/// A redundant mate, verified: its interfaces meet where the tree placed
/// their instances, or why not (cad-core-005 ruling 3).
#[derive(Clone, Debug, PartialEq)]
pub enum Verification {
    Consistent,
    Inconsistent(String),
}

/// How near, in mm (and in the cosine of an angle), two placed interfaces
/// must meet for a redundant mate to be met, or a place by hand on its mates.
const VERIFY_TOL: f64 = 1e-6;

/// No turn.
const IDENTITY: Mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Whether two placed gears mesh: their axes parallel, `centres` apart.
fn mesh(a: &Site, b: &Site, centres: f64) -> Verification {
    let (
        Site::Axis {
            point: p,
            direction: d,
        },
        Site::Axis {
            point: q,
            direction: e,
        },
    ) = (a, b)
    else {
        return Verification::Inconsistent("a gear is a cylinder about an axis".to_owned());
    };
    let apart = length(across(sub(*q, *p), *d));
    if (dot(*d, *e).abs() - 1.0).abs() >= VERIFY_TOL {
        Verification::Inconsistent("the two gear axes are not parallel".to_owned())
    } else if (apart - centres).abs() > VERIFY_TOL {
        Verification::Inconsistent(format!(
            "the two gear axes are {apart:.3} mm apart, and meshing pitch circles stand half their sum, {centres:.3} mm, apart"
        ))
    } else {
        Verification::Consistent
    }
}

/// Whether two placed dog rings are engaged: their planes one, facing
/// either way (a sleeve's end dogs face the wheel's; a sleeve's band sits in
/// the wheel's ring, facing as it does), and their centres one: a ring's
/// plane stands at its centroid, on its axis (the dog row, T7.5b).
fn engaged(a: &Site, b: &Site) -> Verification {
    let (
        Site::Plane {
            origin: o,
            normal: n,
        },
        Site::Plane {
            origin: p,
            normal: m,
        },
    ) = (a, b)
    else {
        return Verification::Inconsistent("a dog ring is a plane".to_owned());
    };
    let gap = dot(sub(*p, *o), *n).abs();
    let off = length(across(sub(*p, *o), *n));
    if (dot(*n, *m).abs() - 1.0).abs() > VERIFY_TOL {
        Verification::Inconsistent("the two dog rings are not parallel".to_owned())
    } else if gap > VERIFY_TOL {
        Verification::Inconsistent(format!(
            "the two dog rings are {gap:.3} mm apart: the sleeve does not stand where they engage"
        ))
    } else if off > VERIFY_TOL {
        Verification::Inconsistent(format!(
            "the two dog rings' centres are {off:.3} mm apart: they are not on one axis"
        ))
    } else {
        Verification::Consistent
    }
}

/// Whether two placed sites meet as their mate says: two axes are one line;
/// two faces lie in one plane, facing each other; two hole layouts have their
/// holes on one another's axes.
fn meet(a: &Site, b: &Site) -> Verification {
    let off_line = |p: Vec3, q: Vec3, d: Vec3| length(across(sub(q, p), d));
    let parallel_to = |d: Vec3, e: Vec3| (dot(d, e).abs() - 1.0).abs() < VERIFY_TOL;
    match (a, b) {
        (
            Site::Axis {
                point: p,
                direction: d,
            },
            Site::Axis {
                point: q,
                direction: e,
            },
        ) => {
            if !parallel_to(*d, *e) {
                Verification::Inconsistent("the two axes are not parallel".to_owned())
            } else if off_line(*p, *q, *d) > VERIFY_TOL {
                Verification::Inconsistent(format!(
                    "the two axes are {:.3} mm apart",
                    off_line(*p, *q, *d)
                ))
            } else {
                Verification::Consistent
            }
        }
        (
            Site::Plane {
                origin: o,
                normal: n,
            },
            Site::Plane {
                origin: p,
                normal: m,
            },
        ) => {
            let gap = dot(sub(*p, *o), *n).abs();
            if (dot(*n, *m) + 1.0).abs() > VERIFY_TOL {
                Verification::Inconsistent("the two faces do not face each other".to_owned())
            } else if gap > VERIFY_TOL {
                Verification::Inconsistent(format!("the two faces are {gap:.3} mm apart"))
            } else {
                Verification::Consistent
            }
        }
        (
            Site::Holes {
                points: ps,
                direction: d,
            },
            Site::Holes {
                points: qs,
                direction: e,
            },
        ) => {
            let all_met = ps.len() == qs.len()
                && ps
                    .iter()
                    .all(|p| qs.iter().any(|q| off_line(*p, *q, *d) < VERIFY_TOL));
            if !parallel_to(*d, *e) {
                Verification::Inconsistent("the two layouts' holes are not parallel".to_owned())
            } else if !all_met {
                Verification::Inconsistent("a hole is off the hole it is bolted to".to_owned())
            } else {
                Verification::Consistent
            }
        }
        (
            Site::Cone {
                point: p,
                direction: d,
            },
            Site::Cone {
                point: q,
                direction: e,
            },
        ) => {
            let apart = length(sub(*q, *p));
            if (dot(*d, *e) - 1.0).abs() > VERIFY_TOL {
                Verification::Inconsistent("the two cones do not narrow the same way".to_owned())
            } else if apart > VERIFY_TOL {
                Verification::Inconsistent(format!(
                    "the two cones' gauge lines are {apart:.3} mm apart"
                ))
            } else {
                Verification::Consistent
            }
        }
        (Site::Axis { .. }, Site::Plane { .. } | Site::Holes { .. } | Site::Cone { .. })
        | (Site::Plane { .. }, Site::Axis { .. } | Site::Holes { .. } | Site::Cone { .. })
        | (Site::Holes { .. }, Site::Axis { .. } | Site::Plane { .. } | Site::Cone { .. })
        | (Site::Cone { .. }, Site::Axis { .. } | Site::Plane { .. } | Site::Holes { .. }) => {
            Verification::Inconsistent(
                "its two interfaces resolved to geometry of two kinds".to_owned(),
            )
        }
    }
}

/// An interface's geometry placed by a rotation and a move.
fn site(g: &InterfaceGeometry, m: Mat, at: Vec3) -> Option<Site> {
    let place = |p: Vec3| add(apply(m, p), at);
    Some(match g {
        InterfaceGeometry::Plane(p) => Site::Plane {
            origin: place(p.origin),
            normal: unit(apply(m, p.normal))?,
        },
        InterfaceGeometry::Cylinder(c) => Site::Axis {
            point: place(c.point),
            direction: unit(apply(m, c.direction))?,
        },
        InterfaceGeometry::Cone(c) => Site::Cone {
            point: place(c.point),
            direction: unit(apply(m, c.direction))?,
        },
        InterfaceGeometry::Holes(hs) => Site::Holes {
            direction: unit(apply(m, hs.first()?.direction))?,
            points: hs.iter().map(|h| place(h.point)).collect(),
        },
    })
}

/// How near, in mm, a hole's centre must come to one it is bolted to.
const HOLE_TOL: f64 = 1e-6;

/// The turn about the unit vector `n` and the move square to it that put the
/// `child` holes (already square to `n`) on the `parent` holes, one each: the
/// least turn that does, so a freedom the layout leaves is at zero.
fn on_holes(child: &[Vec3], parent: &[Vec3], n: Vec3) -> Option<(Mat, Vec3)> {
    let centre = |ps: &[Vec3]| {
        let k = 1.0 / f64::from(u32::try_from(ps.len()).ok()?.max(1));
        let sum = ps.iter().fold([0.0; 3], |a, p| add(a, across(*p, n)));
        Some(scale(sum, k))
    };
    let (cc, cp) = (centre(child)?, centre(parent)?);
    if child.len() != parent.len() {
        return None;
    }
    let first = sub(across(*child.first()?, n), cc);
    let mut turns: Vec<f64> = if length(first) < HOLE_TOL {
        vec![0.0]
    } else {
        parent
            .iter()
            .map(|q| sub(across(*q, n), cp))
            .filter(|q| (length(*q) - length(first)).abs() < HOLE_TOL)
            .map(|q| angle_about(first, q, n))
            .collect()
    };
    turns.sort_by(|a, b| a.abs().total_cmp(&b.abs()).then(b.total_cmp(a)));
    turns.into_iter().find_map(|a| {
        let m = turn(n, a);
        let mv = sub(cp, apply(m, cc));
        let mut free: Vec<Vec3> = parent.iter().map(|q| across(*q, n)).collect();
        for c in child {
            let to = add(apply(m, across(*c, n)), mv);
            let k = free.iter().position(|q| length(sub(*q, to)) < HOLE_TOL)?;
            free.swap_remove(k);
        }
        Some((m, mv))
    })
}

/// Why a pair's mates cannot be met together.
fn unmet(why: impl Into<String>) -> MateRefusal {
    MateRefusal::Unmet { why: why.into() }
}

/// Where the child of a pair is, from its mates with its parent, in closed
/// form: the face it seats on fixes a plane and a normal, a second face
/// crossing it the turn about that normal and the move along the second's (a
/// slide: what is left is the line they meet in), a journal or axis an axis
/// and its place square to it, a face along that axis the turn about it (a
/// key on a flat), a bolt layout everything the others leave. Each freedom
/// the mates leave is kept at zero: no turn and no move the mates do not ask
/// for, from the part's own frame.
fn place_pair(ends: &[(Site, InterfaceGeometry)]) -> Result<(Mat, Vec3), MateRefusal> {
    // each mate's two sites: the parent's placed, the child's in its own frame
    let mut faces: Vec<(Vec3, Vec3, Vec3, Vec3)> = Vec::new();
    let mut axis: Option<(Vec3, Vec3, Vec3, Vec3)> = None;
    // a second axis: a dowel pair's relieved pin, the first the round one
    let mut relieved: Option<(Vec3, Vec3, Vec3, Vec3)> = None;
    // the axis is a cone's: it narrows the way its seat does, and its gauge
    // line meets the seat's, unless a flange face says where along it
    let mut cone = false;
    let mut holes: Option<(&[Vec3], Vec3, &[crate::assembly::CylinderSite])> = None;
    for (parent, child) in ends {
        match (parent, child) {
            (Site::Plane { origin, normal }, InterfaceGeometry::Plane(c)) => {
                faces.push((*origin, *normal, c.origin, c.normal));
            }
            (Site::Axis { point, direction }, InterfaceGeometry::Cylinder(c)) => {
                let this = Some((*point, *direction, c.point, c.direction));
                if axis.is_none() {
                    axis = this;
                } else {
                    relieved = this;
                }
            }
            (Site::Cone { point, direction }, InterfaceGeometry::Cone(c)) => {
                axis = Some((*point, *direction, c.point, c.direction));
                cone = true;
            }
            (Site::Holes { points, direction }, InterfaceGeometry::Holes(c)) => {
                holes = Some((points, *direction, c));
            }
            (
                Site::Plane { .. },
                InterfaceGeometry::Cylinder(_)
                | InterfaceGeometry::Holes(_)
                | InterfaceGeometry::Cone(_),
            )
            | (
                Site::Axis { .. },
                InterfaceGeometry::Plane(_)
                | InterfaceGeometry::Holes(_)
                | InterfaceGeometry::Cone(_),
            )
            | (
                Site::Holes { .. },
                InterfaceGeometry::Plane(_)
                | InterfaceGeometry::Cylinder(_)
                | InterfaceGeometry::Cone(_),
            )
            | (
                Site::Cone { .. },
                InterfaceGeometry::Plane(_)
                | InterfaceGeometry::Cylinder(_)
                | InterfaceGeometry::Holes(_),
            ) => {
                return Err(unmet("an interface resolved to geometry not of its kind"));
            }
        }
    }
    let face = faces.first().copied();
    let second = faces.get(1).copied();
    let third = faces.get(2).copied();
    // the way an axis or the holes run, whichever way is nearer
    let along = |d: Vec3, to: Vec3| {
        if cone || dot(d, to) >= 0.0 {
            to
        } else {
            scale(to, -1.0)
        }
    };
    let hole_direction =
        |c: &[crate::assembly::CylinderSite]| c.first().map_or([0.0, 0.0, 1.0], |h| h.direction);
    // a face along the axis, its normal square to it: a key on a flat
    let keyed = match (face, axis) {
        (Some((_, normal, ..)), Some((_, direction, ..))) => {
            dot(normal, direction).abs() < VERIFY_TOL
        }
        (None, _) | (_, None) => false,
    };
    // the turn: a face's normal opposed to its seat's; else (or keyed) an
    // axis's or the holes' along theirs
    let (mut m, seat) = match (face, axis, holes) {
        (Some(_), Some((_, direction, _, d)), _) if keyed => (onto(d, along(d, direction)), None),
        (Some((_, normal, _, n)), _, _) => (onto(n, scale(normal, -1.0)), Some(normal)),
        (None, Some((_, direction, _, d)), _) => (onto(d, along(d, direction)), None),
        (None, None, Some((_, direction, c))) => {
            let d = hole_direction(c);
            (onto(d, along(d, direction)), None)
        }
        (None, None, None) => return Err(unmet("no mate to place it by")),
    };
    // turned about `about` so the child's normal `n` is opposed to `normal`
    let face_about = |from: Mat, about: Vec3, normal: Vec3, n: Vec3, why: &str| {
        let to = scale(normal, -1.0);
        let spin = turn(about, angle_about(across(apply(from, n), about), to, about));
        let turned = compose(spin, from);
        if length(sub(apply(turned, n), to)) > VERIFY_TOL {
            return Err(unmet(why));
        }
        Ok(turned)
    };
    // a second face across the first: the turn about the first's normal
    if let (Some((_, n1, ..)), Some((_, n2, _, c2))) = (face, second) {
        if parallel(n1, n2) {
            return Err(unmet(
                "two faces on one pair make a slide where their normals cross, and these are parallel",
            ));
        }
        m = face_about(
            m,
            n1,
            n2,
            c2,
            "the two faces meet at another angle than the two they seat on",
        )?;
    }
    // a face along the axis: the turn about the axis
    if let (true, Some((_, normal, _, n)), Some((_, direction, ..))) = (keyed, face, axis) {
        m = face_about(
            m,
            direction,
            normal,
            n,
            "the face along the axis cannot be turned to face the one it bears on",
        )?;
    }
    let mut at = [0.0; 3];
    // an axis across a face: its axis square to the face (a revolute joint)
    if let Some((point, direction, p, d)) = axis {
        if seat.is_some_and(|n| !parallel(n, direction)) || !parallel(apply(m, d), direction) {
            return Err(unmet(
                "the face is not square to the axis, nor along it: a journal or axis with a face is the axis across the face, or a key along it",
            ));
        }
        if cone && dot(apply(m, d), direction) < 0.0 {
            return Err(unmet(
                "the cone narrows against the way its seat does: a taper seats in a taper narrowing the same way",
            ));
        }
        at = if cone {
            sub(point, apply(m, p))
        } else {
            across(sub(point, apply(m, p)), direction)
        };
    }
    // the holes on the holes: the turn about their axis, and the move across it
    if let Some((points, direction, c)) = holes {
        if !parallel(apply(m, hole_direction(c)), direction)
            || seat.is_some_and(|n| !parallel(n, direction))
        {
            return Err(unmet("the holes are not square to the face they seat on"));
        }
        let turned: Vec<Vec3> = c.iter().map(|h| apply(m, h.point)).collect();
        let (spin, mv) = on_holes(&turned, points, direction)
            .ok_or_else(|| unmet("the holes do not line up with the holes they are bolted to"))?;
        m = compose(spin, m);
        at = mv;
    }
    let gap = |by: Vec3, (origin, normal, o, _): (Vec3, Vec3, Vec3, Vec3)| {
        dot(sub(add(apply(m, o), by), origin), normal)
    };
    match (face, second) {
        // two faces on their seats: the move along both normals, in the plane
        // they span, so the slide along the line they meet in is left at zero
        (Some(f1), Some(f2)) => {
            let (n1, n2) = (f1.1, f2.1);
            let (g1, g2, c) = (gap(at, f1), gap(at, f2), dot(n1, n2));
            let det = 1.0 - c * c;
            let a = (c * g2 - g1) / det;
            let b = (c * g1 - g2) / det;
            at = add(at, add(scale(n1, a), scale(n2, b)));
            // a third face across the line the two meet in takes up the slide
            // (a key's end in its keyway: T6.4), its normal opposed already
            if let Some(f3) = third {
                let (n3, c3) = (f3.1, f3.3);
                if length(add(apply(m, c3), n3)) > VERIFY_TOL {
                    return Err(unmet(
                        "the third face meets the other two at another angle than the face it bears on",
                    ));
                }
                let slide_line = cross(n1, n2);
                let meets = dot(slide_line, n3);
                if meets.abs() < VERIFY_TOL {
                    return Err(unmet(
                        "the third face runs along the slide the other two leave",
                    ));
                }
                at = add(at, scale(slide_line, -gap(at, f3) / meets));
            }
        }
        // a key on its flat: the axis has placed it, and the face is met there
        (Some(f), None) if keyed => {
            let g = gap(at, f);
            if g.abs() > VERIFY_TOL {
                return Err(unmet(format!(
                    "the face along the axis is {:.3} mm off the face it bears on",
                    g.abs()
                )));
            }
        }
        // the face on its seat: the move along its normal
        (Some(f), None) => {
            at = sub(at, scale(f.1, gap(at, f)));
        }
        (None, _) => {}
    }
    // a dowel pair: the turn about the round pin that brings the relieved
    // one onto its bore's axis (cad-core-023 S3)
    if let (Some((round, direction, ..)), Some((point, other, p, _))) = (axis, relieved) {
        if !parallel(direction, other) {
            return Err(unmet(
                "the two dowels' bores are not parallel: a dowel pair is two pins square to one face",
            ));
        }
        let placed = add(apply(m, p), at);
        let (u, w) = (
            across(sub(placed, round), direction),
            across(sub(point, round), direction),
        );
        if (length(u) - length(w)).abs() > VERIFY_TOL {
            return Err(unmet(format!(
                "the relieved pin is {:.3} mm from the round one, and its bore {:.3} mm",
                length(u),
                length(w)
            )));
        }
        let spin = turn(direction, angle_about(u, w, direction));
        m = compose(spin, m);
        at = add(round, apply(spin, sub(at, round)));
    }
    Ok((m, at))
}

impl Board {
    /// The mate solver (Law 7): outward from the ground, each instance placed
    /// from its mates with the instance it is mated to nearer the ground, in
    /// closed form for the tree the ledger admits. A pair that waits on a tbd
    /// part is not placed (pending); one whose made part has no geometry for
    /// an interface yet (a check builds nothing) is not placed either. The
    /// placements are recorded on the board; the instances placed, in order.
    pub fn solve(&mut self) -> Result<Vec<InstanceId>, (MateId, MateRefusal)> {
        let mut solved = Vec::new();
        for m in self.mobility() {
            let (Some(parent), false) = (m.parent(), m.pending()) else {
                continue;
            };
            let Some(first) = m.mates().first().copied() else {
                continue;
            };
            let Some(p) = self.get(parent) else {
                continue;
            };
            // placed by hand as well (where its mates leave it a freedom; the
            // check refuses it elsewhere, C0072): its place is the nominal for
            // those freedoms, and its mates are met there or it is refused
            let by_hand = self
                .get(m.instance())
                .filter(|i| i.placed())
                .map(crate::assembly::Instance::placement);
            let (pm, pat) = (of_placement(&p.placement()), p.placement().at());
            let mut ends = Vec::new();
            for id in m.mates() {
                let Some(mate) = self.get(*id) else {
                    continue;
                };
                let [a, b] = mate.ends();
                let (pe, ce) = if a.instance() == parent {
                    (a, b)
                } else {
                    (b, a)
                };
                let (Some(pg), Some(cg)) = (&pe.interface().geometry, &ce.interface().geometry)
                else {
                    break;
                };
                let s = site(pg, pm, pat)
                    .ok_or((*id, unmet("an interface's geometry has no direction")))?;
                ends.push((
                    s,
                    by_hand
                        .as_ref()
                        .map_or_else(|| cg.clone(), |h| cg.placed(h)),
                ));
            }
            // geometry not given yet: placed when the parts are built
            if ends.len() != m.mates().len() {
                continue;
            }
            let (rot, at) = place_pair(&ends).map_err(|r| (first, r))?;
            let placement = match by_hand {
                Some(h) => {
                    let still = rot
                        .iter()
                        .zip(IDENTITY)
                        .all(|(r, i)| r.iter().zip(i).all(|(a, b)| (a - b).abs() < VERIFY_TOL));
                    if !still || length(at) > VERIFY_TOL {
                        return Err((
                            first,
                            MateRefusal::PlacedOff {
                                instance: self.instance_name(m.instance()),
                                why: if still {
                                    format!(
                                        "its mates would move it {:.3} mm, by {:.3} {:.3} {:.3}",
                                        length(at),
                                        at[0],
                                        at[1],
                                        at[2]
                                    )
                                } else {
                                    "its mates would turn it".to_owned()
                                },
                            },
                        ));
                    }
                    h
                }
                None => to_placement(rot, at),
            };
            self.table
                .record_fact(m.instance().key(), Fact::Placed(placement));
            solved.push(m.instance());
        }
        Ok(solved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::{
        BoundingBox, CylinderSite, InstanceFact, Part, PartFacts, PartInterface, PartSource,
        Placement, PlaneSite, placed,
    };
    use crate::interface::Layout;
    use crate::mate::MateEnd;

    fn plane(name: &str, origin: Vec3, normal: Vec3) -> PartInterface {
        PartInterface {
            name: name.to_owned(),
            kind: InterfaceKind::Face,
            nominal: None,
            fit: None,
            thread: None,
            layout: None,
            geometry: Some(InterfaceGeometry::Plane(PlaneSite {
                origin,
                normal,
                outline: Vec::new(),
            })),
        }
    }

    fn cylinder(point: Vec3, length: f64) -> CylinderSite {
        CylinderSite {
            point,
            direction: [0.0, 0.0, 1.0],
            diameter: 8.0,
            length,
        }
    }

    fn holes(name: &str, length: f64) -> PartInterface {
        let at = [[20.0, 15.0], [100.0, 15.0], [20.0, 65.0], [100.0, 65.0]];
        PartInterface {
            name: name.to_owned(),
            kind: InterfaceKind::BoltPattern,
            nominal: Some(8.0),
            fit: None,
            thread: None,
            layout: Some(Layout::Pattern {
                count: 4,
                across: 80.0,
                by: 50.0,
            }),
            geometry: Some(InterfaceGeometry::Holes(
                at.iter()
                    .map(|[x, y]| cylinder([*x, *y, 0.0], length))
                    .collect(),
            )),
        }
    }

    fn journal(name: &str, kind: InterfaceKind, point: Vec3) -> PartInterface {
        PartInterface {
            name: name.to_owned(),
            kind,
            nominal: Some(40.0),
            fit: None,
            thread: None,
            layout: None,
            geometry: Some(InterfaceGeometry::Cylinder(CylinderSite {
                diameter: 40.0,
                ..cylinder(point, 60.0)
            })),
        }
    }

    fn made(
        b: &mut Board,
        name: &str,
        interfaces: Vec<PartInterface>,
        max: Vec3,
    ) -> crate::board::PartId {
        b.add(Part::made(
            name,
            format!("{name}.cad"),
            Some(PartFacts {
                hash: String::new(),
                complete: true,
                envelope: BoundingBox { min: [0.0; 3], max },
                volume: 1.0,
                mass: None,
                interfaces,
                assembly: None,
            }),
        ))
        .unwrap()
    }

    fn offer(b: &Board, i: InstanceId, name: &str) -> MateEnd {
        let PartSource::Made { facts: Some(f), .. } =
            b.get(b.part_of(i).unwrap()).unwrap().source()
        else {
            panic!("made");
        };
        MateEnd::new(
            i,
            f.interfaces
                .iter()
                .find(|o| o.name == name)
                .unwrap()
                .clone(),
        )
    }

    fn mate(b: &mut Board, name: &str, x: (InstanceId, &str), y: (InstanceId, &str)) {
        let m = Mate::new(name, offer(b, x.0, x.1), offer(b, y.0, y.1)).unwrap();
        b.add(m).unwrap();
    }

    /// The headstock's caps from their mates: one face on the housing's top
    /// and its holes on the feet, sitting on the top; the other on the
    /// bottom, turned over, its holes still on the feet; a shaft's journal in
    /// the bore, on its axis, its freedoms along and about it at zero.
    #[test]
    fn the_solver_places_each_instance_from_its_mates_outward_from_the_ground() {
        let mut b = Board::new();
        let housing = made(
            &mut b,
            "housing",
            vec![
                journal("bore", InterfaceKind::Bore, [60.0, 40.0, 0.0]),
                plane("top", [60.0, 40.0, 60.0], [0.0, 0.0, 1.0]),
                plane("bottom", [60.0, 40.0, 0.0], [0.0, 0.0, -1.0]),
                holes("feet", 60.0),
            ],
            [120.0, 80.0, 60.0],
        );
        let cap = made(
            &mut b,
            "cap",
            vec![
                plane("seat", [60.0, 40.0, 0.0], [0.0, 0.0, -1.0]),
                holes("bolt-holes", 15.0),
            ],
            [120.0, 80.0, 15.0],
        );
        let shaft = made(
            &mut b,
            "shaft",
            vec![journal(
                "journal",
                InterfaceKind::Journal,
                [0.0, 0.0, -100.0],
            )],
            [1.0, 1.0, 1.0],
        );
        let h = b.add_instance("housing-1", housing).unwrap();
        let c1 = b.add_instance("cap-1", cap).unwrap();
        let c2 = b.add_instance("cap-2", cap).unwrap();
        let s = b.add_instance("shaft-1", shaft).unwrap();
        b.record_fact(h, InstanceFact::Ground).unwrap();
        mate(&mut b, "cap-1-seat", (c1, "seat"), (h, "top"));
        mate(&mut b, "cap-1-bolts", (c1, "bolt-holes"), (h, "feet"));
        mate(&mut b, "cap-2-seat", (c2, "seat"), (h, "bottom"));
        mate(&mut b, "cap-2-bolts", (c2, "bolt-holes"), (h, "feet"));
        mate(&mut b, "shaft-in-bore", (s, "journal"), (h, "bore"));
        // a cylindrical joint's freedoms named in the frame's axes where its
        // axis is one (cad-core-012 ruling 2)
        assert_eq!(free(&b, s), (2, strings(&["along z", "about z"])));
        assert_eq!(b.solve().unwrap(), [c1, c2, s]);
        let at = |i: InstanceId| b.get(i).unwrap().placement();
        assert_eq!(
            at(c1),
            Placement::new([0.0, 0.0, 60.0], [0.0, 0.0, 1.0], 0.0)
        );
        assert_eq!(
            at(c2),
            Placement::new([0.0, 80.0, 0.0], [1.0, 0.0, 0.0], 180.0)
        );
        let bbox = |i| {
            placed(
                BoundingBox {
                    min: [0.0; 3],
                    max: [120.0, 80.0, 15.0],
                },
                &at(i),
            )
        };
        assert_eq!(
            (bbox(c1).min, bbox(c1).max),
            ([0.0, 0.0, 60.0], [120.0, 80.0, 75.0])
        );
        assert_eq!(
            (bbox(c2).min, bbox(c2).max),
            ([0.0, 0.0, -15.0], [120.0, 80.0, 0.0])
        );
        // on the bore's axis, not moved along it
        assert_eq!(
            at(s),
            Placement::new([60.0, 40.0, 0.0], [0.0, 0.0, 1.0], 0.0)
        );
        assert!(b.get(c2).unwrap().solved() && !b.get(h).unwrap().solved());
    }

    /// A face on a face is planar: the tailstock on the way (T6.1). Its
    /// freedoms are named in the assembly's axes where the way is square to
    /// one, along x, along y and about z; placed by hand as well, its place
    /// is the nominal along them, kept where the face meets the way, and
    /// refused where it does not (C0086 at the check).
    #[test]
    fn a_face_on_a_way_slides_along_it_from_where_it_is_placed() {
        let way = |b: &mut Board| {
            let bed = made(
                b,
                "bed",
                vec![plane("way", [300.0, 210.0, 140.0], [0.0, 0.0, 1.0])],
                [600.0, 240.0, 140.0],
            );
            let base = made(
                b,
                "base",
                vec![plane("under", [80.0, 210.0, 0.0], [0.0, 0.0, -1.0])],
                [160.0, 240.0, 50.0],
            );
            let bed_1 = b.add_instance("bed-1", bed).unwrap();
            let base_1 = b.add_instance("base-1", base).unwrap();
            b.record_fact(bed_1, InstanceFact::Ground).unwrap();
            mate(b, "on-the-way", (base_1, "under"), (bed_1, "way"));
            base_1
        };
        let mut b = Board::new();
        let base_1 = way(&mut b);
        let m = b
            .mobility()
            .into_iter()
            .find(|m| m.instance() == base_1)
            .unwrap();
        assert_eq!(m.joint(), Some(MateKind::Planar));
        assert_eq!(
            (m.dof(), m.freedoms()),
            (3, strings(&["along x", "along y", "about z"]))
        );
        // not placed by hand: its freedoms at zero from its frame
        b.solve().unwrap();
        assert_eq!(
            b.get(base_1).unwrap().placement(),
            Placement::new([0.0, 0.0, 140.0], [0.0, 0.0, 1.0], 0.0)
        );
        // placed by hand along them: kept
        let mut b = Board::new();
        let base_1 = way(&mut b);
        let along = Placement::new([420.0, 0.0, 140.0], [0.0, 0.0, 1.0], 0.0);
        b.record_fact(base_1, InstanceFact::Place(along)).unwrap();
        assert_eq!(b.solve().unwrap(), [base_1]);
        let i = b.get(base_1).unwrap();
        assert!(i.placed() && i.solved());
        assert_eq!(i.placement(), along);
        // placed off the way: refused, never moved onto it
        let mut b = Board::new();
        let base_1 = way(&mut b);
        let off = Placement::new([420.0, 0.0, 150.0], [0.0, 0.0, 1.0], 0.0);
        b.record_fact(base_1, InstanceFact::Place(off)).unwrap();
        let (_, why) = b.solve().unwrap_err();
        assert!(
            matches!(&why, MateRefusal::PlacedOff { instance, .. } if instance == "base-1"),
            "{why:?}"
        );
        assert!(why.message().contains("10.000 mm"), "{}", why.message());
        let turned = Placement::new([420.0, 0.0, 140.0], [1.0, 0.0, 0.0], 90.0);
        let mut b = Board::new();
        let base_1 = way(&mut b);
        b.record_fact(base_1, InstanceFact::Place(turned)).unwrap();
        assert!(b.solve().unwrap_err().1.message().contains("turn it"));
    }

    /// A bolt layout alone is prismatic (ruling 1 on cad-asm-002): the holes
    /// on the holes, the slide along them left, named, and kept at zero from
    /// the part's frame; with its seat face it is fixed.
    #[test]
    fn a_bolt_layout_alone_leaves_the_slide_along_the_holes() {
        let mut b = Board::new();
        let housing = made(
            &mut b,
            "housing",
            vec![holes("feet", 60.0)],
            [120.0, 80.0, 60.0],
        );
        let cap = made(
            &mut b,
            "cap",
            vec![holes("bolt-holes", 15.0)],
            [120.0, 80.0, 15.0],
        );
        let h = b.add_instance("housing-1", housing).unwrap();
        let c = b.add_instance("cap-1", cap).unwrap();
        b.record_fact(h, InstanceFact::Ground).unwrap();
        mate(&mut b, "cap-bolted", (c, "bolt-holes"), (h, "feet"));
        let cap_1 = b
            .mobility()
            .into_iter()
            .find(|m| m.instance() == c)
            .unwrap();
        assert_eq!(cap_1.joint(), Some(MateKind::Prismatic));
        assert_eq!(
            (cap_1.dof(), cap_1.freedoms()),
            (1, strings(&["along the holes"]))
        );
        assert_eq!(b.solve().unwrap(), [c]);
        assert_eq!(
            b.get(c).unwrap().placement(),
            Placement::new([0.0; 3], [0.0, 0.0, 1.0], 0.0)
        );
    }

    /// Red: a face and an axis on one pair that are not square to each other
    /// cannot be met together: refused, not bent to fit.
    #[test]
    fn mates_that_cannot_be_met_together_are_refused() {
        let mut b = Board::new();
        let housing = made(
            &mut b,
            "housing",
            vec![
                journal("bore", InterfaceKind::Bore, [60.0, 40.0, 0.0]),
                plane("side", [0.0, 40.0, 30.0], [-1.0, 0.0, 0.0]),
            ],
            [120.0, 80.0, 60.0],
        );
        let shaft = made(
            &mut b,
            "shaft",
            vec![
                journal("journal", InterfaceKind::Journal, [0.0; 3]),
                plane("shoulder", [0.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            ],
            [1.0, 1.0, 1.0],
        );
        let h = b.add_instance("housing-1", housing).unwrap();
        let s = b.add_instance("shaft-1", shaft).unwrap();
        b.record_fact(h, InstanceFact::Ground).unwrap();
        mate(&mut b, "in-bore", (s, "journal"), (h, "bore"));
        mate(&mut b, "against", (s, "shoulder"), (h, "side"));
        let (m, why) = b.solve().unwrap_err();
        assert_eq!(b.get(m).unwrap().name(), "in-bore");
        assert!(matches!(why, MateRefusal::Unmet { .. }), "{why:?}");
    }

    #[test]
    fn the_pairs_combine_by_the_mate_table() {
        use Mating::*;
        let j = |m: &[Mating]| joint(m, Lie::Unknown);
        assert_eq!(j(&[JournalInBore]), Ok(MateKind::Cylindrical));
        assert_eq!(j(&[FaceOnFace]), Ok(MateKind::Planar));
        // a bolt layout alone: prismatic, the slide along the holes left
        assert_eq!(j(&[BoltPatterns]), Ok(MateKind::Prismatic));
        assert_eq!(j(&[BoltCircles]), Ok(MateKind::Prismatic));
        assert_eq!(MateKind::Prismatic.removes(), 5);
        assert_eq!(j(&[AxisOnAxis]), Ok(MateKind::Cylindrical));
        // a journal and a face on one pair: revolute, 5 in all
        assert_eq!(j(&[JournalInBore, FaceOnFace]), Ok(MateKind::Revolute));
        assert_eq!(j(&[FaceOnFace, JournalInBore]), Ok(MateKind::Revolute));
        assert_eq!(MateKind::Revolute.removes(), 5);
        // a face that seats a bolt layout: fixed, 6 in all
        assert_eq!(j(&[FaceOnFace, BoltPatterns]), Ok(MateKind::Fixed));
        // more than six: over-constrained
        assert_eq!(j(&[JournalInBore, BoltPatterns]), Err(Combine::Over(9)));
        assert_eq!(
            j(&[FaceOnFace, BoltPatterns, FaceOnFace]),
            Err(Combine::Over(11))
        );
        // the two prismatic rows (T6.2): two faces crossing slide along the
        // line they meet in, parallel they are no joint; a face along the
        // axis is a key on a flat, across it a shoulder
        assert_eq!(j(&[FaceOnFace, FaceOnFace]), Ok(MateKind::Prismatic));
        assert_eq!(
            joint(&[FaceOnFace, FaceOnFace], Lie::Along),
            Ok(MateKind::Prismatic)
        );
        assert_eq!(
            joint(&[FaceOnFace, FaceOnFace], Lie::Square),
            Err(Combine::Unsolved)
        );
        for m in [[JournalInBore, FaceOnFace], [FaceOnFace, AxisOnAxis]] {
            assert_eq!(joint(&m, Lie::Along), Ok(MateKind::Prismatic));
            assert_eq!(joint(&m, Lie::Square), Ok(MateKind::Revolute));
        }
        // the corner row (T6.4): three faces whose normals span space are
        // fixed (a key in its keyway); three that do not, more than six
        let corner = [FaceOnFace, FaceOnFace, FaceOnFace];
        assert_eq!(joint(&corner, Lie::Along), Ok(MateKind::Fixed));
        assert_eq!(joint(&corner, Lie::Unknown), Ok(MateKind::Fixed));
        assert_eq!(joint(&corner, Lie::Square), Err(Combine::Over(9)));
    }

    /// The freedom left to one instance, named, and its dof.
    fn free(b: &Board, i: InstanceId) -> (u32, Vec<String>) {
        let m = b
            .mobility()
            .into_iter()
            .find(|m| m.instance() == i)
            .unwrap();
        (m.dof(), m.freedoms())
    }

    fn strings(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    /// Row (i), a tongue in a track (the tailstock, T6.2): its underside on
    /// the way and its tongue's side on the rail's inner side, two faces
    /// whose normals cross: prismatic, the slide along the line the planes
    /// meet in, along x. Placed from its frame, both faces met and the slide
    /// at zero; placed by hand along the slide, kept; off it, refused.
    #[test]
    fn a_tongue_against_a_rail_leaves_only_the_slide_along_the_way() {
        let way = |b: &mut Board, base_at: f64| {
            let bed = made(
                b,
                "bed",
                vec![
                    plane("way", [300.0, 210.0, 140.0], [0.0, 0.0, 1.0]),
                    plane("rail-side", [300.0, 180.0, 125.0], [0.0, -1.0, 0.0]),
                ],
                [600.0, 240.0, 140.0],
            );
            let base = made(
                b,
                "base",
                vec![
                    plane("under", [80.0, 210.0, 0.0], [0.0, 0.0, -1.0]),
                    plane("tongue-side", [80.0, base_at, -10.0], [0.0, 1.0, 0.0]),
                ],
                [160.0, 240.0, 50.0],
            );
            let bed_1 = b.add_instance("bed-1", bed).unwrap();
            let base_1 = b.add_instance("base-1", base).unwrap();
            b.record_fact(bed_1, InstanceFact::Ground).unwrap();
            mate(b, "on-the-way", (base_1, "under"), (bed_1, "way"));
            mate(
                b,
                "against-the-rail",
                (base_1, "tongue-side"),
                (bed_1, "rail-side"),
            );
            base_1
        };
        let mut b = Board::new();
        let base_1 = way(&mut b, 170.0);
        assert_eq!(free(&b, base_1), (1, strings(&["along x"])));
        // from its frame: moved 10 across onto the rail and 140 up onto the way
        b.solve().unwrap();
        assert_eq!(
            b.get(base_1).unwrap().placement(),
            Placement::new([0.0, 10.0, 140.0], [0.0, 0.0, 1.0], 0.0)
        );
        // placed by hand along the slide: kept
        let mut b = Board::new();
        let base_1 = way(&mut b, 180.0);
        let along = Placement::new([420.0, 0.0, 140.0], [0.0, 0.0, 1.0], 0.0);
        b.record_fact(base_1, InstanceFact::Place(along)).unwrap();
        assert_eq!(b.solve().unwrap(), [base_1]);
        assert_eq!(b.get(base_1).unwrap().placement(), along);
        // red: set over 10 across, off the rail: refused, never moved onto it
        let mut b = Board::new();
        let base_1 = way(&mut b, 180.0);
        let off = Placement::new([420.0, 10.0, 140.0], [0.0, 0.0, 1.0], 0.0);
        b.record_fact(base_1, InstanceFact::Place(off)).unwrap();
        let (_, why) = b.solve().unwrap_err();
        assert!(why.message().contains("10.000 mm"), "{}", why.message());
    }

    /// Row (i), a dovetail (the cross-slide, T6.2): a flat and an inclined
    /// flank, their normals crossing in the plane square to y: the slide
    /// along y, the flank's angle met by the turn the flat leaves.
    #[test]
    fn a_dovetail_slides_along_the_line_its_flat_and_flank_meet_in() {
        let mut b = Board::new();
        let (s, c) = (2.0 / 5.0_f64.sqrt(), 1.0 / 5.0_f64.sqrt());
        let saddle = made(
            &mut b,
            "saddle",
            vec![
                plane("floor", [0.0, 0.0, 3.0], [0.0, 0.0, 1.0]),
                // the slot's left flank faces into it, right and down
                plane("flank", [-10.0, 0.0, 7.0], [s, 0.0, -c]),
            ],
            [24.0, 100.0, 20.0],
        );
        let slide = made(
            &mut b,
            "slide",
            vec![
                plane("under", [0.0, 50.0, 0.0], [0.0, 0.0, -1.0]),
                plane("flank", [-10.0, 50.0, 4.0], [-s, 0.0, c]),
            ],
            [24.0, 100.0, 20.0],
        );
        let s_1 = b.add_instance("saddle-1", saddle).unwrap();
        let x_1 = b.add_instance("slide-1", slide).unwrap();
        b.record_fact(s_1, InstanceFact::Ground).unwrap();
        mate(&mut b, "on-the-floor", (x_1, "under"), (s_1, "floor"));
        mate(&mut b, "on-the-flank", (x_1, "flank"), (s_1, "flank"));
        assert_eq!(free(&b, x_1), (1, strings(&["along y"])));
        b.solve().unwrap();
        // up 3 onto the floor, and across so the flank meets the flank
        let at = b.get(x_1).unwrap().placement();
        let (sf, of) = ([s, 0.0, -c], [-10.0, 0.0, 7.0]);
        let flank = at.apply([-10.0, 50.0, 4.0]);
        assert!(dot(sub(flank, of), sf).abs() < 1e-9, "{at:?}");
        assert!(
            (at.at()[2] - 3.0).abs() < 1e-9 && at.at()[1].abs() < 1e-9,
            "{at:?}"
        );
        // red: a flank at another angle cannot be met
        let mut b = Board::new();
        let saddle = made(
            &mut b,
            "saddle",
            vec![
                plane("floor", [0.0, 0.0, 3.0], [0.0, 0.0, 1.0]),
                plane("flank", [-10.0, 0.0, 7.0], [s, 0.0, -c]),
            ],
            [24.0, 100.0, 20.0],
        );
        let steep = made(
            &mut b,
            "steep",
            vec![
                plane("under", [0.0, 50.0, 0.0], [0.0, 0.0, -1.0]),
                plane("flank", [-10.0, 50.0, 4.0], [-c, 0.0, s]),
            ],
            [24.0, 100.0, 20.0],
        );
        let s_1 = b.add_instance("saddle-1", saddle).unwrap();
        let x_1 = b.add_instance("slide-1", steep).unwrap();
        b.record_fact(s_1, InstanceFact::Ground).unwrap();
        mate(&mut b, "on-the-floor", (x_1, "under"), (s_1, "floor"));
        mate(&mut b, "on-the-flank", (x_1, "flank"), (s_1, "flank"));
        let (_, why) = b.solve().unwrap_err();
        assert!(why.message().contains("another angle"), "{}", why.message());
    }

    /// Two blocks grounded and a shaft running in both (the feed's
    /// leadscrew, T6.3): the shaft is the first block's child, by its journal
    /// and the face across it (revolute), and its journal in the second
    /// closes a loop through the ground: that mate is redundant, verified,
    /// never placed by. A grounded instance is a root of the tree, never a
    /// child of the shaft it holds.
    #[test]
    fn a_shaft_in_two_grounded_blocks_is_placed_by_the_first_and_verified_in_the_second() {
        let along_x = |name: &str, kind, point: Vec3| PartInterface {
            geometry: Some(InterfaceGeometry::Cylinder(CylinderSite {
                direction: [1.0, 0.0, 0.0],
                diameter: 40.0,
                ..cylinder(point, 40.0)
            })),
            ..journal(name, kind, point)
        };
        let mut b = Board::new();
        let block = made(
            &mut b,
            "block",
            vec![
                along_x("bore", InterfaceKind::Bore, [0.0; 3]),
                plane("inner", [40.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            ],
            [40.0, 60.0, 28.0],
        );
        let shaft = made(
            &mut b,
            "shaft",
            vec![
                along_x("left", InterfaceKind::Journal, [0.0; 3]),
                plane("step", [50.0, 0.0, 0.0], [-1.0, 0.0, 0.0]),
                along_x("right", InterfaceKind::Journal, [530.0, 0.0, 0.0]),
            ],
            [580.0, 16.0, 16.0],
        );
        let left = b.add_instance("left-1", block).unwrap();
        let right = b.add_instance("right-1", block).unwrap();
        let s = b.add_instance("shaft-1", shaft).unwrap();
        b.record_fact(left, InstanceFact::Ground).unwrap();
        b.record_fact(
            right,
            InstanceFact::Place(Placement::new([520.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.0)),
        )
        .unwrap();
        b.record_fact(right, InstanceFact::Ground).unwrap();
        mate(&mut b, "running-left", (s, "left"), (left, "bore"));
        mate(&mut b, "held", (s, "step"), (left, "inner"));
        mate(&mut b, "running-right", (s, "right"), (right, "bore"));
        let tree = b.mobility();
        let of = |i: InstanceId| tree.iter().find(|m| m.instance() == i).unwrap();
        assert_eq!((of(right).parent(), of(right).dof()), (None, 0));
        assert_eq!(of(s).parent(), Some(left));
        assert_eq!(free(&b, s), (1, strings(&["about x"])));
        let redundant = b.redundant_mates();
        assert_eq!(redundant.len(), 1);
        assert_eq!(b.get(redundant[0]).unwrap().name(), "running-right");
        assert_eq!(b.solve().unwrap(), [s]);
        assert_eq!(b.verify(redundant[0]), Some(Verification::Consistent));
    }

    /// The helical row (T6.3), a nut on a leadscrew: the screw grounded, its
    /// threaded span Tr16x4 along x, the nut's threaded bore on it: one
    /// freedom, the travel along x coupled to the turn about x by the lead,
    /// named so; placed on the axis, the travel at zero from its frame.
    #[test]
    fn a_nut_on_a_screw_travels_by_the_lead_per_turn() {
        let along_x = |name: &str, kind, point: Vec3| PartInterface {
            thread: Some(crate::interface::Thread::parse("Tr16x4").unwrap()),
            nominal: Some(16.0),
            geometry: Some(InterfaceGeometry::Cylinder(CylinderSite {
                direction: [1.0, 0.0, 0.0],
                diameter: 16.0,
                ..cylinder(point, 480.0)
            })),
            ..journal(name, kind, point)
        };
        let mut b = Board::new();
        let screw = made(
            &mut b,
            "screw",
            vec![along_x(
                "screw",
                InterfaceKind::Journal,
                [60.0, 120.0, 126.0],
            )],
            [600.0, 16.0, 16.0],
        );
        let nut = made(
            &mut b,
            "nut",
            vec![along_x("nut", InterfaceKind::Bore, [0.0, 20.0, 14.0])],
            [40.0, 40.0, 28.0],
        );
        let screw_1 = b.add_instance("screw-1", screw).unwrap();
        let nut_1 = b.add_instance("nut-1", nut).unwrap();
        b.record_fact(screw_1, InstanceFact::Ground).unwrap();
        mate(&mut b, "on-the-screw", (nut_1, "nut"), (screw_1, "screw"));
        let m = b
            .mobility()
            .into_iter()
            .find(|m| m.instance() == nut_1)
            .unwrap();
        assert_eq!(m.joint(), Some(MateKind::Screw));
        assert_eq!(
            free(&b, nut_1),
            (1, strings(&["along x by 4 mm per turn about x"]))
        );
        b.solve().unwrap();
        assert_eq!(
            b.get(nut_1).unwrap().placement(),
            Placement::new([0.0, 100.0, 112.0], [0.0, 0.0, 1.0], 0.0)
        );
    }

    /// Row (ii), a key on a flat (the quill, T6.2): a journal in its bore and
    /// a face along the axis, the key's on the keyway's floor: prismatic,
    /// free along the axis only, named along x. Placed on the axis with the
    /// key on the floor; a key that does not reach the floor is refused.
    #[test]
    fn a_journal_keyed_on_a_flat_slides_along_its_axis_only() {
        let keyed = |b: &mut Board, floor: f64| {
            let along_x = |name: &str, kind, point: Vec3| PartInterface {
                geometry: Some(InterfaceGeometry::Cylinder(CylinderSite {
                    direction: [1.0, 0.0, 0.0],
                    diameter: 40.0,
                    ..cylinder(point, 120.0)
                })),
                ..journal(name, kind, point)
            };
            let body = made(
                b,
                "body",
                vec![
                    along_x("bore", InterfaceKind::Bore, [20.0, 120.0, 130.0]),
                    plane("key-screw", [110.0, 120.0, 146.0], [0.0, 0.0, -1.0]),
                ],
                [160.0, 120.0, 140.0],
            );
            let quill = made(
                b,
                "quill",
                vec![
                    along_x("barrel", InterfaceKind::Journal, [0.0; 3]),
                    plane("key", [90.0, 0.0, floor], [0.0, 0.0, 1.0]),
                ],
                [160.0, 40.0, 40.0],
            );
            let body_1 = b.add_instance("body-1", body).unwrap();
            let quill_1 = b.add_instance("quill-1", quill).unwrap();
            b.record_fact(body_1, InstanceFact::Ground).unwrap();
            mate(b, "in-bore", (quill_1, "barrel"), (body_1, "bore"));
            mate(b, "keyed", (quill_1, "key"), (body_1, "key-screw"));
            quill_1
        };
        let mut b = Board::new();
        let q = keyed(&mut b, 16.0);
        assert_eq!(free(&b, q), (1, strings(&["along x"])));
        b.solve().unwrap();
        assert_eq!(
            b.get(q).unwrap().placement(),
            Placement::new([0.0, 120.0, 130.0], [0.0, 0.0, 1.0], 0.0)
        );
        let mut b = Board::new();
        keyed(&mut b, 15.0);
        let (_, why) = b.solve().unwrap_err();
        assert!(why.message().contains("1.000 mm off"), "{}", why.message());
    }

    /// Gap 7 as ruled (cad-core-017 OQ2 (b)): a journal pressed into a bore
    /// is fixed, and a face on a shoulder on the same pair places it along
    /// the axis (the pulley's hub on the spindle's step), not only verified
    /// where it is drawn; pressed alone it stands where it is drawn. The
    /// mobility is the same either way: fixed.
    #[test]
    fn a_pressed_pair_is_placed_along_its_axis_by_a_face_on_a_shoulder() {
        let pressed = |b: &mut Board, seated: bool| {
            let along_x = |name: &str, kind, point: Vec3| PartInterface {
                geometry: Some(InterfaceGeometry::Cylinder(CylinderSite {
                    direction: [1.0, 0.0, 0.0],
                    diameter: 30.0,
                    ..cylinder(point, 30.0)
                })),
                nominal: Some(30.0),
                ..journal(name, kind, point)
            };
            let shoulder = PartInterface {
                kind: InterfaceKind::Shoulder,
                nominal: Some(36.0),
                ..plane("step", [-28.0, 0.0, 0.0], [-1.0, 0.0, 0.0])
            };
            let spindle = made(
                b,
                "spindle",
                vec![
                    along_x("drive", InterfaceKind::Journal, [-58.0, 0.0, 0.0]),
                    shoulder,
                ],
                [400.0, 30.0, 30.0],
            );
            // the pulley drawn 5 off along the axis: its hub's end at x −33
            let pulley = made(
                b,
                "pulley",
                vec![
                    along_x("bore", InterfaceKind::Bore, [-63.0, 0.0, 0.0]),
                    plane("hub-end", [-33.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
                ],
                [30.0, 136.0, 136.0],
            );
            let spindle_1 = b.add_instance("spindle-1", spindle).unwrap();
            let pulley_1 = b.add_instance("pulley-1", pulley).unwrap();
            b.record_fact(spindle_1, InstanceFact::Ground).unwrap();
            let m = Mate::pressed(
                "driven",
                offer(b, pulley_1, "bore"),
                offer(b, spindle_1, "drive"),
            )
            .unwrap();
            b.add(m).unwrap();
            if seated {
                mate(b, "home", (pulley_1, "hub-end"), (spindle_1, "step"));
            }
            pulley_1
        };
        let mut b = Board::new();
        let p = pressed(&mut b, true);
        assert_eq!(free(&b, p), (0, Vec::new()));
        b.solve().unwrap();
        assert_eq!(b.get(p).unwrap().placement().at(), [5.0, 0.0, 0.0]);
        assert!(b.redundant_mates().is_empty(), "the face placed it");
        let mut b = Board::new();
        let p = pressed(&mut b, false);
        assert_eq!(free(&b, p), (0, Vec::new()));
        b.solve().unwrap();
        assert_eq!(b.get(p).unwrap().placement().at(), [0.0, 0.0, 0.0]);
    }

    /// The dowel-pair row (cad-core-023 S3, ruled 2026-10-27): a holder on
    /// its seat face, a round pin in its bore and a relieved one in the
    /// other, the pins square to the face and apart: fixed. The face and
    /// the round pin place it as a revolute would; the relieved pin turns it
    /// about the round one onto its bore (drawn here a quarter turn off). A
    /// pin pitch its bores do not have is refused when placed.
    #[test]
    fn a_dowel_pair_on_its_face_fixes_the_holder_the_relieved_pin_taking_the_turn() {
        let doweled = |b: &mut Board, pitch: f64| {
            let table = made(
                b,
                "table",
                vec![
                    plane("top", [0.0, 0.0, 30.0], [0.0, 0.0, 1.0]),
                    journal("round-bore", InterfaceKind::Bore, [-70.0, 0.0, 30.0]),
                    journal("relieved-bore", InterfaceKind::Bore, [-30.0, 0.0, 30.0]),
                ],
                [320.0, 320.0, 30.0],
            );
            // drawn with its pins along y: the relieved pin a quarter turn off
            let holder = made(
                b,
                "holder",
                vec![
                    plane("seat", [0.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
                    journal("round-pin", InterfaceKind::Journal, [0.0, 0.0, 0.0]),
                    journal("relieved-pin", InterfaceKind::Journal, [0.0, pitch, 0.0]),
                ],
                [80.0, 90.0, 70.0],
            );
            let t = b.add_instance("table-1", table).unwrap();
            let h = b.add_instance("holder-1", holder).unwrap();
            b.record_fact(t, InstanceFact::Ground).unwrap();
            mate(b, "seated", (h, "seat"), (t, "top"));
            mate(b, "located", (h, "round-pin"), (t, "round-bore"));
            mate(b, "oriented", (h, "relieved-pin"), (t, "relieved-bore"));
            h
        };
        let mut b = Board::new();
        let h = doweled(&mut b, 40.0);
        assert_eq!(free(&b, h), (0, Vec::new()));
        b.solve().unwrap();
        let p = b.get(h).unwrap().placement();
        let m = of_placement(&p);
        let at = |v: Vec3| add(apply(m, v), p.at());
        let near = |a: Vec3, b: Vec3| length(sub(a, b)) < 1e-9;
        assert!(near(at([0.0, 0.0, 0.0]), [-70.0, 0.0, 30.0]), "{p:?}");
        assert!(near(at([0.0, 40.0, 0.0]), [-30.0, 0.0, 30.0]), "{p:?}");
        assert!(b.redundant_mates().is_empty(), "the three placed it");
        // the pins 41 apart over bores 40 apart: refused when placed
        let mut b = Board::new();
        doweled(&mut b, 41.0);
        let (m, why) = b.solve().unwrap_err();
        assert_eq!(b.get(m).unwrap().name(), "seated");
        assert!(
            matches!(&why, MateRefusal::Unmet { why } if why.contains("41.000")),
            "{why:?}"
        );
        // a pin on the round one's axis is no pair: more than six
        use Mating::*;
        let pair = [FaceOnFace, JournalInBore, JournalInBore];
        assert_eq!(joint(&pair, Lie::Apart), Ok(MateKind::Fixed));
        assert_eq!(joint(&pair, Lie::Unknown), Ok(MateKind::Fixed));
        assert_eq!(joint(&pair, Lie::Square), Err(Combine::Over(11)));
    }

    /// The belt row (cad-core-015 ruling 1, T6.5): two shafts each turning
    /// in the frame (a journal in a bore with its shoulder on the top,
    /// revolute about z), each with a groove's face carrying its pitch
    /// circle, Ø120 and Ø60, in one plane and facing each other. The belt
    /// is on no pair's joint: it removes no freedom and places nothing, it
    /// closes a loop and is verified there, and it couples the two turns,
    /// the first end's by the ratio per turn of the second's: the driven
    /// line counts 0, the driver's 1. Off the plane, inconsistent.
    #[test]
    fn a_belt_couples_two_turns_by_its_pitch_circles_and_removes_no_freedom() {
        let belted = |b: &mut Board, drop: f64| {
            let pitch = |name: &str, z: f64, normal: Vec3, pcd: f64| PartInterface {
                layout: Some(Layout::Pitch { pcd }),
                ..plane(name, [0.0, 0.0, z], normal)
            };
            let frame = made(
                b,
                "frame",
                vec![
                    journal("bore-a", InterfaceKind::Bore, [0.0, 0.0, 0.0]),
                    journal("bore-b", InterfaceKind::Bore, [150.0, 0.0, 0.0]),
                    plane("top", [0.0, 0.0, 60.0], [0.0, 0.0, 1.0]),
                ],
                [200.0, 80.0, 60.0],
            );
            let shaft = |b: &mut Board, name: &str, groove: PartInterface| {
                made(
                    b,
                    name,
                    vec![
                        journal("journal", InterfaceKind::Journal, [0.0; 3]),
                        plane("shoulder", [0.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
                        groove,
                    ],
                    [1.0, 1.0, 1.0],
                )
            };
            let a = shaft(b, "spindle", pitch("groove", 30.0, [0.0, 0.0, 1.0], 120.0));
            let m = shaft(
                b,
                "motor",
                pitch("groove", 30.0 + drop, [0.0, 0.0, -1.0], 60.0),
            );
            let f = b.add_instance("frame-1", frame).unwrap();
            let a = b.add_instance("spindle-1", a).unwrap();
            let m = b.add_instance("motor-1", m).unwrap();
            b.record_fact(f, InstanceFact::Ground).unwrap();
            mate(b, "a-in", (a, "journal"), (f, "bore-a"));
            mate(b, "a-on", (a, "shoulder"), (f, "top"));
            mate(b, "m-in", (m, "journal"), (f, "bore-b"));
            mate(b, "m-on", (m, "shoulder"), (f, "top"));
            mate(b, "belted", (a, "groove"), (m, "groove"));
            (a, m)
        };
        let mut b = Board::new();
        let (a, m) = belted(&mut b, 0.0);
        let belt = *b.iter::<MateId>().last().unwrap();
        assert_eq!(b.get(belt).unwrap().belt(), Some(0.5));
        // no freedom removed: each still turns about z
        assert_eq!(free(&b, a), (1, strings(&["about z"])));
        assert_eq!(free(&b, m), (1, strings(&["about z"])));
        assert_eq!(b.redundant_mates(), [belt]);
        b.solve().unwrap();
        assert_eq!(b.verify(belt), Some(Verification::Consistent));
        let report: Vec<(String, u32)> = b
            .freedom_report()
            .iter()
            .map(|l| (l.line(), l.dof))
            .collect();
        assert_eq!(
            report,
            [
                (
                    "spindle-1 about z by 0.5 per turn of motor-1 about z".to_owned(),
                    0
                ),
                ("motor-1 about z".to_owned(), 1),
            ]
        );
        // the motor's groove 2 off the spindle's plane: inconsistent
        let mut b = Board::new();
        belted(&mut b, 2.0);
        b.solve().unwrap();
        let belt = *b.iter::<MateId>().last().unwrap();
        assert_eq!(
            b.verify(belt),
            Some(Verification::Inconsistent(
                "the two faces are 2.000 mm apart".to_owned()
            ))
        );
    }

    /// A belt that closes no loop (T6.6, cad-core-016 ruling 3): the motor
    /// not yet mated to the frame its spindle turns in, the belt between
    /// the two would be the only thing holding the motor, and a belt holds
    /// nothing; refused at check, saying to write it after the mates that
    /// join its ends. Written after them, it is made.
    #[test]
    fn a_belt_that_closes_no_loop_is_refused() {
        let mut b = Board::new();
        let pitch = |name: &str, normal: Vec3, pcd: f64| PartInterface {
            layout: Some(Layout::Pitch { pcd }),
            ..plane(name, [0.0, 0.0, 30.0], normal)
        };
        let frame = made(
            &mut b,
            "frame",
            vec![
                journal("bore-a", InterfaceKind::Bore, [0.0, 0.0, 0.0]),
                journal("bore-b", InterfaceKind::Bore, [150.0, 0.0, 0.0]),
                plane("top", [0.0, 0.0, 60.0], [0.0, 0.0, 1.0]),
            ],
            [200.0, 80.0, 60.0],
        );
        let shaft = |b: &mut Board, name: &str, groove: PartInterface| {
            made(
                b,
                name,
                vec![
                    journal("journal", InterfaceKind::Journal, [0.0; 3]),
                    plane("shoulder", [0.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
                    groove,
                ],
                [1.0, 1.0, 1.0],
            )
        };
        let a = shaft(&mut b, "spindle", pitch("groove", [0.0, 0.0, 1.0], 120.0));
        let m = shaft(&mut b, "motor", pitch("groove", [0.0, 0.0, -1.0], 60.0));
        let f = b.add_instance("frame-1", frame).unwrap();
        let a = b.add_instance("spindle-1", a).unwrap();
        let m = b.add_instance("motor-1", m).unwrap();
        b.record_fact(f, InstanceFact::Ground).unwrap();
        mate(&mut b, "a-in", (a, "journal"), (f, "bore-a"));
        mate(&mut b, "a-on", (a, "shoulder"), (f, "top"));
        let belt = Mate::new("belted", offer(&b, a, "groove"), offer(&b, m, "groove")).unwrap();
        let Err(crate::board::BoardError::Mate(why)) = b.add(belt.clone()) else {
            panic!("a belt on an unmated motor was made");
        };
        assert!(matches!(why, MateRefusal::BeltOpen { .. }), "{why:?}");
        assert!(why.message().contains("`motor-1`"), "{}", why.message());
        mate(&mut b, "m-in", (m, "journal"), (f, "bore-b"));
        mate(&mut b, "m-on", (m, "shoulder"), (f, "top"));
        b.add(belt).unwrap();
    }

    /// A second fastening on a pair fixed already (cad-core-014 ruling 3,
    /// T6.5): a cap seated on the housing's top and bolted on its feet is
    /// fixed; bolted a second time it is not over-constrained but verified,
    /// consistent where the first two placed it, never used to place. Red
    /// before: refused, three mates removing 11.
    #[test]
    fn a_second_fastening_on_a_fixed_pair_is_verified() {
        let mut b = Board::new();
        let housing = made(
            &mut b,
            "housing",
            vec![
                plane("top", [60.0, 40.0, 60.0], [0.0, 0.0, 1.0]),
                holes("feet", 60.0),
            ],
            [120.0, 80.0, 60.0],
        );
        let cap = made(
            &mut b,
            "cap",
            vec![
                plane("seat", [60.0, 40.0, 0.0], [0.0, 0.0, -1.0]),
                holes("bolt-holes", 15.0),
            ],
            [120.0, 80.0, 15.0],
        );
        let h = b.add_instance("housing-1", housing).unwrap();
        let c = b.add_instance("cap-1", cap).unwrap();
        b.record_fact(h, InstanceFact::Ground).unwrap();
        mate(&mut b, "seated", (c, "seat"), (h, "top"));
        mate(&mut b, "bolted", (c, "bolt-holes"), (h, "feet"));
        mate(&mut b, "bolted-again", (c, "bolt-holes"), (h, "feet"));
        let again = *b.iter::<MateId>().last().unwrap();
        assert_eq!(free(&b, c), (0, Vec::new()));
        assert_eq!(b.redundant_mates(), [again]);
        b.solve().unwrap();
        assert_eq!(b.verify(again), Some(Verification::Consistent));
    }

    /// The locked-freedom row (S3c, T7.2): a table on a nose in its socket,
    /// its face on the seat (revolute about z), then its cams in the seat's
    /// cam holes: the cams lock the turn at its nominal, placing nothing.
    /// The freedom is counted removed (the ledger reads it as fixed), named
    /// `locked at` its nominal, and a `place` along it is that nominal.
    #[test]
    fn cams_on_a_revolute_pair_lock_its_turn_at_its_nominal_and_place_nothing() {
        let table = |b: &mut Board| {
            let slide = made(
                b,
                "slide",
                vec![
                    journal("socket", InterfaceKind::Bore, [60.0, 40.0, 0.0]),
                    plane("seat", [60.0, 40.0, 60.0], [0.0, 0.0, 1.0]),
                    holes("cam-holes", 60.0),
                ],
                [120.0, 80.0, 60.0],
            );
            let disc = made(
                b,
                "disc",
                vec![
                    journal("nose", InterfaceKind::Journal, [60.0, 40.0, -60.0]),
                    plane("face", [60.0, 40.0, 0.0], [0.0, 0.0, -1.0]),
                    holes("cams", 15.0),
                ],
                [120.0, 80.0, 15.0],
            );
            let s = b.add_instance("slide-1", slide).unwrap();
            let t = b.add_instance("table-1", disc).unwrap();
            b.record_fact(s, InstanceFact::Ground).unwrap();
            mate(b, "on-nose", (t, "nose"), (s, "socket"));
            mate(b, "seated", (t, "face"), (s, "seat"));
            mate(b, "locked", (t, "cams"), (s, "cam-holes"));
            t
        };
        let mut b = Board::new();
        let t = table(&mut b);
        let lock = *b.iter::<MateId>().last().unwrap();
        b.solve().unwrap();
        assert_eq!(free(&b, t), (0, strings(&["about z, locked at 0 deg"])));
        assert_eq!(b.redundant_mates(), [lock]);
        assert_eq!(b.verify(lock), Some(Verification::Consistent));
        let m = b
            .mobility()
            .into_iter()
            .find(|m| m.instance() == t)
            .unwrap();
        assert!(m.locked());
        assert_eq!(m.joint(), Some(MateKind::Revolute));
        assert_eq!(b.assembly_dof().counts().2, 6);
        // placed by hand a half turn round (the holes' rectangle meets
        // itself there): its nominal, kept, the cams met there
        let mut b = Board::new();
        let t = table(&mut b);
        let round = Placement::new([120.0, 80.0, 60.0], [0.0, 0.0, 1.0], 180.0);
        b.record_fact(t, InstanceFact::Place(round)).unwrap();
        b.solve().unwrap();
        assert_eq!(b.get(t).unwrap().placement(), round);
        assert_eq!(free(&b, t), (0, strings(&["about z, locked at 180 deg"])));
        let lock = *b.iter::<MateId>().last().unwrap();
        assert_eq!(b.verify(lock), Some(Verification::Consistent));
        // a quarter turn: the cams are not met there, the lock refused
        let mut b = Board::new();
        let t = table(&mut b);
        let quarter = Placement::new([100.0, -20.0, 60.0], [0.0, 0.0, 1.0], 90.0);
        b.record_fact(t, InstanceFact::Place(quarter)).unwrap();
        b.solve().unwrap();
        let lock = *b.iter::<MateId>().last().unwrap();
        assert!(matches!(
            b.verify(lock),
            Some(Verification::Inconsistent(_))
        ));
    }

    /// The sweep's board (M4, T7.2): an instance moved along its one turn to
    /// a travel's end, from the nominal its place gives, what is mated
    /// beyond it carried (here nothing); refused where its mates leave it
    /// no one freedom.
    #[test]
    fn a_turn_is_swept_to_its_travels_end_about_its_axis() {
        let mut b = Board::new();
        let slide = made(
            &mut b,
            "slide",
            vec![
                journal("socket", InterfaceKind::Bore, [60.0, 40.0, 0.0]),
                plane("seat", [60.0, 40.0, 60.0], [0.0, 0.0, 1.0]),
            ],
            [120.0, 80.0, 60.0],
        );
        let disc = made(
            &mut b,
            "disc",
            vec![
                journal("nose", InterfaceKind::Journal, [60.0, 40.0, -60.0]),
                plane("face", [60.0, 40.0, 0.0], [0.0, 0.0, -1.0]),
            ],
            [120.0, 80.0, 15.0],
        );
        let s = b.add_instance("slide-1", slide).unwrap();
        let t = b.add_instance("table-1", disc).unwrap();
        b.record_fact(s, InstanceFact::Ground).unwrap();
        mate(&mut b, "on-nose", (t, "nose"), (s, "socket"));
        mate(&mut b, "seated", (t, "face"), (s, "seat"));
        b.solve().unwrap();
        let quarter = b.swept(t, 90.0).unwrap();
        assert_eq!(
            quarter.get(t).unwrap().placement(),
            Placement::new([100.0, -20.0, 60.0], [0.0, 0.0, 1.0], 90.0)
        );
        assert_eq!(
            b.swept(s, 10.0).err().as_deref(),
            Some("it is grounded, or the first of its group: no freedom travels")
        );
    }
}
