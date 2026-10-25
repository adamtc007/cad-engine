# cad-core-014 — T6.3, the feed: halted at step 0

## ID

cad-core-014, answering the T6.3 prompt (dispatch `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, row T6.3, the helical
row ruled at entry 2026-10-25; standing rulings 1–6). Started on main at `a36f8df`. **Halted before any code**,
on the prompt's own condition: "`:thread` is a named value on `expose`, not a word; if that cannot hold, stop and
ask." It cannot hold.

## Done

Nothing built or changed. I read the inputs and found the blocker:

1. **`:thread` on `expose` needs a `.dsl` change.** `expose`'s named values are declared in its pack
   entry, `crates/cad-vocab/src/pack/interface.dsl` line 9:
   `:optional [(nominal size) (fit fit) (count count) (pcd diameter) (at angle) (across length) (by length)]`.
   The checker refuses any key not on that list (`NamedWhy::Unknown`, proven by
   `a_definitions_named_values_are_checked_at_the_call` in `crates/cad-vocab/src/check.rs`). So
   `expose … :thread Tr20x4` is a check error today. Making it legal changes `interface.dsl`, which breaks the
   constraint that `git diff a36f8df -- 'crates/cad-vocab/src/pack/*.dsl'` is empty.
2. **No type for a thread designation either.** No value type carries a designation like `M16x2` or `Tr20x4`.
   The nearest, `fit`, is an ISO 286 class, and putting a thread there would be a silent reinterpretation, so I
   didn't. A `thread` type is checker code (Rust), not a word. But its slot on `expose` is item 1's `.dsl` line.
3. **No `thread` feature to read the pitch from.** The ruling says the pitch is "a fact of the part's `thread`
   feature". No such feature exists: the lexicon has no `thread` word. The spindle's `thread` is a `journal`
   segment of its turned profile named `thread` (`spindle.cad:6`, `25 mm journal :as thread`, Ø36, exposed as
   `thread-journal :kind journal :nominal Ø36 mm`). The quill and the clamp say the same in their headers: "a
   plain diameter named for the thread … the helix is not modelled". No part records a pitch anywhere. So the
   prompt's question of whether `thread` can say only metric designations doesn't arise. It says none.

## Files

- `receipts/inbox/cad-core-014.md` (this receipt). No other file is touched.

## Tests

None run, because no code changed. The suite stands at 1,700 as at cad-core-013. I didn't run check-step or
check-item: this commit is the receipt alone, and it reaches no crate, example or script.

## Deviations (with reasons)

1. **I didn't continue steps 1–n (the leadscrew, bearing blocks and half-nut).** Standing ruling 2 would let a
   session stop one step and carry on with the others, but this prompt names this case as "stop and ask", and
   the specific instruction wins. The blocks and a plain leadscrew don't need the thread, though. See OQ3.

## Open questions

1. **How is `:thread` admitted?** Three ways, for the owner to rule:
   - **(a) Owner edit (my recommendation).** The owner adds `(thread thread)` to `expose`'s `:optional` in
     `interface.dsl` and to its gloss, an owner edit like `:kind angle` at T6.6 entry. The session adds a
     `thread` value type to the checker (a designation literal, `M16x2` or `Tr20x4`: form, major diameter,
     pitch, and lead equal to the pitch for a single start). The pitch is then a fact of the designation, not of
     a feature. The lexicon stays at 80 words. The ruling's "read from the part's `thread` feature" becomes
     "read from the interface's designation, checked against its nominal diameter".
   - **(b) A `thread` feature word, under rule 2.** Signature `( faces :designation thread -- solid )`; gloss
     "mark a journal's or bore's faces as threaded to a designation, a cosmetic thread: the helix not
     modelled, the pitch a fact"; example `screw.span face-of thread :designation Tr20x4 :as screw-thread`.
     `expose :thread` then reads its pitch from that feature. This is word 81, and `expose` still needs (a)'s
     slot.
   - **(c) Leave the thread in the interface's name only, with no check**, and the helical row waits. I don't
     recommend this: the row's legality is the thread fact.
2. **Where does the leadscrew's line go?** I read it from the files: the track runs y 60–180, its floor at
   z 110 (the bed's base 30 + 80). The carriage's `nut-seat` is the underside of the saddle's boss: carriage
   frame x 40–80, y 100–140, z 0, so on the lathe x 320–360, y 120 centre, z 140, the way's level. The seat is
   the top of the half-nut, so the screw's axis can't be at 140 itself: it has to lie in the 30 between the
   floor (110) and the seat (140). A Ø20 screw on axis z 125 leaves a nut 28 tall (140 to 112) with walls of
   5 over and 3 under the thread, 2 clear of the floor. That is tight but legal. A Ø16 screw (M16x2 or
   Tr16x4) on axis z 126 leaves 6 over and 6 under. Rule the axis height and the diameter. (Tr20x4 is a real
   leadscrew; at this bed's proportions Tr16x4 is the comfortable fit.)
3. **Should steps 1–2 go ahead while (1) is ruled?** The leadscrew turned without its thread (journals both
   ends, the span named), the two bearing blocks bolted in the track (the bed growing a bolt pattern at each
   end under rule 3), and the screw revolute `about x` all need no new slot. The half-nut and the lathe's loop
   need the helical row.

---

# cad-core-014, resumed — T6.3, the feed (on the rulings on the halt, 7dad3f8)

## ID

cad-core-014 (the same receipt, appended: the halt above stands as written), answering the T6.3 prompt as amended by
the rulings on cad-core-014 (dispatch `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, row T6.3 and "Rulings on cad-core-014";
standing rulings 1–6; V&S "Joints by mate pair", the helical row and the Law 8 row for the unmodelled helix). Resumed
on main at `7dad3f8`; the owner's AGENTS rule 17 (`1c80926`) landed meanwhile and is kept: no housekeeping outside
this repository.

