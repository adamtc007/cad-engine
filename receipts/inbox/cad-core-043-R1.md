# cad-core-043-R1 — T8.9 resumed: a travel that opens a joint is a failure

## ID
cad-core-043-R1 · branch `main` · commits `70ba880` (slice 1) and `8e6e8bd` (slice 2); this receipt's own commit after them · pushed: no · parent: T8 dispatch row **T8.9** and "Rulings on cad-core-043" (2026-12-02), rulings 1, 2, 4 and 5. It builds on cad-core-043 (fixture `1cee7d6`, halted at slice 2).

## Done
- **The stash restored cleanly.** `git stash pop` of `stash@{0}` ("cad-core-043 slice 2") brought back all 8 files with no conflict. The stash is gone.
- **Slice 1 (`70ba880`): the fixture.** A fourth test was added to `crates/cad-engine/tests/loop_travel.rs`: `a_travel_that_leaves_an_engaged_dog_builds_and_reports_what_it_engages`.
  - The setup is the dog row's frame, countershaft, two loose wheels and keyed sleeve, with their parts copied from `dog_row.rs` and the input pinion left out. The sleeve is dog-mated to wheel-a (`selected`) at 11 mm and travels from 26 mm to 40 mm.
  - It asserts that the build has no failures, that `selected` is `consistent`, and that each end reports what it engages: `sleeve-1.dogs-1`/`wheel-a.dogs` at 26 mm, `sleeve-1.dogs-2`/`wheel-b.dogs` at 40 mm.
  - **Red observed against the restored stash:** `[LoopOpen { mate: "selected", instance: "sleeve-1", at: "40 mm", gap: "the two dog rings are 14.000 mm apart: the sleeve does not stand where they engage" }]`.
  - The test is green on today's code. For the gate I set the stash's code aside, kept the four-bar test ignored, ran check-step and committed, then restored the code.
- **Slice 2 (`8e6e8bd`): the stash, plus the filter.**
  - In `open_loops` (`crates/cad-engine/src/assembly.rs`), a loop mate is checked at a travel's end only where `mate.dog()` is `None`, i.e. it is a joint. An engagement is verified at rest only, and `engaged_dogs` reports what it engages at the ends, as today. No design or mate is named.
  - An end found open is not built (ruling 2). After every travel's ends are read, the build fails with all the open joints.
  - The four-bar test in `loop_travel.rs` is un-ignored and green.
  - The 1b expectation in `four_bar_entry.rs` is rewritten: the crank's travel now fails with `LoopOpen` on `loop-pin`, 129.41 mm. The rest of that file is untouched. Its ignored test passes (`--ignored`, 1/1).
  - Carried from the stash, as accepted in ruling 4:
    - `Failure::LoopOpen` in `outcome.rs`;
    - its arms in `rehearse.rs`, `crates/cad-mcp/src/answer.rs` (kind `loop_open`, the mate as its feature) and `tests/profile_census.rs`;
    - `public-api/cad-engine.txt` +5 lines: one variant and its four fields. No function was added, so the budget is unchanged.

## The failure's text
```
LoopOpen { mate: "loop-pin", instance: "crank-1", at: "30 deg", gap: "the two axes are 129.410 mm apart" }
```
On the four-bar's `crank-travel` variant, this is the variant's only failure. The parent design carries it as `Part { name: "variant crank-travel", …, failures: [LoopOpen { … }] }`.

`gap` is `verify`'s own text, the same text C0070 states at rest. There is no C-code (ruling 4).

## Files
- `crates/cad-engine/src/assembly.rs`: `open_loops` and its call at each travel end; the swept board is computed once per end and also used for `engaged_dogs`.
- `crates/cad-engine/src/outcome.rs`: `Failure::LoopOpen`.
- `crates/cad-engine/src/rehearse.rs`, `crates/cad-mcp/src/answer.rs`, `crates/cad-engine/tests/profile_census.rs`: one arm each.
- `crates/cad-engine/tests/loop_travel.rs`: the dog test added; the four-bar test un-ignored.
- `crates/cad-engine/tests/four_bar_entry.rs`: the 1b expectation.
- `public-api/cad-engine.txt`: the new variant.
- Not touched: cad-board (`solve.rs` included), cad-vocab, the packs, any `.cad` file, any facts file.

