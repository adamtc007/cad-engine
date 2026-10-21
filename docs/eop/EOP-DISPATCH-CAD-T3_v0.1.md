# EOP-DISPATCH-CAD-T3 v0.1 — Assembly

Parent: EOP-VS-CAD-DSL-001 v0.1 (T3 row; The board, layers 7–8; Validity is tiered: "mates reference interfaces, and interfaces reference topology"; Law 7; Planning and rehearsal; DAG requirements). T2 closed 2026-10-21 (EOP-DISPATCH-CAD-T2 §Rulings on cad-ref-007). Import law: `bpmn-lite` may now be considered, by tag only, and only if a ruling says what it is for.

Exit gate (V&S T3 row): a multi-part assembly placed by mates, solved by the runtime (Law 7) and lowered to App::Link instances with placements, tested in Rust; the headstock sub-assembly (spindle housing, bearing caps, a `tbd` spindle) mated at interfaces, with its BOM and an assembly drawing.

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T3.0 | Housekeeping from the T2 exit: `sheet :title :number :scale :drawn-by` (cad-ref-007 ruling 5); Appendix B depends-on column (ruling 4); two recipe hashes, set and chain (ruling 6); persistent headless worker (one `freecadcmd` kept alive per build session, `build` rounds without process start-up; falls back to per-run); FreeCAD 26.3 conformance run when a binary is installed (`FREECAD_NEXT`), drift reported not fixed | open | cad-asm-000 |
| T3.1 | Parts as units: a design is a set of `.cad` files; `part <file> :as <name>` brings a part's interfaces onto the board (its history is not re-read: the part's recorded facts and interfaces are the unit); `instance ( part -- instance ) :as`; each instance an App::Link to the part's body with a Placement; a `tbd` part instantiates as an empty Link with a placeholder shape of its declared envelope | blocked by T3.0 | |
| T3.2 | Mates and the third ledger: `mate ( interface interface -- )` by kind pairs (journal in bore with fit check, face on face, bolt-circle on bolt-circle by count and pcd, axis on axis); `ground`; the assembly DoF ledger (Grübler–Kutzbach, V&S periodic table) balanced after every mate; the runtime solver (Law 7) places instances from mates, closed-form for the tree case, refusing loops it cannot solve (explicit gap); interference check as a kernel fact | blocked by T3.1 | |
| T3.3 | Rehearsal limits (V&S "Limits on rehearsal", to be ratified): `:or` choice points, ≤ 2 in flight, kernel-call budget reported as used/limit, every explored path in the runbook | blocked by T3.2 | |
| T3.4 | The headstock: spindle housing, two bearing caps (made), a `tbd` spindle with journal interfaces, mated; BOM (`bom` word, instances by part with count); assembly drawing: a group of the assembly with balloons referencing BOM rows | blocked by T3.2 | |
| T3 exit | Headstock assembly placed by mates, DoF ledger balanced, interference none, BOM and balloon drawing byte-stable; conformance run on 26.3 if installed; bounded volume run (assembly of 50 instances) | | |

## Halt conditions

As AGENTS.md rule 10, plus: a mate that cannot be expressed interface-to-interface (would need a raw face); a solver case that would need FreeCAD's Assembly workbench Python joints (Law 7); any `pub` surface raise without a budget reason.

## Rulings

(none yet)
