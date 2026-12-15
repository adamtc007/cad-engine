# EOP-DISPATCH-CAD-T8 v0.1 — after the toolroom lathe

Opened 2026-10-30 on the T7 exit (cad-core-031, `667d43b`; rulings `252d918`). T7 standing rulings 1–7 carry (additive only; the brief read, never edited; no T6 or T7 `.cad` edited for a word; the box is working time; one tollgate per Mac). **T8's intent is the owner's to state**; until then T8.0 is housekeeping ruled at the T7 exit and the carried rows wait.

| Row | What | Status |
|---|---|---|
| **T8.0 — the exit's housekeeping** | the nine zero-use words removed (owner, 2026-10-30): `blank`, `fuse`, `cut`, `common`, `up-to`, `axis-through`, `ridges-of`, `fillet-of`, `smallest`, `from`, `view` — pack lines and their code paths, lexicon 88 → 79, Appendix F/G regenerated, Law 8 rows struck; the structure's envelope sheet renumbered **TL-EN-001** rev A (the made file keeps TL-GA-001); the made file's GA rendered into `sheets/` and made the README hero; conformance re-recorded (toolroom only) | **closed 2026-10-30 (cad-core-032, `9970275`)** — nine removed, `smallest`/`from` kept (the board writes them); lexicon 79; TL-EN-001; the made GA the hero; check-item green, both corpora 0 differ |
| **T8.1 — the removed words' remnants** (ruled 2026-10-30 on cad-core-032) | the board/vocab machinery no source can reach — `FeatureKind::Boolean`, `SolidOp`, `NodeFact::Boolean`, the Euler catalogue's `Boolean` kind row (the `BooleanWithBase` *reaction* is live — every pocket or boss into a solid — and stays; corrected on cad-core-033), `RefExpr::Made`, the two-solid `between`, `RefExpr::RidgesOf`/`DressedBy`, `Select::{RidgesOf,DressedBy}`, `polar :about <datum axis>` on a feature — removed, the Euler row struck with "returns with the word", public surface ratcheted down, each item named; blast radius (tests, examples, demos) grepped and counted **before** the box is sized | **closed 2026-10-30 (cad-core-033-R1, `9259eee`)** — boolean board machinery and `polar :about <axis>` gone, Euler kind row with the kind, two gap rows struck; ratchet down with each item named; check-item green, both corpora 0 differ |
| **T8.2 — kernel-direct probe (OCCT in-process)** — owner's intent 2026-10-31, V&S "Direction: a kernel-direct substrate" | **after the T5 exit:** the plate built from the lowered model through `opencascade` 0.3.0 (vendored OCCT 7.8.1), facts beside the FreeCAD-built plate's; HLRBRep bridged for one projected view; the sketch solver gap named with a measured binding attempt (planegcs via cxx); the receipt is the go/no-go on a third substrate | candidate |
| **T8.3 — the game, not the language** (sandbox finding 2026-10-31, owner: "fine for now") | the lathe was draughted by an AI writing `.cad` in an editor with the checker as referee at build; the loop's "Sage plans → REPL validates → runtime executes" has no evidence yet. Trial: the plate, then a housing, draughted purely through `cad-mcp`, move by move, no editor — what `legal_moves` must become for a planner, and a move-shaped REPL (board + candidate move → legal? → applied → new board) beside the file-shaped tools | candidate |
| **T8.4 — the proa's fold joint, drawn** (owner, 2026-11-17: "do that"; T8's intent, below) | `EOP-VS-PROA-001` 4.1–4.2: two interleaved knuckles, a hinge pin and a lock pin, stainless, as a sub-assembly in `examples/proa/`; two states (both pins in: no freedom; lock pin out: one turn of 180°, the halves closing flat, swept clear); from one source on FreeCAD and on Fusion; derived words only, each returned for ruling; sizes provisional and the sandbox's (pins Ø25, 110 apart; five leaves of 20; beam half 160 × 200 at the joint), each written once as a `let` | **closed 2026-11-17 (cad-core-038, cad-core-038-R1, `4a722c3`)** — drawn in derived words, two states, one source on FreeCAD and Fusion, every status equal |
| **T8.5 — the proa's beam socket, drawn** (owner, 2026-11-17: "beam socket") | `EOP-VS-PROA-001` 4.2: a round tapered seat, its polyurethane liner, the beam end's plug and a clamp, as a sub-assembly in `examples/proa/`; two states (seated: the plug does not lift; lifted: it turns about the vertical axis through at least 90°, swept clear); the fold joint's hinge pin made withdrawable (owner, the same day: "held so it can be withdrawn"); one source on both kernels, recorded in the proa corpus; derived words only; sizes provisional and the sandbox's | **closed 2026-11-17 (cad-core-039, `f0c252e`)** — seated and lifted, the hinge pin withdrawable, 13 proa designs on both kernels, every status equal |
| Arithmetic on named values (owner, 2026-11-17: "ok"; cad-core-038 deviation 11) | a `let` cannot follow from another, so a ruling on one size moves several hand-written lines; a named value written as a sum, difference, product or ratio of others, units checked (a length added to an angle is refused), evaluated at check; no loops, no conditionals | candidate |
| **T8.6 — `between` on two solids is refused** (cad-core-039 OQ2; owner, 2026-11-17: "yes") | accepted at check, built, and the interface silently missing from the part; a remnant of T8.1; refused at check with a diagnostic, fixture first; the gloss corrected | **closed 2026-11-17 (cad-core-040, `ca24205`)** — C0096 at check |
| **T8.7 — the proa's platform, in envelopes** (owner, 2026-11-17: "carry on") | `EOP-VS-PROA-001` 2, 4, 4.1, 4.2: the hull body, its two pods and the ama as envelopes; the two beams from the drawn fold joints and sockets; the two wire stays as fixed lengths; the two saddle pads as blocks. Three states: sailing, folding, folded. What is measured: 5.0 m sailing; 2.55 m folded; the ama under the pod on its pads; the elbows clear of each other at 3.7 m; nothing clashing through the fold; the stays' length; whether the ama can swing fore and aft when sailing. It replaces the sandbox's hand sums. Sizes not in the brief are provisional and the sandbox's | **closed 2026-11-17 (cad-core-041, `519076a`)** — three states built on both kernels, nothing clashing; sailing width 26 short; the loop not solved by the board |
| **T8.8 — the board reasons through the fold** (cad-core-041 OQ6; owner, 2026-11-17: "yes") | **entry first:** what stops the board closing the loop of hull, beams and ama and moving it — the placeholders, the tree solver, or both — measured on a small four-bar of drawn parts and on one with placeholder links; the smallest change proposed, with its form in the source; nothing built until ruled. Then the change, with the platform as its proof, re-run at the brief's v0.19 figures | **entry closed 2026-11-17 (cad-core-042)**; re-scoped 2026-12-02 as **the conceptual level**: nodes as boxes, `connect` between them, alternatives inside a node, a state kept apart from an alternative, and where a connection stands on each box (the owner's rulings of that day) — entry closed 2026-12-02 (cad-core-046); **first slice closed 2026-12-02 (cad-core-047, `b9675f6`)** — `connect`, `prefer`, `choose`; the conceptual brief checked in 4 ms, nothing built. named connections and boxes placed from the brief alone **closed 2026-12-02 (cad-core-048, `6c154de`)**. a design that folds, two alternatives side by side **closed 2026-12-02 (cad-core-049, `bae2ddf`)**. the brief as a file, checked by one command **closed 2026-12-02 (cad-core-050, `cad4f84`)**. Next: the app — a drawing of the boxes **closed 2026-12-02 (cad-core-051, `7b4d968`)**, then the engine reachable from a conversation and the agent's standing instructions |
| **T8.9 — a travel that opens a loop is a failure** (cad-core-042, question 1; a Law 8 defect) | a travel on a part inside a closed loop moves its subtree and leaves the rest, the loop's pin 129 mm apart, and the build passes; the loop's mates are verified at each end of every travel and at each station read, and an open loop is reported with its gap; fixture first | **closed 2026-12-02 (cad-core-043, cad-core-043-R1, `8e6e8bd`)** — an open joint at a travel's end fails the build; an engagement is left to rest |
| **T8.10 — the brief's first words** (V&S Q13; owner, 2026-12-02: "yes") | **entry first:** the form in which a brief states a limit and a requirement so the board checks it itself, drawn from the eight findings under Q13 and the surface question noted there (words or declarations); the proof is the proa's limits (sailing width, folded width, the ama on its pads, the fold swept clear), which `proa_platform.rs` checks today by hand-written test, said in the source and checked by the board; nothing built until ruled | **entry closed 2026-12-02 (cad-core-044)**; **first slice closed 2026-12-02 (cad-core-045, cad-core-045-R2, `91b3222`)** — `brief`, `define`, `limit`; the proa's limits checked by the board on both kernels. `connect`, `require`, `choose`, `prefer` follow the conceptual-level entry |
| The loop's own mobility (cad-core-042, option 2) | the board counting a closed loop's freedoms at the placed position; serves mechanisms, not the thrust | deferred 2026-12-02 |
| Closing a loop from a given driver (cad-core-042, option 3) | given one angle, the board finds the rest; lifts the ruling of 2026-10-24 on cad-core-005 ("a closed loop is not solved"), which is the owner's to lift; needs a ruled form for what is held | candidate, after T8.8 |
| `place` with a turn about any axis (cad-core-041 OQ7) | a stay's fall had to be drawn into the part because `place` turns about one axis | carried |
| Two cones of one angle on one axis read Ambiguous (cad-core-039 OQ3) | a sleeve's inside and outside cones cannot be told apart by `face-of`; the same family as the seam row below | carried |
| A tightened thread said as `pressed` (cad-core-039 OQ1) | the freedom is right and the word reads wrongly; a word that says tightened, derived if it can be | carried |
| Ledger term: two wires of one face sharing a vertex (cad-core-037 OQ1) | a hole tangent to a seam leaves a valid OCCT solid the Euler ledger calls unbalanced (gen-23, gen-45); the term measured, catalogued in Appendix B with its condition, fixture first | carried |
| A seam in a reference reading (cad-core-037 OQ2) | `sides-of edges-of` is Ambiguous between readings that differ only by a seam edge (gen-40, gen-50); the seam is not an element, so no reading contains it; fixture first | carried |
| The register reads every kernel (cad-core-037 OQ3) | today it reads OCCT's facts only; a proposal names the kernel it was seen on | carried |
| Fork–sleeve pin | the fork's cross pin through a slot in the sleeve inside its shaft — a part detail the brief does not give; drawn when the brief v0.4 names it | carried |
| `import` carrying placements | a sheet source that wants a part's variants copies the part's lines (`qsm-gearbox.cad` ← `qsm-cassette.cad`, guarded by a test); `import` should carry placements and mates — a word, ruled before landed | carried |
| Marks placed by the board | a mark is where `:at` puts it; overlapping marks show as they are; the board placing them is a Law 8 row | carried |
| Detail view | sleeves Ø10 × 6 at 1:1 read only just; `detail-view` was dropped at T7 entry — re-propose with a sheet that needs it | carried |
| Neutral position | the brief gives none; the owner's revision record | owner |
| Fusion T5.4 / T5.5 | un-parked at the T7 exit; the Fusion dispatch's rows, run on the owner's session with the add-in live | **in progress** — the T5 dispatch un-parked 2026-10-31; cad-core-034 |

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

## Rulings on cad-core-033-R1 (2026-10-30) — T8.1 closed

