//! The T0 test plate as a board: 40 x 20 x 10 mm with a Ø10 through-hole.
//!
//! History: Outline (sketch) → Pad → Bore (sketch) → Hole (a through pocket).
//! Realised facts are the ones the T0 rehearsal reported on 2026-10-19.

use crate::board::{Board, BoardError, Facts, FeatureState};
use crate::kinds::{ConstraintKind::*, EdgeKind, FeatureKind, SketchGeometryKind};
use crate::ledger::{Euler, SketchDof};

/// Euler counts of the padded box.
pub const PAD_EULER: Euler = Euler {
    vertices: 8,
    edges: 12,
    faces: 6,
    loops: 6,
    shells: 1,
    genus: 0,
};

/// Euler counts after the Hole, seam edge included.
pub const HOLE_EULER: Euler = Euler {
    vertices: 10,
    edges: 15,
    faces: 7,
    loops: 9,
    shells: 1,
    genus: 1,
};

/// The plate as declared, before anything is solved or built.
pub fn plate_declared() -> Result<Board, BoardError> {
    let rectangle = SketchDof::default()
        .geometry(SketchGeometryKind::Line, 4)?
        .constraint(Coincident, 4)
        .constraint(Horizontal, 2)
        .constraint(Vertical, 2)
        .constraint(Lock, 1)
        .constraint(DistanceX, 1)
        .constraint(DistanceY, 1);
    let circle = SketchDof::default()
        .geometry(SketchGeometryKind::Circle, 1)?
        .constraint(Radius, 1)
        .constraint(DistanceX, 1)
        .constraint(DistanceY, 1);
    let mut b = Board::new();
    let outline = b.add_sketch("Outline", rectangle);
    let pad = b.add_feature("Pad", FeatureKind::Pad);
    let bore = b.add_sketch("Bore", circle);
    let hole = b.add_feature("Hole", FeatureKind::Pocket);
    b.link(EdgeKind::ProfileOf, outline, pad)?;
    b.link(EdgeKind::BaseOf, pad, hole)?;
    b.link(EdgeKind::ProfileOf, bore, hole)?;
    Ok(b)
}

