# Receipt: cad-core-103 — HALT at S4: the brief written nested; what a thing serves (build)

## ID

cad-core-103, row T9.7. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "The owner on nesting" and "Rulings on cad-core-102 and its R2"; the design is receipt cad-core-102, answers 1 to 7. Branch `main`.

**HALT at S4, on the prompt's stop condition "an expansion puts a reference before its maker in a committed brief".** Both proa designs, printed nested by the engine, name the state `folded` on a line that comes before the line declaring it. The reader refuses that. Details are under "The halt". I did not work round it. S5 to S8 are not built: `:rests-on` inherited, `:serves`, `--trail` and `:carried` → `:driven`.

| commit | slice |
| --- | --- |
| 846c399 | S0, the six nested twins and their red test |
| cadfd3d | S1, the tokens |
| e65aaa4 | S2, the statements (`brief/nested.rs`) |
| 624f998 | S3, value groups in the signatures; Appendix F regenerated |
| 10728b3 | S4, the printer, `--print nested|flat`; where the halt was found |
| (this receipt) | |

**The build that has it:** `main` at 10728b3. The prints below are from `check_brief`, built in the test-release profile at 10728b3.

**check-item green; not pushed.** `scripts/check-item.sh` ran once, at 10728b3: green, **161 s**. The item halted, so under rule 19 it is not pushed. Commits not mine also lie under mine on `main`, past `origin/main`: the ruler's and cad-core-101's, and e0bf286, which landed on `main` after this session began.

**No other stop condition was met.**
- **No committed `.cad` reads to different tokens.** S1's test reads every `.cad` under `examples/` and every crate's `tests/`, the nested twins and the fuzz corpus aside, and finds no `Open` or `Close` token. A file with neither reads to the tokens it did. At S1's commit the test also read `briefs/` and `domains/`, and was green with them. See Deviation 1 for why it no longer reads them.
- **No verdict differs between a fixture's flat and nested forms** (F1 to F6). The 39 footer's verdicts are not compared, because its nested form is refused (the halt).
- **The owner's files read the same.** Both frozen briefs, both proa designs, the lathe's brief and both committed domains read byte for byte as before. I built `check_brief` at e0bf286 (before my first commit) in a `/tmp` worktree and compared twelve reports with `diff`; all twelve are the same:
  - the seven files' reports;
  - `briefs/proa.cad --against domains/proa_v1.cad`, `briefs/proa-20.cad --against domains/proa_v1.cad` and `domains/proa_v2.cad --against domains/proa_v1.cad`;
  - `briefs/proa.cad --rests-on nothing` and `--chosen`.
  No "rests on" count moved, since S5 is not built.
- **No recorded fact of any corpus differs:** conformance in check-item, t6 53 examples, toolroom 49, proa 18, 0 facts differ from 1.1.4.

## The halt

A statement nested where its path is, with the tree kept in written order, comes before the state it names when two things are true:
- its path is under a module (or a connection) written earlier;
- the state is declared under a module written later.

Flat, the line sits at the end of the brief, after both. Nested, it moves up into its parent. Three cases, all naming `folded`, which is declared under `beam.folding`:

1. **`briefs/proa.cad` line 313**, `require proa.ama.ama :clear-of proa.main-hull.main-hull :when folded …`. It sits inside `proa.ama.ama`. The module `ama` is written at line 107, before `beam` (line 115), whose variation declares `folded` (line 118). Nested, the requirement is line 123 and `folded` comes later.
2. **`briefs/proa-20.cad` line 257**, the same requirement. Nested line 79.
3. **`briefs/proa-20.cad` line 78**, `connect proa-20.collar-bolt-ropes :released :when folded`. It sits inside its connection, made at line 45, before `proa-20.beam.folding.folded` (line 75). Nested line 57.

