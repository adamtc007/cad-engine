## ID
cad-core-036-R4 — box 1 of 6: the nested distances (qsm-1 back-stage-wheel / housing-1 ↔ coarse-selector). Boxes 2–6 not started (one box per STOP).

## Done
**The wrong kernel is Fusion, and the cause is not the measurement frame.** By hand, from the sources and the board's placements:
- `qsm-wheel-43`: Ø34.4 outer, 8 mm long, Ø16 bore (r = 8), placed at x = 107 → x ∈ [107, 115].
- `qsm-selector`: Ø10 (r = 5), 6 mm long, `coarse-selector place :at 107 mm` → x ∈ [107, 113], inside the wheel's bore.
- Distance = radial gap 8 − 5 = **3.0 mm** (OCCT, and Fusion standalone: both 3.0). Housing ↔ selector 53.3667 is the same reference selection (OCCT nested, both kernels standalone).
- Fusion nested gave 5.0 and 59.0. The nested cassette's script on disk (`…/variant-*/qsm-cassette/sent.py`) placed `coarse_selector` at `MOVE((11.9, …))` = 119 mm, not 107: x ∈ [119, 125], 4 mm past the wheel's face at 115, radial 3 → √(4²+3²) = **5.0**. The same state is the gearbox's travel end (59.0).
- Cause: the travel ends of a cassette (`Assembly-travel-coarse-selector-from/to`) are built through `run_assembly` into the *same directory* as the cassette's nominal, and each wrote `sent.py`. The parent (the lathe) reads the sub-assembly's script back from `sent.py`: it got the last travel end written. Transform frames were right throughout; the standalone cassette was right because nothing read its `sent.py` back.
**Fix:** `FusionKernel` keeps which assembly first wrote a directory's `sent.py` (`crates/cad-fusion/src/oracle.rs`); later assemblies in that directory (the travel ends) write `sent-<name>.py`.
**Fixture first:** `shared_facts.rs` lost `DISTANCES_THAT_DIFFER` and its count assertion (`interference_is_equal_with_no_exception`): red on the R3 record (12 distance facts across the made file and its 5 variants), green on the re-record. Re-recorded `fusion-2706.1.17.facts` over both corpora: the only facts changed besides `seconds` are those 12 distances (5.0→3.0, 59.0→53.3667).
This is a defect of the second kernel's transport (no OCCT/T6-era defect: OCCT was right).

## Files
crates/cad-fusion/src/oracle.rs; crates/cad-engine/tests/shared_facts.rs; conformance/fusion-2706.1.17.facts.

## Tests
shared_facts 8/8 green with no exception. check-step green, 65 s.

## Deviations (with reasons)
The record was re-run in full (9 min, Mac on battery as in R3) because the facts file is recorded whole; `seconds` facts therefore moved and are indicative only.

## Open questions
None for this box. Boxes 2–6 follow on "go".
