## ID
cad-core-067 — the T8 exit. Branch main; code commits 3649b1d (slice 1) and 1b38902 (slice 2); check-exit ran once, at 1b38902; this receipt is the commit after. **Pushed: no** (see Deviation 7 and OQ1). Parent: EOP-DISPATCH-CAD-T8 head table; "Rulings on cad-core-058" point 5, "Rulings on cad-core-064" points 2 and 5, "Rulings on cad-core-066" points 1 and 5.

## Done
- **Slice 1, 3649b1d — the four mends** (check-step green, 134 s):
  - **1a** `scripts/impact.py` knows `conformance/` and `substrate/`. A crate whose source compiles a file in (`include_bytes!`/`include_str!`) runs whole, with its dependents, when that file changes. A test that names the directory in a string literal runs by name. A path under either directory that nothing reads is unmapped, and unmapped runs everything, as before. Self-test cases were added. `crates/cad-engine/tests/impact.toml` was regenerated. Reach is now: `conformance/1.1.4.facts` → cad-engine `shared_facts` and `fusion_loop` by name (it was unmapped); a Fusion profile → cad-fusion whole, cad-engine `fusion_loop` and `substrate`, cad-freecad `roundtrip`; `substrate/1.1.4.json` → cad-freecad, cad-engine and cad-fusion whole.
  - **1b** `limit … :when` must name a state declared above it, as `require`'s does (ruling 5 on 066). Fixture first: `conceptual_brief.rs::a_limit_s_when_names_a_declared_state`, red before the change and green after. An undeclared state is refused with "names no state declared above it"; an alternative is refused with "`:when` takes a state, and `twin` is an alternative". **No brief in the repository broke**: `briefs/proa.cad` and `examples/proa/proa-brief.cad` declare `folded` and `sailing`, and `proa_brief.rs` declares `aground`. Only the fixtures in `brief_words.rs` used states they never declared, so they now declare them (Deviation 1).
  - **1c** `:says` may stand beside a condition on `require` (ruling 1 on 066). The words are carried on the printed line and are not read into the condition. Fixture first: `conceptual_brief.rs::says_may_stand_beside_a_condition_and_is_not_read_into`. A bare require and the same require with `:says` give the same `NotMet` ("`boat.hatch` is into `boat.deck`, by 50 mm up z"). Two conditions are still refused, and so is an empty `:says`. The old refusal row "`:says` goes with `:needs`" was removed. `brief.dsl` gained a comment line; its gloss is unchanged (Deviation 2).
  - **1d** README's paragraph "A second substrate" is restated from the record: three corpora (T6, toolroom, proa), 120 designs, FreeCAD 1.1.4 and Fusion 2707.1.23 with the same statuses on each (113 built, 5 partial, 1 breached, 1 refused), and 20,082 facts in about 750 s of builds on Fusion. On the update from 2706.1.17, all 120 designs were rebuilt and the 20,082 facts compared, none differing, before the new version was adopted.
- **Slice 2, 1b38902 — the public surface reviewed, not widened** (check-step green, 126 s). Budgets moved down only.
  - Method: every `pub fn` on the types of `api::brief` (38) and `api::outcome` (45) was narrowed to `pub(crate)` in scratch. The whole workspace was then compiled with `--all-targets --keep-going`, and every definition named in an E0624 error was restored, over three rounds. What survived was dead or used only inside its crate.
  - cad-engine: `outcome::dimensions` and `outcome::interfaces` are now `pub(crate)`. Only `build.rs` and `assembly.rs` call them, so they also leave the `api::outcome` re-export.
  - cad-vocab: `Realised::path()` had no caller anywhere, so it was deleted rather than narrowed.
  - Every other name has a user outside its crate (table below). Every type stays public, because a used public method or field reaches it.
  - **`api::brief` is not split:** a split needs a new `pub mod`, which is a new public name. The source is already split into `pack/brief/{boxes,realise,sheet}.rs`.
  - No word added or removed. No `.cad`, brief or recorded fact changed.
- **check-exit, once, Fusion live at 2707.1.23** (probed through the add-in before the start): **green, 13 stages, 0 failed** (`CHECK-EXIT-RC 0`).

## Exit facts