Reproduced with the engine alone (the owner's files read, never written; the prints go to `/tmp`):
```
scripts/check-brief.sh briefs/proa.cad --print nested > /tmp/proa-nested.cad
scripts/check-brief.sh /tmp/proa-nested.cad
refused
  line 123  C0097 brief: line 123: `:when folded` names no state declared above it

scripts/check-brief.sh briefs/proa-20.cad --print nested > /tmp/proa-20-nested.cad
scripts/check-brief.sh /tmp/proa-20-nested.cad
refused
  line 57  C0097 brief: line 57: `:when folded` names no state declared above it
  line 79  C0097 brief: line 79: `:when folded` names no state declared above it
```
The nested print around case 1 (lines 114 to 124, long lines cut):
```
(define ama :kind module :provides "holds the ama at sailing width and folds it in, afloat" :rests-on "23.3, 27.8"

  \ The ama: straight and round, so as wide as it is deep. Loaded it floats
  \ 260 deep: z 280 to 1030.
  (define ama :kind part :envelope 8100 mm 750 mm 750 mm :rests-on "25.2, 28.2, 28.3"
    (define ama-root :kind interface :offers face :on top :crosses load :rests-on "27.8")
    (define ama-board-cassette :kind interface :offers face (on bottom :at 0 mm 0 mm) (allows slide :about z) :crosses load …)
    (require :locked-to proa.main-hull.main-hull :when sailing :rests-on "27.8" :says "…")
    (require :clear-of proa.main-hull.main-hull :when folded :rests-on "27.8" :says "…")
    (require :needs trials :says "…" :rests-on "21")))
```

**Why I did not work round it.** Each way out changes something ruled:
- moving the module `beam` above `ama` departs from the order written;
- leaving the requirement at the product's level, named `ama.ama`, departs from "a statement sits inside the thing its path is under";
- letting a `:when` name a state declared later changes the reader's check for every flat brief too.

cad-core-102 did not meet this case: its prototype measured only the 39 footer's first 80 statements, and the requirement is statement 290-odd. Its claim, "no reference before its maker", held on what it measured. Both frozen briefs and both domains print nested and read back the same.

**The question for the ruler** is open question 1.

## Done

### S0, the nested twins (846c399)
- Wrote `crates/cad-vocab/tests/nested/f1…f6.cad`, the nested twins of the movement fixtures, in cad-core-101's form (direction and distance).
- Wrote `tests/nested.rs`, which tests that each twin checks with no problem and reads to its flat twin's report (the lines it cites aside).
- Red observed: every nested line was refused ("`(define` is no verb of a brief"). The tests were committed `#[ignore]`d, the way cad-core-100 S0 committed its red tests, and S2 un-ignored them.

### S1, the tokens (cadfd3d)
- `reader.rs`:
  - `(head`, the bracket hugging its head, is `TokenKind::Open(head)`;
  - a `)` after a word, a unit, a text or another `)` is `TokenKind::Close` (`deg)` is a unit and a close);
  - `( a -- b )` stays the stack comment;
  - a `)` inside a word stays the word's (`a)b`);
  - `(:at` stays a word.
- A program that reads a bracket has an unknown word.
- Every exhaustive match over `TokenKind` takes the two new variants, with no wildcard arms.
- The corpus test is described above.
- Public API: two variants, no function. The ratchet and the baseline are updated.

### S2, the statements (e65aaa4)
- `brief/nested.rs` is the one seam. A brief whose second statement opens with a bracket is nested. It is expanded line for line into the flat statements it says, each on its head's line, and the flat text is then read by today's reader, unchanged. So paths, lines and `said` (the expanded text) are the flat form's.
- How a nested statement's subject is named:
  - from its encloser, by its own name (`(define sockets …)`), or by none where it is about the encloser itself (`(require :held …)`);
  - a connection that joins two things sits at the product's level, its path the product's and its `:as` name, its ends written in full;
  - a value's group has its head's colon put back and its brackets dropped.
- A number with no unit (a `?`, a count) is mapped back to where the nested file wrote it.
- **Refused, each at its line, each with a test:**
  - a flat line in a nested brief;
  - a bracket in a flat brief;
  - the product's line bracketed;
  - an indent that disagrees with the brackets (two spaces for each statement it sits inside; the Law 10 guard);
  - deeper than five;
  - a subject written in full inside its encloser;
  - a joining connection inside a statement, or an end of one not written in full;
  - a `(` not closed, or a `)` that closes nothing or stands on its own line;
  - a statement not on its own line;
  - a group not closed on its line, or a group inside a group.
- A refused line keeps its place, so the lines after it are read where they sit (tested).
- **Verdicts:** F1 to F6 read the same report in both forms, the same lines as a set and each section's lines the same.
  - The one order difference is the one cad-core-102 answer 3 predicted. F6 nested lists `require box.select.drive :carried` after `travel`'s requirements, where its freedom sits; flat lists it before them, where it is written. No verdict moves. It is tested both ways.

### S3, value groups in the signatures (624f998)
- The brief pack gains `:groups`: each group's head and the companions it takes.
  - `define`: `(about :tilted :toward :all-round)`, `(along :in-steps)`, `(off :spaced :along)`, `(on :at)`, `(allows :about)`, `(from :to)`;
  - `require`: `(held :at)`;
  - `connect`: `(on :from :at :inside)`, `(turned :about)`, `(allows :about)`.
- The lexicon reads them, and the signature shows them, as Appendix F prints it: `( -- ) groups (held :at)`.
- The nested reader refuses a group its verb's signature does not have, naming the groups it has. It also refuses a companion its head does not take, naming what the head takes.
- Appendix F regenerated (three rows); Appendix G current.

### S4, the printer (10728b3)
- `scripts/check-brief.sh <file> --print nested|flat` writes to standard output only, never in place. The functions are `api::brief::print::in_nested_form` and `in_flat_form`.
- **Flat to nested,** by path:
  - each statement sits inside the thing its path is under: a `define`'s or a joining connection's path is a maker; a statement whose subject is a maker sits in it with no name, else in the maker of its longest prefix, named by the rest;
  - the tree is printed in written order;
  - a group is bracketed where its companions follow it, or where its value is a direction and its distance (`(about length 90 deg)`, `(along height -5800 mm)`); a single value stays plain;
  - comments go before the statement they preceded, or, where that statement moved, before the next statement that keeps its place (the longest run in written order);
  - each statement moved is named on standard error.
- **Nested to flat,** by the expansion; comments at the margin.
- **Tests:**
  - each twin is the printer's own print of its flat fixture (F3's and F6's comments and blank lines changed to the printer's), and nested to flat to nested is the identity;
  - flat to nested to flat keeps every statement;
  - the statements moved on F1 to F6 are 5, 0, 16, 8, 8 and 16, as cad-core-102 measured;
  - both frozen briefs print nested and read back the same.
- **The 39 footer** (`briefs/proa.cad`, read only): printed nested, 41 statements move. The first 80 statements alone, printed nested: 15 move, as cad-core-102 measured. Read back whole, the print is refused at line 123, which is the halt.
- **Measured once by the session, not in a test:** the lathe's brief and both domains print nested and read back the same, with the same report. The 20 footer's print is refused at lines 57 and 79 (the halt). See Deviation 1.

