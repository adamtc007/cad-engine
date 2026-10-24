//! Choice points (V&S: Planning and rehearsal, "Limits on rehearsal"): a
//! quantity the source writes as alternatives (`5 mm :or 3 mm fillet`), on
//! the board (layer 0) with the step of the history it belongs to. Branching
//! happens only here, at a choice the author declared, never one the runtime
//! invents (Law 10); the alternatives are the author's, two or three, of one
//! unit. Rehearsal settles a choice point by the first alternative, in
//! written order, whose dependent steps all verify against the kernel's
//! facts, and records which.

use crate::board::{Board, BoardError, NodeId};
use crate::kinds::EdgeKind;
use crate::table::{Fact, Key};
use board_core::api::{Handle, Ops};

/// The most choice points in flight at once: a third before the first two
/// are settled is refused (≤ 9 forks, a runbook a reader can follow).
pub const IN_FLIGHT: usize = 2;

/// A choice point: its name, the step it belongs to, the unit its
/// alternatives are of, the alternatives in written order, and the one
/// rehearsal settled it by, once it has.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoicePoint {
    name: String,
    step: NodeId,
    unit: &'static str,
    alternatives: Vec<f64>,
    settled: Option<usize>,
}

impl ChoicePoint {
    /// A choice point at `step` among `alternatives`, two or three of them,
    /// each a number of `unit`; `None` for fewer than two or more than three.
    pub fn new(
        name: impl Into<String>,
        step: NodeId,
        unit: &'static str,
        alternatives: Vec<f64>,
    ) -> Option<ChoicePoint> {
        (2..=3).contains(&alternatives.len()).then(|| ChoicePoint {
            name: name.into(),
            step,
            unit,
            alternatives,
            settled: None,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The step of the history the choice belongs to.
    pub fn step(&self) -> NodeId {
        self.step
    }

    /// What the alternatives are: a length, a diameter, an angle or a count.
    pub fn unit(&self) -> &'static str {
        self.unit
    }

    /// The alternatives, in written order.
    pub fn alternatives(&self) -> &[f64] {
        &self.alternatives
    }

    /// The alternative rehearsal settled it by, once it has.
    pub fn settled(&self) -> Option<usize> {
        self.settled
    }
}

/// What is recorded on a choice point: which alternative settled it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceFact {
    /// The alternative at this place in written order verified.
    Settled(usize),
}

/// A choice point on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChoiceId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for ChoiceId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownChoice(self)
    }
    /// Its step is on the board.
    fn admit(board: &Board, record: &ChoicePoint) -> Result<(), BoardError> {
        board
            .get(record.step)
            .ok_or(BoardError::UnknownNode(record.step))?;
        Ok(())
    }
    /// A choice point is a `choice-for` its step.
    fn edges(_: &crate::board::Board, record: &ChoicePoint) -> Vec<(EdgeKind, Key)> {
        vec![(EdgeKind::ChoiceFor, record.step.key())]
    }
    /// Settled by one of its own alternatives, never another.
    fn fact(board: &Board, id: Self, fact: ChoiceFact) -> Result<Fact, BoardError> {
        let ChoiceFact::Settled(n) = fact;
        let count = board.get(id).map_or(0, |c| c.alternatives.len());
        if n >= count {
            return Err(BoardError::NoSuchAlternative {
                choice: id,
                alternative: n,
            });
        }
        Ok(Fact::Settled(n))
    }
}

impl board_core::api::Handle<crate::table::Cad> for ChoiceId {
    type Record = ChoicePoint;
    type Fact = ChoiceFact;
    type Resolved = std::convert::Infallible;
    crate::table::handle_common!(ChoiceId, Choice, ChoicePoint);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for ChoicePoint {
    type Id = ChoiceId;
}

/// Apply a settled fact to the record.
pub(crate) fn settle(c: &mut ChoicePoint, n: usize) {
    c.settled = Some(n);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::FeatureKind;
    use crate::table::HistoryNode;

    fn board_with_a_step() -> (Board, NodeId) {
        let mut b = Board::new();
        let step = b
            .add(HistoryNode::Feature {
                name: "corners".to_owned(),
                kind: FeatureKind::Fillet,
            })
            .unwrap();
        (b, step)
    }

    fn circle(x: f64) -> crate::footprint::Footprint {
        crate::footprint::Footprint::new(
            2,
            (f64::NEG_INFINITY, f64::INFINITY),
            vec![crate::footprint::Region::Circle {
                centre: (x, 10.0),
                d: 4.0,
            }],
        )
        .unwrap()
    }

    /// Dependence is edges (cad-asm-005 ruling 2; cad-asm-006 OQ5): a cut
    /// `crosses` every earlier cut until its footprint narrows it to those it
    /// meets; a pattern `depends-on` what it repeats; so what depends on a
    /// step is the core's query over the table, whatever order the facts came.
    #[test]
    fn crossings_and_a_patterns_source_are_edges_and_dependents_follow_them() {
        use crate::board::NodeFact;
        use crate::operand::Pattern;
        use board_core::api::Order;
        let mut b = Board::new();
        let pad = b.add_feature("pad", FeatureKind::Pad);
        let a = b.add_feature("a", FeatureKind::Pocket);
        let c = b.add_feature("c", FeatureKind::Pocket);
        // no footprint on `c` yet: it may cross `a`
        assert_eq!(b.dependents(a), [c]);
        b.record_fact(a, NodeFact::Footprint(circle(10.0))).unwrap();
        b.record_fact(c, NodeFact::Footprint(circle(30.0))).unwrap();
        // apart: neither rests on the other
        assert_eq!(b.dependents(a), []);
        let d = b.add_feature("d", FeatureKind::Pocket);
        b.record_fact(d, NodeFact::Footprint(circle(11.0))).unwrap();
        assert_eq!(b.dependents(a), [d]);
        let p = b.add_feature("p", FeatureKind::Pattern);
        b.record_fact(p, NodeFact::Pattern(Pattern::new(c, 3, true)))
            .unwrap();
        b.record_fact(p, NodeFact::Footprint(circle(60.0))).unwrap();
        assert_eq!(b.dependents(c), [p]);
        assert_eq!(b.live_through(c), p);
        assert_eq!(b.dependents(pad), []);
        // the edges are on the table, kind by kind
        assert_eq!(b.table.edges(EdgeKind::Crosses).count(), 1);
        assert_eq!(b.table.edges(EdgeKind::DependsOn).count(), 1);
    }

    /// A choice point holds the author's two or three alternatives and the
    /// step it belongs to, and is settled by one of them.
    #[test]
    fn a_choice_point_is_settled_by_one_of_its_alternatives() {
        let (mut b, step) = board_with_a_step();
        assert!(ChoicePoint::new("c", step, "length", vec![5.0]).is_none());
        assert!(ChoicePoint::new("c", step, "length", vec![5.0, 4.0, 3.0, 2.0]).is_none());
        let c = b
            .add(ChoicePoint::new("corners", step, "length", vec![5.0, 3.0]).unwrap())
            .unwrap();
        assert_eq!(b.get(c).unwrap().settled(), None);
        assert!(matches!(
            b.record_fact(c, ChoiceFact::Settled(2)),
            Err(BoardError::NoSuchAlternative { alternative: 2, .. })
        ));
        b.record_fact(c, ChoiceFact::Settled(1)).unwrap();
        assert_eq!(b.get(c).unwrap().settled(), Some(1));
        assert_eq!(b.get(c).unwrap().step(), step);
    }
}
