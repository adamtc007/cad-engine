# Receipt: cad-core-102 — ENTRY, design only: the brief written nested

## ID

cad-core-102, row T9.7 (the dispatch `EOP-DISPATCH-CAD-T9_v0.1.md`, "The owner on nesting" and "The owner on how a movement is said"). Design only: no code in the repository. One file is committed, this receipt, by path. Not pushed (the prompt says so). No gate run (the prompt says so).

**No stop condition is met by the form proposed here.** Each nested statement expands to exactly the flat statement the engine reads today, with the same path. That holds for all six movement fixtures and for the 80 statements of the 39 footer, measured. The case where the owner's reason and the present meaning of a path *would* collide is named under answer 2 ("The case that would halt"). It arises only if the owner rules that a joint's means must sit inside the joint. I do not design round it; it is his to rule.

## Done

- Read the named material: AGENTS.md rules 11, 14, 18 and 20; the two dispatch sections; cad-core-099 answer 1 and its fixtures (answer 4); cad-core-100 "Every new slot"; the reader (`reader.rs`, and in `brief.rs` how a line becomes a `Draft`, its path, its `said` text and its `:rests-on`); and the first 80 statements of `briefs/proa.cad`, from a `git show HEAD:` copy in `/tmp/cc102` (rule 20 (i)). For the extra files I read, see Deviations.
- Measured the proposal with a throwaway prototype in `/tmp/cc102/nest.py`, outside the repository and never run by the engine. For each input it reads the flat statements, prints them nested, reads the nested print back, expands it to flat statements, and compares the two. It reports:
  - whether the statements are the same, as a set and in order;
  - whether the connections keep their written order;
  - whether any reference, or any `:when` state, comes before its maker;
  - whether the indentation agrees with the brackets;
  - lines, tokens and characters for both forms.
  The nested texts below are its output.
- Answered 1 to 7 below.

---

## The form in one page (what answers 1 to 7 rest on)

**Enclosure carries the path, and only the path.** A nested statement names its subject from its encloser:
- by its own name or names, when it makes something under the encloser (`(define sockets :kind interface …)` inside `pod-beam` is `proa.beam.folding.pod-beam.sockets`);
- by nothing, when it is about the encloser itself (`(require :held :when deployed)` inside the freedom `fold` is `require proa.beam-fold.fold :held :when deployed`).

Everything else a statement names is a **reference**, written in full as today: a connection's two ends, `:to`, `:carried-by`, a requirement's conditions, a measure's sides. `:as` names a connection under the product, as it does today. So a connection sits at the product's level wherever it is written, and its own lines sit inside it. The rule is a pure function of the flat statements, so the engine can print either form from the other.

**The two levels.**
1. *A value is an expression.* A named value and the companions that belong to it are bracketed, the head's colon dropped:
   - `(about height :tilted 45 deg :toward length :all-round)`
   - `(on top :from bottom :at 0 mm 355 mm)`
   - `(turned 270 deg :about x)`
   - `(off 2 :spaced 3500 mm :along length)`
   - `(held :at 30 deg)`
   - `(from deployed :to folded)`
   - in cad-core-101's form, the owner's `(about length 90 deg)` and `(along height 5800 mm)`.

   Expansion puts the colon back and drops the brackets, so the flat run is token for token the same. Which slot heads a group, and which companions it takes, is part of the verb's signature (rule 11: the contract is the signature), and the reader refuses a group the signature does not have. A single value stays plain (`:about length`, `:envelope 2400 mm 300 mm 250 mm`).
2. *A statement sits inside the statement it belongs to.* A part sits in its module, assembly or alternative; an interface in its part; a state in the product or its alternative; a freedom in its joint; what limits or requires a thing sits in that thing; a connection's own lines sit in the connection.

**Lexical rules.**
- `(` opens an expression only when it hugs its head (`(define`, `(about`). `(` followed by a blank stays the Forth stack comment `( a -- b )` the reader has today.
- `)` closes, and may trail a word, a figure's unit (`deg)`) or a quoted text (`"…")`).
- The product's line stays flat and first (`define proa :kind product …`). The file is the product. Every other top-level statement is bracketed, its subject named from the product.
- A statement begins on its own line. Its indent is two spaces for each bracket it sits inside, and the reader refuses one that disagrees (answer 4: this is the identity guard).

---

## Answer 1 — The nested form, both levels: the six fixtures and the 39 footer's page

The flat texts are the fixtures as committed at `37d270c` (`crates/cad-vocab/tests/movement/f1…f6`, cad-core-100's build). For why these and not cad-core-099's text, see Deviations. The nested texts are the prototype's print of them, comments carried. A terminal cannot set 150-column lines beside one another, so "side by side" is flat, then nested, for each.

**What is counted.**
- *Lines:* statement lines only; comment lines are not counted in either form.
- *Tokens:* each word, key, number, unit and quoted text, and each bracket.
- *Characters:* the characters of those tokens, without spaces or comments.
- *Out of written order:* the fewest statements that must move for the nested expansion to match the flat order. What moves, and why it costs no verdict, is in answer 3.

| | statements | lines flat / nested | tokens flat | tokens nested | nested, values unbracketed | characters flat | characters nested | out of written order | deepest bracket |
|---|---|---|---|---|---|---|---|---|---|
| F1 folding beam | 28 | 28 / 28 | 190 | 241 (+27%) | 233 | 1,688 | 1,333 (−21%) | 5 | 4 |
| F2 azimuth | 5 | 5 / 5 | 47 | 59 (+26%) | 55 | 359 | 343 (−4%) | 0 | 2 |
| F3 Huron head | 44 | 44 / 44 | 350 | 452 (+29%) | 428 | 2,626 | 2,302 (−12%) | 16 | 3 |
| F4 halyard | 25 | 25 / 25 | 188 | 237 (+26%) | 231 | 1,191 | 1,058 (−11%) | 8 | 3 |
| F5 cardan | 22 | 22 / 22 | 175 | 216 (+23%) | 216 | 1,265 | 1,105 (−13%) | 8 | 3 |
| F6 dog clutch | 45 | 45 / 45 | 319 | 401 (+26%) | 395 | 2,411 | 2,031 (−16%) | 16 | 3 |
| 39 footer, 80 statements | 80 | 80 / 80 | 973 | 1,182 (+21%) | 1,112 | 12,270 | 11,339 (−8%) | 15 | 4 |

What the counts say:
- Lines are the same: one statement to a line in both forms.
- Tokens rise by about a quarter. Every statement gains two brackets, and each value group two more. A path is one token however long, so shortening a subject saves no token.
- Characters fall by 4 to 21%, because subjects lose their prefixes. The references keep theirs, and they are most of what is left.
- The 39 footer saves least (8%). Its length is the `:chosen` and `:rests-on` prose, which nesting does not touch.

### F1, the folding beam

Flat:
```
\ F1, the proa's folding beam (cad-core-099, answer 4; build cad-core-100)
define proa :kind product
define proa.beam :kind module :provides "holds the ama to the hull"
define proa.beam.folding :kind alternative
define proa.beam.folding.pod-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.ama-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.deployed :kind state
define proa.beam.folding.folding :kind state
define proa.beam.folding.folded :kind state

\ intent
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1
connect proa.beam-fold :on right :from left :when deployed
connect proa.beam-fold :on top :from bottom :turned 90 deg :about x :when folded
define proa.beam-fold.fold :kind freedom :along path
limit proa.beam-fold.fold :from deployed :to folded
require proa.beam-fold.fold :held :when deployed
require proa.beam-fold.fold :held :when folded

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
Nested:
```
\ F1, the proa's folding beam (cad-core-099, answer 4; build cad-core-100)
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
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1
  (connect (on right :from left) :when deployed)
  (connect (on top :from bottom) (turned 90 deg :about x) :when folded)
  (define fold :kind freedom :along path
    (limit (from deployed :to folded))
    (require :held :when deployed)
    (require :held :when folded)))
\ means
(connect proa.beam.folding.ama-beam.spigots :to proa.beam.folding.pod-beam.sockets :as fold-sockets
  (connect :released :when folding)
  (connect :released :when folded))
(connect proa.beam.folding.ama-beam.clamps :to proa.beam.folding.pod-beam.clamps :as fold-clamps
  (connect :released :when folding)
  (connect :released :when folded))
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold-linkage
  (connect :considered "a linkage whose path turns the ama on its side as it swings over the pod")
  (connect :released :when deployed))
```
Read aloud:
1. `(connect (on top :from bottom) (turned 90 deg :about x) :when folded)`, inside `beam-fold`: "The beam fold, when folded: on top, from the bottom, turned ninety degrees about x."
2. `(define fold :kind freedom :along path (limit (from deployed :to folded)) …)`, inside `beam-fold`: "Define fold, a freedom of the beam fold, along a path; limit it from deployed to folded."
3. `(require :held :when deployed)`, inside `fold`: "Require it held when deployed." "It" is the fold: the line above says so, and its indent does.

Two things the nested form shows:
- The alternative `folding` and the state `folding` under it (`proa.beam.folding.folding`) are two lines one inside the other: `(define folding :kind alternative … (define folding :kind state))`. Both forms say the same thing; the nested form makes the clash in names plain.
- The `\ means` comment stays above the means. The printer attaches a comment to the next statement that keeps its place, so it does not move with the interfaces into the pod beam.

### F2, the azimuth drive

Flat:
```
\ F2, an azimuth drive: intent with no means (cad-core-099, answer 4; build cad-core-100)
define drive :kind product
define drive.pod :kind part :envelope 600 mm 600 mm 900 mm
define drive.duct :kind part :envelope 1200 mm 1200 mm 700 mm
connect drive.duct :to drive.pod :as azimuth :freedoms 1 :on bottom :from top :chosen "360 rotation of the ducted prop around the drive shaft; the interface not specified (owner, 2026-12-16)"
define drive.azimuth.steer :kind freedom :about height :all-round
```
Nested:
```
\ F2, an azimuth drive: intent with no means (cad-core-099, answer 4; build cad-core-100)
define drive :kind product
(define pod :kind part :envelope 600 mm 600 mm 900 mm)
(define duct :kind part :envelope 1200 mm 1200 mm 700 mm)
(connect drive.duct :to drive.pod :as azimuth :freedoms 1 (on bottom :from top) :chosen "360 rotation of the ducted prop around the drive shaft; the interface not specified (owner, 2026-12-16)"
  (define steer :kind freedom (about height :all-round)))
