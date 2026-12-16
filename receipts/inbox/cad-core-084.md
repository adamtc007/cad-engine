## ID
cad-core-084: the brief's seam in cad-vocab, and `Ty` out of the surface. Built as ruled (dispatch T9, "Rulings on cad-core-082" and the owner's "seam now"). check-item passed on this item's own run (154 s). Pushed to origin/main after the receipt commit.

## Done
Four slices, one commit each. check-step was green on each, run on that slice's paths.

1. **ca7bbae. The move and the grouped door (items 1–3).**
   - `pack/brief.rs` and `pack/brief/*` were moved by `git mv` to `crate::brief` (`src/brief.rs`, `src/brief/*`). `pack/brief.dsl` stays a pack file, and the lexicon still names the words.
   - `brief/print.rs` was cut from `brief.rs`, holding `Asking`, `printed`, `printed_beside`, `printed_beside_later`, `listed`, `Delta`/`delta` and the private `Drawn` alias. The code moved verbatim; only a module doc and imports were added.
   - `api::brief` is the brief's only door, in six groups (listed below).
   - The check's door is listed once, in a comment at the head of `brief.rs`, and the compiler holds it. Every other `pub(crate)` in the brief was narrowed: in `brief.rs` to private, in `brief/*` to `pub(super)`. The only crate-visible items left in the brief are the five group modules and the seven door entries.
   - Readers' imports were rewritten mechanically to the grouped paths: cad-engine, cad-mcp, the cad-vocab tests and the example.
2. **18809e6. Item 4.**
   - `check_chosen`, `check_resolved` and `check_with` are `cfg(any(test, feature = "test-fixtures"))`, reached at `api::fixtures`. This is the cad-board shape; the clusters script does not count it.
   - `check` now calls `check_on` with the same defaults the chain passed: Occt, no facts, no oracle, no choice.
   - cad-lower gains a dev-dependency on cad-vocab with `test-fixtures`.
3. **8501294. Item 5.**
   - `ProblemKind::TypeMismatch { expected, found }` and `NamedWhy::Wrong { expected, found }` now carry `&'static str`, the type's printed name.
   - `NamedWhy::NotOneOf` carries `ty` (the printed name) and `names` (the words the type is written as), so its text needs no `Ty`.
   - They are built through `pub(crate)` constructors that take a `Ty`: `ProblemKind::type_mismatch`, `NamedWhy::wrong`, `NamedWhy::not_one_of`.
   - `Ty` is `pub(crate)` and out of `api::read`.
4. **650325a. Item 6.** The renames are below. Item 7's lines moved in slice 2 (see Deviations).

### `api::brief` as it now reads
| Group | Names |
|---|---|
| `api::brief::brief` | `Bound`, `Concept`, `Connection`, `Holding`, `Stage`, `Statement` (6) |
| `api::brief::print` | `Asking`, `VsDelta`, `delta`, `listed`, `printed`, `printed_beside`, `printed_beside_later` (7) |
| `api::brief::boxes` | `Arrangement`, `Closure`, `FromBoxes`, `Required` (4) |
| `api::brief::realise` | `Judged`, `Realisation`, `drawn_under`, `judged` (4) |
| `api::brief::domain` | `designs_of`, `domain_delta`, `later_version`, `nouns`, `started` (5) |
| `api::brief::sheet` | `sheets` (1) |

No group passes 12. The `pack` module contributes 0 names (it was 27).

### The check's door into the brief (head of `crates/cad-vocab/src/brief.rs`)
- `as_brief` (fn), which reads a brief's file into its statements.
- `Brought`, what `as_brief` brings into the design.
- `copies_read` (fn) and `Written`, the `realise` lines read and held for the build. They are re-exported from `brief/realise.rs`.
- The Machine's words: `Machine::brief` and `Machine::resolve_brief` (in `brief.rs`), and `Machine::realise` (in `brief/realise.rs`).

The report's three brief fields hold `Statement`, `Concept` and `Realisation`, which are api::brief's own public nouns.

