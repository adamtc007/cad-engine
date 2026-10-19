# EOP-DISPATCH-CAD-T2 v0.1 — References and drawings

Parent: EOP-VS-CAD-DSL-001 v0.1 (T2 row; The board, layer 7 Interface and the reference type; Law 10; Validity is tiered). T1 closed 2026-10-19 (EOP-DISPATCH-CAD-T1 §Tranche T1 closed).

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T2.0 | Housekeeping from the T1 exit: labels keep the case written in the source; a sketch that errors still appears in `check`'s sketch list with its state; verify Zed `context_servers` wiring in the Agent panel (drop the `sh -c cd` wrapper if Zed passes a cwd); `build` reports solver DoF beside the ledger's (T1.4 ruling 4) | open | cad-t2-000 |
| T2.1 | Named references: the reference type in practice — a feature's faces and edges addressed by semantic name (`top-of block`, `edges-of bore`), resolved against the kernel's element map with Resolved / Ambiguous / Lost surfaced; `fillet` and `chamfer` as words on named edges (the rehearsal features become words); relative placement (`centre-of`, offsets from a named face) | blocked by T2.0 | |
| T2.2 | Disjoint profiles in one pocket (islands as separate through-cuts, composed delta k × (2,3,1,3,0,1)); a `pattern` word (linear, polar) with the Transform delta | blocked by T2.1 | |
| T2.3 | Interfaces (layer 7): `expose` declares a journal, bore, shoulder or bolt circle with kind, nominal and tolerance class, resolving to topology inside the part | blocked by T2.1 | |
| T2.4 | Drawings: `sheet`, `view`, `section-view`, `dimension` on named references via TechDraw; `export` (STEP, STL, FCStd, PDF/SVG) and `render` as MCP tools | blocked by T2.1 | |
| T2 exit | A dimensioned drawing of the spindle housing regenerates unchanged from source; the housing declares its interfaces | | |

## Halt conditions
As T1, plus: a reference that would need a silent re-bind to proceed (Law 10); any dependence on FreeCAD's Python assembly joints.
