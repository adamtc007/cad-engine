# cad-core-076 — the kernel's document becomes a crate (1 of 2)

## ID

cad-core-076, branch `main`. Build commit `970f6f3` (one commit, as the prompt asked), and this receipt's commit after it. Parent: `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-075" (2026-12-15), and the owner's line of 2026-12-15 21:22 ruling home (i). The design is receipt cad-core-075, answers 1, 2, 3 (home (i)) and 6, and slice 1 of answer 7 with proofs P1 and P2. check-step passed before the commit; `scripts/check-item.sh` passed once on this item's own run, in **159 s**. **Pushed** to `origin main` after the receipt's commit (AGENTS rule 19).

**Stop conditions: none met.** Everything compiles behind the re-exports with no consumer changed. No dependency cycle. Budgets 15, 11, 319. No test count changed. Both self-tests green. All five appendices current. No emitted script and no recorded fact differs.

## Done

1. **`crates/cad-document`**, a new crate that depends on no workspace crate:
   - `model.rs`, `kernel.rs` and `counts.rs` moved from cad-lower with `git mv`. Git records them as renames; `kernel.rs` changed in one `use` line.
   - The type half of `assembly.rs` (98 lines): `BODY`, `CONTAINER`, `PartDocument`, `PlaceholderShape`, `Placeholder`, `LinkTarget`, `Link`, `NestedPair` and `Assembly`, word for word, under a new module doc. cad-lower's `assembly.rs` keeps the lowering half (166 lines): `subname`, `CLEAR_BY_BOUNDS`, `shape` and `lower_assembly`.
   - `profile.rs`: `KernelProfile` with `ALL`, `name` and `verified`, its doc and derives unchanged.
   - `api` has four groups: `part` 15 names, `drawing` 21, `assembly` 9, `kernel` 7. `Sketch::rectangle` and `::circle` are behind cad-document's own `test-fixtures`.
2. **cad-board** depends on cad-document. It re-exports `KernelProfile` at `api::ledger`, where it has always been. `native_extension` (`pub(crate)`, used by `sheet.rs`) and `per_periodic_wall` (private) stay in `delta.rs` as free functions with their bodies unchanged, so `"FCStd"` stays out of the new crate. Six call sites now use the free-function form.
3. **cad-lower re-exports every moved name at its old path** (`api::part`, `api::drawing`, `api::assembly`, `api::kernel`). No consumer changed: cad-freecad, cad-fusion, cad-engine, cad-vocab, cad-mcp and the tests were not touched. cad-lower's `test-fixtures` now forwards to `cad-document/test-fixtures`.
4. **Manifests, the salt and the gate:**
   - The workspace `Cargo.toml` gains `cad-document`. cad-lower's description now names the lowering and the report readers.
   - The salt list (`scripts/gate-lib.sh`) gains `crates/cad-document/src/{model,assembly}.rs`.
   - `check-step.sh --self-test` now asserts both files are salted, and that cad-document's `kernel`, `counts` and `profile` are not.
   - `impact.py --self-test` has a new red case: "cad-document: it and its direct dependents".
   - The impact map is regenerated.
   - New baseline `public-api/cad-document.txt`. Regenerated baselines: cad-board, cad-lower, cad-engine, cad-freecad, cad-fusion and cad-vocab.
   - Budget lines, each with its reason: cad-document 15, cad-lower 11, cad-board 319.

## Files

All in `970f6f3`:
- `Cargo.toml`, `Cargo.lock`
- `crates/cad-document/{Cargo.toml, src/lib.rs, src/assembly.rs, src/profile.rs}` (new), `src/{model,kernel,counts}.rs` (renamed from cad-lower)
- `crates/cad-board/{Cargo.toml, src/lib.rs, src/board.rs, src/delta.rs, src/drawing/sheet.rs}`
- `crates/cad-lower/{Cargo.toml, src/lib.rs, src/assembly.rs, src/lower.rs, src/topology.rs}`
- `crates/cad-engine/tests/impact.toml` (generated)
- `scripts/gate-lib.sh`, `scripts/check-step.sh`, `scripts/impact.py`
- `public-api/budgets.txt`, `public-api/{cad-document,cad-board,cad-lower,cad-engine,cad-freecad,cad-fusion,cad-vocab}.txt`

Plus `receipts/inbox/cad-core-076.md` (this receipt).

## Dependency table (normal edges between workspace crates, from `cargo metadata`)

