## ID

cad-core-011 · branch `main` · HEAD `b753a50` (and this receipt's commit) · pushed: no · signed: no · tagged: no.

- **Parent:** EOP-DISPATCH-CAD-T5 v0.1, the **T5.3** row (the Fusion transport). It answers:
  - step 0, as the rulings on cad-core-010 set it (rulings 1–3);
  - the row's three steps: the add-in, the spike, and the `cad-fusion` skeleton.
- **Commits:** one per step on `25e360d`, each `&&`-gated on `scripts/check-step.sh`. None amended.

  | Step | Commit | What |
  | --- | --- | --- |
  | 0 | `b4463e6` | Fixtures for a sphere, a vertex loop, a void and an oriented shell; one STEP per build with one named solid per step; a fact for each step from STEP; `inspect.bbox` |
  | 1 | `890d47d` | The add-in, `substrate/fusion/cad-transport/`; the schema probe and a client; the README. **Fusion was not reachable**: the probe is not recorded |
  | 2 | `5bafad8` | The spike's script, written and **not run** (Fusion not reachable): no facts, no seam row |
  | 3 | `2762d60` | `cad-fusion`: the worker, the reply decoder, the `Fusion` oracle stub; the live test is ignored and runs only in check-exit |
  | 0, fix | `b753a50` | check-item's first run found a regression from step 0 in `tests/worker.rs` (deviation 7) |

## Done

**Fusion was not reachable in this session.** Fusion is installed, but it was not running, and the add-in's port file `substrate/fusion/port` does not exist. Every client says so; nothing emulates Fusion. Two things follow:
- Step 1 stopped at the probe: `substrate/fusion-<version>.json` is not written, so this receipt has **no Fusion version** and **no schema probe shape**.
- Step 2 stopped before its run: there are **no spike facts** and **no measured seam row**.

What does exist:
- the add-in, ready for the owner to load;
- the probe and the spike script, ready to send;
- the crate that sends them;
- its live test, which check-exit runs.

The first run after the owner loads the add-in fills in both rows: `python3 -I substrate/fusion/send.py --probe`, then check-exit's `cad-fusion --test fusion`.

**Step 0** (cad-core-010 rulings 1–3).
- **Fixtures** are written from first principles by `/tmp/inspect-gen/gen2.py`, which builds on step 2's generator from cad-core-010. FreeCAD 1.1.4 read each one back once, headless (`Part.Shape.read`, `isValid`). After that, each is tested from the file only. The table is below.
  - **Red:** a whole sphere bounded by a vertex loop alone read as volume **0.0**. That was a silently wrong number, not "unmeasured". A whole sphere closed by its seam was refused ("reaching both poles"). `measure.rs` now integrates a sphere face as a whole sphere (sense·4πr³) when every edge it uses is used exactly twice, or when it has no edges (a vertex loop). A lune between two meridians is still refused.
  - The void and the oriented shell passed at their first run: the reader already handled them. Their red is not shown.
- **Naming:** `inspect_solids` reads each solid of a file with its name. That is the solid's own name where the file gives one (`MANIFOLD_SOLID_BREP('hole',…)`, the way a kernel that names its bodies writes it). Otherwise it is the name of the product the solid is the shape of (`SHAPE_DEFINITION_REPRESENTATION` → `PRODUCT_DEFINITION_SHAPE` → `PRODUCT_DEFINITION` → `…_FORMATION` → `PRODUCT`, and one `SHAPE_REPRESENTATION_RELATIONSHIP` hop).
- **The emitter** writes `Import.export([doc.getObject('<step>'), …], "<body>.step")`, one object per feature in history order. The result is one file, with one product per step, each holding its step's solid and named by the feature (deviation 1).
- **`build_file_from_step`** now reads a fact for every step of the round, from the solid named by that step. Rounds are no longer cut at an unpredicted step, and the predicted-before-tip stand-in is removed. The fixture plate built from STEP now takes as many rounds as from its report (the test went from `>=` to `==`).
- **Conformance**, re-recorded headless: 2096 → 2823 facts. **727 new, 0 changed, 0 removed.**
  - 139 step readings (`inspect[.<part>].step.<label>.{counts,faces,volume,seams,agrees}`): every one agrees, none is unmeasured and none is missing. They hold 694 seams.
  - 31 `inspect[.<part>].bbox` facts. Each equals `body.bbox` where the kernel gives one (no example has a sphere or torus face). The body's facts read the solid of its last step, or the file's last solid where a failed build holds no steps (`spindle-housing-plugged`).

### Fixtures (step 0)

| Fixture | What it is | Exercises | cad-inspect (V,E,F,L,S,G) | Volume (exact) | FreeCAD 1.1.4 read-back |
| --- | --- | --- | --- | --- | --- |
| `sphere.step` | whole sphere, r 10, centre (5,−3,2), one meridian pole to pole used both ways | `SPHERICAL_SURFACE`, a face reaching both poles, a seam on a sphere | (2,1,1,1,1,0), seams 1, `bulging` | 4/3·π·1000 = 4188.7902 | valid, 1 solid, V2 E3 F1 (OCCT adds 2 degenerate edges), 4188.790204786359 |
| `vertex-loop.step` | whole sphere, r 10, its only bound a `VERTEX_LOOP` at the north pole | `VERTEX_LOOP` as a face's only bound | (1,0,1,1,1,0), seams 0 | 4188.7902 (**red: 0.0**) | valid, 1 solid, V2 E3 F1, 4188.790204786392 |
| `void.step` | cube 30 with a cube 10 hollowed out of its middle (AP242) | `BREP_WITH_VOIDS`, an `ORIENTED_CLOSED_SHELL` `.F.` as the void | (16,24,12,12,2,0) | 26000 | valid, 1 solid, 2 shells, 25999.999999999993 |
| `oriented-shell.step` | cube 20, every face written inward (sense `.F.`, bounds `.F.`), the shell used reversed | `ORIENTED_CLOSED_SHELL` `.F.` as a solid's outer shell | (8,12,6,6,1,0) | 8000, positive | valid, 1 solid, 7999.999999999998 |
| `steps.step` | two solids, one product each: `pad` (cube 10) named by its product; `hole` (cube 5 at x 20) named by itself in a product called `Body` | solid naming, both ways | per solid: pad (8,12,6,6,1,0) 1000; hole 125 | — | valid, 2 solids, 1125 |

**OCCT finding (for a later fixture, not a row):** FreeCAD 1.1.4's reader **drops an `ORIENTED_FACE` inside a `CLOSED_SHELL`**: 5 faces read, no solid. So no fixture with an oriented face can be read back valid, and none was written. `cad-inspect` reads `ORIENTED_FACE` (it reverses the face's sense and its bounds), but no fixture tests that path (open question 3).

