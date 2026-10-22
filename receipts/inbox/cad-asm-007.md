## ID

cad-asm-007 · branch `main` · HEAD `486f8d5` · pushed: no.

- **Parent:** EOP-DISPATCH-CAD-T3, the T3 exit row, **exit-c** (the generator, tier-2 and protocol fuzz). It carries cad-asm-006 rulings 2–4.
- **Commits:** five step commits on the owner's `80f49d5`, with one owner commit among them, `bdef56b` (AGENTS rule 3: the gate tiered into check-step, check-item and check-exit). I read `bdef56b` before this receipt. It landed after step 4, so steps 1–5 were each gated on `check-all.sh`, which is stricter than check-step.
- **Lexicon and V&S:** nothing new in the lexicon. The V&S is untouched; both appendices are current.
- **Owner instructions mid-session:**
  - Keep everything off the GUI.
  - Do not chase the lathe-stub repeat instability (ruled out of scope).
  - Delete the scratch example (done).
  - Finish step 6 headless only, citing the step-1 GUI tests, then write this receipt and stop.
  - Earlier: do not spend hours on volume runs (see deviation 2).

**check-item.** Its four parts have each passed at HEAD `486f8d5`, but not as one invocation of `scripts/check-item.sh`:

- `check-all.sh` was green on the step-5 commit, 608 passed and 11 ignored per profile.
- `conformance.sh`, single run, gave 0 facts differ from 1.1.4. It ran at the start of step 6, before the off-the-GUI instruction.
- `substrate-map.py --check` and `euler-catalogue.py --check` are both current.

I did not run it again as one script: its conformance run builds the four drawing examples, and those start the GUI renderer.

## Done

**No halt.** The prefix-property violation found at volume is pinned, not fixed. Fixing it needs a ruling (open question 2), and that ruling could change when the view-against-sheet ruling applies to an assembly view.

| Step | Commit | What |
| --- | --- | --- |
| 1 | `0a28029` | Carried rulings 2 and 3, and quiet-machine reporting. |
| 2 | `1acb8f5` | The legal-move generator. |
| 3 | `0fd4282` | Tier-2 property tests, in the gate. |
| 4 | `5b070b3` | Protocol fuzz of `cad-mcp`. |
| 5 | `486f8d5` | Volume runs on made base plates, plus tier 2 and tier 1 at volume. |
| 6 | (no commit) | Close-out: the checks below, then this receipt. |

**Step 1 — carried rulings.**

- **Settings pinned.** `system.cfg` is pinned at `substrate/headless-system.cfg` beside `headless-user.cfg`. Every FreeCAD start, headless or the GUI renderer, runs on fresh cache copies of both (`-u`, `-s`).
- **Test.** A GUI render leaves every file under `~/Library/Preferences/FreeCAD` with its mtime unchanged.
- **The race behind exit-b's unfilled bubble.** On a fresh settings file, FreeCAD's Start page applies the "FreeCAD Light" pack at `guiInitialized`, while the render script is running. That changes TechDraw's `PageColor`, which is the bubble fill, to `#f1f3f5` part-way through the render. Probe runs showed bubbles black, transparent, white or `#f1f3f5` from run to run.
- **What the pinned settings now fix:** `MainWindow/StyleSheet`, the Start page off (`ShowOnStartup=0`, `FirstStart2024=0`), and `PageColor` at FreeCAD's own default, white.
- **Balloon read-back.** After each page is written, the render script counts the balloon bubbles drawn with a visible fill against the number the drawing places (`settled.bubbles.<file>`). Fewer is unsettled: refused and drawn again, like a view with no geometry.
- **Quiet machine.** `conformance.sh --repeat` reports the load average before and after, and whether the machine was quiet (at most half the cores).
- **Baseline.** `conformance/1.1.4.facts` was re-recorded. Only the four balloon drawings' SVG/PDF digests moved, because their bubbles are now white rather than the user's page colour.

**Step 2 — the generator.**

- **Usage:** `cad-engine/examples/generate.rs` takes `--seed N --depth D --count K [--assembly] [--out DIR]`. The walk itself is one test-support file, `cad-vocab/tests/walk/mod.rs`, and nothing of it is in `api`.
- **How it walks:**
  - It asks the board's verdict on its six words (sketch, pad, pocket, pattern, fillet, chamfer) at the cursor.
  - It offers the other layers' words wherever the values their signatures take are on the board.
  - It picks one by seed, weighted toward the feature layer, and fills its operands with typed literals.
  - It appends the move and checks. A move the checker refuses is taken back and the next one tried. It stops at the depth, or when nothing is legal.
- **Assembly mode:**
  - 2–4 generated parts, sharing a bolt layout, with a bore and top and bottom faces exposed, plus the part facts their builds would give the solver.
  - A tbd shaft for a bore.
  - Instances, a ground, and mates by matching kind pair.
  - A bill of materials, an assembly drawing, balloons and a table.
