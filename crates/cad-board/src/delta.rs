//! Euler delta per reaction (V&S: CAD fundamentals; T1 entry gate as ruled 2026-10-19).
//!
//! The board never applies Euler operators; the kernel does. What the board
//! needs is each reaction's predicted effect on the Euler counts, so a word's
//! postcondition can be stated as `facts_before + delta` and the kernel's
//! report checked against it (Law 9, Law 6).
//!
//! Predictions cover what the counts determine: a closed polygon of n sides
//! or a circle with its seam, swept additively from nothing or cut through a
//! single solid. What depends on contact or on which topology is selected is
//! a [`Gap`], settled by rehearsal, never guessed (Law 8; the kinetics half of
//! "confined, not formalised").

use crate::board::Facts;
use crate::kinds::Reaction;
use crate::ledger::Euler;

/// Signed change in the Euler counts and the solid count.
///
/// `shells` is the change in shells; with one shell per solid (no cavities)
/// it is also the change in solids.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    pub(crate) vertices: i32,
    pub(crate) edges: i32,
    pub(crate) faces: i32,
    pub(crate) loops: i32,
    pub(crate) shells: i32,
    pub(crate) genus: i32,
}

impl Delta {
    pub(crate) const ZERO: Delta = Delta::new(0, 0, 0, 0, 0, 0);

    pub(crate) const fn new(
        vertices: i32,
        edges: i32,
        faces: i32,
        loops: i32,
        shells: i32,
        genus: i32,
    ) -> Self {
        Delta {
            vertices,
            edges,
            faces,
            loops,
            shells,
            genus,
        }
    }

    /// The change from `before` to `after`.
    pub(crate) fn between(before: Facts, after: Facts) -> Delta {
        // two u32 counts widened to i64: their difference is exact
        let d = |a: u32, b: u32| {
            i32::try_from(i64::from(b).saturating_sub(i64::from(a))).unwrap_or(i32::MAX)
        };
        Delta::new(
            d(before.euler.vertices, after.euler.vertices),
            d(before.euler.edges, after.euler.edges),
            d(before.euler.faces, after.euler.faces),
            d(before.euler.loops, after.euler.loops),
            d(before.euler.shells, after.euler.shells),
            d(before.euler.genus, after.euler.genus),
        )
    }

    /// The two deltas together; one past what a count holds is a [`Gap::Underflow`].
    pub(crate) fn plus(self, o: Delta) -> Result<Delta, Gap> {
        let add = |a: i32, b: i32| a.checked_add(b).ok_or(Gap::Underflow);
        Ok(Delta::new(
            add(self.vertices, o.vertices)?,
            add(self.edges, o.edges)?,
            add(self.faces, o.faces)?,
            add(self.loops, o.loops)?,
            add(self.shells, o.shells)?,
            add(self.genus, o.genus)?,
        ))
    }

    /// `k` times the delta; past what a count holds is a [`Gap::Underflow`].
    pub(crate) fn times(self, k: i32) -> Result<Delta, Gap> {
        let mul = |a: i32| a.checked_mul(k).ok_or(Gap::Underflow);
        Ok(Delta::new(
            mul(self.vertices)?,
            mul(self.edges)?,
            mul(self.faces)?,
            mul(self.loops)?,
            mul(self.shells)?,
            mul(self.genus)?,
        ))
    }

    /// `before + self`; a count driven below zero is a [`Gap::Underflow`].
    pub(crate) fn apply(self, before: Facts) -> Result<Facts, Gap> {
        let e = before.euler;
        let add =
            |count: u32, d: i32| u32::try_from(i64::from(count).checked_add(i64::from(d))?).ok();
        let sum = (
            add(e.vertices, self.vertices),
            add(e.edges, self.edges),
            add(e.faces, self.faces),
            add(e.loops, self.loops),
            add(e.shells, self.shells),
            add(e.genus, self.genus),
            add(before.solids, self.shells),
        );
        match sum {
            (
                Some(vertices),
                Some(edges),
                Some(faces),
                Some(loops),
                Some(shells),
                Some(genus),
                Some(solids),
            ) => Ok(Facts {
                solids,
                euler: Euler {
                    vertices,
                    edges,
                    faces,
                    loops,
                    shells,
                    genus,
                },
            }),
            _ => Err(Gap::Underflow),
        }
    }
}

/// The conventions of a kernel's boundary representation that an Euler delta
/// assumes (ruled 2026-10-22 in conversation, recorded on receipt
/// cad-core-001): the catalogue's counts are OCCT's, and a kernel that
/// represents a periodic face otherwise counts the same feature differently.
/// The board predicts with the profile the kernel it builds on reports; no
/// word depends on it (Law 13). A board told nothing predicts on OCCT's, the
/// catalogue's: a check that reaches no kernel compares with none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KernelProfile {
    /// OCCT, FreeCAD's kernel: a periodic face (a cylinder's wall) is cut by
    /// a seam edge, so its boundary is one loop, and each circle has a vertex
    /// where the seam meets it.
    #[default]
    Occt,
    /// A periodic face with no seam (Parasolid, ShapeManager): each circle is
    /// a closed edge with one vertex, and a cylinder's wall is bounded by a
    /// loop at each end. Verified on Fusion 2706.1.17 (cad-core-036-R5): the 60 generated designs, and the recorded corpora, nothing contradicted.
    Unseamed,
}

impl KernelProfile {
    /// Every profile the catalogue knows.
    pub const ALL: [KernelProfile; 2] = [KernelProfile::Occt, KernelProfile::Unseamed];

