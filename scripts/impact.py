#!/usr/bin/env python3
"""The impact map check-step decides by (AGENTS rule 3 (b); cad-te-001).

`crates/cad-engine/tests/impact.toml` is generated here, never edited by hand:

* for each kernel test file (an integration test of a crate that reaches FreeCAD:
  cad-freecad and every crate depending on it), the examples it names, closed over
  the examples' own `part` / `library` / `import` / `brief` lines, so a test depends on
  every file its examples pull in (a file read upward from its design, inside the project,
  by its path from examples/, `../<path>`: cad-core-058); and the test-tree files it shares (`mod common;`, a
  data directory it reads);
* for each workspace crate, whether it is pure (no FreeCAD) and its direct
  dependents (normal and dev edges, from `cargo metadata`).
  A dependent that reaches the crate by a dev edge only, and whose integration tests are
  the only files naming it, is listed by those tests (`dev_tests`): they run by name, not
  the dependent's whole suite (cad-core-035-R5: an edit of cad-fusion's emitter ran all
  of cad-engine, 692 s, for one test binary).
* the recorded facts and the pinned substrate (`conformance/`, `substrate/`; cad-core-064
  ruling 5): a kernel test file that names one of the two directories in a string literal
  lists it among its files (it builds the file's name, so the directory, not the file); a
  crate whose source compiles a pinned file in (`include_bytes!`) lists that file (`data`)
  and runs whole, with its dependents, when it changes; a pure crate whose tests read the
  directory lists it (`test_data`) and runs whole, alone.

A test names an example by a string literal (`"bed.cad"`, `include_str!` of a path,
a design's `part \\"spindle.cad\\"` written inline), or, in a file that builds
`format!("{name}.cad")`, by the stem it passes (`built("shop")`). Copying the whole
examples directory into a scratch project is not a dependency: what the scratch
design builds is what its source names, and the kernel result cache keys on that.

    scripts/impact.py              regenerate the map
    scripts/impact.py --check      fail if the map is stale (check-item, check-step)
    scripts/impact.py --reach P…   the plan for touched paths P: one line per stage
    scripts/impact.py --self-test  the red cases (bed.cad, shop.cad, a leaf crate)
"""

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "examples"
MAP = ROOT / "crates/cad-engine/tests/impact.toml"
KERNEL_ROOT = "cad-freecad"
RULE8 = "crates/cad-freecad/tests/rule8.rs"

# A gate script touched runs its own --self-test only; one with none is syntax-checked.
SELF_TESTS = {
    "scripts/check-step.sh": "scripts/check-step.sh --self-test",
    "scripts/gate-lib.sh": "scripts/check-step.sh --self-test",
    "scripts/impact.py": "python3 -I scripts/impact.py --self-test",
    "scripts/public-api-clusters.py": "python3 -I scripts/public-api-clusters.py --self-test",
    "scripts/register.py": "python3 -I scripts/test_register.py",
    "scripts/test_register.py": "python3 -I scripts/test_register.py",
}
# Paths that change every build: the whole workspace is reached.
EVERYTHING = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rust-toolchain", ".cargo/config.toml"}

NAMED = re.compile(r'"([^"\\]*?[A-Za-z0-9_.-]+\.(?:cad|step))\\?"')
STEM = re.compile(r'"([a-z0-9][a-z0-9-]*)"')
BY_STEM = re.compile(r'\{[a-z_]*\}\.cad')
# the recorded facts and the pinned substrate: a string literal naming the directory
DATA = ("conformance", "substrate")
READS = re.compile(r'"(?:[^"\n]*/)?(' + "|".join(DATA) + r')(?:/[^"\n]*)?"')
INCLUDES = re.compile(r'include_(?:bytes|str)!\(\s*"(?:\.\./)*((?:' + "|".join(DATA) + r')/[^"]+)"')
PULLS = re.compile(r'^\s*(?:part|library|import|brief)\s+"([^"]+)"', re.M)


