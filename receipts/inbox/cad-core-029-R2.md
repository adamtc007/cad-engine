## ID

cad-core-029-R2 — **T7.5, the machine whole**, the redo from step 2 (EOP-DISPATCH-CAD-T7 v0.1, the T7.5 row; "Rulings on cad-core-029" OQ1–OQ4; "Rulings on cad-core-028" OQ2; standing rulings 1–7).
- Branch `main`, from `204fb16`. Not pushed, signed or tagged. Fusion is parked.
- **A STOP inside step 3's box.** Step 2 is landed whole. Step 3 is landed as the layout only: the `let` set and the nine ratios as numbers. Steps 4–7 are not started. By the clock, step 2 ran 10:57–11:07 (about 10 minutes; its conformance record took 4½ more), and step 3 ran 11:12–11:15. I stopped there, not at the box's end: what remains of step 3 (the selectors) rests on how a selected ratio is said, and that is a proposal the prompt asks for (OQ1), so landing it first would decide it.
- No new word: the lexicon stays **84**. `finish`, `datum-mark` and `note` are step 4's and were not reached.
- check-item: **green on its first run, 92 s.** Conformance: 0 facts differ in T6 (48 examples) and in the toolroom corpus (39).

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 2 | `67d120b` | **The machine whole as six named configurations** (ruling OQ2, no product): `huron`, `two-plane` and `direct-mount`, each with the QSM cassette and the centre as its GA's reference, plus `die-head`, `large-wheel-grinder` and `small-tool-grinder` on the huron mode only. Each uses 100–102 of its own 200 calls; the design uses 610. `two-plane` puts the second swivel member (huron-swivel.cad) between the base and the output: the first tilt is swept, the second locked. **direct-mount's fixed common holder is made** (new `common-holder.cad`: the common footprint as the Huron base's, a Ø160 receiver disc, and the carrier's six tappings on Ø140, so the same carrier sits on either), so its carrier is located, not pending. **Ruling OQ3**: `TravelFacts::unit` (`deg` about a turn, `mm` along a slide, read from the freedom's name), and W0005 now says `at 0 deg of its travel`. The tilt's frame `tilt` moved into each Huron mode's block (direct-mount has no tilt axis). | **Red**: `the_machine_whole_is_six_configurations_naming_the_briefs_freedoms` on HEAD's four-variant file: no configuration `huron`. **Green** after, with the mass/margin, cassette and Z2 tests re-read for six. |
| — | `3fc9631` | Conformance re-recorded, toolroom corpus (under Tests). | — |
| 3 (the layout) | `d1a56d0` | **The gearbox's nine ratios as a `let` set proposed for the owner's brief (A17)**, in lacking.cad, laid out per the ruling on 028 OQ2 (constant-mesh, dog sleeves, the 40:1 by compound gearing and the belt). A 3 × 3: a fine stage of three constant-mesh pairs (30/30, 23/37, 17/43 at module 0.8; 60 teeth to a pair, 24 mm centres) from the input to three wheels loose on the countershaft, with one dog sleeve between them. Then a coarse stage on the spindle's axis, with the countershaft coaxial: direct by the second sleeve's dog; through a back-gear shaft, 17/68 then 42/43; or the compound 17/68 twice (85 teeth to a pair, 34 mm centres). The belt is 1:1. **Not drawn**: the shafts, the sleeves and the forks (Deviation 1). | **Red**: `the_gearboxs_nine_ratios_are_the_briefs_progression_from_the_layouts_lets` without the lets (no `fine-1-pinion`). **Green** with them. |

## Files

- `crates/cad-engine/src/{outcome.rs, assembly.rs}`: `TravelFacts::unit`, `travel_unit`, the W0005 position with its unit.
- `crates/cad-engine/tests/{toolroom.rs, impact.toml}`.
- `examples/toolroom-lathe/`: `toolroom-lathe-made.cad` (the six configurations), `common-holder.cad` (new), `lacking.cad` (the gearbox's A17 lets).
- `public-api/cad-engine.txt` (the `unit` field; one line). Budgets unchanged: a field, not a function.
- `conformance/1.1.4.toolroom.facts`.

## Tests

- **New**:
  - `the_machine_whole_is_six_configurations_naming_the_briefs_freedoms`: each configuration's mobility lines are exactly the brief's freedoms, with the travels swept at both ends. It also checks the two-plane and direct-mount interferences and TCPs as numbers, and the per-configuration budget against the design total.
  - `the_gearboxs_nine_ratios_are_the_briefs_progression_from_the_layouts_lets`: reads the text only, no kernel.
- **Re-read for six**:
  - `the_whole_machines_mass_and_the_margins_are_numbers_per_position`: the tilt, or the first swivel in two-plane, or none in direct-mount. W0005 is checked with `deg`.
  - `the_cassettes_are_variants_of_the_machine_each_resolving_to_the_common_tcp`: `centre` → `huron`.
  - `z2_takes_a_centre_or_a_die_head_on_the_spindles_centre_line_and_travels`: six names. The tool on the centre line is checked in all six; the Huron mode's interference pairs are checked in the four Huron configurations.
- **check-step, green**:
  - Step 2: 99 s, after one ratchet failure on the reviewed `unit` field. I regenerated the baseline and reran.
  - Step 3: 10 s. The toolroom tests were run-store hits, because unused `let`s don't change what reaches the kernel.
- **Conformance** (`--corpus toolroom --record`, after step 2):
  - The made file's `variant.centre.*` is gone, and `variant.huron.*`, `variant.two-plane.*` and `variant.direct-mount.*` are new.
  - die-head and the grinders gain the swivel's and the common holder's documents. Every variant builds every part file the design names, so each variant's calls go 92 → 100/102, and `kernel_budget.design` goes 368 → 610.
  - `common-holder`'s own facts are new: 6.1624 kg, and 11 `needs-rehearsal` booleans with base across the two new parts.
  - The frame pairs with `tilt` are renamed (`frame.tcp.tilt` → `frame.tilt.tcp`), because the tilt's frame is now written in its mode's block, so it is named first.
  - **T6: none.** Step 3 moved no fact (the lets are unused by any part), so I did not re-record after it.
- check-item: green, 92 s, one run. Its ratchet prints six review lines (modules past 12 names: cad-board `assembly` 19, `board_core::api` 17, `kinds` 16; cad-engine `outcome` 31; cad-lower `model` 34; cad-vocab `check` 17). None is new here: `outcome` gained a field, not a name.

## The machine's facts as numbers (the made file, at the ruled figures)

Budget: 102/200 in each Huron configuration and in two-plane, 100/200 in direct-mount; the design is 610.

| Configuration | Whole kg | Z1 carries kg; margin at x 300 / 900 | What tilts, kg; margin at 0° and 90° | Z2 carries kg; margin at x 600 / 950 | TCP |
|---|---|---|---|---|---|
| `huron` | 380.3281 | 137.1747; +77.5739 / +44.2919 | `huron-output-1`, 33.9942; **−63.0673** (W0005 ×2) | 35.4200; +39.4844 / +20.0699 | (800, −205, 490) |
| `two-plane` | 412.1087 | 168.9553; +66.8312 / +33.5492 | `huron-swivel-1`, 65.7748; **−49.7905** (W0005 ×2) | 35.4200; +39.4844 / +20.0699 | (1190, 25, 490) |
| `direct-mount` | 369.9410 | 126.7876; +76.3878 / +43.1058 | none (no articulation) | 35.4200; +39.4844 / +20.0699 | (800, 120, 690) |
| `die-head` | 379.9835 | as huron | as huron | 35.0754; +39.0943 / +19.6798 | as huron |
| `large-wheel-grinder` | 384.1697 | 141.0163; +72.0128 / +38.7308 | 37.8358; **−76.0115** (W0005 ×2) | as huron | as huron |
| `small-tool-grinder` | 381.4846 | 138.3312; +76.5420 / +43.2600 | 35.1507; **−64.5898** (W0005 ×2) | as huron | as huron |

**Mobility, each configuration** (the report's lines):
- Common to all six:
  - `main-drive-1 along y, along z, about x [3]`: tbd, so pending (Law 12); the belt to it is a GAP.
  - `saddle-1 along x [1]` (Z1).
  - `rear-carriage-1 along x [1]` (Z2).
  - `spindle-1 about x [1]`.
  - `cross-slide-1 along y [1]` (X).
  - `table-1 about z, locked at 0 deg [0]`.
- By mode:
  - The Huron configurations add `huron-output-1 about y, locked at 0 deg [0]`.
  - `two-plane` adds `huron-swivel-1 about y, locked at 0 deg [0]` and `huron-output-1 about x, locked at -90 deg [0]`.
  - `direct-mount` adds nothing.
- The ratio train, nested:
  - With the QSM: `qsm-1's input-1 about x by -1.5 per turn of qsm-1's counter-1`, `counter-1 … by -1.8333 per turn of qsm-1's spindle-1`, `qsm-1's spindle-1 about x [1]`.
  - With a grinder: its belt (1, or 0.3333 per turn).
- Mobility is 7 in each.

**Interference at the nominal places (mm³), with the `let` that moves each:**
- **The Huron configurations:** as in cad-core-029. cross-slide/rear-carriage 20 000, flush/rear-carriage 12 000 and carrier/rear-cassette 5 250 (moved by `rear-carriage-x`); radford/huron-base 24 000 and radford/huron-output 1 796.1878 (moved by `footprint-pitch`, A5).
- **`two-plane`:** the second swivel seats the output at −90° about x, so the carrier stands out along +x and its TCP is 390 mm from the Huron's.
  - carrier/rear-cassette **242 068.7244** and qsm/rear-cassette 15 087.9325 (moved by the second swivel's cardinal seating, and by `rear-carriage-x`).
  - radford/huron-swivel 20 198.6729 (moved by `footprint-pitch`).
- **`direct-mount`:** the Ø160 disc and the carrier on it reach over footprint 1's Radford holder.
  - radford/common 37 391.1261 and radford/carrier 33 463.1639 (moved by `footprint-pitch`, A5).
  - carrier/rear-cassette 18 000 (moved by `rear-carriage-x`).
- **At the travel ends:** every travel is swept at both ends and its interference read there. The far end of Z2 clears all but the holders' own pairs in every configuration. At 90° the tilt swings the carrier into the cross-slide, the table and the flush plate (Huron); in two-plane it swings the carrier and the QSM into the bed and the saddle.

## The word proposals as landed

None landed: step 4 was not reached. `finish`, `datum-mark` and `note` stay proposed, as in the prompt.

**Proposed in this item, not landed: how a selected ratio is said (step 3, OQ1).**
- **A `dog` interface row.** A dog ring on a sleeve and on the wheel it engages; two dog rings mated couple their turns 1:1 in the same sense, as the gear row couples at the teeth ratio with the sense reversed, never placing.
- **The selected ratio is the dog mates written.** One line per sleeve names the wheel it engages: `counter-1.dogs fine-wheel-2.dogs mate :as fine-engaged`. These are the drawing's reference ratio, the setting the GA is drawn at. The mobility report then reads the train through the engaged wheels, `qsm-1's spindle-1 about x by 0.155 per turn of qsm-1's input-1`, and every loose wheel turns by its own pair (constant mesh).
- **The other eight ratios as facts, without eight variants: the sleeves' travel.** Each sleeve already stands on its shaft with a `place :travel` (prismatic). Its two ends and its nominal place are its three positions, and the build reports each position's engaged train as a travel fact (as it reports each end's interference). That would be engine work: reading the engagement at a swept place.
- **The alternative:** the dog mates alone (one ratio per build), with the other eight said only by the lets and the census.

## Exit facts of standing ruling 5

- **Packs, this item:** `git diff 204fb16 -- 'crates/cad-vocab/src/pack/*.dsl'` is empty. No word added and no signature changed.
- **The one signature relaxation of T7** is unchanged (`place :at` optional, T7.3); none was added.
- **T6 `.cad` files:** none edited (`git diff 204fb16 --stat -- examples/*.cad` is empty). **T6 facts:** none moved.
- **Toolroom facts moved:** as under Tests.

## Law 8 rows retired

None in this receipt. Step 2 retires no GAP line (`;; GAP: interference :over … :sweep` stays: interference is read at the nominal and at the travel ends, not over the sweep between). The sheets' GAP lines are step 4's.

## Appendix G's untested-moves list

It does not stand yet: Appendix G is step 6's.

## The brief's figures this item lacked

- **The gearbox's layout:** 13 `let`s in lacking.cad, each marked `;; tbd A17 (cad-core-029-R2 OQ, proposed)`: `gear-module`, `fine-{1,2,3}-{pinion,wheel}`, `coarse-pinion`, `coarse-wheel`, `back-pinion`, `back-wheel`, `belt-motor-pulley`. The arithmetic is the test's. The nine reductions are 1, 1.609, 2.529, 4.095, 6.588, 10.36, 16, 25.74 and 40.46, which at 4,000 rpm top is 4,000, 2,486, 1,582, 977, 607, 386, 250, 155 and 99 rpm, against the brief's 4,000 … 100 (the largest miss is 3.7 %, at 630).
- **The common holder** reuses `swivel-face-dia` (Ø160) for its disc, and splits `common-holder-height` (60) as a 30 foot and a 30 disc, literals in its file. The brief gives the height alone.

## Deviations (with reasons)

1. **Step 3 is landed as the layout only, and I stopped three minutes into its box.** Not drawn: the shafts, the loose wheels, the dog sleeves, the forks and the back gear. Two reasons:
   - The board has no row that carries a turn through a dog sleeve. A mesh couples a driven body's turn to its driver's; a sleeve slides on its shaft (prismatic) and nothing couples the shaft's turn to the wheel the sleeve engages. The selectors need the `dog` row proposed above, and that row is how the selected ratio is said. The prompt asks me to propose that, so landing it would pre-empt the ruling.
   - The layout puts the countershaft coaxial with the spindle, with a back-gear shaft 34 mm off. That re-lays the cassette's Ø100 cavity: the 42-tooth back pinion's tip at 34 + 16.8 + 0.8 = 51.6 mm is past the cavity's 50 radius, so the module or the cavity moves. That is more than one box.
2. **Every configuration builds every part file**, so the two new parts (the swivel and the common holder) cost each configuration 8–10 calls: 92 → 102. This is cad-core-029's finding 1 again; the design is 610 calls and about 45 s warm.
3. **`direct-mount` in the made file is a made common holder, not the structure file's tbd one.** A mate on a tbd part places nothing, so its carrier would have stood unplaced (and its mobility pending).
4. **The tilt's frame is now in each Huron mode's block**, so that `direct-mount` names no frame on a base it has not got. This renamed three frame-pair facts (under Tests).
5. **The receipt's name.** The prompt says "STOP and write -R3 at the box". This receipt is the -R2 prompt's own (rule 2: every prompt gets one; a redo is -R*n*, never an overwrite), so I wrote `cad-core-029-R2.md`. The redo after this stop is -R3.

## Findings (a finding does not change the plan)

1. **The two-plane mode's carrier stands sideways at the ruled figures.** The second swivel's cardinal seating puts the output at −90° about x, so the TCP is at (1190, 25, 490), 390 mm along the bed from the Huron mode's, and the carrier runs into the rear cassette (242 069 mm³). Which cardinal the second swivel seats on is a design figure.
2. **The two-plane margin is smaller than the single tilt's** (−49.8 against −63.1 mm), though it carries nearly twice the mass (65.8 kg: the swivel block, the output, the carrier and the cassette all turn about the first axis).
3. **direct-mount has no W0005 and the lowest whole mass** (369.9 kg), but its Ø160 disc overhangs footprint 1 by 20 mm into the Radford holder.

## Open questions

1. **OQ1: how a selected ratio is said** (above). Should the `dog` row land with the selected ratio as the dog mates written, and the other eight as the sleeves' travel facts? Or the dog mates alone? Or another way?
2. **OQ2: step 3's remainder.** Go to draw the gearbox (the cassette re-laid for the coaxial countershaft and the back gear, the sleeves on a prismatic travel, the forks) in -R3, at an estimated two or three boxes? Or accept step 3 as the layout, carry the drawn gearbox, and go for steps 4–7?
3. **OQ3: the layout itself** (A17, proposed): the 3 × 3 above, or another arrangement for the owner's brief? Module 0.8 does not fit the back pinion in the Ø100 cavity, so the module, the cavity or the 42/43 pair must move.

## T7 exit's act list as it stands

- check-exit over the toolroom lathe and the T6 lathe: not run, T7.5 is open.
- Conformance: re-recorded (toolroom, at step 2).
- The brief's revision record: the owner; it gains the A17 figures and the gearbox layout, if ruled.
- README: the toolroom lathe as the hero.
- v0.3.0 tagged by the owner.
- Fusion T5.4/T5.5 un-parked.
- Appendix G: step 6's, not standing.

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 67 |
| conformance | 21 |
| demos | 2 |
| substrate-map | 1 |
| euler-catalogue | 0 |
| lexicon-appendix | 0 |
| owner-text | 0 |
| register-test | 1 |
| **total** | **92** |

check-step: step 2 99 s, step 3 10 s. The toolroom conformance record after step 2 took 268 s and is not a gate stage.

## Cleanup

Removed my scratch: the test `zz_scratch.rs` (untracked, never committed), `crates/cad-engine/target/engine-out/toolroom/zz` (23 MB, my scratch build of the six configurations), and my logs in `/tmp` (check-step, conformance, check-item, the scratch build). `target/` is kept: 566 GB free (more than 200). No fuzz runs, no databases, no worktrees. No other repository was touched.
