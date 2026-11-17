# cad-core-041 — T8.7: the proa's platform, in envelopes

## Step 0: how the three states and the loop are said (written before the design is committed)

**One design, three variants** in `examples/proa/platform.cad`: `sailing`, `folding` and `folded`. Every figure is a `let`, in `examples/proa/platform-sizes.cad` beside the fold joint's and the socket's. A position that only one state has is its own `let`, named by that state. The frame is x along the hull from its middle, with the beams at x −1850 (beam a) and +1850 (beam b); y across from the hull body's centre line, + toward the ama; z up from the water.

**The loop** runs hull, socket, half, joint, half, socket, ama. The board places along a tree from the ground and only verifies a mate that closes a loop. The four beam halves are tbd envelopes, so every mate through a half waits on it (`pending`) and the board places nothing across it. Each state therefore says where every group stands:
- **Placed by hand and grounded:** the hull body, the four seats, the four lugs and the four halves. A half is grounded so that the board's tree stops at it and does not reach one group through another's pending half.
- **Placed by hand on pending mates:** the pods, the pads and the ama. Also each joint's first knuckle (the knuckle-hull side), which is pending on its half.
- **Placed by hand on their mates:** the other knuckle, the bolts and the stays. Their mates keep that place or refuse it (C0086).
- **Placed by the board from their mates:** the liners, the plugs and the pins.
- **Verified where they stand:** every other mate between made parts, as a closed loop. These are the hinge, the leaf, the lock, the pin heads, each bolt's head on its plug, and each stay's second end on its lug.

