# EOP-DISPATCH-CAD-T3 v0.1 — Assembly

Parent: EOP-VS-CAD-DSL-001 v0.1 (T3 row; The board, layers 7–8; Validity is tiered: "mates reference interfaces, and interfaces reference topology"; Law 7; Planning and rehearsal; DAG requirements). T2 closed 2026-10-21 (EOP-DISPATCH-CAD-T2 §Rulings on cad-ref-007). Import law: `bpmn-lite` may now be considered, by tag only, and only if a ruling says what it is for.

Exit gate (V&S T3 row): a multi-part assembly placed by mates, solved by the runtime (Law 7) and lowered to App::Link instances with placements, tested in Rust; the headstock sub-assembly (spindle housing, bearing caps, a `tbd` spindle) mated at interfaces, with its BOM and an assembly drawing.

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T3.0 | Housekeeping from the T2 exit: `sheet :title :number :scale :drawn-by` (cad-ref-007 ruling 5); Appendix B depends-on column (ruling 4); two recipe hashes, set and chain (ruling 6); persistent headless worker (one `freecadcmd` kept alive per build session, `build` rounds without process start-up; falls back to per-run); FreeCAD 26.3 conformance run when a binary is installed (`FREECAD_NEXT`), drift reported not fixed | closed 2026-10-21 (`cff50e8`; 477 tests + 3 GUI; worker 2.2 s → 0.92 s on the housing drawing; 26.3 not installed) | cad-asm-000 |
| T3.1 | Parts as units: a design is a set of `.cad` files; `part <file> :as <name>` brings a part's interfaces onto the board (its history is not re-read: the part's recorded facts and interfaces are the unit); `instance ( part -- instance ) :as`; each instance an App::Link to the part's body with a Placement; a `tbd` part instantiates as an empty Link with a placeholder shape of its declared envelope | closed 2026-10-21 (`4cb77af`, 509 tests + 3 GUI; headstock parts: 4 instances, cross-document links, volumes read back, DoF 24, no interference, byte-stable) | cad-asm-001 |
| T3.1b | Refactor before mates (ruled 2026-10-21, AGENTS rules 14 and 16): one generic typed table in `cad-board` (≤ 6 operations over a `NodeKind`) replaces the per-layer method families, the layer modules keep types and deltas and stop owning storage; `cad-vocab` split into packs (sketch, feature, reference, datum, interface, drawing, assembly) with a registry that refuses word collisions and `vocabulary` served by pack; plain records re-checked against the rule-14 list; `budgets.txt` to one line per crate; lint census 2026-10-21 (library code): 201 unwrap/expect (183 are `writeln!` on a String in emit.rs), 205 indexing/slicing (board 88, vocab 93), 112 overflow-capable arithmetic (the class the fuzzer found), 36 unrelated shadowings, 16 `as` casts (5 lossy), 0 float comparisons; `unwrap_used`, `expect_used`, `indexing_slicing`, `arithmetic_side_effects`, `cast_possible_truncation`, `cast_sign_loss` denied for library code, `shadow_unrelated` and `as_conversions` warned, `#[cfg(test)]` exempt; fixed down to green (an emit line helper; a bounded `Count` newtype refusing at parse; `get()`/iterators; `TryFrom`); each remaining library `expect` states its invariant; behaviour-preserving: every test unchanged and green, surface counted before and after and expected to fall | open; also carries cad-asm-001 rulings 2, 4 | cad-asm-001b |
| T3.2 | Mates and the third ledger: `mate ( interface interface -- )` by kind pairs (journal in bore with fit check, face on face, bolt-circle on bolt-circle by count and pcd, axis on axis); `ground`; the assembly DoF ledger (Grübler–Kutzbach, V&S periodic table) balanced after every mate; the runtime solver (Law 7) places instances from mates, closed-form for the tree case, refusing loops it cannot solve (explicit gap); interference check as a kernel fact | blocked by T3.1b | |
| T3.3 | Rehearsal limits (V&S "Limits on rehearsal", to be ratified): `:or` choice points, ≤ 2 in flight, kernel-call budget reported as used/limit, every explored path in the runbook | blocked by T3.2 | |
| T3.4 | The headstock: spindle housing, two bearing caps (made), a `tbd` spindle with journal interfaces, mated; BOM (`bom` word, instances by part with count); assembly drawing: a group of the assembly with balloons referencing BOM rows | blocked by T3.2 | |
| T3 exit | Headstock assembly placed by mates, DoF ledger balanced, interference none, BOM and balloon drawing byte-stable; conformance run on 26.3 if installed; bounded volume run (assembly of 50 instances); **surface audit** (AGENTS rule 14): the Board's per-layer method families (`add_x`/`x`/`xs`/`record_x_resolution`/…) reviewed against the DAG requirement of typed nodes, typed edges and first-class queries; if one generic typed table with ≤ 6 operations can carry them, that is the T4 board-core refactor and this is its evidence; every plain record re-checked against the rule-14 list; `budgets.txt` rewritten to one line per crate | | |

