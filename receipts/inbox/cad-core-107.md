# Receipt: cad-core-107 — how a joint moves: a slider rests at its track's start; the notes (build)

## ID

cad-core-107, row T9.6 continued. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-106". Source: receipt cad-core-106 (the halt, Open questions 1 to 3, "Notes for a later session"). Branch `main`. HEAD before: a712808.

**Built, all three slices:** S1 b2dfb62 (rulings 1 and 2), S2 17bcbff (ruling 3), S3 51ee4e1 (ruling 4; ruling 5 within S1). check-item green once, 162 s. **Pushed** to `origin/main` after this receipt's commit: no commit that is not mine lies under mine.

## Done

### S1, a slider rests at its track's start (rulings 1 and 2), b2dfb62

**The rule, in the boxes** (`boxes.rs`, `at_start` in `arrangement()`).
- A click whose two sides both offer `slideway` places the slider part with its own end at the track's start: the end that positive travel along the track's `:about` direction leaves from. That rest is the freedom's nought.
- The click still puts the two sides face to face. It then moves the slider along the track, in the track's direction as its part stands, so that the slider part's near end meets the track's start.
- The joint's freedom value then moves it from there, as before. Nothing new is written in a brief: no slot, no offset.
- The track is the side gone to, the slider the side that comes (`connect <slider side> :to <track side>`).
- Where a click and its sides are both placed, the arrangement keeps the track's length and the slider's along it (`Arrangement::track`).

**The stops** (`movement.rs`, `stops`) are judged from that rest, nought to the travel. The travel is the track's length less the slider part's along it. Before, the slider side's own envelope was used, and was 0 when not said.

| The intent's stops | Verdict |
| --- | --- |
| nought and the travel | met: "the ends of `<track>`, L mm long, less the S mm of `<slider>`" |
| below nought | not met: "stop it at 0 mm, where it rests at the track's start" |
| past the travel | not met: "stop it at T mm of travel" |
| inside the travel | not yet testable: nothing in the means stops it there |
| the slider and the track not placed in this state | not yet testable, saying so |

**The pack.** The movement note of `pack/brief.dsl` says the rest, the travel and the stops. Appendices F and G were run and are current: the note is not in either appendix.

**F4 rewritten (ruling 2).**
- The slider is the sail's head: a part `rig.head`, 300 by 10 by 200 mm, with its eye `rig.head.eye`.
- It rests lowered at the track's foot, z 500..700, the track z 500..6300.
- `:along height 5600 mm`: the track's 5800 less the head's 200.
- Hoisted, it is held at 5600 mm, z 6100..6300, its top at the track's top.
- The rope, sheave and cleat are as they were; the shackle now goes to `rig.head.eye`.
- The fixture's second comment line says the head's size and the travel illustrate and are not the owner's.

**F4's nested twin (ruling 5)** is `--print nested` of the flat file. Only its first comment line is set as the twin's. The two print the same report; I compared them with `diff`, and `nested.rs` is green.

**Tests** (`brief_movement.rs`). Red was observed first: four tests failed against the old code.
- `f4_the_halyard_holds_the_sail_hoisted` and `f4_a_direction_carries_its_distance` now carry the new figures. The first also asserts the head's box lowered and hoisted.
- `a_rope_too_short_does_not_reach`: 12301 mm run, 2301 mm short.
- `a_track_too_short_stops_the_travel`: track 4000, "stop it at 3800 mm of travel: not met".
- New: `a_slider_rests_at_its_track_s_start`. F4 sent `-5600 mm` reads "stop it at 0 mm, where it rests at the track's start: not met".

### S2, "held more than once" only where a freedom is held (ruling 3), 17bcbff

- The note is printed under a joint only where one of its freedoms is found held in that state. The rope's note already used this test (`holds`).
- **No longer printed:** F4 lowered, F3's swivels where they are free, and F6's gears where free on their journals.
- **Still printed:** F1 deployed, F4 hoisted, F3's swivels held, and F6's gear held to the shaft.
- New test `held_more_than_once_only_where_a_freedom_is_held`. It was red on F4 lowered first. It also walks every movement fixture: no joint "free here" carries the note.
- The note is not in the pack, so no appendix moved.

