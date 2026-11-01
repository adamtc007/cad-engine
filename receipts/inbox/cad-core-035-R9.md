## ID
cad-core-035-R9 — dispatch EOP-DISPATCH-CAD-T5, T5.4's refusal census, nested loops, tranche T5, on "Rulings on cad-core-035-R8" (2026-11-01, `be59f41`) item 1 and 3. Branch main, code the nested-loops commit and `941ed4d`, not pushed. **Stopped at the box. No Law 13 halt** (no `.cad` source or word changed). Fillet not begun.

## Done
**A sketch with an inner loop — a ring — is written on Fusion. `drive-cap` and `nose-cap` are both `Built` from unchanged source: volumes equal to OCCT's and the hand figures, both steps (`cover`, `bolted`) Predicted.**

### Red, then green, live
Red (`a_ring_on_its_own_designs`, first run):

    drive-cap: Failed rounds 1 failures [Kernel("the kernel's run did not complete:\ncover is not emitted: a sketch of several loops")]

Two Fusion refusals came up on the way, each measured and now in the emitter:
1. **`3 : Some input argument is invalid.`** at a circle's diameter dimension whose text point was the sketch origin, where the circle is centred on it (the disc is). Any ring about the origin hits it. The text now stands off by the radius for a circle centred on the origin; elsewhere as before.
2. **A ring is two profiles in Fusion's sketch, not one:** the annulus and the disc inside it. Padding both would fill the hole. `PROFILES` now leaves out a single-loop profile whose loop is an inner (`isOuter` false) loop of another profile. Raw report below: `sketch.disc.profiles=2`.

Green (verbatim, drive-cap):

    drive-cap: Built rounds 2 failures []
    drive-cap: valid true solids 1 volume 97874.4342 bbox [120.0, 120.0, 10.0]; OCCT volume 97874.4342 bbox 120.0000,120.0000,10.0000; kernel Some("2706.1.17")
    drive-cap: cover Facts { … Euler { vertices: 4, edges: 4, faces: 4, loops: 8, shells: 1, genus: 1 } } Predicted
    drive-cap: bolted Facts { … Euler { vertices: 12, edges: 12, faces: 8, loops: 24, shells: 1, genus: 5 } } Predicted

The test also holds the volume to the hand figure, π/4 (D² − d²) × 10 less four holes (a filled disc would be π/4 D² × 10, so the ring is checked, not only the counts): `nose-cap` 144307.1736 is π/4 (150² − 62²) × 10 − 4 × π/4 × 8.4² × 10.

### Fusion's report, raw (`nose-cap`'s `sent.py` re-sent through `substrate/fusion/send.py`: 105 `RESULT` lines, 46 of them `topo.*`; the rest, verbatim, with the `coms` and `bounds` lines left out)

    RESULT kernel.version=2706.1.17
    RESULT sketch.disc.solve=0
    RESULT sketch.disc.fully_constrained=True
    RESULT sketch.disc.frame=0.0,0.0,0.0|1.0,0.0,0.0|0.0,1.0,0.0
    RESULT sketch.disc.profiles=2
    RESULT sketch.disc.curves=2
    RESULT sketch.bolt_holes.profiles=4
    RESULT sketch.bolt_holes.curves=4
    RESULT feature.cover.health=0
    RESULT feature.cover.volume=146523.8814
    RESULT feature.cover.state=ok
    RESULT feature.cover.valid=True
    RESULT feature.cover.solids=1
    RESULT feature.cover.vertices=4
    RESULT feature.cover.edges=4
    RESULT feature.cover.faces=4
    RESULT feature.cover.wires=8
    RESULT feature.cover.shells=1
    RESULT feature.bolted.health=0
    RESULT feature.bolted.volume=144307.1736
    RESULT feature.bolted.state=ok
    RESULT feature.bolted.vertices=12
    RESULT feature.bolted.edges=12
    RESULT feature.bolted.faces=8
    RESULT feature.bolted.wires=24
    RESULT feature.bolted.shells=1
    RESULT body.valid=True
    RESULT body.volume=144307.1736
    RESULT body.bbox=150.0000,150.0000,10.0000

### The profile rows (four; held by the live test)

| Design | Step | Word | B-rep | STEP | Seam term |
|---|---|---|---|---|---|
| drive-cap, nose-cap | cover | pad (ring) | (4,4,4,8,1,1) | (4,6,4,6,1,1) | (0,-2,0,+2,0,0) |
| drive-cap, nose-cap | bolted | pocket through | (12,12,8,24,1,5) | (12,18,8,18,1,5) | (0,-6,0,+6,0,0) |

The ring has two periodic walls (outer and inner), each one seam in the STEP: −2/+2. Four holes add four more: −6/+6. The inner loop's wall is periodic, as expected; no new kind of term.

## Files
- `crates/cad-fusion/src/emit.rs`: `single_loop` accepts circles one inside another (a pair apart or one wholly inside the other; crossing ones still refused by name); `PROFILES`; the dimension text. Unit test `nested_circles_are_a_ring_and_crossing_ones_are_refused`.
- `crates/cad-engine/tests/fusion_loop.rs` (`a_ring_on_its_own_designs`), `impact.toml` regenerated, `substrate/fusion-2706.1.17.profile` four rows. No `cad-board`, example, lexicon or public-surface change.

## Tests
- check-step per commit, 0 failed: 12 s (emitter), 7 s (tests and rows; a stale impact map failed it once first, regenerated).
- **check-item green on `941ed4d`, once: total 132 s**, 10 stages, 0 failed (check-all 97 s), conformance **0 facts differ on both corpora** (t6 53, toolroom 49).
- Live, `CAD_FUSION=1`, serial, on `941ed4d`: `fusion_loop` **20 of 20**, `fusion.rs` **3 of 3**.

**Cleaned:** `target/fusion-out/loop` and the scratch in `/tmp`. Repo `target/` kept: well over 200 GB free.

## Deviations (with reasons)
1. **The unit test was written after the emitter, not before;** the red is the live first run above, as in the earlier boxes.
2. **No separate negative live test.** What would discriminate (the disc filling the hole) is held by the volume against the hand figure in the same test, which a filled disc fails; I did not run that wrong script on Fusion.

## Limits, stated
- **Only circles nest.** A ring of lines, or an island of lines inside a loop of lines, is refused by name (several loops / lines with circles), as before. The caps are the only designs, and they are circles.
- **The hole filter is by the sketch entities of the loop,** read from Fusion's profiles; it assumes an inner loop is shared with exactly the disc it bounds, which holds for circles.
- **A ring is a pad only here:** `Feature::Pad` as the first feature. A ring in a pocket (a cut with an inner island) goes through `single_loop` too but no design draws one.

## Open questions
1. None that changes a ruling. For the next box: `fillet`, as ruled, with `carved` gaining a sign for an added round.

## R/T
Open questions raised 0 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: this touches neither money nor the universe.
