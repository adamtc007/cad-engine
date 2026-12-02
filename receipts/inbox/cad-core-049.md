# cad-core-049 — T8.8, the conceptual level: a design that folds, two alternatives against the same limits

## ID
cad-core-049 · branch `main` · commits:
- slice 0 `86f6f29`
- slice 2 `32cfc2c`
- slice 3 `bae2ddf`

This receipt is committed after them. Pushed: no. Parent: T8 dispatch row **T8.8** and "Rulings on cad-core-048" (all six).

## Done
- **Slice 0: check-step's self-test is green.**
  - `impact.py --self-test`'s two cad-fusion cases are corrected at their cause (ruling 1). Since T5.5, `crates/cad-engine/examples/conformance.rs` names `cad_fusion`. So `dev_tests` gives no by-name narrowing, and an edit to cad-fusion runs cad-engine whole.
  - The self-test now asserts that, with its reason: `dev_tests` is `None`, conformance.rs names it, and the reach is cad-fusion plus cad-engine whole plus rule 8.
  - **The rule is not weakened.** The by-name narrowing stays proven on the live dev edge: an edit to cad-engine's source runs cad-freecad's `render` test by name, not cad-freecad whole.
- **Slice 2, the words** (`brief.dsl`, `brief.rs`, placing in `brief/boxes.rs`):
  1. **Released.** `connect proa.ama-sockets :released :when folded`. In that state the connection places nothing and is not verified; it is reported as `released`.
  2. **Turned.** `connect proa.hull-sockets :turned 90 deg :about z … :when folded`, in quarter-turns.
     - The part the connection comes from stands turned from how it stands on the part it goes to.
     - Its extents swap, so a box stays a box.
     - Turns compose along the placing: the axes are tracked as a permutation of x, y and z.
     - A connection verified against boxes that stand otherwise is reported `misaligned`.
     - Anything but a multiple of 90 deg is refused with its reason.
  3. **Several off.** `define … :kind part :off 2 :spaced 3700 mm :along length [:handed]` places that many boxes.
     - The copies stand evenly about where the landing puts the row.
     - With `:handed` (see deviation 2), the copies past the middle are the mirror of those before. A place along the row is then towards its middle.
     - Two rows are joined copy to copy.
     - A row's clear space between copies is reported.
  4. **Two named connections between one pair are allowed** (ruling 3). The refusal is gone.
- **Slice 3, side by side.** `Concept::side_by_side`: for each state, each limit, and each alternative's verdict. The report prints a `side by side` block per state where more than one alternative is weighed, with a connections line and one line per limit.
- **The proof** (`conceptual_brief.rs`, `FOLDS`) is green, with no figure adjusted. Results against the expectations below.
- **No stop condition was met.**
  - Placing is plain arithmetic: no kernel, no solver, quarter-turns only.
  - `proa-brief.cad` and its five verdicts are unchanged, and no facts file changed: conformance gave t6 53, toolroom 49 and proa 19 examples, 0 facts differ.
  - Slice 0 corrects the expectation and keeps the rule.
  - Nothing changed in cad-engine or cad-board, and nothing under `examples/`.

## Against what was expected, plainly
- **one-piece: folded width not met, as cad-core-048 found.** As expected: 5800 mm, by 3250. The ama-socket does not close by 0, 3250 and 200 mm.
- **twin-jointed: every connection that is not released closes.** As expected.
  - Folded: hull-sockets, elbows and ama-clamp each place their boxes, and ama-sockets is released.
  - Sailing and folding: every connection places its box or closes. The second ama-side socket closes on the ama the first one placed.
- **twin-jointed: the folded width limit has a verdict.** It does: **not met, 2700 mm against 2550, by 150.** This is the finding, and it differs from what the V&S's working assumption hopes for.
  - Folded, each pair of halves lies flat and side by side against the seat pod's ama-side face (y 2000): the inner half at y 2000..2200, the outer half beside it at 2200..2400.
  - The ama's outer edge, clamped under the pod, is at y 2250. So the halves stand 150 past it.
  - The 4.1 width budget is already spent exactly by the lee pod 300 + hull body 1100 + seat pod 900 + ama 550 − overlap 300 = 2550. The folded halves need 400 mm outboard of the pod, and the budget leaves 250.
  - Not adjusted. With these figures, it would be met if each half were at most 125 mm across instead of the chosen 200. It would also be met if the halves stacked one above the other instead of side by side; the V&S says flat (4.2).
