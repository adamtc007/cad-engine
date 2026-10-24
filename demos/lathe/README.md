# Demo: the lathe, designed top-down (the proving case)

A centre lathe, designed top-down as sub-assemblies, and not finished. That is the point: an unfinished design is a
valid state, with every hole in it named.

- **The bed** (`bed.cad`) is grounded.
- **The headstock** (the sub-assembly of the [headstock demo](../headstock/README.md)) stands on the bed's seat. It is
  bolted down by its feet on the seat's tapped holes, a fixed joint.
- **The tailstock, the carriage, the feed and the drive** are not designed yet. Each is a `tbd` part that declares the
  space it takes (its envelope) and the interface it will offer. Each is mated where that interface meets the bed or
  the spindle:
  - the tailstock's base on the rear way;
  - the carriage's saddle on the front way;
  - the feed, a leadscrew, in the track between the ways;
  - the drive's pulley bore on the spindle's drive journal.

  Each of these mates is pending until its part is designed. Meanwhile each part is placed by hand, clear of the
  others.

The source is [`examples/lathe.cad`](../../examples/lathe.cad).

## What to say to Sage

> Open `examples/lathe.cad`. What is still to be designed, and what is each part waiting on? Build it and show me the
> outline down to the parts.

Then, as the next step of the design: *"What does the tailstock have to offer to sit on the rear way?"*

## What to expect

- `check` is clean except for four queries, one per `tbd` part: `tailstock`, `carriage`, `feed` and `drive`. Each
  query says what is missing and which later steps wait on it.
- `build` answers **`partial`**, with no failure. Everything that is determined was built: the bed, the headstock with
  its five parts, and the two mates that put the headstock on the seat (`on-the-seat`, `bolted-down`, both solved).
  The four tbd mates are `pending`, and so is each tbd interface (`base`, `saddle`, `mount`, `pulley`): *the part
  itself is tbd*. Pending is a resolution state of its own, not a failure and not a guess (Law 12).
- The DoF ledger shows the bed and the headstock with 0 left, and each tbd instance with 6, pending: mobility 24 with 4
  pending. Seen from the lathe, the headstock is one rigid unit, and the spindle's turn belongs to the headstock's own
  build.
- No pair interferes, the tbd envelopes included.
- The bill nests the headstock's own bill under its item. A balloon is drawn on each of the six instances, and each
  tbd item's balloon is square.

## What to look at: the outline is the taxonomy

The outline is the design read as one tree: each instance holding its part, and each part made in a file of its own
holding that file's tree, down to the sketch elements. The bill of materials is this tree cut at the instances.
The top of it:

```
lathe  design  predicted
  lathe-views  view-group  settled
  bed-1  instance  predicted  grounded=true
    bed-1.lathe-bed  part  settled  file=bed.cad  complete=true  volume=16166194.461
  headstock-1  instance  settled  at=0,40,160  axis=0,0,1  angle=0
    headstock-1.headstock  part  settled  file=headstock.cad  complete=true  volume=7195612.182
      … the housing, two shells, the spindle and two caps, each down to its sketches
  tailstock-1  instance  predicted  at=420,20,140  axis=0,0,1  angle=0
    tailstock-1.tailstock  part  predicted  source=tbd
  carriage-1  instance  predicted  at=280,0,140  axis=0,0,1  angle=0
    carriage-1.carriage  part  predicted  source=tbd
  feed-1  instance  predicted  at=40,120,125  axis=0,1,0  angle=90
    feed-1.feed  part  predicted  source=tbd
  drive-1  instance  predicted  at=-230,40,190  axis=0,0,1  angle=0
    drive-1.drive  part  predicted  source=tbd
  on-the-seat  mate  settled
  bolted-down  mate  settled
  tailstock-on-the-way  mate  predicted
  …
```

Ask Sage for `outline` at `tailstock-1.base`. It is `Pending`: the question the tailstock's design will answer.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `partial`, no failure |
| queries | `tailstock`, `carriage`, `feed`, `drive` |
| mates | `on-the-seat` and `bolted-down` solved; `tailstock-on-the-way`, `carriage-on-the-way`, `feed-in-the-track` and `driven` pending |
| pending interfaces | `base`, `saddle`, `mount`, `pulley`, each *the part itself is tbd* |
| headstock | at (0, 40, 160) on the seat; the spindle's drive end 58 past the bed's end |
| mobility | 24, with 4 instances pending |
| interference | none |
| bill | lathe-bed, headstock (5 nested), and tailstock, carriage, feed, drive (tbd) |
| liveness | 30 resolved, 0 ambiguous, 0 lost, 8 pending |
| kernel calls | 25 of 200 |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	lathe
status	partial
interface.base	pending: the part itself: `tailstock` is tbd (`tailstock`)
interface.saddle	pending: the part itself: `carriage` is tbd (`carriage`)
interface.mount	pending: the part itself: `feed` is tbd (`feed`)
interface.pulley	pending: the part itself: `drive` is tbd (`drive`)
liveness	resolved 30 ambiguous 0 lost 0 pending 8 needs-rehearsal 6
```

## Run it

```
demos/run.sh lathe
```