### Not built (the halt)
S5 (`:rests-on` inherited by path, the printer leaving it out), S6 (`:serves`), S7 (`--trail`) and S8 (`:carried` renamed `:driven`).

## F1, F4 and F6, flat and nested

A terminal cannot set these side by side, so each is shown flat, then nested. The flat files are `crates/cad-vocab/tests/movement/`, the nested `crates/cad-vocab/tests/nested/`. Each nested text is the engine's own print, but for its first comment line.

### F1, flat
```
\ F1, the proa's folding beam (cad-core-099, answer 4; build cad-core-100; direction and distance, cad-core-101)
define proa :kind product
define proa.beam :kind module :provides "holds the ama to the hull"
define proa.beam.folding :kind alternative
define proa.beam.folding.pod-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.ama-beam :kind part :envelope 2400 mm 300 mm 250 mm
define proa.beam.folding.deployed :kind state
define proa.beam.folding.folding :kind state
define proa.beam.folding.folded :kind state

\ intent
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1 :on right :from left
define proa.beam-fold.fold :kind freedom :about length 90 deg :along length -2400 mm :along height 275 mm
require proa.beam-fold.fold :held :at 0 deg :when deployed
require proa.beam-fold.fold :held :at 90 deg :when folded

\ means
define proa.beam.folding.pod-beam.sockets :kind interface :offers bore :on right :off 4 :about length
define proa.beam.folding.ama-beam.spigots :kind interface :offers journal :on left :off 4 :about length
connect proa.beam.folding.ama-beam.spigots :to proa.beam.folding.pod-beam.sockets :as fold-sockets
define proa.beam.folding.pod-beam.clamps :kind interface :offers clamp :on right :off 4
define proa.beam.folding.ama-beam.clamps :kind interface :offers clamp :on left :off 4
connect proa.beam.folding.ama-beam.clamps :to proa.beam.folding.pod-beam.clamps :as fold-clamps
connect proa.fold-sockets :released :when folding
connect proa.fold-sockets :released :when folded
connect proa.fold-clamps :released :when folding
connect proa.fold-clamps :released :when folded
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold-linkage
connect proa.fold-linkage :considered "a linkage whose path turns the ama on its side as it swings over the pod"
connect proa.fold-linkage :released :when deployed
```
### F1, nested
```
\ F1, the proa's folding beam, nested (cad-core-102, answer 1; build cad-core-103): the twin of movement/f1_folding_beam.cad
define proa :kind product
(define beam :kind module :provides "holds the ama to the hull"
  (define folding :kind alternative
    (define pod-beam :kind part :envelope 2400 mm 300 mm 250 mm
      (define sockets :kind interface :offers bore :on right :off 4 :about length)
      (define clamps :kind interface :offers clamp :on right :off 4))
    (define ama-beam :kind part :envelope 2400 mm 300 mm 250 mm
      (define spigots :kind interface :offers journal :on left :off 4 :about length)
      (define clamps :kind interface :offers clamp :on left :off 4))
    (define deployed :kind state)
    (define folding :kind state)
    (define folded :kind state)))

\ intent
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as beam-fold :freedoms 1 (on right :from left)
  (define fold :kind freedom (about length 90 deg) (along length -2400 mm) (along height 275 mm)
    (require (held :at 0 deg) :when deployed)
    (require (held :at 90 deg) :when folded)))

\ means
(connect proa.beam.folding.ama-beam.spigots :to proa.beam.folding.pod-beam.sockets :as fold-sockets
  (connect :released :when folding)
  (connect :released :when folded))
(connect proa.beam.folding.ama-beam.clamps :to proa.beam.folding.pod-beam.clamps :as fold-clamps
  (connect :released :when folding)
  (connect :released :when folded))
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold-linkage
  (connect :considered "a linkage whose path turns the ama on its side as it swings over the pod")
  (connect :released :when deployed))
```
### F4, flat
```
\ F4, the proa's mast halyard, the owner's test (cad-core-099, answer 4; build cad-core-100, direction and distance and its rope readings cad-core-101)
define rig :kind product
define rig.mast :kind part :envelope 150 mm 150 mm 7000 mm
define rig.sail :kind part :envelope 2500 mm 10 mm 5800 mm
define rig.halyard :kind part :envelope 14000 mm 8 mm 8 mm
define rig.hoisted :kind state
define rig.lowered :kind state

\ intent
connect rig.sail :to rig.mast :as hoist :freedoms 1
\ the sail rests where it is drawn, hoisted, its luff in the track; lowered, it comes down the track's length
define rig.hoist.luff :kind freedom :along height -5800 mm
require rig.hoist.luff :held :at 0 mm :when hoisted
require rig.hoist.luff :at -5800 mm :when lowered

\ means
define rig.mast.track :kind interface :offers slideway :on back :at 0 mm -100 mm :about height :envelope 20 mm 30 mm 5800 mm
define rig.sail.luff :kind interface :offers slideway :on front :about height
connect rig.sail.luff :to rig.mast.track :as luff-track
define rig.sail.head :kind interface :offers eye :on top
define rig.halyard.head-end :kind interface :offers rope-end
connect rig.halyard.head-end :to rig.sail.head :as halyard-shackle
define rig.mast.sheave :kind interface :offers sheave :on top
define rig.halyard.run :kind interface :offers rope
connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave
define rig.mast.cleat :kind interface :offers cleat :on front :at 0 mm -2500 mm
define rig.halyard.tail :kind interface :offers rope
connect rig.halyard.tail :to rig.mast.cleat :as halyard-cleat
connect rig.halyard-cleat :released :when lowered
```
### F4, nested
```
\ F4, the proa's mast halyard, nested (cad-core-102, answer 1; build cad-core-103): the twin of movement/f4_halyard.cad
define rig :kind product
(define mast :kind part :envelope 150 mm 150 mm 7000 mm
  (define track :kind interface :offers slideway (on back :at 0 mm -100 mm) :about height :envelope 20 mm 30 mm 5800 mm)
  (define sheave :kind interface :offers sheave :on top)
  (define cleat :kind interface :offers cleat (on front :at 0 mm -2500 mm)))
(define sail :kind part :envelope 2500 mm 10 mm 5800 mm
  (define luff :kind interface :offers slideway :on front :about height)
  (define head :kind interface :offers eye :on top))
(define halyard :kind part :envelope 14000 mm 8 mm 8 mm
  (define head-end :kind interface :offers rope-end)
  (define run :kind interface :offers rope)
  (define tail :kind interface :offers rope))
(define hoisted :kind state)
(define lowered :kind state)

\ intent
(connect rig.sail :to rig.mast :as hoist :freedoms 1
  \ the sail rests where it is drawn, hoisted, its luff in the track; lowered, it comes down the track's length
  (define luff :kind freedom (along height -5800 mm)
    (require (held :at 0 mm) :when hoisted)
    (require :at -5800 mm :when lowered)))

\ means
(connect rig.sail.luff :to rig.mast.track :as luff-track)
(connect rig.halyard.head-end :to rig.sail.head :as halyard-shackle)
(connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave)
(connect rig.halyard.tail :to rig.mast.cleat :as halyard-cleat
  (connect :released :when lowered))
```
### F6, flat
```
\ F6, a dog clutch sliding on a gear shaft between two gears (cad-core-099, answer 4; build cad-core-100)
define box :kind product
define box.shaft :kind part :envelope 300 mm 40 mm 40 mm
define box.first-gear :kind part :envelope 20 mm 120 mm 120 mm
define box.clutch :kind part :envelope 40 mm 70 mm 70 mm
define box.second-gear :kind part :envelope 20 mm 100 mm 100 mm
define box.first :kind state
define box.neutral :kind state
define box.second :kind state

define box.shaft.splines :kind interface :offers spline :about length
define box.clutch.splines :kind interface :offers spline :about length
define box.shaft.first-seat :kind interface :offers journal :about length
define box.first-gear.bore :kind interface :offers bore :about length
define box.shaft.second-seat :kind interface :offers journal :about length
define box.second-gear.bore :kind interface :offers bore :about length

\ intent; the joints are clicks, so each is also one of its own means
connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1
define box.select.travel :kind freedom :along length :in-steps
define box.select.drive :kind freedom :about length
require box.select.drive :carried
limit box.select.travel :at-least -8 mm
limit box.select.travel :at-most 8 mm
require box.select.travel :at -8 mm :when first
require box.select.travel :at 0 mm :when neutral
require box.select.travel :at 8 mm :when second

connect box.first-gear.bore :to box.shaft.first-seat :as first-on-shaft :freedoms 1
define box.first-on-shaft.turn :kind freedom :about length :all-round
require box.first-on-shaft.turn :held :when first

connect box.second-gear.bore :to box.shaft.second-seat :as second-on-shaft :freedoms 1
define box.second-on-shaft.turn :kind freedom :about length :all-round
require box.second-on-shaft.turn :held :when second

\ the rest of the means
define box.shaft.first-shoulders :kind interface :offers shoulder :off 2 :about length
define box.first-gear.faces :kind interface :offers face :off 2 :about length
connect box.first-gear.faces :to box.shaft.first-shoulders :as first-shoulders
define box.clutch.first-dogs :kind interface :offers dog :on left
define box.first-gear.dogs :kind interface :offers dog :on right
connect box.clutch.first-dogs :to box.first-gear.dogs :as first-dogs
connect box.first-dogs :released :when neutral
connect box.first-dogs :released :when second
define box.shaft.second-shoulders :kind interface :offers shoulder :off 2 :about length
define box.second-gear.faces :kind interface :offers face :off 2 :about length
connect box.second-gear.faces :to box.shaft.second-shoulders :as second-shoulders
define box.clutch.second-dogs :kind interface :offers dog :on right
define box.second-gear.dogs :kind interface :offers dog :on left
connect box.clutch.second-dogs :to box.second-gear.dogs :as second-dogs
connect box.second-dogs :released :when first
connect box.second-dogs :released :when neutral
```
### F6, nested
```
\ F6, a dog clutch sliding on a gear shaft between two gears, nested (cad-core-102, answer 1; build cad-core-103): the twin of movement/f6_dog_clutch.cad
define box :kind product
(define shaft :kind part :envelope 300 mm 40 mm 40 mm
  (define splines :kind interface :offers spline :about length)
  (define first-seat :kind interface :offers journal :about length)
  (define second-seat :kind interface :offers journal :about length)
  (define first-shoulders :kind interface :offers shoulder :off 2 :about length)
  (define second-shoulders :kind interface :offers shoulder :off 2 :about length))
(define first-gear :kind part :envelope 20 mm 120 mm 120 mm
  (define bore :kind interface :offers bore :about length)
  (define faces :kind interface :offers face :off 2 :about length)
  (define dogs :kind interface :offers dog :on right))
(define clutch :kind part :envelope 40 mm 70 mm 70 mm
  (define splines :kind interface :offers spline :about length)
  (define first-dogs :kind interface :offers dog :on left)
  (define second-dogs :kind interface :offers dog :on right))
(define second-gear :kind part :envelope 20 mm 100 mm 100 mm
  (define bore :kind interface :offers bore :about length)
  (define faces :kind interface :offers face :off 2 :about length)
  (define dogs :kind interface :offers dog :on left))
(define first :kind state)
(define neutral :kind state)
(define second :kind state)


\ intent; the joints are clicks, so each is also one of its own means
(connect box.clutch.splines :to box.shaft.splines :as select :freedoms 1
  (define travel :kind freedom (along length :in-steps)
    (limit :at-least -8 mm)
    (limit :at-most 8 mm)
    (require :at -8 mm :when first)
    (require :at 0 mm :when neutral)
    (require :at 8 mm :when second))
  (define drive :kind freedom :about length
    (require :carried)))

(connect box.first-gear.bore :to box.shaft.first-seat :as first-on-shaft :freedoms 1
  (define turn :kind freedom (about length :all-round)
    (require :held :when first)))

(connect box.second-gear.bore :to box.shaft.second-seat :as second-on-shaft :freedoms 1
  (define turn :kind freedom (about length :all-round)
    (require :held :when second)))

\ the rest of the means
(connect box.first-gear.faces :to box.shaft.first-shoulders :as first-shoulders)
(connect box.clutch.first-dogs :to box.first-gear.dogs :as first-dogs
  (connect :released :when neutral)
  (connect :released :when second))
(connect box.second-gear.faces :to box.shaft.second-shoulders :as second-shoulders)
(connect box.clutch.second-dogs :to box.second-gear.dogs :as second-dogs
  (connect :released :when first)
  (connect :released :when neutral))
```

