#!/usr/bin/env bash
# Tier 1 of the gate (AGENTS rule 3, tiered 2026-10-22): run on every step commit.
# fmt, clippy, the ratchet, and only what the change can reach (rule 3 (b), cad-te-001): the
# impact map (crates/cad-engine/tests/impact.toml, scripts/impact.py) turns the touched paths
# into the kernel test files whose examples pull a touched example in, `cargo test -p` for a
# touched crate and its direct dependents (transitive dependents are check-item's), and a
# touched gate script's own --self-test. All in the one profile; an untouched kernel-backed
# build is a hit in the run cache, not a FreeCAD run. Minutes, not hours.
#
#   scripts/check-step.sh               the paths touched against HEAD (staged, unstaged, untracked)
#   scripts/check-step.sh --paths P…    the paths P instead
#   scripts/check-step.sh --plan [P…]   print the plan, run nothing
#   scripts/check-step.sh --self-test   the impact map's red cases and a dry plan
set -euo pipefail
cd "$(dirname "$0")/.."
mode=run
case "${1:-}" in
  --self-test)
    python3 -I scripts/impact.py --self-test
    # the run store (cad-te-001 OQ2, OQ3; T6.6): the salt is what reaches FreeCAD, so a
    # checker edit keeps the store warm; a run unhit 14 days, or past the newest 2,000, goes
    source scripts/gate-lib.sh
    salted=$(run_cache_salt_files)
    grep -qx crates/cad-freecad/src/emit.rs <<<"$salted"
    grep -qx crates/cad-lower/src/lower.rs <<<"$salted"
    grep -qx crates/cad-document/src/model.rs <<<"$salted" && grep -qx crates/cad-document/src/assembly.rs <<<"$salted"
    grep -qx crates/cad-vocab/src/pack/feature.dsl <<<"$salted"
    # a pack that lowers nothing is out, and the brief's is the only one (cad-core-048 slice 0)
    ! grep -q 'pack/brief\.dsl' <<<"$salted"
    [[ $(grep -l '^; lowers nothing' crates/cad-vocab/src/pack/*.dsl) == crates/cad-vocab/src/pack/brief.dsl ]]
    grep -qx substrate/1.1.4.json <<<"$salted"
    ! grep -qE '\.profile|substrate/fusion' <<<"$salted"
    ! grep -qE 'cad-vocab/src/check\.rs|cad-lower/src/(topology|counts)\.rs|cad-document/src/(kernel|counts|profile)\.rs|cad-board/' <<<"$salted"
    t=target/prune-self-test
    rm -rf "$t" && mkdir -p "$t/old" "$t/new1"
    touch -t "$(date -v-20d +%Y%m%d%H%M)" "$t/old.run"
    for k in 1 2 3; do touch -t "$(date -v-$((4 - k))d +%Y%m%d%H%M)" "$t/new$k.run"; done
    prune_run_cache "$t" 14 2
    [[ ! -e $t/old.run && ! -e $t/old && ! -e $t/new1.run && ! -e $t/new1 && -e $t/new2.run && -e $t/new3.run ]]
    rm -rf "$t"
    echo "run store: salt and prune green"
    plan=$(scripts/check-step.sh --plan examples/bed.cad scripts/check-step.sh)
    echo "$plan"
    grep -q '^tests cad-engine .*lathe_assembly' <<<"$plan" && grep -q '^self-test ' <<<"$plan"
    echo "check-step --self-test: green"
    exit 0 ;;
  --plan) mode=plan; shift ;;
  --paths) shift ;;
  "") ;;
  *) echo "usage: $0 [--paths P… | --plan [P…] | --self-test]" >&2; exit 2 ;;
esac
if [[ $# -gt 0 ]]; then
  touched=("$@")
else
  touched=()
  while IFS= read -r p; do touched+=("$p"); done < <(
    { git diff --name-only HEAD; git ls-files --others --exclude-standard; } | LC_ALL=C sort -u)
fi
plan=$(python3 -I scripts/impact.py --reach ${touched[@]+"${touched[@]}"})
if [[ $mode == plan ]]; then
  echo "$plan"
  exit 0
fi

source scripts/gate-lib.sh
echo "check-step: ${#touched[@]} touched path(s)"
printf '  %s\n' ${touched[@]+"${touched[@]}"}
echo "plan:"
sed 's/^/  /' <<<"${plan:-nothing to test}"
stage fmt cargo fmt --all -- --check
stage clippy cargo clippy --workspace --all-targets -- -D warnings
stage ratchet scripts/check-public-api-ratchet.sh
stage "impact map" python3 -I scripts/impact.py --check
while read -r -u 3 kind rest; do
  [[ -z $kind ]] && continue
  read -r -a words <<<"$rest"
  case $kind in
    crates)
      args=(); for c in "${words[@]}"; do args+=(-p "$c"); done
      stage "pure: ${words[*]}" cargo test --profile "$GATE_PROFILE" "${args[@]}" ;;
    crate)
      run=(); is_unstored "${words[0]}" && run=(unstored)
      stage "crate: ${words[0]}" ${run[@]+"${run[@]}"} cargo test --profile "$GATE_PROFILE" -p "${words[0]}" ;;
    tests)
      run=(); is_unstored "${words[0]}" && run=(unstored)
      args=(); for t in "${words[@]:1}"; do args+=(--test "$t"); done
      stage "${words[0]}: $((${#words[@]} - 1)) test file(s)" \
        ${run[@]+"${run[@]}"} cargo test --profile "$GATE_PROFILE" -p "${words[0]}" "${args[@]}" ;;
    check-map) ;; # the impact-map stage above
    self-test)
      if [[ ${words[0]} == syntax ]]; then
        case ${words[1]} in
          *.py) stage "syntax ${words[1]}" python3 -I -c 'import ast, sys; ast.parse(open(sys.argv[1]).read())' "${words[1]}" ;;
          *) stage "syntax ${words[1]}" bash -n "${words[1]}" ;;
        esac
      else
        stage "self-test: ${words[*]}" "${words[@]}"
      fi ;;
    unmapped) echo "  (${words[0]}: reaches no test at this tier; check-item covers it)" ;;
  esac
done 3<<<"$plan"
echo "check-step: green"
