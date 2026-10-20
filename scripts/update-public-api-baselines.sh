#!/usr/bin/env bash
# Rewrite public-api/<crate>.txt from `cargo public-api`, after the diff the
# ratchet printed has been reviewed. Budgets are not touched here: a crate over
# its budget needs its line in public-api/budgets.txt raised by hand, with the
# reason. Prints each crate's counts.
source "$(dirname "$0")/public-api-lib.sh"
needs_tools
mkdir -p "$ROOT/public-api"
printf '%-12s %6s %6s %6s %8s %s\n' crate items names fields fns budget
for c in $(crates); do
  out="$ROOT/public-api/$c.txt"
  surface "$c" > "$out"
  printf '%-12s %6d %6d %6d %8d %s\n' "$c" "$(grep -c . "$out" || true)" \
    "$(api_names < "$out")" "$(pub_fields < "$out")" "$(hand_written_fns < "$out")" \
    "$(budget_of "$c" 2>/dev/null || true)"
done
