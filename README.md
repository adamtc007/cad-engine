# cad-engine

> decouple the CAD engine from the designer / draughtsman — the CAD engine becomes a commodity, like AI code-language
> targets are: Rust or Java, pick the best one.

> the DSL is a language; the AI's intent divination is the magic; the DAG / SemOS DSL is a framework for designing
> domain-specific games — this one happens to be draughting with CAD.

> it allows an LLM to bring all its skills and training to bear, in a constrained context, to plan the moves and
> submit them to be validated, then executed — AI does real work, not just research.

> A draughtsman understands — grasps — the designer's assembly and the parts within it; then and only then does the
> drawing start. That is the value AI brings here, over running chains of functions.

— Adam Cearns, 2026-10-26 ([Vision & Scope](docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md#intent): Intent and Vision)

> "cad-engine can be used to draught this machine tool" — the Fabricated Precision Toolroom Lathe ([Vision & Scope](docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md#intent): Intent and Vision, 2026-10-26)

[![The Fabricated Precision Toolroom Lathe's general arrangement, TL-GA-001 sheet 1 of 2, revision B, in Huron mode: three views at 1:10 on an A3 sheet, the instances ballooned, datum marks and a ground-face mark, an options table of the six configurations' tool centre points, the stiffness note](examples/toolroom-lathe/sheets/ga-made-huron.svg)](examples/toolroom-lathe/sheets/ga-made-huron.pdf)

## What this is

<!-- draft --> A part, an assembly and its drawings are a source file in git, written in a checked language of 79 words for
mechanical design. <!-- draft --> A Rust runtime checks the source and predicts what each step makes before FreeCAD runs, then
builds it headless and holds every fact FreeCAD reports against the prediction.

<!-- draft --> **The proving case is a centre lathe** ([`examples/lathe.cad`](examples/lathe.cad), [the demo](demos/lathe/README.md)):
from source to a sheet set of eleven drawings, dimensioned and ballooned, with the bill nested by sub-assembly and a
mobility report that names the machine's freedoms (the spindle driven by the belt, the carriage by the leadscrew) and
nothing else. <!-- draft --> The sheet below is drawn by `cad-mcp render examples/lathe.cad --sheet drawing --out demos/lathe/ga.svg`
from the same build, and its second sheet, the bill, as [`ga-bill.svg`](demos/lathe/ga-bill.svg); the
sub-assemblies' sheets are drawn into the release's `demos/lathe/sheets/` by `scripts/release.sh`.

[![The lathe's general arrangement: three views at 1:5 on an A3 sheet, a balloon on each of seven instances; the bill is its second sheet](demos/lathe/ga.svg)](demos/lathe/ga.pdf)

<!-- draft --> **What it cannot do yet is listed, not hidden:** every capability with no word is a row of the
[explicit gaps table](docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md#explicit-gaps-law-8) (Law 8),
with what the language does today and where the row is carried. <!-- draft --> Gears, surface finish, GD&T and mass are among them.

<!-- draft --> **How it is built:** one intent document, a dispatch per tranche, one agent session per item behind a tiered gate,
and a receipt the owner rules on before the next prompt. <!-- draft --> [Here is a real receipt](receipts/inbox/cad-core-019.md),
and [the rulings on it](docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md#rulings-on-cad-core-019-2026-10-26). <!-- draft --> The method is set
out in the V&S, [How this is built](docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md#how-this-is-built-the-spec-drives-the-implementation).

---

## Install

You need a Mac (arm64; macOS is what this is tested on), [FreeCAD 1.1.4](https://www.freecad.org) in `/Applications`
(or `FREECADCMD` naming its `freecadcmd`), and [Zed](https://zed.dev).

**From a release.** Unpack the tarball. It holds the `cad-mcp` binary, `examples/`, `demos/`, `substrate/` and the
conformance report. In Zed's `settings.json`:

```json
"context_servers": {
  "cad-mcp": {
    "command": "/path/to/cad-engine-0.2.0-macos-arm64/cad-mcp",
    "args": []
  }
}
```

The pinned FreeCAD schema and the engine's own FreeCAD settings are compiled into the binary (`substrate/` holds the
same files, for reading). Every FreeCAD process runs on those settings, never on yours. To check the install, run a
demo from the unpacked directory: `./cad-mcp demo plate` (or `all`).

**From source.** Rust 1.95 or later:

```
git clone https://github.com/adamtc007/cad-engine && cd cad-engine
cargo build --release -p cad-mcp
```

Then use the `context_servers` entry in [`docs/zed-context-server.md`](docs/zed-context-server.md). <!-- draft --> The tests write
what they build (documents, sheets, scripts) under each crate's own `target/`, `crates/cad-engine/target/engine-out/`
and `crates/cad-freecad/target/fc-out/`, not under the workspace's `target/`: a test's paths are relative to its crate. That page also
describes the ten tools the server offers: `vocabulary`, `outline`, `check`, `build`, `interfaces`, `legal_moves`,
`bom`, `queries`, `export` and `render`.

## The plate in five minutes

<!-- GIF: Zed beside the FreeCAD GUI, the plate written, checked, built and opened (the owner records it) -->

1. Open the repository (or the unpacked release) in Zed, and open the agent panel.
2. Say: *"Write me a plate 40 by 20 by 10 with a Ø10 hole through it, 12 in from the left and on the centre line.
   Check it, build it, and show me the outline."*
3. Sage asks the server for the `vocabulary`, writes nine lines of source, checks them (clean, both sketches at 0
   degrees of freedom), and builds them: `built`. FreeCAD agreed with the board's prediction on both features.
4. Open the `Part.FCStd` the build wrote in FreeCAD. It is an ordinary PartDesign body (a sketch, a pad and a
   pocket), and you can go on by hand from there.

The [plate demo](demos/plate/README.md) has the source and the facts.

## How it works, on one screen

```
  .cad source ──read──▶ lexicon ──check──▶ board ──lower──▶ document model ──emit──▶ Python ──▶ freecadcmd
  (git, Zed)            (words,           (predicts)       (FreeCAD's      (dumb       │
                         signatures)          ▲             objects)         transport) │
                                              └────────────── facts ◀──── RESULT lines ◀┘
```

- **The lexicon** is domain vocabulary for mechanical design: `sketch`, `pad`, `pocket`, `fillet`, `expose`,
  `mate`, `views`, `dimension`, … Each word has a signature, a gloss and an example, and the reader refuses a
  definition without them. Words compose: a shop's own `blind-bore` or `drill-through` is built from base words in
  the source, not coded by hand (see `examples/shop.cad`).
- **The runtime is a stack machine.** Words take typed values off a stack, `( sketch length -- solid )`, and leave
  typed values on it. Named operands (`:depth 30 mm`) are used where there are more than two inputs of different
  kinds. There are no context words and no mode flags. Literals carry units.
- **The board** (`cad-board`) is the only memory. It holds the design as typed nodes in layers (quantities,
  geometry, topology, datums, sketches, features, bodies, interfaces, assemblies, drawings), with an intent tier
  (what was declared) and a realised tier (what the kernel computed). The two are bridged by references that are
  `Resolved`, `Ambiguous`, `Lost` or `Pending`, never silently re-bound.
- **Prediction, then facts.** Before FreeCAD runs, the board predicts each feature's topology (its Euler counts), a
  sketch's degrees of freedom, an assembly's mobility, and a dimension's value. FreeCAD's report is held against each
  prediction. Where the board cannot predict, it says so beforehand (`NeedsRehearsal`), and the kernel's answer is
  taken as a fact. A step the board got wrong is a refusal that names the step, not a quiet acceptance.
- **FreeCAD is the substrate.** The lowering produces FreeCAD's own document model (`PartDesign::Pad`,
  `TechDraw::DrawViewDimension`, App links). The emitter writes it as Python that only creates objects and sets
  properties: one object or one property per line, with no logic in the half that builds. Only `cad-freecad` names
  FreeCAD. A FreeCAD version change moves the mappings, never the words. Here is the start of the plate's script:

```python
# Written by cad-engine from a .cad design: do not edit; edit the design and build again.
# The script decides nothing (Law 3): every name, number and choice in it was fixed before it was written.
import FreeCAD as App, Part, Sketcher, Import
…
f = body.newObject('PartDesign::Pad', 'pad')
f.Profile = sk[0]
f.Length = 10.0
```

- **Incomplete is a valid state.** A `?` for a value not yet given, and a `tbd` part with an envelope and the
  interfaces it will offer, both check. A build of what is determined comes back `partial`, and every hole is a
  query.

## The demos

Six canned, tested designs are in [`demos/`](demos/README.md). Each has a README with what to say to Sage, what to
expect, what to look at, and the facts the build reports. `demos/run.sh <name>` (in the source tree) or
`cad-mcp demo <name>` (from a release) builds one headless and compares its facts with the conformance baseline.

| Demo | Shows |
| --- | --- |
| [lathe](demos/lathe/README.md) | **the headline**: a centre lathe complete, no tbd left; the report names the machine's freedoms (the spindle driven by the belt, the carriage by the leadscrew), no interference over the slides' travels, the sheet set |
| [plate](demos/plate/README.md) | the whole loop on nine lines |
| [spindle-housing-drawing](demos/spindle-housing-drawing/README.md) | interfaces, and an ISO A4 drawing with every dimension read back |
| [spindle-housing-choice](demos/spindle-housing-choice/README.md) | `5 mm :or 3 mm`: the kernel refutes one, under a budget |
| [broken-reference](demos/broken-reference/README.md) | an edit removes the bore's rim: `Lost` with its reason, never re-bound |
| [headstock](demos/headstock/README.md) | six instances mated, mobility 1, nothing interfering, the bill |

## Limits, and what is measured

**Measured on every build:**

- **The three ledgers:** the Euler delta of each feature, each sketch's degrees of freedom, and the assembly's DoF.
- **The liveness ledger:** how many references are Resolved, Ambiguous, Lost or Pending; which steps needed the
  kernel; the kernel calls; the wall-clock time.
- **The kernel budget:** each build's FreeCAD calls against a limit (200, or 50 while rehearsing a choice). Past it,
  the build stops and says so.

**Measured for a FreeCAD version.** `examples/*.cad` is the conformance suite. On FreeCAD 1.1.4 (OCCT 7.8.1), every
example's facts are recorded in [`conformance/1.1.4.facts`](conformance/1.1.4.facts): its status, each feature
predicted, settled or contradicted, the body, each dimension, each interface, and the documents normalised and
hashed. A new FreeCAD is compared fact by fact (`scripts/conformance.sh`). Drift is reported and ruled on, never
absorbed. The schema FreeCAD exposes is pinned in `substrate/1.1.4.json` and checked on every build.

**A second substrate.** The Intent — "cad-engine can be used to draught this machine tool" — makes the kernel a
commodity, so the words must not know which one runs them. The three corpora (the T6 designs, the toolroom lathe's and
the proa's, 120 designs) are built from the same unchanged `.cad` source on Autodesk Fusion 2707.1.23 (ShapeManager) as
well as on FreeCAD (OCCT), with the same status on each (113 built, 5 partial, 1 breached — the proa's platform, whose
drawing and brief have drifted apart — and 1 refused by the board), recorded in
[`conformance/fusion-2707.1.23.facts`](conformance/fusion-2707.1.23.facts): 20,082 facts in 750 s of builds on Fusion.
When Fusion updated itself from 2706.1.17, all 120 designs were built on the new version and those 20,082 facts compared
with the old record, none differing, before 2707.1.23 was adopted. Where ShapeManager's topology differs from OCCT's (it keeps no seam edges on periodic faces)
the board holds a kernel profile, a table of 111 rows catalogued from builds and never inferred, so the Euler ledger
balances on either; the probed Fusion API and the profile rows are Appendix A2 of the
[Vision & Scope](docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md), generated by
`scripts/fusion-appendix.py`. Fusion is driven live (`scripts/conformance.sh --substrate fusion`) only at a tranche
exit; the gates never start it.

<!-- draft --> **The register** (`scripts/register.py collect`, then `report`) reads every example's build and outline and proposes
what the board could predict that it does not; it applies nothing. <!-- draft --> Its report always counts **1 failed and 1
partial**, and both are by design: `spindle-housing-plugged` is the [broken-reference demo](demos/broken-reference/README.md)'s edit, which
must fail with its references `Lost`, and
`headstock-parts` holds `tbd` parts, which build `partial`.

**Known limits** (each an explicit gap in the V&S, Law 8):

- A redundant mate that closes a loop (the spindle's second bearing) is verified against where the tree placed its
  instances, Consistent or Inconsistent. It never places anything: the solver places by the tree alone.
- A dimension on a planar cut in a section (a wall's thickness) is refused.
- Tested on macOS (arm64) with FreeCAD 1.1.4 and Fusion 2707.1.23 only. The GUI renderer (SVG, PDF, PNG) is
  macOS-tested only. FreeCAD 26.3 conformance waits for a binary.

## Licence

Dual-licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

cad-engine does not link against FreeCAD. It runs FreeCAD as a separate program (`freecadcmd`), giving it Python
scripts to execute and reading back what they print. FreeCAD is LGPL-2.1-or-later and is installed and licensed
separately.
