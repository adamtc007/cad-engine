# Demos

Six canned designs, each tested. Every demo is an example from [`examples/`](../examples), which is also the
conformance suite for a FreeCAD version. Each one has a README that says:

- what to say to Sage, the draughtsman agent in Zed;
- what to expect;
- what to look at;
- the facts the build reports, ending in a `facts` block.

<!-- draft --> **The `facts` block is not decoration.** <!-- draft --> It is the part of the README a run holds the build to: its first line
names the example, and each line after it is a fact as [`conformance/1.1.4.facts`](../conformance/1.1.4.facts) records
it. <!-- draft --> **A README's figures are generated:** the `facts` block, the liveness row and the kernel calls row are written
from the baseline by [`figures.py`](figures.py) whenever conformance is recorded (`scripts/conformance.sh --record`),
and `demos/run.sh` fails a README whose figure differs. <!-- draft --> To change one, change the design and record again; an edit
by hand is overwritten.

| Demo | Shows | Build |
| --- | --- | --- |
| [lathe](lathe/README.md) | **the headline**: the proving case, a centre lathe complete, no tbd left; the mobility report names the machine (the spindle driven by the belt from the motor's rotor, the carriage by the leadscrew), nothing interferes over the slides' travels, the sheet set, the outline as the taxonomy | built |
| [plate](plate/README.md) | the whole loop on nine lines: predicted topology, FreeCAD agreeing | built |
| [spindle-housing-drawing](spindle-housing-drawing/README.md) | interfaces, a drawing on an ISO sheet, every dimension read back | built |
| [spindle-housing-choice](spindle-housing-choice/README.md) | `5 mm :or 3 mm`: rehearsal under a kernel budget, the kernel refutes one | built |
| [broken-reference](broken-reference/README.md) | an edit takes the bore's rim away: Lost with its reason, never re-bound | failed (the demo) |
| [headstock](headstock/README.md) | six instances mated, mobility 1, no interference, the bill | built |

## Running them

On a Mac with FreeCAD 1.1.4 in `/Applications` (or `FREECADCMD` set):

```
demos/run.sh plate        # one demo, in the source tree
demos/run.sh all          # all six, as scripts/check-item.sh runs them
./cad-mcp demo all        # from an unpacked release: the binary, examples/, demos/, conformance/
```

Each run:

1. builds the demo's example headless;
2. compares every fact with the baseline, [`conformance/1.1.4.facts`](../conformance/1.1.4.facts);
3. prints the build's facts;
4. checks the facts its README states.

A demo is green when no fact differs and every stated fact is the build's. Nothing is drawn by the GUI renderer, and
nothing touches your own FreeCAD settings: every FreeCAD process runs on the engine's own configuration (see
`substrate/`).
