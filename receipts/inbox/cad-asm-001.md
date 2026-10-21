## ID

cad-asm-001 · branch `main` · HEAD `4cb77af` (five step commits on `09f716e`, the owner's interleaved) · pushed: no · parent: EOP-DISPATCH-CAD-T3 item **T3.1** (parts as units), tranche T3.

This receipt answers the rulings on cad-asm-000: ruling 6 (worker stderr) and ruling 7 (parts as units).

The prompt named HEAD `c26f03b`. That commit is an earlier, unreachable version of the owner's commit `09f716e` ("rulings on cad-asm-000 … T3.1 opened"), and it lacks the T3 dispatch, so the work stands on `09f716e`.

## Done

| Step | Commit | What |
| --- | --- | --- |
| 1 | `a432360` | **The worker's stderr**, captured per round into the report (`kernel.stderr`, `KernelFacts.stderr`, the MCP `stderr`). A failing round's `Incomplete` carries it with stdout, as the per-run path does. |
| 2 | `9f695bb` | **Parts as units.** `part "<file>" :as <name>` builds the file as its own design into its own document. Only its recorded facts come onto the assembly board: name, source hash, envelope, volume, and each interface with kind, nominal, fit and resolved geometry in the part's frame. `housing top-of` is C0062. `tbd part … :envelope Ø50 mm 300 mm`, or three lengths for a box. |
| 3 | `c1101cd` | **Instances.** `instance :as`, and `place :at x y z :rotate axis angle`. Lowered to the assembly's own document: one `App::Link` per instance, to the part's body in its own document (cross-document), to a `tbd` part's placeholder (`Part::Box` or `Part::Cylinder`), or to nothing. Each link's box and volume, and the count and total volume, are read back. The board predicts each and refuses a mismatch. |
| 4 | `f8e7059` | **The assembly's ledgers.** The DoF ledger is 6 per instance with no mates, from the existing `AssemblyDof` and mate table, and is reported. Interference is reported per pair as the kernel's common volume; the board does not predict it. |
| 5 | `4cb77af` | **Example and MCP.** `examples/bearing-cap.cad` (new, made) and `examples/headstock-parts.cad`. MCP `build` and `interfaces` build from the file; `build` answers carry instances, and `interfaces` lists the parts' interfaces. |

**No halt.**
- **Cross-document `App::Link`:** it can be made headless without Python logic. The one requirement is an order: FreeCAD 1.1.4 refuses a link from an unsaved document ("Owner document not saved"), so the assembly document is saved before its links are added. Prototyped first; reopened in a fresh process, the links resolve.
- **A part's facts:** they are brought over from its own build's last round (its board and the shapes it reported). Its history is never re-read.

**The headstock** (release, this Mac, 0.71 s):
- **Check and status:** checks clean, and builds **Partial** (the tbd spindle is its one query).
- **Instances:** 4.
- **Volume:** 731,455.6007 mm³ in all. That is the housing's 487,186.5705 plus two caps at 122,134.5151 each, every one equal to that part built alone. The spindle's envelope is no part's volume (Law 12), so it is not summed.
- **DoF:** 24 (4 × 6, nothing mated or grounded).
- **Interference:** 6 pairs, none interfering.
- **Byte stability:** its four documents (the assembly's, the placeholder's, each part's own) are byte-stable.

## Files

| Commit | Paths |
| --- | --- |
| `a432360` (1) | cad-freecad `worker.rs`, `run.rs`; cad-engine `outcome.rs`, `build.rs`, `tests/worker.rs`; cad-mcp `answer.rs`; `docs/zed-context-server.md`; `public-api/cad-engine.txt` |
| `9f695bb` (2) | **New:** cad-board `assembly.rs`; cad-engine `assembly.rs`, `parts.rs`, `tests/parts.rs`; cad-vocab `tests/parts.rs`.<br>**Changed:** cad-board `board.rs`, `lib.rs`; cad-vocab `check.rs`, `lexicon.dsl`, `lexicon.rs`, `lib.rs`, `problem.rs`, `types.rs`; cad-engine `build.rs`, `lib.rs`, `outcome.rs`; cad-freecad `emit.rs` (`body.bounds`), `tests/golden/plate.py`; cad-mcp `answer.rs`, `tests/stdio.rs`; `public-api/*`, `budgets.txt` |
| `c1101cd` (3) | **New:** cad-lower `assembly.rs`; cad-engine `tests/instances.rs`.<br>**Changed:** cad-board `assembly.rs`, `board.rs`, `lib.rs`; cad-vocab `check.rs`, `lexicon.dsl`, `lexicon.rs`, `problem.rs`, `types.rs`, `tests/parts.rs`; cad-lower `lib.rs`, `lower.rs`; cad-freecad `emit.rs`, `run.rs`, `worker.rs`, `substrate.rs` (RECIPES; cache re-probe), `lib.rs`; cad-engine `assembly.rs`, `build.rs`, `kernel.rs`, `lib.rs`, `outcome.rs`, `tests/common/mod.rs` (XLink stamp); cad-mcp `answer.rs`, `tests/stdio.rs`; `substrate/1.1.4.json` (three types added); V&S Appendix A (generated recipe table, three rows); `public-api/*`, `budgets.txt` |
| `f8e7059` (4) | cad-board `assembly.rs`, `board.rs`, `ledger.rs`; cad-engine `assembly.rs`, `lib.rs`, `outcome.rs`, `tests/instances.rs`, `tests/parts.rs`; cad-freecad `emit.rs`; cad-lower `assembly.rs`; cad-vocab `check.rs`, `tests/parts.rs`; `public-api/budgets.txt` (rewritten one line per crate), `cad-board.txt`, `cad-engine.txt` |
| `4cb77af` (5) | **New:** `examples/bearing-cap.cad`, `examples/headstock-parts.cad`, cad-engine `tests/headstock.rs`.<br>**Changed:** cad-engine `examples/conformance.rs`; `conformance/1.1.4.facts`; cad-mcp `answer.rs`, `server.rs`, `tests/stdio.rs`; `docs/zed-context-server.md` |

Under `docs/eop/`, only Appendix A's generated recipe table changed, regenerated by `scripts/substrate-map.py`. `AGENTS.md` was not touched. The owner's commits interleaved with mine (`8522386`, `c0d4a42`, `8091d04`, `883f2fd`) were not swept into any of my commits; each of mine names its paths.

## Tests

- **Gate:** `scripts/check-all.sh` green at every step and at HEAD.
- **Test counts at HEAD,** debug and release alike: **509 passed, 0 failed, 3 ignored** (the GUI three). That is 32 more than cad-asm-000's 477.
- **GUI mode ran: yes.** `FREECAD_GUI=1 cargo test -p cad-freecad --test render`: 3 passed, after step 5.
- **Ratchet line at HEAD:**
  > roots are `pub mod api` only; surfaces equal their baselines; fns within budget (cad-board 264/264 cad-engine 32/32 cad-freecad 16/16 cad-lower 5/5 cad-mcp 10/10 cad-vocab 61/61)

  Budget raises, from cad-asm-000's values:

  | Crate | Before | After | Where it came from |
  | --- | --- | --- | --- |
  | cad-board | 236 | 264 | step 2 +5, step 3 +7, step 4 +16 |
  | cad-engine | 27 | 32 | `build_file`, `build_file_with`, `Outcome::instances`, `Outcome::assembly`, `Kernel::run_assembly` |
  | cad-freecad | 14 | 16 | `run_assembly`, `Session::run_assembly` |
  | cad-lower | 4 | 5 | `lower_assembly` |
  | cad-vocab | 59 | 61 | `check_assembly`, `Report::part_files` |

  cad-board's step 4 +16 is two new functions plus 14 accessors for rule 14 as amended (see Deviations). `budgets.txt` is one line per crate since step 4, with the history in the commit messages.
- **Conformance:** `scripts/conformance.sh` says 11 examples, 0 facts differ from 1.1.4.
  - **Re-recorded** in step 5. The two new examples' facts were added. The header's set and chain hashes moved with the grown recipe table. Nothing else moved: before recording, all 131 differing facts were the two new examples'.
  - **Byte stability:** `--repeat 3` says byte-stable: yes.
- **`scripts/substrate-map.py --check`:** current after the regeneration.
- **Red then green (new tests):**
  - **Worker** (stand-ins and the real one): each request's stderr is its own; an unfinished line; no end marker is a protocol error; fd-2 output is in the report; a failing round's `Incomplete` carries it. The per-run path likewise, and the engine's builds carry it.
  - **Checker** (`cad-vocab/tests/parts.rs`, 7 tests):
    - a part on the board by its file and name, with no facts at check;
    - its facts when they are given;
    - C0062 for `top-of`, `walls-of`, `edges-of`, `sketch`, and `expose` of a made part, and for an instance;
    - C0061 and C0036;
    - both envelopes, and five bad ones;
    - instances placed, and C0010 for six bad placements.
  - **Board:**
    - a placed box is exact for quarter turns and held within otherwise;
    - envelope boxes and volumes;
    - the DoF ledger: 3 instances give mobility 18.
  - **Emitter:** the assembly script holds no logic; it saves before linking; it doesn't ask an empty link for its shape; it asks for interference one pair at a time.
  - **Engine, `tests/parts.rs` (4 tests):**
    - the housing's envelope, volume and interface geometry: the bore is Ø40 from z 0 for 59 mm, under the 1 mm lead-in; four Ø8 feet of 60 mm;
    - no history label of the part's is on the assembly board;
    - its document is the part built alone;
    - a failing part, a missing one and a sub-assembly fail the assembly;
    - a Partial part and a tbd spindle make it Partial.
  - **Engine, `tests/instances.rs` (7 tests):**
    - two housings, one turned 90° and moved: boxes, volumes, count 2, total twice the part's, and the link to the part's document;
    - placeholders, and an empty link;
    - a 30° turn held within its box;
    - a lying kernel's volume, box, state and count each refused;
    - a mixed design refused;
    - the documents byte-stable;
    - the ledgers and interference: clear, overlapping, and the Ø50 envelope through the Ø40 bore.
  - **Engine, `tests/headstock.rs` (2 tests).**
  - **MCP:** the stdio test of an assembly.

## Deviations (with reasons)

1. **Each part's document is in a directory of its own** under the build's output directory: `<file without .cad>/Part.FCStd` (`..` becomes `up`). Every part's lowering names its body and document `Part`, so two parts beside each other would overwrite each other. With a directory each, a part's document is exactly the part built alone (tested). The links store the path relative to the assembly (`spindle-housing-interfaces/Part.FCStd`). I read "the part `.FCStd` beside it" as "under the same output directory, linked relatively". See OQ3.
2. **A link to nothing is, to FreeCAD 1.1.4, a broken link.** Once placed and recomputed it reports "Link broken!" with state `Touched|Invalid`. The board predicts that state for an empty link (a recorded kernel fact) and refuses anything else of any link. The prompt's "else an empty Link" is followed literally. See OQ2.
3. **A tbd placeholder's envelope is not summed** into the assembly's volume. It is no part's volume (Law 12: never a guess). The placeholder's link is still held to its predicted box.
4. **The box prediction is exact only for a turn by quarters about x, y or z.** Otherwise the kernel's box must lie within the box that the part's box corners reach when turned: a filleted part turned 30° does not fill it.
5. **Explicit gaps (Law 8):**
   - an assembly that also makes features or drawings of its own (`LowerError::MixedDesign`);
   - a part file that names parts itself, i.e. a sub-assembly (`Failure::Part`, "not yet a word").
6. **`build` and `build_with` take source text,** so the parts they name resolve against the current directory. The new `build_file` and `build_file_with` resolve against the file. MCP `build` and `interfaces` and the conformance runner now use `build_file`. MCP `export` and `render` still pass source, so an assembly through them would resolve parts against the server's directory. They were not asked for in T3.1 and are untouched.
7. **The substrate.**
   - **Recipes:** `App::Link`, `Part::Box` and `Part::Cylinder` join the recipes.
   - **Pin:** `substrate/1.1.4.json` was re-pinned. Its diff is those three types added and nothing else.
   - **Appendix A:** regenerated (three rows). The source detector reads `App::Link`'s properties and `Part::Box`'s as "outside the chain read", because it does not follow those classes in the FreeCAD source. For those rows only the runtime pin really guards. See OQ7.
   - **Cache fix:** the probe's cache was keyed by version alone, so a grown recipe table would have read a stale schema and refused every assembly as drift. A cache that lacks a type the lowering makes is now probed again.
8. **The normalisation strips the link's `<XLink … stamp="…">`,** the linked document's modification time, as a timestamp. It is the V&S's "timestamps stripped" applied to a new place, in `tests/common/mod.rs`, which the conformance runner shares. See OQ5.
9. **Rule 14 as amended 2026-10-21 (owner commit `8522386`),** applied from step 4 as the dispatch says.
   - **Converted in step 4:** `Part`, `Instance`, `Placement` and `Prediction` (board nodes) now go through methods. `Placement::new` makes the axis a unit vector.
   - **Renamed:** the interference record is `InterferenceFacts`.
   - **Budgets:** `budgets.txt` was rewritten to one line per crate, a T3.1b item done early because the amended rule says the file is in that form.
   - **Left for the T3.1b re-check:** step 2's records were made before the amendment: `BoundingBox`, `CylinderSite`, `PlaneSite` and `PartInterface` (the content of `PartFacts`, which is listed), cad-vocab's `PartFile`, and the data enums `Envelope`, `PartSource` and `InterfaceGeometry`. See OQ4.
10. **Rule 7 as amended (owner commits `8091d04`, `883f2fd`): the lints are not on yet, and T3.1b carries the purge.**
    - **Census:** the library totals at HEAD are exactly the census on T3.1b (201 unwrap/expect, 205 indexing/slicing, 112 arithmetic). About 66 of those are this session's:
      - about 38 in `assembly_to_python`, mostly `writeln!` unwraps, the same idiom as the rest of `emit.rs`;
      - 18 in cad-board's `assembly.rs`;
      - 8 in cad-engine's `assembly.rs`;
      - 2 in cad-lower's `assembly.rs`.
    - **Step 5:** it added none.
11. **The part's source hash is FNV-1a 64 (`fnv1a64:…`),** a record of which source the facts are of. It is not a defence against tampering, and there is no hash crate in the workspace. See OQ8.
12. **New check codes.**
    - **C0061** `part` names no file, or not a relative `.cad` one.
    - **C0062** not a part's word.
    - **C0010 reasons:** `:envelope`, `:at` (three lengths, each given) and `:rotate` (x, y or z and an angle) refused in full.
13. **New types.** `Ty::Envelope`, `Ty::Point3` and `Ty::Rotation` are named-value only; `Ty::Instance` is a stack value. `Ty::Part` now covers a made part as well as a tbd one. See OQ1.
14. **The new words.**
    - **`place`:** `:at` is required and `:rotate` optional.
    - **`instance` and `place`:** they are in a new `assembly` domain.
    - **Vocabulary:** it now serves 43 words.
15. **What the geometry holds.** A face's outline is its bounding edges as the kernel's curves: lines with their ends, circles with centre, axis and radius (an arc's ends are not kept). A cylinder runs from the least to the greatest place along its axis that its edges reach.
16. **`KernelFacts` of an assembly:**
    - `valid` means every link agreed;
    - `solids` counts the links with a shape, placeholders included;
    - `bbox` and `bounds` are the union of the links' boxes;
    - `volume` is the made parts' total.
17. **The worker's start-up stderr** (FreeCAD's messages before it is ready) goes with the first round. That made one engine test's per-run-equals-worker comparison false, so the test was loosened to what holds.

## Open questions

1. **The V&S "Stack value types"** paragraph does not list `Instance`, `Point3`, `Rotation` or `Envelope`. As before (extended on cad-ref-002 and -003), add them?
2. **The empty link.** FreeCAD 1.1.4 calls a link to nothing broken (`Touched|Invalid`). Keep it as a tbd part's stand-in with no envelope, or stand it in by something healthy? Options: a zero-size placeholder, or no object at all, with the instance still counted.
3. **Part documents in directories of their own:** acceptable? Or should each part's document be flat beside the assembly's as `<file>.FCStd`? That would mean naming the body and document per part, which changes every part's document.
4. **Rule 14's list.** Should `BoundingBox`, `CylinderSite`, `PlaneSite`, `PartInterface`, `PartFile` and the data enums `Envelope`, `PartSource` and `InterfaceGeometry` be named on the list, being kernel-derived content of a `*Facts` record? Or should they go through methods in T3.1b?
5. **The `XLink` `stamp`:** should it be named in the V&S's "What the same document means", beside `Uid` and the ids?
6. **When do mixed designs and sub-assemblies come?** A mixed design is an assembly with its own features, such as a weldment or a dowel drilled at assembly. A sub-assembly is a part file that names parts.
7. **`scripts/substrate-map.py`** does not follow `App::Link` (in `App/`) or the Part primitives' chains. Should it be extended, so that the source level guards those rows as it does the PartDesign and TechDraw ones?
8. **The source hash:** FNV-1a 64 is enough for "which source", but should it be a cryptographic hash (SHA-256, a new dependency) if the facts are ever cached across builds?
9. **The T3 exit volume run (50 instances)** asks the kernel for 1,225 common volumes. May the board skip the kernel for pairs whose predicted boxes are disjoint, which would be a prediction of "no interference"? Or is interference to stay unpredicted entirely?

## R/T

open questions raised: 9 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0
