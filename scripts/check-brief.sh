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
#   scripts/check-brief.sh briefs/proa.cad --trail proa.beam.folding.pod-beam.beam-sockets
#   scripts/check-brief.sh briefs/proa.cad --against docs/eop/EOP-VS-PROA-001_v0.21.md [--in-full]
#   scripts/check-brief.sh briefs/proa-39.cad --against domains/proa_v2.cad
#   scripts/check-brief.sh domains/proa_v2.cad --against domains/proa_v1.cad
#   scripts/check-brief.sh briefs/proa.cad --print nested
#
# A statement's trail (cad-core-109; rulings on cad-core-102, question 7): --trail <path>, the
# node or connection at the path, then each thing its path is under up to its capability's
# :provides, each step's :rests-on (said, or inherited by its path) and what it serves (as said,
# or as its ends find it). The brief's alone, a drawn design's too.
#
# The brief in the other form (cad-core-103): --print nested writes it nested, each statement
# inside the thing its path is under, the statements it moved from their written place named on
# stderr; --print flat writes a nested brief's statements one to a line with their full paths.
# To standard output only, never in place. Either print writes `:allows` in the form that replaces
# it (cad-core-110): a joint's `:freedoms` on the line that makes it, a freedom defined under it
# (`turn` about, `travel` along, the world's x, y, z the length, width and height of the part moved
# against), `require … :held` in each other state where it was said `:when` one, a `:turned` line
# in a state its value there (`require … :at`), an interface's side without `:allows`, its kind the
# cause. A use is rewritten only where the brief so rewritten checks and lays out as before, every
# box, closure and limit's verdict in every state; else it is left as written, its whole joint with
# it, and named on stderr with its line and why ("not rewritten: line N: …"). A brief that says no
# `:allows` prints byte for byte.
#
# A domain's change (cad-core-080): --against <another version of the domain the design names>, a
# .cad file, answers a design with the delta between the domain it names (read from beside it,
# within the project) and the version given, statement by statement by verb and path under the
# root: each that reads differently (was, is), is gone (was) or is new (is), with the design's
# statements at that path (here) or "none here", then how many read the same. The later version
# by its file's name is "is" and the earlier "was", whichever is asked against which (cad-core-097);
# asked of a domain, there are no design's lines (cad-core-096). A regrouping reads as gone and new, never re-bound. The whole is
# always given; --in-full changes nothing. Its closing line names the version as the design would
# write it, from its own file (cad-core-081), and is not given where that version is the earlier
# by its file's name (cad-core-096). A design
# whose domain has a later version beside it (`<name>_v<n>.cad`) says so in one line of its report.
#
# A design's own part of the V&S (cad-core-080, cad-core-081): its product line's :rests-on. Each
# of its statements naming no section rests on it, and `sources` counts them so; --rests-on asked
# that section, or one under it, ends naming the design whose own part it is.
#
# The delta (cad-core-061): --against <another version of the V&S the brief names> compares the
# two section by section (by number, which may end in a letter, 4.2a; a section's text is its
# heading and all under it down to the next numbered heading, or the next heading at its own level
# or above, numbered or not) and answers with one line for each section (cad-core-062): its number
# and heading, how it reads (differently, gone, new, the same), how many statements rest on it. A
# section's statements are asked for with --rests-on. With --in-full, the whole: the sections that
# read differently, each with the statements resting on it as --rests-on gives them; the sections
# gone, with the statements left resting on nothing that exists; the sections new, nothing resting
# on them yet; and how many read the same, what rests on them standing. Asked of a drawn design that
# brings its brief in, each line also says how many lines are drawn under the section, and --in-full
# gives what is drawn under each section that reads differently, the part files and the designs to
# rebuild.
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
      && ! ( $# -eq 2 && "$2" == "--chosen" ) && ! ( $# -eq 3 && "$2" == "--against" ) \
      && ! ( $# -eq 3 && "$2" == "--trail" ) \
      && ! ( $# -eq 3 && "$2" == "--print" && ( "$3" == "nested" || "$3" == "flat" ) ) \
      && ! ( $# -eq 4 && "$2" == "--against" && "$4" == "--in-full" ) ]]; then
  echo "usage: scripts/check-brief.sh <brief.cad> [--sheets <dir> | --rests-on <section>|nothing | --chosen | --trail <path> | --against <V&S> [--in-full] | --against <domain.cad> | --print nested|flat]" >&2
  exit 2
fi
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# a drawn design that brings its brief in: what rests on a section, drawn
if [[ $# -ge 2 && "$2" != "--sheets" && "$2" != "--print" && "$2" != "--trail" && ! ( "$2" == "--against" && "$3" == *.cad ) ]] && grep -qE '^[[:space:]]*brief[[:space:]]+"' "$1" 2>/dev/null; then
  exec cargo run --quiet --profile test-release --manifest-path "$root/Cargo.toml" \
    -p cad-engine --example brief_list -- "$@"
fi
exec cargo run --quiet --profile test-release --manifest-path "$root/Cargo.toml" \
  -p cad-vocab --example check_brief -- "$@"
