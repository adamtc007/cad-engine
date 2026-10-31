## ID
cad-core-034-R9 — dispatch EOP-DISPATCH-CAD-T5, row T5.4a box (v) and the item's closing receipt, tranche T5, on the rulings on cad-core-034-R8 (2026-10-31, `26c667e`). Branch main, code `3c14473`, not pushed. **T5.4a's five boxes are done and check-item passed, on its second run; the first failed on a defect that predates this box (Deviation 1). Stopped.** T5.4 itself stays open: the word list below resumes it.

## Done
**A check now takes the profile it is asked for, and the MCP's `check` speaks it: the plate under `unseamed` predicts the hole at 14 edges and 10 loops, under `occt` at 15 and 9, and with no profile the answer is what it always was.** Conformance 0 differ. **Four corpus designs are `Built` through the loop on Fusion from unchanged source, each with volume equal to OCCT's.** `git diff 70e9437 -- examples crates/cad-vocab/src/pack` is empty; no Law 13 halt in T5.4a.

### The five boxes
| Box | What it did | Code | Receipt | Result |
|---|---|---|---|---|
| (i) | `Kernel`, `Report`, `RunError` to `cad-lower`; `cad-fusion` depends on neither the engine nor FreeCAD's crate | `74a0cbe` | R5 | 0 differ |
| (ii) | Report parsers beside the trait, keys the contract; `FusionKernel` | `78f99f5`, `8c06830` | R6 | B-rep `Mismatch` by the seam term (the red for iii); 0 differ |
| (iii) | `IN_USE` retired; `Kernel::profile()` required; each step held to its B-rep prediction and its STEP; W0007 a fact | `766b0d1` | R7 | Plate and housing `Built` on the B-rep; 0 differ |
| (iv) | Face identity from geometry per step; turned frames; several circles | `ccf6e3f` | R8 | `cube-drawing` and `headstock-housing` `Built`; 0 differ |
| (v) | A check takes the profile it is asked for | `3c14473` | this | Plate predicts seamless counts under `unseamed`; 0 differ |

### Every design Built on Fusion (live, `fusion_loop`, kernel 2706.1.17)
| Design | Rounds | Fusion volume | OCCT volume | Box | Note |
|---|---|---|---|---|---|
| `plate` | 1 | 7214.6018 | 7214.6018 | 40 × 20 × 10 | |
| `spindle-housing` | 1 | 488538.0605 | 488538.0605 | 120 × 80 × 60 | |
| `cube-drawing` | 2 | 125000 | 125000 | 50 × 50 × 50 | two dimensions read faces; sheet not emitted (W0007) |
| `headstock-housing` | 10 | 6027417.9408 | 6027417.9408 | 220 × 160 × 200 | first of the 17 round-dependent files; ten interfaces held to their geometry |
| inline: cube with a sheet, no dimensions | 1 | not compared | none | | W0007 fixture |

`blind-circle`, an inline plate with a stopped bore, volume 7764.3806, is built through the `Fusion` oracle in `cad-fusion`'s own live test and not through the loop. Bounding boxes equal OCCT's on all four corpus designs. **16 of the 17 round-dependent files have not been tried.**

### Profile rows so far (`substrate/fusion-2706.1.17.profile`; the live tests hold them)
| Design | Step | Word | B-rep (V,E,F,L,S,G) | STEP | Seam term |
|---|---|---|---|---|---|
| plate | pad | pad | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) |
| plate | hole | pocket through | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) |
| blind-circle | pad | pad | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) |
| blind-circle | hole | pocket to depth | (10,14,8,10,1,0) | (10,15,8,9,1,0) | (0,-1,0,+1,0,0) |
| spindle-housing | pad | pad | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) |
| spindle-housing | bore | pocket through | (10,14,7,10,1,1) | (10,15,7,9,1,1) | (0,-1,0,+1,0,0) |
| spindle-housing | hole1 | pocket through | (12,16,8,14,1,2) | (12,18,8,12,1,2) | (0,-2,0,+2,0,0) |
| spindle-housing | hole2 | pocket through | (14,18,9,18,1,3) | (14,21,9,15,1,3) | (0,-3,0,+3,0,0) |
| spindle-housing | hole3 | pocket through | (16,20,10,22,1,4) | (16,24,10,18,1,4) | (0,-4,0,+4,0,0) |
| spindle-housing | hole4 | pocket through | (18,22,11,26,1,5) | (18,27,11,21,1,5) | (0,-5,0,+5,0,0) |
| headstock-housing | drive-seat.hole | pocket | (10,14,8,10,1,0) | (10,15,8,9,1,0) | (0,-1,0,+1,0,0) |
| headstock-housing | nose-seat.hole | pocket | (12,16,10,14,1,0) | (12,18,10,12,1,0) | (0,-2,0,+2,0,0) |
| headstock-housing | drive-tapped | pocket | (20,24,18,30,1,0) | (20,30,18,24,1,0) | (0,-6,0,+6,0,0) |
| headstock-housing | nose-tapped | pocket | (28,32,26,46,1,0) | (28,42,26,36,1,0) | (0,-10,0,+10,0,0) |
| headstock-housing | flange-room.hole | pocket | (30,34,28,50,1,0) | (30,45,28,39,1,0) | (0,-11,0,+11,0,0) |
| headstock-housing | drive-cap-tapped | pocket | (38,42,36,66,1,0) | (38,57,36,51,1,0) | (0,-15,0,+15,0,0) |
| headstock-housing | nose-cap-tapped | pocket | (46,50,44,82,1,0) | (46,69,44,63,1,0) | (0,-19,0,+19,0,0) |
| headstock-housing | bore.hole | pocket | (48,52,45,86,1,1) | (48,72,45,66,1,1) | (0,-20,0,+20,0,0) |
| headstock-housing | feet-holes | pocket | (56,60,49,102,1,5) | (56,84,49,78,1,5) | (0,-24,0,+24,0,0) |

