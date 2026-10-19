# cad-board-001

## ID
cad-board-001 · branch `main` · HEAD `d3d389e` (code; this receipt is uncommitted in the worktree) · pushed: no · parent: EOP-DISPATCH-CAD-T1 item T1.1, tranche T1 (T1 entry gate, V&S v0.1 ruled 2026-10-19).

## Done
cad-board now holds closed element kinds for layers 0–6, the sketch DoF and mate DoF tables as total functions over those kinds (read by `SketchDof`, plus a new `AssemblyDof`), and the Resolved/Ambiguous/Lost reference type, in which a binding cannot silently re-bind.
The plate is a board (Outline → Pad → Bore → Hole, with profile-of and base-of edges and a cursor). `legal_moves` covers {sketch, pad, pocket, fillet}, each word's contract checked against node state. Euler-unbalanced facts are refused (Law 9).
43 cad-board tests, red cases included, checked by three mutations (each one turned tests red).

## Files
- `crates/cad-board/src/kinds.rs` (new): Layer, Tier, Quantity/Placement/Curve/Surface/Topology/Datum/SketchGeometry/Constraint/Feature/Body kinds, Reaction, EdgeKind
- `crates/cad-board/src/dof.rs` (new): GeometryDof, sketch geometry and constraint tables, MateKind table, RIGID_PART_DOF
- `crates/cad-board/src/ledger.rs`: SketchDof reads the table (constants removed; fields private); AssemblyDof added; tests rewritten to kinds
- `crates/cad-board/src/reference.rs` (new): Resolution, Candidates (≥2), LostReason, Binding, Rebind
- `crates/cad-board/src/board.rs` (new): Board, NodeId, Cursor, SketchState, FeatureState, Facts, ElementId, Word, Verdict, Why, BoardError, `legal_moves`
- `crates/cad-board/src/plate.rs` (new): `plate_declared()`, `plate()`, PAD_EULER, HOLE_EULER
- `crates/cad-board/src/lib.rs`: modules plus `pub mod api` re-exports
- `AGENTS.md`: rule 12 (staged by the owner during the session) went into `d3d389e` (see Deviations)
- Earlier commit `5eae1e4`: dispatch, receipt contract, sweep script, inbox README (staged by the owner)

## Tests
- `scripts/check-all.sh` exited 0 (`check-all: green`), run unpiped and `&&`-chained into the commit: fmt, clippy `-D warnings`, debug and release.
- Debug: cad-board 43 passed, 0 failed, 0 ignored; cad-freecad roundtrip 2 passed. Release: the same.
- Mutation check (red proven): (M1) dropping the Euler check in `record_build` fails `hole_without_seam_is_refused`; (M2) letting pocket ignore the solid fails 4 plate tests; (M3) a silent re-bind fails `different_target_is_reported_not_taken`. All three were restored, and the restored files are byte-identical.
- The prompt's three tests: `pocket_needs_the_pads_solid` and `pocket_is_illegal_without_a_built_pad` / `_on_two_solids`; `fillet_is_never_legal_on_the_plate` (every cursor) with control `fillet_follows_the_edge_reference`; `hole_balances_as_recorded` (V=10 E=15 F=7 L=9 S=1 G=1).
- No review rounds run.

## Deviations
1. First step: the scaffold was already committed as `d92cded` by the previous prompt. The newly staged dispatch, receipt contract, sweep script and AGENTS change were committed with the given message as `5eae1e4`. Reason: the work was already on `main`; I did not rewrite history.
2. `AGENTS.md` rule 12 was staged by the owner mid-session and went into `d3d389e`. Reason: `git add crates/cad-board` does not unstage other paths; I noticed it after committing and left it in, not reverted. T1.1 is not affected: it cites V&S sections ruled 2026-10-19, and the V&S did not change.
3. Tests and code were written together, not test-first. Red was proven by negative tests plus the three mutations above. Reason: the repo's existing convention is "Red:" negative tests.
4. The stub words carry a gloss only. Signature and example (rule 11) are deferred to the reader in T1.2. Reason: no example syntax is ruled yet, and the reader is what enforces the rule.
5. DoF table choices beyond the V&S: ellipse = 5; spline = `Unsupported`, and the ledger refuses it rather than guess (Law 8); 16 constraint kinds; the origin lock is `Lock` (2); `Tangent` is curve-to-curve (1). Reason: the V&S gives only point, line, circle and arc, and "~15 constraint kinds".
6. Mate kinds: the V&S names 5 of "~8". I added Prismatic 5, Screw 5 and PointOnPlane 1. `MateKind` sits in `dof.rs`, since it is layer 8, outside 0–6. Assembly ledger: 6 × (parts − grounded) − Σ removed, compared with the designed mobility.
7. The plate's "Hole" node is `FeatureKind::Pocket` (a through pocket, as T0 builds it), not `FeatureKind::Hole`.
8. Stub contracts: pad needs a fully constrained, unconsumed sketch; pocket needs exactly one built solid plus a free profile; fillet needs a solid plus a Resolved edge reference. Reason: these are design choices for the stub; PartDesign itself would pad an under-constrained sketch.
9. Element kinds: added an edge kind `Constrains` for layer 4 (the V&S row says "constraint kinds"). `TopologyKind` includes `Compound` but marks it as not an element (6 elements). Curves plus surfaces make 13 kinds against the V&S "~12".
10. Fillet's precondition reads a minimal board-level reference list (producer, topology kind, `Resolution<ElementId>`). This is not the semantic interface or reference model of T2/Q5. Reason: the prompt needs only "no edge reference exists".
11. `record_solve`: a solver result of 0 DoF against an unbalanced DoF ledger is refused. A non-zero solver result is taken as reported (the solver is the sufficiency oracle).
12. Reworded "FreeCAD" out of the ledger and plate comments (one comment was pre-existing). Reason: AGENTS rule 8. The crate doc line "Knows no FreeCAD" is left as it is.
13. The `SketchDof` API changed: it takes kinds and counts, and its fields are private. Only cad-board used it.

## Open questions
1. The Euler operator subset in use (AGENTS rule 9, V&S T1 entry gate) is not in the T1.1 prompt and was not built. Should it be T1.1-R2 or a separate item before T1.2 unblocks?
2. Spline DoF rule (per pole, with or without weights): when, and which rule?
3. Should pad accept a sketch that is Solved with dof > 0 (as PartDesign does), or stay fully-constrained-only?
4. When the solver's non-zero DoF differs from the ledger's count, should the board accept it (current behaviour) or refuse it?
5. AGENTS rule 8 scope: does a comment that names FreeCAD outside cad-freecad count as "naming" it?

## R/T
Open questions raised: 5 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0 · tranche T1 running total: 5 open questions, 0 halts.

## INV
Not applicable: T1.1 touches neither the money nor the universe.
