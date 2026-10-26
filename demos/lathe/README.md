# Demo: the lathe, designed top-down (the proving case)

A centre lathe, designed top-down as sub-assemblies, with no `tbd` left: every part is designed, every mate is solved
or verified, and the mobility report names the freedoms the lathe's own mates leave.

- **The bed** (`bed.cad`) is grounded.
- **The headstock** (the sub-assembly of the [headstock demo](../headstock/README.md)) stands on the bed's seat. It is
  bolted down by its feet on the seat's tapped holes, a fixed joint.
- **The tailstock** (`tailstock.cad`, a sub-assembly of its own: base, body, quill and clamp screw) stands on the rear
  way, its tongue against the rear rail's inner side. Two faces whose normals cross make a slide along the line they
  meet in, which is what a tailstock does: the mobility report names it, `tailstock-1 along x`, and nothing else.
  Its `place` is where it stands along the slide, 420 along the bed, and the mates meet it there, 140 up and against
  the rail. Its centre, the quill's socket axis, is checked on the spindle's axis (`on-centre`, a mate that closes a
  loop through the bed: verified, never placed by).
- **The carriage** (`carriage.cad`, a sub-assembly of its own: saddle, cross-slide and tool post) rides the front way
  the same way, its tongue against the front rail's inner side: `carriage-1 along x`, placed 280 along the bed, 20
  clear of the tailstock. Its cross-slide's travel across the bed, `along y` on the dovetail, is in the carriage's own
  report, not the lathe's.
