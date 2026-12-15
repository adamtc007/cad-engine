# cad-core-072 — the public surface, audited (entry)

## ID

cad-core-072, branch `main`, HEAD `3b8cc54`. **Not pushed**, and not committed: this is an entry item, nothing is built, and the prompt's gate is that `git status` shows this receipt alone. It does, apart from the untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak`, which were there at the start. The `.bak` is dated 2026-12-03 and is no live session's work. None of the three is mine and none was touched.

Parent: `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Owner (2026-12-15): a public-surface audit". It runs after cad-core-070 and before cad-core-071, and answers the owner's intent of that day. The standing rule is AGENTS rule 14 (2026-10-21). Stop conditions: neither met. The count was made without building anything in the repository (see Tests), and no other session's uncommitted work is in the tree.

## Done

- Measured with the compiler which crates call each of the 798 hand-written public functions the ratchet counts (the real number is 759; see the first finding), plus each public type and field.
- Answered 1 to 7 below.
- Found two faults in the ratchet's own counter. They inflate three budgets by 39 functions in all.

## Files

- `receipts/inbox/cad-core-072.md` (this file, untracked). No other file changed.

## Tests

No test or gate ran: this is an entry item. **How the count was made.** Nothing was built in the repository:

1. `git archive HEAD` went into a scratch copy in `/tmp`.
2. A Python script there put `#[deprecated(note = "AUD<n>")]` above every `pub fn`, every trait method declaration, every `pub struct|enum|trait|type|const|static` and every `pub` field under `crates/*/src`. Each `<n>` was recorded with its crate, file, line and owning type.
3. `cargo check --workspace --all-targets --all-features --keep-going --message-format=json` ran on that copy with its own target dir: 0 errors, a few seconds.
4. Every `deprecated` warning carries the item's `AUD<n>` and the use site's file. A macro-expanded use was traced back to the file that invokes the macro. The use site's crate and area (`src`, `tests`, `examples`) give the callers.
5. The items were joined to `public-api/<crate>.txt` by (crate, owner type, name), with no ambiguous matches. So the rows below are exactly the baseline's surface.

Warnings don't stop a build, so every crate was checked. A privatise-and-compile run would have stopped at the first crate that broke.

## 1. The table

"Outside" means any other crate, its tests and examples included. The crate's own `tests/`, `examples/` and its binary are not outside. The last column counts outside callers in `src/` only (another crate's library code).

| crate | ratchet count / budget line | true count | (a) no outside caller | (b) one other crate | (c) two or more | src-only a/b/c |
|---|---|---|---|---|---|---|
| board-core | 167 / 167 | **136** | 46 | 51 | 39 | 53 / 56 / 27 |
| cad-board | 362 / 362 | **356** | 41 | 166 | 149 | 58 / 186 / 112 |
| cad-engine | 66 / 66 | 66 | 13 | 47 | 6 | 14 / 52 / 0 |
| cad-freecad | 13 / **20** | 13 | 8 | 3 | 2 | 9 / 2 / 2 |
| cad-fusion | 19 / 19 | 19 | 14 | 5 | 0 | 19 / 0 / 0 |
| cad-inspect | 3 / 3 | 3 | 0 | 0 | 3 | 0 / 1 / 2 |
| cad-lower | 24 / 24 | 24 | 0 | 17 | 7 | 0 / 20 / 4 |
| cad-mcp | 16 / 16 | 16 | 16 | 0 | 0 | 16 / 0 / 0 |
| cad-vocab | 128 / 128 | **126** | 28 | 57 | 41 | 36 / 59 / 31 |
| **total** | 798 / 805 | **759** | 166 | 346 | 247 | |

**Finding: the ratchet miscounts.** `hand_written_fns` in `scripts/public-api-lib.sh` has two faults, and the bold figures above are the corrected counts:

