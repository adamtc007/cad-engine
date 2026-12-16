# Receipt: cad-core-100 — how a joint moves: the form, the table, the derivation (build, 1 of 2), S0 to S4

## ID

cad-core-100, build 1 of 2 for row T9.6. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-098" with the owner's 20:11 answers, and "Rulings on cad-core-099" with the owner's 20:23 answers. The design is receipt cad-core-099 in full, and from cad-core-098 answers 2, 3 and 6. Branch `main`.

| commit | slice |
| --- | --- |
| 043b72a | S0, the eight fixture briefs and the red tests |
| 2ca8707 | S1, the form read; intent printed; no means said; Appendices F and G |
| 1fb8c6f | S2, the table for the board's ten pairings |
| 102c247 | S3, the seven kinds |
| 5944951 | S4, the derivation |
| (this receipt) | |

**check-item green, not pushed.** Commits not mine lie under mine on `main`: `origin/main` is 495f5cf, and 912d344 to 059d5b1 (the owner's and the design sessions') lie under S0, and the owner's 926796c lies between S0 and S1. As the prompt says, the push is the ruler's.

**No stop condition was met.**

- The frozen briefs (`examples/proa/proa-brief.cad`, the lathe's copy beside the tests), the two proa designs, the lathe's brief and the two committed proa domains read the same byte for byte after S1, S3 and S4. I compared `git show HEAD:` copies in a scratch project (made by `git archive` at 059d5b1, with a `.git` marker), read by the `check_brief` built at the start and after each of those slices, with `diff -r`. Two `--against` deltas were in the comparison too. The files themselves are untouched (`cmp` against the copies).
- No recorded fact of any corpus differs: conformance in check-item, single run, 0 differ.
- Every fixture's verdict is rank and intersection: no solver, no iteration.
- No new word or slot beyond the ruled ones was needed.
- No kind beyond the seven was needed.
- The table equals the board on every existing pair but the two ruled ones, the taper and the bolted joint, and the test names them (Deviation 4 on gears and dogs).

**The owner's 926796c (20:35 to 20:39), "how a movement is said: direction and distance"**, landed after S0. It is for cad-core-101, and it says that cad-core-100 "builds the fold fixture with `:along path`; 101 corrects it". So I built as issued and did not halt.

## Done

### S0, the fixtures, red

Eight briefs are in `crates/cad-vocab/tests/movement/`, in 099's form with the two rulings of 20:23:
- set and held are one line, `require … :held :at <figure> :when <state>`;
- a freedom the joint takes and passes on is `require … :carried`.

The briefs are F1 to F6, the contradiction (a taper said to slide) and nothing engaged (F1 with a state `launching` in which all three connections are let go). The red tests, 19 in all, are in `crates/cad-vocab/tests/brief_movement.rs`. All 19 ran first: 18 red, and 1 green, the guard that a brief with no joint prints as before. Each red test was committed ignored, tagged with the slice that turns it green. Each slice removed its own tags.

### S1, the form read

- `connect … :freedoms <0..6|?>` makes the connection a joint. The count is a bounded newtype, so 7 is refused at parse.
- `define <joint>.<name> :kind freedom` says how the freedom goes: `:about` or `:along` a part's length, width or height, or `:along path`. It may add `:tilted <angle> :toward <extent>`, `:all-round` and `:in-steps`.
- `limit` takes a freedom: `:at-most` or `:at-least` in the freedom's own unit, or `:from <state> :to <state>` on a path. It also takes `<joint>.distance` (mm) and `<joint>.angle` (deg).
- `require <freedom>` takes `:held`, `:at <figure>` and `:carried`.
- An interface's `:about` takes length, width or height of its own part, with or without `:allows`, as the ruler ruled on 098. `:about x/y/z` still goes with `:allows`, as before.

The refusals are 099's answers 3 and 5, with `:carried` for "taken", plus "in steps with no `:at`" from 098's S1 list.

The count is checked once the brief is read:
- more freedoms defined and not carried than the joint leaves is refused at the first one past the count;
- fewer is an open question, "`shafts.cardan` leaves 2 freedoms: the kind of 1 is not said";
- `?` reads "leaves at least n".

The joint prints in `connections` as `joint`, with what it leaves, its freedoms in the `:to` part's words, what it carries, and its positions on lines beneath. A plain joint that its means place is not asked where it lands.

The `movement` section prints after each arrangement's boxes. In S1 it carried only a joint with no means: "not yet testable: no means said" (F2).

The joint's own `limit` and `require` lines are kept out of the boxes, the build's statements and a domain's limits (`of_joint`).

Appendices F and G are regenerated. In the pack, the slot types `figure` and `freedoms` are new, and the four words' slots and glosses are widened. No word is added.

### S2, the table, in cad-board

`Mating::freedoms() -> MateFreedoms` is in a new module, `crates/cad-board/src/freedom.rs`. For each pairing it gives:
- what it `leaves`, as `Motion`s in the interface's own frame;
- what it holds `one_way`;
- what it `tie`s;
- where its reading is `ruled`, meaning the table's and not the geometry's;
- whether rank `counted`s it.

`Mating::joint` is not changed. The test `crates/cad-board/tests/mate_freedoms.rs` checks each row, and I ran it red first by giving the taper the board's revolute reading:
- the 5 geometric pairings equal `joint()`;
- the taper and the two bolt layouts differ from it, and are named;
- gears and dogs leave all six with a tie, as the board reads them (Deviation 4).

### S3, the seven kinds

`InterfaceKind` gains hinge, slideway, spline, clamp, eye, rope-end, rope, sheave and cleat. `Mating` gains the seven pairings, and the table has their rows.

A brief's `:offers` reads the board's kinds. The drawn `expose` keeps its own list, so no drawn interface or mate is one of the seven yet: the board's topology check and `Mate::new` refuse them, and the engine gives them no site.

`brief_interfaces.rs`'s old refusal of `:offers rope` now uses `:offers string`. `mate_freedoms.rs` gains the seven kinds' test.

### S4, the derivation (`crates/cad-vocab/src/brief/movement.rs`, one seam: `movement(concept, arrangement)`)

**Means.** The means are every connection, not set aside, that lies on a way from the joint's part to its other part passing no part twice. A plain joint is intent only and is never a means; a click joint is its own means.

**What is engaged.** In a state, a connection that holds there and is not `:released` is engaged. Each engaged connection is read as follows:
- a click, by the table, about its host side's axis (`:about`, leaning as said, or square to its `:on` face);
- a connection still considered is undecided, with its text;
- a plain connection is "no means said";
- a rope's pairing is not counted by rank (cad-core-101 reads its reach).

**Reduction.**
- A movement is a twist, six figures. A pairing leaves the span of its twists.
- Copies several off on one face, their axes square to it, are on parallel axes. Others are on one axis.
- In parallel, ways leave the intersection; in series, the sum.
- The ways are reduced in series and in parallel. A graph that does not reduce is "not counted".

**Freedoms.** Each freedom is found free, held or taken:
- a turn is free where the span has a turn about its direction;
- a slide is free where the span has the slide along it;
- a path is free where the span has any movement.

What more the span leaves is named, and nothing engaged reads "6 free: … not attached".

**Requirements.**
- `:held` and `:carried` are judged against what was found.
- `:at` alone is judged against the freedom's limits.

**Causes.** Each cause line names the connection, its pairing, how many off, its axis and what it leaves. Where the reading is the table's, the line says "(from the table, not the geometry: …)": the taper, the bolts, the clamp, the dogs' tie, the gears'.

**Where it prints.** A brief with states is judged state by state. "every state" is printed only where the brief names no state.

## Every new slot, three fixture lines each, as an s-expression and read aloud

No word is added. Each line below is in a committed fixture under `crates/cad-vocab/tests/movement/` unless marked *(not a fixture)*. Where the fixtures hold fewer than three lines for a slot, I say so and give no invented ones.

**`connect … :freedoms`**
1. F1: `(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1)`. "Connect the ama beam to the pod beam as the beam fold, leaving one freedom."
2. F5: `(connect shafts.output :to shafts.input :as cardan :freedoms 2)`. "Connect the output shaft to the input shaft as the cardan, leaving two freedoms."
3. F6: `(connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1)`. "Connect the clutch's splines to the shaft's splines as the select, leaving one freedom."

**`define … :kind freedom :about <extent>`**
1. F2: `(define drive.azimuth.steer :kind freedom :about height :all-round)`. "Define steer, of the azimuth, a freedom about the pod's height, all round."
2. F3: `(define head.first-swivel.a :kind freedom :about height :all-round)`. "Define a, of the first swivel, a freedom about the ram's height, all round."
3. F5: `(define shafts.cardan.first-arm :kind freedom :about width)`. "Define first-arm, of the cardan, a freedom about the input's width."

**`define … :kind freedom :along <extent>`**
1. F4: `(define rig.hoist.luff :kind freedom :along height)`. "Define luff, of the hoist, a freedom along the mast's height."
2. F6: `(define box.select.travel :kind freedom :along length :in-steps)`. "Define travel, of the select, a freedom along the shaft's length, in steps."
3. Contradiction: `(define mill.quill.feed :kind freedom :along height)`. "Define feed, of the quill, a freedom along the spindle's height."

**`define … :kind freedom :along path`.** One line: F1 (and its copy, nothing engaged).
1. `(define proa.beam-fold.fold :kind freedom :along path)`. "Define fold, of the beam fold, a freedom along a path."

**`:tilted … :toward`**
1. F3, a freedom: `(define head.second-swivel.b :kind freedom :about height :tilted 45 deg :toward length :all-round)`. "Define b, of the second swivel, a freedom about the body's height, tilted forty-five degrees toward its length, all round."
2. F3, an interface: `(define head.body.seat :kind interface :offers bore :about height :tilted 45 deg :toward length)`. "Define the seat of the body, an interface, offering a bore about its height, tilted forty-five degrees toward its length."
3. F3: `(define head.body.second-clamp :kind interface :offers clamp :about height :tilted 45 deg :toward length)`. "Define the second clamp of the body, an interface, offering a clamp about its height, tilted forty-five degrees toward its length."

**`:all-round`**
1. F2 steer, above.
2. F3 a, above.
3. F6: `(define box.first-on-shaft.turn :kind freedom :about length :all-round)`. "Define turn, of the first gear on the shaft, a freedom about the shaft's length, all round."

**`:in-steps`.** One line: F6 travel, above.

**`:about <extent>` on an interface** (ruled on 098, built here)
1. F1: `(define proa.beam.folding.pod-beam.sockets :kind interface :offers bore :on right :off 4 :about length)`. "Define the sockets of the pod beam, an interface, offering a bore, on its right, four off, about its length."
2. F3: `(define head.ram.seat :kind interface :offers bore :on bottom :about height)`. "Define the seat of the ram, an interface, offering a bore on its bottom, about its height."
3. F6: `(define box.shaft.splines :kind interface :offers spline :about length)`. "Define the splines of the shaft, an interface, offering a spline about its length."

**`limit <freedom> :at-most / :at-least`** (the slot type is now `figure`)
1. F4: `(limit rig.hoist.luff :at-least 0 mm)`. "Limit the hoist's luff at least nought millimetres."
2. F4: `(limit rig.hoist.luff :at-most 5800 mm)`. "Limit the hoist's luff at most five thousand eight hundred millimetres."
3. F6: `(limit box.select.travel :at-least -8 mm)`. "Limit the select's travel at least minus eight millimetres."

**`limit <freedom> :from … :to …`.** One line: F1.
1. `(limit proa.beam-fold.fold :from deployed :to folded)`. "Limit the beam fold's fold from deployed to folded."

**`<joint>.angle`.** One line: F5.
1. `(limit shafts.cardan.angle :at-most 30 deg)`. "Limit the cardan's angle at most thirty degrees."

**`<joint>.distance`.** No fixture line; the refusal test reads `<joint>.angle` only. *(not a fixture)* `(limit rig.halyard-reach.distance :at-most 6200 mm)`, 099's illustration. "Limit the halyard reach's distance at most six thousand two hundred millimetres."

**`require <freedom> :held`**
1. F1: `(require proa.beam-fold.fold :held :when deployed)`. "Require the beam fold's fold held when deployed."
2. F1: `(require proa.beam-fold.fold :held :when folded)`. "Require the beam fold's fold held when folded."
3. F6: `(require box.first-on-shaft.turn :held :when first)`. "Require the first gear's turn on the shaft held when in first."

**`require <freedom> :held :at <figure>`** (set and held, one line: the owner, 20:23)
1. F3: `(require head.first-swivel.a :held :at 30 deg :when compound)`. "Require the first swivel's a held at thirty degrees when compound."
2. F3: `(require head.second-swivel.b :held :at 180 deg :when horizontal)`. "Require the second swivel's b held at one hundred and eighty degrees when horizontal."
3. F4: `(require rig.hoist.luff :held :at 5800 mm :when hoisted)`. "Require the hoist's luff held at five thousand eight hundred millimetres when hoisted."

**`require <freedom> :at <figure>`** (set and not held)
1. F4: `(require rig.hoist.luff :at 0 mm :when lowered)`. "Require the hoist's luff at nought millimetres when lowered."
2. F6: `(require box.select.travel :at -8 mm :when first)`. "Require the select's travel at minus eight millimetres when in first."
3. F6: `(require box.select.travel :at 8 mm :when second)`. "Require the select's travel at eight millimetres when in second."

**`require <freedom> :carried`** (the ruler's word, provisional: the owner, 20:23). Two lines.
1. F5: `(require shafts.cardan.drive :carried)`. "Require the cardan's drive carried." A new reader takes: the joint takes the turn about the input's length and passes it on.
2. F6: `(require box.select.drive :carried)`. "Require the select's drive carried." A new reader takes: the clutch turns with the shaft, so the drive passes through it.

**`:offers` with the seven kinds**
1. F1: `(define proa.beam.folding.pod-beam.clamps :kind interface :offers clamp :on right :off 4)`. "Define the clamps of the pod beam, an interface, offering a clamp on its right, four off."
2. F4: `(define rig.mast.track :kind interface :offers slideway :on back :at 0 mm -100 mm :envelope 5800 mm 30 mm 20 mm)`. "Define the track of the mast, an interface, offering a slideway on its back, …"
3. F4: `(define rig.halyard.head-end :kind interface :offers rope-end)`. "Define the head end of the halyard, an interface, offering a rope end."

The fixtures also say `eye`, `sheave`, `rope` and `cleat` (F4) and `spline` (F6). `hinge` is in no fixture; S3's board test reads it.

## The table as built (`Mating::freedoms`, cad-board), in the interface's own frame

| pairing | leaves | one way only | ties | the table's reading, not the geometry's | rank |
|---|---|---|---|---|---|
| journal in bore, axis on axis | turn about the axis; slide along it | — | — | — | counted |
| journal pressed in bore | nothing | — | — | — | counted |
| journal threaded in bore | turn and slide as one | — | — | — | counted |
| face (or shoulder) on face | two slides across; turn about the normal | the push into the face | — | — | counted |
| bolt circle, bolt pattern | nothing | — | — | a bolted joint, made up with a face on a face, is rigid (board: prismatic) | counted |
| taper in taper | nothing | the seat along the axis | — | a taper driven home is fixed, held one way along its axis (board: revolute) | counted |
| gear on gear | all six | — | the two turns, by the teeth, reversed | — | counted |
| dog in dog | all six | the dogs part by sliding apart | the two turns, one to one, the same sense | — | counted |
| hinge on hinge | turn about the pin | — | — | — | counted |
| slideway in slideway | slide along it | — | — | — | counted |
| spline in spline | slide along it | — | — | — | counted |
| clamp on clamp | nothing (engaged) | — | — | a clamp engaged holds where it is set | counted |
| rope end on eye | three turns | — | — | — | counted |
| rope over sheave | the run along its length | the rope bears inward only | the run in and the run out, equal | — | not counted |
| rope on cleat | nothing of the run | a rope pulls, it does not push | — | — | not counted |

The derivation reads the dogs' one-to-one tie as taking the turn between the two parts; that is the verdict's reading beside the board's (098, answer 2, as ruled). A gear's tie is not judged.

## The movement report of each fixture, as printed

Printed by `check_brief` built in the test-release profile at 5944951 (S4), `scripts/check-brief.sh crates/cad-vocab/tests/movement/<file>`. Only the joint lines of `connections` and the `movement` sections are shown here; the rest of each report is as before.

**The joints in `connections`**

```
  joint       proa.beam-fold, proa.beam.folding.ama-beam to proa.beam.folding.pod-beam: leaves 1 freedom, fold, along a path
              position when deployed, on its right from the left at 0 mm 0 mm
              position when folded, turned 90 deg about x, on its top from the bottom at 0 mm 0 mm
  joint       drive.azimuth, drive.duct to drive.pod: leaves 1 freedom, steer, about the pod's height, all round
              position in every state, on its bottom from the top at 0 mm 0 mm
  joint       head.first-swivel, head.body to head.ram: leaves 1 freedom, a, about the ram's height, all round
  joint       head.second-swivel, head.spindle-carrier to head.body: leaves 1 freedom, b, about the body's height tilted 45 deg toward its length, all round
  joint       shafts.cardan, shafts.output to shafts.input: leaves 2 freedoms, first-arm, about the input's width; second-arm, about the input's height; carries drive
  joint       box.select, box.clutch.splines to box.shaft.splines, spline in spline: leaves 1 freedom, travel, along the shaft's length, in steps; carries drive
  joint       box.first-on-shaft, box.first-gear.bore to box.shaft.first-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round
  joint       box.second-on-shaft, box.second-gear.bore to box.shaft.second-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round
  joint       mill.quill, mill.tool to mill.spindle: leaves 1 freedom, feed, along the spindle's height
  joint       rig.hoist, rig.sail to rig.mast: leaves 1 freedom, luff, along the mast's height
```

**F1, the folding beam**

```
movement, when deployed, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: met
    fold        a freedom along a path, from deployed to folded; found held
                because `proa.fold-sockets`, journal in bore, 4 off on parallel axes, about the pod beam's length: leaves the slide along the pod beam's length
                and `proa.fold-clamps`, clamp on clamp, 4 off, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require proa.beam-fold.fold :held :when deployed: found held
    released    `proa.fold-linkage`
movement, when folding, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, free here: not yet testable
    fold        a freedom along a path, from deployed to folded; not yet testable: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama on its side as it swings over the pod")
    released    `proa.fold-sockets`, `proa.fold-clamps`
movement, when folded, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: not yet testable
    fold        a freedom along a path, from deployed to folded; not yet testable: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama on its side as it swings over the pod")
    not yet testable  require proa.beam-fold.fold :held :when folded: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama on its side as it swings over the pod")
    released    `proa.fold-sockets`, `proa.fold-clamps`
```

**F2, the azimuth drive**

```
movement, every state
  drive.azimuth, duct to pod: leaves 1 freedom, free here: not yet testable
    steer       a freedom about the pod's height, all round; not yet testable: no means said: `drive.azimuth` places the duct and says no interface
```

**F3, the Huron head**

```
movement, when orienting
  head.first-swivel, body to ram: leaves 1 freedom, free here: met
    a           a freedom about the ram's height, all round; found free
                because `head.first-ring`, journal in bore, about the ram's height: leaves the turn about the ram's height and the slide along the ram's height
                and `head.first-seat`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
                and `head.first-retainer`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
    released    `head.first-clamp`
  head.second-swivel, spindle-carrier to body: leaves 1 freedom, free here: met
    b           a freedom about the body's height tilted 45 deg toward its length, all round; found free
                because `head.second-ring`, journal in bore, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length and the slide along the body's height tilted 45 deg toward its length
                and `head.second-seat`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
                and `head.second-retainer`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
    released    `head.second-clamp`
movement, when vertical
  head.first-swivel, body to ram: leaves 1 freedom, held here: met
    a           a freedom about the ram's height, all round; found held
                because `head.first-ring`, journal in bore, about the ram's height: leaves the turn about the ram's height and the slide along the ram's height
                and `head.first-seat`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
                and `head.first-retainer`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
                and `head.first-clamp`, clamp on clamp, about the ram's height, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require head.first-swivel.a :held :at 0 deg :when vertical: found held
  head.second-swivel, spindle-carrier to body: leaves 1 freedom, held here: met
    b           a freedom about the body's height tilted 45 deg toward its length, all round; found held
                because `head.second-ring`, journal in bore, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length and the slide along the body's height tilted 45 deg toward its length
                and `head.second-seat`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
                and `head.second-retainer`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
                and `head.second-clamp`, clamp on clamp, about the body's height tilted 45 deg toward its length, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require head.second-swivel.b :held :at 0 deg :when vertical: found held
movement, when horizontal
  head.first-swivel, body to ram: leaves 1 freedom, held here: met
    a           a freedom about the ram's height, all round; found held
                because `head.first-ring`, journal in bore, about the ram's height: leaves the turn about the ram's height and the slide along the ram's height
                and `head.first-seat`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
                and `head.first-retainer`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
                and `head.first-clamp`, clamp on clamp, about the ram's height, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require head.first-swivel.a :held :at 0 deg :when horizontal: found held
  head.second-swivel, spindle-carrier to body: leaves 1 freedom, held here: met
    b           a freedom about the body's height tilted 45 deg toward its length, all round; found held
                because `head.second-ring`, journal in bore, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length and the slide along the body's height tilted 45 deg toward its length
                and `head.second-seat`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
                and `head.second-retainer`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
                and `head.second-clamp`, clamp on clamp, about the body's height tilted 45 deg toward its length, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require head.second-swivel.b :held :at 180 deg :when horizontal: found held
movement, when compound
  head.first-swivel, body to ram: leaves 1 freedom, held here: met
    a           a freedom about the ram's height, all round; found held
                because `head.first-ring`, journal in bore, about the ram's height: leaves the turn about the ram's height and the slide along the ram's height
                and `head.first-seat`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
                and `head.first-retainer`, shoulder on face: leaves the slide along the ram's length, the slide along the ram's width and the turn about the ram's height
                and `head.first-clamp`, clamp on clamp, about the ram's height, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require head.first-swivel.a :held :at 30 deg :when compound: found held
  head.second-swivel, spindle-carrier to body: leaves 1 freedom, held here: met
    b           a freedom about the body's height tilted 45 deg toward its length, all round; found held
                because `head.second-ring`, journal in bore, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length and the slide along the body's height tilted 45 deg toward its length
                and `head.second-seat`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
                and `head.second-retainer`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about the body's height tilted 45 deg toward its length, the slide along the body's width and 1 more
                and `head.second-clamp`, clamp on clamp, about the body's height tilted 45 deg toward its length, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)
    met         require head.second-swivel.b :held :at 90 deg :when compound: found held
```

**F4, the halyard (cad-core-101's: its test stays red; this is what S4 prints)**

```
movement, when hoisted
  rig.hoist, sail to mast: leaves 1 freedom, held here: not yet testable
    luff        a freedom along the mast's height; not yet testable: `rig.halyard-sheave`, rope over sheave: a rope pulls one way; what it holds is read with its reach (cad-core-101); `rig.halyard-cleat`, rope on cleat: a rope pulls one way; what it holds is read with its reach (cad-core-101)
    not yet testable  require rig.hoist.luff :held :at 5800 mm :when hoisted: `rig.halyard-sheave`, rope over sheave: a rope pulls one way; what it holds is read with its reach (cad-core-101); `rig.halyard-cleat`, rope on cleat: a rope pulls one way; what it holds is read with its reach (cad-core-101)
movement, when lowered
  rig.hoist, sail to mast: leaves 1 freedom, free here: not yet testable
    luff        a freedom along the mast's height; not yet testable: `rig.halyard-sheave`, rope over sheave: a rope pulls one way; what it holds is read with its reach (cad-core-101)
    not yet testable  require rig.hoist.luff :at 0 mm :when lowered: `rig.halyard-sheave`, rope over sheave: a rope pulls one way; what it holds is read with its reach (cad-core-101)
    released    `rig.halyard-cleat`
```

**F5, the universal joint**

```
movement, every state
  shafts.cardan, output to input: leaves 2 freedoms, free here: met
    first-arm   a freedom about the input's width; found free
                because through `cross`: `shafts.output-trunnions`, journal in bore, 2 off, about the output's height: leaves the turn about the output's height and the slide along the output's height; `shafts.output-cups`, face on face, 2 off, about the output's height: leaves the slide along the output's length, the slide along the output's width and the turn about the output's height; `shafts.input-trunnions`, journal in bore, 2 off, about the input's width: leaves the turn about the input's width and the slide along the input's width; `shafts.input-cups`, face on face, 2 off, about the input's width: leaves the slide along the input's length, the turn about the input's width and the slide along the input's height
    second-arm  a freedom about the input's height; found free
    drive       a freedom about the input's length, carried; found taken
    met         require shafts.cardan.drive :carried: found taken
```

**F6, the dog clutch**

```
movement, when first
  box.select, clutch to shaft: leaves 1 freedom, free here: met
    travel      a freedom along the shaft's length, in steps; found free
                because `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
    drive       a freedom about the shaft's length, carried; found taken
    met         require box.select.drive :carried: found taken
    met         require box.select.travel :at -8 mm :when first: within its limits
    released    `box.second-dogs`
  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, held here: met
    turn        a freedom about the shaft's length, all round; found held
                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
                and through `clutch`: `box.first-dogs`, dog in dog, engaged: leaves all but the turn about the first gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
    met         require box.first-on-shaft.turn :held :when first: found held
    released    `box.second-dogs`
  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
    released    `box.second-dogs`
movement, when neutral
  box.select, clutch to shaft: leaves 1 freedom, free here: met
    travel      a freedom along the shaft's length, in steps; found free
                because `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
    drive       a freedom about the shaft's length, carried; found taken
    met         require box.select.drive :carried: found taken
    met         require box.select.travel :at 0 mm :when neutral: within its limits
    released    `box.first-dogs`, `box.second-dogs`
  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
    released    `box.first-dogs`, `box.second-dogs`
  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
    released    `box.first-dogs`, `box.second-dogs`
movement, when second
  box.select, clutch to shaft: leaves 1 freedom, free here: met
    travel      a freedom along the shaft's length, in steps; found free
                because `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
    drive       a freedom about the shaft's length, carried; found taken
    met         require box.select.drive :carried: found taken
    met         require box.select.travel :at 8 mm :when second: within its limits
    released    `box.first-dogs`
  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
                and `box.first-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
    released    `box.first-dogs`
  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, held here: met
    turn        a freedom about the shaft's length, all round; found held
                because `box.second-on-shaft`, bore on journal, about the shaft's length: leaves the turn about the shaft's length and the slide along the shaft's length
                and `box.second-shoulders`, face on shoulder, 2 off, about the shaft's length: leaves the turn about the shaft's length, the slide along the shaft's width and the slide along the shaft's height
                and through `clutch`: `box.second-dogs`, dog in dog, engaged: leaves all but the turn about the second gear's length (from the table, not the geometry: dogs engaged tie the two turns one to one, the same sense); `box.select`, spline in spline, about the shaft's length: leaves the slide along the shaft's length
    met         require box.second-on-shaft.turn :held :when second: found held
    released    `box.first-dogs`
```

**The contradiction, a taper said to slide**

```
movement, every state
  mill.quill, tool to spindle: leaves 1 freedom, free here: not met
    feed        a freedom along the spindle's height; found taken: not met, it is meant to be free here
                because `mill.tool-taper`, taper in taper, about the spindle's height: takes all six (from the table, not the geometry: a taper driven home is fixed, held one way along its axis)
```

**Nothing engaged (only its launching section differs from F1)**

```
movement, when launching, taking proa.beam.folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, free here: not met
    fold        a freedom along a path, from deployed to folded; found free
    found       6 free: the ama beam is not attached to the pod beam: not met, 6 found, 1 intended
    released    `proa.fold-sockets`, `proa.fold-clamps`, `proa.fold-linkage`: nothing engaged
```

## Files

- `crates/cad-vocab/tests/movement/*.cad` (new, 8): S0. The comment marker was corrected to `\` in S1.
- `crates/cad-vocab/tests/brief_movement.rs` (new): S0, untagged slice by slice.
- `crates/cad-vocab/src/brief.rs`: S1 (the draft's new fields, `Kind::Freedom`, `FreedomCount`, the reader's arms, `freedom`, `joint_limit`, `freedom_required`, `tilt_refusal`, `joint_refusal`, `counted`, `Joint`/`Freedom`/`How`, `joints`, the joint's line), S3 (`:offers` reads the board's kinds, `PASSED`), S4 (`Spec` keeps its axis and tilt).
- `crates/cad-vocab/src/brief/movement.rs` (new): S1, then S4. It has one seam, `movement`, and four unit tests.
- `crates/cad-vocab/src/brief/boxes.rs`: S1, the joint's own limits and requirements are left out.
- `crates/cad-vocab/src/types.rs`: S1, `Ty::Figure`, `Ty::Freedoms`, and `freedom` among the noun kinds.
- `crates/cad-vocab/src/pack/brief.dsl`: S1, S3.
- `crates/cad-vocab/src/pack/interface.rs`: S3, the drawn `expose` reads only drawn kinds, with arms for the seven.
- `crates/cad-vocab/tests/brief_interfaces.rs`, `crates/cad-vocab/tests/walk/mod.rs`: S3.
- `crates/cad-board/src/freedom.rs` (new), `crates/cad-board/src/lib.rs`, `crates/cad-board/tests/mate_freedoms.rs` (new): S2, S3.
- `crates/cad-board/src/interface.rs`, `crates/cad-board/src/mate.rs`: S3.
- `crates/cad-engine/src/parts.rs`: S3, no site for a brief's kind.
- `public-api/budgets.txt`, `public-api/cad-board.txt`: S2 (cad-board 319 to 325: `Mating::freedoms` and five `MateFreedoms` readers) and S3 (the variants; the count is unchanged).
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendices F and G, regenerated by their scripts in S1. Nothing else in it was touched.
- `receipts/inbox/cad-core-100.md` (this).

## Tests

Each slice's tests were written first and run red before its code.

| Slice | Red before the code | Tests |
| --- | --- | --- |
| S0 | 18 of 19 | `brief_movement.rs`: every fixture's report, the refusals, the count. The one green is the guard that a brief with no joint has no movement and no joint line. |
| S1 | 9 tagged S1, 3 of them moved to S3 | F2's no means; F5's listing; the open question for a freedom not said; `?`; 22 refusals; the count over (2). The three listings of F1, F3 and F6 offer the seven kinds and became S3's. |
| S2 | 1 of 2, shown by giving the taper the board's revolute reading | `mate_freedoms.rs`: the table is the board's but for the two ruled; one-way holds said. |
| S3 | 4 of 4 tagged S3; the board test would not compile until the rows existed | `brief_movement.rs`: the seven kinds read; F1, F3 and F6 listed. `mate_freedoms.rs`: the seven kinds are rows. |
| S4 | 7 of 7 | `brief_movement.rs`: F1 deployed; F1 folding and folded; nothing engaged; F3; F5; F6 in its three states; the taper. Plus 4 unit tests in `movement.rs`: ring and shoulder, parallel axes, the cross, the tilt. |

F4's test (`f4_the_halyard_holds_the_sail_hoisted`) stays ignored, "red until cad-core-101 S5". Its rope pairings are not counted by rank, and it prints "not yet testable" (shown above).

- **Step gates:** `scripts/check-step.sh --paths …`, paths given one by one, for each commit, all green: S0 10 s, S1 140 s, S2 136 s, S3 141 s, S4 141 s. The first runs of S0 and S1 were red on fmt; S2's first run was red on clippy (`wildcard_enum_match_arm` in the test); S4's first run was red on clippy (`shadow_unrelated`). Each was fixed before the commit.
- **Item gate:** `scripts/check-item.sh`, once, after S4. Green, **159 s**: check-all 114 s, conformance 26 s (t6 53 examples and toolroom 49, 0 facts differ from 1.1.4), the appendices current (lexicon 4 s, coverage 9 s). 1,415 test results passed, 0 failed, 64 ignored (F4's among them).

## Deviations (with reasons)

1. **Fixture lines changed from 099, so the means can be read.** These lines are 099's in substance; each change is one the derivation needs, and none is a new word.
   - **F5:** the output yoke and its cups are `:about height`. 099 had `width`, which gives one click two axes that are not one line. The derivation reads a click about its host side's axis.
   - **F6:** the shoulders and faces say `:about length`. 099 said no axis, and a face with no `:on` and no axis cannot be read. The second gear's lines are written out where 099 had "the same".
   - **F3:** the second ring's seat and retainer are written. 099 left them out for length, and without them the slide is found free. They say the inclined axis as the seat does.
   - **F1:** fold-linkage's `:considered` is on its own line, as 099 had it.
2. **The comment marker.** S0's fixtures began comments with `;`. A brief's comment is `\`, so S1 corrected it. S0's red was red for that reason as well as for the missing form.
3. **The print against 099's** (answer 4). The words and slots are all ruled; the differences are of form:
   - the joint line says "carries drive" for 099's "takes drive", after the ruled word `:carried`;
   - a freedom is "found held" where it is meant held, and "taken" otherwise, as in 098 and 099;
   - the section heading names the alternatives taken, as the boxes' do;
   - causes are one line per connection, each with what it leaves, not 099's merged sentences ("together they leave only …");
   - "released" lists every means on a way between the two parts that is let go in the state, so F6's `select` in first lists `box.second-dogs`, which 099 did not;
   - F1 deployed has no "at deployed here" line and no limit line, and nothing prints "held more than once". Those are S5 and S6, in cad-core-101.
4. **Gears and dogs in S2's test.** The board's `Mating::joint` gives `Planar` for a mesh, but its own comment says the table never reads a joint from one. Its reading is "removes no freedom", with the turns tied. The table reads the same: all six left and the tie said. The test asserts that, and names `joint()` as not the board's reading for a mesh. The derivation then reads a dog's one-to-one tie as taking the turn between the two parts, beside the board's reading as ruled on 098. I count neither as a disagreement with the board.
5. **"every state" is judged only where the brief names no state.** F1's product has no state of its own, and its variation has three positions, so the boxes print an "every state" arrangement. Judged there, the fold read "not met", because no state holds it and the every-state means take it. That is a reading of no state the joint stands in, so it is not printed.
6. **A joint is labelled `joint` when its holding is private too** (F1 lies in a variation not chosen). The module list above it still says it is private.
7. **A joint's carriers.** A joint made to an assembly and carried by a part prints its positions under the joint line, but not its `carried by` lines. No fixture has one. cad-core-101 should print them when it touches the boxes.
8. **`:in-steps` with no `:at` is refused**, from 098's S1 list. 099 did not restate this refusal, and did not remove it.
9. **The click's match line still reads "rigid"** for a click joint's sides (for example "matched so far: spline in spline, 1 to 1, rigid"). The match reads `:allows`, which is unchanged until the old words go (S7, cad-core-101).

## Open questions

1. **Which side's axis is a click read about?** Built: the side it goes to, the host, and only where the host says none, the other side. Reason: the part it comes from may stand turned on its host, as F3's spindle carrier does on the inclined seat, and no `:turned` can say that. Is the host's axis the rule?
2. **Copies on one axis or on parallel axes?** Built: several off on one face, their axis square to that face, are on parallel axes (F1's sockets leave the slide alone); otherwise they are on one axis (F5's trunnions). The brief has no `:spaced` for an interface's copies. Is this the rule, or should copies say it?
3. **The every-state arrangement in a brief with states** (Deviation 5). Is it right that a joint is not judged there?
4. **"released" lists every means on a way between the two parts** (Deviation 3). Should it list only those whose engagement would change the verdict?
5. **A tilted face's in-plane slides** are named "and 1 more" (F3): the describer names a slide square to the tilted axis only where it is an extent. Should the cause name it, and in what words?

## R/T

5 open questions raised · halt no · A.12 bumps 0 · Appendix B checks 0.

## Notes for a later session (AGENTS rule 18)

- **Where things are.** The joint is read in `brief.rs`: `Joint`, `Freedom`, `How`, `joints()`, `Concept::leaves`, `Concept::pairing`. The derivation is in `brief/movement.rs`, with one seam, `movement(c, a)`, called after each arrangement's boxes in `Shown`. The table is `Mating::freedoms` in `crates/cad-board/src/freedom.rs`.
- **`of_joint`** marks a `limit` or `require` on a freedom or a joint's measure. The boxes, the build's statements and a domain's limits and requirements all skip it. A new reader of limits must too.
- **The draft's `from` and `to`** carry a path's two states on `limit`, and a measure's sides on `define`.
- **Twists** are `(ω, v)`, the velocity of the point at the origin. Every part is read unturned at rest. Copies on parallel axes are offset 100 along the first in-plane axis of the face; only the rank matters. The nearness is 1e-7.
- **A rope's pairings** (`counted() == false`) make their way "not yet testable", pointing to cad-core-101. S5 should read them by reach, one way only.
- **The owner's 926796c** (direction and distance, for cad-core-101) replaces `:along path` and the two-limit travel there; cad-core-100 built `:along path` as issued.
- **The untracked files** `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.

## Cleanup

- Removed `/tmp/cc100` (24 MB): the scratch project of `git show HEAD:` copies, the saved `check_brief` binaries, the reports, the gate logs and this receipt's draft.
- `target/` is kept: 431 GB free, over the 200 GB line. No database was touched. No worktree was made.
