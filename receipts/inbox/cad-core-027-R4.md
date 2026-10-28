## ID

cad-core-027-R4 — **T7.3, the "go" of "Rulings on cad-core-027-R3"** (EOP-DISPATCH-CAD-T7 v0.1, the T7.3 row, steps 3–6).
- Branch `main`, from `3a8068d`. Not pushed, signed or tagged. Fusion is parked.
- **All six steps of T7.3 have landed: step 3 (`density`), 4 (the CoG sweep), 5 (the carrier traced and fixed; `polar :from`; the C0047 message), 6 (the sheets and the GAs). No step reached its 20-minute box. T7.3 closes on this receipt.**
- The lexicon is **84**: `density` landed with its op. Three existing words gained a slot (deviations 1, 3).
- check-item: **green on its first run, 75 s.** Conformance: 0 facts differ in T6 (48 examples) and in the toolroom (24).

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 3 entry | `bf75190` | `tcp-gauge-length` 220 mm and `qsm-tcp-offset` −220 mm moved from `lacking.cad` into `brief.cad` as `;; tbd A15` (OQ1 ruled). The brief test names them. | `the_briefs_figures_are_in_brief_cad_alone` extended. |
| 3 | `de11b1d` | **`density`**, one commit with its op: `7850 kg/m3 density`, a part's nominal. New unit `kg/m3` (`Unit::Density`, `Ty::Density`). On `adopt`, one optional named value `:density` for an imported body, which has no history to say it. **The kernel reports each solid's volume and centre** (`body.coms`; the script only transports, Law 3: the weighting is in Rust). The engine takes mass = volume × density and the volume-weighted centre (`Outcome::mass`, `MassFacts`, `PartFacts::mass`). **An assembly stands each made instance's part mass where its link puts it** (turn about axis, then offset) and sums, the centre mass-weighted (`AssemblyFacts::mass`). A made instance whose part states no density is left out and named (`massless`): Law 12, no guessed figure. Facts: `body.mass`, `instance.<i>.mass`, `mass`, `mass.left-out`. | `mass.rs`: red with "no method `mass`" (shown after the fact, by stashing the source; deviation 5), then green: a 10×20×30 bar at 7850 is 0.0471 kg at (5, 10, 15); two bars sum to 0.0942 kg at (55, 10, 15); the bare bar is named; `adopt :density` takes volume × 2700. |
| 4 | `70a6587` | **The CoG sweep, a check, no word.** `huron-output-1 place :travel tilt-radial tilt-axial` states the tilt's principal positions (0° radial, 90° axial; `place`'s `:at` is optional, deviation 1). The build's existing travel sweep (`Board::swept`, the board rebuilt at each end) now also reads **what the freedom carries** (the instance and each beyond it in the mate tree): its mass and centre of gravity, and how far that stands inside **the support polygon**, the hull seen from above (`support.rs`) of the faces the parent is clamped to another by. `TravelFacts` gains `carried`, `carried_massless`, `support_margin`, `support`. Densities (`steel-density` 7800 kg/m3, `lacking.cad`, `;; tbd`): carrier body, its motor (adopted), the cassette, the output body. | `the_carried_centre_of_gravity_is_swept_over_the_tilts_travel_against_the_clamped_faces` (no travel on the tilt before); hull and margin unit tests in `support.rs`. |
| 5 | `d88210a` | **(a) The carrier traced and fixed.** carrier-1 / qsm-1 (10 756.3187 mm³) is the **Ø120 motor on the boss, 110 from the receiver's axis, against the cassette's Ø110 body, 5 mm into each other over about 99 mm** (the lens of two circles, 108.7 mm²). The boss is at **135** now, the plate **295** wide, the four motor holes with it: the pair is 0.0000 and does not interfere. **(b) `polar :from <angle>`**: in a sketch the set of circles is turned that far round the origin from where its element is drawn, the element with it. Refused for a feature pattern, for arcs and for rows. **(c) the C0047 message says how far a ring is off its pitch circle** (P4). | `the_cassette_in_the_powered_carrier_does_not_interfere_with_it` (red: 10 756.3187); `polar_from.rs` (red: `:from` unknown; the message hiding the error). |
| 6 | `6969ce5` | **The sheets**: TL-HB-001 the Huron base, TL-HO-001 the output body (each front, top, right at 1:2); TL-PC-001 the powered carrier (skeleton dropped, revision A, bill, a balloon on body and motor, the parts list); each rendered by `cad-mcp render` to `sheets/` (SVG and PDF) and looked at, inside its frame. **The GA per mode: three, not four** (below). | `the_huron_parts_have_their_sheets_and_the_ga_is_one_sheet_per_mode` (no red first; deviation 5). |
| Fix | `4623ba3` | `mass.left-out` is written only beside a mass: the first record put nine T6 lines in `1.1.4.facts` for assemblies that state no density. | Re-record: T6 unchanged. |
| Record | `f8e6f65` | Conformance re-recorded: T6 none; toolroom by step (below). | — |

