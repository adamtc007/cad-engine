"""The rule 14 clusters (AGENTS rule 14, 2026-10-23), read from each crate's
`pub mod api` in its lib.rs: the names each source module contributes to
`api`, and the groups (`api::drawing::…`) they are reached through.

    python3 -I scripts/public-api-clusters.py ROOT

prints one line per crate: its names, its groups and each source module's
count, and a review line for each module past 12. It exits 1 if a crate past
40 names re-exports any directly in `api` rather than in a group (a grouped
surface is what an agent reads to find the seam). The test fixtures are not
surface and are not counted.
"""

import os
import re
import sys

MODULE_LIMIT = 12
CRATE_LIMIT = 40


def body_of(text, start):
    """The text inside the braces opening at or after `start`."""
    i = text.index("{", start)
    depth = 0
    for j in range(i, len(text)):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return text[i + 1 : j]
    raise ValueError("unbalanced braces")


def names(use_list):
    return [n for n in re.split(r"[,\s]+", use_list.strip("{}")) if n]


def uses(text):
    """Each `pub use <path>::<names>;` in `text`: (source module, names)."""
    for m in re.finditer(r"pub use ([A-Za-z_:]+?)::(\{[^;]*\}|[A-Za-z_0-9*]+);", text, re.S):
        yield m.group(1).removeprefix("crate::"), names(m.group(2))


def without_groups(text):
    """`text` with every `pub mod <name> { … }` cut out."""
    out, i = "", 0
    for m in re.finditer(r"pub mod [a-z_]+ \{", text):
        if m.start() < i:
            continue
        out += text[i : m.start()]
        inner = body_of(text, m.start())
        i = text.index(inner, m.start()) + len(inner) + 1
    return out + text[i:]


def main(root):
    failed = False
    for crate in sorted(os.listdir(os.path.join(root, "crates"))):
        lib = os.path.join(root, "crates", crate, "src", "lib.rs")
        if not os.path.exists(lib):
            continue
        text = open(lib).read()
        if "pub mod api" not in text:
            continue
        api = body_of(text, text.index("pub mod api"))
        api = re.sub(
            r"#\[cfg\(any\(test, feature = \"test-fixtures\"\)\)\]\s*pub mod fixtures \{.*?\n    \}",
            "",
            api,
            flags=re.S,
        )
        modules, groups = {}, {}
        for m in re.finditer(r"pub mod ([a-z_]+) \{", api):
            groups[m.group(1)] = sum(len(n) for _, n in uses(body_of(api, m.start())))
        for module, ns in uses(api):
            modules[module] = modules.get(module, 0) + len(ns)
        total = sum(modules.values())
        direct = sum(len(n) for _, n in uses(without_groups(api)))
        by_count = sorted(modules.items(), key=lambda kv: (-kv[1], kv[0]))
        shape = " ".join(f"{g}={n}" for g, n in groups.items()) if groups else "flat"
        print(f"  {crate} {total} [{shape}]: " + " ".join(f"{m}={n}" for m, n in by_count))
        for m, n in by_count:
            if n > MODULE_LIMIT:
                print(f"    review: {crate} `{m}` contributes {n} names (past {MODULE_LIMIT})")
        if total > CRATE_LIMIT and direct > 0:
            print(f"    {crate}: {total} names, {direct} of them directly in `api`: past {CRATE_LIMIT}, group them by layer")
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
