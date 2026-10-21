## ID

cad-asm-001b · branch `main` · HEAD `a9b607c` (four step commits on the owner's `61646ff`) · pushed: no · parent: EOP-DISPATCH-CAD-T3 item **T3.1b** (refactor before mates), tranche T3. It also carries cad-asm-001 rulings 2 and 4.

No owner commit landed during the session; AGENTS.md and the dispatch were as read at `61646ff` throughout.

## Done

| Step | Commit | What |
| --- | --- | --- |
| 0 | (none) | **Measured.** The "before" table below. |
| 1 | `f36424f` | **One generic typed table in cad-board** (`table.rs`). Every node of every layer is a row of one `NodeKind`, with its record, its facts and its resolution. The history is an order inside the table, and the typed edges are one list over `EdgeKind`. Board's operations over it are six: `add`, `get`, `iter`, `record_fact`, `resolution`, `set_resolution` (plus `link` for edges). They are generic over a typed handle, the board's ids, so `get` hands back the layer's own record. The layer modules keep their record types, deltas and checks, in a crate-private `Stored` trait each id implements; none owns storage on Board. Board's public methods went from 94 to 48. |
| 2 | `b61be08` | **The lexicon in packs.** Seven `pub(crate)` modules in `cad-vocab/src/pack/`: sketch, feature, datum, reference, interface, assembly and drawing. Each holds its words (`<pack>.dsl`, split from `lexicon.dsl`, which is gone) and their handlers (61 `Machine` methods moved out of `check.rs`). The registry (`pack.rs`) unions the packs at `Lexicon::base()`, gives each word its pack as domain, and refuses a word two packs both hold, naming both. `vocabulary(domain)` serves one pack or all. The reader is untouched. |
| 3 | `edce2ba` | **The rule 7 lints are on, and the library is green.** Library census: 560 hits before, 0 after. The work: an `emitln!` line helper, a bounded `Count` that refuses at parse, checked delta arithmetic, `get`/iterators/slice patterns, and `TryFrom`/`From`. |
| 4 | `a9b607c` | **Rule 14 made current, and cad-asm-001 rulings 2 and 4.** A `tbd` part with no envelope lowers to no object. `Envelope` and `PartFile` get validating constructors. Records off the rule-14 list go through methods where the tests and budgets allow, and the rest are open questions below. Some test-only API moved behind `test-fixtures`. |
| 5 | (none) | **Measured again;** conformance, appendix checks and fuzz, in the Tests section below. GUI mode was not needed: nothing in this item renders. |

**No halt.**

### Before and after

The surface, from `cargo public-api` and `public-api/budgets.txt`:

| Crate | pub fns (ratchet) before → after | api names before → after | pub fields before → after |
| --- | --- | --- | --- |
| cad-board | **264 → 237** | 140 → 148 | 63 → **49** |
| cad-engine | 32 → 32 | 30 → 30 | 73 → 73 |
| cad-freecad | 16 → 16 | 20 → 20 | 19 → 19 |
| cad-lower | 5 → 5 | 40 → 40 | 85 → 85 |
| cad-mcp | 10 → 10 | 1 → 1 | 0 → 0 |
| cad-vocab | 61 → 61 | 44 → 43 | 28 → **25** |
| **all** | **388 → 361** | 275 → 282 | 268 → 251 |

- **cad-board:** reached 227 at step 1, then rose by 10 at step 4 for the constructors and accessors rule 14 asks for.
- **api names:** cad-board's grew by 8: `Handle`, `Node`, `HistoryNode`, `Reference`, `Datum`, `NodeFact`, `DimensionFact` and `ExportId`. These are the table's typed records and facts.
- **cad-vocab:** level with step 0 (61), not below it. Open question 4 says why.

Board's public methods, by layer family. "Before" is `61646ff`; "after" is `a9b607c`.

| Family | Before | After |
| --- | --- | --- |
| History (sketch, feature, body; layers 4–6) | 29 | 21 |
| References (the bridge) | 9 | 4 (`ref_refusal`, `describe_ref`, `describe_resolution`, `resolves_at`) |
| Unknowns (Law 12) | 7 | 5 |
| Datums (layer 3) | 8 | 2 (`datum_frame`, `datum_refusal`) |
| Interfaces (layer 7) | 8 | 2 (`describe_interface`, `interface_check`) |
| Drawing (layer 9) | 24 | 5 (`add_view_group`, `add_section_view`, `group_item`, `dimension_stub`, `dimension_value`) |
| Assembly (layer 8) | 9 | 2 (`assembly_dof`, `predict_instance`) |
| The table | 0 | 7 (`add`, `get`, `iter`, `record_fact`, `resolution`, `set_resolution`, `link`) |
| **all** | **94** | **48** |

The 48 that remain:
- **Thin typed accessors (8):** `add_sketch`, `add_feature`, `frame`, `pending`, `interface_check`, `dimension_stub`, `dimension_value`, `datum_frame`. Each is a fact or record a caller needs back in its own type.
- **Compound constructions (2):** `add_view_group` makes a group and its views; `add_section_view` derives the section from its base view.
- **Everything else:** queries, ledgers and checks, such as `tip`, `verdict`, `postcondition`, `blocked_by` and `crossing`.

The per-layer calls the existing tests were written against (`add_ref`, `views`, `record_dimension_stub`, …) are thin shims over the table. They exist only under `cfg(any(test, feature = "test-fixtures"))`, so they are never public surface.

The lint census, library code (`cargo clippy --workspace --lib` with the rule-7 lints as `-W`):

| Lint | Before (step 0) | After |
| --- | --- | --- |
| unwrap_used | 201 (180 in `emit.rs`, 21 in `picture.rs`) | 0 |
| expect_used | 0 | 0 |
| indexing_slicing | 202 (board 86, vocab 93) | 0 |
| arithmetic_side_effects | 101 | 0 |
| shadow_unrelated | 35 | 0 |
| as_conversions | 16 | 0 |
| cast_possible_truncation | 3 | 0 |
| cast_sign_loss | 2 | 0 |
| **all** | **560** | **0** |

Two notes on the census:
- **It's 560, not the dispatch's 573 or the prompt's "~672".** I measured 573 on `61646ff` before step 1. Steps 1–2 rewrote some of the code the lints hit before step 3 ran, which gives 560. The prompt's figure likely counted test code too.
- **Allowances left in library code:**
  - `push_line` (`emit.rs`): one justified `expect`. Writing to a `String` never fails; the emit and golden tests write every line.
  - `sextet` (cad-mcp `answer.rs`): one justified `expect`. The index is masked to six bits.
  - `Count::parse`: one `#[expect]` on its f64 → u32 conversion, which is checked just above it.
  - `table.rs`: one `#[allow(private_bounds)]` that seals `Handle`.

### What moved where

- **Board storage (step 1):**
  - The fields `history`, `edges`, `references`/`selectors`, `feature_edges`, `cuts`, `patterns`, `frames`, `datums`, `footprints`, `interfaces`, `pending`, `parts`, `instances`, `waits` and `drawing` are now the one `table`. The only other field left is the T1.1 test-only element references.
  - Profiles, solver DoF, feature state, cut, pattern, frame, footprint, pending, interface check, view geometry, dimension value and stub are each a `Fact` on their node.
  - A sheet's title block, an instance's placement and a group's items are facts that the layer folds into its record.
  - A fillet's edges became a `references-edge` edge, and "waits on" a `references-face` edge. A datum's face is `attached-to`, a view `projects`, a dimension `annotates`, and a section is `sections-of` its base.
  - A row's facts and the edge list are kept in a fixed order by kind. So two boards holding the same nodes, facts and edges are equal, as the per-layer lists made them.
- **Lexicon (step 2):** `lexicon.dsl` became `pack/*.dsl`. The handlers moved from `check.rs` (7,611 lines) into `pack/*.rs`; `check.rs` is now about 4,500 lines and keeps the machine, the stack, named values, the `Op` dispatch and what all packs share. `effect`'s inline arms became methods first, so every word has a handler in its pack.
- **Rule 7 (step 3):**
  - **`Count`** (cad-vocab `types.rs`) is a count read from source: whole, at least one, within u32. It is refused at parse with C0044, never cast later. `linear`/`polar :count` and `expose :count` take it.
  - **A delta's sums and multiples** (a pattern's copies) are checked. Past what an i32 holds, they are `Gap::Underflow`, whose doc now says so.
  - **The ledgers' u32 counts** saturate rather than wrap.
  - **Point arithmetic:** computed indexing goes through `zip3`/`all3` (cad-board `topology.rs`) and `coord`/`other_axis` (`drawing.rs`), with constant indices.
