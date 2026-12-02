# cad-core-047 — T8.8, the conceptual level, first slice: the brief checked

## ID
cad-core-047 · branch `main` · slice commit `b9675f6`; this receipt is committed after it · pushed: no · parent: T8 dispatch row **T8.8** (re-scoped 2026-12-02 as the conceptual level), first slice. It answers "Rulings on cad-core-046 (2026-12-02)", all nine.

## Done
- **The brief's conceptual level, checked with no kernel, inside cad-vocab.**
  - `define` gains `:kind assembly | part | alternative | state`, with `:off` (how many) and `:envelope` (`?` allowed).
  - Three new base words: `connect`, `prefer` and `choose`. The lexicon goes from **82 to 85** words.
  - The check reports the tree, each connection `fixed` or `considered`, the design `conceptual` or with its `outline`, and the open questions (`Report::concept()`).
- **Every refusal in the prompt's list** is a C0097 at its own line, and each has a test.
- **The proa's brief as the prompt gives it** checks clean. Its report is below.
- **No stop condition was met.** `proa-brief.cad` and its five verdict tests are unchanged, no facts file moved, and nothing outside cad-vocab changed except cad-mcp's word-count asserts and the regenerated appendices.

## The new words

| Word | Signature | Gloss | Example |
| --- | --- | --- | --- |
| `connect` | `( -- )`; subject a node path; `:to node` required; `:allows movement` (`turn`, `slide`, `turn-and-slide`), `:about axis`, `:when state` optional | in a brief, join one assembly or part to another, directly: rigid unless it allows a turn, a slide or both (:allows, :about the axis); in every state, or with :when only in the state named, that state's exception; while it lies inside an alternative not chosen it is considered, and fixed otherwise | `connect proa.main-beam :to proa.ama :allows turn :about z :when folding` |
| `prefer` | `( -- )`; subject an alternative's path | in a brief, mark an alternative of an assembly as the working assumption, until one is chosen | `prefer proa.main-beam.twin` |
| `choose` | `( -- )`; subject an alternative's path; `:because text` required | in a brief, settle which alternative of an assembly the design takes, and say why: the others stay in the record, set aside | `choose proa.main-beam.twin :because "two thin beams fold under the deck"` |
| `define` (widened) | `( -- )`; subject a path; `:kind noun-kind` (now `product`, `assembly`, `part`, `alternative`, `state`), `:off count`, `:envelope envelope`, `:from side`, `:to side`, all optional | in a brief, name the product, once (:kind product); or a node of it by its full path, an assembly or a part, how many off and the box it takes (:envelope, ? where not yet known), an alternative of an assembly, or a state of the product; or a measure of it, square from a side of one part to a side of another (:from part.side :to part.side), for a limit to bound | `define proa.main-hull :kind part :envelope 8000 mm 4100 mm ?` |

- **Two new named-value types:** `node` (a full path from the product) and `movement` (`turn`, `slide`, `turn-and-slide`).
- **Lexicon count: 82 before, 85 after.** Appendix F reads "85 words". Appendix G lists the three new words at 0 uses, because the census reads the t6 and toolroom corpora only.

## The check's report on the brief above, as printed
`Report::concept()`'s `Display`, from `conceptual_brief.rs` (`cargo test … -- --nocapture`):
```
tree
  proa  product
    sailing  state
    folding  state
    folded  state
    main-hull  part, envelope 8000 mm 4100 mm ?
    ama  part, envelope ? 550 mm ?
    main-beam  assembly
      twin  alternative, preferred
        beam  assembly, 2 off
      single  alternative
        beam  assembly
connections
  fixed       proa.main-beam to proa.main-hull: rigid in every state; turn about z when folding
  fixed       proa.main-beam to proa.ama: rigid in every state; turn about z when folding
  fixed       proa.ama to proa.main-hull: rigid only when folded
design  conceptual: 2 alternatives not chosen (proa.main-beam.twin, preferred; proa.main-beam.single)
open questions
  `proa.main-hull`: its envelope's height is `?`
  `proa.ama`: its envelope's length and height are `?`
```
With `choose proa.main-beam.twin :because "two thin beams fold under the deck"` added, only these lines change:
```
      twin  alternative, chosen: "two thin beams fold under the deck"
      single  alternative, set aside
design  outline
```
**How long the check takes:** 4.0 ms for the whole brief, in a debug build: `check` plus the report, timed in the first test. All 8 tests of the file run in 0.00–0.01 s.