Accepted whole: box A (the boolean's board machinery, the Euler kind row leaving with the kind, the two hand gap rows struck "returns with the word", `BooleanWithBase` and `Step::Boolean` kept), box B (`polar :about <axis>` unreachable and gone, `smallest`/`from` marked "written by the board", the two stale exports removed); both boxes fit; check-item green, both corpora 0 differ, nothing re-recorded. Deviation 2 (no red test for unreachable paths — the compiler and the 0-differ conformance are the proof) is the right reading: a red test for a path no source reaches would be a test of nothing.
1. **OQ1: the remaining kinds stay — the removal stops here.** `DatumKind::Axis`, `DatumShape::Line`, `Ty::Axis`, `EdgeKind::BaseOf`/`ToolOf`, `Origin::Dressed` are the substrate's taxonomy (what a kernel has: a datum line, a base, a tool, a dressed face), not words; a kind the kernel has is not a word nothing draws, and the next word that names one builds on it. No T8.2 for remnants.
2. **OQ2: the substrate rows naming `Part::Cut` and kin stay** — they describe FreeCAD's objects, not our words; the catalogue rows that named our words were corrected on cad-core-032.
3. **T8.1 closed. T8's intent is the owner's;** the carried rows wait on it. Fusion T5.4/T5.5 is un-parked and runs on the owner's Fusion session when he opens one.

## Owner's intent for T8 (2026-11-17)

**"The proa's folding beam taken from its brief to drawn parts through the three levels, on two kernels"** (stated "as written"). The levels, the brief's validity rule and the worked example are V&S v0.2, "Design intent: three levels, two translations". Items are not yet opened: the brief's words (Q13) and the first draughting pack (Q14) are ruled at entry. T8.2 and T8.3 stay candidates; the T5 exit (cad-core-037) is ruled first.

## Entry sheet, in draft (2026-11-17) — what the proa's fold joint asks of the lexicon

From `EOP-VS-PROA-001` 4.2. The first three rows are opened as T8.4; the rest are ruled at entry.

| What the design needs said | Today | Asks for |
|---|---|---|
| A knuckle with two vertical pins; pins; a round tapered seat and its liner | Sayable in base words: pads, pockets, a turned profile with `taper`, `expose` of bores, journals and tapers, `mate` | Derived words only, in a pack for machined fittings: no base word |
| A taper that is not round | Not needed: the owner ruled a diagonal stay (2026-11-17), so the taper is round | Nothing |
| Both pins in is rigid, one pin out is a hinge; the fold swept for interference; the socket lifted or seated | Mobility, travel and swept interference exist; `variant` holds the states | Nothing, if the states are variants |
| Sailing, the ama must not swing fore and aft (two beams turning at both ends are a parallelogram) | The mobility report would show the freedom | A requirement word (V&S Q13) so that the freedom is a failure and not only a figure |
| The beam halves, the pods, the hulls: laminate over foam | Not sayable: shell and loft are named gaps | The laminate pack (V&S Q14); not needed for the joint itself |

## Rulings on cad-core-038 (2026-11-17) — T8.4 steps 1–3 closed

Accepted. The fold joint is drawn from the brief in `examples/proa/`: two knuckles, two pins, two states; sailing holds the turn at 0, folding has one turn of 0–180° swept clear, and the fixture fails when the joint is turned the wrong way. No base word, no pack change. check-item green.

1. **The eleven derived words are accepted** as the proa's fittings library (`examples/proa/fittings.cad`); they are not promoted to `shop.cad`.
2. **Deviation 3 — accepted, and the V&S worked example corrected by it:** the board reads joints pair by pair, so the hinge is the knuckles' own axis on axis with leaf on leaf, and the pins are verified loops. "A journal in a bore twice as a hinge" was my sentence and is not what the board reads (read from the rule and `solve.rs`; that form was not built).
3. **Deviations 4–6 — accepted:** the lock said as a pattern of two holes; sailing's one remaining freedom is the lock pin's own spin, which moves neither half; "lock pin out" is its absence from the folding variant.
4. **Deviation 7 — accepted:** a red fixture is committed ignored with its reason, red observed, and the ignore lifted by the step that makes it green.
5. **Deviation 8 and the five Q13 findings — taken into V&S Q13 as evidence, not as words:** a requirement must name the two bodies and the state; a turn needs its axis and range; a distance at a travel end is a target; a sweep needs stations between the ends; "by one person afloat" stays not testable.
6. **OQ1 — `--record --corpus <one>` first, then (a)–(c).** Re-recording two closed corpora to add a third is work the change does not touch.
7. **OQ2 — Fusion through the corpus,** not a one-off build.
8. **OQ4 — the lock pin stays across the beam, as drawn:** the hinge on one side and the lock on the other is the intent.
9. **OQ5 — accepted as a limit, named here:** one derived word cannot raise two features at one level. Not a base word now; it is ruled again if a second fitting meets it.
10. **OQ6 — "a interference fit": fixed when that file is next touched.**
11. **OQ3 is the owner's:** whether "a hinge pin that stays" means pressed into the hull knuckle.
12. **Noted for the brief:** the joint is 16.45 kg at the sandbox's provisional sizes, so two are about 33 kg.

## Rulings on cad-core-038-R1 (2026-11-17) — T8.4 closed

Accepted. The proa is the third corpus: 7 designs recorded on FreeCAD 1.1.4 and on Fusion 2706.1.17 from one source, every status equal (`fold-joint` partial on both, because its beam halves are `tbd`, as intended); the t6 and toolroom records untouched; 109 designs shared.

1. **Deviations 1, 3, 4 — accepted.** 2. **Deviation 2 — accepted:** `fusion_corpus_replaced` is public because the example binary reaches only `api`; budget 62 → 63 with its reason.
3. **OQ1 — left as it is:** a Fusion compare with `--corpus` reads the whole file's baseline and works; it is changed when it gives a wrong answer, not before. **OQ2 — unchanged.**

## Rulings on cad-core-039 (2026-11-17) — T8.5 closed

Accepted. The beam socket is drawn in derived words with no base word: seated, the plug neither lifts nor moves sideways and only its turn about the axis remains, which the brief gives to the crossed stays; lifted, it stands 10 higher and turns 0–90° swept clear. The hinge pin is a sliding fit, held by its head and a clip, and can be withdrawn. The proa corpus is 13 designs on both kernels, every status equal; t6 and toolroom untouched; check-item green.

1. **Deviations 1–16 — accepted.** The bolt drawn where it stands, the liner fixed by the taper-and-face row, the parts renamed in the assembly, and step 4's red observed inside its one commit are all as the prompt allowed.
2. **OQ1 — a word that says "tightened" is wanted** (the owner's rule on names: what, never how): carried row; derived if the library can say it, a pack word only if it cannot.
3. **OQ2 — a defect, and next:** a move accepted at check that silently records nothing breaks Law 8. Refused at check, fixture first; the gloss corrected with it.
4. **OQ3 — carried,** with the seam row: both are a reference reading that cannot tell two faces apart.
5. **OQ4 — not drawn yet:** the bolt's captivity and the pin's clip are drawn when the brief sizes them.
6. **OQ5 — the fixed reading stands for a bonded liner;** a word for a bond comes with the laminate pack (V&S Q14).
7. **Evidence, not rulings.** (a) Thirty-seven definitions for two fittings: the seven-word limit, counting labels, breaks a draughtsman's action into shape-named pieces; taken to V&S Q14. (b) A size rounded to 39.8939 to stop a 0.25 mm³ overlap that only rounding made: the arithmetic row's case. (c) Three more statements only a test could check: taken to V&S Q13.
8. **For the brief:** the socket is 15.94 kg and the fold joint 16.45 kg at the sandbox's provisional sizes, so four sockets and two joints are about 97 kg.

## Rulings on cad-core-040 (2026-11-17) — T8.6 closed

Accepted. `between` of two solids is refused at check (C0096, at the word's span, saying what to write instead); its signature and gloss say only the two-face-set form; 79 words before and after; no facts file changed; check-item green.

1. **One commit — accepted:** red observed, the fixture landed with the refusal.
2. **The refusal tests for the word by name — accepted:** it is the refusal of a removed form, and replaces two generic mismatches with one that says what to do.
3. **A solid with a face set still gets the generic mismatch — left:** a type mismatch is the right diagnosis there.
4. **The session's saved note is ruled into this dispatch** (below), less the entry this item made false. A note a later session relies on is kept in the repository, in a receipt or here, not in a session's own store.

## Notes for sessions writing derived words

Found by use (cad-core-038, cad-core-039). Check each still holds before relying on it; the first three are carried rows above and go when their row closes.

- The seven-word limit (W0003) counts `:as` labels and sketch names. Factor a turned profile into outline, then profile, then feature.
- A circle named inside a word's sketch cannot be referred to in that word. Pattern the pocket instead (`… through pocket polar :count n :about z`).
- Two cones of one angle on one axis read Ambiguous by `face-of`. Pick them by size or by place (`faces-of largest`; `… from :nth k off`).
- A part's name in an assembly must differ from a solid's `:as` name in that part's own file.
- A pressed instance cannot also be placed by hand; draw such a part where it stands.
- Keep scratch tests out of `crates/*/tests` while the gate runs.
- A mate between two grounded instances is refused (C0069), pending or not. Behind a `tbd` part, ground the envelope to stop the tree's walk, and order the instances so each group's root is reached first (cad-core-041).
- A hand placement on a mate must agree to 1e-6 mm (C0086): compute it, to about ten decimals.
- A pad whose end face is flush with another's merges with it; keep it off. A solid cannot be named `pad`.
- A station through a motion: copy the design, rewrite that state's `let`s, keep only that variant, build (`proa_platform.rs`, `build_station`).

## Rulings on cad-core-041 (2026-11-17) — T8.7 closed

Accepted. The platform is one assembly in three states, built on FreeCAD and on Fusion with nothing clashing and every status equal; 18 proa designs; check-item green. The item did what it was for: it found that the sandbox's sums were 26 mm out and that two of its heights do not fit the drawn fittings.

1. **What was measured by the engine and what was not.** The widths, the ama on its pads, the elbows' gap and the clashes at each station are read from built geometry. The positions those builds stand at, and the answer to "can the ama swing", are the test's own arithmetic: the beam halves are placeholders, every mate through one is pending, and the board neither closes the loop nor moves the linkage. Stated so the receipt is not read as more than it is. **OQ6 is carried as the row that would change this.**
2. **OQ1 (26 short), OQ2 (one half steps 200), OQ3 (the pod 50 deep at the seats), OQ5 (the elbow goes 5.8 over centre) are the owner's,** as design questions for the brief.
3. **OQ4 — the knuckles are named for what they are, not where they sit:** `knuckle-outer` (three leaves) and `knuckle-inner` (two), renamed when the joint is next touched.
4. **OQ7 — carried.** **OQ8 — taken into the V&S's Fusion findings.**
5. **Deviations — accepted:** the seated bolt said as run down its thread where a pressed one cannot be placed (it joins the "tightened" row); the halves grounded; beam b's joint the other way round; the stay drawn with its fall; `shared_facts.rs` gaining an exact list of eight rows where Fusion's box of a turned part is looser, volumes equal, no tolerance widened.
6. **Reading beyond the list — accepted this once:** the item needed the solver's behaviour. The notes it earned are in the notes section, so the next session does not pay again.

## Rulings on cad-core-042 (2026-11-17) — T8.8 entry closed

Accepted. The obstacle is both, and it was measured on a four-bar, not argued: a placeholder's interface has no place, so nothing is placed through it; and with every bar drawn the board still counts the tree (3 freedoms where there is 1), does not find the rest from one angle, and lets a travel open the loop without saying so.

1. **The travel defect is its own item and goes first (T8.9).** A build that passes with a loop 129 mm open breaks Law 8. Ruled form: the loop's mates are verified at each end of a travel and at each station the sweep reads; an open loop is a failure that states the gap. It is not refused at check, because whether it opens is the positions' to say.
2. **T8.8 is options 1 and 2:** placeholders that say where their interfaces stand, and the loop's own mobility read at the placed position. Option 3 is a candidate row and waits on the owner lifting the 2026-10-24 ruling.
3. **The source form is ruled, additive, no signature changed:** (a) a placeholder's envelope gives its interfaces their places; (b) the six face words read a placeholder's envelope faces; (c) `expose` gains `:centre x y`, a place on that face; (d) when a made part replaces a located placeholder, its interfaces are checked against the places the placeholder stated, and a difference is reported. Law 12's text is amended by the item that lands it.
4. **On the mobility count:** at a position where the loop is at dead centre the count is not a plain number; the board says so and does not report an extra freedom. The proa's elbow passes within 6 mm of one.
5. **The ignored four-bar fixture stays** and turns red as each behaviour changes; the item that changes it rewrites its expectation.

## The order, re-ruled (2026-12-02)

The owner restated the thrust: "the main thrust of this is to move the design up a level"; a V&S is built for the product "the same way we use a V&S for the workflow for developing these applications"; what makes it different from high-level CAD drawing is that "it moves further up the value chain, to leverage AI to assist the design", with the brief as "the overarching bible".

Against that, the last three items were driven by findings. The order from here: **T8.9** (a build that passes when wrong; small), **T8.10** the brief's first words, **T8.8** located placeholders, then a design refined through the system and not through conversation (T8.3's trial, on the proa). The loop's mobility and loop closure are deferred: they serve mechanisms, not the thrust.

## Rulings on cad-core-043 (2026-12-02) — T8.9 halted correctly; re-ruled

The halt was right: as I ruled it, the check failed the toolroom's `qsm-cassette.cad` and `dog_row`. The fixture is in (`1cee7d6`); slice 2 is in `stash@{0}`.

1. **My ruling was too broad, and is corrected by this measurement.** "The loop's mates are verified at each end of every travel" took every loop mate for a joint. A dog mate is not: it states which wheel is engaged at rest, and the selector's travel exists to leave it. **Corrected: a joint is verified at a travel's ends; an engagement is verified at rest and, at the ends, what it engages is reported, as today.** The test is the mate's own kind (`mate.dog()`), not a name or a design.
2. **OQ2 — an end found open is not built.** The failure is the answer; its interference would be noise.
3. **OQ3 — no ruling needed** once engagements are left to rest.
4. **No C-code — accepted:** this is a build failure, not a refusal at check. **`profile_census.rs` — accepted:** one match arm the new variant requires.
5. **The session's note on dog mates goes into the receipt of the resumed item,** not a private store (ruling 4 on cad-core-040).

## Rulings on cad-core-043-R1 (2026-12-02) — T8.9 closed

Accepted. A travel that leaves a joint open at either end fails the build (`LoopOpen`, naming the mate, the instance, the end and the gap); a dog mate is verified at rest and reported at the ends; no design or mate is named in the filter. No corpus design fails, no facts file changed, check-item green. The check costs 1.31 ms over the toolroom's 68 travel ends and no kernel calls.

1. **Deviation — accepted:** `mate.dog()` lives in `cad-board/src/mate.rs`; my prompt named the wrong file, and cad-board is unchanged.
2. **The dog-mate note is in the receipt and nowhere else — as ruled.**
3. **Noted, not ruled:** a step that touches cad-engine's source runs the whole crate's tests (634 s here). It is the gate working as written; it is raised if it starts to cost sessions.

## Rulings on cad-core-044 (2026-12-02) — T8.10 entry closed; the form ruled

The entry is accepted: what today's facts can answer, the two surfaces side by side, and the split. The form it proposed is not the form ruled; the owner ruled the form.

**The owner's rulings (2026-12-02).**
1. **The verb names what the statement does in the brief,** not what the board checks: `define`, `limit`, `require`, `choose`, `prefer`. These are the V&S's kinds of statement. The entry's `fixed`, `turns`, `clear`, `bears`, `target` are not verbs; what they checked becomes a condition on a noun, each arriving with a design that needs it.
2. **Nouns are paths, the product then its parts, and may be long:** `proa.external-envelope.width`, not `overall.width`.
3. **The state is given by `:when`,** on trial to see whether it flows.
4. **The shape is verb, subject, then named values:** `limit proa.external-envelope.width :at-most 2550 mm :when folded`. The subject follows the verb as a word's name operand does (ruled 2026-10-19), so no law changes.
5. **A limit not met does not stop the build:** the parts build, and the breach is noted on the design so that it cannot be read as success.

**The sandbox's rulings.**
6. A statement the board cannot test is an ordinary `require` or `limit` whose verdict is "not yet testable", with the reason. Three verdicts: met; not met, with the figure and by how much; not yet testable.
7. A brief is its own file, brought into a design by `brief`, since `library` holds definitions only. A state the design has not drawn is an open question, not an error.
8. Figures are compared at 1e-3 mm. Verdicts are recorded as facts, so a verdict that changes is caught at the gate.
9. **The first slice:** `brief`, `define` and `limit` on the proa. `choose`, `prefer`, `require` and the conditions follow as later items, each with the design that needs it.

## Owner's rulings added the same day (2026-12-02), after cad-core-045 was issued

Not part of cad-core-045's slice; they shape the items after it.

1. **A sixth verb, `connect`:** it joins one node to another, an assembly or a part to an assembly or a part (`connect proa.beam :to proa.ama …`). "In software it is interfaces; here it is connections." A connection says which two nodes, where on each, what movement it allows, and in which states it holds. An interface is what one part offers and is draughting detail; a connection is the brief's noun. What moves, and the conditions (locked together, resting on), are said of connections.
2. **Nothing is frozen in the early phase; rip and replace is expected,** as with a V&S for code. One kind of `limit`; no word for a fixed one until a design needs it.
3. **Assemblies and parts are sketches first,** to see how they integrate, cheaply: a node is a box with its connections before it is anything drawn, and its inside may be replaced as long as its connections hold. T8.8 (placeholders that say where their connections stand, and a drawn part checked against them) is what the engine needs for this; its proof gains a three-view sheet of the platform in boxes, one per state.
4. **More than one design can be active at once, and the alternatives belong to a node** (owner: "twin beams and single: they are the connecting main beam assembly; put the parts that make that assembly, two or more alternatives"). The assembly and its connections to its neighbours are stated once; what is inside it is given as two or more alternatives, each with its own parts and its own connections between them. The board builds each as boxes and reports each against the same limits. `choose` settles one; the others stay in the record. A design is conceptual while a connection is still being weighed and has its outline when its connections are settled, whatever its sizes are doing.
5. **A state is not an alternative.** Sailing, folding and folded are one design in three configurations; twin beams and a single beam are two designs. The lexicon's `variant` has been used for both. They are separated when `connect` is designed (T8.8 entry).

## Rulings on cad-core-045 (2026-12-02) — T8.10's first slice landed on FreeCAD; not closed

The work is accepted: `brief`, `define` and `limit` in a new pack (79 → 82 words, C0097 for what check refuses); the proa's brief brought into the platform; verdicts as facts. Folded width is met at 2550.000; length is met at 8000.000 in all three states; the sailing beam is not yet testable, with its reason; at 2549 the width is not met by 1.000, the parts build and the design is `breached`. The item is not closed, because check-item is red.

1. **The gate's red is the gate's, and the test stands.** `shared_facts` requires both kernels to hold the same designs, and the new brief is recorded on FreeCAD only because Fusion's add-in was not running. The session was right not to exempt the file or write Fusion's facts by hand. "On two kernels" is T8's intent, so the verdicts are wanted on Fusion in any case: cad-core-045-R1 records the proa corpus there and reruns check-item. No rule is made for a design that makes no kernel call.
2. **`define proa :kind product`** as the product's statement, first in the brief — accepted, the name subject to the owner.
3. **The three named-value types** (`noun-kind`, `side`, `state`) — accepted.
4. **A side a placeholder does not yet expose is a reason, not a refusal** — agreed: the statement is not yet testable and says why.
5. **`breached`** (the owner's word) ranks above partial and below failed, on the design and not on each state; a breached design can still be drawn and exported — agreed.
6. **The V&S's pack table** is brought to 82 words with this commit.
7. **Carried into the next entry:** `:when` reads a variant today and takes a state only once states and alternatives are separated; a statement with no `:when` gives one verdict per state; the brief's part paths are still the design's flat names, not full paths from the product.
8. **A note kept in a session's own store, again.** Notes go in the receipt; this one's substance (a new corpus file turns the gate red unless Fusion is live) is ruling 1.

## Rulings on cad-core-045-R2 (2026-12-02) — T8.10's first slice closed

Accepted. The proa corpus is recorded on Fusion; all eight verdicts read the same on both kernels; every status equal; 121 designs shared (t6 53, toolroom 49, proa 19); check-item green. The eleven rewritten `seconds` rows are timings and are never compared: not a changed row. The receipt is R2 where the prompt said R1; the number is the session's to count.

## Rulings on cad-core-046 (2026-12-02) — the conceptual-level entry closed

The entry is accepted for what it established: today a part nobody has drawn is an error and alternatives and states share one axis; no law changes; `variant`, `tbd`, `expose`, `interface` and `mate` keep their meaning for every design in the three corpora. The form it proposed is amended.

**The owner's ruling.**
1. **A connection is direct:** an assembly or part is connected to another assembly or part (`connect proa.main-beam :to proa.main-hull`). The spot on each is not required. The entry's form, which first defined a side on each and connected side to side, made the proa's brief 59 statements, most of them interface detail; this level comes before interfaces are settled.

**The sandbox's rulings, the names subject to the owner.**
2. A `connect` line with no `:when` holds in every state; a line with `:when` states that state's exception. A connection allows no movement unless it says so: `:allows turn`, `:allows slide`, `:allows turn-and-slide`, with `:about` an axis where it matters.
3. `define` takes `:kind assembly`, `part`, `alternative` and `state` besides `product`; `:off` for how many; `:envelope` with `?` allowed. The path gives the place in the tree.
4. An alternative is a path under its assembly (`proa.main-beam.twin`). `prefer` marks the working assumption; `choose` settles one and gives its reason (`:because`); the others stay in the record. At most 16 combinations of unchosen alternatives; more is refused.
5. States are declared in the brief. `:when` takes a state and refuses an alternative. `variant` is untouched.
6. A connection is `considered` while it belongs to an alternative not yet chosen, and `fixed` otherwise. A design is `conceptual` while any connection is considered, and has its `outline` when none is. These are the owner's own words of 2026-12-02.
7. The spot on a part where a connection lands, the mapping of the brief's tree onto a drawn design, the boxes and their sheet, and `require` with its conditions are later slices. Positions for each state stay in the design for now.
8. **The first slice checks and builds nothing:** proven by a test in `cad-vocab`, with no corpus file, so a try costs seconds and needs no kernel.
9. Two findings go to the proa's brief: the pods are parts of their own under the main hull (the ama clamps to the seat pod, which is not a face of the hull's box); the brief's `main-hull` and the platform's `hull-body` are one thing under two names.

## Rulings on cad-core-047 (2026-12-02) — the conceptual level's first slice closed

Accepted. `connect`, `prefer` and `choose` are base words (82 → 85); `define` takes assembly, part, alternative and state. On the proa's conceptual brief the check reports the tree, three connections `fixed`, the design `conceptual` with twin and single unchosen and twin preferred, `outline` once twin is chosen with its reason, and the two parts with `?` as open questions, in about 4 ms with no kernel. `proa-brief.cad` and its verdicts are unchanged; no facts file moved; check-item green.

1. **One commit — accepted.** **Bare `:off 2` and `?` in an envelope — accepted,** in the brief's own reader only; my prompt wrote them so.
2. **My ruling 6 on cad-core-046 is corrected by this slice.** I said a design is conceptual while any connection is considered. The owner's own case, one beam or two, has no connection inside either alternative. **Corrected: a design is conceptual while any alternative is not chosen.**
3. **`set aside`,** for what lies in an alternative another was chosen over — accepted as a third standing.
4. **The extra refusals — accepted:** a state sits directly under the product and has nothing under it; no `:off` or `:envelope` on an alternative, a state or the product; one `prefer` per assembly; a pair is not connected twice for the same state.
5. **OQ5 — the gate took 707 s because the kernel-run cache is keyed on every pack file, the brief's included, and the brief's words never reach a kernel.** Fixed at its cause in the next item, as its first slice: a pack that lowers nothing is out of that key, with a test that it lowers nothing.

## Owner's ruling (2026-12-02, after cad-core-047): "named connection is the interface"

Asked whether a box's position is said by its connection or by a rough position, the owner answered: **"named connection is the interface."** Read as: every connection has a name; the named connection is the contract between the two it joins, as an interface is between two pieces of software; and what is later known about it (where it lands on each, what it allows, how it is made) is said of that name. So position comes from the connection, never beside it.

The sandbox's rulings for the slice that builds on it (cad-core-048), the names subject to the owner:
1. `connect A :to B :as <name>`; the name is required, and the connection's path is the product then the name. A further line about the same connection in another state is written against the name.
2. Where it lands is optional and is said on the connection: `:on` a face of the part it goes to, `:from` a face of the part it comes from (the six box faces: top, bottom, front, back, left, right), and `:at` a place on that face from its centre. A connection with no landing is an open question, not an error.
3. From the brief alone, with no kernel, the check places each part's box along its connections, state by state and alternative by alternative: the first path places, any other connection is verified and a gap is reported with its size. It reports boxes that overlap, and the external envelope, so a `limit` on it has a verdict from boxes alone.
4. A loop is verified and not solved (the ruling of 2026-10-24 stands). A part whose envelope has a `?` is not placed and stays an open question.
5. The sheet of boxes is a later slice: it needs a kernel and a corpus file.

## Rulings on cad-core-048 (2026-12-02) — named connections and boxes: closed

Accepted. `connect A :to B :as <name>` with an optional landing; boxes placed from the brief alone by plain arithmetic, no kernel and no solver, in about half a millisecond; a pack that lowers nothing is out of the kernel-run cache key (a later edit of the brief pack cost 52 s where it had cost 566 s). `proa-brief.cad` and its verdicts are unchanged; no facts file moved; check-item green on its second run (the first lacked a regenerated Appendix G).

**What the proof showed.** With a one-piece beam the engine reports, from the brief alone: sailing, every connection places and the length limit is met; folded, the ama sits under the seat pod, the beam's connection to it does not close by 3250 mm, and the folded width is not met, 5800 against 2550. That is the finding of 2026-11-17 (a rigid beam is longer than the folded boat is wide), reached then by the sandbox's arithmetic and now by the board.

1. **OQ1 — check-step's self-test, red since T5.5, is corrected at its cause in the next item:** the expectation is wrong, not the rule (a cad-fusion edit does now run cad-engine whole).
2. **OQ3 — a state can let a connection go.** The owner's fold lets the stays go and unseats the beams; a brief that cannot say so can only report a design that does not fold. In the next item.
3. **OQ4 — two named connections between one pair are allowed;** the name tells them apart.
4. **OQ5 — a part that is several off is placed as that many boxes,** with its spacing said in the brief. In the next item.
5. **OQ2 — whether a brief names its own sides** (lee, ama side) in place of front and back is the owner's, on names.
6. **A session kept a note in its own store for the fourth time.** AGENTS gains rule 18 with this commit.

## Rulings on cad-core-049 (2026-12-02) — a design that folds, two alternatives side by side: closed

Accepted. A state can let a connection go (`:released`); a part can stand turned in a state, in quarter-turns only (`:turned`); a part several off is placed as that many boxes (`:off … :spaced … :along …`); two named connections may join one pair; and for each state the report sets each alternative's verdicts side by side against the same limits. check-step's self-test is green again, its two expectations corrected and the rule not weakened. `proa-brief.cad` unchanged; no facts file moved; check-item green.

**What the proof reported, folded.** One-piece: the ama's socket does not close by 3250 and the width is 5800, not met. Twin-jointed: every connection not released places its box, the elbows are 394 apart, and the width is 2700, not met by 150.

1. **The 2700 is the brief's as the session wrote it, not yet the proa's.** The drawn platform (T8.7) measured 2550 folded with halves 160 across, one lying over the pod and one over the ama, their sockets seated. The session's boxes are 200 across, both outboard of the pod, the ama-side sockets released. So the verdict shows what the folded width is sensitive to (the halves' width and where they lie); it does not show the owner's fold fails. Stated so it is not read as more than it is. The brief is brought to the proa's V&S figures in the next item, in a file, not a test.
2. **`:handed`,** for a mirrored pair (the two beams fold towards each other) — accepted, the name the owner's.
3. **A refused line no longer also reports its bare count (C0001)** — accepted, fixed at its cause.
4. **The stays are not parts.** A wire between two sockets is not a box; whether a stay is a named connection, let go when folded, is put to the owner.
5. **Which length the 1753 is, and whether the ama-side sockets are seated or let go when folded,** are the proa's brief's to say.

## Owner's ruling (2026-12-02, after cad-core-049): a connection is a part with a foot in both camps

**"A connection is a part that crosses assemblies: it has a foot in both camps."** So a connection is a thing, not only a relation: it has its own path and name, it may have its own size and its own parts, and one foot of it belongs to each of the two it joins. The drawn fittings already are this: the beam socket is the connection between a beam and the pod (its seat the foot on the pod, its plug the foot on the beam), and the fold joint is the connection between two beam halves (a knuckle on each). It settles the stays: a stay is a connection between the hull and the ama, let go when folded, not a part of either.

What follows, for a later slice (not cad-core-050): a connection's path may have parts defined under it, each said to be the foot on one side; a connection may carry an envelope where its size matters to the sketch (the socket's height set the pod's depth); and when an assembly's inside is replaced, the foot on its side is what the replacement must meet.

## Owner's rulings on names (2026-12-02, after cad-core-049)

1. **`:handed` is withdrawn from the brief.** "Handed is a feature of a part and may be a feature of a connection, left and right; not relevant at the level we are working." It was added at cad-core-049 so two beams could fold towards each other; at the conceptual level they need not. It returns at the draughting level, with the first part that needs it. Removed in the item after cad-core-050 unless that session has not started, in which case with it.
2. **A brief does not name its own sides.** "Lee" and "ama" are proa jargon; the six box faces serve. A trade's own words for directions belong to that trade's pack.

## Rulings on cad-core-050 (2026-12-02) — the brief as a file: closed

Accepted. `scripts/check-brief.sh <file>` prints a brief's report with no kernel (the check under a millisecond, the command 0.16 s), exits 0 when it checks even with a limit not met, 1 when refused; cad-mcp's `check` returns the same text for a brief. `:handed` is removed. `briefs/proa.cad` holds the proa's conceptual brief to its V&S, outside every corpus, with a test that it checks. No facts file moved; check-item green.

**What it reports.** Folded, twin-jointed: width 2550, met, the same as the drawn platform measured; the ama-side sockets do not close by 50 mm straight up (the pod is 50 deep at the seats, so the ama's seat must stand that much taller). Folded, one-piece: not met, 5640. Sailing: every beam connection closes. So the 2700 of cad-core-049 was that session's figures, as ruled.

1. **`api::brief::printed`, one public function shared by the command and cad-mcp — accepted.**
2. **The brief leaves out the aground state, the board-units and the mast — accepted for now:** a part with no envelope would make every limit not yet testable.
3. **A measure between two sides of two boxes can be read from boxes** and is reported "not yet testable" today (the sailing span, 4910 by hand). A small item when the owner wants it.
4. **Noted from the file itself:** it is some fifty statements, and most landings are figures a session worked out by hand (`:at 790 mm 105 mm`). A change of one size means redoing several. That is the cost a try still carries, and what arithmetic on named values and plainer landing words would remove; ruled from use, not now.

## Owner's ruling (2026-12-02): the app

Asked "where is the app?", the answer was that there is none: an engine, a server an agent in an editor can call, and a script. The owner ruled what the app is: **no UI; the intent is verbal; it is a Claude conversation.** So the app is three things beside the engine, in this order:
1. **A picture.** The boxes of a brief drawn for each state and alternative, from the brief alone with no kernel, so the designer sees what the report says (cad-core-051).
2. **The engine reachable from a conversation,** through `cad-mcp`, not through an improvised remote shell.
3. **The agent's standing instructions:** read the brief, ask what a valid brief needs, propose a change, check it, show the picture and the verdicts, record the ruling.
This is T8.3 ("the game, not the language"), a candidate since 2026-10-31, now ordered.

## Owner's ruling (2026-12-02, while cad-core-051 was out): the app's first act

Owner: "the app needs LLM to take a v&s brief and then execute the initial high level parts / interfaces etc - the assemblies".

What it settles:

- The app's first act is a reading. The AI takes a product's own V&S (prose, as `EOP-VS-PROA-001`) and writes the first conceptual brief from it: the product, its states, its assemblies and parts as boxes, its named connections, and its alternatives wherever the V&S has not decided. The engine then checks it and draws it. The conversation starts from that picture, not from a blank file.
- This has been done once by hand: cad-core-050's session wrote `briefs/proa.cad` from the proa's V&S v0.19, and the engine found from it that a one-piece beam cannot fold. The app makes that the standing first step for any product.
- The discipline it needs (from cad-core-049, whose own figures gave a wrong "2700, not met"): every figure in a first brief is either the V&S's, or `?`, or marked as chosen by the AI and listed back to the owner. Nothing is invented silently. What the V&S leaves undecided becomes alternatives, not a guess.
- The V&S stays the bible. A figure the exploring changes is ruled by the owner and goes into the V&S's revision record; the brief follows.

Effect on the order: part 3 (the AI's standing instructions) has two halves, the first reading and then the conversation. Its test is a second product the instructions were not written round: the toolroom lathe's brief, read cold into a first conceptual brief. Owner, the same day: "use that".

## Rulings on cad-core-051 (2026-12-02) — the app, part 1, a brief's boxes drawn: closed

Receipt read; check-item green on its one run (123 s), 0 facts differ, no halt. The sandbox rendered the proa's sheets and looked at them: they read at a glance.

1. **Accepted as landed:** the drawing in slice 1 with its fixture; item numbers with a parts list; third-angle projection with each view titled; the A3 sheet; one public function (`sketches`, budget 110); the reading beyond the list.
2. **The name. A brief's drawing is a sheet, not a sketch.** `sketch` is already a word of the lexicon (a profile on a plane) and already a key in `check`'s answer; one noun, one meaning. The session met the clash twice (the module became `sheet.rs`, the key `brief_sketches`). When this code is next touched: `--sheets <dir>`, `api::brief::sheets`, `brief_sheets`. Not an item of its own.
3. **OQ1, the aft beam's overhang when folded: stands, as a known artefact.** The owner ruled the same day that handedness is not relevant at this level. Both pairs fold the same way because a copy is a plain copy; the sheet shows it honestly. It is the first thing to revisit when a connection or a copy gains a side.
4. **OQ2, the folding sheet: as it is.** A freedom moves nothing in boxes. A position to draw a moving state at is a candidate, not ordered.
5. **OQ3, one frame for every sheet of a brief: kept,** so states compare by eye.
6. **OQ4, a waterline: the owner's.** It is a figure of the product, not of the engine; put to the owner.
7. **What the sheets showed (receipt, notes 1 to 5) is evidence for the trial,** not work for the engine: the beams 190 below the hull's top, the ama 50 different in height between states (the same 50 as the socket gap).

Next: the app, part 2, the engine reachable from a conversation. It changes the owner's Claude desktop app's configuration, so it waits on his say.

## The app, part 2 (2026-12-03): the engine reachable from a conversation — done

Owner: "go". `cad-mcp` rebuilt (release) and added to the owner's Claude desktop app's configuration as a local tool (`mcpServers.cad-mcp`, the binary at `target/release/cad-mcp`); the file's previous state is kept beside it as `claude_desktop_config.json.bak-2026-12-03`. After the app was restarted the sandbox called `check` on `briefs/proa.cad` from the conversation, with no script between: the report and the six sheets came back, the same verdicts as cad-core-050 and 051.

Two things it showed:

1. **The answer is too large for a conversation.** `check` on the proa's brief returns 63 KB, 52 KB of it the six sheets; the conversation's own limit refused it inline. The report (11.5 KB) is what an AI reads on every turn; a sheet is what the designer is shown, one at a time. So: `check` returns the report and the sheets' names; a sheet is asked for by name. To be made with the rename of rulings on cad-core-051, point 2.
2. **The binary is the repository's own build.** A session's `cargo build --release` replaces what the app runs; the app picks the new one up when it is restarted. Good enough for the trial; a released binary is the owner's v0.3.0 tag.

Next: that small item (sheets by name, the rename), then part 3, the first reading and the conversation.

## Rulings on cad-core-052 (2026-12-03) — a brief's sheets asked for by name: closed

Receipt read; check-item green on its one run (126 s), 0 facts differ, no halt, no open question. `check` on the proa's brief: 63,161 bytes before, 12,038 after.

1. **The three deviations accepted.** `sheet.rs` and the comment in `boxes.rs` were the list's omission; the session read it rightly and did not stop.
2. **The binary the app runs is rebuilt by the sandbox** after ruling, since a session builds nothing beyond the gate; the owner restarts the app.
3. **Whether a sheet returned as text is seen as a picture** in a conversation is part 3's to find.

Next: part 3, the AI's standing instructions, carried by the engine itself and not by a document beside the V&S.

## Rulings on cad-core-053 (2026-12-03) — halted, rightly; the sandbox's error

The prompt carried a placeholder where the instructions' text should have been. The session stopped and wrote nothing of its own: right. Nothing built (`0d85f5b`, the receipt alone). Re-issued whole as cad-core-053-R2, with the two points the session raised taken into the text: a figure's source is marked in a `\` comment (`V&S <section>` or `CHOSEN`), which the engine does not read; and the AI edits the brief's file with its own file tools, since cad-mcp writes no `.cad` file.

## Rulings on cad-core-053-R2 (2026-12-03) — halted, rightly; the sandbox's sentence was untrue

"It writes no file" is untrue: `export` writes one. The session's replacement is ruled in: "it never writes the brief's file". Nothing built (`4e77739`, the receipt alone).

1. **The rest of the text checked by the sandbox before re-issue,** on a scratch brief through `scripts/check-brief.sh`: `?` is taken as a figure in an envelope and comes back as an open question; a `\` comment on the same line as a statement is accepted.
2. **`export` refuses a `.cad` target.** The instructions already say the tools never write `.cad` source; the session saw no check on `to`. Made true in R3 as a second slice, fixture first.
3. **The sandbox's own rule from two halts on wording:** a text a session must land word for word is tried against the engine by the sandbox before it is issued.

## Rulings on cad-core-053-R3 (2026-12-03) — the AI's standing instructions: closed

Receipt read; check-item green on its one run (87 s), 0 facts differ, no halt. A client receives 1,904 bytes of instructions, the owner's conduct text word for word after the tools paragraph. `export` refuses a `.cad` target; before the fix it did overwrite one.

1. **Deviations accepted:** check-step twice before the first commit; the red runs by plain `cargo test --release`.
2. **A link under another name that points at a `.cad` file: not closed.** The refusal answers the mistake an AI makes (naming the source as the target). A link made to defeat it is not that mistake; no item.
3. **The binary the app runs is rebuilt by the sandbox** after this ruling.

Parts 1, 2 and 3 of the app are landed. What remains is its test: a new conversation, told only to read the toolroom lathe's V&S and make its first brief.

## The app's test (2026-12-03): the toolroom lathe read cold — read by the sandbox

The owner ran a new conversation with only the engine's instructions. It wrote `briefs/toolroom-lathe.cad` (207 lines; 5 states, 19 named connections, single-tilt preferred against two-plane) and, on the owner's rulings in that conversation, took the lathe's V&S to v0.4 (`17002f1`). The brief checks; 10 sheets.

Kept to the rules:
- every figure is marked: the V&S's with its section, `?`, or CHOSEN with its reason (most CHOSEN figures are the T7 drawn example's, and say so);
- the V&S's own undecided structure (one swivel joint or two, 5.8) is two alternatives, with the V&S's stated preference as `prefer`, not `choose`;
- the V&S was changed only by the owner's ruling, with a revision row;
- it found a disagreement the drawn example hides: T7's stack puts the table's face 20 above the spindle axis; the V&S's 40 + 30 + 30 puts it 50 below.

Not kept:
- two things the V&S leaves undecided are in comments only, so the engine does not list them as open: "rotary or quartering" (3.2) and the rear cassette's interface (3.3). The instructions say alternatives; neither is structure enough to be one. **There is no statement for "this is not decided" short of an alternative.**

What it showed about the engine:
1. **One `?` anywhere makes every envelope limit "not yet testable",** though the placed boxes already stand at 1200 x 400 x 610 and the sheet dimensions them. A verdict on what is placed so far, said as such, is wanted.
2. **A part fitted only in another state is reported as "no connection with a landing reaches it".** True, and misleading: it is not fitted in this state.
3. **A sheet's long notes run off its edge;** a part is named twice in one message.
4. **Ten sheets from five states and two alternatives:** machine modes as states multiply sheets that differ by one box.
5. **Landings are still figures worked out by hand** (-450, 475): the known cost, met again on a second product.

Whether the designer saw a sheet as a picture in that conversation: asked of the owner.

## Owner's ruling (2026-12-03): the connection is public, the rest of the assembly is private

Owner, on how gaps are handled at the conceptual stage: "we already support 1..n assembly permutations - and basically the connectors - shared parts between assemblies are the interfaces"; "the connection is the public part - the rest of the assembly (parts) are private - thats the sense of the phrase / intent"; and to the reading below, "yes - thats the concept here".

1. **Public and private.** An assembly's connections are what the rest of the design sees of it. Its parts, its inner joints and its alternatives are private. An alternative is swapped freely as long as the assembly's connections hold (the software parallel: implementations behind an interface).
2. **A connection is made to the assembly.** Each alternative says, privately, which of its parts carries the connection and where it lands. The lathe's brief writes one seat twice, once per alternative (`carrier-on-tilt-output`, `carrier-on-huron-output`), because today a connection must name a part: that is the fault this removes.
3. **An undecided interface is not an alternative.** It is a connection still considered, and is said so directly, with what is undecided (the lathe: "rotary or quartering"; the rear cassette's interface).
4. **Where a design stands is read from its public side.** Outline: every connection fixed, whatever alternatives are unchosen behind them. Conceptual: any connection considered, or an assembly whose alternatives do not all carry the same connections. This corrects rulings on cad-core-046 point 6 as amended ("conceptual while any alternative is unchosen"), which read the owner's 2026-12-02 statement wrongly a second time.
5. **The proa by this reading:** one-piece against twin-jointed carries the same sockets at hull and ama, so it is private and the proa stands at outline. "One beam or two" would change the sockets, so it would be public.

Gaps, then, are three and each has one way to be said: a figure not known (`?`); a private choice not made (alternatives); an interface not decided (a connection considered). The engine lists all three as what is open.

## Rulings on cad-core-054 (2026-12-03) — halted before slice 1, rightly

The owner's ruling says the proa's two beams "carry the same sockets"; true of the boat, not of `briefs/proa.cad`, which writes each alternative's sockets as its own named connections and none to `proa.main-beam`. The session saw that the proa could read outline only for the wrong reason, or conceptual, and stopped. Nothing built (`3108ca4`, the receipt alone). The sandbox wrote a stop condition against a brief it had not re-read.

1. **`briefs/proa.cad` changes in this item.** It is written the wrong way round by the owner's ruling: the sockets at the hull and at the ama are each written once, to `proa.main-beam`, and each alternative carries them. No figure and no landing moves; every limit verdict and every gap stays as it is. Only the connections' names and where the design stands change.
2. **How a connection is carried is private, state by state.** The carrier's line takes `:when`, `:turned` and `:about` beside its landing, so the twin-jointed halves turn when folded and the one-piece beam does not. What stays on the public line: which two it joins, its name, what it allows, and whether it is released.
3. **The receipt's list of what is written the wrong way round is accepted** as the work of slice 3: the proa's sockets, the lathe's carrier seat, the lathe's two undecided interfaces. The diagonal stays not reaching the sockets is noted, not ordered.

## Owner's ruling (2026-12-03, while cad-core-054-R1 was out): modules

Owner: "f1 car - I think we have a gap between the high level design and assemblies and parts - so as an Eg the powertrain - engine clutch gearbox diff..... is that a module? we need this higher level abstraction to place hold the assemblies"; "Or the rig on a proa"; "all modules are connected - or thay are not part of the proa / car"; a module "will have multiple (sub) assemblies and will likely have multiple connections - (mast step, sheets stays ...)"; "we are meerly grouping the assemblies under a capability if you like".

1. **A module groups assemblies under a capability** (the rig, the powertrain). It is the first thing named after the product, and may be named before anything is in it: a placeholder.
2. **It is a grouping and no more.** It has no box and no connections of its own. Its public side is derived: every connection of an assembly inside it that crosses to outside it (the mast step, the stays, the sheets).
3. **Every module is connected, or it is not part of the product.** A module with no crossing connection is reported by name; for an empty module that is its open question.
4. **In the brief:** a kind in the same path tree (`proa.rig`, `proa.rig.mast`). The engine already nests assemblies and takes an empty one (tried by the sandbox on a scratch brief); what is added is the kind, the derived public side, the rule of point 3, and the report able to show a product as its modules and what crosses between them.
5. **The word** "module" stands unless the owner changes it; "capability" is what a module is named for.

Order: after cad-core-054-R1. Its proof: the proa's brief regrouped as modules, with the rig as a placeholder (the brief today is the platform only).

6. **A module says the capability it provides** (owner, the same day: "provides 'the' capability - yes I like that - that is the 'intent'"): `define proa.rig :kind module :provides "drives the hull by wind"`. The module is the thing; the capability is what it is for, and is the designer's intent for it. One capability, said once on its module. It is what the AI reasons from when asking what a module still lacks, and where a requirement on a capability will attach.

## Owner's statement (2026-12-03): the vocabulary carries intent from the V&S to the drafted part

Owner: "the vocab needs to fully capture (my) intent - this is the value add for the cad framework ... we need to taylor this part of the vocab to be bridgable from the V&S down to the fully drafted parts level ...... traceability and we need it to really work because the V&S will evolve in the early turns - same as our coding v&S - and the power ... is that the V&s changes can be impact assesed by llm and alterations and chnages planned - and tested / proven". To go into the V&S's Intent when no session has that file open.

Scoreboard, the chain link by link:

| Link | Today | Missing |
|---|---|---|
| V&S sentence -> brief statement | a `\` comment (`V&S 3.4`, `CHOSEN`), by the AI's discipline; the engine does not read it | the statement carries its source as a value the engine reads; the engine answers "what rests on V&S 3.4" and "what rests on nothing" |
| product -> module -> assembly -> connection -> part, in the brief | paths; public connections (cad-core-054-R1, out); modules and `:provides` (ruled, next) | nothing further ordered |
| a brief change -> its effect | checked in about 1 ms, boxes and limits, every state and alternative; tried 2026-12-02 (lee pod 800 to 900: folded width 2650, not met by 100) | limits judged on what is placed so far |
| brief -> drawn design | a limit in a drawn design's own brief is tested on every build (`breached`, T8.10) | a drawn assembly or part says which path of the brief it realises; the engine checks it against that box and those connections (the slice carried since cad-core-046) |
| drawn design -> kernels | conformance, two kernels, 121 designs | nothing |

So the top of the chain is proven for a change's effect and unproven for traceability; the two missing links are the first and the fourth. Order after modules: the source of a statement read by the engine, then the brief's tree mapped onto a drawn design.

## Owner's ruling (2026-12-03): the V&S is the overarching intent; the capabilities are what it needs

Owner: "provides - now that could be a quite complex description - and it needs to 'make sense' to a llm --- its where hil expresses intent - (to the llm) and llm parses and interprets the implications"; "the V&S is overarching 'intent' I intend to desing and build a fol[d]ing beam proa,,,, the prov[id]es is what that over all intent needs to have (capabilities) to deliver - and the provides is likely a set of llm sessions with me to refine and hone".

1. **Two levels of intent.** The V&S states the overarching intent for the product. The capabilities are what that intent needs in order to be delivered; each is provided by one module.
2. **`:provides` is prose for the AI.** The engine carries it and does not parse it. The AI interprets what it implies (connections the module needs, limits, requirements, questions for the designer); each implication the designer accepts becomes an ordinary statement in the brief with that capability as its source. Nothing enters silently.
3. **A capability is honed over several conversations with the designer.** Its full text lives in the product's V&S, a section for each module, revised there with the revision record; the brief's `:provides` is its headline and names the section. One V&S, nothing beside it.
4. **What the engine can hold to:** every module says a capability; every statement that came from one names it; when a capability's text changes, what rested on it is listed. Whether the prose is good is between the designer and the AI.
5. **A conversation about one capability needs that module's section and the public connections of the others, not their insides.** The public and private rule is what lets the work be done a module at a time.

## Rulings on cad-core-054-R1 (2026-12-03) — the connection is public: closed

Receipt read; check-item green on its one run (122 s), 0 facts differ, no halt. Re-run by the sandbox: the proa reads `outline: every connection fixed; 2 alternatives not chosen behind them, private`; the lathe reads `conceptual: 2 connections considered`, naming them with the V&S's words. Every box, gap and limit verdict of both briefs as before.

1. **OQ1 confirmed.** A connection from outside straight to a part inside one alternative counts as that alternative carrying it, so a brief written the old way reads conceptual until rewritten. That is the right pressure.
2. **OQ2: yes.** A connection to an assembly that has alternatives and that no alternative carries is an open question of its own, by name. Taken into cad-core-055.
3. **Accepted:** the refusals added under C0097, the report's new wording, `Holding::Private`, the budget at 111, Appendices F and G regenerated.
4. **The binary the app runs is rebuilt by the sandbox.**

Next: modules and `:provides` (cad-core-055).

## Rulings on cad-core-055 (2026-12-03) — modules and the capability each provides: closed

Receipt read; check-item green on its one run (122 s), 0 facts differ, no halt. Re-run by the sandbox: the proa opens with its four modules, hulls and beams joined by the two sockets, five connections private, rig and boards each "not connected: not yet part of `proa`". Boxes, gaps, verdicts and standing as before; the lathe's report unchanged.

1. **OQ1: a question only.** A connection no alternative carries is something not yet delivered, not an interface undecided; where the design stands is unchanged by it.
2. **OQ2: right.** A connection set aside is not part of a module's public side.
3. **OQ3: right.** A part or assembly in no module is a question, not a refusal, so a brief is regrouped a module at a time.
4. **Deviation 6 (a slice committed on a red gate, then amended before going on): accepted,** unpushed and put right within the item.
5. **Coverage (Appendix G) counts `examples/` only,** so `define :provides` reads as never used: noted, no item.

Next: the source of a statement, read by the engine (cad-core-056): the first of the chain's two missing links.

## Rulings on cad-core-056 (2026-12-03) — what each statement rests on: built but for the instructions; halted rightly on one sentence

Receipt read; check-item green on its one run (122 s), 0 facts differ. Slices 1 to 3 and the proa's rewrite landed. Re-run by the sandbox: `sources  of 40 statements, 40 rest on the V&S, 18 hold something chosen, 0 say neither`; `--rests-on 4.1` lists the pods, the main beam, both alternatives and the sockets by line; `--chosen` gives each chosen thing with its reason. The first of the chain's two missing links is in.

1. **OQ1, the halt: (a).** `prefer` takes `:rests-on` and `:chosen`; `choose` takes `:rests-on` (its `:because` is its reason); both are counted. The product's line names its V&S and takes neither. A preference that rests on the V&S and cannot say so is a hole in exactly what this item is for.
2. **OQ2: the sentence is corrected.** "A figure not known is `?`" is untrue of a landing, and was untrue when the sandbox wrote it for cad-core-053-R3. It now reads: "A figure not known is `?`; a landing not known is left out."
3. **OQ3: the module's line is enough.** A list is not expanded into what is under the module; the AI asks for that if it wants it.
4. **OQ4: a candidate.** A statement resting on another statement's choice, so that a changed choice lists what follows. It belongs with arithmetic on named values.
5. **Deviations accepted:** a statement's text leaves out its sources, so verdict lines are unchanged; the refusals of form; `--rests-on 4.1` taking in 4.1.2 and below.
6. **Five comments kept in the proa's brief** because they cite a ruling or a prompt: right.

Re-issued as cad-core-056-R1 for point 1 and the instructions.

## Rulings on cad-core-056-R1 (2026-12-03) — slice 1 landed; halted rightly on one sentence, again

Slice 1 (`932bff2`): `prefer` and `choose` carry their sources; the proa's line counts 41 and `--rests-on 4.1` lists its preference. check-item green (118 s), 0 facts differ.

The halt: "A figure not known is `?`; a landing not known is left out" is untrue of a row's spacing and of a count, which refuse `?`.

1. **The engine is made regular; the sentence is not bent round it.** The owner's ruling of the same day gives each kind of gap one way to be said, and a figure not known is `?`. So `?` is taken wherever a brief takes a figure: an envelope's size and a limit's bound (today), and a landing (`:at ? ?`, or one of the two), a row's spacing (`:spaced ?`) and a count (`:off ?`). Each is an open question by name; what cannot be placed for want of it is said so, as an open envelope is today. Leaving a landing out keeps its meaning. The sentence becomes: "A figure not known is `?`."
2. **`choose`:** its `:because` is what it holds chosen, and `--chosen` lists it: the session's reading confirmed. The sentence says so.
3. **Three halts on one paragraph** (053, 053-R2, 056, 056-R1) each found a place where the engine was not as regular as a plain sentence about it. The stop clause is doing its work; the cost is the sandbox's, for writing sentences it had not tried.

## Rulings on cad-core-056-R2 (2026-12-03) — what each statement rests on: closed

Receipt read; check-item green on its one run (122 s), 0 facts differ, no halt. `?` is taken wherever a brief takes a figure; the instructions' first reading starts from capabilities and says where each statement comes from (2,234 bytes). Both briefs read as before. **The first of the chain's two missing links is closed.**

1. **Deviations accepted:** `:turned ?` (a turn is a figure; the session saw the sentence would otherwise be untrue); a bare `?` as a limit's bound; `:spaced ?` without `:along`; an unplaced part naming the `?` it waits on.
2. **OQ1: the paragraph moves.** "When the V&S changes ..." goes after the numbered turns, so "Each turn after that" follows the first reading again. The sandbox placed it wrongly. Carried by the next item that touches the instructions.
3. **OQ2: stays refused.** A face is not a figure; a landing whose face is not known is left out.
4. **OQ3: as it is.**
5. **The named values are read from the checker's refusal** because the lexicon's public record does not list them: noted, no item.

Scoreboard against the owner's statement of the same day (the chain): V&S to brief statement, closed; product to module to connection to part, closed; a change's effect, working (limits on what is placed so far, held); **brief to drawn design, the one link left**; drawn design to kernels, working.

Next: that link, entry first (cad-core-057): what a drawn design knows of a brief today, and the smallest form in which a drawn assembly or part says which path it realises. Nothing built until ruled.

## Rulings on cad-core-057 (2026-12-03) — entry: the brief's tree mapped onto a drawn design: closed, option A

Receipt read (`receipts/inbox/cad-core-057.md`); nothing built, no gate, no kernel run, as ordered. Findings accepted: a drawn design takes only a brief's limits and measures today and drops the tree, connections, alternatives and sources; `proa-brief.cad` holds nothing the conceptual brief cannot; all 40 drawn instances of the platform answer to a path once a connection owns its fittings; the drawing and the brief have drifted (lee pod 2100 longer than its box, seat pod 500 longer and 200 wider, hull 200 narrower, the socket stack's 135 not in the brief, span 26 short).

**Option A is taken:** one word in the brief pack, written in the drawn design: `realise <path> :by <instances or mates>`, `:copy n` for one of several. The drawn part says which box it realises (the owner's direction; option C reverses it). The word's name is put to the owner.

1. **OQ1: it lands breached.** The owner's ruling of 2026-12-02 stands for this as for a limit: build it and say what is not met, with the figure and by how much. That the drawing and the brief disagree is the truth; which of them moves is design work, done in the app with the owner, not by a build session.
2. **OQ2: the frame** comes from the instance realising the brief's root part, and is printed.
3. **OQ3: one file, in `briefs/`.** `brief` reads a path upward from the design, within the project. A product has its brief before it has a drawing, so the brief does not live beside a drawing. `examples/proa/proa-brief.cad` is retired; `briefs/proa.cad` becomes an input of the proa corpus.
4. **OQ4: `:copy n`,** as proposed.
5. **OQ5: movement waits.** What a connection allows is not judged against the drawn mates in this slice.
6. **OQ6: downward.** A drawn instance rests on its path's line and on every line above it, so a change that reaches an assembly reaches what is drawn under it.
7. **OQ7: after.** A connection carrying its own envelope (the socket's height) follows this slice; until then the beams' boxes read out by the stack, and say so.
8. **The stays' lugs mated to nothing the brief names:** a finding about the drawing, left for the trial.

## Rulings on cad-core-058 (2026-12-03) — `realise`: the brief's tree mapped onto a drawn design: closed

Receipt read; check-item green on its one run (120 s), 0 facts differ in all three corpora after the proa's platform rows were re-recorded on FreeCAD and on Fusion; the two kernels give the same 45 platform rows byte for byte; no halt. Re-run by the sandbox: `--rests-on 4.2` asked of `examples/proa/platform.cad` lists the brief's statements, what is drawn under them, 10 part files and three designs to rebuild (`platform.cad`, `fold-joint.cad`, `socket.cad`). The platform builds `breached`, with the figures cad-core-057 found by hand. A build's time is unchanged (cold 5.4 s, warm 0.2 s).

**The chain of the owner's statement of this day is closed, link by link:** V&S section, brief statement, module and capability, named connection, box, drawn part, part file, the designs to rebuild, two kernels.

1. **OQ1: not yet testable.** In a state where a connection allows a movement, what is carried across it is free to move, and a box cannot say where it stands: its verdict there is "not yet testable: free to move in this state", until movement is judged. Not "not met". Carried by the next item.
2. **OQ2 (beam b folded the other way from the brief's plain copies): the owner's,** in the trial.
3. **OQ3: a verdict.** A drawing of an alternative the brief has set aside by `choose` is not met, with the choice's reason. `prefer` alone is no fault. Carried by the next item.
4. **OQ4: the brief's names first** where a design realises. A measure is the brief's statement.
5. **OQ5 (the public names grown: cad-vocab `pack` 17, cad-engine `outcome` 34): accepted for now, reviewed at T8's exit,** where `api::brief` is split into what concerns the brief alone and what concerns a drawing, if it still reads as one heap.
6. **Deviations accepted:** `:copy n` bare; cad-mcp's `build` answer carrying the brief's verdicts, each state's frame and lists (without it the app would show a breach only as a status); the corpus count 121 to 120 with `proa-brief` retired; the commit slip put right before slice 4, unpushed.

Next, in this order: a tidy item (cad-core-059: points 1 and 3 above; limits judged on what is placed so far; a part not fitted in a state said as that; a sheet's notes kept on the sheet; the instructions' paragraph moved, rulings on cad-core-056-R2 point 2). Then a connection carrying its own envelope. The trial is open to the owner from now: the proa's drawing and brief disagree, and the app can show where.

## Rulings on cad-core-059 (2026-12-05) — tidy, verdicts that say what they know: closed

Receipt read; check-item green on its one run (124 s), 0 facts differ; the proa's five folding rows re-recorded on both kernels, the platform's 44 brief rows the same on each; no halt. The lathe's three envelope limits now read "met so far" (1200 long; 400 to 520 wide; 450 high turning, 610 otherwise) with what is not yet in named.

1. **Deviations accepted:** item 2's test without a kernel in `realise.rs`; an at-least limit not yet reached while parts are missing reads "not yet testable" (a part still to come could reach it: right); the same "not fitted in this state" wording on the connection lines.
2. **The two check-step runs lost to a loaded Mac** (Spotlight): the third, 84 s, gates the commit. Noted; no rule.
3. **The session's question, put to the owner with the sandbox's recommendation:** a connection that allows a movement in every state (the lathe's z1 slideway) makes all it carries "free to move" in every state, so never judged. Recommended: "free to move" only where the movement is allowed in that state and not in every state. An axis that always moves is drawn at a station, which its landing says; a state such as folding is the movement itself and has no station.

Next: a connection carrying its own envelope (cad-core-060), the engine's part only; putting the proa's socket stack into its brief is design work for the trial.

## Owner's ruling (2026-12-05): "free to move" is a state's own movement

To the sandbox's recommendation on cad-core-059's question, owner: "yes". What a connection carries is "free to move", and not judged, only where the movement is allowed in that state and not in every state. An axis that moves in every state (the lathe's z1) is drawn at a station, which its landing says, and is judged there. A state such as folding is the movement itself and has no station. Carried by cad-core-060.

Held (2026-12-05): the working tree holds uncommitted work that is not a session's (`briefs/proa.cad` changed, the proa's V&S renamed v0.19 to v0.21): the owner's trial in the app, part-way. The drawn platform reads that brief, so no build session goes out until it is committed and the platform's facts re-recorded if its verdicts moved.

## Finding (2026-12-05): the proa's V&S has moved under its brief, and the engine did not say so

The owner's trial took the proa's V&S from v0.19 to v0.21 (uncommitted at the time of reading): 39 ft, an Atlantic crossing, folded width at most 3.96 m, a sliding beam; the elbow fold, the turning sockets, the polyurethane liners, the ama clamp and the 2.55 m width withdrawn. Compared by the sandbox, section by section: all twelve sections of v0.19 read differently in v0.21, and six are new.

`briefs/proa.cad` was re-pointed at v0.21 by one line. It still checks, still reads `outline`, still says `41 of 41 statements rest on the V&S`; 34 of them rest on section 4 and its parts, 21 on 4.1, 22 on 4.2. Every one of those sections now says something else. The drawn platform realises that brief.

1. **The gap.** The engine holds that a section exists, not that it still says what the statement rested on. Re-pointing the brief at a new version silently carries every statement across. Wanted: asked with the older V&S, the check lists the sections whose text changed, the statements resting on them, what is drawn under those, and the designs to rebuild; and a brief is moved to a new version of its V&S only when that list has been worked through.
2. **The proa's brief and drawing now describe a boat the V&S has withdrawn.** They remain the engine's proof (a corpus of 19 designs on two kernels). If `briefs/proa.cad` is rewritten for v0.21, the platform's `realise` lines lose their paths and the proa corpus goes red. So the old brief must be parted from the new before the new is written. Put to the owner.

## Owner's ruling (2026-12-05): a changed V&S is delta'd, its impact analysed, then the changes made

Owner, on the proa's V&S having moved from v0.19 to v0.21: "do it" (part the old brief from the new); "this is a good test - the V&s has changed - we need to to delta it and impact analyse the changes - then make them".

1. **The order of work when a V&S changes:** the delta between the two versions; the impact of each change on the brief's statements, on what is drawn under them, and on the designs to rebuild; then the changes, made and proven. Not a fresh start: the brief that exists is carried forward change by change.
2. **Done by the sandbox the same day (`88304c4`):** v0.19 kept beside v0.21; `briefs/proa.cad` back on v0.19, since re-pointing it carried 41 statements across unexamined.
3. **Ordered, after cad-core-060 (cad-core-061):**
   - the delta as the engine's answer: asked with an older version of the V&S, the sections changed, new and gone; the statements resting on each; what is drawn under them; the designs to rebuild; and the new sections nothing rests on yet;
   - the 8 m brief kept beside its drawing as the engine's proof (`examples/proa/`), resting on v0.19, so the proa corpus stays as recorded; `briefs/proa.cad` is then the live brief, free to be changed.
4. **Then the trial proper, in the app with the owner:** `briefs/proa.cad` taken from v0.19 to v0.21 by that list.

## Rulings on cad-core-060 (2026-12-05) — a connection carries its envelope; "free to move" as ruled: closed

Receipt read; the baseline on the tree as found green; check-item green on its one run (112 s), 0 facts differ; both briefs' reports and sheets byte for byte as before; no halt.

1. **The session went ahead under a "Held" line** because its prompt, issued after, named that section and set its own guards: right. It read each of the three commits the sandbox made meanwhile before its next commit.
2. **Its two calls accepted:** a connection's box stands turned as the part it lands on stands; a `?` anywhere in its envelope places nothing across it, as a part's does.
3. **The lathe's saddle, cross-slide and rear carriage are judged at their stations** in every state, by the owner's ruling of the same day.
4. **The session read its own memory notes before the code.** AGENTS rule 18 has notes written to the receipt; it does not yet say a session reads none of its own. Noted for the owner, as on four earlier items.

Next: cad-core-061, the delta between two versions of a V&S as the engine's answer, and the live briefs parted from the engine's proof.

## Rulings on cad-core-061 (2026-12-06) — halted in slice 1, rightly: Fusion has updated itself

Fusion's add-in now reports 2707.1.23; the Fusion record and `shared_facts.rs` are at 2706.1.17. The parting made `examples/proa/proa-brief.cad` a design of the proa corpus (the runner takes every `.cad` in the folder), which needs rows on both kernels; the session would not adopt a new kernel version unasked, nor hand-write facts, nor exempt the test. Right on all three. Slice 1 is kept as `receipts/inbox/cad-core-061-slice1.patch` (`10f8e13`); `main` is clean.

1. **A brief standing by itself is not a design of a corpus.** It lowers nothing and no kernel sees it; rows of `kernel_budget`, `liveness` and `status built` for it say nothing. The conformance runner leaves out a file that is a brief standing by itself; it is an input of the designs that bring it in. The corpus stays at 120 designs, and the parting needs no kernel record. (The retired `proa-brief.cad` was counted as a design until cad-core-058; that was the same mistake, unnoticed.)
2. **Fusion 2707.1.23 is its own item, and the owner's to order:** every corpus recorded on it and compared with 2706.1.17 first, the differences read before the baseline moves. Until then nothing can be re-recorded on Fusion, so any item that moves a recorded row waits on it.
3. **Question 2: they stay.** The instructions' text, the command's usage lines and the example strings name `briefs/` as where a brief lives; none of them is the gate reading a live file.
4. **The private note read against the prompt's own line:** owned up to, and confirmed from the code. The fifth time; AGENTS rule 18 to be widened if the owner says.
5. **The stale-build trap** (a test run against a build older than the source): noted from the receipt.

Re-issued as cad-core-061-R1: slice 1 from the patch with point 1, then slices 2 to 4 as written.

## Rulings on cad-core-061-R1 (2026-12-06) — the delta between two versions of a V&S; the live briefs parted: closed

Receipt read; check-item green on its one run (128 s); no recorded fact differs on any corpus or either kernel and nothing was recorded; nothing under `briefs/` changed; no halt. The proa, v0.19 against v0.21: 12 sections read differently, none gone, 3 new, none the same; 96 statement lines listed. `briefs/` is now the owner's and the app's: no test, map or gate script reads a file there.

1. **OQ, headings such as `4.2a`:** a section's number may end in a letter. `4.2a`, `4.4a` and `4.4b` are sections; a statement may rest on one. Carried by cad-core-062.
2. **OQ, the revision record read as part of section 10:** a section ends at the next heading at its own level or above, numbered or not. The revision record is no section, and a new row in it changes none. Carried by cad-core-062.
3. **The answer's size (19 KB through cad-mcp, a statement listed under each section above it):** the delta answers first with one line for each section (its number and heading, how it reads, how many statements rest on it, how many are drawn under them); a section's list is asked for with `--rests-on`, as today, or the whole with the delta in full. Carried by cad-core-062.
4. **Accepted:** the public surface grown by two functions in each of cad-vocab and cad-engine, budgets raised with reasons; the two names the slice's grep still shows (a pinned text, and the rule that `briefs/` reaches nothing).

**The trial proper is open to the owner:** `briefs/proa.cad` is live, names v0.19, and is to be taken to v0.21 by the delta, in the app.

## The trial's first turn (2026-12-06), read by the sandbox: good reading, but not through the engine

The owner asked a new conversation to take him through the proa's delta, v0.19 to v0.21. Its answer: what changed in intent; what it does to the brief, statement group by statement group (the preference for twin-jointed inverts, the fold joints and the ama clamp go, the sockets stop turning, the limits move, the boards' one capability is now two, the spine and five more needs have no module); five places where v0.21 disagrees with itself; three rulings it needs before the brief can move (which set of figures, the sailing width, the seat pod).

1. **It did the owner's method:** delta, impact, and what must be ruled before any change is made. It did not edit the brief. It found faults in the V&S itself, which no engine check would.
2. **It did not ask the engine for the delta.** "I couldn't run `check-brief.sh --against` here (no cargo in this shell)"; its counts are lifted from the cad-core-061-R1 receipt and its mapping of statements to changes is its own reading. The cause, as far as the sandbox can establish it: the app's `cad-mcp` was started at 19:42:47 on 2026-12-06 and the binary carrying `against` was built at 19:43, a minute later; so the server that conversation had knows modules, sources and `realise` (the sandbox called it and it answered today's brief) but not the delta. The AI then reached for the command in a shell that has no toolchain.
3. **Correction.** The sandbox first wrote here that the app was running the binary of 2026-12-03, on the strength of a tool description held in its own session since that day. That was wrong and is struck: the description was the sandbox's stale copy, not the server's. The fault that remains is narrower and still real: a server one build behind, and nothing to say so.
4. **Wanted (candidate, small):** the server says which build it is (the commit it was built from), and the instructions tell the AI to check that against the repository before a first reading or a delta, and to say so when the server is older than the brief it is given.

## Owner's rulings (2026-12-06) on the trial's three questions

Owner: "1 where v&s disagrees with itself the v&s must be corrected before anything else 2 - go with 24 7inch 3 seat pod is a feature that is needed but undefined".

1. **A V&S that disagrees with itself is corrected before anything else.** A rule of the method, not of the proa alone: no brief is moved against a V&S whose sections contradict each other. For the proa's v0.21 that is the five places the trial listed (the 36 ft figures left in sections 2 and 3, the reference to a width budget 4.1 withdrew, the ama board with no row in section 3, the mast step, the open questions not marked superseded). To be carried in the AI's standing instructions.
2. **The proa's sailing width is 24 ft 7 in** (7.493 m), the beam study's figure. It goes into the V&S with its revision row, and the brief's limit follows.
3. **The seat pod is needed and not yet defined.** It stays in the design; its size and what it carries are open. In the brief that is a part whose envelope is `?`.

These are the proa's, so they are made in the proa's V&S by the trial's conversation with the owner, not by the sandbox or a build session.

## The proa's V&S corrected to v0.22 (2026-12-06), on the owner's say

Owner: "so correct the v&s - then issue new prompt"; then, to the two things the sandbox could not settle: "1 - yes 2 the beam frames - that is an opeing spacing - when we work the stress then they will be changed".

Done by the sandbox in `docs/eop/EOP-VS-PROA-001_v0.22.md`, on top of the trial's v0.22 in progress (`dbd1fe5` and the commit carrying this note): the sailing width 24 ft 7 in overall, the lee pod inside it; the seat pod needed and not yet defined, with its row; sections 2 and 3 brought to the 39 ft figures of section 9, by the V&S's own rule that those supersede; the ama board's row; the mast step shown open; the withdrawn width budget's reference removed; questions 6, 9, 10, 13 and 16 marked superseded; the beam frames' ±2.5 m recorded as an opening spacing, set when the stress is worked. cad-core-062 issued with the two additions of the day (the server names its build; a V&S that disagrees with itself is corrected first).

## Finding (2026-12-06, the trial's new conversation): the engine's instructions do not reach every conversation

A new conversation, reaching `cad-mcp` through the app's link to the owner's Mac, reported: "cad-mcp's instructions for conducting a design from a brief did not reach this session; I only have the tool descriptions." The sandbox's own session is linked the same way and has never been given them either. A server's instructions are delivered to a conversation in the app itself; over the link only the tools and their descriptions are.

So the ruling that the engine carries the AI's conduct (cad-core-053) holds for one kind of conversation and silently not for the other. Wanted: the conduct reachable as a tool's answer, and the description of each tool that reads a brief saying to read it first. Tool descriptions reach every conversation.

Also seen: the app had not been quit (its process dated from 19:42:45), so the server was still the build before the delta's. The stop clause in the trial's prompt caught it twice.

## Rulings on cad-core-062 (2026-12-06) — the delta's sections; the server names its build; the conduct by a tool: closed

Receipt read; check-item green on its one run (138 s); no recorded fact or appendix changed; no halt. `4.2a` is a section; a revision row no longer changes section 10; the delta answers one line a section (1,972 bytes for the platform against v0.22); the server names the commit it was built from; `conduct` answers with the whole of the instructions, and `check`, `build` and `render` begin by saying to call it.

1. **Where a section ends: the session's reading stands.** A numbered child ends its parent's own text; a change in 4.1 is a change in 4.1, not in 4.
2. **"Compare the build with the repository's latest commit" is wrong as the sandbox wrote it,** and the session said so without rewording it: any later commit, a receipt or a ruling among them, makes a current server read as behind, and the AI is told to stop. Corrected in cad-core-063: the server itself says whether it is behind its source (the latest commit under `crates/`), and the conduct tells the AI to read that, not to compare commits.
3. **Until then the sandbox rebuilds the binary after this ruling is committed and commits nothing more before the owner restarts the app,** so that the build and the latest commit are the same.
4. **Slice 2's tests written after its code:** said in the receipt; accepted this once for a summary of an answer already pinned.
5. **Accepted:** the cad-mcp surface at 16 for `conduct`; the count of tool names in the conduct text. `docs/zed-context-server.md` saying "Ten tools" is corrected in cad-core-063.

## Rulings on cad-core-063 (2026-12-07) — the server says itself whether it is behind: closed

Receipt read; check-item green on its one run (99 s), 0 facts differ; no halt. `conduct` adds one line under the build line: current; behind its source (a commit under `crates/` not in the build); a newer build on disk; or cannot tell, with the reason. Each answer in 10 ms or less; the server reads the repository's history and writes nothing. A commit that touches nothing under `crates/` never makes it behind, so a receipt or a ruling no longer stops a conversation.

1. **Deviations accepted:** the comparison's tests in `server.rs`, not `tests/stdio.rs`, to keep the public surface as it is (the owner's rule on `pub`); the wording test green from the start; the `stdio.rs` edits not seen red.
2. **The instructions sent when a client connects carry the build line only;** how the server stands is said by `conduct`, when asked. Right: it changes while the server runs.
3. **The sandbox no longer rebuilds after a ruling unless a session has left the binary behind its source;** `conduct` says which.

The trial has, as of this ruling, the whole of the app as ordered since 2026-12-02: the picture, the engine reachable, the conduct reaching every conversation, modules and capabilities, public connections, sources, the delta, and a server that says when it is stale.

## Owner's ruling (2026-12-07): a session reads no store of its own

Owner: "widen agents". AGENTS rule 18 now forbids reading a private store of notes as well as writing one. A session's knowledge of the work comes from its prompt, the files the prompt names, and the repository.

## The V&S reviewed and brought to v0.3 (2026-12-11), on the owner's say

Owner: "the V&S has been updated recently - but review it and remove inconsistencies". Done by the sandbox in `EOP-VS-CAD-DSL-001`, prose only; every appendix `--check` passes after it.

Read and corrected: the header, Intent, "Design intent: three levels, two translations" (whole), the lexicon table, the MCP tools table, Open decisions, the T8 row of the tranche table, and Status. What was wrong: the brief's words called proposed when seven exist; the lexicon counted 85 with `realise` missing; the worked example and the pointer to the proa's V&S speaking as if the 8 m boat were current; the tools table listing seven of twelve tools; Q13 not listed as ruled and Q3, Q4, Q5 shown open though settled by construction; the status saying no brief word exists and the app unbuilt; "node" in the brief's text. What was missing and is now said, each with the owner's words: public and private, modules and capabilities, what each statement rests on, a changed V&S, the app.

Not read in this pass, so not vouched for: Vision, the laws and the layered architecture; the substrate findings, the state model, the board, selection, the periodic table, planning and the DAG requirements; Scope beyond the T8 row, Coverage and Testing; "How this is built" to "The journal as oracle".

Left for the owner: Q6, Q7, Q10 and Q11 have no ruling recorded; the living copy (a claude.ai artifact) is at v0.2 and is now marked as behind the repository file.

## Ordered (2026-12-11): Fusion 2707.1.23 adopted, or its differences read (cad-core-064)

Owner, asked what remains for build sessions: "ok - so any work for zed?". Fusion updated itself from 2706.1.17 to 2707.1.23 (found by cad-core-061, 2026-12-06); the Fusion record and `shared_facts.rs` are at 2706.1.17, so nothing can be re-recorded on Fusion. Law 13's own test: every corpus is built on 2707.1.23 and compared with the 2706.1.17 record before any baseline moves. No difference: the new version is adopted. Any difference: nothing is adopted, and the differences are the receipt, for the owner to read.

The order after it, each waiting on what is said beside it: the T8 exit (on this); `require`, entry first (nothing); the draughting pack, entry first (the owner naming one part of the 39 ft boat whose form and process are settled); arithmetic on named values and a statement that stands as of a version (nothing; small).

## Ordered (2026-12-14): `require`, entry first (cad-core-065)

Owner: "ok lets pick up the work in zed". cad-core-064 (Fusion 2707.1.23) stands as issued on 2026-12-11 and has not yet run. Beside it, and touching nothing it touches: the entry for `require`, the brief's verb ruled on 2026-12-02 and not built. It measures and proposes, and builds nothing: every requirement the two products' V&Ss state, sorted by whether the engine can test it today, could with a condition it lacks, or cannot without loads (Q15); then the form of the statement and of its conditions.

## Rulings on cad-core-065 (2026-12-14) — entry: `require`: closed, option A

Receipt read (`receipts/inbox/cad-core-065.md`); nothing built, no gate, as ordered. The sort accepted: of 66 requirement rows in the two products' V&Ss, about 26 are testable by what the engine measures today, 7 want a condition it lacks, 25 need loads or a trial, and 16 are not requirements on the thing.

**Option A is taken:** the condition is a named value on `require`, one statement to one verdict: `require proa.ama :locked-to proa.main-hull :when sailing`. The names are put to the owner: `:locked-to`, `:clear-of` (with `:by` for a least gap), `:bears-on`, `:needs`, `:says`.

1. **OQ1, trials: yes.** A requirement whose referee is a sea trial or a prototype test is `:needs trials`, beside `:needs loads`; each reads "not yet testable: needs ...", is refused beside a condition, and is never met. The brief records what is required whether or not the engine can judge it; that is the point of the verb.
2. **OQ2: the first build item lands** the verb, `:needs` and `:says`, and three conditions judged from boxes with no kernel: `:locked-to`, `:clear-of`, `:bears-on`. A loop reads "not yet testable", never met. `:nothing-below` lands with the first design that has a state aground. Judging on a build, in place of T8.7's hand-written tests, adds rows to the platform's recorded facts on both kernels, so it is its own item after cad-core-064.
3. **OQ3: mass and volume are `limit` with a unit,** their own item after this.
4. **OQ4: through a motion is judged at the states drawn;** the engine stepping a state is a later item.
5. **OQ5 (a measure's end at a centre or an axis) and OQ6 (a waterline, a keep-clear zone, an occupant, a capacity): each lands with the design that first needs it.**
6. **The condition is not `:rests-on`,** which says what a statement rests on; `:bears-on` is right.

## Rulings on cad-core-064 (2026-12-14) — Fusion 2707.1.23 adopted: closed

Receipt read. The add-in reported 2707.1.23; all 120 designs of the three corpora were built on it from the source as it stands (750 s) into a record of its own; 20,082 facts compared with the 2706.1.17 record, 0 differing, byte for byte, the run cache off. The profile probed again live: `fusion_loop` 36 of 36, cad-fusion 5 of 5, the census over its 60 designs; the API probe the same 47 types, 9 members added, none named by the source. Adopted in `11975a0`; FreeCAD's record unchanged. **Law 13 tested a second time, by the kernel moving itself: nothing the corpus can see changed.**

1. **OQ1: "measured on 2706.1.17, held on 2707.1.23".** The V&S's findings prose keeps where a thing was measured and gains where it has since held; the v0.3 status line is corrected. By the sandbox, once cad-core-066 has left that file.
2. **OQ2: yes,** the README's second-substrate paragraph is restated from the record, at the T8 exit.
3. **OQ3: they stay.** A comment that says where a fact was measured is a record, not a pin.
4. **OQ4 (Fusion 21% slower, the machine not quiet): noted, not chased.**
5. **check-step left every touched path unmapped** and ran none of the tests the change bore on; the session ran them by name. The impact map does not know `conformance/` or `substrate/`: mended at the T8 exit.
6. **check-item run on a clean worktree** because another session's uncommitted work was in the main tree: right, and the red in the main tree was that session's, not this item's. The commit made from the index because git will not commit an already deleted path by name: accepted.

Next: when cad-core-066 has landed, the T8 exit.

## Rulings on cad-core-066 (2026-12-14) — `require`, from boxes: closed

Receipt read; check-item green on its one run (132 s; 1,218 tests), 0 facts differ over 120 designs; no halt. `require` is the brief pack's eighth word and the lexicon's 87th: `:needs loads` or `:needs trials` with `:says`, recorded and never met; `:locked-to`, `:clear-of` (with `:by`) and `:bears-on`, judged from boxes with a limit's three verdicts; shown beside the limits, side by side across alternatives, in a sheet's notes, in the sources line and the delta.

1. **OQ1: yes.** `:says` may stand beside a condition: the designer's own words for what is required, carried and not read into. Carried by the next item that touches the word.
2. **OQ2: not met, as built.** Locked means no freedom between the two; a slideway is a freedom in every state. This is the other side of the ruling of 2026-12-05: what a slideway carries is judged where it stands, and it is not locked.
3. **OQ3: later,** with the design that needs a part bearing on a side face.
4. **Deviations accepted:** the lexicon's and checker's tables, the new type for `:needs`, and `brief_words.rs`, none of them on the prompt's list and all of them needed; one test written after its code and said so.
5. **`require ... :when` must name a declared state and `limit ... :when` need not:** the stricter is right, and `limit` is brought to it by the next item that touches the word, if no brief in the repository breaks.

The V&S brought up to both items of the day by the sandbox: the status (87 words; Fusion at 2707.1.23, measured on 2706.1.17 and held), `require` as built, the T8 row.

Next: the T8 exit (cad-core-067).

## Pushed (2026-12-14), on the owner's say

Owner: "can you push?", then, shown that the repository is public and what 717 commits would publish (the engine, the V&S and dispatches with his words, the proa's and the lathe's V&Ss, every receipt), "push". The sandbox pushed `main` to `origin` at `606243a` (`30afbd6..606243a`). No tag: T8 is not exited, and the tag is the owner's at the exit. Sessions still never push (AGENTS); a push is the owner's, or the sandbox's on his word each time.

## Owner's ruling (2026-12-14): a session pushes on a green gate

Owner, after the first push: "ok - change that - they can push on sucessful test run". AGENTS rule 19: when the item's own `check-item` (or `check-exit`) has passed and the receipt is committed, the session pushes `main` to `origin` and says so in the receipt. Not on a red gate, a gate not run, a halt, or a tree holding another's work; never forced, never a tag, never another branch. "Do not push" is struck from rule 15, and prompts no longer carry it. An entry item, which runs no gate, pushes nothing; its receipt goes up with the next green item.

## Rulings on cad-core-067 (2026-12-15) — the T8 exit: closed; T8 exits

Receipt read (`receipts/inbox/t8-exit.md`, `ebeb4a9`). `check-exit` green on its one run: 13 stages, none failed; 1,272 tests; Fusion 2707.1.23, 120 designs, 0 facts differing; FreeCAD 1.1.4, 0 facts differing over three corpora and every design byte-identical over three builds; 5.1 million fuzzed inputs, 0 panics; the differential 0 contradicted. The four mends landed (`3649b1d`); the public surface narrowed and not widened (`1b38902`: cad-engine 68 to 66, cad-vocab 129 to 128; `api::brief` not split, since a split needs a new public name).

1. **The timings of this run are not evidence:** the Mac slept on battery for sixteen hours inside it. The facts are, since no time is compared. One tollgate per Mac, on mains, is the standing rule and was not kept; the owner's to note.
2. **Not pushed, rightly:** the prompt said so, and rule 19 says not while the tree holds another's files. A prompt no longer says it.
3. **`brief_words.rs` edited outside the paths:** needed by the stricter `:when`; accepted.
4. **Left for the owner:** README line 23 (his draft line) says 79 words where there are 87. The tag is his.

**T8 is exited.** What it leaves carried is in the receipt's list; the first of it, by the owner's word of this day, is the known unknown (V&S Q16).

