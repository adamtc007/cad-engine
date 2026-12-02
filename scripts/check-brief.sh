#!/usr/bin/env bash
# Check a brief standing by itself and print its report (T8.8, cad-core-050): the tree, the
# connections, where the design stands, the boxes and the verdicts for each state and
# alternative, side by side, and the open questions. No kernel; a try costs seconds.
#
#   scripts/check-brief.sh briefs/proa.cad
#   scripts/check-brief.sh briefs/proa.cad --sketch <dir>
#
# With --sketch (cad-core-051), a brief that checks also has its boxes drawn, from the brief
# alone: one SVG per state and alternative (three views, the envelope and its sizes, each gap
# and each limit not met marked, one scale) written into <dir>, their paths printed after the
# report.
#
# Exit 0: the brief checks, a limit not met included (a breach is a report, not an error).
# Exit 1: the brief is refused, each refusal printed at its line. Exit 2: the file is not read.
# Built in the gate's one profile (test-release), so a gate run leaves it warm.
set -euo pipefail
if [[ $# -ne 1 && ! ( $# -eq 3 && "$2" == "--sketch" ) ]]; then
  echo "usage: scripts/check-brief.sh <brief.cad> [--sketch <dir>]" >&2
  exit 2
fi
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec cargo run --quiet --profile test-release --manifest-path "$root/Cargo.toml" \
  -p cad-vocab --example check_brief -- "$@"
