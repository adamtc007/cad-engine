# cad-core-075 — the kernel's document as a crate of its own (entry)

## ID

cad-core-075, branch `main`, HEAD `37d0a85`. **Not committed and not pushed.** This is an entry item: nothing is built in the repository, and the prompt's gate is that `git status` shows this receipt alone. It does, apart from the untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak`, which were there at the start. None of the three is mine and none was touched.

Parent: `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-072", and the owner's line after it (2026-12-15, "1 agree 2 agree"). The finding: receipt cad-core-072, answer 4, cluster 1, and open question 3.

**Stop conditions: none met.**
- *A dependency cycle:* neither home makes one. Cargo resolved and built both (below).
- *A FreeCAD or Fusion name in what would move:* one, `SolidFormat::Fcstd`. It is already ruled on the board and in the lexicon (T5, ruling 3 on `export :as fcstd`), so I judged it is not the stop. Deviation 2 gives the reasons; the ruler may judge otherwise.
- *A change of behaviour:* none. The move changes paths, not code.

## Done

- In a scratch clone outside the repository (`/tmp/cad-075-scratch`, now removed), I built both homes for `KernelProfile` in full:
  - (i) it moves into the new crate;
  - (ii) it stays in cad-board.
- Each was built with `cargo check` and `cargo clippy --workspace --all-targets -D warnings`, both clean. Each ran the pure tests and `cargo public-api` on every crate it touches.
- Option (i) also ran the five appendix `--check`s, `impact.py --check` / `--self-test` / `--reach`, and the run-store salt.
- I found who reads each name of the new crate with the compiler (answer 5).
- Answered 1 to 7 below.

## Files

`receipts/inbox/cad-core-075.md` (this receipt). Nothing else.

## Tests

None in the repository. The gate is `git status`. In the scratch clone, in the debug profile (measurement only, not a gate):

| | main | (i) | (ii) |
|---|---|---|---|
| board-core, cad-board, cad-lower, cad-vocab, cad-fusion (+ cad-document), `--lib --tests` | 715 passed, 0 failed | 715, 0 | 715, 0 |
| cad-freecad pure: lib, `emit` (the `plate.py` golden), `rule8` | 29, 0 | 29, 0 | 29, 0 |
| `clippy --workspace --all-targets -D warnings` | — | clean | clean |
| Appendix `--check`: A, A2, B, F, G | — | all current | not run |
| `impact.py --self-test` | — | green | not run |

The three tests of `counts.rs` move with it and are still counted. No kernel test was run, because the entry has no FreeCAD stage. Answer 7 says how the build shows the corpus and the scripts unchanged.

## 1. The crate's name

**`cad-document`: the kernel's document.** It holds the documents a kernel is handed to build (the part, its drawing, the assembly), what the kernel hands back (its report and the counts read from it, and, under home (i), the profile it says it is), and the contract between the two. It will never hold the board, the lexicon, the lowering, a kernel's script, or a kernel's own object names.

The one kernel name it carries is `SolidFormat::Fcstd`, the lowering of the ruled source word `fcstd` (open question 2).

## 2. Exactly what moves

From cad-lower to cad-document (`git mv`, so history follows):

| File | Lines | What goes | What stays in cad-lower |
|---|---|---|---|
| `model.rs` | 620 | all of it: the part and drawing records (36 names), with `Sketch::rectangle` and `Sketch::circle` behind cad-document's own `test-fixtures` | nothing |
| `kernel.rs` | 146 | all of it: `Kernel`, `Report`, `RunError`, `NOT_EMITTED`. One `use` line changes: where `KernelProfile` comes from | nothing |
| `counts.rs` | 111 | all of it: `Counts`, `counts`, `Counts::genus`, and its 3 tests | nothing |
| `assembly.rs` | 256 | **97 lines** (91 of the original, plus a 3-line header and a `use`): `BODY`, `CONTAINER`, `PartDocument`, `PlaceholderShape`, `Placeholder`, `LinkTarget`, `Link`, `NestedPair`, `Assembly` | **166 lines**: `subname`, `CLEAR_BY_BOUNDS`, `shape`, `lower_assembly`, and their `use` lines (they read the board and the program) |
| `lib.rs` | 74 | a new cad-document root, 63 lines, `pub mod api` with `part`, `drawing`, `assembly`, `kernel` | cad-lower's root is 43 lines: `api::lower` (`lower`, `lower_prefix`, `lower_assembly`, `finished_body`, `object_name`, `options_table`) and `api::report` (the report readers) |
| `topology.rs` | 726 | **nothing** | all of it. It reads a report into the board's types (`Shape`, `Topology`, `ViewGeometry`), so it needs cad-board. It also parses FreeCAD's element-map tags (`FAC`, `:G0;XTR`, `CUT`), which would be a FreeCAD name in the new crate (Law 13) |
| `lower.rs` | 1,216 | nothing | all of it. Its one `use crate::model` block becomes two `use cad_document::…` blocks, and one path to `BODY` changes (1,219 lines after) |

`options_table` moves from `api::drawing` to `api::lower`, and `lower_assembly` from `api::assembly` to `api::lower`: both are lowering, not document. In the scratch I named the report readers' module `api::report`, because `api::kernel` would now hold only them. That name is the ruler's call; it changes nothing else.

**Under home (i) only,** this moves from cad-board's `delta.rs` (lines 133–190, 58 lines) to cad-document's `profile.rs` (42 lines): the enum `KernelProfile` with `ALL`, `name` and `verified`. Two methods stay in cad-board as free functions with their bodies unchanged:
- `per_periodic_wall(profile)`, private: it returns the board's `Delta`;
- `native_extension(profile)`, `pub(crate)`: `sheet.rs` calls it. It keeps the `"FCStd"` string in cad-board and out of the new crate.

cad-board re-exports `KernelProfile` from `api::ledger`, so cad-vocab, cad-mcp, cad-engine and cad-board's own example keep their imports. The emitters name it as `cad_document::api::kernel::KernelProfile`.

**Changed by the move, (i):** 55 files, 403 lines in and 340 out. By crate: cad-board 5, cad-document 7, cad-engine 19, cad-freecad 9, cad-fusion 7, cad-lower 6, and the workspace `Cargo.toml` and `Cargo.lock`. **(ii):** 49 files, 336 lines in and 276 out.

In cad-freecad's and cad-fusion's `src`, the diff is 70 lines, and every one is a `use` line or a path prefix. I checked this with a grep for any other kind of line; it found none.

## 3. `KernelProfile`'s home, both ways

Both homes were built in the scratch clone. "Edges" below are normal dependencies between workspace crates.

**Before (main):**

| Crate | Depends on |
|---|---|
| board-core | — |
| cad-board | board-core |
| cad-vocab | cad-board |
| cad-lower | cad-board, cad-vocab |
| cad-freecad | **cad-lower, cad-board** |
| cad-fusion | cad-board, **cad-lower** |
| cad-engine | cad-board, cad-vocab, cad-lower, cad-freecad, cad-inspect |
| cad-mcp | cad-board, cad-vocab, cad-engine, cad-inspect |

**(i) `KernelProfile` in cad-document; cad-board depends on it**

| Crate | Depends on | Change |
|---|---|---|
| cad-document | — | new; no workspace dependency |
| cad-board | board-core, cad-document | + 1 |
| cad-lower | cad-board, cad-vocab, cad-document | + 1 |
| cad-freecad | cad-document | + 1. cad-lower and cad-board each become a dev-dependency only |
| cad-fusion | cad-board, cad-document | + 1. cad-lower becomes a dev-dependency only |
| cad-engine | … + cad-document | + 1 |

- Edges added: 5. Removed: 3 (freecad → lower, freecad → board, fusion → lower). All three stay as dev-dependencies for tests.
- `cargo tree -e normal`: **cad-freecad reaches cad-document and serde_json, and nothing else of the workspace.** Its library cannot name the board or the lowering. The one call to `lower` is in a `#[cfg(test)]` module of `substrate.rs`, served by the dev-dependency.
- **cad-fusion still reaches the board, in both homes.** Its oracle is the board's `Oracle<Cad, Board>` (oracle.rs: `Board`, `Facts`, `Cursor`, `Key`, `Realised`, `Schema`, `Validity`, `Euler`). Its emitter also uses `cad_board::api::core::Hash` to key a part's sent script (`emit/assembly.rs:148`). It no longer reaches the lowering.

