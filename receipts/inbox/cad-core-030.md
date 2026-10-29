## ID

cad-core-030 — **T7.5b, the gearbox drawn** (EOP-DISPATCH-CAD-T7 v0.1, the T7.5b row; "Rulings on cad-core-029-R2" OQ1 (the `dog` row as proposed), OQ3 (A17; module 0.8 stays, the cavity grows); "Rulings on cad-core-029-R5" 1 (the bill sheet), 3; standing rulings 1–4).
- Branch `main`, from `abcab18`; HEAD `abf6a8a` (step 1) plus this receipt's commit. Not pushed, signed or tagged. Fusion parked.
- **A STOP inside step 2's box.** Step 1 is landed whole. Step 2 is built and its own two tests are green, but check-step is red: five machine tests pin the old two-stage cassette (its train, its mass, its balloons). Re-pinning them takes 30-odd new numbers over six configurations and several whole-machine builds, past the box. Step 2 is not committed (a step commit is gated on check-step). It is set aside as **`stash@{0}`** ("cad-core-030 step 2 (T7.5b), not gated …"), so nothing uncommitted is left in the owner's tree. Steps 3 and 4, conformance and check-item were not reached.
- No new word: the lexicon stays **88**. The packs are untouched.

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 1 | `abf6a8a` | **The dog row.**<br>- `expose :kind dog` on a face: one kind on the existing slot, the plane a dog ring engages in, with no size, fit, layout or thread.<br>- **The engagement:** two dog rings mated couple turns 1 per turn, the same sense (`Mate::dog`, `Mating::Dogs`). Like the mesh, it removes no freedom, places nothing, and is a loop's mate (C0088 "dog engagement" if its ends are not joined already).<br>- **Its verification:** where the tree placed them, the rings coplanar (facing either way) with their centres on one axis, else C0070 with the gap in mm.<br>- **The sleeve:** it slides keyed on its shaft (key-on-flat, prismatic), so the report walks up from the sleeve to the first body that turns: `counter-1 about x by 1 per turn of wheel-a about x`.<br>- **The selected ratio** is the dog mates written. **The other selections** are travel facts: each travel end reads the rings engaged there (`TravelFacts::engaged`; `travel.<instance>.<at>.engaged` in the facts, written only where non-empty, so no existing fact moves).<br>- **A check fix the red found:** the travel's unit check waits for a made part's sites (before the build, a key on a flat reads as a shoulder, so its slide was refused as "a turn"). A tbd part keeps the row's reading. | **Red:** no line could say a sleeve engaging a wheel (`dogs.rs` would not compile: no `InterfaceKind::Dog`, no `Mate::dog`).<br>**Green:**<br>- `dogs.rs` (cad-vocab, 4 tests).<br>- `dog_row.rs` (on the kernel): a countershaft with two loose wheels and a keyed sleeve. The shaft is turned by the engaged wheel, and the far travel end's engagement is a fact. A dog mate where the sleeve does not stand is refused, "14.000 mm apart". |
| 2 | **not committed** (`stash@{0}`) | **The QSM cassette re-laid** (details under "Step 2 as built").<br>- **Parts:** the housing's cavity grown to Ø128; the countershaft on the spindle's axis, end to end with it; the input 24 off and the back gear 34 off; five loose wheels (four files); two keyed selectors; two forks on rails.<br>- **Mates:** six meshes and two dog mates.<br>- The reference selection is fine 2 with the back gear (6.588:1). The other eight are the selectors' travel ends. | Green on its own two tests: `the_qsm_cassettes_gearbox_is_a_ratio_train_through_its_engaged_dogs` and `each_of_the_nine_ratios_is_selected_by_its_dogs_and_read_from_the_train`.<br>check-step **red** on five machine tests' pins (under Tests). |
| 3, 4 | — | Not reached. | — |

### Step 2 as built (in the stash)