## What the check refuses (C0097, each at its own line)
| Refusal | Message (excerpt) |
| --- | --- |
| a path whose parent is not defined | "`proa.deck.hatch`: its parent `proa.deck` is not defined above it" |
| a path defined twice | "`proa.main-hull` is defined twice" |
| `connect` to a path not defined | "`proa.mast` is not defined above it: `connect` joins two nodes the brief defines" |
| an alternative whose parent is not an assembly | "an alternative is an assembly's: `proa.main-hull` is a part" |
| two alternatives chosen under one assembly | "`proa.main-beam` has `proa.main-beam.twin` chosen already: one alternative is chosen under an assembly" |
| more than 16 combinations not chosen | "`proa` has 27 combinations of alternatives not chosen, and at most 16 are weighed at once: choose an alternative of one assembly first" |
| `:when` naming no declared state | "`:when sailing` names no state declared above it" |
| `:when` naming an alternative | "`:when` takes a state, and `twin` is an alternative (`proa.main-beam.twin`)" |

## Files
- `crates/cad-vocab/src/pack/brief.rs`: the new statements; `Concept`, `Connection`, `Holding` and `Standing`; the refusals; the 16-combination bound. `statements`, `as_brief`, `brief` and `resolve_brief` are adapted.
- `crates/cad-vocab/src/pack/brief.dsl`: `define` widened, and `connect`, `prefer` and `choose` added.
- `crates/cad-vocab/src/types.rs`: `noun-kind` widened; `Ty::Node` and `Ty::Movement` added.
- `crates/cad-vocab/src/lexicon.rs`: three ops, and the base list (85). The binding test lists the three words as binding nothing on the board.
- `crates/cad-vocab/src/check.rs`:
  - `Report::concept()`, and the machine's `concept`;
  - the new types in the named-value arms;
  - `connect`, `prefer` and `choose` refused whole in a design, as `define` and `limit` are.
- `crates/cad-vocab/src/lib.rs` and `src/pack.rs`: the re-exports; pack counts 85.
- `crates/cad-vocab/tests/conceptual_brief.rs`: **new**, 8 tests, the brief held in the test.
- `crates/cad-vocab/tests/conceptual_entry.rs`: the first test's expectation rewritten (below).
- `crates/cad-mcp/tests/stdio.rs`: the word counts, 82 → 85 and 83 → 86.
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendices F and G, regenerated by their scripts only.
- `public-api/cad-vocab.txt` and `public-api/budgets.txt`: +9 functions, budget 88 → 97 with its reason. The `api::brief` cluster now has 6 names.
- `receipts/inbox/cad-core-047.md`: this receipt.

## Tests
- **Slice 1 (the fixture first):** red observed as a compile failure, because `api::brief::{Concept, Holding, Standing}` and `Report::concept` did not exist. It landed with slice 2 in `b9675f6`, green: 8 passed.
- **`conceptual_entry.rs`** (still `#[ignore]`, as the entry committed it): `--ignored` 2 passed.
  - Rewritten: `define proa.main-beam :kind assembly` now checks clean and stands in the tree.
  - Unchanged: the limit on a node's envelope is still "no path", and the measure from a node nobody drew is still "no part of this design". Mapping the tree onto a drawn design is a later slice.
  - `two_alternatives_and_a_state_are_one_axis` is unchanged, because `variant` is untouched.
- **check-step** (`--paths`, the touched paths, `brief_words.rs` and `proa_brief.rs`): **green, 45 s.**
  - Stages: fmt 1, clippy 4, ratchet 7, impact map 1, crate cad-mcp 25, cad-freecad rule8 7.
  - Its first run failed honestly on clippy: a collapsible `if`, and a `shadow_unrelated`. Both were fixed.
- **The plan ran no cad-vocab stage,** so I ran these myself in the gate's profile (`test-release`):
  - cad-vocab whole: 32 test binaries, all ok (15 s);
  - `brief_words.rs` by name: 10 passed;
  - `crates/cad-engine/tests/proa_brief.rs` by name: 5 passed. Folded width met at 2550, length met at 8000 in all three states, sailing beam not yet testable, 2549 not met by 1, and the undrawn state an open question: the verdicts have not moved.
- **check-item, once: green, 707 s.**
  - Stages: impact map 1, check-all 665, conformance 29, demos 2, substrate-map 1, lexicon-appendix 1, coverage-appendix 8, the rest 0.
  - Conformance: t6 53, toolroom 49 and proa 19 examples; **0 facts differ** in each. No facts file changed, and both appendices' `--check` passed.
  - check-all took 665 s against cad-core-046's 58 s, because the run store was cold (open question 5).

