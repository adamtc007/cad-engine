## ID
cad-core-033-R1 — dispatch EOP-DISPATCH-CAD-T8, row T8.1 (the removed words' remnants), on the rulings of 39cff54. Commits: box A `67598d2`, box B `ef456ee`.

## Done
**Count (step 0, in cad-core-033):** about 25 source files, about 150 lines for the machinery, plus the baselines. Two boxes, as planned. Both fit; neither was cut.

**Box A, the board.** Removed:
- cad-board: `FeatureKind::Boolean` (and `ALL` 13 → 12, its `reactions()` row), `SolidOp`, `Meeting`, `NodeFact::Boolean` and `Fact::Boolean` (the table tier, the outline put), `Board::boolean`, `Board::operands` (public), `Board::boolean_op`, `tool_cut`, `RefExpr::Made`, `RefExpr::RidgesOf`, `RefExpr::DressedBy` with their resolvers `faces_made` and `faces_dressed`, the describe and read-set arms, and the two-solid `between` (the `made_of` branch).
- cad-vocab: `Select::RidgesOf`, `Select::DressedBy`, `ProblemKind::Boolean` (C0081), the `Boolean` arms in feature.rs, boolean.rs, reference.rs, drawing.rs.
- cad-lower and cad-engine: the `FeatureKind::Boolean` arms.
- The Euler catalogue: the "Boolean" kind row leaves with the kind (the table is generated from `FeatureKind::ALL`); the two hand-written gap rows ("fuse / cut / common", "cut, B holding A; common, A and B apart") are struck in the example with "returns with the word", and Appendix B carries them struck. `Reaction::BooleanWithBase` and `Step::Boolean` stay, as ruled.

**Box B.**
- `polar :about <datum axis>` on a feature. Counted per file: program.rs 1, feature.rs 5 places, datum.rs 1 (`datum_axis`), check.rs 1, lower.rs 2, model.rs 1, emit.rs 2, emit test 2 = 9 files. Nothing makes an axis since `axis-through` went, so the branch was unreachable: `PatternKind::Polar { about }` is now `Polar`, `Feature::PolarPattern` loses `about`, `datum_axis` and `turn_centre` go (the centre is the origin). No behaviour changed, so no red test exists for it (a name that is not x, y or z was refused before and still is).
- `scripts/coverage-appendix.py` marks `smallest` and `from` "(written by the board)" in the Pack column; the two leave the zero-use list in G.3.
- `examples/toolroom-lathe/ga-envelopes.svg` and `.pdf` removed (stale FreeCAD exports of TL-GA-000; `sheets/ga-*` supersede them; nothing referenced them).
- Appendices F (current, unchanged), G, B regenerated.

## Files
cad-board: adopt, board, framing, kinds, lib, operand, outline, select, table (src), examples/euler_catalogue.rs. cad-vocab: check, lexicon, problem, program, pack/{boolean,datum,drawing,feature,reference}. cad-lower: lower, model. cad-freecad: emit, tests/emit.rs. cad-engine: build.rs. scripts/coverage-appendix.py. public-api/{cad-board,cad-lower,cad-vocab}.txt, budgets.txt. V&S Appendices B and G (generated). Deleted: ga-envelopes.svg, .pdf. This receipt.

## Tests
- Deleted tests (each): `cad-freecad/tests/emit.rs::a_datum_axis_is_placed_by_numbers_and_a_turn_names_it` (it built a datum line and a polar pattern `about` it; the board can no longer make either). Box A deleted none: the tests that exercised the boolean machinery went with the words in cad-core-032 (solid_ops.rs, fillet_of.rs, removed_words.rs stays).
- check-step: box A 725 s, green (one fmt failure first, fixed); box B 811 s, green (one clippy `unneeded_struct_pattern` first, fixed).
- **check-item passed**, total **131 s**, 10 stages (check-all 94 s, conformance 24 s). **Conformance: t6 48 examples and toolroom 49 examples, 0 facts differ from 1.1.4**; nothing re-recorded.

## Ratchet lines
- `public-api/cad-board.txt`: removed `SolidOp` (+Fuse, Cut, Common, derives), `Meeting` (+six variants, derives), `NodeFact::Boolean`, `FeatureKind::Boolean`, `FeatureKind::ALL` 13 → 12, `Board::operands`, `RefExpr::{Made, RidgesOf, DressedBy}`.
- `public-api/cad-vocab.txt`: removed `Select::{RidgesOf, DressedBy}`, `ProblemKind::Boolean` (+word, why), `PatternKind::Polar::about`.
- `public-api/cad-lower.txt`: removed `Feature::PolarPattern::about`.
- `budgets.txt`: cad-board 358 → 357 (`operands`); cad-vocab 81 and cad-lower 8 unchanged (fields and enum variants, not functions).

## Deviations (with reasons)
1. A fmt failure and a clippy failure each cost a check-step rerun (the first stops at that stage, 1–2 s); the box times above are the green runs.
2. No red test for box A or the `about` removal: the paths were unreachable from source (nothing writes the words), so no program can reach them; the proof is the compiler plus the 0-differ conformance.

## Open questions
1. Remnants left, none named in the ruling: `DatumKind::Axis` and `DatumShape::Line` (lower + emit of a datum line), `Ty::Axis` datum branch in datum.rs (no word makes a datum axis; the `DatumKind` is the board's kind), `EdgeKind::BaseOf`/`ToolOf` (used only by the plate and framing fixtures), `Origin::Dressed` (the kernel's face tag, live). Remove with T8.2 or keep as substrate kinds?
2. The V&S prose that still names `fuse`/`cut`/`common` (Substrate rows, line ~686 `Part::Cut`) is the owner's; unchanged.

Cleanup: no `cargo clean` (548 GB free); no databases, no worktrees; /tmp logs removed.
