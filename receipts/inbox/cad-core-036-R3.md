## ID

cad-core-036-R3 — T5.5 box 2, the record (dispatch EOP-DISPATCH-CAD-T5, rulings on cad-core-036-R2, aba0033). Commit `382c55d`. This receipt is the T5.5 exit evidence.

## Done

**1. The record, one timed run over both corpora.** `scripts/conformance.sh --substrate fusion --record` (under `caffeinate -dims`; one tollgate; nothing else built while it ran):

| | Fusion 2706.1.17 | FreeCAD 1.1.4 (headless, run cache off) |
| --- | --- | --- |
| both corpora, 102 designs, wall | **522 s** (the committed record; a first record before items 2 and 3 took 516 s) | **456 s**, 0 facts differ |
| T6 corpus, 53 designs (`seconds` summed) | 143.8 s | — (not split by the runner) |
| toolroom corpus, 49 designs (`seconds` summed) | 373.1 s | — |
| the three slowest | `toolroom-lathe-made` 204.2 s, `toolroom-lathe` 54.6 s, `lathe` 46.8 s | — |
| facts | 14660 in `conformance/fusion-2706.1.17.facts`; a `seconds` fact per design (102), never compared | OCCT keeps none |
| status | built 98, partial 3, failed 1 — **the same 102 statuses as OCCT's** (the one failed is `spindle-housing-plugged`, refused by the board's own check on both) | built 98, partial 3, failed 1 |

Before reuse (R2) the made file alone took 3910 s; the whole record is now 8.7 minutes.