## The 39 footer's first 80 statements, printed nested by the engine

These are the first 80 statements of `briefs/proa.cad` at 10728b3, comments left out for length, as `check_brief --print nested` writes them. A copy was made in `/tmp`, the owner's file read and never written.

The print moved 15 statements from their written place:
- `define proa.main-hull.main-hull.collar-bolt-ropes`
- `define proa.main-hull.main-hull.beam-root`
- `define proa.main-hull.main-hull.dagger-cassettes`
- `define proa.leeward-buoyancy.lee-collar.collar-bolt-ropes`
- `define proa.ama.ama.ama-root`
- `define proa.ama.ama.ama-board-cassette`
- `define proa.beam.folding.pod-beam.beam-sockets`
- `define proa.beam.folding.pod-beam.mast-step`
- `define proa.beam.folding.ama-beam.beam-sockets`
- `define proa.beam.beam-root`
- `define proa.beam.ama-root`
- `define proa.lateral-plane.ama-board`
- `define proa.lateral-plane.ama-board.ama-board-cassette`
- `choose proa.foils.form.wing`
- `define proa.foils.form.wing.first-bow`

```
define proa :kind product :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.34.md" :domain "../domains/proa_v2.cad" :rests-on "27, 28"
(define sailing :kind state :rests-on "22")
(define folding :kind state :rests-on "27.8")
(define aground :kind state :rests-on "27.6")
(define raft :kind state :rests-on "22, 23.7")
(define main-hull :kind module :provides "carries the rig, the crew and the helm; double-ended, either end the bow in turn; its skeleton carries every load to the spine, and its interfaces set the layout" :rests-on "20, 23.1, 27.2"
  (define main-hull :kind assembly :rests-on "23.1, 25.1, 27.2" :chosen "an assembly, as the domain has it (v2): the main hull is a generic proa domain assembly (owner, 2026-12-16 13:59Z); its skin and its spine are inside it"
    (define skin :kind part :envelope 11900 mm 2440 mm 1890 mm :rests-on "25.1, 28.2, 28.3" :chosen "the hull skin, the box the main hull was as a part; first, so the ground")
    (define spine :kind part :envelope 11500 mm 300 mm 1080 mm :rests-on "27.2, 28.3")
    (define collar-bolt-ropes :kind interface :offers face (on front :at 0 mm -15 mm) (off 2 :spaced 3500 mm :along length) :crosses load :rests-on "27.4")
    (define beam-root :kind interface :offers face (on back :at 0 mm 645 mm) :crosses load :rests-on "20, 23.3, 27.2, 27.8" :chosen "carried by the spine: the pod beam's root runs on across the hull to it (owner, 2026-12-16 12:59Z and 13:03Z: the beam's interface is the skeleton's; 13:59Z: the skeleton is the main hull's). On the hull's back at z 1590, the middle of the pod beam's depth, 1340 to 1840: above the spine's top at 1080, so how the root reaches the spine is not said.")
    (define dagger-cassettes :kind interface :offers face (on bottom :at 0 mm -360 mm) (off 2 :spaced 5200 mm :along length) (allows slide :about z) :crosses load :rests-on "27.2, 27.9, 28.3" :chosen "carried by the skeleton, bonded beside the spine's web (owner, 2026-12-16 12:59Z: the dagger board cassettes are the skeleton's)."))
  (define ring-frame :kind part :envelope ? ? ? (off ? :spaced 914 mm :along length) :rests-on "27.2" :chosen "about 3 ft (914) apart, for now (owner, 2026-12-16 13:03Z).")
  (define lifting-foil-frame :kind part :envelope ? ? ? :rests-on "27.2, 27.10" :chosen "the ring frame at the lifting foil's station, amidships (owner, 2026-12-16 13:03Z: the sockets on the skeleton and its ring frames).")
  (define end-foil-frame :kind part :envelope ? ? ? (off 2 :spaced 5800 mm :along length) :rests-on "27.2, 27.10, 28.3" :chosen "the ring frames at the fore and aft foils' stations, x = ±2900 (owner, 2026-12-16 13:03Z).")
  (define sleeping-pod :kind part :envelope 2000 mm 800 mm 550 mm (off 2 :spaced 7370 mm :along length) :rests-on "27.2, 28.5" :chosen "2 m long as ruled; 800 wide at the head and 550 floor to deck, the spine study's; centred at x = ±3685, the middle of the study's end bays, 2600 to 4770.")
  (define stowage-tube :kind part :envelope 1800 mm 680 mm 490 mm (off 2 :spaced 7000 mm :along length) :rests-on "27.2, 28.5" :chosen "x = 2600 to 4400 as the study's, so centred at ±3500; 680 wide at its top, 490 from the keel to the pod's floor; one box an end for the study's pair either side of the low web."))
(define leeward-buoyancy :kind module :provides "carries buoyancy high and to leeward, so that the boat is not capsized when pressed" :rests-on "23.6, 27.4"
  (define lee-collar :kind part :envelope 2500 mm 300 mm 300 mm (off 2 :spaced 3500 mm :along length) :rests-on "27.4, 28.3"
    (define collar-bolt-ropes :kind interface :offers face :on back :crosses load :rests-on "27.4")))
(define ama :kind module :provides "holds the ama at sailing width and folds it in, afloat" :rests-on "23.3, 27.8"
  (define ama :kind part :envelope 8100 mm 750 mm 750 mm :rests-on "25.2, 28.2, 28.3"
    (define ama-root :kind interface :offers face :on top :crosses load :rests-on "27.8")
    (define ama-board-cassette :kind interface :offers face (on bottom :at 0 mm 0 mm) (allows slide :about z) :crosses load :rests-on "27.9, 28.3")))
(define beam :kind module :provides "joins the ama to the main hull" :rests-on "23.3, 27.8"
  (define folding :kind alternative :rests-on "23.3, 27.8" :chosen "the domain's folding beam (domain v2; owner, 2026-12-16 14:52Z: one beam, either fixed or folding)"
    (define deployed :kind state :rests-on "23.3, 27.8" :chosen "the folding beam's positions, deployed and folded (owner, 2026-12-16 14:54Z); the transit, folding, stays this design's own state")
    (define folded :kind state :rests-on "27.8")
    (choose :because "it folds afloat to motor into and out of a marina berth (owner, 2026-12-10 21:00Z; V&S 27.8)" :rests-on "27.8")
    (define pod-beam :kind part :envelope 2440 mm 1520 mm 500 mm :rests-on "27.8, 28.3" :chosen "its box is the overhang beyond the hull's flare; its root runs on across the hull to the spine, inside the hull's box. 2440 fore and aft as at the cabin; it tapers to 1830 at its end."
      (define beam-sockets :kind interface :offers face (on back :at 0 mm -155 mm) (off 2 :spaced 1840 mm :along length) :crosses load :rests-on "27.8, 28.3")
      (define mast-step :kind interface :offers face (on top :at ? mm ? mm) (allows turn :about z) :crosses load :rests-on "24, 28.3" :chosen "on the pod beam's root, as the 20 footer's, for now (owner, 2026-12-16 13:22Z); 1970 from the hull's lee side (V&S 28.3), where the root runs inside the hull, outside the pod beam's box: so where on it is not said."))
    (define ama-beam :kind part :envelope 2540 mm 2300 mm 810 mm :rests-on "27.8, 28.3" :chosen "its box is the reach beyond the pod beam's end; the tines' lap of 1220 lies in the pod beam's edge channels, inside the pod beam's box. 2540 across the tines' tails (2290 apart, each 250 wide). 810 deep: its top level with the pod beam's, its outer end curved down to the ama's top with its connector blades; a tine itself is 350 deep."
      (define beam-sockets :kind interface :offers face :on front (off 2 :spaced 1840 mm :along length) :crosses load :rests-on "27.8, 28.3")))
  (define beam-root :kind interface :offers face :on front :crosses load :rests-on "27.8")
  (define ama-root :kind interface :offers face (on bottom :at 0 mm 1150 mm) :crosses load :rests-on "27.8"))
(connect proa.leeward-buoyancy.lee-collar.collar-bolt-ropes :to proa.main-hull.main-hull.collar-bolt-ropes :as collar-bolt-ropes :rests-on "27.4" :chosen "its top level with the deck, z 1080."
  (connect :carried-by proa.main-hull.main-hull.skin (on front :at 0 mm -15 mm) :rests-on "27.2" :chosen "lands on the hull skin, as it did on the hull; the load carried through to the skeleton, as said above")
  (connect :released :when folded :rests-on "27.4, 28.2"))
(connect proa.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root :rests-on "27.8"
  (connect :carried-by proa.beam.folding.pod-beam :on front :rests-on "27.8")
  (connect :carried-by proa.main-hull.main-hull.spine (on back :at ? ?) :rests-on "27.2, 27.8" :chosen "the spine carries the hull's end of the beam's root (owner, 2026-12-16 16:27Z; 12:59Z and 13:03Z: the beam's interface is the skeleton's); where on the spine is not said"))
(connect proa.beam.folding.ama-beam.beam-sockets :to proa.beam.folding.pod-beam.beam-sockets :as beam-sockets :rests-on "27.8, 28.3" :chosen "four sockets, faceplates 300 across, at the pod beam's end and at the tines' tails, in the edge channels; drawn here as the fork meeting the pod beam's end face."
  (connect :released :when folding :rests-on "27.8")
  (connect :released :when folded :rests-on "27.8"))
(connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold (allows turn :about x) :when folding :rests-on "27.8" :chosen "one turn about an axis along the hull stands for the linkage's path, which is open (Q60)."
  (connect (turned 270 deg :about x) (on top :from bottom :at 0 mm 355 mm) :when folded :rests-on "27.8" :chosen "upright on the pod beam's end, its outer face level with the end; a first picture, the arms in truth standing either side of the pod beam and lower."))
(connect proa.ama.ama :to proa.beam.folding.pod-beam :as ama-stow (turned 270 deg :about x) (on bottom :from top :at 0 mm 385 mm) :envelope 2440 mm 310 mm 750 mm :when folded :rests-on "27.8" :chosen "its outer side level with the pod beam's end, 3960 from the hull's lee side; 310 of air between its top and the pod beam's underside, the ama afloat at its own depth.")
(connect proa.ama.ama.ama-root :to proa.beam.ama-root :as ama-root :rests-on "27.8" :chosen "the ama's centre under the fork's outer end."
  (connect :carried-by proa.beam.folding.ama-beam (on bottom :at 0 mm 1150 mm) :rests-on "27.8"))
(define rig :kind module :provides "drives the hull by wind" :rests-on "23.4"
  (define mast :kind part :envelope 300 mm 150 mm 12000 mm :rests-on "25.3, 27.7, 28.3" :chosen "the section, 300 by 150, a guess for a moderate wing mast."
    (define mast-step :kind interface :offers face :on bottom (allows turn :about z) :crosses load :rests-on "24, 28.3")))
(connect proa.rig.mast.mast-step :to proa.beam.folding.pod-beam.mast-step :as mast-step (allows turn :about z) :rests-on "24, 28.3" :chosen "1970 from the hull's lee side, amidships (V&S 28.3, the working assumption).")
(connect proa.rig.mast :to proa.beam :as ama-side-shrouds :rests-on "23.4, 28.3" :chosen "two, to the pod beam's end, 3960 from the hull's lee side, 900 either side of amidships."
  (connect :carried-by proa.beam.folding.pod-beam :rests-on "23.4, 27.8"))
(connect proa.rig.mast :to proa.main-hull.main-hull :as hull-end-shrouds :rests-on "23.4, 24, 27.2, 28.3" :chosen "two, to the lee deck edge, 4500 either side of amidships, carried through to the skeleton's stay points (owner, 2026-12-16 12:59Z: the skeleton has the mast stay interfaces)."
  (connect :carried-by proa.main-hull.main-hull.skin :rests-on "23.4, 24"))
(define lateral-plane :kind module :provides "steers and resists leeway" :rests-on "23.5"
  (define dagger-rudder :kind part :envelope 460 mm 60 mm 1600 mm (off 2 :spaced 5200 mm :along length) :rests-on "23.5, 25.4, 28.3" :chosen "60 thick, a guess."
    (define dagger-cassettes :kind interface :offers face :on top (allows slide :about z) :crosses load :rests-on "27.9, 28.3"))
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
(define foils :kind module :provides "lifts part of the hull's weight and steadies its pitch" :rests-on "27.10, 28.3"
  (define form :kind assembly :rests-on "27.10"
    (define wing :kind alternative :rests-on "27.10"
      (choose :because "owner, 2026-12-16 14:26Z to 14:34Z: a wing between fixed stanchions, pitched and flipped in its tip bearings and controlled, gives the performance a passive self-adjusting foil does not; the rigid C cannot turn; the split C's tips swap in and out, it loads its stanchions in bending and twist, and it needs to cross the surface to adjust; the sprung T needs six turning spindles and is passive" :rests-on "27.10")
      (define first-bow :kind state :rests-on "27.10"))
    (define rigid-c :kind alternative :rests-on "27.10")
    (define split-c :kind alternative :rests-on "27.10")
    (define sprung-t :kind alternative :rests-on "27.10")))
```

