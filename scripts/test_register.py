#!/usr/bin/env python3
"""The register's own tests (T4.4 step 4): a fixture corpus of a few
facts, outcomes and forks, written to a scratch directory, in which each of
the five patterns is planted once; the register finds exactly those. A
frequency planted with no stateable condition is reported as evidence
without a rule and not proposed.

    python3 -I scripts/test_register.py
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import register  # noqa: E402

WORDS = {
    "sketch": "xy sketch end-sketch rect circle at origin",
    "feature": "pad pocket through to-depth fillet",
    "reference": "top-of sides-of edges-of vertical horizontal",
    "assembly": "part instance",
}

RECT = "\n  1 mm 1 mm at {w} mm {h} mm rect\nend-sketch\noutline {t} mm pad :as block\n"
BLANK = "xy sketch outline :at 0 mm" + RECT

# label, kind, sketch elements, source, delta, why
PAD = ("block", "pad", ["line"] * 4, "predicted", (8, 12, 6, 6, 1, 0), None)


def record(kind, profile="-", extent="-", placed="-", length=None, across=None, depth=None, hole=None):
    """A step's record as the board writes it (cad-core-004 ruling 5), with
    its ratios across a wall (cad-core-007 ruling 6)."""
    return {
        "kind": kind, "profile": profile, "extent": extent, "placed": placed, "length": length,
        "across_wall": across, "depth_over_thickness": depth, "hole_over_wall": hole,
    }


def design(w, h, t, rest="", steps=(), refs=(), choices=(), forks=(), records=None):
    return {
        "source": BLANK.format(w=w, h=h, t=t) + rest,
        "steps": [PAD, *steps],
        "refs": list(refs),
        "choices": list(choices),
        "forks": list(forks),
        # the first solid's shape, as the kernel's hash in the facts names it
        "shape": f"{w}x{h}x{t}",
        "records": {"block": record("pad", "4 line", placed="plane", length=t), **(records or {})},
    }


SLOT = "block top-of sketch spot :at 0 mm\n  5 mm 5 mm at 4 mm 2 mm rect\nend-sketch\nspot through pocket :as slot\n"
SLOT_STEP = ("slot", "pocket", ["line"] * 4, "settled", (8, 12, 4, 6, 0, 1), "NeedsRehearsal(BooleanWithBase)")
CORNERS = "block sides-of edges-of vertical 3 mm fillet :as corners\n"
CORNERS_STEP = ("corners", "fillet", [], "predicted", (8, 12, 4, 4, 0, 0), None)
CORNER_REF = "block sides-of edges-of vertical"


def flange(w, h, t, big, small, settled=(8, 16, 8, 8, 0, 0)):
    rest = f"flange sides-of edges-of horizontal {big} mm :or {small} mm fillet :as flange-edges\n"
    src = f"xy sketch base :at 0 mm\n  1 mm 1 mm at {w} mm {h} mm rect\nend-sketch\nbase {t} mm pad :as flange\n" + rest
    why = "the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2)"
    return {
        "source": src,
        "shape": f"{w}x{h}x{t}",
        "records": {
            "flange": record("pad", "4 line", placed="plane", length=t),
            "flange-edges": record("fillet", extent="edges sides-of edges-of horizontal", length=small, across=small / t),
        },
        "steps": [
            ("flange", "pad", ["line"] * 4, "predicted", (8, 12, 6, 6, 1, 0), None),
            ("flange-edges", "fillet", [], "settled", settled, "NeedsRehearsal(LocalOperation)"),
        ],
        "refs": [],
        "choices": [
            {
                "choice": "flange-edges",
                "step": "flange-edges",
                "alternatives": [f"{big} mm", f"{small} mm"],
                "chosen": f"{small} mm",
                "refutations": [{"alternative": f"{big} mm", "refuted_by": why}],
            }
        ],
        "forks": [
            {"alternatives": [f"{big} mm"], "verified": False, "refutation": why},
            {"alternatives": [f"{small} mm"], "verified": True, "refutation": None},
        ],
    }


SLOT_RECORD = record("pocket", "4 line", "through", "top-of")
CORNERS_RECORD = record("fillet", extent="edges sides-of edges-of vertical", length=3)

RECESS_XY = "xy sketch r :at 10 mm\n  2 mm 2 mm at 4 mm 4 mm rect\nend-sketch\nr 2 mm to-depth pocket :as recess\n"
RECESS_TOP = "block top-of sketch c :at 0 mm\n  2 mm 2 mm at Ø3 mm circle\nend-sketch\nc 2 mm to-depth pocket :as recess\n"
SAME = (4, 6, 3, 3, 0, 0)


def fixture():
    return {
        # (a): one class, one delta, two families
        "a-plate": design(40, 20, 10, SLOT, [SLOT_STEP], records={"slot": SLOT_RECORD}),
        "b-plate": design(60, 30, 12, SLOT, [SLOT_STEP], records={"slot": SLOT_RECORD}),
        # (c) and (e): a sequence a drawing-office word names, in two designs,
        # its edges Ambiguous in one and Lost in the other
        "c-block": design(50, 50, 20, CORNERS, [CORNERS_STEP], [(CORNER_REF, "Ambiguous")], records={"corners": CORNERS_RECORD}),
        "d-block": design(70, 40, 20, CORNERS, [CORNERS_STEP], [(CORNER_REF, "Lost")], records={"corners": CORNERS_RECORD}),
        # (b) and (d): a fillet across a wall, refuted twice where r ≥ t/2
        "e-flange": flange(80, 60, 8, 5, 3),
        # (its fillet settled otherwise: one class, two deltas, no row)
        "f-flange": flange(90, 50, 6, 4, 2, settled=(10, 18, 9, 9, 0, 0)),
        # a frequency without a rule: one delta, two classes
        "g-plate": design(30, 30, 10, RECESS_XY, [("recess", "pocket", ["line"] * 4, "settled", SAME, "NeedsRehearsal(BooleanWithBase)")],
                          records={"recess": record("pocket", "4 line", "to-depth", "plane", 2)}),
        "h-plate": design(35, 25, 10, RECESS_TOP, [("recess", "pocket", ["circle"], "settled", SAME, "NeedsRehearsal(BooleanWithBase)")],
                          records={"recess": record("pocket", "circle", "to-depth", "top-of", 2, depth=0.2, hole=0.3)}),
    }


RECEIPT = """## ID
cad-fix-001
## Deviations (with reasons)
1. The fillet refuted at 5 mm on the 8 mm flange was played as a fork.
2. Nothing else.
## Open questions
1. Should a refuted fillet be refused at check?
"""


def write(root, designs, outlines=None, sourceless=False, records=True):
    """The corpus as the collector and the conformance runner write it; from
    v0.3 (`sourceless`) read without its sources, each step's record and the
    first solid's shape hash what the register reads instead. `records`
    False writes the outcomes as an older corpus did, without them."""
    root = Path(root)
    for d in ("examples", "corpus", "receipts"):
        (root / d).mkdir(parents=True, exist_ok=True)
    vocab = [{"word": w, "domain": pack} for pack, ws in WORDS.items() for w in ws.split()]
    json.dump({"words": vocab}, open(root / "corpus" / "vocabulary.json", "w"))
    (root / "receipts" / "cad-fix-001.md").write_text(RECEIPT)
    facts = ["# fixture"]
    for name, d in designs.items():
        (root / "examples" / f"{name}.cad").write_text(d["source"])
        now = (0,) * 6
        features, nodes, nr = [], [], []
        for label, kind, elements, source, delta, why in d["steps"]:
            now = tuple(a + b for a, b in zip(now, delta))
            features.append({
                "feature": label,
                "source": source,
                "facts": {"euler": dict(zip(register.EULER, now)), "solids": 1},
                **({"record": d["records"][label]} if records and label in d.get("records", {}) else {}),
            })
            kids = [{"kind": "sketch", "path": f"{label}-sketch", "children": [{"kind": e} for e in elements]}] if elements else []
            nodes.append({"kind": kind, "path": label, "children": kids})
            facts.append(f"{name}\tfeature.{label}\t{source} ({','.join(map(str, now))}) solids 1")
            if why:
                nr.append({"step": label, "why": why})
                facts.append(f"{name}\tneeds-rehearsal.{label}\t{why}")
        refs = [{"reference": r, "state": s} for r, s in d["refs"]]
        build = {
            "status": "built",
            "features": features,
            "liveness": {"needs_rehearsal": nr},
            "references": refs,
            "choices": d["choices"] or None,
            "forks": d["forks"] or None,
            "instances": [],
        }
        json.dump(build, open(root / "corpus" / f"{name}.build.json", "w"))
        outline = (outlines or {}).get(name) or {"outline": {"kind": "design", "path": "", "children": nodes}}
        json.dump(outline, open(root / "corpus" / f"{name}.outline.json", "w"))
        lost = sum(1 for r in refs if r["state"] == "Lost")
        amb = sum(1 for r in refs if r["state"] == "Ambiguous")
        facts.append(f"{name}\tliveness\tresolved 0 ambiguous {amb} lost {lost} pending 0 needs-rehearsal {len(nr)}")
        facts.append(f"{name}\tkernel_budget\t{len(features)}/200 shared 0 repeated 0")
        facts.append(f"{name}\tstatus\tbuilt")
        if d["steps"] and d.get("shape"):
            facts.append(f"{name}\tfcstd.{d['steps'][0][0]}.AddSubShape.brp\t{d['shape']}")
    (root / "facts").write_text("\n".join(facts) + "\n")
    return register.Corpus(root / "facts", root / "corpus", root / "receipts", root / "examples", sourceless=sourceless)


class Register(unittest.TestCase):
    def corpus(self, designs, outlines=None, sourceless=False, records=False):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        return write(tmp.name, designs, outlines, sourceless, records)

    def test_each_pattern_planted_once_is_found_and_nothing_else_is_proposed(self):
        res = register.run(self.corpus(fixture()))
        got = [(p.id, p.lands) for p in res["proposals"]]
        self.assertEqual(
            got,
            [
                ("REG-A1", "Appendix B"),
                ("REG-B1", "check rule (a C-code)"),
                ("REG-C1", "pack word (shop library)"),
                ("REG-D1", "budget (rehearsal) and `legal_moves` ordering"),
                ("REG-E1", "provenance"),
            ],
            "\n".join(f"{p.id} {p.proposal}" for p in res["proposals"]),
        )
        a, b, c, d, e = res["proposals"]
        # (a) the class's condition, stated from its attributes
        self.assertIn("(+8,+12,+4,+6,0,+1)", a.proposal)
        self.assertIn("through to the far side, sketched on the top of the solid", a.condition)
        self.assertIn("2 families", a.evidence)
        self.assertEqual(a.support, ["a-plate feature.slot", "b-plate feature.slot"])
        # (b) both refutations meet r ≥ t/2, both survivors do not
        self.assertIn("r ≥ t/2", b.condition)
        self.assertIn("2 refutations", b.evidence)
        self.assertIn("e-flange choice.flange-edges 5 mm refuted (r 5, t 8)", b.evidence)
        self.assertIn("f-flange choice.flange-edges 2 mm built (r 2, t 6)", b.evidence)
        self.assertIn("cad-fix-001 dev 1", b.support)
        # (c) the word, its signature legal under rule 11, read aloud
        self.assertIn("`round-corners ( solid r -- solid )`", c.proposal)
        self.assertIn("2 uses in 2 designs (c-block, d-block)", c.evidence)
        self.assertIn("becomes `<solid> 3 mm round-corners :as corners`", c.condition)
        # (d) the classes at risk, by stated thresholds
        self.assertIn("feature/fillet 100% of 4", d.condition)
        self.assertIn("feature/pocket 100% of 4", d.condition)
        self.assertNotIn("feature/pad", d.condition)
        # (e) a reference shape Ambiguous or Lost in two designs
        self.assertIn("`sides-of edges-of vertical`", e.proposal)
        self.assertEqual(e.support, ["c-block", "d-block"])

    def test_a_frequency_with_no_stateable_condition_is_evidence_without_a_rule(self):
        res = register.run(self.corpus(fixture()))
        planted = [u for u in res["unruled"] if u.pattern == "a" and "(+4,+6,+3,+3,0,0) 2 times in 2 classes" in u.what]
        self.assertEqual(len(planted), 1, [u.what for u in res["unruled"]])
        self.assertIn("evidence without a rule", planted[0].why)
        self.assertFalse(any("(+4,+6,+3,+3,0,0)" in p.proposal for p in res["proposals"]))
        # each of its classes alone is one design: too thin, not proposed
        thin = [u for u in res["unruled"] if u.pattern == "a" and u.why.startswith("too thin: one design")]
        self.assertEqual(sorted(u.support[0] for u in thin), ["g-plate feature.recess", "h-plate feature.recess"])
        # a sequence in two designs that no drawing-office action names
        unnamed = [u for u in res["unruled"] if u.pattern == "c" and u.what.startswith("`sketch at rect end-sketch | through pocket`")]
        self.assertEqual(len(unnamed), 1)
        self.assertIn("evidence without a word", unnamed[0].why)

    def test_one_class_settled_with_two_deltas_is_missing_a_condition(self):
        res = register.run(self.corpus(fixture()))
        two = [u for u in res["unruled"] if u.pattern == "a" and u.what.startswith("fillet")]
        self.assertEqual(len(two), 1)
        self.assertIn("more than one delta", two[0].why)

    def test_a_refutation_that_has_not_recurred_is_stated_and_not_proposed(self):
        designs = fixture()
        del designs["f-flange"]
        res = register.run(self.corpus(designs))
        self.assertFalse(any(p.pattern == "b" for p in res["proposals"]))
        one = [u for u in res["unruled"] if u.pattern == "b"]
        self.assertEqual(len(one), 1)
        self.assertIn("one refutation: the condition is stated", one[0].why)

    def test_a_condition_the_survivors_also_meet_is_contradicted(self):
        designs = fixture()
        # 5 mm and 4.5 mm on an 8 mm wall: the survivor meets r ≥ t/2 too
        designs["e-flange"] = flange(80, 60, 8, 5, 4.5)
        res = register.run(self.corpus(designs))
        self.assertFalse(any(p.pattern == "b" for p in res["proposals"]))
        self.assertTrue(any(u.pattern == "b" and u.why.startswith("contradicted") for u in res["unruled"]))

    def test_a_tree_the_outline_refuses_is_a_naming_proposal(self):
        designs = fixture()
        designs["i-assembly"] = {
            "source": 'part "c-block.cad" :as block\nblock instance :as block-1\n',
            "steps": [],
            "refs": [],
            "choices": [],
            "forks": [],
        }
        refused = {"refused": "the outline is refused: two nodes answer to `block-1.block`: a part and a pad"}
        res = register.run(self.corpus(designs, {"i-assembly": refused}))
        naming = [p for p in res["proposals"] if p.pattern == "e" and "block-1.block" in p.proposal]
        self.assertEqual(len(naming), 1)
        self.assertIn("one name is one node within a scope", naming[0].condition)

    def test_the_corpus_numbers_count_what_was_planted(self):
        corpus = self.corpus(fixture())
        n = register.numbers(corpus)
        self.assertEqual((n["builds"], n["steps"], n["settled"], n["refutations"]), (8, 16, 6, 2))
        self.assertEqual(n["references"], {"Ambiguous": 1, "Lost": 1})
        self.assertEqual(n["words"]["pad"], 8)
        self.assertEqual(n["disagree"], [])
        text = register.proposals_file(corpus, register.run(corpus), n, commit="fixture")
        self.assertIn("| REG-A1 | (a) |", text)
        self.assertIn("**Nothing here is applied.**", text)
        self.assertTrue(all(line.endswith("| |") for line in text.splitlines() if line.startswith("| REG-")))

    # ------------------------------------------------ v0.3 (cad-core-008)

    def sourceless(self, designs=None, outlines=None):
        """The fixture read as v0.3 reads it: its records, never its source,
        which is removed before the register runs."""
        corpus = self.corpus(designs or fixture(), outlines, sourceless=True, records=True)
        return corpus

    def test_v0_3_reads_the_records_and_parses_no_source(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        write(tmp.name, fixture(), sourceless=True)
        # the sources gone, the corpus reads the same: nothing was parsed
        for f in (Path(tmp.name) / "examples").glob("*.cad"):
            f.write_text("this is not a design ( and would not tokenise")
        root = Path(tmp.name)
        corpus = register.Corpus(root / "facts", root / "corpus", root / "receipts", root / "examples", sourceless=True)
        self.assertEqual(corpus.sources, {})
        res = register.run(corpus)
        got = [(p.id, p.lands) for p in res["proposals"]]
        self.assertEqual(
            got,
            [
                ("REG-A1", "Appendix B"),
                ("REG-B1", "check rule (a C-code)"),
                ("REG-D1", "budget (rehearsal) and `legal_moves` ordering"),
                ("REG-E1", "provenance"),
            ],
            "\n".join(f"{p.id} {p.proposal}" for p in res["proposals"]),
        )
        a, b, d, _ = res["proposals"]
        # (a) the class from the records, the family from the kernel's shape
        self.assertIn("(+8,+12,+4,+6,0,+1)", a.proposal)
        self.assertIn("2 families", a.evidence)
        # (b) the wall read from the record's ratio, r/t, not the pad's line
        self.assertIn("r/t ≥ 0.5", b.condition)
        self.assertIn("e-flange choice.flange-edges 5 mm refuted (r 5, t 8)", b.evidence)
        self.assertIn("f-flange choice.flange-edges 2 mm built (r 2, t 6)", b.evidence)
        # (d) a word class is the record's word
        self.assertIn("feature/fillet 100% of 4", d.condition)
        # (c) is the source's text: not run, and said
        self.assertTrue(any(u.pattern == "c" and u.what.startswith("not run") for u in res["unruled"]))
        n = register.numbers(corpus)
        self.assertEqual((n["steps"], n["settled"], n["refutations"]), (16, 6, 2))
        self.assertEqual(n["words"]["pad"], 8)

    def test_a_blind_pocket_through_its_wall_is_read_from_the_depth_ratio(self):
        def pocket(name, t, depth, chosen):
            d = design(40, 30 + t, t, records={"recess": register_record("pocket", "circle", "to-depth", "top-of", chosen, depth=chosen / t)})
            d["steps"] = [*d["steps"], ("recess", "pocket", ["circle"], "settled", SAME, "NeedsRehearsal(BooleanWithBase)")]
            d["choices"] = [{"choice": "recess", "step": "recess", "alternatives": [f"{depth} mm", f"{chosen} mm"], "chosen": f"{chosen} mm",
                             "refutations": [{"alternative": f"{depth} mm", "refuted_by": "not blind"}]}]
            return d

        register_record = record
        res = register.run(self.sourceless({"p": pocket("p", 10, 12, 4), "q": pocket("q", 8, 8, 3)}))
        b = [p for p in res["proposals"] if p.pattern == "b"]
        self.assertEqual(len(b), 1, [u.what for u in res["unruled"]])
        self.assertIn("d/t ≥ 1", b[0].condition)
        self.assertIn("p choice.recess 12 mm refuted (d 12, t 10)", b[0].evidence)
        self.assertIn("q choice.recess 3 mm built (d 3, t 8)", b[0].evidence)

    def ruled_file(self, rows):
        """A ruled register: its scoreboard rows (id, pattern, proposal,
        ruling) in the proposals file's columns."""
        path = self.root / "EOP-REGISTER-CAD-001_v0.1.md"
        lines = ["| Id | Pattern | Proposal | Condition | Evidence | Would change | Supported by | Ruling |", "| --- | --- | --- | --- | --- | --- | --- | --- |"]
        lines += [f"| {i} | ({pat}) | {register.cell(prop)} | c | e | l | s | {ruling} |" for i, pat, prop, ruling in rows]
        path.write_text("\n".join(lines) + "\n")
        return path

    def test_a_ruled_proposal_is_subtracted_never_proposed_again(self):
        corpus = self.sourceless()
        found = {p.pattern: p for p in register.run(corpus)["proposals"]}
        # v0.1 ruled the slot's row (its counts then other than now) and the
        # budget split (its shares then other than now); an unruled row stands
        ruled = register.read_ruled([self.ruled_file([
            ("REG-A1", "a", found["a"].proposal.replace("(+8,+12,+4,+6,0,+1)", "(+9,+9,+9,+9,0,0)"), "**Accepted.** row added"),
            ("REG-D1", "d", "rehearsal budget split by word class, in proportion to each class's undecided steps (this corpus: x 1%); `legal_moves` …", "not adopted"),
            ("REG-B9", "b", "check rule: something else", ""),
        ])])
        self.assertEqual([r["id"] for r in ruled], ["REG-A1", "REG-D1"])
        res = register.run(corpus, ruled)
        self.assertEqual([(p.id, p.pattern) for p in res["proposals"]], [("REG-B1", "b"), ("REG-E1", "e")])
        self.assertEqual(
            [(p.pattern, [r["id"] for r in before]) for p, before in res["subtracted"]],
            [("a", ["REG-A1"]), ("d", ["REG-D1"])],
        )
        n = register.numbers(corpus)
        text = register.proposals_file(corpus, res, n, commit="fixture", version="0.3")
        self.assertIn("## Ruled before (subtracted)", text)
        self.assertIn("| v0.1 REG-A1 | **Accepted.** row added |", text)
        self.assertNotIn("| REG-A1 |", text)
        self.assertIn("parses no source", text)

    def written_re_proposes_nothing_ruled(self, version, before, least):
        """The register's own file (docs/eop, written by `proposals
        --version`): a proposal there that a ruled register already ruled is
        a defect in the register (cad-core-007 ruling 5)."""
        eop = register.ROOT / "docs" / "eop"
        mine = eop / f"EOP-REGISTER-CAD-001_v{version}.md"
        if not mine.exists():
            self.skipTest(f"v{version} not written yet")
        ruled = {r["ident"]: r for r in register.read_ruled([eop / f"EOP-REGISTER-CAD-001_v{v}.md" for v in before])}
        self.assertGreaterEqual(len(ruled), least)
        again = []
        for line in mine.read_text().splitlines():
            if line.startswith("| REG-"):
                c = register.cells(line)
                if register.ident(c[1].strip("()"), c[2]) in ruled:
                    again.append(f"{c[0]}: {c[2]}")
        self.assertEqual(again, [])

    def test_the_written_v0_3_re_proposes_nothing_v0_1_or_v0_2_ruled(self):
        self.written_re_proposes_nothing_ruled("0.3", ["0.1", "0.2"], 10)

    # ------------------------------------------------ v0.4 (cad-core-009)

    def test_the_written_v0_4_re_proposes_nothing_v0_1_to_v0_3_ruled(self):
        self.written_re_proposes_nothing_ruled("0.4", ["0.1", "0.2", "0.3"], 20)

    def six(self):
        """v0.3's six through-circle rows (REG-A1, A4–A8), each two designs
        of its own family: a circle pocketed through, settled
        (+2,+3,+1,+3,0,+1), sketched on a plane or on a face, into a pad, a
        fillet or a boss."""
        before = {
            "pad": None,
            "fillet": ("round", "fillet", [], "predicted", (16, 24, 10, 10, 0, 0), None,
                       record("fillet", extent="edges sides-of edges-of vertical", length=3)),
            "boss": ("spigot", "pad", ["circle"], "predicted", (2, 3, 2, 3, 0, 0), None,
                     record("pad", "circle", placed="front-of", length=5)),
        }
        classes = [("plane", "pad"), ("back-of", "fillet"), ("back-of", "boss"),
                   ("bottom-of", "boss"), ("left-of", "fillet"), ("right-of", "fillet")]
        designs = {}
        for k, (placed, onto) in enumerate(classes):
            for j in range(2):
                steps, records = [], {}
                if before[onto]:
                    *step, rec = before[onto]
                    steps.append(tuple(step))
                    records[step[0]] = rec
                steps.append(("bore", "pocket", ["circle"], "settled", (2, 3, 1, 3, 0, 1), "NeedsRehearsal(BooleanWithBase)"))
                records["bore"] = record("pocket", "circle", "through", placed, hole=0.2)
                designs[f"t{k}-{j}"] = design(40 + 10 * k, 30 + 5 * j, 10 + j, steps=steps, records=records)
        return designs

    def test_v0_4_merges_proposals_equal_up_to_the_face_into_one(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = self.root = Path(tmp.name)
        write(tmp.name, self.six(), sourceless=True)
        read = lambda v: register.Corpus(root / "facts", root / "corpus", root / "receipts", root / "examples", sourceless=True, version=v)
        # v0.3 as it was: six rows
        v3 = [p for p in register.run(read("0.3"))["proposals"] if p.pattern == "a"]
        self.assertEqual(len(v3), 6, "\n".join(p.proposal for p in v3))
        # v0.4: one row, its faces and what it went into stated, no condition
        res = register.run(read("0.4"))
        a = [p for p in res["proposals"] if p.pattern == "a"]
        self.assertEqual(len(a), 1, "\n".join(p.proposal for p in a))
        m = a[0]
        self.assertEqual(m.proposal, "Appendix B row: pocket through of circle on a plane face → (+2,+3,+1,+3,0,+1), promoted from `NeedsRehearsal(BooleanWithBase)` to predicted")
        for part in ("sketched on a plane face (", "back-of", "bottom-of", "left-of", "the solid's right face", "a datum plane",
                     "into any of: fillet edges sides-of edges-of vertical; pad of 4 line; pad of circle", "merged from 6 proposals"):
            self.assertIn(part, m.condition)
        self.assertIn("12 steps settled (+2,+3,+1,+3,0,+1), 12 designs", m.evidence)
        self.assertEqual(len(m.members), 6)
        # the six ruled (v0.3's Ruling column): the merged row is subtracted
        ruled = register.read_ruled([self.ruled_file([(f"REG-A{i}", "a", p.proposal, "accepted as one row") for i, p in enumerate(v3, 1)])])
        res = register.run(read("0.4"), ruled)
        self.assertFalse(any(p.pattern == "a" for p in res["proposals"]))
        self.assertEqual([(p.pattern, len(before)) for p, before in res["subtracted"] if p.pattern == "a"], [("a", 6)])
        # five of the six ruled: the sixth is not, so the row stands
        ruled = register.read_ruled([self.ruled_file([(f"REG-A{i}", "a", p.proposal, "accepted") for i, p in enumerate(v3[:5], 1)])])
        self.assertEqual(len([p for p in register.run(read("0.4"), ruled)["proposals"] if p.pattern == "a"]), 1)

    def outlined(self):
        """Two designs whose outlines hold a circle drilled through at the
        design's level, and a counterbore inside a derived word in one and
        written out in the other two; their sources are not designs."""
        def node(path, kind, elements=(), collapsed=False, children=()):
            kids = [{"kind": "sketch", "path": f"{path}-sk", "children": [{"kind": e} for e in elements]}] if elements else []
            n = {"kind": kind, "path": path, "children": kids + list(children)}
            if collapsed:
                n["collapsed"] = True
            return n

        designs, outlines = {}, {}
        for name, word in (("u-plate", True), ("v-plate", False), ("w-plate", False)):
            steps = [("hole", "pocket", ["circle"], "predicted", (2, 3, 1, 3, 0, 1), None),
                     ("recess", "pocket", ["circle"], "predicted", (2, 3, 2, 3, 0, 0), None),
                     ("shank", "pocket", ["circle"], "predicted", (2, 3, 1, 3, 0, 1), None)]
            records = {"hole": record("pocket", "circle", "through", "top-of"),
                       "recess": record("pocket", "circle", "to-depth", "top-of", 2),
                       "shank": record("pocket", "circle", "through", "floor-of")}
            designs[name] = design(50, 40, 10, steps=steps, records=records)
            pair = [node("recess", "pocket", ["circle"]), node("shank", "pocket", ["circle"])]
            kids = [node("block", "pad", ["line"] * 4), node("hole", "pocket", ["circle"])]
            kids += [node("cb", "counterbore", collapsed=True, children=pair)] if word else pair
            outlines[name] = {"outline": {"kind": "design", "path": "", "children": kids}}
        return designs, outlines

    def test_v0_4_runs_pattern_c_from_the_outline_and_parses_no_source(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = self.root = Path(tmp.name)
        designs, outlines = self.outlined()
        write(tmp.name, designs, outlines, sourceless=True)
        for f in (root / "examples").glob("*.cad"):
            f.write_text("this is not a design ( and would not tokenise")
        read = lambda: register.Corpus(root / "facts", root / "corpus", root / "receipts", root / "examples", sourceless=True, version="0.4")
        corpus = read()
        self.assertEqual(corpus.sources, {})
        res = register.run(corpus)
        c = {p.proposal.split("`")[1].split()[0]: p for p in res["proposals"] if p.pattern == "c"}
        # the block, the circle drilled through and the one bored blind:
        # words the shop names, each in two designs or more
        self.assertEqual(sorted(c), ["blind-bore", "drill-through", "stock"], [u.what for u in res["unruled"] if u.pattern == "c"])
        c = [c["drill-through"]]
        self.assertIn("`drill-through ( faces point2… :dia d -- solid )`", c[0].proposal)
        self.assertIn("`pocket through of circle`", c[0].condition)
        self.assertIn("no source", c[0].condition)
        self.assertIn("in 3 designs (u-plate, v-plate, w-plate)", c[0].evidence)
        # the counterbore written out is the derived word's body
        cb = [u for u in res["unruled"] if u.pattern == "c" and u.what.startswith("`pocket to-depth of circle | pocket through of circle`")]
        self.assertEqual(len(cb), 1, [u.what for u in res["unruled"]])
        self.assertIn("already a word: `counterbore` expands to it", cb[0].why)
        self.assertFalse(any(u.pattern == "c" and u.what.startswith("not run") for u in res["unruled"]))
        # ruled before (v0.2's REG-C2, a library word): subtracted
        ruled = register.read_ruled([self.ruled_file([("REG-C2", "c", c[0].proposal, "library word, not base")])])
        res = register.run(read(), ruled)
        self.assertEqual(sorted(p.proposal.split("`")[1].split()[0] for p in res["proposals"] if p.pattern == "c"), ["blind-bore", "stock"])
        self.assertEqual([(p.pattern, [r["id"] for r in b]) for p, b in res["subtracted"]], [("c", ["REG-C2"])])

    def test_an_assemblys_parts_steps_are_read_from_their_records(self):
        """cad-core-009 ruling 1: a part built inside an assembly carries
        its steps' records in the build answer, so its units are classed
        like a design's own; without them they stay `?`."""
        rec = lambda kind, extent, profile: {"kind": kind, "extent": extent, "profile": profile, "placed": "-"}
        node = lambda label, kind, path, children=(), **kw: {"kind": kind, "name": label, "path": path, "children": list(children), **kw}
        # an instance of a sub-assembly holding an instance of a part, and a
        # second instance of the sub-assembly the outline marks the same
        outline = {"outline": node("lathe", "design", "", [
            node("head-1", "instance", "head-1", [
                node("head", "part", "head-1.head", [
                    node("box-1", "instance", "head-1.box-1", [
                        node("box", "part", "head-1.box-1.box", [
                            node("block", "pad", "head-1.box-1.block"),
                            node("bore", "drill-through", "head-1.box-1.bore", [node("hole", "pocket", "head-1.box-1.bore.hole")], collapsed=True),
                        ]),
                    ]),
                ]),
            ]),
            node("head-2", "instance", "head-2", [node("head", "part", "head-2.head", same="head-1.head")]),
        ])}
        build = {"features": [], "part_features": [
            {"part": "head.box", "feature": "block", "record": rec("pad", "-", "4 line")},
            {"part": "head.box", "feature": "bore.hole", "record": rec("pocket", "through", "circle")},
        ]}
        got = register.part_records(outline, build)
        self.assertEqual(sorted(got), ["head-1.box-1.block", "head-1.box-1.bore.hole"])
        self.assertEqual(got["head-1.box-1.bore.hole"]["extent"], "through")
        levels, _ = register.outline_levels(outline, got)
        self.assertEqual([[t for _, t, _ in seq] for _, seq in levels], [["pocket through of circle"], ["pad of 4 line"]])
        # without the records: the units the register cannot class
        levels, _ = register.outline_levels(outline, {})
        self.assertTrue(all("?" in t.split() for _, seq in levels for _, t, _ in seq), levels)


if __name__ == "__main__":
    unittest.main()
