#!/usr/bin/env bash
# The conformance runner (V&S "Substrate change detection", behaviour level;
# Law 13): build every examples/*.cad and compare each one's facts and
# normalised outputs with the recorded baseline, conformance/<version>.facts;
# and the toolroom corpus, examples/toolroom-lathe/*.cad, against its own,
# conformance/<version>.toolroom.facts (cad-core-024; `--corpus t6|toolroom`
# runs one).
#
#   scripts/conformance.sh --record      record the installed FreeCAD's facts
#   scripts/conformance.sh               compare the installed FreeCAD with 1.1.4
#   scripts/conformance.sh --repeat 5    build each example 5 times: byte-stable?
#                                        (and was the machine quiet: load average
#                                        before and after, cad-asm-006 ruling 3)
#   ... --gui                            and draw SVG and PDF with the GUI renderer,
#                                        adding them to the claim; by default only
#                                        the headless artefacts are built and compared
#                                        (cad-asm-007 ruling 1)
#
# Each run leaves target/conformance/runs/<example>/<k>/run.txt: its status and
# every failure in full; a run that differs is printed with both values in full.
#
#   scripts/conformance.sh --substrate fusion [--record | --repeat N | --only NAME]
#                                        the same suite on Fusion (T5.5): live, CAD_FUSION=1
#                                        with the add-in up; one facts file for the kernel,
#                                        conformance/fusion-<version>.facts; a Fusion version
#                                        with no record is refused, adopted by --record.
#                                        Tranche exit only; the gates never start Fusion.
#
# With FREECAD_NEXT naming another FreeCAD (its freecadcmd, or the .app), the
# comparison is run on it too: the schema drift is reported, not refused
# (CAD_SUBSTRATE_DRIFT=report), and nothing is fixed. Reports go to
# target/conformance/<version>-vs-1.1.4.md. Tranche exit only, never inline.
set -uo pipefail
cd "$(dirname "$0")/.."
run() { cargo run -q --profile test-release -p cad-engine --example conformance -- "$@"; }
run "$@"
status=$?
# the second substrate has its own facts file and no figures or second FreeCAD to compare
if [[ " $* " == *" --substrate fusion "* ]]; then
  exit $status
fi
# a recorded baseline moves the figures the demos' READMEs state: written from
# the facts, never by hand (cad-core-018 deviation 8 ruling)
if [[ $status == 0 && " $* " == *" --record "* ]]; then
  python3 -I demos/figures.py --write || status=1
fi
if [[ -n "${FREECAD_NEXT:-}" && " $* " != *" --record "* && " $* " != *" --repeat "* ]]; then
  next="$FREECAD_NEXT"
  [[ -d "$next" ]] && next="$next/Contents/Resources/bin/freecadcmd"
  if [[ -x "$next" ]]; then
    echo "conformance: FREECAD_NEXT=$next"
    FREECADCMD="$next" CAD_SUBSTRATE_DRIFT=report run "$@" || status=1
  else
    echo "conformance: FREECAD_NEXT=$FREECAD_NEXT is not an executable FreeCAD" >&2
    status=1
  fi
elif [[ -z "${FREECAD_NEXT:-}" ]]; then
  echo "conformance: FREECAD_NEXT is not set: no second FreeCAD to compare"
fi
exit $status