## Done

Seven commits, each check-step green before it: `e2c5cfa` (step 0), `ff2fc6e`, `e7089a8`, `ee81d61`, `968e8ed`,
`134c28a`, `7f350cb`. check-item passed once, at `7f350cb`: 1,728 passed, 0 failed, 26 ignored (debug and release); conformance 40
examples, 0 facts differ; Appendices A and B current; the register OK; 989.9 s in all.

**Step 0, the `thread` value type and the helical row (`e2c5cfa`).**
- The owner's `(thread thread)` on `expose` has its type. A designation is `M<major>x<pitch>` or `Tr<major>x<pitch>`
  (cad-board `Thread`: `parse`, `designation`, `major`, `pitch`). Anything else is refused with both forms named;
  a pitch or major diameter of 0 is refused too.
- `:thread` is admitted on `journal` and `bore` only. On any other kind, `expose` takes no `:thread`; on a tbd part
  it is refused as for one. The designation's major diameter is checked against the nominal: `Tr16x4` at Ø20 is
  refused.
- An assembly's outward interface carries its instance's thread. A thread written there is checked against it
  (ExposedMismatch).
- The joint reader's row: a journal in a bore, both threaded alike, is `Mating::Threaded`
  (`journal-threaded-in-bore`), a helical joint (5). The thread is a fact of the mate (`Mate::thread`), and its pitch
  is the lead.
- Threads that differ are refused at check with **C0087** (`a Tr16x4 thread does not run in a M16x2 one: …`), and
  `codes.rs` holds the code to that one problem. A thread in a plain bore runs as a journal in a bore.
- The mobility report prints the coupling: `along x by 4 mm per turn about x`, or `along the axis by … per turn
  about the axis` where the axis is no frame axis. `Mobility::freedoms` now returns owned strings (the lead is a
  fact of the mate), and `InstanceDofFacts.freedoms` is `Vec<String>`.
- **The helix is not modelled (Law 8).** A threaded journal or bore is a plain cylinder at the major diameter, and
  the thread is its nominal. The model has no thread form and no flank. It also has no phase: where along a turn the
  nut stands is not a fact, so a nut placed by hand along the screw is held to the axis, never to a turn.

