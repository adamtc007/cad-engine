## ID

cad-core-027-R2 — **T7.3, the "go"** (EOP-DISPATCH-CAD-T7 v0.1, the T7.3 row; "Rulings on cad-core-027": OQ1 go, OQ2 step 0e first).
- Branch `main`, from `d673b01`. Not pushed, signed or tagged. Fusion is parked.
- **Step 0e and step 1 are done. Steps 2–6 are not started: step 1 ran past its 20-minute box, so this is the STOP the prompt names.** The prompt said to "write -R3 at the box". I have written this prompt's own receipt under its ID (`-R2`, AGENTS rule 2) and read "-R3" as the next prompt, which takes up step 2 (deviation 3).
- The lexicon is 82. `frame-at` and `density` are not proposed yet; both belong to steps 2 and 3.
- check-item: **green on its first run, 144 s.**

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 0e: the two-state revolve fixed at the emitter | `8a4d2c2` | **The noise is the kernel's own.** `Part.LineSegment(V(-30,36.25),V(0,40)).EndPoint.x` is 9.4e-16 before any solve: a slanted line keeps its start, a unit direction and a length. The race was the solver's choice, for the coincident point, between that end and the next line's exact start. **Where a slanted line meets a line, the lowering now pins the slanted end at its own exact coordinate**, the one the next line starts at. It emits no coincidence there, so the solver has nothing to choose. Square corners keep their coincidences. Appendix A's trap keeps the record, with the fix added; the Law 8 row I added at `dd4358b` is retired. | **Unit:** `a_slanted_lines_end_is_pinned_where_the_next_line_starts`, red then green. **Kernel, under fourteen busy cores:** the emitted cassette sketch alone gave 3 of 24 in the other state before the fix and 24 of 24 in one state after. qsm-cassette built 12 of 12 in one state (226391…, the exact one), against 1 in 6 before. |
| 1: the Huron holder made | `c4c6c89` | **Base (`huron-base.cad`):** the common footprint, with the dowel bores the table's pins enter and the clamp holes. On it stands the cheek: 160 across, 160 up, overhanging the footprint by 40 each side. Its front is the swivel face, holding the Ø40 pivot, the tilt clamp's four M10 tappings on Ø120 (OQ1 of cad-core-026), and four cardinal datum bores on Ø100 at 90° steps (§5.8 "physical precision datums at the principal working positions"). **Output (`huron-output.cad`):** a Ø160 disc, `huron-output-thickness` (60) thick, carrying the spigot, the clamp clearances and datum bores through it, and the carrier's six tappings. **Second swivel member (`huron-swivel.cad`, new):** a 160 block. Its back takes the base's face; its side is a second swivel face square to the first, drilled with the base's pattern. **The structure file now takes the made parts.** The output is seated on its cardinal datums (`tilt-cardinal`, consistent) and locked by its clamp (`tilt-locked`, S3c): **"about y, locked at 0 deg"**, made and not pending (before: an envelope, "about the axis, locked at 90 deg", pending). **Variants:** `huron` (single-tilt), `two-plane` (base, swivel, output: both swivels seated and locked) and `direct-mount`. Each has mobility 10 and its own GA sheet lines. | `the_huron_holder_is_made_and_its_tilt_locked_at_a_cardinal_datum`: red with the variant list `["huron", "direct-mount"]` and the envelopes, then green. The structure test was updated where step 1 moves it: the variant list, the tilt's freedom, the hits (9). |
| Record | `3f2b036` | Details under the exit facts below. | — |

## Files

- `crates/cad-lower/src/lower.rs`; `crates/cad-lower/tests/lower.rs` (step 0e).
- `examples/toolroom-lathe/`:
  - `huron-base.cad`, `huron-output.cad` (rewritten);
  - `huron-swivel.cad` (new);
  - `lacking.cad` (new again: `cardinal-pcd`, `cardinal-count`, `swivel-block`);
  - `toolroom-lathe.cad`.
- `crates/cad-engine/tests/{toolroom.rs, impact.toml}`. Step 0b's test now checks that the merged lets are in brief.cad and not in a `lacking.cad`, since a new `lacking.cad` holds this item's figures.
- `docs/eop/EOP-VS-…md`: Appendix A's trap gains its fix, and its Law 8 row is retired, as the ruling directs.
- `conformance/1.1.4.facts`, `conformance/1.1.4.toolroom.facts`.

## Tests

- New:
  - `a_slanted_lines_end_is_pinned_where_the_next_line_starts` (cad-lower);
  - `the_huron_holder_is_made_and_its_tilt_locked_at_a_cardinal_datum` (toolroom).
- check-step was green before each commit: 0e in 390 s (the lowering reaches every kernel test), step 1 in 31 s.
- check-item: green, 144 s, first run. Conformance found 0 facts differing in T6 (48 examples) and in toolroom (24).

## Word proposals as landed

None this round. `frame-at` (step 2) and `density` (step 3) are not reached.

## Exit facts of standing ruling 5

- **Packs:** unchanged since cad-core-027 (`git diff c123b0c -- 'crates/cad-vocab/src/pack/*.dsl'` is empty).
- **T6 `.cad` files:** none edited.
- **T6 facts:** 14 moved, in 13 examples:
  - carriage, carriage-cross-slide, carriage-saddle, drive, drive-pulley, fixture-plate, headstock, lathe, motor-pulley, spindle, spindle-in-shell, tailstock, tailstock-quill;
  - every one is a `fcstd.…Document.xml` digest, the stored constraint list of a sketch with a slanted line;
  - no volume, box, shape or count fact moved;
  - step 0e's ruling is the row that names them.
