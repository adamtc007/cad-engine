## ID
cad-core-034-R8 — dispatch EOP-DISPATCH-CAD-T5, row T5.4a box (iv), tranche T5, on the rulings on cad-core-034-R7 (2026-10-31, `c9c12f5`). Branch main, code `ccf6e3f`, not pushed. **Stopped at the box. No Law 13 halt.** Box (v) not begun.

## Done
**`headstock-housing`, the first of the 17 round-dependent files, is `Built` on Fusion from unchanged source: 10 rounds, volume and box equal to OCCT's, every interface resolved by geometry alone. `cube-drawing` flipped green with its two dimensions reading faces.** `git diff 70e9437 -- examples crates/cad-vocab/src/pack` is empty. The identity is tested on pads, pockets and their floors and walls; it does not yet reach a rim of a cut, so the chamfer word will need it (Deviation 3).

### The loop, live (`crates/cad-engine/tests/fusion_loop.rs`, verbatim, cut at 150 columns)

    cube-drawing: Built rounds 2 failures []
    cube-drawing: valid true solids 1 volume 125000 bbox [50.0, 50.0, 50.0]; OCCT volume 125000 bbox 50.0000,50.0000,50.0000; kernel Some("2706.1.17")
    cube-drawing: not emitted ["drawing"]
    headstock-housing: valid true solids 1 volume 6027417.9408 bbox [220.0, 160.0, 200.0]; OCCT volume 6027417.9408 bbox 220.0000,160.0000,200.0000; kerne
    headstock-housing: Built rounds 10 failures []

The live test also holds what each interface *is*, not only that it resolved: `drive-end` normal −x at x 0, `nose-end` +x at 220, `bottom` −z at 0, `drive-shell-seat` −x at 40 deep, `nose-shell-seat` +x at 160; four inward walls each on `drive-shell-bolts` and `nose-shell-bolts` (r 2.5), `drive-cap-bolts` (r 2.5), `nose-cap-bolts` (r 3.4), `feet` (r 6.5, along z). The two coaxial bolt sets are told apart by where they are. Face names are per kernel, so OCCT's recorded names were not compared.

### Fusion's report, the last round's sketch, tip step and body (`sent.py` re-sent through the worker, verbatim; 1,140 lines in all, 912 of them `topo.*`, three kept as samples)

    RESULT kernel.version=2706.1.17
    RESULT sketch.drive_bolts.solve=0
    RESULT sketch.drive_bolts.fully_constrained=True
    RESULT sketch.drive_bolts.frame=40.0,80.0,109.99999999999999|0.0,1.0,0.0|0.0,0.0,-1.0
    RESULT sketch.drive_bolts.profiles=4
    RESULT sketch.drive_bolts.curves=4
    RESULT topo.history=none
    RESULT feature.feet_holes.bodies=1
    RESULT feature.feet_holes.health=0
    RESULT feature.feet_holes.message=
    RESULT feature.feet_holes.volume=6027417.9408
    RESULT feature.feet_holes.state=ok
    RESULT feature.feet_holes.reference_live=True
    RESULT feature.feet_holes.isSolid=True
    RESULT feature.feet_holes.shells_closed=True
    RESULT feature.feet_holes.valid=True
    RESULT feature.feet_holes.solids=1
    RESULT feature.feet_holes.vertices=56
    RESULT feature.feet_holes.edges=60
    RESULT feature.feet_holes.faces=49
    RESULT feature.feet_holes.wires=102
    RESULT feature.feet_holes.shells=1
    RESULT feature.feet_holes.step_written=True
    RESULT body.count=1
    RESULT body.reference_live=True
    RESULT body.isSolid=True
    RESULT body.shells_closed=True
    RESULT body.valid=True
    RESULT body.solids=1
    RESULT body.vertices=56
    RESULT body.edges=60
    RESULT body.faces=49
    RESULT body.wires=102
    RESULT body.shells=1
    RESULT body.volume=6027417.9408
    RESULT body.coms=6027417.940849:107.759962,80.000000,98.496211
    RESULT body.bbox=220.0000,160.0000,200.0000
    RESULT body.bounds=0.0000,0.0000,0.0000,220.0000,160.0000,200.0000
    fusion 2706.1.17 ok true seconds 1.399 resent 0
    RESULT topo.feet_holes.Face1=Cylinder|-6.123233995736766e-17,1.0,0.0|20.0,148.0,100.0|20.0,148.0,100.0|8168.140899333462|0.0,0.0,-1.0|6.499999999999999|20.0,148.0,200.0|20.0,141.5,100.0||13.5,141.5,0.
    RESULT topo.feet_holes.Face49=Plane|0.0,0.0,-1.0|110.0,80.0,0.0|110.0,80.0,0.0|34669.070841543326|0.0,0.0,1.0|0.0|110.0,80.0,0.0|110.0,80.0,0.0||0.0,0.0,0.0|220.0,160.0,0.0|0.0|
    RESULT topo.feet_holes.Edge1=Circle|13.5,148.0,0.0|13.5,148.0,0.0|20.0,148.0,0.0|0.0,0.0,1.0|6.499999999999999|Face49 Face1|

