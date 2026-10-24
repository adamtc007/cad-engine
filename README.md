# cad-engine

**AI, intent-based CAD draughting: it leverages existing CAD engines to make the moves, and the AI assists the end
designer to draught up faster and more effectively.**

A part, an assembly and its drawings are a source file in a git repository, written in a small, checked language for
mechanical design. A Rust runtime checks the source and predicts what each step will make. It then drives FreeCAD
headless to build the native document, and holds every fact FreeCAD reports against the prediction. You and an agent
(Sage, the draughtsman, in Zed) work on the source. FreeCAD is where you look at the result.

**How it was built.** The repository is also a record of a way of working, spec-based delivery:

1. One intent document, the [Vision & Scope](docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md),
   holds what the system is for, the laws it must never break, and the decisions with their rulings.
2. A [dispatch](docs/eop/EOP-DISPATCH-CAD-T4_v0.1.md) per tranche turns that intent into items.
3. An agent session executes one item, one commit per step, behind the tiered gate
   ([`check-step`](scripts/check-step.sh) on every commit, [`check-item`](scripts/check-item.sh) before the receipt,
   [`check-exit`](scripts/check-exit.sh) at a tollgate). The public-API ratchet ([`public-api/`](public-api)) holds
   every crate's surface to a reviewed baseline.
4. The session ends with a receipt: what was done, the tests, every deviation with its reason, every open question.
   [Here is a real one](receipts/inbox/cad-core-005.md).
5. The owner rules on each question, and the next prompt carries the rulings.
   [Here are the rulings on that receipt](docs/eop/EOP-DISPATCH-CAD-T4_v0.1.md#rulings-on-cad-core-005-2026-10-24).

Nothing about intent is changed by a session's preference or by a finding's frequency. Every change has a date and an
author.

---

## Install

You need a Mac (arm64; macOS is what this is tested on), [FreeCAD 1.1.4](https://www.freecad.org) in `/Applications`
(or `FREECADCMD` naming its `freecadcmd`), and [Zed](https://zed.dev).

**From a release.** Unpack the tarball. It holds the `cad-mcp` binary, `examples/`, `demos/`, `substrate/` and the
conformance report. In Zed's `settings.json`:

```json
"context_servers": {
  "cad-mcp": {
    "command": "/path/to/cad-engine-0.1.0-macos-arm64/cad-mcp",
    "args": [],
    "env": { "CAD_SUBSTRATE_DIR": "/path/to/cad-engine-0.1.0-macos-arm64/substrate" }
  }
}
```

`CAD_SUBSTRATE_DIR` tells the binary where the pinned FreeCAD schema and the engine's own FreeCAD settings are. Every
FreeCAD process runs on those settings, never on yours.

**From source.** Rust 1.95 or later:

```
git clone https://github.com/adamtc007/cad-engine && cd cad-engine
cargo build --release -p cad-mcp
```

Then use the `context_servers` entry in [`docs/zed-context-server.md`](docs/zed-context-server.md). That page also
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
expect, what to look at, and the facts the build reports. `demos/run.sh <name>` builds one headless and compares its
facts with the conformance baseline.

| Demo | Shows |
| --- | --- |
| [plate](demos/plate/README.md) | the whole loop on nine lines |
| [spindle-housing-drawing](demos/spindle-housing-drawing/README.md) | interfaces, and an ISO A4 drawing with every dimension read back |
| [spindle-housing-choice](demos/spindle-housing-choice/README.md) | `5 mm :or 3 mm`: the kernel refutes one, under a budget |
| [broken-reference](demos/broken-reference/README.md) | an edit removes the bore's rim: `Lost` with its reason, never re-bound |
| [headstock](demos/headstock/README.md) | six instances mated, mobility 1, nothing interfering, the bill |
| [lathe](demos/lathe/README.md) | the proving case: top-down, four tbd sub-assemblies, `partial`, the outline as the taxonomy |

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

**Known limits** (each an explicit gap in the V&S, Law 8):

- A redundant mate that closes a loop (the spindle's second bearing) is refused, not solved or verified yet.
- A turned part's lengths are drawn in sections only. Its edge-on circles are not projected in general views yet.
- Two equal coaxial holes read as one cylinder. One of them has to be turned off the other's line.
- A dimension on a planar cut in a section (a wall's thickness) is refused.
- A height or width drawn between two lines whose ends lie apart is refused rather than drawn. TechDraw measures a
  true distance between the two points, not their distance along the axis, and the board refuses the mismatch.
- Tested on macOS (arm64) with FreeCAD 1.1.4 only. The GUI renderer (SVG, PDF, PNG) is macOS-tested only.
  FreeCAD 26.3 conformance waits for a binary.

## Licence

Dual-licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

cad-engine does not link against FreeCAD. It runs FreeCAD as a separate program (`freecadcmd`), giving it Python
scripts to execute and reading back what they print. FreeCAD is LGPL-2.1-or-later and is installed and licensed
separately.
