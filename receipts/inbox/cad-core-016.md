## ID

cad-core-016, answering the T6.5 prompt: dispatch `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, row T6.5 (the lathe,
complete), read with its entry rulings, the rulings on cad-core-014 (halt and resumed) and cad-core-015, and standing
rulings 1–6. Also read: V&S "Joints by mate pair" (the belt row and the one-body import rule, `68aaa7e`),
`examples/lathe.cad` and its sub-assemblies. Base: main at `68aaa7e`. Nothing pushed, signed or tagged.

## Done

Nine commits, each check-step green before it:

| Commit | Step | Time by the clock |
| --- | --- | --- |
| `9c9a451` | 1, the belt row and the report nested | 08:35–08:53 |
| `701b05f` | 2, the motor's rotor | 08:53–08:59 |
| `8ccd2ab` | 3, reports across loops | 08:59–09:05 |
| `fb040c6` | 4, standing ruling 4 in one test | 09:05–09:07 |
| `7b4c4fc` | 5, the sweep | 09:07–10:29 (overran: deviation 6) |
| `c5a18f3` | 6, the sheet set and the demos | 10:29–10:33 |
| `4890446` | 7, the volume run, conformance, the register | 10:33–(after the conformance and register runs) |
| `73a01e3` | the demos' index order, found by check-item | — |

check-item passed on attempt 2, at `73a01e3`:
- `check-item total: 54s, 7 stages, 0 failed; slowest: check-all 44s, conformance 6s, substrate-map 2s`;
- 882 passed, 0 failed, 13 ignored;
- conformance: 48 examples, 0 facts differ;
- demos green; Appendices A and B current; the register's tests OK.

Attempt 1 was red in one place: cad-mcp's `the_demos_are_the_indexs_links_in_order` still pinned the old index order
after step 6 put the lathe first (fixed in `73a01e3`). No check-exit was run.

### Step by step

**Step 1, the belt row (`9c9a451`).**
- The checker admits `:pcd` on `expose :kind face`, the owner's `interface.dsl` note: a groove's pitch circle, kept
  as `Layout::Pitch`. On any other kind but a bolt circle `:pcd` is still refused, and so is one of no size.
- A face-on-face mate between two such faces is a belt (`Mate::belt`). The ratio is the second end's pitch circle over
  the first's: the first end turns by it per turn of the second.
- A belt is on no pair's joint. It removes no freedom and never places; it closes a loop and is verified where the two
  stand (coplanar, facing).
- The pulleys' `pitch` journals are retired. The grooves carry `:pcd Ø120 mm` and `:pcd Ø60 mm`.
- The report is nested through the sub-assemblies (`Board::freedom_report`). Each sub-assembly's facts now carry its
  own report lines and, for each interface it exposes, the body inside that interface rides on (`Board::rides`). So
  what the lathe mates to `headstock-1.drive-end` is mated to `headstock-1's spindle-1`, and the belt drives that
  spindle.
- Red first: `crates/cad-vocab/tests/belts.rs` (`:pcd` on a face refused at `68aaa7e`), and the board's belt test in
  `solve.rs`.

**Step 2, the motor's rotor (`701b05f`).**
- The fixture makes two bodies, each a STEP of its own:
  - the stator: body, flange, its four M10 holes, and the rotor's bore Ø12 × 12;
  - the rotor: a journal Ø12 in that bore, a collar Ø20 × 2 on the flange's face, and the shaft Ø14 with its key, 1
    off centre as before.
- `motor.cad` is now the motor as a sub-assembly of the two adopted parts, `motor-stator` and `motor-rotor`. The
  stator is its ground. The rotor's journal runs in its bore (H7/g6, a clearance fit) with the collar on the flange's
  face: revolute, `rotor-1 about x`.
- The Law 8 row, stated in `motor-stator.cad` and `motor.cad`: an imported body is one rigid part, so a motor whose
  rotor turns comes as two bodies.
