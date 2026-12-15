# cad-core-069 — ENTRY: a part declares its interfaces; a design clicks them together

## ID

cad-core-069, branch `main`, HEAD `888ef90` (rulings on cad-core-068; T9.1 closes). **Not pushed.** This is an entry item, so nothing is built and there is nothing to push (AGENTS rule 19). The receipt is left uncommitted, as the prompt asks: `git status` shows it and nothing else of mine. The three untracked files already in the tree (`.DS_Store`, `briefs/proa.cad.bak`, `substrate/.DS_Store`) were there at the start, are not mine, and were not touched.

Parent: `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, row T9.2. It answers:
- "Owner's statement (2026-12-15 …): Lego", with the paragraph after it;
- "Rulings on cad-core-068", deviation 1 and open questions 1 and 2.

It bears on the standing ruling of 2026-12-02 (the brief's noun is the named connection). The proposal keeps that ruling; see answer 2.

## Done

- I measured what the brief can say today on two small briefs, run through `scripts/check-brief.sh` from `/tmp`: the hull with four seats and two beams, and the drive's flange from cad-core-068. I also ran the four existing briefs, read only.
- I propose one form, with no new word:
  - an interface is a node of its part, `define <part>.<name> :kind interface …`;
  - the click is the named connection between two interfaces;
  - the engine matches the two sides on kind, size, how many, movement and what crosses.
- No stop condition is met:
  - every existing brief keeps its meaning;
  - no law changes;
  - the second form I weighed is not equally good (answer 2, "Considered and set aside").

## Files

- `receipts/inbox/cad-core-069.md` (this file). Nothing else was changed.
- Scratch briefs went in `/tmp/cad069/` and were removed after the run.

## Tests

- No gate was run. The prompt's only gate is `git status`, which shows this receipt alone among my files.
- Measurement runs (`scripts/check-brief.sh`, the `check_brief` example, already built; about 1 ms a brief):
  - scratch briefs: `kit-today.cad`, `kit-parts.cad`, `kit-parts2.cad`, `kit-parts3.cad`, `kit-iface.cad`, `drive-068.cad`;
  - existing briefs, read only: `examples/proa/proa-brief.cad`, `crates/cad-vocab/tests/toolroom-lathe-brief.cad`, `briefs/proa.cad`, `briefs/toolroom-lathe.cad`.

---

## 1. What the brief can say today, and what it cannot

The small brief in today's words, `kit-today.cad`:

```
define kit :kind product
define kit.hull :kind part :envelope 8000 mm 1000 mm 800 mm
define kit.beam :kind part :envelope 1500 mm 4000 mm 300 mm :off 2 :spaced 2000 mm :along length
connect kit.beam :to kit.hull :as beam-sockets :on top :from bottom :envelope 1500 mm 1000 mm 100 mm :chosen "four seats on the hull, 1000 apart; two sockets on each beam, 1000 apart"
```

What it reads (measured):

```
connections
  fixed       kit.beam-sockets, kit.beam to kit.hull: rigid in every state, on its top from the bottom at 0 mm 0 mm, envelope 1500 mm 1000 mm 100 mm
boxes, every state
  kit.hull  x 0..8000  y 0..1000  z 0..800
  kit.beam[1]  x 2250..3750  y -1500..2500  z 900..1200
  kit.beam[2]  x 4250..5750  y -1500..2500  z 900..1200
  kit.beam-sockets[1]  x 2250..3750  y 0..1000  z 800..900
  kit.beam-sockets[2]  x 4250..5750  y 0..1000  z 800..900