## The words as landed

- **`density`**: feature pack, `:inputs [(rho density)]`, `:op density`, `:example "7850 kg/m3 density"`. Freedoms: none; it makes nothing on the board. Recorded in `examples/toolroom-lathe/PROPOSED-density.dsl`, marked landed.
- **New unit `kg/m3`** (`Unit::Density`, `Ty::Density`): the literal carries its unit; the reader's bad-unit message now says "units are mm, deg and kg/m3". `Ty::Density` is a new variant of a public enum (the baselines changed).
- **`adopt`**: `:optional [(density density)]`. **`polar`**: `:optional [(count count) (from angle)]`. **`place`**: `:at` moved from required to optional.

## Mass, CoG and the sweep: the numbers

At the ruled figures and the guessed 7800 kg/m3. From `conformance/1.1.4.toolroom.facts`.

| Fact | Value |
|---|---|
| carrier-body | 10.577069 kg at (58.83, −0.02, 16.31) in its own frame |
| carrier-motor (adopted STEP) | 5.731609 kg |
| huron-output | 9.249792 kg |
| qsm-cassette | 12.048227 kg |
| powered-carrier (the two summed through its instances) | 16.308678 kg at (85.60, −0.02, 45.78) |
| **carried by the tilt, made file** (output, carrier, cassette) | **37.606697 kg** |
| centre at 0° (radial) | (837.1219, 0.0213, 489.9931) |
| centre at 90° (axial) | (799.9931, 0.0213, 452.8781) |
| distance of the centre from the tilt axis | 37.1219 mm at both positions |
| support polygon | the base's 80 × 90 footprint on footprint 2: x 760–840, y 75–165 |
| **margin** | **−74.9787 mm: the centre is 74.98 mm outside the polygon, in −y, at both positions** |

- **The tilt is about y, so it cannot move the centre's y.** The carried mass stands in front of the base: the carrier and cassette hang toward −y (the cassette to y −150), the base's footprint starts at y 75. §5.9.2 asks the centre "inside the support polygon in every principal working position"; the design at these figures fails it by 75 mm at both. A design fact for the owner. No figure changed.
- **At 90° the carrier swings into the table.** The record's `travel.huron-output-1.90` interferes: cross-slide/carrier, table/carrier, flush-plate/carrier, besides the Radford holder / Huron base overlap (24 000 mm³, the cheek overhang, carried since R2) at both ends. The 0° end is clear of the carrier.
- **The structure file** (carrier and cassette are tbd envelopes there) carries only the output body: 9.25 kg. Its facts say so (`mass.left-out` names the made instances without density).

## `polar :from` and C0047 (P4)

- Before: a 45° bolt circle was drawn with 7-figure literals (`42.4264069 mm 42.4264069 mm`); a 4-figure literal was refused C0047 as "declares on a Ø120 pitch circle, and what it resolved to is on a Ø120 pitch circle".
- Now: the first hole is drawn on the axis (`60 mm 0 mm`), `hole 4 off polar :about z :from 45 deg` turns the set (the first included), and the interface's `:at 45 deg` holds exactly.
- The message for the same 4-figure ring: "…is on a Ø120 pitch circle, **its radius −0.00000972 mm from the declared Ø120's**". A ring not on one circle names the radii it spans.
- I did **not** rewrite the existing part files that carry 7-figure literals (huron, carrier, cassette): a T7.4 candidate.

## The sheets and the GA count

- **Three GAs, not four.** The prompt's four are huron/direct-mount × single/two-plane. Direct-mount has no articulation for a second plane to be, so there are three modes: Huron (single tilt), two-plane Huron, direct-mount. Each has a GA and a bill (`ga-huron`, `ga-two-plane` (new), `ga-direct-mount`; `ga-bill-…` the same). Proposed: keep three.
- The two-plane title ran out of the title block's cell ("…two-plane Huron mod" into "Created by"); shortened to "two-plane mode".
- The GA's balloons crowd where instances share a centroid in the front view: the balloon Law 8 row, T7.5. Looked at; not fixed.

## Files