- The drive's nested report is `motor-1's rotor-1 about x`. The lathe's belt line is driven from it.
- A deviation from the prompt's letter: two STEP files, not one with two bodies (deviation 2, proposal P1).

**Step 3, reports across loops (`8ccd2ab`).**
- Where a loop's mates fix two bodies together (the feed's half-nut bolted to the carriage), they are one body in the
  report: one line, the shallower's, counted once.
- Where the deeper body travels by a lead against its screw, the line is the screw's turn carried through the loop:
  `carriage-1 along x, by 4 mm per turn of feed-1's screw-1 about x`. It counts 0; the screw's line counts it
  (cad-core-014 ruling 1). The spindle is named at the lathe's level, `headstock-1's spindle-1 about x`.
- A further fastening on a pair already fixed is admitted and verified, never placed by (cad-core-014 ruling 3; the
  board test red first). The feed's right block is bolted on `right-track-bolts` (`feed-bolted-right`): consistent.
- `InterfaceFacts` carries a threaded interface's designation (`thread`), and conformance records it as
  `interface.<name>.thread` (cad-core-014 ruling 5).

**Step 4, standing ruling 4 in one test (`fb040c6`).** `the_lathes_report_names_exactly_the_machines_freedoms`
asserts the whole nested report, and six counted. Red: with the tailstock's tongue taken off its rail, the tailstock
reads `along x, along y, about z`, and the test says so.

**Step 5, the sweep (`7b4c4fc`).** `the_slides_swept_over_their_travels_interfere_nowhere` places each slide at five
points by `place`, builds the whole lathe at each, and checks every pair; for the cross-slide, also the carriage's own
pairs. No word added, and no `:travel` proposal needed.

**Step 6, the sheet set (`c5a18f3`).** The motor, now a sub-assembly, gets its own A3 sheet. One test holds the whole
set to one build of the lathe. `demos/lathe/README.md` states the lathe complete, with the outline to depth 4 as the
taxonomy. The lathe heads the demo tables in `demos/README.md` and the README; the README's first screen is untouched.

**Step 7, the volume run, conformance and the register (`4890446`).**
- `crates/cad-engine/tests/spindle_edits.rs` became `lathe_edits.rs`: twenty dimension edits across eleven part files
  in six sub-assemblies, each a full lathe build, asserting Built and Lost 0 / Ambiguous 0. `#[ignore]`;
  `scripts/check-exit.sh`'s stage now runs it.
- Conformance re-recorded.
- The register's fifth run, `docs/eop/EOP-REGISTER-CAD-001_v0.5.md`, written beside v0.4.

### The full nested mobility report

`lathe.cad`, built: the report read down through the sub-assemblies, in mate-tree order. A driven line counts 0; its
freedom is counted at its driver.

| Line | Counted | Real, and why |
| --- | --- | --- |
| `headstock-1's spindle-1 about x by 0.5 per turn of drive-1's motor-1's rotor-1 about x` | 0 | the spindle's turn, driven by the belt (60 / 120) |
| `tailstock-1 along x` | 1 | the tailstock's slide on the rear way |
| `tailstock-1's quill-1 along x` | 1 | the quill's feed |
| `tailstock-1's screw-1 about y` | 1 | the tailstock's clamp screw |
| `carriage-1 along x, by 4 mm per turn of feed-1's screw-1 about x` | 0 | the carriage's travel, driven by the leadscrew through the half-nut |
| `carriage-1's cross-slide-1 along y` | 1 | the cross-slide's travel |
| `feed-1's screw-1 about x` | 1 | the leadscrew's turn (the handwheel) |
| `drive-1's motor-1's rotor-1 about x` | 1 | the motor's rotor |

Six counted, and nothing else: exactly standing ruling 4's set, asserted in step 4. At the lathe's own level the
ledger still reads mobility 2: `tailstock-1 along x` and `carriage-1 along x`, each sub-assembly one unit.

**The belt check.** `belted` (drive-pulley-1.groove on drive-1.motor-groove) is consistent: both faces at x −51,
facing each other. Its ratio, from the two faces' pitch circles, is 60 / 120 = 0.5. The pitch length (588.74) and
the centre distance (150) are as cad-core-015 gave them, from the same numbers.

### The sweep table

Each place is a whole build, every pair checked: no pair interferes anywhere. The travels come from the parts' own
numbers:
- **the carriage**, 120 long: from x 250 (the headstock ends at 250) to 300 (the tailstock starts at 420), its
  half-nut carried with it (the feed's `nut-1` placed 40 along from the carriage's end);
- **the tailstock**, 160 long: from x 400 (the carriage ends at 400) to 440 (the bed ends at 600);
- **the cross-slide**, 120 across: y −30 to +60, its ends at the saddle's bridge's (y −10 and 200). That is its 90.

| Slide | Places | Pairs whose boxes meet | Pair that meets at the end |
| --- | --- | --- | --- |
| carriage along x | 250, 262.5, 275, 287.5, 300 | 11 (12 at each end) | at 250 `headstock-1/carriage-1`; at 300 `tailstock-1/carriage-1` |
| tailstock along x | 400, 410, 420, 430, 440 | 11 (12 at 400) | at 400 `tailstock-1/carriage-1`; at 440 the bed's end, no pair |
| cross-slide along y | −30, −7.5, 15, 37.5, 60 | 13 (11 the lathe's, 2 the carriage's own) | none: `saddle-1/cross-slide-1` and `cross-slide-1/tool-post-1` meet throughout, nothing in common |

