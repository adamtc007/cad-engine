## ID

cad-asm-000 · branch `main` · HEAD `cff50e8` (four commits on `a4d09a7`; a fifth step was not run, see Done) · pushed: no · parent: EOP-DISPATCH-CAD-T3 item **T3.0** (housekeeping from the T2 exit), tranche T3 · answers the rulings on cad-ref-007 (2026-10-21): 1 (normalisation), 4 (Appendix B column), 5 (title block), 6 (two hashes).

## Done

- **Step 1** `ab0abdd`: `sheet :title "…" :number "…" :drawn-by "…"`. The scale is written from the sheet's views. All 16 texts the ISO 5457 template offers are written, the rest blank. The GUI SVG carries the title and no "A. Nemesis".
- **Step 2** `e836fc5`: set hash and chain hash, in source (Appendix A, `substrate-map.py`) and at runtime. Set drift is `SubstrateDrift`; chain drift is reported only.
- **Step 3** `235111e`: Appendix B has a depends-on table per reaction and a column per feature, regenerated, `--check` current.
- **Step 4** `cff50e8`: persistent headless worker, with fallback. Housing drawing 2.00–2.39 s → 0.92 s.
- **Step 5 not run:** `FREECAD_NEXT` is not set and no FreeCAD 26.3 is installed. Only `/Applications/FreeCAD.app`, 1.1.4, is on this Mac. The runner is ready.
- **Outside the five steps** `a91c23d`: the normalisation of ruling 1 (see Deviations 6).

No halt.

## Files

| Commit | Paths |
| --- | --- |
| `ab0abdd` (1) | cad-vocab `reader.rs` (a `"text"` token), `types.rs` (`Ty::Text`), `problem.rs` (C0059, C0060), `check.rs`, `lexicon.dsl`, new `tests/title_block.rs`, `tests/plate.rs`; cad-board `board.rs`, `drawing.rs`, `lib.rs`; cad-lower `lower.rs`, `model.rs`, `tests/lower.rs`; cad-freecad `emit.rs`, `substrate.rs` (RECIPES: `EditableTexts`), `tests/emit.rs`, `tests/render.rs`; cad-engine new `tests/title_block.rs`; `examples/spindle-housing-drawing.cad`; `conformance/1.1.4.facts` (3 facts); `public-api/*`, `budgets.txt` |
| `a91c23d` | cad-engine `tests/common/mod.rs`; `conformance/1.1.4.facts` (86 lines) |
| `e836fc5` (2) | cad-freecad `substrate.rs`, `run.rs`; cad-engine `outcome.rs`, `build.rs`, `tests/substrate.rs`, `examples/conformance.rs`; cad-mcp `answer.rs`; `scripts/substrate-map.py`; V&S Appendix A (recipe table only, generated); `docs/zed-context-server.md`; `public-api/cad-engine.txt`, `cad-freecad.txt` |
| `235111e` (3) | cad-board `kinds.rs` (`Reaction::ALL`), `examples/euler_catalogue.rs`; V&S Appendix B (generated); `public-api/cad-board.txt` |
| `cff50e8` (4) | cad-freecad new `src/worker.rs`, `lib.rs`, `run.rs`; cad-engine `kernel.rs`, `build.rs`, `lib.rs`, `outcome.rs`, new `tests/worker.rs`, new `examples/rounds.rs`, `examples/scale.rs`; cad-mcp `answer.rs`; `docs/zed-context-server.md`; `public-api/*`, `budgets.txt` |

