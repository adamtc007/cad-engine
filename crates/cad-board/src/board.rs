//! The board: typed nodes carrying state, typed edges carrying meaning, an
//! ordered feature history and a cursor into it (V&S: The board; DAG
//! requirements, rows 1 and 3).
//!
//! State is positional: a node exists at a cursor only if it comes before it
//! in the history, and a sketch is Consumed only once a feature visible at the
//! cursor takes it as a profile. Realised facts are recorded from the oracle
//! and checked against the ledgers before the board accepts them (Law 9).

use crate::kinds::{EdgeKind, FeatureKind, SketchGeometryKind, TopologyKind};
use crate::ledger::{Euler, Ledger, SketchDof, Unsupported};
use crate::reference::Resolution;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(usize);

/// A sketch's state at a cursor (V&S: Declared → Solved(dof n) → FullyConstrained → Consumed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchState {
    Declared,
    Solved { dof: i64 },
    FullyConstrained,
    Consumed,
}

/// Realised facts the kernel returned for a built feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub solids: u32,
    pub euler: Euler,
}

/// A feature's state (V&S: Declared → Built(facts) or Failed(reason); Suppressed passes its base through).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeatureState {
    Declared,
    Built(Facts),
    Failed(String),
    Suppressed,
}

/// A realised topology element, as the oracle names it at one version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElementId {
    pub kind: TopologyKind,
    pub index: u32,
}

#[derive(Clone, Debug, PartialEq)]
enum Payload {
    Sketch {
        dof: SketchDof,
        solver_dof: Option<i64>,
    },
    Feature {
        kind: FeatureKind,
        state: FeatureState,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct Node {
    name: &'static str,
    payload: Payload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Edge {
    kind: EdgeKind,
    from: NodeId,
    to: NodeId,
}

/// A semantic reference to realised topology ("an edge of the Pad"), with its
/// current resolution.
#[derive(Clone, Debug, PartialEq)]
struct TopologyReference {
    producer: NodeId,
    kind: TopologyKind,
    resolution: Resolution<ElementId>,
}

/// A position in the history: after the first `n` nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cursor(usize);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardError {
    UnknownNode(NodeId),
    NoSuchName(String),
    /// A sketch used geometry the DoF table has no count for (Law 8).
    Unsupported(SketchGeometryKind),
    NotASketch(NodeId),
    NotAFeature(NodeId),
    /// The solver reports a fully constrained sketch the DoF ledger does not balance (Law 9).
    SketchLedger {
        node: NodeId,
        ledger: Ledger,
    },
    /// The kernel's counts for a built feature break Euler–Poincaré (Law 9).
    EulerLedger {
        node: NodeId,
        ledger: Ledger,
    },
}

impl From<Unsupported> for BoardError {
    fn from(u: Unsupported) -> Self {
        BoardError::Unsupported(u.0)
    }
}

/// The four-word stub lexicon of T1.1. Signatures and examples arrive with
/// the reader (T1.2); the gloss is here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Sketch,
    Pad,
    Pocket,
    Fillet,
}

impl Word {
    pub const ALL: [Word; 4] = [Word::Sketch, Word::Pad, Word::Pocket, Word::Fillet];

    pub fn gloss(self) -> &'static str {
        match self {
            Word::Sketch => "draw a profile on a frame",
            Word::Pad => "raise a solid from a profile",
            Word::Pocket => "cut a profile into the solid",
            Word::Fillet => "round the referenced edges of the solid",
        }
    }
}

/// Why a word's precondition fails at a cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// No fully constrained sketch is waiting to be used.
    NoFreeProfile,
    /// The body has no single built solid at the cursor.
    NoSolid,
    /// No edge reference resolves at the cursor.
    NoEdgeReference,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Legal, with the nodes whose state the verdict depends on.
    Legal {
        depends_on: Vec<NodeId>,
    },
    Illegal(Why),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    history: Vec<Node>,
    edges: Vec<Edge>,
    references: Vec<TopologyReference>,
}

impl Board {
    pub fn new() -> Self {
        Board::default()
    }

    fn push(&mut self, name: &'static str, payload: Payload) -> NodeId {
        self.history.push(Node { name, payload });
        NodeId(self.history.len() - 1)
    }

