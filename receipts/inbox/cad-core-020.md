## ID

cad-core-020, answering the T6.7 prompt (the public face).
- Governing text: `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md` (the T6.7 row as now written, "Rulings on cad-core-019",
  standing rulings); the V&S Intent and Vision (the owner's sentences of 2026-10-26), "How this is built", "Status and
  evidence", Appendix B.
- Base: main at `d2e13a4`. Nothing was pushed, signed or tagged. Fusion is untouched. The lexicon is still 80 words,
  and `git diff d2e13a4 -- 'crates/cad-vocab/src/pack/*.dsl'` is empty. The V&S changed only inside Appendix B's
  generated block. No owner commit landed during the session.

**T6.7 is done.** Steps 0–5 and 7 are committed, each behind a green check-step. Step 6 is a recorded fact with no
commit: only FreeCAD 1.1.4 is installed. check-item is green in **51 s** on its second run: the first was red at rule 8, which my step 2 test broke (deviation 7).

## Done

| Step | State | Commit | Red first on |
| --- | --- | --- | --- |
| 0. Appendix B regenerated with the keyway and groove-into-a-pad rows | **closed** | `4e21e6a` | `euler-catalogue.py --check`: "Appendix B differs from what the board gives" once the two rows were in the example |
| 1. the lathe GA rendered (`cad-mcp render`) | **closed** | `86961cd` | `export_writes_the_sheet_named_in_each_format_from_one_build` (`tests/deliver.rs`): `export` took no sheet name and only one file. The red was a compile error against the old signature. |
| 2. the owner-text ratchet | **closed**; 52 items listed for the owner | `58b4c0d`, `a9c1297` | `the_owners_text_names_every_word_and_joint_row_the_code_knows` with an empty list: 53 items, then 52 once my own sentence split was fixed (below) |
| 3. the README's first screen | **drafted** for the owner | `a8cef8e` | — (prose) |
| 4. the demos' READMEs re-read as a stranger | **closed**, 6 changes (listed below) | `bef57f7` | — (prose) |
| 5. the GIF script | **written**; not run live (the owner records) | `56a0923` | — |
| 6. FreeCAD 26.3 conformance | **fact recorded**: `FREECAD_NEXT` is unset, and only `/Applications/FreeCAD.app` is installed (`freecadcmd --version`: FreeCAD 1.1.4, revision 20260928). The hook in `scripts/conformance.sh` stays as it is. | none | — |
| 7. v0.2.0 release notes and the forum post draft | **drafted** | `3119077` | — |

The register, run after step 0 (`scripts/register.py collect`, then `report`): 48 examples, 46 built, 1 failed, 1
partial. Steps: **158, of which 101 are predicted and 57 settled by the kernel**, the same as cad-core-019.

### Step 0
`crates/cad-board/examples/euler_catalogue.rs` gains two rows, computed like every other row from the board's own
delta functions:
- **"cut into a revolve from its bore (a keyway in a hub)"**: `[Step::Keyway]` on the turned solid, giving
  (+8,+11,+3,+3,0,0). The conditions are `bore_keyway`'s, with REG-A3's two ratified ones: open at both ends of the
  bore, and clear of the seam.
- **"groove into a pad (a bore turned end to end)"**: the through circle on the box, giving (+2,+3,+1,+3,0,+1). The
  conditions are `pad_bore`'s, with REG-A2's crossings counted outline by outline.

Each row cites the kernel test that verified it (`cad-engine/tests/catalogue.rs`
`register_v05_rows_are_predicted_and_the_kernel_agrees`) and cad-core-019. `scripts/euler-catalogue.py` rewrote only
its own block of Appendix B, adding two lines. `--check` is current.

### Step 1
- `cad_engine::api::build::export` now takes `sheet: Option<&str>` and several `(format, file)` pairs, written from the
  one build. A source with more than one sheet is refused unnamed; a sheet name that does not exist is refused.
- The MCP `export` tool gains an optional `sheet` argument.
- New: the `cad-mcp render <design> --sheet <name> --out <path>` subcommand (`crates/cad-mcp/src/render.rs`). It writes
  `<path>.svg` and `<path>.pdf` by the GUI's renderer.
- The balloons' fill is checked by the same read-back check-exit's renderer stage uses (`run.rs`, `filled/balloons`,
  cad-asm-006). A page drawn with a bubble unfilled fails the build, and the subcommand exits 1.
- The lathe GA rendered in 32 s: SVG 1.16 MB, PDF 1.45 MB, status `built`. All five sub-assembly sheets (headstock,
  tailstock, carriage, feed, drive) came out `built`, 7.1 MB together. The motor's and the parts' own sheets were not
  asked for and were not rendered.

### Step 2
- `crates/cad-vocab/tests/owner_text.rs` reads `Lexicon::base()` and the V&S:
  - Every word must appear in backticks in "Lexicon model", the section and its subsections up to the next `##`.
  - Each joint row the mate table reads (`cad-board` `solve::joint`, `Mating::joint`) must appear in one sentence of
    the "Joints by mate pair" paragraph, found by the row's key words. The table has eleven rows: the prompt's ten,
    and the corner row the code knows.
- What is missing today is listed in `owner_text.missing`. The test fails on an item missing and not listed, and also
  on a listed item the V&S now names, so the list can only shrink.
- `scripts/check-item.sh` gains the `owner-text` stage after `euler-catalogue`.
- **What is missing (report only; I did not edit the V&S):**
  - **51 of the 80 words** are not named in the lexicon section: adopt, around, assembly, at, back-of, between, blank,
    bom-table, bottom-of, centre-of, cylinders, edges-of, end-sketch, face-of, faces-of, fillet-of, floor-of, from,
    front-of, groove, horizontal, import, interface, largest, left-of, library, linear, mid-plane, nearest,
    of-diameter, part, plane-at, planes, polar, pressed, relief, ridges-of, right-of, sides-of, sketch, smallest,
    taper, through, to-depth, top-of, union, up-to, vertical, views, walls-of, xy. By pack, 28 are reference words;
    the section's table names domains with example words, not the lexicon.
  - **One joint row:** three face-on-face mates in a corner (a key in its keyway), fixed. The code has read it since
    T6.4 (`solve.rs`), and the lathe's `key-seated`/`key-sided`/`key-home` rely on it. The paragraph does not state it.
  - All ten rows the prompt lists are named: cylindrical, planar, the three prismatic, revolute, fixed, pressed,
    helical, belt.

### Step 3
- `README.md` opens with the owner's four sentences of 2026-10-26, verbatim, in the prompt's order, attributed to Adam
  Cearns with a link to the V&S's Intent. I quoted **only the words the V&S marks as his in quotation marks**, not the
  V&S prose round them (open question 3).
- Then the GA as the hero image (linked to the PDF), then "What this is" in one screen: 80 words; the lathe from
  source to a ten-sheet set, dimensioned, ballooned and mobility-proven; the explicit gaps table linked as the honest
  list; the method, with cad-core-019's receipt and the rulings on it linked.
- Every sentence I wrote starts with `<!-- draft -->`, and so do the stranger's notes I placed lower down.
- The README's old opening went: the sentence of 2026-10-23, the paragraph "A part, an assembly…", and "How it was
  built" with its five numbered steps. Their content is folded into "What this is"; the sections from "Install" on
  are as they were.
- The stranger's notes from cad-core-019, each placed where a stranger meets it:
  - `demos/README.md`: the `facts` block is what a run holds the build to, and the figures are generated by
    `figures.py` at record.
  - `README.md` "Limits, and what is measured": the register introduced, with its "1 failed, 1 partial" as by design
    (`spindle-housing-plugged`, the broken-reference demo; `headstock-parts`, with `tbd` parts).
  - `README.md` "Install": the tests write under each crate's own `target/`.

### Step 4: every change to the demos' READMEs
1. `plate`: "the build's output directory" now names it, `target/conformance/runs/plate/0/` after `demos/run.sh
   plate`, and `Part.FCStd` is "beside it".
2. `headstock`: "the output directory" is named likewise.
3. `headstock`: the rendered sheet is linked (`../lathe/sheets/headstock.svg`), with the note that its section is drawn
   over the title block.
4. `spindle-housing-drawing`: "If you have the GUI renderer set up" read as if a stranger knew what that meant. It now
   says that rendering runs FreeCAD's GUI (a window opens while it draws) and gives the `cad-mcp render` command.
5. `broken-reference`: "these four lines" was shown as five. It now reads "the first four lines below … (the fifth
   line, unchanged)".
