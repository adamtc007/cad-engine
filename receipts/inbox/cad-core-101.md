# Receipt: cad-core-101 — how a joint moves: direction and distance, limits, the old words (build, 2 of 2), S5a to S8

## ID

cad-core-101, build 2 of 2 for row T9.6. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`: "The owner on how a movement is said" (20:35 to 20:39), "Rulings on cad-core-100", and the earlier rulings named in the prompt. Designs: cad-core-098 answers 4 to 6, cad-core-099 answer 6, cad-core-100's notes. Branch `main`.

| commit | slice |
| --- | --- |
| 796b3dd | S5a, direction and distance |
| e03c61e | S5b, limits and notes, the halyard green, and the rulings on 100's open questions 4 and 5 |
| 89f4a69 | S6, the boxes from the intent |
| 5215e7d | S7, the old words read the derivation in a brief that states a joint |
| c9630d5 | S8, a freedom no stated intent covers |
| (this receipt) | |

**The build that has it:** `main` at c9630d5. The prints below are from `check_brief` built in the test-release profile at c9630d5.

**check-item green; not pushed.** Commits not mine lie under and between mine on `main`, past `origin/main` (a70fb83): the ruler's 37d270c, 5236d7b, c9faf23 and af2f790, and cad-core-102's 638d0c4 and 836ed5a. As the prompt says, the push is the ruler's.

**No stop condition was met.**
- Both frozen briefs (`examples/proa/proa-brief.cad`, `crates/cad-vocab/tests/toolroom-lathe-brief.cad`) are byte for byte as before, and so are their reports. Both proa designs (`briefs/proa.cad`, `briefs/proa-20.cad`), the lathe's brief (`briefs/toolroom-lathe.cad`) and the committed domains (`domains/proa_v1.cad`, `proa_v2.cad`) read the same line for line. I compared them after every slice (S5a, S5b, S6, S7, S8): ten reports, including three `--against` deltas, each taken from a `git archive` copy of HEAD at the start and read by the `check_brief` built at the start and after each slice, with `diff` (the timing line left out). All ten were the same each time.
- No recorded fact of any corpus differs: conformance in check-item, 0 differ.
- Every verdict is rank and intersection: no solver, no iteration. The rope is read by the same method (S5b, below); I added no second method.
- No word or slot beyond those ruled was needed. `:along` and `:about` on a freedom carry the distance, and may be said again for the legs (the owner's form).

**What landed on `main` during the run, and what I did with it.**
- 37d270c and 5236d7b set T9's definition of done and plan the `:allows` refactor as its own item. Each says it does not change cad-core-101.
- c9faf23 has the owner's 21:35 answers:
  - 2: the frozen briefs are "rewritten, and shown after";
  - 3: `:driven` replaces `:carried`, "changed in the next build item".
- af2f790 has the rulings on cad-core-102.

My prompt says to change neither frozen brief, and 5236d7b puts their rewrite in the `:allows` item, part (c). So I did not rewrite the files. I rewrote copies, and the eleven lines and both reports, before and after, are below for the owner. `:carried` is as built.

## Done

### S5a, direction and distance (the owner, 20:35 to 20:39)

- **A direction carries its distance.** A freedom's `:about <extent>` or `:along <extent>` may be followed by a figure: the travel from where the part rests to its far stop. A turn takes an angle, a slide a length, and `?` stands where the figure is not known (`:along height 5800 mm`, `:about length 90 deg`).
- **Legs.** A movement with no single axis is several legs on the one freedom: `:about` and `:along` said again, each leg with its distance. Together they say where the part ends from where it starts, not its route. Each turn is about the part's own centre, in the frame of the part moved against.
- **Positive.** Each leg's positive way is stated in the gloss, and printed in the joint's line whenever the freedom has a figure (a distance, a limit, or an `:at`):
  - a slide: toward the part's right, back or top (`(+ toward its right)`, `(+ up)`);
  - a turn: right-handed, so anticlockwise seen from that end.
- **Removed.** `:along path` is refused, pointing to legs. `limit … :from <state> :to <state>` is gone: the slots are taken out of `limit`, so `limit` now refuses `:from`.
- **`limit` on a freedom** stays, for travel either side of rest and for a one-sided stop. A freedom whose direction carries its distance refuses a `limit`, since the distance already says it.
- **A joint's place.**
  - Its landing is where it rests, said once for every state, and prints as `at rest, …`.
  - Its place in a state comes from its freedoms' values there (`require … :at`), not from a position line. A position line said `:when` on a joint is refused.
  - The value moves the part it comes from against the part it goes to, whichever connection between those two parts places it: the joint's own landing, or a click between them. The movement goes into both the placing and the closure checks.
- **Several legs** are set in the unit of their first leg, and the others move in step.
- **Refusals added:**
  - a leg of several with no distance;
  - `:all-round` or `:tilted` on several legs;
  - `:all-round` with a distance;
  - an angle on a slide, or a length on a turn;
  - a distance said of what is no freedom;
  - a second `:about` or `:along` on what is no freedom.
- **Fixtures.** F1's fold is one freedom with its legs (`:about length 90 deg :along length -2400 mm :along height 275 mm`), at rest on the pod beam's right. Its folded place, from the value, is the place the old position line gave: `x 0..2400 y 25..275 z 250..550`. F4's luff carries its distance. The nothing-engaged brief follows F1.
- **Also printed now:** a joint's `carried by` lines (rulings on cad-core-100, deviation 7).
- Appendices F and G regenerated; the ratchet green.

### S5b, limits and notes

- **The stops of a one-leg freedom**, from its distance or its limits:
  - Where a slideway between the joint's two parts is engaged, the stops are the slideway's two ends: the longer side's length along the slide, less the shorter's. That is met, not met ("stop it at N mm of travel"), or not yet testable ("runs N mm; nothing in the means stops it at M mm").
  - Otherwise: "nothing in the means says what stops it: not yet testable" (F6's travel).
- **The rope, by rank and intersection.** A rope pairing (over a sheave, made fast on a cleat) is read by the table as any pairing, as a member in tension, and each such cause line says "(a rope, read in tension: it pulls, it does not push)". Where a rope's way helps hold a freedom, a note says it holds one way only. This is the same method as every other pairing, not a second one.
- **A rope's reach**, one way. A rope is a part with a side offering `rope` or `rope-end`. Its sides are taken in the order defined, each where the side it is made to stands in that state, and the run between them is measured against the rope's length (its envelope's). That is met, or not met by how much.
- **Held more than once:** what each means takes, counted alone, less what all of them take together. A way in series counts as one means.
- **F4 green.** Hoisted, the sail is held: the track leaves the slide, and the halyard made fast on the cleat, read in tension, takes it. Lowered, with the cleat let go, it is free along the track. The stops are the track's two ends, and the halyard reaches.
- **From the rulings on cad-core-100:**
  - "released" lists only the means whose engaging would change what is found (open question 4);
  - a tilted face's slides are "the slides across it" (open question 5);
  - for terseness, a cause line names a direction once: the click's axis said on its line is "it", and the movements on one direction go together ("leaves the turn about and the slide along it").

### S6, the boxes from the intent

- The values compose through the chain: each joint moves its part against its host as the host stands.
- A part is placed where the composed turn is a quarter-turn arrangement. Otherwise it is "not placed: `<joint>`: `<freedom>` at N deg is not a quarter turn: the boxes turn only by quarter turns". That reason is given on the part and on every means of the joint left unplaced by it, where those lines said "not fitted in this state" before.
- F3 set compound: the body is not placed, with that reason. A leaning turn of 180° (098's F3 horizontal case) is placed; one of 90° is not.

### S7, the old words, in a brief that states a joint

- **`require … :locked-to`** is judged by the derivation: the means engaged between the two parts in that state. It is met, naming them, or not met, naming them and what they leave.
- **The match line** reads the pair by the table ("by the table leaves the slide along it") in place of "rigid", where neither side says `:allows`.
- **Realise's "free to move"** is now what the derivation finds free and no value sets: a part whose joint is free and unset in that state. One set by a value is placed (S6), so it is checkable.
- `:allows` is read still and is not removed. A brief that states no joint reads exactly as before.
- The before and after for the owner are below.

### S8, a freedom no stated intent covers

In a brief that states a joint, look at two parts that a click joins and that are neither a joint's pair nor joined by any joint's means. If what is engaged between them leaves movement in some state, that is:
- an open question, one to a pair, with its states and its means, saying "no joint states it: say what it is meant to do (`connect … :freedoms`)";
- and the design is `conceptual: N freedoms no stated intent covers`, so it does not stand fixed (the owner, 20:11, answer 3).

A brief that states no joint is not asked (the 20:23 ruling, answer 4). No fixture has such a freedom, since every click in them is a means; the test adds a shift lever hinged to F6's clutch.

## Every changed or new slot, three fixture lines each, as an s-expression and read aloud

No word is added. Fixtures are under `crates/cad-vocab/tests/movement/`. The nothing-engaged brief is F1 with one state more, so I do not count its copies of F1's lines as fresh lines. Where the fixtures hold fewer than three distinct lines, I say so. Lines from the test file's own briefs are marked *(test brief, not a fixture)*. No line was invented for the receipt.

**`:along <extent> <length>` on a freedom: a slide and its distance** (new: the figure after the direction)
1. F4: `(define rig.hoist.luff :kind freedom :along height -5800 mm)`. "Define luff, of the hoist, a freedom along the mast's height, minus five thousand eight hundred millimetres." A new reader takes it as: from where it rests, the sail travels 5800 mm down the mast, up being positive.
2. F1, its second leg: `(define proa.beam-fold.fold … :along length -2400 mm …)`. "… along its length, minus two thousand four hundred millimetres."
3. F1, its third leg: `(… :along height 275 mm)`. "… along its height, two hundred and seventy-five millimetres."
Two distinct fixture lines: F1 carries two of these legs.

**`:about <extent> <angle>` on a freedom: a turn and its distance** (new). One fixture line, F1:
1. `(define proa.beam-fold.fold :kind freedom :about length 90 deg :along length -2400 mm :along height 275 mm)`. "Define fold, of the beam fold, a freedom about the pod beam's length ninety degrees, along its length minus two thousand four hundred millimetres, along its height two hundred and seventy-five millimetres." A new reader takes it as: from where it rests, the ama beam ends a quarter turn over, 2400 mm back along the pod beam and 275 mm up.
2. *(test brief, not a fixture; refused)* `(define drive.azimuth.roll :kind freedom :about width 90 deg :along height 10 mm :all-round)`. "Define roll … about the pod's width ninety degrees, along its height ten millimetres, all round." Refused: several legs end where they put the part.
3. *(test brief, not a fixture; refused)* `(define drive.azimuth.roll :kind freedom :about width 360 deg :all-round)`. "… about the pod's width three hundred and sixty degrees, all round." Refused: all round has no distance.

**Several legs on one freedom** (`:about`/`:along` said again; new). One fixture line, F1's above. Read aloud, the legs are one movement: "a quarter turn about its length, back 2400, up 275".

**`require <freedom> :at <figure>`: now also where the joint's part is placed** (changed meaning, same slot)
1. F1: `(require proa.beam-fold.fold :held :at 90 deg :when folded)`. "Require the beam fold's fold held at ninety degrees when folded." The ama beam is placed folded from this: on the pod beam's top, turned. A freedom of several legs is said in its first leg's unit.
2. F4: `(require rig.hoist.luff :at -5800 mm :when lowered)`. "Require the hoist's luff at minus five thousand eight hundred millimetres when lowered." The sail is drawn 5800 mm down.
3. F3: `(require head.first-swivel.a :held :at 30 deg :when compound)`. "Require the first swivel's a held at thirty degrees when compound." The body is not placed: thirty degrees is not a quarter turn.

**`connect … :freedoms n :on … :from …`: the joint's landing is where it rests** (changed meaning; printed `at rest`)
1. F1: `(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1 :on right :from left)`. "Connect the ama beam to the pod beam as the beam fold, leaving one freedom, on its right from the left." It rests there; folded is where its value puts it.
2. F2: `(connect drive.duct :to drive.pod :as azimuth :freedoms 1 :on bottom :from top :chosen "…")`. "Connect the duct to the pod as the azimuth, leaving one freedom, on its bottom from the top."
3. *(test brief, not a fixture)* `(connect kit.arm :to kit.base :as swing :freedoms 1 :on top :from bottom)`. "Connect the arm to the base as the swing, leaving one freedom, on its top from the bottom."

**Gone.** These are cad-core-100's lines, now refused:
- `(define proa.beam-fold.fold :kind freedom :along path)`;
- `(limit proa.beam-fold.fold :from deployed :to folded)`;
- the position line `(connect proa.beam-fold :on top :from bottom :turned 90 deg :about x :when folded)`.

The first is refused with the legs' form. The second is refused because `limit` takes no `:from`. The third is refused because a joint's place in a state is its freedoms' values there.

## F1, F4 and F6 in full, with their reports as printed

**F1** (`f1_folding_beam.cad`):

```
\ F1, the proa's folding beam (cad-core-099, answer 4; build cad-core-100; direction and distance, cad-core-101)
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
define proa.beam-fold.fold :kind freedom :about length 90 deg :along length -2400 mm :along height 275 mm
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
connect proa.fold-linkage :considered "a linkage whose path turns the ama on its side as it swings over the pod"
connect proa.fold-linkage :released :when deployed
```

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
  joint       proa.beam-fold, proa.beam.folding.ama-beam to proa.beam.folding.pod-beam: leaves 1 freedom, fold, about the pod beam's length 90 deg (+ anticlockwise seen from its right), along its length -2400 mm (+ toward its right), along its height 275 mm (+ up)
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
    fold        a freedom about the pod beam's length 90 deg, along its length -2400 mm, along its height 275 mm; found held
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
    fold        a freedom about the pod beam's length 90 deg, along its length -2400 mm, along its height 275 mm; not yet testable: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama on its side as it swings over the pod")
    released    `proa.fold-clamps`
boxes, folded, taking proa.beam.folding
  proa.beam.folding.pod-beam  x 0..2400  y 0..300  z 0..250
  proa.beam.folding.ama-beam  x 0..2400  y 25..275  z 250..550
  not placed        proa.beam.folding.pod-beam.sockets: `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.pod-beam.clamps: `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.spigots: `proa.beam.folding.ama-beam.spigots` is 4 off: its spacing is not said yet
  not placed        proa.beam.folding.ama-beam.clamps: `proa.beam.folding.ama-beam.clamps` is 4 off: its spacing is not said yet
  places            proa.beam-fold: proa.beam.folding.ama-beam
  released          proa.fold-sockets
  released          proa.fold-clamps
  not placed        proa.fold-linkage: where it lands is not said yet
  envelope          so far 2400 mm 300 mm 550 mm; not yet in: `proa.beam.folding.pod-beam.sockets`, `proa.beam.folding.pod-beam.clamps`, `proa.beam.folding.ama-beam.spigots`, `proa.beam.folding.ama-beam.clamps`
movement, when folded, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: not yet testable
    fold        a freedom about the pod beam's length 90 deg, along its length -2400 mm, along its height 275 mm; not yet testable: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama on its side as it swings over the pod")
    not yet testable  require proa.beam-fold.fold :held :at 90 deg :when folded: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama on its side as it swings over the pod")
    released    `proa.fold-clamps`
open questions
  `proa.beam.folding.pod-beam.sockets` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.beam.folding.pod-beam.clamps` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.beam.folding.ama-beam.spigots` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.beam.folding.ama-beam.clamps` is 4 off: its spacing is not said yet (`:spaced`, `:along`)
  `proa.fold-linkage`: where it lands is not said yet (`:on`, `:from`, `:at`)
  `proa.beam`: which alternative is not chosen yet, a private choice (proa.beam.folding)
  `proa.fold-linkage` is considered: a linkage whose path turns the ama on its side as it swings over the pod
  `proa.beam` is not connected: not yet part of `proa`