### Profile rows added (`substrate/fusion-2706.1.17.profile`, held by the live test)
| Step | B-rep (V,E,F,L,S,G) | STEP | Seam term |
|---|---|---|---|
| drive-seat.hole | (10,14,8,10,1,0) | (10,15,8,9,1,0) | (0,-1,0,+1,0,0) |
| nose-seat.hole | (12,16,10,14,1,0) | (12,18,10,12,1,0) | (0,-2,0,+2,0,0) |
| drive-tapped | (20,24,18,30,1,0) | (20,30,18,24,1,0) | (0,-6,0,+6,0,0) |
| nose-tapped | (28,32,26,46,1,0) | (28,42,26,36,1,0) | (0,-10,0,+10,0,0) |
| flange-room.hole | (30,34,28,50,1,0) | (30,45,28,39,1,0) | (0,-11,0,+11,0,0) |
| drive-cap-tapped | (38,42,36,66,1,0) | (38,57,36,51,1,0) | (0,-15,0,+15,0,0) |
| nose-cap-tapped | (46,50,44,82,1,0) | (46,69,44,63,1,0) | (0,-19,0,+19,0,0) |
| bore.hole | (48,52,45,86,1,1) | (48,72,45,66,1,1) | (0,-20,0,+20,0,0) |
| feet-holes | (56,60,49,102,1,5) | (56,84,49,78,1,5) | (0,-24,0,+24,0,0) |

All 9 STEP tuples equal OCCT's recorded per-step counts, checked once against `conformance/1.1.4.facts`, and the seam term grows by one for each cylinder wall. 4 of the 10 steps read `Settled` (`drive-tapped`, `nose-tapped`, `flange-room.hole`, `bore.hole`): the kernel's fact, where the board has a gap. Which steps settle was not compared with OCCT's.

### What landed
- **Identity:** the script prints `topo.history=none` and `topo.<step>.{Face,Edge,Vertex}<n>` per step in the existing line format, the history fields empty. `Shape::geometry_only` makes the resolver's history stage take its geometry stage's answer in `faces_of_sweep`, `faces_floor` and `faces_swept`; `walls_of_cut` tells a wall from an earlier one by surface and box. A candidate set is still `Ambiguous`, an empty one still `Lost`. OCCT's path does not change. `tempId` is used only within one step, to name an edge's faces.
- **Refusal text:** "lost: no faces reported for `<producer>`". `LostReason::ProducerGone` keeps its name.
- **New in the emitter:** frames square to a principal plane, with Fusion's plane normals measured (`xy` +z, `yz` +x, `xz` +y) and the pocket's direction following; sketches of several clear circles, all profiles taken.
- `sent.py`, the script last sent, is written beside the STEP files, because a failure's traceback names its line.