/// The plate with the facts its T0 rehearsal returned.
pub fn plate() -> Result<Board, BoardError> {
    let mut b = plate_declared()?;
    for (name, dof) in [("Outline", 0), ("Bore", 0)] {
        let id = b.node_named(name)?;
        b.record_solve(id, dof)?;
    }
    for (name, euler) in [("Pad", PAD_EULER), ("Hole", HOLE_EULER)] {
        let id = b.node_named(name)?;
        b.record_build(id, FeatureState::Built(Facts { solids: 1, euler }))?;
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Cursor, NodeId, SketchState, Verdict, Why, Word};
    use crate::ledger::Ledger;

    type R = Result<(), BoardError>;

    fn at(b: &Board, name: &str) -> Cursor {
        b.cursor_after(name).expect(name)
    }

    fn id(b: &Board, name: &str) -> NodeId {
        b.find(name).expect(name)
    }

    fn words(b: &Board, c: Cursor) -> Vec<Word> {
        b.legal_moves(c).into_iter().map(|(w, _)| w).collect()
    }

    #[test]
    fn plate_has_four_nodes_in_order() -> R {
        let b = plate()?;
        assert_eq!(b.names(), vec!["Outline", "Pad", "Bore", "Hole"]);
        Ok(())
    }

    /// Sketch states move with the cursor: fully constrained, then consumed.
    #[test]
    fn outline_is_consumed_by_the_pad() -> R {
        let b = plate()?;
        let o = id(&b, "Outline");
        assert_eq!(b.sketch_state(o, b.start()), None);
        assert_eq!(
            b.sketch_state(o, at(&b, "Outline")),
            Some(SketchState::FullyConstrained)
        );
        assert_eq!(
            b.sketch_state(o, at(&b, "Pad")),
            Some(SketchState::Consumed)
        );
        Ok(())
    }

    #[test]
    fn legal_moves_along_the_plate() -> R {
        let b = plate()?;
        use Word::*;
        assert_eq!(words(&b, b.start()), vec![Sketch]);
        assert_eq!(words(&b, at(&b, "Outline")), vec![Sketch, Pad]);
        assert_eq!(words(&b, at(&b, "Pad")), vec![Sketch]);
        assert_eq!(words(&b, at(&b, "Bore")), vec![Sketch, Pad, Pocket]);
        assert_eq!(words(&b, at(&b, "Hole")), vec![Sketch]);
        Ok(())
    }

    /// Pocket is legal only once the Pad has produced a solid, and says what it depends on.
    #[test]
    fn pocket_needs_the_pads_solid() -> R {
        let b = plate()?;
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "Outline")),
            Verdict::Illegal(Why::NoSolid)
        );
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "Pad")),
            Verdict::Illegal(Why::NoFreeProfile)
        );
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "Bore")),
            Verdict::Legal {
                depends_on: vec![id(&b, "Pad"), id(&b, "Bore")]
            }
        );
        Ok(())
    }

    /// Red: the same history with the Pad not yet built, or failed, has no solid to pocket.
    #[test]
    fn pocket_is_illegal_without_a_built_pad() -> R {
        let mut b = plate()?;
        let pad = id(&b, "Pad");
        b.record_build(pad, FeatureState::Declared)?;
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "Bore")),
            Verdict::Illegal(Why::NoSolid)
        );
        b.record_build(pad, FeatureState::Failed("profile not closed".into()))?;
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "Bore")),
            Verdict::Illegal(Why::NoSolid)
        );
        Ok(())
    }

    /// Red: a pad yielding two solids is not the single solid a pocket needs.
    #[test]
    fn pocket_is_illegal_on_two_solids() -> R {
        let mut b = plate()?;
        let pad = id(&b, "Pad");
        let two = Euler {
            vertices: 16,
            edges: 24,
            faces: 12,
            loops: 12,
            shells: 2,
            genus: 0,
        };
        b.record_build(
            pad,
            FeatureState::Built(Facts {
                solids: 2,
                euler: two,
            }),
        )?;
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "Bore")),
            Verdict::Illegal(Why::NoSolid)
        );
        Ok(())
    }

    /// Fillet is never legal on the plate: no edge reference exists.
    #[test]
    fn fillet_is_never_legal_on_the_plate() -> R {
        let b = plate()?;
        for c in b.cursors() {
            match b.verdict(Word::Fillet, c) {
                Verdict::Illegal(Why::NoSolid | Why::NoEdgeReference) => {}
                v @ (Verdict::Legal { .. } | Verdict::Illegal(Why::NoFreeProfile)) => {
                    panic!("{c:?}: {v:?}")
                }
            }
            if b.solid(c).is_some() {
                assert_eq!(
                    b.verdict(Word::Fillet, c),
                    Verdict::Illegal(Why::NoEdgeReference)
                );
            }
        }
        Ok(())
    }

    /// Control for the fillet test: the precondition is the reference, not the word.
    /// An ambiguous edge reference still does not admit it; a resolved one does.
    #[test]
    fn fillet_follows_the_edge_reference() -> R {
        use crate::board::ElementId;
        use crate::kinds::TopologyKind::Edge;
        use crate::reference::Resolution;
        let e = |index| ElementId { kind: Edge, index };
        let mut b = plate()?;
        let pad = id(&b, "Pad");
        b.reference(pad, Edge, Resolution::from_matches(vec![e(1), e(5)]))?;
        assert_eq!(
            b.verdict(Word::Fillet, at(&b, "Pad")),
            Verdict::Illegal(Why::NoEdgeReference)
        );
        b.reference(pad, Edge, Resolution::from_matches(vec![e(1)]))?;
        assert_eq!(
            b.verdict(Word::Fillet, at(&b, "Pad")),
            Verdict::Legal {
                depends_on: vec![pad, pad]
            }
        );
        assert_eq!(
            b.verdict(Word::Fillet, at(&b, "Outline")),
            Verdict::Illegal(Why::NoSolid)
        );
        Ok(())
    }

    /// After the Hole the Euler ledger balances as recorded.
    #[test]
    fn hole_balances_as_recorded() -> R {
        let b = plate()?;
        let (tip, facts) = b.solid(at(&b, "Hole")).expect("solid after Hole");
        assert_eq!(tip, id(&b, "Hole"));
        assert_eq!(facts.euler, HOLE_EULER);
        assert_eq!(facts.euler.check(), Ledger::Balanced);
        let (_, pad) = b.solid(at(&b, "Bore")).expect("solid after Bore");
        assert_eq!(pad.euler, PAD_EULER);
        Ok(())
    }

    /// Red (Law 9): Hole facts missing the seam edge break Euler–Poincaré; the board refuses them.
    #[test]
    fn hole_without_seam_is_refused() -> R {
        let mut b = plate_declared()?;
        let hole = id(&b, "Hole");
        let no_seam = Euler {
            edges: 14,
            ..HOLE_EULER
        };
        assert_eq!(
            b.record_build(
                hole,
                FeatureState::Built(Facts {
                    solids: 1,
                    euler: no_seam
                })
            ),
            Err(BoardError::EulerLedger {
                node: hole,
                ledger: Ledger::Unbalanced(1)
            })
        );
        assert_eq!(
            b.feature_state(hole, at(&b, "Hole")),
            Some(&FeatureState::Declared)
        );
        Ok(())
    }

    /// Suppressing the Hole passes its base through: the tip is the Pad again.
    #[test]
    fn suppressed_hole_passes_the_box_through() -> R {
        let mut b = plate()?;
        b.record_build(id(&b, "Hole"), FeatureState::Suppressed)?;
        let (tip, facts) = b.solid(at(&b, "Hole")).expect("solid");
        assert_eq!(tip, id(&b, "Pad"));
        assert_eq!(facts.euler, PAD_EULER);
        Ok(())
    }

    /// Red: before the solver reports, the Outline is only Declared and Pad is not legal.
    #[test]
    fn unsolved_outline_does_not_admit_pad() -> R {
        let b = plate_declared()?;
        assert_eq!(
            b.sketch_state(id(&b, "Outline"), at(&b, "Outline")),
            Some(SketchState::Declared)
        );
        assert_eq!(
            b.verdict(Word::Pad, at(&b, "Outline")),
            Verdict::Illegal(Why::NoFreeProfile)
        );
        Ok(())
    }

    /// Red: a solver reporting one DoF leaves the Outline Solved, not fully constrained.
    #[test]
    fn under_constrained_outline_does_not_admit_pad() -> R {
        let mut b = plate_declared()?;
        let o = id(&b, "Outline");
        b.record_solve(o, 1)?;
        assert_eq!(
            b.sketch_state(o, at(&b, "Outline")),
            Some(SketchState::Solved { dof: 1 })
        );
        assert_eq!(
            b.verdict(Word::Pad, at(&b, "Outline")),
            Verdict::Illegal(Why::NoFreeProfile)
        );
        Ok(())
    }

    #[test]
    fn every_stub_word_has_a_gloss() {
        for w in Word::ALL {
            assert!(!w.gloss().is_empty());
        }
    }
}
