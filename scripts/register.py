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
                                           corpus numbers (markdown)

Python, not a cad-engine example: it reads records (the conformance facts,
the outcomes' JSON, the receipts, the sources), never the board. The
outcomes come from `target/release/cad-mcp`, the server the designer uses,
so the register reads what Sage reads.

Inputs, all overridable:
  --facts     conformance/1.1.4.facts
  --corpus    target/register/corpus      (<example>.build.json, .outline.json,
                                            vocabulary.json)
  --receipts  ~/eop-inbox/done            (cad-*.md)
  --examples  examples                    (*.cad)
"""

import argparse
import hashlib
import json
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
        self.p = subprocess.Popen(
            [str(binary)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            cwd=ROOT,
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


def build_steps(name, build, outline, src):
    """The steps of one build, in history order."""
    idx = outline_index(outline)
    why = {r["step"]: r["why"] for r in build.get("liveness", {}).get("needs_rehearsal", [])}
    steps, prev = [], None
    for f in build.get("features", []):
        label = f["feature"]
        node = idx.get(label)
        kind = node.get("kind") if node else "?"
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
                profile=profile_of(node, idx),
                extent=extent_of(st),
                placed=placement(src, chain) if st else "?",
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


class Corpus:
    def __init__(self, facts, corpus, receipts, examples, vs=None):
        self.observed = read_observed(vs)
        self.facts = read_facts(facts)
        self.receipts = read_receipts(receipts)
        cdir = Path(corpus)
        vocab = json.load(open(cdir / "vocabulary.json"))["words"]
        self.packs = {w["word"]: w["domain"] for w in vocab}
        base = set(self.packs)
        texts = {p.stem: p.read_text() for p in sorted(Path(examples).glob("*.cad"))}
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
            self.steps += build_steps(name, b, self.outlines[name], self.sources.get(name))
        self.refutations = []
        for name, b in self.builds.items():
            for c in b.get("choices") or []:
                for r in c.get("refutations", []):
                    self.refutations.append(
                        {"example": name, "step": c.get("step") or c.get("choice"), "choice": c,
                         "alternative": r["alternative"], "why": r["refuted_by"]}
                    )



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
    return {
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
    }


def cell(x):
    return str(x).replace("|", "\\|").replace("\n", " ")


def corpus_md(n):
    out = ["## The corpus", ""]
    out.append(f"- **Builds:** {n['builds']} examples ({', '.join(f'{v} {k}' for k, v in sorted(n['status'].items()))}), {n['instances']} part instances built inside assemblies, {n['forks']} rehearsal forks played; {n['kernel_calls'][0]} kernel calls in all, the most against its budget {n['kernel_calls'][1]}")
    out.append(f"- **Steps:** {n['steps']} ({n['predicted']} predicted, {n['settled']} settled by the kernel); NeedsRehearsal in the facts (assemblies' parts included): " + ", ".join(f"{k} {v}" for k, v in sorted(n["needs_rehearsal"].items())))
    out.append(f"- **Refutations:** {n['refutations']}")
    out.append("- **References by standing** (the outcomes' reference list): " + ", ".join(f"{k} {v}" for k, v in sorted(n["references"].items())) + "; the liveness ledger summed over the facts: " + ", ".join(f"{k} {v}" for k, v in n["liveness"].items()))
    out.append(f"- **Receipts:** {n['receipts']}, with {n['deviations']} deviations and {n['questions']} open questions read as text")
    out.append(f"- **Words used** ({len(n['words'])} of the {n['vocabulary']} base words, {sum(n['words'].values())} uses; {len(n['derived'])} derived words, {sum(n['derived'].values())} uses): " + ", ".join(f"`{w}` {c}" for w, c in n["words"].most_common()) + "; derived: " + ", ".join(f"`{w}` {c}" for w, c in n["derived"].most_common()))
    out.append("- **Base words no example uses:** " + ", ".join(f"`{w}`" for w in n["unused"]))
    if n["disagree"]:
        out.append("- **Facts and outcomes disagree:** " + "; ".join(n["disagree"]))
    else:
        out.append("- The facts and the outcomes agree on every step's source (predicted or settled).")
    return out


def report(corpus):
    return "\n".join(corpus_md(numbers(corpus))) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("command", choices=["collect", "report"])
    ap.add_argument("--facts", default=str(ROOT / "conformance" / "1.1.4.facts"))
    ap.add_argument("--corpus", default=str(ROOT / "target" / "register" / "corpus"))
    ap.add_argument("--receipts", default=str(Path.home() / "eop-inbox" / "done"))
    ap.add_argument("--examples", default=str(ROOT / "examples"))
    ap.add_argument("--vs", default=str(next(ROOT.glob("docs/eop/EOP-VS-CAD-DSL-001*.md"), "")))
    args = ap.parse_args()
    if args.command == "collect":
        collect(args)
        return
    corpus = Corpus(args.facts, args.corpus, args.receipts, args.examples, args.vs)
    sys.stdout.write(report(corpus))


if __name__ == "__main__":
    main()