## Tests
- **Slice 1:** `scripts/check-step.sh --paths crates/cad-engine/tests/loop_travel.rs`: **green, 18 s.** The stages were fmt 0, clippy 3, ratchet 5, impact map 0, cad-engine 5, cad-freecad 5. loop_travel was 3 passed, 1 ignored.
- **Slice 2:** `scripts/check-step.sh` on the slice's paths, with `dog_row.rs`, `proa_fold.rs`, `proa_socket.rs` and `proa_platform.rs` named: **green, 634 s.**
  - Stages: fmt 1, clippy 1, ratchet 5, impact map 0, crate cad-engine 598, crate cad-mcp 24, cad-freecad 5.
  - Because the slice touches cad-engine's source, the plan ran the whole crate, toolroom included.
  - Results: dog_row 2/2, loop_travel 4/4, proa_fold 4/4, proa_platform 9/9, proa_socket 3/3, toolroom 30/30.
- **`scripts/check-item.sh`, once: green, 121 s.**
  - Stages: impact map 0, check-all 86, conformance 27, demos 2, substrate-map 1, euler-catalogue 0, lexicon-appendix 0, coverage-appendix 5, fusion-appendix 0, owner-text 0, register-test 0.
  - Conformance: t6 53 examples, toolroom 49 and proa 18, **0 facts differ** in each. No facts file changed.

**What the check costs on the toolroom corpus, measured.** I measured with temporary instrumentation: an `Instant` around the `open_loops` call and a scratch test building every `examples/toolroom-lathe/*.cad`. Both were reverted and neither was committed.
- **49 designs; 68 travel ends checked.** They belong to saddle-1 (18), coarse-selector (14), fine-selector (14), rear-carriage-1 (12), huron-output-1 (8) and huron-swivel-1 (2).
- **The check took 1.31 ms in total, at most 36 µs at any one end.** The builds in the same run took 339 s.
- **Extra kernel calls: none.** The check reads the board only. No toolroom end is open, so none was skipped.
- Every design kept today's status, as conformance's 0 differ confirms. toolroom-lathe.cad and toolroom-lathe-made.cad are Partial, the rest Built.

## Deviations (with reasons)
1. **The filter reads `Mate::dog()`, which is in `crates/cad-board/src/mate.rs`, not `solve.rs`.** It is the mate's own kind, the one `solve.rs`'s `verify` and `engaged_dogs` branch on, read through the existing public API. cad-board is unchanged.
2. **To gate slice 1 alone,** the restored code was set aside in a temporary stash, which was restored at once after the commit. The commit contains only the fixture, and the fixture is green on the code it was committed with.
3. **The dog row's parts are copied into `loop_travel.rs` from `dog_row.rs`**, not shared through `tests/common`. Sharing would have touched a test file that is not in the prompt's list.

## Open questions
None. No stop condition was met:
- every design in the three corpora builds as before (0 differ);
- no facts file changed;
- no second kind of mate opened over a travel: the toolroom's 68 ends and the proa's travels hold every joint closed;
- the stash restored cleanly.

## The session's note on dog mates and travel loops (ruling 5), word for word
It was saved in the session's private memory during cad-core-043. It is reproduced here and removed from that store, so the repository is its only home.

```
---
name: dog-mates-and-travel-loops
description: "dog (engagement) mates close loops but a selector's travel is meant to release them; T8.9 loop check at travel ends broke qsm-cassette"
metadata:
  node_type: memory
  type: project
  originSessionId: ac5356e2-6d5d-4661-a925-d2c6a72bd04c
  modified: 2026-12-02T17:49:59.490Z
---

A dog mate (`sleeve.dogs wheel.dogs mate`) is a redundant loop mate that states the selection at the nominal only. In the dog row (T7.5b; `examples/toolroom-lathe/qsm-cassette.cad`, `tests/dog_row.rs`), the selector's travel moves the sleeve off that wheel, and `engaged_dogs` reports what it engages at the travel's ends.

cad-core-043 (2026-12-02) halted on this. Verifying every loop mate at each travel end failed qsm-cassette (fine-selected 14/12 mm, coarse-selected 3/12 mm) and dog_row. The slice-2 code is in `stash@{0}`. The receipt recommends verifying dog mates at rest only.

**Why:** any check over `redundant_mates()` on a swept board hits the dog row.
**How to apply:** before a loop-mate change lands, run dog_row and toolroom's cassette tests. Await the ruling on cad-core-043 OQ1 before resuming T8.9. Related: [[place-frames-and-dog-row]].
```

## Cleanup
- Removed: the measurement's scratch output, `target/measure-043/` (the 49 designs' build dirs), the temporary instrumentation and the scratch test.
- `df -h ~` shows about 486 GiB free, so `target/` is kept for the next session (AGENTS cleanup 3).
- No databases were touched. No worktrees were made.
