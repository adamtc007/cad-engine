## ID

cad-core-008 · branch `main` · HEAD `59ec380` (and this receipt's commit) · pushed: no · signed: no · tagged: no.

- **Parent:** EOP-DISPATCH-CAD-T4, the **T5.0** row (T4 close-out). It answers:
  - the rulings on cad-core-007 (2026-10-24): 1, 2, 3, 4, 5, 6;
  - register v0.2's Ruling column: REG-A1–A5 accepted under the REG-A1 conditions.
- **Commits:** one per step on `b109a22`, each `&&`-gated on `scripts/check-step.sh` except `87d80a6` (deviation 12). None amended.

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `f4539fb` | Appendix B rows REG-A1–A5, each red at `b109a22` and green on the kernel; gen-33 and gen-58 fixed as catalogue bugs with their rows |
  | 2 | `f61685a` | ruling 1: a dress-up whose edges end on, or lie on, an earlier dress-up's or cut's face is `NeedsRehearsal`; the four tier-3 contradictions are regression fixtures |
  | 3 | `2075521` | ruling 2: a face sketch is offered only where the board can state the face's frame, else `NeedsRehearsal`; tier 3 re-run |
  | 4 | `5d4bd04` | ruling 3: `section-view :through <instance> interface <name>`; the headstock's shells ballooned in it |
  | 5 | `1958eaf` | ruling 4: a balloon's edge attributed per instance from the kernel's own drawings; the box rule retired |
  | 6 | `216d823` | rulings 5, 6: `StepRecord`'s three ratios; register v0.3 from the records, the ruled subtracted |
  | 6 fix | `87d80a6` | v0.3's word counts labelled as the records' words |
  | 6 | `59ec380` | `docs/eop/EOP-REGISTER-CAD-001_v0.3.md`, the register's third run, written by the script at `87d80a6` |
  | — | this commit | this receipt |

- **Owner commits during the session:** none after `b109a22`. Nothing staged by the owner; checked before each commit.
- **Halt:** none. The lexicon stays at 80 words: `:through … interface …` is a named value on `section-view`, no new word.

## Done

1. **The catalogue (rulings 1, register v0.2).**
   - The five rows hold on the kernel under the REG-A1 conditions:
     - A1, a chamfer round the top: (+4,+8,+4,+4).
     - A2, a hole's rim chamfered (the lead-in): (+1,+2,+1,+1).
     - A3, a fillet round both ends of the sides, 2r < t: (+8,+16,+8,+8). At 4 mm on 8 mm it stays the kernel's.
     - A4, a block standing strictly inside the top: (+8,+12,+5,+6).
     - A5, a blind circle into an import's face: (+2,+3,+2,+3).
   - The checker judges each dress-up on the kernel's shape (`Dressed`) and records it on the board.
   - gen-33: a through pocket is `Cut::Through` only where it is known not to notch.
   - gen-58: its row is narrowed.
   - A dress-up meeting an earlier dress-up's or cut's face is `NeedsRehearsal` (a gap row in Appendix B).
2. **Face sketches (ruling 2).**
   - `Board::sketch_frame` states a face's frame from the pad's footprint prism before the kernel speaks, or says none.
   - `legal_moves` (the walker and the MCP answer's `faces`) offers a sketch at a corner only on a face so framed.
   - Tier 3, seed 20261024, refusals after the kernel spoke: **59 at the T4 exit (`2be31d8`), 62 at `f61685a`, 4 after** (C0041 3, C0004 1).
     - C0043, the face-frame refusal: 38 / 40 → 0.
     - 54 of 60 designs built, 0 contradicted.
3. **Sections and balloons (rulings 3, 4).**
   - The section's plane is placed after the mates are solved, from the instance's interface: a cylinder's axis plane, or a plane's own plane. A hole or an interface without geometry is refused, with why.
   - The kernel draws each instance alone, as each view a balloon is in draws it, and reports its edges. A balloon goes on an edge of its own instance, or is refused.
4. **The register (rulings 5, 6).**
   - `StepRecord::across_wall`, `depth_over_thickness` and `hole_over_wall`.
   - Register v0.3 reads no `.cad` file and subtracts what v0.1 and v0.2 ruled. A ruled proposal re-proposed in the written v0.3 fails `scripts/test_register.py`.
   - v0.3: 10 proposals ((a) 9, (b) 1), 62 not proposed, 1 ruled before (REG-D1).

## Files

- **cad-board:**
  - `src/{board,delta,operand,topology,framing (new),frame,footprint use in plate,balloon,drawing,drawing/in_view,interface,outline,select,table,lib}.rs`
  - `examples/euler_catalogue.rs`
- **cad-vocab:**
  - `src/{check,dressed (new),problem,lib}.rs`
  - `src/pack/{feature,boolean,drawing}.rs`, `src/pack/drawing.dsl`
  - `tests/{liveness,plate}.rs`, `tests/walk/mod.rs`
- **cad-freecad:** `src/{emit,topology}.rs`, `tests/emit.rs`
- **cad-lower:** `src/{model,lower,lib}.rs`, `tests/lower.rs`
- **cad-engine:**
  - `src/{build,outcome}.rs`
  - `tests/{catalogue (new),contradictions (new),records (new),assembly_drawing,dressed,engine,headstock_layout,interfaces_example,references}.rs`, `tests/corpus/mod.rs`
- **cad-mcp:** `src/answer.rs`, `tests/stdio.rs`
- **Examples and demos:** `examples/headstock.cad`; `demos/headstock/README.md`, `demos/spindle-housing-drawing/README.md`
- **Conformance:** `conformance/1.1.4.facts`
- **public-api:** `budgets.txt`, `cad-board.txt`, `cad-engine.txt`, `cad-lower.txt`
- **scripts:** `register.py`, `test_register.py`, `check-exit.sh`
- **Generated, by their scripts:**
  - V&S Appendix B (`scripts/euler-catalogue.py`);
  - `docs/eop/EOP-REGISTER-CAD-001_v0.3.md` (`scripts/register.py proposals --version 0.3`).
  - No other file in `docs/eop/` was touched.

## Tests

- **check-step:** green after each step's change, before its commit.
- **check-item:** **green** at `59ec380`, one run, 11 min 30 s.
  - check-all, debug and release: **1572 passed, 0 failed, 24 ignored.** It was 1522 / 0 / 24 at cad-core-007, so the count only grew (+50).
  - Conformance: 27 examples, 0 facts differ.
  - `demos/run.sh all`: green.
  - Both appendix `--check`: green.
  - `test_register.py`: 11 passed (was 7), the v0.3 guard among them, run against the written file.
- **Red then green:**
  - `catalogue.rs`: 7 tests, red at `b109a22` (proved in a worktree), green on the kernel.
  - `contradictions.rs`: gen-4, gen-6, gen-33 and gen-58 are now `NeedsRehearsal` or predicted-and-agreeing. A chamfer after a fillet is `NeedsRehearsal`.
  - `records.rs`: red at `1958eaf` (no such methods). Green at:
    - r/t 3/8 = 0.375;
    - depth 4/20 = 0.2 and hole Ø8/20 = 0.4;
    - a rectangle's depth 6/20 = 0.3, with no hole ratio;
    - a shank from the floor Ø7/14 = 0.5;
    - a circle on a datum plane with no ratio.
  - `assembly_drawing.rs`: a section through an interface is cut on its plane or refused with why. The end view's shell-1 balloon is now refused, as in the front view; before, it was put on the cap's edge.
- **Conformance changes, each where a ruling moves a fact.** The facts were re-recorded headless.
  - Step 1 (1940 → 1934 facts):
    - **spigot-cap-import:** `feature.doweled.hole` settled → predicted (A5); its needs-rehearsal row gone; liveness 2 → 1.
    - **spindle-housing-choice:**
      - `feature.block` settled → predicted (A4);
      - `feature.flange-edges` settled → predicted (A3);
      - `feature.bore` predicted → settled (the gen-33 fix: a through pocket after the block is not known not to notch);
      - liveness 2 → 1, `needs-rehearsal.bore` added.
    - **spindle-housing-drawing, -dressed, -interfaces:** `feature.lead-in` settled → predicted (A2); needs-rehearsal rows gone; liveness 1 → 0. -dressed: `kernel_budget` repeated 1 → 0.
    - **headstock-parts:** `needs-rehearsal.housing.lead-in` gone; liveness 1 → 0.
  - Steps 2 and 3: no fact changed.
  - Step 4 (1934 → 1936, headstock only):
    - changed: `export.headstock.dxf`, `fcstd.Assembly.FCStd.Document.xml`;
    - added: `fcstd.Assembly.FCStd.FCPAT.pat`, `fcstd.Assembly.FCStd.simple.svg` (the section's hatch).
  - Step 5: headstock `fcstd.Assembly.FCStd.Document.xml` changed (the balloons on the kernel's edges).
  - Step 6: none (the record is not a fact).
- **Budgets:** one line per change.
  - **cad-board 312 → 313** (step 3): `Board::sketch_frame`, the face's frame before the kernel speaks.
  - **cad-board 313 → 314** (step 4): `Board::place_section`, the section's plane once the mates are solved.
  - **cad-board 314 → 315** (step 5): `ViewGeometry::with_own`, each instance's own drawing.
  - **cad-engine 57 → 60** (step 6): the three `StepRecord` ratios.
  - Step 1's `Board::dressed` and `boss` fitted under 312: the ratchet passed without a raise. Its new `Dressed` operand enum sits beside `Cut` and `Meeting`.
  - Baselines changed:
    - cad-board: +28 lines (`Dressed`, `Board::{dressed, boss, sketch_frame, place_section}`, `ViewGeometry::with_own`);
    - cad-lower: +11 (`OwnDrawing`, `Drawing.own`);
    - cad-engine: +3.
  - Clusters: only cad-lower `model` grew, 33 → 34 names (`OwnDrawing`). It is the document model, on rule 14's list. The other review lines are as justified at cad-core-007.
- **Build+test time per step:** under 20 min each. Nothing is left over.

## Deviations (with reasons)

1. **`sketch_frame` is conservative.** It frames a pad's face only while every later step is a cut strictly inside the pad's outline, or a boss. After a dress-up, or a cut reaching the face's edge, the face is unframed and the sketch on it is `NeedsRehearsal`. A frame stated on a face whose edges changed would be a guess (Law 12).
2. **An unframed face is offered a centre circle (`centre-of`) only, never a corner.** The centre comes from the kernel's face, not the frame, so the move stays legal without a frame.
3. **The MCP `legal_moves` answer gained a `faces` field:** each face's frame, or `needs-rehearsal`. It is how the move's standing reaches a client; the prompt did not name it.
4. **The section runs through the spindle's journal interface (`spindle-1 interface bearing-1`), not the shell's.** The shell's `bearing` is a composite interface without geometry, which the word refuses with why (open question 4).
5. **A balloon falls back to an edge its instance shares.** It prefers an edge only its own instance draws; where it has none in the view (shell-2 in the section: its outside lies in the housing's bore), it takes one it shares. With neither, it is refused, never put on another instance's edge.
6. **gen-4's and gen-58's fixtures end after their contradicted step.** Their later lines were refused at check (C0043) once ruling 2 landed, so they could not be kept whole.
7. **The ruled classes are taken narrowly:** a chamfer whose edges are one loop, and a fillet with two loops apart. Anything wider is still `NeedsRehearsal` until catalogued.
8. **Pads now record their footprint.** `sketch_frame` and A4 need it. The plate fixture gained `pad_footprint`.
9. **A vocab check without a kernel now leaves through pockets on unframed faces unpredicted.** This follows from ruling 2 (`liveness.rs` waiting 3, the stdio test's unpredicted 7).
10. **v0.3 does not run pattern (c).** A derived word is a sequence of the source's words, and v0.3 parses no source; it says so in its "not proposed" table. Every (c) proposal of v0.1 and v0.2 is ruled (open question 1).
11. **v0.3's family is the kernel's shape of a design's first solid** (its `AddSubShape` hash in the facts), not the source's blank. It reproduces the examples' families: the eight spindle housings are one. Tests' designs keep their name families, as at v0.2.
12. **Step 6 is three commits:** the code, a fix, and the generated register.
    - This way the register is stamped with the commit whose script wrote it.
    - The fix `87d80a6` changed only `scripts/register.py`'s labels. `test_register.py` was its gate, not check-step, which runs no Python.
13. **To write v0.3, I ran parts of check-exit individually** (not check-exit itself), with `CAD_CORPUS` set:
    - `register.py collect`;
    - `choice_example`, `import`, `rehearsal`;
    - `spindle_edits --ignored`;
    - the tier-3 differential run.
    - They took 175 s. Tier 3 again gave refusals C0041 3 and C0004 1 after the kernel spoke.
14. **check-step does not run a test file new in the step.** `records.rs` was run by name before its commit.
15. **check-exit now writes v0.3 to `target/register/`** instead of v0.2.

## Open questions

1. Should pattern (c) return reading the outline's word sequences (the board's tree), so it runs without the source, or stay off from v0.3?
2. "Hole diameter over wall" is read as D over the thickness of the wall the hole is cut into (the same thickness as depth's). Is that the ruled ratio, or the ligament to the nearest edge?
3. Framing a face after a dress-up (deviation 1): should a row be catalogued (a face whose edges were rounded keeps its frame from the prism), or should the kernel stay the judge?
4. Should a composite interface (the shell's `bearing`) carry a datum of its own, so a section can be taken through the shell rather than the journal?
5. Headstock's GUI conformance facts (the section's `simple.svg`, the balloons) were recorded headless. Should they be re-recorded with `--gui` at the T5 exit, or before?

## R/T

Open questions raised 5 · halt no · A.12 bumps 0 · Appendix B checks added 6 (REG-A1–A5 and the ruling-1 gap row; gen-33 and gen-58 fixed in their rows) · check-item green at `59ec380` (1572 / 0 / 24; conformance 27 examples, 0 differ) · lexicon 80 words.
