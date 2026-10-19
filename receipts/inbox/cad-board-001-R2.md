# cad-board-001-R2

## ID
cad-board-001-R2 · branch `main` · HEAD `97f8bad` (code; this receipt is uncommitted in the worktree) · pushed: no · parent: EOP-DISPATCH-CAD-T1 item T1.1-R2, tranche T1; answers rulings 1, 3, 4 of 2026-10-19 (§Rulings on cad-board-001).

## Done
Euler delta per reaction (`delta.rs`): a `Delta` for each reaction, from the profile's shape class (n-gon, circle with seam) and the operation (additive, subtractive-through). A word's postcondition is `facts_before + delta`, and `record_build` refuses a mismatch with a typed `EulerMismatch`. A feature with no prediction is accepted only as `Checked::Unpredicted(gap)`.
Ruling 4: solver DoF above the ledger is accepted and recorded as `SketchState::RedundantOrDegenerate`; below the ledger is refused as `SolverBelowLedger`. Ruling 3 is pinned by `pad_refuses_solved_with_dof`.

## Files
- `crates/cad-board/src/delta.rs` (new): Delta, ProfileShape, Operation, Step, Gap, postcondition
- `crates/cad-board/src/board.rs`: shapes on sketches, `postcondition`, prediction in `record_build` (now returns `Checked`), `record_solve` rule, `RedundantOrDegenerate`, new `BoardError` variants (`SketchLedger` removed)
- `crates/cad-board/src/plate.rs`: Outline and Bore shapes; the tests for rulings 3 and 4 and for prediction; two earlier tests rewritten
- `crates/cad-board/src/lib.rs`: module, re-exports, doc line reworded to "Euler delta per reaction"
- Earlier commit `8f095d6`: the staged rulings, V&S and AGENTS changes and the cad-board-001 receipt, committed with the gate as given

## Tests
- `scripts/check-all.sh` exited 0 (`check-all: green`), run unpiped and `&&`-chained into both commits: fmt, clippy `-D warnings`, debug and release.
- Debug and release: cad-board 62 passed (was 43), 0 failed, 0 ignored; cad-freecad round-trip 2 passed.
- Item 1: `pad_of_a_4_gon_predicts_the_box` (8,12,6,6,1,0); `through_pocket_of_a_circle_predicts_the_recorded_hole` (10,15,7,9,1,1, seam included); `plate_builds_match_their_predictions` (against `PAD_EULER` and `HOLE_EULER`); deliberately wrong deltas refused by `wrong_delta_misses_the_recorded_hole`, `balanced_but_wrong_facts_are_refused` and `hole_counts_on_the_pad_are_refused`. Every polygon from 3 to 12 sides, with a polygon or circle cut, predicts a balanced state.
- Item 2: `solver_above_ledger_is_redundant_or_degenerate`, `solver_below_ledger_is_refused`, `solver_equal_to_ledger_is_taken`.
- Item 3: `pad_refuses_solved_with_dof`.
- Mutation check (red proven): (M1) dropping the prediction comparison fails 3 tests; (M2) accepting solver < ledger fails `solver_below_ledger_is_refused`; (M3) dropping the seam edge from the circle cut fails 12; (M4) not recording the redundant state fails `solver_above_ledger_is_redundant_or_degenerate`. Restored, byte-identical.
- No review rounds run.

## Deviations
1. The prompt's reaction names {Sweep, Boolean, LocalOp, Transform} are the existing `Reaction` variants `SweepProfile`, `BooleanWithBase`, `LocalOperation`, `Transform`. Reason: kept, not renamed.
2. Delta composition: Sweep contributes the swept solid when additive and nothing when subtractive (the tool is discarded); Boolean contributes the interaction (zero for an additive sweep into an empty base, the cut for a through-cut). All steps of a word are judged against the word's starting facts. Reason: this makes the sum equal the result, and Pad predicts the box.
3. Prediction covers only what the counts determine: additive from an empty base; through-cut of one solid with the profile strictly inside both end faces. Additive onto an existing solid is `Gap::NeedsRehearsal`. Reason: the result depends on contact, which rehearsal settles (kinetics, Law 8).
4. `LocalOp` (k isolated convex edges between planar faces, +2,+3,+1,+1 each) and `Transform` ((instances−1) × the source delta, disjoint copies) are derived from the topology and the Euler balance. They are not kernel-verified; nothing on the plate exercises them. Reason: the prompt asked for a delta for every reaction; both are marked in the doc comments and need a rehearsal fact before they are relied on.
5. `record_build` of a feature with no prediction (unmodelled kind, no declared profile shape, or any `Gap`) is accepted after the balance check and returns `Checked::Unpredicted(gap)`, so the gap is visible. A build whose base feature is not built is refused (`BaseNotBuilt`). Reason: the prompt says to refuse a mismatch; it does not say whether an unpredictable build is refused. Refusing would make every dress-up unrecordable.
6. Prediction needs a profile shape, so sketches gained `set_shape`, and `plate()` declares Outline as a 4-gon and Bore as a circle. Only pad, pocket and hole are modelled; other feature kinds are `Gap::NotModelled`.
7. `record_solve`: the old rule "solver 0 with an unbalanced ledger is refused" is replaced by the ruled one. Solver > ledger is accepted even when the solver says 0 (an over-counted ledger), and the state is `RedundantOrDegenerate`, which does not admit Pad. `BoardError::SketchLedger` is replaced by `SolverBelowLedger`.
8. Two earlier tests changed. `under_constrained_outline_does_not_admit_pad` is now `pad_refuses_solved_with_dof` and builds a real under-constrained sketch (ledger 1, solver 1); a solver of 1 on a ledger of 0 is now the redundant case. `pocket_is_illegal_on_two_solids` now uses an unshaped board; on the plate a two-solid Pad is refused as a mismatch (`two_solids_from_one_profile_are_refused`).
9. `Facts.solids` is updated by the shells delta (one shell per solid, no cavities).

## Open questions
1. Is accepting an unpredicted build (Deviation 5) the ruling, or should an unmodelled word's build be refused until its delta exists?
2. `LocalOp` and `Transform` deltas (Deviation 4) are unverified by the kernel. Is a rehearsal fillet and a patterned hole on a scratch plate a T1.1 item, or left to T1.3?
3. Should `RedundantOrDegenerate` with a solver DoF of 0 (the sketch solves fully but the count over-constrains) admit Pad? It currently does not.

## R/T
Open questions raised: 3 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0 · tranche T1 running total: 8 open questions, 0 halts.

## INV
Not applicable: T1.1-R2 touches neither the money nor the universe.
