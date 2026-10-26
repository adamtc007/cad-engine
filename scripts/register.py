#!/usr/bin/env python3
"""The register (V&S "The register"; T4.4): the batch pass over the corpus
every build leaves, emitting proposals in the dispatch's shape and applying
none of them.

    scripts/register.py collect            build every examples/*.cad once,
                                           headless, through the MCP server's
                                           `build` and `outline` (its answers
                                           are the outcomes' JSON), into
                                           target/register/corpus/
    scripts/register.py report             read the corpus and print the
                                           corpus numbers and the five
                                           patterns' tables (markdown)
    scripts/register.py proposals --out F  write the proposals file
                                           (--version 0.3: from the records
                                           alone, the ruled subtracted)

Python, not a cad-engine example: it reads records (the conformance facts,
the outcomes' JSON, the receipts, the sources), never the board. The
outcomes come from `target/release/cad-mcp`, the server the designer uses,
so the register reads what Sage reads.

Inputs, all overridable for the fixture corpus (scripts/test_register.py):
  --facts     conformance/1.1.4.facts
  --corpus    target/register/corpus      (<example>.build.json, .outline.json,
                                            vocabulary.json)
  --receipts  ~/eop-inbox/done            (cad-*.md)
  --examples  examples                    (*.cad)

From v0.3 (cad-core-007 rulings 5, 6) the register parses no source: each
step's class, its conditions and its ratios across a wall are the record the
board writes (`StepRecord`), a design's family is the kernel's shape of its
first solid (its hash in the facts), and every proposal a ruled register
(v0.1, v0.2: the Ruling column) has ruled is subtracted, never re-proposed.

Two rules make the loop safe (V&S): nothing here is applied; and a proposal
is a stated condition the ledger or checker could verify, never a frequency.
A frequency the script cannot state a condition for is printed as
"evidence without a rule" and not proposed.
"""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# ---------------------------------------------------------------- collect


class Server:
    """The MCP server over stdio: one worker held across every call."""

    def __init__(self, binary):
        # the server keeps its runs on disk; the register counts every
        # build's own kernel calls (cad-core-001 ruling 5: off for the corpus)
        env = dict(os.environ, CAD_RUN_CACHE="off")
        self.p = subprocess.Popen(
            [str(binary)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            cwd=ROOT,
            env=env,
        )
        self.next = 0
        self.call_raw(
            "initialize",
            {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "register", "version": "0.1"},
            },
        )
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def send(self, m):
        self.p.stdin.write(json.dumps(m) + "\n")
        self.p.stdin.flush()

    def call_raw(self, method, params):
        self.next += 1
        self.send({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params})
        while True:
            line = self.p.stdout.readline()
            if not line:
                raise SystemExit(f"register: the server closed during {method}")
            m = json.loads(line)
            if m.get("id") == self.next:
                return m

    def tool(self, name, arguments):
        """The tool's answer; a refusal is kept as data (`refused`), since
        what the server refuses is a fact about the design too."""
        m = self.call_raw("tools/call", {"name": name, "arguments": arguments})
        if "error" in m:
            return {"refused": m["error"].get("message", str(m["error"]))}
        return json.loads(m["result"]["content"][0]["text"])

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=60)


def collect(args):
    subprocess.run(
        ["cargo", "build", "-q", "--release", "-p", "cad-mcp"], cwd=ROOT, check=True
    )
    out = Path(args.corpus)
    out.mkdir(parents=True, exist_ok=True)
    server = Server(ROOT / "target" / "release" / "cad-mcp")
    json.dump(server.tool("vocabulary", {}), open(out / "vocabulary.json", "w"), indent=1)
    for src in sorted(Path(args.examples).glob("*.cad")):
        path = str(src.resolve())
        for tool in ("build", "outline"):
            answer = server.tool(tool, {"path": path})
            json.dump(answer, open(out / f"{src.stem}.{tool}.json", "w"), indent=1)
            print(f"collect: {src.stem} {tool} {answer.get('status') or answer.get('refused')}", file=sys.stderr)
    server.close()


# ---------------------------------------------------------------- the sources

# The tokens of the language that are neither words nor names: a literal's
# units, and what follows a named operand up to the next word.
UNITS = {"mm", "deg", "off"}
LITERAL = re.compile(r"^(Ø|R)?-?[0-9][0-9.]*$|^[0-9]+:[0-9]+$")
EXTENTS = ("through", "to-depth", "up-to")
MAKERS = {
    "pad", "blank", "import", "fuse", "cut", "common", "pocket", "revolve",
    "groove", "linear", "polar", "fillet", "chamfer",
}


def tokenize(text):
    r"""(line, token) pairs: comments (`\ ...`), stack comments (`( ... )`)
    dropped, a quoted text one token."""
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        i, depth = 0, 0
        while i < len(line):
            c = line[i]
            if c.isspace():
                i += 1
                continue
            if c == "\\" and (i + 1 == len(line) or line[i + 1].isspace()):
                break
            if c == '"':
                j = line.find('"', i + 1)
                j = len(line) if j < 0 else j
                if depth == 0:
                    out.append((n, line[i : j + 1]))
                i = j + 1
                continue
            j = i
            while j < len(line) and not line[j].isspace():
                j += 1
            tok = line[i:j]
            if tok == "(":
                depth += 1
            elif tok == ")" and depth:
                depth -= 1
            elif depth == 0:
                out.append((n, tok))
            i = j
    return out


class Def:
    def __init__(self, name, sig, gloss, example, body, line):
        self.name, self.sig, self.gloss, self.example = name, sig, gloss, example
        self.body, self.line = body, line


class Statement:
    """One statement: its tokens, the word that makes it (the last word
    before its `:as`), its label, and, for a sketch, the sketch's name and
    the words that place it."""

    def __init__(self, toks, words):
        self.toks = toks
        self.line = toks[0][0] if toks else 0
        t = [x for _, x in toks]
        self.label = None
        if ":as" in t:
            k = len(t) - 1 - t[::-1].index(":as")
            if k + 1 < len(t):
                self.label = t[k + 1]
            head = t[:k]
        else:
            head = t
        self.sketch = None
        if "sketch" in t:
            k = t.index("sketch")
            self.sketch = t[k + 1] if k + 1 < len(t) else None
            # the words that place it; a face named by the author (an
            # adopted or exposed name) is "a named face", not its name
            self.placed = [x for x in t[:k] if x in words]
            if not self.placed and k > 0:
                self.placed = ["a-named-face"]
            self.maker = "sketch"
            self.label = self.sketch
        else:
            ws = [x for x in head if x in words]
            self.maker = ws[-1] if ws else None
            if self.label is None:
                self.label = self.maker
        self.head = head
        self.words = [x for x in t if x in words]

    def first_name(self, words):
        t = [x for _, x in self.toks]
        return t[0] if t and t[0] not in words and not LITERAL.match(t[0]) else None


def split_statements(toks, words, inline):
    """Statements of a token run. At the top of a file a statement is a line,
    a sketch running to its `end-sketch`; in a definition's body (`inline`)
    a statement ends at `:as <name>` or `end-sketch <name>`."""
    out, cur, in_sketch = [], [], False
    prev_line = None
    i = 0
    while i < len(toks):
        n, t = toks[i]
        if not inline and not in_sketch and prev_line is not None and n != prev_line and cur:
            out.append(Statement(cur, words))
            cur = []
        cur.append((n, t))
        prev_line = n
        if t == "sketch":
            in_sketch = True
        if t == "end-sketch":
            in_sketch = False
            if inline:
                # `end-sketch ring`: the name after it is the sketch, pushed
                if i + 1 < len(toks) and toks[i + 1][1] not in words and toks[i + 1][1] != ";":
                    i += 1
                out.append(Statement(cur, words))
                cur = []
        elif t == ":as" and inline and not in_sketch:
            if i + 1 < len(toks):
                cur.append(toks[i + 1])
                i += 1
            out.append(Statement(cur, words))
            cur = []
        i += 1
    if cur:
        out.append(Statement(cur, words))
    return out


class Source:
    """A .cad file read for the register: its definitions, its statements,
    the libraries it brings in, the blank it starts from."""

    def __init__(self, name, text, base_words, libraries=None):
        self.name, self.text = name, text
        toks = tokenize(text)
        self.defs = {}
        rest, i = [], 0
        # the definitions first, so their names are words in what follows
        while i < len(toks):
            n, t = toks[i]
            if t == ":" and i + 1 < len(toks):
                name = toks[i + 1][1]
                j = i + 2
                while j < len(toks) and toks[j][1] != ";":
                    j += 1
                body = toks[i + 2 : j]
                gloss = example = None
                bare = []
                k = 0
                while k < len(body):
                    if body[k][1] in ("gloss", "example") and k + 1 < len(body):
                        if body[k][1] == "gloss":
                            gloss = body[k + 1][1].strip('"')
                        else:
                            example = body[k + 1][1].strip('"')
                        k += 2
                        continue
                    bare.append(body[k])
                    k += 1
                self.defs[name] = Def(name, None, gloss, example, bare, n)
                i = j + 1
                continue
            rest.append((n, t))
            i += 1
        self.libraries = [t.strip('"') for (n, t), (m, u) in zip(rest, rest[1:]) if t == "library" for t in [u]]
        lib_defs = {}
        for lib in libraries or []:
            lib_defs.update(lib.defs)
        self.all_defs = {**lib_defs, **self.defs}
        self.words = set(base_words) | set(self.all_defs)
        self.statements = split_statements(rest, self.words, inline=False)
        self.bodies = {
            name: split_statements(d.body, self.words, inline=True)
            for name, d in self.all_defs.items()
        }
        first = next((s for s in self.statements if s.maker in ("pad", "revolve", "import")), None)
        self.blank = blank_of(self, first)


def blank_of(src, first):
    """What a design starts from: its first solid's statement and its
    profile's, normalised. Designs on one blank are one family: a step
    copied between them is one history, not two."""
    if first is None:
        return f"{src.name} (no solid)"
    sk = None
    t = [x for _, x in first.toks]
    if t and t[0] not in src.words:
        sk = next((s for s in src.statements if s.sketch == t[0]), None)
    text = " ".join(x for _, x in (sk.toks if sk else [])) + " | " + " ".join(t[1:])
    text = re.sub(r":as \S+", "", text)
    text = re.sub(r"sketch \S+", "sketch", text)
    text = " ".join(text.split())
    return hashlib.blake2s(text.encode(), digest_size=4).hexdigest()


# ---------------------------------------------------------------- the corpus


def read_facts(path):
    """conformance/<version>.facts: example → key → value."""
    facts = defaultdict(dict)
    for line in open(path):
        if line.startswith("#") or not line.strip():
            continue
        parts = line.rstrip("\n").split("\t")
        if len(parts) == 3:
            facts[parts[0]][parts[1]] = parts[2]
    return facts


