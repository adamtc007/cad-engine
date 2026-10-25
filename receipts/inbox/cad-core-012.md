## ID

cad-core-012 · branch `main` · HEAD `1d382ad` (and this receipt's commit) · pushed: no · signed: no · tagged: no.

- **Parent:** EOP-DISPATCH-CAD-T6 v0.1, the **T6.1** row (the tailstock), under standing rulings 1–6. It answers:
  - the four parts, each its own file, and the tailstock sub-assembly with its drawing and bill;
  - the lathe's tailstock: the `tbd` replaced, the mate on the rear way solved, the slide named;
  - the centre-height check, and every rule-2 proposal the lexicon's limits forced.
- **Commits:** one per step on `566b247`, each `&&`-gated on `scripts/check-step.sh`. None amended.

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `4266404` | `tailstock-base.cad`: the casting on the rear way |
  | 2 | `f81d907` | `tailstock-body.cad`: bored for the quill, split and clamped |
  | 3 | `08a294a` | `tailstock-quill.cad`: the turned quill, its taper socket and keyway |
  | 4 | `a2976a0` | `tailstock-clamp.cad`: the clamp screw the split needs |
  | 5 | `18716b0` | `tailstock.cad`: the sub-assembly, its A3 sheet, section and bill |
  | 6 | `9549a12` | the lathe: the tailstock on its way, its slide named, its centre checked; the solver's two changes |
  | 7 | `1d382ad` | conformance re-recorded; the lathe and headstock demos' facts |

## Done

**The tailstock exists and stands on the lathe.** `lathe.cad` builds `partial` only for its three remaining `tbd` parts (carriage, feed, drive). The tailstock is not Lost, not Partial and not pending: its mate on the rear way is solved, and its centre is verified on the spindle's axis.

### The derived numbers

- **The spindle's axis is 270 above the floor**, and 120 across from the front:
  - `bed.cad`: the ways are 140 up; the headstock's seat block is padded 20 on top of them, so its top is 160 up.
  - `headstock.cad` puts the housing on the seat: `headstock-1` at (0, 40, 160).
  - `headstock-housing.cad`: the bore is 110 above the housing's bottom, on its centre line (160 across, so 80 in).
  - So the axis is at z = 160 + 110 = **270** and y = 40 + 80 = **120**. The build agrees: `spindle-axis` comes out of the headstock at (−3, 80, 110) in the headstock's frame (`sub_assemblies.rs`), which is (−3, 120, 270) on the lathe.
- **The tailstock's centre is 130 above the way.** The way is 140 up, so 270 − 140 = 130. The body's bore is drawn on y 120, z 130 in the tailstock's frame, whose z 0 is the way and whose y is the lathe's.
- **Between centres:** the spindle's nose is at x 250 and the quill's nose at x 420, so they are 170 apart at the tailstock's nominal place. The base runs x 420–580 on the 600 bed.
- **The socket's taper, 1 in 20 on the diameter:** Ø17.8 at the mouth to Ø14 over 76.
  - A Morse No. 2 is Ø17.780 at the gauge line and 1 in 20.020, 75 to 80 deep. This is that, rounded so the cone's numbers stay whole tenths.
  - Why MT2: it is the size a Ø40 quill carries (a wall of 11 at the mouth), and a centre or a drill chuck's arbor for this lathe's work fits it. The spindle has no socket, so nothing else fixes the choice.
  - It is turned with the spindle nose's cone word, `taper :to Ø14 mm :over 76 mm`, in a groove profile.

### The parts (each red, then green on the kernel; volume by hand in its header; every interface resolved; Lost 0, Ambiguous 0)

All four are drawn in the tailstock's frame (x along the bed from the base's left end, y the lathe's, z up from the way). The parts therefore stand where the sub-assembly's mates put them.

| Part | What | Volume (hand = kernel) | Exposed |
| --- | --- | --- | --- |
| `tailstock-base.cad` | a shoe 60 wide on the way; a tongue 20 wide hanging 20 into the track against the rear rail's inner side; the casting 180 across over both; on top a key slot along y, four M12 tapped for the body, four Ø13 clamp holes through to the way | 1290436.44 mm³ | `way-face`, `clamp` (bolt pattern 80 × 30), `seat`, `seat-bolts` (136 × 90) |
| `tailstock-body.cad` | a block on a foot flange, bored Ø40 H7 along x on y 120, z 130; its nose end split 3 wide into the bore; an M8 clearance hole across the split; four Ø13 through the flange; a key under the flange in the base's slot | 1659958.45 mm³ | `base`, `bolts`, `quill-bore` (bore Ø40 H7), `clamp` (axis), `clamp-face` |
| `tailstock-quill.cad` | turned: a Ø40 h6 barrel 160 long; the MT2-ish socket, a Ø10 drift, the feed screw's bore at the tail (Ø14, M16's tapping size; the thread as the spindle's, no helix); a keyway 8 × 100 along the top | 173193.85 mm³ | `barrel` (journal Ø40 h6), `socket` (axis), `key` (the keyway's floor) |
| `tailstock-clamp.cad` | turned: an M8 screw, its head Ø20 × 12, its shank Ø8 × 100 | 8796.46 mm³ | `shank` (axis), `seat` (shoulder Ø20) |

