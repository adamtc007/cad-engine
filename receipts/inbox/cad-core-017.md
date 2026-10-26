## ID

cad-core-017, answering the T6.6 prompt (first-part gaps): dispatch `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, row T6.6
(the work order from cad-core-012..016), its rulings and standing rulings 1–6; the V&S "Explicit gaps (Law 8)" table and
Appendix A. Base: main at `dd33a54`, with the owner's `f50c48c` above it (`dimension`'s gloss admits `:kind angle` and
`:kind thread`, and the single-interface input form). Nothing pushed, signed or tagged. **This item stops part way, as
the prompt allows:** gaps 1–5, 8, 9 and 12 are closed; 6 and 7 stopped on a `.dsl` line and a ruling; 10 is half done;
11 and 13 were not reached.

## Done

| Gap | State | Commit | Red first on |
| --- | --- | --- | --- |
| 1. `dimension :kind angle` | **closed** | `86f0b92` | the carriage sheet: `dovetail-angle` refused (`NotOneOf`); now 63.43° read back |
| 2. `dimension :kind thread` | **closed** | `7c9266d` | the feed sheet: `thread-callout` refused; now `Tr16x4` across Ø16, 16 read back |
| 3. the shop's `t-slot` undercut along its throat | **closed** | `1a1aef2` | a probe plate: a post in the undercut added no volume (297200 against 297369.65) |
| 4. datum words on a turned cut face | **closed** | `56619c7` | `plane-at`/`mid-plane` on a turned shaft and a groove's walls: `Illegal(NoFace)` at check |
| 5. a dimension on a planar cut in a section | **closed** | `5f30289` | the bed's section: the front rail's wall refused C0052 `NotCut`; now 60 read back |
| 6. `expose` takes a datum plane | **stopped**: needs a `.dsl` line (OQ1) | — | — |
| 7. `pressed` located by a named shoulder | **stopped**: needs the form ruled (OQ2) | — | — |
| 8. `import … :as` keeps the named body | **closed** | `a596670` | `import "motor.step" :as stator` brought in both solids |
| 9. a belt that closes no loop; `:pcd` against the groove's floor | **closed** | `e29ff62` | an unmated motor's belt made; a pulley's `:pcd Ø118` accepted |
| 10. interference: contact vs overlap; a sub-assembly's own pairs | **half**: contact closed; own pairs **stopped** at the box | `f0fd506` | `InterferenceFacts` had no distance |
| 11. the list of small findings | **not reached** | — | — |
| 12. the run store's salt narrowed; a prune rule | **closed** | `fa879c7` | `check-step --self-test`: the salt and prune functions did not exist |
| 13. register v0.5's REG-A1–A3 rows | **not reached** | — | — |

Three further commits:
- `7ce0321`: conformance re-recorded;
- `06a02e8`: the gate's unstored crates keep their own kept directory with the store off;
- `cc45a6e`: the lathe demo's README brought to the build's facts.

### Where it stopped, for the next session

- **Gap 10, second half** (a sub-assembly's own pairs checked inside the parent's build). The parent asks the kernel
  only about pairs of its own links. A sub-assembly's pairs would need pairs between the links nested inside a
  sub-assembly's link, emitted and read back. That is a lowering change; I stopped at the box rather than start it.
- **Gap 11**: none of its items was started.
- **Gap 13**: the three Appendix B rows need the Euler-delta predictor to learn the "strictly inside, apart from every
  earlier cut" condition. Not started.
- **Gaps 6 and 7** wait on the owner (OQ1, OQ2).

### Each gap

1. **Angle.**
   - The board resolves the angle between two instances' faces seen edge-on in an assembly's view. Each face draws
     a line square to its normal in the view's plane. The board's number is the angle between the two lines where
     they meet, measured from that point out to each line's further end, as TechDraw's `Angle` measures two edges.
   - In a part's view, the angle is between two edges the view draws as lines.
   - Refused, `Unmeasurable::NoAngle`: parallel lines, a circle, or not two lines.
   - Lowered as `Type Angle`, `MeasureType Projected`, `References2D` the two view edges.
   - The view edges along each line are matched by overlap. An edge drawn on past the face (another instance's
     flank in line with it) reads the same angle.
   - Several edges drawing one curve (the cross-slide flush with the saddle at the end of its travel, both floors
     drawn) are one line of the drawing, read by the first the view names. Different curves are Ambiguous. (OQ5)
   - On the carriage's front view: `saddle-1.dovetail-floor saddle-1.dovetail … dimension :kind angle`, 63.43°.
2. **Thread callout.**
   - The owner's one-interface form: one instance's threaded journal or bore, seen side-on in an assembly's view.
   - Drawn across its two outline lines, at their ends on its side (by default the thread's start). Each end is the
     view's one vertex there.
   - Its number is the major diameter; its text the designation from the interface's `:thread` (`Arbitrary`,
     `FormatSpec`).
   - Refused, `Unmeasurable::NoCallout`: any other kind on one interface, an unthreaded interface, or one seen end-on.
   - The feed's sheet: `screw-1.screw feed-views front-of dimension :kind thread`, `Tr16x4`.
3. **T-slot.**
   - The undercut is sketched on the throat's floor, which is 12 × 100 on any face. A face sketch's frame runs along
     the face's longer side.
   - So `undercut-outline` now draws its rectangle 100 along that side and 22 across: along the throat. Before, it
     ran across the throat on the fixture plate's top.
   - The fixture plate's volume is the same either way.
4. **Datum words.** `plane-at` and `mid-plane` are legal wherever `face-of` names a face (a pad's, pocket's,
   revolve's, groove's or import's). Before, they needed a pad. Where the datum lies stays the kernel's to say, as on
   a pad's face: the plane midway between a groove's walls lies on the axis between them, at x 53.
5. **Planar cut.**
   - A plane face seen edge-on in a section, with no circle about its normal, is cut along the line where the two
     planes meet. The cut runs between the furthest points either way at which the section crosses the face's
     straight edges.
   - The bed's sheet gains `rail-wall`, from the bed's front to the front rail's inner side across `section-a`: 60.
8. **Named body.**
   - The engine reads an imported STEP's bodies by name (cad-inspect) and hands the names to the lexicon where there
     are several. `:as` brings in the body named so.
   - A name the file does not hold is refused at check, listing the names it does.
   - The lowering takes that solid: `Part.read(…).Solids[k]`, in the file's order. FreeCAD 1.1.4 reads the order as
     cad-inspect does; the fixture holds each body's volume and box to the hand values.
   - The fixture now writes `examples/motor.step`, the stator and the rotor each named by its import.
     `motor-stator.cad` and `motor-rotor.cad` import their bodies from it; the two one-body files are gone.
9. **Belt and pitch circle.**
   - A belt between two instances not yet joined, by other mates or the ground, is refused when written: C0088,
     `MateRefusal::BeltOpen`. The message says to mate each where it turns, then write the belt.
   - A face carrying `:pcd` must lie across the floor of a groove of that diameter: a cylinder of the shape about the
     face's normal, through its centre, running across its plane. Otherwise the interface is refused at check, by
     name.
10. **Contact.**
    - Each pair the kernel is asked about also reports `distToShape`. `InterferenceFacts` gains `distance` and
      `touching`.
    - Of the lathe's eleven asked pairs, nine touch and two stand apart: the drive 40 from the headstock, the feed 10
      under the tailstock.
12. **Run store.**
    - The salt is cad-lower's source, cad-freecad's `emit`, `run`, `worker` and `substrate`, the packs, and
      `substrate/`. It was every source file of cad-freecad, cad-lower and cad-vocab, plus the lockfile.
    - The gate prunes the store when it starts: runs unhit for 14 days, then all but the newest 2,000.
    - A store hit touches its run, so "untouched" means "not hit".

### V&S Law 8 rows proposed retired (`docs/eop` is the owner's)

| Row | Proposed | Test that now covers it |
| --- | --- | --- |
| Datum words (`mid-plane`, `plane-at`) on a turned cut face before the kernel speaks | retire | `cad-vocab/tests/turned_datums.rs` (both tests); `cad-engine/tests/datums.rs` `a_mid_plane_between_a_grooves_walls_lies_on_the_axis_between_them` |
| A dimension on a planar cut in a section (a wall's thickness) | retire | `cad-engine/tests/bed.rs` `the_bed_offers_its_ways_seat_track_and_feet_and_is_drawn` (`rail-wall`, 60) |

Proposed amendments (not retirements):
- **A thread's helix.** Its "drawings show the thread by its designation" now has its word: `dimension :kind thread`
  (`feed.rs`, `thread-callout`).
- **Appendix A observed fact (1.1.4):** `Part.read` of a STEP of several bodies gives `Solids` in the file's order,
  as cad-inspect reads them (`lathe_assembly.rs`, `the_placeholder_motor_is_the_fixtures`).

## Files

- **Gap 1:**
  - `crates/cad-board/src/drawing/{dimension.rs, in_view.rs}`, `crates/cad-board/src/drawing.rs` (tests);
  - `crates/cad-lower/src/{lower.rs, model.rs}`, `crates/cad-freecad/src/emit.rs`;
  - `crates/cad-vocab/src/{types.rs, problem.rs, pack/drawing.rs}`;
  - `examples/carriage.cad`, `crates/cad-engine/tests/{carriage.rs, lathe_assembly.rs}`;
  - `public-api/{cad-board, cad-lower}.txt`.
- **Gap 2:** the same drawing files, plus `crates/cad-board/src/{board.rs, lib.rs}`, `examples/feed.cad`,
  `crates/cad-engine/tests/feed.rs` and `public-api/budgets.txt`.
- **Gap 3:** `examples/shop.cad`, `crates/cad-engine/tests/library.rs`.
- **Gap 4:** `crates/cad-board/src/board.rs`, `crates/cad-vocab/tests/turned_datums.rs` (new),
  `crates/cad-engine/tests/datums.rs`.
- **Gap 5:** `crates/cad-board/src/drawing/in_view.rs`, `examples/bed.cad`, `crates/cad-engine/tests/bed.rs`.
- **Gap 8:**
  - `crates/cad-engine/src/library.rs`;
  - `crates/cad-vocab/src/{lexicon.rs, program.rs, pack/import.rs}`;
  - `crates/cad-lower/src/{lower.rs, model.rs}`, `crates/cad-freecad/src/emit.rs`;
  - `examples/{motor-stator.cad, motor-rotor.cad, motor.step}` (new), `examples/motor-{stator,rotor}.step` (removed);
  - `crates/cad-engine/tests/{lathe_assembly.rs, impact.toml}`;
  - `public-api/{budgets.txt, cad-lower.txt, cad-vocab.txt}`.
- **Gap 9:**
  - `crates/cad-board/src/{solve.rs, mate.rs, interface.rs}`;
  - `crates/cad-vocab/src/{problem.rs, pack/interface.rs}`;
  - `crates/cad-engine/tests/lathe_assembly.rs`;
  - `public-api/{budgets.txt, cad-board.txt}`.
- **Gap 10:** `crates/cad-freecad/src/emit.rs`, `crates/cad-engine/src/{outcome.rs, assembly.rs, conformance.rs}`,
  `crates/cad-engine/tests/lathe_assembly.rs`, `public-api/cad-engine.txt`.
- **Gap 12:** `scripts/{gate-lib.sh, check-step.sh}`, `crates/cad-engine/src/cache.rs`.
- **Also:** `conformance/1.1.4.facts`; `scripts/gate-lib.sh` (`unstored`); `demos/lathe/README.md`; this receipt.

**Budgets, line by line:**
- `cad-board` 327 → 332 (gap 2): `Dimension::on_interface` and `interface`, `InView::callout`, `Board::thread_at`,
  `resolve_callout`.
- `cad-board` 332 → 333 (gap 9): `Interface::check_pitch`.
- `cad-vocab` 79 → 81 (gap 8): `Lexicon::add_import_bodies`, `FeatureItem::import_body`.
- Every other line is unchanged.

No cluster line is new; the six review lines were there before.

**Lexicon:** 80 words. `git diff dd33a54 -- 'crates/cad-vocab/src/pack/*.dsl'` shows only the owner's `f50c48c` gloss
edit to `drawing.dsl`.

## Tests

check-item: **green, 805 s** (attempt 3, run store off; deviation 3).
- Stages: check-all 695 s (the workspace in `test-release` 678 s, cad-mcp unstored 12 s), conformance 69 s, demos
  38 s, substrate-map 1 s, Euler catalogue 2 s, register test 0 s.
- **891 passed, 0 failed, 13 ignored.** That is 882 + 9, each new and red first, or new with its example:
  - cad-board `drawing.rs`:
    - `an_angle_between_two_faces_seen_edge_on_is_resolved_in_the_view` (gap 1);
    - `a_threads_callout_is_resolved_across_its_outline_lines` (gap 2).
  - `library.rs`: `the_shops_t_slot_cuts_its_undercut_along_its_throat` (gap 3).
  - `turned_datums.rs` (new file, rule 7's test header): `a_datum_plane_on_a_grooves_wall_is_checked_before_the_kernel`
    and `a_datum_plane_on_a_turned_shafts_ends_is_checked_before_the_kernel` (gap 4), both red at `dd33a54`'s board.
  - `datums.rs`: `a_mid_plane_between_a_grooves_walls_lies_on_the_axis_between_them` (gap 4).
  - cad-board `solve.rs`: `a_belt_that_closes_no_loop_is_refused` (gap 9).
  - `lathe_assembly.rs`: `a_faces_pitch_circle_is_held_to_its_grooves_floor` (gap 9) and
    `the_lathes_pairs_touch_or_stand_apart_by_the_kernels_distance` (gap 10).
- Extended, each red first:
  - the carriage sheet test (`dovetail-angle`, gap 1);
  - the feed sheet test (`thread-callout`, gap 2);
  - the bed test (`rail-wall`, gap 5);
  - the motor fixture (`the_placeholder_motor_is_the_fixtures`, rewritten for one STEP of two bodies, gap 8).
- None removed. The ignored count is unchanged (check-exit's).
- **Conformance:** 48 examples, 0 facts differ. **Demos:** all green.

**Conformance moves** (`dd33a54` → `7ce0321`; 48 examples). Every moved fact is a gap's, 223 lines:

| Gap | Examples | + | − | What |
| --- | --- | --- | --- | --- |
| 1 | carriage | 6 | 2 | `dimension.dovetail-angle` 63.43; the drawing's document and DXF |
| 2 | feed | 6 | 2 | `dimension.thread-callout` 16, drawn `Tr16x4`; the drawing's document and DXF |
| 3 | fixture-plate | 68 | 68 | its documents, features' counts and STEP facts: the undercut along the throat (cad-core-013 ruling 3) |
| 5 | bed, lathe | 14 | 7 | `dimension.rail-wall` 60; the bed's drawing; liveness 42 → 45 and kernel calls 6 → 7 (bed), 83 → 86 and 62 → 63 (lathe) |
| 8 | motor, motor-stator, motor-rotor | 8 | 8 | the two parts' documents: each imports its body from `motor.step`. The bodies' inspect facts are unchanged |
| 10 | carriage, drive, feed, headstock, lathe, motor, spindle-in-shell, tailstock | 34 | 0 | `interference.<a>.<b>.distance` per asked pair, new keys; the existing interference facts did not move |

## Deviations (with reasons)

1. **Every check-step ran with the run store off** (`CAD_RUN_CACHE=off`), so every kernel build ran fresh.
   - With the store on, the lathe's tailstock and sweep tests failed (finding F1).
   - Under that override, cad-mcp's disk-reuse test failed every time, because the override also turned off the
     server's own kept directory, which that test tests. I ran cad-mcp under the gate's own environment after each
     check-step; it was green each time.
   - `06a02e8` (`unstored` unsets `CAD_RUN_CACHE`) fixes this for later runs.
   - In gap 12's gate, check-step stopped at that cad-mcp stage before its self-test stage, so I ran
     `check-step --self-test` standalone on the same content: green.
2. **More gate runs than the rule allows.** Gap 1's check-step ran six times while I found F1, with test runs with
   and without the store between. To test the cause, I deleted entries from this repo's own store under
   `target/cad-run-cache`: 4, then 574 written this session.
3. **check-item ran three times.**
   - Attempt 1, store on: red on the two lathe tests (F1).
   - Attempt 2, store off: check-all and conformance green; the demos stage red, because the lathe demo's README
     still stated the lathe's liveness from before gap 5. Fixed in its own commit.
   - Attempt 3: green (Tests).
4. **Commits beyond one per gap:** conformance re-recorded; the gate's `unstored` fix; the lathe demo's README. Each
   was gated by check-step.
5. **The 20-minute box.**
   - Gap 1 overran by about two hours: finding F1 and getting its gate green.
   - The others were each worked to green in roughly the box, not counting the 12–13 minutes of each store-off
     check-step. I did not keep exact times.
   - Gap 10's second half was stopped at the box.
6. **Gap 4's first red test was wrong.** I expected a datum on a groove's floor (a cylinder) to be refused at check.
   But planarity is never a check-time fact: on a pad's face as on a turned one, a datum on a curved face waits on
   the kernel. I replaced the test with a datum on a turned shaft's ends (the row's own example), red before the
   change.
7. **Gap 8 removes two committed files**, `examples/motor-stator.step` and `examples/motor-rotor.step`, which were
   the T6.5 fixture's. The fixture now writes `motor.step` and checks both bodies in it.
8. **Gap 10's distance is a new conformance key**, not a change to the existing interference fact line. So the old
   facts don't move.
9. **Gap 12 follows the ruling's list exactly.** That drops `Cargo.lock` and the `build.rs` files from the salt, and
   leaves out `cad-freecad/src/picture.rs` (OQ4).
10. **The sweep test's two `unwrap`s now print the build's failures.** That's how F1 was seen; it changes no
    assertion.
11. **A stale comment:** `examples/carriage-cross-slide.cad` still says the shop's T-slot cuts its undercut across
    the throat. The cross-slide cuts its own pockets, not the shop's word. I left the comment so its facts don't move.

## Open questions

1. **Gap 6, an owner `.dsl` edit:** `crates/cad-vocab/src/pack/interface.dsl` line 6, `:also-inputs [[(site edges)]
   [(site part)] [(site interface)]]` → `:also-inputs [[(site edges)] [(site part)] [(site interface)] [(site plane)]]`,
   with the gloss naming a datum plane. The checker's half is then this item's.
2. **Gap 7, which form?**
   - (a) A named value on `pressed`: `crates/cad-vocab/src/pack/assembly.dsl`, the `pressed` entry at line 62, gains
     `:optional [(against interface)]` (an owner edit).
   - (b) No word: a face-on-shoulder mate on a pressed pair places the instance along the axis, instead of only being
     verified as a second fastening.
3. **F1, the run store and the motor's sub-assembly.**
   - The evidence: with the store on, the lathe's variant builds (tailstock unplaced; carriage swept) replay stored
     sub-assembly runs. FreeCAD then reports `Assembly5#stator_1.LinkedObject: Time stamp changed on link
     Part18#stator_body` and `Reload partial document Assembly5`, and the bed's own drawing in the front view comes
     back empty. Its balloon is then refused (C0078).
   - Fresh runs pass; so did every store-off gate.
   - My reading: a stored assembly run links its part documents by time stamp. Those can come from a different run
     of the same content than the part runs the store keeps, as when two tests built them at once.
   - Should an assembly's key include the digests of the documents it links, or should tests heavy in sub-assemblies
     run unstored until then?
