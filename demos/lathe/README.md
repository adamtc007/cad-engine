# Demo: the lathe, designed top-down (the proving case)

A centre lathe, designed top-down as sub-assemblies, with no `tbd` left: every part is designed, every mate is solved
or verified, and the mobility report, read down through the sub-assemblies, names the machine's freedoms and nothing
else.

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
  carriage's slide is the screw's turn through the nut, and the report says so: `carriage-1 along x, by 4 mm per turn
  of feed-1's screw-1 about x`. The right block's bolts are a second fastening on a pair already fixed, verified
  (`feed-bolted-right`).
- **The drive** (`drive.cad`, a sub-assembly of its own: the mount, the motor and its pulley, drawn in the lathe's
  frame) is bolted to the bed's left end by its mount's foot (fixed). The motor (`motor.cad`) is a supplier's two
  bodies, each a STEP with no history and its faces named by adopting them: the stator, clamped on the mount 150 under
  the spindle, and the rotor, running in the stator's bore with its collar on the flange (revolute). An imported body
  is one rigid part, so a motor whose rotor turns comes as two.
- **The spindle's pulley** (`drive-pulley.cad`) is pressed on the spindle's drive journal (fixed), its hub's end home
  on the spindle's step (`pulley-home`: with the press, it places the pulley along the axis), and keyed: the key
  (`drive-key.cad`) is a part of its own, seated in the spindle's keyway by its floor, its side and its end (three
  faces in a corner: fixed), and the pulley's keyway bears on its other side, a loop verified (`keyed`).
