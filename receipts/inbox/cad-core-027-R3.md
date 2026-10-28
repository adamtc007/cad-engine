## ID

cad-core-027-R3 — **T7.3, the "go" of "Rulings on cad-core-027-R2"** (EOP-DISPATCH-CAD-T7 v0.1, the T7.3 row, step 2: `frame-at`).
- Branch `main`, from `6207a68`. Not pushed, signed or tagged. Fusion is parked.
- **Step 2 is done (its entry and the word). Steps 3–6 are not started: step 2 ran past its 20-minute box, so this is the STOP.** The next prompt is `-R4`, from step 3 (`density`).
- The lexicon is 83: `frame-at` landed with its op. `density` is not proposed yet; it belongs to step 3.
- check-item: **green on its first run, 82 s.**

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 2 entry: the made file's Huron seated and locked | `37e2cb0` | `toolroom-lathe-made.cad` takes the structure file's `tilt-cardinal` and `tilt-locked` mates: **"about y, locked at 0 deg"**, no freedom left on `huron-output-1`. The `;; GAP` line and the two-plane GAP (the variants are in the structure file) are gone. | Red: `(1, ["about y"])` before, in `the_made_assemblys_holders_locate_on_the_tables_pins`; green after. |
| 2: `frame-at` | `7310aee` | **The word** (assembly pack, `Op::FrameAt`, lexicon 82 → 83, Appendix F regenerated, all in one commit): `<axis> <face> frame-at :offset <length> :as <name>`. **The frame** is a point and two directions: the origin is where the axis meets the face's plane, moved `:offset` along the plane's normal out of the material (a negative offset goes into it); the directions are that normal (the tool vector) and the axis. **It is resolved by the checker at the end of the check** (`place_frames`), from the mates' placements and the interfaces' recorded geometry, so it goes through sub-assemblies (the powered carrier is one) and through the locked tilt. A part not built yet waits (Law 12); an axis lying in the face's plane is refused **C0093** (new). **Facts:** `FrameFacts` (cad-board), `Report::frames`, `AssemblyFacts::frames`; the conformance report writes `frame.<name>` and, for each pair of frames, their separation and each one's perpendicular distance to the other's axis line. **The made file's TCP gaps become frames:** the carrier's `tcp` and the cassette's `qsm-tcp`, plus `tilt`, `table` and `spindle-centre`. | `a_frame_is_where_an_axis_meets_a_face_moved_along_its_normal` (the word and `frames()` absent: red; green with them) and `the_tcp_is_one_point_and_its_place_against_the_axes_is_a_number`. |
| Record | `555c283` | T6 moved none (`1.1.4.facts` unchanged). Toolroom moved only `toolroom-lathe-made`: the five frames and their ten pairs, and its `assembly` line (mobility, from the entry mates). | — |

## The word proposal as landed (`frame-at`)

```
(word frame-at
  :inputs [(axis interface) (face interface)]
  :outputs []
  :optional [(offset length)]
  :labels true
  :op frame-at
  :gloss "a named frame on the assembly from an interface that has an axis (a bore, a journal, a taper) and one that has a plane, of the instances where their mates leave them: its origin is where the axis meets the plane, moved :offset along the plane's normal out of the material (a negative one into it), its two directions that normal (the tool vector) and the axis; resolved through the mates and so through a sub-assembly and an articulation, the frame stands wherever they leave its instances"
  :example "qsm-1.spindle-seat qsm-1.cassette-face frame-at :offset -195 mm :as qsm-tcp")
```

- **Freedoms:** none. It makes nothing on the board; it names a place.
- Recorded in `examples/toolroom-lathe/PROPOSED-frame-at.dsl`, marked landed.
- **The frame is not a board node** (deviation 1): the checker holds it and the report carries it, as it holds `sections_through`. `density` will be the same kind.

## The TCP, centre-height and axes facts (numbers)

From `conformance/1.1.4.toolroom.facts`, `toolroom-lathe-made`, at the ruled figures. The gauge length 220 is a guess (OQ1).

| Fact | Value |
|---|---|
| carrier `tcp` origin | (800.0000, −205.0000, 490.0000), tool vector −y |
| cassette `qsm-tcp` origin | (800.0000, −205.0000, 490.0000), tool vector +y |
| **`tcp` ↔ `qsm-tcp`** | **0.0000 apart**: the two frames, each owned by its own part and resolved through the mates, are one point where the cassette sits in the receiver |
| TCP off the tilt axis | **0.0000**: the tool point is on the tilt axis |
| tilt pivot (800, 105, 490) off the table's axis | **52.2015**: the two swivel axes do not meet |
| TCP off the table's axis | **328.8237** |
| **TCP over the spindle's centre height** | **+130.0000** (TCP z 490, spindle axis z 360; A6 expected 70) |
| table frame (750, 120, 350) to the spindle centre line | 22.3607 off it |

- **§5.8 "the common TCP should lie at, or close to, the intersection of the articulation axes":** it lies on the tilt axis and is 328.82 from the table's. With the tilt axis 52.20 off the table's, the fixed displacement the brief asks to define is this number, not zero.
- **M5, centre height:** the tool point is 130 above the spindle's centre, 60 more than the 70 the prompt expected. The made holder's pivot, where the tool vector runs, is 110 over the flush face (30 foot plus 80 half the cheek), and the flush face is 380 over the floor: the TCP's 490 against the spindle's 360. A design fact for the owner; I did not trace where the 70 came from.

## Files