def read_receipts(path):
    """Each receipt's deviations and open questions, as items of text."""
    out = {}
    for f in sorted(Path(path).glob("cad-*.md")):
        text = f.read_text()
        sections = re.split(r"^## ", text, flags=re.M)
        got = {"deviations": [], "questions": []}
        for sec in sections:
            title, _, body = sec.partition("\n")
            key = (
                "deviations" if title.lower().startswith("deviation")
                else "questions" if title.lower().startswith("open question")
                else None
            )
            if key:
                items = re.split(r"^(?:\d+\.|-)\s+", body, flags=re.M)
                got[key] = [" ".join(x.split()) for x in items if x.strip()]
        out[f.stem] = got
    return out


EULER = ("vertices", "edges", "faces", "loops", "shells", "genus")


def counts(facts):
    e = facts["euler"]
    return tuple(e[k] for k in EULER)


def fmt_delta(d):
    return "(" + ",".join(f"{x:+d}" if x else "0" for x in d) + ")"


class Step:
    """A step of a build, with what the register reads of it: the outcome
    (predicted, settled, refuted), its delta from the step before, why the
    board could not decide it, and its class: the word that made it, the
    kind, the profile, the extent, where it was sketched, what it went into."""

    def __init__(self, **kw):
        # the record's size and ratios across a wall (cad-core-007 ruling 6),
        # none where the board holds none or the source was read instead
        self.length = self.across = self.depth = self.hole = None
        self.__dict__.update(kw)

    def cls(self):
        return (self.kind, self.profile, self.extent, self.placed, self.onto, self.why)

    def stated(self):
        return all(x not in (None, "?") for x in self.cls())


def outline_index(outline):
    """path → node, through every level; a `same` pointer kept as itself."""
    idx = {}

    def walk(n):
        if "same" not in n:
            idx[n.get("path")] = n
        for c in n.get("children", []):
            walk(c)

    if outline and "outline" in outline:
        walk(outline["outline"])
    return idx


def profile_of(node, idx):
    """A feature's profile, by the kinds of its sketch's elements: `circle`,
    `4 line`, `1 arc 1 circle`; `-` for a step with no sketch."""
    if node is None:
        return "?"
    for c in node.get("children", []):
        if c.get("kind") == "sketch":
            sk = idx.get(c.get("same")) if "same" in c else c
            if sk is None:
                return "?"
            kinds = Counter(e.get("kind") for e in sk.get("children", []))
            return " ".join(f"{n} {k}" if n > 1 else k for k, n in sorted(kinds.items())) or "empty"
    return "-"


def find_statement(src, path):
    """The statement that made the step at `path` (`bolt-1.shank.hole`):
    through each definition's body by its labels; with the chain of
    statements that called it, outermost first."""
    parts = path.split(".")
    scope = src.statements
    chain = []
    for k, part in enumerate(parts):
        st = next((s for s in scope if s.label == part), None)
        if st is None:
            return None, chain
        chain.append((st, scope))
        if k + 1 < len(parts):
            if st.maker not in src.bodies:
                return None, chain
            scope = src.bodies[st.maker]
    return chain[-1][0], chain


def placement(src, chain):
    """Where a step's profile was sketched: the selector words placing its
    sketch, or, a sketch on a definition's input faces, the words its caller
    put ahead of the call (`floor-of`); `-` for a step with no sketch."""
    st, scope = chain[-1]
    if st.maker not in ("pocket", "pad", "revolve", "groove"):
        return "-"
    name = st.first_name(src.words)
    k = scope.index(st)
    sk = None
    if name:
        sk = next((s for s in scope[:k] if s.sketch == name or s.label == name), None)
    elif k > 0:
        sk = scope[k - 1]
    depth = len(chain) - 1
    while sk is not None:
        if sk.sketch is not None:
            if sk.placed:
                return " ".join(sk.placed)
            break
        if sk.maker in src.bodies:
            inner = [s for s in src.bodies[sk.maker] if s.sketch]
            if inner and inner[0].placed:
                return " ".join(inner[0].placed)
            caller = [w for w in sk.head if w in src.words and w != sk.maker]
            if caller:
                return " ".join(caller)
            break
        return "?"
    # on the definition's input: what the callers put ahead of the call,
    # or the sketch a caller handed in by name
    for st2, scope2 in reversed(chain[:depth]):
        caller = [w for w in st2.head if w in src.words and w != st2.maker]
        if caller:
            return " ".join(caller)
        name2 = st2.first_name(src.words)
        if name2:
            k2 = scope2.index(st2)
            sk2 = next((s for s in scope2[:k2] if s.sketch == name2), None)
            if sk2 is not None and sk2.placed:
                return " ".join(sk2.placed)
    return "?"


def extent_of(st):
    if st is None:
        return "?"
    if st.maker in ("fillet", "chamfer"):
        sel = [w for w in st.words if w != st.maker]
        return "edges " + " ".join(sel) if sel else "?"
    if st.maker in ("linear", "polar"):
        return st.maker
    ext = [w for w in st.words if w in EXTENTS]
    return ext[0] if ext else "-"


def ratio(x):
    """A record's ratio: a number, or None where the board holds none."""
    if x in (None, "-", "?", ""):
        return None
    return float(x)


def word_of(record):
    """The base word that made a step, from its record: a pattern's kind
    (`linear`, `polar`) or the feature's."""
    kind = record.get("kind", "?")
    return record.get("extent", "?") if kind == "pattern" else kind


def family_of(name, build, facts):
    """A design's family without its source (v0.3): the kernel's shape of its
    first solid, the hash the facts hold for that feature's added shape (or
    its shape, an import's). Designs on one blank make one shape: a step
    copied between them is one history. A design with no solid, or no hash,
    is a family of its own."""
    fs = build.get("features") or []
    if not fs:
        return f"{name} (no solid)"
    label = fs[0]["feature"]
    f = facts.get(name, {})
    return f.get(f"fcstd.{label}.AddSubShape.brp") or f.get(f"fcstd.{label}.Shape.brp") or f"{name} (no shape)"


def record_steps(name, build, family):
    """The steps of one build from the records alone (v0.3): nothing read
    from the source."""
    why = {r["step"]: r["why"] for r in build.get("liveness", {}).get("needs_rehearsal", [])}
    steps, prev = [], None
    for f in build.get("features", []):
        rec = f.get("record") or {}
        kind = rec.get("kind", "?")
        here = counts(f["facts"])
        fresh = prev is None or kind == "import"
        delta = here if fresh else tuple(a - b for a, b in zip(here, prev.counts))
        steps.append(
            Step(
                example=name,
                label=f["feature"],
                kind=kind,
                word=word_of(rec),
                defs=[],
                source=f["source"],
                counts=here,
                delta=delta,
                why=why.get(f["feature"], "predicted"),
                profile=rec.get("profile", "?"),
                extent=rec.get("extent", "?"),
                placed=rec.get("placed", "?"),
                length=ratio(rec.get("length")),
                across=ratio(rec.get("across_wall")),
                depth=ratio(rec.get("depth_over_thickness")),
                hole=ratio(rec.get("hole_over_wall")),
                onto="nothing" if fresh else f"{prev.kind} {prev.extent} of {prev.profile}".replace(" - ", " ").replace(" of -", ""),
                blank=family,
            )
        )
        prev = steps[-1]
    return steps


def build_steps(name, build, outline, src):
    """The steps of one build, in history order."""
    idx = outline_index(outline)
    why = {r["step"]: r["why"] for r in build.get("liveness", {}).get("needs_rehearsal", [])}
    steps, prev = [], None
    for f in build.get("features", []):
        label = f["feature"]
        node = idx.get(label)
        # the step's class as the board wrote it (cad-core-004 ruling 5);
        # an outcome without one (an older corpus, the fixtures) is read
        # from the source as before
        record = f.get("record")
        kind = record["kind"] if record else (node.get("kind") if node else "?")
        st, chain = find_statement(src, label) if src else (None, [])
        here = counts(f["facts"])
        fresh = prev is None or kind == "import" or (st is not None and "blank" in st.words)
        delta = here if fresh else tuple(a - b for a, b in zip(here, prev.counts))
        steps.append(
            Step(
                example=name,
                label=label,
                kind=kind,
                word=st.maker if st else "?",
                defs=[s.maker for s, _ in chain[:-1]],
                source=f["source"],
                counts=here,
                delta=delta,
                why=why.get(label, "predicted"),
                profile=record["profile"] if record else profile_of(node, idx),
                extent=record["extent"] if record else extent_of(st),
                placed=record["placed"] if record else (placement(src, chain) if st else "?"),
                onto="nothing" if fresh else f"{prev.kind} {prev.extent} of {prev.profile}".replace(" - ", " ").replace(" of -", ""),
                blank=src.blank if src else "?",
            )
        )
        prev = steps[-1]
    return steps


def read_observed(vs):
    """The deltas Appendix B already records as observed for a gap row."""
    if not vs or not Path(vs).exists():
        return set()
    text = Path(vs).read_text()
    text = text[text.find("# Appendix B") :]
    return set(re.findall(r"observed (\([-+0-9,]+\))", text))


def read_tests(path):
    """The tests' corpus (cad-core-004 ruling 4): each `<name>.facts` a test
    wrote under CAD_CORPUS, in the conformance format, each step's record
    beside its facts (`record.<step>`, ruling 5). name → key → value."""
    out = {}
    if path and Path(path).is_dir():
        for f in sorted(Path(path).glob("*.facts")):
            for name, v in read_facts(f).items():
                out[name] = v
    return out


def record_of(value):
    """`at 3 | kind pad | profile 4 line | …` → {'at': '3', 'kind': 'pad', …}."""
    out = {}
    for part in value.split(" | "):
        k, _, v = part.partition(" ")
        out[k] = v
    return out


