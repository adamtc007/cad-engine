## ID
cad-core-034-R4 — dispatch EOP-DISPATCH-CAD-T5, row T5.4, tranche T5, on the rulings of 2026-10-31 (`ba4d1b3`). Branch main, not pushed. Commits: rulings carried `fdbbee2`, blind pocket and housing `6deb6c6`. **Stopped at the box, with most of the ruled list not done: of the seven words, only the blind pocket landed.** The next words cannot be reached by a word's emitter alone (OQ1).

## Done
**`spindle-housing.cad`, unchanged, builds on Fusion 2706.1.17 with volume and box equal to OCCT's.** `git diff 70e9437 -- examples crates/cad-vocab/src/pack` is empty; Law 13 was not triggered. That design needs no new word: it is pads and through pockets. Blind pocket landed red→green. Hole, chamfer, datum, bolt layout, revolve and turned frames did not.

**What stopped the list:** 17 of the 48 files in `examples/` do not lower without a kernel round. 16 stop at `NoFrame` (a sketch on a face takes its frame from the kernel's report of that face), and `spindle-housing-choice` stops at `UnresolvedEdges`. The chamfer's edge names come from a Resolved reference in the same way. That is the build's round loop in `cad-engine`, reached today only through `Kernel`. Every other housing (`-blind`, `-dressed`, `-patterned`), `headstock-housing` and `spindle` are in that 17, so the words they use cannot be proven on their own designs until the loop reaches Fusion.

### The housing, beside OCCT (live test output)
    spindle-housing  volume  Fusion 488538.0605                 OCCT 488538.0605
    spindle-housing  bbox    Fusion 120.0000,80.0000,60.0000    OCCT 120.0000,80.0000,60.0000

| Step | B-rep (V,E,F,L,S,G) | STEP | Seam term | OCCT predicted |
|---|---|---|---|---|
| pad | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | (8,12,6,6,1,0) |
| bore | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,−1,0,+1,0,0) | (10,15,7,9,1,1) |
| hole1 | (12,16,8,14,1,2) | (12,18,8,12,1,2) | (0,−2,0,+2,0,0) | (12,18,8,12,1,2) |
| hole2 | (14,18,9,18,1,3) | (14,21,9,15,1,3) | (0,−3,0,+3,0,0) | (14,21,9,15,1,3) |
| hole3 | (16,20,10,22,1,4) | (16,24,10,18,1,4) | (0,−4,0,+4,0,0) | (16,24,10,18,1,4) |
| hole4 | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,−5,0,+5,0,0) | (18,27,11,21,1,5) |

Each STEP tuple equals OCCT's on every step, and the seam term grows by one for each cylinder wall. The tip's seams are 5 on the OCCT record; the term above measures the same 5 from Fusion's own export.

**Fusion's report, the housing's tip (verbatim):**

    RESULT body.count=1
    RESULT body.reference_live=True
    RESULT body.isSolid=True
    RESULT body.shells_closed=True
    RESULT body.vertices=18
    RESULT body.edges=22
    RESULT body.faces=11
    RESULT body.loops=26
    RESULT body.shells=1
    RESULT body.lumps=1
    RESULT body.volume_cm3=488.5380605240564
    RESULT body.bounds_cm=0.0,0.0,0.0,12.0,8.0,6.0
    RESULT step.written=True
    fusion 2706.1.17 ok true seconds 0.677 resent 0

### The word landed: blind pocket
Red: `Unemittable { object: "hole", why: "the word is not written yet" }`. Green, live on a plate with its bore stopped 3 deep:

    blind-circle  volume  Fusion 7764.3806
    blind-circle  bbox    Fusion 40.0000,20.0000,10.0000
    blind-circle  pad     B-rep (8,12,6,6,1,0)    STEP (8,12,6,6,1,0)    seam (0,0,0,0,0,0)
    blind-circle  hole    B-rep (10,14,8,10,1,0)  STEP (10,15,8,9,1,0)   seam (0,-1,0,+1,0,0)

The volume is the expected 8000 − π·25·3. The step's B-rep difference, (+2,+2,+2,+4,0,0), is Appendix B's "blind cut" row for the no-seam profile. That row still reads unverified: the catalogue change costs a 10-minute gate, so it waits for the next box's Appendix B commit. `blind-circle` is an inline design, not an example, because no example with a blind pocket lowers without a round. It has no OCCT record, so its OCCT column is empty.

