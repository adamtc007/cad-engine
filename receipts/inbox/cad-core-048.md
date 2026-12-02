# cad-core-048 — T8.8, the conceptual level: named connections, boxes placed from the brief alone

## ID
cad-core-048 · branch `main` · commits:
- slice 0 `8bf8f66`
- slice 2 `0b8f8f5`
- slices 1 and 3 `6c154de`
- Appendix G `b3bcead`

This receipt is committed after them. Pushed: no. Parent: T8 dispatch row **T8.8**. It answers the owner's ruling of 2026-12-02 ("named connection is the interface"), its five rulings, and "Rulings on cad-core-047".

## Done
- **Slice 0: a pack that lowers nothing is out of the kernel-run cache key.**
  - `brief.dsl` carries a `; lowers nothing` line. `scripts/gate-lib.sh`'s `run_cache_salt_files` leaves out any pack `.dsl` that has the line, and only those. The other eight packs stay in the salt.
  - The line is held by `brief_words.rs::the_brief_pack_lowers_nothing`, which checks three things:
    - no brief word binds a board word;
    - a design that brings in a brief using every statement verb of the pack checks to the same `program()` and `board()` as the same design without it (those two are what `lower` reads);
    - `brief.dsl` is the only pack carrying the line.
  - check-step's `--self-test` also asserts that `brief.dsl` is out of the salt and is the only marked pack.
- **Slice 2: named connections and landings.**
  - The form is `connect A :to B :as <name>`. The name is required, and the connection's path is the product then the name.
  - A line on that path with `:when` says how the connection holds in that state: `connect proa.beam-socket :allows turn :about z :when folding`.
  - The landing is said on the connection, and is optional:
    - `:on`, a face of B;
    - `:from`, the face of A that meets it;
    - `:at`, a place on that face from its centre (two lengths).
  - A connection with no landing is an open question, not an error.
- **Slice 3: the placing** (in cad-vocab, `pack/brief/boxes.rs`).
  - Boxes are placed for each state and each combination of the alternatives taken, along the landings.
  - The first connection to reach a box places it. Any other connection is verified, and one that does not close is reported with its gap.
  - Boxes that overlap are reported.
  - The external envelope gives `limit proa.external-envelope.*` a verdict from the boxes alone.
  - A loop is verified and not solved. A part with a `?` is not placed.
- **The proof, the proa in boxes, as expected:**
  - **sailing:** every connection places its box, nothing overlaps, and the length limit is met at 8000 from the boxes;
  - **folded:** the ama sits under the seat pod, and the one-piece beam's `ama-socket` does not close, **by 0, 3250 and 200 mm (3256.1 mm apart)**.
- **One more result, not in the prompt's list:** the folded width limit is **not met: 5800 mm, by 3250**. The one-piece beam stays seated in its socket and stands out across the folded boat. No figure was adjusted.
- **No stop condition was met.**
  - Placing is plain arithmetic on boxes: no kernel, no solver, nothing in cad-board.
  - `proa-brief.cad` and its five verdicts are unchanged, and no facts file changed.
  - The cache is not weakened for any pack that reaches a kernel.
  - Where the code lives is as the prompt said.

## The words
| Word | Signature | Change |
| --- | --- | --- |
| `connect` | `( -- )`; subject a node path, or a connection's path; optional named values `:to node`, `:as connection`, `:on face`, `:from face`, `:at point2`, `:allows movement`, `:about axis`, `:when state` | `:to` moved from required to optional in the signature, because a line on a connection's path has none. The brief's reader requires `:to` and `:as` on a node's line. Gloss and example rewritten; the lexicon is still 85 words. |

- **New types:**
  - `face`: `top`, `bottom`, `front`, `back`, `left`, `right`;
  - `connection`: one name, with no dot.
