## ID
cad-core-035-R5 — dispatch EOP-DISPATCH-CAD-T5, T5.4's word list, bolt layout, tranche T5, on "Rulings on cad-core-035-R4" (2026-10-31, `e207721`) and the owner's definition (2026-11-01, `e3e0f60`). Branch main, code `a3fc040`, `e6b2aa8`, not pushed. **Stopped at the box. No Law 13 halt.** Revolve not begun.

## Done
**A bolt layout is `Built` on Fusion across its two parts: `bolted-base` (tapped) and `bolted-cover` (clearance), each a part of its own file.** Linear, grid and polar patterns are written; every step of both parts is predicted; volumes equal OCCT's. The holes are read back from the walls Fusion built, and the thread and the clearance are the interfaces' facts. The ruling's first commit (test economy) is `a3fc040`.

### First commit: test economy (ruling OQ2)
`scripts/impact.py` only. A dependent reached by a dev edge only, whose test files are the only files naming the crate, is run by those test files, not whole.

| The datum step's touched set (`fusion_loop.rs`, `emit.rs`, the example) | Plan | `check-step` |
|---|---|---|
| Before | all of `cad-engine` | 700 s (`cad-engine` 692 s) |
| After | `cad-fusion`, `cad-engine`'s `fusion_loop`, rule 8 | **8 s** |

Self-test red then green (cad-fusion's dependent, cad-engine, no longer whole; cad-lower's, which uses it in source, still is). **A correction to my R4 receipt:** I said a test-file edit ran the whole crate. It did not (`tests/fusion_loop.rs` alone already planned `fusion_loop` only); the cost was the `src/` edit of `cad-fusion` reaching `cad-engine` through a dev-dependency edge. The ruling's premise and fix hold; my diagnosis was wrong.

### The design, and which
Checked first, as ruled. Of the existing bolted parts: `bearing-cap`, `carriage-tool-post` and now `spindle-housing-patterned` build on Fusion; `drive-cap` and `nose-cap` stop at nested loops (a ring); the housings need `fillet`; `drive-mount` needs a pad onto a body. None is a tapped part and its clearance part with `:thread`, so two new files, additive, are the design. An assembly cannot be the unit: the Fusion kernel offers no assembly document (`run_assembly` is `NotOffered`; the dispatch gives assembly work to T5.5), so the two parts are each built on Fusion and the joint is held across their facts. See OQ1.

- `bolted-base`: 160 × 100 × 30, Ø5 holes (the M6x1 tap drill) 12 deep. A ring of 4 on a Ø50 pitch circle by feature `polar`; a 2 × 2 pattern, 120 across by 60, by `linear` and `linear`. Each offered as an interface with `:thread M6x1`.
- `bolted-cover`: 160 × 100 × 12, Ø6.6 through (M6 clearance). The same ring, polar in the sketch; the same pattern by `linear` and `linear`. Each offered as an interface.

### Red, then green, live
Red (verbatim, before the patterns were written):

    bolted-base: Failed rounds 2 failures [Kernel("the kernel's run did not complete:\nring_tapped is not emitted: the word is not written yet")]

Green (`crates/cad-engine/tests/fusion_loop.rs`, verbatim, cut at 160 columns):

    bolted-base: Built rounds 4 failures []
    bolted-base: valid true solids 1 volume 478115.0444 bbox [160.0, 100.0, 30.0]; OCCT volume 478115.0444 bbox 160.0000,100.0000,30.0000; kernel Some("2706.1.17")
    bolted-base: ring-tapped Facts { solids: 1, euler: Euler { vertices: 16, edges: 20, faces: 14, loops: 22, shells: 1, genus: 0 } } Predicted
    bolted-base: grid-tapped Facts { solids: 1, euler: Euler { vertices: 24, edges: 28, faces: 22, loops: 38, shells: 1, genus: 0 } } Predicted
    bolted-cover: Built rounds 4 failures []
    bolted-cover: valid true solids 1 volume 188715.6534 bbox [160.0, 100.0, 12.0]; OCCT volume 188715.6534 bbox 160.0000,100.0000,12.0000; kernel Some("2706.1.17")
    bolted-cover: grid-clear Facts { solids: 1, euler: Euler { vertices: 24, edges: 28, faces: 14, loops: 38, shells: 1, genus: 8 } } Predicted

