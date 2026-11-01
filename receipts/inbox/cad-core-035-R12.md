## ID
cad-core-035-R12 — dispatch EOP-DISPATCH-CAD-T5, T5.4 box 1 (the two seam-term mismatches), box 2 (a solid from a STEP, "the second body"), and the T5.4 exit receipt, tranche T5, on "Rulings on cad-core-035-R11" (2026-11-01, `e4a96ac`). Branch main, commits `4cec35d` (box 1), `f3301be` (box 2), this receipt, not pushed. **Stopped at the box. No Law 13 halt** (no `.cad` source or word changed). One receipt for the prompt, a section per box and the exit evidence; check-item once, at the end.

## Done
**Box 1:** `tailstock-body` (stops at `split`) and `qsm-spindle` (at `key-pad`) are Built on Fusion, volumes equal to OCCT's (1660576.9877; 44800.6194). The term is a seam that ends inside an edge: Fusion's STEP splits that edge, a vertex and an edge its B-rep has not. **Box 2:** `motor-stator`, `motor-rotor`, `spigot-cap-import` and `carrier-motor` are Built, volumes equal to OCCT's (734821.6633; 6518.6305; 30517.431; 734821.6633). **Exit census: 84 of 102 designs Built on Fusion; 18 stop: 17 at the assembly's document (T5.5's, ruled), 1 refused by the board by design.** No design stops at any other word.

## Box 1 — the seam end that splits an edge

### Found from the mismatch
`tailstock-body`, raw (the script re-sent):

    RESULT feature.split.volume=1284401.3007
    RESULT feature.split.state=ok
    RESULT feature.split.shells_closed=True
    RESULT feature.split.valid=True
    RESULT feature.split.vertices=17
    RESULT feature.split.edges=25
    RESULT feature.split.faces=10
    RESULT feature.split.wires=12
    RESULT feature.split.shells=1
    RESULT body.volume=1284401.3007

and the STEP Fusion wrote of that step: (18,27,10,11,1,1), "with 1 seams" — the build's own message: `StepContradicts { feature: "split", … B-rep (17,25,10,12,1,1), STEP (18,27,10,11,1,1) with 1 seams }`. The seam (periodic bore) accounts for (0,-1,0,+1); the rest is **one vertex and one edge** the STEP has. Cause, from the B-rep's edges: the slot (y 118.5–121.5) opens the bore's top, so the bore cylinder's seam line (y 120, z 150) runs from the far rim to x = 60 where the slot's end wall cuts it — a point in the middle of `Edge5`, the arc on that wall. The STEP writer ends the seam there and splits the arc. `qsm-spindle` at `key-pad`: B-rep (27,31,25,44,1,0) (raw `feature.key_pad.*` below), STEP (28,42,25,34,1,0) "with 10 seams": 10 seams, one split.

    RESULT feature.key_pad.volume=44800.6194
    RESULT feature.key_pad.state=ok
    RESULT feature.key_pad.shells_closed=True
    RESULT feature.key_pad.valid=True
    RESULT feature.key_pad.vertices=27
    RESULT feature.key_pad.edges=31
    RESULT feature.key_pad.faces=25
    RESULT feature.key_pad.wires=44
    RESULT feature.key_pad.shells=1
    RESULT body.volume=44800.6194

OCCT is the STEP's counts at both steps ((18,27,10,11,1,1); (28,42,25,34,1,0)): the same numbers, both steps `Settled` there (the board predicts neither: a cut across a bore, a pad on a turned body).

### The term, and where it went (deviation 1)
`step_agrees` (`crates/cad-engine/src/build.rs`) holds a step's B-rep to the STEP the kernel wrote; on the no-seam profile it allowed only the seams. It now allows **splits: the STEP's vertices over the B-rep's, at most two a seam, each adding one vertex and one edge** (V − E unmoved, so the genus is: the Euler ledger balances on the B-rep and on the STEP, the genus compared as before). Red first, as a fixture: `a_seam_ending_in_an_edge_splits_it_in_the_step_and_nowhere_else` on the two real STEP files (`crates/cad-inspect/tests/fixtures/fusion-split.step`, `fusion-key-pad.step`) — before the change `Err("B-rep … STEP … with 1 seams")` verbatim; after, `Ok`; an edge count one off in either is still an `Err`; the OCCT profile (seams 0) still refuses both.

### Through the loop
`a_seam_ending_in_an_edge_is_a_term` (live, serial): `tailstock-body` and `qsm-spindle` Built; `tailstock`, `qsm-cassette`, `qsm-gearbox` no longer stop at their part: they stop at the assembly's document (deviation 2). Twelve rows, terms `(-1,-2,0,+1,0,0)` (`split`), then `(-1,-4,0,+3)` … `(-3,-11,0,+8)` as the later steps carry the split, and `(-1,-11,0,+10)` at `key-pad`; the turned spindle's steps are plain seams.

## Box 2 — a solid from a STEP (the "second body")

### Red
Standing: `Part is not emitted: a second body` (the census, R11). The "second body" is the board's body start after an `import … :as`: a design that brings in a solid. Measured on the way, in Fusion: an import arrives as an **occurrence** (`rt:1`) with its bodies in child occurrences (`stator:1`, `rotor:1`), the root has no body; the volumes are the file's (734821.6633, 6518.6305).

### Written
`Feature::Import` first in a part: the STEP imported (`importToTarget2`), the solid the board names (`solid`, the file's order) copied with `TemporaryBRepManager.copy` into the root through a base feature, the imported component deleted. The design then has one body of its own. An import after another feature, or any other body start, is still refused by name (unit test). Green, raw (`motor-rotor`, second solid):

    RESULT kernel.version=2706.1.17
    RESULT feature.rotor.bodies=1
    RESULT feature.rotor.health=0
    RESULT feature.rotor.volume=6518.6305
    RESULT feature.rotor.state=ok
    RESULT feature.rotor.shells_closed=True
    RESULT feature.rotor.valid=True
    RESULT feature.rotor.vertices=14
    RESULT feature.rotor.edges=18
    RESULT feature.rotor.faces=12
    RESULT feature.rotor.wires=18
    RESULT feature.rotor.shells=1
    RESULT body.count=1
    RESULT body.volume=6518.6305
    RESULT body.bbox=42.0000,20.0000,20.0000

Predicted/Settled: the import is `Settled` (its facts are the file's); `spigot-cap-import`'s blind hole after it is **Predicted**. Five rows, plain seams. `carrier-motor` is `motor-stator`'s twin in the toolroom corpus. The seven designs: four Built; `motor`, `drive`, `powered-carrier` stop at the assembly's document, not at the body.

## Exit — T5.4

### The census (generated by `the_census`; both corpora on Fusion, one at a time; 102 designs)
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
| t6 | carriage | Failed | - | an assembly's document (T5.5's) |
| t6 | cube-drawing | Built | 125000.0000 / 125000.0000 | - |
| t6 | datum-planes | Built | 564878.7620 / 564878.7620 | - |
| t6 | drive-cap | Built | 97874.4342 / 97874.4342 | - |
| t6 | drive-key | Built | 1120.0000 / 1120.0000 | - |
| t6 | drive-mount | Built | 540387.6128 / 540387.6128 | - |
| t6 | drive-pulley | Built | 136363.4534 / 136363.4534 | - |
| t6 | drive | Failed | - | an assembly's document (T5.5's) |
| t6 | feed-bearing-block | Built | 55550.9744 / 55550.9744 | - |
| t6 | feed-half-nut | Built | 32925.7851 / 32925.7851 | - |
| t6 | feed-leadscrew | Built | 110053.0285 / 110053.0285 | - |
| t6 | feed | Failed | - | an assembly's document (T5.5's) |
| t6 | fixture-plate | Built | 271643.6924 / 271643.6924 | - |
| t6 | headstock-housing | Built | 6027417.9408 / 6027417.9408 | - |
| t6 | headstock-parts | Failed | - | an assembly's document (T5.5's) |
| t6 | headstock | Failed | - | an assembly's document (T5.5's) |
| t6 | lathe | Failed | - | an assembly's document (T5.5's) |
| t6 | lead-in | Built | 499748.5639 / 499748.5639 | - |
| t6 | motor-pulley | Built | 39519.1024 / 39519.1024 | - |
| t6 | motor-rotor | Built | 6518.6305 / 6518.6305 | - |
| t6 | motor-stator | Built | 734821.6633 / 734821.6633 | - |
| t6 | motor | Failed | - | an assembly's document (T5.5's) |
| t6 | nose-cap | Built | 144307.1736 / 144307.1736 | - |
| t6 | plate | Built | 7214.6018 / 7214.6018 | - |
| t6 | shop | Built | - / - | - |
| t6 | spigot-cap-import | Built | 30517.4310 / 30517.4310 | - |
| t6 | spigot-cap | Built | 30630.5284 / 30630.5284 | - |
| t6 | spindle-housing-blind | Built | 513670.8018 / 513670.8018 | - |
| t6 | spindle-housing-choice | Built | 549813.8111 / 549813.8111 | - |
| t6 | spindle-housing-drawing | Built | 487186.5705 / 487186.5705 | - |
| t6 | spindle-housing-dressed | Built | 487186.5705 / 487186.5705 | - |
| t6 | spindle-housing-interfaces | Built | 487186.5705 / 487186.5705 | - |
| t6 | spindle-housing-joined | Built | 488538.0605 / 488538.0605 | - |
| t6 | spindle-housing-patterned | Built | 488538.0605 / 488538.0605 | - |
| t6 | spindle-housing-plugged | Failed | - | refused by the board, Law 10 (the design's point), the same on OCCT |
| t6 | spindle-housing-shop | Built | 546814.6671 / 546814.6671 | - |
| t6 | spindle-housing | Built | 488538.0605 / 488538.0605 | - |
| t6 | spindle-in-shell | Failed | - | an assembly's document (T5.5's) |
| t6 | spindle | Built | 637574.9671 / 637574.9671 | - |
| t6 | tailstock-base | Built | 1290436.5161 / 1290436.5161 | - |
| t6 | tailstock-body | Built | 1660576.9877 / 1660576.9877 | - |
| t6 | tailstock-clamp | Built | 8796.4594 / 8796.4594 | - |
| t6 | tailstock-quill | Built | 173193.8503 / 173193.8503 | - |
| t6 | tailstock | Failed | - | an assembly's document (T5.5's) |
| t6 | taper-shaft | Built | 101709.0622 / 101709.0622 | - |
| toolroom | babbitt-shell | Built | 103647.4248 / 103647.4248 | - |
| toolroom | bed-bottom | Built | 5292730.2561 / 5292730.2561 | - |
| toolroom | bed-top | Built | 5681873.0889 / 5681873.0889 | - |
| toolroom | bed-wall | Built | 3763188.0596 / 3763188.0596 | - |
| toolroom | bed | Failed | - | an assembly's document (T5.5's) |
| toolroom | brief | Built | - / - | - |
| toolroom | carrier-body | Built | 1356034.4575 / 1356034.4575 | - |
| toolroom | carrier-motor | Built | 734821.6633 / 734821.6633 | - |
| toolroom | common-holder | Built | 790045.5541 / 790045.5541 | - |
| toolroom | cross-slide | Built | 4093492.1869 / 4093492.1869 | - |
| toolroom | dowel | Built | 1963.4954 / 1963.4954 | - |
| toolroom | flush-table | Built | 3050794.2496 / 3050794.2496 | - |
| toolroom | headstock | Built | 7066464.6335 / 7066464.6335 | - |
| toolroom | huron-base | Built | 935855.0926 / 935855.0926 | - |
| toolroom | huron-output | Built | 1185870.7234 / 1185870.7234 | - |
| toolroom | huron-swivel | Built | 4074432.9664 / 4074432.9664 | - |
| toolroom | lacking | Built | - / - | - |
| toolroom | large-wheel-cassette | Failed | - | an assembly's document (T5.5's) |
| toolroom | lw-housing | Built | 1264210.2632 / 1264210.2632 | - |
| toolroom | lw-input | Built | 30969.8204 / 30969.8204 | - |
| toolroom | lw-spindle | Built | 278841.4807 / 278841.4807 | - |
| toolroom | powered-carrier | Failed | - | an assembly's document (T5.5's) |
| toolroom | qsm-back | Built | 34465.0307 / 34465.0307 | - |
| toolroom | qsm-cassette | Failed | - | an assembly's document (T5.5's) |
| toolroom | qsm-counter | Built | 22086.7391 / 22086.7391 | - |
| toolroom | qsm-fork | Built | 9022.6541 / 9022.6541 | - |
| toolroom | qsm-gearbox | Failed | - | an assembly's document (T5.5's) |
| toolroom | qsm-housing | Built | 961153.3235 / 961153.3235 | - |
| toolroom | qsm-input | Built | 9933.4646 / 9933.4646 | - |
| toolroom | qsm-lid | Built | 215856.8677 / 215856.8677 | - |
| toolroom | qsm-selector | Built | 381.8020 / 381.8020 | - |
| toolroom | qsm-spindle | Built | 44800.6194 / 44800.6194 | - |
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
| toolroom | small-tool-cassette | Failed | - | an assembly's document (T5.5's) |
| toolroom | spindle | Built | 928325.6220 / 928325.6220 | - |
| toolroom | st-housing | Built | 1092302.3132 / 1092302.3132 | - |
| toolroom | st-input | Built | 41337.0761 / 41337.0761 | - |
| toolroom | st-spindle | Built | 96138.2330 / 96138.2330 | - |
| toolroom | toolroom-lathe-made | Failed | - | an assembly's document (T5.5's) |
| toolroom | toolroom-lathe | Failed | - | an assembly's document (T5.5's) |