### The small items
- **Profile rows** now read `(B-rep, STEP, seam term = B-rep − STEP)`, the term computed by the test from a STEP written at each step. Both plate rows are rewritten; the live test holds all 10 rows to what Fusion returns.
- **A sheet** is a `W0007` fact per sheet, `SheetNotEmitted`: "W0007 <sheet>: drawing not emitted (fusion: no drawing office)". The body still emits. Tested with a sheet on the plate, without Fusion. The live test prints the facts and the `build` example prints them. They are not yet counted in a facts file: T5.5 writes that file.
- **check-exit's stage** is now "fusion live", and it runs all three live designs.

## Files
`crates/cad-fusion/src/{emit,oracle,lib}.rs`, `tests/{emit,fusion}.rs`, `examples/build.rs`, `substrate/fusion-2706.1.17.profile`, `scripts/check-exit.sh`, `public-api/cad-fusion.txt`, `public-api/budgets.txt`, this receipt.

## Tests
check-step green on both commits: 8 s and 9 s. Live, not a gate: `tests/fusion.rs` passed, 3 designs in 1.74 s, `CAD_FUSION=1`. check-item not run: the item is not ended. check-exit not run, and no gate started Fusion.

Cleanup: nothing needed cleaning. `target/` is kept (about 596 GB free when last read, in the previous box). The survey below was a throwaway example, deleted and not committed.

## Deviations
1. **Most of the ruled list was not done.** Stopping here rather than bending a word to fit is the reason for OQ1.
2. **`hole` was not attempted.** Reading `cad-lower/src/lower.rs`, `FeatureKind::Hole` lowers to `LowerError::Unsupported`, on any substrate. The corpus's holes are the shop's words (`drill-through`, `blind-bore`), which are pockets on a face and so hit `NoFrame`. This comes from reading the code, not from a run.
3. **`W0007` is defined in `cad-fusion`,** not in `cad-vocab`'s `ProblemKind` beside W0002–W0006, because it is not the checker's fact and the checker knows no substrate. `grep` found no other use of the code.
4. **A STEP is written per step,** more than cad-core-011 OQ2 asked for, because the ruled row needs STEP counts at each step and a tip alone gives only the last.
5. **The survey's count is of lowering, not of readiness.** Of the 48 files, the ones reported as "emits" include assemblies and libraries whose own body is empty (`lathe`, `shop` and others), so that number is not a count of parts ready; I do not quote it.

## Open questions
1. **How do the build's rounds reach Fusion?** The next words all need it. Proposed: Fusion implements `cad-engine`'s `Kernel` trait, so `design()` runs unchanged and Fusion's report supplies each round's frames and shapes. That needs three rulings:
   a. **Crate direction:** `Kernel` is in `cad-engine`, so `cad-fusion` would depend on `cad-engine`, and through it on `cad-freecad`. The cleaner alternative is moving `Kernel` down, which touches `cad-engine`'s surface. Proposed: depend upward for now, since the engine's seam is the point and nothing depends on `cad-fusion`.
   b. **Which counts the rounds predict with:** `KernelProfile::IN_USE` is a constant, OCCT. Fusion's B-rep contradicts it on every cylinder. Ruling 1 of R3 holds the profile against the B-rep, which means passing the profile into the check. The cheaper route is the existing `build_file_from_step`, as Fusion's STEP counts as OCCT predicts, but that would let the rounds pass without the B-rep ever being compared. Proposed: pass the profile.
   c. **Face identity:** `topology()` carries FreeCAD's element-map lineage ("a cut's walls are the faces its own step made"), and Fusion has no such map that I have measured. Proposed: resolve from geometry per step, as the dispatch's `cad-inspect` clause says, and report Ambiguous or Lost where that does not decide it. Law 10 forbids a silent re-bind. This is the part most likely to find a word that does not transfer, and so a Law 13 halt.
2. **Is this a box or a tranche item?** I expect OQ1 to be larger than a word's box. Rule it as its own item on T5.4, with the remaining words after it, in the ruled order?
3. **While that waits:** words that need no kernel round could go on in the meantime (`OnAxis` constraints, arcs, several-loop sketches, revolve: e.g. `bearing-shell`, `spigot-cap`, `drive-cap`). Revolve is ruled after chamfer, so I did not take it out of order. Reorder, or hold?

## R/T
Open questions raised 3 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: no money or universe.
