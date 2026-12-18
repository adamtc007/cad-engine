# Receipt: cad-core-111 — `:allows` rewritten: three mends, then the engine's own briefs and the frozen briefs (build); halted at S4

## ID

- **Prompt:** cad-core-111. **Branch:** main.
- **Commits:** S1 9a03f1a; S2 522e0ec; S3 d544a4b; ruling 7 f56a554; this receipt is the commit after it.
- **Pushed: no.**
  - The item halted at S4, and rule 19 does not push a halted item.
  - A commit not mine lies among mine: 4914ec5 ("V&S v0.42: a proa needs a pilot, a crew or a servo") sits between S2 and S3. The push is the ruler's.
- **Parent:** T9, dispatch `EOP-DISPATCH-CAD-T9_v0.1.md`:
  - "Rulings on cad-core-110", rulings 1 to 8;
  - "T9's definition of done, and the order of work", the `:allows` refactor planned, parts (a) to (c);
  - the owner's answers of 2026-12-16 21:35, 2 and 4.
- **Halt.** S4 met a stop condition: in a rewritten brief a verdict changes that is not in S4's list. The verdict is `realise`'s, a requirement, and it changes in `realise.rs`'s SLIDES. The lathe's frozen brief changes the same way, so S6 would stop on it too. Both readings are below.
- **Which build has it:** f56a554 has the three mends and ruling 7. `scripts/check-brief.sh <file> --print flat|nested` is as 110 built it, with these mends.
- **`:allows` is STILL READ** at the end of this item, as the prompt says: no S4 rewrite is committed, so every brief that said it still says it.

## Done

- **S1** (9a03f1a): `:locked-to` across a joint whose freedom is free in the state, with no means said, reads "not yet testable", not "met". Held, it reads as before.
- **S2** (522e0ec): the domain comparison reads freedoms (ruling 1), six tests.
- **S3** (d544a4b): a joint's value moves the part that carries it (ruling 3).
- **Ruling 7** (f56a554): not placed before and not placed after, for a different reason, is the same layout in the rewrite's check.
- **S4: measured, not applied.** The rewrites were made and tested on the engine's consts, then reverted when the stop was met (see "The stop"). S5, S6 and S7 are not done.

## The stop

The prompt's stop: "in any rewritten brief a verdict changes that is not in S4's list: a limit, a requirement other than `:locked-to` under ruling 2, a box, a closure."

**`crates/cad-vocab/tests/realise.rs`, SLIDES** (the const at line 671; `:allows` at lines 677 and 679). `realise` is a requirement, judged from a drawn design's boxes. The report `check_brief` prints has no `realise` line, so cad-core-110's measure and this item's first pass did not see it. The test `free_to_move_only_in_a_state_whose_own_movement_it_is` found it.

The design is drawn exactly at the brief's boxes. Was (the old form), against is (the printer's rewrite):

| State | Requirement | Was | Is |
| --- | --- | --- | --- |
| working | `realise m.saddle :by saddle-1` | Met(0.0) | NotYetTestable "free to move in this state: nothing engaged holds it to `m.bed`" |
| working | `realise m.arm :by arm-1` | Met(0.0) | NotYetTestable "free to move in this state: nothing engaged holds it to `m.saddle`" |
| stowed | `realise m.saddle :by saddle-1` | Met(0.0) | NotYetTestable "free to move in this state: nothing engaged holds it to `m.bed`" |
| stowed | `realise m.arm :by arm-1` | NotYetTestable "free to move in this state: across `m.pivot`, which allows turn about y" | NotYetTestable "…nothing engaged holds it to `m.saddle`" (same verdict, other reason) |

`m.bed` is Met in both. Three of the six change verdict, and a fourth changes its reason.

**Cause.** The old form said a slide allowed in every state, with a landing. realise judges the part "at the station its landing says". Once the brief states a joint, realise reads the derivation (cad-core-101 S7): a part free by the derivation and set by no value is "not yet testable". The rewrite writes no value for a freedom, because it invents none (rule 6 of the rule as stated in 110), so the slide's station is no longer said.

**The lathe's frozen brief changes the same way.** The printer's output swapped in for `crates/cad-vocab/tests/toolroom-lathe-brief.cad`, then restored: `the_lathe_s_brief_judges_what_its_slideways_carry` (`realise.rs`, line 806) reads NotYetTestable "free to move in this state: nothing engaged holds it to `toolroom-lathe.bed`" where it read Met(0.0). So S6 stops on it as well.

**Not done to work round it:** the printer was not changed to write a value (`require <freedom> :at <station>`) for an allowed slide with a landing, and SLIDES was not left out on my own account.

## S4: what was measured

