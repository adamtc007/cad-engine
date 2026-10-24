## ID

cad-core-009 · branch `main` · HEAD `0da00cd` (and this receipt's commit) · pushed: no · signed: no · tagged: no.

- **Parent:** EOP-DISPATCH-CAD-T4, the **T5.1** row (T5 close-out of the register). It answers:
  - the rulings on cad-core-008 (2026-10-24): 1, 4, 6;
  - register v0.3's Ruling column: REG-A1/A4–A8 as one row, REG-A2 with the apart condition, REG-A3, REG-B1 (A9 rejected: nothing to do).
- **Commits:** one per step on `4943258`, each `&&`-gated on `scripts/check-step.sh`. None amended.

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `235e1df` | Appendix B: the one through-circle row, the circular boss, the fillet of the sides after the top is chamfered; each red at `4943258`, green on the kernel |
  | 2 | `9b463b1` | check rule REG-B1: a fillet across a wall refused at check where r/t ≥ 0.5, C0085 |
  | 3 | `d080e6c` | register v0.4's script: proposals equal up to the face merged; pattern (c) from the outline; v0.1–v0.3 subtracted |
  | 3 | `5374974` | `docs/eop/EOP-REGISTER-CAD-001_v0.4.md`, the register's fourth run, written by the script at `d080e6c` |
  | 4 | `836d724` | the headstock's section through the shell's composite `bearing`, on the inscribed circle's axis |
  | 2 fix | `0da00cd` | `demos/spindle-housing-choice/README.md` states the facts REG-B1 moved (found by check-item) |
  | — | this commit | this receipt |

- **Owner commits during the session:** none after `4943258`. Nothing staged by the owner; checked before each commit.
- **Halt:** none. The lexicon stays at 80 words: C0085 is a check rule, no word was added.

## Done

1. **The catalogue (register v0.3 as ruled).**
   - **REG-A1/A4–A8, one row:** a circle pocketed through, sketched on a framed plane face, strictly inside it, leaving by one plane face, apart from every earlier cut → (+2,+3,+1,+3,0,+1), whichever face.
     - The checker judges it on the kernel's shape of the solid it goes into. The exit is the nearest plane facing the other way that holds the circle strictly inside it. No other face may meet the cylinder from the entry on, past the exit too, as a cut through all goes.
     - The checker records `NodeFact::Clear`. The board then judges it apart from the earlier cuts alone, since a dress-up's change to the faces is in the shape it was judged on. Its footprint is bounded entry to exit.
   - **REG-A3:** a circle padded strictly inside a framed plane face, nothing else meeting the cylinder it stands in, apart from every earlier cut → (+2,+3,+2,+3,0,0), judged the same way.
   - **REG-A2 with the apart condition:** the straight side edges of a pad, each ending at one end on a chamfer's two bevels and at the other on plain planes (`Dressed::OnBevels`) → (+3,+4,+1,+1,0,0) an edge.
     - Every dress-up the round meets must be a predicted one-loop chamfer, and every earlier cut apart from the edges; else `NeedsRehearsal`.
   - **Arcs on a face's boundary:** a face edged by an arc a fillet left is now judged. The circle is cleared by the arc's whole circle, and the parity ray is chosen to miss every arc's disc. Before, it was not judged.
   - **A T5.0 defect, fixed:** a face carried one feature past a cut lost its `carved` mark. The kernel's history names one step back, and that step's name was not read. It is now read, and the mark is carried down the history in cad-freecad's topology. Without the fix, a fillet of the sides after a chamfer and a hole was classed `Isolated`.
2. **REG-B1 (C0085).**
   - A fillet of a pad's sides at both its ends (`sides-of edges-of horizontal`, or all of them) of radius r on a pad t long is refused at check where r/t ≥ 0.5. r/t is the step record's ratio across the wall.
   - The message names the step, r, t, the ratio and the wall. `Board::wall_across` reads the reference's shape before the kernel.
   - The kernel agrees at the boundary (FreeCAD 1.1.4, 2026-10-24, 160×100×8, the eight horizontal side edges): 4 mm not done; 5 mm two solids, invalid; 3.99 mm valid.
   - The refused fillet stays on the board, so a choice point that sized it is still there. Its fork is refuted at check, at the intent tier with no kernel call, and the refutation is placed at the step the problem names.
3. **Register v0.4.**
   - **Merge:** pattern (a) proposals of one class but for where the sketch lies and what it went into, with one delta, are one row. The faces and the "into"s are listed. A merged row is subtracted where every proposal merged into it was ruled.
   - **Pattern (c) from the outline:** each level of the board's tree is read as its feature units in history order, each unit's class from its step's record.
     - A sequence is one unit, or two in a row, outside a derived word. A derived word's body is the collapsed node it is.
     - The names are those the source-read run gave: stock, drill-through, blind-bore, round-corners. No source is parsed.
   - **The run:** 0 proposals; 7 found again and subtracted as ruled; 90 items of evidence not proposed.
     - Subtracted: v0.3 REG-A1, REG-A9, REG-B1; v0.1/v0.2 REG-C1–C3 and REG-D1.
4. **The composite datum (ruling 4).**
   - `examples/headstock.cad` cuts its section with `:through shell-1 interface bearing`: five lobes, one interface. Its datum is the axis of the circle inscribed in them, Ø40. The shells are ballooned in it as before.
   - The test asserts the datum is the inscribed Ø40, not a lobe's Ø48, and that the section's plane lies on its axis.

## Files

- **cad-board:** `src/{board,delta,operand,outline,table}.rs`, `examples/euler_catalogue.rs`
- **cad-vocab:**
  - `src/{dressed,problem}.rs`, `src/pack/feature.rs`
  - `tests/{across_wall (new),choices}.rs`
- **cad-freecad:** `src/topology.rs`
- **cad-engine:**
  - `src/{build,rehearse}.rs`
  - `tests/{catalogue,contradictions,choice_example,rehearsal,assembly_drawing}.rs`
- **cad-mcp:** `tests/stdio.rs`
- **Examples and demos:** `examples/headstock.cad`; `demos/headstock/README.md`, `demos/spindle-housing-choice/README.md`
- **Conformance:** `conformance/1.1.4.facts`
- **public-api:** `budgets.txt`, `cad-board.txt`, `cad-vocab.txt`
- **scripts:** `register.py`, `test_register.py`, `check-exit.sh`
- **Generated, by their scripts:**
  - V&S Appendix B (`scripts/euler-catalogue.py`);
  - `docs/eop/EOP-REGISTER-CAD-001_v0.4.md` (`scripts/register.py proposals --version 0.4`).
  - No other file in `docs/eop/` was touched.

## Tests

- **check-step:** green after each step's change, before its commit.
- **check-item:** **green** at `0da00cd`, on its second run, about 13 min.
  - check-all, debug and release: **1588 passed, 0 failed, 24 ignored.** It was 1572 / 0 / 24 at cad-core-008, so the count only grew (+16).
  - Conformance: 27 examples, 0 facts differ.
  - `demos/run.sh all`: green.
  - Both appendix `--check`: green.
  - `test_register.py`: 14 passed (was 11), none skipped.
  - **The first run failed** (deviation 6).
- **Red then green:**
  - `catalogue.rs`, 5 new kernel tests:
    - red at `4943258` (the four positive ones failed, the kernel's cases held), proved in a worktree;
    - green on the kernel: through each of five faces of a chamfered and filleted block, and of a bossed one; the boss on three faces; the sides' fillet at r 1 and 3 on a 2 mm bevel.
    - The fillet beside a hole near a corner is checked on the board only: it is not predicted.
  - `across_wall.rs`, 2 check-only tests:
    - red before the rule (no C0085), green after;
    - refused at 5 mm and 4 mm on 8; not refused at 3 mm, at a chamfer, or at the top's edges.
  - `test_register.py`, 3 new tests:
    - v0.3's six through-circle rows (two designs each) are six in v0.3 and one in v0.4. The merged row is subtracted with all six ruled and stands with five.
    - (c) from the outline, with the sources replaced by garbage.
    - The written v0.4 re-proposes nothing v0.1–v0.3 ruled. With 0 proposals in the file, this passes trivially for now.
  - `assembly_drawing.rs`, the composite section: **no red** (deviation 5).
- **Moved expectations, each where a ruling moved a fact:**
  - `contradictions.rs`: gen-4 `ft4` settled → predicted and agreed (REG-A2).
  - `catalogue.rs`: the 4 mm fillet now asserts C0085.
  - `choice_example.rs`, `rehearsal.rs`, `stdio.rs`, `choices.rs`: the 5 mm refuted at check, not by the kernel. That changed its refutation text, its tier and calls (0), and the 3 mm fork no longer shares a prefix (budget 4/50 → 2/50).
- **Conformance changes.** The facts were re-recorded headless after each step; 1936 facts throughout.
  - Step 1: none (no example falls in the new classes).
  - Step 2: spindle-housing-choice only: `choice.flange-edges`, `fork.0`, `fork.1`, `kernel_budget` (4/50 → 2/50), `rehearsal_budget`.
  - Step 3: none.
  - Step 4: headstock `fcstd.Assembly.FCStd.Document.xml` (the section's reference). The shell's datum is coaxial with the journal, so the DXF and SVG are as they were.
- **Budgets:** one line per change.
  - **cad-board 315 → 316** (step 2): `Board::wall_across`, the pad whose wall a fillet goes across.
  - Baselines changed:
    - cad-board +4 lines: the variants `Dressed::OnBevels`, `NodeFact::Clear`, `Step::OnBevels`, and `wall_across`;
    - cad-vocab +7: `ProblemKind::FilletAcrossWall` and its fields.
  - No other crate's budget moved; the clusters are as at cad-core-008.
- **Build+test time per step:** under 20 min each. Nothing is left over.
- **The corpus for v0.4** was rebuilt in 199 s, as in deviation 13 of cad-core-008: `register.py collect`, then `choice_example`, `import`, `rehearsal`, `spindle_edits` and the tier-3 differential with `CAD_CORPUS` set.
  - The differential: 60 designs, 54 built, 177 predicted, 58 settled, **0 contradicted**.
  - Refused after the kernel spoke: C0041 3, C0004 1.

## Deviations (with reasons)

1. **REG-A2's condition is read narrowly.** The register's class was "into a pocket through of circle", but both designs in its evidence (gen-23, gen-44) had the top chamfered first, and that is what makes the delta (+3,+4,+1,+1) an edge.
   - The row is the sides after the top is chamfered round: one end on a bevel corner, the other plain, and every earlier cut apart (the ruled condition).
   - Both ends on bevels, or a top filleted rather than chamfered, stays `NeedsRehearsal`.
2. **The merge drops "into" as well as the face.** v0.3's six differ in where they were sketched and in what they went into. Merging on the face alone leaves three rows, not one. The ruled row states neither, so the merged row lists both and conditions on neither.
3. **A face edged by a fillet's arc is now judged "strictly inside".** Before, it was refused outright. That widens REG-A5 (blind into an import's face) in the same way. No conformance fact moved.
4. **The `carved` fix is in cad-freecad's topology, a T5.0 defect, not a ruling.** It only makes dress-ups more conservative (a carried bevel counts again), except where the new REG-A2 row applies.
5. **Step 4 has no red.** The new test passed at `4943258` too, built from clean in its own target directory.
   - A part's bore interface over several faces has taken the circle inscribed in them as its cylinder since T4.2 (`parts.rs`, `ElementSet::one_circle`), and the section word cuts on a cylinder's axis.
   - cad-core-008's deviation 4 ("refused, no geometry") was wrong. Open question 4 there rested on it.
   - The step moved the example and its README, and the test holds the datum.
6. **check-item's first run failed and was re-run.** The spindle-housing-choice demo was red: its README still stated the kernel's refutation and 4/50, which step 2 moved.
   - Fixed in `0da00cd`, not by amending `9b463b1`.
   - The first run's log showed exit 0 through my `time` wrapper even though the script had stopped at the demos. The second run's status was read from the script itself.
7. **Step 3 is two commits:** the script, then the file it wrote. This way the register is stamped with the commit whose script wrote it, as in cad-core-008 deviation 12.
8. **The early red runs in the worktree reused main's build output.** Cargo hashes identical workspaces alike, so `/tmp/wt-4943258` with the shared target took main's fresh artefacts.
   - Step 1's two red runs are still valid: main's code was then `4943258`'s, with only the copied tests added.
   - Step 4's red attempt used its own target directory.
9. **C0085's fillet still goes on the board, and its fork is refuted at the intent tier** (`is_value_refusal` in the rehearsal). Otherwise the choice point it sized would be lost, and the whole design refused, not rehearsed.
10. **check-exit now writes v0.4** to `target/register/` instead of v0.3.

## Open questions

1. A part built inside an assembly carries no step record in the build answer, so v0.4's (c) reads its units as `?` and does not match them (most of the 90 "not proposed"). Should an assembly's parts' steps carry their records, so the register can read the lathe and the headstock?
2. REG-B1 judges "across the wall" by the reference's shape (`sides-of edges-of horizontal`, or all the sides' edges). Should it also catch a set of edges named otherwise (by provenance, `fillet-of`, a pick) that reaches both ends, judged on the kernel's shape after the first round?
3. The REG-A2 row covers one bevelled end only (deviation 1). Should both ends bevelled, or a top filleted, be catalogued when the register finds them, or stay the kernel's?

## R/T

Open questions raised 3 · halt no · A.12 bumps 0 · Appendix B checks added 3 (REG-A1/A4–A8 one row, REG-A2, REG-A3) · check rules added 1 (REG-B1, C0085) · check-item green at `0da00cd` (1588 / 0 / 24; conformance 27 examples, 0 differ) · lexicon 80 words.