6. `lathe`: the sheet-set bullet links `ga.svg`, `ga.pdf` and `sheets/`, and says what is wrong on them (point 1 of
   the next section).

Left as they inform: the tranche names (T5.0, T6.6) in the prose, the generated figures, and the outline's hand-copied
volumes.

### What a stranger sees in the picture, and whether it reads at README width
At 900–1400 px wide, the A3 GA reads: three views, balloons 1–7, the title block "Lathe, LA-ASM-001, 1:5", the ISO
frame. But **the parts list is drawn over the front view's lower half and runs past the sheet's foot**. It has grown
with the nested sub-assemblies to about 27 rows at the original `:at 120 mm 45 mm`. Items from 5.2 on are cut by the
frame or fall outside it, so the key, item 8, is not seen. **Balloons 2 and 7 touch.**

On the sub-assembly sheets:
- the headstock's section is drawn over its title block;
- the feed's views run past the frame's left edge, and two of its balloons overlap the views;
- sections render as solid blue, not hatched, on both.

Each is a layout in the source, not a renderer defect: the board does not check that a table or a view fits its sheet.
I committed the picture as rendered (the plan names it the hero) and wrote these defects into the lathe's and the
headstock's READMEs. The fix is the owner's ruling (open question 1).

## Files

| File | Step | What |
| --- | --- | --- |
| `crates/cad-board/examples/euler_catalogue.rs` | 0 | two rows |
| `docs/eop/EOP-VS-…Vision-and-Scope.md` | 0 | Appendix B's generated block only, +2 lines |
| `crates/cad-engine/src/deliver.rs` | 1 | `export(…, sheet, files)`; `target` |
| `crates/cad-engine/tests/deliver.rs` | 1 | callers; the named-sheet test |
| `crates/cad-mcp/src/render.rs` (new), `main.rs`, `server.rs` | 1 | the subcommand; `ExportArgs.sheet` |
| `public-api/cad-engine.txt` | 1 | `export`'s signature, one line changed; no count moved |
| `demos/lathe/ga.svg`, `ga.pdf`, `demos/lathe/sheets/*.svg`, `*.pdf` (new) | 1 | 12 files, 9.6 MB |
| `crates/cad-vocab/tests/owner_text.rs`, `owner_text.missing` (new) | 2, and `a9c1297` | the ratchet; 52 items; the V&S found by its id |
| `scripts/check-item.sh` | 2 | the `owner-text` stage |
| `README.md`, `demos/README.md` | 3 | the first screen; the notes |
| `demos/{plate,headstock,spindle-housing-drawing,broken-reference,lathe}/README.md` | 4 | six changes |
| `demos/gif/record.sh` (new) | 5 | the GIF's script |
| `RELEASES.md`, `demos/lathe/forum-post.md` (new) | 7 | the notes; the post |
| `receipts/inbox/cad-core-020.md` | — | this receipt |