Before and after: the engine's consts at HEAD, `check_brief` on each, then the printer's rewrite, then `check_brief` on that, counted line by line. Counts are lines was/is. A domain's design was measured with its domain beside it. `realise` verdicts are in the table above, not in these counts.

| File, const | Uses | Rewritten / left | Lines differing, by kind (was/is) |
| --- | --- | --- | --- |
| conceptual_brief.rs PROA | 2 | 2 / 0 | connection 2/2; movement 0/38; open question 2/0 ("where it lands is not said yet"); sources 1/1 |
| conceptual_brief.rs BOXES | 1 | 1 / 0 | connection 1/2; movement 0/13; sources 1/1 |
| conceptual_brief.rs FOLDS | 3 | 1 / 2 | connection 1/2; movement 0/22; sources 1/1. Left, line 21 and line 24: still the 110 reasons |
| conceptual_brief.rs RIG | 1 | 0 / 1 | none. Left: in `stowed`, `rig.arm.short.link` would stand at x 300..700 y 400..600 where the old lines put it at x 400..600 y 300..700 (see below) |
| conceptual_brief.rs LOCKED | 1 | 1 / 0 | connection 1/2; movement 0/12; sources 1/1; requirement 1/1 (`:locked-to` when folding: not met becomes not yet testable, ruling 2) |
| brief_interfaces.rs DRIVE | 3 | 3 / 0 | tree 2/2; connection 2/2; match 1/1 ("turn about z" becomes "by the table leaves nothing"); movement 0/4; sources 1/1 |
| brief_domain.rs RAFT (domain kit_v1 beside) | 1 | 1 / 0 | connection 1/2; match 1/1; movement 0/11; open question 0/1; sources 1/1; stands 1/1 (outline becomes conceptual: "1 freedom no stated intent covers"); domain 2/3 (the departure stays, see below) |
| brief_domain.rs KIT_V2 | 1 | 1 / 0 | tree 1/1; match 1/1 (a domain: no movement section) |
| realise.rs SLIDES | 2 | 2 / 0 | connection 2/4; movement 0/11; sources 1/1; **realise 3 of 6 verdicts (the stop)** |
| cad-mcp stdio.rs RAFT | 1 | 1 / 0 | as brief_domain's RAFT |

- **Stage counts (ruling 4).** Where a rewritten brief stands changes in RAFT only (outline to conceptual), the count being 1 freedom no stated intent covers, the beam's seat. Nothing else in the engine's consts changes stage.
- **No box, closure or limit verdict differs** in any of them.
- **The departure RAFT lost in 110 is read now.** RAFT beside `kit_v1`, rewritten: `departs raft.float-mount: the domain's leaves none; here, 1 freedom, a turn about its width`, with `its own raft.float-mount.turn`.
- **Other `:allows` in the engine's `.cad` files:** `toolroom-lathe-brief.cad` (8) and `examples/proa/proa-brief.cad` (3) are S6's.
- **RIG stays on `:allows`.** The printer still leaves it. Ruling 3 mends the carrier (tested, S3), but the old brief turned only the long arm's root in `stowed`, and a joint's value is every alternative's. RIG is the case ruling 5's "a state under that alternative" form is for.
- **Test strings with `:allows` in functions** (brief_domain's delta strings, brief_inside, brief_movement 1084, brief_variations 528, nested.rs, brief_interfaces' refusals) were not touched. S5 sorts them, and was not reached.

**The tree for S4 was reverted.** The rewrites of PROA, BOXES, FOLDS, LOCKED, DRIVE, RAFT, KIT_V2, SLIDES and stdio's RAFT were applied to the test files and the tests brought to the new reports, all but `realise.rs`. They are not committed: the stop is on S4, and a ruling on `realise` may change how every rewritten brief is written. The harness was a small script outside the repository that extracts each const, runs the printer and the checker, and counts the differing lines; it is gone with /tmp.

## Ruling 1's comparison lines, as printed, read aloud

Each is from a test in `crates/cad-vocab/tests/brief_domain.rs` (S2), a kit domain whose float mount is a hinge of one freedom.

