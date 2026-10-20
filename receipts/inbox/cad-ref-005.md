## ID

cad-ref-005 · branch `main` · HEAD `b21aec4` (the session's last commit; the owner's `cfdcd94`, a V&S and dispatch edit, has since landed on it, and both appendices still check current) · pushed: no · parent: EOP-DISPATCH-CAD-T2 item T2.4a, tranche T2 · answers the rulings on cad-ref-004 (2026-10-20), rulings 1, 3, 4 and 6 (step 1).

## Done

Five commits on `304da4d`, one per step. Each is `&&`-gated on `scripts/check-all.sh`, ratchet included, and names only its own paths. Nothing needed a halt: the dimension reference resolves by coincidence, never by index, and TechDraw's dimension is made from its document object directly.

1. **`3932caf`: rulings 1, 3, 4 and 6 on cad-ref-004.**
   - **Ruling 1:** an interface Lost at the tip is error C0050 (`InterfaceLost`) at its `expose`, and the build is `Failed`. Pending stays valid.
   - **Ruling 3:** a face's frame origin is the area centroid of its outline. The emitter reads `Part.Face(face.OuterWire).CenterOfMass` on a planar face.
     - **Test:** the block's top, notched 30 × 30 at a corner, is an L.
     - **Result:** its datum is at the centroid (55.3448, 37.4138, 60). The wire's centre would have been (57.75, 37.75).
   - **Ruling 4:** a design containing a `tbd` part, or any other open query, is `Partial`.
   - **Ruling 6:** `check` emits each query as an info diagnostic, code `Q0001`, at its span, beside a `queries` list. The stdio test shows both.
   - **Found on the way:** a through pocket whose profile reaches the edge of the pad was predicted as a through hole (+1 genus). The kernel says notch, (12,18,8,8,1,0). Such a cut is now the kernel's to settle (deviation 1).
2. **`6fc5c05`: drawing words (layer 9).**
   - **`sheet :size A4 :as <name>`:** a `DrawPage` on FreeCAD's own A4 landscape template (`Default_Template_A4_Landscape.svg`), whose path only cad-freecad knows.
   - **`view ( solid sheet -- view ) :from front|top|right :scale 1:2 :at x y :as <name>`:** a `DrawViewPart` of the body's tip, Direction and XDirection from the projection.
   - **`dimension ( faces-or-edges view -- ) :kind … :as <name>`:** a `DrawViewDimension`, `MeasureType True`.
   - **The board:** Sheet, View and Dimension tables; a view `projects` a solid, a dimension `annotates` a view.
   - **View-side resolution:** the second step. The resolved 3D elements are projected with the view's direction about the centre the kernel reports. They are matched against the view's own edges and vertices by coincidence, taking the nearest of everything in the solid that projects there. The result is Resolved / Ambiguous / Lost-in-view: C0051 when it is not one reading, C0052 when the kind cannot be drawn on it.
   - **The value:** read back from the kernel. The board refuses one that is not its own number.
3. **`c13c081`: `export ( sheet -- ) :as dxf|svg|pdf :to <path>`.**
   - **DXF:** headless, written by `writeDXFPage` in the build's own script.
   - **SVG and PDF:** `render`, cad-freecad's second executor mode, runs the FreeCAD GUI binary on a generated script. It is used only for svg and pdf, and each export reports its executor (headless or gui) and its bytes.
4. **`694a1da`: the smoke test, `examples/cube-drawing.cad`.**
   - Checks clean, and builds `Built`.
   - Both dimensions are 50, the board's number and the kernel's.
   - The DXF is written headless.
   - Built twice, the document and the DXF are equal once normalised; a 60 mm cube is not.
5. **`b21aec4`: the generators.**
   - **The scripts:** `scripts/substrate-map.py` and `scripts/euler-catalogue.py` regenerate Appendices A and B in place, between markers.
   - **Run:** both were run. The appendices differed, so they are committed regenerated, and a second run of each reports them current.

## Files

