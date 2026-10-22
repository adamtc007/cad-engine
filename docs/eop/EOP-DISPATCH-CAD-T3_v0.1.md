# EOP-DISPATCH-CAD-T3 v0.1 — Assembly

Parent: EOP-VS-CAD-DSL-001 v0.1 (T3 row; The board, layers 7–8; Validity is tiered: "mates reference interfaces, and interfaces reference topology"; Law 7; Planning and rehearsal; DAG requirements). T2 closed 2026-10-21 (EOP-DISPATCH-CAD-T2 §Rulings on cad-ref-007). Import law: `bpmn-lite` may now be considered, by tag only, and only if a ruling says what it is for.

Exit gate (V&S T3 row): a multi-part assembly placed by mates, solved by the runtime (Law 7) and lowered to App::Link instances with placements, tested in Rust; the headstock sub-assembly (spindle housing, bearing caps, a `tbd` spindle) mated at interfaces, with its BOM and an assembly drawing.

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T3.0 | Housekeeping from the T2 exit: `sheet :title :number :scale :drawn-by` (cad-ref-007 ruling 5); Appendix B depends-on column (ruling 4); two recipe hashes, set and chain (ruling 6); persistent headless worker (one `freecadcmd` kept alive per build session, `build` rounds without process start-up; falls back to per-run); FreeCAD 26.3 conformance run when a binary is installed (`FREECAD_NEXT`), drift reported not fixed | closed 2026-10-21 (`cff50e8`; 477 tests + 3 GUI; worker 2.2 s → 0.92 s on the housing drawing; 26.3 not installed) | cad-asm-000 |
| T3.1 | Parts as units: a design is a set of `.cad` files; `part <file> :as <name>` brings a part's interfaces onto the board (its history is not re-read: the part's recorded facts and interfaces are the unit); `instance ( part -- instance ) :as`; each instance an App::Link to the part's body with a Placement; a `tbd` part instantiates as an empty Link with a placeholder shape of its declared envelope | closed 2026-10-21 (`4cb77af`, 509 tests + 3 GUI; headstock parts: 4 instances, cross-document links, volumes read back, DoF 24, no interference, byte-stable) | cad-asm-001 |
| T3.1b | Refactor before mates (ruled 2026-10-21, AGENTS rules 14 and 16): one generic typed table in `cad-board` (≤ 6 operations over a `NodeKind`) replaces the per-layer method families, the layer modules keep types and deltas and stop owning storage; `cad-vocab` split into packs (sketch, feature, reference, datum, interface, drawing, assembly) with a registry that refuses word collisions and `vocabulary` served by pack; plain records re-checked against the rule-14 list; `budgets.txt` to one line per crate; lint census 2026-10-21 (library code): 201 unwrap/expect (183 are `writeln!` on a String in emit.rs), 205 indexing/slicing (board 88, vocab 93), 112 overflow-capable arithmetic (the class the fuzzer found), 36 unrelated shadowings, 16 `as` casts (5 lossy), 0 float comparisons; `unwrap_used`, `expect_used`, `indexing_slicing`, `arithmetic_side_effects`, `cast_possible_truncation`, `cast_sign_loss` denied for library code, `shadow_unrelated` and `as_conversions` warned, `#[cfg(test)]` exempt; fixed down to green (an emit line helper; a bounded `Count` newtype refusing at parse; `get()`/iterators; `TryFrom`); each remaining library `expect` states its invariant; behaviour-preserving: every test unchanged and green, surface counted before and after and expected to fall | closed 2026-10-21 (`a9b607c`, 513 tests; Board methods 94 → 48, one typed table; 7 lexicon packs with collision check; rule-7 lints on, library 560 → 0; fuzz 22.7 M inputs 0 panics) | cad-asm-001b |
| T3.2 | Mates and the third ledger: `mate ( interface interface -- )` by kind pairs (journal in bore with fit check, face on face, bolt-circle on bolt-circle by count and pcd, axis on axis); `ground`; the assembly DoF ledger (Grübler–Kutzbach, V&S periodic table) balanced after every mate; the runtime solver (Law 7) places instances from mates, closed-form for the tree case, refusing loops it cannot solve (explicit gap); interference check as a kernel fact | closed 2026-10-21 (`cb948f9`, 541 tests; headstock mated: 4 mates solved closed-form, spindle pending, mobility 18 → 6, no interference, byte-stable) | cad-asm-002 |
| T3.3 | Rehearsal limits (V&S "Limits on rehearsal", to be ratified): `:or` choice points, ≤ 2 in flight, kernel-call budget reported as used/limit, every explored path in the runbook | closed 2026-10-22 (`5e5c279`, 564 tests; `:or` choice points, ≤ 2 in flight, rehearsal by fork with kernel budget, every fork kept; example settles 3 mm over a refuted 5 mm at 4/50) | cad-asm-003 |
| T3.4 | The headstock: spindle housing, two bearing caps (made), a `tbd` spindle with journal interfaces, mated; BOM (`bom` word, instances by part with count); assembly drawing: a group of the assembly with balloons referencing BOM rows | closed 2026-10-22 (`1d89b94`, 589 tests + GUI run; sub-assemblies as units, BOM nested, balloons and spreadsheet table from the document model, headstock drawing and lathe stub byte-stable) | cad-asm-004 |
| T3 exit | Headstock assembly placed by mates, DoF ledger balanced, interference none, BOM and balloon drawing byte-stable; conformance run on 26.3 if installed; bounded volume run (assembly of 50 instances); **surface audit** (AGENTS rule 14): the Board's per-layer method families (`add_x`/`x`/`xs`/`record_x_resolution`/…) reviewed against the DAG requirement of typed nodes, typed edges and first-class queries; if one generic typed table with ≤ 6 operations can carry them, that is the T4 board-core refactor and this is its evidence; every plain record re-checked against the rule-14 list; `budgets.txt` rewritten to one line per crate; cad-asm-003 rulings 1, 2, 4, 5 (per-feature validity in the report; staircase settlement of choice points by dependency; a kernel-call budget on every build; unchanged-body runs answered from the content-addressed cache); cad-asm-001 ruling 7 (substrate-map follows App::Link and Part primitives); cad-asm-004 rulings 3, 5, 6, 7 (balloon tip on a visible edge; backup preference off; nested queries; view-against-sheet check). Split into two sessions: **exit-a** correctness (per-feature validity, staircase settlement, universal budget, content-addressed runs, MCP-held worker, cad-asm-004 rulings) and **exit-b** audit and evidence (surface audit, substrate-map App::Link/Part chains, 26.3 conformance if installed, bounded volume run of 50 instances); V&S "Fuzzing is designed in" (ruled 2026-10-22): the legal-move generator and tier-2 property fuzz in the gate, protocol fuzz of the MCP server | **closed 2026-10-22** (`486f8d5`, 608 tests; exit-a/b/c; generator covers 50 of 50 words; tier 2: 15.4 M ledgers, 1 prefix violation pinned for ruling; protocol fuzz 352 cases; 100 mates solved by the solver at volume) | cad-asm-005, cad-asm-006, cad-asm-007 |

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

