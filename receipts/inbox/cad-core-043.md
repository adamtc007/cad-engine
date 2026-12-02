# cad-core-043 — T8.9: a travel that opens a loop is a failure — HALTED

## ID
cad-core-043 · branch `main` · slice 1 commit `1cee7d6`; this receipt's own commit after it · pushed: no · parent: T8 dispatch row **T8.9 — a travel that opens a loop is a failure** and "Rulings on cad-core-042", ruling 1.

**Halted at slice 2, under two of the prompt's stop conditions:**
- **a design in a corpus now fails:** the toolroom corpus's `examples/toolroom-lathe/qsm-cassette.cad`;
- **the verification cannot be made without changing what a travel means:** in the dog row (T7.5b), a selector's travel is *meant* to carry its sleeve off the wheel its dog mate selects at the nominal. Its other selections at the travel's ends are facts of the build (`engaged_dogs`), not open loops.

Slice 2 is not committed. It is kept as `stash@{0}` ("cad-core-043 slice 2 (halted: …)").

## Done
- **Slice 1, committed (`1cee7d6`).** `crates/cad-engine/tests/loop_travel.rs` has three tests on cad-core-042's four-bar, built on the headless kernel:
  - `a_travel_that_opens_the_four_bar_fails_with_the_gap`: **red observed.** The crank's `place :travel 0 deg 30 deg` builds `Built` with `failures() == []`. It is committed `#[ignore]` with its reason.
  - `a_travel_on_a_part_in_no_loop_is_unchanged`: the crank alone on the ground; it travels and builds. Green today.
  - `a_travel_that_keeps_its_loop_closed_passes`: the crank's pin also runs in a second grounded bracket's bore. That mate closes a loop through the ground (the leadscrew's shape) and stays met about its own axis. Green today.
  - The impact map was regenerated.
  - Gate: check-step green, 15 s.
- **Slice 2, written and then halted (in the stash, not committed):**
  - In `crates/cad-engine/src/assembly.rs`, at each end of every travel, the swept board's loop mates (`redundant_mates`, each `verify`) are checked before that end is built, as at rest (C0070).
  - An Inconsistent mate becomes `Failure::LoopOpen { mate, instance, at, gap }`. That end is not sent to the kernel. After every travel's ends are read, the build fails with all the open loops.
  - The rest of the slice:
    - the new variant in `outcome.rs`;
    - its arms in `rehearse.rs`, `cad-mcp/src/answer.rs` (`"loop_open"`) and `tests/profile_census.rs`;
    - the 1b expectation rewritten in `four_bar_entry.rs`;
    - the fixture un-ignored;
    - the cad-engine API baseline +5 lines (one variant, four fields; no function, so the budget is unchanged).
  - With this, `loop_travel` (3/3) and `four_bar_entry --ignored` were green, and so were proa_fold (4), proa_platform (9) and proa_socket (3).
  - **dog_row went red, and so did the toolroom corpus's cassette** (see Deviations).

## The diagnostic (as built in the stash)
No C-code. The C-codes are check problems in cad-vocab, which this item was not to touch, and this is not refused at check. It is a build failure, `Failure::LoopOpen`. MCP reports it as kind `loop_open`, with the mate as its feature.

On the four-bar it reads:
```
LoopOpen { mate: "loop-pin", instance: "crank-1", at: "30 deg", gap: "the two axes are 129.410 mm apart" }
```
The `gap` is `verify`'s own text, the same text C0070 states at rest.

## Files
- Committed: `crates/cad-engine/tests/loop_travel.rs` (new), `crates/cad-engine/tests/impact.toml` (regenerated).
- In `stash@{0}` only: `crates/cad-engine/src/{assembly,outcome,rehearse}.rs`, `crates/cad-mcp/src/answer.rs`, `crates/cad-engine/tests/{four_bar_entry,loop_travel,profile_census}.rs`, `public-api/cad-engine.txt`.
- **`crates/cad-board/src/solve.rs` is untouched.** The check reads the existing public `swept`, `redundant_mates` and `verify`, so `swept` still means what it meant and cad-board's surface did not grow.
- No `.cad` file, pack or cad-vocab file was touched. No facts file changed (nothing was recorded).

## Tests
- Slice 1: `scripts/check-step.sh --paths crates/cad-engine/tests/loop_travel.rs crates/cad-engine/tests/impact.toml`: **green, 15 s.**
- Slice 2: `scripts/check-step.sh` on the slice's paths plus dog_row.rs, proa_fold.rs, proa_socket.rs and proa_platform.rs: **red, 94 s.** The stages were fmt 1, clippy 0, ratchet 4, impact map 0, crate cad-engine 89 FAILED.
  - `dog_row::a_sleeve_engaged_with_a_loose_wheel_turns_the_shaft_with_the_wheel`:
    `[LoopOpen { mate: "selected", instance: "sleeve-1", at: "40 mm", gap: "the two dog rings are 14.000 mm apart: the sleeve does not stand where they engage" }]`
- Run by hand to measure the extent (slice 2 applied):
  - `toolroom` filtered to `cassette`: **4 of 5 failed**. Every test that builds `qsm-cassette.cad` fails with:
    ```
    LoopOpen { mate: "fine-selected",   instance: "fine-selector",   at: "18 mm", gap: "the two dog rings are 14.000 mm apart: …" }
    LoopOpen { mate: "fine-selected",   instance: "fine-selector",   at: "44 mm", gap: "… 12.000 mm apart: …" }
    LoopOpen { mate: "coarse-selected", instance: "coarse-selector", at: "-1 mm", gap: "… 3.000 mm apart: …" }
    LoopOpen { mate: "coarse-selected", instance: "coarse-selector", at: "14 mm", gap: "… 12.000 mm apart: …" }
    ```
  - proa_fold, proa_platform, proa_socket: green, 4/9/3. The proa's travels (`socket.cad`, `fold-joint.cad`) keep their loops.
- **check-item was not run.** The item halted before its receipt gate.

**Cost on the toolroom corpus, as far as measured:**
- The verification reads only the board, so it adds **no kernel calls.** A travel end found open is *not* built, so it takes calls away. On `qsm-cassette.cad` those are the 4 selector ends above. Its forks' ends (`fine-fork`, `coarse-fork`) were built as before.
- Its CPU cost is one `redundant_mates` plus one `verify` per loop mate per end, on a cloned board. That is below the resolution of the test timings.
- A whole-corpus figure, needing check-item or conformance, was not taken because the item halted.

## Deviations (with reasons)
1. **Halted at slice 2** under the stop conditions above. No workaround was attempted.
   - The obvious one is to exempt dog-engagement mates (`mate.dog().is_some()`) from the travel-end check. That decides which loop mates a travel may release, which is a ruling, not a session's call.
   - The slice is kept in the stash so it does not break the gate on `main`.
2. **The fix lives in cad-engine only.** The prompt's WHERE named `solve.rs` for the verification and `swept`. Both are read, unchanged, through their existing public API. This is said in case the ruling wanted the check inside `swept` itself, which would change its signature or meaning.
3. **`tests/profile_census.rs` is touched** (one match arm, in the stash). It is outside the prompt's list, but an exhaustive match over `Failure` would not compile without it.

## Open questions
1. **Is a dog mate a loop mate at a travel's end?**
   - In the dog row (T7.5b; `qsm-cassette.cad` lines 9–10 and 84–85; `dog_row.rs`), the mate `fine-selected` states the selection *at the nominal*.
   - The selector's travel is the throw that leaves that wheel and engages the others. At its ends it is "a fact of the build", read by `engaged_dogs`, never an open loop.
   - **Recommendation:** rule that an engagement mate (dog) is verified at rest only. At a travel's ends, what it engages is reported (as today) and not verified. Every other loop mate (axis, face, holes, cone, mesh) is verified at the ends, as T8.9 says.
   - With that, the stash needs one filter in `open_loops`, and the toolroom and dog-row designs should build as before. That is unproven until the item resumes.
2. **Should a travel's open end still be built?** The stash skips the kernel at an open end and fails the build. The alternative is to build it, report its interference as well and then fail. That costs kernel calls only on failing designs. The stash's choice is the cheaper one.
3. **The from-end at 18 mm of the fine selector is open as well as its far end,** because its nominal (72 mm, placed by `:at`) is at neither end. Under question 1's ruling this does not matter. Without it, a "from" end differing from the nominal is a second way a dog row opens.

## Cleanup
Nothing to clean beyond scratch under this repo's `target/` (`target/loop-travel/`, the check-step log). `df -h ~` shows 486 GiB free, so `target/` is kept for the next session (AGENTS cleanup 3). No databases were touched.