- **The gap between the two elbows is reported: 394 mm.**
  - It is the clearance between the two copies of each half: `clear  …inner-half: 394 mm between copies`, the same for the outer half.
  - The V&S says "about 0.2 m to spare". The difference comes from the pivot: here each half turns about its socket's axis under the centre of its 200 mm end, so it reaches 1753 − 100 = 1653 from the socket. 3700 − 2 × 1653 = 394.
  - The V&S counts 1.74 m from the socket to the elbow. Measured that way, 3700 − 2 × 1753 = 194.

## The proof's brief, in full (`conceptual_brief.rs`, `FOLDS`)
```
define  proa :kind product
define  proa.sailing :kind state
define  proa.folding :kind state
define  proa.folded  :kind state
define  proa.main-hull :kind part :envelope 8000 mm 1100 mm 1200 mm
define  proa.main-hull.lee-pod  :kind part :envelope 2400 mm 300 mm 600 mm
define  proa.main-hull.seat-pod :kind part :envelope 4000 mm 900 mm 600 mm
define  proa.ama :kind part :envelope 6000 mm 550 mm 600 mm
define  proa.main-beam :kind assembly
define  proa.main-beam.one-piece :kind alternative
define  proa.main-beam.one-piece.beam :kind part :envelope 200 mm 3500 mm 200 mm
define  proa.main-beam.twin-jointed :kind alternative
define  proa.main-beam.twin-jointed.inner-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2 :spaced 3700 mm :along length :handed
define  proa.main-beam.twin-jointed.outer-half :kind part :envelope 200 mm 1753 mm 200 mm :off 2 :spaced 3700 mm :along length :handed
connect proa.main-hull.lee-pod :to proa.main-hull :as lee-pod-joint :on front :from back :at 0 mm 300 mm
connect proa.main-hull.seat-pod :to proa.main-hull :as seat-pod-joint :on back :from front :at 0 mm 300 mm
connect proa.main-beam.one-piece.beam :to proa.main-hull.seat-pod :as beam-socket :on back :from front :at 0 mm 0 mm
connect proa.beam-socket :allows turn :about z :when folding
connect proa.main-beam.one-piece.beam :to proa.ama :as ama-socket :on top :from bottom :at 0 mm -1475 mm
connect proa.main-beam.twin-jointed.inner-half :to proa.main-hull.seat-pod :as hull-sockets :on back :from front :at 0 mm 0 mm
connect proa.hull-sockets :allows turn :about z :when folding
connect proa.hull-sockets :turned 90 deg :about z :on back :from front :at 776.5 mm 0 mm :when folded
connect proa.main-beam.twin-jointed.outer-half :to proa.main-beam.twin-jointed.inner-half :as elbows :on back :from front
connect proa.elbows :allows turn :about z :when folding
connect proa.elbows :turned 180 deg :about z :when folded
connect proa.main-beam.twin-jointed.outer-half :to proa.ama :as ama-sockets :on top :from bottom :at 0 mm -601.5 mm
connect proa.ama-sockets :released :when folded
connect proa.ama :to proa.main-hull.seat-pod :as ama-clamp :on bottom :from top :at 0 mm 425 mm :when folded
limit   proa.external-envelope.length :at-most 8000 mm
limit   proa.external-envelope.width :at-most 2550 mm :when folded
```

