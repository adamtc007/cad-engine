## ID
cad-core-035-R6 — dispatch EOP-DISPATCH-CAD-T5, T5.4's word list, revolve and turned frames, tranche T5, on "Rulings on cad-core-035-R5" (2026-11-01, `a16eba0`). Branch main, code `9b47dfb`, `3f78629`, `7875aa9`, not pushed. **Stopped at the box. No Law 13 halt.** Nothing after turned frames begun.

## Done
**Revolve is `Built` on Fusion, predicted, on two designs; turned frames are read back from Fusion's geometry on a third.** The first commit (the 3 × 2 grid) is `9b47dfb`. Volumes equal OCCT's and the hand figures. Four profile rows. **The cause of the "over-constrained" trap row is found** (below).

### First commit: the 3 × 2 grid (ruling 4)
A unit test: each row keeps its own count and spacing, in either order. **It did not fail first**: the emitter already did this, and the 2 × 2 could not show it. Script text only; I did not build a 3 × 2 grid on Fusion.

### Which design
Checked first, as ruled. Every turned design stopped at the same first refusal, a sketch constraint (`OnAxisX`/`OnAxisY`), then at the revolve itself:

| Design | After the axis constraints |
|---|---|
| `spigot-cap` (10 lines) | `cap is not emitted: the word is not written yet` |
| `feed-leadscrew`, `tailstock-quill`, `spindle` | the same, at their own revolves |
| `drive-pulley`, `motor-pulley` | the same |

`spigot-cap` serves the revolve: the smallest, one profile with shoulders, journals and a bore. No existing design has a cone that builds without more words (`spindle` and `tailstock-quill` need groove), so one new additive file, `taper-shaft`, a neck, a taper out to Ø50 and a body. `feed-leadscrew` serves the turned frames: journals, shoulders, a thread, fits, and a flat pocket, already exposed as interfaces.

### Red, then green, live
Red, before the revolve was written (verbatim, from the survey run):

    spigot-cap: Failed ["Kernel(\"the kernel's run did not complete:\\ncap is not emitted: the word is not written yet\")"]

Green (`crates/cad-engine/tests/fusion_loop.rs`, verbatim):

    spigot-cap: Built rounds 1 failures []
    spigot-cap: valid true solids 1 volume 30630.5284 bbox [16.0, 70.0, 70.0]; OCCT volume 30630.5284 bbox 16.0000,70.0000,70.0000; kernel Some("2706.1.17")
    spigot-cap: cap Facts { solids: 1, euler: Euler { vertices: 6, edges: 6, faces: 6, loops: 12, shells: 1, genus: 1 } } Predicted
    taper-shaft: Built rounds 1 failures []
    taper-shaft: valid true solids 1 volume 101709.0622 bbox [75.0, 50.0, 50.0]; OCCT volume 101709.0622 bbox 75.0000,50.0000,50.0000; kernel Some("2706.1.17")
    taper-shaft: shaft Facts { solids: 1, euler: Euler { vertices: 4, edges: 4, faces: 5, loops: 8, shells: 1, genus: 0 } } Predicted

Hand figures: `spigot-cap` π × 300 × 10 + π × 1125 × 6 = 30630.528; `taper-shaft` π × 15² × 20 + (π × 30 / 3) × (15² + 15 × 25 + 25²) + π × 25² × 25 = 101709.062.

### Every mismatch, quoted
There was no count mismatch: the board's Unseamed profile predicted both revolves as Fusion built them. There was one refusal on the way, the first sketch of the first turned design:

    RuntimeError: 3 : VCS_SKETCH_OVER_CONSTRAINTS - Sketch geometry is over constrained

### The cause of the over-constrained refusal (measured)
This is the trap with a stated unknown in the V&S ("Fusion refuses a flat sketch of several circles as over-constrained; cause not found"). **Fusion refuses a second distance dimension from the sketch's origin, in the same direction, to a point whose measured distance equals an earlier one's**, at the moment the dimension is made, whatever it is then set to. Measured, Fusion 2706.1.17, in isolation:

| Probe | Result |
|---|---|
| Two separate lines, starts at x 1 and x 3, each dimensioned from the origin | both accepted |
| Two separate slanted lines, both starts at x 1.0 | the second **refused** |
| The second made with no value set | still refused |
| The second drawn at x 1.001, dimensioned, then set to 1.0 | accepted; both end at 1.0 |
| Two circles at y 1.2, centres dimensioned from the origin | the second's y **refused**: the holding-down case |
| Those circles, the second drawn at y 1.201 | accepted, home at 1.2 |
| Two disjoint lines of equal length, dimensioned between their own ends | both accepted |
| Equal values in opposite directions (x 1 and y 1) | both accepted |
| Two equal diameters | both accepted |

So it is not a count of constraints, nor a hidden horizontal or vertical on an axis-aligned line (an explicit vertical on a vertical line is accepted), and it is only dimensions that share the origin. The emitter now draws the later point a step (0.01 mm per repeat) away from the origin and lets the dimension bring it home; the unit test pins it. The several-circles case is still routed through the placed sketch, as before, since that works.

### The emitter
1. **Revolve:** `revolveFeatures` about the construction axis along the sketch's own x or y, a full turn, as a new body; onto an existing body is `Unemittable` by name. The axis is the world's own where the sketch's origin lies on it, else the meeting of two offset planes (the polar pattern's, now shared).
2. **Points on the axes:** a point on the horizontal axis is `addHorizontalPoints` with the origin; on the vertical, `addVerticalPoints`.
3. **Not written, still:** `groove` (the cut turn), `Radius` on an arc.

### The two-state revolve pin (Appendix A), checked on Fusion
The pin is FreeCAD's: a turned profile with a slanted line meeting the next at a coincident point came out in one of two states under load, 1 in 6 (the lowering now pins the slanted end exactly, ruled on cad-core-027). On Fusion the test builds a turned profile with a taper once, then runs the same body 23 more times, 11 quiet and 12 with every core busy (a spinning thread per core), and compares each run's whole report and its STEP (all but the two lines that carry the moment of the export): **24 of 24 identical.** Fusion has one state for this profile. This is one profile on one machine with 12 loaded runs. At FreeCAD's rate of 1 in 6 under load, 12 runs would all come out clean about 11% of the time ((5/6)^12), so this is evidence and not proof.

### Turned frames (`feed-leadscrew`, unchanged source)
The five interfaces, resolved by geometry alone and read back (`turned_frames`):

    journal-left   cylinder  axis [1,0,0] diameter 12  x 0..50
    thread-start   plane     normal [1,0,0] at 50       x 50..50
    screw          cylinder  axis [1,0,0] diameter 16  x 50..530
    journal-right  cylinder  axis [1,0,0] diameter 12  x 530..580
    handwheel-end  cylinder  axis [1,0,0] diameter 10  x 580..610

These equal the hand figures from the profile, **and equal the frames OCCT builds**. The facts: `screw` carries `Tr16x4`; both journals fit `g6`. The volume equals OCCT's (110053.0285).

**The check discriminates.** A thread drawn and dimensioned at radius 9, not 8, with the same counts, fails by the interface:

    expected: "Ø16", found: "Ø18"   (thread-start, shoulder)
    ReferenceRefused ... "leadscrew.thread-span face-of" ... lost: nothing in the shape matches

### The profile rows (`substrate/fusion-2706.1.17.profile`; the live tests hold each step to its row)

| Design | Step | Word | B-rep | STEP | Seam term |
|---|---|---|---|---|---|
| spigot-cap | cap | revolve | (6,6,6,12,1,1) | (6,9,6,9,1,1) | (0,-3,0,+3,0,0) |
| taper-shaft | shaft | revolve | (4,4,5,8,1,0) | (4,7,5,5,1,0) | (0,-3,0,+3,0,0) |
| feed-leadscrew | leadscrew | revolve | (8,8,9,16,1,0) | (8,12,9,12,1,0) | (0,-4,0,+4,0,0) |
| feed-leadscrew | flatted | pocket to depth | (10,12,10,16,1,0) | (10,15,10,13,1,0) | (0,-3,0,+3,0,0) |

