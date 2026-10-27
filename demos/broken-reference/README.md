# Demo: a broken reference, refused rather than re-bound

Take the spindle housing (`examples/spindle-housing-interfaces.cad`) and make one edit: pad a plug Ø40, the bore's
own size, back into the bore, before the chamfer that dresses the bore's rim. After the edit the bore's rim is no
longer in the shape. A CAD system that matches by geometry might quietly put the chamfer on whatever circle is
nearest. This one does not.

The edited file is [`examples/spindle-housing-plugged.cad`](../../examples/spindle-housing-plugged.cad). The edit is
the first four lines below, inserted before the chamfer (the fifth line, unchanged):

```
xy sketch plug-outline :at 0 mm                                     ( plane -- sketch )
  60 mm 40 mm at Ø40 mm circle                                     ( point2 d -- )
end-sketch                                                          ( sketch -- )
plug-outline 60 mm pad :as plug                                     ( sketch length -- solid )
bored around 1 mm chamfer :as lead-in                       ( edges length -- solid )
```

## What to say to Sage

> Open `examples/spindle-housing-interfaces.cad`. Before the lead-in chamfer, pad a Ø40 plug back into the bore,
> through the whole block. Then check it and build it, and tell me what happened to the lead-in.

Or start from the edited file: *"Build `examples/spindle-housing-plugged.cad` and tell me what happened to the
lead-in."*

## What to expect

- **`check`, before FreeCAD is asked anything, has no errors.** It does say that the kernel will be needed: the plug
  crosses the bore, so the board cannot predict its result (`NeedsRehearsal(BooleanWithBase)`). It does not guess the
  answer.
- **`build` fails, and that is the demo.** Once FreeCAD has built the plug, the board checks each later step's
  references against the kernel's facts before running the step. Two references are Lost, each with its reason:
  - `bored around`, the rim the chamfer `lead-in` was written on: *lost: nothing in the shape matches (made from
    `bored`)*, `LostReason::NoMatch`. The chamfer is refused, and no chamfer is made.
  - `bored walls-of`, the walls the `bore` interface names: Lost for the same reason, and the interface is refused.
- Nothing is re-bound. The plug's faces lie on the same axis as the bore's did, and are never used in its place.
- The liveness ledger shows 11 references resolved and 2 lost.

## What to look at

- **The failure's text.** It names the word refused (`chamfer`, `expose`), the reference (`bored around`, `bored
  walls-of`), the step that made it (`bored`), and the line and column in the source.
- **What is still resolved.** The top, the bottom and the feet still resolve to their faces. Only what the edit took
  away is Lost.
- **The difference from `Ambiguous`.** Had two edges matched, the reference would be Ambiguous with both listed, and
  refused too. The board never picks one.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `failed` |
| refused | `chamfer` on `bored around`: ReferenceLost (NoMatch), "nothing in the shape matches (made from `bored`)" |
| refused | `expose` on `bored walls-of`: ReferenceLost (NoMatch), the same |
| still resolved | top (Face14), bottom (Face9), feet (Faces 10–13) |
| liveness | 11 resolved, 0 ambiguous, 2 lost |
| kernel calls | 3 of 200 |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	spindle-housing-plugged
status	failed
liveness	resolved 11 ambiguous 0 lost 2 pending 0 needs-rehearsal 1
```

## Run it

```
demos/run.sh broken-reference
```
