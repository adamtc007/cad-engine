//! A domain of two kinds, for the core's own tests only: steps in an order,
//! and references made of a step at a cursor. Nothing of CAD in it; if a core
//! query needed CAD to be tested, the boundary would be wrong.

use std::convert::Infallible;

use crate::api::{
    Cursor, Dependence, EdgeKind, Entry, Fact, Handle, Holds, Key, Kind, Moves, Nesting, Ops,
    Oracle, Order, Outlines, Query, Record, Resolution, Resolved, Schema, Standing, Stored, Table,
    Tier, Validity, Verdict,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Toy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ToyKind {
    Step,
    Ref,
}

impl Kind for ToyKind {
    fn ordered(self) -> bool {
        self == ToyKind::Step
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ToyStep(pub(crate) String);

/// A reference made of a step, at a cursor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ToyRef(pub(crate) StepId, pub(crate) Cursor);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ToyRecord {
    Step(ToyStep),
    Ref(ToyRef),
}

impl Record for ToyRecord {
    type Kind = ToyKind;
    fn kind(&self) -> ToyKind {
        match self {
            ToyRecord::Step(_) => ToyKind::Step,
            ToyRecord::Ref(_) => ToyKind::Ref,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Note {
    Built,
    Count(u32),
    Suppressed,
    Pending(Query),
    /// Written into the step's record, not kept.
    Rename(String),
}

impl Fact for Note {
    type Record = ToyRecord;
    fn replaces(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
    fn rank(&self) -> u8 {
        match self {
            Note::Built => 1,
            Note::Count(_) => 2,
            Note::Suppressed => 3,
            Note::Pending(_) => 4,
            Note::Rename(_) => 5,
        }
    }
    fn tier(&self) -> Tier {
        match self {
            Note::Built => Tier::Oracle,
            Note::Count(_) | Note::Suppressed | Note::Pending(_) | Note::Rename(_) => Tier::Source,
        }
    }
    fn apply(self, record: &mut ToyRecord) -> Option<Self> {
        match (record, self) {
            (ToyRecord::Step(s), Note::Rename(n)) => {
                s.0 = n;
                None
            }
            (_, fact) => Some(fact),
        }
    }
    fn query(&self) -> Option<&Query> {
        match self {
            Note::Pending(q) => Some(q),
            Note::Built | Note::Count(_) | Note::Suppressed | Note::Rename(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ToyResolved(pub(crate) Resolution<u32>);

impl Resolved for ToyResolved {
    fn standing(&self) -> Standing {
        self.0.standing()
    }
    fn query(&self) -> Option<&Query> {
        match &self.0 {
            Resolution::Pending(q) => Some(q),
            Resolution::Resolved(_) | Resolution::Ambiguous(_) | Resolution::Lost(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Link {
    /// A step feeds another: the other rests on it.
    Feeds,
    /// A step uses a reference: it rests on it.
    Uses,
    /// A reference is of a step: it rests on it.
    Of,
    /// The order's own link: not a dependence.
    Next,
}

impl EdgeKind for Link {
    const ALL: &'static [Link] = &[Link::Feeds, Link::Uses, Link::Of, Link::Next];
    fn carries_dependence(self) -> Option<Dependence> {
        match self {
            Link::Feeds => Some(Dependence::ToOnFrom),
            Link::Uses | Link::Of => Some(Dependence::FromOnTo),
            Link::Next => None,
        }
    }
    /// A step holds the references made of it.
    fn nests(self) -> Option<Nesting> {
        match self {
            Link::Of => Some(Nesting::ToHoldsFrom),
            Link::Feeds | Link::Uses | Link::Next => None,
        }
    }
}

impl Schema for Toy {
    type Kind = ToyKind;
    type Record = ToyRecord;
    type Fact = Note;
    type Resolved = ToyResolved;
    type EdgeKind = Link;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ToyBoard {
    table: Table<Toy>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ToyError {
    Unknown,
    Rebind,
    DoesNotResolve,
}

impl Holds<Toy> for ToyBoard {
    type Error = ToyError;
    fn table(&self) -> &Table<Toy> {
        &self.table
    }
    fn table_mut(&mut self) -> &mut Table<Toy> {
        &mut self.table
    }
    fn does_not_resolve() -> ToyError {
        ToyError::DoesNotResolve
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct StepId(pub(crate) usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RefId(pub(crate) usize);

impl Handle<Toy> for StepId {
    type Record = ToyStep;
    type Fact = Note;
    type Resolved = Infallible;
    fn key(self) -> Key<ToyKind> {
        Key::Ordered(self.0)
    }
    fn at(index: usize) -> Self {
        StepId(index)
    }
    fn keys(table: &Table<Toy>) -> Vec<Key<ToyKind>> {
        table.iter(ToyKind::Step).collect()
    }
    fn wrap(record: ToyStep) -> ToyRecord {
        ToyRecord::Step(record)
    }
    fn record(record: &ToyRecord) -> Option<&ToyStep> {
        match record {
            ToyRecord::Step(s) => Some(s),
            ToyRecord::Ref(_) => None,
        }
    }
    fn wrap_resolution(_: Resolution<Infallible>) -> Option<ToyResolved> {
        None
    }
    fn resolution(_: &ToyResolved) -> Option<&Resolution<Infallible>> {
        None
    }
}

impl Stored<Toy, ToyBoard> for StepId {
    fn unknown(self) -> ToyError {
        ToyError::Unknown
    }
    fn fact(_: &ToyBoard, _: Self, fact: Note) -> Result<Note, ToyError> {
        Ok(fact)
    }
}

impl crate::api::Node<Toy> for ToyStep {
    type Id = StepId;
}

impl Handle<Toy> for RefId {
    type Record = ToyRef;
    type Fact = Infallible;
    type Resolved = u32;
    fn key(self) -> Key<ToyKind> {
        Key::Node(ToyKind::Ref, self.0)
    }
    fn at(index: usize) -> Self {
        RefId(index)
    }
    fn keys(table: &Table<Toy>) -> Vec<Key<ToyKind>> {
        table.iter(ToyKind::Ref).collect()
    }
    fn wrap(record: ToyRef) -> ToyRecord {
        ToyRecord::Ref(record)
    }
    fn record(record: &ToyRecord) -> Option<&ToyRef> {
        match record {
            ToyRecord::Ref(r) => Some(r),
            ToyRecord::Step(_) => None,
        }
    }
    fn wrap_resolution(r: Resolution<u32>) -> Option<ToyResolved> {
        Some(ToyResolved(r))
    }
    fn resolution(r: &ToyResolved) -> Option<&Resolution<u32>> {
        Some(&r.0)
    }
}

impl Stored<Toy, ToyBoard> for RefId {
    fn unknown(self) -> ToyError {
        ToyError::Unknown
    }
    fn admit(board: &ToyBoard, record: &ToyRef) -> Result<(), ToyError> {
        board.get(record.0).map(|_| ()).ok_or(ToyError::Unknown)
    }
    fn edges(_: &ToyBoard, record: &ToyRef) -> Vec<(Link, Key<ToyKind>)> {
        vec![(Link::Of, record.0.key())]
    }
    fn fact(_: &ToyBoard, _: Self, fact: Infallible) -> Result<Note, ToyError> {
        match fact {}
    }
    fn resolve(board: &ToyBoard, id: Self, r: &Resolution<u32>) -> Result<Vec<Note>, ToyError> {
        match board.resolution(id) {
            Some(Resolution::Resolved(was)) if *r != Resolution::Resolved(*was) => {
                Err(ToyError::Rebind)
            }
            Some(_) | None => Ok(Vec::new()),
        }
    }
}

impl crate::api::Node<Toy> for ToyRef {
    type Id = RefId;
}

impl Order<Toy> for ToyBoard {
    type Step = StepId;
    type State = bool;
    fn state_at(&self, step: StepId, at: Cursor) -> Option<bool> {
        self.visible(step, at).then(|| {
            self.table
                .get(step.key())
                .is_some_and(|r| r.facts().contains(&Note::Built))
        })
    }
    fn stands(&self, step: StepId, _: Cursor) -> bool {
        !self
            .table
            .get(step.key())
            .is_some_and(|r| r.facts().contains(&Note::Suppressed))
    }
    fn base(&self, step: StepId) -> Option<StepId> {
        step.0.checked_sub(1).map(StepId)
    }
    fn made_at(&self, key: Key<ToyKind>) -> Option<Cursor> {
        match key {
            Key::Node(ToyKind::Ref, i) => self.get(RefId(i)).map(|r| r.1),
            Key::Node(ToyKind::Step, _) | Key::Ordered(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToyWord {
    Begin,
    Extend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToyWhy {
    NothingBuilt,
}

impl Moves<Toy> for ToyBoard {
    type Word = ToyWord;
    type Why = ToyWhy;
    const WORDS: &'static [ToyWord] = &[ToyWord::Begin, ToyWord::Extend];
    fn verdict(&self, word: ToyWord, at: Cursor) -> Verdict<ToyWhy, StepId> {
        match word {
            ToyWord::Begin => Verdict::Legal {
                depends_on: Vec::new(),
            },
            ToyWord::Extend => match self.tip(at) {
                Some(t) if self.state_at(t, at) == Some(true) => Verdict::Legal {
                    depends_on: vec![t],
                },
                Some(_) | None => Verdict::Illegal(ToyWhy::NothingBuilt),
            },
        }
    }
}

/// Deterministic rules: every step realises built; a reference resolves to
/// the version it is asked at.
pub(crate) struct Rules;

impl Oracle<Toy, ToyBoard> for Rules {
    type Input = ();
    type Error = Infallible;
    fn validity(&self) -> Validity {
        Validity::RegenerationOnly
    }
    fn realise(
        &mut self,
        board: &ToyBoard,
        _: &(),
        upto: Cursor,
    ) -> Result<Vec<(Key<ToyKind>, Note)>, Infallible> {
        Ok(board
            .steps()
            .into_iter()
            .filter(|s| board.visible(*s, upto))
            .map(|s| (s.key(), Note::Built))
            .collect())
    }
    fn resolve(&self, _: &ToyBoard, key: Key<ToyKind>, version: Cursor) -> Option<ToyResolved> {
        match key {
            Key::Node(ToyKind::Ref, _) => Some(ToyResolved(Resolution::Resolved(
                u32::try_from(version.index()).unwrap_or(u32::MAX),
            ))),
            Key::Node(ToyKind::Step, _) | Key::Ordered(_) => None,
        }
    }
}

/// A step is named by its own name and holds its references; a reference
/// is named by its place, and holds one element.
impl Outlines<Toy> for ToyBoard {
    fn member(&self, key: Key<ToyKind>) -> Option<Entry> {
        match key {
            Key::Ordered(i) => self.get(StepId(i)).map(|s| {
                Entry::new(s.0.clone(), "step")
                    .opening()
                    .of(format!("step/{i}"))
            }),
            Key::Node(ToyKind::Ref, i) => Some(
                Entry::new(format!("r{i}"), "ref")
                    .opening()
                    .of(format!("ref/{i}")),
            ),
            Key::Node(ToyKind::Step, _) => None,
        }
    }
    fn atoms(&self, key: Key<ToyKind>) -> Vec<Entry> {
        match key {
            Key::Node(ToyKind::Ref, _) => vec![Entry::new("1", "element")],
            Key::Node(ToyKind::Step, _) | Key::Ordered(_) => Vec::new(),
        }
    }
}