### S3, the two kit fixtures (ruling 4), 51ee4e1

Red first: each test was given an assertion of no `overlap` line for its pair, and both failed on the old fixtures. Then the fixtures were rewritten. The figures were worked by hand before the run and matched it.

| Test | Old (cad-core-106) | New |
| --- | --- | --- |
| `settings_in_series_compose`, `boxes, set`, kit.hand | x 200..220 y 150..250 z 120..180, 30 mm into the arm, "overlap kit.arm and kit.hand" | x 250..270 y 150..250 z 150..210, standing beside the arm, touching it along the hinge line |
| same, `boxes, rest`, kit.hand | x 150..250 y 170..230 z 150..170 | x 150..250 y 150..210 z 150..170, on the arm, its front edge on the arm's |
| `a_leaning_turn_is_placed_where_it_is_a_quarter_turn`, `boxes, over`, kit.head | x 200..250 y 150..250 z 0..200, 100 mm into the base, "overlap kit.base and kit.head" | x 100..150 y 150..250 z 100..300, on its end on the base |
| same, `boxes, up` | x 100..300 y 150..250 z 100..150 | the same |
| same, `boxes, half` | not placed: not a quarter turn | the same |

**The arm's swing is unchanged.** It is a plain joint turning about the vertical line through the middle of the base's top, its own centre line, and it overlaps nothing.

No twin: both fixtures are written inline in their tests, so ruling 5 has no twin for them.

## F4 in full, flat and nested, with its report as printed (built in cad-core-107, S1, b2dfb62)

Flat, `crates/cad-vocab/tests/movement/f4_halyard.cad`:

```
\ F4, the proa's mast halyard, the owner's test (cad-core-099, answer 4; build cad-core-100, direction and distance and its rope readings cad-core-101; the sail's head the slider, resting at the track's foot, cad-core-107)
\ the head's size and the travel illustrate and are not the owner's (rulings on cad-core-106)
define rig :kind product
define rig.mast :kind part :envelope 150 mm 150 mm 7000 mm
define rig.head :kind part :envelope 300 mm 10 mm 200 mm
define rig.halyard :kind part :envelope 14000 mm 8 mm 8 mm
define rig.hoisted :kind state
define rig.lowered :kind state

\ intent
connect rig.head :to rig.mast :as hoist :freedoms 1
\ the sail's head rests lowered, at the track's foot; hoisted, it goes up the track's length less its own
define rig.hoist.luff :kind freedom :along height 5600 mm
require rig.hoist.luff :held :at 5600 mm :when hoisted
require rig.hoist.luff :at 0 mm :when lowered

\ means
define rig.mast.track :kind interface :offers slideway :on back :at 0 mm -100 mm :about height :envelope 20 mm 30 mm 5800 mm
define rig.head.luff :kind interface :offers slideway :on front :about height
connect rig.head.luff :to rig.mast.track :as luff-track
define rig.head.eye :kind interface :offers eye :on top
define rig.halyard.head-end :kind interface :offers rope-end
connect rig.halyard.head-end :to rig.head.eye :as halyard-shackle
define rig.mast.sheave :kind interface :offers sheave :on top
define rig.halyard.run :kind interface :offers rope
connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave
define rig.mast.cleat :kind interface :offers cleat :on front :at 0 mm -2500 mm
define rig.halyard.tail :kind interface :offers rope
connect rig.halyard.tail :to rig.mast.cleat :as halyard-cleat
connect rig.halyard-cleat :released :when lowered
```

Nested, `crates/cad-vocab/tests/nested/f4_halyard.cad`:

```
\ F4, the proa's mast halyard, nested (cad-core-102, answer 1; build cad-core-103; the sail's head the slider, cad-core-107): the twin of movement/f4_halyard.cad
\ the head's size and the travel illustrate and are not the owner's (rulings on cad-core-106)
define rig :kind product
(define mast :kind part :envelope 150 mm 150 mm 7000 mm
  (define track :kind interface :offers slideway (on back :at 0 mm -100 mm) :about height :envelope 20 mm 30 mm 5800 mm)
  (define sheave :kind interface :offers sheave :on top)
  (define cleat :kind interface :offers cleat (on front :at 0 mm -2500 mm)))
(define head :kind part :envelope 300 mm 10 mm 200 mm
  (define luff :kind interface :offers slideway :on front :about height)
  (define eye :kind interface :offers eye :on top))
(define halyard :kind part :envelope 14000 mm 8 mm 8 mm
  (define head-end :kind interface :offers rope-end)
  (define run :kind interface :offers rope)
  (define tail :kind interface :offers rope))
(define hoisted :kind state)
(define lowered :kind state)

\ intent
(connect rig.head :to rig.mast :as hoist :freedoms 1
  \ the sail's head rests lowered, at the track's foot; hoisted, it goes up the track's length less its own
  (define luff :kind freedom (along height 5600 mm)
    (require (held :at 5600 mm) :when hoisted)
    (require :at 0 mm :when lowered)))

\ means
(connect rig.head.luff :to rig.mast.track :as luff-track)
(connect rig.halyard.head-end :to rig.head.eye :as halyard-shackle)
(connect rig.halyard.run :to rig.mast.sheave :as halyard-sheave)
(connect rig.halyard.tail :to rig.mast.cleat :as halyard-cleat
  (connect :released :when lowered))
```

The report, the same for both (`check_brief`, its timing line set aside):

```
tree
  rig  product
    mast  part, envelope 150 mm 150 mm 7000 mm
      track  interface, offers slideway, on its back at 0 mm -100 mm, envelope 20 mm 30 mm 5800 mm
      sheave  interface, offers sheave, on its top
      cleat  interface, offers cleat, on its front at 0 mm -2500 mm
    head  part, envelope 300 mm 10 mm 200 mm
      luff  interface, offers slideway, on its front
      eye  interface, offers eye, on its top
    halyard  part, envelope 14000 mm 8 mm 8 mm
      head-end  interface, offers rope-end
      run  interface, offers rope
      tail  interface, offers rope
    hoisted  state
    lowered  state
connections
  joint       rig.hoist, rig.head to rig.mast: leaves 1 freedom, luff, along the mast's height 5600 mm (+ up)
  fixed       rig.luff-track, rig.head.luff to rig.mast.track: rigid in every state
              matched so far: slideway in slideway, 1 to 1, by the table leaves the slide along it, nothing crosses; open: the size of `rig.head.luff` is not said
  fixed       rig.halyard-shackle, rig.halyard.head-end to rig.head.eye: rigid in every state
              matched so far: rope end on eye, 1 to 1, by the table leaves the turn about its axis and the turns across it, nothing crosses; open: the size of `rig.halyard.head-end` is not said
  fixed       rig.halyard-sheave, rig.halyard.run to rig.mast.sheave: rigid in every state
              matched so far: rope over sheave, 1 to 1, by the table leaves the slide along it, nothing crosses; open: the size of `rig.halyard.run` is not said
  fixed       rig.halyard-cleat, rig.halyard.tail to rig.mast.cleat: rigid in every state; released when lowered
              matched so far: rope on cleat, 1 to 1, by the table leaves nothing, nothing crosses; open: the size of `rig.halyard.tail` is not said
design  outline
sources  of 22 statements, 0 rest on the V&S, 0 hold something chosen, 22 say neither
boxes, hoisted
  rig.mast  x 0..150  y 0..150  z 0..7000
  rig.mast.track  x 65..85  y 150..180  z 500..6300
  rig.head  x -75..225  y 180..190  z 6100..6300
  not placed        rig.halyard: `rig.halyard-shackle`: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.hoist: where it lands is not said yet
  places            rig.luff-track: rig.head
  not placed        rig.halyard-shackle: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.halyard-sheave: where `rig.halyard.run` sits on its part is not said yet (`:on`)
  not placed        rig.halyard-cleat: where `rig.halyard.tail` sits on its part is not said yet (`:on`)
  envelope          so far 300 mm 190 mm 7000 mm; not yet in: `rig.halyard`
movement, when hoisted
  rig.hoist, head to mast: leaves 1 freedom, held here: met
    luff        a freedom along the mast's height 5600 mm; found held
                because `rig.luff-track`, slideway in slideway, about the mast's height: leaves the slide along it
                and through `halyard`: `rig.halyard-shackle`, rope-end on eye: leaves the turn about and the turns across the head's height; `rig.halyard-sheave`, rope over sheave: leaves the slide along the mast's height (a rope, read in tension: it pulls, it does not push); `rig.halyard-cleat`, rope on cleat, engaged: takes all six (a rope, read in tension: it pulls, it does not push)
    met         require rig.hoist.luff :held :at 5600 mm :when hoisted: found held
    stops       0 mm and 5600 mm: the ends of `rig.mast.track`, 5800 mm long, less the 200 mm of `rig.head`: met
    reach       `rig.halyard`, 14000 mm, runs 6709 mm from `rig.head.eye` over `rig.mast.sheave` to `rig.mast.cleat`: met
    note        held one way by `rig.halyard-sheave` and `rig.halyard-cleat`: a rope holds only while it is in tension
    note        held more than once: 2 more than needed
boxes, lowered
  rig.mast  x 0..150  y 0..150  z 0..7000
  rig.mast.track  x 65..85  y 150..180  z 500..6300
  rig.head  x -75..225  y 180..190  z 500..700
  not placed        rig.halyard: `rig.halyard-shackle`: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.hoist: where it lands is not said yet
  places            rig.luff-track: rig.head
  not placed        rig.halyard-shackle: where `rig.halyard.head-end` sits on its part is not said yet (`:on`)
  not placed        rig.halyard-sheave: where `rig.halyard.run` sits on its part is not said yet (`:on`)
  released          rig.halyard-cleat
  envelope          so far 300 mm 190 mm 7000 mm; not yet in: `rig.halyard`
movement, when lowered
  rig.hoist, head to mast: leaves 1 freedom, free here: met
    luff        a freedom along the mast's height 5600 mm; found free
                because `rig.luff-track`, slideway in slideway, about the mast's height: leaves the slide along it
                and through `halyard`: `rig.halyard-shackle`, rope-end on eye: leaves the turn about and the turns across the head's height; `rig.halyard-sheave`, rope over sheave: leaves the slide along the mast's height (a rope, read in tension: it pulls, it does not push)
    met         require rig.hoist.luff :at 0 mm :when lowered: within its limits
    stops       0 mm and 5600 mm: the ends of `rig.mast.track`, 5800 mm long, less the 200 mm of `rig.head`: met
    reach       `rig.halyard`, 14000 mm, runs 12301 mm from `rig.head.eye` over `rig.mast.sheave` to `rig.mast.cleat`: met
    released    `rig.halyard-cleat`
open questions
  `rig.halyard.head-end`: where it sits on its part is not said yet (`:on`)
  `rig.halyard.run`: where it sits on its part is not said yet (`:on`)
  `rig.halyard.tail`: where it sits on its part is not said yet (`:on`)
```