**(ii) `KernelProfile` stays in cad-board; cad-document depends on the board**

| Crate | Depends on | Change |
|---|---|---|
| cad-document | cad-board (and so board-core) | new |
| cad-board | board-core | none |
| cad-lower, cad-fusion, cad-engine | as in (i) | as in (i) |
| cad-freecad, (ii-a) | cad-document, cad-board | keeps its board edge, to name `KernelProfile` |
| cad-freecad, (ii-b) | cad-document | built: cad-document re-exports `KernelProfile` in `api::kernel`, and cad-freecad drops its board edge |

- Edges added: 5. Removed: 3 under (ii-b), 2 under (ii-a).
- In both forms the board is under cad-freecad's build: `cargo tree` shows cad-document → cad-board → board-core.
- Under (ii-b) cad-freecad cannot *name* `cad_board`, but the document crate can name all of it.

**Public surface of each crate touched** (`cargo public-api -ss`; hand-written fns as the ratchet counts them; public struct fields)

| Crate | main: lines / fns / fields | (i) | (ii) | What changed |
|---|---|---|---|---|
| cad-document | — | 667 / **15** / 142 | 651 / **13** / 142 | new |
| cad-lower | 716 / 24 / 145 | 69 / 11 / 3 | 69 / 11 / 3 | the document out |
| cad-board | 3,560 / 321 / 91 | 3,544 / **319** / 91 | 3,560 / 321 / 91, byte-equal | (i): `name` and `verified` out; 3 signatures name the new path; 1 re-export line |
| cad-freecad | 71 / 6 / 10 | 71 / 6 / 10 | 71 / 6 / 10 | path text only |
| cad-fusion | 102 / 14 / 0 | 102 / 14 / 0 | 102 / 14 / 0 | path text only |
| cad-engine | 595 / 62 / 176 | 595 / 62 / 176 | 595 / 62 / 176 | path text only (its `Kernel` re-export, `Counts` in `Failure::Unbalanced`) |
| cad-vocab | (baseline) | 1 line: `check_on`'s `KernelProfile` path | unchanged | |
| board-core, cad-mcp, cad-inspect | | unchanged | unchanged | |