    /// Append a sketch whose geometry and constraints add up to `dof`.
    pub fn add_sketch(&mut self, name: &'static str, dof: SketchDof) -> NodeId {
        self.push(
            name,
            Payload::Sketch {
                dof,
                solver_dof: None,
            },
        )
    }

    pub fn add_feature(&mut self, name: &'static str, kind: FeatureKind) -> NodeId {
        self.push(
            name,
            Payload::Feature {
                kind,
                state: FeatureState::Declared,
            },
        )
    }

    pub fn link(&mut self, kind: EdgeKind, from: NodeId, to: NodeId) -> Result<(), BoardError> {
        self.node(from)?;
        self.node(to)?;
        self.edges.push(Edge { kind, from, to });
        Ok(())
    }

    /// Declare a reference to realised topology produced by `producer`.
    pub fn reference(
        &mut self,
        producer: NodeId,
        kind: TopologyKind,
        resolution: Resolution<ElementId>,
    ) -> Result<(), BoardError> {
        self.feature_kind(producer)?;
        self.references.push(TopologyReference {
            producer,
            kind,
            resolution,
        });
        Ok(())
    }

    /// Record the solver's DoF for a sketch. Zero from the solver with an
    /// unbalanced ledger is a contradiction and is refused.
    pub fn record_solve(&mut self, id: NodeId, solver_dof: i64) -> Result<(), BoardError> {
        let node = self
            .history
            .get_mut(id.0)
            .ok_or(BoardError::UnknownNode(id))?;
        match &mut node.payload {
            Payload::Sketch { dof, solver_dof: s } => {
                let ledger = dof.check();
                if solver_dof == 0 && ledger != Ledger::Balanced {
                    return Err(BoardError::SketchLedger { node: id, ledger });
                }
                *s = Some(solver_dof);
                Ok(())
            }
            Payload::Feature { .. } => Err(BoardError::NotASketch(id)),
        }
    }

    /// Record the kernel's verdict on a feature. Built facts must balance.
    pub fn record_build(&mut self, id: NodeId, state: FeatureState) -> Result<(), BoardError> {
        if let FeatureState::Built(facts) = &state {
            let ledger = facts.euler.check();
            if ledger != Ledger::Balanced {
                return Err(BoardError::EulerLedger { node: id, ledger });
            }
        }
        let node = self
            .history
            .get_mut(id.0)
            .ok_or(BoardError::UnknownNode(id))?;
        match &mut node.payload {
            Payload::Feature { state: s, .. } => {
                *s = state;
                Ok(())
            }
            Payload::Sketch { .. } => Err(BoardError::NotAFeature(id)),
        }
    }

    fn node(&self, id: NodeId) -> Result<&Node, BoardError> {
        self.history.get(id.0).ok_or(BoardError::UnknownNode(id))
    }

    fn feature_kind(&self, id: NodeId) -> Result<FeatureKind, BoardError> {
        match &self.node(id)?.payload {
            Payload::Feature { kind, .. } => Ok(*kind),
            Payload::Sketch { .. } => Err(BoardError::NotAFeature(id)),
        }
    }

    pub fn find(&self, name: &str) -> Option<NodeId> {
        self.history.iter().position(|n| n.name == name).map(NodeId)
    }

    pub fn node_named(&self, name: &str) -> Result<NodeId, BoardError> {
        self.find(name)
            .ok_or_else(|| BoardError::NoSuchName(name.to_owned()))
    }

