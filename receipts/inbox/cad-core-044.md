# cad-core-044 — T8.10 entry: the brief's first words

## ID
cad-core-044 · branch `main` · fixture commit `3e3aef3`; the receipt's own commit after it · pushed: no · parent: T8 dispatch row **T8.10 — the brief's first words** (V&S Q13; owner, 2026-12-02: "yes") and "The order, re-ruled (2026-12-02)". This is an entry. Nothing was built to keep; no lexicon word, board code, design or V&S line was changed.

## Done
- **A form for all six statements, a to f.** Each statement is a word that names what is required and is followed by named values, verb first. Each is written once below with a worked line from the proa.
- **What today's facts already answer, measured.** One fixture, committed ignored: `crates/cad-engine/tests/brief_entry.rs` (6 tests, green with `--ignored`). Today's facts answer a limit on the whole's size outright. They answer b, c and e in part. d needs facts that are not recorded today. f needs no facts.
- **Recommendations.** Declarations, not words in the stream. Statements in a brief file brought in by a new word `brief`, not by `library`. "Not met" does not fail the build; the verdict is a recorded fact that conformance holds. The first slice is `limit` on the whole's size, with the proa's length and two width limits as its proof, swapping one of the "three width limits" for length overall.
- **No stop condition was met.** No law and no base word's meaning has to change (see "Why this is not a halt").

## The six statements: form and worked lines
One grammar runs through all six:
- **Nouns are paths, the domain then its parts.**
  - `overall.width` is the whole, in a state.
  - `hull-body.lee-side` is a part's named side, as the design exposes it.
  - `knuckle-ama` is a part.
  - In a brief file a part path resolves to that part's one instance (Q4 below).
- **The verb comes first, then its arguments, all by name.** Each verb is a `( -- )` word that puts one named requirement on the board.
- **`:in` names a state, which is a variant of the design.** Without `:in`, the statement holds in every state, and the verdict is reported per state.

The figures are `let`s of the brief file, so each figure is written once: `length-overall 8000 mm`, `deployed-width 5000 mm`, `folded-width 2550 mm`, as in the V&S's worked example.

**a. A limit on a measured size in a state.** `limit` takes one of `:at-most` or `:at-least`. What it measures is either `:of` a size noun, or `:from` one named side `:to` another.
```
limit :as within-length  :of overall.length :at-most length-overall
limit :as within-trailer :of overall.width  :at-most folded-width  :in folded
limit :as beam-reach     :from hull-body.lee-side :to ama.outer-side :at-least deployed-width :in sailing
```
- `overall.length`, `.width` and `.height` are the whole's extent in the assembly's frame: along x, across y and up z. This is the frame convention the lexicon already uses (`front-of` is −y, `left-of` is −x, z is the build axis). Both the proa and the toolroom frames follow it.
- `:from … :to` measures between two parallel planar sides, square to them.
- The proa's design has no `outer-side` on the ama today. It would need one additive line: `ama expose :kind face :as outer-side`.

**b. Two named bodies do not move on each other in a state.** The word is `fixed`, not `rigid`: the V&S keeps "rigid" for stiffness, which needs loads. It denies every freedom between the two bodies, or, with `:freedom`, only the one it names (Q13, cad-core-039: "a freedom is denied by name").
```
fixed :as halves-locked :body knuckle-ama :on knuckle-hull :in sailing
fixed :as plug-seated   :body beam-plug   :on taper-seat   :freedom along z :in seated
```

**c. One body turns on another about an axis through a stated range.**
```
turns :as ama-half-folds :body knuckle-ama :on knuckle-hull :about hinge-pin.shank :from 0 deg :to 180 deg :in folding
turns :as plug-swings    :body beam-plug   :on taper-seat   :about draw-bolt.axis  :from 0 deg :to 90 deg  :in lifted
```
- It is met when the two conditions below both hold:
  - the freedom between the two bodies is one turn about that interface's axis;
  - the design's travel covers the range.
- "At least 90°" is therefore a range the travel must cover. Only the range written is checked (Q13, cad-core-039).