- **Rule 14 (step 4):**
  - **Through methods now:** `Footprint` (`::new` refuses an axis outside 0–2), `Measure::new`, `Mismatch::expected`/`::found`, `ViewEdge::new`, `ViewVertex::new`, `ViewGeometry::new`/`::centre`, and `ErroredSketch::name`/`::code`/`::loc`.
  - **Validating constructors:** `Envelope::boxed`/`::cylinder` (positive, finite) and `PartFile::new` (a relative `.cad` path).
  - **Narrowed:** the free `cad_vocab::vocabulary()` has no caller and is test-only. `Report::stack`, `::solids` and `::diagnostics`, which only tests read, are behind cad-vocab's new `test-fixtures` feature, with the fields and helpers only they use. The plain library build has no dead code.
- **Ruling 2 (step 4):** `LinkTarget::Empty` is gone. An instance of a `tbd` part with no envelope gets no link and reports `pending`, with no box or volume. The assembly's instance count is the board's, and the kernel's link count is held against the links lowered.

### The collision test

`pack.rs` holds `a_word_in_two_packs_is_refused_naming_both`. The same word, `w`, in the sketch and feature packs gives `LexiconError { word: Some("w"), reason: Refusal::Collision { first: "sketch", second: "feature" } }`. The same word in one pack alone loads.