- **Toolroom facts:**
  - step 0e: the same Document.xml digests, and qsm-cassette's shape entries moving to the one exact state;
  - step 1: `huron-base` and `huron-output` (made), `huron-swivel` and `lacking` (new), `toolroom-lathe` (the made holder and the `two-plane` variant's facts), and `toolroom-lathe-made` (its holder documents and interference).

## Rows, checks and Law 8

- **Retired:** step 0e's own row ("a turned profile's taper meeting the next line … two byte states", added at `dd4358b`). The fix's test is `a_slanted_lines_end_is_pinned_where_the_next_line_starts`, with the kernel reproduction above.
- **No new row or check in step 1.** It uses the locked-freedom row (S3c), now with a second lock on the pair (the cardinal datums), and the dowel-pair row.

## Interferences at the ruled figures (design facts)

Volumes in mm³, from the recorded facts.

| Pair | Where | Volume | What it is | Let that would move it |
|---|---|---|---|---|
| flush-1 / huron-base-1 | structure | was 1 570.8, **gone** | The pins are now in the made base's dowel bores. | — |
| huron-base-1 / huron-output-1 | made file | was 5 579.6, **gone** | The made output sits on its base's face. | — |
| radford-1 / huron-base-1 | structure, both Huron variants; made file | 24 000 | The cheek overhangs its 80 footprint by 40 each side to carry the 160 swivel face; at the 100 pitch it stands over the Radford's footprint. | `footprint-pitch` (A5), `swivel-face-dia` / `swivel-block` |
| radford-1 / huron-output-1 | structure huron; made file | 1 924.3; 1 796.2 (was 3 120.5) | The Ø160 disc over the Radford. | the same |
| radford-1 / huron-swivel-1 | two-plane | 24 000 | The block over the Radford. | the same |
| huron-base-1 / carrier-1; huron-output-1 / carrier-1 | structure huron | 196 552.1; 304 644.1 | The carrier's envelope where `carrier-x`/`carrier-z` stand it, not on the output's face. It is a tbd: its mates place nothing. | `carrier-x`, `carrier-z` (A9, A10); step 5 makes the carrier |
| huron-swivel-1 / carrier-1, qsm-1, large-wheel-1 | two-plane | 1 071 572.7; 560 000; 294 000 | The block where the carrier and cassette envelopes stand. | the same |
| huron-output-1 / carrier-1 | two-plane | 95 775.6 | The same. | the same |

Carried unchanged: Z2 against the slide's end (100 000, 60 000); the pulley on its journal; the alternative cassettes in one place; carrier-1 / qsm-1 in the made file (10 756.3, step 5's to trace).

## Brief figures this item lacked (lacking.cad, `;; tbd`)

- `cardinal-pcd` Ø100 and `cardinal-count` 4: the cardinal datums' circle (OQ1).
- `swivel-block` 160: the two-plane member, and the base cheek's width and height (OQ2).

## Deviations (with reasons)

1. **Step 1 ran past its box** (about 30 minutes: three new part files, the variant, and the structure test's moves), so I stopped before step 2 as the prompt says.
2. **The made file's Huron is not seated or locked.** Its tilt keeps its freedom (the `;; GAP` line stands); only the structure file was given `tilt-cardinal` and `tilt-locked`. Step 1's test covers the structure. The made file is a one-line follow-up for step 2's entry.
3. **The receipt's name.** See the ID section.
4. **The base cheek is 160 wide on an 80 × 90 footprint.** The 160 swivel face and the Ø120 clamp circle don't fit inside the footprint. I drew the overhang rather than shrink a ruled figure; the Radford hits are the result.
5. **Three brief.cad figures are no longer read since step 1:** `huron-output-x`, `huron-output-stack-z` and `huron-base-height`. (`huron-output-z`, `tilt-radial` and `tilt-axial` were already unread.) The made holder is placed by its mates, not by hand (C0072 refused a hand placement), so its heights are now facts, not lets. A6's stack (`huron-output-stack-z`) will be compared against them at step 2 (the TCP).

## Findings (a finding does not change the plan)

1. **A sketch's last bit is the kernel's.** Any slanted segment's stored end is off by an ulp. The fix covers a slanted line meeting a line. A slanted line meeting an arc keeps its coincidence; none occurs in the corpus.
2. **The two-plane block collides with every carrier and cassette envelope.** Those envelopes stand at `carrier-x`/`cassette-x` and do not follow the block. Step 5's made carrier, mated on the output, will move with it.

## Open questions

1. **OQ1: the cardinal datums**, four Ø10 bores on Ø100 at 0/90/180/270: as guessed, or a different form (index plunger, wedge)?
2. **OQ2: the two-plane member's size** (`swivel-block` 160) and the base cheek's overhang. Should the footprint grow (A14), or the pitch (A5)?
3. **Go for -R3** from step 2 (`frame-at`), and should the made file get the Huron locks at its entry (deviation 2)?

## T7.4 entry list

Unchanged from cad-core-027:
- the cassettes on the common holder, with their TCPs to `frame-at`;
- the gear row (nine ratios as meshing pairs, the selectors prismatic, the ER25 spindle);
- the belt sets as variants;
- the rear carriage Z2 and its two cassettes;
- carried: the refuse-or-warn row for a section ending on a face; `polar :from` and the C0047 message (P4, still T7.3 step 5's).

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 115 |
| conformance | 23 |
| demos | 4 |
| substrate-map | 2 |
| euler-catalogue | 0 |
| lexicon-appendix | 0 |
| owner-text | 0 |
| register-test | 0 |
| **total** | **144** |

check-step: step 0e 390 s, step 1 31 s.

## Cleanup

Removed my scratch in `/tmp/t73r2` (about 10 MB): the sketch harness, its probe and the fresh run stores. The 14 load loops ended with each reproduction. `target/` is kept: 568 GB free. No fuzz runs, no databases, no worktrees.
