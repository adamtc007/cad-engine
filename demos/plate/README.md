# Demo: the plate

The smallest design that goes the whole way: a plate 40 × 20 × 10 with one Ø10 hole through it. The source is
[`examples/plate.cad`](../../examples/plate.cad), nine lines.

```
xy sketch outline :at 0 mm              ( plane -- sketch )
  origin 40 mm 20 mm rect               ( point2 w h -- )
end-sketch
outline 10 mm pad                       ( sketch length -- solid )
xy sketch bore :at 10 mm                ( plane -- sketch )
  12 mm 10 mm at Ø10 mm circle          ( point2 d -- )
end-sketch
bore through pocket :as hole            ( sketch terminator -- solid )
```

## What to say to Sage

> Write me a plate 40 by 20 by 10 with a Ø10 hole through it, 12 in from the left and on the centre line. Check it,
> build it, and show me the outline.

Or, to start from the file: *"Open `examples/plate.cad`, check it, build it and show me its outline."*

## What to expect

- `check` is clean: both sketches have 0 degrees of freedom, and nothing is a query.
- `build` answers `built`. Before FreeCAD was asked anything, the board predicted each feature's topology. FreeCAD
  then built the part and agreed with both predictions.
- `outline` prints the feature tree with the kernel's facts on each node:

```
plate  design  settled
  pad  pad  settled  state=built  solids=1  euler=V8 E12 F6 L6 S1 G0
    outline  sketch  settled  dof=0
      outline.1  line  settled  profile=1
      …
  hole  pocket  settled  state=built  solids=1  euler=V10 E15 F7 L9 S1 G1
    bore  sketch  settled  dof=0
      bore.1  circle  settled  profile=1
```

## What to look at

- **The Euler counts.** The pad is a box: 8 vertices, 12 edges, 6 faces. The pocket adds a through hole: 2 vertices, 3
  edges and 1 face more, and genus 1. Both were predicted, and FreeCAD reported the same.
- **The emitted Python** (`Part.py` in the build's output directory: `target/conformance/runs/plate/0/` after
  `demos/run.sh plate`). It is one `addObject` and its properties per
  line, with no logic in it: the decisions are made in Rust, before the script exists.
- **The document** (`Part.FCStd`, beside it). Open it in FreeCAD. It is an ordinary PartDesign body, with a sketch, a pad and a
  pocket, that you could go on editing by hand.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `built` |
| volume | 7214.6018 mm³ (40 × 20 × 10 − π · 5² · 10) |
| pad | predicted, Euler (V, E, F, L, S, G) = (8, 12, 6, 6, 1, 0) |
| hole | predicted, (10, 15, 7, 9, 1, 1) |
| kernel calls | 1 of 200 |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	plate
status	built
body.volume	7214.6018
feature.pad	predicted (8,12,6,6,1,0) solids 1
feature.hole	predicted (10,15,7,9,1,1) solids 1
kernel_budget	1/200 shared 0 repeated 0
```

## Run it

```
demos/run.sh plate
```

This builds the plate headless, compares every fact with `conformance/1.1.4.facts`, and checks the facts above.