The run of 12301 mm lowered is from the eye at z 700 to the sheave at the mast's top, 6301 mm, then down to the cleat at z 1000, 6000 mm. Hoisted, the eye is at z 6300, as the old sail's top was, so the run is 6709 mm as before.

## Each changed line read aloud

**F4** (lines unchanged are not repeated):
- `define rig.head :kind part :envelope 300 mm 10 mm 200 mm`: "Define the rig's head as a part, three hundred by ten by two hundred millimetres." (It was the sail, 2500 by 10 by 5800.)
- `connect rig.head :to rig.mast :as hoist :freedoms 1`: "Connect the head to the mast as the hoist, leaving one freedom."
- `define rig.hoist.luff :kind freedom :along height 5600 mm`: "Define the hoist's luff as a freedom along the mast's height, five thousand six hundred millimetres." (It was minus five thousand eight hundred.)
- `require rig.hoist.luff :held :at 5600 mm :when hoisted`: "Require the luff held at five thousand six hundred millimetres when hoisted." (It was held at nought.)
- `require rig.hoist.luff :at 0 mm :when lowered`: "Require the luff at nought when lowered." (It was at minus five thousand eight hundred.)
- `define rig.head.luff :kind interface :offers slideway :on front :about height`: "Define the head's luff, a slideway on its front, about its height."
- `connect rig.head.luff :to rig.mast.track :as luff-track`: "Connect the head's luff to the mast's track as the luff track."
- `define rig.head.eye :kind interface :offers eye :on top`: "Define the head's eye, an eye on its top." (It was `rig.sail.head`.)
- `connect rig.halyard.head-end :to rig.head.eye :as halyard-shackle`: "Connect the halyard's head end to the head's eye as the halyard shackle."

