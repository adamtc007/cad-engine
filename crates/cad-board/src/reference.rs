//! The reference result type: the bridge from intent to realised topology
//! (V&S: The board; Law 10).
//!
//! Every resolution is Resolved, Ambiguous or Lost, or Pending: an open
//! question, not an error (Law 12), naming what is missing before it can be
//! asked. A bound reference re-resolved
//! after an edit either holds its target or reports how it moved; there is no
//! path that hands back a binding to a different target. Taking the new target
//! is a fresh [`Binding::bind`], made by whoever rules on it, never a fallback.

/// Why a reference no longer resolves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LostReason {
    /// No realised element matches the reference.
    NoMatch,
    /// The intent node that produced the target is gone or suppressed.
    ProducerGone,
    /// A match exists but is the wrong kind (a plane where a cylinder was meant).
    KindChanged,
    /// A reference this one is built from did not resolve to one set.
    InputNotResolved,
}

/// Two or more distinct candidates. Never fewer: one is Resolved, none is Lost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidates<T>(Vec<T>);

impl<T> Candidates<T> {
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }
}

/// What a hole in the design is waiting for (Law 12): the node that holds it,
/// what is missing, and the kind of value that would fill it (`length`,
/// `diameter`, `angle`, `part`, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    pub node: String,
    pub missing: String,
    pub kind: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution<T> {
    Resolved(T),
    Ambiguous(Candidates<T>),
    Lost(LostReason),
    /// Cannot be asked yet: what it resolves in waits on a value or a part
    /// not yet given.
    Pending(Query),
}

impl<T: PartialEq> Resolution<T> {
    /// Classify the matches a query found. Duplicates count once.
    pub(crate) fn from_matches(matches: Vec<T>) -> Self {
        let mut distinct: Vec<T> = Vec::with_capacity(matches.len());
        for m in matches {
            if !distinct.contains(&m) {
                distinct.push(m);
            }
        }
        match distinct.len() {
            0 => Resolution::Lost(LostReason::NoMatch),
            1 => match distinct.pop() {
                Some(t) => Resolution::Resolved(t),
                None => Resolution::Lost(LostReason::NoMatch),
            },
            _ => Resolution::Ambiguous(Candidates(distinct)),
        }
    }

    #[cfg(test)]
    pub(crate) fn lost(reason: LostReason) -> Self {
        Resolution::Lost(reason)
    }
}

/// A reference bound to one target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding<T> {
    target: T,
}

/// Re-resolving a binding after an edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rebind<T> {
    /// Still resolves to the same target.
    Held(Binding<T>),
    /// Resolves, but to a different target. Reported, not taken.
    Moved {
        was: T,
        now: T,
    },
    Ambiguous {
        was: T,
        candidates: Candidates<T>,
    },
    Lost {
        was: T,
        reason: LostReason,
    },
    /// Cannot be asked now: the design has a hole where it resolves.
    Pending {
        was: T,
        query: Query,
    },
}

impl<T: PartialEq> Binding<T> {
    /// Only a Resolved reference binds; anything else is handed back.
    pub fn bind(resolution: Resolution<T>) -> Result<Self, Resolution<T>> {
        match resolution {
            Resolution::Resolved(target) => Ok(Binding { target }),
            r @ (Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_)) => Err(r),
        }
    }

    #[cfg(test)]
    pub(crate) fn target(&self) -> &T {
        &self.target
    }

    pub fn rebind(self, resolution: Resolution<T>) -> Rebind<T> {
        let was = self.target;
        match resolution {
            Resolution::Resolved(now) if now == was => Rebind::Held(Binding { target: was }),
            Resolution::Resolved(now) => Rebind::Moved { was, now },
            Resolution::Ambiguous(candidates) => Rebind::Ambiguous { was, candidates },
            Resolution::Lost(reason) => Rebind::Lost { was, reason },
            Resolution::Pending(query) => Rebind::Pending { was, query },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_classify_into_three_results() {
        assert_eq!(
            Resolution::<u32>::from_matches(vec![]),
            Resolution::Lost(LostReason::NoMatch)
        );
        assert_eq!(Resolution::from_matches(vec![7]), Resolution::Resolved(7));
        match Resolution::from_matches(vec![3, 7]) {
            Resolution::Ambiguous(c) => assert_eq!(c.as_slice(), &[3, 7]),
            r @ (Resolution::Resolved(_) | Resolution::Lost(_) | Resolution::Pending(_)) => {
                panic!("{r:?}")
            }
        }
    }

    /// The same element found twice is one match, not an ambiguity.
    #[test]
    fn duplicate_matches_resolve() {
        assert_eq!(
            Resolution::from_matches(vec![7, 7]),
            Resolution::Resolved(7)
        );
    }

    /// Red: an ambiguous or lost reference does not bind.
    #[test]
    fn only_resolved_binds() {
        assert!(Binding::bind(Resolution::from_matches(vec![1, 2])).is_err());
        assert!(Binding::<u32>::bind(Resolution::lost(LostReason::ProducerGone)).is_err());
        assert_eq!(
            Binding::bind(Resolution::Resolved(1)).map(|b| *b.target()),
            Ok(1)
        );
    }

    #[test]
    fn same_target_holds() {
        let Ok(b) = Binding::bind(Resolution::Resolved("top face")) else {
            panic!("did not bind")
        };
        match b.rebind(Resolution::Resolved("top face")) {
            Rebind::Held(b) => assert_eq!(*b.target(), "top face"),
            r @ (Rebind::Moved { .. }
            | Rebind::Ambiguous { .. }
            | Rebind::Lost { .. }
            | Rebind::Pending { .. }) => {
                panic!("{r:?}")
            }
        }
    }

    /// Red (Law 10): after an edit the query finds a different face. The
    /// result reports the move and yields no binding to it.
    #[test]
    fn different_target_is_reported_not_taken() {
        let Ok(b) = Binding::bind(Resolution::Resolved("Face6")) else {
            panic!("did not bind")
        };
        assert_eq!(
            b.rebind(Resolution::Resolved("Face3")),
            Rebind::Moved {
                was: "Face6",
                now: "Face3"
            }
        );
    }

    /// Red: a binding that becomes ambiguous or lost says so, with what it was.
    #[test]
    fn ambiguous_and_lost_carry_the_old_target() {
        let Ok(b) = Binding::bind(Resolution::Resolved(1)) else {
            panic!("did not bind")
        };
        match b.clone().rebind(Resolution::from_matches(vec![1, 2])) {
            Rebind::Ambiguous { was, candidates } => {
                assert_eq!(was, 1);
                assert_eq!(candidates.as_slice(), &[1, 2]);
            }
            r @ (Rebind::Held(_)
            | Rebind::Moved { .. }
            | Rebind::Lost { .. }
            | Rebind::Pending { .. }) => panic!("{r:?}"),
        }
        assert_eq!(
            b.rebind(Resolution::lost(LostReason::KindChanged)),
            Rebind::Lost {
                was: 1,
                reason: LostReason::KindChanged
            }
        );
    }
}
