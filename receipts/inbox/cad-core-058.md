# cad-core-058 — the brief's tree mapped onto a drawn design: `realise`

## ID
cad-core-058 · branch main · HEAD 54594f4 (plus this receipt) · not pushed. Parent: dispatch EOP-DISPATCH-CAD-T8_v0.1, "Rulings on cad-core-057 (2026-12-03)" (option A; OQ1–OQ8); the design is receipts/inbox/cad-core-057.md, Option A. Slice commits: 9311c35 (1), 2fd13b3 (2), 8698d56 (3), 54594f4 (4). No stop condition met.

## Done
1. `realise <path> :by <instances or mates>` (`:copy n`), a brief-pack word a drawn design takes, refused at check with no kernel. `brief` reads upward within the project. The platform brings in `../../briefs/proa.cad`, and all 40 of its instances realise a path. `examples/proa/proa-brief.cad` is retired.
2. On every build, in each state: each realised instance is held inside its box at its place, in the frame taken from `hull-1` (it realises the brief's first box); the sailing span is read through `realise`; the alternative drawn, what is not drawn and what answers to no path are listed. The platform builds **breached** on both kernels, with identical rows. The proa corpus is recorded on FreeCAD and Fusion.
3. `--rests-on <section>` asked of a design (`scripts/check-brief.sh <design> --rests-on …`, and cad-mcp's `check` with `rests_on`) gives the brief's list, then what is drawn under the section, the part files, and the designs to rebuild.

## The platform's realise verdicts, as printed (conformance rows, both kernels)
Frame, every state: `brief = drawn + (4000.000, 450.000, 500.000) mm, from `hull-1`, realising `proa.hulls.main-hull``.
Draws, every state: `proa.beams.main-beam.twin-jointed (preferred); one-piece not drawn`.
Not drawn, every state: `proa.beams.main-beam.one-piece`, `proa.beams.main-beam.one-piece.beam`, `proa.rig`, `proa.boards`. Answers to no path: none.
Status: `breached` (it was `partial`); every variant is still `partial`, and nothing failed.

**Sailing**
| realise | verdict |
|---|---|
| `proa.hulls.main-hull :by hull-1` | met: inside its box |
| `proa.hulls.main-hull.lee-pod :by lee-pod-1` | not met, by 1050: x 1050 and z 200 (drawn x 1750..6250 z 1100..1700; box x 2800..5200 z 900..1500) |
| `proa.hulls.main-hull.seat-pod :by ama-pod-1` | not met, by 250: x 250 and y 200 (drawn x 1750..6250 y 900..1500; box x 2000..6000 y 1100..1500) |
| `proa.hulls.ama :by ama-1` | not met, by 64: y 64 (drawn y 4424..4974; box y 4360..4910) |
| `…twin-jointed.inner-half[1] :by inboard-half-a` and `[2] :by inboard-half-b` | not met, by 175: y 30 and z 175 (drawn y 1310..3050 z 1285..1485; box y 1340..3080 z 1150..1310); it stands on `proa.hull-side-sockets`'s fittings, whose height the brief does not carry yet |
| `…twin-jointed.outer-half[1] :by outboard-half-a` and `[2] :by outboard-half-b` | not met, by 175: y 74 and z 175 (drawn y 3154..4894 z 1085..1485; box y 3080..4820 z 1150..1310); stands on `proa.ama-side-sockets`'s fittings |
| `limit proa.sailing-span :at-least 5000 mm :when sailing` | not met: 4974, short by 26 (the define reads 4974 / 4112.555 / 1750 in sailing / folding / folded) |

**Folding:** the hull is met. The pods are as sailing (1050 and 250). The ama is not met by 797, across y (drawn y 3563..4113, box y 4360..4910). All four halves are not met by 1150 along x, plus 63 or 358 across y and 185 up z: they are drawn turned 45° and the box stands as sailing's.

**Folded:** the hull and the ama are met (the ama is inside its box under the pod). The pods are as sailing. The halves of copy 1 are not met by 175 (z, plus 30 or 10 across). The halves of copy 2 are not met by 1580 along x (drawn x 4190..5930, box x 5770..7510): beam b is folded the other way from the brief's plain copies.

## `--rests-on 4.2` asked of the platform (`scripts/check-brief.sh examples/proa/platform.cad --rests-on 4.2`, about 73 ms; cad-mcp's `check` gives the same text)
The brief's list first, as the brief gives it: lines 18–20 (the states); 48 (twin-jointed); 69–74, 79–81, 85–90, 94 and 100–102 (the connections and their lines); the module `proa.beams` (line 41). Then:
```
drawn under it, in platform.cad
  line 276  realise proa.fold-joints :copy 1 :by lock-pin-a (sailing only)
  line 277  realise proa.fold-joints :copy 2 :by lock-pin-b (sailing only)
  line 278  realise proa.diagonal-stays :by stay-1 stay-2 (sailing only)
  line 330  realise proa.beams.main-beam.twin-jointed.inner-half :by inboard-half-a inboard-half-b
  line 331  realise proa.beams.main-beam.twin-jointed.outer-half :by outboard-half-a outboard-half-b
  line 334  realise proa.hull-side-sockets :copy 1 :by inboard-seat-a inboard-liner-a inboard-plug-a inboard-bolt-a
  line 335  realise proa.hull-side-sockets :copy 2 :by inboard-seat-b inboard-liner-b inboard-plug-b inboard-bolt-b
  line 336  realise proa.ama-side-sockets :copy 1 :by outboard-seat-a outboard-liner-a outboard-plug-a outboard-bolt-a
  line 337  realise proa.ama-side-sockets :copy 2 :by outboard-seat-b outboard-liner-b outboard-plug-b outboard-bolt-b
  line 338  realise proa.fold-joints :copy 1 :by inboard-knuckle-a outboard-knuckle-a hinge-pin-a
  line 339  realise proa.fold-joints :copy 2 :by inboard-knuckle-b outboard-knuckle-b hinge-pin-b
  line 340  realise proa.ama-clamp :by pad-a pad-b
  line 341  realise proa.diagonal-stays :by inboard-lug-a inboard-lug-b outboard-lug-a outboard-lug-b
part files
  draw-bolt.cad  hinge-pin.cad  knuckle-ama.cad  knuckle-hull.cad  liner.cad  lock-pin.cad
  plug.cad  saddle-pad.cad  seat.cad  stay-lug.cad  stay.cad          (one per line as printed)
designs to rebuild
  platform.cad
  fold-joint.cad
  socket.cad
```

## Build time of the platform, before (525765d) and after (54594f4)
Each was measured with one `build_file` from a scratch worktree, test-release profile.
- Cold (no run store): 5.63 s before, 5.40 s after.
- Warm (the gate's store): 0.21–0.24 s before, 0.22–0.24 s after.

There is no measurable difference. The realise judgement is box arithmetic over 40 instances.

## Files
- **The word and its refusals:**
  - `crates/cad-vocab/src/pack/brief.dsl`
  - `pack/brief.rs` (the measure through realise, `Statement::measure`, `Face::axis`/`positive`, and `Source.connection`)
  - new `pack/brief/realise.rs` (`Realised`, the refusals, `copies_read`, `judged`/`Judged`, `drawn_under`)
  - `check.rs` (`Op::Realise`, `:by` reads the names on its line, `Report::realised`)
  - `lexicon.rs`, `types.rs` (`Ty::Names`), and the re-exports in `pack.rs` and `lib.rs`
- **The build:**
  - `crates/cad-engine/src/build.rs` (the state passed to each build, the judgement, `realise_verdict`, `brief_list`)
  - `outcome.rs` (`RealisedFacts`, `Outcome::realised`), `conformance.rs` (the realise rows and verdict lines), `assembly.rs` (new fields), `lib.rs`
  - new `examples/brief_list.rs`
- **cad-mcp:** `crates/cad-mcp/src/server.rs` (`check` with `rests_on` on a design; the tool texts) and `answer.rs` (the build answer carries `brief` and `realised`).
- **Examples, scripts, records:**
  - `examples/proa/platform.cad`; `examples/proa/proa-brief.cad` removed
  - `scripts/check-brief.sh`, `scripts/impact.py`, `crates/cad-engine/tests/impact.toml`
  - `conformance/1.1.4.proa.facts`, `conformance/fusion-2706.1.17.facts`
  - `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendices F and G regenerated, nothing else
  - `public-api/budgets.txt`, `cad-vocab.txt`, `cad-engine.txt`
- **Tests:**
  - new `crates/cad-vocab/tests/realise.rs` (11 tests)
  - `brief_words.rs`; `conceptual_brief.rs` (the retired file's test removed)
  - `crates/cad-engine/tests/proa_platform.rs`, `proa_brief.rs`, `shared_facts.rs` (120 designs)
  - `crates/cad-mcp/tests/stdio.rs`

## Tests
- **Red then green on every slice.** Each fixture was run red against the source without the slice's change: no `realised`/`judged`/`drawn_under`/`brief_list`/`Outcome::realised` (compile red), and for slice 2 the exact 057 refusal, ``main-hull` is no part of this design``.
- **check-step**, green on each commit: slice 1 64 s, slice 2 118 s, slice 3 79 s, slice 4 112 s. Slice 3 also ran `shared_facts` and `proa_platform` by name; slice 4 ran cad-mcp's suite in full.
- **check-item, once, green: 120 s.** Stages: check-all 81 s; conformance 25 s (t6 53, toolroom 49, proa 18 examples, 0 differ); both appendix `--check`s current; self-tests green.
- **Records:** `conformance.sh --record --corpus proa` on FreeCAD (7625 facts) and on Fusion (add-in live on its port, 20202 facts).
  - FreeCAD: only `platform` rows moved, plus the retired `proa-brief` rows removed.
  - Fusion: likewise, plus the informational `seconds` rows of six proa designs, which are recorded each run and never compared.
  - No t6 or toolroom facts file changed.
  - The 45 platform rows (`brief.*`, `realise.*`, status) are byte-identical between the two kernels.

## Deviations (with reasons)
1. **`:copy n` is written bare.** The reader's "needs its unit" is taken back only for the number after `:copy` on a `realise` line. Reason: it is an ordinal, as ruled ("`:copy n`, as proposed"), written as a brief's `:off 2` is. `2 off` would read as a quantity.
2. **A new type, `names`, for `:by`.** It takes as many names as follow on the line. Reason: no existing type took an open list of the design's names.
3. **What counts as a foot.**
   - A foot that lands on an instance realising no path is refused, as is one that crosses into a third path. A part under a *part* end is a third: a pod is not the hull.
   - A connection with no foot at one end is not refused, so the stays' lugs, mated to nothing (ruling 8), check.
   - A name on a line that was itself refused is not refused again as a foot.
4. **Brief names take precedence in a measure.** In a design with `realise` lines, a measure's `part.face` names the brief's part first (when the side is a box face). Reason: the design also has a placeholder called `ama`, and it captured `ama.back`. A side that is no box face (an interface name) still reads the design's part, as before.
5. **Connection lines get no box verdict** (OQ7: a connection's envelope follows). Instead, a part that carries a connection made of fittings says in its reason that it stands on them. A drawn alternative that is set aside is reported in `draws` ("set aside: chosen …"), not as a verdict. The platform does not exercise that case; see OQ3.
6. **`brief` already read upward.** Within the project it already did: 057's failure was in /tmp, where the project root is the scratch dir. Only the refusal, the gloss and the example changed. gate-lib.sh is unchanged: the run cache keys on the lowered design, which a brief never reaches. The impact map now follows `brief` lines (`briefs/proa.cad` reaches brief_entry, proa_brief and proa_platform; this is in `--self-test`).
7. **Files beyond the prompt's list, each needed:**
   - `types.rs`; the re-exports
   - cad-engine's `outcome.rs`, `conformance.rs`, `assembly.rs`
   - the new `brief_list` example and the `check-brief.sh` route to it: cad-vocab's example cannot read a design's part files
   - `impact.py`
   - `shared_facts.rs` (121 → 120 designs)
   - `proa_brief.rs` and `conceptual_brief.rs` (the retired file)
   - the cad-mcp build answer's `brief`/`realised` keys: unasked, small; without them the app shows a breach only as a status
8. **A commit slip, corrected before going on.** My slice-4 commit failed on an untracked path, and the `--amend` that followed folded `brief_list.rs` into slice 3's commit. I removed it from that commit (`git diff 000a3c6 8698d56` is empty) and committed it with slice 4. Nothing was pushed.

## Open questions
1. **Folding's boxes.** The brief places folding's boxes as sailing's: `:allows turn` moves nothing. So the halves are "not met" by about 1150 in folding, and the ama by 797. Should a part carried across a connection that allows a movement in that state be *not yet testable* there until movement is judged (OQ5)? The alternative is that the brief draws the folding station.
2. **Folded, beam b.** The drawing folds beam b toward beam a (mirrored); the brief says the beams are "plain copies". Copy 2's halves are out by 1580 along x. This is design work for the owner: brief or drawing.
3. **A set-aside alternative that is drawn:** a not-met verdict, as 057 proposed, or the `draws` line as now?
4. **Name precedence (deviation 4):** is "the brief's names first, when the design realises" the rule, or should a measure name brief paths in full?
5. **Review lines (rule 14, clusters):**
   - cad-vocab `pack` contributes 17 names (it was 13). The brief group now holds `Realised`, `Judged`, `judged`, `drawn_under`.
   - cad-engine `outcome` contributes 34 (`RealisedFacts`).
   - Both crates' `api` are already grouped by layer. Splitting `api::brief` further (concept / drawn) is a ruling.

## R/T
Open questions raised 5 · halt no · A.12 bumps 0 · Appendix B checks added 0.

## Notes for a later session (AGENTS rule 18)
- **Run red-then-green with a stash.** `git stash push -- crates/<crate>/src`, run the test, then `git stash pop`. Do not use `--amend` after a commit attempt that may have failed on an untracked path: add the file first.
- **Verdict rows for a realised instance.** The statement is `realise <box label> :by <instance>`; the label is `path[n]` for copy n of a row. `figure` and `bound` are `None`: `verdict_line` prints "met: inside its box" or "not met, by X: <where>". A limit's rows are unchanged.
- **The frame** is taken by aligning the lower corners of the root's two boxes (stern, lee side, bottom). It assumes the brief and the drawing are not rotated relative to each other.
- **Copying the platform elsewhere** needs `examples/proa/` and `briefs/` laid out as in the project (`proa_platform.rs` `build_station`, `proa_brief.rs` `built_with`); otherwise `../../briefs/proa.cad` is not read.
- **The words a design takes from the brief pack** are `brief` and `realise`; the cad-mcp instructions test leaves both out of the brief-file verbs.
- **The Fusion add-in was live** on its port (49815) on 2026-12-03.

## Cleanup
- Removed: the scratch worktrees and their target dir (`/tmp/cad058t`, 629 MB) and the gate logs in /tmp.
- `target/` is kept: 465 GB free, over the 200 GB line.
- No database was used.