def test_steps(name, facts, sourceless=False):
    """A test outcome's steps in history order, from its records (the board's
    word for each step's class, ruling 5) and its features' facts."""
    recs = sorted(
        ((record_of(v), k[len("record."):]) for k, v in facts.items() if k.startswith("record.")),
        key=lambda r: int(r[0].get("at", "0")),
    )
    steps, prev = [], None
    for rec, label in recs:
        fact = facts.get("feature." + label, "")
        m = re.match(r"(\w+) \((\d+),(\d+),(\d+),(\d+),(\d+),(\d+)\)", fact)
        if not m:
            continue
        here = tuple(int(x) for x in m.groups()[1:])
        fresh = prev is None or rec.get("kind") == "import"
        delta = here if fresh else tuple(a - b for a, b in zip(here, prev.counts))
        nr = facts.get("needs-rehearsal." + label)
        steps.append(
            Step(
                example=name,
                label=label,
                kind=rec.get("kind", "?"),
                word=word_of(rec) if sourceless else "?",
                defs=[],
                source=m.group(1),
                counts=here,
                delta=delta,
                why=nr if nr else "predicted",
                profile=rec.get("profile", "?"),
                extent=rec.get("extent", "?"),
                placed=rec.get("placed", "?"),
                length=ratio(rec.get("length")),
                across=ratio(rec.get("across-wall")),
                depth=ratio(rec.get("depth-over-thickness")),
                hole=ratio(rec.get("hole-over-wall")),
                onto="nothing" if fresh else f"{prev.kind} {prev.extent} of {prev.profile}".replace(" - ", " ").replace(" of -", ""),
                # a generated design is a history of its own; an edited one is
                # its family's (the spindle's twenty edits are one history)
                blank=name if name.startswith("gen-") else re.sub(r"-\d+$", "", name),
            )
        )
        prev = steps[-1]
    return steps


def test_refutations(name, facts):
    """A test outcome's choices' refutations: `choice.<step>` is
    `Some("3 mm") of ["5 mm", "3 mm"], refuted [("5 mm", "why")]`."""
    out = []
    for k, v in facts.items():
        if not k.startswith("choice."):
            continue
        chosen = re.match(r'Some\("([^"]*)"\)', v)
        alts = re.findall(r'"([^"]*)"', v.split(", refuted")[0].split(" of ", 1)[-1])
        choice = {"step": k[len("choice."):], "alternatives": alts, "chosen": chosen.group(1) if chosen else None}
        for alt, why in re.findall(r'\("([^"]*)", "((?:[^"\\]|\\.)*)"\)', v.split(", refuted", 1)[-1]):
            out.append({"example": name, "step": choice["step"], "choice": choice, "alternative": alt, "why": why})
    return out


class Corpus:
    def __init__(self, facts, corpus, receipts, examples, vs=None, tests=None, sourceless=False, version=None):
        # v0.3 (cad-core-007 ruling 6): no source read; `examples` unused
        self.sourceless = sourceless
        # the run: from v0.4 (cad-core-008 rulings 1, 6) proposals equal up to
        # the face are merged, and (c) reads the outline's word sequences
        self.version = float(version) if version else (0.3 if sourceless else 0.1)
        self.observed = read_observed(vs)
        self.facts = read_facts(facts)
        self.receipts = read_receipts(receipts)
        cdir = Path(corpus)
        vocab = json.load(open(cdir / "vocabulary.json"))["words"]
        self.packs = {w["word"]: w["domain"] for w in vocab}
        base = set(self.packs)
        texts = {} if sourceless else {p.stem: p.read_text() for p in sorted(Path(examples).glob("*.cad"))}
        libs = {}
        for name, text in texts.items():
            for lib in re.findall(r'library "([^"]+)"', text):
                stem = Path(lib).stem
                if stem in texts and stem not in libs:
                    libs[stem] = Source(stem, texts[stem], base)
        self.sources = {}
        for name, text in texts.items():
            uses = [libs[Path(l).stem] for l in re.findall(r'library "([^"]+)"', text) if Path(l).stem in libs]
            self.sources[name] = Source(name, text, base, uses)
        self.builds, self.outlines = {}, {}
        for f in sorted(cdir.glob("*.build.json")):
            name = f.name[: -len(".build.json")]
            self.builds[name] = json.load(open(f))
            o = cdir / f"{name}.outline.json"
            self.outlines[name] = json.load(open(o)) if o.exists() else {}
        self.steps = []
        for name, b in self.builds.items():
            if sourceless:
                self.steps += record_steps(name, b, family_of(name, b, self.facts))
            else:
                self.steps += build_steps(name, b, self.outlines[name], self.sources.get(name))
        # the tests' outcomes (cad-core-004 ruling 4): the tier-3 differential
        # run's generated designs, the spindle's edits, the choices, the import
        self.tests = read_tests(tests)
        for name, f in self.tests.items():
            self.steps += test_steps(name, f, sourceless)
        self.refutations = []
        for name, f in self.tests.items():
            self.refutations += test_refutations(name, f)
        for name, b in self.builds.items():
            for c in b.get("choices") or []:
                for r in c.get("refutations", []):
                    self.refutations.append(
                        {"example": name, "step": c.get("step") or c.get("choice"), "choice": c,
                         "alternative": r["alternative"], "why": r["refuted_by"]}
                    )



# ---------------------------------------------------------------- the patterns


class Proposal:
    """A proposal: what it would change, the condition it states, the
    evidence beside it. `lands` is where it would land if ruled."""

    def __init__(self, pattern, proposal, condition, evidence, lands, support):
        self.id = None
        self.pattern, self.proposal, self.condition = pattern, proposal, condition
        self.evidence, self.lands, self.support = evidence, lands, support


class Unruled:
    """Evidence the register found and does not propose: a frequency
    without a stateable condition, or a condition too thin to stand."""

    def __init__(self, pattern, what, why, support):
        self.pattern, self.what, self.why, self.support = pattern, what, why, support


PLACED = {
    "floor-of": "the floor of the cut before it",
    "top-of": "the top of the solid it goes into",
    "xy": "a datum plane",
    # the record's word for a sketch on a plane, not a face (cad-core-004 ruling 5)
    "plane": "a datum plane",
    "face-of": "a face named by provenance",
    "right-of": "the solid's right face",
    "a-named-face": "a face named by the author (adopted or exposed)",
}
RIDER = {
    "floor-of": "its outline strictly inside that floor, the floor's cut blind and apart from every other earlier cut",
    "top-of": "its outline strictly inside that face",
    "face-of": "its outline strictly inside that face",
    "right-of": "its outline strictly inside that face",
    "a-named-face": "its outline strictly inside that face",
}
EXTENT = {
    "through": "through to the far side",
    "to-depth": "to a depth short of the far side",
}


def condition_text(s):
    """A class's condition as the checker would test it, from its
    attributes: nothing here is inferred from a count."""
    prof = "a circle" if s.profile == "circle" else f"a profile of {s.profile}"
    bits = [f"a {s.kind} of {prof}" if s.profile not in ("-", "?") else f"a {s.kind}"]
    if s.extent in EXTENT:
        bits.append(EXTENT[s.extent])
    elif s.extent not in ("-", "?"):
        bits.append(f"on {s.extent}")
    if s.placed not in ("-", "?"):
        bits.append("sketched on " + PLACED.get(s.placed, s.placed))
        if s.placed in RIDER:
            bits.append(RIDER[s.placed])
    bits.append(f"into {s.onto}")
    return ", ".join(bits)


def support(receipts, terms):
    """Receipt items (deviations, open questions) naming every one of
    `terms`: the text beside a proposal, never its proof."""
    out = []
    for rid, got in receipts.items():
        for kind in ("deviations", "questions"):
            for n, item in enumerate(got[kind], 1):
                low = item.lower()
                if all(t.lower() in low for t in terms):
                    out.append(f"{rid} {kind[:3]} {n}")
    return out


def facts_keys(steps):
    return [f"{s.example} feature.{s.label}" for s in steps]


def pattern_a(corpus):
    """(a) A step class always settled with the same delta under the same
    stated conditions → an Appendix B row with its condition."""
    proposals, unruled = [], []
    settled = [s for s in corpus.steps if s.source == "settled"]
    groups = defaultdict(list)
    for s in settled:
        groups[s.cls()].append(s)
    proposed = set()
    for cls, ss in sorted(groups.items(), key=lambda kv: (-len(kv[1]), str(kv[0]))):
        first = ss[0]
        deltas = sorted({s.delta for s in ss})
        designs = sorted({s.example for s in ss})
        families = sorted({s.blank for s in ss})
        what = f"{first.kind} `{first.why}`: {len(ss)} settled in {', '.join(designs)} with {', '.join(fmt_delta(d) for d in deltas)}"
        keys = facts_keys(ss)
        if first.why == "Imported":
            unruled.append(Unruled("a", what, "an import's counts are its file's: there is no source to predict them from", keys))
        elif not first.stated():
            unruled.append(Unruled("a", what, "evidence without a rule: the register cannot state the class (" + ", ".join(f"{k}={v}" for k, v in zip(("kind", "profile", "extent", "placed", "onto", "why"), cls) if v in (None, "?")) + " unknown)", keys))
        elif len(deltas) > 1:
            unruled.append(Unruled("a", what, "evidence without a rule: one stated class, more than one delta, so a condition is missing from the class", keys))
        elif len(families) < 2 and fmt_delta(deltas[0]) in corpus.observed:
            unruled.append(Unruled("a", what, f"too thin: one family ({len(designs)} design{'s' if len(designs) > 1 else ''} on one blank); Appendix B already records {fmt_delta(deltas[0])} observed for its gap row", keys))
        elif len(families) < 2:
            thin = "one design" if len(designs) == 1 else f"one family ({len(designs)} designs on one blank, one history copied)"
            unruled.append(Unruled("a", what, f"too thin: {thin}; wants a second history", keys))
        else:
            proposed.add(cls)
            terms = first.defs[:1] or [first.kind]
            proposals.append(
                Proposal(
                    "a",
                    "Appendix B row: " + " ".join(
                        x for x in (
                            first.kind,
                            first.extent if first.extent != "-" else "",
                            f"of {first.profile}" if first.profile != "-" else "",
                            f"on {first.placed}" if first.placed != "-" else "",
                        ) if x
                    ) + f" → {fmt_delta(deltas[0])}, promoted from `{first.why}` to predicted",
                    condition_text(first),
                    f"{len(ss)} steps settled {fmt_delta(deltas[0])}, {len(designs)} designs ({', '.join(designs)}), {len(families)} families; no step of the class settled otherwise",
                    "Appendix B",
                    keys + support(corpus.receipts, terms),
                )
            )
            proposals[-1].steps = ss
    if corpus.version >= 0.4:
        proposals = merge_faces(proposals)
    # a delta recurring over steps of one kind in several families, where
    # no class holding it was proposed: a frequency, not a rule
    by = defaultdict(list)
    for s in settled:
        if s.cls() not in proposed and s.why != "Imported":
            by[(s.kind, s.delta)].append(s)
    for (kind, delta), ss in sorted(by.items(), key=lambda kv: str(kv[0])):
        classes = {s.cls() for s in ss}
        if len({s.blank for s in ss}) >= 2 and len(classes) >= 2:
            unruled.append(
                Unruled(
                    "a",
                    f"{kind} settled {fmt_delta(delta)} {len(ss)} times in {len(classes)} classes",
                    "evidence without a rule: the delta recurs but no stated condition is common to its steps",
                    facts_keys(ss),
                )
            )
    return proposals, unruled