- **A generic owner is cut at `<`.** `pub fn board_core::api::Key<K>::clone` becomes the path `board_core::api::Key`, whose owner `board_core::api` never equals the impl's target `board_core::api::Key<K>`. So a derived trait method on a generic type is counted as hand-written. That is 31 in board-core (`Key`, `Edge`, `Row`, `Rebind`, `Resolution`, `Binding`, `Candidates`, `Verdict`) and 2 in cad-vocab (`Oracle<'a>::clone` and `::fmt`).
- **An associated const of a trait impl ends the impl.** The `/^pub (…|const|…) /` rule resets `in_trait`, so the trait's methods after the const are counted. That is 6 in cad-board: `Board::legal_moves` and `Board::verdict`, twice each (after `WORDS`), and `EdgeKind::carries_dependence` and `nests` (after `ALL`).

cad-freecad's line (20) is 7 above its count (13), left over from cad-core-034-R5.

**What the count cannot see:**

- Code not compiled by `cargo check --all-targets --all-features` on this Mac: no doctests exist, and no platform `cfg`.
- The shell and Python scripts, which call no Rust.
- Macro-made items, which carry no attribute: rmcp's 12 `CadServer::*_tool_attr` in cad-mcp, taken from the baseline.
- Uses through re-exports (`cad_board::api::core::*`, `cad_engine::api::build::{Kernel, Headless, Persistent}`) count against the original item. That is right for ownership, but it hides that the reader came through a re-export.
- Implementing a trait is not a use. A trait method called only from the defining crate's own generic code counts as own-crate.
- For types and fields, "named outside" is weaker than "used outside": a value reached through a method never names its type.

## 2. (a): what can go to `pub(crate)` today

Left out, as public for a reason other than a caller:

- **board-core:** 38 trait methods of `Handle`, `Holds`, `Stored`, `Order`, `Oracle`, `Outlines`, `Fact`, `Kind`, `Record`, `Resolved` and `EdgeKind`. These are contracts cad-board implements.
- **cad-mcp:** all 16. The 12 `*_tool_attr` are the MCP tool surface, made by the macro. `inspect_cli`, `stdio_transport`, `CadServer::new` and `with_cwd` are called by its binary or its tests.
- **Names used only by the crate's own integration tests:** cad-vocab 27, cad-engine 8, cad-fusion 4, cad-freecad 2. They are slice 3, under a ruling.
- **Names used only by the crate's own examples** (gate and appendix scripts): cad-board 5 (`Turned::new`, `postcondition_on`, `FeatureKind::reactions`, `Number::name` and `Reaction::depends_on`, for `euler_catalogue`), cad-engine 5 and cad-fusion 9.

What can go today, with nothing outside reaching it:

- **board-core:**
  - `hash`: `Hash::as_bytes`.
  - `outline`: `Phase::name`, `Entry::graft` and `Entry::standing_as`.
  - `table`: `Table::new`, `Table::rests_on` and `Table::set_resolution`.
  - **Delete**, since nothing calls it: `Entry::name`.
  - Budget **136 → 128** (167 → 159 on the present counter). Also used nowhere: the trait method `Order::before`. It is not counted, because removing it touches cad-board's impl.
- **cad-board:**
  - `assembly`: `Envelope::volume`.
  - `balloon`: `Balloon::reported`.
  - `bom`: `Bom::name`.
  - `delta`: `KernelProfile::native_extension` and `Step::delta_on`.
  - `dof`: `constraint_table` and `sketch_geometry_table` (out of `api::ledger`).
  - `drawing`: `GroupSlot::frame`, `Projection::direction`, `x_direction` and `y_direction`, `View::new` and `View::of_assembly`.
  - `drawing::dimension`: `DimensionSide::name`.
  - `drawing::sheet`: `SheetSize::name`.
  - `element`: `SketchElement::name` and `SketchElement::profile`.
  - `interface`: `Layout::cone`.
  - `kinds`: `EdgeKind::crosses_tiers`, `EdgeKind::layer`, `Layer::number`, `Layer::tier` and `TopologyKind::is_element`.
  - `ledger`: `AssemblyDof::new`, `ground`, `mate`, `check` and `parts`.
  - `mark`: `MarkKind::word`.
  - `mate`: `FitReport::clearance` and `FitReport::kind`.
  - `select`: `resolve` (out of `api::select`).
  - `word`: `Word::gloss`.
  - That is 33. **Delete**, since nothing calls them: `Board::body_tips`, `View::projection` and `ViewGroup::projects`.
  - Budget **356 → 320** (362 → 326).
- **cad-freecad:**
  - `run`: `render`, `render_assembly` and `run_assembly` (out of `api`).
  - `worker`: `Session::new`, `Session::run` and `Session::run_assembly`. With them `Session` itself leaves `api`: no other crate names it.
  - Budget **13 → 7**, and the line falls from 20.
- **cad-fusion:**
  - `emit`: `Unemittable::object`.
  - Budget **19 → 18**.
- **cad-vocab:**
  - `check`: `PartFile::new`. `PartFile` stays opaque under rule 14, and its constructor is the crate's own.
  - Budget **126 → 125** (128 → 127).
- **cad-engine, cad-inspect and cad-lower:** none. Every cad-lower name has an outside caller.

That is 52 in all: 48 to `pub(crate)` and 4 deleted.

## 3. (b): pairs, one crate's names for one other crate

| from → for | names | in its `src` | what it says |
|---|---|---|---|
| cad-board → cad-vocab | 108 | 98 | **Boundary right; narrow as it can be.** They are the board's write side: constructors and moves (`Board::add_feature`, `add_view_group`, `place_section`, `record_build`, `Interface::new`, `Mate::new`, `Dimension::new`, `*::parse`…). The checker is the board's only writer. The readers of the same types are the shared (c) names. Shrinking this needs cad-vocab and cad-board to be one crate, which rule 16 rejects: cad-lower and cad-engine read the board without the lexicon. |
| cad-engine → cad-mcp | 46 | 46 | **Right.** These are the outcome's readers (`outcome` 32) that the server serves. One server reads them. |
| cad-vocab → cad-engine | 40 | 35 | **Right.** These are the check's report accessors (`Report::*`, `PartFile::*`), the brief's judgement (`Judged::*`, `judged`, `drawn_under`) and the reader's tokens. The engine is the check's one driver. |
| board-core → cad-board | 37 (+38 trait contract) | 37 | **The two are one crate by rule 16's own test.** board-core has one dependent. Its names reach five other crates only through cad-board's `api::core` re-export, which is 17 names and a cluster review line already. The 2026-10-21 ruling says board-core becomes a crate when CA or UBO consumes it, yet it is a crate. Not re-ruled here: open question 1. |
| cad-board → cad-lower | 28 | 28 | **Right.** These are the drawing layer's readers (`in_view`, `drawing`) that the lowering reads. |
| cad-board → cad-engine | 26 | 23 | **Right.** These are assembly and outline readers. |
| cad-lower → cad-engine | 16 | 16 | **Right.** The kernel's report readers (`topology`, `frame`, `view_geometry`) and the lowering's entry points. The build loop is their one caller. |
| cad-vocab → cad-lower | 13 | 12 | **Right.** These are the program's sketch and profile readers. |
| board-core → cad-engine | 11 | 5 | **Right.** These are reached through `api::core`. |
| cad-fusion → cad-engine | 5 | 0 | **Right.** Only cad-engine's fusion-loop tests read these, and cad-fusion is a dev-dependency there. |
| others | 1 to 4 each | | (vocab→mcp 4, core→vocab 3, board→mcp 3, freecad→engine 3, and four singles) |

None of the pairs shows code in the wrong crate. The one pair that reads as "one crate" is board-core and cad-board, and a ruling already covers it.

## 4. (c): clusters several crates use together

1. **cad-lower's document model, used by cad-engine, cad-freecad and cad-fusion.** 28 types and 84 fields, plus `Kernel`, `Report`, `RunError`, `NOT_EMITTED` and `counts`. `model` is already a cluster review line (36 names). **It is a missing crate.**
   - *Its noun:* the kernel's document, meaning what a kernel is handed (the part, drawing and assembly documents) and what it hands back (the report and its counts).
   - *What it rests on:* `model.rs` uses nothing from cad-board or cad-vocab, `counts.rs` only `Report`, and `kernel.rs` only cad-board's `KernelProfile`.
   - *Measured:* cad-freecad's non-test code uses nothing of cad-board but `KernelProfile` (2 lines) and nothing of cad-lower but the model and the kernel contract. Its one use of `lower::lower` is in a `#[cfg(test)]` module in `substrate.rs`.
   - *Who would depend on it:* cad-lower, cad-freecad, cad-fusion and cad-engine.
   - *Cost:* move `model.rs` (620 lines), `kernel.rs` (146), `counts.rs` (111) and the type half of `assembly.rs` (about 150 of 256), and rewrite every `cad_lower::api::{part, drawing, assembly, kernel}` import. Edges added: 4. Edges removed: cad-freecad → cad-board and cad-freecad → cad-lower (each stays a dev-dependency), and cad-fusion → cad-lower.
   - *What it buys:* the emitter is held to Law 3 by the compiler. It can no longer reach the board.
   - *The catch is `KernelProfile`.* It is the board's ledger datum (the Euler delta per profile) and also the kernel's answer to `Kernel::profile`.
     - If it moves into the new crate, cad-board gains an edge to it. There is no cycle, because the new crate has no workspace dependency.
     - If it stays, the new crate depends on cad-board, cad-freecad keeps the board, and half the gain is lost.
     - The owner's call: open question 3.
   - Law 13 is unaffected: `model.rs`, `kernel.rs` and `counts.rs` name FreeCAD nowhere. Rule 14's wording "cad-lower's document model" moves with it.