    pub fn name(self) -> &'static str {
        match self {
            KernelProfile::Occt => "OCCT (seam edge on a periodic face)",
            KernelProfile::Unseamed => "no seam on a periodic face (Parasolid, ShapeManager)",
        }
    }

    /// The extension of the kernel's own document.
    pub(crate) fn native_extension(self) -> &'static str {
        match self {
            KernelProfile::Occt => "FCStd",
            KernelProfile::Unseamed => "f3d",
        }
    }

    /// Whether its deltas were verified against a kernel.
    pub fn verified(self) -> bool {
        match self {
            KernelProfile::Occt => true,
            KernelProfile::Unseamed => true,
        }
    }

    /// What one periodic wall changes from OCCT's counts: without its seam,
    /// an edge fewer and a loop more (Euler–Poincaré holds either way: the
    /// difference is −(−1) − (+1) = 0).
    fn per_periodic_wall(self) -> Delta {
        match self {
            KernelProfile::Occt => Delta::ZERO,
            KernelProfile::Unseamed => Delta::new(0, -1, 0, 1, 0, 0),
        }
    }
}

/// The shape class of a profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileShape {
    /// A closed polygon of `sides` straight edges (at least 3).
    Polygon { sides: u32 },
    /// A full circle, whose cylinder carries a seam edge.
    Circle,
}

/// What the operation does with the swept tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Add the swept solid to an empty base.
    Additive,
    /// Cut through a single solid, the profile lying strictly inside both end faces.
    SubtractiveThrough,
    /// Cut into a single solid from one end face, the profile lying strictly
    /// inside it and the floor short of the other end face.
    SubtractiveBlind,
}

/// One reaction applied, with what its delta depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Sweep a profile. Contributes the swept solid when additive; a
    /// subtractive tool is discarded and contributes nothing.
    Sweep { shape: ProfileShape, op: Operation },
    /// Boolean with the base. Contributes the interaction: nothing for an
    /// additive sweep into an empty base, the cut for a through-cut.
    Boolean { shape: ProfileShape, op: Operation },
    /// Local operation (fillet, chamfer) on `edges` convex edges between
    /// planar faces, no two sharing a vertex.
    ///
    /// Verified against the kernel (FreeCAD 1.1.4, 2026-10-19) for one and for
    /// two isolated fillets on the plate with a hole
    /// (`cad-freecad/tests/rehearsal.rs`). Edges that meet at a vertex are
    /// outside it: the kernel gives other counts there, and the delta does not
    /// predict them.
    LocalOp { edges: u32 },
    /// Local operation on closed loops of straight edges, `edges` in all,
    /// each loop round one planar face and every edge convex between two
    /// planes (T5.0, REG-A1 and REG-A3 of register v0.2): each corner of a
    /// loop splits in two, so a loop of n adds n vertices, the n edges
    /// along the new face's far side and the n across its corners, and n
    /// faces. Verified against the kernel (FreeCAD 1.1.4, 2026-10-24): a
    /// chamfer round a pad's top, a fillet round both ends of its sides
    /// (`cad-engine/tests/catalogue.rs`).
    Loops { edges: u32 },
    /// A chamfer of a hole's rim, one full circle on a planar face (T5.0,
    /// REG-A2): the bevel is a face, its far circle an edge, and the seam
    /// meets that circle in a vertex and runs on across the bevel in a
    /// second edge. Verified against the kernel (FreeCAD 1.1.4,
    /// 2026-10-24) on the spindle housing's lead-in.
    Rim,
    /// Local operation on `edges` straight edges, no two meeting, each
    /// ending at one end on the corner of a chamfer round one planar face
    /// and at the other on three planes (T5.1, register v0.3 REG-A2): the
    /// round runs on into the two bevels there, so each edge adds a vertex
    /// and an edge more than an isolated one. Verified against the kernel
    /// (FreeCAD 1.1.4, 2026-10-24): a pad's vertical edges filleted after
    /// its top was chamfered round (`cad-engine/tests/catalogue.rs`).
    OnBevels { edges: u32 },
    /// A pad standing on a planar face of the solid, its outline strictly
    /// inside the face (T5.0, REG-A4): what a blind cut of the profile is,
    /// turned outward, as an island is. Verified against the kernel
    /// (FreeCAD 1.1.4, 2026-10-24) on the choice example's block.
    Boss { shape: ProfileShape },
    /// A profile inside the swept outline: it sweeps to a through hole in the
    /// solid the outline makes. Needs no base; the outline's solid is its base.
    InteriorThrough { shape: ProfileShape },
    /// An island a blind cut leaves standing inside its outline: a profile
    /// strictly inside the cut's outline, swept from the floor up to the face
    /// the cut entered. Needs the cut's own steps beside it.
    Island { shape: ProfileShape },
    /// A profile turned a full turn about an axis in its plane, from nothing
    /// (T4.2): each element sweeps one face, a corner off the axis one circle.
    ///
    /// Verified against the kernel (FreeCAD 1.1.4, 2026-10-23) on the spindle
    /// and a ring (`cad-engine/tests/turned.rs`).
    Revolve(Turned),
    /// Transform: `instances` copies in total of a feature whose delta was
    /// `source`, copies disjoint from each other.
    ///
    /// Verified against the kernel (FreeCAD 1.1.4, 2026-10-19) for a 2x linear
    /// pattern of the through hole on the plate
    /// (`cad-freecad/tests/rehearsal.rs`).
    Transform { source: Delta, instances: u32 },
    /// A groove into a solid of revolution about its own axis, drawn on the
    /// revolve's plane (T4.3 step 1): the solid is the half-section with the
    /// groove's box taken away, turned; the kernel refines what runs on in
    /// one line into one face. The change is the difference of the two
    /// turnings, `from` the section before, `to` after.
    ///
    /// Verified against the kernel (FreeCAD 1.1.4, 2026-10-23) on the
    /// spindle's thread relief (`cad-engine/tests/lathe.rs`).
    Groove { from: Turned, to: Turned },
    /// A cut from the side into a cylinder, its sketch on the plane that
    /// touches the cylinder along a line across the profile: the kernel
    /// leaves a vertex where that line meets the rim, splitting `arcs` edges.
    ///
    /// Verified against the kernel (FreeCAD 1.1.4, 2026-10-23) on the
    /// spindle's keyway, two end-wall arcs (`cad-engine/tests/lathe.rs`).
    Touch { arcs: u32 },
    /// A keyway in a turned part's bore (T6.6, register v0.5 REG-A3 as
    /// re-ruled on cad-core-018 OQ1): a rectangle along the axis cut from
    /// the bore into the hub, open at both ends of it, its floor across the
    /// bore's wall: two walls and a top, each one loop, eight corners and
    /// eleven edges. Verified against the kernel (FreeCAD 1.1.4,
    /// 2026-10-26) on the drive's and the motor's pulleys
    /// (`cad-engine/tests/catalogue.rs`).
    Keyway,
}

