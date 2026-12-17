# Receipt: cad-core-106 — how a joint moves: a turn's pivot proved on a hinge; the fold restated to the V&S; HALT at S3, the slider's rest (build)

## ID

cad-core-106, row T9.6 continued. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-101" with the owner's answers of 22:06 beneath it, and "Rulings on cad-core-104". Sources: receipt cad-core-104 (the figures, "Other tests that will move"); receipt cad-core-101 (Deviations 1, 5 and 10, Open questions 2 and 6, "Notes for a later session"); the proa's V&S v0.34, section 27.8 only. Branch `main`. HEAD before: 9e51cc3.

**HALT at S3, on ruling 4's own stop.** S3 needs a place slot. No slot in the lexicon can say where along a slideway the slider rests unless its meaning changes or `connect`'s signature grows:
- `:at` on this click is refused (the track fixes its own place);
- `:along` is not a slot of `connect`.

The case is under "The halt", and the slot I propose is open question 1. S3 and S4 are not built. S4 does not depend on S3, but the stop says go no further.

**Built: S1 and S2**, a commit each:
- b47c273: S1, the pivot;
- 23fa369: S2, F1 restated.

**Which build has it:** `main` at 23fa369. `origin/main` is at 9e51cc3, the ruler's. No commit that is not mine lies under mine.

**Not pushed.** check-item passed on this item's own run (148 s, 11 stages, 0 failed), but the item halted, and rule 19 does not push a halted item. Pushing is the ruler's call.

## Done

### S1, the pivot (ruling 1, ruling 2), b47c273

**The rule.** The boxes now apply a joint's legs one by one, in the frame of the part the joint goes to. `boxes::motions` returns the legs as `Step`s, not one turn and one slide.
- **A turn that is a freedom's only leg** turns about the line, in the direction said, through the joint's landing: the place where its two parts meet.
  - On a plain joint, the landing is on the face of the part gone to, at `:at`. When the joint lands from outside, a connection's own size counts toward that face.
  - On a click joint, the landing is where the side gone to stands on its part (copy 1 of a row).
- **A turn among several legs** (a linkage) turns the part as it stands, about its own centre, and the legs along say where it ends. This is the old reading, kept for this case only.
- **No landing.** Where a joint with a turn has no landing, the part is not placed: "where it lands is not said yet: a turn is about the line through the place where its two parts meet".
- **A turn of 0 deg** needs no landing. It moves nothing, so F3's swivels at 0 deg are placed as before.

**The gloss.** Both cases are written in the pack's movement note and in `define`'s gloss (`pack/brief.dsl`). Appendix F is regenerated; G is current.

**The hatch**, a new fixture (`tests/movement/hatch.cad`), with its nested twin (`tests/nested/hatch.cad`):
- A coaming 600 by 400 by 100 mm. A hatch 600 by 400 by 20 mm lies shut on it.
- The two are joined by a click on a hinge's two sides, `:offers hinge`, at the right-hand edge of each: x 600, z 100, off the hatch's centre by 300 mm.
- One leg: `:about width 90 deg`.

**The hatch's open place, in figures** (also in the test's doc comment):

| | hatch, open |
| --- | --- |
| About the hinge (this rule) | x 600..620, y 0..400, z 100..700: standing on the hinge line, its underside toward the opening, clear of the coaming |
| About its own centre (the old rule) | x 290..310, y 0..400, z -190..410: half of it down through the coaming, "overlap deck.coaming and deck.hatch" |

The test asserts the first and refuses the second.

**The two tests the ruler named moved**, figures before and after, each in its doc comment:

| Test | Before (about its centre) | After (about the landing) |
| --- | --- | --- |
| `settings_in_series_compose`, `boxes, set`, kit.hand | x 190..210 y 150..250 z 130..190 | x 200..220 y 150..250 z 120..180 |
| `a_leaning_turn_is_placed_where_it_is_a_quarter_turn`, `boxes, over`, kit.head | x 175..225 y 150..250 z 25..225 | x 200..250 y 150..250 z 0..200 |

Why they move:
- **The hand** rolls about the line along the arm through the middle of the arm's top, which is the hand's underside. It now lies 20 mm off the arm's centre line, 30 mm of it down into the arm, and the report says "overlap kit.arm and kit.hand".
- **The head** turns half a turn about the leaning line through the middle of the base's top. The middle of its underside stays on that line, and it sinks 100 mm into the base ("overlap kit.base and kit.head").
- **The arm** in the series test does not move: its landing is on its own centre line.

Both overlaps are what the ruled pivot gives on fixtures written for the old rule. See open question 3.

### S2, F1 restated (ruling 3), 23fa369

F1, flat and nested, now has the fold in the plane seen from astern:
- **The pod beam's directions.** Its length runs athwartships, its width fore and aft.
- **The legs.** A turn of 90 deg about the pod beam's width, -1325 mm along its length (inboard), and -1325 mm along its height (down). There is no leg along its width.
- **Folded,** the ama beam stands on its side under the pod beam's end, touching it: x 2150..2400, y 0..300, z -2400..0. It was x 0..2400, y 25..275, z 250..550: on the pod beam's top, moved 2400 mm along it.
- **Fore and aft (y)** nothing moves.
- **The figures are mine.** The fixture's second comment line says they illustrate and are not the owner's.

Two more changes go with it:
- The linkage considered now reads as the V&S has it. It said "swings over the pod".
- `nothing_engaged.cad` (F1 with a launching state) takes the same fold. See deviation 1.

The nested twin is the printer's print of the flat file. The two read alike (`nested.rs`, green).

