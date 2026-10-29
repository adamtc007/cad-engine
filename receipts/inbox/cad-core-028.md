## ID

cad-core-028 — **T7.4, the cassettes** (EOP-DISPATCH-CAD-T7 v0.1, the T7.4 row; "Rulings on cad-core-027-R4" and its T7.4 entry list).
- Branch `main`, from `06b4401`. Not pushed, signed or tagged. Fusion is parked.
- **Steps 0–6 are landed. No step reached its 20-minute box** (working time, by the clock: step 0 about 12 min, step 1 14, step 2 15, step 3 13, step 4 11, step 5 6, step 6 7).
- **Step 2 is landed in a reduced form, and says so** (deviation 1): the gearbox draws the middle pair of the 3 × 3, not the nine ratios, and no selectors. That is the one thing for the owner to rule before T7.5.
- The lexicon stays **84**: no new word, as the prompt says. The gear row is one kind (`gear`) on the existing `:kind` slot and one slot (`:teeth`) on `expose`.
- check-item: **green on its first run, 133 s.** Conformance found 0 facts differing in T6 (48 examples) and in the toolroom corpus.

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| Entry | in `dc14a78` | `steel-density 7800 kg/m3` moves from lacking.cad into brief.cad as `;; tbd A16` (ruled); the gauge length was A15 already. | `no_toolroom_file_draws_a_hole_at_a_seven_figure_literal` also asserts it: red on the old files, green after. |
| 0 | `dc14a78` | The six seven-figure bolt-circle literals (huron-base, huron-swivel ×2, huron-output, carrier-body, qsm-cassette: `42.4264069`, `43.8406204`) are `polar :from 45 deg` at the declared radius (60 and 62 mm). Conformance re-recorded for them: digests only, in carrier-body, huron-base, huron-output, huron-swivel, qsm-cassette, and their dependents powered-carrier, toolroom-lathe, toolroom-lathe-made; no volume, mass or box moved (qsm-cassette's centre `-0.0000` → `0.0000`). carrier-motor now reads brief.cad. | Red on the six lines, green after. |
| 1 | `92ce180` | **The gear row.** `expose :kind gear :pcd Ø40 mm :teeth 20 off` on a cylinder. Two gears mated are a mesh: a coupling like the belt's, the turns coupled by the teeth with the sense reversed (the first end turns by −(teeth₂/teeth₁) per turn of the second), no freedom removed, nothing placed. Verified as a loop's mate: axes parallel at half the sum of the pitch circles, else **C0070** with the distance (`70.000 mm apart, and meshing pitch circles stand half their sum, 60.000 mm, apart`). Two modules do not mesh (refused at `mate`). The tooth form is not modelled. `C0088`'s text names "gear mesh" where it applies. cad-board budget 343 → 347 (4 methods). | Red: `found gear` against `interface-kind`; no line could say a mesh. Green: `gears.rs` (4), `gear_row.rs` on the kernel (60 mm consistent, the pinion counted 0 by −2 per turn of the wheel; 70 mm refused). |
| 2 | `9d6c84c` | **The QSM Mk2 cassette** is an assembly: housing (the old body, kept as `qsm-housing.cad`, with the Ø100 gearbox cavity and the shafts' seats and floor, the spindle bore Ø34), input shaft, countershaft, ER25 spindle. The ratio train through the gear row; the report reads `input-1 about x by -1.5 per turn of counter-1 about x`, `counter-1 about x by -1.8333… per turn of spindle-1 about x`. Both meshes consistent (24.0 and 27.2 mm centres). No interference. Density on every part: cassette 8.4357 kg. The ER25 seat is an internal cone cut by `groove`, Ø33 at the mouth, 16 deg included, offered outward as a `taper`. Its TCP frame still resolves (`qsm-tcp` = `tcp`). | Test `the_qsm_cassettes_gearbox_is_a_ratio_train_through_the_gear_row`, written after the files (deviation 7). |
| 3 | `8ac3a63` | **The grinder cassettes**: large-wheel (Ø96 dressed wheel on its Ø60 flange, Ø50 pulleys, belt 1:1) and small-tool (Ø9 dressed mounted point, Ø60 to Ø20 pulleys, belt 3:1 step-up), each the common external definition (face, taper register, retention), sealed, each part with density. **`cassette-slot.cad`**: the powered carrier grounded, the cassettes as variants `qsm` / `large-wheel-grinder` / `small-tool-grinder`, each cassette's frames from its spindle bore at the gauge length, and the grinders' also from the working face of the wheel or point, equal to the carrier's `tcp`. The belt sets are the cassettes' own (a dedicated pulley and belt set attached to each cassette), so they are variants with them. | Test `the_cassette_slot_has_three_variants_each_resolving_to_the_common_tcp`, written after the files. |
| 4 | `b72da24` | **Z2**: `rear-centre.cad` and `rear-die-head.cad`, two made cassettes on the carriage's vertical seat, variants `centre` / `die-head` of the made file in place of the tbd rear cassette; the tool axis frame `z2-tool` = (965, 100, 360), the main spindle's centre line; `place :travel z2-travel-from z2-travel-to` (600, 950). Design facts at the ruled figures below. | Test `z2_takes_a_centre_or_a_die_head_on_the_spindles_centre_line_and_travels`. |
| 5 | `b2a3896` | **The whole machine's mass**: `steel-density` on the 14 remaining made parts; no instance of the made file is massless (the tbd main drive stands outside). `place :travel z1-travel-from z1-travel-to` added to the made file's saddle. The sweeps carry everything; the numbers are below. | Test `the_whole_machines_mass_and_the_margins_are_numbers_per_position`. |
| 6 | `685eafb` | **Sheets**: TL-QS-001 the QSM cassette (bill of 4, front/top/right 1:2, four balloons: the three inner ones on the right view, which looks into the open gearbox), TL-LW-001 and TL-ST-001 the grinder cassettes (3 parts each), TL-Z2-001 the rear carriage (revision A); each rendered by `cad-mcp render` to `examples/toolroom-lathe/sheets/` as SVG and PDF, looked at, inside its frame. The GAs per combination are **proposed, not built** (below). | Test `the_cassettes_and_the_rear_carriage_have_their_sheets`. |

## Files

- `crates/cad-board/src/{interface.rs, mate.rs, solve.rs, nested.rs}`: `InterfaceKind::Gear`, `Layout::Gear`, `Mating::Gears`, `Mate::{gear, coupling, centre_distance}`, `Layout::gear`, the mesh verification.
- `crates/cad-vocab/src/{types.rs, pack/interface.rs, pack/interface.dsl, pack/assembly.rs}`: the kind, the slot.
- `crates/cad-engine/src/parts.rs`: a gear's geometry is a cylinder's.
- Tests: `crates/cad-vocab/tests/{gears.rs (new), walk/mod.rs}`; `crates/cad-engine/tests/{gear_row.rs (new), toolroom.rs, impact.toml}`.
- `examples/toolroom-lathe/`: brief.cad (A16); lacking.cad (+ `er25-taper-dia`, `er25-taper-angle`, `large-wheel-dressed`, `small-wheel-dressed`, `z2-travel-from`, `z2-travel-to`); the seven-figure files; `qsm-cassette.cad` (now the assembly), `qsm-housing.cad`, `qsm-input.cad`, `qsm-counter.cad`, `qsm-spindle.cad`; `large-wheel-cassette.cad`, `lw-{housing,input,spindle}.cad`; `small-tool-cassette.cad`, `st-{housing,input,spindle}.cad`; `cassette-slot.cad`; `rear-centre.cad`, `rear-die-head.cad`; `rear-carriage.cad`; the 14 parts that gained a density; `toolroom-lathe-made.cad`; `sheets/{qsm-cassette, large-wheel-cassette, small-tool-cassette, rear-carriage}.{svg,pdf}`.
- `docs/eop/EOP-VS-…md`: Appendix F regenerated by the script (the `expose` entry).
- `public-api/{cad-board.txt, budgets.txt}`: cad-board 343 → 347, reason beside the line.
- `conformance/1.1.4.toolroom.facts`.

## Tests

- New: `gears.rs` (4), `gear_row.rs` (2, on the kernel), and in toolroom.rs: `no_toolroom_file_draws_a_hole_at_a_seven_figure_literal`, `the_qsm_cassettes_gearbox_is_a_ratio_train_through_the_gear_row`, `the_cassette_slot_has_three_variants_each_resolving_to_the_common_tcp`, `z2_takes_a_centre_or_a_die_head_on_the_spindles_centre_line_and_travels`, `the_whole_machines_mass_and_the_margins_are_numbers_per_position`, `the_cassettes_and_the_rear_carriage_have_their_sheets`.
- Moved: the CoG test's pins (the cavity: 37.607 → 33.994 kg, 37.12 → 41.16 mm off the tilt axis, −74.98 → −63.07); the holders test no longer counts the (now made, mated) rear cassette as a tbd.
- check-step, green each time after its fixes: step 0 34 s; step 1 460 s (clippy refused two exhaustive matches in the test walk, then the budget; the first full run was green); step 2 21 s; step 3 21 s; step 4 51 s; step 5 27 s; step 6 74 s.
- check-item: green, 133 s, first run.

## Exit facts of standing ruling 5

- **Packs, this item**: `git diff 06b4401 -- 'crates/cad-vocab/src/pack/*.dsl'` is the `expose` entry alone: `(teeth count)` added to `:optional`, a comment and the gloss's last clause. No word added; no signature changed; the kind `gear` is a value of the existing `:kind` slot (`interface-kind` in types.rs).
- **The one signature relaxation of T7**, unchanged since T7.3: `place`'s `:at` moved from `:named` to `:optional` (a mated instance states only its `:travel`; every source that checked before checks the same). This item adds none.
- **T6 `.cad` files**: none edited. **T6 facts**: none moved (`1.1.4.facts` unchanged since `3f2b036`).
- **Toolroom facts moved**: step 0 digests only (listed above); steps 2–6 the cassette files, `cassette-slot` (new), the made file and the structure file's mass and travel facts (every part has a density now).

## The gear row's text for "Joints by mate pair" (ready to paste)

> **Gear on gear — a mesh (T7.4).** Two interfaces of kind `gear` — `expose :kind gear :pcd Ø… :teeth n off` on an outside cylinder, the cylinder at least the pitch circle — mated. A mesh is a coupling row like the belt's: it removes no freedom, never places, and is a loop's mate, so its ends must be joined already by other mates or the ground (C0088, "gear mesh"). It is verified where the tree placed the instances: the two axes parallel and half the sum of the pitch circles apart (C0070 names the distance found and the distance a mesh stands at). The turns are coupled by the teeth: the first end turns by −teeth₂/teeth₁ per turn of the second, the sense reversed; the report says `a about x by -1.5 per turn of b about x`, and a driven line counts 0. Gears of two modules (pitch circle over teeth) do not mesh (refused at `mate`). The tooth form is not modelled (the helix ruling extended: the designation carries it); nor is the axial overlap of the two faces: two gears meet in the plane their layout puts them, which `mate` does not check.

The Law 8 row "no line can say a mesh" is retired by this, with the covering tests `gears.rs` and `gear_row.rs` (the V&S is the owner's file; the retirement is proposed here).

## Every TCP, mass and margin fact (numbers)

TCP. The common `tcp` at the receiver: the carrier's frame. In `cassette-slot.cad` it is (0, 0, 250) with the tool vector +z; every cassette's frame is the same point to 1e-9 mm (conformance: `apart 0.0000`, 0.0000 off each other's axes):

| Cassette | Frame from the spindle bore and the cassette face (gauge length) | Frame from the working face |
|---|---|---|
| QSM | `qsm-tcp` = `tcp` | — (the ER25 nose is the cone seat; no working face drawn) |
| Large-wheel | `lw-tcp` = `tcp` | `lw-tool` = `tcp`: the wheel's face stands at the gauge length 220 |
| Small-tool | `st-tcp` = `tcp` | `st-tool` = `tcp`: the point's end stands at 220 |

In the made file `tcp` and `qsm-tcp` remain (800, −205, 490), 0.0000 apart; `z2-tool` (965, 100, 360) is on the main spindle's centre line (the same y 100 and z 360 as `spindle-centre`).

Mass, kg (kernel volume × 7800 kg/m3):

| Item | kg |
|---|---|
| QSM cassette (housing 6.5924, spindle 1.6989, countershaft 0.0890, input 0.0554) | 8.4357 |
| Large-wheel cassette (housing 9.8608, spindle 2.1750, input 0.2416) | 12.2774 |
| Small-tool cassette (housing 8.5200, spindle 0.7499, input 0.3224) | 9.5923 |
| Carrier + cassette, in the slot: QSM / large-wheel / small-tool | 24.7444 / 28.5860 / 25.9009 |
| Rear carriage 16.8321; centre cassette 18.5879; die-head cassette 18.2433 | — |
| The whole made machine, centre / die-head (tbd main drive outside) | 380.3281 / 379.9835 |

Margins, the carried centre inside (+) or outside (−) the support polygon, mm:

| Sweep | Carried kg | Position | Margin |
|---|---|---|---|
| Z1 (saddle, everything it carries) | 137.1747 | x 300 / x 900 | +77.5739 / +44.2919 |
| Tilt | 33.9942 | 0° / 90° | −63.0673 / −63.0673 (the centre 41.1612 off the tilt axis, y 11.9327) |
| Z2, centre cassette | 35.4200 | x 600 / x 950 | +39.4844 / +20.0699 |
| Z2, die-head cassette | 35.0754 | x 600 / x 950 | +39.0943 / +19.6798 |

Measured in a scratch build of the whole machine with the grinder cassettes in the receiver (not recorded; see finding 1): the tilt carried 37.8358 kg at margin −76.0115 mm with the large-wheel cassette, and 35.1507 kg at −64.5898 mm with the small-tool.

Interferences at the ruled figures (design facts; mm³):
- At Z2's nominal place (900): cross-slide/rear-carriage 20 000 and flush/rear-carriage 12 000 (both already there); **carrier/rear-cassette 5 250 (new)**; radford/huron-base 24 000 and radford/huron-output 1 796.1878 (already there).
- Z2's far end (950): clears all but radford/huron-base and radford/huron-output.
- Z2's near end (600): the carriage and its cassette into the cross-slide, the table, the flush plate, the Radford, the Huron base and output, and the carrier: 14 pairs (listed in the test).

## Brief figures this item lacked (lacking.cad, `;; tbd`)

- `er25-taper-dia` Ø33 mm and `er25-taper-angle` 16 deg: the ER25 collet seat. The brief names the system, not its cone.
- `large-wheel-dressed` Ø96 mm and `small-wheel-dressed` Ø9 mm: the wheel and the point as dressed (the brief gives the nominal Ø100 and Ø10 only).
- `z2-travel-from` 600 mm and `z2-travel-to` 950 mm: Z2's travel (the brief gives none; Z1's are brief.cad's).
- Not lets, but drawn figures the owner may want to rule: module 0.8 and the tooth counts (24/36, 24/44, and the other pairs below); the spindle bore Ø34 and the shaft sizes; the grinders' pulleys (Ø50 and Ø50; Ø60 and Ø20) and the input shaft at 45 mm from the axis; the Z2 cassette blocks (120 × 120 × 170, a Ø40 × 30 socket; a Ø70 × 20 counterbore and a Ø25 × 30 bore).

## Deviations (with reasons)

1. **Step 2 is reduced.** The gearbox draws the middle pair of the 3 × 3 (module 0.8; 24/36, then 24/44; the spindle turns 0.3636 per turn of the input), not the nine ratios, and **no selectors** (the prismatic dog forks and the dog sleeves). Reasons: the nine as constant-mesh pairs on one set of shafts put non-engaged gears in each other's planes and in the housing (the Ø110 body gives about 50 mm of radius); the forks need two planar guide faces cut into the housing, and a pocket's face cannot be told apart from its neighbours by the selectors (`Unpredicted`, `NeedsRehearsal`); sliding clusters need keys and axial gaps the layout does not have room for. The other eight pairs, as numbers (A/B on a 60-tooth sum, C/D on 68): stage 1 30/30, 24/36, 19/41, stage 2 34/34, 24/44, 17/51; the nine products, spindle per input: 1, 0.667, 0.463, 0.545, 0.364, 0.253, 0.333, 0.222, 0.155 — a range of 6.5:1, not the brief's 40:1, and not a 1.6 progression. I did not tune it (finding 2). Not drawn either: the bearings, the cover over the open cavity, the input pulley (`qsm-input-pulley`).
2. **The grinders are sealed bodies with a belt inside the cassette.** The motor placeholder has no shaft, so the carrier has no motor pulley: each cassette brings its own input shaft with its pulley, and the belt is between that and the spindle's pulley (a flat belt on the rim: no groove drawn; the pitch circle is the rim). The wheel and the point are fused with the spindle (one density). The wheel's dressed radius is a `let`, and it does not move the TCP: the TCP is the wheel's working face centre.
3. **The cassettes as variants are in a file of their own** (`cassette-slot.cad`), not in the made file. Reason: finding 1.
4. **The Z2 cassettes are blocks with a socket or a counterbore.** No word turns a cone onto a prism, and a boss's end face cannot be selected by direction after a pad on a face (`ReferenceAmbiguous`): the centre itself and the die body are not drawn; the cassette is the block that holds them. The bore is 30 deep, short of the clamp holes it would otherwise cut.
5. **The GAs per combination are not built** (the prompt allows it): the proposal is below.
6. **The T7.3-R4 ruling OQ3 is not yet implemented**: "the margin is a fact and a warning, never a refusal — a W-class problem naming the instance, the position and the margin". It was not a step of this prompt, so the margins are facts only (`travel.<i>.<at>.cog` in the conformance report), with no W-class problem. It is the first item of T7.5's list.
7. **Red first was shown for steps 0 and 1 only.** For steps 2 to 6 the tests were written after the toolroom's own files (a file-level change builds or does not, and the test pins what it built); the old state fails them by construction (the old `qsm-cassette.cad` is one part: no mesh, no frames of its own, no sheet). Stated, not hidden.
8. **`ER25 seat` was first drawn with 4-decimal cone points and failed** (`Ø33.0001`, 16.0043°): the cone is now exact in the radii (12.5 → 16.5 mm over 28.462 mm), 7.9999° a side. A finding about the gauge check: the kernel's largest circle on a cone cut to a face carries about 5e-5 of noise.
9. **The owner's commits interleave** (`36ca99b`, `ba35c8b`, `2fa37a0`, `dee27ce`: T7.5 inspect, Appendix G, V&S Coverage). I did not touch them; the gates ran on top of them and are green.

## Findings (a finding does not change the plan)

1. **The kernel budget (200 calls) is now the machine's ceiling.** The made file builds at 73/200 for one variant, and the budget is cumulative over a design's variants: two (the Z2 cassettes) are 146/200 (150 after step 5); three cassette variants as well would be about 6 × 73. A cold build of the whole machine with every variant stops at 200 (`RehearsalBudget`). With `CAD_REHEARSAL_BUDGET=1000` it builds in full. T7.5 builds "every sub-assembly in one design, both Huron variants and each cassette variant": it needs a ruling (a larger default, or per variant, or the gates setting the variable).
2. **The gearbox's range.** Single pairs on a constant centre distance span about 6.5:1 across two stages; the brief's nine speeds span 40:1. The brief reaches the rest by compound gearing and the belt; the gear row can state any of it, the layout is the owner's.
3. **A gear is drawn at its pitch cylinder.** Meshing gears are tangent, so the interference check reads 0.0000 for them (touching). The mesh does not check axial overlap.
4. **Z2's cassette seat puts the tool 40 mm below the spindle's centre height** unless the tool is set 40 above the seat's centre in the cassette; I set it so (the block's holes sit 40 below its face centre), which puts the cassette's block in the carrier's box at the nominal place (5 250 mm³).
5. **The whole machine's support polygon for Z1 and Z2 is the bed's hull** (`(0,0) (300,0) (1200,50) (1200,150) (300,200) (0,200)`): it narrows toward the far end, so Z2's margin falls from +39.5 to +20.1 mm toward x 950. The tilt's is the Huron base's 80 × 90 footprint, unchanged.
6. **The cavity moved the tilt's numbers** (37.607 → 33.994 kg; margin −74.98 → −63.07), because the cassette is hollow now. The design facts of R4's OQ4 (the CoG outside the polygon; the 90° end into the table) stand.

## Proposed sheet-set shape (the GAs per combination)

The machine's variants multiply: Huron mode 3 (huron, two-plane, direct-mount) × cassette 3 × Z2 cassette 2 = **18** GAs, each a full sheet and its bill. Proposed: **three GAs** (one per structural mode, each with the QSM cassette and the centre as the reference configuration, its bill naming it), **seven component sheets** (the three cassettes, the rear carriage, the two Z2 cassettes' blocks, the carrier) and **one options table** on each GA: a note listing the cassette and Z2 variants with their TCP frames, masses and margins from the facts above, so the sheet set shows every configuration without drawing it eighteen times. If the owner wants the grinder or die-head configurations drawn whole, they are the same `variant` lines with a sheet each — and the kernel budget (finding 1) caps them at one more than the machine has now.

## Open questions

1. **OQ1: the gear row** as built (the module check at `mate`; the axial overlap not checked; the mesh verified at placement, C0070). Accepted?
2. **OQ2: the gearbox.** Draw the nine ratios (and the selectors) as a second pass — which arrangement: constant-mesh with dog sleeves and forks, or sliding clusters? Or accept the middle pair and the numbers above as T7.4's gearbox, the nine a T7.5 item? And the brief's 40:1.
3. **OQ3: the kernel budget** (finding 1): a ruling before T7.5.
4. **OQ4: the figures** this item lacked (the ER25 cone, the dressed wheels, Z2's travel): into brief.cad, or ruled as drawn.
5. **OQ5: the sheet-set shape** above.
6. **OQ6: the W-class margin warning** (deviation 6): T7.5's first item, or now.
7. **OQ7: go for T7.5.**

## T7.5 entry list

- The machine whole: every sub-assembly in one design, both Huron variants and each cassette variant (the budget first); mobility naming exactly the brief's freedoms, with the ratio trains (the report already couples them); interference over the slides and the articulation; mass and CoG per variant (the numbers above, the main drive's density).
- The W-class margin warning (R4 OQ3), the first item.
- `finish`, `datum-mark`, `note` (and `detail-view` is dropped): the sheets' `;; GAP:` lines name each use.
- The Babbitt shells; the balloon placement (crowding where instances share a centroid in the GA's front view); the blind-section refuse-or-warn row.
- Carried from this item: the gearbox's nine ratios and selectors (OQ2); the motor's shaft and pulley on the carrier (the belt from the motor, not from a cassette-borne input shaft); an internal-cone `taper` gauge check without noise; the cassette-slot file merged into the machine once the budget allows; the Z2 cassettes' bodies (the centre, the die).

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 112 |
| conformance | 15 |
| demos | 2 |
| substrate-map | 1 |
| euler-catalogue | 2 |
| lexicon-appendix | 1 |
| owner-text | 0 |
| register-test | 0 |
| **total** | **133** |

check-step: step 0 34 s, step 1 460 s, step 2 21 s, step 3 21 s, step 4 51 s, step 5 27 s, step 6 74 s.

## Cleanup

Removed my scratch tests (`zz_scratch.rs`, `zz_one.rs`, untracked) and `/tmp/t74prev` (the sheet previews). `target/` is kept: 560 GB free. No fuzz runs, no databases, no worktrees.
