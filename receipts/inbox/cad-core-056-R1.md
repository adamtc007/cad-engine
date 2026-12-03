# cad-core-056-R1 — what each statement rests on: prefer, choose, and the instructions

## ID
cad-core-056-R1 · branch main · commit 932bff2 (slice 1) · not pushed. Parent: dispatch EOP-DISPATCH-CAD-T8_v0.1, "Rulings on cad-core-056".

**HALTED after slice 1; slice 2 not started.** One sentence of the ruled paragraph is untrue of the engine as built (OQ1): "A figure not known is `?`; a landing not known is left out." A row's spacing is a figure, is not a landing, and refuses `?`. The instructions a client receives are unchanged.

## Done
- `prefer` takes `:rests-on` and `:chosen`; `choose` takes `:rests-on`. The product's line takes neither (as before).
- Every statement but the product's is now counted in the sources line and listed by `--rests-on`, `--chosen` and `--rests-on nothing`, and by cad-mcp's `check`, which uses the same list.
- A section named by `prefer` or `choose` is checked against the V&S's headings, as the others are.
- A `choose` line's `:because` is what it holds chosen: counted as such and listed by `--chosen` (Deviation 1).
- briefs/proa.cad: the `prefer` line has `:rests-on "4.1"`. `--rests-on 4.1` now lists `line 55  prefer proa.beams.main-beam.twin-jointed`.
- The proa's line: `sources  of 41 statements, 41 rest on the V&S, 18 hold something chosen, 0 say neither`.

## Files
- crates/cad-vocab/src/pack/brief.dsl: `:optional` on prefer and choose; the comment on define.
- crates/cad-vocab/src/pack/brief.rs: `concept()` takes every statement but the product's as a source; a choice's reason stands as its chosen text.
- crates/cad-vocab/tests/conceptual_brief.rs.
- briefs/proa.cad: one line.
- docs/eop/EOP-VS-CAD-DSL-001_…md: Appendix G only, regenerated. Appendix F's script reported it current.
- Not touched: crates/cad-mcp, public-api/, any corpus.

## Tests
- Red first: `prefer_and_choose_say_where_they_come_from` failed on "`prefer` takes no `:rests-on`" and "`choose` takes no `:rests-on`"; `the_proas_preference_rests_on_its_section` failed. 50 passed, 2 failed. Then 52 of 52.
- Changed: `rests_on_names_sections_by_number_and_not_on_the_product` now refuses `choose … :chosen` where it refused `prefer … :rests-on`.
- `scripts/check-step.sh` green before the commit (118 s).
- `scripts/check-item.sh` green, run once, after the halt: 118 s (check-all 88 s, conformance 26 s). 0 facts differ; no facts file changed.
- The proa's report before and after slice 1 differs in one line only, the sources count (40 → 41). Boxes, gaps, limit verdicts, modules and where it stands are unchanged.

## The instructions as a client now receives them (unchanged: halted), 1,904 bytes
Taken from the two constants in server.rs; `a_client_is_told_how_to_design_from_a_brief` holds that a client gets them, and passed.
```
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
```
With the ruled text put in place of the "First reading." paragraph they would be about 2,229 bytes, under 6 KB.

## Deviations (with reasons)
1. **`choose`'s `:because` counts as chosen.** The ruling says both words are listed by `--chosen`, and `choose` takes no `:chosen`: its reason is the only text it could be listed with. So a `choose` never reads as saying neither, with or without `:rests-on`.
2. **check-item was run although the item halted**, so that the committed slice is proven.
3. **Slice 2 not started**, including its test of the named values against the lexicon.

## Open questions
1. **(The halt.) "A figure not known is `?`" is untrue of a row's spacing and of a count.** Probed on small briefs with the engine after slice 1:

   | written | result |
   |---|---|
   | `:envelope ? ? ?` (or `? mm`) | accepted, an open question |
   | `limit … :at-most ? mm` | accepted, not yet testable |
   | `limit … :at-most ?` | refused: "a length, a figure with its unit" |
   | `:off 2 :spaced ? mm :along length` | refused: "the spacing of the row, a figure in mm more than 0" |
   | `:off 2 :spaced ? :along length` | refused |
   | `:off 2` (spacing and `:along` left out) | accepted: "its spacing is not said yet" |
   | `:off 2 :along length` | refused: "`:along` goes with a row's spacing" |
   | `:off ? off` | refused: "how many, a whole number of at least one" |
   | `:turned ? deg` | refused: "a figure in deg, not `?`" |

   - The engine itself calls the spacing a figure, and reports it apart from the landing ("spacing is not said yet" against "where it lands is not said yet").
   - An AI following the sentence writes `:spaced ? mm` and is refused.
   - A count not known has no spelling at all: `?` is refused, and leaving `:off` out means one.
   - A sentence that is true of the engine, for the sandbox to rule on, not applied: "A size or a bound not known is `?` (`? mm` on a limit); a landing or a row's spacing not known is left out." It still says nothing of a count not known; whether an AI should then ask the designer, or the engine should take `:off ?`, is a ruling.
2. **"Every statement but the product's says where it comes from: :rests-on …, or :chosen …, or both"** I judged true enough not to halt on, but it should be confirmed. `choose` refuses `:chosen`; it says where it comes from by `:rests-on`, or by its `:because` (Deviation 1). An AI that writes `:chosen` on a `choose` is refused by name. The first-reading paragraph is not where a `choose` is normally written.

## Notes for a later session
- Slice 2 is all that is left: the paragraph in `DESIGNING` (crates/cad-mcp/src/server.rs), and the same text in the `DESIGNING` constant of crates/cad-mcp/tests/stdio.rs, which the test compares whole. That test also asserts the text names exactly two tools.
- The test of named values must read them from the lexicon: `Lexicon::vocabulary(Some("brief"))` is the public way (`Lexicon::get` is private to cad-vocab).
- `concept()` now makes a source of every draft but the product's; a new verb in `VERBS` is counted without a change there.
- Appendix G counts `examples/` only, so the new optional values read as never used.

## Cleanup
/tmp/cc056r1 (probe briefs, reports, gate logs) removed. `df -h ~` shows 463 GB free, so `target/` is kept. No database was touched and no worktree created.
