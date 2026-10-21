//! The assembly's DoF ledger (V&S: CAD fundamentals, the assembly row; Law 9)
//! over the mate tree. Six degrees of freedom per instance, a rigid part;
//! six taken by `ground`; and between each pair of instances mated, what the
//! joint their mates make together removes, by the mate table: a journal in a
//! bore or an axis on an axis 4 (cylindrical), a face on a face 3 (planar), a
//! bolt layout 6 (fixed); a journal or axis with a face on the same pair is a
//! revolute joint (5), a bolt layout with a face a fixed one (6). Anything
//! else on one pair is over-constrained, or not yet solved (Law 8). A mate
//! between two instances already joined through others closes a loop, and
//! loops are not yet solved: an explicit gap, refused when it is made.
//!
//! Grübler–Kutzbach is necessary, not sufficient: a ledger that balances
//! says the counts are right, not that the mates can be met together.

use std::collections::BTreeMap;

use crate::assembly::InstanceId;
use crate::board::Board;
use crate::dof::{MateKind, RIGID_PART_DOF};
use crate::interface::InterfaceKind;
use crate::mate::{Mate, MateId, MateRefusal, Mating};

/// What the report says of the ledger: the counts are necessary, not sufficient.
pub const NECESSARY_NOT_SUFFICIENT: &str = "Grübler–Kutzbach is necessary, not sufficient: the ledger says the counts are right, not that the mates can all be met (the solver says that)";

/// The joint the mates on one pair make together, by the mate table: the
/// removal, or why the pair is refused.
pub(crate) fn joint(matings: &[Mating]) -> Result<MateKind, Combine> {
    use Mating::*;
    let face_and = |other: Mating| {
        matings.len() == 2 && matings.contains(&FaceOnFace) && matings.contains(&other)
    };
    match matings {
        [one] => return Ok(one.joint()),
        _ if face_and(JournalInBore) || face_and(AxisOnAxis) => return Ok(MateKind::Revolute),
        _ if face_and(BoltPatterns) || face_and(BoltCircles) => return Ok(MateKind::Fixed),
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

/// The freedom a joint leaves, named.
fn freedoms(joint: Option<MateKind>) -> &'static [&'static str] {
    match joint {
        None => &[
            "along x", "along y", "along z", "about x", "about y", "about z",
        ],
        Some(MateKind::Planar) => &[
            "along the face",
            "along the face, square to that",
            "about the face's normal",
        ],
        Some(MateKind::Cylindrical) => &["along the axis", "about the axis"],
        Some(MateKind::Revolute) => &["about the axis"],
        Some(MateKind::Prismatic) => &["along the axis"],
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
    /// Held only by mates that wait on a tbd part's interface: free until it
    /// is designed (Law 12: a gap counted, never a guess).
    pending: bool,
    /// The mates between it and its parent, in the order written.
    mates: Vec<MateId>,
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
        match (self.pending, self.joint) {
            (false, Some(j)) => RIGID_PART_DOF.saturating_sub(j.removes()),
            (true, _) | (false, None) => RIGID_PART_DOF,
        }
    }

    /// The freedoms it has left, named.
    pub fn freedoms(&self) -> &'static [&'static str] {
        match (self.grounded, self.pending) {
            (true, _) => &[],
            (false, true) => freedoms(None),
            (false, false) => freedoms(self.joint),
        }
    }

    /// Whether it waits on a tbd part's interface.
    pub fn pending(&self) -> bool {
        self.pending
    }

    pub(crate) fn parent(&self) -> Option<InstanceId> {
        self.parent
    }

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
    /// The mates written between each pair, in the order written.
    fn pairs(&self, mates: &[MateId]) -> BTreeMap<(InstanceId, InstanceId), Vec<MateId>> {
        let mut pairs: BTreeMap<_, Vec<MateId>> = BTreeMap::new();
        for id in mates {
            if let Some(m) = self.get(*id) {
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
    /// interface of a tbd part, or a size its part left `?`.
    pub fn mate_pending(&self, mate: &Mate) -> bool {
        mate.ends().iter().any(|e| {
            let tbd = self
                .part_of(e.instance())
                .and_then(|p| self.get(p))
                .is_none_or(crate::assembly::Part::is_tbd);
            let o = e.interface();
            let no_size = o.kind.sized() && o.nominal.is_none();
            let unlaid = matches!(
                o.kind,
                InterfaceKind::BoltCircle | InterfaceKind::BoltPattern
            ) && o.layout.is_none();
            tbd || no_size || unlaid
        })
    }

    /// Whether the mate may be made: the mates on its pair make a joint of
    /// the table, within the six one instance has against another; and it
    /// closes no loop through other mates or the ground.
    pub(crate) fn admit_mate(&self, mate: &Mate) -> Result<(), MateRefusal> {
        let [a, b] = mate.ends();
        let (a, b) = (a.instance(), b.instance());
        let mates = self.iter::<MateId>();
        let pairs = self.pairs(&mates);
        if let Some(on) = pairs.get(&pair(a, b)) {
            let mut matings: Vec<Mating> = on
                .iter()
                .filter_map(|m| self.get(*m).map(Mate::mating))
                .collect();
            matings.push(mate.mating());
            return match joint(&matings) {
                Ok(_) => Ok(()),
                Err(why) => Err(self.over(a, b, &matings, why)),
            };
        }
        let groups = Groups::new(self, &mates);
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
        if groups.group(a).is_some() && groups.group(a) == groups.group(b) {
            return Err(MateRefusal::ClosedLoop {
                a: self.instance_name(a),
                b: self.instance_name(b),
                through: if groups.grounded(a) {
                    "other mates and the ground"
                } else {
                    "other mates"
                },
            });
        }
        Ok(())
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
                    if placed.contains_key(&child) {
                        continue;
                    }
                    let ms: Vec<&Mate> = on.iter().filter_map(|m| self.get(*m)).collect();
                    let matings: Vec<Mating> = ms.iter().map(|m| m.mating()).collect();
                    placed.insert(
                        child,
                        Mobility {
                            instance: child,
                            parent: Some(parent),
                            joint: joint(&matings).ok(),
                            grounded: grounded(child),
                            pending: ms.iter().any(|m| self.mate_pending(m)),
                            mates: on.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pairs_combine_by_the_mate_table() {
        use Mating::*;
        assert_eq!(joint(&[JournalInBore]), Ok(MateKind::Cylindrical));
        assert_eq!(joint(&[FaceOnFace]), Ok(MateKind::Planar));
        assert_eq!(joint(&[BoltPatterns]), Ok(MateKind::Fixed));
        assert_eq!(joint(&[AxisOnAxis]), Ok(MateKind::Cylindrical));
        // a journal and a face on one pair: revolute, 5 in all
        assert_eq!(joint(&[JournalInBore, FaceOnFace]), Ok(MateKind::Revolute));
        assert_eq!(joint(&[FaceOnFace, JournalInBore]), Ok(MateKind::Revolute));
        assert_eq!(MateKind::Revolute.removes(), 5);
        // a face that seats a bolt layout: fixed, 6 in all
        assert_eq!(joint(&[FaceOnFace, BoltPatterns]), Ok(MateKind::Fixed));
        // more than six: over-constrained; six or fewer not a joint: a gap
        assert_eq!(
            joint(&[JournalInBore, BoltPatterns]),
            Err(Combine::Over(10))
        );
        assert_eq!(
            joint(&[FaceOnFace, BoltPatterns, FaceOnFace]),
            Err(Combine::Over(12))
        );
        assert_eq!(joint(&[FaceOnFace, FaceOnFace]), Err(Combine::Unsolved));
    }
}
