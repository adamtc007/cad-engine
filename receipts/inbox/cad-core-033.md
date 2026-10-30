## ID
cad-core-033 — dispatch EOP-DISPATCH-CAD-T8, row T8.1 (the removed words' remnants). Step 0 only: STOPPED with the count and the plan. Nothing edited, no gate run.

## Done
Step 0, the blast radius, grepped on 2f76819 (crates, demos, scripts, conformance, examples; receipts and docs/eop history excluded). Lines reaching each remnant:

| remnant | source lines | where |
|---|---|---|
| `FeatureKind::Boolean` | 25 | board.rs, kinds.rs, framing.rs, select.rs (cad-board); lower.rs; build.rs; pack/feature.rs, boolean.rs, reference.rs |
| `SolidOp` | 34 | operand.rs, lib.rs, board.rs, table.rs |
| `NodeFact::Boolean` | 4 | board.rs |
| `RefExpr::Made` | 17 | adopt.rs, board.rs, table.rs, select.rs, pack/reference.rs |
| `RefExpr::RidgesOf` / `DressedBy` / `Select::` forms | 25 each | adopt.rs, board.rs, select.rs, table.rs; lexicon.rs, pack/reference.rs, pack/drawing.rs |
| two-solid `between` (`Meeting`, `boolean_op`) | board.rs ~2280–2430 | one cluster |
| `polar :about <datum axis>` | 36 lines in examples/tests mention `about`; none builds a feature-level datum axis (axis-through is gone) | to be counted per file in the plan |
| **`BooleanWithBase` (the Euler reaction)** | **954 lines**: 12 source files, 699 lines in conformance/1.1.4.facts and 1.1.4.toolroom.facts, V&S Appendix B and the gap rows | live, see below |
| `ga-envelopes.svg/.pdf` | 2 tracked files, no reference by name (the `.dxf` exports in toolroom-lathe.cad are other files) | a FreeCAD export of the old TL-GA-000 sheet |

Spread: about 25 source files and about 150 non-fact lines for the board/vocab/lower/build machinery, plus public-api baselines (cad-board, cad-vocab, cad-lower) and the Euler catalogue example.

## Files
`receipts/inbox/cad-core-033.md` only.

## Tests
None run (STOP at step 0). Deleted tests: none yet. Candidates once the plan is ruled: the Step::Boolean-with-op unit tests in delta.rs (lines ~650–1070) are NOT candidates (see finding 1); the board.rs unit tests on `boolean_op` and the register_a / lathe cases are to be listed per test in the plan.

## Deviations (with reasons)
1. **Stopped at step 0.** The prompt says to stop if the count is more than two boxes, and one premise in it is false (below), so the plan needs a ruling.

Findings that change the plan:
1. **`BooleanWithBase` is not a remnant of the removed words; it is a live Euler reaction.** `kinds.rs:422–424` gives it to Pad, Pocket, Revolve, Groove, Loft, Sweep, Hole, Pattern and Mirror. `delta.rs` produces `NeedsRehearsal(BooleanWithBase)` for every pocket/boss/groove into an existing solid. The conformance facts carry 699 lines of it. Removing the reaction would move about 700 facts in both corpora and break the V&S gap rows, contrary to "none should". Only the **`Boolean` row** of the catalogue (`FeatureKind::Boolean → BooleanWithBase`, V&S Appendix B line ~840) and `Step::Boolean`'s use *for the boolean word* go. `Step::Boolean` itself (a hole's boolean with the base, `euler_catalogue.rs:314`) is live and stays.
2. **`ga-envelopes.svg/.pdf` is a FreeCAD export, not hand-drawn, and a stale render of the old ga sheet.** The TL-EN-001 renders already exist as `sheets/ga-*.svg|pdf` (cad-core-032), so "replace under its new name" is already done; the two files go, with no reference to repoint.

## Open questions
Plan, for the sandbox to rule (two boxes, each 20 min):
- **Box A, the board:** remove `FeatureKind::Boolean`, `SolidOp`, `NodeFact::Boolean`/`Fact::Boolean`, `Meeting`, `boolean_op`, `RefExpr::Made`, `RidgesOf`, `DressedBy` and their `Select`/lexicon/lower/build arms; strike the Euler catalogue *Boolean kind row* with "returns with the word"; the reaction `BooleanWithBase` stays. Ratchet cad-board, cad-vocab, cad-lower down, each item named; deleted tests listed. check-step.
- **Box B, the rest:** `polar :about <datum axis>` on a feature (count first), Appendix G script marks `smallest`/`from` "written by the board", remove `ga-envelopes.svg|pdf`, regenerate F/G/B, check-item, receipt.
- Q1: Confirm that the reaction `BooleanWithBase` stays (finding 1). If you want the reaction itself renamed or removed, that moves ~700 conformance facts and the gap rows and is a law-level change, not a remnant.
- Q2: Two boxes as above, or one box A split in two (cad-board; then vocab/lower/build)?
- Cleanup: nothing built, nothing to clean.
