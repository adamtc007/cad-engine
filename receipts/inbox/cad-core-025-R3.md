## ID

cad-core-025-R3 — **T7.1, bed, headstock, spindle**, step 8 after the rulings on cad-core-025-R2 (EOP-DISPATCH-CAD-T7 v0.1, "Rulings on cad-core-025-R2", `baa8ac4`: OQ1(a) a bolt-pattern with no `:by` is one row; OQ1(b) the plate a pin is pressed into offers it as a journal; OQ1(c) the bore is the bearing).
- Branch `main`, from `baa8ac4`; the last commit before this receipt is `67c1f1f`. Not pushed, signed or tagged. Fusion parked.
- The lexicon is 81 and stays 81: every change is a slot reading, a row's use, or a part.
- **A STOP at the box, inside step 8.** OQ1(a), OQ1(b), the headstock (finding 1) and the bed as plates landed, and the three are mated and checked in the made assembly. Moving the structure's three envelopes onto the made parts is red under the gate's run store, from an engine concurrency defect (finding 1 below). I backed that switch out (it is in the appendix) and stopped. **Not run:** the bed's and headstock's sheet re-render, the conformance re-record, check-item. **T7.1 does not close on this receipt.**

## Done

| Piece | Commit | What landed | Red, then green |
|---|---|---|---|
| OQ1(a) | `014661e` | `Layout::Row { count, pitch }`: a `bolt-pattern` with no `:by` is one row of `:count` holes, each `:across` from the next. It is checked against the kernel as centres in one line, each the pitch from the next, in any order. Rows mate when count and pitch agree; a row never mates a rectangle (C0068). `:by` is now optional on a made bolt-pattern; the `.dsl` already listed it as optional, so the pack is unchanged. | `:count 3 off :across 40 mm` with no `:by` was C0010 (`:by` missing) → `Layout::Row {3, 40}`. Unit test: in line and even → ok; off the line or uneven → refused. |
| OQ1(b) | `69c4cb0` | The flush table's four dowel bores become four Ø10 m6 pins padded 10 proud, offered as the table's journals (`fp1-pin-round` …). The made assembly's two dowel instances, their `pressed`/`home` mates and the bores' floors are gone. Radford and Huron each stand on the table by face + round pin + relieved pin + clamps: the dowel-pair row, fixed, the clamps verified. The Huron holder gains its dowel pair (face and clamps only before). The structure's tbd holders now offer bores and its table journals, to match. | `radford-located` was `consistent`, through pin parts → `solved`, on the table's pin. `huron-located` and `huron-oriented` are new and solved. |
| Headstock (finding 1) | `e22946c` | The nose cheek is flush again (x 260–300). Its face fuses with the base's end and is reported merged (P1); it is the thrust face. The bearing is a section turned about the spindle's axis on a datum plane 160 above the base's underside: `base-plate bottom-of -160 mm plane-at`, the origin the base's centre (150, 100, 160), u the part's x (P3). It runs 1 mm past each cheek and is exposed over both cheeks with `faces-of`. | `thrust-face` was resolved, not merged (cheek set 5 in) → merged; the bore's datum sketch is at `origin=150,100,160 u=1,0,0`. The spindle still sits at z 360. |
| The bed as plates | `91e6f30` | `bed.cad` is an assembly of three new parts. **`bed-bottom.cad`**: the bottom plate with the end plate standing on it, flush at the drive end, so the drive end is a merged face as P1 allows. **`bed-wall.cad`**: one part, two instances, the rear turned half a turn. **`bed-top.cad`**: the way strips, the headstock's seat and tappings; its top is the ground primary datum, marked on the sheet as a GAP line. Each joint is a face, two pins pressed in the plate below (its journals, OQ1(b)) and one row of five M10 ties (OQ1(a)). The ties run through the bottom plate and the wall into tappings in the top. The bed offers the same seven interfaces it did. | `bed.cad` was one body of pads → 4 instances, mobility 0. The walls and the top are located by their dowel pairs (`solved`). The ties are verified. The top on the rear wall closes a loop and is verified (`consistent`). No plate is in another. |
| The three, made | `67c1f1f` | In the made assembly: the headstock is fixed and the spindle's one freedom is named "about x". Its rear journal is verified. Its axis is at y 100, z 360 (150 over the ways' top at 210). None of bed, headstock and spindle is in another. The bottom plate's end takes the main drive's four M10 tappings, offered as `drive-bolts`. | Asserted in the made-assembly test's one build. |

