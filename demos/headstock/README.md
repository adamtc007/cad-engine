# Demo: the headstock, mated

The lathe's headstock as an assembly of six instances of five parts:

- the housing, grounded;
- a five-lobe bearing shell, seated and bolted in each end of the housing's bore;
- the spindle, running in the drive-end shell;
- a cap bolted over each end.

Each part is made in a file of its own (`headstock-housing.cad`, `bearing-shell.cad`, `spindle.cad`, `drive-cap.cad`,
`nose-cap.cad`). The headstock places instances of them and mates their interfaces. The source is
[`examples/headstock.cad`](../../examples/headstock.cad).

## What to say to Sage

> Open `examples/headstock.cad` and build it. What is left free to move once everything is mated, and does anything
> interfere? Then show me the bill of materials.

## What to expect

- `check` is clean. All eleven mates are checked against the interfaces the parts' own files declare, before any part
  is built. The fit of the spindle's journal in the shell is named: Ø40 H7/g6, a clearance fit, 9 to 50 µm.
- `build` builds each part as its own design, then solves the mates outward from the grounded housing. It answers
  `built`.
- **Mobility 1.** The DoF ledger shows the mobility after every mate: 27, 24, 21, 18, 14, 13, 13, 10, 7, 4, 1 (the
  second 13 is the second bearing, which closes a loop and removes nothing). At the
  end, every shell and cap has 0 left, and the spindle has 1: *about x*, its axis the frame's x. The spindle turns, and nothing else
  moves.
- **No pair interferes.** Each pair whose boxes overlap is asked of the kernel, and the common volume is 0 for every
  one. Five pairs are clear by their bounds alone.
- The bill lists five parts with the shell counted twice. A balloon is drawn on each instance: the housing, the spindle
  and the two caps in the front view. The shells are inside the housing and show no edge in either view, so a balloon
  on one there is refused; the front view is cut through the drive-end shell's own bore (`:through shell-1 interface
  bearing`: five lobes, one interface, its datum the axis of the circle inscribed in them), and the shells are
  ballooned in that section, where the cut draws them.
- The housing's length between the caps' seats (220) and the centre height (110) are read back from the drawing.
  The sheet as the GUI's renderer draws it is a release artefact (`demos/lathe/sheets/headstock.svg`, drawn by
  `scripts/release.sh`); the section stands clear of the title block, where the frame fit (C0089) holds it.

## What to look at

- **The second bearing.** The spindle's second journal runs in the nose-end shell too, and `running-2` says so. That
  mate closes a loop through the housing. The solver places nothing by it (an explicit gap, Law 8): the spindle is
  placed from the drive-end shell alone. Once the parts are built, `running-2` is verified against where the tree
  placed them, and its state is `consistent`: the journal's axis is the shell's. The interference check agrees:
  the common volume there is 0.
- **What the headstock exposes outward**: `base`, `feet`, `drive-end`, the step the drive journal ends at as
  `drive-step`, `spindle-axis`, and the spindle's keyway as `key-floor`, `key-side` and `key-end`. These are the
  faces, the journal, the step and the axis the lathe mates it by; the lathe checks the tailstock's centre on
  `spindle-axis`, seats the drive's key in the keyway and the spindle's pulley on the step (T6.6). From above,
  the headstock is one unit, and its instances are not addressable.
- **Each part's own build** under the output directory (`target/conformance/runs/headstock/0/` after
  `demos/run.sh headstock`: `headstock-housing/`, `spindle/`, …). Each is a part document
  the assembly links to.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `built` |
| instances | 6, the housing grounded |
| mobility | 1 (`spindle-1`, about x); 29 degrees of freedom removed |
| interference | none; 10 pairs asked, 5 clear by bounds |
| bill | housing 1, lobed-shell 2, lathe-spindle 1, drive-cap 1, nose-cap 1 |
| volume | 7195612.1817 mm³ |
| housing length / centre height | 220 / 110, each predicted and measured |
| liveness | 102 resolved, 0 ambiguous, 0 lost |
| kernel calls | 20 of 200 (3 rounds repeated from an earlier run) |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	headstock
status	built
dimension.housing-length	Some(220.0) drawn Some("220.00 mm")
dimension.centre-height	Some(110.0) drawn Some("110.00 mm")
liveness	resolved 102 ambiguous 0 lost 0 pending 0 needs-rehearsal 5
```

## Run it

```
demos/run.sh headstock
```
