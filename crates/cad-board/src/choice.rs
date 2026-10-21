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
use crate::table::{Fact, Handle, Key, Node, Stored, stored_common, unresolved};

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

impl Stored for ChoiceId {
    stored_common!(ChoiceId, Choice, ChoicePoint, BoardError::UnknownChoice);
    /// Its step is on the board.
    fn admit(board: &Board, record: &ChoicePoint) -> Result<(), BoardError> {
        board
            .get(record.step)
            .ok_or(BoardError::UnknownNode(record.step))?;
        Ok(())
    }
    /// A choice point is a `choice-for` its step.
    fn edges(record: &ChoicePoint) -> Vec<(EdgeKind, Key)> {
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
    unresolved!();
}

impl Handle for ChoiceId {
    type Record = ChoicePoint;
    type Fact = ChoiceFact;
    type Resolved = std::convert::Infallible;
}

impl Node for ChoicePoint {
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