    /// Node names in history order.
    pub fn names(&self) -> Vec<&'static str> {
        self.history.iter().map(|n| n.name).collect()
    }

    pub fn start(&self) -> Cursor {
        Cursor(0)
    }

    pub fn cursor_after(&self, name: &str) -> Option<Cursor> {
        self.find(name).map(|id| Cursor(id.0 + 1))
    }

    /// Every cursor from the start to the end of the history.
    pub fn cursors(&self) -> impl Iterator<Item = Cursor> {
        (0..=self.history.len()).map(Cursor)
    }

    fn visible(&self, id: NodeId, at: Cursor) -> bool {
        id.0 < at.0
    }

    /// A sketch's state at the cursor; `None` if it is not a sketch or not yet in the history.
    pub fn sketch_state(&self, id: NodeId, at: Cursor) -> Option<SketchState> {
        if !self.visible(id, at) {
            return None;
        }
        match &self.history.get(id.0)?.payload {
            Payload::Sketch { dof, solver_dof } => {
                let consumed = self.edges.iter().any(|e| {
                    e.kind == EdgeKind::ProfileOf && e.from == id && self.visible(e.to, at)
                });
                Some(match (consumed, solver_dof) {
                    (true, _) => SketchState::Consumed,
                    (false, None) => SketchState::Declared,
                    (false, Some(0)) if dof.check() == Ledger::Balanced => {
                        SketchState::FullyConstrained
                    }
                    (false, Some(n)) => SketchState::Solved { dof: *n },
                })
            }
            Payload::Feature { .. } => None,
        }
    }

    pub fn feature_state(&self, id: NodeId, at: Cursor) -> Option<&FeatureState> {
        if !self.visible(id, at) {
            return None;
        }
        match &self.history.get(id.0)?.payload {
            Payload::Feature { state, .. } => Some(state),
            Payload::Sketch { .. } => None,
        }
    }

    /// The tip at the cursor: the last feature that is not suppressed.
    pub fn tip(&self, at: Cursor) -> Option<NodeId> {
        (0..at.0.min(self.history.len()))
            .rev()
            .map(NodeId)
            .find(|id| match self.feature_state(*id, at) {
                Some(FeatureState::Suppressed) | None => false,
                Some(FeatureState::Declared | FeatureState::Built(_) | FeatureState::Failed(_)) => {
                    true
                }
            })
    }

    /// The single solid at the cursor, with the tip that produced it.
    pub fn solid(&self, at: Cursor) -> Option<(NodeId, Facts)> {
        let tip = self.tip(at)?;
        match self.feature_state(tip, at)? {
            FeatureState::Built(facts) if facts.solids == 1 => Some((tip, *facts)),
            FeatureState::Built(_)
            | FeatureState::Declared
            | FeatureState::Failed(_)
            | FeatureState::Suppressed => None,
        }
    }

    /// The latest fully constrained sketch not yet consumed at the cursor.
    fn free_profile(&self, at: Cursor) -> Option<NodeId> {
        (0..at.0.min(self.history.len()))
            .rev()
            .map(NodeId)
            .find(|id| self.sketch_state(*id, at) == Some(SketchState::FullyConstrained))
    }

    /// A resolved edge reference whose producer exists at the cursor.
    fn edge_reference(&self, at: Cursor) -> Option<NodeId> {
        self.references
            .iter()
            .find(|r| {
                r.kind == TopologyKind::Edge
                    && self.visible(r.producer, at)
                    && match r.resolution {
                        Resolution::Resolved(_) => true,
                        Resolution::Ambiguous(_) | Resolution::Lost(_) => false,
                    }
            })
            .map(|r| r.producer)
    }

    /// A word's contract evaluated at the cursor.
    pub fn verdict(&self, word: Word, at: Cursor) -> Verdict {
        let legal = |depends_on: Vec<NodeId>| Verdict::Legal { depends_on };
        match word {
            Word::Sketch => legal(vec![]),
            Word::Pad => match self.free_profile(at) {
                Some(p) => legal(vec![p]),
                None => Verdict::Illegal(Why::NoFreeProfile),
            },
            Word::Pocket => match (self.solid(at), self.free_profile(at)) {
                (None, _) => Verdict::Illegal(Why::NoSolid),
                (Some(_), None) => Verdict::Illegal(Why::NoFreeProfile),
                (Some((tip, _)), Some(p)) => legal(vec![tip, p]),
            },
            Word::Fillet => match (self.solid(at), self.edge_reference(at)) {
                (None, _) => Verdict::Illegal(Why::NoSolid),
                (Some(_), None) => Verdict::Illegal(Why::NoEdgeReference),
                (Some((tip, _)), Some(r)) => legal(vec![tip, r]),
            },
        }
    }

    /// Every word with its verdict at the cursor.
    pub fn moves(&self, at: Cursor) -> Vec<(Word, Verdict)> {
        Word::ALL
            .iter()
            .map(|w| (*w, self.verdict(*w, at)))
            .collect()
    }

    /// The lexicon filtered by preconditions at the cursor.
    pub fn legal_moves(&self, at: Cursor) -> Vec<(Word, Vec<NodeId>)> {
        self.moves(at)
            .into_iter()
            .filter_map(|(w, v)| match v {
                Verdict::Legal { depends_on } => Some((w, depends_on)),
                Verdict::Illegal(_) => None,
            })
            .collect()
    }
}
