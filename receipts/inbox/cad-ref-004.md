## ID

cad-ref-004 · branch `main` · HEAD `ad8419e` · pushed: no · parent: EOP-DISPATCH-CAD-T2 item T2.3b, tranche T2 · answers the rulings on cad-ref-003 (2026-10-20): rulings 1, 3, 4, 5, 6 and 8 (AGENTS rule 14)

## Done

One commit per step on `79edfa8`, each `&&`-gated on `scripts/check-all.sh`, which now runs the public-API ratchet too. Each commit names only its own paths. Nothing needed a halt.

1. **`01b7eb3`: code hygiene (rule 14).**
   - **Visibility:** `pub(crate)` is the default in all six crates. Bare `pub` is left only where another crate, or a crate's own integration tests, uses the item.
   - **Fixtures:** they leave `api` for a `test-fixtures` feature that only dev-dependencies enable:
     - cad-board: `plate`, `plate_declared`, `PAD_EULER`, `HOLE_EULER` and `hole_footprint`, now under `api::fixtures`.
     - cad-lower: `Sketch::rectangle` and `Sketch::circle`.
   - **Accessors:** methods replace the public fields of the structs that are not plain records:
     - cad-board: `Frame`, `Interface`, `Pattern`, `ElementSet`.
     - cad-vocab: `Profile`, `Program` and its items, `Report`, `Read`, `Token`.
     - cad-engine: `Outcome`.

     Constructors were added where another crate builds one: `Frame::at`, `Interface::new`, `Pattern::new`, `Profile::placed` and `Report::into_board`.
   - **Dead code:** removed, or `#[cfg(test)]` where only tests use it.
   - **Ratchet:** `scripts/check-public-api-ratchet.sh` and `scripts/update-public-api-baselines.sh`, with the shared `scripts/public-api-lib.sh`. The shape is the CA repo's; no code was copied.
   - **Baselines:** `public-api/<crate>.txt` and `public-api/budgets.txt`, snapshotted after the clean-out.
2. **`ad3dba3`: rulings 1, 3 and 6.**
   - **Ruling 1, frame origin:** a face's frame origin is the centre of its outer boundary. The report now carries `OuterWire.CenterOfMass` per face (`FaceInfo.boundary`). A hole in the face no longer moves the frame. `centre-of` stays the centre of mass, and its gloss says so.
   - **Ruling 3, datum in a sketch:** `axis-through` or `plane-at` inside an open sketch is C0048 (`DatumInSketch`: datum words are not sketch words).
   - **Ruling 6, bolt layouts:**
     - **`bolt-circle`:** `:count off`, `:pcd Ø…`, equally spaced, with an optional `:at … deg` for the first hole.
     - **`bolt-pattern`:** `:count`, `:across` and `:by`.
     - **The example:** `examples/spindle-housing-interfaces.cad` now offers `feet` as a `bolt-pattern`.
     - **New tests:** a bolt-circle on six polar bolts, and a wrong pcd and a wrong angle that each fail naming the interface.
3. **`ca98c69`: rulings 4 and 5.**
   - **Ruling 4, dress-up footprints:** a fillet or chamfer records a footprint: the box round each edge it dresses, grown by its radius or size. A later cut that meets it is `NeedsRehearsal` naming the dress-up.
   - **Ruling 5, interfaces at the tip:** interfaces are resolved and checked at the tip after every run (`resolve_at`), whatever cursor `expose` ran at. One the tip has lost is listed as Lost, with why.