def crates():
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
            cwd=ROOT, check=True, capture_output=True, text=True,
        ).stdout
    )
    pkgs = {p["name"]: p for p in meta["packages"]}
    deps = {
        n: sorted({d["name"] for d in p["dependencies"] if d.get("path") and d["name"] != n})
        for n, p in pkgs.items()
    }
    normal = {
        n: {d["name"] for d in p["dependencies"] if d.get("path") and d["kind"] is None}
        for n, p in pkgs.items()
    }
    kernel = {KERNEL_ROOT}
    while True:
        more = {n for n, ds in normal.items() if ds & kernel} - kernel
        if not more:
            break
        kernel |= more
    dir_of = {n: Path(p["manifest_path"]).parent.relative_to(ROOT).as_posix() for n, p in pkgs.items()}
    out = {}
    for n in sorted(pkgs):
        whole, named = [], []
        for m in sorted(m for m, ds in deps.items() if n in ds):
            only = None if n in normal[m] or pure_of(kernel, m) else dev_tests(dir_of[m], n)
            if only:
                named += [f"{m}/{stem}" for stem in only]
            else:
                whole.append(m)
        out[n] = {"dir": dir_of[n], "pure": n not in kernel, "dependents": whole, "dev_tests": named,
                  "data": compiled_in(dir_of[n]),
                  "test_data": test_reads(dir_of[n]) if n not in kernel else []}
    return out


def reads(src):
    """The data directories (`conformance/`, `substrate/`) a source names in a string literal."""
    return sorted({f"{d}/" for d in READS.findall(src)})


def compiled_in(crate_dir):
    """The files under `conformance/` or `substrate/` the crate's source compiles in."""
    return sorted({i for f in sorted((ROOT / crate_dir / "src").rglob("*.rs"))
                   for i in INCLUDES.findall(f.read_text())})


def test_reads(crate_dir):
    """The data directories the crate's integration tests read (a pure crate runs whole)."""
    tdir = ROOT / crate_dir / "tests"
    return sorted({d for f in sorted(tdir.glob("*.rs")) for d in reads(f.read_text())}) if tdir.is_dir() else []


def pure_of(kernel, m):
    """Whether `m` has no kernel test files to pick among: it runs whole."""
    return m not in kernel


def dev_tests(crate_dir, dep):
    """The integration tests of the crate at `crate_dir` that name `dep`, when they are the
    only files of the crate that do (it reaches `dep` by a dev edge, so no source or example
    can without being a build error in a normal build; a unit test in source, or a test
    module directory, still can): `None` where any other file names it, or none does."""
    word = re.compile(rf"\b{re.escape(dep.replace('-', '_'))}\b")
    root = ROOT / crate_dir
    stems = set()
    for f in sorted(root.rglob("*.rs")):
        rel = f.relative_to(root)
        if rel.parts[0] == "target" or not word.search(f.read_text()):
            continue
        if len(rel.parts) == 2 and rel.parts[0] == "tests":
            stems.add(rel.stem)
        else:
            return None
    return sorted(stems) or None


def pulled(example, seen):
    """`example` (its path under examples/) and every example file it pulls in,
    transitively: a `part` / `library` / `import` line names a file beside the one
    that writes it (examples/toolroom-lathe/ is a corpus of its own, cad-core-024)."""
    if example in seen:
        return
    path = EXAMPLES / example
    if not path.is_file():
        return
    seen.add(example)
    if path.suffix == ".cad":
        for name in PULLS.findall(path.read_text()):
            beside = (path.parent / name).resolve()
            try:
                pulled(beside.relative_to(EXAMPLES.resolve()).as_posix(), seen)
            except ValueError:
                # a file read upward, outside examples/ and inside the project
                # (cad-core-058): by its path from examples/
                try:
                    inside = beside.relative_to(ROOT).as_posix()
                except ValueError:
                    continue
                pulled(f"../{inside}", seen)


def named_example(literal):
    """The example a test's string literal names, as its path under examples/: the
    part after `examples/` where the literal has it, else the literal as written,
    else its file name; `None` where no such file is."""
    tries = []
    if "examples/" in literal:
        tries.append(literal.rsplit("examples/", 1)[1])
    tries += [literal.lstrip("./"), Path(literal).name]
    return next((t for t in tries if (EXAMPLES / t).is_file()), None)


def tests(crate_dir):
    out = {}
    tdir = ROOT / crate_dir / "tests"
    if not tdir.is_dir():
        return out
    subdirs = sorted(d.name for d in tdir.iterdir() if d.is_dir())
    stems = {p.stem for p in EXAMPLES.glob("*.cad")}
    for f in sorted(tdir.glob("*.rs")):
        src = f.read_text()
        named = {e for n in NAMED.findall(src) if (e := named_example(n))}
        if BY_STEM.search(src):
            named |= {f"{s}.cad" for s in STEM.findall(src) if s in stems}
        seen = set()
        for n in named:
            pulled(n, seen)
        files = []
        for d in subdirs:
            if re.search(rf'\bmod {re.escape(d)};|"{re.escape(d)}"|[/"]{re.escape(d)}/', src):
                files.append(f"{crate_dir}/tests/{d}/")
        files += reads(src)
        out[f.stem] = {"examples": sorted(seen), "files": files}
    return out