```

In `folding` the ama beam is drawn at rest. No value is said there, and the fold is free: the boxes draw a freedom with no value at rest (deviation 4).

**F4** (`f4_halyard.cad`):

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

**F6** (`f6_dog_clutch.cad`, unchanged in this item):

```
\ F6, a dog clutch sliding on a gear shaft between two gears (cad-core-099, answer 4; build cad-core-100)
define box :kind product
define box.shaft :kind part :envelope 300 mm 40 mm 40 mm
define box.first-gear :kind part :envelope 20 mm 120 mm 120 mm
define box.clutch :kind part :envelope 40 mm 70 mm 70 mm
define box.second-gear :kind part :envelope 20 mm 100 mm 100 mm
define box.first :kind state
define box.neutral :kind state
define box.second :kind state

define box.shaft.splines :kind interface :offers spline :about length
define box.clutch.splines :kind interface :offers spline :about length
define box.shaft.first-seat :kind interface :offers journal :about length
define box.first-gear.bore :kind interface :offers bore :about length
define box.shaft.second-seat :kind interface :offers journal :about length
define box.second-gear.bore :kind interface :offers bore :about length

\ intent; the joints are clicks, so each is also one of its own means
connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1
define box.select.travel :kind freedom :along length :in-steps
define box.select.drive :kind freedom :about length
require box.select.drive :carried
limit box.select.travel :at-least -8 mm
limit box.select.travel :at-most 8 mm
require box.select.travel :at -8 mm :when first
require box.select.travel :at 0 mm :when neutral
require box.select.travel :at 8 mm :when second

connect box.first-gear.bore :to box.shaft.first-seat :as first-on-shaft :freedoms 1
define box.first-on-shaft.turn :kind freedom :about length :all-round
require box.first-on-shaft.turn :held :when first

connect box.second-gear.bore :to box.shaft.second-seat :as second-on-shaft :freedoms 1
define box.second-on-shaft.turn :kind freedom :about length :all-round
require box.second-on-shaft.turn :held :when second

\ the rest of the means
define box.shaft.first-shoulders :kind interface :offers shoulder :off 2 :about length
define box.first-gear.faces :kind interface :offers face :off 2 :about length
connect box.first-gear.faces :to box.shaft.first-shoulders :as first-shoulders
define box.clutch.first-dogs :kind interface :offers dog :on left
define box.first-gear.dogs :kind interface :offers dog :on right
connect box.clutch.first-dogs :to box.first-gear.dogs :as first-dogs
connect box.first-dogs :released :when neutral
connect box.first-dogs :released :when second
define box.shaft.second-shoulders :kind interface :offers shoulder :off 2 :about length
define box.second-gear.faces :kind interface :offers face :off 2 :about length
connect box.second-gear.faces :to box.shaft.second-shoulders :as second-shoulders
define box.clutch.second-dogs :kind interface :offers dog :on right
define box.second-gear.dogs :kind interface :offers dog :on left
connect box.clutch.second-dogs :to box.second-gear.dogs :as second-dogs
connect box.second-dogs :released :when first
connect box.second-dogs :released :when neutral
```

```
tree
  box  product
    shaft  part, envelope 300 mm 40 mm 40 mm
      splines  interface, offers spline
      first-seat  interface, offers journal
      second-seat  interface, offers journal
      first-shoulders  interface, 2 off, offers shoulder
      second-shoulders  interface, 2 off, offers shoulder
    first-gear  part, envelope 20 mm 120 mm 120 mm
      bore  interface, offers bore
      faces  interface, 2 off, offers face
      dogs  interface, offers dog, on its right
    clutch  part, envelope 40 mm 70 mm 70 mm
      splines  interface, offers spline
      first-dogs  interface, offers dog, on its left
      second-dogs  interface, offers dog, on its right
    second-gear  part, envelope 20 mm 100 mm 100 mm
      bore  interface, offers bore
      faces  interface, 2 off, offers face
      dogs  interface, offers dog, on its left
    first  state
    neutral  state
    second  state
