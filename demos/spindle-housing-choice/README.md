# Demo: a choice the kernel decides

A spindle housing on a flange 8 thick. The flange's edges are to be rounded 5 mm, or else 3 mm. The designer does not
know whether 5 mm will build on an 8 mm flange, and says so in the source:

```
flange sides-of edges-of horizontal 5 mm :or 3 mm fillet :as flange-edges
```

The source is [`examples/spindle-housing-choice.cad`](../../examples/spindle-housing-choice.cad).

## What to say to Sage

> Open `examples/spindle-housing-choice.cad` and build it. Which fillet did it keep, and why not the other?

## What to expect

- `build` rehearses the choice. It plays each alternative as a fork, in written order, against FreeCAD, and keeps
  the first one whose every step verifies.
- **5 mm is refuted.** FreeCAD's body is not one valid solid from `flange-edges` on: it reports `valid False, solids
  2`. The refutation is kept with that reason.
- **3 mm is chosen**, and the design builds.
- The rehearsal ran under a kernel budget: 4 of 50 calls. The second fork's shared prefix was served from the first
  fork's runs.

## What to look at

- **The `choices` and `forks` in the build's answer.** Each fork lists its alternatives, whether it verified, and the
  refutation that ended it. Nothing is chosen by preference: the kernel's facts decide.
- **The outline.** The choice point is shown with its alternatives and the one that was settled.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `built` |
| choice `flange-edges` | `3 mm` of `["5 mm", "3 mm"]` |
| refuted | `5 mm`: the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2) |
| rehearsal budget | 4/50 |
| volume | 549813.8111 mm³ |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	spindle-housing-choice
status	built
choice.flange-edges	Some("3 mm") of ["5 mm", "3 mm"], refuted [("5 mm", "the kernel's body is not one valid solid from `flange-edges` on (valid False, solids 2)")]
rehearsal_budget	4/50
```

## Run it

```
demos/run.sh spindle-housing-choice
```
