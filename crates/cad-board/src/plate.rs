//! The T0 test plate as a board: 40 x 20 x 10 mm with a Ø10 through-hole.
//!
//! History: Outline (sketch) → Pad → Bore (sketch) → Hole (a through pocket).
//! Realised facts are the ones the T0 rehearsal reported on 2026-10-19.

use crate::board::{Board, BoardError, Facts, FeatureState};
use crate::delta::ProfileShape;
use crate::element::{ElementGeom, ElementKind, SketchElement};
use crate::footprint::{Footprint, Region};
use crate::frame::Frame;
use crate::kinds::{ConstraintKind::*, EdgeKind, FeatureKind, SketchGeometryKind};
use crate::ledger::{Euler, SketchDof};
use board_core::api::Ops;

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

/// Where the plate's hole takes material away: Ø10 at (12, 10), through.
pub fn hole_footprint() -> Footprint {
    Footprint {
        axis: 2,
        span: (f64::NEG_INFINITY, f64::INFINITY),
        outlines: vec![Region::Circle {
            centre: (12.0, 10.0),
            d: 10.0,
        }],
    }
}

/// The prism the plate's pad stands in: 40 × 20 from the origin, 0 to 10
/// along z (T5.0: what a face sketch's frame is stated from).
pub fn pad_footprint() -> Footprint {
    Footprint {
        axis: 2,
        span: (0.0, 10.0),
        outlines: vec![Region::Rect {
            corner: (0.0, 0.0),
            w: 40.0,
            h: 20.0,
        }],
    }
}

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
    let outline = b.add_sketch("outline", rectangle);
    let pad = b.add_feature("pad", FeatureKind::Pad);
    let bore = b.add_sketch("bore", circle);
    let hole = b.add_feature("hole", FeatureKind::Pocket);
    b.add_profile(outline, ProfileShape::Polygon { sides: 4 })?;
    b.add_profile(bore, ProfileShape::Circle)?;
    for e in outline_elements() {
        b.add_element(outline, e)?;
    }
    b.add_element(bore, bore_element())?;
    b.link(EdgeKind::ProfileOf, outline, pad)?;
    b.link(EdgeKind::BaseOf, pad, hole)?;
    b.link(EdgeKind::ProfileOf, bore, hole)?;
    // the outline on the XY plane, the bore on the top of the pad
    b.set_frame(outline, Frame::xy(0.0))?;
    b.set_frame(bore, Frame::xy(10.0))?;
    b.set_footprint(pad, pad_footprint())?;
    b.set_footprint(hole, hole_footprint())?;
    Ok(b)
}

/// The outline's four sides, as the checker draws a 40 x 20 rectangle at the
/// origin: each a line of the one profile, named by its place.
pub fn outline_elements() -> Vec<SketchElement> {
    let c = [[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]];
    c.iter()
        .zip(c.iter().cycle().skip(1))
        .zip(1..)
        .map(|((a, b), place)| {
            SketchElement::new(
                ElementKind::Line,
                place,
                1,
                Some(ElementGeom::Line { a: *a, b: *b }),
            )
        })
        .collect()
}

/// The bore's one circle, Ø10 about (12, 10).
pub fn bore_element() -> SketchElement {
    SketchElement::new(
        ElementKind::Circle,
        1,
        1,
        Some(ElementGeom::Circle {
            c: [12.0, 10.0],
            r: 5.0,
        }),
    )
}