- **The feed** (`feed.cad`, a sub-assembly of its own: two bearing blocks, the leadscrew and the half-nut, drawn in
  the lathe's frame) lies in the track between the ways. Its left block's foot is on the track's floor and bolted down
  (fixed), so the leadscrew, Tr16x4, lies on y 120 at z 126. Its half-nut's seat is bolted to the carriage's
  `nut-seat`. That closes a loop (the carriage on the bed, the nut on the carriage, the feed in the track), so the
  nut's two mates are verified where the carriage stands, never placed by, and both are consistent there. The
  carriage's slide is the screw's turn through the nut: the feed's own report says `nut-1 along x by 4 mm per turn
  about x`.
- **The drive** (`drive.cad`, a sub-assembly of its own: the mount, the motor and its pulley, drawn in the lathe's
  frame) is bolted to the bed's left end by its mount's foot (fixed). The motor is a supplier's STEP with no history,
  its shaft, flange, flange holes and key named by adopting them. It is clamped on the mount 150 under the spindle.
- **The spindle's pulley** (`drive-pulley.cad`) is pressed on the spindle's drive journal (fixed), and keyed: the key
  (`drive-key.cad`) is a part of its own, seated in the spindle's keyway by its floor, its side and its end (three
  faces in a corner: fixed), and the pulley's keyway bears on its other side, a loop verified (`keyed`).
- **The belt** is not a solid. It is the two pulleys' grooves in one plane, checked as a mate between the faces that
  lie in their mid-planes (`belted`). It closes a loop (the pulley on the headstock, the drive on the bed), so it is
  verified where the two stand, never placed by, and it is consistent.

The source is [`examples/lathe.cad`](../../examples/lathe.cad).

## What to say to Sage

> Open `examples/lathe.cad`. Is anything still to be designed? Build it and show me the outline down to the parts,
> and the freedoms the mobility report names.

Then: *"Is the belt true? Are the two grooves in one plane?"*

## What to expect

- `check` is clean, with no query: nothing is `tbd`.
- `build` answers **`built`**, with no failure: the bed, the headstock with its five parts, the tailstock with its
  four, the carriage with its three, the feed with its three, the drive with its three, the spindle's pulley and its
  key. The mates that place (`on-the-seat`, `bolted-down`, `tailstock-on-the-way`, `tailstock-on-the-rail`,
  `carriage-on-the-way`, `carriage-on-the-rail`, `feed-in-the-track`, `feed-bolted-down`, `drive-on-the-end`,
  `drive-bolted`, `driven`, `key-seated`, `key-sided`, `key-home`) are all solved; the ones that close a loop
  (`on-centre`, `nut-on-the-carriage`, `nut-bolted`, `belted`, `keyed`) are `consistent`.
- The DoF ledger shows every instance with 0 left but the tailstock and the carriage, 1 each (along x): mobility 2.
  The two slides along the bed are the machine's real freedoms there. Seen from the lathe, each sub-assembly is one
  rigid unit: the spindle's turn, the quill's feed, the cross-slide's travel and the leadscrew's turn belong to their
  own builds. The belt's ratio (the spindle half a turn for each of the motor's) is not in the report yet: a face
  cannot carry a pitch diameter in the lexicon (a proposal on receipt cad-core-015).
- No pair interferes.
- The bill nests the headstock's, the tailstock's, the carriage's, the feed's and the drive's own bills under their
  items. A balloon is drawn on each of seven instances; the key, inside the pulley's hub, shows no edge in the views
  and has none.

## What to look at: the outline is the taxonomy

The outline is the design read as one tree: each instance holding its part, and each part made in a file of its own
holding that file's tree, down to the sketch elements. The bill of materials is this tree cut at the instances.
The top of it:

```
lathe  design  predicted
  lathe-views  view-group  settled
  bed-1  instance  predicted  grounded=true
    bed-1.lathe-bed  part  settled  file=bed.cad  complete=true  volume=16153665.161
  headstock-1  instance  settled  at=0,40,160  axis=0,0,1  angle=0
    headstock-1.headstock  part  settled  file=headstock.cad  complete=true  volume=7195612.182
      … the housing, two shells, the spindle and two caps, each down to its sketches
  tailstock-1  instance  settled  at=420,0,140  axis=0,0,1  angle=0
    tailstock-1.tailstock  part  settled  file=tailstock.cad  complete=true  volume=3133003.814
      … the base, the body, the quill and the clamp screw, each down to its sketches
  carriage-1  instance  settled  at=280,0,140  axis=0,0,1  angle=0
    carriage-1.carriage  part  settled  file=carriage.cad  complete=true  volume=956273.086
      … the saddle, the cross-slide and the tool post, each down to its sketches
  feed-1  instance  settled  at=0,0,0  axis=0,0,1  angle=0
    feed-1.feed  part  settled  file=feed.cad  complete=true  volume=254080.762
      … the two bearing blocks, the leadscrew and the half-nut, each down to its sketches
  drive-1  instance  settled  at=0,0,0  axis=0,0,1  angle=0
    drive-1.drive  part  settled  file=drive.cad  complete=true  volume=1320926.566
      … the mount, the motor (imported) and its pulley
  drive-pulley-1  instance  settled  at=0,120,270  axis=0,0,1  angle=0
    drive-pulley-1.drive-pulley  part  settled  file=drive-pulley.cad  complete=true  volume=136363.453
  key-1  instance  settled  at=0,120,270  axis=0,0,1  angle=0
    key-1.drive-key  part  settled  file=drive-key.cad  complete=true  volume=1120.000
  on-the-seat  mate  settled
  bolted-down  mate  settled
  tailstock-on-the-way  mate  settled
  tailstock-on-the-rail  mate  settled
  on-centre  mate  settled
  carriage-on-the-way  mate  settled
  carriage-on-the-rail  mate  settled
  feed-in-the-track  mate  settled
  feed-bolted-down  mate  settled
  nut-on-the-carriage  mate  settled
  nut-bolted  mate  settled
  drive-on-the-end  mate  settled
  drive-bolted  mate  settled
  driven  mate  settled
  belted  mate  settled
  key-seated  mate  settled
  key-sided  mate  settled
  key-home  mate  settled
  keyed  mate  settled
  …
```

Ask Sage for `outline` at `belted`. It is settled: the two grooves were found in one plane, x −51, facing each other.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `built`, no failure |
| queries | none |
| mates | `on-the-seat`, `bolted-down`, `tailstock-on-the-way`, `tailstock-on-the-rail`, `carriage-on-the-way`, `carriage-on-the-rail`, `feed-in-the-track`, `feed-bolted-down`, `drive-on-the-end`, `drive-bolted`, `driven`, `key-seated`, `key-sided` and `key-home` solved; `on-centre`, `nut-on-the-carriage`, `nut-bolted`, `belted` and `keyed` consistent |
| pending interfaces | none |
| headstock | at (0, 40, 160) on the seat; the spindle's drive end 58 past the bed's end; its axis 270 up |
| tailstock | at (420, 0, 140) on the rear way; its centre 130 above the way, 270 up, on the spindle's axis |
| carriage | at (280, 0, 140) on the front way; x 280 to 400, 20 clear of the tailstock; its tool's seat 118 above the way, a 12 mm tool's top at 270, the centre's height |
| feed | where it is drawn, (0, 0, 0): the leadscrew on y 120 at z 126 from x 10 to 620, its thread from 60 to 540; the half-nut at x 320 to 360 under the carriage's boss, on the thread 260 from its start |
| drive | where it is drawn, (0, 0, 0): the motor's shaft on y 120 at z 120, 150 under the spindle's; both grooves' mid-planes at x −51, their floors Ø120 (the spindle's) and Ø60 (the motor's) |
| mobility | 2; `tailstock-1` along x, `carriage-1` along x |
| interference | none |
| bill | lathe-bed, headstock (5 nested), tailstock (4 nested), carriage (3 nested), feed (3 nested), drive (3 nested), drive-pulley, drive-key |
| liveness | 85 resolved, 0 ambiguous, 0 lost, 0 pending |
| kernel calls | 59 of 200 |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	lathe
status	built
liveness	resolved 85 ambiguous 0 lost 0 pending 0 needs-rehearsal 13
```

## Run it

```
demos/run.sh lathe
```
