## ID

cad-core-015, answering the T6.4 prompt: dispatch `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, row T6.4, read with the
rulings on cad-core-012, 013 and 014 and standing rulings 1–6. The prompt's entry rulings are taken as given:
- the belt is an interface pair, not a solid;
- the motor is an imported STEP, adopted with our naming, and a generated placeholder;
- the bed grows the motor mount's bolt pattern under rule 3.

Also read: V&S "Joints by mate pair" and "Imported parts: adoption". Base: main at `9271fb4`. Nothing pushed, signed
or tagged.

## Done

Seven commits, each check-step green before it:

| Commit | Step |
| --- | --- |
| `6b26461` | 1 |
| `fe55d9d` | 2 |
| `c759e11` | 3 |
| `24c74c8` | 4 |
| `68c1525` | 5 |
| `e1acf05` | 5, the key |
| `ff34140` | the demos, found by check-item |

check-item passed on attempt 2, at `ff34140`:
- `check-item total: 49s, 7 stages, 0 failed; slowest: check-all 40s, conformance 5s, demos 2s`;
- 872 passed, 0 failed, 13 ignored;
- conformance: 46 examples, 0 facts differ;
- Appendices A and B current, and the register's tests OK.

The 20-minute box was met on every step. Step times by the clock:

| Step | Time | Minutes |
| --- | --- | --- |
| 1 | 07:38–07:41 | 3 |
| 2 | 07:42–07:47 | 5 |
| 3 | 07:47–07:51 | 4 |
| 4 | 07:51–07:53 | 2 |
| 5 | 07:53–08:05 | 12, the key included |

**Step 1, the mount (`6b26461`).** `examples/drive-mount.cad` is drawn in the lathe's frame:
- a foot plate on the bed's left end, with four M12 bolts (Ø13) on 80 × 32 about the end's centre;
- a base;
- the motor plate, x −72 to −60, whose outer face takes the motor's flange (four M10, Ø11, on a Ø100 pitch circle), with the shaft's hole through its middle (y 120, z 120).

Volume by hand equals the kernel: 566400 − 8280π = 540387.6128 mm³. `foot`, `bolts`, `motor-seat` and `motor-bolts` all resolve. The bed grows `left-end` and `motor-mount-bolts`, four M12 holes tapped 25 deep (rule 3, with its reason in a comment). The belt-tension slots are the clamped state's, as the tool post's T-slot is (cad-core-013 ruling 2), so the face and the bolts make a fixed joint. **How the slot reads:** as the clamped joint, not as a freedom. Its travel is not modelled (finding F6).

**Step 2, the pulleys and the key (`fe55d9d`).**
- **`drive-pulley.cad`:** turned, drawn along the axis where it stands.
  - The hub covers the whole drive journal and its keyway (x −58 to −28, Ø50). The rim is Ø136, x −58 to −44.
  - The bore is Ø30 H7, with a keyway 8 wide.
  - The V-groove is 12 wide at the rim, 4 at its floor and 8 deep. Its mid-plane is at x −51, and its floor is Ø120.
- **`motor-pulley.cad`:** the same groove, mid-plane at x −51, floor Ø60, bore Ø14 H7.
- **The groove interface: "as the lexicon allows".** `expose` takes faces, not a datum plane, so the groove's mid-plane cannot be offered directly (tested: `expected Faces, found Plane`). Each pulley is therefore dished. A web joins hub and rim, and the web's face lies in the groove's mid-plane: the spindle pulley's faces the tail (normal −x), the motor pulley's faces the bed (+x). That face is `groove :kind face`. The two face each other in one plane, which is exactly what a verified face-on-face mate checks.
- **The pitch circles:** each floor is offered as `pitch :kind journal :nominal Ø120 mm` (Ø60 on the motor's), checked against the geometry.
- **`drive-key.cad`:** 8 × 7 × 20, offering `seat`, `side`, `end` and `drive-side`.
- Volumes by hand equal the kernel for all three.

**Step 3, the motor (`c759e11`).**
- **The STEP:** `examples/motor.step` is made by a test fixture, not a part. The `MOTOR` source in `lathe_assembly.rs`, `the_placeholder_motor_is_the_fixtures`, builds and exports it, and checks that the committed file imports to the same solid; `CAD_WRITE_MOTOR=1` rewrites it. The placeholder is:
  - a body Ø80 × 120;
  - a flange Ø120 × 12 with four M10 holes (Ø8.5) on Ø100;
  - a shaft Ø14 × 30 with a key 5 wide standing 2 above it.
- **The adoption:** `examples/motor.cad` imports it and adopts, by the geometric selectors only:
  - `shaft`, by `Ø14 mm of-diameter`, exposed as a journal k6;
  - `flange`, by `planes largest`;
  - `flange-bolts`, by `Ø8.5 mm of-diameter`;
  - `key`, by `planes motor.shaft nearest`.
- **The key's side:** a key's two sides are mirror images, which no selector tells apart on a body with no history (F5). So the key stands 1 off the shaft's centre line, and its side nearer the shaft is adopted (+y at y 1.5). The motor pulley's keyway moves to match.

**Step 4, the drive (`24c74c8`).** `examples/drive.cad`:
- **Mates:** the mount is grounded. The motor's flange sits on the plate and is bolted to it (face and bolt circle: fixed). The motor pulley is pressed on the shaft (Ø14 H7/k6, a transition fit) and keyed to the motor's key, pressed with a face along the axis: fixed by the existing key row.
- **Result:** mobility 0, every mate solved, nothing interferes. The bill, three balloons and the DXF are produced.
- **Exposed:** `mount-foot`, `mount-bolts`, `motor-groove` and `shaft`.

**Step 5, the lathe (`68c1525`, `e1acf05`).**
- **Placement:** `tbd drive` is replaced by `part "drive.cad"`. drive-1 is fixed to the bed's end (`drive-on-the-end`, `drive-bolted`). drive-pulley-1 is pressed on `headstock-1.drive-end` (`driven`).
- **The key:** key-1 is seated in the spindle's keyway by three faces (`key-seated`, `key-sided`, `key-home`). The pulley's keyway bears on its other side (`keyed`, verified).
- **The belt (`belted`):** a face-on-face of the two grooves, verified, not solved.
- **Rule-3 growth:** the spindle offers `keyway-floor`, `keyway-side` and `keyway-end`, and the headstock offers them outward as `key-floor`, `key-side` and `key-end`.
- **A joint-reader row (allowed by the entry ruling):** three face-on-face mates on one pair whose normals span space make a fixed joint, a block in a corner. The solver places it from the first two and takes up their slide with the third. It refuses a third face along that line, or one at another angle. The mate-table test went red first (three faces were Over(9)).
- **The bed's end, a finding:** the bed's end is one face from the feet to the seat, so its holes are centred at z 80, not 70. The mount's foot rises 10 to meet them (F1), and the drive then stands where it is drawn, at (0, 0, 0).

### The belt check

| | spindle's pulley (in the lathe, from headstock-1) | motor's pulley (in drive-1, from the bed) |
| --- | --- | --- |
| groove face | x −51, normal −x | x −51, normal +x |
| pitch circle (the floor) | Ø120 | Ø60 |
| axis | y 120, z 270 | y 120, z 120 |

`belted` reads **consistent**: one plane, facing each other, 0.000 mm apart. Derived from the parts' own numbers:
- **Centre distance:** 150.
- **Ratio:** 60 / 120 = 0.5, so the spindle turns half a turn for each turn of drive-1's shaft.
- **Belt pitch length:** 2C + π(D + d)/2 + (D − d)²/4C = 300 + 90π + 6 = 588.74 mm.

The report line `spindle-1 about x by 0.5 per turn of drive-1's shaft` is **not produced**. A face carries no pitch diameter: `:nominal` and `:pcd` on a `face` are refused, which I tested. That is proposal P1. I stopped that part and continued with the rest (standing ruling 2).

