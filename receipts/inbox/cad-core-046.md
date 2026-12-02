# cad-core-046 — T8.8 entry, re-scoped: the conceptual level

## ID
cad-core-046 · branch `main` · fixture commit `30c98b9`; this receipt is committed after it · pushed: no · parent: T8 dispatch row **T8.8**, re-scoped 2026-12-02 as the conceptual level; it answers "Owner's rulings added the same day (2026-12-02)" 1–5, "Rulings on cad-core-044" and "Rulings on cad-core-045" (its ruling 7 is carried here). This is an entry. Nothing was built to keep. No lexicon word, board code, design, brief or V&S line was changed.

## Done
- **A form for questions 1 to 5**, below, each with a worked line. It uses the six ruled verbs. It needs no new verb and no block, and every statement carries its full path and its own `:when`.
- **The proa's brief in that form** (question 6), written in full: about 50 statements, with twin beams and a single beam as alternatives of `proa.main-beam`, and three states.
- **One fixture, committed and ignored:** `crates/cad-vocab/tests/conceptual_entry.rs`. It runs check only and asks no kernel. It records two things about today's engine. A node nobody drew is refused, not carried. Two alternatives and a state share one axis.
- **No stop condition was met.** No law changes. `variant`, `tbd`, `expose`, `interface` and `mate` keep their meaning for every design in the three corpora (see "Why this is not a halt").

## What today's engine does (the fixture)
`cargo test -p cad-vocab --test conceptual_entry -- --ignored`: 2 passed.
1. **A node nobody drew is an error, not a placeholder.**
   - `define proa.main-beam :kind assembly` → C0097 "`:kind` names a noun-kind: product". `define` can only state the product.
   - `limit proa.main-beam.external-envelope.width …` → C0097 "no path of this brief". Only the product has an envelope.
   - `define proa.beam-span :from main-beam.hull-end :to …` → C0097 "`main-beam` is no part of this design".
   - So a brief can name only parts the design has already drawn. This is the opposite of the V&S's "a node with nothing under it yet is a valid placeholder".
2. **Alternatives and states are one axis.** The fixture's design uses `variant :as twin`, `variant :as single` and `variant :as sailing`. Read whole, it gets C0092 twice (twin/single, twin/sailing) and C0019 (`beam` taken: both alternatives' parts share one namespace).
   - The build splits by name (`crates/cad-engine/src/variant.rs`): one design per variant, each with its own lines and no other's.
   - So twin beams while sailing cannot be twin crossed with sailing. It has to be a name of its own, with every state's lines repeated in it. The toolroom's made file already pays this cost: six names, and the mode block written four times.

## Question 1: `define` for a node
**Form.** `define <path> :kind <noun-kind> [:off <count>] [:spaced <length>] [:envelope l w h]`
- `:kind` widens the noun-kind type by four names, additively: `product` (today), `assembly`, `part`, `alternative`, `state`, plus `side` (below).
- `:off` is "how many off", a bounded count (rule 7), 1 if omitted.
- `:spaced` is the pitch of an `:off` greater than 1, along the product's x.
- `:envelope` is three lengths in the node's own frame, from its corner, exactly as `tbd part :envelope` reads them. `?` is allowed inside the frame and never on the product (V&S, "When a brief is valid").
- **Its place in the tree is its path.** The parent of `proa.main-beam.twin.beam` is `proa.main-beam.twin`. A path whose parent is not defined above it is refused (C0097).
- **A side** is a node's place where something joins it: `define <node>.<side> :kind side [:face top|bottom|front|back|left|right] [:centre x y]`. The face names are the six face words already ruled for a placeholder's box (cad-core-042, ruling 3b). `:centre` is the ruled key (3c), measured on that face from its lower-left corner. A side with no `:face` is named, and where it sits is the drawing's business. `:face ?` says the place is wanted and not yet known: that is what makes a connection `open` (question 5).

**Worked lines.**
```
define proa.main-beam.twin.beam :kind assembly :off 2 :spaced 3700 mm
define proa.main-beam.twin.beam.inboard-half :kind part :envelope 1753 mm 160 mm 200 mm
define proa.main-beam.twin.beam.inboard-half.socket-end :kind side :face bottom :centre 80 mm 80 mm
```
Read aloud: "the twin beams, two off, 3700 apart; each beam's inboard half, 1753 by 160 by 200; its socket end on its underside, 80 in, on the centre line".

