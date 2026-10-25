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
scripts/check-item.sh
scripts/conformance.sh --repeat 3 --gui
FREECAD_GUI=1 cargo test -p cad-freecad --test render
cargo test -p cad-engine --test assembly_drawing -- --ignored
# the spike through a live Fusion (T5.3): skipped, saying why, unless the
# cad-transport add-in is running (its port file) and CAD_FUSION=1
CAD_FUSION="${CAD_FUSION:-1}" cargo test -p cad-fusion --test fusion -- --ignored --nocapture
cargo run --release -p cad-vocab --example fuzz -- "${FUZZ_SECONDS:-600}" "${FUZZ_SEED:-$(date +%Y%m%d)}"
cargo test --release -p cad-engine --test volume -- --ignored --nocapture
# the bounded volume run: the spindle edited twenty times, its liveness each time
cargo test --release -p cad-engine --test spindle_edits -- --ignored --nocapture
# tier 3, the differential run: generated legal designs built, every
# prediction held against the kernel, the undecided fraction measured
cargo test --release -p cad-engine --test differential -- --ignored --nocapture
# the register's next run over the examples' outcomes and the tests' corpus
# (v0.4: from the records and the outline, no source parsed, proposals
# equal up to the face merged, the ruled v0.1–v0.3 subtracted; written
# beside them, never over them; nothing applied)
python3 -I scripts/register.py collect
python3 -I scripts/register.py proposals --version 0.4 --out target/register/EOP-REGISTER-CAD-001_v0.4.md
echo "check-exit: green"
