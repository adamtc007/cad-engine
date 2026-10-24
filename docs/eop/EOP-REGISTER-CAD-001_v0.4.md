# EOP-REGISTER-CAD-001 v0.4 — The register's fourth run

Parent: EOP-DISPATCH-CAD-T4 v0.1 (T5.1); EOP-VS-CAD-DSL-001 "The register" (the five patterns, the two safety rules), Law 14, Law 10, "The outline", Appendix B. Receipt: cad-core-009. The fourth run parses no source, as the third (cad-core-007 ruling 6), and runs pattern (c) again from the outline's word sequences (cad-core-008 ruling 1): each level of the board's tree, a unit a feature node with its class from its step's record, a derived word's body the collapsed node it is. Proposals of pattern (a) equal up to the face (where the sketch lies and what it went into) are merged into one row (ruling 6: the face's name is not a condition). It subtracts every proposal v0.1, v0.2 and v0.3 ruled; a merged row is subtracted where every proposal merged into it was ruled. Its ids are its own.

Written by `scripts/register.py proposals` at `d080e6c` over the corpus below: `conformance/1.1.4.facts`, every example's outcome rebuilt headless once through the MCP server (`build` and `outline`), the receipts in `~/eop-inbox/done/cad-*.md`, and the tests' corpus; no source is read (the examples are built by `collect`, never parsed). Execution layer, not intent (AGENTS rule 13).

**Nothing here is applied.** Each row is a proposal with the runbooks (the facts' keys, the source lines, the receipts' items) that support it; the owner rules on each in the Ruling column, as on a receipt. **A proposal is a stated condition the ledger or checker could verify, never a frequency** (V&S, the register's second rule): a count the register cannot state a condition for is listed under "Evidence the register does not propose", with why. The register never feeds `legal_moves` without a ruling in between. The next run is written beside this one, never over it, so the rulings here stand; what they rule is subtracted from it.

Proposals: 0 ((a) 0, (b) 0, (c) 0, (d) 0, (e) 0); evidence not proposed: 90; ruled before and subtracted: 7.

## Scoreboard (proposals)

| Id | Pattern | Proposal | Condition | Evidence | Would change | Supported by | Ruling |
| --- | --- | --- | --- | --- | --- | --- | --- |

## Ruled before (subtracted)

Proposals this run found again that a ruled register already ruled (cad-core-007 ruling 5): the ruling stands, so they are not proposed.

| Proposed again | Ruled at | Ruling |
| --- | --- | --- |
| (a) Appendix B row: pocket through of circle on plane → (+2,+3,+1,+3,0,+1), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | v0.3 REG-A1 | accepted 2026-10-24 as ONE row with REG-A1/A4–A8 (T5.1): a circle pocketed through, sketched on a framed plane face, strictly inside it, exiting through one plane face, apart from every earlier cut → (+2,+3,+1,+3,0,+1); the face's name is not a condition — v0.4 merges proposals equal up to face name |
| (a) Appendix B row: pocket through of circle on top-of → (+4,+6,+2,+6,0,+2), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | v0.3 REG-A9 | rejected 2026-10-24: a through pocket into a solid already pocketed through, with genus +2, means the new hole meets the old one's wall — two holes meeting is the kernel's to count, not a row (Law 14) |
| (b) check rule: fillet across a wall | v0.3 REG-B1 | accepted 2026-10-24 (T5.1): check rule — a fillet across a wall refused where r/t ≥ 0.5, the record's ratio; C-code new, message names r, t and the wall |
| (c) pack word `stock ( w h t -- solid )`: a block of stock w by h, t thick, squared on the base plane at the origin | v0.1 REG-C1, v0.2 REG-C1 | **Rejected 2026-10-24.** It hides the base sketch; `blank`/`pad` already read as stock, and every example's first lines would change for no gain in meaning. / rejected, as at v0.1 (the lexicon stays small; a block is two words); the register subtracts ruled proposals from v0.3 (cad-core-007 ruling 5) |
| (c) pack word `drill-through ( faces point2… :dia d -- solid )`: holes Ø d drilled through from the face at the points | v0.1 REG-C2, v0.2 REG-C2 | **Accepted 2026-10-24, into the shop library** (`examples/shop.cad`), not the base lexicon: derived words live in a library until use across projects earns a base-word ruling at an exit (T4.5). / already ruled at v0.1: a library word in shop.cad, which now drills patterns; not a base word (cad-core-007 ruling 7) |
| (c) pack word `round-corners ( solid r -- solid )`: the corners of the block rounded r: the vertical edges of its sides | v0.1 REG-C3, v0.2 REG-C3 | **Not yet 2026-10-24.** One family; the register's own independence rule applies to (c) as to (a). Re-propose when a second blank uses it. / not yet, as at v0.1; re-proposal subtracted from v0.3 |
| (d) rehearsal budget split by word class, in proportion to each class's undecided steps (this corpus: feature/pocket 59%, feature/polar 20%, feature/pad 7%, feature/chamfer 6%, feature/fillet 5%, ?/? 2%, feature/import 2%); `legal_moves` lists a class decided at the intent tier before one undecided in half its steps or more | v0.1 REG-D1, v0.2 REG-D1 | **Accepted 2026-10-24 as ordering, not as a split budget:** undecided classes come after decided ones in `legal_moves`, and rehearsal plays forks of the decided classes first; the budget stays one number per build (T4.5). / landed at T4.5 (decided classes first); the proportional budget is not adopted — budgets follow the register's conditions, not its frequencies (V&S, The register) |

## Evidence the register does not propose

| Pattern | What the corpus shows | Why it is not proposed |
| --- | --- | --- |
| (a) | pattern `NeedsRehearsal(Transform)`: 21 settled in spindle, spindle-edit-01, spindle-edit-02, spindle-edit-03, spindle-edit-04, spindle-edit-05, spindle-edit-06, spindle-edit-07, spindle-edit-08, spindle-edit-09, spindle-edit-10, spindle-edit-11, spindle-edit-12, spindle-edit-13, spindle-edit-14, spindle-edit-15, spindle-edit-16, spindle-edit-17, spindle-edit-18, spindle-edit-19, spindle-edit-20 with (+152,+228,+95,+114,0,0), (+184,+276,+115,+138,0,0) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 8 settled in gen-31, gen-32, gen-34, gen-35, gen-4, gen-45, gen-53, gen-59 with (0,0,0,0,0,0), (+4,+6,+2,+6,0,+2), (+5,+8,+2,+5,0,+2), (+10,+15,+2,+7,0,+4) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 6 settled in gen-17, gen-35, gen-43, gen-53, gen-57, gen-6 with (0,0,0,0,0,0), (+4,+6,+2,+6,0,+2), (+5,+8,+2,+5,0,+2) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 5 settled in bed with (+4,+6,+2,+2,0,0), (+6,+10,+3,+4,0,+1) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 4 settled in gen-29, gen-44, gen-45, gen-6 with (0,0,0,0,0,0), (+4,+6,+2,+6,0,+2) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 4 settled in gen-24, gen-33, gen-40, gen-9 with (0,0,0,0,0,0), (+4,+6,+2,+6,0,+2), (+12,+19,+5,+9,0,+3) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 3 settled in gen-41, gen-42, gen-47 with (+4,+6,+2,+6,0,+2), (+5,+8,+2,+5,0,+2), (+6,+9,+2,+5,0,+2) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 2 settled in gen-0, gen-3 with (+4,+16,+8,+8,0,+2), (+5,+10,+5,+5,0,0) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | import `Imported`: 2 settled in cap-import-changed, spigot-cap-import with (+6,+9,+6,+9,+1,+1) | an import's counts are its file's: there is no source to predict them from |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 2 settled in gen-45, gen-46 with (+4,+6,+2,+6,0,+2), (+8,+12,+2,+4,0,+2) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 2 settled in gen-27, gen-44 with (+4,+6,+1,+4,0,+2), (+5,+8,+2,+5,0,+2) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 2 settled in gen-21, gen-38 with (+2,+3,+2,+3,0,0), (+6,+9,+3,+5,0,+1) | evidence without a rule: one stated class, more than one delta, so a condition is missing from the class |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 1 settled in gen-30 with (+1,+2,+1,+1,0,0) | too thin: one family (1 design on one blank); Appendix B already records (+1,+2,+1,+1,0,0) observed for its gap row |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 1 settled in gen-47 with (+8,+16,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 1 settled in gen-12 with (+8,+16,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 1 settled in gen-7 with (+8,+16,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | fillet `NeedsRehearsal(LocalOperation)`: 1 settled in gen-44 with (+12,+16,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pad `ManyProfiles`: 1 settled in gen-56 with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-5 with (+4,+7,+3,+3,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+4,+12,0,+4) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in bed with (+8,+12,+8,+12,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+16,+24,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+12,+20,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-30 with (+10,+15,+3,+7,0,+3) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-19 with (+8,+12,+3,+8,0,+3) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-23 with (+4,+6,+2,+6,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-15 with (0,0,0,0,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-58 with (+4,+6,+1,+4,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-27 with (+4,+6,+2,+6,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-49 with (+4,+6,+2,+6,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-51 with (+4,+5,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-17 with (+4,+6,+2,+6,0,+2) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-3 with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-13 with (0,0,0,0,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-3 with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-49 with (+6,+9,+3,+5,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-20 with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in headstock-housing with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-37 with (+4,+6,+3,+6,0,+1) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in gen-13 with (+2,+3,+1,+3,0,+1) | too thin: one design; wants a second history |
| (a) | chamfer settled (+8,+16,+8,+8,0,0) 3 times in 3 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (0,0,0,0,0,0) 10 times in 6 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+2,+3,+1,+3,0,+1) 2 times in 2 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+2,+3,+2,+3,0,0) 5 times in 5 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+4,+6,+1,+4,0,+2) 2 times in 2 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+4,+6,+2,+6,0,+2) 14 times in 10 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+5,+8,+2,+5,0,+2) 6 times in 4 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+6,+9,+3,+5,0,+1) 2 times in 2 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (a) | pocket settled (+8,+12,+8,+12,0,0) 3 times in 3 classes | evidence without a rule: the delta recurs but no stated condition is common to its steps |
| (b) | rehearsal-no-survivor choice.flange-edges 5 mm: refused at check: `flange-edges`, a `fillet` of r 5 mm round both ends of the sides of `flange`, t 8 mm long: r/t 0.625 ≥ 0.5, so the two roundings meet across the wall and the kernel refuses it (REG-B1): give a radius under half the wall, or round one end | evidence without a rule: no precondition the register can state from the step's record |
| (b) | rehearsal-no-survivor choice.flange-edges 6 mm: refused at check: `flange-edges`, a `fillet` of r 6 mm round both ends of the sides of `flange`, t 8 mm long: r/t 0.75 ≥ 0.5, so the two roundings meet across the wall and the kernel refuses it (REG-B1): give a radius under half the wall, or round one end | evidence without a rule: no precondition the register can state from the step's record |
| (c) | `pad of 4 line \| pocket through of circle`: 7 times in 7 designs (bearing-cap, plate, spindle-housing, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 4 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of circle`: 14 times in 7 designs (bearing-cap, plate, spindle-housing, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 4 families | already a word: `shank-hole` expands to it |
| (c) | `pocket ? of 4 circle`: 22 times in 6 designs (headstock, headstock-parts, lathe, lathe-stub, spindle-housing-plugged, spindle-in-shell), 6 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket ? of circle`: 8 times in 6 designs (headstock, headstock-parts, lathe, lathe-stub, spindle-housing-plugged, spindle-in-shell), 6 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad ? of 4 line`: 13 times in 5 designs (headstock, headstock-parts, lathe, lathe-stub, spindle-housing-plugged), 5 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `chamfer edges around`: 3 times in 3 designs (spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 1 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `fillet ? of -`: 3 times in 3 designs (headstock-parts, lathe-stub, spindle-housing-plugged), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `fillet edges sides-of edges-of vertical \| chamfer edges around`: 3 times in 3 designs (spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 1 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `groove ? of 4 line`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `groove ? of 4 line \| pocket ? of 4 line`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad ? of 4 line \| pocket ? of circle`: 5 times in 3 designs (headstock-parts, lathe-stub, spindle-housing-plugged), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad ? of arc circle`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad ? of arc circle \| pocket ? of 4 circle`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pattern ? of -`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket ? of 4 circle \| fillet ? of -`: 3 times in 3 designs (headstock-parts, lathe-stub, spindle-housing-plugged), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket ? of 4 line`: 6 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket ? of 4 line \| pattern ? of -`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket ? of 4 line \| pocket ? of circle`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket ? of circle \| pocket ? of 4 circle`: 5 times in 3 designs (headstock-parts, lathe-stub, spindle-housing-plugged), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket ? of circle \| pocket ? of 4 line`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket through of circle \| pocket through of 4 circle`: 3 times in 3 designs (bearing-cap, spindle-housing-drawing, spindle-housing-interfaces), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `revolve ? of 17 line`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `revolve ? of 17 line \| groove ? of 4 line`: 3 times in 3 designs (headstock, lathe, spindle-in-shell), 3 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `chamfer ? of -`: 2 times in 2 designs (headstock-parts, lathe-stub), 2 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `fillet ? of - \| chamfer ? of -`: 2 times in 2 designs (headstock-parts, lathe-stub), 2 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad ? of 2 circle`: 4 times in 2 designs (headstock, lathe), 2 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad ? of 2 circle \| pocket ? of 4 circle`: 4 times in 2 designs (headstock, lathe), 2 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad ? of 4 line \| pocket ? of 4 circle`: 2 times in 2 designs (headstock, lathe), 2 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pad of 2 circle`: 2 times in 2 designs (drive-cap, nose-cap), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pad of 2 circle \| pocket through of 4 circle`: 2 times in 2 designs (drive-cap, nose-cap), 2 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket ? of 4 circle \| pocket ? of 4 circle`: 8 times in 2 designs (headstock, lathe), 2 families | evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`) |
| (c) | `pocket through of 4 circle \| fillet edges sides-of edges-of vertical`: 2 times in 2 designs (spindle-housing-drawing, spindle-housing-interfaces), 1 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (c) | `pocket through of circle \| pocket through of circle`: 7 times in 2 designs (spindle-housing, spindle-housing-dressed), 1 families | evidence without a word: no drawing-office action names it (a sequence, not yet a word) |
| (e) | `around`: {'Resolved': 3, 'Lost': 1} | one design: not a cluster |
| (e) | `walls-of`: {'Resolved': 22, 'Lost': 1} | one design: not a cluster |

## Risk by word class (pattern d)

A step's word class is the pack and word that made it (a step made inside a derived word is its base word's). Undecided is settled or refuted; the share is of every undecided step in the corpus.

| Word class | Steps | Predicted | Settled | Refuted | Undecided | Share of the undecided | Why undecided |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `feature/pocket` | 244 | 183 | 61 | 0 | 25% | 59% | NeedsRehearsal(BooleanWithBase) 61 |
| `feature/pad` | 101 | 94 | 7 | 0 | 7% | 7% | NeedsRehearsal(BooleanWithBase) 6, ManyProfiles 1 |
| `feature/fillet` | 25 | 24 | 1 | 4 | 20% | 5% | NeedsRehearsal(LocalOperation) 1 |
| `feature/chamfer` | 24 | 18 | 6 | 0 | 25% | 6% | NeedsRehearsal(LocalOperation) 6 |
| `feature/revolve` | 22 | 22 | 0 | 0 | 0% | 0% |  |
| `feature/groove` | 21 | 21 | 0 | 0 | 0% | 0% |  |
| `feature/polar` | 21 | 0 | 21 | 0 | 100% | 20% | NeedsRehearsal(Transform) 21 |
| `feature/import` | 2 | 0 | 2 | 0 | 100% | 2% | Imported 2 |
| `feature/linear` | 2 | 2 | 0 | 0 | 0% | 0% |  |
| `?/?` | 0 | 0 | 0 | 2 | 0% | 2% |  |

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

- **Builds:** 27 examples (24 built, 1 failed, 2 partial), 20 part instances built inside assemblies, 2 rehearsal forks played; 130 kernel calls in all, the most against its budget 25/200
- **Steps:** 462 (364 predicted, 98 settled by the kernel); NeedsRehearsal in the facts (assemblies' parts included): Imported 1, NeedsRehearsal(BooleanWithBase) 27, NeedsRehearsal(Transform) 3
- **The tests' corpus** (`CAD_CORPUS`, cad-core-004 ruling 4): 85 outcomes (1 cap-import-changed, 1 choice-example, 1 choice-two-in-flight, 60 gen, 1 rehearsal-no-survivor, 1 rehearsal-settles, 20 spindle-edit; 78 built, 7 failed); 368 steps (287 predicted, 81 settled by the kernel), each step's class from its record (ruling 5); the liveness ledger summed: resolved 1554, ambiguous 3, lost 1, pending 0, needs-rehearsal 88; 0 contradictions
- **Refutations:** 6
- **References by standing** (the outcomes' reference list): Lost 2, Pending 6, Resolved 155; the liveness ledger summed over the facts: resolved 398, ambiguous 0, lost 2, pending 10, needs-rehearsal 31
- **Receipts:** 32, with 441 deviations and 193 open questions read as text
- **Words the records name** (no source read: each step's word and its selector words; a sketch's own words are not in a record), 28 of the 80 base words, 1072 uses: `pocket` 244, `through` 154, `pad` 101, `to-depth` 89, `top-of` 61, `face-of` 42, `polar` 42, `edges-of` 39, `bottom-of` 30, `right-of` 25, `fillet` 25, `sides-of` 25, `chamfer` 24, `revolve` 22, `left-of` 21, `vertical` 21, `groove` 21, `back-of` 19, `horizontal` 18, `front-of` 18, `around` 10, `floor-of` 8, `linear` 4, `import` 2, `faces-of` 2, `planes` 2, `largest` 2, `up-to` 1
- **Base words no record names:** `adopt`, `arc`, `assembly`, `at`, `axis-through`, `balloon`, `between`, `blank`, `bom`, `bom-table`, `centre-of`, `circle`, `common`, `cut`, `cylinders`, `dimension`, `end-sketch`, `export`, `expose`, `fillet-of`, `from`, `fuse`, `ground`, `instance`, `interface`, `journal`, `library`, `line`, `mate`, `mid-plane`, `nearest`, `of-diameter`, `origin`, `part`, `place`, `plane-at`, `pressed`, `rect`, `relief`, `ridges-of`, `section-view`, `sheet`, `shoulder`, `sketch`, `smallest`, `taper`, `tbd`, `union`, `view`, `views`, `walls-of`, `xy`
- The facts and the outcomes agree on every step's source (predicted or settled).

## What the corpus is too thin to say

- 98 settled steps in 46 classes, 33 of them standing in one family only: a promotion from those would be a frequency of one history (pattern a).
- 6 refutations: a check rule needs one to recur (pattern b); the generator's tier-3 differential run is the volume source, read here from the tests' corpus.
- References Ambiguous 0, Lost 2 of 163 (the liveness ledger over the facts: ambiguous 0, lost 2): nothing can cluster (pattern e).
- 3 word classes have four steps or fewer (`?/?`, `feature/import`, `feature/linear`): the risk table (d) ranks them, it does not measure them.
- 73 families over 99 designs; the largest, 20 designs on one blank (spindle-edit-01, spindle-edit-02, spindle-edit-03, spindle-edit-04, spindle-edit-05, spindle-edit-06, spindle-edit-07, spindle-edit-08, spindle-edit-09, spindle-edit-10, spindle-edit-11, spindle-edit-12, spindle-edit-13, spindle-edit-14, spindle-edit-15, spindle-edit-16, spindle-edit-17, spindle-edit-18, spindle-edit-19, spindle-edit-20): a count by design overstates independence, and the family column says by how much.