```

**What it can say:**
- one named joint per pair of boxes;
- where it lands: face, facing face and place;
- the movement it allows, by state;
- one box for the joint, standing with the part that brings it (cad-core-068);
- its position on a line of its own (cad-core-068).

**What it cannot say:**
1. **The two sides.** There is one box for the joint (`beam-sockets[1]`). There are no four seats on the hull and no two sockets on a beam. "Four" and "two each" live in `:chosen` prose, which the engine does not read (V&S finding 3).
2. **A side fixed on its own part.**
   - Writing the sides as sub-parts (`kit-parts2.cad`: `kit.hull.seat :kind part :off 4`, `kit.beam.socket :kind part :off 2`) reads them into the tree. They are not placed ("no connection with a landing reaches it"), because nothing fixes a sub-part on its parent.
   - Each sub-part can be fixed by a connection of its own to its parent (`kit-parts3.cad`: `connect kit.hull.seat :to kit.hull :as seats-on-hull :on top :from bottom`). That draws the four seats at x 2400..2600 … 5400..5600, z 800..820. But it is a joint between a part and itself, not a fixed feature, and the beams then hang off nothing.
3. **Reuse across copies.** A sub-part under a part several off is counted once, not once per copy. `kit.beam.socket :off 2` under `kit.beam :off 2` is listed as `socket[1]` and `socket[2]`, two sockets and not four (measured).
4. **Clicking sides.** `connect kit.beam.socket :to kit.hull.seat` is refused at check: "`kit.beam.socket` and `kit.hull.seat` are joined copy to copy: rows of the same count, spacing and side". Two beams each with two sockets, onto four seats, cannot be said.
5. **A match.** Nothing compares one side with the other. Kind, size, count, movement and what crosses are not said on either side, so nothing can differ.
6. **`:kind interface` is refused** today: "`:kind` names a noun-kind: product, module, assembly, part, alternative, state" (`kit-iface.cad`).

The drive's flange of cad-core-068, as built (`drive-068.cad`, measured):

```
  boat.flange  x 2850..3150  y 350..650  z -50..0
  not placed        boat.drive: `boat.drive` has a `?` in its envelope
  not placed        boat.flange: `boat.drive` has a `?` in its envelope; its own box stands on `boat.hull`