### The dispatch's table, row by row
| Row | State | Commit(s) |
|---|---|---|
| T8.0 the exit's housekeeping (79 words) | closed | 9970275 |
| T8.1 the removed words' remnants | closed | 9259eee |
| T8.2 kernel-direct probe (OCCT in-process) | **carried**, candidate | — |
| T8.3 the game, not the language | **carried**, candidate | — |
| T8.4 the proa's fold joint, drawn | closed | 4a722c3 |
| T8.5 the proa's beam socket, drawn | closed | f0c252e |
| Arithmetic on named values | **carried**, candidate | — |
| T8.6 `between` on two solids refused (C0096) | closed | ca24205 |
| T8.7 the proa's platform, in envelopes | closed | 519076a |
| T8.8 the board reasons through the fold | closed | entry 042; slices b9675f6 (047), 6c154de (048), bae2ddf (049), cad4f84 (050), 7b4d968 (051); the app items 4420cbc (052), b717c53 (053-R3), b9da7df (054-R1), bf6536f (055), 101efcd (056-R2), 8ebf16d (058), a62aefe (059), 88ddddc (060), 2e162c7 (061-R1), 40d8ead (062), f410543 (063) |
| T8.9 a travel that opens a loop is a failure | closed | 8e6e8bd |
| T8.10 the brief's first words | closed | 91b3222 first slice; `require` be13625 / 3950f39 (cad-core-066), rulings a420ba8; the mends of 066's rulings 1 and 5 in 3649b1d |
| The loop's own mobility | **carried**, deferred | — |
| Closing a loop from a given driver | **carried**, candidate | — |
| `place` with a turn about any axis | **carried** | — |
| Two cones of one angle on one axis read Ambiguous | **carried** | — |
| A tightened thread said as `pressed` | **carried** | — |
| Ledger term: two wires of one face sharing a vertex | **carried** | — |
| A seam in a reference reading | **carried** | — |
| The register reads every kernel | **carried** | — |
| Fork–sleeve pin | **carried** (waits on brief v0.4) | — |
| `import` carrying placements | **carried** | — |
| Marks placed by the board | **carried** | — |
| Detail view | **carried** | — |
| Neutral position | owner | — |
| Fusion T5.4 / T5.5 | closed at the T5 exit (cad-core-037, ed5200a); Fusion 2707.1.23 adopted in 11975a0 (receipt b85b40b) | — |
| This item (rulings 058/5, 064/2 and 5, 066/1 and 5) | closed | 3649b1d, 1b38902, this receipt |

### The lexicon
**87 words**: brief 8, assembly 12, feature 12, sketch 13, interface 1, datum 2, library 2, drawing 11, reference 26 (79 at the instruction level, 8 in the brief). The brief pack's words are `brief`, `realise`, `define`, `limit`, `require`, `connect`, `prefer` and `choose`. None were added or removed by this item.

### check-exit — stages, times, tests
Started 2026-12-14 15:12 at 1b38902 (`CAD_FUSION=1 scripts/check-exit.sh` under `nohup caffeinate -dims`), with no other gate, cargo or FreeCAD process live. It finished 2026-12-15 about 09:45.

**The times after about 17:00 on 2026-12-14 are not the work's times.** At 17:03:24 the Mac entered "Clamshell Sleep" on battery (pmset log). `caffeinate` cannot prevent that with the lid shut. From then until the lid opened at 09:33:50 on 2026-12-15, the run advanced only in dark wakes, roughly every 15 minutes. The stages up to and including fusion live ran awake.

