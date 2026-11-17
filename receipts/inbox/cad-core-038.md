# cad-core-038 — T8.4: the proa's fold joint, drawn

## Step 0: the words (written before any design file)

**Existing words used.** Base: `let`, `library`, `density`, `xy`, `sketch`, `end-sketch`, `at`, `origin`, `rect`, `circle`, `pad`, `pocket`, `through`, `top-of`, `bottom-of`, `sides-of`, `walls-of`, `face-of`, `expose` (`:kind face`, `axis`, `bore`, `journal`, `bolt-pattern`), `tbd`, `part`, `instance`, `ground`, `place` (`:at`, `:travel` in deg), `variant`, `mate`, `pressed`, `bom`. No base word added, no pack changed.

**Derived words needed** (in `examples/proa/fittings.cad`, a library beside the parts):
- `flat-plate` — a plate cut from flat bar, raised from a level: the knuckle's end plate and a leaf's web.
- `pin-boss` — a round boss about a pin's centre: a leaf's barrel.
- `hinge-leaf` — one leaf of a knuckle: its web and its barrel at one level.
- `pin-bores` — the pin holes bored through the knuckle at their centres.
- `headed-pin` — a pin with a head: the hinge pin and the lock pin.

(As landed, see Deviations 1–2: `hinge-leaf` could not be one word; the rest are factored into outline + feature. Also used in the end, beyond the step-0 list: `shoulder`, `journal`, `line`, `revolve` (the turned pin), and `nearest`, `union` (the lock's holes).)

## ID
cad-core-038 · branch `main` · HEAD at receipt: see the receipt's own commit (step commits `f9901b2`, `89b8d24`, `653d081`) · pushed: no · parent: T8 dispatch row **T8.4 — the proa's fold joint, drawn** (owner, 2026-11-17: "do that"; T8's intent of 2026-11-17), `EOP-VS-PROA-001_v0.14` 4.1–4.2.

## Done
- The fold joint is drawn in `examples/proa/`: two stainless knuckles (3 + 2 leaves of 20), a pressed hinge pin, a lock pin, two tbd beam halves. Sailing and folding are variants of one source, and the board reads them as wanted. Sailing: `ama-knuckle-1 about z, locked at 0 deg` (0 freedoms between the halves). Folding: one freedom, `about z`, travel 0→180°, nothing interfering at 0, 30, 60, 90, 120, 150 and 180°.
- Steps 1–3 landed, each check-step green. **Step 4 (Fusion) not run**: Fusion is not running on this Mac (no add-in port file, no process). **Step 5 stopped** because it needs more than adding a path (Open question 1).
- Eleven derived definitions in four families (flat-plate, pin-boss, pin-bores, headed-pin), no base word, no pack change. Every size is written once as a `let` in `fold-sizes.cad`.

## Files
- `examples/proa/fold-sizes.cad` — every figure, a `let` (new)
- `examples/proa/fittings.cad` — the derived words (new)
- `examples/proa/knuckle-hull.cad`, `knuckle-ama.cad`, `hinge-pin.cad`, `lock-pin.cad` — the parts (new)
- `examples/proa/fold-joint.cad` — the sub-assembly and its two variants (new)
- `crates/cad-engine/tests/proa_fold.rs` — the fixture (new, 3 tests)
- `crates/cad-engine/tests/impact.toml` — regenerated (steps 1 and 3)
- `receipts/inbox/cad-core-038.md`

## Tests
- **Red (step 1):** `proa_fold` run with `examples/proa/` moved aside: 3 failed (`left: []`, `right: ["sailing", "folding"]`: no states, because there is no design). It was committed `#[ignore]`d with that reason (Deviation 7).
- **Green (step 3):** `proa_fold` 3 passed. The tests check:
  - sailing: the moving bodies are exactly `ama-knuckle-1 [about z, locked at 0 deg] 0` and `lock-pin-1 [about z] 1`; every other instance has dof 0; `pins-in` is consistent; no interference at rest.
  - folding: the moving bodies are exactly `ama-knuckle-1 [about z] 1`; mobility is 1; the lock pin is absent; the travel ends are (0, deg) and (180, deg), each swept, nothing interfering. At 180 the carried centre is the 0 centre turned half round (0, 100): (24.85, 8.52, 100) → (−24.85, 191.48, 100).
  - the turn: the same source rebuilt with its travel at 30–60, 90–120 and 150–180°; every end is clear.
- **The sweep has teeth** (a check by hand, not committed): turned the wrong way (−90 to −60°), the board reports `hull-knuckle-1`/`ama-knuckle-1` interfering. So the positive sense is the door-hinge sense, and a clash in the turn would be seen.
- **The parts on FreeCAD:** all four `Built`, no problems except C0034 "unpredicted" warnings (a pad or pocket into an existing solid waits on the kernel, as everywhere). The assembly's two states are `Partial`, because the beam halves are tbd. No failures.
- check-step: step 1 green (30 s), step 2 green (6 s; no test reaches the parts until step 3), step 3 green (10 s, `proa_fold` run).
- **check-item: green, total 764 s**, 11 stages, 0 failed: check-all (debug and release) 720 s; conformance 28 s, t6 53 examples and toolroom 49 examples, 0 facts differ from 1.1.4; demos 3 s; the appendix `--check`s green. Nothing beyond the gate was run: no check-exit, no volume run, no fuzz.

## Each derived word, for ruling
| Word | Signature |
|---|---|
| `plate-outline` | `( :level length :corner point2 :w length :h length -- sketch )` |
| `flat-plate` | `( :level length :corner point2 :w length :h length :thick length -- solid )` |
| `boss-circle` | `( :level length :centre point2 :dia diameter -- sketch )` |
| `pin-boss` | `( :level length :centre point2 :dia diameter :thick length -- solid )` |
| `bore-circles` | `( :level length :centres [point2…] :dia diameter -- sketch )` |
| `pin-bores` | `( :level length :centres [point2…] :dia diameter -- solid )` |
| `pin-shank` | `( point2 :dia diameter :long length -- point2 )` |
| `pin-head` | `( point2 :head diameter :head-thick length -- point2 )` |
| `pin-outline` | `( point2 :dia diameter :long length :head diameter :head-thick length -- )` |
| `pin-profile` | `( :dia diameter :long length :head diameter :head-thick length -- sketch )` |
| `headed-pin` | `( :dia diameter :long length :head diameter :head-thick length -- solid )` |

That is eleven definitions in four families: flat-plate, pin-boss, pin-bores and headed-pin (whose turned profile takes five words). Each has a gloss and an example, and none is over seven words (W0003 clear).

## Every `let` added (`examples/proa/fold-sizes.cad`)
Key: **S** = sandbox's (the prompt), **L** = session's layout, **D** = derived (a `let` takes no arithmetic), **B** = from the brief.

| let | value | | let | value | |
|---|---|---|---|---|---|
| pin-dia | Ø25 mm | S | leaf-thick | 20 mm | S |
| pin-centres | 110 mm | S | leaf-1-level … leaf-5-level | 50, 70, 90, 110, 130 mm | D |
| hinge-pin-offset | 20 mm | L | barrel-dia | Ø50 mm | L |
| hinge-pin-y | 100 mm | D | leaf-reach | 25 mm | L |
| lock-pin-y | −10 mm | D | leaf-back | 40 mm | L |
| pin-head-dia | Ø40 mm | L | leaf-span | 65 mm | D |
| pin-head-thick | 8 mm | L | leaf-width | 180 mm | D |
| pin-length | 100 mm | D | hull-leaf-x / ama-leaf-x | −40 / −25 mm | D |
| end-plate-thick | 12 mm | L | beam-side-y | −80 mm | D |
| hull-plate-x / ama-plate-x | −52 / 40 mm | D | hull-knuckle-top / ama-knuckle-top | 150 / 130 mm | D |
| beam-half-length | 1740 mm | B (4.1 "about 1.74 m") | beam-half-width / -depth | 160 / 200 mm | S |
| hull-half-x / ama-half-x | −1792 / 52 mm | D | stainless-density | 8000 kg/m3 | S |

Fits (session's): hinge pin p6 pressed in the hull knuckle's H7 (interference 1–35 µm); the ama knuckle's hinge bore D9 on it (clearance 30–95 µm); lock pin g6 in H7 both knuckles (clearance 7–41 µm).

## Masses (8000 kg/m3, solid stainless as drawn)
- knuckle-hull **8.688 kg**, knuckle-ama **6.816 kg**, hinge pin **0.473 kg**, lock pin **0.473 kg**. All four agree with hand arithmetic: the end plate 12×160×200, webs 65×180×20, the barrel's outer half-disc taking exactly the two Ø25 holes' place.
- The joint, sailing: **16.450 kg** (the kernel's sum), centre (−0.85, 11.41, 100.53). Folding (the lock pin off the joint): 15.977 kg, the parts' sum, not read separately. The tbd beam halves state no density and are not in either figure.
- At 16.5 kg a joint, solid plate is heavy for the boat. The sizes are provisional, and these figures are what they cost.

## What I laid out, and why
- **The frame:** x along the beam from the hinge pin's line (hull half −x, ama half +x), y across from the beam's centre line, z up from the beam's underside at the joint.
- **The hinge pin's position: 20 outboard of the beam's side** (y = 100), as a door hinge's pin sits. 4.2 item 3 says the folded sockets are "about 0.2 m apart". Turned 180° about a pin e outboard of a 160-wide beam, the halves' centres end 160 + 2e apart, so e = 20 puts them 200 apart with a 40 gap between the halves. It is the smallest offset that meets the brief's figure.
- **The lock pin: 110 inboard of the hinge pin** (y = −10), inside the beam's width, on the same line across the beam. Both pins carry the vertical bending across the joint, as 4.2 asks.
- **The leaves:** five of 20, stacked on the beam's mid-depth (z 50–150): hull knuckle at 50, 90, 130; ama knuckle at 70, 110. The hull knuckle has the top and bottom leaves, so the pressed hinge pin is held at both ends, and both pins' heads stand on its top leaf. Each leaf is a web from its knuckle's end plate to 25 past the pin line (a 12.5 wall round the lock pin), across from the beam's far side to the hinge pin's centre, rounded Ø50 about the hinge pin. The end plates stand 40 from the pin line, so the other knuckle's leaves are 15 clear at rest.
- **Why rounded:** with square leaves the turn clashes whatever the layout. The ama end plate's nearest corner is √(g²+20²) from the pin, always less than the hull leaf's corner √(g²+25²), so it would sweep into it. With the round end, every point of the moving knuckle and half that comes past the pin line does so on the outboard side of the pin, where only the barrels are, and the barrels sit inside the end plates' sweep. The stepped sweep confirms this.
- **The hinge as the board reads it:** knuckle to knuckle, `hinge-axis` on `hinge-axis` with the ama knuckle's lower leaf on the hull knuckle's lowest, makes a revolute joint. In sailing a layout of two holes (the pins' holes in each top leaf, 110 apart) is mated, which the locked-freedom row reads as the turn held at 0. The pins are their own parts, mated in their bores and verified as loop mates (all consistent). Deviation 3 explains why it is said this way.
- **The beam halves:** tbd boxes 1740 × 160 × 200, each on its knuckle's end plate by its end, underside and far side (the corner row: fixed, pending its tbd geometry). In the sweep they are carried with the knuckle, as children of its tree.

## V&S Q13: what in 4.2 I could check only by writing a test
1. **"Sailing: the two halves have no freedom between them."** The board reports freedoms per body against its parent. The total mobility is 1 (the lock pin's own spin), so "no freedom" had to be written as a test that picks out the ama knuckle's line and excuses the pin. A requirement word would say *between which two bodies, in which state, no freedom*: `hull-half-1 ama-half-1 rigid-between :in sailing`. The board would then walk the tree between the two and count only freedoms that move one against the other.
2. **"Folding: one freedom only, a turn about a vertical pin, through 180 degrees."** The test compares the freedom list, the unit and the ends. The word would say `… turns-about z :through 180 deg :in folding`: exactly one freedom between the two bodies, a turn, its axis vertical, its travel covering the range.
3. **"Folded: the halves lie side by side; the sockets about 0.2 m apart."** Nothing checks this. The test checks only that the carried centre turned 180° about the pin, and the 200 holds by construction (the layout above). The word would be a target (Taguchi's nominal-is-best) measured at a travel end: `hull-half-1 ama-half-1 centres-apart :at folding 180 deg :target 200 mm`.
4. **"Nothing clashes through the turn."** The board reads interference at the nominal and the two ends only. The test steps the travel. The word would ask for the sweep at a stated step (`swept-clear :every 15 deg`), so the board builds and reads the stations between the ends itself.
5. **"Made and broken afloat, by one person, without tools that can be dropped."** No geometry checks this; it stays "not yet testable" (Q15). One part could be checked: that the lock pin is held by no pressed or threaded mate, so it comes out by hand.

## Deviations (with reasons)
1. **`hinge-leaf` is not a word** (step 0 named it). A definition that raises two features leaves two solids on the stack, and the checker refuses `( -- solid )` with "body is ( -- solid solid )". No base word joins two solids, so a leaf is a `flat-plate` call and a `pin-boss` call in the part. For the entry sheet: a draughting word cannot make a fitting from two raised features unless the second is sketched on a face of the first, which a leaf's barrel, at the web's own level, is not. Not a halt, because the leaf can be said in derived words; I report it as a limit.
2. **Eleven definitions, not five.** Every first draft was over seven words (W0003 ×4). Each is factored into its outline and its feature, as shop.cad's are, and the pin's profile into shank, head and outline.
3. **The hinge is said knuckle to knuckle (axis on axis + leaf on leaf), not through the pins.** The board reads joints pair by pair. By the V&S's tree rule ("Joints by mate pair": the first path places, a loop's mate only verifies), a knuckle reached through a separate pin is placed by that pin's journal alone (cylindrical), and the pin through the other knuckle is only a verified loop. I read this from the rule and `solve.rs`; I did not build that form to see it. So "a journal in a bore twice as a hinge", as the V&S worked example puts it, is not what the board reads. The pins are drawn and mated and every loop mate is consistent, but the joint's freedom comes from the knuckles' own axis.
4. **The lock is the two pins' holes as a bolt pattern of two, taken from each top leaf (`nearest` to the top face).** A one-hole layout needs `:across`, and `walls-of` counts each leaf's wall as a hole (6 and 4 found). The locked-freedom row then holds the turn at 0.
5. **Sailing's mobility is 1, not 0:** the lock pin's own spin in its holes. It moves neither half.
6. **"The lock pin out" means the lock pin is not in the folding variant.** Its bill has no lock pin; parked on the joint, it would be a freedom the board counts.
7. **Step 1's fixture was committed `#[ignore]`d with its reason**, because check-step refuses a red test. Red was observed with the design moved aside, and step 3 lifted the ignores.
8. **The turn between the ends is read by rebuilding the same source with its travel stepped**: the board sweeps ends only (Q13 item 4).
9. **Step 4 not run.** Fusion is not live on this Mac (no `substrate/fusion/port`, no Fusion process), and a session does not start Fusion. The owner's session runs `CAD_FUSION=1` on the same source.
10. **Step 5 stopped** (Open question 1): it needs more than a path.
11. **Derived lets.** With no arithmetic in a `let`, a ruling on a sandbox size moves its derived lines too. `pin-centres` 110 moves `lock-pin-y`; `leaf-thick` moves the five levels, `pin-length` and the knuckle tops; `beam-half-width` moves `hinge-pin-y` and `beam-side-y`. Each derived line says what it derives from.

## Open questions
1. **Step 5: recording the proa as the toolroom is recorded needs more than a path.** It takes:
   - (a) a third `CORPORA` entry in `crates/cad-engine/examples/conformance.rs`;
   - (b) a `proa` arm in `other_dir`, so Fusion's single facts file names these designs `proa/<name>`;
   - (c) `crates/cad-engine/tests/shared_facts.rs` loading `1.1.4.proa.facts` with prefix `proa/` and its design count going 102 → 109, else `both_files_hold_the_same_designs` goes red at the next Fusion record;
   - (d) a full `--record` (it refuses `--corpus`), which re-records t6 and toolroom as well, with their known byte-flakes.

   Rule (a)–(d), or rule `--record --corpus <one>` first?
2. **Step 4 waits on a Fusion session.** Run on the owner's Fusion with the add-in live, once the proa corpus (OQ1) or a one-off `build_file_with(FusionKernel)` is ruled as the form.
3. **The hinge pin is pressed in the hull knuckle** (it "stays"), and the ama knuckle runs D9 on it. Is that the owner's reading of "a hinge pin that stays", or should it be captive by other means?
4. **The lock pin sits 110 inboard of the hinge pin on the line across the beam.** Is that the sandbox's intent, or should it sit along the beam (it would then hold the turn with a different lever and leaf shape)?
5. **The entry sheet's first row says "Derived words only … no base word".** That held, but a fitting raised from two features at one level cannot be one word (Deviation 1). Rule whether that is accepted as a limit, or a word that joins two solids is wanted at entry.
6. A small finding: the board's fit text reads "a interference fit" (`cad-board` mate fit report). Fix when touched?

## R/T
Open questions raised 6 · halt: no (step 5 stopped, as the prompt directs) · A.12 bumps 0 · Appendix B checks added 0.

## Cleanup
There was 541 GB free on `~`, more than 200 GB, so `target/` is kept for the next build. I removed my scratch build dir `target/proa-scratch` and my `/tmp` logs (a few kB). No databases were touched. The untracked `.DS_Store` files are not mine and are left alone.