/// What a revolve's one profile is made of, about its axis (T4.2): the
/// elements that sweep a periodic face (a line along the axis off it sweeps
/// a cylinder, a slanted line a cone, each with its seam), the lines square
/// to the axis that sweep a plane bounded by two circles (an annulus) or,
/// from the axis, by one (a disc); the corners off the axis, each sweeping a
/// circle with its vertex; and whether the profile touches the axis (a line
/// on it sweeps nothing; a profile clear of it sweeps a ring, genus one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turned {
    pub(crate) periodic: u32,
    pub(crate) annuli: u32,
    pub(crate) discs: u32,
    pub(crate) corners: u32,
    pub(crate) touches: bool,
}

impl Turned {
    /// A profile of `periodic` lines sweeping a cylinder or a cone, `annuli`
    /// and `discs` lines square to the axis, `corners` corners off it, and
    /// touching it or not.
    pub fn new(periodic: u32, annuli: u32, discs: u32, corners: u32, touches: bool) -> Turned {
        Turned {
            periodic,
            annuli,
            discs,
            corners,
            touches,
        }
    }
}

/// The solid a profile turns out, from nothing: V the corners off the axis,
/// E their circles and a seam for each periodic face, F a face for each
/// element off the axis, L one loop for each periodic face and disc and two
/// for each annulus; one shell, and a ring's genus where the profile is
/// clear of the axis. Euler–Poincaré: V − E + F − (L − F) = 2 − 2G, each
/// periodic face adding +1 − 1 to F and E and an annulus' second loop
/// balanced by the two corners it ends at.
fn turned(t: Turned, profile: KernelProfile) -> Result<Delta, Gap> {
    let c = |n: u32| i32::try_from(n).map_err(|_| Gap::Underflow);
    let (p, a, d, v) = (c(t.periodic)?, c(t.annuli)?, c(t.discs)?, c(t.corners)?);
    let sum = |xs: &[i32]| {
        xs.iter()
            .try_fold(0i32, |acc, x| acc.checked_add(*x))
            .ok_or(Gap::Underflow)
    };
    let two_a = a.checked_mul(2).ok_or(Gap::Underflow)?;
    let walls = profile.per_periodic_wall().times(p)?;
    Delta::new(
        v,
        sum(&[v, p])?,
        sum(&[p, a, d])?,
        sum(&[p, two_a, d])?,
        1,
        if t.touches { 0 } else { 1 },
    )
    .plus(walls)
}

/// Why a delta is not predicted. Never a guess: the kernel is the oracle here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    /// A polygon needs at least three sides.
    DegenerateProfile,
    /// A feature kind the board has no delta for yet.
    NotModelled,
    /// The feature has no profile of a known shape.
    NoProfile,
    /// The step needs a solid to act on and there is none.
    NoBaseSolid,
    /// The base is more than one solid.
    ManySolids,
    /// Additive onto an existing solid: the result depends on contact.
    NeedsRehearsal(Reaction),
    /// A transform of no instances.
    NoInstances,
    /// A cut by a sketch with more than one profile: an island may stand, and
    /// the counts depend on which. Settled by rehearsal.
    ManyProfiles,
    /// The base feature has not been built, so there are no facts to add to.
    BaseNotBuilt,
    /// The delta would take a count below zero, or past what a count holds.
    Underflow,
    /// The edges it works on are not resolved yet: the kernel has to be asked
    /// about the shape before this is even a question.
    NeedsReference,
    /// A value it depends on is not given yet (`?`, Law 12): an open question,
    /// counted, never a guess.
    NeedsValue,
    /// A solid read from a file (T4.3): it has no delta, what it holds is
    /// the kernel's to say (Law 14).
    Imported,
}

fn polygon_sides(shape: ProfileShape) -> Result<Option<i32>, Gap> {
    match shape {
        ProfileShape::Polygon { sides } if sides >= 3 => i32::try_from(sides)
            .map(Some)
            .map_err(|_| Gap::DegenerateProfile),
        ProfileShape::Polygon { .. } => Err(Gap::DegenerateProfile),
        ProfileShape::Circle => Ok(None),
    }
}