2. **cad-board's assembly, mate and solve readers, used by cad-engine and cad-vocab** (33 names, plus 12 more where only one is in `src`). Also its drawing-layer readers, used by cad-engine, cad-lower and cad-vocab (24 + 12). **Not a missing crate.** A crate per board layer makes a cycle: the one typed table holds each layer's records (`Record::Mate`, `Record::View`…), and the layer's code needs `Board`. Rule 16 already ruled this a module boundary, and `api::assembly` and `api::drawing` are those modules.
3. **board-core's identity words, used by five to seven crates through the re-export** (`Cursor`, `Hash`, `Order`, `Resolution`, `Moves`, `Ops`). This is a crate already. The seam is cad-board's `api::core`. See question 1.
4. **cad-vocab's program items, used by cad-engine and cad-lower** (13), and its `Report` and `Lexicon`, used by four or five crates. These are the check's product and entry, in the crate that makes them. Not missing.

## 5. The case in hand: `Mating::of`

The table belongs where it is, in cad-board's `mate.rs`. It sits beside `InterfaceKind`, `Mating` and `Mate::new`, which refuses with it.

cad-vocab already depends on cad-board, and it is already the only outside reader of `InterfaceKind::parse` and `sized`, `Mate::new` and `MateRefusal::message`. Exposing the pairing adds one name to an existing edge (pair 1 of answer 3). It is not two crates both needing a thing neither owns. The smell would be a second copy of the table in cad-vocab.