**What the bed offers the base.** The rear way (y 180–240, 140 up), and the track between the rails (y 60–180, its floor 30 below the ways). The rear rail's inner side is the track's rear wall, so the track allows a tongue. There is no hole on the way: a tailstock slides, so its clamp bolts reach nothing of the bed's yet (deviation 6).

### The sub-assembly, `tailstock.cad`

- `base-1` grounded.
- `body-1` seated and bolted: face + bolt pattern, **fixed**, where it was drawn (0, 0, 0).
- `quill-1` in the bore: journal in bore, h6 in H7, **cylindrical**, on the bore's axis at (0, 120, 130). Its freedom along the axis is at zero from its frame, so its nose is at the base's left end.
- `screw-1` through the clamp: its shank's axis on the hole's and its head on the body's front, **revolute**.
- **The key against the quill's turning is not written** (proposal P2): no mate in the lexicon takes a face along a journal's axis.
- Exposed outward: `base` (the way face), `clamp` (its bolt pattern), `centre` (the quill's socket axis).
- Mobility 3, every mate solved, no pair interferes, Lost 0, Ambiguous 0.
- **The drawing:**
  - one A3 sheet at 1:2, a third-angle group (front, top, right);
  - four balloons, and the bill as a table;
  - a section through the quill on the vertical plane through its axis (the top view cut and seen from below): the socket, the drift, the feed screw's bore and the split are drawn in it;
  - `centre-height` 130 and `seat-height` 50 on the end view, each the board's number and the kernel's;
  - DXF headless.
- **The bill:** `tailstock-base`, `tailstock-body`, `tailstock-quill`, `clamp-screw`, one each. The part is named `tailstock-quill` because its file names its revolve `quill` (REG-E1).

### The mobility report, before and after

**The lathe, before** (`566b247`): mobility 24, 4 pending.

| Instance | DoF | Freedoms | Pending |
| --- | --- | --- | --- |
| bed-1 | 0 | — | no |
| headstock-1 | 0 | — | no |
| tailstock-1 | 6 | along x, along y, along z, about x, about y, about z | **yes** (tbd) |
| carriage-1 | 6 | all six | yes |
| feed-1 | 6 | all six | yes |
| drive-1 | 6 | all six | yes |

After each mate: on-the-seat 27, bolted-down 24, tailstock-on-the-way 24, carriage-on-the-way 24, feed-in-the-track 24, driven 24.

**The lathe, after** (`1d382ad`): mobility 21, 3 pending.

| Instance | DoF | Freedoms | Pending |
| --- | --- | --- | --- |
| bed-1 | 0 | — | no |
| headstock-1 | 0 | — | no |
| **tailstock-1** | **3** | **along x, along y, about z** | **no** |
| carriage-1 | 6 | all six | yes |
| feed-1 | 6 | all six | yes |
| drive-1 | 6 | all six | yes |

After each mate: on-the-seat 27, bolted-down 24, **tailstock-on-the-way 21**, on-centre 21 (it closes a loop, so it is verified and never counted), carriage-on-the-way 21, feed-in-the-track 21, driven 21.

**The tailstock's own** (its build, as the headstock's spindle is the headstock's): mobility 3. `quill-1` 2 (along the axis, about the axis), `screw-1` 1 (about the axis). After each mate: body-seated 15, body-bolted 12, quill-in-bore 8, screw-in-hole 4, screw-seated 3.

**Against standing ruling 4 ("the real freedoms and only those"):**
- `tailstock-1 along x` is the slide, named as the first ruling asks.
- `along y` and `about z` are **not real freedoms**: the tongue against the rail takes them away on the machine. They are the missing mate of proposal P1.
- In the tailstock's own report, `quill-1 about the axis` is likewise the missing key of P2.
- `screw-1 about the axis` is real: the clamp is turned by hand.
- So the report is red under ruling 4 in exactly two places, each a word the lexicon lacks. By rule 2, the step stopped there and the words are proposed below.

### What was done for the slide, and whether it needed a word

**No word was added.**
- **The freedoms in the lathe's axes.** A planar joint's freedoms are named by the frame's axes where the face it seats on is square to one of them; on the way they are along x, along y and about z. Elsewhere they are still named by the face ("along the face", …). Cylindrical and revolute joints keep "along/about the axis" (open question 2).
- **The nominal along the freedom, `place` as it stands.** As the V&S says, the solver keeps a freedom at zero from the part's frame. Unplaced, the tailstock lands at x 0, y 0, inside the headstock. The fix is the existing word:
  - `tailstock-1 place :at 420 mm 0 mm 140 mm` is now the nominal along the freedoms its mate leaves. The solver keeps it there, and checks that the mate meets the instance where it is placed.
  - A place the mates do not meet is refused, never moved onto them: **C0086** (`MateRefusal::PlacedOff`), giving the move or turn the mates would need.
  - A place on an instance whose mates leave no freedom is C0072, as before.
  - A `:home` on the mate was not needed. The V&S sentence "a freedom the mates leave is kept at zero from the part's frame" now reads, in the code, "… or where the instance is placed by hand". That is the owner's line to amend (open question 1).
- **Red:**
  - With the place removed, the tailstock stands at (0, 0, 140), inside the headstock. The front view draws no edge of it, so its balloon is refused (C0078).
  - Set over 10 across (`place :at 420 mm 10 mm 140 mm`), `on-centre` is refused: "the two axes are 10.000 mm apart" (C0070).
  - Both are tests (`lathe_assembly.rs`).

### How the centre check is expressed

It is checked in two places, and no word was needed for either:
1. **In the tailstock's own frame, a dimension.** `centre-height`, from the way face to the quill's axis on the end view, is 130. The board predicts it and the kernel draws it.
2. **On the lathe, a new check made of the words there are.**
   - `tailstock-1.centre headstock-1.spindle-axis mate :as on-centre` is an axis on an axis between two instances the tree already joins through the bed, so it closes a loop. It is verified where the two stand, Consistent or Inconsistent (cad-core-005 ruling 3), and never placed by or counted. It reads **consistent**.
   - The headstock had no axis interface for it, so `spindle.cad` and `headstock.cad` each grow one under rule 3: `spindle-axis`, journal-1's axis, carried outward. One line each, with the reason in a comment.
   - This checks coaxiality (height and across), not height alone. It is what "set true" means.

### Rule-2 proposals (each a step stopped; not added)

**P1. `slides`: a face sliding on a face, located across by a second face (the tailstock's tongue in the track; the carriage's dovetail, T6.2).**
- **Signature:** `( first second -- )`, named by `:as`. The two interfaces are faces, on a pair that already has a face on a face whose normal is not parallel to theirs.
- **Gloss:** "join two instances at a side face of each, the first sliding against the second, named by :as: with the face-on-face the pair has already, a prismatic joint, the slide along the line the two faces' planes meet in, named in the frame's axes where it is one of them."
- **Example:** `tailstock-1.tongue-side bed-1.rear-way-side slides :as located-across`.
- **DoF:** the pair's two mates together remove 5 and leave 1 (along x on the way). The tailstock would read `tailstock-1 1 along x`: ruling 4 met.
- **What it needs besides the word:**
  - the bed grows `rear-way-side` (the rear rail's inner face) under rule 3;
  - the base exposes `tongue-side`.
  - Both are side faces of pads fused with others. Today the board cannot predict them at check (`tongue back-of` was Ambiguous, "{Face5} or {}"), which is why the base does not expose it (deviation 4).
- **The alternative without a word:** a mate-table row in "Joints by mate pair", read off the mates already written: "two faces on one pair, their normals not parallel: prismatic (5), the slide along their planes' line". This is the T6.2 entry question; one ruling answers both.

**P2. `keyed`: a journal in its bore, held from turning by a key on a flat along its axis (the quill's keyway; later the spindle's pulley key, T6.4).**
- **Signature:** `( first second -- )`, named by `:as`. The first is a face along a journal's axis (the keyway's floor, `quill-1.key`); the second is the face of the key that bears on it (a key screw in the body, which the body would grow).
- **Gloss:** "key a journal in its bore against turning, at a flat along its axis and the key's face that bears on it, named by :as: with the journal-in-bore the pair has already, a prismatic joint, free only along the axis."
- **Example:** `quill-1.key body-1.key-screw keyed :as against-turning`.
- **DoF:** with `quill-in-bore`, it removes 5 and leaves 1: `quill-1 along the axis`, the feed.
- **The alternative without a word:** the mate-table row "a journal or an axis in a bore with a face parallel to the axis: prismatic (5), the slide along the axis". Today `place_pair` refuses that face as "not square to the axis", and `joint` has no row for it.

**P3 (only if ruled instead of the `place` reading above).** `:home <length>`, a named value on `mate`: the nominal along a mate's one remaining slide. Signature `( first second :home length -- )`; gloss "… placed :home along the freedom it leaves"; example `tailstock-1.base bed-1.rear-way mate :home 420 mm :as tailstock-on-the-way`; DoF unchanged. It is not needed while `place` carries the nominal (above); it would be once P1 leaves one freedom and a place on three axes reads as more than that freedom.

## Files

- **Step 1:** `examples/tailstock-base.cad`, `crates/cad-engine/tests/tailstock.rs` (both new).
- **Steps 2–4:** `examples/tailstock-{body,quill,clamp}.cad` (new); `crates/cad-engine/tests/tailstock.rs`.
- **Step 5:** `examples/tailstock.cad` (new); `crates/cad-engine/tests/tailstock.rs`.
- **Step 6:**
  - `crates/cad-board/src/{solve,mate}.rs`; `crates/cad-vocab/src/{problem.rs,pack/assembly.rs}`; `public-api/cad-board.txt`;
  - `examples/{lathe,spindle,headstock}.cad`;
  - `crates/cad-engine/tests/{lathe_assembly,assembly_drawing,bom,outline,pair,sub_assemblies,headstock_layout}.rs`.
- **Step 7:** `conformance/1.1.4.facts`; `demos/lathe/README.md`, `demos/headstock/README.md`, `demos/README.md`, `README.md` (the lathe's row in the demos table only).
- **Receipt:** `receipts/inbox/cad-core-012.md`. No owner file was touched (`AGENTS.md`, `docs/eop/*`). Nothing in `cad-fusion` or `substrate/fusion/` was touched (standing ruling 5).

## Tests

- **check-step:** green after each step's change, before its commit.
- **check-item:** **green** at `1d382ad`, first run.
  - check-all, debug and release: **1678 passed, 0 failed, 26 ignored**. At cad-core-011 it was 1662 / 0 / 26: +16 is the 8 new tests in both profiles. No test was removed or loosened.
  - Conformance: 32 examples, 0 facts differ.
  - `demos/run.sh all`: green.
  - Both appendix `--check` runs: green (Appendix A and Appendix B are current).
  - `test_register.py`: 15 OK.

- **New tests:**
  - `cad-engine/tests/tailstock.rs` (+6, kernel):
    - the four parts: each Built, its volume against the header's formula to 1e-3, its interfaces by name, all resolved, Lost 0 / Ambiguous 0, its box. The quill also checks that `socket` is an edge, the mouth circle. The body's volume includes the clamp hole's 3 inside the split, so it checks the hole crosses the split, i.e. that `:from lower-left` put it at the nose end.
    - the sub-assembly: mobility 3 by instance and freedom; every mate solved; the joints; no interference; the body's and quill's placements; the exposed names.
    - the drawing: the bill, four balloons, 130 and 50 read back, the DXF, and the section in the saved document.
  - `cad-board` `solve.rs` (+1, pure): `a_face_on_a_way_slides_along_it_from_where_it_is_placed`. It checks:
    - planar, 3 DoF, named along x, along y, about z;
    - unplaced, at zero from the frame;
    - placed by hand along the freedoms, kept;
    - 10 off the way, refused PlacedOff "10.000 mm";
    - turned off, refused "turn it".
  - `cad-engine/tests/lathe_assembly.rs` (+1, kernel): `the_tailstock_slides_on_the_rear_way_on_centre_with_the_spindle`. It checks the lathe's whole report as in the table above, the tailstock's place and box, no interference, and the two reds (C0078 unplaced, C0070 set over).
- **Red runs:**
  - The base and the body were red at check before green: the tongue's side, then the body's side faces, a face-padded boss and the hole's walls before the split, each Ambiguous; each was taken from a face the board can predict.
  - The quill was red by absence (file moved away: Failed), then green on its first build.
  - The clamp screw and the sub-assembly were green on their first build; their red is absence.
  - The board test was written with the code; its red is the old behaviour, also visible in the lathe's two reds.
- **Tests changed, not loosened** (the lathe now has three tbd, the tailstock nested; the headstock and spindle each one interface more):
  - `lathe_assembly.rs`: queries, mates, pending interfaces, bill, outline, byte-stable documents (plus the tailstock's).
  - `assembly_drawing.rs`: the lathe's queries, pending mates and bill, its byte-stable documents (plus the tailstock's). The "drawn as nothing" test now strips the carriage's envelope where it stripped the tailstock's.
  - `bom.rs`: the tailstock nested with 4. `outline.rs`: `carriage-1.saddle` Pending where `tailstock-1.base` was.
  - `pair.rs`: the spindle's 13 interfaces. `sub_assemblies.rs`: `spindle-axis` among the headstock's, its geometry asserted, the later indices shifted. `headstock_layout.rs`: its exposed names.
- **Conformance changes** (step 7): 32 examples, 2823 → 3469 facts.
  - **649 new:** the five tailstock examples' 647 (base 110, body 125, quill 64, clamp 33, tailstock 315), and `interface.spindle-axis` in spindle and headstock. (Step 7's commit message says "659 new": that is the diff's inserted lines, which count the 10 changed facts too. The commit is not amended.)
  - **10 changed:**
    - spindle liveness 40 → 42 resolved; spindle-in-shell liveness 50 → 52; headstock liveness 89 → 92;
    - the lathe's: `assembly` (as the tables above), `body.volume` 23361806.64 → 26494191.92, `export.lathe.dxf`, `fcstd.Assembly.FCStd.Document.xml`, `instance.tailstock-1` (at 420 0 140, box (420, 58, 120)–(580, 240, 330), volume 3132385.28, the four parts' sum), `kernel_budget` 25 → 33/200, `liveness` 30 → 34 resolved and 8 → 6 pending.
  - **3 gone:** the lathe's `interface.base` (pending) and the tbd tailstock's two envelope documents.
  - Nothing else moved: the headstock's documents are unchanged, since an outward exposure adds no object.
- **Budgets (line by line):** every line unchanged.
  - **cad-board 316:** no function added. `seat_normal` and `frame_axis` are private. The public surface grew by one variant: `MateRefusal::PlacedOff { instance, why }` (+3 baseline lines, the variant and its two fields), as `PlacedTwice` is public.
  - **cad-vocab 79:** unchanged; the C0086 mapping and the narrowed C0072 condition are inside existing functions.
  - The others are untouched.
  - **Clusters (rule 14):** no new name in any module's count, since a variant is not a name. The ratchet's review lines are the ones before this item: cad-board `board_core::api` 17, `kinds` 16, `assembly` 15; cad-engine `outcome` 29; cad-lower `model` 34; cad-vocab `check` 17.
- **Lexicon:** 80 words. `git diff 566b247 -- 'crates/cad-vocab/src/pack/*.dsl'` is empty. No signature changed.
- **Rule 8:** green (check-step's scan): no new crate, and nothing outside cad-freecad names FreeCAD.
- **Build+test time per step:** under 20 min each. The longest was step 6: three lathe builds per lathe test, about 40 s each, and the affected tests about 4 min. Nothing is left over.

## Deviations (with reasons)

1. **`lathe.cad` was edited beyond "the tbd line replaced and the hand placement removed".**
   - Also removed: the tbd's own `tailstock expose :kind face :as base` (the tbd's declaration; the part file now offers `base`).
   - The hand place was *replaced* by the nominal (420, 0, 140), as the prompt asks.
   - Added: one line, `on-centre`, the check the prompt and the dispatch row ask the assembly to make.
   - The comment block was rewritten to say so.
2. **Two finished files grew an interface** under rule 3: `spindle.cad` and `headstock.cad`, `spindle-axis`, so the lathe's check has an axis to verify against. Their facts that moved are listed above.
3. **The solver changed in two ways, by no ruling but the prompt's own options** (open question 1):
   - a planar joint's freedoms are named in the frame;
   - a hand place on a mated instance with freedom left is its nominal along them, with a new check code, C0086.
   - C0072's condition narrowed to "its mates leave it no freedom", and its message says so. Its existing test (a fixed cap) is unchanged and green.
4. **The tongue's side is not exposed.** The board cannot predict a pad's side face that is partly fused with another pad's face (Ambiguous at check), and no mate would take it anyway (P1). The tongue is modelled, so the geometry is ready.
5. **The parts carry interfaces beyond the prompt's lists**, each needed by a mate:
   - the base's `seat-bolts` (the body is bolted to them);
   - the body's `clamp-face` (the screw's head seats on it);
   - the screw's `shank` and `seat`;
   - the body's key, a feature the prompt did not ask for, which rides the base's cross-adjustment slot.
