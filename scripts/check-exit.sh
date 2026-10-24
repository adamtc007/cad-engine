#!/usr/bin/env bash
# Tier 3 of the gate: a tranche exit or tollgate. Everything, including the GUI renderer,
# repeats for byte stability, the fuzz tiers and the volume runs. Hours are allowed here only.
set -euo pipefail
cd "$(dirname "$0")/.."
# the tests write their outcomes here, the register's next run reads them
# (cad-core-004 ruling 4): an import's Lost, a choice's refutations
export CAD_CORPUS="$PWD/target/register/tests"
rm -rf "$CAD_CORPUS"
scripts/check-item.sh
scripts/conformance.sh --repeat 3 --gui
FREECAD_GUI=1 cargo test -p cad-freecad --test render
cargo test -p cad-engine --test assembly_drawing -- --ignored
cargo run --release -p cad-vocab --example fuzz -- "${FUZZ_SECONDS:-600}" "${FUZZ_SEED:-$(date +%Y%m%d)}"
cargo test --release -p cad-engine --test volume -- --ignored --nocapture
echo "check-exit: green"
