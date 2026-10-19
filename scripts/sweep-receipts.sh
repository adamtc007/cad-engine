#!/bin/sh
# Sweep inbox receipts from every worktree of this repo into ~/eop-inbox (never overwrite).
INBOX="${EOP_INBOX:-$HOME/eop-inbox}"; mkdir -p "$INBOX/done"
n=0
for wt in $(git worktree list --porcelain | awk '/^worktree /{print $2}'); do
  for r in "$wt"/receipts/inbox/*.md; do
    case "$(basename "$r")" in README.md) continue;; esac
    [ -e "$r" ] || continue
    b=$(basename "$r")
    if [ ! -e "$INBOX/$b" ] && [ ! -e "$INBOX/done/$b" ]; then cp "$r" "$INBOX/$b" && n=$((n+1)); fi
  done
done
echo "swept $n new receipt(s) into $INBOX"
# AGENTS.md rule 8: the line of intent. A receipt names the prompt it answers (its ID matches
# its file name) and the dispatch/tranche item it serves. A break is reported as a halt.
for r in "$INBOX"/*.md; do
  [ -e "$r" ] || continue
  b=$(basename "$r" .md); id=${b%-R[0-9]*}
  grep -q "^## ID" "$r" || { echo "  HALT rule 8: $b has no ## ID"; continue; }
  sed -n '/^## ID/,/^## /p' "$r" | grep -q "$id" || echo "  HALT rule 8: $b's ## ID does not name $id"
  sed -n '/^## ID/,/^## /p' "$r" | grep -qiE 'dispatch|tranche|ruling|sub-item|V&S|§' \
    || echo "  HALT rule 8: $b's ## ID names no dispatch item, tranche or ruling"
done
ls "$INBOX"/*.md 2>/dev/null | sed 's#.*/##' | sed 's/^/  pending: /'
