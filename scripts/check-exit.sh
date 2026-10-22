#!/usr/bin/env bash
# Tier 3 of the gate: a tranche exit or tollgate. Everything, including the GUI renderer,
# repeats for byte stability, the fuzz tiers and the volume runs. Hours are allowed here only.
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/check-item.sh
scripts/conformance.sh --repeat 3 --gui
FREECAD_GUI=1 cargo test -p cad-freecad --test render
cargo test -p cad-engine --test assembly_drawing -- --ignored
cargo run --release -p cad-vocab --example fuzz -- "${FUZZ_SECONDS:-600}" "${FUZZ_SEED:-$(date +%Y%m%d)}"
cargo test --release -p cad-engine --test volume -- --ignored --nocapture
echo "check-exit: green"
