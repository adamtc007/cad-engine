# cad-vocab-002

## ID
cad-vocab-002 · branch `main` · HEAD `596743a` (code; this receipt is uncommitted in the worktree) · pushed: no · parent: EOP-DISPATCH-CAD-T1 item T1.3, tranche T1.
First step done as given: the gate passed and `7108cd2` committed ("rulings on cad-vocab-001-R2; T1.2 closed; receipt filed"). One commit per numbered step, each on a green gate: step 1 `36fcfac`, step 2 `bac3c5f`, step 3 `e975f9a`, step 4 `270c4dd`, step 5 `6eaa8f4`; then `b359f3b` (Cargo.lock, Deviation 14) and `596743a` (tolerance, Deviation 12).

## Done
1. Operands are postfix and read ahead; labels are unique (`NameRequired`); `:as` binds the result; `origin` pushes a Point2 and `at` builds one; `rect ( point2 w h -- )`, `circle ( point2 d -- )`; `Anchor` is gone. `examples/plate.cad` is the text in the prompt and still checks clean, strictly `==` `plate()`.
2. A sketch holds an outline and its holes (`Vec<ProfileShape>` on the board); a rectangle with two circles pads to one solid with two through holes. 3. `cad_lower::lower(&Board, &Program)` lowers the checked plate to the typed model, with every constraint value taken from the tokens. 4. The plate runs from source through the kernel and its counts equal the board's predictions. 5. The `LocalOp` and `Transform` deltas were rehearsed against the kernel: both are correct.

## Files
- `crates/cad-board/src/{board,delta,plate}.rs`: `add_profile`, `profiles`, holes in `postcondition`; `Step::InteriorThrough`; `Gap::ManyProfiles`; verified notes on `LocalOp` and `Transform`
- `crates/cad-vocab/src/{check,lexicon,lexicon.dsl,problem,types,lib}.rs`, new `geom.rs` and `program.rs`; `tests/plate.rs` (the reader is unchanged since T1.2-R2)
- `crates/cad-lower/src/{lower,model,emit,lib}.rs` (`lower.rs` new), `tests/lower.rs`, `tests/golden/plate.py`, `Cargo.toml`
- `crates/cad-freecad/src/{counts,lib}.rs`, `tests/{from_source,rehearsal,roundtrip}.rs`, `Cargo.toml`
- `examples/plate.cad`; `Cargo.lock`