```
Read aloud:
1. `(connect drive.duct :to drive.pod :as azimuth :freedoms 1 (on bottom :from top) :chosen "…")`: "Connect the duct to the pod as the azimuth, leaving one freedom, on the bottom from the top; chosen: …"
2. `(define steer :kind freedom (about height :all-round))`, inside `azimuth`: "Define steer, a freedom of the azimuth, about the pod's height, all round."
3. `(define duct :kind part :envelope 1200 mm 1200 mm 700 mm)`: "Define the duct, a part of the drive, twelve hundred by twelve hundred by seven hundred."

### F3, the Huron head

Flat:
```
\ F3, a Huron milling head: two rotary joints in series, one inclined (cad-core-099, answer 4; build cad-core-100)
define head :kind product
define head.ram :kind part :envelope 400 mm 400 mm 800 mm
define head.body :kind part :envelope 350 mm 350 mm 300 mm
define head.spindle-carrier :kind part :envelope 300 mm 300 mm 350 mm
define head.orienting :kind state
define head.vertical :kind state
define head.horizontal :kind state
define head.compound :kind state

\ intent
connect head.body :to head.ram :as first-swivel :freedoms 1
define head.first-swivel.a :kind freedom :about height :all-round
require head.first-swivel.a :held :at 0 deg :when vertical
require head.first-swivel.a :held :at 0 deg :when horizontal
require head.first-swivel.a :held :at 30 deg :when compound

connect head.spindle-carrier :to head.body :as second-swivel :freedoms 1
define head.second-swivel.b :kind freedom :about height :tilted 45 deg :toward length :all-round
require head.second-swivel.b :held :at 0 deg :when vertical
require head.second-swivel.b :held :at 180 deg :when horizontal
require head.second-swivel.b :held :at 90 deg :when compound

\ means, first swivel
define head.ram.seat :kind interface :offers bore :on bottom :about height
define head.body.spigot :kind interface :offers journal :on top :about height
connect head.body.spigot :to head.ram.seat :as first-ring
define head.ram.seat-face :kind interface :offers face :on bottom
define head.body.shoulder :kind interface :offers shoulder :on top
connect head.body.shoulder :to head.ram.seat-face :as first-seat
define head.ram.retainer :kind interface :offers face :on bottom
define head.body.retainer :kind interface :offers shoulder :on top
connect head.body.retainer :to head.ram.retainer :as first-retainer
define head.ram.clamp :kind interface :offers clamp :on bottom :about height
define head.body.clamp :kind interface :offers clamp :on top :about height
connect head.body.clamp :to head.ram.clamp :as first-clamp
connect head.first-clamp :released :when orienting

\ means, second swivel, on the body's inclined face, which no :on can name
define head.body.seat :kind interface :offers bore :about height :tilted 45 deg :toward length
define head.spindle-carrier.spigot :kind interface :offers journal :about height
connect head.spindle-carrier.spigot :to head.body.seat :as second-ring
define head.body.seat-face :kind interface :offers face :about height :tilted 45 deg :toward length
define head.spindle-carrier.shoulder :kind interface :offers shoulder :about height
connect head.spindle-carrier.shoulder :to head.body.seat-face :as second-seat
define head.body.retainer-face :kind interface :offers face :about height :tilted 45 deg :toward length
define head.spindle-carrier.retainer :kind interface :offers shoulder :about height
connect head.spindle-carrier.retainer :to head.body.retainer-face :as second-retainer
define head.body.second-clamp :kind interface :offers clamp :about height :tilted 45 deg :toward length
define head.spindle-carrier.clamp :kind interface :offers clamp :about height
connect head.spindle-carrier.clamp :to head.body.second-clamp :as second-clamp
connect head.second-clamp :released :when orienting
```
Nested:
```
\ F3, a Huron milling head: two rotary joints in series, one inclined (cad-core-099, answer 4; build cad-core-100)
define head :kind product
(define ram :kind part :envelope 400 mm 400 mm 800 mm
  (define seat :kind interface :offers bore :on bottom :about height)
  (define seat-face :kind interface :offers face :on bottom)
  (define retainer :kind interface :offers face :on bottom)
  (define clamp :kind interface :offers clamp :on bottom :about height))
(define body :kind part :envelope 350 mm 350 mm 300 mm
  (define spigot :kind interface :offers journal :on top :about height)
  (define shoulder :kind interface :offers shoulder :on top)
  (define retainer :kind interface :offers shoulder :on top)
  (define clamp :kind interface :offers clamp :on top :about height)
  (define seat :kind interface :offers bore (about height :tilted 45 deg :toward length))
  (define seat-face :kind interface :offers face (about height :tilted 45 deg :toward length))
  (define retainer-face :kind interface :offers face (about height :tilted 45 deg :toward length))
  (define second-clamp :kind interface :offers clamp (about height :tilted 45 deg :toward length)))
(define spindle-carrier :kind part :envelope 300 mm 300 mm 350 mm
  (define spigot :kind interface :offers journal :about height)
  (define shoulder :kind interface :offers shoulder :about height)
  (define retainer :kind interface :offers shoulder :about height)
  (define clamp :kind interface :offers clamp :about height))
(define orienting :kind state)
(define vertical :kind state)
(define horizontal :kind state)
(define compound :kind state)
\ intent
(connect head.body :to head.ram :as first-swivel :freedoms 1
  (define a :kind freedom (about height :all-round)
    (require (held :at 0 deg) :when vertical)
    (require (held :at 0 deg) :when horizontal)
    (require (held :at 30 deg) :when compound)))
(connect head.spindle-carrier :to head.body :as second-swivel :freedoms 1
  (define b :kind freedom (about height :tilted 45 deg :toward length :all-round)
    (require (held :at 0 deg) :when vertical)
    (require (held :at 180 deg) :when horizontal)
    (require (held :at 90 deg) :when compound)))
\ means, first swivel
(connect head.body.spigot :to head.ram.seat :as first-ring)
(connect head.body.shoulder :to head.ram.seat-face :as first-seat)
(connect head.body.retainer :to head.ram.retainer :as first-retainer)
(connect head.body.clamp :to head.ram.clamp :as first-clamp
  (connect :released :when orienting))
\ means, second swivel, on the body's inclined face, which no :on can name
(connect head.spindle-carrier.spigot :to head.body.seat :as second-ring)
(connect head.spindle-carrier.shoulder :to head.body.seat-face :as second-seat)
(connect head.spindle-carrier.retainer :to head.body.retainer-face :as second-retainer)
(connect head.spindle-carrier.clamp :to head.body.second-clamp :as second-clamp
  (connect :released :when orienting))
