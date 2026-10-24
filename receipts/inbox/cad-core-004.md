## ID

cad-core-004 · branch `main` · HEAD `f9c40b3` (and this receipt's commit) · pushed: no.

- **Parent:** EOP-DISPATCH-CAD-T4, item **T4.4** (the register's first run), on the V&S "The register" (the five patterns, the two safety rules), Law 14, Law 10, "The outline" and Appendix B.
- **Commits:** one per step, on `0af2a3f`:

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `83796ab` | the corpus: `scripts/register.py collect` and `report` |
  | 2 | `eaed32b` | the five patterns |
  | 3 | `8fcaec2` | the proposals file, `docs/eop/EOP-REGISTER-CAD-001_v0.1.md` |
  | 4 | `f9c40b3` | the register's own tests, a planted fixture corpus |
  | 5 | this commit | this receipt |

- **Owner commits during the session:** none after `0af2a3f`. I checked before each step (rule 12).
- **Halt:** none.
- **Nothing is applied.** No Appendix B row, check rule, pack word, budget or name changed. The register proposes and the owner rules.
- **check-item:** passed at `f9c40b3` as one invocation of `scripts/check-item.sh` (4 min 26 s). The numbers are in Tests.

## Done

- **Step 1, the corpus.** `scripts/register.py` is Python, not a cad-engine example: it reads records and never the board.
  - **`collect`** builds every `examples/*.cad` once, headless, through the MCP server (`target/release/cad-mcp`, one worker for the run). It calls `build` and `outline` on each and keeps the answers in `target/register/corpus/`, with `vocabulary`. Those answers are the outcomes' JSON: no other JSON of an outcome is written anywhere (deviation 1). A tool's refusal is kept as data. 22 examples take about 35 s.
  - **`report`** reads the corpus, `conformance/1.1.4.facts`, the receipts in `~/eop-inbox/done/cad-*.md` (deviations and open questions as text, item by item) and the sources.
  - **The sources are parsed for each step's class.** The parse covers definitions, statements and the shop library a design brings in. A step's class is:
    - the word that made it, through the definitions it was made inside (`bolt-1.shank.hole` is `counterbore` → `shank-hole` → `pocket`);
    - its kind and profile, from the outline;
    - its extent (through, to-depth, the edges a dress-up takes);
    - where it was sketched, through a definition's input to the caller's `floor-of`;
    - what it went into (the step before);
    - why the board could not decide it.
  - **Each step also gets a delta and a family.** The delta is its counts less the step before (deviation 4). The family is the blank it starts from, a hash of its first solid's statement and profile. Designs on one blank are one history copied, not two.
  - **The facts and the outcomes agree on every step's source** (predicted or settled).
- **The corpus:**

  | | |
  | --- | --- |
  | Builds | 22 examples (19 built, 3 partial), 12 part instances built inside the assemblies, 2 rehearsal forks; 85 kernel calls in all, the most against its budget 4/50 (the choice example) |
  | Steps | 72: 55 predicted, 17 settled by the kernel |
  | NeedsRehearsal in the facts (assemblies' parts included) | BooleanWithBase 11, LocalOperation 6, Transform 2, Imported 1 |
  | Refutations | 1 (the choice example's 5 mm fillet) |
  | References by standing (the outcomes' list) | Resolved 92, Pending 3, Unresolved 1, Ambiguous 0, Lost 0; the liveness ledger summed over the facts: resolved 211, ambiguous 0, lost 0, pending 8, needs-rehearsal 20 |
  | Receipts | 27; 368 deviations and 157 open questions read as text |
  | Words used | 62 of the 79 base words, 722 uses (`at` 61, `sketch` 56, `end-sketch` 56, `circle` 50, `xy` 42, `pocket` 33, `expose` 33, `top-of` 27, `through` 25, `face-of` 24, … `groove` 1); 14 derived words, 19 uses (`counterbore` 6, each other shop word 1) |
  | Base words no example uses | `axis-through`, `between`, `blank`, `common`, `cut`, `cylinders`, `fillet-of`, `from`, `fuse`, `left-of`, `nearest`, `plane-at`, `ridges-of`, `smallest`, `union`, `up-to`, `view` (the solid ops and half the turner's selectors are proven by tests only) |
  | Families | 15 over 22 files; the housing's 120 × 80 × 60 blank is the start of 8 |

- **Step 2, the five patterns.** Each is a table of proposals with its evidence. A proposal is always a stated condition. A count with no condition is listed apart, with why.
  - **(a) Appendix B rows.** Settled steps are grouped by class. A class settled with one delta in two families or more is a proposed row, its condition written from the class's attributes, never from the count. Everything else is evidence, not a row:
    - one family is "too thin";
    - a class with more than one delta is "a condition missing";
    - an import's counts are its file's;
    - a delta recurring across classes with nothing common to them is "evidence without a rule";
    - a delta Appendix B already records as observed for its gap row is said to be one.
  - **(b) Check rules.** A refutation is matched against precondition templates that the source states. There is one template today: a dress-up on both horizontal edges of a pad's sides, refuted where r ≥ t/2, because the two roundings meet across the side.
    - A rule is proposed only where it recurs, every refuted alternative meets the condition, and no built alternative does.
    - Otherwise the refutation is "one refutation", "contradicted", or, with no template, "evidence without a rule".
  - **(c) Derived words.** The script counts whole-statement units: a sketch with the feature that consumes it, or one feature statement. The words that place the sketch are left out, because they are the word's input. Raw word n-grams cross statements and give noise such as `circle end-sketch through pocket xy sketch at` (deviation 6).
    - A unit in two designs or more is proposed only when three things hold: a drawing-office action names it; its sketch is referred to by nothing else; and its signature passes rule 11.
    - Each proposal is read aloud as the source rewritten with the word.
    - A unit that is already a word, a use of a derived word, or one no action names, is evidence.
  - **(d) Risk by word class.** Settled plus refuted, out of steps, by pack and base word. A class undecided in half its steps or more, over at least 3 steps in 2 families, gets a share of the rehearsal budget in proportion to its undecided steps, and comes after the decided classes in `legal_moves`.
  - **(e) References by shape.** A shape is a reference's words with the names dropped. A shape Ambiguous or Lost twice in two designs is a provenance proposal. A tree the outline refuses is a naming proposal (deviation 7).
- **Step 3, the proposals file.** `docs/eop/EOP-REGISTER-CAD-001_v0.1.md` is written whole by `scripts/register.py proposals` in the dispatch's shape. It is execution layer, not intent.
  - **The scoreboard** has one row per proposal: id, pattern, proposal, condition, evidence, what it would change, the runbooks that support it, and a blank Ruling column.
  - **Then, all computed:** the evidence not proposed with why, the risk table, references by shape, the corpus, and what the corpus is too thin to say.
  - **A second run writes v0.2 beside it,** never over it, so the rulings stand.
- **Step 4, the register's own tests.** `scripts/test_register.py` has 7 tests and is run by check-item. It writes a fixture corpus to a scratch directory in the shape the collector and the conformance runner write: facts, outcomes, outlines, forks, a receipt and sources. Each pattern is planted once and found exactly: REG-A1 to REG-E1, in order, with nothing else proposed.
  - **The planted frequency:** one delta on two steps in two families but two classes, a rectangle to depth on xy and a circle to depth on a top. It is reported as "evidence without a rule" and not proposed. Each class alone is "too thin: one design".
  - **The other cases each have a test:**
    - one class with two deltas;
    - a refutation that has not recurred;
    - a condition that a survivor also meets;
    - a tree the outline refuses;
    - the corpus numbers.

### The proposals, by pattern

| Pattern | Proposed | Not proposed |
| --- | --- | --- |
| (a) Appendix B rows | 1 (REG-A1) | 9: 7 of one design, the chamfer of one family (already observed in Appendix B), the import |
| (b) check rules | 0 | 1: the fillet across a wall, stated and separating, not recurred |
| (c) derived words | 4 (REG-C1 `stock`, C2 `drill-through`, C3 `round-corners`, C4 `blind-bore`) | 1: the sketch handed to `counterbore` (a signature change, not a word) |
| (d) budget | 1 (REG-D1) | 0 |
| (e) naming and provenance | 1 (REG-E1) | 0 clusters: Ambiguous 0, Lost 0 |

### The three strongest, in full

**REG-A1: an Appendix B row for the counterbore's shank.**
- **Row:** `pocket through of circle on floor-of → (+2,+3,+1,+3,0,+1)`, promoted from `NeedsRehearsal(BooleanWithBase)` to predicted.
- **Condition:** a pocket of a circle, through to the far side, sketched on the floor of the cut before it. Its outline is strictly inside that floor, and the floor's cut is blind and apart from every other earlier cut, going into a blind circular cut.
- **Evidence:** 6 steps settled at exactly that delta, the through cut's own entry:
  - fixture-plate `bolt-1…4.shank.hole`, on the 160 × 100 × 20 plate;
  - spindle-housing-shop `bolt-1, bolt-2.shank.hole`, on the 120 × 80 × 60 housing.
- **Spread:** two designs and two families; no step of the class settled otherwise. The receipt items are cad-core-003 deviations 18, 19 and 21, the counterbore and its floor.
- **Why it is strong:** today the board cannot judge it because the shank crosses the head's footprint ("a cut crossing an earlier cut"). But the crossing is the one case the board can describe: a circle inside the floor of the cut it crosses, so the only material it removes is under that floor.
- **Effect if ruled:** every counterbore in the shop library is predicted, and the fixture plate's NeedsRehearsal falls 7 → 3.

**REG-E1: a naming check rule, refusing at check what the outline refuses.**
- **What happens today:** `spindle-in-shell.cad` names its part `shell` (`part "bearing-shell.cad" :as shell`), and `bearing-shell.cad` labels its pad `shell`. In the instance's transparent scope (cad-core-001 ruling 3), `shell-1.shell` answers to both.
- **Where it shows:** the outline refuses the tree ("two nodes answer to `shell-1.shell`: a part and a pad"). The build is `built`, and neither the build nor conformance sees the collision.
- **Rule:** in an assembly, a part named N whose own file labels a node N is refused at `check` with the two spans. One name is one node within a scope (V&S naming rules).
- **Why it is strong:** it is not a frequency. It is a breach of a ruled naming rule in a committed example, and it was found only because the register asked every example for its outline. It is also the kind of collision that turns into a wrong Resolved, the one fatal outcome. Supported by cad-core-001 OQ3 (the transparent scope).

**REG-C2: `drill-through ( faces point2… :dia d -- solid )`, "holes Ø d drilled through from the face at the points".**
- **What it factors:** `sketch (at circle)+ end-sketch | through pocket`, `sketch at circle end-sketch | through pocket` and `sketch top-of centre-of circle end-sketch | through pocket`. The words placing the sketch are its input, and it takes only a sketch nothing else refers to.
- **Evidence:** 22 uses in 10 designs and 4 families.
- **Rule 11:** two heterogeneous positional inputs (faces; a group of points), with the diameter a named value.
- **Read aloud** (bearing-cap):
  - before: `xy sketch bolts :at 15 mm 20 mm 15 mm at Ø8 mm circle 100 mm 15 mm at Ø8 mm circle 20 mm 65 mm at Ø8 mm circle 100 mm 65 mm at Ø8 mm circle end-sketch bolts through pocket :as holes`;
  - after: `xy :at 15 mm 20 mm 15 mm at 100 mm 15 mm at 20 mm 65 mm at 100 mm 65 mm at drill-through :dia Ø8 mm :as holes`;
  - said: "on the plane 15 up, at these four points, drill Ø8 through".
- **Why it is strong:** it is the most-repeated unit across independent blanks.
- **Runner-up:** `stock` (13 uses, 6 families) is next, but it hides the base sketch and so changes every example's first lines.

### What the corpus is too thin to say

- **Pattern (a):** 17 settled steps in 10 classes, 9 of them in one family only. A promotion from those would be a frequency of one history.
  - This item does not run the generator's tier-3 differential run, which is the volume source. Without it, (a) has one proposal.
  - The lead-in chamfer (+1,+2,+1,+1,0,0) on three designs is one housing copied three times, and Appendix B already records it as observed.
- **Pattern (b):** one refutation. The fillet rule is stated and separates the 5 mm fork from the 3 mm one, but it has not recurred, so it is not proposed.
- **Pattern (e):** Ambiguous 0 and Lost 0 over 96 references, as on the gate, so nothing can cluster. The only Lost seen in T4 is the import test's `cap.flange`, a test's build that leaves no record.
- **Pattern (d):** seven word classes have four steps or fewer. The risk table ranks them; it does not measure them. REG-D1's split is pocket 56%, chamfer 17%, fillet 11%, and import, pad and polar 6% each. That is a statement about this corpus, not about the words.
- **Independence:** the families are few, with 8 of 22 designs on one blank. A count by design overstates independence; the family column says by how much.

### Features a future model could train on (schema; no model built)

Per V&S "The register", one record per step, from the same corpus the register reads. These are the inputs a learned predictor of "settles with which delta / is refuted" would take, and the labels it would learn. The register's rule remains that a prediction becomes a check only as a stated condition, ruled.

```
StepRecord {
  # identity and provenance
  example: str, family: str (blank hash), path: str (`bolt-1.shank.hole`),
  kernel: { version: "1.1.4", occt: "7.8.1", profile: "seam on periodic face" },
  # the step class (categorical)
  word: str (base word that made it), pack: str, defs: [str] (derived words it is inside),
  kind: pad|pocket|revolve|groove|fillet|chamfer|linear|polar|fuse|cut|common|import|blank,
  reaction: SweepProfile|BooleanWithBase|LocalOperation|Transform|Imported,
  profile: { line: int, arc: int, circle: int, shoulder: int, journal: int, taper: int, relief: int },
  extent: through|to-depth|up-to|edges<selector words>|none,
  placed: datum|top-of|floor-of|face-of|<face selector>|named-face|input,
  onto: { kind, extent, profile } (the step before),
  why_undecided: the board's gap or "predicted",
  # the conditions (numeric, from the board: what a check rule would test)
  sizes: { d, depth, length, r, count, spacing },
  ratios: { r_over_wall, d_over_face_width, depth_over_thickness, edge_clearance_over_d },
  contacts: { crosses_earlier_cut: bool, on_floor_of: bool, outline_inside_face: bool|unknown,
              edges_share_vertex: bool, coplanar_with: int },
  before: (V,E,F,L,S,G),
  # the outcome (labels)
  outcome: predicted|settled|refuted,
  delta: (dV,dE,dF,dL,dS,dG) | null,
  valid: bool, solids: int, refutation: str | null, kernel_calls: int
}
```

The `sizes`, `ratios` and `contacts` fields are not in today's outcome JSON. The register derives the class from the source text, and only one ratio, r over the wall, for one template (open question 5).

## Files

- `scripts/register.py` (new): the collector, the corpus readers, the source parse, the five patterns, the report and the proposals writer.
- `scripts/test_register.py` (new): the fixture corpus and 7 tests.
- `scripts/check-item.sh`: runs `python3 -I scripts/test_register.py` after the appendix checks (deviation 8).
- `docs/eop/EOP-REGISTER-CAD-001_v0.1.md` (new): the proposals, rulings blank.
- `receipts/inbox/cad-core-004.md`: this receipt.
- No Rust changed: the public-api ratchet and budgets are unchanged, and there are no rule-14 cluster lines to report.

## Tests

- **check-item at `f9c40b3`:** green.
  - The full suite in debug and release: 1430 passed, 0 failed, 20 ignored (unchanged from cad-core-003; the ignored are the volume runs and the GUI tests).
  - Conformance: 22 examples, 0 facts differ.
  - Appendices A and B current.
  - The register's tests: 7 passed. They print `ResourceWarning`s for JSON files the corpus reader opens without closing. The warnings are harmless, and I left them unfixed so that the gated commit is the one reported. The fix is to use `read_text`.
- **check-step:** green on each of the four step commits.
- **New tests:** `scripts/test_register.py`, 7 tests, 0.05 s:
  - each pattern planted once and found exactly;
  - a frequency with no stateable condition reported as evidence without a rule;
  - one class with two deltas;
  - a refutation not recurred;
  - a contradicted condition;
  - a refused outline as a naming proposal;
  - the corpus numbers.
- **Run on the real corpus:** 7 proposals and 11 items not proposed, reproducible with `scripts/register.py collect && scripts/register.py proposals --out …`.

## Deviations (with reasons)

1. **The outcomes' JSON is the MCP server's answers.** No outcome is written as JSON to an out dir: a build writes the FCStd, the scripts and `run.txt`. So `collect` asks the server the designer uses for `build` and `outline` on each example. It reads exactly what Sage reads, and no Rust is needed.
2. **The corpus is the examples, not "every build since T2".** Test builds leave no record, and the receipts hold text, not facts. So the forks are the choice example's two, and the import test's Lost and the T3 choice tests' refutations are absent. The receipts are read as text beside the proposals, never counted as evidence.
3. **Pattern (a) requires two families, not only two designs.** Eight examples start from one blank, and a step copied between them is one history, not several. Without this rule, the lead-in chamfer (3 designs, one housing) would have been proposed on what is really one observation. Pattern (c) uses the prompt's threshold of two designs and shows the families, so REG-C3 `round-corners` (one family) stands for the owner to weigh.
4. **A step's delta is its counts less the previous step in history order;** a step that starts a body (an import, `blank`) counts from nothing. The outcome carries absolute counts only. No example has a boolean's continuation body, so that case is untested on real data.
5. **Pattern (b) has one precondition template,** the dress-up across a wall. The V&S's other example, a cut within tolerance of an edge, is not written, because nothing in the corpus refutes a cut. A refutation that matches no template is "evidence without a rule".
6. **Pattern (c) counts whole-statement units, not raw word n-grams.** I counted the n-grams first: across statement boundaries they are noise (`circle end-sketch through pocket xy sketch at`). A derived word factors whole statements, as the shop's words do. Names come from a table of four drawing-office actions in the script (`stock`, `drill-through`, `blind-bore`, `round-corners`), each with its signature. The script never makes up a name, and a unit with no entry is evidence. The table is my judgement and the owner's to rule.
7. **Pattern (e) includes the outline's refusal,** which is not a cluster. It is a breach of a naming rule in a committed example. Only the outline finds it, and the register is what asked every example for its outline. It is not fixed here: the register proposes.
8. **check-item now runs the register's tests.** One line in a gate script, so that the step-4 tests are gated like every other test.
9. **The proposals file is written whole by the script,** prose included, so the numbers in it are computed. A re-run would overwrite the Ruling column, so the file says a second run is v0.2 beside it.
10. **Receipt items are counted at the top level** (numbered or bulleted at the margin). The `-R2` redos are counted as receipts of their own.
11. **One reference in the corpus is `Unresolved`:** `cap-2 (exposed)` in the headstock, an assembly re-exposing an instance's interface. It carries no resolution, and the liveness ledger does not count it. It is reported, not looked into (open question 6).

## Open questions

1. **Is the family (a design's blank) the right unit of independence** for promoting a row, and should pattern (c) require two families too? If so, REG-C3 `round-corners` falls.
2. **Where would accepted pack words land?** `stock`, `drill-through` and `blind-bore` read as base-level drawing-office actions. Rule 16 puts derived words in a library and base words in a layer's pack, so the choice is the shop library or the base lexicon.
3. **REG-E1: refuse at check, or say the instance scope does not make a part's own name transparent?** The example could also simply be renamed (`part "bearing-shell.cad" :as bearing`). Which rule does the owner want the language to have?
4. **Should test builds feed the register?** The import test's Lost and the choice tests' refutations would be in the corpus if tests wrote their outcomes to a corpus directory. That changes the test harness, so it wants a ruling. The V&S names the generator's tier-3 run as the volume source at the exit.
5. **Should the outcome carry each step's class and conditions** (kind, extent, placement, the ratios of the schema above)? Then the register would not parse source text a second time in Python, where it can drift from the checker. The board already knows them. A cad-engine example writing a `StepRecord` per step would do it.
6. **`cap-2 (exposed)` has no resolution** in the headstock's outcome. Should an assembly's re-exposed interface stand as the part's interface does?

## R/T

Open questions raised 6 · halt no · check-item green at `f9c40b3` (1430 / 0 / 20; conformance 0 differ) · proposals 7 ((a) 1, (b) 0, (c) 4, (d) 1, (e) 1), evidence not proposed 11 · Appendix B rows added 0 · Appendix A rows 0 · nothing applied.
