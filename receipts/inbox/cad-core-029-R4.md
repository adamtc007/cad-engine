## ID

cad-core-029-R4 — **T7.5, the machine whole**, the redo from step 5 (EOP-DISPATCH-CAD-T7 v0.1, the T7.5 row; "Rulings on cad-core-029-R3" OQ1–OQ3; standing rulings 1–7).
- Branch `main`, from `43507cc`. Not pushed, signed or tagged. Fusion is parked.
- **Steps 5 and 6 landed. Step 7 landed in part, then a STOP.** The options table needs a word whose rows are every configuration's kernel facts, known only after every configuration is built. That is a pass no word has had, so it is proposed (`PROPOSED-options-table.dsl`), not landed. Rendering the sheets also found two step-4 faults: the GUI does not draw the finish symbols, and a note is centred on its `:at`, not started there.
- **T7.5 does not close on this receipt.** What is left is under "T7 exit's act list".
- Each step stayed inside its box: 5 ran 12:34–12:50, 6 ran 12:50–12:55, 7 ran 12:56–13:12, gate time included.
- The lexicon stays at **87**. One new check code: **W0006**, a warning.
- check-item: **green on its first run, 160 s.** Conformance: 0 facts differ in T6 (48 examples) and in the toolroom corpus (40).

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 5 | `11da44d` | **The Babbitt shells, pressed in the line-bored bore and verified** (T7.1's ruling on cad-core-025-R2 OQ1(c)). See below. **The blind-section warning, W0006 (new).** See below. **Balloon crowding:** proposed, not landed (below). | **Red:** `crates/cad-vocab/tests/section_on_face.rs` without the check (nothing said). **Green:** with it, and silent for a section run 1 mm past. The shells: the toolroom helper's shell assertions and `the_babbitt_shell_is_a_pressed_lined_bearing_with_its_bond_noted`. |
| — | `72cb39b` | Conformance re-recorded, toolroom corpus, after step 5 (under Tests). | — |
| 6 | `e8c4bf9` | **Appendix G, the coverage census, generated in place.** See below. | `--check` is the gate: green in check-item (5 s). Two passes were wrong before it stood (Deviation 3). |
| 7 (part) | `f9225cb` | **The sheets.** See below. | **Red:** `a_datums_frame_is_counted_among_the_bubbles_a_page_fills`, "bubbles('drawing', 0)" without the fix. **Green:** with it, and the render of TL-BS-001, refused before it. |

**Step 5, the Babbitt shells:**
- **`babbitt-shell.cad` (new, TL-BS-001)** is one part, used twice:
  - a steel shell lined with Babbitt, its back Ø76 p6 and its bore the spindle's Ø60 H7;
  - 40 long in a cheek, with a flange 8 thick outside it: the flange's back is its seat on the cheek, and its face is the shell's end;
  - its sheet marks the back as datum A and ground, the bore Ra 0.8, and the lining's **bond note**: tin-based Babbitt to ISO 4381, cast and bonded to the steel shell, the bond tested to ISO 4386-1 before the bore is finished.
- **The headstock's bore** grows from Ø60 to the shells' Ø76 H7 (`shell-bore`). The cheeks' outer faces are now `nose-face` and `tail-face`.
- **In the structure file and the made file:**
  - each shell is pressed into the bore and seated by its flange: fixed, and placed along the axis by the face;
  - the face also turns the nose shell end for end;
  - the spindle runs in the nose shell, on the shell's end (journal + face: revolute, about x);
  - the rear journal in the tail shell closes the loop through the headstock and is verified (`consistent`);
  - the nose shell is instanced first, so the solver reaches the spindle through it (Finding 2).
- **New figures in `lacking.cad`, all `;; tbd`:** `babbitt-shell-od` Ø76, `babbitt-flange-dia` Ø96, `babbitt-flange` 8.

**Step 5, W0006:** a groove whose section ends level with a face of the solid it cuts is warned at check. This is the Law 8 row of cad-core-026 finding 2, the trap Appendix A records. It is judged where the solid's pads are given by numbers.

**Step 6, Appendix G:**
- `scripts/coverage-appendix.py` counts the records `crates/cad-engine/examples/coverage.rs` prints:
  - each base word's uses in T6 (`examples/*.cad`) and in the toolroom (`examples/toolroom-lathe/*.cad`), read by the reader;
  - its `:kind`s and the named slots written after it;
  - its pack's `:optional` slots, used and never used;
  - every mate's (kind, kind) pair, as the check of its design reads it.
- The script writes G.1 (words), G.2 (mate pairs) and G.3 (untested moves) after Appendix F.
- `--check` is a stage of `scripts/check-item.sh`.

**Step 7, the sheets:**
- **Rendered by `cad-mcp render` and looked at:**
  - the three GAs (TL-GA-000 1 of 2, one per structural mode), each inside its frame;
  - their three **nested bills** (2 of 2: the shells are item 3, two off; the bed's three plates are nested as 1.1–1.3; inside the frame);
  - **TL-BS-001**, the shell.
- **A datum's frame is now counted among the page's filled bubbles.** The render had refused TL-BS-001 ("1 of 0 balloon bubbles drawn filled"), because a datum is drawn as a balloon and the render script counted only `balloon`s.
- **The options table: proposed, not landed** (OQ1).
- **Not done:** the other component sheets were not re-rendered (OQ2).

## Files

- **Step 5:**
  - `examples/toolroom-lathe/`: `babbitt-shell.cad` (new), `headstock.cad`, `lacking.cad`, `toolroom-lathe.cad`, `toolroom-lathe-made.cad`;
  - `crates/cad-vocab/src/{pack/feature.rs, pack/boolean.rs, problem.rs}`: `GrooveReach`, `face_at_end`, `SectionOnFace` (W0006);
  - `crates/cad-vocab/tests/section_on_face.rs` (new) and `register_a.rs`;
  - `crates/cad-engine/tests/toolroom.rs` and `impact.toml`;
  - `public-api/cad-vocab.txt`: one problem variant and its three fields; no function, so the budget is unchanged.
- **Conformance:** `conformance/1.1.4.toolroom.facts`.
- **Step 6:**
  - `crates/cad-engine/examples/coverage.rs` and `scripts/coverage-appendix.py` (new);
  - `scripts/check-item.sh` (the stage);
  - `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendix G, generated in place (rule 13). Nothing else in it changed.
- **Step 7:**
  - `crates/cad-freecad/src/emit.rs`;
  - `examples/toolroom-lathe/PROPOSED-options-table.dsl` (new);
  - `examples/toolroom-lathe/sheets/`: `babbitt-shell.{svg,pdf}` (new), and `ga-{huron,two-plane,direct-mount}.{svg,pdf}` and `ga-bill-{huron,two-plane,direct-mount}.{svg,pdf}` re-rendered.

## Tests

- **New:**
  - `section_on_face::a_groove_whose_section_ends_on_a_face_is_warned`: a section through and flush, and a blind one with its mouth on the face, each get W0006 at x 0; the same sections run from 1 mm outside get nothing.
  - `toolroom::the_babbitt_shell_is_a_pressed_lined_bearing_with_its_bond_noted` (kernel): `Built`; its four interfaces resolved; its four marks on the board, with their text read back.
  - In `the_three_are_mated_at_the_briefs_centre_height` (the made file):
    - both shells have no freedom;
    - the four shell mates and the spindle's two are `solved`;
    - the tail shell spans x −8 to 40 and the nose shell 260 to 308;
    - the spindle ends at x 334, on the shell's flange;
    - none of the five is in another.
  - `emit::a_datums_frame_is_counted_among_the_bubbles_a_page_fills`.
- **Changed, design facts moved by step 5 (Finding 1):**
  - the structure goes 18 → 20 instances, removed 92 → 104, mobility 10;
  - direct-mount goes 17 → 19 instances;
  - each configuration's whole mass is +0.5505 kg (the six masses in the test);
  - in the nested freedoms, the cross-slide now comes before the spindle;
  - the headstock's interfaces are renamed;
  - `register_a` now expects W0006 on the two T6 feed blocks (Finding 3).
- **The toolroom:** 26 of 26 green.
- **check-step, step 5:** green, 101 s, after two refusals (clippy's type complexity on a tuple, now `GrooveReach`; the ratchet's new variant, its baseline regenerated) and a stale impact map.
- **check-step, step 6:** green, 60 s.
- **check-step, step 7:** green, 610 s (the emitter's change ran the engine crate's kernel tests cold, 582 s).
- **Conformance, `--corpus toolroom --record`, after step 5:** `babbitt-shell` is new (51 facts).
  - The headstock's bore grew, so its volume and faces changed.
  - The structure has 20 instances (removed 104); the made file has 17 (removed 89) in each configuration.
  - The shells add instances, mates, interferences and masses.
  - The spindle stands 8 further out.
  - No mobility moved.
- **No re-record for steps 6 and 7.** Step 6 changes no build. Step 7 changes only the render script; every build script is the one it was.
- **T6 conformance: none.** The W0006 warning on the two feed blocks is the checker's, not a kernel fact.
- **check-item:** green on its first run, **160 s**. Conformance 0 differ: T6 48, the toolroom 40.

## The proposals

- **The balloon crowding** (step 5; the balloon Law 8 row, V&S "Balloons that touch or overlap"):
  - After every balloon on a view is placed (`balloon_place`: the tip on its instance's nearest drawn edge, the bubble `BUBBLE_OFFSET` up and right), a pass over the view's bubbles in bill order moves each bubble that lies within one bubble diameter of one before it.
  - It moves up the sheet by 1.2 diameters until clear. The tips stay on their edges and the leaders lengthen.
  - The read-back holds each bubble where the board put it. No word and no slot change.
  - Not landed: step 5 was full with the shells. The GA re-rendered at step 7 shows the case, the saddle stack's items 1, 7–9, 13 and 15–19.
- **`options-table`** (step 7; the ruling on cad-core-028 OQ5): see `PROPOSED-options-table.dsl`.
  - `( sheet -- )`, `:at`, `:labels`: a table with one row per configuration giving its name, its TCP, its whole mass, and its least support margin with the instance and the position.
  - The rows are kernel facts of every variant (Law 6; none of them is predicted), and each variant's page is emitted before any variant is built.
  - **Proposed: (a) filled at render.** The page carries an empty table, and `render` builds every variant (as it does) and then fills each page's table from the outcomes' facts before the GUI draws it, reading it back. No build script changes, so the store's hits stand.
  - **Not proposed: (b) a second build pass.** Each page would be re-emitted with the rows, built twice, and conformance would hash the second.

## Exit facts of standing ruling 5

- **Packs, this item:** `git diff 43507cc -- 'crates/cad-vocab/src/pack/*.dsl'` is empty. No signature changed, and no word was added.
- **The one signature relaxation of T7** is unchanged (`place :at` optional, T7.3).
- **T6 `.cad` files:** none edited. **T6 facts:** none moved. The two feed blocks now warn W0006 at check (Finding 3).
- **Toolroom facts moved:** as under Tests, at step 5 only.
- **Lexicon:** 87. **Check codes:** W0006 is new.

## Appendix G's untested-moves list, as it first stands

87 words, 4,251 uses, 192 mates. The eight pairs the joint reader joins all have a mate:

| Pair | T6 mates | Toolroom mates |
|---|---|---|
| bore – journal | 10 | 38 |
| face – face | 25 | 53 |
| face – shoulder | 5 | 8 |
| bolt-circle – bolt-circle | 6 | 15 |
| bolt-pattern – bolt-pattern | 6 | 15 |
| axis – axis | 2 | 0 |
| taper – taper | 0 | 7 |
| gear – gear | 0 | 2 |

The untested moves: 17 words under three uses, and one optional slot never used.
- **No uses:** `blank`, `fuse`, `cut`, `common`, `up-to`, `axis-through`, `ridges-of`, `smallest`, `from`, `fillet-of`, `cylinders`, `view`.
- **One use:** `relief`, `arc`, `horizontal`, `between`.
- **Two uses:** `linear`.
- **Never used:** `sheet :material`.

## Deviations (with reasons)

1. **Step 7 stopped at the options table, not at its box.** The word needs a cross-variant pass (above), which is a design choice for the owner, not a step.
   - I landed what step 7 could without it: the GAs and nested bills re-rendered with the shells, and the shell's sheet.
   - I did not re-render the other component sheets, because they would show the finish and note faults (Finding 4).
2. **Balloon crowding is proposed, not landed** (the prompt: "propose; land if box-sized"). Step 5's box went to the shells and W0006.
3. **Appendix G took two generator passes before it stood**, both mine, both before the commit:
   - the first counted `tbd part`'s `part` as a use of `part`, and so lost `tbd :envelope`;
   - the second reads each pack's `:names true` and skips the name that follows.

   The pairs table is the joint reader's, written in the script beside a note naming `Mating::of`, because that function is private to cad-board. A new pair in the reader needs a line in the script; `--check` does not catch that.
4. **W0006 is judged only where the solid is pads given by numbers.** A groove into a revolve or an import is not judged. Each toolroom groove is run 1 mm past already, so none warns.

## Findings (a finding does not change the plan)

1. **The machine's mass moves by design.** Each configuration gains 0.5505 kg: the two shells, less the bore grown from Ø60 to Ø76. The spindle stands 8 further toward the nose, on the shell's flange. Its axis is unchanged: y 100, z 360.
2. **The mate tree reaches an instance by the first path it finds.** With the tail shell instanced first, the spindle was placed through it (cylindrical), and the thrust face on the nose shell then failed as a loop, 52 mm apart. Instancing the nose shell first fixed it. The order of instances in a source decides which mate places and which verifies; the V&S says the tree is grown from the grounded instance, not in what order. It is worth a line in the V&S, which is the owner's.
3. **Two T6 files warn W0006:** `feed-bearing-block.cad` and `feed-half-nut.cad`. Each bore is turned flush with its end face. Their T6 facts have held at 0 differ, but they are hits from the run store, not fresh builds. I left both files as they are (OQ3).
4. **Two faults from step 4, found by rendering.** Step 4 read back only each finish's state and the text in its saved symbol, and a note's text and place in the document, so neither fault was caught.
   - **The GUI does not draw the finish symbols.** The `DrawViewSymbol` exists, with its SVG and its state, but there is no trace of it in the exported page.
   - **A note stands centred on its `:at`, not starting at it.** The gloss says "its first line's start". TL-BS-001's bond note runs off the sheet's left edge and over the title block.
   - TL-BS-001 is committed as rendered, so the faults are visible (OQ2).
5. **The render's bubble count is now right for datums.** Every sheet with a `datum-mark` would have been refused at render since step 4. None had been rendered since then.

## Open questions

1. **OQ1: the options table.** Land `options-table` as proposed, filled at render (a), in -R5? Or do the rows come from a second build pass (b)?
2. **OQ2: the two step-4 faults.** Fix both in -R5 before the component sheets are re-rendered? That is the finish symbol drawn by the GUI (probed first), and a note placed from its start. The re-render covers the seven sheets with marks (bed, flush-table, headstock, huron-base, powered-carrier, rear-carriage, spindle), and Radford and QSM-housing sheets if wanted.
3. **OQ3: the T6 feed blocks.** Run their bores 1 mm past the faces (a T6 change, named, their facts re-recorded)? Or leave them warned?
4. **OQ4: balloon crowding.** Land as proposed in -R5?

## T7 exit's act list as it stands (T7.5b before it)

- **T7.5, to close (-R5):**
  - the options table (OQ1);
  - the two step-4 faults (OQ2);
  - the component sheets re-rendered with their marks;
  - the balloon crowding (OQ4);
  - the GAs re-rendered with their tables.
- **Then T7.5b, the gearbox drawn:** the `dog` row, the cassette re-laid (the cavity grown, module 0.8), the nine ratios checked against the A17 lets, its sheet.
- **check-exit** over the toolroom lathe and the T6 lathe: not run, because T7.5 is open.
- **Conformance:** re-recorded for the toolroom at step 5.
- **The brief's revision record** (the owner's):
  - A17 (the gearbox);
  - A18, the clamp torque, tbd;
  - the shell figures new to `lacking.cad` (Ø76, Ø96, 8);
  - the headstock's `machined` GAP (`headstock.cad:5`, line-bored in situ), still a GAP line.
- **The V&S rows the owner may retire or amend:**
  - the blind-turned-socket Law 8 row (W0006 now says it at check);
  - the balloon row, once the crowding lands.
- **README:** the toolroom lathe as the hero, the generic lathe as the first demo.
- **v0.3.0,** tagged by the owner.

## Timing

| Step | Clock | Working | Gate | Result |
|---|---|---|---|---|
| 5 | 12:34–12:50 | ~13 min | check-step 1 + 5 + 101 s; toolroom tests ~4 min | landed, inside the box |
| conformance (5) | 12:50–12:55, in the background | — | 259 s | 0 differ after the record |
| 6 | 12:50–12:55 | ~5 min | check-step 60 s | landed, inside the box |
| 7 | 12:56–13:12 | ~10 min | render 17 s (refused) + 117 s; check-step 610 s | in part; a STOP for OQ1 |
| check-item | 13:12–13:15 | — | **160 s**: check-all 128, conformance 21, coverage-appendix 5, substrate-map 2, lexicon-appendix 2, demos 2 | green |

## Cleanup

- **Removed:** my `/tmp/r4-*.log` logs, `/tmp/cov.tsv`, `/tmp/cov.err`, and a scratch test I had written into `crates/cad-engine/tests/` to scan every example for W0006 (it was removed in the same command that ran it, and never committed).
- **Kept:** `target/` (560 GB free, above the 200 GB line). The renders left no directory in the system temp directory; `cad-mcp render` removes its own.
- No other repository was touched.