**Step 1, `feed-leadscrew.cad` (`ff2fc6e`).** Turned about x, left to right:
- journal-left, Ø12 × 50 g6;
- the thread's start, a Ø16 shoulder;
- the threaded span, Ø16 × 480, `:thread Tr16x4`;
- journal-right, Ø12 × 50 g6;
- the handwheel's end, Ø10 × 30 with a 1 mm flat for the set screw.

The journals are **Ø12**, my choice: they leave the Ø16 thread a 2 mm shoulder each side to bear on the blocks.
Tr16x4 is trapezoidal, Ø16 major, 4 pitch, single start, so 4 mm of travel per turn. The lexicon says both forms;
this is the trapezoidal one. Exposed: `journal-left`, `thread-start`, `screw` (the thread on it alone),
`journal-right`, `handwheel-end`. Volume by hand 110053.0285 = kernel.

**Step 2, `feed-bearing-block.cad` and the bed (`e7089a8`).**
- The block is 40 × 60 × 28, bored Ø12 H7 end to end with four Ø9 bolt holes through it, 24 × 48. Exposed: `foot`,
  `bolts`, `bore`, `thrust-face`.
- The bed grows a tapped M8 pattern (Ø6.8, 15 deep, 24 × 48) in the track's floor under each block (T6 rule 3, one
  blind-bore line and one expose line each, the reason in a comment): `left-track-bolts` at x 40, `right-track-bolts`
  at x 560.
- Volume by hand 55550.9744 = kernel.

**Step 3, `feed-half-nut.cad` and the saddle (`ee81d61`).**
- The nut is 40 × 40 × 28, bored Ø16 end to end, the bore exposed `nut` with `:thread Tr16x4`. Its top is `seat`,
  with four Ø6.6 bolt holes through it on 28 × 28 (`bolts`). It is modelled whole, as the engaged nut; the split and
  its lever are not drawn.
- The saddle grows four tapped M6 holes (Ø5, 12 deep) up into its boss from the seat (T6 rule 3), exposed
  `nut-bolts`, which the carriage exposes outward.
- Volume by hand 32925.7851 = kernel; the saddle 632922.5222 = kernel.

**Step 4, `feed.cad` (`968e8ed`).** A sub-assembly drawn in the lathe's frame, so in the lathe it stands where it is
drawn.
- The left block is placed at (20, 120, 126) and grounded. The right block is placed at (540, 120, 126) and grounded
  too: it is bolted down by the same track, and the feed's frame has no bed for it to be mated to.
- The screw runs in the left block (journal-in-bore, its thread's start on the block's inner face): revolute,
  `screw-1 about x`. Its journal in the right block closes a loop and is verified `consistent`, not solved, as the
  headstock's second bearing is.
- The half-nut is on the screw by the helical row, placed at x 320, its nominal along the one freedom.
- The drawing:
  - the bill: block ×2, screw, nut;
  - four balloons;
  - A3 at 1:5;
  - `screw_section`, a section through the screw's axis seen from below the top view, the thread in it;
  - `centre-height` 16 and `seat-height` 30 above the feet, both read back;
  - `feed.dxf`.
- **The lead is not dimensioned.** No `:kind` says a thread's pitch, and with the helix not modelled there is no edge
  to measure it by (P2).

To get here the board needed a fix, red first: **a grounded instance is a root of the mate tree, never a child.**
Before it, the tree read the right block as the screw's child, and the check refused it as placed by hand and by its
mates (C0072).

**Step 5, the lathe (`134c28a`).**
- The tbd feed (its envelope, `mount` and hand place) is replaced by `part "feed.cad"`.
- `feed-1.left-foot` sits on `bed-1.track` with `feed-1.left-bolts` on `bed-1.left-track-bolts`: fixed, solved at
  (0, 0, 0).
- `feed-1.nut-seat` sits on `carriage-1.nut-seat` with `feed-1.nut-bolts` on `carriage-1.nut-bolts`: the loop, both
  mates verified `consistent` (see Loop handling).
