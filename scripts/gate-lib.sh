#!/usr/bin/env bash
# Sourced by the gate scripts (AGENTS rule 3 (a), (f)): `stage <name> <command…>` runs one stage and
# times it; the table of stages and the total print when the script ends, green or red.
# The one profile every gate test runs in: release with overflow checks and debug assertions
# (Cargo.toml [profile.test-release]); nothing in a gate builds a debug profile.
GATE_PROFILE=test-release

# The kernel result cache (cad-te-001): builds made by the tests and the conformance runner read
# target/cad-run-cache/<content hash> before they launch FreeCAD. The key is the lowered design
# (its source, its parts and libraries) with CAD_RUN_CACHE_SALT, a hash of what turns a design
# into a kernel run: the emitter, the lowering, the lexicon packs, the committed pins (substrate/)
# and the lockfile; the run kept there is also checked against the installed FreeCAD's schema
# (version and pins). check-exit sets CAD_RUN_CACHE=off and so runs every build.
if [[ "${CAD_RUN_CACHE:-}" != off ]]; then
  CAD_RUN_CACHE_DIR="$PWD/target/cad-run-cache"
  CAD_RUN_CACHE_SALT=$(
    { find crates/cad-freecad crates/cad-lower crates/cad-vocab \( -path '*/src/*' -o -name build.rs \) -type f
      find substrate -maxdepth 1 -type f; echo Cargo.lock; } | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256 | cut -d' ' -f1)
  export CAD_RUN_CACHE_DIR CAD_RUN_CACHE_SALT
fi
# cad-mcp's tests run without the shared store: they test the server's own worker, started once
# and reused (cad-asm-000 ruling 4), and its kept directory answering a second build
# (cad-core-001 ruling 5), and a store hit would answer past both.
UNSTORED_CRATES=(cad-mcp)
unstored() { env -u CAD_RUN_CACHE_DIR -u CAD_RUN_CACHE_SALT "$@"; }
is_unstored() { [[ " ${UNSTORED_CRATES[*]} " == *" $1 "* ]]; }
GATE_NAMES=()
GATE_SECS=()
GATE_FAILED=()
GATE_START=$SECONDS

stage() {
  local name=$1 began=$SECONDS rc=0
  shift
  "$@" || rc=$?
  GATE_NAMES+=("$name")
  GATE_SECS+=($((SECONDS - began)))
  GATE_FAILED+=($rc)
  return $rc
}

# The table, then the one line a receipt quotes:
#   <tier> total: Ns, K stages, F failed; slowest: <stage> Ns, <stage> Ns, <stage> Ns
gate_table() {
  local i failed=0 tier slowest
  tier=$(basename "$0" .sh)
  echo "---- stage timing ($tier)"
  for i in "${!GATE_NAMES[@]}"; do
    printf '  %-44s %5d s%s\n' "${GATE_NAMES[$i]}" "${GATE_SECS[$i]}" \
      "$([[ ${GATE_FAILED[$i]} -ne 0 ]] && echo '  FAILED')"
    [[ ${GATE_FAILED[$i]} -ne 0 ]] && failed=$((failed + 1))
  done
  printf '  %-44s %5d s\n' total $((SECONDS - GATE_START))
  slowest=$(for i in "${!GATE_NAMES[@]}"; do printf '%s\t%s\n' "${GATE_SECS[$i]}" "${GATE_NAMES[$i]}"; done |
    sort -rn | head -3 | awk -F'\t' '{printf "%s%s %ds", (NR > 1 ? ", " : ""), $2, $1}')
  echo "$tier total: $((SECONDS - GATE_START))s, ${#GATE_NAMES[@]} stages, $failed failed; slowest: ${slowest:-none}"
}
trap gate_table EXIT