## Halt conditions

As AGENTS.md rule 10, plus: a mate that cannot be expressed interface-to-interface (would need a raw face); a solver case that would need FreeCAD's Assembly workbench Python joints (Law 7); any `pub` surface raise without a budget reason.

## Rulings on cad-asm-000 (2026-10-21)

Accepted; T3.0 closed. 477 tests (480 with the GUI three), ratchet green, conformance 0 differ, byte-stable over 8 builds once the tag-width normalisation landed. Deviations 1–11 accepted; writing all 16 template fields blank (3) is right, and the worker as `build`'s default (7) is the intended reading.

1. **OQ1, `sheet :scale`: no.** The scale is the views'; a sheet with no views writes a blank. Ruling 5 on cad-ref-007 is amended to drop `:scale`.
2. **OQ2, other title-block fields: blank now.** `:revision`, `:date` (the source's text, never the clock) and `:material` arrive as optional named values with the BOM at T3.4. A clock date would break byte stability.
3. **OQ3, FreeCAD 1.0.0 is calibration only**, not a supported substrate. Pins exist for 1.1.4 and, when installed, 26.3. The three set-level moves it found are the proof the detector splits correctly.
4. **OQ4, worker lifetime: the MCP server holds one worker across calls**, shared by `build`, `export` and `render`, idle timeout 5 minutes, restarted on any protocol error and reported. T3 exit housekeeping; one-per-call stands until then.
5. **OQ5, 26.3:** Adam installs the RC alongside 1.1.4 (`/Applications/FreeCAD-26.3.app`); `FREECAD_NEXT` names it; the T3 exit runs conformance against it.
6. **Deviation 8, worker stderr is discarded:** capture it per round into the report (`Incomplete` carries it as the per-run path does). T3.1 step 1.
7. **Parts as units (owner's design, standing until Adam rules otherwise):** a `part` brings only the part's recorded facts onto the assembly board, never its history: envelope, volume, interfaces with their resolved geometry in the part's frame. The part is built from its own `.cad` into its own document; the assembly holds App::Links to the part's body. The headstock's bearing caps are made parts, the spindle `tbd`.

## Rulings on cad-asm-001 (2026-10-21)

Accepted; T3.1 closed. 509 tests, GUI three run, ratchet green, conformance 0 differ, four documents byte-stable. The headstock's parts stand as the proving case for T3.2. Deviations 1–17 accepted: part documents in their own directories (1), the envelope not summed (3), quarter-turn exactness (4), the Law 8 gaps named (5), the cache re-probe fix (7) and applying rule 14 from step 4 (9) are all as intended. Note for the owner: the prompt named a HEAD that had been amended away; the session chose the right base and said so. Owner commits are not amended once a prompt has been issued against them.

1. **OQ1, V&S stack types extended** (owner, done): Instance is a stack value; Point3, Rotation and Envelope are named-value only; Part covers made and `tbd`.
2. **OQ2, a `tbd` part with no envelope lowers to no object.** The instance is counted on the board and listed Pending; a broken link is never written on purpose. T3.1b.
3. **OQ3, part documents in directories of their own: accepted.** A part's document is the part built alone, which is the property that matters.
4. **OQ4, rule 14 list:** the geometry records inside a `*Facts` record (`BoundingBox`, `CylinderSite`, `PlaneSite`, `PartInterface`, `InterfaceGeometry`) and the data enum `PartSource` are plain records and join the list. `Envelope` (positive dimensions) and `PartFile` (a relative `.cad` path) carry invariants and go through constructors. T3.1b.
5. **OQ5, the `XLink` `stamp`** is named in the V&S beside `Uid` and the ids (owner, done).
6. **OQ6, sub-assemblies (a part file that names parts) are T3.4**, because the lathe is nested and the headstock will be one of its sub-assemblies; mixed designs (a weldment, a dowel drilled at assembly) are T4 with solid ops.
7. **OQ7, `substrate-map.py` follows `App::Link` and the Part primitives' chains** so the source level guards those rows too. T3 exit with the surface audit.
8. **OQ8, FNV-1a 64 stands** as "which source these facts are of". Content addressing is a DAG requirement and gets a proper hash (`blake3`) when the board core takes it on, not before.
9. **OQ9, interference by bounds is a prediction, and a sound one:** disjoint kernel boxes mean disjoint solids. A pair whose boxes are disjoint is listed "clear by bounds" without asking the kernel; only overlapping boxes go to the kernel. Realised tier, derived from recorded facts, conservative. T3.2.

