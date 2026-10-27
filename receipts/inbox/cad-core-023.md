## ID

cad-core-023 — **T7.0a, the reconciliation audit** (EOP-DISPATCH-CAD-T7 v0.1, scoreboard row T7.0a; T7 sequencing ruled 2026-10-27 "T7 first"; the T6 exit's session part passed, cad-core-022 rulings at `9b0d09e`). Branch `main`, from `ad0db4f`; nothing committed (see Deviations 1); pushed no, signed no, tagged no. Fusion parked; the lexicon stays at 80; no crate, `.dsl` pack, owner file or T6 example changed.

## Done

The toolroom lathe was written from its brief, top-down, under `examples/toolroom-lathe/`. **Structure:** `toolroom-lathe.cad`, every sub-assembly a `tbd`, with 84 interfaces and 39 mates. **Parts:** 15 skeleton part files plus a dowel pin. **Moves:** `toolroom-lathe-made.cad`, the same mates on the made parts, with the brief's checks and sheets, where each is a line or a `;; GAP:`.

Every line's verdict is recorded below. The entry sheet was read only after the tables were written; the reconciliation follows them. Every step finished inside its 20-minute box (session clock 14:33–14:50 for the three steps).

Headline: the board **cannot hold the brief's structure** in four places. All four are lexicon errors, not shortfalls:
- (S1) a `tbd` cannot declare a bolt layout, a pitch circle or a thread;
- (S2) a mate on a `tbd` removes no freedom, so the structure has no mobility;
- (S3) the §5.2 datum stack (face → dowels → clamps) is over-constrained on one pair, and the same holds for the §5.9 receiver;
- (S4) the brief's standard interfaces are cones, and there is no cone kind.

The entry sheet has S3 in part (the dowel-pair row). It misses S1, S2 and S4, and it marks §5.9 and the D1-3/D1-6 noses "says", which the board refuses.

## Refusals at STRUCTURE (the board cannot hold the design)

Why each is a lexicon *error*: the V&S Vision says "a refusal at the structure is where the lexicon would be wrong". Each row below stops the brief's mate tree, datum stack or load path from being *stated* before any part exists. It is not a part the lexicon is merely short of words for.

| # | Brief § | The line as written | Verdict, code | Smallest change that admits it | Additive to the 80? |
|---|---|---|---|---|---|
| S1 | §5.3, §5.6, §5.8 (common footprint, clamp pattern, Huron/receiver bolts), §5.9.4 (pulley plane) | `bed expose :kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 160 mm :as headstock-bolts` (and 57 like it: every bolt-circle/bolt-pattern layout, every belt face's `:pcd`, `:thread M10x1.5`) | **refused C0010** "a tbd part offers interfaces by `:kind`, `:nominal` and `:fit` only" — 58 lines. Written without the slots they are Pending, and then **any layout mates any layout unchecked**, and a belt face becomes a plain face mate (`spindle-belt` was accepted as planar, closing a loop, not as the belt row). | Optional slots `:count :pcd :at :across :by :thread` on `expose`'s tbd alternative, the same slots and meanings as on a made site. A tbd layout is then checked against its mate (C0068), and the belt row reads a tbd pitch circle. | **yes** (new optional slots on an existing alternative; no signature or meaning changes) |
| S1b | §5.3 "the same nominal external footprint", §5.4 "broad … face" | `bed expose :kind face :nominal 200 mm :as front-way` (25 lines) | **refused C0010** "`expose` takes no `:nominal`" on a face | None recommended now: a face's size is the part's geometry. If the owner wants the common footprint checked *across holders at structure* (§5.3), use an optional `:nominal w h` on a face (a footprint), checked equal on a face-on-face. OQ3. | yes if ruled |
| S2 | §5.8 "the 360-degree rotary cross-slide already provides one horizontal orientation degree of freedom" (the single-tilt vs two-plane study is a structure question); §7.1 the load path | the 31 accepted mates of `toolroom-lathe.cad` | **Pending**, all 31. The ledger reads `removed 0`, `mobility 96` (16 × 6), `pending 31`. Yet the bare check already reads the joints from the kinds: it refused 8 of them C0069 by counting their freedoms. | A ledger row, no word: a pending mate's removal is **predicted** from its kinds (Law 12: predict across holes), so mobility over tbds names Z1, X, the turn and the tilt. Placement stays Pending. Moves the conformance facts of `headstock-parts.cad` (the T6 file with a tbd), so it needs a ruling naming that row (T7 standing ruling 5). | yes (a row; report figures move only where ruled) |
| S3 | §5.2 datum hierarchy; §5.5 "one round dowel and one relieved or diamond dowel … to prevent binding and over-constraint" | `radford-1.dowel-relieved table-1.fp1-dowel-relieved mate :as radford-oriented` and `radford-1.clamps table-1.fp1-clamps mate :as radford-clamped` (same for `huron-*`) | **refused C0069**: "face-on-face and journal-in-bore and journal-in-bore … remove 11", then 12 with the clamps. Four lines. | The dispatch's **dowel-pair row**, extended: (a) a relieved pin is a location that removes one freedom (the turn about the round pin); (b) a bolt layout on a pair the face and dowels already fix is a **clamp**: verified, not placing, in the datum order (primary, secondary, tertiary) the report keeps. | yes (a row) |
| S3b | §5.9 receiver: "broad ground face, a large concentric pilot or taper, positive angular orientation and high-force axial retention" | `qsm-1.orient-pin carrier-1.receiver-orient mate`, `qsm-1.retention carrier-1.receiver-retention mate` | **refused C0069** (11, 12). Two lines. The made assembly admits register + face only, and the cassette is then left **a spurious freedom** (`qsm-1 about y`). | The same row as S3: register = the round, orientation pin = the relieved, retention = the clamp. | yes (same row) |
| S3c | §5.8 "positive clamping independent of the angular-setting mechanism"; the inverted D1-6 nose's cams | `table-1.pivot-cams cross-slide-1.pivot-cams mate :as table-locked` | **refused C0069** (journal + face + bolt circle = 12) | The dispatch's **locked-freedom row**: cams or clamps that lock a revolute at its nominal, removing the freedom without placing. | yes (a row) |
| S4 | §3.1, §4 D1-3 Camlock (the workholding standard); the inverted D1-6 nose; §5.9 "pilot **or taper**" | `spindle expose :kind taper :nominal Ø53.975 mm :angle 7.125 deg :as nose-taper` (a `;; GAP:`) | **no kind**. Written as `:kind journal`, it is accepted on a tbd unchecked and **refused C0047 on the made spindle** ("a face or edge that is not round"). That is the V&S's carried cone row. | A kind on an existing slot: `:kind taper :nominal Ø<gauge> :angle a`. Taper in taper mates revolute (5) by itself: the cone fixes the axial seat. A taper with its flange face is the D1 location. | yes (a kind on `:kind`) |
| S5 | §5.8, §6.2.2, §8.2 alternatives (direct-mount base vs Huron; QSM vs grinder cassettes) | `large-wheel-1.register carrier-1.receiver-register mate`, `common-1.seat table-1.flush-table mate` beside the Huron and the QSM | **Pending, accepted**: the board does not refuse two parts in one receiver or on one footprint. The brief means alternatives. | `variant` (the dispatch's word). | yes (a word, already on the sheet) |
| S6 | §5.8 the common TCP and tool vector "relative to the articulated holder" | `;; GAP: powered-carrier frame-at :as tcp` | **not sayable** (no point datum, no frame) | `frame-at` (the dispatch's word) | yes |

## Refusals at PARTS (the lexicon is short)

| # | Brief § | The line as written | Verdict, code | Smallest change | Additive? |
|---|---|---|---|---|---|
| P1 | §3.1 fabricated box bed; wrap-around headstock (plates) | `end-plate left-of expose :kind face :as drive-end`; `nose-cheek right-of sketch bearing` | **Lost C0041** at build: an end plate flush with the plates beside it fuses into one face. A body of plates hits this at every flush end. Worked round: the bottom plate's face; the headstock cheek set 5 mm in. | A `select` row (the carried "coplanar fused faces merging"): the merged face resolves from any feature it is made from, and reports the merge. No word. | yes (row) |
| P2 | §5.5 dowel bores up from a seat; §5.9 receiver bored | `xy sketch round-hole :at 0 mm … 15 mm to-depth pocket` (from the seat's own plane); the carrier's `through` from z 0 | **Lost C0041** at build (the pocket cuts away from the solid and nothing is cut). **The check passed it.** Five lines. Said instead as a sketch on the face. | A check row (Law 5): a pocket whose sketch plane bounds the solid on the side it cuts toward is refused at check ("cuts nothing"). The entry sheet's `:along` direction slot (oblique galleries) is the same seam. | yes (check; slot if ruled) |
| P3 | §5.2, §5.5 dowel positions on the seat | `block bottom-of sketch round-hole` with `-20 mm 0 mm at` | **C0070** in the assembly, "two axes 28.284 mm apart". On a downward face the face sketch's x is the part's y. Found only two levels up. | Serve a face sketch's axes (u, v in the part frame) in `outline` and `vocabulary`; the carried "face sketch's frame … and its sign" row. No word. | yes (row) |
| P4 | §5.9 retention bolts off the dowel's line (a bolt circle started at 45°) | `43.84 mm 43.84 mm at Ø7.5 mm circle :as stud` + `expose … :pcd Ø124 mm :at 45 deg` | **refused C0047** "declares on a Ø124 pitch circle, and what it resolved to is on a Ø124 pitch circle". The cause is a 4-figure literal against the checker's tolerance; it passes at `43.8406204`. The message hides the cause. | An optional `:from <angle>` on in-sketch `polar` (start the ring off the x axis), and the message printing the radius error. | yes (slot) |
| P5 | §5.6 "blind threaded holes" | `fp1-tapped walls-of expose :kind bolt-pattern … :thread M10x1.5 …` | **refused C0010** "`expose` takes no `:thread`" on a bolt layout | Optional `:thread` on bolt-circle and bolt-pattern (the designation, as on a journal or bore) | yes (slot) |
| P6 | §5.6 "a standard clamp matrix" | `;; GAP: plate top-of expose :kind bolt-matrix :pitch 40 mm :count 7 off :by 7 off` | **not sayable** as one interface. A footprint's four holes are a pocket feature of their own, and there is no selector of some holes of a pattern. | Owner's choice (OQ4): each footprint position its own 4-hole feature (sayable today, written so); or a `walls-of :nth` hole selector (a slot); or a matrix kind. | yes (any) |
| P7 | §5.5 dowels pressed in the table | `fp1-round-pin.pin-journal flush-1.fp1-dowel-round pressed` | **Resolved**, but the pin's depth is not said: interference shows each pin 1570.8 mm³ into the **bed**. | Part of the dowel-pair row: `pressed` with an end face (pin end on the bore's floor) as one fixed joint, or an optional `:depth`. | yes (row/slot) |
| P8 | §3.1 the spindle's two plain bearings in one line-bored bore | `spindle-1.bearing-rear headstock-1.spindle-bearing mate` | **refused C0069** (4 + 3 + 4 on one pair). The redundant-mate rule verifies a *loop*, not a second coaxial mate on one pair. | Extend "verify, do not solve" to a second coaxial journal on the same pair (Consistent/Inconsistent). | yes (row) |
| P9 | §3.1 line-bored in situ; §1 "fabricated, stress-relieved and finish-machined" | `;; GAP:` in `bed.cad`, `headstock.cad` | **not sayable** (one pocket through both cheeks stands in) | `machined` (the dispatch's word) | yes |
| P10 | §5.9.2 motor mass | `;; GAP: motor density 7.8 g/cm3` | **not sayable** | `density` (the dispatch's word) | yes |
| P11 | §6 placeholder 1.5 kW motor | `import "../motor.step" :as motor` | **refused C0083**: the STEP holds `stator` and `rotor`, and `:as` must name one. Written `:as stator`. | None: stands as ruled (an import carrying several bodies adopts as several). | — |
| — | §5.1 "controlled tool-centre-height datum" | `block bottom-of 50 mm plane-at :as centre-height` | **Resolved** (the plane is sayable; the point and vector are S6). | — | — |

Sayable as written, Resolved at build: the bed's plates and ways; the wrap-around headstock, line-bored (as one pocket); T6's spindle at Ø60/Ø35 with the D1-3 profile (`taper`), cams and through-bore; the rotary table with the D1-6 nose (as a cylinder); the flush table, its blind tappings and four dowel bores; the Radford holder; the Huron base (cheek, swivel face, pivot) and output body; the carrier body with receiver, orientation bore, retention and Huron bolts; the imported motor on its boss (face + bolt circle: fixed, solved); the cassette body with register, flange and retention; the Z2 carriage; a saddle and cross-slide added for the chain. All 81 exposed interfaces are Resolved.

## Refusals at MOVES

| # | Brief § | The line as written | Verdict | Smallest change | Additive? |
|---|---|---|---|---|---|
| M1 | §5.8 TCP at or near the swivel-axes intersection, else a defined displacement; each cassette owns its transform | `;; GAP: carrier-1.tcp huron-output-1.tilt-axis table-1.table-axis intersect :within 0 mm` | **not sayable** | `frame-at` + a geometric check (Law 13's; no word) | yes |
| M2 | §5.9.2 CoG inside the support polygon in every principal working position | `;; GAP: carrier-1 qsm-1 cog-within huron-base-1.seat :over tilt-pivot 0 deg 90 deg` | **not sayable** (no mass; the sweep is not over freedoms for CoG) | `density` + the CoG sweep check (no word) | yes |
| M3 | §8.1 the mobility: Z1, X, the rotary table, the tilt locked, Z2, the spindles, the ratio trains | (the build's report of `toolroom-lathe-made.cad`) | **Resolved, part of it**. The report names `saddle-1 along x` (Z1), `cross-slide-1 along y` (X), `table-1 about z`, `huron-output-1 about y` (the tilt, **free**, not locked), `rear-carriage-1 along x` (Z2), `spindle-1 about x`. Mobility 19 = those 6 + 12 tbd + the spurious `qsm-1 about y` (S3b). **Missing:** the cassette spindle (inside the cassette body at skeleton depth), the ratio trains, the main belt (S1: a tbd drive has no pitch circle). | the locked-freedom row (S3c); the gear row; S1 | yes |
| M4 | §5.8 "permitted angular travel"; §3.2/§3.3 the slides | `;; GAP: interference :over saddle-1 cross-slide-1 table-1 huron-output-1 :sweep` | **Resolved at the nominal places only.** 137 pairs, 10 interfering, among them design facts for the owner: the flush table over the Z2 carriage (24 000 mm³), the Huron output disc into the Radford on footprint 1 (3 120 mm³) and into its own foot (5 580 mm³), the pins in the bed (P7). There is no travel range on a freedom and no source line asks for a sweep (the tests do it by hand). | An optional `:travel <from> <to>` on `place` (a freedom's range), which the existing sweep reads. | yes (slot) |
| M5 | §5.1, §11 "Fix centre-height convention" | `;; GAP: radford-1.centre-height spindle-1.bearing-front contains` | **not sayable**. The Radford's plane is 70 above the spindle axis in this stack (OQ-A6). | a check in the `frame-at` family (no word) | yes |
| M6 | §5.2, §5.4 one sheet per sub-assembly, the datum hierarchy and the "ground" faces marked | 8 sheets (bed, headstock, flush table, Radford, Huron base, cassette, Z2 carriage, powered carrier) + the GA with 5 balloons; `;; GAP: … datum-mark :letter A`, `;; GAP: … finish :ground`, `;; GAP: drawing note …` | Views and balloons **Resolved**. Two views were refused **C0089** off the frame (the T6.7b check working; moved). datum-mark, finish and note are **not sayable**. | `datum-mark`, `finish`, `note` (the dispatch's words) | yes |
| M7 | §6.1.2 nine ratios | `;; GAP: qsm-1 gear-train :ratios 9 off` | **not sayable** | the gear row (dispatch) | yes |

## Reconciliation against the entry sheet

My gaps against its rows:

| My finding | Entry sheet | Reading |
|---|---|---|
| S1 tbd slots (layout, pcd, thread) | — | **the sheet missed it** |
| S1b face footprint nominal | — | sheet missed it (I recommend not now; OQ3) |
| S2 tbd mates remove nothing | — | **the sheet missed it** (it bears on T7.0's "mobility … over the envelopes") |
| S3 datum stack C0069 | dowel-pair row | **agrees**; extend it with the clamp as verified-not-placing, and P7 (the pressed pin's depth). Pins as their own instances are admitted today, but they invert §5.2: face + bolts place, dowels only verify (`consistent`) |
| S3b receiver C0069 + spurious freedom | §5.9 "says" | **the sheet is wrong**: refused today; the dowel-pair row covers it |
| S3c cam lock | locked-freedom row | agrees |
| S4 taper kind | §3.1 D1-3 "says", §3.2 D1-6 "says", §5.9 "says" | **the sheet is wrong for the interface**: the profile says (`taper`), the interface is refused C0047 |
| S5 alternatives | `variant` | agrees |
| S6, M1, M5 TCP and centre height | `frame-at`, check Law 13's | agrees; M5 (centre height) is a second check the sheet does not name |
| P1 coplanar plate faces | §3.1 bed "says" | **the sheet missed it**: a body of plates merges faces; plates as parts need the dowel-pair row too |
| P2 pocket that cuts nothing passes check | oblique galleries "to confirm `:along`" | partly agrees (same seam); the check is missed |
| P3 face-sketch frame on a downward face | — | sheet missed it (a carried V&S row) |
| P4 bolt circle off 0° | — | sheet missed it |
| P5 `:thread` on a bolt layout | §5.6 "`:thread M10` says" | **the sheet is wrong**: refused C0010 |
| P6 clamp matrix as one interface | §5.6 "says (geometry)" | agrees for geometry; the interface is missed |
| P8 second bearing on one pair | §3.1 spindle "says" | sheet missed it |
| P9 `machined` | `machined` | agrees |
| P10, M2 `density`, CoG | `density` | agrees |
| M3 ratio trains | gear row | agrees |
| M4 travel ranges | — (`variant` row mentions "carriage swept" with no word) | sheet missed it |
| M6 datum-mark, finish, note | the drawing words | agrees |

Its rows against my findings:

| Entry-sheet row | Against this audit |
|---|---|
| §3.1 bed plates "says" | disagrees in part (P1) |
| `machined` | agrees (P9) |
| §3.1 spindle, D1-3 "says" | profile agrees, interface disagrees (S4) |
| §3.1 oblique galleries | not reached at skeleton depth |
| §3.2 rotary/quartering, D1-6, cardinal `:at angle` datums "says" | disagrees: the cam lock is refused (S3c), the nose is a cone (S4), and cardinal datums on a rotary freedom have no line (`:at` is a bolt circle's first hole only) |
| §5.4/§5.6 flush table "says" | geometry agrees; `:thread` refused (P5); matrix (P6) |
| dowel-pair row | agrees, extended (S3, S3b, P7) |
| locked-freedom row | agrees (S3c, M3) |
| `frame-at` | agrees (S6, M1) |
| §5.9 receiver "says" | **disagrees** (S3b, S4) |
| `density` | agrees (P10, M2) |
| gear row | agrees (M7) |
| belts "says" + variants | disagrees against a tbd drive (S1); variants agree |
| §6.2 grinder solids "says" | not reached (the grinder cassettes stay tbd) |
| `let` | agrees by symptom: the same figures (Ø10, 60 × 70, Ø140, 150) are written in up to 6 files and already disagree between structure and parts (headstock bolts 160 × 160 vs 160 × 120) |
| `variant` | agrees (S5) |
| envelope row | not reached (no guarding zones at skeleton depth); the brief needs it (§5.8, §9.15) |
| Z2 "says" | agrees (solved, `along x`) |
| guards "says" | not reached |
| `finish`, `datum-mark`, `note` | agree (M6) |
| `detail-view` | **the sheet proposed something the brief does not need**: no shall-statement asks for a detail view (OQ5) |
| out (stiffness … repeatability) | agrees |

## The brief's own ambiguities (questions for the owner, not guesses)

Each is written in the files as a stated guess with its section cited.
- **A1** Bed length: the brief gives none (1200 guessed).
- **A2** "approximately 200 mm box-section": a 200 square section, or 200 wide (200 × 200 guessed)?
- **A3** "approximately 150 mm centre height": over the ways' top or the bed's top? (Over the ways.)
- **A4** "rotary **or** quartering": a free turn to clamp anywhere, or four indexed positions (a locked freedom at 0/90/180/270)?
- **A5** One footprint or two on the table? With two at 100 centres, the Huron disc reaches the Radford (M4).
- **A6** The stack height to the TCP. Saddle 50 + slide 50 + table 40 + flush 30 puts the table 170 over the ways against a 150 centre height. The Radford's 50-high tool point lands 70 above the axis. The brief gives no stack budget (§11 "fix centre-height convention").
- **A7** "pilot **or** taper" at the receiver: it changes the kind.
- **A8** The inverted D1-6 module nose is named by the T7 dispatch's scoreboard (T7.2), not by the brief.
- **A9** Single tilt: is the tilt axis horizontal, and along which direction?
- **A10** The "principal working positions" for the CoG check are not listed.
- **A11** The main spindle drive is not specified (guessed: motor at the bed's end, belt).
- **A12** Is the flush table its own plate or the rotary member's top?
- **A13** Is "fabricated" (brief §1: welded, stress-relieved) the same as the dispatch's T7.1 "bolted, dowelled; no weld"?
- **A14** "80 × 90, Ø10, M10 are packaging examples": used as the nominals.

## Counts

- **Lines written:** 636 non-comment lines over 18 files, plus 105 `;; GAP` / `;; REFUSED` / `;; LOST` / `;; FOUND` comment lines.
- **Structure** (`toolroom-lathe.cad`, as first written, 162 lines):
  - 17 tbd: **Pending** (Q0001).
  - 84 exposes: **61 refused C0010** (58 slots, 3 a fit outside the table, `h5`); with the slots struck, all 84 **Pending**.
  - 39 mates: 3 refused C0069, 29 refused by cascade (C0004/C0062/C0064, their interface refused); with the slots struck, **8 refused C0069** and **31 Pending** (removed 0).
  - 17 instances, 1 ground, 3 places, 1 bom: accepted.
  - Build: `partial`.
- **Parts** (15 files + dowel): every file **built**, 81 interfaces **Resolved**. On the way:
  - C0041 Lost: 5 (P1 ×2, P2 ×3), each fixed by rewriting.
  - C0047: 1 standing (cone), 2 fixed by a 7-figure literal (P4).
  - C0010: 1 standing (`:thread`).
  - C0083: 1 standing.
  - C0084: 2 (part named as a node; renamed).
  - C0019: 3 (my names).
  - C0004: 1 (my missing `library`).
  - C0089: 2 (my sheet anchors; moved).
- **Made assembly** (`toolroom-lathe-made.cad`, 17 instances): 31 mates; **26 Resolved** (solved), **2 verified Consistent** (the dowel loop), **3 Pending** (tbd), **2 refused C0069** (rear bearing, cassette retention), plus **2 C0070** found and fixed (P3). 16 `;; GAP` lines. Mobility 19. Build `partial` (3 holes).
- **Ambiguous: 0.** No selector came back Ambiguous; the coplanar case came back Lost, not Ambiguous.
- **By code:** C0010 62 · C0069 10 · C0047 3 · C0041 5 · C0070 2 · C0083 1 · C0089 2 · cascades 29.

## Files

New, all under `examples/toolroom-lathe/`:
- Structure: `toolroom-lathe.cad`.
- Parts: `bed.cad`, `headstock.cad`, `spindle.cad`, `saddle.cad`, `cross-slide.cad`, `rotary-table.cad`, `flush-table.cad`, `dowel.cad`, `radford-holder.cad`, `huron-base.cad`, `huron-output.cad`, `carrier-body.cad`, `carrier-motor.cad`, `powered-carrier.cad`, `qsm-cassette.cad`, `rear-carriage.cad`.
- Moves: `toolroom-lathe-made.cad`.

Plus this receipt. Nothing else in the tree changed: `git status` shows only these two paths untracked.

Evidence outside the tree, in `/tmp/cad023/`: the first-pass structure file and its check JSON, each file's check/build JSON, the outline, and the stdio driver (`mcp.py`) used to call `cad-mcp` (the release binary at `target/release/cad-mcp`, built 13:32 from the T6 tree; no rebuild).

## Tests

- **check-step:** `scripts/check-step.sh --paths examples/toolroom-lathe/*.cad` is **green, 35 s**, 6 stages, 0 failed (fmt 0, clippy 1, ratchet 4, impact map 1, cad-engine's 18 reached test files 9, cad-mcp stdio 20 — 40 passed). The impact map reaches 19 test files from the new paths, by its conservative rule.
- **check-item:** **not run** (Deviation 2).
- Every `.cad` file was checked and built through `cad-mcp` (`check`, `build`, `outline`); the verdicts above are those reports.
- The new directory is reached by no test or gate: every test that reads `examples/` and `conformance.sh` take only `examples/*.cad` at the top level, by extension.
- The rule-8 scan finds no "freecad"/"python" in the new files.
- The entry item from the scoreboard (the outline's empty sketch solve state under load) was **not reproduced**. This design's outline is green; its sketch nodes carry `dof` and no solve-state key. A library word's sketch (`blind-bore`'s `spot`) appears twice in the outline, once with empty facts: noted, not chased.

## Deviations (with reasons)

1. **No commit.** The prompt asks for the directory and the receipt and names no commit. AGENTS rule 15 lets the owner decide what lands. The files are untracked, so the owner can commit them as they stand: `git add examples/toolroom-lathe receipts/inbox/cad-core-023.md` and commit only those paths.
2. **check-item not run.** No crate, pack, script or tracked example changed, and no gate reaches the new directory. A full debug + release suite over an unchanged tree would be "a full suite … recorded as a deviation, not diligence" (rule 3e). Recorded here instead. If the owner wants check-item's figure on this receipt, it is one run.
3. **Two parts the prompt did not list** (`saddle.cad`, `cross-slide.cad`, boxes) and a **dowel pin** (`dowel.cad`). Without them the chain from the bed to the holders runs through tbds, and a tbd mate places nothing (S2), so step 3 had no freedoms to report. A bore cannot mate a bore, so the pins are parts.
4. **A second assembly file** (`toolroom-lathe-made.cad`). The prompt asked for one design file for the structure, and it stands as written with its refusals. The moves needed made parts (S2).
5. **The rotary cross-slide is two members** (slide, table), and the Huron holder is two (base, output), so the X travel, the turn and the tilt are each a freedom the report can name.
6. **Geometry I changed to get past my own slips, not the lexicon's:** hole clashes, a plate end under the motor boss, sheet anchors, names, a missing `library`. Each lexicon-caused rewrite is a `;; LOST` / `;; REFUSED` / `;; FOUND` comment at the line.

## Open questions (each with a recommendation)

1. **S1** tbd layout slots: **admit them** (optional slots, additive). Without them a skeleton's bolt and belt mates are unchecked, and T7.0's "mobility, interference … over the envelopes" cannot be met.
2. **S2** predicted removal over pending mates: **rule the ledger row** at T7.0 entry, naming the `headstock-parts.cad` conformance facts it moves.
3. **S1b** face footprint nominal: **no** for now. The common footprint is checked by the holders' made seats.
4. **P6** clamp matrix: **one 4-hole feature per footprint position** (sayable today). No new kind until the matrix pitch is ruled (brief §8.2 "final … hole-matrix dimensions" not committed).
5. **`detail-view`:** **defer it out of T7.1/T7.5's word list** until a sheet needs one. The brief asks for no detail view; 89 becomes 88.
6. **S4** taper kind: **add it to T7.1's entry with the D1-3 nose.** It is the workholding standard (§4) and the cone row is already carried.
7. **S3** dowel-pair row: **rule it with the clamp clause and the pin's depth** (P7). Rule it before T7.2 writes any holder, because pins-as-parts silently invert §5.2 today.
8. **M4** `:travel` on `place`: **rule it with `variant`** (T7.2). The sweep exists; the source cannot ask for it.
9. **P2** "cuts nothing" at check: **a check row in T7.1**, cheap, and Law 5's.
10. **P4** in-sketch `polar :from <angle>` and the C0047 message's radius error: **take both** in the item that next writes a bolt circle (T7.3, the carrier).
11. **A1–A14:** the owner's, for the brief's revision record. A6 (the stack height) and A5 (footprints) change the structure; rule them before T7.2.

## R/T

Open questions raised 11 (+ 14 brief ambiguities for the owner) · halt no · A.12 bumps 0 · Appendix B checks added 0.

## Cleanup

No Postgres. No `target/` touched: `cad-mcp` ran from the existing release build, and the build output went to the server's own cache. Scratch output is `/tmp/cad023/` (992 KB), kept as the audit's evidence until the owner rules, then removable. `df -h ~` shows 592 GB free, so no `cargo clean` is needed. Nothing else removed.
