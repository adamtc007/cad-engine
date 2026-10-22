## ID

cad-asm-005 · branch `main` · HEAD `ac0a861` (five step commits on the owner's `cfba2ad`) · pushed: no · parent: EOP-DISPATCH-CAD-T3, the T3 exit row, **exit-a** (correctness). It carries cad-asm-003 rulings 1, 2, 4 and 5, cad-asm-004 rulings 3, 5, 6 and 7, and cad-asm-000 ruling 4.

No owner commit landed during the session. AGENTS.md, the dispatch and the V&S were as read at `cfba2ad` throughout; the V&S was not edited (Appendix A and B are current, unregenerated). Nothing new in the lexicon (50 words, as before).

## Done

| Step | Commit | What |
| --- | --- | --- |
| 1 | `58fdca6` | **Per-feature validity.** The report carries `feature.<name>.valid` (the shape not null and `isValid`) beside each feature's state and solid count. A body that is not one valid solid is placed at the first feature whose own shape is not: `Failure::Body` gains `at`. Rehearsal prunes on it, so the two-choice-point test plays 2 forks, not 3. |
| 2 | `4b6afd9` | **Staircase settlement.** `Board::dependents(step)` follows the board's own dependency edges, and `live_through(step)` gives the last of them. The edges followed are `profile-of`; `references-face` and `references-edge` through the reference's producer; a pattern's source; and footprint crossing between cuts and dress-ups, where a missing footprint counts as crossing. A value carried on is already handled: a word that passes one on hands the choice point to the step that takes it. The checker counts as live, at each choice point, the earlier ones whose closure reaches its step: any number in sequence, never more than two live. Rehearsal places a refutation at its step. The points live there advance; the points live only before it are settled; the points after it start again. |
| 3 | `4e9da3d` | **Budget and cache.** Every build has a kernel-call budget: 200, or 50 once it rehearses, with `CAD_REHEARSAL_BUDGET` and `build_file_within` overriding both. It is always reported: `Outcome::budget` gives `BudgetFacts` (used, limit, shared, repeated), and MCP gives `kernel_budget` as used/limit plus `shared_rounds` and `repeated_rounds`. A new `cache.rs` keys each run by the FNV-1a hash of the lowered body (or assembly), the substrate schema hash it ran on, and its directory, and a hit is confirmed against the content. A plain build's round that repeats an unchanged body is answered from its run. Part runs and assembly runs are counted; GUI renders are not. Conformance is re-recorded. |
| 4 | `2edb987` | **MCP-held worker.** The server holds one `Persistent` across calls: `build`, `interfaces`, `export`, `render` and `bom` all run in it, and `export`/`render` now take a kernel. A protocol error runs that round per-run (`fallback: why`), and the next round starts a fresh worker (`restarted: why`). A worker that cannot be started at all is retired to per-run. A thread stops a worker idle for 5 minutes. Each round reports `worker_pid` and `worker_starts`. |
| 5 | `ac0a861` | **The cad-asm-004 rulings.** (3) A balloon's tip lands on the instance's visible edge nearest its projected centre, read back and held; a sub-assembly is treated the same. (5) The emitted scripts switch FreeCAD's backup preference off, and no `.FCBak` is written. (6) A parent's queries list a sub-assembly's own, nested: `headstock.spindle`. (7) At check, each view of an assembly is held against its sheet, and an overlap is a new warning, `W0001`. The red test is the A4 headstock. |
| 6 | (no commit) | Conformance 0 differ; `--repeat 2` byte-stable, yes; `substrate-map.py --check` current; `euler-catalogue.py --check` current; GUI tests run (below). |

**No halt.** No change reached a law or a ruling.

## Files

- **Step 1:** `crates/cad-freecad/src/emit.rs`, `crates/cad-freecad/tests/golden/plate.py`, `crates/cad-engine/src/{build,outcome,rehearse}.rs`, `crates/cad-engine/tests/choice_example.rs`, `crates/cad-mcp/src/answer.rs`, `conformance/1.1.4.facts`, `docs/zed-context-server.md`, `public-api/cad-engine.txt`.
- **Step 2:** `crates/cad-board/src/choice.rs`, `crates/cad-vocab/src/choice.rs`, `crates/cad-engine/src/rehearse.rs`, `crates/cad-engine/tests/choice_example.rs`, `crates/cad-vocab/tests/choices.rs`, `docs/zed-context-server.md`, `public-api/{budgets.txt,cad-board.txt}`.
- **Step 3:**
  - new: `crates/cad-engine/src/cache.rs`;
  - changed: `crates/cad-engine/src/{assembly,build,lib,outcome,rehearse}.rs`, `crates/cad-engine/examples/conformance.rs`, `crates/cad-engine/tests/rehearsal.rs`, `crates/cad-mcp/src/{answer,server}.rs`, `crates/cad-mcp/tests/stdio.rs`, `conformance/1.1.4.facts`, `docs/zed-context-server.md`, `public-api/{budgets.txt,cad-engine.txt}`.
- **Step 4:** `crates/cad-freecad/src/worker.rs`, `crates/cad-freecad/tests/render.rs`, `crates/cad-engine/src/{assembly,build,deliver,outcome}.rs`, `crates/cad-engine/tests/deliver.rs`, `crates/cad-mcp/src/{answer,server}.rs`, `crates/cad-mcp/tests/stdio.rs`, `docs/zed-context-server.md`, `public-api/cad-engine.txt`.
- **Step 5:** `crates/cad-board/src/{balloon,drawing,lib,table}.rs`, `crates/cad-vocab/src/{check,problem}.rs`, `crates/cad-vocab/src/pack/drawing.rs`, `crates/cad-engine/src/{assembly,outcome}.rs`, `crates/cad-engine/tests/assembly_drawing.rs`, `crates/cad-freecad/src/{emit,run,substrate,worker}.rs`, `crates/cad-freecad/tests/{emit.rs,golden/plate.py}`, `crates/cad-mcp/src/answer.rs`, `conformance/1.1.4.facts`, `docs/zed-context-server.md`, `public-api/{budgets.txt,cad-board.txt,cad-engine.txt,cad-vocab.txt}`.
- **Receipt:** `receipts/inbox/cad-asm-005.md`.

## Tests

The gate `scripts/check-all.sh` is green. There are **597 passed, 4 ignored** in each of debug and release (589 and 4 before). The 8 new tests:

| Step | File | New |
| --- | --- | --- |
| 2 | vocab `choices.rs` (live through dependents) | 1 |
| 2 | engine `choice_example.rs` (three in sequence build; three that cross are refused) | 1 |
| 3 | engine `cache.rs` units (cache and budget; every build has a budget) | 2 |
| 3 | engine `rehearsal.rs` (a plain build answers an unchanged body) | 1 |
| 4 | freecad `worker.rs` (an idle worker is stopped and restarted) | 1 |
| 4 | mcp `stdio.rs` (two builds share the server's worker) | 1 |
| 5 | engine `assembly_drawing.rs` (a view over the title block is W0001) | 1 |

Changed assertions, each by a ruling:
- Step 1: the two-choice test now plays 2 forks with budget 4/50 (was 3 forks, 5/50), and the refutation text names `flange-edges`.
- Step 2: the "third in flight" variant of the choice example (the block's height) now builds, because nothing rests on it by the board's edges; the dependent three are the new red test.
- Step 3: the plain-design rehearsal test now asserts a budget. At 0 calls the first call is refused with `RehearsalBudget`, naming no choice point.
- Step 4: the worker protocol-error test now expects `restarted: …` on the next round.
- Step 5: the balloon unit test places on edges; the headstock drawing test asserts no `.FCBak` and an edge on every balloon; the lathe-stub test asserts nested queries.

**Ratchet line:** `cad-board 305/305  cad-engine 37/37  cad-freecad 17/17  cad-lower 5/5  cad-mcp 11/11  cad-vocab 67/67`.

| Crate | Budget | Added |
| --- | --- | --- |
| cad-board | 301 → 303 (step 2) | `Board::dependents`, `live_through` |
| cad-board | 303 → 305 (step 5) | `Balloon::edge`, `Board::off_sheet` |
| cad-engine | 36 → 37 (step 3) | `Outcome::budget` |

Each raise has its reason on its budget line. Other surface changes are reviewed in the baselines and add no functions:
- `Failure::Body::at`;
- `BudgetFacts`, a `*Facts` record;
- `KernelFacts::worker_pid`, `worker_starts`;
- `BalloonFacts::edge`;
- `BalloonFact::Placed::edge`;
- `OffSheet`;
- `ProblemKind::OffSheet`;
- the `export`/`render` signatures.

**Kernel calls before and after the cache** (real kernel calls on 1.1.4, measured with a counting kernel before step 3 and from `kernel_budget` after):

| Build | Before | After | Answered from the cache |
| --- | --- | --- | --- |
| The headstock drawing (`examples/headstock.cad`, headless) | 10 (8 part runs, 2 assembly) | 8 | 2 repeated |
| The choice example (`spindle-housing-choice.cad`) | 4 | 4 | 1 shared (rehearsal already shared its prefix) |
| The lathe stub | 12 | 10 | 2 repeated |
| The housing drawing | 6 | 6 | 0 |

The choice example's two-choice variant goes from 5 calls (3 forks) to 4 (2 forks), by step 1's pruning, not the cache.

**Conformance:** 14 examples, 0 facts differ from the re-recorded baseline; `--repeat 2` byte-stable, yes. What moved, by step:
- Step 1: the choice example's `choice.flange-edges` and `fork.0` refutation text. No digest moved.
- Step 3: 14 new `kernel_budget` facts. Nothing else moved.
- Step 5: the headstock's and the lathe stub's `Assembly.FCStd` and their SVG and PDF (the balloons). The DXFs did not move; they carry no balloon.

**GUI tests ran: yes.**
- `FREECAD_GUI=1 cargo test -p cad-freecad --test render`: 3 passed.
- `cargo test -p cad-engine --test assembly_drawing -- --ignored`: 1 passed (both examples' SVG and PDF).
- I looked at both PDFs: every balloon's tip is on a line of its own instance.

**`substrate-map.py --check`:** Appendix A is current. **`euler-catalogue.py --check`:** Appendix B is current.

## Deviations (with reasons)

1. **Headless runs use the engine's own FreeCAD settings file** (`freecadcmd -u ~/.cache/cad-engine/headless-user.cfg`), for the worker and per-run alike.
   - **Probed:** a per-run `freecadcmd` saves its parameters into the user's `~/Library/Preferences/FreeCAD/v1-1/user.cfg` on exit. Setting the backup preference off in the script (ruling 5) wrote `CreateBackupFiles = 0` there. I restored the file from a copy at once, and it is unchanged since.
   - **Effect:** runs no longer read the user's own preferences either. Conformance shows no document moved for it.
2. **"Carried value" is the choice point's step itself.** The board has no `depends-on` edges in use. A word that only passes a value on (`at` making a point) already hands the choice point to the step that takes it, and that step's dependents follow by the edges listed.
   - **The base is not a dependency.** A feature's base (`base-of`, history order) is not counted, or every step would rest on every earlier one and the staircase would never settle.
   - **A through pocket** does not depend on the pad it passes through unless their footprints cross.
3. **A missing footprint counts as crossing** (conservative). At a plain check a dress-up's edges are unresolved, so a fillet's footprint is unknown and later cuts count as resting on it. A choice point can therefore look live longer at check than in the build's rounds; it is never shorter.
4. **When a refuted step rests on no live choice point by the edges,** every unsettled point before it answers for it, as before the staircase. A dependency the edges do not show is then still played out, never silently settled.
5. **The cache needs the same directory.** A different directory is a different run, because its files must be written there. Across builds into fresh directories nothing is shared. The cache lives for one build: the MCP server does not keep it across calls (only the worker).
6. **The budget counts part runs and assembly runs, not GUI renders.** Past it, a build that was not rehearsing fails with `RehearsalBudget` and an empty choice name, rather than a new failure variant.
7. **A protocol error no longer retires the worker for good.** That round runs per-run and the next one starts a new worker (ruling 4: restarted). Only a worker that cannot be started at all is retired. The idle stop is read as `restarted: idle 300 s` on the next round.
8. **The balloon's edge choice:**
   - **Candidates:** an edge is the instance's if it lies wholly within the instance's projected box and within no other instance's. Failing that, any within its own box; failing that, the centre (nothing of it drawn).
   - **Ties:** at equal distance the edge reported first wins, so the bed's balloon is on its bottom, not its top.
   - **Recording:** the edge's name is kept as evidence (`edge`).
9. **The sheet check covers views of an assembly only.** The board predicts no box for a part's solid before the kernel builds it, so a part view is not held (a Law 8 gap, not a guess).
   - **What is known at check:** only tbd envelopes; a made part's box comes from its own build. `check_design` warns from what it knows, and the build's own rounds, which check again with the parts' facts, warn with the full extent. The red test asserts both.
   - **Sheet geometry:** taken as drawing-office standard rather than FreeCAD's: ISO 5457 drawing space, and an ISO 7200 title block 180 mm wide. Its 48 mm height includes the templates' material/tolerances/scale row, read from the A4 and A3 template SVGs.
   - **Group layout:** the 15 mm group spacing is the kernel's default, read back on 1.1.4.
10. **W0001 is a new code family for the checker's warnings.** The C-codes mix severities, but the ruling asked for a Q- or W-code.
11. **The nested queries are listed at the `part` word that brings the sub-assembly in**, so a diagnostic points into the file the reader has open. Check alone (`check_design`) still lists only the file's own: the sub-assembly's queries are its build's.

## Open questions

1. **Should the content-addressed cache outlive a build** (on disk, keyed as now), so that an unchanged design rebuilt into the same directory costs no kernel call? It would need the documents to be known to be still there and unchanged.
2. **Should `depends-on` (carried value) become real edges on the board?** For example, a pocket's depth against the pad it is blind into (`holds_while`'s bound). The staircase would then see value dependence, not only reference and footprint.
3. **Should a part view be held against its sheet too,** once the kernel has built the part? The body's box is a fact after the first round. That would make W0001 a build-time warning for part drawings.
4. **Should the headless settings file be pinned in the repository** (`substrate/`) beside the schema, so that runs on another machine read the same preferences? Today a fresh one is made in the cache.
5. **Should the MCP server keep one budget across calls?** Today it is per build, like the cache.
