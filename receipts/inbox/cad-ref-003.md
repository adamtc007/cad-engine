## ID

cad-ref-003 · branch `main` · HEAD `8b2a58c` · pushed: no · parent: EOP-DISPATCH-CAD-T2 item T2.3, tranche T2

## Done

First step: `7938c04`, rulings on cad-ref-002, receipt filed, on a green gate. Then one commit per step, each `&&`-gated on `scripts/check-all.sh` (fmt, clippy `-D warnings`, debug and release tests).

1. **`99dad10`: the frame model.**
   - **The frame:** a sketch on any planar face has the frame that face gives it: origin at the face's centre, or at a corner `:from lower-left | lower-right | upper-left | upper-right`; `u` along the longest straight edge; `v = n × u`.
   - **Board and kernel:** the frame is recorded on the board (`Board::frame`) and lowered as the sketch's placement. After every run it is checked against where the kernel put the sketch (`Failure::Frame`).
   - **One side face:** `front-of`, `back-of`, `left-of` and `right-of` each name one side of a pad (−y, +y, −x, +x).
   - **`to-depth`:** cuts into the material from whichever face it enters (the top, the bottom, or a side of a rectangular pad), and is predicted there.
   - **`around`:** the rim on the entry face, found along that face's normal.
2. **`8b7faea`: datums (layer 3).**
   - **Words:** `axis-through ( point2 -- axis )` and `plane-at ( faces length -- plane )` make board nodes with provenance.
   - **Provenance:** each datum records its name, its kind, the cursor it was made at and the face it was made from, if any.
   - **Resolution:** a datum made from a face resolves when the face does (Resolved, or Lost with the face's Why). A word using an Ambiguous or Lost datum is refused with the face named.
   - **Kernel:** datums lower as `PartDesign::Line` and `PartDesign::Plane` objects, placed by the board's numbers and checked against the kernel's placement like sketches.
   - **`polar :about`** takes a datum axis by name (`:about z` is still the sketch's own normal).
3. **`4cd67a5`: footprints.**
   - **Recording:** every pocket and pattern records its footprint on the board: its outlines in world axes, its axis, and its span.
   - **Crossing:** a cut or a pattern copy that crosses an earlier footprint, or may (the earlier one has no footprint), is `Gap::NeedsRehearsal`. `ProblemKind::Unpredicted` names the crossing (`crossing: Some("bore")`), and the kernel settles it.
   - **Rings:** a ring pocket through the solid is refused at check (`WouldSplitSolid`, C0045). A blind ring is predicted.
4. **`f015e97`: interfaces (layer 7).**
   - **The word:** `expose ( faces-or-edges -- interface )` with `:kind` (journal | bore | shoulder | bolt-circle | face) and `:nominal` (a length or a Ø). It also takes `:fit`, an ISO 286 class from a 34-entry table: holes H6–H11, G, F, E, D, C11, JS7, K7, M7, N7, P7; shafts h6–h11, g6, f7, e8, d9, c11, js6, k6, m6, n6, p6.
   - **More named values:** `:count`, `:across` and `:by` for a bolt circle; `:as` is required.
   - **What each kind needs:** a bore needs a hole's class (capital) and a journal a shaft's (small); any other class is `FitNotForKind`, C0046. The sized kinds need a Ø nominal.
   - **The check:** the interface resolves through its reference. Once Resolved, the topology is checked against the kind and size:
     - **Bore or journal:** inward or outward cylinders, coaxial, of one diameter. Inward is decided from the kernel's normal at a point on the face.
     - **Bolt circle:** equal holes, the count, and the centres' extents across × by.
     - **Face:** one plane.
     - **Shoulder:** a plane sized by its largest bounding circle.
   - **A mismatch:** `InterfaceMismatch` (C0047), naming the interface, what it declares and what it found.
   - **`walls-of`:** a new selector naming the faces a pocket cuts round its profile.
   - **Reporting:** `build` reports `interfaces` (kind, nominal, fit, reference, resolution, resolved), and the new MCP tool `interfaces(path)` lists them.
5. **`8b2a58c`: `examples/spindle-housing-interfaces.cad`.** The dressed housing offering `bore`, `top` and `feet`.
   - `check` reports no errors.
   - `build` passes: every feature predicted and agreed except `lead-in`, which the kernel settled.
   - Every interface is Resolved.

## Files

- **New:**
  - `crates/cad-board/src/{frame,datum,footprint,interface}.rs`
  - `crates/cad-engine/tests/{frames,datums,footprints,interfaces,interfaces_example}.rs`
  - `examples/spindle-housing-interfaces.cad`
- **Changed:**
  - **cad-board:** `board.rs` (frames, datums, footprints, crossing, interfaces, `Cursor::before`), `select.rs` (`Facing`, `WallsOf`, the rim along the entry normal), `delta.rs` (`Step::Island`), `topology.rs` (`FaceInfo.inward`), `plate.rs` (frames and the hole's footprint), `lib.rs`.
  - **cad-vocab:** `check.rs`, `lexicon.dsl` and `lexicon.rs` (32 words), `types.rs` (Corner, InterfaceKind, Fit, Size, Interface), `problem.rs`, `program.rs` (`datums`, `PatternKind::Polar { about }`), `geom.rs` (`turned_about`).
  - **cad-lower:** `model.rs` (`Placement` replaces `z`/`support`/`frame_z`; `Datum`; `Cons::OnAxisX/Y`; `PolarPattern.about`), `lower.rs`.
  - **cad-freecad:** `emit.rs` (sketches placed by frame; datums; datum frames reported; `valueAt(0,0)` in the face line), `topology.rs`, and the golden `plate.py` (regenerated twice; the diff is two placement lines and one report line).
  - **cad-engine:** `build.rs` (frame and datum placement checks; waits on datums), `outcome.rs` (`InterfaceFacts`, `interfaces`).
  - **cad-mcp:** `server.rs`, `answer.rs`, `tests/stdio.rs`.
  - **Docs:** `docs/zed-context-server.md`.

## Tests

- **Count:** 383, up from 349, green in debug and release. All the engine tests below run FreeCAD 1.1.4 headless.
- **Frames** (`tests/frames.rs`, housing 120 × 80 × 60 with a Ø40 bore through):

  | Case | Frame (origin; u, v) | Euler (V,E,F,L,S,G) | Volume |
  | --- | --- | --- | --- |
  | Ø10 blind 15 into the front wall | (60,0,30); u=+x, v=+z | (12,18,9,12,1,1), predicted | 499423.6791 = 576000 − 24000π − 375π |
  | Ø16 counterbore 10 deep from the bottom | (60,40,0); u=+x, v=−y | (12,18,9,12,1,1), predicted | 498591.1570 = 576000 − 24000π − 640π |
  | 30 × 20 blind 5 into the right side, `:from lower-left` | (120,0,0); u=+y, v=+z | (18,27,12,15,1,1), predicted; the blind 4-gon is (8,12,5,6,0,0) | 497601.7763 |

  - **The side pocket's rim:** `tapping around` resolves to the one circle at (30,0,30), not the floor's.
  - **Checker:** a blind pocket from a side or the bottom gives (10,15,8,9,1,0); a depth to the far face gives (10,15,7,9,1,1); a hole touching the side's edge is the kernel's to say.
  - **Board:** `frame.rs` tests cover a wall, the bottom seen from below, corners, a square face (u along x), a face with no edges, and XY lifted.
- **Datums** (`tests/datums.rs`):

  | Case | Result | Volume |
  | --- | --- | --- |
  | Six Ø6 holes polar about `spindle` (`60 mm 40 mm at axis-through`), one hole at (90,40) | `hole1` (12,18,8,12,1,2); `bolts` (22,33,13,27,1,7) = five more × (2,3,1,3,0,1), predicted, kernel agrees | 490423.0161 = 576000 − 24000π − 3240π |
  | The same, about `block top-of centre-of axis-through` | the datum resolves with its face to (60,40); predicted | the same |
  | `block top-of 10 mm plane-at :as above`, a Ø6 through from there | the plane and the sketch frame at (60,40,70); (12,18,8,12,1,2), predicted | 498905.3163 |
- **Footprints** (`tests/footprints.rs`):
  - **A hole patterned across the bore:** a Ø8 at (30,40), 2 off at 12 along x. `check` names the crossing `bore`; `build` is Built with `row` settled (genus 2, one fewer than the sum). With the crossing check removed, the test goes red.
  - **A side hole into the bore:** Ø10, 30 deep from the front, is settled; 15 deep it is predicted.
  - **A ring through:** refused at check (WouldSplitSolid), and no kernel runs.
  - **The blind ring (derived):**

    | Element | Change |
    | --- | --- |
    | Vertices | +4: one on each of the four circles (outer rim, outer floor rim, island foot, island top) |
    | Edges | +6: those four circles and the two seams |
    | Faces | +4: outer wall, island wall, annular floor, island top |
    | Loops | +6: one per wall, two on the floor, one on the island top, the inner loop the cut adds to the entry face |
    | Delta | (4,6,4,6,0,0); Euler–Poincaré 12 − 18 + 10 − (12 − 10) = 2 |

    In general the delta is `blind_cut(outer)` plus `island(hole)`, and the island has the blind cut's own numbers (2m,3m,m+1,m+2,0,0).
  - **The blind ring (verified):** Ø40/Ø20 at (60,40), 20 deep, gives (12,18,10,12,1,0), predicted and borne out. Volume 557150.4441 = 576000 − 300π·20.
  - **Checker:** a rectangle round a circle gives (18,27,13,15,1,0), and composes with a separate circle to (20,30,15,18,1,0).
- **Interfaces** (`tests/interfaces.rs`, housing with its bolts in one pocket):

  | Interface | Declared | Resolution |
  | --- | --- | --- |
  | `bore` | bore, Ø40 H7, `bored walls-of` | Resolved to the bore's cylinder |
  | `top` | face, `block top-of` | Resolved |
  | `feet` | bolt-circle, 4 off Ø8 on 80 × 50 | Resolved to four walls |

  - **Wrong nominal:** `bore` declared Ø38 fails with `InterfaceMismatch { interface: "bore", expected: "Ø38", found: "Ø40" }`, listed as not resolved.
  - **Wrong kind or centres:** `:kind bore` on the top fails naming `bore`; feet on 90 × 50 fail naming `feet`.
  - **Wrong fit:** `:fit g6` on a bore is `FitNotForKind`; `H5` is not in the table; a bore without a nominal is `NamedValue Missing`.
  - **MCP:** `interfaces` lists kind, nominal, fit, reference, resolution and resolved, and a wrong nominal shows `resolved: false`.
- **The example** (`tests/interfaces_example.rs`):
  - **Run:** `check` reports no errors, three interfaces are exposed, and `build` is Built in 5 rounds with `unpredicted` 0 and `settled` `["lead-in"]`.
  - **Counts:** block (8,12,6,6,1,0), bored (10,15,7,9,1,1), holes (18,27,11,21,1,5), corners (26,39,15,25,1,5), all predicted; lead-in (27,41,16,26,1,5), settled.
  - **Volume:** 487186.5705, the same as the dressed housing.
  - **Interfaces:** `bore` → Face15, `top` → Face1, `feet` → Face11 Face12 Face13 Face14, all Resolved.

## Deviations (with reasons)

1. **Sketch placement in the kernel.** Every sketch now hangs off the body's XY plane, placed by the board's frame (`AttachmentOffset` with all three axes); a face sketch is no longer attached to the face.
   - **Why:** FreeCAD's own face attachment gives a frame that isn't the V&S's. I probed it: its origin is the global origin projected onto the face, and its x axis is the surface's (−y on the −x wall). An offset relative to that would need a kernel fact the report doesn't carry.
   - **What the numbers are:** the face's centre, edges and normal, all recorded facts, turned into values at lowering (V&S law 3 as amended).
   - **What still holds:** the board keeps the support reference, and the kernel's placement is checked after every run. The golden script changed accordingly.
2. **The centre is the kernel's centre of mass.** "The face's centre" is the face's `CenterOfMass`, as `centre-of` already uses. For a face with off-centre holes in it, that is not the centre of its outline (open question 1).
3. **A sign rule for u.**
   - **The rule:** u takes the sign that makes its first clear component positive. Of equally long edges it takes the one most along x, then y, then z. A face with no straight edge takes x (or y) projected into its plane.
   - **The consequence:** on the back and left faces, v points down.
4. **New reference words: `front-of`, `back-of`, `left-of`, `right-of`, `walls-of`.** `sides-of` names four faces, and a sketch needs one. An interface on a bore must survive the lead-in chamfer, and the bore's rim edge does not; its wall does.
5. **New named-value-only types: `corner`, `interface-kind`, `fit`, `size`; and `interface` on the stack.** The ruling of 2026-10-20 on cad-ref-002 (open question 5) listed Count and Axis. The prompt's `:from corner`, `:kind`, `:fit` and `:nominal <length-or-diameter>` need these.
6. **Axis is now also a stack value.** `axis-through ( point2 -- axis )` puts one there, and `polar :about` names it. Ruling 5 had made Axis named-value only.
7. **Optional named values (`:optional` in the lexicon).** `:from` on `sketch`; `:nominal`, `:fit`, `:count`, `:across` and `:by` on `expose`. Until now every declared named value was mandatory.
8. **Datums and interfaces take `:as`.** Ruling 3 (cad-vocab) said only features do. Datums and interfaces are board nodes used by name; `expose` requires the name.
9. **Where `axis-through` puts its axis.** Outside a sketch, a point made with `at` is on the XY plane. Inside one it is in the open sketch's frame, but the axis left on the stack then blocks `end-sketch`. Through a `centre-of` point, it runs along that face's normal. Read "on the current sketch plane's normal" as the plane of the point.
10. **Datums are not history nodes.** They sit in their own board table with their own IDs, as references do. `Program.datums` records where each falls in the history, and the build loop waits on a datum made from an unresolved face.
11. **Footprints are conservative.**
    - **Cuts along different axes:** they cross where their bounding boxes meet.
    - **Unknown footprints:** a cut whose own or an earlier footprint is unknown crosses (the kernel decides). This applies in a `check` without kernel shapes, so `check` may warn where `build` predicts.
    - **Not counted:** fillets and chamfers have no footprint.
12. **The crossing is named in `ProblemKind::Unpredicted { crossing }`.** `Gap` is a `Copy` enum of reasons, and `NeedsRehearsal(Reaction)` stays as it was. Once the kernel settles the feature, `build` lists it under `settled`, and the crossing is visible in `check`.
13. **A point on one axis is now lowered.** `PointOnObject` on the sketch axis plus one distance. It was `LowerError::PointOnOneAxis`; the side pocket at (−30,0) needed it.
14. **`FaceInfo.inward`.** The report line carries `valueAt(0,0)`, and a cylinder is a hole's wall where the kernel's normal there faces its axis (probed: −20 for the bore, +10 for a shaft). This tells a bore from a journal.
15. **The example's bolt holes are one pocket.** The dressed housing has four separate pockets, and `walls-of` names one cut's walls. The joined form gives `feet` its four walls; volume and counts at the end are the dressed housing's.
16. **The owner's documents, not committed.**
    - **What appeared:** while I worked, `AGENTS.md`, the T2 dispatch and the V&S were edited (Laws 12 and 13; T2.3b and T2.4a rows; the drawing office), and `docs/eop/EOP-SUBSTRATE-MAP-001_FreeCAD-1.1_v0.1.md` was added.
    - **My mistake, fixed:** two of my step commits swept them in. I redid both commits before going on, with only my own paths, so no commit of mine contains them.
    - **Their state now:** they are staged as the owner left them. The substrate map has since gone from disk and from the index; I never touched it.
    - **No halt:** none of them reopens T2.3, which stays open, and T2.3b is blocked by it. Law 13 (FreeCAD only in cad-lower and cad-freecad) holds; no new kernel name appears elsewhere.

## Open questions

1. **Which "centre" fixes a face's frame?** Should it be the face's centre of mass, or the centre of its outer boundary? A later off-centre hole moves the first, and with it a frame made after the hole.
2. **Corners in a non-rectangular face.** Is a stated corner only for faces that have one? Today a face with no corner lowest in both u and v is refused ("no lower-left corner").
3. **`axis-through` inside a sketch** leaves an axis above the open sketch, so `end-sketch` refuses. Should the word be outside sketches only, or should the open-sketch handle not be the stack's top?
4. **Fillets, chamfers and footprints.** Should they carry footprints, so a later cut near a rounded corner or a chamfered rim is a gap? Today they are not counted.
5. **Interfaces made before later features.** An interface resolves in the tip where it was made. Should `expose` be refused unless it is at the end of the making, or re-resolved against the final part?
6. **Bolt-circle layout.** Should a bolt circle on a pitch circle (`:pcd`) be added beside `:across`/`:by`? And should "bolt-circle" for holes on a rectangle keep that name, or become `bolt-pattern`?