- **Housing** (`qsm-housing.cad`):
  - The body above the flange is Ø140 (`qsm-body-dia`).
  - The cavity is turned out of it, Ø128 (`qsm-cavity-dia`), from the floor (x 55) to the ceiling (x 150), under a 15 mm top wall.
  - The Ø34 bore is now two coaxial pieces. It is selected with `spindle-bore faces-of Ø34 mm of-diameter`, so the TCP frame (spindle-seat plus the cassette face) is unchanged.
  - Seats in the floor: the input 24 off the axis, the back gear 34 off, and two Ø6 rails 12 apart at 45 off.
  - The common external definition is unchanged: flange, register, retention.
- **Countershaft:** foot Ø34 in the floor bore; the three fine seats at 18, 32 and 44; the pinion of 17; its top end the direct dog ring; a Ø10 bore from 16 up with a key along it.
- **Spindle:** two coarse seats; the thrust collar under the ceiling; the bearing in the top wall; the nose end still at x 185; a Ø10 rear bore with its key; the ER25 seat re-framed.
- **Wheels:** 30, 37, 43 (used twice) and 68 teeth, drawn at their pitch circles. Each one's seat side is also its dog ring.
- **Selector** (`qsm-selector.cad`): a draw sleeve Ø10 × 6 with two keyways. Its journal is `sleeve faces-of cylinders`, the **first honest use of `cylinders`**, one of the exit's zero-use words.
- **Fork** (`qsm-fork.cad`): a shift ring Ø100/Ø84 × 4 on the two rails (bolt pattern on bolt pattern: prismatic). Its travel is its selector's throw.

## Files

- **Step 1** (`abf6a8a`):
  - cad-board: `interface.rs`, `mate.rs`, `nested.rs`, `solve.rs` (`engaged`, `Board::engaged_dogs`).
  - cad-engine: `assembly.rs`, `conformance.rs`, `outcome.rs`, `parts.rs`.
  - cad-vocab: `pack/assembly.rs` (the travel check), `pack/interface.rs`, `types.rs`.
  - Tests: `crates/cad-vocab/tests/{dogs.rs (new), walk/mod.rs}`, `crates/cad-engine/tests/{dog_row.rs (new), impact.toml}`.
  - `public-api/{cad-board.txt, cad-engine.txt, budgets.txt}`: cad-board 356 → 358, for `Mate::dog` and `Board::engaged_dogs`. cad-engine adds the `engaged` field, not a function.
  - `scripts/coverage-appendix.py`: the pair (dog, dog) added.
  - The V&S Appendix G, regenerated by its script (rule 13): one row and one untested-move line.
- **Step 2** (stash): `examples/toolroom-lathe/`:
  - Changed: `qsm-{housing,counter,input,spindle,cassette}.cad`, `lacking.cad` (two tbd lets).
  - New: `qsm-{back,selector,fork,wheel-30,wheel-37,wheel-43,wheel-68}.cad`.
  - Tests: `crates/cad-engine/tests/{toolroom.rs, impact.toml}`.
- This receipt.

## Tests

- **Step 1 check-step: green, 147 s.**

  | Stage | s |
  |---|---|
  | fmt | 1 |
  | clippy | 9 |
  | ratchet | 7 |
  | impact map | 0 |
  | pure (cad-board, cad-fusion, cad-lower, cad-vocab) | 20 |
  | crate cad-engine | 68 |
  | crate cad-freecad | 19 |
  | crate cad-mcp | 23 |
  | syntax `coverage-appendix.py` | 0 |
  | **total** | **147** |

  Before green it failed three times, all mine: fmt; a `shadow_unrelated`; and my first deferral of the unit check silenced tbd parts too (`mates.rs::a_travel_is_the_range…`), which I narrowed to made parts.
