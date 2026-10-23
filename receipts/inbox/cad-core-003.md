## ID

cad-core-003 · branch `main` · HEAD `905356b` (and this receipt's commit) · pushed: no.

- **Parent:** EOP-DISPATCH-CAD-T4, item **T4.3** (solid ops and derived vocabulary). It carries the rulings on cad-core-002: 2, 5, 6 and 7 (`82b9f32`).
- **Commits:** one per step, on `82b9f32`:

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `f8cf1a2` | carried rulings: cuts judged against a turned solid's half-section; a groove's tool faces; `floor-of`; `union`; shoulder-on-face planar |
  | 2 | `df3f24f` | solid ops: `blank`, `fuse`, `cut`, `common` |
  | 3 | `bddabc0` | word definitions |
  | 4 | `cb52d01` | the shop library |
  | 5 | `2f62239` | import and adoption |
  | 6, fix | `5130465` | a design with nothing to build is not sent to the kernel (found by conformance) |
  | 6, fix | `905356b` | the dovetail's flanks, for the kernel's solver (found by conformance) |
  | 6 | this commit | conformance re-recorded; this receipt |

- **Owner commits during the session:** none after `82b9f32`. I checked before each step (rule 12).
- **Halt:** none.
- **check-item:** passed at `905356b` as one invocation of `scripts/check-item.sh`. The numbers are in Tests.

## Done

- **Step 1, the carried rulings.**
  - **Ruling 5:** the board judges a cut into a solid of revolution against its half-section. A groove is the section less the groove's box, turned. A cut square to the axis is judged by the faces its band of radii enters and leaves. A keyway from the side must go into one cylinder, clear of its ends and of the seam.
  - **The spindle's NeedsRehearsal: 5 before, 1 after.** Before (cad-core-002): `relieved`, `keyed`, `bolted` and `slotted` were `BooleanWithBase`, and `drive-slots` was `Transform`. After: the four are predicted and agree with the kernel. Only `drive-slots`, the pattern of the slots, is left.
  - **Ruling 2:** the kernel reports a groove's tool shape face by face (`AddSubShape`), so a groove's faces get provenance by equality. A pocket's walls already named their elements, so a pocket already had equality; the groove was the only subset case.
  - **Ruling 6:** `floor-of ( cut -- faces )`, by history (a cap of the cut's own sketch) and by geometry (the plane at the cut's depth), the two agreeing. A cut proved through has no floor, and the word is refused there.
  - **Ruling 7:** `a b union ( faces faces -- faces )`. Two coplanar feet are exposed as one face interface and mated. The mate table pairs shoulder with face as planar, so the spindle exposes `seat-1` once.
- **Step 2, solid ops** (Part, outside any history).
  - `fuse`, `cut` and `common ( solid solid -- solid ) :as` are lowered to `Part::MultiFuse`, `Part::Cut` and `Part::MultiCommon` on the two bodies' tips. The history goes on in a body of its own whose `BaseFeature` is the result.
  - `blank` raises a solid on nothing, in a body of its own: what the second operand is made with.
  - Faces kept from a parent keep the parent's names: a reference to the housing's bottom carries on past two booleans. The faces kept of the tool are `a b between`.
  - Validity is read back against the solid count the board predicts.
  - The solid-op delta table is under Tests.
- **Step 3, word definitions:** `: name ( sig ) gloss "…" example "…" body ;`, in the design's own pack.
  - The signature is checked against the body's effect. A mismatch is C0012, naming both effects.
  - The body now runs on the declared inputs, so a word whose body opens a sketch can take a face (`sketch`'s other input set).
  - Gloss and example are mandatory: C0011, and a comment is not a gloss. A body past seven words is a warning, W0003.
  - No choice point and no nesting inside a definition (as before). There are no shuffling words to refuse.
  - A use is one outline node: the `:as` name, of the definition's word, its expansion beneath it. The text shows it shut (`left  slab  predicted  [1 inside]`) until it is asked for; the JSON marks it `"collapsed":true`. It is settled with what it holds.
  - `vocabulary` serves a file's definitions under the file's name: `Report::vocabulary`, and the MCP tool's new `path`.
- **Step 4, the shop library.**
  - `library "shop.cad"` brings a file of definitions into scope by their names from where it is written. The file is read beside the design and content-hashed (`Report::libraries`). It holds definitions only, and a word already in scope is refused (C0082).
  - `examples/shop.cad` defines `bearing-seat`, `counterbore`, `t-slot` and `dovetail`, each with gloss and example, and each factored to seven words or fewer.
  - Two projects use them:
    - `examples/fixture-plate.cad` (T-slot, dovetail, four counterbores): the kernel's volume is the words' to 1e-3 mm³.
    - `examples/spindle-housing-shop.cad` (bearing seat, two counterbores): the same.
  - A changed definition invalidates its dependents by content hash. With the counterbore's head 7 deep instead of 6.5, the library's hash changes, and so does every step a counterbore made, and nothing else. The twelve that changed: each bolt's `head.recess`, `shank.hole` and `shank.shank.shank` (its sketch). The plate, the T-slot's two cuts and the dovetail's are unchanged.
  - The read-aloud test is under Tests.
- **Step 5, import** (V&S Selection, adoption).
  - `import "<file>.step" :as <name>` is a solid read from a file with no history: a body of its own. It is lowered as transport: `Part::Feature` with `Shape = Part.read(path)`, the content's hash in a comment. Appendix A has the row; the substrate pin is an addition only.
  - Facts: the kernel's envelope, volume, topology counts and validity. The turned cap reads V6 E9 F6 L9 S1 G1, its bore the genus.
  - Faces are named only at adoption, by the geometric selectors. `faces-of` an import is every face; `cylinders` and `planes` filter by kind; `Ø… of-diameter` by size; with `largest`, `smallest`, `nearest` and `from`. `adopt :as od` names what they found, in the import's scope (`cap.od`).
  - Interfaces are exposed on the names (od, id, front). A dowel hole is sketched on the adopted front and cut 4 deep. The cap's spigot is mated in the housing's bore. The mate reads `cap-in-bore journal-in-bore solved`, its fit `open at Ø40 H7/no class: the journal's class is not given`.
  - The file is content-hashed. A changed file runs every adoption selector again and reports each name. **The Lost report**, for a cap re-exported with a Ø80 flange:

    ```
    cap.od Resolved
    cap.id Resolved
    cap.front Resolved
    cap.flange Lost
    ```

    `cap.flange` was adopted as `Ø70 mm of-diameter`, and no Ø70 face is left. It is reported Lost, never bound to the Ø80 rim. The liveness ledger counts it (lost 1).
  - The fixture is ours: `examples/spigot-cap.cad` exported by the `export` word, and again with the larger flange.
- **Step 6.** check-item; conformance re-recorded (what moved is under Tests); Appendices A and B regenerated and current.

## Files

- **Board:**
  - `crates/cad-board/src/`: `section.rs`, `expansion.rs`, `adopt.rs` (new); `board.rs`, `select.rs`, `table.rs`, `outline.rs`, `kinds.rs`, `delta.rs`, `topology.rs`, `footprint.rs`, `mate.rs`, `interface.rs`, `frame.rs`, `drawing.rs`, `lib.rs`.
  - `crates/board-core/src/outline.rs`: collapsed and scoped entries.
  - `crates/cad-board/examples/euler_catalogue.rs`.
- **Vocabulary:**
  - `crates/cad-vocab/src/`: `check.rs`, `lexicon.rs`, `pack.rs`, `problem.rs`, `program.rs`.
  - `crates/cad-vocab/src/pack/`: `boolean.rs`, `library.rs`/`.dsl`, `import.rs` (new); `feature.rs`/`.dsl`, `reference.rs`/`.dsl`, `sketch.rs`, `drawing.rs`.
  - `crates/cad-vocab/tests/`: `plate.rs`, `choices.rs`, `walk/mod.rs`.
- **Lowering:** `crates/cad-lower/src/model.rs`, `lower.rs`, `lib.rs`; `crates/cad-lower/tests/lower.rs`.
- **FreeCAD:**
  - `crates/cad-freecad/src/`: `emit.rs`, `topology.rs`, `substrate.rs`.
  - `crates/cad-freecad/tests/`: `emit.rs`, `properties.rs`, `roundtrip.rs`, `golden/plate.py`.
- **Engine:**
  - `crates/cad-engine/src/`: `library.rs` (new); `build.rs`, `assembly.rs`, `rehearse.rs`, `lib.rs`.
  - `crates/cad-engine/tests/`: `lathe.rs`, `floor.rs`, `solid_ops.rs`, `definitions.rs`, `library.rs`, `import.rs` (new); `composite.rs` (the union seat), `gate.rs`, `pair.rs`, `turned.rs`, `footprints.rs`.
- **MCP:** `crates/cad-mcp/src/server.rs`, `crates/cad-mcp/tests/stdio.rs`; `docs/zed-context-server.md` (the `vocabulary` row).
- **Examples:** `shop.cad`, `fixture-plate.cad`, `spindle-housing-shop.cad`, `spigot-cap.cad`, `spigot-cap.step`, `spigot-cap-import.cad` (all new); `spindle.cad`, `spindle-in-shell.cad` (step 1).
- **Records:**
  - `conformance/1.1.4.facts` (re-recorded);
  - `substrate/1.1.4.json` (`PartDesign::Body.BaseFeature`, `Part::MultiFuse`, `Part::Cut`, `Part::MultiCommon` and `Part::Feature` pinned: additions only);
  - the V&S Appendices A and B, regenerated by their scripts;
  - `public-api/*`.

## Tests

- **check-item at `905356b`:** green.
  - The full suite in debug and release: 1430 passed, 0 failed, 20 ignored (715 in each; the ignored are the volume runs and the GUI tests, as before).
  - Conformance: 22 examples, 0 facts differ.
  - Appendices A and B current.
- **check-step:** green on each step commit and on both fixes.
- **New tests:**
  - `lathe.rs`, `floor.rs` (step 1);
  - `solid_ops.rs` (step 2);
  - `definitions.rs`, and the board-core outline test for collapsed and scoped entries (step 3);
  - `library.rs` (step 4);
  - `import.rs` (step 5);
  - the MCP `vocabulary` path test.
- **Conformance re-recorded** (`conformance/1.1.4.facts`). What moved against the baseline recorded at cad-core-002:
  - **spindle:** `relieved`, `keyed`, `bolted` and `slotted` went from settled to predicted, with the same counts. Their four `needs-rehearsal` lines are gone; NeedsRehearsal fell 5 → 1. `interface.seat-1-face` is gone, so Resolved fell 36 → 34. All of this is step 1.
  - **spindle-in-shell:** NeedsRehearsal 5 → 1, Resolved 44 → 42, from the same causes.
  - **New examples:** fixture-plate (126 facts), spindle-housing-shop (67), spigot-cap (20), spigot-cap-import (31), shop (3: built, nothing run).
  - No other example moved.
- **Ratchet:** `board-core 167/167  cad-board 303/303  cad-engine 46/46  cad-freecad 17/17  cad-lower 7/7  cad-mcp 12/12  cad-vocab 77/77`.
- **Budgets raised, with reasons:**
  - **board-core 165 → 167:** `Entry::collapsed` and `Entry::scoped`.
  - **cad-board 297 → 303:**
    - `Board::body_tips` and `Board::operands` (step 2);
    - `Board::mark` and `Board::expanded` (step 3);
    - `Adopted::new` and `Board::import_of` (step 5).
  - **cad-lower 6 → 7:** `finished_body`.
  - **cad-vocab 69 → 77:**
    - `FeatureItem::blank` and `FeatureItem::operands`;
    - `Report::vocabulary`;
    - `Lexicon::add_library` and `Report::libraries`;
    - `Lexicon::add_import`, `Report::imports` and `FeatureItem::import`.

**The spindle's NeedsRehearsal:** 5 before (`relieved`, `keyed`, `bolted` and `slotted` as `BooleanWithBase`; `drive-slots` as `Transform`), 1 after (`drive-slots`). The pattern's copies are turned off the world's axes, and a footprint holds outlines along the world's axes only.

**The solid-op delta table** (Appendix B; A the base, B the tool, each the last made of its body, judged from their pads' prisms):

| Operation | How they lie | Delta | Verified |
| --- | --- | --- | --- |
| fuse | apart | A + B, two solids (read back as two) | 1.1.4: the housing and a block apart, (16,24,12,12,S2) |
| fuse | one strictly inside the other | the outer's own | not verified |
| common | B strictly inside A | B's own | 1.1.4: (8,12,6,6) |
| cut | B strictly inside A | B's counts added, a second shell (a void) | 1.1.4: (16,24,12,12,S2), one solid |
| cut | apart | 0 | not verified |
| cut | B a prism through A's first pad | the through cut of B's profile: (+2,+3,+1,+3,0,+1) for a circle | 1.1.4: the dowel through the bossed housing, (12,18,9,12,G1) |
| cut | B a prism into A's first pad from one face | the blind cut of B's profile | not verified (the blind pocket's row) |
| fuse / cut / common | meeting any other way (the boss on the housing's top) | NeedsRehearsal(BooleanWithBase); the kernel settled (10,15,8,9) | 1.1.4 |
| cut, B holding A; common, apart | nothing would be left | refused at check (C0081) | |
| import | any | gap `Imported`: the kernel reads the counts | 1.1.4: the turned cap (6,9,6,9,S1,G1) |

**The four shop words, read aloud** (rule 11):

| Word | Read to a machinist | Verdict |
| --- | --- | --- |
| `bearing-seat` | "housing top, bearing seat" | the drawing office's own term for a bore a bearing is pressed into: passes |
| `counterbore` | "head one, counterbore" | the shop's verb and noun for a stepped hole that lets a screw head in: passes |
| `t-slot` | "plate top, T-slot" | a fixture plate's slot, named by its section: passes |
| `dovetail` | "plate right end, dovetail" | a slide's slot, named by its section: passes |

- The helpers read as steps a machinist would name: `seat-circle`; `head-recess`, `shank-circle`, `shank-hole`; `throat-outline`, `throat`, `undercut-outline`, `undercut`; `dovetail-flanks`, `dovetail-outline`.
- Every body is seven words or fewer, and `shop.cad` checks clean on its own.

**Rule 14 clusters, each module's names in `api`:**

- **board-core (38):** outline 8, schema 8, resolution 6, handle 5, table 4, moves 2, oracle 2, order 2, hash 1.
- **cad-board (195):** drawing 32, board 18, kinds 16, assembly 15, the re-export of board-core 11, select 11, topology 11, delta 9, interface 7, plate 7, balloon 6, dof 6, mate 6, reference 6, ledger 5, choice 4, frame 4, table 4, bom 3, element 3, expansion 3, adopt 2, datum 2, footprint 2, solve 2.
- **cad-engine (40):** outcome 28, build 5, kernel 3, deliver 2, assembly 1, candidates 1.
- **cad-freecad (21):** run 6, topology 6, picture 3, counts 2, substrate 2, emit 1, worker 1.
- **cad-lower (47):** model 33, assembly 9, lower 5.
- **cad-mcp (1):** server 1.
- **cad-vocab (46):** check 17, program 8, reader 5, geom 4, lexicon 4, problem 4, types 4.

Review lines, for modules past 12:
- **cad-board `drawing` (32):** unchanged; layer 9. Split at T4 exit with the api grouping.
- **cad-board `board` (18, was 16):** `SolidOp` and `Meeting`, a boolean's operation and how its two solids lie, are the board's facts. Split `Word` and its verdicts out at T4 exit, as before.
- **cad-board `kinds` (16):** unchanged; closed kinds enums, plain records.
- **cad-board `assembly` (15):** unchanged.
- **cad-engine `outcome` (28):** unchanged; `*Facts` records.
- **cad-lower `model` (33, was 31):** `BooleanOp` and `BodyStart`, the document model, plain records by rule 14.
- **cad-vocab `check` (17):** unchanged.

Crates past 40 names: cad-board 195, cad-lower 47, cad-vocab 46. cad-engine is at 40. Grouping `api` by layer is still the T4 exit item. The two new cad-board modules, `expansion` (3) and `adopt` (2), are the narrow seams for definitions' uses and for adoption.

## Deviations (with reasons)

1. **The keyway on the plane touching the cylinder is its own row (+10,+14,+5,+6,0,0).** The kernel leaves a vertex where the line of contact meets each end wall's arc. A keyway sketched clear of the cylinder is (+8,+12,+5,+6,0,0).
2. **A cap's origin is read through refine, from the history's nearest step.** Refine renames a feature's own faces, and the tags stay in the history it passes through. A cap the cut modified where it meets the solid's edge keeps its cap's origin (step 4: the T-slot's throat runs from edge to edge).
3. **A face is carried to a later shape by surface and box, not by surface alone.** Coplanar caps of two pads share a surface.
4. **The pattern of the spindle's slots stays NeedsRehearsal(Transform).** Its copies are rotated off the world's axes, and a footprint holds axis-aligned outlines only.
5. **`blank ( sketch length -- solid ) :as` is a new base word, with no syntax ruling behind it.** A boolean needs two solids in two bodies, and a pad always goes onto the body's tip. `blank` is a pad on nothing, starting a body of its own.
6. **A boolean's history goes on in a continuation body whose `BaseFeature` is the op.** PartDesign features cannot follow a Part op in the same body.
7. **A fuse of two solids apart is read back as two solids,** and validity is held to the count the board predicts, not to one.
8. **What would leave nothing is refused at check (C0081),** rather than predicted as an empty result. That covers a cut whose tool holds the base, a common of two solids apart, an operand that is not its body's last, and a solid with itself.
9. **`between` takes a second input set: two solids,** giving the faces their boolean kept of the tool. This is the V&S provenance table's `between a b` for booleans.
10. **`FaceInfo.from` is the board label of the first object a face's history names:** how a face kept from a parent is told from one the tool gave.
11. **Test names that are now base words were renamed** (`blank` to `outline-40`, `cut` to `notch` and `holed`). The new words reserve them.
12. **The definition header is `gloss "…" example "…"`, as the prompt writes it,** and the comment form (`\ gloss`, `\ example:`) is now refused as no gloss. Only tests used the comment form. The long-definition warning is W0003, not C0014.
13. **A definition's body is checked on its declared inputs, not inferred from an empty stack.** Before, a body beginning `sketch` inferred `( plane -- sketch )` and could not be declared `( faces -- sketch )`. Inputs the body reaches below them are still inferred and reported (C0012).
14. **While inferring, a sketch drawn with pen words is not refused as empty.** Inference does not place a turned line's pen; the expansion is checked in full where it is used.
15. **A use of a definition is a board node (`Expansion`).** It holds what its expansion made that nothing else holds, by the `contains` edge the schema already declared for nesting. A node is named where it was made (`Entry::scoped`, from its board's root), so a profile made in the design and padded inside a use keeps its own path, and a grafted part's tree its instance's. Without this, a definition's names (`left.b`) held the qualifying dot, and the outline printer refused every design that called one.
16. **`library` is in a pack of its own (`library`), not one of the board's layers.** It makes nothing on the board. Rule 16 packs by board layer; see Open questions.
17. **What a library definition's body raises is reported at the call,** since its tokens are in another file. A library's own warnings are not repeated in the design; checking `shop.cad` alone shows them.
18. **The shop words act at the face's centre (the frame's origin) or take the sketch that places them.**
    - `counterbore ( sketch -- solid )` takes the head's circle drawn where the screw goes. A word cannot take a point and a face without shuffling: `sketch` must be on top of the stack.
    - `dovetail` is tied to a face whose v is up (a front or right face, by the frame rule `v = n × u`) and to a 20 mm plate. Its gloss says so.
19. **The fixture plate's counterbores are sketched on the plane of its top (`xy … :at 20 mm`), not on `plate top-of`.** The T-slot divides the top in two, and `plate top-of` is then rightly Ambiguous.
20. **"The housing" is a new example, `examples/spindle-housing-shop.cad`,** so the conformance suite's housing is unchanged.
21. **`floor-of`'s geometry keeps only the faces inside the cut's outlines.** A second counterbore's floor at the same depth, beside it, was found too, which made the reference Ambiguous.
22. **The import's fixture is a turned spigot cap (`examples/spigot-cap.cad`), not `examples/bearing-cap.cad`.** The bearing cap is a plate with no OD and no flange to adopt. The STEP files are ours, written by the `export` word. `examples/spigot-cap.step` is committed (the STEP header's timestamp makes a re-export differ byte for byte); regenerate it by building `spigot-cap.cad` with `cap export :as step`.
23. **Adoption is spelled `<selectors> adopt :as <name>`, scoped in the import (`cap.od`).** The selectors added are `cylinders`, `planes` and `Ø… of-diameter`; the prompt's "by kind and size" are these. `of-diameter` holds its diameter in micrometres, so the expression stays comparable.
24. **An import reduces to no reaction.** The kinds test now says every feature made reduces to one, and an import to none.
25. **A Lost adopted name that nothing consumes does not fail the build.** It is reported Lost (the outline, the liveness ledger), never rebound. An interface on it would be Lost and refused (C0050).
26. **The dowel hole is 4 deep.** At 8 it went through the 6 mm flange.
27. **Fixed in the engine on the way:**
    - An assembly now links a part's finished body (`finished_body`): an import's or a boolean's continuation body, where it had linked `Part`, which is empty then. This was latent since step 2.
    - A round that ran the whole history takes the shapes when an interface still waits on them, since every reference may have resolved before the history ended (an import's adopted faces).
    - A design with nothing to build (a library alone) is not sent to the kernel.
28. **The dovetail's flanks rise 8 over 4, not 9 over 4.** FreeCAD 1.1.4's sketch solver returns the corner (12, 2) as 2.0 in some processes and 1.9999999999999998 in others, for the same script. I probed it alone: 6 processes gave two answers at 9 over 4 and at 10 over 4, and one answer at 8 over 4. Conformance found it as BREP bytes differing between a record and a compare. This is a substrate finding (Law 13), avoided rather than absorbed.

## Open questions

1. **Rule 16:** may the lexicon have a pack that is not a board layer (`library`), or should `library` sit in an existing pack?
2. **`export` and `render` build from source with parts, libraries and imports read relative to the working directory, not the design's file.** It was pre-existing for parts. Should they take the design's path?
3. **Should a Lost adopted name fail the build,** as a Lost interface does, or stay reported only?
4. **Should a library's own warnings (W0003) be shown at the design that brings it in?**
5. **The sketch solver's run-to-run noise:** report it upstream? Should conformance compare BREP numbers to a tolerance rather than byte for byte?
6. **Import of other formats** (IGES, BREP) and a STEP with several solids: not done. T4.3 names STEP only.

## R/T

Open questions raised 6 · halt no · A.12 bumps 0 · Appendix B rows added 20 (step 1: 2 groove, 6 square-to-axis and keyway, the revolve-gap row restated, the slots' pattern; step 2: 7 solid-op rows, the meeting gap and the refusal; step 5: the import), and kinds rows for Boolean and Import · Appendix A recipe rows 4 new (`Part::MultiFuse`, `Part::Cut`, `Part::MultiCommon`, `Part::Feature`) and `PartDesign::Body.BaseFeature` · substrate findings 1 (the sketch solver's noise).