**How a node maps onto what a design draws.** A node maps to the design's part, or sub-assembly, whose name is the node's last segment: `proa.main-hull` maps to `main-hull`.
- This is what lets a node be regrouped or moved without redrawing what is under it (V&S, "A brief is explored"). Moving `proa.beam` to `proa.platform.beam` touches no design line.
- **Law 10:** two live nodes with one last segment are refused at check, never guessed. Only one alternative is live in any one build, so `twin.beam` and `single.beam` do not clash.
- **The count is checked.** A node's `:off`, times every `:off` above it, is the number of instances the design draws of that part. Today's platform draws `inboard-half` twice, which is `twin.beam :off 2` × 1.
- **A side** maps to the interface the drawn part exposes under that name. For an assembly node, that is the interface its sub-assembly exposes outward. This is what `expose` already does in an assembly.

**What the board reports for a node with nothing drawn under it.** Each node is one of three:

| Standing of a node | Meaning |
| --- | --- |
| `drawn` | a made part, or a sub-assembly with its own file |
| `placeholder` | a `tbd` in the design |
| `box` | the brief's `define` only |

A `box` is exactly a `tbd part :as <last segment> :envelope l w h` that exposes its sides as faces, so Law 12's placeholder is reused, not changed.
- Until boxes are built (slice 2), a statement that needs a box's place gets the verdict "not yet testable: `proa.main-beam.single.beam` is a box; nothing is drawn under it".
- From slice 2, the box is built and measured as any `tbd` envelope is.

## Question 2: `connect`
**Form.** `connect <node>.<side> :to <node>.<side> :moves <movement> [:about x|y|z] [:when <state>]`
- **Which two nodes, and where on each:** the subject and `:to`, each a full path to a side. The connection's identity is the pair, and it is referred to by its subject path.
- **What movement it allows:** `:moves` with `locked` (locked together), `turns`, `slides`, `turns-and-slides`, or `rests-on` (resting on: held by weight, free to lift). `:about` gives the axis in the product's frame for `turns` and `slides`.
- **In which states:** `:when`. A connection that holds in more than one state, or moves differently in each, is written once per state. With no `:when`, it holds the same way in every state. A state with no line for the pair means the connection does not hold in that state (a stay is off when folding).
- **A connection from a node to its own parent's side** reads "this inner part carries the parent's side". Example: `connect proa.main-beam.twin.beam.inboard-half.socket-end :to proa.main-beam.hull-end :moves locked`. This is how an alternative meets the contract its parent states once.