The loop mates through the halves (each half on its plug, bolted, and on its knuckle's end plate) are written, and they stay pending. What the board cannot check there is said in the receipt and not worked round.

**The states.**
- **Sailing:** the beams straight, every socket seated, both lock pins in, both stays on. Each stay ends square on its two lugs' faces.
- **Folded:** the halves along the hull beside each other, the joints open 180°, every socket seated again, the lock pins out, the stays off. The ama sits under the ama-side pod, its deck on the two pads.
- **Folding:** the stays off, the lock pins out, every socket lifted (socket.cad's lifted state). The state is the fold's middle station, with each hull-side half turned 45° about its socket toward the other beam, each joint open 90° and each ama-side half turned 45° back; the ama comes straight in. The other stations are the same source with the folding `let`s stepped through the fold (a test).

**The measurements** are read from the build's facts: instance boxes, interference (volume, touching), mate states, the stays' kernel volume and box, and the DoF ledger. A figure that is the test's own arithmetic and not a kernel or board fact is marked as such.

(As landed, see Deviations 2–4: the halves, not the knuckles, are grounded; the seated bolts are run down their thread, not `pressed`.)

## ID
cad-core-041 · branch `main` · step commits `87ba3cc` (0), `2a76416` (1–2), `1f1a6ca` (3), `59c506a` (4), `519076a` (5); the receipt's own commit after them · pushed: no · parent: T8 dispatch row **T8.7 — the proa's platform, in envelopes** (owner, 2026-11-17: "carry on"); `EOP-VS-PROA-001_v0.17` sections 2, 3, 4, 4.1, 4.2, Q13, Q14, Q16; "Notes for sessions writing derived words" and the rulings on cad-core-039. Fusion was live (`substrate/fusion/port`, 2706.1.17).

## Done
- **The platform is one assembly in `examples/proa/platform.cad`** with three variants: `sailing`, `folding` and `folded`.
  - **Envelopes (tbd):** the hull body, the lee pod, the ama-side pod, the ama, and the four beam halves.
  - **From what is drawn:** two fold joints (`knuckle-hull`, `knuckle-ama`, `hinge-pin`, `lock-pin`) and four beam sockets (`seat`, `liner`, `plug`, `draw-bolt`). These part files are unchanged.
  - **New and simple:** `stay.cad` (two off), `stay-lug.cad` (four off, one on each seat) and `saddle-pad.cad` (two off).
- **Instances and mates.** Sailing has 40 instances; folding and folded have 36 each (no stays, no lock pins). Every state builds Partial on FreeCAD 1.1.4 and on Fusion 2706.1.17, with no failure and nothing interfering. Each variant uses 15 kernel calls of its 200.

  | State | solved | verified (`consistent`) | pending |
  |---|---|---|---|
  | sailing | 30 | 12 | 32 |
  | folding | 28 | 2 | 32 |
  | folded | 24 | 6 | 34 |

- **The eight measurements** are tests in `crates/cad-engine/tests/proa_platform.rs` (9 tests). Their figures are in the table below.
- **The proa corpus is recorded alone on both kernels** and grew from 13 to 18 designs. Every status is equal on both (25 rows). Interference is equal on both. The t6 and toolroom facts files are unchanged.
- **Gates.**
  - check-step was green before each step commit: 6 s, 11 s, 9 s, 15 s and 60 s.
  - **check-item passed: total 105 s**, 11 stages, 0 failed (check-all 70 s, conformance 30 s: t6 53, toolroom 49, proa 18, 0 facts differ).
- **No base word, no derived word, no pack change.** The new parts use `flat-plate` from `fittings.cad` and base words.

## The eight measurements: brief against measured

| # | What | Brief (given or implied) | Measured | Difference |
|---|---|---|---|---|
| 1 | Sailing: hull body's lee side to the ama's outer side | at least 5000 (2) | **4974** | **26 short** |
| 2 | Sailing: overall width, the lee pod included | 5800 (5000 plus the lee pod's 800, Q16) | **5774** | 26 short |
| 3 | Folded: overall width | at most 2550 (2) | **2550** | 0. The ama is placed by the brief's 300 under the pod (Q16), so this figure is the brief's arithmetic, read back. |
| 4 | Folded: the ama's deck against the pads, and its overlap under the pod | deck on the pads (4.2); 300 under (Q16) | **deck touching both pads** (the kernel's fact: no common volume, no distance; pad underside = deck = 450); **overlap 300** | 0 |
| 5 | Folded: the gap between the two elbows (beams 3700 apart) | "about 0.2 m to spare": 3700 less twice 1740 = 220 (4.1) | **226** (knuckle tip to knuckle tip, 25 past each pin line) | +6 against 220 |
| 6 | Through the fold, at stations between its ends: nothing clashes | — | **no interference** at 15°, 30°, 45° (the folding state as written), 60° and 75°: every socket lifted, stays off, lock pins out | — |
| 7 | Each stay's length, sailing | "about 5.1 m", hull-side socket to ama-side socket (4.2) | **4855.33 lug face to lug face** (run 4851.21 in plan, fall 200); **5045.17 socket axis to socket axis** | **−54.83** against 5100, axis to axis |
| 8 | Sailing: can the ama move fore and aft? | the stays stop it (4.2) | **Without the stays: yes**, one freedom (the locked beams make a four-bar parallelogram). **With either stay: no.** With both: no, and one stay is redundant (the crossed pair, one working on each tack). | as the brief. **The board did not compute this; the test did** (below). |

**Why 1 and 2 are 26 short.**
- As drawn, the beam moves the ama 3224 between sailing and folded. That is 3424 socket to socket (two 1740 halves less twice the socket's 80, plus the joint) less the folded 200 between the sockets.
- The brief's budget (4.1) needs 2450 + p − o + 550 = 3250 for p = 800 and o = 300.
- I placed the folded ama by the given 300, so the shortfall shows sailing, and I adjusted no size.
- The other derived figures:
  - socket to socket is 3424, against Q14's "about 3.5 m" (−76);
  - the folding span (the pod's edge to the ama's inner side, sailing) is 2924, against Q16's 2.95 m (−26).
- Any one of these would close the gap; none is a session's call:
  - each half 13 longer (1753);
  - an overlap of 274 instead of 300 (folded width then 2576);
  - a smaller lee pod.

**Other figures the brief implies, measured.**
- **The ama-side pod is 50 deep where the seats stand.** Its underside is at 600 (Q14); a seat's foot is 100 under the taper's mouth, so it stands at 650 for the hull-side mouth at 750.
- **One beam half must step 200.** The hull-side socket is 200 higher than the ama-side one (750 against 550), both pins are vertical, and the drawn plug heads and knuckles are level.
  - The joint stands level with the hull-side half.
  - The ama-side half's envelope is 400 deep (`ama-half-depth`): its underside on its plug, its top level with the hull-side half's.
- **The elbow passes over centre.** The hinge pin stands 100 beside the beam's line, so straight, the two halves are not quite in line. Starting the fold, the ama first goes **out by up to 5.836** (about 3.3° in) before it comes in. This is the test's arithmetic.

## What the board could not solve or check
- **The loop.** Every mate through a beam half waits on the tbd envelope: each half on its plug, bolted, on its knuckle's end plate, under it and beside it. That is 20 mates per state.
  - The board places nothing across a half, so it cannot move the linkage, close the loop, or say whether the ama can move.
  - Each state therefore states every group's position by hand. The board checks only the mates between made parts:
    - **solved:** placed by their mates, or a hand place kept on its mates (C0086 would refuse one off them by more than 1e-6 mm);
    - **consistent:** verified where they stand. These are the pins' second bores, each bolt's head on its plug, the locks with the lock pins through, and each stay's second end on its lug.
- **Pending in every state (32; folded 34).**
  - the pods on the hull (2);
  - the pads under the pod (2);
  - the seats on the pod and on the ama, face and bolt circle (8);
  - the 20 half mates;
  - folded only: the ama's deck on the two pads (2).
  - The kernel's interference facts still say the pads touch the deck and nothing clashes, but the board's mates are pending.
- **Measurement 8** is not the board's. The ledger reads the ama as pending (sailing: `ama-1` 0 freedoms, pending). It reads each seated plug "about z", which are the four-bar's joints, and the outboard knuckle "about z, locked at 0 deg". The planar count and the swing check are the test's.
- **The fold's stations** other than 45° do not exist on the board. The test copies the corpus, rewrites the 23 folding `let`s from its own arithmetic, keeps only the folding variant and builds that. Its arithmetic at 45° equals the file's lets to 1e-9.
- **The DoF ledger counts stated positions as grounds.** It has 13 grounds: the hull body, 4 seats, 4 lugs, 4 halves. Its mobility (30, 24, 27) counts the pins' and plugs' spins, the bolts' helices, the pending envelopes' planar freedoms and the stays' face freedoms. It is not the platform's mobility.
- **The plugs' turn about their axes is not stated per state.** A `place` takes one rotation, and the plug is stood up by its mates. Each plug's beam-bolt circle is therefore not turned with its half; that mate is pending anyway.
- **The brief's limits** (≥ 5.0 m, ≤ 2.55 m) are checked by the test only. No word states a limit (V&S Q13).

## Every new `let` (137, all in `examples/proa/platform-sizes.cad`)
The file marks each one: brief, working (the brief's working assumptions, used as they stand), sandbox, session or derived.
- **Brief / working:**
  - `ama-width` 550 (brief);
  - `hull-body-width` 900, `lee-pod-overhang` 800, `ama-pod-overhang` 600, `ama-under-pod` 300 (Q16);
  - `pod-underside` 600, `ama-deck` 450, `hull-socket-mouth` 750, `ama-socket-mouth` 550 (Q14).
- **Sandbox:** `hull-length` 8000, `ama-length` 5850, `ama-depth` 600, `pod-length` 4500, `pad-thick` 150.
- **Session (chosen):**
  - `hull-body-height` 1500, `hull-bottom` −500, `lee-pod-height` 600;
  - `hull-socket-y` 940: the hull-side socket 110 in from the pod's edge, its seat's flange 10 inside the edge and the folded ama-side half 10 outside it;
  - `pad-length` 300, `pad-width` 200, `pad-corner-y` 820;
  - `lug-thick` 20, `lug-wide` 30, `lug-high` 80, `lug-in` 75;
  - `wire-size` 10, `stay-eye-long` 40, `stay-eye-in` 10;
  - `stay-1-z` 710, `stay-2-z` 680: stay 1 30 over stay 2, so the crossed pair pass.
- **Derived (no arithmetic in a let):**
  - corners and edges: `hull-corner-x`, `hull-corner-y`, `pod-corner-x`, `lee-pod-corner-y`, `ama-pod-corner-y`, `ama-pod-edge-y`, `ama-pod-depth` 50, `ama-bottom`, `ama-corner-x`;
  - beam stations, heights and sockets: `beam-a-x` −1850, `beam-b-x` 1850, `hull-seat-z`, `ama-seat-z`, `hull-joint-z` 785, `ama-half-z` 585, the four `*-lifted-z`, `ama-socket-sailing-y` 4364, `ama-socket-folded-y` 1140, `ama-socket-folding-y`, `ama-socket-off` 115;
  - the stepped half: `ama-half-depth` 400, `ama-half-step-z` −200;
  - the ama: `ama-sailing-y` 3974, `ama-folding-y`, `ama-folded-y` 750;
  - pads, lugs and stays: `pad-a-x`, `pad-b-x`, `pad-z`, `lug-side`, `lug-out` 95, `hull-lug-z`, `ama-lug-z`, `stay-hull-x`, `stay-ama-x`, `stay-eye-side`, `stay-eye-foot`, `stay-run` 4851.2078, `stay-drop` −200, `stay-drop-top`, `stay-1-turn` 42.7813°, `stay-2-turn`, `lug-1-ama-turn`, `lug-2-ama-turn`, `inboard-lug-{a,b}-{x,y}`, `stay-{1,2}-{x,y}`, `outboard-lug-{a,b}-x`, `outboard-lug-{sailing,folding,folded}-y`.
- **Per-state positions (derived):**
  - sailing, 14: the hull-side knuckle `x y turn` per beam, and the halves' `x y`;
  - folding, 20: `x y turn` of each knuckle and `x y` of each half, both beams;
  - folded, 14: the shared `inboard-knuckle-folded-y/turn`, `outboard-knuckle-folded-y/turn`, `inboard-half-folded-y`, `outboard-half-folded-y`, and each instance's x.
- **Read by no `.cad` line, kept as reference figures:**
  - `ama-pod-edge-y`, `ama-deck`, `ama-under-pod` and `ama-half-step-z`, which derived lets follow from;
  - `ama-socket-off`, `lug-in`, `lug-out` and `stay-run`, which the test reads.

## V&S Q13: statements I could only check by a test
1. The brief's two width limits (≥ 5000 sailing, ≤ 2550 folded). They are subtractions over instance boxes; no word states a limit.
2. The fold's kinematics: where every knuckle, half and the ama stand at a station, that the ama comes straight in, and the over-centre 5.836.
3. Every station but the middle one: the test steps the folding `let`s in a copy.
4. Whether the ama can move fore and aft, with and without the stays: the planar count and the stays' change of length under a 1° swing (about ±40 mm).
5. A stay's length. The board verifies its plan run lug face to lug face (the second end's mate). Its true length is the test's sum of the kernel's volume and box.
6. That every pending mate is pending only because one end is tbd.

## Files
- `examples/proa/platform.cad` (new): the assembly and its three variants.
- `examples/proa/platform-sizes.cad` (new): 137 lets.
- `examples/proa/stay.cad`, `stay-lug.cad`, `saddle-pad.cad` (new): the parts.
- `crates/cad-engine/tests/proa_platform.rs` (new, 9 tests); `crates/cad-engine/tests/impact.toml` (regenerated).
- `crates/cad-engine/tests/shared_facts.rs`: 115 → 120 designs, and the `TURNED_BOXES` list (Deviation 8).
- `crates/cad-engine/examples/conformance.rs`: one doc line.
- `conformance/1.1.4.proa.facts`, `conformance/fusion-2706.1.17.facts`: proa rows only.
- `receipts/inbox/cad-core-041.md`.

## Tests
- **Red observed first.**
  - All nine failed before the design existed: line 51, "the platform's states" (no variants), and the folding guard (no `platform-sizes.cad`).
  - Before step 3, the seven tests then in the file failed against the sailing-only tree.
  - Before step 4, all nine failed against the sailing-and-folded tree.
- **Green:** `proa_platform` 9/9; `shared_facts` 8/8; `proa_fold` and `proa_socket` untouched and green.
- check-step green on every step commit; **check-item passed, total 105 s.**

## Deviations (with reasons)
1. **Steps 1 and 2 are one commit, as the prompt asks.** The folded measurements (3, 4, 5) landed in step 3 and the folding ones (6, plus the station guard) in step 4, each red observed first against the tree without its state. A red test cannot pass the `&&`-gated check-step.
2. **The seated bolts are run down their thread (`mate`, helical) and placed where they stand, not `pressed` as in socket.cad.**
   - A `pressed` bolt cannot be placed by hand (C0072).
   - Unplaced, a lone journal-in-bore keeps the child's own height along the axis, which is socket.cad's frame and not the platform's (the head 785 under its plug).
   - Grounding it is refused (C0069: a mate between two grounded instances).
   - The board therefore reads each seated bolt as one helical freedom where socket.cad reads it fixed. Its head on the plug is verified (`consistent`).
3. **The halves are grounded where stated; the knuckles are not.**
   - C0069 refuses even a pending mate between two grounded instances, so a half and its knuckle cannot both be grounded.
   - The board's tree walks pending mates. Without a ground at each half, one group was reached through another's pending half: the pins kept their own height, and an ama-side plug was left unplaced.
   - Grounding the halves stops the walk there.
   - **Instance order decides each parent.** Beam b's ama-side half is instanced before its hull-side half, so that each joint's root is its knuckle-hull side, the one the pins' heads stand on.
4. **The lugs are separate parts, placed and grounded, not mated to the seat.** The seat offers no flange-top face, and I left `seat.cad` unchanged so the socket's facts would not move.
5. **The stay is drawn as a square bar of the wire's size**, with a block 10 in from its hull end standing for the turnbuckle. Its 200 fall is drawn into the part (a sketch on the block's front face) because `place` turns a part about one axis only. The stay's two ends are each a face of their own: with the block flush with the end, the end face merged and read Ambiguous.
6. **Beam b uses the fold joint the other way round:** its knuckle-ama on the hull side. The joint is handed (the pin stands on one side of the beam), and this is the only way both elbows fold toward each other with the ama-side halves outboard.
7. **The folded state seats the sockets again.** The brief is silent; the beams carry nothing then, and seated they do not rattle.
8. **`shared_facts.rs` gains an exact list, `TURNED_BOXES`.** Eight rows: the stays, and the folding state's knuckles at ±45° and ±135°.
   - ShapeManager's box of an occurrence turned off a right angle is the part's own box carried by the turn. OCCT's is the shape's box.
   - On these rows the test requires equal volumes and Fusion's box to hold OCCT's, and a listed row that agrees is refused too.
   - The other tolerances are unchanged. This is a test change, for ruling.
9. **Reading beyond the READ list.** To write the platform I read:
   - the vocab pack `.dsl` files (the words' signatures);
   - four other examples for word usage;
   - cad-board's solver and cad-engine's outcome and build code (how the tree is built, C0069/C0072/C0086, what facts exist);
   - the gate scripts, `conformance.rs` and the receipts of cad-core-039/040 (the recording procedure).
   - I did not read the V&S.
10. **The lug positions were first worked out by hand and were 0.0005 off.** C0086 refused the stay at 0.001 mm; every such figure was then computed (10 decimals).
11. **The station test builds four more designs**, about 10 s warm.

## Open questions
1. **The sailing width is 26 short of the brief's 5.0 m** at the given figures (table, measurement 1). What moves: the halves (1753), the overlap (274), the lee pod, or the limit?
2. **The sockets' 200 difference in height with vertical pins forces one half to step** (drawn as a 400-deep envelope). Should the brief say where the crank is, or set the two socket heights equal?
3. **The ama-side pod is 50 deep where the seats stand.** Should the seat stand in a recess, the pod be deeper, or the hull-side socket be higher?
4. **The joint's part names (knuckle-hull, knuckle-ama) do not fit beam b,** whose knuckle-ama is on the hull side. Name them by their leaves (three-leaf, two-leaf)? This is a naming ruling.
5. **The elbow goes over centre (the ama out 5.836 first).** Is that wanted (it helps hold the beam straight), or should the pin stand on the beam's line?
6. **A carried row, perhaps:** a tbd part that is a rigid link of stated length and sites. It would let the board close the loop, move the linkage and answer measurement 8 itself.
7. **A carried row, perhaps:** `place` with a turn about more than one axis, or about any axis. The stay's fall had to be drawn into the part.
8. **For the substrate findings:** Fusion's occurrence boxes (Deviation 8).

## Notes a later session would need (kept here, nowhere else)
- **C0069** refuses any mate between two grounded instances, including a pending one.
- **The tree walks pending mates, breadth first from the grounded roots in instance order.** Behind a tbd part, ground the tbd envelope to stop the walk; order the instances so that each group's intended root is reached first.
- **A pending, hand-placed instance keeps its place**, and its children are placed from it.
- **`pressed` cannot be placed by hand (C0072),** and a lone journal mate keeps the child's own axial height. In an assembly whose frame differs from the sub-assembly's, say a tightened bolt as helical and place it.
- **C0086's tolerance is 1e-6 mm.** Compute every hand placement on mates to about 10 decimals; never work one out by hand.
- **`<block> front-of sketch :from lower-left`:** the sketch's x is the part's x and its y the part's z. A pad from it rises toward −y.
- **A pad whose end face is flush with another pad's face merges with it,** and a named line's `face-of` reads Ambiguous (`{} or {FaceN}`). Keep it off.
- **A solid cannot be named `pad`:** the word is read.
- **The station pattern:** copy `examples/proa`, rewrite the state's `let`s, keep only that variant's blocks, then build (`proa_platform.rs` `build_station`).
- **Timings:** recording the proa corpus took 16 s on FreeCAD and 53 s on Fusion.

## Cleanup
- I removed my scratch files outside `target/` (`/tmp/cad041`, and the scratch test I kept out of `crates/*/tests` during every gate) and `target/scratch-041`.
- `target/` is kept: 509 GB free, above the 200 GB line.
- No databases or worktrees were used.
