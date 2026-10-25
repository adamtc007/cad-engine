# Demo: the lathe, designed top-down (the proving case)

A centre lathe, designed top-down as sub-assemblies, and not finished yet. That is the point: an unfinished design is a
valid state, with every hole in it named.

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
- **The drive** is not designed yet. It is a `tbd` part that declares the space it takes (its envelope) and the
  interface it will offer, its pulley bore, mated on the spindle's drive journal. The mate is pending until the drive
  is designed. Meanwhile it is placed by hand, clear of the others.

The source is [`examples/lathe.cad`](../../examples/lathe.cad).

## What to say to Sage

> Open `examples/lathe.cad`. What is still to be designed, and what is each part waiting on? Build it and show me the
> outline down to the parts, and the freedoms the mobility report names.

Then, as the next step of the design: *"What does the drive have to offer to turn the spindle's drive journal?"*

## What to expect

- `check` is clean except for one query, the `tbd` part's: `drive`. The query says what is missing and which later
  steps wait on it.
- `build` answers **`partial`**, with no failure. Everything that is determined was built: the bed, the headstock with
  its five parts, the tailstock with its four, the carriage with its three, the feed with its three; the two mates
  that put the headstock on the seat (`on-the-seat`, `bolted-down`), the tailstock's on the way and the rail
  (`tailstock-on-the-way`, `tailstock-on-the-rail`), the carriage's (`carriage-on-the-way`, `carriage-on-the-rail`)
  and the feed's in the track (`feed-in-the-track`, `feed-bolted-down`), all solved; `on-centre`,
  `nut-on-the-carriage` and `nut-bolted` are `consistent`. The tbd mate is `pending`, and so is the tbd interface
  (`pulley`): *the part itself is tbd*. Pending is a resolution state of its own, not a failure and not a guess
  (Law 12).
- The DoF ledger shows the bed, the headstock and the feed with 0 left, the tailstock and the carriage with 1 each
  (along x), and the tbd drive with 6, pending: mobility 8 with 1 pending. The two slides along the bed are the
  machine's real freedoms there. Seen from the lathe, each sub-assembly is one rigid unit: the spindle's turn, the
  quill's feed, the cross-slide's travel and the leadscrew's turn belong to their own builds.
- No pair interferes, the tbd envelope included.
- The bill nests the headstock's, the tailstock's, the carriage's and the feed's own bills under their items. A
  balloon is drawn on each of the six instances, and the tbd item's balloon is square.

## What to look at: the outline is the taxonomy

The outline is the design read as one tree: each instance holding its part, and each part made in a file of its own
holding that file's tree, down to the sketch elements. The bill of materials is this tree cut at the instances.
The top of it:

```
lathe  design  predicted
  lathe-views  view-group  settled
  bed-1  instance  predicted  grounded=true
    bed-1.lathe-bed  part  settled  file=bed.cad  complete=true  volume=16161836.444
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
  drive-1  instance  predicted  at=-230,40,190  axis=0,0,1  angle=0
    drive-1.drive  part  predicted  source=tbd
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
  driven  mate  predicted
  …
```

Ask Sage for `outline` at `drive-1.pulley`. It is `Pending`: the question the drive's design will answer.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `partial`, no failure |
| queries | `drive` |
| mates | `on-the-seat`, `bolted-down`, `tailstock-on-the-way`, `tailstock-on-the-rail`, `carriage-on-the-way`, `carriage-on-the-rail`, `feed-in-the-track` and `feed-bolted-down` solved; `on-centre`, `nut-on-the-carriage` and `nut-bolted` consistent; `driven` pending |
| pending interfaces | `pulley`, *the part itself is tbd* |
| headstock | at (0, 40, 160) on the seat; the spindle's drive end 58 past the bed's end; its axis 270 up |
| tailstock | at (420, 0, 140) on the rear way; its centre 130 above the way, 270 up, on the spindle's axis |
| carriage | at (280, 0, 140) on the front way; x 280 to 400, 20 clear of the tailstock; its tool's seat 118 above the way, a 12 mm tool's top at 270, the centre's height |
| feed | where it is drawn, (0, 0, 0): the leadscrew on y 120 at z 126 from x 10 to 620, its thread from 60 to 540; the half-nut at x 320 to 360 under the carriage's boss, on the thread 260 from its start |
| mobility | 8, with 1 instance pending; `tailstock-1` along x, `carriage-1` along x |
| interference | none |
| bill | lathe-bed, headstock (5 nested), tailstock (4 nested), carriage (3 nested), feed (3 nested), and drive (tbd) |
| liveness | 57 resolved, 0 ambiguous, 0 lost, 2 pending |
| kernel calls | 48 of 200 |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	lathe
status	partial
interface.pulley	pending: the part itself: `drive` is tbd (`drive`)
liveness	resolved 57 ambiguous 0 lost 0 pending 2 needs-rehearsal 8
```

## Run it

```
demos/run.sh lathe
```
