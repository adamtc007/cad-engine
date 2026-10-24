//! The oracle (the second of the three traits): the realised tier's fact
//! source. It answers the board's undecidable class (Law 14) with facts,
//! never a guess: realising the steps up to a cursor, and resolving a node at
//! a version. A geometry kernel for CAD, deterministic rules for CA,
//! registries and documents for UBO.

use crate::order::{Cursor, Order};
use crate::schema::Schema;
use crate::table::Key;

/// What an oracle can say of a realised result's validity (Law 14: read-back
/// is paranoid where it can be, and says what it cannot).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Validity {
    /// A full check of a result on demand, at a cost (OCCT's
    /// `BRepCheck_Analyzer`, behind FreeCAD's `isValid`): asked of the tip
    /// every round, of a step once per content hash.
    Analyzer,
    /// A health flag the oracle keeps per step as it realises it, at no
    /// extra cost (a kernel that reports each feature's state).
    FeatureHealth,
    /// Only whether realising failed: a result is taken as valid unless its
    /// regeneration reported an error.
    RegenerationOnly,
}

/// What an oracle realised: each fact on its node, every one of the
/// `Oracle` tier.
pub type Realised<S> = Vec<(Key<<S as Schema>::Kind>, <S as Schema>::Fact)>;

/// A domain's oracle for board `B`.
pub trait Oracle<S: Schema, B: Order<S>> {
    /// What the domain hands it beside the board to realise (cad-core-001
    /// ruling 1): for CAD the lowered program, for CA the event and its
    /// terms, for UBO the documents; `()` where the board is enough.
    type Input: ?Sized;
    type Error;

    /// What it can say of validity.
    fn validity(&self) -> Validity;

    /// The realised facts of the steps up to the cursor, each on its node,
    /// from `input` beside the board.
    fn realise(
        &mut self,
        board: &B,
        input: &Self::Input,
        upto: Cursor,
    ) -> Result<Realised<S>, Self::Error>;

    /// What a node resolves to in the realised tier at a version (the
    /// shape at that cursor); `None` for a node that does not resolve.
    fn resolve(&self, board: &B, key: Key<S::Kind>, version: Cursor) -> Option<S::Resolved>;
}

#[cfg(test)]
mod tests {
    use crate::api::{Cursor, Fact, Key, Ops, Oracle, Resolution, Tier, Validity};
    use crate::toy::{Note, Rules, StepId, ToyBoard, ToyRef, ToyResolved, ToyStep};

    /// An oracle realises the steps up to a cursor as facts of its tier and
    /// resolves a node at a version.
    #[test]
    fn an_oracle_realises_to_a_cursor_and_resolves_at_a_version() {
        let mut b = ToyBoard::default();
        let a = b.add(ToyStep("a".to_owned())).unwrap();
        b.add(ToyStep("b".to_owned())).unwrap();
        let r = b.add(ToyRef(a, Cursor::new(1))).unwrap();
        let mut o = Rules;
        assert_eq!(o.validity(), Validity::RegenerationOnly);
        let facts = o.realise(&b, &(), Cursor::new(1)).unwrap();
        assert_eq!(facts, [(Key::Ordered(0), Note::Built)]);
        assert!(facts.iter().all(|(_, f)| f.tier() == Tier::Oracle));
        assert_eq!(
            o.resolve(&b, crate::api::Handle::key(r), Cursor::new(2)),
            Some(ToyResolved(Resolution::Resolved(2)))
        );
        assert_eq!(o.resolve(&b, Key::Ordered(0), Cursor::new(2)), None);
        let _ = StepId(0);
    }
}
