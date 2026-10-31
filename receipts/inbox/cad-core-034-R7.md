## ID
cad-core-034-R7 — dispatch EOP-DISPATCH-CAD-T5, row T5.4a box (iii), tranche T5, on the rulings on cad-core-034-R6 (2026-10-31, `a437d71`). Branch main, code `766b0d1`, not pushed. **Stopped at the box, with two parts not met as ruled: volume has no board prediction to compare against (Deviation 1), and the ruled fixture for W0007 cannot pass until box (iv) (Deviation 2).**

## Done
**`KernelProfile::IN_USE` is gone. The plate and spindle-housing are `Built` on Fusion's own B-rep from unchanged source, every step `Predicted` on the Unseamed profile and held to its STEP through cad-inspect. OCCT is unchanged: conformance 0 differ on both corpora, and a test.** The STEP wrapper test is deleted. `git diff 70e9437 -- examples crates/cad-vocab/src/pack` is empty; no Law 13 halt.

### The loop, live (`crates/cad-engine/tests/fusion_loop.rs`, verbatim, cut at 230 columns)

    cube-drawing: Failed [Check([Problem { kind: ReferenceRefused { word: "dimension", reference: "cube front-of", why: ReferenceLost(RefId(0), ProducerGone), detail: "lost: its producer `cube` is gone, suppressed or has no shape" }, 
    sheet: Built rounds 1 failures [] not emitted ["drawing"] problems []
    spindle-housing: Built rounds 1 failures []
    spindle-housing: valid true solids 1 volume 488538.0605 bbox [120.0, 80.0, 60.0]; OCCT volume 488538.0605 bbox 120.0000,80.0000,60.0000; kernel Some("2706.1.17")
    spindle-housing: pad Facts { solids: 1, euler: Euler { vertices: 8, edges: 12, faces: 6, loops: 6, shells: 1, genus: 0 } } Predicted
    spindle-housing: bore Facts { solids: 1, euler: Euler { vertices: 10, edges: 14, faces: 7, loops: 10, shells: 1, genus: 1 } } Predicted
    spindle-housing: hole1 Facts { solids: 1, euler: Euler { vertices: 12, edges: 16, faces: 8, loops: 14, shells: 1, genus: 2 } } Predicted
    spindle-housing: hole2 Facts { solids: 1, euler: Euler { vertices: 14, edges: 18, faces: 9, loops: 18, shells: 1, genus: 3 } } Predicted
    spindle-housing: hole3 Facts { solids: 1, euler: Euler { vertices: 16, edges: 20, faces: 10, loops: 22, shells: 1, genus: 4 } } Predicted
    spindle-housing: hole4 Facts { solids: 1, euler: Euler { vertices: 18, edges: 22, faces: 11, loops: 26, shells: 1, genus: 5 } } Predicted
    plate: Built rounds 1 failures []
    plate: valid true solids 1 volume 7214.6018 bbox [40.0, 20.0, 10.0]; OCCT volume 7214.6018 bbox 40.0000,20.0000,10.0000; kernel Some("2706.1.17")
    plate: pad Facts { solids: 1, euler: Euler { vertices: 8, edges: 12, faces: 6, loops: 6, shells: 1, genus: 0 } } Predicted
    plate: hole Facts { solids: 1, euler: Euler { vertices: 10, edges: 14, faces: 7, loops: 10, shells: 1, genus: 1 } } Predicted

The B-rep tuples equal the profile table's on every step. Before this box the same designs reported `Mismatch` at each wall (R6); the prediction moved, the kernel's report did not.

### Fusion's report, the housing's last step and tip (`cad-fusion` example `build`, through the worker, verbatim; earlier steps' lines left out)

    RESULT kernel.version=2706.1.17
    RESULT sketch.bolt4.solve=0
    RESULT sketch.bolt4.fully_constrained=True
    RESULT sketch.bolt4.frame=0.0,0.0,60.0|1.0,0.0,0.0|0.0,1.0,0.0
    RESULT sketch.bolt4.profiles=1
    RESULT sketch.bolt4.curves=1
    RESULT feature.hole4.bodies=1
    RESULT feature.hole4.health=0
    RESULT feature.hole4.message=
    RESULT feature.hole4.volume=488538.0605
    RESULT feature.hole4.state=ok
    RESULT feature.hole4.reference_live=True
    RESULT feature.hole4.isSolid=True
    RESULT feature.hole4.shells_closed=True
    RESULT feature.hole4.valid=True
    RESULT feature.hole4.solids=1
    RESULT feature.hole4.vertices=18
    RESULT feature.hole4.edges=22
    RESULT feature.hole4.faces=11
    RESULT feature.hole4.wires=26
    RESULT feature.hole4.shells=1
    RESULT feature.hole4.step_written=True
    RESULT body.count=1
    RESULT body.reference_live=True
    RESULT body.isSolid=True
    RESULT body.shells_closed=True
    RESULT body.valid=True
    RESULT body.solids=1
    RESULT body.vertices=18
    RESULT body.edges=22
    RESULT body.faces=11
    RESULT body.wires=26
    RESULT body.shells=1
    RESULT body.volume=488538.0605
    RESULT body.coms=488538.060524:60.000000,40.000000,30.000000
    RESULT body.bbox=120.0000,80.0000,60.0000
    RESULT body.bounds=0.0000,0.0000,0.0000,120.0000,80.0000,60.0000
    fusion 2706.1.17 ok true seconds 0.637 resent 0

### What changed
- **Profile:** `Kernel::profile()` is a required method with no default, so a new substrate or wrapper must say what it is. `Headless`, `Persistent` and the test kernels say `Occt`, `FusionKernel` says `Unseamed`, `Counted` passes on what it wraps. `check_on` gives the board `Board::on(profile)`; the board's predictions go through `postcondition_on` with it.
- **Held to both:** `Kernel::step_file` (default `None`, so OCCT does not take this path) names a step's STEP. The loop reads it through cad-inspect: V, F, S, G and solids equal, edges and loops differing by exactly the seams the file holds, volume within 1e-3 mm³. Otherwise `Failure::StepContradicts`, by feature.
- **W0007:** `Kernel::drafts()` false makes the script print `drawing.<object>.state=not-emitted`. The loop takes that as a fact and lists the sheets in `Outcome::not_emitted()`; views, dimensions, marks and sheet exports are not held. Solid exports still are.
- **Notes:** `solve = 0`'s meaning is in the profile file's notes, unimproved. Appendix B's blind cut reads verified (cad-core-034-R4), and its text says the board predicts on the profile its kernel reports.

## Files
`crates/cad-board/src/{board,delta}.rs`, `examples/euler_catalogue.rs`; `crates/cad-vocab/src/{check,lib}.rs`; `crates/cad-lower/src/{kernel,lib}.rs`; `crates/cad-freecad/src/kernel.rs`; `crates/cad-fusion/src/{emit,oracle}.rs`; `crates/cad-engine/src/{build,outcome,cache,realise,rehearse,assembly}.rs`, `tests/fusion_loop.rs`, one line per test kernel in `tests/{engine,instances,realised,references,report,validity}.rs` and `examples/{plates,rounds,scale}.rs`, `tests/impact.toml`; `crates/cad-mcp/src/answer.rs`; `substrate/fusion-2706.1.17.profile`; the V&S's generated Appendix B; `public-api/*` (budgets cad-board 358, cad-engine 58, cad-lower 24, cad-vocab 82).

## Tests
check-step green: 699 s (`cad-engine` 629 s). Conformance, named by this prompt, one run, 6 min 56 s: **t6 48 examples, 0 facts differ; toolroom 49 examples, 0 facts differ.** New without Fusion, in the gate: the board predicts OCCT's (10,15,7,9,1,1) told nothing or told `Occt`, (10,14,7,10,1,1) told `Unseamed`; a sheet from a stub kernel with no drawing office is `Built`; a step passes on `box.step` and fails `StepContradicts` on another solid's file, a missing file and another volume. Live, not a gate, `CAD_FUSION=1`: `fusion_loop` 4 passed in 2.05 s, `cad-fusion`'s `fusion` 3 passed in 3.75 s. check-item and check-exit not run; no gate started Fusion.

Cleanup: nothing needed cleaning. 590 GB free, so `target/` is kept; live STEP files are under `target/fusion-out`.

## Deviations
1. **The ruled volume comparison has no prediction to compare with.** The ruling says "against the board's prediction … as it does on OCCT". For a single part neither exists: the board predicts volume only for an assembly's instances, from the part's own recorded facts, and the part loop reads `body.volume` without comparing it; on OCCT it is held only by conformance's record. I did not invent a volume predictor. What landed instead: each step's B-rep volume against the STEP's volume by cad-inspect, on the loop (a real read, but not a prediction, and skipped where cad-inspect cannot compute one), and OCCT's recorded volume in the live test. See OQ1.
2. **The first drawn example does not build yet.** `cube-drawing`'s dimensions read a face, and Fusion reports no faces before (iv): it fails with `ReferenceRefused`, "lost: its producer `cube` is gone, suppressed or has no shape". That is refusal by name, but the wording is false for this cause: the producer is there and Fusion just printed no `topo.*`. A live test holds it failed, to flip at (iv). The W0007 proof is an inline fixture, `cube-drawing` without its two dimensions, not a corpus design.
3. **`check` and `check_chosen` still predict on OCCT, as does `Board::new()`,** and the free `postcondition`/`Step::delta` are now OCCT's by name. A check that reaches no kernel has none to ask, so `IN_USE`'s value survives there as the `Default`. Consequence: the MCP's check-only answers and `first`'s board in `alternative` speak OCCT counts whatever kernel follows. Only the rounds' board is compared with a kernel.
4. **Assemblies on Fusion are untouched:** `run_assembly` is `NotOffered`, and `check_assembly` takes no profile.
5. **The new failure is not rehearsal-aware beyond placing it:** `StepContradicts` is treated as other kernel failures are at a choice point, unproven there.

## Open questions
1. Volume: accept B-rep against STEP plus the conformance record as what the ruling meant, or is a board volume predictor wanted? Proposed: accept; a predictor is new board surface, for T8 or later if at all.
2. The misleading "producer is gone" wording when a kernel prints no faces: fix it in (iv), where Fusion starts printing them? Proposed: yes, and then it should not arise on Fusion.

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0 (one row's verified status changed). Tranche running total not recomputed here.

## INV
Not applicable: no money or universe.

## Box time
About 29 minutes by the clock from the ruling (13:59), of which about 19 were the gate and conformance.