## The halt (S3)

**What S3 needs.** F4 as the owner wrote it:
- `define rig.hoist.luff :kind freedom :along height 5800 mm`;
- at rest, lowered;
- hoisted at 5800.

So the click on the slideway (`connect rig.sail.luff :to rig.mast.track :as luff-track`) must say that the slider rests 5800 mm down the track from where the click puts it today: the middles of the two sides level, with the sail drawn hoisted.

**Each existing place slot, tried on that line:**
- **`:at`** (two figures on the face).
  - On a click it means the place of the side gone to on its part, where that side fixes none.
  - The track fixes its own (`:on back :at 0 mm -100 mm`), so the check refuses it: "`rig.mast.track` fixes its own place on its part (`:at`): the click says none".
  - Reading it instead as the slider's place along the track would give one slot two meanings, turning on whether the side fixes its place. That is a slot whose sense hangs on context (Law 11). It is not mine to rule.
- **`:on`, `:from`, `:inside`.** A click is refused all three, and none of them is a distance along a direction.
- **`:along`** reads as a sentence: "along its height, minus five thousand eight hundred millimetres". But it is a slot of `define`, a freedom's leg or a row's axis, not of `connect`. The check refuses it: "`connect` takes no `:along`; it takes :to, :as, :on, :from, :at, …".
  - Adding it changes `connect`'s signature: a slot that is not ruled here.

That is ruling 4's stop. Nothing for S3 is written, red or green. F4 is as cad-core-101 left it: at rest hoisted, `:along height -5800 mm`.

