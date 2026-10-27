## ID

cad-core-024 — **T7.0, the brief as parameters** (EOP-DISPATCH-CAD-T7 v0.1, row T7.0; the rulings on cad-core-023, 2026-10-27: 1 S1 admit, 2 S2 ledger row, 3 S1b no, 11 A1–A14 for T7.0's `let` list; the owner's edit `7c3cafc`).
- Branch `main`, from `7c3cafc`; six step commits `cd94766` `a290afa` `8671a74` `680b986` `2fc15d6` `0651c82`.
- Not pushed, signed or tagged. Fusion parked.
- The lexicon is 80 words; 81 once the owner moves `let` in (one edit, below).

## Done

The 20-minute box held every step (working time from the session's start at 15:02): 0a 10 min, 0b 7, step 1 12, step 2 1, step 3 9, step 4 1; the receipt and check-item after.

- **S1 (0a)** — a `tbd` takes every slot a made site does. Its layouts are held to their mates (C0068), and the belt row reads its pitch circles. The audit's structure now checks clean: 32 of its 39 mates hold, and 7 are refused C0069 for the audit's own S3, S3b and S3c reasons.
- **S2 (0b)** — a pending mate's removal is predicted from its kinds. The structure's ledger goes from removed 0 / mobility 96 to removed 80 / mobility 16, every freedom named on its instance. **No T6 conformance fact moves.**
- **Step 1** — `let` landed behind the `library` machinery. Its pack entry is the owner's, written as `examples/toolroom-lathe/PROPOSED-let.dsl`. `brief.cad` carries **113 `let`s**, and every skeleton file with a figure reads them.
- **Steps 2–4**:
  - the structure over envelopes placed from those `let`s;
  - the toolroom corpus in the gates as its own group;
  - the first toolroom sheet, the GA of envelopes, rendered.
- check-item green once (figures under Tests).

### Step by step, red then green

| Step | Commit | Red | Green |
|---|---|---|---|
| 0a S1 | `cd94766` | `tbd_layouts.rs`: 3 of 4 tests red, C0010 "a tbd part offers … only". On the design: the audit's `toolroom-lathe.cad` with its stripped slots restored is refused C0010 on 24 lines (56 problems), plus 23 cascades. | Restriction lifted: a tbd needs no slot and takes every slot its kind takes on a made site. A slot the kind does not take is refused as on a made site. Structure: **1 refusal left**, `:thread` on a bolt layout (P5, ruled for T7.1; annotated `WAITS T7.1`), then clean. |
| 0b S2 | `a290afa` | `tbd_ledger.rs`: removed 0, every tbd 6 free. On the design: removed 0, mobility 96. | `Mobility::dof` and `freedoms`, and `Board::assembly_dof`, count a pending joint's predicted removal; the solver still places no pending instance. Removed 80, mobility 16. |
| 1 `let` | `8671a74` | `lets.rs`: refused C0082, "a library holds definitions and nothing else". | `let` read as its literal where its name is written. |
| 2 envelopes | `680b986` | — (a design step) | checks clean, builds `partial`, mobility 16, interference over envelopes |
| 3 corpus | `2fc15d6` | `impact.py --self-test`: 2 red (the toolroom's `bed.cad` reached T6's `bed` and `lathe_assembly`; its `brief.cad` reached nothing). | Examples keyed by their path under `examples/`; toolroom corpus recorded. |
| 4 GA | `0651c82` | C0089 at 1:10: `ga-views.top` 23.5 mm off the frame. C0078: the rear cassette had no edge drawn. | 1:15, frame fit holds; rendered SVG and PDF |

**S1, what holds of the audit's 39 mates:** 32 hold. That counts the QSM belt, refused C0069 in the audit because a tbd face had no pitch circle; now the belt row reads `qsm-input-pulley` / `motor-pulley-pcd`. 7 are refused C0069, all expected, all the audit's S3 rows: `radford-oriented`, `radford-clamped`, `huron-oriented`, `huron-clamped` (S3), `qsm-oriented`, `qsm-retained` (S3b), `table-locked` (S3c). They stay commented in the file, each marked `WAITS T7.1` or `WAITS T7.2` with the row it waits on. **No layout mate is refused C0068**: the skeleton's layouts agree with each other.

**The audit's "58":** 24 of those lines carried layout slots and are restored. The other 34 carried only a face `:nominal`, which S1b ruled out; they stay unwritten, and a face nominal is still refused C0010 on tbd and made sites alike.

**S2, the facts it moves, as standing ruling 5 requires:**
- **No T6 conformance fact.** `headstock-parts.cad` has no mates: its tbd spindle is placed by hand, and its recorded dof facts read `pending: 0`. No recorded fact in `conformance/1.1.4.facts` has `pending: true`. The T6 corpus compared after the step: **48 examples, 0 facts differ.** The dispatch expected these facts to move; they do not, and the receipt says so rather than move them.
- **Test figures that pinned the old rule, restated:**
  - `cad-vocab/tests/mates.rs` (the cap-mounted tbd spindle 6 → 2; mobility 8 → 4; the unresolved shaft 6 → 2);
  - `cad-engine/tests/sub_assemblies.rs` (the tbd chuck's headstock mobility 7 → 3; the lathe over a tbd bed 6 → 3).
- 0a restated two more for the same reason: `holes.rs` (`:count` on a tbd bore is now refused as Unknown, as on a made bore) and `threads.rs` (a tbd threaded journal is now offered).

## The `let` proposal (the owner's one edit)

**Signature** `( -- )`, written `let <name> <literal>` on one line of a library file.

**Gloss** "a named value of a library file, a name and one literal on its line: wherever the name is written after the library is brought in, in any file that brings it in, it stands as that literal, positional or named; a figure written once, and a changed let moves every fact that read it".

**Example** `let centre-height 150 mm`.

No freedoms: it is no mate.

**The pack lines** (`examples/toolroom-lathe/PROPOSED-let.dsl`):

```
(word let
  :inputs []
  :outputs []
  :op let
  :gloss "a named value of a library file, a name and one literal on its line: wherever the name is written after the library is brought in, in any file that brings it in, it stands as that literal, positional or named; a figure written once, and a changed let moves every fact that read it"
  :example "let centre-height 150 mm")
```

**The owner's edit, exactly:**
1. Append the entry above to `crates/cad-vocab/src/pack/library.dsl`, after `library`.
2. Run `scripts/lexicon-appendix.py`, so Appendix F of the V&S names `let`. The owner-text ratchet (`owner_text.rs`) reds until the V&S does.

Nothing else changes:
- `:op let` is in the op table already (`lexicon.rs`): read in a library, refused in a design with C0082.
- The 80-word guards in `lexicon.rs` and `pack.rs` read the pack: exactly 80 without the entry, exactly 81 with it.
- I tried the entry in place: with it in, the only test red is that owner-text ratchet. The pack file is untouched in every commit (diff below).

**Why it is additive:** it adds one `(word …)` entry. No existing signature or meaning changes. `library`'s own gloss ("holds definitions only") is the owner's to widen: the refusal message now reads "a library holds definitions and nothing else, but for named values (`let`)".

**How it works:**
- A pre-pass in `run_all` reads the `let`s of each library a file names. After the `library` line, each word that is a `let` name stands as its literal, at the place of the use. So it serves `:nominal`, `:envelope`, `place :at` and sketch operands alike.
- The library is hashed as before, so a changed `let` changes every content hash that read it.
- Refused, C0082 at the `library` line with why: a `let` with no literal, or a bare number; a name given twice; a name that is a word already.
- Refused, C0019 at the label: a name the design labels (`:as`, a sketch's name). It is never re-bound (Law 10).
- A file that is wholly a library (comments, definitions, `let`s) checks as a library, so the corpus can build `brief.cad` as it builds `shop.cad`.

## Every `let` in `brief.cad`, with its status

113 `let`s:
- 6 brief-stated exactly: the D1-3 nose by its standard; ER25's 16 mm shank;
- 5 brief-stated as §5.3's "packaging examples", tbd A14;
- 6 brief-stated "approximately", tbd;
- 75 audit-guessed, tbd: the A1–A14 figures and the envelopes the brief gives none of;
- 21 derived from other `let`s, tbd: the layout's sums, written out because a `let` has no arithmetic.

| Let | Value | Brief | Status |
|---|---|---|---|
| `bed-section` | 200 mm | §3.1 | brief-stated "approximately" — tbd A2 |
| `bed-width` | 200 mm | §3.1 | audit-guessed — tbd A2 |
| `bed-height` | 200 mm | §3.1 | audit-guessed — tbd A2 |
| `bed-length` | 1200 mm | — (the brief gives none) | audit-guessed — tbd A1 |
| `bed-plate` | 20 mm | §3.1 | audit-guessed — tbd A13 |
| `way-strip` | 10 mm | — | audit-guessed — tbd A3 |
| `spindle-centre-height` | 150 mm | §3.1 | brief-stated "approximately" — tbd A3 |
| `spindle-bearing-dia` | Ø60 mm | §3.1 | brief-stated "approximately" — tbd |
| `spindle-bore-dia` | Ø35 mm | §3.1 | brief-stated "approximately" — tbd |
| `headstock-length` | 300 mm | — | audit-guessed — tbd |
| `headstock-height` | 250 mm | — | audit-guessed — tbd |
| `headstock-bolts-across` | 160 mm | — | audit-guessed — tbd (the audit's two figures, now one) |
| `headstock-bolts-by` | 120 mm | — | audit-guessed — tbd |
| `headstock-bolt` | Ø13 mm | — | audit-guessed — tbd |
| `spindle-length` | 400 mm | — | audit-guessed — tbd |
| `spindle-collar-dia` | Ø90 mm | — | audit-guessed — tbd |
| `d1-3-gauge` | Ø53.975 mm | §3.1 (D1-3, ISO 702-2) | brief-stated |
| `d1-3-flange` | Ø104.8 mm | §3.1 (D1-3) | brief-stated |
| `d1-3-cam-pcd` | Ø70.6 mm | §3.1 (D1-3) | brief-stated |
| `d1-3-cams` | 3 off | §3.1 (D1-3) | brief-stated |
| `d1-3-cam` | Ø11 mm | §3.1 (D1-3) | brief-stated |
| `saddle-height` | 50 mm | §3.2 | audit-guessed — tbd A6 |
| `slide-height` | 50 mm | §3.2 | audit-guessed — tbd A6 |
| `table-height` | 40 mm | §3.2 | audit-guessed — tbd A6 |
| `flush-table-height` | 30 mm | §5.4 | audit-guessed — tbd A6, A12 |
| `table-diameter` | Ø300 mm | §3.2 | audit-guessed — tbd |
| `table-index` | 90 deg | §3.2 | audit-guessed — tbd A4 |
| `saddle-x` | 600 mm | — | audit-guessed — tbd |
| `rear-carriage-x` | 900 mm | §3.3 | audit-guessed — tbd |
| `d1-6-gauge` | Ø106.375 mm | — | audit-guessed — tbd A8 |
| `d1-6-cam-pcd` | Ø133.4 mm | — | audit-guessed — tbd A8 |
| `d1-6-cams` | 6 off | — | audit-guessed — tbd A8 |
| `d1-6-seat` | Ø165 mm | — | audit-guessed — tbd A8 |
| `footprint-across` | 80 mm | §5.3 | brief-stated as a "packaging example" — tbd A14 |
| `footprint-by` | 90 mm | §5.3 | brief-stated as a "packaging example" — tbd A14 |
| `dowel-dia` | Ø10 mm | §5.3 | brief-stated as a "packaging example" — tbd A14 |
| `clamp-clearance` | Ø11 mm | §5.3 (M10) | brief-stated as a "packaging example" — tbd A14 |
| `clamp-tapping` | Ø8.5 mm | §5.6 (M10) | brief-stated as a "packaging example" — tbd A14 |
| `clamp-count` | 4 off | §5.6 | audit-guessed — tbd A14 |
| `clamps-across` | 60 mm | §5.6 | audit-guessed — tbd A14 |
| `clamps-by` | 70 mm | §5.6 | audit-guessed — tbd A14 |
| `footprint-pitch` | 100 mm | §5.3 | audit-guessed — tbd A5 |
| `holder-height` | 70 mm | §4 | audit-guessed — tbd |
| `tool-point-height` | 50 mm | §5.1 | audit-guessed — tbd A6 |
| `swivel-face-dia` | Ø160 mm | §5.8 | audit-guessed — tbd |
| `swivel-pivot-dia` | Ø40 mm | §5.8 | audit-guessed — tbd |
| `tilt-radial` | 0 deg | §5.8 | audit-guessed — tbd A9, A10 |
| `tilt-axial` | 90 deg | §5.8 | audit-guessed — tbd A9, A10 |
| `carrier-bolt-pcd` | Ø140 mm | §5.8 | audit-guessed — tbd |
| `carrier-bolt-count` | 6 off | — | audit-guessed — tbd |
| `receiver-register-dia` | Ø80 mm | §5.9 | audit-guessed — tbd A7 |
| `receiver-face-dia` | Ø120 mm | §5.9 | audit-guessed — tbd |
| `retention-pcd` | Ø124 mm | §5.9 | audit-guessed — tbd |
| `retention-bolt-count` | 4 off | — | audit-guessed — tbd |
| `orient-pin-dia` | Ø8 mm | §5.9 | audit-guessed — tbd |
| `large-wheel` | Ø100 mm | §6.2.2 | brief-stated "approximately" — tbd |
| `small-wheel` | Ø10 mm | §6.2.2 | brief-stated "approximately" — tbd |
| `er25-shank` | Ø16 mm | §6.1.1 | brief-stated |
| `motor-pulley-pcd` | Ø50 mm | §5.9.4 | audit-guessed — tbd |
| `qsm-input-pulley` | Ø100 mm | §5.9.4 | audit-guessed — tbd |
| `main-drive-pulley` | Ø80 mm | — | audit-guessed — tbd A11 |
| `main-motor-pulley` | Ø80 mm | — | audit-guessed — tbd A11 |
| 27 envelope `let`s (`main-drive-length` … `rear-cassette-height`) | the audit's envelopes | §3.2, §3.3, §5.8, §6 | audit-guessed — tbd (A11 for the main drive) |
| 26 layout `let`s (`way-top` 210, `spindle-axis-z` 360, `spindle-y` 100, `slide-z` 260, `table-z` 310, `table-top` 350, `fp1-x` 660, `fp2-x` 760, `fp-y` 105, … `off-machine-y` 900) | each instance's nominal place | layout | 21 derived from other `let`s, 5 audit-guessed — tbd (A5, A6, A9, A10, A11 where they decide it) |

Not lettable, being no length, angle or count the lexicon has a unit for: §6's ~1.5 kW and ~2.0–2.2 kW, §6.1.1's speeds and torques, §6.2's speed ranges and surface speeds. They are named in `brief.cad`'s header as out (standing ruling 4).

**Every A1–A14 has its `let`:**
- A1 `bed-length`
- A2 `bed-section`/`-width`/`-height`
- A3 `way-strip`, `spindle-centre-height`
- A4 `table-index`
- A5 `footprint-pitch`, `fp1-x`/`fp2-x`
- A6 the stack (`saddle-height` … `table-top`, `tool-point-height`)
- A7 `receiver-register-dia`
- A8 the four `d1-6-*`
- A9/A10 `tilt-radial`, `tilt-axial`, the carrier and cassette places
- A11 the main drive's envelope and pulleys
- A12 `flush-table-height`
- A13 `bed-plate`
- A14 the footprint, dowel and clamp figures

**Who reads them:**
- 14 skeleton files: the structure, the made assembly and 12 part files. Each reads its nominals, layouts, envelopes and the sketch figures a `let` can stand for.
- `saddle.cad`, `rear-carriage.cad`, `carrier-motor.cad` and `powered-carrier.cad` carry no figure of the brief's, so they bring nothing in.

**Every part's volume is unchanged by the change to `let`s** (each built before and after).

**Shown, then reverted:** `headstock-bolts-by` 120 → 140 mm moves **454 toolroom facts**: bed 62, headstock 50, made assembly 342. It does more than move them: the bed and the headstock **fail**, C0047 "centres on 160 × 140 … found 160 × 120". Their tapped holes are sketched at ±60 mm, half the `let`, written out because a `let` has no arithmetic; the interface's check catches the half left behind. Reverted: `brief.cad` is the committed one, and the corpus is back to 0 differ.

## The structure's mobility report (over envelopes)

`toolroom-lathe.cad`:
- builds `partial`;
- 17 instances, 1 grounded, 32 mates (all pending: tbds);
- **removed 80, mobility 16**;
- every freedom predicted from its mates' kinds; no instance placed by a mate.

| Instance | DoF | Freedoms | Brief |
|---|---|---|---|
| `bed-1` | 0 | grounded | §3.1 |
| `headstock-1` | 0 | — (face + bolts: fixed) | §3.1 |
| `spindle-1` | 1 | about the axis | §3.1 the spindle's turn |
| `main-drive-1` | 0 | — (face + bolts) | — |
| `saddle-1` | 1 | along the line the faces meet in | §3.2 **Z1** |
| `cross-slide-1` | 1 | along the line the faces meet in | §3.2 **X** |
| `table-1` | 1 | about the axis | §3.2, §5.8 the rotary table (S3c: not yet lockable) |
| `radford-1` | 1 | about the axis | S3: the round dowel only, the relieved one waits T7.1 |
| `huron-base-1` | 1 | about the axis | S3: as above |
| `common-1` | 0 | — (face + clamps) | §5.8 direct-mount (an alternative, S5) |
| `huron-output-1` | 1 | about the axis | §5.8 **the tilt** (free; locked waits T7.2) |
| `carrier-1` | 0 | — (face + bolt circle) | §5.8, §5.9.4 |
| `qsm-1` | 1 | about the axis | S3b: register + face; orientation waits T7.1 |
| `large-wheel-1` | 1 | about the axis | S3b; and an alternative to `qsm-1` (S5) |
| `rear-carriage-1` | 1 | along the line the faces meet in | §3.3 **Z2** |
| `rear-cassette-1` | 0 | — (face + clamps) | §3.3 |
| `small-tool-1` | 6 | free, unmated (set aside) | §6.2.2 (an alternative, S5) |

The freedoms are named by the joint alone ("the line the faces meet in", "the axis"). A tbd's interfaces have no geometry, so no frame axis can be read: Z1 and X are told apart by their instances, not their names (OQ2).

**Interference over the envelopes, at the nominal places:** 136 pairs, 115 clear by bounds, **4 interfering**:
- `headstock-1`/`spindle-1`: the spindle through the headstock's box (an envelope has no bore);
- `huron-base-1`/`common-1` and `qsm-1`/`large-wheel-1`: the alternatives in one place (S5, `variant`);
- `huron-output-1`/`carrier-1`: the layout guesses A9/A10.

**Outline** (`cad-mcp outline`, the taxonomy to depth 3): 176 nodes in all, 92 to depth 3. That is the design; its 17 instances, each holding its tbd part; 32 mates; the drawing (2 sheets, 1 view group of 3 views, 16 balloons, the bom and its table). Each instance carries its nominal place, for example:
- `spindle-1 at=-50,100,360 axis=0,1,0 angle=90`
- `saddle-1 at=600,0,210`
- `rear-cassette-1 at=960,-110,260`

## Files

- **Code:**
  - `crates/cad-vocab/src/pack/interface.rs` (S1);
  - `crates/cad-vocab/src/problem.rs` (NotForTbd retired);
  - `crates/cad-board/src/solve.rs`, `board.rs` (S2);
  - `crates/cad-vocab/src/pack/library.rs`, `check.rs`, `lexicon.rs`, `pack.rs` (`let`);
  - `crates/cad-engine/examples/conformance.rs` (corpora);
  - `scripts/impact.py`, `scripts/conformance.sh`;
  - `crates/cad-engine/tests/impact.toml` (regenerated).
- **Tests:**
  - new: `cad-vocab/tests/tbd_layouts.rs`, `tbd_ledger.rs`, `lets.rs`; `cad-engine/tests/toolroom.rs`;
  - restated: `cad-vocab/tests/mates.rs`, `threads.rs`; `cad-engine/tests/holes.rs`, `sub_assemblies.rs`.
- **Baselines:**
  - `public-api/cad-vocab.txt`: `NamedWhy::NotForTbd` removed; surface down by one, budget unchanged;
  - `conformance/1.1.4.toolroom.facts`, new, 2,977 facts.
- **The toolroom directory:**
  - new: `brief.cad`, `PROPOSED-let.dsl`, `ga-envelopes.svg`, `ga-envelopes.pdf`;
  - changed: `toolroom-lathe.cad`, `toolroom-lathe-made.cad` and 12 part files.
- **Receipt:** this file.
- **Not touched:** no owner file (`docs/eop/*`, `AGENTS.md`, the `.dsl` packs) and no T6 `.cad` file.

## Tests

- **check-step, green after every step:**
  - 0a 367 s
  - 0b 81 s
  - 1 97 s
  - 2 5 s
  - 3 91 s
  - 4 7 s
- **Conformance:**
  - T6: 48 examples, 0 facts differ.
  - Toolroom: 19 examples. Recorded 2,973 facts at step 3; 10 moved at step 4 and were re-recorded, for 2,977.
  - `scripts/conformance.sh --record` at the end rewrote both files byte-identical (T6 5,417 facts; toolroom 2,977).
- **check-item:** once, at `0651c82`: **green, 83 s**, 9 stages, 0 failed. The kernel results came from the content-hash cache: no kernel-backed input changed since the step gates built them.

| Stage | Time |
|---|---|
| impact map | 0 s |
| check-all (debug and release suites) | 60 s |
| conformance (t6 48 examples, 0 differ; toolroom 19 examples, 0 differ) | 17 s |
| demos | 2 s |
| substrate-map `--check` | 1 s |
| euler-catalogue `--check` | 1 s |
| lexicon-appendix `--check` | 2 s |
| owner-text | 0 s |
| register-test | 0 s |
| **total** | **83 s** |

## Exit facts of standing ruling 5, as they stand after this item

1. **Packs.** `git diff 15bb723 -- 'crates/cad-vocab/src/pack/*.dsl'` is one line: the owner's comment in `interface.dsl` (`7c3cafc`). There is no new word yet (`let` waits on the owner's edit), no new slot, and no signature or meaning changed. The checker change S1 widens what the existing `:optional` slots of `expose` already list.
2. **No T6 `.cad` file edited for a word.** `git diff --stat 15bb723 -- examples/*.cad` is empty.
3. **T6 facts moved only where named.** `conformance/1.1.4.facts` is unchanged since `15bb723` (no commit touches it), and the T6 corpus compares 48 examples, 0 differ. S2 was ruled to move `headstock-parts.cad`'s dof facts and moves none; it moves test figures only, listed above.

## Deviations (with reasons)

1. **The changed-`let` demonstration ran at step 3, not step 1.** The conformance diff that lists moved facts needs the toolroom corpus, which arrives at step 3.
2. **The `let`s are renamed with a measure suffix** (`spindle-bearing-dia`, `motor-pulley-pcd`, `carrier-bolt-count`; `centre-height` → `spindle-centre-height`). Their plain names are the skeleton's own interface and feature names (`:as spindle-bearing`, `:as dowel`, `:as centre-height`). A `let` must not re-bind a label, so the collision is refused (C0019) rather than resolved.
3. **A file that is wholly a library checks as a library.** Without it, `brief.cad` built in the corpus would be refused as a design that writes `let`. A `let` beside a design's own lines is still refused.
4. **`rear-cassette-y` moved from 40 to −110 mm (a guess, tbd).** Inside its carriage's envelope the cassette has no edge to balloon (C0078). This is one of the toolroom facts step 4 moved.
5. **Two refusal messages reworded**, the old phrase kept: the library's now names `let` beside definitions. NotForTbd is retired with the rule it stated.
6. **Step 3 was committed with step 4's two `.cad` edits stashed**, so each commit's tree is the one its check-step and facts were taken on.

## Findings (a finding does not change the plan)

1. **A `let` has no arithmetic**, so a figure's half, sum or offset is a second figure: 21 `;; derived` `let`s and sketch coordinates such as the bed's ±60 mm. The checks catch one left behind (shown above: C0047 on both files), but the lexicon cannot say "half of". This is a T7.1 question if the owner wants one.
2. **A tbd's interface layouts are not among the recorded conformance facts.** A `let` read only by tbds moves no fact of the structure's: the 140 mm change left `toolroom-lathe` at 0 differ while its two tbd layouts moved together.
3. **The GA's balloons crowd each other and the views** (`ga-envelopes.svg`). This is the ruled Law 8 row ("balloons that touch or overlap a view: not checked; the toolroom lathe's sheets are its red"), and this sheet is its red.
4. **The demos stage's `--only <name>` now also matches a toolroom example of the same name** (check-item: "toolroom: 1 examples, 0 facts differ" beside a T6 demo). Harmless, but the demos are the T6 corpus's: `--only` should take `--corpus t6` (OQ5).
5. **The impact map keyed examples by file name**, so the toolroom's `bed.cad` reached T6's bed tests. Fixed in step 3 (paths under `examples/`, pulls resolved beside the file). The T6 map is otherwise unchanged; it gains only `cad-engine/toolroom`.

## Open questions (each with a recommendation)

1. **The owner's `let` edit and Appendix F:** **make it** as written above. Until then the lexicon is 80, `brief.cad` is read through the library machinery, and `vocabulary` does not serve `let`.
2. **Freedoms over envelopes are named by joint, not frame axis** ("along the line the faces meet in"): **accept for T7.0**. Z1, X and Z2 are told apart by instance. Naming them by axis needs the tbd's interface geometry: an envelope face, whose place in the envelope a tbd does not declare.
3. **Arithmetic on `let`s:** **no word now**. Keep `;; derived` `let`s, and let the checks (C0047, C0068) catch a half left behind, until a part shows the cost is real.
4. **A1–A14:** the owner's, for the brief's revision record. A4, A5 and A6 before T7.2 (ruling 11). Each is a `let` marked `;; tbd A<n>` in `brief.cad`, so a ruling is a one-line change whose conformance diff lists what it moves.

5. **`--only` across corpora:** **pass `--corpus t6` from the demos stage** (one flag in `scripts/check-item.sh`'s demos script), in the next item that touches the gate.

## R/T

open questions raised 5 · halt no · A.12 bumps 0 · Appendix B checks added 0.

## Cleanup

- No Postgres touched.
- `target/` kept: `df -h ~` shows about 590 GB free, so no `cargo clean` is due.
- Removed my scratch directories `/tmp/cad023` (the audit's driver and JSON, kept until cad-core-023 was ruled) and `/tmp/cad024` (this item's logs and copies), 1.6 MB together.
- Removed the step-gate logs `/tmp/cad024-step*.log`.
- No worktree was made.