Each pair the kernel was asked about has nothing in common (0 mm³). A pair whose boxes meet at an end is in contact
there, touching. A 0 cannot tell touching from boxes that merely overlap: that is finding F4.

### The sheet list

Every sheet is A3, third angle, with a balloon per instance it can see and the bill as a table. All are written as
DXF headless by one build of `lathe.cad`.

| Sheet | Number | Scale | DXF |
| --- | --- | --- | --- |
| the lathe (GA) | LA-ASM-001 | 1:5 | `lathe.dxf`, 7 balloons, the nested bill |
| headstock | (its own) | — | `headstock/headstock.dxf` |
| tailstock | (its own) | — | `tailstock/tailstock.dxf` |
| carriage | (its own) | 1:2 | `carriage/carriage.dxf` |
| feed | (its own) | — | `feed/feed.dxf` |
| drive | DR-ASM-001 | 1:4 | `drive/drive.dxf` |
| drive motor (new) | MO-ASM-001 | 1:2 | `drive/motor/motor.dxf`, 2 balloons |
| bed, spindle, bearing shell (part drawings) | — | — | `bed/bed.dxf`, `headstock/spindle/spindle.dxf`, `headstock/bearing-shell/bearing-shell.dxf` |

Every sub-assembly sheet is current: built from the files as they are, in that one build
(`the_lathes_build_writes_the_whole_sheet_set`). On the GA, 7 of 8 instances carry a balloon. The key, wholly inside
the pulley's hub, shows no edge (C0078). That is F8 from cad-core-015, T6.6's.

### Rule-2 proposals (none added; the lexicon is 80; `git diff 68aaa7e -- 'crates/cad-vocab/src/pack/*.dsl'` is empty)