## The report, as printed (folded and side by side; the full print is in the test's `--nocapture`)
```
boxes, folded, taking proa.main-beam.one-piece
  proa.main-hull  x 0..8000  y 0..1100  z 0..1200
  proa.main-hull.lee-pod  x 2800..5200  y -300..0  z 600..1200
  proa.main-hull.seat-pod  x 2000..6000  y 1100..2000  z 600..1200
  proa.ama  x 1000..7000  y 1700..2250  z 0..600
  proa.main-beam.one-piece.beam  x 3900..4100  y 2000..5500  z 800..1000
  places            proa.lee-pod-joint: proa.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.main-hull.seat-pod
  places            proa.beam-socket: proa.main-beam.one-piece.beam
  does not close    proa.ama-socket: by 0 mm 3250 mm 200 mm, 3256.1 mm apart
  places            proa.ama-clamp: proa.ama
  envelope          8000 mm 5800 mm 1200 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
  not met           limit proa.external-envelope.width :at-most 2550 mm :when folded: 5800 mm, by 3250 mm
boxes, folded, taking proa.main-beam.twin-jointed
  proa.main-hull  x 0..8000  y 0..1100  z 0..1200
  proa.main-hull.lee-pod  x 2800..5200  y -300..0  z 600..1200
  proa.main-hull.seat-pod  x 2000..6000  y 1100..2000  z 600..1200
  proa.ama  x 1000..7000  y 1700..2250  z 0..600
  proa.main-beam.twin-jointed.inner-half[1]  x 2050..3803  y 2000..2200  z 800..1000
  proa.main-beam.twin-jointed.inner-half[2]  x 4197..5950  y 2000..2200  z 800..1000
  proa.main-beam.twin-jointed.outer-half[1]  x 2050..3803  y 2200..2400  z 800..1000
  proa.main-beam.twin-jointed.outer-half[2]  x 4197..5950  y 2200..2400  z 800..1000
  places            proa.lee-pod-joint: proa.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.main-hull.seat-pod
  places            proa.hull-sockets: proa.main-beam.twin-jointed.inner-half
  places            proa.elbows: proa.main-beam.twin-jointed.outer-half
  released          proa.ama-sockets
  places            proa.ama-clamp: proa.ama
  clear             proa.main-beam.twin-jointed.inner-half: 394 mm between copies
  clear             proa.main-beam.twin-jointed.outer-half: 394 mm between copies
  envelope          8000 mm 2700 mm 1200 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
  not met           limit proa.external-envelope.width :at-most 2550 mm :when folded: 2700 mm, by 150 mm
side by side, folded
  connections
    proa.main-beam.one-piece                  1 not closed
    proa.main-beam.twin-jointed               every one closes, 1 released
  limit proa.external-envelope.length :at-most 8000 mm
    proa.main-beam.one-piece                  met, 8000 mm
    proa.main-beam.twin-jointed               met, 8000 mm
  limit proa.external-envelope.width :at-most 2550 mm :when folded
    proa.main-beam.one-piece                  not met, 5800 mm, by 3250 mm
    proa.main-beam.twin-jointed               not met, 2700 mm, by 150 mm
```

- **Sailing, twin-jointed:** the halves are at x 2050..2250 and 5750..5950, inner y 2000..3753, outer y 3753..5506, and the ama at y 4956..5506.
- **Envelope:** 8000 × 5806 × 1200. Length is met.
- **Span:** lee side to the ama's outer side is 5506, at least 5000.
- **Folding** is placed as sailing. Side by side, every connection closes, and length is met for both alternatives in all three states.

## Figures
**From the V&S (EOP-VS-PROA-001 v0.19):**
- length 8000;
- the ama's width, 550;
- the one-piece beam's 3500 (4.1);
- the two beams about 3.7 m apart, 3700 (4.1);
- the two limits (section 2);
- the sailing span of at least 5000;
- the fold's form: halves flat, towards each other, the outer half folded back beside the inner (4.1, 4.2);
- the elbow turning through 180 deg about a vertical pin (4.2).

**From the prompt:**
- each half 1753. The V&S says "about 1.74 m" (deviation 3).

**Chosen (as cad-core-048 where shared):** the hull body, the pods, the ama's length and depth, the overlap o = 300, the clamp's `:at 0 425`, the one-piece's sockets, and the 200 × 200 beam section. The new ones:

| Figure | Value | Why |
| --- | --- | --- |
| each half's section | 200 × 200 mm | as cad-core-048's beam |
| hull-sockets, sailing | `:at 0 0` on the seat pod's back face | each row centred on the pod: sockets at x 2150 and 5850 |
| ama-sockets | `:at 0 -601.5` on the ama's top | the outer halves' ends over the ama's outer side (y 5506), as the one-piece beam's were |
| hull-sockets, folded | `:turned 90 deg`, `:at 776.5 0` | each inner half turns about its socket's axis under the centre of its 200 mm end: 1753/2 − 100 |
| elbows, folded | `:turned 180 deg`, no new landing | the outer half folds back beside the inner, its front on the inner's ama-side face, as V&S 4.2's door-hinge pin puts it |
| handed | the two beams fold towards each other | V&S 4.1: "fold flat towards each other" |
| ama-sockets, folded | released | the prompt's "the stays let go… the ama clamped"; the beams carry nothing folded (4.1); deviation 5 |

## The words
| Word | Signature change |
| --- | --- |
| `define` | optional `:spaced length`, `:along extent`, `:handed flag` |
| `connect` | optional `:turned angle`, `:released flag` |

- **New types:**
  - `flag`: a named value with nothing after it;
  - `extent`: `length`, `width` or `height`, the envelope's sides, along x, y and z.
- **Comments and glosses** say what each new value means. The lexicon is still 85 words. Appendices F and G were regenerated by their scripts, in slice 2.