**d. A distance at the end of a travel that should meet a target.** `target` takes `:nominal`. A travel's end is named by the body travelling and the end: `:with knuckle-ama :at 180 deg`.
```
target :as halves-beside :from ama-half.side :to hull-half.side :nominal beam-gap :in folding :with knuckle-ama :at 180 deg
```
- `beam-gap` is the platform's 40 mm between the halves.
- A target reports its figure and its deviation. It does not pass or fail (Taguchi's nominal-is-best, V&S "The design brief"). A tolerance that passes or fails is two limits.

**e. Nothing clashes through a motion, read at stations.** The stations are the requirement's to name, not the design's, so `place :travel` is unchanged.
```
clear :as fold-clear     :in folding :with knuckle-ama :every 30 deg
clear :as platform-clear
```
- Without `:with`, it reads at rest in each state.
- With `:with … :every`, it also reads at the travel's ends and at every station between them.

**f. A requirement the engine cannot test, recorded and reported as such.** `:needs` names what is missing from a closed set: `loads`, `stability` or `trial` (an action by a person).
```
require :as stable-folded :needs stability :in folded :text "folded, mast up and sails down: stable on a mooring and under motor"
require :as crush-first   :needs loads :text "on a board strike the cassette's crush structure yields before the hull shell"
require :as fold-afloat   :needs trial :text "the beams fold and deploy while afloat, by one person"
```

**Also in the dispatch's proof, though not in a to f: the ama on its pads.** "The ama's deck bears on both pads, folded" is a contact statement:
```
bears :as ama-on-pads :body ama :on each saddle-pad :in folded
```
`saddle-pad` has two instances, so the brief must say `each` or name one (Q4). Today's interference facts already answer it: `pad-a` and `pad-b` each touch `ama-1` and do not interfere, as `proa_platform.rs` reads.

## Question 2: what the board can answer from today's facts
These are measured by `brief_entry.rs` on `platform.cad` and `fold-joint.cad` as they build today. "Today" means the facts the build already returns, with no new kernel call.

| | Statement | Answerable today? | From which facts | What is missing |
|---|---|---|---|---|
| a | the whole's size in a state (length ≤ 8000 every state; width ≤ 2550 folded) | **Yes** | every instance's box in the assembly's frame, including a placeholder's envelope. Read: length 8000 in all three states; width 5774 sailing, 4912.555 folding, 2550 folded | only the word, the axis convention and the verdict record. An instance with no envelope has no box, so the verdict is "not yet testable" naming it (Law 12), never a guess |
| a | from a named side to a named side (lee side to the ama's outer side ≥ 5000 sailing) | **No** by the named sides. Only the box sides give 4974 | the boxes. `InstanceFacts` carries no interface places; `frames` is empty | a placeholder's face has no place (cad-core-042 1e). That is T8.8's ruling 3(a), and (b) adds the six face words reading an envelope's faces. The ama also needs an `outer-side`. Using the box sides instead would read the frame's convention as the designer's side: a guess |
| b | two bodies fixed on each other | **In part** | the nested freedom report: each body, the body it moves against nearer the ground (`None` is the ground), and its freedoms by name. The fold joint, sailing: `ama-knuckle-1` "about z, locked at 0 deg", dof 0, against the ground that `hull-knuckle-1` is grounded in | two gaps. First, the freedoms between two named bodies that are not parent and child, composed along the tree path; the report gives each body against its parent only. Second, the platform's "the ama does not swing when sailing": `ama-1` is pending through the tbd halves, and the loop's mobility is deferred (2026-12-02). That statement stays "not yet testable" |
| c | a turn about an axis through a range | **In part** | the freedom as a string ("about z") and the travel's two written ends (0°, 180°) | the freedom's axis as a located line, to compare with `hinge-pin.shank`'s axis. "about z" is in the body's parent frame, not a place |
| d | a distance at a travel's end against a target | **No** | at an end, `TravelFacts` holds what interferes, `not_swept`, the carried mass's centre, the support margin and the dog rings engaged | each instance's box (or place) at each end. The end is already built by the kernel, so this is read-back only, with no new kernel build. The named sides need T8.8, as in a |
| e | clear through a motion at stations | **In part** | interference at rest in each state and at a travel's two ends, with `envelope` marking a pair read against a placeholder's box (252 such pairs in the platform's folding state) | stations between the ends: today's tests rebuild the source with the ends stepped (`proa_fold.rs`, `proa_socket.rs`, `proa_platform.rs`). The platform's fold is no travel at all: three hand-placed states, and the loop is not moved by the board (T8.8, loop closure deferred). For the platform, e is "not yet testable" through the motion and answerable at rest |
| f | not testable | **Yes, trivially** | none needed | the word and its record |
| (g) | the ama bears on its pads | **Yes** | interference: touching and not interfering (the kernel's fact; the mate itself is pending, the ama being tbd) | the word |

**A finding from writing the fixture.** I first asserted that the folding knuckle is reported "against `hull-knuckle-1`". The facts say `None`: the ground, which `hull-knuckle-1` is grounded in. The report names the other body only when it is not the ground. So `fixed :body a :on b` has to resolve `b` to its body (the ground or a moving one) before it compares, and the fixture now asserts `None`.

## Question 3: the two surfaces side by side
The same two statements: (a) overall width at most 2550 mm folded; (b) the ama knuckle fixed on the hull knuckle when sailing.

| | Words in the stream | Declarations (recommended) |
|---|---|---|
| a | `overall.width 2550 mm at-most :in folded :as within-trailer` `( measure length -- )` | `limit :as within-trailer :of overall.width :at-most 2550 mm :in folded` `( -- )` |
| b | `knuckle-ama knuckle-hull fixed :in sailing :as halves-locked` `( instance instance -- )` | `fixed :as halves-locked :body knuckle-ama :on knuckle-hull :in sailing` `( -- )` |
| Law 11 | **Allowed.** Pure stack: typed values consumed, `:in` and `:as` per-word operands. It needs a new stack value kind, a *measure*: a length or angle whose number is read from the build, typed by unit so that `2550 mm` against an angle measure is refused at check. Adding a stack value kind has been done by ruling before ("Stack value types", extended 2026-10-20 and 2026-10-21); it is not a law change | **Allowed.** A `( -- )` word whose operands are all named values, the effect one requirement node on the board. Precedents: `variant :as`, `tbd part :as … :envelope …`. No new stack value kind: the path is a named value's operand |
| Vocabulary discipline | **Allowed.** At most two heterogeneous positional inputs (measure and length; two instances); literals carry units | **Required.** The requirement has four heterogeneous operands (what, bound, state, name), and more than two must be named |
| Reading order | argument, argument, verb. It reads like the `mate` lines beside it, but against the owner's "verb, argument, argument" | verb, argument, argument, as the owner's method asks |
| Read aloud | "overall width, 2550 mm, at most, in folded" | "limit within-trailer: overall width at most 2550 mm, folded" |

**Recommendation: declarations.**
- The owner's method puts the verb first.
- A requirement is a leaf: it consumes and produces nothing a later word uses, so the stack buys nothing.
- A brief reads as a list, one self-contained statement a line, which is also the unit the AI proposes and `vocabulary` serves.
- The discipline names the operands anyway.

The other prefix form, with the arguments positional after the verb (`at-most overall.width 2550 mm`), is not proposed. It would extend the parsing-word convention ("a word's name operand and named values follow the word", ruled 2026-10-19) beyond `let`'s name and literal. That is a Law 11 ruling, and the named form gives the same order without it.

## Question 4: where the statements live
**In a brief file, brought in by a new word `brief "brief.cad"`. Not by `library`.**
- `library`'s gloss says "the file holds definitions only". Putting statements there would change a base word's meaning, which this prompt makes a stop. A new word changes nothing that exists.
- **What `brief` brings.** It brings everything `library` does (the brief's `let`s, one figure in one place). It also brings the statements, which apply to the design that brings the file in. Its names are checked against that design at check (Law 5).
- **Part paths.** A brief names parts, not instances: the instances are the design's. A part path resolves through the design's instances under Law 10:
  - one instance: Resolved;
  - several: Ambiguous, which the check refuses unless the statement says `each` or names the instance;
  - none: `Pending`, a query: "the brief names `mast` and the design has no instance of it".
- **States.** The brief's `:in` names a state. If the design has no such variant, that statement is "not yet testable: no state `aground` is drawn". It is a query and not an error, so a brief can run ahead of its design (Law 12, "Refinement"). The proa's `aground` is exactly this today.
- **The design's own file** stays the place for what only that drawing claims, such as a test fixture's statements. The same words are allowed there, with instance paths.

## Question 5: the verdict
- **The outcomes.** Each statement, in each state it holds in, gets one of three outcomes. `target` is the exception: it reports a deviation instead.
  - **met**, with the figure (`2550.000 mm, at most 2550 mm`);
  - **not met**, with the figure, the bound and by how much (`4974.000 mm, at least 5000 mm: 26.000 short`);
  - **not yet testable**, with the reason, naming the missing fact or part. For example: `hull-body.lee-side: a placeholder's face has no place`, `ama-1 waits on the tbd halves`, `needs stability`, `no state aground is drawn`. It is never reported as met (V&S, "What can be tested").
  - **`target`** reports its figure and its deviation, signed.
- **Tolerance.** Figures are compared at the board's length tolerance, 1e-3 mm, the same as `INTERFERENCE_TOL` and `BOX_TOL` (`assembly.rs`). The proa's folded width is met at exactly 2550, so equality must pass, and an OCCT box's own tolerance must not fail it.
- **A clash with a placeholder's envelope counts as not met,** marked "against an envelope". The envelope is the part's stated bound.
- **"Not met" should not fail the build.** A build fails when it is wrong (Law 8; T8.9's `LoopOpen`). A design that misses its brief is drawn correctly and is the very thing refinement needs to see. The platform today is 26 short sailing; if that failed the build, nothing else about it would be measured.
- **Where the verdict's force comes from instead:**
  - The report carries the verdicts beside the status: `brief: 2 met, 0 not met, 1 not yet testable`.
  - Conformance records each verdict as a fact, so a change that turns met into not met is a difference the gate catches at check-item.
  - The MCP serves them as the board's questions, as refinement reads them.
- If the owner wants a limit that does fail, that is a later key on `limit`, ruled with a design that needs it.

## Question 6: the smallest first slice
**The slice: `brief`, `limit` with `:at-most` and `:at-least`, the nouns `overall.length/.width/.height`, `:from … :to` sides, and the verdict record.**
- **Brief file.** The proa gets a brief file, `examples/proa/brief.cad`, holding its §2 figures and three limits. `platform.cad` brings it in.
- **Report and conformance.** The verdicts go into the build report and conformance; the proa corpus is re-recorded.

**Are the proa's three width limits the right proof? Two of them, plus length overall.**
- **Folded width ≤ 2550: right.** It is answerable today and is met exactly at the bound, so it proves the tolerance rule.
- **Sailing lee side to ama outer side ≥ 5000: right, as the proof of "not yet testable".** Until T8.8 places a placeholder's faces, it reports `hull-body.lee-side: a placeholder's face has no place`. When T8.8 lands, the same line turns to "not met, 4974, 26 short" with no edit. The two items prove each other.
- **Ama width 0.55 m: not useful yet.** The ama is a placeholder whose box is its envelope, so the limit would only read back the `let` it was written from.
- **Length overall ≤ 8000, in every state: in its place.** It proves the no-`:in` form, reported per state, and is met in all three (8000).

**Not met is not on the proa until T8.8,** so the slice's fixtures prove it on a small design.

**The fixtures I would write first** (red first, each small, on a two-block or plate assembly unless named):
1. The check refuses:
   - an unknown path;
   - a bound whose unit is not the measure's (`limit :of overall.width :at-most 90 deg`);
   - two of `:at-most`/`:at-least`, or neither;
   - a missing `:as`.
   Each refusal carries a C-code and a span.
2. Met, not met and not yet testable on a two-block assembly with one placeholder that has no envelope: its box is missing, so the verdict names it.
3. Equality at the tolerance: a block exactly 2550 wide is met at `:at-most 2550 mm`, and at 2550.002 it is not met.
4. No `:in`: one verdict per variant. `:in` naming no variant: not yet testable, as a query.
5. Part paths: one instance Resolved; two instances refused as Ambiguous without `each`.
6. A brief file: `brief` brings its `let`s and statements; the same brief file put in `library` is refused (it holds statements, not definitions only).
7. The proa: `brief.cad` with the three limits. Built: within-length met ×3, within-trailer met, beam-reach not yet testable. Recorded in conformance.

## What would need a ruling
1. Declarations over words in the stream (Q3).
2. The verbs and their names: `limit` (`:at-most`, `:at-least`), `target` (`:nominal`), `fixed`, `turns`, `clear`, `require`, `bears`. The keys: `:of`, `:from`, `:to`, `:in`, `:with`, `:at`, `:every`, `:about`, `:freedom`, `:needs`, `:text`.
3. The whole's root noun: `overall` (as the brief reads, "overall width") or the product's own name. The axis convention: length x, width y, height z in the assembly frame.
4. A new word `brief`, since `library` stays definitions only. A brief's states matched to the design's variants, a missing one a query. Part paths resolved under Law 10, with `each`.
5. The verdict: three outcomes, `target` reporting a deviation, "not met" not failing the build, verdicts recorded by conformance, the tolerance at 1e-3 mm, an envelope clash counting.
6. No `:in` meaning every state.
7. `:needs` as a closed set (`loads`, `stability`, `trial`).
8. Stations named on `clear`, not on `place :travel`.
9. `:from … :to` defined only between parallel planar sides; any other pair reports not yet testable, with the reason.

## Why this is not a halt
- **No law changes.** Declarations are named-value words (Law 11). Verdicts are read back from facts (Laws 6 and 14). Unknowns stay unknowns (Law 12). Part paths go through Law 10. Nothing reaches the kernel's layer (Law 13).
- **No base word's meaning changes.** `library` is left as it is, and that is why `brief` is proposed. `variant` is only named by `:in`. `place :travel` is unchanged, because stations live on `clear`.
- **Changes that do need a ruling but are not law changes:**
  - The streamed surface would need a new stack value kind. That is a ruling of the kind made before, and it is not recommended.
  - Positional prefix arguments would need a Law 11 ruling. They are not proposed.

## What makes this more than one item
The six statements do not land together. Proposed:
- **T8.10 slice 1** (above): `brief`, `limit`, the whole's nouns, and the verdict.
- **T8.10b:**
  - `fixed`, `turns` and `bears`, with `require` added;
  - the freedom report gives the freedoms between any two named bodies, composed along the tree path;
  - a freedom's axis becomes a located line (`turns :about`).
- **T8.10c:**
  - `target` and `clear :every`;
  - each instance's box at each travel end (read-back, no kernel build);
  - stations, which cost one kernel build each.
- **After T8.8:** `:from … :to` between a placeholder's named sides. The proa's beam-reach then turns to "not met, 26 short".
- **Not reachable by this tranche's order:** the proa's "the ama does not swing when sailing" and "the fold swept clear" through the motion need the loop's mobility and its closure. Both are deferred or candidate (2026-12-02), so these statements are written and stay "not yet testable", which is the honest answer.

## Files
- `crates/cad-engine/tests/brief_entry.rs`: new, 6 tests, all `#[ignore]`. It destructures `InstanceFacts` and `TravelFacts` whole, so a field added to either breaks it at compile time, on purpose. The item that adds the field rewrites it.
- `crates/cad-engine/tests/impact.toml`: regenerated (`scripts/impact.py`), because check-step refuses a stale map.
- `receipts/inbox/cad-core-044.md`: this receipt.

## Tests
- `cargo test --release -p cad-engine --test brief_entry -- --ignored`: **6 passed**, about 5 s warm.
  - The first run had 2 failures: the knuckle "against hull-knuckle-1" assertion, which is the finding in Question 2. Both were fixed to assert `None`, the ground.
- `scripts/check-step.sh`: **green, 13 s.**
  - Stages: fmt 0, clippy 1, ratchet 3, impact map 1, cad-engine 1 file 4, cad-freecad 1 file 4.
  - Its first two runs failed honestly: once on fmt, once on the stale impact map.
- `scripts/check-item.sh`, once: **green, 125 s.**
  - Stages: impact map 0, check-all 93, conformance 27, demos 2, substrate-map 1, euler-catalogue 0, lexicon-appendix 1, coverage-appendix 0, fusion-appendix 0, owner-text 0, register-test 1.
  - Conformance: t6 53 examples, toolroom 49 and proa 18, **0 facts differ** in each. No facts file changed.
  - `brief_entry` ran in check-all with its 6 tests ignored, as committed.

## Deviations (with reasons)
1. **I read more than the prompt's list.** Question 2 asks what the board's facts hold, and that is in the code. Beyond the named documents I read:
   - the fact records in `crates/cad-engine/src/outcome.rs` and `FreedomFacts` in `crates/cad-board/src/assembly.rs`;
   - the lexicon (V&S Appendix F), "Architectural laws", "Vocabulary discipline" and "Stack value types";
   - `examples/proa/platform.cad`, `fold-joint.cad`, `socket.cad` and `platform-sizes.cad`;
   - `proa_fold.rs` and `proa_socket.rs`;
   - the dispatch's earlier rows, and the receipt cad-core-042 for its form.
2. **`impact.toml` was committed with the fixture.** The gate requires it.
3. **The fixture reads the platform and the fold joint, not the socket.** The fold joint already shows every fact kind the socket would show (a freedom by name, a travel's two ends).

## Open questions
1. Declarations or words in the stream (recommended: declarations)?
2. The verb and key names in "What would need a ruling" 2, and the root `overall` with the x/y/z axis convention?
3. A new word `brief`, with part paths under Law 10 and the brief's states matched to the design's variants?
4. "Not met" does not fail the build; verdicts are conformance facts; tolerance 1e-3 mm. Agreed?
5. The first slice and its proof: length overall plus the two width limits, the sailing limit "not yet testable" until T8.8?
6. The split into T8.10, T8.10b and T8.10c, and whether T8.10c's stations go before or after T8.8?

## R/T
Open questions raised: 6 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- Removed: the fixture's build output, `target/brief-entry/` (two builds, the platform and the fold joint, under 1 MB), and the check-item log in `/tmp`.
- `df -h ~` shows about 486 GiB free, so `target/` is kept for the next session (AGENTS cleanup 3).
- No databases were touched. No worktrees were made.