- **Step 1:**
  - **cad-vocab:** `problem.rs` (C0050), `check.rs` (the Lost-at-tip problem, `QUERY_CODE`, `QueryItem::message`, notes in `Report::diagnostics`, the notch rule `reaches_the_edge`, the moved `CUT` fixture and a notch test), `lib.rs`.
  - **cad-engine:** `build.rs` (Partial when any query is open), `outcome.rs`, tests `frames.rs` (the L-shaped face), `holes.rs`, `interfaces.rs` (C0050).
  - **cad-freecad:** `emit.rs` (the `B(f)` outline centroid), `tests/golden/plate.py`.
  - **cad-board:** `topology.rs` (doc only).
  - **cad-mcp:** `answer.rs`, `server.rs`, `tests/stdio.rs`.
  - **Docs and ratchet:** `docs/zed-context-server.md`; `public-api/budgets.txt`, `public-api/cad-vocab.txt`.
- **Step 2:**
  - **cad-board:** `drawing.rs` (new: kinds, Sheet, View, Dimension, `Curve2`, `ViewEdge`, `ViewVertex`, `ViewGeometry`, `InView`, `Unmeasurable`, `resolve_in_view`, tests), `board.rs` (drawing tables, record and read-back), `kinds.rs` (`Layer::Drawing` = 9, `Tier::IntentRealised`, `EdgeKind::Projects` and `Annotates`, `DrawingKind`), `topology.rs` (`VertexInfo`, `Shape.vertices`), `select.rs`, `frame.rs`, `lib.rs`.
  - **cad-vocab:** `types.rs` (sheet, view, scale, position, projection, sheet-size and dimension-kind types; `Unit::Ratio`), `reader.rs` (`1:2`), `lexicon.dsl` and `lexicon.rs` (three words), `check.rs` (handlers, `:at x y` pairs, whole-fit input-set choice, the `Views` oracle, `resolve_dimension`), `problem.rs` (C0051, C0052), `lib.rs`.
  - **cad-lower:** `model.rs` (`Drawing`, `Page`, `PartView`, `Dim`), `lower.rs` (`lower_drawing`), `lib.rs`, `tests/lower.rs`.
  - **cad-freecad:** `emit.rs` (TechDraw objects; view edges, vertices and dimension values in the report; shape vertices), `run.rs` (`templates()`), `topology.rs` (`view_geometry`, `dimension_value`, vertices), `lib.rs`, `tests/emit.rs`, `tests/roundtrip.rs`, `tests/golden/plate.py`.
  - **cad-engine:** `build.rs` (view facts carried into the next round, a rerun while a dimension waits, drawing health, read-back), `outcome.rs` (`DimensionFacts`, `Failure::Drawing`, `DimensionMismatch`), `lib.rs`, `tests/drawings.rs` (new).
  - **cad-mcp:** `answer.rs` (`dimensions`), `tests/stdio.rs`.
  - **Docs and ratchet:** `docs/zed-context-server.md`; `public-api/*`.
- **Step 3:**
  - **cad-board:** `drawing.rs` (`ExportFormat`, `Export`), `board.rs`, `lib.rs`.
  - **cad-vocab:** `types.rs`, `lexicon.dsl` and `lexicon.rs` (`export`), `check.rs` (handler, `path_refusal`), `problem.rs` (C0053).
  - **cad-lower:** `model.rs`, `lower.rs`, `lib.rs`.
  - **cad-freecad:** `emit.rs` (`writeDXFPage`; `render_to_python`), `run.rs` (`render`, the GUI executor), `lib.rs`, `Cargo.toml` (cad-engine as a dev-dependency), `build.rs` (new), `tests/render.rs` (new), `tests/emit.rs`.
  - **cad-engine:** `kernel.rs` (`Kernel::render`), `build.rs` (`write_exports`), `outcome.rs` (`Executor`, `ExportFacts`, `Failure::Export`), `lib.rs`, `tests/drawings.rs`.
  - **cad-mcp:** `answer.rs` (`exports`), `tests/stdio.rs`.
  - **Docs, ratchet and lock:** `docs/zed-context-server.md`, `public-api/*`, `Cargo.lock`.