## Refusals (C0097, each at its own line; `a_turn_not_a_quarter_turn_and_the_other_refusals_of_a_fold`)
- **A turn not a multiple of 90 deg:** "a box stays a box: `:turned` is a quarter-turn, a multiple of 90 deg, and 45 deg is not".
- **`:turned` with no `:about`.**
- **`:turned` and `:allows` on one line.**
- **`:released` on a connection's own (node) line:** "a connection is released in a state, on a line on its path: `connect proa.stay :released :when <state>`".
- **`:released` with a landing, movement or turn.**
- **`:spaced` on a part one off; `:spaced` with no `:along`; `:along` or `:handed` with no `:spaced`.**
- **`:handed` with an odd count.**
- **Two rows joined that differ in count, spacing, side or handedness.**

## How long
- **The check:** 0.53 ms for `FOLDS`, with six arrangements and the side-by-side block, in the gate's profile (`test-release`). cad-core-048 took 0.45 ms for three arrangements.
- **check-step:**
  - slice 0: 6 s;
  - slice 2: 120 s (cad-engine 52);
  - slice 3: 119 s (cad-engine 53).
  - `check-step --self-test`: green, under 1 s.
- **check-item: green on its single run, 112 s.**
  - Stages: check-all 83, conformance 26, demos 2, substrate-map 1, the rest 0.

## Files
- `scripts/impact.py`: the self-test's cad-fusion cases (slice 0).
- `crates/cad-vocab/src/types.rs`: `Ty::Flag` and `Ty::Extent`.
- `crates/cad-vocab/src/pack/brief.dsl`: the new named values, with their comments and glosses.
- `crates/cad-vocab/src/pack/brief.rs`:
  - reading: `:released`, `:turned`, `:spaced`, `:along`, `:handed`;
  - refusals: `row_refusal`, and the turn and release refusals in `connection`;
  - types: `Row`, `Turn`, and `Said`'s turn and release;
  - `Connection::released_in` and `turn_in`;
  - the row open question;
  - the two-connections refusal removed;
  - `Concept::side_by_side` and its print;
  - a refused line's `:off 2` no longer also a C0001.
- `crates/cad-vocab/src/pack/brief/boxes.rs`:
  - placing over box instances (copies), with edges copy to copy or row to box;
  - axes as a permutation;
  - `Closure::Released` and `Misaligned`;
  - `Arrangement::clearances`.
- `crates/cad-vocab/tests/conceptual_brief.rs`: `FOLDS` and nine new tests.
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendices F and G, regenerated by their scripts only.
- `public-api/cad-vocab.txt` and `public-api/budgets.txt`: budget 106 → 107 → 108, with its reason. `api::brief` still has 9 names.
- `receipts/inbox/cad-core-049.md`: this receipt.

## Tests
- **Fixture first.** The proof and the refusal tests were written before any code. Red was observed as a compile failure: `Arrangement::clearances`, `Concept::side_by_side`, `Closure::Released` and `Closure::Misaligned` did not exist.
- **`conceptual_brief.rs`: 24 passed** (15 from before, 9 new):
  - `the_folding_brief_checks_and_arranges_each_alternative_in_each_state`
  - `sailing_the_twin_jointed_beams_are_two_boxes_each_and_every_connection_closes`
  - `folded_the_one_piece_beam_still_does_not_fold`
  - `folded_the_twin_jointed_beams_fold_and_the_width_has_its_verdict`
  - `each_state_gives_each_alternative_s_verdicts_side_by_side`
  - `two_named_connections_between_one_pair_are_allowed`
  - `a_turn_that_does_not_agree_is_reported`
  - `a_part_several_off_with_no_spacing_is_an_open_question`
  - `a_turn_not_a_quarter_turn_and_the_other_refusals_of_a_fold`
- **`brief_words.rs`: 11 passed. `crates/cad-engine/tests/proa_brief.rs`: 5 passed, unchanged.** All three ran by name in slice 3's check-step.
- **Gates:**
  - `check-step --self-test`: green.
  - check-step: green for every slice.
  - check-item: green, run once.
  - Conformance: 0 facts differ in all three corpora.
  - Every appendix `--check` passed.

## Deviations (with reasons)
1. **Slice 1 had no commit of its own.** Its fixture landed with the slices that turn it green:
   - the refusals and the placing tests with slice 2;
   - the side-by-side test with slice 3.

   The fixture cannot compile without the new readers. This is the same as cad-core-047 and cad-core-048.
2. **`:handed` was added. It is not in the prompt's list.**
   - V&S 4.1 folds the two beams "flat towards each other". Two identical copies can only fold the same way.
   - "Handed" is the drawing office's word for a mirrored pair. Without it the proof would have had to fold both beams aft, which is not the V&S's design.
   - It is a name for the owner (open question 1).
