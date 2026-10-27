<!-- draft (cad-core-020): the forum post for the owner to edit and post (docs/forum-post.md is the owner's).
     Every sentence below is the session's; the quoted line is the owner's, from the V&S of 2026-10-26. -->

# cad-engine v0.2.0: a centre lathe drawn from source, with FreeCAD as the engine

> decouple the CAD engine from the designer / draughtsman — the CAD engine becomes a commodity, like AI code-language
> targets are: Rust or Java, pick the best one.

cad-engine is a small, checked language for mechanical design, with a Rust runtime that drives FreeCAD headless. A
part, an assembly and its drawings are a text file in git. An AI agent in Zed (or you) writes the moves; the runtime
checks each one, predicts what it will make, and only then asks FreeCAD to build it. Every fact FreeCAD reports is
held against the prediction, and a step the runtime cannot predict is named beforehand and asked of FreeCAD, never
assumed.

**What v0.2.0 does:** a centre lathe, complete. Bed, headstock, tailstock, carriage, feed and drive, each a
sub-assembly in its own file, mated by their interfaces. The build answers `built`, and the mobility report names the
machine's eight freedoms and nothing else: the spindle turned by the belt at half the motor's speed, the carriage
moved by the leadscrew at 4 mm a turn. Nothing interferes anywhere over the slides' travels. The sheet set is eleven
TechDraw drawings, dimensioned, ballooned, with the bill nested by sub-assembly, every dimension read back from
TechDraw and checked against what the source says it should be.

[the GA: demos/lathe/ga.svg]

**What FreeCAD users might care about:**

- The output is an ordinary FreeCAD document: PartDesign bodies, App links, TechDraw pages. Open it and go on by
  hand.
- The language never names FreeCAD. Only two crates do, so a FreeCAD version change moves the mappings, not the
  words; every example is a conformance test that records FreeCAD's facts per version.
- Assembly joints are solved in Rust, not by the Assembly workbench, and lowered to placements.
- What it cannot do is a table, not a surprise: gears, surface finish, GD&T, mass and more are listed as explicit
  gaps.

Tested on FreeCAD 1.1.4 (OCCT 7.8.1) on macOS arm64 only. MIT or Apache-2.0; it runs `freecadcmd` as a separate
program and does not link FreeCAD.

Repository, README and the lathe demo: <!-- the owner: the link -->