Beside it:
- `every_word_is_in_exactly_one_pack`: 43 words, each served under its own pack, the union equal to the base.
- `vocabulary_serves_one_pack_or_all`.
- Over MCP, `vocabulary_serves_one_pack`: `{domain: "assembly"}` is `tbd`, `part`, `instance`, `place`.

## Files

| Commit | Paths |
| --- | --- |
| `f36424f` (1) | **New:** cad-board `table.rs`.<br>**Changed:** cad-board `assembly.rs`, `board.rs`, `datum.rs`, `drawing.rs`, `interface.rs`, `lib.rs`; cad-vocab `check.rs`; cad-lower `assembly.rs`, `lower.rs`, `Cargo.toml` (cad-board test-fixtures as a dev-dependency); cad-engine `assembly.rs`, `build.rs`, `deliver.rs`, `outcome.rs`, `parts.rs`, `Cargo.toml` (the same); cad-mcp `answer.rs`; `public-api/budgets.txt`, `cad-board.txt` |
| `b61be08` (2) | **New:** cad-vocab `pack.rs`, and `pack/{sketch,feature,datum,reference,interface,assembly,drawing}.{rs,dsl}`.<br>**Deleted:** cad-vocab `lexicon.dsl`.<br>**Changed:** cad-vocab `check.rs`, `lexicon.rs`, `lib.rs`, `examples/fuzz.rs`; cad-mcp `answer.rs`, `server.rs`, `tests/stdio.rs` (one new test); `docs/zed-context-server.md`; `public-api/cad-vocab.txt` |
| `edce2ba` (3) | Root `Cargo.toml` (the lints); every crate's `lib.rs` (`cfg_attr(test, allow(...))`); the library sources of all six crates; one `#![allow(...)]` line at the root of every test crate and example (36 files, no other change) |
| `a9b607c` (4) | cad-board `assembly.rs`, `drawing.rs`, `footprint.rs`, `interface.rs`; cad-vocab `check.rs`, `lexicon.rs`, `lib.rs`, `problem.rs`, `types.rs`, `pack/{assembly,drawing,interface}.rs`, `Cargo.toml` (a `test-fixtures` feature, and itself as a dev-dependency with it); cad-lower `assembly.rs`; cad-freecad `emit.rs` (and its test fixture, as ruling 2), `topology.rs`; cad-engine `assembly.rs`, `outcome.rs`, `Cargo.toml`, `tests/instances.rs` (one assertion, as ruling 2); cad-mcp `answer.rs`; `Cargo.lock`; `public-api/budgets.txt`, `cad-board.txt`, `cad-lower.txt`, `cad-vocab.txt` |
| receipt | `receipts/inbox/cad-asm-001b.md` |

