# cad-core-051 — T8.8, the app, part 1: a sketch of a brief's boxes

## ID
cad-core-051 · branch `main` · commits:
- slice 1 `26966ee`: the fixture and the drawing, `api::brief::sketches`
- slice 2 `3abc916`: the command's `--sketch`
- slice 3 `7b4d968`: cad-mcp's `check` returns the sketches

This receipt is committed after them. Pushed: no. Parent: T8 dispatch row **T8.8**; "Owner's ruling (2026-12-02): the app" (part 1, the picture); "Rulings on cad-core-050". The owner's commit `04f63f5` (part 3's test, the toolroom lathe) landed between slices 2 and 3. It does not touch this item.

## The command
```
scripts/check-brief.sh briefs/proa.cad --sketch target/sketches/proa
```
- It prints the report exactly as before, then `sketches` and one path per sheet.
- It writes one SVG per state and alternative into the directory, creating the directory if it is missing.
- **Exit codes as before:**
  - 0: the brief checks, with its sheets drawn.
  - 1: refused. Nothing is drawn, and no directory is made.
  - 2: the file cannot be read, a sheet cannot be written, or the usage is wrong.
- Without `--sketch`, it behaves as in cad-core-050.

**Where the proa's sheets are, to open:** `target/sketches/proa/` in this repository (git-ignored), six files:
`sailing--one-piece.svg`, `sailing--twin-jointed.svg`, `folding--one-piece.svg`, `folding--twin-jointed.svg`, `folded--one-piece.svg`, `folded--twin-jointed.svg`.
Any browser opens them (`open target/sketches/proa/folded--twin-jointed.svg`). If `target/` has been cleaned, the command above remakes them in 0.05 s.

**How long:**
- The check: 0.97 ms.
- Drawing all six sheets: 0.24 ms. Both are measured inside the example and printed to stderr.
- The script, warm: 0.055 s wall (`time`).
- Each sheet is 6 to 9 KB.

## Done
- **Slice 1, the drawing:** `crates/cad-vocab/src/pack/brief/sheet.rs` (new, beside `boxes.rs`), reached as `cad_vocab::api::brief::sketches(&Concept) -> Vec<(name, svg)>`.
  - **One sheet per arrangement, in the report's order.** A sheet's name is the state, then each alternative taken by its own name, joined by `--`. A brief that names no state gives `every-state`.
  - **Three views in third-angle projection,** each titled:
    - from above: x across the sheet, y up it, so the front is nearest the view below;
    - from the side, the front: x across, z up;
    - from the end, the right: y across, z up. It stands beside the side view.
  - **Every box** is outlined in each view and carries its item number. The parts list under the views gives each item's full name and its size as it stands.
  - **The external envelope** is outlined dashed in each view. Its length is dimensioned under the side view; its width under the end view and its height beside it.
  - **A limit on one of those sizes is marked on its dimension:**
    - not met, in red: `width 5640 mm: limit not met, by 3090 mm`;
    - met: `width 2550 mm: limit met`.
  - **A connection that does not close** is a red line in every view, with a ring at each end. One end is where the coming part's landing face should meet the other part; the other is where that face stands. It is labelled `gap N`, and the notes give the figures: `gap 1  proa.ama-side-sockets does not close: by 0 mm 0 mm 50 mm, 50.0 mm apart`.
  - **The notes** also hold:
    - each connection not placed, released or misaligned;
    - each part not drawn, and why;
    - each overlap;
    - every limit's verdict as the report words it.
  - **One scale for every sheet of a brief,** taken from a drawing office's list (1:1 … 1:100000): the largest that fits the views into 350 × 190 mm. Every sheet is drawn in one frame, the box round every box of every arrangement, so a box that does not move between states stands in the same place on each sheet. The title block shows the scale (the proa: `scale 1:50 · third-angle projection · mm`).
  - **The geometry is in the brief's own mm.** Each view's SVG group carries the scale as a transform, so a rectangle's figures are the box's figures, with up the sheet negated. The fixture tests exactly that.
  - **The same bytes:** the report's order, and figures printed to the thousandth.
  - **Styling:** plain black lines, sans-serif text, red only for a gap, a limit not met, a misalignment or an overlap, and a dashed grey envelope. No dependency was added.
  - **`boxes.rs` keeps two more facts for the drawing, privately:**
    - for each gap, the two points above. It is recorded where the first gap of a connection is found, as the report's `Closure::Gap` is.
    - the size each limit limits.

    It gains three `pub(super)` accessors. The report's text is unchanged; `SMALL_PRINTED` and the other pinned reports still pass.