## Deviations (with reasons)
1. **Slices 1 and 2 are one commit, not two.** The fixture needs the report's types to compile, so it cannot be green alone. A red commit would fail check-step. This follows cad-core-045, which landed its slice 1 with its slice 3. The red was observed before any code was written.
2. **A number with no unit is read in two places in a brief, and only there:** `:off 2`, and `?` inside `:envelope`.
   - **Why:** the ruled brief writes them that way, and the reader refuses both as C0001 (AGENTS rule 11: literals carry units).
   - **How:** the brief's own statement reader takes them. The key `:off` names the unit, as `2 off` does. A `?` in an envelope is a length. The reader's C0001 is dropped for exactly those tokens.
   - **Also read:** `2 off` and `? mm` are read too.
   - **Unchanged:** any other bare number keeps its C0001, and the global reader is not changed.
   - Open question 1.
3. **A design's standing reads its alternatives, not only its connections.**
   - Ruling 6 says a design is `conceptual` while any connection is considered.
   - In the prompt's brief no connection lies inside an alternative, so by connections alone it would already have its outline. The prompt expects `conceptual` until `choose`.
   - So: **`conceptual` while any alternative is not chosen.** A connection inside an open alternative is `considered`, so ruling 6's case is included. Open question 2.
4. **A third holding, `set aside`,** for a connection inside an alternative another was chosen over. Ruling 6's two words do not cover it. Read literally ("considered while it belongs to an alternative not chosen"), it would keep the design conceptual forever once a sibling with connections was set aside. Open question 3.
5. **Four refusals beyond the prompt's list**, each to keep a statement from being silently ignored or guessed (Law 10):
   - a state not directly under the product, so that `:when <name>` is never ambiguous;
   - a node under a state;
   - `:off` or `:envelope` on an alternative, a state or the product;
   - a second `prefer` under one assembly, and the same pair connected twice with the same `:when`.

   Other forms are refused too: `:about` without `:allows`, a connection to a node of another kind, and `prefer` or `choose` of a non-alternative. Open question 4.
6. **Definitions are read top-down:** a parent, a connected node and a `:when` state must be defined *above* the line. The prompt's brief is written that way; the 046 proposal said the same.
7. **The concept is also reported when a design brings a brief in** (`Report::concept()` on the design's check). Nothing reads it there, and cad-engine is untouched. `resolve_brief` skips node, connect, prefer and choose lines, so a design's verdicts are only ever a limit's or a measure's.

## Open questions
1. A brief's `:off 2` and bare `?` inside `:envelope` (deviation 2): keep them as the brief's own form, or write `2 off` and `? mm` as the rest of the language does (both are already read)?
2. Standing (deviation 3): `conceptual` while any alternative is unchosen, which includes ruling 6's considered connections — is that the ruling's meaning?
3. `set aside` (deviation 4): the word, and its place as a third holding beside `fixed` and `considered`?
4. The four extra refusals (deviation 5), in particular a state only directly under the product: keep?
5. **The run store's salt covers every pack `.dsl`**, `brief.dsl` included (`scripts/gate-lib.sh`, `run_cache_salt_files`). The brief's words never reach FreeCAD, yet editing `brief.dsl` makes every FreeCAD run in check-item cold, which is why check-item took 707 s against cad-core-046's 88 s. Should `brief.dsl` leave the salt? The gate script is the owner's to change.

## Notes for a later session
- **Where the conceptual level lives:** all in `crates/cad-vocab/src/pack/brief.rs`.
  - `read_statement` reads each line and dispatches to `node`, `connection` and `choice` for the tree checks.
  - `too_many_combinations` runs once, after the whole brief.
  - `concept(drafts)` builds the report: a depth-first tree, connections grouped by unordered pair, and the alternatives' marks (open, preferred, chosen, set aside).
- **A connection is one pair of nodes.** A line with no `:when` is its every-state form; each `:when` line is that state's exception. Holding is the worst of its two ends: set aside > considered > fixed.
- **`:when` names a state by its last segment.** That is why a state must sit directly under the product.
- **Not in this slice, and not started:**
  - where a connection lands on a part;
  - the tree mapped onto a drawn design (so `limit proa.main-beam.…` is still "no path");
  - boxes and their sheet;
  - `require`.
- **`limit … :when` is unchanged:** it still names any state and is the build's to hold against variants. Only `connect`'s `:when` is checked against declared states, so `proa-brief.cad` reads as before.
- **Ruling 9's two findings** (pods as parts under the main hull; `main-hull` and `hull-body` as one thing) are the brief's, not this slice's. Nothing here maps the names.

## R/T
Open questions raised: 5 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- **Removed:** `/tmp/cad-core-047-step.log` and `/tmp/cad-core-047-item.log`, my gate logs (under 1 MB).
- **`target/` is kept** for the next session: `df -h ~` shows 479 GiB free (AGENTS cleanup 3).
- **Nothing else:** no databases were touched, and no worktrees or scratch directories were made.