6. **The clamp is exposed but not mated on the lathe.** The bed has no hole on the rear way; a tailstock slides, so it could have none. The base's `clamp` pattern is exposed outward and waits for a clamp bar the bed does not have.
7. **The "split clamp boss" is the block's nose end**, not a boss of its own. A boss padded from the block's front face, and the hole drilled from its top, were Ambiguous at check (the board cannot predict a pad from a face sketch). The split and the screw are as asked.
8. **The section's test reads the saved document**, not the outline. The outline leaves a section view `predicted` unless something is dimensioned or ballooned on it (see the findings).
9. **The new test file has the test-root `#![allow(…)] // AGENTS rule 7: test code`** that every test file in the repository carries. There is no `#[allow]` in library code.
10. **The root `README.md` was edited in one table cell**, the lathe's demo row, so it stops saying "four tbd". Its first screen is the owner's (T6.7) and was not touched.

**Findings recorded, not fixed** (rule 6). The last four were worked around rather than closed, which T6.6 collects:
- **A section view is `predicted` in the outline** until something is drawn on it, though the kernel drew it (`quill-section`). Balloons stay `predicted` too, as on the lathe before this item.
- **Worked around:** a pad's side face fused in part with another pad's is Ambiguous at check (`tongue back-of`).
- **Worked around:** a pad from a face sketch, and a selector on that pad, are Ambiguous at check (the body's boss).
- **Worked around:** a hole's walls cut in two by a later pocket are Ambiguous at check; they were made after the split instead.
- **Worked around:** a cone face is no round for an `axis` interface. The quill's `socket` is the circle where the cone meets the nose, an edge interface.

## Open questions

1. **Ruling the solver's two readings** (deviation 3). Should "Joints by mate pair" read:
   - "a freedom the mates leave is kept at zero from the part's frame, **or where the instance is placed by hand**: a place on a mated instance is its nominal along the freedoms its mates leave, refused (C0086) where they do not meet it"?
   - "a planar joint's freedoms are named in the frame's axes where its face is square to one"?

   If not, P3 (`:home`) is the alternative to the first.
2. **Should cylindrical and revolute freedoms be named in the frame's axes too** ("about x" for the spindle, "along x" for the quill), when the axis is one of them? That would move the headstock's and spindle-in-shell's recorded `about the axis`. It was not done, so nothing recorded changed meaning.
3. **P1 and P2: a word each, or one mate-table row?** Both are "a face along the freedom another joint leaves: prismatic". P1 is the T6.2 entry question too, so one ruling answers both. P2 also needs the body to grow a key screw's face.

## R/T

Open questions raised 3 · halt no · rule-2 proposals 3 (P1 `slides`, P2 `keyed`, P3 `:home` conditional) · words added 0 · examples added 5 · interfaces grown under rule 3: 2 (spindle, headstock) · check codes added 1 (C0086) · conformance facts 649 new, 10 changed, 3 gone · Law 8 rows worked around (for T6.6) 4 · mobility on the lathe 24 → 21, tailstock-1 along x, along y, about z
