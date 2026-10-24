#!/usr/bin/env bash
# Run a demo (T4.6): build its example headless on the installed FreeCAD, compare
# every fact with the conformance baseline (conformance/1.1.4.facts), then hold
# the facts its README states against the build's. Hand-run on the Mac; part of
# scripts/check-item.sh (all of them). Nothing is drawn by the GUI renderer.
#
#   demos/run.sh plate                    one demo
#   demos/run.sh all                      every demo, in the README's order
#
# A demo passes when no fact differs from the baseline and every stated fact is
# the build's. The run's own report is target/conformance/runs/<example>/0/run.txt
# and the comparison target/conformance/1.1.4-vs-1.1.4.md.
set -uo pipefail
cd "$(dirname "$0")/.."

DEMOS=(plate spindle-housing-drawing spindle-housing-choice broken-reference headstock lathe)
FACTS=conformance/1.1.4.facts

# The example each demo builds.
example_of() {
  case "$1" in
    broken-reference) echo spindle-housing-plugged ;;
    plate | spindle-housing-drawing | spindle-housing-choice | headstock | lathe) echo "$1" ;;
    *) return 1 ;;
  esac
}

# The facts each README states, key and value as the baseline records them.
stated() {
  case "$1" in
    plate) printf '%s\n' \
      'status	built' \
      'body.volume	7214.6018' \
      'feature.pad	predicted (8,12,6,6,1,0) solids 1' \
      'feature.hole	predicted (10,15,7,9,1,1) solids 1' \
      'kernel_budget	1/200 shared 0 repeated 0' ;;
    spindle-housing-drawing) printf '%s\n' \
      'status	built' \
      'dimension.bore-diameter	Some(40.0) drawn Some("⌀40.00 mm")' \
      'dimension.overall-length	Some(120.0) drawn Some("120.00 mm")' \
      'dimension.overall-height	Some(60.0) drawn Some("60.00 mm")' \
      'dimension.bolts-across	Some(80.0) drawn Some("80.00 mm")' \
      'feature.lead-in	settled (27,41,16,26,1,5) solids 1' \
      'interface.bore	resolved to Face15' ;;
    spindle-housing-choice) printf '%s\n' \
      'status	built' \
      'choice.flange-edges	Some("3 mm") of ["5 mm", "3 mm"], refuted [("5 mm", "the kernel'"'"'s body is not one valid solid from `flange-edges` on (valid False, solids 2)")]' \
      'rehearsal_budget	4/50' ;;
    broken-reference) printf '%s\n' \
      'status	failed' \
      'liveness	resolved 11 ambiguous 0 lost 2 pending 0 needs-rehearsal 1' ;;
    headstock) printf '%s\n' \
      'status	built' \
      'dimension.housing-length	Some(220.0) drawn Some("220.00 mm")' \
      'dimension.centre-height	Some(110.0) drawn Some("110.00 mm")' \
      'liveness	resolved 89 ambiguous 0 lost 0 pending 0 needs-rehearsal 6' ;;
    lathe) printf '%s\n' \
      'status	partial' \
      'interface.base	pending: the part itself: `tailstock` is tbd (`tailstock`)' \
      'interface.saddle	pending: the part itself: `carriage` is tbd (`carriage`)' \
      'interface.mount	pending: the part itself: `feed` is tbd (`feed`)' \
      'interface.pulley	pending: the part itself: `drive` is tbd (`drive`)' \
      'liveness	resolved 51 ambiguous 0 lost 0 pending 8 needs-rehearsal 9' ;;
  esac
}

run_one() {
  local demo=$1 ex
  ex=$(example_of "$demo") || { echo "demos: no demo \`$demo\` (${DEMOS[*]})" >&2; return 2; }
  echo "== $demo (examples/$ex.cad)"
  local ok=0
  cargo run -q --release -p cad-engine --example conformance -- --only "$ex" || ok=1
  echo "-- the build's facts (the baseline's, every one compared above)"
  awk -F'\t' -v ex="$ex" '$1 == ex && $2 !~ /^(fcstd|interference|export)\./' "$FACTS" | cut -f2- | cut -c1-200
  # the README's facts, each the baseline's: with nothing differing, the build's
  while IFS= read -r line; do
    if ! grep -qxF "$ex	$line" "$FACTS"; then
      echo "demos: $demo: the README states a fact the build does not report: $line" >&2
      ok=1
    fi
  done < <(stated "$demo")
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
