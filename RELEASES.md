# Releases

<!-- draft: the owner's to edit before the tag (cad-core-020, from the receipts cad-core-012 … cad-core-020) -->

## v0.2.0 — the lathe complete (T6)

**The lathe is a machine now, not a headstock on a bed.** `examples/lathe.cad` builds `built` with no `tbd` left:
the bed; the headstock (housing, two bearing shells, spindle, two caps); the tailstock (base, body, quill, clamp
screw) on the rear way; the carriage (saddle, cross-slide, tool post) on the front way; the feed (two bearing blocks,
the Tr16x4 leadscrew, the half-nut) in the track; the drive (mount, a supplier's two-body motor, its pulley) on the
bed's end; and the spindle's pulley, pressed on and keyed. Every mate that places is solved; every mate that closes a
loop is verified where the tree placed it, and all are consistent.

- **Mobility, proven and named.** 2 at the lathe's level (the tailstock and the carriage, each along x); read down
  through the sub-assemblies, eight freedoms and nothing else, two of them driven: the spindle by the belt at 0.5 a
  turn of the motor's rotor, the carriage by the leadscrew at 4 mm a turn.
- **Nothing interferes,** at home or anywhere over the slides' travels (five places each, each a whole build), and a
  sub-assembly's own pairs are asked inside the lathe's build too.
- **The sheet set:** the lathe's GA (A3, third angle, 1:5, a balloon on each of seven instances, the bill nested by
  sub-assembly) and the headstock's, tailstock's, carriage's, feed's, drive's and motor's sheets, and the bed's,
  spindle's and bearing shell's own drawings: eleven sheets (the GA's bill on a second), DXF headless from the one build, every dimension read back.
  Angles (the dovetail's 63.43°) and thread callouts (`Tr16x4`) are dimensioned. `cad-mcp render <design> --sheet
  <name> --out <path>` draws a sheet as SVG and PDF by the GUI's renderer; the GA is the README's picture.
- **The board predicts more.** Register v0.5's three rows landed: a bore turned end to end through a pad, the bolt
  holes beside it, a keyway from a hub's bore. 290 of the examples' 406 steps are predicted before FreeCAD is asked (the register counts every example's steps; the tests' own corpus reads 189 of 248);
  the kernel agrees with each. Appendix B carries the rows.

### Joint rows ruled (the joint reader, no word added)

| Row | Joint | Ruled |
| --- | --- | --- |
| two face-on-face mates whose normals cross (a tongue in a track) | prismatic (5), along the line the planes meet in | 2026-10-25, cad-core-012 |
| a journal-in-bore with a face parallel to the axis (a key on a flat) | prismatic (5), along the axis | 2026-10-25, cad-core-012 |
| a journal-in-bore, both threaded | helical (5), the turn coupled to the travel by the lead | 2026-10-25, T6.3 entry |
| two faces carrying pitch circles, closing a loop | belt: removes nothing, never places, couples the turns by the ratio | 2026-10-26, cad-core-015 |
| three face-on-face mates in a corner (a key in its keyway) | fixed (6) | T6.4 |
| `pressed` with a face on a shoulder | fixed (6), placed along the axis by the face | 2026-10-26, cad-core-017 |

### The words that moved

**None.** The lexicon is 80 words at v0.1.0 and at v0.2.0. Three signatures were widened by the owner's ruled pack
edits: `expose` takes a datum plane as a site and a `:thread` designation; `dimension` takes one interface in a view;
`section-view` cuts through an instance's interface in a view of the assembly.

### The test economy

check-item, the gate before every receipt: **~850 s → 51 s** warm (cad-te-001: one release profile, the impact map,
the content-addressed run store), then 49 s and 54 s through T6.4 and T6.5. With the store off while its assembly key
was wrong (cad-core-017, 805 s), and back on once the key took the linked documents' digests (cad-core-018): 58 s and
71 s. Conformance's FreeCAD time for every example: 122 s → 0.9 s warm.

### Carried to T7 (explicit gaps, Law 8)

The V&S's [explicit gaps table](docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md#explicit-gaps-law-8)
is the full list. Carried from T6: three selector cases read Ambiguous (a pad's side partly fused with another's; a
pad from a face sketch with a selector on it; a hole's walls cut in two by a later pocket), edge-on circles in a
general view, `walls-of` on two equal coaxial holes, a cone face as an axis's round, a bolt layout of one, and the
groove, `through`-pocket, fused-face and mirror cases. Ruled for T7's items: an assembly-level cut (`machined`), a
dowel pair, a locked freedom, a frame on an assembly, mass and centre of mass, gears, envelopes on made parts, design
values shared across files (`let`), variants, and drawing annotation (finish, datum letters, notes, detail views).

### Tested with

FreeCAD 1.1.4 (OCCT 7.8.1) on macOS 27 (arm64) only; FreeCAD 26.3 is not installed, and `FREECAD_NEXT` is the hook
that compares it when it is. The gate's result at the tag is the owner's to write into the release's own notes
(`scripts/release.sh`).

## v0.1.0

The first release (`357a143`, 2026-10-24): the plate, the spindle housing and its drawing, the headstock mated, the
lathe begun top-down with `tbd` sub-assemblies, the six demos, and `cad-mcp` for Zed.