- **`xy`-only variant:** `part_on_xy` draws every sketch on `xy` and makes no dress-ups, which is what lowers without a kernel.

**Step 3 — the property tests** are `cad-vocab/tests/properties.rs` and `cad-freecad/tests/properties.rs`.

**Step 4 — the protocol fuzz** is `cad-mcp/tests/protocol.rs`. It drives the binary itself over stdio.

**Step 5 — volume.** The made-base-plate run is in `cad-engine/tests/volume.rs`. Tier 2 at volume is an ignored test in each properties file. Tier 1 is the existing fuzz example run with a new seed.

**Step 6 — close-out (headless only):**

- `euler-catalogue.py --check` and `substrate-map.py --check`: both current.
- Conformance, single run: 0 differ.
- `--repeat 3`: **not byte-stable** (below). Not chased, by ruling.
- `docs/zed-context-server.md`: current. Step 1 brought it up to date (the settings, the balloon read-back); no tool's behaviour changed after that.
- **GUI tests: cited from step 1, not re-run.** On 2026-10-22, during step 1, all passed after the change:
  - `FREECAD_GUI=1 cargo test -p cad-freecad --test render`: 4 passed, including the new preferences test.
  - `cargo test -p cad-engine --test assembly_drawing -- --ignored`: 1 passed.
  - The read-back was seen working: headstock `4/4` bubbles filled, lathe-stub `2/2`.

## Files

- **Step 1:**
  - new: `substrate/headless-system.cfg`;
  - `substrate/headless-user.cfg`;
  - `crates/cad-freecad/src/run.rs`, `crates/cad-freecad/src/emit.rs`;
  - `crates/cad-freecad/tests/render.rs`, `crates/cad-freecad/tests/roundtrip.rs`, `crates/cad-freecad/tests/golden/plate.py`;
  - `crates/cad-engine/examples/conformance.rs`, `scripts/conformance.sh`;
  - `conformance/1.1.4.facts`;
  - `docs/zed-context-server.md`.
- **Step 2:** new: `crates/cad-vocab/tests/walk/mod.rs`, `crates/cad-engine/examples/generate.rs`.
- **Step 3:** new: `crates/cad-vocab/tests/properties.rs`, `crates/cad-freecad/tests/properties.rs`; `crates/cad-vocab/tests/walk/mod.rs` (the `xy`-only variant).
- **Step 4:** new: `crates/cad-mcp/tests/protocol.rs`.
- **Step 5:** `crates/cad-engine/tests/volume.rs`, `crates/cad-vocab/tests/properties.rs`, `crates/cad-freecad/tests/properties.rs`.
- **Receipt:** `receipts/inbox/cad-asm-007.md`.
- **Unchanged:** no public-api baseline, no budget line, no library source outside `cad-freecad`'s `run.rs` and `emit.rs`.
- **Deleted:** the scratch example `crates/cad-engine/examples/scratch_build.rs`, never committed.

## Tests

**The gate.** `check-all.sh` at `486f8d5`: **608 passed, 11 ignored per profile** (debug and release). At `80f49d5` it was 599 passed and 6 ignored.

- **New in the gate:**
  - 1 unit test: an unfilled bubble is unsettled and retried.
  - 1 roundtrip assertion extended (the system file).
  - 6 cad-vocab property tests: coverage, Euler/DoF, references, prefix, joint table, solver.
  - 1 cad-freecad lowering property.
  - 1 protocol fuzz.
- **New ignored:**
  - the GUI preferences test (runs where `FREECAD_GUI` is set);
  - the made-base-plate volume run;
  - two tier-2 volume tests;
  - one red test pinned for a ruling (open question 2).

**Ratchet line:**

```
cad-board 306/306  cad-engine 37/37  cad-freecad 17/17  cad-lower 5/5  cad-mcp 11/11  cad-vocab 68/68
```

**Generator, seed 1, depth 40:**

| Run | Programs | Mean moves | Max moves | Words used |
| --- | --- | --- | --- | --- |
| Parts | 300 | 37.1 | 40 | 39 of 50 |
| Assemblies | 100 | 43.3 | 46 | 49 of 50 |
| Together | 400 | | | **50 of 50** |

- The checker refused none of the moves offered.
- 181 of the 300 parts stopped with nothing legal before depth 40. Past an undecided move, the board allows only sketch and pad until the kernel is asked.
- `polar` is the rarest word: once in 400 parts.

**Tier 2 in the gate.** Seed 20261022; 200 parts and 40 assemblies at depth 30; 7,331 moves; 50 words. **0 violations**, and nothing found to fix.