connections
  joint       box.select, box.clutch.splines to box.shaft.splines, spline in spline: leaves 1 freedom, travel, along the shaft's length (+ toward its right), in steps; carries drive
              matched so far: spline in spline, 1 to 1, by the table leaves the slide along it, nothing crosses; open: where `box.shaft.splines` sits on its part is not said
  joint       box.first-on-shaft, box.first-gear.bore to box.shaft.first-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round
              matched so far: journal in bore, 1 to 1, by the table leaves the turn about its axis and the slide along it, nothing crosses; open: where `box.shaft.first-seat` sits on its part is not said
  joint       box.second-on-shaft, box.second-gear.bore to box.shaft.second-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round
              matched so far: journal in bore, 1 to 1, by the table leaves the turn about its axis and the slide along it, nothing crosses; open: where `box.shaft.second-seat` sits on its part is not said
  fixed       box.first-shoulders, box.first-gear.faces to box.shaft.first-shoulders: rigid in every state
              matched so far: face on face, 2 to 2, by the table leaves the slides across it and the turn about its axis, nothing crosses; open: where `box.shaft.first-shoulders` sits on its part is not said
  fixed       box.first-dogs, box.clutch.first-dogs to box.first-gear.dogs: rigid in every state; released when neutral; released when second
              matched so far: dog in dog, 1 to 1, by the table leaves all six, nothing crosses; open: the size of `box.clutch.first-dogs` is not said
  fixed       box.second-shoulders, box.second-gear.faces to box.shaft.second-shoulders: rigid in every state
              matched so far: face on face, 2 to 2, by the table leaves the slides across it and the turn about its axis, nothing crosses; open: where `box.shaft.second-shoulders` sits on its part is not said
  fixed       box.second-dogs, box.clutch.second-dogs to box.second-gear.dogs: rigid in every state; released when first; released when neutral
              matched so far: dog in dog, 1 to 1, by the table leaves all six, nothing crosses; open: the size of `box.clutch.second-dogs` is not said
design  outline
sources  of 44 statements, 0 rest on the V&S, 0 hold something chosen, 44 say neither
boxes, first
  box.shaft  x 0..300  y 0..40  z 0..40
  not placed        box.shaft.splines: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.shaft.first-seat: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.shaft.second-seat: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.shaft.first-shoulders: where `box.shaft.first-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.shaft.second-shoulders: where `box.shaft.second-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.first-gear: `box.first-on-shaft`: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.clutch: `box.select`: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.second-gear: `box.second-on-shaft`: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.select: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.first-on-shaft: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.second-on-shaft: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.first-shoulders: where `box.shaft.first-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.first-dogs: no connection with a landing reaches it from `box.shaft`
  not placed        box.second-shoulders: where `box.shaft.second-shoulders` sits on its part is not said yet (`:on`)
  released          box.second-dogs
  envelope          so far 300 mm 40 mm 40 mm; not yet in: `box.shaft.splines`, `box.shaft.first-seat`, `box.shaft.second-seat`, `box.shaft.first-shoulders`, `box.shaft.second-shoulders`, `box.first-gear`, `box.clutch`, `box.second-gear`
movement, when first
  box.select, clutch to shaft: leaves 1 freedom, free here: met
    travel      a freedom along the shaft's length, in steps; found free
                because `box.select`, spline in spline, about the shaft's length: leaves the slide along it
    drive       a freedom about the shaft's length, carried; found taken
    met         require box.select.drive :carried: found taken
    met         require box.select.travel :at -8 mm :when first: within its limits
    stops       -8 mm and 8 mm: nothing in the means says what stops it: not yet testable
  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, held here: met
    turn        a freedom about the shaft's length, all round; found held
                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
                and through `clutch`: `box.first-dogs`, dog in dog, engaged: leaves all but the turn about the first gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along it
    met         require box.first-on-shaft.turn :held :when first: found held
    note        held more than once: 2 more than needed
  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
    note        held more than once: 2 more than needed
    released    `box.second-dogs`
boxes, neutral
  box.shaft  x 0..300  y 0..40  z 0..40
  not placed        box.shaft.splines: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.shaft.first-seat: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.shaft.second-seat: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.shaft.first-shoulders: where `box.shaft.first-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.shaft.second-shoulders: where `box.shaft.second-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.first-gear: `box.first-on-shaft`: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.clutch: `box.select`: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.second-gear: `box.second-on-shaft`: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.select: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.first-on-shaft: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.second-on-shaft: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.first-shoulders: where `box.shaft.first-shoulders` sits on its part is not said yet (`:on`)
  released          box.first-dogs
  not placed        box.second-shoulders: where `box.shaft.second-shoulders` sits on its part is not said yet (`:on`)
  released          box.second-dogs
  envelope          so far 300 mm 40 mm 40 mm; not yet in: `box.shaft.splines`, `box.shaft.first-seat`, `box.shaft.second-seat`, `box.shaft.first-shoulders`, `box.shaft.second-shoulders`, `box.first-gear`, `box.clutch`, `box.second-gear`
movement, when neutral
  box.select, clutch to shaft: leaves 1 freedom, free here: met
    travel      a freedom along the shaft's length, in steps; found free
                because `box.select`, spline in spline, about the shaft's length: leaves the slide along it
    drive       a freedom about the shaft's length, carried; found taken
    met         require box.select.drive :carried: found taken
    met         require box.select.travel :at 0 mm :when neutral: within its limits
    stops       -8 mm and 8 mm: nothing in the means says what stops it: not yet testable
  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
    note        held more than once: 2 more than needed
    released    `box.first-dogs`
  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
    note        held more than once: 2 more than needed
    released    `box.second-dogs`
boxes, second
  box.shaft  x 0..300  y 0..40  z 0..40
  not placed        box.shaft.splines: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.shaft.first-seat: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.shaft.second-seat: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.shaft.first-shoulders: where `box.shaft.first-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.shaft.second-shoulders: where `box.shaft.second-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.first-gear: `box.first-on-shaft`: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.clutch: `box.select`: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.second-gear: `box.second-on-shaft`: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.select: where `box.shaft.splines` sits on its part is not said yet (`:on`)
  not placed        box.first-on-shaft: where `box.shaft.first-seat` sits on its part is not said yet (`:on`)
  not placed        box.second-on-shaft: where `box.shaft.second-seat` sits on its part is not said yet (`:on`)
  not placed        box.first-shoulders: where `box.shaft.first-shoulders` sits on its part is not said yet (`:on`)
  released          box.first-dogs
  not placed        box.second-shoulders: where `box.shaft.second-shoulders` sits on its part is not said yet (`:on`)
  not placed        box.second-dogs: no connection with a landing reaches it from `box.shaft`
  envelope          so far 300 mm 40 mm 40 mm; not yet in: `box.shaft.splines`, `box.shaft.first-seat`, `box.shaft.second-seat`, `box.shaft.first-shoulders`, `box.shaft.second-shoulders`, `box.first-gear`, `box.clutch`, `box.second-gear`
movement, when second
  box.select, clutch to shaft: leaves 1 freedom, free here: met
    travel      a freedom along the shaft's length, in steps; found free
                because `box.select`, spline in spline, about the shaft's length: leaves the slide along it
    drive       a freedom about the shaft's length, carried; found taken
    met         require box.select.drive :carried: found taken
    met         require box.select.travel :at 8 mm :when second: within its limits
    stops       -8 mm and 8 mm: nothing in the means says what stops it: not yet testable
  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
    note        held more than once: 2 more than needed
    released    `box.first-dogs`
  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, held here: met
    turn        a freedom about the shaft's length, all round; found held
                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
                and through `clutch`: `box.second-dogs`, dog in dog, engaged: leaves all but the turn about the second gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along it
    met         require box.second-on-shaft.turn :held :when second: found held
    note        held more than once: 2 more than needed
open questions
  `box.shaft.splines`: where it sits on its part is not said yet (`:on`)
  `box.shaft.first-seat`: where it sits on its part is not said yet (`:on`)
  `box.shaft.second-seat`: where it sits on its part is not said yet (`:on`)
  `box.shaft.first-shoulders`: where it sits on its part is not said yet (`:on`)
  `box.shaft.second-shoulders`: where it sits on its part is not said yet (`:on`)
  `box.first-gear.bore`: where it sits on its part is not said yet (`:on`)
  `box.first-gear.faces`: where it sits on its part is not said yet (`:on`)
  `box.clutch.splines`: where it sits on its part is not said yet (`:on`)
  `box.second-gear.bore`: where it sits on its part is not said yet (`:on`)
  `box.second-gear.faces`: where it sits on its part is not said yet (`:on`)
  `box.shaft.first-shoulders` is 2 off: its spacing is not said yet (`:spaced`, `:along`)
  `box.shaft.second-shoulders` is 2 off: its spacing is not said yet (`:spaced`, `:along`)
  `box.first-gear.faces` is 2 off: its spacing is not said yet (`:spaced`, `:along`)
  `box.second-gear.faces` is 2 off: its spacing is not said yet (`:spaced`, `:along`)
```

**F6 before and after** (before: `check_brief` built at a70fb83, cad-core-100 as accepted; after: c9630d5). This is a unified diff of the two reports, timing line left out. Every line not shown is the same.