- `departs    raft.float-mount.turn: the domain's is a turn about its width; here, a turn about its length`: "The domain's freedom turns about the beam's width; here, about its length."
- `departs    raft.float-mount: the domain's leaves 1 freedom, a turn about its width; here, none` with `left out   raft.float-mount.turn: the domain's; this design has none`: "The domain's mount leaves 1 freedom, a turn about its width; here, none. Its freedom is left out."
- `departs    raft.float-mount: the domain's leaves 1 freedom, a turn about its width; here, 2 freedoms, a turn about its width and a slide along its length` with `its own    raft.float-mount.travel`: "The domain's leaves 1; here, 2, and the slide is this design's own."
- `departs    raft.float-mount.turn: the domain's is a turn about its width 90 deg; here, a turn about its width 180 deg`: a distance both say is compared; a `?` in the domain, in the count or the distance, is the design's to give and departs in nothing.
- `departs    raft.float-mount: the movement cannot be compared until both are in one form: the domain's says `:allows`, here a joint's freedoms; print the other in the new form (`scripts/check-brief.sh <file> --print flat`)`: "The movement cannot be compared until both are in one form." It names the printer. The same line the other way about: "the domain's says a joint's freedoms, here `:allows`".

## For the owner's files (read on copies in /tmp, never written)

Measured with this item's mends in. A design was read beside its domain rewritten with it. Lines differing, by kind, was/is.

| File | Uses | Lines rewrite | Left | Report differences by kind |
| --- | --- | --- | --- | --- |
| briefs/proa.cad | 13 | 12 | 1 | tree 6/6; connection 6/6 (+ 5 "released when …" lines); match 10/10; movement 3/166; open question 6/2; sources 1/1; stands 1/1 ("2 freedoms no stated intent covers"); domain 2/2 (the counts: "27 of its 29 kinds" becomes "28 of its 30", "66 this design's own" becomes "71"; still 2 depart); requirement 1/1 |
| briefs/proa-20.cad | 13 | 12 | 1 | the same kinds and counts as proa.cad |
| briefs/toolroom-lathe.cad | 8 | 8 | 0 | connection 8/15; movement 0/194; open question 1/0; sources 1/1 |
| domains/proa_v1.cad | 3 | 3 | 0 | tree 2/2; connection 1/1; match 1/1; sources 1/1 |
| domains/proa_v2.cad | 3 | 3 | 0 | the same |

- **Left, in both designs:** line 149 of proa.cad and line 98 of proa-20.cad, the fold: "the line that makes `proa.fold` is said `:when folding`: a joint is made in every state, and this one is made in that state only". This is the same line as in 110. The three wing bearings now map in each design (ruling 7), where 110 left them. 110 gave 9 of 13.
- **The one requirement that changes** in proa.cad and proa-20.cad: `require proa.ama.ama :locked-to proa.main-hull.main-hull :when sailing` goes from met to "not yet testable: no means said: `proa.ama-side-shrouds` says no interface". This is `:locked-to` under ruling 2.
- **The wing bearings' new requirement lines** (`require proa.fore-wing-bearings.turn :at 180 deg :when second-bow` and the like, and `:at ? deg :when neutral`) read "not yet testable: nothing joins them: no means said". They are movement lines.
- **`realise` is not in these reports.** If the owner's files are drawn and `realise`d, the same change as SLIDES's would show. This was not measured on them.

## Files

- `crates/cad-vocab/src/brief/movement.rs` (S1): `locked`, `on_ways`, `found_in`, `no_means_why`, `free_in`.
- `crates/cad-vocab/src/brief/domain.rs` (S2): `Kind::Freedom`, `joint_of`, `says_allows`, `Form`, `in_two_forms`, `joint_leaves`, `going`, `freedom_departs`.
- `crates/cad-vocab/src/brief/boxes.rs` (S3): the joint's ends are the carriers taken.
- `crates/cad-vocab/src/brief/rewrite.rs` (ruling 7).
- `crates/cad-vocab/tests/brief_movement.rs` (S1, S3), `brief_domain.rs` (S2), `brief_rewrite.rs` (ruling 7, and an expectation moved by S3).
- `receipts/inbox/cad-core-111.md` (this).

## Tests

- **Step gates:** `scripts/check-step.sh --paths …`, the paths one by one, green after each commit:
  - S1 130 s;
  - S2 127 s;
  - S3 114 s;
  - ruling 7 137 s.
- **Item gate:** `scripts/check-item.sh`, once, after the last commit, warm: **green, 167 s** (check-all 124, conformance 26, demos 2, coverage appendix 10, lexicon appendix 4).
  - 1,488 passed, 0 failed, 63 ignored (110: 1,479).
  - Conformance: 0 facts differ from 1.1.4.
  - Appendices F and G current: the pack is not changed.
  - The ratchet: green. Surface and budgets unchanged; no `pub` added.
- **Red observed:**
  - S1: LOCKED's folding line read `met`.
  - S2: all six new tests failed.
  - S3: the carrier stayed put while the joint's value was set.
  - Ruling 7: the test failed against the mend stashed.
- **New tests:** S1 1, S2 6, S3 1, ruling 7 1.

## Deviations (with reasons)

