# Receipt: cad-core-110 — `:allows` rewritten as a joint's freedoms: the rule, the engine's own briefs, the frozen briefs (build); halted at S3

## ID

- **Prompt:** cad-core-110. **Branch:** main.
- **Commits:** S1 605463c; this receipt is the commit after it.
- **Pushed: no.** The item halted at S3, and rule 19 does not push a halted item.
- **A commit not mine lies under mine:** 79b5c96 ("the proa's V&S audited"), committed to main during the item. It is the parent of 605463c; origin/main is 3c81645. The push is the ruler's.
- **Parent:** T9, dispatch `EOP-DISPATCH-CAD-T9_v0.1.md`, the item serves:
  - "T9's definition of done, and the order of work", the `:allows` refactor planned, parts (a) to (c);
  - the owner's answers of 21:35, 2 and 4;
  - the rulings on cad-core-101, open question 1;
  - the rulings on cad-core-109, open question 3.
- **Halt.** S3 met a stop condition: in a rewritten engine brief, verdicts that are not about movement change.
  - In brief_domain's RAFT, the domain comparison changes: `1 departs` becomes `nothing departs`, and the stage changes.
  - In conceptual_brief's LOCKED, a requirement changes: `:locked-to` goes from not met to met when folding.
  - Both readings are given below.
  - S1 is built and committed. S2 was not needed by S3 and is not built. S3, S4 and S5 are not done: S3 and S4 are measured only, nothing committed.
- **Which build has it:** 605463c has the printer. `scripts/check-brief.sh <file> --print flat|nested` writes the rewritten form.

## Done

- **S1:** the rule as code. `--print flat|nested` writes `:allows` in the form that replaces it.
  - Each use is rewritten only where the brief so rewritten checks and lays out as before.
  - Every other use is left as written, its line and the reason named on stderr.
  - 6 tests, one or more cases of the rule each.
- **S3 halted on its stop conditions.** The frozen briefs and the owner's files were measured read-only:
  - the lathe's eight lines all map;
  - the proa's three do not (the fold joints' half turn lays the outer half on the inner).

## The rule, as stated (and as coded in `crates/cad-vocab/src/brief/rewrite.rs`)

The rule works one connection at a time. Its group is the line that makes it, its own lines and its carriers' lines.

1. **On a connection** (the line that makes it, a click's included):
   - The line takes `:freedoms 1` after its `:as`, or `:freedoms 2` for `turn-and-slide`.
   - It loses `:allows` and its `:about`.
   - A freedom is defined under it: `turn` goes about, `travel` goes along.
   - The direction is said against the part moved against, the part the connection goes to. The world's x, y and z become its length, width and height.
2. **With `:when`** (the `:allows` on a line of its own):
   - That line becomes the freedom's `define`, keeping its `:rests-on` and `:chosen`.
   - In each other state of the same parent, the freedom is held: `require <freedom> :held :when <state>`. A state it is let go in (`:released`) gets no such line.
   - Allowed in every state, nothing is held.
3. **Beside a `:turned` position line said `:when` a state:**
   - The line becomes the freedom's value there: `require <freedom> :at <angle> :when <state>`, with `:held` too where the movement is not allowed in that state.
   - Its landing goes: the value says where the part sits.
   - A box turned a quarter reads the same either way round; a turn about where the joint lands does not. So the sign taken is the one that puts every box where the old line put it, the angle as said tried first.
4. **On a joint carried by a part:**
   - The carrier lines in every state stay as written.
   - A carrier's line in a state keeps which part carries and `:when`, and loses its landing and turn. Those become the value, as in 3 (the ruling on 101's question 1).
5. **On an interface's side:**
   - The side loses `:allows`; its kind is the cause.
   - An `:about x`, `y` or `z` becomes its own part's length, width or height.
   - A movement the kind does not give is the joint's intent, and the report judges it. A taper said to turn reads "found taken: not met … a taper driven home is fixed".
