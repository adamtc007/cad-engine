## ID
cad-core-035-R11 — dispatch EOP-DISPATCH-CAD-T5, T5.4, a pad onto an existing body, then `arc` in a section, then the exit census, tranche T5, on "Rulings on cad-core-035-R10" (2026-11-01, `9504a92`) item 3. Branch main, commits `32aec0c`, `c9fc7e5`, not pushed. **Stopped at the box. No Law 13 halt** (no `.cad` source or word changed).

## Done
**A pad after the first joins the body there, on Fusion: `drive-mount` Built (540387.6128, equal to OCCT's), `spindle-housing-choice` Built (549813.8111, equal). `spindle-housing-plugged` is refused by the board's own check on both kernels (Law 10, the design's point); the plug's pad itself is shown on the design without the two lines that name the lost rim: volume 562648.6732 and 14 faces on both kernels. An arc in a section: `bearing-shell` Built (144218.833, equal), both steps Predicted. `spindle-in-shell` does not stop at the arc any more: it stops at an assembly's document, a different word. The census: 78 of 102 designs Built on Fusion, 24 stop, each with a word (table below).**

### The word (a pad onto a body)
Red was the standing stop, `base is not emitted: a pad onto a body` (R10 receipt, `-plugged`, `-choice`). Written: a pad that is not the first feature is `JoinFeatureOperation` with `participantBodies = [the body]` (the cut's form); the first stays `NewBodyFeatureOperation`. Three pads of the mount side by side, touching or overlapping, join into one solid.

Fusion's raw lines for `drive-mount` (the script re-sent; the joins and the tip):

    RESULT kernel.version=2706.1.17
    RESULT feature.base.bodies=1
    RESULT feature.base.volume=274560.0
    RESULT feature.base.state=ok
    RESULT feature.base.shells_closed=True
    RESULT feature.base.valid=True
    RESULT feature.base.vertices=16
    RESULT feature.base.edges=24
    RESULT feature.base.faces=10
    RESULT feature.base.wires=10
    RESULT feature.base.shells=1
    RESULT feature.plate.bodies=1
    RESULT feature.plate.volume=566400.0
    RESULT feature.plate.state=ok
    RESULT feature.plate.shells_closed=True
    RESULT feature.plate.valid=True
    RESULT feature.plate.vertices=24
    RESULT feature.plate.edges=36
    RESULT feature.plate.faces=14
    RESULT feature.plate.wires=14
    RESULT feature.plate.shells=1
    RESULT body.count=1
    RESULT body.volume=540387.6128
    RESULT body.bbox=72.0000,160.0000,166.0000

Hand: foot 12×160×80 = 153600 + base 54×160×14 = 120960 → 274560 (`base.volume`); + plate 12×160×152 = 291840 → 566400 (`plate.volume`); less 8280π after the pockets → 540387.6128 (`body.volume`).

**The sign (carved for an added pad).** A pad is not a dress-up and removes nothing: `Shape::marked_from(before, removed=false, dressed=false)` leaves what it makes not carved, and a face that existed keeps its mark (the join does not re-mark the foot). Measured, not assumed: at all six steps of the mount the marks equal OCCT's history-derived ones face by face (`mount: <step> marks` / `OCCT marks` in the test output), 0 of 14 faces carved at `plate`, then 4, 5, 9 carved after the three pockets. No change to `marked_from`.

Predicted or Settled: `foot-plate` Predicted; `base`, `plate` and the three pockets after them **Settled** — a pad beside a body is `NeedsRehearsal(BooleanWithBase)` in the board's delta (the counts depend on how the two meet), so the kernel's counts are taken and then held, not predicted; no mismatch to quote. `spindle-housing-choice`'s `block` (a pad on a face, the board's `Boss`) is Predicted; its `bore` is Settled.

### Arc in a section (bearing-shell)
Red: `section is not emitted: an arc`. Written: an arc is `sketchArcs.addByCenterStartSweep(centre, start, sweep)` from the board's centre, radius and angles, its ends held to its neighbours' by the sketch's own coincident constraints (five arcs, ten dof, ten constraints). Measured on the way: one mismatch, `addDiameterDimension` on the rim circle and on an arc with its text at the origin / on the centre — `RuntimeError: 3 : Some input argument is invalid.` (the same refusal as R9's ring); the text now stands off the centre for an arc and for a circle on the origin. `single_loop` accepts arcs only closed end to start and inside every circle round them.

    RESULT kernel.version=2706.1.17
    RESULT feature.shell.bodies=1
    RESULT feature.shell.volume=149692.7441
    RESULT feature.shell.state=ok
    RESULT feature.shell.shells_closed=True
    RESULT feature.shell.valid=True
    RESULT feature.shell.vertices=12
    RESULT feature.shell.edges=17
    RESULT feature.shell.faces=8
    RESULT feature.shell.wires=11
    RESULT feature.shell.shells=1
    RESULT body.count=1
    RESULT body.volume=144218.833
    RESULT body.bbox=80.0000,80.0000,40.0000

Marks equal OCCT's at both steps (8 and 12 faces). Hand: π(40² − 24²…) is not a closed form (five overlapping lobes); the figure is OCCT's, 144218.833, and Fusion's equals it to 1e-3.

### Profile rows (`substrate/fusion-2706.1.17.profile`, +12: 6 `drive-mount`, 4 `spindle-housing-choice`, 2 `bearing-shell`)
Every term already a row's kind: the pockets' periodic walls (`(0,-4|-5|-9,0,+..,0,0)`), `bearing-shell`'s `shell` `(0,-1,0,+1,0,0)` (the rim's seam; the lobes meet at ridges and add none), `bolted` `(0,-5,0,+5,0,0)`; the pads and the fillet `(0,0,0,0,0,0)`. `choice`'s `bore` `(0,-1,0,+1,0,0)`. No new kind of term.