**The figures the proposal would give** (arithmetic from today's boxes, not built):

| | rig.sail |
| --- | --- |
| At rest, lowered | x -1175..1325, y 180..190, z -5300..500 (today's `boxes, lowered`) |
| Hoisted, at 5800 mm | x -1175..1325, y 180..190, z 500..6300 (today's `boxes, hoisted`) |

The proposal is open question 1.

## The hatch, F1 and F4 in full, flat and nested, with their reports as printed

Each nested twin reads to the same report as its flat file, line for line; I compared them with `diff` and they are the same. So each report is printed once.

### The hatch

Flat, `crates/cad-vocab/tests/movement/hatch.cad`:

```
\ A hatch on a hinge at its edge: one turn about where the joint lands, as a door turns about its hinge (the owner, 2026-12-16 22:06; build cad-core-106)
define deck :kind product
define deck.coaming :kind part :envelope 600 mm 400 mm 100 mm
define deck.coaming.hinge :kind interface :offers hinge :on top :at 300 mm 0 mm :about width
define deck.hatch :kind part :envelope 600 mm 400 mm 20 mm
define deck.hatch.hinge :kind interface :offers hinge :on bottom :at 300 mm 0 mm :about width
define deck.shut :kind state
define deck.open :kind state

\ intent; the joint is a click on the hinge's two sides, at the right-hand edge of each part, off its centre, so it is also its own means
connect deck.hatch.hinge :to deck.coaming.hinge :as lid :freedoms 1
define deck.lid.swing :kind freedom :about width 90 deg
require deck.lid.swing :at 0 deg :when shut
require deck.lid.swing :at 90 deg :when open
```

Nested, `crates/cad-vocab/tests/nested/hatch.cad`:

```
\ A hatch on a hinge at its edge, nested (build cad-core-106): the twin of movement/hatch.cad
define deck :kind product
(define coaming :kind part :envelope 600 mm 400 mm 100 mm
  (define hinge :kind interface :offers hinge (on top :at 300 mm 0 mm) :about width))
(define hatch :kind part :envelope 600 mm 400 mm 20 mm
  (define hinge :kind interface :offers hinge (on bottom :at 300 mm 0 mm) :about width))
(define shut :kind state)
(define open :kind state)

\ intent; the joint is a click on the hinge's two sides, at the right-hand edge of each part, off its centre, so it is also its own means
(connect deck.hatch.hinge :to deck.coaming.hinge :as lid :freedoms 1
  (define swing :kind freedom (about width 90 deg)
    (require :at 0 deg :when shut)
    (require :at 90 deg :when open)))
```

Its report, as printed (the same for both forms):

```
tree
  deck  product
    coaming  part, envelope 600 mm 400 mm 100 mm
      hinge  interface, offers hinge, on its top at 300 mm 0 mm
    hatch  part, envelope 600 mm 400 mm 20 mm
      hinge  interface, offers hinge, on its bottom at 300 mm 0 mm
    shut  state
    open  state
connections
  joint       deck.lid, deck.hatch.hinge to deck.coaming.hinge, hinge on hinge: leaves 1 freedom, swing, about the coaming's width 90 deg (+ anticlockwise seen from its back)
              matched so far: hinge on hinge, 1 to 1, by the table leaves the turn about its axis, nothing crosses; open: the size of `deck.hatch.hinge` is not said
design  outline
sources  of 10 statements, 0 rest on the V&S, 0 hold something chosen, 10 say neither
boxes, shut
  deck.coaming  x 0..600  y 0..400  z 0..100
  deck.hatch  x 0..600  y 0..400  z 100..120
  places            deck.lid: deck.hatch
  envelope          600 mm 400 mm 120 mm
movement, when shut
  deck.lid, hatch to coaming: leaves 1 freedom, free here: met
    swing       a freedom about the coaming's width 90 deg; found free
                because `deck.lid`, hinge on hinge, about the coaming's width: leaves the turn about it
    met         require deck.lid.swing :at 0 deg :when shut: within its limits
    stops       0 deg and 90 deg: nothing in the means says what stops it: not yet testable
boxes, open
  deck.coaming  x 0..600  y 0..400  z 0..100
  deck.hatch  x 600..620  y 0..400  z 100..700
  places            deck.lid: deck.hatch
  envelope          620 mm 400 mm 700 mm
movement, when open
  deck.lid, hatch to coaming: leaves 1 freedom, free here: met
    swing       a freedom about the coaming's width 90 deg; found free
                because `deck.lid`, hinge on hinge, about the coaming's width: leaves the turn about it
    met         require deck.lid.swing :at 90 deg :when open: within its limits
    stops       0 deg and 90 deg: nothing in the means says what stops it: not yet testable
open questions
  none
```

### F1, restated

Flat, `crates/cad-vocab/tests/movement/f1_folding_beam.cad`:

```
\ F1, the proa's folding beam (cad-core-099, answer 4; build cad-core-100; direction and distance, cad-core-101; restated to the proa's V&S 27.8, rulings on cad-core-104, build cad-core-106)
\ the fold is in the plane seen from astern: the pod beam's length runs athwartships, its width fore and aft; folded, the ama beam is a quarter turn about the fore-and-aft line, inboard and down, on its side under the pod beam's end; its figures illustrate and are not the owner's
define proa :kind product
define proa.beam :kind module :provides "holds the ama to the hull"
define proa.beam.folding :kind alternative
define proa.beam.folding.pod-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.ama-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.deployed :kind state
define proa.beam.folding.folding :kind state
define proa.beam.folding.folded :kind state

\ intent
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1 :on right :from left
define proa.beam-fold.fold :kind freedom :about width 90 deg :along length -1325 mm :along height -1325 mm
require proa.beam-fold.fold :held :at 0 deg :when deployed
require proa.beam-fold.fold :held :at 90 deg :when folded

\ means
define proa.beam.folding.pod-beam.sockets :kind interface :offers bore :on right :off 4 :about length
define proa.beam.folding.ama-beam.spigots :kind interface :offers journal :on left :off 4 :about length
connect proa.beam.folding.ama-beam.spigots :to proa.beam.folding.pod-beam.sockets :as fold-sockets
define proa.beam.folding.pod-beam.clamps :kind interface :offers clamp :on right :off 4
define proa.beam.folding.ama-beam.clamps :kind interface :offers clamp :on left :off 4
connect proa.beam.folding.ama-beam.clamps :to proa.beam.folding.pod-beam.clamps :as fold-clamps
connect proa.fold-sockets :released :when folding
connect proa.fold-sockets :released :when folded
connect proa.fold-clamps :released :when folding
connect proa.fold-clamps :released :when folded
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold-linkage
connect proa.fold-linkage :considered "a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side"
connect proa.fold-linkage :released :when deployed
```

Nested, `crates/cad-vocab/tests/nested/f1_folding_beam.cad`:

```
\ F1, the proa's folding beam, nested (cad-core-102, answer 1; build cad-core-103; restated cad-core-106): the twin of movement/f1_folding_beam.cad
\ the fold is in the plane seen from astern: the pod beam's length runs athwartships, its width fore and aft; folded, the ama beam is a quarter turn about the fore-and-aft line, inboard and down, on its side under the pod beam's end; its figures illustrate and are not the owner's
define proa :kind product
(define beam :kind module :provides "holds the ama to the hull"
  (define folding :kind alternative
    (define pod-beam :kind part :envelope 2400 mm 300 mm 250 mm
      (define sockets :kind interface :offers bore :on right :off 4 :about length)
      (define clamps :kind interface :offers clamp :on right :off 4))
    (define ama-beam :kind part :envelope 2400 mm 300 mm 250 mm
      (define spigots :kind interface :offers journal :on left :off 4 :about length)
      (define clamps :kind interface :offers clamp :on left :off 4))
    (define deployed :kind state)
    (define folding :kind state)
    (define folded :kind state)))

\ intent
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1 (on right :from left)
  (define fold :kind freedom (about width 90 deg) (along length -1325 mm) (along height -1325 mm)
    (require (held :at 0 deg) :when deployed)
    (require (held :at 90 deg) :when folded)))

\ means
(connect proa.beam.folding.ama-beam.spigots :to proa.beam.folding.pod-beam.sockets :as fold-sockets
  (connect :released :when folding)
  (connect :released :when folded))
(connect proa.beam.folding.ama-beam.clamps :to proa.beam.folding.pod-beam.clamps :as fold-clamps
  (connect :released :when folding)
  (connect :released :when folded))
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold-linkage
  (connect :considered "a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side")
  (connect :released :when deployed))
```

Its report, as printed (the same for both forms):

```
modules
  beam  provides "holds the ama to the hull"
    nothing crosses it: not connected
    private  proa.beam-fold
    private  proa.fold-sockets
    private  proa.fold-clamps
    private  proa.fold-linkage
tree
  proa  product
    beam  module
      folding  alternative
        pod-beam  part, envelope 2400 mm 300 mm 250 mm
          sockets  interface, 4 off, offers bore, on its right
          clamps  interface, 4 off, offers clamp, on its right
        ama-beam  part, envelope 2400 mm 300 mm 250 mm
          spigots  interface, 4 off, offers journal, on its left
          clamps  interface, 4 off, offers clamp, on its left
        deployed  state
        folding  state
        folded  state
connections
  joint       proa.beam-fold, proa.beam.folding.ama-beam to proa.beam.folding.pod-beam: leaves 1 freedom, fold, about the pod beam's width 90 deg (+ anticlockwise seen from its back), along its length -1325 mm (+ toward its right), along its height -1325 mm (+ up)
              at rest, on its right from the left at 0 mm 0 mm
  private     proa.fold-sockets, proa.beam.folding.ama-beam.spigots to proa.beam.folding.pod-beam.sockets: rigid in every state; released when folding; released when folded
              matched so far: journal in bore, 4 to 4, by the table leaves the turn about its axis and the slide along it, nothing crosses; open: the size of `proa.beam.folding.ama-beam.spigots` is not said
  private     proa.fold-clamps, proa.beam.folding.ama-beam.clamps to proa.beam.folding.pod-beam.clamps: rigid in every state; released when folding; released when folded
              matched so far: clamp on clamp, 4 to 4, by the table leaves nothing, nothing crosses; open: the size of `proa.beam.folding.ama-beam.clamps` is not said
  considered  proa.fold-linkage, proa.beam.folding.ama-beam to proa.beam.folding.pod-beam: rigid in every state; released when deployed
design  conceptual: 1 connection considered (proa.fold-linkage)
sources  of 24 statements, 0 rest on the V&S, 0 hold something chosen, 24 say neither
boxes, every state, taking proa.beam.folding
  proa.beam.folding.pod-beam  x 0..2400  y 0..300  z 0..250
  proa.beam.folding.ama-beam  x 2400..4800  y 0..300  z 0..250
  not placed        proa.beam.folding.pod-beam.sockets: `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.pod-beam.clamps: `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.spigots: `proa.beam.folding.ama-beam.spigots` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.clamps: `proa.beam.folding.ama-beam.clamps` is 4 off: its spacing is not said yet
  places            proa.beam-fold: proa.beam.folding.ama-beam
  not placed        proa.fold-sockets: `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet
  not placed        proa.fold-clamps: `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet
  not placed        proa.fold-linkage: where it lands is not said yet
  envelope          so far 4800 mm 300 mm 250 mm; not yet in: `proa.beam.folding.pod-beam.sockets`, `proa.beam.folding.pod-beam.clamps`, `proa.beam.folding.ama-beam.spigots`, `proa.beam.folding.ama-beam.clamps`
boxes, deployed, taking proa.beam.folding
  proa.beam.folding.pod-beam  x 0..2400  y 0..300  z 0..250
  proa.beam.folding.ama-beam  x 2400..4800  y 0..300  z 0..250
  not placed        proa.beam.folding.pod-beam.sockets: `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.pod-beam.clamps: `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.spigots: `proa.beam.folding.ama-beam.spigots` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.clamps: `proa.beam.folding.ama-beam.clamps` is 4 off: its spacing is not said yet
  places            proa.beam-fold: proa.beam.folding.ama-beam
  not placed        proa.fold-sockets: `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet
  not placed        proa.fold-clamps: `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet
  released          proa.fold-linkage
  envelope          so far 4800 mm 300 mm 250 mm; not yet in: `proa.beam.folding.pod-beam.sockets`, `proa.beam.folding.pod-beam.clamps`, `proa.beam.folding.ama-beam.spigots`, `proa.beam.folding.ama-beam.clamps`
movement, when deployed, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: met
    fold        a freedom about the pod beam's width 90 deg, along its length -1325 mm, along its height -1325 mm; found held
                because `proa.fold-sockets`, journal in bore, 4 off on parallel axes, about the pod beam's length: leaves the slide along it
                and `proa.fold-clamps`, clamp on clamp, 4 off, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require proa.beam-fold.fold :held :at 0 deg :when deployed: found held
    note        held more than once: 5 more than needed
boxes, folding, taking proa.beam.folding
  proa.beam.folding.pod-beam  x 0..2400  y 0..300  z 0..250
  proa.beam.folding.ama-beam  x 2400..4800  y 0..300  z 0..250
  not placed        proa.beam.folding.pod-beam.sockets: `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.pod-beam.clamps: `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.spigots: `proa.beam.folding.ama-beam.spigots` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.clamps: `proa.beam.folding.ama-beam.clamps` is 4 off: its spacing is not said yet
  places            proa.beam-fold: proa.beam.folding.ama-beam
  released          proa.fold-sockets
  released          proa.fold-clamps
  not placed        proa.fold-linkage: where it lands is not said yet
  envelope          so far 4800 mm 300 mm 250 mm; not yet in: `proa.beam.folding.pod-beam.sockets`, `proa.beam.folding.pod-beam.clamps`, `proa.beam.folding.ama-beam.spigots`, `proa.beam.folding.ama-beam.clamps`
movement, when folding, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, free here: not yet testable
    fold        a freedom about the pod beam's width 90 deg, along its length -1325 mm, along its height -1325 mm; not yet testable: `proa.fold-linkage` is still considered ("a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side")
    released    `proa.fold-clamps`
boxes, folded, taking proa.beam.folding
  proa.beam.folding.pod-beam  x 0..2400  y 0..300  z 0..250
  proa.beam.folding.ama-beam  x 2150..2400  y 0..300  z -2400..0
  not placed        proa.beam.folding.pod-beam.sockets: `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.pod-beam.clamps: `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.spigots: `proa.beam.folding.ama-beam.spigots` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.clamps: `proa.beam.folding.ama-beam.clamps` is 4 off: its spacing is not said yet
  places            proa.beam-fold: proa.beam.folding.ama-beam
  released          proa.fold-sockets
  released          proa.fold-clamps
  not placed        proa.fold-linkage: where it lands is not said yet
  envelope          so far 2400 mm 300 mm 2650 mm; not yet in: `proa.beam.folding.pod-beam.sockets`, `proa.beam.folding.pod-beam.clamps`, `proa.beam.folding.ama-beam.spigots`, `proa.beam.folding.ama-beam.clamps`
movement, when folded, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: not yet testable
    fold        a freedom about the pod beam's width 90 deg, along its length -1325 mm, along its height -1325 mm; not yet testable: `proa.fold-linkage` is still considered ("a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side")
    not yet testable  require proa.beam-fold.fold :held :at 90 deg :when folded: `proa.fold-linkage` is still considered ("a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side")
    released    `proa.fold-clamps`
open questions
  `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.beam.folding.ama-beam.spigots` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.beam.folding.ama-beam.clamps` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.fold-linkage`: where it lands is not said yet (`:on`, `:from`, `:at`)
  `proa.beam`: which alternative is not chosen yet, a private choice (proa.beam.folding)
  `proa.fold-linkage` is considered: a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side
  `proa.beam` is not connected: not yet part of `proa`
```

### F4, unchanged (S3 halted)

Flat, `crates/cad-vocab/tests/movement/f4_halyard.cad`:

```
\ F4, the proa's mast halyard, the owner's test (cad-core-099, answer 4; build cad-core-100, direction and distance and its rope readings cad-core-101)
define rig :kind product
define rig.mast :kind part :envelope 150 mm 150 mm 7000 mm
define rig.sail :kind part :envelope 2500 mm 10 mm 5800 mm
define rig.halyard :kind part :envelope 14000 mm 8 mm 8 mm
define rig.hoisted :kind state
define rig.lowered :kind state

\ intent
connect rig.sail :to rig.mast :as hoist :freedoms 1
\ the sail rests where it is drawn, hoisted, its luff in the track; lowered, it comes down the track's length
define rig.hoist.luff :kind freedom :along height -5800 mm
require rig.hoist.luff :held :at 0 mm :when hoisted
require rig.hoist.luff :at -5800 mm :when lowered

\ means
define rig.mast.track :kind interface :offers slideway :on back :at 0 mm -100 mm :about height :envelope 20 mm 30 mm 5800 mm
define rig.sail.luff :kind interface :offers slideway :on front :about height
connect rig.sail.luff :to rig.mast.track :as luff-track
define rig.sail.head :kind interface :offers eye :on top
define rig.halyard.head-end :kind interface :offers rope-end
connect rig.halyard.head-end :to rig.sail.head :as halyard-shackle
define rig.mast.sheave :kind interface :offers sheave :on top
define rig.halyard.run :kind interface :offers rope
connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave
define rig.mast.cleat :kind interface :offers cleat :on front :at 0 mm -2500 mm
define rig.halyard.tail :kind interface :offers rope
connect rig.halyard.tail :to rig.mast.cleat :as halyard-cleat
connect rig.halyard-cleat :released :when lowered
```

Nested, `crates/cad-vocab/tests/nested/f4_halyard.cad`:

```
\ F4, the proa's mast halyard, nested (cad-core-102, answer 1; build cad-core-103): the twin of movement/f4_halyard.cad
define rig :kind product
(define mast :kind part :envelope 150 mm 150 mm 7000 mm
  (define track :kind interface :offers slideway (on back :at 0 mm -100 mm) :about height :envelope 20 mm 30 mm 5800 mm)
  (define sheave :kind interface :offers sheave :on top)
  (define cleat :kind interface :offers cleat (on front :at 0 mm -2500 mm)))
(define sail :kind part :envelope 2500 mm 10 mm 5800 mm
  (define luff :kind interface :offers slideway :on front :about height)
  (define head :kind interface :offers eye :on top))
(define halyard :kind part :envelope 14000 mm 8 mm 8 mm
  (define head-end :kind interface :offers rope-end)
  (define run :kind interface :offers rope)
  (define tail :kind interface :offers rope))
(define hoisted :kind state)
(define lowered :kind state)

\ intent
(connect rig.sail :to rig.mast :as hoist :freedoms 1
  \ the sail rests where it is drawn, hoisted, its luff in the track; lowered, it comes down the track's length
  (define luff :kind freedom (along height -5800 mm)
    (require (held :at 0 mm) :when hoisted)
    (require :at -5800 mm :when lowered)))

\ means
(connect rig.sail.luff :to rig.mast.track :as luff-track)
(connect rig.halyard.head-end :to rig.sail.head :as halyard-shackle)
(connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave)
(connect rig.halyard.tail :to rig.mast.cleat :as halyard-cleat
  (connect :released :when lowered))
```

Its report, as printed (the same for both forms):

```
tree
  rig  product
    mast  part, envelope 150 mm 150 mm 7000 mm
      track  interface, offers slideway, on its back at 0 mm -100 mm, envelope 20 mm 30 mm 5800 mm
      sheave  interface, offers sheave, on its top
      cleat  interface, offers cleat, on its front at 0 mm -2500 mm
    sail  part, envelope 2500 mm 10 mm 5800 mm
      luff  interface, offers slideway, on its front
      head  interface, offers eye, on its top
    halyard  part, envelope 14000 mm 8 mm 8 mm
      head-end  interface, offers rope-end
      run  interface, offers rope
      tail  interface, offers rope
    hoisted  state
    lowered  state
connections
  joint       rig.hoist, rig.sail to rig.mast: leaves 1 freedom, luff, along the mast's height -5800 mm (+ up)
  fixed       rig.luff-track, rig.sail.luff to rig.mast.track: rigid in every state
              matched so far: slideway in slideway, 1 to 1, by the table leaves the slide along it, nothing crosses; open: the size of `rig.sail.luff` is not said
  fixed       rig.halyard-shackle, rig.halyard.head-end to rig.sail.head: rigid in every state
              matched so far: rope end on eye, 1 to 1, by the table leaves the turn about its axis and the turns across it, nothing crosses; open: the size of `rig.halyard.head-end` is not said
  fixed       rig.halyard-sheave, rig.halyard.run to rig.mast.sheave: rigid in every state
              matched so far: rope over sheave, 1 to 1, by the table leaves the slide along it, nothing crosses; open: the size of `rig.halyard.run` is not said
  fixed       rig.halyard-cleat, rig.halyard.tail to rig.mast.cleat: rigid in every state; released when lowered
              matched so far: rope on cleat, 1 to 1, by the table leaves nothing, nothing crosses; open: the size of `rig.halyard.tail` is not said
design  outline
sources  of 22 statements, 0 rest on the V&S, 0 hold something chosen, 22 say neither
boxes, hoisted
  rig.mast  x 0..150  y 0..150  z 0..7000
  rig.mast.track  x 65..85  y 150..180  z 500..6300
  rig.sail  x -1175..1325  y 180..190  z 500..6300
  not placed        rig.halyard: `rig.halyard-shackle`: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.hoist: where it lands is not said yet
  places            rig.luff-track: rig.sail
  not placed        rig.halyard-shackle: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.halyard-sheave: where `rig.halyard.run` sits on its part is not said yet (`:on`)
  not placed        rig.halyard-cleat: where `rig.halyard.tail` sits on its part is not said yet (`:on`)
  envelope          so far 2500 mm 190 mm 7000 mm; not yet in: `rig.halyard`
movement, when hoisted
  rig.hoist, sail to mast: leaves 1 freedom, held here: met
    luff        a freedom along the mast's height -5800 mm; found held
                because `rig.luff-track`, slideway in slideway, about the mast's height: leaves the slide along it
                and through `halyard`: `rig.halyard-shackle`, rope-end on eye: leaves the turn about and the turns across the sail's height; `rig.halyard-sheave`, rope over sheave: leaves the slide along the mast's height (a rope, read in tension: it pulls, it does not push); `rig.halyard-cleat`, rope on cleat, engaged: takes all six (a rope, read in tension: it pulls, it does not push)
    met         require rig.hoist.luff :held :at 0 mm :when hoisted: found held
    stops       -5800 mm and 0 mm: the ends of `rig.mast.track`, 5800 mm long: met
    reach       `rig.halyard`, 14000 mm, runs 6709 mm from `rig.sail.head` over `rig.mast.sheave` to `rig.mast.cleat`: met
    note        held one way by `rig.halyard-sheave` and `rig.halyard-cleat`: a rope holds only while it is in tension
    note        held more than once: 2 more than needed
boxes, lowered
  rig.mast  x 0..150  y 0..150  z 0..7000
  rig.mast.track  x 65..85  y 150..180  z 500..6300
  rig.sail  x -1175..1325  y 180..190  z -5300..500
  not placed        rig.halyard: `rig.halyard-shackle`: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.hoist: where it lands is not said yet
  places            rig.luff-track: rig.sail
  not placed        rig.halyard-shackle: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.halyard-sheave: where `rig.halyard.run` sits on its part is not said yet (`:on`)
  released          rig.halyard-cleat
  envelope          so far 2500 mm 190 mm 12300 mm; not yet in: `rig.halyard`
movement, when lowered
  rig.hoist, sail to mast: leaves 1 freedom, free here: met
    luff        a freedom along the mast's height -5800 mm; found free
                because `rig.luff-track`, slideway in slideway, about the mast's height: leaves the slide along it
                and through `halyard`: `rig.halyard-shackle`, rope-end on eye: leaves the turn about and the turns across the sail's height; `rig.halyard-sheave`, rope over sheave: leaves the slide along the mast's height (a rope, read in tension: it pulls, it does not push)
    met         require rig.hoist.luff :at -5800 mm :when lowered: within its limits
    stops       -5800 mm and 0 mm: the ends of `rig.mast.track`, 5800 mm long: met
    reach       `rig.halyard`, 14000 mm, runs 12501 mm from `rig.sail.head` over `rig.mast.sheave` to `rig.mast.cleat`: met
    note        held more than once: 2 more than needed
    released    `rig.halyard-cleat`
open questions
  `rig.halyard.head-end`: where it sits on its part is not said yet (`:on`)
  `rig.halyard.run`: where it sits on its part is not said yet (`:on`)
  `rig.halyard.tail`: where it sits on its part is not said yet (`:on`)
```

## Each changed line, read aloud

**The hatch (new):**
- `define deck.coaming.hinge :kind interface :offers hinge :on top :at 300 mm 0 mm :about width`. "Define the coaming's hinge, an interface offering a hinge, on its top at three hundred millimetres and nought, about its width." A new reader takes it as: half of the hinge is on the right-hand edge of the coaming's top.
- `define deck.hatch.hinge :kind interface :offers hinge :on bottom :at 300 mm 0 mm :about width`. "Define the hatch's hinge, … on its bottom at three hundred millimetres and nought, about its width." This is the other half, on the right-hand edge of the hatch's underside.
- `connect deck.hatch.hinge :to deck.coaming.hinge :as lid :freedoms 1`. "Connect the hatch's hinge to the coaming's hinge as the lid, leaving one freedom." The hatch lies where the hinge puts it, shut.
- `define deck.lid.swing :kind freedom :about width 90 deg`. "Define swing, of the lid, a freedom about the coaming's width, ninety degrees." It turns a quarter turn about the hinge's line, as a door turns.
- `require deck.lid.swing :at 0 deg :when shut` and `require deck.lid.swing :at 90 deg :when open`. "Require the lid's swing at nought degrees when shut", "… at ninety degrees when open."

**F1 (changed):**
- `define proa.beam-fold.fold :kind freedom :about width 90 deg :along length -1325 mm :along height -1325 mm`. "Define fold, of the beam fold, a freedom about the pod beam's width ninety degrees, along its length minus one thousand three hundred and twenty-five millimetres, along its height minus one thousand three hundred and twenty-five millimetres." A new reader takes it as: seen from astern, the ama beam ends a quarter turn over, on its side, 1325 mm inboard and 1325 mm down, under the pod beam's end.
- `connect proa.fold-linkage :considered "a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side"`. "The fold linkage is considered: a Farrier-style linkage …"
- The header's second comment line: the plane of the fold, and that its figures illustrate and are not the owner's.
- `nothing_engaged.cad`: the same `define` and `:considered` lines, and its header notes the restatement.

**F4:** unchanged (S3 halted).

**The gloss of `define`, changed words:**
- "… about a direction of the part the joint goes to (:about length, width or height, a turn, **about the line through where the joint lands, as a door about its hinge**) …"
- "… a movement with no single axis, **a linkage's,** as several such legs, where it ends from where it starts, **a turn among them turning the part as it stands and the legs along saying where it ends** …"

**The pack's movement note:**
- Was: "each turn about the part's own centre".
- Now: a freedom's only turn leg is about the line through the place where the joint's two parts meet (a click's: where its side gone to stands), as a door turns about its hinge, and where the joint has no landing the part is not placed, saying why. A turn among several legs, a linkage's, turns the part as it stands, about its own centre, and the legs along say where it ends.

## Files

- `crates/cad-vocab/src/brief/boxes.rs`: `Step`; `motions` returns legs; the `landing_of` closure; `relate` applies the legs (S1).
- `crates/cad-vocab/src/pack/brief.dsl`: the movement note and `define`'s gloss (S1).
- `docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md`: Appendix F regenerated by `scripts/lexicon-appendix.py` (S1). Appendix G was already current.
- `crates/cad-vocab/tests/movement/hatch.cad`, `crates/cad-vocab/tests/nested/hatch.cad`: new (S1).
- `crates/cad-vocab/tests/brief_movement.rs`: S1 and S2.
- `crates/cad-vocab/tests/nested.rs`: the hatch joins the twins (S1).
- `crates/cad-vocab/tests/movement/f1_folding_beam.cad`, `crates/cad-vocab/tests/nested/f1_folding_beam.cad`, `crates/cad-vocab/tests/movement/nothing_engaged.cad`: S2.
- `receipts/inbox/cad-core-106.md`: this receipt.

## Tests

**Red, then green:**
- **S1.** `a_hatch_turns_about_its_hinge` was red under the old rule; the hatch stood at x 290..310, z -190..410. After the change, every test file of the slice was also run against HEAD's `boxes.rs`, and four were red there:
  - `a_hatch_turns_about_its_hinge`;
  - `a_turn_with_no_landing_is_not_placed`;
  - `settings_in_series_compose`;
  - `a_leaning_turn_is_placed_where_it_is_a_quarter_turn`.

  All four are green with the new code.
- **S2.** Six tests were red once their F1 figures were restated and before the fixture was:
  - `f1_the_joint_its_legs_and_its_rest_are_listed`;
  - `f1_the_place_in_a_state_comes_from_the_value`;
  - `f1_the_freedom_reads_its_legs_in_the_movement`;
  - `f1_deployed_is_held_by_the_sockets_and_the_clamps`;
  - `f1_folding_waits_on_the_linkage_considered`;
  - `nothing_engaged_reads_six_free`.

  All six are green with the fixture.

**The gates:**
- **check-step** ran on each commit, under bash, its paths given one by one:
  - S1: 143 s, 8 stages, 0 failed. It ran cad-vocab whole and its dependents.
  - S2: 10 s, 6 stages, 0 failed. cad-vocab's tests ran: the log shows each test file and its result.
- **check-item**, once, after S2: **passed, total 148 s**, 11 stages, 0 failed; 1,450 tests passed (warm, the run cache on).

```
---- stage timing (check-item)
  impact map                                       1 s
  check-all                                      116 s
  conformance                                     27 s
  demos                                            2 s
  substrate-map                                    1 s
  euler-catalogue                                  1 s
  lexicon-appendix                                 0 s
  coverage-appendix                                0 s
  fusion-appendix                                  0 s
  owner-text                                       0 s
  register-test                                    0 s
  total                                          148 s
```

**The owner's files and every fixture**, checked by the session in memory, no test reading `briefs/` or `domains/`. The check_brief reports were taken before any change, after S1 and after S2. Only the timing line was set aside.

| Files | After S1 | After S2 |
| --- | --- | --- |
| Both frozen briefs (`examples/proa/proa-brief.cad`, `crates/cad-vocab/tests/toolroom-lathe-brief.cad`) | the same | the same |
| Both proa designs (`briefs/proa.cad`, `briefs/proa-20.cad`), with their `--print nested` | the same | the same |
| The lathe's brief (`briefs/toolroom-lathe.cad`) | the same | the same |
| The committed domains (`domains/proa_v1.cad`, `proa_v2.cad`) | the same | the same |
| Every fixture under `tests/movement/` and `tests/nested/` | the same | the same, but F1, its twin and nothing_engaged, which S2 restated |

- **Byte for byte.** `shasum` of copies taken in /tmp before the run matches the files after it, so the owner's files are byte for byte as before.
- **The proa's own fold.** `domains/proa_v3.cad` and `briefs/proa.cad.bak` are untracked and not mine. I did not read, compare or touch them.
- **Recorded facts.** No recorded fact of any corpus differs. In check-item's conformance stage, t6 (53 examples), proa (18) and toolroom (49) each showed 0 facts differing from 1.1.4. Both appendix `--check`s were current.

## Deviations (with reasons)

1. **`nothing_engaged.cad` restated with F1.** The prompt names only F1. That file is F1 with a launching state added, and its old fold is the one the ruler found was not the owner's. Left alone, it would have kept a fold that is not the owner's beside the restated one. Only its fold line, its considered text and its test line changed; its verdict, six free, is as before.
2. **The hatch has a nested twin and joins `TWINS`** in `nested.rs`: 0 statements moved, its comments and order chosen so that the printer writes it unchanged. The receipt was to show it nested, and the twin keeps the "two read alike" test covering it.
3. **F1's `:considered` text was rewritten** ("swings over the pod" → the V&S's "lifts … folds it up and under, the ama coming onto its side"). It stated a fold that ruling 3 sets aside.
4. **Where the landing is, where the ruling leaves it to me:**
   - a plain joint's on the face of the part gone to, a connection's own size counted to that face, inside or outside alike;
   - a click's at the side gone to's place on its part, copy 1 of a row;
   - a turn of 0 deg needs none.
5. **S3 and S4 are not built** (the halt).

## Open questions

1. **The slot for where a slider rests on a slideway (the halt).** Proposed, for the ruler; option (a) is recommended:
   - **(a) `:along <direction> <distance>` on a click whose pair slides,** the slot a freedom's leg already uses. `connect rig.sail.luff :to rig.mast.track :as luff-track :along height -5800 mm`: "Connect the sail's luff to the mast's track as the luff track, along its height minus five thousand eight hundred millimetres." It would say how far from where the click puts it (the two sides' middles level) the slider rests, in the frame of the part gone to. It would be refused:
     - on a pair the table does not let slide that way;
     - on a plain connection (whose landing already says its place);
     - written twice.

     F4 then reads: `define rig.hoist.luff :kind freedom :along height 5800 mm`, `require rig.hoist.luff :held :at 5800 mm :when hoisted`, `require rig.hoist.luff :at 0 mm :when lowered`.
   - **(b) `:at` on a slideway click,** from the place of the side gone to. Not recommended: a slot whose meaning turns on whether the side fixes its own place.
   - **(c) A new slot,** such as `:rests`, if the ruler wants a word of its own.

   Whichever is ruled, one more question goes with it:
   - **What point of the slider is its place?** The click places the luff side's middle, the middle of the sail's front face. At rest lowered, that point is 5800 mm below the track's middle: 2900 mm below its foot, off the track.
   - **What would the stops line say then?** It now reads "the ends of `rig.mast.track`". Would it judge the travel from the rest, 0 to 5800 mm against the track's 5800 mm, rather than the track's ends either side of its middle?
2. **"Held more than once" only where a freedom is held** (ruling 5, S4). Not built: it is behind the halt, though it does not depend on S3.
3. **The two kit fixtures now overlap** ("overlap kit.arm and kit.hand" set; "overlap kit.base and kit.head" over). Both turn about a landing at the moving part's underside, as ruled, so the part sinks into what it lands on.
   - The tests assert the boxes only, so this is not a failure.
   - Should the fixtures be rewritten so the hinge line lies on an edge (as the hatch's does)? Or do they stand as proofs of the rule?

## R/T

3 open questions raised · halt yes (S3, ruling 4's stop) · A.12 bumps 0 · Appendix B checks 0 · Appendix F regenerated once.

## Notes for a later session (AGENTS rule 18)

- **The legs.** `boxes::motions` returns `Vec<Step>`. A `Step::Turn { by, about_landing }` has `about_landing` true only when its freedom has one leg. Each turn is snapped to a quarter turn where it is one, and the total is checked as before.
- **The landing.** The `landing_of` closure in `arrangement()` finds the joint's connection by name, first in `active`, else in `c.connections`.
  - A click: `part_local` of the side gone to's copy 0.
  - A plain joint: the rest offset of the parts' centres, less, outside (plus, inside), the coming part's half-extent along the face's normal and the connection's own size. It is returned in the frame of the part gone to.
  - `relate` applies the steps to (r_rel, p_rel), and a pivoted turn is `p = P + q(p − P)`.
- **For S3, when ruled.** The click's placing is `meet` in `arrangement()`: the sides' middles level along the face, `d = n·(…)`. A rest along the track would add its offset there, in the frame of the part gone to. The stops are in `movement.rs`, from the slideway's envelope.
- **For S4.** The note "held more than once" is printed in `movement.rs`. Gate it on the freedom being held in that state; F3 and F6 carry it today on free journals.
- **The baseline method.** `check_brief` on each owner file, the timing line set aside, compared before and after. It caught nothing here, and it takes a second per file.

## Cleanup

- `/tmp/cc106` is removed: the copies of the owner's files and their hashes, the reports before and after, the draft fixtures, the logs and this receipt's parts (under 1 MB).
- `target/` is kept: 438 GB free, over the 200 GB line.
- No database was touched and no worktree was made.
- The untracked `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.