- Red: the carriage placed at x 300 is refused at `nut-bolted` (C0070, a hole off the hole it is bolted to).
- No pair interferes at the nominal. One tbd is left, the drive.

**Step 6, conformance and the demos (`7f350cb`).** Conformance is re-recorded: 40 examples, 4508 facts, of which 456
are new, 63 changed and 3 gone, listed below. `demos/lathe/README.md`, the demos index and the README's lathe row
follow; `demos/run.sh lathe` is green.

### The mobility reports

**Feed:** mobility 2, the ledger after each mate 8, 7, 7, 2. Every mate is solved or verified.

| Instance | Freedoms |
| --- | --- |
| `left-block-1` | 0 (grounded) |
| `right-block-1` | 0 (grounded) |
| `screw-1` | 1, `about x` |
| `nut-1` | 1, `along x by 4 mm per turn about x` |

**Lathe:** mobility 8, 1 pending (was 14 with 2).

| Instance | Freedoms |
| --- | --- |
| `bed-1` | 0 |
| `headstock-1` | 0 |
| `tailstock-1` | 1, `along x` |
| `carriage-1` | 1, `along x` |
| `feed-1` | 0 |
| `drive-1` | 6, pending (tbd) |

### The derived numbers

All in the lathe's frame, confirmed from the files and the kernel.

- **The track:** y 60 to 180 between the rails (front rail y 0–60, rear y 180–240). Its floor is z 110, the bed's top
  (base from 30, 80 deep).
- **The carriage's `nut-seat`:** the saddle boss's underside, carriage frame x 40–80, y 100–140, z 0. On the lathe,
  with the carriage at its nominal (280, 0, 140), that is x 320–360, y 100–140 (centre 120), z 140.
- **The leadscrew:** axis y 120, z 126 (the ruling). Its box is x 10–620, y 112–128, z 118–134.
  - journal-left x 10–60;
  - the thread's start x 60;
  - the thread x 60–540 (480);
  - journal-right x 540–590;
  - the handwheel's end x 590–620, 20 past the bed's end.
- **The half-nut:** x 320–360, y 100–140, z 112–140. Its wall is 6 over the thread (134 to 140) and 6 under it (112
  to 118), and its underside is 2 above the track's floor.
- **The thread start:** the thread starts at x 60, so the nut's bore at x 320–360 is on the thread 260 to 300 from its
  start, and 180 short of its end.
- **The bearing blocks:** left x 20–60, right x 540–580, each y 90–150, z 110–138. The bore's axis is at 126 with 6 of
  wall over it and 10 under. The left block's top is 2 under the headstock's seat block (z 140), which spans x 0–220
  over the track.
- **Clearances:** the screw (y 112–128) is 32 clear of the carriage's tongue (y 60–80) and 32 of the tailstock's
  (y 160–180); the blocks, y 90–150, are 10 clear of each.
- **Fits:** the screw's journals run Ø12 H7/g6 (a clearance fit, by the board's ISO 286 table). The thread is Tr16x4
  on Tr16x4, so its "fit" is the designation's.
- **Travel:** at the nominal the carriage stands 30 clear of the headstock and 20 of the tailstock (T6.2), so it can
  run 50 along the bed: 12.5 turns of the handwheel at 4 mm per turn. The nut, x 290 to 340 over that run, stays on
  the thread (60–540) throughout.
- **Volumes:** the feed's volume 254080.7624 is its four parts' sum (2 × 55550.9744 + 110053.0285 + 32925.7851). The
  lathe's box grows x 830 → 850 (the handwheel's end at 620) and its volume to 27700806.2870.

### The loop handling

- **The lathe's loop.** The tree places outward from the grounded bed, and the bed's pairs come first, so the
  headstock (fixed), the tailstock (prismatic), the carriage (prismatic) and the feed (fixed) are each the bed's
  child. The pair (carriage-1, feed-1), face + bolts, joins two instances the tree has already placed by other paths.
  Its two mates are therefore redundant: never counted in the ledger, never used to place, and verified where the tree
  put both ends. The seat plane meets the boss at z 140, and the four bolts land on the boss's four tapped holes at
  x 326 and 354, y 106 and 134. Both are `consistent`. A carriage 20 off its nominal is `Inconsistent`, and the check
  refuses it (C0070).
