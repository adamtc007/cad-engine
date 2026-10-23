//! Legal moves (V&S: The board, "which verbs are legal there and why"): a
//! word's precondition is held by the domain beside its schema, and the
//! verdict is one thing for the checker and the move generator alike.

use crate::order::{Cursor, Order};
use crate::schema::Schema;

/// A word's contract evaluated at a cursor: legal, with the steps whose
/// state the verdict depends on, or illegal and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict<Why, Step> {
    Legal { depends_on: Vec<Step> },
    Illegal(Why),
}

/// A domain's words and their preconditions over the board.
pub trait Moves<S: Schema>: Order<S> {
    type Word: Copy + 'static;
    type Why;

    /// Every word the board rules on.
    const WORDS: &'static [Self::Word];

    fn verdict(&self, word: Self::Word, at: Cursor) -> Verdict<Self::Why, Self::Step>;

    /// Every word with its verdict at the cursor.
    #[allow(clippy::type_complexity)] // a word and its verdict, spelled out
    fn moves(&self, at: Cursor) -> Vec<(Self::Word, Verdict<Self::Why, Self::Step>)> {
        Self::WORDS
            .iter()
            .map(|w| (*w, self.verdict(*w, at)))
            .collect()
    }

    /// The words legal at the cursor, each with what it depends on.
    fn legal_moves(&self, at: Cursor) -> Vec<(Self::Word, Vec<Self::Step>)> {
        self.moves(at)
            .into_iter()
            .filter_map(|(w, v)| match v {
                Verdict::Legal { depends_on } => Some((w, depends_on)),
                Verdict::Illegal(_) => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::api::{Cursor, Moves, Ops, Verdict};
    use crate::toy::{Note, ToyBoard, ToyStep, ToyWhy, ToyWord};

    /// A word is legal where its precondition holds, with what it rests on.
    #[test]
    fn legal_moves_are_the_words_whose_verdict_is_legal() {
        let mut b = ToyBoard::default();
        assert_eq!(
            b.legal_moves(Cursor::new(0)),
            [(ToyWord::Begin, Vec::new())]
        );
        let s = b.add(ToyStep("a".to_owned())).unwrap();
        b.record_fact(s, Note::Built).unwrap();
        assert_eq!(
            b.verdict(ToyWord::Extend, Cursor::new(1)),
            Verdict::Legal {
                depends_on: vec![s]
            }
        );
        assert_eq!(
            b.verdict(ToyWord::Extend, Cursor::new(0)),
            Verdict::Illegal(ToyWhy::NothingBuilt)
        );
        assert_eq!(b.legal_moves(Cursor::new(1)).len(), 2);
    }
}