**Worked lines (the beam's hull end, in the three states).**
```
connect proa.main-beam.hull-end :to proa.main-hull.beam-deck :moves locked :when sailing
connect proa.main-beam.hull-end :to proa.main-hull.beam-deck :moves turns :about z :when folding
connect proa.main-beam.hull-end :to proa.main-hull.beam-deck :moves locked :when folded
```

**How it relates to today's words, none of which changes meaning:**

| Today's word | What it stays | What `connect` adds |
| --- | --- | --- |
| `expose` | what one part offers: a kind, a size, a fit | a side names where; the drawn part's interface of that name is what meets it |
| `interface` | an instance's offered interface, what a mate joins | nothing |
| `mate` | joins two instances' interfaces, and the board reads the freedom left | a connection is met by the mates between instances under its two nodes that touch its two sides. Several mates may serve one connection: the half on its plug is `on-plug` plus `bolted`, which is fixed. The freedom the board reads from them is compared with `:moves` in that state: `locked`↔fixed, `turns`↔revolute, `slides`↔slider, `turns-and-slides`↔cylindrical, `rests-on`↔planar at rest (lifting is not measured, and is said so). A difference is a reported fact (Laws 6 and 13), never absorbed: cad-core-042's ruling 3d, carried from a placeholder's interfaces to a node's connections |

**A finding the proa makes plain.** What a connection can hold across alternatives is a place and a movement, not a count of fixings. Twin beams need two seats on the pod and a single beam needs one, so the hull's side is `beam-deck`, the deck where beams seat, and not "socket". How many sockets is the alternative's business.

## Question 3: alternatives inside a node
**Form.** An alternative is a node of kind `alternative`, a child of the node it fills. Its own parts and connections are paths under it.
```
define proa.main-beam :kind assembly
define proa.main-beam.hull-end :kind side
define proa.main-beam.ama-end :kind side
define proa.main-beam.twin :kind alternative
define proa.main-beam.single :kind alternative
choose proa.main-beam.twin
```
- **Stated once:** the assembly, its sides, and its connections to its neighbours are paths that do not pass through an alternative.
- **Given two ways:** everything under `proa.main-beam.twin` and under `proa.main-beam.single`.
- **How each is built and reported:** the board's designs are every combination of one live alternative per node with unchosen alternatives, each in every state.
  - A limit whose path does not pass through an alternative is reported for every combination. A limit inside an alternative is reported only for that alternative.
  - Verdicts are keyed `(alternative combination, state)` and recorded as facts, as today's verdicts are.
  - Each combination gets its own status (built, partial, breached, failed). The design's status stays per alternative until one is chosen (needs a ruling, question 8).
  - The number of combinations is a bounded count (rule 7). I propose at most 16, refused past that with the count. The toolroom's made file showed that each named build costs its own kernel calls (about 102 each).
- **`choose proa.main-beam.twin` settles one.**
  - From then on only `twin` is built and verdicted. `single` stays in the brief and is reported `not chosen`, with no verdicts.
  - Deleting the line unsettles it again (rip and replace).
  - Refused (C0097): a `choose` whose subject is not an alternative, or a second `choose` under one node.
  - `prefer proa.main-beam.twin` marks the working assumption without settling it: the one a sheet shows first and the AI refines first. It is never tested. This is the PROA V&S's own phrase in 4.1 ("the working assumption").
- **Nesting:** an alternative may hold a node that has alternatives of its own. The PROA V&S's three ways out of the way are an example: elbow, tent, rails as `proa.main-beam.twin.beam.elbow | .tent | .rails`. An inner alternative counts only inside its outer one: combinations are taken over the live tree, not the flat list.

## Question 4: a state against an alternative
**Separated by where each lives.**
- **An alternative is a node of the brief's tree** (`:kind alternative`). It is never a `variant`.
- **A state is declared in the brief** (`define proa.sailing :kind state`) and drawn in the design as today, by `variant :as sailing`.
- **`:when` takes a state.** It always names a variant of the design, exactly as today: there is no mode and no flag (Law 11).
  - Declaring states adds three checks. A `:when` that names an alternative is refused ("an alternative is a node, not a state"). A declared state the design does not draw is an open question (the sandbox's ruling 7 on cad-core-044). A variant of a design whose brief declares states, but which is no declared state, is reported, not refused.
- **`variant` itself is untouched:** a named build, its own lines to the next blank line, one axis. Its gloss ("a named alternative of the design") is left as it is. The second axis is the brief's tree, above `variant`, not inside it.
- **When a design draws an alternative**, the drawing comes in as the node's sub-assembly file, one file per alternative, each exposing the parent's sides outward. The engine builds a combination with only that alternative's file instanced. This is a later slice, and how the design says which file fills which alternative needs a ruling (open question 5).

**The three corpora do not change:**
- **T6** (`examples/*.cad`) uses no `variant`.
- **Toolroom:**
  - `selection-1..3` are states. `die-head`, `large-wheel-grinder` and `small-tool-grinder` are configurations, which are states in the owner's sense.
  - `huron`, `two-plane` and `direct-mount` are alternatives in their V&S's own terms (§5.8: "the first design study shall therefore compare").
  - All stay variants and build as today. No brief statement reads them.
  - Whether the toolroom's modes move under a brief tree is the owner's call, not this item's.
- **Proa:** `sailing`, `folding`, `folded`, `seated` and `lifted` are all states. `proa-brief.cad` declares no states, and its `:when folded` / `:when sailing` read the platform's variants exactly as today. Same verdicts, no facts file changed.

## Question 5: where a design stands
Read from the statements and reported as a fact on the outcome. There is no word for it.
- **Each connection is one of:**

  | Standing | Meaning |
  | --- | --- |
  | `settled` | both its sides lie in the live tree with nothing unchosen above them, and its `:moves` is stated |
  | `weighed` | it lies under an alternative that is not chosen |
  | `open` | a `?` stands in its sides or movement |

  Once something is drawn against it (slice 3), a settled connection is also `held` or `broken`.
- **The design is `conceptual`** while any connection is weighed or open. It **has its outline** when every connection is settled, whatever its sizes are doing. After that, the build statuses take over.
- **Worked report for the proa brief below:**
  ```
  standing: conceptual
    proa.main-beam: twin, single — none chosen; preferred twin
    connections: 6 settled, 12 weighed (7 under twin, 5 under single), 1 open (proa.main-hull.ama-clamp :face ?)
    nodes: main-hull, ama: box (placeholder where a design draws them); main-beam and all under it: box
  ```
  After `choose proa.main-beam.twin`, the 7 under twin become settled (13 in all) and the 5 under single are not chosen. The design is still `conceptual` because of the one open connection. When the ama clamp's face is stated, it has its outline.

## Question 6: the proa's brief, in the proposed form
Frame as in `platform-sizes.cad`: x along the hull from its middle, y across toward the ama, z up. Figures are v0.19's where the brief gives them, and `?` where it says open.
```
\ proa — the brief at the conceptual level (proposal, cad-core-046; EOP-VS-PROA-001 v0.19 2, 3, 4, 4.1)
define proa :kind product
define proa.sailing :kind state
define proa.folding :kind state
define proa.folded :kind state
limit proa.external-envelope.length :at-most 8000 mm
limit proa.external-envelope.width :at-most 2550 mm :when folded

\ the main hull: 8.0 m, with its pods within 4.1 m; depth open
define proa.main-hull :kind part :envelope 8000 mm 4100 mm ?
define proa.main-hull.lee-side :kind side :face front
define proa.main-hull.beam-deck :kind side :face top
define proa.main-hull.ama-clamp :kind side :face ?
\ the ama: 0.55 m wide; length and depth open
define proa.ama :kind part :envelope ? 550 mm ?
define proa.ama.outer-side :kind side :face back
define proa.ama.beam-deck :kind side :face top
define proa.ama.clamp-deck :kind side :face top
define proa.sailing-beam :from proa.main-hull.lee-side :to proa.ama.outer-side
limit proa.sailing-beam :at-least 5000 mm :when sailing

\ the main beam assembly, stated once with its connections to its neighbours
define proa.main-beam :kind assembly
define proa.main-beam.hull-end :kind side
define proa.main-beam.ama-end :kind side
connect proa.main-beam.hull-end :to proa.main-hull.beam-deck :moves locked :when sailing
connect proa.main-beam.hull-end :to proa.main-hull.beam-deck :moves turns :about z :when folding
connect proa.main-beam.hull-end :to proa.main-hull.beam-deck :moves locked :when folded
connect proa.main-beam.ama-end :to proa.ama.beam-deck :moves locked :when sailing
connect proa.main-beam.ama-end :to proa.ama.beam-deck :moves turns :about z :when folding
connect proa.main-beam.ama-end :to proa.ama.beam-deck :moves locked :when folded
connect proa.ama.clamp-deck :to proa.main-hull.ama-clamp :moves locked :when folded

\ twin beams: two jointed beams 3.7 m apart, crossed stays when sailing
define proa.main-beam.twin :kind alternative
define proa.main-beam.twin.beam :kind assembly :off 2 :spaced 3700 mm
define proa.main-beam.twin.beam.inboard-half :kind part :envelope 1753 mm 160 mm 200 mm
define proa.main-beam.twin.beam.inboard-half.socket-end :kind side :face bottom :centre 80 mm 80 mm
define proa.main-beam.twin.beam.inboard-half.elbow-end :kind side :face right
define proa.main-beam.twin.beam.outboard-half :kind part :envelope 1753 mm 160 mm ?
define proa.main-beam.twin.beam.outboard-half.elbow-end :kind side :face left
define proa.main-beam.twin.beam.outboard-half.socket-end :kind side :face bottom :centre 1673 mm 80 mm
connect proa.main-beam.twin.beam.inboard-half.socket-end :to proa.main-beam.hull-end :moves locked
connect proa.main-beam.twin.beam.outboard-half.socket-end :to proa.main-beam.ama-end :moves locked
connect proa.main-beam.twin.beam.outboard-half.elbow-end :to proa.main-beam.twin.beam.inboard-half.elbow-end :moves locked :when sailing
connect proa.main-beam.twin.beam.outboard-half.elbow-end :to proa.main-beam.twin.beam.inboard-half.elbow-end :moves turns :about z :when folding
connect proa.main-beam.twin.beam.outboard-half.elbow-end :to proa.main-beam.twin.beam.inboard-half.elbow-end :moves turns :about z :when folded
define proa.main-beam.twin.stay :kind part :off 2
define proa.main-beam.twin.stay.hull-end :kind side
define proa.main-beam.twin.stay.ama-end :kind side
connect proa.main-beam.twin.stay.hull-end :to proa.main-beam.hull-end :moves turns :when sailing
connect proa.main-beam.twin.stay.ama-end :to proa.main-beam.ama-end :moves turns :when sailing

\ a single beam: one jointed beam, its section open
define proa.main-beam.single :kind alternative
define proa.main-beam.single.beam :kind assembly
define proa.main-beam.single.beam.inboard-half :kind part :envelope 1753 mm ? ?
define proa.main-beam.single.beam.inboard-half.socket-end :kind side :face bottom
define proa.main-beam.single.beam.inboard-half.elbow-end :kind side :face right
define proa.main-beam.single.beam.outboard-half :kind part :envelope 1753 mm ? ?
define proa.main-beam.single.beam.outboard-half.elbow-end :kind side :face left
define proa.main-beam.single.beam.outboard-half.socket-end :kind side :face bottom
connect proa.main-beam.single.beam.inboard-half.socket-end :to proa.main-beam.hull-end :moves locked
connect proa.main-beam.single.beam.outboard-half.socket-end :to proa.main-beam.ama-end :moves locked
connect proa.main-beam.single.beam.outboard-half.elbow-end :to proa.main-beam.single.beam.inboard-half.elbow-end :moves locked :when sailing
connect proa.main-beam.single.beam.outboard-half.elbow-end :to proa.main-beam.single.beam.inboard-half.elbow-end :moves turns :about z :when folding
connect proa.main-beam.single.beam.outboard-half.elbow-end :to proa.main-beam.single.beam.inboard-half.elbow-end :moves turns :about z :when folded

prefer proa.main-beam.twin
require proa.ama :moves locked :when sailing
```
**Counted by written line** (one `connect` line is one connection in its states): 7 outer, 1 of them open (the clamp's side is `:face ?`); 7 under `twin`; 5 under `single`. A line under an `:off 2` node counts once, which is open question 7.

**What this text shows, and where it falls short:**
1. **The loop becomes a tree at the outer level.** The outer level is hull, `main-beam`, ama, with each connection stated once. Inside `twin`, the second beam closes a loop between the main beam's two sides. That loop is verified, as T8.9 verifies a joint, and not solved, so the ruling of 2026-10-24 ("a closed loop is not solved") stands.
2. **`proa.main-hull.ama-clamp` is `:face ?`.** The pod's underside, where the folded ama tucks, is not a face of the hull's box. A box cannot locate it. The brief must go down a level (`proa.main-hull.body`, `.ama-pod`) to say it. That is the "going down a level" move, and it is why this connection is the one `open` connection.
3. **`:off 2` and "which one".** The stays are crossed: each runs from one beam's hull end to the other beam's ama end. Two identical instances cannot be told apart in a path, so the brief connects the stays to the main beam's sides, and the crossing is the drawing's business. Where the crossing matters, the beams are named separately (`fore-beam`, `aft-beam`). Law 10 refuses a guess. Whether a connection under an `:off` node counts once or once per instance needs a ruling (open question 7).
4. **`require proa.ama :moves locked :when sailing`** is the V&S's "the ama does not swing fore and aft". It is a later item's verb, written here only to show it fits.
5. **Positions per state are not in the brief.** A box sheet per state needs the turns (hull side 45°, elbow 90°, ama side −45° when folding). Those positions are in the design (`place` per variant, as `platform.cad` does now), or in the brief as a held value on a connection line (`:turned 90 deg :when folding`). This needs a ruling (open question 6).

**Lines the board could act on after the first slice** (check only, no kernel; see question 7):
- **Checked for form, path, tree and count:** every `define` (kinds, parent defined, `:off` bounded, `:envelope` lengths or `?`, sides' faces), every `connect` (both ends a defined side, `:moves` a named movement, `:when` a declared state), `choose` and `prefer` (subject an alternative).
- **Reported:** where the design stands (question 5) and each node's standing. Against a design that draws them by name, the platform's parts would map: `inboard-half` drawn twice = `twin.beam :off 2` × 1. That reading is reported, but no corpus file is changed to show it.
- **Verdicts:**
  - The two `external-envelope` limits are verdicted as today wherever a design draws the product.
  - `proa.sailing-beam` stays "not yet testable" (a placeholder's side, until slice 2 places boxes).
  - `require` is read and reported "not yet testable: a later item's verb".
  - No connection is yet compared with mates.

## Question 7: the smallest first slice, and why this is more than one item
**First slice (recommended): the conceptual brief, checked.** Pure crate (`cad-vocab`, brief pack). No kernel and no conformance record.
- `define` widened: `:kind assembly|part|alternative|state|side`, `:off`, `:spaced`, `:envelope`, `:face`, `:centre`.
- `connect`, `choose` and `prefer` as statements.
- The tree, the `:off` count and the `:when`-is-a-state checks, all under C0097.
- Node standings and the design's standing reported on the `Report`.
- **The proof** is the question 6 brief in a `cad-vocab` test. It checks clean, and its standing reads conceptual, then conceptual with only the clamp open after `choose`, then outline when the clamp's face is given.
- `proa-brief.cad` and every corpus design are unchanged. The proa's conformance is 0 differ, as now.
- A new corpus design is avoided on purpose: one would need a Fusion record (the ruling on cad-core-045).

**What makes this more than one item:**
1. **Slice 2: boxes built.**
   - The board derives a box design per (alternative combination × state) from the brief: each `box` node a `tbd` with its sides as faces. It places them through connections, using cad-core-042's located-placeholder form (ruled 3a–c), and through the positions per state (open question 6).
   - Limits are verdicted per combination.
   - **The owner's proof:** a three-view sheet of the platform in boxes, one per state.
   - It needs the kernel and both kernels' records, and the four-bar fixture of cad-core-042 turns red there.
2. **Slice 3: a drawn part checked against its connections** (cad-core-042, ruling 3d). Its interfaces against its node's sides, and its mates' freedom against `:moves`: `held` or `broken`.
3. **Slice 4: an alternative drawn** (a sub-assembly file per alternative), and the full paths in today's brief (cad-core-045, ruling 7).
4. **`require` and its conditions**, each with the design that needs it, as ruled on cad-core-044.

## Why this is not a halt
- **Law 11 (no context words, no mode flags):** no statement opens a block. The alternative is in the path and the state is in `:when`. `:when` reads a variant whether or not the brief declares states, so there is no mode.
- **Law 10:** a node's mapping by last segment is refused when two live nodes share one, and `choose` re-binds nothing.
- **Law 12:** a box is a `tbd` with an envelope that declares its sides, which are its interfaces. A `?` is allowed inside the frame. Its text is unchanged, because the located-interface amendment is cad-core-042's, landed by its own item.
- **Law 13:** no brief word names a kernel. The face names are the lexicon's own.
- **`variant`, `tbd`, `expose`, `interface`, `mate`:** each builds and reads as today for every corpus design (question 4). Only the brief pack's gloss for `brief` ("a statement makes nothing on the board") would be reworded at slice 2, when boxes are built. That is a gloss in the brief pack, which none of the five words is in.

## What needs a ruling
1. **The form:** `:kind` widened to `assembly`, `part`, `alternative`, `state`, `side`; `:off`, `:spaced`, `:envelope`, `:face` and `:centre` on `define`.
2. **A node maps to a design's part by its last segment,** with ambiguity refused and the `:off` product checked against instances.
3. **`connect` written once per state,** with no line in a state meaning it does not hold. A connection to the parent's own side reads "carries".
4. **The movement scale,** and that a difference from the mates' freedom is reported, not refused.
5. **Alternatives as nodes,** combinations at most 16, verdicts keyed by combination and state. `choose` settles, `prefer` marks the working assumption.
6. **States declared in the brief, drawn by `variant`;** `:when` refuses an alternative. `variant` and its gloss untouched. The toolroom's modes stay variants.
7. **Where a design stands:** per connection settled / weighed / open (and held / broken from slice 3); the design conceptual or outline. Reported as a fact.
8. **The first slice** as above: check only, the proof a `cad-vocab` test, no corpus file.

**Names for the owner** (each is a proposal, listed separately):
- noun-kinds: `assembly`, `part`, `alternative`, `state`, `side`
- on `define`: `:off` ("two off"), `:spaced`, `:envelope`, `:face`, `:centre`
- on `connect`: `:to`, `:moves`, `:about`
- movements: `locked`, `turns`, `slides`, `turns-and-slides`, `rests-on`
- standings of a connection: `settled`, `weighed`, `open`, `held`, `broken`
- standings of a node: `drawn`, `placeholder`, `box`; and `not chosen` for an alternative
- standings of a design: `conceptual`, `outline`
- the proa's node and side names in question 6: `main-hull`, `main-beam`, `twin`, `single`, `beam-deck`, `ama-clamp`, `clamp-deck`, `hull-end`, `ama-end`, `socket-end`, `elbow-end`. The PROA V&S's own name is `main-hull`, while the platform draws `hull-body`, so under ruling 2 the two would not map until one is renamed.

## The fixtures I would write first (slice 1, each red first)
1. `define proa.main-beam :kind assembly` checks clean, and the node reads `box`. This is red today, and `conceptual_entry.rs`'s first test turns red with it.
2. A path whose parent is not defined is refused. Two live nodes with one last segment are refused. An `:off 2` node against a design drawing one instance is refused, with both counts.
3. `connect` to a side not defined is refused. `:when` naming an alternative is refused. `:when` naming an undeclared state, in a brief that declares states, is an open question.
4. The question 6 brief: its standing is conceptual. After `choose proa.main-beam.twin`, single is `not chosen` and the clamp is the only open connection. With the clamp's face given, it has its outline.
5. `proa-brief.cad` with the platform reads the same verdicts as today (a guard that the corpus does not move).

## Files
- `crates/cad-vocab/tests/conceptual_entry.rs`: new, 2 tests, both `#[ignore]`. Check only. It is not in the impact map, because cad-vocab is a pure crate.
- `receipts/inbox/cad-core-046.md`: this receipt.

## Tests
- `cargo test -p cad-vocab --test conceptual_entry -- --ignored`: **2 passed** (0.01 s). Its first run printed what it found, and the assertions were pinned from that.
- `scripts/check-step.sh`: **green, 8 s.**
  - Stages: fmt 0, clippy 1, ratchet 4, impact map 1, pure cad-vocab 2, cad-freecad 1 file 0.
  - Its first run failed honestly on fmt.
- `scripts/check-item.sh`, once: **green, 88 s.**
  - Stages: impact map 1, check-all 58, conformance 26, demos 2, substrate-map 1, the rest 0.
  - Conformance: t6 53, toolroom 49 and proa 19, **0 facts differ** in each. No facts file changed.
  - The fixture's two tests ran there ignored, as committed.

## Deviations (with reasons)
1. **I read beyond the list.** Questions 1, 2 and 4 depend on what the engine does today, so I read:
   - the brief pack (`crates/cad-vocab/src/pack/brief.dsl` and `brief.rs`);
   - `crates/cad-engine/src/variant.rs` and the checker's `variant` (C0092);
   - the `tbd`, `interface` and `expose` glosses;
   - the V&S's `variant` row in Appendix F and its exists-and-used list;
   - the toolroom V&S's §5.8, to class its variants;
   - `brief_words.rs`, for the fixture's shape;
   - cad-core-044's receipt, for the receipt's form.
2. **The fixture is in `cad-vocab`, not `cad-engine`.** What it shows is the checker's, so it asks no kernel and needs no impact-map change. The variant split is the build's and is cited from `variant.rs` and its own unit test, not re-run.
3. **The connection counts in question 5 are by written line.** Whether a line under an `:off` node counts once or per instance is open question 7.

## Open questions
1. The `define` form and noun-kinds (needs a ruling, 1)?
2. A node maps by its last segment, ambiguity refused, `:off` checked against instances (2)?
3. `connect`: once per state, no line meaning it does not hold, connect-to-parent meaning "carries"; and the movement scale (3, 4)?
4. Alternatives as nodes; combinations bounded at 16; verdicts per combination and state; the design's status per alternative until chosen (5)?
5. How a design says which drawn sub-assembly fills which alternative (slice 4)?
6. Positions per state for the box sheet: in the design (`place` per variant) or in the brief (`:turned` on a connection line, `:when`)? The second gives the board drivers in a tree and closes no loop.
7. Does a connection under an `:off` node count once, or once per instance?
8. States declared in the brief, `:when` refusing an alternative, `variant` untouched; the toolroom's modes left as variants (6)?
9. Where a design stands: the standings and their names (7)?
10. The first slice: check only, proven in a `cad-vocab` test, no corpus file (8)?

## R/T
Open questions raised: 10 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- Removed the check-item log in `/tmp`. The fixture writes nothing outside `target/`.
- `df -h ~` shows 481 GiB free, so `target/` is kept for the next session (AGENTS cleanup 3).
- No databases were touched. No worktrees were made.