- **Step 4:** `examples/cube-drawing.cad` (new), `crates/cad-engine/tests/cube_drawing.rs` (new).
- **Step 5:** `scripts/substrate-map.py` (new), `scripts/euler-catalogue.py` (new), `crates/cad-board/examples/euler_catalogue.rs` (new), and V&S Appendices A and B, regenerated between their new markers.

## Tests

- **Gate:** `scripts/check-all.sh` green at every commit: fmt, clippy `-D warnings`, debug and release, ratchet.
- **Counts by step** (debug and release alike; step 1 measured in a scratch worktree):

  | Step | Passed | Ignored | Failed |
  | --- | --- | --- | --- |
  | 1 | 402 | 0 | 0 |
  | 2 | 416 | 0 | 0 |
  | 3 | 418 | 1 | 0 |
  | 4 | 420 | 1 | 0 |
  | 5 | 420 | 1 | 0 |

  The one ignored test is the GUI renderer's.
- **GUI mode: run, on this Mac, with `FREECAD_GUI=1`. It passed, in 3.3 s.**
  - The cube's SVG carries the three views and both `50`s.
  - The PDF starts `%PDF`.
  - The two are reported `gui`, and the DXF beside them `headless`.
  - The renderer was also probed by hand: run unattended, it opens, exports and exits 0.
- **Ratchet:** `public-api: roots are pub mod api only; surfaces equal their baselines; fns within budget (cad-board 190/190 cad-engine 23/23 cad-freecad 10/10 cad-lower 3/3 cad-mcp 8/8 cad-vocab 59/59)`.

  | Crate | Items | Names | Pub fields | Fns |
  | --- | --- | --- | --- | --- |
  | cad-board | 1191 → 1484 | 96 → 116 | 29 → 39 | 141 → 190 |
  | cad-engine | 149 → 205 | 15 → 19 | 20 → 33 | 19 → 23 |
  | cad-freecad | 46 → 49 | 10 → 13 | 9 → 9 | 7 → 10 |
  | cad-lower | 228 → 325 | 15 → 23 | 20 → 44 | 3 → 3 |
  | cad-mcp | 24 → 24 | 1 → 1 | 0 → 0 | 8 → 8 |
  | cad-vocab | 500 → 528 | 39 → 41 | 23 → 24 | 58 → 59 |
  | **Total** | **2138 → 2615** | **176 → 213** | **101 → 149** | **236 → 293** |

  Every rise is a reviewed budget line with its reason. The growth is the drawing layer and export; the pub fields are the document model and the `*Facts` records, which stay plain records.
- **Euler counts:** the cube is predicted and agreed, (8,12,6,6,1,0), volume 125000.
- **The two dimension facts:**
  - **`width`:** front-view, distance-x. Drawn between view `Vertex0`/`Vertex2` on the cube's `Vertex1`/`Vertex3`. Predicted 50.0, measured 50.0.
  - **`height`:** right-view, distance-y. Drawn between view `Vertex0`/`Vertex1` on `Vertex3`/`Vertex4`. Predicted 50.0, measured 50.0.
- **DXF:** 9790 bytes, with `DIMENSION` entities.
- **Byte stability:** the document's 19 entries and the DXF are equal across two builds once normalised (deviation 19).
- **Read-back has teeth:** a two-edge true dimension that the kernel measures 0 was refused as a `DimensionMismatch` before the fix to vertices (deviation 7).

## Deviations

1. **A notch is the kernel's.**
   - **The bug:** the step-1 L-shaped test showed a through pocket predicted as a through hole when its profile reaches the edge of the pad. The prediction table's condition, a profile strictly inside both end faces, was enforced only for blind cuts.
   - **The fix:** where the one base pad has a face square to the sketch, a profile not strictly inside it is `Cut::Unknown`, which the kernel settles.
   - **A wrong test:** the checker's polygon-through fixture sat on the plate's corner, so it asserted a wrong prediction. It now lies inside the plate, and a notch test is added.
