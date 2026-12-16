# Receipt: cad-core-099 — ENTRY, design only: how a joint moves, restated function then noun

## ID

cad-core-099, entry for row T9.6, restating cad-core-098's surface. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-098" (2026-12-16), with the owner's 20:11 answers on the four held questions, which landed as commit 23a5fa3 while this session was reading. They are taken into account below: the seven kinds pass provisionally; a taper driven home is fixed and a bolted joint rigid; a freedom found with no stated intent keeps a design from standing fixed; the frozen briefs read the old word until the last slice.

Branch `main`. HEAD was d39b77a at the prompt and 23a5fa3 when the receipt was written. Nothing was built and no gate was run. One commit: this receipt, committed by path. **Not pushed**, as the prompt says.

## Done

**No stop condition is met.** Everything in 098 can be said with `connect`, `define`, `limit` and `require`, and no verb is added. The two verbs 098 proposed, `moves` and `axis`, are gone.

- **The joint is a `connect`.** It is the one connection between a pair that says `:freedoms`. One new slot.
- **A freedom is a noun**: `define <joint>.<name> :kind freedom`. It is the one new kind. How it goes uses `:about` or `:along` (both existing slot names, widened), `:tilted … :toward`, `:all-round` and `:in-steps`. `:along path` covers a movement with no axis.
- **Its stops are `limit` lines** on the freedom: `:at-most` and `:at-least`, one bound to a line, as today, so a one-sided stop is just one line. A path's stops are `:from <state> :to <state>`.
- **The pair's own limits are two measures every joint has**, `<joint>.distance` and `<joint>.angle`. `limit` bounds them as it bounds `external-envelope.width`.
- **Set and held in a state are `require`**: `:set <figure>` and `:held`, each one condition, as today's rule wants.
- **A freedom taken that carries motion through** is a freedom noun required `:held` with no `:when`, that is, in every state. No slot is added for it.
- **A path's end positions** are the joint's own position lines, the `connect <joint> :on … :from … [:turned …] :when <state>` that exists today.

098's three layers, table of causes, derivation and reports stand. Only their words change, and the changes are listed in answers 4 and 6.

### What I measured

Scratch briefs in `/tmp/cad099`, checked with the built `target/test-release/examples/check_brief` (built 17:23 today):

1. **Several connections between one pair.** Three plain connections from `ama-beam` to `pod-beam`: the first with a position line `:when deployed` and one `:turned 90 deg :about x :when folded`, the second landing in every state, the third with no landing.
   - The boxes print `places proa.beam-fold`, `closes proa.fold-clamp` (deployed), `misaligned proa.fold-clamp` (folded), and `not placed proa.fold-linkage: where it lands is not said yet`, the last also an open question.
   - So today the first connection that lands places the part, and the others are checked against it. The joint's position lines use this as it stands (answer 3).
2. **A node under a connection's path is refused**: "its parent `proa.beam-fold` is not defined above it". A freedom's parent is new (answer 1).
3. **`limit proa.beam-fold :at-most 30 deg` is refused**: "`:at-most` is a length … not an angle". `limit` is widened to angles only on a freedom about a direction and on `<joint>.angle`.
4. **`:about length` on an interface is refused today** ("names a axis: x, y, z"). The ruler's ruling moves it to length, width and height, and the fixtures below use the ruled form.
5. **`require … :locked-to … :clear-of …` is refused**: "a requirement states one condition … two are two requirements, a line each". So `:set` and `:held` are two lines (answer 1).
6. **Where the verdicts print today.** A `limit` or `require` verdict prints in `boxes, <state>`, echoing its statement (`met  require proa.ama-beam :locked-to proa.pod-beam :when deployed: nothing between them is free to move in this state`). The movement prints in answer 4 keep that echo.

---

## Answer 1 — The form

### The four functions, as widened

```
connect <a> :to <b> :as <name> … :freedoms <0..6 | ?>
    ; new slot :freedoms, on the line that makes the connection only; a plain connection or a click

define <joint>.<name> :kind freedom  ( :about <dir> | :along <dir> | :along path )
                      [:tilted <angle> :toward <extent>] [:all-round] [:in-steps]
    ; new kind freedom; :about and :along widened (below); new slots :tilted :toward :all-round :in-steps
    ;   (:tilted and :toward also on an interface, which 098 used for F3's inclined seat)

limit <joint>.<freedom> :at-most <figure> | :at-least <figure>  [:when <state>]
limit <joint>.<freedom> :from <state> :to <state>                  ; a freedom along a path only
limit <joint>.distance  :at-most <length> | :at-least <length>  [:when <state>]
limit <joint>.angle     :at-most <angle>                        [:when <state>]
    ; new subjects: a freedom, and the two measures every joint has; :at-most and :at-least take an angle where the subject is one;
    ; new slots :from :to on a path

require <joint>.<freedom> :held        [:when <state>]
require <joint>.<freedom> :set <figure> [:when <state>]
    ; new subject: a freedom; new slots :held (a flag) and :set; one condition to a line, as today
```

`<dir>` is `length`, `width` or `height` **of the part at the joint's `:to` end**, as that part stands. So F3's second swivel turns with the first: its direction is said against the body, and the body turns. Where the `:to` end is an assembly or a capability, the direction is that of the part that carries the joint there (`:carried-by`). Where nothing carries it, the direction is each design's (in a domain) or not yet testable.

A freedom's zero, for `:set` and for its limits, is where the moving part stands as its landing places it. That is the joint's own position line, or else the means that places it.

### Glosses (each the gloss the pack would carry)