6. **No limit is invented.** A movement the old form gave no limit is written with none.
7. **A use that does not map is left as written, its whole joint with it,** and named: `not rewritten: line N: <the line>: <why>`. A use does not map where:
   - the brief so rewritten would be refused;
   - any box, closure or limit's verdict in any state would differ (the first difference is named, both readings);
   - the line that makes it is said `:when`;
   - the joint is placed in a state by a landing with no turn;
   - it is said to move in two ways;
   - it is turned about another axis than it moves about;
   - the part moved against stands turned a quarter about another axis;
   - `:allows` names no axis.
8. **A brief that says no `:allows`** prints byte for byte (tested on every movement fixture).

## S1 (605463c)

- **The module.** `brief/rewrite.rs` is a front end to the printer, `pub(super)`.
- **Where it runs.**
  - `nested::flat` and `nested::nested` rewrite after expanding and before printing.
  - `Printed` gains `left`.
  - `in_flat_form` returns `(text, uses left)`.
  - `in_nested_form` appends the uses left, `not rewritten: …`, after the statements moved.
  - `check_brief --print` prints the uses left on stderr.
- **How it checks a rewrite.** Each group is planned, then checked by running the engine on the brief with it applied: the refusals, and each arrangement's boxes, closures and limits' verdicts, compared with the original's. A `:turned` line's sign is tried both ways.
- **Tests:** `crates/cad-vocab/tests/brief_rewrite.rs`, 6 tests.
  - Each case of the rule printed:
    - on a connection: turn, slide, and turn-and-slide;
    - with `:when` and `:released`;
    - beside a `:turned` line;
    - on a click;
    - a taper side said to turn;
    - carried by a part in two alternatives.
  - Each read back checks, says no `:allows`, and has the same box lines.
  - The taper is judged by the report.
  - Five uses that map to no case are left and listed, in both prints:
    - the hairpin;
    - a carrier turned in a state;
    - a landing in a state;
    - the part moved against turned;
    - the line that makes it said `:when`.
  - The nested print is of the rewritten brief.
  - No `:allows`: byte for byte.
  - Red: 4 of 6 failed against the rewrite stubbed to identity. Two were green there: the byte-for-byte test (green by design) and the nested one, which passed vacuously because the nested print writes `(allows …)` without its colon. The nested test was then tightened.

## S2: not built

- **Not needed by S3.** No use in the engine's briefs maps only with it. RIG's carrier line and FOLDS's turned lines fail with it or without it.
- **Measured on a scratch build, then reverted.** The change was to put the carried connection's ends in the alternative taken into each joint's motion, so the value moves the carrier.
- **The proa's line 70 with S2:** the inner half then turns to where line 73 puts it. But the one-piece beam turns too, "would stand at x 400..3900 y 3010..3170 where the old lines put it at x 2070..2230 y 1340..4840". A joint's value is the joint's in every alternative, and the old brief turned only the twin-jointed half.
- **RIG with S2:** the short link is turned the same way.

## S3: halted. What was measured, and the stop

### The stop

**1. `crates/cad-vocab/tests/brief_domain.rs`, RAFT** (the const at line 226; `:allows` at line 239). The same const is at `crates/cad-mcp/tests/stdio.rs` line 2176.

The design rewritten, read beside its domain `kit_v1`. The domain's float-mount is rigid.

- Was:
  ```
  design  outline
  domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
    limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
    departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
  ```
- Is:
  ```
  design  conceptual: 1 freedom no stated intent covers
  domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  ```

Two causes:

- **The domain comparison reads no freedom.** It compares `:allows`, so the departure is lost.
- **The brief now states a joint.** That switches on the check of cad-core-101 S8: the beam's seat, face on face, leaves three freedoms no intent covers. So the design no longer stands at outline, and a new open question is listed.

18 tests of `brief_domain.rs` went red in the trial.

**2. `crates/cad-vocab/tests/conceptual_brief.rs`, LOCKED** (the const at line 3237; `:allows` at line 3246). A requirement, when folding:

- Was: `not met  require rig.ama :locked-to rig.hull: free to move in this state: across `rig.socket`, which allows turn about z`
- Is: `met  require rig.ama :locked-to rig.hull: nothing between them is free to move in this state`

