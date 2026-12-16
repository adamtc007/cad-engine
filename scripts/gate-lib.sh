#!/usr/bin/env bash
# Sourced by the gate scripts (AGENTS rule 3 (a), (f)): `stage <name> <command…>` runs one stage and
# times it; the table of stages and the total print when the script ends, green or red.
# The one profile every gate test runs in: release with overflow checks and debug assertions
# (Cargo.toml [profile.test-release]); nothing in a gate builds a debug profile.
GATE_PROFILE=test-release

# The kernel result cache (cad-te-001): builds made by the tests and the conformance runner read
# target/cad-run-cache/<content hash> before they launch FreeCAD. The key is the lowered design
# (its source, its parts and libraries) with CAD_RUN_CACHE_SALT, a hash of what turns a lowered
# design into a kernel run and nothing else (cad-te-001 OQ2, T6.6): the lowering, the emitter and
# the executor that runs it (cad-freecad's emit, run, worker and substrate), the lexicon packs that
# lower something, and the committed pins (substrate/); a checker edit changes the lowered design where it changes what
# is built, so it keeps the store warm. The run kept there is also checked against the installed
# FreeCAD's schema (version and pins). check-exit sets CAD_RUN_CACHE=off and so runs every build.
run_cache_salt_files() {
  { find crates/cad-lower/src -type f ! -name kernel.rs ! -name counts.rs ! -name topology.rs
    # the document the lowering makes, moved out of cad-lower (cad-core-076); its kernel contract,
    # counts and profile stay out, as they were
    printf '%s\n' crates/cad-document/src/{model,assembly}.rs
    printf '%s\n' crates/cad-freecad/src/{emit,run,worker,substrate}.rs
    # a pack that lowers nothing (its `; lowers nothing` line, held by cad-vocab's
    # the_brief_pack_lowers_nothing) never reaches a kernel: out of the salt (cad-core-048 slice 0)
    find crates/cad-vocab/src/pack -name '*.dsl' -type f ! -exec grep -q '^; lowers nothing' {} \; -print
    # a Fusion profile row is a fact about that kernel, not an input to the OCCT build (T5 rulings on cad-core-035-R6, OQ2)
    find substrate -maxdepth 1 -type f ! -name '*.profile' ! -name 'fusion-*' ! -name .DS_Store; } | LC_ALL=C sort
}
# The store's prune (cad-te-001 OQ3, T6.6): a run unhit for `days` (a hit touches it), then all
# but the newest `keep`, each with the files it kept beside it.
prune_run_cache() {
  local dir=$1 days=${2:-14} keep=${3:-2000} run
  [[ -d $dir ]] || return 0
  while IFS= read -r run; do rm -rf "$run" "${run%.run}"; done < <(
    find "$dir" -maxdepth 1 -name '*.run' -mtime +"$days")
  while IFS= read -r run; do rm -rf "$run" "${run%.run}"; done < <(
    find "$dir" -maxdepth 1 -name '*.run' -exec stat -f '%m %N' {} + | sort -rn |
      tail -n +$((keep + 1)) | cut -d' ' -f2-)
}
if [[ "${CAD_RUN_CACHE:-}" != off ]]; then
  CAD_RUN_CACHE_DIR="$PWD/target/cad-run-cache"
  CAD_RUN_CACHE_SALT=$(run_cache_salt_files | xargs shasum -a 256 | shasum -a 256 | cut -d' ' -f1)
  export CAD_RUN_CACHE_DIR CAD_RUN_CACHE_SALT
  prune_run_cache "$CAD_RUN_CACHE_DIR"
fi
# cad-mcp's tests run without the shared store: they test the server's own worker, started once
# and reused (cad-asm-000 ruling 4), and its kept directory answering a second build
# (cad-core-001 ruling 5), and a store hit would answer past both. A gate run with the store
# off (CAD_RUN_CACHE=off) leaves them their kept directory too, which is what they test (T6.6).
UNSTORED_CRATES=(cad-mcp)
unstored() { env -u CAD_RUN_CACHE_DIR -u CAD_RUN_CACHE_SALT -u CAD_RUN_CACHE "$@"; }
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