- **Step 2 check-step: red, 225 s.** 23 passed and 5 failed in `toolroom.rs`. Each failure is a pin of the old cassette:
  - `the_cassettes_and_the_rear_carriage_have_their_sheets`: the input's balloon, removed (see Deviation 4).
  - `the_cassettes_are_variants_of_the_machine_each_resolving_to_the_common_tcp`: it wants "by -1.5 per turn of qsm-1's counter-1". The new line is `qsm-1's spindle-1 about x by 1 per turn of qsm-1's back-stage-wheel about x`.
  - `the_carried_centre_of_gravity_is_swept_over_the_tilts_travel…`: the carried mass is 36.0393 kg (it pins 33.9942), centre (838.538, 3.719, 489.981).
  - `the_machine_whole_is_six_configurations_naming_the_briefs_freedoms`: the QSM's lines are now thirteen, not three (Finding 5).
  - `the_whole_machines_mass_and_the_margins_are_numbers_per_position`: huron's whole mass is 382.9237 kg (it pins 380.3281).

  The two new step-2 tests pass (7 s and 17 s). The step-1 tests are still green.
- Conformance not recorded and check-item not run, since the item did not reach its end. So there is no check-item timing table.

## The nine ratios, as numbers from the train

Each ratio was selected by writing its two dog mates and placing the selectors there, then read from the report as the product of the lines from the spindle back to the input (`each_of_the_nine_ratios_is_selected_by_its_dogs_and_read_from_the_train`, green in the stash):

| Fine (countershaft selector) | Coarse (spindle selector) | Reduction | rpm at 4,000 top | Brief |
|---|---|---|---|---|
| 30/30 | direct | 1 | 4,000 | 4,000 |
| 23/37 | direct | 1.6087 | 2,486 | 2,500 |
| 17/43 | direct | 2.5294 | 1,581 | 1,600 |
| 30/30 | back gear (17/68 · 42/43) | 4.0952 | 977 | 1,000 |
| 23/37 | back gear | 6.5880 | 607 | 630 (the reference) |
| 17/43 | back gear | 10.3585 | 386 | 400 |
| 30/30 | compound (17/68 · 17/68) | 16 | 250 | 250 |
| 23/37 | compound | 25.7391 | 155 | 160 |
| 17/43 | compound | 40.4706 | 99 | 100 |

Each is within 4 % of the brief's progression; the largest miss is 3.7 %, at 630. These are the A17 lets' arithmetic, now read off the drawn train.

The reference selection's report, from the stash's cassette build:
- `input-1 about x [1]`
- `counter-1 about x by 1 per turn of fine-2-wheel about x`
- `fine-2-wheel about x by -0.6216 per turn of input-1`
- `back-1 about x by -0.25 per turn of counter-1`
- `back-stage-wheel about x by -0.9767 per turn of back-1`
- `spindle-1 about x by 1 per turn of back-stage-wheel`
- The idle wheels driven by their meshes; the selectors and the forks `along` [1] each.

Travel ends:
- Fine selector: at 18 `fine-selector.dogs/fine-1-wheel.dogs`; at 44 `…/fine-3-wheel.dogs`.
- Coarse selector: at −1 `coarse-selector.dogs/counter-1.direct-dogs`; at 14 `…/compound-wheel.dogs`.

No interference at the nominal.

## The dog row's V&S text for "Joints by mate pair" (ready to paste, after the gear row)

**The dog row (ruled 2026-10-29 on cad-core-029-R2 OQ1; landed on cad-core-030).** An interface of kind `dog` (`expose :kind dog` on a planar face, the plane a dog ring engages in; no size, fit or layout; the dog form is not modelled) mated with another is an engagement. Like the mesh, it is a coupling row: it removes no freedom, never places, and is a loop's mate, so its ends must be joined already by other mates or the ground (C0088, "dog engagement"). It is verified where the tree placed the instances: the two rings in one plane, facing either way (a sleeve's end dogs face a wheel's; a draw sleeve's ring lies in the wheel's seat plane), their centres on one axis; else C0070 names the gap. The turns are coupled one to one, the same sense: the first end turns by 1 per turn of the second. Where the first end slides keyed on a shaft (the key-on-flat row: a sleeve), the turn is its shaft's, the first body up the tree that turns, and the report says `counter-1 about x by 1 per turn of fine-2-wheel about x`. **The selected ratio is the set of dog mates written**: the setting a drawing is drawn at. **A sleeve's other selections are its travel's facts**: at each end of its `place :travel` the build reads the dog rings it engages there (`travel.<sleeve>.<at>.engaged`), so the other positions of a gearbox are facts of one build, not variants. That a fork moves its sleeve is not on the board: no row couples two slides (Law 8).