def merge_faces(proposals):
    """Pattern (a)'s proposals equal up to the face (v0.4, cad-core-008
    ruling 6: the face's name is not a condition): one class but for where
    its sketch lies and what it went into, one delta, is one row. Each
    member's ident is kept, so the merged row is subtracted where every
    member was ruled."""
    groups, order = defaultdict(list), []
    for p in proposals:
        f = p.steps[0]
        key = (f.kind, f.profile, f.extent, f.why, f.delta)
        if key not in groups:
            order.append(key)
        groups[key].append(p)
    out = []
    for key in order:
        ps = groups[key]
        if len(ps) == 1:
            out.append(ps[0])
            continue
        kind, profile, extent, why, delta = key
        ss = [s for p in ps for s in p.steps]
        designs = sorted({s.example for s in ss})
        families = sorted({s.blank for s in ss})
        placed = sorted({s.placed for s in ss})
        onto = sorted({s.onto for s in ss})
        f = ss[0]
        prof = "a circle" if profile == "circle" else f"a profile of {profile}"
        bits = [f"a {kind} of {prof}" if profile not in ("-", "?") else f"a {kind}"]
        if extent in EXTENT:
            bits.append(EXTENT[extent])
        elif extent not in ("-", "?"):
            bits.append(f"on {extent}")
        bits.append("sketched on a plane face (" + ", ".join(PLACED.get(x, x) for x in placed) + "), its outline strictly inside that face")
        bits.append("into any of: " + "; ".join(onto))
        bits.append(f"merged from {len(ps)} proposals equal up to the face: the face's name is not a condition (cad-core-008 ruling 6)")
        m = Proposal(
            "a",
            "Appendix B row: " + " ".join(
                x for x in (kind, extent if extent != "-" else "", f"of {profile}" if profile != "-" else "", "on a plane face") if x
            ) + f" → {fmt_delta(delta)}, promoted from `{why}` to predicted",
            ", ".join(bits),
            f"{len(ss)} steps settled {fmt_delta(delta)}, {len(designs)} designs ({', '.join(designs)}), {len(families)} families; no step of the class settled otherwise",
            "Appendix B",
            list(dict.fromkeys(k for p in ps for k in p.support)),
        )
        m.steps = ss
        m.members = [ident("a", p.proposal) for p in ps]
        out.append(m)
    return out


def literal_mm(tok):
    m = re.match(r"^(?:Ø|R)?(-?[0-9.]+)$", tok)
    return float(m.group(1)) if m else None


def dressup_across_a_wall(corpus, src, st, value):
    """A dress-up on both horizontal edges of a pad's sides (`P sides-of
    edges-of horizontal r fillet`): the side is the pad's length t tall, so
    the two roundings meet when r ≥ t/2. Returns (key, holds, text)."""
    if st is None or st.maker not in ("fillet", "chamfer"):
        return None
    if not {"sides-of", "edges-of", "horizontal"} <= set(st.words):
        return None
    root = st.first_name(src.words)
    pad = next((s for s in src.statements if s.label == root and s.maker == "pad"), None)
    if pad is None:
        return None
    t = [x for _, x in pad.toks]
    lengths = [literal_mm(a) for a, b in zip(t, t[1:]) if b == "mm" and literal_mm(a) is not None]
    r = literal_mm(value.split()[0]) if value else None
    if not lengths or r is None:
        return None
    wall = lengths[-1]
    return (
        f"{st.maker} across a wall",
        r >= wall / 2,
        f"a {st.maker} of size r on both horizontal edges of a pad's sides, the pad t long: refused where r ≥ t/2 (the two roundings meet across the side)",
        f"r {r:g}, t {wall:g}",
    )


TEMPLATES = [dressup_across_a_wall]


def across_a_wall(step, value):
    """The same condition read from the record (v0.3): the step's size r over
    the wall it goes across, r/t, as the board wrote it; an alternative's
    r' stands at r'/t. Returns (key, holds, text, evidence) as the source
    template does."""
    if step is None or step.kind not in ("fillet", "chamfer"):
        return None
    if not {"sides-of", "edges-of", "horizontal"} <= set(step.extent.split()):
        return None
    alt = literal_mm(value.split()[0]) if value else None
    if step.across is None or not step.length or alt is None:
        return None
    wall = step.length / step.across
    return (
        f"{step.kind} across a wall",
        alt / wall >= 0.5,
        f"a {step.kind} of size r on both horizontal edges of a pad's sides, the pad t long: refused where r ≥ t/2, r/t ≥ 0.5 (the two roundings meet across the side), r/t the record's ratio across the wall",
        f"r {alt:g}, t {wall:g}",
    )


def blind_through_the_wall(step, value):
    """A blind pocket at least as deep as the wall under it goes through it:
    refused where depth/t ≥ 1, depth/t the record's ratio."""
    if step is None or step.kind != "pocket" or step.extent != "to-depth":
        return None
    alt = literal_mm(value.split()[0]) if value else None
    if step.depth is None or not step.length or alt is None:
        return None
    wall = step.length / step.depth
    return (
        "pocket through its wall",
        alt / wall >= 1.0,
        "a blind pocket of depth d into a wall t thick: refused where d/t ≥ 1 (it is not blind), d/t the record's depth over thickness",
        f"d {alt:g}, t {wall:g}",
    )


RECORD_TEMPLATES = [across_a_wall, blind_through_the_wall]


def step_at(corpus, example, label):
    return next((s for s in corpus.steps if s.example == example and s.label == label), None)


def match(corpus, ref, value):
    """The template a refutation meets, and its reading of `value`: from the
    source to v0.2, from the step's record from v0.3."""
    if corpus.sourceless:
        st = step_at(corpus, ref["example"], ref["step"])
        for t in RECORD_TEMPLATES:
            hit = t(st, value)
            if hit:
                return hit
        return None
    src = corpus.sources.get(ref["example"])
    if not src:
        return None
    st, _ = find_statement(src, ref["step"])
    for t in TEMPLATES:
        hit = t(corpus, src, st, value)
        if hit:
            return hit
    return None


def pattern_b(corpus):
    """(b) Refutations recurring with a describable precondition → a check
    rule, the condition stated so the checker could enforce it."""
    proposals, unruled = [], []
    groups = defaultdict(lambda: {"refuted": [], "survived": [], "text": None})
    for ref in corpus.refutations:
        hit = match(corpus, ref, ref["alternative"])
        key = f"{ref['example']} choice.{ref['step']} {ref['alternative']}"
        if not hit:
            whence = "the step's record" if corpus.sourceless else "the source"
            unruled.append(Unruled("b", f"{key}: {ref['why']}", f"evidence without a rule: no precondition the register can state from {whence}", [key]))
            continue
        g = groups[hit[0]]
        g["text"] = hit[2]
        g["refuted"].append((key, hit[1], hit[3]))
        # the alternatives the kernel built, under the same template
        for alt in ref["choice"]["alternatives"]:
            if alt == ref["choice"].get("chosen"):
                h = match(corpus, ref, alt)
                if h and h[0] == hit[0]:
                    g["survived"].append((f"{ref['example']} choice.{ref['step']} {alt}", h[1], h[3]))
    for name, g in sorted(groups.items()):
        held = all(h for _, h, _ in g["refuted"])
        clean = not any(h for _, h, _ in g["survived"])
        ev = "; ".join(f"{k} refuted ({v})" for k, _, v in g["refuted"]) + "".join(
            f"; {k} built ({v})" for k, _, v in g["survived"]
        )
        keys = [k for k, _, _ in g["refuted"] + g["survived"]]
        if not held or not clean:
            unruled.append(Unruled("b", f"{name}: {ev}", "contradicted: the condition does not separate what was refuted from what was built", keys))
        elif len(g["refuted"]) < 2:
            unruled.append(Unruled("b", f"{name}: {ev}", f"one refutation: the condition is stated ({g['text']}) and separates it from the survivor, but it has not recurred", keys + support(corpus.receipts, ["fillet", "refut"])))
        else:
            proposals.append(
                Proposal(
                    "b",
                    f"check rule: {name}",
                    g["text"],
                    f"{len(g['refuted'])} refutations, each meeting the condition; {len(g['survived'])} built alternatives, none meeting it: {ev}",
                    "check rule (a C-code)",
                    keys + support(corpus.receipts, ["fillet", "refut"]),
                )
            )
    return proposals, unruled


def squash(words):
    """A sketch's element run with its repeats folded: `at circle at
    circle` → `(at circle)+`."""
    w = list(words)
    for n in (2, 3, 1):
        out, i = [], 0
        while i < len(w):
            run = w[i : i + n]
            j = i + n
            reps = 1
            while len(run) == n and w[j : j + n] == run:
                j += n
                reps += 1
            if reps > 1:
                out.append("(" + " ".join(run) + ")+")
                i = j
            else:
                out.append(w[i])
                i += 1
        w = out
    return w


def units(src, scope):
    """The units of a scope a derived word could factor: a sketch with the
    feature that consumes it, or one feature statement on its own."""
    out, used = [], set()
    for k, st in enumerate(scope):
        if k in used:
            continue
        if st.sketch is not None:
            for j in range(k + 1, len(scope)):
                nxt = scope[j]
                name = nxt.first_name(src.words)
                if name == st.sketch or (name is None and j == k + 1 and nxt.sketch is None):
                    used.update((k, j))
                    out.append((st, nxt))
                    break
        elif st.maker in MAKERS or st.maker in src.all_defs:
            out.append((st,))
    return out


def unit_shape(unit, src):
    """A unit's words, its repeats folded; the words that place its sketch
    dropped, since they are the derived word's input, not its body."""
    parts = []
    for st in unit:
        ws = list(st.words)
        if st.sketch is not None and "sketch" in ws:
            ws = ws[ws.index("sketch") :]
        parts.append(" ".join(squash(ws)))
    return " | ".join(parts)


def expand_shape(name, src, depth=0):
    """A definition's body as unit shapes."""
    if depth > 8 or name not in src.bodies:
        return [name]
    return [unit_shape(u, src) for u in units(src, src.bodies[name])]


ELEMENTS = {"circle", "rect", "arc", "line", "shoulder", "journal", "taper", "relief"}