### The census (generated: `the_census`, every design of both corpora on Fusion, one at a time; 546 s)
| corpus | design | status | Fusion / OCCT volume | stops at |
|---|---|---|---|---|
| t6 | bearing-cap | Built | 122134.5151 / 122134.5151 | - |
| t6 | bearing-shell | Built | 144218.8330 / 144218.8330 | - |
| t6 | bed | Built | 16153665.1612 / 16153665.1612 | - |
| t6 | bolted-base | Built | 478115.0444 / 478115.0444 | - |
| t6 | bolted-cover | Built | 188715.6534 / 188715.6534 | - |
| t6 | carriage-cross-slide | Built | 143946.0399 / 143946.0399 | - |
| t6 | carriage-saddle | Built | 632922.5222 / 632922.5222 | - |
| t6 | carriage-tool-post | Built | 179404.5237 / 179404.5237 | - |
| t6 | carriage | Failed | - | an assembly's document (the kernel does not offer one) |
| t6 | cube-drawing | Built | 125000.0000 / 125000.0000 | - |
| t6 | datum-planes | Built | 564878.7620 / 564878.7620 | - |
| t6 | drive-cap | Built | 97874.4342 / 97874.4342 | - |
| t6 | drive-key | Built | 1120.0000 / 1120.0000 | - |
| t6 | drive-mount | Built | 540387.6128 / 540387.6128 | - |
| t6 | drive-pulley | Built | 136363.4534 / 136363.4534 | - |
| t6 | drive | Failed | - | a second body (Part is not emitted) |
| t6 | feed-bearing-block | Built | 55550.9744 / 55550.9744 | - |
| t6 | feed-half-nut | Built | 32925.7851 / 32925.7851 | - |
| t6 | feed-leadscrew | Built | 110053.0285 / 110053.0285 | - |
| t6 | feed | Failed | - | an assembly's document (the kernel does not offer one) |
| t6 | fixture-plate | Built | 271643.6924 / 271643.6924 | - |
| t6 | headstock-housing | Built | 6027417.9408 / 6027417.9408 | - |
| t6 | headstock-parts | Failed | - | an assembly's document (the kernel does not offer one) |
| t6 | headstock | Failed | - | an assembly's document (the kernel does not offer one) |
| t6 | lathe | Failed | - | an assembly's document (the kernel does not offer one) |
| t6 | lead-in | Built | 499748.5639 / 499748.5639 | - |
| t6 | motor-pulley | Built | 39519.1024 / 39519.1024 | - |
| t6 | motor-rotor | Failed | - | a second body (Part is not emitted) |
| t6 | motor-stator | Failed | - | a second body (Part is not emitted) |
| t6 | motor | Failed | - | a second body (Part is not emitted) |
| t6 | nose-cap | Built | 144307.1736 / 144307.1736 | - |
| t6 | plate | Built | 7214.6018 / 7214.6018 | - |
| t6 | shop | Built | - / - | - |
| t6 | spigot-cap-import | Failed | - | a second body (Part is not emitted) |
| t6 | spigot-cap | Built | 30630.5284 / 30630.5284 | - |
| t6 | spindle-housing-blind | Built | 513670.8018 / 513670.8018 | - |
| t6 | spindle-housing-choice | Built | 549813.8111 / 549813.8111 | - |
| t6 | spindle-housing-drawing | Built | 487186.5705 / 487186.5705 | - |
| t6 | spindle-housing-dressed | Built | 487186.5705 / 487186.5705 | - |
| t6 | spindle-housing-interfaces | Built | 487186.5705 / 487186.5705 | - |
| t6 | spindle-housing-joined | Built | 488538.0605 / 488538.0605 | - |
| t6 | spindle-housing-patterned | Built | 488538.0605 / 488538.0605 | - |
| t6 | spindle-housing-plugged | Failed | - | refused by the board, Law 10 (the design's point), same on OCCT |
| t6 | spindle-housing-shop | Built | 546814.6671 / 546814.6671 | - |
| t6 | spindle-housing | Built | 488538.0605 / 488538.0605 | - |
| t6 | spindle-in-shell | Failed | - | an assembly's document (the kernel does not offer one) |
| t6 | spindle | Built | 637574.9671 / 637574.9671 | - |
| t6 | tailstock-base | Built | 1290436.5161 / 1290436.5161 | - |
| t6 | tailstock-body | Failed | - | split: B-rep ≠ STEP (1 seam, v17/e25 vs v18/e27, loops 12 vs 11) |
| t6 | tailstock-clamp | Built | 8796.4594 / 8796.4594 | - |
| t6 | tailstock-quill | Built | 173193.8503 / 173193.8503 | - |
| t6 | tailstock | Failed | - | split: B-rep ≠ STEP (1 seam, v17/e25 vs v18/e27, loops 12 vs 11) |
| t6 | taper-shaft | Built | 101709.0622 / 101709.0622 | - |
| toolroom | babbitt-shell | Built | 103647.4248 / 103647.4248 | - |
| toolroom | bed-bottom | Built | 5292730.2561 / 5292730.2561 | - |
| toolroom | bed-top | Built | 5681873.0889 / 5681873.0889 | - |
| toolroom | bed-wall | Built | 3763188.0596 / 3763188.0596 | - |
| toolroom | bed | Failed | - | an assembly's document (the kernel does not offer one) |
| toolroom | brief | Built | - / - | - |
| toolroom | carrier-body | Built | 1356034.4575 / 1356034.4575 | - |
| toolroom | carrier-motor | Failed | - | a second body (Part is not emitted) |
| toolroom | common-holder | Built | 790045.5541 / 790045.5541 | - |
| toolroom | cross-slide | Built | 4093492.1869 / 4093492.1869 | - |
| toolroom | dowel | Built | 1963.4954 / 1963.4954 | - |
| toolroom | flush-table | Built | 3050794.2496 / 3050794.2496 | - |
| toolroom | headstock | Built | 7066464.6335 / 7066464.6335 | - |
| toolroom | huron-base | Built | 935855.0926 / 935855.0926 | - |
| toolroom | huron-output | Built | 1185870.7234 / 1185870.7234 | - |
| toolroom | huron-swivel | Built | 4074432.9664 / 4074432.9664 | - |
| toolroom | lacking | Built | - / - | - |
| toolroom | large-wheel-cassette | Failed | - | an assembly's document (the kernel does not offer one) |
| toolroom | lw-housing | Built | 1264210.2632 / 1264210.2632 | - |
| toolroom | lw-input | Built | 30969.8204 / 30969.8204 | - |
| toolroom | lw-spindle | Built | 278841.4807 / 278841.4807 | - |
| toolroom | powered-carrier | Failed | - | a second body (Part is not emitted) |
| toolroom | qsm-back | Built | 34465.0307 / 34465.0307 | - |
| toolroom | qsm-cassette | Failed | - | key-pad: B-rep ≠ STEP (10 seams, e31 vs e42, loops 44 vs 34) |
| toolroom | qsm-counter | Built | 22086.7391 / 22086.7391 | - |
| toolroom | qsm-fork | Built | 9022.6541 / 9022.6541 | - |
| toolroom | qsm-gearbox | Failed | - | key-pad: B-rep ≠ STEP (10 seams, e31 vs e42, loops 44 vs 34) |
| toolroom | qsm-housing | Built | 961153.3235 / 961153.3235 | - |
| toolroom | qsm-input | Built | 9933.4646 / 9933.4646 | - |
| toolroom | qsm-lid | Built | 215856.8677 / 215856.8677 | - |
| toolroom | qsm-selector | Built | 381.8020 / 381.8020 | - |
| toolroom | qsm-spindle | Failed | - | key-pad: B-rep ≠ STEP (10 seams, e31 vs e42, loops 44 vs 34) |
| toolroom | qsm-wheel-30 | Built | 2010.6193 / 2010.6193 | - |
| toolroom | qsm-wheel-37 | Built | 3896.5802 / 3896.5802 | - |
| toolroom | qsm-wheel-43 | Built | 5826.7747 / 5826.7747 | - |
| toolroom | qsm-wheel-68 | Built | 16985.7118 / 16985.7118 | - |
| toolroom | radford-holder | Built | 475034.5157 / 475034.5157 | - |
| toolroom | rear-carriage | Built | 2157960.3986 / 2157960.3986 | - |
| toolroom | rear-centre | Built | 2383063.2799 / 2383063.2799 | - |
| toolroom | rear-die-head | Built | 2338884.6332 / 2338884.6332 | - |
| toolroom | rotary-table | Built | 2957088.4715 / 2957088.4715 | - |
| toolroom | saddle | Built | 1716000.0000 / 1716000.0000 | - |
| toolroom | small-tool-cassette | Failed | - | an assembly's document (the kernel does not offer one) |
| toolroom | spindle | Built | 928325.6220 / 928325.6220 | - |
| toolroom | st-housing | Built | 1092302.3132 / 1092302.3132 | - |
| toolroom | st-input | Built | 41337.0761 / 41337.0761 | - |
| toolroom | st-spindle | Built | 96138.2330 / 96138.2330 | - |
| toolroom | toolroom-lathe-made | Failed | - | an assembly's document (the kernel does not offer one) |
| toolroom | toolroom-lathe | Failed | - | an assembly's document (the kernel does not offer one) |

78 Built; 24 stop. By word:
- **an assembly's document** (the kernel does not offer one): carriage, feed, headstock-parts, headstock, spindle-in-shell, bed, large-wheel-cassette, small-tool-cassette; and, through their parts, lathe, toolroom-lathe, toolroom-lathe-made. *This is the word T5 has not written* and the largest block (11).
- **a second body** (`Part is not emitted`): motor-stator, motor-rotor, spigot-cap-import, carrier-motor; through parts: motor, drive, powered-carrier (7).
- **B-rep ≠ STEP, Fusion's own counts** (a seam term not yet a row): `tailstock-body` at `split` — B-rep (17,25,10,12,1,1), STEP (18,27,10,11,1,1) "with 1 seams"; `qsm-spindle` at `key-pad` — B-rep (27,31,25,44,1,0), STEP (28,42,25,34,1,0) "with 10 seams"; through parts: tailstock, qsm-cassette, qsm-gearbox (5). These are mismatches of the kind R7 fixed (a periodic face under a cut), here for a split and a key pad; not touched in this box.
- **refused by the board (Law 10)**: spindle-housing-plugged (1), the same on OCCT; it is not a stop to clear.

## Files
`crates/cad-fusion/src/emit.rs` (pad join; arcs; the text point; `single_loop`; 2 unit tests), `crates/cad-fusion/tests/emit.rs` (a test that named `bearing-shell` as the next refused word removed: its word is written; unit tests carry the refusals), `crates/cad-engine/tests/fusion_loop.rs` (`a_pad_joins_the_body_it_stands_on`, `the_pad_onto_a_body_housings`, `an_arc_in_a_section_is_the_lobed_shell`, `the_census`; the R10 test renamed `the_dressed_and_drawing_housings_are_built`), `crates/cad-engine/tests/impact.toml` (regenerated), `substrate/fusion-2706.1.17.profile` (+12 rows). No `.cad`, lexicon, V&S or `AGENTS.md` change.

## Tests
check-step per commit (`32aec0c`: 12 s after a fmt and a stale-map re-run; `c9fc7e5`: 18 s after three clippy/test fixes below). **check-item green, 124 s** (check-all 94 s, conformance 25 s, 0 facts differ on both corpora, appendices `--check` clean). Live Fusion, serial, `CAD_FUSION=1`: the three new tests pass, the census ran once alone.

## Deviations (with reasons)
1. `spindle-housing-plugged` is not Built: its two lines naming the lost rim make the board refuse it before any kernel runs, on both kernels, by design (Law 10). Its pad is shown on a copy without those lines, an inline source, so it has no profile rows (a row is named by design).
2. `spindle-in-shell` is not Built: the arc is done, the assembly is the stop. Not begun.
3. I removed `a_word_not_written_is_refused_by_name` (cad-fusion `tests/emit.rs`): it held `bearing-shell` as "the next word", now written; a replacement on crossing circles is refused by the board before the emitter, so the refusals are held by the emitter's unit tests.
4. The pad's join also names the body (`participantBodies`), as the cuts do; not measured whether Join needs it (it ran with it).
5. The census is a test, not a script under `scripts/`: it needs the live add-in and is run alone; its output is `target/fusion-out/census.tsv`, committed here only as the table above.
6. Joins were measured only for pads whose profile touches or overlaps the body (the mount, the choice housing, the plug). A pad that does not touch it would leave two bodies and a `Part` that is not emitted: not measured.

## Open questions
1. **The next word**: `an assembly's document` is 11 of the 24 stops and the only one every T6 assembly and the toolroom's made files share. Next box? It is a larger word than the others (a second document, the mates).
2. `a second body` (7) and the two seam-term mismatches (`split`, `key-pad`: 5) are smaller; take them first, or after the assembly?
3. Is `Settled` (not Predicted) for a pad beside a body acceptable for T5.4's exit, or does the board owe a delta for it?

## R/T
R: not touched. T: T5.4 exit census produced; not yet exit (24 stops, 3 words).

## INV
Law 13 held: no `.cad` change. Law 5/6: the join and arcs are refused by name where unmeasured (`single_loop`); every stop above carries a word; no mismatch absorbed (the dimension refusal was measured and quoted). Cleaned: `target/fusion-out/loop`, `target/fusion-out/census` and `/tmp` scratch (`/tmp/o11`, `/tmp/*.log`, `/tmp/census.md`, `/tmp/rows11.txt`, `/tmp/probe.py`); disk 582 GB free, so no `cargo clean`.