Hand-written functions across the nine crates (ten after the move): **687 before, 687 after in both homes.** The move narrows nothing and grows nothing.

**Recommendation: (i).**
- The profile is what a kernel says of itself (`Kernel::profile` returns it), so it belongs with the kernel's contract, and the board reads it.
- With it, cad-document depends on no workspace crate. The compiler then holds two things off the board: the document itself (no board type can become a field) and cad-freecad's whole library.

**What (i) costs:**
- one new edge, cad-board → cad-document;
- two cad-board methods rewritten as free functions (`per_periodic_wall`, `native_extension`), with call syntax changed at 6 sites;
- cad-board's and cad-vocab's baselines change by path text;
- one type at two paths (`cad_board::api::ledger::KernelProfile`, re-exported, and `cad_document::api::kernel::KernelProfile`);
- an impact-map gap: an edit to `profile.rs` runs only cad-document's direct dependents at check-step. cad-vocab and cad-mcp read the profile through cad-board's re-export, so their tests wait for check-item (open question 4).

**What (ii) costs:**
- the whole board compiles under the document and both emitters, and every board edit rebuilds them;
- nothing stops a board type from becoming a document field;
- cad-freecad either keeps its board edge, which is the half of the gain the audit said is lost (ii-a), or reaches `KernelProfile` through a board name re-exported from the document's API (ii-b).

