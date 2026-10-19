# EOP-DISPATCH-CAD-T1 v0.1 — T1 entry gate: the board

Parent: EOP-VS-CAD-DSL-001 v0.1 (T1 entry gate; The board; CAD fundamentals; Validity is tiered; DAG requirements). Ruled 2026-10-19.

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T1.0 | Workspace scaffold; T0 spine moved in; ledgers seeded | done 2026-10-19 (sandbox) | — |
| T1.1 | Board spec in `cad-board`: element kinds (layers 0–6), DoF tables as data, assembly DoF ledger, reference result type, plate as a board with `legal_moves` | open | cad-board-001 |
| T1.2 | Concatenative reader → dsl-ast TypedAtoms; `vocabulary` served from word contracts (vocabulary discipline, AGENTS rule 11) | blocked by T1.1 | |
| T1.3 | Base words with contracts: sketch primitives, pad, pocket; lowering via cad-lower; plate from source | blocked by T1.2 | |
| T1.4 | MCP server (`rmcp`, stdio): `vocabulary`, `check`, `build`, `legal_moves`; Zed `context_servers` wiring | blocked by T1.3 | |
| T1 exit | Spindle housing as a single part from source, checked and built from Zed | | |

## Halt conditions (all items)

- Anything that needs a law (V&S 1–10) changed or a ruled decision (Q1, Q2, Q8, Q12) reopened.
- A ledger that cannot balance on a known-valid solid.
- A reference resolution that would need a silent re-bind to proceed.
- Any need to import the constellation DAG, bpmn-lite, or anything from ob-poc or corporate-actions-engine.

## Item T1.1 — prompt cad-board-001

```
cad-engine · dispatch EOP-DISPATCH-CAD-T1 item T1.1 · PROMPT cad-board-001

Read AGENTS.md and docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md
(sections: The board; CAD fundamentals; Validity is tiered; DAG requirements).

In crates/cad-board only, add — red then green, small tests of logic and data:
1. Element kinds for layers 0–6 of the board as closed enums (no wildcard arms).
2. The sketch DoF table as data (geometry kind → DoF; constraint kind → DoF removed),
   replacing the constants now in ledger.rs; the ledger reads the table.
3. The assembly DoF ledger (mate kind → DoF removed; 6 per rigid part; designed mobility).
4. The reference result type: Resolved(target) | Ambiguous(candidates) | Lost(reason),
   with the rule that resolution never re-binds silently (Law 10).
5. The plate as a board: nodes (Outline, Pad, Bore, Hole) with states, typed edges
   (profile-of, base-of), a cursor, and legal_moves(cursor) over a four-word stub lexicon
   {sketch, pad, pocket, fillet} whose contracts are preconditions over node state.
   Tests: pocket is legal only after pad has produced a solid; fillet is never legal on
   the plate (no edge reference exists); after Hole the Euler ledger balances as recorded.

No parser, no MCP, no FreeCAD in this crate. Gate: scripts/check-all.sh.
Halt on anything that needs a law changed; do not re-rule.

When done, write receipts/inbox/cad-board-001.md in this worktree:
## ID            — cad-board-001, branch, HEAD commit, pushed yes/no; parent: EOP-DISPATCH-CAD-T1 item T1.1, tranche T1
## Done          — what landed, in three lines or fewer
## Files         — paths touched
## Tests         — gate result (debug/release), check-all
## Deviations    — anything not as the prompt or the V&S said, each with its reason
## Open questions — rulings needed, one line each, numbered
If you redo, write cad-board-001-R2.md, never overwrite.
```
