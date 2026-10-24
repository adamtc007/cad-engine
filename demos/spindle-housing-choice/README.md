# Demo: a choice the check rules decide

A spindle housing on a flange 8 thick. The flange's edges are to be rounded 5 mm, or else 3 mm. The designer does not
know whether 5 mm will build on an 8 mm flange, and says so in the source:

```
flange sides-of edges-of horizontal 5 mm :or 3 mm fillet :as flange-edges
```

The source is [`examples/spindle-housing-choice.cad`](../../examples/spindle-housing-choice.cad).

## What to say to Sage

> Open `examples/spindle-housing-choice.cad` and build it. Which fillet did it keep, and why not the other?

## What to expect

- `build` rehearses the choice. It plays each alternative as a fork, in written order, and keeps the first one
  whose every step verifies.
- **5 mm is refuted at check, before FreeCAD is asked.** A fillet round both ends of the flange's sides meets itself
  across the wall where r/t ≥ 0.5, here 5/8 = 0.625: check rule REG-B1 (C0085, T5.1) refuses it, with r, t and the
  wall named. (Until T5.1 the kernel refuted it: its body was not one valid solid, `valid False, solids 2`.) The
  refutation is kept with that reason, its fork at the intent tier with no kernel call.
- **3 mm is chosen**, and the design builds.
- The rehearsal ran under a kernel budget: 2 of 50 calls, all the 3 mm fork's.

## What to look at

- **The `choices` and `forks` in the build's answer.** Each fork lists its alternatives, whether it verified, and the
  refutation that ended it. Nothing is chosen by preference: a check rule or the kernel's facts decide.
- **The outline.** The choice point is shown with its alternatives and the one that was settled.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `built` |
| choice `flange-edges` | `3 mm` of `["5 mm", "3 mm"]` |
| refuted | `5 mm`: refused at check, r/t 0.625 ≥ 0.5 across the wall of `flange` (REG-B1) |
| rehearsal budget | 2/50 |
| volume | 549813.8111 mm³ |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	spindle-housing-choice
status	built
choice.flange-edges	Some("3 mm") of ["5 mm", "3 mm"], refuted [("5 mm", "refused at check: `flange-edges`, a `fillet` of r 5 mm round both ends of the sides of `flange`, t 8 mm long: r/t 0.625 ≥ 0.5, so the two roundings meet across the wall and the kernel refuses it (REG-B1): give a radius under half the wall, or round one end")]
rehearsal_budget	2/50
```

## Run it

```
demos/run.sh spindle-housing-choice
```
