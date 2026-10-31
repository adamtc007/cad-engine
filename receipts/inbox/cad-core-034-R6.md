## ID
cad-core-034-R6 — dispatch EOP-DISPATCH-CAD-T5, row T5.4a box (ii), tranche T5, on the rulings on cad-core-034-R5 (2026-10-31, `05bc9d5`). Branch main, code `78f99f5` (parsers) and `8c06830` (Fusion kernel), not pushed. **Stopped at the box, with one part not met as asked: on Fusion's own B-rep counts neither design finishes the loop.**

## Done
**The parsers moved and changed nothing: conformance 0 differ on both corpora. Fusion implements `Kernel` and both designs run through the build's loop live, unchanged source. Read by B-rep counts, the loop stops with `Mismatch` at every cylinder step, because the board still predicts on the OCCT profile until box (iii). Read by the STEP's counts, both finish `Built`.** `git diff 70e9437 -- examples crates/cad-vocab/src/pack` is empty; no Law 13 halt.

### The loop, live (`crates/cad-engine/tests/fusion_loop.rs`, verbatim)
On the B-rep, what the ruling holds the kernel to:

    plate B-rep: Failed rounds 1
    plate B-rep: Mismatch { feature: "hole", predicted: Facts { solids: 1, euler: Euler { vertices: 10, edges: 15, faces: 7, loops: 9, shells: 1, genus: 1 } }, reported: Facts { solids: 1, euler: Euler { vertices: 10, edges: 14, faces: 7, loops: 10, shells: 1, genus: 1 } } }
    spindle-housing B-rep: Failed rounds 1
    spindle-housing B-rep: Mismatch { feature: "bore", predicted: ... edges: 15 ... loops: 9 ..., reported: ... edges: 14 ... loops: 10 ... }
    spindle-housing B-rep: Mismatch { feature: "hole1", predicted: ... edges: 18 ... loops: 12 ..., reported: ... edges: 16 ... loops: 14 ... }
    spindle-housing B-rep: Mismatch { feature: "hole2", predicted: ... edges: 21 ... loops: 15 ..., reported: ... edges: 18 ... loops: 18 ... }
    spindle-housing B-rep: Mismatch { feature: "hole3", predicted: ... edges: 24 ... loops: 18 ..., reported: ... edges: 20 ... loops: 22 ... }
    spindle-housing B-rep: Mismatch { feature: "hole4", predicted: ... edges: 27 ... loops: 21 ..., reported: ... edges: 22 ... loops: 26 ... }

