# cad-core-045 — T8.10: the brief's first words, on the proa

## ID
cad-core-045 · branch `main` · commits `f1a3b73` (slice 2), `e6edf12` (slices 1 and 3), `fa023ff` (slice 4); the receipt's own commit after them · pushed: no · parent: T8 dispatch row **T8.10** and "Rulings on cad-core-044" (all nine).

**check-item did not pass.** It failed at its first stage. `shared_facts::both_files_hold_the_same_designs` needs the FreeCAD and the Fusion facts files to hold the same designs. The new corpus file `proa/proa-brief` is in FreeCAD's record but not in Fusion's, because Fusion was not live to record it. Everything else is done. Open question 1 asks for the ruling.

## Done
- **Three base words, in a new pack `brief`** (`crates/cad-vocab/src/pack/brief.dsl`, `brief.rs`): `brief`, `define`, `limit`. Each statement is verb, subject, named values. The subject is a path, the product and then its parts. It is read after the verb as a word's name operand is (`:names true`, the 2026-10-19 convention). Nothing beyond that convention was needed (see Notes).
- **Check rules** (C0097, new): an unknown path, a size in the wrong unit, and a limit with no bound are each refused, along with the other refusals listed under Tests. 10 tests.
- **Verdicts and status** (`crates/cad-engine/src/build.rs`, `outcome.rs`):
  - Each statement is judged in each state it holds in, and the three outcomes are compared at 1e-3 mm.
  - A limit not met leaves the parts built and sets the new `Status::Breached`.
  - A `:when` that names a state the design does not draw gives "not yet testable" and an open question (a `QueryItem`) on the design. It is not an error.
  - Conformance records each verdict as a fact.
- **The proof**: `examples/proa/proa-brief.cad`, brought into `platform.cad` by one line. The fixture `crates/cad-engine/tests/proa_brief.rs` has 5 tests, red first and green with slice 3.
- **`proa_platform.rs`**: its two hand-written limit checks now read the verdicts.
  - Folded width: met at 2550.
  - Sailing lee side to the ama's outer side: not yet testable. The 4974 box arithmetic stays as the file's own stand-in until T8.8.
- **The proa corpus is recorded alone on FreeCAD 1.1.4.** 11 facts were added, none changed, and every status is the same. Fusion is not live, so that half is open.
- **No stop condition was met:**
  - No existing word's signature or meaning changed.
  - t6 has 53 examples and toolroom 49; 0 facts differ in either (each compared alone after check-item stopped).
  - None of their facts files changed.
  - The code is where the prompt said it would be.

## The words
| Word | Signature | Gloss | Example |
|---|---|---|---|
| `brief` | `( -- )`, the file after it | the statements of the brief in the file named, relative to this one, made of this design: each path checked against its parts, and each statement given a verdict on every build, in each state it holds in — met; not met, with the figure and by how much; or not yet testable, with the reason; a limit not met does not stop the build, and the design's status says it was not met | `brief "proa-brief.cad"` |
| `define` | `( -- )`, subject; optional `:kind noun-kind`, `:from side`, `:to side` | in a brief, name the product, once (:kind product); or name a measure of it, square from a side of one part to a side of another (:from part.side :to part.side), for a limit to bound | `define proa.sailing-beam :from hull-body.lee-side :to ama.outer-side` |
| `limit` | `( -- )`, subject; optional `:at-most length`, `:at-least length`, `:when state` | in a brief, bound a measure of the product at most or at least a length, in the state :when names or else in every state the design draws: the box round every instance (external-envelope.length along x, .width across y, .height up z), or a measure the brief defines | `limit proa.external-envelope.width :at-most 2550 mm :when folded` |

**Lexicon:** 79 words before, 82 after. Appendix F and Appendix G are regenerated in place.

## The verdicts, as the build reports them (platform.cad, conformance record)
| Statement | State | Verdict |
|---|---|---|
| `limit proa.external-envelope.width :at-most 2550 mm :when folded` | folded | met: 2550.000 mm, bound 2550.000 mm |
| `limit proa.external-envelope.length :at-most 8000 mm` | sailing, folding, folded | met: 8000.000 mm, bound 8000.000 mm (each of the three) |
| `define proa.sailing-beam :from hull-body.lee-side :to ama.outer-side` | sailing, folding, folded | not yet testable: `hull-body.lee-side` is a side of a placeholder, which has no place until T8.8; `ama` does not expose `outer-side` yet |
| `limit proa.sailing-beam :at-least 5000 mm :when sailing` | sailing | not yet testable: the same reason |