## Rulings on cad-asm-001b (2026-10-21)

Accepted; T3.1b closed. A behaviour-preserving refactor that did what it was for: one typed table with six operations, Board's public methods 94 → 48, the per-layer families gone; the lexicon in seven packs with a registry that refuses collisions; the rule-7 lints on and library code at 0 from 560; 513 tests, conformance 0 differ, byte-stable, fuzz clean. Deviations 1–11 accepted, with two notes: the typed six (2) is better than the prompt's untyped six and is the design; the second worktree agent stopping without a report (11) is the silent failure Adam saw in Zed, and a sub-agent's work entering only as a reviewed diff with the gate green is the right handling.

1. **OQ1, `Layer::ALL` gains layers 7 and 8**, the kinds test's numbers are updated by this ruling, and `exposes` and `instance-of` become typed edges. T3.2 step 1.
2. **OQ2, tests may move to accessors when a ruling says so**; "unchanged" protects assertions about behaviour, not field access. `Move`, `SketchDof`, `TitleBlock` and `Oracle` are plain records (fact-shaped, no invariant) and join the rule-14 list. `Envelope` and `PartFile` become opaque: constructors are the only way in; the tests use them. T3.2 step 1.
3. **OQ3, `Frame`, `Rendered` and `Substrate` are kernel report records** and join the list beside `Counts` and `Shape`.
4. **OQ4, `Vocab` is a served record** like `QueryItem` and joins the list. cad-vocab level rather than lower is accepted: the methods it gained are the rule's own.
5. **OQ5, `NodeKind` stays crate-private** until `board-core` is extracted for a second consumer (rule 16); then it is the core's public row tag.