def generate():
    cs = crates()
    lines = [
        "# The impact map (AGENTS rule 3 (b), cad-te-001): generated by scripts/impact.py, never edited.",
        "# check-step runs the kernel test files a touched path reaches; check-item fails if this is stale.",
        "",
    ]
    for n, c in cs.items():
        lines += [
            f'[crates."{n}"]',
            f'dir = "{c["dir"]}"',
            f'pure = {"true" if c["pure"] else "false"}',
            "dependents = [" + ", ".join(f'"{d}"' for d in c["dependents"]) + "]",
            # dependents by a dev edge that only some of their test files name: those run by name
            "dev_tests = [" + ", ".join(f'"{d}"' for d in c["dev_tests"]) + "]",
            # files under conformance/ or substrate/ that change the crate's own run: it runs whole
            "data = [" + ", ".join(f'"{d}"' for d in c["data"]) + "]",
            # data directories a pure crate's tests read: it runs whole, alone
            "test_data = [" + ", ".join(f'"{d}"' for d in c["test_data"]) + "]",
            "",
        ]
    for n, c in cs.items():
        if c["pure"]:
            continue
        for stem, t in tests(c["dir"]).items():
            lines += [
                f'[tests."{n}/{stem}"]',
                "examples = [" + ", ".join(f'"{e}"' for e in t["examples"]) + "]",
                "files = [" + ", ".join(f'"{x}"' for x in t["files"]) + "]",
                "",
            ]
    return "\n".join(lines).rstrip() + "\n"


def load(text=None):
    return tomllib.loads(text if text is not None else MAP.read_text())


def reach(paths, m):
    """The plan for touched `paths` under map `m`: {"crates": set, "tests": {crate: set},
    "self_tests": set, "check_map": bool, "unmapped": list}."""
    cs, ts = m["crates"], m.get("tests", {})
    whole, picked, selfs, unmapped = set(), {}, set(), []
    check_map = False

    def crate_touched(n):
        whole.add(n)
        whole.update(cs[n]["dependents"])
        for key in cs[n].get("dev_tests", []):
            crate, stem = key.split("/", 1)
            picked.setdefault(crate, set()).add(stem)

    for p in paths:
        p = p.rstrip("/")
        if p in EVERYTHING:
            for n in cs:
                whole.add(n)
            continue
        if p == MAP.relative_to(ROOT).as_posix():
            check_map = True
            continue
        if p.startswith("briefs/"):
            # the owner's live briefs: no test, map or gate reads them (cad-core-061)
            continue
        if p.startswith("examples/"):
            name = p[len("examples/"):]
            for key, t in ts.items():
                if name in t["examples"]:
                    crate, stem = key.split("/", 1)
                    picked.setdefault(crate, set()).add(stem)
            continue
        if p.split("/", 1)[0] in DATA:
            # the recorded facts or the pinned substrate: a crate that compiles it in runs
            # whole with its dependents, a pure crate whose tests read it whole and alone,
            # the kernel test files that read it by name
            hit = False
            for n, c in cs.items():
                if p in c.get("data", []):
                    crate_touched(n)
                    hit = True
                elif any(p.startswith(e) for e in c.get("test_data", [])):
                    whole.add(n)
                    hit = True
            for key, t in ts.items():
                if any(p.startswith(e) for e in t["files"] if e.split("/", 1)[0] in DATA):
                    crate, stem = key.split("/", 1)
                    picked.setdefault(crate, set()).add(stem)
                    hit = True
            if not hit:
                unmapped.append(p)
            continue
        if p.startswith("scripts/"):
            selfs.add(SELF_TESTS.get(p, f"syntax {p}"))
            if p == "scripts/impact.py":
                check_map = True
            continue
        owner = next((n for n, c in cs.items() if p == c["dir"] or p.startswith(c["dir"] + "/")), None)
        if owner is None:
            unmapped.append(p)
            continue
        rel = p[len(cs[owner]["dir"]) + 1:]
        if rel.startswith("tests/"):
            stem = Path(rel).stem
            if rel.count("/") == 1 and rel.endswith(".rs"):
                # a test file removed (or renamed away) is no test to run
                if not (ROOT / p).is_file():
                    continue
                if cs[owner]["pure"]:
                    whole.add(owner)
                else:
                    picked.setdefault(owner, set()).add(stem)
            else:
                prefix = f"{cs[owner]['dir']}/{rel.split('/')[1]}/"
                users = [k.split("/", 1)[1] for k, t in ts.items()
                         if k.startswith(owner + "/") and prefix in t["files"]]
                if cs[owner]["pure"] or not users:
                    whole.add(owner)
                else:
                    picked.setdefault(owner, set()).update(users)
            continue
        crate_touched(owner)
    # rule 8 (cad-freecad's tests/rule8.rs) scans every crate's source for the kernel's name:
    # any crate source touched sends it (cad-core-020 ran red at check-item, not check-step)
    if any(p.startswith("crates/") for p in paths) and (ROOT / RULE8).is_file():
        picked.setdefault(KERNEL_ROOT, set()).add(Path(RULE8).stem)
    for n in whole:
        picked.pop(n, None)
    return {"crates": whole, "tests": picked, "self_tests": selfs,
            "check_map": check_map, "unmapped": unmapped}


