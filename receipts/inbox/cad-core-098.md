# Receipt: cad-core-098 — ENTRY, design only: how a joint moves (intent, then means, then verdict)

## ID

cad-core-098, the entry item for row T9.6. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, its last section, "The owner on how a joint moves" (2026-12-16, 18:38 to 18:59). V&S passage: "How a joint moves: intent first, then the interface that permits it". The prompt's addendum adds fixtures F5 (a universal joint) and F6 (a dog clutch), and the owner's words at 19:02: "any design with any movement parts needs to specify this intent."

Branch `main`, HEAD 912d344 at the start. Nothing was built. One commit: this receipt, committed by path. **Not pushed**, as the prompt says.

## Done

**No stop condition is met.** The owner's statement can be met as three layers, and all six fixtures can be stated. F1's linkage is stated by its stops and the positions at them, not by a line. The engine cannot trace that path (answer 5).

The design adds **two new verbs, `moves` and `axis`, and no other new verb**:

- **Intent.** `moves` names the pair, says how many freedoms the joint leaves, and gives its limits on distance and angle. `axis` gives each freedom: a turn or a slide, its direction relative to the joint, its stops, and its setting in each state (and whether it is held there).
- **Means.** These are the connections and clicks that exist today. Each interface kind has a row in a table of causes (answer 2). Seven kinds are proposed for the owner to pass.
- **Verdict.** The engine derives the movement in each state from what is engaged in that state. It is plain arithmetic: in parallel, what all leave; in series, what any leaves. Each line of the report carries its cause.

`:allows` goes. `:turned` and `:released` stay, as placement and as means. `:about` moves from the asserted movement to the interface's own axis. `:locked-to` stays and is judged by the new derivation (answer 4).

### What I measured

Scratch briefs in `/tmp/cad098`, checked with the built `target/test-release/examples/check_brief` (built 17:23 today):

1. **A quarter-turn is the only turn a box takes.** `connect head.second-swivel :turned 45 deg :about x :when compound` is refused: "a box stays a box: `:turned` is a quarter-turn, a multiple of 90 deg, and 45 deg is not".
2. **No hinge kind exists.** `:offers hinge` is refused, and the refusal lists the ten kinds: journal, bore, shoulder, bolt-circle, bolt-pattern, face, axis, taper, gear, dog.
3. **The contradiction the owner named passes unremarked.** I joined two taper sides, each `:allows turn :about z`, by a click with no `:allows`. The connection prints "rigid in every state", and the match says "matched so far: taper in taper, 1 to 1, turn about z". The line says rigid while its sides say turn, and the report does not say they disagree.
4. **The taper's own geometry is not read.** With two taper sides and `:allows turn :about z` on the click line, the match says "do not match: in every state it allows turn about z, its sides allow none". On the board, a taper in a taper is a revolute joint (`Mating::Tapers`, cad-core-023 S4), yet the brief reads the two sides as allowing nothing.
5. **A movement is asserted with no limit and no cause.** `connect drive.sail :to drive.pod :as halyard :allows turn-and-slide` is accepted. Beside it, `require drive.duct :locked-to drive.pod` is not met, with "free to move in this state: across `drive.azimuth`, which allows turn about z". That cause is the assertion repeating itself.
6. `:allows` and `:turned` on one line are refused ("a line says a movement or a turn, not both").

---

## Answer 1 — The form of intent

### The words and slots

**Two verbs**, each a declaration (verb, subject, named values), like every brief verb.

**`moves`** — the pair, and the freedoms it is meant to leave.

```
moves <A> :against <B> :as <name> :freedoms <0..6 | ?>      ; a joint of its own, path <product>.<name>
moves <connection> :freedoms <0..6 | ?>                     ; the joint of one named connection: its two ends
   optional:  :carries turn-about <dir> | slide-along <dir>  ; a freedom taken, named because it carries motion through
              :apart-at-most <length>   :apart-at-least <length>   ; a limit on the distance between its ends
              :out-of-line-at-most <angle>                  ; a limit on the angle between the two, any direction
              :when <state>                                 ; it moves only in that state; held in every other
              :rests-on, :chosen                            ; as on every brief verb
```

**`axis`** — one freedom of a joint, said as a machine tool's axis is.

```
axis <joint>.<name> :turns-about <dir> | :slides-along <dir> | :follows-path
   optional:  :tilted <angle> :toward <extent>   ; the direction leans from <dir> toward another extent
              :stops <a> <b>                     ; each a figure with its unit, `?` (not said), or `none` (no stop that way);
                                                 ; for :follows-path, two states
              :all-round                         ; a turn with no stop either way
              :in-steps                          ; it rests only at the settings its state lines give
axis <joint>.<name> :set <figure> [:held] :when <state>   ; where it stands in a state, and whether held there
axis <joint>.<name> :held :when <state>                   ; held, where the intent gives no figure
axis <joint>.<name> :when <state> :on <face> :from <face> :at <u> <v> [:turned <angle> :about <dir>]
                                                          ; a path's position: where the part sits (the existing landing slots)
```

