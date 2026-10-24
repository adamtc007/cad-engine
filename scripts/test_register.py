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

    def test_the_written_v0_3_re_proposes_nothing_v0_1_or_v0_2_ruled(self):
        """The register's own file (docs/eop, written by `proposals --version
        0.3`): a proposal there that a ruled register already ruled is a
        defect in the register (cad-core-007 ruling 5)."""
        eop = register.ROOT / "docs" / "eop"
        v3 = eop / "EOP-REGISTER-CAD-001_v0.3.md"
        if not v3.exists():
            self.skipTest("v0.3 not written yet")
        ruled = {r["ident"]: r for r in register.read_ruled([eop / "EOP-REGISTER-CAD-001_v0.1.md", eop / "EOP-REGISTER-CAD-001_v0.2.md"])}
        self.assertGreaterEqual(len(ruled), 10)
        again = []
        for line in v3.read_text().splitlines():
            if line.startswith("| REG-"):
                c = register.cells(line)
                if register.ident(c[1].strip("()"), c[2]) in ruled:
                    again.append(f"{c[0]}: {c[2]}")
        self.assertEqual(again, [])


if __name__ == "__main__":
    unittest.main()