- `crates/cad-board/src/{assembly.rs, lib.rs}`: `FrameFacts`.
- `crates/cad-vocab/src/{check.rs, lexicon.rs, pack.rs, problem.rs}`, `pack/assembly.{dsl,rs}`: the word, its resolution, C0093.
- `crates/cad-engine/src/{assembly.rs, conformance.rs, outcome.rs}`; `crates/cad-engine/tests/{toolroom.rs, impact.toml}`.
- `crates/cad-vocab/tests/mates.rs`, `crates/cad-mcp/tests/stdio.rs` (83 words, 84 with a file's definitions; the assembly pack's list).
- `examples/toolroom-lathe/`: `toolroom-lathe-made.cad`, `lacking.cad` (`tcp-gauge-length`, `qsm-tcp-offset`), `PROPOSED-frame-at.dsl`.
- `docs/eop/EOP-VS-…md`: Appendix F regenerated (83 words), by the script.
- `public-api/{budgets.txt, cad-board.txt, cad-engine.txt, cad-vocab.txt}`: cad-vocab 81 → 82 (`Report::frames`).
- `conformance/1.1.4.toolroom.facts`.

## Tests

- New: `a_frame_is_where_an_axis_meets_a_face_moved_along_its_normal` (cad-vocab), `the_tcp_is_one_point_and_its_place_against_the_axes_is_a_number` (toolroom), and the entry's assertions in the made test.
- check-step: the entry green in 7 s. The word's first runs failed three times before it went green:
  - clippy refused indexing in my conformance helper (rule 7);
  - then it refused the helper's place after the test module;
  - then the cad-mcp stdio test still held a count of 82. I ran that test alone after the fix, then check-step again: green, 87 s.
- check-item: green, 82 s, first run. Conformance found 0 facts differing in T6 (48 examples) and in toolroom (24).

## Exit facts of standing ruling 5

- **Packs:** `git diff c123b0c -- 'crates/cad-vocab/src/pack/*.dsl'` adds the one `(word frame-at …)` entry, with its op in the same commit. No existing signature changed; no new slot on an existing word.
- **T6 `.cad` files:** none edited. **T6 facts:** none moved (`1.1.4.facts` unchanged by the record).

## Rows, checks and Law 8

- **Proposed retired (V&S, owner's file):** the row "A named frame on an assembly (a tool centre point and its vector), resolved through articulation", by `frame-at`, with the covering test `a_frame_is_where_an_axis_meets_a_face_moved_along_its_normal`. The TCP-at-axes check is Law 13's fact, as the row says; the numbers are above.
- **New check: C0093**, an axis lying in the face's plane. It is covered by the same test (the second case).
- **Still open, from the dispatch:** the centre-height *check* (M5) is a fact, not a refusal: it reports 130, and what the owner rules it should be is OQ2.

## Brief figures this item lacked (lacking.cad, `;; tbd`)

- `tcp-gauge-length` 220 mm: the standard gauge length from the cassette face to the tool point along the spindle axis. §5.8 names the idea and gives no figure. A guess: the body 165 deep and 55 of tool.
- `qsm-tcp-offset` −220 mm: derived, the same, against the cassette face's normal (the lexicon has no arithmetic or negation).

## Deviations (with reasons)

1. **The frame is not a board node.** Law 11 reads "the board as the only memory". A node would add a table entry and about ten sites in cad-board for a record the checker resolves once and the report carries, so I held it as `sections_through` and `travels` are. Whether a frame should be a node is OQ3.
2. **Step 2 ran past its box,** as it would have for any design that touches the checker, the board's report and the engine; I stopped before step 3 as the prompt says.
3. **The record shows one changed fact beyond the frames,** `toolroom-lathe-made`'s `assembly` line: its mobility moved with the entry's mates. The entry commit did not record it; the record after step 2 does.
4. **Three guesses in lacking.cad** (the gauge length and its negation) to put the TCP at a figure: A6/§5.8 give none.

## Findings (a finding does not change the plan)

1. **The made file's frames prove the common TCP.** Two frames, each on a different part (the carrier's receiver; the cassette's bore), resolved through a sub-assembly and the mates, land on one point to four places. That is what §5.8 asks a cartridge to own.
2. **The tool vectors are opposite** (carrier −y, cassette +y): each frame's normal is its own face's outward normal. Comparing directions needs the sign convention, so I report only the origins' coincidence as the TCP fact.
3. **The TCP is on the tilt axis because of the cassette's orientation,** not by design: it stands 310 along the tilt axis (y) from the pivot. A radial setting would put it elsewhere; the CoG sweep (step 4) will move the tilt through its principal positions.

## Open questions

1. **OQ1: the gauge length** (220 mm, a guess): rule it, or move it to the brief.
2. **OQ2: the centre-height convention (M5):** the TCP is 130 above the spindle's centre, A6 expected 70. Is that a stack height to correct in the brief (the holder's pivot 110 over the flush face), or is the tool point meant 70 above?
3. **OQ3: should a frame be a board node?** I held it in the checker (deviation 1).
4. **Go for `-R4`** from step 3 (`density`).

## T7.4 entry list

- The cassettes on the common holder, with their TCP frames: each owns its `frame-at` against the same `tcp`, as `qsm-tcp` does now.
- The gear row (nine ratios as meshing pairs, the selectors prismatic, the ER25 spindle).
- The belt sets as variants.
- The rear carriage Z2 and its two cassettes.
- Carried: the refuse-or-warn row for a section ending on a face (the dispatch's "T7.3's to propose"); `polar :from` and the C0047 message (P4, step 5's).

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 65 |
| conformance | 12 |
| demos | 2 |
| substrate-map | 2 |
| euler-catalogue | 1 |
| lexicon-appendix | 0 |
| owner-text | 0 |
| register-test | 0 |
| **total** | **82** |

check-step: the entry 7 s; the word 459 s (a failed run) then 87 s (green).

## Cleanup

Removed my scratch (`/tmp/r3-*` logs, a few KB). `target/` is kept: 567 GB free. No fuzz runs, no databases, no worktrees.