```diff
@@ -22,20 +22,20 @@
     neutral  state
     second  state
 connections
-  joint       box.select, box.clutch.splines to box.shaft.splines, spline in spline: leaves 1 freedom, travel, along the shaft's length, in steps; carries drive
-              matched so far: spline in spline, 1 to 1, rigid, nothing crosses; open: where `box.shaft.splines` sits on its part is not said
+  joint       box.select, box.clutch.splines to box.shaft.splines, spline in spline: leaves 1 freedom, travel, along the shaft's length (+ toward its right), in steps; carries drive
+              matched so far: spline in spline, 1 to 1, by the table leaves the slide along it, nothing crosses; open: where `box.shaft.splines` sits on its part is not said
   joint       box.first-on-shaft, box.first-gear.bore to box.shaft.first-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round
-              matched so far: journal in bore, 1 to 1, rigid, nothing crosses; open: where `box.shaft.first-seat` sits on its part is not said
+              matched so far: journal in bore, 1 to 1, by the table leaves the turn about its axis and the slide along it, nothing crosses; open: where `box.shaft.first-seat` sits on its part is not said
   joint       box.second-on-shaft, box.second-gear.bore to box.shaft.second-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round
-              matched so far: journal in bore, 1 to 1, rigid, nothing crosses; open: where `box.shaft.second-seat` sits on its part is not said
+              matched so far: journal in bore, 1 to 1, by the table leaves the turn about its axis and the slide along it, nothing crosses; open: where `box.shaft.second-seat` sits on its part is not said
   fixed       box.first-shoulders, box.first-gear.faces to box.shaft.first-shoulders: rigid in every state
-              matched so far: face on face, 2 to 2, rigid, nothing crosses; open: where `box.shaft.first-shoulders` sits on its part is not said
+              matched so far: face on face, 2 to 2, by the table leaves the slides across it and the turn about its axis, nothing crosses; open: where `box.shaft.first-shoulders` sits on its part is not said
   fixed       box.first-dogs, box.clutch.first-dogs to box.first-gear.dogs: rigid in every state; released when neutral; released when second
-              matched so far: dog in dog, 1 to 1, rigid, nothing crosses; open: the size of `box.clutch.first-dogs` is not said
+              matched so far: dog in dog, 1 to 1, by the table leaves all six, nothing crosses; open: the size of `box.clutch.first-dogs` is not said
   fixed       box.second-shoulders, box.second-gear.faces to box.shaft.second-shoulders: rigid in every state
-              matched so far: face on face, 2 to 2, rigid, nothing crosses; open: where `box.shaft.second-shoulders` sits on its part is not said
+              matched so far: face on face, 2 to 2, by the table leaves the slides across it and the turn about its axis, nothing crosses; open: where `box.shaft.second-shoulders` sits on its part is not said
   fixed       box.second-dogs, box.clutch.second-dogs to box.second-gear.dogs: rigid in every state; released when first; released when neutral
-              matched so far: dog in dog, 1 to 1, rigid, nothing crosses; open: the size of `box.clutch.second-dogs` is not said
+              matched so far: dog in dog, 1 to 1, by the table leaves all six, nothing crosses; open: the size of `box.clutch.second-dogs` is not said
 design  outline
 sources  of 44 statements, 0 rest on the V&S, 0 hold something chosen, 44 say neither
 boxes, first
@@ -59,22 +59,23 @@
 movement, when first
   box.select, clutch to shaft: leaves 1 freedom, free here: met
     travel      a freedom along the shaft's length, in steps; found free
-                because `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
+                because `box.select`, spline in spline, about the shaft's length: leaves the slide along it
     drive       a freedom about the shaft's length, carried; found taken
     met         require box.select.drive :carried: found taken
     met         require box.select.travel :at -8 mm :when first: within its limits
-    released    `box.second-dogs`
+    stops       -8 mm and 8 mm: nothing in the means says what stops it: not yet testable
   box.first-on-shaft, first-gear to shaft: leaves 1 freedom, held here: met
     turn        a freedom about the shaft's length, all round; found held
-                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
-                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
-                and through `clutch`: `box.first-dogs`, dog in dog, engaged: leaves all but the turn about the first gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
+                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
+                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
+                and through `clutch`: `box.first-dogs`, dog in dog, engaged: leaves all but the turn about the first gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along it
     met         require box.first-on-shaft.turn :held :when first: found held
-    released    `box.second-dogs`
+    note        held more than once: 2 more than needed
   box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met
     turn        a freedom about the shaft's length, all round; found free
-                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
-                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
+                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
+                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
+    note        held more than once: 2 more than needed
     released    `box.second-dogs`
 boxes, neutral
   box.shaft  x 0..300  y 0..40  z 0..40
@@ -97,21 +98,23 @@
 movement, when neutral
   box.select, clutch to shaft: leaves 1 freedom, free here: met
     travel      a freedom along the shaft's length, in steps; found free
-                because `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
+                because `box.select`, spline in spline, about the shaft's length: leaves the slide along it
     drive       a freedom about the shaft's length, carried; found taken
     met         require box.select.drive :carried: found taken
     met         require box.select.travel :at 0 mm :when neutral: within its limits
-    released    `box.first-dogs`, `box.second-dogs`
+    stops       -8 mm and 8 mm: nothing in the means says what stops it: not yet testable
   box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met
     turn        a freedom about the shaft's length, all round; found free
-                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
-                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
-    released    `box.first-dogs`, `box.second-dogs`
+                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
+                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
+    note        held more than once: 2 more than needed
+    released    `box.first-dogs`
   box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met
     turn        a freedom about the shaft's length, all round; found free
-                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
-                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
-    released    `box.first-dogs`, `box.second-dogs`
+                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
+                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
+    note        held more than once: 2 more than needed
+    released    `box.second-dogs`
 boxes, second
   box.shaft  x 0..300  y 0..40  z 0..40
   not placed        box.shaft.splines: where `box.shaft.splines` sits on its part is not said yet (`:on`)
@@ -133,23 +136,24 @@
 movement, when second
   box.select, clutch to shaft: leaves 1 freedom, free here: met
     travel      a freedom along the shaft's length, in steps; found free
-                because `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
+                because `box.select`, spline in spline, about the shaft's length: leaves the slide along it
     drive       a freedom about the shaft's length, carried; found taken
     met         require box.select.drive :carried: found taken
     met         require box.select.travel :at 8 mm :when second: within its limits
-    released    `box.first-dogs`
+    stops       -8 mm and 8 mm: nothing in the means says what stops it: not yet testable
   box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met
     turn        a freedom about the shaft's length, all round; found free
-                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
-                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
+                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
+                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
+    note        held more than once: 2 more than needed
     released    `box.first-dogs`
   box.second-on-shaft, second-gear to shaft: leaves 1 freedom, held here: met
     turn        a freedom about the shaft's length, all round; found held
-                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
-                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
-                and through `clutch`: `box.second-dogs`, dog in dog, engaged: leaves all but the turn about the second gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
+                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it
+                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about and the slides across it
+                and through `clutch`: `box.second-dogs`, dog in dog, engaged: leaves all but the turn about the second gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along it
     met         require box.second-on-shaft.turn :held :when second: found held
-    released    `box.first-dogs`
+    note        held more than once: 2 more than needed
 open questions
   `box.shaft.splines`: where it sits on its part is not said yet (`:on`)
   `box.shaft.first-seat`: where it sits on its part is not said yet (`:on`)
```

## S7 for the owner: the two frozen briefs, the eleven lines and the reports, before and after

The files are not changed (the prompt). I rewrote copies by 099's rule of rewriting (answer 6, S7), and by nothing else:
- `:freedoms 1` goes on the line that makes the connection;
- a freedom is defined under it, the world's x, y, z read as the length, width and height of the `:to` part, unturned;
- a `require … :held` goes in each other state where the old line said `:allows … :when <state>`.

The copies were read by `check_brief` at c9630d5, beside the originals in a scratch copy of the project.

### The proa (`examples/proa/proa-brief.cad`): three lines, each becoming four (the making line takes `:freedoms 1`)

```diff
69,70c69,72
< connect proa.beams.main-beam :to proa.hulls.main-hull.seat-pod :as hull-side-sockets :rests-on "4.1, 4.2" :chosen "each socket's axis stands 80 in from the pod's edge (y 1420), so that folded the inner half lies over the pod, flush with its edge."
< connect proa.hull-side-sockets :allows turn :about z :when folding :rests-on "4.2"
---
> connect proa.beams.main-beam :to proa.hulls.main-hull.seat-pod :as hull-side-sockets :freedoms 1 :rests-on "4.1, 4.2" :chosen "each socket's axis stands 80 in from the pod's edge (y 1420), so that folded the inner half lies over the pod, flush with its edge."
> define proa.hull-side-sockets.swing :kind freedom :about height :rests-on "4.2"
> require proa.hull-side-sockets.swing :held :when sailing
> require proa.hull-side-sockets.swing :held :when folded
79,80c81,84
< connect proa.beams.main-beam.twin-jointed.outer-half :to proa.beams.main-beam.twin-jointed.inner-half :as fold-joints :on back :from front :rests-on "4.2"
< connect proa.fold-joints :allows turn :about z :when folding :rests-on "4.2"
---
> connect proa.beams.main-beam.twin-jointed.outer-half :to proa.beams.main-beam.twin-jointed.inner-half :as fold-joints :freedoms 1 :on back :from front :rests-on "4.2"
> define proa.fold-joints.swing :kind freedom :about height :rests-on "4.2"
> require proa.fold-joints.swing :held :when sailing
> require proa.fold-joints.swing :held :when folded
85,86c89,92
< connect proa.beams.main-beam :to proa.hulls.ama :as ama-side-sockets :rests-on "4.1, 4.2" :chosen "where the socket stands on the ama is one place in every state: 380 in from the ama's inner side and under the beam's station, by the fold: folded, the outer half lies beside the inner, its socket 160 outboard of the hull-side one (y 1580), and the ama's inner side is o = 300 under the pod (y 1200); so 1580 - 1200."
< connect proa.ama-side-sockets :allows turn :about z :when folding :rests-on "4.2"
---
> connect proa.beams.main-beam :to proa.hulls.ama :as ama-side-sockets :freedoms 1 :rests-on "4.1, 4.2" :chosen "where the socket stands on the ama is one place in every state: 380 in from the ama's inner side and under the beam's station, by the fold: folded, the outer half lies beside the inner, its socket 160 outboard of the hull-side one (y 1580), and the ama's inner side is o = 300 under the pod (y 1200); so 1580 - 1200."
> define proa.ama-side-sockets.swing :kind freedom :about height :rests-on "4.2"
> require proa.ama-side-sockets.swing :held :when sailing
> require proa.ama-side-sockets.swing :held :when folded
```

**Its report after:** refused, at three lines.

```
refused
  line 75  C0097 brief: line 75: a joint's place in a state comes from its freedoms' values there (`require proa.hull-side-sockets.<freedom> :at <figure> :when <state>`): where it rests is said once, for every state
  line 85  C0097 brief: line 85: a joint's place in a state comes from its freedoms' values there (`require proa.fold-joints.<freedom> :at <figure> :when <state>`): where it rests is said once, for every state
  line 95  C0097 brief: line 95: a joint's place in a state comes from its freedoms' values there (`require proa.ama-side-sockets.<freedom> :at <figure> :when <state>`): where it rests is said once, for every state