/// `a·n + b` for an n-gon's counts; past what a count holds is a [`Gap::Underflow`].
fn per_side(a: i32, n: i32, b: i32) -> Result<i32, Gap> {
    a.checked_mul(n)
        .and_then(|an| an.checked_add(b))
        .ok_or(Gap::Underflow)
}

/// The solid a profile sweeps out, from nothing: a prism, or a cylinder with its seam.
fn tool_solid(shape: ProfileShape, profile: KernelProfile) -> Result<Delta, Gap> {
    Ok(match polygon_sides(shape)? {
        Some(n) => Delta::new(
            per_side(2, n, 0)?,
            per_side(3, n, 0)?,
            per_side(1, n, 2)?,
            per_side(1, n, 2)?,
            1,
            0,
        ),
        None => Delta::new(2, 3, 3, 3, 1, 0).plus(profile.per_periodic_wall())?,
    })
}

/// A through-cut by a profile strictly inside both end faces: the end faces
/// each gain an inner loop, the walls are new faces, the genus rises by one.
fn through_cut(shape: ProfileShape, profile: KernelProfile) -> Result<Delta, Gap> {
    Ok(match polygon_sides(shape)? {
        Some(n) => Delta::new(
            per_side(2, n, 0)?,
            per_side(3, n, 0)?,
            n,
            per_side(1, n, 2)?,
            0,
            1,
        ),
        None => Delta::new(2, 3, 1, 3, 0, 1).plus(profile.per_periodic_wall())?,
    })
}

/// A blind cut by a profile strictly inside the face it enters, its floor short
/// of the far face. The entry face gains an inner loop; the walls and the floor
/// are new faces; the genus does not change (the far face is untouched).
///
/// Derived for an n-gon: 2n vertices (n on the entry rim, n on the floor rim),
/// 3n edges (n on each rim, n verticals), n + 1 faces (n walls, one floor),
/// n + 2 loops (one per wall, one on the floor, one inner loop on the entry
/// face). For a circle the rims are one edge each and the seam is the third:
/// (2,3,2,3,0,0). Euler–Poincaré on the box: V − E + F − (L − F) = 2 holds
/// before and after.
fn blind_cut(shape: ProfileShape, profile: KernelProfile) -> Result<Delta, Gap> {
    Ok(match polygon_sides(shape)? {
        Some(n) => Delta::new(
            per_side(2, n, 0)?,
            per_side(3, n, 0)?,
            per_side(1, n, 1)?,
            per_side(1, n, 2)?,
            0,
            0,
        ),
        None => Delta::new(2, 3, 2, 3, 0, 0).plus(profile.per_periodic_wall())?,
    })
}

/// An island a blind cut leaves standing, of an m-gon: its m walls and its
/// top are new faces (m + 1); 2m vertices and 3m edges (m round its top, m
/// round its foot on the floor, m up its corners); m + 2 loops (one per wall,
/// one on its top, and the inner loop it makes in the floor). For a circle the
/// rims are one edge each and the seam the third: (2,3,2,3,0,0). The same
/// numbers as a blind cut of that profile: the island is the cut turned inside
/// out. So a blind ring of a circle in a circle is (4,6,4,6,0,0) on the box:
/// floor, two walls, their rims and seams, the island's top; Euler–Poincaré
/// holds, 12 − 18 + 10 − (12 − 10) = 2.
fn island(shape: ProfileShape, profile: KernelProfile) -> Result<Delta, Gap> {
    blind_cut(shape, profile)
}

/// One filleted convex edge: its end vertices each split in two, the edge is
/// replaced by two tangent lines and two end arcs, and one face is added.
/// Confirmed by the kernel: (10,15,7,9) becomes (12,18,8,10) on the plate.
const ISOLATED_EDGE_LOCAL_OP: Delta = Delta::new(2, 3, 1, 1, 0, 0);

fn solid_of(before: Facts) -> Result<(), Gap> {
    match before.solids {
        0 => Err(Gap::NoBaseSolid),
        1 => Ok(()),
        _ => Err(Gap::ManySolids),
    }
}

impl Step {
    #[cfg(test)]
    pub(crate) fn reaction(self) -> Reaction {
        match self {
            Step::Sweep { .. } => Reaction::SweepProfile,
            Step::Boolean { .. } => Reaction::BooleanWithBase,
            Step::LocalOp { .. } | Step::Loops { .. } | Step::Rim | Step::OnBevels { .. } => {
                Reaction::LocalOperation
            }
            Step::Boss { .. } => Reaction::BooleanWithBase,
            Step::InteriorThrough { .. } | Step::Island { .. } => Reaction::BooleanWithBase,
            Step::Revolve(_) => Reaction::SweepProfile,
            Step::Transform { .. } => Reaction::Transform,
            Step::Groove { .. } | Step::Touch { .. } | Step::Keyway => Reaction::BooleanWithBase,
        }
    }

    /// The predicted change in the facts, given the facts before the step,
    /// on the kernel in use.
    pub fn delta(self, before: Facts) -> Result<Delta, Gap> {
        self.delta_on(before, KernelProfile::Occt)
    }