- **Slice 2, the command:** `crates/cad-vocab/examples/check_brief.rs` takes `[--sketch <dir>]`, and `scripts/check-brief.sh` passes it through.
- **Slice 3, cad-mcp:** `answer::on_brief` adds `brief_sketches`, an array of `{name, svg}`, to the answer for a brief that checks. The names are the ones the command gives its files, and the SVGs are the same bytes. A refused brief and a design that is no brief have none. The tool's description says so (`server.rs`).

## What the pictures show that the report did not make plain
1. **Folded, twin-jointed: the aft beam's halves run 510 past the ama's end and 1510 past the seat pod's end, over nothing.**
   - Both beams fold the same way (+x, plain copies), so the forward pair lies wholly over the pod, x 2070..3810.
   - The aft pair lies at x 5770..7510, but the pod ends at 6000 and the ama at 7000.
   - The report's coordinates hold this, but only the plan from above makes it obvious.
   - A handed pair folding towards each other (the V&S's "towards each other") would put both over the pod. That is the cost of withdrawing `:handed`, now visible.
2. **The beams pass 190 below the hull's top.** From the end, the beams stand on the 50-deep seat pod at z 1150..1310, while the hull's top and the lee pod's are at 1500. The figure is the brief's chosen pod height (underside 1100), but a designer reading only the boxes' z ranges would not see that the beams are well below the deck line.
3. **The ama rides 150 above the hull's bottom when sailing and 100 when folded.** It moves 50 between states, and that is the same 50 that does not close at the ama-side sockets when folded. From the end, the ama hangs from the beams' underside. The boxes say nothing about where the water is, so whether this is right is not testable here.
4. **Folding is drawn at the sailing positions.** The folding sheets are the sailing sheets with the stays released: a freedom (`:allows turn`) moves nothing in boxes. A designer may expect a folding picture to show the motion. It cannot show it until a turn has a position.
5. **One-piece, folded:** the gap line runs from the beam's actual place out across the hull to where the ama socket would need it (y −90). It shows plainly why a rigid beam cannot fold: the 3180 is drawn.

## Files
- **Slice 1:**
  - `crates/cad-vocab/src/pack/brief/sheet.rs` (new)
  - `crates/cad-vocab/src/pack/brief/boxes.rs`
  - `crates/cad-vocab/src/pack/brief.rs`
  - `crates/cad-vocab/src/pack.rs`
  - `crates/cad-vocab/src/lib.rs` (the re-export)
  - `crates/cad-vocab/tests/brief_sketch.rs` (new)
  - `public-api/cad-vocab.txt` (+1 line)
  - `public-api/budgets.txt`: cad-vocab 109 → 110, with its reason. `api::brief` now has 11 names; the `pack` module contributes 11, under the cluster line of 12.
- **Slice 2:** `crates/cad-vocab/examples/check_brief.rs`, `scripts/check-brief.sh`
- **Slice 3:** `crates/cad-mcp/src/answer.rs`, `crates/cad-mcp/src/server.rs`, `crates/cad-mcp/tests/stdio.rs`
- `receipts/inbox/cad-core-051.md`: this receipt.
- **Not touched:** cad-engine, cad-board, `examples/`, `briefs/proa.cad` (`git diff 18eae34 HEAD -- briefs/proa.cad examples conformance` is empty). No new word.

## Tests
- **Red then green:**
  - **Slice 1:** `tests/brief_sketch.rs` was written first. It was red as a compile failure (`no sketches in api::brief`), then green.
    - `a_brief_of_three_boxes_is_drawn_in_three_views_with_its_envelope_and_its_gap` uses a hull, a float clamped beside it, and a deck on the hull that a brace says should stand on the float; the brace does not close by 0, −500 and 50.
    - It holds that:
      - each of the three boxes is in each view at its place and size, in the brief's mm;
      - each name is in the parts list;
      - the envelope is outlined in each view, with its sizes;
      - the width limit is marked not met on the width (`width 1400 mm: limit not met, by 200 mm`);
      - the gap is marked in each view, with its line's ends checked from above and from the side, and noted with its figures;
      - one scale is shown, and the views' transforms carry it;
      - a second run gives equal bytes.
  - **Slice 1, the proa:** `each_state_and_alternative_has_its_own_sheet` reads `briefs/proa.cad` and checks the six sheet names, the folded twin-jointed width marked met at 2550, and the ama-side sockets' gap marked.
  - **Slice 3:** `check_of_a_brief_returns_its_sketches_beside_the_report` was red first: the answer held `sketches: []`, the existing key (see Deviation 2). It was then red on `brief_sketches` absent, then green. It checks that the answer's `brief_sketches` equals `api::brief::sketches` exactly, and that a refused brief and the plate have none.
- **The command, by hand:**
  - exit 0 with the six paths;
  - exit 1 on a refused brief, with no directory made;
  - exit 2 on a bad flag;
  - two runs into two directories, `diff -r` equal.
- **Readability, by eye:** the proa's sheets were rendered in headless Chrome and looked at. The parts list was first one string with runs of spaces, which SVG collapses, so it became columns. The height dimension was first placed at the frame's edge rather than the envelope's, so it was moved.
- **check-step:** green on every slice.

  | Slice | Total | Slowest stages |
  | --- | --- | --- |
  | 1 | 118 s | cad-engine 52, cad-mcp 25 |
  | 2 | 57 s | |
  | 3 | 23 s | cad-mcp 17 |

- **check-item: green on its single run, 123 s.**
  - Stages: check-all 83, conformance 27, coverage-appendix 8, demos 2, lexicon-appendix 2, substrate-map 1, the rest 0.
  - Conformance: t6 53, toolroom 49 and proa 19 examples, 0 facts differ.
  - Every appendix `--check` passed. No facts file changed.

## Deviations (with reasons)
1. **Slices 1 and 2 split the work as "the fixture with the drawing that makes it green", then "the command".** The prompt puts the drawing in slice 2 but also says the fixture lands with the slice that makes it green. A fixture of the drawing is green only with the drawing, so the drawing landed in slice 1 and slice 2 is the command alone.
2. **cad-mcp's key is `brief_sketches`, not `sketches`.** `check` already answers `sketches`, the degrees of freedom of each sketch (the CAD word), and a design's tests read it. Reusing the key would have broken them and confused the meaning. `brief_sketches` sits beside `brief`.
3. **Item numbers with a parts list, not names written in the boxes.** At 1:50 a beam is 3.2 mm across on the sheet, and the full paths run to 45 characters. A number in each box with the parts list beside it is how a drawing office names parts on a general arrangement. Numbers that would fall on one another are moved down clear of each other.
4. **Third-angle projection,** with each view titled by what it is. The prompt names the views, not the projection.
5. **The sheet is A3 wide (420 mm) and grows downwards when the notes need room.** The proa's are 310 to 325 mm tall.
6. **One function added to the public surface** (`sketches`), budget 109 → 110. Both the command and cad-mcp need it, as with `printed`.
7. **Read beyond the list:** `brief.rs` (`Concept`, `printed`, `extent_of`), `pack.rs`, `lib.rs`'s `api::brief`, cad-mcp's `answer.rs` `on_brief`, `server.rs` around `check`, and `tests/stdio.rs` (the brief test and the tests that read `sketches`). I read them to find where the code goes.

## Open questions
1. **Handed beams, seen:** folded, the aft beam overhangs the ama by 510 and the pod by 1510 (picture note 1). Is that acceptable for the conceptual level, or does it bring `:handed` (or a per-copy landing) back?
2. **A folding sheet shows the sailing positions.** Should a state with a freedom say a position to be drawn at, for example the beams half-turned, or is the folding sheet enough as it is?
3. **A shared frame for every sheet** keeps boxes in place between states, but it leaves the folded sheets' plan with empty room where the sailing ama was. Keep it (so states compare) or fit each sheet to its own envelope? I think keep it.
4. **The waterline.** The ama's bottom stands 150 above the hull's (picture note 3). A brief has no water plane, so the drawing cannot show draft. Is a waterline a figure the brief should carry?

## Notes for a later session
- **`sheet.rs` draws only from `Arrangement`.** The two facts it needs that the report does not print, each gap's points and each limit's size, are private fields in `boxes.rs` with `pub(super)` accessors. Add any new drawn fact there the same way, not as public surface.
- **The fixture checks geometry in the brief's mm** inside each `<g data-view="…">`: `<rect data-box="path" x y width height>`, with up the sheet negated. The dimensions are `data-size="length|width|height"` with `data-limit="met|not met"`, and the gaps are `data-gap="name"`. Keep these attributes if the look changes.
- **A sheet looks the same in a browser and in headless Chrome:**
  `"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless --screenshot=out.png --window-size=1588,1123 file:///…/x.svg`
  `qlmanage -t` crops the sheet to a square.
- **In cad-mcp's answer, `sketches` means CAD sketches.** Brief drawings are under `brief_sketches`.
- **An edit to `briefs/proa.cad` alone** is still "unmapped" in check-step's impact map. Name `crates/cad-vocab/tests/brief_sketch.rs` and `conceptual_brief.rs` beside it.

## R/T
Open questions raised: 4 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- **Removed:** my scratch sheets, renders, logs and a scratch brief in `/tmp/cad051` (under 2 MB).
- **Kept:**
  - `target/sketches/proa/` (six SVGs, about 45 KB) for the owner to open.
  - `target/`, for the next session: `df -h ~` shows 475 GiB free (AGENTS cleanup 3).
- **Nothing else:** no database was touched, and no worktree was made. The two untracked `.DS_Store` files are not mine and are left as found.