**2. `cad-inspect` on Fusion's exports in the assembly loop.** The assembly script writes the top document's bodies as `<assembly>.step` (a sub-assembly is inside its parent's and writes none). After the kernel's report is read, the loop reads that STEP through `cad-inspect` (`step_holds_assembly`, `crates/cad-engine/src/assembly.rs`) and holds it to the report: at least one solid per instance (a sub-assembly stands as its parts), and the solids' volumes summing to the instances' reported volumes to 0.01 mm³ (a volume cad-inspect cannot compute is not compared). A disagreement is `Failure::StepContradicts`. OCCT writes no assembly STEP, so its path is unchanged. All 17 assemblies pass, volumes as OCCT's. Cost: the 17 designs went from 400.6 s to 429 s (+7 %, the export per document; the travel documents export too). The made parts inside an assembly were already held to their STEPs by the part loop (`step_agrees`).
Two of my first guesses were wrong and the first run said so: "solids = instances" (a sub-assembly is several solids: `drive` 4 against 3) and "STEP volume = `assembly` volume" (the assembly's figure leaves a placeholder's envelope out; the STEP carries the instances' own) — the check compares what each side measures.

**3. The facts file reads Fusion's STEPs.** `inspect.*` was empty on Fusion (1204 `…missing: no solid of its name`: Fusion writes a file a step, `<step>.step`, not one file of named solids). `inspect_file` now falls back to the step's own file, and `conformance_facts_on(profile, …)` reads the counts against the B-rep on the kernel's profile (seams, and a seam ending inside an edge, are the difference, not a disagreement). The record has 1491 `inspect…agrees` facts, all `yes`, none `missing`.

**4. The shared-facts test** (`crates/cad-engine/tests/shared_facts.rs`, no Fusion, 8 tests): the two facts files hold the same 102 designs; status, liveness, `needs-rehearsal`, body solids and validity are equal; body volume, box, mass, instances, assembly and frames are equal to 1e-3 mm or 1e-5 relative (all 600+ of them); the counts of every step under each profile; interfaces resolved alike (state and how many elements; each kernel names its own faces); interference equal; dimensions; digests each kernel's own (Fusion has no `fcstd.*` or `export.*`; OCCT has no `seconds`). Where the two kernels differ, the test names it and asserts exactly that set:
 - **Counts.** Faces, shells, genus and solids are equal on every step and each kernel's counts balance (Euler–Poincaré). On the steps both kernels *predicted*, the difference is a periodic wall's seam and nothing else (edges −k, loops +k): 150+ steps, 100+ with a seam. **Five predicted steps also drop two vertices** (`drive-pulley` and `motor-pulley` `keyed`, `spindle` `bolted`, `keyed`, `slotted` — a pocket across a turned wall); they are listed by name in the test, which fails on one more or one fewer. Steps *settled* by a kernel are held to faces, shells, genus, solids and balance only; their vertices and edges are each kernel's own.
 - **Volume two shapes have in common** (interference): equal to 1e-4 relative (worst pair 7.6e-5, `toolroom-lathe-made` `two-plane` `carrier-1` / `rear-cassette-1`: 242068.7 against 242050.2 mm³).
 - **A finding, found by this test:** two *nested* distances differ between the kernels, in `toolroom-lathe-made` and each of its variants: `qsm-1`'s `back-stage-wheel` to `coarse-selector` 3.0 mm (OCCT) against 5.0 mm (Fusion), and `housing-1` to `coarse-selector` 53.37 against 59.0 mm. The overlap volumes of those pairs agree and `touching false` agrees. Not diagnosed. The Fusion distance is measured on copies of the sub-assembly's bodies (proxies cannot be measured); which kernel is right is not known — I did not measure by hand.
 - **Dimensions:** 37 dimension facts are `None drawn None` on Fusion (no drawing office, W0007) against a value drawn on OCCT; they are checked to be exactly that and nothing else.
 Red-then-green: written against the real files; the first run failed three tests on real differences (settled counts, face names, one overlap volume), which became the named exceptions and tolerances above. No hand-made red fixture.

**5. The version-refusal test.** The refusal moved from the runner's `main` into `cad_engine::api::conformance::fusion_record(dir, version, record)`; the runner calls it (`conformance: Fusion 2707.0.1 has no facts record … refused … --record`, exit 2, before any build). Three tests in `conformance.rs`: a version with a record is read; one with none is refused and named; a recorded run adopts it. (Public API +2, `conformance_facts_on` and `fusion_record`; budget 60 → 62.)

**6. The profile-term census** (`crates/cad-engine/tests/profile_census.rs`, live, `#[ignore]`): the 60 designs the tier-3 walk generates (seed 20261024, depth 14, the differential run's), each built on Fusion and on OCCT, every step held to the board's prediction on the profile Fusion reports and to the STEP Fusion wrote. **`Unseamed.verified()` stays false.** The terms do not hold across the generated designs: **9 of 60 designs are `Built` on Fusion against 42 of 60 on OCCT.** The failures on Fusion, by class (`target/fusion-out/profile-census-classes.tsv`; per design `…-designs.tsv`):

| Class on Fusion | Designs | Also on OCCT |
| --- | --- | --- |
| a STEP vertex ends a seam inside no edge of the B-rep, at a `pocket` | 24 | 0 |
| the same, at a `pad` | 1 | 0 |
| counts contradicted at a `pad` (predicted − Fusion = exactly one boss's delta) | 6 | 0 |
| the kernel refuses a through-all extrude ("body not found to extrude through") | 5 | 0 |
| a feature not built, "No target body" | 2 | 0 |
| the kernel refuses a fillet/chamfer (`ASM_BL_UNFIN_SHEET`) | 1 | 0 |
| the kernel refuses (`ASM_WIRE_SELF_INTERSECTS2`) | 1 | 0 |
| an `export` word's STL / STEP file not written | 6 / 2 | 0 |
| refused at check (`C0041`, a lost reference) | 3 | 3 — the board's, not the kernel's |

 What I know of each, and what I do not:
 - *Seam end inside no edge* (25 designs): checked by arithmetic on one (`gen-2`): the STEP vertex lies on the intersection curve of two orthogonal bores (44.5, 13.0167, 38.5 is on the Ø18 and Ø10 cylinders). The loop's geometric test (`split_edges`) reads lines and circles only; the saddle edge is `Curve::Other`, so a seam that ends on it can never pass. I believe this is the check's blind spot and not a kernel difference; I did not check the other 24 by hand. It is the term a cross-bore would earn.
 - *Counts contradicted at a pad* (6): all six are a `pad` from a sketch on a side face (`front-of`, `back-of`, `left-of`), and in each the Fusion counts equal the body without the boss. The boss is absent or not joined. I have not looked at the volume, so "the pad goes the wrong way" is a hypothesis.
 - *Through-all, no target body, fillet, self-intersection, exports*: Fusion-only; not diagnosed. The exports are the `export` word, which the Fusion path does not emit (the build says "no file was written", loud, Law 8).
 The terms that did hold (`target/fusion-out/profile-census.tsv`, over the designs that built): `pad` of a 4-line profile (9 steps), `pad` of a circle (2), `pocket` of a 4-line profile (2), `pocket` of a circle (17 steps, 9 designs), `fillet` (5), `chamfer` (7) — none contradicted. The test asserts `Unseamed.verified() == (nothing contradicted)`, so the flag cannot be set while this table stands. **The exception named: not one term but the walk's reach — a cross-bore's seam end, a pad off a side face, and the Fusion-only refusals.**

**7. Appendix A's Fusion section: the owner's.** `docs/eop/*` is the owner's and Appendix A is generated from FreeCAD source by `substrate-map.py`; there is no Fusion source to generate from. I changed neither (`substrate-map.py --check` passes in check-item). The V&S already has "Fusion (Parasolid) — findings" under Substrate findings. What a section could be generated from, offered for the owner: `substrate/fusion-2706.1.17.json` (32 Fusion types, 940 members, pinned by the T5.1 probe) and `substrate/fusion-2706.1.17.profile` (114 rows: pocket through 27, pad 16, revolve 9, pocket to depth 9, groove 9, …, each with its B-rep and STEP counts and receipt). **A finding for it:** 13 Fusion API names the scripts use are outside the pinned list — `Matrix3D`, `ObjectCollection`, `Vector3D`, `TemporaryBRepManager`, and the enums `BooleanTypes`, `DesignTypes`, `DimensionOrientations`, `ExtentDirections`, `FeatureOperations`, `PatternDistanceType`, `DistanceExtentDefinition`, `Curve3DTypes`, `SurfaceTypes`. The pin was made before the assembly path; Fusion's schema is not checked for them.

**8. The register over both corpora.** `register.py collect` (release `cad-mcp`, OCCT builds of the 53 + 49 examples, 827 s including the release build) and `report --version 0.5` per corpus, once on OCCT's facts and once on Fusion's (the toolroom's names stripped of their directory). Reports are in `target/register/fusion/`; nothing applied, no proposals file written (`proposals` is check-exit's). The builds read the same: 53 (51 built, 1 failed, 1 partial) and 49 (47 built, 2 partial) on both; kernel calls 249 → 222 and 355 → 342 on Fusion (no drawing round-trips); T6 proposals 0 on both; toolroom proposals 5 on OCCT and **6 on Fusion** — Fusion's histories give a fourth step of a four-circle through pocket (+8,+12,+4,+12,0,+4) in four classes, which on OCCT is two designs on one blank and "too thin". The "families" count per pattern is higher on Fusion because a family is the kernel's own shape hash. The delta rows otherwise agree across kernels.

**9. check-item once** (after the commit): green, **128 s** total (check-all 89 s, conformance 25 s; warm run cache). check-step before the commit: green, 96 s.

## Files

`crates/cad-fusion/src/emit/assembly.rs` (the assembly STEP); `crates/cad-engine/src/assembly.rs` (`step_holds_assembly` + 4 tests); `crates/cad-engine/src/conformance.rs` (`conformance_facts_on`, per-step file fallback, seam-aware `agrees`, `fusion_record` + 3 tests); `crates/cad-engine/src/lib.rs`; `crates/cad-engine/examples/conformance.rs`; `crates/cad-engine/tests/shared_facts.rs` (new); `crates/cad-engine/tests/profile_census.rs` (new, live); `crates/cad-engine/tests/impact.toml` (regenerated); `public-api/cad-engine.txt`, `public-api/budgets.txt`; `conformance/fusion-2706.1.17.facts` (new). Not touched: `docs/eop/*`, any `.cad`, any word.

## Tests

Offline: shared_facts 8; `step_holds_assembly` 4 (red shown by widening the tolerance: the volume test fails); `fusion_record` 3. Live (`CAD_FUSION=1`, `#[ignore]`): `the_seventeen_through_the_loop` (17 `Built`/`Partial` as OCCT, volumes equal, each assembly STEP held); `profile_census` (passes, 152 s: it asserts `Unseamed.verified()` equals "nothing contradicted"; the flag is false and 31 designs are contradicted, so they agree; its first form, "no contradictions", failed with 31 and is the finding — a run that set the flag while the table stood would fail). check-step 96 s green; check-item 128 s green.

## Deviations (with reasons)

1. **The Mac was on battery, not mains**, at the start and the end of the record (`pmset`: "Battery Power", 100 %, 3 h 41 min remaining); I cannot plug it in and did not stop to ask. Awake throughout (`caffeinate -dims`); load average 3.7 at the start from other processes. The seconds are therefore indicative, and the record's *facts* are unaffected (`seconds` is never compared). Re-run on mains if the 522 s is to be quoted as the tollgate figure.
2. **Two record runs**, not one: the first (516 s) was taken before I found the `inspect.*` facts empty on Fusion and added the assembly STEP; the committed record is the second (522 s). Both timed.
3. **Code before fixtures** for the assembly STEP check and the census (tests followed; the red for `step_holds_assembly` by mutation, for the shared-facts test by the real files).
4. The FreeCAD comparison figure is one run of the headless runner, run cache off, as a cold figure; it includes the runner's own start. The runner does not split it by corpus.
5. The census builds 60 designs, not more: it is the differential run's default, and what Appendix B is drawn from.
6. The shared-facts test's tolerances (1e-3 mm / 1e-5; 1e-4 for overlap volumes) and its named exceptions are mine, set by the data; ruled values replace them.
7. Appendix A not edited (above). `check-exit` and the register's `proposals` not run (exit tier).
8. Cleanup: removed 479 `cad-fusion-*` scratch entries from `$TMPDIR` (older test port files and stand-ins, 2.3 MB), the stray `crates/cad-engine/target` and `/tmp` logs; `target/` kept (565 GB free, over the 200 GB line); `target/fusion-out/` (census tables) and `target/register/` kept for the owner to read.

## Open questions

1. **The census says Fusion builds 9 of 60 generated designs against OCCT's 42.** T5's exit reads "the volume and differential runs on both". Is that a T5.5 item (fix the classes above, in what order) or a T5.6 list? My order by designs unblocked: the seam-end check on intersection edges (25, probably the check and not the kernel), a pad off a side face (6), through-all (5), exports (8), the rest (4).
2. Should the check learn `Curve::Other` (an intersection edge) in `split_edges`, or is a seam ending on a saddle edge a profile term to catalogue first? The ruling "catalogued, never inferred" argues for the arithmetic, per edge, from the geometry.
3. The two nested distances (3.0 against 5.0 mm; 53.37 against 59.0): which kernel is right? A hand measurement of the two pairs would say; Fusion's is measured on copies in the proxy's space.
4. Appendix A's Fusion section: yours; the generated inputs are named in item 7. And the 13 names outside the pinned schema: pin them (a T5.1 follow-up) or leave?
5. The battery: re-run the record on mains for the quoted figure?
