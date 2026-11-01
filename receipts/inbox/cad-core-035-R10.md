## ID
cad-core-035-R10 — dispatch EOP-DISPATCH-CAD-T5, T5.4's refusal census, `fillet` on the housings, tranche T5, on "Rulings on cad-core-035-R9" (2026-11-01, `44271b5`) item 1. Branch main, commits `8662cb6`, `abb89ff`, `a63f132`, `da00222`, not pushed. **Stopped at the box. No Law 13 halt** (no `.cad` source or word changed). `drive-mount` (pad onto a body) not begun.

## Done
**`fillet` is written on Fusion and `Built` on the housing `spindle-housing-interfaces`: volume 487186.5705, equal to OCCT's; every step Predicted (including `corners`, the fillet, and `lead-in`, the chamfer after it); the marks equal to OCCT's history-derived ones face by face at all five steps. `carved` now says which way the material went. `spindle-housing-dressed` and `-drawing` are Built too; `-plugged` and `-choice` stop at a pad onto a body.**

### Which housing serves (said)
`spindle-housing-interfaces`: one fillet (the block's four vertical edges) after a bore and four holes, then the bore's rim chamfered. Of the five housings that fillet, `-dressed` is the same with four separate holes, `-drawing` the same with a sheet, `-plugged` and `-choice` pad onto an existing body (`-choice` also has its 5 mm round refused by the board's own REG-B1 check on both kernels).

### Red, then green, live
Red:

    spindle-housing-interfaces: Failed rounds 3 failures [Kernel("the kernel's run did not complete:\ncorners is not emitted: the word is not written yet")]

Written as a chamfer's twin: the edges named on the step before it (refused by name otherwise), `filletFeatures.createInput()`, `addConstantRadiusEdgeSet(edges, radius, False)`. Green (`a_fillet_on_a_housing`, verbatim):

    spindle-housing-interfaces: Built rounds 5 failures []
    spindle-housing-interfaces: valid true solids 1 volume 487186.5705 bbox [120.0, 80.0, 60.0]; OCCT volume 487186.5705 bbox 120.0000,80.0000,60.0000; kernel Some("2706.1.17")
    spindle-housing-interfaces: block Facts { … Euler { vertices: 8, edges: 12, faces: 6, loops: 6, shells: 1, genus: 0 } } Predicted
    spindle-housing-interfaces: bored Facts { … Euler { vertices: 10, edges: 14, faces: 7, loops: 10, shells: 1, genus: 1 } } Predicted
    spindle-housing-interfaces: holes Facts { … Euler { vertices: 18, edges: 22, faces: 11, loops: 26, shells: 1, genus: 5 } } Predicted
    spindle-housing-interfaces: corners Facts { … Euler { vertices: 26, edges: 34, faces: 15, loops: 30, shells: 1, genus: 5 } } Predicted
    spindle-housing-interfaces: lead-in Facts { … Euler { vertices: 27, edges: 35, faces: 16, loops: 32, shells: 1, genus: 5 } } Predicted

No mismatch on the fillet: the board's prediction for four rounded vertical edges held on the no-seam profile as it stood. The fillet's volume is the hand figure: 488538.0605 − 487250.4495 = 1287.611 = 4 (1 − π/4) × 5² × 60.

### Fusion's report, raw (`sent.py` re-sent: 380 `RESULT` lines, 266 of them `topo.*`; the fillet's and chamfer's, verbatim)

    RESULT kernel.version=2706.1.17
    RESULT feature.holes.volume=488538.0605
    RESULT feature.holes.vertices=18
    RESULT feature.holes.edges=22
    RESULT feature.holes.faces=11
    RESULT feature.holes.wires=26
    RESULT feature.corners.dress=1
    RESULT feature.corners.health=0
    RESULT feature.corners.volume=487250.4495
    RESULT feature.corners.state=ok
    RESULT feature.corners.valid=True
    RESULT feature.corners.solids=1
    RESULT feature.corners.vertices=26
    RESULT feature.corners.edges=34
    RESULT feature.corners.faces=15
    RESULT feature.corners.wires=30
    RESULT feature.corners.shells=1
    RESULT feature.lead_in.dress=1
    RESULT feature.lead_in.health=0
    RESULT feature.lead_in.volume=487186.5705
    RESULT feature.lead_in.state=ok
    RESULT feature.lead_in.vertices=27
    RESULT feature.lead_in.edges=35
    RESULT feature.lead_in.faces=16
    RESULT feature.lead_in.wires=32
    RESULT body.valid=True
    RESULT body.volume=487186.5705
    RESULT body.bbox=120.0000,80.0000,60.0000

`feature.<name>.dress=1` is new: the emitter says which steps dress, and the sign below reads it.

### The profile rows (`substrate/fusion-2706.1.17.profile`)

| Design | Step | Word | B-rep | STEP | Seam term |
|---|---|---|---|---|---|
| spindle-housing-interfaces | block | pad | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) |
| | bored | pocket through | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) |
| | holes | pocket through | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) |
| | **corners** | **fillet** | (26,34,15,30,1,5) | (26,39,15,25,1,5) | **(0,-5,0,+5,0,0)** |
| | lead-in | chamfer | (27,35,16,32,1,5) | (27,41,16,26,1,5) | (0,-6,0,+6,0,0) |