- **The belt** is not a solid. It is the two pulleys' grooves in one plane, checked as a mate between the spindle
  pulley's groove, offered on its mid-plane (a datum plane between the rim's ends), and the motor pulley's web face
  that lies in its own, each carrying its groove's pitch circle (`:pcd Ø120 mm` and `:pcd Ø60 mm`). Two such faces
  are a belt (`belted`): it removes no freedom and never places; it closes a loop (the pulley on the headstock, the
  drive on the bed), verified where the two stand, and it is consistent. It couples the spindle's turn to the
  rotor's by 60 / 120: `headstock-1's spindle-1 about x by 0.5 per turn of drive-1's motor-1's rotor-1 about x`.

The source is [`examples/lathe.cad`](../../examples/lathe.cad).

## What to say to Sage

> Open `examples/lathe.cad`. Is anything still to be designed? Build it and show me the outline down to the parts,
> and the freedoms the mobility report names.

Then: *"Is the belt true? What turns the spindle, and how fast?"*

## What to expect

- `check` is clean, with no query: nothing is `tbd`.
- `build` answers **`built`**, with no failure: the bed, the headstock with its five parts, the tailstock with its
  four, the carriage with its three, the feed with its three, the drive with its three, the spindle's pulley and its
  key. The mates that place (`on-the-seat`, `bolted-down`, `tailstock-on-the-way`, `tailstock-on-the-rail`,
  `carriage-on-the-way`, `carriage-on-the-rail`, `feed-in-the-track`, `feed-bolted-down`, `drive-on-the-end`,
  `drive-bolted`, `driven`, `pulley-home`, `key-seated`, `key-sided`, `key-home`) are all solved; the ones that close a loop or
  fasten a fixed pair again (`on-centre`, `feed-bolted-right`, `nut-on-the-carriage`, `nut-bolted`, `belted`, `keyed`)
  are `consistent`.
- The DoF ledger at the lathe's own level shows every instance with 0 left but the tailstock and the carriage, 1 each
  (along x): mobility 2. Read down through the sub-assemblies, the report names the machine, eight lines and nothing
  else; a driven freedom is counted once, at what drives it, so six are counted:

  ```
  headstock-1's spindle-1 about x by 0.5 per turn of drive-1's motor-1's rotor-1 about x   (driven)
  tailstock-1 along x
  tailstock-1's quill-1 along x
  tailstock-1's screw-1 about y                                                             (the clamp)
  carriage-1 along x, by 4 mm per turn of feed-1's screw-1 about x                          (driven)
  carriage-1's cross-slide-1 along y
  feed-1's screw-1 about x
  drive-1's motor-1's rotor-1 about x
  ```
- No pair interferes, at the home position or anywhere over the slides' travels: the carriage from x 250 (against the
  headstock) to 300 (against the tailstock), the tailstock from 400 (against the carriage) to 440 (the bed's end),
  the cross-slide over its 90 across the saddle, five places each, each a whole build (lathe_assembly
  `the_slides_swept_over_their_travels_interfere_nowhere`).
- The bill nests the headstock's, the tailstock's, the carriage's, the feed's and the drive's own bills under their
  items, the motor's two bodies within the drive's. A balloon is drawn on each of seven instances; the key, inside the
  pulley's hub, shows no edge in the views and has none.
- The sheet set, every sheet DXF headless from the one build: the lathe's GA on two A3 sheets (third angle, 1:5,
  ballooned on the first; the bill as a table on the second), drawn by the GUI's renderer as [`ga.svg`](ga.svg) and
  [`ga.pdf`](ga.pdf), and [`ga-bill.svg`](ga-bill.svg) and [`ga-bill.pdf`](ga-bill.pdf), by `cad-mcp render`; on the
  first, two balloons touch (the balloon-spacing row, Law 8). Then the headstock's, the tailstock's, the carriage's,
  the feed's, the drive's and the motor's sheets, and the parts' own drawings of the bed, the spindle and the bearing
  shell; the sub-assemblies' sheets are drawn as SVG and PDF into the release's `demos/lathe/sheets/` by
  `scripts/release.sh`. Every view, section and table lies inside its sheet's frame, clear of the title block, or the
  check refuses it (C0089).

## What to look at: the outline is the taxonomy

The outline is the design read as one tree: each instance holding its part, and each part made in a file of its own
holding that file's tree, down to the sketch elements. The bill of materials is this tree cut at the instances. To
depth 4, its instances and parts (`cad-mcp outline lathe.cad`; the views, interfaces, mates and features beneath are
left out here):

```
lathe  design  predicted
  bed-1  instance  predicted  grounded=true
    bed-1.lathe-bed  part  settled  file=bed.cad  complete=true  volume=16153665.161
  headstock-1  instance  settled  at=0,40,160  axis=0,0,1  angle=0
    headstock-1.headstock  part  settled  file=headstock.cad  complete=true  volume=7195612.182
      headstock-1.housing-1  instance  predicted  grounded=true
        headstock-1.housing-1.housing  part  settled  file=headstock-housing.cad  complete=true  volume=6027417.941
      headstock-1.shell-1  instance  settled  at=0,80,110  axis=0,1,0  angle=90
        headstock-1.shell-1.lobed-shell  part  settled  file=bearing-shell.cad  complete=true  volume=144218.833
      headstock-1.shell-2  instance  settled  at=200,80,110  axis=-0,1,-0  angle=-90
        headstock-1.shell-2.lobed-shell  part  = headstock-1.shell-1.lobed-shell
      headstock-1.spindle-1  instance  settled  at=-58,80,110  axis=0,0,1  angle=0
        headstock-1.spindle-1.lathe-spindle  part  settled  file=spindle.cad  complete=true  volume=637574.967
      headstock-1.cap-1  instance  settled  at=0,80,110  axis=-0,1,-0  angle=-90
        headstock-1.cap-1.drive-cap  part  settled  file=drive-cap.cad  complete=true  volume=97874.434
      headstock-1.cap-2  instance  settled  at=220,80,110  axis=0,1,0  angle=90
        headstock-1.cap-2.nose-cap  part  settled  file=nose-cap.cad  complete=true  volume=144307.174
  tailstock-1  instance  settled  at=420,0,140  axis=0,0,1  angle=0
    tailstock-1.tailstock  part  settled  file=tailstock.cad  complete=true  volume=3133003.814
      tailstock-1.base-1  instance  predicted  grounded=true
        tailstock-1.base-1.tailstock-base  part  settled  file=tailstock-base.cad  complete=true  volume=1290436.516
      tailstock-1.body-1  instance  settled  at=0,0,0  axis=0,0,1  angle=0
        tailstock-1.body-1.tailstock-body  part  settled  file=tailstock-body.cad  complete=true  volume=1660576.988
      tailstock-1.quill-1  instance  settled  at=0,120,130  axis=0,0,1  angle=0
        tailstock-1.quill-1.tailstock-quill  part  settled  file=tailstock-quill.cad  complete=true  volume=173193.850
      tailstock-1.screw-1  instance  settled  at=40,58,170  axis=0,0,1  angle=90
        tailstock-1.screw-1.clamp-screw  part  settled  file=tailstock-clamp.cad  complete=true  volume=8796.459
  carriage-1  instance  settled  at=280,0,140  axis=0,0,1  angle=0
    carriage-1.carriage  part  settled  file=carriage.cad  complete=true  volume=956273.086
      carriage-1.saddle-1  instance  predicted  grounded=true
        carriage-1.saddle-1.carriage-saddle  part  settled  file=carriage-saddle.cad  complete=true  volume=632922.522
      carriage-1.cross-slide-1  instance  settled  at=0,0,0  axis=0,0,1  angle=0
        carriage-1.cross-slide-1.carriage-cross-slide  part  settled  file=carriage-cross-slide.cad  complete=true  volume=143946.040
      carriage-1.tool-post-1  instance  settled  at=0,0,0  axis=0,0,1  angle=0
        carriage-1.tool-post-1.carriage-tool-post  part  settled  file=carriage-tool-post.cad  complete=true  volume=179404.524
  feed-1  instance  settled  at=0,0,0  axis=0,0,1  angle=0
    feed-1.feed  part  settled  file=feed.cad  complete=true  volume=254080.762
      feed-1.left-block-1  instance  predicted  grounded=true  at=20,120,126  axis=0,0,1  angle=0
        feed-1.left-block-1.feed-bearing-block  part  settled  file=feed-bearing-block.cad  complete=true  volume=55550.974
      feed-1.right-block-1  instance  predicted  grounded=true  at=540,120,126  axis=0,0,1  angle=0
        feed-1.right-block-1.feed-bearing-block  part  = feed-1.left-block-1.feed-bearing-block
      feed-1.screw-1  instance  settled  at=10,120,126  axis=0,0,1  angle=0
        feed-1.screw-1.feed-leadscrew  part  settled  file=feed-leadscrew.cad  complete=true  volume=110053.029
      feed-1.nut-1  instance  settled  at=320,120,126  axis=0,0,1  angle=0
        feed-1.nut-1.feed-half-nut  part  settled  file=feed-half-nut.cad  complete=true  volume=32925.785
  drive-1  instance  settled  at=0,0,0  axis=0,0,1  angle=0
    drive-1.drive  part  settled  file=drive.cad  complete=true  volume=1321247.009
      drive-1.mount-1  instance  predicted  grounded=true
        drive-1.mount-1.mount  part  settled  file=drive-mount.cad  complete=true  volume=540387.613
      drive-1.motor-1  instance  settled  at=0,120,120  axis=0,0,1  angle=0
        drive-1.motor-1.drive-motor  part  settled  file=motor.cad  complete=true  volume=741340.294
      drive-1.pulley-1  instance  settled  at=0,120,120  axis=0,0,1  angle=0
        drive-1.pulley-1.motor-pulley  part  settled  file=motor-pulley.cad  complete=true  volume=39519.102
  drive-pulley-1  instance  settled  at=0,120,270  axis=0,0,1  angle=0
    drive-pulley-1.drive-pulley  part  settled  file=drive-pulley.cad  complete=true  volume=136363.453
  key-1  instance  settled  at=0,120,270  axis=0,0,1  angle=0
    key-1.drive-key  part  settled  file=drive-key.cad  complete=true  volume=1120.000