**Budgets:** none moved. `export` changed its signature, not the count, so the `cad-engine 63` line stands.

## Tests

- New:
  - `export_writes_the_sheet_named_in_each_format_from_one_build` (cad-engine `deliver`): a sheet by name, two files
    from one build, refused unnamed or misnamed.
  - `the_arguments_name_a_design_a_sheet_and_where_to_write` (cad-mcp, unit).
  - `the_owners_text_names_every_word_and_joint_row_the_code_knows` (cad-vocab `owner_text`).
- check-item run 2: **906 passed, 0 failed, 13 ignored**; conformance 48 examples, 0 facts differ; both appendix checks current; owner-text green against its list.

## Gate timings

| Run | Total |
| --- | --- |
| check-step 0 / 1 / 2 / 3 / 4 / 5 / 7 | 71 s / 67 s / 7 s (a first run red at clippy: 1 s) / 6 s / 6 s / 6 s / 6 s |
| register collect + report (after step 0) | about 10 min on a machine shared with a bpmn-lite release build (deviation 1) |
| check-item, run 1 (red at check-all: rule 8) / run 2 (green) | 42 s / **51 s** |

check-item run 2's own table:

```
  impact map                                       0 s
  check-all                                       42 s
  conformance                                      5 s
  demos                                            2 s
  substrate-map                                    1 s
  euler-catalogue                                  0 s
  owner-text                                       0 s
  register-test                                    1 s
  total                                           51 s
```

