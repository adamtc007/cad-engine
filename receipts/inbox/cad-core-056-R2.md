# cad-core-056-R2 — a figure not known is `?`, everywhere; then the instructions

## ID
cad-core-056-R2 · branch main · commits 5de9376 (slice 1), ea15437 (slice 2) · not pushed. Parent: dispatch EOP-DISPATCH-CAD-T8_v0.1, "Rulings on cad-core-056-R1".

Both slices landed. No stop condition met: every sentence of the ruled text was tried against the engine after slice 1 and holds; both briefs under briefs/ read the same; no facts file changed.

## Done
1. **`?` is taken wherever a brief takes a figure.** With its unit or without (`?` or `? mm`, `? off`, `? deg`):
   - a count, `:off ?`
   - a row's spacing, `:spaced ?`. Its `:along` may then be left out.
   - a landing's place, `:at ? ?`, or either one (`:at ? 100 mm`, `:at 0 mm ?`)
   - a turn, `:turned ? :about z` (Deviation 1)
   - a limit's bound written bare, `:at-most ?` (Deviation 2). `? mm` was taken already, as was `?` in an envelope.
2. **Each is an open question, by name and by which figure:**
   - `` `boat.stud`: how many off is `?` (`:off`) ``
   - `` `boat.pad` is 2 off: its spacing is `?` (`:spaced`) ``, or `` `boat.pad`: its spacing is `?` (`:spaced`) `` where the count is `?` too
   - `` `boat.cleat-fix`: where it lands on the top face is `?` along x (`:at`) ``. The axis is named by the face's own two axes; "along x and y" where both are `?`; the line's state is added where a line says `:when`.
   - `` `boat.fin-mount`: how far it is turned is `?` (`:turned`) ``
3. **What wants a `?` is not placed, and says why.**
   - A part whose count or spacing is `?` places no box at all. Its connection reads `not placed` with the reason (`` `boat.stud`: how many off is `?` ``).
   - A connection whose place or turn is `?` places nothing: `not placed  boat.cleat-fix: where it lands on the top face is `?` along x`.
   - The part it would have placed names it: `not placed  boat.cleat: `boat.cleat-fix`: where it lands on the top face is `?` along x`. Before this it read "no connection with a landing reaches it".
4. **Nothing is guessed.** A count of `?` is not one and places no box. A spacing of `?` is not zero and places no copy. A place of `?` is not the face's centre.
5. **What was already there is unchanged.** A landing left out is still "where it lands is not said yet". `:at` left out with a face still lands at the face's centre.
6. **The tree shows the `?`:** `stud  part, ? off, …`, `pad  part, 2 off, ? mm apart, …`. A connection reads `turned ? deg about z` and `at ? 100 mm`.
7. **The form still holds.**
   - `:at ?` (one figure) is refused: a place is two figures.
   - `:spaced ?` on a part one off is refused.
   - `:off 0`, `:spaced 0 mm` and `:turned 45 deg` are refused as before.
   - `:at` with no face is refused as before.
   - `:spaced 100 mm` with no `:along` is refused as before.
8. **cad-mcp's instructions:** the paragraph beginning "First reading." is replaced, word for word and line for line, by the ruled text.
   - The whole is 2,234 bytes.
   - The text uses six named values, `:vision-and-scope`, `:provides`, `:considered`, `:rests-on`, `:chosen` and `:because`. A new test reads each from the lexicon's brief pack.

## Files
- crates/cad-vocab/src/pack/brief.rs:
  - `Draft`'s `off`, `spaced`, `turned` and `at` carry `?`. `Landing::open`, `Turn::open`, `Connection::open_in`.
  - `Row` has a count that may be `?`, and a `Spacing` (not said, `?`, said).
  - The open questions, the tree's display and the parser. A `bound` helper shared by `? mm`, `?` and a figure.
- crates/cad-vocab/src/pack/brief/boxes.rs: a part's extent refused on a count or spacing of `?`; a connection with a `?` neither places nor is verified; an unplaced part names the `?` it waits on.
- crates/cad-vocab/src/pack/brief.dsl: one comment line on `define`. No signature, gloss or example changed.
- crates/cad-vocab/tests/conceptual_brief.rs: four tests.
- crates/cad-mcp/src/server.rs:
  - `DESIGNING`, the paragraph replaced.
  - The constant is now `r#"…"#`, because the text has double quotes.
