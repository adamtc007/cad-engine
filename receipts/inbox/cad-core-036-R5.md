## ID
cad-core-036-R5 — box 6 and the T5.5 close (rulings on cad-core-036-R4 in the T5 dispatch, 4b1ae4f; Appendix A2 markers 705e4a9). T5.5 exit evidence.

## Done

### 1. C0090 `CutsNothing` on the second round, every kernel (ruling 1)
`Machine::cuts_air` (`crates/cad-vocab/src/pack/boolean.rs`): once the kernel has reported the step before, a pocket whose circles, swept to their depth against the sketch normal, lie inside holes already cut over the whole span where the body has material is refused as C0090, on any kernel. Holes are read from the reported shape: an inward cylinder wall on a world axis, whole round (its box spans the diameter both ways, at least half the wall present — a cross-bore through it does not make it less a hole, a half-round slot end is not one). Two kinds cover a span: a hole **coaxial and as wide**, and a **bore across the line** whose axis meets it, reaching both sides of the tool, whose own half-chord `√(R² − r²)` covers the gap where it has taken the first hole's wall away. Anything else (a rectangle, a non-world axis, an unreported box) is not judged, never guessed.
Fixture first (`holes.rs::a_cut_inside_a_hole_already_cut_is_refused_on_the_second_round`): through from the bottom, blind from the top, and through after a wider cross-bore, all refused; a cut wider than the hole builds. Red on the pre-change tree (Built), and red with the cross-bore branch disabled (the third case Built). The live pair `a_cut_in_air_is_refused_on_either_kernel` replaces R4's "step that cuts nothing" test. The message now reads "a cut meets material: sketch it on the face it enters, or where the body is".
**How the census found the reach.** The first version (coaxial holes, whole-area test) refused 3 of the 9 designs carrying a no-op cut; the other six had the first hole's wall pierced by a later cross-bore (gen-4, 5, 11, 25, 49, 59). Found by comparing consecutive per-step STEP files on Fusion; relaxed to the box test, then the cross-bore span. All nine are refused now (gen-4, 5, 11, 15, 25, 38, 49, 56, 59) and the same STEP comparison finds no further no-op cut among the built designs.
**Both corpora re-checked:** the T6 and toolroom designs (102) carry none — the Fusion record below is unchanged in every fact but `seconds`, and check-item's conformance (OCCT, 0 differ) and full suite pass. No hand design carries a cut that meets no body.

### 2. `export :as native` (ruling 3)
`ExportFormat::Native` ("native"): the kernel's own document, named `.native` in the source and written with the kernel's extension (`KernelProfile::native_extension`: `FCStd`, `f3d`; `Export::written` applies it, lowering and `write_exports` use it, and the export fact carries the written path). Fusion writes it with `createFusionArchiveExportOptions` at the step asked. `fcstd` stays and is refused on any non-OCCT profile with the typed C-code `ExportPath`: "`fcstd` is the document of another kernel; this kernel's own is `native`". The generator says `native`. Lexicon 79 → 79 (a slot value; Appendix F regenerated for the gloss). Tests: `holes.rs::export_as_native_is_the_kernels_own_document` (checks on both profiles, `part.native` → `part.FCStd` on OCCT, `fcstd` refused on Fusion), emitter unit test with the `f3d` entry. The two `fcstd` census failures (gen-19, gen-50) are gone: gen-19 builds on both kernels.