| Stage | Seconds (wall) | Result |
|---|---|---|
| check-item (warm) | 3159 | green — impact map 1; check-all 2650 (fmt 1, clippy 1, workspace tests test-release 2621, cad-mcp unstored 22, ratchet 5); conformance 455 (0 facts differ: t6 53, toolroom 49, proa 18); demos 41; substrate-map 1; euler-catalogue 0; lexicon-appendix 2; coverage-appendix 9; fusion-appendix 0; owner-text 0; register-test 0 |
| conformance --repeat 3 --gui (cold) | 1331 | byte-stable on all three corpora: t6 53×3 in 200.3 s (load 4.95→4.32), toolroom 49×3 in 1028.6 s (4.32→4.15), proa 18×3 in 33.7 s (4.15→3.75); machine quiet; `FREECAD_NEXT` not set; taper 24 runs, 0 differ |
| gui render | 17 | 4 passed |
| assembly drawing (ignored) | 52 | 1 passed |
| fusion live | 1921 | `fusion_loop` 36 passed, 3 filtered (1909 s); cad-fusion `fusion` 5 passed |
| conformance fusion | 34425 *(sleep)* | **fusion 2707.1.23: 120 examples, 0 facts differ** |
| profile census (fusion) | 12429 *(sleep)* | 60 designs (seed 20261024, depth 14), 1 passed |
| fuzz (600 s budget, seed 20261215) | 10846 *(sleep; the budget is monotonic time, which stops in sleep)* | 5,100,829 inputs (8501/s), **0 panics, 0 diagnostics outside the source**, 66 distinct diagnostics |
| volume | 1017 *(sleep; the tests report 23.6 s)* | 3 passed: (a) 51 instances, 1275 pairs, 0 interfering; (a2) 55 instances, 100 mates solved, mobility 0; both byte-stable over 2 builds; (c) 6 independent built, 3 dependent refused as designed |
| lathe edits | 1380 *(sleep; the test reports 516 s)* | twenty edits, each Built, 91 resolved, 0 ambiguous, 0 lost, 0 pending |
| differential | 45 | 60 designs, 35 built; 164 features: 112 predicted, 52 settled by the kernel (undecided 0.317), **contradicted 0** |
| register collect / proposals | 117 / 0 | 0 proposals, 140 pieces of evidence not proposed, 8 ruled before (`target/register/EOP-REGISTER-CAD-001_v0.4.md`) |
| **total** | **66739** | 13 stages, 0 failed |

Tests in the run's log: 162 test binaries reported, **1,272 passed, 0 failed, 63 ignored**. Ignored tests run in their own stages.

### The corpora and the facts on each kernel
| Record | Kernel | Designs | Facts | Statuses |
|---|---|---|---|---|
| `conformance/1.1.4.facts` (T6) | FreeCAD 1.1.4 (OCCT) | 53 | 5,774 | 51 built, 1 partial, 1 failed |
| `conformance/1.1.4.toolroom.facts` | FreeCAD 1.1.4 | 49 | 20,611 | 47 built, 2 partial |
| `conformance/1.1.4.proa.facts` | FreeCAD 1.1.4 | 18 | 7,625 | 15 built, 2 partial, 1 breached |
| **FreeCAD, total** | | **120** | **34,010** | 113 built, 5 partial, 1 failed, 1 breached |
| `conformance/fusion-2707.1.23.facts` | Fusion 2707.1.23 (ShapeManager) | 120 | 20,082 (not counting `seconds`) | 113 built, 5 partial, 1 failed, 1 breached |

Every recorded fact on both kernels was compared by this run, and none differs. On FreeCAD that was check-item's conformance plus `--repeat 3`; on Fusion it was conformance fusion. The "failed" design is `spindle-housing-plugged`, the broken-reference demo. The "breached" design is the proa's platform, whose drawing and brief have drifted apart; that is reported, not mended.

### The public surface, before and after, by crate
| Crate | Names | Hand-written fns (budget) | Baseline lines | Clusters past 12 |
|---|---|---|---|---|
| cad-engine | 61 → **59** | 68 → **66** | 601 → 599 | `outcome` 34 → **32** |
| cad-vocab | 67 → 67 | 129 → **128** | 922 → 921 | `pack` 20, `check` 18 (unchanged) |
| board-core, cad-board, cad-freecad, cad-fusion, cad-inspect, cad-lower, cad-mcp | unchanged | 167, 362, 13/20, 19, 3, 24, 16 | unchanged | — |

