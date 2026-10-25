#!/usr/bin/env bash
# Sourced by the gate scripts (AGENTS rule 3 (a), (f)): `stage <name> <command…>` runs one stage and
# times it; the table of stages and the total print when the script ends, green or red.
# The one profile every gate test runs in: release with overflow checks and debug assertions
# (Cargo.toml [profile.test-release]); nothing in a gate builds a debug profile.
GATE_PROFILE=test-release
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
