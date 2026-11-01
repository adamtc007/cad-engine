## ID
cad-core-036-R2 — T5.5 box 1: a part built once per run on Fusion, placed per variant; the assembly request's seconds broken down. Box 2 not started (STOP after box 1, as ruled).

## Done
1. **The made file: 3909.6 s, 682 requests → 202.9 s, 190 requests; the same status (Partial) and volume 49090731.0264, OCCT's.** The whole 17 through the loop: 400.6 s (before: `toolroom-lathe` alone 340 s; now 52.3 s), all 17 with the volumes they had.
2. **The arithmetic.**
   - Before: per variant about 97 part runs of 0.3–0.5 s (a few to 14 s) and about 15 assembly documents, of which the full machine took 93 s; six variants: 682 requests.
   - After: the first variant is as before, 97 part runs (47.5 s) and 9 assembly documents (41 s; the full machine **20.7 s**, from 93.4 s, because a part used in many places is built once). The five later variants add 5 part runs (new parts: die head, grinders; 1.0 s) and 79 assembly documents (110.6 s, mean 1.4 s; the full machine **2.5 s** each). 97 + 5 + 9 + 79 = **190**; 47.5 + 1.0 + 41 + 110.6 = 200 s, the request seconds; 2.9 s is the engine's own.
3. **What is in the 93.4 s assembly request** (the first variant's full machine, before reuse, measured with `seconds.*` facts the script now reports, informational and never compared): parts re-run **89.65 s (96%)**; occurrences placed (`addExistingComponent` + `deleteMe`) **2.63 s (2.8%)**; interference pairs 0.09 s; minimum distances 0.06 s; the links' state, box, volume 0.10 s; the document's creation, compile and close about 0.9 s. So bounding and interference cost nothing; the cost was re-executing part scripts, each building its features, reading its topology and writing a STEP per feature. After reuse, in a later variant's full machine: reading bodies back 0.3 s per sub-assembly of seven parts (0.03–0.05 s a part), placing 0.25 s.
4. **How a part is built once.**
   - *Standalone runs (`FusionKernel::run`):* keyed by the hash of the script with the directory taken out (the content the run store keys, the body's). A part asked for again in another variant's directory is not sent: its files are copied, its `sent.py` written for the new directory, its report returned. Safe by construction: a key that fails to match is a run.
   - *Assembly documents:* the script now names each part by that key. The first time a body part is built in a document, the script writes its bodies (native SMT, 0.03 s) into a directory of the kernel's own (`$TMPDIR/cad-fusion-parts-<pid>-<n>`, removed when the kernel is dropped); every later request reads them back (`TemporaryBRepManager.createFromFile`, scaled 0.1 because the file is millimetres read as centimetres, added through a base feature, 0.03 s) instead of running the script. F3D archive was tried first and measured: it carries the part's timeline, import 0.72 s against 0.75 s to build, so no gain. A sub-assembly is not kept (its structure is read by name for nested pairs): it is re-run in each variant, and its body parts are read back.
5. **Fixtures first** (red shown by switching the reuse off: 2 scripts sent, not 1; 4, not 3):
   - `tests/reuse.rs`, no Fusion: a stand-in add-in counts the scripts. The same part in a second variant's directory goes once, with an equal report and its own `sent.py`; an assembly names the part by one key in both variants' directories and marks it a body.
   - `tests/fusion.rs` `a_part_built_before_in_the_run_has_the_facts_it_had` (live): the part's assembly facts after reuse — state, box, volume, faces/edges/vertices — are the facts when it was built in the first assembly, and the facts it has alone (volume; counts); the second assembly carries no `part.0.*` facts and reports `seconds.reused`; moved 30 mm, the box moves and the volume is unchanged. The earlier test (a part's facts in the assembly equal its facts alone) still holds.

## Files
`crates/cad-fusion/src/{emit/assembly.rs,oracle.rs,worker.rs}`, `tests/{reuse.rs,fusion.rs}`, `public-api/cad-fusion.txt` (`Drop for FusionKernel`; budget unchanged).

## Tests
check-step green, 62 s. Live (Fusion 2706.1.17): the two part-facts tests; the made file twice (before/after); the 17 once more, all as OCCT's.

## Deviations (with reasons)
- The code was written before the fixtures; the red was shown afterwards by switching the reuse off, not by running the fixtures against code without it.
- `link.<l>.topology` (faces,edges,vertices) is a new assembly fact, and `seconds.*` new informational ones; the loop ignores both. The trace line (`CAD_FUSION_TRACE`) prints `seconds.*`.
- The reuse lives in one `FusionKernel`'s life (one build call of a file): it is not kept across processes, and not keyed by the Fusion version (the directory is the kernel's own, temporary). The record run is one process per corpus run — a kernel per design, so parts are shared within a design (all variants), not across designs.
- A sub-assembly's document is re-run per variant (1.4 s mean): a further saving, not needed now.

## Open questions
1. None blocking. The remaining 203 s: standalone part runs 48.5 s (the first variant's, needed), assembly documents about 150 s (88 requests, 6 of them 2.5 s full machines, the first 20.7 s). The next cost would be the per-document overhead (~0.9 s × 88); say if it matters for the record run.

Cleanup: scratch probes `/tmp/probe_*.py`, `/tmp/probe-*`, logs removed; `target/fusion-out` is inside `target/`; `target/` kept (575 GB free). The kernel's parts directory removes itself.