2. **The outline centroid is read only on planar faces.** `Part.Face(OuterWire)` fails on a cylinder's wall. The report's `B(f)` gives the centre of mass for any other face. Only a planar face has a frame, so nothing reads that value.
3. **`Partial` covers any open query**, not only a `tbd` part. "`Built` means the whole design is built."
4. **Queries as diagnostics.**
   - **Code:** `Q0001`, not a C-code, since a hole is not a problem. MCP severity is `info`; `Report::diagnostics` gives a dsl-diagnostics `Note`.
   - **List:** `check`'s JSON now carries `queries` beside the diagnostics.
5. **C0050 is only for Lost.** An interface Ambiguous at the tip is still only listed (OQ4).
6. **One `view` word is one `DrawViewPart`.** No `DrawProjGroup` is made: a named value takes one value, so `:from` names one side.
   - **What FreeCAD does:** the substrate map shows that its own `TechDraw_View` creates a standalone `DrawProjGroupItem` (OQ1).
7. **Both references are set.** A dimension carries `References2D` (the view's) and `References3D` (the solid's).
   - **Probed:** with only 2D references, `MeasureType True` measures 0.
   - **Probed:** TechDraw 1.1.4 measures true from one 3D edge or from two 3D vertices; between two edges it gives 0.
   - **So:** a dimension on one line is drawn on that edge. One between two lines is drawn between their feet, each line's end lowest across the measured axis (below for distance-x, left for distance-y). That is a convention (OQ2).
   - **True distance:** a true `distance` takes one edge (OQ3).
8. **"Across a face".**
   - **Face-on:** a face seen face-on is dimensioned between its two extreme boundary edges square to the axis.
   - **Edge-on:** a face seen edge-on, or an edge set, is the lines it projects onto.
   - **Visibility:** where several of the solid's edges project onto one place, the view shows the nearest of everything in the solid, so an occluded referenced edge is Lost-in-view. The back of the cube in the front view is C0051.