## Tests

- **Gate:** `scripts/check-all.sh` green at every step commit. That is fmt, clippy `-D warnings` with the rule-7 lints on from step 3, tests in debug and release, and the ratchet.
- **Counts:** 509 passed and 3 ignored at `61646ff`; 513 passed and 3 ignored at `a9b607c`, in each of debug and release. The four new tests are the three pack tests and one stdio test.
- **Ratchet:** `public-api: … fns within budget (cad-board 237/237 cad-engine 32/32 cad-freecad 16/16 cad-lower 5/5 cad-mcp 10/10 cad-vocab 61/61)`.
- **Conformance** (`scripts/conformance.sh`): 11 examples, **0 facts differ** from 1.1.4. With `--repeat 3`, 11 examples × 3 builds in 15.2 s, **byte-stable: yes**. FREECAD_NEXT is not set.
- **Appendices:** `euler-catalogue.py --check` says Appendix B is current, and `substrate-map.py --check` says Appendix A is current.
- **Fuzz** (600 s, seed `0x5eedcad00007`, release): 22,728,872 inputs (37,881/s); **0 panics**, 0 hangs, 0 diagnostics outside the source; 1,699,961 clean and 21,028,911 with a diagnostic, over 41 distinct codes (cad-ref-007 saw 36: the new ones include C0059–C0062 from the drawing and assembly words since). C0044 (a count that is not one) was hit 171 times.
- **GUI mode:** not needed and not run. Nothing in T3.1b renders, and the three GUI render tests are among the 3 ignored.

## Deviations (with reasons)

1. **`exposes` and `instance-of` are still record fields, not edges.** An `EdgeKind` for them needs layers 7 and 8 in `Layer::ALL`. The kinds test `layers_number_as_the_v_and_s_board_table_with_its_tiers` pins `Layer::ALL` at 0–6 and 9, and no assertion may change. See open question 1.
2. **The six operations are typed, not untyped.**
   - The prompt wrote `add(kind, record) -> NodeId`. Here it is `add(record) -> Result<Id, BoardError>`: the record's type names its kind, through `Node`, and the id that comes back is the kind's own (`InterfaceId`, `ViewId`, …). `iter::<H>()` is "iter over a kind". `NodeKind` is crate-private: it is the table's row tag.
   - The typed ids keep their numbering, a place among their own kind (and sketches and features their place in the history). So `RefId::from_index`, cursors and every printed id read as before.
3. **`add_view_group` and `add_section_view` stay as Board methods.** A group lays out views in their places about its anchor, and a section takes its frame from its base view. Each is several table operations together.
4. **The tests kept their per-layer calls through gated shims.** "Every existing test unchanged" meant the methods the tests call had to stay callable from tests. They live behind `cfg(any(test, feature = "test-fixtures"))`. cad-engine and cad-lower take cad-board's `test-fixtures` as a dev-dependency. cad-vocab takes its own (a crate can dev-depend on itself, so its own integration tests see it).
5. **How test code is exempt from the lints.** Workspace lints in `Cargo.toml` apply to every target. So each `lib.rs` allows them under `cfg(test)`, and each integration-test crate and example allows them in one attribute at its root. That is 36 test files touched by one attribute each, with no test body changed.
6. **Two test assertions changed, as ruling 2 requires.**
   - The emitter's fixture had a link to nothing; the link and the three lines asserting it are gone.
   - `tests/instances.rs` asserted FreeCAD's broken-link state, `Touched|Invalid`; it now asserts `pending`.

   These are the only assertion changes in the item.
