# EOP-DISPATCH-CAD-T8 v0.1 — after the toolroom lathe

Opened 2026-10-30 on the T7 exit (cad-core-031, `667d43b`; rulings `252d918`). T7 standing rulings 1–7 carry (additive only; the brief read, never edited; no T6 or T7 `.cad` edited for a word; the box is working time; one tollgate per Mac). **T8's intent is the owner's to state**; until then T8.0 is housekeeping ruled at the T7 exit and the carried rows wait.

| Row | What | Status |
|---|---|---|
| **T8.0 — the exit's housekeeping** | the nine zero-use words removed (owner, 2026-10-30): `blank`, `fuse`, `cut`, `common`, `up-to`, `axis-through`, `ridges-of`, `fillet-of`, `smallest`, `from`, `view` — pack lines and their code paths, lexicon 88 → 79, Appendix F/G regenerated, Law 8 rows struck; the structure's envelope sheet renumbered **TL-EN-001** rev A (the made file keeps TL-GA-001); the made file's GA rendered into `sheets/` and made the README hero; conformance re-recorded (toolroom only) | **closed 2026-10-30 (cad-core-032, `9970275`)** — nine removed, `smallest`/`from` kept (the board writes them); lexicon 79; TL-EN-001; the made GA the hero; check-item green, both corpora 0 differ |
| **T8.1 — the removed words' remnants** (ruled 2026-10-30 on cad-core-032) | the board/vocab machinery no source can reach — `FeatureKind::Boolean`, `SolidOp`, `NodeFact::Boolean`, the Euler catalogue's `Boolean` kind row (the `BooleanWithBase` *reaction* is live — every pocket or boss into a solid — and stays; corrected on cad-core-033), `RefExpr::Made`, the two-solid `between`, `RefExpr::RidgesOf`/`DressedBy`, `Select::{RidgesOf,DressedBy}`, `polar :about <datum axis>` on a feature — removed, the Euler row struck with "returns with the word", public surface ratcheted down, each item named; blast radius (tests, examples, demos) grepped and counted **before** the box is sized | open |
| Fork–sleeve pin | the fork's cross pin through a slot in the sleeve inside its shaft — a part detail the brief does not give; drawn when the brief v0.4 names it | carried |
| `import` carrying placements | a sheet source that wants a part's variants copies the part's lines (`qsm-gearbox.cad` ← `qsm-cassette.cad`, guarded by a test); `import` should carry placements and mates — a word, ruled before landed | carried |
| Marks placed by the board | a mark is where `:at` puts it; overlapping marks show as they are; the board placing them is a Law 8 row | carried |
| Detail view | sleeves Ø10 × 6 at 1:1 read only just; `detail-view` was dropped at T7 entry — re-propose with a sheet that needs it | carried |
| Neutral position | the brief gives none; the owner's revision record | owner |
| Fusion T5.4 / T5.5 | un-parked at the T7 exit; the Fusion dispatch's rows, run on the owner's session with the add-in live | open |

Owner hand items outstanding: brief v0.4 (the ten-item revision record in cad-core-031); tag v0.3.0 and push; v0.2.0's GIF and forum post if wanted.

## Rulings on cad-core-032 (2026-10-30) — T8.0 closed

Accepted: nine words removed as pack line + op + reader + emitter arm + tests, lexicon 79, the ratchet down with each item named; TL-EN-001; the made GA rendered (9 min 48 s) and the hero; check-item green, both corpora 0 differ. Deviations 1–9 accepted; three carry rulings.
1. **OQ1 / deviation 1: `smallest` and `from` are kept — the board draws them.** The candidate-pick text of an ambiguous face is written in these words and read back as source; a word the board itself writes is not a word nothing draws. My list of eleven was wrong by two; the session's 79 is right. Appendix G's script marks them "written by the board" so the untested list stops carrying them as zero-use (a generated-script edit, T8.1).
2. **OQ2 / deviations 3, 5: the remnants go — T8.1**, its own box, blast radius counted first. A language that has removed a word and a kernel that still rehearses it are two truths; the Euler catalogue row is struck with "returns with the word", as the words do.
3. **OQ3 / deviation 6: page 2 stays revision A.** Content moves, revision moves — per page; my prompt's "pages 1–2 rev B" was wrong.
4. **OQ4: `ga-envelopes.svg` is removed** — a hand-kept picture beside generated sheets is the supplemental document that goes stale (it already has: TL-GA-000); the README points at the generated TL-EN-001 sheets if it pointed there. T8.1.
5. **OQ5: the V&S prose is corrected** (this commit): the Solid-ops and Drawing catalogue rows and the TechDraw_View substrate row name the removal.
6. **Deviation 7 (the box) and 8 (a 30-minute `cargo test` outside the gate):** recorded. The lesson is the prompt's: a removal's blast radius (fixtures, examples, demos) is grepped and counted *before* the box is sized, which T8.1's row now says; and the gate is the gate — nothing beyond it runs (AGENTS rule 3, test economy).

## Rulings on cad-core-033 (2026-10-30) — step 0's count; a false premise corrected; "go" given

The stop was right and cost nothing: no edit, no gate. My row named `BooleanWithBase` as a remnant of the removed words; **it is the kernel's live reaction** — every pocket or boss into an existing solid is a boolean with its base, whatever the word — and it belongs to `pad`, `pocket`, `hole` and the rest, not to `fuse`/`cut`/`common`. Removing it would move ~700 fact lines and the V&S gap rows: a law-level change dressed as housekeeping.
1. **Finding 1: the proposed scope stands.** The reaction stays, `Step::Boolean` stays; only the Euler catalogue's `Boolean` *kind* row goes, struck "returns with the word". The T8.1 row is corrected (this commit).
2. **Finding 2: `ga-envelopes.svg` and `.pdf` are removed** — stale FreeCAD exports of TL-GA-000, superseded by `sheets/ga-*`, referenced by nothing.
3. **Q2: two boxes as planned** (A the board; B the rest). If A overruns, STOP with what is landed and name the rest; a half-removed kind does not build, so A's cut is at a buildable line, not the clock alone.

