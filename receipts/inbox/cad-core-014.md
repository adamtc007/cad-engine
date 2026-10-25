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
