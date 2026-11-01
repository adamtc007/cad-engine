## ID
cad-core-036 — T5.5, two substrates in conformance. **Partial: boxes 1 and 2 largely done, box 3 started; T5.5 is not exited.** The prompt was cut off after "cad-inspect on"; I read the rest from the rulings on cad-core-035-R12 ("`cad-inspect` on Fusion's exports in the loop").

## Done
1. **First commit `3782caf` — the seam-end term read from the geometry.** `step_agrees` takes each STEP vertex the B-rep lacks, pairs it to a seam end (cad-inspect now names `vertices` and `seam_ends`) and to the B-rep edge it splits; the "at most two per seam" allowance is gone. Fixtures: a one-vertex difference that is not a seam end is refused; so is a seam end inside no edge. The fixtures' B-rep is derived from the STEP, not from Fusion: the red was not run against the old rule, it follows from the counts the old rule allowed.
   - **Found live (`09f5e35`):** Fusion also moves a closed edge's vertex to the seam. `qsm-spindle`'s turned vertices are at +y in the B-rep and −y in the STEP. A B-rep vertex is now paired to a STEP seam end on the same circle. One fixture covers this; a B-rep vertex off its circle is refused.
2. **Box 1 — the assembly's document on Fusion.** `FusionKernel::run_assembly` makes occurrences in one design. Each part is a component built by the script its own build sent (`sent.py` in the part's directory, run again with `OUT_AS`/`PFX`; the script's text changed only in those two places). A sub-assembly is its own script run in a component.
   - **Placement:** each part is built at the origin, then the component is occurred again at the board's transform and the build occurrence dropped. Measured: `transform2` is lost on the next rollback in a parametric design. A transform given at creation breaks a sketch's model space (`bearing-shell`'s through-all cut then finds no body). Fusion joints are unused.
   - **Smallest assembly that stopped:** `spindle-in-shell`, with "this kernel does not offer an assembly's document". Now Built, volume 781793.8001, as OCCT's.
   - **Part facts in the assembly equal its facts alone:** live test `a_parts_facts_in_the_assembly_equal_its_facts_alone`, more than 40 keys, a turned plate placed as the transform says.
   - **Interference and distance** are read on Fusion (boolean intersection and minimum distance on copies); bounding boxes and volumes are read per link. The loop's `read` holds them against the board's predictions.
   - **Kernel without a drawing office:** an assembly's sheets, balloons and tables are `not-emitted` facts, as a part's are.
3. **Box 2 — the 17** (live, volumes against OCCT's): Built or Partial as OCCT: `spindle-in-shell`, `headstock-parts` (Partial as OCCT), `motor`, `headstock`, `tailstock`, `carriage`, `feed`, `drive`, `lathe` (Δ2e-4 mm³), `bed`, `qsm-gearbox`, `qsm-cassette`, `large-wheel-cassette`, `small-tool-cassette`, `powered-carrier`, `toolroom-lathe` (Partial as OCCT, 40642165.2933, 345 s). That is 16. No `.cad` changed.
   - **Not shown:** `toolroom-lathe-made` (17th). First run: `C0073` on `qsm-registered` (a cone's narrowing read the other way on Fusion). I signed the cone half angle to its axis. Two runs since did not finish in 30 minutes and produced no output directory; I killed them. **I do not know whether the fix works or the run hangs.** The made file's options table on Fusion is not done.
4. **Joint rule (R5), OCCT path:** `MateRefusal::Joint`, code **C0095**. A tapped bolt layout mated to a cleared one needs the tap drill (major less pitch) and one of ISO 273's fine, medium or coarse clearances for the major (M3–M20; others open). Unit test in `mate.rs`, vocab test `joint.rs`. check-item is green, so no existing design is refused.
5. **Box 3, partly:** `scripts/conformance.sh --substrate fusion` is written but not run. One facts file `conformance/fusion-<version>.facts` holds both corpora (toolroom examples as `toolroom-lathe/<name>`). A version with no record is refused (exit 2) and adopted by `--record`. Each build writes `seconds`, recorded and never compared.

## Files
`crates/cad-fusion/src/emit/assembly.rs` (new), `emit.rs`, `oracle.rs`; `crates/cad-engine/src/{build,assembly}.rs`; `crates/cad-inspect/src/inspect.rs`; `crates/cad-board/src/mate.rs`; `crates/cad-vocab/src/problem.rs`, `tests/joint.rs`; `crates/cad-engine/examples/conformance.rs`; `scripts/conformance.sh`; tests `fusion_loop.rs`, `fusion.rs`, `emit.rs`; `public-api/{cad-inspect,cad-board,cad-fusion}.txt`; `impact.toml`. Commits `3782caf`, `09f5e35`, `f4bc503` and the one after.

## Tests
check-step green before each commit. **check-item green once: 127 s total (check-all 87 s, conformance 24 s, 0 differ).** Live tests (Fusion 2706.1.17, `CAD_FUSION=1`) were run by name: the part-in-assembly test, the smallest assembly, and the seventeen as a scratch census (`the_seventeen_through_the_loop`, which prints and does not assert). Nothing in a gate starts Fusion.

## Deviations (with reasons)
- **No `fusion-2706.1.17.facts` record yet, so the shared-facts test, the version-refusal test and the `seconds` column do not exist.** I ran out of runway; a full 102-design Fusion run is about 15 minutes plus the unresolved 17th.
- **Profile-term census, `Unseamed.verified()`, `cad-inspect` on Fusion's exports in the assembly loop, Appendix A's Fusion section and the register reading both corpora: not started.**
- The joint rule's Law 8 row is not written into the V&S: it is the owner's file. The rule is C0095 with the table above.
- The circle test for a split is "on the circle", not "inside the arc": `EdgeInfo` carries no endpoints. A split on the circle's far side would pass.
- The `seconds` fact is not added to OCCT's file (that needs a re-record on FreeCAD).
- Components are not reused across links (a nested pair's subname needs the link's own component name); the cost is build time (`qsm-*` about 70 s, `toolroom-lathe` 345 s).

## Open questions
1. `toolroom-lathe-made`: ruling wanted on whether to chase the hang (made file, variants and options table) before the record, or record 101 and name it.
2. May the made file's options table on Fusion wait for T5.5's next prompt?
3. Is `circle` containment enough for the split, or should `EdgeInfo` carry endpoints (a `cad-board` surface change)?

Cleanup: scratch probe scripts in `/tmp/fx` removed. `target/` kept (581 GB free, over the 200 GB threshold). No databases or worktrees were created.
