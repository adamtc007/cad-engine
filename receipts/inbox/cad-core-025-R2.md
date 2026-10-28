## ID

cad-core-025-R2 — **T7.1, bed, headstock, spindle**, the redo after the STOP on cad-core-025 (EOP-DISPATCH-CAD-T7 v0.1, row T7.1; rulings on cad-core-025 of 2026-10-28, `be2fa13`: OQ1 the D1 angle 14.25° included, OQ2 A7 the receiver a taper, OQ3 go).
- Branch `main`, from `be2fa13`; the last commit is `867ce36`. Not pushed, signed or tagged. Fusion parked.
- The lexicon is 81 and stays 81: every change here is a kind's use, a slot, a row or a check.
- **Steps 1 (the receiver), 5, 2, 3, 4, 6, 7 and 9 landed. Step 8 landed only its gate piece** (the demos stage's `--corpus t6`); the parts at the brief's depth were not started. Two of its pieces need a ruling first (OQ1).
- Conformance: toolroom re-recorded; check-item green at `867ce36`, 59 s.

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 5 (P3) | `d3367bd` | A face sketch's axes in the outline: `origin`, `u`, `v`, `normal` in the part's frame, on any sketch whose axes are not the part's x and y (a face's or a datum plane's). | The radford holder's seat sketch: no frame shown → `u=0,1,0 v=1,0,0 normal=0,0,-1` (the audit's "on a downward face x is the part's y", read before the assembly finds it). |
| 1, the receiver (S4, A7) | `a9b0274`, `a089bca` | The carrier body's socket is a cone cut about its z on a datum plane through the receiver's axis (`plate left-of -100 mm plane-at`; P3 shows that sketch at origin 0,0,15, v the part's −z), so `groove :about y` turns about the receiver's axis. Ø80 at the receiver face to Ø72.5, exposed `:kind taper`. The QSM cassette is re-framed as a turned profile along x, its register a `taper` Ø72.5 → Ø80 at the cassette face. The powered carrier promotes a taper; the structure's receiver and three cassette registers are tapers. | The receiver was a bore → both tapers Resolved at Ø80. Taper and face fix the cassette: the made assembly's spurious `qsm-1 about y` is gone (mobility 10 → 9); the structure goes from 80/16 to 82/14. |
| 2 (S3, S3b, P7) | `292e01b` | **The dowel-pair row:** a face and two journals on one pair, their axes parallel, square to the face and apart (`Lie::Apart`), are fixed (6). The round pin locates and the relieved pin takes the turn: placed by the turn about the round pin onto the relieved pin's bore. A pin pitch the bores do not have is refused when placed. A clamp layout after them is a further fastening, verified in the order written. P7: the made assembly's pins are pressed home, their end face on the bore's floor (`floor-of`). | The structure's oriented and clamped lines were C0069 ×4 (11 and 12) → live, 84/12, `radford-1` and `huron-base-1` fixed. The unit test places a holder drawn a quarter turn off; a 41 mm pitch over 40 mm bores is refused. Each pin was 1570.8 mm³ into the bed → none. |
| 3 (P1) | `9d6a1d2` | **The coplanar-merge row:** a plate's face fused flush with a face made before it resolves from the plate, as the face that grew where the plate was added, and the resolution says `merged`. | `end-plate left-of` on the bed was Lost C0041 (NoMatch) → Resolved, merged. The bed's drive end is the end plate's again. |
| 4 (P2) | `e68168f` | **Check row C0090:** a pocket whose sketch plane bounds the solid on the side it cuts toward cuts nothing, and the check refuses it, saying where the material is. It is judged where the body's pads are given by numbers. | The radford holder's bores written from an `xy` sketch at the seat (the audit's first line) passed the check → refused. None of the 67 corpus files is refused. |
| 6 (P5) | `b634a74` | `:thread` on a bolt circle or bolt pattern: the holes are tapped to the designation and drawn at the tap drill or the major, never wider. Wider holes are refused C0010, with the major given. | The flush table's clamp patterns with `:thread M10x1.5` were C0010 → Resolved, M10×1.5. The structure's rotary-table clamps are tapped too. |
| 7 (P8) | `3a6defd` | A second journal in a bore on its pair, on the axis of one before it (one end the same interface, or both ends' cylinders on one line), is verified, not counted. The same mate written twice is still counted and refused. | The made assembly's rear spindle bearing was C0069 (4 + 3 + 4) → live and Consistent; the spindle still turns about x. |
| 8, gate piece | `ea93547` | The demos stage compares the T6 corpus only (`--corpus t6`; cad-core-024 OQ5). A toolroom example of the same name (bed, headstock, spindle) is its own corpus's. | Not tested by a test: check-item's demos stage is green with it. |
| 9 | `9e9ffc2` | The spindle's sheet: TL-SP-001, A3, front, top and right at 1:3, with `;; GAP: datum-mark` and `;; GAP: finish :ground` on the bearing journals. The bed's and headstock's T7.0a sheets are rendered as they stand (their datum-mark and finish GAP lines). All three are rendered by `cad-mcp render` to `examples/toolroom-lathe/sheets/` as SVG and PDF. | The spindle had no sheet → a sheet with its view group. |

Plus:
- `33c4864`, `0f2091f`, `867ce36`: the toolroom corpus re-recorded (only `--corpus toolroom`; T6 not touched). It now holds 2930 facts (2977 at the start).
- `892bd10`: Appendix F regenerated (deviation 7).

## Files

- **Code:**
  - `crates/cad-board/src/outline.rs`: P3.
  - `crates/cad-board/src/solve.rs`:
    - the dowel-pair lie, joint row and placement;
    - P8's `coaxial_again` and `counted`.
  - `crates/cad-board/src/select.rs`:
    - P1 `merged` and `ElementSet::merged`;
    - a groove's face within its element's span.
  - `crates/cad-board/src/board.rs`: "merged" in the resolution.
  - `crates/cad-vocab/src/problem.rs`: C0090 `CutsNothing`.
  - `crates/cad-vocab/src/pack/feature.rs`, `pack/boolean.rs`: `cuts_nothing`.
  - `crates/cad-vocab/src/pack/interface.rs`: `:thread` on bolt layouts.
- **Tests:**
  - `crates/cad-engine/tests/toolroom.rs`: 7 new tests, and the structure and spindle tests extended.
  - `crates/cad-board/src/solve.rs`: unit test `a_dowel_pair_on_its_face_fixes_the_holder_the_relieved_pin_taking_the_turn`.
  - `crates/cad-engine/tests/solid_ops.rs`: one fixture line (deviation 6).
  - `crates/cad-engine/tests/impact.toml`: regenerated.
- **Toolroom corpus:**
  - `carrier-body.cad`, `qsm-cassette.cad` (re-framed), `powered-carrier.cad`, `toolroom-lathe.cad`, `toolroom-lathe-made.cad`, `flush-table.cad`, `bed.cad`, `spindle.cad`;
  - `sheets/{bed,headstock,spindle}.{svg,pdf}` (new).
- **Gate, baselines and generated material:**
  - `demos/run.sh`;
  - `conformance/1.1.4.toolroom.facts`;
  - `public-api/cad-vocab.txt` (+4 lines, the `CutsNothing` variant; no function, budget unchanged);
  - `docs/eop/EOP-VS-CAD-DSL-001_…md` Appendix F, one generated line.
- **Not touched:** `AGENTS.md`, the dispatch, any `.dsl` pack, `brief.cad`, any T6 `.cad`.

## Tests

- **check-step on each step commit, green:**
  - step 5: 388 s;
  - step 1, the receiver: 7 s;
  - step 2: 121 s;
  - step 3: 108 s;
  - step 4: 65 s;
  - step 6: 99 s;
  - step 7: 105 s;
  - step 8's gate piece: 6 s;
  - step 1's fix: 98 s;
  - step 9: 12 s.
- **check-step runs that failed on the way:**
  - step 4 twice: the ratchet's baseline for the new variant, then T6 `solid_ops`, deviation 6;
  - step 7 once: T6 `mates`, the same journal mated twice, kept refused.
- **check-item: green at `867ce36`, 59 s.** It ran four times (deviation 5):
  - run 1, red, 72 s: the carrier body's groove was not byte-stable (fixed in `a089bca`);
  - run 2, red, 81 s: Appendix F stale from the owner's `d2e56d9` gloss;
  - run 3, green at `892bd10`, 55 s;
  - run 4, green on the final tree after step 9, 59 s.

| check-item stage (`867ce36`) | s |
|---|---|
| impact map | 0 |
| check-all | 47 |
| conformance (t6: 48 examples, 0 differ; toolroom: 19 examples, 0 differ) | 8 |
| demos | 2 |
| substrate-map | 1 |
| euler-catalogue | 0 |
| lexicon-appendix | 0 |
| owner-text | 0 |
| register-test | 1 |
| **total** | **59** |

- **Byte stability:**
  - the carrier body, 4 builds: stable, once its section runs past the plate;
  - with the section's ends on the plate's faces: unstable (the cone's parameterisation flipped run to run).

## Exit facts of standing ruling 5, as they stand

1. **Packs:** this item changed no `.dsl` (`git diff --stat be2fa13..HEAD -- 'crates/cad-vocab/src/pack/*.dsl'` is empty). Since `15bb723` the packs carry only the owner's commits `7c3cafc`, `3ed9752`, `d2e56d9` and `be2fa13`.
2. **No T6 `.cad` edited:** `git diff --stat 15bb723..HEAD -- ':(glob)examples/*.cad'` is empty.
3. **T6 facts:** `conformance/1.1.4.facts` is unchanged since `15bb723` (5419 lines). check-item's conformance: t6, 48 examples, **0 facts differ**.

## Kinds, slots, rows and checks added (Law 8 rows proposed retired)

| Added | Law 8 row proposed retired (V&S) | Covering test |
|---|---|---|
| The receiver as `:kind taper` (S4's remainder; A7) | "A cone face as the round of an `axis` interface … (the receiver taper, §5.9)" | `toolroom.rs::the_receiver_and_the_cassettes_register_are_tapers` |
| A groove's face within its element's span (`select`) | "A groove whose journal runs past the solid's ends" (that clause of the carried row) | the same test (red: Ambiguous `{Face7} or {}`) |
| P3: a sketch's axes in the outline | none whole: "a face sketch's frame on a merged face and its sign" stays (finding 1) | `toolroom.rs::a_face_sketchs_axes_are_served_in_the_outline` |
| The dowel-pair row (face + two parallel journals apart: fixed; the clamp after it verified) | "A relieved dowel's one freedom; a clamp layout on a pair the face and dowels fix (S3, P7)", and "A dowel pair as one location" | `solve.rs::a_dowel_pair_on_its_face_fixes_the_holder_the_relieved_pin_taking_the_turn`; `toolroom.rs::the_toolroom_structure_builds_partial_with_its_freedoms_over_envelopes` |
| P7: a pressed pin's depth by its end face on the bore's floor (the existing pressed-with-face row, the floors exposed) | the depth clause of S3/P7's row | `toolroom.rs::the_made_assemblys_pins_are_pressed_home_on_their_bores_floors` |
| P1: the coplanar-merge row | "coplanar fused faces merging" (that clause of the carried row) | `toolroom.rs::a_plates_face_fused_flush_with_others_resolves_and_reports_the_merge` |
| P2: check C0090 "cuts nothing" | "A pocket whose sketch plane bounds the solid … (P2)" | `toolroom.rs::a_pocket_that_cuts_away_from_the_solid_is_refused_at_check` |
| P5: `:thread` on bolt layouts | "`:thread` on a bolt-circle or bolt-pattern (P5)" | `toolroom.rs::the_flush_tables_clamp_patterns_are_tapped_m10` |
| P8: a second coaxial journal verified | "A second coaxial journal on one pair (P8)" | `toolroom.rs::the_made_assemblys_pins_are_pressed_home_on_their_bores_floors` (its rear-bearing assertions) |

## Brief figures this item needed and lacked (new `;; tbd` lets)

None new. `receiver-taper-angle` is the owner's (`be2fa13`). The section's figures (Ø72.5, 40.125, 36.125) are derived from `receiver-register-dia` and the 1:4 taper in a comment, since a `let` takes no arithmetic (cad-core-024 finding 1).

## Deviations (with reasons)

1. **Order:** step 5 first, then the receiver (as ruled: "do step 5 before the receiver"), then 2, 3, 4, 6, 7. Step 9 was done before step 8's parts, which it does not need. The bed's and headstock's sheets will be re-rendered when step 8 changes them.
2. **Which part was re-framed:**
   - **Not `carrier-body.cad`.** It keeps its frame. A datum plane offset −100 mm from its left face passes through the receiver's axis, and P3 shows that sketch's axes.
   - **`qsm-cassette.cad` instead.** It is now a turned profile along x, because a pad of a circle cannot be a taper and nothing cuts a cone about z on a round part. Placement is identical: the carrier/cassette interference is 10 756.3 mm³ before and after, which is the motor boss against the flange.
3. **The receiver needed a `select` change, found by check-item, not by the step's own test.** With the section ending on the plate's faces the cone was resolved but the build was not byte-stable. Running the section past both faces needed a groove's trimmed face to be accepted within its element's span. That fix is committed apart (`a089bca`), and the toolroom corpus was recorded twice.
4. **Step 8 stopped after its gate piece.** It was not stopped by time: the steps took 3–7 minutes each by their commit times. Its two main pieces need a ruling first (OQ1): the bed as bolted plates, and the bearing shells. "A finding does not change the plan; a ruling does." The headstock (`;; GAP:` for `machined` already in place) and the spindle (Ø60/Ø35, D1-3 taper, drive journal) were already at the depth step 8 names.
5. **check-item ran four times, not once** (rule 3(e)). Runs 1 and 2 each found a real fault (deviation 3, deviation 7). Run 3 was green. Run 4 is the receipt's run, on the final tree after step 9.
6. **A T6 test fixture changed:** one line of `crates/cad-engine/tests/solid_ops.rs`.
   - The check-only fixture's `through` pocket from the housing's underside cut nothing. The kernel says the same for that shape: carrier-body's C0041.
   - P2 now refuses it, so the hole moved to the top face.
   - The test's point ("not the last made of its body") is unchanged.
   - No T6 `.cad` and no T6 fact moved.
7. **Appendix F regenerated** in the V&S, the owner's file, by `scripts/lexicon-appendix.py`. It is one generated line: `expose`'s gloss from the owner's `d2e56d9`, which left check-item's lexicon-appendix stage red at the item's start. This follows `5b478dc`.
8. **The made assembly keeps its pins as parts:**
   - The pins are pressed and are now home.
   - The dowel-pair row is per pair, so there the holder is still placed by face and clamps, and its dowels are verified Consistent: §5.2 is still inverted on that path.
   - The structure uses the row as ruled.
   - See OQ1(b).
9. **P3 is shown in `outline` only, not in `vocabulary`.** A sketch's axes are a kernel fact of a design, not of a word, and `vocabulary`'s `:path` form runs no kernel.
10. **The headstock's nose cheek was left set 5 mm in** (finding 1), though P1 now resolves its fused face.

## Findings (a finding does not change the plan)

1. **`centre-of` on a merged face is the merged face's centroid.** Flush with the base, the headstock cheek's face fuses with the base plate's end, and the bearing's centre drops from z 160 to z 150. That is the carried row "a face sketch's frame on a merged face", now with a case.
2. **A groove whose section ends on a solid's faces is not byte-stable** (OCCT, coplanar ends). Run past them, it is stable. The `select` change makes that the way to write it.
3. **`walls-of` takes no groove** ("a pocket or a hole"). `face-of` on the groove's element is the way.
4. **The impact map reads example paths literally.** A test that builds a path with `format!` is reached by no change to the files it reads. Mine now name them literally.
5. **The D1-6 socket (T7.2) is sayable the receiver's way:** a datum plane through the axis, then `groove :about` the axis.

## Open questions (each with a recommendation)

1. **Step 8, before it resumes:**
   - **(a) A wall's bolt row.** A plate wall's bolts are one row, and `bolt-pattern` is a 4-hole rectangle (`:across` × `:by`). **Recommend:** `bolt-pattern` with no `:by` reads as one row of `:count` holes `:across` apart. That is a slot reading, no word, and the "bolt layout of one / slot" carried row says the clamp matrix will rule it anyway.
   - **(b) How a doweled plate joint holds its pins.** **Recommend:** the plate a pin is pressed into offers it as a journal, so face, pin, pin and bolts on one pair are the row. A separate pin part only where it is a bought item verified on its own.
   - **(c) Bearing shells, or the line-bored bore as the bearing (§3.1 "plain bearings").** **Recommend:** the bore is the bearing at T7.1 depth. Shells make the rear bearing a loop rather than P8.
2. **Accept the `select` change** of deviation 3 (a groove's face within its element's span) as part of S4's receiver. Conformance shows no T6 fact moved.
3. **Accept the Appendix F regeneration** (deviation 7) and the T6 fixture line (deviation 6).
4. **"go":** step 8 after OQ1. Then re-render the bed's and headstock's sheets, re-record, and run check-item.

## T7.2 entry list (seen coming)

- The D1-6 socket in the cross-slide and the inverted module nose: sayable now, the receiver's way (finding 5).
- The holders on the table: the dowel-pair row has landed for the structure; the made assembly waits on OQ1(b).
- The flush table's clamp matrix: P6, the matrix's pitch. `:thread` has landed.
- The rotary table's cardinal datums: still no line (cad-core-023 §3.2).
- The locked-freedom row (S3c) and `place :travel` (M4) with `variant`, as the dispatch has them.
- A4, A5 and A6 are the owner's before T7.2.

## Timing

| | Commit time | Gate |
|---|---|---|
| step 5 | 11:05 | check-step 388 s (the cad-engine stage cold after a `cad-board` change: 321 s) |
| step 1, the receiver | 11:10 | check-step 7 s |
| step 2 | 11:16 | check-step 121 s |
| step 3 | 11:20 | check-step 108 s |
| step 4 | 11:25 | check-step 65 s (2 runs failed first) |
| step 6 | 11:28 | check-step 99 s |
| step 7 | 11:33 | check-step 105 s (1 run failed first) |
| step 8, gate piece | 11:35 | check-step 6 s |
| step 1, fix | 11:40 | check-step 98 s |
| step 9 | 11:45 | check-step 12 s |
| check-item | 11:47 | **59 s, green** |

## R/T

open questions raised 4 · halt no · A.12 bumps 0 · Appendix B checks added 0 · problem codes added 1 (C0090).

## Cleanup

- No Postgres touched.
- `target/` kept: 576 GB free.
- Removed: `/tmp/cad025r2/` (the MCP driver script, gate logs, a scratch `.cad` moved out of `examples/` before any gate, and render thumbnails; about 3 MB).
- The tests' build outputs under `crates/cad-engine/target/engine-out/` are kept with `target/`.
- No worktree made.
