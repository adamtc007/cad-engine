# cad-core-042 — T8.8 entry: the board reasons through the fold

## ID
cad-core-042 · branch `main` · fixture commit `b4a3610`; the receipt's own commit after it · pushed: no · parent: T8 dispatch row **T8.8 — the board reasons through the fold** (cad-core-041 OQ6; owner, 2026-11-17: "yes"), and "Rulings on cad-core-041" ruling 1. This is an entry: nothing was built to keep, and no lexicon, solver or design was changed.

## Done
- **Measured on a planar four-bar**, four drawn bars on pin joints, then with two bars as placeholders. Built on the headless kernel. The table is below.
- **The answer to question 1 is both.**
  - The placeholders stop the tree: a placeholder's interfaces have no site, so every mate that touches one is pending and nothing is placed through it.
  - The solver stops the loop, even with every bar drawn:
    - it places only along the tree;
    - it counts the tree's freedoms (3), not the linkage's (1);
    - it cannot move the linkage: a travel carries the loop open and says nothing, and a hand angle is refused.
- **One fixture is committed, ignored:** `crates/cad-engine/tests/four_bar_entry.rs`. It asserts today's behaviour, so each row T8.8 changes goes red.

## Question 1: the measurements
The linkage, in the assembly's frame, each bar drawn where it stands:
- ground O1 (0,0) to O2 (200,0);
- crank O1 to P (0,100);
- coupler P to Q (200,150);
- rocker O2 to Q.

The links are 200, 100, 206.155 and 150, a Grashof crank-rocker. Each pin joint is two mates, axis-on-axis and face-on-face, which the mate table reads as revolute (5 removed). Instance order: ground, crank, rocker, coupler. The coupler's two mates on the rocker close the loop.