Only generated blocks of `docs/eop/…V&S…md` changed (Appendix A's recipe table, Appendix B). Nothing else under `docs/eop/` was touched. `AGENTS.md` was not touched.

## Tests

- **Gate:** `scripts/check-all.sh` green at HEAD. Debug and release both pass. `cargo test --workspace`: 477 passed, 0 failed, 3 ignored (the GUI tests). With `FREECAD_GUI=1`: 480 passed, 0 failed, 0 ignored.
- **GUI mode ran: yes.** The three render tests passed on this Mac at step 1 and again after step 4 (`FREECAD_GUI=1 cargo test -p cad-freecad --test render`). The housing SVG carries `>Spindle housing<`, `>SH-001<`, `>cad-engine<` and `>1:2<`, and none of "A. Nemesis", "B. Hecate", "ISO 5457 template", "Stainless steel", "Component Drawing", "ISO 2768-m", "YYYY-MM-DD", "X / Y", "DN", "AAA". The cube SVG carries `>1:1<` and no shipped text.
- **Ratchet line at HEAD:**
  > roots are `pub mod api` only; surfaces equal their baselines; fns within budget (cad-board 236/236 cad-engine 27/27 cad-freecad 14/14 cad-lower 4/4 cad-mcp 10/10 cad-vocab 59/59)
- **Budget raises,** each with its reason in `budgets.txt`: cad-board 234→236 (`Board::set_title_block`, `Sheet::title_block`); cad-freecad 12→14 (`Session::new`, `::run`); cad-engine 26→27 (`Persistent::new`). Steps 2 and 3 added plain-record fields and one constant, and no functions.
- **Conformance:** `scripts/conformance.sh` says 9 examples, 0 facts differ from 1.1.4, run through the worker against a baseline recorded per-run. `--repeat 8` (before step 4) and `--repeat 5` (after) are byte-stable: yes.
- `scripts/substrate-map.py --check` and `scripts/euler-catalogue.py --check` both say current.
- **Red then green (new tests):**
  - Checker: `cad-vocab/tests/title_block.rs` (2) and one reader test.
  - Lowering: `a_sheets_title_block_is_its_texts_and_the_scale_of_its_views`.
  - Emitted lines: the drawing emit test.
  - Document: `cad-engine/tests/title_block.rs`.
  - Hash split: the drift-split unit test (rewritten) and a set-hash test, plus the chain-pin case in `tests/substrate.rs`.
  - Worker: 4 unit tests (stand-in and real worker) and 2 in `tests/worker.rs`.

### Step 4: the worker, before and after

Release build, this Mac, `examples/rounds.rs` and `examples/scale.rs`. `CAD_WORKER=off` is the per-run "before".

| Example | Per-run (before) | Worker (after) |
| --- | --- | --- |
| Housing drawing, 6 rounds, 5 builds | 2.00–2.39 s in all (rounds 0.22–0.46 s each) | 0.92 s in all in every build (rounds 0.21, 0.05, 0.09, 0.17, 0.20, 0.20; the 0.21 s first round includes the start-up) |
| 64-hole scale housing, 2 rounds, 3 builds | 4.41–4.44 s (2.21 + 2.23) | 4.18–4.21 s (2.19 + 2.00) |

The scale example gains little because the kernel's own work (about 2 s a round) dominates; the saving is the ~0.2 s start-up per later round.

### Step 2: FreeCAD 1.0.0 against 1.1.4 (source recipe, `substrate-map.py --against 1.0.0`)

17 of 18 targets moved: **3 at the set level** (a build would stop) and **14 at the chain level only** (informational). `DrawSVGTemplate` is unchanged.

| Level | Targets |
| --- | --- |
| Set (3) | `PartDesign::Pocket` (`Type`'s values), `PartDesign::LinearPattern` (`Mode`'s values: `Extent, Spacing` → `length, offset, …`), `TechDraw::DrawProjGroup` (`ProjectionType`: `First angle, Third angle` → `First Angle, Third Angle`, which the lowering writes as `'Third angle'`) |
| Chain only (14) | Body, SketchObject, Line, Plane, Pad, Fillet, Chamfer, PolarPattern, MultiTransform, DrawPage, DrawProjGroupItem, DrawViewPart, DrawViewSection, DrawViewDimension |

The set-level moves are real breaks to the lowering. The chain-level ones are mostly properties declared elsewhere (`_ElementMapVersion`, the caption properties, class-chain names).

## Deviations

1. **A text literal in the reader.** `"…"` is a new token (closes on its line; no quote inside it; C0059 if unclosed). C0060 is text with no key before it. `Ty::Text` is a named value only. The prompt names `:title "…"` and the reader had no strings. Public surface: `TokenKind::Text`, `Ty::Text`, `ProblemKind::BadText` and `::StrayText`, all enum variants.
2. **`sheet` takes no `:scale`.** Ruling 5 on cad-ref-007 lists `:scale`; this prompt says the scale is written from the views, so I followed the prompt. See open question 1.
3. **All 16 template fields are written, not only the four.** The four are name (`creator`), title, drawing number and scale. The rest are blank: date, sheet number, revision, language, three approval and tolerance fields, material, document type and the four owner lines. They each ship with someone else's words or a placeholder, and the prompt says "never left as shipped". A date would also break byte stability.
4. **The set hash excludes where a property is declared.** It is over name, type and enumeration values. The "declared in" column stays in the table but is not hashed. Otherwise a property moving up a class would count as a set-level move, and the set split would not be "few".
5. **`schema` is the chain hash.** It was already a hash over every property of the lowering's types. I added `set_hash` beside it rather than renaming it, so the header, MCP and conformance names stay. The pinned `substrate/1.1.4.json` is unchanged.
6. **An extra commit, `a91c23d`, outside the five steps: ruling 1 on cad-ref-007.** The normalisation now renumbers the `:H<id>:<width>` field, written `:H#k:#`. Without it `spindle-housing-patterned` was flaky and the conformance runs for steps 2 and 4 could not be trusted. Every example is now byte-stable over 8 builds. `conformance/1.1.4.facts` was re-recorded twice: 3 facts in step 1 because the `Document.xml` digests moved with `EditableTexts`, and 86 lines here, the Shape.Map digests. A comparison right after each recording says 0 differ.
7. **`build` now uses the worker by default.** `Headless` stays the per-run unit-struct kernel, which the tests use. The new `Persistent` is what `build` creates, one per call. `CAD_WORKER=off` runs every round per-run. I read "Headless stays the default" as the headless executor over the GUI one, not as per-run over the worker.
8. **The worker's stderr is discarded.** Python tracebacks reach the report through stdout, but FreeCAD's C++ stderr is lost when a worker round fails. A per-run `Incomplete` carries it.
9. **Appendix A/B were regenerated in place (generated blocks only).** `docs/zed-context-server.md` also mentions `worker`, the two hashes and `chain_drift`.
10. **`Reaction::ALL` is a new public constant (no fn).** It lets the catalogue list every reaction.
11. **The step 1 commit message first went in without its trailer separated by a blank line.** I amended my own commit before going on; nothing was pushed.

## Open questions

1. **`sheet :scale`:** ruling 5 lists it and this prompt derives the scale from the views. Is there a case for an explicit `:scale` override on the sheet, say for a sheet with no view yet?
2. **Other title-block fields** (date of issue, revision, sheet number, document type, material): leave them blank, or give `sheet` named values for them? A date would break byte stability unless it is the source's.
3. **The three set-level moves against 1.0.0:** these are real breaks for a 1.0.0 substrate. No 1.0.0 pin exists. Is 1.0.0 meant to be supported, or is the comparison only a calibration of the detector?
4. **Worker by default:** `build` keeps one FreeCAD process alive per call and dies with it. Is that the wanted lifetime, or should the MCP server hold one across calls? That is a larger change, and `export` and `render` would then share it.
5. **26.3:** a binary is needed. With `FREECAD_NEXT` set, `scripts/conformance.sh` and `cargo run -p cad-freecad --example substrate` will report at all three levels, and nothing is fixed.

## R/T

open questions raised: 5 · halt: no · A.12 bumps: 0 · Appendix B checks added: 1 (the depends-on table and column)