| Property | What was read |
| --- | --- |
| Euler ledger balances, no negative DoF | 30,143 ledgers (the Euler relation is written out in the test, since the board's own check is crate-private) |
| References honest | 57,653 not yet asked and 341 pending. With no oracle at this tier, none is Resolved, Ambiguous or Lost: those need tier 3. |
| A prefix's check is the prefix of the whole check | every move of every program |
| Joint table against the ledger | 2,179 joints |
| Solver placement within 1e-6 | 194 solved mates |
| Lowering twice byte-identical, no branch outside the prelude | 400 walks, every prefix: 2,464 lowered |

- **Lowering refusals:** NoFrame 3,958, UnresolvedDatum 3,388, UnresolvedEdges 1,464, UnresolvedFace 697. With no kernel, a face sketch has no frame and a fillet has no edges.
- **The prelude** is asserted by exact text: the `xy` line and the report block from `doc.recompute()` through the balloons.

**Protocol fuzz.** 352 cases: 52 fixed adversarial, 300 mutations seeded from 20261022.

- **No panic.** The server ran to the end, wrote no panic, and answered the valid call after every case.
- **Every request it can read** (an object with a string or whole-number id) got exactly one answer: 146 errors and 22 results.
  - The 22 results are mutations that left a valid request, unknown argument keys it ignores, and the two paths outside the project.
- **Pinned as found, not fixed:**
  - A line that is not JSON, nests past the reader's limit, or has an id of another type gets **no answer at all** (176 cases). JSON-RPC asks for -32700 or -32600.
  - 8 unreadable lines got an id-less `-32600`.

**Volume, step 5:**

| Run | Result |
| --- | --- |
| (a2) Made base | 5 instances of a 10-seat plate (a deck and a bolt pattern at each seat), all grounded: 50 seats. 50 instances of the bearing cap and two housings, each face on a deck and holes on a seat. Check 2.2 ms, build 7.4 s, 1 round, 14/200 kernel calls (3 repeated), 1 worker start. **100 of 100 mates solved, mobility 0** (55 instances, 5 grounded, 300 removed, 0 pending). 1,485 pairs: 54 asked, 1,431 clear by bounds, **0 interfering**. Byte-stable over 2 builds (111 entries). |
| (a) tbd base, beside it | Unchanged from exit-b: check 1.2 ms, build 2.9 s, 24/200 kernel calls. 1,275 pairs: 50 asked, 1,225 clear. Mobility 300, 25 mates pending on the tbd base. Byte-stable (103 entries). |
| (c) Rehearsal | 6 independent choice points: 1 fork, 1/50 kernel calls. 3 dependent: refused, C0075. |
| Tier 2 at volume, properties | 600 s from seed 1000000. 65,598 parts and 21,866 assemblies; 3,956,093 moves; deepest 66. Read: 15,384,178 ledgers, 3,753,590 joints, 116,769 solved mates. **One violation** of the prefix property (33 steps, seeds 1005535 and 1062295), below. |
| Tier 2 at volume, lowering | 600 s from seed 1000000. 79,501 programs; 509,177 prefixes lowered; **0 violations**. |
| Tier 1 | 600 s, seed 20261023. 17,753,912 inputs, **0 panics**, 0 diagnostics outside the source, 52 distinct codes. |

**The violation found at volume.** An assembly view's `W0001` is placed at the view's step but judged on the whole assembly. So checking the program only as far as the view gives no warning, while checking it as far as a later move warns at the view. An example from seed 1005535:

> `7:14 W0001 `av2.right`, as the board predicts it at its scale, runs out of the drawing space`

This appears in the whole program but not in the prefix that ends at the view. It is pinned as `seed_1005535_an_assembly_views_warning_does_not_depend_on_later_moves`, ignored and red, until open question 2 is ruled.

**Close-out, `--repeat 3`.** 14 examples × 3 builds, 82.2 s. **Byte-stable: no.** The machine was quiet: load average 5.24 before and 5.19 after, on 14 cores. The runner reported one unstable run:

```
unstable: lathe-stub run 2: ["failure.0", "kernel_budget", "status"]
```

- **What was captured.** The runner records only the keys that differ, so **the failing run's error text was not captured.**
- **The renderer's settle report for that run** (`target/conformance/runs/lathe-stub/2/Assembly.render.txt`):
  - both pages settled: `settled.bubbles.lathe-stub.svg=2/2` and `settled.bubbles.lathe-stub.pdf=2/2`;
  - every view drawn and every dimension valued;
  - `render.mode=gui`, `done=True`;
  - the pinned settings files in use.

  So that run's last render attempt settled. The failure was either an attempt before it, or elsewhere in the build (the headstock sub-assembly's render, for one).