    /// The predicted change on a kernel of the given profile.
    pub(crate) fn delta_on(self, before: Facts, profile: KernelProfile) -> Result<Delta, Gap> {
        let tool_solid = |s| tool_solid(s, profile);
        let through_cut = |s| through_cut(s, profile);
        let blind_cut = |s| blind_cut(s, profile);
        let island = |s| island(s, profile);
        match self {
            Step::Sweep { shape, op } => match op {
                Operation::Additive => tool_solid(shape),
                Operation::SubtractiveThrough | Operation::SubtractiveBlind => {
                    tool_solid(shape).map(|_| Delta::ZERO)
                }
            },
            Step::Boolean { shape, op } => match op {
                Operation::Additive => match before.solids {
                    0 => tool_solid(shape).map(|_| Delta::ZERO),
                    _ => Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase)),
                },
                Operation::SubtractiveThrough => {
                    solid_of(before)?;
                    through_cut(shape)
                }
                Operation::SubtractiveBlind => {
                    solid_of(before)?;
                    blind_cut(shape)
                }
            },
            Step::LocalOp { edges } => {
                solid_of(before)?;
                let k = i32::try_from(edges).map_err(|_| Gap::Underflow)?;
                ISOLATED_EDGE_LOCAL_OP.times(k)
            }
            Step::Loops { edges } => {
                solid_of(before)?;
                let n = i32::try_from(edges).map_err(|_| Gap::Underflow)?;
                Delta::new(1, 2, 1, 1, 0, 0).times(n)
            }
            Step::OnBevels { edges } => {
                solid_of(before)?;
                let n = i32::try_from(edges).map_err(|_| Gap::Underflow)?;
                Delta::new(3, 4, 1, 1, 0, 0).times(n)
            }
            Step::Rim => {
                solid_of(before)?;
                // the bevel is a periodic face, its seam as the wall's (measured
                // on Fusion, cad-core-035-R3)
                Delta::new(1, 2, 1, 1, 0, 0).plus(profile.per_periodic_wall())
            }
            Step::Boss { shape } => {
                solid_of(before)?;
                island(shape)
            }
            Step::InteriorThrough { shape } => through_cut(shape),
            Step::Revolve(t) => match before.solids {
                0 => turned(t, profile),
                _ => Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase)),
            },
            Step::Island { shape } => island(shape),
            Step::Groove { from, to } => {
                solid_of(before)?;
                turned(to, profile)?.plus(turned(from, profile)?.times(-1)?)
            }
            Step::Keyway => {
                solid_of(before)?;
                // open at both ends, it breaks the bore's wall through: with no seam that wall
                // is one loop round the notch, so it keeps neither its circles' loop nor a seam
                // to lack (measured on Fusion: 2 vertices, an edge and a loop fewer than the
                // wall's own term and OCCT's delta together)
                Ok(match profile {
                    KernelProfile::Occt => Delta::new(8, 11, 3, 3, 0, 0),
                    KernelProfile::Unseamed => Delta::new(6, 10, 3, 2, 0, 0),
                })
            }
            Step::Touch { arcs } => {
                let k = i32::try_from(arcs).map_err(|_| Gap::Underflow)?;
                // OCCT splits an edge where the touching line meets each end wall's arc;
                // a kernel with no seam splits nothing (Fusion, T5 cad-core-035-R7)
                Ok(match profile {
                    KernelProfile::Occt => Delta::new(k, k, 0, 0, 0, 0),
                    KernelProfile::Unseamed => Delta::ZERO,
                })
            }
            Step::Transform { source, instances } => {
                let k = i32::try_from(instances).map_err(|_| Gap::Underflow)?;
                // the copies besides the one it repeats
                match k.checked_sub(1) {
                    Some(more) if k > 0 => source.times(more),
                    Some(_) | None => Err(Gap::NoInstances),
                }
            }
        }
    }
}

/// The postcondition of a word: `before` plus the sum of its steps' deltas.
/// Every step is judged against the base the word started from, so a sweep's
/// own solid is not mistaken for the base its boolean acts on.
pub fn postcondition(before: Facts, steps: &[Step]) -> Result<Facts, Gap> {
    postcondition_on(before, steps, KernelProfile::Occt)
}