## Files

- `crates/cad-board/src/interface.rs`, `crates/cad-board/src/mate.rs`: `Layout::Row`, `on_row`, `alike` and the layout text.
- `crates/cad-vocab/src/pack/interface.rs`: `:by` optional on a bolt-pattern; a pattern with no `:by` reads as a row.
- `public-api/cad-board.txt`: three lines for `Layout::Row`.
- `crates/cad-vocab/tests/mates.rs`, `crates/cad-vocab/tests/walk/mod.rs`: the row test, and a match arm.
- `crates/cad-engine/tests/toolroom.rs`, `crates/cad-engine/tests/impact.toml`.
- `examples/toolroom-lathe/`:
  - `bed.cad`, now an assembly;
  - `bed-bottom.cad`, `bed-wall.cad` and `bed-top.cad`, all new;
  - `brief.cad`, which gains six lets;
  - `headstock.cad`, `flush-table.cad`, `toolroom-lathe-made.cad` and `toolroom-lathe.cad` (in the last, only the holders' and table's dowel kinds).

## Tests

- **New:**
  - `cad-board`: `a_row_is_centres_in_a_line_each_pitch_from_the_next`.
  - `cad-vocab` (mates): `a_bolt_pattern_with_no_by_is_one_row`.
  - toolroom: `the_made_assemblys_holders_locate_on_the_tables_pins` (replaces `the_made_assemblys_pins_are_pressed_home_on_their_bores_floors`), `the_headstocks_cheek_is_flush_and_its_bearing_bored_from_the_base`, `the_bed_is_bolted_dowelled_plates`, and the `the_three_are_mated_at_the_briefs_centre_height` checks inside the made test.
- **Changed:** the P1 test now reads `bed-bottom.cad`; the bed is no longer one body.
- **Unchanged:** the structure test still reads 17 instances, 84 removed and mobility 12, over envelopes.
- **check-step** passed before each of the five commits. The toolroom file is 10 of 10 green with the gate's run store on.
- **check-item: not run** (the STOP). The toolroom conformance facts are stale against this tree: the bed is an assembly; three new part files; the flush table, headstock and made assembly changed; the structure's dowel kinds changed. T6's are expected to hold, but that is not measured in this receipt.

## Exit facts of standing ruling 5, as they stand