4. **`ad8419e`: Law 12 in the runtime.**
   - **Typed unknowns:** `? mm`, `? deg` and `Ø? mm` are typed unknowns of their unit; `?mm` and `Ø?mm` work too. Each type-checks wherever a value of its type goes.
   - **The board:** it holds each as Pending with a `Query { node, missing, kind }`, and what is built on it waits on it.
   - **The ledgers:**
     - **Euler:** carries a value symbolically on the node that holds it, where the delta does not depend on it (a pad's length, a fillet's radius, a chamfer's size). Elsewhere the step is `Gap::NeedsValue`.
     - **DoF:** counts a constraint whatever its value.
   - **Pending(query):** this is the fourth resolution state. It applies to a reference into anything that waits, to a datum made from a pending face, and to a `tbd` part.
   - **`tbd part :as <name>`:** a placeholder part. It exposes interfaces by kind and nominal only.
   - **`check`:** lists every query: its node, what is missing, its kind, what fills it, and what it blocks.
   - **`build`:** builds and verifies everything before the first step that waits, and reports the rest as `Status::Partial`, not failed.
   - **MCP:** `legal_moves` at a cursor inside a hole names what would fill it, and the new `queries(path)` tool lists the holes.

## Files

**Step 1: code hygiene.**
- Every `crates/*/src/*.rs`.
- `crates/cad-board/Cargo.toml` and `crates/cad-lower/Cargo.toml` (the `test-fixtures` feature).
- `crates/cad-vocab/Cargo.toml` and `crates/cad-freecad/Cargo.toml` (dev-dependencies that enable it).
- Tests adjusted to accessors: `crates/*/tests/*.rs`. In `cad-lower/tests/lower.rs`, two tests no longer build a `Program` by hand; they use checked programs.
- `scripts/check-all.sh` (runs the ratchet).
- New scripts: `scripts/check-public-api-ratchet.sh`, `scripts/update-public-api-baselines.sh`, `scripts/public-api-lib.sh`.
- New baselines: `public-api/{cad-board,cad-vocab,cad-lower,cad-freecad,cad-engine,cad-mcp}.txt` and `public-api/budgets.txt`.

**Step 2: rulings 1, 3, 6.**
- cad-board: `frame.rs`, `topology.rs` (`FaceInfo.boundary`), `interface.rs` (`Layout`, `on_circle`, `on_rectangle`), `board.rs` (`cut_root`), `select.rs` (`walls-of` of a pattern).
- cad-freecad: `emit.rs`, `topology.rs`, and the regenerated `tests/golden/plate.py`.
- cad-vocab: `check.rs`, `problem.rs` (C0048), `types.rs`, `lexicon.dsl`.
- `examples/spindle-housing-interfaces.cad`.
- Tests: `crates/cad-engine/tests/frames.rs` and `crates/cad-engine/tests/interfaces.rs`.

**Step 3: rulings 4, 5.**
- cad-board: `footprint.rs` (`of_edges`), `board.rs` (`set_dress_footprint`, the interface tip state), `select.rs` (`resolve_at`).
- `crates/cad-vocab/src/check.rs` (`resolve_interfaces`).
- `crates/cad-engine/src/outcome.rs`.
- Tests: `crates/cad-engine/tests/{footprints,interfaces}.rs`.

**Step 4: Law 12.**
- cad-board: `reference.rs` (`Query`, `Resolution::Pending`, `Rebind::Pending`), `delta.rs` (`Gap::NeedsValue`), `board.rs` (the pending table, waits, parts, `acted_on`), `select.rs` (`RefExpr::Tbd`, `Pending` at the top of `resolve_at`).
- cad-vocab: `reader.rs` (`?`), `types.rs` (`Literal.value: Option<f64>`, `Ty::Part`), `lexicon.rs` (several `:also-inputs` sets, `Op::Tbd`), `lexicon.dsl` (`tbd`; `expose` takes a part), `problem.rs` (C0049, `NamedWhy::NotForTbd`), `check.rs` (pending values, queries, `tbd`).
- `crates/cad-lower/src/lower.rs`: `lower_prefix` lowers a determined prefix of an incomplete program.
- cad-engine: `build.rs` (partial build) and `outcome.rs` (`Status::Partial`, `queries`).
- cad-mcp: `server.rs` (the `queries` tool; `legal_moves` with `fills`), `answer.rs`, `lib.rs`.
- `docs/zed-context-server.md`.
- Tests: the new `crates/cad-engine/tests/holes.rs`; `crates/cad-mcp/tests/stdio.rs`; and new unit tests in `check.rs` and `reader.rs`.

## Tests

- **Gate:** `scripts/check-all.sh` was green at every commit, with fmt, clippy `-D warnings`, tests in debug and release, and the ratchet.
- **Final ratchet line:** `cad-board 141/141 cad-engine 19/19 cad-freecad 7/7 cad-lower 3/3 cad-mcp 8/8 cad-vocab 58/58`.
- **Test counts:** debug and release agree at every step; none ignored.

  | Step | Tests | Added |
  | --- | --- | --- |
  | Before (`79edfa8`) | 383 | |
  | Step 1 | 383 | none; behaviour unchanged |
  | Step 2 | 388 | 5 |
  | Step 3 | 390 | 2 |
  | Step 4 | 400 | 10 |

**Before and after: the public surface per crate.**

How each column was counted:
- **Items:** lines of `cargo public-api -ss` (blanket and auto-trait impls omitted), less the `StructuralPartialEq` markers.
- **Names:** items directly under `api`.
- **Fields:** public fields of public structs (enum-variant fields not counted).
- **Fns:** hand-written functions: free functions and inherent methods, not a trait's.

| Crate | Before `79edfa8` (items / names / fields / fns) | After step 1, the baseline (items / names / fields / fns) | At HEAD (items / names / fields / fns) |
| --- | --- | --- | --- |
| cad-board | 1201 / 103 / 52 / 150 | 1127 / 92 / 25 / 128 | 1191 / 96 / 29 / 141 |
| cad-vocab | 617 / 44 / 77 / 49 | 478 / 38 / 17 / 57 | 500 / 39 / 23 / 58 |
| cad-lower | 231 / 15 / 20 / 5 | 228 / 15 / 20 / 3 | 228 / 15 / 20 / 3 |
| cad-freecad | 47 / 11 / 9 / 7 | 46 / 10 / 9 / 7 | 46 / 10 / 9 / 7 |
| cad-engine | 146 / 15 / 33 / 5 | 147 / 15 / 20 / 18 | 149 / 15 / 20 / 19 |
| cad-mcp | 23 / 1 / 0 / 7 | 23 / 1 / 0 / 7 | 24 / 1 / 0 / 8 |
| **Total** | **2265 / 189 / 191 / 223** | **2049 / 171 / 91 / 220** | **2138 / 176 / 101 / 236** |

- **The fields that remain public are plain records:**
  - **cad-board:** `Euler`, `Facts`, `Shape`, `EdgeInfo`, `FaceInfo`, `Footprint`, `Mismatch`, `Query`.
  - **cad-vocab:** `Loc`, `Problem`, `ErroredSketch`, `Oracle`, `Vocab`, `QueryItem`.
  - **cad-lower:** the document model.
  - **cad-freecad:** `Counts`, `Frame`.
  - **cad-engine:** the `*Facts` records, `Move`, `SketchDof`.
- **Budget raises:** every raise after step 1 is a line in `public-api/budgets.txt` with its reason.
- **Mutation check:** the ratchet fails when a `pub fn` is added unreviewed, on both the baseline diff and the budget.

**What the new tests show:**
- **Frame origin (step 2):** with a Ø8 hole off-centre in the top face, the frame of a sketch on that face is identical to the frame without the hole, at origin (60, 40, 60). Under the old rule (centre of mass) the same test fails with origin (60.2424, 40.1515, 60).
- **Datum in a sketch:** `datum_words_are_not_sketch_words` covers C0048 for both words; the sketch stays open and closes.
- **Bolt-circle:** six Ø6 polar bolts expose as a bolt-circle (count 6, pcd Ø60, first hole at 0°), Resolved to six walls. Three wrong declarations each fail naming the interface:
  - pcd Ø64: "on a Ø64 pitch circle" vs "on a Ø60 pitch circle".
  - `:at 30 deg`: "equally spaced, the first at 30°".
  - `:across`/`:by` on a bolt-circle: refused, and `:pcd` is reported missing.
- **Pitch circle and rectangle (unit tests):** `on_circle` and `on_rectangle` pass, kernel-free.
- **Dress-up footprints (step 3):**
  - A Ø3 hole at (2, 2) into the 5 mm corner fillet is settled by the kernel, and the board names `corners` as the crossing.
  - At (12, 12) the hole is predicted and the kernel agrees.
  - Mutation: with dress-ups dropped from the crossing candidates, the into-the-fillet case fails. The kernel then contradicts the prediction.
- **Interfaces at the tip:** the bore is exposed and then opened out by a later Ø50 cut. The bore is listed Lost: "lost: nothing in the shape matches (made from `bored`)". A later dowel hole leaves `bore` and `top` Resolved at the tip.
- **Law 12 (step 4):**
  - **`check`:** the housing with `centre-of Ø? mm circle` checks clean with one query:
    - node `centre`, "the diameter of circle 1 in sketch `centre`", kind `diameter`, fills `Ø<n> mm`, at 7:26;
    - it blocks `bored`, `holes`, `corners`, `lead-in`, `bore`, `top` and `feet`.
  - **`build`:** `Partial` with no failures. `block` is built and Predicted, volume 576000. Every interface is unresolved; `bore` reads "pending: the diameter of circle 1 in sketch `centre` (`centre`)".
  - **Filled in:** with Ø40 the build is `Built` with no queries, volume 487186.5705.
  - **`? mm` pad:** its Euler is predicted as `PAD_EULER` (carried symbolically), and the hole through it is `NeedsValue`.
  - **`Ø? mm` circle:** DoF 0 and the sketch Consumed; its pocket is `NeedsValue`.
  - **`?` anywhere else:** in `:at`, a depth, a fillet radius, `:spacing`, a `plane-at` offset, an interface `:nominal` and a bolt-circle `:at ? deg`, each is a query with no problem. A sketch on a pending plane is listed under the plane's one query.
  - **`tbd` part:** checks clean; its interface `cap-bore` is Pending ("pending: the part itself…", reference `bearing-cap (tbd)`). `:fit` on a tbd part is refused (`NotForTbd`), and `tbd gearbox` is C0049.
  - **MCP:**
    - `queries` lists the bore query and the cover.
    - `check` is ok with no diagnostics.
    - `legal_moves` at cursor `bore` gives `fills` with `Ø<n> mm`; at cursor `cover` it gives `xy`, `sketch`, `pad`.
    - `build` is `partial`, building only `plate` (volume 8000).
  - **Reader:** `? mm`, `Ø? mm`, `?deg` and `Ø?mm` read as unknowns; a bare `?` is a BareNumber.

## Deviations

1. **The plain-record line (rule 14).** Fields became accessors where a struct carries an invariant, a derived count or a board-owned identity:
   - `Frame` (orthonormal axes);
   - `Report` and `Outcome` (`unpredicted`, `settled` and `status` derive from the rest);
   - `Program` (`complete`) and its items;
   - `Interface`, `Pattern` and `ElementSet` (names parallel to faces);
   - `Profile`, `Read`, `Token`.

   Kernel reports, geometry values, the document model and the `*Facts` records stay plain. This is my reading of "plain records (kinds enums, Vec3, Mm, the Euler tuple)".
2. **What stays nameable in `api`.** Some types no other crate names are still reached through public signatures: `Candidates`, `Delta`, `Loc`, `Missing`, `NamedWhy`, `LexiconError`, `Misplaced`, `KernelFacts`, `DatumItem`, `Select`, `Token`. They stay in `api`; dropping them would leave them reachable but unnameable.
   - **Demoted:** the unused ones reached through no public signature became `pub(crate)`: `ElementId`, `TOL`, `UP`, `FREECADCMD`, `Entry`, `Op`, `Refusal`, `Param`, `Signature`, `Terminator`, `Unit`.
   - **Kept on purpose:** the kinds tables (`ALL` and the rest) and `AssemblyDof` stay `pub` though only cad-board's tests use them. They are the T1 gate's catalogue and third ledger, and appendix B's generator will read them.
3. **The surface is measured with default features.** `api::fixtures` exists under `cfg(any(test, feature = "test-fixtures"))` and is not in the baseline. A fixture change is therefore not ratcheted; it is caught only by the tests that use it.
4. **The outer boundary's centre is `OuterWire.CenterOfMass`:** the wire's centre, weighted by length.
   - **Why:** it is a property the report reads, so the emitted Python only reads it (Law 3).
   - **The difference:** it equals the area centroid of the outline for rectangles and circles, and may differ for an irregular outline (OQ3).
5. **`walls-of` of a pattern of a pocket is every copy's wall, the source's included**, through patterns of patterns (`Board::cut_root`). The bolt-circle test needed it; it follows cad-ref-002 ruling 6 (instances are sets).
6. **Bolt layouts.**
   - **Required values:** `:count` and `:pcd` are required for a bolt-circle, and `:count`, `:across` and `:by` for a bolt-pattern. I read the ruling's "takes" as required.
   - **The angle:** `:at` is measured counter-clockwise from u of the plane square to the holes' axis, with the axis signed positive: +x for holes along z.
   - **Messages:** sizes in mismatch messages are rounded to 1e-4 mm.
7. **The footprint is per dressed edge**, not one box round them all. The ruling reads "the bounding box of the edges they dress". One box round the four vertical corner edges is the whole block, so every later cut would cross the fillet. Each edge's box, grown by the radius or size, is still conservative.
8. **An interface Lost at the tip is listed, not failed.** It is `resolved: false` with the Lost reason, and the build stays `Built`. A kind or size mismatch is still error C0047, now found at the tip and reported at the `expose`. See OQ1.
9. **Symbolic carry covers only the node that holds the value:** a pad's length, a fillet's radius, a chamfer's size. Everything built on a pending node is `NeedsValue`, even where its delta may not depend on the value, such as a through hole in a pad of `?` length. This is conservative and never a guess (OQ2).
10. **A step that waits on a query is not a warning, and not counted in `unpredicted`.** It is listed under its query's `blocks`, so "checks clean" holds. A stray `NeedsValue` gap is likewise silent.
11. **The `tbd` word.** `tbd`'s name operand must be `part` (C0049 otherwise).
    - **A new stack type:** `part` (`Ty::Part`), a handle for a placeholder part.
    - **A third input set for `expose`:** `:also-inputs` now accepts several sets, `[[(site edges)] [(site part)]]`.
    - **What a tbd interface takes:** `:kind` and `:nominal` only; `:fit` and the bolt values are refused with `NamedWhy::NotForTbd`.
    - **The V&S stack-types paragraph:** it does not yet list `part`. That is the owner's document to amend (OQ5).
12. **A build whose only queries are `tbd` parts is `Built`.** Nothing in the part's own history waits. `Partial` means a step of the history was not built (OQ4).
13. **The node of a datum's query.** When a sketch is drawn on a datum plane whose offset is `?`, the query's node is the datum's name and it is listed once. The board holds it on the sketch, since datums are not history nodes.
14. **`? off`, an unknown count, is accepted.** The reader takes `?` for every unit; a `:count ? off` on a pattern is a query.
15. **What `fills` lists:** a literal template of the kind's unit, plus the lexicon words whose outputs are of that kind. For a part, it is the words that draw one, chosen by op: `xy`, `sketch`, `pad`.
16. **`lower_prefix` lowers a determined prefix of an incomplete program**, checking that the prefix matches the board's first nodes. `lower` still refuses an incomplete program.
17. **No new `examples/*.cad` for a design with holes.** The examples are the conformance suite of designs that build. The hole tests take `spindle-housing-interfaces.cad` and replace its Ø40.
18. **`legal_moves` takes a `tbd` part's name as a cursor.** It is not a history node; the moves are those at the end, plus `fills`.

## Open questions

1. Should an interface Lost at the tip fail the build, or be a warning, rather than only be listed Lost?
2. Should the symbolic carry go downstream: a per-reaction note of which numbers a delta depends on? For example, a through hole in a pad of `?` length has a known delta. Or should all downstream steps stay `NeedsValue`?
3. Should the frame origin be the outer wire's centre of mass (now) or the outline's area centroid? They differ only for irregular outlines.
4. Should a build whose only open questions are `tbd` parts report `Partial` rather than `Built`?
5. Should the V&S be amended for:
   - the `part` stack type;
   - several `:also-inputs` sets;
   - the query's shape (node, missing, kind, blocks, fills)?
6. Should `check` also surface each query as an editor diagnostic (info or hint), so Zed shows the holes inline? They are now listed only in `queries`.

## R/T

open questions raised 6 · halt no · A.12 bumps 0 · Appendix B checks 0. Tranche T2 running total: cad-t2-000 4 · cad-ref-001 6 · cad-ref-002 6 · cad-ref-003 6 · cad-ref-004 6.

## INV

Not applicable: no money and no universe in this tranche.