Once the brief states a joint, `:locked-to` reads the derivation (cad-core-101 S7). A joint whose freedom is free here but which has no means said ("not yet testable: no means said") then reads as locked. The reading is wrong, and it is about movement, but it is a requirement's verdict. See open question 2.

### S3's counts by file (measured, not committed)

The engine's `.cad` files that say `:allows` are only the two frozen briefs; they are S4's. Every other use is in test strings. Below, each fixture const was run through the printer and both reports compared, counted by kind of line ("was / is"); the timing line is left out.

| File, const (line) | Uses | Rewritten / left | Report lines differing, by kind |
| --- | --- | --- | --- |
| conceptual_brief.rs PROA (25) | 2 | 2 / 0 | connection 2/2; movement section 0/38; open question 2/0 (the plain joints' "where it lands is not said yet"); sources 1/1 |
| conceptual_brief.rs BOXES (295) | 1 | 1 / 0 | connection 1/2; movement 0/13; sources 1/1 |
| conceptual_brief.rs FOLDS (733) | 3 | 1 / 2 | connection 1/2; movement 0/22; sources 1/1. Left: line 21, `hull-sockets`: in `folded` the inner half would stand at x 397..2150 where the old lines put it at x 2050..3803. Line 24, `elbows`: the outer half would stand on the inner, y 2000..2200, where the old lines put it beside, y 2200..2400 |
| conceptual_brief.rs RIG (1293) | 1 | 0 / 1 | none. Left: in `stowed`, `rig.arm.long.root` would stand at x 350..650 y 500..700 where the old lines put it at x 500..700 y 350..650 (the carrier is not moved; S2) |
| conceptual_brief.rs LOCKED (3237) | 1 | 1 / 0 | connection 1/2; movement 0/11; sources 1/1; **a requirement's verdict 1/1 (the stop)** |
| brief_interfaces.rs DRIVE (235) | 3 | 3 / 0 | tree 2/2 (the sides' "allows turn about z" goes); connection 2/2; match 1/1 ("turn about z" becomes "by the table leaves nothing"); movement 0/4 (a bolted joint is rigid: the turn found taken, not met); sources 1/1 |
| brief_domain.rs RAFT (226) | 1 | 1 / 0 | with its domain beside it: connection 1/2; match 1/1; movement 0/11; open question 1/1; sources 1/1; **where the design stands 1/1, domain comparison 3/1 (the stop)** |
| brief_domain.rs KIT_V2 (821) | 1 | 1 / 0 | tree 1/1; match 1/1 (a domain: no movement section) |
| realise.rs SLIDES (671) | 2 | 2 / 0 | connection 2/4; movement 0/11; sources 1/1 |
| cad-mcp stdio.rs RAFT (2176) | 1 | 1 / 0 | as brief_domain's RAFT |

No box, closure or limit's verdict differs in any of them; the rule does not let one.

**Tests of the old word itself.** These uses were not to be rewritten, in my reading. They test `:allows`'s own refusals and readings, and go with the word in part (d):

- `brief_interfaces.rs`:
  - 96 and its test: the interface's movement printed;
  - 162 and 179: refusals naming `:allows`;
  - 740: the match on movement;
  - 833: a click allowing more than its sides.
- `brief_movement.rs` 278: `:allows` beside `:freedoms`, refused.
- `brief_variations.rs` 528: the old "every state" rule.
- `brief_inside.rs` 93: `:allows` with `:inside`.
- `conceptual_brief.rs` 1133, 1475, 1605 and 3606: refusals. 2765 is a refused brief, which the printer does not rewrite.
- `realise.rs` 468 and 643: "free to move … which allows".
- `brief_domain.rs` 874, 880, 915 and 962: the delta's text of KIT_V2 and RAFT.

LOCKED's tests and SLIDES's are of the old reading too (`:locked-to`, and "free to move is a state's own").

## S4: not done. The eleven lines measured

**The lathe** (`crates/cad-vocab/tests/toolroom-lathe-brief.cad`): all eight map. The printer's output is the same as cad-core-101's hand rewrite but for the freedoms' names: the rule's `turn` and `travel` against 101's `tilt`.

```diff
128c128,129
< connect toolroom-lathe.headstock.main-spindle :to toolroom-lathe.headstock :as spindle-bearings :allows turn :about x
---
> connect toolroom-lathe.headstock.main-spindle :to toolroom-lathe.headstock :as spindle-bearings :freedoms 1
> define toolroom-lathe.spindle-bearings.turn :kind freedom :about length
135c136,137
< connect toolroom-lathe.main-saddle :to toolroom-lathe.bed :as z1-axis :on top :from bottom :at 0 mm 0 mm :allows slide :about x
---
> connect toolroom-lathe.main-saddle :to toolroom-lathe.bed :as z1-axis :freedoms 1 :on top :from bottom :at 0 mm 0 mm
> define toolroom-lathe.z1-axis.travel :kind freedom :along length
141,142c143,146
< connect toolroom-lathe.rotary-cross-slide.slide :to toolroom-lathe.main-saddle :as cross-slide-ways :on top :from bottom :at 0 mm 0 mm :allows slide :about y
< connect toolroom-lathe.rotary-cross-slide.flush-table :to toolroom-lathe.rotary-cross-slide.slide :as table-bearing :on top :from bottom :at 0 mm 0 mm :allows turn :about z
---
> connect toolroom-lathe.rotary-cross-slide.slide :to toolroom-lathe.main-saddle :as cross-slide-ways :freedoms 1 :on top :from bottom :at 0 mm 0 mm
> define toolroom-lathe.cross-slide-ways.travel :kind freedom :along width
> connect toolroom-lathe.rotary-cross-slide.flush-table :to toolroom-lathe.rotary-cross-slide.slide :as table-bearing :freedoms 1 :on top :from bottom :at 0 mm 0 mm
> define toolroom-lathe.table-bearing.turn :kind freedom :about height
166,167c170,175
< connect toolroom-lathe.articulated-holder.single-tilt.output-body :to toolroom-lathe.articulated-holder.base :as tilt-joint :on right :from left :at 0 mm 20 mm
< connect toolroom-lathe.tilt-joint :allows turn :about x :when orienting
---
> connect toolroom-lathe.articulated-holder.single-tilt.output-body :to toolroom-lathe.articulated-holder.base :as tilt-joint :freedoms 1 :on right :from left :at 0 mm 20 mm
> define toolroom-lathe.tilt-joint.turn :kind freedom :about length
> require toolroom-lathe.tilt-joint.turn :held :when turning
> require toolroom-lathe.tilt-joint.turn :held :when milling
> require toolroom-lathe.tilt-joint.turn :held :when large-wheel-grinding
> require toolroom-lathe.tilt-joint.turn :held :when small-tool-grinding
172,175c180,191
< connect toolroom-lathe.articulated-holder.two-plane.intermediate-body :to toolroom-lathe.articulated-holder.base :as first-swivel :on right :from left :at 0 mm 20 mm
< connect toolroom-lathe.first-swivel :allows turn :about x :when orienting
< connect toolroom-lathe.articulated-holder.two-plane.output-body :to toolroom-lathe.articulated-holder.two-plane.intermediate-body :as second-swivel :on back :from front :at 0 mm 0 mm
< connect toolroom-lathe.second-swivel :allows turn :about y :when orienting
---
> connect toolroom-lathe.articulated-holder.two-plane.intermediate-body :to toolroom-lathe.articulated-holder.base :as first-swivel :freedoms 1 :on right :from left :at 0 mm 20 mm
> define toolroom-lathe.first-swivel.turn :kind freedom :about length
> require toolroom-lathe.first-swivel.turn :held :when turning
> require toolroom-lathe.first-swivel.turn :held :when milling
> require toolroom-lathe.first-swivel.turn :held :when large-wheel-grinding
> require toolroom-lathe.first-swivel.turn :held :when small-tool-grinding
> connect toolroom-lathe.articulated-holder.two-plane.output-body :to toolroom-lathe.articulated-holder.two-plane.intermediate-body :as second-swivel :freedoms 1 :on back :from front :at 0 mm 0 mm
> define toolroom-lathe.second-swivel.turn :kind freedom :about width
> require toolroom-lathe.second-swivel.turn :held :when turning
> require toolroom-lathe.second-swivel.turn :held :when milling
> require toolroom-lathe.second-swivel.turn :held :when large-wheel-grinding
> require toolroom-lathe.second-swivel.turn :held :when small-tool-grinding
201c217,218
< connect toolroom-lathe.rear-carriage :to toolroom-lathe.bed :as z2-axis :on top :from bottom :at 475 mm 0 mm :allows slide :about x
---
> connect toolroom-lathe.rear-carriage :to toolroom-lathe.bed :as z2-axis :freedoms 1 :on top :from bottom :at 475 mm 0 mm
> define toolroom-lathe.z2-axis.travel :kind freedom :along length
```

Its report, before against after: 684 lines after.

| Kind of line | Was | Is |
| --- | --- | --- |
| connection lines | 8 | 15 (the joint line, and an "at rest" line for each joint that lands) |
| movement section | 0 | 194 |
| open question ("`spindle-bearings`: where it lands is not said yet") | 1 | 0 |
| sources count | 1 | 1 |

No box, verdict or stage differs. This is as cad-core-101 measured it.

**The proa** (`examples/proa/proa-brief.cad`): none of its three uses maps. If S4 had run, this file would have stopped it ("a frozen brief holds a use that does not map: list it and stop at that file").

- **Line 70, `hull-side-sockets`:**
  - The rewrite says "in `folded`, `inner-half[1]` would stand at x 2070..2230 y 1340..3080 z 1150..1310 where the old lines put it at x 2070..3810 y 1340..1500 z 1150..1310".
  - The value does not move the carrier (S2).
  - With S2, the one-piece beam turns too (above).
- **Line 80, `fold-joints`:**
  - The rewrite says "in `folded`, `outer-half[1]` would stand at x 2070..3810 y 1340..1500 z 1150..1310 where the old lines put it at x 2070..3810 y 1500..1660 z 1150..1310".
  - A half turn about where the joint lands (the middle of the halves' meeting faces) lays the outer half on the inner. Line 81's hairpin puts it beside.
  - Fails with or without S2.
- **Line 86, `ama-side-sockets`:** the rewrite says "in `folded`, `proa.ama-side-sockets` would read misaligned: it says `outer-half` stands not turned on `proa.hulls.ama`, … where the old lines read does not close, by 0 mm 0 mm 50 mm".

The proa's report is unchanged: its print is its own text, byte for byte.

## For the owner's files (read on copies in /tmp, never written)

| File | Uses | Lines rewritten | Left | Report lines differing, by kind (was / is) |
| --- | --- | --- | --- | --- |
| briefs/proa.cad | 13 | 9 (the mast step, the dagger cassettes and the ama board's cassette: each click and its two sides) | 4 | connection 3/8; match 10/10; tree 6/6; movement 0/103; open question 0/2; sources 1/1; **where the design stands 1/1** (+ "2 freedoms no stated intent covers"); **domain comparison 1/2** ("2 depart" becomes "3 depart": "departs proa.rig.mast.mast-step: the domain's allows turn about z; here, rigid", the design rewritten and its domain v2 not); **a requirement 1/1** (`require proa.ama.ama :locked-to proa.main-hull.main-hull :when sailing`: met becomes not yet testable, "no means said: `proa.ama-side-shrouds` says no interface") |
| briefs/proa-20.cad | 13 | 9 (the same) | 4 | the same kinds and counts as proa.cad |
| briefs/toolroom-lathe.cad | 8 | 8 | 0 | connection 8/15; movement 0/194; open question 1/0; sources 1/1 |
| domains/proa_v1.cad | 3 | 3 (the mast step) | 0 | connection 1/1; match 1/1; tree 2/2; sources 1/1 |
| domains/proa_v2.cad | 3 | 3 (the mast step) | 0 | the same |

The lines that do not map, with their reasons:

- **proa.cad line 149, proa-20 line 98, the fold:** "the line that makes `proa.fold` is said `:when folding`: a joint is made in every state, and this one is made in that state only". Its `:turned 270 deg … :when folded` line (150; proa-20's 99) holds the only landing the fold has.
- **proa.cad lines 259, 272 and 285, proa-20 lines 208, 221 and 234, the three wing bearings** (`:allows turn :about y` in every state, `:turned 180 deg` when second-bow, `:turned ? deg` when neutral). The rewrite says "in `neutral`, `proa.fore-wing-bearings` would read not placed: where it lands is not said yet where the old lines read not placed: how far it is turned is `?`". Not placed either way: only the reason differs, a turn needing a landing to turn about.

When the design conversation applies the print, its domains and designs move together. The new departure (the mast step) is only the design being rewritten before its domain.

## Three rewritten lines, read aloud

- `connect toolroom-lathe.main-saddle :to toolroom-lathe.bed :as z1-axis :freedoms 1 :on top :from bottom :at 0 mm 0 mm`: "Connect the main saddle to the bed as the z1 axis, leaving it one freedom; it sits from its bottom on the bed's top, at the middle."
- `define toolroom-lathe.z1-axis.travel :kind freedom :along length`: "The z1 axis's travel is a freedom along the bed's length."
- `require toolroom-lathe.tilt-joint.turn :held :when turning`: "When turning, hold the tilt joint's turn."

## Files

- `crates/cad-vocab/src/brief/rewrite.rs` (new): the rule.
- `crates/cad-vocab/src/brief.rs`: `mod rewrite;`.
- `crates/cad-vocab/src/brief/nested.rs`:
  - the rewrite before the print;
  - `Printed::left`;
  - `flat` returns `Printed`;
  - `as_written` made `pub(super)`.
- `crates/cad-vocab/src/brief/print.rs`: `in_flat_form` returns `(text, left)`, and `in_nested_form` lists what is left.
- `crates/cad-vocab/examples/check_brief.rs`: the uses left are printed on stderr.
- `scripts/check-brief.sh`: the header says what the print does with `:allows`.
- `crates/cad-vocab/tests/brief_rewrite.rs` (new).
- `crates/cad-vocab/tests/nested.rs`: `in_flat_form(…).0`; the frozen-brief test (deviation 3).
- `public-api/cad-vocab.txt`: `in_flat_form`'s signature.
- `receipts/inbox/cad-core-110.md` (this).

## Tests

- **Step gate:** `scripts/check-step.sh --paths …`, the nine paths one by one: green, 158 s. Its stages: fmt 1, clippy 9, ratchet 5, impact map 1, pure 28, cad-engine 60, cad-freecad 20, cad-mcp 34.
- **Item gate:** `scripts/check-item.sh`, once, after S1, warm: **green, 177 s**.
  - check-all took 129 s.
  - Conformance took 29 s: t6 53, toolroom 49, proa 18, 0 facts differ from 1.1.4.
  - Demos, Appendices A and B, the lexicon appendix and the coverage appendix were all current.
  - 1,479 passed, 0 failed, 63 ignored (cad-core-109: 1,473; the 6 new).
- **The ratchet:** green. The surface moved by one signature; functions are 123/123.
- **Appendices F and G:** the pack is not changed, so they were not regenerated, and the item gate found them current.

## Deviations (with reasons)

1. **`in_flat_form` returns `(text, uses left)`.** The printer must say what it did not rewrite, in both forms. The baseline moved by the signature; no function was added.
2. **`in_nested_form`'s second list carries both lists:** the statements moved, and after them the uses left, each beginning `not rewritten: `. This keeps its signature; check_brief tells the two apart by the prefix.
3. **`nested.rs`'s frozen-brief test** compares a brief with its own flat print, the rewrite in both, and asks that nothing moved. The proa's three uses left are listed. Without this, the lathe, which the printer now rewrites, would no longer compare with its own text.
4. **The rule is checked by the engine, not only by its form.** A use whose rewrite would change any box, closure or limit's verdict is left, not written. This is stricter than the cases alone. It leaves, for example, the proa's wing bearings, where only the reason for "not placed" differs.
5. **The freedoms are named `turn` and `travel` by the rule.** cad-core-101's hand rewrite chose `swing` and `tilt`; a rule cannot read intent from a name.
6. **The sign of a `:turned` line's value is chosen by the boxes**, the angle as said tried first. The old form's quarter-turn box has no sign.
7. **"The part moved against stands turned" is read from the lines that place it directly.** A part inside an assembly that is placed turned is not seen; the check that boxes do not move would catch a wrong axis only where a value is set.
8. **S2 was measured on a scratch build and reverted.** It is not committed, because S3 does not need it.
9. **check-item was run on a halted item,** so that this receipt can state S1 green. No push, by rule 19.
10. **S3's and S4's results are measurements:** the test files and the frozen briefs are as they were. S5 is not done.

## Open questions

1. **The domain comparison reads no freedom.** A design rewritten against an unrewritten domain loses its departure ("nothing departs"). And a domain and its design both rewritten would compare freedoms the comparison does not read. Should the comparison read a joint's freedoms against the domain's connection before S3 rewrites RAFT and KIT_V2, or are those fixtures rewritten with their expected sections changed by ruling?
2. **`:locked-to` across a joint with no means said reads met.** In LOCKED, a socket turning when folding reads "nothing between them is free to move". The derivation says the turn is free here, not yet testable, so met contradicts it. Should `:locked-to` read not yet testable there, as the proa's ama does when sailing? This is cad-core-101 S7's `locked`.
3. **Rewriting turns on the "freedom no stated intent covers" check** (cad-core-101 S8), which changes where a design stands: RAFT goes from outline to conceptual, and proa.cad gains "2 freedoms no stated intent covers". Is that a movement line the rewrite may change, or a stop?
4. **The proa's folded state cannot be said by the rule:**
   - the fold joints' half turn about where they land lays one half on the other;
   - the sockets' quarter turn is the twin's alone, and a joint's value is every alternative's.

   How should the frozen brief's folded lines be written: a hinge landing at the halves' edge, legs, or a value per alternative?
5. **S2, a joint's value moving its carrier,** is ruled, measured and not needed by S3. Build it now, or with question 4?
6. **The tests of the old word** (listed under S3): retire them with the word in part (d), or convert them to the freedoms' readings now?
7. **Should a `?` turn, not placed both before and after but for a different reason, count as the same layout** (the owner's wing bearings)?

## R/T

7 open questions raised · halt yes (at S3) · A.12 bumps 0 · Appendix B checks 0.

## Notes for a later session (AGENTS rule 18)

- **Where the rule lives.** `brief/rewrite.rs`:
  - `rewrite` loops over the groups;
  - `plan` gives the edits for one connection, or why it is left;
  - `same_layout` is the engine's check;
  - `side` handles an interface's side.
  - It reads `Concept.arrangements` by field, since `arrangements()` is behind `test-fixtures`: a lib build without the feature fails otherwise. `cargo public-api` caught that, not the tests.
- **Measuring.** The engine's fixtures with `:allows` are consts. A Python one-liner extracting `const NAME: &str = "…";` bodies into `.cad` files, then `check_brief --print flat`, gives every S3 row above. A design's domain must sit beside it (`domains/kit_v1.cad` from the `KIT` const, and a `.git` directory in the copy).
- **The trial S3 edits** (the consts replaced by the printer's output) made 18 `brief_domain.rs` tests red. They are gone with /tmp; re-made in a minute by the same extraction.
- **The S2 change measured** was, in `boxes::arrangement` after `motions(c, state)`: for each `Moved`, take `from` and `to` from the `active` connection of the same name, which `carried(&taking)` has already put on the carrier parts.
- **A `check_brief` binary outlives a source revert** until it is rebuilt: measure only after `cargo build --example check_brief`.

## Cleanup

- `/tmp/cc110` is removed after this receipt is committed: the copies, the trial test files, the reports and the logs.
- `target/` is kept: about 429 GB free, above 200 GB.
- No database was touched, no fuzz run, no worktree made, and no other repository touched.
- The untracked `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.