def operands(unit):
    """A unit's operands by role, as written: where its sketch is placed,
    the points, diameters and sizes of its elements, the feature's length."""
    ops = {"place": "", "offset": None, "points": [], "d": [], "wh": [], "length": None}
    sk = unit[0] if unit[0].sketch is not None else None
    if sk is not None:
        t = [x for _, x in sk.toks]
        k = t.index("sketch")
        ops["place"] = " ".join(t[:k])
        body = t[k + 2 :]
        if body[:1] == [":at"]:
            ops["offset"] = " ".join(body[1:3])
            body = body[3:]
        group = []
        for x in body:
            if x in ELEMENTS:
                g = [y for y in group if y != "end-sketch"]
                if x == "circle":
                    d = [i for i, y in enumerate(g) if y.startswith("Ø")]
                    if d:
                        ops["d"].append(" ".join(g[d[0] : d[0] + 2]))
                        g = g[: d[0]]
                elif x == "rect":
                    ops["wh"].append(" ".join(g[-4:]))
                    g = g[:-4]
                pt = [y for y in g if y != "at"]
                ops["points"].append(" ".join(pt) if pt else "origin")
                group = []
            elif x == ":as":
                group = ["<as>"]
            elif group[:1] == ["<as>"]:
                group = []
            else:
                group.append(x)
    feat = unit[-1]
    t = [x for _, x in feat.toks]
    lens = [f"{a} mm" for a, b in zip(t, t[1:]) if b == "mm" and literal_mm(a) is not None]
    if lens:
        ops["length"] = lens[-1]
    ops["label"] = feat.label
    return ops


def drill_use(o):
    at = " ".join(f"{p} at" if p not in ("origin",) and "centre-of" not in p else p for p in o["points"])
    place = o["place"] + (f" :at {o['offset']}" if o["place"] == "xy" and o["offset"] else "")
    return f"{place} {at} drill-through :dia {o['d'][0]} :as {o['label']}"


def bore_use(o):
    at = " ".join(f"{p} at" if p != "origin" and "centre-of" not in p else p for p in o["points"])
    place = o["place"] + (f" :at {o['offset']}" if o["place"] == "xy" and o["offset"] else "")
    return f"{place} {at} blind-bore :dia {o['d'][0]} :depth {o['length']} :as {o['label']}"


# A derived word's name: a drawing-office action, by what the unit makes.
# A unit with no entry is evidence without a word, never named by the
# script. Each entry: the test on the shape and its operands, the name,
# its signature (rule 11: more than two heterogeneous inputs take named
# values), the gloss, and the use rewritten with it, to read aloud.
NAMES = [
    (lambda sh, o: sh == "sketch origin rect end-sketch | pad" and o["place"] == "xy" and o["offset"] == "0 mm",
     "stock", "( w h t -- solid )",
     "a block of stock w by h, t thick, squared on the base plane at the origin",
     lambda o: f"{o['wh'][0]} {o['length']} stock :as {o['label']}"),
    (lambda sh, o: re.fullmatch(r"sketch (\(at circle\)\+|at circle|\S+ centre-of circle) end-sketch \| through pocket", sh) is not None,
     "drill-through", "( faces point2… :dia d -- solid )",
     "holes Ø d drilled through from the face at the points",
     drill_use),
    (lambda sh, o: re.fullmatch(r"sketch (\(at circle\)\+|at circle|origin circle|\S+ centre-of circle) end-sketch \| to-depth pocket", sh) is not None and o["length"] is not None,
     "blind-bore", "( faces point2… :dia d :depth length -- solid )",
     "holes Ø d bored to the depth from the face at the points",
     bore_use),
    (lambda sh, o: sh == "sides-of edges-of vertical fillet",
     "round-corners", "( solid r -- solid )",
     "the corners of the block rounded r: the vertical edges of its sides",
     lambda o: f"<solid> {o['length']} round-corners :as {o['label']}"),
]


def private(src, unit):
    """A unit a word can take whole: its sketch, and the sketch's elements,
    referred to by nothing outside it."""
    sk = unit[0].sketch
    if sk is None:
        return True
    inside = {id(st) for st in unit}
    for scope in [src.statements] + list(src.bodies.values()):
        for st in scope:
            if id(st) in inside:
                continue
            for _, x in st.toks:
                if x == sk or x.startswith(sk + "."):
                    return False
    return True


def heterogeneous(sig):
    """Positional inputs of more than one kind (rule 11): a like-unit group
    (w h t; point2…) counts once; a named value (`:dia d`) not at all."""
    ins = sig.strip("()").split("--")[0].split()
    pos, skip = [], False
    for x in ins:
        if skip:
            skip = False
            continue
        if x.startswith(":"):
            skip = True
            continue
        pos.append("length" if x in ("w", "h", "t", "d", "r", "length") else x.rstrip("…"))
    return len(set(pos))


def pattern_c(corpus):
    """(c) The same word sequence across designs → a derived word."""
    proposals, unruled = [], []
    if corpus.version >= 0.4:
        return pattern_c_outline(corpus)
    if corpus.sourceless:
        # a word sequence is the source's own text: from v0.3 the register
        # reads none (cad-core-007 ruling 6), so (c) is not run
        unruled.append(Unruled("c", "not run: a derived word is a sequence of the source's words, and v0.3 parses no source", "cad-core-007 ruling 6; every (c) proposal of v0.1 and v0.2 is ruled (REG-C1–C4)", []))
        return proposals, unruled
    occ = defaultdict(list)
    for name, src in corpus.sources.items():
        scopes = [src.statements] + [src.bodies[d] for d in src.defs]
        for scope in scopes:
            for unit in units(src, scope):
                shape = unit_shape(unit, src)
                if len(shape.replace("|", " ").split()) >= 3:
                    occ[shape].append((name, unit))
    defined = {}
    for name, src in corpus.sources.items():
        for d in src.defs:
            for sh in expand_shape(d, src):
                defined.setdefault(sh, d)
    named = defaultdict(list)
    for shape, hits in sorted(occ.items(), key=lambda kv: (-len({n for n, _ in kv[1]}), kv[0])):
        designs = sorted({n for n, _ in hits})
        if len(designs) < 2:
            continue
        families = sorted({corpus.sources[n].blank for n in designs})
        keys = [f"{n} line {u[0].line}" for n, u in hits]
        what = f"`{shape}`: {len(hits)} times in {len(designs)} designs ({', '.join(designs)}), {len(families)} families"
        if shape in defined:
            unruled.append(Unruled("c", what, f"already a word: `{defined[shape]}` expands to it", keys))
            continue
        fits = [(e, [h for h in hits if e[0](shape, operands(h[1])) and private(corpus.sources[h[0]], h[1])]) for e in NAMES]
        fits = [(e, hs) for e, hs in fits if hs]
        if not fits and hits[0][1][-1].maker in corpus.sources[hits[0][0]].all_defs:
            unruled.append(Unruled("c", what, f"a derived word's use: the sketch handed to `{hits[0][1][-1].maker}` could be its input (a point, `:at`), a change to its signature, not a new word", keys))
            continue
        if not fits:
            unruled.append(Unruled("c", what, "evidence without a word: no drawing-office action names it (a sequence, not yet a word)", keys))
            continue
        e, hs = fits[0]
        if len({n for n, _ in hs}) < 2:
            unruled.append(Unruled("c", what, f"named `{e[1]}` only where its condition holds, and that is one design", keys))
            continue
        named[e[1]].append((shape, hs, e))
    for nm, shapes in named.items():
        e = shapes[0][2]
        hits = [h for _, hs, _ in shapes for h in hs]
        designs = sorted({n for n, _ in hits})
        families = sorted({corpus.sources[n].blank for n in designs})
        uses = []
        for n, u in hits:
            o = operands(u)
            said = " ".join(x for st in u for _, x in st.toks)
            if not any(x[0] == n for x in uses):
                uses.append((n, said, e[4](o)))
        written = "; ".join(f"`{sh}`" for sh, _, _ in shapes)
        if any(u[0].sketch is not None for _, u in hits):
            written += ", where the sketch and its elements are referred to by nothing else"
        het = heterogeneous(e[2])
        proposals.append(
            Proposal(
                "c",
                f"pack word `{nm} {e[2]}`: {e[3]}",
                f"what it factors: {written}; heterogeneous positional inputs {het} (rule 11 allows two); read aloud: "
                + " / ".join(f"{n}: `{said}` becomes `{new}`" for n, said, new in uses[:2]),
                f"{len(hits)} uses in {len(designs)} designs ({', '.join(designs)}), {len(families)} famil{'y' if len(families) == 1 else 'ies'}",
                "pack word (shop library)",
                [f"{n} line {u[0].line}" for n, u in hits],
            )
        )
    return proposals, unruled


FEATURES = {"pad", "pocket", "fillet", "chamfer", "revolve", "groove", "pattern", "hole", "loft", "sweep", "mirror", "boolean", "import"}

# A derived word's name from the outline (v0.4): the units the source-read
# names took, as the board's tree and the step records give them. The test,
# the name (its signature and gloss are NAMES'), on a unit's token and its
# place in its level.
OUTLINE_NAMES = [
    (lambda t, first, placed: first and placed == "plane" and t == "pad of 4 line", "stock"),
    (lambda t, first, placed: re.fullmatch(r"pocket through of (\d+ )?circle", t) is not None, "drill-through"),
    (lambda t, first, placed: re.fullmatch(r"pocket to-depth of (\d+ )?circle", t) is not None, "blind-bore"),
    (lambda t, first, placed: t == "fillet edges sides-of edges-of vertical", "round-corners"),
]


def profile_from(node):
    """A feature node's profile from its sketch's elements in the outline:
    `4 line`, `circle`, `2 circle` (as the record writes it)."""
    kinds = Counter()
    for c in node.get("children", []):
        if c.get("kind") == "sketch":
            for e in c.get("children", []):
                kinds[e.get("kind", "?")] += 1
    return " ".join(f"{n} {k}" if n > 1 else k for k, n in sorted(kinds.items())) or "-"


def unit_token(node, records):
    """A feature node as a word of the outline's sequence: its kind, its
    extent and profile from its record where the build has one, else from
    the tree. Where its sketch lies, beside it."""
    rec = records.get(node.get("path")) or records.get(node.get("name"))
    if rec is None:
        # a step with no record (a part's, built inside an assembly): its
        # extent is not known, and is not guessed
        return " ".join([node.get("kind", "?"), "?", "of", profile_from(node)]), "?"
    kind = rec.get("kind") or node.get("kind", "?")
    extent = rec.get("extent", "-")
    profile = rec.get("profile") or profile_from(node)
    words = [kind]
    if extent not in ("-", "?", None):
        words.append(extent)
    if profile not in ("-", "?", None):
        words += ["of", profile]
    return " ".join(words), rec.get("placed", "?")