Words proven on Fusion: pad, pocket through and to depth, on a flat or turned frame, with one or several circles.

### The words that resume T5.4, in the ruled order, each on its own corpus design
1. **chamfer**, with `rim_of_cut` and `carved` derived from before-and-after shapes (R8 ruling 1); the over-constrained refusal's cause is named here or at T5.5, or the V&S row stands
2. **datum**
3. **bolt layout**
4. **revolve**
5. **turned frames** (the circle-only placed route exists; lines and arcs on them, and any frame not square to a principal plane, are still `Unemittable`)

## Files
`crates/cad-engine/src/{assembly,build,lib}.rs` (`check_design_on`), `crates/cad-mcp/src/{server,answer}.rs` (`check`'s optional `profile`), `crates/cad-mcp/tests/stdio.rs`, `public-api/{budgets,cad-engine}.txt` (cad-engine 60).

## Tests
check-step green on `3c14473`, 105 s; three earlier attempts stopped at clippy on my own new lines, in seconds. **check-item green, 112 s, on its second full run (the first: Deviation 1):** check-all 64 s, conformance 32 s (t6 48 examples, 0 facts differ; toolroom 49 examples, 0 facts differ), demos, all appendix checks, owner text, register. Its short times are the run store answering; the store was not off. check-exit not run. New test: `a_check_predicts_on_the_profile_it_is_asked_for`. Live, not a gate, `CAD_FUSION=1`, on box (v)'s code before its last two lint fixes (neither touches Fusion's path): `fusion_loop` 5 passed in 10.53 s, `fusion` 3 passed in 1.76 s.

Cleanup: removed my temporary worktree `target/wt-before` and its build directory `target/wt-target` after the baseline; the size was not measured. 582 GB free, so `target/` is kept.

## Deviations
1. **check-item ran more than once, and its first full run failed.** `cad-mcp`'s `malformed_and_adversarial_messages_are_answered_and_a_valid_call_after_each` failed: "mutation 102: a request with an id had no answer", after its 60 s wait. Run alone it passes (40 of 40). Under 8 parallel copies it failed 2 of 40 on this commit (mutations 67, 225), and **10 of 120 on `26c667e`, before this box**, on varying mutations including 225, so this box did not cause it. Not fixed, and the test was not loosened. The cause is not established. The server, under load, gives no answer to a request at all, within a full minute, which `cad-core-017` F2 treated as slowness; a wider wait was that fix, and this says it did not hold. See OQ1. I re-ran check-item once and it passed, which proves only that it can pass. Load on the machine was about 22 at the failure.
   Also, one earlier check-item start stopped at clippy in 1 s: I started it before I had read check-step's failure. It ran nothing.
2. **"One parameter through the three entry points" is not literal.** `check`, `check_chosen` and `Board::new()` keep their signatures, and mean OCCT; the parameter goes through `check_on`, `Board::on` and `check_design_on`. Adding an argument to `check` would have touched every test that calls it for no behaviour. If you meant the signatures themselves, this is short of it.
3. **The MCP takes a profile, not a kernel:** `profile: occt | unseamed`. `cad-mcp` does not depend on `cad-fusion` and has no way to name or reach Fusion, so "the right kernel for a Fusion design" is the caller asking for `unseamed`. Nothing infers it from the design. Only the `check` tool takes it; `build`, `legal_moves` and the rest do not.
4. **The answer grows only when asked:** `profile` and `predicted` appear in the answer only when a profile is named. A feature the board cannot predict has no `predicted` line. An assembly's check ignores the profile (`check_assembly` is T5.5's).
5. **The loop's first check now uses the kernel's profile too** (`alternative` in `build.rs`), so a Fusion build's first board and its rounds' agree. Not asked for by name; default path unchanged.
6. **T5.4a's standing limits, each stated in its own box's receipt:** geometry is the only identity check on Fusion, and `Ambiguous`/`Lost` there are proven in unit tests only (R8); placed sketches carry no offsets (R8, ruled to stay); `rim_of_cut` and `carved` still depend on history (R8, ruled to chamfer); "no faces reported" is loose for a suppressed producer and `Exposed` (R8, ruled to T5.5); `solve = 0` says little (R7, ruled to stay); assemblies on Fusion and `StepContradicts` at a rehearsal choice point are T5.5's.

## Open questions
1. **The MCP server's lost answer under load:** what should happen? It is a server that can leave a request unanswered, in the shipped transport or the test's harness; I did not establish which. Until settled, check-item and check-exit can fail on it under another session's load, and a failure gets read as noise. Proposed: its own small item, before T5.5, starting from why no answer arrives, with no further widening of the wait. It is not T5.4's scope, so I stopped here.

## R/T
Open questions raised 1 · halt no (item's end) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: no money or universe.

## Box time
About 16 minutes by the clock from the ruling (15:23 to 15:39), including the check-item failure's investigation.