## Rulings on cad-asm-002 (2026-10-21)

Accepted; T3.2 closed. 541 tests; the headstock mated with the runtime solver (Law 7): four mates solved in closed form, the `tbd` spindle pending, mobility 18 → 6, interference by bounds for the clear pairs and kernel-asked for the touching ones, byte-stable; over-constraint, a closed loop and a wrong nominal each refused at check before any document is written. Deviations 1–13 accepted: the `bottom` face (1) is the right proving layout, order-independent canonical placement (4) is better than the prompt asked, the two added joints (2) are correct geometry, and the normaliser fault (10) was found by the test that exists for it.

1. **OQ1, a bolt layout alone is prismatic (5)**, the slide along the holes named; fixed (6) only with its seat face. The prompt's table was wrong; the V&S joints table is the rule. T3.3 step 1.
2. **OQ2, the joints table is in the V&S** (owner, done), before "Planning and rehearsal".
3. **OQ3, a mate on an unresolved interface of a made part is Pending with a query** (Law 12), never silently `mated`. T3.3 step 1.
4. **OQ4, interface names are scoped to the part that exposes them**; an assembly addresses one through its instance (`cap-1 interface seat`). Two parts may both offer `journal`. Rule 11's one namespace is for words, not for node names across design files. T3.3 step 1.
5. **OQ5, a `tbd` part may declare `:fit`** on what it exposes; the fit is then reported, not open. T3.3 step 1.
6. **OQ6, the `bottom` face stands** for the headstock proving case; the lathe's real headstock layout is T4 work.

## Rulings on cad-asm-003 (2026-10-22)

Accepted; T3.3 closed. 564 tests; choice points exist only where the author writes `:or`, settle only by verification against facts, and every fork is kept with its refutation. The two no-halt statements are the V&S "Limits on rehearsal" met. Deviations 1–9 accepted; the budget as an argument (6) is the right answer to the `unsafe` ban, and the fifth commit (9) is correct practice.

