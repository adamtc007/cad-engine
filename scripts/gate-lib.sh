#!/usr/bin/env bash
# Sourced by the gate scripts (AGENTS rule 3 (a), (f)): `stage <name> <command…>` runs one stage and
# times it; the table of stages and the total print when the script ends, green or red.
# The one profile every gate test runs in: release with overflow checks and debug assertions
# (Cargo.toml [profile.test-release]); nothing in a gate builds a debug profile.
GATE_PROFILE=test-release

# The kernel result cache (cad-te-001): builds made by the tests and the conformance runner read
# target/cad-run-cache/<content hash> before they launch FreeCAD. The key is the lowered design
# (its source, its parts and libraries) with CAD_RUN_CACHE_SALT, a hash of what turns a design
# into a kernel run: the emitter, the lowering, the lexicon packs and the lockfile; the run kept
# there is also checked against the installed FreeCAD's schema (version and pins). check-exit
# sets CAD_RUN_CACHE=off and so runs every build.
if [[ "${CAD_RUN_CACHE:-}" != off ]]; then
  CAD_RUN_CACHE_DIR="$PWD/target/cad-run-cache"
  CAD_RUN_CACHE_SALT=$(
    { find crates/cad-freecad crates/cad-lower crates/cad-vocab \( -path '*/src/*' -o -name build.rs \) -type f
      echo Cargo.lock; } | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256 | cut -d' ' -f1)
  export CAD_RUN_CACHE_DIR CAD_RUN_CACHE_SALT
fi
GATE_STAGES=()
GATE_START=$SECONDS

stage() {
  local name=$1 began=$SECONDS rc=0
  shift
  "$@" || rc=$?
  GATE_STAGES+=("$(printf '%-34s %5d s%s' "$name" $((SECONDS - began)) "$([[ $rc -ne 0 ]] && echo '  FAILED')")")
  return $rc
}

gate_table() {
  local line
  echo "---- stage timing ($(basename "$0"))"
  for line in "${GATE_STAGES[@]}"; do echo "  $line"; done
  printf '  %-34s %5d s\n' total $((SECONDS - GATE_START))
}
trap gate_table EXIT