def outline_levels(outline, records):
    """The outline's word sequences: each level of the board's tree (a
    design's, a part's, a derived word's body) as its feature units in
    history order, and each derived word's body (its kind, a collapsed
    node's) as the shape it expands to."""
    levels, bodies = [], {}

    def flat(node):
        out = []
        for c in node.get("children", []):
            if c.get("same"):
                continue
            if c.get("kind") in FEATURES:
                out.append(unit_token(c, records)[0])
            elif c.get("collapsed"):
                out += flat(c)
        return out

    def walk(node, inside):
        seq = []
        for c in node.get("children", []):
            if c.get("same"):
                continue
            k = c.get("kind")
            if k in FEATURES:
                tok, placed = unit_token(c, records)
                seq.append((c.get("path"), tok, placed))
            elif c.get("collapsed"):
                bodies.setdefault(" | ".join(flat(c)), k)
                walk(c, k)
            elif k not in ("sketch", "interface", "dimension", "view", "view-group", "balloon", "sheet", "bom", "bom-table", "mate", "datum"):
                walk(c, inside)
        if seq:
            levels.append((inside, seq))

    root = (outline or {}).get("outline") or {}
    walk(root, None)
    return levels, bodies


def part_records(outline, build):
    """The records of an assembly's parts' steps (cad-core-009 ruling 1), by
    each step's path in the outline: a part's steps are its build's
    `part_features`, under the names of the parts that hold them, each
    labelled as in its own part; in the outline they hang under an
    instance of the part, their paths the instance's then the label."""
    by = {(f["part"], f["feature"]): f.get("record") or {} for f in build.get("part_features", [])}
    out = {}

    def walk(node, parts, prefix):
        for c in node.get("children", []):
            if c.get("same"):
                continue
            k, path = c.get("kind"), c.get("path") or ""
            if k == "instance":
                walk(c, parts, path + ".")
            elif k == "part":
                walk(c, parts + [c.get("name")], prefix)
            else:
                if parts and k in FEATURES and path.startswith(prefix):
                    rec = by.get((".".join(parts), path[len(prefix):]))
                    if rec is not None:
                        out[path] = rec
                walk(c, parts, prefix)

    walk((outline or {}).get("outline") or {}, [], "")
    return out


def pattern_c_outline(corpus):
    """(c) from v0.4 (cad-core-008 ruling 1): the same word sequence across
    designs, read from the outline (the board's tree), each unit's class
    from its step's record, so no source is parsed. A sequence is one unit
    or two in a row at one level outside a derived word; a derived word's
    body (a collapsed node) is what it expands to. Named by the units the
    source-read names took; whether a unit's sketch is referred to by
    anything else is the source's to say, and is not judged here."""
    proposals, unruled = [], []
    occ, defined = defaultdict(list), {}
    for name, outline in sorted(corpus.outlines.items()):
        b = corpus.builds.get(name, {})
        records = {f["feature"]: f.get("record") or {} for f in b.get("features", [])}
        records.update(part_records(outline, b))
        levels, bodies = outline_levels(outline, records)
        for body, word in bodies.items():
            if body:
                defined.setdefault(body, word)
        for inside, seq in levels:
            if inside is not None:
                continue
            for i, (path, tok, placed) in enumerate(seq):
                occ[tok].append((name, path, i == 0, placed))
                if i + 1 < len(seq):
                    occ[f"{tok} | {seq[i + 1][1]}"].append((name, path, False, placed))
    named = defaultdict(list)
    for shape, hits in sorted(occ.items(), key=lambda kv: (-len({h[0] for h in kv[1]}), kv[0])):
        designs = sorted({h[0] for h in hits})
        if len(designs) < 2 or len(shape.replace("|", " ").split()) < 3:
            continue
        families = sorted({family_of(n, corpus.builds.get(n, {}), corpus.facts) for n in designs})
        keys = [f"{n} outline {p}" for n, p, _, _ in hits]
        what = f"`{shape}`: {len(hits)} times in {len(designs)} designs ({', '.join(designs)}), {len(families)} families"
        if "?" in shape.split():
            unruled.append(Unruled("c", what, "evidence without a record: a step of a part built inside an assembly carries no record in the build, so its class is not known (`?`)", keys))
            continue
        if shape in defined:
            unruled.append(Unruled("c", what, f"already a word: `{defined[shape]}` expands to it", keys))
            continue
        fits = [(nm, [h for h in hits if test(shape, h[2], h[3])]) for test, nm in OUTLINE_NAMES]
        fits = [(nm, hs) for nm, hs in fits if hs]
        if not fits:
            unruled.append(Unruled("c", what, "evidence without a word: no drawing-office action names it (a sequence, not yet a word)", keys))
            continue
        nm, hs = fits[0]
        if len({h[0] for h in hs}) < 2:
            unruled.append(Unruled("c", what, f"named `{nm}` only where its condition holds, and that is one design", keys))
            continue
        named[nm].append((shape, hs))
    for nm, shapes in named.items():
        e = next(x for x in NAMES if x[1] == nm)
        hits = [h for _, hs in shapes for h in hs]
        designs = sorted({h[0] for h in hits})
        families = sorted({family_of(n, corpus.builds.get(n, {}), corpus.facts) for n in designs})
        proposals.append(
            Proposal(
                "c",
                f"pack word `{nm} {e[2]}`: {e[3]}",
                "what it factors, read from the outline and the step records: " + "; ".join(f"`{sh}`" for sh, _ in shapes)
                + f"; heterogeneous positional inputs {heterogeneous(e[2])} (rule 11 allows two); whether its sketch is referred to by anything else is not read (no source)",
                f"{len(hits)} uses in {len(designs)} designs ({', '.join(designs)}), {len(families)} famil{'y' if len(families) == 1 else 'ies'}",
                "pack word (shop library)",
                [f"{n} outline {p}" for n, p, _, _ in hits],
            )
        )
    return proposals, unruled


def pattern_d(corpus):
    """(d) Realised risk by word class → a rehearsal budget allocation and
    `legal_moves` ordering."""
    table = defaultdict(lambda: {"steps": 0, "predicted": 0, "settled": 0, "refuted": 0, "why": Counter(), "families": set(), "keys": []})
    for s in corpus.steps:
        cls = f"{corpus.packs.get(s.word, '?')}/{s.word}"
        row = table[cls]
        row["steps"] += 1
        row[s.source] += 1
        row["families"].add(s.blank)
        if s.source == "settled":
            row["why"][s.why] += 1
            row["keys"].append(f"{s.example} feature.{s.label}")
    for ref in corpus.refutations:
        if corpus.sourceless:
            st = step_at(corpus, ref["example"], ref["step"])
            w = st.word if st else "?"
        else:
            src = corpus.sources.get(ref["example"])
            st, _ = find_statement(src, ref["step"]) if src else (None, [])
            w = st.maker if st else "?"
        cls = f"{corpus.packs.get(w, '?')}/{w}"
        table[cls]["refuted"] += 1
        table[cls]["keys"].append(f"{ref['example']} choice.{ref['step']}")
    total = sum(r["settled"] + r["refuted"] for r in table.values())
    proposals, unruled = [], []
    shares = {}
    for cls, r in sorted(table.items()):
        undecided = r["settled"] + r["refuted"]
        r["undecided"] = undecided / r["steps"] if r["steps"] else 0
        shares[cls] = undecided / total if total else 0
    risky = [c for c, r in table.items() if r["undecided"] >= 0.5 and len(r["families"]) >= 2 and r["steps"] >= 3]
    if risky:
        proposals.append(
            Proposal(
                "d",
                "rehearsal budget split by word class, in proportion to each class's undecided steps (this corpus: "
                + ", ".join(f"{c} {shares[c]:.0%}" for c in sorted(shares, key=lambda c: -shares[c]) if shares[c])
                + "); `legal_moves` lists a class decided at the intent tier before one undecided in half its steps or more",
                "a word class whose steps are settled or refuted in ≥ 50% of ≥ 3 steps over ≥ 2 families (" + ", ".join(f"{c} {table[c]['undecided']:.0%} of {table[c]['steps']}" for c in sorted(risky)) + "); the split recomputed by the register at each tranche exit, ruled before it is used",
                "; ".join(f"{c}: {r['settled']} settled + {r['refuted']} refuted of {r['steps']}" for c, r in sorted(table.items()) if r["settled"] + r["refuted"]),
                "budget (rehearsal) and `legal_moves` ordering",
                [k for c in sorted(risky) for k in table[c]["keys"]],
            )
        )
    else:
        unruled.append(Unruled("d", "no word class undecided in half its steps over two families", "too thin", []))
    return proposals, unruled, table, shares


def ref_shape(desc):
    """A reference's shape: its words, the names in it dropped."""
    return " ".join(w for w in desc.split() if w in VOCAB_WORDS) or "(a name)"


VOCAB_WORDS = set()


def pattern_e(corpus):
    """(e) Ambiguous or Lost clustering on a reference shape → a naming or
    provenance proposal; and a tree the outline refused (a collision)."""
    VOCAB_WORDS.clear()
    VOCAB_WORDS.update(corpus.packs)
    table = defaultdict(Counter)
    where = defaultdict(set)
    for name, b in corpus.builds.items():
        for r in b.get("references", []):
            sh = ref_shape(r["reference"])
            table[sh][r["state"]] += 1
            if r["state"] in ("Ambiguous", "Lost"):
                where[sh].add(name)
    proposals, unruled = [], []
    for sh, c in sorted(table.items()):
        bad = c["Ambiguous"] + c["Lost"]
        if bad >= 2 and len(where[sh]) >= 2:
            proposals.append(
                Proposal(
                    "e",
                    f"provenance for `{sh}`: name what it points at where it is made",
                    f"a reference of the shape `{sh}`: Ambiguous or Lost in {bad} of {sum(c.values())}",
                    f"{dict(c)} in {', '.join(sorted(where[sh]))}",
                    "provenance",
                    sorted(where[sh]),
                )
            )
        elif bad:
            unruled.append(Unruled("e", f"`{sh}`: {dict(c)}", "one design: not a cluster", sorted(where[sh])))
    for name, o in sorted(corpus.outlines.items()):
        why = o.get("refused")
        m = re.search(r"two nodes answer to `([^`]+)`: (.+)$", why or "")
        if not m:
            continue
        path, what = m.group(1), m.group(2)
        proposals.append(
            Proposal(
                "e",
                f"check rule (naming): refuse at check what the outline refuses at `{path}`",
                f"in an assembly, a part named N (`part \"…\" :as N`) whose own file labels a node N: in the instance's transparent scope (cad-core-001 ruling 3) `<instance>.N` answers to both ({what}); one name is one node within a scope (V&S naming rules), so `check` refuses it with the two spans, as the outline does today only when it is asked",
                f"{name}: the outline refused (`{why}`) while the build is `{corpus.builds.get(name, {}).get('status')}`; the build and the conformance facts do not see it",
                "check rule (naming) / provenance",
                [f"{name} outline"] + support(corpus.receipts, ["transparent"]),
            )
        )
    return proposals, unruled, table


def cells(line):
    """A markdown table row's cells, a `\\|` inside a cell kept."""
    parts = re.split(r"(?<!\\)\|", line.strip())
    return [c.strip() for c in parts[1:-1]]