### 3. Appendix A2 and the probe
`scripts/fusion-appendix.py [--check]` fills the owner's markers: A2.1 the probed types (count per type of properties, methods, values), A2.2 the profile rows grouped by word with their seam terms and receipts, A2.3 the "Fusion (Parasolid) — findings" list quoted verbatim (blockquote, not rewritten). `--check` also fails on an `adsk.*` name in `crates/cad-fusion/src` or the add-in that is outside the pinned schema. In check-item (stage `fusion-appendix`). Only the generated region and Appendix F's one gloss row of the owner's V&S changed.
**The T5.1 probe re-run on Fusion 2706.1.17** with the 13 names added — `Matrix3D`, `ObjectCollection`, `Vector3D`, `TemporaryBRepManager`, `BooleanTypes`, `DesignTypes`, `DimensionOrientations`, `ExtentDirections`, `FeatureOperations`, `PatternDistanceType`, `DistanceExtentDefinition`, `Curve3DTypes`, `SurfaceTypes` — plus two the add-in itself uses (`CustomEventHandler`, `DocumentTypes`) that the new check found: **47 types, 1069 members** (was 32 / 940); the original 32 are byte-identical to the earlier probe (same version). All 15 resolved. A count to correct against the dispatch: the profile file has 111 rows (114 lines with the header and two notes).

### 4. The record table (Fusion 2706.1.17, `conformance/fusion-2706.1.17.facts`, re-recorded once)
Re-recorded because the emitter changed in R4 boxes 3–5 and R5; Mac on AC power (100%). **14,660 facts, 102 designs — identical to the previous record in every fact except `seconds`** (83 lines changed, all `seconds`). So the pad direction, the export code, the no-op cut and `native` moved no fact of either corpus. The compare against OCCT's 1.1.4 files is the shared-facts test.

### 5. Shared facts
`shared_facts` 8/8, no exception: the board's counts under each profile, volumes to tolerance, interfaces, interference and distances equal on both kernels over both corpora.

### 6. The census, final (60 generated designs, seed 20261024, depth 14; `target/fusion-out/profile-census-{,designs,classes,failures}.tsv`)
Built: **Fusion 41, OCCT 35.** 0 contradicted. Both fail: 18. Fusion-only fail: 1 (gen-10). OCCT-only fail: 7. The progression 9 → 23 → 28 → 39 → 46 → 41 reads down at the end by design: the 46 included 9 designs carrying a cut that meets no body, which both kernels now refuse; the census's "Built" for them was a silent lie on OCCT (ruling 1).
Failures on Fusion by class (each also fails on OCCT unless stated): `Body` (a boss on nothing: two solids) ×3 (gen-24, 27, 43); refused at check C0041 ×3 (gen-7, 17, 34), C0089 ×1 (gen-2), **C0090 ×9** (gen-4, 5, 11, 15, 25, 38, 49, 56, 59 — gen-49 fails on OCCT by an unbalanced ledger first); kernel refusals: `ASM_WIRE_SELF_INTERSECTS2` (gen-10, **Fusion only**: the tangent Ø20 hole, catalogued), `ASM_BL_UNFIN_SHEET` (gen-36, an 11 mm chamfer on an 8 mm wall) and `ASM_BL_CAP_COMPLEX` (gen-57) — the last two fail on OCCT too. Per design, both kernels' failures are in `profile-census-failures.tsv` (rows prefixed `OCCT:`).
The terms that held, over every step of the designs that built: chamfer 19 steps (9 settled by the kernel), fillet 18 (2), pad 4-line 47, pad circle 13, pattern 2, pocket 4-line 12, pocket circle 99 (56 settled).