```

Those three lines are not among the eleven. They are the proa's `:when folded` lines: two `:carried-by … :turned 90 deg … :when folded` carrier lines and `connect proa.fold-joints :turned 180 deg :about z :when folded`. Under S5a a joint's place in a state comes from its freedoms' values, so a joint's position line said `:when` is refused, and the refusal reaches carrier lines too.

A full rewrite would put the folded place into the value. For example:
- `require proa.fold-joints.swing :held :at 180 deg :when folded`;
- the sockets' freedoms in legs (about height 90 deg, and the slides that carry the half from its sailing place to its folded one).

That is a change to lines the rule does not name, so I did not make it (open question 1).

**Its report before** (as today, unchanged by this item):

```
modules
  hulls  provides "floats and carries the crew, their stores and the helm"
    public   proa.hull-side-sockets, to beams
    public   proa.ama-side-sockets, to beams
    private  proa.lee-pod-joint
    private  proa.seat-pod-joint
    private  proa.ama-clamp
    private  proa.diagonal-stays
  beams  provides "holds the ama at sailing width and folds it in, afloat"
    public   proa.hull-side-sockets, to hulls
    public   proa.ama-side-sockets, to hulls
    private  proa.fold-joints
  rig  provides "drives the hull by wind"
    nothing crosses it: not connected
  boards  provides "steers and resists leeway"
    nothing crosses it: not connected
tree
  proa  product
    sailing  state
    folding  state
    folded  state
    hulls  module
      main-hull  part, envelope 8000 mm 1100 mm 1500 mm
        lee-pod  part, envelope 2400 mm 800 mm 600 mm
        seat-pod  part, envelope 4000 mm 400 mm 50 mm
      ama  part, envelope 6000 mm 550 mm 1000 mm
    beams  module
      main-beam  assembly
        one-piece  alternative
          beam  part, 2 off, 3700 mm apart along its length, envelope 160 mm 3500 mm 160 mm
        twin-jointed  alternative, preferred
          inner-half  part, 2 off, 3700 mm apart along its length, envelope 160 mm 1740 mm 160 mm
          outer-half  part, 2 off, 3700 mm apart along its length, envelope 160 mm 1740 mm 160 mm
    rig  module
    boards  module
connections
  fixed       proa.lee-pod-joint, proa.hulls.main-hull.lee-pod to proa.hulls.main-hull: rigid in every state, on its front from the back at 0 mm 450 mm
  fixed       proa.seat-pod-joint, proa.hulls.main-hull.seat-pod to proa.hulls.main-hull: rigid in every state, on its back from the front at 0 mm 375 mm
  fixed       proa.hull-side-sockets, proa.beams.main-beam to proa.hulls.main-hull.seat-pod: rigid in every state; turn about z when folding
                carried by proa.beams.main-beam.twin-jointed.inner-half: in every state, on its top from the bottom at 0 mm 910 mm; turned 90 deg about z when folded, on its top from the bottom at 790 mm 120 mm
                carried by proa.beams.main-beam.one-piece.beam: in every state, on its top from the bottom at 0 mm 1790 mm
  private     proa.fold-joints, proa.beams.main-beam.twin-jointed.outer-half to proa.beams.main-beam.twin-jointed.inner-half: rigid in every state, on its back from the front at 0 mm 0 mm; turn about z when folding; rigid, turned 180 deg about z when folded
  fixed       proa.ama-side-sockets, proa.beams.main-beam to proa.hulls.ama: rigid in every state; turn about z when folding
                carried by proa.beams.main-beam.twin-jointed.outer-half: in every state, on its top from the bottom at 0 mm -685 mm; turned 90 deg about z when folded, on its top from the bottom at 790 mm 105 mm
                carried by proa.beams.main-beam.one-piece.beam: in every state, on its top from the bottom at 0 mm -1565 mm
  fixed       proa.ama-clamp, proa.hulls.ama to proa.hulls.main-hull.seat-pod: rigid only when folded, on its bottom from the top at 0 mm 175 mm
  fixed       proa.diagonal-stays, proa.hulls.main-hull.seat-pod to proa.hulls.ama: rigid in every state; released when folding; released when folded
design  outline: every connection fixed; 2 alternatives not chosen behind them, private (proa.beams.main-beam.one-piece; proa.beams.main-beam.twin-jointed, preferred)
sources  of 41 statements, 41 rest on the V&S, 18 hold something chosen, 0 say neither
boxes, sailing, taking proa.beams.main-beam.one-piece
  proa.hulls.main-hull  x 0..8000  y 0..1100  z 0..1500
  proa.hulls.main-hull.lee-pod  x 2800..5200  y -800..0  z 900..1500
  proa.hulls.main-hull.seat-pod  x 2000..6000  y 1100..1500  z 1100..1150
  proa.hulls.ama  x 1000..7000  y 4380..4930  z 150..1150
  proa.beams.main-beam.one-piece.beam[1]  x 2070..2230  y 1340..4840  z 1150..1310
  proa.beams.main-beam.one-piece.beam[2]  x 5770..5930  y 1340..4840  z 1150..1310
  places            proa.lee-pod-joint: proa.hulls.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.hulls.main-hull.seat-pod
  places            proa.hull-side-sockets: proa.beams.main-beam.one-piece.beam
  places            proa.ama-side-sockets: proa.hulls.ama
  not placed        proa.diagonal-stays: where it lands is not said yet
  clear             proa.beams.main-beam.one-piece.beam: 3540 mm between copies
  envelope          8000 mm 5730 mm 1500 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
  not yet testable  limit proa.sailing-span :at-least 5000 mm :when sailing: a measure between sides is read from the build's facts, not from boxes
boxes, sailing, taking proa.beams.main-beam.twin-jointed
  proa.hulls.main-hull  x 0..8000  y 0..1100  z 0..1500
  proa.hulls.main-hull.lee-pod  x 2800..5200  y -800..0  z 900..1500
  proa.hulls.main-hull.seat-pod  x 2000..6000  y 1100..1500  z 1100..1150
  proa.hulls.ama  x 1000..7000  y 4360..4910  z 150..1150
  proa.beams.main-beam.twin-jointed.inner-half[1]  x 2070..2230  y 1340..3080  z 1150..1310
  proa.beams.main-beam.twin-jointed.inner-half[2]  x 5770..5930  y 1340..3080  z 1150..1310
  proa.beams.main-beam.twin-jointed.outer-half[1]  x 2070..2230  y 3080..4820  z 1150..1310
  proa.beams.main-beam.twin-jointed.outer-half[2]  x 5770..5930  y 3080..4820  z 1150..1310
  places            proa.lee-pod-joint: proa.hulls.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.hulls.main-hull.seat-pod
  places            proa.hull-side-sockets: proa.beams.main-beam.twin-jointed.inner-half
  places            proa.fold-joints: proa.beams.main-beam.twin-jointed.outer-half
  places            proa.ama-side-sockets: proa.hulls.ama
  not placed        proa.diagonal-stays: where it lands is not said yet
  clear             proa.beams.main-beam.twin-jointed.inner-half: 3540 mm between copies
  clear             proa.beams.main-beam.twin-jointed.outer-half: 3540 mm between copies
  envelope          8000 mm 5710 mm 1500 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
  not yet testable  limit proa.sailing-span :at-least 5000 mm :when sailing: a measure between sides is read from the build's facts, not from boxes
boxes, folding, taking proa.beams.main-beam.one-piece
  proa.hulls.main-hull  x 0..8000  y 0..1100  z 0..1500
  proa.hulls.main-hull.lee-pod  x 2800..5200  y -800..0  z 900..1500
  proa.hulls.main-hull.seat-pod  x 2000..6000  y 1100..1500  z 1100..1150
  proa.hulls.ama  x 1000..7000  y 4380..4930  z 150..1150
  proa.beams.main-beam.one-piece.beam[1]  x 2070..2230  y 1340..4840  z 1150..1310
  proa.beams.main-beam.one-piece.beam[2]  x 5770..5930  y 1340..4840  z 1150..1310
  places            proa.lee-pod-joint: proa.hulls.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.hulls.main-hull.seat-pod
  places            proa.hull-side-sockets: proa.beams.main-beam.one-piece.beam
  places            proa.ama-side-sockets: proa.hulls.ama
  released          proa.diagonal-stays
  clear             proa.beams.main-beam.one-piece.beam: 3540 mm between copies
  envelope          8000 mm 5730 mm 1500 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
