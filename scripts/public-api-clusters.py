"""The rule 14 clusters (AGENTS rule 14, 2026-10-23), read from each crate's
`pub mod api` in its lib.rs: the names each source module contributes to
`api`, and the groups (`api::drawing::…`) they are reached through.

    python3 -I scripts/public-api-clusters.py ROOT

prints one line per crate: its names, its groups and each source module's
count, and a review line for each module past 12. It exits 1 if a crate past
40 names re-exports any directly in `api` rather than in a group (a grouped
surface is what an agent reads to find the seam). The test fixtures are not
surface and are not counted.

A module past 12 has a line in public-api/ceilings.txt, `<crate> <module>
<ceiling> # <reason>` (cad-core-083). The script fails: a module past 12 with
no line; a count above its ceiling; a count below it (lower the line, so no
slack is held); a line for a module now at or below 12; a line it cannot read.

    python3 -I scripts/public-api-clusters.py --self-test
"""

import os
import re
import sys
import tempfile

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


def read_ceilings(root):
    """public-api/ceilings.txt as ({(crate, module): ceiling}, [problems])."""
    ceilings, problems = {}, []
    path = os.path.join(root, "public-api", "ceilings.txt")
    if not os.path.exists(path):
        return ceilings, ["public-api/ceilings.txt is missing: create it, one line per module past %d" % MODULE_LIMIT]
    for n, line in enumerate(open(path).read().splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        parts = line.split()
        if len(parts) != 3 or not parts[2].isdigit():
            problems.append(f"ceilings.txt line {n}: not `<crate> <module> <ceiling> # <reason>`; fix the line")
        elif (parts[0], parts[1]) in ceilings:
            problems.append(f"ceilings.txt line {n}: {parts[0]} `{parts[1]}` appears twice; delete one")
        else:
            ceilings[(parts[0], parts[1])] = int(parts[2])
    return ceilings, problems


def ceiling_failures(counts, ceilings):
    """One line per failure; `counts` is {(crate, module): names}."""
    out = []
    for (crate, m), n in sorted(counts.items()):
        c = ceilings.get((crate, m))
        if n > MODULE_LIMIT and c is None:
            out.append(f"{crate} `{m}` contributes {n} names, past {MODULE_LIMIT}, with no ceiling: split the module, or add `{crate} {m} {n} # reason` to public-api/ceilings.txt with a ruling")
        elif c is not None and n > c:
            out.append(f"{crate} `{m}` contributes {n} names, over its ceiling of {c}: shrink the module; raising the ceiling needs a ruling")
        elif c is not None and n < c and n > MODULE_LIMIT:
            out.append(f"{crate} `{m}` contributes {n} names, under its ceiling of {c}: lower the line in public-api/ceilings.txt to {n}")
    for (crate, m), c in sorted(ceilings.items()):
        if counts.get((crate, m), 0) <= MODULE_LIMIT:
            out.append(f"ceilings.txt names {crate} `{m}`, now at {counts.get((crate, m), 0)} (at or below {MODULE_LIMIT}): delete the line")
    return out


def main(root):
    failed = False
    counts = {}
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
        for m, n in modules.items():
            counts[(crate, m)] = n
        total = sum(modules.values())
        direct = sum(len(n) for _, n in uses(without_groups(api)))
        by_count = sorted(modules.items(), key=lambda kv: (-kv[1], kv[0]))
        shape = " ".join(f"{g}={n}" for g, n in groups.items()) if groups else "flat"
        print(f"  {crate} {total} [{shape}]: " + " ".join(f"{m}={n}" for m, n in by_count))
        for m, n in by_count:
            if n > MODULE_LIMIT:
                print(f"    ceiling: {crate} `{m}` contributes {n} names (past {MODULE_LIMIT})")
        if total > CRATE_LIMIT and direct > 0:
            print(f"    {crate}: {total} names, {direct} of them directly in `api`: past {CRATE_LIMIT}, group them by layer")
            failed = True
    ceilings, problems = read_ceilings(root)
    for line in problems + ceiling_failures(counts, ceilings):
        print(f"    {line}")
        failed = True
    return 1 if failed else 0


def fixture(root, module_names, ceilings):
    """A tree with one crate `fx` whose module `m` contributes `module_names` names."""
    os.makedirs(os.path.join(root, "crates", "fx", "src"))
    os.makedirs(os.path.join(root, "public-api"))
    names = ", ".join(f"N{i}" for i in range(module_names))
    with open(os.path.join(root, "crates", "fx", "src", "lib.rs"), "w") as f:
        f.write("pub mod api {\n    pub use crate::m::{" + names + "};\n}\n")
    with open(os.path.join(root, "public-api", "ceilings.txt"), "w") as f:
        f.write(ceilings)


def self_test():
    cases = [  # name, names in `m`, ceilings.txt, expected exit
        ("green: 14 names, ceiling 14", 14, "fx m 14 # reason\n", 0),
        ("green: 12 names, no line", 12, "", 0),
        ("red: 14 names, no line", 14, "", 1),
        ("red: 15 names, ceiling 14", 15, "fx m 14 # reason\n", 1),
        ("red: 13 names, ceiling 14", 13, "fx m 14 # reason\n", 1),
        ("red: 12 names, line left", 12, "fx m 14 # reason\n", 1),
    ]
    bad = 0
    for name, n, text, want in cases:
        with tempfile.TemporaryDirectory() as d:
            fixture(d, n, text)
            got = main(d)
        ok = got == want
        bad += not ok
        print(f"self-test {'ok  ' if ok else 'FAIL'} {name} (exit {got}, want {want})")
    print("public-api-clusters --self-test: " + ("green" if not bad else f"{bad} FAILED"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else main(sys.argv[1]))