## The README as a stranger reads it
- **The first three things they learn:**
  1. The owner means to make the CAD engine a commodity under a language, as a compiler target is.
  2. The AI's part is reading intent into legal moves that a game validates before an engine runs them.
  3. It works on a whole machine: the lathe's GA is the first thing they see.
- **The first thing that confuses them:** the picture. Its parts list is printed over the front view and runs off the
  sheet, so the drawing a draughtsman would reject is the proof shown first. Next is the jargon in the quotes, "the
  DAG / SemOS DSL", which nothing on the first screen explains.

## What the owner must do by hand before the exit
1. Record the GIF: `demos/gif/record.sh` (`--dry-run` prints the storyboard); trim it under 40 s; put it where the
   README's `<!-- GIF -->` comment stands.
2. Edit or accept every `<!-- draft -->` sentence: in `README.md`, `demos/README.md`, `RELEASES.md` and
   `demos/lathe/forum-post.md`; then post the forum post.
3. Rule on the GA's layout (open question 1); if it is to be fixed before the tag, re-render with `cad-mcp render`.
4. Name the 51 words and the corner row in the V&S (`owner_text.missing` shrinks as they are named), or rule the
   ratchet's reading narrower (open question 2).
5. Install FreeCAD 26.3 if wanted and set `FREECAD_NEXT`.
6. Sign and notarise the binary; tag v0.2.0.

## The T6 exit's act list, as it now stands
1. check-exit green in one run over the complete lathe: `--repeat 3`, the GUI tests, the fuzz tiers, the volume runs.
   GUI render is a stage there.
2. Conformance on 26.3 if it is present; today it is not.
3. The tier-3 and register runs. The register was run this session after step 0: 101 of 158.
4. The owner's hand items above (GIF, drafts, signing).
5. Release v0.2.0, tagged by the owner (`scripts/release.sh`; `RELEASES.md` is the draft).
6. The owner rules the order of T7 and the Fusion un-park (T7 first is the default). The T7 audit is cad-core-021.

## Deviations (with reasons)
1. **Step 0 ran past the box by the clock, and resumed on your "continue".** My first register run (release build,
   then `collect`) was killed by the harness after 40 minutes with nothing in its log; a bpmn-lite release test build
   was loading the machine. The rerun took 15 s to build and about 10 minutes to collect. I took your "continue" as
   the go the box rule asks for. Nothing was committed red.
2. **A named stash during step 0.** To gate step 0 on its own paths, I stashed step 1's work-in-progress as
   `cc020-step1-wip: deliver.rs export(sheet, files) + server.rs ExportArgs.sheet`, then popped it after the commit.
   No stash is left.
3. **Step 1's red was a compile error.** The new test calls `export` with the new signature; against the old one it
   does not compile. There was no running red for a CLI that did not exist.
