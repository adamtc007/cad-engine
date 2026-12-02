# cad-core-045-R2 — T8.10: the proa's brief recorded on Fusion; the gate green

## ID
cad-core-045-R2 (the rerun of prompt cad-core-045-R1, which stopped with Fusion not live) · branch `main` · slice 1 `91b3222`; the receipt's own commit after it · pushed: no · parent: T8 dispatch row **T8.10** and "Rulings on cad-core-045", ruling 1.

**check-item passed: 102 s, 11 stages, 0 failed.** No stop condition was met.

## Done
- Fusion live (`substrate/fusion/port` present; the owner started it).
- The proa corpus recorded alone on Fusion 2706.1.17. **The record took 44 s.**
- 12 facts added: the platform's 8 verdicts, and `proa-brief`'s `status`, `liveness`, `kernel_budget` and `seconds`. 11 existing rows rewritten, all `seconds` (informational, never compared). No other existing row changed.
- Every status (45 proa rows, variants included) and all 8 verdicts equal on the two kernels. t6 and toolroom Fusion rows unchanged; their facts files untouched.

| Corpus | Designs on FreeCAD 1.1.4 | Designs on Fusion 2706.1.17 |
|---|---|---|
| t6 | 53 | 53 |
| toolroom | 49 | 49 |
| proa | 19 | 19 |
| total | 121 | 121 |

## The brief's verdicts (platform)
| Statement | State | FreeCAD | Fusion |
|---|---|---|---|
| `limit proa.external-envelope.width :at-most 2550 mm :when folded` | folded | met: 2550.000, bound 2550.000 mm | the same |
| `limit proa.external-envelope.length :at-most 8000 mm` | sailing | met: 8000.000, bound 8000.000 mm | the same |
| " | folding | met: 8000.000 | the same |
| " | folded | met: 8000.000 | the same |
| `define proa.sailing-beam :from hull-body.lee-side :to ama.outer-side` | sailing | not yet testable: `hull-body.lee-side` is a side of a placeholder, which has no place until T8.8; `ama` does not expose `outer-side` yet | the same |
| " | folding | not yet testable, same reason | the same |
| " | folded | not yet testable, same reason | the same |
| `limit proa.sailing-beam :at-least 5000 mm :when sailing` | sailing | not yet testable, same reason | the same |

The fact strings are identical, not merely within tolerance.

## Files
- `conformance/fusion-2706.1.17.facts`
- `crates/cad-engine/tests/shared_facts.rs` (design count only)
- `receipts/inbox/cad-core-045-R2.md`

## Tests
- check-step, on the two changed files plus `proa_brief.rs` and `proa_platform.rs`: green, 9 s. `proa_brief` 5/5, `proa_platform` 9/9, `shared_facts` 8/8, `rule8` 2/2.
- check-item, once: **green, 102 s** (check-all 61 s, conformance 29 s, coverage-appendix 9 s, the rest 3 s). 1093 tests passed, 0 failed, 61 ignored. FreeCAD conformance: t6 53, toolroom 49, proa 19, each 0 facts differ. `FREECAD_NEXT` not set.

## Deviations (with reasons)
1. **`shared_facts.rs` was edited**, 120 to 121 in two assertions (designs, and `seconds` rows, one per design). The prompt says no test changes but allows the design count; this is that allowance and nothing else.
2. **The 11 rewritten `seconds` rows** are read as not being a change to an existing Fusion row: the file's header says they are never compared, and any record rewrites them.

## Open questions
None new. cad-core-045's questions 2–5 are ruled; this closes its question 1.

## Notes for a later session
- A new corpus `.cad` file needs a Fusion record before check-item can be green (`shared_facts`), and moves its design count.
- FreeCAD's facts files name toolroom and proa designs without the directory prefix; Fusion's has it. A cross-kernel comparison must add it, as `shared_facts` does.
- `check-step.sh --paths` needs each path as its own argument; an unsplit zsh variable plans as one `unmapped` path and runs no tests.

## Cleanup
Removed `/tmp/cad-core-045-R2` (logs and the pre-record facts copy). `target/` kept: 482 GB free. No databases or worktrees. Fusion left running.
