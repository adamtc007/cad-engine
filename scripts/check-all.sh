#!/usr/bin/env bash
# The gate: release and debug, on the Mac. No CI (V&S: out of scope; ruled 2026-10-07).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --release
scripts/check-public-api-ratchet.sh
echo "check-all: green"