1. **OQ1, per-feature validity in the report: yes.** It is a fact read after each recompute (Law 6) and lets a refutation be placed at its step so rehearsal prunes. Conformance re-records. T3 exit.
2. **OQ2, staircase settlement: yes.** A choice point settles once its step and the steps that depend on it (by reference, footprint or carried value, the board's own dependency edges) have verified, not at the part's end; "in flight" counts dependency-live points. A long part may then hold more than two in sequence, never more than two live. T3 exit.
3. **OQ3, choice points on named values: `:nominal` only** (an interface's nominal is a design choice); not on `place :at` (placements come from mates) and not between mates (T4). T3.4.
4. **OQ4, a kernel-call budget on every build**, default 200, always reported as used/limit; rehearsed builds keep 50 by default. The 50-instance exit run states its count. T3 exit.
5. **OQ5, plain builds answer an unchanged body from its earlier run: yes.** It is the content-addressed cache the DAG requirements ask for, keyed by the lowered body's hash; kernel-call counts change and conformance re-records. T3 exit.

## Rulings on cad-asm-004 (2026-10-22)

Accepted; T3.4 closed, and the T3 exit gate's content is met: the headstock is placed by mates with its ledger balanced, no interference, a nested BOM, and a ballooned assembly drawing with a spreadsheet table regenerating byte-stable; the lathe stub nests it as a sub-assembly on a `tbd` bed. 589 tests, GUI run, conformance 0 differ. Deviations 1–19 accepted; the LinkGroup finding (1: a headless-saved document opens in the GUI with everything hidden, an App::Part then draws as nothing) is a substrate fact and is in Appendix A; quoting every cell to escape the Sheet's locale formatting (9) is the right transport.

1. **OQ1, Appendix A prose** corrected (owner, done): balloons and the spreadsheet table are detected and lowered; the DXF writer's limits are a Law 8 gap row.
2. **OQ2, PDF masking is named in "what the same document means"** (owner, done).
3. **OQ3, a balloon's tip lands on a visible edge of the instance in the view**, the one nearest the predicted box centre, so it never points at empty space or at another instance; a sub-assembly the same. Exit-a.
4. **OQ4, the DXF carries views and dimensions only.** Balloons and the table are SVG/PDF; Appendix A says so. No duplication.
5. **OQ5, headless runs set FreeCAD's backup preference off** (a parameter set in the emitted script is configuration, not logic), so no `.FCBak` is written. Exit-a.
6. **OQ6, a parent's queries list a sub-assembly's own `tbd` parts**, nested as `headstock.spindle`. Exit-a.
7. **OQ7, a view is checked against its sheet at check**: predicted extent at scale against the template's drawing space and title block, a warning (the checker's red pencil), never silent. Exit-a.

## Rulings on cad-asm-005 (2026-10-22) — T3 exit-a

Accepted. 597 tests; per-feature validity places a refutation at its step and rehearsal prunes (the two-choice case 3 forks → 2); staircase settlement by the board's own edges; a budget on every build and a content-addressed cache (headstock drawing 10 → 8 kernel calls, lathe stub 12 → 10); the MCP server holds one worker across calls; balloons on visible edges; no `.FCBak`; nested queries; W0001 for a view over the title block. Deviations 1–11 accepted. Deviation 1 is a substrate fact worth its row: a per-run `freecadcmd` writes its parameters into the user's own `user.cfg` on exit, so a preference set in a script leaks into the user's FreeCAD; the engine now runs with its own settings file (`-u`). The session noticed, restored the file at once and said so, which is the behaviour the receipt contract exists for.

1. **OQ1, a cache that outlives a build: later**, with content addressing proper (`blake3`, the DAG requirement) when the board core is extracted; the on-disk key must include the written documents' digests. T4.
2. **OQ2, `depends-on` as real edges: yes**, with the board core; the staircase then sees value dependence. T4.
3. **OQ3, a part view is held against its sheet after the first round** (the body's box is a fact then); W0001 becomes a build-time warning for part drawings too. Exit-b.
4. **OQ4, the headless settings file is pinned under `substrate/`** beside the schema, so runs on another machine read the same preferences; the cache copy is made from it. Exit-b.
5. **OQ5, the budget stays per build.** It is a build's property; the worker is the server's.

## Rulings on cad-asm-006 (2026-10-22) — T3 exit-b

Accepted. 599 tests; the audit is the evidence the T4 decision needed and it is clear: the typed table carried layers 8 and 9 (mates, BOM, balloons, choice points) with no per-layer family returning (16 new Board methods: 10 queries, 4 typed accessors, 1 compound, `bill`/`solve`), 0 of 146 pub structs off the rule-14 list after one fix, and a board-core boundary with the three traits (Schema, Oracle, Order) and the two gaps the core must close (a fact's tier; dependence as edges). The volume run: 51 instances, 24/200 kernel calls, 1,225 of 1,275 pairs clear by bounds, byte-stable; 19.4 M fuzz inputs, 0 panics, 52 codes. Deviation 1 (not taking on the fuzz items added to the row mid-session) is correct under rule 1; the prompt is the ruling's carrier. Deviations 2–8 accepted.

1. **OQ1, `Facts` is on the rule-14 list** by name (owner, done).
2. **OQ2, `system.cfg` is pinned too** (`-s`), so no FreeCAD run writes outside the cache. Exit-c.
3. **OQ3, the GUI renderer runs on the pinned settings as well**, and its settle report gains a read-back that every balloon's bubble is drawn filled, refused and retried like a missing view; byte-stability runs are quiet-machine by rule (the runner says so in its report), because a renderer race under load is the kernel's behaviour, not the board's. Exit-c.
4. **OQ4, the volume run gets a made base plate** (a face and a bolt pattern at each of 50 seats) so the solver places 50 instances by mates; the tbd-base run stays as the Law 12 case. Exit-c.
5. **OQ5, `depends-on` as edges in the core**, as the audit recommends and cad-asm-005 ruling 2 said. T4.

**T4 decision (owner, 2026-10-22):** `board-core` is extracted as the first T4 item, on the audit's boundary, with the three traits; CA's port is the paper walk-through that proves it; the liveness gate (V&S T4 entry gate) runs on the extracted core.

## Rulings on cad-asm-007 (2026-10-22) — T3 exit-c; tranche T3 closed

Accepted; **T3 is closed at `486f8d5`**: 608 tests; the legal-move generator reaches all 50 words; tier-2 properties over 15.4 M ledgers, 3.75 M joints and 117 k solved mates with one violation, pinned; protocol fuzz 352 cases, no panic; 100 of 100 mates solved by the runtime solver at volume, mobility 0, 0 interfering of 1,485 pairs. The renderer race's root cause (the Start page applying a style pack mid-render on a fresh settings file) is a substrate fact and is fixed by the pinned settings. Deviations 1–7 accepted. Finishing headless under instruction and citing the step-1 GUI run was correct.

The generator's and the volume run's findings are the first lessons of Law 14, and they say the board is **over-conservative, not unsound**: (i) past an undecided move the board allows only `sketch` and `pad` (181 of 300 walks stopped early), (ii) a face sketch after an undecided cut is *refused* at check as "may cross" though the kernel could settle it, (iii) the per-feature topology report is super-linear (a 50-seat plate needs an hour). All three are liveness defects and are T4.0, ahead of the liveness gate.

1. **OQ1, GUI-rendered artefacts (SVG/PDF) leave the byte-stability claim by default**; `conformance.sh` compares headless artefacts, and `--gui` adds the rendered ones. The runner keeps a failing run's full error text. The balloon read-back's refuse-and-redraw is investigated in T4.0 with the text in hand.
2. **OQ2, an assembly view is held against its sheet once the design is whole** (end of check, and at build), as part views are: W0001 is the checker's red pencil on a finished sheet. The prefix property is over errors and board state; whole-design warnings are excluded from it and the pinned test turns green on that reading.
3. **OQ3, the MCP server confines paths to the project root**, read and write; a path outside is an error answer. T4.0.
4. **OQ4, unreadable JSON-RPC lines stay with rmcp's transport** (dropped); recorded in `docs/zed-context-server.md`, not ours to re-frame.
5. **OQ5, the topology report's cost is T4.0's first item**: the report becomes incremental per round (full topology for the tip and for referenced elements only; counts for the rest), so a 150-face spindle and a 50-seat plate build in seconds.
6. **OQ6, `legal_moves` covers every layer** through the board core's Schema trait (every word's preconditions on the board, the checker and the verdict one thing; a fillet's phrase supplies its reference). T4.1.
7. **A "may cross" is never a refusal.** It is `NeedsRehearsal`, settled by the kernel; a face sketch after an undecided cut is legal and waits. Past an undecided move, every move whose dependencies (by the board's edges) are determined is legal. T4.0.

T4 opens as EOP-DISPATCH-CAD-T4_v0.1.md.