| # | Case | Board places it? | Loop mates | Ledger (mobility; each) | Moves it? | What it says |
|---|---|---|---|---|---|---|
| 1a | Drawn, at rest | **yes**: every instance solved from its tree mate (identity, because each bar is drawn where it stands) | `loop-pin`, `loop-on-rocker`: **consistent** | **3**: crank, rocker and coupler each 1 "about z". The linkage has **1**. | — | Built. Nothing says that two of the three freedoms are taken by the loop. |
| 1b | Drawn, `crank-1 place :travel 0 deg 30 deg` | yes | consistent at the nominal | 3 | **No.** `swept` turns the crank's subtree rigidly: the crank and, as its child, the coupler. The rocker stays. | **Built, with no failure and no interference at either end.** At 30° the coupler's pin stands at (98.205, 229.904), **129.41 mm off the rocker's** (200, 150). Carried mass is 2.151 kg and its centre moved from x 79.76 to 14.16: the coupler went with the crank. **The loop is not re-verified at a travel's end, so it is carried open unsaid.** |
| 1c | Drawn, the crank turned by hand 30° (`place … :rotate z 30 deg`) | the crank where it is placed; the coupler from it, **keeping its drawn turn** (its free turn is kept at zero) | `loop-pin`: **C0070, "the two axes are 51.764 mm apart"** | — | **No.** Given one angle, it does not find the rest. | **Refused.** The true linkage at crank +30°: rocker +19.939° (to 109.939°), coupler +1.266° (to 15.302°), Q at (148.847, 141.008). The other branch, Q at (72.582, −79.149), is the crossed assembly. |
| 1d | The crank drawn lying along its own x | the crank along x (its free turn kept at zero from its own frame) | **C0070, 141.421 mm apart** | — | — | Refused. **The board closes a loop only where the author has already drawn or placed it closed.** Turned by hand to 90°, it builds and both loop mates are consistent. |
| 1e | Crank and rocker as placeholders (the proa's case: both links on the ground are tbd) | **no**: nothing is placed through a placeholder | **all 8 mates pending**, the ground's own included | 3, crank, rocker and coupler **pending**, "about z" and "about the axis" (predicted from the mates' kinds) | no | Partial. Each unplaced envelope stands at its own frame's origin, so the kernel reports it **clashing with the ground** (7803.65 mm³ each; crank and rocker 56000 mm³). These are artefacts of placing nothing. The drawn coupler is not placed either. |
| 1f | Crank and coupler as placeholders (two tbd in series) | the rocker **solved** (drawn, on the ground); nothing else | 6 pending, 2 solved | 3, crank and coupler pending | no | Partial, with the same envelope clashes at the origin. |

**What changes with placeholders in the loop.** Without placeholders, the board places and verifies the loop but cannot count or move it. With them, it does not reach the loop at all. A tbd part's interface has a kind and a size and no site, so `mate_pending` is true for every mate on it, and the solver skips a pending pair (`solve.rs`, `solve`). This is why the platform had to ground the four halves and state every position by hand (cad-core-041, Deviation 3).

**Read from the code, consistent with the table:**
- The solver is the tree of the 2026-10-24 ruling on cad-core-005: closed form outward from the ground, a loop's mate verified and never placed by (`Board::solve`, `Board::tree`).
- `redundant_mates` are "never counted in the ledger", which is why the ledger reads 3.
- `Board::swept` moves the instance and every instance whose tree parent moves, rigidly. It never consults the redundant mates.

## Question 2: the smallest change on the platform
Three options. Each builds on the one before.

Three things are asked of the board:
- (a) place the ama from the beams;
- (b) say whether the ama can swing fore and aft, with and without a stay;
- (c) find the folded position from the folding one.

**Option 1: located placeholders.** A tbd part's interface says where it stands on the envelope (the source form is in question 3). The board resolves its geometry from the envelope, as it does a made part's from its facts.
- **Buys:**
  - (a) Every mate through a half, a pod or the ama is solved or verified instead of pending (20 half mates a state, plus the pods', the seats' on the ama and the pads': 32 of them in sailing).
  - The ama is placed from beam a. Beam b's chain is verified at the ama (consistent, or C0070 with the distance).
  - The halves need not be grounded to stop the walk. Each state's hand positions shrink to the angles: one turn per plug about its seat, and the joints' opening.
  - The 26-short sum and the 200 step are read from the board, not the test.
  - The fixture's 1e and 1f become 1a.
- **Costs:**
  - In cad-vocab: the face words take a tbd part with an envelope; `expose` takes one key, `:centre`, on a tbd site; and three refusals: a face word on a tbd with no envelope, a centre off its face, a cylinder envelope's faces.
  - In cad-board: a tbd interface's geometry from its envelope and the face it names; `mate_pending` false for a located one.
  - In cad-engine: placed envelopes in the facts.
  - No new word; the lexicon stays at 79. About one item.
- **Leaves undone:**
  - (b): the ledger still counts the tree. The platform sailing would read about 3 for the four-bar of hull, beams and ama, not 1.
  - (c): the stations are still the author's angles. The board checks them; it does not find them.
  - The contract a located placeholder makes, that the made part offers the same sites, is not checked until a half is drawn (open question 4).

**Option 2: option 1, plus the loop's own mobility.** After placing, the board writes each mate's conditions as residuals at the placed station, from the same sites `verify` already reads. The mobility is six per free instance less the rank of their Jacobian. The ledger keeps the Grübler count as the necessary figure and adds this one as the instantaneous one, naming each freedom that is left by the body that moves most.
- **Buys:**
  - (b): the four-bar reads 1. The platform sailing, locks in and stays off, reads 1 with the ama "along x" (the parallelogram's coupler translates), less the parts' own spins (pins, plugs, bolts on their axes), which are reported as today.
  - With one stay it reads 0. With two it reads 0 and names the second stay's mate redundant.
  - The test's ±40 mm-per-degree argument in cad-core-041 becomes a board fact.
  - Also: a mechanism that the tree's count says moves and the loop says is locked, or the reverse, is reported, not hidden.
- **Costs:**
  - cad-board only: a residual per mating kind, mirroring `meet` and the joint table's removals; a numeric Jacobian (central differences on the six pose parameters of each free instance); a rank with a stated tolerance (QR with pivoting, pure Rust, no new dependency).
  - The ledger's facts gain one figure and its names.
  - No lexicon change. Under one item on top of option 1.
- **Leaves undone:**
  - (c).
  - The count is instantaneous: at a singular station (a toggle, the parallelogram's change point, the elbow's over-centre point 5.8 mm out) it over-counts. The report must say "at this station", as Grübler's says "necessary, not sufficient".

**Option 3: options 1 and 2, plus the loop closed from its drivers.**
- **How it works:**
  - Where a loop's mates are not met, the board solves the loop's free joints by Newton steps on the same residuals, holding the drivers the source gives:
    - a joint's `place :travel`;
    - a hand `place` on an instance in a loop, read as a driver along the freedoms it states (this reading needs a ruling).
  - It reaches the target from the drawn station in small steps, so the branch it ends on is the drawn one, and it reports that branch.
  - Where the drivers are fewer than the loop's mobility, the result is **Pending(query)**, "n freedoms, k driven" (Law 12), never a guess.
  - Where the loop cannot close (past a toggle), it is refused with the residual left. It never jumps to the other branch (Law 10's spirit: no silent re-bind).
  - `swept` closes the loop at each travel end instead of carrying it open.
- **Buys:**
  - (c): the fold. Folding has the four sockets revolute, both joints open and the stays off, so the planar count is 6 links, 6 revolutes, 3(6−1)−2·6 = **3 freedoms**.
  - Three drivers are needed. In words the source already has, both joints' `place :travel 0 deg 180 deg` and the ama's heading kept (the brief's "the ama comes straight in"); the board then finds each half's angle and where the ama stands at every station.
  - The folded state is the end of that travel, read rather than written. The test's `build_station` copying and its 23 per-state `let`s go.
  - It also fixes 1b and 1c.
- **Costs:**
  - **It changes a ruling, not a law:** "a closed loop is not solved" (2026-10-24, cad-core-005), and the V&S line "places the tree outward from the ground in closed form". Law 7 (the runtime solver is ours, in Rust) still holds.
  - "The ama's heading kept" is a driver on a body, not on a joint. Its form needs a ruling (open question 3).
  - A numeric solver brings a tolerance and an iteration limit that are facts to report.
  - Branch tracking needs fixtures of its own.
  - In size, one item on its own.
- **Leaves undone:** the brief's limits (≥ 5000 sailing, ≤ 2550 folded) are still checked by a test (V&S Q13). No word states a limit.

**Recommendation: rule option 3 as the destination, and build it as options 1+2 first (T8.8 proper), then 3 as its own item.**
- 1+2 changes no ruling and adds no word. It turns the platform's 32 pending mates into board facts and answers (a) and (b).
- 3 needs the cad-core-005 ruling lifted and a driver form ruled. Starting it on top of a board that places through the halves is what makes its fixtures small.

Separately, and whichever option is chosen, **1b is a defect**: an assembly built at a travel's end where a verified loop mate is no longer met, with no word said (Law 8, the same family as T8.6). Until option 3 closes such loops, the smallest fix is to verify the loop mates on the swept board and report Inconsistent at that end.

## Question 3: how the source would say it
Today, `tbd part :as inboard-half :envelope l w d` followed by `inboard-half expose :kind face :as underside` offers a face with no site.

The proposal has two parts.
1. **The envelope's faces are read with the face words a made part's block is read with:** `top-of`, `bottom-of`, `front-of`, `back-of`, `left-of`, `right-of`, on a tbd part with a box envelope. A face interface is that face of the box. This uses the words a designer already reads aloud ("the half's underside", "its right end").
2. **An interface square to a face is centred on it with one new key,** `:centre x y`. The key is measured on the face from its lower-left corner, in the part's two axes that lie in the face, as `front-of sketch :from lower-left` already reads. This covers an axis, a bore, a journal, a bolt circle or a bolt pattern. The circle's phase is the existing `:at angle`; `:at` is taken on `expose` by that angle, which is why the key is `:centre`, already a named value in `fittings.cad`'s words.

**Worked lines for one beam half** (inboard; v0.19: 1753 long, 160 wide, 200 deep, the envelope from its corner, x along the half from its socket end; the socket's axis 80 in from that end on the centre line, socket-sizes.cad's `beam-end-x`):
```
tbd part :as inboard-half :envelope beam-half-length beam-half-width beam-half-depth   ( -- part )
inboard-half bottom-of expose :kind face :as underside                                ( part -- interface )
inboard-half bottom-of expose :kind bolt-circle :nominal beam-bolt-dia :count beam-bolt-count :pcd beam-bolt-pcd :centre socket-in beam-mid :as bolts  ( part -- interface )
inboard-half right-of expose :kind face :as end                                       ( part -- interface )
inboard-half front-of expose :kind face :as side                                      ( part -- interface )
```
(`let socket-in 80 mm`, `let beam-mid 80 mm`.) Read aloud: "the half's underside; on its underside, the four-hole bolt circle, 130 across, centred 80 in on the centre line; its right end; its front side".

That is enough to make the half a rigid link from its plug to its knuckle. Its bolts with its underside fix it on the plug (fixed, 6). Its end, underside and side on the knuckle's end plate fix it there (the corner row).

**What Law 12 and the vocabulary discipline allow, and what needs a ruling.**
- **Law 12** says a tbd "declares its interfaces and nothing else". Where an interface stands is part of the interface, so a located interface is within the law's words, and no law changes. Two things are rulings:
  1. **That a tbd's envelope may give its interfaces their sites.** Today the envelope is only a bound. This makes it the frame the made part must keep.
  2. **That a located placeholder is a prediction.** When the made part replaces it, its interfaces are checked against the declared sites, and a difference is a fact reported, never absorbed (Laws 6 and 13).
- **The vocabulary discipline** allows `:centre` as a named value: it is not a word, it carries units, and it is a like-unit pair, so it may stay positional. Two things are rulings:
  1. **Widening six face words' signatures** from `(feature solid)` to also take a `part` (a tbd with a box envelope). The signature is the contract, so this is a lexicon change, ruled.
  2. **`expose` gaining `:centre`.** An optional slot on a base word; the pack line changes and Appendix F is regenerated. The lexicon stays at 79 words.
- **Not covered, and said:**
  - an interface not square to a face (a hinge along a face's length), which no platform mate needs;
  - a cylinder envelope's faces;
  - a site inside the box rather than on its skin.

## The fixtures I would write first
1. **A located placeholder places like a drawn part:** the four-bar with crank and rocker as located tbds. Every mate is solved or consistent, the placements equal to 1a's, and no envelope clash at the origin. Red today: 1e.
2. **Refusals at check:** a face word on a tbd with no envelope; a `:centre` off its face; `:centre` on a cylinder envelope.
3. **The loop's mobility (option 2):**
   - the drawn four-bar reads 1, with Grübler's 3 kept and named necessary;
   - a parallelogram reads 1, the coupler "along x";
   - with one diagonal link it reads 0;
   - with two, 0 and one mate redundant;
   - at the parallelogram's change point it reads 2, "at this station".
4. **A travel through a loop (the defect, now):** 1b reports Inconsistent at its 30° end, 129.41 mm. Red today: it builds silently.
5. **Option 3, the loop closed:**
   - 1c builds with the rocker at 109.939° and Q at (148.847, 141.008), to 1e-6;
   - the crossed branch is never chosen;
   - a non-Grashof linkage driven past its toggle is refused with the residual;
   - two drivers short of three give Pending.
6. **The platform as proof, at v0.19's figures:** sailing reads 1 freedom without stays and 0 with either. The folded state is found from the folding one, and its width (2550) and the elbows' gap are read from the board.

## What would make this more than one item
- **Option 3 is a ruling change (cad-core-005) plus a driver form.** It is its own item after 1+2.
- **The travel defect (1b)** is small and independent, like T8.6, and could land first.
- **Re-running the platform at v0.19's figures** (halves 1753, both sockets at one height, so the stepped 400-deep half and the 200 step go) touches about 40 of the 137 `let`s and every per-state position. With option 1 most per-state positions go too. That is the proof stage of T8.8, and it is not small.
- **The made-part contract** (a drawn half replacing its tbd keeps the declared sites) is only exercised once a half is drawn. It can be ruled now and tested on the four-bar.

## Files
- `crates/cad-engine/tests/four_bar_entry.rs` (new, one `#[ignore]` test). It writes its designs under `crates/cad-engine/target/four-bar-entry/` (the test runs in the crate) and copies `examples/proa/fittings.cad` there.
- `crates/cad-engine/tests/impact.toml` (regenerated: one entry for the new file).
- `receipts/inbox/cad-core-042.md`.

## Tests
- `four_bar_entry` (ignored) passes when run: `cargo test --release -p cad-engine --test four_bar_entry -- --ignored`, about 2 s warm.
- check-step was green before the fixture commit: 7 s, 6 stages.
- **check-item passed: total 107 s**, 11 stages, 0 failed (check-all 72 s, conformance 30 s).

## Deviations (with reasons)
1. **The fixture writes its designs under `target/` rather than `examples/`.** An example would join the conformance corpus and the impact map, and the prompt says no design changes. For the same reason the impact map lists it with no examples, although it copies `fittings.cad`: a change to `fittings.cad` will not re-run it at check-step, and it is ignored anyway.
2. **The fixture asserts today's behaviour** (not a target), so it is green now and goes red when T8.8 lands. This is how I read "shows today's behaviour".
3. **A sixth case, 1d (a bar drawn in its own frame), beyond the prompt's three.** Without it, 1a's "the board places it" would overstate: every bar was drawn where it stands, so the solve was the identity.
4. **Reading beyond the READ list:** `cad-vocab`'s `assembly.dsl`, `interface.dsl` and `reference.dsl` (the signatures the proposal touches), `cad-engine`'s `outcome.rs` and `assembly.rs` (how travel and mate states are reported), `examples/proa/fittings.cad` and the platform's sources, and the brief v0.19's revision line (the 13 longer).

## Open questions
1. **Which option for T8.8:** 1+2 now and 3 as its own item (recommended), or 3 at once?
2. **Option 3 lifts the 2026-10-24 ruling on cad-core-005 ("a closed loop is not solved")** and the V&S line "in closed form". Lift it?
3. **The driver form for option 3:** is a hand `place` on an instance in a loop a driver along the freedoms it states (the ama's heading), or does a body's driver need its own form?
4. **Law 12 reading:** may a tbd's envelope give its interfaces their sites? And is a located placeholder a prediction checked when the made part replaces it?
5. **The six face words taking a tbd `part`, and `expose :centre`:** these are the lexicon changes the source form needs. Accept them, or name the form otherwise?
6. **The travel defect (1b):** a separate small item now (verify the loop at each travel end, Inconsistent reported), or folded into option 3?

## Cleanup
- I removed the fixture's scratch builds (`crates/cad-engine/target/four-bar-entry`, 1.6 MB) and the gate log in `/tmp`.
- `target/` is kept: 509 GB free, above the 200 GB line.
- No databases or worktrees were used.