## `--trail`, `:serves`, `:driven`

Not built: the item halted at S4, before S6 to S8. There is no `--trail` print, and no `:serves` or `:driven` line, to show or read aloud.

## Files

- **New:**
  - `crates/cad-vocab/src/brief/nested.rs`, the nested reader and the printer;
  - `crates/cad-vocab/tests/nested.rs`;
  - `crates/cad-vocab/tests/nested/f1…f6.cad`.
- **Changed:**
  - `crates/cad-vocab/src/reader.rs`, `check.rs`, `brief.rs`, `lexicon.rs`, `pack/brief.dsl`, `pack/library.rs`, `brief/print.rs`, `lib.rs`;
  - `crates/cad-vocab/examples/check_brief.rs`, `crates/cad-engine/examples/coverage.rs`;
  - `crates/cad-vocab/tests/choices.rs` and `plate.rs`: the new variants in their matches;
  - `scripts/check-brief.sh`;
  - `public-api/cad-vocab.txt`, `public-api/budgets.txt`: cad-vocab 121 → 123, `in_nested_form` and `in_flat_form`;
  - the V&S's Appendix F, regenerated by its script.
- **Not touched:** `domains/`, `briefs/`, `docs/eop/EOP-VS-PROA-*`, and the owner's untracked files (`briefs/proa.cad.bak`, `domains/proa_v3.cad`, `.DS_Store`).