/// The postcondition on a kernel of the given profile.
pub fn postcondition_on(
    before: Facts,
    steps: &[Step],
    profile: KernelProfile,
) -> Result<Facts, Gap> {
    steps
        .iter()
        .try_fold(Delta::ZERO, |sum, step| {
            sum.plus(step.delta_on(before, profile)?)
        })?
        .apply(before)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Ledger;
    use Operation::*;
    use ProfileShape::*;

    const NOTHING: Facts = Facts {
        solids: 0,
        euler: Euler {
            vertices: 0,
            edges: 0,
            faces: 0,
            loops: 0,
            shells: 0,
            genus: 0,
        },
    };

    fn facts(v: u32, e: u32, f: u32, l: u32, s: u32, g: u32) -> Facts {
        Facts {
            solids: s,
            euler: Euler {
                vertices: v,
                edges: e,
                faces: f,
                loops: l,
                shells: s,
                genus: g,
            },
        }
    }

    fn pad(shape: ProfileShape) -> [Step; 2] {
        [
            Step::Sweep {
                shape,
                op: Additive,
            },
            Step::Boolean {
                shape,
                op: Additive,
            },
        ]
    }

    fn pocket(shape: ProfileShape) -> [Step; 2] {
        [
            Step::Sweep {
                shape,
                op: SubtractiveThrough,
            },
            Step::Boolean {
                shape,
                op: SubtractiveThrough,
            },
        ]
    }

    /// The kernel profile (ruled 2026-10-22): a boss and a bore under a
    /// profile with no seam on a periodic face are written out as what they
    /// would be, an edge fewer and a loop more per cylinder wall, and balance
    /// as OCCT's do; a prism has no periodic face and counts alike under both.
    /// The board predicts with OCCT's.
    #[test]
    fn a_kernel_profile_without_seams_counts_each_cylinder_wall_differently() {
        let unseamed = |before, steps: &[Step]| {
            postcondition_on(before, steps, KernelProfile::Unseamed).unwrap()
        };
        let boss = unseamed(NOTHING, &pad(Circle));
        assert_eq!(boss, facts(2, 2, 3, 4, 1, 0));
        assert_eq!(boss.euler.check(), Ledger::Balanced);
        let block = postcondition(NOTHING, &pad(Polygon { sides: 4 })).unwrap();
        let bored = unseamed(block, &pocket(Circle));
        assert_eq!(bored, facts(10, 14, 7, 10, 1, 1));
        assert_eq!(bored.euler.check(), Ledger::Balanced);
        // a hole's rim chamfered: the bevel, a cone, has no seam either
        let rimmed = unseamed(bored, &[Step::Rim]);
        assert_eq!(rimmed, facts(11, 15, 8, 12, 1, 1));
        assert_eq!(rimmed.euler.check(), Ledger::Balanced);
        assert_eq!(
            postcondition(block, &pocket(Circle)),
            Ok(facts(10, 15, 7, 9, 1, 1))
        );
        for n in 3..=8 {
            let prism = pad(Polygon { sides: n });
            assert_eq!(
                postcondition_on(NOTHING, &prism, KernelProfile::Unseamed),
                postcondition(NOTHING, &prism)
            );
        }
        assert!(KernelProfile::Occt.verified() && KernelProfile::Unseamed.verified());
    }

    /// A cut whose sketch plane touches a cylinder leaves OCCT a vertex and an
    /// edge at each end wall's arc; a kernel with no seam splits nothing there
    /// (measured on Fusion, the spindle's, the pulleys' keyways: two vertices
    /// and edges fewer than OCCT's).
    #[test]
    fn a_touch_splits_an_edge_on_occt_and_nothing_without_a_seam() {
        let touch = Step::Touch { arcs: 2 };
        let solid = facts(2, 2, 3, 4, 1, 0);
        assert_eq!(
            touch.delta_on(solid, KernelProfile::Occt),
            Ok(Delta::new(2, 2, 0, 0, 0, 0))
        );
        assert_eq!(
            touch.delta_on(solid, KernelProfile::Unseamed),
            Ok(Delta::ZERO)
        );
    }

    /// A keyway open at both ends of a bore breaks the bore's wall through,
    /// so the wall is one loop round the notch and has no circle, or seam,
    /// of its own to count: on a kernel with no seam it is two vertices, an
    /// edge and a loop fewer than OCCT's delta and the wall's own term
    /// together (measured on Fusion, both pulleys).
    #[test]
    fn a_keyway_open_at_both_ends_leaves_no_seam_term_for_the_wall_it_breaks() {
        let solid = facts(14, 23, 14, 19, 1, 1);
        let on = |p| Step::Keyway.delta_on(solid, p).unwrap();
        assert_eq!(on(KernelProfile::Occt), Delta::new(8, 11, 3, 3, 0, 0));
        assert_eq!(on(KernelProfile::Unseamed), Delta::new(6, 10, 3, 2, 0, 0));
    }

    /// Pad of a 4-gon from nothing predicts the box (8,12,6,6,1,0).
    #[test]
    fn pad_of_a_4_gon_predicts_the_box() {
        assert_eq!(
            postcondition(NOTHING, &pad(Polygon { sides: 4 })),
            Ok(facts(8, 12, 6, 6, 1, 0))
        );
    }

    /// Through-pocket of a circle predicts the recorded Hole, seam edge included.
    #[test]
    fn through_pocket_of_a_circle_predicts_the_recorded_hole() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        assert_eq!(
            postcondition(boxed, &pocket(Circle)),
            Ok(facts(10, 15, 7, 9, 1, 1))
        );
    }

    /// Every predicted state is itself on the Euler ledger.
    #[test]
    fn predictions_balance_for_every_polygon() {
        for n in 3..=12 {
            let solid = postcondition(NOTHING, &pad(Polygon { sides: n }));
            let Ok(solid) = solid else {
                panic!("{n}: {solid:?}")
            };
            assert_eq!(solid.euler.check(), Ledger::Balanced, "pad {n}");
            for cut in [Polygon { sides: n }, Circle] {
                let holed = postcondition(solid, &pocket(cut));
                let Ok(holed) = holed else {
                    panic!("{n}: {holed:?}")
                };
                assert_eq!(holed.euler.check(), Ledger::Balanced, "pad {n} cut {cut:?}");
            }
        }
        let cyl = postcondition(NOTHING, &pad(Circle));
        let Ok(cyl) = cyl else { panic!("{cyl:?}") };
        assert_eq!(cyl, facts(2, 3, 3, 3, 1, 0));
        assert_eq!(cyl.euler.check(), Ledger::Balanced);
    }

    /// A pocket changes the genus by one and adds no solid.
    #[test]
    fn subtractive_through_raises_genus_not_shells() {
        let d = Step::Boolean {
            shape: Circle,
            op: SubtractiveThrough,
        }
        .delta(facts(8, 12, 6, 6, 1, 0));
        assert_eq!(d, Ok(Delta::new(2, 3, 1, 3, 0, 1)));
    }

    /// Red: a deliberately wrong delta does not reproduce the recorded Hole.
    #[test]
    fn wrong_delta_misses_the_recorded_hole() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        let no_seam = Delta::new(2, 2, 1, 3, 0, 1).apply(boxed);
        assert_ne!(no_seam, Ok(facts(10, 15, 7, 9, 1, 1)));
        let hex_for_circle = postcondition(boxed, &pocket(Polygon { sides: 6 }));
        assert_ne!(hex_for_circle, Ok(facts(10, 15, 7, 9, 1, 1)));
    }

    #[test]
    fn steps_name_their_reactions() {
        let r = |s: Step| s.reaction();
        assert_eq!(
            r(Step::Sweep {
                shape: Circle,
                op: Additive
            }),
            Reaction::SweepProfile
        );
        assert_eq!(
            r(Step::Boolean {
                shape: Circle,
                op: Additive
            }),
            Reaction::BooleanWithBase
        );
        assert_eq!(r(Step::LocalOp { edges: 1 }), Reaction::LocalOperation);
        assert_eq!(
            r(Step::Transform {
                source: Delta::ZERO,
                instances: 2
            }),
            Reaction::Transform
        );
    }

    /// Red: the gaps are named, not guessed.
    #[test]
    fn unpredictable_steps_are_gaps() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        assert_eq!(
            postcondition(NOTHING, &pad(Polygon { sides: 2 })),
            Err(Gap::DegenerateProfile)
        );
        assert_eq!(
            postcondition(NOTHING, &pocket(Circle)),
            Err(Gap::NoBaseSolid)
        );
        assert_eq!(
            postcondition(boxed, &pad(Circle)),
            Err(Gap::NeedsRehearsal(Reaction::BooleanWithBase))
        );
        assert_eq!(
            postcondition(facts(16, 24, 12, 12, 2, 0), &pocket(Circle)),
            Err(Gap::ManySolids)
        );
        assert_eq!(
            Step::Transform {
                source: Delta::ZERO,
                instances: 0
            }
            .delta(boxed),
            Err(Gap::NoInstances)
        );
    }

    /// Local operation: one filleted edge of the box adds the fillet face; the
    /// result still balances.
    #[test]
    fn filleting_one_box_edge_balances() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        let filleted = postcondition(boxed, &[Step::LocalOp { edges: 1 }]);
        assert_eq!(filleted, Ok(facts(10, 15, 7, 7, 1, 0)));
        let Ok(f) = filleted else { return };
        assert_eq!(f.euler.check(), Ledger::Balanced);
        assert_eq!(
            postcondition(NOTHING, &[Step::LocalOp { edges: 1 }]),
            Err(Gap::NoBaseSolid)
        );
    }

    /// Transform: a through-hole patterned to three instances is three holes.
    #[test]
    fn three_hole_pattern_has_genus_three() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        let Ok(one) = Step::Boolean {
            shape: Circle,
            op: SubtractiveThrough,
        }
        .delta(boxed) else {
            panic!("no cut delta")
        };
        let three = postcondition(
            boxed,
            &[
                Step::Boolean {
                    shape: Circle,
                    op: SubtractiveThrough,
                },
                Step::Transform {
                    source: one,
                    instances: 3,
                },
            ],
        );
        assert_eq!(three, Ok(facts(14, 21, 9, 15, 1, 3)));
        let Ok(t) = three else { return };
        assert_eq!(t.euler.check(), Ledger::Balanced);
    }

    #[test]
    fn delta_driving_a_count_negative_is_underflow() {
        assert_eq!(
            Delta::new(-1, 0, 0, 0, 0, 0).apply(NOTHING),
            Err(Gap::Underflow)
        );
    }
    /// A rectangle with two Ø circles inside it, swept: one solid, two through holes.
    /// Derived: the box (8,12,6,6,1,0) plus two cuts of (2,3,1,3,0,1) each.
    #[test]
    fn a_pad_with_two_holes_composes() {
        let steps = [
            Step::Sweep {
                shape: Polygon { sides: 4 },
                op: Additive,
            },
            Step::Boolean {
                shape: Polygon { sides: 4 },
                op: Additive,
            },
            Step::InteriorThrough { shape: Circle },
            Step::InteriorThrough { shape: Circle },
        ];
        let made = postcondition(NOTHING, &steps);
        assert_eq!(made, Ok(facts(12, 18, 8, 12, 1, 2)));
        let Ok(m) = made else { return };
        assert_eq!(m.euler.check(), Ledger::Balanced);
    }

    /// A circle with a circle inside it is a tube: 4 vertices, 6 edges, 4 faces.
    #[test]
    fn a_tube_composes() {
        let steps = [
            Step::Sweep {
                shape: Circle,
                op: Additive,
            },
            Step::Boolean {
                shape: Circle,
                op: Additive,
            },
            Step::InteriorThrough { shape: Circle },
        ];
        let made = postcondition(NOTHING, &steps);
        assert_eq!(made, Ok(facts(4, 6, 4, 6, 1, 1)));
        let Ok(m) = made else { return };
        assert_eq!(m.euler.check(), Ledger::Balanced);
    }

    /// Every outline with k circular holes balances: each hole adds (2,3,1,3,0,1).
    #[test]
    fn k_holes_balance_for_every_outline() {
        for n in 3..=8 {
            for k in 0..=4 {
                let mut steps = vec![
                    Step::Sweep {
                        shape: Polygon { sides: n },
                        op: Additive,
                    },
                    Step::Boolean {
                        shape: Polygon { sides: n },
                        op: Additive,
                    },
                ];
                steps.extend((0..k).map(|_| Step::InteriorThrough { shape: Circle }));
                let made = postcondition(NOTHING, &steps);
                let Ok(m) = made else {
                    panic!("{n} {k}: {made:?}")
                };
                assert_eq!(m.euler.check(), Ledger::Balanced, "{n} sides, {k} holes");
                assert_eq!(m.euler.genus, k, "{n} sides, {k} holes");
            }
        }
    }

    /// k disjoint circular profiles in one through-pocket: k separate through holes,
    /// k × (2,3,1,3,0,1). Derived by hand: each cylinder wall is one face with one loop,
    /// its two rims are two edges and the seam is a third; two vertices (one on each rim);
    /// each end face gains an inner loop; the genus rises by one.
    #[test]
    fn disjoint_circles_in_one_pocket_are_k_separate_holes() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        for k in 1..=5_u32 {
            let steps: Vec<Step> = (0..k)
                .flat_map(|_| {
                    [
                        Step::Sweep {
                            shape: Circle,
                            op: SubtractiveThrough,
                        },
                        Step::Boolean {
                            shape: Circle,
                            op: SubtractiveThrough,
                        },
                    ]
                })
                .collect();
            let made = postcondition(boxed, &steps);
            assert_eq!(
                made,
                Ok(facts(8 + 2 * k, 12 + 3 * k, 6 + k, 6 + 3 * k, 1, k)),
                "{k}"
            );
            let Ok(m) = made else { return };
            assert_eq!(m.euler.check(), Ledger::Balanced, "{k}");
        }
    }

    /// An n-gon through-pocket: n walls (n faces), 2n rim vertices, 3n edges (n on each
    /// rim, n verticals), n + 2 loops (one per wall, one on each end face), genus + 1.
    #[test]
    fn disjoint_n_gons_in_one_pocket_balance() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        for n in 3..=8 {
            let one = postcondition(
                boxed,
                &[
                    Step::Sweep {
                        shape: Polygon { sides: n },
                        op: SubtractiveThrough,
                    },
                    Step::Boolean {
                        shape: Polygon { sides: n },
                        op: SubtractiveThrough,
                    },
                ],
            );
            assert_eq!(
                one,
                Ok(facts(8 + 2 * n, 12 + 3 * n, 6 + n, 6 + n + 2, 1, 1)),
                "{n}"
            );
            let Ok(m) = one else { return };
            assert_eq!(m.euler.check(), Ledger::Balanced, "{n} sides");
        }
    }

    /// A blind cut by a circle: a wall and a floor, the entry face gains an inner loop,
    /// genus unchanged: (2,3,2,3,0,0). Euler–Poincaré holds before and after.
    #[test]
    fn a_blind_circle_adds_a_floor_and_leaves_the_genus() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        let made = postcondition(
            boxed,
            &[
                Step::Sweep {
                    shape: Circle,
                    op: SubtractiveBlind,
                },
                Step::Boolean {
                    shape: Circle,
                    op: SubtractiveBlind,
                },
            ],
        );
        assert_eq!(made, Ok(facts(10, 15, 8, 9, 1, 0)));
        let Ok(m) = made else { return };
        assert_eq!(m.euler.check(), Ledger::Balanced);
    }

    /// A blind n-gon: n walls and a floor; 2n vertices, 3n edges, n + 2 loops.
    #[test]
    fn a_blind_n_gon_balances() {
        let boxed = facts(8, 12, 6, 6, 1, 0);
        for n in 3..=8 {
            let made = postcondition(
                boxed,
                &[
                    Step::Sweep {
                        shape: Polygon { sides: n },
                        op: SubtractiveBlind,
                    },
                    Step::Boolean {
                        shape: Polygon { sides: n },
                        op: SubtractiveBlind,
                    },
                ],
            );
            assert_eq!(
                made,
                Ok(facts(8 + 2 * n, 12 + 3 * n, 7 + n, 6 + n + 2, 1, 0)),
                "{n}"
            );
            let Ok(m) = made else { return };
            assert_eq!(m.euler.check(), Ledger::Balanced, "{n} sides");
        }
    }

    /// A blind ring on the box: the outline's blind cut and the island its hole
    /// leaves. Circle in circle: floor, two walls, their rims and seams, the
    /// island's top, (4,6,4,6,0,0); a circle in a rectangle (10,15,7,9,0,0).
    #[test]
    fn a_blind_ring_is_the_cut_and_its_island() {
        let block = facts(8, 12, 6, 6, 1, 0);
        let ring = |outer: ProfileShape, inner: ProfileShape| {
            postcondition(
                block,
                &[
                    Step::Sweep {
                        shape: outer,
                        op: SubtractiveBlind,
                    },
                    Step::Boolean {
                        shape: outer,
                        op: SubtractiveBlind,
                    },
                    Step::Island { shape: inner },
                ],
            )
        };
        let groove = ring(Circle, Circle).unwrap();
        assert_eq!(groove, facts(12, 18, 10, 12, 1, 0));
        assert_eq!(groove.euler.check(), Ledger::Balanced);
        let frame = ring(Polygon { sides: 4 }, Circle).unwrap();
        assert_eq!(frame, facts(18, 27, 13, 15, 1, 0));
        assert_eq!(frame.euler.check(), Ledger::Balanced);
    }
}