### 7. `Unseamed.verified()` set to true
Conditions as ruled: nothing is contradicted (census 0; the record's facts unchanged; shared facts equal) and every built step holds (no count, volume or STEP disagreement at any step that built on Fusion). The unbuilt designs are refusals the board predicts (C-codes), a boss on nothing, or a kernel refusal — none a disagreement of a built step. `Unseamed` doc comment and its unit test updated; the census still asserts `verified ⇒ contradicted = 0`.

### 8. The seven designs OCCT fails and Fusion builds, for the register (ruling 4; not diagnosed)
gen-13 (`Body` invalid shape on OCCT at ft6), gen-20, gen-21, gen-23, gen-40, gen-45, gen-50 — OCCT's invalid shapes or unbalanced ledgers; gen-49 left this list (now C0090 on Fusion too). Failure text per design in `profile-census-failures.tsv`. Candidates for the T5 exit's register run and Appendix A's traps.

### 9. Traps and findings for Appendix A
- A file read back as a channel (R4 box 1; `sent.py`); named in the V&S findings already.
- **A cut's no-op status is not in the facts**: equal consecutive Euler counts do not mean a no-op (a through hole enlarged leaves the counts as they were); I first used it as the detector and it gave a false hit (gen-52). The per-step STEP files compared byte-for-byte (past the header) are the test that found the six.
- `ExportFormat` carried FreeCAD's format in the substrate-independent lexicon; `native` is the fix. The rule-8 scan covers `.dsl` files: the typed message cannot name the other kernel's product (ruling 3 wrote "FreeCAD's own format on another kernel"; the message says "the document of another kernel").

## Files
crates/cad-vocab/src/pack/boolean.rs, feature.rs, drawing.rs, drawing.dsl; crates/cad-vocab/src/problem.rs, types.rs; crates/cad-vocab/tests/walk/mod.rs (the generator's `native`); crates/cad-board/src/drawing/sheet.rs, delta.rs, board.rs; crates/cad-lower/src/lower.rs; crates/cad-engine/src/build.rs, deliver.rs; crates/cad-fusion/src/emit.rs; crates/cad-engine/tests/holes.rs, fusion_loop.rs; substrate/fusion/probe.py, substrate/fusion-2706.1.17.json; scripts/fusion-appendix.py (new), scripts/check-item.sh; public-api/cad-board.txt, budgets.txt (cad-board 359 → 362, reason beside the line); V&S Appendix A2 (generated region) and Appendix F (one gloss); conformance/fusion-2706.1.17.facts. Commits 0408867, 2887e6e.

## Tests
check-step green on each commit (157 s, 141 s; the first, which touched cad-board and cad-vocab, 773 s). Live (CAD_FUSION=1, `--test-threads=1`): the census 162 s final. check-item once: **check-item once, green, 97 s** (11 stages: check-all 64, conformance 25, demos 2, lexicon-appendix 3, the rest ≤ 1 s; warm run cache). An earlier run (128 s) failed only the euler-catalogue stage — Appendix B prints `verified` for the Unseamed rows once the flag is set; regenerated and committed, then the whole of check-item re-run..

## Deviations (with reasons)
- The detail text of C0090 on the second round names "holes already cut", not the first check's "plane the material is beyond"; the message tail was reworded for both.
- cad-board's budget rose by 3 functions (native extension plumbing); public API names, not a new word.
- The typed message for `fcstd` on Fusion does not say "FreeCAD" (Law 8 / the rule-8 scan covers all but `cad-freecad`).
- The 13 pinned names became 15 (two the add-in uses, found by the new check).
- The census assertion remains an implication; the dispatch's "114 rows" is 111 (plus header and notes).

## Open questions
1. gen-10: Parasolid's tangent-cut refusal stays a Fusion-only failure as ruled (no nudge, no board rule). Nothing to ask; stated.
2. A chamfer-size-against-wall rule (gen-36, 57) goes to the register's proposals at the exit as ruled; none written here.
3. `cuts_air` judges circles only; a rectangular pocket entirely inside an earlier cut is not judged (kernel's to say). Extend if a corpus design needs it?
4. The seven OCCT-only failures (item 8) need a diagnosis item, if you want them before the register run.

## Cleanup
`target/` kept (12 GB; 547 GB free, over the 200 GB line, so no `cargo clean`). Removed: /tmp scratch (`/tmp/sc`, probe/fact backups, a source backup) and `target/engine-out/zz`; the scratch test file `zz_scratch.rs` was deleted before the first commit. Fusion's per-run output under `target/fusion-out/` is kept for the next session. No other repository touched.
