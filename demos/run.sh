#!/usr/bin/env bash
# Run a demo (T4.6): build its example headless on the installed FreeCAD, compare
# every fact with the conformance baseline (conformance/1.1.4.facts), then hold
# the facts its README states against the build's, the figures in its prose
# among them (demos/figures.py, written from the facts at --record). Hand-run
# on the Mac; part of scripts/check-item.sh (all of them). Nothing is drawn by
# the GUI renderer.
#
#   demos/run.sh plate                    one demo
#   demos/run.sh all                      every demo, in the README's order
#
# A demo passes when no fact differs from the baseline and every stated fact is
# the build's. The run's own report is target/conformance/runs/<example>/0/run.txt
# and the comparison target/conformance/1.1.4-vs-1.1.4.md.
set -uo pipefail
cd "$(dirname "$0")/.."

FACTS=conformance/1.1.4.facts

# The demos, in the index's order (each linked as `](<name>/README.md)`).
DEMOS=($(grep -o '](\([a-z-]*\)/README.md)' demos/README.md | sed 's#^](##; s#/README.md)$##' | awk '!seen[$0]++'))

# A demo's README `facts` block: `example<TAB>name`, then the facts it states,
# key and value as the baseline records them (cad-mcp demo reads the same).
block() {
  [[ -f "demos/$1/README.md" ]] || return 1
  awk '/^```facts$/ { on = 1; next } on && /^```/ { exit } on' "demos/$1/README.md"
}
example_of() { block "$1" | awk -F'\t' '$1 == "example" { print $2; f = 1 } END { exit !f }'; }
stated() { block "$1" | awk -F'\t' '$1 != "example"'; }

run_one() {
  local demo=$1 ex
  ex=$(example_of "$demo") || { echo "demos: no demo \`$demo\` (${DEMOS[*]})" >&2; return 2; }
  echo "== $demo (examples/$ex.cad)"
  local ok=0
  # the T6 corpus only: a toolroom example of the same name is its own
  # corpus's (ruled 2026-10-27 on cad-core-024 OQ5)
  cargo run -q --profile test-release -p cad-engine --example conformance -- --corpus t6 --only "$ex" || ok=1
  echo "-- the build's facts (the baseline's, every one compared above)"
  awk -F'\t' -v ex="$ex" '$1 == ex && $2 !~ /^(fcstd|interference|export)\./' "$FACTS" | cut -f2- | cut -c1-200
  # the README's facts, each the baseline's: with nothing differing, the build's
  while IFS= read -r line; do
    if ! grep -qxF "$ex	$line" "$FACTS"; then
      echo "demos: $demo: the README states a fact the build does not report: $line" >&2
      ok=1
    fi
  done < <(stated "$demo")
  # the figures its prose states (liveness, kernel calls), the facts' too
  python3 -I demos/figures.py --check "$demo" || ok=1
  if [[ "$demo" == broken-reference ]]; then
    # the refusals in full, as the run reported them
    grep -E "ReferenceLost" "target/conformance/runs/$ex/0/run.txt" >/dev/null || {
      echo "demos: broken-reference: no reference Lost in run.txt" >&2
      ok=1
    }
  fi
  if [[ $ok == 0 ]]; then echo "demos: $demo: green"; else echo "demos: $demo: RED" >&2; fi
  return $ok
}

[[ $# == 1 ]] || { echo "usage: demos/run.sh <${DEMOS[*]// /|}|all>" >&2; exit 2; }
if [[ "$1" == all ]]; then
  status=0
  for d in "${DEMOS[@]}"; do run_one "$d" || status=1; done
  [[ $status == 0 ]] && echo "demos: all green"
  exit $status
fi
run_one "$1"