Four rows. The seam term is one edge and one loop per periodic face: three in the cap (three cylinders), three in the taper (two cylinders and **the cone, whose seam is the cylinder's**), four in the lead screw. The flat cut into the handwheel journal drops the term from −4 to −3; I read that as the journal no longer being a closed periodic face, and did not check it further. The census: the seam term holds per periodic face on these three designs, and there are no rows for a sphere or a torus, which no corpus design has yet turned.

## Files
- `crates/cad-fusion/src/emit.rs`: the revolve; the axis constraints; the shared axis; the nudge; three unit tests.
- `examples/taper-shaft.cad` (new); `conformance/1.1.4.facts`: 31 lines added, none removed.
- `crates/cad-engine/tests/fusion_loop.rs`: four live tests (revolve, the taper's one state, the frames, the fat thread). `crates/cad-engine/tests/impact.toml`: regenerated.
- `substrate/fusion-2706.1.17.profile`: four rows.
- The V&S, Appendix G only, regenerated by its script.

`git diff a16eba0 -- examples crates/cad-vocab/src/pack` is the one new file alone: no existing source or word changed. No public surface change.

## Tests
- check-step: 12 s, 11 s, 6 s, 0 failed.
- **check-item green once on `7875aa9`: total 716 s**, 10 stages, 0 failed, 134 `test result: ok` lines and none failed, conformance 0 facts differ on both corpora, the gate's own exit read from the log. `check-all` was 685 s of it. See the finding below.
- Live, `CAD_FUSION=1`, serial, on `7875aa9`: `fusion_loop` 15 of 15 and `fusion.rs` 3 of 3.

**Cleaned:** the probes, the gate log, the 24 taper run directories, the survey outputs and these runs' `cad-mcp-protocol-*` directories. Repo `target/` kept: well over 200 GB free.

## Finding: why `check-all` is 700 s sometimes (ruling 3 of R5: "if it recurs it is a finding with a number beside it")
It recurred: 712 s, then 685 s; the runs between were 58 to 126 s. **The cause, measured:** the run store's salt includes `substrate/*` (`gate-lib.sh`: `find substrate -maxdepth 1 -type f`), which holds Fusion's profile table. Every box edits that table, so the salt, and with it the whole store, changes at every box; the next full suite then runs cold. Salt at the last six commits (first 12 hex): `707a537…`, `8081dfa…`, `6cf295a…`, `5fa15b3…`, `a60cf23…`, `d935bf0…`, all different. A rerun of `check-all` on the unchanged `7875aa9` salt took **73 s**, against 685 s. Before the test-economy commit, the whole-`cad-engine` run in `check-step` (692 s) paid this cold cost and warmed the store for `check-item`; now `check-step` is 8 to 12 s, so `check-item` pays it. The cost moved; it did not grow. FreeCAD's runs do not read Fusion's table, so a profile edit has no business invalidating them.
Proposed fix, script only (`gate-lib.sh`, one line: leave the `*.profile` and `fusion-*` files out of the salt), with the self-test. I have not made it.

## Deviations (with reasons)
1. **A new design again** (`taper-shaft`), after the existing ones were checked; the reason is above.
2. **`feed-leadscrew` was not built before its frames were wanted:** it built on the first run after the revolve, so there is no separate red for the frames beyond the revolve's own.
3. **The V&S trap row is not edited by me.** It is not generated, and the cause belongs in it: OQ1.
4. **The nudge is 0.01 mm per repeat, chosen, not derived;** the probe showed 0.001 cm accepted. A smaller one is untested.
5. **No sphere or torus row,** as no design turns one.

## Limits, stated
- **Revolve is the first feature only,** and about a world axis (the sketch's own x or y being one).
- **A full turn only.**
- **The nudge works on a coordinate a dimension fixes;** a point whose coordinate is left free by the sketch would keep the 0.01 mm. None in these designs; a sketch that left one free would be under-constrained anyway.
- **The state check is one profile and 24 runs;** see above.
- **Groove is not written,** so `spindle`, `tailstock-quill` and the pulleys still stop there.

## Open questions
1. **The V&S Fusion finding for the over-constrained refusal can now state its cause** (the table above), and the "placed sketches" workaround can be re-ruled: with the nudge, several circles dimensioned from the origin might be drawn directly. Proposed: the owner edits the row now; the circles stay placed until a design needs them otherwise.
2. **The salt:** the one-line fix above, with its self-test. Proposed: yes, as the first commit of the next box.
3. **Is `groove` next?** It is the word the remaining turned designs stop at (`spindle`, `tailstock-quill`, both pulleys).

## R/T
Open questions raised 3 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: this touches neither money nor the universe.