```

The motor's two bodies are a level further down, under `drive-1.motor-1.drive-motor`.

Ask Sage for `outline` at `belted`. It is settled: the two grooves were found in one plane, x −51, facing each other.

## The facts the build reports

| Fact | Value |
| --- | --- |
| status | `built`, no failure |
| queries | none |
| mates | `on-the-seat`, `bolted-down`, `tailstock-on-the-way`, `tailstock-on-the-rail`, `carriage-on-the-way`, `carriage-on-the-rail`, `feed-in-the-track`, `feed-bolted-down`, `drive-on-the-end`, `drive-bolted`, `driven`, `pulley-home`, `key-seated`, `key-sided` and `key-home` solved; `on-centre`, `feed-bolted-right`, `nut-on-the-carriage`, `nut-bolted`, `belted` and `keyed` consistent |
| pending interfaces | none |
| headstock | at (0, 40, 160) on the seat; the spindle's drive end 58 past the bed's end; its axis 270 up |
| tailstock | at (420, 0, 140) on the rear way; its centre 130 above the way, 270 up, on the spindle's axis |
| carriage | at (280, 0, 140) on the front way; x 280 to 400, 20 clear of the tailstock; its tool's seat 118 above the way, a 12 mm tool's top at 270, the centre's height |
| feed | where it is drawn, (0, 0, 0): the leadscrew on y 120 at z 126 from x 10 to 620, its thread from 60 to 540; the half-nut at x 320 to 360 under the carriage's boss, on the thread 260 from its start |
| drive | where it is drawn, (0, 0, 0): the motor's shaft on y 120 at z 120, 150 under the spindle's; both grooves' mid-planes at x −51, their pitch circles Ø120 (the spindle's) and Ø60 (the motor's), the belt's ratio 0.5 |
| mobility | 2 at the lathe's level (`tailstock-1` along x, `carriage-1` along x); 6 read down through the sub-assemblies, eight freedoms named, the spindle and the carriage driven |
| interference | none, at home and over the slides' travels; the sub-assemblies' own pairs asked inside the lathe's build too |
| bill | lathe-bed, headstock (5 nested), tailstock (4 nested), carriage (3 nested), feed (3 nested), drive (3 nested), drive-pulley, drive-key |
| liveness | 91 resolved, 0 ambiguous, 0 lost, 0 pending |
| kernel calls | 64 of 200 |

As the build records them, which `demos/run.sh` and `cad-mcp demo` hold the build to:

```facts
example	lathe
status	built
liveness	resolved 91 ambiguous 0 lost 0 pending 0 needs-rehearsal 12
```

## Run it

```
demos/run.sh lathe
```