```

The flange is one box. It is neither the drive's flange nor the hull's mounting, and it cannot be carried with the drive to another host. Moving it means rewriting the connection.

## 2. One proposed form

**The form.**
- An interface is a node of the part (or assembly) it belongs to, by full path: `define <part>.<name> :kind interface …`.
- Its specification lives on that line, and it is fixed on that part:
  - `:offers <interface-kind>`: what it is;
  - `:on <face>`, and optionally `:at u v`: where it sits on its own part;
  - `:envelope`: its own box;
  - `:off`, `:spaced`, `:along`: how many, a row on its part;
  - `:allows`, `:about`: what movement it permits;
  - `:crosses`: what crosses it.
- A design **clicks** one interface to its other side with the verb it already has: `connect <interface> :to <interface> :as <name>`.
- The click is the position. If the host side does not fix its place on its part, a line of the click's own gives it: `connect <name> :at u v`, the position line of cad-core-068, now `:at` alone.

**Words.** No word is added:
- `define` and `connect` carry the form;
- `interface` becomes a sixth value of the slot type `noun-kind`;
- `define` gains six optional slots: `offers`, `on`, `at`, `allows`, `about`, `crosses`. The first takes the existing type `interface-kind`; `on`, `at`, `allows` and `about` reuse `connect`'s keys and types (`face`, `point2`, `movement`, `axis`);
- one slot type is added, `crossing`, a closed list of names: `load`, `power`. It is the only new thing in the lexicon's type table, because no existing type can say what crosses. Its values are the two the proa uses. Others land with a design that uses them.

**`:offers` reuses the drawn level's interface kinds** (journal, bore, shoulder, bolt-circle, bolt-pattern, face, axis, taper, gear, dog). These are the kinds `expose` takes, and the brief's pairing is the board's mate table (`Mating::of`). So there is one table and one rule at both levels, and `realise` ties a side to a drawn interface of the same kind (answer 7). Names say what: "the seat offers a face", "the leg offers a journal".

**The small brief:**

```
define kit :kind product
define kit.hull :kind part :envelope 8000 mm 1000 mm 800 mm
define kit.hull.seat :kind interface :offers face :on top :off 4 :spaced 1000 mm :along length :envelope 200 mm 200 mm 20 mm :crosses load
define kit.beam :kind part :envelope 1500 mm 4000 mm 300 mm :off 2 :spaced 2000 mm :along length
define kit.beam.socket :kind interface :offers face :on bottom :off 2 :spaced 1000 mm :along length :envelope 200 mm 200 mm 100 mm :crosses load
connect kit.beam.socket :to kit.hull.seat :as beam-seats
```

How it reads:
- **Each copy of a part carries its interfaces.** An interface's `:off` is per copy, so `kit.beam.socket` is four sockets, labelled `kit.beam[1].socket[1]` … `kit.beam[2].socket[2]`. The order is said (Law 10).
- **The click pairs sides in copy order** along their rows: four sockets to four seats. Beam copy 1 takes seats 1 and 2 and copy 2 takes seats 3 and 4. Each copy of the coming part is placed by its first pair and verified by the rest; a pair that does not meet is a `Gap`, as today.
- **Predicted boxes:**
  - seats at x 2400..2600, 3400..3600, 4400..4600, 5400..5600, z 800..820;
  - sockets z 820..920, beams z 920..1220;
  - `kit.beam[1]` at x 2250..3750 and `kit.beam[2]` at x 4250..5750, y -1500..2500.
- **Reuse.** The four seats are said once, on one line, "four sockets of one kind".

**The drive's flange:**

```
define boat :kind product
define boat.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define boat.hull.drive-mount :kind interface :offers bolt-circle :on bottom :envelope 300 mm 300 mm 20 mm :allows turn :about z :crosses load power
define boat.drive :kind part :envelope ? ? ?
define boat.drive.flange :kind interface :offers bolt-circle :on top :envelope 300 mm 300 mm 50 mm :allows turn :about z :crosses load power
connect boat.drive.flange :to boat.hull.drive-mount :as drive-mount :allows turn :about z
connect boat.drive-mount :at 1000 mm 0 mm
```

How it reads:
- **The drive's lines are the drive's.** Carrying the drive to the pod beam changes only the click's two lines; the drive and its flange read the same.
- **The mount has no `:at`** on its part, so the click's position line says where on the hull it goes. A mount that fixed its own `:at` would refuse a position line: said twice.

**Rules of the form, each refused at check with its line:**
- An interface sits under a part or an assembly. Not under the product, a module, a state, an alternative or another interface, and nothing is defined under it.
- `:offers`, `:on`, `:at`, `:allows`, `:about` and `:crosses` are said on `define` only of an interface. `:at` needs `:on`.
- A click joins two interfaces, or (the existing form) two parts or assemblies, never one of each: "`connect` joins a part to a part, or an interface to its other side".
- On a click, `:on` and `:from` are refused (each side says its face), and so is `:envelope` (each side has its box).
- A click's `:at`, on its line or on its position line, is refused if the host side fixes its own `:at`.
- One interface takes one other side in any one state and arrangement. Two clicks on one side are allowed only in different states (the lathe's receiver) or different alternatives (the proa's v0.23 socket taking a foil's leg or a drive's leg).

**The ruling of 2026-12-02 is kept.** The brief's noun stays the named connection, one thing with a foot in both camps:
- the click has the `:as` name, the path `<product>.<name>`, its holding (fixed, private, considered, set aside), its state lines (`:allows … :when`, `:released`), `:considered`, `:carried-by` and its `realise`;
- what changes is that each foot is now said, as an interface on the part in its camp, fixed there;
- the interface is not a second noun that crosses: it is a node of one part, as the part's own box is. The connection is still the one thing that crosses.

The one narrowing: a click has no `:envelope` of its own, since each foot has its box. The existing form keeps its `:envelope` unchanged (open question 3).

**Public and private (2026-12-03) is kept.** An interface on an assembly is public, what the rest of the design sees of it. Each alternative says, privately and as today, which of its parts carries a click made to it and where (`connect <name> :carried-by <part> :on … :at …`). That line's form is unchanged.

**Considered and set aside, and not equally good: one specification, many uses.** In this form an interface "standard" is defined once (`define kit.beam-socket :kind interface …`) and each part's side points at it (`:like kit.beam-socket`).
- It makes two sides match by construction, so "do not match" could only come from an override.
- The owner asks for each side said on its own part and the engine holding them to each other. That is this proposal's form, and the drawn level's: each part's `expose`, checked by `mate`.
- A kit of standards is where a draughting pack begins at the brief's level (Q14), which is not this item.

Cost if wanted later: one slot (`:like`) and one lookup. It adds to the proposed form rather than replacing it.

## 3. What "match" compares, and the report lines

**What it compares.** The two sides of a click, in this order:
1. **Kind.** The pair `:offers` makes is in the mate table (journal in bore, face on face, bolt circle on bolt circle, bolt pattern on bolt pattern, axis on axis, taper in taper, gear on gear, dog in dog).
2. **Size.** The footprint, the side's two extents in the plane of the face it sits on, as each stands after the click (a `:turned` swaps them as today), equal within the brief's 0.001 mm. The thickness of each side is its own and is not compared.
3. **How many.** The total count of each side (`:off` × its part's copies), equal; and their spacing, verified by the placement (a pair that does not meet is a `Gap` on the click's line, as today).
4. **Movement.** The two sides' `:allows`/`:about` are equal (both rigid, or the same movement about the same axis, as they stand). Each line of the click (every state, and each `:when`) allows nothing the sides do not: rigid or released is always allowed.
5. **What crosses.** The two `:crosses` sets are equal.

A `?` in a compared figure leaves that comparison open. The `?` is already an open question by name and figure, as today.

**The lines.** A click's match is the second line of its entry under `connections`, as the position line of cad-core-068 is.

Matched:
```
  fixed       kit.beam-seats, kit.beam.socket to kit.hull.seat: rigid in every state
              matched: face on face, 200 mm by 200 mm, 4 to 4, rigid, load crosses