- **By hand,** six builds of `examples/lathe-stub.cad`: all Partial with no failure and 10/200 kernel calls, taking **7.3, 20.3, 7.3, 33.4, 33.4, 7.3 s**. 7 s is one render per page. 20 s and 33 s fit one and two refuse-and-redraw cycles, each with the renderer's 5 s retry pause.
- **A loop you rejected seems to have started anyway.** Directories `/tmp/lathe-rep/6`–`9` were written at 15:24:34–49, so it began before it was stopped. I have not looked at them. No FreeCAD process of the session is left running; the one GUI process present is the user's own, running for about six hours with no arguments.
- **Not chased,** by ruling. This is open question 1.

## Deviations (with reasons)

1. **The lowering property lives in `cad-freecad`'s tests, not cad-board/cad-vocab's.** It reads the emitted script, and only `cad-freecad` may name the script language (rule 8; `rule8.rs` scans every other crate).
   - The board properties live in cad-vocab's tests, because they need programs through the checker; cad-board's own tests cannot use the checker.
   - Assemblies are not lowered in it, because `assembly_to_python` is not in `cad-freecad`'s api.
2. **The made base is five plates of ten seats, not one plate of fifty.** The ruling's 50 seats and 50 instances placed by the solver hold; the base is five grounded instances of a 10-seat plate.
   - One plate's build grows about as seats^4.3: 3.9 s at 10, 18.6 s at 15, 63.6 s at 20, 171 s at 25. Every size took 2 rounds and 1 kernel call, so the time is inside FreeCAD's single run, plausibly the per-feature topology report.
   - A 50-seat build ran over 30 minutes in its first round and was stopped. You ruled that 2 hours was too long.
   - Seats sketched on the plate's top face cannot be built at all. After the first seat's pocket, the board says the next one "may cross" it (they are 140 mm apart), and every later face sketch is refused at check before the kernel is asked. So the seats are drawn on `xy` at the plate's top, as `spindle-housing-dressed.cad`'s holes are.
3. **The prefix violation is pinned red and ignored, not fixed.** Either fix chooses when an assembly view is held against its sheet, and that is a ruling's call (open question 2).
4. **Protocol oracle.** "An error answer every time" holds only for requests the server can read. Unreadable lines get no answer, and paths outside the project are served. Both are pinned in the test as found, per "fix only panics" (open questions 3 and 4).
5. **The generator weights its moves.**
   - Moves the board cannot decide without the kernel are weight 1, and they are a dress-up, a boss, a blind or up-to pocket, an `xy` sketch at a height, or a side-face cut.
   - Past such a move, the board allows only sketch and pad, so unweighted walks stayed shallow in the feature layer.
   - Weighting is the walker's preference among legal moves; it changes no verdict.
6. **Step 6 is headless only, and check-item was not run as one invocation.** That follows your instruction (see ID).
7. **`check-all.sh` gated steps 1–5.** `bdef56b` (check-step on each step) landed after step 4; `check-all.sh` is the stricter gate.

## Open questions

1. **lathe-stub's `--repeat` instability on a quiet machine**, ruled out of this item's scope. I suspect the new balloon-fill read-back.
   - The evidence: by-hand builds take 7 s or 20–33 s, which fits refuse-and-redraw, and failing run 2's last attempt settled with `2/2` bubbles on both pages.
   - Either the bubble count reads unfilled bubbles the export then draws filled (so it refuses good pages), or a second unsettled attempt fails the build.
   - The runner keeps only the differing keys, so the error text is lost. Should it keep the failure's text in the run's report?
2. **When is an assembly view held against its sheet?**
   - **At its step,** against the instances before it: the stack-machine reading, under which the prefix property holds. But a later instance could then overflow the sheet unwarned.
   - **Once the design is whole:** at the end of check, or at build like part views (cad-asm-005 OQ3).
   - The pinned red test turns green either way.
3. **Should the MCP server confine paths to the project?** Today `check` reads `/etc/hosts` or `../../…` and echoes pieces of it in diagnostics (`unknown word ##`), and `export` writes `to` anywhere. The V&S says it "writes only the file it is given". Is reading anywhere intended?
4. **Should unreadable JSON-RPC lines get `-32700` or `-32600`?** rmcp's transport drops them silently; answering would mean a framing layer in front of rmcp.
5. **The cost of the per-feature topology report.** It looks super-linear in features × edges × faces, which keeps a plate of 50 seats out of reach (an hour). Is that worth a T4 item before the liveness gate's 150-face spindle?
6. **`legal_moves` covers only the feature layer's six words.** The other 44 are judged only by the checker. Should the board-core's Schema trait (T4) carry every layer's preconditions, so that `legal_moves` is the generator's only gate? Also: fillet and chamfer are illegal until an edge reference exists at the tip, yet their own phrase supplies one, so the board's verdict is stricter than the checker's.