- **The feed's own loop.** The screw–right-block journal is closed through the ground, now that a grounded instance
  is always a root: verified `consistent`, the two bores coaxial.
- **How the report shows the freedom shared across the loop: it does not.** The lathe's report reads `carriage-1
  along x` and only that; the feed, a rigid unit seen from the lathe, has 0. The coupling is in the feed's own report
  (`nut-1 along x by 4 mm per turn about x`), and the loop mates say only that the carriage meets the nut at its
  nominal. The count is right because the feed is nested: seen from the lathe, the screw's turn and the carriage's
  slide are one freedom, which the lathe's ledger counts once, on the carriage. A reader cannot see from the lathe's
  report alone that the slide is driven. That is rule-2 proposal P1, a report change and not a word.

### Rule-2 proposals (none added; the lexicon is 80, `git diff 7dad3f8 -- 'crates/cad-vocab/src/pack/*.dsl'` empty)

- **P1, the report across a loop (a report change, no word).**
  - **Trigger:** a loop mate joins an instance with a freedom to an interface that a sub-assembly exposes from an
    inner instance with a helical freedom.
  - **What changes:** the outer report names the coupling, e.g. `carriage-1 along x, by 4 mm per turn of feed-1's
    screw-1 about x`. The ledger counts it once.
  - **What it needs:** the exposed interface carries its inner instance's joint (the sub-assembly's facts already
    hold its `each`).
  - **Degrees of freedom unchanged:** 1.
- **P2, a thread's callout on a drawing (a `:kind` value, like T6.6's `angle`; the gloss is the owner's edit).**
  - **Form:** `dimension :kind thread` on one threaded interface in a view.
  - **What it draws:** the designation as a leader note (`Tr16x4`, read from the interface's nominal), the pitch named
    by it.
  - **Prediction:** the board predicts the text from the interface, and the kernel's drawn note is read back.
  - **No geometry:** there is none to measure, because the helix is not modelled.
  - **Effect:** it would let the feed's drawing say its lead.

### T6.6 findings (worked around here, not closed)

1. A groove whose journal runs past the solid's ends is Ambiguous at check (`{Face7} or {}`); the bores are turned
   flush.
2. A second fastening on a pair already fixed cannot be a mate: the right block's bolts on `right-track-bolts` would
   take the (bed-1, feed-1) pair past 6. Verified-on-the-same-pair, as a loop's mates are, would let it be said and
   checked; today the bed's pattern is offered and not mated.
3. At check a view's extent is predicted from tbd envelopes only. A made sub-assembly's box is known only from its
   build, so a drawing's title-block warning at check now sees the drive's envelope alone. The A4 probe in
   `assembly_drawing.rs` had to move: its group goes from 65, 50 to 90, 20, where at check only the right view runs
   over the title block, but the build puts the front and top over it too. The test now asserts the right view among
   the build's warnings. The content-hash cache of rule 3(c) could give the check a made part's last box.
4. The outcome's `InterfaceFacts` (and so the MCP answer and the conformance facts) do not carry an interface's
   thread. It is on the board (`Interface::offer().thread`) and on the mate, but a reader of the facts sees only the
   mating name.
5. The thread's phase (Law 8, as ruled): a nut placed by hand along the screw is held to the axis and never to a
   turn.

## Files

| Kind | Files |
| --- | --- |
| Board | `crates/cad-board/src/{interface.rs, assembly.rs, lib.rs, mate.rs, solve.rs}` |
| Checker | `crates/cad-vocab/src/{types.rs, check.rs, problem.rs, pack/interface.rs, pack/assembly.rs}` |
| Engine | `crates/cad-engine/src/{outcome.rs, assembly.rs}` |
| Examples, new | `examples/feed-leadscrew.cad`, `feed-bearing-block.cad`, `feed-half-nut.cad`, `feed.cad` |
| Examples, edited | `examples/bed.cad` (the track's bolts), `carriage-saddle.cad` (the nut's bolts), `carriage.cad` (`nut-bolts` exposed), `lathe.cad` (the feed) |
| Tests, new | `crates/cad-vocab/tests/threads.rs`, `crates/cad-engine/tests/feed.rs` |
| Tests, edited | `crates/cad-vocab/tests/mates.rs`; `crates/cad-engine/tests/{bed, carriage, tailstock, lathe_assembly, bom, outline, assembly_drawing}.rs` |
| Records | `public-api/{budgets.txt, cad-board.txt, cad-engine.txt, cad-vocab.txt}`, `conformance/1.1.4.facts`, `demos/lathe/README.md`, `demos/README.md`, `README.md` (the lathe row) |
| This receipt | `receipts/inbox/cad-core-014.md`, appended |

## Tests

check-item passed once at `7f350cb`. Its stages: the full suite in debug and release (1,728 passed, 0 failed, 26
ignored); conformance (40 examples, 0 facts differ); `substrate-map` (Appendix A current); `euler-catalogue` (Appendix
B current); the register's tests (15 OK). Total 989.9 s (`/usr/bin/time`, real). The scripts print no per-stage timing
table yet (rule 3(f) is not in them), so the total is the number this receipt states. The suite went from 1,700 to 1,728 (+28: the 14 new tests, each in debug and release) passed. The new tests,
each run in debug and in release:

| Crate | Tests |
| --- | --- |
| cad-board unit | `a_thread_is_read_from_its_designation`, `a_thread_in_a_thread_alike_is_helical_and_threads_that_differ_are_refused`, `a_nut_on_a_screw_travels_by_the_lead_per_turn`, `a_shaft_in_two_grounded_blocks_is_placed_by_the_first_and_verified_in_the_second` (red before the grounded-roots fix) |
| cad-vocab `threads.rs` | the thread offered, refused four ways, C0087 |
| cad-engine `feed.rs` (kernel) | the helical row on two small parts; the leadscrew, the block and the half-nut; the feed's mobility; its drawing |
| cad-engine `lathe_assembly.rs` (kernel) | `the_feed_lies_in_the_track_and_its_nut_meets_the_carriage`, with its red at x 300 |

No test was removed. One was renamed (`the_lathe_checks_clean_but_for_its_two_tbd_sub_assemblies` →
`…_its_tbd_drive`), and one assertion was relaxed (finding 3).

**Conformance moves** (`7f350cb`; 456 new, 63 changed, 3 gone; no other example moved):

| Example | New | Changed | Gone | What moved |
| --- | --- | --- | --- | --- |
| feed | 185 | — | — | the new example |
| feed-bearing-block | 65 | — | — | the new example |
| feed-half-nut | 64 | — | — | the new example |
| feed-leadscrew | 51 | — | — | the new example |
| bed | 32 | 15 | — | interfaces `left-track-bolts` and `right-track-bolts` and their holes; volume 16166194.4610 → 16161836.4437; faces, seams and counts; liveness 31 → 37 |
| carriage-saddle | 16 | 12 | — | `nut-bolts`; volume 633865 → 632922.5222 |
| carriage | 15 | 15 | — | `nut-bolts`; the saddle's facts; volume 957215.5636 → 956273.0858 |
| lathe | 28 | 21 | 3 | mobility 14 → 8, pending 2 → 1, the four feed mates, `feed-1`'s box and volume, `body.bbox` x 830 → 850, volume 27452026.0196 → 27700806.2870, liveness 43 → 57 resolved and 4 → 2 pending, kernel budget 40 → 48. Gone: `interface.mount` and the tbd feed's two envelope documents |

**Budgets, line by line:**

| Crate | Budget | Note |
| --- | --- | --- |
| cad-board | 316 → **322** | `Thread::{parse, designation, major, pitch}`, `Interface::with_thread`, `Mate::thread` |
| board-core | 167 | unchanged |
| cad-engine | 62 | unchanged; `InstanceDofFacts.freedoms` changed type, baseline regenerated |
| cad-freecad | 18 | unchanged |
| cad-fusion | 14 | unchanged; untouched, Fusion parked |
| cad-inspect | 3 | unchanged |
| cad-lower | 7 | unchanged |
| cad-mcp | 12 | unchanged |
| cad-vocab | 79 | unchanged; `Ty::Thread` and `NamedWhy::NotAThread` are variants |

**Clusters:** cad-board's `interface` module goes from 7 to 8 names, under 12. The review lines past 12 are the ones
that already stood (cad-board `board_core::api` 17, `kinds` 16, `assembly` 15; cad-engine `outcome` 29; cad-lower
`model` 34; cad-vocab `check` 17); none grew.

## Deviations (with reasons)

1. **Two interfaces beyond the prompt's lists:** the leadscrew's `thread-start` and the block's `thrust-face`. A
   journal in a bore alone is cylindrical (`along x` and `about x`), and the revolute joint the prompt names needs a
   face across the axis: the shoulder on the block's end, as the spindle's `seat-1` is on its shell.
2. **The blocks and the nut are drawn in their own frames** with the bore on x, so the bore can be turned out about it
   (`groove :about x`). The feed is drawn in the lathe's frame and places them by hand: the blocks grounded, the nut
   at its nominal along the helical freedom.
3. **The right block is grounded in the feed, and its bolting is not a lathe mate.** The feed has no bed, and in the
   lathe the right block's bolts would be a second fastening on the pair the left already fixes (finding 2). The prompt
   expected the screw's second journal to be verified, not solved, and it is.
4. **The board changed: grounded instances are roots of the mate tree.** This is a solver fix the feed needed, red
   first, and it moved no recorded fact.
5. **`Mobility::freedoms` returns owned strings**, and `InstanceDofFacts.freedoms` is `Vec<String>`, a public-surface
   change with its baselines regenerated. A helical freedom carries its lead, which a `&'static str` cannot.