## Exit facts of standing ruling 5

- **Packs:** `git diff abcab18 -- 'crates/cad-vocab/src/pack/*.dsl'` is empty. No word was added and no signature changed. The kind `dog` is a value of the existing `interface-kind` type (`types.rs`), so `expose`'s gloss in `interface.dsl` does not mention it; the V&S text above does.
- **The one signature relaxation of T7** (`place :at` optional, T7.3) is unchanged, and none was added.
- **T6 `.cad` files:** none edited (`git diff abcab18 -- examples/*.cad` is empty). **T6 facts:** not recorded this item. Step 1 writes `.engaged` only where a sleeve engages, and no T6 file has a dog, so I expect none to move. That is not yet run.
- **Toolroom facts:** not recorded. Step 2 will move the QSM configurations' mass, CoG, mobility and the cassette's facts (under Tests).

## Appendix G as it now stands (committed, step 1)

- G.2 gains `dog – dog | 0 | 0`.
- G.3, the untested moves: `relief` 1, `arc` 1, `blank` 0, `fuse` 0, `cut` 0, `common` 0, `up-to` 0, `linear` 2, `axis-through` 0, `horizontal` 1, `ridges-of` 0, `between` 1, `smallest` 0, `from` 0, `fillet-of` 0, `cylinders` 0, `sheet :material` never, `view` 0, `options-table` 1, **the pair dog – dog: no mate**.
- **When step 2 lands:** `cylinders` goes to 2 (one file, two selector instances, counted by the census as written: 1 use), and the dog pair to 2 toolroom mates. The pair then leaves G.3, and `cylinders` stays in G.3 at 1 use.

## The brief's figures this item lacked

- **`qsm-cavity-dia` Ø128** and **`qsm-body-dia` Ø140**: lets in lacking.cad, `;; tbd (cad-core-030 OQ, a guess)`. The back gear's 68 reaches 34 + 27.2 = 61.2 from the axis.
- **The body's Ø140 is past §6.1's 120 wide** (brief.cad `qsm-width`). That is the brief's figure; it goes to the owner, and I moved no let.
- **Literals the brief does not give:**
  - the selector, Ø10 × 6;
  - the fork ring, Ø100/Ø84 × 4, on rails Ø6 12 apart at 45 off;
  - the shafts' collars (countershaft Ø35, input Ø12.8: they stand 24 apart);
  - the wheels 8 wide;
  - the top wall 15.
- The shaft positions (24 and 34 off) are A17's centres.

## Deviations (with reasons)

1. **STOP inside step 2's box; step 2 is not committed, it is `stash@{0}`.** The re-laid cassette is whole and its own tests are green, but five machine tests pin the old cassette's numbers, and check-step gates the commit. Re-pinning them is mechanical but runs past the box (several 2–4 minute whole-machine builds to read the six configurations' masses and margins). I stashed the work, rather than leave it unstaged in the owner's tree (rule 15); `git stash pop` restores it.
2. **Step 1 changed the checker** (`check_travels`), not only the board. The red found it: a key-on-flat travel was refused as "a turn" because the check ran before the parts had sites. No source had used a travel on a key-on-flat pair before. The change defers the unit check until a made part's sites exist; tbd parts keep the row's reading (the existing `mates.rs` test holds).
3. **Step 1 touched an owner file, the V&S, only by its generator** (Appendix G, rule 13): the coverage script's pairs list must name every pair the reader has, and says so in the script.
4. **Step 2 (stash) removes the input's and countershaft's balloons from TL-QS-001** and moves its parts list up 10 mm. Inside the closed body they have no visible edge; step 4's section draws them.
5. **The selector is a draw sleeve inside its shaft's bore** (a draw key), not a sleeve outside the shaft. An outside sleeve engages at most two wheels with its ends; three positions without a neutral (the R2 layout's one selector per stage, nine from two selectors) need the draw form. They are still "sleeves" keyed on a flat, and their throw is their forks'. See OQ2.
6. **"The countershaft coaxial" is end to end, not nested.** A hollow countershaft round the spindle cannot carry the 30-tooth wheel (pitch circle Ø24) at module 0.8, so the countershaft sits below the spindle. The spindle now runs in the housing's top wall, its nose still at x 185, and the TCP frame is unchanged.

