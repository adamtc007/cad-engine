## ID

cad-core-029-R5 — **T7.5, the machine whole**, the redo from the R4 STOP (EOP-DISPATCH-CAD-T7 v0.1, the T7.5 row; "Rulings on cad-core-029-R4" OQ1–OQ4; standing rulings 1–7).
- Branch `main`, from `227275e`. Not pushed, signed or tagged. Fusion is parked.
- **Everything ruled landed:**
  - both step-4 mark faults fixed (OQ2);
  - the two T6 feed bores run past their faces (OQ3);
  - the balloon crowding (OQ4);
  - `options-table`, filled at render (OQ1);
  - the three GAs re-rendered with their tables, and ten marked sheets re-rendered and looked at.
- **T7.5 closes on this receipt.** T7.5b, the gearbox, is next.
- The lexicon goes **87 → 88**.
- check-item: **green on its first run, 114 s.** Conformance: 0 facts differ in T6 (48 examples) and in the toolroom corpus (40).

## Done

| Commit | What landed | Red, then green |
|---|---|---|
| `9c1dc9f` | **The two step-4 faults** (OQ2). Every mark is now held on its page. **The balloon crowding** (OQ4). Details below. | **Faults, red:** `marks.rs` (cad-engine): `ground_a.X` was 175, not 90; the note was not at its start; an off-page note did not fail the build. **Green:** with the fix. **Crowding, red:** `toolroom::the_gas_bubbles_stand_clear_of_each_other`: on the Huron GA, the bed's and the saddle's bubbles stood 6.4 mm apart. **Green:** with the spreading. |
| `af8b442` | **The T6 feed bores** (OQ3, named). In `feed-bearing-block.cad` and `feed-half-nut.cad`, each bore's section now runs from x −1 to 41 (it was 0 to 40, flush with both end faces). The solid is the same; the kernel's faces are not flush any more. | `register_a`: both blocks check clean again, with no W0006. REG-A1's source edits follow the new section. |
| `7b59ad1` | **`options-table`**, landed as proposed (OQ1 (a)). The op and the pack entry are in one commit. Details below. | **Red:** the plain build's table (the names and dashes). **Green:** `tests/options_table.rs`: every configuration's page carries all six rows, each TCP and mass as that configuration's own build reports it, and the Huron's least margin. Also cad-vocab `marks.rs`: refused without a variant, a mark with one. |
| `b88fa50` | **The sheet set, rendered and looked at.** Details below. | Rendered and looked at; the check-item test run covers the moved notes' sources. |
| `39fb3a1` | Conformance re-recorded, both corpora (under Tests). | — |

**The finish symbol (OQ2).** I probed first. It is not a TechDraw trap: the GUI does draw a `DrawViewSymbol`. It was drawn **off the page**.
- `on_sheet` added the views' projection group to a view's place once for each name in the view's `InList`, and a group's item names its group twice.
- On TL-BS-001 that put the symbols at X 230 and Y 245 and 300, on an A4 page.
- It now adds the group once, by name.

**The note (OQ2).** A note is now placed from its first line's start, as the gloss says.
- The kernel centres an annotation on its X, so the emitter moves it right by half its width.
- The width is 0.58 of the text size per character (osifont), measured off the rendered note.
- The mark report gives the place back as the source wrote it.

**Every mark held on its page.** The mark report now says whether each mark lies on its page, and a mark that does not is a failure of the build (Law 6). Before this, the read-back held a finish's state and nothing else, which is how the off-page symbol passed. The check found one more fault on its first run: the made GA's stiffness note at x 300 runs off the A3 once it starts there, so I moved it to x 20.

**The balloon crowding (OQ4).** A bubble within 15 mm on the sheet of a bubble placed before it in the same view (source order) moves up the view by 15 mm until it is clear. Its tip stays on its instance's edge. This is `clear_of` in the drawing pack.