Who uses each name of `api::brief` outside cad-vocab (the crate's own `tests/` and `examples/` count as outside):
- `Arrangement`, `Closure`, `Concept`, `Holding`, `Required`, `Standing`: `tests/conceptual_brief.rs`.
- `Asking`: cad-engine `build.rs`, `examples/brief_list.rs`, `tests/proa_platform.rs`; cad-mcp `server.rs` and `tests/stdio.rs`; cad-vocab's tests and examples.
- `Bound`: `build.rs`, `brief_words.rs`.
- `FromBoxes`: `build.rs`, `conceptual_brief.rs`.
- `Judged`, `Statement`: cad-engine `outcome.rs` (and `build.rs`).
- `delta`, `listed`, `printed`: `build.rs`; cad-mcp `answer.rs`, `server.rs` and `stdio.rs`; cad-vocab's tests and examples.
- `drawn_under`, `judged`: `build.rs`.
- `sheets`: cad-mcp `answer.rs` and `stdio.rs`; `brief_sheets.rs`, `check_brief.rs`.
- `Connection`, `Delta`, `Realised`: no importer, but reached by signature (`Concept::connections`, `delta()`, `Report::realised`).

`api::outcome`:
- Imported outside cad-engine (cad-mcp `answer.rs`, `server.rs`, `demo.rs` and `render.rs`; cad-engine's tests and examples; cad-freecad `tests/render.rs`): `AssemblyFacts`, `ChoiceFacts`, `DimensionFacts`, `Executor`, `Failure`, `FeatureFacts`, `ForkFacts`, `InstanceFacts`, `InterfaceFacts`, `LivenessFacts`, `Move`, `Outcome`, `SketchDof`, `Source`, `Status`, `StepRecord`, `TravelFacts`, `Verdict` and `VerdictFacts`.
- Reached through `Outcome`'s methods or fields, never imported: `Candidate`, `AssemblyDofFacts`, `BalloonFacts`, `BudgetFacts`, `ExportFacts`, `InstanceDofFacts`, `InterferenceFacts`, `KernelFacts`, `MateFacts`, `RealisedFacts`, `RehearsalFacts`, `RenderFacts`, `SubstrateFacts` and `TableFacts`.

**Cluster review lines:**
- `outcome` (32): all but four of its names (`Outcome`, `Executor`, `Source`, `Verdict`) are plain `*Facts` records or served records listed in AGENTS 14, each reachable from `Outcome`. A submodule would move names, not narrow them.
- `pack` (20): each name has a caller outside the crate (above).
- `check` (18): unchanged by this item.

### What T8 leaves carried — a list a next tranche can open from
1. T8.2 OCCT in-process (candidate; V&S "not yet evidenced" (4)).
2. T8.3 the game: a design draughted through `cad-mcp` moves alone, no editor (candidate; "not yet evidenced" (3)).
3. Arithmetic on named values (candidate).
4. The loop's own mobility (deferred).
5. Closing a loop from a given driver (candidate; lifts the 2026-10-24 ruling, the owner's call).
6. `place` with a turn about any axis.
7. Two cones of one angle on one axis read Ambiguous.
8. A tightened thread said as `pressed`.
9. Ledger term: two wires of one face sharing a vertex (gen-23, gen-45).
10. A seam in a reference reading (gen-40, gen-50).
11. The register reads every kernel.
12. Fork–sleeve pin (waits on the brief v0.4).
13. `import` carrying placements.
14. Marks placed by the board.
15. Detail view.
16. Neutral position (owner).
17. cad-core-066 OQ3: a bearing on a side face (later).
18. The proa's platform builds `breached`: the drawing and the brief have drifted apart, reported and not mended.
19. V&S v0.3 "not yet evidenced" (1), (2), (5) and (6): the draughting set as a pack, and a requirement judged on a drawn design; drawings laid out without hand-given positions; requirements that need loads; a brief carried across V&S versions by the delta.
20. Owner hand items: brief v0.4; the T8 tag.

## Files
- **3649b1d:**
  - `scripts/impact.py`, `crates/cad-engine/tests/impact.toml`;
  - `crates/cad-vocab/src/pack/brief.rs`, `crates/cad-vocab/src/pack/brief.dsl`;
  - `crates/cad-vocab/tests/conceptual_brief.rs`, `crates/cad-vocab/tests/brief_words.rs`;
  - `README.md`.
- **1b38902:**
  - `crates/cad-engine/src/lib.rs`, `crates/cad-engine/src/outcome.rs`;
  - `crates/cad-vocab/src/pack/brief/realise.rs`;
  - `public-api/cad-engine.txt`, `public-api/cad-vocab.txt`, `public-api/budgets.txt`.
- **This commit:** `receipts/inbox/t8-exit.md`.

## Tests
- check-step: green on slice 1 (134 s; fmt, clippy, ratchet, impact map, pure crates, cad-engine, cad-freecad and cad-mcp by impact, impact self-test) and on slice 2 (126 s).
- `cargo clippy --workspace --all-targets -D warnings`: clean after slice 2.
- check-exit once (it contains check-item, 3159 s): green, 66,739 s of wall time, inflated by sleep as stated. 1,272 tests passed and 0 failed.
- No check-item ran outside check-exit, and no full suite ran before a commit.

## Deviations (with reasons)
1. `crates/cad-vocab/tests/brief_words.rs` was edited, although it is outside the prompt's WHERE. Its fixtures used `:when folded`, `:when sailing` and `:when aground` without declaring those states. Mend 1b correctly refuses them, so the fixtures now declare them. No assertion was weakened: `brief_is_read_once…` now also asserts that an undeclared `:when` is refused.
2. The `brief.dsl` gloss of `require` is unchanged; only a comment line was added. The gloss is mirrored in the V&S Appendix F (an owner file, `docs/eop/*`), and editing it would make the appendix stale and red check-item. The owner may update the gloss and the appendix together.
3. `api::brief` is not split. Splitting it needs a new public module name, which the prompt forbids.
4. README line 23 still says "79 words" (it is a `<!-- draft -->` owner line); it is 87. Left for the owner.
5. check-exit ran with the Mac in clamshell sleep on battery from 17:03 on 2026-12-14 to 09:33 on 2026-12-15. The facts are unaffected, because build seconds are never compared. The stage times from conformance fusion onward are wall times across sleep, not work times: the Fusion record took about 577 s on mains at the T5 exit and 34,425 s here. The fuzz's 600 s budget is time awake.
6. The owner made 13 commits during the run (1b38902..45da0fd): AGENTS.md (rule 19; "Do not push" struck from rule 15), the T8 dispatch (the push entry and rule 19's ruling) and the proa V&S v0.23. No crate, test or gate input reads any of them, so the gate's result stands for HEAD.
7. **Not pushed.** The prompt says "Do not push". Rule 19 (owner, 2026-12-14, committed during this run) says a session pushes on a green gate, and that prompts no longer carry the line. Rule 19 also withholds the push when "the tree holds work that is not its own", and the tree holds three untracked files I did not make (`.DS_Store`, `briefs/proa.cad.bak`, `substrate/.DS_Store`). The prompt's explicit line and that clause agree, so I did not push (OQ1).
8. The narrowing used scratch scripts in `/tmp/cad067` (narrow, compile, restore), removed at cleanup.

## Open questions
1. **The push.** Does rule 19 govern an item whose prompt, written before it, says "Do not push"? And do untracked Finder files and an owner `.bak` count as "work that is not its own"? If both answers are push, `main` goes to `origin` at this receipt's commit. The owner's commits since 606243a would go with it.
2. **Sleep during a tollgate.** check-exit needs about 2½ hours awake (the T5 exit's stage sum). Should check-exit refuse to start, or warn, on battery? A `pmset -g batt` check costs nothing. Today `caffeinate -dims` gives a false sense of safety with the lid shut.
3. The cluster review lines `outcome` 32, `pack` 20 and `check` 18 are justified above, not split. Is that justification accepted, or should `outcome`'s `*Facts` records become `api::outcome::facts::…`? Grouping would not narrow anything.
4. The brief's `require` gloss and Appendix F (Deviation 2): does the owner want the gloss to say that `:says` may stand beside a condition?

## R/T
open questions raised 4 · halt no · A.12 bumps 0 · Appendix B checks added 0 · words added 0, removed 0 · budgets down 2 (cad-engine 68 → 66, cad-vocab 129 → 128), up 0. **T8 exits on this receipt.** The tag and v-bump are the owner's.

## Cleanup
- Removed `/tmp/cad067/` (the check-exit log, the Fusion version probe and the narrowing scripts), `/tmp/cad067-step1.log` and `/tmp/cad067-step2.log`. They are a few MB; the sizes are in the final message.
- There is no `fuzz/target`: the fuzz is a cad-vocab example, built in `target/release/examples`.
- `target/` is kept, because `df -h ~` showed 467 GiB free (rule: clean below 200 GB).
- No database was touched, and nothing in another repository was touched.