def plan_lines(r, m):
    out = []
    pure = sorted(n for n in r["crates"] if m["crates"][n]["pure"])
    if pure:
        out.append("crates " + " ".join(pure))
    for n in sorted(n for n in r["crates"] if not m["crates"][n]["pure"]):
        out.append(f"crate {n}")
    for n in sorted(r["tests"]):
        out.append(f"tests {n} " + " ".join(sorted(r["tests"][n])))
    if r["check_map"]:
        out.append("check-map")
    for s in sorted(r["self_tests"]):
        out.append(f"self-test {s}")
    for p in r["unmapped"]:
        out.append(f"unmapped {p}")
    return out


def self_test():
    m = load(generate())
    fails = []

    def expect(what, ok):
        print(f"  {'ok  ' if ok else 'FAIL'} {what}")
        if not ok:
            fails.append(what)

    ts = m["tests"]
    every = {k for k in ts}
    expect("every kernel test file is mapped",
           every == {f"{n}/{f.stem}" for n, c in m["crates"].items() if not c["pure"]
                     for f in (ROOT / c["dir"] / "tests").glob("*.rs")})

    # bed.cad: the bed's tests and the lathe's (the lathe pulls the bed in) run; the spindle
    # housing's do not.
    r = reach(["examples/bed.cad"], m)
    eng = r["tests"].get("cad-engine", set())
    expect("bed.cad: no crate runs whole", not r["crates"])
    expect("bed.cad: bed and lathe_assembly run", {"bed", "lathe_assembly"} <= eng)
    expect("bed.cad: every test run pulls bed.cad in",
           all("bed.cad" in ts[f"cad-engine/{s}"]["examples"] for s in eng))
    housing = {"housing_drawing", "instances", "parts", "dressed", "patterns", "holes"}
    expect(f"bed.cad: the spindle housing's tests ({', '.join(sorted(housing))}) do not run",
           not (housing & eng))
    expect("bed.cad: feed, tailstock and carriage do not pull bed.cad in, so do not run",
           not ({"feed", "tailstock", "carriage"} & eng))

    # shop.cad: every test whose examples pull the library in runs, and nothing else.
    r = reach(["examples/shop.cad"], m)
    eng = r["tests"].get("cad-engine", set())
    consumers = {k.split("/", 1)[1] for k, t in ts.items()
                 if k.startswith("cad-engine/") and "shop.cad" in t["examples"]}
    expect("shop.cad: its consumers run, and only they",
           eng == consumers and {"library", "bed", "carriage", "tailstock", "lathe_assembly"} <= eng)
    expect("shop.cad: a test with no library in its examples (feed) does not run", "feed" not in eng)

    # proa/proa-brief.cad (cad-core-061): brought in by the platform, so the tests that
    # build the platform run, and only those; the owner's live brief reaches nothing.
    r = reach(["examples/proa/proa-brief.cad"], m)
    eng = r["tests"].get("cad-engine", set())
    readers = {k.split("/", 1)[1] for k, t in ts.items()
               if k.startswith("cad-engine/") and "proa/proa-brief.cad" in t["examples"]}
    expect("proa/proa-brief.cad: the platform's tests run, and only they",
           eng == readers and {"proa_platform", "proa_brief"} <= eng
           and "proa_socket" not in eng and not r["unmapped"])
    r = reach(["briefs/proa.cad"], m)
    expect("briefs/proa.cad (the owner's): no test runs, and it is not unmapped",
           not r["tests"].get("cad-engine") and not r["crates"] and not r["unmapped"])
    expect("the map names no file under briefs/",
           not any(e.startswith("../briefs/") for t in ts.values() for e in t["examples"]))

    # A leaf crate: only it and its direct dependents test.
    r = reach(["crates/board-core/src/lib.rs"], m)
    expect("board-core (no dependencies): it and cad-board, its one direct dependent",
           r["crates"] == {"board-core", "cad-board"} and r["tests"] == {KERNEL_ROOT: {"rule8"}})
    # A dependent reaching a crate by a dev edge, whose integration tests are the only files
    # naming it, runs those tests by name (cad-core-035-R5): cad-freecad reaches cad-engine
    # by a dev edge and only its render test names it, so an edit to cad-engine's source runs
    # render by name, not cad-freecad whole.
    r = reach(["crates/cad-engine/src/api.rs"], m)
    expect("cad-engine (a dev edge from cad-freecad): render by name, cad-freecad not whole",
           "cad-freecad" not in r["crates"] and "render" in r["tests"].get(KERNEL_ROOT, set())
           and m["crates"]["cad-engine"]["dev_tests"] == [f"{KERNEL_ROOT}/render"])
    # cad-engine reaches cad-fusion by a dev edge, but since T5.5 a file outside its tests/
    # names it (examples/conformance.rs runs the Fusion corpus), so no by-name narrowing
    # holds: an edit to cad-fusion runs cad-engine whole (cad-core-048 OQ1, ruled: the
    # expectation was wrong, not the rule).
    r = reach(["crates/cad-fusion/src/api.rs"], m)
    expect("cad-fusion: conformance.rs names it outside tests/, so dev_tests gives no narrowing",
           dev_tests("crates/cad-engine", "cad-fusion") is None
           and re.search(r"\bcad_fusion\b",
                         (ROOT / "crates/cad-engine/examples/conformance.rs").read_text()))
    expect("cad-fusion: it and cad-engine whole, and rule 8",
           r["crates"] == {"cad-fusion", "cad-engine"} and r["tests"] == {KERNEL_ROOT: {"rule8"}}
           and "cad-engine" in m["crates"]["cad-fusion"]["dependents"])
    expect("cad-lower (cad-engine uses it in source): cad-engine still runs whole",
           "cad-engine" in reach(["crates/cad-lower/src/lib.rs"], m)["crates"])
    r = reach(["crates/cad-lower/src/lib.rs"], m)
    expect("cad-lower: it and its direct dependents, not their dependents (cad-mcp)",
           r["crates"] == {"cad-lower", *m["crates"]["cad-lower"]["dependents"]}
           and "cad-mcp" not in r["crates"])

    # The kernel's document (cad-core-076): no workspace dependency; it and its direct
    # dependents, the board and the emitters among them, and not theirs (cad-mcp, cad-vocab:
    # they read KernelProfile through cad-board's re-export, check-item's, cad-core-075 OQ4).
    r = reach(["crates/cad-document/src/lib.rs"], m)
    expect("cad-document: it and its direct dependents",
           r["crates"] == {"cad-document", *m["crates"]["cad-document"]["dependents"]}
           and {"cad-board", "cad-lower"} <= set(m["crates"]["cad-document"]["dependents"])
           and "cad-mcp" not in r["crates"])

    # A gate script runs its own self-test only; a document reaches nothing.
    r = reach(["scripts/check-step.sh"], m)
    expect("check-step.sh: its --self-test only",
           r["self_tests"] == {SELF_TESTS["scripts/check-step.sh"]} and not r["crates"] and not r["tests"])
    r = reach(["receipts/inbox/x.md", "docs/eop/y.md"], m)
    expect("documents: nothing runs", not r["crates"] and not r["tests"] and not r["self_tests"])
    r = reach(["crates/cad-engine/tests/feed.rs"], m)
    expect("a touched test file runs by name, and rule 8",
           r["tests"] == {"cad-engine": {"feed"}, KERNEL_ROOT: {"rule8"}} and not r["crates"])
    r = reach(["crates/cad-engine/tests/no_such_test.rs", "crates/cad-engine/tests/feed.rs"], m)
    expect("a removed test file is no test to run (cad-core-016: spindle_edits renamed)",
           r["tests"] == {"cad-engine": {"feed"}, KERNEL_ROOT: {"rule8"}} and not r["crates"])

    # Rule 8 (cad-core-021 step 6): any crate source may name the kernel, so every touched path
    # under crates/ sends cad-freecad's rule-8 scan, whatever else it reaches.
    for path in ["crates/cad-vocab/tests/owner_text.rs", "crates/cad-fusion/src/api.rs",
                 "crates/board-core/src/lib.rs", "crates/cad-engine/tests/feed.rs"]:
        r = reach([path], m)
        expect(f"{path}: the rule-8 scan runs",
               "cad-freecad" in r["crates"] or "rule8" in r["tests"].get("cad-freecad", set()))
    r = reach(["receipts/inbox/x.md", "examples/bed.cad"], m)
    expect("no crate source touched: no rule-8 scan", "rule8" not in r["tests"].get("cad-freecad", set()))

    # The toolroom corpus (cad-core-024): an example is its path under examples/, so the
    # toolroom's bed.cad is not the T6 bed's; its part and library lines resolve beside it.
    r = reach(["examples/toolroom-lathe/bed.cad"], m)
    eng = r["tests"].get("cad-engine", set())
    expect("toolroom-lathe/bed.cad: the T6 bed's tests (bed, lathe_assembly) do not run",
           not ({"bed", "lathe_assembly"} & eng))
    r = reach(["examples/toolroom-lathe/brief.cad"], m)
    expect("toolroom-lathe/brief.cad: the toolroom structure's test runs (it reads the brief)",
           "toolroom" in r["tests"].get("cad-engine", set()))
    r = reach(["examples/bed.cad"], m)
    expect("bed.cad: the toolroom's test does not run", "toolroom" not in r["tests"].get("cad-engine", set()))

    # The recorded facts and the pinned substrate (cad-core-064 ruling 5): a change under
    # conformance/ or substrate/ reaches the tests that read it, by name, and a crate that
    # compiles a pinned file in runs whole; neither is unmapped.
    for path in ["conformance/1.1.4.facts", "conformance/fusion-2707.1.23.facts"]:
        r = reach([path], m)
        eng = r["tests"].get("cad-engine", set())
        expect(f"{path}: shared_facts and fusion_loop run by name, cad-engine not whole, not unmapped",
               {"shared_facts", "fusion_loop"} <= eng and "cad-engine" not in r["crates"]
               and not r["unmapped"])
        expect(f"{path}: a test that reads no recorded fact (bed) does not run", "bed" not in eng)
    r = reach(["substrate/fusion-2707.1.23.profile"], m)
    expect("substrate/…profile: fusion_loop by name, cad-fusion (its live test reads it) whole",
           "fusion_loop" in r["tests"].get("cad-engine", set()) and "cad-fusion" in r["crates"]
           and "cad-engine" not in r["crates"] and not r["unmapped"])
    r = reach(["substrate/1.1.4.json"], m)
    expect("substrate/1.1.4.json (compiled into cad-freecad): cad-freecad and its dependents whole",
           {"cad-freecad", "cad-engine"} <= r["crates"] and not r["unmapped"])
    expect("the map records what reads the facts",
           "conformance/" in ts["cad-engine/shared_facts"]["files"]
           and "substrate/1.1.4.json" in m["crates"]["cad-freecad"].get("data", []))

    print(f"impact --self-test: {'red, ' + str(len(fails)) + ' failed' if fails else 'green'}")
    return 1 if fails else 0


def main(argv):
    if argv[:1] == ["--self-test"]:
        return self_test()
    if argv[:1] == ["--check"]:
        if not MAP.is_file() or MAP.read_text() != generate():
            print(f"impact map stale: run scripts/impact.py and commit {MAP.relative_to(ROOT)}", file=sys.stderr)
            return 1
        print(f"impact map current: {len(load()['tests'])} kernel test files mapped")
        return 0
    if argv[:1] == ["--reach"]:
        m = load()
        for line in plan_lines(reach(argv[1:], m), m):
            print(line)
        return 0
    if argv:
        print(__doc__, file=sys.stderr)
        return 2
    MAP.write_text(generate())
    print(f"wrote {MAP.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
