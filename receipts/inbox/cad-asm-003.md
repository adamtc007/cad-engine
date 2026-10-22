## ID

cad-asm-003 · branch `main` · HEAD `5e5c279` (four step commits and one step-2 follow-up on the owner's `de05ef1`) · pushed: no · parent: EOP-DISPATCH-CAD-T3 item **T3.3** (rehearsal limits), tranche T3. It carries cad-asm-002 rulings 1, 3, 4 and 5.

No owner commit landed during the session; AGENTS.md, the dispatch and the V&S were as read at `de05ef1` throughout.

## Done

| Step | Commit | What |
| --- | --- | --- |
| 1 | `583a8a6` | **The carried rulings.** A bolt layout alone is prismatic (5), and the slide left is named "along the holes" in mobility. It is fixed (6) only with its seat face. A mate on an interface that a made part's own build left unresolved is Pending, with a query on the mate saying which interface of which instance. An interface a tbd part exposes is named within that part: the checker takes `<part>.<name>` for clashes and queries, the part offers it as `<name>`, and an assembly addresses it as `<instance> interface <name>`. Two parts may both offer `journal`, and C0019 fires only within one part. A tbd part may declare `:fit` on what it exposes, and the fit is reported; the layout keys are still refused for a tbd part. |
| 2 | `b66460a` | **Choice points.** The reader folds `lit :or lit [:or lit]` into one `Choice` token of two or three alternatives of one unit (length, diameter, angle or count). What is not a choice point is refused at the `:or` (C0074), and the first literal stands alone. The checker takes the alternative a selection names (`check_chosen`; the first by default). It records a choice point on the board (layer 0, a `choice-for` edge to its step) with its alternatives, its unit, and later the alternative that settled it. The step is the word that takes the value; a word that only passes the value on (`at` making a point) hands it to its output, and a value used inside an open sketch belongs to that sketch. Two choice points in flight at most: a third is refused, naming the two (C0075). A choice point inside a definition is refused. |
| 2+ | `5e5c279` | **Follow-up:** a `:or` after a named value (`:at 0 mm :or 5 mm`) is refused as C0074, naming the key. Before, it was misread as a missing value plus a stray length. |
| 3 | `5342546` | **Rehearsal** (`rehearse.rs`). A design with choice points is built fork by fork, each fork being the existing round loop with one selection. The checker refutes at the intent tier with no kernel call; the kernel refutes at the realised tier. The choice settles by the first alternative in written order whose fork ends without failure. With two choice points the earlier step is the outer loop, and a fork refuted at a step before the later choice point skips that point's remaining alternatives. With no survivor the build fails with `NoSurvivor`, naming each alternative's refutation. Every fork is kept in `Outcome::rehearsal` with its facts, the chosen one is marked, and the board's choice point records `Settled(n)`. Kernel calls are counted against the build's budget (`CAD_REHEARSAL_BUDGET`, default 50; `build_file_within` to give one). Past it the build fails with `RehearsalBudget`, naming the choice point the fork was moving. A part's choice points settle in that part's own build, under the assembly build's one budget. A design with no choice point takes the old path unchanged. |
| 4 | `f5477dd` | **The example and tests.** `examples/spindle-housing-choice.cad` joins the conformance suite with its settled facts. The engine tests (a)–(e), and the MCP build answer with `choices`, `forks` and `rehearsal_budget`. `legal_moves` at a choice point's step lists the alternatives as its `fills`. The env var is read by the server's own process. `docs/zed-context-server.md` and the build tool's description are updated. |

**No halt.**
- **Branching is only where the author wrote it.** The runtime takes alternatives only from the `Choice` token, and `legal_moves` offers nothing else.
- **Every settlement is by verification against facts.** A fork is kept only if its rounds end with no failure (predicted == reported, the body valid, every feature ok). Nothing else ranks the alternatives.

### How "in flight" is read

A part's history is linear: each feature rests on the body before it. Every later step therefore depends on an earlier choice point, so it stays in flight until its part's build settles it. In practice that means at most two choice points per design file.

A part file's choice points settle in that part's build, before the assembly that names it is checked again. So they are never in flight across the sub-assembly boundary.

## Files

- **Step 1:** `crates/cad-board/src/{mate,solve}.rs`, `crates/cad-vocab/src/pack/{assembly,interface}.rs`, `crates/cad-vocab/src/problem.rs`, `crates/cad-vocab/tests/mates.rs`, `crates/cad-engine/tests/holes.rs`.
- **Step 2:**
  - new: `crates/cad-board/src/choice.rs`, `crates/cad-vocab/src/choice.rs`, `crates/cad-vocab/tests/choices.rs`;
  - changed: `crates/cad-board/src/{board,kinds,lib,table}.rs`, `crates/cad-vocab/src/{check,lib,problem,reader}.rs`, `crates/cad-vocab/tests/plate.rs`;
  - surface: `public-api/{budgets.txt,cad-board.txt,cad-vocab.txt}`.
- **Step 2 follow-up:** `crates/cad-vocab/src/check.rs`, `crates/cad-vocab/tests/choices.rs`.
- **Step 3:**
  - new: `crates/cad-engine/src/rehearse.rs`, `crates/cad-engine/tests/rehearsal.rs`;
  - changed: `crates/cad-engine/src/{build,assembly,lib,outcome}.rs`, `crates/cad-mcp/src/answer.rs`;
  - surface: `public-api/{budgets.txt,cad-engine.txt}`.
- **Step 4:**
  - new: `examples/spindle-housing-choice.cad`, `crates/cad-engine/tests/choice_example.rs`;
  - changed: `conformance/1.1.4.facts`, `crates/cad-engine/examples/conformance.rs`, `crates/cad-engine/src/rehearse.rs`, `crates/cad-mcp/src/server.rs`, `crates/cad-mcp/tests/stdio.rs`, `docs/zed-context-server.md`.
- **Receipt:** `receipts/inbox/cad-asm-003.md`.

## Tests

The gate `scripts/check-all.sh` is green. There are **564 passed, 3 ignored** in each of debug and release (541 before). The 23 new tests:

| File | New |
| --- | --- |
| vocab `mates.rs` | 3 |
| vocab `choices.rs` | 5 |
| board (`choice`, `solve`) | 2 |
| engine `rehearsal.rs` | 4 |
| engine `rehearse.rs` units | 2 |
| engine `choice_example.rs` | 4 |
| mcp `stdio.rs` | 3 |

**Ratchet:** `cad-board 275/275  cad-engine 35/35  cad-freecad 16/16  cad-lower 5/5  cad-mcp 10/10  cad-vocab 66/66`.

| Crate | Budget | Added |
| --- | --- | --- |
| cad-board | 269 → 275 | `ChoicePoint::new`, `name`, `step`, `unit`, `alternatives`, `settled` |
| cad-engine | 33 → 35 | `Outcome::rehearsal`, `build_file_within` |
| cad-vocab | 65 → 66 | `check_chosen` |

Each raise has its reason on its budget line.

**Conformance:**
- 13 examples, 0 facts differ from the re-recorded baseline.
- The re-record adds only the new example's 45 facts; the other 12 examples' facts are unchanged.
- `--repeat 3`: byte-stable, yes.

### Budget numbers for each test

| Test | Forks (kernel calls, shared prefix rounds) | Budget |
| --- | --- | --- |
| step 3: settles (inline, no bore) | 5 mm (2, 0) refuted; 3 mm (1, 1, plus 1 repeated round) chosen | 3/50 |
| step 3: no survivor, `5 mm :or 6 mm` | 5 mm (2, 0); 6 mm (1, 1); both refuted | 3/50 |
| step 3: budget 1 | 5 mm's prefix spends it; fails naming `flange-edges` | 1/1 |
| step 3: no `:or` | not rehearsed | none |
| (a) the example | 5 mm (2, 0) refuted; 3 mm (2, 1) chosen | 4/50 |
| (b) two in flight, flange edges and bore | (5 mm, Ø40) (2, 0); (5 mm, Ø42) (1, 1); (3 mm, Ø40) (2, 1) chosen | 5/50 |
| (b) a third in flight | refused at check (C0075), no kernel call | none |
| (c) no survivor | as in step 3 | 3/50 |
| (d) `CAD_REHEARSAL_BUDGET=1` on (a), engine and MCP | fails, `rehearsal_budget` on `flange-edges` | 1/1 |
| (e) the example's document over two builds | equal after normalisation; plain designs 0 differ | 4/50 each |

The (a) refutation, recorded as a fact: "the kernel's body is not one valid solid (valid False, solids 1)".

**GUI mode was not needed.** Nothing in this item renders; every test runs headless.

## Deviations (with reasons)

1. **Refuted forks list no feature facts.** A fork refuted by the kernel goes through the existing `failed` path, which keeps no features, so its `features` list is empty and its `volume` is `None`. The refutation carries what the kernel read back (valid False, solids 1). Keeping the partial facts would have meant changing every failure path of the loop.
2. **A body-level refutation names no step, so it does not prune.** The emitter reports validity for the body, not per feature. In (b) the (5 mm, Ø42) fork is therefore played as well: 3 forks, 5 calls, where 2 forks would do if the refutation could be placed at the fillet. Reporting validity per feature would change the emitted script and its recorded facts, so I left it.
3. **"Only the dependent steps re-run" works by remembering kernel runs.** Each kernel call still recomputes the whole document. A round whose lowered body was already run into the same directory is answered from that run, and the fork records it as `shared_rounds`. Rounds the plain loop repeats on an unchanged body, after it learns a fact, are answered the same way and recorded as `repeated_rounds`. Only rehearsed builds use this; plain builds call the kernel exactly as before.
4. **The budget counts part-body kernel runs only.** It is enforced only when a design has choice points. The assembly's own document run and GUI renders are not counted.
5. **Choice points are positional literals only.** A `:or` on a named value is refused (follow-up commit `5e5c279`), and so is a choice point inside a definition. One in an assembly file has no history step and is refused as such.
6. **`build_file_within` was added to the API.** Setting an env var inside a test process needs `unsafe`, which is forbidden. So the engine tests take the budget as an argument, and the `CAD_REHEARSAL_BUDGET` path is proved by spawning the `cad-mcp` binary with the variable set.
7. **`legal_moves` at a choice point needs its step on the board after a check alone.** The example's fillet step waits on the kernel, which is the existing behaviour for any edge reference, so a cursor there is still "no such feature". The MCP test uses a choice point on a pad's length.
8. **Three existing assertions changed, each because of a ruling:**
   - `holes.rs`: a tbd `:fit` was refused and is now accepted (ruling 5); a layout key is still refused.
   - `mates.rs`: `thin-journal` is back to `journal` (ruling 4), and an over-constraint message reads 11 where it read 12 (ruling 1: bolts now remove 5).
   - The `spindle.journal` bare-name test now uses the scoped name.
9. **The step 2 follow-up is a fifth commit.** It was found while writing this receipt and belongs to step 2.

## Open questions

1. **Should an invalid body be attributed to a step?** Per-feature validity in the emitted report would let rehearsal prune (deviation 2). It would change the emitted script and add recorded facts, which conformance would see as new.
2. **Should a choice point be able to settle before its part's build ends?** As ruled and implemented, everything after a choice point rests on it, so a long part holds at most two. A staircase reading would count a choice settled once its step and the rounds after it verify, letting a part have more than two in sequence.
3. **Do you want choice points on named values and at the assembly level?** Examples: `:nominal Ø40 mm :or Ø42 mm`, `place :at`, or one mate against another.
4. **Should every build have a kernel-call budget**, not only rehearsed ones? This bears on the T3 exit's 50-instance volume run.
5. **Should plain builds also answer an unchanged body from its earlier run** (deviation 3)? It saves the repeated round, but changes kernel-call counts and the worker facts.
