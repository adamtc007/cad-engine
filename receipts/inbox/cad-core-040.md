## ID
cad-core-040 — T8.6: `between` on two solids is refused (dispatch T8, row T8.6 and ruling 3 on cad-core-039). Commit `ca24205`. Not pushed.

## Done
- **Red observed first:** `crates/cad-vocab/tests/between_two_solids.rs`: `block liner between` (two pads, the two-solid form) was accepted at check (the only problem was the fixture's own pad rehearsal warning); the two-face-set form (`block top-of block sides-of between`) resolved.
- **The refusal:** `pop_args` (check.rs) refuses `between` whose operands are both solids with one new problem, `ProblemKind::BetweenOfSolids`, at the word's span. Both operands are consumed, so it reports once, not as two type mismatches.
- **Gloss and signature:** `between` is now `( a b -- edges )`, "the edges where two sets of faces meet". The `:also-inputs`/`:also-outputs` of the two-solid form are gone.
- **Appendix F** regenerated (one row changed). Appendices G and A2 current; substrate-map and Euler catalogue `--check` green in check-item.
- **Diagnostic:** code **C0096**, error severity, text: ``between` of two solids is not available; name the faces of each (`top-of`, `faces-of` or `face-of`) and take `between` of the two face sets`.
- **Lexicon count:** 79 base words before and after. Appendix F has 198 table rows before and after. `between` is kept, and only its signature and gloss changed.
- **Halts:** none. Conformance on all three corpora (t6 53, toolroom 49, proa 13) 0 differ; no facts file changed.

## Files
- crates/cad-vocab/src/check.rs, src/problem.rs, src/pack/reference.dsl
- crates/cad-vocab/tests/between_two_solids.rs (new, 2 tests)
- public-api/cad-vocab.txt (+1 line: `ProblemKind::BetweenOfSolids`; hand-written function budget unchanged at 82)
- docs/eop/EOP-VS-CAD-DSL-001_…md (Appendix F, regenerated in place)

## Tests
- `between_on_two_solids_is_refused_at_check` and `between_on_two_face_sets_still_resolves`: green.
- check-step green (763 s, run on the final tree before the commit; the cad-engine crate stage took 691 s because the changed `.dsl` reaches every kernel-backed test).
- **check-item passed: total 143 s**, 11 stages, 0 failed (check-all 110 s, conformance 29 s).

## Deviations (with reasons)
1. **Steps 1 and 2 are one commit.** The gate is `&&`-gated on check-step, and a red fixture cannot pass it. The red was observed and is recorded above, as in cad-core-039 Deviation 12.
2. **The refusal sits in `pop_args` and names the word `between`.** Once the also-inputs were removed from the signature, two solids reached the generic type check and raised two `TypeMismatch` (C0006) diagnostics before the reference word ran. The dedicated message needed an intercept there, and `pop_args` already has a special case (`NotAPartWord`). A word-name test in the checker is a small wart; the owner may prefer a signature-level "refused form" feature if a second word needs one.
3. **A first commit attempt failed** on the untracked new test file. Nothing was recorded, and the commit was redone with the file added.
4. **Surface +1.** `BetweenOfSolids` is a field-less variant, chosen to keep the surface to one name, not four.
5. check-step took 763 s, mostly cad-engine's kernel tests; the impact map ran them all.

## Open questions
1. The two solid operands of a mixed form (`<solid> <faces> between`) still get the generic C0006 type mismatch. Say if it should get C0096 too. I left it, since the ruling names the two-solid form only.
2. A tidy of `ProblemKind` (a general "form not available" kind) is available if more removed forms turn up; not done, to keep the surface narrow.

## Saved note: DSL traps (copied word for word from memory file `dsl-word-and-reference-traps.md`, for the owner to rule where it belongs)

```
---
name: dsl-word-and-reference-traps
description: "Traps hit drawing the proa socket (cad-core-039) — W0003 counts labels, no sketch names inside words, same-angle cones ambiguous, two-solid between drops the interface, pressed can't be hand-placed"
metadata:
  node_type: memory
  type: reference
  originSessionId: 829fa94f-f823-42dd-b6b7-f38ce0e34e54
  modified: 2026-11-17T13:39:03.370Z
---

Found while drawing the proa beam socket (cad-core-039, 2026-11-17). Check they still hold before relying on them.

- W0003 (a definition over 7 words) counts `:as` labels and sketch names as words. Factor every turned profile into outline, then profile, then feature, as the pin words do.
- A circle named inside a derived word's sketch can't be referenced in that word (`unknown word hole`). Pattern the pocket instead: `... through pocket polar :count n :about z`.
- Two coaxial cones of one angle in one part are Ambiguous by `face-of`, whether made in one revolve or as revolve plus groove. Pick them with `faces-of largest` and `faces-of X face-of from :nth k off`.
- `A B between` on two solids passes check, but the exposed interface is silently never recorded on the part. This was raised as an open question on cad-core-039.
- A part name in an assembly must not equal a solid's `:as` name in its own file (PartNameInItsFile).
- A `pressed` (fixed) instance can't be hand-placed (C0072). A lone cylinder mate keeps the child's own axial position. So draw such a part where it stands, in the assembly frame.
- Keep scratch test files out of `crates/*/tests` during check-step: they stale the impact map and get linted.

Related: [[commit-own-paths-only]]
```

The two-solid `between` line in that note is now false (refused as C0096).

## Cleanup
Nothing removed: `df -h ~` shows 533 GB free (over the 200 GB line), so `target/` is kept; no databases or worktrees created.

Open questions raised 2 · halt: no · A.12 bumps 0 · Appendix B checks added 0.
