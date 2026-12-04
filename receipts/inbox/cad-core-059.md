# cad-core-059 — tidy: verdicts that say what they know

## ID
cad-core-059 · branch main · HEAD 495e56f (plus this receipt) · not pushed. Parent: dispatch EOP-DISPATCH-CAD-T8_v0.1, "Rulings on cad-core-058" (points 1 and 3), "The app's test (2026-12-03)" (what it showed about the engine, 1 to 3), "Rulings on cad-core-056-R2" (point 2). Slice commits: d0d618b (1), c260f69 (2), 5eff2af (3), 495e56f (4). No stop condition met.

## Done
1. **Free to move (item 1).** In a state where a connection allows a movement (its own line, its carrier's, or every state's), a realised instance carried across it reads `not yet testable: free to move in this state: across `<connection>`, which allows <movement>`. "Carried across" means not reached from the brief's first box through connections that hold still in that state; a released connection carries nothing. The connection named is the moving one nearest the part. The platform, folding: the four halves and the ama now read so (halves across `proa.hull-side-sockets` and `proa.fold-joints`, the ama across `proa.ama-side-sockets`); the hull is met and the pods are not met, as before. Sailing and folded are unchanged; the platform still builds `breached`.
2. **Set aside (item 2).** A drawing of an alternative the brief has set aside by `choose` is not met: `FromBoxes::SetAside`, with the reason `the brief set `<alt>` aside: it chose `<chosen>`, because <why>`. The rest of the drawing is judged against the arrangement of the alternative chosen. Before, such a drawing found no arrangement, and every verdict read "the design draws no state". `prefer` alone is no fault. Conformance prints such a row `not met: <reason>`, with no "by".
3. **Met so far (item 3).** An envelope limit is judged on the boxes placed so far when something is not placed: an at-most limit already passed is `not met` (a box added never shrinks the envelope); one kept within is `met so far` (`FromBoxes::MetSoFar { figure, not_yet_in }`), naming each part not yet in once. The envelope line reads `so far L W H; not yet in: …`. `not yet testable` is kept for nothing placed (`no box is placed`), a bound of `?`, and a measure between sides.
4. **Not fitted (item 4).** A part no connection reaches in one arrangement, but placed in another arrangement of the same alternatives, reads `not fitted in this state`. A connection that does not reach it reads `` `<part>` is not fitted in this state``.
5. **The sheet's notes (item 5)** are wrapped to the sheet: a character is taken as 0.6 of the 3 mm text size wide, and lines after a note's first are set in 4 mm. A not-drawn note names the part once (`not drawn  X: has a `?` in its envelope`). A limit's note reads `met so far, N mm`, because the not-drawn notes above it already name what is not yet in.
6. **cad-mcp's instructions (item 6):** the paragraph "When the V&S changes …" now follows the numbered turns. No word of it changed.

## The lathe's three envelope limits, as they now read (`briefs/toolroom-lathe.cad`, unchanged)
Every limit in every arrangement is `met so far`; none is `not met`.

| state, alternative | length :at-most 1200 | width :at-most 1000 | height :at-most 1000 |
|---|---|---|---|
| turning, single-tilt / two-plane | met so far, 1200 mm | met so far, 400 mm | met so far, 450 mm |
| milling, single-tilt | met so far, 1200 mm | met so far, 400 mm | met so far, 610 mm |
| milling, two-plane | met so far, 1200 mm | met so far, 520 mm | met so far, 610 mm |
| large-wheel-grinding, single-tilt / two-plane | met so far, 1200 mm | 400 / 510 mm | 610 mm |
| small-tool-grinding, single-tilt / two-plane | met so far, 1200 mm | 400 / 490 mm | 610 mm |
| orienting, single-tilt / two-plane | met so far, 1200 mm | met so far, 400 mm | met so far, 610 mm |

Milling, single-tilt, as printed:
```
  envelope          so far 1200 mm 400 mm 610 mm; not yet in: `toolroom-lathe.headstock.main-spindle`, `toolroom-lathe.workholding`, `toolroom-lathe.turning-holder`, `toolroom-lathe.large-wheel-cassette`, `toolroom-lathe.small-tool-cassette`
  met so far        limit toolroom-lathe.external-envelope.length :at-most 1200 mm: 1200 mm
  met so far        limit toolroom-lathe.external-envelope.width :at-most 1000 mm: 400 mm
  met so far        limit toolroom-lathe.external-envelope.height :at-most 1000 mm: 610 mm
```
In turning, the articulated holder, the carrier, the motor and the three cassettes read `not fitted in this state`. The spindle and the workholding still read `has a `?` in its envelope`.

