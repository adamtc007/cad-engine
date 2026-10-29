## ID

cad-core-029 — **T7.5, the machine whole** (EOP-DISPATCH-CAD-T7 v0.1, the T7.5 row; "Rulings on cad-core-027-R4" OQ3, "Rulings on cad-core-028" OQ2–OQ7; standing rulings 1–7).
- Branch `main`, from `ea0e313`. Not pushed, signed or tagged. Fusion is parked.
- **A STOP at the box after step 1.** Steps 0 and 1 are landed; steps 2–7 are not started. By my clock each of steps 0 and 1 ran past its 20-minute box: step 0 about 28 minutes (the four-variant build is two minutes cold, and I ran it three times: red, the name clash, green), step 1 about 27 minutes (ten of them lost to a stray `cat >` in a shell command, which waited on stdin; it looked like a hung kernel test until I found it). I stopped at the end of step 1, re-recorded conformance and ran check-item once, as rule 3 asks before a receipt. The owner says "go" for -R2.
- No new word in this receipt: the lexicon stays **84**. `finish`, `datum-mark` and `note` are step 4's, and were not reached.
- check-item: **green on its first run, 97 s.** Conformance: 0 facts differ in T6 (48 examples) and in the toolroom corpus (38).

## Done

| Step | Commit | What landed | Red, then green |
|---|---|---|---|
| 0 | `8d3926c` | **The kernel budget is per variant build** (028 OQ3): each variant spends 200 calls of its own (`Budget::begin_variant`, the calls counted from where the variant began), and the design's total is reported beside it: `BudgetFacts::total`, the conformance fact `kernel_budget.design` (only on a design of variants, so no T6 fact moves), MCP `kernel_calls_design`. **The margin warning** (027-R4 OQ3): `W0005 SupportMargin`. A carried centre of gravity outside the support polygon at a swept position is a warning naming the instance, the position and the margin, at the line that names the instance. It is never a refusal. **The cassette slot is merged into the machine.** The made file's variants are `centre` (QSM and centre: the reference), `die-head`, `large-wheel-grinder` and `small-tool-grinder`, at 92/200 each and 368 for the design. `cassette-slot.cad` is retired: its own header said it existed only because of the budget. Its test moved onto the made file. **The T7.4 figures moved into brief.cad** as `;; tbd A17 (cad-core-028 OQ4 ruled as guessed)`: `er25-taper-dia`, `er25-taper-angle`, `large-wheel-dressed`, `small-wheel-dressed`, `z2-travel-from`, `z2-travel-to`. lacking.cad keeps the T7.3 figures. | **Red** on the toolroom's own file: the four-variant made file run on HEAD's engine fails `RehearsalBudget 200/200` for both grinders (die-head 184, cumulative). `the_briefs_figures_are_in_brief_cad_alone` was red on `er25-taper-dia`. **Green** after. |
| 1 | `a260737` | **`inspect` as a move** (ruled 2026-10-29). `cad-mcp inspect <file.step>` and the MCP tool `inspect` give one answer: each body by name with its content hash, counts and genus, faces by kind (and each face's kind, parameters and identity), box, `bulging`, volume or `unmeasured`, and seams. No kernel runs and no word is added. cad-inspect's `InspectFacts` gains `hash`, BLAKE3 over the body's face identities in sorted order. It is kernel-neutral: another kernel's entity numbering or face order gives the same hash. **`import :hash "<blake3>"`** is a new optional slot. The check holds the pin against the named body's hash and refuses it by name, **C0083**: `the body \`rotor\` is 0371…, and \`:hash\` pins e7d6…: a bought part does not change under its filename; restore the file, or pin the body it now holds (\`cad-mcp inspect motor.step\`)`. A pin that is not 64 hex digits is refused the same way. `carrier-motor.cad` pins the stator. | **Red** on motor.step: `:hash` refused as a named value `import` does not take (`NamedValue`, `Unknown`). **Green**: `a_bought_part_pinned_by_its_hash_is_refused_when_its_body_differs`, `inspect_reads_a_step_files_bodies_with_their_hashes`. |
| — | `ab0fdee` | Conformance re-recorded, toolroom corpus. Details under Tests. | — |

## Files

- `crates/cad-engine/src/{cache.rs, build.rs, outcome.rs, conformance.rs, assembly.rs, library.rs}`: the per-variant budget, `BudgetFacts::total`, `kernel_budget.design`, `margin_warnings`, and each import's body hashes handed to the lexicon.
- `crates/cad-vocab/src/{problem.rs, lexicon.rs, check.rs, pack/import.rs, pack/feature.dsl}`: `ProblemKind::SupportMargin` (W0005), `Lexicon::add_import_hashes`, `pin_refusal`, the `:hash` slot.
- `crates/cad-inspect/src/inspect.rs`: `InspectFacts::hash`.
- `crates/cad-mcp/{Cargo.toml, src/answer.rs, src/server.rs, src/lib.rs, src/main.rs}`: `answer::inspect`, the `inspect` tool, `inspect_cli`, `kernel_calls_design`.
- Tests: `crates/cad-engine/tests/{toolroom.rs, import.rs, impact.toml}`, `crates/cad-mcp/tests/stdio.rs`.
- `examples/toolroom-lathe/`: `brief.cad` (A17), `lacking.cad`, `toolroom-lathe-made.cad` (the four variants), `carrier-motor.cad` (the pin); `cassette-slot.cad` deleted.
- `docs/zed-context-server.md`: the `kernel_budget` clause (per variant; `kernel_calls_design`).
- `docs/eop/EOP-VS-…md`: Appendix F, regenerated by `scripts/lexicon-appendix.py` (the `import` entry). This is generated material, not an owner edit.
- `public-api/{cad-engine, cad-vocab, cad-inspect, cad-mcp}.txt`; `public-api/budgets.txt`: cad-mcp 12 → 14, cad-vocab 83 → 84, each with its reason. `Cargo.lock` (cad-mcp → cad-inspect).
- `conformance/1.1.4.toolroom.facts`.

## Tests

- New: `a_bought_part_pinned_by_its_hash_is_refused_when_its_body_differs` (import.rs; check only, no kernel); `inspect_reads_a_step_files_bodies_with_their_hashes` (stdio.rs, over MCP and the command line; the tool list gains `inspect`); `the_cassettes_are_variants_of_the_machine_each_resolving_to_the_common_tcp` (replaces the cassette-slot test, on the made file).
- Extended: `the_whole_machines_mass_and_the_margins_are_numbers_per_position` now covers four variants. It checks each variant's budget (≤ 200 of its own), the design's total (= the sum, > 200), the W0005 warnings (two per variant, at the tilt, naming the instance, the position and the margin), and that nothing else warns or errs. `the_briefs_figures_are_in_brief_cad_alone` covers the six A17 names. `z2_takes_a_centre…` now expects four variant names.
- check-step, green: step 0 157 s (after a fmt fix and the baselines); step 1 447 s (after a fmt fix and moving `answer::inspect` above the test module; cad-engine's toolroom tests rebuilt the four variants: 401 s).
- `rule8` run before check-item (memory: check-step misses it): green.
- **Conformance** (`--corpus toolroom --record`): `cassette-slot`'s 137 facts are gone. The made file gains the two grinder variants' facts. Its budgets are per variant (die-head was 152/200 cumulative, and is 92/200 now), and it has `kernel_budget.design 368`. The structure file's variants are per variant (two-plane 98 → 49, direct-mount 147 → 49), with `kernel_budget.design 147`. One renamed pair: `frame.tcp.qsm-tcp` → `frame.qsm-tcp.tcp`, because the cassette's frame is now written first, in its variant's block. **T6: none.**
- check-item: green, 97 s, one run. Its ratchet prints one review line, `cad-vocab \`check\` contributes 17 names (past 12)`. That line is not new and is not this item's: `check` gained no name here.

## Exit facts of standing ruling 5

- **Packs, this item**: `git diff ea0e313 -- 'crates/cad-vocab/src/pack/*.dsl'` is the `import` entry alone: `:optional [(hash text)]`, a comment, and the gloss's last clause. No word added; no signature changed.
- **The one signature relaxation of T7** is unchanged (`place :at` optional, T7.3); this item adds none.
- **T6 `.cad` files**: none edited (`git diff ea0e313 --stat -- examples/*.cad` is empty). **T6 facts**: none moved.
- **Toolroom facts moved**: as listed under Tests.

## The machine's facts as numbers (the made file, at the ruled figures)

Each variant's own budget is 92 of 200; the design's total is 368.

| Variant | Whole kg | Z1 carries kg; margin at x 300 / 900 | The tilt carries kg; margin at 0° and 90° | Z2 carries kg; margin at x 600 / 950 |
|---|---|---|---|---|
| `centre` (QSM, centre) | 380.3281 | 137.1747; +77.5739 / +44.2919 | 33.9942; **−63.0673** (W0005 ×2) | 35.4200; +39.4844 / +20.0699 |
| `die-head` | 379.9835 | 137.1747; +77.5739 / +44.2919 | 33.9942; **−63.0673** (W0005 ×2) | 35.0754; +39.0943 / +19.6798 |
| `large-wheel-grinder` | 384.1697 | 141.0163; +72.0128 / +38.7308 | 37.8358; **−76.0115** (W0005 ×2) | 35.4200; +39.4844 / +20.0699 |
| `small-tool-grinder` | 381.4846 | 138.3312; +76.5420 / +43.2600 | 35.1507; **−64.5898** (W0005 ×2) | 35.4200; +39.4844 / +20.0699 |

- TCP: in every variant the cassette's frames (`qsm-tcp`, or `lw-tcp` and `lw-tool`, or `st-tcp` and `st-tool`) are the carrier's `tcp`, (800, −205, 490), to 1e-9 mm. `z2-tool` is (965, 100, 360), on the spindle's centre line.
- Interferences at the nominal places are the same in all four (mm³): cross-slide/rear-carriage 20 000, flush/rear-carriage 12 000, radford/huron-base 24 000, radford/huron-output 1 796.1878, carrier/rear-cassette 5 250. No cassette interferes with anything. The `let`s that move them are those named in cad-core-028: `rear-carriage-x` and Z2's travel (A17); the carrier's orientation A9/A10; the pitch A5.
- The W0005 text, as reported: ``what `huron-output-1` carries stands with its centre of gravity 63.0673 mm outside the support polygon at 0 of its travel (brief §5.9.2): a warning, not a refusal``.

## Law 8 rows retired

- In the made file: the `;; GAP: variant :as large-wheel / :as small-tool` line (§6.2.2, the grinder cassettes in the same receiver). It is retired by the variants. The covering test is `the_cassettes_are_variants_of_the_machine_each_resolving_to_the_common_tcp`.
- None of the V&S's gaps table (an owner file): no row there was in steps 0–1's reach.

## Brief figures this item lacked

None new. The six T7.4 figures are now in brief.cad as A17, as ruled. The gearbox's `let` set (A17, proposed) is step 3's.

## Deviations (with reasons)

1. **The STOP at the box comes after step 1**, and steps 0 and 1 each overran their box (above). The rule measures working time, and a two-minute cold build of four variants, run three times, is most of step 0. Steps 2–7 are not started.
2. **The variants are configurations, named by what each changes from the reference.** A `variant` block belongs to one name, so the QSM block is written twice (in `centre` and `die-head`) and the centre block three times (in `centre` and both grinders). This follows from the word as landed (T7.3): it has no axes and no product of alternatives. Step 2's three Huron modes will multiply this (see OQ2).
3. **`cassette-slot.cad` is deleted**, not kept beside the machine. Its header said it existed for the budget alone; keeping it would make two sources of the same configuration. The carrier+cassette masses it pinned (24.7444 / 28.5860 / 25.9009 kg) are no longer a test's: the tilt's carried masses cover the same parts with the output body.
4. **The grinder variants are named `large-wheel-grinder` and `small-tool-grinder`**, as the slot had them. `large-wheel` is taken: it is a brief `let` (`NameTaken`, found at the first green run).
5. **W0005 says the position as `0 of its travel`**, the number in its freedom's unit with no unit written. TravelFacts carries no unit. The tilt's ends are degrees and the slides' are mm.
6. **check-step ran the toolroom's kernel tests in full at step 1** (401 s), though the step only touched an import line: the impact map reaches every toolroom test from `carrier-motor.cad`. This is noted, not changed.

## Findings (a finding does not change the plan)

1. **Every variant builds every part file the design names, used or not.** In the made file both grinder cassettes are named by `part` in the common lines, so `centre` builds them too: 76 → 92 calls per variant. A part named only inside a variant's block would build only there. Whether `part` lines may sit in variant blocks is untested.
2. **The design total on the made file is 368 calls, about two minutes cold.** Every toolroom test that builds the made file pays this once per cold store (the gate's run store makes the repeats hits). Step 2's Huron modes would add three or more variants.
3. **The tilt's margin is outside in every configuration** (−63.1 to −76.0 mm). The heaviest cassette, the large-wheel grinder, is the worst. This is the design fact of 027-R4 OQ4, now a warning per variant.

## Open questions

1. **OQ1: the box.** Steps 0–1 each ran past 20 minutes. Go for -R2 from step 2, as the prompt orders?
2. **OQ2: how step 2 says the configurations.** The prompt asks for three structural modes (huron, two-plane, direct-mount) as the GAs' reference configurations, with every cassette as a variant. With one name per block, that is a list of named configurations. Proposed: the three modes, each with QSM and centre, plus the die-head and the two grinders on the `huron` mode only, so 6 variants at about 92 calls each, about 550 for the design. That gives every alternative built once and each GA's reference configuration, with no 18-way product. Accept, or rule the product, or rule axes on `variant` (a word change, not a session's)?
3. **OQ3: W0005's position wording** (deviation 5): `0 of its travel`, or the unit from the freedom (a TravelFacts field, a public surface change)?
4. **OQ4: `cassette-slot.cad` retired** (deviation 3). Accepted?

## T7 exit's act list as it stands

check-exit over the toolroom lathe and the T6 lathe (not run; T7.5 is open); conformance re-recorded (toolroom, at this receipt); the brief's revision record gains A17 (the owner); README (the toolroom lathe as the hero); v0.3.0 tagged by the owner; Fusion T5.4/T5.5 un-parked. Appendix G's untested-moves list is step 6's and does not stand yet.

## Timing

check-item (one run, green):

| Stage | s |
|---|---|
| impact map | 0 |
| check-all | 78 |
| conformance | 16 |
| demos | 1 |
| substrate-map | 2 |
| euler-catalogue | 0 |
| lexicon-appendix | 0 |
| owner-text | 0 |
| register-test | 0 |
| **total** | **97** |

check-step: step 0 157 s, step 1 447 s. The conformance record (toolroom) is not a gate stage and is not timed here.

## Cleanup

Removed my scratch: the test `zz_scratch.rs` (untracked, never committed), `crates/cad-engine/target/engine-out/toolroom/{zz, cassette-slot}` (10.7 MB: my scratch build, and the retired file's output), and `/tmp/cad-core-029-check-item.log`. `target/` is kept: 558 GB free (more than 200). No fuzz runs, no databases, no worktrees. No other repository was touched; another session's `cargo test` in bpmn-lite was running and was left alone.
