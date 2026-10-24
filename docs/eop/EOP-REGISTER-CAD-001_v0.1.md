# EOP-REGISTER-CAD-001 v0.1 — The register's first run

Parent: EOP-DISPATCH-CAD-T4 v0.1 (T4.4); EOP-VS-CAD-DSL-001 "The register" (the five patterns, the two safety rules), Law 14, Law 10, "The outline", Appendix B. Receipt: cad-core-004.

Written by `scripts/register.py proposals` at `eaed32b` over the corpus below: `conformance/1.1.4.facts`, every example's outcome rebuilt headless once through the MCP server (`build` and `outline`), the receipts in `~/eop-inbox/done/cad-*.md`, and `examples/*.cad` with the shop library. Execution layer, not intent (AGENTS rule 13).

**Nothing here is applied.** Each row is a proposal with the runbooks (the facts' keys, the source lines, the receipts' items) that support it; the owner rules on each in the Ruling column, as on a receipt. **A proposal is a stated condition the ledger or checker could verify, never a frequency** (V&S, the register's second rule): a count the register cannot state a condition for is listed under "Evidence the register does not propose", with why. The register never feeds `legal_moves` without a ruling in between. A second run is written as v0.2 beside this one, never over it, so the rulings here stand.

Proposals: 7 ((a) 1, (b) 0, (c) 4, (d) 1, (e) 1); evidence not proposed: 11.

## Scoreboard (proposals)

| Id | Pattern | Proposal | Condition | Evidence | Would change | Supported by | Ruling |
| --- | --- | --- | --- | --- | --- | --- | --- |
| REG-A1 | (a) | Appendix B row: pocket through of circle on floor-of → (+2,+3,+1,+3,0,+1), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted | a pocket of a circle, through to the far side, sketched on the floor of the cut before it, its outline strictly inside that floor, the floor's cut blind and apart from every other earlier cut, into pocket to-depth of circle | 6 steps settled (+2,+3,+1,+3,0,+1), 2 designs (fixture-plate, spindle-housing-shop), 2 families; no step of the class settled otherwise | Appendix B | fixture-plate feature.bolt-1.shank.hole, fixture-plate feature.bolt-2.shank.hole, fixture-plate feature.bolt-3.shank.hole, fixture-plate feature.bolt-4.shank.hole, spindle-housing-shop feature.bolt-1.shank.hole, spindle-housing-shop feature.bolt-2.shank.hole, cad-core-003 dev 18, cad-core-003 dev 19 (+1) | **Accepted 2026-10-24.** The row joins Appendix B with its condition and the checker predicts it (T4.5). |
| REG-C1 | (c) | pack word `stock ( w h t -- solid )`: a block of stock w by h, t thick, squared on the base plane at the origin | what it factors: `sketch origin rect end-sketch \| pad`, where the sketch and its elements are referred to by nothing else; heterogeneous positional inputs 1 (rule 11 allows two); read aloud: bearing-cap: `xy sketch outline :at 0 mm origin 120 mm 80 mm rect end-sketch outline 15 mm pad :as plate` becomes `120 mm 80 mm 15 mm stock :as plate` / cube-drawing: `xy sketch outline :at 0 mm origin 50 mm 50 mm rect end-sketch outline 50 mm pad :as cube` becomes `50 mm 50 mm 50 mm stock :as cube` | 13 uses in 13 designs (bearing-cap, cube-drawing, fixture-plate, plate, spindle-housing, spindle-housing-blind, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-joined, spindle-housing-patterned, spindle-housing-shop), 6 families | pack word (shop library) | bearing-cap line 2, cube-drawing line 6, fixture-plate line 3, plate line 2, spindle-housing-blind line 2, spindle-housing-choice line 2, spindle-housing-drawing line 2, spindle-housing-dressed line 2 (+5) | **Rejected 2026-10-24.** It hides the base sketch; `blank`/`pad` already read as stock, and every example's first lines would change for no gain in meaning. |
| REG-C2 | (c) | pack word `drill-through ( faces point2… :dia d -- solid )`: holes Ø d drilled through from the face at the points | what it factors: `sketch (at circle)+ end-sketch \| through pocket`; `sketch at circle end-sketch \| through pocket`; `sketch top-of centre-of circle end-sketch \| through pocket`, where the sketch and its elements are referred to by nothing else; heterogeneous positional inputs 2 (rule 11 allows two); read aloud: bearing-cap: `xy sketch bolts :at 15 mm 20 mm 15 mm at Ø8 mm circle 100 mm 15 mm at Ø8 mm circle 20 mm 65 mm at Ø8 mm circle 100 mm 65 mm at Ø8 mm circle end-sketch bolts through pocket :as holes` becomes `xy :at 15 mm 20 mm 15 mm at 100 mm 15 mm at 20 mm 65 mm at 100 mm 65 mm at drill-through :dia Ø8 mm :as holes` / spindle-housing-blind: `xy sketch bolts :at 60 mm 20 mm 15 mm at Ø8 mm circle 100 mm 15 mm at Ø8 mm circle 20 mm 65 mm at Ø8 mm circle 100 mm 65 mm at Ø8 mm circle end-sketch bolts through pocket :as holes` becomes `xy :at 60 mm 20 mm 15 mm at 100 mm 15 mm at 20 mm 65 mm at 100 mm 65 mm at drill-through :dia Ø8 mm :as holes` | 22 uses in 10 designs (bearing-cap, plate, spindle-housing, spindle-housing-blind, spindle-housing-choice, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-joined, spindle-housing-patterned), 4 families | pack word (shop library) | bearing-cap line 10, spindle-housing-blind line 10, spindle-housing-drawing line 10, spindle-housing-interfaces line 10, spindle-housing-joined line 6, plate line 6, spindle-housing-choice line 11, spindle-housing-dressed line 10 (+14) | **Accepted 2026-10-24, into the shop library** (`examples/shop.cad`), not the base lexicon: derived words live in a library until use across projects earns a base-word ruling at an exit (T4.5). |
| REG-C3 | (c) | pack word `round-corners ( solid r -- solid )`: the corners of the block rounded r: the vertical edges of its sides | what it factors: `sides-of edges-of vertical fillet`; heterogeneous positional inputs 2 (rule 11 allows two); read aloud: spindle-housing-drawing: `block sides-of edges-of vertical 5 mm fillet :as corners` becomes `<solid> 5 mm round-corners :as corners` / spindle-housing-dressed: `block sides-of edges-of vertical 5 mm fillet :as corners` becomes `<solid> 5 mm round-corners :as corners` | 3 uses in 3 designs (spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces), 1 family | pack word (shop library) | spindle-housing-drawing line 17, spindle-housing-dressed line 26, spindle-housing-interfaces line 17 | **Not yet 2026-10-24.** One family; the register's own independence rule applies to (c) as to (a). Re-propose when a second blank uses it. |
| REG-C4 | (c) | pack word `blind-bore ( faces point2… :dia d :depth length -- solid )`: holes Ø d bored to the depth from the face at the points | what it factors: `sketch at circle end-sketch \| to-depth pocket`, where the sketch and its elements are referred to by nothing else; heterogeneous positional inputs 2 (rule 11 allows two); read aloud: spigot-cap-import: `cap.front sketch dowel :at 0 mm 25 mm 0 mm at Ø6 mm circle end-sketch dowel 4 mm to-depth pocket :as doweled` becomes `cap.front 25 mm 0 mm at blind-bore :dia Ø6 mm :depth 4 mm :as doweled` / spindle-housing-blind: `xy sketch centre :at 60 mm 60 mm 40 mm at Ø40 mm circle end-sketch centre 40 mm to-depth pocket :as bore` becomes `xy :at 60 mm 60 mm 40 mm at blind-bore :dia Ø40 mm :depth 40 mm :as bore` | 2 uses in 2 designs (spigot-cap-import, spindle-housing-blind), 2 families | pack word (shop library) | spigot-cap-import line 10, spindle-housing-blind line 6 | **Accepted 2026-10-24, into the shop library**, as REG-C2 (T4.5). |
| REG-D1 | (d) | rehearsal budget split by word class, in proportion to each class's undecided steps (this corpus: feature/pocket 56%, feature/chamfer 17%, feature/fillet 11%, feature/import 6%, feature/pad 6%, feature/polar 6%); `legal_moves` lists a class decided at the intent tier before one undecided in half its steps or more | a word class whose steps are settled or refuted in ≥ 50% of ≥ 3 steps over ≥ 2 families (feature/fillet 50% of 4); the split recomputed by the register at each tranche exit, ruled before it is used | feature/chamfer: 3 settled + 0 refuted of 3; feature/fillet: 1 settled + 1 refuted of 4; feature/import: 1 settled + 0 refuted of 1; feature/pad: 1 settled + 0 refuted of 15; feature/pocket: 10 settled + 0 refuted of 43; feature/polar: 1 settled + 0 refuted of 1 | budget (rehearsal) and `legal_moves` ordering | spindle-housing-choice feature.flange-edges, spindle-housing-choice choice.flange-edges | **Accepted 2026-10-24 as ordering, not as a split budget:** undecided classes come after decided ones in `legal_moves`, and rehearsal plays forks of the decided classes first; the budget stays one number per build (T4.5). |
| REG-E1 | (e) | check rule (naming): refuse at check what the outline refuses at `shell-1.shell` | in an assembly, a part named N (`part "…" :as N`) whose own file labels a node N: in the instance's transparent scope (cad-core-001 ruling 3) `<instance>.N` answers to both (a part and a pad); one name is one node within a scope (V&S naming rules), so `check` refuses it with the two spans, as the outline does today only when it is asked | spindle-in-shell: the outline refused (`the outline is refused: two nodes answer to `shell-1.shell`: a part and a pad`) while the build is `built`; the build and the conformance facts do not see it | check rule (naming) / provenance | spindle-in-shell outline, cad-core-001 que 3 | **Accepted 2026-10-24.** Refused at check with both spans (new C-code); the instance scope stays transparent (cad-core-001 ruling 3) because that is how the language reads; `spindle-in-shell.cad` is renamed to pass (T4.5). |

## Evidence the register does not propose

| Pattern | What the corpus shows | Why it is not proposed |
| --- | --- | --- |
| (a) | chamfer `NeedsRehearsal(LocalOperation)`: 3 settled in spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces with (+1,+2,+1,+1,0,0) | too thin: one family (3 designs on one blank); Appendix B already records (+1,+2,+1,+1,0,0) observed for its gap row |
| (a) | fillet `NeedsRehearsal(LocalOperation)`: 1 settled in spindle-housing-choice with (+8,+16,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | import `Imported`: 1 settled in spigot-cap-import with (+6,+9,+6,+9,+1,+1) | an import's counts are its file's: there is no source to predict them from |
| (a) | pad `NeedsRehearsal(BooleanWithBase)`: 1 settled in spindle-housing-choice with (+8,+12,+5,+6,0,0) | too thin: one design; wants a second history |
| (a) | pattern `NeedsRehearsal(Transform)`: 1 settled in spindle with (+184,+276,+115,+138,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+16,+24,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+12,+20,+8,+8,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in fixture-plate with (+8,+12,+4,+4,0,0) | too thin: one design; wants a second history |
| (a) | pocket `NeedsRehearsal(BooleanWithBase)`: 1 settled in spigot-cap-import with (+2,+3,+2,+3,0,0) | too thin: one design; wants a second history |
| (b) | fillet across a wall: spindle-housing-choice choice.flange-edges 5 mm refuted (r 5, t 8); spindle-housing-choice choice.flange-edges 3 mm built (r 3, t 8) | one refutation: the condition is stated (a fillet of size r on both horizontal edges of a pad's sides, the pad t long: refused where r ≥ t/2 (the two roundings meet across the side)) and separates it from the survivor, but it has not recurred |
| (c) | `sketch at circle end-sketch \| counterbore`: 6 times in 2 designs (fixture-plate, spindle-housing-shop), 2 families | a derived word's use: the sketch handed to `counterbore` could be its input (a point, `:at`), a change to its signature, not a new word |

## Risk by word class (pattern d)

A step's word class is the pack and word that made it (a step made inside a derived word is its base word's). Undecided is settled or refuted; the share is of every undecided step in the corpus.

| Word class | Steps | Predicted | Settled | Refuted | Undecided | Share of the undecided | Why undecided |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `feature/pocket` | 43 | 33 | 10 | 0 | 23% | 56% | NeedsRehearsal(BooleanWithBase) 10 |
| `feature/pad` | 15 | 14 | 1 | 0 | 7% | 6% | NeedsRehearsal(BooleanWithBase) 1 |
| `feature/fillet` | 4 | 3 | 1 | 1 | 50% | 11% | NeedsRehearsal(LocalOperation) 1 |
| `feature/chamfer` | 3 | 0 | 3 | 0 | 100% | 17% | NeedsRehearsal(LocalOperation) 3 |
| `feature/revolve` | 2 | 2 | 0 | 0 | 0% | 0% |  |
| `feature/linear` | 2 | 2 | 0 | 0 | 0% | 0% |  |
| `feature/import` | 1 | 0 | 1 | 0 | 100% | 6% | Imported 1 |
| `feature/groove` | 1 | 1 | 0 | 0 | 0% | 0% |  |
| `feature/polar` | 1 | 0 | 1 | 0 | 100% | 6% | NeedsRehearsal(Transform) 1 |

## References by shape (pattern e)

A reference's shape is its words with the names dropped.

| Reference shape | Resolved | Ambiguous | Lost | Pending | Unresolved |
| --- | --- | --- | --- | --- | --- |
| `face-of` | 24 | 0 | 0 | 0 | 0 |
| `top-of` | 18 | 0 | 0 | 0 | 0 |
| `walls-of` | 10 | 0 | 0 | 0 | 0 |
| `floor-of` | 7 | 0 | 0 | 0 | 0 |
| `faces-of` | 5 | 0 | 0 | 0 | 0 |
| `(a name)` | 0 | 0 | 0 | 3 | 1 |
| `sides-of` | 4 | 0 | 0 | 0 | 0 |
| `sides-of edges-of` | 4 | 0 | 0 | 0 | 0 |
| `front-of` | 3 | 0 | 0 | 0 | 0 |
| `faces-of of-diameter` | 3 | 0 | 0 | 0 | 0 |
| `sides-of edges-of vertical` | 3 | 0 | 0 | 0 | 0 |
| `around` | 3 | 0 | 0 | 0 | 0 |
| `bottom-of` | 2 | 0 | 0 | 0 | 0 |
| `right-of` | 2 | 0 | 0 | 0 | 0 |
| `faces-of planes` | 1 | 0 | 0 | 0 | 0 |
| `faces-of planes largest` | 1 | 0 | 0 | 0 | 0 |
| `sides-of edges-of horizontal` | 1 | 0 | 0 | 0 | 0 |
| `back-of` | 1 | 0 | 0 | 0 | 0 |


## The corpus

- **Builds:** 22 examples (19 built, 3 partial), 12 part instances built inside assemblies, 2 rehearsal forks played; 85 kernel calls in all, the most against its budget 4/50
- **Steps:** 72 (55 predicted, 17 settled by the kernel); NeedsRehearsal in the facts (assemblies' parts included): Imported 1, NeedsRehearsal(BooleanWithBase) 11, NeedsRehearsal(LocalOperation) 6, NeedsRehearsal(Transform) 2
- **Refutations:** 1
- **References by standing** (the outcomes' reference list): Pending 3, Resolved 92, Unresolved 1; the liveness ledger summed over the facts: resolved 211, ambiguous 0, lost 0, pending 8, needs-rehearsal 20
- **Receipts:** 27, with 368 deviations and 157 open questions read as text
- **Words used** (62 of the 79 base words, 722 uses; 14 derived words, 19 uses): `at` 61, `sketch` 56, `end-sketch` 56, `circle` 50, `xy` 42, `pocket` 33, `expose` 33, `top-of` 27, `through` 25, `face-of` 24, `journal` 22, `origin` 18, `rect` 18, `shoulder` 18, `dimension` 17, `pad` 15, `interface` 15, `front-of` 14, `instance` 12, `export` 11, `walls-of` 10, `part` 10, `mate` 8, `balloon` 8, `to-depth` 8, `sheet` 7, `views` 7, `line` 7, `place` 6, `faces-of` 5, `centre-of` 4, `right-of` 4, `adopt` 4, `sides-of` 4, `edges-of` 4, `fillet` 4, `polar` 3, `tbd` 3, `ground` 3, `bom` 3, `assembly` 3, `bom-table` 3, `taper` 3, `of-diameter` 3, `vertical` 3, `around` 3, `chamfer` 3, `bottom-of` 2, `library` 2, `floor-of` 2, `revolve` 2, `mid-plane` 2, `section-view` 2, `linear` 2, `arc` 1, `import` 1, `planes` 1, `largest` 1, `horizontal` 1, `back-of` 1, `relief` 1, `groove` 1; derived: `counterbore` 6, `t-slot` 1, `dovetail` 1, `seat-circle` 1, `shank-circle` 1, `head-recess` 1, `shank-hole` 1, `throat-outline` 1, `undercut-outline` 1, `throat` 1, `undercut` 1, `dovetail-flanks` 1, `dovetail-outline` 1, `bearing-seat` 1
- **Base words no example uses:** `axis-through`, `between`, `blank`, `common`, `cut`, `cylinders`, `fillet-of`, `from`, `fuse`, `left-of`, `nearest`, `plane-at`, `ridges-of`, `smallest`, `union`, `up-to`, `view`
- The facts and the outcomes agree on every step's source (predicted or settled).

## What the corpus is too thin to say

- 17 settled steps in 10 classes, 9 of them standing in one family only: a promotion from those would be a frequency of one history (pattern a).
- 1 refutation: a check rule needs one to recur (pattern b); the generator's tier-3 differential run is the volume source and is not run in this item.
- References Ambiguous 0, Lost 0 of 96 (the liveness ledger over the facts: ambiguous 0, lost 0): nothing can cluster (pattern e).
- 7 word classes have four steps or fewer (`feature/chamfer`, `feature/fillet`, `feature/groove`, `feature/import`, `feature/linear`, `feature/polar`, `feature/revolve`): the risk table (d) ranks them, it does not measure them.
- 15 families over 22 files; the largest, 8 designs on one blank (spindle-housing, spindle-housing-blind, spindle-housing-drawing, spindle-housing-dressed, spindle-housing-interfaces, spindle-housing-joined, spindle-housing-patterned, spindle-housing-shop): a count by design overstates independence, and the family column says by how much.