- `crates/cad-vocab/src/`: `types.rs` (unit, type), `reader.rs`, `check.rs` (`Op::Density`, `Report::density`), `lexicon.rs`, `pack.rs`, `pack/{feature.dsl, feature.rs, assembly.dsl, assembly.rs, import.rs, reference.dsl, sketch.rs}`; tests `mates.rs`, `parts.rs`, `walk/mod.rs`.
- `crates/cad-board/src/`: `assembly.rs` (`MassFacts`, `PartFacts::mass`), `lib.rs`, `bom.rs`, `solve.rs`, `interface.rs` (the message).
- `crates/cad-engine/src/`: `assembly.rs` (stood, summed, support polygon, carried), `build.rs` (`body.coms`), `conformance.rs`, `outcome.rs`, `parts.rs`, `support.rs` (new), `lib.rs`; tests `mass.rs`, `polar_from.rs` (new), `toolroom.rs`, `interfaces.rs`, `impact.toml`.
- `crates/cad-freecad/src/emit.rs` and its golden `tests/golden/plate.py`; `tests/properties.rs` (its copy of the report prelude). `crates/cad-mcp/tests/stdio.rs` (84 words; 85 with a file's definitions).
- `examples/toolroom-lathe/`: `brief.cad` (the two A15 lets, the ruled move), `lacking.cad` (`steel-density`), `carrier-body.cad`, `carrier-motor.cad`, `qsm-cassette.cad`, `huron-output.cad`, `huron-base.cad`, `powered-carrier.cad`, `toolroom-lathe.cad`, `toolroom-lathe-made.cad`, `PROPOSED-density.dsl`, `sheets/*`.
- `docs/eop/EOP-VS-…md`: Appendix F regenerated by the script (84 words), as at each word.
- `public-api/*`: baselines; budgets cad-engine 64 → 65 (`Outcome::mass`), cad-vocab 82 → 83 (`Report::density`), cad-board 343 (a `*Facts` record only).
- `conformance/1.1.4.toolroom.facts`.

## Tests

- New: `mass.rs` (3), `polar_from.rs` (2), `support.rs` (2 units), and in `toolroom.rs` the CoG sweep, the cassette in the carrier, the sheets and GAs. Two tests that pinned the old C0047 text are updated (`cad-board`'s `a_pitch_circle…`, `interfaces.rs`).
- check-step runs, step by step (s): step 3 failed twice (the emitter's golden file; then my `for` in the script against the property test's rule that the script branches only in its prelude), then green in 88; step 4 green in 474 (the emitter had changed); step 5 failed three times (an old test pinning the message, twice; then the step-4 numbers moving with the carrier fix), then green in 81; step 6 green in 20; the fix commit green in 75. Entry 9.
- check-item: green, 75 s, first run.

## Exit facts of standing ruling 5

- **Packs:** `git diff c123b0c -- 'crates/cad-vocab/src/pack/*.dsl'` adds two entries, `frame-at` (R3) and `density`; and three slots on existing words: `place` `:at` required → optional, `adopt` `:density` (new optional), `polar` `:from` (new optional). Each with its op or reading in the same commit.
- **T6 `.cad` files:** none edited (`git diff c123b0c -- 'examples/*.cad'` is empty).
- **T6 facts:** none moved this round, none in R3; the 14 digests of R2 (step 0e) are the item's only T6 movement.
- **Toolroom facts this round:**
  - step 3: `body.mass`, `instance.<i>.mass`, `mass`, `mass.left-out` on carrier-body, carrier-motor, huron-output, qsm-cassette, powered-carrier, toolroom-lathe (and its variants) and the made file;
  - step 4: `travel.<i>.<at>.cog` (the tilt's two ends in the made file; Z1's in the structure);
  - step 5: the made file's carrier (volume 1 970 856 → 2 090 856, box to x 995) and `interference.carrier-1.qsm-1` 10 756.3187 → 0.0000; the `Document.xml` digests of the carrier and the two-plane variant.

## Rows, checks and Law 8

- **Proposed retired (V&S, owner's file, not edited):**
  - "Mass and centre of mass; CoG inside a support polygon over a sweep of freedoms" (V&S line 569): `mass.rs` and the CoG sweep test;
  - "A bolt circle whose first hole is off the x axis; the C0047 message hides the radius error (P4)" (line 553): `polar_from.rs`;
  - from R3, still proposed: "a named frame on an assembly".
- **No new check code.** The CoG-in-polygon is a fact (the margin, signed), not a refusal: what the owner rules it should be is OQ3.

## Brief figures this item lacked (`lacking.cad`, `;; tbd`)

- `steel-density` 7800 kg/m3: the GA notes' 7.8 g/cm3, taken for the carried parts. The brief states no density for any part.
- Not figures but guesses in the design, for the owner: the carrier's boss at 135 (it was 110, mine), the plate 295, the sweep's two ends 0° and 90° from `tilt-radial`/`tilt-axial` (brief.cad, `;; tbd A9, A10`).

## Deviations (with reasons)

1. **`place`'s `:at` is optional** (an existing word's signature relaxed). The only place a freedom's range can be stated is `place :travel`; a mated instance is refused a hand placement (C0072), so the tilt's `:travel` needed `place` without `:at`. With neither `:at` nor `:travel` the word is refused as before (`:at` missing). Ruling asked (OQ2).
2. **The emitter changed** (`body.coms`): the kernel report gained one line, so the golden `plate.py` and the property test's copy of the report prelude changed, and every kernel-backed check-step ran 7–8 minutes (steps 3 and 4). Reviewed diff: one added line.
3. **The word `density` brought a unit and a type, and two existing words gained slots.** The prompt's list names `density` and "imported bodies take one at adopt"; `polar :from` is the audit's. The unit `kg/m3` is the cost of "literals carry units".
4. **The support polygon is my reading**: "the faces the freedom's parent is clamped to another by" = the parent's face interfaces mated to an instance it is also bolted to (a bolt pattern or circle between the same two), leaving out the articulation's own mates. In the made file it is the base's seat on the flush plate. The sweep runs for every `:travel`, Z1's too, where "carried" and "polygon" read as facts of the saddle's chain (in the structure: the output body only).
5. **Red-first, not shown for two:** `mass.rs` was written after the code (red shown after the fact by stashing the source: the compile error "no method `mass`"); the step 6 test passed at once (the sheets were rendered first; the two-plane GA files and the carrier's balloons were what was missing).
6. **Step 5's "powered carrier made with receiver taper and motor boss"** was already made at T7.0a/T7.1 (the taper, the boss, the motor placeholder). The work was the interference: a design change to my own file (boss 110 → 135, plate 270 → 295). 125 was tried first: tangent to the Huron bolt circle's hole, and the topology went odd (C0047 on both bolt circles).
7. **One extra commit** (`4623ba3`): the first record showed nine T6 `mass.left-out` lines; the writer was fixed before the record that stands.

## Findings (a finding does not change the plan)

1. **The CoG is 75 mm outside the support polygon at both principal positions**, and the tilt cannot move it: it turns about y. The carried mass is the whole of the front (−y) side.
2. **The 90° end interferes with the table, the flush plate and the cross-slide.** The carrier's envelope swings into them: the Huron articulation's axial position is not clear at the ruled figures.
3. **Seven-figure literals** (`42.4264069`) are in the Huron base, output, swivel, carrier body and cassette; `polar :from` makes them unnecessary.
4. **The title block's cell** takes about 34 characters.
5. **A compound has no `CenterOfMass`** in FreeCAD 1.1.4: the kernel reports each solid's, and Rust weights them.

## Open questions

1. **OQ1: `steel-density` 7800 kg/m3** (the GA notes' 7.8 g/cm3): rule it, or move it into the brief with each part's material.
2. **OQ2: `place`'s `:at` optional** (deviation 1), or a different place for a freedom's range?
3. **OQ3: the CoG-in-polygon check.** The margin is a fact (−74.98 mm). Should a negative margin refuse, warn or stand as a fact? And is the polygon the clamped footprint (deviation 4), or the hull of every clamped face of the machine?
4. **OQ4: the design fact itself.** The carried mass 75 mm in front of the base, and the 90° end into the table: which figures give (the carrier's orientation A9/A10, the footprint A14, the pitch A5)?
5. **OQ5: three GAs** (above): as proposed?
6. **OQ6: go for T7.4.**

## T7.4 entry list

- The cassettes on the common holder, with their TCP frames: each owns its `frame-at` against the same `tcp`, as `qsm-tcp` does now.
- The gear row (nine ratios as meshing pairs, the selectors prismatic, the ER25 spindle).
- The belt sets as variants.
- The rear carriage Z2 and its two cassettes.
- The densities of the cassettes' parts, and the rear carriage's, so the sweep sees the whole machine's mass.
- The seven-figure bolt-circle literals to `polar :from`, with the part files' facts re-recorded.
- Carried: the refuse-or-warn row for a section ending on a face (the dispatch's "T7.3's to propose"). Retired this round: `polar :from` and the C0047 message.

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 60 |
| conformance | 11 |
| demos | 2 |
| substrate-map | 1 |
| euler-catalogue | 0 |
| lexicon-appendix | 1 |
| owner-text | 0 |
| register-test | 0 |
| **total** | **75** |

The boxes (my working time, gates apart): step 3 about 10 minutes, step 4 about 12, step 5 about 14, step 6 about 7. check-step total: 9 + 88 + 474 + 81 + 20 + 75 s green, and the failed runs above.

## Cleanup

Removed my scratch: `/tmp/r4-*` (logs, the `r4-sheets` previews), the probe test files. `target/` is kept: 561 GB free. No fuzz runs, no databases, no worktrees.
