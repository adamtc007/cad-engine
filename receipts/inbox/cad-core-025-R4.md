## ID

cad-core-025-R4 — **T7.1, bed, headstock, spindle**, after the rulings on cad-core-025-R3 (EOP-DISPATCH-CAD-T7 v0.1, "Rulings on cad-core-025-R3", `31320a9`: OQ1 an engine fix first, step 0; OQ2 `:across` is the pitch; OQ3 the table; OQ4 go).
- Branch `main`, from `31320a9`. The last commit before this receipt is `f109f1f`. Not pushed, signed or tagged. Fusion is parked.
- The lexicon is 81 and stays 81.
- **Every step is done. check-item is green (109 s). T7.1 closes on this receipt.**

## Done

| Piece | Commit | What landed | Red, then green |
|---|---|---|---|
| Step 0: finding 1 | `ac4293b` | **The cause was not the run store.** FreeCAD's geometry kernel (OCC) prints a progress meter (`(73 %) (76 %`) on the same stdout as the build's facts, with no line end. When its buffer was flushed just before a fact, the fact ended up on the meter's line. `cad-freecad`'s `done()` reads a fact only at the start of a line, so it dropped it. The fact it dropped was `own.ga_views_front.bed-1.centre`, which is why the GA refused with "`bed-1` has no visible edge". The store and parallel load only moved the timing. A fact is now read wherever `RESULT ` starts on its line. Separately, the store's `.run` write now uses a temp name per write (pid and a counter), so two builds in one process writing one key never share a temp file. | `a_fact_after_the_kernels_unfinished_progress_line_is_read` was red, then green. With the store on, the full toolroom file run cold in parallel failed on finding 1 every time, 4 runs out of 4. After the fix, 3 cold runs out of 3 had no finding-1 failure; they failed only on the switch's not-yet-updated count, and with the test updated the file is 10 of 10 green. The guard `builds_at_once_sharing_a_stored_run_are_each_answered_whole` (6 threads, 30 rounds, one store) was green before and after (deviation 1). |
| The structure on the made three | `b200453` | This is R3's appendix switch. `toolroom-lathe.cad` names `bed.cad`, `headstock.cad` and `spindle.cad`. The bed is grounded. The headstock is on its seat and bolted. The spindle sits in its line-bored bearing on its front journal and flange back, with its rear journal verified. The drive pulley is a tbd pressed on the spindle's drive journal and belted to the main drive. | The structure has 18 instances, 1 grounded, 90 freedoms removed and mobility 12 (it was 17, 84, 12). Every freedom is named: Z1 and Z2 move "along x" on the made ways, X "along the line the faces meet in", the spindle "about x" with nothing pending, and the table and tilt "about the axis". The bed and headstock are fixed with nothing pending. **None of bed, headstock and spindle is in another**: the old headstock/spindle envelope hit is gone. Four hits remain: spindle/pulley (the pulley's envelope over the journal it is pressed on), huron-base/common and qsm/large-wheel (the S5 alternatives), and huron-output/carrier. |
| Sheets | `8925f79` | `cad-mcp render` re-rendered `sheets/bed.{svg,pdf}` (TL-BD-001, the bed as three plates: front, top and right views at 1:10, the parts list, a balloon per part) and `sheets/headstock.{svg,pdf}` (TL-HS-001: the cheek flush, the bearing bored). I looked at each. | The bed's three balloons sat on one another (deviation 2). They now read as 1, 2 and 3, one per view. |
| Conformance `--record` | `f109f1f` | Toolroom moves, as lines out / lines in: `bed` 156 / 415 (now an assembly of its plates); `bed-bottom` 0 / 161, `bed-top` 0 / 180 and `bed-wall` 0 / 112 (new); `flush-table` 48 / 47 (its pins, OQ1(b)); `headstock` 58 / 59 (flush, bored from the datum); `toolroom-lathe` 40 / 211 (the made three); `toolroom-lathe-made` 294 / 108 (holders on the table's pins, the three mated). These include R3's changes, which R3 never recorded. **T6: none.** `1.1.4.facts` is unchanged. | check-item's conformance: T6 48 examples, toolroom 22 examples, 0 facts differ in each. |

## Files

- `crates/cad-freecad/src/run.rs`: `done()` reads a fact where it starts on its line, plus the test.
- `crates/cad-engine/src/cache.rs`: a temp name per `.run` write, plus the concurrency guard test and its `Stamps` stub.
- `crates/cad-engine/tests/toolroom.rs`: the structure test on the made three.
- `examples/toolroom-lathe/toolroom-lathe.cad` (the switch) and `examples/toolroom-lathe/bed.cad` (the balloons' views).
- `examples/toolroom-lathe/sheets/bed.{svg,pdf}` and `headstock.{svg,pdf}`.
- `conformance/1.1.4.toolroom.facts`.

## Tests

- **New:**
  - `cad-freecad`: `run::tests::a_fact_after_the_kernels_unfinished_progress_line_is_read`.
  - `cad-engine`: `cache::tests::builds_at_once_sharing_a_stored_run_are_each_answered_whole`.
- **Changed:** `the_toolroom_structure_builds_partial_with_its_freedoms_over_envelopes`, now on the made three (the figures above).
- **check-step** passed before each step commit: 388 s for step 0 (the full cad-engine, cad-freecad and cad-mcp tiers), 10 s for the switch, 14 s for the sheets. The re-record commit holds only facts.
- **check-item passed once, green: 109 s.** Conformance: 0 differ, T6 and toolroom.

## Exit facts of standing ruling 5

- **`.dsl` changes:** `git diff 867ce36 -- 'crates/cad-vocab/src/pack/*.dsl'` (R2's check-item) shows one line, the owner's `:across` gloss in `interface.dsl` (`31320a9`). This item changed no `.dsl`.
- **T6 `.cad` files:** none edited.
- **T6 facts:** 0 differ (48 examples), measured in this receipt's check-item. The T6 baseline did not move on `--record`.
- **Lexicon:** 81.

## Brief figures this item needed and lacked

None new in R4. R3's six bed lets stand (one derived, five `;; tbd`).

## Deviations (with reasons)

1. **The red test sits at the cause, not as "two structure-like builds in one test process, store on".**
   - The ruling framed finding 1 as the store under concurrency. The trace showed the cause is the kernel's stdout protocol, so the red test is the one that parses that output.
   - The integration red is the toolroom file itself: two structure-like builds sharing the nested bed, in one process, store on. It was red 4 of 4 runs before the fix. After it, finding 1 cleared in 3 of 3, and the file is 10 of 10 green with the test updated.
   - I wrote the ruling's literal form first, at the store, as a 6-thread unit test. It was green before any fix, so it stays as a guard, not as proof.
   - The `.run` temp-name change is a real hazard I found on the way: same pid, same key, two threads. It is not what caused finding 1.
2. **The bed's balloons are spread over three views.**
   - `balloon` puts its leader on the instance's centroid and takes no placement.
   - In the front view the bottom plate, a wall and the top share a centroid, so their bubbles stacked and only "1" read.
   - Putting the top plate's balloon in the top view and the bottom plate's in the right view is a choice within the existing words. Finding 2 covers the general case.
3. **The step 0 trace was a temporary edit to `worker.rs`**, logging the non-fact stdout lines. It was reverted before the commit and never committed.

## Findings (a finding does not change the plan)

1. **Kernel noise shares the facts' channel.** OCC's progress meter, the STEP writer's banners and "Recompute......" all print on the stdout the facts are read from. With this fix a fact survives a glued prefix. It would not survive noise flushed *inside* a fact line: each fact is one `print(…, flush=True)`, but nothing stops C++ from writing between two Python writes. A file for the facts, as the GUI renderer already uses (`render.txt`), would close that. Recommend a T7.2-or-later engine row if it is ever seen.
2. **Balloons on instances that share a centroid in one view lie on one another.** That is the bed's three plates in the front view. A `:at` offset or automatic spreading on `balloon` would be the drawing-pack answer.
3. **R3's finding 3** (holes measured from a fused face's centre) now sits in the carried merged-face row as its third case, per ruling 5 on R3. Nothing is landed here.

## Open questions

None that block. Finding 1 above is a recommendation, not a question.

## T7.2 entry list (seen coming)

- The locked-freedom row (S3c), `place :travel` (M4) and the clamp matrix as 4-hole features (P6), per the dispatch. The owner's A4, A5 and A6 come first.
- The D1-6 socket in the cross-slide needs a face sketch or datum-plane cut along z (cad-core-025 finding 1, carried).
- Where the saddle, the Z2 carriage and the Huron's output stand: R3's finding 4. That covers flush-1/rear-carriage-1, radford-1/huron-output-1 and huron-base-1/huron-output-1 in the made file, and huron-output-1/carrier-1 in the structure.
- The drive pulley: a tbd whose envelope overlaps the spindle's drive journal. A made pulley with a bore at the journal's size takes that hit away.
- A `:from` corner for holes on fused faces, if a part needs one (ruling 5 on R3).
- A balloon placement (finding 2), if assembly sheets get busier.

## Timing

| What | Time |
|---|---|
| Step 0, working time | about 17 minutes (13:31–13:48), inside the box, check-step included |
| check-step, step 0 | 388 s |
| check-step, the structure switch | 10 s |
| check-step, the sheets | 14 s |
| conformance `--record` | about 100 s |
| **check-item** | **109 s** (check-all 93 s, conformance 10 s, demos 2 s, euler-catalogue 2 s, substrate-map 1 s, lexicon-appendix 1 s; impact map, owner-text and register-test 0 s each) |
| Working time, all steps | about 25 minutes, each step inside its box |

## R/T

`receipts/inbox/cad-core-025-R4.md`.

## Cleanup

- Removed my scratch in `/tmp`: `r4-store`, `r4-store2` and `r4-fail` (private run stores and a failing run's copy for the reproduction), `r4-sheets` (the renders before they were copied in), the trace, the logs and the switch diff. About 15 MB in all.
- `target/` kept: 573 GB free, over the 200 GB line. No Postgres touched. No worktree made.