**Direction, `<dir>`:** `length`, `width` or `height` **of the part it moves against** (`:against`, or the connection's `:to` end), as that part stands; or `?`. So the direction is relative to the joint. In F3 the second swivel's axis is said against the body, and the body turns with the first swivel, so the second axis turns with it. This is the owner's machine-tool point, and it needs no world frame.

**Glosses.** Each is the one-line gloss the pack would carry; the reader refuses a word without one.

| word or slot | gloss |
|---|---|
| `moves` | in a brief, say how one part or assembly is meant to move against another: how many of the six freedoms the joint leaves (0 rigid, 6 free but for its limits, `?` not decided), named as a joint of its own or as one connection's |
| `:against` | the part it moves against: the joint's frame, its own length, width and height |
| `:freedoms` | how many of the six the joint leaves; the rest are taken |
| `:carries` | a freedom taken that carries motion through: the turn a shaft passes on, the turn a splined clutch shares with its shaft |
| `:apart-at-most` / `:apart-at-least` | the distance between the joint's two ends is no more (a rope, a chain, a tie) or no less (a strut, a fender) than this; either alone is one-sided |
| `:out-of-line-at-most` | the two may lie at an angle to each other, in any direction, up to this |
| `:when` (on `moves`) | it moves only in this state, and is held in every other |
| `axis` | in a brief, one freedom of a joint: a turn about, or a slide along, a direction of the part it moves against, or a path between two positions; its stops; where it is set in each state, and whether held |
| `:turns-about` / `:slides-along` | a rotary axis / a linear axis, and its direction |
| `:follows-path` | it moves along a path that is not a line (a linkage's), between two named positions |
| `:tilted … :toward` | the axis leans from the direction named, by the angle, toward another extent of the same part |
| `:stops` | the two ends of its travel, low then high; `none` for no stop that way, `?` for not said |
| `:all-round` | a turn with no stops: it goes round and round |
| `:in-steps` | it rests only at the settings given, not anywhere between |
| `:set` | where it stands in the state `:when` names |
| `:held` | it does not move in that state: something holds it (the means says what) |

### Lines read aloud

Each word below has three real lines from the fixtures, F5 and F6 among them. Each is read aloud, then followed by what a reader new to the lexicon would take it to mean.

**`moves`**

1. `moves proa.beam.folding.ama-beam :against proa.beam.folding.pod-beam :as beam-fold :freedoms 1`
   - *Read aloud:* "The ama beam moves against the pod beam, as the beam fold, with one freedom."
   - *A new reader takes:* the ama beam can move relative to the pod beam in exactly one way, and that joint is called the beam fold.
2. `moves shafts.output :against shafts.input :as cardan :freedoms 2 :carries turn-about length :out-of-line-at-most 30 deg` (F5)
   - *Read aloud:* "The output shaft moves against the input shaft, as the cardan, with two freedoms; it carries the turn about the input's length; it lies out of line at most thirty degrees."
   - *A new reader takes:* the output can tilt two ways but passes the input's turn on, and the angle between the two shafts is limited.
3. `moves box.clutch :against box.shaft :as select :freedoms 1 :carries turn-about length` (F6)
   - *Read aloud:* "The clutch moves against the shaft, as the select, with one freedom; it carries the turn about the shaft's length."
   - *A new reader takes:* the clutch moves one way along the shaft and always turns with it.

**`axis`**

1. `axis drive.azimuth.steer :turns-about height :all-round` (F2)
   - *Read aloud:* "Axis steer of the azimuth turns about the pod's height, all round."
   - *A new reader takes:* it turns about the up direction, endlessly. A reader new to the lexicon may first take "height" as the world's up. The gloss says it is the height of the part it moves against, and the report prints "the pod's height", so the report reads plainly even where the line is terse.
2. `axis head.second-swivel.b :turns-about height :tilted 45 deg :toward length :all-round` (F3)
   - *Read aloud:* "Axis b of the second swivel turns about the body's height, tilted forty-five degrees toward its length, all round."
   - *A new reader takes:* an inclined rotary axis on the body, which goes round.
3. `axis box.select.travel :slides-along length :stops -8 mm 8 mm :in-steps` (F6)
   - *Read aloud:* "Axis travel of the select slides along the shaft's length, between stops at minus eight and eight millimetres, in steps."
   - *A new reader takes:* the clutch has a short linear travel and rests only at set places.

**`:set` / `:held` (the state lines of `axis`)**

1. `axis head.first-swivel.a :set 30 deg :held :when compound` (F3)
   - *Read aloud:* "Axis a of the first swivel is set at thirty degrees, held, when compound."
2. `axis box.first-on-shaft.turn :held :when first` (F6)
   - *Read aloud:* "Axis turn of the first gear on the shaft is held when in first."
   - *A new reader takes:* in first gear, this gear does not turn on its shaft.
3. `axis rig.hoist.luff :set 5800 mm :held :when hoisted` (F4)
   - *Read aloud:* "Axis luff of the hoist is set at five thousand eight hundred millimetres, held, when hoisted."

**`:follows-path`**

1. `axis proa.beam-fold.fold :follows-path :stops deployed folded` (F1)
   - *Read aloud:* "Axis fold of the beam fold follows a path, between stops at deployed and folded."
   - *A new reader takes:* it is not a hinge on one line, but it goes from one position to the other and no further.
2. `axis proa.beam-fold.fold :when folded :on top :from bottom :at 0 mm 0 mm :turned 90 deg :about length` (F1)
   - *Read aloud:* "Axis fold, when folded, sits on the pod beam's top, from its own bottom, at its centre, turned ninety degrees about the pod beam's length."
3. `axis proa.beam-fold.fold :held :when deployed` (F1)
   - *Read aloud:* "Axis fold is held when deployed."

**`:carries`**

1. The F5 `moves` line above.
2. The F6 `moves` line above.
3. `moves gearbox.output-shaft :against gearbox.input-shaft :as coupling :freedoms 0 :carries turn-about length`, a rigid coupling.
   - *Read aloud:* "The output shaft moves against the input shaft, as the coupling, with no freedom; it carries the turn about the input's length."
   - *A new reader takes:* the two are one, and the turn passes through.

**`:apart-at-most`**

1. `moves dinghy.hull :against dinghy.mooring-post :as painter :freedoms 6 :apart-at-most 8 m`
   - *Read aloud:* "The hull moves against the mooring post, as the painter, with six freedoms, at most eight metres apart."
   - *A new reader takes:* tied by a rope; it can drift anywhere within eight metres.
2. `moves rig.sail :against rig.mast :as halyard-reach :freedoms 6 :apart-at-most 6200 mm` (F4, the rope taken alone)
   - *Read aloud:* "The sail moves against the mast, as the halyard's reach, with six freedoms, at most six thousand two hundred millimetres apart."
3. `moves rig.boom :against rig.mast :as vang :freedoms 6 :apart-at-least 900 mm`, a strut.
   - *Read aloud:* "The boom moves against the mast, as the vang, with six freedoms, at least nine hundred millimetres apart."

**Two `moves` slots with one line each**

1. `:out-of-line-at-most`: the F5 line above, "out of line at most thirty degrees". A machinist says a universal joint "works out of line".
2. `:when` on `moves`: `moves proa.hull-side-sockets :freedoms 1 :when folding`.
   - *Read aloud:* "The hull-side sockets move with one freedom when folding."
   - *A new reader takes:* they are held in every other state.

### The distinctions the prompt asks for

- **"All round" against "not said".** `:all-round` is said: the turn has no stop either way. A turn with no `:stops` and no `:all-round` has stops not yet said, and that is an open question by name ("the stops of `drive.azimuth.steer` are not said"). `:stops ? ?` reads the same, and `:stops 0 deg ?` says one stop and leaves the other open. `:stops none none` on a turn is refused, with "say `:all-round`".
- **A limit on distance.** It is said on the joint, not on an axis: `:apart-at-most` or `:apart-at-least`, measured between the joint's two ends where the means makes them fast. With no means it is not yet testable.
- **A one-sided limit.**
  - On distance, one-sidedness is the choice of slot: a rope pulls and does not push, so it is `:apart-at-most` alone; a strut is `:apart-at-least` alone; a rod pinned at both ends is both, at one figure.
  - On an axis, a stop on one side only is `:stops 0 mm none`.
  - In the means, the table of causes marks what holds one way only, such as a face on a face or a rope. The verdict prints "one way only", with the cause.
- **No fixed axis (F1's linkage).** The axis is `:follows-path`. Its stops are the two named positions, and where the parts sit at each is said with the existing landing slots on the axis's state line. One freedom, two stops and the places at the stops are stated, and the path between them is not.
- **A count with no axes.** `moves … :freedoms 1` with no `axis` line is allowed: "the kind of its one freedom is not said" is an open question. More `axis` lines than `:freedoms` is refused. `:freedoms ?` with two axes reads "at least 2".
- **In a domain.** A `?` figure in `moves` or `axis` reads "each design gives it", as every domain figure does.

### The six fixtures, in the proposed form

**F1. The proa's folding beam (a design).**

```
define proa :kind product
define proa.beam :kind module :provides "holds the ama to the hull"
define proa.beam.folding :kind alternative
define proa.beam.folding.pod-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.ama-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.deployed :kind state
define proa.beam.folding.folding :kind state
define proa.beam.folding.folded :kind state

; intent
moves proa.beam.folding.ama-beam :against proa.beam.folding.pod-beam :as beam-fold :freedoms 1
axis proa.beam-fold.fold :follows-path :stops deployed folded
axis proa.beam-fold.fold :held :when deployed
axis proa.beam-fold.fold :when deployed :on right :from left
axis proa.beam-fold.fold :held :when folded
axis proa.beam-fold.fold :when folded :on top :from bottom :at 0 mm 0 mm :turned 90 deg :about length

; means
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
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold-linkage :considered "a linkage whose path turns the ama on its side as it swings over the pod"
connect proa.fold-linkage :released :when deployed
```

In the domain, the intent lines stand under the variation as written, and there are no means lines: the means is each design's.

**F2. An azimuth drive.**

```
define drive :kind product
define drive.pod :kind part :envelope 600 mm 600 mm 900 mm
define drive.duct :kind part :envelope 1200 mm 1200 mm 700 mm
moves drive.duct :against drive.pod :as azimuth :freedoms 1 :chosen "360 rotation of the ducted prop around the drive shaft; the interface not specified (owner, 2026-12-16)"
axis drive.azimuth.steer :turns-about height :all-round
connect drive.duct :to drive.pod :as duct-mount :on bottom :from top
```

**F3. A Huron milling head.**

```
define head :kind product
define head.ram :kind part :envelope 400 mm 400 mm 800 mm
define head.body :kind part :envelope 350 mm 350 mm 300 mm
define head.spindle-carrier :kind part :envelope 300 mm 300 mm 350 mm
define head.orienting :kind state
define head.vertical :kind state
define head.horizontal :kind state
define head.compound :kind state

moves head.body :against head.ram :as first-swivel :freedoms 1
axis head.first-swivel.a :turns-about height :all-round
axis head.first-swivel.a :set 0 deg :held :when vertical
axis head.first-swivel.a :set 0 deg :held :when horizontal
axis head.first-swivel.a :set 30 deg :held :when compound

moves head.spindle-carrier :against head.body :as second-swivel :freedoms 1
axis head.second-swivel.b :turns-about height :tilted 45 deg :toward length :all-round
axis head.second-swivel.b :set 0 deg :held :when vertical
axis head.second-swivel.b :set 180 deg :held :when horizontal
axis head.second-swivel.b :set 90 deg :held :when compound

; means, first swivel
define head.ram.seat :kind interface :offers bore :on bottom
define head.body.spigot :kind interface :offers journal :on top
connect head.body.spigot :to head.ram.seat :as first-ring
define head.ram.seat-face :kind interface :offers face :on bottom
define head.body.shoulder :kind interface :offers shoulder :on top
connect head.body.shoulder :to head.ram.seat-face :as first-seat
define head.ram.retainer :kind interface :offers face :on bottom
define head.body.retainer :kind interface :offers shoulder :on top
connect head.body.retainer :to head.ram.retainer :as first-retainer
define head.ram.clamp :kind interface :offers clamp :on bottom
define head.body.clamp :kind interface :offers clamp :on top
connect head.body.clamp :to head.ram.clamp :as first-clamp
connect head.first-clamp :released :when orienting

; means, second swivel: its seat is on the body's inclined face, which no `:on` can name
define head.body.seat :kind interface :offers bore :about height :tilted 45 deg :toward length
define head.spindle-carrier.spigot :kind interface :offers journal :about height
connect head.spindle-carrier.spigot :to head.body.seat :as second-ring
define head.body.second-clamp :kind interface :offers clamp
define head.spindle-carrier.clamp :kind interface :offers clamp
connect head.spindle-carrier.clamp :to head.body.second-clamp :as second-clamp
connect head.second-clamp :released :when orienting
```

The second ring's two opposed shoulders are written as the first ring's are and left out here for length. Huron's own heads index on a Hirth coupling, which is steps; the clamp stands for the general case (answer 7).

**F4. The proa's mast halyard.**

```
define rig :kind product
define rig.mast :kind part :envelope 150 mm 150 mm 7000 mm
define rig.sail :kind part :envelope 2500 mm 10 mm 5800 mm
define rig.halyard :kind part :envelope 14000 mm 8 mm 8 mm     ; a rope: its length; it has no shape
define rig.hoisted :kind state
define rig.lowered :kind state

; intent, between sail and mast
moves rig.sail :against rig.mast :as hoist :freedoms 1
axis rig.hoist.luff :slides-along height :stops 0 mm 5800 mm
axis rig.hoist.luff :set 5800 mm :held :when hoisted
axis rig.hoist.luff :set 0 mm :when lowered

; means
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

*The intent between sail and mast* is one freedom: the luff slides along the mast's height, between stops at 0 and 5800 mm. Hoisted, it is set at the top and held; lowered, it is set at the foot and free.

*What the rope leaves:* all six freedoms between its two ends, with their distance along its run at most its length. It holds one way only: a rope pulls and does not push.

*What the sheave leaves:* the rope runs over it, along its own length; the groove holds the rope sideways; the sheave turns on its pin. It ties the run in to the run out, and it changes no count.

*Where the rod-to-rope scale puts it.* The scale is set by how the member holds the distance between its ends:

| member, held at both ends | freedoms left | how the distance is held |
|---|---|---|
| rod clamped | 0 | — |
| rod on a ball at each end | 5 | fixed both ways |
| rope | 6 | at most, one way |

The halyard is at the rope end of the scale, and making its tail fast on the cleat does not move it from there: cleated, it is still six freedoms with a one-sided limit. It is the luff track that turns six into one. The halyard only stops that one freedom from below, and only while the sail's weight keeps it in tension. "It's the other side of a rod."

**F5. A universal joint.**

```
define shafts :kind product
define shafts.input :kind part :envelope 600 mm 40 mm 40 mm
define shafts.cross :kind part :envelope 60 mm 60 mm 20 mm
define shafts.output :kind part :envelope 600 mm 40 mm 40 mm

moves shafts.output :against shafts.input :as cardan :freedoms 2 :carries turn-about length :out-of-line-at-most 30 deg
axis shafts.cardan.first-arm :turns-about width :stops none none
axis shafts.cardan.second-arm :turns-about height :stops none none

define shafts.input.yoke :kind interface :offers bore :off 2 :about width
define shafts.cross.first-arm :kind interface :offers journal :off 2 :about width
connect shafts.cross.first-arm :to shafts.input.yoke :as input-trunnions
define shafts.input.cups :kind interface :offers face :off 2
define shafts.cross.first-ends :kind interface :offers face :off 2
connect shafts.cross.first-ends :to shafts.input.cups :as input-cups
define shafts.output.yoke :kind interface :offers bore :off 2 :about width
define shafts.cross.second-arm :kind interface :offers journal :off 2 :about height
connect shafts.cross.second-arm :to shafts.output.yoke :as output-trunnions
define shafts.output.cups :kind interface :offers face :off 2
define shafts.cross.second-ends :kind interface :offers face :off 2
connect shafts.cross.second-ends :to shafts.output.cups :as output-cups
```

*Which freedoms it leaves:* two turns, about the cross's two arms, which are square to the input's length and to each other.

*Which it takes:* three slides, and the turn about the input's length.

*How "carries the turn through" differs from a freedom left.* A freedom left is relative movement the joint permits. `:carries` names one of the freedoms it **takes**, picked out because motion passes through it. The verdict checks it like any taken freedom: "found taken: met", and "found free" would be not met. It is said because a reader of the spec needs the joint's purpose and not only its play.

The relation between the two shafts' turns is not judged: out of line, the output runs ahead of and behind the input twice a turn. That is a tied movement, a carried row (answer 7).

**F6. A dog clutch between two gears.**

```
define box :kind product
define box.shaft :kind part :envelope 300 mm 40 mm 40 mm
define box.first-gear :kind part :envelope 20 mm 120 mm 120 mm
define box.clutch :kind part :envelope 40 mm 70 mm 70 mm
define box.second-gear :kind part :envelope 20 mm 100 mm 100 mm
define box.first :kind state
define box.neutral :kind state
define box.second :kind state

moves box.clutch :against box.shaft :as select :freedoms 1 :carries turn-about length
axis box.select.travel :slides-along length :stops -8 mm 8 mm :in-steps
axis box.select.travel :set -8 mm :when first
axis box.select.travel :set 0 mm :when neutral
axis box.select.travel :set 8 mm :when second

moves box.first-gear :against box.shaft :as first-on-shaft :freedoms 1
axis box.first-on-shaft.turn :turns-about length :all-round
axis box.first-on-shaft.turn :held :when first

moves box.second-gear :against box.shaft :as second-on-shaft :freedoms 1
axis box.second-on-shaft.turn :turns-about length :all-round
axis box.second-on-shaft.turn :held :when second

define box.shaft.splines :kind interface :offers spline :about length
define box.clutch.splines :kind interface :offers spline :about length
connect box.clutch.splines :to box.shaft.splines :as clutch-splines
define box.shaft.first-seat :kind interface :offers journal :about length
define box.first-gear.bore :kind interface :offers bore :about length
connect box.first-gear.bore :to box.shaft.first-seat :as first-bearing
define box.shaft.first-shoulders :kind interface :offers shoulder :off 2
define box.first-gear.faces :kind interface :offers face :off 2
connect box.first-gear.faces :to box.shaft.first-shoulders :as first-shoulders
define box.clutch.first-dogs :kind interface :offers dog :on left
define box.first-gear.dogs :kind interface :offers dog :on right
connect box.clutch.first-dogs :to box.first-gear.dogs :as first-dogs
connect box.first-dogs :released :when neutral
connect box.first-dogs :released :when second
; the second gear the same, with second-bearing, second-shoulders and second-dogs,
; second-dogs released when first and when neutral
```

*Positions that are steps.* `:in-steps` on the axis says it rests only at its settings, and each step is a state with its `:set` line. In a state with no `:set` line for an in-steps axis, the open question is "`box.select.travel` moves in steps: no step is set when <state>". The figure between two steps is passed through and never a rest, so nothing is judged there. Steps at a fixed pitch with no state for each, as on a Hirth coupling, stay a carried row (answer 7).

### Forms set aside, and why

- **`:allows turn :about z`, and its renames `:free`, `:turns` and `:slides` alone.** The owner's grounds: it names no limit and no cause, and it can contradict the interface beside it unremarked (measured above, facts 3 and 4).
- **Intent as slots on `connect`.** This mixes intent with means. F1's one joint has three connections (four sockets, four clamps and a linkage), and F2's has none. `moves <connection>` keeps the shorthand where one connection is the whole joint.
- **A joint type as the intent** (`:kind revolute`, `cylindrical`, `universal`). It names the class of the means, not what the designer wants; a machinist says "one rotary axis, ±90°". The type is what the verdict finds, so it is printed there.
- **Six flags in the world frame** (`:x slide :y fixed …`). This breaks "relative to its joint". F3 cannot be said in it, and nobody reads it aloud.
- **Counting the freedoms from the `axis` lines.** It cannot tell "none said" from "none".
- **`:at` for the setting.** `:at` is already a place on a face, and a path's position line uses both, so the setting is `:set`.
- **A direction named by another part** (`:turns-about drive.shaft`). It reads best, but it needs the shaft in the brief. It could come back later as a value beside the three extents, if the owner wants it.
- **`:steps -8 mm 0 mm 8 mm`, a list.** A list of variable length, whose positions are the states anyway.
- **A cone limit as two axis stops.** It is wrong: "any direction up to 30°" is a limit on the pair, not on each arm.

---

## Answer 2 — The table of causes

What each pairing **leaves**, what it **takes**, what it holds **one way only**, what it **ties**, and where its **stops** come from. Directions are the interface's own: its axis (`:about`, or square to the face it sits on) or its face's plane.

| pairing | leaves | takes | one way only | ties | stops from |
|---|---|---|---|---|---|
| journal in bore | turn about the axis; slide along it | 4 | — | — | none of its own: a shoulder takes the slide; the turn goes all round |
| journal pressed in bore | nothing | 6 | — | — | — |
| journal threaded in bore | one: turn and slide as one | 5 | — | turn to slide, by the lead | the thread's length (not modelled) |
| face (or shoulder) on face | two slides in the plane; turn about its normal | 3 | the push into the face: it holds them apart, not together | — | the faces' edges, where they stop overlapping |
| bolt circle on bolt circle | slide along the bolts (the holes alone, as the board reads them) | 5 | — | — | — |
| bolt pattern on bolt pattern | slide along the bolts (the holes alone) | 5 | — | — | — |
| axis on axis | turn about the line; slide along it | 4 | — | — | — |
| taper in taper | turn about the axis (board: revolute) | 5 | the seat along the axis: one way | — | — |
| gear on gear | nothing taken | 0 | — | the two turns, by the teeth, reversed | — |
| dog in dog, engaged | all but the turn about their common axis | the turn between them | the dogs part by sliding apart | turns one to one, same sense | — |

The seven kinds proposed for the fixtures, in business words:

| proposed kind | pairing | leaves | takes | one way only | ties | stops from |
|---|---|---|---|---|---|---|
| **hinge** (two leaves on one pin) | hinge on hinge | turn about the pin | 5 | — | — | where the leaves meet a stop |
| **slideway** (ways, a track, a cassette) | slideway in slideway | slide along it | 5 | — | — | its two ends: its own length |
| **spline** (teeth along a shaft) | spline in spline | slide along it | 5, the turn among them | — | — | — |
| **clamp** (holds an axis where it is set) | clamp on clamp | engaged: nothing; let go: takes nothing | engaged: 6 | — | — | it is the hold, not a stop |
| **eye**, **rope-end** (a shackle, a splice, a ring) | rope-end on eye | three turns | three slides | — | — | — |
| **rope**, **sheave** (a grooved wheel on a pin) | rope over sheave | the rope runs along its length | the rope sideways | the rope bears inward only | run in equals run out | — |
| **cleat** (a rope made fast) | rope on cleat | made fast: nothing of the run; let go: the run | made fast: the run | — | — | — |
| *a rope, end to end* (a member, not a pairing) | all six between its ends | — | at most its length along its run | — | — | its length |

A **stop** kind (a face that meets another at the end of a travel) would let the means give the stops that today come only from the intent. I list it and do not propose it for the fixtures.

Three readings to rule (open questions 3, 4 and 8):

- **Taper in taper is revolute on the board**, so "a taper said to turn" is met. A self-holding (Morse) taper is fixed in a drawing office.
- **A bolt circle alone leaves the slide along the bolts.** Made up, with a face on a face, it is rigid only if the table reads "bolted".
- **The board counts dogs and gears against the world**: they remove no freedom and are a tie. The verdict reads movement between the two parts, where a one-to-one tie about one axis is that turn taken. The two readings agree that the two turn together.

---

## Answer 3 — The verdict

### How it is derived

For each `moves` joint, in each state and arrangement:

1. **What is engaged.** These are the connections that hold in that state, on any way from A to B through other parts: not `:released`, and carried in that arrangement.
   - A click is read by the table, at its sides' axis: `:about`, or square to the face it is `:on`, through `:at`, standing as the part stands.
   - A plain connection with no interfaces is **no means said**. It still places the box, as today, but it gives no movement.
   - `:considered` is **undecided**, with its text.
   - A connection that is `:released` is **engaged in no way**: it takes nothing, and the report says so.
2. **Reduce from A to B.**
   - In **parallel**, the freedoms left are what every way leaves (an intersection).
   - In **series**, they are what any link leaves (a sum).
   - Freedoms are first-order: a turn is a direction through a point, and a slide is a direction.
   - This is linear algebra on six-vectors: rank and intersection, no solver and no iteration. Where every axis is square to a box, it runs on signs; otherwise it works to 1e-9.
   - An unknown link in series makes the way unknown. In parallel with a known way that is already rigid, it does not matter.
   - A graph that is not series-parallel (a closed loop through three or more parts) is **not counted** (answer 5).
3. **Judge against the intent.**
   - **Freedoms.** The count. Each intended axis is matched to a freedom found, by kind and direction in the `:against` part's frame. An axis `:held` in the state is intended taken. A freedom found and not intended is named. `:carries` is checked as taken.
   - **Limits.** Stops, distance and angle, judged where a cause gives them (a slideway's ends, a rope's length). Otherwise "not yet testable: nothing in the means says what stops it".
   - **The three verdicts.** Met; not met, with what was found and the cause; not yet testable, with why. In a domain, a figure or means left `?` reads "each design's".

**What the report prints.** A section `movement, <state>`, after the boxes of that state. One header line per joint gives two verdicts, **freedoms** and **limits**. Under it come the intent, one line per axis with "found", its verdict and its causes, any extra freedom found, the stops, and notes. The notes are: held more than once, one-sided holds, ties not judged.

**The owner's line of 19:02.** Where a derivation finds a freedom between two parts that no `moves` covers, it is listed as an open question: "`X` is free to <freedom> against `Y`, by <cause>; say what it is meant to do (`moves`)". It is not refused (Law 12). Whether it keeps the design from standing fixed is open question 6.

### The movement part of the report, in full, for each fixture

**F1, the design.**

```
movement, when deployed
  proa.beam-fold, ama-beam against pod-beam: freedoms met
    intends    1 freedom: fold, along a path from deployed to folded; held here, at deployed
    fold       held; found held: met
               because `proa.fold-sockets`, journal in bore, 4 off, their axes parallel along the pod beam's length:
                 together they leave only the slide along that length
               and `proa.fold-clamps`, clamp, 4 off, engaged: they take that slide
    released   `proa.fold-linkage`
    note       held more than once: each clamp alone takes what the sockets leave; 3 more than needed
    places     ama-beam on the pod beam's right from its left, as the intent says; the sockets place it there too: the same

movement, when folding
  proa.beam-fold, ama-beam against pod-beam: freedoms not yet testable; limits not yet testable
    intends    1 freedom: fold, along a path from deployed to folded; free here
    fold       free; not yet testable: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama on its side …")
    released   `proa.fold-sockets`, `proa.fold-clamps`
    stops      deployed and folded: from the intent alone; a linkage's path is not traced

movement, when folded
  proa.beam-fold, ama-beam against pod-beam: freedoms not yet testable
    intends    1 freedom: fold, along a path from deployed to folded; held here, at folded
    fold       held; not yet testable: `proa.fold-linkage` is still considered; nothing else engaged holds it
    released   `proa.fold-sockets`, `proa.fold-clamps`
    places     ama-beam on the pod beam's top from its bottom, turned 90 deg about the pod beam's length, as the intent says;
               nothing in the means places it
```

**F1, the domain** (no means lines):

```
movement, when deployed
  proa.beam-fold, ama-beam against pod-beam: freedoms each design's
    intends    1 freedom: fold, along a path from deployed to folded; held here, at deployed
    fold       held; each design's: the domain gives no means
```

**Nothing engaged.** F1 with a state `launching` in which all three connections are released:

```
movement, when launching
  proa.beam-fold, ama-beam against pod-beam: freedoms not met
    intends    1 freedom: fold, along a path from deployed to folded; free here
    found      6 free: the ama beam is not attached to the pod beam: not met, 6 found, 1 intended
    released   `proa.fold-sockets`, `proa.fold-clamps`, `proa.fold-linkage`: nothing engaged
```

A joint with **no connection at all** between its parts reads otherwise: "nothing joins them: no means said: not yet testable". The difference is the owner's: what is let go is a fact, and what is not said is not.

**F2, an intent with no means.**

```
movement, every state
  drive.azimuth, duct against pod: freedoms not yet testable
    intends    1 freedom: steer, turns about the pod's height, all round
    steer      free; not yet testable: no means said: `drive.duct-mount` places the duct and says no interface
    stops      all round: none to find
```

**F3.**

```
movement, when orienting
  head.first-swivel, body against ram: freedoms met; limits met
    intends    1 freedom: a, turns about the ram's height, all round; free here
    a          free; found free, turns about the ram's height: met
               because `head.first-ring`, journal in bore about the ram's height: leaves the turn about it and the slide along it
               and `head.first-seat` and `head.first-retainer`, shoulder on face, each one way only, opposed: together take the slide
    released   `head.first-clamp`
    stops      all round: nothing in the means stops it: met
  head.second-swivel, spindle-carrier against body: freedoms met; limits met
    intends    1 freedom: b, turns about the body's height tilted 45 deg toward its length, all round; free here
    b          free; found free, turns about the body's height tilted 45 deg toward its length: met
               because `head.second-ring`, journal in bore about that axis: leaves the turn and the slide; its shoulders take the slide
    released   `head.second-clamp`
    stops      all round: met
  ram to spindle-carrier, in series: 2 freedoms, a then b; b's axis turns with a, being said against the body

movement, when vertical
  head.first-swivel, body against ram: freedoms met
    intends    1 freedom: a, turns about the ram's height, all round; held here, set 0 deg
    a          held; found held: met
               because `head.first-ring` leaves the turn and the slide; `head.first-seat` and `head.first-retainer` take the slide;
               `head.first-clamp`, clamp, engaged: takes the turn
    set        0 deg: from the intent; a clamp holds where it is set and gives no figure
  head.second-swivel, spindle-carrier against body: freedoms met
    intends    1 freedom: b, … ; held here, set 0 deg
    b          held; found held: met
               because `head.second-ring` leaves the turn; `head.second-clamp`, clamp, engaged: takes it
    where      `head.second-ring` lands on a face the brief cannot name (the body's face inclined 45 deg):
               its footprint is not matched, and the spindle carrier is not placed

(horizontal and compound read as vertical, with their own settings: 0 and 180 deg, 30 and 90 deg)
```

**F3, the boxes.** These lines are in the boxes section, and the movement lines are the same in every set state:

```
boxes, when horizontal
  head.body              as when vertical
  turned                 b set 180 deg about an axis tilted 45 deg: as a whole a quarter-turn arrangement
                         (the spindle's down becomes the body's −length): it could be placed
  not placed             head.spindle-carrier: `head.second-ring` lands on an inclined face, which the brief cannot name
boxes, when compound
  not placed             head.body: set 30 deg about the ram's height is not a quarter-turn; the boxes turn only by quarter turns
```

**F4.**

```
movement, when hoisted
  rig.hoist, sail against mast: freedoms met; limits met
    intends    1 freedom: luff, slides along the mast's height, stops 0 mm and 5800 mm; held here, set 5800 mm
    luff       held; found held: met
               because `rig.luff-track`, slideway: leaves the slide along the mast's height, takes the rest
               it cannot drop: `rig.halyard-cleat`, rope on cleat, made fast: the run from the head to the cleat cannot grow;
                 through `rig.halyard-sheave` (rope over sheave: the run turns over it) and `rig.halyard-shackle`
                 (rope-end on eye: three turns); one way only: a rope pulls, it does not push
               it cannot rise: the head is at the top of `rig.mast.track`, 5800 mm, its upper end
    stops      0 mm and 5800 mm: the ends of `rig.mast.track`, 5800 mm long: met
    note       held up by the rope alone: it holds while the sail's weight keeps it in tension

movement, when lowered
  rig.hoist, sail against mast: freedoms met; limits met
    intends    1 freedom: luff, slides along the mast's height, stops 0 mm and 5800 mm; free here, set 0 mm
    luff       free; found free: met
               because `rig.luff-track`, slideway: leaves the slide
    released   `rig.halyard-cleat`: the rope runs; the halyard holds nothing
    set        0 mm: at the track's foot, its lower end, one way only: the sail rests on it
    reach      the halyard, 14000 mm, reaches from the cleat over the sheave to the head at 0 mm: 12000 mm needed: met
```

**F5.**

```
movement, every state
  shafts.cardan, output against input: freedoms met; limits not yet testable
    intends    2 freedoms: first-arm, turns about the input's width; second-arm, turns about the input's height;
               out of line at most 30 deg; carries the turn about the input's length
    first-arm  free; found free: met
               because `shafts.input-trunnions`, journal in bore, 2 off on one axis along the input's width:
                 leave the turn about it and the slide along it;
               `shafts.input-cups`, face on face, 2 off, opposed, each one way only: take the slide
    second-arm free; found free: met
               because `shafts.output-trunnions`, journal in bore, 2 off on one axis along the cross's other arm,
                 square to the first; `shafts.output-cups` take the slide
    carries    the turn about the input's length; found taken: met, carried through the cross
               because the two pairs of trunnions in series leave two turns, square to that length and to each other, and nothing more
    out of line  at most 30 deg; not yet testable: nothing in the means says where the yokes meet
    note       carried, not evenly: out of line, the output's turn runs ahead and behind the input's twice a turn; a tied movement, not judged
```

**F6.**

```
movement, when first
  box.select, clutch against shaft: freedoms met; limits not yet testable
    intends    1 freedom: travel, slides along the shaft's length, stops -8 mm and 8 mm, in steps; set here at -8 mm;
               carries the turn about the shaft's length
    travel     free; found free: met
               because `box.clutch-splines`, spline in spline along the shaft's length: leaves the slide
    carries    the turn about the shaft's length; found taken: met
               because `box.clutch-splines`: takes the turn: the clutch turns with the shaft
    set        -8 mm, a step: from the intent; what holds the clutch at its step is not said
    stops      -8 mm and 8 mm: nothing in the means says what stops it: not yet testable
  box.first-on-shaft, first-gear against shaft: freedoms met
    intends    1 freedom: turn, turns about the shaft's length, all round; held here
    turn       held; found held: met
               because `box.first-bearing`, journal in bore along the shaft's length: leaves the turn about it and the slide along it;
               `box.first-shoulders`, shoulder on face, 2 off, opposed: take the slide
               and, through `box.clutch`: `box.first-dogs`, dog in dog, engaged: the gear turns with the clutch;
               `box.clutch-splines`, spline in spline: the clutch turns with the shaft;
               so the turn the bearing leaves is taken: held
  box.second-on-shaft, second-gear against shaft: freedoms met; limits met
    intends    1 freedom: turn, turns about the shaft's length, all round; free here
    turn       free; found free: met
               because `box.second-bearing`, journal in bore: leaves the turn; `box.second-shoulders` take the slide
    released   `box.second-dogs`
    stops      all round: met

movement, when neutral
  box.select: as in first, set 0 mm
  box.first-on-shaft: freedoms met; limits met. turn free, found free: `box.first-bearing` leaves the turn; released `box.first-dogs`
  box.second-on-shaft: freedoms met; limits met. turn free, found free: `box.second-bearing`; released `box.second-dogs`

movement, when second
  the mirror of first: set 8 mm; box.second-on-shaft held through `box.second-dogs` and `box.clutch-splines`; box.first-on-shaft free
```

**An intent the means contradicts: a taper said to slide.** Under the board's table, a taper said to turn is **met**, so it is no contradiction (open question 3). A taper said to slide is one:

```
movement, every state
  mill.feed, tool against spindle: freedoms not met
    intends    1 freedom: feed, slides along the spindle's height, stops 0 mm and 120 mm
    feed       free; found taken: not met
               because `mill.tool-taper`, taper in taper: leaves only the turn about its axis, along the spindle's height;
               the slide along it is taken: the cone seats it
    found      the turn about the spindle's height, free, not intended: not met
               because `mill.tool-taper`, taper in taper: leaves the turn
```

---

## Answer 4 — What becomes of today's words

| today | becomes | how |
|---|---|---|
| `:allows` on `connect` (and on its state lines) | **gone** | replaced by `moves <connection> :freedoms n [:when <state>]` and an `axis` line; the movement in a state is derived, not asserted |
| `:allows` on an interface (`define … :kind interface`) | **gone** | an interface's movement is its kind's row in the table; `:offers` is the cause |
| `:about` | **reworded** | on an interface: the axis of its geometry (a round interface's axis), in its own part's `length`, `width` or `height`; with `:turned`: unchanged, the brief's x, y or z, a placement |
| `:turned … :about` | **kept** | how a part stands in a state: a placement in quarter-turns, as today; also the slot of a path's position line |
| `:released` | **kept** | the means layer: let go in that state, it takes nothing; the verdict names it under "released" |
| `require … :locked-to` | **kept, reworded** | judged by the derivation (0 freedoms found between the two, every way); its not-met line names the freedom and its cause ("free to turn about the hull's length, by `fold`, hinge on hinge"), not an asserted word |
| the match check's "movement each permits" | **reworded** | the two kinds pair by the table, and the pair is the cause; the line "each line of the click allows nothing its sides do not" goes with `:allows` |
| realise's "free to move" | **reworded** | read from the intent: an axis not held in that state; the cause from the derivation |

**The counts.** In tracked files, `:allows` occurs **178 times**. Outside receipts and the governing docs it occurs **100 times**:

| where | uses |
|---|---|
| `briefs/` (the owner's): `proa.cad`, `proa-20.cad`, `toolroom-lathe.cad` | 13, 13, 8 |
| `domains/`: `proa_v1`, `proa_v2`, and the untracked `proa_v3` | 3, 3, 3 |
| `examples/proa/proa-brief.cad` (frozen) | 3 |
| `crates/cad-vocab/tests/toolroom-lathe-brief.cad` (frozen) | 8 |
| test sources: `conceptual_brief.rs`, `brief_interfaces.rs`, `brief_domain.rs`, `realise.rs`, `brief_inside.rs`, `brief_variations.rs`, `cad-mcp/tests/stdio.rs` | 15, 9, 6, 4, 2, 1, 1 |
| `brief.rs` and `pack/brief.dsl` | 4, 4 |

I could not reproduce the prompt's 124 by any cut (deviation 2). Separately, 22 assertion lines in eight test files read today's report words "allows …" or "free to move". `:turned` occurs 84 times and `:released` 65; neither changes.

**The two frozen briefs**, the 11 lines:

- `proa-brief.cad`, lines 70, 80 and 86: `connect proa.<x>-sockets :allows turn :about z :when folding`. Each becomes:
  ```
  moves proa.<x> :freedoms 1 :when folding
  axis proa.<x>.swing :turns-about height :stops ? ?
  ```
  The `:turned` lines (73, 81, 89) and the `:released` lines (101, 102) stay as written.
- The lathe's 8 lines become `moves <connection> :freedoms 1 [:when orienting]` and `axis … :slides-along length` (from `:about x`) or `:turns-about height` (from `:about z`).
  - The x/y/z to length/width/height mapping is the `:against` part's own, unturned on the bed.
  - The connection keeps its name, so no `realise` line changes.

**Changed.**

- 11 lines are rewritten (two to three lines each), and their prints change:
  - each connection line loses ", turn about z when folding";
  - a `movement` section appears, and with no interfaces it reads "no means said: not yet testable";
  - `stops ? ?` adds open questions.
- Tests: about 38 `:allows` lines and 22 assertions move.
- `examples/proa` is a corpus design. Its brief makes nothing on the board, but its realise verdicts are read from movement, so its recorded facts must be shown unchanged or re-recorded on both kernels (rule 20b).
- Appendices F and G are regenerated (rule 20a).
- The owner's briefs and domains (43 lines) are the owner's to rewrite. A session can propose the text, not write the files.

**Left, with the old word still read.**

- `:allows <m> :about <a>` is read as `moves <that connection> :freedoms 1` plus an axis of kind m about a's extent, with stops not said.
- To keep bytes, it prints exactly as today, and no `movement` section appears unless the brief writes a `moves` line.
- A `moves` on a pair whose connection also says `:allows` is refused: "say it once: `moves`".
- **Cost:**
  - Two paths stay in code, `moves_in` beside the derivation.
  - Old briefs keep the unremarked contradiction (fact 3).
  - The gloss carries "old word".
  - A later ruled item still has to make every change listed under "Changed".
- **Benefit:** S1 to S6 can land with every frozen brief byte for byte.

I would build it "left", and change the frozen briefs in the last slice once the owner has seen the before and after prints. That is the owner's call (open question 5).

---

## Answer 5 — What the engine cannot do

| case | how it is reported | where |
|---|---|---|
| a linkage's path (F1) | "not yet testable: a linkage's path is not traced"; the positions at its stops are placed from the intent's position lines and compared with what the means places where it does | the reporting is in S4 and S6; tracing a path is a carried row (tied movements) |
| counting the freedoms of a closed loop (three or more parts in a ring, such as a four-bar) | "not counted: a closed loop through `a`, `b`, `c`" and not yet testable; parallel ways between the same two parts and chains in series are counted | series-parallel in S4; a general loop is a carried row |
| over-constraint (four sockets and a hinge) | not a fault: "held more than once: <n> more than needed", the sum of what each takes less what all take; the verdict is unchanged | S5 |
| angles the boxes cannot turn to (F3) | the settings along a chain are composed into one turn; where that is a signed permutation (F3 horizontal: 180° about the 45° axis) the box could be placed; otherwise "not placed: <setting> is not a quarter-turn …". The movement verdict does not depend on it. | S6 |
| a face that is not one of a box's six (F3) | the intent needs no face (`:tilted :toward`); the means says the interface's axis with `:about … :tilted … :toward` and leaves out `:on`; the derivation runs, the footprint match and the landing are "not said: an inclined face", and what it carries is not placed | the axis is in S1; a face of its own is a carried row |
| a rope has no box | a rope's part is not placed; its length is read from its envelope's length for reach | S5 (reach); a rope's shape is not modelled |
| a stop with no cause in the means | "nothing in the means says what stops it: not yet testable" | S5, until a stop kind is passed |

---

## Answer 6 — Slices for a build

One test file carries the fixtures, `crates/cad-vocab/tests/brief_movement.rs`, with its briefs beside it in `crates/cad-vocab/tests/movement/*.cad`. They are not under `examples/` (rule 20b). The gate is check-step on every slice commit and check-item once before the receipt.

| slice | what | test files | proves |
|---|---|---|---|
| **S0** | the six fixtures, the contradiction and the nothing-engaged brief, written as above; red tests asserting the reports printed here | `brief_movement.rs` | red |
| **S1** | the words `moves` and `axis` in `pack/brief.dsl`, with gloss and example; reader and refusals (`:freedoms` over 6; more axes than freedoms; `:all-round` on a slide; `:stops none none` on a turn; a unit unlike the kind; a path's stops not states; a `:set` on a path; `:in-steps` with no `:set`); intent printed; "no means said" | `brief_movement.rs`, `brief_words.rs` | F2 green; Appendices F and G regenerated |
| **S2** | the table for the ten kinds as it stands in cad-board (`Mating`: leaves, takes, one way only, ties), read once in the brief, as `mates_with` is | `crates/cad-board/tests/mate_freedoms.rs` | the table equals `Mating::joint` for every existing pair, or the slice halts |
| **S3** | only the kinds the owner passes, as `InterfaceKind` and `Mating` rows; `:offers` accepts them | `mate_freedoms.rs`, `brief_interfaces.rs` | `:offers hinge` reads |
| **S4** | the derivation: engaged per state, series-parallel, verdict lines with causes; released, considered, plain connection, nothing engaged; carries | `brief_movement.rs` | F1 (movement), F3 (movement), F5, F6, the contradiction, nothing engaged |
| **S5** | limits and notes: stops from a slideway's ends, a rope's reach, one way only, held more than once | `brief_movement.rs` | F4 |
| **S6** | the boxes from the intent: settings composed and placed where they are a signed permutation; a path's positions placed and compared | `brief_movement.rs`, the existing boxes tests | F3's boxes; F1's folded place |
| **S7** | as the owner rules on `:allows`: `:locked-to`, the match and realise read the derivation; the frozen briefs changed or the old word kept | `conceptual_brief.rs`, `brief_interfaces.rs`, `brief_domain.rs`, `realise.rs`, `brief_inside.rs`, `brief_variations.rs`, `cad-mcp/tests/stdio.rs`, `cad-engine/tests/proa_platform.rs` | the ruled prints |
| **S8** | the owner's 19:02: a freedom found that no `moves` covers is an open question | `brief_movement.rs` | — |

The derivation lives in a new module, `crates/cad-vocab/src/brief/movement.rs` (`pub(crate)`, its seam a single function). The table stays in cad-board (rule 16).

**What could break.**

- The frozen briefs' bytes; the corpus facts through `examples/proa`'s realise verdicts; `proa_platform`.
- cad-vocab's function budget (121), and the module ceilings: `brief.rs` is over 5,000 lines and `boxes.rs` near 3,000, so the module is new, not grown into either.
- The cad-board ratchet when `InterfaceKind::ALL` grows.
- Appendix G, which the step gate does not check (rule 20a).
- Float tolerance in the rank of the six-vectors.
- Clippy's denials on indexing and arithmetic, in six-by-six arithmetic.

**Stop conditions I would set.**

1. Before S7's ruling, any frozen brief, either proa design, the lathe's brief or the proa's domain reads differently.
2. Any corpus fact differs.
3. A fixture's verdict needs a solver or iteration, not rank and intersection.
4. A fixture's printed report cannot be produced as this receipt prints it without a word that is not here.
5. A kind is needed that the owner has not passed.
6. The new table disagrees with `Mating::joint` on an existing pair (bolt circles; tapers).

---

## Answer 7 — The carried rows

- **Movements tied together** (a leadscrew, gears, a cardan's uneven carry, a linkage's path). These attach as an `axis` slot naming another axis and a ratio or lead (`:tied-to <axis> :by <ratio>`). The table's "ties" column already holds the threaded, gear and dog rows as causes.
- **Positions that are steps.** F6 needs them, so `:in-steps` is proposed here. What stays carried is steps at a pitch with no state for each (a Hirth coupling every 2.5°): `:in-steps :every 2.5 deg` on the `axis` line.
- **What holds or drives a freedom in each state.** This attaches to an axis's state line: `:held` says it is held, and the means' engaged cause says by what. A driver (a motor, a handwheel, a winch) would be `:driven-by <node>` on the same line.
- **A face that is not one of a box's six.** This attaches to an interface's `:on`, as a face with `:tilted :toward`. The landing and the footprint match would read it.
- **The boxes turn only by quarter turns.** This attaches to S6's composition: a box at any angle is drawn as its enclosing box, marked turned.

---

## Files

- `receipts/inbox/cad-core-098.md` (new). No other file was changed.

## Tests

No gate was run, as the prompt says. On scratch briefs in `/tmp/cad098`, the built `check_brief` gave the six facts listed under Done.

## Deviations (with reasons)

1. **The prompt was extended mid-session** with F5, F6 and the owner's 19:02 line, and all three are carried through answers 1 and 3. Because F6 needs steps, `:in-steps` is proposed here instead of carried.
2. **The prompt's figure of 124 corpus uses is not reproduced.** I give my own count and its breakdown (answer 4).
3. **I read beyond the named files to count, and to confirm that `axis` and `moves` are not words in any pack.** I read the pack word list, the frozen briefs' `:allows` lines, the board's `MateKind` freedom table, and `crates/cad-vocab/tests/brief_domain.rs` to identify the two frozen briefs. I wrote nothing outside the receipt.

## Open questions

1. Pass the form: the verbs `moves` and `axis` and their slots, and the direction said in the `:against` part's own length, width and height.
2. Pass the table of causes and the seven proposed kinds: hinge, slideway, spline, clamp, eye or rope-end, rope with sheave, and cleat. Say whether a stop kind is wanted now.
3. Taper in taper: keep the board's revolute reading, or read a seated self-holding taper as fixed?
4. Bolt circles and bolt patterns: keep the holes-alone reading (the slide along the bolts left), or read "bolted" as rigid?
5. The frozen briefs: change them in S7, or keep `:allows` read as it is until a later item?
6. The owner's 19:02 line: is a freedom found that no `moves` covers an open question only, or does it also keep the design from standing fixed?
7. A plain connection with no interfaces: "no means said" for movement while it still places the box and, unless a `moves` covers the pair, `:locked-to` reads it as rigid as today. Is that right?
8. Dogs and gears: the board counts them against the world (they remove nothing); the verdict reads the relative turn as taken. Confirm the two readings may stand side by side.
9. `:about` on an interface: move it to the part's own length, width and height, leaving x, y and z to `:turned`?

## R/T

9 open questions raised · halt no · A.12 bumps 0 · Appendix B checks 0.

## Cleanup

I removed `/tmp/cad098`, the scratch briefs (a few kB). Nothing else needed cleaning, and no database or `target/` was touched.