What (ii) saves: cad-board and cad-vocab are untouched, and 6 fewer files change.

## 4. What the compiler then enforces (Law 3), and what it would not catch

**Enforced that is not today (home (i)):**
1. **cad-freecad's library cannot read the board, the lexicon or the lowering.** No `cad_board::`, `cad_vocab::` or `cad_lower::` path compiles in its `src`.
   - Law 3 says every number the script carries is "a source token or a recorded kernel fact carried through the board as a reference and turned into a value at lowering". The emitter can now only print what is in the document it is handed. It cannot look up a fact, resolve a reference, or call `lower` for itself.
   - Today it can: cad-board and cad-lower are normal dependencies of the crate. It uses only `KernelProfile` and the document, but nothing stops it from using more.
2. **The document cannot hold a board identity.** cad-document cannot name `NodeId`, `Hash`, `Resolution` or any board type, so a document field is a value and never a reference.
   - This backs, by the compiler, rule 14's listing of "cad-lower's document model" as plain records. It also backs Law 3's "turned into a value at lowering", because only cad-lower sees both sides.
   - Not held under (ii).
3. **cad-fusion cannot call the lowering.**

**Still not caught:**
- **cad-fusion's emitter still has the board** in its crate, for the oracle and for `Hash` in `emit/assembly.rs`. Holding it off the board needs the oracle and the emitter in different crates, or the script key made with `blake3` directly. That is not proposed here.
- **Logic in the script, and arithmetic in an emitter.** An emitter can still compute from document values (halve a diameter, compose a placement) or write branching Python. Law 3's "no logic" is a property of the script's text, held by the golden `plate.py`, the emitter tests and the properties test, not by the dependency graph.
- **The report's keys.** `Report` is a `BTreeMap<String, String>`. The key contract in `kernel.rs`'s doc is unchecked by type.
- **The document's FreeCAD shape** (Law 13 at the document level). `Pos`'s numbering (start 1, end 2, centre 3), `DimKind`'s and `ItemKind`'s names, `Looking`, and `SolidFormat::Fcstd` mirror FreeCAD's conventions. They are not FreeCAD names in rule 8's sense, and the Fusion emitter maps each one. The compiler cannot judge them.
- **cad-engine** runs the loop and depends on all of it, as it must.
- **Tests:** the dev-dependencies give cad-freecad's and cad-fusion's tests the board and the lowering back. This is intended.

## 5. The public surface of cad-document

- **52 names in `api`** (home (i)): `part` 15, `drawing` 21, `assembly` 9, `kernel` 7. Grouped by layer, as rule 14 requires past 40.
- Clusters: `model` contributes 36 names, the review line cad-lower carries today, which moves with it. Splitting `model.rs` into a part file and a drawing file would still leave both past 12, so it is not proposed.
- **15 hand-written public functions:** `Placement::xy`, `Feature::name`, `counts`, `Counts::genus`, `Kernel`'s 9 methods, and `KernelProfile::name` and `::verified`.
- **142 public fields.**
- Under (ii): 52 names under (ii-b), 51 under (ii-a); 13 functions.

**Readers**, found by the compiler: every item marked `#[deprecated]` in one pass and the warnings read by crate. Only library code (`src`) is counted; tests and examples are listed apart.

