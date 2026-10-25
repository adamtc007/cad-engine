#!/usr/bin/env bash
# Tier 1 of the gate (AGENTS rule 3, tiered 2026-10-22): run on every step commit.
# fmt, clippy, the ratchet, debug tests only, and the kernel touched by a smoke set
# (the plate round trip, the emitter, rule 8), not every example. Minutes, not hours.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
scripts/check-public-api-ratchet.sh
# Pure crates in full (no kernel).
cargo test -p board-core -p cad-board -p cad-vocab -p cad-lower -p cad-inspect -p cad-fusion
# Kernel smoke: the plate round trip, the emitter's no-logic and golden tests, the rule-8 scan.
cargo test -p cad-freecad --test roundtrip --test emit --test rule8 --test properties
# The engine's smoke: the plate and one example (the tests the item touched are run by the session
# with `cargo test -p cad-engine --test <name>` before the step commit; the full set is check-item).
cargo test -p cad-engine --test engine --test references
echo "check-step: green"
