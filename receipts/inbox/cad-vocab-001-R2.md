# cad-vocab-001-R2

## ID
cad-vocab-001-R2 · branch `main` · HEAD `f5fee21` (code; this receipt is uncommitted in the worktree) · pushed: no · parent: EOP-DISPATCH-CAD-T1 item T1.2-R2, tranche T1; answers rulings 1–9 of 2026-10-19 on cad-vocab-001.
First step done as given: the gate passed and `22d2e7d` committed ("rulings on cad-vocab-001; rule 11 amended; receipt filed").

## Done
Every ruling that asked for code is built. `xy` pushes a plane and `sketch` is `( plane -- sketch )` with `:at`, with no context words left (4); features take `:as <name>` and the checked plate is strictly `==` `cad_board::plate()` (3); `Board` owns its labels and the interner is gone (5); a definition that makes sketches or features needs `:as` at the call, with inner names `<name>.<inner>` (6); an unpredicted base reaches later words as `Why::Unpredicted(gap)`, never `NoSolid` (8); attached units read as spaced ones (9); rule 11 counts kinds of input (2). Rulings 1 and 7 needed no code in this item.

## Files
- `crates/cad-board/src/board.rs`: owned labels; `FeatureState::Unpredicted(Gap)`; `Why::Unpredicted(Gap)`; `no_solid`, `base_gap`
- `crates/cad-board/src/plate.rs`: three tests (the gap in `Why`, inheriting the gap, owned labels)
- `crates/cad-vocab/src/check.rs`: rewritten for planes, named-value attachment, `:as`, scoped calls; tests rewritten
- `crates/cad-vocab/src/lexicon.rs`, `lexicon.dsl`: `xy` and `sketch` signatures, `:labels`, `Op::PushPlane`
- `crates/cad-vocab/src/reader.rs`: attached units
- `crates/cad-vocab/src/problem.rs`, `types.rs`: `Ty::Plane`; `NameRequired`; three frame problems retired
- `crates/cad-vocab/tests/plate.rs`: strict equality; label-swap tests dropped
- `examples/plate.cad`: both sketch lines `( plane -- sketch )`; `bore through pocket :as hole`
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: a "Stack value types" section, staged by the owner mid-session, went into `f5fee21` (Deviation 11)

## Tests
- `scripts/check-all.sh` exited 0 (`check-all: green`), run unpiped and `&&`-chained into the commit: fmt, clippy `-D warnings`, debug and release.
- Debug and release, each: cad-board 65 passed; cad-vocab 88 unit + 6 integration passed; cad-freecad round-trip 2 passed; 0 failed, 0 ignored.
- Item by item: 1 `xy_pushes_a_plane_and_sketch_takes_it`, `a_sketch_with_no_plane_underflows_and_does_not_cascade`, `xy_pushes_a_plane_and_no_word_is_a_context_word`, `the_example_uses_the_plane_comment_on_both_sketch_lines`. 2 `the_example_yields_cad_boards_plate_strictly` (plain `==`), `a_feature_is_labelled_by_its_word_unless_told_otherwise`. 3 `labels_are_owned_strings`. 4 `a_definition_called_twice_under_two_names_makes_two_scoped_trees` (labels `Left.b.b`, `Left.pad`, `Right.b.b`, `Right.pad`), `calling_a_naming_definition_without_as_is_an_error_with_a_span`, `the_same_as_twice_collides_on_the_inner_name`. 5 `pocket_after_an_unpredicted_base_carries_the_gap` (board), `a_pocket_after_an_unpredicted_pad_is_refused_with_the_gap` (source). 6 `attached_units_read_as_spaced`, `attached_and_spaced_units_check_identically`, `a_bare_number_is_still_an_error`, `an_unknown_unit_is_an_error` (`10 in`: bare number plus unknown word; `10in`: `BadUnit`). 7 `no_base_word_has_more_than_two_kinds_of_input` (replaces the pinned test), `a_definition_with_three_kinds_of_input_is_refused`, `a_like_unit_group_is_not_too_many_inputs`.
- Mutation check (red proven): (M1) `Why` drops the gap; (M2) `:as` not required on a naming definition; (M3) attached units rejected; (M4) no forward attachment of named values; (M5) rule 11 counting inputs, not kinds; (M6) no scope for inner names; (M7) `:as` ignored. Each failed 1–10 tests; restored, byte-identical.
- No review rounds run.

