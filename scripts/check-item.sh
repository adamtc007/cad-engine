#!/usr/bin/env bash
# Tier 2 of the gate: run once before the receipt. The former check-all plus conformance,
# the demos (T4.6: each built, held to conformance and to its README) and the appendix
# checks. No GUI, no repeats, no fuzz, no volume (those are check-exit).
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/check-all.sh
scripts/conformance.sh
demos/run.sh all
scripts/substrate-map.py --check
scripts/euler-catalogue.py --check
python3 -I scripts/test_register.py
echo "check-item: green"