def ident(pattern, proposal):
    """What a proposal proposes, whatever this corpus counted beside it: an
    Appendix B row's class (its delta dropped), a check rule's or a
    provenance's text, a pack word's name, a budget's rule (its shares
    dropped). Two runs proposing one thing have one ident."""
    t = " ".join(proposal.replace("\\|", "|").split())
    if pattern == "a":
        t = t.split(" →")[0]
    elif pattern == "c":
        m = re.match(r"pack word `([^ `]+)", t)
        t = m.group(1) if m else t
    elif pattern == "d":
        t = t.split(" (this corpus")[0]
    return (pattern, t)


def read_ruled(paths):
    """Every proposal a ruled register has a ruling for (cad-core-007 ruling
    5): its run, id, ident and the owner's words in its Ruling column."""
    out = []
    for path in paths:
        path = Path(path)
        if not path.exists():
            continue
        m = re.search(r"_v([0-9.]+)\.md$", path.name)
        version = m.group(1) if m else path.name
        for line in path.read_text().splitlines():
            if not line.startswith("| REG-"):
                continue
            c = cells(line)
            if len(c) < 8 or not c[-1]:
                continue
            out.append({
                "version": version,
                "id": c[0],
                "ident": ident(c[1].strip("()"), c[2]),
                "ruling": c[-1],
            })
    return out


def run(corpus, ruled=()):
    """Every pattern over the corpus: proposals numbered, the unruled kept;
    a proposal a ruled register already ruled is subtracted, listed with
    its ruling, and takes no id (cad-core-007 ruling 5)."""
    pa, ua = pattern_a(corpus)
    pb, ub = pattern_b(corpus)
    pc, uc = pattern_c(corpus)
    pd, ud, risk, shares = pattern_d(corpus)
    pe, ue, refs = pattern_e(corpus)
    known = {}
    for r in ruled:
        known.setdefault(r["ident"], []).append(r)
    proposals, subtracted = [], []
    for p in pa + pb + pc + pd + pe:
        before = known.get(ident(p.pattern, p.proposal))
        members = getattr(p, "members", None)
        if not before and members and all(m in known for m in members):
            # a merged row whose every member was ruled (v0.4)
            before = [r for m in members for r in known[m]]
            before = [r for i, r in enumerate(before) if r not in before[:i]]
        if before:
            subtracted.append((p, before))
        else:
            proposals.append(p)
    seq = Counter()
    for p in proposals:
        seq[p.pattern] += 1
        p.id = f"REG-{p.pattern.upper()}{seq[p.pattern]}"
    return {
        "proposals": proposals,
        "subtracted": subtracted,
        "unruled": ua + ub + uc + ud + ue,
        "risk": risk,
        "shares": shares,
        "refs": refs,
    }



# ---------------------------------------------------------------- the output


def numbers(corpus):
    """The corpus's size, from the facts and the outcomes."""
    f = corpus.facts
    status = Counter(v.get("status") for v in f.values())
    liveness = Counter()
    for v in f.values():
        m = re.findall(r"(\w[\w-]*) (\d+)", v.get("liveness", ""))
        for k, n in m:
            liveness[k] += int(n)
    nr = Counter(v for ex in f.values() for k, v in ex.items() if k.startswith("needs-rehearsal."))
    budgets = [v.get("kernel_budget", "0/0").split()[0].split("/") for v in f.values()]
    calls = sum(int(u) for u, _ in budgets)
    limit = max((int(u) / int(m), f"{u}/{m}") for u, m in budgets if int(m))[1] if budgets else "0/0"
    refs = Counter(r["state"] for b in corpus.builds.values() for r in b.get("references", []))
    words = Counter()
    if corpus.sourceless:
        # the words the records name: the step's word, its selector words
        for s in corpus.steps:
            words.update(w for w in [s.word, *s.extent.split(), *s.placed.split()] if w in corpus.packs)
    for src in corpus.sources.values():
        for scope in [src.statements] + [src.bodies[d] for d in src.defs]:
            for st in scope:
                words.update(st.words)
    base = Counter({w: n for w, n in words.items() if w in corpus.packs})
    derived = Counter({w: n for w, n in words.items() if w not in corpus.packs})
    forks = [x for b in corpus.builds.values() for x in (b.get("forks") or [])]
    instances = sum(len(b.get("instances") or []) for b in corpus.builds.values())
    steps = corpus.steps
    # the facts and the outcomes agree on every step's source, or say where not
    disagree = [
        f"{s.example} {s.label}: facts `{corpus.facts[s.example].get('feature.' + s.label, '?').split()[0]}` outcome `{s.source}`"
        for s in steps
        if corpus.facts.get(s.example) and corpus.facts[s.example].get("feature." + s.label, "").split()[:1] != [s.source]
    ]
    t = corpus.tests
    t_live = Counter()
    for v in t.values():
        for k, n in re.findall(r"(\w[\w-]*) (\d+)", v.get("liveness", "")):
            t_live[k] += int(n)
    t_steps = [s for s in steps if s.example in t]
    tests = {
        "outcomes": len(t),
        "status": dict(Counter(v.get("status") for v in t.values())),
        "steps": len(t_steps),
        "predicted": sum(1 for s in t_steps if s.source == "predicted"),
        "settled": sum(1 for s in t_steps if s.source == "settled"),
        "liveness": dict(t_live),
        "contradicted": sorted(f"{n} {k[len('contradicted.'):]}: {v}" for n, v2 in t.items() for k, v in v2.items() if k.startswith("contradicted.")),
        "families": dict(Counter(re.sub(r"-\d+$", "", n) for n in t)),
    }
    return {
        "tests": tests,
        "builds": sum(status.values()),
        "status": dict(status),
        "instances": instances,
        "forks": len(forks),
        "steps": len(steps),
        "predicted": sum(1 for s in steps if s.source == "predicted"),
        "settled": sum(1 for s in steps if s.source == "settled"),
        "refutations": len(corpus.refutations),
        "needs_rehearsal": dict(nr),
        "liveness": dict(liveness),
        "references": dict(refs),
        "kernel_calls": (calls, limit),
        "words": base,
        "derived": derived,
        "vocabulary": len(corpus.packs),
        "unused": sorted(w for w in corpus.packs if w not in words),
        "receipts": len(corpus.receipts),
        "deviations": sum(len(r["deviations"]) for r in corpus.receipts.values()),
        "questions": sum(len(r["questions"]) for r in corpus.receipts.values()),
        "disagree": disagree,
        "from_records": corpus.sourceless,
    }


def cell(x):
    return str(x).replace("|", "\\|").replace("\n", " ")


def corpus_md(n):
    out = ["## The corpus", ""]
    out.append(f"- **Builds:** {n['builds']} examples ({', '.join(f'{v} {k}' for k, v in sorted(n['status'].items()))}), {n['instances']} part instances built inside assemblies, {n['forks']} rehearsal forks played; {n['kernel_calls'][0]} kernel calls in all, the most against its budget {n['kernel_calls'][1]}")
    out.append(f"- **Steps:** {n['steps']} ({n['predicted']} predicted, {n['settled']} settled by the kernel); NeedsRehearsal in the facts (assemblies' parts included): " + ", ".join(f"{k} {v}" for k, v in sorted(n["needs_rehearsal"].items())))
    t = n["tests"]
    if t["outcomes"]:
        out.append(f"- **The tests' corpus** (`CAD_CORPUS`, cad-core-004 ruling 4): {t['outcomes']} outcomes ({', '.join(f'{v} {k}' for k, v in sorted(t['families'].items()))}; {', '.join(f'{v} {k}' for k, v in sorted(t['status'].items()))}); {t['steps']} steps ({t['predicted']} predicted, {t['settled']} settled by the kernel), each step's class from its record (ruling 5); the liveness ledger summed: " + ", ".join(f"{k} {v}" for k, v in t["liveness"].items()) + f"; {len(t['contradicted'])} contradictions" + (": " + "; ".join(t["contradicted"]) if t["contradicted"] else ""))
    out.append(f"- **Refutations:** {n['refutations']}")
    out.append("- **References by standing** (the outcomes' reference list): " + ", ".join(f"{k} {v}" for k, v in sorted(n["references"].items())) + "; the liveness ledger summed over the facts: " + ", ".join(f"{k} {v}" for k, v in n["liveness"].items()))
    out.append(f"- **Receipts:** {n['receipts']}, with {n['deviations']} deviations and {n['questions']} open questions read as text")
    if n.get("from_records"):
        out.append(f"- **Words the records name** (no source read: each step's word and its selector words; a sketch's own words are not in a record), {len(n['words'])} of the {n['vocabulary']} base words, {sum(n['words'].values())} uses: " + ", ".join(f"`{w}` {c}" for w, c in n["words"].most_common()))
        out.append("- **Base words no record names:** " + ", ".join(f"`{w}`" for w in n["unused"]))
    else:
        out.append(f"- **Words used** ({len(n['words'])} of the {n['vocabulary']} base words, {sum(n['words'].values())} uses; {len(n['derived'])} derived words, {sum(n['derived'].values())} uses): " + ", ".join(f"`{w}` {c}" for w, c in n["words"].most_common()) + "; derived: " + ", ".join(f"`{w}` {c}" for w, c in n["derived"].most_common()))
    if not n.get("from_records"):
        out.append("- **Base words no example uses:** " + ", ".join(f"`{w}`" for w in n["unused"]))
    if n["disagree"]:
        out.append("- **Facts and outcomes disagree:** " + "; ".join(n["disagree"]))
    else:
        out.append("- The facts and the outcomes agree on every step's source (predicted or settled).")
    return out


def proposals_md(res):
    out = ["| Id | Pattern | Proposal | Condition | Evidence | Would change | Supported by | Ruling |", "| --- | --- | --- | --- | --- | --- | --- | --- |"]
    for p in res["proposals"]:
        sup = ", ".join(p.support[:8]) + (f" (+{len(p.support) - 8})" if len(p.support) > 8 else "")
        out.append(f"| {p.id} | ({p.pattern}) | {cell(p.proposal)} | {cell(p.condition)} | {cell(p.evidence)} | {p.lands} | {cell(sup)} | |")
    return out


def subtracted_md(res):
    out = ["| Proposed again | Ruled at | Ruling |", "| --- | --- | --- |"]
    for p, before in res["subtracted"]:
        out.append(f"| ({p.pattern}) {cell(p.proposal)} | {', '.join(f'v{r['version']} {r['id']}' for r in before)} | {cell(' / '.join(r['ruling'] for r in before))} |")
    return out


def unruled_md(res):
    out = ["| Pattern | What the corpus shows | Why it is not proposed |", "| --- | --- | --- |"]
    for u in res["unruled"]:
        out.append(f"| ({u.pattern}) | {cell(u.what)} | {cell(u.why)} |")
    return out


