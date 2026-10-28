## ID

cad-core-026 — **T7.2, saddle and rotary cross-slide** (EOP-DISPATCH-CAD-T7 v0.1, the T7.2 row with its step 0; "Rulings on cad-core-025-R4"; "Ruling 2026-10-28 — A4, A5, A6").
- Branch `main`, from `23f8fb7`. The last commit before this receipt is `19a7661`. Not pushed, signed or tagged. Fusion is parked.
- The lexicon is 81 and stays 81. `variant` is proposed in `examples/toolroom-lathe/PROPOSED-variant.dsl`, as `let` was.
- **Every step is done. check-item is green (62 s).** It took four runs to get there; deviation 1 and findings 2–3 give the reasons.

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 0: the facts leave stdout | `ac5bf7b` | Each headless script opens a facts file beside itself (`<name>.facts`) and writes its `RESULT` lines there, as the GUI renderer writes `render.txt`. The engine reads that file and never takes a fact from stdout. **ac4293b's glue-parse is retired as unneeded**: the file holds facts only, so a fact is a line that starts `RESULT `. Found on the way: with the facts gone from stdout, nothing ended OCC's unfinished meter line before the worker's `@@END@@`. The marker glued onto that line, and the engine waited 300 s for a reply per request (the first gate run stalled on it). The reply now ends wherever the marker ends a line. | **Facts:** a test script flushes the meter before and inside a fact's copy on stdout. Against the old reader it read `600.0,(79 %)100.0,105.0`; it now reads the file. **End marker:** a stand-in worker prints `(76 %` then the marker. Old code timed out; new code answers. |
| 1: the locked-freedom row (S3c) | `43b496a` | The first mates on a pair make a revolute or prismatic joint; any bolt layouts after them (cams, a clamp) lock that freedom at its nominal. The joint places the instance; the locks never do, and each lock is verified where the joint put it. The ledger counts the pair fixed. The mobility report says `about z, locked at 0 deg` (an angle about the axis, or a distance in mm along a slide; for an envelope, the turn between its places). A `place` along a locked freedom is its nominal and is not refused C0072. | C0069 ("12 on one pair") on the board and on the toolroom's `table-locked` and the Huron's new tilt clamp. Green: mobility 12 → 10. |
| 2: `place :travel <from> <to>` (M4) | `16a5679` | A new optional slot on `place`: two values of one unit, mm for a slide and deg for a turn, refused C0091 (new) where the unit or the freedom doesn't fit. The value is recorded on the board. The build sweeps it: `Board::swept` moves the instance and everything mated beyond it to each end, rigidly, builds each end under a document of its own, and reads the interference there (`AssemblyFacts::travel`; conformance `travel.<instance>.<at>`). A slide's line is now read with its first clear component positive (it came out as −x and the first sweep ran the wrong way). | `:travel` was unknown to `place` (shown by checking against the old `assembly.dsl`). Green: Z1 swept 300–900, both ends built. |
| 3: the clamp matrix (P6) | `3f33f03` | A `bolt-pattern` given both `:across` and `:by` is four holes on a rectangle. Any other count is refused at check, naming P6: one 4-hole feature per footprint position, never one interface. The flush table's two footprints at 100 mm (A5), each four tapped M10 (P5), were already in the tree since T7.0a/T7.1; the new test pins them. The `bolt-matrix` GAP lines are retired to the ruling's statement. | The whole matrix written as one eight-hole `bolt-pattern` passed check before, as an eight-hole "rectangle". Now refused. |
| 4: saddle, cross-slide, rotary table, flush table | `7ea2106`, fix `1b253d2` | The four are made in the structure. **The D1-6 module nose is a taper at both ends (S4).** The socket is cut the receiver's way: a datum plane through its axis, the section grooved about it. The rotary table is a turned part, its nose's cone running up to the gauge at its underside. **The table sits on the taper alone, so it stays revolute**: taper plus face is S4's D1 location, which is fixed. **Quartering (A4) is locked by a 4-hole index (S3c)**: the six D1-6 cams line up only at 0° and 180° (OQ3). **The flush table is drawn as its own plate (A12 stands tbd)**: a replaceable, regrindable ground face (§5.4), as T7.0a's flush-table.cad already was. Every mate reads its figures from brief.cad. The fix `1b253d2` runs the socket through the slide (finding 2). | The switch's expectations against the files before it fail: 18 instances, not 19. Green: Z1 `along x`, X `along y`, the table `about z, locked at 0 deg` with its index verified consistent; 19 instances, 98 removed, mobility 10. |
| 5: `variant` | `c2b0ccd` | A line `variant :as <name>` opens a block of that variant's own lines, running to the next blank line; one name may open several blocks. Each variant builds as the design with its own blocks and no other's. The other variants' lines are blanked, so every line keeps its number. Each builds into a directory of its own with its own mobility, interference and bill (`Outcome::variants`; conformance `variant.<name>.*`, with the bill as `variant.<name>.bill`). The returned outcome is the first variant's, with the worst status of all. | The audit's alternatives stood in one place (S5): huron-base-1/common-1 interfered. Green: `toolroom-lathe.cad` as `huron` (18 instances, mobility 10) and `direct-mount` (17, mobility 10). Neither variant holds the other's holder. The cassettes stay tbd in both, still in one place (T7.3). |
| 6: sheets | `d264e06` | `cad-mcp render` wrote TL-SD-001 (saddle), TL-XS-001 (cross-slide), TL-RT-001 (rotary table) and TL-FT-001 (flush table), each front, top and right at 1:5. TL-GA-000 rev A and its bill are rendered once per variant, the title naming the mode. `cad-mcp render` on a design with variants now writes `<out>-<variant>`. I looked at every page: all inside their frames. A bill title that ran into the next field was shortened. | `cad-mcp render` unit test for where each variant's page goes (it didn't compile before). |
| Conformance `--record` | `5164836`, `00ebeb9`, `19a7661` | Toolroom lines out / in, by example: cross-slide 28/46 then 25/25 after the fix (steps 4, 6); rotary-table 68/67 (step 4); saddle 2/3 and flush-table 1/1 (step 6); lacking 0/3 (steps 1, 2, 4, 5); toolroom-lathe 286/1559 then 51/51 (steps 1, 2, 4, 5, 6); toolroom-lathe-made 97/113 then 23/23 (step 4). **T6: none** — `1.1.4.facts` didn't move on either record. `19a7661` restores qsm-cassette's six digests (finding 3). | check-item's conformance: 0 differ, T6 (48 examples) and toolroom (23). |

