## ID

cad-core-006 · branch `main` · HEAD `2217e0f` (and this receipt's commit) · pushed: no · tagged: no.

- **Parent:** EOP-DISPATCH-CAD-T4, item **T4.6**, the public release candidate. It rests on:
  - the rulings on cad-core-005 (2026-10-24), OQ5 and OQ8 for step 0;
  - the V&S: Intent, "How this is built", Laws 3, 8, 10, 12 and 13.
- **Commits:** one per step, on `1039784`. Each step commit was `&&`-gated on `scripts/check-step.sh`, with the test
  files the step touched run by name before it.

  | Step | Commit | What |
  | --- | --- | --- |
  | 0 | `79091dd` | OQ5 proven and recorded as a test; OQ8, the two examples retired and their tests moved |
  | 1 | `b823daa` | the six demos, `demos/run.sh`, the broken-reference example; check-item runs the demos |
  | 2 | `2be517f` | the top-level `README.md`; the emitted Python tidied |
  | 3 | `2217e0f` | `scripts/release.sh`, the release-notes template, MIT and Apache-2.0 |
  | — | this commit | this receipt |

- **Owner commits during the session:** none after `1039784`. Nothing was staged by the owner; I checked before each
  commit.
- **Halt:** none. No question here changes a law or a ruling.
- **check-item:** passed once, at `2217e0f`, in one run of `scripts/check-item.sh`. The numbers are in Tests.
- **check-exit:** not run. The GUI test ported in step 0 was therefore not run.

## Done

### Step 0a: OQ5, the 200 proven

**The cause.** Two facts, one ours and one the substrate's, together give the 200.

1. **Ours: where the board draws the dimension.** The dimension that read 200 was not drawn on the right view. It was
   the front view's overall height drawn on the view's right (`:on right`):

   ```
   left-foot bottom-of seat-block top-of union bed-views front-of dimension :kind distance-y :on right …
   ```

   A dimension between two lines is drawn at each line's own end on the side it names (ruling 2 on cad-ref-005). So the
   board chose:
   - the seat block's top at its right-hand end, x = 220 along the bed, z = 160;
   - the left foot's bottom at its right-hand end, x = 100, z = 0.

   The two ends are 120 apart across the view. The board's own number for the height is the distance up the view
   between them: 160.
2. **The substrate's: what TechDraw measures.** The dimension is lowered as a True `DistanceY`. For a True
   `Distance`, `DistanceX` or `DistanceY`, TechDraw returns `measurement->length()`: the 3D distance between its two
   references, not their distance along the view's Y. This is `DrawViewDimension::getTrueDimValue` in FreeCAD 1.1.4,
   `src/Mod/TechDraw/App/DrawViewDimension.cpp`.

   So TechDraw read √(120² + 160²) = **200**. The board refused it (`DimensionMismatch`, predicted 160, reported 200),
   which is the Law 13 detector doing its job.

**A second case, the same cause.** Drawn on the right view proper (`right-foot bottom-of seat-block top-of union
bed-views right-of …`), the height reads **412.31** = √(380² + 160²). There the ends the board chose differ along the
line of sight: the right foot's end at x = 600 and the seat's at x = 220, 380 apart. That difference cannot be seen in
the view, and TechDraw measures it all the same.

(The `left-foot` form in the right view is Lost, not mismeasured: the left foot's bottom is hidden behind the right
foot's there.)

**Recorded:**

- **A test**, since the end-choosing is ours: `bed.rs`,
  `a_height_between_lines_that_end_apart_reads_their_length_and_is_refused`. It builds both cases on the real kernel.
  For each, it asserts:
  - the board predicted 160;
  - the references are vertices;
  - the build failed with one `DimensionMismatch` whose reading is `hypot(apart, 160)`: 200 for the first case,
    412.31 for the second.
- **An Appendix A row, proposed, not written.** `docs/eop/*` is the owner's (AGENTS rule 15), and Appendix A's TechDraw
  tables are hand-kept, not regenerated. Deviation 1. The row, for the TechDraw "Explicit gaps (Law 8)" table:

  | Capability | What the DSL does today | Where it is | Ruled |
  | --- | --- | --- | --- |
  | A distance-x or distance-y between two lines whose ends, on the side drawn, lie apart (across the view or along its line of sight) | Refused at the build (`DimensionMismatch`): TechDraw's True `DistanceX`/`DistanceY` is `Measurement::length()`, the 3D distance between the two references (`DrawViewDimension::getTrueDimValue`, 1.1.4), not their component along the view's axis; the board's number is the component and stands | the lowering of `dimension` (`cad-lower`: `Measured::True` for vertex pairs; `cad-board`, drawing.rs, the ends on the side) | open: OQ1 |

- **The dimension's placement is unchanged:** the bed's overall height is still on the front view's left.

### Step 0b: OQ8, the T3 headstock and the lathe stub retired

**Retired:** `examples/headstock-capped.cad` and `examples/lathe-stub.cad`.

**Their tests, moved.** Every test that used them is now on `headstock.cad` or `lathe.cad`. The count is unchanged,
four tests are renamed for what they now hold, and each assertion is the old one's intent on the new design:

| File | Tests | Now on | What changed in the facts |
| --- | --- | --- | --- |
| `headstock_mated.rs` | 4 | headstock | 10 mates, all solved; mobility 1 (27 → 1 after each mate; 29 removed); `running`'s fit Ø40 H7/g6; 5 pairs clear by bounds; the docs of all five parts byte-stable. The refusals are over-constrained (`cap-1 ground`, C0069), the loop (`spindle-1.bearing-2 shell-2.bearing`, C0070) and the wrong nominal, on the lathe's pulley Ø28 on the Ø30 drive journal (C0067). `the_headstock_checks_clean_but_for_the_pending_spindle` → `the_headstock_checks_clean`: there is no tbd in it now |
| `assembly_drawing.rs` | 7 (1 ignored) | headstock, lathe | Six balloons with items 1–5 (the shell's 2 twice); `housing-length` 220 predicted and measured; six balloons in the document; no `.FCBak`. The two shells, inside the housing, have no edge drawn under their balloon tips (OQ3). "Drawn as nothing" is now the lathe with the tailstock's envelope removed. The lathe test (`the_lathe_holds_…`, renamed from `the_lathe_stub_holds_…`) covers the four queries, the four pending mates, the bill (headstock 5 nested) and balloon items 1–6. Byte-stable (`the_lathes_documents_are_byte_stable`, renamed). The W0001 test is now the lathe on A4 at 1:10 at (65, 50): its right view is over the title block at check (from the tbd envelopes) and again in the build. The headstock has no tbd, so at check nothing of it is predicted. The GUI test appends SVG/PDF exports to both examples |
| `bom.rs` | 3 | headstock, lathe | Five rows, each volume equal to its own file's build alone; the lathe's six rows, the headstock's five nested, the tbd rows with no volume and no file |
| `sub_assemblies.rs` | 5 | headstock + a tbd chuck | The test's headstock adds a tbd chuck on the spindle's nose (pending), so that "a tbd inside a sub-assembly makes the whole Partial" is still proven. The headstock's facts: 7 instances, mobility 7, placeholders π·75²·80. The interfaces exposed outward are placed: `base` (plane at (110, 80, 0), facing down), the spindle's second journal (a cylinder at (160, 80, 110) along x, Ø40 × 40), the nose cap's holes (along x at 220, 10 long), the chuck's register (no geometry). The queries are `["bed", "headstock.chuck"]`. The hidden-interface, the hidden-name and the exposed-mismatch refusals (journal vs bore, Ø42 vs Ø40, h6 vs g6, the layout carried) are on the new parts |
| `outline.rs` | 5 | headstock, lathe | `cap-1.drive-cap` (file `drive-cap.cad`), `cap-1.disc.rim`, `shell-2.lobed-shell` = `shell-1.lobed-shell`, `cap-1.seat` Resolved; the lathe's `tailstock-1.base` Pending |
| `naming.rs` | 6 | headstock | Reversed: the file is dotted, and the test writes the worded variant. Both check clean, with the same 10 mates |
| `cad-mcp/tests/stdio.rs` | 38 | headstock | The build answer is `built`: 10 mates, `running`'s fit H7/g6, mobility 1, after 27 … 1, the spindle 1 and not pending. The `bom` answer has five rows, each with a volume |

**Conformance re-recorded:** 2076 → 1951 facts. The 125 removed are exactly the two examples' keys, and none
changed. I compared the before and after files with those two examples' lines taken out: identical, the header
included.

The first re-record kept `lathe-stub`'s two GUI facts: `--record` without `--gui` keeps every recorded SVG/PDF digest.
The runner now keeps a GUI fact only for a drawing its example still asks for. This also dropped `headstock`'s two
stale GUI facts in step 1: they were the T3 headstock's SVG and PDF, which `headstock.cad` has not exported since
T4.5.

### Step 1: the demos

**Layout.** Each demo is `demos/<name>/README.md`, beside its example in `examples/`, with an index at
`demos/README.md`. Each README has five parts:

- the source, or a link to it;
- what to say to Sage;
- what to expect;
- what to look at;
- the facts the build reports.

**`demos/run.sh <name>|all`:**

1. builds the demo's example headless (the conformance runner's `--only`);
2. compares every fact with `conformance/1.1.4.facts`;
3. prints the build's facts;
4. checks each fact its README states, key and value, against them. With nothing differing, the baseline's facts are
   the build's.

`scripts/check-item.sh` now runs `demos/run.sh all`. I checked that a README fact the build does not report turns the
demo red (a wrong volume, `demos: plate: RED`), and that an unknown demo exits 2.

| Demo | Example | Build | The facts the build reports |
| --- | --- | --- | --- |
| plate | `plate.cad` | built | volume 7214.6018 (40·20·10 − π·5²·10); pad predicted (8,12,6,6,1,0), hole predicted (10,15,7,9,1,1); 1/200 kernel calls |
| spindle-housing-drawing | `spindle-housing-drawing.cad` | built | bore ⌀40 in the section; 120 × 80 × 60 overall; bolts 80 × 50; each predicted and drawn equal; lead-in settled (27,41,16,26,1,5), the rest predicted; bore → Face15; 20 resolved, 0 lost |
| spindle-housing-choice | `spindle-housing-choice.cad` | built | `flange-edges`: 3 mm of [5 mm, 3 mm]; 5 mm refuted, "the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2)"; rehearsal 4/50 |
| broken-reference | `spindle-housing-plugged.cad` (new) | failed (the demo) | `check`: no error, and "the kernel will be needed" (the plug: `NeedsRehearsal(BooleanWithBase)`). The build: `chamfer` on `bored around` refused, ReferenceLost (NoMatch), "lost: nothing in the shape matches (made from `bored`)"; `expose` on `bored walls-of` the same; no `lead-in` made; top (Face14), bottom (Face9), feet (Faces 10–13) still resolved; 11 resolved, 2 lost; 3/200 calls |
| headstock | `headstock.cad` | built | 6 instances; mobility 1 (`spindle-1`, about the axis); 29 removed; 15 pairs, 10 asked (common 0), 5 clear by bounds; bill housing 1, lobed-shell 2, lathe-spindle 1, drive-cap 1, nose-cap 1; 220 and 110 read back; 89 resolved, 0 lost; 20/200 (3 repeated) |
| lathe | `lathe.cad` | partial, no failure | queries tailstock, carriage, feed, drive; `on-the-seat`, `bolted-down` solved, four pending; interfaces base, saddle, mount, pulley pending ("the part itself: … is tbd"); the headstock at (0, 40, 160); mobility 24, 4 pending; no interference; bill lathe-bed, headstock (5 nested), 4 tbd; 51 resolved, 8 pending, 0 lost; 28/200; the outline in the README |

**The broken-reference test:** `references.rs`,
`the_plugged_housings_rim_and_walls_are_lost_and_nothing_is_re_bound`. It runs on the real kernel and asserts the
check, the two refusals with their reason and detail, that no `lead-in` was made, that the bore is not offered, and
`lost = 2`.

**Conformance re-recorded:** 1951 → 1997. The plugged housing's 48 facts were added and `headstock`'s two stale GUI
facts removed (step 0b). None changed.

### Step 2: the README, screen by screen

1. **First screen.**
   - The Intent sentence, in bold, verbatim from the V&S.
   - One paragraph on what the tool is: source in git, a Rust runtime that checks and predicts, FreeCAD driven
     headless, every fact held against the prediction, Sage in Zed.
   - The method in five numbered lines, V&S → dispatch → session (with the gate tiers and the ratchet) → receipt →
     ruling. They link the V&S, the T4 dispatch, `scripts/check-step.sh`, `check-item.sh` and `check-exit.sh`,
     `public-api/`, `receipts/inbox/cad-core-005.md` and the rulings on it
     (`EOP-DISPATCH-CAD-T4_v0.1.md#rulings-on-cad-core-005-2026-10-24`). Then one line: intent changes only by a
     dated, authored ruling.
2. **Install.**
   - From a release: unpack the tarball, then the Zed `context_servers` entry naming `cad-mcp` with
     `CAD_SUBSTRATE_DIR` set to the tarball's `substrate/` (why: see OQ4).
   - From source: `cargo build --release -p cad-mcp`, with the `sh -c cd` entry in `docs/zed-context-server.md` and
     its ten tools.
3. **The plate in five minutes.** A placeholder comment for the owner's GIF (Zed beside the FreeCAD GUI), then four
   steps: what to say, what Sage does, what comes back, opening `Part.FCStd`.
4. **How it works on one screen.** A one-line pipeline diagram (source → lexicon → board → document model → Python →
   freecadcmd → facts back). Then six bullets:
   - the lexicon (signature, gloss, example; derived words in `shop.cad`);
   - the stack machine (typed stack effects, named operands, no context words, units);
   - the board (layers, intent and realised tiers, the four resolutions);
   - prediction then facts (`NeedsRehearsal` said beforehand, a wrong prediction a refusal);
   - FreeCAD as substrate through emitted Python, with an excerpt of the tidied script;
   - incompleteness (`?`, `tbd`, `partial`).
5. **The demos:** a table of the six with what each shows, and `demos/run.sh`.
6. **Limits, and what is measured.**
   - On every build: the three ledgers, liveness and the kernel budget.
   - For a FreeCAD version: conformance on 1.1.4 and the pinned schema.
   - The known limits: the five Law 8 gaps, OQ5's dimension refusal, and macOS / 1.1.4 only.
7. **Licence.** MIT or Apache-2.0. FreeCAD (LGPL-2.1-or-later) is run as a separate program, `freecadcmd`, never
   linked.

**The emitted Python, reviewed** (the plate's script, 165 lines, and the headstock's `Assembly.py`). The part that
builds was already one object or property per line. Two things were not readable:

- nothing in the file says what it is;
- the report half redefined `V`, a point formatter, over `V = App.Vector` from the top.

**Tidied:**

- two header lines (written by cad-engine, do not edit; the script decides nothing, Law 3);
- a comment before the part's objects, before the lists the report reads, and before the facts read back;
- the formatter renamed `V` → `P`.

No object, property or RESULT line changed, and conformance shows 0 facts differing after the change. The tests that
follow it:

- the golden `plate.py`, regenerated and its diff reviewed;
- the two statement-shape tests, which accept a `# ` comment;
- the tier-2 property test's copy of the report prelude.

The report half's long one-line `R(...)` calls are left as they are (deviation 9).

### Step 3: the release artefact

**`scripts/release.sh`:**

1. builds `cad-mcp` in release, `--locked`;
2. refuses it if `otool -L` shows a library outside `/usr/lib` and `/System/Library`, or anything of FreeCAD, Python
   or OCCT;
3. runs conformance and refuses to package on any differing fact;
4. stages the artefact and fills the release notes from `scripts/release-notes.template.md`: version, commit, rustc,
   macOS, FreeCAD and OCCT from the facts' header, and the conformance table;
5. writes the tarball and its SHA-256.

It stops there and prints the owner's steps: `codesign --force --options runtime --timestamp --sign "Developer ID
Application: …"`, notarise, the notes' own words, the tag. It does not sign, tag or push. A dirty tree is marked
`-dirty` in the notes.

**The artefact at `2217e0f`:** `target/dist/cad-engine-0.1.0-macos-arm64.tar.gz`, 3.0 MB, 59 entries, SHA-256
`c01aeac90c631ff9960c7edec52fd4f382e3015bc58a4f55527b4488800c3e46`.

| Path | Contents |
| --- | --- |
| `cad-mcp` | arm64 Mach-O, 8.5 MB, linker-signed ad hoc only; links `libSystem.B` and `libiconv.2` |
| `examples/` | the 27 `.cad` files and `spigot-cap.step` |
| `demos/` | the index, `run.sh`, six `README.md` |
| `substrate/` | `1.1.4.json`, `headless-user.cfg`, `headless-system.cfg` |
| `conformance/` | `1.1.4.facts` (1997 facts) and `report-1.1.4.md` (this run: 27 examples, "Every fact is the baseline's.") |
| `RELEASE-NOTES.md` | the template filled: FreeCAD 1.1.4, OCCT 7.8.1, macOS 27.0.1 (arm64), rustc 1.98.1, the conformance table; the owner's words and the gate line left as comments |
| `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `docs/zed-context-server.md` | as in the repository |

**A smoke test of the unpacked binary.** Run from a scratch directory with `CAD_SUBSTRATE_DIR` set to the tarball's
`substrate/`, it answered `initialize` and a `check` of the tarball's `examples/plate.cad` (ok, both sketches at
0 DoF).

**Licence.**

- `LICENSE-MIT`: the standard text, copyright "2026 adamtc007" (OQ8).
- `LICENSE-APACHE`: the standard Apache-2.0 text, copied byte for byte from the cargo registry (the same file serde,
  anyhow and libc ship).
- The workspace `license` field: `"MIT"` → `"MIT OR Apache-2.0"`.

## Files

- **Step 0:**
  - `crates/cad-engine/tests/bed.rs`: the OQ5 test;
  - `assembly_drawing.rs`, `bom.rs`, `headstock_mated.rs`, `naming.rs`, `outline.rs`, `sub_assemblies.rs`: moved
    onto headstock and lathe;
  - `crates/cad-mcp/tests/stdio.rs`: the headstock's build and bom answers;
  - `crates/cad-engine/examples/conformance.rs`: GUI facts on `--record`;
  - `examples/headstock-capped.cad` and `examples/lathe-stub.cad`: deleted;
  - `conformance/1.1.4.facts`.
- **Step 1:**
  - `demos/README.md`, `demos/run.sh`, `demos/{plate,spindle-housing-drawing,spindle-housing-choice,broken-reference,headstock,lathe}/README.md`;
  - `examples/spindle-housing-plugged.cad`;
  - `crates/cad-engine/tests/references.rs`: the plugged test;
  - `crates/cad-engine/examples/conformance.rs`: a GUI fact kept only while asked for;
  - `scripts/check-item.sh`: runs the demos;
  - `conformance/1.1.4.facts`.
- **Step 2:**
  - `README.md`;
  - `crates/cad-freecad/src/emit.rs`: the header, the comments, `P`;
  - `crates/cad-freecad/tests/emit.rs`, `tests/properties.rs`, `tests/golden/plate.py`.
- **Step 3:** `scripts/release.sh`, `scripts/release-notes.template.md`, `LICENSE-MIT`, `LICENSE-APACHE`,
  `Cargo.toml` (licence), `README.md` (the tarball's directory name).
- **Not touched:** `AGENTS.md` and `docs/eop/*`. No CI files.
- **The ratchet:** unchanged. No crate's `api` changed, and no budget line moved: every change is in tests, examples,
  scripts, the emitter's private text, and docs outside `docs/eop`. The rule-14 cluster lines are as in cad-core-005.

## Tests

- **check-item at `2217e0f`:** green (`check-item: green`, exit 0).
  - The full suite in debug and release: **1480 passed, 0 failed, 20 ignored.** That is 1476 at cad-core-005, counted
    the same way (every `test result` line of check-all summed, debug and release). The four more are the two new
    tests, each run in both profiles. The ignored tests are the volume runs and the GUI tests.
  - Conformance: 27 examples, 0 facts differ from 1.1.4.
  - `demos/run.sh all`: six green.
  - Appendices A and B are current. The register's tests: 7 passed.
- **check-step:** green on each of the four step commits.
- **New tests:**
  - `bed.rs`: `a_height_between_lines_that_end_apart_reads_their_length_and_is_refused` (OQ5);
  - `references.rs`: `the_plugged_housings_rim_and_walls_are_lost_and_nothing_is_re_bound` (the broken-reference demo).
- **Moved:** 22 tests changed in step 0b (assembly_drawing 7, bom 2, headstock_mated 4, naming 1, outline 1,
  sub_assemblies 5, the MCP file 2), on the same count.
- **Red:** both new tests pin existing behaviour, as the prompt asks for OQ5 ("prove why"), and passed when first run.
  Neither was seen red. `demos/run.sh` was seen red on a wrong stated fact.
- **Not run:** `the_examples_drawings_are_rendered_by_the_gui` (ported, ignored: it starts the GUI renderer, and that
  is check-exit's).

## Deviations (with reasons)

1. **OQ5's Appendix A row is proposed in this receipt, not written.**
   - Why: AGENTS rule 15 makes `docs/eop/*` the owner's, and the prompt says to touch owner files no further than
     rule 15 permits. The TechDraw gap tables are hand-kept, not a regenerated appendix.
   - The test half is recorded. The cause is both ours (the ends chosen) and the substrate's (what True `DistanceY`
     measures).
2. **The broken-reference demo reports Lost at the build's check, not at the `check` tool's.**
   - The prompt reads "`check` reports `lead-in` Lost". Before FreeCAD has built the plug, the board cannot know the
     rim is gone without guessing: the plug's result is `NeedsRehearsal(BooleanWithBase)`. So `check` says the kernel
     will be needed.
   - The build then checks each step against the kernel's facts before running it (Law 5). That check is what reports
     `bored around` Lost, with its reason, and refuses the chamfer `lead-in`.
   - Strictly, the Lost reference is `bored around`, the rim `lead-in` is written on; `lead-in` is the word refused.
     The README says so. OQ2 asks whether `check` should foresee it.
3. **The broken-reference demo's source is a new example, `examples/spindle-housing-plugged.cad`, in the conformance
   suite.**
   - Why: `demos/run.sh` compares a demo's facts with conformance, which holds only examples.
   - It also makes the refusal a Law 13 detector: a FreeCAD whose fused plug kept the rim would differ.
4. **The demos are READMEs beside the examples, not copies of their sources.** Why: a copy drifts. The headstock and
   the lathe would need every part file copied, and the examples are the conformance suite the demos are compared
   with.
5. **The demos are ordered by what each adds** (plate, drawing, choice, broken reference, headstock, lathe), not in
   the prompt's order.
6. **The moved tests changed where the new designs differ.** All of these are in the step 0b table:
   - the W0001 test is on the lathe, at A4 1:10 (65, 50), because the headstock has no tbd for check to predict;
   - the sub-assembly test's headstock carries a tbd chuck;
   - the wrong-nominal refusal is on the lathe's pulley;
   - the naming test is reversed;
   - the balloon-edge assertion is per instance: the two shells have none (OQ3);
   - four tests are renamed.
7. **The conformance runner was changed twice** (steps 0 and 1). Why: `--record` kept the GUI facts of a retired
   example (`lathe-stub`) and the stale T3 GUI facts of `headstock`. Each re-record removed only those keys.
8. **The release binary is not stripped,** and needs `CAD_SUBSTRATE_DIR`.
   - The release profile keeps `debug = 1`, and I did not change it (it is the tests' profile too).
   - The binary finds `substrate/` through `CAD_SUBSTRATE_DIR`, else at the build machine's `CARGO_MANIFEST_DIR`. The
     README's release snippet sets the variable. OQ4.
9. **The emitter's tidy is comments and one rename.** The report half's long one-line `R(...)` calls stay. Why:
   reflowing them changes the read-back for no fact, and the half that builds is the first impression.
10. **`demos/run.sh` needs the source tree.** It builds the conformance runner with cargo. The release notes say so;
    from the tarball, Sage builds a demo's example instead.
11. **The README's numbers** (1997 facts, 27 examples) are as of this receipt. The GIF is a placeholder for the owner.
12. **`git add` was used for the new files only** (`demos`, the plugged example, the licences, the release scripts,
    `README.md`), each named, before `git commit -- <paths>`. Why: an untracked path cannot be committed by pathspec
    alone. Nothing else was staged.

## Open questions

1. **OQ5's remedy.** A distance-x or distance-y between lines whose ends lie apart is refused today. Which should it
   be?
   - (a) lowered as `MeasureType = 'Projected'`, which TechDraw measures along the view's axis;
   - (b) drawn between ends the board chooses aligned (the lines' common extent, where they have one);
   - (c) left refused, with the Appendix A row above.

   And may the row go into Appendix A as written?
2. **Should `check` foresee a Lost reference** when a later step provably removes what a reference names (a pad
   whose profile is exactly a through pocket's, on its centre)? Or does that stay the kernel's, as Law 6 suggests?
3. **A balloon on an instance whose edges the view does not draw** (the shells inside the housing). Cad-asm-004
   ruling 3 puts the tip on the instance's visible edge, but these have none: today the tip is placed at the
   board's predicted centroid and names no edge. Which should it be: refused, on a hidden line, or drawn only in a section?
4. **The release binary's pins.** Should `substrate/`'s three files be compiled into `cad-mcp` (`include_bytes!`), so
   that the released binary needs no `CAD_SUBSTRATE_DIR` and never falls back to the build machine's path?
5. **The outline's phase for solved mates.** In the lathe's outline, `on-the-seat` and `bolted-down` are solved but
   print `predicted`, as does `lathe-views.right`. Is a solved mate `settled` in the outline?
6. **A dotted reference into an unreadable part** (`headstock-1.base`, when `headstock.cad` names itself) adds
   UnknownWord and NotAPartWord beside the part's failure. The worded form adds nothing. Should the dotted form be
   as quiet?
7. **The conformance report of a lone failed example** is written as `unknown-vs-1.1.4.md`: the runner takes the
   version from a kernel report the failed outcome does not carry. Should the runner read it from the substrate
   probe instead?
8. **The licence's copyright holder.** It reads "adamtc007", the git author. Should it be a legal name?
9. **Demos from the tarball.** Should a release carry a way to run a demo without the source (a `cad-mcp`
   subcommand, or a small `cad-demo` binary)?

## R/T

Open questions raised 9 · halt no · check-item green at `2217e0f` (1480 / 0 / 20; conformance 27 examples, 0 differ;
demos 6 green) · Appendix A rows proposed 1 (not written) · Appendix B rows 0 · C-codes added 0 · examples −2 +1 ·
conformance facts 2076 → 1997, none changed · budgets unchanged · artefact
`cad-engine-0.1.0-macos-arm64.tar.gz` (sha256 `c01aeac9…`), unsigned, untagged.
