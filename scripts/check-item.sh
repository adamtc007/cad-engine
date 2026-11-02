#!/usr/bin/env bash
# Tier 2 of the gate: run once before the receipt. The former check-all plus conformance,
# the demos (T4.6: each built, held to conformance and to its README) and the appendix
# checks (A, A2, B, F and G). No GUI, no repeats, no fuzz, no volume (those are check-exit).
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/gate-lib.sh
stage "impact map" python3 -I scripts/impact.py --check
stage check-all scripts/check-all.sh
stage conformance scripts/conformance.sh
stage demos demos/run.sh all
stage substrate-map scripts/substrate-map.py --check
stage euler-catalogue scripts/euler-catalogue.py --check
stage lexicon-appendix python3 -I scripts/lexicon-appendix.py --check
stage coverage-appendix python3 -I scripts/coverage-appendix.py --check
stage fusion-appendix python3 -I scripts/fusion-appendix.py --check
stage owner-text cargo test --profile "$GATE_PROFILE" -q -p cad-vocab --test owner_text
stage register-test python3 -I scripts/test_register.py
echo "check-item: green"