## Files

- **Kernel transport (step 0):** `crates/cad-freecad/src/{emit,run,worker,picture,substrate}.rs`, `tests/{emit,properties}.rs`, `tests/golden/plate.py` (the golden gains `_facts = open(...)` and `R` writes there; diff reviewed).
- **Solver (steps 1, 2):** `crates/cad-board/src/{solve,board,nested,assembly,table,outline}.rs`.
- **Checker (steps 1–3):** `crates/cad-vocab/src/{check,types,problem}.rs`, `src/pack/{assembly,interface}.rs`, `src/pack/assembly.dsl` (the `:travel` slot), `tests/mates.rs`.
- **Engine (steps 2, 5):** `crates/cad-engine/src/{assembly,build,conformance,lib,outcome,variant}.rs`, `tests/toolroom.rs`, `tests/impact.toml`.
- **Render (step 6):** `crates/cad-mcp/src/render.rs`.
- **Examples:** `examples/toolroom-lathe/{toolroom-lathe,toolroom-lathe-made,cross-slide,rotary-table,saddle,flush-table}.cad`; `lacking.cad` (new); `PROPOSED-variant.dsl` (new); `sheets/{saddle,cross-slide,rotary-table,flush-table,ga-huron,ga-direct-mount,ga-bill-huron,ga-bill-direct-mount}.{svg,pdf}`.
- **Gate files:** `public-api/budgets.txt` (cad-board 343, cad-engine 64, each with its reason), `public-api/{cad-board,cad-engine,cad-vocab}.txt`, `conformance/1.1.4.toolroom.facts`.

