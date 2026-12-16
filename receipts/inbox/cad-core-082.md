# cad-core-082 — the second audit: the crates follow the capabilities (entry)

## ID

cad-core-082, branch `main`, HEAD `ef74b23`. **Not pushed, not committed**: an entry item; nothing is built in the repository, and the gate is that `git status` shows this receipt alone. It does, apart from `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak`, untracked before this session began (the `.bak` is dated 2026-12-03, no live session's work; cad-core-072 found the same three). None is mine, none was touched.

**One more untracked file appeared during the session:** `docs/eop/EOP-VS-PROA-001_v0.30.md`, written at 11:15, after the measurement was done. It is the proa V&S v0.30 the dispatch gives to the design conversation ("Owner (2026-12-16 10:19)"). It is an owner file (AGENTS rule 15) and another session's work, so I did not read, touch or remove it. It touches nothing this audit measured (no crate, script or baseline), and it was not in the tree while I measured. So I take the third stop clause as not met, and say so here for the ruler. Because of it, `git status` shows that file besides this receipt.

Parent: `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, row **T9.4 step 3** ("the second audit, entry"), under "Owner (2026-12-16): why the public surface matters, and what good separation is", the owner's line of 08:31, and "Rulings on cad-core-077" (where the review marks stand). AGENTS rule 16 as reframed 2026-12-16.

Stop conditions: **none met**, with one reading to confirm (Deviation 1). The brief as a crate of its own does make a cycle with the check (answer 3). I measured that and say what breaking it costs. But I **do not propose** that crate, so no proposed crate cycles. Nothing had to change behaviour to measure the brief apart: the import graph and a compile in a scratch copy settled it. No other session's uncommitted work was in the tree while I measured (see the proa V&S v0.30 above).

## Done

- Named the system's 11 capabilities and 4 noun sets, and measured each: lines, public names, public functions. The reader of each public name in the seven modules past the mark (165 names) was found by the compiler, in a scratch copy.
- Measured the brief as a crate of its own. Whole, it cycles with the check. Proposed instead: a seam inside cad-vocab, its surface grouped so that no module passes 12.
- Proposed the review line as a ratchet (ceilings in `public-api/ceilings.txt`), and a 12-item plan, each item behaviour-neutral or marked as not.

## Files

- `receipts/inbox/cad-core-082.md` (this file, untracked). No other file changed.

## Tests

No gate ran: this is an entry item, and the gate is `git status`. **How it was measured.** Nothing was built in the repository.

1. `git archive HEAD` went into `/tmp/cad082`. The scripts were kept apart in `/tmp/cad082-tools`.
2. A script put `#[deprecated(note = "AUD|crate|module|name")]` above the declaration of each of the 165 names the seven review modules put into `api`. The 165 are cad-document `model` 36, cad-engine `outcome` 32, cad-vocab `pack` 27 and `check` 18, cad-board `assembly` 19, `kinds` 16, and the 17 of board-core that cad-board re-exports.
3. `cargo check --workspace --all-targets --all-features --keep-going --message-format=json` ran with `--cap-lints=warn` and its own target dir: 0 errors. Each `deprecated` warning was traced through macro expansion to its use site, and the site's crate and area (`src`, `tests`, `examples`) give the readers. As in cad-core-072, this cannot see a type reached through a method and never named, so "no reader by name" is an upper bound on what can narrow.
4. A second pass in the same copy took the names that no crate names out of `api`, to see what the compiler says (answer 4, `kinds`).
5. Lines are counted per file. "Code" lines are those above a file's `#[cfg(test)] mod`. Names and groups are from `scripts/public-api-clusters.py`. Functions per group come from the baselines, by the ratchet's own `hand_written_fns` rule.

## 1. Capabilities and nouns

"Names" are what the source puts into `api` (the clusters count). "Fns" are hand-written public functions (the ratchet's count). Lines are code lines, without in-file unit tests.

**Nouns: things that capabilities share, with almost no behaviour**

| # | Noun set, one sentence | Where today | Lines | Names | Fns |
|---|---|---|---|---|---|
| N1 | The bookkeeping any board keeps for a record: its key, its place in history, its resolution. | board-core (whole crate) | 2,287 | 39 (flat) | 127 |
| N2 | What a kernel is handed to build, as plain records. | cad-document (whole crate) | 1,026 | 52 | 15 |
| N3 | The checked program: the items a design's source makes, its sketches' profiles. | cad-vocab `program.rs`, `geom.rs` | 856 | 12 (`api::program`) | 30 |
| N4 | What a build answers, as served records. | cad-engine `outcome.rs` (+`candidates.rs`) | 1,130 | 33 (`api::outcome`) | 44 |

The board's own records (Part, Instance, Interface, Mate, View, Sheet…) are nouns too. They are not a set apart: the one typed table holds them, and the board keeps them consistent (answer 5).

**Capabilities: functions over the nouns**

| # | Capability, one sentence | Where today | Lines | Names | Fns |
|---|---|---|---|---|---|
| C1 | Read a design's source into tokens. | cad-vocab `reader.rs`, `types.rs` | 1,099 | 9 (`api::read`) | 4 |
| C2 | Keep the drawing office's words, each with its signature. | cad-vocab `lexicon.rs`, `pack.rs` + `pack/*.dsl` | 851 | 4 (`api::lexicon`) | 6 |
| C3 | Check a design before anything is built, writing its intent onto the board. | cad-vocab `check.rs`, `problem.rs`, `choice.rs`, `dressed.rs` (5,907) + the packs' words, brief aside (7,668) | 13,575 | 22 (`api::check`) | 40 |
| C4 | Judge a design against its brief. | cad-vocab `pack/brief.rs` + `pack/brief/` | 11,436 | 27 (`api::brief`) | 42 |
| C5 | Keep the design's one consistent state, layer by layer. | cad-board (whole crate) | 19,599 | 201 | 319 |
| C6 | Translate between the board and the kernel's document. | cad-lower (`lower` 1,387, `report` 518) | 1,950 | 13 | 11 |
| C7 | Run a kernel's document on FreeCAD. | cad-freecad | 3,195 | 12 | 6 |
| C8 | Run a kernel's document on Fusion, as a kernel or as an oracle. | cad-fusion | 2,379 | 14 | 14 |
| C9 | Read a STEP file's facts without a kernel. | cad-inspect | 2,372 | 7 | 3 |
| C10 | Drive a design from source to recorded facts. | cad-engine: build loop 4,856, cache 723, rehearse 454, conformance 1,222, deliver 248 | 7,585 | 26 (`build` 16, `conformance` 10) | 18 |
| C11 | Serve the engine to an AI over MCP. | cad-mcp | 3,044 | 3 | 17 |

C5 has seams of its own. These are code lines by layer, from the modules each layer's code lives in:

| Layer | Lines | Names | Fns |
|---|---|---|---|
| the board as such (`board.rs`, table, word, choice, expansion, operand, outline, kinds) | 5,781 | board 28, kinds 16 | 77 + 5 |
| the part (sketch, feature, ledger, shape, references) | 4,021 | ledger 18, shape 20, select 20 | 13 + 30 + 15 |
| the assembly | 5,056 | 40 | 85 |
| the drawing | 4,413 | 42 | 94 |

The board's 17 re-exported board-core names (`api::core`) sit on top of these.

**What the sentences show.**

- **cad-vocab holds four capabilities and a noun set:** C1, C2, C3, C4 and N3, in 27,900 lines. The brief alone is 41% of it.
- **cad-engine holds C10 and N4.** The two are well separated by module already.
- **cad-lower's one sentence ("translate between") covers both directions,** and that holds: the same two nouns, inverse functions.
- **Every other crate is one sentence.**

## 2. What each must know, and what it must not

| | Must know | Must not know | Edge today that reaches what it must not |
|---|---|---|---|
| N1 board-core | nothing of the workspace | anything CAD | none (blake3 only) |
| N2 cad-document | nothing of the workspace | the board, the lexicon, any kernel | none |
| N3 program | the board's kinds and references (`RefId`, `FeatureKind`, `DatumKind`, `ProfileShape`) | the check, the lexicon, the brief | none inside; but see C6 |
| C1 read | nothing | the board | none |
| C2 lexicon | the words' signatures | the board's internals | none |
| C3 check | read, lexicon, board (it is the board's only writer) | any kernel, the document | none |
| C4 brief | read, lexicon, the check's machine, the board's assembly (it realises instances and mates) | any kernel | none by law, but it is **two-way with the check** (answer 3) |
| C5 board | N1; `KernelProfile` from N2 (ruled (i) on cad-core-075) | the lexicon, any kernel | none |
| C6 lower | board, N2, **N3** | the check, the lexicon, the brief | **cad-lower → cad-vocab.** It reads only `api::program` (`Program`, `Item`, `SketchItem`, `FeatureItem`, `PatternItem`, `PatternKind`, `Axis`, `ProfileKind`, `Seg`). But the crate edge lets it call `check`, the lexicon or the brief, and nothing stops it. |
| C7 FreeCAD | N2 | the board, the lexicon, the lowering | none since cad-core-077 (compiler-enforced) |
| C8 Fusion | N2; N1 for the oracle | the board's layers | **cad-fusion → cad-board.** It uses `api::core::{Cursor, Hash, Key, Oracle, Order, Realised, Schema, Validity}`, which are board-core's, plus `KernelProfile` (cad-document's), `Board`, `Cad`, `NodeKind`, `Facts` and `Euler` (the oracle realises a board), and `Hash` for the script key. Known (cad-core-075, answer 4). Not proposed here. |
| C9 inspect | nothing | the board | none |
| C10 engine | all of it (it is the loop) | nothing | none: names FreeCAD's crate (`Headless`, `Persistent`) as the wiring, which rule 8 allows |
| C11 server | the engine, its outcome; the lexicon to serve `Vocab`; the board's `Cursor`, `Hash`, `Order`, `Moves`, `Ops`, `KernelProfile` for legal moves | the check's internals, the board's layers | small: cad-mcp names cad-board for 6 identity words (`BoundingBox`, `CylinderSite`, `InterfaceGeometry`, `PartSource` reach it through the engine's facts). Not worth an item. |

**One finding beyond the edges: same name, different thing.** Fifteen names are given to two or three different public types:

- `Datum` (board, document)
- `Delta` (board ledger, brief)
- `FaceKind` (board, inspect)
- `Frame` (board, lower)
- `Mark` (twice inside cad-board: `expansion` and `mark`)
- `Oracle` (board-core, check)
- `Placement` (board, document)
- `Realised` (board-core oracle, brief)
- `Report` (document, check)
- `Row` (board-core table, document)
- `SketchDof` (board ledger, engine outcome)
- `Standing` (board-core outline, brief)
- `Tier` (board-core, cad-board `kinds`, and the latter is dead; see answer 4)
- `Verdict` (board-core moves, board word, engine outcome)
- `EdgeKind` (a board-core trait and the cad-board enum implementing it, which is intended)

A session that greps a name lands in the wrong seam about half the time. Not a refactor item on its own. Each is renamed when its item touches it (plan, item 12).

## 3. The design brief, measured as a crate of its own

**What it is.**

- `pack/brief.rs` (5,004 lines) and `pack/brief/`: `boxes` 2,664, `realise` 1,641, `domain` 1,048, `sheet` 698, `sides` 375.
- 11,436 lines; there are no in-file unit tests, since its tests are cad-vocab's integration tests.
- It is all 27 of the names `pack` puts into `api`: 42 public functions, `api::brief`.

**What it needs from the rest of cad-vocab** (imports, then use counts by region):

| Region of the brief | Needs |
|---|---|
| `brief.rs` 1–2199: the nouns `Statement`, `Concept`, `Connection`, `Draft`…; `printed`, `listed` | `Loc`, `Count`, `Report` (7 uses, by the readers), `Problem`/`ProblemKind` (a few) |
| `brief.rs` 2200–2719: `concept()`, building the tree from drafts | `Count` only |
| `brief.rs` 2720–2996: **the words** `brief`, `resolve_brief` (`impl Machine`) | `Machine`, `file_refusal`, `reader::read`, `ProblemKind::Brief`, `Loc` |
| `brief.rs` 2997–3280: `as_brief`, statements, V&S sections | `Lexicon`, `Token`, `TokenKind`, `Problem`, `ProblemKind` |
| `brief.rs` 3281–3482: `Delta`, `delta` | `Report`, `Token`, `reader` |
| `brief.rs` 3483–5004: `read_statement` and the draft checks | `TokenKind` 43, `Ty` 55, `Literal` 10, `Unit` 7, `Lexicon`, `Count` |
| `boxes`, `sheet`, `sides` | nothing of cad-vocab outside the brief (`sides` takes `InterfaceKind` from cad-board) |
| `domain` | `Report` 11, `Problem::is_error` |
| `realise` | the words `realise`, `resolve_realised` and the Mate-writing (`impl Machine`, three blocks, about 820 lines), `check::Named`, `named_names`, `named_num`, `Token`, `TokenKind`, `Literal`, `Loc`, `Count`, `Unit`, `ProblemKind`, `Report` |

From cad-board: `InstanceId`, `PartSource`, `PartId`, `Mate`, `MateId`, `InterfaceKind`, `InterfaceGeometry`, `Part::is_tbd`, `Hash` and `Ops`.

**What needs it, inside cad-vocab.**

- **`check.rs`.** The `Machine` holds `brief: Option<Brought>`, `statements`, `concept`, `realises: Vec<Written>` and `realised`. `Report` holds `brief`, `concept` and `realised`, with three public accessors. `check` calls `pack::as_brief` and `pack::copies_read` on the source, dispatches `Op::Brief` to `Machine::brief` and `Op::Realise` to `Machine::realise`, and calls `resolve_brief` once the design is read whole (which calls `resolve_realised`).
- **`lexicon.rs`** names the words `brief` and `realise`.
- **`pack.rs`** has `Pack::Brief` and `brief.dsl`.

**What needs it, outside** (by name, the compiler's count):

| Reader | Names |
|---|---|
| cad-engine `src` | `Asking`, `Bound`, `FromBoxes`, `Judged`, `Statement`, `delta`, `drawn_under`, `judged`, `listed`, `printed` |
| cad-mcp `src` | `Asking`, `delta`, `designs_of`, `domain_delta`, `later_version`, `listed`, `nouns`, `printed`, `printed_beside_later`, `sheets`, `started` |
| cad-vocab's own tests only | `Arrangement`, `Closure`, `Concept`, `Holding`, `Required`, `Standing`, `printed_beside` |
| named by nothing outside the brief | `Connection`, `Delta`, `Realised`. They are reached through `Concept`, `delta()` and `Report::realised()`, never named. |

So 16 of the 27 have an outside reader in `src`, 7 only cad-vocab's tests, and 3 none by name. Each of the 16 has one or two readers: the engine, the server, or both.

**Whether a cycle appears: yes, for the brief whole.**

- **cad-brief above cad-vocab** needs `Machine`, `Report`, `Named` and `file_refusal` from the check.
- **cad-vocab** needs `Brought`, `Statement`, `Concept`, `Written` and `Realised` in its `Machine` and `Report`, and calls `as_brief`, `copies_read`, `brief`, `realise` and `resolve_brief`.
- **Under Rust, the words cannot move at all:** `brief`, `realise`, `resolve_brief` and `resolve_realised` are inherent methods on the check's `Machine`, and a crate cannot add inherent methods to another crate's type.

**What it costs to break.** Three ways, each measured:

1. **Invert:** cad-vocab defines a pack hook trait, cad-brief implements it, and the engine wires them; `Report`'s three brief fields become opaque (`Box<dyn Any>`) or generic.
   - Cost: the one pack whose words go through a hook while eight go through `impl Machine`, and a `Report` that has lost its types.
   - That is the runtime indirection the owner named as what poisons AI coding. **Not proposed.**
2. **Readers only, above** (`printed*`, `listed`, `delta`, `sheets`, `judged`, `drawn_under`, the five domain functions; about 4,000 lines):
   - No cycle. But `domain` and `sheet` read `Concept`'s inside (`Draft`, `Node`, `Said`, `Landing`, `Spacing`, `limit_said`, `under`; 34 `pub(crate)` items in `brief.rs`), so cad-vocab's public surface would grow by roughly that much to shrink by 13 functions.
   - And the brief would then be in two crates: a session working on it reads both. **Not proposed.**
3. **Nouns below** (`Concept`, `Draft`, the tree, `boxes`, `sides`, `sheet`, `domain`'s comparison, `judged`'s geometry; about 7,000 lines):
   - No cycle, if `Statement` stops holding the reader's `Loc` and the `Report`-taking functions stay in cad-vocab as thin wrappers.
   - But `read_statement` (cad-vocab) builds `Draft`, about 40 fields, so `Draft` becomes a cross-crate contract.
   - The brief is again in two crates. **Not proposed.**

**What cad-vocab is without the brief:**

- 16,464 code lines (from 27,900).
- 47 names (from 74) and 80 functions (from 122): `read` 9/4, `lexicon` 4/6, `program` 12/30, `check` 22/40.
- Every review line but `check` gone.

**The brief is a capability with a clear surface and a thick seam into the check.** Rule 16's own clause fits it: "where several capabilities keep one state consistent they stay one crate with seams". Here the state is the `Machine`, and the brief's words write it as every pack's do. **Proposed: the brief becomes a top-level module of cad-vocab** (`crate::brief`, out of `pack`):

- `api::brief` is its only door, grouped by what a reader asks:
  - `brief` (the nouns `Statement`, `Concept`, `Connection`, `Bound`, `Holding`, `Standing`): 6
  - `print` (`Asking`, `listed`, `printed`, `printed_beside`, `printed_beside_later`, `Delta`, `delta`): 7, a new file `brief/print.rs` cut from `brief.rs`
  - `boxes` (`Arrangement`, `Closure`, `FromBoxes`, `Required`): 4
  - `realise` (`Judged`, `Realised`, `judged`, `drawn_under`): 4
  - `domain` (5)
  - `sheet` (1)
- No module past 12; the `pack` review line goes.
- The check's door into it is a listed set of `pub(crate)` entry points: `as_brief`, `copies_read`, `Brought`, `Written`, and the `Machine` words `brief`, `realise`, `resolve_brief`.
- What a session reads: a brief session today finds its 27 names through `pack`, beside nine packs it has no business with, and its entry points in `check.rs`'s 6,281 lines. After, it reads `brief.rs`'s head and six small groups. A check session no longer has `pack/brief*` (11,436 lines) beside the other packs.

The scratch build would have settled nothing the import graph did not, so the split itself was not built: the cycle is a property of the declarations, and the costs above are counted from them.

## 4. The six modules past the review mark

(Seven lines: cad-board's re-export of board-core counts as a module.)

**cad-document `model`: 36.**

- *One thing?* One noun with two layers: the part document (15) and the drawing document (21).
- *Readers:* the 15 part names are read by cad-lower, cad-freecad and cad-fusion (and 7 of them by cad-engine). Of the 21 drawing names, 11 are read only by cad-lower and cad-freecad (Fusion draws no sheet), and `PageOptions` only by cad-lower.
- *Cut?* No: each name is a record kind of the document, plain under rule 14, and every one has a reader.
- *Group?* Yes, by file, with the api paths unchanged and no baseline change:
  - `model/body.rs`: `Body`, `BodyStart`, `Feature`, `Placement`, `Along`, `SolidExport`, `SolidFormat`; 7
  - `model/sketch.rs`: `Sketch`, `Geom`, `Cons`, `Pos`, `Row`, `Mm`, `Datum`, `DatumShape`; 8
  - `model/page.rs`: `Drawing`, `Page`, `PageSize`, `PageOptions`, `PageExport`, `ExportKind`, `OwnDrawing`; 7
  - `model/view.rs`: `PartView`, `ProjGroup`, `GroupItem`, `ItemKind`, `Looking`, `SectionCut`; 6
  - `model/note.rs`: `Dim`, `DimKind`, `DimText`, `Measured`, `PageBalloon`, `PageMark`, `MarkShape`, `PageTable`; 8
- *Session:* one working on the dimension emitter reads today a 620-line file of 36 records, and after, 8 in one file.

**cad-engine `outcome`: 32.**

- *One thing?* One noun (what a build answers), but it describes five different things.
- *Readers:* cad-mcp is the only outside reader of all of them, except `TableFacts` and `TravelFacts`, which only the engine's own tests name. They are reached through `Outcome`.
- *Cut?* No: they are served records.
- *Group by file:*
  - the build: `Outcome`, `Status`, `Failure`, `Source`, `Executor`, `StepRecord`, `Move`, `SketchDof`, `FeatureFacts`, `KernelFacts`, `SubstrateFacts`; 11
  - the search: `BudgetFacts`, `RehearsalFacts`, `ForkFacts`, `ChoiceFacts`, `LivenessFacts`; 5
  - the assembly: `AssemblyFacts`, `AssemblyDofFacts`, `InstanceFacts`, `InstanceDofFacts`, `MateFacts`, `InterfaceFacts`, `InterferenceFacts`, `TravelFacts`; 8
  - the drawing and files: `DimensionFacts`, `BalloonFacts`, `TableFacts`, `ExportFacts`, `RenderFacts`; 5
  - the brief: `Verdict`, `VerdictFacts`, `RealisedFacts`; 3
- The api can stay `api::outcome`, or gain sub-groups (the owner's call; the clusters count falls either way).
- *Session:* one adding an assembly fact reads 8 records, not 32 and `Outcome`'s 31 accessors. `Outcome`'s accessors are the other half (44 functions in all): they stay on `Outcome`.

**cad-vocab `pack`: 27.** This is the brief (answer 3): 27 → 0, regrouped as `brief` 6, `print` 7, `boxes` 4, `realise` 4, `domain` 5, `sheet` 1.

**cad-vocab `check`: 18.**

- *One thing?* Three:
  - the entry points, which are seven: `check`, `check_on`, `check_with`, `check_chosen`, `check_resolved`, `check_assembly`, `check_assembly_drawn`
  - what the check is given: `Known`, `Offers`, `Oracle`, `Parts`, `Views`, `Choose`, `PartFile`; 7
  - what it reports: `Report`, `ErroredSketch`, `QueryItem`, `QUERY_CODE`; 4
- *Readers:*
  - `check_chosen` and `check_with`: cad-vocab's own tests only.
  - `check_resolved`: cad-lower's tests only.
  - `PartFile`: no outside reader. It is opaque by rule 14 and appears in a signature.
  - The rest: cad-engine, and cad-mcp for the report's three.
- *Cut:* the three test-only entry points behind `test-fixtures`, as the cad-core-074 ruling did for the others like them. Then 15.
- *Group:* `check/given.rs` for the seven given types; `check` keeps 8 (or 11 before the fixtures).
- *The deeper cut:* seven entry points for one act. A single `check(source, &Given)` with `Given` built up (`on(kernel)`, `with_parts(…)`, `chosen(…)`, `drawn(…)`) is a call-site reshape in cad-engine with no behaviour change. Offered, not pressed: open question 4.
- *Session:* one adding a thing the check is given reads `given.rs`, not `check.rs`'s 6,281 lines.

**cad-board `assembly`: 19.**

- *One thing?* Three:
  - the assembly's nodes: `Envelope`, `Instance`, `InstanceId`, `Part`, `PartSource`, `Placement`, `Prediction`; 7
  - the facts reported of them: `DrivenFacts`, `FrameFacts`, `FreedomFacts`, `InstanceFact`, `MassFacts`, `PartFacts`, `SubAssemblyFacts`; 7
  - the geometry an interface lands on: `BoundingBox`, `CylinderSite`, `PlaneSite`, `InterfaceGeometry`, `PartInterface`; 5
- *Readers:*
  - `Prediction`: no outside reader by name; it is returned by `Board::predict_instance`.
  - `DrivenFacts`: only cad-engine's tests.
  - The rest: 1 to 4 crates each.
- *Cut?* No; leaving `Prediction` out of `api` would make it a type reachable but unnameable.
- *Group:* `assembly/{node, facts, site}.rs` (7/7/5), api paths unchanged.

**cad-board's re-export of board-core: 17.**

- *One thing?* Three:
  - identity and order: `Cursor`, `Hash`, `Key`, `Handle`, `Ops`, `Order`, `Moves`, `Schema`; 8, read by 3 to 6 crates
  - the outline: `Outline`, `Outlines`, `Entry`, `Phase`, `Collision`, `Standing`; 6, read by cad-board and cad-engine, and cad-mcp for `Standing`
  - the oracle contract: `Oracle`, `Realised`, `Validity`; 3, read by cad-engine and cad-fusion
- *Group:* board-core's own `api` grouped likewise. It is 39 names flat today, one short of the forced grouping. cad-board re-exports `api::core::{identity, outline, oracle}`, and the clusters count keys by path, so 17 becomes 8, 6 and 3.
- Also: cad-board's `reference` module is nothing but a re-export of six more board-core names (`Binding`, `Candidates`, `LostReason`, `Query`, `Rebind`, `Resolution`) into `api::select`. So board-core reaches cad-board's surface by 23 names, not 17. It is right where it sits (the reference result type is Law 10's), but a ceiling should know it.

**cad-board `kinds`: 16.**

- *One thing?* Yes: the closed kinds.
- *Readers:* only 8 have a reader: `ConstraintKind`, `DatumKind`, `EdgeKind`, `FeatureKind`, `Number`, `Reaction`, `SketchGeometryKind`, `TopologyKind`.
- **The other 8 are dead code:** `BodyKind`, `CurveKind`, `DrawingKind`, `Layer`, `PlacementKind`, `QuantityKind`, `SurfaceKind`, `Tier`.
  - Taken out of `api` in the scratch copy, the compiler reports each `enum … is never used`, over all targets and features, and 7 `ALL` constants unused.
  - No script or V&S text names them.
  - `Tier` duplicates board-core's `Tier`.
- *Cut:* the 8. Then `kinds` is 8, under the mark.
- Rule 14 lists "the kinds enums" as plain records, and they may have been kept as the typed statement of the V&S's layer table. Whether to delete them is a ruling: open question 2.

## 5. cad-board as a whole

**The measure.** cad-board has 201 names and 319 functions:

| Group | Names | Fns |
|---|---|---|
| `board` | 28 | 77 |
| `ledger` | 18 | 13 |
| `kinds` | 16 | 5 |
| `shape` | 20 | 30 |
| `select` | 20 | 15 |
| `assembly` | 40 | 85 |
| `drawing` | 42 | 94 |
| `core` | 17 | 0 |

The grouping does half the work. A session on one layer finds its group, but the layer's operations are mostly on `Board`, and `Board` has **67 public methods** in `api::board`:

| Layer the method serves | Methods |
|---|---|
| assembly | 22: `assembly_dof`, `describe_interface`, `exposed`, `interface_at`, `interface_check`, `offer_through`, `part_of`, `predict_instance`, `thread_at`, `bill`, `bom_item`, `engaged_dogs`, `mate_pending`, `mobility`, `mobility_after_each_mate`, `redundant_mates`, `swept`, `verify`, `freedom_report`, `rides`, `solve`, `record_solve` |
| the part (sketch, feature, ledger, frames) | 16 |
| drawing | 11 |
| references | 7 |
| the board as such | 11: `new`, `on`, `kernel_profile`, `find`, `label`, `names`, `cursor_after`, `undecided`, `expanded`, `mark`, `tree_with` |

So, in front of each session today:

- **Assembly:** the 40 names and 85 functions of `api::assembly`, plus `Board`'s 67, of which 45 are other layers'. Inside the crate, `board.rs` is 3,281 lines, and its main `impl Board` holds 45 of those 67 methods, from every layer.
- **Drawing:** 42 names and 94 functions, plus 67, of which 56 are other layers'.
- **The ledger:** 18 names and 13 functions, plus 67, of which 51 are other layers'. Its 16 part methods are in `board.rs`, not in `ledger.rs` or `delta.rs`.

**The seams that would make that few.**

1. **Inside: each layer's `impl Board` block moves to its layer's module.**
   - `solve.rs`, `nested.rs`, `bom.rs` and `drawing.rs` already hold theirs (8, 2, 2 and 3 methods), so this follows the crate's own precedent.
   - `board.rs` keeps the table, the history and the board's own 8 of the 45 it holds (`new`, `on`, `kernel_profile`, `find`, `label`, `names`, `cursor_after`, `undecided`); 37 move.
   - No api change, no baseline change, no behaviour change.
   - A session in the assembly then finds every assembly operation in `assembly/`, `mate.rs`, `solve.rs`.
2. **Outside: the layer's methods reached through the layer.**
   - Either `board.assembly()` returning `api::assembly::OnBoard<'_>` (and `assembly_mut()`), or an extension trait per layer in the layer's group.
   - `Board`'s inherent surface falls from 67 to about 11. Each layer's group gains its own operations: assembly 40 names and 85 functions, plus 22 on the view.
   - A session reads its group and nothing else.
   - Costs:
     - It changes every call site in cad-vocab, cad-lower and cad-engine.
     - It adds about 6 accessors and 4 view types to the budget.
     - A trait form would hide the methods from the ratchet's count unless `hand_written_fns` counts own-trait methods. The view form does not have that problem.
   - Behaviour unchanged. Which form is the owner's: open question 3.

**A crate split is still wrong, and for a reason, not by habit:**

- The one typed table's record enum names every layer's records.
- Each layer's logic reads other layers through `Board`: drawing reads the assembly's instances, the assembly reads the part's frames.
- The writes that keep the ledgers balanced are `Board`'s.
- A layer crate would need `Board`, and `Board`'s table would need the layer's records: a cycle.
- Breaking it means each layer's functions take a narrow trait or view instead of `&Board`, across 19,600 lines. That is the same inversion refused for the brief.

Rule 16's clause is written for exactly this state. The owner's measure is met by seams 1 and 2, which bring a session's view from about 107 to 150 names-and-methods down to its own group (40 to 62 names, plus its view's methods).

## 6. The review line as a ratchet

**How, in the existing script.**

- `scripts/public-api-clusters.py` already computes each module's count and prints the review line.
- Add `public-api/ceilings.txt`, in the form of `budgets.txt`: one line per module past the mark, `<crate> <module> <ceiling> # <one short reason for the last change>`, with the history in the commits.
- The script reads it and fails (exit 1, which `check-public-api-ratchet.sh` already turns into a red ratchet):
  - when a module is past 12 with no ceiling line ("a new module past the mark: ruling and a ceiling line needed")
  - when a module's count is above its ceiling ("raising it is a ruling")
  - **when a count is below its ceiling** ("lower the line in this commit"), so the ceiling cannot hold slack a later rise could use
  - when a line names a module now at or below 12 ("remove the line")
- A foreign re-export keys by its source path, as now (`board_core::api`, later `board_core::api::identity`).
- The script gains a `--self-test` with a fixture tree (one red case each, one green case), run by check-step when the script changes (rule 3(d)).
- Cost: about 40 lines of Python, 1 file, no crate touched.

**The ceilings, as recorded at entry** (today's counts):

| Crate | Module | Ceiling | Falls to, by the plan |
|---|---|---|---|
| cad-document | `model` | 36 | line removed (item 7) |
| cad-engine | `outcome` | 32 | line removed (item 6) |
| cad-vocab | `pack` | 27 | line removed (item 2) |
| cad-board | `assembly` | 19 | line removed (item 5) |
| cad-vocab | `check` | 18 | 15 (item 2's fixtures), then removed (item 9) |
| cad-board | `board_core::api` | 17 | removed (item 8) |
| cad-board | `kinds` | 16 | removed, if open question 2 rules delete (item 4) |

## 7. The small things already ruled, placed

- **`Ty` out of cad-vocab's public surface** (cad-core-072, answer 6):
  - Still public in `api::read`. Outside cad-vocab's `src`, only its own `tests/plate.rs` names it.
  - It goes with the brief seam's item (item 2): the brief's draft checks are where `Ty` is used most (55 uses), and both items are cad-vocab's surface.
  - Gate: every problem's text byte for byte.
- **The brief's readers given a seam of their own:** this is answer 3's proposal, item 2.
- **The four follow-ups ruled on cad-core-081** (1: the `domain` tool names a later version beside the one asked; 2: `start` refuses a name a design already has, naming the design and its file; 4: `--rests-on` asked of a domain names the designs whose own part the section is; 5: the V&S delta counts a design's statements as resting on its own part).
  - **These change behaviour, so they are not in a refactor item.**
  - They are item 3, straight after the brief seam, because the ruling places them "with the small item on cad-vocab's seam" and they land in the seam item 2 makes (`brief/domain.rs`, `brief/print.rs`).
- **`conduct` telling the AI the shape of a product's V&S:** a text change in cad-mcp's `conduct` (`server.rs`, the instructions). It changes behaviour (the served text), so it goes in item 3.

## 8. The refactor as a plan

In order of worth to a session. Every item except 3 changes no behaviour. For those, the proof is:

- check-step on each commit
- check-item once, with the test count unchanged, conformance at 0 facts differing, and both emitters' golden tests byte for byte

| # | Item | What moves | Budget / ceiling lines | What would stop it | Smaller model? |
|---|---|---|---|---|---|
| 1 | **The ceilings ratchet** (answer 6) | `public-api-clusters.py` (+`--self-test`), new `public-api/ceilings.txt` with the 7 lines above | ceilings created; no budget | the self-test's red cases not red | yes |
| 2 | **cad-vocab: the brief's seam** (answer 3), with `Ty` out | `pack/brief*` → `brief/`; `brief/print.rs` cut from `brief.rs`; lib.rs re-exports from the submodules; the check's door listed; `check_chosen`, `check_with`, `check_resolved` behind `test-fixtures` (cad-lower's dev-dependency gains the feature); `Ty` out of `api::read`, with `ProblemKind::TypeMismatch` and `NamedWhy` carrying the printed name | cad-vocab 122 → 119; `pack` line removed; `check` 18 → 15 | any problem text or fact changing by a byte; a name the compiler finds an outside reader for (leave it, record it) | the move, yes; the `Ty` reshape, no (072 said so) |
| 3 | **Behaviour, ruled:** 081's questions 1, 2, 4, 5 and `conduct`'s V&S shape | in `brief/domain.rs`, `brief/print.rs`, cad-mcp `server.rs` | cad-vocab or cad-mcp +0 to 2, each with its reason | any existing brief reading differently (081's own stop) | yes, after item 2 |
| 4 | **cad-board: the dead kinds** (needs open question 2) | delete `BodyKind`, `CurveKind`, `DrawingKind`, `Layer`, `PlacementKind`, `QuantityKind`, `SurfaceKind`, `Tier` and their `ALL`s | cad-board budget −(their fns); `kinds` line removed; rule 14's wording unchanged | a reader the scratch probe missed (the compiler says so) | yes |
| 5 | **cad-board: `impl Board` blocks to their layers** (answer 5, seam 1), with `assembly.rs` split into `assembly/{node, facts, site}.rs` | 37 methods out of `board.rs`'s main `impl Board` into the layer modules; no api change | no budget change; `assembly` line removed | a method that needs `Board`'s private fields: it stays, or the field gets a `pub(crate)` reader (list each) | yes; the list is exact |
| 6 | **cad-engine: `outcome` by what it describes** | `outcome.rs` → `outcome/{build, search, assembly, drawing, brief}.rs` | none; `outcome` line removed | none expected | yes |
| 7 | **cad-document: `model` by layer** | `model.rs` → `model/{body, sketch, page, view, note}.rs` | none; `model` line removed | none expected | yes |
| 8 | **board-core: `api` grouped; cad-board re-exports by group** | board-core `api::{identity, outline, oracle, resolution, …}`; cad-board `api::core` re-exports from each | budgets unchanged; `board_core::api` line removed; every `cad_board::api::core::X` path that changes is rewritten | a baseline path change the owner does not want (the re-export can keep its flat path, `api::core::X`, with only the source path grouped) | yes |
| 9 | **cad-vocab: the check's given types** | `check/given.rs` for `Known`, `Offers`, `Oracle`, `Parts`, `Views`, `Choose`, `PartFile`; optionally (open question 4) one `check` entry with a `Given` | none, or −4 functions with the single entry; `check` line removed | the single entry changing a test's meaning | the move, yes; the single entry, no |
| 10 | **cad-board: layer views on `Board`** (answer 5, seam 2; needs open question 3) | the layers' methods reached through `board.assembly()` and the like; call sites in cad-vocab, cad-lower, cad-engine and cad-mcp rewritten | cad-board +about 10 (accessors and views): a ruled raise; `Board`'s inherent 67 → about 11 | a call site that needs two layers' `&mut` at once (borrow), to be listed and ruled | no: the shape is a design |
| 11 | **cad-lower off cad-vocab** (considered; not proposed now) | `program.rs` and `geom.rs` (856 lines) to a noun crate `cad-program` under cad-vocab; cad-lower then depends on it, not on cad-vocab | the program's 45 `pub(crate)` fields and constructors become public writes for the check: the surface grows about 25 to stop one edge | the growth itself; it is the owner's call whether the edge is worth it | — |
| 12 | **The same-name collisions** (answer 2) | each renamed when its own item touches it (`Delta`, `Standing`, `Realised` in item 2; `SketchDof`, `Verdict` in item 6; `Tier` gone in item 4); no item of its own | — | a rename that reads worse aloud | yes |

**Not proposed, and why:**

- the brief as a crate (a cycle with the check, and every way of breaking it puts the brief in two crates or behind a hook)
- a crate per board layer (a cycle through the table, and rule 16's own clause)
- moving the Fusion oracle off the board (cad-core-075 left it; nothing here changes that)

## Deviations (with reasons)

1. **The stop clause, read as binding a proposed crate.**
   - What happened: the brief, measured as a crate (answer 3), makes a cycle with the check. The prompt asks whether one appears, and stops the session if "a proposed crate makes a dependency cycle".
   - What I did: I did not propose that crate. I proposed a seam, said which cycle it is and what breaking it costs, and went on to answers 4 to 8.
   - If the ruler reads the clause as binding the measured candidate, this receipt's answer 3 is the halt, and 4 to 8 are extra.
2. **I read source beyond the named files, to settle what a module does or who calls a name, as the prompt allows.**
   - Files: the import heads and the item outlines of `pack/brief.rs` and `pack/brief/*`; `check.rs` where it names the brief; `pack.rs`; `program.rs` and `geom.rs`; `kinds.rs`; `reference.rs`; `outcome.rs`'s item docs; cad-freecad's `run.rs` head.
   - I also grepped cad-lower, cad-fusion and cad-mcp for their imports, and cad-mcp's `conduct`.
3. **I read the receipt contract** for this receipt's form. It is not in the READ list.
4. **"Lines" are counted per file, cut at the first `#[cfg(test)] mod`.**
   - The brief's region figures are line ranges in `brief.rs`, not compiled items, and are marked as approximate where I give "about".
   - The 7,000 and 4,000 of answer 3's options are such estimates.
5. **The deeper `model` and `outcome` groupings are mine.** The dispatch asked whether the names can be grouped. The file names are a proposal for the item's prompt to settle.

## Open questions

1. Deviation 1: is the stop clause's "proposed crate" the crate proposed, as read here, or the brief measured as a crate?
2. The 8 kinds enums with no reader in any target (`BodyKind`, `CurveKind`, `DrawingKind`, `Layer`, `PlacementKind`, `QuantityKind`, `SurfaceKind`, `Tier`): delete, or keep as the V&S's typed layer table (and then under what lint)?
3. The board's layer seam (answer 5, seam 2): a view per layer (`board.assembly()`), an extension trait per layer, or seam 1 only (the `impl Board` blocks moved, the api as it is)?
4. The check's seven entry points: one `check` with a `Given`, or the seven kept with the three test-only ones behind `test-fixtures`?
5. The ceiling on a falling count: fail until the line is lowered (proposed, so no slack is held), or pass and only print?
6. Item 11 (cad-lower off cad-vocab at the cost of the program's writes made public): wanted, or the edge accepted as is?

## R/T

6 open questions raised · halt: no (Deviation 1) · A.12 bumps: 0 · Appendix B checks added: 0.

## Notes for a later session

- **The probe that gives a name's readers:**
  1. `#[deprecated(note = "AUD|crate|module|name")]` above each declaration, in a `git archive` copy.
  2. `cargo check --workspace --all-targets --all-features --keep-going --message-format=json` with `RUSTFLAGS=--cap-lints=warn` and a separate target dir.
  3. Read the `deprecated` messages' spans through `expansion` to the invoking file.
  - About 8 s warm, 1.1 GB of target.
- **To prove a name is dead:** take it out of `api` and compile with `--cap-lints=warn`. `never used` over all targets is the proof; `unreachable_pub` is not.
- **`brief.rs`'s regions** (answer 3's table) are where to cut `brief/print.rs` (lines 2076–2199 and 3281–3482).

## Cleanup

- Removed `/tmp/cad082/` (the scratch copy and its own `target/`, 1.1 GB) and `/tmp/cad082-tools/` (the scripts and the compiler's JSON, 29 MB).
- Removed `scripts/__pycache__/` (one `.pyc`, 7 KB). My session made it when it imported `public-api-clusters.py` to list the api names (answer 2's collisions). It was not there before.
- Nothing was built in this repository, and no database or worktree was made.
- `df -h ~` shows 442 GB free, so `target/` is kept and not cleaned.
