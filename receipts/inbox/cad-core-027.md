## ID

cad-core-027 — **T7.3, the common holder, Huron articulation, powered carrier** (EOP-DISPATCH-CAD-T7 v0.1, the T7.3 row with its step 0; "Rulings on cad-core-026").
- Branch `main`, from `139de24`. Not pushed, signed or tagged. Fusion is parked.
- **Step 0 is done (four commits). Steps 1–6 are not started: the 20-minute STOP rule.** Step 0(a) and step 0(d) each ran past their box (deviations 1 and 2), so the session stops here for the owner's "go".
- The lexicon is 82: `variant` landed with its op. `frame-at` and `density` are not proposed yet; both belong to steps 2 and 3.
- check-item: **green on its first run, 76 s.**

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 0(a): `Op::Variant` and the pack entry | `c123b0c` | `variant` is in the assembly pack after `place`, with `Op::Variant` in the op table, in one commit. `:as` is taken by `:names true :labels true`, as the ruling says. The lexicon goes 81 → 82 and Appendix F is regenerated (82 words). **The split is now the checker's word:** the engine's split keeps each variant's own `variant` lines in that variant's text, and the checker reads them. A text holds one name; a second name, or a `variant` with no name, is refused C0092 (new). Each split variant is built by `alternative` and is not split again. The guards that read "80, 81 with `let`" now say 82. | `a_text_is_one_variant_of_its_design`: red against the old pack (`variant` unknown to the checker), green with the entry. |
| 0(a), restored | `c123b0c` | **`place`'s `:travel` slot is back.** The owner's revert `139de24` dropped the M4 slot (16a5679) along with the variant entry, though its message names only the entry. Every toolroom `:travel` line needs it. | The toolroom structure test (Z1's sweep) is green with it. |
| 0(b): lacking.cad merged | `ae03964` | lacking.cad's lets are in brief.cad as the owner's ruled guesses, beside the figures they belong to: OQ1 the tilt clamp, four M10 on Ø120 (§5.8); OQ2 Z1 300–900 (§3.2); OQ3 the quartering index, four on Ø220 (the cams are the D1-6 clamp); OQ4 the stack lets at +30. `flush-face-z` is gone, and its readers use `table-top` (380 since `0d217c6`, A12). The readers are switched (cross-slide, rotary-table, toolroom-lathe), lacking.cad is removed and the impact map is regenerated. | `the_briefs_figures_are_in_brief_cad_alone`: red, then green. No geometry moved: every toolroom kernel build was a store hit on unchanged scripts. |
| 0(c): the made file's tbds placed | `28a4491` | The main drive is at `main-drive-x 0 0` and the rear cassette at `rear-cassette-x/y/z`, as the structure file places them. Their envelopes now come from brief.cad's lets, not literals. | Red: at the origin both hit the bed (2 497 403 and 319 149 mm³), and the drive hit the headstock (2 301 381 mm³). Green: neither interferes with anything; the drive touches the bed's end and the headstock. |
| 0(d): the qsm-cassette's two states | `dd4358b` | Reproduced and **recorded as an Appendix A trap with a Law 8 row**, not fixed (finding 1). | The reproduction is the evidence; see below. |
| Record | `f259c4d` | T6 moved nothing. Toolroom moved only where step 0 said it would: `lacking` lost its 3 facts, and toolroom-lathe-made changed 12 facts (10 now: the bbox, the two instances' boxes, the Assembly Document.xml, and the interferences, two now clear by bounds and two touching). qsm-cassette is in its usual state. | — |

## Files

- `crates/cad-vocab/src/pack/assembly.dsl`: the `variant` entry, and `place`'s `:travel` restored.
- `crates/cad-vocab/src/{lexicon.rs, check.rs, problem.rs, pack.rs}`: `Op::Variant`, the checker's `variant` (C0092) and the 82-word guards.
- `crates/cad-vocab/tests/mates.rs`; `crates/cad-mcp/tests/stdio.rs` (82 words, 83 with a file's definitions; the assembly pack's list).
- `crates/cad-engine/src/{variant.rs, build.rs}`: the split keeps a variant's own lines, and `alternative` builds one variant.
- `crates/cad-engine/tests/{toolroom.rs, impact.toml}`.
- `examples/toolroom-lathe/`:
  - `brief.cad`: the merge the ruling authorises, the only edit;
  - `cross-slide.cad`, `rotary-table.cad`, `toolroom-lathe.cad`, `toolroom-lathe-made.cad`;
  - `lacking.cad` removed;
  - `PROPOSED-variant.dsl`: marked landed, with the entry as it landed.
- `docs/eop/EOP-VS-…md`: Appendix F regenerated (0a), and the Appendix A trap and Law 8 row (0d), both as the ruling directs.
- `public-api/cad-vocab.txt`: `ProblemKind::Variants`.
- `conformance/1.1.4.toolroom.facts`.

## Tests

- New:
  - `a_text_is_one_variant_of_its_design` (cad-vocab);
  - `the_briefs_figures_are_in_brief_cad_alone` (toolroom);
  - the made test's check that nothing collides with the tbd drive or cassette (`the_made_assemblys_holders_locate_on_the_tables_pins`);
  - the variant split's unit test, rewritten (each variant keeps its own `variant` lines).
- check-step was green before each commit.
- check-item: green, 76 s, first run. Conformance found 0 facts differing in T6 (48 examples) and in toolroom (22).

## The word proposals as landed

`variant` (assembly pack; ruled on cad-core-026 OQ5):

```
(word variant
  :inputs []
  :outputs []
  :names true
  :labels true
  :op variant
  :gloss "a named alternative of the design: …the bill named by the variant"
  :example "variant :as direct-mount")
```

- Freedoms: none. It makes nothing on the board.
- **There is no `:binds`.** ce79484 carried `:binds variant`, which needs a `Word::Variant` and a board contract in cad-board. Like `library` and `let`, `variant` makes nothing, so no board word's contract decides it (deviation 3).

`frame-at` and `density` are not proposed yet; they belong to steps 2 and 3.

## Exit facts of standing ruling 5

- **Packs:**
  - `git diff 139de24 -- 'crates/cad-vocab/src/pack/*.dsl'` adds the one `(word variant …)` entry, as ruled. It also restores `place`'s optional `:travel`, the M4 slot already ruled.
  - Measured from T6's exit, the pack diff is the owner's `let`, `variant` and `:travel`: new words and one new optional slot, with no existing signature changed.
- **T6 `.cad` files:** none edited.
- **T6 facts:** none moved (`1.1.4.facts` was unchanged by the record).

## Rows, checks and Law 8

- **New check: C0092**, a text naming two variants or a nameless one. It is covered by `a_text_is_one_variant_of_its_design`. No Law 8 row retires with it; the alternatives row was retired at cad-core-026.
- **New Law 8 row (0d):** a turned profile's taper meeting the next line can store its document in either of two byte states under load (Appendix A). Its covering evidence is the reproduction below; it is not a test, because a test cannot force the state.
- **Not yet proposed:** the dispatch's blind-socket row says refuse-or-warn when a section ends on a face "is T7.3's to propose". It belongs with step 1 or later and is on the entry list.

## The qsm-cassette's two states (step 0d evidence)

- **Reproduction with `scripts/conformance.sh --repeat 3 --corpus toolroom`:** byte-stable, 22 examples × 3 builds in one process, 132.9 s.
- **On a quiet machine:** six fresh-process builds of qsm-cassette and two whole-corpus compares were all in the recorded state (13e362…; raw `cassette.Shape.brp` dcd5a4…).
- **Under load (fourteen busy cores):**
  - 1 of 6 builds took the other state (raw 226391…; 6 facts differ, all `fcstd.*`);
  - with `OMP_NUM_THREADS=1`, 2 of 18 did, so OpenMP is not the cause.
- **Where the two states differ:**
  - The emitted sketch is exact and is the same bytes in both states: `LineSegment(V(-30,36.25),V(0,40))`, with the next line starting exactly at `V(0,40)`.
  - The solved profile the document stores differs at one point, the taper's end where it meets the cassette face's start: x = 9e-16 in the usual state, 0 in the other.
  - The revolve's surfaces, both pockets and the document follow from that point: 15 `.FCStd` entries.
- **Likely mechanism (unproven):**
  - A slanted segment's end is rebuilt from a point and a unit direction, so it carries last-bit noise; the next segment's start is exact.
  - For the coincident point, the sketcher keeps one of the two values by an order the run does not fix.
  - The emitter cannot fix this without logic in transport (Law 3).

## Deviations (with reasons)

1. **Step 0(a) ran past its box.**
   - My first form of the split kept the `variant` line in each variant's text and then re-split that text inside `design`, so it recursed without end. The first gate's toolroom structure test spun until I stopped it (the gate was killed by hand).
   - Fixed by `alternative`. The gate then failed once more on cad-mcp's word counts (82 → 83 with a file's definitions; the pack list).
2. **Step 0(d) ran past its box** while reproducing under load, which took about 30 builds. Under the STOP rule, steps 1–6 are not started.
3. **No `:binds` on `variant`,** as the proposals section explains. The ruling names `:names`/`:labels` and does not name `:binds`.
4. **`place :travel` restored** in the 0(a) commit. The revert that dropped it is the owner's; without the slot, every toolroom `:travel` line is unknown and T7.2's sweep is gone.
5. **Two V&S edits.** Appendix F was regenerated by its script (0a). The Appendix A trap and Law 8 row were added (0d) because the ruling says "record it as an Appendix A trap".

## Findings (a finding does not change the plan)

1. **The qsm-cassette's revolve is two-state under load** (step 0d). It is the substrate's: the emitted script is the same bytes in both states. Until it is fixed in FreeCAD, or a ruling masks the digest, check-item under load can show `fcstd.*` differences in qsm-cassette (and in any profile with a taper meeting an exact point: the spindle's D1-3 nose, the receiver).
2. **The owner's revert `139de24` dropped `place :travel`** (above).
3. **The run store makes a no-geometry change free.** Step 0(b)'s toolroom tests ran in 0.28 s, all store hits. That is itself the proof that the merge moved no figure.

## Open questions

1. **Go for steps 1–6?** The step list stands as ruled.
2. **The qsm-cassette digest.** Leave it two-state with the trap recorded (my recommendation, given that byte stability is a law), or mask the coincident point's last bit in the comparison (a ruling)?

## T7.4 entry list (as asked; T7.3's own steps 1–6 come first)

- The cassettes (QSM Mk2, grinder large-wheel and small-tool) on the common holder standard, with their TCPs to `frame-at`.
- The gear row: nine ratios as meshing pairs, the selectors prismatic, the ER25 spindle.
- The belt sets as variants.
- The rear carriage Z2 and its two cassettes; the rear cassette is placed now (0c) but is still tbd.
- Carried from here: the refuse-or-warn row for a section ending on a face (the dispatch's "T7.3's to propose"); and `polar :from <angle>` with the C0047 message (P4, a T7.3 audit row in step 5).

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 62 |
| conformance | 10 |
| demos | 2 |
| substrate-map | 1 |
| euler-catalogue | 0 |
| lexicon-appendix | 1 |
| owner-text | 0 |
| register-test | 0 |
| **total** | **76** |

check-step per commit:
- 0(a): green in 43 s, after one hand-stopped run (deviation 1) and two failed runs (fmt; the word counts);
- 0(b): 5 s, store hits;
- 0(c): 11 s;
- 0(d): 5 s.

## Cleanup

Removed my scratch in `/tmp/t73-*`: about 10 MB, mostly the reproduction's unzipped documents and fresh run stores. The 14 load processes ended with the reproduction. `target/` is kept: 569 GB free, over the 200 GB line. No fuzz runs, no databases, no worktrees.