### Item 6: the renames, and why each reads better aloud
- **`Delta` → `VsDelta`.** It is the delta between two versions of the V&S. cad-board's ledger `Delta` is the Euler delta. "The V&S delta" says which one is meant, and it sits naturally beside `domain_delta`.
- **`Standing` → `Stage`.** It is where the design stands, `Conceptual` or `Outline`. board-core's `Standing` is a resolution's standing, `Resolved` to `Pending`. "The design's stage is outline" reads as a drawing office says it, and "standing" stays with Law 10.
- **`Realised` → `Realisation`.** It is a `realise` line checked against the brief and the design. board-core's `Realised<S>` is what an oracle reports. "The design's realisations" is a noun for the lines themselves, and the past participle stays with the oracle.
- None read worse, so none was left. The methods keep their names (`Concept::standing`, `Report::realised`, `delta`): the item names types. `brief/boxes.rs` has a private `struct Standing` (an instance's placement). It is no public type, so it was left alone, but it is a third `Standing` a grep will find.

### Budget and ceiling lines
| Line | Before | After |
|---|---|---|
| budgets: `cad-vocab` | `122 # cad-core-081 slice 2: …` | `119 # cad-core-084 slice 2: check_chosen, check_resolved and check_with behind test-fixtures (api::fixtures), tests only read them` |
| ceilings: `cad-vocab pack` | `27 # the brief's words and readers; …` | removed (0 names) |
| ceilings: `cad-vocab check` | `18 # the check's seven entries and given types; …` | `15 # cad-core-084: the three test-only entries behind test-fixtures; the given types move in cad-core-088` |

The counts match the audit's expectations: 119 and 15.

## Files
- `crates/cad-vocab/src/{lib.rs, pack.rs, check.rs, problem.rs, types.rs, brief.rs, brief/{boxes,domain,print,realise,sheet,sides}.rs, pack/interface.rs}`
- `crates/cad-vocab/examples/check_brief.rs`
- `crates/cad-vocab/tests/{brief_domain, brief_interfaces, brief_sheets, brief_words, conceptual_brief, realise, vs_delta, bom, choices, plate}.rs`
- `crates/cad-lower/{Cargo.toml, tests/lower.rs}`
- `crates/cad-engine/{src/build.rs, src/outcome.rs, examples/brief_list.rs, tests/proa_platform.rs}`
- `crates/cad-mcp/{src/answer.rs, src/server.rs, tests/stdio.rs}`
- `public-api/{cad-vocab.txt, cad-engine.txt, budgets.txt, ceilings.txt}`
- this receipt

The only other crate whose baseline moved is cad-engine, by one line: `brief_list`'s signature now prints the type's new internal path, `cad_vocab::brief::print::Asking`.

## Tests
- **check-step, each slice:** green. Times: 145 s, 131 s, 129 s, 135 s. Paths were passed one by one under bash (rule 20 (h)), and each run's plan named the crates it ran.
- **check-item:** green, **154 s total** (check-all 111 s, conformance 26 s, coverage-appendix 8 s, lexicon-appendix 4 s, the rest under 2 s each).
  - Tests: 1,300 passed, 0 failed, 63 ignored.
  - Conformance: 0 facts differ (toolroom 49 designs, proa 18, t6 each 1).
- **Test count:** 1,300 `#[test]` at 8e75954 and 1,300 at HEAD (counted with `git grep` over `crates/`), and 1,300 run and passed. Unchanged.
- **Briefs, byte for byte.** The four briefs are the two frozen (`examples/proa/proa-brief.cad`, `crates/cad-vocab/tests/toolroom-lathe-brief.cad`) and the two under `briefs/`.
  - What was captured before the first edit: each one's report, its `--rests-on nothing`, `--chosen`, `--rests-on 2` and `--rests-on 4` lists, and its `--sheets` SVGs (31).
  - They were compared after every slice and were identical each time; only the output directory's name differed.
- **Problem texts:**
  - Every problem (line, column, code, text) was captured on all 127 `.cad` files under `examples/`, `crates/` and `briefs/`: 3,425 lines. They were identical after every slice.
  - The corpus exercises `NotOneOf` 0 times and `Wrong` once. So for slice 3, 242 mutated copies of the corpus were also compared, made in `/tmp` (every `:key word` value made `zzz…`, and `mm` made `deg`). They gave 13,645 problem lines, among them 725 `NotOneOf`, 465 `Wrong` and 1,665 `TypeMismatch`, identical before and after.
  - The tool was a scratch example, kept out of the tree for every gate and every commit.

## Deviations (with reasons)
1. **`briefs/proa.cad` changed under me.** It showed as modified at the first `git status` after the move (mtime 11:40). Its hash matched my capture, so the baseline was its current state. After slice 4 it changed again (hash `6d456a…` → `29cc23…`).
   - As the prompt asks, I compared against its new state: a snapshot was read by the code before this item (8e75954, in a temporary worktree) and by HEAD. The report, the four lists and the 5 sheets were identical.
   - **My helper wrote the snapshot back over `briefs/proa.cad` in the main tree with the same bytes** (`cmp` confirms), so its mtime changed though its content did not. That should not have happened. The file was never staged or committed.
2. **`api::brief::brief` needed `#[allow(clippy::module_inception)]`.** Clippy refuses a module named for the module that contains it. The name is the ruled one, so I kept it, with a scoped allow and a comment pointing here; renaming a ruled group is not a session's call. See open question 1.
3. **Item 7's lines moved in slice 2, not slice 4.** The prompt also says "moved in the same commits" as the change. The ratchet fails a ceiling above its count, and the budget fell in slice 2, so the `check` ceiling and the budget moved with the change that moved them. The `pack` line went in slice 1 for the same reason. Slice 4 holds item 6 and its baseline only.
4. **A name the audit missed had an outside reader:** `Ty`, through the test fixture `Report::stack() -> &[Ty]`, read by `crates/cad-vocab/tests/plate.rs`. Keeping `Ty` reachable for it would have needed a `pub` type that is unreachable without the feature, which `unreachable_pub` denies. So the fixture follows item 5's own rule: `stack()` gives `Vec<&'static str>`, the printed names, and the one assertion reads `vec!["solid", "solid"]`. This changes a test fixture's signature, not a public one (the baseline is built without the feature).
5. **The test-only entries are at `api::fixtures`, not `api::check`.** A `cfg`'d `pub use` inside `api::check` still counts toward the `check` cluster (it counts 18). The `fixtures` module is the shape the clusters script exempts, as cad-board's is. Three cad-vocab test files and cad-lower's `lower.rs` import from there.
6. **The narrowing went past the listed door.** `pub(crate)` items in the brief that the check does not read (`Draft`, `Face`, `Landing`, `Turn`, `Row`, `Spacing`, `Compared`, the `Connection` methods and others) became private to the brief. That is what makes "the door is a listed few" a fact the compiler holds rather than a comment. The check needed none of them, and nothing outside changed.

## Open questions
1. **`api::brief::brief`.** Clippy's `module_inception` objects to it, and it reads twice aloud (`api::brief::brief::Concept`). I would propose `api::brief::nouns`, but that collides in reading with `api::brief::domain::nouns` (a domain's nouns, a function). `api::brief::concept` (the brief's concept and what it is made of) reads well and frees the allow. The ruler's call.
2. **Method names after the renames.** `Concept::standing()` returns a `Stage`, and `Report::realised()` returns `&[Realisation]`. Renaming them (`stage()`, `realisations()`) would be two public function renames across cad-engine, cad-mcp and the tests. Taken up with cad-core-085, or left?

## Notes for a later session
- The brief is `crates/cad-vocab/src/brief.rs` and `brief/`. Its door to the check is the comment and `pub(crate) use` at the head of `brief.rs`; nothing else in the brief is `pub(crate)`. A new item the check must read is added to that list, deliberately.
- `public-api-clusters.py` prints the group shape keyed by the last `pub mod` name. So for cad-vocab it shows `brief=6` (the inner `brief` group overwrites the outer `brief`, which holds 27). The counts per source module, and so the ceilings, are right. The display is cosmetic and was not changed here.
- Report texts in `brief/print.rs` are the printed brief; cad-core-085's text changes land there and in `brief/domain.rs`.
- Cleaning: removed the temporary worktree `/tmp/cad084/wt` and its scratch target (177 MB). The capture files are under `/tmp/cad084`, outside the repo. `target/` was kept (441 GB free). This item made no databases and no fuzz output.
