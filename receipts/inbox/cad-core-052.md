# cad-core-052 — the app: a brief's sheets asked for by name

## ID
cad-core-052 · branch `main` · commits:
- slice 1 `bad74d8`: the rename
- slice 2 `c840c20`: the sheets asked for by name

This receipt is committed after them. Pushed: no. Parent: T8 dispatch, "Rulings on cad-core-051" (point 2) and "The app, part 2 (2026-12-03)" (point 1). No halt.

## The size of `check`'s answer on `briefs/proa.cad`
- **Before: 63,161 bytes** (the red run of the new test).
- **After: 12,038 bytes** (read over stdio from the built server), under the 16 KB asked. The report under `brief` is 11,546 of them.
- A sheet from `render`: 6,358 to 9,148 bytes, one at a time.

## Done
- **Slice 1, the rename:** `api::brief::sheets` (was `sketches`), `scripts/check-brief.sh <file> --sheets <dir>`, `crates/cad-vocab/tests/brief_sheets.rs` (was `brief_sketch.rs`). The command's heading over the paths is `sheets`, and its timing line says `sheets drawn`. The six SVGs are the same bytes as cad-core-051's (`diff -r`).
- **Slice 2:**
  - `check` on a brief that checks answers `brief_sheets`, an array of the sheets' names only. `brief_sketches` is gone.
  - `render` on a brief with a sheet's name returns one text block, the SVG itself, byte for byte what `api::brief::sheets` gives. No kernel and no scratch directory.
  - A name the brief does not have is an error answer: `no sheet <name>: the brief's sheets are …`, all six listed.
  - A refused brief: `check` has no `brief_sheets`, and `render` is an error answer carrying the refusal.
  - A design goes down the same path as before. `render` first asks the checker whether the source is a brief, which runs no kernel.
  - The descriptions of `check`, `render`, `render`'s `name` and the server's instructions say so.
- No new word. No change in cad-engine, cad-board, `briefs/`, `examples/` or any facts file (`git diff bf841f0 HEAD` on those is empty). Public budget unchanged (cad-vocab 110).

## Files
- **Slice 1:** `crates/cad-vocab/src/{lib.rs, pack.rs, pack/brief.rs, pack/brief/sheet.rs, pack/brief/boxes.rs}`, `crates/cad-vocab/examples/check_brief.rs`, `crates/cad-vocab/tests/brief_sheets.rs`, `scripts/check-brief.sh`, `public-api/cad-vocab.txt`, `public-api/budgets.txt`, `crates/cad-mcp/src/{answer.rs, server.rs}`, `crates/cad-mcp/tests/stdio.rs`.
- **Slice 2:** `crates/cad-mcp/src/{answer.rs, server.rs}`, `crates/cad-mcp/tests/stdio.rs`.
- `receipts/inbox/cad-core-052.md`.

## Tests
- **Red then green (slice 2):** `a_briefs_sheets_are_named_by_check_and_drawn_by_render` replaces `check_of_a_brief_returns_its_sketches_beside_the_report`. Red observed at `63161 bytes`, then green. It holds the size, the six names, the bytes of `folded--twin-jointed`, the refusal of an unknown name with all six, a refused brief and the plate. `render_returns_a_views_picture_as_a_png` passes unchanged.
- **Slice 1** is a rename: no new test; the renamed tests pass.
- **check-step:** slice 1 green, 120 s; slice 2 green, 23 s.
- **check-item: green on its single run, 126 s** (check-all 84, conformance 28). Conformance: t6 53, toolroom 49 and proa 19 examples, 0 facts differ.

## Deviations (with reasons)
1. **Two files outside the prompt's list.** The function renamed is defined in `crates/cad-vocab/src/pack/brief/sheet.rs`, and `boxes.rs` had one comment saying "sketch". Both are submodules of the listed `brief.rs`. I read this as the list leaving them out, not as the code being somewhere else, so I did not halt.
2. **`public-api/budgets.txt`:** cad-vocab's reason line named the old function and flag (AGENTS rule 14). The number is unchanged.
3. **cad-mcp changed in slice 1 too:** it imports the function and its description quotes the flag, so the rename does not compile or read true without it.

## Open questions
None.

## Notes for a later session
- **The owner's app still runs the old server.** `target/release/cad-mcp` (what the desktop app is configured to run) is dated before this item, and the gate builds `test-release` only. To pick this up: `cargo build --release -p cad-mcp`, then restart the app. Not done: the prompt said nothing beyond the gate.
- **`render` answers a brief with SVG as text, not as an image block.** Whether the conversation then shows it to the designer as a picture is not tested here; that is part 3's to see.
- **Naming:** `sketches` and `sketch` now mean CAD sketches only; a brief's drawing is a sheet. `sheet` is also a design's drawing sheet, and `render`'s `name` serves both, told apart by whether the source is a brief.

## R/T
Open questions raised: 0 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup
- Removed my scratch directory `/tmp/cad052`.
- Kept `target/` (479 GiB free) and `target/sketches/proa/` from cad-core-051, whose SVGs are the same bytes.
- No database touched, no worktree made. The two untracked `.DS_Store` files are not mine.