## Tests

- **Step gate:** `scripts/check-step.sh --paths …` on every slice commit, paths one by one, run under bash (rule 20 (h)). All green: S0 10 s, S1 123 s, S2 148 s, S3 143 s, S4 112 s.
  - S1, S3 and S4 were each red once first, on clippy (shadowing, collapsible `if`s) or on `brief_domain.rs`'s guard against tests that read owner files. Each was fixed before its commit.
- **Item gate:** `scripts/check-item.sh`, once, at 10728b3: green, **161 s**.
  - check-all 117 s;
  - conformance 28 s, 0 facts differ;
  - the appendices current (lexicon 3 s, coverage 9 s);
  - 1,448 test results passed, 0 failed, 63 ignored (cad-core-101: 1,434 and 63).
- **New tests:**
  - `tests/nested.rs`: 12, all passing;
  - `reader.rs`: 2 unit tests.

## Deviations (with reasons)

1. **No committed test reads `briefs/` or `domains/`.** Answer 7 has S1's test read every `.cad` "in `briefs/`, `domains/`", and S2 and S4 compare `briefs/proa.cad` in memory. The standing ruling cad-core-089 item 3 says no test reads a file under `briefs/` or `domains/`, and `brief_domain.rs` guards it.
   - S1's committed test opened those directories' files; its guard looks for file names only, so it was green. S4's test named `briefs/proa.cad` and the guard failed it.
   - So the committed tests read `examples/` and the crates' fixtures only.
   - The owner's files were measured by the session: S1's test as committed (briefs and domains included, green); the twelve before-and-after reports; `--print nested` on each design and domain.
   - Whether a test may read them read-only is open question 2.