9. **The tolerance is 1e-7 on the sheet.** The view's edges come back unscaled, about the view's geometric centre, so the coincidence test is 1e-7 / scale in the solid's millimetres.
10. **One `doc.recompute()` before the first dimension**, in the building half. TechDraw reads `References2D` when they are set, and gives "null shape" if the views are not yet drawn.
11. **A drawing takes two kernel runs.** The first draws the views and reports their edges and vertices. The second makes the dimensions, which are lowered only once Resolved in their views.
12. **New report lines.** The topology report now has vertices (`topo.<obj>.VertexN`), and `Shape` gained `vertices`. Vertex references need them.
13. **`BoardError` is no longer `Eq`.** `DimensionMismatch` carries the two f64 values.
14. **Choosing an input set.** A word with several input sets takes the one whose types fit the top of the stack whole, and otherwise the old rule (last input's type). `dimension` needs this: its faces-or-edges sets differ second from the top.
15. **New literal shapes.** `:at x y` is a named value of two like-unit literals (`Ty::Position`). `1:2` is a literal of its own unit (`Unit::Ratio`, `Ty::Scale`), nonzero whole numbers only.
16. **`export :as` names the format, as the prompt writes it.** `export` takes no label.
    - **Paths:** relative, inside the output directory, no `..`, and the extension must name the format (C0053).
    - **Stale files:** each executor removes its targets before running, so a file from an earlier run cannot pass for a new one.
17. **The GUI script.**
    - **Opening the page view:** it opens the page view (`ViewObject.doubleClicked()` and an event pass) before `TechDrawGui.exportPageAsSvg/Pdf`. Probed: without it the SVG holds an empty page.
    - **Guard:** it quits whatever happens (`try/finally`, `os._exit`), under a 180 s timeout.
    - **Binary:** `FREECAD_GUI`, when it names a file, is the binary.
18. **The GUI test is in cad-freecad**, which may name the kernel under rule 8. `FREECAD_GUI` in cad-engine failed the rule-8 scan.
    - **Dependency:** cad-freecad dev-depends on cad-engine, a dev-only cycle Cargo permits.
    - **Gate:** a `build.rs` sets `cfg(freecad_gui)` from the env var.
19. **Byte stability needs more than stripping timestamps.** Built twice, the `.FCStd` also differs in:
    - **the document's `Uid`:** a random UUID;
    - **every object id:** probed, a fresh process starts its id counter at a random number (702, 3069 and 80 on three runs). The ids reach the element map's tags (`:H<hex id>`), its numbered lines and each object's `id="…"`.

    The test strips the timestamps and the Uid, and renumbers each id as its object's place in the document. It compares the entries one by one, read with the system's `unzip`, so the zip's own timestamps drop out. The DXF is equal byte for byte. A 60 mm cube is shown to differ (OQ5).
20. **Appendix A keeps its curated recipe table.** The generated extract stands beside it in a subsection of its own, between markers. The curated table has prose and a layer column that the source does not give, and the export rows and traps would be lost.
    - **Appendix B:** its hand table was a placeholder for the generated catalogue, and is replaced; every row is carried.
    - **The source:** FreeCAD at `871850d` was fetched shallow and sparse (Gui `Command*`/`Task*` only, 7.7 MB) into `~/.cache/cad-engine/freecad-871850d`, outside the repo. The script defaults there; `FREECAD_SRC` or `--freecad-src` names another.
    - **Limits:**
      - properties set by C++ outside those files, such as a dimension's `References2D`, are not seen;
      - Balloon, LeaderLine and RichAnno are not detected;
      - an overloaded helper counts what all its definitions do.
21. **The Euler catalogue is a cad-board example**, outside `api`, computed on the public API. The conditions and verification record are kept in it beside the steps, from the receipts. Its strings say "kernel 1.1.4", since rule 8 forbids cad-board to name the kernel.
22. **The drawing is side tables on the board**, as datums and interfaces are, not history nodes, so cursors and the lowering's name matching are untouched.
    - **The edges:** `projects` and `annotates` are `View::projects` and `Dimension::annotates`, and are in the kinds table.
    - **Layer 9:** `Layer::Drawing` is number 9, with a new tier, `IntentRealised`.
23. **The lexicon has 37 words.** MCP `check` gains `queries`, and `build` gains `dimensions` and `exports`.

## Open questions

1. Should `view` lower to `DrawViewPart` (now), to `DrawProjGroupItem` as FreeCAD 1.1's own `TechDraw_View` does, or to one `DrawProjGroup` when one solid is drawn in several directions?
2. Should a two-line dimension sit at the line ends lowest across its axis (now), or should the source name the side (`:on below|above|left|right`)?
3. Should a true `distance` between two parallel edges exist (TechDraw 1.1.4 measures 0 between edges), or stay one edge only?
4. Should an interface Ambiguous at the tip also be an error, as Lost now is?
5. Is byte stability "apart from timestamps" met by also normalising the Uid and the process-random object ids? Or should that kernel behaviour be recorded under Law 13, with the comparison spelled out in the V&S?
6. Owner prose: Appendix B's "First generation lands with T2.4a. Until then…" is stale. Should Appendix A's curated recipe table be retired in favour of the generated extract, or kept beside it?
7. Should the substrate map follow into App-side C++ helpers, so that properties like `References2D` show, or is the Gui command and task scope enough?

## R/T

open questions raised 7 · halt no · A.12 bumps 0 · Appendix B checks 1 (the catalogue is now computed by the board and checkable with `scripts/euler-catalogue.py --check`; 11 hand rows → 19 computed rows plus the feature-kinds table). Tranche T2 running total: cad-t2-000 4 · cad-ref-001 6 · cad-ref-002 6 · cad-ref-003 6 · cad-ref-004 6 · cad-ref-005 7.

## INV

Not applicable: no money and no universe in this tranche.
