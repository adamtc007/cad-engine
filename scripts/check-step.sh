#!/usr/bin/env bash
# Tier 1 of the gate (AGENTS rule 3, tiered 2026-10-22): run on every step commit.
# fmt, clippy, the ratchet, the pure crates' tests, and the kernel touched by a smoke set
# (the plate round trip, the emitter, rule 8), not every example; all in the one profile.
# Minutes, not hours.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/gate-lib.sh
stage fmt cargo fmt --all -- --check
stage clippy cargo clippy --workspace --all-targets -- -D warnings
stage ratchet scripts/check-public-api-ratchet.sh
# Pure crates in full (no kernel).
stage "pure crates" cargo test --profile "$GATE_PROFILE" -p board-core -p cad-board -p cad-vocab -p cad-lower -p cad-inspect -p cad-fusion
# Kernel smoke: the plate round trip, the emitter's no-logic and golden tests, the rule-8 scan.
stage "kernel smoke" cargo test --profile "$GATE_PROFILE" -p cad-freecad --test roundtrip --test emit --test rule8 --test properties
# The engine's smoke: the plate and one example (the tests the item touched are run by the session
# with `cargo test --profile test-release -p cad-engine --test <name>` before the step commit; the
# full set is check-item).
stage "engine smoke" cargo test --profile "$GATE_PROFILE" -p cad-engine --test engine --test references
echo "check-step: green"
