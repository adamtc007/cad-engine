# Demo: the lathe, designed top-down (the proving case)

A centre lathe, designed top-down as sub-assemblies, and not finished yet. That is the point: an unfinished design is a
valid state, with every hole in it named.

- **The bed** (`bed.cad`) is grounded.
- **The headstock** (the sub-assembly of the [headstock demo](../headstock/README.md)) stands on the bed's seat. It is
  bolted down by its feet on the seat's tapped holes, a fixed joint.
- **The tailstock** (`tailstock.cad`, a sub-assembly of its own: base, body, quill and clamp screw) stands on the rear
  way, a face on a face. That leaves it free to slide along the way, which is what a tailstock does: the mobility
  report names it, `tailstock-1 along x, along y, about z`. Its `place` is where it stands along those freedoms, 420
  along the bed, and the mate meets it there, 140 up. Its centre, the quill's socket axis, is checked on the
  spindle's axis (`on-centre`, a mate that closes a loop through the bed: verified, never placed by).
- **The carriage, the feed and the drive** are not designed yet. Each is a `tbd` part that declares the space it
  takes (its envelope) and the interface it will offer. Each is mated where that interface meets the bed or the
  spindle:
  - the carriage's saddle on the front way;
  - the feed, a leadscrew, in the track between the ways;
  - the drive's pulley bore on the spindle's drive journal.

  Each of these mates is pending until its part is designed. Meanwhile each part is placed by hand, clear of the
  others.

The source is [`examples/lathe.cad`](../../examples/lathe.cad).

## What to say to Sage

> Open `examples/lathe.cad`. What is still to be designed, and what is each part waiting on? Build it and show me the
> outline down to the parts, and the freedoms the mobility report names.

Then, as the next step of the design: *"What does the carriage have to offer to ride the front way?"*

## What to expect

- `check` is clean except for three queries, one per `tbd` part: `carriage`, `feed` and `drive`. Each query says what
  is missing and which later steps wait on it.
- `build` answers **`partial`**, with no failure. Everything that is determined was built: the bed, the headstock with
  its five parts, the tailstock with its four, the two mates that put the headstock on the seat (`on-the-seat`,
  `bolted-down`) and the tailstock's on the way (`tailstock-on-the-way`), all solved; `on-centre` is `consistent`.
  The three tbd mates are `pending`, and so is each tbd interface (`saddle`, `mount`, `pulley`): *the part itself is
  tbd*. Pending is a resolution state of its own, not a failure and not a guess (Law 12).
- The DoF ledger shows the bed and the headstock with 0 left, the tailstock with 3 (along x, along y, about z), and
  each tbd instance with 6, pending: mobility 21 with 3 pending. The slide along x is the tailstock's real freedom;
  along y and about z are what its tongue in the track would take away, a joint the mate table does not name yet (a
  slide: two faces on one pair). Seen from the lathe, the headstock and the tailstock are each one rigid unit: the
  spindle's turn, and the quill's feed and turn, belong to their own builds.
- No pair interferes, the tbd envelopes included.
- The bill nests the headstock's and the tailstock's own bills under their items. A balloon is drawn on each of the
  six instances, and each tbd item's balloon is square.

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
  tailstock-1  instance  settled  at=420,0,140  axis=0,0,1  angle=0
    tailstock-1.tailstock  part  settled  file=tailstock.cad  complete=true  volume=3132385.277
      … the base, the body, the quill and the clamp screw, each down to its sketches
  carriage-1  instance  predicted  at=280,0,140  axis=0,0,1  angle=0
    carriage-1.carriage  part  predicted  source=tbd
  feed-1  instance  predicted  at=40,120,125  axis=0,1,0  angle=90
    feed-1.feed  part  predicted  source=tbd
  drive-1  instance  predicted  at=-230,40,190  axis=0,0,1  angle=0
    drive-1.drive  part  predicted  source=tbd
  on-the-seat  mate  settled
  bolted-down  mate  settled
  tailstock-on-the-way  mate  settled
  on-centre  mate  settled
  carriage-on-the-way  mate  predicted
  …
```

Ask Sage for `outline` at `carriage-1.saddle`. It is `Pending`: the question the carriage's design will answer.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `partial`, no failure |
| queries | `carriage`, `feed`, `drive` |
| mates | `on-the-seat`, `bolted-down` and `tailstock-on-the-way` solved; `on-centre` consistent; `carriage-on-the-way`, `feed-in-the-track` and `driven` pending |
| pending interfaces | `saddle`, `mount`, `pulley`, each *the part itself is tbd* |
| headstock | at (0, 40, 160) on the seat; the spindle's drive end 58 past the bed's end; its axis 270 up |
| tailstock | at (420, 0, 140) on the rear way; its centre 130 above the way, 270 up, on the spindle's axis |
| mobility | 21, with 3 instances pending; `tailstock-1` along x, along y, about z |
| interference | none |
| bill | lathe-bed, headstock (5 nested), tailstock (4 nested), and carriage, feed, drive (tbd) |
| liveness | 34 resolved, 0 ambiguous, 0 lost, 6 pending |
| kernel calls | 33 of 200 |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	lathe
status	partial
interface.saddle	pending: the part itself: `carriage` is tbd (`carriage`)
interface.mount	pending: the part itself: `feed` is tbd (`feed`)
interface.pulley	pending: the part itself: `drive` is tbd (`drive`)
liveness	resolved 34 ambiguous 0 lost 0 pending 6 needs-rehearsal 6
```

## Run it

```
demos/run.sh lathe
```
