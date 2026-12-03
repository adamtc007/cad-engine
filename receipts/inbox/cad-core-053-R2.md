# cad-core-053-R2 — the app, part 3: the AI's standing instructions (halted: one sentence is untrue of the engine)

## ID
cad-core-053-R2 · branch main · parent 8c31a38 · not pushed. Dispatch EOP-DISPATCH-CAD-T8_v0.1: "Owner's ruling (2026-12-02): the app" (part 3), "the app's first act", "Rulings on cad-core-053".

## Done
Nothing built. **Halted before the fixture** on the prompt's first stop condition. The text says: "This server checks a brief and draws it; **it writes no file.**" The server does write a file: `export` copies the built design to the path named by `to` (crates/cad-mcp/src/server.rs, `export`, the `std::fs::copy(.., &to)`). The instructions already sent say so two sentences earlier ("export writes the design to the file named by to"), so the client would receive both statements together. Not reworded.

## Files
This receipt only.

## Tests
None run: no fixture, no red, no check-step, no check-item. No facts file touched.

## Deviations (with reasons)
No slice and no check-item: there is no change to gate.

## Open questions
1. The sentence. The ruling on cad-core-053 says cad-mcp "writes no `.cad` file", and the intent is that the AI edits the brief itself. Suggested: "This server checks a brief and draws it; it never writes the brief's file." The rest of the paragraph then stands as it is. (Narrower than "writes no .cad file", which would also lean on what `export` does with a `to` ending in .cad: it copies to any path given, with no check of the name seen in server.rs.)
2. That last point on its own: should `export` refuse a `to` ending in .cad? The existing instructions say the tools never write .cad source files. Not tried; read from the code only.

## R/T
Open questions 2 · halt yes · A.12 bumps 0 · Appendix B checks 0.

## The instructions as a client now receives them (unchanged)
> Tools over .cad source files, which they never write. Call vocabulary first to learn the words and outline first on any design, then check, build, interfaces, bom, queries and legal_moves with a file path; inspect reads a STEP file; export writes the design to the file named by to, and render draws a sheet or a view as a PNG, or one of a brief's sheets as SVG.

362 bytes.

## Notes for a later session
- The halt was on the first untrue sentence found from the READ list. The rest of the block was **not** verified against the engine beyond what server.rs's tool descriptions say; in particular "open (`?`)" as a brief figure's value, and a `\` comment on the same line as a statement (briefs/proa.cad puts its comments on the lines above), were not tried.
- check and render of a brief do match the text: no kernel, nothing written by the server, a sheet asked for by name.

## Cleanup
Nothing needed cleaning: nothing was built or run.