## Findings (a finding does not change the plan)

1. **`:at` is in the assembly's frame; `:travel` is along the freedom from the parent's frame.** In the rig, the countershaft stood 15 into the frame, so a sleeve at `:at 11` was at `:travel 26`. The saddle and Z2 never showed it, because their parent is grounded at the origin. A sleeve's travel is written in its shaft's numbers.
2. **The housing is one piece, as turned**, so the shafts cannot be put into it as drawn. A lid (face plus bolt circle, fixed) would be honest. It is not drawn (OQ5).
3. **Mobility per QSM configuration goes 7 → 11** in the stash. The cassette counts the input's turn, two selectors and two forks; everything else is driven. The spindle is no longer the free line: the input is.
4. **The forks' freedom is named `along the holes`**, the bolt-pattern row's name, where the selectors say `along x`.
5. **The concentric check rests on a ring's plane origin being on its axis.** For one face, the origin is the face's outline point. It held for an annulus with a keyed notch (the rig's sleeve) and for the two-keyway selector. A ring whose outline is not centred would read as off-axis.

## Open questions

1. **Go: -R2 from step 2.** Pop the stash, re-pin the five machine tests to the new facts, commit, then steps 3 and 4, conformance, check-item.
2. **The selector as a draw sleeve in the bore** (three positions, no neutral). Is it the ruling's "dog sleeve"? Or outside sleeves with a neutral, which would take more than two sleeves for nine ratios?
3. **The body Ø140 past §6.1's 120:** for the owner's revision record? Or are the module or the cavity re-ruled?
4. **The frames of `:at` and `:travel`:** state in the V&S that a travel's ends are along the freedom from the parent's frame? Or make `:travel` read in the assembly's frame, as `:at` does?
5. **The housing:** one closed piece for T7, or a lid part in -R2?

## T7 exit's act list, as it now stands

- T7.5b open: step 2 in the stash; steps 3 (the made file's bill sheet) and 4 (TL-GB-001, TL-QS-001 re-drawn, the GAs) to do.
- check-exit over the toolroom lathe and the T6 lathe: not run.
- Conformance: to re-record after step 2 (toolroom) and at the exit.
- The zero-use words: `cylinders` gets its first honest use in step 2. Eleven others (`blank`, `fuse`, `cut`, `common`, `up-to`, `axis-through`, `ridges-of`, `smallest`, `from`, `fillet-of`, `view`) and `sheet :material` remain for the exit receipt.
- Marks placed by the board: the Law 8 row, carried.
- The brief's revision record (the owner's): A17 and the gearbox layout; `qsm-cavity-dia`, `qsm-body-dia`, and §6.1's width.
- README: the toolroom lathe as the hero. v0.3.0 tagged by the owner. Fusion T5.4/T5.5 un-parked.

## R/T

Open questions raised: 5 · halt: no (a STOP at the box, not a halt) · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

- Removed my logs `/tmp/cad030-*`.
- My test builds are under `target/engine-out/` (`dog-row-*`, `toolroom/nine`, `toolroom/qsm-cassette`): kept, as `target/` is kept with 553 GB free (more than 200).
- No scratch outside `target/`: the nine-ratio test writes and removes its `zz-*.cad` files.
- No fuzz runs, no databases, no worktrees. No other repository was touched.