/// The plate with the facts its T0 rehearsal returned.
pub fn plate() -> Result<Board, BoardError> {
    let mut b = plate_declared()?;
    for (name, dof) in [("outline", 0), ("bore", 0)] {
        let id = b.node_named(name)?;
        b.record_solve(id, dof)?;
    }
    for (name, euler) in [("pad", PAD_EULER), ("hole", HOLE_EULER)] {
        let id = b.node_named(name)?;
        b.record_build(id, FeatureState::Built(Facts { solids: 1, euler }))?;
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Checked, Cursor, NodeId, SketchState};
    use crate::delta::Gap;
    use crate::ledger::Ledger;
    use crate::word::{Verdict, Why, Word};
    use board_core::api::{Moves, Ops, Order};

    type R = Result<(), BoardError>;

    fn facts(euler: Euler) -> Facts {
        Facts {
            solids: euler.shells,
            euler,
        }
    }

    /// The Outline's DoF; without the last length when `full` is false.
    fn rectangle(full: bool) -> Result<SketchDof, BoardError> {
        let d = SketchDof::default()
            .geometry(SketchGeometryKind::Line, 4)?
            .constraint(Coincident, 4)
            .constraint(Horizontal, 2)
            .constraint(Vertical, 2)
            .constraint(Lock, 1)
            .constraint(DistanceX, 1);
        Ok(if full { d.constraint(DistanceY, 1) } else { d })
    }

    fn circle() -> Result<SketchDof, BoardError> {
        Ok(SketchDof::default()
            .geometry(SketchGeometryKind::Circle, 1)?
            .constraint(Radius, 1)
            .constraint(DistanceX, 1)
            .constraint(DistanceY, 1))
    }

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
        assert_eq!(b.names(), vec!["outline", "pad", "bore", "hole"]);
        Ok(())
    }

    /// Sketch states move with the cursor: fully constrained, then consumed.
    #[test]
    fn outline_is_consumed_by_the_pad() -> R {
        let b = plate()?;
        let o = id(&b, "outline");
        assert_eq!(b.sketch_state(o, b.start()), None);
        assert_eq!(
            b.sketch_state(o, at(&b, "outline")),
            Some(SketchState::FullyConstrained)
        );
        assert_eq!(
            b.sketch_state(o, at(&b, "pad")),
            Some(SketchState::Consumed)
        );
        Ok(())
    }

    /// The feature layer's words along the plate: a dress-up wherever a
    /// solid is (its phrase names its edges); the fillet, a class the
    /// register found undecided, after the decided ones (REG-D1).
    #[test]
    fn legal_moves_along_the_plate() -> R {
        let b = plate()?;
        use Word::*;
        let features = |c: Cursor| -> Vec<Word> {
            words(&b, c)
                .into_iter()
                .filter(|w| matches!(w, Sketch | Pad | Pocket | Fillet | Chamfer | Pattern))
                .collect()
        };
        assert_eq!(features(b.start()), vec![Sketch]);
        assert_eq!(features(at(&b, "outline")), vec![Sketch, Pad]);
        assert_eq!(features(at(&b, "pad")), vec![Sketch, Chamfer, Fillet]);
        assert_eq!(
            features(at(&b, "bore")),
            vec![Sketch, Pad, Pocket, Chamfer, Fillet]
        );
        assert_eq!(
            features(at(&b, "hole")),
            vec![Sketch, Chamfer, Pattern, Fillet]
        );
        // every undecided class's word after every decided one, at every cursor
        for c in b.cursors() {
            let ws = words(&b, c);
            let first = ws
                .iter()
                .position(|w| w.makes().is_some_and(FeatureKind::undecided));
            assert!(
                first.is_none_or(|i| ws[i..]
                    .iter()
                    .all(|w| w.makes().is_some_and(FeatureKind::undecided))),
                "{ws:?}"
            );
        }
        Ok(())
    }

    /// Every layer's words are ruled on the board (cad-core-000 ruling 4):
    /// what is legal at the end of the plate, and what each rests on; the
    /// faces a sweep has are the board's to say.
    #[test]
    fn legal_moves_cover_every_layer() -> R {
        let b = plate()?;
        use Word::*;
        let end = b.cursors().last().expect("end");
        let (pad, hole) = (id(&b, "pad"), id(&b, "hole"));
        let moves = b.legal_moves(end);
        let on = |w: Word| moves.iter().find(|(m, _)| *m == w).map(|(_, d)| d.clone());
        assert_eq!(on(TopOf), Some(vec![pad]));
        assert_eq!(on(BottomOf), Some(vec![pad]));
        assert_eq!(on(WallsOf), Some(vec![hole]));
        assert_eq!(on(Sheet), Some(vec![]));
        assert_eq!(on(Expose), Some(vec![hole]));
        // one rectangle drawn square to z: its walls face the four sides
        assert_eq!(on(FrontOf), Some(vec![pad]));
        for w in [
            View,
            Views,
            SectionView,
            Dimension,
            Instance,
            Mate,
            Bom,
            Balloon,
            BomTable,
        ] {
            assert_eq!(on(w), None, "{w:?}");
        }
        assert_eq!(b.verdict(View, end), Verdict::Illegal(Why::NoSheet));
        assert_eq!(b.verdict(Mate, end), Verdict::Illegal(Why::NoInstance));
        assert_eq!(b.verdict(TopOf, b.start()), Verdict::Illegal(Why::NoFace));
        assert!(Word::ALL.iter().all(|w| !w.name().is_empty()));
        Ok(())
    }

    /// Pocket is legal only once the Pad has produced a solid, and says what it depends on.
    #[test]
    fn pocket_needs_the_pads_solid() -> R {
        let b = plate()?;
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "outline")),
            Verdict::Illegal(Why::NoSolid)
        );
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "pad")),
            Verdict::Illegal(Why::NoFreeProfile)
        );
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "bore")),
            Verdict::Legal {
                depends_on: vec![id(&b, "pad"), id(&b, "bore")]
            }
        );
        Ok(())
    }

    /// Red: the same history with the Pad not yet built, or failed, has no solid to pocket.
    #[test]
    fn pocket_is_illegal_without_a_built_pad() -> R {
        let mut b = plate()?;
        let pad = id(&b, "pad");
        b.record_build(pad, FeatureState::Declared)?;
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "bore")),
            Verdict::Illegal(Why::NoSolid)
        );
        b.record_build(pad, FeatureState::Failed("profile not closed".into()))?;
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "bore")),
            Verdict::Illegal(Why::NoSolid)
        );
        Ok(())
    }

    /// Red: a pad yielding two solids is not the single solid a pocket needs.
    /// The profile has no declared shape, so the build is unpredicted and the
    /// board says so rather than refusing the kernel's word.
    #[test]
    fn pocket_is_illegal_on_two_solids() -> R {
        let mut b = Board::new();
        let o = b.add_sketch("outline", rectangle(true)?);
        let pad = b.add_feature("pad", FeatureKind::Pad);
        let r = b.add_sketch("bore", circle()?);
        let hole = b.add_feature("hole", FeatureKind::Pocket);
        b.link(EdgeKind::ProfileOf, o, pad)?;
        b.link(EdgeKind::ProfileOf, r, hole)?;
        b.record_solve(o, 0)?;
        b.record_solve(r, 0)?;
        let two = Euler {
            vertices: 16,
            edges: 24,
            faces: 12,
            loops: 12,
            shells: 2,
            genus: 0,
        };
        assert_eq!(
            b.record_build(
                pad,
                FeatureState::Built(Facts {
                    solids: 2,
                    euler: two,
                })
            ),
            Ok(Checked::Unpredicted(Gap::NoProfile))
        );
        assert_eq!(
            b.verdict(Word::Pocket, at(&b, "bore")),
            Verdict::Illegal(Why::NoSolid)
        );
        Ok(())
    }

    /// A fillet is legal wherever there is a solid to round: its phrase
    /// names the edges (`… edges-of … fillet`), so the verdict does not wait
    /// for a reference to exist (cad-core-000 ruling 4); it rests on the tip.
    #[test]
    fn a_fillet_is_legal_wherever_there_is_a_solid() -> R {
        let b = plate()?;
        for c in b.cursors() {
            match b.solid(c) {
                Some((tip, _)) => assert_eq!(
                    b.verdict(Word::Fillet, c),
                    Verdict::Legal {
                        depends_on: vec![tip]
                    }
                ),
                None => assert_eq!(b.verdict(Word::Fillet, c), Verdict::Illegal(Why::NoSolid)),
            }
        }
        Ok(())
    }

    /// An edge reference made at the tip is what the verdict rests on too; an
    /// ambiguous one is not (consuming it is refused where it is consumed).
    #[test]
    fn fillet_follows_the_edge_reference() -> R {
        use crate::board::ElementId;
        use crate::kinds::TopologyKind::Edge;
        use crate::reference::Resolution;
        let e = |index| ElementId { kind: Edge, index };
        let mut b = plate()?;
        let pad = id(&b, "pad");
        b.reference(pad, Edge, Resolution::from_matches(vec![e(1), e(5)]))?;
        assert_eq!(
            b.verdict(Word::Fillet, at(&b, "pad")),
            Verdict::Legal {
                depends_on: vec![pad]
            }
        );
        b.reference(pad, Edge, Resolution::from_matches(vec![e(1)]))?;
        assert_eq!(
            b.verdict(Word::Fillet, at(&b, "pad")),
            Verdict::Legal {
                depends_on: vec![pad, pad]
            }
        );
        assert_eq!(
            b.verdict(Word::Fillet, at(&b, "outline")),
            Verdict::Illegal(Why::NoSolid)
        );
        Ok(())
    }

    /// After the Hole the Euler ledger balances as recorded.
    #[test]
    fn hole_balances_as_recorded() -> R {
        let b = plate()?;
        let (tip, facts) = b.solid(at(&b, "hole")).expect("solid after Hole");
        assert_eq!(tip, id(&b, "hole"));
        assert_eq!(facts.euler, HOLE_EULER);
        assert_eq!(facts.euler.check(), Ledger::Balanced);
        let (_, pad) = b.solid(at(&b, "bore")).expect("solid after Bore");
        assert_eq!(pad.euler, PAD_EULER);
        Ok(())
    }

    /// Red (Law 9): Hole facts missing the seam edge break Euler–Poincaré; the board refuses them.
    #[test]
    fn hole_without_seam_is_refused() -> R {
        let mut b = plate_declared()?;
        let hole = id(&b, "hole");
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
            b.feature_state(hole, at(&b, "hole")),
            Some(&FeatureState::Declared)
        );
        Ok(())
    }

    /// Suppressing the Hole passes its base through: the tip is the Pad again.
    #[test]
    fn suppressed_hole_passes_the_box_through() -> R {
        let mut b = plate()?;
        b.record_build(id(&b, "hole"), FeatureState::Suppressed)?;
        let (tip, facts) = b.solid(at(&b, "hole")).expect("solid");
        assert_eq!(tip, id(&b, "pad"));
        assert_eq!(facts.euler, PAD_EULER);
        Ok(())
    }

    /// Red: before the solver reports, the Outline is only Declared and Pad is not legal.
    #[test]
    fn unsolved_outline_does_not_admit_pad() -> R {
        let b = plate_declared()?;
        assert_eq!(
            b.sketch_state(id(&b, "outline"), at(&b, "outline")),
            Some(SketchState::Declared)
        );
        assert_eq!(
            b.verdict(Word::Pad, at(&b, "outline")),
            Verdict::Illegal(Why::NoFreeProfile)
        );
        Ok(())
    }

    /// Ruling 3 (2026-10-19): pad takes a fully constrained sketch only. An
    /// outline missing one length, which the solver reports with one DoF,
    /// is Solved with dof 1 and does not admit Pad.
    #[test]
    fn pad_refuses_solved_with_dof() -> R {
        let mut b = Board::new();
        let o = b.add_sketch("outline", rectangle(false)?);
        b.record_solve(o, 1)?;
        assert_eq!(
            b.sketch_state(o, at(&b, "outline")),
            Some(SketchState::Solved { dof: 1 })
        );
        assert_eq!(
            b.verdict(Word::Pad, at(&b, "outline")),
            Verdict::Illegal(Why::NoFreeProfile)
        );
        Ok(())
    }

    /// Ruling 4: solver greater than ledger is accepted and recorded as
    /// RedundantOrDegenerate; it does not admit Pad either.
    #[test]
    fn solver_above_ledger_is_redundant_or_degenerate() -> R {
        let mut b = plate_declared()?;
        let o = id(&b, "outline");
        b.record_solve(o, 1)?;
        assert_eq!(
            b.sketch_state(o, at(&b, "outline")),
            Some(SketchState::RedundantOrDegenerate {
                ledger: 0,
                solver: 1
            })
        );
        assert_eq!(
            b.verdict(Word::Pad, at(&b, "outline")),
            Verdict::Illegal(Why::NoFreeProfile)
        );
        Ok(())
    }

    /// Ruling 4: solver less than ledger is refused with a typed reason, and
    /// nothing is recorded.
    #[test]
    fn solver_below_ledger_is_refused() -> R {
        let mut b = Board::new();
        let o = b.add_sketch("outline", rectangle(false)?);
        assert_eq!(
            b.record_solve(o, 0),
            Err(BoardError::SolverBelowLedger {
                node: o,
                ledger: 1,
                solver: 0
            })
        );
        assert_eq!(
            b.sketch_state(o, at(&b, "outline")),
            Some(SketchState::Declared)
        );
        Ok(())
    }

    /// Solver equal to ledger is taken as it stands.
    #[test]
    fn solver_equal_to_ledger_is_taken() -> R {
        let b = plate()?;
        assert_eq!(
            b.sketch_state(id(&b, "bore"), at(&b, "bore")),
            Some(SketchState::FullyConstrained)
        );
        Ok(())
    }

    /// The plate's recorded builds are each predicted, not merely balanced.
    #[test]
    fn plate_builds_match_their_predictions() -> R {
        let mut b = plate_declared()?;
        for name in ["outline", "bore"] {
            b.record_solve(id(&b, name), 0)?;
        }
        let (pad, hole) = (id(&b, "pad"), id(&b, "hole"));
        assert_eq!(b.postcondition(pad), Ok(facts(PAD_EULER)));
        assert_eq!(
            b.record_build(pad, FeatureState::Built(facts(PAD_EULER))),
            Ok(Checked::Predicted)
        );
        assert_eq!(b.postcondition(hole), Ok(facts(HOLE_EULER)));
        assert_eq!(
            b.record_build(hole, FeatureState::Built(facts(HOLE_EULER))),
            Ok(Checked::Predicted)
        );
        Ok(())
    }

    /// Red: counts that balance but are not what the word predicts are
    /// refused with both sides named. A hexagonal prism is a valid solid, but
    /// not what a 4-gon Pad makes.
    #[test]
    fn balanced_but_wrong_facts_are_refused() -> R {
        let mut b = plate_declared()?;
        let pad = id(&b, "pad");
        let hex = Euler {
            vertices: 12,
            edges: 18,
            faces: 8,
            loops: 8,
            shells: 1,
            genus: 0,
        };
        assert_eq!(hex.check(), Ledger::Balanced);
        assert_eq!(
            b.record_build(pad, FeatureState::Built(facts(hex))),
            Err(BoardError::EulerMismatch {
                node: pad,
                predicted: facts(PAD_EULER),
                reported: facts(hex)
            })
        );
        assert_eq!(
            b.feature_state(pad, at(&b, "pad")),
            Some(&FeatureState::Declared)
        );
        Ok(())
    }

    /// Red: the Hole's counts on the Pad, or the Pad's counts on the Hole, are refused.
    #[test]
    fn hole_counts_on_the_pad_are_refused() -> R {
        let mut b = plate_declared()?;
        let (pad, hole) = (id(&b, "pad"), id(&b, "hole"));
        assert_eq!(
            b.record_build(pad, FeatureState::Built(facts(HOLE_EULER))),
            Err(BoardError::EulerMismatch {
                node: pad,
                predicted: facts(PAD_EULER),
                reported: facts(HOLE_EULER)
            })
        );
        b.record_build(pad, FeatureState::Built(facts(PAD_EULER)))?;
        assert_eq!(
            b.record_build(hole, FeatureState::Built(facts(PAD_EULER))),
            Err(BoardError::EulerMismatch {
                node: hole,
                predicted: facts(HOLE_EULER),
                reported: facts(PAD_EULER)
            })
        );
        Ok(())
    }

    /// Red: a pad reported as two solids from a 4-gon is a mismatch, not a pass.
    #[test]
    fn two_solids_from_one_profile_are_refused() -> R {
        let mut b = plate_declared()?;
        let pad = id(&b, "pad");
        let two = Facts {
            solids: 2,
            euler: Euler {
                vertices: 16,
                edges: 24,
                faces: 12,
                loops: 12,
                shells: 2,
                genus: 0,
            },
        };
        assert_eq!(two.euler.check(), Ledger::Balanced);
        assert!(matches!(
            b.record_build(pad, FeatureState::Built(two)),
            Err(BoardError::EulerMismatch { .. })
        ));
        Ok(())
    }

    /// Red: the Hole cannot be built before the Pad has been.
    #[test]
    fn hole_before_the_pad_is_refused() -> R {
        let mut b = plate_declared()?;
        let hole = id(&b, "hole");
        assert_eq!(
            b.record_build(hole, FeatureState::Built(facts(HOLE_EULER))),
            Err(BoardError::BaseNotBuilt(hole))
        );
        Ok(())
    }

    /// A feature the board has no delta for is balanced-checked and reported
    /// as unpredicted, never silently predicted.
    #[test]
    fn unmodelled_feature_is_reported_unpredicted() -> R {
        let mut b = plate()?;
        let fillet = b.add_feature("Round", FeatureKind::Fillet);
        assert_eq!(
            b.record_build(fillet, FeatureState::Built(facts(HOLE_EULER))),
            Ok(Checked::Unpredicted(Gap::NotModelled))
        );
        Ok(())
    }

    /// cad-asm-007 ruling 7 (was ruling 8 of 2026-10-19): past a base the rules
    /// cannot decide, a word that acts on its solid is legal and depends on it
    /// (it waits for the kernel with it), never refused; a base the rules know
    /// is wrong still refuses with its gap, and `NoSolid` is for nothing built.
    #[test]
    fn a_pocket_after_an_undecided_base_is_legal_and_depends_on_it() -> R {
        use crate::delta::Gap;
        use crate::kinds::Reaction;
        let gap = Gap::NeedsRehearsal(Reaction::BooleanWithBase);
        let mut b = plate()?;
        let cut = b.add_sketch("Cut", rectangle(true)?);
        b.add_profile(cut, ProfileShape::Polygon { sides: 4 })?;
        b.record_solve(cut, 0)?;
        let second = b.add_feature("Second", FeatureKind::Pad);
        assert_eq!(
            b.record_build(second, FeatureState::Unpredicted(gap)),
            Ok(Checked::Unpredicted(gap))
        );
        let end = b.cursors().last().expect("end cursor");
        assert_eq!(b.solid(end), None);
        assert_eq!(
            b.verdict(Word::Pocket, end),
            Verdict::Legal {
                depends_on: vec![second, cut]
            }
        );
        // a dress-up after it is legal too, and waits with it
        assert_eq!(
            b.verdict(Word::Fillet, end),
            Verdict::Legal {
                depends_on: vec![second]
            }
        );
        // a base the rules know is wrong is refused with what is wrong with it
        let mut known = plate()?;
        let third = known.add_feature("Third", FeatureKind::Pad);
        known.record_build(third, FeatureState::Unpredicted(Gap::DegenerateProfile))?;
        let end = known.cursors().last().expect("end cursor");
        assert_eq!(
            known.verdict(Word::Pocket, end),
            Verdict::Illegal(Why::Unpredicted(Gap::DegenerateProfile))
        );
        // Without the gap the same board says NoSolid only when nothing was built.
        assert_eq!(
            Board::new().verdict(Word::Pocket, Board::new().start()),
            Verdict::Illegal(Why::NoSolid)
        );
        Ok(())
    }

    /// A word built on an unpredicted base is itself unpredicted, with the same gap.
    #[test]
    fn a_build_on_an_unpredicted_base_inherits_the_gap() -> R {
        use crate::delta::Gap;
        use crate::kinds::Reaction;
        let gap = Gap::NeedsRehearsal(Reaction::BooleanWithBase);
        let mut b = plate()?;
        let second = b.add_feature("Second", FeatureKind::Pad);
        b.record_build(second, FeatureState::Unpredicted(gap))?;
        let third = b.add_feature("Third", FeatureKind::Pocket);
        assert_eq!(b.postcondition(third), Err(Gap::NoProfile));
        let bore = id(&b, "bore");
        b.link(EdgeKind::ProfileOf, bore, third)?;
        assert_eq!(b.postcondition(third), Err(gap));
        assert_eq!(
            b.record_build(third, FeatureState::Built(facts(HOLE_EULER))),
            Ok(Checked::Unpredicted(gap))
        );
        Ok(())
    }

    /// Labels are owned: a label built at run time is a label.
    #[test]
    fn labels_are_owned_strings() {
        let mut b = Board::new();
        let label = format!("{}.{}", "left", "outline");
        let s = b.add_sketch(label.clone(), SketchDof::default());
        assert_eq!(b.find(&label), Some(s));
        assert_eq!(b.names(), vec!["left.outline"]);
        assert_eq!(b.node_named("left.outline"), Ok(s));
    }

    #[test]
    fn every_stub_word_has_a_gloss() {
        for w in Word::ALL {
            assert!(!w.gloss().is_empty());
        }
    }
    /// A sketch of a rectangle with two circles pads to one solid with two
    /// through holes: derived (12,18,8,12,1,2).
    #[test]
    fn a_multi_profile_sketch_pads_to_a_solid_with_two_holes() -> R {
        let mut b = Board::new();
        let s = b.add_sketch("plate", rectangle(true)?);
        b.add_profile(s, ProfileShape::Polygon { sides: 4 })?;
        b.add_profile(s, ProfileShape::Circle)?;
        b.add_profile(s, ProfileShape::Circle)?;
        b.record_solve(s, 0)?;
        let pad = b.add_feature("slab", FeatureKind::Pad);
        b.link(EdgeKind::ProfileOf, s, pad)?;
        let want = Euler {
            vertices: 12,
            edges: 18,
            faces: 8,
            loops: 12,
            shells: 1,
            genus: 2,
        };
        assert_eq!(want.check(), Ledger::Balanced);
        assert_eq!(b.postcondition(pad), Ok(facts(want)));
        assert_eq!(
            b.record_build(pad, FeatureState::Built(facts(want))),
            Ok(Checked::Predicted)
        );
        Ok(())
    }

    /// Red: the same counts for a sketch with one hole fewer are refused.
    #[test]
    fn the_wrong_number_of_holes_is_a_mismatch() -> R {
        let mut b = Board::new();
        let s = b.add_sketch("plate", rectangle(true)?);
        b.add_profile(s, ProfileShape::Polygon { sides: 4 })?;
        b.add_profile(s, ProfileShape::Circle)?;
        let pad = b.add_feature("slab", FeatureKind::Pad);
        b.link(EdgeKind::ProfileOf, s, pad)?;
        let two_holes = Euler {
            vertices: 12,
            edges: 18,
            faces: 8,
            loops: 12,
            shells: 1,
            genus: 2,
        };
        assert!(matches!(
            b.record_build(pad, FeatureState::Built(facts(two_holes))),
            Err(BoardError::EulerMismatch { .. })
        ));
        Ok(())
    }

    /// A pocket by a sketch with holes may leave an island; the board does not guess.
    #[test]
    fn a_pocket_by_a_multi_profile_sketch_is_a_gap() -> R {
        use crate::delta::Gap;
        let mut b = plate()?;
        let s = b.add_sketch("Ring", rectangle(true)?);
        b.add_profile(s, ProfileShape::Polygon { sides: 4 })?;
        b.add_profile(s, ProfileShape::Circle)?;
        b.record_solve(s, 0)?;
        let f = b.add_feature("Cutter", FeatureKind::Pocket);
        b.link(EdgeKind::ProfileOf, s, f)?;
        assert_eq!(b.postcondition(f), Err(Gap::ManyProfiles));
        Ok(())
    }
}