### The lathe's full mobility report

The lathe's own report (at `ff34140`): mobility **2**, pending 0, no `tbd`.

| instance | dof | freedoms |
| --- | --- | --- |
| bed-1 | 0 | (grounded) |
| headstock-1 | 0 | |
| tailstock-1 | 1 | along x |
| carriage-1 | 1 | along x |
| feed-1 | 0 | |
| drive-1 | 0 | |
| drive-pulley-1 | 0 | |
| key-1 | 0 | |

Each sub-assembly's own report:
- **headstock:** `spindle-1 about x`.
- **tailstock:** `quill-1 along x`, `screw-1 about y`.
- **carriage:** `cross-slide-1 along y`.
- **feed:** `screw-1 about x`, `nut-1 along x by 4 mm per turn about x`.
- **drive:** 0.

**Real, missing mate, or missing word**, against the dispatch's list of the machine's freedoms:

| freedom | where it stands | reading |
| --- | --- | --- |
| tailstock slide | `tailstock-1 along x` (lathe) | real |
| carriage slide | `carriage-1 along x` (lathe) | real |
| spindle rotation | `spindle-1 about x` (headstock's report) | real; not named at the lathe's level (T6.5) |
| quill slide | `quill-1 along x` (tailstock's report) | real |
| tailstock clamp screw | `screw-1 about y` (tailstock's report) | real, accepted at T6.2 |
| cross-slide | `cross-slide-1 along y` (carriage's report) | real |
| leadscrew turn, carriage travel coupled | the feed's report | real; the coupling through the loop at the lathe's level is T6.5 (cad-core-014 OQ1) |
| motor shaft rotation, coupled by the belt | **absent** | a **missing word** (P1: the ratio) and a **missing part split** (F10: the imported motor is one body, so its rotor cannot turn) |

There is no unexpected freedom. **Interference:** none, over every pair (asserted in the lathe's tests).

### Rule-2 proposals (none added; the lexicon is 80; no `.dsl` changed)

- **P1: a groove's pitch circle on a face.** Admit `(pcd diameter)` on `expose :kind face`.
  - Gloss: "a groove offered as the face in its mid-plane, its pitch circle :pcd".
  - Example: `recessed.web face-of expose :kind face :pcd Ø120 mm :as groove`.
  - With it, a row for the joint reader: a face-on-face mate between two faces that carry pitch circles, closing a loop, is a belt. It removes no freedom; it is verified coplanar and couples the two turns by the ratio of the pitch circles. The report names `spindle-1 about x by 0.5 per turn of drive-1's shaft`.
  - The `pitch` journals offered now would then be redundant.
- **P2: `expose` takes a datum plane.** Add `[(site plane)]` to `:also-inputs`.
  - Example: `grooved.1 face-of grooved.3 face-of mid-plane expose :kind face :as groove`.
  - This offers the groove's mid-plane itself, so a pulley need not be dished to have a face lying in it.
- **P3 (not a word): a motor's rotor.** A supplier's motor is one body, so its shaft's turn (the drive's real freedom) cannot be a joint. Ruling asked: split the import (adopt the rotor as a second body), or a Law 8 row "an imported body is one rigid part".

### T6.6 findings (worked around here, not closed)

- **F1:** A face sketch on a face merged from several fused pads (the bed's end: feet, base, rails and seat, z 0 to 160) is framed on the merged face's centre, not the pad's. The bed's own comment had it at z 70; it is z 80.
- **F2:** A face sketch's frame puts its first axis along the face's longer side, with the sign unstated. Every pattern here is symmetric so that it does not matter; a square face's frame is undetermined.
- **F3:** A `through` pocket cuts every solid in its way: the foot's holes drilled the motor plate as well. `to-depth` was used.
- **F4:** Coplanar faces of fused pads merge. The base's end merged with the plate's outer face, and `plate left-of` was Lost; the base was shortened.
- **F5:** A mirror pair of faces on an imported body (a key's sides) cannot be adopted one apart from the other. The key was set off-centre so `nearest` tells them apart.
- **F6:** A slot cannot be offered as a bolt layout, which needs round hole walls, so the tension slots are not cut. The clamped state is modelled.
- **F7:** `pressed`, and pressed with a key face, does not locate along the axis. The position along the axis is the part's frame, so the pulleys are drawn where they stand.
- **F8:** A part wholly inside another (the key in the hub) has no visible edge, so it cannot be ballooned. The bill lists it.
- **F9:** The tests' scratch projects copied `.cad` files only, and an import needs its `.step`. Fixed in the five helpers.
- **F10:** The imported motor is one body (P3).

## Files

**New examples:**
- `drive-mount.cad`
- `drive-pulley.cad`
- `motor-pulley.cad`
- `drive-key.cad`
- `motor.cad`
- `motor.step`
- `drive.cad`

**Edited examples:**
- `bed.cad` (`left-end`, `motor-mount-bolts`)
- `spindle.cad` (`keyway-floor`, `keyway-side`, `keyway-end`)
- `headstock.cad` (`key-floor`, `key-side`, `key-end`)
- `lathe.cad`

**Code:** `crates/cad-board/src/solve.rs` (the corner row, `pub(crate)`; no public surface moved).

**Tests:** `crates/cad-engine/tests/{lathe_assembly,bed,assembly_drawing,bom,headstock_mated,outline,carriage,sub_assemblies,headstock_layout,pair}.rs` and `impact.toml`.

**Other:** `conformance/1.1.4.facts`, `demos/{lathe,headstock}/README.md`, and this receipt.

**Budgets, line by line:** every line unchanged:

| Crate | Budget |
| --- | --- |
| board-core | 167 |
| cad-board | 322 |
| cad-engine | 63 |
| cad-freecad | 18 |
| cad-fusion | 14 |
| cad-inspect | 3 |
| cad-lower | 7 |
| cad-mcp | 12 |
| cad-vocab | 79 |

The ratchet is green. Lexicon 80. Fusion untouched.

## Tests

check-item on attempt 2: 872 passed, 0 failed, 13 ignored, one run in test-release. That is 866 + 6:
- `the_drive_mount_is_a_foot_a_base_and_a_motor_plate`
- `the_pulleys_share_a_groove_and_face_each_other_in_its_plane`
- `the_key_is_a_part_with_three_seating_faces_and_a_driving_side`
- `the_placeholder_motor_is_the_fixtures`
- `the_motor_is_imported_and_its_faces_adopted`
- `the_drive_is_the_motor_clamped_on_its_mount_with_its_pulley_keyed`

Each was red before its example existed. cad-board's mate-table test gained the corner row's cases, red first.

None was removed. One was renamed: `the_lathe_checks_clean_but_for_its_tbd_drive` became `the_lathe_checks_clean_with_no_tbd_left`. The tests that prove what a `tbd` does on the lathe's drawing still prove it, on the lathe as it was with the drive a `tbd`:
- in `assembly_drawing.rs`: the balloon on a nothing-drawn instance, and the view over the title block;
- in `headstock_mated.rs`: the wrong nominal, C0067.

They do this through `with_tbd_drive`, kept in each file: a shared helper would be dead code in the other test binaries.

**Conformance moves** (`9271fb4` → `ff34140`; 40 → 46 examples; only new examples and rule-3 growths moved):

| Example | New | Changed | Gone | Why |
| --- | --- | --- | --- | --- |
| drive-mount | 110 | — | — | new |
| drive-pulley | 95 | — | — | new |
| motor-pulley | 95 | — | — | new |
| drive-key | 35 | — | — | new |
| motor | 32 | — | — | new |
| drive | 219 | — | — | new |
| bed | 17 | 20 | — | rule 3: four end holes (volume −2601π, faces renumbered) |
| spindle | 3 | 1 | — | rule 3: the keyway's three interfaces (liveness) |
| headstock | 3 | 1 | — | rule 3: the same, offered outward |
| spindle-in-shell | — | 1 | — | the spindle's liveness |
| lathe | 135 | 24 | 3 | the drive designed (Partial → Built; the tbd's three facts gone) |

## Deviations (with reasons)

1. **Step 5 is two commits (`68c1525`, `e1acf05`), and a seventh commit (`ff34140`) fixed the demos.** The lathe was green with the drive in and the belt verified, and the key needed solver code, so I committed what was green before starting the key (the box rule, cad-core-013). check-item attempt 1 found the demos' READMEs stating the `tbd` facts.
2. **check-item ran twice.** Attempt 1 was red at `demos` (lathe: status partial, pulley pending, liveness 57; headstock: liveness 92), and the rest was green. After the fix, attempt 2 was green.
3. **The groove is offered as a face that lies in its mid-plane** (a dished pulley's web), not as the mid-plane itself: `expose` takes no plane (P2).
4. **The belt ratio is not in the report** (P1). It is stated here from the checked pitch journals, 0.5.
5. **The motor's key stands 1 off centre** so that its sides can be adopted apart (F5). The motor pulley's keyway matches, re-cut in step 3 (its 8 facts moved).
6. **The tension slots are not cut** (F6): the clamped state, as ruled for the tool post.
7. **The mount's foot moved 10 up in step 5** to meet the bed's holes (F1). Its comment and the bed's are corrected.
8. **The new tests are in existing files** (`lathe_assembly.rs`, `bed.rs`). A new test file would need the rule-7 test-crate `#![allow]` header, and the prompt says no `#[allow]`.
9. **A joint-reader row was added** (three faces, fixed), allowed by the entry ruling. It is `pub(crate)`, so no public surface moved.
10. **Outside the gate, I built single designs with a scratch runner** (`target/scratch-015`, outside the workspace) while designing. These were not test runs; it is removed (see Cleanup).

## Open questions

1. **P1:** `:pcd` on a `face` interface, and the belt row that names the ratio in the report?
2. **P2:** `expose` taking a datum plane?
3. **P3:** a supplier motor's rotor, split from its import, or a Law 8 row?
4. **The spindle's key:** the dispatch says "the key as a part", and here it is one, seated by a new corner row. Alternatively, should a key be one with the shaft (as the motor's is, its STEP fused), with `pressed` plus the existing key row?
5. **F7:** should `pressed` locate along the axis by a shoulder the prompt names, or is "drawn where it stands" the rule?

## Cleanup

- Removed `target/scratch-015`, my scratch runner's build and outputs, and `/tmp/cad-core-015`, my scratch designs, logs and the runner's source.
- `target/` is kept: over 200 GB free.
- No databases touched.
- Nothing outside this repository was touched.