**The fillet adds no seam term:** its faces are quarter cylinders, not periodic, so the term stays the five holes' walls (−5/+5). The chamfer's cone adds the sixth. Also rows for `spindle-housing-dressed` and `-drawing` (13 in all with the above; the same terms).

## The three items of R3's brief
1. **`carved` gains a sign — done.** The derivation had only "volume fell". Rounded concave edges add material, so a round there read as not carved, where OCCT's history marks it (a dress-up's face is carved). Measured on a pocket whose floor edges are rounded:

        before: Fusion rounds carved [false, false, false, false]   OCCT [true, true, true, true]
        after:  Fusion rounds carved [true, true, true, true]       OCCT [true, true, true, true]

   Now `Shape::marked_from(before, removed, dressed)`: new faces are carved if the step removed material **or** is a dress-up; new edges are a cut's (`Origin::Cut`) only where it removed. So an added round is carved and is not a cut. Unit test in `cad-lower` (`with_no_history_…`): the same report with a dress mark. (The red is the measured table above; the unit test was written with the fix.)
2. **A cut wall coplanar with an existing face — shown, not a defect.** A notch cut flush with the block's side faces (`a_cut_wall_flush_with_a_face_is_that_face`): both kernels give nine faces, the flush walls the block's own faces with their own mark, and the marks are equal face by face (three carved: the notch's other wall, its other wall, its floor):

        ["0.0,44.29,27.86 false", "120.0,40.0,30.0 false", "15.0,10.0,30.0 true", "15.0,20.0,45.0 true", "30.0,10.0,45.0 true", "60.0,40.0,0.0 false", "60.0,80.0,30.0 false", "63.0,42.0,60.0 false", "66.43,0.0,27.86 false"]

   The limit stands where a *separate* face is coplanar with a new wall *and* must be told apart; the Euler ledger holds the step to its class.
3. **Edge names read with the timeline rolled back and used at the tip — stated, with the evidence.** The report names edges with the marker at the base step; the fillet and chamfer use `bRepBodies.item(0).edges.item(n)` at the tip. The emitter allows it only when the base is the step immediately before (otherwise `Unemittable` by name), so the tip when the dress-up is made *is* the base step's body, and the numbering is the same body's. Evidence it holds: three dress-ups (the lead-in chamfer, the lead-in on a hole's rim, the corners fillet) made on exactly the edges named, each with volume equal to OCCT's and, for the fillet, the hand figure; a wrong edge changes the volume. **Not proven for a body whose edge order Fusion changes between a rolled-back read and the tip;** none seen in 25 live tests.

## Files
- `crates/cad-fusion/src/emit.rs`: `Fillet`; `emit_edges` shared with the chamfer; `dressed` list and `feature.<name>.dress`; unit test.
- `crates/cad-board/src/topology.rs`, `crates/cad-lower/src/topology.rs`: the sign; `public-api/cad-board.txt` (signature only; budget unchanged).
- `crates/cad-engine/tests/fusion_loop.rs` (4 live tests, `marks` shared), `impact.toml`, `substrate/fusion-2706.1.17.profile`.
- No example, lexicon or `.cad` change.

## Tests
- check-step per commit, 0 failed: 35 s (emitter), 128 s (the sign: reaches `cad-engine`; warm), 8 s, 7 s.
- **check-item green on `da00222`, once: total 112 s**, 10 stages, 0 failed (check-all 81 s), conformance **0 facts differ on both corpora** (t6 53, toolroom 49).
- Live, `CAD_FUSION=1`, serial, on `da00222`: `fusion_loop` **24 of 24**, `fusion.rs` **3 of 3**.

**Cleaned:** `target/fusion-out/loop` and the `/tmp` scratch. Repo `target/` kept.

## The housings, each named
| Design | Result |
|---|---|
| spindle-housing-interfaces | **Built** |
| spindle-housing-dressed | **Built** |
| spindle-housing-drawing | **Built** (the sheet a fact) |
| spindle-housing-plugged | stopped at a word: `plug is not emitted: a pad onto a body` |
| spindle-housing-choice | the 5 mm round refused by the board's check (r/t 0.625, REG-B1, both kernels); the 3 mm: `block is not emitted: a pad onto a body` |

(From the same survey, not part of this box: `spindle-housing`, `-patterned`, `-blind`, `-joined`, `-shop` and `bearing-cap` Built from unchanged source; `bearing-shell` and `spindle-in-shell` stop at `section is not emitted: an arc`.)

## Deviations (with reasons)
1. **The concave case is an inline source, not a corpus design,** so it has no profile rows; no existing design rounds a concave edge. Its seam term is therefore not on the table.
2. **The sign is carried as a second flag to `marked_from`, not a new field on `FaceInfo`.** Nothing needs to know "added" apart from "carved", and a plain record gains no field. If a word one day selects "the added faces", it needs one.
3. **Red for the sign is the measured before/after above, the unit test came with the fix.**
4. **The survey beyond the housings** (the `spindle-housing` family, `bearing-*`) is a by-product I report because the T5.4 exit census wants it; not held by tests.

## Open questions
1. **Next:** the pad onto a body (`drive-mount`, and now `-plugged`, `-choice`), as ruled; then `arc` in a section (`bearing-shell`, `spindle-in-shell`), which the census shows next.
2. **The exit census** (every T6 design and toolroom part Built or stopped-at-word) is now cheap to take: one scripted run over the corpus. Do you want it as the box after `drive-mount`, or with it?

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: this touches neither money nor the universe.