1. **check-item was run on a halted item,** so that this receipt can state the three mends green. No push, by rule 19.
2. **S4 applied and reverted.** The prompt says the slices are commits, each fixture first. The rewrites were applied to find the stop (the `realise` verdicts show only in a test that draws the design) and reverted, so the tree holds nothing that is not green.
3. **`locked` reads a free no-means joint as not yet testable only where such a joint lies between the two parts.** Where none does, or the freedom is held there, the reading is as before. Held, it adds the joint to the ways, as a way that holds. This is the narrowest reading of ruling 2.
4. **The domain comparison counts a connection that is no joint, and says no `:allows`, as leaving none,** against a joint of the other side. Ruling 1 says "left out, its own" for a freedom; the count follows from "a joint's count of freedoms … compared where both say".
5. **An interface's side, one with `:allows` on one side and a joint on the other, is not compared** (the movement cannot be compared). The ruling names the connection's case; the side's was read the same way.
6. **A test of 110's** (`a_use_that_maps_to_no_case_is_left_and_listed`, the carrier turned in a state) had its expected text moved by S3: the use is still left, the figures differ.

## Open questions

1. **`realise` over a joint in the new form.** A slide allowed in every state with a landing is judged "at the station its landing says" in the old form: Met when drawn there. Rewritten, it is "free to move, set by no value": not yet testable. Should the rewrite write the station as the freedom's value (`require <freedom> :at <distance>`), so `realise` keeps its verdict? Or is "not yet testable" the movement finding, the tests moving? This decides SLIDES, the lathe's frozen brief and, it may be, the owner's files. If a value is written, every rewritten brief changes, and S4 is done again.
2. **RIG.** Ruling 3 moves the carrier, but the old brief turned only the long arm's root in `stowed`. Is RIG left on `:allows` (it is the word's test of "a value in one alternative only"), or written by hand in ruling 5's form, a state under that alternative? The printer cannot do it.
3. **The check does not compare `realise`.** `same_layout` in `rewrite.rs` reads boxes, closures and limits. It cannot see this stop. Should it read the drawn verdicts too (a design drawn at the boxes), so a use that changes one is left?

## R/T

3 open questions raised · halt yes (at S4) · A.12 bumps 0 · Appendix B checks 0.

## Notes for a later session (AGENTS rule 18)

- **Where the mends live.**
  - `movement::locked` is S1: it builds the ways with `on_ways(c, a, b, true)` (the joints included) and reads a free, means-less joint as an unknown way, a held one as a way that holds.
  - `domain.rs` S2: `kinds` gives a connection's freedoms after it as `Kind::Freedom`; `connection_departs` reads the count and says the two forms cannot be compared; `freedom_departs` compares about or along, the direction, the distance and the tilt.
  - `boxes::arrangement`: `moved` is `motions(c, state)` with each joint's ends set to the carriers taken, from `active`.
- **To measure `realise` over a rewrite,** swap the printer's output into the fixture in `realise.rs` (the const, or `tests/toolroom-lathe-brief.cad`), run `cargo test --profile test-release -p cad-vocab --test realise`, and restore. The report `check_brief` prints does not show it.
- **To measure the engine's consts,** a script that extracts each `const NAME: &str = "…";` body (unescape `\"` and `\n`), runs `check_brief` on it and on `--print flat`, then diffs the reports, gives every row above. A design needs its domain's text in `domains/kit_v1.cad` beside it (the `KIT` const) and a `.git` directory in the copy. Replace a const's body with the printer's output, `"` and `\` escaped, to apply.
- **What breaks when the rewritten consts are applied** (found, then reverted): in `brief_domain.rs`, 23 tests, all text (the departure line, `its own raft.float-mount.turn`, outline to conceptual in the lists, sources 15 to 17, the statements under section 2 from 14 to 16 and the last line 15 to 17, the delta's `here` lines, the seat's `:about height`, and "open questions: none" gone from two tests); `brief_interfaces.rs` 2; `conceptual_brief.rs` 4 (PROA's two open-question lists, LOCKED's folding line and the loop test's reason); `realise.rs` 1 (the stop); cad-mcp `stdio.rs` 3 (the same domain text).
- **`brief_domain.rs`'s `raft_with`** replaces the mount lines in RAFT. It was written against the old RAFT text; when RAFT is rewritten its target text changes (a `:freedoms 1` line, `define raft.float-mount.turn`, two `:held` lines).

## Cleanup

- `/tmp/cc111` is removed after this receipt is committed: the copies of the owner's files, the harness, the logs. Nothing was written to `briefs/` or `domains/`.
- `target/` is kept: about 437 GB free, above 200 GB.
- No database was touched, no fuzz run, no worktree made, and no other repository touched.
- The untracked `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.