6. **The lead is not dimensioned** (P2). The drawing dimensions the centre's height and the seat's instead, both read
   back.
7. **The saddle grew `nut-bolts`** (T6 rule 3) so that the nut's seat can be face + bolts, fixed, as the prompt asks.
   The saddle's, the carriage's and the lathe's facts move, as listed.
8. **The journals are Ø12** ("or as you judge"), and the bores H7 for a g6 running fit.
9. **The A4 title-block probe moved** and its build half was relaxed (finding 3). The feed's design took away the tbd
   envelope the check had predicted the right view from.
10. **check-step ran as the script is written**, tests in debug. Rule 3(a) now says every tier runs in release, but
    the scripts are not yet changed and the gate is the gate. The touched tests were run by name with each step.
11. **The 20-minute box was not reached.** Step 0 ran 19:30 to 19:47; every later step finished in under 20, check-step
    included (about 3 minutes each).
12. **Cleanup (`~/dev/AGENTS.md` and rule 17):** nothing needed cleaning. 625 GB is free (over the 200 GB line), so `target/` is kept for the next build. No database
    was touched, no worktree made, and nothing outside this repository was touched (rule 17).

## Open questions

1. **P1:** should the lathe's report name the carriage's slide as driven through the loop (`carriage-1 along x, by 4
   mm per turn of feed-1's screw-1 about x`), or is the feed's own report the right place for the coupling?
2. **P2:** `dimension :kind thread`, a designation callout, to say the lead on a drawing: rule it alongside T6.6's
   `angle`?
3. **Finding 2:** should a second fastening on a pair already fixed be a verified mate, as a loop's are, so that the
   right block's bolts can be said and checked?
4. **Is modelling the half-nut whole right** (the engaged state, as T6.2's tool post is the clamped state), or should
   the split nut and its lever be a part with a freedom of its own (engaged / disengaged) at T6.4?
5. **Finding 4:** should `InterfaceFacts` carry the thread designation (a recorded fact per threaded interface, moving
   the facts of the four feed examples)?