## Files
`crates/cad-board/src/{select,topology,board,drawing,frame,framing}.rs`; `crates/cad-lower/src/{topology,kernel}.rs`, `tests/lower.rs`; `crates/cad-vocab/src/{check,dressed}.rs` (test literals); `crates/cad-fusion/src/{emit,oracle}.rs`; `crates/cad-engine/src/outcome.rs` (`Outcome::shapes`), `tests/fusion_loop.rs`, `tests/impact.toml`; `substrate/fusion-2706.1.17.profile`; `public-api/{budgets,cad-board,cad-engine}.txt` (cad-engine 59).

## Tests
check-step green on `ccf6e3f`, 704 s (`cad-engine` 630 s), after two failed at clippy in 2 s each on my own lines. Conformance, one run, 7 min 15 s: **t6 48 examples, 0 facts differ; toolroom 49 examples, 0 facts differ.** That run preceded the two clippy fixes, a test's match arm and `.skip(i.saturating_add(1))` in `cad-fusion`'s emitter; neither is on the OCCT path, and check-step covered them. New without Fusion: with no history a coaxial hole is told by place, no wall is `Lost`, a split face asked for once is `Ambiguous`, and a kernel with history is unaffected; a report's `topo.history` is parsed. Live, `CAD_FUSION=1`, before those two fixes: `fusion_loop` 5 passed in 11.17 s, `fusion` 3 passed in 2.06 s. check-item and check-exit not run; no gate started Fusion.

Cleanup: nothing needed cleaning. 588 GB free, so `target/` is kept.

## Deviations
1. **One stage where OCCT has two.** On OCCT, history and geometry must agree or the reference is Ambiguous. With no history, geometry stands alone, so a mistake in it has nothing to contradict it. The live test's interface geometry and the volume are what check it here. `Ambiguous` and `Lost` from this path are proven in unit tests only: nothing on these designs produced one live.
2. **Constraints are not carried on placed sketches.** `Sketch.transform` is unavailable and Fusion's axes differ on a turned frame, so a circle's centre is fixed and its diameter dimensioned; the word's offsets are dropped. Several circles on a *flat* frame go the same way, because Fusion refused them with `VCS_SKETCH_OVER_CONSTRAINTS` at the second circle's second dimension, on `holding-down`; I worked round that and did not find why. `fully_constrained=True` therefore partly reflects the emitter's fixing, not the design's intent. Lines on such a frame are `Unemittable`.
3. **Not reached by geometry yet:** `rim_of_cut` selects by `Origin::Cut`, and `FaceInfo::carved`, read by the dressed checks, stays false on Fusion. So edges around a cut and dress-up checks will come back `Lost` or wrong on Fusion. Chamfer is next in the word order and will meet this. `edges_of_faces` and the rest were not exercised.
4. **The new refusal text also covers other causes.** The same reason is used for a suppressed producer and an instance's `Exposed` reference, where "no faces reported" is loose. No test or facts file held the old wording. A separate `LostReason` would separate them, which I did not add: it touches `board-core`.
5. **Faces carry only what geometry gives:** `Origin::Other`, no `source`. The word-element selector (`faces_swept`) therefore depends entirely on `expect`'s fit.
6. **`topo.history` is printed once per step in full,** not once per report. Harmless; the quote above shows it once.
7. **A commit on top of yours:** `4239d08` (T5.5 row, dispatch only) arrived mid-box; I read it, and it does not touch this item.

## Open questions
1. Should `rim_of_cut` and `carved` be derived from the before-and-after shapes at step level, in the chamfer's box, once (v) is done? Proposed: yes, as that word's first need, not ahead of it.
2. May placed sketches stay fixed rather than dimensioned through T5.4? They lose parametric editing in Fusion only; the source stays truth (Law 1) and the board still holds the sketch's DoF ledger. Proposed: yes, recorded in the profile's notes at T5.5.

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: no money or universe.

## Box time
About 30 minutes by the clock from the ruling (14:45), of which about 19 were the gate and conformance.
