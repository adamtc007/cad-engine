#!/usr/bin/env bash
# Check a brief standing by itself and print its report (T8.8, cad-core-050): the tree, the
# connections, where the design stands, the boxes and the verdicts for each state and
# alternative, side by side, and the open questions. No kernel; a try costs seconds.
#
#   scripts/check-brief.sh briefs/proa.cad
#   scripts/check-brief.sh briefs/proa.cad --sheets <dir>
#   scripts/check-brief.sh briefs/proa.cad --rests-on 4.1
#   scripts/check-brief.sh briefs/proa.cad --rests-on nothing
#   scripts/check-brief.sh briefs/proa.cad --chosen
#
# What the brief's statements rest on (cad-core-056), the list alone: --rests-on <section>, the
# statements resting on that section of the V&S the product names (and on the sections under it)
# and the modules whose capability does; --rests-on nothing, the statements that say neither
# what they rest on nor what was chosen; --chosen, each thing chosen, with its text. The V&S
# (`:vision-and-scope`) is read from beside the brief, and a section it does not have is an open
# question in the report.
#
# With --sheets (cad-core-051), a brief that checks also has its boxes drawn, from the brief
# alone: one SVG per state and alternative (three views, the envelope and its sizes, each gap
# and each limit not met marked, one scale) written into <dir>, their paths printed after the
# report.
#
# Asked of a drawn design that brings its brief in (`brief "../../briefs/proa.cad"`, cad-core-058):
# --rests-on <section> gives the brief's list, then what is drawn under the section (each `realise`
# line whose path rests on it, its own line or any line above it, and the states it is drawn in),
# the part files those instances are made from, and the designs to rebuild; --rests-on nothing and
# --chosen give the brief's list alone. Each state of the design is checked, no kernel.
#
#   scripts/check-brief.sh examples/proa/platform.cad --rests-on 4.2
#
# Exit 0: the brief checks, a limit not met included (a breach is a report, not an error).
# Exit 1: the brief is refused, each refusal printed at its line. Exit 2: the file is not read.
# Built in the gate's one profile (test-release), so a gate run leaves it warm.
set -euo pipefail
if [[ $# -ne 1 && ! ( $# -eq 3 && ( "$2" == "--sheets" || "$2" == "--rests-on" ) ) \
      && ! ( $# -eq 2 && "$2" == "--chosen" ) ]]; then
  echo "usage: scripts/check-brief.sh <brief.cad> [--sheets <dir> | --rests-on <section>|nothing | --chosen]" >&2
  exit 2
fi
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# a drawn design that brings its brief in: what rests on a section, drawn
if [[ $# -ge 2 && "$2" != "--sheets" ]] && grep -qE '^[[:space:]]*brief[[:space:]]+"' "$1" 2>/dev/null; then
  exec cargo run --quiet --profile test-release --manifest-path "$root/Cargo.toml" \
    -p cad-engine --example brief_list -- "$@"
fi
exec cargo run --quiet --profile test-release --manifest-path "$root/Cargo.toml" \
  -p cad-vocab --example check_brief -- "$@"
