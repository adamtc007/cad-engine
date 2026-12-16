#!/usr/bin/env bash
# The public-API ratchet (AGENTS rule 14). For every crate:
#   * the root exposes `pub mod api` and nothing else;
#   * `cargo public-api` equals the reviewed baseline public-api/<crate>.txt;
#   * the hand-written functions (free and inherent; a trait's methods are the
#     trait's) are within the crate's budget in public-api/budgets.txt;
#   * the clusters (2026-10-23): the names each source module contributes to
#     `api` are reported, a module past 12 has a ceiling in public-api/ceilings.txt
#     that may fall and may not rise (cad-core-083), and a crate past
#     40 names must reach them through groups (`api::drawing::…`), never flat
#     (scripts/public-api-clusters.py).
# Surface growth is a reviewed diff: regenerate the baseline with
# scripts/update-public-api-baselines.sh and, past the budget, raise the budget
# line in the same commit with the reason beside it.
source "$(dirname "$0")/public-api-lib.sh"
needs_tools
[ -f "$ROOT/public-api/budgets.txt" ] || die "public-api/budgets.txt is missing"
failures=""
summary=""
for c in $(crates); do
  lib="$ROOT/crates/$c/src/lib.rs"
  roots=$(grep -nE '^pub' "$lib" | grep -vE '^[0-9]+:pub mod api( \{|;)\s*$' || true)
  [ -z "$roots" ] || failures+="$c: the root exposes more than \`pub mod api\`:"$'\n'"$roots"$'\n'
  grep -qE '^pub mod api( \{|;)' "$lib" || failures+="$c: the root has no \`pub mod api\`"$'\n'
  baseline="$ROOT/public-api/$c.txt"
  if [ ! -f "$baseline" ]; then
    failures+="$c: no baseline at public-api/$c.txt"$'\n'
    continue
  fi
  now=$(surface "$c") || { failures+="$c: cargo public-api failed"$'\n'; continue; }
  drift=$(diff "$baseline" <(printf '%s\n' "$now") || true)
  [ -z "$drift" ] || failures+="$c: the public surface differs from its baseline (review it, then scripts/update-public-api-baselines.sh):"$'\n'"$drift"$'\n'
  fns=$(printf '%s\n' "$now" | hand_written_fns)
  budget=$(budget_of "$c")
  if [ -z "$budget" ]; then
    failures+="$c: no budget line in public-api/budgets.txt ($fns hand-written fns now)"$'\n'
  elif [ "$fns" -gt "$budget" ]; then
    failures+="$c: $fns hand-written fns, over the budget of $budget; raising it is a reviewed change with its reason"$'\n'
  fi
  summary+="$c $fns/${budget:-?}  "
done
clusters=$(python3 -I "$ROOT/scripts/public-api-clusters.py" "$ROOT") || failures+="the clusters:"$'\n'"$clusters"$'\n'
[ -z "$failures" ] || die "$failures"
printf 'public-api clusters, names each source module contributes to `api`:\n%s\n' "$clusters"
echo "public-api: roots are \`pub mod api\` only; surfaces equal their baselines; fns within budget ($summary)"
