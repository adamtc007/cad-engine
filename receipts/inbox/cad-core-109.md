# Receipt: cad-core-109 — the "not stated" line; a datum inside another part; and what is left of the nested reader (build)

## ID

cad-core-109, row T9.7. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-108"; and "Rulings on cad-core-105", "Rulings on cad-core-102 and its R2", "Rulings on cad-core-103". Branch `main`. HEAD before: 2869ceb.

**All seven slices built. No stop condition met.**

| commit | slice |
| --- | --- |
| 0307baf | S1, the "not stated" line; the frozen record re-taken |
| 89419a0 | S2, a datum inside another part |
| e7abc81 | S3, the nested print as ruled |
| 1f83367 | S4, `:rests-on` inherited by path |
| c73a29a | S5, `:serves` |
| 7dbb3e8 | S6, `--trail` |
| b85c6c5 | S7, `:carried` renamed `:driven` |
| (this receipt) | |

**The build that has it:** `main` at b85c6c5. Every print below is from `check_brief` built from that tree in the test-release profile.

**check-item green; not pushed.** `scripts/check-item.sh` ran once, at b85c6c5: green, **153 s** (check-all 120 s, conformance 28 s). 1,473 test results passed, 0 failed, 63 ignored (cad-core-108: 1,460 and 64; the held test is no longer ignored). Conformance: t6 53 examples, toolroom 49, proa 18; 0 facts differ from 1.1.4. **Three commits not mine lie under mine on `main`**: d762c02 and 4bccf9c (the owner on the proa's V&S) and f2f3abd (the receipt `proa-vs-audit-v0.38`), all landed between S2 and S3. Under rule 19 and the prompt, I leave the push to the ruler.

**The stop conditions, each checked.**
- **A frozen brief's report changes only in the ruled line.** Each frozen brief gains exactly one line, and no other line differs (S1, below).
- **The layout starts from an inner part with no box moving.** S2's figures are below.
- **No proa design, lathe brief or committed domain, printed nested in memory and read back, gives a different statement or verdict.** All seven files (both proa designs, the lathe's brief, `domains/proa_v1.cad` and `proa_v2.cad`, both frozen briefs) were measured on copies in `/tmp`. Printed nested, then printed flat again, each gives the same statements as written. The only lines missing are `:rests-on` values the nested print leaves out because they are inherited (S4). Every `--rests-on <section>` list and `--rests-on nothing` gives the same lines as the flat brief's. The reports read back with the same words in every line. In the 39 footer, 11 lines list names in another order within the line; in the 20 footer, 1 line does. "Not a different verdict", ruled on cad-core-105; see open question 1.
- **Read flat, no file reads differently except in the ruled line.** I compared the start-of-session build (2869ceb) with the final build on the same copies, the owner's files being unchanged during the session (hashes taken at start and end). The tables:
  - every report of a brief that lays out boxes differs by exactly one line, the "not stated" line;
  - both domains' reports are identical;
  - `--rests-on nothing`, `--chosen` and the four `--against` reports are identical;
  - every `--rests-on <section>` list is identical: 28 sections asked of the 39 footer, 30 of the 20 footer, 8 of the frozen proa brief. No "rests on" count changed, because every statement in these files names its own sections or falls under the design's own part.
- **No recorded fact of any corpus differs** (conformance above).
- **No word or slot was needed beyond those ruled:** `:serves`, `:driven` and `--trail`.

## Done

### S1, the "not stated" line (0307baf)

- **The reader.** `brief.rs`'s `said` now gives the ruled line for `Ok((p, false))`: `laid out from  <part>, the first sized part written: no `:datum` is stated`. cad-core-108's held test, `with_no_datum_the_report_names_the_starting_part`, is un-ignored. I saw it red before the change and green after.
- **Two test assertions follow the ruling.** `brief_datum.rs`'s "no datum" test asked that no `laid out from` line be printed; it now asks that no datum be named. `conceptual_brief.rs`'s `SMALL_PRINTED`, the whole report of a small brief, gains the line.
- **The frozen record, re-taken.** Each frozen brief's report gains one line, before its first `boxes,` block. No other line differs from the report at 2869ceb.

  `examples/proa/proa-brief.cad`, report lines 49 to 51 (line 50 the new one):
  ```
  sources  of 41 statements, 41 rest on the V&S, 18 hold something chosen, 0 say neither
  laid out from  proa.hulls.main-hull, the first sized part written: no `:datum` is stated
  boxes, sailing, taking proa.beams.main-beam.one-piece
  ```
  `crates/cad-vocab/tests/toolroom-lathe-brief.cad`, report lines 53 to 55 (line 54 the new one):
  ```
  sources  of 58 statements, 0 rest on the V&S, 0 hold something chosen, 58 say neither
  laid out from  toolroom-lathe.bed, the first sized part written: no `:datum` is stated
  boxes, turning, taking toolroom-lathe.articulated-holder.single-tilt
  ```
  (Line numbers count from the report's first line, with the timing line on stderr. cad-core-108 gave 51 and 55 for the same place.)
- The owner's files gain the same one line: `briefs/proa.cad` (`proa.main-hull.main-hull.skin`), `briefs/proa-20.cad` (`proa-20.ama.ama`), `briefs/toolroom-lathe.cad` (`toolroom-lathe.bed`).

### S2, a datum inside another part (89419a0)

- **The rule** (`boxes.rs`, the start of the layout). A datum that lies inside another part, by an `:inside` landing in the state, is not stood at the origin. It stands where the part it lies inside would put it, that part standing as the first box does; the same holds outward through each `:inside` landing in turn. The layout then floods from the datum, and the outer part is placed from it by the same landing read the other way. So every box stands where it does with the outer part as the start. A datum not inside anything stands as before.
- **The fixture** (`brief_datum.rs`): a hull, its skin, its spine landed `:inside` the skin on its bottom at 0 0, and a floor beam bolted across the top of the spine 1500 mm forward of its middle. A floor beam is a thing that could be made; its box meets the skin's, as a floor inside a hull does, so the report notes the overlap in every layout alike. The skin is 11900 × 2440 × 1890, the spine 11500 × 300 × 1080, the beam 300 × 2000 × 200.

  | | skin first, no datum | spine the datum | spine the datum, beam written first |
  | --- | --- | --- | --- |
  | start | `boat.hull.skin`, first sized part | `boat.hull.spine`, the datum | `boat.hull.spine`, the datum |
  | skin | x 0..11900 y 0..2440 z 0..1890 | the same | the same |
  | spine | x 200..11700 y 1070..1370 z 0..1080 | the same | the same |
  | floor beam | x 7300..7600 y 220..2220 z 1080..1280 | the same | the same |
  | `places` | spine-in-hull: the spine | spine-in-hull: **the skin** | spine-in-hull: the skin |

  Before the change, the spine-datum brief put the spine at x 0..11500 y 0..300 and the skin at x −200..11700 y −1070..1370: that was red.
- **`brief_inside.rs`**: the spine off centre (`:at 100 mm 50 mm`), with and without the datum. Both give skin x 0..11900 y 0..2440 z 0..1890 and spine x 300..11800 y 1120..1420 z 0..1080.
- **Measured on a copy of the 39 footer, the owner's file unwritten.** I added an `:inside :on bottom :at 0 mm 0 mm` landing to `spine-in-hull` and `:datum` on the spine. All 71 box lines over its states then match the skin-first layout of the same copy. The differences are the start's name in the `laid out from` and "no connection … reaches it from" lines, and the `places` line of `spine-in-hull`, which now places the skin. The owner's designs still give `spine-in-hull` no landing (the finding on cad-core-108); that is theirs to write.

### S3, the nested print as ruled (e7abc81)

- **The rule** (`nested.rs`, `arrange`).
  - **Where a `:datum` is stated:** as cad-core-105 built it.
  - **Where none is:** the engine's own check names the part the layout starts from in each arrangement (`Arrangement::ground`), and the parts and assemblies with a box of their own (`boxes::sized`, which shares `own_extent` with the layout).
  - **Each sibling set** keeps the sibling that holds the starting part before every sibling that is or holds a sized part.
  - **Where a reference would force such a sibling first,** the latest-written line inside the starting part's sibling that names that maker is printed after, at the margin, with its path from the product. The print says so on stderr: "it cannot follow its maker without moving `<part>`, where the layout starts, from first among the sized parts (no `:datum` is stated)".
- **The fixture** `tests/nested/start.cad` is cad-core-105's halt case, as the 20 footer has it.
  - The main hull is `?` long. The float is the first sized part written.
  - The float's requirement is written last, naming the state `in` of the arm, a later module.
  - Before the change, the print put the arm first, and the read-back started from the arm's beam: beam x 0..2400, float x 2400..6400 (red).
  - Now the float keeps its place and the requirement goes to the margin. The read-back gives the same statements and the same report, line for line as a set. The float hull is at x 0..4000 and the beam at x −2400..0, as written flat.
- **A second test:** with `:datum` on the float hull, the print orders as cad-core-105 did (the arm first), and reads back to the same report.
- **The 20 footer:**
  - Its print now lifts one line, the ama's `:clear-of … :when folded`.
  - It reads back from `proa-20.ama.ama`, as flat.
  - At S2's build its read-back started from `proa-20.beam.folding.pod-beam` (x 0..1250, length met at 1250 mm), cad-core-105's halt.
  - Its verdicts are below.
- **The 39 footer:** its print is unchanged from cad-core-105, apart from the `:rests-on` left out under S4. It starts from `proa.main-hull.main-hull.skin`, written first, so nothing is lifted.

### S4, `:rests-on` inherited by path (1f83367)

- **The reader** (`brief.rs`, `inherited`). A statement that names no section rests on what the nearest thing its path is under rests on: a `define`, or a joining connection for that connection's own lines. "What it rests on" is that thing's own sections where it names them, else what that thing inherits in turn. The product's own part comes after, as before. This holds in both forms, because the nested reader gives each statement its full path.
  - `Source::sections` serves `rests`, `rests_on` and `resting_on`.
  - The "sections not found" check still reads only what is written.
- **The printer** (`nested.rs`) leaves out a `:rests-on` that says exactly what the statement would inherit by its path.
- **The pack**: the `:rests-on` note says the rule. It is in neither appendix; both `--check` current.
- **Tests:** in `nested.rs`, on the fixture `tests/nested/rests.cad` (a hull, a mast step, a rig module with a mast and a sail).
  - The mast and its heel rest on the rig's 4, the luff on the sail's 4.2, and the step's position line on its connection's 4.1. The joining connection of the luff rests on nothing.
  - Nested, four `:rests-on` are printed and the hull's interface's repeated "3" is left out.
  - Read back, every list and the report are as flat.
- **Two existing assertions follow the rule** (`conceptual_brief.rs`): a float under a module resting on "3, 4.1" now rests on it too. The count becomes 6 statements, 5 resting, and the 4.1 list gains the float.
- **`the_frozen_briefs_read_the_same_nested` changed.** It compares statements less `:rests-on`, and adds every `--rests-on` list compared line for line as a set.
- **What the print leaves out**, as statements carrying `:rests-on`, written flat against printed nested: the 39 footer 149 and 119; the 20 footer 150 and 122; `domains/proa_v2.cad` 44 and 32; the frozen proa brief 41 and 30.

### S5, `:serves` (c73a29a)

- **The slot.** `(serves names)` on `define` and on `connect` (the pack), read like `:crosses`.
- **Refused** (each tested):
  - on anything but an interface's `define` or the line that makes a connection;
  - on a joint ("a joint is intent, and no one's means");
  - naming anything that is not a joint declared above it;
  - naming one twice.
- **The derivation** (`movement.rs`).
  - A means that says the joints it serves, on its making line or on either side's interface, is a means of those joints only. It counts for a joint only where it also lies on a way between that joint's parts.
  - A means that says nothing is found by its ends, as before.
  - A means that names a joint while lying on no way between its parts is reported in that joint's movement block, every state, and is not counted: `    serves      `proa.beam-root` says it serves `proa.beam-fold`, and lies on no way from `proa.beam.folding.ama-beam` to `proa.beam.folding.pod-beam`: not counted`.
- **The nested print** now counts a joining connection's own first end, its subject, as a reference, as its `:to` already was. Before `:serves`, no print needed this. Now an interface that serves a joint of its own part (`box.first-gear.faces :serves box.first-on-shaft`, whose joint names `box.first-gear.bore`) is a ring. Its line goes to the margin, as ruled for rings. No owner file's print changed.
- **Tests** (`brief_movement.rs`), all seen red first, when `:serves` was no slot:
  - F1, F4 and F6 with each means' joints stated, F6's dogs serving two joints, read the same movement as without, state by state, line for line. Nested and read back, they read the same lines.
  - F6 with the first dogs said to serve only the second gear: the first gear, though its dogs are engaged, is "found free: not met, it is meant to be held here". The derivation takes what is said.
  - F1 with a hull and a pod-beam root said to serve the fold: the contradiction line, and F1's verdicts unchanged.
  - The four refusals.
- **Appendices F and G** regenerated: the signatures, the slot lists, "`define :serves`: never used", "`connect :serves`: never used".

### S6, `--trail` (7dbb3e8)

- **`scripts/check-brief.sh <brief> --trail <path>`**, through `Asking::Trail`. It prints the node or connection at the path, then each thing its path is under, up to the module whose `:provides` ends it, or the product for a connection.
- **Each step** has its line and its sections: said; inherited, "by its path from `<encloser>`"; "the design's own part"; or "nothing said".
- **What it serves**, on the step asked and on any step that says it:
  - "as said";
  - "found by its ends", the joints whose means it is;
  - "a joint, intent: no one's means";
  - for a connection, "serves no joint found".
- A path the brief does not have is said so.
- **On a drawn design**, the script gives `--trail` to `check_brief`, not to `brief_list`.
- **Public surface.** One variant, `Asking::Trail(String)`. The baseline `public-api/cad-vocab.txt` gains that line. The function count is 123/123, unchanged; the budget line is unchanged (Deviation 3).
- **Tests** (`brief_movement.rs`): F1 with its `:serves` and `:rests-on "27"` on the module and `"27.8"` on the folding alternative. An interface's trail is checked in full; a connection's says "as said" and "found by its ends"; a joint is intent; an unknown path is said so.

### S7, `:driven` (b85c6c5)

- **`:carried` renamed `:driven`** in:
  - the pack: the slot, the note and the gloss (the note says it was `:carried`);
  - the reader: the key and the field, on the draft and the freedom;
  - the fixtures: F5 and F6, flat and nested;
  - the reports: the freedom line ", driven"; the joint's line "; driven: drive", was "; carries drive"; the refusals: "a freedom is held, set or driven", "a freedom driven is driven in every state", "a freedom driven is not held", "… are defined under it, not driven: …; say one is driven (`require … :driven`)".
- **`:carried-by` is a different slot** and is untouched.
- **Red first.** I wrote the code first by mistake. I then stashed it, renamed the fixtures and the tests' expectations, saw 10 tests red on the old code, and restored the code: green.
- **No owner file, frozen brief or example says `:carried`.** Every owner-file output is byte for byte S5's.
- **Appendices F and G** regenerated.

## The 20 footer: its verdicts read back beside its flat ones

`briefs/proa-20.cad` was printed nested by the engine at b85c6c5 and read back from a copy of the tree. Flat, the layout starts from `proa-20.ama.ama, the first sized part written: no `:datum` is stated`; read back, it starts from the same part. For each state below, the lines of its boxes, requirements and movement blocks are the same in both, as a set:

| state | boxes placed | limits met so far | requirements met / not met / not yet testable | not placed | flat = read back |
|---|---|---|---|---|---|
| sailing | proa-20.ama.ama x 0..4300 | length 4300 mm | 1 / 0 / 10 | 40 | yes |
| folding | proa-20.ama.ama x 0..4300 | length 4300 mm | 0 / 0 / 10 | 40 | yes |
| aground | proa-20.ama.ama x 0..4300 | length 4300 mm | 0 / 0 / 10 | 35 | yes |
| raft | proa-20.ama.ama x 0..4300 | length 4300 mm | 0 / 0 / 10 | 35 | yes |
| deployed | proa-20.ama.ama x 0..4300 | length 4300 mm | 0 / 0 / 10 | 40 | yes |
| folded | proa-20.ama.ama x 0..4300 | length 4300 mm; width 500 mm | 0 / 0 / 11 | 39 | yes |
| first-bow | proa-20.ama.ama x 0..4300 | length 4300 mm | 0 / 0 / 10 | 40 | yes |
| second-bow | proa-20.ama.ama x 0..4300 | length 4300 mm | 0 / 0 / 10 | 40 | yes |
| neutral | proa-20.ama.ama x 0..4300 | length 4300 mm | 0 / 0 / 10 | 40 | yes |

Each state takes `proa-20.beam.folding, proa-20.foils.form.wing, proa-20.foils.drive.pull-pull-loop, proa-20.foils.lift-reading.stanchion-gauges`.

**Every line's words are the same.**
- 93 lines stand in another place: requirements listed where they now sit, and the tree's and the modules' lines.
- One line lists names in another order: the domain comparison's "its own" requirements, the moved requirement last.
- The `met` line in sailing reads the same in both: `require proa-20.ama.ama :locked-to proa-20.main-hull.main-hull :when sailing …: nothing between them is free to move in this state`.

**The one line lifted**, on stderr: `require proa-20.ama.ama: printed after, at the margin outside `proa-20.ama.ama`, with its path from the product: it names `proa-20.beam.folding.folded`, and it cannot follow its maker without moving `proa-20.ama.ama`, where the layout starts, from first among the sized parts (no `:datum` is stated)`.

**For contrast, cad-core-105's halt as S2's build still read it back:**
```
laid out from  proa-20.beam.folding.pod-beam, the first sized part written: no `:datum` is stated
  proa-20.beam.folding.pod-beam  x 0..1250  y 0..780  z 0..250
  met so far        limit proa-20.external-envelope.length :at-most 6100 mm: 1250 mm
```

## `--trail`, as printed

From a copy of the 39 footer (the owner's file unwritten), at b85c6c5. The 39 footer states no joint yet, so nothing in it serves one. Its interfaces' trails then have no serves clause (Open question 3):
```
trail  proa.beam.folding.pod-beam.beam-sockets
  interface    proa.beam.folding.pod-beam.beam-sockets, line 141: rests on 27.8, 28.3
  part         proa.beam.folding.pod-beam, line 120: rests on 27.8, 28.3
  alternative  proa.beam.folding, line 116: rests on 23.3, 27.8
  module       proa.beam, line 115: provides "joins the ama to the main hull"; rests on 23.3, 27.8
trail  proa.spine-in-hull
  connection   proa.spine-in-hull, line 292: rests on 27.2; serves no joint found
  product      proa
```

From F1 (`tests/movement/f1_folding_beam.cad`) with its means' `:serves` and the module's and the alternative's `:rests-on` said, as `brief_movement.rs` has it:
```
trail  proa.beam.folding.pod-beam.sockets
  interface    proa.beam.folding.pod-beam.sockets, line 19: rests on 27.8, by its path from `proa.beam.folding`; serves `proa.beam-fold`, as said
  part         proa.beam.folding.pod-beam, line 6: rests on 27.8, by its path from `proa.beam.folding`
  alternative  proa.beam.folding, line 5: rests on 27.8
  module       proa.beam, line 4: provides "holds the ama to the hull"; rests on 27
trail  proa.fold-clamps
  connection   proa.fold-clamps, line 24: rests on nothing said; serves `proa.beam-fold`, as said
  product      proa
trail  proa.fold-linkage
  connection   proa.fold-linkage, line 29: rests on nothing said; serves `proa.beam-fold`, found by its ends
  product      proa
trail  proa.beam-fold
  connection   proa.beam-fold, line 13: rests on nothing said; a joint, intent: no one's means
  product      proa
```

## `:serves` and `:driven`, each read aloud

The build that has them: `main` at b85c6c5.

**`:serves`**
- `connect box.clutch.first-dogs :to box.first-gear.dogs :as first-dogs :serves box.select box.first-on-shaft`: "Connect the clutch's first dogs to the first gear's dogs, as the first dogs; they serve the selector and the first gear on its shaft."
- `define box.first-gear.faces :kind interface :offers face :off 2 :about length :serves box.first-on-shaft`: "Define the first gear's faces, an interface offering a face, two off, about its length; they serve the first gear on its shaft."
- `connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave :serves rig.hoist`: "Connect the halyard's run to the mast's sheave, as the halyard sheave; it serves the hoist."

**`:driven`**
- `require shafts.cardan.drive :driven`: "Require the cardan's drive to be driven: the joint takes it and passes it on."
- `require box.select.drive :driven`: "Require the selector's drive to be driven."
- `(define drive :kind freedom :about length (require :driven))`, nested in the selector: "Define its drive, a freedom about the shaft's length, driven."

As the report says it (F6, when first):
```
  joint       box.select, box.clutch.splines to box.shaft.splines, spline in spline: leaves 1 freedom, travel, along the shaft's length (+ toward its right), in steps; driven: drive
    drive       a freedom about the shaft's length, driven; found taken
    met         require box.select.drive :driven: found taken
```

## The 39 footer printed nested by the engine, in full

`scripts/check-brief.sh briefs/proa.cad --print nested`, at b85c6c5, the owner's file as it stands at the session's end (unchanged from its start). Read back from a copy of the tree, it gives:
- the same statements, less 30 `:rests-on` values left out as inherited (149 statements carry one flat, 119 nested);
- every `--rests-on` list the same;
- the same report words. 11 lines list names in another order within the line: the envelope's "not yet in: …" in 9 states, with `proa.ama.ama` after the beam's parts, and the domain comparison's two "its own" lines. 146 lines stand in another place.

The layout starts from `proa.main-hull.main-hull.skin` either way, and nothing is lifted to the margin.

```
\ The proa's conceptual brief (T8.8, cad-core-050), the 39 footer, after
\ EOP-VS-PROA-001 v0.38 (first drawn from v0.24 sections 1 to 6, the delta
\ from v0.19 worked through with the owner, 2026-12-15; the main assemblies,
\ their interfaces and parts, owner, 2026-12-15 18:06Z, now in 27.2 and 24). Checked by itself, with no kernel:
\     scripts/check-brief.sh briefs/proa.cad
\ Outside examples/ and every corpus: nothing here is built.
\
\ The frame: x along the hull, y across it towards the ama (back), z up from
\ the hull's bottom. Each statement says where it comes from (cad-core-056):
\ :rests-on, the sections of the V&S it rests on; :chosen, what was chosen
\ that the V&S does not give, and why. Ask what rests on a section:
\     scripts/check-brief.sh briefs/proa.cad --rests-on 27.8

define proa :kind product :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.38.md" :domain "../domains/proa_v2.cad" :rests-on "27, 28"

\ Sailing (the ama's beam down on its four sockets on the pod beam, locked),
\ folding (the sockets let go, the fold linkage carrying the ama's beam up
\ and under), folded (afloat, the ama on its side under the pod beam's end).
\ Aground (boards and foils raised, nothing below the hull bottoms) and
\ raft (storm survival: deployed and locked, boards and foils up).
(define sailing :kind state :rests-on "22")
(define folding :kind state :rests-on "27.8")
(define aground :kind state :rests-on "27.6")
(define raft :kind state :rests-on "22, 23.7")

\ The modules (cad-core-055; the owner's rulings of 2026-12-03): each groups
\ assemblies under the capability it provides, said on it once; its public
\ side is what crosses it. The V&S is the overarching intent; each :provides
\ is the headline of what that intent needs, resting on the V&S's sections.
\ Since v0.24 (owner, 2026-12-15 18:06Z) the modules follow the main
\ assemblies of V&S 27.2: the main hull with its skeleton (S) inside it,
\ whose interfaces set the layout (owner, 2026-12-16 13:59Z: spine first is
\ how the main hull is designed to be manufactured);
\ the ama and its folding beam (A), landing on the pod beam's sockets; the
\ skins (K), landed on the frames; and the removable parts (R), grouped as
\ the rig, the boards and the foils. What crosses a module is an interface
\ of V&S 24.
\
\ The interfaces of V&S 24 are said on their own parts and clicked
\ (cad-core-070, 2026-12-15): `define <part>.<name> :kind interface` on each
\ side, then `connect <interface> :to <interface>`. Each pair carries the
\ old landing's place, so the boxes are as before. Four joins stay landings
\ or words: the fold linkage and the ama's stow, whose folded pictures are
\ open (Q60) and whose turn's sign wants the owner's eye; the shrouds, which
\ have no face; and the spine, end tubes and skin landings, which stand
\ inside the hull's box. What the other capabilities join (the beam root,
\ the stays' points, the dagger cassettes, the foil sockets) is said on the
\ main hull, as the domain has it; each :chosen says which inner part
\ carries it (owner, 2026-12-16 12:59Z, 13:03Z and 13:59Z). The beam is
\ still a beam, joined to it; the mast step is on the pod beam's root.
\ The common foil and drive socket (ruled 16:09Z) will carry power as well
\ as load; said so on the hull's side, the foil's leg, carrying load only,
\ does not match, so both sides say load until that is settled.
\ The foil sockets are tapers (owner, 2026-12-15 19:47Z): R8-like deep
\ cones, not the beam sockets' camlock faceplates; the cone is the seat and
\ a drawbar pulls the leg's taper into it (owner, 19:49Z). The socket is a
\ spindle that turns in its housing, as a milling machine's does: an
\ azimuth drive is steered by turning it, a foil is turned half a turn at a
\ shunt and locked; so every foil socket allows a turn about z, and a
\ socket's own housing, bearings and lock are the skeleton's. The cone's
\ size and angle open (V&S 32, point 17).
\ For the foils this is superseded (owner, 2026-12-16 14:26Z, V&S 27.10):
\ the stanchions are fixed in their sockets and the foil sockets allow no
\ turn; the wing turns in its tip bearings instead.
\
\ The main hull: its skins and form, and inside them the skeleton that
\ carries every load (owner, 2026-12-16 13:59Z: "spine first is how the
\ main hull (a generic proa domain assembly) is designed to be
\ manufactured"). The skins are first, so the hull is the ground.
(define main-hull :kind module :provides "carries the rig, the crew and the helm; double-ended, either end the bow in turn; its skeleton carries every load to the spine, and its interfaces set the layout" :rests-on "20, 23.1, 27.2"

  \ The skins: lee side at y 0, its windward edge at the flare at 2440;
  \ keel at z 0, the loaded waterline at 540, deck at 1080, cabin roof at
  \ 1890; the centreline at y 710.
  (define main-hull :kind assembly :rests-on "23.1, 25.1, 27.2" :chosen "an assembly, as the domain has it (v2): the main hull is a generic proa domain assembly (owner, 2026-12-16 13:59Z); its skin and its spine are inside it"
    (define skin :kind part :envelope 11900 mm 2440 mm 1890 mm :rests-on "25.1, 28.2, 28.3" :chosen "the hull skin, the box the main hull was as a part; first, so the ground")

    \ The skeleton: the spine, end to end, carries the bending, every
    \ concentrated load and the torsion; the skin's torsion is a bonus, not
    \ counted on (owner, 2026-12-16 13:26Z to 13:29Z). The spine, the frames
    \ and the end tubes stand inside the hull's box, which a landing on a face
    \ cannot say, so they are not placed; what lands on the hull is carried
    \ through to them, as each :chosen says.
    (define spine :kind part :envelope 11500 mm 300 mm 1080 mm :rests-on "27.2, 28.3"
      (require :needs loads :says "the skeleton carries the bending, the torsion and every concentrated load without the skin; the skin's torsional stiffness is a bonus, not counted on" :rests-on "27.2"))
    (define collar-bolt-ropes :kind interface :offers face (on front :at 0 mm -15 mm) (off 2 :spaced 3500 mm :along length) :crosses load :rests-on "27.4")
    (define beam-root :kind interface :offers face (on back :at 0 mm 645 mm) :crosses load :rests-on "20, 23.3, 27.2, 27.8" :chosen "carried by the spine: the pod beam's root runs on across the hull to it (owner, 2026-12-16 12:59Z and 13:03Z: the beam's interface is the skeleton's; 13:59Z: the skeleton is the main hull's). On the hull's back at z 1590, the middle of the pod beam's depth, 1340 to 1840: above the spine's top at 1080, so how the root reaches the spine is not said.")
    (define dagger-cassettes :kind interface :offers face (on bottom :at 0 mm -360 mm) (off 2 :spaced 5200 mm :along length) (allows slide :about z) :crosses load :rests-on "27.2, 27.9, 28.3" :chosen "carried by the skeleton, bonded beside the spine's web (owner, 2026-12-16 12:59Z: the dagger board cassettes are the skeleton's).")
    (define fore-foil-sockets :kind interface :offers taper (on bottom :at 2900 mm -510 mm) (off 2 :spaced ? mm :along width) :crosses load :rests-on "27.10, 28.3" :chosen "a pair, one each side of the hull's centreline, through the bottom to the fore end-foil frame, which carries them (owner, 2026-12-16 13:03Z and 14:06Z: hull sockets through to ring frames, the load into the skeleton); the stanchions fixed in them (14:26Z); their spacing open.")
    (define mid-foil-sockets :kind interface :offers taper (on bottom :at 0 mm -510 mm) (off 2 :spaced ? mm :along width) :crosses load :rests-on "27.10, 28.3" :chosen "a pair, one each side of the hull's centreline, through the bottom to the lifting-foil frame, which carries them (owner, 2026-12-16 13:03Z and 14:06Z: hull sockets through to ring frames, the load into the skeleton); the stanchions fixed in them (14:26Z); their spacing open.")
    (define aft-foil-sockets :kind interface :offers taper (on bottom :at -2900 mm -510 mm) (off 2 :spaced ? mm :along width) :crosses load :rests-on "27.10, 28.3" :chosen "a pair, one each side of the hull's centreline, through the bottom to the aft end-foil frame, which carries them (owner, 2026-12-16 13:03Z and 14:06Z: hull sockets through to ring frames, the load into the skeleton); the stanchions fixed in them (14:26Z); their spacing open."))
  \ The ring frames, to take the hull skins: about 3 ft apart for now (owner,
  \ 2026-12-16 13:03Z); how many is not said.
  (define ring-frame :kind part :envelope ? ? ? (off ? :spaced 914 mm :along length) :rests-on "27.2" :chosen "about 3 ft (914) apart, for now (owner, 2026-12-16 13:03Z).")
  \ The foil stations' ring frames: each carries its station's pair of
  \ sockets, one each side of the spine's web (owner, 2026-12-16 13:03Z and
  \ 14:06Z: "hull sockets - through to ring frames").
  (define lifting-foil-frame :kind part :envelope ? ? ? :rests-on "27.2, 27.10" :chosen "the ring frame at the lifting foil's station, amidships (owner, 2026-12-16 13:03Z: the sockets on the skeleton and its ring frames).")
  (define end-foil-frame :kind part :envelope ? ? ? (off 2 :spaced 5800 mm :along length) :rests-on "27.2, 27.10, 28.3" :chosen "the ring frames at the fore and aft foils' stations, x = ±2900 (owner, 2026-12-16 13:03Z).")

  \ The end tubes, structure and buoyancy (V&S 27.2, the end tube row): in each
  \ end a sleeping pod above a sealed stowage tube. Not placed, for the
  \ spine's reason; where they stand is said in words.
  (define sleeping-pod :kind part :envelope 2000 mm 800 mm 550 mm (off 2 :spaced 7370 mm :along length) :rests-on "27.2, 28.5" :chosen "2 m long as ruled; 800 wide at the head and 550 floor to deck, the spine study's; centred at x = ±3685, the middle of the study's end bays, 2600 to 4770.")
  (define stowage-tube :kind part :envelope 1800 mm 680 mm 490 mm (off 2 :spaced 7000 mm :along length) :rests-on "27.2, 28.5" :chosen "x = 2600 to 4400 as the study's, so centred at ±3500; 680 wide at its top, 490 from the keel to the pod's floor; one box an end for the study's pair either side of the low web."))

\ The lee collar, in place of the lee pod: two floats along the lee side,
\ a gap of 1000 between them amidships. Deflated to fold, so let go folded.
(define leeward-buoyancy :kind module :provides "carries buoyancy high and to leeward, so that the boat is not capsized when pressed" :rests-on "23.6, 27.4"
  (define lee-collar :kind part :envelope 2500 mm 300 mm 300 mm (off 2 :spaced 3500 mm :along length) :rests-on "27.4, 28.3"
    (define collar-bolt-ropes :kind interface :offers face :on back :crosses load :rests-on "27.4")))

\ The ama and its folding beam: the ama, and its beam, one forked
\ monocoque, which folds; they land on the pod beam's four sockets.

\ The ama: straight and round, so as wide as it is deep. Loaded it floats
\ 260 deep: z 280 to 1030.

\ The pod beam, the seat pod: what stands outboard of the hull's flare, to its end at 3960
\ from the lee side. Underside 800 above the water (z 1340), 500 deep.
(define beam :kind module :provides "joins the ama to the main hull" :rests-on "23.3, 27.8"
  (define folding :kind alternative :chosen "the domain's folding beam (domain v2; owner, 2026-12-16 14:52Z: one beam, either fixed or folding)"
    (define deployed :kind state :chosen "the folding beam's positions, deployed and folded (owner, 2026-12-16 14:54Z); the transit, folding, stays this design's own state")
    (define folded :kind state :rests-on "27.8")
    (choose :because "it folds afloat to motor into and out of a marina berth (owner, 2026-12-10 21:00Z; V&S 27.8)" :rests-on "27.8")
    (define pod-beam :kind part :envelope 2440 mm 1520 mm 500 mm :rests-on "27.8, 28.3" :chosen "its box is the overhang beyond the hull's flare; its root runs on across the hull to the spine, inside the hull's box. 2440 fore and aft as at the cabin; it tapers to 1830 at its end."
      (define beam-sockets :kind interface :offers face (on back :at 0 mm -155 mm) (off 2 :spaced 1840 mm :along length) :crosses load)
      (define mast-step :kind interface :offers face (on top :at ? mm ? mm) (allows turn :about z) :crosses load :rests-on "24, 28.3" :chosen "on the pod beam's root, as the 20 footer's, for now (owner, 2026-12-16 13:22Z); 1970 from the hull's lee side (V&S 28.3), where the root runs inside the hull, outside the pod beam's box: so where on it is not said.")
      (require :needs loads :says "the single beam is properly engineered: it is not designed to fail, and no second load path is sought" :rests-on "27.8"))

    \ The ama's beam, the fork: its reach of 2300 beyond the pod beam's end.
    (define ama-beam :kind part :envelope 2540 mm 2300 mm 810 mm :rests-on "27.8, 28.3" :chosen "its box is the reach beyond the pod beam's end; the tines' lap of 1220 lies in the pod beam's edge channels, inside the pod beam's box. 2540 across the tines' tails (2290 apart, each 250 wide). 810 deep: its top level with the pod beam's, its outer end curved down to the ama's top with its connector blades; a tine itself is 350 deep."
      (define beam-sockets :kind interface :offers face :on front (off 2 :spaced 1840 mm :along length) :crosses load)))
  (define beam-root :kind interface :offers face :on front :crosses load :rests-on "27.8")
  (define ama-root :kind interface :offers face (on bottom :at 0 mm 1150 mm) :crosses load :rests-on "27.8"))
(define ama :kind module :provides "holds the ama at sailing width and folds it in, afloat" :rests-on "23.3, 27.8"
  (define ama :kind part :envelope 8100 mm 750 mm 750 mm :rests-on "25.2, 28.2, 28.3"
    (define ama-root :kind interface :offers face :on top :crosses load :rests-on "27.8")
    (define ama-board-cassette :kind interface :offers face (on bottom :at 0 mm 0 mm) (allows slide :about z) :crosses load :rests-on "27.9, 28.3")
    (require :locked-to proa.main-hull.main-hull :when sailing :rests-on "27.8" :says "sailing, the ama's beam is down on its four sockets and locked")
    (require :clear-of proa.main-hull.main-hull :when folded :rests-on "27.8" :says "folded, the ama lies under the pod beam's end, clear of the hull")
    (require :needs trials :says "the ama is not materially mismatched to the main hull: it neither leads nor lags the hull's motion" :rests-on "21")))

\ The lee collar on the hull's lee side, its top level with the deck.
(connect proa.leeward-buoyancy.lee-collar.collar-bolt-ropes :to proa.main-hull.main-hull.collar-bolt-ropes :as collar-bolt-ropes :rests-on "27.4" :chosen "its top level with the deck, z 1080."
  (connect :carried-by proa.main-hull.main-hull.skin (on front :at 0 mm -15 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :released :when folded :rests-on "27.4, 28.2"))

\ The pod beam's root: fixed, the one loaded joint into the hull.
(connect proa.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root :rests-on "27.8"
  (connect :carried-by proa.beam.folding.pod-beam :on front)
  (connect :carried-by proa.main-hull.main-hull.spine (on back :at ? ?) :rests-on "27.2, 27.8" :chosen "the spine carries the hull's end of the beam's root (owner, 2026-12-16 16:27Z; 12:59Z and 13:03Z: the beam's interface is the skeleton's); where on the spine is not said"))

\ The beam sockets, 4 off, two under each tine: the ama's beam on the pod
\ beam. Locked sailing; let go to fold.
(connect proa.beam.folding.ama-beam.beam-sockets :to proa.beam.folding.pod-beam.beam-sockets :as beam-sockets :rests-on "27.8, 28.3" :chosen "four sockets, faceplates 300 across, at the pod beam's end and at the tines' tails, in the edge channels; drawn here as the fork meeting the pod beam's end face."
  (connect :released :when folding :rests-on "27.8")
  (connect :released :when folded :rests-on "27.8"))
\ The fold linkage: carries the ama's beam up and under; no sailing load.
\ Folded, the fork stands upright at the pod beam's end. The linkage's
\ geometry is open (V&S Q60): this landing is a first picture of it.
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold (allows turn :about x) :when folding :rests-on "27.8" :chosen "one turn about an axis along the hull stands for the linkage's path, which is open (Q60)."
  (connect (turned 270 deg :about x) (on top :from bottom :at 0 mm 355 mm) :when folded :chosen "upright on the pod beam's end, its outer face level with the end; a first picture, the arms in truth standing either side of the pod beam and lower."))

\ Folded, the ama lies on its side under the pod beam's end, afloat at its
\ own depth; how it is held there is open (V&S 27.8, Q60).
(connect proa.ama.ama :to proa.beam.folding.pod-beam :as ama-stow (turned 270 deg :about x) (on bottom :from top :at 0 mm 385 mm) :envelope 2440 mm 310 mm 750 mm :when folded :rests-on "27.8" :chosen "its outer side level with the pod beam's end, 3960 from the hull's lee side; 310 of air between its top and the pod beam's underside, the ama afloat at its own depth.")

\ The ama on the fork's outer end, by its connector blades.
(connect proa.ama.ama.ama-root :to proa.beam.ama-root :as ama-root :rests-on "27.8" :chosen "the ama's centre under the fork's outer end."
  (connect :carried-by proa.beam.folding.ama-beam (on bottom :at 0 mm 1150 mm)))

\ The rig: a single stayed mast, stepped to windward of the hull's
\ centreline; four shrouds. It stands on fixed structure, so the fold does
\ not touch it.
(define rig :kind module :provides "drives the hull by wind" :rests-on "23.4"
  (define mast :kind part :envelope 300 mm 150 mm 12000 mm :rests-on "25.3, 27.7, 28.3" :chosen "the section, 300 by 150, a guess for a moderate wing mast."
    (define mast-step :kind interface :offers face :on bottom (allows turn :about z) :crosses load :rests-on "24, 28.3")))
(connect proa.rig.mast.mast-step :to proa.beam.folding.pod-beam.mast-step :as mast-step (allows turn :about z) :rests-on "24, 28.3" :chosen "1970 from the hull's lee side, amidships (V&S 28.3, the working assumption).")
\ The shrouds: a wire has no face to land on, so where each lands is said
\ in words. Two on the ama side to the pod beam's end; two toward the
\ hull's ends on the lee deck edge, through to the skeleton's stay points.
(connect proa.rig.mast :to proa.beam :as ama-side-shrouds :rests-on "23.4, 28.3" :chosen "two, to the pod beam's end, 3960 from the hull's lee side, 900 either side of amidships."
  (connect :carried-by proa.beam.folding.pod-beam :rests-on "23.4, 27.8"))
(connect proa.rig.mast :to proa.main-hull.main-hull :as hull-end-shrouds :rests-on "23.4, 24, 27.2, 28.3" :chosen "two, to the lee deck edge, 4500 either side of amidships, carried through to the skeleton's stay points (owner, 2026-12-16 12:59Z: the skeleton has the mast stay interfaces)."
  (connect :carried-by proa.main-hull.main-hull.skin :rests-on "23.4, 24"))

\ The boards: two dagger rudders in the main hull, each in a crush box in
\ its cassette; one trimmable board in the ama, in a cassette like the
\ hull's. Down sailing; raised aground and in raft mode.
(define lateral-plane :kind module :provides "steers and resists leeway" :rests-on "23.5"
  (define dagger-rudder :kind part :envelope 460 mm 60 mm 1600 mm (off 2 :spaced 5200 mm :along length) :rests-on "23.5, 25.4, 28.3" :chosen "60 thick, a guess."
    (define dagger-cassettes :kind interface :offers face :on top (allows slide :about z) :crosses load :rests-on "27.9, 28.3")
    (require :needs loads :says "on a strike the board and its crush box fail before the cassette, and the cassette before the hull shell" :rests-on "27.9"))
  (define ama-board :kind part :envelope 390 mm 50 mm 1200 mm :rests-on "23.5, 25.4, 28.3" :chosen "50 thick, a guess."
    (define ama-board-cassette :kind interface :offers face :on top (allows slide :about z) :crosses load :rests-on "27.9, 28.3")))
(connect proa.lateral-plane.dagger-rudder.dagger-cassettes :to proa.main-hull.main-hull.dagger-cassettes :as dagger-cassettes (allows slide :about z) :rests-on "27.9, 28.3" :chosen "150 to windward of the hull's centreline, beside the spine's web; drawn as the board's span below the hull's bottom."
  (connect :carried-by proa.main-hull.main-hull.skin (on bottom :at 0 mm -360 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(connect proa.lateral-plane.ama-board.ama-board-cassette :to proa.ama.ama.ama-board-cassette :as ama-board-cassette (allows slide :about z) :rests-on "27.9, 28.3"
  (connect :considered "how the board is trimmed: a tab, or the board turned" :rests-on "23.5")
  (connect :released :when folded :rests-on "27.8")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))

\ The foils (V&S 27.10; owner, 2026-12-16 14:26Z to 14:34Z, replacing the
\ inverted T of 14:22Z): at each station, fore, mid and aft, one wing
\ across the boat between a pair of stanchions, wholly under water. The
\ stanchions are fixed in their sockets and do not turn; their section is
\ the same at both edges ("wing shaped fore and aft"). The wing turns in a
\ bearing at each tip, about the width: that one joint sets its pitch and
\ makes the flip of about half a circle at the shunt; its section is the
\ same top and bottom, nose first, without camber. Its positions: one for
\ each bow, and neutral. The drive: a closed pull-pull loop of Dyneema
\ round a pulley at the wing's tip, up inside the stanchion to a drum at
\ its head. Every size and section, the gauges' fitting, the target lift
\ and its limit are not yet given.
(define foils :kind module :provides "lifts part of the hull's weight and steadies its pitch" :rests-on "27.10, 28.3"

  \ The foil's form: the wing between fixed stanchions chosen; the others set
  \ aside, kept in the record with the reasons (owner, 2026-12-16 14:16Z to
  \ 14:34Z). The rigid C, held in two sockets, cannot turn, so would need a
  \ section the same at both edges and its tilt set by hand at each shunt,
  \ at a cost in drag and in reserve before the stall. The split C's tips
  \ point in on one tack and out on the other, each half bends and twists
  \ its stanchion, and its self-adjustment needs it to cross the surface,
  \ which it does not under the hull. The inverted T on a turning sprung
  \ stanchion needs six turning spindles, and a passive spring "simply
  \ doesn't give me the performance".
  (define form :kind assembly :rests-on "27.10"
    (define wing :kind alternative
      (choose :because "owner, 2026-12-16 14:26Z to 14:34Z: a wing between fixed stanchions, pitched and flipped in its tip bearings and controlled, gives the performance a passive self-adjusting foil does not; the rigid C cannot turn; the split C's tips swap in and out, it loads its stanchions in bending and twist, and it needs to cross the surface to adjust; the sprung T needs six turning spindles and is passive")

      \ The wing's positions, one for each bow, and neutral (the wing trailing
      \ at no lift on a slack loop).
      (define first-bow :kind state)
      (define second-bow :kind state)
      (define neutral :kind state)
      (define fore-stanchion :kind part :envelope ? ? ? (off 2 :spaced ? mm :along width) :rests-on "27.10, 28.3" :chosen "the fore station's pair, one each side of the hull, fixed in its sockets; wing shaped fore and aft, the same at both edges; the pull-pull loop inside it to a drum at its head, with the drive and the gauges reading its lift, each of the pair separately (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define fore-wing :kind part :envelope ? ? ? :rests-on "27.10, 28.3" :chosen "across the boat between the fore pair, wholly under water; its section the same top and bottom, nose first, without camber; its pitch read at the wing (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define mid-stanchion :kind part :envelope ? ? ? (off 2 :spaced ? mm :along width) :rests-on "27.10, 28.3" :chosen "the mid station's pair, one each side of the hull, fixed in its sockets; wing shaped fore and aft, the same at both edges; the pull-pull loop inside it to a drum at its head, with the drive and the gauges reading its lift, each of the pair separately (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define mid-wing :kind part :envelope ? ? ? :rests-on "27.10, 28.3" :chosen "across the boat between the mid pair, wholly under water; its section the same top and bottom, nose first, without camber; its pitch read at the wing (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define aft-stanchion :kind part :envelope ? ? ? (off 2 :spaced ? mm :along width) :rests-on "27.10, 28.3" :chosen "the aft station's pair, one each side of the hull, fixed in its sockets; wing shaped fore and aft, the same at both edges; the pull-pull loop inside it to a drum at its head, with the drive and the gauges reading its lift, each of the pair separately (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define aft-wing :kind part :envelope ? ? ? :rests-on "27.10, 28.3" :chosen "across the boat between the aft pair, wholly under water; its section the same top and bottom, nose first, without camber; its pitch read at the wing (owner, 2026-12-16 14:26Z to 14:34Z)."))
    (define rigid-c :kind alternative)
    (define split-c :kind alternative)
    (define sprung-t :kind alternative)
    (define fore-foil-sockets :kind interface :offers taper :on top (off 2 :spaced ? mm :along width) :crosses load)
    (define mid-foil-sockets :kind interface :offers taper :on top (off 2 :spaced ? mm :along width) :crosses load)
    (define aft-foil-sockets :kind interface :offers taper :on top (off 2 :spaced ? mm :along width) :crosses load))

  \ The drive and the reading of lift: the pull-pull loop and the gauges at
  \ the stanchions chosen; the Bowden cable and lift read from the cables
  \ set aside (owner, 2026-12-16 14:31Z to 14:34Z). In a Bowden cable the
  \ sheath's friction makes the tension at the top differ from that at the
  \ wing, and small corrections lag; kept only as a possible hand override
  \ led to the helm. The cable feels the wing's twisting moment, not its lift.
  (define drive :kind assembly :rests-on "27.10"
    (define pull-pull-loop :kind alternative
      (choose :because "owner, 2026-12-16 14:31Z to 14:34Z: a closed loop of Dyneema round the pulley at the wing's tip, straight up inside the stanchion to a drum at its head, so the tension read at the top is the tension at the wing; a Bowden cable's sheath friction makes them differ and small corrections lag"))
    (define bowden-cable :kind alternative))
  (define lift-reading :kind assembly :rests-on "27.10"
    (define stanchion-gauges :kind alternative
      (choose :because "owner, 2026-12-16 14:31Z to 14:34Z: lift read from the stanchions, each of a pair separately; the cable feels the wing's twisting moment, not its lift"))
    (define cable-load :kind alternative))
  (require :needs loads :says "a foil can be lost to debris without damage to the hull" :rests-on "27.10")
  (require :needs trials :says "the boat works well without its foils, and with one or both lost; the hull rides no more than 150 mm off calm water" :rests-on "27.10")
  (require :needs trials :says "the control holds a target lift by turning the wing, the lift read from the stanchions, each of a pair separately, and the pitch read at the wing; the target and its limit not yet given" :rests-on "27.10")
  (require :needs trials :says "on any fault the control lets go and the wing goes to neutral, trailing at no lift" :rests-on "27.10")
  (require :needs trials :says "when the foils cannot be watched they are retracted or left in neutral" :rests-on "27.10"))

(connect proa.foils.form.fore-foil-sockets :to proa.main-hull.main-hull.fore-foil-sockets :as fore-foil-sockets :rests-on "27.10, 28.3"
  (connect :carried-by proa.main-hull.main-hull.skin (on bottom :at 2900 mm -510 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :carried-by proa.foils.form.wing.fore-stanchion (on top :at 0 mm 0 mm) :rests-on "27.10")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(connect proa.foils.form.wing.fore-wing :to proa.foils.form.wing.fore-stanchion :as fore-wing-bearings (allows turn :about y) :rests-on "27.10" :chosen "a bearing at each tip; the one joint that sets the pitch and makes the flip at the shunt, driven by the pull-pull loop round a pulley at the tip (owner, 2026-12-16 14:26Z to 14:34Z)."
  (connect (turned 180 deg :about y) :when second-bow :chosen "about half a circle from the first bow's position (owner: flip 180).")
  (connect (turned ? deg :about y) :when neutral :chosen "trailing at no lift on a slack loop, the pivot near the nose (owner, 2026-12-16 14:31Z to 14:34Z)."))

(connect proa.foils.form.mid-foil-sockets :to proa.main-hull.main-hull.mid-foil-sockets :as mid-foil-sockets :rests-on "27.10, 28.3"
  (connect :carried-by proa.main-hull.main-hull.skin (on bottom :at 0 mm -510 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :carried-by proa.foils.form.wing.mid-stanchion (on top :at 0 mm 0 mm) :rests-on "27.10")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(connect proa.foils.form.wing.mid-wing :to proa.foils.form.wing.mid-stanchion :as mid-wing-bearings (allows turn :about y) :rests-on "27.10" :chosen "a bearing at each tip; the one joint that sets the pitch and makes the flip at the shunt, driven by the pull-pull loop round a pulley at the tip (owner, 2026-12-16 14:26Z to 14:34Z)."
  (connect (turned 180 deg :about y) :when second-bow :chosen "about half a circle from the first bow's position (owner: flip 180).")
  (connect (turned ? deg :about y) :when neutral :chosen "trailing at no lift on a slack loop, the pivot near the nose (owner, 2026-12-16 14:31Z to 14:34Z)."))

(connect proa.foils.form.aft-foil-sockets :to proa.main-hull.main-hull.aft-foil-sockets :as aft-foil-sockets :rests-on "27.10, 28.3"
  (connect :carried-by proa.main-hull.main-hull.skin (on bottom :at -2900 mm -510 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :carried-by proa.foils.form.wing.aft-stanchion (on top :at 0 mm 0 mm) :rests-on "27.10")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(connect proa.foils.form.wing.aft-wing :to proa.foils.form.wing.aft-stanchion :as aft-wing-bearings (allows turn :about y) :rests-on "27.10" :chosen "a bearing at each tip; the one joint that sets the pitch and makes the flip at the shunt, driven by the pull-pull loop round a pulley at the tip (owner, 2026-12-16 14:26Z to 14:34Z)."
  (connect (turned 180 deg :about y) :when second-bow :chosen "about half a circle from the first bow's position (owner: flip 180).")
  (connect (turned ? deg :about y) :when neutral :chosen "trailing at no lift on a slack loop, the pivot near the nose (owner, 2026-12-16 14:31Z to 14:34Z)."))

\ The skeleton's own joins, inside the main hull, said in words until the frames are drawn: the
\ spine in the hull, the end tubes on the spine and its frames, and the
\ skins landed on every ring frame.
(connect proa.main-hull.main-hull.spine :to proa.main-hull.main-hull.skin :as spine-in-hull :rests-on "27.2" :chosen "on the hull's centreline, keel band to deck, inside the hull's box.")
(connect proa.main-hull.sleeping-pod :to proa.main-hull.main-hull.spine :as sleeping-pod-cells :rests-on "27.2" :chosen "bonded to the frames and the topsides, above the stowage tube; placed when the frames are drawn.")
(connect proa.main-hull.ring-frame :to proa.main-hull.main-hull.spine :as ring-frames :rests-on "27.2" :chosen "each ring frame round the spine, at its station; placed when the stations are set.")
(connect proa.main-hull.lifting-foil-frame :to proa.main-hull.main-hull.spine :as lifting-foil-station :rests-on "27.2, 27.10" :chosen "amidships, round the spine.")
(connect proa.main-hull.end-foil-frame :to proa.main-hull.main-hull.spine :as end-foil-stations :rests-on "27.2, 27.10" :chosen "the fore and aft stations, x = ±2900, round the spine.")
(connect proa.main-hull.stowage-tube :to proa.main-hull.main-hull.spine :as stowage-tube-cells :rests-on "27.2" :chosen "sealed, low near the keel, kept off the bottom skin; placed when the frames are drawn.")
(connect proa.main-hull.main-hull.skin :to proa.main-hull.main-hull.spine :as skin-landings :rests-on "27.2" :chosen "the skins laid over the ring frames as male formers and bonded to every one, panels for the ocean's loads, their torsion a bonus, not counted on (owner, 2026-12-16 13:26Z to 13:29Z); each frame's landing lines below the waterline, at the knuckle and at the deck are drawn with the frame."
  (connect :considered "the ring frames' stations, set from the interfaces of V&S 24 (32, point 9; Q64)" :rests-on "27.2, 32"))

\ The limits: length in every state; the overall width folded.
(limit external-envelope.length :at-most 11900 mm :rests-on "28.2")
(limit external-envelope.width :at-most 3960 mm :when folded :rests-on "28.2")
\ Sailing, from the hull's lee side (its front) to the ama's outer side (its
\ back), without the lee floats (V&S 26, 28.2). A measure between sides is read
\ from a build's facts, so from boxes it is not yet testable.
(define sailing-span (from main-hull.front :to ama.back) :rests-on "26"
  (limit :at-least 6640 mm :when sailing :rests-on "28.2"))

\ What is required (V&S 21, and the requirements of 27 and 28). Judged from the boxes where they can be; where
\ only loads or trials can judge, recorded and not yet testable.
```

**The lines moved from their written place**, as the engine names them on stderr (43). Each is a statement printed inside the thing its path is under, or after a maker it names. None is at the margin.
```
require proa.main-hull.main-hull.spine
define proa.main-hull.main-hull.collar-bolt-ropes
define proa.main-hull.main-hull.beam-root
define proa.main-hull.main-hull.dagger-cassettes
define proa.main-hull.main-hull.fore-foil-sockets
define proa.main-hull.main-hull.mid-foil-sockets
define proa.main-hull.main-hull.aft-foil-sockets
define proa.leeward-buoyancy.lee-collar.collar-bolt-ropes
define proa.beam.folding.pod-beam.beam-sockets
define proa.beam.folding.pod-beam.mast-step
require proa.beam.folding.pod-beam
define proa.beam.folding.ama-beam.beam-sockets
define proa.beam.beam-root
define proa.beam.ama-root
define proa.ama
define proa.ama.ama
define proa.ama.ama.ama-root
define proa.ama.ama.ama-board-cassette
require proa.ama.ama
require proa.ama.ama
require proa.ama.ama
require proa.lateral-plane.dagger-rudder
define proa.lateral-plane.ama-board
define proa.lateral-plane.ama-board.ama-board-cassette
define proa.foils.form.wing.fore-stanchion
define proa.foils.form.wing.fore-wing
define proa.foils.form.wing.mid-stanchion
define proa.foils.form.wing.mid-wing
define proa.foils.form.wing.aft-stanchion
define proa.foils.form.wing.aft-wing
define proa.foils.form.rigid-c
define proa.foils.form.split-c
define proa.foils.form.sprung-t
define proa.foils.form.fore-foil-sockets
define proa.foils.form.mid-foil-sockets
define proa.foils.form.aft-foil-sockets
choose proa.foils.drive.pull-pull-loop
choose proa.foils.lift-reading.stanchion-gauges
require proa.foils
require proa.foils
require proa.foils
require proa.foils
require proa.foils
```

## Files

- **New:**
  - `crates/cad-vocab/tests/nested/start.cad` (S3);
  - `crates/cad-vocab/tests/nested/rests.cad` (S4).
- **Changed, the code:**
  - `crates/cad-vocab/src/brief.rs` (S1, S4, S5, S6, S7);
  - `crates/cad-vocab/src/brief/boxes.rs` (S2, S3);
  - `crates/cad-vocab/src/brief/nested.rs` (S3, S4, S5);
  - `crates/cad-vocab/src/brief/movement.rs` (S5, S6, S7);
  - `crates/cad-vocab/src/brief/print.rs` (S6);
  - `crates/cad-vocab/src/pack/brief.dsl` (S4, S5, S7);
  - `crates/cad-vocab/examples/check_brief.rs` and `scripts/check-brief.sh` (S6).
- **Changed, the tests:** `crates/cad-vocab/tests/brief_datum.rs`, `brief_inside.rs`, `nested.rs`, `brief_movement.rs`, `conceptual_brief.rs`, and the fixtures `tests/movement/f5_cardan.cad`, `f6_dog_clutch.cad` and `tests/nested/f5_cardan.cad`, `f6_dog_clutch.cad`.
- **Changed, by their scripts only:** `docs/eop/EOP-VS-CAD-DSL-001_…` (Appendices F and G), in S5 and S7.
- **Public API:** `public-api/cad-vocab.txt` gains `Asking::Trail` (S6). Functions 123/123; `budgets.txt` unchanged.
- **Not touched:** `domains/`, `briefs/`, `docs/eop/EOP-VS-PROA-*`, the dispatch, and the owner's untracked files (`briefs/proa.cad.bak`, `domains/proa_v3.cad`, `.DS_Store`, `substrate/.DS_Store`).

## Tests

- **Step gate:** `bash scripts/check-step.sh --paths …`, paths one by one, before each slice's commit. All green:

  | slice | time |
  | --- | --- |
  | S1 | 132 s |
  | S2 | 152 s (red first on clippy `shadow_unrelated`, fixed) |
  | S3 | 153 s |
  | S4 | 156 s |
  | S5 | 153 s |
  | S6 | 152 s (the ratchet green with the new baseline) |
  | S7 | 131 s |

- **Item gate:** `scripts/check-item.sh`, once, at b85c6c5: green, **153 s**. 1,473 passed, 0 failed, 63 ignored. 0 facts differ.
- **New tests, each seen red first:**
  - `brief_datum.rs`: `a_datum_inside_another_part_gives_the_boxes_the_outer_gives`; and `with_no_datum_the_report_names_the_starting_part`, un-ignored.
  - `brief_inside.rs`: `the_outer_is_placed_from_an_inner_datum_by_its_landing_read_the_other_way`.
  - `nested.rs`:
    - `the_nested_print_keeps_the_starting_part_first`;
    - `with_a_datum_the_nested_print_orders_each_maker_first` (green on the old code too: it pins what was built);
    - `a_statement_naming_no_section_rests_on_what_its_path_is_under`;
    - `the_nested_print_leaves_out_what_is_inherited`.
  - `brief_movement.rs`:
    - `serves_stated_as_the_ends_find_them_reads_the_same`;
    - `the_stated_joints_are_taken_where_given`;
    - `a_stated_joint_the_ends_contradict_is_reported`;
    - `serves_is_refused_where_it_cannot_be_read`;
    - `a_trail_runs_up_to_the_capability`;
    - `a_connection_s_trail_says_what_it_serves`.
  - S7 renamed one test, to `f5_two_freedoms_left_and_one_driven_are_listed`.
- **The owner's files** were measured by the session on copies in `/tmp`, never by a test (cad-core-089), as under the stop conditions.

## Deviations (with reasons)

1. **Existing assertions changed, each by a ruling.**
   - S1: `SMALL_PRINTED` gains the line; the no-datum test no longer asks for its absence.
   - S4: `conceptual_brief.rs`'s count and 4.1 list. `nested.rs`'s frozen-brief test compares statements less `:rests-on` and adds the lists.
   - S7: every `:carried` and "carries" text.
   - S3 and S5: the nested movement comparison is line for line as a set, the rule since cad-core-102.

   Nothing else was loosened.
2. **S5 changed the printer's references.** A joining connection's own first end now counts as a reference. Without it an interface serving a joint of its own part was printed after that joint, which the reader refuses. The old print never needed it, and no owner file's or frozen brief's print changed by a byte. Such an interface is now a ring, and its line goes to the margin, as ruled for rings.
3. **The ratchet: one public variant, no budget line.** The surface grew by `Asking::Trail`, the ruled `--trail`. The baseline moved in the S6 commit, which gives the reason. `budgets.txt` counts functions, still 123, so its line, which names the last change of that count, is unchanged.
4. **S7's code was written before its fixtures.** I stashed it and saw 10 tests red on the old code before restoring it (above).
5. **S2's fixture overlaps.** The floor beam's box meets the skin's, and the report notes the overlap in every layout alike. A floor inside a hull does this; the box is the hull's envelope, not its shell.

## Open questions

1. **Names within one line, "where the print can"** (ruling on cad-core-108). Read back, the 39 footer lists `proa.ama.ama` after the beam's parts in 9 "not yet in" lines and in the domain comparison's "its own" line; the 20 footer reorders its "its own" requirements. The printer keeps the written order wherever no reference forces a move. Here the ama's requirement names the beam's state `folded`. The print could keep the modules' order only by lifting that requirement to the margin, which is ruled only for a ring and for the layout's start. I took it that the print cannot here. Should it lift there as well?
2. **`:serves` on an interface of the joint's own part is always a ring in the nested print**, so its line goes to the margin. An example is the first gear's faces serving the first gear's joint, which is made from the first gear's bore. This follows from declare-before-use in both forms. Is the margin right for it, or should `:serves` be read as a reference that may come before its joint?
3. **`--trail` of an interface whose connections serve no joint** says nothing of serving. A connection says "serves no joint found". The 39 footer states no joint, so its interfaces' trails have no serves clause. Should the interface say "serves no joint found" too? It is a one-line change; I did not make it after the item gate.

## R/T

R: the "not stated" line is printed for every brief, and the frozen record is re-taken with the one line. The layout starts from a datum inside another part with every box where the outer start puts it. The nested print keeps the layout's start first, and the 20 footer reads back with the same verdicts. `:rests-on` is inherited by path and left out of the nested print where inherited. `:serves` is read, taken where stated, and reported where the ends contradict it. `--trail` prints a statement's trail. `:carried` is `:driven`. Gate green once, 153 s; no fact differing. T: the three open questions; the push, the ruler's.

## Notes for a later session (AGENTS rule 18)

- **Where things are:**
  - **The datum's seed** is in `boxes.rs`, just before the root is placed: `lies_inside` and `seed`. It walks the `:inside` landings outward from the datum and back. `relate` is applied at each step, so a joint's movement inside is kept.
  - **The start pin** is `Pin` and `holds_sized` in `nested.rs`. `arrange` takes them. The starts come from the engine's check (`Arrangement::ground`, `Ok((p, false))`), and the sized parts from `boxes::sized`.
  - **`inherited` is written twice**, once in `brief.rs` (the reader's sections) and once in `nested.rs` (what the printer leaves out). They must agree. The nested-twin tests compare their effects on every list.
  - **`:serves` lives in `Concept::serves`**, by interface path or connection name. `movement::stated` reads it for a connection and both its sides. `ways` filters by it, `contradicted` reports, and `served` answers `--trail`.
- **Comparing the owner's files** (copies in `/tmp`, never the owner's tree):
  - Copy `briefs/`, `domains/`, `docs/eop/EOP-VS-PROA-*` and the two frozen briefs, and `mkdir .git` in the copy, so the domain is "within the project".
  - Strip the timing line.
  - Statements: compare `--print flat` of the nested print with the file, whitespace collapsed and `:rests-on` removed.
  - Lists: compare each `--rests-on` section's list, `line N` blanked and the lines sorted.
- **The owner's sessions commit to `main` mid-item** (d762c02, 4bccf9c, f2f3abd here). Under rule 19 they leave the push to the ruler.

## Cleanup

- `/tmp/cc109` (the builds, the copies of the tree, the snapshots and the scripts) is removed after this receipt is committed.
- `target/` is kept: about 430 GB free, above 200 GB.
- No database touched, no fuzz run, no worktree made, no other repository touched.