| word, slot or name | gloss |
|---|---|
| `connect … :freedoms` | how many of the six freedoms between the two parts the joint leaves: 0 rigid, 6 free but for its limits, `?` not decided; said, it makes the connection a joint, and each freedom is defined under it; not said, the connection is read as today, rigid unless it allows |
| `define … :kind freedom` | one of the six freedoms of the joint it is defined under, by its own name: how it goes (about a direction of the part the joint goes to, along one, or along a path with no axis), and whether it goes all round or in steps; its stops are `limit` lines, and where it is set or held in a state, `require` lines; required held in every state, it is one the joint takes, named because motion passes through it |
| `:about <dir>` (on a freedom) | it turns about this direction of the part the joint goes to |
| `:along <dir>` (on a freedom) | it slides along this direction of the part the joint goes to |
| `:along path` | it goes along a path that has no axis (a linkage's), from one position to another |
| `:tilted <angle> :toward <extent>` | the direction leans from the one named, by this angle, toward another extent of the same part |
| `:all-round` | a turn with no stop either way: it goes round and round |
| `:in-steps` | it rests only where a `require … :set` puts it, never between |
| `limit <freedom> :at-most / :at-least` | a stop of the freedom: as far as it goes that way, in its own unit, degrees about and millimetres along; one stop to a line, so a stop on one side alone is one line |
| `limit <freedom> :from <state> :to <state>` | a path's two ends: the positions the joint stands in at those states |
| `<joint>.distance` | the distance between the joint's two ends, where its means makes them fast: a rope's at most, a strut's at least |
| `<joint>.angle` | the angle between the two parts the joint joins, in any direction: how far it works out of line |
| `require <freedom> :held` | it does not move in the state `:when` names, or in every state; the means says what holds it |
| `require <freedom> :set <figure>` | it stands at this figure in the state `:when` names |

### Every slot: three lines, the s-expression, read aloud, and what a new reader would take

A line already *is* a function applied to its arguments. The s-expression only adds the brackets, keyword then value, as a Lisp keyword call would have them. That is the owner's point, and it is why no line needs reshaping to be written that way.

Where the six fixtures hold fewer than three uses of a slot, I say so. I complete the three with 098's illustrative lines, marked *(098, not a fixture)*, rather than invent fixture content.

**`connect … :freedoms`**

1. F1: `connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1`
   - `(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1)`
   - "Connect the ama beam to the pod beam as the beam fold, leaving one freedom."
   - A new reader takes: the ama beam is joined to the pod beam by a joint called the beam fold, and it can still move one way.
2. F5: `connect shafts.output :to shafts.input :as cardan :freedoms 2`
   - `(connect shafts.output :to shafts.input :as cardan :freedoms 2)`
   - "Connect the output shaft to the input shaft as the cardan, leaving two freedoms."
   - A new reader takes: the output hangs off the input and can still move two ways.
3. F6: `connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1`
   - `(connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1)`
   - "Connect the clutch's splines to the shaft's splines as the select, leaving one freedom."
   - A new reader takes: the clutch sits on the shaft's splines and can move one way. That it slides and does not turn is what its freedom line says.

**`define … :kind freedom` with `:about`**

1. F2: `define drive.azimuth.steer :kind freedom :about height :all-round`
   - `(define drive.azimuth.steer :kind freedom :about height :all-round)`
   - "Define steer, of the azimuth, a freedom about the pod's height, all round."
   - A new reader takes: the duct can turn about the pod's up direction, endlessly. A new reader may take "height" for the world's up. The gloss says it is the pod's, and the report prints "the pod's height", so the report reads plainly where the line is terse (as in 098).
2. F3: `define head.first-swivel.a :kind freedom :about height :all-round`
   - `(define head.first-swivel.a :kind freedom :about height :all-round)`
   - "Define a, of the first swivel, a freedom about the ram's height, all round."
   - A new reader takes: the body turns on the ram about the up direction, the machine's A axis.
3. F5: `define shafts.cardan.first-arm :kind freedom :about width`
   - `(define shafts.cardan.first-arm :kind freedom :about width)`
   - "Define first-arm, of the cardan, a freedom about the input's width."
   - A new reader takes: the output can rock about a line across the input.

"About" is the machinist's word for a turn ("rotation about Z") and "along" for a slide ("travel along X"). So the kind of movement is said by the slot, and no `turn` or `slide` value is needed.

**`define … :kind freedom` with `:along <dir>`.** There are only two fixture lines.

1. F4: `define rig.hoist.luff :kind freedom :along height`
   - `(define rig.hoist.luff :kind freedom :along height)`
   - "Define luff, of the hoist, a freedom along the mast's height."
   - A new reader takes: the sail slides up and down the mast.
2. F6: `define box.select.travel :kind freedom :along length :in-steps`
   - `(define box.select.travel :kind freedom :along length :in-steps)`
   - "Define travel, of the select, a freedom along the shaft's length, in steps."
   - A new reader takes: the clutch slides along the shaft and rests only at set places.
3. *(098, not a fixture: the frozen lathe's carriage, as 098 answer 4 rewrote it)* `define lathe.carriage-ways.feed :kind freedom :along length`
   - `(define lathe.carriage-ways.feed :kind freedom :along length)`
   - "Define feed, of the carriage ways, a freedom along the bed's length."
   - A new reader takes: the carriage slides along the bed.

`:along` already exists on `define`: a row of several off is spaced `:along` the product's length, width or height. On a freedom the word means the same, a direction along an extent, but the frame is the `:to` part's. `:off` and `:spaced` are refused on a freedom, so the two uses never meet on one line.

**`define … :kind freedom :along path`.** There is one fixture line, in F1's design and its domain alike.

1. F1: `define proa.beam-fold.fold :kind freedom :along path`
   - `(define proa.beam-fold.fold :kind freedom :along path)`
   - "Define fold, of the beam fold, a freedom along a path."
   - A new reader takes: the ama beam moves one way, but not about or along one line; something guides it (a linkage).
2. *(098, not a fixture)* `define car.door-hinge.swing :kind freedom :along path`, a four-bar door hinge.
   - "Define swing, of the door hinge, a freedom along a path."
3. No third is offered: the fixtures have one linkage.

**`:tilted … :toward`.** There are two fixture lines, both F3, and the second is on an interface.

1. F3: `define head.second-swivel.b :kind freedom :about height :tilted 45 deg :toward length :all-round`
   - `(define head.second-swivel.b :kind freedom :about height :tilted 45 deg :toward length :all-round)`
   - "Define b, of the second swivel, a freedom about the body's height, tilted forty-five degrees toward its length, all round."
   - A new reader takes: an inclined rotary axis on the body, which goes round.
2. F3: `define head.body.seat :kind interface :offers bore :about height :tilted 45 deg :toward length`
   - `(define head.body.seat :kind interface :offers bore :about height :tilted 45 deg :toward length)`
   - "Define the seat of the body, an interface, offering a bore about its height, tilted forty-five degrees toward its length."
   - A new reader takes: a round seat on a face that leans at 45°.
3. F3 as restated here: `define head.body.second-clamp :kind interface :offers clamp :about height :tilted 45 deg :toward length`
   - "Define the second clamp of the body, an interface, offering a clamp about its height, tilted forty-five degrees toward its length."
   - A new reader takes: the clamp ring sits on the same inclined seat. (098 left this line's axis unsaid. I added it so the clamp's axis is said where it is.)

**`:all-round`**

1. F2 steer, above.
2. F3 `a`, above.
3. F6: `define box.first-on-shaft.turn :kind freedom :about length :all-round`
   - "Define turn, of the first gear on the shaft, a freedom about the shaft's length, all round."
   - A new reader takes: the gear spins freely on the shaft.

**`:in-steps`.** There is one fixture line: F6 travel, above.

- *(098, not a fixture)* A Hirth-indexed head: `define head.second-swivel.b … :in-steps`, each step a state with its `:set`.
- A third is not offered. Steps at a pitch with no state for each are still a carried row.

**`limit <freedom> :at-most / :at-least`**

1. F4: `limit rig.hoist.luff :at-least 0 mm`
   - `(limit rig.hoist.luff :at-least 0 mm)`
   - "Limit the hoist's luff at least nought millimetres."
   - A new reader takes: the sail goes no lower than its foot.
2. F4: `limit rig.hoist.luff :at-most 5800 mm`
   - "Limit the hoist's luff at most five thousand eight hundred millimetres."
   - A new reader takes: it goes no higher than 5.8 m up the mast.
3. F6: `limit box.select.travel :at-least -8 mm` (with its `:at-most 8 mm`)
   - "Limit the select's travel at least minus eight millimetres."
   - A new reader takes: the clutch slides no further than 8 mm toward the first gear.

**`limit <freedom> :from … :to …`.** There is one fixture line.

1. F1: `limit proa.beam-fold.fold :from deployed :to folded`
   - `(limit proa.beam-fold.fold :from deployed :to folded)`
   - "Limit the beam fold's fold from deployed to folded."
   - A new reader takes: the fold goes between those two positions and no further.
2. *(098, not a fixture)* `limit car.door-hinge.swing :from shut :to open`
   - "Limit the door hinge's swing from shut to open."
3. No third is offered.

**`<joint>.distance`.** There are no fixture lines, so these are 098's three illustrative lines, restated.

1. `limit rig.halyard-reach.distance :at-most 6200 mm` *(098: F4's rope taken alone, with `connect rig.sail :to rig.mast :as halyard-reach :freedoms 6`)*
   - `(limit rig.halyard-reach.distance :at-most 6200 mm)`
   - "Limit the halyard reach's distance at most six thousand two hundred millimetres."
   - A new reader takes: the sail's head can be no further than 6.2 m from where the rope is made fast.
2. `limit dinghy.painter.distance :at-most 8 m`
   - "Limit the painter's distance at most eight metres."
   - A new reader takes: the boat is tied on, and drifts at most 8 m.
3. `limit rig.vang.distance :at-least 900 mm`
   - "Limit the vang's distance at least nine hundred millimetres."
   - A new reader takes: a strut that keeps the boom off the mast.

**`<joint>.angle`.** There is one fixture line.

1. F5: `limit shafts.cardan.angle :at-most 30 deg`
   - `(limit shafts.cardan.angle :at-most 30 deg)`
   - "Limit the cardan's angle at most thirty degrees."
   - A new reader takes: the universal joint works up to 30° out of line, which is a machinist's "working angle".
2. *(not a fixture)* `limit car.cv-joint.angle :at-most 47 deg`
   - "Limit the CV joint's angle at most forty-seven degrees."
3. No third is offered.

**`require <freedom> :held`**

1. F1: `require proa.beam-fold.fold :held :when deployed`
   - `(require proa.beam-fold.fold :held :when deployed)`
   - "Require the beam fold's fold held when deployed."
   - A new reader takes: in use, the ama beam does not move.
2. F6: `require box.first-on-shaft.turn :held :when first`
   - "Require the first gear's turn on the shaft held when in first."
   - A new reader takes: in first gear, this gear turns with the shaft.
3. F6, a freedom taken: `require box.select.drive :held`
   - `(require box.select.drive :held)`
   - "Require the select's drive held."
   - A new reader takes: the clutch never turns on the shaft, so the drive passes through it. This is 098's `:carries`.

**`require <freedom> :set`**

1. F3: `require head.first-swivel.a :set 30 deg :when compound`
   - `(require head.first-swivel.a :set 30 deg :when compound)`
   - "Require the first swivel's a set at thirty degrees when compound."
   - A new reader takes: for compound angles, the head body is turned 30° on the ram.
2. F4: `require rig.hoist.luff :set 5800 mm :when hoisted`
   - "Require the hoist's luff set at five thousand eight hundred millimetres when hoisted."
3. F6: `require box.select.travel :set -8 mm :when first`
   - "Require the select's travel set at minus eight millimetres when in first."

### What I tried and did not propose

- **A path's ends on `define` (`define … :kind freedom :from deployed :to folded`).** This reads well. But the owner gives the stops to `limit`, and `:from`/`:to` on `define` are a measure's sides, which would mean two types on one slot of one verb. On `limit` they are new and mean only states.
- **A path's ends as `limit … :at-least deployed` / `:at-most folded`.** This does not read: "at least deployed" means nothing.
- **`:set` and `:held` on one line ("held at thirty degrees").** It is one sentence aloud. But today's rule, measured as fact 5, is one condition to a line, and a session does not re-rule. Two lines cost F3 six lines a joint. A single `:held-at <figure>` would be a third slot; I list it for the owner (open question 2).
- **`:carries turn :about length` as a slot on `connect`.** It is 098's, reshaped. It puts a freedom inside an argument when the ruling makes a freedom a noun, and a taken freedom is still one of the six. The noun with `require … :held` (every state) says it with no new slot.
- **`:turns-about` / `:slides-along` as 098's axis slots.** They are not needed: `:about` and `:along` say the kind by themselves.
- **`:all-round` as a `limit`.** "Limit steer all round" says the opposite of what it means. It is how a freedom goes, so it belongs on `define`.
- **`:stops none none` (098's F5 arms).** 098 both refused this on a turn and used it in F5. Here a turn bounded only by its joint's `.angle` limit is not asked for stops of its own (answer 5). 098's inconsistency goes.
- **The distance apart as a measure `define`d `:from <side> :to <side>`.** That works today for boxes. But a rope's ends are where its means makes them fast, not a box's sides, and no side-to-side measure is an angle. So the two are names every joint has, as `external-envelope` is every product's.

---

## Answer 2 — Where each thing of 098 now sits

| 098 | now | function and slot |
|---|---|---|
| the count of freedoms (`moves … :freedoms`) | the joint's line | `connect … :freedoms <0..6 \| ?>`, on the line that makes the connection |
| a turn (`axis … :turns-about`) | a freedom noun | `define <joint>.<n> :kind freedom :about <dir>` |
| a slide (`:slides-along`) | a freedom noun | `define … :kind freedom :along <dir>` |
| a path with no axis (`:follows-path`) | a freedom noun | `define … :kind freedom :along path` |
| a tilted direction | on the freedom, and on an interface | `define … :tilted <angle> :toward <extent>` |
| stops (`:stops a b`) | two limits, or one | `limit <freedom> :at-least a` and `limit <freedom> :at-most b`; `?` as today; the two are separate statements |
| all round | how it goes | `define … :all-round`; a `limit` on an all-round freedom is refused |
| steps | how it goes | `define … :in-steps`; each step is a `require … :set … :when <state>` |
| set in a state | a requirement | `require <freedom> :set <figure> :when <state>` |
| held in a state | a requirement | `require <freedom> :held :when <state>` |
| a freedom taken that carries motion through (`:carries`) | a freedom noun, held in every state | `define <joint>.drive :kind freedom :about length` and `require <joint>.drive :held` (no `:when`); not counted among `:freedoms` |
| a limit on the distance apart, one-sided (`:apart-at-most`, `:apart-at-least`) | a measure every joint has | `limit <joint>.distance :at-most <length>` (a rope) or `:at-least` (a strut); one line is one-sided, two lines both |
| a limit on the angle out of line (`:out-of-line-at-most`) | a measure every joint has | `limit <joint>.angle :at-most <angle>` |
| a path's end positions (`axis … :when <state> :on … :from … :at … :turned …`) | the joint's position lines, which exist today | `connect <joint> :on <face> :from <face> [:at x y] [:turned … :about …] :when <state>`; the ends are named by `limit <freedom> :from <state> :to <state>` |
| `moves … :when <state>` (moves only in that state) | one `require … :held` per other state | the count is the joint's in every state, and where it is held is `require`'s |
| `moves <connection>` (one connection is the joint) | the click says `:freedoms` itself | `connect <a>.<if> :to <b>.<if> :as <name> :freedoms n`: the click names the joint and is one of its means |

Nothing of 098 needs a fifth function.

---

## Answer 3 — What the four functions mean today, and how the old and new live together

**`connect`**

- **What it means today.** A plain `connect` between parts joins them and places the part it comes from by its landing (`:on`, `:from`, `:at`, `:turned`), in every state or `:when` one. A click joins two interfaces and places by their faces. With no `:allows` either is rigid. A connection's later lines on its path say `:released`, `:considered`, `:carried-by` and its position.
- **The joint.** A connection that says `:freedoms` is a **joint**. At most one connection between a pair (either way round) says it. A second is refused: "`proa.fold-clamps` joins the parts `proa.beam-fold` already joins as a joint: a pair has one joint; say its freedoms there".
- **How the other connections are known to be its means.** They are found, not named. 098's derivation already worked this way: every connection that holds in that state and lies on a way from the joint's one end to its other, directly or through other parts.
  - So in F1 the sockets, the clamps and the linkage are the beam fold's means, by their ends.
  - In F6 the clutch's splines are the means of both `select` and `first-on-shaft`, the second through the dogs.
  - No slot says "this click belongs to that joint". A connection may serve several joints, and saying it by name would be a second record of what the ends already say (Law 9).
- **A plain joint** (a `connect` between parts that says `:freedoms`) is intent only. It takes nothing and is never a means. Otherwise a plain line would read rigid and contradict its own count.
  - Its landing lines are the joint's positions: where the moving part stands in a state. They place the part exactly as today, first to land placing and the rest closing or misaligned (fact 1). So in F1 the sockets and clamps *close* on the joint's deployed position, which is 098's "the sockets place it there too: the same".
  - A state with no position for a plain joint is **not** an open question when the joint has a freedom free there. The boxes say "not placed: it moves along `proa.beam-fold.fold` here".
  - A plain joint whose parts its means place needs no landing at all (F4, F5).
- **A click joint** (a click that says `:freedoms`) is both the joint and a means. It places by its interfaces, as today.
- **Without `:freedoms`, a connection reads exactly as today**: rigid unless it `:allows`, placing by its landing, no movement section. Per the owner's 20:11 answer 4, `:allows` is read as it is until the last slice. A connection that says both `:freedoms` and `:allows` is refused: "say it once: `:freedoms`, and a freedom under it".

**`define`**

- **What it means today.** The product, a module, a node by `:kind` (assembly, part, alternative, state, interface), or a measure (no `:kind`, `:from <side> :to <side>`).
- **The new kind.** `:kind freedom` is new, and its parent is a joint, which is a connection's path and not a node. Today's "parent not defined above it" (fact 2) is widened for this one kind.
  - Under a connection that says no `:freedoms` it is refused: "`X` says no freedoms: say how many it leaves (`:freedoms 1`)".
  - `:about` and `:along` on a freedom are the slots of answer 1. `:off`, `:spaced`, `:envelope`, `:offers`, `:on` and `:at` are refused on a freedom.
  - The interface's `:about` moves to length, width and height (ruled). `:about` on a freedom takes the same values, of the `:to` part.
  - A freedom may not be named `distance` or `angle`, which are the joint's measures, as `external-envelope` is reserved under the product.
- No existing `define` reads differently. A measure still has no `:kind`, and every node kind is unchanged.

**`limit`**

- **What it means today.** It bounds a measure, `external-envelope.length/width/height` or a defined measure, at most or at least a length, one bound to a line, `:when` a state or in every drawn state.
- **Widened.** Its subject may be a freedom (bound in the freedom's unit, an angle about or a length along), `<joint>.distance` (a length) or `<joint>.angle` (an angle).
  - On a path freedom only `:from <state> :to <state>`, which is refused on anything else.
  - A unit unlike the subject's is refused, as fact 3 is today.
- Existing limits read the same. The new subjects did not exist, and the length rule on old subjects is untouched.

**`require`**

- **What it means today.** One condition to a line, judged from the boxes: `:locked-to`, `:clear-of` (with `:by`), `:bears-on`; or `:needs` with `:says`.
- **Widened.** Its subject may be a freedom, with `:held` or `:set`, each one condition.
  - The old three are refused on a freedom: "a freedom is held or set; `:locked-to` is between parts".
  - The new two are refused on a part: "a part is not set: set a freedom of its joint".
- **`:locked-to` and a joint.** Across a joint that says `:freedoms 1` or more, `:locked-to` reads the joint as free unless every freedom it leaves is required held in that state. It is then judged by the derivation, as 098 answer 4 said.
  - Across a `:freedoms 0` joint it reads rigid.
  - Across every connection that says no `:freedoms` it reads exactly as today.

**No brief written today reads differently.** Every new behaviour hangs on `:freedoms`, `:kind freedom`, a freedom subject or a joint's measure, and no brief today says any of these.

- **The owner's 20:11 answer 3.** A freedom found that no stated intent covers keeps the design from standing fixed. It is checked over the connections the derivation reads: the means of a joint, in a brief that states one.
- **Not applied yet to briefs with no joint.** A brief that states no joint is not derived, and it reads as today until the last slice, where the owner sees the before and after (answer 4 of 20:11).
- **Why this needs ruling.** Applied to today's briefs, the rule would turn every click whose sides leave a freedom (journal in bore) into an open question that unfixes the design. So it waits for the slice the owner keeps for that (open question 3).

---

## Answer 4 — The six fixtures in full, and two reports

The means lines use the kinds the owner passed provisionally at 20:11 and the interface `:about` in length, width and height (ruled). Neither is built.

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
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1
connect proa.beam-fold :on right :from left :when deployed
connect proa.beam-fold :on top :from bottom :turned 90 deg :about x :when folded
define proa.beam-fold.fold :kind freedom :along path
limit proa.beam-fold.fold :from deployed :to folded
require proa.beam-fold.fold :held :when deployed
require proa.beam-fold.fold :held :when folded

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
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold-linkage
connect proa.fold-linkage :considered "a linkage whose path turns the ama on its side as it swings over the pod"
connect proa.fold-linkage :released :when deployed
```

The domain holds the intent lines as written and no means lines. The fold-linkage's `:considered` is now on its own path line, as the reader requires today (measured in /tmp: on the making line it is refused). 098 wrote it on the making line.

**F2. An azimuth drive.**

```
define drive :kind product
define drive.pod :kind part :envelope 600 mm 600 mm 900 mm
define drive.duct :kind part :envelope 1200 mm 1200 mm 700 mm
connect drive.duct :to drive.pod :as azimuth :freedoms 1 :on bottom :from top :chosen "360 rotation of the ducted prop around the drive shaft; the interface not specified (owner, 2026-12-16)"
define drive.azimuth.steer :kind freedom :about height :all-round
```

098's separate `duct-mount` merges into the joint's own landing, which leaves one connection, plain, and the ruler's "no means said".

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

; intent
connect head.body :to head.ram :as first-swivel :freedoms 1
define head.first-swivel.a :kind freedom :about height :all-round
require head.first-swivel.a :set 0 deg :when vertical
require head.first-swivel.a :held :when vertical
require head.first-swivel.a :set 0 deg :when horizontal
require head.first-swivel.a :held :when horizontal
require head.first-swivel.a :set 30 deg :when compound
require head.first-swivel.a :held :when compound

connect head.spindle-carrier :to head.body :as second-swivel :freedoms 1
define head.second-swivel.b :kind freedom :about height :tilted 45 deg :toward length :all-round
require head.second-swivel.b :set 0 deg :when vertical
require head.second-swivel.b :held :when vertical
require head.second-swivel.b :set 180 deg :when horizontal
require head.second-swivel.b :held :when horizontal
require head.second-swivel.b :set 90 deg :when compound
require head.second-swivel.b :held :when compound

; means, first swivel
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

; means, second swivel, on the body's inclined face, which no :on can name
define head.body.seat :kind interface :offers bore :about height :tilted 45 deg :toward length
define head.spindle-carrier.spigot :kind interface :offers journal :about height
connect head.spindle-carrier.spigot :to head.body.seat :as second-ring
define head.body.second-clamp :kind interface :offers clamp :about height :tilted 45 deg :toward length
define head.spindle-carrier.clamp :kind interface :offers clamp :about height
connect head.spindle-carrier.clamp :to head.body.second-clamp :as second-clamp
connect head.second-clamp :released :when orienting
```

The second ring's two opposed shoulders are written as the first's, and are left out for length, as 098 did. In `orienting` no `:set` is said for either freedom: they are free, and the boxes stand at the landing (0 deg).

**F4. The proa's mast halyard.**

```
define rig :kind product
define rig.mast :kind part :envelope 150 mm 150 mm 7000 mm
define rig.sail :kind part :envelope 2500 mm 10 mm 5800 mm
define rig.halyard :kind part :envelope 14000 mm 8 mm 8 mm
define rig.hoisted :kind state
define rig.lowered :kind state

; intent
connect rig.sail :to rig.mast :as hoist :freedoms 1
define rig.hoist.luff :kind freedom :along height
limit rig.hoist.luff :at-least 0 mm
limit rig.hoist.luff :at-most 5800 mm
require rig.hoist.luff :set 5800 mm :when hoisted
require rig.hoist.luff :held :when hoisted
require rig.hoist.luff :set 0 mm :when lowered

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

**F5. A universal joint.**

```
define shafts :kind product
define shafts.input :kind part :envelope 600 mm 40 mm 40 mm
define shafts.cross :kind part :envelope 60 mm 60 mm 20 mm
define shafts.output :kind part :envelope 600 mm 40 mm 40 mm

; intent
connect shafts.output :to shafts.input :as cardan :freedoms 2
define shafts.cardan.first-arm :kind freedom :about width
define shafts.cardan.second-arm :kind freedom :about height
define shafts.cardan.drive :kind freedom :about length
require shafts.cardan.drive :held
limit shafts.cardan.angle :at-most 30 deg

; means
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

`:freedoms 2` counts first-arm and second-arm. The drive is taken (required held in every state) and is not counted.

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

define box.shaft.splines :kind interface :offers spline :about length
define box.clutch.splines :kind interface :offers spline :about length
define box.shaft.first-seat :kind interface :offers journal :about length
define box.first-gear.bore :kind interface :offers bore :about length
define box.shaft.second-seat :kind interface :offers journal :about length
define box.second-gear.bore :kind interface :offers bore :about length

; intent; the joints are clicks, so each is also one of its own means
connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1
define box.select.travel :kind freedom :along length :in-steps
define box.select.drive :kind freedom :about length
require box.select.drive :held
limit box.select.travel :at-least -8 mm
limit box.select.travel :at-most 8 mm
require box.select.travel :set -8 mm :when first
require box.select.travel :set 0 mm :when neutral
require box.select.travel :set 8 mm :when second

connect box.first-gear.bore :to box.shaft.first-seat :as first-on-shaft :freedoms 1
define box.first-on-shaft.turn :kind freedom :about length :all-round
require box.first-on-shaft.turn :held :when first

connect box.second-gear.bore :to box.shaft.second-seat :as second-on-shaft :freedoms 1
define box.second-on-shaft.turn :kind freedom :about length :all-round
require box.second-on-shaft.turn :held :when second

; the rest of the means
define box.shaft.first-shoulders :kind interface :offers shoulder :off 2
define box.first-gear.faces :kind interface :offers face :off 2
connect box.first-gear.faces :to box.shaft.first-shoulders :as first-shoulders
define box.clutch.first-dogs :kind interface :offers dog :on left
define box.first-gear.dogs :kind interface :offers dog :on right
connect box.clutch.first-dogs :to box.first-gear.dogs :as first-dogs
connect box.first-dogs :released :when neutral
connect box.first-dogs :released :when second
; the second gear the same: second-shoulders, and second-dogs released when first and when neutral
```

The connections 098 called `clutch-splines`, `first-bearing` and `second-bearing` are now the joints `select`, `first-on-shaft` and `second-on-shaft`.

### The movement report, F1, as printed

```
connections
  joint       proa.beam-fold, proa.beam.folding.ama-beam to proa.beam.folding.pod-beam: leaves 1 freedom, fold, along a path
              position when deployed, on its right from the left at 0 mm 0 mm
              position when folded, turned 90 deg about x, on its top from the bottom at 0 mm 0 mm
  …           (fold-sockets, fold-clamps, fold-linkage as today)

boxes, deployed
  …
  places            proa.beam-fold: proa.beam.folding.ama-beam
  closes            proa.fold-sockets
  closes            proa.fold-clamps

movement, when deployed
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: met
    fold        a freedom along a path, from deployed to folded; at deployed here; found held
                because `proa.fold-sockets`, journal in bore, 4 off, their axes along the pod beam's length:
                  together they leave only the slide along that length
                and `proa.fold-clamps`, clamp, 4 off, engaged: they take that slide
    met         require proa.beam-fold.fold :held :when deployed: found held
    met         limit proa.beam-fold.fold :from deployed :to folded: at deployed, placed by `proa.beam-fold`'s position
    released    `proa.fold-linkage`
    note        held more than once: each clamp alone takes what the sockets leave; 3 more than needed

boxes, folding
  …
  not placed        proa.beam.folding.ama-beam: it moves along `proa.beam-fold.fold` here

movement, when folding
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, free here: not yet testable
    fold        a freedom along a path, from deployed to folded; between them here;
                not yet testable: `proa.fold-linkage` is still considered ("a linkage whose path turns the ama …")
    not yet testable  limit proa.beam-fold.fold :from deployed :to folded: a linkage's path is not traced
    released    `proa.fold-sockets`, `proa.fold-clamps`

movement, when folded
  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: not yet testable
    fold        at folded here; not yet testable: `proa.fold-linkage` is still considered; nothing else engaged holds it
    not yet testable  require proa.beam-fold.fold :held :when folded: only `proa.fold-linkage` is engaged, and it is considered
    met         limit proa.beam-fold.fold :from deployed :to folded: at folded, placed by `proa.beam-fold`'s position
    released    `proa.fold-sockets`, `proa.fold-clamps`
    places      `proa.beam-fold` places the ama beam on the pod beam's top, turned 90 deg about x; nothing in the means places it
```

### The movement report, F6, as printed

```
connections
  joint       box.select, box.clutch.splines to box.shaft.splines, spline in spline: leaves 1 freedom, travel, along the shaft's length, in steps; takes drive
  joint       box.first-on-shaft, box.first-gear.bore to box.shaft.first-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round
  joint       box.second-on-shaft, box.second-gear.bore to box.shaft.second-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round

movement, when first
  box.select, clutch to shaft: leaves 1 freedom, free here: met
    travel      a freedom along the shaft's length, in steps; found free
                because `box.select`, spline in spline along the shaft's length: leaves the slide along it
    drive       a freedom about the shaft's length, taken; found taken
                because `box.select`, spline in spline: takes the turn: the clutch turns with the shaft
    met         require box.select.drive :held: found taken
    met         require box.select.travel :set -8 mm :when first: a step, within its limits
    not yet testable  limit box.select.travel :at-least -8 mm: nothing in the means says what stops it
    not yet testable  limit box.select.travel :at-most 8 mm: nothing in the means says what stops it
    note        at -8 mm: what holds the clutch at its step is not said
  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, held here: met
    turn        a freedom about the shaft's length, all round; found held
                because `box.first-on-shaft`, journal in bore along the shaft's length: leaves the turn about it and the slide along it;
                `box.first-shoulders`, shoulder on face, 2 off, opposed: take the slide;
                and through `box.clutch`: `box.first-dogs`, dog in dog, engaged: the gear turns with the clutch;
                `box.select`, spline in spline: the clutch turns with the shaft;
                so the turn the bearing leaves is taken
    met         require box.first-on-shaft.turn :held :when first: found held
  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met
    turn        a freedom about the shaft's length, all round; found free
                because `box.second-on-shaft`, journal in bore: leaves the turn; `box.second-shoulders` take the slide
                all round: nothing in the means stops it: met
    released    `box.second-dogs`

movement, when neutral
  box.select: as in first; met  require box.select.travel :set 0 mm :when neutral: a step, within its limits
  box.first-on-shaft: leaves 1 freedom, free here: met. turn found free: `box.first-on-shaft` leaves it; released `box.first-dogs`
  box.second-on-shaft: leaves 1 freedom, free here: met. turn found free: `box.second-on-shaft` leaves it; released `box.second-dogs`

movement, when second
  the mirror of first: set 8 mm; box.second-on-shaft held through `box.second-dogs` and `box.select`; box.first-on-shaft free
```

### What changes from 098's prints

- **The `connections` list.** A joint's line reads `joint` where a plain connection reads `fixed`, then "leaves n freedom(s)" with each freedom's name and how it goes, and its position lines beneath. 098 had no line here.
- **The joint header.** It reads "<joint>, <a> to <b>: leaves n freedom(s), free here / held here: <verdict>", one verdict. 098 had "intends …", "against", and two verdicts ("freedoms …; limits …"). The limits now verdict as `limit` lines, each on its own.
- **Each freedom line.** It reads "a freedom about / along <dir>" or "along a path", then "found free / held / taken" and its causes. 098 had "turns about", "slides along" or "along a path", and the word axis is gone.
- **Set, held and carried.** These are now verdict lines echoing the `require` statement, as today's requirements print (fact 6): `met  require box.select.travel :set -8 mm :when first: …`. 098 had `set`, `held` and `carries` sub-lines.
- **Stops.** Each is a `limit` verdict line (`not yet testable  limit box.select.travel :at-least -8 mm: …`). 098 had one `stops` line.
- **Places.** These use the boxes' existing words. A plain joint's position *places*, and the means *close* or are *misaligned*. 098's "as the intent says; the sockets place it there too: the same" is now the boxes' own `closes` line.
- **A moving part in a state with no position.** The boxes print "not placed: it moves along `<freedom>` here", with no open question. Today a connection with no landing in a state asks "where it lands is not said yet". That does not change for connections that are not joints.
- **Connection names.** They follow the fixtures. F6's joints are its clicks, so `box.select` stands where 098 printed `box.clutch-splines`.

---

## Answer 5 — The count, checked

The count is checked once the brief is read. A freedom may be taken by a later `require … :held` with no `:when`, so it cannot be judged line by line. The refusal names the line of the first freedom over the count.

| the brief says | read as |
|---|---|
| `:freedoms 2`, two freedoms defined, neither taken | the count balances |
| `:freedoms 2`, one defined | allowed, with an open question by name (Law 12): "`shafts.cardan` leaves 2 freedoms: the kind of 1 is not said" |
| `:freedoms 2`, three defined, none taken | **refused** at the third: "`shafts.cardan` leaves 2 freedoms, and 3 are defined under it that it does not take: `first-arm`, `second-arm`, `third`; take one (`require … :held`) or say `:freedoms 3`" |
| `:freedoms 2`, three defined, one required `:held` with no `:when` | balances (F5): two left and one taken |
| `:freedoms ?`, any number defined | allowed; prints "leaves at least n"; in a domain, "each design gives it" |
| `:freedoms 7` | refused at parse: a count is a bounded newtype, 0 to 6 (AGENTS rule 7) |
| a freedom defined under a connection that says no `:freedoms` | **refused**: "`proa.fold-clamps` says no freedoms: say how many it leaves (`:freedoms 1`)" |
| `:freedoms 0`, a freedom defined and required `:held` with no `:when` | balances: a rigid coupling that carries its turn through (098's coupling line) |
| `:freedoms 0`, a freedom defined and not taken | **refused**: "`X` leaves no freedom: `<name>` is one it does not take" |
| a freedom held in each named state separately, by `:when` lines | still counted as left: the joint leaves it, and something holds it in each state |

A freedom required `:held` with no `:when` is *taken*. One required `:held :when s` in every named state is *held in each*. The difference is whether `:when` is said, which is the line's own form, and needs no inference.

---

## Answer 6 — What changes in 098's slices, stops and answer 4

Only the differences are listed.

**Slices**

- **S0.** The fixtures and briefs are as written above, not as in 098. The prints asserted are answer 4's, and the `connections` line and boxes wording are added.
- **S1.** It no longer adds the words `moves` and `axis`. Instead:
  - `connect` gains `:freedoms`.
  - `define` gains the kind `freedom`, `:tilted`, `:toward`, `:all-round` and `:in-steps`, and `:about` and `:along` on a freedom, `path` among the values of `:along`.
  - `limit` gains a freedom subject, `<joint>.distance` and `<joint>.angle`, an angle bound where the subject turns, and `:from`/`:to` on a path.
  - `require` gains a freedom subject, `:held` and `:set`.
  - The refusals are answer 3's and answer 5's. 098's `:stops none none` refusal goes, and new ones come in: `:all-round` with a `limit`; `:along path` with `:set`; `:from`/`:to` on a freedom that is not a path; a freedom named `distance` or `angle`.
  - Each of the four entries in `pack/brief.dsl` gets its gloss and example widened. No word is added, so the registry's word count and the lexicon appendix's word list are unchanged, but their glosses change. Appendices F and G are still regenerated (rule 20a).
- **S2 and S3.** The table carries the owner's 20:11 rulings:
  - a taper driven home is **fixed**, held one way along its axis, which differs from `Mating::Tapers` revolute;
  - bolts made up with a face on a face are **rigid**.
  - S2's stop condition 6 therefore *expects* the taper and bolt rows to differ from `Mating::joint`. Each named difference is the ruling, not a halt. S3's seven kinds are passed, provisionally.
- **S4.** It reads joints from `connect … :freedoms` and their freedoms from `define`. A plain joint is not a means and a click joint is. Means are found by the ways between the ends (answer 3). `:carries` becomes the taken-freedom reading.
- **S5.** Limits are read from `limit` lines on the freedom and on `<joint>.distance` / `<joint>.angle`. A turn with no limit of its own on a joint with an `.angle` limit is not asked for stops (F5).
- **S6.**
  - Settings come from `require … :set`.
  - A path's positions are the joint's existing `connect` position lines, so the placing code exists already: first to land places, the rest close. This is less new code than 098's path position line.
  - The new piece is "it moves along `<freedom>` here" in place of the landing open question, for a joint in a state where its freedom is free.
- **S7.** The owner's 20:11 answer 4 settles this: `:allows` is read as it is until this slice, then the owner sees the frozen briefs before and after and decides. A connection saying both `:allows` and `:freedoms` is refused throughout.
  - The rewrite of an `:allows … :when folding` line is now: `:freedoms 1` on the line that makes that connection; `define <conn>.swing :kind freedom :about height`; and `require <conn>.swing :held :when <s>` for each other state.
  - That is three or more lines for one, and the making line is touched. 098's `moves :when` had been one line.
- **S8.** The owner's 20:11 answer 3 settles it: an uncovered freedom keeps the design from standing fixed, and is an open question. It applies over the connections the derivation reads, which before S7 are those of a brief that states a joint (answer 3). Extending it to every click is the S7 decision.

**Stop conditions**

- 1 is unchanged.
- 2 is unchanged.
- 3 is unchanged.
- 4 now reads "a fixture's print cannot be produced without a slot or name that is not here". Add: **a case needs a new verb**: stop, and give the least verb.
- 5 is unchanged; the seven are passed, provisionally.
- 6 changes: "the new table disagrees with `Mating::joint` on an existing pair *other than* the taper and bolt rows ruled at 20:11".

**098's answer 4**

| 098 said | now |
|---|---|
| `:allows` on `connect` → `moves <connection>` plus `axis` | → `:freedoms` on that connection's making line plus a `define … :kind freedom`, with `require … :held` per state where it is held; read as today until S7 (owner, 20:11) |
| `:allows` on an interface → its kind's row | unchanged |
| `:about`, reworded on an interface | unchanged (ruled); in addition, `:about` on a freedom is the direction of a turn, in the `:to` part's length, width or height; on `connect` it stays x, y, z with `:turned` |
| `:turned … :about`, kept; also the slot of a path's position line | kept; the path's positions are the joint's own position lines, so no new line form carries it |
| `:released`, kept | unchanged |
| `require … :locked-to`, kept, judged by the derivation | kept; across a joint it reads the joint's freedoms and their `require … :held` lines (answer 3); unchanged where no `:freedoms` is said |

---

## Files

- `receipts/inbox/cad-core-099.md` (new). No other file was changed.

## Tests

No gate was run, as the prompt says. On scratch briefs in `/tmp/cad099`, the built `check_brief` (test-release, 17:23 today) gave the six facts under Done. The fixtures above were not checked by it: they use words not yet built.

## Deviations (with reasons)

1. **The owner's 20:11 answers** (commit 23a5fa3) landed after the prompt. They are carried where they touch this form: answer 3's S8 note, and answer 6's S2/S3, S7, S8 and stop condition 6. Nothing in them changes a slot.
2. **Fewer than three fixture lines** for `:along <dir>`, `:along path`, `:in-steps`, `limit … :from :to`, `<joint>.angle`, `<joint>.distance` and `:tilted`.
   - I gave what the fixtures hold, then 098's illustrative lines, marked.
   - I added a third `:tilted` by stating F3's second clamp's axis, which 098 left unsaid.
   - I did not invent fixture content to make three.
3. **F1's `:considered`** is moved to the linkage's own path line, because the reader refuses it on the making line (measured). 098's F1 had it there.

## Open questions

1. Pass the form: `connect … :freedoms`; `define … :kind freedom` with `:about` / `:along` / `:along path`, `:tilted :toward`, `:all-round`, `:in-steps`; `limit` on a freedom (`:at-most` / `:at-least`, and `:from :to` on a path) and on `<joint>.distance` / `<joint>.angle`; `require <freedom> :held` / `:set`.
2. **Set and held on one line.** Today's one-condition rule makes "held at 30 deg" two lines (F3 has six a joint). Keep two lines, or allow `:set` with `:held` as one condition, or add `:held-at <figure>`?
3. **The 20:11 answer 3 before S7.** Is it right that the uncovered-freedom check runs only in a brief that states a joint, so that no brief written today reads differently until the owner's before-and-after? Applied at once, every journal-in-bore click in today's briefs would unfix its design.
4. **A taken freedom as a noun required `:held` in every state** (no `:when`). This is 098's `:carries`. Is the noun-plus-require reading right, or does the owner want the word "carries" on the line?
5. **The joint's two measures are named `distance` and `angle`**, reserved under every joint as `external-envelope` is under the product. Are those the names?

## R/T

5 open questions raised · halt no · A.12 bumps 0 · Appendix B checks 0.

## Notes for a later session (rule 18)

- **The reader's one-condition rule binds `require`**: "a requirement states one condition … two are two requirements". A form that puts two conditions on a line needs a ruling first.
- **`:considered` must be on a connection's own path line.** On the making line it is refused.
- **Several connections between one pair.** The first that lands places the part, and the others print `closes` or `misaligned`. A joint's position lines use this as it stands.
- **The F5 cone limit.** Do not give each arm stops; the `.angle` limit bounds both.

## Cleanup

I removed `/tmp/cad099`, the scratch briefs (a few kB). No database or `target/` was touched, and nothing else needed cleaning.
