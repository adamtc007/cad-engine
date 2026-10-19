# EOP-DISPATCH-CAD-T2 v0.1 — References and drawings

Parent: EOP-VS-CAD-DSL-001 v0.1 (T2 row; The board, layer 7 Interface and the reference type; Law 10; Validity is tiered). T1 closed 2026-10-19 (EOP-DISPATCH-CAD-T1 §Tranche T1 closed).

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T2.0 | Housekeeping from the T1 exit: labels keep the case written in the source; a sketch that errors still appears in `check`'s sketch list with its state; verify Zed `context_servers` wiring in the Agent panel (drop the `sh -c cd` wrapper if Zed passes a cwd); `build` reports solver DoF beside the ledger's (T1.4 ruling 4) | landed `af79ea1` (4 stepped commits; 251 tests) | cad-t2-000 (accepted 2026-10-19) |
| T2.1 | Named references: the reference type in practice — a feature's faces and edges addressed by semantic name (`top-of block`, `edges-of bore`), resolved against the kernel's element map with Resolved / Ambiguous / Lost surfaced; `fillet` and `chamfer` as words on named edges (the rehearsal features become words); relative placement (`centre-of`, offsets from a named face) | open | cad-ref-001 |
| T2.2 | Disjoint profiles in one pocket (islands as separate through-cuts, composed delta k × (2,3,1,3,0,1)); a `pattern` word (linear, polar) with the Transform delta | blocked by T2.1 | |
| T2.3 | Interfaces (layer 7): `expose` declares a journal, bore, shoulder or bolt circle with kind, nominal and tolerance class, resolving to topology inside the part | blocked by T2.1 | |
| T2.4 | Drawings: `sheet`, `view`, `section-view`, `dimension` on named references via TechDraw; `export` (STEP, STL, FCStd, PDF/SVG) and `render` as MCP tools | blocked by T2.1 | |
| T2 exit | A dimensioned drawing of the spindle housing regenerates unchanged from source; the housing declares its interfaces | | |

## Halt conditions
As T1, plus: a reference that would need a silent re-bind to proceed (Law 10); any dependence on FreeCAD's Python assembly joints.

## Rulings on cad-t2-000 (2026-10-19)

All 7 deviations accepted. Open questions ruled:

1. **Path base is the project root.** Name it: the nearest ancestor of the first absolute path containing `.git` (else `Cargo.toml`), then the server's cwd. The current parents search is that in effect; make it explicit in T2.1 housekeeping and document it.
2. **Zed walk-through result** is filed by Adam as `receipts/inbox/zed-wiring.md` when run; until then the wrapper stays and nothing changes.
3. **Errored sketch entries carry the code only;** `diagnostics` is the one place for text.
4. **One namespace, case-sensitive, unique per scope** is the intended end state (Law 10: one name, one thing). A new name that differs from an existing one only by case is an error, so `Bore` beside `bore` cannot arise.
