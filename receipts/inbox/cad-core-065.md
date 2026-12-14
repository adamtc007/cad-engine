# cad-core-065 — ENTRY: `require` (measure and propose)

## ID

cad-core-065, branch `main`, parent HEAD 969b041 (the receipt is this session's only commit), not pushed. It serves T8, dispatch `docs/eop/EOP-DISPATCH-CAD-T8_v0.1.md`, "Ordered (2026-12-14): `require`, entry first". It answers the ruling on Q13 (owner, 2026-12-02: the five verbs, `require` ruled and not built; "what the board checks (locked, clear, resting on) is a condition on a noun, added with the design that needs it") and stays within Q15 as the V&S records it ("record them and report not yet testable").

## Done

Every requirement in proa v0.23 §6 and §9 and in the toolroom lathe v0.4's requirement sections is sorted below: 30 proa rows, 36 toolroom rows. I read what the engine measures today in the brief pack, the box arrangement and the build's verdicts, and I read how T8.7's hand-written tests check locked, clear and bearing. From that I propose the form of `require`, its four conditions, its verdicts and three options. Nothing is built.

Evidence read: AGENTS.md; the dispatch section; V&S "The design brief" up to "Refinement", Q13 and Q15; `crates/cad-vocab/src/pack/brief.dsl`; `limit`'s path (`pack/brief.rs` header, `Bound`, `Draft`, `Statement::measure`; `pack/brief/boxes.rs` `Arrangement`, `FromBoxes`, `judge`; `cad-engine/src/build.rs` `brief_verdicts`, `verdict`, `realise_verdict`; `cad-engine/src/outcome.rs` `Verdict`, `VerdictFacts`); `crates/cad-engine/tests/proa_platform.rs`; proa §6 and §9; toolroom §3.4, §5.9.3, §6.1.1, §6.1.4, §9, §10 and §12. I also grepped `density` once, to confirm "mass from a density" exists (`feature.dsl` `density`, the assembly's summed mass).

---

### Finding 1: the requirements, sorted

