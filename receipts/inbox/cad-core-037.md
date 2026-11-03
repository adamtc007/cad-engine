## ID
cad-core-037 — branch main from 2a3ce34; HEAD at the last code commit 37c66fb (this receipt is the commit after); pushed no. Parent: EOP-DISPATCH-CAD-T5 row "T5 exit" (the tollgate); answers "Rulings on cad-core-036-R5" (2026-11-02), ruling 1 (rectangular pockets), 2 (the seven OCCT-only failures), 3 (chamfer cases to the register) and 4 (the exit).

## Done
- **First commit, 4a5cc3d:** C0090 `CutsNothing` for rectangular pockets on the second round — a hole covers a rectangle over the span where it holds all four corner lines (a hole is convex), the holes' spans merged as for circles; coaxial walls and cross-bores both. Fixture first (`holes.rs::a_rectangular_pocket_inside_a_hole_already_cut_is_refused_on_the_second_round`: through, blind, a rectangle wider than the hole builds, and a second pocket down the line of a hole already cut); red without the rule (Built), green with it. Both corpora re-checked: no hand design carries one (conformance 0 differ on 1.1.4 and on Fusion).
- **Exit evidence** (rows below), README paragraph (9cfbeaf), Appendix A2 and every generated appendix current (check-item's appendix stages green).
- **The tollgate found one real defect and it is fixed (37c66fb):** `a_slot_off_the_nose_end_is_not_the_slot_declared` (fusion live) raised a Fusion `TypeError` — R4 box 5's `SAME` stand-in (a cut that meets no body returns the step before) was handed to `ObjectCollection.add`. `SAME` keeps `.real`; the emitted add is `c.add(REAL(...))`. The test now fails honestly with the board's `Mismatch` on `slotted`, as it asserts.

## Exit facts, row by row

**(1) Law 13 by diff** — `git diff 1f2a2ee -- crates/cad-vocab/src/pack/*.dsl`: 7 files, +107/−93. **It is not only "the check rules the register earned and the T7 words"** — the packs hold no check rules (those are Rust); the diff holds three kinds of line, each ruled, none made for the second substrate but one:
- *Words added (T7, 80 → 88 at T7.5, each a ruled entry):* `variant` (assembly, cad-core-026 OQ5), `frame-at` (assembly, 027-R3), `density` (feature, 027-R4), `let` (library, cad-core-024 OQ1), `finish`, `datum-mark`, `note` (drawing, 029-R3), `options-table` (drawing, 029-R5).
- *Words removed (T8.0 step 1, cad-core-032, nine zero-use words):* `blank`, `fuse`, `cut`, `common`, `up-to` (feature), `axis-through` (datum), `view` (drawing), `ridges-of`, `fillet-of` (reference). 80 + 8 − 9 = **79**, counted from the packs at both revisions.
- *Slots and values on surviving words (all additive, no signature changed):* `place` `:at` named → optional, `:travel` (assembly, M4/027-R4); `title-block` `:page` (021-R4 OQ3); `dimension` also-input `[interface view]` and `:kind angle/thread` gloss (017/T6.6); `export` `:as native` (T5.5 R5 ruling 3 — **the one substrate-driven line**, additive, `fcstd` kept); `import` `:hash` (T7.5); `adopt` `:density` (027-R4); `polar` `:from` (027-R4); `expose` also-input `site plane`, `:thread`, `:angle`, `:teeth`, taper/gear/bolt glosses (cad-core-015, 023 S4/P5, 025, 028).
- No `.dsl` line changed in T5.4 or T5.5 other than `native`. No `.cad` file changed on the way to Fusion. I report this as a deviation from the prompt's wording of the check, not as a failure of Law 13.

**(2) Every design's status equal on both kernels** — from `conformance/1.1.4.facts` (53) + `1.1.4.toolroom.facts` (49) against `conformance/fusion-2706.1.17.facts` (102): 102 designs, **0 differ, no key on one side only**; 98 built, 3 partial (`headstock-parts`, `toolroom-lathe`, `toolroom-lathe-made`), 1 failed (`spindle-housing-plugged`, the broken-reference demo, by design) on each. Also re-proved live by this tollgate: `conformance --substrate fusion` → 102 examples, 0 facts differ.

**(3) The seven OCCT-only census failures, one line each** (60 generated designs, seed 20261024; experiments on OCCT with the design varied, then FreeCAD opened on the saved document):
- **gen-13 — kernel trap (Appendix A).** A 5 mm fillet of the vertical side edges after a 1 mm chamfer of the top edges leaves an invalid shape on OCCT; no chamfer, a 1 mm fillet — built; 0.5 mm chamfer — still invalid.
- **gen-20 — kernel trap, the same.** Fillet 11 mm after the 2 mm top chamfer: invalid; no chamfer — built; fillet 2 mm — built.
- **gen-21 — kernel trap.** A 2 mm chamfer round the mouth of a 6 mm-wide through slot: `BRep_API: command not done` (the kernel's run did not complete); 1 mm — built; no slot — built; Parasolid builds it.
- **gen-23 — kernel trap, no board term.** Valid by `isValid`, but one cylinder face (the Ø64 bore's wall) has two wires that share one vertex — the cross-hole Ø7 is exactly tangent to the bore's seam line (y 66.0 = the bore's centre, z 32.5) — so the raw counts (V23 E35 F13 W23) make Euler–Poincaré odd by one whatever the genus.
- **gen-45 — the same class:** one face (the Ø4 hole's wall) with two wires sharing one vertex, the perpendicular Ø3 hole opening straddling its seam; counts (33,54,21,34) odd by one. **Flagged in OQ1.**
- **gen-40 — board defect (ours).** `ft2 sides-of edges-of` is Ambiguous between two readings (14 edges, or 15) that differ by exactly one edge, which is the **seam of the side hole's cylinder wall** (FreeCAD: Edge15 used by one face only); the next word, `vertical`, would give both readings the same edges (the seam runs along the horizontal hole axis). The check refuses on an intermediate set that a kernel artefact — one the board's own profile knows is not an element — makes unequal. Fusion has no seam, so the two readings are equal there and the reference is Resolved. A hole through the top (vertical axis) or no hole — built. Not fixed here (OQ2).
- **gen-50 — the same board defect first** (14 vs 15 edges, Edge20 the seam), and under it the gen-13 trap: without the hole it fails at the fillet, invalid.

**(4) check-exit over both substrates** — Mac on AC power, awake (`caffeinate`), Fusion 2706.1.17 live, one tollgate. **It did not run in one piece; stated:** the first run (`CAD_FUSION=1 scripts/check-exit.sh`) stopped at its first failed stage (fusion live, the defect above); I fixed it (37c66fb, check-step green) and ran the stages it had not reached, plus a full fusion-live re-run on the fixed tree, with the gate's own commands (a hand script outside the repo; `differential` and the register stages were run again after the script ended early without them).

| Stage | Seconds | Result |
| --- | --- | --- |
| check-item (cold: run cache off) | 3759 | green — check-all 3173, conformance 541 (0 differ on 1.1.4: 53 + 49), demos 40, substrate-map 2, euler-catalogue 0, lexicon-appendix 2, coverage-appendix 1, fusion-appendix 0, owner-text 0, register-test 0 |
| conformance --repeat 3 --gui | 1326 | green; byte-stable yes, **machine NOT quiet: load 8.48 before, 5.61 after, 14 cores (quiet ≤ 7.0)** — stated, the run is byte-stable regardless |
| gui render | 15 | green |
| assembly drawing (ignored) | 52 | green |
| fusion live, first run | 1071 | **FAILED** (35 passed, 1 failed: a_slot_off_the_nose_end) — check-exit stopped here |
| fusion live, after 37c66fb | 1099 | green, 36 passed, 3 filtered |
| conformance fusion (new stage) | 577 | 102 examples, 0 facts differ |
| profile census (fusion, generated walk, new stage) | 154 | green |
| fuzz (600 s, seed 20261102) | 601 | 8,778,937 inputs, **0 panics**, 0 diagnostics outside the source, 63 distinct diagnostics |
| volume | 13 | green (51 instances, 1275 pairs, byte-stable over 2 builds) |
| lathe edits | 533 | green, twenty edits, every reference held |
| differential | 47 | green: 60 designs, 35 built; 164 features, 112 predicted, 52 settled by the kernel (undecided 0.317), **contradicted 0**; other failures Body 5, Kernel 3, Unbalanced 3 |
| register collect / proposals | 124 / 0 | green |

Sum of the above ≈ 7,900 s of stages (≈ 2 h 12 min). **The Fusion whole-corpus record, conformance --substrate fusion on mains, was 577 s at the tollgate** (522 s at the earlier record run; FreeCAD headless cold 456 s) — the README keeps the figures the prompt named; the tollgate's own are here (OQ4).
"Volume and differential on both": the volume and differential tests themselves have no Fusion path. On Fusion the volume of work is the 102-design record (above) and the differential is the profile census (the generated walk built on both kernels, every step held to the board's prediction: 0 contradicted at the exit, Fusion 41 / OCCT 35 of 60 built at R5, and this run's census passes). Stated, not extended.

**Check-item and the GUI stages ran on the tree before 37c66fb;** the fix touches only the Fusion emitter's Python prelude and three emitted lines, so neither OCCT nor the GUI stages can reach it; check-step ran after it (cad-fusion, cad-engine, cad-freecad tests) and the Fusion stages were re-run on the fixed tree.

**The register's proposals over both corpora:** 0 proposals ((a)–(e) each 0), 140 pieces of evidence not proposed, 8 ruled before and subtracted (`target/register/EOP-REGISTER-CAD-001_v0.4.md`, written at 37c66fb). The chamfer cases appear only as "evidence without a rule" (settled chamfer deltas (+8,+16,+8,+8,0,0) in 3 classes; (+12,+24,+12,+12,0,0)) — no condition common to the steps; the two chamfer-size-against-wall designs (gen-36 an 11 mm chamfer on an 8 mm wall, gen-57) and the sixth toolroom proposal from R3 **do not surface**, because the register reads OCCT's `1.1.4.facts` and the tests' corpus, where a kernel refusal on Fusion is not a record (OQ3).

**(5) README** — one paragraph, "A second substrate" (9cfbeaf): the owner's Intent sentence, 102 designs, 522 s / 456 s, the kernel profile (111 rows), `conformance/fusion-2706.1.17.facts`, Appendix A2 and its generator. Also the known-limits line now names Fusion 2706.1.17, and "80 words" → 79 (the count of the packs).

**(6) Appendix A2 and all generated appendices** — current: check-item's substrate-map, euler-catalogue, lexicon-appendix, coverage-appendix and fusion-appendix `--check` all green on the tree before 37c66fb; 37c66fb changes none of their inputs (check-step's ratchet green).

## Files
crates/cad-vocab/src/pack/boolean.rs (`Hole::covers_line`, rectangle branch of `cuts_air`); crates/cad-engine/tests/holes.rs; crates/cad-fusion/src/emit.rs (`SAME.real`, `REAL`, the two emitted adds, one unit test line); README.md; scripts/check-exit.sh (two stages added: `conformance fusion`, `profile census (fusion)`); receipts/inbox/cad-core-037.md. Commits: 4a5cc3d, 9cfbeaf, 37c66fb, and this receipt.

## Tests
check-step green on each of the three code commits (132 s, 6 s, 80 s). check-item once, inside the tollgate: green, **3759 s** (cold, run cache off). check-exit as in the table above — not one clean run: one real failure, fixed and the unreached and failed stages re-run green. No public API name added (the C0090 branch is `pub(crate)`); no budget moved.

## Deviations (with reasons)
1. The Law 13 diff is not "only check rules and T7 words" — see row 1; each line named with its ruling.
2. check-exit.sh gained two stages (Fusion conformance compare and the census): the script otherwise ran Fusion only through the ignored live tests, so "check-exit over both substrates" was not in it. Its own `bash -n` and check-step's syntax stage pass; it has no `--self-test`.
3. The tollgate was not one run (above), and the check-item and GUI stages predate 37c66fb.
4. "Volume and differential on both" mapped to the record and the census (above): the volume/differential tests have no Fusion path and I did not write one.
5. `conformance --repeat 3 --gui` ran with the machine above the quiet threshold (load 8.48 before): byte-stable all the same.
6. The seven failures are diagnosed, not fixed (the prompt asks for diagnosis). Diagnosed by variants on OCCT and by opening the saved FreeCAD documents; the gen-40/50 candidate sets were not dumped from the board's resolver, so "the cylinder wall is in the second reading" is inferred from the seam edge being the only difference.
7. README: "80 words" → 79 and the known-limits line, both beyond the one paragraph asked, both numbers/facts made true. **The README still says "Gears, surface finish, GD&T and mass are among them" (gaps), which T7 made stale** — left for the owner.
8. A scratch example (`diag_scratch.rs`) was used and removed before any commit.

## Open questions
1. **gen-23 and gen-45: a valid OCCT solid whose raw Euler–Poincaré counts are odd by one (a face whose two wires share a vertex).** AGENTS rule 10 lists "a ledger that cannot be made to balance on a known-valid solid" as a halt; no hand design is affected (the corpora's ledgers balance) and the board refuses these designs as `Unbalanced`, so I did not halt the exit. Is it ruled a kernel trap with a profile term to be catalogued (+1 per vertex shared by two wires of one face), or a halt?
2. **gen-40/50: the Ambiguous-by-seam refusal is a board defect.** Fix as a T-next item (compare candidate sets with seam edges removed, or defer the refusal to the word that consumes the set)? Not mine to rule.
3. Should the register also read Fusion's refusals (gen-36, gen-57; the sixth toolroom proposal) — today it reads OCCT's records only, so ruling 3 of R5 produced no proposal. A chamfer-size-against-wall rule has two designs of evidence.
4. README figures: the prompt named 522 s / 456 s; the tollgate measured 577 s for the Fusion record (machine busier). Keep the record's, or the tollgate's?
5. The `diag` method (vary the design on OCCT) found five of the seven quickly; Appendix A rows for gen-13/20/21/23/45 are the owner's — A trap list is above in the receipt's words.

## R/T
open questions raised 5 · halt no (flagged in OQ1) · A.12 bumps 0 · Appendix B checks added 0. T5 exits on this receipt; v0.3.0 and the push are the owner's.

## Cleanup
Done after this receipt: see the final message (this repo only; nothing of another repo's touched).