boxes, folding, taking proa.beams.main-beam.twin-jointed
  proa.hulls.main-hull  x 0..8000  y 0..1100  z 0..1500
  proa.hulls.main-hull.lee-pod  x 2800..5200  y -800..0  z 900..1500
  proa.hulls.main-hull.seat-pod  x 2000..6000  y 1100..1500  z 1100..1150
  proa.hulls.ama  x 1000..7000  y 4360..4910  z 150..1150
  proa.beams.main-beam.twin-jointed.inner-half[1]  x 2070..2230  y 1340..3080  z 1150..1310
  proa.beams.main-beam.twin-jointed.inner-half[2]  x 5770..5930  y 1340..3080  z 1150..1310
  proa.beams.main-beam.twin-jointed.outer-half[1]  x 2070..2230  y 3080..4820  z 1150..1310
  proa.beams.main-beam.twin-jointed.outer-half[2]  x 5770..5930  y 3080..4820  z 1150..1310
  places            proa.lee-pod-joint: proa.hulls.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.hulls.main-hull.seat-pod
  places            proa.hull-side-sockets: proa.beams.main-beam.twin-jointed.inner-half
  places            proa.fold-joints: proa.beams.main-beam.twin-jointed.outer-half
  places            proa.ama-side-sockets: proa.hulls.ama
  released          proa.diagonal-stays
  clear             proa.beams.main-beam.twin-jointed.inner-half: 3540 mm between copies
  clear             proa.beams.main-beam.twin-jointed.outer-half: 3540 mm between copies
  envelope          8000 mm 5710 mm 1500 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
boxes, folded, taking proa.beams.main-beam.one-piece
  proa.hulls.main-hull  x 0..8000  y 0..1100  z 0..1500
  proa.hulls.main-hull.lee-pod  x 2800..5200  y -800..0  z 900..1500
  proa.hulls.main-hull.seat-pod  x 2000..6000  y 1100..1500  z 1100..1150
  proa.hulls.ama  x 1000..7000  y 1200..1750  z 100..1100
  proa.beams.main-beam.one-piece.beam[1]  x 2070..2230  y 1340..4840  z 1150..1310
  proa.beams.main-beam.one-piece.beam[2]  x 5770..5930  y 1340..4840  z 1150..1310
  places            proa.lee-pod-joint: proa.hulls.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.hulls.main-hull.seat-pod
  places            proa.hull-side-sockets: proa.beams.main-beam.one-piece.beam
  does not close    proa.ama-side-sockets: by 0 mm 3180 mm 50 mm, 3180.4 mm apart
  places            proa.ama-clamp: proa.hulls.ama
  released          proa.diagonal-stays
  clear             proa.beams.main-beam.one-piece.beam: 3540 mm between copies
  envelope          8000 mm 5640 mm 1500 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
  not met           limit proa.external-envelope.width :at-most 2550 mm :when folded: 5640 mm, by 3090 mm
boxes, folded, taking proa.beams.main-beam.twin-jointed
  proa.hulls.main-hull  x 0..8000  y 0..1100  z 0..1500
  proa.hulls.main-hull.lee-pod  x 2800..5200  y -800..0  z 900..1500
  proa.hulls.main-hull.seat-pod  x 2000..6000  y 1100..1500  z 1100..1150
  proa.hulls.ama  x 1000..7000  y 1200..1750  z 100..1100
  proa.beams.main-beam.twin-jointed.inner-half[1]  x 2070..3810  y 1340..1500  z 1150..1310
  proa.beams.main-beam.twin-jointed.inner-half[2]  x 5770..7510  y 1340..1500  z 1150..1310
  proa.beams.main-beam.twin-jointed.outer-half[1]  x 2070..3810  y 1500..1660  z 1150..1310
  proa.beams.main-beam.twin-jointed.outer-half[2]  x 5770..7510  y 1500..1660  z 1150..1310
  places            proa.lee-pod-joint: proa.hulls.main-hull.lee-pod
  places            proa.seat-pod-joint: proa.hulls.main-hull.seat-pod
  places            proa.hull-side-sockets: proa.beams.main-beam.twin-jointed.inner-half
  places            proa.fold-joints: proa.beams.main-beam.twin-jointed.outer-half
  does not close    proa.ama-side-sockets: by 0 mm 0 mm 50 mm, 50.0 mm apart
  places            proa.ama-clamp: proa.hulls.ama
  released          proa.diagonal-stays
  clear             proa.beams.main-beam.twin-jointed.inner-half: 1960 mm between copies
  clear             proa.beams.main-beam.twin-jointed.outer-half: 1960 mm between copies
  envelope          8000 mm 2550 mm 1500 mm
  met               limit proa.external-envelope.length :at-most 8000 mm: 8000 mm
  met               limit proa.external-envelope.width :at-most 2550 mm :when folded: 2550 mm
side by side, sailing
  connections
    proa.beams.main-beam.one-piece            1 not closed
    proa.beams.main-beam.twin-jointed         1 not closed
  limit proa.external-envelope.length :at-most 8000 mm
    proa.beams.main-beam.one-piece            met, 8000 mm
    proa.beams.main-beam.twin-jointed         met, 8000 mm
  limit proa.sailing-span :at-least 5000 mm :when sailing
    proa.beams.main-beam.one-piece            not yet testable: a measure between sides is read from the build's facts, not from boxes
    proa.beams.main-beam.twin-jointed         not yet testable: a measure between sides is read from the build's facts, not from boxes
side by side, folding
  connections
    proa.beams.main-beam.one-piece            every one closes, 1 released
    proa.beams.main-beam.twin-jointed         every one closes, 1 released
  limit proa.external-envelope.length :at-most 8000 mm
    proa.beams.main-beam.one-piece            met, 8000 mm
    proa.beams.main-beam.twin-jointed         met, 8000 mm
side by side, folded
  connections
    proa.beams.main-beam.one-piece            1 not closed, 1 released
    proa.beams.main-beam.twin-jointed         1 not closed, 1 released
  limit proa.external-envelope.length :at-most 8000 mm
    proa.beams.main-beam.one-piece            met, 8000 mm
    proa.beams.main-beam.twin-jointed         met, 8000 mm
  limit proa.external-envelope.width :at-most 2550 mm :when folded
    proa.beams.main-beam.one-piece            not met, 5640 mm, by 3090 mm
    proa.beams.main-beam.twin-jointed         met, 2550 mm
open questions
  `proa.diagonal-stays`: where it lands is not said yet (`:on`, `:from`, `:at`)
  `proa.beams.main-beam`: which alternative is not chosen yet, a private choice (proa.beams.main-beam.one-piece; proa.beams.main-beam.twin-jointed, preferred)
  `proa.rig` is not connected: not yet part of `proa`
  `proa.boards` is not connected: not yet part of `proa`