3. **Each half is 1753, as the prompt gives it.** The V&S says "about 1.74 m". The prompt's figure was used, and the V&S's is not substituted.
4. **The diagonal stays are not in the brief.**
   - A stay is a wire from a socket of one beam to a socket of the other, diagonally. It has no face-to-face landing, and it is not a box.
   - "The stays let go" is not stated, and nothing in the result depends on it (open question 4).
5. **The ama-side sockets are released when folded.**
   - This follows the prompt's example and 4.1 ("the beams carry nothing").
   - V&S 4.2 says that folded "the sockets are then about 0.2 m apart", which reads as the beam ends still seated. But with the ama under the pod, its top at z 600 is below the beams at z 800. Seated, the connection would not close (open question 3).
6. **Readings made, not ruled:**
   - **Turn frame.** A turn is relative to the part the connection goes to, and turns compose along the placing.
   - **Faces.** `:on` and `:from` name faces as the boxes stand in that state (the brief's frame).
   - **Rows.** A row's copies stand evenly about its landing.
   - **Rows to rows.** A row joined to a row goes copy to copy. A row joined to one box: each copy lands on it.
   - **A connection's closure.** It is the first gap or misalignment among its copies, else the box it placed, else `closes`.
   - **Copy names.** `path[1]`, `path[2]` in the boxes list.
   - **Several off with no spacing.** Not placed, and an open question. This replaces cad-core-048's "placed as one box".
7. **Additions beyond the list, each to report something rather than drop it:**
   - `Closure::Misaligned`, a turn that does not agree;
   - `Arrangement::clearances`, which is how the gap between the elbows is reported;
   - the side-by-side block's connections line.
8. **A fix along the way.** A brief line refused for one reason also gave a C0001 for its `:off 2` count. It now gives only its refusal (the refusal test caught it).

## Open questions
1. **Names, for the owner.**
   - `:handed`, which this item adds: keep it, or prefer another word?
   - The prompt's `:released`, `:turned`, `:spaced` and `:along` read well, I think.
   - Copies are printed `inner-half[1]`; "inner-half, 1 of 2" is the alternative.
2. **Twin-jointed does not fold inside 2550 with these figures: 2700, by 150.** The halves side by side need 400 outboard of the pod, and the 4.1 budget leaves 250. Which gives?
   - a half at most 125 mm across;
   - the halves stacked rather than side by side;
   - less pod overhang with more ama overlap;
   - or the limit.
3. **Folded, are the ama-side sockets let go, or still seated?**
   - The prompt and V&S 4.1 say let go; V&S 4.2's "the sockets are then about 0.2 m apart" says seated.
   - If seated, the ama clamped under the pod and the beams at socket height do not meet in boxes: the ama's top is 200 below the beam.
4. **The stays.** A wire from one beam's socket to the other's has no form in the brief. Should it be a connection with no box (a tie between two connections), or left out until the brief maps onto a drawn design?
5. **The gap between the elbows depends on where a half turns.** It is 394 about the socket's axis under the end's centre, or 194 if the half's 1753 is measured from that axis (the V&S's 0.2 m). Which length is 1753?
6. **OQ2 of cad-core-048 (the brief naming its own sides) stands, unchanged.**

## Notes for a later session
- **The placing** (`brief/boxes.rs`):
  - `arrangement` builds the box instances (a node's copies). Each active connection has its edges:
    - copy to copy for two rows;
    - each copy to the one box for a row and a box;
    - one edge otherwise.
  - Placing runs breadth first over the instances, recording `(connection, edge, instance)` in `placed_by`.
  - An edge's expected `cA − cB` is the row offset, plus the landing's offset mirrored along the row's axis for a handed copy past the middle.
  - A `Standing` holds the centre and the axes, a permutation where world axis j shows the box's own extent `axes[j]`.
  - A turn's permutation is `Turn::axes`: an odd number of quarter-turns swaps the two axes other than the one it is about. It composes as `compose(B's axes, turn)`.
- **`Concept::side_by_side`** groups the arrangements' verdicts by state and limit, in the order the arrangements come (state-major, then the combinations).
- **Not started:** the stays; mapping brief nodes onto a drawn design; the sheet of boxes (cad-core-048 ruling 5); movement carried out (a turn is a stated standing, not a motion).
- **Gates:**
  - A lexicon signature change needs Appendices F and G regenerated together.
  - check-step's self-test is green from slice 0.

## R/T
Open questions raised: 5 (plus 1 carried) · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- **Removed:** my scratch copies and gate logs in `/tmp/cad049` (under 2 MB), and `scripts/__pycache__` (made by my import of `impact.py`).
- **`target/` is kept** for the next session: `df -h ~` shows 478 GiB free (AGENTS cleanup 3).
- **Nothing else:** no databases were touched, and no worktrees were made.