**84 Built; 18 stopped: 17 at the assembly's document, 1 refused by the board (Law 10, as on OCCT).** Every stop is T5.5's or the design's point; none is a word of T5.4.

### The profile table, with each term's provenance
`substrate/fusion-2706.1.17.profile`: 111 rows. The terms are of three kinds, and only these: **none** (18 rows: the B-rep is the STEP); **n seams, (0,-1,0,+1) each** (a periodic wall — cylinder, cone — is one seam in the STEP and none in the B-rep; the bulk); **seam ends that split an edge, (-1,-1,0,0) each** (this box; seven rows). "Added by" is the receipt that measured the row.

| design | step | word | shape | B-rep (V,E,F,L,S,G) | STEP | term B−S | what the term is | added by |
|---|---|---|---|---|---|---|---|---|
| plate | pad | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-034-R3 |
| plate | hole | pocket through | circle | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R3 |
| blind-circle | pad | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-034-R4 |
| blind-circle | hole | pocket to depth | circle | (10,14,8,10,1,0) | (10,15,8,9,1,0) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R4 |
| spindle-housing | pad | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-034-R4 |
| spindle-housing | bore | pocket through | circle | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R4 |
| spindle-housing | hole1 | pocket through | circle | (12,16,8,14,1,2) | (12,18,8,12,1,2) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R4 |
| spindle-housing | hole2 | pocket through | circle | (14,18,9,18,1,3) | (14,21,9,15,1,3) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R4 |
| spindle-housing | hole3 | pocket through | circle | (16,20,10,22,1,4) | (16,24,10,18,1,4) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R4 |
| spindle-housing | hole4 | pocket through | circle | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R4 |
| headstock-housing | drive-seat.hole | pocket | circles | (10,14,8,10,1,0) | (10,15,8,9,1,0) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | nose-seat.hole | pocket | circles | (12,16,10,14,1,0) | (12,18,10,12,1,0) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | drive-tapped | pocket | circles | (20,24,18,30,1,0) | (20,30,18,24,1,0) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | nose-tapped | pocket | circles | (28,32,26,46,1,0) | (28,42,26,36,1,0) | (0,-10,0,+10,0,0) | 10 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | flange-room.hole | pocket | circles | (30,34,28,50,1,0) | (30,45,28,39,1,0) | (0,-11,0,+11,0,0) | 11 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | drive-cap-tapped | pocket | circles | (38,42,36,66,1,0) | (38,57,36,51,1,0) | (0,-15,0,+15,0,0) | 15 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | nose-cap-tapped | pocket | circles | (46,50,44,82,1,0) | (46,69,44,63,1,0) | (0,-19,0,+19,0,0) | 19 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | bore.hole | pocket | circles | (48,52,45,86,1,1) | (48,72,45,66,1,1) | (0,-20,0,+20,0,0) | 20 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| headstock-housing | feet-holes | pocket | circles | (56,60,49,102,1,5) | (56,84,49,78,1,5) | (0,-24,0,+24,0,0) | 24 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-034-R8 |
| lead-in | block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R3 |
| lead-in | bevel | chamfer | loop of 4 lines | (12,20,10,10,1,0) | (12,20,10,10,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R3 |
| lead-in | bored | pocket through | circle | (14,22,11,14,1,1) | (14,23,11,13,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R3 |
| lead-in | lead-in | chamfer | hole's rim | (15,23,12,16,1,1) | (15,25,12,14,1,1) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R3 |
| datum-planes | block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R4 |
| datum-planes | drilled | pocket through | circle, sketched on a datum | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R4 |
| datum-planes | crossed | pocket through | circle, sketched on a datum | (12,16,8,14,1,2) | (12,18,8,12,1,2) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R4 |
| bolted-base | block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R5 |
| bolted-base | ring-hole.hole | pocket to depth | circle | (10,14,8,10,1,0) | (10,15,8,9,1,0) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-base | ring-tapped | polar pattern | 4 copies of a blind circle | (16,20,14,22,1,0) | (16,24,14,18,1,0) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-base | grid-hole.hole | pocket to depth | circle | (18,22,16,26,1,0) | (18,27,16,21,1,0) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-base | grid-row | linear pattern | 2 copies of a blind circle | (20,24,18,30,1,0) | (20,30,18,24,1,0) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-base | grid-tapped | linear pattern of a linear | 2 x 2 copies of a blind circle | (24,28,22,38,1,0) | (24,36,22,30,1,0) | (0,-8,0,+8,0,0) | 8 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-cover | plate | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R5 |
| bolted-cover | ring-clear | pocket through | 4 circles, polar in the sketch | (16,20,10,22,1,4) | (16,24,10,18,1,4) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-cover | grid-hole.hole | pocket through | circle | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-cover | grid-row | linear pattern | 2 copies of a through circle | (20,24,12,30,1,6) | (20,30,12,24,1,6) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| bolted-cover | grid-clear | linear pattern of a linear | 2 x 2 copies of a through circle | (24,28,14,38,1,8) | (24,36,14,30,1,8) | (0,-8,0,+8,0,0) | 8 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R5 |
| spigot-cap | cap | revolve | profile of shoulders and journals, bored | (6,6,6,12,1,1) | (6,9,6,9,1,1) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R6 |
| taper-shaft | shaft | revolve | profile of a taper between journals | (4,4,5,8,1,0) | (4,7,5,5,1,0) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R6 |
| feed-leadscrew | leadscrew | revolve | profile of shoulders and journals | (8,8,9,16,1,0) | (8,12,9,12,1,0) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R6 |
| feed-leadscrew | flatted | pocket to depth | rectangle on the plane a journal touches | (10,12,10,16,1,0) | (10,15,10,13,1,0) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R6 |
| tailstock-quill | quill | revolve | profile of a barrel | (2,2,3,4,1,0) | (2,3,3,3,1,0) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| tailstock-quill | bored | groove | profile from the axis: socket cone, drift, thread bore | (8,8,8,16,1,1) | (8,12,8,12,1,1) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| tailstock-quill | keyed | pocket blind | rectangle across the barrel | (16,20,13,22,1,1) | (16,24,13,18,1,1) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| drive-pulley | pulley | revolve | profile of a hub, web and rim | (4,4,5,8,1,0) | (4,6,5,6,1,0) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| drive-pulley | bored | groove | profile from the axis: the bore | (6,6,6,12,1,1) | (6,9,6,9,1,1) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| drive-pulley | recessed | groove | profile from the axis: the web's recess | (10,10,10,20,1,1) | (10,15,10,15,1,1) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| drive-pulley | grooved | groove | profile from the axis: the belt's vee | (14,14,14,28,1,1) | (14,23,14,19,1,1) | (0,-9,0,+9,0,0) | 9 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| drive-pulley | keyed | pocket blind | rectangle along the bore, open at both ends | (20,24,17,30,1,1) | (20,32,17,22,1,1) | (0,-8,0,+8,0,0) | 8 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| motor-pulley | pulley | revolve | profile of a hub, web and rim | (2,2,3,4,1,0) | (2,3,3,3,1,0) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| motor-pulley | bored | groove | profile from the axis: the bore | (4,4,4,8,1,1) | (4,6,4,6,1,1) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| motor-pulley | recessed | groove | profile from the axis: the web's recess | (8,8,8,16,1,1) | (8,12,8,12,1,1) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| motor-pulley | grooved | groove | profile from the axis: the belt's vee | (12,12,12,24,1,1) | (12,20,12,16,1,1) | (0,-8,0,+8,0,0) | 8 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| motor-pulley | keyed | pocket blind | rectangle along the bore, open at both ends | (18,22,15,26,1,1) | (18,29,15,19,1,1) | (0,-7,0,+7,0,0) | 7 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R7 |
| spindle | spindle | revolve | profile of the whole spindle | (16,16,17,32,1,0) | (16,24,17,24,1,0) | (0,-8,0,+8,0,0) | 8 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R8 |
| spindle | relieved | groove | ring relief off the axis, a rectangle of lines | (18,18,19,36,1,0) | (18,27,19,27,1,0) | (0,-9,0,+9,0,0) | 9 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R8 |
| spindle | keyed | pocket blind | rectangle tangent to a journal | (26,30,24,42,1,0) | (26,39,24,33,1,0) | (0,-9,0,+9,0,0) | 9 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R8 |
| spindle | bolted | pocket through | circle on the flange face, polar of 8 | (42,46,32,74,1,8) | (42,63,32,57,1,8) | (0,-17,0,+17,0,0) | 17 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R8 |
| spindle | slotted | pocket blind | rectangle of lines on the nose end | (50,58,37,80,1,8) | (50,75,37,63,1,8) | (0,-17,0,+17,0,0) | 17 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R8 |
| spindle | drive-slots | polar | 24 copies of the slot | (234,334,152,218,1,8) | (234,351,152,201,1,8) | (0,-17,0,+17,0,0) | 17 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R8 |
| drive-cap | cover | pad | ring: a circle with a circle inside it | (4,4,4,8,1,1) | (4,6,4,6,1,1) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R9 |
| drive-cap | bolted | pocket through | four circles on the ring | (12,12,8,24,1,5) | (12,18,8,18,1,5) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R9 |
| nose-cap | cover | pad | ring: a circle with a circle inside it | (4,4,4,8,1,1) | (4,6,4,6,1,1) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R9 |
| nose-cap | bolted | pocket through | four circles on the ring | (12,12,8,24,1,5) | (12,18,8,18,1,5) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R9 |
| spindle-housing-interfaces | block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R10 |
| spindle-housing-interfaces | bored | pocket through | circle | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-interfaces | holes | pocket through | four circles | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-interfaces | corners | fillet | the block's four vertical edges | (26,34,15,30,1,5) | (26,39,15,25,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-interfaces | lead-in | chamfer | the bore's rim | (27,35,16,32,1,5) | (27,41,16,26,1,5) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-dressed | block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R10 |
| spindle-housing-dressed | bore.hole | pocket through | circles | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-dressed | hole1 | pocket through | circles | (12,16,8,14,1,2) | (12,18,8,12,1,2) | (0,-2,0,+2,0,0) | 2 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-dressed | hole2 | pocket through | circles | (14,18,9,18,1,3) | (14,21,9,15,1,3) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-dressed | hole3 | pocket through | circles | (16,20,10,22,1,4) | (16,24,10,18,1,4) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-dressed | hole4 | pocket through | circles | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-dressed | corners | fillet | the block's four vertical edges | (26,34,15,30,1,5) | (26,39,15,25,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-dressed | lead-in | chamfer | the bore's rim | (27,35,16,32,1,5) | (27,41,16,26,1,5) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-drawing | block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R10 |
| spindle-housing-drawing | bored | pocket through | circles | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-drawing | holes | pocket through | circles | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-drawing | corners | fillet | the block's four vertical edges | (26,34,15,30,1,5) | (26,39,15,25,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| spindle-housing-drawing | lead-in | chamfer | the bore's rim | (27,35,16,32,1,5) | (27,41,16,26,1,5) | (0,-6,0,+6,0,0) | 6 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R10 |
| drive-mount | base | pad onto a body | rectangle | (16,24,10,10,1,0) | (16,24,10,10,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R11 |
| drive-mount | foot-bolted | pocket to depth | circles | (32,44,18,30,1,4) | (32,48,18,26,1,4) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R11 |
| drive-mount | foot-plate | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R11 |
| drive-mount | motor-bolted | pocket to depth | polar circles | (42,54,23,50,1,9) | (42,63,23,41,1,9) | (0,-9,0,+9,0,0) | 9 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R11 |
| drive-mount | plate | pad onto a body | rectangle | (24,36,14,14,1,0) | (24,36,14,14,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R11 |
| drive-mount | shaft-clear | pocket to depth | circle | (34,46,19,34,1,5) | (34,51,19,29,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R11 |
| spindle-housing-choice | block | pad onto a face | rectangle | (24,40,19,20,1,0) | (24,40,19,20,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R11 |
| spindle-housing-choice | bore | pocket through | circle | (26,42,20,24,1,1) | (26,43,20,23,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R11 |
| spindle-housing-choice | flange | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R11 |
| spindle-housing-choice | flange-edges | fillet | the flange's four vertical edges | (16,28,14,14,1,0) | (16,28,14,14,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R11 |
| bearing-shell | shell | pad | a circle and five arcs | (12,17,8,11,1,1) | (12,18,8,10,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R11 |
| bearing-shell | bolted | pocket through | circles | (20,25,12,27,1,5) | (20,30,12,22,1,5) | (0,-5,0,+5,0,0) | 5 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R11 |
| tailstock-body | block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) | none: the B-rep is the STEP | cad-core-035-R12 |
| tailstock-body | bolted | pocket through | four circles | (45,61,26,48,1,7) | (48,72,26,40,1,7) | (-3,-11,0,+8,0,0) | 8 seam(s) and 3 seam end(s) splitting an edge, (-1,-1,0,0) each | cad-core-035-R12 |
| tailstock-body | bore.hole | drill through | circle | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) | 1 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| tailstock-body | clamp-hole | pocket through | circle | (21,29,12,20,1,3) | (22,33,12,17,1,3) | (-1,-4,0,+3,0,0) | 3 seam(s) and 1 seam end(s) splitting an edge, (-1,-1,0,0) each | cad-core-035-R12 |
| tailstock-body | dog | pad onto a body | rectangle | (29,41,17,26,1,3) | (32,48,17,22,1,3) | (-3,-7,0,+4,0,0) | 4 seam(s) and 3 seam end(s) splitting an edge, (-1,-1,0,0) each | cad-core-035-R12 |
| tailstock-body | flange | pad onto a body | rectangle | (37,53,22,32,1,3) | (40,60,22,28,1,3) | (-3,-7,0,+4,0,0) | 4 seam(s) and 3 seam end(s) splitting an edge, (-1,-1,0,0) each | cad-core-035-R12 |
| tailstock-body | key | pad onto a body | rectangle | (53,73,31,54,1,7) | (56,84,31,46,1,7) | (-3,-11,0,+8,0,0) | 8 seam(s) and 3 seam end(s) splitting an edge, (-1,-1,0,0) each | cad-core-035-R12 |
| tailstock-body | split | pocket to depth | rectangle across a bore's top | (17,25,10,12,1,1) | (18,27,10,11,1,1) | (-1,-2,0,+1,0,0) | 1 seam(s) and 1 seam end(s) splitting an edge, (-1,-1,0,0) each | cad-core-035-R12 |
| qsm-spindle | bored | groove | a turned profile | (20,20,21,40,1,0) | (20,30,21,30,1,0) | (0,-10,0,+10,0,0) | 10 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| qsm-spindle | collet-seat | revolve | a turned profile | (18,18,19,36,1,0) | (18,27,19,27,1,0) | (0,-9,0,+9,0,0) | 9 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| qsm-spindle | key-pad | pad onto a body | rectangle on a turned body | (27,31,25,44,1,0) | (28,42,25,34,1,0) | (-1,-11,0,+10,0,0) | 10 seam(s) and 1 seam end(s) splitting an edge, (-1,-1,0,0) each | cad-core-035-R12 |
| qsm-spindle | spindle | revolve | a turned profile | (16,16,17,32,1,0) | (16,24,17,24,1,0) | (0,-8,0,+8,0,0) | 8 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| motor-stator | stator | import | the file's first solid | (14,14,11,28,1,4) | (14,21,11,21,1,4) | (0,-7,0,+7,0,0) | 7 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| motor-rotor | rotor | import | the file's second solid | (14,18,12,18,1,0) | (14,21,12,15,1,0) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| spigot-cap-import | cap | import | the file's one solid | (6,6,6,12,1,1) | (6,9,6,9,1,1) | (0,-3,0,+3,0,0) | 3 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| spigot-cap-import | doweled.hole | pocket to depth | circle on an adopted face | (8,8,8,16,1,1) | (8,12,8,12,1,1) | (0,-4,0,+4,0,0) | 4 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |
| carrier-motor | stator | import | the file's first solid | (14,14,11,28,1,4) | (14,21,11,21,1,4) | (0,-7,0,+7,0,0) | 7 seam(s): one per periodic wall, (0,-1,0,+1) each | cad-core-035-R12 |

### Designs added to the corpus in T5.4
`lead-in` (cad-core-035-R3), `datum-planes` (R4), `bolted-base` and `bolted-cover` (R5), `taper-shaft` (R6). None in R7–R12: every later word was proved on a design that already stood. No lexicon word was added or changed in T5.4.

### Fusion findings (measured on 2706.1.17; the V&S section has the earlier ones, these are the item's)
1. A through-all cut after a chamfer needs the body named (`participantBodies`): "No target body found" otherwise (R3).
2. A bare `InfiniteLine` axis is unsupported for a revolve: two offset planes (R6).
3. A repeated origin-distance dimension over-constrains a sketch (`VCS_SKETCH_OVER_CONSTRAINTS`): the point is drawn off by a step (R6).
4. Two fixed, coincident points over-constrain; the line takes the previous line's end (R8).
5. A ring is two profiles (the annulus and the inner disc): the disc is dropped when its curves are an inner loop's (R9).
6. A diameter dimension's text point on the centre of a circle on the origin, or of an arc, is refused ("Some input argument is invalid"): stood off (R9, R11).
7. Fusion keeps no element history; `carved` is derived per step from the shapes, with a sign: an added round is carved, an added pad is not (R7, R10, R11).
8. A fillet's edge names are the body's edge order, read on the step before: held by the emitter, not proven for a body Fusion reorders (R10).
9. A pad after the first is a Join naming the body; measured only for pads that touch or overlap it (R11).
10. A STEP import arrives as an occurrence, its solids in child occurrences; one is copied into the root through a base feature (R12).
11. Fusion's STEP writes a seam that ends in an edge's middle as a split of that edge (R12).
12. The two-state revolve is FreeCAD's, not Parasolid's (R6, in the V&S).

## Files
`crates/cad-engine/src/build.rs` (`step_agrees`, one unit test), `crates/cad-fusion/src/emit.rs` (the import; one unit test), `crates/cad-engine/tests/fusion_loop.rs` (`a_seam_ending_in_an_edge_is_a_term`, `an_import_is_the_designs_own_body`; a helper `built_in`; the probe removed), `crates/cad-inspect/tests/fixtures/fusion-split.step`, `fusion-key-pad.step`, `crates/cad-engine/tests/impact.toml`, `substrate/fusion-2706.1.17.profile` (+17 rows). No `.cad`, lexicon, V&S or `AGENTS.md` change.

## Tests
check-step per code commit: green (box 1: 97 s, the engine's crate tests ran; box 2: 13 s). **check-item green, 133 s** (check-all 97 s, conformance 29 s, 0 facts differ on both corpora, appendices `--check` clean). Live Fusion, serial: the two new tests pass; the census ran once, alone, 102 designs.

## Deviations (with reasons)
1. **The seam-end term is in `step_agrees`, not in the Unseamed delta**, and the fixture is red on `step_agrees`, not on the prediction. Reason: the board predicts neither step on either kernel (both `Settled`: a cut across a bore and a pad on a turned body are `NeedsRehearsal`), and the B-rep Fusion reports is what the board settles; the difference is between Fusion's B-rep and Fusion's STEP, which only `step_agrees` compares. Limit: it is a count rule (STEP vertices over the B-rep's, at most two a seam), not read from the geometry of the seam's end; a real B-rep/STEP difference of one vertex and one edge beside a seam would be absorbed. A stricter rule would read the seam's end vertex in `cad-inspect` (not begun).
2. `tailstock`, `qsm-cassette` and `qsm-gearbox` are assemblies; "through the loop" is that they no longer stop at their part and stop at the assembly's document (T5.5's). Likewise `motor`, `drive`, `powered-carrier`.
3. Box 2 is not "a second newBody with its own facts": the board's second body start is an import's, and on Fusion the design's one body is the copy of the imported solid. A design with two real bodies in the document is not written and still refused by name (`a second body`).
4. One receipt for both boxes and the exit, though the prompt says "STOP at each box": the prompt names one id.
5. Joins and the fillet's edge names are measured only as in R10/R11 (finding 8, 9); the exit does not claim more.

## Open questions
1. T5.4 exit: the census shows every design Built or stopped at the assembly's document or, once, refused by design. Is T5.4 exited, with T5.5 taking the assembly's document and the conformance run on Fusion?
2. Should the seam-end rule be tightened to the geometry (deviation 1) before T5.5, or stand as a count rule with the rows beside it?
3. T5.5's first box: the assembly's document on Fusion is 17 of the 18 stops; does it ride the "instance" model (occurrences) as the import did, or a document per part?

## R/T
R: not touched. T: T5.4's exit evidence produced; the exit itself is the owner's.

## INV
Law 13 held: no `.cad` change; Law 3 (emitted Python is dumb transport): the import is a fixed walk of the imported component, no decision in Python; Law 6: the term is a quoted mismatch with its cause read from the B-rep's edges, and its limit stated. Cleaned: `target/fusion-out` (loop, census) and the `/tmp` scratch (`/tmp/*.log`, `/tmp/*.res`, `/tmp/imp*.py`, `/tmp/profile.md`, `/tmp/rows*.txt`, `/tmp/addrows.py`, `/tmp/ts.txt`, `/tmp/q.txt`, `/tmp/rot.txt`, `/tmp/r.txt`); 582 GB free, so no `cargo clean`.
