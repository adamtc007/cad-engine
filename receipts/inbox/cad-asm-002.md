## ID

cad-asm-002 · branch `main` · HEAD `cb948f9` (five step commits on the owner's `37cedad`) · pushed: no · parent: EOP-DISPATCH-CAD-T3 item **T3.2** (mates and the third ledger), tranche T3. It carries cad-asm-001b rulings 1–2 and cad-asm-001 ruling 9.

No owner commit landed during the session; AGENTS.md and the dispatch were as read at `37cedad` throughout.

## Done

| Step | Commit | What |
| --- | --- | --- |
| 1 | `f65746d` | **The carried rulings.** `Layer::ALL` gains Interface (7, a new tier `IntentResolved`) and Assembly (8, `IntentSolved`), and the kinds test's numbers are updated as ruled. `EdgeKind` gains `Exposes`, `InstanceOf` and `MatesWith`. An instance is made with its `instance-of` edge and a tbd part's interface with the part's `exposes` edge; `Board::part_of` and `Board::exposed` read them, and `Instance::part` is gone. `Envelope` is opaque (`boxed`, `cylinder`; read with `as_box`, `as_cylinder`, `bbox`, `volume`), and so is `PartFile` (`new`; `file`, `name`, `loc`); the tests use the constructors. **Interference by bounds** (ruling 9): the lowering asks the kernel only about pairs whose predicted boxes are not apart; the rest are listed `clear_by_bounds` with no volume. |
| 2 | `a3491e7` | **The fit check (static).** `interface <name> ( instance -- interface )` takes an interface of an instance's part. `mate ( interface interface -- ) :as <name>` joins two instances by kind pair: journal in bore (nominals equal; the ISO 286 fit reported as clearance, transition or interference with its range in µm), face on face, bolt circle on bolt circle and bolt pattern on bolt pattern (count and pcd, or count and spacings, equal), axis on axis. Anything else is refused naming both kinds. `ground ( instance -- )` fixes an instance. A mate is a board node with `mates-with` edges to both instances. The ISO 286 limits for all 34 classes of the fit table, to 500 mm, are tabled in `iso286.rs`. The assembly build reads every part's file first and checks the mates against what those files declare, before anything is built (Law 5). |
| 3 | `abe6c53` | **The third ledger.** Six per instance, six taken by `ground`, and per mated pair the joint its mates make, by the table below. The ledger is held as each mate or ground is made, so over-constraint and closed loops are refused at check. `Board::mobility` gives the mate tree outward from the ground, with each instance's freedom left, named; `mobility_after_each_mate` gives the mobility after every mate. The build's facts and the MCP build answer carry the mates (state, fit) and the ledger, with the note that Grübler–Kutzbach is necessary, not sufficient. |
| 4 | `f278f57` | **The runtime solver (Law 7).** `Board::solve` places each instance from its mates with the instance nearer the ground, outward from the ground, in closed form. The face sets the plane and the normal (opposed), a journal or axis sets the axis and the place square to it, and a bolt layout sets the turn about its axis and the move across it. Each freedom the mates leave is kept at zero, from the part's own frame. The placement is recorded on the board and lowered as `place` is, and the kernel's box for each link is held against it as at T3.1. Nothing of FreeCAD's Assembly workbench is used. |
| 5 | `cb948f9` | **The headstock mated**, `examples/headstock.cad`, with the results under Tests. Also `check_design` (the MCP `check` tool now uses it), the MCP build answer with mates, mobility and fit, and conformance re-recorded. |

**No halt.**
- **Every mate is interface to interface:** each end is an instance and an interface its part offers.
- **The tree case needs no iteration:** each joint is placed in closed form. A bolt layout is matched by trying the at most *n* turns that put the first hole on one of the other's, taking the least that seats them all. That is a finite choice, not a loop to converge.
- **Kernel facts agree with the solved placements:** every link's box matched the board's prediction within the existing 1e-3 mm tolerance, exactly, since every solved turn is a quarter turn.

### The ledger table used

| Mates on one pair | Joint | DoF removed |
| --- | --- | --- |
| journal-in-bore | cylindrical | 4 |
| axis-on-axis | cylindrical | 4 |
| face-on-face | planar | 3 |
| bolt-pattern-on-bolt-pattern, or bolt-circle-on-bolt-circle | fixed | 6 |
| journal-in-bore + face-on-face (either order) | revolute | 5 in all |
| axis-on-axis + face-on-face | revolute | 5 in all (deviation 2) |
| face-on-face + a bolt layout | fixed | 6 in all (deviation 2) |
| anything else removing more than 6 | refused: over-constrained, C0069 | — |
| anything else removing 6 or fewer | refused: not yet solved, C0071 (an explicit gap) | — |

`ground` takes 6.

These are refused as well:
- **C0069, over-constrained:** a ground on an instance its mates already fix, or a mate between two grounded instances.
- **C0070, "not yet solved: closed loops":** a mate between two instances already joined through other mates or the ground.

A pair whose mate waits on a tbd part's interface is counted for loops and over-constraint, because its kinds are declared, but frees nothing in the mobility: the instance stays free, as pending (Law 12).

The headstock's ledger:
- **Start:** 4 instances × 6 = 24, less 6 for the grounded housing = 18.
- **After each mate:** cap-1-seated 15 → cap-1-bolted 12 (the pair now fixed) → cap-2-seated 9 → cap-2-bolted 6 → spindle-in-bore 6 (pending).
- **Mobility 6:** the spindle's, free as pending.

The new codes:

| Code | Refuses |
| --- | --- |
| C0063 | An interface the part does not offer (it names those it does) |
| C0064 | A part's interface where an instance's is meant |
| C0065 | A mate within one instance |
| C0066 | Kinds that make no pair |
| C0067 | A journal of another nominal, with the fit named |
| C0068 | Bolt layouts unlike |
| C0069 | Over-constrained |
| C0070 | A closed loop |
| C0071 | Mates that make no joint the solver places |
| C0072 | Placed by hand and by mates |
| C0073 | Mates whose geometry cannot be met together |

## Files

| Commit | Paths |
| --- | --- |
| `f65746d` (1) | **Changed:**<br>• cad-board: `assembly.rs`, `board.rs`, `interface.rs`, `kinds.rs`, `table.rs`<br>• cad-engine: `src/assembly.rs`, `src/outcome.rs`, `examples/conformance.rs`, `tests/instances.rs`, `tests/parts.rs`<br>• cad-freecad: `emit.rs`<br>• cad-lower: `assembly.rs`<br>• cad-mcp: `answer.rs`<br>• cad-vocab: `check.rs`, `tests/parts.rs`<br>• `public-api/budgets.txt`, `cad-board.txt`, `cad-engine.txt`, `cad-lower.txt`, `cad-vocab.txt` |
| `a3491e7` (2) | **New:**<br>• cad-board: `iso286.rs`, `mate.rs`<br>• cad-vocab: `tests/mates.rs`<br>**Changed:**<br>• cad-board: `assembly.rs`, `board.rs`, `interface.rs`, `lib.rs`, `table.rs`<br>• cad-engine: `assembly.rs`, `parts.rs`<br>• cad-mcp: `tests/stdio.rs`<br>• cad-vocab: `check.rs`, `lexicon.rs`, `lib.rs`, `pack.rs`, `pack/assembly.{dsl,rs}`, `pack/interface.rs`, `pack/sketch.rs`, `problem.rs`, `types.rs`, `tests/parts.rs`<br>• `public-api/budgets.txt`, `cad-board.txt`, `cad-vocab.txt` |
| `abe6c53` (3) | **New:**<br>• cad-board: `solve.rs`<br>**Changed:**<br>• cad-board: `assembly.rs`, `board.rs`, `lib.rs`, `mate.rs`<br>• cad-engine: `assembly.rs`, `lib.rs`, `outcome.rs`<br>• cad-mcp: `answer.rs`<br>• cad-vocab: `pack/assembly.rs`, `problem.rs`, `tests/mates.rs`<br>• `public-api/budgets.txt`, `cad-board.txt`, `cad-engine.txt`, `cad-vocab.txt` |
| `f278f57` (4) | **New:**<br>• cad-board: `rigid.rs`<br>**Changed:**<br>• cad-board: `assembly.rs`, `lib.rs`, `mate.rs`, `solve.rs`, `table.rs`<br>• cad-engine: `assembly.rs`, `outcome.rs`<br>• cad-vocab: `check.rs`, `pack/assembly.rs`, `problem.rs`, `tests/mates.rs`<br>• `public-api/budgets.txt`, `cad-board.txt` |
| `cb948f9` (5) | **New:**<br>• `examples/headstock.cad`<br>• cad-engine: `tests/headstock_mated.rs`<br>**Changed:**<br>• `examples/spindle-housing-interfaces.cad` (the `bottom` face)<br>• cad-board: `rigid.rs`<br>• cad-engine: `assembly.rs`, `lib.rs`, `tests/common/mod.rs`, `tests/holes.rs`, `tests/interfaces_example.rs`, `tests/parts.rs`<br>• cad-mcp: `server.rs`, `tests/stdio.rs`<br>• cad-vocab: `tests/mates.rs`<br>• `docs/zed-context-server.md`, `conformance/1.1.4.facts`<br>• `public-api/budgets.txt`, `cad-engine.txt` |
| receipt | `receipts/inbox/cad-asm-002.md` |

## Tests

- **Gate:** `scripts/check-all.sh` green at every step commit.
- **Counts:** 513 passed and 3 ignored at `37cedad`; **541 passed and 3 ignored** at `cb948f9`, in each of debug and release. The 28 new tests:
  - cad-board (14): the typed edges, the ISO 286 tables (3), the kind pairs and fits (5), the joint table, rigid motions (2) and the solver (2). Box apartness was added to an existing test.
  - cad-vocab `tests/mates.rs` (9).
  - cad-engine `tests/headstock_mated.rs` (4).
  - cad-mcp: one stdio test.
- **Ratchet:** `public-api: … fns within budget (cad-board 269/269 cad-engine 33/33 cad-freecad 16/16 cad-lower 5/5 cad-mcp 10/10 cad-vocab 65/65)`.

  | Crate | Before | After | What was added |
  | --- | --- | --- | --- |
  | cad-board | 237 | 269 | the mate node, the fit report, the ledger and the solver; the readers rulings 1–2 ask for |
  | cad-vocab | 61 | 65 | `PartFile`'s three readers, `Report::offers` |
  | cad-engine | 32 | 33 | `check_design` |

  `budgets.txt` gives the reason for each.
- **The headstock** (`tests/headstock_mated.rs`, against the installed FreeCAD 1.1.4):
  - **Check:** clean but for the pending spindle; the one query is `spindle`.
  - **Build:** Partial, with no failures and no problems.
  - **Placements:** cap-1 at (0, 0, 60), unturned; cap-2 at (0, 80, 0), turned 180° about x. The kernel's boxes are z 60–75 and z −15–0.
  - **Mates:** four solved; `spindle-in-bore` pending, its fit "open at Ø40 H7/no class: the journal's class is not given".
  - **Mobility after each mate:** 15, 12, 9, 6, 6. Each cap 0, the spindle 6, pending.
  - **Interference:**
    - cap-1/cap-2 is clear by bounds.
    - The housing/cap pairs were asked: common volume 0, none interfering.
    - The three spindle pairs are clear by bounds.
  - **Byte stability:** the four documents are byte-stable over two builds.
  - **Variants:** each is refused at check, and its build is Failed before any part document is written.
    - `cap-1 ground` added: C0069.
    - The spindle's journal in the cap's bore as well: C0070, "not yet solved: closed loops".
    - A Ø38 journal: C0067, "a Ø38 journal does not run in a Ø40 bore (H7/no class)".
- **Conformance** (`scripts/conformance.sh`): re-recorded, see deviation 9. 12 examples, **0 facts differ** from 1.1.4. With `--repeat 3`, 12 examples × 3 builds, **byte-stable: yes**; see deviation 10 for the one unstable run before the normaliser fix. FREECAD_NEXT is not set.
- **Appendices:** `euler-catalogue.py --check` says Appendix B is current, and `substrate-map.py --check` says Appendix A is current.
- **GUI mode:** not needed and not run. Nothing in T3.2 renders, and the three GUI render tests are the 3 ignored.
- **Fuzz:** not run. It is a tranche-exit activity (rule 4), not this item's. The new words are in the fuzz pool, which takes every lexicon word.

## Deviations (with reasons)

1. **The housing offers a `bottom` face**, and cap-2 seats there, turned over by the solver.
   - **Why:** both caps face-on-face on the housing's top, each bolted to the one feet pattern, would be one place. The caps would interfere, and they could not be "clear of each other by bounds".
   - **The design:** a bearing cap at each end of the bore is the usual one. The feet holes run through the housing, so cap-2's bolts are on the feet as the prompt asks.
   - **What changed:** the cap's pattern already matched the feet and is unchanged. The housing gained one line, `block bottom-of expose :kind face :as bottom`.
   - **Tests:** five existing assertions name the housing's interfaces (`tests/holes.rs`, `interfaces_example.rs` ×2, `parts.rs`, and `tests/mates.rs` of this item), and each now includes `bottom`.
2. **Two joints the prompt did not name are in the table:** axis-on-axis + face-on-face is revolute (5), as journal-in-bore + face-on-face is, and a face + a bolt layout is fixed (6).
   - **Why:** without the second, the cap's two mates (face 3 + pattern 6 = 9) would be refused as over-constrained, against step 5's "caps 0 each".
   - **The geometry:** the face fixes three of the six, and the pattern the three the face leaves.
   - **The rest:** any other combination on one pair is over-constrained (more than 6) or not yet solved (C0071, 6 or fewer).
3. **A bolt layout alone keeps its axial place at zero.** Coaxial holes alone leave a slide along their axis. The ledger counts the layout as fixed (6), as the prompt's table says, so the solver keeps that slide at zero: no move along the holes' axis from the part's own frame. Every bolted pair in the headstock also has its face, which fixes the axial place. See open question 1.
4. **The order the mates are written in does not change a placement.** For each joint the table admits, the solver places the child canonically. The face sets the turn, then the axis or the holes set the place across it, then the face sets the move along its normal. So journal-then-face and face-then-journal give one placement. The prompt's "in order of the mates written" is met in that the result is the same whatever the order.
5. **A pending mate counts for loops and over-constraint but frees nothing,** as the prompt has it ("spindle free as pending"). Its kinds and nominal are declared, so a wrong nominal on a tbd journal is still refused (C0067, the prompt's wrong-nominal variant). Only what is not declared is open: a tbd part cannot declare a fit class, so the spindle's fit is "open".
6. **A new interface kind, `axis`** (V&S layer 7 names "axis"; axis-on-axis needs it). It is exposed on round faces or edges sharing one axis, and is unsized.
7. **A check of an assembly's file alone does not see its made parts' interfaces.** `cad_vocab::check` reads no files, so a mate on a made part is not known there and is skipped, never guessed. `cad_engine::api::check_design` reads the parts' own files beside the assembly and checks against them. The build and the MCP `check` tool use it.
8. **Interference "disjoint kernel boxes" is decided before the run, from the board's predicted boxes.**
   - **The rule:** a pair is clear by bounds when its predicted boxes are apart by more than 2e-3 mm, twice the tolerance a link's kernel box is held to.
   - **The boxes:** a prediction is exact for a quarter turn, and otherwise contains the kernel's box. Touching boxes are asked: the housing and each cap touch at a face.
   - **Soundness:** the kernel's boxes are then held against the predictions, as at T3.1. So a pair called clear is one whose kernel boxes are disjoint.
9. **Conformance re-recorded** (`conformance/1.1.4.facts`). What moved:
   - **headstock:** new.
   - **headstock-parts:** its six interference pairs are now `clear by bounds` (ruling 9), and its ledger line carries the new fields.
   - **spindle-housing-interfaces:** gains `interface.bottom`.
   - **Kernel behaviour:** no prediction was contradicted, and nothing else moved.
10. **The tests' document normaliser had a latent fault, fixed in `tests/common/mod.rs`.**
    - **The fault:** it renumbered every `id="N"` equal to an object id. A FreeCAD process starts its id counter at a random number, and a counter that started low (3, 4) renumbered the bearing cap's sketch geometry ids too. That made the T3.1 headstock byte-stability test fail once in the step 5 gate.
    - **The fix:** object ids are now renumbered on `<Object …>` lines only, the only lines that carry them.
    - **An earlier run:** before the fix, one `--repeat 3` run (the first after re-recording) reported `spindle-housing-interfaces` run 1 `Document.xml` unstable. It did not recur in eight further `--repeat 3` runs, and I did not capture its diff. The same fault is the likely cause, not a proven one. After the fix, `--repeat 3` is byte-stable.
11. **Assertion changes outside the housing's interface lists:**
    - **`tests/instances.rs`:** the clear housing pair is now `clear_by_bounds` with no volume, as ruling 9 requires.
    - **Vocabulary counts:** the word lists in the lexicon, pack and stdio tests grow by `interface`, `mate` and `ground` (43 → 46, the assembly pack 4 → 7).
    - **Envelope and PartFile:** the tests use their constructors (ruling 2).
12. **`Instance::part` is gone.** The part an instance is of is its `instance-of` edge, read with `Board::part_of`; the record keeps it only as the declaration the edge is made from.
13. **Solved moves are rounded to the nanometre.** The seat face's centroid came back from the kernel as z 60.000000000000014. Turns are snapped to whole numbers within 1e-12, so a placement reads the same every run.

## Open questions

1. **A bolt layout alone:** is it fixed (6, as the prompt's table has it), or prismatic (5, the slide along its holes)? If 5, a layout without its seat face would be under-constrained by one, named "along the holes' axis".
2. **Should the two added joints join the V&S mate table?** They are axis + face as revolute, and face + a bolt layout as fixed (deviation 2).
3. **A made part whose own build left an interface unresolved** has no geometry for it. A mate on it is then not placed, and is reported `mated`, not `solved`, with no problem raised. Should it be Pending, with a query, as a tbd interface is?
4. **Interface names are one namespace with everything else.** Two tbd parts cannot both expose `journal`: the second is C0019. Should interfaces be named within their part (`spindle.journal`)?
5. **Should a tbd part be able to declare a fit class on what it exposes** (`:fit g6`)? Now a journal-in-bore on a tbd journal always reports its fit as open.
6. **Is the housing's `bottom` face (deviation 1) the headstock's design?** The alternative is a layout where the caps close the two ends of a horizontal bore, which turns the housing.
