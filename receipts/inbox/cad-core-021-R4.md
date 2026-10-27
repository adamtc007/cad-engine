## ID

cad-core-021-R4: the receipt for the "go" after `cad-core-021-R3` (T6.7b, the picture and the lexicon appendix).
- Governing text: `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, "Rulings on cad-core-021" (OQ1: the build's check; OQ2:
  conformance, a table extent fact per sheet); the T6.7b prompt's steps; the V&S Law 8 rows of 2026-10-27.
- Base: main at `2e87266`. Nothing was pushed, signed or tagged. Fusion is untouched. The lexicon is still 80 words;
  no `.dsl` pack was edited. `AGENTS.md` and `docs/eop/*` are unchanged except the generated Appendix F block (step 5).
  No owner commit landed during the session.
- A ruling taken in the session: the owner chose to move `examples/cube-drawing.cad`'s layout (below), outside the
  three files the prompt named.

**Steps 1, 2, 4, 5 and 6 are closed; step 3, the hatch, is open.** On 1.1.4, no single property in the lowering of
`section-view` hatches a section under the GUI's renderer (step 3 below), so I stopped that step with the findings and
did 4, 5 and 6, which do not depend on it. Conformance is re-recorded with the table extent fact, and check-item is
green, once, in 76 s.

## Done

| Step | Rule | State | Commit | Red first on |
| --- | --- | --- | --- | --- |
| 1. frame fit refused at check | a sheet's views, sections and bill tables lie inside its frame, clear of its title block, or C0089 refuses naming the sheet, the item and by how much | closed | `fc6d95d` | `frame_fit.rs` on f555c87's values: the lathe's bill, the feed's views, the headstock's section |
| 2. the sources laid out inside their frames | the least move that clears, as a draughtsman would | closed at cad-core-021 | `332ef8b` | the stashed check |
| 3. sections hatched | one property in the lowering of `section-view` | **open**: no such property on 1.1.4 (below) | — | the feed's screw section renders solid blue (seen) |
| 4. re-render; sub-assembly sheets as release artefacts | the README's picture is the GA as `cad-mcp render` draws it | closed | `f158866`, `cfb5f54` | (a picture: the bill over the front view, before) |
| 5. Appendix F, the lexicon (generated) | one row a word, regenerated in place, `--check` in check-item | closed | `ddcbf6f` | `owner_text`: no Appendix F |
| 6. the impact map sends `crates/**` to rule 8 | any crate source touched runs `cad-freecad --test rule8` | closed | `fbe0649` | `impact.py --self-test`: 4 cases red |
| the table extent fact (ruling 2) | the kernel's drawn table held to the board's predicted size, recorded per sheet | closed | `ce604fa` | `frame_fit.rs`: no `tables` |
| conformance re-recorded | the moved facts listed below | closed | `761d573` | — |
| check-item | once, green | 76 s | — | — |

### Step 1: the frame fit (`fc6d95d`)
- **Where it is ruled.** A view of an assembly is ruled in the build's check, where its parts' boxes are known (ruling
  1); so is a bill table whose rows come from its parts' own files: the lathe's bill gives no refusal at the bare
  check, because the sub-assemblies' rows are not known there. A part's own view is ruled after its kernel run and
  before any sheet is written (`build.rs`: `Failure::Check` with the C0089 problems; before, a warning and the export
  went ahead).
- **Red, on f555c87's values** (rebuilt in memory by `crates/cad-engine/tests/frame_fit.rs`):

  | Example | Refusal |
  | --- | --- |
  | lathe | `parts-list` on the sheet `drawing`: out of the frame by 50.7 mm (all 28 rows) |
  | feed | `feed-views.front` and `feed-views.top`: out of the frame by 11.0 mm each |
  | headstock | `bearing-section`: over the title block by 28.0 mm |

  Green: all three as committed build `built` with no C0089.
- **The tests that pinned W0001 as a warning now pin C0089 as a refusal:**
  - `housing_drawing.rs`: `…_is_refused_at_build`; the build is `Failed`, with no export;
  - `assembly_drawing.rs`: `…_is_refused_at_check`; the build is `Failed`. Its A4 swap is now `replacen(…, 1)`, so the
    GA's new `bill` sheet stays A3;
  - `turned_lengths.rs`;
  - `cad-vocab` `properties.rs`: the prefix property leaves out the whole design's frame fit (open question 2).
- **Two more red, found by check-step:**
  - `examples/cube-drawing.cad`: its top view ran 10.0 mm out of the frame. You chose to move it (below).
  - `owner_text.missing` still listed the corner row, which the V&S has stated since f555c87. I took the line out;
    step 2's check-step never ran cad-vocab, so it showed only now.

## Every layout value moved

| File | Before | After | Why | Commit |
| --- | --- | --- | --- | --- |
| `examples/lathe.cad` | `drawing bom-table :at 120 mm 45 mm :as parts-list` | `bill bom-table :at 120 mm 180 mm :as parts-list`, on a new second sheet | the bill ran 50.7 mm out of the first sheet's frame | `332ef8b` |
| `examples/lathe.cad` | — | `sheet :size A3 :title "Lathe, parts list" :number "LA-ASM-001" … :as bill` | the GA's second sheet | `332ef8b` |
| `examples/lathe.cad` | — | `bill export :as dxf :to lathe-bill.dxf` | the second sheet written | `332ef8b` |
| `examples/lathe.cad` | comment: on one A3 sheet | comment: the bill on a second A3 sheet of the GA | says what the source does | `332ef8b` |
| `examples/feed.cad` | `feed-views :at 70 mm 230 mm` | `:at 85 mm 230 mm` | 11.0 past the frame's left edge | `332ef8b` |
| `examples/headstock.cad` | `headstock-views :at 120 mm 175 mm` | `:at 120 mm 195 mm` | room for the section | `332ef8b` |
| `examples/headstock.cad` | `bearing-section :at 310 mm 70 mm` | `:at 310 mm 100 mm` | 28.0 over the title block | `332ef8b` |
| `examples/cube-drawing.cad` | `cube-views :at 80 mm 120 mm` | `:at 80 mm 110 mm` | the top view 10.0 out of the frame; your choice in session | `fc6d95d` |
| `crates/cad-freecad/tests/render.rs` (its copy of the cube) | `:at 80 mm 120 mm` | `:at 80 mm 110 mm` | the same source | `fc6d95d` |
| `crates/cad-engine/tests/cube_drawing.rs` (the 60 mm variant) | the cube's `:at` | `:at 80 mm 90 mm` | at 110 a 60 mm cube's top view reaches 215 of 200 | `fc6d95d` |

## Step 3: the hatch, and the Appendix A line
The feed's screw section, rendered as committed, is a solid blue (`#000fff`) face under faint hatch lines. Headless
FreeCAD saves the section with `CutSurfaceDisplay = SvgHatch`, `FileHatchPattern = …/simple.svg`, `HatchScale 1.0`. The
render reopens that saved document under the GUI, so a section's colours are the view provider's defaults when the
page opens, never the emitted script's.

What I tried, each on a render of the feed:

| Tried | Where | Result |
| --- | --- | --- |
| `CutSurfaceDisplay = 'PatHatch'` | App (the lowering) | solid blue, no lines |
| `FileHatchPattern` = `hatch45L.svg` | App (the lowering) | the same blue |
| `CutSurfaceColor` white | App | refused: not an App property |
| `ViewObject.HatchColor` black | GUI, at render | the lines turn black; the ground stays blue |
| `ViewObject.CutSurfaceColor` white | GUI, at render | no change |
| `ViewObject.FaceColor` red | GUI, at render | the uncut faces turn red; the cut face stays blue |
| `ViewObject.HatchCutSurface = True` | GUI, at render | no change |
| `CutSurfaceDisplay = 'Color'` with `CutSurfaceColor` red | both | a red solid fill: the colour is obeyed, but there is no hatch |
| TechDraw's `Hatch`, `GeomHatch` and `CutSurfaceColor` pinned in `substrate/headless-user.cfg` | settings | no change |

Under the GUI the view provider reads `HatchColor` and `GeomHatchColor` as (0, 1, 0, 0), FreeCAD's fallback when no
preference is set; our pinned settings set none. Every experiment is reverted (`emit.rs` and the settings file are as
at HEAD).

**The Appendix A line, for you.** The part of Appendix A that names `CutSurfaceDisplay` is the hand-written table
(V&S line 521, `TechDraw_SectionView`), not the generated substrate map (line 592 lists the task panel's journal and
does not name it). So I report it rather than edit it: line 521 names `CutSurfaceDisplay`, but on 1.1.4 that property
alone does not hatch under the GUI's renderer. The Law 8 row at line 550 ("the lowering sets no hatch … one hatch
property in the lowering") needs your reading; see open question 1.

## Step 4: what a stranger sees at README width
At about 800 px:
- **The GA (`ga.svg`):** the three views at 1:5 read clearly, with the bill off the sheet now. The title block is
  legible. Balloons 7 and 2 touch, beside the pulleys at the headstock's end: that is the balloon-spacing row, not in
  this item. The README's image link opens `ga.pdf`. The alt text now says the bill is on the second sheet (`cfb5f54`).
- **`ga-bill.svg`:** one table of 28 rows inside the frame, but at README width its text is too small to read; the PDF
  reads well.
- Both sheets carry `LA-ASM-001`, and neither shows a sheet number ("Sheet:" is blank), so a stranger cannot tell
  sheet 1 of 2 from sheet 2. `sheet` takes no sheet number: open question 3.
- **The five sub-assembly sheets** are out of the repository (`git rm demos/lathe/sheets`). `scripts/release.sh` draws
  them as SVG and PDF into the staged `demos/lathe/sheets/` with the staged binary; not run this session (release is
  the owner's).
- **README edits:**
  - the lathe's and the headstock's READMEs: the "what is wrong" notes are gone for the bill over the front view, the
    feed's left edge and the headstock's section; the touching balloons stay;
  - "ten" sheets is "eleven" in the README, `RELEASES.md` and `forum-post.md`.

## Step 5: Appendix F
- The table is generated: `crates/cad-vocab/examples/lexicon_appendix.rs` prints one row a word (word, pack,
  signature, gloss, example) from `Lexicon::base().vocabulary(None)`, 80 rows.
- `scripts/lexicon-appendix.py [--check]` splices it between its markers. The first run wrote the heading
  `# Appendix F — Lexicon (generated)` after Appendix B; that heading and the block are the only V&S change.
- `check-item` runs the `--check` beside euler-catalogue.
- The owner-text ratchet now reads the words from Appendix F and the joint rows from "Joints by mate pair".
  `owner_text.missing` is down to its comment header: no item missing, as expected.

## Step 6 and the table extent fact
- **Step 6:** `reach()` adds `cad-freecad`'s `rule8` test whenever a touched path is under `crates/`. Four new
  `--self-test` cases cover it; the cad-fusion, board-core and test-file cases now expect the scan.
- **The table extent fact (ruling 2):** the emitter reports each table's cells (`table.<k>.cells`: the `<rect` tags of
  `DrawViewSpreadsheet.Symbol`, transported as they are). The build reads their extent in pixels, at 96 to the inch and
  the table's scale, and holds it to `Board::table_extent` (the frame fit's prediction) within 0.1 mm, or fails naming
  the table. It is exposed as `AssemblyFacts::tables` (`TableFacts`) and recorded in conformance as
  `table.<sheet>.<table>.extent`.
- The headstock's six rows are drawn 121.92 × 38.10 mm, the board's prediction exactly. cad-core-021's 121.8 × 38.0
  was read off a 10 px/mm raster; the comment in `bom.rs` now gives the read-back.

## Files
- **Step 1:**
  - `crates/cad-board/src/{bom,drawing,lib}.rs`, `crates/cad-lower/src/lower.rs`;
  - `crates/cad-vocab/src/{check,problem}.rs`, `pack/drawing.rs`;
  - `crates/cad-engine/src/build.rs`;
  - tests: `crates/cad-engine/tests/{frame_fit (new),housing_drawing,assembly_drawing,turned_lengths,cube_drawing}.rs`,
    `impact.toml`, `crates/cad-vocab/tests/{properties.rs,owner_text.missing}`, `crates/cad-freecad/tests/render.rs`;
  - `examples/cube-drawing.cad`;
  - `public-api/{budgets.txt,cad-board.txt,cad-vocab.txt}`.
- **Step 6:** `scripts/impact.py`.
- **Step 5:** `crates/cad-vocab/examples/lexicon_appendix.rs` (new), `scripts/lexicon-appendix.py` (new),
  `scripts/check-item.sh`, `crates/cad-vocab/tests/owner_text.{rs,missing}`, the V&S (the generated Appendix F only).
- **Step 4:**
  - `demos/lathe/ga.{svg,pdf}`, `demos/lathe/ga-bill.{svg,pdf}` (new);
  - `demos/lathe/sheets/*` removed;
  - `scripts/release.sh`, `README.md`, `RELEASES.md`;
  - `demos/lathe/README.md`, `demos/headstock/README.md`, `demos/lathe/forum-post.md`.
- **The table extent fact:**
  - `crates/cad-board/src/{bom,drawing}.rs`;
  - `crates/cad-engine/src/{assembly,conformance,lib,outcome}.rs`, `tests/frame_fit.rs`;
  - `crates/cad-freecad/src/emit.rs`, `tests/golden/plate.py`, `tests/properties.rs` (its copy of the report);
  - `public-api/{budgets.txt,cad-board.txt,cad-engine.txt}`.
- **Conformance:** `conformance/1.1.4.facts`. Then this receipt.

## Budgets

| Crate | Before | After | Reason |
| --- | --- | --- | --- |
| cad-board | 335 | 339 | `Bom::rows`, `Bom::column_widths`, `Board::table_off_sheet` (step 1); `Board::table_extent` (ruling 2). `TABLE_SCALE` is a const, not counted |
| cad-engine | 63 | 63 | `TableFacts` and `AssemblyFacts::tables`: a `*Facts` record and a field, no function |
| cad-vocab | 81 | 81 | `ProblemKind::OffSheet`'s fields (`sheet`, `item`, `over`), no function |

Clusters: no module passed 12 names.

## Tests
- New: `crates/cad-engine/tests/frame_fit.rs`, four tests: three refusals and the three clean builds, the lathe built
  clean, and the headstock's table extent.
- Moved: the five W0001 tests, now C0089.
- New `impact.py --self-test` cases: 5.
- Changed: the emitter's golden (`plate.py`, the report's two lines) and the law-3 property's copy of the report.
- check-item (all of the above, debug-free, in the one profile): green.

## Conformance moves (`761d573`, 5417 facts, 0 differ at check-item)
- **Moved by the layouts:**
  - `cube-drawing`: `export.cube-drawing.dxf`, `fcstd.Document.xml`;
  - `feed`: `export.feed.dxf`, `fcstd.Assembly.FCStd.Document.xml`;
  - `headstock`: `export.headstock.dxf`, `fcstd.Assembly.FCStd.Document.xml`;
  - `lathe`: `fcstd.Assembly.FCStd.Document.xml`; new `export.lathe-bill.dxf` and
    `fcstd.Assembly.FCStd.A3_Landscape_ISO5457_minimal1.svg` (the second sheet's template).
  - `lathe`'s `export.lathe.dxf` did not move: TechDraw's DXF writes no table, so the first sheet's DXF never held the
    bill.
- **New, the table extent fact per sheet** (`table.<sheet>.<table>.extent`, mm):

  | Example | Sheet | Extent |
  | --- | --- | --- |
  | carriage | drawing | 138.8533, 25.4000 |
  | drive | drawing | 118.5333, 38.1000 |
  | feed | drawing | 132.0800, 25.4000 |
  | headstock | drawing | 121.9200, 38.1000 |
  | lathe | bill | 145.6267, 171.4500 |
  | motor | drawing | 111.7600, 19.0500 |
  | spindle-in-shell | drawing | 115.1467, 19.0500 |
  | tailstock | drawing | 121.9200, 31.7500 |

- `demos/figures.py --write` ran with the record and changed no README figure.

## Gate timings

| Run | Total |
| --- | --- |
| check-step, step 1 (red: owner_text) | 18 s |
| check-step, step 1 (red: cube_drawing) | 84 s |
| check-step, step 1 | 306 s |
| check-step, step 6 | 8 s |
| check-step, step 5 | 77 s |
| check-step, step 4 | 6 s |
| check-step, the table extent (red: the emitter's golden) | 348 s |
| check-step, the table extent (red: the law-3 property's copy) | 45 s |
| check-step, the table extent | 56 s |
| conformance `--record` | 68 s |
| **check-item** | **76 s**: impact map 1, check-all 62 (workspace tests 45, cad-mcp unstored 11, ratchet 5, clippy 1), conformance 6, demos 2, substrate-map 1, euler-catalogue 2, lexicon-appendix 2, owner-text 0, register-test 0 |
| check-step, the README's alt text (after check-item) | 5 s |

## Deviations (with reasons)
1. **Step 3 is left open, and steps 4–6 ran before it.** The step as written ("one property in the lowering") does not
   hold on 1.1.4: the cut face's ground is a GUI-side default that no App property reaches (the table above). Step 4
   does not depend on it: neither GA sheet has a section, and the sub-assembly sheets, the ones with sections, are now
   drawn at release.
2. **`examples/cube-drawing.cad` moved**, outside the three files the prompt named. You chose it in session; listed
   above.
3. **A part's own view is refused after its kernel run, before the export**, not at the bare check: its box is the
   kernel's fact (cad-asm-005 ruling 3), so this is the earliest the rule can be applied. Ruling 1 for an assembly's
   views, carried to a part's.
4. **The lathe's bill is refused in the build's check, not the bare check** (as R3 found): its rows are its parts' own.
   The bare check says nothing about it yet: it does not name the table `Pending` on those rows (open question 4).
5. **`owner_text.missing`'s corner row came out in step 1**, not step 5: check-step went red on it the first time
   cad-vocab ran.
6. **The table extent fact is a build check as well as a conformance fact.** The ruling asked for the fact; holding the
   kernel's table to the board's prediction is the Law 13 form of it, and a mismatch fails the build naming the table.
7. **One gate run after check-item:** a README alt-text fix (`cfb5f54`), doc only, check-step 5 s.
8. **A commit message corrected:** `761d573` said "ten tables"; it is eight. I amended my own unpushed commit, message
   only.

## Open questions
1. **The hatch (step 3).** Three ways, I recommend (a):
   - (a) The GUI renderer's script sets each section's view provider (hatch colour and ground) after opening the
     document. That is `render_to_python` in cad-freecad, not the lowering, and it needs the blue ground's source found
     first.
   - (b) Pin TechDraw's colour preferences in `substrate/headless-user.cfg`. This didn't move the blue in my run, but I
     did not confirm the GUI run reads that file.
   - (c) Leave the section solid and say so (a Law 8 note on the row).

   The V&S row at line 550 and Appendix A line 521 are yours to restate.
2. **The prefix property now leaves out a whole-design refusal.** cad-asm-007 ruling 2 left out "whole-design
   warnings"; the frame fit is now an error, held once the design is whole. I recommend extending the exclusion to the
   frame fit by name, as the test is written.
3. **A sheet number for a GA of two sheets.** `sheet` has no `:sheet 1 of 2`, and both sheets carry `LA-ASM-001`. I
   recommend a T7 row: the title block's "Sheet" field, filled from the order the sheets are written.
4. **The bare check and a bill whose rows are its parts'.** I recommend naming it `Pending` on the parts' rows at the
   bare check, as ruling 1 does for views. That is a T7 row, not now.

## The T6 exit's act list, as it now stands
1. T6.7b: step 3 (the hatch), after open question 1 is ruled.
2. check-exit green in one run over the complete lathe (`--repeat 3`, the GUI tests, the fuzz tiers, the volume runs).
3. Conformance on 26.3 if present; today it is not.
4. The tier-3 and register runs.
5. **The owner's hand items:**
   - record the GIF (`demos/gif/record.sh`);
   - edit the `<!-- draft -->` sentences, including the one-line gloss of "the DAG / SemOS DSL" on the README's first
     screen;
   - restate the section-hatch Law 8 row and Appendix A line 521 once the hatch is ruled;
   - run `scripts/release.sh`, which now draws the sub-assembly sheets;
   - post the forum post;
   - sign, and tag v0.2.0.
6. The owner rules the order of T7 and the Fusion un-park.

## Cleanup
- Removed `target/cc021/` (the probe, the PNG helper, the logs and my renders, 1.7 MB) and the render experiments'
  outputs. `emit.rs` and `substrate/headless-user.cfg` are as at HEAD.
- No stash is left: `cc021-r2-step1-wip` was popped and committed.
- `target/` is kept: 608 GB is free.
- No worktree was made, and no database was touched.
