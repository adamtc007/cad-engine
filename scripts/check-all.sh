#!/usr/bin/env bash
# The gate: one profile (test-release), on the Mac. No CI (V&S: out of scope; ruled 2026-10-07).
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/gate-lib.sh
stage fmt cargo fmt --all -- --check
stage clippy cargo clippy --workspace --all-targets -- -D warnings
stage "test workspace ($GATE_PROFILE)" cargo test --workspace --profile "$GATE_PROFILE"
stage ratchet scripts/check-public-api-ratchet.sh
echo "check-all: green"
