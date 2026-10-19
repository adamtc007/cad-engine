# Instructions for agent sessions in this repository

Read this file first. The rules are inherited from corporate-actions-engine and adapted; where they differ, this file wins here.

1. **The plan drives the session, not a finding.** The governing documents are `docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md` (vision & scope; laws, board, ledgers, tranches, decisions) and the current dispatch `docs/eop/EOP-DISPATCH-CAD-*.md` (items, halt conditions). A ruling comes from the sandbox session via the prompt; a session does not re-rule. A session prompt that names no tranche item is refused: write a receipt saying so and stop.
2. **Receipts.** Every prompt gets an inbox receipt: `receipts/inbox/<PROMPT-ID>.md` (see `docs/eop/EOP-RECEIPT-CONTRACT.md`; swept by `scripts/sweep-receipts.sh` into ~/eop-inbox) with `## ID / ## Done / ## Files / ## Tests / ## Deviations (with reasons) / ## Open questions`. A redo is `<PROMPT-ID>-R2.md`, never an overwrite.
3. **The gate** is `scripts/check-all.sh`: fmt, clippy `-D warnings`, tests in debug and release, on the Mac. A commit chain is `&&`-gated on it. No GitHub Actions, ever.
4. **Red then green.** Every item is proven by small tests of logic and data. Volume runs and fuzzing happen only at a tranche exit, never inline, never unruled.
5. **Laws of the V&S bind every crate.** Source is truth (1); the runtime is Rust, safe code (2); emitted Python is dumb transport (3); lower to the FreeCAD document model (4); check before execute (5); facts not trust (6); own what FreeCAD does in Python (7); explicit gaps (8); ledgers are invariants (9); identity is explicit — Resolved / Ambiguous / Lost, never a silent re-bind (10).
6. **Import law.** SemOS core by git tag only (one rev for the dsl family); nothing from ob-poc; nothing from corporate-actions-engine (copy shape, not code); the constellation DAG is not imported — `cad-board` is the board; `bpmn-lite` not before T3.
7. **Crate shape.** Each crate root exposes exactly `pub mod api;`. `unsafe_code = "forbid"`, `unreachable_pub`, `todo!`/`unimplemented!` and wildcard arms over closed enums are denied.
8. **FreeCAD is reached only through `cad-freecad`.** No other crate names FreeCAD, Python, or a FreeCAD type. Headless `freecadcmd` is the executor; the GUI is for looking.
9. **T1 entry gate.** No parser, no MCP server, until `cad-board` holds element kinds, the DoF table, the Euler operator subset in use, the three ledgers and the reference result type, green on the plate.
10. **Halt conditions:** an open question that changes a law or a ruling; a ledger that cannot be made to balance on a known-valid solid; a reference resolution that would need a silent re-bind to proceed. On a halt, write the receipt and stop; the sandbox rules.

11. **Vocabulary discipline** (V&S, Lexicon model): the contract is the signature and is checked; no stack-shuffling words in the base lexicon; more than two inputs take named values; literals carry units; words are named for the drawing-office action and must read aloud to a machinist; a word longer than about seven words is factored; signature, gloss and example are mandatory and the reader refuses a definition without them.

12. **Ownership by layer.** The V&S is a living, multi-owned document: discussion, comments and edits are open. From the dispatch down (scoreboard, prompts, receipts, rulings on receipts) there is one owner. A dispatch item cites only a dated ruling or a ratified V&S section, never an open discussion; if the V&S changes above an open item, the item halts until re-ruled.