```

Matched as far as is known:
```
              matched so far: face on face, 4 to 4, rigid, load crosses; open: the size of `kit.hull.seat` is `?`
```

Do not match. Each comparison that differs is named, the coming side's first, then the host's:
```
  fixed       kit.beam-seats, kit.beam.socket to kit.hull.seat: rigid in every state
              do not match: a journal and a face make no pair; 200 mm by 200 mm to 250 mm by 200 mm; 4 off to 3; turn about z to rigid; load and power cross `kit.beam.socket`, load crosses `kit.hull.seat`
```

A click line allowing more than its sides:
```
              do not match: when folding it allows turn about x, its sides allow none
```

No other side. This goes in the same block, after the clicks, one line per interface no connection joins in any state:
```
  no other side  kit.hull.spare-seat: on `kit.hull`, 1 off; no connection joins it
```

**Force.** "Do not match" and "no other side" are reported, never refused. The brief is explored, and a limit not met does not stop the build. A click that does not match still places what it can. The design's status names each mismatch, as it names a limit not met. "No other side" is not an open question and does not change where the design stands (open question 1).

## 4. Open question 1 of cad-core-068: a joint that moves, whose is the box?

Each side's own. A joint that moves (a slewing ring) has one side fixed on each part:
- the hull's ring (`boat.hull.drive-mount`) stands with the hull;
- the drive's ring (`boat.drive.flange`) stands with the drive.

The movement belongs to the click (`:allows turn :about z`), between the two boxes, and each side says it permits it.
- When the click turns in a state, the drive's side turns with the drive and the hull's side stays.
- What it carries is judged as "free to move" is today (ruling 1 on cad-core-058; owner 2026-12-05): not yet testable in a state that alone allows the movement, and at the station its landing says where the movement holds in every state.
- A click has no box, so the question "one box cannot be both" does not arise.

Open question 2 of cad-core-068 (draw the box at the middle of the part's face?) also goes away. The side says where it is on its own part (`:on`, `:at`), and nothing is guessed.

## 5. An interface placed while its part is not (deviation 1 of cad-core-068)

For the drive's flange above. Each interface's box is its own line under `boxes`, followed by one line naming it and the part behind it:

```
  boat.hull  x 0..4000  y 0..1000  z 0..600
  boat.hull.drive-mount  x 2850..3150  y 350..650  z -20..0
  boat.drive.flange  x 2850..3150  y 350..650  z -70..-20
  not placed        boat.drive: `boat.drive` has a `?` in its envelope
  interface         boat.drive.flange: placed, on `boat.hull.drive-mount`; its part `boat.drive` is not: `boat.drive` has a `?` in its envelope
```

In the existing form, the closure line `not placed  boat.flange: …; its own box stands on `boat.hull`` is replaced, in the same slice, by the same shape:

```
  interface         boat.flange: placed, on `boat.hull`; its part `boat.drive` is not: `boat.drive` has a `?` in its envelope