The volumes are also the hand figures: 480000 − 8 × π × 2.5² × 12 = 478115.04 and 192000 − 8 × π × 3.3² × 12 = 188715.65.

### The emitter, and what Fusion said
1. **Linear and grid:** `rectangularPatternFeatures`, direction one, and direction two for a grid, spacing signed as the sketch's axis runs; **polar:** `circularPatternFeatures`.
2. **Two Fusion findings, both measured, both now in the emitter's comments:**
   - A bare line gives no construction axis in a parametric design: `3 : Environment is not supported`. The axis is the meeting of two offset planes.
   - The enum is `adsk.fusion.PatternDistanceType`, singular; I had it plural from memory.
3. **Fusion's step report** (the polar pattern, run alone before it was written into the emitter): `RESULT pattern ok 0 14 479057.5222039231` — health 0, 14 faces, volume 480000 − 4 × π × 2.5² × 12 = 479057.52.

### The profile rows (`substrate/fusion-2706.1.17.profile`; the live test holds each step to its row)

| Design | Step | Word | B-rep | STEP | Seam term |
|---|---|---|---|---|---|
| bolted-base | block | pad | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) |
| bolted-base | ring-hole.hole | pocket to depth | (10,14,8,10,1,0) | (10,15,8,9,1,0) | (0,-1,0,+1,0,0) |
| bolted-base | ring-tapped | polar pattern | (16,20,14,22,1,0) | (16,24,14,18,1,0) | (0,-4,0,+4,0,0) |
| bolted-base | grid-hole.hole | pocket to depth | (18,22,16,26,1,0) | (18,27,16,21,1,0) | (0,-5,0,+5,0,0) |
| bolted-base | grid-row | linear pattern | (20,24,18,30,1,0) | (20,30,18,24,1,0) | (0,-6,0,+6,0,0) |
| bolted-base | grid-tapped | linear pattern of a linear | (24,28,22,38,1,0) | (24,36,22,30,1,0) | (0,-8,0,+8,0,0) |
| bolted-cover | plate | pad | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) |
| bolted-cover | ring-clear | pocket through | (16,20,10,22,1,4) | (16,24,10,18,1,4) | (0,-4,0,+4,0,0) |
| bolted-cover | grid-hole.hole | pocket through | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) |
| bolted-cover | grid-row | linear pattern | (20,24,12,30,1,6) | (20,30,12,24,1,6) | (0,-6,0,+6,0,0) |
| bolted-cover | grid-clear | linear pattern of a linear | (24,28,14,38,1,8) | (24,36,14,30,1,8) | (0,-8,0,+8,0,0) |

Eleven rows. The seam term is one per periodic wall, as the earlier rows have it; here it is −n for n holes. A row is a row until T5.5 (ruling on R3, OQ1).