Key: **a** testable today by what the engine measures; **b** testable with a condition the engine lacks; **c** not testable without loads (Q15), with "c (trials)" where the referee is a trial or hardware measurement and not a load (see OQ1); **d** not a requirement on the thing (a method, preference, build instruction, a state's definition, or a reference figure the V&S calls "arithmetic, not rulings"). Where one sentence holds several requirements, it is split into rows (P1a, P1b, …).

#### Proa, EOP-VS-PROA-001 v0.23

| # | Words (abridged) | § | Kind | By what / what it would take |
| --- | --- | --- | --- | --- |
| P1a | "The ama's beam folds and deploys" (without a clash) | 6 | a | Interference through a motion: clear at each station drawn (T8.7 test 6 steps the folding `let`s at 15–75°). |
| P1b | "… while afloat, in calm water" | 6 | b / c (trials) | b: a waterline per state, given as a figure, then "the fold clears the water" or "the ama stays in it" is box arithmetic. A waterline found from displacement is hydrostatics, a referee the engine lacks. "In calm water", done by a crew, is a trial. |
| P2a | "crosses the Atlantic, Cowes to Barbados, with two or three crew and their stores" | 6 | c (trials) | Endurance and seakeeping; no geometry decides it. |
| P2b | "two sleeping pods" | 6 | a | A count: `define … :off 2`, from boxes. Already said by `define`, so not a `require`. |
| P2c | "at most three [crew], hot-bunking … on watches" | 6 | b / d | b: berths that fit a person need a stated occupant body (a named box) and `clear`/`within`. The crew number and watch system are operation: d. |
| P3a | "kept deployed on a drying mooring … dries out there deployed" | 6 | a | "Nothing below the hull bottoms when aground": a one-sided comparison of each box's bottom with the hulls' bottoms, in a state `aground` the brief declares. Boxes give the figures. The brief cannot say it: `Statement::measure` is unsigned (`(pb - pa).abs()`). |
| P3b | "… and locked" (aground) | 6 | a | Freedoms mates leave: no freedom between the beams and the hulls in that state (boxes: no `:allows` on the path; drawn: the DoF ledger). |
| P3c | "it can be beached"; grounding loads on the bottoms | 6 | c | Loads. |
| P3d | "The bottoms are reinforced for it (the keel band)" | 6 | d | A part and its process: `define` (the keel band's material and process wait on Q14). |
| P4 | "For trailering, the ama is detached ashore" | 6 | d | A state's definition: `connect … :released :when trailering`. The width it must then meet is R3, a limit. |
| P5 | "The boat takes the ground" | 6 | a + c | As P3a (geometry, from boxes) and P3c (loads). |
| P6 | "Folded, with the mast up and sails down, … stable on a mooring and under motor" | 6 | c | Stability; the V&S says it is recorded and not yet testable. |
| P7 | Spine, beams, sockets and fold built and strain-gauged as a test article, proof-loaded before the skins | 6 | d (+ c) | A build and verification method; the proof itself is loads. |
| P8a | "Empty weight: a hard target, not to be exceeded" (value open, Q41) | 6 | a (drawn) | Mass from a stated density, summed through the assembly. Needs a drawn design with a density on every part. Boxes have no mass. Said as a bound in kg, `?` until Q41 (see Proposal, "Not `require`"). |
| P8b | "every sub-assembly is weighed as it is built, the running total kept" | 6 | d | Method. |
| P9 | "The rig's loads are monitored: load cells or strain gauges" | 6 | d | Fit-out: parts to `define`. |
| P10a | "A watermaker is fitted" | 6 | d | A part to `define`; whether it is drawn is already reported (a path "not drawn"). |
| P10b | "about 80–100 L of water is carried" | 6 | b | A capacity: a tank's inner volume. The kernel gives volumes, but a limit bounds only a length, and a cavity's volume is no instance's. It needs a volume measure (a tank defined as the void it holds). Boxes give an upper bound only. |
| P11 | Spine carries bending and every concentrated load without the skin; skin carries torsion; punctured-skin load open (Q50) | 6 | c | Loads. The guidance in §7 is the same principle, and that is d. |
| P12 | Skins and bond lines checked for strain: peel at the flanges, cut-outs | 6 | c | Loads. |
| P13 | "On a board strike, the board and its crush box fail before the cassette, and the cassette before the hull shell" | 6 | c | Loads; the V&S says it is recorded. |
| P13b | "a spare board and crush box can be fitted at sea" | 6 | a (drawn) / c (trials) | a: clear through the insertion travel, the slot's freedom. "At sea" is a trial. |
| P14 | "A lifting foil can be lost to debris without damage to the hull" | 6 | c | Loads. |
| P15a | "self-steers for the whole crossing with no electrical power" | 6 | c (trials) | Sea trials, as the V&S says. |
| P15b | "the windvane is a primary" | 6 | d | A ruled choice. |
| P16 | Survives a hurricane in raft mode, bare poles, drogue, 36 h; hard points and beams carry the drogue's load | 6 | c | Loads. |
| P17a | "Flooded, with its crew, the boat floats … with margin, taking no credit for the ama" | 6 | b | Reserve buoyancy: the sealed cells' volume × water density ≥ (mass + crew) × margin. Needs the cells named as buoyant, a volume measure (P10b) and mass (P8a); then it is arithmetic on kernel facts. |
| P17b | "… upright or inverted" | 6 | c | Stability in each attitude: hydrostatics. |
| P17c | "The cells are pressure-tested" | 6 | d | Method. |
| R1 | Overall beam, sailing, "about 22 ft 6 in (6.86 m); ruled" | 9 | a (boxes) | `limit proa.external-envelope.width … :when sailing`. A nominal is two limits today (Taguchi's target form is not built). |
| R2 | "The folded target is 13 ft, 3.96 m" | 9 | a (boxes) | `limit … :at-most 3960 mm :when folded` (the V&S puts it in §9, not §6). |
| R3 | "Container 2.14 m wide; a high-cube container is needed" | 9 | a (boxes) | Width at most 2140 mm in the trailering/shipped state. The high cube's height is not stated in the V&S: `? mm`. |
| R4 | "Beam root, at 10×, about 490 kN·m; hull socket about 610 kN·m" | 9 | c | Loads: "the joints at 10× design load". The figures are a study's working ones. |
| R5 | Length overall "about 11.9 m (39 ft)" | 9 | a (boxes) | Envelope length. |
| R6 | "Hull centre to ama centre … about 5.55 m follows from the ruled width" | 9 | a, not sayable | The boxes give it, but a measure ends on a face (`:from part.side`), and this is centre to centre. It needs a centre as a measure's end (OQ5). |
| R7 | Ama 8.67 × 0.69 × 0.80 m; daggerboards 0.74 m² at ±3.25 m; foils 0.47 m²; displacements; draft; sail area | 9 | d | "The scaled figures below are arithmetic, not rulings", and the 39 ft table is "provisional, not ruled". These are envelopes for `define` (with `:chosen`), not requirements. The areas would need a face-area measure if one were ever ruled. |

#### Toolroom lathe, EOP-VS-TOOLROOM-LATHE-001 v0.4

The requirement sections, by heading: §3.4 "Machine envelope and ruled figures", §5.9.3 "Structural verification target", §6.1.1 "Provisional uprated-QSM performance specification", §6.1.4 "QSM proof tests", §9 "Engineering requirements for the next design phase", §10 "Acceptance criteria for the interface prototype", §12 "Measures of success".

| # | Words (abridged) | § | Kind | By what / what it would take |
| --- | --- | --- | --- | --- |
| T1 | "the whole machine, in every working configuration, shall fit within 1,200 mm along the bed, 1,000 mm across it and 1,000 mm high" | 3.4 | a (boxes) | Three `limit`s on the external envelope, every state. |
| T2 | "Bed length: 1,200 mm" | 3.4 | a (boxes) | The bed's envelope, or a defined measure across its own faces; nominal = two limits. |
| T3a | Saddle 40, cross-slide 30, table 30 deep; the table's face 100 above the bed's top | 3.4 | a (boxes) | Envelopes, and a face-to-face measure. |
| T3b | "… and 50 below the spindle axis at the 150 mm centre height" | 3.4 | a, not sayable | An axis is no face: as R6 (OQ5). |
| T4 | Static tool-point deflection under the QSM proof load | 5.9.3 | c | Loads. |
| T5 | Angular displacement and microslip at each clamped interface | 5.9.3 | c | Loads. |
| T6 | Torque-reaction capacity at the QSM peak | 5.9.3 | c | Loads. |
| T7 | Modal or impact testing, gearbox and motor fitted | 5.9.3 | c | Dynamics, a trial. |
| T8 | Thermal shift from motor, gearbox and bearings | 5.9.3 | c | Thermal loads. |
| T9 | Grinder vibration with both cassettes | 5.9.3 | c (trials) | Trial. |
| T10 | Remove/refit return of spindle axis and TCP | 5.9.3 | c (trials) | Repeatability on hardware. |
| T11 | Continuous power ≥ 1.2 kW at spindle; torque ≥ 12 / ≥ 18 / ≈ 4 / ≥ 1.4–1.5 N·m; 100–8,000 rpm; 10,000 rpm margin | 6.1.1 | c | Drive performance, loads and trials. Bounds in kW and N·m are not geometry. |
| T12 | "Eight or nine selectable ratios; nine preferred" | 6.1.1 | d | A design choice and a preference. |
| T13 | "ER25 … up to a 16 mm nominal shank"; "Reversible, with closed-loop speed regulation" | 6.1.1 | d | Ruled choices of a part and a function. |
| T14 | Proof cuts: 16 mm drill without stalling; ≤ 10 % droop; thread mill at 6–8,000 rpm; reversal; temperatures; containment and overspeed | 6.1.4 | c (trials) | Prototype trials. |
| T15 | "The final proof-cut geometry … shall be recorded" | 6.1.4 | d | Method. |
| T16 | §9 items 2–11, 14: force estimates, vibration, FE checks, bolt preload, tolerance and thermal stack-up, alignment procedures, coupon, remove/refit, burr and swarf tests, tightening procedure, torque-reaction analysis | 9 | d (each a study or procedure) | Their results are c. |
| T17 | §9.1 "a cross-slide and holder envelope study at the target centre height" | 9 | d, its subject a | The study is a method. What it establishes (the holder fits under the centre height, clear of the cross-slide) is envelope and clearance: from boxes. |
| T18 | §9.12 "a spindle-receiver diameter, engagement-length and clamp-load study" | 9 | d; a + c | Sizes are a; clamp load is c. |
| T19a | §9.13 "motor/gearbox centre-of-gravity … in all principal orientations" | 9 | a (drawn) | Centre of mass from density (kernel volume and centre of volume), in each orientation drawn as a state. |
| T19b | §9.13 "… articulation moment study" | 9 | c | Gravity load × arm: a load. |
| T20 | §9.15 "a packaging study proving tool access with the motor and gearbox located above and inward from the spindle" | 9 | d; a + b | "Above and inward" is a one-sided comparison of boxes: a, the same condition as P3a. "Tool access" needs a keep-clear zone the engine lacks: b (a named box that must stay clear, with `clear` against it). |
| T21 | "unambiguous seating with no perceptible rocking" | 10 | a (drawn) + c | Kinematically: the holder locked to the table with no redundant constraint (the DoF ledger's "consistent", the mate's freedoms none). "Perceptible" is a trial. |
| T22 | Repeatable installation; stable return of position; resistance to QSM torque; acceptable grinder vibration; no datum loss over cycles; practical cleaning; safe bolt margins | 10 | c / c (trials) | Loads and trials ("practical cleaning" is d). |
| T23 | "compatibility with at least one QSM base and one grinder base whose upper cartridge geometries differ" | 10 | a (boxes) | Two alternatives carrying the same public connection: the brief's outline already reads this (an assembly's alternatives all carry its connections). No `require` needed: the check states it. |
| T24 | "accurate conventional turning without compromise from auxiliary-tool provisions" | 12 | b / c | b: the turning envelope as a keep-clear zone, nothing auxiliary in it. Accuracy is c. |
| T25 | "QSM and grinder … a useful multi-machining platform" | 12 | d | An aim. |
| T26 | "a component can progress from turning to milling or grinding without surrendering its primary workholding datum" | 12 | a | Locked: the workpiece's holding locked to the spindle in each machining state. |
| T27 | "cartridges can be exchanged through one robust, repeatable interface" | 12 | a (boxes) + c | One fixed connection, every cartridge carrying it: from boxes (outline). "Robust, repeatable" is c. |
| T28 | Presented through the Huron holder "at useful angular orientations without routine re-indication" | 12 | a (drawn) + c (trials) | Clear and locked at each orientation drawn as a state. Re-indication is a trial. |
| T29 | "every selected spindle seats as a rigid continuation of the Huron output body" | 12 | a + c | Locked ("rigid today means no freedom left", V&S). Stiffness is c. |
| T30 | "motor and QSM gearbox carried close to the swivel axes without obstructing the tool/work envelope" | 12 | a (drawn) + b | "Close to": a centre of mass to an axis, smaller-is-better (a target form, and a measure to an axis, OQ5). "Without obstructing": clear of a keep-clear zone, b. |
| T31 | "returning a prepared cartridge requires verification rather than a full re-indication" | 12 | c (trials) | Trial. |
| T32 | "milling and grinding loads pass through a short, demonstrably stiff structural loop" | 12 | c | Loads. "Short" could be a measure, but no loop path is drawn. |
| T33 | "the rear carriage presents specialised tooling independently of the main saddle" | 12 | a (boxes) | Freedoms: the rear carriage is not carried across the saddle's slideway. From the connection graph. |
| T34 | "future tooling can be added by designing a compliant cartridge rather than modifying the machine structure" | 12 | d | An aim of the interface; the outline reads its geometric part (T27). |

**Totals**

| | a | b | c | d |
| --- | --- | --- | --- | --- |
| Proa | 12 (P1a, P2b, P3a, P3b, P5, P8a, P13b, R1, R2, R3, R5, R6) | 4 (P1b, P2c, P10b, P17a) | 11 (P2a, P3c, P6, P11, P12, P13, P14, P15a, P16, P17b, R4) | 9 (P3d, P4, P7, P8b, P9, P10a, P15b, P17c, R7) |
| Toolroom | 14 primary (T1, T2, T3a, T3b, T19a, T21, T23, T26, T27, T28, T29, T30, T33, plus T17's and T20's subjects) | 3 (T20 access, T24, T30 obstruction) | 14 (T4–T11, T14, T19b, T22, T31, T32, T18's clamp load) | 7 (T12, T13, T15, T16, T25, T34, the method side of T17, T18 and T20) |

The two sections hold enough requirements to sort; the "not enough to sort" stop does not apply. Of the 30 c rows and sub-rows across both products, 12 are trials, not loads (OQ1).

### Finding 2: group a by boxes alone, or needing a drawn design

**From boxes, with no kernel** (`pack/brief/boxes.rs`: each state's `Arrangement` gives boxes, `overlaps`, `clearances`, `free`, `closures` and the envelope; plain arithmetic):
- envelope and extent limits: R1, R2, R3, R5, T1, T2, T3a. This works today through `limit` and `judge`.
- counts: P2b (`define :off`).
- an alternative or a cartridge carrying the same public connection: T23, T27. Read today as the design's outline.
- one-sided comparison, "nothing below" or "above and inward": P3a, P5, T20's geometry. The figures are in `boxes` (min/max z), but no statement can say it: `measure` is unsigned.
- clear: box `overlaps` exist per state.
- bears on: one box's face plane on another's, footprints overlapping. Computable from the boxes; no such check exists yet.
- locked and free on a tree of landings: P3b, T33. The `free` list (boxes carried across a connection that allows a movement in the state) answers "free". "Locked" is its absence, **unless a loop of connections closes the freedom** (the four-bar and the stays). The boxes do not count mobility, so a looped path is not yet testable from boxes.
- R6 and T3b are measurable from boxes once a centre or an axis can end a measure (OQ5).

**Needing a drawn design** (the build's facts: `InstanceFacts.bbox`, `AssemblyFacts.dof`, `.mates`, `.interference`):
- mass and centre of mass from density: P8a, T19a, T30 "close to".
- clear between solids, not boxes (a box overlap is not a solid overlap). Through a motion: P1a, P13b, T28, judged at each state or station drawn.
- locked through a loop (the ama with its stays), and seating without redundancy: T21, T26, T29.
- a limit between two realised instances' faces already reads the build's bboxes (`build.rs::verdict`). Its verdict is per state.

### Finding 3: how T8.7's hand-written tests check locked, clear and bearing, and whether a brief could say it

`crates/cad-engine/tests/proa_platform.rs`:

- **Locked.** In `sailing_the_ama_swings_fore_and_aft_without_the_stays_and_not_with_them` (:260): each plug's DoF facts are `freedoms == ["about z"]`, the lock-pin mates `pins-in-a` and `pins-in-b` are `consistent`, and `ama-1` is `pending` ("the board cannot close the loop"). The answer itself ("one stay takes the freedom out") is the test's own Grübler arithmetic (`3·links − 2·joints`) and a hand rotation of the drawn positions. A brief could say the question: `require proa.ama :locked-to proa.main-hull :when sailing`. Today's board would answer not yet testable ("`ama-1` is tbd, its mates pending; the board does not close a loop through a placeholder"). That is the honest verdict, and it is what Q13's T8.7 evidence records. The verdict would read the dof and mate facts, not the test's arithmetic.
- **Clear.** `standing` (:57), run on every state and on each stepped station (`folding_nothing_clashes_at_15_30_45_60_75_degrees`, :615) via `build_station`, asserts that no `interference` entry `interferes`. A brief could say it per state: `require proa :clear :when folding`. "Through the fold" is the test rewriting the source's `let`s at 15–75° and running the kernel once per station. No statement can ask for that: a state is one station. A sweep needs stations (Q13's T8.4 evidence). It is a separate item (OQ4).
- **Bearing ("resting on").** In `folded_the_ama_deck_bears_on_both_pads_300_under_the_pod` (:365): the pad's underside z equals the ama's top z (`near`), the pad lies within the ama's width, the interference pair is `touching && !interferes`, and the mate `ama-on-pad-*` is `pending` (the ama is tbd). A brief could say: `require proa.pad :bears-on proa.ama :when folded`. Judged from the facts the test uses (bboxes plus interference touching), it would be met today, because the kernel's touching fact does not wait on the pending mate. **The name cannot be `:rests-on`:** that key is taken by traceability (cad-core-056, "what a statement rests on"). So the condition is `:bears-on`, the test's own word.
- The width checks (`folded_overall_width_is_2550`, :345, and the `sailing_…_5000` test, :155) are already brief limits, read through `verdict(o, statement, state)`. They are the model for how a `require` verdict would be read in a test.

---

### Proposal: the form of `require`

**Shape.** In the brief's manner: verb, subject (a path), then named values, `:when <state>`, `:rests-on`, `:chosen`. One condition to a line, one verdict per state it holds in. In every state the design draws unless `:when` names one, exactly as `limit`.

```
require proa.ama :locked-to proa.main-hull :when sailing
require proa.pad :bears-on proa.ama :when folded
require proa :clear :when folding                       ; nothing overlaps anything
require proa.ama :clear-of proa.main-hull :by 50 mm :when folding
require proa :nothing-below proa.main-hull.bottom :when aground
require proa.daggerboard :needs loads :says "on a strike the board and its crush box fail before the cassette, the cassette before the hull shell" :rests-on "6"
require proa.main-beam :needs loads :says "the joints carry 10x the design load" :rests-on "9"
```

**The conditions: the smallest set that covers group a's conditions.** Each says what, never how, in a machinist's words:

| Condition | Says | From boxes | From the build |
| --- | --- | --- | --- |
| `:locked-to <path>` | no freedom between the two in the state | no connection on the landing path between them `:allows` a movement in the state or is `:released`; a path that closes a loop → not yet testable | the DoF ledger: no freedom of either relative to the other, their mates solved or consistent; any pending → not yet testable, naming the tbd part |
| `:clear-of <path>` / `:clear` [`:by <length>`] | they do not overlap (and stand at least `:by` apart); bare `:clear`: nothing in the subject overlaps anything | `overlaps` (and the least gap, from the boxes) | `interference`: none `interferes` (the gap where the kernel gives a distance; else `:by` is not yet testable from the build) |
| `:bears-on <path>` | the subject's underside sits on the other, touching, not into it | the lower face's plane on the upper face's plane, footprints overlapping | bboxes' planes plus interference `touching && !interferes` |
| `:nothing-below <path.face>` | no part of the subject stands below that face, in the state | min z of every box ≥ the face's plane | the same, on every instance's bbox |

These cover the group a rows that are not sizes: P1a, P3a, P3b, P5, P13b's clear, T20's geometry, T21, T26, T28, T29 and T33. T33 is `:locked-to` read the other way: a `require … :moves-on` with a named freedom is held back (Option note below). The sizes stay with `limit`. The counts and the outline (P2b, T23, T27) are already stated by `define` and `connect`, and the check reports them.

**Verdicts, as a limit's** (`Verdict` unchanged: `Met` / `NotMet` / `NotYetTestable`, carried in `VerdictFacts`):
- met;
- not met, with what was found, in `reason`, `figure` and `by`: "`ama-1` overlaps `main-hull-1` by 12 mm across", "free about z at `inboard-plug-a`", "`daggerboard-1` 430 mm below `main-hull-1`'s bottom" (figure and by in mm where there is one). Not met is `Breached`, as a limit's is. It does not stop the build;
- not yet testable, with the reason: "no state `aground` is drawn"; "`ama-1` is tbd, its mates pending"; "a loop of connections: the boxes do not count freedoms"; and for group c, always and only **"not yet testable: needs loads"**, never met. The checker refuses `:needs` together with a condition, so a c requirement can never be judged met.

**What it rests on, and the delta.** `:rests-on "<sections>"` and `:chosen "<what and why>"` work exactly as on `limit`. They are taken off the statement's text (the `Draft.text` rule), so the verdict names the requirement, not its source. `rests-on` (the query) lists a `require` beside the limits resting on the section. The V&S delta lists it among the statements to change or stand, unchanged in kind. The section must be a numbered heading, not an open question, as today.

**Options**

- **A. The condition as a named value on `require`** (the form above). One line per requirement, read aloud. The checker refuses an unknown condition key, two conditions on one line and `:needs` with a condition. Each condition lands with the design that first uses it (Q13: "added with the design that needs it"). Cost against the intent: low. The brief stays the five-plus-one verbs, and "says plainly that it cannot yet" is the `:needs` form. The drawback: a condition cannot be named and cited by path. A delta lists the line by its text, as it does a limit.
- **B. The condition as a defined noun**, mirroring `define` a measure and `limit` it: `define proa.ama-held :kind condition :locked-to proa.main-hull`, then `require proa.ama-held :when sailing`. A condition gets a path (citable, reusable across states and alternatives, carried by `realise`), but every requirement costs two lines plus a new node kind on the tree. It is closer to the measure pattern and further from "verb, subject, named values". Its cost to the intent is indirection, at the stage where the designer is speaking fast.
- **C. Positional condition** (`require proa.ama locked proa.main-hull`). Refused: it breaks the brief's named-values shape and AGENTS rule 11 (more than two heterogeneous inputs take named values).

**I would take A.** It is the Q13 ruling's own shape, one statement one verdict, and it costs one word. B's benefit (a condition's path) is not wanted by any row in the table. If two states ever repeat one condition, `:when` absent already covers every state.

**Held back, each its own item:** `:moves-on <path> :allows <freedom>` (a freedom required by name, from Q13's T8.5 evidence, "denied by name, not by its absence"). No row in group a needs it yet: T33 is answered by `:locked-to` absent, and the fold's turn is already said by `connect :allows`. Also held: keep-clear zones, an occupant body, a waterline, and capacities (group b).

**Not `require`.** Mass (P8a) and volume (P10b, P17a) are sizes, with a bound and "by how much", so they belong to `limit` with a unit in kg or L (`limit proa.mass :at-most ? kg`, `?` until Q41). That is a `limit` change, not this verb (OQ3).

**Cost of A**
- Words added: one, `require`, in `crates/cad-vocab/src/pack/brief.dsl` (signature, gloss and example mandatory). Its named values: `:locked-to`, `:clear-of`, `:clear`, `:bears-on`, `:nothing-below`, `:by`, `:needs`, `:says`, `:when`, `:rests-on`, `:chosen`. If the entry lands only `:needs` and `:says` plus the two conditions the proa brief needs first, the rest lands with the design that uses it.
- Files: `pack/brief.dsl`; `pack/brief.rs` (`VERBS` 5→6, `Draft` gains a condition, the parse and its refusals, the module doc); `pack/brief/boxes.rs` (judge a requirement from an `Arrangement`; a bears-on and a nothing-below reading); `cad-engine/src/build.rs` (`brief_verdicts`: the requirement from `dof`, `mates`, `interference` and `bbox`); `cad-vocab/src/lexicon.rs` and `check.rs` (the op `Require` beside `Limit` in their tables); `cad-engine/src/conformance.rs` (rendering a found-what reason); tests `brief_words.rs` and a red-then-green file; `public-api/*.txt` and `budgets.txt` if `Op` or a new reading is public; the V&S's generated appendices regenerated if the served signatures appear in them (check at the build item).
- Recorded facts: none change. `VerdictFacts` keeps its fields (found-what goes in `reason` and `figure`/`by`). No corpus brief carries a `require` line until one is written, and the kernel-run cache's salt leaves `brief.dsl` out (it lowers nothing), so no kernel result reruns. The first corpus brief to use `require` adds verdict lines: new facts, not changed ones.

## Files

- `receipts/inbox/cad-core-065.md` (this receipt). No source, doc or test file was touched. No scratch file was written in /tmp.

## Tests

No gate run, as ordered ("GATE None: nothing is changed"). No kernel run: none was needed. The locked, clear and bearing evidence is in the T8.7 test source and the facts types.

## Deviations (with reasons)

1. Category c is widened in the table to "c (trials)" for 12 rows whose referee is a sea trial or a prototype measurement, not a load (P1b, P2a, P13b, P15a, T7, T9, T10, T14, T22 in part, T28, T31, T21's "perceptible"). The prompt's four kinds have no slot for them. They are requirements on the thing, so not d, and they are not loads, so not Q15. I kept them in c so that no row was forced into the wrong kind; OQ1 asks for the ruling.
2. Proa §9 is mostly reference figures the V&S itself calls "arithmetic, not rulings". I sorted only its ruled figures (R1, R2, R3) and the 10× figure (R4) as requirements, and marked the rest d (R7).
3. For the toolroom I chose seven sections by heading (§3.4, §5.9.3, §6.1.1, §6.1.4, §9, §10, §12). §11 "Key risks and controls" was not read: risks are not requirements by heading.
4. One grep beyond the list (`density`), to confirm that "mass from a stated density" is a fact the engine already has before I classed P8a and T19a as a.

## Open questions

1. Trials: is a requirement whose referee is a sea trial or a prototype test (12 rows above) recorded with `:needs trials`, reading "not yet testable: needs trials", beside `:needs loads`? Or is it d? (A new `:needs` value changes Q15's scope, so it is a ruling.)
2. Option A or B for the condition (A recommended); and whether the entry lands all four conditions or only `:needs`, `:says` and the conditions the proa brief needs first (`:locked-to`, `:clear`).
3. Mass and volume as `limit` with a unit (kg, L), and not as `require`: is this its own item after `require`? (P8a, with the empty-weight target `?` until Q41; P10b; P17a needs both.)
4. Through a motion: is "clear through the fold" judged only at the states and stations the design draws, with the engine's sweep (stepping a state's `let`s, a kernel run per station) its own later item?
5. A measure's end at a centre or an axis (R6 "hull centre to ama centre", T3b "below the spindle axis"): extend `define :from`/`:to`, as its own item?
6. Group b's conditions (a waterline per state, a keep-clear zone, an occupant body, a capacity): each to land with the design that first needs it, or ruled out of the brief until the hydrostatic and load referees of Q15 exist?

## R/T

Open questions raised: 6 · halt: no (measured and proposed as ordered; nothing to build) · A.12 bumps: 0 · Appendix B checks added: 0.

## Notes for a later session (AGENTS rule 18)

- `:rests-on` is taken (traceability, cad-core-056). The "resting on" condition must be named something else; `:bears-on` is the T8.7 test's word.
- `Statement::measure` (`pack/brief.rs`) is unsigned (`(pb - pa).abs()`). A one-sided "below" or "above" cannot be built on it. It needs its own reading.
- `boxes.rs` `Arrangement.free` already answers "free" from boxes on a tree of landings. Loops (the stays) are invisible to it, so `:locked-to` from boxes must report a loop as not yet testable, never met.
- A `:bears-on` judged on the build can be met while its mate is `pending`: the kernel's `touching` fact does not wait on a tbd part (T8.7 test 4).

## Cleanup

Nothing needed cleaning: no build, no database, no scratch file, no worktree.
