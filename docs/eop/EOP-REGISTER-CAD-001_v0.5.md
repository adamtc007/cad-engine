# EOP-REGISTER-CAD-001 v0.5 — The register's fifth run

Parent: EOP-DISPATCH-CAD-T6 v0.1 (T6.5); EOP-VS-CAD-DSL-001 "The register" (the five patterns, the two safety rules), Law 14, Law 10, "The outline", Appendix B. Receipt: cad-core-016. The fifth run reads as the fourth over the complete lathe: every example the T6 sub-assemblies added (the tailstock's, the carriage's, the feed's, the drive's and the motor's parts), and the tests' corpus, whose bounded volume run is now the lathe's twenty edits across its sub-assemblies (T6.5), not the spindle's. It subtracts every proposal v0.1 to v0.4 ruled. Its ids are its own.

Written by `scripts/register.py proposals` at `c5a18f3` over the corpus below: `conformance/1.1.4.facts`, every example's outcome rebuilt headless once through the MCP server (`build` and `outline`), the receipts in `~/eop-inbox/done/cad-*.md`, and the tests' corpus; no source is read (the examples are built by `collect`, never parsed). Execution layer, not intent (AGENTS rule 13).

**Nothing here is applied.** Each row is a proposal with the runbooks (the facts' keys, the source lines, the receipts' items) that support it; the owner rules on each in the Ruling column, as on a receipt. **A proposal is a stated condition the ledger or checker could verify, never a frequency** (V&S, the register's second rule): a count the register cannot state a condition for is listed under "Evidence the register does not propose", with why. The register never feeds `legal_moves` without a ruling in between. The next run is written beside this one, never over it, so the rulings here stand; what they rule is subtracted from it.

Proposals: 3 ((a) 3, (b) 0, (c) 0, (d) 0, (e) 0); evidence not proposed: 103; ruled before and subtracted: 5.

## Scoreboard (proposals)

| Id | Pattern | Proposal | Condition | Evidence | Would change | Supported by | Ruling |
| --- | --- | --- | --- | --- | --- | --- | --- |
| REG-A1 | (a) | Appendix B row: groove of 4 line on plane → (+2,+3,+1,+3,0,+1), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | a groove of a profile of 4 line, sketched on a datum plane, into pad of 4 line | 2 steps settled (+2,+3,+1,+3,0,+1), 2 designs (feed-bearing-block, feed-half-nut), 2 families; no step of the class settled otherwise | Appendix B | feed-bearing-block feature.bored, feed-half-nut feature.bored, cad-core-002 dev 2, cad-core-002 dev 4, cad-core-014 dev 2, cad-core-015 dev 3, cad-ref-002 que 1 | accepted 2026-10-26 under the REG-A1 conditions (strictly inside, apart from every earlier cut; the face named is not a condition) — T6.6 — **landed 2026-10-26 (cad-core-019)**: `cad-vocab/tests/register_a.rs`, `cad-engine/tests/catalogue.rs` `register_v05_rows_are_predicted_and_the_kernel_agrees` |
| REG-A2 | (a) | Appendix B row: pocket through of 4 circle on plane → (+8,+12,+4,+12,0,+4), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | a pocket of a profile of 4 circle, through to the far side, sketched on a datum plane, into groove of 4 line | 2 steps settled (+8,+12,+4,+12,0,+4), 2 designs (feed-bearing-block, feed-half-nut), 2 families; no step of the class settled otherwise | Appendix B | feed-bearing-block feature.bolted, feed-half-nut feature.bolted, cad-asm-005 dev 2, cad-asm-005 que 2, cad-asm-007 dev 2, cad-asm-007 dev 5, cad-board-001-R2 dev 6, cad-board-001-R2 dev 8 (+41) | accepted 2026-10-26 under the REG-A1 conditions (strictly inside, apart from every earlier cut; the face named is not a condition) — T6.6 — **landed 2026-10-26 (cad-core-019)**: `cad-vocab/tests/register_a.rs`, `cad-engine/tests/catalogue.rs` `register_v05_rows_are_predicted_and_the_kernel_agrees` |
| REG-A3 | (a) | Appendix B row: pocket to-depth of 4 line on plane → (+8,+11,+3,+3,0,0), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | a pocket of a profile of 4 line, to a depth short of the far side, sketched on a datum plane, into groove of 4 line | 2 steps settled (+8,+11,+3,+3,0,0), 2 designs (drive-pulley, motor-pulley), 2 families; no step of the class settled otherwise | Appendix B | drive-pulley feature.keyed, motor-pulley feature.keyed, cad-asm-005 dev 2, cad-asm-005 que 2, cad-asm-007 dev 2, cad-asm-007 dev 5, cad-board-001-R2 dev 6, cad-board-001-R2 dev 8 (+41) | re-ruled 2026-10-26 on cad-core-018 OQ1: the REG-A1 condition cannot hold (the keyway's floor breaks into the bore); the row's own condition is *a rectangle along the axis, sketched on a datum plane, cut from the bore into the hub, its floor across the bore's wall, open at both ends of the bore, clear of the seam, apart from every other earlier cut* (the two further conditions ratified on cad-core-019 OQ1; a keyway short of an end stays the kernel's) — **landed 2026-10-26 (cad-core-019)**, `Step::Keyway` (+8,+11,+3,+3,0,0); covering tests as A1/A2 |

## Ruled before (subtracted)

Proposals this run found again that a ruled register already ruled (cad-core-007 ruling 5): the ruling stands, so they are not proposed.

| Proposed again | Ruled at | Ruling |
| --- | --- | --- |
| (c) pack word `stock ( w h t -- solid )`: a block of stock w by h, t thick, squared on the base plane at the origin | v0.1 REG-C1, v0.2 REG-C1 | **Rejected 2026-10-24.** It hides the base sketch; `blank`/`pad` already read as stock, and every example's first lines would change for no gain in meaning. / rejected, as at v0.1 (the lexicon stays small; a block is two words); the register subtracts ruled proposals from v0.3 (cad-core-007 ruling 5) |
| (c) pack word `drill-through ( faces point2… :dia d -- solid )`: holes Ø d drilled through from the face at the points | v0.1 REG-C2, v0.2 REG-C2 | **Accepted 2026-10-24, into the shop library** (`examples/shop.cad`), not the base lexicon: derived words live in a library until use across projects earns a base-word ruling at an exit (T4.5). / already ruled at v0.1: a library word in shop.cad, which now drills patterns; not a base word (cad-core-007 ruling 7) |
| (c) pack word `round-corners ( solid r -- solid )`: the corners of the block rounded r: the vertical edges of its sides | v0.1 REG-C3, v0.2 REG-C3 | **Not yet 2026-10-24.** One family; the register's own independence rule applies to (c) as to (a). Re-propose when a second blank uses it. / not yet, as at v0.1; re-proposal subtracted from v0.3 |
| (c) pack word `blind-bore ( faces point2… :dia d :depth length -- solid )`: holes Ø d bored to the depth from the face at the points | v0.1 REG-C4 | **Accepted 2026-10-24, into the shop library**, as REG-C2 (T4.5). |
| (d) rehearsal budget split by word class, in proportion to each class's undecided steps (this corpus: feature/pocket 54%, feature/pad 25%, feature/groove 14%, feature/import 5%, feature/fillet 2%, feature/polar 2%); `legal_moves` lists a class decided at the intent tier before one undecided in half its steps or more | v0.1 REG-D1, v0.2 REG-D1 | **Accepted 2026-10-24 as ordering, not as a split budget:** undecided classes come after decided ones in `legal_moves`, and rehearsal plays forks of the decided classes first; the budget stays one number per build (T4.5). / landed at T4.5 (decided classes first); the proportional budget is not adopted — budgets follow the register's conditions, not its frequencies (V&S, The register) |

## Evidence the register does not propose

| Pattern | What the corpus shows | Why it is not proposed |
| --- | --- | --- |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 12 settled in bed, carriage-saddle, drive-mount, tailstock-base, tailstock-body with (+4,+6,+2,+2,0,0), (+6,+10,+3,+4,0,+1), (+8,+12,+4,+4,0,0), (+8,+12,+5,+6,0,0) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | groove `NeedsRehearsal(BooleanWithBase)`: 4 settled in drive-pulley, motor-pulley with (+4,+6,+4,+6,0,0), (+4,+8,+4,+4,0,0) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | import `Imported`: 3 settled in motor-rotor, motor-stator, spigot-cap-import with (+6,+9,+6,+9,+1,+1), (+14,+21,+11,+21,+1,+4), (+14,+21,+12,+15,+1,0) | an import's counts are its file's: there is no source to predict them from |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 2 settled in bed with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 2 settled in carriage-tool-post, tailstock-base with (+4,+6,+2,+2,0,0), (+8,+12,+5,+6,0,0) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | groove `NeedsRehearsal(BooleanWithBase)`: 1 settled in motor-pulley with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | groove `NeedsRehearsal(BooleanWithBase)`: 1 settled in drive-pulley with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | groove `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-quill with (+6,+9,+5,+9,0,+1) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-body with (+8,+12,+5,+6,0,0) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-saddle with (+8,+12,+5,+6,0,0) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-body with (+10,+15,+5,+5,0,0) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-cross-slide with (+8,+12,+5,+6,0,0) | too thin: one design; wants a second history |
| (a) | pattern `NeedsRehearsal(Transform)`: 1 settled in spindle with (+184,+276,+115,+138,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-cross-slide with (+4,+6,+4,+6,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-tool-post with (+4,+6,+4,+6,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-body with (+8,+12,+4,+12,0,+4) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+4,+12,0,+4) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-base with (+8,+12,+4,+12,0,+4) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-saddle with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in bed with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in drive-mount with (+8,+12,+4,+12,0,+4) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-base with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in drive-mount with (+8,+12,+4,+12,0,+4) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in bed with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-saddle with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+16,+24,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+12,+20,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-quill with (+10,+14,+5,+6,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-body with (+8,+12,+3,+2,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-cross-slide with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in feed-leadscrew with (+8,+9,+1,+1,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in carriage-cross-slide with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in tailstock-body with (+4,+6,+2,+6,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in spindle-housing-choice with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in drive-mount with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | groove settled (+2,+3,+1,+3,0,+1) 2 times in 2 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pad settled (+8,+12,+5,+6,0,0) 4 times in 4 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+2,+3,+1,+3,0,+1) 3 times in 3 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+4,+6,+4,+6,0,0) 2 times in 2 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+8,+12,+4,+12,0,+4) 5 times in 5 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+8,+12,+4,+4,0,0) 4 times in 4 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+8,+12,+8,+12,0,0) 8 times in 7 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (b) | fillet across a wall: spindle-housing-choice choice.flange-edges 5 mm refuted (r 5, t 8); spindle-housing-choice choice.flange-edges 3 mm built (r 3, t 8) | one refutation: the condition is stated (a fillet of size r on both horizontal edges of a pad's sides, the pad t long: refused where r ≥ t/2, r/t ≥ 0.5 (the two roundings meet across the side), r/t the record's ratio across the wall) and separates it from the survivor, but it has not recurred |
| (c) | `pocket to-depth of 4 line`: 34 times in 16 designs (carriage, carriage-cross-slide, carriage-tool-post, drive, drive-pulley, feed, feed-leadscrew, headstock, lathe, motor-pulley, spindle, spindle-in-shell, tailstock, tailstock-base, tailstock-body, tailstock-quill), 16 families | already a word: `throat` expands to it |
| (c) | `pocket through of circle`: 19 times in 11 designs (bearing-cap, headstock-parts, lathe, plate, spindle-housing, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, tailstock, tailstock-body), 8 families | already a word: `shank-hole` expands to it |
| (c) | `groove of 4 line`: 25 times in 10 designs (drive, drive-pulley, feed, feed-bearing-block, feed-half-nut, headstock, lathe, motor-pulley, spindle, spindle-in-shell), 10 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 4 line \| pad of 4 line`: 34 times in 9 designs (bed, carriage, carriage-saddle, drive, drive-mount, lathe, tailstock, tailstock-base, tailstock-body), 9 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 4 line \| pocket through of circle`: 9 times in 8 designs (bearing-cap, headstock-parts, plate, spindle-housing, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 5 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `groove of 4 line \| pocket to-depth of 4 line`: 9 times in 7 designs (drive, drive-pulley, headstock, lathe, motor-pulley, spindle, spindle-in-shell), 7 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 circle`: 21 times in 7 designs (drive, drive-mount, headstock, headstock-housing, lathe, tailstock, tailstock-base), 7 families | already a word: `blind-bore` expands to it |
| (c) | `pad of 4 line \| pocket to-depth of 4 line`: 9 times in 6 designs (carriage, carriage-tool-post, lathe, tailstock, tailstock-base, tailstock-body), 6 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 4 line \| pocket to-depth of 4 circle`: 6 times in 5 designs (drive, drive-mount, headstock, headstock-housing, lathe), 5 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 circle \| pocket through of 4 circle`: 6 times in 5 designs (headstock, headstock-housing, lathe, tailstock, tailstock-base), 5 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 4 line`: 6 times in 5 designs (drive, lathe, motor-pulley, tailstock, tailstock-quill), 5 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 6 line`: 6 times in 5 designs (drive-pulley, lathe, spigot-cap, tailstock, tailstock-clamp), 5 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `chamfer edges around`: 4 times in 4 designs (headstock-parts, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `fillet edges sides-of edges-of vertical \| chamfer edges around`: 4 times in 4 designs (headstock-parts, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `groove of 4 line \| groove of 4 line`: 10 times in 4 designs (drive, drive-pulley, lathe, motor-pulley), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `groove of 4 line \| pocket through of 4 circle`: 6 times in 4 designs (feed, feed-bearing-block, feed-half-nut, lathe), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 2 circle`: 6 times in 4 designs (drive-cap, headstock, lathe, nose-cap), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 2 circle \| pocket through of 4 circle`: 6 times in 4 designs (drive-cap, headstock, lathe, nose-cap), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 4 line \| groove of 4 line`: 6 times in 4 designs (feed, feed-bearing-block, feed-half-nut, lathe), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 4 line \| pocket through of 4 circle`: 4 times in 4 designs (lathe, spindle-housing-blind, tailstock, tailstock-body), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 5 arc circle`: 4 times in 4 designs (bearing-shell, headstock, lathe, spindle-in-shell), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 5 arc circle \| pocket through of 4 circle`: 4 times in 4 designs (bearing-shell, headstock, lathe, spindle-in-shell), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of 8 circle \| pocket to-depth of 4 line`: 4 times in 4 designs (headstock, lathe, spindle, spindle-in-shell), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of circle \| pocket through of 4 circle`: 5 times in 4 designs (bearing-cap, headstock-parts, spindle-housing-drawing, spindle-housing-interfaces), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 line \| pattern polar`: 4 times in 4 designs (headstock, lathe, spindle, spindle-in-shell), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 line \| pocket through of 8 circle`: 4 times in 4 designs (headstock, lathe, spindle, spindle-in-shell), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 18 line`: 4 times in 4 designs (headstock, lathe, spindle, spindle-in-shell), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 18 line \| groove of 4 line`: 4 times in 4 designs (headstock, lathe, spindle, spindle-in-shell), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `groove of 9 line`: 3 times in 3 designs (lathe, tailstock, tailstock-quill), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `groove of 9 line \| pocket to-depth of 4 line`: 3 times in 3 designs (lathe, tailstock, tailstock-quill), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 4 line \| pocket through of 8 line`: 3 times in 3 designs (carriage, carriage-cross-slide, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 4 line \| pocket to-depth of 2 circle`: 3 times in 3 designs (carriage, carriage-cross-slide, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of 2 circle \| pocket to-depth of 2 circle`: 3 times in 3 designs (carriage, carriage-tool-post, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of 4 circle \| fillet edges sides-of edges-of vertical`: 3 times in 3 designs (headstock-parts, spindle-housing-drawing, spindle-housing-interfaces), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of 4 circle \| pad of 4 line`: 3 times in 3 designs (lathe, tailstock, tailstock-body), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of 8 line`: 3 times in 3 designs (carriage, carriage-cross-slide, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of 8 line \| pocket to-depth of 4 line`: 3 times in 3 designs (carriage, carriage-cross-slide, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of circle \| pad of 4 line`: 3 times in 3 designs (lathe, tailstock, tailstock-body), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 circle \| pocket to-depth of 4 circle`: 9 times in 3 designs (headstock, headstock-housing, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 circle \| pocket to-depth of circle`: 3 times in 3 designs (drive, drive-mount, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 line \| pad of 4 line`: 3 times in 3 designs (carriage, carriage-cross-slide, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 line \| pocket through of 2 circle`: 3 times in 3 designs (carriage, carriage-tool-post, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 line \| pocket through of circle`: 3 times in 3 designs (lathe, tailstock, tailstock-body), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 line \| pocket to-depth of 4 circle`: 3 times in 3 designs (lathe, tailstock, tailstock-base), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket to-depth of 4 line \| pocket to-depth of 4 line`: 3 times in 3 designs (carriage, carriage-cross-slide, lathe), 3 families | already a word: `t-slot` expands to it |
| (c) | `pocket to-depth of circle`: 3 times in 3 designs (drive, drive-mount, lathe), 3 families | already a word: `head-recess` expands to it |
| (c) | `pocket to-depth of circle \| pocket to-depth of 4 circle`: 3 times in 3 designs (drive, drive-mount, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 10 line`: 3 times in 3 designs (feed, feed-leadscrew, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 10 line \| pocket to-depth of 4 line`: 3 times in 3 designs (feed, feed-leadscrew, lathe), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 4 line \| groove of 4 line`: 3 times in 3 designs (drive, lathe, motor-pulley), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 4 line \| groove of 9 line`: 3 times in 3 designs (lathe, tailstock, tailstock-quill), 3 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of circle \| pocket through of circle`: 7 times in 2 designs (spindle-housing, spindle-housing-dressed), 1 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve of 6 line \| groove of 4 line`: 2 times in 2 designs (drive-pulley, lathe), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (e) | `around`: {'Resolved': 3, 'Lost': 1} | one design: not a cluster |
| (e) | `walls-of`: {'Resolved': 39, 'Lost': 1} | one design: not a cluster |

## Risk by word class (pattern d)

A step's word class is the pack and word that made it (a step made inside a derived word is its base word's). Undecided is settled or refuted; the share is of every undecided step in the corpus.

| Word class | Steps | Predicted | Settled | Refuted | Undecided | Share of the undecided | Why undecided |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `feature/pocket` | 84 | 49 | 35 | 0 | 42% | 54% | NeedsRehearsal(BooleanWithBase) 35 |
| `feature/pad` | 44 | 28 | 16 | 0 | 36% | 25% | NeedsRehearsal(BooleanWithBase) 16 |
| `feature/groove` | 10 | 1 | 9 | 0 | 90% | 14% | NeedsRehearsal(BooleanWithBase) 9 |
| `feature/revolve` | 7 | 7 | 0 | 0 | 0% | 0% |  |
| `feature/fillet` | 4 | 4 | 0 | 1 | 25% | 2% |  |
| `feature/import` | 3 | 0 | 3 | 0 | 100% | 5% | Imported 3 |
| `feature/chamfer` | 3 | 3 | 0 | 0 | 0% | 0% |  |
| `feature/linear` | 2 | 2 | 0 | 0 | 0% | 0% |  |
| `feature/polar` | 1 | 0 | 1 | 0 | 100% | 2% | NeedsRehearsal(Transform) 1 |

## References by shape (pattern e)

A reference's shape is its words with the names dropped.

| Reference shape | Resolved | Ambiguous | Lost | Pending | Unresolved |
| --- | --- | --- | --- | --- | --- |
| `face-of` | 50 | 0 | 0 | 0 | 0 |
| `walls-of` | 39 | 0 | 1 | 0 | 0 |
| `top-of` | 37 | 0 | 0 | 0 | 0 |
| `(a name)` | 31 | 0 | 0 | 1 | 0 |
| `bottom-of` | 20 | 0 | 0 | 0 | 0 |
| `left-of` | 13 | 0 | 0 | 0 | 0 |
| `floor-of` | 13 | 0 | 0 | 0 | 0 |
| `faces-of` | 12 | 0 | 0 | 0 | 0 |
| `right-of` | 12 | 0 | 0 | 0 | 0 |
| `front-of` | 11 | 0 | 0 | 0 | 0 |
| `faces-of of-diameter` | 7 | 0 | 0 | 0 | 0 |
| `sides-of` | 5 | 0 | 0 | 0 | 0 |
| `sides-of edges-of` | 5 | 0 | 0 | 0 | 0 |
| `back-of` | 4 | 0 | 0 | 0 | 0 |
| `faces-of planes` | 4 | 0 | 0 | 0 | 0 |
| `sides-of edges-of vertical` | 4 | 0 | 0 | 0 | 0 |
| `around` | 3 | 0 | 1 | 0 | 0 |
| `faces-of planes largest` | 3 | 0 | 0 | 0 | 0 |
| `face-of face-of union` | 2 | 0 | 0 | 0 | 0 |
| `bottom-of bottom-of union` | 1 | 0 | 0 | 0 | 0 |
| `bottom-of top-of union` | 1 | 0 | 0 | 0 | 0 |
| `walls-of left-of nearest` | 1 | 0 | 0 | 0 | 0 |
| `walls-of bottom-of nearest` | 1 | 0 | 0 | 0 | 0 |
| `faces-of planes faces-of of-diameter nearest` | 1 | 0 | 0 | 0 | 0 |
| `sides-of edges-of horizontal` | 1 | 0 | 0 | 0 | 0 |
| `face-of face-of between` | 1 | 0 | 0 | 0 | 0 |


## The corpus

- **Builds:** 48 examples (46 built, 1 failed, 1 partial), 36 part instances built inside assemblies, 2 rehearsal forks played; 230 kernel calls in all, the most against its budget 62/200
- **Steps:** 158 (94 predicted, 64 settled by the kernel); NeedsRehearsal in the facts (assemblies' parts included): Imported 5, NeedsRehearsal(BooleanWithBase) 117, NeedsRehearsal(Transform) 3
- **Refutations:** 1
- **References by standing** (the outcomes' reference list): Lost 2, Pending 1, Resolved 282; the liveness ledger summed over the facts: resolved 804, ambiguous 0, lost 2, pending 2, needs-rehearsal 125
- **Receipts:** 40, with 535 deviations and 224 open questions read as text
- **Words the records name** (no source read: each step's word and its selector words; a sketch's own words are not in a record), 26 of the 80 base words, 304 uses: `pocket` 84, `pad` 44, `through` 44, `to-depth` 40, `top-of` 14, `groove` 10, `floor-of` 8, `left-of` 7, `revolve` 7, `right-of` 6, `fillet` 4, `sides-of` 4, `edges-of` 4, `linear` 4, `front-of` 3, `import` 3, `vertical` 3, `chamfer` 3, `around` 3, `face-of` 2, `polar` 2, `bottom-of` 1, `faces-of` 1, `planes` 1, `largest` 1, `horizontal` 1
- **Base words no record names:** `adopt`, `arc`, `assembly`, `at`, `axis-through`, `back-of`, `balloon`, `between`, `blank`, `bom`, `bom-table`, `centre-of`, `circle`, `common`, `cut`, `cylinders`, `dimension`, `end-sketch`, `export`, `expose`, `fillet-of`, `from`, `fuse`, `ground`, `instance`, `interface`, `journal`, `library`, `line`, `mate`, `mid-plane`, `nearest`, `of-diameter`, `origin`, `part`, `place`, `plane-at`, `pressed`, `rect`, `relief`, `ridges-of`, `section-view`, `sheet`, `shoulder`, `sketch`, `smallest`, `taper`, `tbd`, `union`, `up-to`, `view`, `views`, `walls-of`, `xy`
- The facts and the outcomes agree on every step's source (predicted or settled).

## What the corpus is too thin to say

- 64 settled steps in 43 classes, 36 of them standing in one family only: a promotion from those would be a frequency of one history (pattern a).
- 1 refutation: a check rule needs one to recur (pattern b); the generator's tier-3 differential run is the volume source and is not run in this item.
- References Ambiguous 0, Lost 2 of 285 (the liveness ledger over the facts: ambiguous 0, lost 2): nothing can cluster (pattern e).
- 5 word classes have four steps or fewer (`feature/chamfer`, `feature/fillet`, `feature/import`, `feature/linear`, `feature/polar`): the risk table (d) ranks them, it does not measure them.
- 30 families over 37 designs; the largest, 8 designs on one blank (spindle-housing, spindle-housing-blind, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-joined, spindle-housing-patterned, spindle-housing-shop): a count by design overstates independence, and the family column says by how much.