**Step 1: the add-in.** `substrate/fusion/cad-transport/` holds `cad-transport.py` and `cad-transport.manifest` (`runOnStartup`, mac). It uses Fusion's API and Python's standard library only.
- **Start:** it binds `127.0.0.1:0` and writes the port to `substrate/fusion/port`, which `.gitignore` now ignores.
- **Each request** (a JSON line: `id`, `script`, `timeout`):
  - it is queued and run on Fusion's main thread through a custom event, one at a time;
  - it gets a design document of its own, closed unsaved after the run;
  - it runs in a fresh namespace holding `adsk`, `app`, `doc`, `design` and `root`;
  - stdout and stderr are captured.
- **Replies** are JSON lines: `id`, `ok`, `stdout`, `stderr`, `error {type, message, traceback}`, `fusion` (= `app.version`), `seconds`.
  - The error types are the exception's own name, `Timeout` (the reply is sent at the timeout, and the add-in finishes that run before it reads the next request), `Request` and `Close`.
- **It decides nothing.** Appendix A's GUI lessons are applied before any run: it sets no preference, keeps no state between requests (so no document races another), shows no dialog, and leaves validity to the script. A client that goes away mid-request ends its own connection, not the add-in (step 3).
- **Probe and client:**
  - `probe.py`, sent through the transport, prints `app.version` and, for 32 API types (Design, Component, Sketch*, Profile*, Extrude*, Hole*, BRep*, PhysicalProperties, ExportManager, STEPExportOptions, ValueInput, Point3D, BoundingBox3D, Application), each member: `property`, `method` or `value`, with the first line of its documentation.
  - `send.py --probe` writes that to `substrate/fusion-<version>.json`, the way cad-freecad's probe writes `substrate/1.1.4.json`. **Not run: not reachable.**
