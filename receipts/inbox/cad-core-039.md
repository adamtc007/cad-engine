# cad-core-039 — T8.5: the proa's beam socket, drawn

## Step 0: the words (written before any design file)

**Words to use.** Base: `let`, `library`, `density`, `xy`, `sketch` (on a plane, and on a face), `end-sketch`, `at`, `origin`, `circle`, `shoulder`, `journal`, `taper`, `line`, `revolve`, `groove`, `pad`, `pocket`, `through`, `polar`, `face-of`, `walls-of`, `top-of`, `bottom-of`, `expose` (`:kind taper`, `face`, `bore`, `journal` with `:thread`, `axis`, `bolt-circle`), `tbd`, `part`, `instance`, `place` (`:at`, `:rotate`, `:travel`), `ground`, `variant`, `mate`, `pressed`, `bom`. The existing derived words reused: `pin-boss` (the draw bolt's shank and head, raised in the socket's frame) and `pin-bores` (the hinge pin's cross hole for its clip). No base word is added and no pack is changed.

**Derived words needed** (in `examples/proa/fittings.cad`), each a drawing-office action, factored into an outline and a feature as the eleven are:
- `flanged-seat`: turn the socket's seat, a flange at its foot and a round body above it.
- `taper-socket`: bore the seat's tapered socket from its mouth, with the tapped hole through its floor.
- `taper-sleeve`: turn the liner, a cone outside and a cone inside.
- `tapered-plug`: turn the beam end's plug, a cone under a neck and a round head.
- `bolt-bore`: bore a bolt's clearance hole on a turned part's axis, counterbored for its head.
- `drill-circle`: drill a ring of holes through a face, on a circle about its centre (the seat's six for the pod, the plug's four for the beam).

How the board is to read it (stated before building, so the build can prove it wrong). The plug's cone in the liner's cone is taper in taper, a revolute joint (cad-core-023 S4). The liner is held in the seat by its cone and its foot on the seat's floor, the D1 row, so it is fixed. The tight draw bolt is `pressed` in the seat's tapped hole: the board reads a threaded journal pressed into its bore as fixed. When the bolt is eased it is `mate`d there instead, which is the helical row, and the plug is carried on the bolt by its axis and the bolt head's face, a revolute joint.

(As landed, see Deviations 1, 3 and 9: the six actions above took 26 definitions, the tight bolt is `pressed`, and the liner's cones are picked with `faces-of`, `largest`, `from :nth` rather than `face-of`. Also used in the end, beyond the step-0 list: `faces-of`, `cylinders`, `largest`, `from`.)

## ID
cad-core-039 · branch `main` · step commits `cf51d1b` (0), `6ae40c6` (1), `4d92c81` (2), `316fa60` (3), `d9e8104` (4), `f0c252e` (5); the receipt's own commit after them · pushed: no · parent: T8 dispatch row **T8.5 — the proa's beam socket, drawn** (owner, 2026-11-17: "beam socket"), `EOP-VS-PROA-001_v0.15` 4.2; rulings on cad-core-038 and cad-core-038-R1. Fusion was live (`substrate/fusion/port`, 2706.1.17).

## Done
- **The beam socket is drawn** in `examples/proa/`. Its made parts are the seat (stainless), the liner (polyurethane), the plug (stainless) and an M16 draw bolt (stainless). The pod and the beam half are tbd parts with envelopes. The sub-assembly is `socket.cad`, and its two states are variants of one source:
  - **seated** (the bolt tight): the board reads `plug-1 about z`, one freedom, mobility 1. Nothing else moves. The plug has no freedom along the axis or across it.
  - **lifted** (the bolt eased by the lift): the board reads `draw-bolt-1 along z by 2 mm per turn about z` (the helical row) and `plug-1 about z`, mobility 2. The plug travels 0 to 90° and is clear at 0, 30, 60 and 90°. The plug and the bolt both stand 10.000 higher than when seated, on the axis.
- **The hinge pin is held so it can be withdrawn.** It is a g6 sliding fit in the hull knuckle's H7, `mate`d where it was `pressed`. It is kept by its head on the top leaf and by an R-clip through a Ø5 cross hole 15 under the lowest leaf. The board now reads the pin's own spin in both states. The halves are as before: sailing locked at 0, folding one turn of 0–180°.
- **The proa corpus is recorded alone** on FreeCAD 1.1.4 and on Fusion 2706.1.17 from the same source. It went from 7 to 13 designs, and every status is equal on both kernels. The t6 and toolroom facts files are unchanged.
- Each step's commit was gated by a green check-step. **check-item passed, total 136 s.**
- No base word and no pack change. There are 26 new derived definitions in `fittings.cad`. Every socket size is a `let` in `socket-sizes.cad`, written once.

## Files
- `examples/proa/socket-sizes.cad` (new): every socket figure.
- `examples/proa/seat.cad`, `liner.cad`, `plug.cad`, `draw-bolt.cad` (new): the parts.
- `examples/proa/socket.cad` (new): the sub-assembly and its two variants.
- `examples/proa/fittings.cad`: the 26 derived words.
- `examples/proa/fold-sizes.cad`, `hinge-pin.cad`, `fold-joint.cad`, `knuckle-hull.cad` (a comment only): the hinge pin change.
- `crates/cad-engine/tests/proa_socket.rs` (new, 3 tests), `crates/cad-engine/tests/proa_fold.rs` (3 tests changed, 1 new), `crates/cad-engine/tests/shared_facts.rs` (109 → 115), `crates/cad-engine/tests/impact.toml` (regenerated).
- `crates/cad-engine/examples/conformance.rs` (one doc line).
- `conformance/1.1.4.proa.facts`, `conformance/fusion-2706.1.17.facts`.
- `receipts/inbox/cad-core-039.md`.

## Tests
- **Step 1, red:** `proa_socket` 3 failed (`left: []`, `right: ["seated", "lifted"]`: there was no design). Committed `#[ignore]`d with that reason, as ruling 4 on cad-core-038 allows.
- **Step 3, green:** `proa_socket` 3 passed (ignores lifted).
  - Seated: the moving bodies are exactly `plug-1 [about z] 1`, and every other instance has dof 0. `plug-seated` is taper-in-taper and solved. `bolt-tight` is journal-pressed-in-bore. The head's loop `bolt-on-plug` is consistent. There is no travel, and the plug's centre is on the axis.
  - Lifted: the moving bodies are exactly the bolt's helical line and `plug-1 [about z]`, mobility 2, with no `plug-seated` mate. The travel ends are (0, deg) and (90, deg), each swept and clear. The plug's and the bolt's centres are each 10 higher than seated, with x and y unchanged.
  - The turn rebuilt at 30–60°: clear.
- **Step 4:** `proa_fold`'s new expectations were red on the old source: 3 failed (the pressed mate; the pin's spin missing from both lists). They were green on the new source, 4 passed. This red was not committed separately (Deviation 12).
- **Step 5:** `shared_facts` 8/8 green at the ruled tolerances, none widened. Interference is equal on both kernels, including the seated cones' contact.
- Two faults the build found and I fixed before step 2's commit:
  - The liner's cones were ambiguous (Deviation 3).
  - Seated, the liner and plug interfered by 0.2516 mm³ from rounding (Deviation 8).
- check-step timings: step 0 14 s, step 1 7 s, step 2 5 s, step 3 7 s, step 4 16 s, step 5 86 s (it ran cad-engine's and cad-mcp's suites because the facts files changed).
- **check-item: green, total 136 s**, 11 stages, 0 failed. check-all 94 s. Conformance 32 s: t6 53 examples, toolroom 49 and proa 13, 0 facts differ from 1.1.4. Demos and the appendix `--check`s green. Nothing beyond the gate was run: no check-exit, no volume run, no fuzz.
- **Statuses on both kernels:** `seat`, `liner`, `plug`, `draw-bolt`, `socket-sizes`, `fittings`, `fold-sizes`, `hinge-pin`, `knuckle-ama`, `knuckle-hull`, `lock-pin` built; `socket` and `fold-joint` partial on both (their tbd parts). The rows that changed:
  - FreeCAD: `fold-joint` (50 lines) and `hinge-pin` (19 lines), as step 4 moves them, plus the six new designs.
  - Fusion: the same two designs, plus `proa/knuckle-hull seconds` 1.0 → 1.1, which is informational and never compared.
  - Fusion's proa record took 23.8 s wall.

## The derived words, for ruling (`examples/proa/fittings.cad`)
| Word | Signature |
|---|---|
| `seat-foot` | `( point2 :flange diameter :flange-thick length -- point2 )` |
| `seat-body` | `( point2 :body diameter :high length -- point2 )` |
| `seat-outline` | `( point2 :flange diameter :flange-thick length :body diameter :high length -- )` |
| `seat-profile` | `( :flange diameter :flange-thick length :body diameter :high length -- sketch )` |
| `flanged-seat` | `( :flange diameter :flange-thick length :body diameter :high length -- solid )` |
| `tapped-floor` | `( point2 :tap diameter :cut length -- point2 )` |
| `taper-mouth` | `( point2 :foot diameter :mouth diameter :deep length -- point2 )` |
| `past-mouth` | `( point2 -- point2 )` |
| `socket-outline` | `( :tap diameter :cut length :foot diameter :mouth diameter :deep length -- )` |
| `socket-profile` | `( :tap diameter :cut length :foot diameter :mouth diameter :deep length -- sketch )` |
| `taper-socket` | `( :tap diameter :cut length :foot diameter :mouth diameter :deep length -- solid )` |
| `first-hole` | `( faces :radius length :dia diameter -- sketch )` |
| `drill-circle` | `( faces :radius length :dia diameter :count count -- solid )` |
| `sleeve-wall` | `( point2 :foot diameter :mouth diameter :deep length -- point2 )` |
| `sleeve-outline` | `( :bore-radius length :foot diameter :mouth diameter :mouth-bore diameter :deep length -- )` |
| `sleeve-profile` | `( :bore-radius length :foot diameter :mouth diameter :mouth-bore diameter :deep length -- sketch )` |
| `taper-sleeve` | `( :bore-radius length :foot diameter :mouth diameter :mouth-bore diameter :deep length -- solid )` |
| `plug-cone` | `( point2 :tip diameter :gauge diameter :long length :neck length -- point2 )` |
| `plug-outline` | `( :tip diameter :gauge diameter :long length :neck length :head diameter :head-thick length -- )` |
| `plug-profile` | `( :tip diameter :gauge diameter :long length :neck length :head diameter :head-thick length -- sketch )` |
| `tapered-plug` | `( :tip diameter :gauge diameter :long length :neck length :head diameter :head-thick length -- solid )` |
| `bolt-clearance` | `( point2 :clear diameter :cut length -- point2 )` |
| `head-counterbore` | `( point2 :head diameter :cut length -- point2 )` |
| `bolt-bore-outline` | `( :clear diameter :clear-cut length :head diameter :head-cut length -- )` |
| `bolt-bore-profile` | `( :clear diameter :clear-cut length :head diameter :head-cut length -- sketch )` |
| `bolt-bore` | `( :clear diameter :clear-cut length :head diameter :head-cut length -- solid )` |

These 26 definitions make six families: flanged-seat, taper-socket, drill-circle, taper-sleeve, tapered-plug and bolt-bore. Each has a gloss and an example, and none is over seven words (W0003 clear). Of the existing eleven, three are reused: `pin-boss` (the bolt's shank and head), `pin-head` (the plug's round head, inside `plug-outline`) and `pin-bores` (the hinge pin's clip hole).

## Every `let` added
**`examples/proa/socket-sizes.cad` (new).** Key: **S** = sandbox's (the prompt), **L** = session's layout, **D** = derived (a `let` takes no arithmetic; each derived line names its sources).

| let | value | | let | value | |
|---|---|---|---|---|---|
| taper-mouth-dia | Ø120 mm | S | plug-cone-long | 70 mm | L |
| taper-angle | 20 deg | S | plug-tip-dia | Ø83.3142 mm | D |
| taper-deep | 80 mm | S | plug-neck | 20 mm | L |
| taper-foot-dia | Ø91.7877 mm | D | plug-head-dia | Ø160 mm | L |
| liner-thick | 6 mm (across the radius) | S | plug-head-thick | 15 mm | L |
| liner-mouth-bore | Ø108 mm | D | beam-bolt-dia / -count / -pcd | Ø11 mm / 4 off / Ø130 mm | L |
| liner-foot-bore-radius | 39.8939 mm (rounded up) | D | beam-bolt-radius | 65 mm | D |
| seat-flange-dia | Ø200 mm | S | draw-bolt-dia | Ø16 mm (M16, `:thread M16x2`) | S |
| seat-flange-thick | 10 mm | S | draw-bolt-clear | Ø17 mm | L |
| pod-bolt-dia / -count / -pcd | Ø9 mm / 6 off / Ø170 mm | S | draw-bolt-head-dia / -thick | Ø24 / 10 mm | L |
| pod-bolt-radius | 85 mm | D | draw-bolt-long | 121 mm | L |
| seat-body-dia | Ø140 mm | L | draw-bolt-foot-z / -head-z | −98 / 23 mm | D |
| seat-floor | 20 mm | L | counterbore-dia / -deep | Ø26 / 12 mm | L |
| seat-body-high | 90 mm | D | plug-clear-cut / counterbore-cut | 94 / 13 mm | D |
| seat-tapped-cut | 21 mm | D | lift | 10 mm | S |
| seat-base-z | −100 mm | D | lifted-turn | 90 deg | S |
| pod-width / pod-depth | 400 / 300 mm | L | pod-corner / pod-corner-z | −200 / −400 mm | D |
| beam-end-x | −80 mm | D | beam-seated-z / beam-lifted-z | 35 / 45 mm | D |
| polyurethane-density | 1200 kg/m3 | S | | | |

`stainless-density` (8000 kg/m3) and the beam half's section (1740 × 160 × 200, `beam-side-y`) are read from `fold-sizes.cad`. They are not repeated.

**`examples/proa/fold-sizes.cad`** (step 4): `hinge-pin-length` 115 mm (L), `clip-hole-dia` Ø5 mm (L), `clip-hole-x` 7 mm (L), `clip-hole-level` 13 mm (D). `pin-length` (100) stays for the lock pin.

## Masses (from the kernel; each agrees with hand arithmetic)
| Part | Mass | How it checks by hand |
|---|---|---|
| seat | **7.864 kg** | the blank 1 699 601 mm³ (flange π·100²·10, body π·70²·90), less the taper frustum 708 733, the tapped hole 4 021 and six Ø9 holes 3 817 |
| liner | **0.181 kg** | the outside frustum 708 733 less the inside 558 094, at 1200 kg/m3 |
| plug | **7.660 kg** | the cone 505 857, the neck 183 218 and the head 301 593, less the bore 21 109, the counterbore 6 371 and four Ø11 holes 5 702 |
| draw bolt | **0.231 kg** | the shank π·8²·121 and the head π·12²·10 |
| **the socket** | **15.936 kg** | the four made parts. The pod and the beam half are tbd and state no density. Four sockets are 63.7 kg at these sizes. |

- Seated, the centre of mass is (0, 0, −36.74). Lifted, it is (0, 0, −31.78).
- The hinge pin is now 0.528 kg (was 0.473: +15 of shank, less the clip hole). The fold joint is 16.505 kg sailing (was 16.450) and 16.032 kg folding.

## What the board reports for the seated turn
**`plug-1 about z`, dof 1, mobility 1.** The plug's cone in the liner's is taper in taper, which the mate table reads as a revolute joint (cad-core-023 S4). The cone fixes the plug along the axis and across it, and it leaves the turn about the axis.
- The tight bolt is `pressed` in the seat's thread: fixed, so the bolt itself has no freedom.
- Its head on the plug's counterbore floor is a loop. The board verifies it (consistent) and never uses it to place, so it does not take the turn away.
- The clamp's friction is not a freedom the board removes. A round taper has no geometry to stop the turn. Sailing, the brief's crossed stays hold it, and they are not part of this sub-assembly.
- No `place :travel` is stated for that turn: it has no range of its own.

## V&S Q13: statements in 4.2 (and in this prompt) I could check only by writing a test
1. **"Seated: the plug does not lift and does not move sideways."**
   - The board lists the freedom that remains (`about z`). The absence of `along z` and of any across freedom is read by comparing the whole list.
   - A requirement word would name the two bodies, the state and the freedoms denied: `plug-1 seat-1 held :along z :across :in seated`. The turn would then be allowed or not by name, not by omission.
2. **"Lifted: raised by the lift."**
   - This compares an instance's place between two variants. The test reads each instance's centre of mass in both states and takes the difference.
   - The word would compare across states: `plug-1 rises :by lift :from seated :to lifted`.
3. **"Turns through at least 90 degrees, swept clear."**
   - As cad-core-038 found, the board reads interference at the travel's ends only. The test rebuilds the source at 30–60°.
   - "At least" is a lower bound on the travel, and only the range written is checked.
4. **"The bolt pulls the plug down; tight, the plug does not turn."**
   - Only the first half is the board's. The tight bolt is fixed and its head's loop is consistent.
   - That the clamp holds the turn is a load matter, not geometry. Q15 calls it "not yet testable" (the stays do that job, per the brief).
5. **"The bolt is captive."**
   - Nothing checks it. The lifted bolt's helical freedom has no range, and nothing stops it unscrewing past the lift.
   - A word would be a travel on the bolt's helical line (0 to `lift`) and a stop part, neither drawn here.
6. **"The hinge pin is held so it can be withdrawn."**
   - The new test asserts three things: no mate on the pin is `pressed`, its shank's fit is a clearance fit, and its head is a face-on-face mate.
   - Nothing checks that the pin has a clear path out along its axis, or that the clip (not drawn) is all that holds it.
   - A word would say `hinge-pin-1 withdrawable :along z :in folding`: no pressed or threaded mate, a clearance fit, and the swept path clear.

## Deviations (with reasons)
1. **"The bolt tight" is said with `pressed`.** The board reads a threaded journal pressed into a bore threaded alike as fixed: `Mate::pressed` admits the helical pair. That is the right freedom, and no base word was needed. But `pressed` reads aloud as pressing, not tightening (OQ1). Eased, the same pair is `mate`d: the helical row.
2. **The draw bolt is drawn upright, in the socket's frame, as two `pin-boss` pads, not turned like the pins.**
   - A `pressed` (fixed) instance cannot also be placed by hand (C0072).
   - A lone cylinder mate keeps the part's own axial position.
   - So the bolt must be drawn where it stands. Its thread and axis are exposed from `shank faces-of cylinders`, because `walls-of` is for a cut.
3. **The liner's two cones are picked by place, not by the face each was swept from.**
   - On a sleeve turned from one profile, `liner.outer face-of` and `liner.bore face-of` resolve Ambiguous ({Face2} or {Face2 Face4}): two cones of one angle on one axis. A cone turned and then bored at the same taper gave the same ambiguity on the bore's cone.
   - `liner bored between`, the two-solid form, passed check and built, but **the interface was silently not recorded on the part** (OQ2).
   - As landed, the outside cone is `liner faces-of largest`. The inside cone is `liner faces-of liner.brim face-of from :nth 2 off`: its centroid is 0.23 mm nearer the brim than the outside cone's, against `from`'s 0.001 tie tolerance.
4. **The liner is held by its outside cone and its foot on the seat's floor.** The mate table reads a taper with a face square to its axis as fixed (the D1 row). The liner is bonded in, so fixed is the reading wanted, though the row was ruled for a spindle nose.
5. **The pod and the beam half are placed by hand** where their pending mates (face plus a bolt circle, fixed) would put them, as the fold joint's beam halves are. The beam half's place is stated per variant (35 seated, 45 lifted). The pod's envelope sits under the seat's flange, so it shares no volume with the seat.
6. **The seat is the ground, turned up** (`place :at 0 0 seat-base-z :rotate y -90 deg`). Its flange is at its foot, bolted down to the pod, and the taper's mouth is its top.
7. **Lifted mobility is 2.** The eased bolt's helical freedom is real and is reported. The plug's turn is placed on the bolt (axis on axis and the head's face: revolute), so in this state the plug touches nothing but the bolt's head (1.76 mm radial clearance to the liner).
8. **`liner-foot-bore-radius` is rounded up to 39.8939** (exactly 39.89384). At 39.8938 the liner's inside cone came out a hair steeper than the plug's, and the two shared 0.2516 mm³ at the plug's tip. That is rounding in the lets, not a design overlap.
9. **26 definitions, not 6.**
   - The step-0 actions are kept as the feature words.
   - Each is factored into outline and profile under W0003, which counts labels and names as words.
   - `past-mouth` is shared by the socket. `hole` cannot be named inside a word's sketch (`unknown word hole`), so `drill-circle` patterns the pocket (`polar :count :about z`, the spindle's drive slots' form) rather than the circle.
10. **The assembly names its parts `taper-seat`, `seat-liner` and `beam-plug`.** The plain names clash with the solids named in their own files (PartNameInItsFile).
11. **The liner's 6 is read across the radius** (5.91 square to the cone). Stated on the `let`.
12. **Step 4's red was observed and not committed separately.** The prompt makes step 4 one commit. The new expectations were run red against the old source, then the source was changed in the same commit.
13. **The hinge pin's clip is named, not drawn:** an R-clip of Ø4 wire on a lanyard, through a Ø5 cross hole (exposed as `clip-hole`, a bore). The cross hole is drilled by `pin-bores` from 13 above the pin's axis. The shank grows 100 → 115, so the pin stands 15 under the lowest leaf, outboard of the beam.
14. **Sizes I chose** (each a `let`, listed above):
    - the seat body Ø140 (a 10 wall at the mouth) and the floor 20;
    - the plug's cone 70 (10 over the floor) with a neck 20 and a head Ø160 × 15, the beam half's width;
    - the beam bolts 4 × Ø11 on Ø130;
    - the bolt's head Ø24 × 10, in a Ø26 × 12 counterbore 2 under the plug's top;
    - Ø17 clearance;
    - the pod's envelope 400 × 400 × 300;
    - the axis 80 from the beam half's end, under its centre line.

    The M16's 2 mm pitch makes the lift exactly 5 turns.
15. `examples/conformance.rs`'s doc line now names the beam socket in the proa corpus. Nothing else in it changed.
16. The owner committed `bbaa41f` (ShapeManager, not Parasolid) during step 4. Its files were not touched or swept into a step commit.

## Open questions
1. **A word that reads "tightened" for a threaded pair made fixed?** `pressed` works on the board. A derived alias, or a base word, is the owner's to rule. I did not add one.
2. **`between` on two solids is accepted at check but exposes nothing.** The part built `Built` and the interface was missing from its facts, with no problem raised. By Law 8 this should be refused at check or recorded. T8.1 removed "the two-solid `between`", and the gloss still describes it. Fixture first, when ruled.
3. **Two cones of one angle on one axis resolve Ambiguous** (Deviation 3), as cad-core-037 OQ2's seam does. Is it a carried row, so that `face-of` reads a sleeve's two cones?
4. **The draw bolt's captivity and the hinge pin's clip** are stated but not drawn (Q13 items 5 and 6). Should they be drawn, as parts or as a travel range, when the brief names them?
5. The liner is fixed by the D1 row (taper with a face). Is that the reading for a bonded liner, or should a bond be its own word (the brief: "how the stainless fittings are bonded into the laminate is open")?

## R/T
Open questions raised 5 · halt: no · A.12 bumps 0 · Appendix B checks added 0.

## Cleanup
There is 536 GB free on `~`, more than 200 GB, so `target/` is kept for the next build. I removed my scratch directory `target/proa-scratch` (a scratch build test kept out of the tree, its build output and the check-item log, a few MB). The tests' own outputs under `target/proa-socket` are ordinary test output and were left. No databases, no fuzz, no worktrees. The untracked `.DS_Store` files are not mine and are left alone.