```

### The lathe (`crates/cad-vocab/tests/toolroom-lathe-brief.cad`): eight lines

```diff
128c128,129
< connect toolroom-lathe.headstock.main-spindle :to toolroom-lathe.headstock :as spindle-bearings :allows turn :about x
---
> connect toolroom-lathe.headstock.main-spindle :to toolroom-lathe.headstock :as spindle-bearings :freedoms 1
> define toolroom-lathe.spindle-bearings.turn :kind freedom :about length
135c136,137
< connect toolroom-lathe.main-saddle :to toolroom-lathe.bed :as z1-axis :on top :from bottom :at 0 mm 0 mm :allows slide :about x
---
> connect toolroom-lathe.main-saddle :to toolroom-lathe.bed :as z1-axis :on top :from bottom :at 0 mm 0 mm :freedoms 1
> define toolroom-lathe.z1-axis.travel :kind freedom :along length
141,142c143,146
< connect toolroom-lathe.rotary-cross-slide.slide :to toolroom-lathe.main-saddle :as cross-slide-ways :on top :from bottom :at 0 mm 0 mm :allows slide :about y
< connect toolroom-lathe.rotary-cross-slide.flush-table :to toolroom-lathe.rotary-cross-slide.slide :as table-bearing :on top :from bottom :at 0 mm 0 mm :allows turn :about z
---
> connect toolroom-lathe.rotary-cross-slide.slide :to toolroom-lathe.main-saddle :as cross-slide-ways :on top :from bottom :at 0 mm 0 mm :freedoms 1
> define toolroom-lathe.cross-slide-ways.travel :kind freedom :along width
> connect toolroom-lathe.rotary-cross-slide.flush-table :to toolroom-lathe.rotary-cross-slide.slide :as table-bearing :on top :from bottom :at 0 mm 0 mm :freedoms 1
> define toolroom-lathe.table-bearing.turn :kind freedom :about height
166,167c170,175
< connect toolroom-lathe.articulated-holder.single-tilt.output-body :to toolroom-lathe.articulated-holder.base :as tilt-joint :on right :from left :at 0 mm 20 mm
< connect toolroom-lathe.tilt-joint :allows turn :about x :when orienting
---
> connect toolroom-lathe.articulated-holder.single-tilt.output-body :to toolroom-lathe.articulated-holder.base :as tilt-joint :on right :from left :at 0 mm 20 mm :freedoms 1
> define toolroom-lathe.tilt-joint.tilt :kind freedom :about length
> require toolroom-lathe.tilt-joint.tilt :held :when turning
> require toolroom-lathe.tilt-joint.tilt :held :when milling
> require toolroom-lathe.tilt-joint.tilt :held :when large-wheel-grinding
> require toolroom-lathe.tilt-joint.tilt :held :when small-tool-grinding
172,175c180,191
< connect toolroom-lathe.articulated-holder.two-plane.intermediate-body :to toolroom-lathe.articulated-holder.base :as first-swivel :on right :from left :at 0 mm 20 mm
< connect toolroom-lathe.first-swivel :allows turn :about x :when orienting
< connect toolroom-lathe.articulated-holder.two-plane.output-body :to toolroom-lathe.articulated-holder.two-plane.intermediate-body :as second-swivel :on back :from front :at 0 mm 0 mm
< connect toolroom-lathe.second-swivel :allows turn :about y :when orienting
---
> connect toolroom-lathe.articulated-holder.two-plane.intermediate-body :to toolroom-lathe.articulated-holder.base :as first-swivel :on right :from left :at 0 mm 20 mm :freedoms 1
> define toolroom-lathe.first-swivel.tilt :kind freedom :about length
> require toolroom-lathe.first-swivel.tilt :held :when turning
> require toolroom-lathe.first-swivel.tilt :held :when milling
> require toolroom-lathe.first-swivel.tilt :held :when large-wheel-grinding
> require toolroom-lathe.first-swivel.tilt :held :when small-tool-grinding
> connect toolroom-lathe.articulated-holder.two-plane.output-body :to toolroom-lathe.articulated-holder.two-plane.intermediate-body :as second-swivel :on back :from front :at 0 mm 0 mm :freedoms 1
> define toolroom-lathe.second-swivel.tilt :kind freedom :about width
> require toolroom-lathe.second-swivel.tilt :held :when turning
> require toolroom-lathe.second-swivel.tilt :held :when milling
> require toolroom-lathe.second-swivel.tilt :held :when large-wheel-grinding
> require toolroom-lathe.second-swivel.tilt :held :when small-tool-grinding
201c217,218
< connect toolroom-lathe.rear-carriage :to toolroom-lathe.bed :as z2-axis :on top :from bottom :at 475 mm 0 mm :allows slide :about x
---
> connect toolroom-lathe.rear-carriage :to toolroom-lathe.bed :as z2-axis :on top :from bottom :at 475 mm 0 mm :freedoms 1
> define toolroom-lathe.z2-axis.travel :kind freedom :along length
```

**Its report, before against after.** This is a diff of the two whole reports, timing line left out, and every line not shown is the same. The after copy checks with no refusal (exit 0). Only these lines change:
- the eight connections' lines and the sources count;
- the movement sections, which are added;
- one open question goes: "`toolroom-lathe.spindle-bearings`: where it lands is not said yet". As a plain joint it is no longer asked where it lands (cad-core-100's rule for a plain joint), and its movement now reads "nothing joins them: no means said".

Every movement is "not yet testable: no means said", since the lathe states no interface. No box and no verdict changes.

```diff
33c33
<   fixed       toolroom-lathe.spindle-bearings, toolroom-lathe.headstock.main-spindle to toolroom-lathe.headstock: turn about x in every state
---
>   joint       toolroom-lathe.spindle-bearings, toolroom-lathe.headstock.main-spindle to toolroom-lathe.headstock: leaves 1 freedom, turn, about the headstock's length
35,37c35,40
<   fixed       toolroom-lathe.z1-axis, toolroom-lathe.main-saddle to toolroom-lathe.bed: slide about x in every state, on its top from the bottom at 0 mm 0 mm
<   fixed       toolroom-lathe.cross-slide-ways, toolroom-lathe.rotary-cross-slide.slide to toolroom-lathe.main-saddle: slide about y in every state, on its top from the bottom at 0 mm 0 mm
<   considered  toolroom-lathe.table-bearing, toolroom-lathe.rotary-cross-slide.flush-table to toolroom-lathe.rotary-cross-slide.slide: turn about z in every state, on its top from the bottom at 0 mm 0 mm
---
>   joint       toolroom-lathe.z1-axis, toolroom-lathe.main-saddle to toolroom-lathe.bed: leaves 1 freedom, travel, along the bed's length
>               at rest, on its top from the bottom at 0 mm 0 mm
>   joint       toolroom-lathe.cross-slide-ways, toolroom-lathe.rotary-cross-slide.slide to toolroom-lathe.main-saddle: leaves 1 freedom, travel, along the main saddle's width
>               at rest, on its top from the bottom at 0 mm 0 mm
>   considered  toolroom-lathe.table-bearing, toolroom-lathe.rotary-cross-slide.flush-table to toolroom-lathe.rotary-cross-slide.slide: leaves 1 freedom, turn, about the slide's height
>               at rest, on its top from the bottom at 0 mm 0 mm
40,42c43,48
<   private     toolroom-lathe.tilt-joint, toolroom-lathe.articulated-holder.single-tilt.output-body to toolroom-lathe.articulated-holder.base: rigid in every state, on its right from the left at 0 mm 20 mm; turn about x when orienting
<   private     toolroom-lathe.first-swivel, toolroom-lathe.articulated-holder.two-plane.intermediate-body to toolroom-lathe.articulated-holder.base: rigid in every state, on its right from the left at 0 mm 20 mm; turn about x when orienting
<   private     toolroom-lathe.second-swivel, toolroom-lathe.articulated-holder.two-plane.output-body to toolroom-lathe.articulated-holder.two-plane.intermediate-body: rigid in every state, on its back from the front at 0 mm 0 mm; turn about y when orienting
---
>   joint       toolroom-lathe.tilt-joint, toolroom-lathe.articulated-holder.single-tilt.output-body to toolroom-lathe.articulated-holder.base: leaves 1 freedom, tilt, about the base's length
>               at rest, on its right from the left at 0 mm 20 mm
>   joint       toolroom-lathe.first-swivel, toolroom-lathe.articulated-holder.two-plane.intermediate-body to toolroom-lathe.articulated-holder.base: leaves 1 freedom, tilt, about the base's length
>               at rest, on its right from the left at 0 mm 20 mm
>   joint       toolroom-lathe.second-swivel, toolroom-lathe.articulated-holder.two-plane.output-body to toolroom-lathe.articulated-holder.two-plane.intermediate-body: leaves 1 freedom, tilt, about the intermediate body's width
>               at rest, on its back from the front at 0 mm 0 mm
50c56,57
<   fixed       toolroom-lathe.z2-axis, toolroom-lathe.rear-carriage to toolroom-lathe.bed: slide about x in every state, on its top from the bottom at 475 mm 0 mm
---
>   joint       toolroom-lathe.z2-axis, toolroom-lathe.rear-carriage to toolroom-lathe.bed: leaves 1 freedom, travel, along the bed's length
>               at rest, on its top from the bottom at 475 mm 0 mm
53c60
< sources  of 58 statements, 0 rest on the V&S, 0 hold something chosen, 58 say neither
---
> sources  of 75 statements, 0 rest on the V&S, 0 hold something chosen, 75 say neither
88a96,115
> movement, when turning, taking toolroom-lathe.articulated-holder.single-tilt
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when turning: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when turning: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when turning: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
125a153,172
> movement, when turning, taking toolroom-lathe.articulated-holder.two-plane
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when turning: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when turning: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when turning: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
160a208,227
> movement, when milling, taking toolroom-lathe.articulated-holder.single-tilt
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when milling: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when milling: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when milling: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
197a265,284
> movement, when milling, taking toolroom-lathe.articulated-holder.two-plane
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when milling: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when milling: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when milling: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
232a320,339
> movement, when large-wheel-grinding, taking toolroom-lathe.articulated-holder.single-tilt
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when large-wheel-grinding: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when large-wheel-grinding: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when large-wheel-grinding: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
269a377,396
> movement, when large-wheel-grinding, taking toolroom-lathe.articulated-holder.two-plane
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when large-wheel-grinding: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when large-wheel-grinding: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when large-wheel-grinding: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
304a432,451
> movement, when small-tool-grinding, taking toolroom-lathe.articulated-holder.single-tilt
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when small-tool-grinding: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when small-tool-grinding: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when small-tool-grinding: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
341a489,508
> movement, when small-tool-grinding, taking toolroom-lathe.articulated-holder.two-plane
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>     not yet testable  require toolroom-lathe.tilt-joint.tilt :held :when small-tool-grinding: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>     not yet testable  require toolroom-lathe.first-swivel.tilt :held :when small-tool-grinding: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, held here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>     not yet testable  require toolroom-lathe.second-swivel.tilt :held :when small-tool-grinding: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
375a543,559
> movement, when orienting, taking toolroom-lathe.articulated-holder.single-tilt
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, free here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, free here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, free here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
411a596,612
> movement, when orienting, taking toolroom-lathe.articulated-holder.two-plane
>   toolroom-lathe.spindle-bearings, main-spindle to headstock: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the headstock's length; not yet testable: nothing joins them: no means said
>   toolroom-lathe.z1-axis, main-saddle to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z1-axis` places the main saddle and says no interface
>   toolroom-lathe.cross-slide-ways, slide to main-saddle: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the main saddle's width; not yet testable: no means said: `toolroom-lathe.cross-slide-ways` places the slide and says no interface
>   toolroom-lathe.table-bearing, flush-table to slide: leaves 1 freedom, free here: not yet testable
>     turn        a freedom about the slide's height; not yet testable: no means said: `toolroom-lathe.table-bearing` places the flush table and says no interface
>   toolroom-lathe.tilt-joint, output-body to base: leaves 1 freedom, free here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.tilt-joint` places the output body and says no interface
>   toolroom-lathe.first-swivel, intermediate-body to base: leaves 1 freedom, free here: not yet testable
>     tilt        a freedom about the base's length; not yet testable: no means said: `toolroom-lathe.first-swivel` places the intermediate body and says no interface
>   toolroom-lathe.second-swivel, output-body to intermediate-body: leaves 1 freedom, free here: not yet testable
>     tilt        a freedom about the intermediate body's width; not yet testable: no means said: `toolroom-lathe.second-swivel` places the output body and says no interface
>   toolroom-lathe.z2-axis, rear-carriage to bed: leaves 1 freedom, free here: not yet testable
>     travel      a freedom along the bed's length; not yet testable: no means said: `toolroom-lathe.z2-axis` places the rear carriage and says no interface
480d680
<   `toolroom-lathe.spindle-bearings`: where it lands is not said yet (`:on`, `:from`, `:at`)
```

## Files

- `crates/cad-vocab/src/brief.rs`: S5a (`Leg`, the draft's legs, the distance read after a direction, the refusals, `Freedom::said` with which way is positive, `positive`, the joint's `at rest` and `carried by` lines, a `:when` position line on a joint refused, `limit`'s path arms gone), S8 (the stage and the open questions).
- `crates/cad-vocab/src/brief/movement.rs`: S5a (legs), S5b (`Way`'s count and ropes, the rope read in tension, `Against`, the terse cause, `found_by`, `differ`, "released", `stops`, `reach`, the notes), S7 (`locked`, `free_parts`, `ways_between`, the realise unit test), S8 (`uncovered`).
- `crates/cad-vocab/src/brief/boxes.rs`: S5a (`Moved`, `motions`, `turn_about`, `quarter`, `axes_of`, the relation applied to placing and to the closures), S5b (`sites`, `Arrangement::site`), S6 (the reason on closures), S7 (`:locked-to` and "free to move" from the derivation in a brief that states a joint).
- `crates/cad-vocab/src/brief/sides.rs`: S7 (the match line by the table).
- `crates/cad-vocab/src/pack/brief.dsl`: S5a (`define`, `limit`, `require`, `connect`: comments and glosses; `limit` loses `:from`/`:to`).
- `crates/cad-vocab/tests/brief_movement.rs`: each slice's tests.
- `crates/cad-vocab/tests/movement/f1_folding_beam.cad`, `nothing_engaged.cad` (S5a), `f4_halyard.cad` (S5a, S5b).
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendices F and G, regenerated by their scripts in S5a. Nothing else in it was touched.
- `receipts/inbox/cad-core-101.md` (this).

No public surface changed: the ratchet was green at every step, and no budget or baseline was touched.

## Tests

Each slice's tests were written and run red before the code that turns them, except where said here.

| Slice | Red before the code | Tests |
| --- | --- | --- |
| S5a | 9 of 21 (the fixtures rewritten, the new tests) | the legs and rest listed; F4's distance; F1's place from its value; the freedom's legs in the movement; 11 new refusals; the changed refusals |
| S5b | 8 of 9 new, run against S5a's source (stashed) | F4 green (hoisted held, lowered free, the track's ends, the reach, the rope note, the lowered box); a rope too short; a track too short; stops with no cause; held more than once; "released"; a cause names its direction once; a joint's carriers (green: its print came in S5a, deviation 2) |
| S6 | 1 of 3 | F3 compound not placed, with why. Settings in series composed, and a leaning turn placed at 180 and not at 90, were green before S6's code (deviation 2). |
| S7 | 2 of 2 integration tests, against S6's source | `:locked-to` by the derivation; the match line by the table. The realise unit test lives in `movement.rs`, so it went with the stash and was not run red (deviation 7). |
| S8 | 1 of 2 | a freedom no intent covers; a brief with no joint not asked (a guard, green by design) |

`brief_movement.rs` holds 36 tests, all green, none ignored. F4's test is no longer ignored.

- **Step gates:** `scripts/check-step.sh --paths …`, paths given one by one, every commit green.

| Slice | Time | Red runs before the commit, fixed |
| --- | --- | --- |
| S5a | 145 s | clippy `shadow_unrelated` |
| S5b | 148 s | clippy `shadow_unrelated` |
| S6 | 147 s | clippy `collapsible_if` |
| S7 | 147 s | none |
| S8 | 138 s | none |

- **Item gate:** `scripts/check-item.sh`, once, after S8: green, **164 s**. check-all took 118 s. Conformance took 27 s: t6 53 examples, toolroom 49, proa 18, 0 facts differ from 1.1.4. The demos took 3 s, and the appendices are current (lexicon 4 s, coverage 9 s). 1,434 test results passed, 0 failed, 63 ignored (cad-core-100: 1,415 and 64; F4's test is no longer ignored).

## Deviations (with reasons)

1. **F4 rests hoisted, `:along height -5800 mm`; the owner's example says `5800 mm`.**
   - The slideway click places the slider at the middle of the track. That is where the brief draws the sail: hoisted, its luff along the track.
   - With +5800 from lowered, the drawing would put the hoisted sail 5800 mm above the track.
   - So the sail rests where drawn, and lowering is 5800 down, up being positive.
   - Two more corrections to F4 make its means readable:
     - the track's envelope was written `5800 mm 30 mm 20 mm`, which runs it across the mast (x); it is now `20 mm 30 mm 5800 mm`;
     - both slideway sides say `:about height`; with no axis said, a slideway on a face is read square to it.
   - See open question 2.
2. **S5a built more than its own tests.**
   - The relation that applies a joint's value works for turns, composition and the quarter-turn check, and went in with S5a: it is the same code.
   - So two of S6's three tests were green before S6's code. S6 itself added the reason on the closures.
   - The `carried by` print for a joint also went in with S5a, where the print was touched, so its S5b test was green in S5b's red run.
3. **The "Also" items** (released, a tilted face's slides, a terse cause) are built in S5b, the slice that rewrote the cause lines, not in a slice of their own.
4. **A freedom with no value in a state is drawn at rest** (F1 `folding`: the ama beam drawn deployed while the fold is free). 099's S6 proposed "it moves along `<freedom>` here" in place of a landing; the prompt's S6 did not ask for it, and I did not add it.
5. **"Held more than once" counts each means alone**, a connection's copies together, a way in series as one. F1 deployed reads 5 (the sockets take 5, the clamps 6, all take 6), not 098's illustrative 3, which counted the clamps one by one. It is printed wherever it is above nought, so F3 and F6 carry it too.
6. **The rope is read by rank, as a member in tension.**
   - Hoisted, F4's luff is found held because the halyard made fast is read as taking the slide both ways.
   - The line says the rope pulls and does not push, and a note says it holds only while it is in tension.
   - 098's "it cannot rise: the track's upper end" is not derived: the stops line gives the track's ends as the travel, and nothing more.
   - I did not add a second, one-way method.
7. **The realise unit test** (`movement.rs`, `realise_reads_the_derivation`) was not run red: it is in the source the stash took. Its two integration siblings were.
8. **`require … :at` is judged against the freedom's distance** where it has no `limit` (`within its limits`). The distance's two ends are its stops.
9. **In a brief that states a joint, a click's own connection line still reads "rigid in every state".** S7 names `:locked-to`, the match line and realise; that line is the old word's and goes with `:allows`.
10. **A joint's value moves only a connection between the joint's two end parts.** A joint made to an assembly and carried by a part inside it (the proa's sockets) is placed by its carrier lines, and its value does not move the carrier. See open question 1.
11. **The sign of a leaning turn is printed for the extent it leans from** ("anticlockwise seen from above" for F3's `b`, about the body's height tilted 45 deg). Its positive end is that extent's end, leaned.

## Open questions

1. **The proa's `:when folded` lines.** The mechanical rewrite of the eleven lines is refused at three lines: two carrier lines and one position line, all `:when folded`. A full rewrite puts the folded place into the freedom's value. Two questions for the refactor item:
   - Should a carried joint's value move its carrier part, which it does not today (deviation 10)?
   - Is the refusal right for carrier lines, or only for a joint's own position lines?
2. **Where a slide rests on a slideway.** The click puts the slider at the track's middle, so a sail that rests lowered cannot be drawn at the track's foot. Is the rest where the brief draws it (F4 as built, -5800), or is a click's place along a slideway wanted? That would be a slot, and it is not ruled.
3. **A turn leg is about the part's own centre.** A part hinged off its centre (the proa's halves about their sockets) needs slide legs to say where it ends. Is that the rule, or should a turn say its pivot?
4. **Several legs are said in the first leg's unit**, the others in step (`require … :held :at 90 deg`). Is that the reading?
5. **The rope by rank in tension** (deviation 6). Is this the method, or is a one-way reading wanted? That would be a second method, for a ruling.
6. **"Held more than once" everywhere it is above nought** (F3 and F6 carry it on every journal with its shoulders). Should it be printed only where a freedom is held?

## R/T

6 open questions raised · halt no · A.12 bumps 0 · Appendix B checks 0.

## Notes for a later session (AGENTS rule 18)

- **Legs.** `Draft.legs` and `Freedom.legs`, each a `Leg { turn, axis, distance }`. `Freedom::single()` gives the one leg where there is one. `:about`/`:along` may repeat on `define` only; a non-freedom with two of either is refused after the slot loop. `d.about`/`d.along` keep the first leg, for the interface and row readers.
- **Placement from values** is `boxes::motions` → `Moved`, applied by the `relate` closure in `arrangement()`. It runs in the placing loop for plain edges and for clicks, and in both closure checks. `kept` holds why a movement kept an instance from its place; the unplaced and closure lines read it. Turns are about the moving part's own centre.
- **The derivation's seams** in `movement.rs`:
  - `movement` (the report);
  - `locked` (`:locked-to`);
  - `free_parts` (realise);
  - `uncovered` (S8, read by `stage()` and the open questions);
  - all over `found_by` and `ways_between`.
- **`Against` says a span.** The click's axis said on its line becomes "it"; an axis from a face is named once. `named` groups the movements on one direction.
- **The rope.** `!row.counted()` now means read in tension, not unknown. The table in cad-board is unchanged.
- **`:carried` is to become `:driven`** in the next build item (the owner, 21:35, answer 3). The frozen briefs' rewrite is the `:allows` item's part (c) (5236d7b).
- `Arrangement.sites` holds where each interface's first copy stands; `reach` reads it.

## Cleanup

- Removed `/tmp/cc101`: the `git archive` copy, the saved `check_brief` binaries, the reports, the frozen-brief copies and their reports, the gate logs and this receipt's parts. 88 MB.
- `target/` is kept: 427 GB free, over the 200 GB line.
- No database was touched and no worktree was made.
- The untracked `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.