- crates/cad-mcp/tests/stdio.rs: the same text in its copy of `DESIGNING`, and one test.
- Not touched: briefs/, examples/, public-api/ (the ratchet was green on both steps), docs/eop/ (Appendices F and G: no signature changed, and check-item's `--check` stages were green), cad-engine, cad-board.

## Tests
- **Slice 1, red first:** four new tests in conceptual_brief.rs failed (2 passed, 4 failed, filtered run). Each `?` was refused ("`:off` is how many…", "`:spaced` is a length…", "`:at` is a place…", "`:turned` is a quarter-turn…", "`:at-most` is a length…").
  - Then 56 of 56.
  - The tests:
    - `a_figure_not_known_is_an_open_question_and_places_nothing_that_wants_it`: the small brief GAPS. Asserts the questions, each closure and the reason each part is unplaced; only the hull and the float placed; the limit not yet testable; the hull and float placed exactly as in the same brief with the five `?` lines taken out.
    - `the_tree_shows_a_count_and_a_spacing_not_known`
    - `a_figure_not_known_is_taken_with_its_unit_or_without`: nine spellings, each with its question.
    - `a_question_mark_is_a_figure_and_the_form_still_holds`: seven refusals, each a C0097.
- **Slice 2, red first:** with the test's copy of the text changed and server.rs restored to HEAD, `a_client_is_told_how_to_design_from_a_brief` failed. With the paragraph in place it passed.
  - `each_named_value_the_instructions_use_is_the_lexicons` passes against either server text: it reads the test's copy of the text and the lexicon. Every value it checks has been in the lexicon since cad-core-056-R1.
- **Both briefs read the same.** `scripts/check-brief.sh` was run on briefs/proa.cad and briefs/toolroom-lathe.cad four ways each (the report, `--chosen`, `--rests-on nothing`, `--rests-on 4.1`), with `--sheets`, before slice 1 (its source stashed) and after.
  - The output differs only in the "checked in … ms" timing lines.
  - The sheets are byte for byte the same.
- `scripts/check-step.sh` green before each commit: slice 1 in 123 s, slice 2 in 30 s.
- `scripts/check-item.sh` green, run once, after slice 2: **122 s** (check-all 84 s, conformance 26 s). 0 facts differ. The appendix `--check` stages were green and no facts file changed.

## What was tried of each sentence (slice 2, before the paragraph)
A small V&S (`skiff-vs.md`: sections 1, 2, 2.1, 3, 3.1, 4) and a brief written by the text alone. It was checked with `scripts/check-brief.sh`: the report, `--chosen`, `--rests-on nothing`, `--rests-on 3`, `--rests-on 2.1` and `--sheets`. cad-mcp's `check` answers with the same `printed` and `listed`.

```
define  skiff :kind product :vision-and-scope "skiff-vs.md"
define  skiff.sailing :kind state :rests-on "1"
define  skiff.trailed :kind state :rests-on "4"
define  skiff.floats :kind module :provides "keeps the crew afloat" :rests-on "2"
define  skiff.drive  :kind module :provides "drives the hull by wind" :rests-on "3"
define  skiff.floats.hull :kind part :envelope 4000 mm ? 500 mm :rests-on "2.1"
define  skiff.floats.cleat :kind part :envelope 80 mm 40 mm 40 mm :off ? :chosen "cleats, how many not known"
define  skiff.floats.pad :kind part :envelope 100 mm 100 mm 20 mm :off 2 :spaced ? :chosen "two deck pads, spacing not known"
define  skiff.drive.mast :kind assembly :rests-on "3.1"
define  skiff.drive.mast.tube :kind alternative :rests-on "3.1"
define  skiff.drive.mast.tube.pole :kind part :envelope 80 mm 80 mm 5000 mm :chosen "an alloy tube, 80 across"
define  skiff.drive.mast.wing :kind alternative :rests-on "3.1"
define  skiff.drive.mast.wing.spar :kind part :envelope 300 mm 80 mm 5000 mm :chosen "a wing spar, 300 chord"
connect skiff.drive.mast :to skiff.floats.hull :as mast-step :rests-on "3.1"
connect skiff.mast-step :carried-by skiff.drive.mast.tube.pole :on top :at ? ? :rests-on "3.1"
connect skiff.mast-step :carried-by skiff.drive.mast.wing.spar :on top :at 0 mm 0 mm :turned ? :about z :chosen "a wing turns to the wind"
connect skiff.mast-step :considered "a tabernacle or a keel-stepped mast" :rests-on "3.1"
connect skiff.floats.cleat :to skiff.floats.hull :as cleat-fix :on top :at ? 100 mm :chosen "on deck, place not known"
connect skiff.floats.pad :to skiff.floats.hull :as pad-fix :on top :chosen "pads on deck"
prefer  skiff.drive.mast.tube :rests-on "3.1"
limit   skiff.external-envelope.length :at-most 4200 mm :rests-on "2.1"
limit   skiff.external-envelope.width :at-most ? :rests-on "4"
```

| sentence | tried | result |
|---|---|---|
| the product, naming its V&S (:vision-and-scope) | line 1, the V&S beside the brief | taken; every section rested on found (no open question about one) |
| its states | sailing, trailed | taken; four arrangements (two states × two alternatives) |
| capabilities, each a module that :provides one | floats, drive | `modules` section; each provides; mast-step public between them, cleat-fix and pad-fix private to floats |
| under them its assemblies and parts as boxes | parts and an assembly under the modules | taken; no "in no module" question |
| its named connections | mast-step, cleat-fix, pad-fix | taken |
| alternatives where a private choice is open | tube and wing under mast, `prefer` | "a private choice" open question; side by side |
| a connection :considered where an interface is | `connect skiff.mast-step :considered "…"` | `design conceptual: 1 connection considered`; open question |
| every statement but the product's: :rests-on, :chosen, or both | 14 rest on, 7 chosen; a variant with one line carrying both (pad: `:rests-on "2" :chosen "…"`) | `sources of 21 statements, 14 rest on the V&S, 7 hold something chosen, 0 say neither`; the variant 15 and 7 |
| on choose, its :because | variant: `choose skiff.drive.mast.tube :because "…" :rests-on "3.1"` in place of `prefer` | listed by `--chosen` with its reason; wing set aside |
| A figure not known is `?` | `?` in an envelope, `:off ?`, `:spaced ?`, `:at ? ?`, `:at ? 100 mm`, `:turned ?`, `:at-most ?` | every one taken; each an open question by name and figure; each place it is wanted, not placed, with its reason |
| Never a figure without one of these | variant: `:chosen` taken off the pole's line | `1 says neither`, and `--rests-on nothing` lists line 12 |
| check, show a sheet, list what is open and what you chose | the report, `--sheets` (4 SVGs), `open questions`, `--chosen` | as said |
| ask the check what rests on the sections that changed | `--rests-on 3`, `--rests-on 2.1` | the statements resting on 3 and on 3.1 under it, and the drive module whose capability rests on 3; for 2.1, its two statements |

## The instructions as a client now receives them, 2,234 bytes
Assembled from the two constants in server.rs as `format!("{TOOLS}\n\n{DESIGNING}")` gives them. `a_client_is_told_how_to_design_from_a_brief` holds that a client receives exactly this, under 6 KB.
```
Tools over .cad source files, which they never write. Call vocabulary first to learn the words and outline first on any design, then check, build, interfaces, bom, queries and legal_moves with a file path; inspect reads a STEP file; export writes the design to the file named by to, and render draws a sheet or a view as a PNG, or one of a brief's sheets as SVG.

DESIGNING FROM A BRIEF, IN CONVERSATION WITH A DESIGNER

The product's own Vision & Scope (prose) is the bible. You never change a
figure in it. The designer rules; a ruling goes into its revision record,
and the brief follows.

This server checks a brief and draws it; it never writes the brief's file.
You edit the brief's file yourself, with your own file tools.

First reading. Given a V&S and no brief, write briefs/<product>.cad: the
product, naming its V&S (:vision-and-scope); its states; the capabilities
its intent needs, each a module that :provides one; under them its
assemblies and parts as boxes; its named connections; alternatives where a
private choice is open, and a connection :considered where an interface is.
Every statement but the product's says where it comes from: :rests-on
"<sections of the V&S>", or what it holds chosen (:chosen "<what and why>";
on choose, its :because), or both. A figure not known is `?`. Never a
figure without one of these. Then check the brief, show a sheet, and list
back what is open and what you chose.

When the V&S changes, ask the check what rests on the sections that
changed, and reconsider those statements and no others.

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

## Deviations (with reasons)
1. **`:turned ?` is taken too.** It is not in the ruling's list of what is added. But a turn is a figure: the engine's own refusal called it "a figure in deg, not `?`". Leaving it out would have left "A figure not known is `?`" untrue of the engine, which is a stop condition. It follows item 1's "wherever a brief takes a figure". It reads like the others: an open question by name, and the connection does not place.
2. **A limit's bound takes `?` bare, as well as `? mm`.** cad-core-056-R1's probe found `:at-most ?` refused while `? mm` was taken. Every other figure now takes `?` with or without its unit. Its verdict reads as `? mm`'s does ("its bound is `? mm`" where every part is placed). That wording was left alone so that no existing report changes.
3. **A spacing of `?` may leave `:along` out.** A row's side is not a figure. Requiring it would ask a writer who knows neither to know one. With `:along` it reads "? mm apart along its width"; without, "? mm apart".
4. **An unplaced part names the `?` it waits on**, where a connection to it has one, instead of "no connection with a landing reaches it". The ruling's "what cannot be placed for want of it is reported as not placed with that reason" asks for this. Parts not placed for any other reason read as before.
5. **Count and spacing questions cover assemblies as well as parts.** The open question for a spacing not said (cad-core-049) still asks of parts only, as before. An assembly's `:off ?` would otherwise go unreported.
6. **The test of named values reads the lexicon through the checker.** `Vocab` (what `Lexicon::vocabulary` serves) carries a word's inputs and outputs, not its named values. Widening it would grow the ratcheted surface and the `vocabulary` tool's answers. So the test asks each brief verb, through `check`, for a value it does not take. The refusal lists every value the verb's signature in the lexicon takes (`entry.signature.named` and `optional`). The five verbs themselves come from `Lexicon::vocabulary(Some("brief"))`.

## Open questions
1. **"Each turn after that:" now follows the new "When the V&S changes" paragraph.** The ruled text puts that paragraph between "First reading." and the turns, so "after that" now reads after a V&S change rather than after the first reading. It was applied word for word as ruled, and nothing was reordered.
2. **`:at ? ?` with no face is refused**, as `:at` with no face always was ("write `:on` (or `:from`) with it"). A face is not a figure, so the sentence stands. A writer who knows neither the face nor the place leaves the landing out ("not said yet"). Say if `:at ? ?` alone should mean the same.
3. **The bare-`?` limit's verdict text says "`? mm`".** It could say "`?`" where written bare. The text was left as it was so that no report changes.

## Notes for a later session
- How the parts fit:
  - `Draft.off`, `.spaced` and `.turned` are `Option<Option<_>>`: `Some(None)` is `?`.
  - `Draft.at` and `Landing.at` are `Option<[Option<f64>; 2]>`.
  - `Landing::faces()` is `None` where a figure of the place is `?`, and `Landing::open()` says which.
  - `Connection::open_in(state)` is what boxes.rs reads first. A connection with one neither places nor is verified.
- `Row.count` is `Option<u32>`, `None` for `:off ?`. `Row.spacing` is the `Spacing` enum. Two rows joined copy to copy must still be equal, `?` included.
- `?` is read as a `BareNumber` token whose text is `?`. Its loc is pushed to `bare` so that the reader's C0001 ("a number needs its unit") is dropped. `? mm`, `? off` and `? deg` arrive as literals with `value: None`.
- The test copy of `DESIGNING` in crates/cad-mcp/tests/stdio.rs must change with server.rs's. Both are `r#"…"#` now.
- The before-and-after comparison of the briefs: stash only the crate's src and tests (`git stash push -- crates/cad-vocab/src crates/cad-vocab/tests`). Then run `scripts/check-brief.sh` four ways and with `--sheets`, and diff the two runs. Only the "checked in … ms" lines should differ.

## Cleanup
- /tmp/cc056r2 removed: the probe V&S and briefs, the before and after reports and sheets, the gate logs and the edit scripts.
- `df -h ~` shows 460 GB free, so `target/` is kept.
- No database touched, no worktree created.