- **Install:** `substrate/fusion/README.md`: Utilities → Scripts and Add-Ins → Add-Ins → + → the folder; tick Run on Startup; Run.

**Step 2: the spike.** `substrate/fusion/spike-plate.py` is the plate written by hand in Fusion's API:
- the rectangle 4 × 2 cm padded 1 cm (`NewBodyFeatureOperation`);
- a 0.5 cm-radius circle at (1.2, 1.0) cut through all.

It reports, per step (the timeline rolled back to just after each one) and for the body:
- `isValid` and `isSolid`;
- vertices, edges, faces, loops, shells and lumps;
- `volume_cm3`;
- the surface types;
- ring edges (edges with no start vertex);
- the bounds;
- then a STEP export to `OUT/Part.step`.

Fusion's lengths are in centimetres, and the facts keep Fusion's units with names that say so. The decoder converts them; the script does not. **Not run: not reachable.**

**The spike's facts beside FreeCAD's** (the FreeCAD column is the recorded conformance; the Fusion column is empty because nothing was measured):

| Fact | FreeCAD 1.1.4 / OCCT 7.8.1 | Fusion (Parasolid) | Expectation (cad-core-010's seam row, not a fact) |
| --- | --- | --- | --- |
| body count, valid | 1, `true` | — | 1, `True` (but see open question 1) |
| pad (V,E,F,L,S,G) | (8,12,6,6,1,0) | — | (8,12,6,6,1,0): a box has no periodic face |
| hole (V,E,F,L,S,G), the report | (10,15,7,9,1,1) | — | B-rep (10,14,7,10,1,1); if Fusion counts the rings without vertices, (8,14,7,10,1,1), which balances to genus 2 |
| hole, from its STEP (cad-inspect) | (10,15,7,9,1,1), seams 1 | — | (10,14,7,10,1,1), seams 0 |
| volume mm³ | 7214.6018 (report and STEP) | — | 7214.6018 |
| bbox mm | 40 × 20 × 10 (both) | — | 40 × 20 × 10 |

### The seam row: a proposed Appendix A "Fusion" section (proposed, not written)

> **Fusion (Parasolid), first measured row — pending.** OCCT closes the periodic face of a cylinder or cone with a seam: a plain `LINE` `EDGE_CURVE` used `.T.` and `.F.` in one `EDGE_LOOP` (cad-core-010, 284 seams over 32 exports; 694 over this item's 139 step readings). Parasolid has no seam: the hole's wall is bounded by its two circles, two loops. Expected per seam, against OCCT: E −1, L +1 (`KernelProfile::Unseamed`, (0,−1,0,+1,0,0)). Measured: — (Fusion not reachable at cad-core-011). Also to be measured: whether Fusion's B-rep counts a closed circular edge with a vertex (STEP needs one, so `cad-inspect`'s STEP counts will have it; Fusion's `BRepEdge.startVertex` may be `None`), and what `BRepBody.isValid` checks.

The row stays pending until check-exit's `cad-fusion --test fusion` runs against a loaded add-in. That test asserts the expectation (seams 0, (10,14,7,10)), so either it passes or the row is measured as something else.

**Step 3: `cad-fusion`.** A crate beside `cad-freecad` whose root is exactly `pub mod api;`. Its `api` has 7 names: `Worker`, `port_file`, `FusionError`, `Reply`, `ScriptError`, `Fusion` and `spike_script`.
- **The worker:**
  - **Finding the add-in:** through its port file (`CAD_FUSION_PORT_FILE`, else the repository's). A missing file, or nothing listening on the port, is `NotReachable`.
  - **Sending:** one JSON line per request, with an id and its timeout. The worker then waits the timeout plus a 30 s grace. Past that the request is `TimedOut` and the connection is ended, because what the add-in will say is not known.
  - **Crash handling:** if the socket drops (an EOF, a reset or a failed write), the worker reopens it from the port file, which a restarted add-in rewrites, and sends the request once more. It counts that in `resent()`. A second drop is `Dropped`, and a reply to another id is `Protocol`.
- **The decoder** gives a `Reply` that exposes its fields through methods, typed `ScriptError`s, and `results()`, the `RESULT key=value` lines (the last line for a key wins).
- **The `Fusion` oracle stub** (`Oracle<Cad, Board>`, input `()`):
  - it sends `OUT = "<out_dir>"` followed by `spike_script()` (`include_str!` of the step 2 script);
  - it realises a fact for each of `pad` and `hole` the board holds, from the counts the B-rep reports, where they balance (V − E + 2F − L = 2(S − G));
  - its validity is `RegenerationOnly` until the probe says what `isValid` checks.
- **What runs where:**
  - **Nothing in check-step or check-item reaches Fusion.** Check-step now runs cad-fusion's 11 unit tests, which use a socket of the test's own.
  - `tests/fusion.rs` is `#[ignore]`. `check-exit.sh` gains `CAD_FUSION=${CAD_FUSION:-1} cargo test -p cad-fusion --test fusion -- --ignored --nocapture`.
  - Without `CAD_FUSION=1` and the port file, the test prints why it is skipping and passes.
  - Run here three ways: not ignored → 1 ignored; `--ignored` → "skipped: CAD_FUSION is not 1"; `CAD_FUSION=1 --ignored` → "skipped: no …/substrate/fusion/port".

## Files

- **Step 0:**
  - `crates/cad-inspect/src/{brep,inspect,measure,lib}.rs`;
  - `crates/cad-inspect/tests/fixtures.rs` and `tests/fixtures/{sphere,vertex-loop,void,oriented-shell,steps}.step` (new);
  - `crates/cad-freecad/src/emit.rs` and `tests/golden/plate.py`;
  - `crates/cad-engine/src/{build,realise,conformance}.rs` and `tests/{inspect,realised}.rs`;
  - `conformance/1.1.4.facts`; `public-api/{budgets.txt,cad-inspect.txt}`.
- **Step 1:** `substrate/fusion/{README.md,probe.py,send.py}` and `substrate/fusion/cad-transport/{cad-transport.py,cad-transport.manifest}` (all new); `.gitignore`.
- **Step 2:** `substrate/fusion/spike-plate.py` (new); `substrate/fusion/send.py`.
- **Step 3:**
  - `crates/cad-fusion/{Cargo.toml,src/{lib,worker,reply,oracle}.rs,tests/fusion.rs}` and `public-api/cad-fusion.txt` (all new);
  - `Cargo.toml`, `Cargo.lock`, `public-api/budgets.txt`;
  - `scripts/{check-step,check-exit}.sh`; `substrate/fusion/cad-transport/cad-transport.py`.
- **Receipt:** `receipts/inbox/cad-core-011.md`. No owner file was touched (`AGENTS.md`, `docs/eop/*`).

## Tests

- **check-step:** green after each step's change, before its commit. Step 0's first two runs stopped at clippy (`shadow_unrelated` twice); both were fixed before the commit.
- **check-item:** **green** at `b753a50`, second run, 12 min 19 s.
  - The first run, at `2762d60`, failed one test, `worker.rs` `the_worker_gives_what_the_per_run_kernel_gives` ("housing: Part.step differs"); see deviation 7. It was fixed, check-step was run, the fix was committed, and check-item was run again.
  - check-all, debug and release: **1662 passed, 0 failed, 26 ignored**. At cad-core-010 it was 1626 / 0 / 24: +36 is the 18 new tests in both profiles, and +2 ignored is the live Fusion test in both. No test was removed or loosened. `realised.rs`'s `>=` became `==`, which is tighter; `worker.rs` masks one counter, deviation 7.
  - Conformance: 27 examples, 0 facts differ.
  - `demos/run.sh all`: green.
  - Both appendix `--check` runs: green (Appendix A and Appendix B are current).
  - `test_register.py`: 15 OK.
- **New tests (18 run, 1 ignored):**
  - `cad-inspect/tests/fixtures.rs` (+5, pure): the sphere with its seam; the sphere with a vertex loop; the void; the oriented shell; two named solids read by name. **Red:** 3 of the 5 failed against a stub `inspect_solids` and the old measure (vertex-loop volume `Some(0.0)`; sphere unmeasured; the stub's error). The void and the oriented shell were green at their first run.
  - `cad-engine/tests/inspect.rs` (+2, kernel): the plate's per-step readings (pad (8,12,6,6,1,0), 8000, agrees; hole the tip's; `inspect.bbox` = `body.bbox`; no `missing`); every step of spindle-in-shell's spindle agrees, and its bearing shell has a box. Red by absence at `25e360d` (no `inspect.step.*` or `inspect.bbox` keys).
  - `cad-engine/tests/realised.rs` (changed, not added): from STEP, the fixture plate takes as many rounds as from its report (`==` where it was `>=`), and it agrees step for step.
  - `cad-fusion` (11 unit tests, pure):
    - the reply decoder (3): a reply and its report; typed errors; a line that is not a reply refused;
    - the worker (6), each against a listener of the test's own: send and read; a drop once, re-sent and counted; a drop twice → `Dropped`; no reply in the timeout and grace → `TimedOut`; no port file, or a dead port → `NotReachable`; a reply to another id → `Protocol`;
    - the oracle (2): counts balance into a genus or are no fact; the spike's script names its steps and sets `OUT`.
  - `cad-fusion/tests/fusion.rs` (1, **ignored**, live Fusion): the plate's board realised through Fusion; checks one valid body, the volume to 1e-6, a fact for each of the two steps, and the STEP read by cad-inspect (genus 1, volume, seams 0, (10,14,7,10)).
- **Conformance changes:** step 0 only. 2096 → 2823 facts: **727 new, 0 changed, 0 removed** (in the first re-record 5 were removed, `spindle-housing-plugged`'s `inspect.*`; fixed with the last-solid fallback before the commit). Steps 1–3 moved no fact.
- **Budgets (line by line):**
  - **cad-inspect 2 → 3** (step 0): `inspect_solids`, each solid of a file by its name, the reading one solid per step needs. Baseline +1 line.
  - **cad-fusion 14** (new, step 3):
    - the worker's `new`, `send`, `resent` and `port_file`: what a caller needs to reach the add-in and to know it re-sent;
    - `Reply`'s 7 readers (`ok`, `stdout`, `stderr`, `error`, `fusion`, `seconds`, `results`): its fields through methods, rule 14;
    - `Fusion::new` and `Fusion::reply`, and `spike_script`.
  - **cad-engine 62:** unchanged. The per-step reading is inside `Stepped` and `conformance`.
  - **Clusters (rule 14):** cad-fusion `api` 7 names, cad-inspect 7, both under 12. The ratchet's one review line is cad-vocab's `check`, 17 names, as before this item.
- **Dependencies:** no new external crate.
  - `cad-fusion` uses `serde_json`, already the workspace's (cad-freecad's probe, cad-mcp): the add-in's replies are JSON lines.
  - It uses `cad-board` for the oracle, and `cad-inspect` and `cad-vocab` as dev-dependencies.
  - The add-in uses Fusion's API and Python's standard library only.
- **Rule 8:** green. `cad-fusion` names no FreeCAD and no Python in code: the spike is a separate `.py` file it includes.
- **Lexicon:** 80 words. `git diff 25e360d -- crates/cad-vocab/src` is empty.
- **Build+test time per step:** under 20 min each. The longest was step 0: two conformance re-records at 52 s each, three check-step runs (the green one 2 min 37 s), and the touched tests. Nothing is left over.

## Deviations (with reasons)

1. **The solids are named through their products, not on `MANIFOLD_SOLID_BREP`.**
   - FreeCAD 1.1.4's STEP writer (`Import.export`, OCCT's XDE) puts an object's label on its `PRODUCT` and writes `MANIFOLD_SOLID_BREP('',…)`. FreeCAD exposes no OCCT writer setting that would name the solid.
   - So each step is a product named for its feature, with that step's solid, in one file. `inspect_solids` takes the solid's own name where it has one (the way Fusion is expected to write it) and its product's otherwise.
   - The ruling's intent holds: one file, one named solid per step. Its letter (a name on the solid entity) is not met for OCCT's exports.
   - The file is now an assembly of one product per step, at identity placements. `cad-inspect` does not apply `ITEM_DEFINED_TRANSFORMATION`s, so a step whose feature has a placement other than identity would read in its own coordinates. Counts and volume do not move; the box would. Every `inspect.bbox` equals `body.bbox` today.
2. **`<body>.step` is no longer the body alone.** The file the build exports (internal; read only by conformance and `Stepped`) now holds every step's solid. The user's `export step` (`solid_exports`) is unchanged and still writes the body alone.
3. **The oriented-shell fixture has no oriented face.** The ruling says "an oriented shell". The fixture is an `ORIENTED_CLOSED_SHELL` `.F.` over inward faces. A shell holding an `ORIENTED_FACE` cannot be read back valid, because OCCT drops the face (the OCCT finding above). `ORIENTED_FACE` stays untested by a fixture.
4. **Steps 1 and 2 stopped as the prompt says.** Fusion was not reachable, so there is no Fusion version, no schema probe, no spike facts and no measured seam row. Their scripts are committed and unrun. Nothing emulates Fusion: the worker's unit tests use a socket of their own and test the client, not Fusion.
5. **The skipped live test passes.** Without `CAD_FUSION=1` and the port file it prints why and returns, as the prompt's "ignored unless …" asks. check-exit sets `CAD_FUSION=1` by default, so there it fails if the add-in is loaded and the spike disagrees, and it passes, saying why, if the add-in is not loaded.
7. **A test was changed to mask a per-process counter.** With one product per step, OCCT writes a `NEXT_ASSEMBLY_USAGE_OCCURRENCE` whose id is a counter the process keeps across exports. The persistent worker's ids therefore run on (`'18'…`), where a per-run export starts at `'1'`. `tests/worker.rs` compares the two `Part.step` files byte for byte apart from the timestamp line, and it now masks that id too. This is the same kind of per-run field as FreeCAD's object ids in V&S "What the same document means". Everything else is still compared byte for byte, and the worker's and the per-run's `Part.step` agree. The fix is its own commit (`b753a50`), so no commit was amended.
6. **Red runs.** Step 0's fixtures were red against a stub (3 of 5; one a silent wrong volume). The per-step conformance tests are red by absence at `25e360d`, not by a run. The cad-fusion tests were written with the code, and their red is not shown.

## Open questions

1. **What does `BRepBody.isValid` check?** In Fusion's API, `isValid` on an object usually means "this reference still points at a live object", not "this B-rep is geometrically valid". The dispatch reads `isValid` as validity (T5.4: "`isValid` as the validity read"). The probe will record its documentation line. If it is the reference check, then Fusion's geometric validity is something else (`BRepBody` has `isSolid`; there may be a check through the B-rep or a `TemporaryBRepManager` call), and the oracle's `validity()` stays `RegenerationOnly` until a ruling. This changes what T5.4 takes as validity, so it is raised now.
2. **Per-step STEP from Fusion.** Ruling 1 wants one named solid per step. Fusion exports the design as it stands. One named body per step in one file would mean copying each step's body (by timeline rollback, as the spike does for counts) into the file, for example with a `TemporaryBRepManager` copy into a body named for its step, and then exporting. Is that the emitter's job in T5.4, or is a fact per step from the B-rep counts, with a STEP only of the tip, enough for Fusion?
3. **An oriented-face fixture.** OCCT drops `ORIENTED_FACE` inside a shell, so no fixture with one can be read back valid by FreeCAD. Should such a fixture wait until Fusion can read one back, or be tested from the file alone without a kernel's read-back (a change to how step 0's fixtures are vouched for)?

## R/T

Open questions raised 3 · halt no · A.12 bumps 0 · Appendix A rows proposed 1 (the Fusion seam row, pending measurement) · Appendix B checks added 0 · check rules widened 0 · crates added 1 (`cad-fusion`) · fixtures added 5 · step readings 139, agreeing 139 · Fusion reachable **no** · check-item green at `b753a50` (1662 / 0 / 26; conformance 27 examples, 0 differ) · lexicon 80 words.
