# cad-core-053-R3 — the app, part 3: the AI's standing instructions

## ID
cad-core-053-R3 · branch main · HEAD d6b83f7 (slice 2; this receipt follows) · parent cb153f1 · not pushed. Dispatch EOP-DISPATCH-CAD-T8_v0.1: "Owner's ruling (2026-12-02): the app" (part 3), "the app's first act", "Rulings on cad-core-053-R2".

## Done
cad-mcp's instructions carry "DESIGNING FROM A BRIEF …" after the tools paragraph, word for word (46e917d). `export` refuses a target whose name ends in .cad, in any case, before building anything (d6b83f7). No halt.

## Files
crates/cad-mcp/src/server.rs · crates/cad-mcp/tests/stdio.rs · this receipt.

## Tests
- Slice 1 red: `a_client_is_told_how_to_design_from_a_brief` failed on the old instructions. Green after.
- Slice 2 red: `export_refuses_a_cad_target_and_leaves_it_as_it_was` got a built answer, 8249 bytes of STEP written over the scratch .cad. Green after. Export to other targets: the existing export test, unchanged.
- check-step green on both commits (cad-mcp stdio 46 passed; 32 s for slice 2).
- check-item green, run once: total 87 s, 11 stages, 0 failed; conformance 0 facts differ (t6 53, toolroom 49, proa 19). No facts file changed.

## Deviations (with reasons)
1. check-step was run twice before slice 1's commit (once to read it, once to gate the commit). Rule 3(e) asks for once.
2. Each red was observed with `cargo test --release -p cad-mcp --test stdio <name>`, outside the gate's profile. This also rebuilt `target/release/cad-mcp`, **the binary the owner's app runs**: it now stands at 08:52:15, which has the new instructions and **not** the export refusal. check-item does not rebuild it. The session did not rebuild it (nothing beyond the gate; ruled on cad-core-052 that the sandbox does).
3. "In any case": x.CAD is refused too, since the Mac's file names take no notice of case.
4. "Each tool the text names": the test takes the names from tools/list, finds those that appear as words in the text, and asserts there are two. The count 2 is typed; the names are not.

## Open questions
1. The refusal looks at the target's name only. A link with another name that points at a .cad file would be followed by the copy (read from the code, not tried). Close it, or leave it?

## R/T
Open questions 1 · halt no · A.12 bumps 0 · Appendix B checks 0.

## The instructions as a client now receives them
1904 bytes (limit 6 KB), read from `initialize` on target/test-release/cad-mcp.

````text
Tools over .cad source files, which they never write. Call vocabulary first to learn the words and outline first on any design, then check, build, interfaces, bom, queries and legal_moves with a file path; inspect reads a STEP file; export writes the design to the file named by to, and render draws a sheet or a view as a PNG, or one of a brief's sheets as SVG.

DESIGNING FROM A BRIEF, IN CONVERSATION WITH A DESIGNER

The product's own Vision & Scope (prose) is the bible. You never change a
figure in it. The designer rules; a ruling goes into its revision record,
and the brief follows.

This server checks a brief and draws it; it never writes the brief's file.
You edit the brief's file yourself, with your own file tools.

First reading. Given a V&S and no brief, write briefs/<product>.cad:
the product, its states, its assemblies and parts as boxes, its named
connections, and alternatives wherever the V&S has not decided. Every
figure is one of three things: the V&S's, open (`?`), or chosen by you.
Mark which in a `\` comment on its line: `V&S <section>` or `CHOSEN` with
your reason. Never a figure without one of these. Then check the brief,
show a sheet, and list back what is open and what you chose.

Each turn after that:
1. Say the designer's intent back as the statements you will change.
2. Edit the brief. Check it.
3. Report what changed in the verdicts, in plain words, with the figures.
4. Show the sheet where the change is seen (render, by the sheet's name).
5. Say anything you chose that the designer did not say.

A limit not met is a finding, not an error: report it and by how much. Do
not move a figure to make a limit met. Where the structure itself is
undecided, keep the alternatives side by side; choose one only when the
designer does, with the designer's reason. Use the designer's names for
things. Ask when a valid brief needs something only the designer knows.
````

## Notes for a later session
- Before the owner restarts the app: `cargo build --release -p cad-mcp` (deviation 2).
- A `cargo test --release` on cad-mcp replaces the app's binary.
- The `export` tool's own description does not mention the refusal (not asked); the instructions' first paragraph already says the tools never write .cad source.
- Whether a sheet returned as SVG text is seen as a picture in a conversation is still open (rulings on cad-core-052, point 3); the new text says "show a sheet".

## Cleanup
The session's scratch files in /tmp removed. No databases. target/ kept (477 GB free).
