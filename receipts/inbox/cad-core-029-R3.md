## ID

cad-core-029-R3 — **T7.5, the machine whole**, the redo from step 4 (EOP-DISPATCH-CAD-T7 v0.1, the T7.5 row; "Rulings on cad-core-029-R2" OQ1–OQ3; standing rulings 1–7).
- Branch `main`, from `c225af0`. Not pushed, signed or tagged. Fusion is parked.
- **A STOP at step 4's box.** Step 4 is landed whole: the three words, their ops and pack entries in one commit, and the sheets' `;; GAP:` lines replaced. Steps 5–7 are not started. By the clock, step 4 ran 11:32–12:02. The code and the toolroom tests were green by 11:48. The rest went to check-step: two clippy refusals, then a 612 s run in which the engine crate's kernel tests ran cold (544 s), then two word-count assertions in cad-mcp, then the green 98 s run. That is 10 minutes past the box (Deviation 1), so I stopped after the step's commit and did not open step 5.
- The lexicon goes **84 → 87**.
- check-item: **green on its first run, 94 s.** Conformance: 0 facts differ in T6 (48 examples) and in the toolroom corpus (39).

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 4 | `f714910` | **`finish`, `datum-mark` and `note`** (drawing pack; `Op::Finish`, `Op::DatumMark`, `Op::Note`; Appendix F regenerated; `PROPOSED-<word>.dsl` records each as landed). They are one board record (layer 9: `Mark`, `MarkKind`), and each stands where the source places it with `:at`. **Checked at the word (C0094, new):** a finish's `:surface` is a process (`ground`, `lapped`, `honed`, `scraped`) or an ISO 1302 preferred `Ra`; a datum's `:letter` is one capital, not I, O or Q, once on a drawing (ISO 5459); a note is not empty. A finish or a datum is on faces as the view shows them (the dimension's reference check), or on an instance's interface in a view of the assembly. **Lowered:** the finish as the ISO 1302 symbol (the V closed by its bar, the long arm extended, the text over it), the datum as a square balloon ending in the filled triangle, the note as an annotation. **Read back:** each mark's state; a datum's and a note's text and place, held against the source (Law 6). The mark report is written only where there are marks, so no other script changes and every other run stays a store hit. **The sheets' GAP lines replaced** (Law 8 rows, below). | **Red:** `crates/cad-vocab/tests/marks.rs` without the words (`MarkId`/`MarkKind` absent). **Green:** with them, and the kernel's `a_finish_a_datum_and_a_note_are_drawn_and_read_back`. The toolroom's own lines were in the same state: each was a GAP comment because the word did not exist. |
| — | `789e38e` | Conformance re-recorded, toolroom corpus (under Tests). | — |
| 5–7 | — | Not started (the STOP). | — |

## Files

- `crates/cad-board/src/mark.rs` (new); `board.rs`, `lib.rs`, `outline.rs`, `table.rs`: the record, its id, its error, its outline entry.
- `crates/cad-vocab/src/`: `pack/drawing.dsl` (the three entries), `pack/drawing.rs` (`mark`, `finish_surface`, `datum_letter`), `check.rs` (dispatch), `lexicon.rs` (the ops, `BASE` 84 → 87, its tests), `pack.rs` (the counts), `problem.rs` (C0094 `Mark`).
- `crates/cad-lower/src/{model.rs, lower.rs, lib.rs}`: `PageMark`, `MarkShape`, `Drawing::marks`.
- `crates/cad-freecad/src/emit.rs`: the marks and `MARK_REPORT`. `tests/emit.rs` gains the new field.
- `crates/cad-engine/src/{build.rs, assembly.rs}`: each mark's state, and `marks_read_back` in both build paths.
- **Tests:** `crates/cad-vocab/tests/marks.rs` and `crates/cad-engine/tests/marks.rs` (new); `crates/cad-mcp/tests/stdio.rs` (87 and 88 served); `crates/cad-engine/tests/impact.toml`.
- `examples/toolroom-lathe/`: the ten sheets (`bed`, `flush-table`, `headstock`, `huron-base`, `powered-carrier`, `qsm-housing`, `radford-holder`, `rear-carriage`, `spindle`, `toolroom-lathe-made`), and `PROPOSED-{finish,datum-mark,note}.dsl` (new).
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendix F, regenerated in place by `scripts/lexicon-appendix.py` (rule 13).
- `public-api/{cad-board,cad-lower,cad-vocab}.txt`; `budgets.txt`: cad-board 347 → 356.
- `conformance/1.1.4.toolroom.facts`.

## Tests

- **New:**
  - `a_finish_a_datum_and_a_note_are_marks_on_the_sheet`: the board holds each mark with its kind, its view (none for a note), its place and what it is on.
  - `what_the_standards_do_not_say_is_refused`: C0094 for each of `Ra 0.7`, `polished`, `I`, `AB`, `a`, an empty note, and datum A twice.
  - `a_finish_a_datum_and_a_note_are_drawn_and_read_back` (kernel):
    - the three objects are of the right kinds;
    - the datum's leader ends in the filled triangle (EndType 6) and its frame is square (BubbleShape 5);
    - the symbol carries its text;
    - the build is `Built`, so every state and read-back held.
- **Re-read:** the served vocabulary is 87 words (88 with a file's one definition); the lexicon's labelled and unbound lists; the pack counts.
- **The toolroom tests:** all 25 green on the edited sheets (213 s, the changed parts run cold).
- **check-step:** green at 98 s, after the three red runs named under ID (two clippy, one with the two cad-mcp counts).
- **Conformance** (`--corpus toolroom --record`, after step 4): 83 facts moved, all hashes and liveness.
  - The ten sheets' documents have new hashes: each part's, the bed's and the powered carrier's assembly documents, and the parts' documents inside each of the made file's six configurations.
  - Each part's liveness gains two resolved references, the datum's faces and the finish's: flush-table 18 → 20, huron-base 23 → 25, radford-holder 11 → 13, headstock 10 → 12, qsm-housing 19 → 21, rear-carriage 9 → 11, spindle 20 → 22. The structure file and each configuration go 149 → 157.
  - No mass, volume, mobility, margin or interference moved.
  - **T6: none.**
- **check-item:** green on its first run, 94 s; conformance 0 differ in both corpora. Its ratchet's module review lines are as at -R2: none is new, because `Mark` lives in its own module `mark` (3 names).

## The machine's facts as numbers

Unchanged from cad-core-029-R2: step 4 marks sheets and moves no mass, mobility, margin or interference fact (conformance above). The six configurations' table there stands.

## The word proposals as landed

| Word | Signature | Named | Op | Example |
|---|---|---|---|---|
| `finish` | `( site view -- )`, also `( interface view -- )` | `:surface` text, `:at` position; `:as` required | `drawing-finish` | `plate top-of plate-views front-of finish :surface "ground" :at 0 mm 20 mm :as ground-a` |
| `datum-mark` | `( site view -- )`, also `( interface view -- )` | `:letter` text, `:at` position; `:as` required | `drawing-datum-mark` | `plate bottom-of plate-views front-of datum-mark :letter "A" :at 0 mm -20 mm :as datum-a` |
| `note` | `( sheet -- )` | `:text` text, `:at` position; `:as` required | `drawing-note` | `drawing note :text "Tighten the clamp screws to 25 N m" :at 20 mm 40 mm :as torque-note` |

- **Where each stands.** A finish's and a datum's `:at` are in the view's coordinates about the view's centre, as a dimension's `:offset` is. For a datum, `:at` is the triangle's point, and its frame stands 10 mm above it in the view. A note's `:at` is in mm on the sheet.
- **Not geometry-placed.** The board does not put the triangle on the face's drawn edge as it puts a balloon's tip. What the mark is on is checked; where it stands is the source's (Deviation 2).
- **No `:binds`.** The words take nothing the board rules on before or after their operands, so they bind no `Word`; their operands are checked in the word. `frame-at` and `density` are the same.

## Exit facts of standing ruling 5

- **Packs, this item:** `git diff c225af0 -- 'crates/cad-vocab/src/pack/*.dsl'` adds the three entries in `drawing.dsl` and nothing else. No other signature changed.
- **The one signature relaxation of T7** is unchanged (`place :at` optional, T7.3); none was added.
- **T6 `.cad` files:** none edited (`git diff c225af0 --stat -- 'examples/*.cad'` is empty). **T6 facts:** none moved.
- **Toolroom facts moved:** as under Tests.
- **Lexicon:** 87. The three new words are each one pack's (`drawing`), and the registry's one-pack test holds.

## Law 8 rows retired

Each row is a `;; GAP:` line replaced by the word, and each is covered by the toolroom test that builds its file and by `a_finish_a_datum_and_a_note_are_drawn_and_read_back`.

| File | Retired (§) | Now |
|---|---|---|
| `flush-table.cad` | the ground primary datum (§5.2, §5.4), three GAP lines | `datum-a` (A) and `ground-a` on `plate top-of` |
| `huron-base.cad` | the primary datum, "ground" (§5.2, §5.4) | `datum-a` and `ground-a` on `foot bottom-of`, plus `clamp-note` (§5.5, §5.9.1) |
| `radford-holder.cad` | the same | on `block bottom-of` |
| `headstock.cad` | the same | on `base-plate bottom-of` |
| `qsm-housing.cad` | the same | on `cassette.cassette-face face-of` |
| `rear-carriage.cad` | the same | on `upright front-of` |
| `spindle.cad` | the bearing journals as the datum, "ground" (§5.2, §3.1) | on `spindle.bearing-front face-of` |
| `bed.cad` | the primary datum, "ground" | on `top-1.front-way` (an instance's interface, assembly view) |
| `powered-carrier.cad` | the receiver datum (§5.9); the CoG note (§5.9.2) | `datum-a` on `body-1.receiver-face`; `cog-note` |
| `toolroom-lathe-made.cad` | GA datums A and B (§5.2); "ground" (§5.4); the stiffness note (§5.7, §5.9.3) | `datum-a` on `flush-1.flush-table`, `datum-b` on `flush-1.fp1-pin-round`, `ground-a`, `stiffness-note` |

**Still GAP lines, not this step's:**
- `bed.cad:9` and `bed-top.cad:6`: "finish-machined after assembly" is a process order, `machined`, not a mark.
- `headstock.cad:5`: line-bored in situ.

## Appendix G's untested-moves list

It does not stand yet: Appendix G is step 6's, not reached.

## The brief's figures this item lacked

- **No torque figure for the clamp bolts.** The torque note the prompt names stands on the Huron base as what the brief says (§5.5 the tertiary restraint, §5.9.1 clamped before the motor runs). The brief gives no N·m for the clamp screws, and I invented none (OQ2).
- **No bond note.** The bond note belongs to the Babbitt shells, which are step 5's; it was not written.
- **Each mark's `:at` is mine:** a place on the drawing, not a brief figure, chosen clear of the view's centre.

## Deviations (with reasons)

1. **Step 4 ran 10 minutes past its box.** The work itself was inside it: the code and the toolroom's 25 tests were green by 11:48. Then:
   - check-step refused twice on clippy (a wildcard arm over `Value`, a function after the test module), a few seconds each;
   - the 612 s run reran the engine crate's kernel tests cold and found the two cad-mcp word counts;
   - the green run took 98 s.

   I committed the step rather than leave it uncommitted at the box. The only change after the box was the two count assertions the gate found. I did not open step 5.
2. **A mark stands where the source places it (`:at`), not where the board finds the face in the view.** Placing a finish's or a datum's triangle on the face's drawn edge is the balloon's machinery (the kernel's view edges, the instance drawn alone), and that is more than the box held. What a mark is on is checked: a face's reference as a dimension's is, or an instance's interface in an assembly view. A mark that stands off its face is a drawing a reader would see, not a wrong fact. **Proposal:** give `:at` to the board when a sheet needs it, as the balloon's tip.
3. **The finish symbol's place is read but not held.** A DrawViewSymbol takes its view's place through the view's group, so the emitted Python computes its page position (`on_sheet`). Its state is read; its text is in its SVG and is asserted on the saved document. The datum's and the note's text and place are held against the source.
4. **One record for three words.** `Mark` with a `MarkKind`, not three records: the three share a sheet, a place and a text, and differ only in what they draw.

## Findings (a finding does not change the plan)

1. **A part file's liveness counts the marks' references.** Each sheet gains two Resolved references, its datum's faces and its finish's, so the census of what a sheet points at grows with the marks, as it should.
2. **The kernel names its arrow ends in lower case** ("Filled triangle"). My first emit wrote "Filled Triangle", and the run refused it by name; the probe's enumeration is in the run log. This is a mapping fact, kept in cad-freecad (Law 13).

## Open questions

1. **OQ1: the box.** Step 4 ran 10 minutes past it, nearly all of it gate time. Go for steps 5–7 in -R4, each in its own box?
2. **OQ2: the clamp-bolt torque** (§5.5). Is there a figure for the brief? The note says what the brief says, and no number.
3. **OQ3: a mark's place** (Deviation 2). Should a datum's triangle be placed by the board on its face's drawn edge (as a balloon's tip), in step 7 or later? Or does the source's `:at` stand?

## T7 exit's act list as it stands (T7.5b before it)

- T7.5's steps 5–7 (this item), then **T7.5b, the gearbox drawn** (the `dog` row, the cassette re-laid, the nine checked against the A17 lets, its sheet).
- check-exit over the toolroom lathe and the T6 lathe: not run, T7.5 is open.
- Conformance: re-recorded (toolroom, at step 4).
- The brief's revision record: the owner's. It gains the A17 figures (the gearbox's 3 × 3 adopted; the cavity to grow) and the clamp torque if one is ruled.
- README: the toolroom lathe as the hero, the generic lathe as the first demo.
- v0.3.0, tagged by the owner.
- Fusion T5.4/T5.5 un-parked.
- Appendix G: step 6's, not standing.

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 68 |
| conformance | 20 |
| demos | 2 |
| substrate-map | 1 |
| euler-catalogue | 1 |
| lexicon-appendix | 2 |
| owner-text | 0 |
| register-test | 0 |
| **total** | **94** |

check-step: step 4 98 s green, after the red runs under Deviation 1 (one of 612 s). The toolroom conformance record after step 4 is not a gate stage.

## Cleanup

I removed my logs in `/tmp` (the toolroom runs, check-step, conformance, check-item, the baselines) and the probe script I wrote there to read the kernel's enumeration. `crates/cad-engine/target/engine-out/marks` (184 KB) is the new test's own output, inside `target/` like every test's. `target/` is kept: 563 GB free, more than the 200 GB that would call for `cargo clean`. No fuzz runs, no databases, no worktrees, and no other repository was touched.