4. **Step 2's first red overcounted by one.** I had split the joint paragraph's sentences on `:`, which broke the belt
   sentence inside its backticks. Splitting on `. ` and `; ` fixed it: 53 → 52.
5. **Step 2 is green with a list.** The prompt says "report what, do not edit the V&S". A stage that stays red would
   keep check-item red until you edit, so the 52 are a baseline that can only shrink (the public-API ratchet's
   pattern). Each item is named above.
6. **Step 6 has no commit.** There was nothing to change.
7. **check-item ran twice.** Run 1 was red at `cad-freecad/tests/rule8.rs`: the owner-text test named the V&S by its
   full file name, which contains the substrate's name, and rule 8 refuses that outside cad-freecad. check-step had
   passed, because the impact map does not send a cad-vocab test change to the rule-8 scan. Fixed in `a9c1297`
   (the V&S is found by its id, `EOP-VS-CAD-DSL-001_*.md`), check-step green, then run 2 green.

## Open questions
1. **The GA's layout.** The parts list overlays the front view and runs off the sheet, and balloons 2 and 7 touch;
   the headstock's and the feed's sheets have the same kind of fault. Options:
   - (a) move the bill to a second sheet of the GA;
   - (b) an A2 sheet;
   - (c) a check that a table and a view fit inside the frame, a Law 8 row until then.

   I recommend (c) as the row with (a) as the fix: a draughtsman's sheet that overruns is exactly the kind of fault
   the board should refuse. Until it is ruled, the hero image shows the fault.
2. **The owner-text ratchet's reading of "by name".** I matched a word in backticks anywhere in "Lexicon model" and
   its subsections. 51 words fail that today, because the section names domains with examples. Is the ruled intent
   every word, which would need a full word list in the V&S (generated, as Appendix B is?), or the domains? I
   recommend a generated word table in the V&S, regenerated in place by a script, as rule 13 allows. That turns the
   51 into a generated block, not hand edits.
3. **The README's quotes.** I quoted only the words in quotation marks the V&S attributes to you. The V&S's prose
   round them (for example, "Three layers, kept apart: the *language* …") is also in your document. Should the
   README carry it as yours? I recommend no: the README stays short, and the link carries the rest.
4. **The repository's weight.** Twelve rendered files, 9.6 MB (the SVGs are 1–1.6 MB each, because TechDraw writes
   every edge as a path). Should the sheets beside the GA be release artefacts instead of committed files? I
   recommend committing only `ga.svg` and `ga.pdf`.

## Findings
- **The lathe's outline failed once in the register's collect.** The build was fine; the outline call failed with
  `lathe-bed: its own build failed: Sketch { label: "footprint", solve: "", fully_constrained: "True" }`, an empty
  solve state read back while the machine was loaded. It is the same kind of fault as the balloon fill read under
  load, and the report's build counts do not show it. Not chased (the box); worth a look at T7 entry.
- The rendered sections fill solid blue: TechDraw's default face colour under the GUI renderer, not a hatch pattern.
- **The impact map does not send a source change to the rule-8 scan.** `rule8.rs` scans every crate's source, but
  check-step runs it only when cad-freecad is touched; a new file anywhere that names the substrate is caught first
  at check-item (deviation 7). Mapping every `crates/**` source to `rule8` costs about 0.1 s.
- The register's "1 failed" is `spindle-housing-plugged`. cad-core-019 called it "the broken-reference demo"; this
  receipt names the example.

## Cleanup
- Removed my logs and renders under `target/cc020*` (about 1 MB). Nothing was written to `/tmp`; the `cad-mcp render`
  runs removed their own scratch directories under `$TMPDIR`.
- No stash is left, and no worktree was made. No database was touched.
- `target/` (11 GB) is kept: 613 GB is free, above the 200 GB line. Another repository's build (bpmn-lite) was running
  during the session; I left it alone.
