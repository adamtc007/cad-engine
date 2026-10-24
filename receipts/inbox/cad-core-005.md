## ID

cad-core-005 · branch `main` · HEAD `da9e614` (and this receipt's commit) · pushed: no.

- **Parent:** EOP-DISPATCH-CAD-T4, item **T4.5**. It rests on:
  - the rulings on cad-core-004;
  - the register's ruled proposals (EOP-REGISTER-CAD-001, rulings 2026-10-24);
  - ruling 4 of the cad-core-002 rulings;
  - the V&S: Intent (the lathe as the proving case), "Selection", Law 12, "Joints by mate pair" and Appendix B.
- **Commits:** one per step, on `d0f1373`. Each step commit was `&&`-gated on `scripts/check-step.sh`.

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `eb43646` | the register's accepted proposals (REG-A1, C2/C4, D1, E1) and OQ6 |
  | 2 | `a86a63d` | turned parts' lengths in sections (ruling 4) |
  | 3 | `73c0a1d` | the bed, `examples/bed.cad` |
  | 4 | `ecda83b` | the headstock, `examples/headstock.cad` |
  | 5 | `da9e614` | the lathe, `examples/lathe.cad` |
  | 6 | this commit | conformance re-recorded, and this receipt |

- **Owner commits during the session:** none after `d0f1373`. Nothing was staged by the owner. I checked before each commit.
- **Halt:** none. The closed loop in step 4 is the Law 8 gap the solver already names. No ruling or law changes.
- **check-item:** passed at `da9e614` in one run of `scripts/check-item.sh`, with conformance re-recorded in the worktree. The numbers are in Tests.

## Done

1. **REG-A1: a through cut from a blind cut's floor is predicted.**
   - **The rule:** the board now predicts a circle cut through from the floor of a blind circular cut, when it is:
     - strictly inside that floor;
     - on a floor whose cut was itself predicted;
     - apart from every earlier cut.
   - **The prediction:** a through hole's, (+2,+3,+1,+3,0,+1). The helper is `Board::on_floor`.
   - **Appendix B:** the row "through cut from a blind cut's floor (a counterbore's shank)" was added to the catalogue and the appendix regenerated.
   - **The fixture plate's NeedsRehearsal: 7 before, 3 after.**
     - Before: `bolt-1.shank.hole` to `bolt-4.shank.hole`, `slot.neck.cut-in`, `slot.foot.cut-in` and `slide.slot`.
     - After: `slot.neck.cut-in`, `slot.foot.cut-in` (the T-slot's two cuts) and `slide.slot` (the dovetail).
     - The kernel agrees with all four shank predictions, and conformance records them as predicted.
   - **spindle-housing-shop:** its two shanks, settled before, are now predicted.
   - **Still the kernel's to count:**
     - a shank that reaches the floor's wall;
     - a floor whose cut meets another cut.
2. **REG-C2/C4: `drill-through` and `blind-bore` are in `examples/shop.cad`.**
   - **The words:**
     - both sit on the helper `hole-circle`;
     - the signature is `( faces :centre point2 :dia diameter [:depth length] -- solid )`;
     - `:depth` belongs to `blind-bore` only.
   - **How the checker handles a definition's named values:**
     - the caller writes them after the definition, as for a base word;
     - in the body, a value stands where its key is written, and is passed on by name;
     - each is checked at the call: missing, unknown, or of the wrong type;
     - a key may not be a word;
     - under rule 11 they do not count as inputs, and the vocabulary serves them in the signature.
   - **The uses:**
     - `drill-through`: spindle-housing-patterned and spindle-housing-dressed;
     - `blind-bore`: spindle-housing-blind and spigot-cap-import;
     - after step 1, also the bed (4×) and the headstock housing (3× and 1×).
   - **The facts:** every count and volume is identical to before. Only the labels moved into the use's scope (e.g. `bore` → `bore.hole`); see Conformance.
3. **REG-D1: decided classes are listed first.**
   - `legal_moves` lists the classes the register found undecided after the decided ones. The table is `FeatureKind::undecided`, which holds fillet only.
   - Rehearsal turns those classes' choice points slowest, so the forks of a decided class are played first.
   - The budget is unchanged.
4. **REG-E1: a part named N whose own file labels a node N is refused at check.**
   - The new code is **C0084** (`PartNameInItsFile`).
   - It is raised at the `part` word, with the line and column of that word. The message gives the line, column and kind of the label in the part's file.
   - The renames it forced:
     - spindle-in-shell's parts are now `lobed-shell` and `lathe-spindle` (`spindle` also collided);
     - colliding test fixtures were renamed;
     - the housing's pad is now `casting`, and the bed's part in the lathe is `lathe-bed`.
5. **OQ6: a re-exposed interface stands as its instance's part's interface does** (`Board::standing`).
   - **The rule:**
     - a tbd part's interface is Pending;
     - a made part's is Resolved where its own build resolved and checked it;
     - it is Lost where a complete build left it unresolved;
     - it is Pending where that build was partial.
   - **Where it applies:**
     - the liveness counts;
     - the outline;
     - the MCP references and their words.
6. **Turned parts' lengths, in a section (ruling 4).**
   - **Which faces are cut:** a face seen edge-on that is square to the cut and bounded by circles about its normal, such as a turned shoulder or end.
   - **Where it is cut:**
     - each circle seen edge-on projects as a line whose ends are computed;
     - the line runs between the outer circle's ends and the inner's, on the side of the axis where the dimension is placed (below by default, `:on above` for above);
     - a disc is cut across its whole width.
   - **When it is drawn:** only where a view edge lies along it. It is Lost where the circles miss the plane or the view does not draw it.
   - **The spindle's drawing** gains, in `section-a`, both read back from the board and the kernel:
     - `body-length` 120, shoulder to shoulder (the bearings' spacing);
     - `overall-length` 308.
   - The Law 8 note on that drawing is retired.
7. **The bed, `examples/bed.cad`.** A cast section 600 × 240 on two feet, its base standing 30 up.
   - **Its interfaces, all resolved:**
     - a rail along each side whose top is a way: `front-way` and `rear-way`, face interfaces, both one plane 140 up;
     - `track`, the floor between the rails, 120 across;
     - `seat`, a block across both rails at the left end (face);
     - `seat-bolts`, four M12 holes tapped 30 deep on 180 × 136: the shop's `blind-bore` four times, their walls one bolt pattern by union;
     - `feet`, one face of two.
   - **The volume** equals the hand value.
   - **The drawing:** A3 at 1:5, a third-angle group and a section across the ways midway along the bed.
   - **Eight dimensions, each the board's number read back:**
     - overall 600 × 240 × 160;
     - the seat 220;
     - its holes 180 × 136;
     - each way 60;
     - the track 120.
8. **The headstock, `examples/headstock.cad`.**
   - **The housing** (`headstock-housing.cad`): 220 × 160 × 200, bored along x 110 up.
     - Seats: Ø80 × 40 at the drive end; Ø80 × 60 at the nose end, under a Ø114 recess 20 deep that the spindle's flange turns in; Ø56 between them.
     - Shell bolts: M6 on Ø70, the nose end's turned a 3-4-5 quarter from the drive end's.
     - Cap bolts: on Ø100 and Ø132.
     - Four holding-down holes on 180 × 136, the bed seat's pattern.
     - Ten interfaces.
   - **The instances:**
     - the housing, grounded;
     - two instances of the five-lobe shell, which now has four Ø6.6 bolt holes on Ø70. Each is seated and bolted in a seat: face + bolt circle, fixed;
     - the spindle, journal-1 in the drive-end shell's bore and shoulder-1 on its end face: revolute;
     - a cap bolted over each end (`drive-cap.cad` Ø120, `nose-cap.cad` Ø150): fixed.
   - **The rest:** a bill of five parts (the shell twice), six balloons and a drawing. The housing's length 220 and the centre height 110 are read back. DXF is written headless.
   - **Exposed outward:** `base`, `feet` and `drive-end` (the spindle's drive journal).
9. **The lathe, `examples/lathe.cad`.**
   - **The bed and the headstock:**
     - `bed-1` (part `lathe-bed`) is grounded;
     - `headstock-1` stands on the bed's seat by face and by its feet's bolt pattern on the seat's: fixed, at (0, 40, 160).
   - **The tbd sub-assemblies,** each with an envelope, the interface it will offer, and a mate left Pending:

     | Instance | Interface | Mated to |
     | --- | --- | --- |
     | `tailstock-1` | `base` | the rear way |
     | `carriage-1` | `saddle` | the front way |
     | `feed-1` | `mount` (a leadscrew Ø30 × 540) | the track |
     | `drive-1` | `pulley`, a bore Ø30 | the spindle's drive journal |

     Each is placed by hand, clear of the others, until then.
   - **The results:**
     - it checks clean but for the four tbd queries;
     - it builds Partial with no failure;
     - no pair interferes;
     - the bill is nested;
     - there is a balloon on each of the six instances, and DXF is written headless.
   - **Byte-stable:** the lathe's, the headstock's and the bed's documents are identical over two builds.

### The headstock's mobility, and how the loop was handled

- **Mobility 1.**
  - `spindle-1` alone keeps one freedom, "about the axis".
  - The shells and the caps are fixed, and all ten mates are solved.
- **The loop:** mating journal-2 into the nose-end shell would close a loop: housing → shell-1 → spindle → shell-2 → housing.
  - The tree solver refuses it when it is written. The refusal is `MateRefusal::ClosedLoop`: "closed loops … `spindle-1` and `shell-2` are joined already".
  - This is the Law 8 gap as it stands; nothing was guessed.
  - The test `the_second_bearing_is_a_closed_loop_the_solver_refuses` writes the mate and asserts the refusal.
- **What the file does instead:**
  - The spindle is placed from the drive-end shell alone, at (−58, 80, 110) on the bore's axis.
  - Journal-2 lies in the nose-end shell by the layout: the journal runs 218–258 along the spindle, which is 160–200 in the housing, and the shell spans 160–200.
  - The interference check confirms it: the common volume of shell-2 and spindle-1 is 0, and no pair interferes.
- **The gap, stated:** the second bearing is not checked as a mate. Open question 3 asks for loop solving, or for verifying a redundant mate.

### The lathe's outline (text, to depth 3)

Written by `lathe_assembly.rs` to `crates/cad-engine/target/lathe-out/outline.txt`; 313 lines in all. Here the bed's and the headstock's own nodes are shown one level down only:

```
lathe  design  predicted
  drawing  sheet  predicted
  lathe-views  view-group  predicted
    lathe-views.front  view  settled
    lathe-views.top  view  settled
    lathe-views.right  view  predicted
  bed-1  instance  predicted  grounded=true
    bed-1.lathe-bed  part  settled  file=bed.cad  complete=true  volume=16166194.461
      bed-1.front-way  interface  settled Resolved  kind=face  check=ok
      bed-1.rear-way  interface  settled Resolved  kind=face  check=ok
      bed-1.track  interface  settled Resolved  kind=face  check=ok
      bed-1.seat  interface  settled Resolved  kind=face  check=ok
      bed-1.seat-bolts  interface  settled Resolved  kind=bolt-pattern  nominal=Ø10.2  check=ok
      bed-1.feet  interface  settled Resolved  kind=face  check=ok
      … (6 pads, the datum, the drawing, 8 dimensions, 4 blind-bores)
  headstock-1  instance  settled  at=0,40,160  axis=0,0,1  angle=0
    headstock-1.headstock  part  settled  file=headstock.cad  complete=true  volume=7195612.182
      headstock-1.base  interface  predicted Resolved  kind=face
      headstock-1.feet  interface  predicted Resolved  kind=bolt-pattern  nominal=Ø13
      headstock-1.drive-end  interface  predicted Resolved  kind=journal  nominal=Ø30
      headstock-1.housing-1  instance  predicted  grounded=true
      headstock-1.shell-1  instance  settled  at=0,80,110  axis=0,1,0  angle=90
      headstock-1.shell-2  instance  settled  at=200,80,110  …
      headstock-1.spindle-1  instance  settled  at=-58,80,110  axis=0,0,1  angle=0
      headstock-1.cap-1  instance  settled  at=0,80,110  …
      headstock-1.cap-2  instance  settled  at=220,80,110  …
      … (the drawing, 2 dimensions, 10 mates, the bill, 6 balloons, the parts list)
  tailstock-1  instance  predicted  at=420,20,140  axis=0,0,1  angle=0
    tailstock-1.tailstock  part  predicted  source=tbd
      tailstock-1.base  interface  settled Pending  kind=face
  carriage-1  instance  predicted  at=280,0,140  axis=0,0,1  angle=0
    carriage-1.carriage  part  predicted  source=tbd
      carriage-1.saddle  interface  settled Pending  kind=face
  feed-1  instance  predicted  at=40,120,125  axis=0,1,0  angle=90
    feed-1.feed  part  predicted  source=tbd
      feed-1.mount  interface  settled Pending  kind=face
  drive-1  instance  predicted  at=-230,40,190  axis=0,0,1  angle=0
    drive-1.drive  part  predicted  source=tbd
      drive-1.pulley  interface  settled Pending  kind=bore  nominal=Ø30
  on-the-seat  mate  predicted
  bolted-down  mate  predicted
  tailstock-on-the-way  mate  predicted
  carriage-on-the-way  mate  predicted
  feed-in-the-track  mate  predicted
  driven  mate  predicted
  bom  bom  predicted
  bed-balloon  balloon  predicted
  headstock-balloon  balloon  predicted
  tailstock-balloon  balloon  predicted
  carriage-balloon  balloon  predicted
  feed-balloon  balloon  predicted
  drive-balloon  balloon  predicted
  parts-list  bom-table  predicted
```

### The queries list

The check's queries, in source order: `tailstock`, `carriage`, `feed`, `drive`. Each is a tbd part, and nothing else is queried.

- **Mates:**
  - solved: `on-the-seat` and `bolted-down`;
  - pending: `tailstock-on-the-way`, `carriage-on-the-way`, `feed-in-the-track` and `driven`.
- **Interfaces pending:** `base`, `saddle`, `mount` and `pulley`.
- **The bill:** `lathe-bed`; `headstock` with 5 nested (housing, lobed-shell ×2, lathe-spindle, drive-cap, nose-cap); then `tailstock`, `carriage`, `feed` and `drive`, each tbd.

### Conformance: what moved

Re-recorded with `scripts/conformance.sh --record`: 2076 facts, FreeCAD 1.1.4. The GUI facts were kept as they were.

| Example | What moved | Why |
| --- | --- | --- |
| bed, headstock-housing, drive-cap, nose-cap, headstock-capped, lathe | all keys new (151, 116, 31, 31, 102, 175) | steps 3–5; headstock-capped is the T3 headstock kept under a new name |
| headstock | changed 16 (assembly, body volume / solids / bbox, the instances, `interface.base`, DXF, the kernel budget). Added 257: shells, `feet`, `drive-end`, the new pairs, `housing-length`, `centre-height`, FCStd. Removed 73: `seat-centres`, `interface.journal`, the old cap–spindle pairs, `needs-rehearsal.housing.lead-in` | step 4 rebuilt it |
| bearing-shell | volume, `interface.bearing`/`end-face`, liveness, DXF changed; `feature.bolted` and `interface.bolts` added | four Ø6.6 bolt holes on Ø70 (step 4) |
| spindle | `dimension.body-length` and `dimension.overall-length` added; DXF and liveness changed | step 2 |
| fixture-plate | `bolt-1…4.shank.hole` changed (settled → predicted), the kernel budget and liveness changed, and 4 `needs-rehearsal` keys removed | REG-A1 |
| spindle-housing-shop | `bolt-1/2.shank.hole` changed, the kernel budget and liveness changed, and 2 `needs-rehearsal` keys removed | REG-A1 |
| spindle-housing-patterned | the labels `bore`, `hole1`, `pad` become `bore.hole`, `hole1.hole`, `housing`; the kernel budget and liveness changed | REG-C2/C4. Counts and volume identical |
| spindle-housing-blind | `bore`, `pad` become `bore.hole`, `housing`; the kernel budget and liveness changed | REG-C2/C4. Counts and volume identical |
| spindle-housing-dressed | `bore` becomes `bore.hole`; liveness changed | REG-C2/C4 |
| spigot-cap-import | `doweled` becomes `doweled.hole` (feature and its `needs-rehearsal`) | REG-C2/C4 |
| spindle-in-shell | assembly, instances, volume and liveness changed; `needs-rehearsal.spindle.drive-slots` becomes `lathe-spindle.drive-slots` | REG-E1 renames; the shell's bolts |
| lathe-stub | liveness changed, 1 FCStd key | it now builds on headstock-capped; the tbd's interfaces count as Pending (OQ6) |

Every other example: 0 keys moved.

## Files

- **cad-board:**
  - `src/board.rs`: `on_floor`, `crossing_past`, `standing`, `undecided`, `Word::makes`, the `legal_moves` override, and the describe change;
  - `src/footprint.rs`: `Region::strictly_in`;
  - `src/kinds.rs`: `FeatureKind::undecided`;
  - `src/outline.rs`: standing;
  - `src/plate.rs`: the test order;
  - `src/drawing.rs`: `edge_on_cut`, `lies_in` and `Cut` in `resolve_in_section`, with a unit test;
  - `examples/euler_catalogue.rs`: the REG-A1 row.
- **cad-vocab:**
  - `src/check.rs`: a definition's named values (`named_params`, `unknown_literals`, `given_literals`, `bound`), the parsing and checking of a point2 pair, and `with_problem`;
  - `src/types.rs`: `render_named`;
  - `src/problem.rs`: C0084;
  - `src/reader.rs`: `Token::loc`;
  - `tests/choices.rs`.
- **cad-engine:**
  - `src/assembly.rs`: `names_taken` and `labels`;
  - `src/outcome.rs`;
  - `src/rehearse.rs`: decided classes first.
- **cad-mcp:** `src/answer.rs` (standing); `tests/stdio.rs`.
- **Tests, cad-engine:**
  - new: `counterbore.rs`, `exposed.rs`, `turned_lengths.rs`, `bed.rs`, `headstock_layout.rs` and `lathe_assembly.rs`;
  - updated: `assembly_drawing`, `bom`, `composite`, `depth`, `dressed`, `engine`, `fillet_of`, `headstock_mated`, `import`, `naming`, `outline`, `pair`, `parts`, `patterns`, `report` and `sub_assemblies`.
- **Examples:**
  - new: `bed.cad`, `headstock-housing.cad`, `drive-cap.cad`, `nose-cap.cad`, `headstock-capped.cad` and `lathe.cad`;
  - rewritten: `headstock.cad`;
  - changed: `shop.cad`, `bearing-shell.cad`, `spindle.cad`, `spindle-in-shell.cad`, `spindle-housing-{patterned,dressed,blind}.cad`, `spigot-cap-import.cad` and `lathe-stub.cad`.
- **docs:** `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendix B regenerated by its script. No other owner file was touched.
- **public-api:** `budgets.txt`, `cad-board.txt` and `cad-vocab.txt`.
- **conformance:** `conformance/1.1.4.facts`, re-recorded.
- **This receipt:** `receipts/inbox/cad-core-005.md`.

### The ratchet

- **cad-board budget 303 → 307:**
  - `Board::standing` (OQ6);
  - `Board::undecided`;
  - the `Moves::legal_moves` override, counted twice by `cargo public-api` (the inherent listing and the trait's).
- **cad-vocab budget 77 → 79:** `Report::with_problem` and `Token::loc` (REG-E1).
- **cad-vocab surface:** the variant `ProblemKind::PartNameInItsFile { name, file, at, what }` was added to an existing enum.
- **Other crates:** budgets and baselines unchanged.

**Rule 14 clusters, each module's names in `api`:** no module gained or lost a name. The new surface is methods and an enum variant, and neither adds a name to `api`. The counts stand as in cad-core-003:

- **board-core (38):** outline 8, schema 8, resolution 6, handle 5, table 4, moves 2, oracle 2, order 2, hash 1.
- **cad-board (195):** drawing 32, board 18, kinds 16, assembly 15, the re-export of board-core 11, select 11, topology 11, delta 9, interface 7, plate 7, balloon 6, dof 6, mate 6, reference 6, ledger 5, choice 4, frame 4, table 4, bom 3, element 3, expansion 3, adopt 2, datum 2, footprint 2, solve 2.
- **cad-engine (40):** outcome 28, build 5, kernel 3, deliver 2, assembly 1, candidates 1.
- **cad-freecad (21):** run 6, topology 6, picture 3, counts 2, substrate 2, emit 1, worker 1.
- **cad-lower (47):** model 33, assembly 9, lower 5.
- **cad-mcp (1):** server 1.
- **cad-vocab (46):** check 17, program 8, reader 5, geom 4, lexicon 4, problem 4, types 4.

Review lines, for modules past 12:

- **cad-board `drawing` (32):** unchanged. `edge_on_cut` is `pub(crate)`. Split at T4 exit with the api grouping, as before.
- **cad-board `board` (18):** unchanged in names. `standing` and `undecided` are methods. Split `Word` and its verdicts out at T4 exit.
- **cad-board `kinds` (16):** unchanged; the closed kinds enums.
- **cad-board `assembly` (15):** unchanged.
- **cad-engine `outcome` (28):** unchanged; `*Facts` records.
- **cad-lower `model` (33):** unchanged; the document model.
- **cad-vocab `check` (17):** unchanged. The named-values machinery is `pub(crate)`.

## Tests

- **check-item at `da9e614`:** green (`check-item: green`, exit 0).
  - The full suite in debug and release: 1476 passed, 0 failed, 20 ignored. That is 1430 at cad-core-004, counted the same way. The ignored tests are the volume runs and the GUI tests.
  - Conformance: 28 examples, 0 facts differ from 1.1.4, against the re-recorded facts.
  - Appendix A is current, and so is Appendix B.
  - The register's tests: 7 passed. The `ResourceWarning`s are as at cad-core-004.
- **check-step:** green on each of the five step commits.
- **New tests:**
  - **cad-board:**
    - REG-A1: `a_shank_strictly_inside_the_floor_is_predicted`, `a_shank_reaching_the_floors_wall_is_the_kernels_to_say`, `a_floor_whose_cut_meets_another_is_the_kernels_to_say`;
    - REG-D1: the plate's legal-move order, now with every undecided class's word after every decided one at every cursor;
    - step 2: `a_shoulder_seen_edge_on_in_a_section_is_cut_where_its_circles_reach`.
  - **cad-vocab:** named values in definitions, four tests:
    - they stand where the body names them;
    - they are served in the signature;
    - they are checked at the call (missing, unknown, wrongly typed);
    - the key must be free (not a word) and does not count as an input.
  - **cad-engine:**
    - `counterbore.rs`: the fixture plate's and the shop housing's shanks are predicted, and the kernel agrees;
    - `naming.rs`: C0084 (`a_part_named_as_a_node_of_its_own_file_is_refused`, `the_spindle_in_its_shell_is_named_apart`);
    - `exposed.rs`: OQ6, a made part's interface exposed outward resolved, a placeholder's pending. The Lost and partial standings have no test of their own: no committed example has either;
    - `turned_lengths.rs`: the spindle's 120 and 308, read back;
    - `bed.rs`: interfaces, the datum plane, volume and eight dimensions;
    - `headstock_layout.rs`: mobility 1, the loop refused, the bill, balloons, dimensions;
    - `lathe_assembly.rs`: check clean with the four queries, Partial, mates, the bill, balloons, the outline, byte-stability.
- **Red:** tests were written with the code. No separate mutation pass was run. What the old code gave is recorded:
  - REG-A1: conformance before this session holds the fixture plate's four shanks as `needs-rehearsal`;
  - step 2: the spindle's drawing carried the Law 8 note that its lengths were not drawn;
  - the loop: the refusal is asserted with its message.
- No review rounds run.

## Deviations (with reasons)

1. **`drill-through` and `blind-bore` take one point (`:centre point2`), not a list of points.**
   - Why: a definition's named values are single typed values; a variadic `point2…` input has no check rule.
   - Instead: four holes are four uses, each labelled, and their walls are joined by `union` where one interface needs them (the bed's `seat-bolts`).
   - Open question 1 asks for a variadic input.
2. **Named values in definitions are built in the checker.**
   - How: the caller's values are substituted into the body where its keys are written, and passed on as `:k k`. When the definition itself is checked, they stand as unknown literals.
   - Why: REG-C2 needs them, and this is the smallest change that keeps rule 11 and the seven-word limit meaningful. They are served in the signature, so the contract stays checked.
3. **Four examples rewritten onto the shop words, and their labels moved into the use's scope** (`bore` → `bore.hole`, `pad` → `housing`).
   - Which: patterned and dressed use `drill-through`; blind and spigot-cap-import use `blind-bore`.
   - Why `pad` → `housing`: the shop's housing label.
   - What did not change: every count and volume. Conformance shows only key names moved.
   - Why these four: bearing-cap was tried first and reverted. Its tests build it from strings, without the library beside it.
4. **REG-D1's undecided classes are a ruled table, `FeatureKind::undecided` (fillet only),** not read from the register at run time. Why: the register proposes and the owner rules; a table changes only by a reviewed diff.
5. **REG-E1 is raised in the engine** (where the part's file is read), not by cad-vocab's checker.
   - Why: the checker does not open the part's file.
   - The span: the problem carries the `part` word's span. The part file's line, column and label kind are in the message and in the variant's fields (`at`, `what`), because a `Problem` has one span.
6. **OQ6's standing is derived from what the part's build brings:**
   - a tbd part: Pending;
   - a made part with geometry: Resolved;
   - a complete build without geometry: Lost;
   - a partial build: Pending.

   Why: Law 12. A partial part has not answered yet, so its interface is a question, not a loss.
7. **Edge-on circles are projected in sections only.** The general views' projection of an edge-on circle is unchanged (none). Why: ruling 4 asks for turned lengths, and the section is where a turned part's lengths are drawn. Open question 7.
8. **No toolroom brief was found** in the repository for the bed's and headstock's sizes. I chose proportions a small lathe would have and stated them in each file's header.
9. **The bed's dimensions:**
   - **The seat's length is on the top view.** In the front view the seat block's front face merges with the rail's (coplanar), so it is Lost.
   - **The track's width is taken from the track face, not the rail's back.** `front-rail back-of` is Ambiguous: the rail's back face is split by the seat block.
   - **The overall height is drawn on the left.** On the right it read 200 against the board's 160, and was refused (`DimensionMismatch`). The refusal is correct (the right end has no seat block, so the measured extent there is not the board's), but I have not proven why it read 200. Open question 5.
10. **The bearing shell gained four Ø6.6 bolt holes and a `bolts` interface.** Why: "seated and bolted" needs a bolt circle on both sides for the fixed joint (face + bolt circle). Its volume moved accordingly; spindle-in-shell's moved with it.
11. **The loop is not solved; it is refused and laid out**, as the headstock section above says. Why: Law 8, an explicit gap.
12. **The nose end's shell bolts are turned a 3-4-5 quarter (36.87°) from the drive end's, and drilled from the end face 72 deep.**
    - Why: with the holes on one line, `walls-of` on the second set was Ambiguous. A cut's walls are the cylinders it made that the solid had not, and two coaxial equal holes are one cylinder twice.
    - Open question 4.
13. **The headstock drawing gives the housing length (220, between the caps' seats) and the centre height (110), not the bearing spacing.** Why: the spacing is hidden inside the housing, so it is Lost in the view.
14. **The T3 headstock is kept as `examples/headstock-capped.cad`.** Why: lathe-stub and the T3 tests (assembly drawing, bom, sub-assemblies, outline, mated) are built on it, and replacing it would have rewritten those tests' facts. Open question 8.
15. **The lathe's mate choices:**
    - each tbd mates one way only: the tailstock the rear way, the carriage the front way;
    - the drive is mated to the spindle's drive journal, not to the bed;
    - the headstock exposes `drive-end` outward for this.

    Why: one mate per pending interface keeps the queries one per tbd, and the drive meets the machine at the spindle.
16. **The bed's part in the lathe is `lathe-bed`.** Why: REG-E1, since bed.cad labels its pad `bed`.
17. **The feed is a tbd envelope (a cylinder Ø30 × 540) rotated onto the bed's x axis.** Its `mount` is a face interface for now, mated to the track.
18. **Two tests that raced on one output directory each have their own now.** No behaviour changed.

## Open questions

1. **A variadic point input for definitions** (`:centres point2…`), so that `drill-through` can drill a pattern in one use. What check rule would it carry?
2. **Press fits:** should a journal pressed into a bore be a fixed joint, a word distinct from "running"?
3. **Closed loops:** should the solver close loops, or verify a redundant mate against the tree's placement (the second bearing), and report it rather than refuse it?
4. **`walls-of` with two equal coaxial cylinders.** It is Ambiguous, because the second cut makes no new cylinder in the geometric reading. Should the reading count the second cut's faces by history?
5. **The bed's overall height measured on the right read 200 against 160.** Is the measured extent there the view's, rather than the elements'? Not proven.
6. **Datum words** (`mid-plane`, `plane-at`) on turned cut faces, before the kernel speaks. They refuse at check (NoFace) on a turned shaft today.
7. **Edge-on circles in general views:** project them there too, or keep turned lengths to sections?
8. **Retire `headstock-capped` and `lathe-stub`** now that the lathe stands, moving their tests onto `headstock` and `lathe`?

## R/T

Open questions raised 8 · halt no · check-item green at `da9e614` (1476 / 0 / 20; conformance 28 examples, 0 differ) · Appendix B rows added 1 (REG-A1) · Appendix A rows 0 · C-codes added 1 (C0084) · fixture plate NeedsRehearsal 7 → 3 · headstock mobility 1.
