# EOP-DISPATCH-CAD-T1 v0.1 — T1 entry gate: the board

Parent: EOP-VS-CAD-DSL-001 v0.1 (T1 entry gate; The board; CAD fundamentals; Validity is tiered; DAG requirements). Ruled 2026-10-19.

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T1.0 | Workspace scaffold; T0 spine moved in; ledgers seeded | done 2026-10-19 (sandbox) | — |
| T1.1 | Board spec in `cad-board`: element kinds (layers 0–6), DoF tables as data, assembly DoF ledger, reference result type, plate as a board with `legal_moves` | landed `d3d389e` (43 tests); gate item "Euler subset" open → R2 | cad-board-001 (accepted 2026-10-19) |
| T1.1-R2 | Euler delta per reaction as predicted postconditions; Q3/Q4 behaviour | landed `97f8bad` (62 tests). **T1 entry gate met.** | cad-board-001-R2 (accepted 2026-10-19) |
| T1.2 | `cad-vocab`: lexicon as a dsl-ast AtomBag (words as catalogued typed atoms); concatenative reader to a word stream with spans; signature checking against the board; `vocabulary`; `examples/plate.cad` reads and checks | landed `043307a` (63 tests); surface rulings → R2 | cad-vocab-001 (accepted 2026-10-19) |
| T1.2-R2 | Apply surface rulings: plane as a value, `:as` names, scoped definition names, units, Why carries the gap, Board owns names | landed `f5fee21` (159 tests across cad-board and cad-vocab). **T1.2 closed.** | cad-vocab-001-R2 (accepted 2026-10-19) |
| T1.3 | Operand rule (postfix, word reads ahead), unique labels, `:as` binds the result, Point2 constructors; multi-profile sketches; lowering cad-vocab → cad-lower → cad-freecad; plate from source through FreeCAD; rehearsal fillet and patterned hole verify LocalOp/Transform deltas | landed `596743a` (5 stepped commits; plate from source through the kernel, predictions == facts; LocalOp and Transform verified, isolated-edge limit found and pinned) | cad-vocab-002 (accepted 2026-10-19) |
| T1.4 | Housekeeping (emitter into cad-freecad; `Value::Solid` carries NodeId); `build` as the execution loop (check → lower → run → record kernel facts on the board → re-check); MCP server (`rmcp`, stdio): `vocabulary`, `check`, `build`, `legal_moves`; Zed `context_servers` wiring | landed `120bbbd` (4 stepped commits; 239 tests; stdio smoke test green; Zed GUI walk-through not run by the session) | cad-mcp-001 (accepted 2026-10-19) |
| T1 exit | Spindle housing as a single part from source, checked and built from Zed | **MET 2026-10-19**: `examples/spindle-housing.cad` written by the Zed agent from `vocabulary`, self-corrected after C0037, built with predictions == facts, volume 576000 − 27840π; sandbox re-verified. Carry-over: Zed `context_servers` wiring unverified (agent drove the binary over stdio itself) | t1-exit (accepted 2026-10-19) |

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

## Rulings on cad-board-001 (2026-10-19)

All 13 deviations accepted. Open questions ruled:

1. **Euler operator subset.** The board never applies Euler operators; the kernel does. What the gate needs is each reaction's predicted effect on the Euler counts, so a word's postcondition can be stated and checked. Ruled: the gate item reads "Euler delta per reaction"; built in T1.1-R2. V&S T1 entry gate wording amended accordingly.
2. **Spline DoF.** Stays `Unsupported` and refused (Law 8) until T4; rule to be set then (per pole, weights separate).
3. **Pad on an under-constrained sketch.** Fully-constrained only. PartDesign's permissiveness is not the standard; DoF > 0 is incomplete intent (Law 5).
4. **Solver DoF vs ledger DoF.** Solver greater than ledger: accept, record `RedundantOrDegenerate` on the sketch (the necessary-not-sufficient case). Solver less than ledger: refuse; it means the table or the model is wrong (Law 6).
5. **AGENTS rule 8 scope.** Types, calls, strings and identifiers count as naming FreeCAD; comments do not.

