#!/usr/bin/env python3
"""The build's figures a demo's README states, taken from the facts
(cad-core-018 deviation 8 ruling): a README's figure is a generated fact in
prose, so it is written from conformance/1.1.4.facts, never by hand.

    demos/figures.py --write [DEMO…]   rewrite each README's figures in place
                                       (scripts/conformance.sh --record runs it)
    demos/figures.py --check [DEMO…]   fail, naming each line, where a README's
                                       figure is not the facts' (demos/run.sh)

The figures: the `facts` block's lines (each the baseline's value for its key);
the liveness row of the build's table (`| liveness | N resolved, N ambiguous,
N lost[, N pending] |`) and a sentence counting references (`N references
resolved and N lost`); the kernel calls row (`| kernel calls | N of M`, and
`N rounds repeated` where it says so). Nothing else in a README is touched.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FACTS = ROOT / "conformance" / "1.1.4.facts"
DEMOS = ROOT / "demos"

COUNT = re.compile(r"(\d+)( references)? (resolved|ambiguous|lost|pending)\b")
CALLS = re.compile(r"(\| kernel calls \| )(\d+) of (\d+)")
REPEATED = re.compile(r"(\d+)( rounds? repeated)")


def facts(example):
    """The baseline's facts of one example, key to value."""
    out = {}
    for line in FACTS.read_text().splitlines():
        parts = line.split("\t", 2)
        if len(parts) == 3 and parts[0] == example:
            out[parts[1]] = parts[2]
    return out


def counted(value):
    """`resolved 91 ambiguous 0 …` as a map."""
    words = value.split()
    return {k: v for k, v in zip(words[::2], words[1::2])}


def figured(text):
    """The README's text with its figures the facts', and the example."""
    lines = text.split("\n")
    try:
        start = lines.index("```facts")
    except ValueError:
        return text, None
    example = None
    for line in lines[start + 1 :]:
        if line.startswith("```"):
            break
        if line.startswith("example\t"):
            example = line.split("\t", 1)[1]
    if example is None:
        return text, None
    f = facts(example)
    live = counted(f.get("liveness", ""))
    calls = f.get("kernel_budget", "")
    m = re.match(r"(\d+)/(\d+)(?:.* repeated (\d+))?", calls)
    out = []
    block = False
    for line in lines:
        if line == "```facts":
            block = True
        elif block and line.startswith("```"):
            block = False
        elif block and "\t" in line:
            key = line.split("\t", 1)[0]
            if key != "example" and key in f:
                line = f"{key}\t{f[key]}"
        elif live and (line.startswith("| liveness |") or " references resolved" in line):
            line = COUNT.sub(lambda c: f"{live.get(c[3], c[1])}{c[2] or ''} {c[3]}", line)
        elif m and line.startswith("| kernel calls |"):
            line = CALLS.sub(lambda c: f"{c[1]}{m[1]} of {m[2]}", line)
            if m[3] is not None:
                line = REPEATED.sub(lambda c: f"{m[3]}{c[2]}", line)
        out.append(line)
    return "\n".join(out), example


def main(argv):
    if not argv or argv[0] not in ("--write", "--check"):
        print(__doc__, file=sys.stderr)
        return 2
    mode, names = argv[0], argv[1:]
    readmes = (
        [DEMOS / n / "README.md" for n in names]
        if names
        else sorted(DEMOS.glob("*/README.md"))
    )
    status = 0
    for readme in readmes:
        if not readme.is_file():
            print(f"figures: no README {readme}", file=sys.stderr)
            return 2
        text = readme.read_text()
        new, _ = figured(text)
        if new == text:
            continue
        name = readme.parent.name
        if mode == "--write":
            readme.write_text(new)
            print(f"figures: {name}: rewritten from the facts")
        else:
            for old, now in zip(text.split("\n"), new.split("\n")):
                if old != now:
                    print(
                        f"figures: {name}: the README says `{old}`, the facts `{now}`"
                        " (demos/figures.py --write)",
                        file=sys.stderr,
                    )
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