## Tests
- `scripts/check-all.sh` exited 0 (`check-all: green`) for every commit, unpiped and `&&`-chained: fmt, clippy `-D warnings`, debug and release.
- At HEAD, debug and release alike: cad-board 71; cad-vocab 110 unit + 8 integration; cad-lower 12; cad-freecad 3 unit + 2 round-trip (T0) + 4 `from_source` + 4 `rehearsal`; 0 failed, 0 ignored. The kernel tests run FreeCAD 1.1.4 headless (about 0.3–0.7 s each).
- **Recorded Euler counts** (V, E, F, L=wires, S, G; G derived by Euler–Poincaré from the kernel's counts):
  - Step 2, derived by hand from the box (8,12,6,6,1,0) plus one cut of (2,3,1,3,0,1) per hole, asserted on the board: rectangle with two circles **(12,18,8,12,1,2)**; rectangle with a rectangular hole (16,24,10,12,1,1); circle with a circle inside (4,6,4,6,1,1).
  - Step 4, reported by the kernel for the sources, each equal to the board's prediction: Pad (8,12,6,6,1,0); Hole (10,15,7,9,1,1); two-hole slab **(12,18,8,12,1,2)**; frame (16,24,10,12,1,1); tube (4,6,4,6,1,1). Plate volume 8000 − 250π to 1e-3, bounding box 40, 20, 10, both sketches fully constrained, features `ok`, one valid solid. Two-hole volume 8000 − 180π to 1e-3.
  - Step 5, reported by the kernel on the plate with a hole (10,15,7,9,1,1): one filleted edge (`Edge8`, a vertical corner, radius 2 mm) → (12,18,8,10,1,1), which is `LocalOp`'s (+2,+3,+1,+1); two isolated edges (`Edge1`, `Edge8`) → (14,21,9,11,1,1), twice that; edges meeting at a vertex (`Edge8`, `Edge10`) → (13,20,9,11,1,1), which the isolated delta does **not** predict (it says (14,21,9,11,1,1)); 2× linear pattern of the hole, 16 mm apart → (12,18,8,12,1,2), which is `Transform`'s `Boolean cut × (instances − 1)`. No delta needed correcting; the isolated-edge assumption is now stated in the doc comment as a limit the kernel confirms.
- **Golden script** (`crates/cad-lower/tests/golden/plate.py`, byte-stable; regenerate with `CAD_UPDATE_GOLDEN=1`). Reviewed; the lines are, in order: 5 header lines (`import … ; V = App.Vector ; doc = App.newDocument('rt') ; body = doc.addObject('PartDesign::Body','Plate') ; xy = [f for f in body.Origin.OriginFeatures if f.Role == 'XY_Plane'][0] ; sk = []`); sketch `Outline`: attach to `xy`, `AttachmentOffset V(0,0,0.0)`, four `Part.LineSegment` from (0,0) to (40,20), constraints `Coincident ×4`, `Horizontal 0,2`, `Vertical 1,3`, `Coincident(-1,1,0,1)` (the corner on the origin), `DistanceX 0 40.0`, `DistanceY 1 20.0`; sketch `Bore`: `AttachmentOffset V(0,0,10.0)`, `Part.Circle(V(12.0,10.0,0),V(0,0,1),5.0)`, constraints `Diameter 0 10.0`, `DistanceX(-1,1,0,3,12.0)`, `DistanceY(-1,1,0,3,10.0)`; `Pad` (`Profile = sk[0]`, `Length = 10.0`); `Hole` (`Pocket`, `Profile = sk[1]`, `Type = 'ThroughAll'`); `doc.recompute()`; the report block (T0's, plus per feature `state`, then `vertices`, `edges`, `faces`, `wires`, `shells`, `solids` as `len(sh.…)`); `body.valid/solids/volume/bbox`; `doc.saveAs`, `Import.export`, `R('done', True)`. The numbers that reach the kernel are exactly the tokens: 40.0, 20.0, 10.0 (pad and offset), 10.0 (the diameter, not halved), 12.0, 10.0. The only derived numbers are the starting geometry (the rectangle's far corners, the circle's initial radius 5.0), which the solver moves.
- Mutation check (red proven), by step: 1 duplicate labels allowed, `:as` binds nothing, name read after named values: 1, 1 and 5+ tests fail. 2 holes need not be inside, board ignores holes on a pad, pocket with holes predicted anyway: each fails (several tests, 1, 1). 3 diameter halved on the way, board/program mismatch unchecked: 3 and 1 fail. Steps 4 and 5 are tested against the kernel; the red cases are `a_prediction_against_the_wrong_facts_differs` and `edges_that_share_a_vertex_are_not_covered_by_the_delta`. Restored byte-identical each time.
- No review rounds run.

## Deviations
1. **`lower` returns `Result<Body, LowerError>`,** not `Body`. Reason: it refuses a program with an error, a board and program that disagree, a sketch the board does not hold as fully constrained, an unbuilt feature, a feature kind with no lowering, and a name clash; each a typed reason (Law 5).
2. **The `Program` (the reader's retained numbers) is built by the checker and lives in `cad-vocab`** (`Report.program`); `cad-lower` now depends on `cad-board` and `cad-vocab`. Each item carries the label of its board node. Reason: the numbers exist only while the stack is executed symbolically.
3. **`cad-lower`'s model owns its names (`String`),** the body is named `Part` unless renamed, and object names are made safe (`.` → `_`: `Left.b` is `Left_b`). Reason: scoped labels (ruling 6). The T0 round-trip test was updated to match.
4. **`Cons::Diameter` is new,** so the diameter reaches the kernel as written. The starting geometry is derived in Rust (the rectangle's corners, the circle's radius = d/2): those are guesses for the solver, not constraint values.
5. **A point on exactly one axis has no lowering** (`PointOnOneAxis`): a zero distance constraint is invalid and the alternative (a point-on-axis constraint) is not built. Explicit gap, Law 8.
6. **A sketch is an outline and its holes.** The first profile is the outline; each later one must lie strictly inside it and apart from the other holes (`ProfileOutside`, `ProfilesOverlap`); a second outline (an island) is refused. Reason: the board cannot tell a hole from an island, and the counts differ. This is the one place the checker uses the numbers (V&S says it verifies kinds, never numbers); the predictions are wrong without it. A pocket by a sketch with holes is `Gap::ManyProfiles` (an island may stand), reported unpredicted.
7. **`Step::InteriorThrough`** (a hole in the swept outline) is new in the board; so is `Gap::ManyProfiles`.
8. **`:as` on a definition binds its result only if it has exactly one output;** with none or several it only prefixes the inner names. A default label (the word) binds no name. Failed calls expand under a placeholder scope `_1`, `_2`, … so one mistake reports once.
9. **A refusal of `pad`/`pocket` by the board is not reported when an operand is already poisoned by a reported error** (cascade control). `SecondProfile` (C0028) is retired; `ProfileOutside` is C0037 and `ProfilesOverlap` C0038.
10. **`Fillet` and `LinearPattern` are in the typed model and the emitter for rehearsal only:** explicit kernel edge names (`Edge8` etc., FreeCAD 1.1.4 numbering, found by probing the plate), referenced by object name; not lowered from the board and not words. The rehearsal reports a changed numbering as a mismatch, not silently.
11. **Rule 8: `cad-lower` still holds the emitter,** so Python text and the kernel's name stay in that crate (T0's structure, the V&S status paragraph); the new emitted lines (`PartDesign::Fillet`, `doc.getObject`) are there too. `cad-board`, `cad-vocab` and the example name the kernel only in comments and in the crate descriptions (the rule exempts comments). Open question 1.
12. **Containment margin is 1e-7 mm (the kernel's coincidence tolerance),** not 1e-9, after I noticed it was tighter than the kernel can tell (`596743a`).
13. **The "no logic" test covers the building half of the script** (before `doc.recompute()`), with T0's one lookup (`xy = [f for f … if f.Role …]`) exempted by name; the report half is T0's, with its loop and comprehension, plus `len()` calls.
14. **`Cargo.lock` was not staged in steps 4 and 5** (my `git add` was scoped to `crates`); the gate ran on the modified lock and passed. Committed as `b359f3b`.
15. Tests were written with the code (convention), as before. The `LocalOp` and `Transform` doc comments now say what was verified, on what, and where.

## Open questions
1. Rule 8 and the emitter: should the Python emitter move into `cad-freecad`, leaving `cad-lower` with the typed model and `lower` (so only one crate names the kernel)?
2. The rehearsal features (`Fillet`, `LinearPattern`) select edges by kernel number, which is what the DSL exists to avoid. Is T2 (named references) the item that gives them words, and until then do they stay rehearsal-only?
3. A point on one axis: lower it with a point-on-axis constraint (a new `Cons`) in T1, or leave the gap?
4. `Value::Solid` carries no node id, so `:as hole` binds a name that pushes a solid with no identity. Add the `NodeId` when the first word consumes a solid (T2)?
5. A multi-profile pad onto an existing solid is still `NeedsRehearsal`. Should the kernel facts of such a rehearsal be recorded back on the board so the next word can proceed (the loop in "Planning and rehearsal"), and which item builds that?

## R/T
Open questions raised: 5 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0 · tranche T1 running total: 27 open questions, 0 halts.

## INV
Not applicable: T1.3 touches neither the money nor the universe.
