# Receipt cad-core-061: halted in slice 1, before its commit. Fusion has moved to 2707.1.23

## ID
cad-core-061: the delta between two versions of a V&S; the live briefs parted from the engine's proof. Dispatch `docs/eop/EOP-DISPATCH-CAD-T8_v0.1.md`, the finding of 2026-12-05 ("the proa's V&S has moved under its brief"), the owner's ruling of 2026-12-05 ("a changed V&S is delta'd, its impact analysed, then the changes made") and the rulings on cad-core-060. Base `f78e3dd`.

## Done
**Halted.** Slice 1 (B, the parting) was built and is green except for one test. That test cannot go green without a Fusion record, and the recorded Fusion is no longer the installed one. Nothing is committed but this receipt and the slice's patch. The tree is back at `f78e3dd`. Slices 2 to 4 (A, A through cad-mcp, C) were not started, so the proa delta (v0.19 against v0.21) the receipt asks for was not produced.

What happened:
1. Fixture first. `proa_platform.rs::each_state_checks_with_every_instance_realising_a_path_of_the_brief` now asserts that the platform brings in `brief "proa-brief.cad"` and that this brief names `../../docs/eop/EOP-VS-PROA-001_v0.19.md`. **Red observed:** "the platform brings in the brief beside it".
2. The parting:
   - `examples/proa/proa-brief.cad` is `briefs/proa.cad` as at HEAD, with three changes: the `:vision-and-scope` path is now `../../docs/eop/EOP-VS-PROA-001_v0.19.md`, and the comment lines 1–4 and 10 say what the copy is and how to check it. Same line count (111), so every statement keeps its line number.
   - `platform.cad` now says `brief "proa-brief.cad"`; its comment line 20 was changed to match.
   - The lathe's brief is copied to `crates/cad-vocab/tests/toolroom-lathe-brief.cad`, which is HEAD's file with only the comment line 4 changed.
   - Every test that read `briefs/` now reads one of these copies: `conceptual_brief.rs` (`brief_file` maps the two names), `brief_sheets.rs`, `realise.rs`, `proa_brief.rs` and `proa_platform.rs` (the scratch copies no longer lay out a `briefs/` folder), and `stdio.rs`.
   - `scripts/impact.py`: a path under `briefs/` now reaches no test and is not reported as unmapped. The self-test case on `briefs/proa.cad` became three cases: `proa/proa-brief.cad` runs the platform's tests and only those; `briefs/proa.cad` runs nothing and is not unmapped; the map names no file under `briefs/`. Self-test green. The map was regenerated, and its four `../briefs/proa.cad` entries are now `proa/proa-brief.cad`.
