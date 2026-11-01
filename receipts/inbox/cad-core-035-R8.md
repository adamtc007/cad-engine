## ID
cad-core-035-R8 — dispatch EOP-DISPATCH-CAD-T5, T5.4's refusal census, `slot` and then the spindle, tranche T5, on "Rulings on cad-core-035-R7" (2026-11-01, `f608082`) items 2–4. Branch main, code the slot commit and `73585db`, not pushed. **Stopped at the box. No Law 13 halt** (no `.cad` source or word changed).

## Done
**`slot` — a rectangle of lines on a turned frame — is written on Fusion, and `spindle`, the proving case's own part, is `Built` end to end from unchanged source: volume 637574.9671, equal to OCCT's. Five steps Predicted, `drive-slots` Settled as on OCCT. No new prediction mismatch: the bolts and the 24 drive slots (polar patterns of pockets on a turned body) needed no change to the board.**

### Red, then green, live
Red: R7's own stop, unchanged at the start of this box: `slot is not emitted: a line or arc on a turned frame`.

The first emitter, which fixed every line's two ends and made the meeting ends coincident, failed on Fusion:

    Raised { kind: "RuntimeError", message: "3 : failed to create offset: VCS_SKETCH_OVER_CONSTRAINTS - Sketch geometry is over constrained" … line 230

Two fixed points made coincident are over-constrained (measured; the sixth Fusion constraint finding of the kind). Now a line that starts where an earlier one ends takes that end's point; the closing line is joined to the first; only free ends are fixed. Green (`fusion_loop.rs`, `the_spindle_is_built_on_fusion`, verbatim):

    spindle: Built rounds 4 failures []
    spindle: valid true solids 1 volume 637574.9671 bbox [308.0, 110.0, 110.0]; OCCT volume 637574.9671 bbox 308.0000,110.0000,110.0000; kernel Some("2706.1.17")
    spindle: spindle Euler { vertices: 16, edges: 16, faces: 17, loops: 32, shells: 1, genus: 0 } Predicted
    spindle: relieved Euler { vertices: 18, edges: 18, faces: 19, loops: 36, shells: 1, genus: 0 } Predicted
    spindle: keyed Euler { vertices: 26, edges: 30, faces: 24, loops: 42, shells: 1, genus: 0 } Predicted
    spindle: bolted Euler { vertices: 42, edges: 46, faces: 32, loops: 74, shells: 1, genus: 8 } Predicted
    spindle: slotted Euler { vertices: 50, edges: 58, faces: 37, loops: 80, shells: 1, genus: 8 } Predicted
    spindle: drive-slots Euler { vertices: 234, edges: 334, faces: 152, loops: 218, shells: 1, genus: 8 } Settled

The source of each step (Predicted / Settled) is equal on Fusion and on OCCT, step by step (the test holds it). `drive-slots` is Settled on both because the board has no prediction for 24 copies of a pocket on a turned body.

### Fusion's report, raw (`sent.py` re-sent through `substrate/fusion/send.py`: 1321 `RESULT` lines, 1175 of them `topo.*`; the lines of the slot and what follows it, verbatim)

    RESULT kernel.version=2706.1.17
    RESULT sketch.slot.solve=0
    RESULT sketch.slot.fully_constrained=True
    RESULT sketch.slot.frame=308.0,0.0,-9.74542958129844e-16|0.0,1.0,0.0|0.0,0.0,0.9999999999999999
    RESULT sketch.slot.profiles=1
    RESULT sketch.slot.curves=4
    RESULT feature.bolted.volume=638438.9671
    RESULT feature.bolted.vertices=42
    RESULT feature.bolted.edges=46
    RESULT feature.bolted.faces=32
    RESULT feature.bolted.wires=74
    RESULT feature.slotted.health=0
    RESULT feature.slotted.volume=638402.9671
    RESULT feature.slotted.state=ok
    RESULT feature.slotted.shells_closed=True
    RESULT feature.slotted.solids=1
    RESULT feature.slotted.vertices=50
    RESULT feature.slotted.edges=58
    RESULT feature.slotted.faces=37
    RESULT feature.slotted.wires=80
    RESULT feature.slotted.shells=1
    RESULT feature.drive_slots.volume=637574.9671
    RESULT feature.drive_slots.vertices=234
    RESULT feature.drive_slots.edges=334
    RESULT feature.drive_slots.faces=152
    RESULT feature.drive_slots.wires=218
    RESULT body.valid=True
    RESULT body.volume=637574.9671
    RESULT body.bbox=308.0000,110.0000,110.0000

The slot's volume is the report's own difference, 638438.9671 − 638402.9671 = 36 = 6 × 2 × 3, the design's slot. The sketch frame is the nose end's (x 308, normal along x).

### The profile rows (six; `substrate/fusion-2706.1.17.profile`, held by the live test)

| Step | Word | B-rep | STEP | Seam term |
|---|---|---|---|---|
| spindle | revolve | (16,16,17,32,1,0) | (16,24,17,24,1,0) | (0,-8,0,+8,0,0) |
| relieved | groove | (18,18,19,36,1,0) | (18,27,19,27,1,0) | (0,-9,0,+9,0,0) |
| keyed | pocket blind | (26,30,24,42,1,0) | (26,39,24,33,1,0) | (0,-9,0,+9,0,0) |
| bolted | pocket through, polar 8 | (42,46,32,74,1,8) | (42,63,32,57,1,8) | (0,-17,0,+17,0,0) |
| slotted | pocket blind | (50,58,37,80,1,8) | (50,75,37,63,1,8) | (0,-17,0,+17,0,0) |
| drive-slots | polar 24 | (234,334,152,218,1,8) | (234,351,152,201,1,8) | (0,-17,0,+17,0,0) |

Every term is one seam per periodic face (8 after the revolve, 9 after the relief's ring, 17 after the bolt holes); neither the slot nor 24 copies of it adds a periodic face, so the term does not grow with them.

### The check that discriminates, live
`a_slot_off_the_nose_end_is_not_the_slot_declared`: the same design, the slot's lines moved 30 mm before Fusion draws them. Fusion refuses at the pattern, and the build fails naming `slotted`:

    moved slot: Failed [Kernel("…3 : C-Pattern1 / slotted // Compute Failed /// NO_TARGET_BODY - No target body! … PATTERN_FEATURES_NO_PASTE_INT_EDGES - No pattern instances could be intersected with the original body.")]

Note this is a Fusion refusal at the pattern, not a count mismatch: the moved slot misses the body, so the pocket cuts nothing. A slot moved by less, still on the body, would be caught by the counts or the volume, not run here.

## Files
- `crates/cad-fusion/src/emit.rs`: lines on a turned frame (`emit_placed`, `joined`); unit test `lines_on_a_turned_frame_are_placed_fixed_and_joined` (commit `slot`).
- `crates/cad-engine/tests/fusion_loop.rs`: the spindle test and the off-place slot test; the R7 pulleys test no longer asserts the spindle's stop (renamed `the_pulleys_are_built`).
- `substrate/fusion-2706.1.17.profile`: six rows. No change to `cad-board`, `examples`, or the lexicon; no public surface change.

Commits: `slot` emitter (check-step 13 s), `the spindle` (`73585db`, check-step 7 s).

## Tests
- check-step per commit, 0 failed: 13 s and 7 s (a clippy `needless_update` in my own test fixed first).
- **check-item green on `73585db`, once: total 108 s**, 10 stages, 0 failed (check-all 77 s, conformance 25 s), conformance **0 facts differ on both corpora** (t6 53, toolroom 49).
- Live, `CAD_FUSION=1`, serial, on `73585db`: `fusion_loop` **19 of 19**, `fusion.rs` **3 of 3**.

**Cleaned:** `target/fusion-out/loop` and the reply/out scratch in `/tmp`. Repo `target/` kept: 586 GB free.

## Deviations (with reasons)
1. **Unit test not red-first for the emitter in the usual sense:** the red is the live stop at the start; the first emitter went red on Fusion (over-constrained) and the unit test was written to the second.
2. **The slot's lines are placed, not constrained:** the word's horizontal/vertical/length constraints are not carried (as for placed circles); the ends are fixed where the board has them. A sketch with arcs on a turned frame stays `Unemittable`, by name.
3. **The negative test is a Fusion refusal, not a count mismatch** (above).

## Limits, stated
- **The sketch the nose end's slot is on is the one placed class tried:** lines on the nose end, normal along the axis. Lines on a flange face or a side face are not a case in any design.
- **`drive-slots` has no prediction on either kernel;** its row is the whole of what the loop holds for 24 polar copies, plus the volume against OCCT's.
- **The turned list is complete:** `spindle`, `tailstock-quill`, both pulleys and the R6 parts are Built on Fusion from unchanged source; `taper-shaft` and `spigot-cap` are Built from R6.

## Open questions
1. **Next word by the census:** `fillet` (the housings; `carved` needs a sign for an added round), nested loops (`drive-cap`, `nose-cap`), a pad onto an existing body (`drive-mount`). Which first? I would take nested loops, the smaller: two designs, no new B-rep concept.
2. **The V&S Fusion findings** could carry the new constraint finding (two fixed, coincident points over-constrain a sketch); not mine to edit outside the appendices.

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: this touches neither money nor the universe.