(The housing's lines are shortened at the `...`; vertices, faces, shells and genus are equal on each, and the test asserts that.) Each difference is exactly the seam term, one per wall so far. The pads pass.

On the STEP's counts, cad-inspect reading the file Fusion wrote for each step (a test-only wrapper, Deviation 1):

    plate STEP: Built rounds 1 failures []
    plate STEP: valid true solids 1 volume 7214.6018 bbox [40.0, 20.0, 10.0], OCCT volume 7214.6018 bbox 40.0000,20.0000,10.0000, kernel Some("2706.1.17")
    spindle-housing STEP: Built rounds 1 failures []
    spindle-housing STEP: valid true solids 1 volume 488538.0605 bbox [120.0, 80.0, 60.0], OCCT volume 488538.0605 bbox 120.0000,80.0000,60.0000, kernel Some("2706.1.17")

Every step reads `Predicted`. Neither design needs a round beyond the first, and neither reads a face, so no reference has been resolved on Fusion yet: that is box (iv).

### Fusion's report, the plate (`cad-fusion` example `build`, through the worker, verbatim)

    RESULT kernel.version=2706.1.17
    RESULT sketch.outline.solve=0
    RESULT sketch.outline.fully_constrained=True
    RESULT sketch.outline.frame=0.0,0.0,0.0|1.0,0.0,0.0|0.0,1.0,0.0
    RESULT sketch.outline.profiles=1
    RESULT sketch.outline.curves=4
    RESULT sketch.bore.solve=0
    RESULT sketch.bore.fully_constrained=True
    RESULT sketch.bore.frame=0.0,0.0,10.0|1.0,0.0,0.0|0.0,1.0,0.0
    RESULT sketch.bore.profiles=1
    RESULT sketch.bore.curves=1
    RESULT feature.pad.bodies=1
    RESULT feature.pad.health=0
    RESULT feature.pad.message=
    RESULT feature.pad.state=ok
    RESULT feature.pad.reference_live=True
    RESULT feature.pad.isSolid=True
    RESULT feature.pad.shells_closed=True
    RESULT feature.pad.valid=True
    RESULT feature.pad.solids=1
    RESULT feature.pad.vertices=8
    RESULT feature.pad.edges=12
    RESULT feature.pad.faces=6
    RESULT feature.pad.wires=6
    RESULT feature.pad.shells=1
    RESULT feature.pad.step_written=True
    RESULT feature.hole.bodies=1
    RESULT feature.hole.health=0
    RESULT feature.hole.message=
    RESULT feature.hole.state=ok
    RESULT feature.hole.reference_live=True
    RESULT feature.hole.isSolid=True
    RESULT feature.hole.shells_closed=True
    RESULT feature.hole.valid=True
    RESULT feature.hole.solids=1
    RESULT feature.hole.vertices=10
    RESULT feature.hole.edges=14
    RESULT feature.hole.faces=7
    RESULT feature.hole.wires=10
    RESULT feature.hole.shells=1
    RESULT feature.hole.step_written=True
    RESULT body.count=1
    RESULT body.reference_live=True
    RESULT body.isSolid=True
    RESULT body.shells_closed=True
    RESULT body.valid=True
    RESULT body.solids=1
    RESULT body.vertices=10
    RESULT body.edges=14
    RESULT body.faces=7
    RESULT body.wires=10
    RESULT body.shells=1
    RESULT body.volume=7214.6018
    RESULT body.coms=7214.601837:20.870898,10.000000,5.000000
    RESULT body.bbox=40.0000,20.0000,10.0000
    RESULT body.bounds=0.0000,0.0000,0.0000,40.0000,20.0000,10.0000
    RESULT step.written=True
    fusion 2706.1.17 ok true seconds 0.501 resent 0

## Files
- Moved: `crates/cad-freecad/src/{counts,topology}.rs` to `crates/cad-lower/src/`. `crates/cad-lower/src/{kernel,lib}.rs`: the contract in the trait's doc, `api::kernel` grows. Importers repointed in `crates/cad-engine/src/{build,realise,outcome,assembly}.rs` and `crates/cad-freecad/tests/{from_source,rehearsal}.rs`.
- Fusion: `crates/cad-fusion/src/{emit,oracle,lib}.rs` (`FusionKernel`), `tests/fusion.rs`. New `crates/cad-engine/tests/fusion_loop.rs`; `crates/cad-engine/Cargo.toml` (dev-dependency), `Cargo.lock`, `tests/impact.toml`.
- Gate: `scripts/gate-lib.sh`, `scripts/check-step.sh`, `scripts/check-exit.sh`; `public-api/{cad-lower,cad-freecad,cad-engine,cad-fusion}.txt`, `budgets.txt` (cad-lower 21, cad-fusion 19).

## Tests
check-step green on both commits: 688 s (`cad-engine` 639 s) and 85 s. Conformance, the one run this prompt names, on the final code, 7 min 2 s: **t6 48 examples, 0 facts differ; toolroom 49 examples, 0 facts differ.** The salt's file list changed, so it should not have been answered from earlier runs; I did not count store hits. Live, not a gate, `CAD_FUSION=1`: `fusion_loop` 4 passed in 5.90 s, `cad-fusion`'s `fusion` 3 passed in 1.72 s. check-item not run: the item is not ended. check-exit not run; no gate started Fusion.

Cleanup: nothing needed cleaning. 591 GB free, so `target/` is kept; the live STEP files are under `target/fusion-out`.

## Deviations
1. **"Through the loop" is met on the STEP's counts, not on the B-rep's.** A B-rep run cannot finish before box (iii) retires `IN_USE`. I did not do (iii) out of turn, and did not make the kernel report STEP counts, which R4 OQ1b ruled against. `FusionKernel` reports the B-rep. The first two tests hold the `Mismatch` to the seam term and are this box's red for (iii), which should flip them. The `Built` result comes from a wrapper in the test that overwrites the counts: it proves the rest of the loop (health, frames, validity, kernel facts) and is not a path in the product. The existing `build_file_from_step` was not usable: it wants one STEP holding a named solid per step.
2. **`solve` is printed as 0 with no solver behind it.** Fusion gives no solver code, the loop fails a sketch without the key, and the script reaches that line only if Fusion accepted every constraint. It says less than FreeCAD's. `fully_constrained` beside it is Fusion's own and read True. `dof` is not printed: Fusion gives no number, and the loop records none.
3. **`valid` is `isSolid` and closed shells**, the two ruled reads a body can answer alone. The Euler ledger is held by the loop's comparison; volume against a prediction and cad-inspect on the tip are not in the loop's check on Fusion yet (the wrapper test compares volume with OCCT's itself).
4. **A sheet will fail the loop on Fusion.** `health` wants `drawing.<name>.state` of every sheet, and the script prints none; `draws()` false covers only SVG and PDF. Plate and housing have no drawing, so this has not fired. The W0007 ruling needs carrying into the loop when a design with a sheet comes up.
5. **Fusion's report keys changed:** `loops`/`lumps`/`volume_cm3`/`bounds_cm`/`fusion.version` became `wires`/`solids`/`volume`/`bounds`/`kernel.version`, in millimetres, the script doing the ×10. Earlier receipts quote the old names.
6. **Scripts not named by the prompt:** the store's salt now leaves out `cad-lower/src/{kernel,counts,topology}.rs`, because its stated rule excludes parsers and the blanket `find` would have swept them in, and the self-test's check followed. check-exit's "fusion live" stage now also runs `fusion_loop`, single-threaded; it has not been run.
7. **Correction to my R5 report:** I said the files that salt the store did not change. They did: the new `cad-lower/src/kernel.rs` fell under that `find`. Box (i)'s 0 differ stands, and likely came from fresh runs, not the store.
8. **Moved code still carries FreeCAD's semantics in neutral ground:** `topology`'s `FAC`/`XTR`/`CUT` tags and the hex decode, as ruled to wait for (iv). Two comments no longer name FreeCAD; the logic is byte-unchanged.
9. **Your commit `09f0136` carries my two `git mv`s,** left staged while I worked, as with `4097237`. So `09f0136` alone does not build; `78f99f5` restores it. I did not rewrite your commit. It adds a T8 candidate and does not touch T5.4a.

## Open questions
1. Box (iii): does the B-rep `Mismatch` being red for (iii), with the wrapper test deleted once the B-rep run is `Built`, fit your reading of (ii)? Proposed: yes, and I proceed that way on "go".
2. Which report key says what the ruling's seam comparison needs? Proposed for (iii): `FusionKernel` reports the B-rep under `feature.*` and the emitter's per-step STEP stays on disk, with the loop reading it through cad-inspect, so each step holds both.

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: no money or universe.

## Box time
About 26 minutes by the clock from the ruling's commit (13:01), of which 18 were gates and conformance.