- **P1: which body an import keeps.** `import "motor.step" :as motor-rotor` would keep the body the file itself names
  `motor-rotor` (its own name in the STEP, else its product's, as `cad-inspect` reads it). Where the file holds one
  body, `:as` names it, as today. Where it holds several and `:as` names none of them, the import is refused, listing
  the names. No new word: `:as` is already the import's.
  - Lowering: `Part.read(path).Solids[k]`, `k` read in Rust. The kernel's facts are held against `cad-inspect`'s
    prediction of that body, so an order the kernel disagrees on is a detected difference, not a silent one (Law 13).
  - It needs a ruling, because the V&S says how many parts ("adopts as several") but not how one is named.
  - Until it is ruled, the motor is two files (deviation 2).
- **P2 (for the record, not needed):** a `:travel` on a mate, for the sweep. Sweeping by `place` worked, so it is not
  proposed.

### T6.6 findings (worked around here, not closed)

- **F1.** The pitch circle on a face is declared, not checked: nothing in the face says Ø120. Before, the retired
  `pitch` journal checked it against the groove's floor. A check against the groove's floor edge would restore it.
- **F2.** The driver of a belt is the mate's second end by convention (`a.groove b.groove mate`: a driven by b). The
  V&S row does not say which way it reads.
- **F3.** A belt that closes no loop is not refused. It is never on a joint, so its instance stays free, which the
  report shows; but a check refusal would say why.
- **F4.** Interference reports 0 mm³ both for faces in contact and for boxes that overlap with solids apart. The
  sweep's "touching" at an end is read from the boxes, not from the kernel.
- **F5.** The interference check is per assembly. A sub-assembly's own pairs are only checked by building it alone
  (the sweep builds the carriage again for its cross-slide).
- **F6.** A sweep of the carriage must move the feed's half-nut by hand in `feed.cad`. The nut's place inside a
  sub-assembly cannot follow a loop closed above it.
- **F7.** The volume run (`lathe_edits.rs`) was not run in this item (AGENTS rule 4: tranche exit only). Its edits
  were chosen to move no mated face; check-exit is the first to run it.
- **F8 (from cad-core-015):** a part wholly inside another has no balloon, so the GA has 7 balloons for 8 instances.

## Files

**New examples:** `motor-stator.cad`, `motor-rotor.cad`, `motor-stator.step`, `motor-rotor.step` (both made by the
fixture in `lathe_assembly.rs`).

**Edited examples:**
- `motor.cad`: now a sub-assembly of the two bodies, with its own sheet;
- `drive-pulley.cad`, `motor-pulley.cad`: the groove carries `:pcd`, and the `pitch` journal is retired;
- `lathe.cad`: `feed-bolted-right`, and its comment.

**Retired:** `examples/motor.step`; `crates/cad-engine/tests/spindle_edits.rs` (now `lathe_edits.rs`).

**Code:**
- `crates/cad-board/src/{interface,mate,solve,assembly,bom,lib}.rs` and the new `nested.rs`;
- `crates/cad-vocab/src/pack/interface.rs`;
- `crates/cad-engine/src/{assembly,parts,outcome,conformance}.rs`.

**Tests:**
- new: `crates/cad-vocab/tests/belts.rs`, `crates/cad-engine/tests/lathe_edits.rs`;
- edited: `crates/cad-engine/tests/{lathe_assembly,feed}.rs`, `crates/cad-vocab/tests/{mates.rs,walk/mod.rs}`,
  `crates/cad-mcp/src/demo.rs` (its test), `impact.toml`.

**Scripts:**
- `scripts/check-exit.sh`: the stage runs the lathe's edits;
- `scripts/register.py`: the v0.5 entry;
- `scripts/impact.py`: a removed test file is no test to run, with its self-test case, red first.

**Docs:**
- `demos/lathe/README.md`, `demos/README.md`;
- `README.md`: the demo table only; its first screen is untouched;
- `docs/eop/EOP-REGISTER-CAD-001_v0.5.md`, generated by the register;
- `conformance/1.1.4.facts`;
- this receipt.

`AGENTS.md`, the V&S, the dispatch and every `.dsl` are untouched (`git diff 68aaa7e -- 'crates/cad-vocab/src/pack/*.dsl'` is empty). Fusion is untouched.

**Budgets, line by line:** one line moved, the rest unchanged:

| Crate | Budget |
| --- | --- |
| board-core | 167 |
| cad-board | **327** (was 322): `Layout::pitch`, `Mate::belt`, `Board::rides`, `Board::freedom_report`, `FreedomFacts::line` |
| cad-engine | 63 |
| cad-freecad | 18 |
| cad-fusion | 14 |
| cad-inspect | 3 |
| cad-lower | 7 |
| cad-mcp | 12 |
| cad-vocab | 79 |

The surface grew by three `*Facts` records, all plain records by rule 14's "the `*Facts` records":
- `FreedomFacts` and `DrivenFacts`, re-exported in `api::assembly`;
- two new fields on `SubAssemblyFacts`, and one each on `AssemblyDofFacts` (`nested`) and `InterfaceFacts` (`thread`).

The ratchet is green; the baselines moved in step 1 and step 3. Lexicon 80.

## Tests

check-item: 882 passed, 0 failed, 13 ignored. That is 872 + 10, each red first or new with its example:
- `belts.rs`: `a_face_carries_a_grooves_pitch_circle`, `a_pitch_circle_off_a_face_or_of_no_size_is_refused`,
  `two_pitch_circle_faces_mated_are_a_belt`. Two of the three were red at `68aaa7e`'s checker.
- cad-board `solve.rs`:
  - `a_belt_couples_two_turns_by_its_pitch_circles_and_removes_no_freedom`;
  - `a_second_fastening_on_a_fixed_pair_is_verified`, red without the change.
- `lathe_assembly.rs`:
  - `the_belt_couples_the_spindles_turn_to_the_drives_by_the_pitch_circles`;
  - `the_motors_rotor_turns_in_its_stator`;
  - `the_lathes_report_names_exactly_the_machines_freedoms` (step 4);
  - `the_slides_swept_over_their_travels_interfere_nowhere` (step 5);
  - `the_lathes_build_writes_the_whole_sheet_set` (step 6).

None removed. The ignored count is unchanged: `the_spindle_holds_every_reference_through_twenty_edits` became
`the_lathe_holds_every_reference_through_twenty_edits` (ignored, check-exit's).

Changed by a ruling:
- `over_constraint_is_refused_at_check` (deviation 5);
- the fixture and adoption tests now build the motor's two bodies;
- the pulleys' test no longer finds a `pitch` journal;
- the feed's `threads` helper reads `InterfaceFacts::thread` and holds it to the board's.

**Conformance moves** (`68aaa7e` → `4890446`; 46 → 48 examples). The new facts are only new examples or ruled facts:

| Example | New | Changed | Gone | Why |
| --- | --- | --- | --- | --- |
| motor-stator | 31 | — | — | new: the motor's stator |
| motor-rotor | 32 | — | — | new: the motor's rotor |
| motor | 51 | 8 | 21 | an import → a sub-assembly of the two (cad-core-015 ruling 3) |
| drive | — | 7 | 20 | the motor a sub-assembly: its document, volume (+320.44), kernel calls, the ledger's record |
| drive-pulley, motor-pulley | — | 1 each (liveness) | 1 each (`interface.pitch`) | the `pitch` journals retired (cad-core-015 ruling 1) |
| feed-leadscrew, feed-half-nut | 1 each | — | — | `interface.screw.thread` / `interface.nut.thread` `Tr16x4` (cad-core-014 ruling 5) |
| lathe | — | 6 | — | the ledger's record (now with the nested report), volume (+320.44, the motor's collar), kernel calls 59 → 62, liveness 85 → 83, the document |
| carriage, feed, headstock, headstock-parts, spindle-in-shell, tailstock | — | 1 each (`assembly`) | — | the ledger's record carries the nested report |

The prompt expected "the four feed examples' facts" to move with the thread. Two moved with it: the leadscrew and the
half-nut, the two that expose a threaded interface. `feed` moved by its ledger record; `feed-bearing-block` did not
move.

**The volume run** (`lathe_edits.rs`) is not run in this item (AGENTS rule 4). Its 20 edits:
- spindle ×8;
- tailstock body ×2;
- tool post;
- leadscrew ×2;
- the two pulleys;
- the housing;
- the drive cap ×2;
- the nose cap;
- the bed.

Each edit's line is asserted present before it is applied.

**The register's fifth run:**
- 3 proposals: REG-A1 to REG-A3, all pattern (a), Appendix B rows from the feed's blocks and nut and the two pulleys;
- 103 pieces of evidence not proposed;
- 5 subtracted as ruled before.

Its tests' corpus holds no lathe edits yet, because the volume run is check-exit's.

## Deviations (with reasons)

1. **The belt's line names the driver by its body, not "drive-1's shaft".** It reads `headstock-1's spindle-1 about
   x by 0.5 per turn of drive-1's motor-1's rotor-1 about x`; the V&S example is `spindle-1 about x by 0.5 per turn of
   drive-1's shaft`. The report names bodies, so it is the same body however the shaft is reached. The spindle is
   named through the headstock, as step 3 asks.
2. **The motor is two STEP files, one body each, not one file with two bodies.** Taking one body from a several-body
   file needs a rule for which body `import` keeps (P1), and a change through four crates (checker, lowering,
   emitter, the inspect-side prediction). The 20-minute box is a stop rule, so I asked for the ruling instead. The
   two-file motor gives the drive its real freedom now.
3. **The rotor runs in a bore in the stator's flange, its collar on the flange's face.** The prompt says
   "journal-in-bore + the flange face". The rotor's journal is Ø12, its shaft Ø14, so that the collar's back is the
   rotor's largest plane and can be adopted.
4. **The instances are `stator-1` and `rotor-1`** (the repo's convention). So the drive's report reads `motor-1's
   rotor-1 about x`, not `motor-rotor about x`: the parts are `motor-stator` and `motor-rotor`.
5. **The vocab test `over_constraint_is_refused_at_check` changed.** It pinned a third mate on a fixed pair as
   over-constrained (C0069). By cad-core-014 ruling 3 that mate is now verified. The over-constraint case is now two
   journals in one bore (8 removed).
6. **Step 5 overran its box: 09:07 to 10:29.** The test was written within the box. The first check-step was then
   stopped at the 30-minute background limit, building the fifteen sweep lathes cold in release; its output was lost
   to a buffered pipe. The rerun was warm, 19 s. Next time: run a new kernel-heavy test once in the gate's profile
   before check-step, or record the stop.
7. **A new test file** (`crates/cad-vocab/tests/belts.rs`) carries rule 7's test header, as the cad-core-015 ruling
   on deviation 8 allows.
8. **The register script gained its v0.5 entry**, and the dispatch named in the file's parent line (T6, not T4).

## Open questions

1. **P1:** which body of a several-body import does `import … :as` keep: the one the file names so?
2. **F2:** which way does a belt read: the mate's first end driven by its second?
3. **F3:** should a belt that closes no loop be refused at check?

## Cleanup

- Removed: `/tmp/outline4.txt`, `/tmp/facts-before` (my scratch, a few KB), and my gate logs under `target/`
  (`target/check-*-016*.log`, `target/conformance-record-016.log`, `target/register-016.log`, `target/demo-lathe.log`).
- Kept: `target/` (9.8 GB), with 625 GB free (over 200 GB).
- The sweep's and the tests' scratch projects are under `target/`, as every test's are.
- No databases touched; no other repository touched; no worktree made.