```

The interface is said to be placed, and the part behind it is the one not placed: the owner's sense.

That old phrase appears only in two test files' inline briefs (`crates/cad-vocab/tests/conceptual_brief.rs`, `crates/cad-vocab/tests/realise.rs`). None of the four briefs prints it (measured), so no frozen brief reads differently.

## 6. How every existing brief keeps reading as it does

- **The new form only switches on where it is written.** None of the four briefs writes `:kind interface`, `:offers`, `:crosses`, or `:on`, `:at`, `:allows` or `:about` on a `define`.
- **Every `connect` in them joins parts or assemblies.** That is the existing path, and it is unchanged:
  - `:on`, `:from`, `:at` and `:envelope` on a connection keep their meaning;
  - so do position lines with faces;
  - so do sub-parts counted once (finding 3 of answer 1 is left as it is for parts).
- **The frozen two**, `examples/proa/proa-brief.cad` (19 connects; 190 report lines) and `crates/cad-vocab/tests/toolroom-lathe-brief.cad` (26 connects; 484 lines), are held byte for byte by the existing corpus and brief tests; each slice runs them (answer 8).
- **The only wording change** in the existing form is the closure line in answer 5, which none of them prints.

`briefs/proa.cad` (the owner's and the app's; read only, nothing changed) needs nothing to read as now. To use the form, the owner would write:
- **beam sockets.** The ama beam's `socket :off 4` against the pod beam's four. The brief's `:chosen` puts two at the pod beam's end and two at the tines' tails, so either two rows of two (`end-sockets`, `tail-sockets`, two clicks) or one row if they are evenly spaced;
- **`mast-step`.** `rig.mast.heel :offers axis :allows turn :about z` against `hulls.main-hull.mast-step`;
- **`lifting-foil-socket` and `end-foil-sockets`.** A hull socket `:offers bore :allows turn :about z` and the foil's `leg :offers journal`. The v0.23 proposal (one socket taking a foil's leg or a drive's leg) is two clicks on one side in two alternatives, which the form allows;
- **`ama-stow`.** Its `:envelope 2440 mm 750 mm 310 mm` would become a side's box: which part brings the chocks is the owner's to say. Open question 3 of cad-core-068 (its figures) is untouched;
- **the shrouds and `spine-in-hull`.** No change: they are finding 4, not this item.

`briefs/toolroom-lathe.cad` (read only) needs nothing. To use the form, the owner would write:
- **the powered carrier's receiver.** One side, `powered-carrier.receiver`, and three cassettes each with its shank. They are clicked by state (`:when milling`, `large-wheel-grinding`, `small-tool-grinding`), which is the Lego case exactly;
- **`d1-3-nose`.** `:offers taper` on the spindle nose and the chuck's back;
- **`radford-drop-in` and `common-drop-in`.** Two sides on the flush table, or one side taking two holders in different states;
- **`spindle-bearings`, `table-bearing`, the swivels.** Each side says the turn it permits, and the click's `:when orienting` lines stay as they are.

## 7. How `realise` would tie a brief's interface to the drawn one

**At check, no kernel:**
- `realise <interface path> :by <instance>.<interface> …` names drawn interfaces. These are the names the assembly pack's `interface` word reads (`ama-pod-1.deck-a`), in copy order, or one with `:copy n` (Law 10).
- It is refused if:
  - the instance does not realise the side's part (or the right copy of it);
  - the drawn interface's kind is not the side's `:offers`. The kind is known at check from the part's own file or a `tbd`'s declared offer, as `mate` reads it today;
  - the count named is not the side's total.
- `realise <click> :by <mates>` exists already for connections. It gains one refusal: a mate named must join two drawn interfaces that realise the click's two sides, else "`<mate>` joins `<a>` and `<b>`, which realise no side of `<click>`". The check today that a foot lands on what realises an end of the connection becomes "on what realises a side of it".

**On every build:** each realising interface's site lies inside its side's box at its place, judged like an instance in its box: met, not met by how much, or not yet testable.

**What the drawn level already covers, and the brief does not repeat** (`cad-board/src/mate.rs`, `Mate::new`):
- the kinds pair (`MateRefusal::Kinds`);
- a journal and a bore of one nominal, and their ISO 286 fit (`Nominal`, `FitReport`);
- threads alike (`Threads`);
- a taper's gauge and angle (`Taper`);
- bolt layouts alike, count and pcd (`Layout`);
- tap drill against ISO 273 clearance (`Joint`);
- the DoF ledger (`OverConstrained`, `Unsolved`);
- a loop verified where the tree placed it (`Inconsistent`).

**What only the brief compares:** the footprint, what crosses, the click's movement in each state against the sides', and which part carries each side.

## 8. The build, as slices

Fixture first in every slice, seen red against the code before it (deviation 4 of cad-core-068). Each step commit is `&&`-gated on `scripts/check-step.sh`, run with the touched test files by name and the frozen briefs' tests. `scripts/check-item.sh` runs once, before the receipt.

**S1: an interface is a node of its part.**
- Code:
  - `pack/brief.dsl`: `define`'s slots and gloss;
  - `types.rs`: `noun-kind` gains `interface`; `Ty::Crossing` is added;
  - `pack/brief.rs`: `Kind::Interface`, `Draft`'s new fields, `read_statement`, `node()`'s refusals, the tree's line.
- Tests: a new `crates/cad-vocab/tests/brief_interfaces.rs`.
- Appendix F and G are regenerated (a signature change makes both stale).
- Rulings touched: cad-core-047 (the tree), cad-core-049 (rows, now per copy for interfaces only).

**S2: the click.**
- Code: `pack/brief.rs`:
  - `connection()` takes two interfaces, its ends being their parts;
  - the refusals of answer 2;
  - `position_only` admits `:at` alone on a click;
  - `Connection` keeps its two sides.
- Rulings touched: 2026-12-02 (kept), cad-core-048 (landing), cad-core-068 item 2 (the position line), Q16 (b).

**S3: the boxes.**
- Code: `pack/brief/boxes.rs`:
  - each side's box stands on its part's face at its place, outward, and moves and turns with its part;
  - the click places the coming part by its first pair and verifies the rest;
  - a side placed through the click while its part is not;
  - answer 5's lines, both forms;
  - `sheet.rs` is checked for the new boxes.
- Rulings touched: cad-core-068 item 3 (each box stands with its own part), cad-core-060 point 2, deviation 1 of cad-core-068, rulings on cad-core-058 (free to move).

**S4: the match.**
- Code:
  - a new `pack/brief/sides.rs`, so `brief.rs`'s clusters do not grow past 12 names;
  - in `cad-board/src/mate.rs`, `Mating::of` exposed as one public function. That is a ratchet baseline change; `budgets.txt` goes to cad-board 363, with the reason.
- The lines of answer 3, and one other side per state and arrangement.
- Rulings touched: T3's mate table (reused, not changed).

**S5: interfaces on assemblies, public and private.**
- A side on an assembly; `:carried-by` on the click as today.
- Rulings touched: 2026-12-03, cad-core-054-R1.

**S6: realise.**
- Code: `pack/brief/realise.rs`, answer 7.
- Rulings touched: rulings on cad-core-057 (option A) and cad-core-058.

**S7: carriers.**
- `connect`'s gloss.
- The V&S brief row, by hand, as cad-core-068 did, if ruled.
- Appendix F; `conduct`'s text if it names the form.
- `check-item.sh` once. Push on green (rule 19).

**What would stop it:**
- a frozen brief reading one byte differently;
- the mate table needing a pair the drawn level does not have;
- a footprint that needs a turn other than a quarter-turn (finding 4);
- the owner ruling "no other side" a fourth kind of gap. That changes the V&S sentence "Gaps are of three kinds": a re-rule of answer 3, not a session's call.

---

## Deviations (with reasons)

1. **I ran the engine.** Measuring meant running `scripts/check-brief.sh` on scratch briefs in `/tmp/cad069/` and on the four existing briefs, read only. It used the already-built example and wrote no file in the repository. The scratch directory was removed.
2. **I read a few files beyond the list.** Each is one the prompt points at without naming it:
   - `receipts/inbox/cad-core-068.md` (the drive's flange it names);
   - `crates/cad-board/src/mate.rs` (the drawn check, found from `expose` and `mate`);
   - `crates/cad-vocab/src/types.rs` (the slot types the form uses);
   - the two `briefs/` files and `examples/proa/platform.cad`'s `realise` lines (answers 6 and 7);
   - the `interfaces` tool's description in `crates/cad-mcp/src/server.rs`.
3. **The receipt is not committed**, so that `git status` shows it alone, as the prompt's gate reads.

## Open questions

1. "No other side": reported only, not an open question and not a change to where the design stands, as proposed? Or a fourth kind of gap? The latter changes the V&S's "Gaps are of three kinds".
2. "Do not match": reported, the click still placing what it can, and the design's status naming it, as a limit not met is? Or refused at check, as `mate` refuses at the drawn level?
3. A click between two interfaces has no `:envelope` of its own, since each foot has its box. Is that right? The existing form keeps its `:envelope` unchanged.
4. `:crosses` is a closed list, `load` and `power` for now, the others landing with a design that uses them. Is that right?
5. The existing form stays alongside, for a joint sketched before its sides are known, and one joint is said in one form or the other, never both. Confirm, or rule a date for withdrawing it.
6. The V&S "Connections" paragraph says "the lexicon's `interface` is what one part offers and belongs to the draughting set". With `:kind interface` at the brief's level, that sentence needs the owner's restating. Sessions edit only the appendices of `docs/eop`.
7. A finding outside this item: a sub-part under a part several off is counted once, not once per copy (measured). The proposal counts interfaces per copy; parts are left as they are. Should that be ruled for parts too?

## R/T

7 open questions raised · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

- Removed `/tmp/cad069/`, six scratch briefs of a few hundred bytes.
- No test ran, and no database or worktree was made. `df -h ~` shows 459 GB free, so `target/` is kept (AGENTS cleanup 3).