## Tests

- **New:**
  - cad-freecad: `run::tests::a_fact_is_read_from_its_file_whatever_the_kernel_flushes_around_it`, `worker::tests::a_reply_ends_at_a_marker_on_the_kernels_unfinished_line`.
  - cad-board: `solve::tests::cams_on_a_revolute_pair_lock_its_turn_at_its_nominal_and_place_nothing`, `solve::tests::a_turn_is_swept_to_its_travels_end_about_its_axis`.
  - cad-vocab: `mates::a_travel_is_the_range_of_the_one_freedom_its_mates_leave`.
  - cad-engine: `variant::tests::each_variant_holds_its_own_blocks_and_every_line_keeps_its_place`, `toolroom::the_clamp_matrix_is_one_four_hole_feature_per_footprint`.
  - cad-mcp: `render::tests::a_design_of_variants_writes_a_page_for_each`.
- **Changed:** `the_toolroom_structure_builds_partial_with_its_freedoms_over_envelopes` (locks, travel, the made stack, the variants). The worker and run tests now write their facts through the facts file. `a_fact_after_the_kernels_unfinished_progress_line_is_read` is retired with the glue-parse.
- **check-step** passed before each step commit:

  | Step | check-step | Note |
  |---|---|---|
  | 0 | 351 s | The first run stalled on the end-marker defect and was stopped. |
  | 1 | 113 s | After a ratchet fail (the budget) and an impact-map fail, both fixed. |
  | 2 | 406 s | After a clippy wildcard fail, fixed. |
  | 3 | 120 s | |
  | 4 | 15 s | |
  | 4 fix | 21 s | |
  | 5 | 89 s | After a ratchet fail (the budget), fixed. |
  | 6 | 38 s | |

- **check-item passed: 62 s** on the fourth run (deviation 1). Conformance: 0 differ, T6 48 examples, toolroom 23.

## The `variant` proposal

`examples/toolroom-lathe/PROPOSED-variant.dsl` is the owner's one edit: append it to `assembly.dsl` after `place`; the lexicon goes 81 → 82 and Appendix F is regenerated.

```
(word variant
  :inputs []
  :outputs []
  :named [(as name)]
  :op variant
  :binds variant
  :gloss "a named alternative of the design: the lines after it, to the next blank line, are this variant's own — its instances, where they are placed, their mates and their balloons — and a name may open several such blocks; each variant builds as the design with its own lines and no other's, with its own mobility, interference and bill, the bill named by the variant"
  :example "variant :as direct-mount")
```

It has no freedoms of its own: it chooses which lines get built.

## Exit facts of standing ruling 5

- **`.dsl` changes:** `git diff 15bb723 -- 'crates/cad-vocab/src/pack/*.dsl'`, against the T6 exit. This item adds one optional slot, `(travel travel)` on `place`, and its comment line. The other lines in that diff are earlier items': `interface.dsl` (S1, S4, OQ1(a), P5, `:angle`) and the `let` entry. No existing signature or meaning changed.
- **T6 `.cad` files:** none edited. Since the T6 exit, every `examples/` change is under `examples/toolroom-lathe/`.
- **T6 facts:** 0 differ (48 examples) in this receipt's check-item; `1.1.4.facts` didn't move on either record.
- **Lexicon:** 81. Appendix F is current; `place`'s new optional slot doesn't appear in it.

## Rows, slots and checks added: Law 8 rows proposed retired

