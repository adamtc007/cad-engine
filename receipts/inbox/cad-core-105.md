# Receipt: cad-core-105 — the brief written nested: the reordering, and what was left of cad-core-103; two small rulings from cad-core-107 (build)

## ID

cad-core-105, row T9.7 (and T9.6's two small rulings). Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-102 and its R2", "Rulings on cad-core-103" and "Rulings on cad-core-107" (2026-12-17). Branch `main`. HEAD before: 958420f (the refusal receipt of the unnamed prompt, written by this session before the prompt was given whole), over c3cfdae.

**HALT at S1, on the prompt's first stop condition: "either proa design … printed nested in memory and read back, gives a different statement or a different verdict".** `briefs/proa-20.cad` (the 20 footer) does. Its statements read back the same, but its verdicts do not: the ruled order puts the module `beam` before `ama`, so the boxes are placed from a different first box. Details are under "The halt", with the commands that reproduce it. I did not work round it. S2 to S5 are not built: `:rests-on` inherited, `:serves`, `--trail` and `:driven`.

| commit | slice |
| --- | --- |
| 1baa3f9 | S0, the two rulings from cad-core-107 |
| 60591d4 | S1, the reordering; where the halt was found |
| (this receipt) | |

**The build that has it:** `main` at 60591d4. The prints below are from `check_brief` built at 60591d4 in the test-release profile.

**check-item green; not pushed.** `scripts/check-item.sh` ran once, at 60591d4: green, **158 s** (check-all 115 s, conformance 27 s, coverage appendix 9 s). 1,455 test results passed, 0 failed, 63 ignored (cad-core-107: 1,452). Conformance: t6 53 examples, toolroom 49, proa 18, 0 facts differ from 1.1.4. The item halted, so under rule 19 it is not pushed.

**The other stop conditions were not met.**
- **No recorded fact of any corpus differs** (conformance above).
- **No owner file reads differently flat, by a byte.** Both proa designs, the lathe's brief, both committed domains and both frozen briefs give the same reports as the baseline at S0 and at S1, the timing line aside. So do the three `--against` reports, `--rests-on nothing` and `--chosen`. The seven files' hashes are unchanged.
- **No word or slot was needed** for S0 or S1.

## The halt

**The case.** `briefs/proa-20.cad`, printed nested by the engine at 60591d4 and read back, checks with no refusal and gives the same statements, but the report differs in every state's boxes.
- Its ama's requirement `require proa-20.ama.ama :clear-of proa-20.main-hull.main-hull :when folded` (flat line 257) sits inside the module `ama`. It names the state `folded`, made inside the module `beam`.
- So the ruled order prints `beam` before `ama`, which is case 1 of cad-core-103's halt. Flat, the modules are written `main-hull` (line 35), `leeward-buoyancy` (41), `ama` (66), `beam` (72).
- Boxes are placed breadth first **from the tree's first box** (`boxes.rs`, "breadth first from the tree's first box").
  - In the 20 footer every part of `main-hull` has a `?` in its envelope, and `lee-collar`'s spacing is `?`, so the first box is `proa-20.ama.ama`.
  - In the nested order it is `proa-20.beam.folding.pod-beam`.
- Everything is then placed from another ground.

**Every state's boxes differ.** `sailing`, flat against nested read back, the lines that differ:
```
flat:    proa-20.ama.ama  x 0..4300  y 0..500  z 0..500
nested:  proa-20.beam.folding.pod-beam  x 0..1250  y 0..780  z 0..250

flat:    not placed        proa-20.ama.ama.ama-board-cassette: `proa-20.ama.ama.ama-board-cassette`: where it sits on its part's bottom is `?` along x and y
flat:    not placed        proa-20.beam.folding.pod-beam: `proa-20.beam-root`: `proa-20.main-hull.main-hull.beam-root`: where it sits on `proa-20.main-hull.main-hull.spine` is `?` (`:at`)
nested:  not placed        proa-20.beam.folding.pod-beam.beam-sockets: `proa-20.beam.folding.pod-beam.beam-sockets`: where it sits on its part's back is `?` along z
nested:  not placed        proa-20.beam.folding.pod-beam.mast-step: `proa-20.beam.folding.pod-beam.mast-step`: where it sits on its part's top is `?` along x and y
nested:  not placed        proa-20.ama.ama: `proa-20.ama-board-cassette`: `proa-20.ama.ama.ama-board-cassette`: where it sits on its part's bottom is `?` along x and y

flat:    interface         proa-20.beam.ama-root: placed, on `proa-20.ama.ama.ama-root`; its capability `proa-20.beam` is not: `proa-20.beam.folding.ama-beam` has a `?` in its envelope
nested:  not placed        proa-20.ama-root: `proa-20.beam.folding.ama-beam` has a `?` in its envelope

flat:    envelope          so far 4300 mm 500 mm 500 mm; not yet in: …
flat:    met so far        limit proa-20.external-envelope.length :at-most 6100 mm: 4300 mm
nested:  envelope          so far 1250 mm 780 mm 250 mm; not yet in: …
nested:  met so far        limit proa-20.external-envelope.length :at-most 6100 mm: 1250 mm
```
The other states differ in the same way: the ground, what is placed, the envelope so far and the figure the limit is met at. In `folded`, `proa-20.ama.ama` itself is now "not placed: `proa-20.ama-stow`: where it lands on the bottom face is `?` along y"; flat, it was the ground. Even with each line's own words sorted and the lines sorted, so that every difference of order is set aside, 121 lines of the report differ.

**Reproduced with the engine alone.** The owner's files are read, never written. The prints go to a copy of the tree in `/tmp`, with `docs/` and `domains/` linked read-only, so that the V&S and the domain are found beside the print as they are beside the brief:
```
mkdir -p /tmp/rt/briefs && ln -s "$PWD/docs" /tmp/rt/docs && ln -s "$PWD/domains" /tmp/rt/domains
scripts/check-brief.sh briefs/proa-20.cad --print nested > /tmp/rt/briefs/proa-20.cad
scripts/check-brief.sh briefs/proa-20.cad > /tmp/rt/flat.report
scripts/check-brief.sh /tmp/rt/briefs/proa-20.cad > /tmp/rt/nested.report
diff /tmp/rt/flat.report /tmp/rt/nested.report      # the boxes from line 179 on; before them only the order of the tree's and the modules' lines
```

**Every other owner file, printed nested and read back** (in memory, the same way): each checks with no refusal and gives the same statements. None has a ring.
- `briefs/proa.cad` (the 39 footer): the same verdicts. 11 lines list the same names in another order, the order the modules are now printed in: the envelope's "not yet in: …" in 9 states, and the domain comparison's "its own …". Its first box is the main hull's skin either way.
- `briefs/toolroom-lathe.cad`, both frozen briefs, `domains/proa_v1.cad` and `domains/proa_v2.cad`: the same report, line for line.

**Why I did not work round it.** Each way out changes something ruled or adds something not ruled:
- **(a)** Print a statement that names a later state after, at the margin, where an order exists. The ruling keeps that for a ring only.
- **(b)** Take the boxes' ground from something other than the tree's first box: the first part written in the flat statements' order, a stated ground, or the product's own first part. The nested reader gives each statement the nested file's line, so the flat order is not there to read; a stated ground is a new slot. Either changes the boxes, which are the engine's and not the printer's.
- **(c)** The owner writes the 20 footer so that `beam` comes before `ama`, or declares `folded` before `ama`. The file is the owner's.
- **(d)** Something else.

The question for the ruler is open question 1.

**Why cad-core-103 did not see it.** That print was refused at the requirement's line, so its verdicts could not be compared. The 39 footer escapes because its main hull's skin has a whole envelope and stands first in either order.

## Done

### S0, the two rulings from cad-core-107

**The baseline.** Before any change I built `check_brief` at HEAD into `/tmp/cc105`. I recorded the reports of both proa designs, the lathe's brief, both committed domains and both frozen briefs, the three `--against` reports, `--rests-on nothing`, `--chosen` and each file's `--print nested`, with the seven files' hashes. After each slice the same set is taken with the slice's build and compared, the timing line aside.

**S0, 1baa3f9** (`boxes.rs` `at_start`, which now returns a `Rest` record; `movement.rs` `stops`).
- **(a) Against the track, the far end.** The joint between the slider's part and the track's part is found by its two ends, in either order. Its first single-leg slide freedom lying along the track is taken. Its travel's sense is the sign of its distance (positive where no distance or `?` is said), turned the other way where the slider is the part the joint goes to. Its direction is turned as that part stands and compared with the track's `:about` direction as the track stands. Where they oppose, the start is the track's far end: the slider rests there, and its values run down from nought.
  - The stops are judged in the freedom's sense: written `:along height -5600 mm`, the stops `-5600 mm and 0 mm` are the track's two ends, met.
  - "stop it at … mm of travel" gives the figure in the freedom's sense.
- **(b) The slider's length.** It is the slider side's own envelope along the track where one is given (`sized`), and that side is then what rests at the start and is named in the stops line ("less the 100 mm of `rig.head.luff`"). Where none is given, it is the whole part's, as before.
- **Tests** (`brief_movement.rs`), red first. Both failed on the old code: (a) read "stop it at 0 mm, where it rests at the track's start: not met"; (b) read "less the 200 mm of `rig.head`".
  - `a_freedom_against_its_track_rests_at_the_far_end`: F4 written downward, `:along height -5600 mm`, hoisted at 0 mm, lowered at -5600 mm. Stops met. The head is hoisted at z 6100..6300 and lowered at z 500..700, the same boxes as F4 written upward.
  - `a_slider_s_length_is_its_side_s_where_given`: the head's luff said `:envelope 20 mm 10 mm 100 mm`, the freedom 5700 mm. The stops are met, "less the 100 mm of `rig.head.luff`". Lowered, the luff is at z 500..600 and the head at z 450..650; hoisted, the head is at z 6150..6350. The head stands 10 mm further out, in y 190..200, because the luff's own 10 mm depth now stands between it and the track.
  - `a_slider_rests_at_its_track_s_start` (cad-core-107's test) was written with a negative distance. Under ruling (a) that now rests at the far end and is met. The test is restated to keep what it tested: no distance, limits `-100 mm` and `5600 mm`, held at -100 mm. It still reads "stop it at 0 mm, where it rests at the track's start: not met". See Deviation 1.
- The pack's movement note says both rulings. Appendices F and G are current, because the note is in neither.
- The owner's files and the frozen briefs read the same as the baseline, every report and every nested print.
- check-step green, 147 s (the first try was red on fmt, then on clippy's `type_complexity` and `shadow_unrelated`; each was fixed before the commit).

### S1, the reordering (60591d4), where the halt was found

**The rule** (`brief/nested.rs`: `references`, `precedence`, `arrange`; `nested` loops over them).
- **What a statement names.** A value that is a maker's path (a `define`'s, or a joining connection's `<product>.<as>`), and the state a `:when` names, by its last name or its path under the root, as the reader finds it.
- **Ordering by reference.** Each reference becomes an order between two siblings under the encloser that the maker and the namer share: the sibling holding the maker comes first. A maker that encloses what names it comes first anyway.
- **Each sibling set** is printed in an order that keeps every such order, the earliest written first wherever there is a choice. Where nothing names anything later, this is the tree in written order, as before.
- **A ring.** Where no order can be found, the latest-written namer in the ring that sits inside a sibling is printed after, at the margin: written from the product (`(require helm.tiller …)`), its full path less the product's name, which the file is (ruling 6 on cad-core-102). The reader refuses a subject written with the product's name inside the product. Its own children go with it.
  - **The print says which and why**, on standard error with the statements moved: "require boat.helm.tiller: printed after, at the margin outside `boat.helm.tiller`, with its path from the product: it names `boat.rig.reefing.reefed`, and no order of `boat.rig` and `boat.helm` puts each maker before what names it (a ring)".
- **The reader is unchanged:** declare before use, in both forms.

**The fixture** `crates/cad-vocab/tests/nested/reorder.cad` (flat; its comments say what each case is):
1. a requirement in the float naming a state of the arm, a later module;
2. a lashing's `:released` line naming the same state, the lashing made before the arm;
3. a ring: the rig's requirement names the helm's state, and the helm's names the rig's.

**Red first.** The old print was refused on reading back: "line 9: `:when in` names no state declared above it", and the same at lines 12 and 22.

**The test**, `the_nested_print_puts_each_maker_before_what_names_it` (`tests/nested.rs`):
- the print reads back with no refusal and the same statements;
- the same report, each line's names compared as a set (a module printed earlier lists its parts earlier within a line: "taking …", "not yet in: …");
- the arm before the float and the lashing, and `main` first, its written place;
- the helm, then the rig, then the helm's requirement at the margin, with the note;
- printed flat and nested again, the same print.

The fixture printed nested by the engine at 60591d4:
```
\ The nested print's order (cad-core-105 S1; the rulings on cad-core-103): each maker before what names it, the written order kept wherever it can be.
\ Three cases, the first two as the two proa designs have them: a requirement naming a state of a later module; a connection's line naming a later state; a ring.
define boat :kind product
(define main :kind part :envelope 6000 mm 1500 mm 800 mm
  (define lug :kind interface :offers face :on right))
\ the lashing is made before the arm that folds the float in
(define arm :kind module :provides "folds the float in"
  (define folding :kind alternative
    (define out :kind state)
    (define in :kind state)))
(define float :kind module :provides "keeps the boat upright"
  (define hull :kind part :envelope 4000 mm 600 mm 400 mm
    (define root :kind interface :offers face :on left)
    \ case 1: the float's requirement sits in the float, written before the arm whose state it names
    (require :clear-of boat.main :when in)))
(connect boat.float.hull.root :to boat.main.lug :as float-lashing
  \ case 2: the lashing's line sits in the lashing, made before the arm whose state it names
  (connect :released :when in))
\ case 3, a ring: the rig and the helm each name a state of the other
(define helm :kind module :provides "steers the boat"
  (define tiller :kind part :envelope 1200 mm 60 mm 60 mm)
  (define steering :kind alternative
    (define locked :kind state)))
(define rig :kind module :provides "drives the boat"
  (define sail :kind part :envelope 3000 mm 10 mm 5000 mm
    (require :clear-of boat.helm.tiller :when locked))
  (define reefing :kind alternative
    (define reefed :kind state)))
(require helm.tiller :clear-of boat.rig.sail :when reefed)
```
and on standard error:
```
check_brief: moved from its written place: define boat.float
check_brief: moved from its written place: define boat.float.hull
check_brief: moved from its written place: define boat.float.hull.root
check_brief: moved from its written place: connect boat.float.hull.root
check_brief: moved from its written place: define boat.rig
check_brief: moved from its written place: define boat.rig.sail
check_brief: moved from its written place: define boat.rig.reefing
check_brief: moved from its written place: define boat.rig.reefing.reefed
check_brief: moved from its written place: require boat.helm.tiller: printed after, at the margin outside `boat.helm.tiller`, with its path from the product: it names `boat.rig.reefing.reefed`, and no order of `boat.rig` and `boat.helm` puts each maker before what names it (a ring)
```
The comment "the lashing is made before the arm …" now stands before the arm. Comments go before the next statement that keeps its written place, cad-core-103's rule, and the arm kept its place: it is the lashing that moved. See Deviation 3.

check-step green, 141 s (red first on clippy's `shadow_unrelated`, fixed before the commit).

### Not built (the halt)

S2 (`:rests-on` inherited by path), S3 (`:serves`), S4 (`--trail`), S5 (`:carried` renamed `:driven`).

## The 39 footer printed nested by the engine, in full

`briefs/proa.cad`, read in place and never written, printed by `check_brief --print nested` built at 60591d4. It reads back with no refusal, the same statements and the same verdicts (above). No line of it is in a ring, so nothing is printed at the margin.

The print moved 43 statements from their written place (cad-core-103's print, refused, moved 41):
- require proa.main-hull.main-hull.spine
- define proa.main-hull.main-hull.collar-bolt-ropes
- define proa.main-hull.main-hull.beam-root
- define proa.main-hull.main-hull.dagger-cassettes
- define proa.main-hull.main-hull.fore-foil-sockets
- define proa.main-hull.main-hull.mid-foil-sockets
- define proa.main-hull.main-hull.aft-foil-sockets
- define proa.leeward-buoyancy.lee-collar.collar-bolt-ropes
- define proa.beam.folding.pod-beam.beam-sockets
- define proa.beam.folding.pod-beam.mast-step
- require proa.beam.folding.pod-beam
- define proa.beam.folding.ama-beam.beam-sockets
- define proa.beam.beam-root
- define proa.beam.ama-root
- define proa.ama
- define proa.ama.ama
- define proa.ama.ama.ama-root
- define proa.ama.ama.ama-board-cassette
- require proa.ama.ama
- require proa.ama.ama
- require proa.ama.ama
- require proa.lateral-plane.dagger-rudder
- define proa.lateral-plane.ama-board
- define proa.lateral-plane.ama-board.ama-board-cassette
- define proa.foils.form.wing.fore-stanchion
- define proa.foils.form.wing.fore-wing
- define proa.foils.form.wing.mid-stanchion
- define proa.foils.form.wing.mid-wing
- define proa.foils.form.wing.aft-stanchion
- define proa.foils.form.wing.aft-wing
- define proa.foils.form.rigid-c
- define proa.foils.form.split-c
- define proa.foils.form.sprung-t
- define proa.foils.form.fore-foil-sockets
- define proa.foils.form.mid-foil-sockets
- define proa.foils.form.aft-foil-sockets
- choose proa.foils.drive.pull-pull-loop
- choose proa.foils.lift-reading.stanchion-gauges
- require proa.foils
- require proa.foils
- require proa.foils
- require proa.foils
- require proa.foils

```
\ The proa's conceptual brief (T8.8, cad-core-050), the 39 footer, after
\ EOP-VS-PROA-001 v0.34 (first drawn from v0.24 sections 1 to 6, the delta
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

define proa :kind product :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.34.md" :domain "../domains/proa_v2.cad" :rests-on "27, 28"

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
  (define folding :kind alternative :rests-on "23.3, 27.8" :chosen "the domain's folding beam (domain v2; owner, 2026-12-16 14:52Z: one beam, either fixed or folding)"
    (define deployed :kind state :rests-on "23.3, 27.8" :chosen "the folding beam's positions, deployed and folded (owner, 2026-12-16 14:54Z); the transit, folding, stays this design's own state")
    (define folded :kind state :rests-on "27.8")
    (choose :because "it folds afloat to motor into and out of a marina berth (owner, 2026-12-10 21:00Z; V&S 27.8)" :rests-on "27.8")
    (define pod-beam :kind part :envelope 2440 mm 1520 mm 500 mm :rests-on "27.8, 28.3" :chosen "its box is the overhang beyond the hull's flare; its root runs on across the hull to the spine, inside the hull's box. 2440 fore and aft as at the cabin; it tapers to 1830 at its end."
      (define beam-sockets :kind interface :offers face (on back :at 0 mm -155 mm) (off 2 :spaced 1840 mm :along length) :crosses load :rests-on "27.8, 28.3")
      (define mast-step :kind interface :offers face (on top :at ? mm ? mm) (allows turn :about z) :crosses load :rests-on "24, 28.3" :chosen "on the pod beam's root, as the 20 footer's, for now (owner, 2026-12-16 13:22Z); 1970 from the hull's lee side (V&S 28.3), where the root runs inside the hull, outside the pod beam's box: so where on it is not said.")
      (require :needs loads :says "the single beam is properly engineered: it is not designed to fail, and no second load path is sought" :rests-on "27.8"))

    \ The ama's beam, the fork: its reach of 2300 beyond the pod beam's end.
    (define ama-beam :kind part :envelope 2540 mm 2300 mm 810 mm :rests-on "27.8, 28.3" :chosen "its box is the reach beyond the pod beam's end; the tines' lap of 1220 lies in the pod beam's edge channels, inside the pod beam's box. 2540 across the tines' tails (2290 apart, each 250 wide). 810 deep: its top level with the pod beam's, its outer end curved down to the ama's top with its connector blades; a tine itself is 350 deep."
      (define beam-sockets :kind interface :offers face :on front (off 2 :spaced 1840 mm :along length) :crosses load :rests-on "27.8, 28.3")))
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
  (connect :carried-by proa.beam.folding.pod-beam :on front :rests-on "27.8")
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
  (connect (turned 270 deg :about x) (on top :from bottom :at 0 mm 355 mm) :when folded :rests-on "27.8" :chosen "upright on the pod beam's end, its outer face level with the end; a first picture, the arms in truth standing either side of the pod beam and lower."))

\ Folded, the ama lies on its side under the pod beam's end, afloat at its
\ own depth; how it is held there is open (V&S 27.8, Q60).
(connect proa.ama.ama :to proa.beam.folding.pod-beam :as ama-stow (turned 270 deg :about x) (on bottom :from top :at 0 mm 385 mm) :envelope 2440 mm 310 mm 750 mm :when folded :rests-on "27.8" :chosen "its outer side level with the pod beam's end, 3960 from the hull's lee side; 310 of air between its top and the pod beam's underside, the ama afloat at its own depth.")

\ The ama on the fork's outer end, by its connector blades.
(connect proa.ama.ama.ama-root :to proa.beam.ama-root :as ama-root :rests-on "27.8" :chosen "the ama's centre under the fork's outer end."
  (connect :carried-by proa.beam.folding.ama-beam (on bottom :at 0 mm 1150 mm) :rests-on "27.8"))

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
    (define wing :kind alternative :rests-on "27.10"
      (choose :because "owner, 2026-12-16 14:26Z to 14:34Z: a wing between fixed stanchions, pitched and flipped in its tip bearings and controlled, gives the performance a passive self-adjusting foil does not; the rigid C cannot turn; the split C's tips swap in and out, it loads its stanchions in bending and twist, and it needs to cross the surface to adjust; the sprung T needs six turning spindles and is passive" :rests-on "27.10")

      \ The wing's positions, one for each bow, and neutral (the wing trailing
      \ at no lift on a slack loop).
      (define first-bow :kind state :rests-on "27.10")
      (define second-bow :kind state :rests-on "27.10")
      (define neutral :kind state :rests-on "27.10")
      (define fore-stanchion :kind part :envelope ? ? ? (off 2 :spaced ? mm :along width) :rests-on "27.10, 28.3" :chosen "the fore station's pair, one each side of the hull, fixed in its sockets; wing shaped fore and aft, the same at both edges; the pull-pull loop inside it to a drum at its head, with the drive and the gauges reading its lift, each of the pair separately (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define fore-wing :kind part :envelope ? ? ? :rests-on "27.10, 28.3" :chosen "across the boat between the fore pair, wholly under water; its section the same top and bottom, nose first, without camber; its pitch read at the wing (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define mid-stanchion :kind part :envelope ? ? ? (off 2 :spaced ? mm :along width) :rests-on "27.10, 28.3" :chosen "the mid station's pair, one each side of the hull, fixed in its sockets; wing shaped fore and aft, the same at both edges; the pull-pull loop inside it to a drum at its head, with the drive and the gauges reading its lift, each of the pair separately (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define mid-wing :kind part :envelope ? ? ? :rests-on "27.10, 28.3" :chosen "across the boat between the mid pair, wholly under water; its section the same top and bottom, nose first, without camber; its pitch read at the wing (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define aft-stanchion :kind part :envelope ? ? ? (off 2 :spaced ? mm :along width) :rests-on "27.10, 28.3" :chosen "the aft station's pair, one each side of the hull, fixed in its sockets; wing shaped fore and aft, the same at both edges; the pull-pull loop inside it to a drum at its head, with the drive and the gauges reading its lift, each of the pair separately (owner, 2026-12-16 14:26Z to 14:34Z).")
      (define aft-wing :kind part :envelope ? ? ? :rests-on "27.10, 28.3" :chosen "across the boat between the aft pair, wholly under water; its section the same top and bottom, nose first, without camber; its pitch read at the wing (owner, 2026-12-16 14:26Z to 14:34Z)."))
    (define rigid-c :kind alternative :rests-on "27.10")
    (define split-c :kind alternative :rests-on "27.10")
    (define sprung-t :kind alternative :rests-on "27.10")
    (define fore-foil-sockets :kind interface :offers taper :on top (off 2 :spaced ? mm :along width) :crosses load :rests-on "27.10")
    (define mid-foil-sockets :kind interface :offers taper :on top (off 2 :spaced ? mm :along width) :crosses load :rests-on "27.10")
    (define aft-foil-sockets :kind interface :offers taper :on top (off 2 :spaced ? mm :along width) :crosses load :rests-on "27.10"))

  \ The drive and the reading of lift: the pull-pull loop and the gauges at
  \ the stanchions chosen; the Bowden cable and lift read from the cables
  \ set aside (owner, 2026-12-16 14:31Z to 14:34Z). In a Bowden cable the
  \ sheath's friction makes the tension at the top differ from that at the
  \ wing, and small corrections lag; kept only as a possible hand override
  \ led to the helm. The cable feels the wing's twisting moment, not its lift.
  (define drive :kind assembly :rests-on "27.10"
    (define pull-pull-loop :kind alternative :rests-on "27.10"
      (choose :because "owner, 2026-12-16 14:31Z to 14:34Z: a closed loop of Dyneema round the pulley at the wing's tip, straight up inside the stanchion to a drum at its head, so the tension read at the top is the tension at the wing; a Bowden cable's sheath friction makes them differ and small corrections lag" :rests-on "27.10"))
    (define bowden-cable :kind alternative :rests-on "27.10"))
  (define lift-reading :kind assembly :rests-on "27.10"
    (define stanchion-gauges :kind alternative :rests-on "27.10"
      (choose :because "owner, 2026-12-16 14:31Z to 14:34Z: lift read from the stanchions, each of a pair separately; the cable feels the wing's twisting moment, not its lift" :rests-on "27.10"))
    (define cable-load :kind alternative :rests-on "27.10"))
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
  (connect (turned 180 deg :about y) :when second-bow :rests-on "27.10" :chosen "about half a circle from the first bow's position (owner: flip 180).")
  (connect (turned ? deg :about y) :when neutral :rests-on "27.10" :chosen "trailing at no lift on a slack loop, the pivot near the nose (owner, 2026-12-16 14:31Z to 14:34Z)."))

(connect proa.foils.form.mid-foil-sockets :to proa.main-hull.main-hull.mid-foil-sockets :as mid-foil-sockets :rests-on "27.10, 28.3"
  (connect :carried-by proa.main-hull.main-hull.skin (on bottom :at 0 mm -510 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :carried-by proa.foils.form.wing.mid-stanchion (on top :at 0 mm 0 mm) :rests-on "27.10")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(connect proa.foils.form.wing.mid-wing :to proa.foils.form.wing.mid-stanchion :as mid-wing-bearings (allows turn :about y) :rests-on "27.10" :chosen "a bearing at each tip; the one joint that sets the pitch and makes the flip at the shunt, driven by the pull-pull loop round a pulley at the tip (owner, 2026-12-16 14:26Z to 14:34Z)."
  (connect (turned 180 deg :about y) :when second-bow :rests-on "27.10" :chosen "about half a circle from the first bow's position (owner: flip 180).")
  (connect (turned ? deg :about y) :when neutral :rests-on "27.10" :chosen "trailing at no lift on a slack loop, the pivot near the nose (owner, 2026-12-16 14:31Z to 14:34Z)."))

(connect proa.foils.form.aft-foil-sockets :to proa.main-hull.main-hull.aft-foil-sockets :as aft-foil-sockets :rests-on "27.10, 28.3"
  (connect :carried-by proa.main-hull.main-hull.skin (on bottom :at -2900 mm -510 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :carried-by proa.foils.form.wing.aft-stanchion (on top :at 0 mm 0 mm) :rests-on "27.10")
  (connect :released :when aground :rests-on "27.6")
  (connect :released :when raft :rests-on "22"))
(connect proa.foils.form.wing.aft-wing :to proa.foils.form.wing.aft-stanchion :as aft-wing-bearings (allows turn :about y) :rests-on "27.10" :chosen "a bearing at each tip; the one joint that sets the pitch and makes the flip at the shunt, driven by the pull-pull loop round a pulley at the tip (owner, 2026-12-16 14:26Z to 14:34Z)."
  (connect (turned 180 deg :about y) :when second-bow :rests-on "27.10" :chosen "about half a circle from the first bow's position (owner: flip 180).")
  (connect (turned ? deg :about y) :when neutral :rests-on "27.10" :chosen "trailing at no lift on a slack loop, the pivot near the nose (owner, 2026-12-16 14:31Z to 14:34Z)."))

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

## `--trail`, `:serves`, `:driven`

Not built: the item halted at S1, before S3 to S5. There is no `--trail` print, and no `:serves` or `:driven` line, to show or read aloud.

## Files

- **New:** `crates/cad-vocab/tests/nested/reorder.cad`.
- **Changed:**
  - `crates/cad-vocab/src/brief/boxes.rs` (S0: `at_start` and the `Rest` record, `Arrangement::track`);
  - `crates/cad-vocab/src/brief/movement.rs` (S0: `stops`);
  - `crates/cad-vocab/src/pack/brief.dsl` (S0: the movement note);
  - `crates/cad-vocab/src/brief/nested.rs` (S1);
  - `crates/cad-vocab/tests/brief_movement.rs` (S0) and `crates/cad-vocab/tests/nested.rs` (S1).
- **Public API:** unchanged. No baseline or budget moved.
- **Not touched:** `domains/`, `briefs/`, `docs/eop/`, and the owner's untracked files (`briefs/proa.cad.bak`, `domains/proa_v3.cad`, `.DS_Store`).

## Tests

- **Step gate:** `scripts/check-step.sh --paths …`, paths one by one, run under bash. S0 green in 147 s; S1 green in 141 s. Each was red first on fmt or clippy and fixed before its commit.
- **Item gate:** `scripts/check-item.sh`, once, at 60591d4: green, **158 s**. 1,455 passed, 0 failed, 63 ignored. 0 facts differ.
- **New tests, all passing:** `brief_movement.rs`, 2 (`a_freedom_against_its_track_rests_at_the_far_end`, `a_slider_s_length_is_its_side_s_where_given`); `nested.rs`, 1 (`the_nested_print_puts_each_maker_before_what_names_it`). Each was seen red first. The twins' tests (`each_nested_twin_reads_as_its_flat_fixture`, `the_printer_writes_each_twin_and_reads_it_back` and the rest) are green with the hatch and the rewritten F1, F4 and kit fixtures.
- **The owner's files** were measured by the session, never by a test (cad-core-089): the baseline and the comparisons above.

## Deviations (with reasons)

1. **cad-core-107's test `a_slider_rests_at_its_track_s_start` is restated.** It wrote F4 with `:along height -5600 mm` to show a value below the start not met. Under ruling (a) that freedom rests at the far end, and its stops are met. The test now says the same thing with no distance and limits of -100 mm and 5600 mm, and reads the same line, "stop it at 0 mm, where it rests at the track's start: not met".
2. **S1 is committed though the item halted at S1.** It is the one command that reproduces the halt, and its own tests are green. cad-core-103 committed its S4 printer on the same grounds, and that was accepted. As of 60591d4, `--print nested` on the 20 footer gives a print that reads back with no refusal but with different boxes. Before, it gave a print that was refused.
3. **A comment can stand before the module that moved up.** The comment rule is cad-core-103's: before the next statement that keeps its written place. When a later module moves up, a comment written before the earlier statement it skipped now stands before that module. See the fixture's "the lashing is made before the arm …". No statement moves because of it.
4. **The test compares the fixture's reports with each line's names as a set.** That is wider than cad-core-103's "lines as a set", because the order printed reorders names within a line (`taking …`, `not yet in: …`). The words of every verdict are compared. The session's comparison of the owner's files used both: line for line, and words within a line as a set.
5. **The halt's stop condition reads "gives a different verdict".** I read the boxes, what is placed and the figure a limit is met at as verdicts. No `met` turns to `not met` in the 20 footer, but what is placed and the figures differ in every state.

## Open questions

1. **The halt.** The ruled order moves a module ahead of one written before it, and the boxes' ground is the tree's first box. In the 20 footer that ground changes, and every state's boxes with it. Which rules?
   - (a) A statement naming a later maker is printed after, at the margin, as a ring's line is, even where an order exists. The modules then stay in written order.
   - (b) The boxes' ground is taken from something that does not move with the print: the first part written in the flat statements (which the nested reader would then have to keep), or a ground the brief states (a new slot).
   - (c) The owner reorders the 20 footer, declaring `folded` (or `beam`) before `ama`, as the 39 footer has it.
   - (d) Something else.
2. **Words within a line in another order** (Deviation 4): a module printed earlier lists its parts earlier in "taking …" and "not yet in: …". Is that a "different verdict"? I took it not to be. The 39 footer has 11 such lines.

## R/T

R: S0 built (the slider's start by the freedom, and its length by its side). S1 built (each maker before what names it; a ring's line at the margin, said). Both proven on fixtures and green. Every owner file reads the same flat, and all but the 20 footer read back the same nested. T: the 20 footer, printed in the ruled order, puts its boxes on another ground (the halt). S2 to S5 wait on the ruling.

## Notes for a later session (AGENTS rule 18)

- **The order is three functions** in `brief/nested.rs`:
  - `references` finds each statement's makers;
  - `precedence` turns each reference into a `Before` between two siblings under their shared encloser;
  - `arrange` orders one sibling set, or returns the ring's line to lift.

  `nested` loops: on a ring it sets the line's encloser to `None` and its name to its path from the product, then builds the tree again. A line already at the margin is not lifted twice; the loop ends there.
- **Lifting changes the print's text only.** A lifted line expands back to the same flat statement, so the reader and the engine see nothing of it.
- **Boxes are placed from the tree's first box** (`boxes.rs` `arrangement`). Anything that changes the order of the statements reaching the engine can move the ground: watch briefs whose first parts have `?` in their envelopes, as the 20 footer's main hull does.
- **The owner-file comparison** uses a copy of the tree in `/tmp` with `docs/` and `domains/` linked, so that a print's report finds its V&S and domain. Without that, a print in `/tmp` reports the V&S as not found, which looks like a difference but is not. BSD `awk` has no `asort`; sort each line's words in Python.
- **S0's `Rest`** carries `against` and `named` into `Arrangement::track`, which `movement::stops` reads. The freedom's sense is found from the joint between the slider's part and the track's part, by its ends.

## Cleanup

- Removed `/tmp/cc105` (the baseline builds and prints, the copy of the tree, the scripts).
- `target/` is kept: 436 GB free, above 200 GB.
- No database touched; no other repository touched.