def risk_md(res):
    out = ["| Word class | Steps | Predicted | Settled | Refuted | Undecided | Share of the undecided | Why undecided |", "| --- | --- | --- | --- | --- | --- | --- | --- |"]
    for c, r in sorted(res["risk"].items(), key=lambda kv: -kv[1]["steps"]):
        out.append(f"| `{c}` | {r['steps']} | {r['predicted']} | {r['settled']} | {r['refuted']} | {r['undecided']:.0%} | {res['shares'][c]:.0%} | {', '.join(f'{k} {v}' for k, v in r['why'].items())} |")
    return out


def refs_md(res):
    out = ["| Reference shape | Resolved | Ambiguous | Lost | Pending | Unresolved |", "| --- | --- | --- | --- | --- | --- |"]
    for sh, c in sorted(res["refs"].items(), key=lambda kv: -sum(kv[1].values())):
        out.append(f"| `{sh}` | {c['Resolved']} | {c['Ambiguous']} | {c['Lost']} | {c['Pending']} | {c['Unresolved']} |")
    return out


def report(corpus, ruled=()):
    res = run(corpus, ruled)
    n = numbers(corpus)
    out = corpus_md(n) + ["", "## Proposals", ""] + proposals_md(res)
    out += ["", "## Evidence the register does not propose", ""] + unruled_md(res)
    out += ["", "## Risk by word class (d)", ""] + risk_md(res)
    out += ["", "## References by shape (e)", ""] + refs_md(res)
    return "\n".join(out) + "\n", res, n



def thin_md(corpus, n):
    """What the corpus is too thin to say, computed from it."""
    settled = defaultdict(set)
    for s in corpus.steps:
        if s.source == "settled":
            settled[s.cls()].add(s.blank)
    one = sum(1 for f in settled.values() if len(f) < 2)
    if corpus.sourceless:
        blanks = {s.example: s.blank for s in corpus.steps}
    else:
        blanks = {nm: src.blank for nm, src in corpus.sources.items()}
    fam = Counter(blanks.values())
    big, size = fam.most_common(1)[0] if fam else (None, 0)
    on_big = sorted(nm for nm, b in blanks.items() if b == big)
    small = sorted(c for c, r in run_risk(corpus).items() if r["steps"] <= 4)
    return [
        f"- {n['settled']} settled steps in {len(settled)} classes, {one} of them standing in one family only: a promotion from those would be a frequency of one history (pattern a).",
        f"- {n['refutations']} refutation{'s' if n['refutations'] != 1 else ''}: a check rule needs one to recur (pattern b); the generator's tier-3 differential run is the volume source" + (", read here from the tests' corpus." if corpus.tests else " and is not run in this item."),
        f"- References Ambiguous {n['references'].get('Ambiguous', 0)}, Lost {n['references'].get('Lost', 0)} of {sum(n['references'].values())} (the liveness ledger over the facts: ambiguous {n['liveness'].get('ambiguous', 0)}, lost {n['liveness'].get('lost', 0)}): nothing can cluster (pattern e).",
        f"- {len(small)} word classes have four steps or fewer ({', '.join(f'`{c}`' for c in small)}): the risk table (d) ranks them, it does not measure them.",
        f"- {len(fam)} families over {len(blanks)} designs; the largest, {size} designs on one blank ({', '.join(on_big)}): a count by design overstates independence, and the family column says by how much.",
    ]


def run_risk(corpus):
    return pattern_d(corpus)[2]


RUNS = {
    "0.1": ("first run", "(T4.4)", "cad-core-004", ""),
    "0.2": (
        "second run",
        "(the T4 exit)",
        "cad-core-007",
        " The second run reads the tests' corpus beside the examples (`CAD_CORPUS`, cad-core-004 ruling 4): the tier-3 differential run's generated designs, the spindle's twenty edits, the choices and the import, each step's class from the record the board writes (ruling 5). Its ids are its own: v0.1's rulings stand as ruled.",
    ),
    "0.3": (
        "third run",
        "(T5.0)",
        "cad-core-008",
        " The third run parses no source (cad-core-007 ruling 6): each step's class, its conditions and its ratios across a wall (r/t, depth over thickness, hole diameter over wall) are the record the board writes, a design's family is the kernel's shape of its first solid (its hash in the facts), and pattern (c), whose evidence is the source's text, is not run. It subtracts every proposal v0.1 and v0.2 ruled (ruling 5): one proposed again is listed under \"Ruled before\" with its ruling and takes no id, and a ruled proposal re-proposed is a failure of `scripts/test_register.py`. Its ids are its own.",
    ),
    "0.4": (
        "fourth run",
        "(T5.1)",
        "cad-core-009",
        " The fourth run parses no source, as the third (cad-core-007 ruling 6), and runs pattern (c) again from the outline's word sequences (cad-core-008 ruling 1): each level of the board's tree, a unit a feature node with its class from its step's record, a derived word's body the collapsed node it is. Proposals of pattern (a) equal up to the face (where the sketch lies and what it went into) are merged into one row (ruling 6: the face's name is not a condition). It subtracts every proposal v0.1, v0.2 and v0.3 ruled; a merged row is subtracted where every proposal merged into it was ruled. Its ids are its own.",
    ),
    "0.5": (
        "fifth run",
        "(T6.5)",
        "cad-core-016",
        " The fifth run reads as the fourth over the complete lathe: every example the T6 sub-assemblies added (the tailstock's, the carriage's, the feed's, the drive's and the motor's parts), and the tests' corpus, whose bounded volume run is now the lathe's twenty edits across its sub-assemblies (T6.5), not the spindle's. It subtracts every proposal v0.1 to v0.4 ruled. Its ids are its own.",
    ),
}

# the dispatch each run was made under
DISPATCH = {"0.5": "EOP-DISPATCH-CAD-T6 v0.1"}


def proposals_file(corpus, res, n, commit=None, version="0.1"):
    commit = commit or subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    per = Counter(p.pattern for p in res["proposals"])
    which, item, receipt, more = RUNS[version]
    head = [
        f"# EOP-REGISTER-CAD-001 v{version} — The register's {which}",
        "",
        f"Parent: {DISPATCH.get(version, 'EOP-DISPATCH-CAD-T4 v0.1')} {item}; EOP-VS-CAD-DSL-001 \"The register\" (the five patterns, the two safety rules), Law 14, Law 10, \"The outline\", Appendix B. Receipt: {receipt}.{more}",
        "",
        f"Written by `scripts/register.py proposals` at `{commit}` over the corpus below: `conformance/1.1.4.facts`, every example's outcome rebuilt headless once through the MCP server (`build` and `outline`), the receipts in `~/eop-inbox/done/cad-*.md`, and "
        + ("the tests' corpus; no source is read (the examples are built by `collect`, never parsed)" if corpus.sourceless else "`examples/*.cad` with the shop library")
        + ". Execution layer, not intent (AGENTS rule 13).",
        "",
        "**Nothing here is applied.** Each row is a proposal with the runbooks (the facts' keys, the source lines, the receipts' items) that support it; the owner rules on each in the Ruling column, as on a receipt. **A proposal is a stated condition the ledger or checker could verify, never a frequency** (V&S, the register's second rule): a count the register cannot state a condition for is listed under \"Evidence the register does not propose\", with why. The register never feeds `legal_moves` without a ruling in between. "
        + ("The next run is written beside this one, never over it, so the rulings here stand; what they rule is subtracted from it." if corpus.sourceless else "A second run is written as v0.2 beside this one, never over it, so the rulings here stand."),
        "",
        f"Proposals: {len(res['proposals'])} ({', '.join(f'({k}) {per[k]}' for k in 'abcde')}); evidence not proposed: {len(res['unruled'])}"
        + (f"; ruled before and subtracted: {len(res['subtracted'])}." if corpus.sourceless else "."),
        "",
        "## Scoreboard (proposals)",
        "",
    ]
    body = proposals_md(res)
    if corpus.sourceless:
        body += ["", "## Ruled before (subtracted)", "", "Proposals this run found again that a ruled register already ruled (cad-core-007 ruling 5): the ruling stands, so they are not proposed.", ""] + subtracted_md(res)
    body += ["", "## Evidence the register does not propose", ""] + unruled_md(res)
    body += ["", "## Risk by word class (pattern d)", "", "A step's word class is the pack and word that made it (a step made inside a derived word is its base word's). Undecided is settled or refuted; the share is of every undecided step in the corpus.", ""] + risk_md(res)
    body += ["", "## References by shape (pattern e)", "", "A reference's shape is its words with the names dropped.", ""] + refs_md(res)
    body += ["", ""] + corpus_md(n)
    body += ["", "## What the corpus is too thin to say", ""] + thin_md(corpus, n)
    return "\n".join(head + body) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("command", choices=["collect", "report", "proposals"])
    ap.add_argument("--facts", default=str(ROOT / "conformance" / "1.1.4.facts"))
    ap.add_argument("--corpus", default=str(ROOT / "target" / "register" / "corpus"))
    ap.add_argument("--receipts", default=str(Path.home() / "eop-inbox" / "done"))
    ap.add_argument("--examples", default=str(ROOT / "examples"))
    ap.add_argument("--vs", default=str(next(ROOT.glob("docs/eop/EOP-VS-CAD-DSL-001*.md"), "")))
    ap.add_argument("--tests", default=os.environ.get("CAD_CORPUS") or str(ROOT / "target" / "register" / "tests"))
    ap.add_argument("--out")
    ap.add_argument("--version", default="0.1", choices=sorted(RUNS))
    ap.add_argument("--ruled", nargs="*", help="the ruled registers to subtract (from v0.3: every earlier version in docs/eop)")
    args = ap.parse_args()
    if args.command == "collect":
        collect(args)
        return
    sourceless = float(args.version) >= 0.3
    corpus = Corpus(args.facts, args.corpus, args.receipts, args.examples, args.vs, args.tests, sourceless, args.version)
    ruled = []
    if sourceless:
        earlier = args.ruled if args.ruled is not None else [
            ROOT / "docs" / "eop" / f"EOP-REGISTER-CAD-001_v{v}.md" for v in sorted(RUNS) if float(v) < float(args.version)
        ]
        ruled = read_ruled(earlier)
    text, res, n = report(corpus, ruled)
    if args.command == "report":
        sys.stdout.write(text)
    else:
        Path(args.out).write_text(proposals_file(corpus, res, n, version=args.version))
        print(f"register: {len(res['proposals'])} proposals, {len(res['unruled'])} unruled, {len(res['subtracted'])} ruled before, to {args.out}", file=sys.stderr)


if __name__ == "__main__":
    main()