## Rulings on cad-board-001-R2 (2026-10-19)

All 9 deviations accepted. Open questions ruled:

1. **Unpredicted builds.** Accept as `Checked::Unpredicted(gap)` (Law 8 done properly); refusing would make every dress-up unrecordable. Every report and `legal_moves` result must surface the count of unpredicted builds; a gap is never silent.
2. **LocalOp and Transform deltas.** Unverified until T1.3, which adds a rehearsal fillet and a patterned hole on a scratch plate against the kernel. Until then they stay marked unverified in doc comments and are not relied on by any contract.
3. **RedundantOrDegenerate with solver DoF 0.** Does not admit Pad. Redundancy is an intent defect to be fixed at source, not tolerated (Law 5, consistent with ruling 3 on cad-board-001).

**Refinement to Q2 (not a reopening).** `dsl-ast::AtomBag` is a kind catalogue of typed atoms, not a token stream. The lexicon (words, signatures, glosses, examples, links to board contracts) is held as an AtomBag; the concatenative program is cad-vocab's own word stream with spans, referencing lexicon atoms. If the session finds the AtomBag unfit even for the lexicon, it raises an open question; it does not fork the dsl core.

## Rulings on cad-vocab-001 (2026-10-19)

All 11 deviations accepted. Open questions ruled (Q2 and Q4 by Adam):

1. **dsl-parser in the workspace table.** Accepted: same repo, same tag, the dsl family stays on one rev. No re-export change to the core.
2. **Rule 11 amended (Adam).** Like-unit groups (w h; x y) may stay positional; more than two *heterogeneous* inputs take named values; the stack comment stays mandatory. `rect` and `circle` stand as written. AGENTS rule 11 and the V&S table updated.
3. **Feature names.** Features take an optional named value `:as <name>`; default label is the word (`Pad`, `Pocket`). `examples/plate.cad` names the pocket `:as hole`; equality with `plate()` becomes strict.
4. **Plane is a stack value (Adam).** `xy` pushes a plane; `sketch` is `( plane -- sketch )`; `:at <length>` is a named value on `sketch`. No pending context words anywhere in the lexicon (hidden context is the write-only failure rule 11 exists to prevent). Line 1 of `examples/plate.cad` corrected.
5. **Board owns its names.** `Board` labels become owned `String`s; the interner goes. Small cad-board API change, permitted in this item.
6. **Names inside definitions are scoped.** A definition that binds names must be called with `:as <name>`; inner names are prefixed `<name>.<inner>` (a feature tree, not a flat namespace). Calling such a definition without `:as` is an error.
7. **Multi-profile sketches.** `Board` holds `Vec<ProfileShape>` per sketch; built in T1.3 with the base words (a plate with holes in one sketch is basic, not T2).
8. **Why carries the gap.** When a feature is `Unpredicted(gap)`, a later word's refusal reads `Unpredicted(gap)` on the base, never `NoSolid`.
9. **Units.** `mm` and `deg` in T1; both spaced (`10 mm`) and attached (`10mm`, `Ø20mm`) forms are accepted and read identically. Other units are an open question for T4.

## Rulings on cad-vocab-001-R2 (2026-10-19)

All 12 deviations accepted. Open questions ruled:

