## ID

cad-core-021, answering the T6.7b prompt (the picture, and the lexicon appendix).
- Governing text: `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md` (the T6.7 row's T6.7b paragraph, "Rulings on cad-core-020");
  the V&S "Explicit gaps (Law 8)" rows ruled 2026-10-27 (frame fit, balloon spacing, section hatch).
- Base: main at `f555c87`. Nothing was pushed, signed or tagged. Fusion is untouched. The lexicon is still 80 words,
  and `git diff f555c87 -- 'crates/cad-vocab/src/pack/*.dsl'` is empty. The V&S and `docs/eop` are unchanged. No
  owner commit landed during the session.

**The item stops at the box, inside step 1.** Step 1 (the frame-fit refusal) has been open since about 09:27. At
09:47 it reached 20 minutes, and I stopped. Step 2 (the sources laid out inside their frames) is committed. Step 1's
code is written and works on the three sheets, but it is not committed: it is in a named stash (below). Steps 3–6,
the conformance re-record and check-item have not been run. Your "go" resumes it as `cad-core-021-R2`.

## Done

| Step | State | Commit | Red first on |
| --- | --- | --- | --- |
| 1. frame fit refused at check | **stopped at the box**: the code is written and red on all three sheets as they stood (below); in stash `cc021-step1-wip`; no test committed | — | probe on f555c87's sources: lathe `parts-list`, feed `feed-views.front`/`.top`, headstock `bearing-section` (below) |
| 2. the sources laid out inside their frames | **closed** (committed before step 1: deviation 1) | `332ef8b` | the stashed check: all three sheets refused before the move, clean after |
| 3. sections hatched | not started | — | — |
| 4. re-render; sub-assembly sheets as release artefacts | not started | — | — |
| 5. Appendix F, the lexicon (generated) | not started | — | — |
| 6. the impact map sends `crates/**` to rule 8 | not started | — | — |
| conformance re-recorded, check-item | not run | — | — |

### Step 1, as far as it went (stash `cc021-step1-wip`)
The rule: a view (a section among them) or a bill table whose predicted extent runs out of the sheet's drawing space,
or over its title block, is refused. The refusal is C0089, an error; it replaces W0001, which was a warning from
cad-asm-004 ruling 7. It names the sheet, the item, and by how much in mm (for the frame, the most it runs out; for the
title block, the least move that clears it).

What the code does:
- `cad-board` `drawing.rs`:
  - `off_sheet` returns `(OffSheet, mm)`.
  - New `table_off_sheet(BomTableId)`, and a shared `overruns(size, lo, hi)`.
  - `view_extent` no longer skips a section: a section is drawn square on to its cut and centred where it stands, so
    the box seen along its direction bounds it.
- `cad-board` `bom.rs`: the bill's table layout moves into the board, so the check and the lowering share one rule:
  - `Bom::rows`, `Bom::column_widths`, and `pub const TABLE_SCALE` (0.8), all public;
  - `Bom::drawn_size` (crate-private): a cell pixel is 25.4/96 mm and a row 30 pixels, at the table's scale, the table
    centred on its `:at`.
  - Measured on 1.1.4 from the rendered headstock sheet at 10 px/mm: six rows, 121.8 × 38.0 mm, centred at (119.9,
    45.2) for `:at 120 45`. The columns agree to 0.1 mm with px × 0.2117.
- `cad-lower` `lower.rs`: `bom_cells` takes the board's rows and widths; its own copies of the constants are gone.
- `cad-vocab`:
  - `ProblemKind::OffSheet { sheet, item, over: Vec<(OffSheet, String)> }`, an error.
  - `views_on_their_sheets` adds sections and tables; `views_off_sheet` (a part's views against its built box) adds
    sections.
  - The drawing pack records each `bom-table` (`sheet_tables`).

**The red, on f555c87's sources** (a build, since a view of an assembly is predicted from its parts' boxes, which the
assembly's check has only inside the build, before its own document runs):

| Example | Refusal |
| --- | --- |
| lathe | `parts-list` on `drawing`: out of the frame by 25.3 mm. With the headstock's and the feed's bills nested, which their own refusals had kept out, it is 28 rows and some 54 mm. |
| feed | `feed-views.front` and `feed-views.top` on `drawing`: out of the frame by 11.0 mm each |
| headstock | `bearing-section` on `drawing`: over the title block by 28.0 mm |

**What is left of step 1, for the R2:**
- `crates/cad-engine/tests/frame_fit.rs`: the three refusals on f555c87's layout values (the step 2 values put back
  in memory), and the three sheets clean as committed.
- The tests that pinned W0001 as a warning that still builds move to C0089 as a refusal:
  - `cad-engine` `housing_drawing.rs:173–194`, `assembly_drawing.rs:509–559` and `turned_lengths.rs:58`;
  - `cad-vocab` `properties.rs:202–204` and `630–668`.
- Then the public-API baselines and budget (cad-board +3), clippy, check-step, and the commit.

## Every layout value moved (step 2, `332ef8b`)

| File | Line | Before | After | Why |
| --- | --- | --- | --- | --- |
| `examples/lathe.cad` | the GA's `bom-table` | `drawing bom-table :at 120 mm 45 mm :as parts-list` on the first sheet | `bill bom-table :at 120 mm 180 mm :as parts-list` on a new second sheet | the 28-row bill (about 146 × 178 mm) ran past the first sheet's foot; on the second it spans x 47–193, y 91–269 |
| `examples/lathe.cad` | new | — | `sheet :size A3 :title "Lathe, parts list" :number "LA-ASM-001" :revision "A" :date "2026-10-27" :drawn-by "cad-engine" :as bill` | the GA's second sheet, its title block |
| `examples/lathe.cad` | new | — | `bill export :as dxf :to lathe-bill.dxf` | the second sheet written, as the first is |
| `examples/lathe.cad` | the drawing's comment | "on one A3 sheet … the bill as a table" | "on an A3 sheet … the bill as a table on a second A3 sheet of the GA" | says what the source now does |
| `examples/feed.cad` | `feed-views` | `:at 70 mm 230 mm` | `:at 85 mm 230 mm` | the front and top views ran 11.0 past the frame's left edge |
| `examples/headstock.cad` | `headstock-views` | `:at 120 mm 175 mm` | `:at 120 mm 195 mm` | room for the section below the right view |
| `examples/headstock.cad` | `bearing-section` | `:at 310 mm 70 mm` | `:at 310 mm 100 mm` | it lay 28.0 over the title block; at 100 it clears it and the right view |

All three build `built` with the stashed check, with no problem.

## Files
- Committed: `examples/lathe.cad`, `examples/feed.cad`, `examples/headstock.cad` (`332ef8b`); this receipt.
- Stashed, `stash@{0}` "cc021-step1-wip: frame-fit check, refusal C0089 …":
  - `crates/cad-board/src/bom.rs`, `drawing.rs`, `lib.rs`;
  - `crates/cad-lower/src/lower.rs`;
  - `crates/cad-vocab/src/check.rs`, `problem.rs`, `pack/drawing.rs`.
  - 7 files, +209 −112.

## Budgets
None moved yet. The stash adds three names to cad-board's surface (`Bom::rows`, `Bom::column_widths`,
`TABLE_SCALE`); the baseline and the budget line go with step 1's commit.