| Added | Law 8 row it answers (proposed retired) | Covering tests |
|---|---|---|
| The locked-freedom row (S3c), a row, no word | "A freedom locked at a nominal (a swivel clamped at an angle)" (the row says T7.3; S3c landed here per the T7.2 dispatch) | `cams_on_a_revolute_pair_lock_its_turn_at_its_nominal_and_place_nothing`; the structure test (table, tilt) |
| `place :travel <from> <to>` (M4), a slot; the sweep in the build; C0091 | "A travel range on a freedom, asked for by the source (M4)" | `a_travel_is_the_range_of_the_one_freedom_its_mates_leave`; `a_turn_is_swept_to_its_travels_end_about_its_axis`; the structure test (Z1's ends) |
| P6, a check: a rectangle pattern is four holes | The §5.6 clause of "A bolt layout of one … carried to T7 (§5.6 clamp matrix will say which)": the matrix is one 4-hole feature per position. The row's other clauses (a layout of one, a slot) stand. | `the_clamp_matrix_is_one_four_hole_feature_per_footprint` |
| `variant` (proposed; behind the machinery) | "Alternatives of one design (single-tilt vs two-plane; a cassette swapped)": retired for the holder modes once the entry is in. The two-plane and cassette variants are T7.3's lines, not a gap. | `each_variant_holds_its_own_blocks_and_every_line_keeps_its_place`; the structure test; `a_design_of_variants_writes_a_page_for_each` |
| Facts in a file (step 0), an engine change, no row | none | `a_fact_is_read_from_its_file_whatever_the_kernel_flushes_around_it`; `a_reply_ends_at_a_marker_on_the_kernels_unfinished_line` |

## Interferences at the ruled figures (R3 finding 4, carried): design facts for the owner

Measured in this receipt's facts (mm³). "Let" is the figure whose change would move each one.

| Pair | Where | Volume | What it is | Let that would move it |
|---|---|---|---|---|
| cross-slide-1 / rear-carriage-1; flush-1 / rear-carriage-1 | structure, both variants; made file | 100 000; 60 000 (made 20 000; 12 000) | Z2 stands at x 900. The 300-long slide on a saddle at x 600 reaches x 910. | `rear-carriage-x` (tbd), or `saddle-x` (tbd) |
| radford-1 / huron-output-1 | made file | 3 120.5 | The Huron disc into the Radford at the 100 mm pitch, as the A6 ruling foresaw. | `footprint-pitch` (A5) or `swivel-face-dia` (tbd) |
| huron-base-1 / huron-output-1 | made file | 5 579.6 | The output disc into its own base. | `huron-output-z` or `swivel-face-dia` (tbd) |
| huron-output-1 / carrier-1 | structure, huron | 87 035.9 | The carrier's envelope inside the output's. | `carrier-x`, `carrier-z` (A9, A10) |
| carrier-1 / qsm-1 | made file | 10 756.3 | The cassette in the receiver; probably the register against the receiver's cone (not traced). | `receiver-taper-angle` (A7) or the register's length (likely; not proven) |
| saddle-1 at 300: headstock-1 / flush-1, spindle-1 / cross-slide-1, table-1, flush-1 | Z1's travel end | (travel facts) | At the headstock end the stack reaches the spindle nose. | `z1-travel-from` (OQ2), `saddle-x` |
| saddle-1 at 900: saddle-1, cross-slide-1, table-1, flush-1, the holders / rear-carriage-1 | Z1's travel end | (travel facts) | Z1 meets Z2. | `z1-travel-to` (OQ2), `rear-carriage-x` |
| flush-1 / radford-1, huron-base-1, common-1 | structure | 1 570.8 each | Two Ø10 pins 10 proud into envelopes that have no dowel bores. **Not a design fact.** | none: made holders take it away (T7.3) |
| spindle-1 / pulley-1 | structure | 30 041.5 | The tbd pulley's envelope over the journal it is pressed on (R4). | none: a made pulley |
| qsm-1 / large-wheel-1 | structure, both variants | 2 464 000 | Alternative cassettes in one place (S5). | none: T7.3's variants |
| bed-1, headstock-1 / main-drive-1; bed-1, main-drive-1 / rear-cassette-1 | made file | — | Two tbd envelopes the made file never places, left at the origin. | the made file needs `main-drive-1 place …` (pre-existing; not this item's lines) |

A6's other expected fact, the tool point above the spindle's centre, can't be measured yet: there is no point frame until `frame-at` (T7.3).

## Brief figures this item lacked

brief.cad is the owner's and I didn't edit it. Each figure it lacks is a `;; tbd` `let` in a library of its own, `examples/toolroom-lathe/lacking.cad`, for the owner to move or rule:

| Let | Value | OQ |
|---|---|---|
| `tilt-clamp-pcd` | Ø120 mm | OQ1 |
| `tilt-clamp-count` | 4 off | OQ1 |
| `tilt-clamp-bolt` | Ø11 mm | OQ1 |
| `z1-travel-from` | 300 mm | OQ2 |
| `z1-travel-to` | 900 mm | OQ2 |
| `quarter-index-pcd` | Ø220 mm | OQ3 |
| `quarter-index-count` | 4 off | OQ3 |
| `quarter-index-dia` | Ø14 mm | OQ3 |
| `flush-face-z` | 380 mm, derived | OQ4 |
| `huron-output-stack-z` | 460 mm, derived | OQ4 |
| `carrier-stack-z` | 520 mm, derived | OQ4 |
| `cassette-stack-z` | 430 mm, derived | OQ4 |
| `common-stack-z` | 440 mm, derived | OQ4 |

The cross-slide now reads brief.cad's own `slide-length` × `slide-width` (300 × 300). Its skeleton drew a 300 × 120 literal, which left no room for an index round a Ø106 socket.

## Deviations (with reasons)

1. **check-item ran four times, not once.**
   - Run 1, 79 s: 10 toolroom facts differed. The blind socket wasn't byte-stable; fixed in `1b253d2` and re-recorded.
   - Run 2, 59 s: 6 differed. A pre-existing qsm-cassette flake (finding 3); its digests were restored in `19a7661`.
   - Run 3, 90 s: the cad-mcp protocol fuzz failed with "mutation 67: a request with an id had no answer", 60 s, under check-item's own load (load average about 10). Run alone right after, it passed in 0.17 s.
   - Run 4, 62 s: green.
   - Following AGENTS rule 3, I treated run 3 as a load fault and re-ran once, not as a fix. If it recurs it is a finding.
2. **step 0's first gate run was stopped by hand** after about 25 minutes. It was waiting out 300 s timeouts on the end-marker defect it had uncovered. I killed my own check-step, its cargo test and its freecadcmd workers, and nothing else.
3. **The table seats on the taper alone; the seat face is not mated.** S4's row reads taper plus flange face as the D1 location, which is fixed, so mating the face would leave no turn to lock. The clamped state is said by the lock (S3c).
4. **The quartering lock is a 4-hole index, not the D1-6 cams.** Six cams at 60° line up with themselves only at 0° and 180°. The cams stay exposed and unmated. See OQ3.
5. **The cross-slide is drawn x −140 to 160**, so its socket sits 10 mm off the slide's middle. On the saddle's rail that puts the socket at brief.cad's `table-centre-x` (750). Moving the saddle's rail outboard split the saddle into two solids.
6. **The holder stack's heights are +30 lets in lacking.cad**, not brief.cad's own lets. A6 puts the face 170 above the ways (z 380); brief.cad's derived `table-top` is 350 (OQ4).
7. **Two GA balloons were moved to other views:**
   - huron-base-1 to the top view (it has no visible edge in the front once the stack is made).
   - common-1 to the front view in direct-mount (the carrier hides it from above).
8. **P6 had little red to give.** The flush table already had two 4-hole features at 100 mm (T7.0a, T7.1). The red is the check that was missing: an eight-hole `:by` pattern used to pass.
9. **The structure's outcome is the first variant's** (`huron`), and its top-level facts repeat that variant's under `variant.huron.*`. It's redundant but keeps every existing reader of the outcome working.

## Findings (a finding does not change the plan)

1. **The worker's end marker could glue onto kernel noise** (step 0). It was masked as long as fact lines on stdout ended the meter's line. It is fixed and tested; the stderr marker was already written on a line of its own for the same reason.
2. **A blind groove's floor isn't byte-stable from run to run** (the cross-slide's socket). This is the receiver's ends' case from cad-core-025-R2 again. The section runs past both faces now. This is a candidate for a row on `groove`: a blind section's faces are byte-unstable under 1.1.4.
3. **qsm-cassette's document takes two byte states from run to run** (`13e362…` / `3df283…`). Its file is untouched since `a9b0274`. Every record up to this item's second one read `13e362…`. It is a pre-existing flake on a turned part with a taper; check-exit's `--repeat 3` would surface it.
4. **The cad-mcp protocol fuzz timed out once under check-item's load** (mutation 67, 60 s; 0.17 s alone).
5. **brief.cad's `table-top` disagrees with A6** by the flush plate's 30 (OQ4).
6. **The made file's tbd main drive and rear cassette are never placed**, so they interfere with the bed at the origin. That's pre-existing, not this item's lines.
7. **The GA's balloons crowd over the saddle stack**, where its instances share a centroid in the front view: the balloon Law 8 row's second case (T7.5).

## Open questions

- **OQ1: the Huron tilt clamp's figures**: four M10 on Ø120 round the pivot, as guessed in lacking.cad?
- **OQ2: Z1's travel**, 300 to 900 (from the headstock's end to the bed's end, saddle 300 long)?
- **OQ3: quartering's lock.** Is it a 4-hole index on Ø220 (as drawn), or should `d1-6-cams` be 4 (or 12) so the cams themselves index the quarters? A8 is the owner's.
- **OQ4: the face 170 above the ways (A6).** Should brief.cad's `table-top` be 380, the flush face, with the holder stack's lets +30? Or should A12 be ruled "the rotary member's top", so the flush table is no separate plate and 350 stands?
- **OQ5: move `PROPOSED-variant.dsl` into `assembly.dsl`** (lexicon 82)?

## T7.3 entry list (seen coming)

- **The Huron holder made**, with dowel bores, so the envelope-over-pins hits go; single-tilt and two-plane as two `variant`s; its interferences (finding table) at the figures it fixes.
- **The powered carrier made**, with the imported 1.5 kW motor; carrier-1/qsm-1 traced.
- **`frame-at`**: the TCP and its vector, the TCP-at-axes check, and the tool point against the spindle's centre height (A6).
- **`density`** and **the CoG sweep** over the articulation. `Board::swept` already moves a turn and all it carries to an angle, so the sweep has its board.
- **The cassettes as variants** (they still stand in one place); `polar :from` and the C0047 radius message (P4); the centre-height check (M5).
- **Carried:** OQ3 (cams vs index), OQ4 (`table-top`), findings 2–4.

## Timing

| What | Time |
|---|---|
| Step 0 | 14:06–14:52. Code about 5 min, the end-marker diagnosis about 5 min; the rest was the stalled gate. |
| Step 1 | 14:55–15:00 |
| Step 2 | 15:01–15:15 |
| Step 3 | 15:15–15:19 |
| Step 4 | 15:19–15:26, and its fix 15:42–15:45 |
| Step 5 | 15:26–15:33 |
| Step 6 | 15:33–15:38 |
| check-step times | 351, 113, 406, 120, 15, 21, 89, 38 s |
| conformance `--record` | about 100 s, twice |
| **check-item** | **62 s** (check-all 46, conformance 9, demos 2, substrate-map 2, euler-catalogue 2, register-test 1; impact map, lexicon-appendix and owner-text 0) |
| Earlier check-item runs | 79 s, 59 s and 90 s, each failed (deviation 1) |

Every step was inside its box by the shell's clock. Step 0's gate stall was waiting, not working time.

## R/T

`receipts/inbox/cad-core-026.md`.

## Cleanup

- Removed my scratch in `/tmp`: `t72-*` (the probe outputs, render copies, private run stores, gate logs and drafts).
- `target/` kept: 571 GB free, over the 200 GB line.
- No Postgres touched. No worktree made.
- Removed the temporary probe test file before each commit; it was never committed.