| Readers in other crates' `src` | Names |
|---|---|
| **1** (1 name) | `PageOptions` (cad-lower). The emitters read its fields through `Drawing::options` without naming the type, which this probe does not count |
| **2** (16) | `DimKind`, `DimText`, `ExportKind`, `GroupItem`, `ItemKind`, `Looking`, `Measured`, `OwnDrawing`, `PageExport`, `PageSize`, `SectionCut` (cad-lower, cad-freecad: Fusion draws no sheets); `BODY`, `CONTAINER` (cad-lower, cad-engine); `Counts`, `counts`, `NOT_EMITTED` (cad-engine, cad-fusion) |
| **3** (14) | `Along`, `BodyStart`, `Cons`, `DatumShape`, `Geom`, `Mm`, `Pos`, `Row`, `SolidExport`, `SolidFormat`, `Placeholder`, `PlaceholderShape` (cad-lower, cad-freecad, cad-fusion); `MarkShape` (cad-lower, cad-freecad, cad-engine); `RunError` (cad-engine, cad-freecad, cad-fusion) |
| **4** (20) | `Body`, `Datum`, `Feature`, `Placement`, `Sketch`, `Dim`, `Drawing`, `Page`, `PageBalloon`, `PageMark`, `PageTable`, `PartView`, `ProjGroup`, `Assembly`, `Link`, `LinkTarget`, `NestedPair`, `PartDocument`, `Report` (cad-lower, cad-freecad, cad-fusion, cad-engine); `Kernel` (cad-engine, cad-freecad, cad-fusion, and cad-mcp through cad-engine's re-export) |
| **6** (1) | `KernelProfile` (cad-board, cad-vocab, cad-engine, cad-freecad, cad-fusion, cad-mcp) |

So 1 name has one reader and 51 have several. No name has no reader. The crate is what the audit said it is: a cluster several crates use together.

## 6. What changes outside the code

- **AGENTS rule 14** (the owner's file). In the plain-record list, "cad-lower's document model" becomes "cad-document's document model" (the kernel's document). `Mm` and `Counts` now live in cad-document; `Frame` stays in cad-lower. No name is added to the list: the same records sit in a new crate.
- **AGENTS rule 16.** cad-document meets the "second consumer" test, with five dependents under (i). I propose one sentence: "the kernel's document is its own crate, `cad-document`, depending on no workspace crate: it is what every emitter reads, and the compiler holds the emitters off the board and the lowering". The board-core sentence is unaffected, since board-core still has one dependent.
- **AGENTS rule 8 and the rule-8 scan:** no change. The scan reads every crate but cad-freecad, so cad-document is scanned with no edit. It was green in the scratch.
- **The V&S, Law 13:** "FreeCAD appears only in `cad-lower` (the typed document model) and `cad-freecad`" must name cad-document for the typed document model (open question 3). Law 3 needs no change. I did not read other V&S text that names cad-lower as the model's home, by the prompt's limit; that sweep is the ruler's.
- **`public-api/budgets.txt`.** Under (i): `cad-document 15`, `cad-lower 11`, `cad-board 319`, each with the reason "cad-core-075: the kernel's document as a crate". Under (ii): 13, 11 and 321 (cad-board's line unchanged). The total stays 687 either way.
- **Ratchet baselines.** A new `public-api/cad-document.txt`. Regenerated: cad-lower, cad-freecad, cad-fusion and cad-engine (path text; the last three keep their line counts), and under (i) also cad-board and cad-vocab.
- **The step gate's impact map** (`crates/cad-engine/tests/impact.toml`). Regenerated, since `--check` reports it stale otherwise. I measured with `--reach` in the scratch:
  - a new entry: `[crates."cad-document"]`, `pure = true`, dependents cad-board, cad-engine, cad-freecad, cad-fusion and cad-lower;
  - cad-board's dependents lose cad-freecad, which becomes `dev_tests = ["cad-freecad/from_source", "cad-freecad/rehearsal"]`. **A board edit at check-step then runs those two kernel tests by name instead of cad-freecad whole.**
  - `impact.py --self-test` is green as is. I propose one red case: "cad-document: it and its direct dependents".
- **The run store's salt** (`scripts/gate-lib.sh`, `run_cache_salt_files`). This is not named in the prompt, but the build needs it.
  - Today it hashes cad-lower's `src` except `kernel.rs`, `counts.rs` and `topology.rs`: so `assembly.rs`, `lib.rs`, `lower.rs` and **`model.rs`**.
  - After the move `model.rs` falls out, so the list must add `crates/cad-document/src/{model,assembly}.rs`.
  - check-step's `--self-test` line `! grep -qE '…cad-lower/src/(topology|counts)\.rs|cad-board/'` gains `cad-document/src/(kernel|counts|profile)\.rs`.
  - The salt changes whatever is done. Measured: `9dc8fc05…` at main, `3a44b957…` after the move without the addition. **So the store is cold once** (answer 7).
- **Appendix generators:** none reads cad-lower's or cad-board's paths. All five were current in the scratch under (i): substrate-map (A), fusion-appendix (A2), euler-catalogue (B; it prints `KernelProfile::name`, unchanged), lexicon-appendix (F), coverage-appendix (G). No change.
- **Manifests:**
  - cad-lower's description ("The typed document model and the lowering…") becomes the lowering and the report readers.
  - cad-fusion's comment "the lowered document model the emitter reads" names cad-document.
  - The workspace `Cargo.toml` gains `cad-document = { path = "crates/cad-document" }`.

## 7. The build as slices

Each slice is a commit `&&`-gated on `scripts/check-step.sh`. **check-item runs once, at the end.**

What shows the corpus and the scripts unchanged:
- **P1, the public-api diff.** Only path text, and the moves named in answer 2.
- **P2, the golden emitters.** `cad-freecad/tests/emit.rs` against `tests/golden/plate.py`, and cad-fusion's `tests/emit.rs`. Pure, byte for byte.
- **P3, the emitter diff.** `git diff -U0` over `crates/cad-freecad/src` and `crates/cad-fusion/src`: every changed line is a `use` line or a path prefix. The slice prints the grep, and it must find no other line.
- **P4, documents byte-identical.** The store key is `"body {body:?}"` (`cache.rs:700`). A derived `Debug` prints type names, not module paths, so moving a type leaves every key as it was. Run the conformance runner once with `CAD_RUN_CACHE_SALT` pinned to the parent commit's salt, against the warm store. Every kernel call answered from the store means every lowered document, every round, is identical; a miss names the design.
  - I did not confirm that the runner reports its kept count. If it does not, P4 is dropped and P5 stands alone.
- **P5, check-item from source.** The salt has changed, so the store is cold. Conformance (single run, 0 differ) rebuilds every corpus design on FreeCAD from source, and its facts must read byte for byte as recorded. Its total will be far above the warm 146 s, and the receipt states the number.

| Slice | What | Gate and proof | Stops it | Smaller model? |
|---|---|---|---|---|
| **1** | Create cad-document. `git mv` model.rs, kernel.rs and counts.rs; split assembly.rs; `KernelProfile` per the home ruled (under (i), the two free functions in cad-board). **cad-lower re-exports every moved name at its old path**, so no consumer changes. Manifests, the salt list, check-step's self-test line, the impact map regenerated, the new baseline and budget lines | check-step, plus `check-step.sh --self-test` and `impact.py --self-test` (both scripts touched); P1; P2; the five appendix `--check`s | anything that will not compile behind the re-exports; a test count changing; a self-test red; an appendix not current; a cycle | No: the split, the profile's methods and the salt list need judgement |
| **2** | Every consumer's imports rewritten to `cad_document::…` by the table in answer 2 (cad-freecad, cad-fusion, cad-engine, cad-lower's tests). Dependencies: cad-freecad's cad-lower and cad-board to dev-dependencies, cad-fusion's cad-lower to a dev-dependency | check-step; P1, P2, P3 | any line in an emitter's `src` that is not an import or a path | Yes: a path table and a manifest edit |
| **3** | cad-lower drops the re-exports. Its `api` becomes `lower` and `report`. Baselines and budgets set to the final counts | check-step; the ratchet; P1 | a consumer still on an old path (compile error: fix it as slice 2 would); a budget other than the measured 15 / 11 / 319 (or 13 / 11 / 321) | Yes |
| **4** | Descriptions and comments. Optional: reword two doc comments that move, `kernel.rs`'s "`RESULT done=True`" (a Python literal) and `KernelProfile`'s "OCCT, FreeCAD's kernel". They are comments, so rule 8 exempts them | check-step; then P4; then **check-item once** (P5); receipt; push under rule 19 | conformance differing by a byte; a P4 miss | Yes |

Every slice that touches a salted file (1, 2 and 3: cad-lower's `src`, cad-freecad's emit/run/worker) changes the salt. Each of those check-steps therefore runs its kernel smoke set cold: minutes, as the smoke set is small. Squashing slices 1 to 3 saves two cold smoke sets but loses the bisectable steps; I recommend keeping them.

## Deviations (with reasons)

1. **I read beyond the READ list, to settle what moves and how the build proves itself:**
   - topology.rs's module doc and `use` lines, and lower.rs's `use` lines: whether the report readers can move (they cannot);
   - cad-freecad's `tests/rule8.rs`: what the scan counts as a FreeCAD name, for the stop condition;
   - a grep of the dispatches for `fcstd` (the T5 ruling), and cad-board's `ExportFormat` in `sheet.rs`;
   - `scripts/gate-lib.sh`, `check-step.sh`, `check-item.sh` (its stage lines), `impact.py`, `public-api-lib.sh` and `check-public-api-ratchet.sh`: answer 6;
   - the head of cad-engine's `cache.rs`: the store key, for answer 7;
   - receipt cad-core-074: for this receipt's form.
2. **The stop on a FreeCAD name: judged not met, for one name.** `SolidFormat::Fcstd` (model.rs) is spelled after FreeCAD's own document format.
   - It is not new exposure. The board holds `ExportFormat::Fcstd`, the lexicon holds the word `fcstd`, and both were kept by the T5 ruling ("a word that names a kernel is honest about it", with `native` added beside it).
   - The model's variant is the lowering of those two words (`lower.rs:942`), and the Fusion emitter maps it to `.f3d`.
   - Rule 8's scan finds no hit: no "freecad" or "python" in code.
   - Under (i), the one FreeCAD string near the profile (`"FCStd"` in `native_extension`) stays in cad-board on purpose.
   - If the ruler reads the stop literally, the build item halts until open question 2 is ruled. Nothing here was built, so nothing needs undoing.
3. **The readers probe.** My first method hid one name at a time from `api`. It under-counted, because a crate that fails to compile hides its dependents' uses. I discarded it, and used one pass with every item `#[deprecated]` (warnings do not stop the build), which found 0 errors and every reader.
4. **The scratch tests ran in the debug profile**, not the gate's `test-release`. They are a measurement, not a gate.
5. **Not run:** check-step and check-item (the prompt's gate is `git status`), any kernel test, and the appendix and impact checks under (ii).

## Open questions

1. **`KernelProfile`'s home** (the owner's call, ruling 3 on cad-core-072). I recommend (i). (ii) costs the board under the document and both emitters, and an unguarded document.
2. **`SolidFormat::Fcstd` in the new crate.** Does it move as it is, carried by the T5 ruling on `fcstd`? If a neutral name is wanted (`Native`, with both source words lowering to it), that is a later row, not this move. It changes no script, but it changes every store key, because it changes `Debug`.
3. **Law 13's sentence.** It places "the typed document model" in cad-lower. Is restating it to cad-document the carrier of this ruling (rule 12), or a change to the law that the owner rules?
4. **The impact gap under (i).** An edit to `profile.rs` runs cad-vocab's and cad-mcp's tests only at check-item, because they reach the profile through cad-board's re-export. Accept it (my recommendation: it is one small file, and check-item runs everything), or teach `impact.py` to follow re-exports?

## R/T

4 open questions raised · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

- Removed `/tmp/cad-075-scratch`: the clone, with its two target directories, 6.6 GB. Also removed `/tmp/cad-075-tools` (the probe and rewrite scripts, 900 KB) and `/tmp/cad-075-readers.json`.
- Nothing was built in this repository, and no database or worktree was made. `df -h ~` shows 444 GB free, so `target/` is kept.