| Crate | Before | After (this item) |
|---|---|---|
| board-core | — | — |
| cad-document | (none) | — (new; no workspace dependency) |
| cad-board | board-core | board-core, **cad-document** |
| cad-vocab | cad-board | cad-board |
| cad-lower | cad-board, cad-vocab | cad-board, cad-vocab, **cad-document** |
| cad-freecad | cad-board, cad-lower | cad-board, cad-lower (cad-core-077) |
| cad-fusion | cad-board, cad-lower | cad-board, cad-lower (cad-core-077) |
| cad-engine | cad-board, cad-freecad, cad-inspect, cad-lower, cad-vocab | unchanged (cad-core-077) |
| cad-mcp | cad-board, cad-engine, cad-inspect, cad-vocab | unchanged |
| cad-inspect | — | — |

- Edges added: 2. Removed: 0. No cycle.
- The impact map gives cad-document the dependents cad-board and cad-lower for now. The emitters and cad-engine join when cad-core-077 rewrites their imports.

## Tests

- **check-step**, run on the touched paths with `--paths`: **green, 723 s**, 10 stages, 0 failed.
  - Stages: fmt 1 s, clippy 1 s, ratchet 5 s, impact map 1 s, the pure crates 17 s (board-core, cad-board, cad-document, cad-fusion, cad-inspect, cad-lower, cad-vocab), cad-engine 655 s, cad-freecad 9 s, cad-mcp 30 s, and both self-tests.
  - cad-engine ran whole and cold, because the salt changed (cad-core-075, answer 6).
- **`check-step.sh --self-test`:** green ("run store: salt and prune green"). **`impact.py --self-test`:** green, the new case included. **`impact.py --check`:** current, 93 kernel test files mapped.
- **The ratchet:** green. Every crate is within budget: board-core 127/127, cad-board 319/319, cad-document 15/15, cad-engine 62/62, cad-freecad 6/6, cad-fusion 14/14, cad-inspect 3/3, cad-lower 11/11, cad-mcp 17/17, cad-vocab 122/122. Hand-written functions total 687 before and after.
- **The five appendix `--check`s:** A (substrate-map), A2 (fusion-appendix), B (euler-catalogue), F (lexicon-appendix) and G (coverage-appendix) are all current.
- **Test count:** 1,300 `#[test]` functions under `crates/` at HEAD before the build and 1,300 after. The 3 tests in `counts.rs` moved with the file and run under cad-document. check-item's own run: 1,300 passed, 0 failed, 63 ignored.
- **`scripts/check-item.sh`: green, 159 s**, 11 stages, 0 failed. Stages: impact map 1 s, check-all 126 s, conformance 28 s, demos 2 s, the five appendices 1 s, owner-text 0 s, register-test 1 s.
  - Conformance: t6 53, toolroom 49 and proa 18 examples. **0 facts differ** from 1.1.4.

### P1: the public-api diff, as run

`git diff -U0` over the baselines of cad-board, cad-engine, cad-freecad, cad-fusion and cad-vocab finds only two kinds of change:
- **Path text.** `cad_lower::kernel::Kernel`, `cad_lower::model::Body`, `cad_lower::kernel::{Report,RunError}`, `cad_lower::assembly::Assembly` and `cad_lower::counts::Counts` now read `cad_document::…`. `cad_board::{delta,api::ledger}::KernelProfile` now reads `cad_document::profile::KernelProfile`, in signatures that are otherwise unchanged (`Board::on`, `Board::kernel_profile`, `Export::written`, `postcondition_on`, `check_on`, `check_design_on`, `conformance_facts_on`, `Failure::Unbalanced::counts`, the `Kernel` impls of `Headless`, `Persistent` and `FusionKernel`, `run`, `render_png`, `substrate`, `kernel_version`, `body_script`, `sheets_not_emitted`).
- **The move named.** cad-board loses `KernelProfile`'s enum, its variants, `ALL`, `name`, `verified` and its derived impls, and gains one line, `pub use cad_board::api::ledger::KernelProfile`.

For cad-lower and cad-document together, a script normalised the paths and compared the result with cad-lower's old baseline:
- **0 lines** of the old surface are missing.
- **69 lines are new**: `KernelProfile`'s 17 lines (the move from cad-board), the `pub use` re-export lines and the module lines.

### P2: the golden emitters, as run

`cargo test --profile test-release -p cad-freecad --test emit -p cad-fusion --test emit`:
- cad-freecad `emit`: 7 passed, 0 failed. This includes the `tests/golden/plate.py` comparison, byte for byte.
- cad-fusion `emit`: 5 passed, 0 failed.
- No golden file changed.

## Deviations (with reasons)

