# cad-vocab-001

## ID
cad-vocab-001 · branch `main` · HEAD `043307a` (code; this receipt is uncommitted in the worktree) · pushed: no · parent: EOP-DISPATCH-CAD-T1 item T1.2, tranche T1 (answers the Q2 refinement of 2026-10-19: the lexicon in an AtomBag, the program as cad-vocab's own word stream).
First step done as given: the gate passed and `7478736` committed ("rulings on cad-board-001-R2; T1 entry gate met; receipt filed").

## Done
New crate `cad-vocab` (`pub mod api;`). Lexicon: nine words as atoms of kind `word` in a `dsl-ast` AtomBag, each with signature, gloss, example and a binding to the cad-board `Word` where one exists; a word missing any of the three is refused at construction; `vocabulary()` serves them.
Reader: concatenative source to a word stream with line/column spans (unit literals, `Ø`, named values, `\` and stack comments, definitions; a bare number is an error). Checker: symbolic execution against a cad-board Board, with the board's `verdict` deciding legality and reporting its Why; stack effects, stack comments and definition signatures verified; output is dsl-diagnostics plus the Board.
`examples/plate.cad` reads and checks clean and yields the board hand-built with cad-board's API (strictly equal), and `plate()` but for one label (Deviation 3).

## Files
- `crates/cad-vocab/Cargo.toml`, `src/lib.rs`
- `src/lexicon.rs`, `src/lexicon.dsl` (the nine words, s-expression source)
- `src/reader.rs`, `src/check.rs`, `src/problem.rs`, `src/types.rs`
- `tests/plate.rs`
- `examples/plate.cad` (as given)
- `Cargo.toml` (workspace): `dsl-parser` and `cad-vocab` added to the workspace table; `Cargo.lock`

## Tests
- `scripts/check-all.sh` exited 0 (`check-all: green`), run unpiped and `&&`-chained into the commit: fmt, clippy `-D warnings`, debug and release.
- Debug and release, each: cad-vocab 58 unit + 5 integration passed; cad-board 62 passed; cad-freecad round-trip 2 passed; 0 failed, 0 ignored.
- Red tests asked for, all present: bare numbers `40 20 origin rect` fail with spans (`bare_numbers_fail_with_spans_and_no_cascade`, `bare_numbers_are_errors_with_spans`); `bore through pocket` before `pad` is `Illegal{pocket, NoSolid}` at the word (`pocket_before_pad_is_illegal_with_the_boards_why`), and the literal `bore pocket` is illegal plus a stack underflow; a definition without an example, gloss or signature is refused; a signature `( -- solid )` on a body yielding a sketch is refused (`a_signature_that_disagrees_with_its_body_is_refused`).
- Mutation check (red proven): (M1) board legality ignored fails 3 tests; (M2) definition signature not compared with its body fails 2; (M3) bare number not reported fails 5; (M4) lexicon accepts a word without an example fails 1; (M5) definition without an example accepted fails 2; (M6) stack comments unchecked fails 1. Restored, byte-identical.
- No review rounds run.

## Deviations
1. **`dsl-parser` added to the workspace table** (same repo, same tag `eop/ca-reuse-001-walk-3`, rev `3665e58`; the dsl family stays on one rev). Reason: a word's slots are read from `dsl_parser::RawValue`, which `dsl-ast` and `dsl-atoms` do not re-export. `dsl-ast` already depends on it. The prompt named three dsl dependencies. This is the only import-law-adjacent change.
2. **The AtomBag fits the lexicon; no local table.** It can only be built by parsing s-expression source (`AtomParser::parse`) against a `KindCatalogue`, so the lexicon is `lexicon.dsl`, classified under a `cad-lexicon-v0.1` catalogue with one kind, `word`. A parameter is a nested atom `(label type)`; the bag does not classify nested atoms and keeps them verbatim. Not forked.
3. **"A Board equal to plate()" holds with one exception, and the board is the predicted one.** The source names no feature, so the checker labels features by their word: `Pad`, `Pocket`; `plate()` calls its pocket `Hole`. Sketch labels are the source name with the first letter upper-cased (`Outline`, `Bore`). Tested two ways: strict `==` against a board built in the test with cad-board's own API, and the `Debug` text of the checked board equal to `plate()`'s after swapping that one label. It equals `plate()` and not `plate_declared()` because the checker records the solves and builds the board predicts (solver 0 where the ledger balances; `postcondition` for pad and pocket). Reason: `pad` is legal only on a sketch the board holds as fully constrained, so symbolic execution has to carry predictions. Nothing here asks the solver or the kernel.
4. **Reading of the stack comments and `xy`.** A stack comment is a declared signature, checked against the last word executed on the same line (an orphan comment is an error). Line 1 of the plate forces `sketch` to be `( -- sketch )`, so `xy :at 0 mm` is a pending-plane context word (signature `( -- )`, named `:at length`), consumed by the next `sketch`; it is not a stack value. `end-sketch` is `( sketch -- )`: it consumes the handle `sketch` leaves. `pad` and `pocket` do not take the base solid (`pocket` is `( sketch terminator -- solid )` as given; the base is the board's tip), so both solids stay on the stack: the plate ends with `[solid, solid]`. Reported as `Report.stack`, not as a problem.
5. **Rule 11 against the given example.** `rect` and `circle` each take three positional inputs (`w h anchor`, `x y d`); rule 11 says more than two take named values. The example is fixed by the prompt, so the rule is enforced on definitions (`TooManyInputs`) and the two base words are pinned by `words_with_more_than_two_inputs_are_pinned`.
6. **Definition syntax.** `\` runs to the end of the line, so the gloss and the example are two comment lines: `\ gloss` then `\ example: ...`, directly after the signature. A definition's signature names types, not labels. A definition is checked on its own (types and contexts, inputs inferred from the body) and expanded at each call, so the board checks legality at the call.
7. **Board labels are interned.** `Board` names are `&'static str`; source names are leaked once per distinct name through a small interner. Safe code, bounded by the number of distinct names. The cost lands on `Board`'s API (Open question 5).
8. **Numbers are checked and then discarded.** Types and positivity (greater than zero) are checked; the plate's 40, 20 and 10 mm do not reach the Board, which holds no dimensions or frames. The reader's tokens keep them for lowering.
9. **Checks beyond the prompt, all by construction:** one profile per sketch; unique names (a word cannot be a name); an unused plane, an unclosed or empty sketch; named values (missing, unknown, duplicate, wrong type); `pad` also requires the given sketch to be the free one, since the board only says some sketch is; `LongDefinition` (more than 7 words) is a warning, not an error. Problems have codes `C0001`–`C0035`, and `Report.unpredicted` carries the count of builds the board could not predict (ruling R2.1).
10. **Cascade suppression:** an error leaves a poison value that satisfies any type, and a refused or failed sketch is closed quietly, so one mistake yields one problem.
11. Tests were written with the code, not before; red is proven by the six mutations above (the repo's convention).

## Open questions
1. Is adding `dsl-parser` to the workspace table (Deviation 1) accepted, or should `dsl-ast` or `dsl-atoms` gain a re-export of `RawValue`?
2. Rule 11 vs `rect` and `circle` (Deviation 5): rewrite them with named values (`40 mm 20 mm :at origin rect`), or amend the rule for stack values that are anchors and sizes?
3. The label of an unnamed feature (Deviation 3): accept `Pocket`; give `pocket` an optional trailing name (`bore through pocket hole`); or derive it? And is "equal but for one label" enough, or must `plate()` change to `Pocket`?
4. Is the pending-plane reading of `xy` right (Deviation 4), or should `xy` push a plane and `sketch` be `( plane -- sketch )`? The latter makes line 1's comment `( -- sketch )` wrong.
5. Should `Board` own its names (`String`) so source names need no interning (Deviation 7)? It is a cad-board API change.
6. Definitions are expanded at the call site, so names bound inside one are global and a second call gives `NameTaken`. Should names inside a definition be scoped, or definitions stay for words that do not name sketches?
7. A sketch holds one profile because `Board` keeps one shape per sketch. Multi-profile sketches (a rectangle with holes) need a board change; when?
8. A pad onto an existing solid cannot be predicted (`Gap::NeedsRehearsal`); it is reported and counted, but the feature stays `Declared`, so a later pocket then reads "no solid". Should legality carry the gap so the reason is the gap and not `NoSolid`?
9. Units: `10mm` (attached) is a bare number and the units are `mm` and `deg` only. Which units, and is the spaced form the only one?

## R/T
Open questions raised: 9 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0 · tranche T1 running total: 17 open questions, 0 halts.

## INV
Not applicable: T1.2 touches neither the money nor the universe.