## Tests
- Step 2's check-step: green, 260 s. Ten cad-engine kernel test files were reached by the three examples (227 s, a
  cold store for the moved layouts) and one cad-mcp test file.
- No new test is committed. Step 1's test is the R2's first act.

## Conformance moves
Not re-recorded. Step 2 moves the three examples' sheet facts:
- the lathe gains a sheet and an export;
- the views and the section stand where they were moved to.

The re-record, with the moved facts listed, goes with the R2 after step 4.

## Gate timings

| Run | Total |
| --- | --- |
| check-step, step 2 (the check stashed) | 260 s |
| check-item | not run (the box) |

## Deviations (with reasons)
1. **Step 2 is committed before step 1.** The check reds the three examples as they stand. Committed first, it would
   leave every test that builds them red, and the rule is to commit nothing red. So the sources moved first, gated
   with the check set aside in a named stash, and the check's red is shown on f555c87's values. That red was seen
   before the move, with the check in the tree: all three refused, then all three clean.
2. **The frame fit is ruled inside the build's check, not by the bare `check` tool, for a view of an assembly.** A
   made part's box is the kernel's fact (cad-asm-005 ruling 3); before its parts are built, the board predicts no
   extent for an assembly's view (Law 14). The assembly's own check inside the build has the boxes, and refuses
   there, before its document runs or anything is drawn. A bill table, and a view of a tbd envelope, are ruled at the
   bare check too.
3. **Stopped at the box, with work in a named stash** (AGENTS rule 18): `cc021-step1-wip`, the seven files above.

## Open questions
1. **The reading in deviation 2.** The check that refuses a view off its sheet runs inside the build, before the
   assembly's document runs. Is that "at check" as ruled, or should the bare check predict a made part's box from its
   own source (its pads' footprints)? I recommend the build's check, which needs no new prediction. The bare check
   names the view as `Pending` on the parts' boxes; that is a T7 row if wanted.
2. **The table's layout constants now live in the board** (25.4/96 mm a cell pixel, 30-pixel rows, measured on 1.1.4).
   Should a FreeCAD that changes the spreadsheet view's units be caught by conformance (a moved table extent fact), or
   by the substrate probe? I recommend conformance: a table extent fact per sheet, recorded with the rest.

## Where it stopped, for the next session
1. `git stash pop` (`cc021-step1-wip`).
2. Write `crates/cad-engine/tests/frame_fit.rs` and move the W0001 tests (the list in step 1).
3. Update the cad-board baseline and budget, run clippy and check-step, and commit step 1.
4. Then steps 3–6, conformance `--record`, check-item.
5. The probe used for the red is `target/cc021/zz_probe_cc021.rs`; delete it after step 1 lands.

## The T6 exit's act list, as it now stands
1. T6.7b to finish: steps 1 (stashed), 3, 4, 5 and 6, the conformance re-record, check-item.
2. check-exit green in one run over the complete lathe (`--repeat 3`, the GUI tests, the fuzz tiers, the volume
   runs).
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
- Removed my two 10 px/mm renders under `target/cc021/` (about 4 MB).
- Kept `target/cc021/`: the probe, the PNG line finder `png.py`, and step 2's check-step log, for the R2.
- Nothing was written outside `target/`. No worktree was made, and no database was touched.
- `target/` is kept: more than 200 GB is free.
- One stash is left on purpose, named above.