- The platform's status stays `partial`. Each of its three states is still `partial` with no failures.
- **The 2549 copy:** not met, 2550.000 mm against a bound of 2549.000 mm, 1.000 over. The parts built (each state `partial`, no failures) and the design's status is `breached`.

## How the product's name is stated
- The product is stated once, in the brief, as its first line, in the same shape as every other statement (verb, subject, named value): `define proa :kind product`.
- Every path afterwards starts with the product or with a part of the design.
- The check refuses:
  - a path before the product is stated;
  - the product stated twice;
  - a dotted product name.
- The product line is not a statement with a verdict. It names and measures nothing.
- `:kind` has one value, `product`, as the new named-value type `noun-kind`. Further kinds can come with later verbs (for example `connect`'s nodes).

## How `:when` reads in use (it is on trial)
- **It reads aloud well:** "limit the proa's external-envelope width at most 2550 mm when folded".
- **Leaving `:when` out on a `define` was a trap I fell into myself.** A `define` with no `:when` holds in every drawn state, so `proa.sailing-beam` gets three verdicts while the limit on it gets one (sailing). My fixture first expected one verdict for the define. The rule is right and the fixture now follows it (Deviation 2). A reader may expect the limit's `:when` to narrow the define it bounds. It does not.
- **A state is read from `variant` today.** The owner's ruling of 2026-12-02 (`6e29c74`, point 5: "a state is not an alternative") says `variant` has served for both states and alternatives, to be separated at T8.8's entry. The brief's states are therefore the design's variants for now. When that separation lands, `:when` should read states only.
- **An undrawn state works as intended.** `:when aground` gives "not yet testable: no state `aground` is drawn: the design draws sailing, folding, folded", plus a query with the fill `variant :as aground`. It does not fail the build.

## Files
- **cad-vocab:**
  - new: `src/pack/brief.dsl`, `src/pack/brief.rs`, `tests/brief_words.rs`;
  - changed: `src/check.rs`, `src/lexicon.rs`, `src/pack.rs`, `src/problem.rs` (C0097), `src/types.rs` (named-value types `noun-kind`, `side`, `state`), `src/lib.rs` (`api::brief`).
- **cad-engine:**
  - new: `tests/proa_brief.rs`;
  - changed: `src/build.rs`, `src/outcome.rs` (`Status::Breached`, `Verdict`, `VerdictFacts`, `Outcome::brief`), `src/conformance.rs` (the `brief.*` facts), `src/deliver.rs`, `src/assembly.rs`, `src/lib.rs`, `examples/conformance.rs`, `tests/proa_platform.rs`, `tests/impact.toml`.
- **cad-mcp:** `src/answer.rs`, `src/demo.rs` (status `breached`); `tests/stdio.rs` (word counts 79→82, 80→83).
- **examples:** `examples/proa/proa-brief.cad` (new); `examples/proa/platform.cad` (one line: `brief "proa-brief.cad"`).
- **Public API:** `public-api/cad-vocab.txt`, `cad-engine.txt` and `budgets.txt` (cad-vocab 82→88, cad-engine 63→64).
- **Generated:** `docs/eop/EOP-VS-CAD-DSL-001_…md`, Appendices F and G only, regenerated by their scripts.
- **Conformance:** `conformance/1.1.4.proa.facts`.

## Tests
- **Slice 1** (the fixture first): red observed as a compile failure, because `Outcome::brief`, `Verdict` and `Status::Breached` did not exist. It landed with slice 3, green.
- **Slice 2:** `brief_words.rs` has 10 tests, all green. They cover:
  - the proa's statements clean, and how each is read;
  - two placeholders' sides as one reason;
  - the unknown paths (a noun, a root, an undefined measure, a part not in the design);
  - the wrong unit (an angle, a diameter);
  - no bound, and two bounds;
  - a part of two instances (Law 10);
  - the product unstated, and stated twice;
  - a statement written in a design;
  - a brief checked alone;
  - a brief not read, a second brief, and any `:when` accepted at check.
- **Slice 2 gate:** check-step green in 70 s. The first run failed honestly on three lexicon-count tests and the cad-mcp counts, which I updated.
- **Slice 3:** `proa_brief.rs`, 5 tests, green (about 6 s warm).
- **Slice 3 gate:** check-step green in 82 s. Its plan ran the whole cad-engine crate, which includes `proa_platform.rs`, `proa_fold.rs`, `proa_socket.rs` and `dog_row.rs`, passed by name.
- **Slice 4:** proa conformance compared first: 11 facts differ, all additions (the eight verdicts, plus `proa-brief` built with 0 kernel calls). It was then recorded alone, and check-step was green in 6 s.
- **check-item: FAILED** after 50 s, at check-all, in the first test stage, on `shared_facts::both_files_hold_the_same_designs` (`proa/proa-brief` is not in `fusion-2706.1.17.facts`). Its later stages did not run:
  - conformance;
  - demos;
  - appendix `--check`;
  - and the rest.
- **Run alone afterwards** to settle the stop conditions: `conformance.sh --corpus t6` gave 53 examples and 0 facts differ; `--corpus toolroom` gave 49 examples and 0 facts differ.

## Deviations (with reasons)
1. **check-item is not green, and the receipt says so.** The Fusion half of slice 4 is open, as the prompt allows. But the gate's `shared_facts` test makes that open half a red gate whenever the proa corpus gains a file. I did not:
   - hand-write Fusion facts (that would be a fabricated fact);
   - exempt the file in the test (that would be working round the gate);
   - rerun check-item.
2. **The fixture was corrected once, to the rule.** It first expected one verdict for `define proa.sailing-beam`. By the prompt's own rule (no `:when` means every state drawn) it has three. The fixture now asserts three, and 8 verdicts in all.
3. **`ama.outer-side` is not refused.** The platform's `ama` exposes no `outer-side`, and no other `.cad` may change.
   - A side not yet exposed on a **placeholder** is therefore the statement's reason (Law 12: a placeholder is incomplete by nature), not an unknown path.
   - A **made** part without the side is refused.
   - The prompt's reason (no place until T8.8) is still named first.
4. **Three named-value types were added:** `noun-kind`, `side` and `state`. They are named values only, like `axis` or `corner`, not stack value kinds. The 044 entry said the path would be "a named value's operand" without naming a type. Say if adding these needs a ruling of its own.
5. **`render` and `export` accept a `breached` design** (`deliver.rs`): a design that missed its brief is still drawn. Without this, the new status would have stopped them.
6. **The t6 and toolroom conformance comparisons were run alone,** outside the gate, because check-item stopped before its conformance stage and the stop conditions needed them.
7. **A brief file holds statements and comments only,** with no `let`s. A statement is one line.

## Open questions
1. **check-item and Fusion.** Either the owner starts Fusion's cad-transport add-in, so that a session can record the proa corpus alone on Fusion (`CAD_FUSION=1 scripts/conformance.sh --substrate fusion --record --corpus proa`) and rerun check-item; or the owner rules how `shared_facts` treats a design that makes no kernel call. Which?
2. **`define proa :kind product` as the way the product is stated:** accepted?
3. **The three named-value types** (Deviation 4): accepted without a ruling of their own?
4. **A placeholder's unexposed side as a reason, not a refusal** (Deviation 3): agreed?
5. **`Status::Breached`** ranks above Partial and below Failed. It is set on the design (the top outcome) only, not on each state's outcome, which keeps its own status. Agreed?
6. **The V&S's pack table** (owner text near "Words (79, Appendix F)") still says 79 and has no `brief` pack. It is the owner's to edit.

## Notes for a later session
- **Reading the subject.**
  - Inside a brief file, statements are read by `pack/brief.rs` (`statements`), not by `Machine::word`.
  - In a design, `define` and `limit` are refused whole (C0097), and the dotted-name refusal (C0080) is skipped for them.
  - A brief checked alone (for example as a corpus example) checks its form only, through `as_brief` in `run_all`. Its paths are checked where a design brings it in, at `finish` (`resolve_brief`).
- **Plumbing.**
  - The brief file is read beside the design through the library store (`Report::libraries`), so the engine needed no new plumbing.
  - Statements are judged in `build.rs::brief_verdicts`, after every variant is built. Each variant's own check resolves its copy of the statements.
- **Conformance keys** are `brief.<statement> @ <state>`. A statement edited in the brief appears as one fact removed and one added.
- **Appendix G counts no use** of the three words, because the coverage census reads the t6 and toolroom corpora, not the proa corpus.
- **The owner's ruling of 2026-12-02** (`6e29c74`), as it touches this item:
  - `variant` serves today for both states and alternatives;
  - `:when` reads variants;
  - when T8.8's entry separates the two, `:when` should take states only and the verdicts should be reported per alternative against the same limits.

## R/T
Open questions raised: 6 · halt: no (the gate's red is reported; no stop condition met) · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- **Removed:** `/tmp/cad-core-045` (gate logs and the slice-3 files held aside during slice 2, under 1 MB).
- **Kept:** `target/proa-brief/` (the fixture's two copied builds) stays inside `target/`.
- **`target/` is kept** for the next session: `df -h ~` shows 483 GiB free (AGENTS cleanup 3).
- **Nothing else:** no databases were touched and no worktrees were made.