1. **Operands are postfix; the word reads ahead.** One rule, the FORTH parsing-word convention (`CREATE name`, `VARIABLE x`): a word's name operand and named values follow the word and belong to it; nothing is ever carried forward to the next word. `xy sketch outline :at 0 mm`; `bore through pocket :as hole`. The "forward if the previous word does not take it" rule is retired. `examples/plate.cad` is corrected accordingly.
2. **Labels are unique.** A second feature that would take an already-used default label is `NameRequired`; no silent numbering (Law 10 in spirit: identity is explicit).
3. **`:as` binds the result.** `slab :as left` binds `left` to the definition's result value as well as prefixing inner names; `left` is then a stack-pushing name like a sketch name.
4. **Stack value types extended.** The stack carries layer 0–1 values (Length, Angle, Ratio, Diameter as a tagged Length, Point2, Point3, Direction, Axis, Plane, Placement), handles to board nodes (Sketch, Solid), and operand enums (Terminator). `Anchor` is retired: `origin` pushes a Point2, and `rect`/`circle` take a Point2. V&S section updated.
5. **Pad onto an unpredicted base** stays legal and unpredicted, consistent with ruling 1 on cad-board-001-R2 (accept, count, never silent).

## Rulings on cad-vocab-002 (2026-10-19)

All 15 deviations accepted. Deviation 6 amends the V&S: the checker verifies kinds and reads numbers only for profile containment (holes strictly inside the outline, apart from each other), because the Euler delta depends on it. Open questions ruled:

1. **Emitter moves to cad-freecad.** `cad-lower` keeps the typed document model and `lower`; `cad-freecad` holds the Python emitter and the executor, so exactly one crate names the kernel (rule 8, law 4). First step of T1.4.
2. **Rehearsal features stay rehearsal-only** (kernel edge numbers) until T2 gives named references; they do not become words before then.
3. **Point on one axis** stays an explicit gap (Law 8) until T2.
4. **`Value::Solid` carries its `NodeId`.** `:as hole` must bind an identity, not a bare solid (Law 10 in spirit). T1.4 housekeeping.
5. **Kernel facts are recorded back on the board.** `build` is the execution loop of the V&S: check → lower → run → record per-feature facts on the board (a `NeedsRehearsal` feature becomes `Built(facts)`) → re-check the remaining suffix. T1.4 builds it; this is what makes `build` a step of the loop rather than a one-shot.

## Rulings on cad-mcp-001 (2026-10-19)

All 11 deviations accepted. Deviation 1 corrects an error in the prompt (the plate's sketches are consumed at the end, so `pocket` is not legal there); the session tested the true statement. Deviation 10 is a misread: AGENTS.md rule 2 already says `receipts/inbox/`. Open questions ruled:

1. **Working directory.** Zed's `context_servers` command carries path, args and env and, to the sandbox's knowledge, no working directory; the `sh -c cd` wrapper stays until the walk-through confirms or refutes it. Tools accept absolute paths; relative paths resolve against the server's cwd. If the walk-through shows Zed passes a cwd, drop the wrapper in T2 housekeeping.
2. **`legal_moves` stays check-only.** The settled legal set is carried by `build`'s outcome. A tool that quietly runs the kernel is the kind of hidden cost Law 6 and the loop are designed to make explicit.
3. **`inspect`, `render`, `export`** are T2 items (references and drawings), with `export` first since STEP already exists in the executor.
4. **Solver DoF.** `build`'s outcome reports the solver's DoF per sketch beside the ledger's; `check` stays ledger-only (no kernel).
5. **The Zed walk-through is Adam's**, as the T1 exit rehearsal; the session was right not to edit the owner's settings. The exit itself is the spindle housing written, checked and built from Zed's Agent panel through `cad-mcp`, with the agent learning the words from `vocabulary`. The exit note (what the agent did, what the tools answered, any gap) is filed by Adam as `receipts/inbox/t1-exit.md`.

## Tranche T1 closed (2026-10-19)

Exit met. The four findings from the exit agent become T2 items (see EOP-DISPATCH-CAD-T2): disjoint profiles in one pocket (T2.2), relative placement and references (T2.1, the reference type in practice), the erroring sketch missing from `check`'s list and label capitalisation (T2.0 housekeeping, with the Zed wiring verification). Tranche totals: 32 open questions raised, all ruled; 0 halts; 239 tests at exit.
