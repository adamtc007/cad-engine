## ID

cad-core-010 · branch `main` · HEAD `7db9148` (and this receipt's commit) · pushed: no · signed: no · tagged: no.

- **Parent:** EOP-DISPATCH-CAD-T5 v0.1, the **T5.2** row (`cad-inspect`). It answers:
  - the row itself: the kernel-neutral STEP reader, held to FreeCAD, red then green on hand-made fixtures;
  - the carry-overs from cad-core-009, rulings 1 and 2 (an assembly's parts carry their step records; REG-B1 on the kernel's shape);
  - V&S "Snapshot and intent": the STEP read as a second realised-tier fact source behind the Oracle.
- **Commits:** one per step on `30afbd6`, each `&&`-gated on `scripts/check-step.sh`. None amended.

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `17b8fa0` | carry-overs: `Outcome::part_features` and `part_features` in the build answer, read by the register's pattern (c); REG-B1 judged on the kernel's shape for edges named any way |
  | 2 | `97eb9eb` | `cad-inspect`: Part 21 parser, B-rep, counts and genus, face kinds and parameters, exact box, exact volume or "unmeasured", identity by content hash; four hand-made fixtures |
  | 3 | `ec09703` | every example's exported STEP read by `cad-inspect`, a conformance fact per reading with its agreement; facts re-recorded (160 new, none changed) |
  | 4 | `7db9148` | `Stepped`, an Oracle whose facts are the STEP's; `build_file_from_step`; the plate (and the fixture plate) built both ways agree |
  | — | this commit | this receipt |

- **Owner commits during the session:** none after `30afbd6`. Nothing staged by the owner; checked before each commit.
- **Halt:** none. The lexicon stays at 80 words; no word was added or changed (deviation 1 for the packs' diff).

## Done

1. **Carry-overs (cad-core-009 rulings 1, 2).**
   - **An assembly's parts carry their step records.** `Outcome::part_features()` holds each part's own steps with their `StepRecord`, under the names of the parts that hold it (`headstock.housing` for a sub-assembly's part), a part file's once. The MCP build answer serves them as `part_features` (`part`, `feature`, `source`, `record`).
   - The register reads them: `part_records` walks the outline's instances and parts and keys each part step's record by its outline path, so pattern (c) classes a part's units as it classes a design's.
   - **v0.4's "not proposed as `?`" count falls 22 → 0** on one corpus (all 27 examples collected afresh at `17b8fa0`'s code; the same corpus with `part_features` stripped is the baseline). Evidence not proposed 88 → 81; proposals 0 → 0; subtracted as ruled 7 → 7. The committed `EOP-REGISTER-CAD-001_v0.4.md` was not rewritten (deviation 2); its own count of `?` rows was 24 on its older corpus.
   - **REG-B1 on the kernel's shape.** Where the named form (`sides-of edges-of [horizontal]`) finds no wall, and the fillet's edges are resolved on the kernel's shape of the solid before it (the round after the one that shaped it), `dressed::wall_between` finds the narrowest face two of the edges bound from opposite sides: two parallel lines on a plane, or two coaxial circles on a cylinder; t is their distance across it. r/t ≥ 0.5 is C0085, the same code and problem, the wall named by its face (`the face Face6`, or `<step>'s face …` where the kernel names the step). Refused before the kernel is asked to round it.
2. **`cad-inspect`** (`crates/cad-inspect`, `pub mod api;`, `pub(crate)` everywhere else, one dependency: `blake3`, already the workspace's).
   - **Part 21** (`part21.rs`): header and data sections, simple and complex instances, every parameter kind (integer, real, string with `''`, enumeration, reference, `$`, `*`, list, typed), comments; errors by line.
   - **B-rep** (`brep.rs`): solids (`MANIFOLD_SOLID_BREP`, `BREP_WITH_VOIDS`), shells (closed, open, oriented), faces (`ADVANCED_FACE`, `FACE_SURFACE`, `ORIENTED_FACE`), bounds (`FACE_BOUND`, `FACE_OUTER_BOUND`; `EDGE_LOOP`, `VERTEX_LOOP`), `ORIENTED_EDGE`/`EDGE_CURVE`/`VERTEX_POINT`; curves `LINE`, `CIRCLE`, `ELLIPSE`, a `SURFACE_CURVE`'s or `SEAM_CURVE`'s 3D curve; surfaces `PLANE`, `CYLINDRICAL_SURFACE`, `CONICAL_SURFACE`, `SPHERICAL_SURFACE`, `TOROIDAL_SURFACE`; anything else kept by name as other. Units from the unit assignment (`SI_UNIT` with prefix, `CONVERSION_BASED_UNIT`), said in mm and radians.
   - **Counts:** V, E, F (each entity once), L (bounds), S, solids; genus by V − E + F − (L − F) = 2(S − G), the formula cad-freecad's `Counts::genus` uses.
   - **Face kinds** plane/cylinder/cone/torus/sphere/other with canonical parameters rounded to 1e-9 (plane: outward normal, offset; cylinder: axis to positive, the axis point nearest the origin, radius; cone: axis from apex, apex, half-angle; sphere: centre, radius; torus: axis, centre, major, minor).
   - **Box:** exact over the edges (ends, and each arc's axis extremes where the arc reaches them); `bulging` says when a sphere, torus or other face may pass its edges.
   - **Volume** by the divergence theorem, every face in closed form: a plane by its offset times ½∮(x × dx)·n (lines, circles, ellipses); a curved face by Green's theorem in its ISO 10303-42 parameters, ∮ L du with L = −∫ f dv. Lines of a cylinder or cone, meridians and seams add nothing; circles square to the axis and a plane's ellipse on a cylinder add sums of sines and cosines. `v` is counted from a cone's apex or the pole a sphere's face reaches; a torus's `v` is lifted round each loop. Anything else is `None` with `unmeasured` naming the face and why. Integrals are taken about the first vertex.
   - **Identity:** blake3 of the kind, the parameters and the face's vertices, all rounded to 1e-9: the same face numbered otherwise has the same identity.
   - `examples/inspect.rs`: one line per STEP file, for a hand run.
3. **Held to FreeCAD.** Every build already exports its body to STEP (`Import.export` in the emitted script, the existing path). `conformance_facts` now reads each with `cad-inspect`: a part's `Part.step` (`inspect.*`) and an assembly's made parts' (`inspect.<dir>.*`): counts, faces, volume, seams, and `agrees` (`yes`, or `no:` and what differs). Counts are held against the tip's reported counts, kinds against the tip's reported shape (parts), volume against the report's to its four places. **32 readings over the 27 examples, all `yes`; 0 unmeasured; 0 refused.** No Appendix A row and no defect found (one aside in deviation 6).
4. **Behind the Oracle.** `realise::Stepped` implements `Oracle<Cad, Board>`: the same run as `Kernelled`, its fact read from the STEP the run wrote, never the report. `Validity::RegenerationOnly`, since a STEP file carries no validity, which stays the kernel's. `build_file_from_step` builds so: a round ends at the first step the board cannot predict, so every such step is a round's tip and its facts a STEP's; a predicted step before the tip stands on the tip's agreeing. The board holds the facts the same way, so the ledgers, liveness among them, read either. The shapes references resolve on and the views are still the report's (deviation 4).

### Entity inventory

From the 37 STEP files the step 3 conformance run exported (every built example and every made part; FreeCAD 1.1.4, OCCT 7.8.1, schema `AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }`, AP214) and the committed `examples/spigot-cap.step` (the same set):

| Group | Entities (count over the 37) |
| --- | --- |
| Topology | `MANIFOLD_SOLID_BREP` 37, `CLOSED_SHELL` 37, `ADVANCED_FACE` 1145, `FACE_BOUND` 1676, `EDGE_LOOP` 1676, `ORIENTED_EDGE` 5160, `EDGE_CURVE` 2580, `VERTEX_POINT` 1716 |
| Curves | `LINE` 1912 (with `VECTOR` 1912), `CIRCLE` 660, `ELLIPSE` 8 (spindle-housing-choice: a chamfer's bevel across a fillet's round) |
| Surfaces | `PLANE` 813, `CYLINDRICAL_SURFACE` 324, `CONICAL_SURFACE` 8 |
| Placement | `CARTESIAN_POINT` 5478, `DIRECTION` 5612, `AXIS2_PLACEMENT_3D` 1850 |
| Context, units (complex instances, 4 a file) | `GEOMETRIC_REPRESENTATION_CONTEXT`+`GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT`+`GLOBAL_UNIT_ASSIGNED_CONTEXT`+`REPRESENTATION_CONTEXT`; `LENGTH_UNIT`+`NAMED_UNIT`+`SI_UNIT(.MILLI.,.METRE.)`; `NAMED_UNIT`+`PLANE_ANGLE_UNIT`+`SI_UNIT($,.RADIAN.)`; `NAMED_UNIT`+`SI_UNIT`+`SOLID_ANGLE_UNIT`; `UNCERTAINTY_MEASURE_WITH_UNIT` |
| Product structure (read for the header only, skipped) | `APPLICATION_CONTEXT`, `APPLICATION_PROTOCOL_DEFINITION`, `PRODUCT`, `PRODUCT_CONTEXT`, `PRODUCT_DEFINITION`, `PRODUCT_DEFINITION_FORMATION`, `PRODUCT_DEFINITION_CONTEXT`, `PRODUCT_DEFINITION_SHAPE`, `PRODUCT_RELATED_PRODUCT_CATEGORY`, `SHAPE_DEFINITION_REPRESENTATION`, `ADVANCED_BREP_SHAPE_REPRESENTATION` |

In no export: `FACE_OUTER_BOUND`, `VERTEX_LOOP`, `SURFACE_CURVE`, `SEAM_CURVE`, `PCURVE`, any B-spline, `SPHERICAL_SURFACE`, `TOROIDAL_SURFACE`, `BREP_WITH_VOIDS`, `ORIENTED_FACE`. Of those the reader handles, the fixtures exercise `FACE_OUTER_BOUND` and `TOROIDAL_SURFACE`. Spheres, vertex loops, voids, oriented faces and shells, surface and seam curves, and conversion-based units are written but exercised by neither a fixture nor an export (open question 2).

### Fixtures

`crates/cad-inspect/tests/fixtures/`, written from first principles by a short generator outside the repo (no kernel made them). Each was read back valid by FreeCAD headless (on copied pinned settings) when written; the tests read only the files.

| Fixture | Schema | V,E,F,L,S,G | Faces | Volume | Box | Seams |
| --- | --- | --- | --- | --- | --- | --- |
| `box.step` 10×20×30 | AP214 | 8,12,6,6,1,0 | plane 6 | 6000 | 0…10, 0…20, 0…30 | 0 |
| `box-with-hole.step` 40×30×10, Ø10 through | AP242 | 10,15,7,9,1,1 | plane 6, cylinder 1 | 12000 − 250π | 0…40, 0…30, 0…10 | 1 |
| `cylinder.step` r 5, h 10 | AP214 | 2,3,3,3,1,0 | cylinder 1, plane 2 | 250π | −5…5, −5…5, 0…10 | 1 |
| `torus-ring.step` R 20, r 5 | AP214 | 1,2,1,1,1,1 | torus 1 | 2π²Rr² = 1000π² | −25…25, −25…25, −5…5 | 2 |

The fixtures exercise both senses of a face (`same_sense` .F. planes, a hole's wall), a bound reversed (`FACE_BOUND … .F.`) and an edge reversed in its loop. Derived from them in the tests: a renumbered copy (identity by content), a surface renamed to an unknown entity (volume unmeasured, naming it), a box in metres (said in mm).

### Agreement table

STEP = `cad-inspect` on the export; report = the kernel's (the tip's counts, the tip's shape's faces for a part, the body's or the part's volume). Every row agrees. Face kinds are compared for parts, not for an assembly's parts, whose shapes the assembly's answer does not carry.

| Example | STEP read | V,E,F,L,S,G | Faces | Volume mm³ | Seams | Agrees |
| --- | --- | --- | --- | --- | --- | --- |
| bearing-cap | Part.step | (18,27,11,21,1,5) | cylinder 5, plane 6 | 122134.5151 | 5 | yes |
| bearing-shell | Part.step | (20,30,12,22,1,5) | cylinder 10, plane 2 | 144218.8330 | 5 | yes |
| bed | Part.step | (38,58,25,30,1,1) | cylinder 4, plane 21 | 16166194.4610 | 4 | yes |
| cube-drawing | Part.step | (8,12,6,6,1,0) | plane 6 | 125000.0000 | 0 | yes |
| drive-cap | Part.step | (12,18,8,18,1,5) | cylinder 6, plane 2 | 97874.4342 | 6 | yes |
| fixture-plate | Part.step | (60,92,38,50,1,4) | cylinder 8, plane 30 | 271643.6924 | 8 | yes |
| headstock | bearing-shell/Part.step | (20,30,12,22,1,5) | cylinder 10, plane 2 | 144218.8330 | 5 | yes |
| headstock | drive-cap/Part.step | (12,18,8,18,1,5) | cylinder 6, plane 2 | 97874.4342 | 6 | yes |
| headstock | headstock-housing/Part.step | (56,84,49,78,1,5) | cylinder 24, plane 25 | 6027417.9408 | 24 | yes |
| headstock | nose-cap/Part.step | (12,18,8,18,1,5) | cylinder 6, plane 2 | 144307.1736 | 6 | yes |
| headstock | spindle/Part.step | (236,353,152,201,1,8) | cone 1, cylinder 16, plane 135 | 637574.9671 | 17 | yes |
| headstock-housing | Part.step | (56,84,49,78,1,5) | cylinder 24, plane 25 | 6027417.9408 | 24 | yes |
| headstock-parts | bearing-cap/Part.step | (18,27,11,21,1,5) | cylinder 5, plane 6 | 122134.5151 | 5 | yes |
| headstock-parts | spindle-housing-interfaces/Part.step | (27,41,16,26,1,5) | cone 1, cylinder 9, plane 6 | 487186.5705 | 6 | yes |
| lathe | bed/Part.step | (38,58,25,30,1,1) | cylinder 4, plane 21 | 16166194.4610 | 4 | yes |
| nose-cap | Part.step | (12,18,8,18,1,5) | cylinder 6, plane 2 | 144307.1736 | 6 | yes |
| plate | Part.step | (10,15,7,9,1,1) | cylinder 1, plane 6 | 7214.6018 | 1 | yes |
| spigot-cap | Part.step | (6,9,6,9,1,1) | cylinder 3, plane 3 | 30630.5284 | 3 | yes |
| spigot-cap-import | Part.step | (8,12,8,12,1,1) | cylinder 4, plane 4 | 30517.4310 | 4 | yes |
| spindle | Part.step | (236,353,152,201,1,8) | cone 1, cylinder 16, plane 135 | 637574.9671 | 17 | yes |
| spindle-housing | Part.step | (18,27,11,21,1,5) | cylinder 5, plane 6 | 488538.0605 | 5 | yes |
| spindle-housing-blind | Part.step | (18,27,12,21,1,4) | cylinder 5, plane 7 | 513670.8018 | 5 | yes |
| spindle-housing-choice | Part.step | (26,43,20,23,1,1) | cylinder 9, plane 11 | 549813.8111 | 1 | yes |
| spindle-housing-drawing | Part.step | (27,41,16,26,1,5) | cone 1, cylinder 9, plane 6 | 487186.5705 | 6 | yes |
| spindle-housing-dressed | Part.step | (27,41,16,26,1,5) | cone 1, cylinder 9, plane 6 | 487186.5705 | 6 | yes |
| spindle-housing-interfaces | Part.step | (27,41,16,26,1,5) | cone 1, cylinder 9, plane 6 | 487186.5705 | 6 | yes |
| spindle-housing-joined | Part.step | (18,27,11,21,1,5) | cylinder 5, plane 6 | 488538.0605 | 5 | yes |
| spindle-housing-patterned | Part.step | (18,27,11,21,1,5) | cylinder 5, plane 6 | 488538.0605 | 5 | yes |
| spindle-housing-plugged | Part.step | (24,36,14,22,1,4) | cylinder 8, plane 6 | 562648.6732 | 4 | yes |
| spindle-housing-shop | Part.step | (18,27,14,21,1,2) | cylinder 5, plane 9 | 546814.6671 | 5 | yes |
| spindle-in-shell | bearing-shell/Part.step | (20,30,12,22,1,5) | cylinder 10, plane 2 | 144218.8330 | 5 | yes |
| spindle-in-shell | spindle/Part.step | (236,353,152,201,1,8) | cone 1, cylinder 16, plane 135 | 637574.9671 | 17 | yes |

Not read: `shop` (a library: nothing built), the lathe's `headstock` sub-assembly (an assembly's document, not a part's; its parts are read under headstock), and the lathe's tbd parts. spindle-housing-plugged's reading is of its first round's export (its second round is refused at check, as recorded).

### The seam finding (the kernel profile's first row, for T5.4)

- **Where OCCT's seams are in STEP.** Every seam in the 37 exports is an `EDGE_CURVE` on a `LINE` (a generator of the surface) between the vertices of the face's two boundary circles. It is used by two `ORIENTED_EDGE`s, one `.T.` and one `.F.`, both in the same `EDGE_LOOP` of that one face. 284 seams: 276 on `CYLINDRICAL_SURFACE` faces (4 of them in faces with a second loop), 8 on `CONICAL_SURFACE` faces. OCCT writes no `SEAM_CURVE` and no `PCURVE`; the seam is only a plain edge used twice. A full circle is an `EDGE_CURVE` whose start and end are one vertex.
- **How `cad-inspect` counts them.** A seam is one edge in E (one entity) and its face's band is one loop in L, as OCCT's own maps count them; that is why all 32 rows agree. They are also counted apart, as `seams` (an edge one face's loops use twice), so a profile can subtract them.
- **For the Parasolid profile.** The board already has the expectation: `KernelProfile::Unseamed` (ruled 2026-10-22, `cad-board/src/delta.rs`), whose correction per seam is Δ(V,E,F,L,S,G) = (0,−1,0,+1,0,0), not yet verified. `inspect.seams` is the count it multiplies. That is the expectation T5.4 catalogues against Fusion's exports, not a fact: no Parasolid export has been read, and whether its full circles carry a vertex in STEP (which would move V) is unknown.

## Files

- **cad-inspect (new):** `Cargo.toml`, `src/{lib,part21,brep,inspect,measure}.rs`, `tests/fixtures.rs`, `tests/fixtures/{box,box-with-hole,cylinder,torus-ring}.step`, `examples/inspect.rs`
- **cad-vocab:** `src/dressed.rs`, `src/pack/feature.rs`
- **cad-engine:** `Cargo.toml`, `src/{outcome,assembly,build,cache,realise,conformance,lib}.rs`; `tests/{records,across_wall (new),inspect (new),realised (new)}.rs`
- **cad-mcp:** `src/answer.rs`
- **Workspace:** `Cargo.toml` (the `cad-inspect` path), `Cargo.lock`
- **Conformance:** `conformance/1.1.4.facts`
- **public-api:** `budgets.txt`, `cad-engine.txt`, `cad-inspect.txt` (new)
- **scripts:** `register.py`, `test_register.py`, `check-step.sh` (`-p cad-inspect` among the pure crates)
- Nothing in `docs/eop/` was touched; no register file was written (deviation 2).

## Tests

- **check-step:** green after each step's change, before its commit (step 1's and 4's first runs stopped at clippy, step 2's at rule 8; each fixed before its commit).
- **check-item:** **green** at `7db9148`, one run, 13 min 32 s.
  - check-all, debug and release: **1626 passed, 0 failed, 24 ignored** (1588 / 0 / 24 at cad-core-009: +38, the 19 new Rust tests in both profiles). No test was removed or loosened.
  - Conformance: 27 examples, 0 facts differ.
  - `demos/run.sh all`: green (6 demos).
  - Both appendix `--check`: green.
  - `test_register.py`: 15 passed (was 14).
- **New tests (19 Rust + 1 Python):**
  - `cad-engine/tests/across_wall.rs` (3, kernel): both ends named otherwise at r 5 on t 8 refused (C0085, t 8 mm, 0.625) before the kernel rounds it; r 3 built; one end not judged.
  - `cad-engine/tests/records.rs` (+1, kernel): spindle-in-shell's parts' records equal bearing-shell's and spindle's built alone.
  - `test_register.py` (+1): `part_records` over a nested outline (a sub-assembly's part, a second instance the outline marks the same); without records the units are `?`.
  - `cad-inspect` (10): part21 unit tests 2; `tests/fixtures.rs` 8 (box, box with a hole, cylinder, torus ring; identity under renumbering; unmeasured naming the surface; refusals; metres).
  - `cad-engine/tests/inspect.rs` (2, kernel): the plate's and spindle-in-shell's parts' STEP readings agree.
  - `cad-engine/tests/realised.rs` (3, kernel): the plate built from its report and from its STEP agree (steps, sources, body, liveness); a misreporting transport fails the report's build and not the STEP's; the fixture plate (steps the kernel settles) built both ways agrees.
- **Conformance changes:** step 3 only. Re-recorded headless: 1936 → 2096 facts, **160 new (`inspect.*`), 0 changed, 0 removed**. Steps 1, 2, 4 moved no fact.
- **Budgets:**
  - **cad-engine 60 → 61** (step 1): `Outcome::part_features`. **61 → 62** (step 4): `build_file_from_step`. Baseline +2 lines.
  - **cad-inspect 2** (new, step 2): `inspect` and `FaceKind::name`; 6 names in its `api`, under the 12-name cluster line.
  - No other crate's budget or baseline moved.
- **Dependencies:** no new external crate. `cad-inspect` uses `blake3`, already the workspace's content hash; `cad-engine` gains the in-workspace `cad-inspect`. The STEP parser is written here: no OCCT, no Python.
- **Build+test time per step:** under 20 min each (the longest, step 1: the corpus collected in 93 s, two register runs, check-step 95 s, the touched tests about 3 min). Nothing is left over.

## Deviations (with reasons)

1. **The cad-vocab packs' diff against `1f2a2ee` is not empty.** `src/pack/feature.rs` changed (+31 −8) in `across_wall`, REG-B1's check-time function, so it finds the wall on the kernel's shape where the named form finds none. Ruling 2 of cad-core-009 asks for exactly that, and the dispatch's T5 exit allows the packs' diff "but for check rules the register earned". No word, signature, gloss or example changed; the lexicon is 80 words and `codes.rs` holds C0085 to its one problem. Every other pack file is unchanged.
2. **The register's v0.4 file was not rewritten.** "Show v0.4's count falling" is shown from two v0.4 runs on one corpus written to `/tmp`: with the parts' records stripped (22 `?` rows) and with them (0). The committed `EOP-REGISTER-CAD-001_v0.4.md` is named by cad-core-009 and its ruling, and the next register run is check-exit's. (Its own corpus was older: 24 rows, with the retired lathe-stub.)
3. **The red runs.**
   - Step 1, REG-B1: red at `30afbd6` in a worktree with its own target. The fillet was run by the kernel: `Body { valid: False, solids: 2, at: rounded }`. Green: C0085 at check.
   - Step 1, the records: the engine test is red by absence (`part_features` did not exist); the register test asserts the `?` without records and their classes with them.
   - Step 2: the fixture tests were run against a stub of the measures (volume and box): 5 of 7 red. The parser, B-rep, counts, kinds and identity were written with the tests and passed at their first run, so their red is not shown.
   - Step 3: red at `97eb9eb` (no `inspect.*` facts), green after.
   - Step 4: red by absence (`build_file_from_step` did not exist).
4. **"From STEP alone" is the facts, not everything.** In `build_file_from_step` the board's counts come from the STEP. Validity stays the kernel's (the V&S: "Validity stays the kernel's"), and so do the shapes references resolve on, the element map's names and the views: a STEP file carries none of them. A predicted step before a round's tip has no fact of its own; it stands on the tip's.
5. **Rule 8 caught the word "Python"** in `cad-inspect`'s description at the first check-step of step 2. It was reworded before the commit.
6. **An aside, not a row.** FreeCAD's `BoundBox` of the torus fixture is ±27.06 where the solid's box is ±25: OCCT's box of a curved face is not exact. No example has a torus or a sphere, and the body boxes of all 32 readings agree, so no Appendix A row is proposed. One would be if a design ever relies on `body.bbox` with such a face (open question 3).
7. **Seams and volume tolerance.** Volumes are compared to the report's four places (|Δ| ≤ 1e-4 + 1e-9·V). All 32 agree to the digit printed.
8. **Assemblies' sub-assemblies are not read** at the parent level: their STEPs are their parts', read where those parts are made.

## Open questions

1. **Per-feature STEP.** The STEP export holds only the body, the round's tip, so `build_file_from_step` cuts rounds at each unpredicted step and lets the predicted steps before a tip stand on it. Should the emitter export each feature's shape (one STEP per step, or one file with a solid per step) so every step has a STEP fact of its own, as Fusion (T5.4) will likely need?
2. **The reader's untested paths.** Spheres, vertex loops, voids, oriented faces and shells, surface and seam curves, and conversion-based units are implemented, but no fixture or export exercises them. Should T5.2 add hand-made fixtures for them now, or wait for the Fusion exports (T5.3/T5.4) to show which are used?
3. **Box exactness.** `cad-inspect`'s box is exact over the edges and says `bulging` where a sphere or torus face may pass them; the kernel's `BoundBox` is not exact on curved faces (deviation 6). Should the conformance facts carry `cad-inspect`'s box as the body's, or keep the kernel's?

## R/T

Open questions raised 3 · halt no · A.12 bumps 0 · Appendix A rows proposed 0 · Appendix B checks added 0 · check rules widened 1 (REG-B1 on the kernel's shape, C0085) · crates added 1 (`cad-inspect`) · STEP readings 32, agreeing 32 · check-item green at `7db9148` (1626 / 0 / 24; conformance 27 examples, 0 differ) · lexicon 80 words.