```
Read aloud:
1. `(define b :kind freedom (about height :tilted 45 deg :toward length :all-round) …)`, inside `second-swivel`: "Define b, a freedom of the second swivel, about the body's height tilted forty-five degrees toward its length, all round."
2. `(require (held :at 180 deg) :when horizontal)`, inside `b`: "Require it held at one hundred and eighty degrees when horizontal."
3. `(define seat :kind interface :offers bore (about height :tilted 45 deg :toward length))`, inside `body`: "Define the body's seat, an interface offering a bore, about its height tilted forty-five degrees toward its length."

### F4, the halyard

Flat:
```
\ F4, the proa's mast halyard, the owner's test (cad-core-099, answer 4; build cad-core-100, its rope readings cad-core-101's S5)
define rig :kind product
define rig.mast :kind part :envelope 150 mm 150 mm 7000 mm
define rig.sail :kind part :envelope 2500 mm 10 mm 5800 mm
define rig.halyard :kind part :envelope 14000 mm 8 mm 8 mm
define rig.hoisted :kind state
define rig.lowered :kind state

\ intent
connect rig.sail :to rig.mast :as hoist :freedoms 1
define rig.hoist.luff :kind freedom :along height
limit rig.hoist.luff :at-least 0 mm
limit rig.hoist.luff :at-most 5800 mm
require rig.hoist.luff :held :at 5800 mm :when hoisted
require rig.hoist.luff :at 0 mm :when lowered

\ means
define rig.mast.track :kind interface :offers slideway :on back :at 0 mm -100 mm :envelope 5800 mm 30 mm 20 mm
define rig.sail.luff :kind interface :offers slideway :on front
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
Nested:
```
\ F4, the proa's mast halyard, the owner's test (cad-core-099, answer 4; build cad-core-100, its rope readings cad-core-101's S5)
define rig :kind product
(define mast :kind part :envelope 150 mm 150 mm 7000 mm
  (define track :kind interface :offers slideway (on back :at 0 mm -100 mm) :envelope 5800 mm 30 mm 20 mm)
  (define sheave :kind interface :offers sheave :on top)
  (define cleat :kind interface :offers cleat (on front :at 0 mm -2500 mm)))
(define sail :kind part :envelope 2500 mm 10 mm 5800 mm
  (define luff :kind interface :offers slideway :on front)
  (define head :kind interface :offers eye :on top))
(define halyard :kind part :envelope 14000 mm 8 mm 8 mm
  (define head-end :kind interface :offers rope-end)
  (define run :kind interface :offers rope)
  (define tail :kind interface :offers rope))
(define hoisted :kind state)
(define lowered :kind state)
\ intent
(connect rig.sail :to rig.mast :as hoist :freedoms 1
  (define luff :kind freedom :along height
    (limit :at-least 0 mm)
    (limit :at-most 5800 mm)
    (require (held :at 5800 mm) :when hoisted)
    (require :at 0 mm :when lowered)))
\ means
(connect rig.sail.luff :to rig.mast.track :as luff-track)
(connect rig.halyard.head-end :to rig.sail.head :as halyard-shackle)
(connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave)
(connect rig.halyard.tail :to rig.mast.cleat :as halyard-cleat
  (connect :released :when lowered))
```
Read aloud:
1. `(define track :kind interface :offers slideway (on back :at 0 mm -100 mm) :envelope 5800 mm 30 mm 20 mm)`, inside `mast`: "Define the mast's track, an interface offering a slideway, on its back at nought and minus a hundred, fifty-eight hundred by thirty by twenty."
2. `(require (held :at 5800 mm) :when hoisted)`, inside `luff`: "Require it held at fifty-eight hundred millimetres when hoisted."
3. `(connect :released :when lowered)`, inside `halyard-cleat`: "The halyard cleat: released when lowered."

In cad-core-101's form, the dispatch's own example, the luff's two limits become one leg, a direction and a distance as one thing: `(define luff :kind freedom (along height 5800 mm) …)`, "along the mast's height, fifty-eight hundred millimetres". This is illustrative: 101 builds it, not this item.

### F5, the cardan

Flat:
```
\ F5, a universal joint between two shafts (cad-core-099, answer 4; build cad-core-100)
define shafts :kind product
define shafts.input :kind part :envelope 600 mm 40 mm 40 mm
define shafts.cross :kind part :envelope 60 mm 60 mm 20 mm
define shafts.output :kind part :envelope 600 mm 40 mm 40 mm

\ intent
connect shafts.output :to shafts.input :as cardan :freedoms 2
define shafts.cardan.first-arm :kind freedom :about width
define shafts.cardan.second-arm :kind freedom :about height
define shafts.cardan.drive :kind freedom :about length
require shafts.cardan.drive :carried
limit shafts.cardan.angle :at-most 30 deg

\ means
define shafts.input.yoke :kind interface :offers bore :off 2 :about width
define shafts.cross.first-arm :kind interface :offers journal :off 2 :about width
connect shafts.cross.first-arm :to shafts.input.yoke :as input-trunnions
define shafts.input.cups :kind interface :offers face :off 2 :about width
define shafts.cross.first-ends :kind interface :offers face :off 2 :about width
connect shafts.cross.first-ends :to shafts.input.cups :as input-cups
define shafts.output.yoke :kind interface :offers bore :off 2 :about height
define shafts.cross.second-arm :kind interface :offers journal :off 2 :about height
connect shafts.cross.second-arm :to shafts.output.yoke :as output-trunnions
define shafts.output.cups :kind interface :offers face :off 2 :about height
define shafts.cross.second-ends :kind interface :offers face :off 2 :about height
connect shafts.cross.second-ends :to shafts.output.cups :as output-cups
```
Nested:
```
\ F5, a universal joint between two shafts (cad-core-099, answer 4; build cad-core-100)
define shafts :kind product
(define input :kind part :envelope 600 mm 40 mm 40 mm
  (define yoke :kind interface :offers bore :off 2 :about width)
  (define cups :kind interface :offers face :off 2 :about width))
(define cross :kind part :envelope 60 mm 60 mm 20 mm
  (define first-arm :kind interface :offers journal :off 2 :about width)
  (define first-ends :kind interface :offers face :off 2 :about width)
  (define second-arm :kind interface :offers journal :off 2 :about height)
  (define second-ends :kind interface :offers face :off 2 :about height))
(define output :kind part :envelope 600 mm 40 mm 40 mm
  (define yoke :kind interface :offers bore :off 2 :about height)
  (define cups :kind interface :offers face :off 2 :about height))
\ intent
(connect shafts.output :to shafts.input :as cardan :freedoms 2
  (define first-arm :kind freedom :about width)
  (define second-arm :kind freedom :about height)
  (define drive :kind freedom :about length
    (require :carried))
  (limit angle :at-most 30 deg))
\ means
(connect shafts.cross.first-arm :to shafts.input.yoke :as input-trunnions)
(connect shafts.cross.first-ends :to shafts.input.cups :as input-cups)
(connect shafts.cross.second-arm :to shafts.output.yoke :as output-trunnions)
(connect shafts.cross.second-ends :to shafts.output.cups :as output-cups)
```
Read aloud:
1. `(limit angle :at-most 30 deg)`, inside `cardan`: "Limit the cardan's angle at most thirty degrees." The subject `angle` is the joint's own measure, `shafts.cardan.angle`.
2. `(define drive :kind freedom :about length (require :carried))`, inside `cardan`: "Define drive, a freedom of the cardan about the input's length; require it carried."
3. `(define first-arm :kind interface :offers journal :off 2 :about width)`, inside `cross`: "Define the cross's first arm, an interface offering a journal, two off, about its width."

### F6, the dog clutch

Flat:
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
Nested:
```
\ F6, a dog clutch sliding on a gear shaft between two gears (cad-core-099, answer 4; build cad-core-100)
define box :kind product
(define shaft :kind part :envelope 300 mm 40 mm 40 mm
  (define splines :kind interface :offers spline :about length)
  (define first-seat :kind interface :offers journal :about length)
  (define second-seat :kind interface :offers journal :about length)
  (define first-shoulders :kind interface :offers shoulder :off 2 :about length)
  (define second-shoulders :kind interface :offers shoulder :off 2 :about length))
(define first-gear :kind part :envelope 20 mm 120 mm 120 mm
  (define bore :kind interface :offers bore :about length)
  (define faces :kind interface :offers face :off 2 :about length)
  (define dogs :kind interface :offers dog :on right))
(define clutch :kind part :envelope 40 mm 70 mm 70 mm
  (define splines :kind interface :offers spline :about length)
  (define first-dogs :kind interface :offers dog :on left)
  (define second-dogs :kind interface :offers dog :on right))
(define second-gear :kind part :envelope 20 mm 100 mm 100 mm
  (define bore :kind interface :offers bore :about length)
  (define faces :kind interface :offers face :off 2 :about length)
  (define dogs :kind interface :offers dog :on left))
(define first :kind state)
(define neutral :kind state)
(define second :kind state)
\ intent; the joints are clicks, so each is also one of its own means
(connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1
  (define travel :kind freedom (along length :in-steps)
    (limit :at-least -8 mm)
    (limit :at-most 8 mm)
    (require :at -8 mm :when first)
    (require :at 0 mm :when neutral)
    (require :at 8 mm :when second))
  (define drive :kind freedom :about length
    (require :carried)))
(connect box.first-gear.bore :to box.shaft.first-seat :as first-on-shaft :freedoms 1
  (define turn :kind freedom (about length :all-round)
    (require :held :when first)))
(connect box.second-gear.bore :to box.shaft.second-seat :as second-on-shaft :freedoms 1
  (define turn :kind freedom (about length :all-round)
    (require :held :when second)))
\ the rest of the means
(connect box.first-gear.faces :to box.shaft.first-shoulders :as first-shoulders)
(connect box.clutch.first-dogs :to box.first-gear.dogs :as first-dogs
  (connect :released :when neutral)
  (connect :released :when second))
(connect box.second-gear.faces :to box.shaft.second-shoulders :as second-shoulders)
(connect box.clutch.second-dogs :to box.second-gear.dogs :as second-dogs
  (connect :released :when first)
  (connect :released :when neutral))
```
Read aloud:
1. `(define travel :kind freedom (along length :in-steps) …)`, inside `select`: "Define travel, a freedom of the select, along the shaft's length, in steps."
2. `(require :at -8 mm :when first)`, inside `travel`: "Require it at minus eight millimetres when in first."
3. `(connect :released :when neutral)`, inside `first-dogs`: "The first dogs: released when in neutral."

### The 39 footer, the first 80 statements (`briefs/proa.cad` lines 14 to 231 at `37d270c`)

These are statements only, in both forms. The 150-odd comment lines are carried by the printer the same way as the fixtures' comments, and are left out here for length.

Flat, as written (two spaces after `define` in places, as the file has them):
```
define  proa :kind product :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.34.md" :domain "../domains/proa_v2.cad" :rests-on "27, 28"
define  proa.sailing :kind state :rests-on "22"
define  proa.folding :kind state :rests-on "27.8"
define  proa.aground :kind state :rests-on "27.6"
define  proa.raft    :kind state :rests-on "22, 23.7"
define  proa.main-hull  :kind module :provides "carries the rig, the crew and the helm; double-ended, either end the bow in turn; its skeleton carries every load to the spine, and its interfaces set the layout" :rests-on "20, 23.1, 27.2"
define  proa.main-hull.main-hull :kind assembly :rests-on "23.1, 25.1, 27.2" :chosen "an assembly, as the domain has it (v2): the main hull is a generic proa domain assembly (owner, 2026-12-16 13:59Z); its skin and its spine are inside it"
define  proa.main-hull.main-hull.skin :kind part :envelope 11900 mm 2440 mm 1890 mm :rests-on "25.1, 28.2, 28.3" :chosen "the hull skin, the box the main hull was as a part; first, so the ground"
define  proa.main-hull.main-hull.spine :kind part :envelope 11500 mm 300 mm 1080 mm :rests-on "27.2, 28.3"
define  proa.main-hull.ring-frame :kind part :envelope ? ? ? :off ? :spaced 914 mm :along length :rests-on "27.2" :chosen "about 3 ft (914) apart, for now (owner, 2026-12-16 13:03Z)."
define  proa.main-hull.lifting-foil-frame :kind part :envelope ? ? ? :rests-on "27.2, 27.10" :chosen "the ring frame at the lifting foil's station, amidships (owner, 2026-12-16 13:03Z: the sockets on the skeleton and its ring frames)."
define  proa.main-hull.end-foil-frame :kind part :envelope ? ? ? :off 2 :spaced 5800 mm :along length :rests-on "27.2, 27.10, 28.3" :chosen "the ring frames at the fore and aft foils' stations, x = ±2900 (owner, 2026-12-16 13:03Z)."
define  proa.main-hull.sleeping-pod :kind part :envelope 2000 mm 800 mm 550 mm :off 2 :spaced 7370 mm :along length :rests-on "27.2, 28.5" :chosen "2 m long as ruled; 800 wide at the head and 550 floor to deck, the spine study's; centred at x = ±3685, the middle of the study's end bays, 2600 to 4770."
define  proa.main-hull.stowage-tube :kind part :envelope 1800 mm 680 mm 490 mm :off 2 :spaced 7000 mm :along length :rests-on "27.2, 28.5" :chosen "x = 2600 to 4400 as the study's, so centred at ±3500; 680 wide at its top, 490 from the keel to the pod's floor; one box an end for the study's pair either side of the low web."
define  proa.leeward-buoyancy :kind module :provides "carries buoyancy high and to leeward, so that the boat is not capsized when pressed" :rests-on "23.6, 27.4"
define  proa.leeward-buoyancy.lee-collar :kind part :envelope 2500 mm 300 mm 300 mm :off 2 :spaced 3500 mm :along length :rests-on "27.4, 28.3"
define  proa.ama :kind module :provides "holds the ama at sailing width and folds it in, afloat" :rests-on "23.3, 27.8"
define  proa.ama.ama :kind part :envelope 8100 mm 750 mm 750 mm :rests-on "25.2, 28.2, 28.3"
define  proa.beam :kind module :provides "joins the ama to the main hull" :rests-on "23.3, 27.8"
define  proa.beam.folding :kind alternative :rests-on "23.3, 27.8" :chosen "the domain's folding beam (domain v2; owner, 2026-12-16 14:52Z: one beam, either fixed or folding)"
define  proa.beam.folding.deployed :kind state :rests-on "23.3, 27.8" :chosen "the folding beam's positions, deployed and folded (owner, 2026-12-16 14:54Z); the transit, folding, stays this design's own state"
define  proa.beam.folding.folded   :kind state :rests-on "27.8"
choose  proa.beam.folding :because "it folds afloat to motor into and out of a marina berth (owner, 2026-12-10 21:00Z; V&S 27.8)" :rests-on "27.8"
define  proa.beam.folding.pod-beam :kind part :envelope 2440 mm 1520 mm 500 mm :rests-on "27.8, 28.3" :chosen "its box is the overhang beyond the hull's flare; its root runs on across the hull to the spine, inside the hull's box. 2440 fore and aft as at the cabin; it tapers to 1830 at its end."
define  proa.beam.folding.ama-beam :kind part :envelope 2540 mm 2300 mm 810 mm :rests-on "27.8, 28.3" :chosen "its box is the reach beyond the pod beam's end; the tines' lap of 1220 lies in the pod beam's edge channels, inside the pod beam's box. 2540 across the tines' tails (2290 apart, each 250 wide). 810 deep: its top level with the pod beam's, its outer end curved down to the ama's top with its connector blades; a tine itself is 350 deep."
define  proa.main-hull.main-hull.collar-bolt-ropes :kind interface :offers face :on front :at 0 mm -15 mm :off 2 :spaced 3500 mm :along length :crosses load :rests-on "27.4"
define  proa.leeward-buoyancy.lee-collar.collar-bolt-ropes :kind interface :offers face :on back :crosses load :rests-on "27.4"
connect proa.leeward-buoyancy.lee-collar.collar-bolt-ropes :to proa.main-hull.main-hull.collar-bolt-ropes :as collar-bolt-ropes :rests-on "27.4" :chosen "its top level with the deck, z 1080."
connect proa.collar-bolt-ropes :carried-by proa.main-hull.main-hull.skin :on front :at 0 mm -15 mm :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above"
connect proa.collar-bolt-ropes :released :when folded :rests-on "27.4, 28.2"
define  proa.main-hull.main-hull.beam-root :kind interface :offers face :on back :at 0 mm 645 mm :crosses load :rests-on "20, 23.3, 27.2, 27.8" :chosen "carried by the spine: the pod beam's root runs on across the hull to it (owner, 2026-12-16 12:59Z and 13:03Z: the beam's interface is the skeleton's; 13:59Z: the skeleton is the main hull's). On the hull's back at z 1590, the middle of the pod beam's depth, 1340 to 1840: above the spine's top at 1080, so how the root reaches the spine is not said."
define  proa.beam.beam-root :kind interface :offers face :on front :crosses load :rests-on "27.8"
connect proa.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root :rests-on "27.8"
connect proa.beam-root :carried-by proa.beam.folding.pod-beam :on front :rests-on "27.8"
connect proa.beam-root :carried-by proa.main-hull.main-hull.spine :on back :at ? ? :rests-on "27.2, 27.8" :chosen "the spine carries the hull's end of the beam's root (owner, 2026-12-16 16:27Z; 12:59Z and 13:03Z: the beam's interface is the skeleton's); where on the spine is not said"
define  proa.beam.folding.pod-beam.beam-sockets :kind interface :offers face :on back :at 0 mm -155 mm :off 2 :spaced 1840 mm :along length :crosses load :rests-on "27.8, 28.3"
define  proa.beam.folding.ama-beam.beam-sockets :kind interface :offers face :on front :off 2 :spaced 1840 mm :along length :crosses load :rests-on "27.8, 28.3"
connect proa.beam.folding.ama-beam.beam-sockets :to proa.beam.folding.pod-beam.beam-sockets :as beam-sockets :rests-on "27.8, 28.3" :chosen "four sockets, faceplates 300 across, at the pod beam's end and at the tines' tails, in the edge channels; drawn here as the fork meeting the pod beam's end face."
connect proa.beam-sockets :released :when folding :rests-on "27.8"
connect proa.beam-sockets :released :when folded :rests-on "27.8"
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold :allows turn :about x :when folding :rests-on "27.8" :chosen "one turn about an axis along the hull stands for the linkage's path, which is open (Q60)."
connect proa.fold :turned 270 deg :about x :on top :from bottom :at 0 mm 355 mm :when folded :rests-on "27.8" :chosen "upright on the pod beam's end, its outer face level with the end; a first picture, the arms in truth standing either side of the pod beam and lower."
connect proa.ama.ama :to proa.beam.folding.pod-beam :as ama-stow :turned 270 deg :about x :on bottom :from top :at 0 mm 385 mm :envelope 2440 mm 310 mm 750 mm :when folded :rests-on "27.8" :chosen "its outer side level with the pod beam's end, 3960 from the hull's lee side; 310 of air between its top and the pod beam's underside, the ama afloat at its own depth."
define  proa.beam.ama-root :kind interface :offers face :on bottom :at 0 mm 1150 mm :crosses load :rests-on "27.8"
define  proa.ama.ama.ama-root :kind interface :offers face :on top :crosses load :rests-on "27.8"
connect proa.ama.ama.ama-root :to proa.beam.ama-root :as ama-root :rests-on "27.8" :chosen "the ama's centre under the fork's outer end."
connect proa.ama-root :carried-by proa.beam.folding.ama-beam :on bottom :at 0 mm 1150 mm :rests-on "27.8"
define  proa.rig    :kind module :provides "drives the hull by wind" :rests-on "23.4"
define  proa.rig.mast :kind part :envelope 300 mm 150 mm 12000 mm :rests-on "25.3, 27.7, 28.3" :chosen "the section, 300 by 150, a guess for a moderate wing mast."
define  proa.beam.folding.pod-beam.mast-step :kind interface :offers face :on top :at ? mm ? mm :allows turn :about z :crosses load :rests-on "24, 28.3" :chosen "on the pod beam's root, as the 20 footer's, for now (owner, 2026-12-16 13:22Z); 1970 from the hull's lee side (V&S 28.3), where the root runs inside the hull, outside the pod beam's box: so where on it is not said."
define  proa.rig.mast.mast-step :kind interface :offers face :on bottom :allows turn :about z :crosses load :rests-on "24, 28.3"
connect proa.rig.mast.mast-step :to proa.beam.folding.pod-beam.mast-step :as mast-step :allows turn :about z :rests-on "24, 28.3" :chosen "1970 from the hull's lee side, amidships (V&S 28.3, the working assumption)."
connect proa.rig.mast :to proa.beam :as ama-side-shrouds :rests-on "23.4, 28.3" :chosen "two, to the pod beam's end, 3960 from the hull's lee side, 900 either side of amidships."
connect proa.ama-side-shrouds :carried-by proa.beam.folding.pod-beam :rests-on "23.4, 27.8"
connect proa.rig.mast :to proa.main-hull.main-hull :as hull-end-shrouds :rests-on "23.4, 24, 27.2, 28.3" :chosen "two, to the lee deck edge, 4500 either side of amidships, carried through to the skeleton's stay points (owner, 2026-12-16 12:59Z: the skeleton has the mast stay interfaces)."
connect proa.hull-end-shrouds :carried-by proa.main-hull.main-hull.skin :rests-on "23.4, 24"
define  proa.lateral-plane :kind module :provides "steers and resists leeway" :rests-on "23.5"
define  proa.lateral-plane.dagger-rudder :kind part :envelope 460 mm 60 mm 1600 mm :off 2 :spaced 5200 mm :along length :rests-on "23.5, 25.4, 28.3" :chosen "60 thick, a guess."
define  proa.main-hull.main-hull.dagger-cassettes :kind interface :offers face :on bottom :at 0 mm -360 mm :off 2 :spaced 5200 mm :along length :allows slide :about z :crosses load :rests-on "27.2, 27.9, 28.3" :chosen "carried by the skeleton, bonded beside the spine's web (owner, 2026-12-16 12:59Z: the dagger board cassettes are the skeleton's)."
define  proa.lateral-plane.dagger-rudder.dagger-cassettes :kind interface :offers face :on top :allows slide :about z :crosses load :rests-on "27.9, 28.3"
connect proa.lateral-plane.dagger-rudder.dagger-cassettes :to proa.main-hull.main-hull.dagger-cassettes :as dagger-cassettes :allows slide :about z :rests-on "27.9, 28.3" :chosen "150 to windward of the hull's centreline, beside the spine's web; drawn as the board's span below the hull's bottom."
connect proa.dagger-cassettes :carried-by proa.main-hull.main-hull.skin :on bottom :at 0 mm -360 mm :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above"
connect proa.dagger-cassettes :released :when aground :rests-on "27.6"
connect proa.dagger-cassettes :released :when raft :rests-on "22"
define  proa.lateral-plane.ama-board :kind part :envelope 390 mm 50 mm 1200 mm :rests-on "23.5, 25.4, 28.3" :chosen "50 thick, a guess."
define  proa.ama.ama.ama-board-cassette :kind interface :offers face :on bottom :at 0 mm 0 mm :allows slide :about z :crosses load :rests-on "27.9, 28.3"
define  proa.lateral-plane.ama-board.ama-board-cassette :kind interface :offers face :on top :allows slide :about z :crosses load :rests-on "27.9, 28.3"
connect proa.lateral-plane.ama-board.ama-board-cassette :to proa.ama.ama.ama-board-cassette :as ama-board-cassette :allows slide :about z :rests-on "27.9, 28.3"
connect proa.ama-board-cassette :considered "how the board is trimmed: a tab, or the board turned" :rests-on "23.5"
connect proa.ama-board-cassette :released :when folded :rests-on "27.8"
connect proa.ama-board-cassette :released :when aground :rests-on "27.6"
connect proa.ama-board-cassette :released :when raft :rests-on "22"
define proa.foils :kind module :provides "lifts part of the hull's weight and steadies its pitch" :rests-on "27.10, 28.3"
define proa.foils.form :kind assembly :rests-on "27.10"
define proa.foils.form.wing :kind alternative :rests-on "27.10"
define proa.foils.form.rigid-c :kind alternative :rests-on "27.10"
define proa.foils.form.split-c :kind alternative :rests-on "27.10"
define proa.foils.form.sprung-t :kind alternative :rests-on "27.10"
choose proa.foils.form.wing :because "owner, 2026-12-16 14:26Z to 14:34Z: a wing between fixed stanchions, pitched and flipped in its tip bearings and controlled, gives the performance a passive self-adjusting foil does not; the rigid C cannot turn; the split C's tips swap in and out, it loads its stanchions in bending and twist, and it needs to cross the surface to adjust; the sprung T needs six turning spindles and is passive" :rests-on "27.10"
define proa.foils.form.wing.first-bow :kind state :rests-on "27.10"
```
Nested:
```
define proa :kind product :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.34.md" :domain "../domains/proa_v2.cad" :rests-on "27, 28"
(define sailing :kind state :rests-on "22")
(define folding :kind state :rests-on "27.8")
(define aground :kind state :rests-on "27.6")
(define raft :kind state :rests-on "22, 23.7")
(define main-hull :kind module :provides "carries the rig, the crew and the helm; double-ended, either end the bow in turn; its skeleton carries every load to the spine, and its interfaces set the layout" :rests-on "20, 23.1, 27.2"
  (define main-hull :kind assembly :rests-on "23.1, 25.1, 27.2" :chosen "an assembly, as the domain has it (v2): the main hull is a generic proa domain assembly (owner, 2026-12-16 13:59Z); its skin and its spine are inside it"
    (define skin :kind part :envelope 11900 mm 2440 mm 1890 mm :rests-on "25.1, 28.2, 28.3" :chosen "the hull skin, the box the main hull was as a part; first, so the ground")
    (define spine :kind part :envelope 11500 mm 300 mm 1080 mm :rests-on "27.2, 28.3")
    (define collar-bolt-ropes :kind interface :offers face (on front :at 0 mm -15 mm) (off 2 :spaced 3500 mm :along length) :crosses load :rests-on "27.4")
    (define beam-root :kind interface :offers face (on back :at 0 mm 645 mm) :crosses load :rests-on "20, 23.3, 27.2, 27.8" :chosen "carried by the spine: the pod beam's root runs on across the hull to it (owner, 2026-12-16 12:59Z and 13:03Z: the beam's interface is the skeleton's; 13:59Z: the skeleton is the main hull's). On the hull's back at z 1590, the middle of the pod beam's depth, 1340 to 1840: above the spine's top at 1080, so how the root reaches the spine is not said.")
    (define dagger-cassettes :kind interface :offers face (on bottom :at 0 mm -360 mm) (off 2 :spaced 5200 mm :along length) (allows slide :about z) :crosses load :rests-on "27.2, 27.9, 28.3" :chosen "carried by the skeleton, bonded beside the spine's web (owner, 2026-12-16 12:59Z: the dagger board cassettes are the skeleton's)."))
  (define ring-frame :kind part :envelope ? ? ? (off ? :spaced 914 mm :along length) :rests-on "27.2" :chosen "about 3 ft (914) apart, for now (owner, 2026-12-16 13:03Z).")
  (define lifting-foil-frame :kind part :envelope ? ? ? :rests-on "27.2, 27.10" :chosen "the ring frame at the lifting foil's station, amidships (owner, 2026-12-16 13:03Z: the sockets on the skeleton and its ring frames).")
  (define end-foil-frame :kind part :envelope ? ? ? (off 2 :spaced 5800 mm :along length) :rests-on "27.2, 27.10, 28.3" :chosen "the ring frames at the fore and aft foils' stations, x = ±2900 (owner, 2026-12-16 13:03Z).")
  (define sleeping-pod :kind part :envelope 2000 mm 800 mm 550 mm (off 2 :spaced 7370 mm :along length) :rests-on "27.2, 28.5" :chosen "2 m long as ruled; 800 wide at the head and 550 floor to deck, the spine study's; centred at x = ±3685, the middle of the study's end bays, 2600 to 4770.")
  (define stowage-tube :kind part :envelope 1800 mm 680 mm 490 mm (off 2 :spaced 7000 mm :along length) :rests-on "27.2, 28.5" :chosen "x = 2600 to 4400 as the study's, so centred at ±3500; 680 wide at its top, 490 from the keel to the pod's floor; one box an end for the study's pair either side of the low web."))
(define leeward-buoyancy :kind module :provides "carries buoyancy high and to leeward, so that the boat is not capsized when pressed" :rests-on "23.6, 27.4"
  (define lee-collar :kind part :envelope 2500 mm 300 mm 300 mm (off 2 :spaced 3500 mm :along length) :rests-on "27.4, 28.3"
    (define collar-bolt-ropes :kind interface :offers face :on back :crosses load :rests-on "27.4")))
(define ama :kind module :provides "holds the ama at sailing width and folds it in, afloat" :rests-on "23.3, 27.8"
  (define ama :kind part :envelope 8100 mm 750 mm 750 mm :rests-on "25.2, 28.2, 28.3"
    (define ama-root :kind interface :offers face :on top :crosses load :rests-on "27.8")
    (define ama-board-cassette :kind interface :offers face (on bottom :at 0 mm 0 mm) (allows slide :about z) :crosses load :rests-on "27.9, 28.3")))
(define beam :kind module :provides "joins the ama to the main hull" :rests-on "23.3, 27.8"
  (define folding :kind alternative :rests-on "23.3, 27.8" :chosen "the domain's folding beam (domain v2; owner, 2026-12-16 14:52Z: one beam, either fixed or folding)"
    (define deployed :kind state :rests-on "23.3, 27.8" :chosen "the folding beam's positions, deployed and folded (owner, 2026-12-16 14:54Z); the transit, folding, stays this design's own state")
    (define folded :kind state :rests-on "27.8")
    (choose :because "it folds afloat to motor into and out of a marina berth (owner, 2026-12-10 21:00Z; V&S 27.8)" :rests-on "27.8")
    (define pod-beam :kind part :envelope 2440 mm 1520 mm 500 mm :rests-on "27.8, 28.3" :chosen "its box is the overhang beyond the hull's flare; its root runs on across the hull to the spine, inside the hull's box. 2440 fore and aft as at the cabin; it tapers to 1830 at its end."
      (define beam-sockets :kind interface :offers face (on back :at 0 mm -155 mm) (off 2 :spaced 1840 mm :along length) :crosses load :rests-on "27.8, 28.3")
      (define mast-step :kind interface :offers face (on top :at ? mm ? mm) (allows turn :about z) :crosses load :rests-on "24, 28.3" :chosen "on the pod beam's root, as the 20 footer's, for now (owner, 2026-12-16 13:22Z); 1970 from the hull's lee side (V&S 28.3), where the root runs inside the hull, outside the pod beam's box: so where on it is not said."))
    (define ama-beam :kind part :envelope 2540 mm 2300 mm 810 mm :rests-on "27.8, 28.3" :chosen "its box is the reach beyond the pod beam's end; the tines' lap of 1220 lies in the pod beam's edge channels, inside the pod beam's box. 2540 across the tines' tails (2290 apart, each 250 wide). 810 deep: its top level with the pod beam's, its outer end curved down to the ama's top with its connector blades; a tine itself is 350 deep."
      (define beam-sockets :kind interface :offers face :on front (off 2 :spaced 1840 mm :along length) :crosses load :rests-on "27.8, 28.3")))
  (define beam-root :kind interface :offers face :on front :crosses load :rests-on "27.8")
  (define ama-root :kind interface :offers face (on bottom :at 0 mm 1150 mm) :crosses load :rests-on "27.8"))
(connect proa.leeward-buoyancy.lee-collar.collar-bolt-ropes :to proa.main-hull.main-hull.collar-bolt-ropes :as collar-bolt-ropes :rests-on "27.4" :chosen "its top level with the deck, z 1080."
  (connect :carried-by proa.main-hull.main-hull.skin (on front :at 0 mm -15 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :released :when folded :rests-on "27.4, 28.2"))
(connect proa.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root :rests-on "27.8"
  (connect :carried-by proa.beam.folding.pod-beam :on front :rests-on "27.8")
  (connect :carried-by proa.main-hull.main-hull.spine (on back :at ? ?) :rests-on "27.2, 27.8" :chosen "the spine carries the hull's end of the beam's root (owner, 2026-12-16 16:27Z; 12:59Z and 13:03Z: the beam's interface is the skeleton's); where on the spine is not said"))
(connect proa.beam.folding.ama-beam.beam-sockets :to proa.beam.folding.pod-beam.beam-sockets :as beam-sockets :rests-on "27.8, 28.3" :chosen "four sockets, faceplates 300 across, at the pod beam's end and at the tines' tails, in the edge channels; drawn here as the fork meeting the pod beam's end face."
  (connect :released :when folding :rests-on "27.8")
  (connect :released :when folded :rests-on "27.8"))
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold (allows turn :about x) :when folding :rests-on "27.8" :chosen "one turn about an axis along the hull stands for the linkage's path, which is open (Q60)."
  (connect (turned 270 deg :about x) (on top :from bottom :at 0 mm 355 mm) :when folded :rests-on "27.8" :chosen "upright on the pod beam's end, its outer face level with the end; a first picture, the arms in truth standing either side of the pod beam and lower."))
(connect proa.ama.ama :to proa.beam.folding.pod-beam :as ama-stow (turned 270 deg :about x) (on bottom :from top :at 0 mm 385 mm) :envelope 2440 mm 310 mm 750 mm :when folded :rests-on "27.8" :chosen "its outer side level with the pod beam's end, 3960 from the hull's lee side; 310 of air between its top and the pod beam's underside, the ama afloat at its own depth.")
(connect proa.ama.ama.ama-root :to proa.beam.ama-root :as ama-root :rests-on "27.8" :chosen "the ama's centre under the fork's outer end."
  (connect :carried-by proa.beam.folding.ama-beam (on bottom :at 0 mm 1150 mm) :rests-on "27.8"))
(define rig :kind module :provides "drives the hull by wind" :rests-on "23.4"
  (define mast :kind part :envelope 300 mm 150 mm 12000 mm :rests-on "25.3, 27.7, 28.3" :chosen "the section, 300 by 150, a guess for a moderate wing mast."
    (define mast-step :kind interface :offers face :on bottom (allows turn :about z) :crosses load :rests-on "24, 28.3")))
(connect proa.rig.mast.mast-step :to proa.beam.folding.pod-beam.mast-step :as mast-step (allows turn :about z) :rests-on "24, 28.3" :chosen "1970 from the hull's lee side, amidships (V&S 28.3, the working assumption).")
(connect proa.rig.mast :to proa.beam :as ama-side-shrouds :rests-on "23.4, 28.3" :chosen "two, to the pod beam's end, 3960 from the hull's lee side, 900 either side of amidships."
  (connect :carried-by proa.beam.folding.pod-beam :rests-on "23.4, 27.8"))
(connect proa.rig.mast :to proa.main-hull.main-hull :as hull-end-shrouds :rests-on "23.4, 24, 27.2, 28.3" :chosen "two, to the lee deck edge, 4500 either side of amidships, carried through to the skeleton's stay points (owner, 2026-12-16 12:59Z: the skeleton has the mast stay interfaces)."
  (connect :carried-by proa.main-hull.main-hull.skin :rests-on "23.4, 24"))
(define lateral-plane :kind module :provides "steers and resists leeway" :rests-on "23.5"
  (define dagger-rudder :kind part :envelope 460 mm 60 mm 1600 mm (off 2 :spaced 5200 mm :along length) :rests-on "23.5, 25.4, 28.3" :chosen "60 thick, a guess."
    (define dagger-cassettes :kind interface :offers face :on top (allows slide :about z) :crosses load :rests-on "27.9, 28.3"))
  (define ama-board :kind part :envelope 390 mm 50 mm 1200 mm :rests-on "23.5, 25.4, 28.3" :chosen "50 thick, a guess."
    (define ama-board-cassette :kind interface :offers face :on top (allows slide :about z) :crosses load :rests-on "27.9, 28.3")))
(connect proa.lateral-plane.dagger-rudder.dagger-cassettes :to proa.main-hull.main-hull.dagger-cassettes :as dagger-cassettes (allows slide :about z) :rests-on "27.9, 28.3" :chosen "150 to windward of the hull's centreline, beside the spine's web; drawn as the board's span below the hull's bottom."
  (connect :carried-by proa.main-hull.main-hull.skin (on bottom :at 0 mm -360 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(connect proa.lateral-plane.ama-board.ama-board-cassette :to proa.ama.ama.ama-board-cassette :as ama-board-cassette (allows slide :about z) :rests-on "27.9, 28.3"
  (connect :considered "how the board is trimmed: a tab, or the board turned" :rests-on "23.5")
  (connect :released :when folded :rests-on "27.8")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(define foils :kind module :provides "lifts part of the hull's weight and steadies its pitch" :rests-on "27.10, 28.3"
  (define form :kind assembly :rests-on "27.10"
    (define wing :kind alternative :rests-on "27.10"
      (choose :because "owner, 2026-12-16 14:26Z to 14:34Z: a wing between fixed stanchions, pitched and flipped in its tip bearings and controlled, gives the performance a passive self-adjusting foil does not; the rigid C cannot turn; the split C's tips swap in and out, it loads its stanchions in bending and twist, and it needs to cross the surface to adjust; the sprung T needs six turning spindles and is passive" :rests-on "27.10")
      (define first-bow :kind state :rests-on "27.10"))
    (define rigid-c :kind alternative :rests-on "27.10")
    (define split-c :kind alternative :rests-on "27.10")
    (define sprung-t :kind alternative :rests-on "27.10")))
```

What the page shows:
- The modules now enclose what they provide for: the capability (`:provides`) is the first line of its block.
- Fifteen statements leave their written place to join their parent: twelve interfaces, one part (`ama-board`), one `choose`, and one state. The interfaces of a join written next to its connection are the case of answer 2. In the flat brief they sit by intent, beside the connection they serve. Nested, they sit in their parts, and the connection names them.
- `:rests-on` is repeated down each block, `"27.8"` from `beam` to `ama-root`. Answer 3 says why it is not inherited here.

---

## Answer 2 — What enclosure means

### What each kind may sit inside, and what that says

| statement | may sit inside | what the enclosure says | named by reference, not enclosure |
|---|---|---|---|
| a part | a module, an assembly, an alternative (its path's parent) | it is one of the things that provide this capability, make up this assembly, or are this way of doing it | what it connects to |
| an interface | its part (or assembly, or module: `proa.beam.beam-root`, `proa.main-hull.main-hull.collar-bolt-ropes`) | this part offers it | the connection it serves; that connection names it as an end |
| a state | the product, or an alternative (`proa.beam.folding.deployed`) | a state of the whole, or of this way of doing it | every `:when` that names it |
| a variation (an alternative directly under a module) | its module | one way this capability may be provided | — |
| a connection, a joint among them | the product only: its path is the product's and its `:as` name | it lies between two things, so it sits in neither | its two ends (subject and `:to`), `:carried-by` |
| a connection's own lines (landing, `:released`, `:considered`, `:carried-by`) | the connection | how this connection holds, in a state or always | the carrier, the state |
| a freedom | its joint | one way this joint leaves the part free | — |
| a limit | what it limits: a freedom (no subject), a joint's `angle` or `distance`, a product's measure (`external-envelope.length`) or a measure the brief defines | a stop of this | the state |
| a requirement | what it requires of: a freedom (no subject), a part | what is asked of this | its conditions' other nodes, the state |
| a choice (`choose`, `prefer`) | the alternative chosen | this way is the one, because … | — |
| a measure (`define` with no kind) | the product | a dimension of the whole | the two sides it runs between |

### Which relation the nesting carries, and why

Nesting carries the **path**: what a thing is part of, or what a statement is about. It is the one relation that is:
- **single-valued for every statement**: a tree gives one parent, and a path has one prefix;
- **already in every flat line**: the path is written in full there, so the nested form adds no fact and loses none.

Against the owner's reason ("the intent / context needs to be traceable back"), the trail from any line runs through its encloser to the capability that line serves, and from there to the V&S:
- a requirement leads to its freedom, its joint, the product;
- an interface leads to its part, then the alternative, the module and its `:provides`, the product and its V&S;
- each step carries its own `:rests-on` into the V&S.

That trail is the path's prefixes. The flat form has it too, written into each path; the nested form makes it visible by layout. I state this plainly because it is what makes the two forms equal: the nesting is a view of the path, not a new relation.

Where a thing has two contexts, the second stays a **reference by name**:
- An interface is its part's, and it is the end of a connection. The part is the encloser; the connection names it (`:to proa.beam.folding.pod-beam.sockets`).
- A joint lies between two parts. It sits in the product, and its two ends are references.
- A means and its joint are not related by any statement. The derivation finds the means from their parts, in parallel and in series (cad-core-100 S4), and the movement report prints the link with its cause ("and through `clutch`: `box.first-dogs`, dog in dog, engaged …").

### The alternative I set aside: nesting by intent

The alternative would put an interface inside the connection it serves, a means inside its joint, and a connection inside the module it serves. It reads closest to how the proa brief is written today: interface, interface, connection, under one comment. There are two ways to have it, and each costs the owner something.

- **(a) The enclosure carries the path.** A means of `beam-fold` becomes `proa.beam-fold.fold-sockets`, and an interface becomes `proa.fold-sockets.sockets`. Cost:
  - Every connection's path and every such interface's path changes.
  - Every `connect proa.<name> :released …` line in both proa designs, the frozen briefs and the corpus no longer names what it named.
  - The comparison with a domain keys by path, so every connection comes up "left out" and "its own".
  - The delta between versions shows every connection gone and new.
  - The frozen briefs and the corpus must be rewritten and re-recorded (rule 20 (b)).

  This is the present meaning of a path broken.
- **(b) The enclosure carries intent, and paths stay as today.** Cost: the nesting then says something no flat statement says, namely which joint a means serves or which module a connection serves.
  - The engine cannot print it flat.
  - The delta cannot see it move.
  - The domain comparison cannot compare it.
  - It is not traced.
  - And it has no single parent to give:
    - **F6:** cad-core-100's own report lists `box.second-dogs` as a means under both `box.select` and `box.first-on-shaft` (state `first`).
    - **F4:** `halyard-shackle`, `halyard-sheave` and `halyard-cleat` join neither of the hoist's two parts; they are its means only in series.
    - **The 39 footer:** `collar-bolt-ropes` joins two modules, `leeward-buoyancy` and `main-hull`.

  Where the author puts such a means would be a second, unchecked source of truth (Law 1).

### The case that would halt

If the owner holds that the trail from a means to its joint must be **in the nesting**, his reason and the present meaning of a path cannot both hold:
- Under (a), the path changes.
- Under (b), the nested form carries a relation the flat statements do not. The flat form would need a new reference from a means to its joint, a new slot and so a change to the statements, to keep the two forms equal.

The cases are F6's dogs (two joints), F4's halyard connections (no joint by its two parts) and proa's collar bolt ropes (two modules). Per the prompt I do not design that slot. It is the owner's to rule (open question 1).

---

## Answer 3 — The same statements underneath

**Expansion.**
- A nested statement's full subject is its encloser's path, then the names it writes. If it writes no name, the subject is the encloser's path itself.
- A `connect … :as` keeps its subject and `:to` as written in full, and its path is the product's and its name, as today.
- A value group loses its brackets and gets its colon back.

The expanded statements are then read by today's `read_statement`, unchanged, one by one, in expansion order (each statement, then what it encloses, in the order written).

**Measured on the seven inputs (the prototype, `/tmp/cc102`):**
- The statements are the same: verb, full subject and every named value, token for token. 249 statements, 249 equal.
- The connections' making lines keep their written order in every input. This matters because the boxes are placed "breadth first from the first box of the tree, the connections in the order written" (`boxes.rs`). The tree's own order, each node's children in the order written, is kept too, and the first box (the ground) is the first part of that tree. So placement is unchanged.
- No reference comes before its maker, and no `:when` names a state not yet declared, in expansion order. The reader's checks against "the brief so far" therefore pass as they do flat.
- The paths are the same, as are the `Concept.lines` keys (a connection by its `:as` path, else the subject).

### Where it cannot keep everything, and what follows

1. **Order across branches.** The nested form keeps each node's children in their written order. It cannot keep the order *between* branches when the flat brief interleaves them: an interface written beside its connection moves into its part.
   - The counts are in answer 1's table: 0 to 16 statements per fixture, 15 of 80 in the 39 footer.
   - Almost all are interfaces. The one exception in the fixtures is F6's freedom `select.drive` and its `:carried`, which now follow `travel`'s lines; the freedoms' own order, travel then drive, is kept.
   - What changes with order: the lists the engine prints "in the order written" (limits, requirements, measures). They list a moved statement where the expansion puts it.
   - What does not change: the verdicts. The connections' order and the tree's order are kept, and no check is reached before its referent.

   This is a claim for the build to prove (S2's stop condition), not one I measured on the engine: the prompt forbids running a gate here. A flat brief already in tree order loses nothing.
2. **Line numbers.** The reports cite `line N`. In a nested file N is the line the statement's head is on, still one statement to a line. But a brief printed in the other form has new line numbers, so a receipt or ruling citing `briefs/proa.cad line 149` would not find it in a nested print.
3. **The text a statement is quoted by.** `said` (`brief.rs`) is today the line as written, one space between words, less `:rests-on` and `:chosen`. In a nested file it must be the **expanded flat statement**, with the full subject, not the bracketed source. With that rule:
   - **The delta between versions** keys by verb and path, then compares that text (`domain.rs`, `delta`, `same_text`). A flat version against its nested print reports every statement "same"; only a real change shows. Without the rule, every line would show as changed.
   - **The comparison with a domain** keys by verb, path under the root, conditions and state (`Key`). That is form-independent, so a nested design compares with a flat domain and the other way round.
4. **`:rests-on`.** Each statement keeps its own, in either form, so the counts, the "resting on" lists and the "resting on nothing" list are the same. **May a nested statement inherit what it rests on? Not in this design.** Today nothing inherits but a design's own part of the V&S (cad-core-080). A statement under a module that names no section rests on nothing; the module's capability is only reported beside it. Inheritance by enclosure would be inheritance by path, so it would have to hold in the flat form as well, or the two forms would read differently. That would change what flat briefs mean today: the "resting on nothing" list shrinks, and the counts per section rise. So it is a ruling, and it would apply to both forms equally (open question 2). If it is ruled, the printer leaves a child's `:rests-on` unsaid where it equals its encloser's, and the 39 footer's page loses most of its repeated `"27.8"`.
5. **Comments.** They are carried, each before the statement it preceded. Where that statement moves, the comment stays with the next statement that keeps its place; each fixture's means comment lands above the means connections for that reason. A comment heading a group that the nesting scatters cannot stay with the whole group. Alignment spaces (`define  proa`) are not kept.

None of these changes a statement or a path. So no stop condition is met.

---

## Answer 4 — The reader

**What changes, in outline.**

1. **Tokens** (`reader.rs`, shared with programs):
   - `(` immediately followed by a non-blank character is an `Open(head)` token. `(` followed by a blank stays the stack comment, as today.
   - A run of `)` ends a word, a figure's unit or a quoted text, and is split off as `Close` tokens. Today `deg)` is a bad unit and `length)` is one word.
   - The risk: any committed `.cad` holding a word that begins `(x` or ends `x)` would read differently. I could not look: the prompt limits what I read. S1 tests it, and it is a stop condition.
2. **Statements** (`brief.rs`, `statements`):
   - Today a statement is every token on one line. New: if the first statement after the product's line opens with `Open`, the file is nested. Its statements are read as a tree, each expanded to the flat token run, and each expanded statement goes to `read_statement` unchanged.
   - `line` is the head's line, and `said` is the expanded text (answer 3).
   - A value group is checked against the verb's signature (its head, its companions) and then flattened.
   - Refused:
     - a flat line in a nested file, or a bracket in a flat one: one file is one form;
     - a statement whose indent is not two spaces for each enclosing bracket;
     - a bracket deeper than five (answer 5);
     - a subject written in full inside an encloser, except a `connect … :as`'s ends, which are references;
     - a relative subject whose first name is the product's.
3. **The signature.** Each slot that heads a value group lists its companions in the lexicon: `:about` takes `:tilted :toward :all-round`; `:on` takes `:from :at`; `:off` takes `:spaced :along`; `:turned` takes `:about`; `:allows` takes `:about`; `:held` takes `:at`; `:from` (a limit's) takes `:to`; `:along` takes `:in-steps`. Appendices F and G show the group in each signature (rule 20 (a)).

**Both forms are read.** A file is one form or the other, never both: two ways of saying one thing in one file is two things for a reader to know. The product's line is flat in both forms. That also keeps today's test of whether a file is a brief, its first word a verb, true for a nested file.

**What the engine prints back.**
- **The reports, unchanged:** every statement quoted as its flat statement with its full path, at its line, in either form. A report line stands alone, and a reader does not need the enclosure to read it.
- **New:** `scripts/check-brief.sh <file> --print nested` and `--print flat` write the brief in the other form to standard output, never in place (rule 20 (i)).
  - **Nested to flat:** without loss. Statements, order (the expansion's), comments and values are kept; a value's brackets are recoverable from the signature.
  - **Flat to nested:** the statements and paths without loss. The order is exact if the flat brief is in tree order. If not, the printer moves the fewest statements it must and lists each one it moved, so nothing moves silently. Comments are placed as in answer 3; alignment spaces go.
  - **Round trips:** nested to flat to nested gives the nested text back, if it was the printer's own. Flat to nested to flat gives the flat brief in tree order.

**Law 10 (identity is explicit) and the bracket.**
- In the flat form a path is written whole on its line. In the nested form a misplaced `)` would re-parent the statements after it: a part would land in the wrong module, under a new path. That is a silent re-bind.
- The guard is the indent rule: the identity is said twice, by bracket and by indent, and the reader refuses a file where they disagree.
- The delta shows any path change between versions as one gone and one new, never as the same statement.

**Law 11 (no context words or mode flags).** The encloser is resolved by the reader, before the engine. Every statement the engine reads carries its full path, and no state passes from one statement to the next. I read this as no context word. The ruler should confirm (open question 3).

---

## Answer 5 — Depth

**The limit is five brackets inside the product's line.** Five is the deepest maker the board's tree has today: an interface (5) of a part (4) in an alternative (3) of an assembly (2) in a module (1). Examples from the material I read:
- `proa.foils.form.wing` is an alternative of an assembly in a module, so a part of it sits at 4.
- A freedom's requirement sits at 3: joint, freedom, requirement.

The fixtures reach 4 at most (F1's interfaces), as does the 39 footer's page. Deeper than five, the subject takes more than one name at the fifth level. The reader already reads that (`(limit angle …)`, `external-envelope.length`), so nothing is lost: the path is whole either way.

Why not shallower: a cut at three would part an interface from its module in the proa (beam, then folding, then pod-beam, then beam-sockets), and the trail would then go through a written-out path instead of the layout. Why not unbounded: an assembly may hold an assembly, and `))))))` at the end of a line is the "reads badly" the ruler names.

A brief at the limit (illustrative, after the 39 footer's foils; **not a fixture**, and `stanchion` and `tip-bearing` are not in the brief):
```
(define foils :kind module :provides "lifts part of the hull's weight and steadies its pitch" :rests-on "27.10, 28.3"
  (define form :kind assembly :rests-on "27.10"
    (define wing :kind alternative :rests-on "27.10"
      (choose :because "…" :rests-on "27.10")
      (define stanchion :kind part :envelope ? ? ? (off 2 :spaced ? mm :along width)
        (define tip-bearing :kind interface :offers bore :about width :crosses load)))))
```
That is five levels, and the deepest line reads "the stanchion's tip bearing, an interface offering a bore about its width". A sixth level, say an assembly inside `wing`, would write its parts as `(define <assembly>.<part> …)` at level 5.

---

## Answer 6 — The frozen briefs, the corpus and the two proa designs

Nothing changes unless the owner says. The reader reads flat as today, so every committed brief, domain and corpus design reads byte for byte as now.

**Both forms kept** (what this design proposes):
- The flat reader is today's, untouched. The nested reader is a front end that produces the same statements, so the cost is that front end, its tests and one line per group slot in the signatures.
- The cost that stays: two forms for a reader to know. A session reading a family may meet a flat domain and a nested design, though the comparison does not mind (answer 3).
- Every new slot must say whether it heads a group.
- Risk to the frozen briefs, the corpus and the conformance suite: none, if S1's token test holds.

**The designs rewritten by the engine's printer** (`--print nested`, a person committing the result):
- **The two proa designs** (`briefs/proa.cad`, the 20 footer's): mechanical. The proof is that the delta between the flat and the nested version says every statement is "same", that the domain comparison is unchanged, and that the brief's report is unchanged but for line numbers. The costs:
  - Every receipt and ruling citing a line of them goes stale.
  - Fifteen of the first 80 statements leave their place, so the comments over scattered groups want the owner's eye.
  - `git blame` loses each line's history.
  - These are the owner's files (rule 20 (i)), so the rewrite is his act, not a session's.
- **The frozen briefs:** no. A frozen brief is checked byte for byte (cad-core-100's ruling, "both frozen briefs … byte for byte as before"). A rewrite breaks that check by design and ends the freeze.
- **The corpus:** no. A design's facts are cached by content hash (rule 3 (c)). A rewritten design is a new hash, re-recorded on both kernels and on Fusion live (rule 20 (b)), for no change in meaning.

---

## Answer 7 — Slices for a build

Each slice is committed `&&`-gated on `scripts/check-step.sh`, with the test files it touches named to the gate one by one (rule 20 (h)). `scripts/check-item.sh` runs once before the build's receipt. There is no check-exit unless T9.7's exit is the item.

- **S0, red.** Add `crates/cad-vocab/tests/nested.rs` and `crates/cad-vocab/tests/nested/f1…f6.cad`, the nested texts of answer 1. Each nested fixture must read to the same statements as its flat twin in `tests/movement/`, with the same verb, full subject and named values, line aside. Red: the nested files are refused today. Read `briefs/proa.cad` in place and never write it: print it nested in memory, read it back, and compare. Do not copy it into the tests.
- **S1, the tokens** (`reader.rs` and its unit tests).
  - `(head` gives `Open`; a trailing `)` gives `Close` after a word, a unit or a text; `( a -- b )` stays a stack comment; `deg)` is not a bad unit.
  - A test reads every committed `.cad` (`examples/`, `briefs/`, `domains/`, the tests' fixtures) and finds no `Open` or `Close` token outside `tests/nested/`.
  - Gate: check-step. **Stop** if any committed file's tokens change.
- **S2, the statements** (`brief.rs`, `statements`, and a new module beside it, `brief/nested.rs`, one seam).
  - Implement the expansion, the implicit subject, `:as` naming under the root, references in full, `said` as the expanded text, `line` as the head's line, the indent rule, one form to a file, and depth five. Each with its refusal test.
  - S0 goes green.
  - Compare the check and movement reports of each flat fixture with its nested twin. They must match, apart from line numbers and the listed order of statements the printer moved. The same comparison runs on `briefs/proa.cad`, in memory.
  - **Stop** if any verdict differs (answer 3, point 1): give the case, and do not design round it.
- **S3, value groups** (the lexicon's signatures, `brief.rs`).
  - Each group's head and its companions go in the signature.
  - Refusals: a group the signature lacks; a companion outside its head; a bracket around one plain value where the signature has no group.
  - Regenerate Appendices F and G (rule 20 (a)).
  - Gate: check-step. The ratchet: `cad-vocab`'s budget only if the print function is public (the reason goes on the budget line).
- **S4, the printer** (`--print nested|flat` on `scripts/check-brief.sh`, standard output only).
  - Round-trip tests: on F1 to F6, nested to flat to nested is the identity; flat to nested to flat gives the brief in tree order, and the moved statements are listed.
  - On `briefs/proa.cad`, in memory, the delta between the flat and the nested version is all "same".
  - Gate: check-step, then check-item for the receipt.
- **S5, only if ruled:** `:rests-on` inherited by path, in both forms (open question 2). If it is ruled, the printer leaves out what is inherited.

**Stop conditions for the build:**
1. A committed `.cad` reads to different tokens.
2. Any fixture's or the 39 footer's verdict differs between its flat and its nested form.
3. An expansion puts a reference before its maker in a committed brief.
4. The owner rules that a means sits inside its joint, which is answer 2's halt case: it changes the statements, and the build halts until it is ruled.

---

## Files

- `receipts/inbox/cad-core-102.md` (this receipt). No other file in the repository is written.
- Outside the repository, removed at the end of this session: `/tmp/cc102/`. It held the `git show HEAD:` copy of `briefs/proa.cad`, copies of the six fixtures, the prototype `nest.py`, its outputs, and the template of this receipt.

## Tests

- None run in the repository, and no gate (the prompt forbids it).
- The prototype measured what answers 1 and 3 state, on all seven inputs:
  - statements equal (249 of 249);
  - connections in their written order;
  - no reference and no `:when` state before its maker;
  - no indent disagreeing with its brackets.
- It is not the engine. Its claims about verdicts (answer 3, point 1) are untested here, and S2 tests them.

## Deviations (with reasons)

1. **I read beyond the named list:**
   - the committed fixtures `crates/cad-vocab/tests/movement/f1…f6.cad`;
   - in `brief/domain.rs`, the delta (`by_path`, `delta`, `Key`, `statements`);
   - the head comment of `brief/boxes.rs`;
   - one loop of `brief/movement.rs`;
   - cad-core-100's F6 and F4 movement reports.

   The reason: answers 1 and 3 must expand to what the engine reads today. cad-core-099's fixture text predates the build (`:set` has since become `:held :at`/`:at`, and `:held` on F5's drive has become `:carried`). The delta and the domain comparison are how a statement's path and text are used, and the F6 report is the evidence for answer 2's "two joints". Nothing under `domains/`, `docs/eop/EOP-VS-PROA-*` or any other repository was opened.
2. **The fixtures are written in cad-core-100's form, as committed.** cad-core-101 replaces `:along path` and two-limit travel with legs, and may be changing these files in this tree as I write. `brief.rs` moved under me between two reads: `fn choice` went from line 6038 to 6190. 101's form appears here only where the dispatch gives it word for word (`(along height 5800 mm)`, `(about length 90 deg)`). The nested form is the same in either, as the dispatch says.
3. **The 39 footer's page is shown without its comments**, about 150 lines of prose, for length. The fixtures show the comments carried.
4. **A throwaway prototype outside the repository.** The prompt says no code in this item. I read that as no code in the repository: the prototype is a measuring stick, removed at the end, and its findings are stated as findings, not as code to keep.

## Open questions

1. **(The halt case of answer 2.)** Is the trail from a means to its joint enough as the derivation finds and prints it, or must a means sit inside its joint in the nesting? If the latter, the flat form needs a reference from a means to its joint, which is a new slot and a ruling. Its cases are F6's dogs (two joints), F4's halyard (no joint by its parts) and proa's collar bolt ropes (two modules).
2. **`:rests-on` inherited by path,** in both forms? It changes what today's flat briefs say rests on nothing.
3. **Law 11.** Is an encloser resolved by the reader, with every statement reaching the engine with its full path, outside "no context words or mode flags"?
4. **Depth five,** with a subject of several names below it?
5. **References in full** inside a nested file (proposed), or written from the product (`:to beam.folding.pod-beam`)? The second saves characters but adds a scoping rule, and a reference would then read differently in the two forms.
6. **The product's line flat, and the file as the product** (proposed), or the whole brief as one bracket? The second adds a level everywhere, and its `)` falls 300 lines from its `(`.
7. **Should the engine print a statement's trail on request** (`--trail <path>`: each encloser up to its module's `:provides`, with each step's `:rests-on`)? It would make the owner's reason visible in either form.

## R/T

R: the nested form expands to the same statements and paths: measured, 249 of 249, connections in order. T: verdicts unchanged under the reordering across branches, which S2 tests; the means relation, which the owner rules.

## Notes for a later session (rule 18)

- In the shared reader, `(` with a blank after it is a Forth stack comment. An expression's bracket must hug its head. Do not change that rule for programs.
- `said` is what the delta compares (`same_text` over `rooted(text)`). A nested file must give the expanded flat text, or every statement shows "changed" against its flat version.
- Placement depends on the connections' written order and the tree's order (`boxes.rs` head comment). Keep both through any expansion.
- `:as` names a connection under the product, wherever the line sits. That is why connections sit at the product's level in the nested form.
- cad-core-100's F6 report lists a dog connection under two joints. A means has no single joint.

## Cleanup

`/tmp/cc102/` removed at the end (a few hundred KB: the proa copy, the fixture copies, the prototype and its outputs). Nothing built, no `target/` touched, no database touched. Nothing else needed cleaning.
