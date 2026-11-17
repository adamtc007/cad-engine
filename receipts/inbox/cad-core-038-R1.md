## ID
cad-core-038-R1 — T8.4: the proa's fold joint, recorded and on Fusion (dispatch row T8.4, rulings 6 and 7 on cad-core-038). Fusion was live (`substrate/fusion/port` present; version 2706.1.17).

## Done
1. **Step 1 (d17332b).** `conformance --record --corpus <one>` records that corpus alone. On FreeCAD this already held (each corpus has its own file; the runner filters by `--corpus`). The refusal was Fusion's: one facts file for the kernel, `assert!(whole)`. A new `api::conformance::fusion_corpus_replaced` replaces the named corpus's rows (T6 = designs with no directory; others `<dir>/…`) and keeps every other row as recorded. Fixture first: two tests written against a stub, both red (3 rows ≠ 2; `proa/old-pin` kept, new rows missing), then green. `--corpus` naming no corpus is now refused (exit 2) rather than silently running nothing.
2. **Step 2 (c38d03c).** The `proa` entry in `CORPORA` and arm in `other_dir`; `--record --corpus proa` on FreeCAD 1.1.4 wrote `conformance/1.1.4.proa.facts` (7 designs, 1115 facts). The t6 and toolroom files are unchanged.
3. **Step 3 (4a722c3).** The same source built and recorded on Fusion 2706.1.17 (`CAD_FUSION=1 … --substrate fusion --record --corpus proa`): 610 rows added under `proa/<name>`, none of the 14 660 existing rows changed. Every status is equal on both kernels. `shared_facts.rs` loads `1.1.4.proa.facts` with prefix `proa/`; the design count goes 102 → 109 (both assertions); all 8 tests green at the ruled tolerances, none widened.
- check-item passed; **total 117 s** (check-all 84, conformance 24).

## Files
`crates/cad-engine/examples/conformance.rs`, `crates/cad-engine/src/conformance.rs`, `crates/cad-engine/src/lib.rs`, `crates/cad-engine/tests/shared_facts.rs`, `conformance/1.1.4.proa.facts` (new), `conformance/fusion-2706.1.17.facts` (+610 rows), `public-api/cad-engine.txt`, `public-api/budgets.txt` (62 → 63: `fusion_corpus_replaced`). No `.cad` file, t6 or toolroom facts file changed.

## Tests
- `conformance::fusion_corpus_tests` (2): red observed, then green.
- `shared_facts` 8/8 green.
- check-step green on each step commit (107 s, 57 s, 6 s). check-item green, 117 s.
- **Design count per corpus** (same on both kernels, as `both_files_hold_the_same_designs` requires):

| corpus | FreeCAD 1.1.4 | Fusion 2706.1.17 |
| --- | --- | --- |
| t6 | 53 | 53 |
| toolroom | 49 | 49 |
| proa | 7 | 7 |
| total | 109 | 109 |

- **Statuses, proa:** `fittings`, `fold-sizes`, `hinge-pin`, `knuckle-ama`, `knuckle-hull`, `lock-pin` built; `fold-joint` partial on both kernels.
- **Facts that differ between kernels, with cause:** none beyond what the shared-facts test already holds to be each kernel's own (FCStd and export digests, face names, kernel-call budget, drawn dimensions, `seconds`). The test checks the proa under the same rules and is green.
- **Time each record took:** FreeCAD proa record 5.6 s (a warm run cache, so not a cold figure); Fusion proa record 15.2 s wall (`seconds` summed 9.5 s; `fold-joint` 6.9 s of it).

## Deviations (with reasons)
1. **`shared_facts.rs` moved from step 2 to step 3.** In step 2 the proa FreeCAD file exists but Fusion has no `proa/` rows, so the 109-design test would be red and step 2's commit is `&&`-gated on check-step. The change lands with the Fusion record that makes it green.
2. **`fusion_corpus_replaced` is a new public function** (budget 62 → 63, reason on the budget line). The example binary can only reach `api`, and a test of the merge needs it to be a function; no existing function could hold it.
3. **`--corpus` validation** (unknown name refused) was not asked for; it is four lines and closes a silent no-op.
4. The FreeCAD half of step 1 needed no code; stated here so the step's name is not read as a FreeCAD change.

## Open questions
1. A Fusion **compare** run (not record) with `--corpus` compares only the rows it built against the whole file's baseline, as before; unchanged and not touched. Rule whether `--corpus` on a Fusion compare should read only that corpus's baseline rows.
2. The `seconds` rows are re-measured per record and are the only facts that would move if the proa is re-recorded on Fusion; unchanged policy.

## Cleanup
541 GB free on `~` (537 GB now), above 200 GB, so `target/` is kept. No fuzz, no databases, no worktrees; scratch `/tmp/ci-r1.log` removed. The untracked `.DS_Store` files are not mine.