2. **S4's printer was committed though the item halted at S4.** The printer is what found the halt, and the one command that reproduces it. The tree then holds no uncommitted work, and the gate is green with the halt left as a finding, not a failing test. S5 to S8 were not started.
3. **S1's tests were written with its code.** They were not observed red alone: S0's refusal was the red for the form. Before S1, the corpus test passes anyway, since it guards that nothing changes.
4. **A group is also bracketed where its value is a direction and its distance.** Answer 1 brackets only a value with companions, but its read-aloud text and the dispatch give `(about length 90 deg)` and `(along height 5800 mm)` bracketed. The printer brackets both. The reader accepts either form; a single plain value stays plain.
5. **F3's and F6's nested twins take the printer's comments.** I wrote them by hand in S0, with one comment moved and blank lines dropped. In S4 they were made the printer's text, so the round trip is the identity; their statements are unchanged.

## Open questions

1. **The halt.** A statement nested where its path is comes before a state declared under a module written after its own. Which rules?
   - (a) The nested print orders the tree so that each maker of a state precedes what names it. That departs from the order written.
   - (b) A `:when` may name a state declared anywhere in the brief, in both forms. That changes the reader's check for flat briefs too.
   - (c) The author moves the state (`folded` is a position of the folding variation, named by the ama's requirement and the collar's release) or the module.
   - (d) Something else.
   The three cases are above. Every other committed brief and domain prints nested and reads back the same.