7. **One behaviour change on bad input (rule 7's `Count`):** an `expose :count` that isn't a whole number from 1 up to u32::MAX is now refused with C0044. Before, it was silently cast: 2.5 became 2, and 0 became 0. `linear`/`polar` already refused one.
8. **The emitter writes one guard line, and only for a hand-built `Assembly`.** The assembly script used to index `parts[k]` and `placeholders[k]` from a link's target. `Assembly` is a public plain record, so a hand-built one can hold a dangling index, and the old code would panic. For such an index it now writes `raise LookupError('<link>: no part document k')`. FreeCAD stops, and the run reports `RunError::Incomplete`. A lowered assembly never writes it, and since ruling 2 every link has a target.
9. **The packs are served in a different order.** They come in the order sketch, feature, datum, reference, interface, assembly, drawing, so `vocabulary` lists `origin`/`at` with the sketch words, `fillet`/`chamfer` with the features, and `centre-of` with the references. The order the checker lists a hole's fills in is kept, and one test pins it: `["xy", "sketch", "pad", "part"]`. `tbd` and `part` were domain `part` and are now the assembly pack's.
10. **Board equality is a little coarser.** Each row's facts and the edge list are kept in a fixed order by kind. Before, two boards whose ProfileOf and BaseOf edges were made in a different interleaving were unequal; now they are equal. Every consumer filters edges by kind, so nothing read them in interleaved order.
11. **Two agents did part of step 3 in worktrees,** as patches I merged: one took cad-lower, cad-freecad, cad-engine and cad-mcp, and the other cad-vocab. The cad-vocab one stopped without reporting. Its tree was lint-clean, so I took its diff and checked it: the `Count` newtype as specified, the `check.rs` test module byte-identical, and the gate green. Both worktrees are removed, and you asked for `target/` to be cleaned.

## Open questions

1. **`Layer::ALL` lacks layers 7 and 8.** So `exposes` (interface → reference) and `instance-of` (instance → part) can't be typed edges without changing the kinds test's assertion. Rule that test's numbers updated, and the two edges join the table?
2. **Rule 14 records that tests read or build field by field** keep their public fields, because the item forbids changing those tests:
   - `TitleBlock` (`tests/title_block.rs` reads its fields)
   - `Move` (`tests/engine.rs`)
   - cad-engine's `SketchDof` (`tests/engine.rs` builds one)
   - cad-vocab's `Oracle` (`cad-lower/tests/lower.rs` builds one)
   - `Envelope`'s variants and `PartFile`'s fields (`tests/parts.rs` in cad-vocab and cad-engine)

   For each: add it to the rule-14 list, or allow the tests to move to the accessors? `Envelope` and `PartFile` have their validating constructors either way. They're the two with an invariant, and only opaque types would make the constructors the only way in.
3. **cad-freecad's `Frame`, `Rendered` and `Substrate` are kernel report records** (a frame read back, a render, the substrate probe). Accessors for their 13 fields would take cad-freecad from 16 to 29. Add them to the list beside `Counts` and `Shape`?
4. **`Vocab`** has six fields, all served over MCP. Accessors would take cad-vocab from 61 to 67. Add it to the list, as a served record like `QueryItem`? cad-vocab is level with step 0 rather than below it. The `ErroredSketch` and `PartFile` methods this item needed (+4) were offset only by moving test-only API behind `test-fixtures` (−4). A fifth, `Report::exposed`, is read only by tests too, but gating it leaves `Value::Interface`'s payload unread in the library, which would reshape the stack value.
5. **`NodeKind` is crate-private, and the public face of "over a NodeKind" is the typed handle.** Should `NodeKind` be public, for a T4 board core that serves CA and UBO?