Expose a reading, not the tuple: one method such as `InterfaceKind::mates_with(self, other) -> Option<Mating>`. It reads aloud ("a journal mates with a bore: journal-in-bore"). The `bool`, which side is the bore, stays private to `Mate::new`. That is cad-board +1, paid many times over by slice 2.

## 6. Public types and fields

From the baselines. "Named outside" counts a type that another crate writes by name; it is an upper bound on what could narrow (see answer 1).

| crate | struct | enum | trait | alias | const | fields | types named by no other crate | fields read by no other crate |
|---|---|---|---|---|---|---|---|---|
| board-core | 10 | 12 | 15 | 2 | 2 | 3 | 3 of 41 | 0 |
| cad-board | 87 | 73 | 0 | 2 | 29 | 91 | 50 of 191 (24 are `ALL` and other consts) | 3 |
| cad-engine | 30 | 5 | 0 | 0 | 0 | 176 | 20 of 35 | 32 |
| cad-freecad | 5 | 1 | 0 | 0 | 0 | 10 | 3 of 6 | 5 |
| cad-fusion | 7 | 3 | 0 | 0 | 1 | 0 | 9 of 11 | 0 |
| cad-inspect | 3 | 2 | 0 | 0 | 0 | 21 | 3 of 5 | 0 |
| cad-lower | 28 | 19 | 1 | 1 | 3 | 145 | 2 of 52 | 4 |
| cad-mcp | 1 | 0 | 0 | 0 | 0 | 0 | 1 of 1 | 0 |
| cad-vocab | 28 | 19 | 0 | 5 | 1 | 22 | 21 of 53 | 0 |

