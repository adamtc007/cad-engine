#!/usr/bin/env bash
# Tier 3 of the gate: a tranche exit or tollgate. Everything, including the GUI renderer,
# repeats for byte stability, the fuzz tiers and the volume runs. Hours are allowed here only.
set -euo pipefail
cd "$(dirname "$0")/.."
# every build runs the kernel: the result cache (scripts/gate-lib.sh) is off at an exit
export CAD_RUN_CACHE=off
source scripts/gate-lib.sh
# the tests write their outcomes here, the register's next run reads them
# (cad-core-004 ruling 4): an import's Lost, a choice's refutations
export CAD_CORPUS="$PWD/target/register/tests"
rm -rf "$CAD_CORPUS"
stage check-item scripts/check-item.sh
stage "conformance --repeat 3 --gui" scripts/conformance.sh --repeat 3 --gui
stage "gui render" env FREECAD_GUI=1 cargo test --profile "$GATE_PROFILE" -p cad-freecad --test render
stage "assembly drawing (ignored)" cargo test --profile "$GATE_PROFILE" -p cad-engine --test assembly_drawing -- --ignored
# the designs through a live Fusion (T5.4): skipped, saying why, unless the
# cad-transport add-in is running (its port file) and CAD_FUSION=1
stage "fusion live" env CAD_FUSION="${CAD_FUSION:-1}" cargo test --profile "$GATE_PROFILE" -p cad-fusion --test fusion -p cad-engine --test fusion_loop -- --ignored --nocapture --test-threads=1
# the second substrate at the exit (T5): the whole suite on Fusion against its own record (one facts
# file per kernel, `seconds` never compared), and the generated walk built on both kernels with every
# step held to the profile Fusion reports; both live, CAD_FUSION=1 with the add-in up
stage "conformance fusion" env CAD_FUSION="${CAD_FUSION:-1}" scripts/conformance.sh --substrate fusion
stage "profile census (fusion)" env CAD_FUSION="${CAD_FUSION:-1}" cargo test --profile "$GATE_PROFILE" -p cad-engine --test profile_census -- --ignored --nocapture
stage fuzz cargo run --release -p cad-vocab --example fuzz -- "${FUZZ_SECONDS:-600}" "${FUZZ_SEED:-$(date +%Y%m%d)}"
stage volume cargo test --release -p cad-engine --test volume -- --ignored --nocapture
# the bounded volume run: the lathe edited twenty times across its sub-assemblies, its liveness each time (T6.5)
stage "lathe edits" cargo test --release -p cad-engine --test lathe_edits -- --ignored --nocapture
# tier 3, the differential run: generated legal designs built, every
# prediction held against the kernel, the undecided fraction measured
stage differential cargo test --release -p cad-engine --test differential -- --ignored --nocapture
# the register's next run over the examples' outcomes and the tests' corpus
# (v0.4: from the records and the outline, no source parsed, proposals
# equal up to the face merged, the ruled v0.1–v0.3 subtracted; written
# beside them, never over them; nothing applied)
stage "register collect" python3 -I scripts/register.py collect
stage "register proposals" python3 -I scripts/register.py proposals --version 0.4 --out target/register/EOP-REGISTER-CAD-001_v0.4.md
echo "check-exit: green"