- **The frame:** x along, y across, z up.
  - `top` is +z, `bottom` −z, `back` +y, `front` −y, `right` +x and `left` −x (FreeCAD's standard views).
  - `:at`'s two figures run along the face's two axes, in x, y, z order:
    - top and bottom: x then y;
    - front and back: x then z;
    - left and right: y then z.

## Where the placing lives, and why
- **In cad-vocab, in `crates/cad-vocab/src/pack/brief/boxes.rs`,** a child module of `brief.rs`, beside the report it adds to.
- **Why there:** it is plain arithmetic on axis-aligned boxes:
  - one box's centre from another's, across the face it lands on and along it by `:at`;
  - a gap as the difference between where a box stands and where the landing puts it.
- **No solver:** nothing is solved, a box is never turned, and cad-board's solver is not used.

## The proof's brief, in full (`conceptual_brief.rs`, `BOXES`)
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
connect proa.main-hull.lee-pod :to proa.main-hull :as lee-pod-joint :on front :from back :at 0 mm 300 mm
connect proa.main-hull.seat-pod :to proa.main-hull :as seat-pod-joint :on back :from front :at 0 mm 300 mm
connect proa.main-beam.one-piece.beam :to proa.main-hull.seat-pod :as beam-socket :on back :from front :at 0 mm 0 mm
connect proa.beam-socket :allows turn :about z :when folding
connect proa.main-beam.one-piece.beam :to proa.ama :as ama-socket :on top :from bottom :at 0 mm -1475 mm
connect proa.ama :to proa.main-hull.seat-pod :as ama-clamp :on bottom :from top :at 0 mm 425 mm :when folded
limit   proa.external-envelope.length :at-most 8000 mm
limit   proa.external-envelope.width :at-most 2550 mm :when folded
```

## The report, as printed (`Concept`'s `Display`, `cargo test … -- --nocapture`), every state
```
tree
  proa  product
    sailing  state
    folding  state
    folded  state
    main-hull  part, envelope 8000 mm 1100 mm 1200 mm
      lee-pod  part, envelope 2400 mm 300 mm 600 mm
      seat-pod  part, envelope 4000 mm 900 mm 600 mm
    ama  part, envelope 6000 mm 550 mm 600 mm
    main-beam  assembly
      one-piece  alternative
        beam  part, envelope 200 mm 3500 mm 200 mm
connections
  fixed       proa.lee-pod-joint, proa.main-hull.lee-pod to proa.main-hull: rigid in every state, on its front from the back at 0 mm 300 mm
  fixed       proa.seat-pod-joint, proa.main-hull.seat-pod to proa.main-hull: rigid in every state, on its back from the front at 0 mm 300 mm
  considered  proa.beam-socket, proa.main-beam.one-piece.beam to proa.main-hull.seat-pod: rigid in every state, on its back from the front at 0 mm 0 mm; turn about z when folding
  considered  proa.ama-socket, proa.main-beam.one-piece.beam to proa.ama: rigid in every state, on its top from the bottom at 0 mm -1475 mm
  fixed       proa.ama-clamp, proa.ama to proa.main-hull.seat-pod: rigid only when folded, on its bottom from the top at 0 mm 425 mm
design  conceptual: 1 alternative not chosen (proa.main-beam.one-piece)
boxes, sailing, taking proa.main-beam.one-piece
  proa.main-hull  x 0..8000  y 0..1100  z 0..1200
  proa.main-hull.lee-pod  x 2800..5200  y -300..0  z 600..1200
  proa.main-hull.seat-pod  x 2000..6000  y 1100..2000  z 600..1200
  proa.ama  x 1000..7000  y 4950..5500  z 200..800
  proa.main-beam.one-piece.beam  x 3900..4100  y 2000..5500  z 800..1000
  places            proa.lee-pod-joint: proa.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.main-hull.seat-pod
  places            proa.beam-socket: proa.main-beam.one-piece.beam
  places            proa.ama-socket: proa.ama
  envelope          8000 mm 5800 mm 1200 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
boxes, folding, taking proa.main-beam.one-piece
  proa.main-hull  x 0..8000  y 0..1100  z 0..1200
  proa.main-hull.lee-pod  x 2800..5200  y -300..0  z 600..1200
  proa.main-hull.seat-pod  x 2000..6000  y 1100..2000  z 600..1200
  proa.ama  x 1000..7000  y 4950..5500  z 200..800
  proa.main-beam.one-piece.beam  x 3900..4100  y 2000..5500  z 800..1000
  places            proa.lee-pod-joint: proa.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.main-hull.seat-pod
  places            proa.beam-socket: proa.main-beam.one-piece.beam
  places            proa.ama-socket: proa.ama
  envelope          8000 mm 5800 mm 1200 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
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
open questions
  none
```

## Against what was expected, plainly
- **Sailing: every connection closes. As expected, but trivially.**
  - In sailing the connections form a tree: hull to pods, seat pod to beam, beam to ama. Each one *places* its box, and none is left over to verify.
  - The sailing beam is 5500 mm from the hull body's lee side (y 0) to the ama's outer side (y 5500), against the V&S's at least 5000. The test reads that from the boxes. It is not a brief statement, because `define … :from … :to` names a design part's exposed side, not a brief face.
- **Sailing: the limits report from boxes. As expected.** Length is met at 8000. The width limit holds only when folded, so sailing gives it no verdict.
- **Folded: the ama sits under the seat pod. As expected.**
  - The ama is at y 1700..2250, z 0..600, directly under the pod's bottom.
  - It overlaps the pod's 900 mm by the chosen 300 mm and stands 250 mm outboard of it.
- **Folded: the one-piece beam's connection does not close, with the gap stated. As expected.**
  - The gap is 0, 3250 and 200 mm along x, y and z (3256.1 mm). 3250 is the ama's move inboard, and 200 is its drop.
- **Not in the expected list: the folded width is not met, 5800 by 3250.**
  - The rigid one-piece beam is still seated on the pod and still points out to y 5500.
  - The brief has no way to say the beam is unpinned and stowed when folded (V&S 4.1, the third candidate). A box is never turned, and a state line can re-land a connection but cannot remove one.
  - I left it standing rather than adjust a figure or a landing.
- **Folding is placed exactly as sailing.** Its `beam-socket` allows a turn, but a box stands where its landing puts it; a movement is reported, not carried out.

## Figures
**From the V&S (EOP-VS-PROA-001 v0.19):**
- the main hull's length, 8000 (section 3);
- the ama's width, 550 (sections 2 and 3);
- the one-piece beam's length, 3500 ("a rigid beam of about 3.5 m", 4.1);
- length at most 8000 in every state, and width at most 2550 folded (section 2), as the two limits;
- the sailing span of at least 5000 (section 2), checked in the test against the boxes.

**Chosen (the V&S gives no figure):**

| Figure | Value | Why |
| --- | --- | --- |
| hull body's width | 1100 | — |
| hull body's depth | 1200 | "depth open" |
| lee pod | 2400 × 300 × 600 | overhang p = 300 |
| lee pod's landing | `:at 0 300` on the hull's front | its top level with the hull's top |
| seat pod | 4000 × 900 × 600 | 4000 holds sockets 3.7 m apart (4.1) |
| seat pod's landing | `:at 0 300` on the hull's back | — |
| hull body plus seat pod | 2000 | 4.1's budget, 2.0 m − p + o with p = o = 300 |
| ama's length | 6000 | — |
| ama's depth | 600 | — |
| the ama's overlap under the seat pod | o = 300 | less than the ama's 550 (4.1) |
| ama clamp | `:at 0 425` | puts the ama's inboard edge 300 under the pod: pod centre y 1550, ama centre y 1975 |
| beam's section | 200 × 200 | — |
| beam socket | the centre of the seat pod's back face (`:at 0 0`) | — |
| ama socket | `:at 0 -1475` on the ama's top | the beam's outer end over the ama's centreline: beam centre y 3750, ama centre y 5225 |

**Chosen shape of the brief:**
- one box for the beam (a single one-piece beam), not two 3.7 m apart;
- the three states `sailing`, `folding` and `folded`, as cad-core-047's brief has them (the V&S's own table has sailing, folded and aground);
- the main hull as a part with its two pods as parts under it (ruling 9 on cad-core-046: main-hull and hull-body are one thing).

## Refusals (C0097, each at its own line)
| Refusal | Message (excerpt) | Test |
| --- | --- | --- |
| a connection with no name | "`connect` names the connection it makes, `:as <name>` (the named connection is the interface): …" | `a_connection_unnamed_a_name_twice_or_a_face_not_one_of_six_is_refused` |
| a name used twice | "`proa.clamp` is named twice: a name is used once in a brief" (a node defined later under that path: "… is named twice: a connection above it has the name") | same |
| a face not one of the six | "`:on` names a face: top, bottom, front, back, left, right" | same |
| `:from` not facing `:on` | "a box is not turned: … so `:on top` takes `:from bottom`, not …" | deviation 3 |
| `:at` with no face, or with `?` | "`:at` is a place on the face `:on` names …" | deviation 3 |
| a line on a connection's path with `:to` or `:as`, with no `:when`, or said twice for a state | — | deviation 3 |

## How long
- **The check:** about 0.45 ms for `BOXES`, including the report with its three arrangements. That is the check plus the report, timed in `sailing_every_connection_closes…` in the gate's profile (`test-release`). cad-core-047 timed 4 ms in a debug build.
- **check-item, after slice 0, run twice:**
  - **First run: red, 125 s.** check-all 84, conformance 28, coverage-appendix 7 (FAILED: Appendix G stale; deviation 5).
  - **Second run: green, 89 s.** check-all 58, conformance 28, demos 2, substrate-map 1, the rest 0.
  - Against cad-core-047's 707 s with a cold run store: edits to `brief.dsl` (slices 2 and 3) no longer cool the store.
- **check-step:**
  - slice 0: 631 s (cad-engine 566 s), because slice 0 itself changes the salt's file list, so the store was cold once;
  - slice 2: 124 s (cad-engine 52 s, `brief.dsl` edited);
  - slice 3: 121 s.

## Files
- `scripts/gate-lib.sh`: the salt leaves out a pack marked `; lowers nothing`.
- `scripts/check-step.sh`: two self-test asserts.
- `crates/cad-vocab/src/pack/brief.dsl`:
  - the marker line;
  - `connect`'s signature, gloss and example.
- `crates/cad-vocab/src/types.rs`: `Ty::Face` and `Ty::Connection`.
- `crates/cad-vocab/src/check.rs`: the two types in the named-value arms. A brief word in a design is still refused whole.
- `crates/cad-vocab/src/pack/brief.rs`:
  - `Face` and `Landing`; `Draft`'s name and landing;
  - `connection()` rewritten, with `state_declared` and `landing_refusal`;
  - connections grouped by name in `Concept` (`Said`, `Connection::name`, `holds_in`, `landing_in`);
  - the no-landing open question; the arrangements in the report;
  - the plural "1 alternative".
- `crates/cad-vocab/src/pack/brief/boxes.rs`: **new.** `Arrangement`, `Closure`, `FromBoxes`, and the placing.
- `crates/cad-vocab/src/pack.rs` and `src/lib.rs`: the re-exports. `api::brief` now has 9 names.
- `crates/cad-vocab/tests/conceptual_brief.rs`:
  - the proof and seven new tests;
  - the existing tests name their connections;
  - the questions test expects the three unlanded connections.
- `crates/cad-vocab/tests/brief_words.rs`: `the_brief_pack_lowers_nothing`.
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendices F and G, regenerated by their scripts only.
- `public-api/cad-vocab.txt` and `public-api/budgets.txt`: budget 97 → 98 → 106, with its reason.
- `receipts/inbox/cad-core-048.md`: this receipt.

## Tests
- **Fixture first.** The proof, the naming test and the three refusals were written before any code.
  - Red was observed as a compile failure: `Arrangement`, `Closure`, `FromBoxes`, `Concept::arrangements` and `Connection::name` did not exist.
  - The naming test and the refusals landed green with slice 2. The box tests landed green with slice 3.
- **`conceptual_brief.rs`: 15 passed.** These include:
  - `sailing_every_connection_closes_and_the_limits_report_from_boxes`
  - `folded_the_ama_sits_under_the_seat_pod_and_the_one_piece_beam_does_not_close`
  - `a_connection_is_named_and_a_state_line_is_written_against_the_name`
  - `a_part_with_a_question_mark_is_not_placed`
  - `boxes_that_overlap_are_reported`
  - `a_connection_with_no_landing_is_an_open_question`
  - `a_connection_unnamed_a_name_twice_or_a_face_not_one_of_six_is_refused`
- **`brief_words.rs`: 11 passed** (`the_brief_pack_lowers_nothing` is new).
- **`crates/cad-engine/tests/proa_brief.rs`: 5 passed and unchanged** (folded width met at 2550; length met at 8000 in all three states; sailing beam not yet testable; 2549 not met by 1; the undrawn state an open question).
- **`conceptual_entry.rs --ignored`: 2 passed.**
- **check-step:**
  - slice 0: green but for its own self-test (deviation 1);
  - slices 2 and 3: green. In slice 3, `brief_words.rs`, `conceptual_brief.rs` and `proa_brief.rs` ran within the cad-vocab and cad-engine whole-crate stages.
- **check-item: green on its second run, 89 s.**
  - Conformance: t6 53, toolroom 49 and proa 19 examples, **0 facts differ** in each.
  - Every appendix `--check` passed. No facts file changed.

## Deviations (with reasons)
1. **Slice 0 was committed with check-step's `--self-test` red.**
   - It is red at `impact.py --self-test`'s two cad-fusion cases ("a dev edge from cad-engine…" and "cad-engine is no whole-crate dependent").
   - It is red at HEAD before this item too. I verified that in a clean worktree of `49192aa`, since removed.
   - Cause: `crates/cad-engine/examples/conformance.rs` (and `tests/profile_census.rs`) name `cad_fusion` since T5.5 (`f4bc503`, `382c55d`). So `dev_tests` returns `None`, and cad-engine runs whole on a cad-fusion edit.
   - Every other check-step stage was green. The self-test stops at that first failure, so I ran its remaining asserts by hand, all green: the salt (including slice 0's two new asserts), the prune and the plan.
   - I did not touch `impact.py`. Open question 1.
2. **Slices 1 and 3 are one commit,** as in cad-core-045 and cad-core-047: the fixture cannot compile without the report's types. Slice 1's refusal and naming tests went in with slice 2, where they turn green.
3. **Refusals beyond the prompt's three,** each so that a line is never silently ignored or read by a guess (Law 10):
   - `:from` not facing `:on`, because a box is never turned;
   - `:at` with no face, or with `? mm`;
   - on a line written against a connection's path: `:to` or `:as`, no `:when`, or the same state said twice;
   - a node later defined under a connection's path.
4. **Readings made, not ruled:**
   - **One face written:** the other is the face facing it. This follows from boxes not turning; it is not a guess.
   - **No `:at`:** the face's centre.
   - **The first box:** the tree's first box, with its lower corner at the origin.
   - **Breadth first:** placing runs breadth first, the connections in the order written. In folded, that makes the ama-clamp (hull → seat pod → ama, two steps) place the ama before the ama-socket (hull → seat pod → beam → ama, three steps) reaches it.
   - **Touching:** two boxes that touch do not overlap (overlap is more than 0.001 mm deep on all three axes). A node and what lies under it are never an overlap.
   - **The envelope:** it is `None`, and an envelope limit "not yet testable" with the parts named, until every part is placed.
   - **Other limits:** a limit on a measure `define`d between sides is "not yet testable: read from the build's facts, not from boxes".
   - **An assembly with no envelope** is not a box; a connection to it is not placed.
   - **`:off 2`:** a part `:off 2` is placed as one box.
5. **Appendix G was not regenerated in slice 2** when `connect`'s named values changed. check-item's first run was red on it (125 s). It is regenerated by its script in `b3bcead`, and check-item was run a second time, green. Two check-item runs, not one, for that reason.
6. **"1 alternatives not chosen" now reads "1 alternative not chosen"** in the report. No test read the old wording.

## Open questions
1. **check-step's self-test has been red since T5.5** (deviation 1): `impact.py`'s two cad-fusion cases no longer hold since `conformance.rs` named `cad_fusion`. Every session that touches a gate script will see it.
   - Either correct the self-test's expectation (cad-engine does now run whole on a cad-fusion edit), or narrow the dev-edge rule to ignore `examples/`.
   - The gate script is the owner's.
2. **The frame's face names.** `front` (−y) and `back` (+y) follow FreeCAD's standard views, so on the proa the lee side is the hull's `front` and the ama side its `back`. Keep the drawing-office names, or let a brief name its own sides (lee and ama) mapped onto the six?
3. **The folded width with the one-piece beam (5800, over by 3250).** Is that the answer the brief should give, a rigid beam that cannot fold? Or does a state need a way to say a connection is undone in it (the beam unpinned and stowed, V&S 4.1's third candidate)? Today a state line can change how a connection holds and where it lands, but not remove it.
4. **Two connections between the same pair in the same state are still refused** (ruling 4 on cad-core-046 kept as ruled). With names, two interfaces between one pair are no longer ambiguous: for example twin beams, `:off 2`, each socketed to the same pod. Lift the refusal for named connections?
5. **A part `:off n` is one box.** Should placing make n boxes, and from what? Their spacing (3.7 m between the beams) has no form in the brief yet.

## Notes for a later session
- **Where it lives:**
  - `crates/cad-vocab/src/pack/brief.rs` holds the statements, the names and the landings.
  - `brief/boxes.rs` holds the placing: `arrange` → `combinations` × states → `arrangement`, with the offset in `offset()`.
  - The Concept's `Display` prints each arrangement after the `design` line.
- **The placing relation:**
  - In words: the centre of the part a connection comes from (A) stands from the centre of the part it goes to (B) by a fixed offset.
  - The offset: `n(on)·(eB/2 + eA/2)` along the face's outward normal, plus `:at` along the face's two axes.
  - A placed end gives the other end. A gap is `(cA − cB) − offset`.
- **Arrangements** are state-major, then the combinations of alternatives taken. A brief with no states has one arrangement with an empty state. A brief with no part or assembly has none, which is why `proa-brief.cad`'s concept is unchanged.
- **Not in this slice, and not started:**
  - the sheet of boxes (ruling 5: it needs a kernel and a corpus file);
  - mapping brief nodes onto a drawn design;
  - movement carried out (a turn is reported, not done).
- **The run-cache salt:** a pack's `.dsl` leaves the salt only by the `; lowers nothing` line. The brief_words test fails if any other pack gains the line, so adding one is a deliberate change with a proof.

## R/T
Open questions raised: 5 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- **Removed:** my gate logs and scratch files in `/tmp` (`cad-core-048-*.log`, `cad048-*`; under 2 MB). Also the HEAD worktree `/tmp/cad048-head`, made for deviation 1, removed at once.
- **`target/` is kept** for the next session: `df -h ~` shows 478 GiB free (AGENTS cleanup 3).
- **Nothing else:** no databases were touched, and no worktrees under `.claude/` were made.