- **The same smell shows only weakly.** Every public field belongs to a struct on rule 14's plain-record list (checked name by name), so the field rule holds.
- **One reader per field set:**
  - cad-engine's fields go to cad-mcp alone (140 of 176): the served `*Facts`.
  - cad-lower's drawing fields go to cad-freecad alone (57): Fusion emits no sheet.
  - Both are as designed.
- **Types named nowhere else:** most are reached through a public signature (cad-engine's `*Facts` through `Outcome`, cad-fusion's errors through `Worker`). They cannot be `pub(crate)` without the signature changing (`private_interfaces`).
- **Possible later candidates:** cad-board's 22 `ALL` tables, each checked by name when its slice comes. They are not in this proposal.

**`Ty` (cad-vocab's `api::read::Ty`, 55 variants with `Ty::Crossing`) does not need to be public.**

- No crate outside cad-vocab names `Ty`, nor matches a variant that carries it.
- It is public only because `ProblemKind::TypeMismatch { expected, found }` and `NamedWhy::{NotOneOf { ty }, Wrong { expected, found }}` hold it, and cad-engine's tests read `ProblemKind` in about ten files.
- If those variants carry the type's printed name instead, `Ty` goes `pub(crate)` and out of `api::read`. That is one fewer `api` name and about 65 baseline lines.
- The function budget does not move: `Ty` has no hand-written functions.

## 7. Proposal, in order of worth

1. **Make the ratchet count right.**
   - *Change:* fix `hand_written_fns`. Strip generic arguments from both the path and the target before comparing, and let a trait impl's associated `const` not end the impl, as `pub type` already doesn't. Set the lines to the true counts.
   - *Crates:* none (it touches `scripts/public-api-lib.sh` and `public-api/budgets.txt`).
   - *Budget lines:* board-core 167 → 136, cad-board 362 → 356, cad-vocab 128 → 126, cad-freecad 20 → 13.
   - *Gate:* check-step, with the ratchet's `--self-test` since the script changes; then check-item.
   - *What would stop it:* the fixed counter giving figures other than these. Then this audit's parse is wrong, and the slice says where.
   - *Smaller model:* yes.
2. **Narrow the 52 of answer 2.**
   - *Change:* one commit per crate (board-core, cad-board, cad-freecad, cad-fusion, cad-vocab). Make the 48 `pub(crate)`, delete the 4, and take the free functions and `Session` out of `api`. Regenerate the baselines.
   - *Budget lines:* to 128, 320, 7, 18 and 125.
   - *Gate:* check-step on each commit, check-item once.
   - *What would stop it:* the compiler finding an outside caller this audit missed (record it and leave the name public), or `dead_code` firing on a name made `pub(crate)` (delete it, and list it).
   - *Smaller model:* yes; the list is exact.
3. **Names only the crate's own tests read go behind `test-fixtures`** (rule 14: fixtures never in `api`).
   - *Which:* cad-vocab 27 (`Concept::*` 8, `Connection::*` 3, `Arrangement::*` 9, `Realised::text`, `Profile::circle` and `rect`, `SketchItem::offset`, `Read::problems`, `check_chosen`, `check_with`). cad-engine 8 (`build_file`, `build_file_from_step`, `build_file_within`, `Candidate::mark`, `normalised_document`, `Outcome::mass`, `not_emitted`, `shapes`). cad-fusion 4 (`SheetNotEmitted::sheet`, `Fusion::new`, `Fusion::reply`, `Plan::new`). cad-freecad 2 (`run`, `body_to_python`).
   - *Budget lines:* cad-vocab 125 → 98, cad-engine 66 → 58, cad-fusion 18 → 14, cad-freecad 7 → 5.
   - *Needs:* a ruling first (question 2). cad-engine and cad-fusion gain a `test-fixtures` feature.
   - *Gate:* as slice 2, and the impact map must still see each test's crates.
   - *What would stop it:* a name an example or gate script needs. That name stays, as the 19 example-only names already do.
   - *Smaller model:* yes, after the ruling.
4. **`Ty` leaves the public table** (answer 6).
   - *Crate:* cad-vocab. The function budget doesn't move; `api` names go 67 → 66.
   - *Gate:* check-step, then check-item, with conformance at 0 differ.
   - *What would stop it:* any problem's text, or any fact, changing by one byte.
   - *Smaller model:* no. It reshapes three problem variants.
5. **`Mating::of`'s reading** (answer 5) is cad-core-071's own: one name, inside that item.
6. **New crate, as its own item, entry first: the kernel's document** (answer 4, cluster 1).
   - *Needs:* rulings on `KernelProfile`'s home (question 3) and on the rule 14 wording.
   - *Crates:* cad-lower, cad-freecad, cad-fusion, cad-engine, and cad-board if `KernelProfile` moves.
   - *Gate:* check-item, plus the conformance corpus byte for byte. Every emitted script must be unchanged.
   - *What would stop it:* a cycle, or a FreeCAD name turning up in the moved files (Law 13).
   - *Smaller model:* the import rewrites are mechanical; the split itself is not.

No other new crate is proposed. The layer clusters of cad-board would cycle with the table (answer 4, cluster 2).

## Deviations (with reasons)

1. **I read source beyond the named files, to settle who calls a name, as the prompt allows.** That was the heads of `cad-lower`'s `model.rs`, `kernel.rs`, `topology.rs` and `assembly.rs`, cad-freecad's `kernel.rs` and `substrate.rs`, cad-fusion's `oracle.rs`, cad-board's `mate.rs` (`Mating::of`) and `table.rs` (the macros, to see they make no `pub fn`), and `grep` over tests for `ProblemKind` and `Ty`.
2. **I read the receipt contract and receipt cad-core-070 for this receipt's form.** Neither is in the READ list.
3. **The 12 rmcp `*_tool_attr` functions were not measured.** The macro makes them, so the tagging missed them. They are counted from the baseline and left out as tool surface.

## Open questions

1. board-core is a crate with one dependent (cad-board), and AGENTS rule 16 (2026-10-21) says it becomes one only when CA or UBO consumes it. Keep it as is (and say so in rule 16), or fold it back as a module?
2. Under rule 14, is a name read only by its own crate's integration tests a fixture? Slice 3 needs that ruling. It covers 41 names, among them cad-engine's `build_file*` entry points.
3. If the kernel's-document crate is taken up, where does `KernelProfile` live: in it, with cad-board depending on it, or in cad-board, with the gain halved?
4. Should `Order::before`, a board-core trait method nothing calls, leave the trait (it touches cad-board's impl), within slice 2?
5. Should the ratchet count the macro-made `*_tool_attr` functions in cad-mcp's budget (12 of its 16)?

## R/T

5 open questions raised · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

- Removed `/tmp/pubaudit/`: the scratch copy and its own `target/`, 771 MB. Also removed `/tmp/pubaudit-tools/`, the scripts.
- Nothing was built in this repository, and no database or worktree was made. `df -h ~` shows 457 GB free, so `target/` is kept.
- `crates/cad-freecad/target/` exists and is not mine. It was not touched.