2. **May a test read the owner's `briefs/` and `domains/` files read-only?** cad-core-089 item 3 says no, and cad-core-102 answer 7 says yes. I followed the standing ruling.
3. **Value groups bracketed by distance** (Deviation 4): confirm.

## R/T

R: S0 to S4 are built and green. The nested form is read, expanded, refused where it cannot place a statement, and printed both ways. The six fixtures read the same in both forms, and the owner's files read byte for byte as before. T: the two proa designs cannot be printed nested in written order (the halt). S5 to S8 wait on the ruling.

## Notes for a later session (AGENTS rule 18)

- The nested reader is a front end. `brief/nested.rs::expand` rewrites a nested brief into flat text line for line, and `statements` reads that text with the unchanged flat reader. Keep it so, and every path, line and `said` stays the flat form's. Reader problems are reported on the nested file's tokens; a number with no unit is mapped back by its flat column (`Expanded::written_at`).
- `(` hugging its head opens; `( ` with a blank stays the Forth stack comment. `Scan::run` stops before a trailing run of `)`. A word with `)` inside it keeps it.
- A joining connection (`:to`) sits at the product's level. Its children are named from `<product>.<as>`.
- The printer places a statement by makers: a `define` subject, or a joining connection's `<product>.<as>`, seen earlier in the flat text. Its order is the tree's, each node's children in written order. "Moved" is the complement of the longest increasing run of written positions.
- Value groups live in the pack (`:groups`). A new slot that heads a group goes there, and Appendix F changes (rule 20 (a)).
- `brief_domain.rs`'s guard fails a test that names a file under `briefs/` or `domains/`. Measure those with `scripts/check-brief.sh … --print nested` instead.

## Cleanup

- Removed the `/tmp/cc103/old` worktree and its 188 MB build (`/tmp/cc103/target`), and the `/tmp/cc103` prints.
- `target/` is kept: 414 GB free, above 200 GB.
- No database touched; no other repository touched.