## Files
- crates/cad-vocab/src/pack/brief.rs: `Connection::moves_in`; the brief's printed verdicts for the two new variants.
- crates/cad-vocab/src/pack/brief/boxes.rs: `FromBoxes::SetAside`, `FromBoxes::MetSoFar`; `free_to_move`, `judge`, `not_fitted_here`; the envelope so far.
- crates/cad-vocab/src/pack/brief/realise.rs: the set-aside verdict; free to move in `judged`.
- crates/cad-vocab/src/pack/brief/sheet.rs: `wrapped`; a part named once; the new variants.
- crates/cad-engine/src/build.rs, conformance.rs: the new variants mapped (`SetAside` → not met with no figure; `MetSoFar` → met, reason "so far; not yet in: …").
- crates/cad-mcp/src/server.rs: the paragraph moved.
- Tests: crates/cad-vocab/tests/realise.rs (2 new), conceptual_brief.rs (2 new, 3 updated), brief_sheets.rs (1 new); crates/cad-engine/tests/proa_platform.rs (folding rows); crates/cad-mcp/tests/stdio.rs (the text moved).
- Records: conformance/1.1.4.proa.facts, conformance/fusion-2706.1.17.facts (the 5 folding realise rows; Fusion's informational `seconds` rows too).
- public-api/cad-vocab.txt: the two variants and `MetSoFar`'s two fields. The function count is unchanged (126/126), so the budget line is untouched.

## Tests
- Red first in every slice: slice 1, the two realise fixtures (runtime red) and the platform's folding rows (red with the src stashed); slice 2, three conceptual_brief reds; slice 3, the lathe's notes ran to 799 mm on a 420 mm sheet; slice 4, the stdio text red until the server's moved.
- Records: `conformance.sh --record --corpus proa` on FreeCAD (7625 facts) and on Fusion (`CAD_FUSION=1 … --substrate fusion`, add-in live on port 49815, 20202 facts). The platform's 44 brief and realise rows are byte-identical on the two kernels. Only the 5 folding rows changed.
- check-step green on each slice: 84 s, 130 s, 122 s, 28 s.
- **check-item green: 124 s** (check-all 83 s, conformance 26 s), 0 facts differ in t6 (53), toolroom (49) and proa (18). No t6 or toolroom facts file changed.
- `briefs/proa.cad`'s printed report is byte-identical before and after slice 2, as everything in it is placed (the stop condition checked).

## Deviations (with reasons)
1. **Slice 1's first two check-step runs were stopped by the session's time limits** (30 min, then 2 h). The Mac was loaded (load average about 40, mostly Spotlight's `mds`; no other cargo or FreeCAD process ran). The second run's cad-engine stage passed (0 failed, 5627 s) before the stop. The third run, with the load down, was green in 84 s, and the commit is gated on it. The slice-2 fixture was stashed during that run so the gate saw slice 1 alone.
2. **Item 2's fixture is in crates/cad-vocab/tests/realise.rs, not proa_platform.rs:** the small brief there tests `choose` and `prefer` without a kernel. The proa's own brief only prefers, so the platform gives no set-aside row.
3. **An at-least limit not yet reached with parts still to come is `not yet testable`** (`N mm so far, M mm short of its bound; not yet in: …`), not "not met": a box added may still reach it (Law 12, never a guess). An at-least limit already reached reads `met so far`. The ruling named only "met so far" and "not met"; the lathe has no at-least limit.
4. **`not met` on a partial envelope carries no list of what is not yet in.** The verdict is final for an at-most limit, and the arrangement's not-placed lines name each part.
5. **Item 4 is extended to the connection lines** (`tilt-joint: `…output-body` is not fitted in this state`). They read "no connection with a landing reaches it" just as misleadingly.
6. The prompt says "five small things" and lists six; all six are done.

## Open questions
1. **An every-state movement makes a part free to move in every state.** The lathe's `z1-axis` slides in every state, so if a lathe drawing realised its brief, the saddle and everything on it would be `not yet testable` in every state. That follows the ruling's words; whether a slideway's travel should count, before movement is judged, is the owner's.
2. **Where a part is reached both by a still path and by a moving one** (a loop), it counts as still: the still path is followed first.

## Notes for a later session (AGENTS rule 18)
- **zsh does not word-split `$P`.** `scripts/check-step.sh --paths $P` with P a list passes one path, and the plan then misses the crates. Write the paths out.
- **A long check-step is load, not a hang, when the stage timings grow evenly.** Look at `uptime` and `ps -r` before suspecting the kernel transport.
- **`FromBoxes` now has five variants** (Met, NotMet, MetSoFar, NotYetTestable, SetAside). The printers are in boxes.rs `Display`, brief.rs (side by side), sheet.rs (marks and notes), cad-engine build.rs `realise_verdict` and conformance.rs `verdict_line`.
- **Free to move is computed per arrangement** (`Arrangement::free_to_move(label)`): still first, from the first box's copies through connections not moving and not released, then everything else, named by the nearest moving connection.
- **Not fitted** is a pass over all arrangements after they are built (`not_fitted_here` in `arrange`); verdicts no longer embed the not-placed reasons, so its order does not matter.
- **The Fusion add-in was live** on port 49815 on 2026-12-03.

## Cleanup
- Removed: the gate logs this session wrote in /tmp (`cad059-*.log`, `lathe-*.txt`, `proa-*.txt`).
- `target/` is kept: 466 GB free, over the 200 GB line.
- No database was used. No worktree was made.
