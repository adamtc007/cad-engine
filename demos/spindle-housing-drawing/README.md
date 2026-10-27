# Demo: the spindle housing and its drawing

A spindle housing 120 × 80 × 60: a Ø40 bore through it, four Ø8 holding-down holes, its vertical corners rounded R5 and
the bore's rim chamfered 1 mm. It offers three interfaces (the bore, its top and its feet), and is drawn on one ISO A4
sheet with the drawing office's dimensions. The source is
[`examples/spindle-housing-drawing.cad`](../../examples/spindle-housing-drawing.cad).

## What to say to Sage

> Open `examples/spindle-housing-drawing.cad`. Build it, then tell me each dimension on the drawing: what the board
> said it would be, and what FreeCAD measured.

You can add: *"Render the sheet."* Rendering a sheet (SVG, PDF, PNG) runs FreeCAD's GUI, which opens a window
for the time it draws; `demos/run.sh` never does. From the shell, `target/release/cad-mcp render
examples/spindle-housing-drawing.cad --sheet drawing --out housing.svg` writes `housing.svg` and `housing.pdf`.

## What to expect

- `build` answers `built`, and the DXF is written headless.
- Every dimension comes back twice, with the same number both times. One is the board's number for it (`predicted`).
  The other is the value TechDraw drew (`measured`). They are the same number because the dimension is checked, not
  trusted. A dimension whose drawn value differed would be refused (`DimensionMismatch`) rather than drawn wrong.
- The three interfaces are each resolved to the faces that make them: the bore to Face15, the top to Face1, and the
  feet to Faces 11–14.

## What to look at

- **The section through the bore's axis.** The diameter is dimensioned there, on the cut, where a draughtsman would
  put it.
- **The lead-in chamfer.** Until T5.0 it was the one feature the board did not predict. The register found it settled
  alike in every housing, and the owner ruled the row: a chamfer of a hole's rim, strictly inside the face and apart
  from every other cut and dress-up, adds (+1,+2,+1,+1,0,0). Every feature is now predicted, and FreeCAD agreed.
- **The source's dimension lines.** For example, `block top-of housing-views top-of dimension :kind distance-x`. A
  dimension is written against the faces it is between, never against a view's edge numbers.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `built` |
| volume | 487186.5705 mm³ |
| bore Ø (in the section) | 40, drawn `⌀40.00 mm` |
| overall length × width × height | 120 × 80 × 60, each drawn as predicted |
| bolt pattern | 80 × 50, centre to centre |
| features | block, bored, holes, corners and lead-in predicted; the lead-in (27, 41, 16, 26, 1, 5) |
| liveness | 20 resolved, 0 ambiguous, 0 lost |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	spindle-housing-drawing
status	built
dimension.bore-diameter	Some(40.0) drawn Some("⌀40.00 mm")
dimension.overall-length	Some(120.0) drawn Some("120.00 mm")
dimension.overall-height	Some(60.0) drawn Some("60.00 mm")
dimension.bolts-across	Some(80.0) drawn Some("80.00 mm")
feature.lead-in	predicted (27,41,16,26,1,5) solids 1
interface.bore	resolved to Face15
```

## Run it

```
demos/run.sh spindle-housing-drawing
```
