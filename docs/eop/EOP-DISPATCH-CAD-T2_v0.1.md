# EOP-DISPATCH-CAD-T2 v0.1 — References and drawings

Parent: EOP-VS-CAD-DSL-001 v0.1 (T2 row; The board, layer 7 Interface and the reference type; Law 10; Validity is tiered). T1 closed 2026-10-19 (EOP-DISPATCH-CAD-T1 §Tranche T1 closed).

## Scoreboard (intent → execution)

| Item | Intent (V&S) | Status | Receipt |
| --- | --- | --- | --- |
| T2.0 | Housekeeping from the T1 exit: labels keep the case written in the source; a sketch that errors still appears in `check`'s sketch list with its state; verify Zed `context_servers` wiring in the Agent panel (drop the `sh -c cd` wrapper if Zed passes a cwd); `build` reports solver DoF beside the ledger's (T1.4 ruling 4) | landed `af79ea1` (4 stepped commits; 251 tests) | cad-t2-000 (accepted 2026-10-19) |
| T2.1 | Named references: the reference type in practice — a feature's faces and edges addressed by semantic name (`top-of block`, `edges-of bore`), resolved against the kernel's element map with Resolved / Ambiguous / Lost surfaced; `fillet` and `chamfer` as words on named edges (the rehearsal features become words); relative placement (`centre-of`, offsets from a named face) | landed `7f43531` (5 stepped commits; 323 tests; dressed housing built, references Resolved against the kernel, Law 10 cases green) | cad-ref-001 (accepted 2026-10-20) |
| T2.2 | Reconcile `unpredicted` vs `settled` in `build` (sandbox found the tool reporting 1 where the receipt says 0); disjoint profiles in one pocket (composed delta k × (2,3,1,3,0,1)); depth terminators `to-depth`, `up-to <face>` so Ambiguous arises from source; a `pattern` word (linear, polar) with the Transform delta | landed `146ed99` (4 stepped commits; 349 tests; joined, blind and patterned housings built, predicted == facts, volumes equal the five-pocket part) | cad-ref-002 (accepted 2026-10-20) |
| T2.3 | Frame model for non-up faces (sketch on any planar face; `to-depth` from any face; `around` for any entry face); datums: `axis-through ( point2 -- axis )`, `plane-at`; footprint of every cut on the board (crossing cuts are gaps, not mismatches); through-ring refused at check, blind ring (groove) predicted; interfaces (layer 7): `expose` declares a journal, bore, shoulder or bolt circle with kind, nominal and tolerance class, resolving to topology inside the part | open | cad-ref-003 |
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

## Rulings on cad-ref-001 (2026-10-20)

All 12 deviations accepted. Sandbox verification: 323 tests green; `build` on the dressed housing through `cad-mcp` gives volume 487186.5705, 5 rounds, `lead-in` settled — but `unpredicted` 1 where the receipt says 0: the meaning of `unpredicted` after the loop settles a feature must be made explicit and the test and tool made to agree (T2.2 step 1). Open questions ruled:

1. **Kernel facts may reach the kernel.** The rule reads: every number reaching the kernel is a token, or a recorded kernel fact carried through the board as a reference and turned into a value only at lowering; the emitter never computes one. `centre-of` stands. V&S law 3 wording amended.
2. **Face splitting** is T2.2: depth terminators (`to-depth <length>`, `up-to <faces>`), so Ambiguous arises from source.
3. **Identity across features by geometric coincidence** is accepted and recorded in the V&S as the confinement: FreeCAD 1.1.4's mapped names do not persist from one feature to the next (probed); the executor asks the kernel for a shape history only once there is a persistent worker (T3.0).
4. **`fillet`/`chamfer` `( edges length -- solid )`** accepted: the tip is board state (Law 11), as it is for `pad` and `pocket`; the edges carry their producer.
5. **A frame model for non-up faces** is T2.3, with interfaces (a shoulder is not up-facing).
6. **Persistent kernel worker** is T3.0 (assembly needs it); earlier only if T2.4's drawings make the re-runs obstructive.

## Rulings on cad-ref-002 (2026-10-20)

All 14 deviations accepted. Correction to the sandbox: the `unpredicted 1` reported against cad-ref-001 was the sandbox's own probe reading `check`'s count, not `build`'s; the session's claim was right and the probe was wrong. The documentation fix stands. Sandbox verification at HEAD: 349 tests; dressed `check` 1 / `build` 0; joined and patterned housings 488538.0605 (equal to the five-pocket part); blind housing 513670.8018 = 576000 − 400π·40 − 64π·60. Open questions ruled:

1. **Ring pockets.** A through pocket by a ring would split the solid: refuse it at `check` with a typed diagnostic (`WouldSplitSolid`), never leave it to the kernel. A blind pocket by a ring is a groove and one solid: predict it (derive the delta) in T2.3.
2. **Footprint of every cut on the board** (T2.3), so a hole patterned across a bore, or a cut crossing another, is a gap rather than a mismatch.
3. **`axis-through ( point2 -- axis )`** and a datum plane word belong to T2.3 with the frame model and interfaces; `polar` about the bore's centre waits for it.
4. **Non-up faces `Unknown`** is acceptable until T2.3's frame model.
5. **Stack value types** gain `Count` (unit `off`, drawing-office "2 off") and `Axis` as operand kinds, named-value only. V&S updated.
6. **Pattern instances** are sets by default (`sides-of` lists every copy's wall); instances become addressable by ordinal only when a word needs one.