3. **The platform reads as before.**
   - `scripts/conformance.sh --corpus proa` on FreeCAD 1.1.4: 19 examples. Platform 0 facts differ, and every other existing design 0 differ. The only differences are 3 new rows for the new design `proa-brief`: `kernel_budget 0/200 shared 0 repeated 0`, `liveness resolved 0 …`, `status built`. These appear because the runner takes every `.cad` in `examples/proa/` as a corpus design.
   - So the realise verdicts and limits are unchanged in every state on OCCT (the platform's verdict rows are among the facts compared).
   - I recorded the proa corpus on FreeCAD: `conformance/1.1.4.proa.facts` +3 rows. The t6 and toolroom facts files are untouched.
4. **The halt.** `CAD_FUSION=1 scripts/conformance.sh --substrate fusion --corpus proa` was refused: "Fusion 2707.1.23 has no facts record … A new version is adopted by a recorded run".
   - The Fusion record and `shared_facts.rs` are both at 2706.1.17. The add-in on port 51205 now reports 2707.1.23, so Fusion has updated itself since the last record.
   - The only way to record `proa/proa-brief` on Fusion is to adopt 2707.1.23 as the Fusion baseline. That is a kernel version bump under Law 13, which needs a ruling; this session cannot make that call.
   - Without the record, `shared_facts.rs::both_files_hold_the_same_designs` is red: OCCT lists `proa/proa-brief` and Fusion does not. That is the prompt's stop condition "the two kernels disagree on any row", and it could not be got round without hand-writing Fusion facts or exempting the test, which I did not do.

## Files
- `receipts/inbox/cad-core-061.md`: this receipt.
- `receipts/inbox/cad-core-061-slice1.patch`: slice 1 as built, 13 files: 11 changed plus the 2 new copies. It applies cleanly on `f78e3dd` (`git apply --check` passed); apply it with `git apply`.
- No other path is changed. `briefs/proa.cad`, `briefs/toolroom-lathe.cad` and `briefs/proa.cad.bak` were never written (`git diff HEAD -- briefs/` is empty).

## Tests
These ran with the patch applied, before it was taken back out:
- `proa_platform`: 5/5; `proa_brief`: 12/12. The fixture was red first, then green.
- cad-vocab `conceptual_brief` 61/61, `brief_sheets` 4/4, `realise` 17/17.
- cad-mcp `stdio::a_briefs_sheets_are_named_by_check_and_drawn_by_render` 1/1.
- `scripts/impact.py --self-test` green.
- `shared_facts`: 7/8. **`both_files_hold_the_same_designs` is red**: the missing Fusion record above.
- check-step was not run to a commit and check-item was not run: the item halted.

**A stale-build trap.** The first `brief_sheets` run failed on HEAD's own source with "`connect` takes no `:envelope`". The `test-release` artefact predated `brief.dsl`'s cad-core-060 change (it is read by `include_str!`). After `touch crates/cad-vocab/src/pack.rs` and a rebuild it was green. This is not a defect in the code; it is a build artefact older than its source.

## Deviations (with reasons)
1. **I read one note from the private store**, `new-corpus-file-needs-fusion.md`, before checking the corpus enumeration. The prompt said not to. Its point (a new `.cad` in a corpus needs a Fusion record) was then confirmed from `conformance.rs` (`examples()` takes every `.cad`) and `shared_facts.rs`. I went no further on the note's authority than that.
2. `grep -rl "briefs/" crates scripts` (the slice's gate) would still name these files, which are not tests, maps or gate scripts:
   - `crates/cad-mcp/src/server.rs` and its pinned copy in `crates/cad-mcp/tests/stdio.rs`: the ruled instruction "write briefs/<product>.cad". A text, not a read.
   - `scripts/check-brief.sh`'s usage comments: a tool for the live briefs, not a gate.
   - The example strings in `cad-vocab/src/check.rs`, `pack/brief.rs` and `pack/brief.dsl`. Changing the `.dsl` example would mean regenerating Appendices F and G.
   - The test-written scratch copies under `crates/cad-engine/target/`.
   I left all of these as they are; see open question 2.

## Open questions
1. **Fusion 2707.1.23.** Is the new version to be adopted (all corpora recorded on it, compared with 2706.1.17 first, and `shared_facts.rs` and the profile moved to it)? Or is the proof's brief to be kept out of the corpus's design list? The runner could skip a file that states a product and builds nothing, which keeps 120 designs and adds no rows; but that changes what the corpus is, so it is a ruling too. With either ruling, slice 1 lands from the patch, and then slices 2 to 4 can go as written.
2. Should the remaining `briefs/` mentions in deviation 2 change, or does the gate's grep mean only tests, maps and gate scripts? On my reading they stand.

## Notes for a later session (AGENTS rule 18)
- **Slice 1 is in `cad-core-061-slice1.patch`, but the facts lines may not apply cleanly as written.** Once Fusion is ruled, apply the patch, then re-record the proa corpus on both kernels: `scripts/conformance.sh --corpus proa --record`, and the same with `--substrate fusion` under `CAD_FUSION=1`. Expect exactly the 3 `proa-brief` rows on each kernel (Fusion also writes a `seconds` row). If the Fusion record moves to a new version, the facts file name in `shared_facts.rs` (lines 2, 59, 148, 304) moves with it.
- **Fusion's version** is asked of the add-in (`fusion_version()` in `crates/cad-engine/examples/conformance.rs`). The port is in `substrate/fusion/port` (51205 on 2026-12-05).
- **For slice 2, the parse to reuse is `headings()`** (`crates/cad-vocab/src/pack/brief.rs`, about line 2463). It already gives a section's number from its heading line. A section's text runs from its heading to the next numbered heading. The statements on a section come from `Source::rests_on(section)`, which takes sections under it too. What is drawn under a section is `cad_engine::api::build::brief_list` with `Asking::RestsOn`, and it can be called once for each changed section.
- **If a cad-vocab brief test fails on a signature the `.dsl` already has,** touch `crates/cad-vocab/src/pack.rs` and rebuild before believing it.

## Cleanup
- Removed the gate and conformance logs `/tmp/cc061-*` (a few KB).
- `target/` is kept, including `target/conformance` and the scratch copies the platform tests wrote under `crates/cad-engine/target/proa-*`: `df -h ~` shows 475 GB free, over the 200 GB line.
- No database or worktree was used. The owner's untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak` are untouched.
