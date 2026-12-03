# cad-core-053 — the app, part 3: the AI's standing instructions (halted: no text to add)

## ID
cad-core-053 · branch main · parent 3c24897 · not pushed. Dispatch EOP-DISPATCH-CAD-T8_v0.1: "Owner's ruling (2026-12-02): the app" (part 3), "the app's first act", "Rulings on cad-core-052".

## Done
Nothing built. **Halted before the fixture:** the prompt's block was never pasted. Where the text should be it reads `<<< paste the block "DESIGNING FROM A BRIEF …" from the owner's message >>>`, and a search for "DESIGNING FROM A BRIEF" in the repository (outside target/ and .git) and in ~/eop-inbox found nothing. The prompt asks for the text word for word, so the session did not write one.

## Files
This receipt only.

## Tests
None run: no fixture, no red, no check-step, no check-item. No facts file touched.

## Deviations (with reasons)
No slice and no check-item: there is no change to gate.

## Open questions
1. The block "DESIGNING FROM A BRIEF …": please send it in a redo (receipt cad-core-053-R2).

## R/T
Open questions 1 · halt yes · A.12 bumps 0 · Appendix B checks 0.

## The instructions as a client now receives them (unchanged)
> Tools over .cad source files, which they never write. Call vocabulary first to learn the words and outline first on any design, then check, build, interfaces, bom, queries and legal_moves with a file path; inspect reads a STEP file; export writes the design to the file named by to, and render draws a sheet or a view as a PNG, or one of a brief's sheets as SVG.

362 bytes, one paragraph (crates/cad-mcp/src/server.rs, `get_info`).

## Notes for the redo
- The form briefs/proa.cad uses, in one line: a `\` comment above the statement, `CHOSEN` (often with where it comes from, `CHOSEN (cad-core-048)`) for a chosen figure, and `V&S <section>` (`V&S 4.1`) for the product V&S's figures. It is a comment convention: the engine does not read or check it.
- The test can read the instructions from the first exchange: crates/cad-mcp/tests/stdio.rs sends `initialize` itself (about line 57), and the reply carries them.
- Check the block against this when it arrives: cad-mcp's tools never write a .cad file, so any text asking the connected AI to edit or record through the engine would be untrue of it.

## Cleanup
Nothing needed cleaning: nothing was built or run.
