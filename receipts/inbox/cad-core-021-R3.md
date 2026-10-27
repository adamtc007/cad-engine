## ID

cad-core-021-R3: the receipt for the `cad-core-021-R2` "go", stopped at the box. The prompt said "stop and write -R3 if
you reach it", so this file carries that name, and no `-R2.md` was written.
- Governing text: `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, "Rulings on cad-core-021" (OQ1: the build's check; OQ2:
  conformance, a table extent fact per sheet); the T6.7b prompt's steps.
- Base: main at `ac22391`. Nothing was pushed, signed or tagged. Fusion is untouched. The lexicon is still 80 words, and
  no `.dsl` pack was edited. `docs/eop` and `AGENTS.md` are unchanged. No owner commit landed during the session.

**The item stops at the box again, inside step 1.** I popped the stash at 09:51. By 10:45, step 1 had been open 54
minutes, past the 20-minute box. Most of the time went on two cold compiles of the test binaries: after the pop, every
crate below cad-board rebuilt, once in debug and once in `test-release`. That is my mistake: I checked the clock only
when a command came back. Of the four frame-fit tests, three are green; the fourth, the lathe GA's bill at the bare
check, is red (below). Nothing is committed but this receipt. The work is in a named stash.

## Done

| Step | State | Commit | Red first on |
| --- | --- | --- | --- |
| 1. frame fit refused at check | **stopped at the box**: the code and the five moved tests written; `frame_fit.rs` written, 3 of 4 green; in stash `cc021-r2-step1-wip` | — | f555c87's values, rebuilt in memory by `frame_fit.rs` (below) |
| 2. the sources laid out inside their frames | closed at cad-core-021 | `332ef8b` | — |
| 3–6 | not started | — | — |
| conformance re-recorded, check-item | not run | — | — |

### Step 1, as far as it went (stash `cc021-r2-step1-wip`)
This stash holds the seven files of `cc021-step1-wip`, which is popped and gone, plus:
- **`crates/cad-engine/src/build.rs`.** A part's own view off its sheet is now refused (`Failure::Check` with the C0089
  problems), after the kernel reports the part's box and before any sheet is written; it no longer warns and exports.
  The part's box is the kernel's fact (cad-asm-005 ruling 3), so the build is the earliest place to rule it. This is the
  part-drawing case of ruling 1.
- **`crates/cad-engine/tests/frame_fit.rs`** (new): f555c87's layout values are put back in memory, and the three
  sheets are tested again as committed.

  | Test | Result |
  | --- | --- |
  | the feed's views at `:at 70 230`: the build refuses `feed-views.front` and `.top`, out of the frame by 11.0 mm each; as committed it builds `built` with no C0089 | green |
  | the headstock's section at `:at 310 70`: the build refuses `bearing-section`, over the title block by 28.0 mm; as committed it builds `built`, clean | green |
  | the lathe as committed: it builds `built` with no C0089 | green |
  | the lathe's bill on the first sheet: `check_design` refuses `parts-list` | **red**: the bare check gives no C0089 |

  The lathe's red goes against my cad-core-021 receipt, which said a table is ruled at the bare check. The 25.3 mm
  refusal I saw then came from the probe's *build*. At the bare check, the bill's rows for the sub-assemblies built
  from their own files are probably not yet known, so the table predicts too small to overrun. I have not confirmed
  this. The fix is for the next session: assert the lathe's refusal in the build, as the feed's and the headstock's are,
  and if the bare check cannot know the bill's rows, have it name the table `Pending` on them.
- **Moved W0001 → C0089, as a refusal:**
  - `housing_drawing.rs`: `a_part_view_over_the_title_block_is_refused_at_build`, with status `Failed` and no export;
  - `assembly_drawing.rs`: `a_view_over_the_title_block_is_refused_at_check`. It now checks for errors, and the build
    is `Failed`, not `Partial`. Its A4 swap is now `replacen(…, 1)`, so the GA's new `bill` sheet stays A3;
  - `turned_lengths.rs:58`: the code changed;
  - `cad-vocab` `properties.rs`: the comment at 202, and `an_assembly_views_frame_fit_is_the_whole_designs_and_the_prefix_property_holds`.
    The whole design is refused by the frame fit alone; the prefix property still leaves it out (cad-asm-007 ruling 2).
    This test is green.
- **Not run:** the three moved kernel tests, clippy and check-step. The cad-board baseline and budget (+3) are not
  written.

## Every layout value moved
None in this run. The values moved in step 2 (`332ef8b`) are listed in `cad-core-021.md`.

## Files
- Committed: this receipt.
- Stashed in `stash@{0}` "cc021-r2-step1-wip: …", 13 files:
  - `crates/cad-board/src/bom.rs`, `drawing.rs` and `lib.rs`;
  - `crates/cad-lower/src/lower.rs`;
  - `crates/cad-vocab/src/check.rs`, `problem.rs` and `pack/drawing.rs`;
  - `crates/cad-engine/src/build.rs`;
  - `crates/cad-engine/tests/frame_fit.rs` (new), `housing_drawing.rs`, `assembly_drawing.rs` and `turned_lengths.rs`;
  - `crates/cad-vocab/tests/properties.rs`.

## Budgets
None moved. cad-board gains three names (`Bom::rows`, `Bom::column_widths`, `TABLE_SCALE`); the baseline and the
budget line go in with step 1's commit.

## Tests
These are runs by name, not a gate.
- `cargo test --profile test-release -p cad-engine --test frame_fit`: 3 passed, 1 failed (the lathe at the bare check),
  in 28 s once compiled.
- `cargo test -p cad-vocab --test properties an_assembly_views_frame_fit`: passed.

## Conformance moves
Not re-recorded. That waits for steps 1–4, with the table extent fact per sheet (ruling 2).

## Gate timings

| Run | Total |
| --- | --- |
| check-step | not run (the box) |
| check-item | not run (the box) |

## Deviations (with reasons)
1. **Stopped at the box, with work in a named stash** (rule 18): `cc021-r2-step1-wip`.
2. **A part's own view is now refused in the build, after the kernel run and before the export.** It is no longer a
   warning there. The part's box exists only once the kernel has reported it, so this is the earliest the rule can
   apply; the ruling's reading for an assembly's view (ruling 1) carries over.
3. **The receipt's name.** It is `-R3`, as the prompt said for a stop, not `-R2`.

## Open questions
1. **The lathe's bill at the bare check.** Should the bare check refuse a table whose rows it can know only from parts
   built from their own files, or name it `Pending` on those rows and leave the refusal to the build's check, as ruling 1
   does for views? I recommend the build's check with `Pending` at the bare check, the same rule as ruling 1, with no
   new prediction. The test then asserts the lathe's refusal in the build.
2. **The prefix property now leaves out a whole-design *refusal*, not just a warning.** cad-asm-007 ruling 2 left out
   "whole-design warnings". The frame fit now makes that an error, held once the design is whole. I recommend extending
   the ruling's exclusion to the frame-fit refusal by name; the stashed test is written that way.

## Where it stopped, for the next session
1. `git stash pop` (`cc021-r2-step1-wip`).
2. In `frame_fit.rs`, assert the lathe's refusal in the build. Check the amount (25.3 mm, or about 54 mm with every
   bill's rows) against what the build reports.
3. Run the moved kernel tests by name, then update the cad-board baseline and budget, run clippy and check-step, and
   commit step 1.
4. Delete `target/cc021/zz_probe_cc021.rs`.
5. Then steps 3–6, conformance `--record` (with the table extent fact), and check-item.
6. **On the box:** run `date` before each long compile. The first compile after the pop rebuilds everything below
   cad-board; build only `test-release`, never debug, which cost this run one cold compile.

## The T6 exit's act list, as it now stands
1. T6.7b to finish: step 1 (stashed, one test to fix), steps 3–6, the conformance re-record, check-item.
2. check-exit green in one run over the complete lathe (`--repeat 3`, the GUI tests, the fuzz tiers, the volume runs).
3. Conformance on 26.3 if it is present; today it is not.
4. The tier-3 and register runs.
5. The owner's hand items:
   - record the GIF (`demos/gif/record.sh`);
   - edit the `<!-- draft -->` sentences, including a one-line gloss of "the DAG / SemOS DSL" on the README's first
     screen;
   - post the forum post;
   - sign, and tag v0.2.0.
6. The owner rules the order of T7 and the Fusion un-park.

## Cleanup
- Removed nothing; nothing new was written outside `target/` or the stash. The test's scratch directories are under
  `target/engine-out/frame-fit/`.
- `target/cc021/` is kept for the next session: the probe, `png.py` and step 2's log.
- `target/` is kept: 609 GB is free.
- No worktree was made, and no database was touched.
- One stash is left on purpose, named above.