1. **check-item did not run from a cold store, though the prompt said it would.** The salt changed with the build commit, so the first gate run after it was cold, and that was check-step. Its cad-engine stage ran whole (655 s) and rebuilt the corpus designs it reaches from source under the new salt. check-item then found most of them in the store: conformance took 28 s, not a from-source rebuild.
   - What the 0-differ result stands on: facts made from source by this commit's code, within this session.
   - The cold time is check-step's 723 s. check-item's own time is 159 s.
   - I did not run a second check-item with `CAD_RUN_CACHE=off`. Rule 3 (e) says check-item runs once, and the prompt did not ask for it. The ruler may want cad-core-077's gate run cold on purpose. Its slices change the salt again anyway: cad-freecad's `emit`/`run`/`worker` are salted.
2. **check-step was run with `--paths`, not on the plain `git diff`.** The tree holds untracked files that are not mine: `.DS_Store`, `substrate/.DS_Store`, `briefs/proa.cad.bak`, and the owner's `docs/eop/EOP-VS-PROA-001_v0.28.md`, which appeared during the session. I listed exactly my paths, including the three old paths of the renamed files, so none of the owner's files reached the plan.
3. **Doc wording in the new files.** I wrote new module docs for `cad-document/src/lib.rs`, `assembly.rs` and `profile.rs`, a doc on cad-board's re-export, and a new first paragraph for cad-lower's `lib.rs`. Each new crate root or split file needs its own doc. **No moved comment was reworded:** the `RESULT done=True` and "OCCT, FreeCAD's kernel" comments are as they were (cad-core-077's).
4. **`native_extension` and `per_periodic_wall` became free functions with their doc comments kept.** I did not reword "What one periodic wall changes from OCCT's counts". It is cad-board's text and stays there.
5. **The owner committed during the session** (`372152b`, `4fc5a8e`, docs and the proa review). My commit sits on top of them, and none of their paths overlap mine. The push carries them, as rule 19's push of `main` does.

## Open questions

1. **The cold-store proof** (deviation 1). Is check-step's cold cad-engine stage plus check-item's 0 differ enough for this item? Or should cad-core-077's item gate run with `CAD_RUN_CACHE=off`, or with a fresh `CAD_RUN_CACHE_DIR`, to give the from-source number the dispatch expects?

## Review lines (rule 14, clusters)

- cad-document `model` contributes 36 names (past 12). It is the same cluster cad-lower carried, moved as it is, and cad-core-075 answer 5 says why it is not split.
- **cad-lower now shows four re-export clusters past 12:** `cad_document::api::drawing` 21, `::part` 15, `::assembly` 9 and `::kernel` 6, 64 names in all. They are temporary and go when cad-core-077 drops the re-exports. cad-lower is then `lower` and `report`, 11 functions.

## Notes for a later session (cad-core-077)

- **The consumers still on old paths.** The re-exports live in `crates/cad-lower/src/lib.rs`, in `api::{part,drawing,assembly,kernel}`.
  - Every `cad_lower::api::{part,drawing,assembly,kernel}::X` in cad-freecad, cad-fusion and cad-engine (tests too) goes to `cad_document::api::…`. The exceptions stay in cad-lower: `lower_assembly`, `options_table`, `Frame`, `datum_frame`, `dimension_value`, `frame`, `topology` and `view_geometry`.
  - cad-freecad's `kernel.rs` still names `cad_board::api::ledger::KernelProfile`, as do cad-engine's tests. Re-point them to `cad_document::api::kernel::KernelProfile` where cad-board leaves the crate's normal dependencies.
- **cad-core-075's target groups** (`options_table` and `lower_assembly` into `api::lower`, a new `api::report` for the readers) are **not** made here. Today `api::drawing::options_table`, `api::assembly::lower_assembly` and `api::kernel::{Frame, …}` are where they were.
- **The test fixtures.** cad-lower's `test-fixtures` forwards to `cad-document/test-fixtures`. When cad-freecad's dev-dependency moves to cad-document, give it `features = ["test-fixtures"]` there.
- **The impact map gains dependents.** Regenerate it after the manifests change. cad-document's dependents then gain cad-freecad, cad-fusion and cad-engine. cad-core-075's answer 6 predicts that cad-freecad leaves cad-board's dependents and becomes `dev_tests = ["cad-freecad/from_source", "cad-freecad/rehearsal"]`.
- **The salt changes again** with any edit to cad-freecad's `emit`/`run`/`worker`/`substrate` or to cad-lower's or cad-document's salted files. The first gate after that runs cold.
- **Law 13's sentence and AGENTS rules 14 and 16** are the ruler's and the owner's (cad-core-075, answer 6), and none is touched here.

## R/T

1 open question raised · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

- Removed my scratch files `/tmp/cad076-*` and `/tmp/old-lower.txt`.
- No database, worktree or scratch directory was made.
- `df -h ~` shows 451 GB free, so `target/` is kept for the next session's build (AGENTS rule 3).