## Deviations
1. **A named value goes to the word before it if that word takes it, otherwise to the word after.** Reason: the prompt fixes the text `xy :at 0 mm sketch outline` while ruling 4 puts `:at` on `sketch`, and `:as hole` trails `pocket`. This one lexical rule gives both, with no hidden state: the value is carried to the next word at once (`sketch :at 0 mm outline` also works). Open question 1.
2. **`:as` takes a bare word, and is accepted by `pad`, `pocket` (lexicon flag `:labels true`) and by definitions that make something.** Anywhere else it is `NamedValue Unknown`. The default label is the word, and a label is the scoped path with its first letter upper-cased (`hole` → `Hole`, `left.pad` → `Left.pad`).
3. **"A definition that binds names" is read as one that makes any sketch or feature**, found by checking its body (and the definitions it calls). Such a definition must be called `:as <name>`, including from inside another definition.
4. **On a missing `:as`, the body is still expanded, under the placeholder scope `_`,** after `NameRequired` is reported. Reason: otherwise every word after the call is reported for what the one mistake left undone. The board of an erroring run therefore holds `_.…` nodes.
5. **Ruling 8 needed two cad-board additions beyond owned labels:** `FeatureState::Unpredicted(Gap)` (the checker records it when `postcondition` returns a gap) and `Why::Unpredicted(Gap)`. A build on an unpredicted base inherits the gap (`Checked::Unpredicted`), not `BaseNotBuilt`. `pad` onto an unpredicted base stays legal (and unpredicted).
6. **Rule 11 amended is implemented as "more than two distinct input types" on definitions.** `TooManyInputs.count` now counts kinds. The base lexicon is pinned by test: no word has more than two kinds; `rect` and `circle` have three positional inputs (two kinds each).
7. **The plate example:** both sketch lines now carry `( plane -- sketch )`. The second had no comment before; I added it ("likewise"). The pocket line carries its comment after `:as hole`.
8. **Units:** a number followed directly by letters is read as number plus unit (`10mm`, `Ø20mm`); an unknown attached unit is `BadUnit` (`10in`, `2d`); spaced `10 in` stays a bare number (and `in` an unknown word). Only `mm` and `deg`.
9. **Definitions are checked by running their body, and a call of a labelled definition inside a body runs that body too,** so inner names are visible to the rest of the outer body. Before, a call in Infer mode applied the signature only.
10. **Retired problem kinds** `NoFrame`, `FramePending`, `UnusedFrame` (codes C0021–C0023 are unused); new `NameRequired` is C0036.
11. **`docs/eop/…Vision-and-Scope.md`** was staged by the owner while I worked (a "Stack value types" section) and went into `f5fee21` with my `git add`. I left it in. My stack types go beyond its list (Open question 4).
12. Tests were written with the code (convention); red is proven by the seven mutations above. The label-swap tests are dropped, as asked; the hand-built board test stays.

## Open questions
1. Deviation 1: is "forward if the word before does not take it" the intended reading of `xy :at 0 mm sketch outline`? The alternative is `:at` on `xy`, which makes a plane carry an offset.
2. Two features with the same default label (two `pad`s) both get `Pad`, and `Board::find` returns the first. Should labels be unique (an error, or numbering)?
3. Should a definition's `:as` also bind a reference to its result (`slab :as left` then `left` for the solid)? Today it only prefixes inner names.
4. The V&S "Stack value types" lists Length, Angle, Ratio, Point2/3, Direction, Axis, Plane, Placement; the checker also has Diameter, Anchor, Terminator, Sketch, Solid. Extend the section, or map these onto its types?
5. A `pad` onto an unpredicted base is legal and itself unpredicted. Should it be refused with the gap, like `pocket`?

## R/T
Open questions raised: 5 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0 · tranche T1 running total: 22 open questions, 0 halts.

## INV
Not applicable: T1.2-R2 touches neither the money nor the universe.
