#!/usr/bin/env bash
# The README's GIF (T6.7 step 5): sets the screen up for the owner to record,
# in under 40 s, the lathe going from source to its general arrangement. It
# drives Zed and FreeCAD; it records nothing. The owner starts the screen
# recorder (Cmd-Shift-5, a region round the two windows) and this script
# steps through the storyboard, one Enter a scene.
#
#   demos/gif/record.sh            warm the build, then step through
#   demos/gif/record.sh --dry-run  print the storyboard, touch nothing
#
# Before: Zed's agent panel has the cad-mcp context server (docs/zed-context-server.md);
# the release binary is built (cargo build --release -p cad-mcp).
#
# Storyboard (5 s a scene, under 40 s in all: the last held 4 s):
#   0–5    Zed, examples/lathe.cad open at its first line: the header comment
#          says what the lathe is, the `part` lines below name its sub-assemblies.
#   5–10   The agent panel, the prompt pasted (it is on the clipboard):
#          "Build examples/lathe.cad. Is anything still to be designed? What
#          freedoms does the mobility report name?"
#   10–15  Sage calls `check` (clean, no query), then `build`; the call is shown
#          running.
#   15–20  `build` answers `built`: the mates solved and consistent scroll past.
#   20–25  Sage's answer: nothing is tbd; the eight freedoms, the spindle driven
#          by the belt at 0.5, the carriage by the leadscrew at 4 mm a turn.
#   25–30  FreeCAD comes forward with the lathe's document (Assembly.FCStd from
#          the same build), the 3D view fitted, isometric.
#   30–35  The GA: demos/lathe/ga.pdf, the three views at 1:5, the balloons.
#   35–39  Hold on the GA's parts list and title block (LA-ASM-001); end.
#
# Cut anything that runs past its 5 s in the editor, not here: the build is
# warmed first (one run before recording, so that where the run store is
# shared the kernel's answers are already in it), and Sage's turn is the
# only part whose time the script cannot set.
set -euo pipefail
cd "$(dirname "$0")/../.."

PROMPT="Build examples/lathe.cad. Is anything still to be designed? What freedoms does the mobility report name?"
DOC=target/conformance/runs/lathe/0/Assembly.FCStd
GA=demos/lathe/ga.pdf

scene() { # scene <seconds> <what the owner sees>
  echo
  echo "== $1  $2"
  [[ ${DRY:-0} == 1 ]] || read -r -p "   Enter when ready… " _
}

if [[ ${1:-} == --dry-run ]]; then
  DRY=1
  sed -n '/^# Storyboard/,/^# Cut/p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
fi

[[ -x target/release/cad-mcp ]] || { echo "record: build the release first: cargo build --release -p cad-mcp" >&2; exit 2; }
[[ -f $GA ]] || { echo "record: no $GA: target/release/cad-mcp render examples/lathe.cad --sheet drawing --out demos/lathe/ga.svg" >&2; exit 2; }

echo "record: warming the build (demos/run.sh lathe), so the recorded build answers at once"
demos/run.sh lathe >/dev/null
[[ -f $DOC ]] || { echo "record: the warm build left no $DOC" >&2; exit 1; }

printf '%s' "$PROMPT" | pbcopy
echo "record: the prompt is on the clipboard"

scene "0–5" "Zed opens on examples/lathe.cad (start the recorder now)"
zed "$PWD" "$PWD/examples/lathe.cad:1"

scene "5–10" "open the agent panel (Cmd-?) and paste the prompt (Cmd-V), then Enter"
scene "10–25" "Sage checks and builds; wait for its answer naming the freedoms"

scene "25–30" "FreeCAD comes forward with the lathe's document"
open -a FreeCAD "$DOC"

scene "30–39" "the GA: the three views, the balloons, the parts list and the title block"
open "$GA"

echo
echo "record: done; stop the recorder (Cmd-Ctrl-Esc) and trim it under 40 s"