- `git diff <T6 exit> -- 'crates/cad-vocab/src/pack/*.dsl'`: this item changed no `.dsl` (the row is a reading of the existing optional `:by`).
- No T6 `.cad` edited.
- T6 facts: last measured 0 differ at `867ce36` (R2's check-item); not re-measured here.

## Brief figures this item needed and lacked (new lets in `brief.cad`)

`bed-wall-height 160 mm` (`;; derived`), `bed-dowel-dia Ø10 mm`, `bed-tie-count 5 off`, `bed-tie-pitch 200 mm`, `bed-tie-clearance Ø11 mm`, `bed-tie-tapping Ø8.5 mm` — the last five `;; tbd`. A13 (welded, or bolted and dowelled) is read as the dispatch's "bolted, dowelled; no weld".

## Deviations (with reasons)

1. **STOP at the box inside step 8.**
   - The structure's switch to the made three went red under the gate's run store. I spent the box finding out why (finding 1) instead of re-rendering, re-recording and running check-item.
   - The switch is backed out and kept in the appendix, so the tree is green.
   - The ruling's "toolroom-lathe.cad … the three mated, … interference none between them" is therefore **not done**: over envelopes the spindle runs through the headstock's box by construction.
2. **Pins in the table, not the holders.** OQ1(b) says "the plate a pin is pressed into". I read the plate as the flush table (the made file's §5.2 reading, "pins pressed in the table"). The holders keep their bores, and the structure's tbd holders and table flip kinds to match. The other reading (pins in each holder) would move the pins into `radford-holder.cad` and `huron-base.cad` instead.
3. **The bearing is a turned section on a datum plane, not a pocket from a face.** A pocket needs a face normal to x, and every outer face normal to x fuses with the base's end once the cheek is flush. A plane lifted from the base's underside gives the centre height from the base. `faces-of` exposes the two cylinders the one line cut.
4. **The bed's end plate is part of the bottom plate**, not a fifth part. That is what makes the drive end a merged face ("as P1 allows"). It stands between the walls and under the top, touching each and mated to none.
5. **The headstock's tappings in the top plate are cut before the way strips are padded,** as the old bed did. Measured from the top's centre after the strips fuse, two of the four holes moved off (C0047, "4 holes / 2 holes").
6. **A cache fix was tried and reverted, never committed.** The fix verified each file a restore copies and left a current round in place. It did not cure finding 1, so it is out: a finding does not change the plan.
7. `dowel.cad` stays in the corpus, unused by any assembly: it is the bought pin's form, if a pin is bought (OQ1(b)).

## Findings (a finding does not change the plan)

1. **Two builds at once that share a sub-assembly lose that sub-assembly's view, with the run store on.**
   - **What fails:** with the structure on the made bed, headstock and spindle, the structure's GA is refused with "`bed-1` has no visible edge in `ga-views.front`". This happens when the structure is built in the same test process, concurrently, as the made assembly (the two share the nested bed and its plates), *and* the run store is on (`CAD_RUN_CACHE_DIR`, as every gate sets it).
   - **What does not fail:**
     - the structure alone, cold or replayed from the store;
     - the made assembly, then the structure, in separate processes;
     - all tests on one thread with the store on;
     - all tests in parallel with the store off.
   - **What I ruled out:**
     - the nested bed document: byte-identical in every out dir, its links' stamps equal to the linked plates' own;
     - a torn store round (the reverted fix);
     - the store's replay of the GA itself: the structure's own fresh kernel run reports no balloon facts.
   - **Where it is not:** FreeCAD's stderr in that run shows only `hasher mismatch` lines, and the passing GA runs have the same 7.
   - **Where it is likely:** the kernel's workers when two runs open documents restored from the same stored runs at once. That is F1's family (`66333d5`), concurrent rather than sequential.
2. **A face sketch's u runs along the face's longer side.** The headstock base is 300 × 200, so u is the part's x. I first turned the bore about the wrong sketch axis, and the made assembly refused it (C0073). P3's outline made that visible at once, and the datum-sketch test now asserts `u=1,0,0`.
3. **Measuring holes from a face's centre is fragile once pads fuse with it.** Seen twice this item: the bed top's strips (deviation 5) and the merged drive end, where the tappings are measured from the fused face's centre (y 100, z 90). It is the same family as R2's finding 1. A `:from` corner, or a datum plane, is the robust way to say it.
4. **Interferences in the made assembly were already recorded and are unchanged by this item:**
   - `flush-1`/`rear-carriage-1`: 24000 mm³ (the Z2 carriage's place);
   - `radford-1`/`huron-output-1`: 3120.5 mm³ and `huron-base-1`/`huron-output-1`: 5579.6 mm³ (the articulation's place).
   These are T7.2 and T7.3 placement questions.

## Open questions (each with a recommendation)

1. **Finding 1: how is it carried?**
   - Options: (a) an engine item that makes concurrent builds sharing stored sub-assemblies safe (the run store with the FreeCAD workers), with a red test of two structure-like builds at once; or (b) the toolroom tests serialised.
   - **Recommend (a)**, before the structure switch. (b) hides the defect from every later item that nests a sub-assembly twice.
2. **OQ1(a)'s `:across`:** I read it as the pitch between neighbouring holes (span = (count − 1) × across), the literal "holes :across apart". For two holes the two readings agree. **Recommend confirming it, and this gloss line for the owner's `.dsl`:** "a bolt-pattern with no :by is one row of :count holes, each :across from the next".
3. **OQ1(b)'s plate:** the table (as landed) or the holder? **Recommend the table**, for §5.5's "hardened, replaceable" pins in the cross-slide's ground face, with the holders the bores that drop over them.
4. **Go for -R4:** the structure switch from the appendix once finding 1 is carried, then the bed's and headstock's sheets re-rendered, conformance re-recorded (toolroom moves listed, T6 none), check-item, and T7.1 closed. Or rule the switch out of T7.1, and -R4 is just the sheets, the re-record and check-item.

## T7.2 entry list (seen coming)

- The locked-freedom row (S3c), `place :travel` (M4) and the clamp matrix as 4-hole features (P6), as the dispatch lists. The owner's A4, A5 and A6 come first.
- The D1-6 socket in the cross-slide needs a face sketch or datum-plane cut along z (cad-core-025 finding 1, carried).
- Where the saddle, the Z2 carriage and the Huron's output stand: finding 4's three interferences.
- The structure's three on made parts, if not done in -R4 (OQ4).
- When made, the structure's saddle and Z2 freedoms will read "along x" on the made bed's ways (seen in the switch).

## Timing

| What | Time |
|---|---|
| check-step, OQ1(a) (full crate tiers: the cad-board and cad-vocab change reaches every crate) | 96 s |
| check-step, OQ1(b) | 6 s red (impact map stale), then 10 s |
| check-step, the headstock | 11 s |
| check-step, the bed | 16 s |
| check-step, the structure switch | 19 s red (finding 1) — backed out |
| check-step, the three in the made assembly | 17 s |
| check-item | not run (STOP) |
| Working time | OQ1(a), OQ1(b), the headstock and the bed each landed inside their box. The structure switch overran the box: about 45 minutes on finding 1. |

## R/T

`receipts/inbox/cad-core-025-R3.md`.

## Cleanup

- Removed my scratch in `/tmp`: `cad025r3-store` (a private run store for the reproductions, 8 MB), the logs, the structure-switch diff (copied into the appendix below) and a copy of the test file; about 8 MB in all.
- `target/` kept: 575 GB free, over the 200 GB line. No Postgres touched, no worktree made.

## Appendix — the structure switch, backed out (finding 1)

Against `67c1f1f`. With it, the structure test reads 18 instances, 90 removed and mobility 12 (the drive pulley pressed on the spindle, a tbd). Its saddle and Z2 freedoms read "along x". Its interferences are the alternatives, plus the pulley's solid envelope over the journal it is pressed on. All of that is green alone or on one thread, and red beside the made assembly with the store on.

```diff
diff --git a/examples/toolroom-lathe/toolroom-lathe.cad b/examples/toolroom-lathe/toolroom-lathe.cad
index 6da5a87..2c9f4c6 100644
--- a/examples/toolroom-lathe/toolroom-lathe.cad
+++ b/examples/toolroom-lathe/toolroom-lathe.cad
@@ -4,43 +4,24 @@
 \ by kind and nominal; every mate the §5.2 datum stack and the §7.1 load path imply is written as the lexicon has words
 \ for it. A line the lexicon has no word for is a comment `;; GAP:` with the line that would have been written and the
 \ brief's section. Since T7.0 (cad-core-024) it checks clean and builds partial over envelopes. The frame is the bed's: x along it from its headstock end, y
-\ across from the front, z up from the floor; the bed's ground top (the ways) is 200 up (§3.1 "approximately 200 mm
-\ box-section bed", read as a 200 square section — a guess), the spindle axis 150 above it (§3.1), z 350.
+\ across from the front, z up from the floor; the bed's ground top is 200 up and the ways' 210 (§3.1 "approximately
+\ 200 mm box-section bed", read as a 200 square section — a guess), the spindle axis 150 above the ways (§3.1), z 360.
+\ Since T7.1 (cad-core-025-R3) the bed, the headstock and the spindle are the made parts; the rest are envelopes.
 \ Since T7.0 (cad-core-024): a tbd takes every slot a made site does (S1); a face takes no nominal (S1b ruled no), so
 \ the audit's 34 face nominals are not written.
 
-\ ---- §3.1 the bed: grounded. Length not in the brief: 1200 guessed (open question).
+\ ---- §3.1 the bed, the headstock and the spindle: made at the brief's depth (T7.1, cad-core-025-R3) — the bed bolted,
+\ dowelled plates, its ground top 200 up and the ways' 210; the wrap-around headstock, its bearing line-bored 160
+\ over its base; the spindle with its two ~Ø60 plain-bearing journals, ~Ø35 through-bore and D1-3 nose (a taper).
 library "brief.cad"                                                                 ( -- )
-tbd part :as bed :envelope bed-length bed-width bed-height                          ( -- part )
-bed expose :kind face :as headstock-seat                                            ( part -- interface )
-bed expose :kind bolt-pattern :nominal headstock-bolt :count clamp-count :across headstock-bolts-across :by headstock-bolts-by :as headstock-bolts ( part -- interface )
-bed expose :kind face :as front-way                                                 ( part -- interface )
-bed expose :kind face :as front-way-side                                            ( part -- interface )
-bed expose :kind face :as rear-way                                                  ( part -- interface )
-bed expose :kind face :as rear-way-side                                             ( part -- interface )
-bed expose :kind face :as drive-end                                                 ( part -- interface )
-bed expose :kind bolt-pattern :nominal Ø11 mm :count 4 off :across 100 mm :by 100 mm :as drive-bolts ( part -- interface )
+part "bed.cad" :as bed                                                              ( -- part )
+part "headstock.cad" :as headstock                                                  ( -- part )
+part "spindle.cad" :as main-spindle                                                 ( -- part )
 
-\ ---- §3.1 the headstock: fabricated, wrap-around; envelope guessed (300 long, the bed's width, 250 high to clear
-\ the 150 centre height). Its spindle bore: the ~60 plain bearing (§3.1).
-tbd part :as headstock :envelope headstock-length bed-width headstock-height        ( -- part )
-headstock expose :kind face :as base                                                ( part -- interface )
-headstock expose :kind bolt-pattern :nominal headstock-bolt :count clamp-count :across headstock-bolts-across :by headstock-bolts-by :as feet ( part -- interface )
-headstock expose :kind bore :nominal spindle-bearing-dia :fit H7 :as spindle-bearing    ( part -- interface )
-headstock expose :kind face :as thrust-face                                         ( part -- interface )
-
-\ ---- §3.1 the spindle: ~60 plain-bearing journal, ~35 through-bore, D1-3 Camlock nose. Envelope guessed (Ø90 x 400).
-tbd part :as spindle :envelope spindle-collar-dia spindle-length                    ( -- part )
-spindle expose :kind journal :nominal spindle-bearing-dia :fit g6 :as bearing-journal   ( part -- interface )
-spindle expose :kind shoulder :nominal spindle-collar-dia :as thrust-collar             ( part -- interface )
-spindle expose :kind bore :nominal spindle-bore-dia :as through-bore                    ( part -- interface )
-\ D1-3 (ISO 702-2 size 3): the short 7°7'30" taper, gauge Ø53.975, the flange face, three cam studs on a Ø70.6 pcd.
-\ ;; WAITS T7.1, `:kind taper` (S4): spindle expose :kind taper :nominal Ø53.975 mm :angle 7.125 deg :as nose-taper  — §3.1, §4: no taper kind;
-\ ;;      written below as a journal at the gauge diameter (the cone-as-round row refuses a cone as a round).
-spindle expose :kind journal :nominal d1-3-gauge :as nose-taper                     ( part -- interface )
-spindle expose :kind shoulder :nominal d1-3-flange :as nose-face                    ( part -- interface )
-spindle expose :kind bolt-circle :nominal d1-3-cam :pcd d1-3-cam-pcd :count d1-3-cams :as cam-studs ( part -- interface )
-spindle expose :kind face :pcd main-drive-pulley :as drive-groove                   ( part -- interface )
+\ ---- the spindle's drive pulley (§3.1 drive calculations): not drawn; the belt row reads its groove's pitch circle.
+tbd part :as drive-pulley :envelope main-drive-pulley 30 mm                         ( -- part )
+drive-pulley expose :kind bore :nominal Ø50 mm :as bore                             ( part -- interface )
+drive-pulley expose :kind face :pcd main-drive-pulley :as groove                    ( part -- interface )
 
 \ ---- the main spindle drive (§3.1 drive calculations; §8.1 spindle encoder): a motor and belt on the bed's end.
 \ Envelope guessed (250 x 200 x 300).
@@ -166,22 +147,26 @@ bed-1 ground
 
 \ §3.1, §7.1 "bed and headstock continuity": the headstock on its seat, bolted (face + bolt pattern: fixed).
 headstock instance :as headstock-1                                                 ( part -- instance )
-headstock-1 place :at 0 mm 0 mm bed-height                                          ( instance -- instance )
 headstock-1.base bed-1.headstock-seat mate :as headstock-on-seat                   ( interface interface -- )
 headstock-1.feet bed-1.headstock-bolts mate :as headstock-bolted                   ( interface interface -- )
 
-\ §3.1 the spindle in its plain bearing, its collar on the thrust face (journal + face: revolute, the spindle's turn).
-spindle instance :as spindle-1                                                     ( part -- instance )
-spindle-1 place :at spindle-tail-x spindle-y spindle-axis-z :rotate y 90 deg        ( instance -- instance )
-spindle-1.bearing-journal headstock-1.spindle-bearing mate :as spindle-in-bearing  ( interface interface -- )
-spindle-1.thrust-collar headstock-1.thrust-face mate :as spindle-thrust            ( interface interface -- )
+\ §3.1 the spindle in its plain bearing, its flange's back on the thrust face (journal + face: revolute, the spindle's
+\ turn); the rear journal in the same line-bored bore, verified on the axis the front placed (P8).
+main-spindle instance :as spindle-1                                                ( part -- instance )
+spindle-1.bearing-front headstock-1.spindle-bearing mate :as spindle-in-bearing    ( interface interface -- )
+spindle-1.flange-back headstock-1.thrust-face mate :as spindle-thrust              ( interface interface -- )
+spindle-1.bearing-rear headstock-1.spindle-bearing mate :as spindle-rear-bearing   ( interface interface -- )
 
-\ the main drive bolted to the bed's end, its belt to the spindle's groove (the belt row: verified, never placed).
+\ the main drive bolted to the bed's end, its belt to the spindle's pulley (the belt row: verified, never placed); the
+\ pulley pressed on the spindle's drive journal (fixed), standing where the journal is (x -50 to -20).
 main-drive instance :as main-drive-1                                               ( part -- instance )
 main-drive-1 place :at main-drive-x 0 mm 0 mm                                       ( instance -- instance )
 main-drive-1.mount-foot bed-1.drive-end mate :as drive-on-end                      ( interface interface -- )
 main-drive-1.mount-bolts bed-1.drive-bolts mate :as drive-bolted                   ( interface interface -- )
-spindle-1.drive-groove main-drive-1.motor-groove mate :as spindle-belt             ( interface interface -- )
+drive-pulley instance :as pulley-1                                                 ( part -- instance )
+pulley-1 place :at -50 mm spindle-y spindle-axis-z :rotate y 90 deg                ( instance -- instance )
+pulley-1.bore spindle-1.drive-journal pressed :as pulley-on-spindle                ( interface interface -- )
+pulley-1.groove main-drive-1.motor-groove mate :as spindle-belt                    ( interface interface -- )
 
 \ §3.2 Z1: the saddle on the front way, its tongue on the way's side (two faces, normals crossing: prismatic along x).
 saddle instance :as saddle-1                                                       ( part -- instance )
```