**`options-table`:**
- **The word:** `( sheet -- )`, `:at`, `:labels`, op `drawing-options-table`.
- **On the board:** a mark of the sheet, `MarkKind::Options`, like a note. A design with no `variant` has no configurations to table, and the word is refused there by name (C0094).
- **Lowered** as `PageOptions` and drawn as the bill's table is (a sheet of cells and TechDraw's spreadsheet view) by cad-lower's `options_table(o, rows)`.
- **The rows:** a header, then one row per configuration: its name, its TCP (the `tcp` frame's origin), its whole mass, and its least support margin with the instance and the position.
- **Where the rows come from:** the engine (`crates/cad-engine/src/options.rs`), threaded to each variant's lowering through `Within`, which carries the budget and the rows.
  - A build alone has no facts of the other configurations, so it draws the names and dashes.
  - `export` of a design with an options table builds the design first (its runs are store hits) and then fills every configuration's page from every configuration's facts.
  - Only the exporting build's script changes.
- **On the made GA (TL-GA-001):** revision A, "(skeleton)" dropped, the table at 300 mm 230 mm.

**The sheets (`b88fa50`):**
- **The three GAs:** `ga-huron`, `ga-two-plane` and `ga-direct-mount`, one per structural mode, now from the made file.
  - Each carries the six configurations' table: the Huron's least margin is −63.1 mm at 90°, the large-wheel grinder's −76.0, two-plane's −49.8 on the swivel, and direct-mount's +20.1 on Z2.
  - Each is inside its frame, and the bubbles stand clear of each other.
  - The die-head and grinder pages the render also writes are not kept, because the table carries those configurations.
- **The marked sheets:** bed, flush-table, headstock, huron-base, powered-carrier, rear-carriage and spindle; Radford holder and QSM housing (new to `sheets/`); and the Babbitt shell. Each draws its finish symbols, and each note starts at its `:at`.
- **Notes moved after looking:** three notes overlapped the title block's top strip or the carrier's bill. I moved them in their sources and re-rendered those three sheets:
  - the shell's two notes, to y 75 and 67;
  - the Huron base's clamp note, to y 70;
  - the carrier's CoG note, to y 275.

## Files

- `crates/cad-freecad/src/emit.rs`: `on_sheet`, the note's offset, `NOTE_ADVANCE`, the mark report's place and page fit. `crates/cad-freecad/tests/emit.rs`: the new `Drawing` field.
- `crates/cad-engine/src/`:
  - `build.rs`: the page read-back, the rows threaded, `build_in_with_options`;
  - `assembly.rs`: `Within`, the table filled after lowering;
  - `deliver.rs`: `export` builds first when the design has an options table;
  - `options.rs` (new): the rows from an outcome;
  - `lib.rs`.
- `crates/cad-engine/tests/`: `marks.rs`, `toolroom.rs` (the crowding test, the shell's two notes), `options_table.rs` (new), `impact.toml`.
- `crates/cad-vocab/src/`: `pack/drawing.rs` (`clear_of`, `BUBBLE_CLEAR`, the options table's check), `pack/drawing.dsl` (the entry), `lexicon.rs`, `pack.rs`, `check.rs`.
- `crates/cad-vocab/tests/`: `marks.rs`, `register_a.rs`.
- `crates/cad-board/src/mark.rs`: `MarkKind::Options`.
- `crates/cad-lower/src/`: `model.rs` (`PageOptions`, `Drawing::options`), `lower.rs` (`options_table`), `lib.rs`.
- `crates/cad-mcp/tests/stdio.rs`: 88 words served, 89 with a file's definition.
- `examples/feed-bearing-block.cad` and `examples/feed-half-nut.cad`: the T6 change, named.
- `examples/toolroom-lathe/`:
  - `toolroom-lathe-made.cad`: the table, the title, the stiffness note;
  - `babbitt-shell.cad`, `huron-base.cad`, `powered-carrier.cad`: the notes;
  - `PROPOSED-options-table.dsl`: marked LANDED;
  - `sheets/`: the GAs and the marked sheets.
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendices F and G regenerated in place (rule 13).
- `public-api/{cad-board,cad-lower}.txt`; `budgets.txt`: cad-lower 7 → 8.
- `conformance/1.1.4.facts` and `conformance/1.1.4.toolroom.facts`.

## Tests

- **New:**
  - `marks::a_mark_off_its_page_fails_the_build`;
  - in `a_finish_a_datum_and_a_note_are_drawn_and_read_back`: the finish at (90, 92.5) and the note's X at its start plus half its width;
  - `toolroom::the_gas_bubbles_stand_clear_of_each_other`: every structure variant, every pair in a view at least 15 mm apart on the sheet, every tip on an edge;
  - `options_table::the_gas_options_table_is_every_configurations_facts` (kernel);
  - cad-vocab `marks::an_options_table_needs_a_design_of_alternatives`.
- **Changed:**
  - `register_a`: is clean again, and its source edits follow the new sections;
  - the shell's toolroom test: its two notes;
  - cad-mcp: 88/89 words;
  - the pack and lexicon counts: 88.
- **check-step, the drawing step:** green at 78 s after three red runs.
  - The first two were mine: the new crowding test built into the structure test's own output directory, and each test deletes that directory before it builds, so each kernel run lost its files ("FreeCAD run did not complete").
  - The third run was green. The fix was a directory of its own.
- **check-step, the other steps:** feed 236 s; options table 472 s, after one clippy refusal (an eighth argument, now `Within`) and one test literal missing the new field.
- **The note moves were not run by check-step.** I committed them with the sheets. check-step on a clean tree runs nothing, and check-item's full test run covers them (Deviation 2).
- **Conformance re-recorded, only document hashes moved:**
  - **T6, named:** `feed-bearing-block` and `feed-half-nut` (11 facts each), `feed` (23) and `lathe` (1). No volume, count or mobility moved; T6 otherwise none.
  - **Toolroom:** 78 facts, every sheet with a mark and every configuration's document. No mass, margin, mobility or interference moved.
- **check-item:** green on its first run, **114 s**.

## Exit facts of standing ruling 5

- **Packs, this item:** `git diff 227275e -- 'crates/cad-vocab/src/pack/*.dsl'` adds the one entry in `drawing.dsl` (13 lines). No other signature changed.
- **The one signature relaxation of T7** is unchanged (`place :at` optional, T7.3).
- **T6 `.cad` files:** two, named and ruled: `feed-bearing-block.cad` and `feed-half-nut.cad`. Their sections changed and no word did. **T6 facts:** hashes only, in those two and the two assemblies that hold them.
- **Lexicon:** 88. `options-table` is one pack's (`drawing`), and the one-pack test holds.

## Appendix G as it now stands

88 words, 4,235 uses, 192 mates. The eight pairs the joint reader joins all have a mate. The uses fell by 16 because the feed bores' `origin` became `-1 mm 0 mm at`, among other small source edits.

The untested moves are 19:
- **18 words under three uses:**
  - **no uses:** `blank`, `fuse`, `cut`, `common`, `up-to`, `axis-through`, `ridges-of`, `smallest`, `from`, `fillet-of`, `cylinders`, `view`;
  - **one use:** `relief`, `arc`, `horizontal`, `between`, and `options-table` (new; the made GA is its one use);
  - **two uses:** `linear`.
- **One optional slot never used:** `sheet :material`.

The list grew by one, and only with a new word. Every move on R4's list is still on it.

## Deviations (with reasons)

1. **The options table's frame fit is not checked at check.** Its rows are the engine's, so the checker does not know its size. It was looked at on the render, inside its frame on all three GAs. Its cells are held by the kernel test, not read back by the build.
2. **The note moves went in with the sheets' commit, not behind a check-step of their own.** check-step tests only the working tree's changes, and I committed the sheets before running it, so it found nothing to run. check-item's full test run is green over them.
3. **A note's width is an estimate:** 0.58 of the text size per character, osifont, measured off one rendered note. It is a substrate figure, so it lives in cad-freecad (Law 13). A different font would move it.
4. **The GAs are now the made file's (TL-GA-001); the bills are still the structure's** (`ga-bill-*`, TL-GA-000 2 of 2). The made file has no bill sheet. The structure's GAs over envelopes have no TCP, so the options table could only stand on the made GA.

## Findings (a finding does not change the plan)

1. **The step-4 finish fault was one helper, not the substrate.** No Appendix A trap is needed.
2. **Two tests that build into one output directory collide.** Each deletes the directory before it builds. Every toolroom test now has a directory of its own (checked: no two share one).
3. **Marks still overlap their own view's lines, or each other, where the source's `:at` puts them.** On the made GA, datum A sits under datum B's frame and the ground symbol, all within 40 mm. On most component sheets the datum frame crosses its face's edge. This is as ruled: the `:at` stands, and placement by the board is the Law 8 row. It is visible on the sheets.
4. **The notes are large:** 5 mm, the kernel's default size for an annotation. No word sets a note's size.

## Open questions

None that stop T7.5. For the owner's T7 exit:
- whether marks placed by the board (Finding 3) are T7.5b's or the exit's;
- whether the made file should carry the bill sheet (Deviation 4).

## T7 exit's act list as it stands

- **T7.5 closes here.**
- **Next, T7.5b, the gearbox drawn:** the `dog` row, the cassette re-laid (the cavity grown, module 0.8), the nine ratios checked against the A17 lets, its sheet.
- **Then the T7 exit:**
  - check-exit over the toolroom lathe and the T6 lathe (`--repeat 3`, the GUI tests, the fuzz tiers, the volume runs), with the tier-3 generator pointed at Appendix G's untested moves;
  - the gaps table's T7 rows retired or carried: the `machined` GAP on `headstock.cad:5`; marks placed by the board (Finding 3); the note's size; the options table's frame fit at check;
  - the brief's revision record (the owner's): A17 (the gearbox), A18 (the clamp torque, tbd), the shell figures in `lacking.cad`;
  - README: the toolroom lathe as the hero;
  - v0.3.0, tagged by the owner.

## Timing

| Step | Clock | Gate | Result |
|---|---|---|---|
| The faults and the crowding | 17:13–17:34 | check-step 531 s (two failures, the shared directory), 41 s (red), 78 s (green) | landed |
| The feed bores | 17:20–17:38 | check-step 236 s | landed |
| The ten marked sheets rendered | 17:40–17:50, in the background | — | looked at; three notes moved |
| `options-table` | 17:40–17:57 | check-step 9 s (refused) + 472 s | landed |
| The GAs rendered, the sheets committed | 17:57–17:59 | the GA render about 2 min | landed |
| Conformance (toolroom, then T6) | 17:59–18:11 | 274 s + 351 s | hashes only |
| check-item | 18:11–18:13 | **114 s**: check-all 90, conformance 20, substrate-map 2, euler-catalogue 1, demos 1 | green |

## Cleanup

- **Removed:** my `/tmp/r5-*` logs, `/tmp/r5probe/` (the two probe scripts), the frozen binary `/tmp/r5-cad-mcp`, and the three GA pages the render wrote for configurations not kept (die-head and the two grinders).
- **Kept:** `target/` (557 GB free).
- No other repository was touched.
