# EOP-DISPATCH-CAD-T4 v0.1 — The board core, liveness, solid ops and the lathe

Parent: EOP-VS-CAD-DSL-001 v0.1 (T4 row; Law 14; The register; T4 entry gate; DAG requirements; Scope). T3 closed 2026-10-22 (EOP-DISPATCH-CAD-T3 §Rulings on cad-asm-007). T4 decision (cad-asm-006): `board-core` is extracted first on the audit's boundary with the three traits (Schema, Oracle, Order); CA's port is the paper walk-through; the liveness gate runs on the extracted core.

Gate (AGENTS rule 3): check-step per step commit; check-item before the receipt; check-exit at the T4 exit only.

Exit gate (V&S T4 row): derived words reused across two projects; the register's proposals ruled; the liveness ledger within gate on the spindle; `board-core` consumed by a second domain on paper; the lathe's first real parts drawn.

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T4.0 | Liveness and housekeeping from the T3 exit (cad-asm-007 rulings 1, 3, 5, 7; cad-asm-006 OQ3): incremental topology report (tip and referenced elements in full, counts for the rest; a 50-seat plate in seconds); "may cross" is NeedsRehearsal never a refusal; past an undecided move every move with determined dependencies is legal; MCP paths confined to the project root; conformance headless by default with `--gui`; failing-run text kept; the balloon read-back's refuse-and-redraw traced with it; assembly views held against the sheet when whole | open | cad-core-000 |
| T4.1 | `board-core` extracted (rule 16, the cad-asm-006 audit boundary): `Table<S: Schema>`, handles, `Resolution<T>`, `Query`, `Cursor`, the six operations + `link`/`edges`, the generic queries (dependents, live-through, blocked-by, tip); a fact's tier on `Fact`; `depends-on` as edges (pattern source, carried value); `NodeKind` public as the core's row tag; the three traits Schema / Oracle / Order with cad-board implementing them; `blake3` content addressing with the cache keyed by it and allowed to outlive a build; `legal_moves` over every word through Schema; CA's port written as a paper walk-through in the receipt (its Schema, Oracle, Order named, nothing coded); public surface of cad-board expected to fall | blocked by T4.0 | |
| T4.2 | The liveness gate (V&S T4 entry gate): `revolve ( sketch axis -- solid )` and the turned-part words a spindle needs (shoulder, journal as a cut, relief, taper, thread relief by groove); the spindle with 150+ faces, every journal and shoulder exposed; two identical journals (Ambiguous resolved by provenance); a composite seat (one interface over several coplanar faces, `faces-of … expose`); a mid-history edit with every downstream interface re-resolving; the liveness ledger (Resolved / Ambiguous / Lost / NeedsRehearsal per build) beside the three; kernel-call and wall-clock budgets | blocked by T4.1 | |
| T4.3 | Solid ops and derived vocabulary: `fuse`, `cut`, `common` on solids (Part/OCCT, non-history, lowered as Part::MultiFuse/Cut/Common) with their Euler deltas or NeedsRehearsal; word definitions `: name ( sig ) … ;` in a pack of the design's own, with gloss and example mandatory (rule 11), checked like base words, choice points inside definitions still refused; a shop library (`bearing-seat`, `t-slot`, `dovetail`, `counterbore`) reused across two example projects | blocked by T4.2 | |
| T4.4 | The register's first run: `scripts/register.py` over every build's facts and forks since T2 and the conformance baselines, emitting proposals in the dispatch's shape (catalogue rows with conditions, check rules, candidate words, risk by word class, naming clusters) with the runbooks that support each; nothing applied; the owner rules | blocked by T4.3 | |
| T4.5 | The lathe's first real parts from the toolroom-lathe brief: the bed section (a revolved/extruded casting with ways as exposed faces), the real headstock layout (horizontal bore, caps closing the ends), the spindle (T4.2) mated in; each with its drawing; the lathe assembly file nesting headstock and bed | blocked by T4.2 | |
| T4 exit | Derived words reused across two projects; register proposals ruled and the accepted ones landed; liveness ledger within gate; board-core consumed by CA on paper; bounded volume run (spindle × 20 edits; register over the run); FreeCAD 26.3 conformance if installed | | |

## Halt conditions

As AGENTS.md rule 10, plus: a core type that must know a CAD kind to work (the boundary is wrong); a liveness ledger whose Lost count is not near zero on the spindle (stop and report the fraying row, do not patch); a derived word whose expansion the checker cannot verify from its signature.

## Rulings

(none yet)