4. **Salt:** should `cad-freecad/src/picture.rs`, which emits the GUI renderer's script, be in it? It reaches FreeCAD,
   but not the stored headless runs.
5. **Gap 1, a Law 10 reading:** several view edges drawing one curve (two instances flush) are one line of the
   drawing, read by the first the view names. Different curves are Ambiguous. Accept?
6. **Gap 9:** a belt is checked when it is written, so it must come after the mates that join its ends. Accept the
   order as part of the check?

## R/T

Open questions raised: 6. Halt: no. A.12 bumps: 0. Appendix B checks added: 0.

## Findings for the next session

- **F1:** the run store's replay of a sub-assembly's documents (OQ3).
- **F2:** cad-mcp's `malformed_and_adversarial_messages_are_answered_and_a_valid_call_after_each` flaked twice under
  load. Mutations 180, 199 and 225 got no answer at 10–20 s; alone it passes in 0.17 s.
- **F3:** gap 10's second half (above).
- **F4:** the angle between two edges in a part's view is implemented but no kernel test draws one.
- **F5:** a thread's callout in a part's view, or in a section, is refused (`NoCallout`); only an assembly's view
  draws one.
- **F6:** `carriage-cross-slide.cad`'s comment on the shop's T-slot is stale (deviation 11).

## Cleanup

- Removed from this repo's own run store (`target/cad-run-cache`):
  - during diagnosis, the 4 partial-reload runs and then the 574 runs written this session (deviation 2);
  - at the end, the 4 partial-reload runs check-item's attempt 1 wrote under the current salt. They would answer the
    next session's gate wrongly.
- Removed `target/scratch-017`, a scratch design directory made and dropped while planning gap 8 (nothing was built in
  it), and my gate logs `/tmp/cad017-*`. The prune self-test removes its own `target/prune-self-test`.
- `target/` (10 GB) is kept: 624 GB free, over the 200 GB at which AGENTS asks for `cargo clean`.
- No other repository, database or worktree was touched.
