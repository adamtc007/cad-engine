## ID

cad-core-018, answering the second T6.6 prompt (first-part gaps, second session): dispatch
`docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, row T6.6 as now written, "Rulings on cad-core-017" and standing rulings 1–6;
the V&S "Explicit gaps (Law 8)" table and Appendix A. Base: main at `608f04c` (the owner's rulings, and the owner's
`(site plane)` edit to `expose` in `interface.dsl`). Nothing pushed, signed or tagged. Fusion untouched. Lexicon 80;
`git diff 608f04c -- 'crates/cad-vocab/src/pack/*.dsl'` is empty.

**This item stops part way, as the prompt allows.** Steps 0, 1, 2, 3 and 6 are closed. Step 4 (gap 11) closed the
three findings the prompt names and carries the rest, each with why. Step 5 (gap 13) stopped at the box, analysed and
not implemented.

## Done

| Step / gap | State | Commit | Red first on |
| --- | --- | --- | --- |
| 0. F1, the run store's assembly key | **closed** | `66333d5` | the lathe's variant builds with the store on: the tailstock test failed C0078, the bed's front view empty, `Time stamp changed on link Part18#stator_body` in the stored run; and a cache test of a part run again under a stored assembly |
| 1. gap 6, `expose` on a datum plane (the checker's half) | **closed** | `f8a883a` | `mid-groove expose :kind face` on a `mid-plane` checked clean and made **no interface** (left unknown, silently) |
| 2. gap 7, a face on a shoulder places a `pressed` pair along the axis, as ruled (b) | **closed** (no solver change needed: deviation 1) | `b677377` | the lathe could not write the mate: the headstock offered no shoulder at the drive end, the pulley no hub face |
| 3. gap 10, second half: a sub-assembly's own pairs inside the parent's build | **closed** | `e604492` | the lathe's build reported no pair inside the tailstock (`tailstock-1's quill-1` against `tailstock-1's body-1`) |
| 4. gap 11, the small findings | **part**: F4, F5, F6 closed; the rest carried, each with why (below) | `ddd8aca` | F4: no kernel test drew an angle in a part's view; F5: the interface form in a part's view checked clean and made no dimension |
| 5. gap 13, REG-A1–A3 | **stopped at the box** (where, below) | — | — |
| 6. F2, cad-mcp's adversarial-messages flake | **closed**: a test defect | `e23559b` | the three mutations it missed under load (180, 199, 225) |

One further commit, which the prompt asks for: `806a584`, conformance re-recorded with the store on, and the lathe
demo's README brought to the build's facts.

### Where it stopped, for the next session

- **Gap 13.** Nothing is committed. What the predictor needs:
  - **REG-A1** (a groove of 4 lines into a pad of 4 lines, the bearing blocks' bore): `Board::groove_op`
    (`cad-board/src/board.rs`) predicts only a groove into a solid of revolution. It returns
    `NeedsRehearsal(BooleanWithBase)` when `self.lathe(id)` is `None`. A groove into a pad needs a branch of its own:
    - the profile a rectangle with one side on the axis, which turns to a cylinder;
    - the axis a frame axis;
    - the cylinder's circle strictly inside the box's two end faces, its span along the axis covering the box;
    - apart from every earlier cut.
    The steps are then a through circle's (`Sweep` and `Boolean`, circle, through).
  - **REG-A2** (four through circles into the grooved block): the groove also needs a `Footprint`
    (`NodeFact::Footprint`). Without one, `crossings` counts every later cut as crossing it.
  - **REG-A3** cannot hold under the ruled condition (OQ1).
- **Gap 11's carried items** (the table below).

## Each step's rule

0. **The store's key for an assembly** (`cad-engine/src/cache.rs`, `linked`). The run key is BLAKE3 of the salt, a
   newline, then the content. For an assembly the content is:

   ```text
   assembly {lowered Assembly:?}
   links {parts[0].document} {hex of BLAKE3(bytes of out_dir/parts[0].document) | absent}
   links {parts[1].document} …
   ```

   - The digests are taken as the documents stand in the build's output directory before the run. That covers each
     part's `Part.FCStd` and each sub-assembly's `Assembly.FCStd`, which links its own parts in turn.
   - So the key is content plus every document it links, transitively. A part run again (new bytes, a new time
     stamp) is a new key, and the assembly runs again.
   - The in-build reuse of a round is keyed the same way.
   - A body's key is unchanged.
   - The cause in the lathe: an imported part's content names its STEP file's path, which differs in a scratch
     project. That part ran fresh, while its sub-assembly's content-only key was answered from the store, linking the
     earlier run's motor.
1. **`expose` on a datum plane.** A `plane-at` or `mid-plane` datum is a site.
   - The interface resolves through the face the datum was made from, so it is Resolved, Ambiguous or Lost as that
     face is (Law 10). A datum made from no face is refused, naming the interface.
   - Its geometry is the kernel's datum frame: origin, and normal u × v.
   - Only `:kind face` lies in a plane; another kind is refused, naming the interface.
   - A `:pcd` is checked across the datum's plane, not the face's.
   - On the lathe: **the spindle's pulley** (`drive-pulley.cad`) offers `groove` on the mid-plane between its rim's
     two ends (`pulley.rim-end faces-of largest`: the recess parts the end face from the hub's). The plane is x −51,
     normal −x.
2. **`pressed` placed by a shoulder.**
   - The joint reader already reads a press and a face on one pair as fixed (`face_and(Pressed)`), and `joining`
     places by both. A face on a shoulder therefore moves the pulley along the axis onto its seat; pressed alone, it
     stands where it is drawn.
   - The new board test proves both: the pulley drawn 5 off is put home.
   - The lathe now says it: the headstock exposes `drive-step` (the spindle's `thread-step`, outward), and the pulley
     `hub-end` (standing ruling 3, each with its reason in a comment). `lathe.cad` writes
     `drive-pulley-1.hub-end headstock-1.drive-step mate :as pulley-home`, solved.
   - The mobility report is unchanged.
3. **A sub-assembly's own pairs.**
   - A sub-assembly's facts carry the pairs its own build asked the kernel about (`SubAssemblyFacts::pairs`, in its
     own names; deeper sub-assemblies' pairs come through as `motor-1's stator-1`).
   - The parent's lowering puts them in `Assembly::nested` (`NestedPair`: the link, the two names, and each one's
     subname in the link, `motor_1.stator_1.`).
   - The emitter asks for each pair's common volume and distance with `Part.getShape(link, subname)`. The shape comes
     back placed where the parent stands the sub-assembly (probed on 1.1.4: `tailstock_1`, `quill_1.` at x 420).
   - Read back as `tailstock-1's quill-1` against `tailstock-1's body-1`, as the report names bodies. A pair not
     reported is a failure.
   - `PartFacts::assembly` is now boxed: the new field took `PartSource::Made` past clippy's large-variant bound.
4. **Gap 11** (the table below):
   - **F4:** a trapezoid plate's base and slope, as the top view draws them, predicted and read back alike.
   - **F5:** a callout in a part's own view or section is refused at check (`NoCallout`, saying a callout is an
     instance's threaded interface in a view of the assembly), in both forms: the part's interface, and its faces.
     The faces form used to be refused only at the kernel.
   - **F6:** the comment says what the part does.
5. **Gap 13**: stopped, above.
6. **F2.**
   - The three mutations are an `id` with `params: []`, `"jsonrpc":"22.0"` and a misspelt `jsonrppc`. Sent alone,
     each is answered at once with an id-less `-32600 Invalid request`, which the test counts as the case's answer.
   - The test passes in 0.16 s, and in 0.73 s under 42 busy processes. Nothing else shares its binary.
   - The only way to miss them was the fixed 10 s wait for the case's own answer. Both waits are now one 60 s bound,
     with the reason beside it; no answer at all still fails.
   - A test defect, not a server one: no server change.

### Gap 11, item by item

| Item (from) | State |
| --- | --- |
| F4 (cad-core-017): an angle between two edges in a part's view | **closed**, `cube_drawing.rs` `an_angle_between_two_edges_of_a_parts_view_is_read_back` |
| F5 (cad-core-017): a thread's callout in a part's view or section | **closed as a refusal at check**, `threads.rs` `a_thread_callout_in_a_parts_own_view_is_refused_saying_why`; a Law 8 row proposed (below) |
| F6 (cad-core-017): the cross-slide's stale T-slot comment | **closed**; its facts re-recorded, none moved (a comment) |
| edge-on circles everywhere they appear (row) | carried: the box; Law 8 row "A turned part's lengths in a general view" stands |
| `walls-of` on history complete (row) | carried: the box; the "two equal coaxial holes" row stands |
| a pad's side face partly fused with another's, Ambiguous at check (cad-core-012) | carried: the box; a selector change of its own |
| a pad from a face sketch and a selector on it, Ambiguous at check (cad-core-012) | carried: the box |
| a hole's walls cut in two by a later pocket, Ambiguous (cad-core-012) | carried: the box |
| a cone face is no round for an `axis` interface (cad-core-012) | carried: the box; the quill's socket still offered by its edge |
| a section view and its balloons `predicted` in the outline though drawn (cad-core-012) | carried: the box |
| `nearest` to a side face, with earlier pads' sides (cad-core-013) | carried: the box |
| `walls-of largest` over a through dovetail (cad-core-013) | carried: the box |
| a second face sketch on a notched face (cad-core-013) | carried: the box |
| a bolt layout of one, `:count 1 off`, no pitch circle (cad-core-013) | carried: the box |
| the slanted-line solver order (cad-core-013) | carried: the box; not shown to be substrate, so no Appendix A line |
| a groove whose journal runs past the solid's ends (cad-core-014) | carried: the box |
| a view's extent at check from a made sub-assembly's last known box (cad-core-014) | carried: the box |
| a face sketch's frame on a merged face, and its sign (cad-core-015 F1, F2) | carried: the box |
| a `through` pocket cutting every solid in its way (cad-core-015 F3) | carried: the box |
| coplanar fused faces merging (cad-core-015 F4) | carried: the box |
| a mirror pair on an import (cad-core-015 F5) | carried: the box |
| a slot as a bolt layout (cad-core-015 F6) | carried: the box |
| a part wholly inside another has no balloon (cad-core-015 F8, cad-core-016 F8) | carried: the box; the bill lists it |

"The box": gap 11's 20 minutes, which ran to about 30, went to the three items the prompt names. Each carried item is
a change of its own, red first on its own example, and none was started.

## V&S Law 8 rows (docs/eop is the owner's)

- **Retire:** none. None of the five rows the table had at `608f04c` is closed by this item's steps, nor any of the twelve
  the owner's `d98162a` added during this run (the toolroom lathe's, T7). The T6.6 row's own list is
  the work order, and its closed items are in the table above.
- **Proposed new row (F5):** "A thread's callout in a part's own view or section | Refused at check (`NoCallout`): a
  callout is one instance's threaded interface seen side-on in a view of the assembly; a part's view dimensions the
  faces it draws and draws no designation | `dimension` (`cad-vocab`, drawing pack) | —". Covered by `threads.rs`
  `a_thread_callout_in_a_parts_own_view_is_refused_saying_why`.

## Files

- `crates/cad-engine/src/cache.rs`: `linked`, the assembly's key; its test.
- `crates/cad-board/src/interface.rs`: `Interface::in_datum`, `Interface::datum`; `check_pitch` takes the plane.
- `crates/cad-vocab/src/pack/interface.rs`: `expose` on a datum plane.
- `crates/cad-engine/src/parts.rs`:
  - a datum-plane interface's geometry;
  - a sub-assembly's pairs.
- `crates/cad-vocab/src/lexicon.rs`: the test counts `expose`'s five forms.
- `crates/cad-board/src/solve.rs`: the pressed-pair test.
- `crates/cad-board/src/assembly.rs`, `bom.rs`, `nested.rs`: `SubAssemblyFacts::pairs`; `PartFacts::assembly` boxed.
- `crates/cad-lower/src/assembly.rs`, `lib.rs`: `NestedPair`, `Assembly::nested`.
- `crates/cad-freecad/src/emit.rs`: the nested queries; its test.
- `crates/cad-engine/src/assembly.rs`: the nested pairs read back.
- `crates/cad-vocab/src/pack/drawing.rs`: callouts in a part's view refused at check.
- `crates/cad-mcp/tests/protocol.rs`: `ANSWER_WAIT`.
- Examples:
  - `drive-pulley.cad`: the groove on its mid-plane; `hub-end`.
  - `headstock.cad`: `drive-step`.
  - `lathe.cad`: `pulley-home`.
  - `carriage-cross-slide.cad`: the comment.
- Tests:
  - `crates/cad-engine/tests/`: `lathe_assembly.rs`, `cube_drawing.rs`, `headstock_layout.rs`, `sub_assemblies.rs`,
    `assembly_drawing.rs`, `headstock_mated.rs`;
  - `crates/cad-vocab/tests/`: `turned_datums.rs`, `threads.rs`.
- `public-api/budgets.txt`, `public-api/cad-board.txt`, `public-api/cad-lower.txt`.
- `conformance/1.1.4.facts`; `demos/lathe/README.md`.
- This receipt.

## Budgets

| Crate | Before → after | Why |
| --- | --- | --- |
| board-core | 167 → 167 | — |
| cad-board | 333 → **335** | gap 6: `Interface::in_datum`, `Interface::datum` |
| cad-engine | 63 → 63 | — |
| cad-freecad | 18 → 18 | — |
| cad-fusion | 14 → 14 | — (untouched) |
| cad-inspect | 3 → 3 | — |
| cad-lower | 7 → 7 | (`NestedPair` and `Assembly::nested` are fields of the document model, no hand-written function) |
| cad-mcp | 12 → 12 | — |
| cad-vocab | 81 → 81 | — |

Other baseline moves:
- **cad-board:** `SubAssemblyFacts::pairs`; `PartFacts::assembly` is now `Option<Box<SubAssemblyFacts>>`.
- **cad-lower:** `NestedPair` with its five fields, and `Assembly::nested`.

No cluster passes 12 names: `cad-lower`'s `api::assembly` is 10.

## Tests

**check-item passed** on its second run: the full suite **896 passed, 0 failed, 13 ignored** (891 at cad-core-017,
plus 5 new); conformance 48 examples, 0 differ; demos all green; both appendix `--check`s and the register test green.
The first run was red at its demos stage only (deviation 8).

- **New (5):**
  - `cache::tests::a_stored_assembly_run_is_answered_only_with_the_documents_it_linked` (cad-engine);
  - `turned_datums::a_face_is_exposed_on_a_datum_plane_and_nothing_else_is` (cad-vocab);
  - `solve::tests::a_pressed_pair_is_placed_along_its_axis_by_a_face_on_a_shoulder` (cad-board);
  - `cube_drawing::an_angle_between_two_edges_of_a_parts_view_is_read_back` (cad-engine, kernel);
  - `threads::a_thread_callout_in_a_parts_own_view_is_refused_saying_why` (cad-vocab).
- **Extended:**
  - `lathe_assembly`:
    - the pulleys' test reads the spindle's groove from its datum;
    - the build lists `pulley-home` solved and settled;
    - the contact test asserts the tailstock's and the headstock's own pairs.
  - the emitter's assembly test: a nested pair two deep.
  - `vocabulary_serves_every_word`: five `expose` forms. It was red from `608f04c`, the owner's `.dsl` edit.
  - `headstock_layout` and `sub_assemblies`: `drive-step` in the headstock's interfaces.
  - `assembly_drawing` and `headstock_mated`: the drive block they swap now includes `pulley-home`.
- **Removed:** none.

## Conformance moves

Recorded with the store on (`806a584`): +59, −9. Every moved line is a gap's.

| Gap | Facts moved |
| --- | --- |
| 6 | `drive-pulley`: `fcstd.Document.xml`, a new `fcstd.groove_plane.Shape.brp`, `interface.groove` (Face5 → Face1, the datum's face); and the lathe's copy of both documents |
| 6, 7 | `drive-pulley`: `interface.hub-end` new; liveness resolved 6 → 10; `kernel_budget` 1/200 repeated 1 → 2/200 repeated 0 |
| 7 | `headstock`: `interface.drive-step` new; liveness 101 → 102. `lathe`: the `assembly` dof line gains `pulley-home` |
| 10 | `lathe`: 23 nested pairs, each `interference.<a>.<b>` and its `.distance` (46 lines; the headstock's 10 pairs, the tailstock's 3, the carriage's 2, the feed's 3, the drive's 3 and its motor's 1, two deep, plus the two noted apart: spindle–cap-1 1.0, mount–pulley 2.0). `drive`: its motor's own pair (2 lines) |
| 6, 7, 10 | `lathe`: liveness resolved 86 → 91; `kernel_budget` 63/200 repeated 19 → 64/200 repeated 18 |
| F6 | none (a comment) |

## Gate timings (store on)

| Run | Time |
| --- | --- |
| check-step, step 0 (every assembly key new: cold) | 329 s |
| the lathe test file alone, store on: cold / warm | 168.8 s / 3.15 s |
| check-step, gap 6 / gap 7 / gap 10 / gap 11 / F2 | 270 s / 72 s / 376 s / 102 s / 6 s |
| check-item, run 1 (red at demos) / run 2 (green), both warm | 72 s / **58 s** |

check-item run 2's stage table:

| Stage | Time |
| --- | --- |
| impact map | 0 s |
| check-all (fmt 1, clippy 0, test workspace in test-release 30, cad-mcp unstored 11, ratchet 5) | 47 s |
| conformance | 6 s |
| demos | 2 s |
| substrate-map `--check` | 1 s |
| euler-catalogue `--check` | 2 s |
| register-test | 0 s |
| **total** | **58 s** |

Cold against warm, with the store on: cold, step 0's check-step took 329 s and the lathe file 168.8 s; warm, the
lathe file took 3.15 s and check-item 58 s. With the store off, cad-core-017's check-item took 805 s.

## Deviations (with reasons)

1. **Gap 7's red was not a solver red.** The prompt asked for red on the spindle's pulley. The joint reader and solver
   already placed a pressed pair along the axis by a face on a shoulder: the new board test passes on the solver as
   it was. What was red was the lathe: it could not write the mate, having no shoulder at the drive end and no hub
   face. The commit grows those two interfaces (standing ruling 3) and the mate. No solver code changed.
2. **Steps past the box:**
   - gap 7, about 35 minutes: three check-step runs, each red on an interface list the new `drive-step` lengthened;
   - gap 10, about 30: clippy's large-variant bound, and the drive's motor two deep needing subnames;
   - gap 11, about 30.
   Each was green when committed. The box was not used to start anything new.
3. **More than "check-step after each and nothing more":**
   - check-step ran red and again on gaps 6 (clippy, the ratchet, the lexicon test), 7 (twice) and 10 (clippy, the
     ratchet);
   - one cad-engine `--no-fail-fast` test run (about 10 minutes) during gap 7, to find every interface list
     `drive-step` moved at once rather than one gate run each;
   - kernel tests run by name while working.
   The full suite ran only in check-item.
4. **A red the owner's edit made.** `vocabulary_serves_every_word` counted four `expose` forms. It went red at
   `608f04c` and is fixed in gap 6's commit.
5. **Gap 13 not implemented** (the box). Analysed, with the predictor's missing branch named.
6. **The F1 red was reproduced in a scratch store**, `target/f1-red-store`: a fresh store, one test, cold. It failed
   at once, since the variant project's imported motor re-ran while its drive hit the store. I removed it after.
8. **check-item ran twice.** Run 1 was red at the demos stage alone. The headstock demo's README still stated
   liveness 101, which gap 7's `drive-step` made 102. Its tests, conformance and check-all were green. I fixed the
   README (`7aaa345`, a commit beyond one per step), checked every demo by `demos/run.sh all` and ran check-item again,
   green.
7. **Gap 6 on the spindle's pulley only.** The motor's pulley still offers its web's face, which lies in its groove's
   mid-plane. One part was asked for, and the belt row mates a datum's face with a face as it did two faces.

## Open questions

1. **REG-A3 against its ruled condition.** REG-A3 (the pulleys' keyway pockets) was accepted "under the REG-A1
   conditions: strictly inside, apart from every earlier cut". The keyway is sketched at z 18.3 and cut 4.3 down to
   z 14. That breaks into the Ø30 bore, whose wall at y ±4 stands at z 14.46. So no step of its evidence is apart from
   the earlier cut, and the row can never predict them.
   **Recommendation:** re-rule REG-A3 with the condition its steps meet: a rectangle along the axis cut from the bore
   into the hub, its floor across the bore's wall. Or retire it, and land REG-A1 and A2 next session.
2. **Gap 6, kinds on a datum plane.** Only `face` is admitted. A `shoulder` is also a plane, but it is sized by its
   largest circle, which a datum plane has none of.
   **Recommendation:** face only.
3. **The F1 key's reach.** A part run again now re-runs every assembly above it. That is correct, and it costs only
   on a cold part. The old-format assembly entries are dead, left for the prune rule (14 days).
   **Recommendation:** as is.
4. **The motor pulley's groove.** Move it onto its mid-plane too, for symmetry with the spindle's? Its facts would
   move, listed.
   **Recommendation:** yes, at T6.7's re-read of the demos, or never: it is not a gap.

5. **The V&S changed above the open item.** The owner's `d98162a` landed while check-item ran. It amends the V&S's
   Intent, adds 12 Law 8 rows and the T7 dispatch, and moves only the T6 exit row of T6's dispatch. Every step here
   was committed before it, and none of its rows names this item's work, so I read it as not changing T6.6 (AGENTS
   rule 12).
   **Recommendation:** confirm; if T6.6 is to be re-ruled against the new Intent, the third session starts from it.

## Findings for the next session

- Gap 13 (above), and gap 11's carried items, each red first on its own example.
- `check-step` stops at the first failing test binary, so a change that moves one fact across several files is found
  one gate run at a time. A `--no-fail-fast` of the touched crate before the gate saves runs. A tooling note, not a
  defect.
- In the conformance facts, the nested pairs are named with `'s` and spaces (`tailstock-1's quill-1`). Conformance is
  tab-separated, so this is safe. Any tool that splits a key on spaces would not be.

## Cleanup

- Removed:
  - the scratch store `target/f1-red-store` (step 0's red);
  - my probe directory `/tmp/g10`;
  - my gate logs under `/tmp`.
- Kept:
  - `target/` (11 GB; 617 GB free, so no `cargo clean`);
  - the shared store, `target/cad-run-cache` (262 MB, 4,000 entries; the old-key assembly entries are left to the
    prune rule).
- Not mine, left: `crates/cad-engine/target/zz-probe*` (dated 2025-10-25, an earlier session's).
- No databases; no worktrees.