**`settings_in_series_compose`:**
- `define kit.arm.hinge :kind interface :offers hinge :on top :at 0 mm -50 mm :about length`: "Define the arm's hinge on its top, at nought and minus fifty millimetres, about its length." That is the arm's front edge.
- `define kit.hand.hinge :kind interface :offers hinge :on bottom :at 0 mm -30 mm :about length`: "Define the hand's hinge on its bottom, at nought and minus thirty millimetres, about its length." That is the hand's front edge.
- `connect kit.hand.hinge :to kit.arm.hinge :as wrist :freedoms 1`: "Connect the hand's hinge to the arm's hinge as the wrist, leaving one freedom." (It was `connect kit.hand :to kit.arm … :on top :from bottom`.)

**`a_leaning_turn_is_placed_where_it_is_a_quarter_turn`:**
- `define kit.base.hinge :kind interface :offers hinge :on top :at -100 mm 0 mm :about height :tilted 45 deg :toward length`: "Define the base's hinge on its top, a hundred millimetres left of its middle, about its height tilted forty-five degrees toward its length."
- `define kit.head.hinge :kind interface :offers hinge :on bottom :at -100 mm 0 mm :about height :tilted 45 deg :toward length`: "Define the head's hinge on its bottom, at its left-hand edge, about its height tilted forty-five degrees toward its length."
- `connect kit.head.hinge :to kit.base.hinge :as swivel :freedoms 1`: "Connect the head's hinge to the base's hinge as the swivel, leaving one freedom."
- `require kit.swivel.b :at 0 deg :when up`, then `:at 180 deg :when over` and `:at 90 deg :when half`: "Require the swivel at nought when up", and so on. Each was `:held :at`; see deviation 3.

## Files

- `crates/cad-vocab/src/brief/boxes.rs`: the slider's rest (`at_start`), applied in `meet`; `Arrangement::track`.
- `crates/cad-vocab/src/brief/movement.rs`: `stops` judged from the rest; `interface_axis` is now `pub(super)`; the "held more than once" note gated on a held freedom.
- `crates/cad-vocab/src/pack/brief.dsl`: the movement note.
- `crates/cad-vocab/tests/movement/f4_halyard.cad`, `crates/cad-vocab/tests/nested/f4_halyard.cad`: F4 and its twin.
- `crates/cad-vocab/tests/brief_movement.rs`: as above.
- `receipts/inbox/cad-core-107.md`: this receipt.

No public API changed: the ratchet passed at every step, and no baseline or budget moved.

## Tests

- **check-step**, for each slice on the paths it touched, given one by one under bash:
  - S1: green, 153 s.
  - S2: green, 154 s.
  - S3: green, 10 s.
  - Each ran fmt, clippy, the ratchet and the reachable crates' tests.
- **check-item.sh**, once, after S3: green, **162 s**, 11 stages, 0 failed.
  - 1,452 tests passed, 0 failed.
  - Conformance showed 0 facts differing from 1.1.4: t6 53 examples, toolroom 49, proa 18, lathe 1.
  - Appendices A, A2, B, F and G are current.

```
---- stage timing (check-item)
  impact map                                       0 s
  check-all                                      121 s
  conformance                                     29 s
  demos                                            2 s
  substrate-map                                    1 s
  euler-catalogue                                  0 s
  lexicon-appendix                                 3 s
  coverage-appendix                                6 s
  fusion-appendix                                  0 s
  owner-text                                       0 s
  register-test                                    0 s
  total                                          162 s
```

**The stops checked.** Before S1, I copied the owner's files to /tmp, hashed them and took their `check_brief` reports. After each slice I compared both again, the timing line set aside:

| Files | After S1, S2, S3 |
| --- | --- |
| Both frozen briefs (`examples/proa/proa-brief.cad`, `crates/cad-vocab/tests/toolroom-lathe-brief.cad`) | the same, byte for byte and in report |
| Both proa designs (`briefs/proa.cad`, `briefs/proa-20.cad`), with their `--print nested` | the same |
| The lathe's brief (`briefs/toolroom-lathe.cad`) | the same |
| The committed domains (`domains/proa_v1.cad`, `proa_v2.cad`) | the same |

- **Slideway clicks elsewhere.** No committed brief outside the fixtures has one: `git grep slideway` over `*.cad` finds only F4 and its twin. The lathe's slideways are judged by `realise.rs` through other words, and its reports did not change. So ruling 1 moves no committed click.
- **Recorded facts.** None differ (conformance above).

## Deviations (with reasons)

1. **The slider part is named `rig.head`, and its eye `rig.head.eye`** (was `rig.sail`, with `rig.sail.head`). Ruling 2 calls the slider "the sail's head, a short part"; a 300 mm part named the sail would misname it. The halyard's shackle goes to the eye's new name. The rope, sheave and cleat are otherwise as they were.
2. **The track's start is read from the track side's own `:about` direction**, its positive sense, as the track's part stands, not from the freedom's leg.
   - In F4 the two agree: the mast's height, up.
   - A freedom written against that sense (`-5600 mm`) is judged "stop it at 0 mm, where it rests at the track's start: not met", rather than moving the rest to the other end. That is ruling 1's "the stops are judged from that rest".
   - The slider is the side that comes and the track the side gone to.
3. **The leaning fixture's settings are `:at`, not `:held :at`.** With a real means (a bare hinge), `:held` reads "found free: not met" in all three states, because nothing in the means holds the swivel. The test asserts boxes, not that verdict, but a fixture "that could be made" should not report itself not met. Set, it reads met. The old fixture had no means, so it read not yet testable.
4. **"The hinge line lies on an edge", for a leaning line.** A line leaning 45 degrees cannot lie along a box's edge, all of which are square to the axes. It passes through the head's left-hand bottom edge, where that edge stands on the base, so the head turns about its edge, not its middle. The series fixture's hinge does lie along both parts' front edges.
5. **The series fixture's swing is unchanged.** The arm turns about its own vertical centre line and overlaps nothing. Ruling 4's complaint was the overlaps, and only the wrist made one.

## Open questions

1. **Which end is the start, where the freedom's sense and the track's differ?** I read the start from the track side's `:about` (deviation 2). Should a freedom written negative along its track instead mean the slider rests at the far end? Nothing committed asks this today.
2. **The slider's length is its whole part's along the track**, not the slider side's own envelope, even where that envelope is said. For the head, the part is the slider. For a carriage whose shoe is shorter than its body, the two would differ. Is the part right?

## R/T

2 open questions raised · halt no · A.12 bumps 0 · Appendix B checks 0 · Appendices F and G run, both current (no regeneration needed).

## Notes for a later session (AGENTS rule 18)

- **The rest.** `at_start` in `arrangement()` (`boxes.rs`) returns `(shift, dir, track, slider, part)`.
  - `meet` adds `dir * shift` to the side being placed, or takes it from the track when the slider was placed first.
  - The same closure feeds `tracks` once placement is done, for `Arrangement::track(click)`.
  - Verification of a click both of whose ends were placed elsewhere also goes through `meet`, so it expects the rest too.
- **The stops** read `a.track(&m.name)`, where `m` is the engaged slideway click between the joint's two ends. Where that click is not placed in the state, they say so, not yet testable.
- **The note** "held more than once" uses the same `holds` as the rope note: some meant freedom not found free.
- **The kit fixtures** now go through clicks on `:offers hinge` sides, as the hatch does. A plain joint's turn is always about the coming part's face middle, so a plain joint cannot put a hinge on an edge.
- **The baseline method** is as in cad-core-106: copies and hashes in /tmp, `check_brief` reports set beside, compared after each slice. It takes a few seconds.

## Cleanup

- `/tmp/cc107` is removed after the push: the copies, hashes, reports, scratch briefs and gate logs, under 2 MB.
- `target/` is kept: `df -h ~` shows over 200 GB free.
- No database was touched and no worktree was made.
- The untracked `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.
