# EOP-REGISTER-CAD-001 v0.2 — The register's second run

Parent: EOP-DISPATCH-CAD-T4 v0.1 (the T4 exit); EOP-VS-CAD-DSL-001 "The register" (the five patterns, the two safety rules), Law 14, Law 10, "The outline", Appendix B. Receipt: cad-core-007. The second run reads the tests' corpus beside the examples (`CAD_CORPUS`, cad-core-004 ruling 4): the tier-3 differential run's generated designs, the spindle's twenty edits, the choices and the import, each step's class from the record the board writes (ruling 5). Its ids are its own: v0.1's rulings stand as ruled.

Written by `scripts/register.py proposals` at `2be31d8` over the corpus below: `conformance/1.1.4.facts`, every example's outcome rebuilt headless once through the MCP server (`build` and `outline`), the receipts in `~/eop-inbox/done/cad-*.md`, and `examples/*.cad` with the shop library. Execution layer, not intent (AGENTS rule 13).

**Nothing here is applied.** Each row is a proposal with the runbooks (the facts' keys, the source lines, the receipts' items) that support it; the owner rules on each in the Ruling column, as on a receipt. **A proposal is a stated condition the ledger or checker could verify, never a frequency** (V&S, the register's second rule): a count the register cannot state a condition for is listed under "Evidence the register does not propose", with why. The register never feeds `legal_moves` without a ruling in between. A second run is written as v0.2 beside this one, never over it, so the rulings here stand.

Proposals: 9 ((a) 5, (b) 0, (c) 3, (d) 1, (e) 0); evidence not proposed: 55.

## Scoreboard (proposals)

| Id | Pattern | Proposal | Condition | Evidence | Would change | Supported by | Ruling |
| --- | --- | --- | --- | --- | --- | --- | --- |
| REG-A1 | (a) | Appendix B row: chamfer edges top-of edges-of horizontal → (+4,+8,+4,+4,0,0), promoted from `NeedsRehearsal(LocalOperation)` to predicted | a chamfer, on edges top-of edges-of horizontal, into pad of 4 line | 8 steps settled (+4,+8,+4,+4,0,0), 8 designs (gen-1, gen-14, gen-23, gen-31, gen-39, gen-43, gen-44, gen-50), 8 families; no step of the class settled otherwise | Appendix B | gen-1 feature.ft4, gen-14 feature.ft3, gen-23 feature.ft3, gen-31 feature.ft4, gen-39 feature.ft3, gen-43 feature.ft8, gen-44 feature.ft4, gen-50 feature.ft4 (+11) | accepted 2026-10-24 (T5.0): row added, conditioned as REG-A1 (T4.5) was — edges strictly inside the face, apart from every earlier dress-up and cut; tier-3 evidence 8 designs |
| REG-A2 | (a) | Appendix B row: chamfer edges around → (+1,+2,+1,+1,0,0), promoted from `NeedsRehearsal(LocalOperation)` to predicted | a chamfer, on edges around, into fillet edges sides-of edges-of vertical | 4 steps settled (+1,+2,+1,+1,0,0), 4 designs (gen-17, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 2 families; no step of the class settled otherwise | Appendix B | spindle-housing-drawing feature.lead-in, spindle-housing-dressed feature.lead-in, spindle-housing-interfaces feature.lead-in, gen-17 feature.ft9, cad-asm-001b dev 9, cad-asm-007 que 6, cad-core-004 dev 3, cad-core-006 dev 2 (+7) | accepted 2026-10-24 (T5.0), same conditions; the rim chamfer the spindle housing has had since T2 |
| REG-A3 | (a) | Appendix B row: fillet edges sides-of edges-of horizontal → (+8,+16,+8,+8,0,0), promoted from `NeedsRehearsal(LocalOperation)` to predicted | a fillet, on edges sides-of edges-of horizontal, into pad of 4 line | 4 steps settled (+8,+16,+8,+8,0,0), 4 designs (choice-example, choice-two-in-flight, rehearsal-settles, spindle-housing-choice), 4 families; no step of the class settled otherwise | Appendix B | spindle-housing-choice feature.flange-edges, choice-example feature.flange-edges, choice-two-in-flight feature.flange-edges, rehearsal-settles feature.flange-edges, cad-asm-001 dev 4, cad-asm-001b dev 9, cad-asm-003 dev 2, cad-asm-003 dev 7 (+19) | accepted 2026-10-24 (T5.0), same conditions; where a fillet's edges end on an earlier dress-up's or cut's faces it stays NeedsRehearsal (cad-core-007 ruling 1) |
| REG-A4 | (a) | Appendix B row: pad of 4 line on plane → (+8,+12,+5,+6,0,0), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | a pad of a profile of 4 line, sketched on plane, into fillet edges sides-of edges-of horizontal | 4 steps settled (+8,+12,+5,+6,0,0), 4 designs (choice-example, choice-two-in-flight, rehearsal-settles, spindle-housing-choice), 4 families; no step of the class settled otherwise | Appendix B | spindle-housing-choice feature.block, choice-example feature.block, choice-two-in-flight feature.block, rehearsal-settles feature.block, cad-asm-001b dev 9, cad-asm-003 dev 7, cad-asm-005 dev 2, cad-asm-005 que 2 (+40) | accepted 2026-10-24 (T5.0) with the REG-A1 conditions: the profile strictly inside the plane face it is sketched on and apart from every earlier cut; otherwise BooleanWithBase stays the kernel's |
| REG-A5 | (a) | Appendix B row: pocket to-depth of circle on faces-of planes largest → (+2,+3,+2,+3,0,0), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | a pocket of a circle, to a depth short of the far side, sketched on faces-of planes largest, into import | 2 steps settled (+2,+3,+2,+3,0,0), 2 designs (cap-import-changed, spigot-cap-import), 2 families; no step of the class settled otherwise | Appendix B | spigot-cap-import feature.doweled.hole, cap-import-changed feature.doweled, cad-core-004 dev 6, cad-core-004 que 2, cad-core-005 dev 1, cad-core-005 dev 3 | accepted 2026-10-24 (T5.0), same conditions |
| REG-C1 | (c) | pack word `stock ( w h t -- solid )`: a block of stock w by h, t thick, squared on the base plane at the origin | what it factors: `sketch origin rect end-sketch \| pad`, where the sketch and its elements are referred to by nothing else; heterogeneous positional inputs 1 (rule 11 allows two); read aloud: bearing-cap: `xy sketch outline :at 0 mm origin 120 mm 80 mm rect end-sketch outline 15 mm pad :as plate` becomes `120 mm 80 mm 15 mm stock :as plate` / cube-drawing: `xy sketch outline :at 0 mm origin 50 mm 50 mm rect end-sketch outline 50 mm pad :as cube` becomes `50 mm 50 mm 50 mm stock :as cube` | 15 uses in 15 designs (bearing-cap, cube-drawing, fixture-plate, headstock-housing, plate, spindle-housing, spindle-housing-blind, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-joined, spindle-housing-patterned, spindle-housing-plugged, spindle-housing-shop), 7 families | pack word (shop library) | bearing-cap line 2, cube-drawing line 6, fixture-plate line 3, headstock-housing line 8, plate line 2, spindle-housing-blind line 3, spindle-housing-choice line 2, spindle-housing-drawing line 2 (+7) | rejected, as at v0.1 (the lexicon stays small; a block is two words); the register subtracts ruled proposals from v0.3 (cad-core-007 ruling 5) |
| REG-C2 | (c) | pack word `drill-through ( faces point2… :dia d -- solid )`: holes Ø d drilled through from the face at the points | what it factors: `sketch (at circle)+ end-sketch \| through pocket`; `sketch at circle end-sketch \| through pocket`; `sketch top-of centre-of circle end-sketch \| through pocket`, where the sketch and its elements are referred to by nothing else; heterogeneous positional inputs 2 (rule 11 allows two); read aloud: bearing-cap: `xy sketch bolts :at 15 mm 20 mm 15 mm at Ø8 mm circle 100 mm 15 mm at Ø8 mm circle 20 mm 65 mm at Ø8 mm circle 100 mm 65 mm at Ø8 mm circle end-sketch bolts through pocket :as holes` becomes `xy :at 15 mm 20 mm 15 mm at 100 mm 15 mm at 20 mm 65 mm at 100 mm 65 mm at drill-through :dia Ø8 mm :as holes` / bearing-shell: `xy sketch bolt-holes :at 40 mm 35 mm 0 mm at Ø6.6 mm circle 0 mm 35 mm at Ø6.6 mm circle -35 mm 0 mm at Ø6.6 mm circle 0 mm -35 mm at Ø6.6 mm circle end-sketch bolt-holes through pocket :as bolted` becomes `xy :at 40 mm 35 mm 0 mm at 0 mm 35 mm at -35 mm 0 mm at 0 mm -35 mm at drill-through :dia Ø6.6 mm :as bolted` | 25 uses in 14 designs (bearing-cap, bearing-shell, drive-cap, headstock-housing, nose-cap, plate, spindle-housing, spindle-housing-blind, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-joined, spindle-housing-plugged), 8 families | pack word (shop library) | bearing-cap line 10, bearing-shell line 10, drive-cap line 8, headstock-housing line 57, nose-cap line 8, spindle-housing-blind line 8, spindle-housing-drawing line 10, spindle-housing-interfaces line 10 (+17) | already ruled at v0.1: a library word in shop.cad, which now drills patterns; not a base word (cad-core-007 ruling 7) |
| REG-C3 | (c) | pack word `round-corners ( solid r -- solid )`: the corners of the block rounded r: the vertical edges of its sides | what it factors: `sides-of edges-of vertical fillet`; heterogeneous positional inputs 2 (rule 11 allows two); read aloud: spindle-housing-drawing: `block sides-of edges-of vertical 5 mm fillet :as corners` becomes `<solid> 5 mm round-corners :as corners` / spindle-housing-dressed: `block sides-of edges-of vertical 5 mm fillet :as corners` becomes `<solid> 5 mm round-corners :as corners` | 4 uses in 4 designs (spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-plugged), 1 family | pack word (shop library) | spindle-housing-drawing line 17, spindle-housing-dressed line 24, spindle-housing-interfaces line 17, spindle-housing-plugged line 20 | not yet, as at v0.1; re-proposal subtracted from v0.3 |
| REG-D1 | (d) | rehearsal budget split by word class, in proportion to each class's undecided steps (this corpus: ?/? 76%, feature/pocket 11%, feature/pad 6%, feature/chamfer 3%, feature/fillet 2%, feature/import 1%, feature/polar 1%); `legal_moves` lists a class decided at the intent tier before one undecided in half its steps or more | a word class whose steps are settled or refuted in ≥ 50% of ≥ 3 steps over ≥ 2 families (feature/fillet 50% of 4); the split recomputed by the register at each tranche exit, ruled before it is used | ?/?: 67 settled + 5 refuted of 259; feature/chamfer: 3 settled + 0 refuted of 3; feature/fillet: 1 settled + 1 refuted of 4; feature/import: 1 settled + 0 refuted of 1; feature/pad: 6 settled + 0 refuted of 24; feature/pocket: 10 settled + 0 refuted of 56; feature/polar: 1 settled + 0 refuted of 1 | budget (rehearsal) and `legal_moves` ordering | spindle-housing-choice feature.flange-edges, spindle-housing-choice choice.flange-edges | landed at T4.5 (decided classes first); the proportional budget is not adopted — budgets follow the register's conditions, not its frequencies (V&S, The register) |

## Evidence the register does not propose

| Pattern | What the corpus shows | Why it is not proposed |
| --- | --- | --- |
| (a) | pattern `NeedsRehearsal(Transform)`: 21 settled in spindle, spindle-edit-01, spindle-edit-02, spindle-edit-03, spindle-edit-04, spindle-edit-05, spindle-edit-06, spindle-edit-07, spindle-edit-08, spindle-edit-09, spindle-edit-10, spindle-edit-11, spindle-edit-12, spindle-edit-13, spindle-edit-14, spindle-edit-15, spindle-edit-16, spindle-edit-17, spindle-edit-18, spindle-edit-19, spindle-edit-20 with (+152,+228,+95,+114,0,0), (+184,+276,+115,+138,0,0) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 5 settled in bed with (+4,+6,+2,+2,0,0), (+6,+10,+3,+4,0,+1) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 3 settled in gen-11, gen-37, gen-44 with (0,0,0,0,0,0), (+4,+6,+2,+6,0,+2) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 2 settled in gen-36, gen-7 with (+8,+16,+8,+8,0,0), (+13,+26,+13,+13,0,0) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | import `Imported`: 2 settled in cap-import-changed, spigot-cap-import with (+6,+9,+6,+9,+1,+1) | an import's counts are its file's: there is no source to predict them from |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 2 settled in gen-2, gen-37 with (+2,+3,+1,+3,0,+1), (+4,+6,+1,+4,0,+2) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 1 settled in gen-17 with (+1,+2,+1,+1,0,0) | too thin: one family (1 design on one blank); Appendix B already records (+1,+2,+1,+1,0,0) observed for its gap row |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 1 settled in gen-1 with (+1,+2,+1,+1,0,0) | too thin: one family (1 design on one blank); Appendix B already records (+1,+2,+1,+1,0,0) observed for its gap row |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 1 settled in gen-14 with (+1,+2,+1,+1,0,0) | too thin: one family (1 design on one blank); Appendix B already records (+1,+2,+1,+1,0,0) observed for its gap row |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-14 with (+8,+12,+5,+6,0,0) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-7 with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-14 with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-3 with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pattern `NeedsRehearsal(Transform)`: 1 settled in gen-41 with (+16,+24,+8,+10,0,+1) | too thin: one design; wants a second history |
| (a) | pattern `NeedsRehearsal(Transform)`: 1 settled in gen-30 with (+16,+24,+8,+12,0,+2) | too thin: one design; wants a second history |
| (a) | pattern `NeedsRehearsal(Transform)`: 1 settled in gen-30 with (+10,+15,+5,+9,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+4,+12,0,+4) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-39 with (+4,+6,+2,+6,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in bed with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-15 with (+8,+12,-2,+6,0,+7) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-31 with (+16,+24,+6,+8,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+16,+24,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-44 with (0,0,0,0,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-30 with (+16,+24,+8,+12,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+12,+20,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-7 with (+8,+12,+5,+6,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-19 with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-43 with (+8,+13,+5,+5,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-13 with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-13 with (+4,+5,+1,+1,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-2 with (+10,+15,+1,+3,0,+3) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-13 with (+6,+8,+2,+2,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-13 with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | chamfer settled (+1,+2,+1,+1,0,0) 3 times in 3 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pad settled (+2,+3,+2,+3,0,0) 3 times in 3 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+2,+3,+1,+3,0,+1) 4 times in 4 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+4,+6,+2,+6,0,+2) 3 times in 2 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+8,+12,+4,+4,0,0) 2 times in 2 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+8,+12,+8,+12,0,0) 3 times in 3 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (b) | choice-example choice.flange-edges 5 mm: the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2) | evidence without a rule: no precondition the register can state from the source |
| (b) | choice-two-in-flight choice.flange-edges 5 mm: the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2) | evidence without a rule: no precondition the register can state from the source |
| (b) | rehearsal-no-survivor choice.flange-edges 5 mm: the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2) | evidence without a rule: no precondition the register can state from the source |
| (b) | rehearsal-no-survivor choice.flange-edges 6 mm: the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2) | evidence without a rule: no precondition the register can state from the source |
| (b) | rehearsal-settles choice.flange-edges 5 mm: the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2) | evidence without a rule: no precondition the register can state from the source |
| (b) | fillet across a wall: spindle-housing-choice choice.flange-edges 5 mm refuted (r 5, t 8); spindle-housing-choice choice.flange-edges 3 mm built (r 3, t 8) | one refutation: the condition is stated (a fillet of size r on both horizontal edges of a pad's sides, the pad t long: refused where r ≥ t/2 (the two roundings meet across the side)) and separates it from the survivor, but it has not recurred |
| (c) | `sketch (origin circle)+ end-sketch \| pad`: 2 times in 2 designs (drive-cap, nose-cap), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `sketch at circle end-sketch \| counterbore`: 6 times in 2 designs (fixture-plate, spindle-housing-shop), 2 families | a derived word's use: the sketch handed to `counterbore` could be its input (a point, `:at`), a change to its signature, not a new word |
| (c) | `sketch at rect end-sketch \| pad`: 6 times in 2 designs (bed, spindle-housing-choice), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (e) | `around`: {'Resolved': 3, 'Lost': 1} | one design: not a cluster |
| (e) | `walls-of`: {'Resolved': 22, 'Lost': 1} | one design: not a cluster |

## Risk by word class (pattern d)

A step's word class is the pack and word that made it (a step made inside a derived word is its base word's). Undecided is settled or refuted; the share is of every undecided step in the corpus.

| Word class | Steps | Predicted | Settled | Refuted | Undecided | Share of the undecided | Why undecided |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `?/?` | 259 | 192 | 67 | 5 | 28% | 76% | Imported 1, NeedsRehearsal(BooleanWithBase) 26, NeedsRehearsal(LocalOperation) 17, NeedsRehearsal(Transform) 23 |
| `feature/pocket` | 56 | 46 | 10 | 0 | 18% | 11% | NeedsRehearsal(BooleanWithBase) 10 |
| `feature/pad` | 24 | 18 | 6 | 0 | 25% | 6% | NeedsRehearsal(BooleanWithBase) 6 |
| `feature/fillet` | 4 | 3 | 1 | 1 | 50% | 2% | NeedsRehearsal(LocalOperation) 1 |
| `feature/chamfer` | 3 | 0 | 3 | 0 | 100% | 3% | NeedsRehearsal(LocalOperation) 3 |
| `feature/revolve` | 2 | 2 | 0 | 0 | 0% | 0% |  |
| `feature/linear` | 2 | 2 | 0 | 0 | 0% | 0% |  |
| `feature/import` | 1 | 0 | 1 | 0 | 100% | 1% | Imported 1 |
| `feature/groove` | 1 | 1 | 0 | 0 | 0% | 0% |  |
| `feature/polar` | 1 | 0 | 1 | 0 | 100% | 1% | NeedsRehearsal(Transform) 1 |

## References by shape (pattern e)

A reference's shape is its words with the names dropped.

| Reference shape | Resolved | Ambiguous | Lost | Pending | Unresolved |
| --- | --- | --- | --- | --- | --- |
| `top-of` | 32 | 0 | 0 | 0 | 0 |
| `face-of` | 28 | 0 | 0 | 0 | 0 |
| `walls-of` | 22 | 0 | 1 | 0 | 0 |
| `floor-of` | 10 | 0 | 0 | 0 | 0 |
| `bottom-of` | 9 | 0 | 0 | 0 | 0 |
| `right-of` | 9 | 0 | 0 | 0 | 0 |
| `(a name)` | 3 | 0 | 0 | 6 | 0 |
| `faces-of` | 5 | 0 | 0 | 0 | 0 |
| `left-of` | 5 | 0 | 0 | 0 | 0 |
| `sides-of` | 5 | 0 | 0 | 0 | 0 |
| `sides-of edges-of` | 5 | 0 | 0 | 0 | 0 |
| `front-of` | 4 | 0 | 0 | 0 | 0 |
| `sides-of edges-of vertical` | 4 | 0 | 0 | 0 | 0 |
| `around` | 3 | 0 | 1 | 0 | 0 |
| `faces-of of-diameter` | 3 | 0 | 0 | 0 | 0 |
| `face-of face-of union` | 2 | 0 | 0 | 0 | 0 |
| `bottom-of bottom-of union` | 1 | 0 | 0 | 0 | 0 |
| `bottom-of top-of union` | 1 | 0 | 0 | 0 | 0 |
| `faces-of planes` | 1 | 0 | 0 | 0 | 0 |
| `faces-of planes largest` | 1 | 0 | 0 | 0 | 0 |
| `sides-of edges-of horizontal` | 1 | 0 | 0 | 0 | 0 |
| `back-of` | 1 | 0 | 0 | 0 | 0 |


## The corpus

- **Builds:** 27 examples (24 built, 1 failed, 2 partial), 20 part instances built inside assemblies, 2 rehearsal forks played; 132 kernel calls in all, the most against its budget 25/200
- **Steps:** 353 (264 predicted, 89 settled by the kernel); NeedsRehearsal in the facts (assemblies' parts included): Imported 1, NeedsRehearsal(BooleanWithBase) 28, NeedsRehearsal(LocalOperation) 5, NeedsRehearsal(Transform) 3
- **The tests' corpus** (`CAD_CORPUS`, cad-core-004 ruling 4): 85 outcomes (1 cap-import-changed, 1 choice-example, 1 choice-two-in-flight, 60 gen, 1 rehearsal-no-survivor, 1 rehearsal-settles, 20 spindle-edit; 51 built, 34 failed); 259 steps (192 predicted, 67 settled by the kernel), each step's class from its record (ruling 5); the liveness ledger summed: resolved 1379, ambiguous 3, lost 3, pending 0, needs-rehearsal 97; 4 contradictions: gen-33 ft7: predicted Euler { vertices: 20, edges: 31, faces: 13, loops: 15, shells: 1, genus: 1 }, the kernel Euler { vertices: 12, edges: 19, faces: 9, loops: 9, shells: 1, genus: 0 }; gen-4 ft4: predicted Euler { vertices: 20, edges: 32, faces: 14, loops: 14, shells: 1, genus: 0 }, the kernel Euler { vertices: 24, edges: 36, faces: 14, loops: 14, shells: 1, genus: 0 }; gen-58 ft5: predicted Euler { vertices: 28, edges: 42, faces: 16, loops: 16, shells: 1, genus: 0 }, the kernel Euler { vertices: 30, edges: 44, faces: 16, loops: 16, shells: 1, genus: 0 }; gen-6 ft12: predicted Euler { vertices: 26, edges: 42, faces: 19, loops: 22, shells: 1, genus: 1 }, the kernel Euler { vertices: 30, edges: 46, faces: 19, loops: 22, shells: 1, genus: 1 }
- **Refutations:** 6
- **References by standing** (the outcomes' reference list): Lost 2, Pending 6, Resolved 155; the liveness ledger summed over the facts: resolved 398, ambiguous 0, lost 2, pending 10, needs-rehearsal 37
- **Receipts:** 30, with 409 deviations and 180 open questions read as text
- **Words used** (63 of the 80 base words, 1024 uses; 17 derived words, 31 uses): `at` 99, `circle` 88, `sketch` 73, `end-sketch` 73, `expose` 62, `xy` 55, `top-of` 45, `pocket` 40, `through` 29, `face-of` 28, `dimension` 28, `rect` 26, `pad` 26, `origin` 25, `walls-of` 23, `front-of` 21, `journal` 20, `mate` 19, `instance` 18, `shoulder` 18, `part` 16, `right-of` 15, `balloon` 12, `to-depth` 11, `bottom-of` 9, `sheet` 8, `views` 8, `export` 8, `library` 8, `place` 8, `line` 7, `faces-of` 5, `left-of` 5, `floor-of` 5, `tbd` 5, `sides-of` 5, `edges-of` 5, `fillet` 5, `centre-of` 4, `union` 4, `adopt` 4, `vertical` 4, `around` 4, `chamfer` 4, `polar` 3, `mid-plane` 3, `section-view` 3, `ground` 3, `bom` 3, `assembly` 3, `bom-table` 3, `taper` 3, `of-diameter` 3, `revolve` 2, `linear` 2, `arc` 1, `import` 1, `planes` 1, `largest` 1, `horizontal` 1, `back-of` 1, `relief` 1, `groove` 1; derived: `blind-bore` 6, `counterbore` 6, `drill-through` 4, `hole-circle` 2, `t-slot` 1, `dovetail` 1, `seat-circle` 1, `shank-circle` 1, `head-recess` 1, `shank-hole` 1, `throat-outline` 1, `undercut-outline` 1, `throat` 1, `undercut` 1, `dovetail-flanks` 1, `dovetail-outline` 1, `bearing-seat` 1
- **Base words no example uses:** `axis-through`, `between`, `blank`, `common`, `cut`, `cylinders`, `fillet-of`, `from`, `fuse`, `interface`, `nearest`, `plane-at`, `pressed`, `ridges-of`, `smallest`, `up-to`, `view`
- The facts and the outcomes agree on every step's source (predicted or settled).

## What the corpus is too thin to say

- 89 settled steps in 43 classes, 33 of them standing in one family only: a promotion from those would be a frequency of one history (pattern a).
- 6 refutations: a check rule needs one to recur (pattern b); the generator's tier-3 differential run is the volume source, read here from the tests' corpus.
- References Ambiguous 0, Lost 2 of 163 (the liveness ledger over the facts: ambiguous 0, lost 2): nothing can cluster (pattern e).
- 7 word classes have four steps or fewer (`feature/chamfer`, `feature/fillet`, `feature/groove`, `feature/import`, `feature/linear`, `feature/polar`, `feature/revolve`): the risk table (d) ranks them, it does not measure them.
- 19 families over 27 files; the largest, 9 designs on one blank (spindle-housing, spindle-housing-blind, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-joined, spindle-housing-patterned, spindle-housing-plugged, spindle-housing-shop): a count by design overstates independence, and the family column says by how much.