### The layout, held to geometry
1. **Where the holes are.** The live test resolves each layout interface to its walls and reads each wall's radius, axis and position: the ring's 4 at 25 mm from the face's centre (80, 50) in both parts, the grid's 4 at ±60 and ±30 from it; radius 2.5 on the base, 3.3 on the cover. All equal to the declared values.
2. **The bolt body and the clearance, as facts** (verbatim):

        joint: ring-bolts: bolt-circle M6x1 on ring-tapped walls-of: tap drill 5 (the base's nominal Some(5.0)), clearance Some(6.6) = 0.60 over the major
        joint: grid-bolts: bolt-pattern M6x1 on grid-tapped walls-of: tap drill 5 (the base's nominal Some(5.0)), clearance Some(6.6) = 0.60 over the major

   The test derives the tap drill from the thread (major less pitch) and asserts it is the base's nominal; asserts the cover's nominal is 0.6 over the major (ISO 273's medium series for M6); and asserts the two parts' kinds agree.
3. **The checks discriminate.** Fusion is given the grid's rows 5 mm too far apart. The counts do not change, and the build still fails, by the interface:

        spread: Failed InterfaceFacts { name: "grid-bolts", kind: "bolt-pattern", nominal: Some(5.0), ..., resolution: "resolved to Face1 Face3 Face5 Face7; but it declares centres on 120 × 60 and is centres on 125 × 65", resolved: false }

## Files
- `scripts/impact.py`, `crates/cad-engine/tests/impact.toml`: the first commit.
- `examples/bolted-base.cad`, `examples/bolted-cover.cad` (new); `conformance/1.1.4.facts`: 199 lines added, none removed.
- `crates/cad-fusion/src/emit.rs`: the patterns; two unit tests for them, covering every refusal.
- `crates/cad-engine/tests/fusion_loop.rs`: two live tests. `substrate/fusion-2706.1.17.profile`: eleven rows.
- The V&S, Appendix G only, regenerated by its script.

`git diff e3e0f60 -- examples crates/cad-vocab/src/pack` is the two new files alone: no existing source or word changed. No public surface change.

## Tests
- check-step: 8 s (`a3fc040`), 11 s (`e6b2aa8`), 0 failed.
- **check-item green once on `e6b2aa8`: total 747 s**, 10 stages, 0 failed, 134 `test result: ok` lines and none failed, conformance 0 facts differ on both corpora, the gate's own exit read from the log. `check-all` was 712 s of it, against 58 to 126 s on recent runs; I did not look into why. See OQ3.
- Live, `CAD_FUSION=1`, serial, on `e6b2aa8`: `fusion_loop` 11 of 11 and `fusion.rs` 3 of 3.

**Cleaned:** the probes, the gate log, the spread and misplaced-plane outputs, a one-off survey test and these runs' `cad-mcp-protocol-*` directories. Repo `target/` kept: well over 200 GB free.

## Observed, not pinned
A one-off run with the patterns written built the existing `spindle-housing-patterned` on Fusion from unchanged source, volume 488538.0605, equal to OCCT's, and left `drive-cap` stopped at nested loops. I did not add a test or profile rows for it.

## Deviations (with reasons)
1. **The unit is two part files, not one assembly design.** The Fusion kernel offers no assembly document (T5.5's). The ruling said "one design that has both parts of a bolted joint"; this is my reading of it, and I did not write an assembly file that could only fail.
2. **Both layouts are on both parts, with no mate.** The joint is held by facts across two builds, not by a mate in an assembly. Whether a second prismatic mate on one pair is over-constrained I did not test.
3. **The head is not covered.** The owner's definition has the head as the mating part's clearance or counterbore. The cover has a clearance only. The shop library's `counterbore` is one hole at a time, and a pattern repeats one pocket.
4. **`GridPattern` is emitted in the order the lowering gives it,** the single row `grid-row` and then the 2 × 2 `grid-tapped`, both of the one original hole. The second re-cuts the first's holes; the result matches the prediction at every step. Whether that also holds for a grid of different counts is not shown.
5. **Fusion's report is quoted from a probe, not from `sent.py` re-sent,** for the pattern step. The step facts above are the loop's own; the 261-line style report was not re-sent for this box.

## Limits, stated
- **Only world-aligned rows and axes are written:** a sketch turned off the world's axes is `Unemittable` by name; a polar pattern over less than a full turn too.
- **A pattern of three rows or of none** is refused by name.
- **The axis is made of two construction planes per pattern,** left in the timeline.
- **Direction of a row is by sign of the spacing;** tested for a sketch from underneath in the unit test only, not live.
- **The tap drill is major less pitch,** which holds for ISO metric coarse and M6x1; a designation that does not follow it would fail the test, and the checker has no such rule.
- **The flat-sketch over-constrained refusal is still unexplained;** the trap row stands.

## Open questions
1. **Is the bolted joint across two part files what was meant by "one design"?** The alternative is an assembly of the two parts, which needs the Fusion kernel's assembly document: T5.5. Proposed: this stands for T5.4, and T5.5 puts the two parts in one assembly with the mates, where the second-mate question (Deviation 2) is answered.
2. **Should the joint be checked by the board and not the test?** Today the tap-drill and clearance relations are asserted in `fusion_loop.rs`. A mate of two bolt layouts compares count, pitch and spacing, not thread against clearance. A checker rule ("the clearance exceeds the thread's major") would be a word-level change; I did not add one. Proposed: rule it separately, with the assembly work.
3. **Why was `check-all` 712 s?** The first recent run to be that slow; one new design pair and the emitter changed. I have no cause. Proposed: not chased unless it recurs; the number is stated.

## R/T
Open questions raised 3 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: this touches neither money nor the universe.
