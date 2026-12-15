# cad-core-068 — the known unknown: the interface fixed, its position free

## ID

cad-core-068, branch `main`, pushed to `origin` after this receipt's commit. Commits: 7d92513 (slice 1), 8207ee1 (slice 2), bd0508d (slice 3), f0839f2 (gloss, V&S row, Appendix F), then this receipt. Its parent is the dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, row T9.1, and "Owner's ruling (2026-12-15): the known unknown" (V&S Q16, option (b)). While this item was out, the owner added the Lego statement and row T9.2 to the dispatch (9cdb611, 4ecb5a3). Both say they confirm this item as issued, and they change nothing in it.

## Done

- **Item 1.** A connection with its own box is placed on its host when the part that brings it has a `?` in its envelope or no envelope. The box is drawn, counted in the envelope so far and judged for overlap. That part, and what hangs beyond it, still reads as not placed, and nothing is guessed: if how many of that part there are is `?`, the box is not drawn.
- **Item 2.** `connect <name> :on … :from … :at …`, on a line of its own, is the connection's position in every state; with `:when`, it is that state's line, as before. The report prints the position on a line of its own. The lists, and so the delta, name each line "the interface" or "the position of".
- **Item 3.** A connection's box stands with the part that brings it and is turned with it, so what comes stands off by the box as it stands with that part. This reverses rulings on cad-core-060, point 2, first half.

## Files

- `crates/cad-vocab/src/pack/brief/boxes.rs`: `host_feet`; the connection's box loop takes (host box, foot) pairs; the closure gains "; its own box stands on `<host>`"; the box and the stand-off use the turned axes of the part that brings it; the module doc.
- `crates/cad-vocab/src/pack/brief.rs`:
  - `Said::position`, `Connection::position` and `Source::position_of`;
  - `position_only`, and the refusals of a line on a connection's own path under C0097;
  - `landing_in`, `lines` and `lands` read the position;
  - the report's position line, and `Concept::shown`, which names each line in a list.
- `crates/cad-vocab/src/pack/brief.dsl`: `connect`'s comment lines and gloss.
- Tests:
  - `crates/cad-vocab/tests/conceptual_brief.rs`: 6 new tests, 1 renamed and changed;
  - `crates/cad-vocab/tests/brief_sheets.rs`: 1 new test.
- `docs/eop/EOP-VS-CAD-DSL-001_…md`:
  - the Lexicon model's brief row, by hand (one sentence on `connect`);
  - Appendix F, by `scripts/lexicon-appendix.py`. Appendix G was already current (no slot changed).
- No change to `sheet.rs` or `realise.rs`: both read the arrangement's boxes and needed nothing new.
- No brief under `briefs/` or `examples/` changed. Nothing in cad-engine or cad-board changed. No public API change, so no ratchet baseline moved.

## Tests

- **Each fixture was written first and seen red:**
  - slice 1: the conceptual test failed (no flange box). The sheet test was written after the code, then seen red against the old `boxes.rs` and green against the new;
  - slice 2: 3 tests failed;
  - slice 3: 3 tests failed (the changed cad-core-060 test and 2 new ones).
- `scripts/check-step.sh` was green before each commit: 144 s, 128 s, 115 s, and 133 s for the docs commit. Slice 1's first run was red on `cargo fmt`; I ran `fmt` and it was green.
- **`scripts/check-item.sh` passed once, warm, before this receipt: total 123 s.**
  - Stages: check-all 92 s, conformance 26 s, demos 2 s, the rest about 1 s each.
  - 1227 tests passed, 0 failed, 63 ignored.
  - Conformance: t6 53, toolroom 49 and proa 18 examples, 0 facts differ.
  - Appendix F and G `--check` current.
- **Stop conditions: none met.**
  - `examples/proa/proa-brief.cad` and `crates/cad-vocab/tests/toolroom-lathe-brief.cad` read byte-identical to a baseline taken before slice 1, report and every sheet, after each slice and at the end.
  - No figure is guessed. A placement on the host needs only the host's box, the landing and the turn.
  - A position line in every state was refused before this item, and a `:when` line means what it did.
  - No recorded fact differs.
- **The cad-core-060 test that pinned the other way:** `a_connection_s_box_stands_as_the_part_it_lands_on` becomes `a_connection_s_box_stands_with_the_part_that_brings_it`. Turned 90 about z, the plinth box changes from x 2300..2700 y 400..600 to x 2400..2600 y 300..700. The step on the turned deck is unchanged, because its cabin stands as the deck does.
- **New tests:**
  - `a_stated_interface_is_placed_on_its_host_whatever_is_behind_it`;
  - `an_interface_and_its_position_are_said_apart`;
  - `a_position_moved_moves_the_box_and_leaves_the_interface_untouched`;
  - `a_position_is_said_once_and_a_line_of_its_own_says_only_it`;
  - `turned_about_x_what_comes_stands_off_by_the_connection_as_it_stands`;
  - `an_interface_on_its_host_is_turned_with_the_part_not_yet_designed`;
  - `an_interface_is_drawn_on_its_host_while_the_part_behind_it_is_not` (the sheet test).

### The small brief, before and after each slice

The slice 1 brief:

```
define  boat :kind product
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.drive :kind part :envelope ? ? ?
define  boat.prop  :kind part :envelope 300 mm 300 mm 300 mm
define  boat.skeg  :kind part :envelope 400 mm 100 mm 200 mm
connect boat.drive :to boat.hull :as flange :on bottom :from top :at 1000 mm 0 mm :envelope 300 mm 300 mm 50 mm
connect boat.prop :to boat.drive :as shaft :on bottom :from top
connect boat.skeg :to boat.hull :as skeg-root :on bottom :from top :at 1100 mm 0 mm
limit   boat.external-envelope.height :at-most 900 mm
```

Slice 1, its boxes before:

```
boxes, every state
  boat.hull  x 0..4000  y 0..1000  z 0..500
  boat.skeg  x 2900..3300  y 450..550  z -200..0
  not placed        boat.drive: `boat.drive` has a `?` in its envelope
  not placed        boat.prop: no connection with a landing reaches it from `boat.hull`
  not placed        boat.flange: `boat.drive` has a `?` in its envelope
  not placed        boat.shaft: `boat.drive` has a `?` in its envelope
  places            boat.skeg-root: boat.skeg
  envelope          so far 4000 mm 1000 mm 700 mm; not yet in: `boat.drive`, `boat.prop`, `boat.flange`
  met so far        limit boat.external-envelope.height :at-most 900 mm: 700 mm
```

and after:

```
boxes, every state
  boat.hull  x 0..4000  y 0..1000  z 0..500
  boat.skeg  x 2900..3300  y 450..550  z -200..0
  boat.flange  x 2850..3150  y 350..650  z -50..0
  not placed        boat.drive: `boat.drive` has a `?` in its envelope
  not placed        boat.prop: no connection with a landing reaches it from `boat.hull`
  not placed        boat.flange: `boat.drive` has a `?` in its envelope; its own box stands on `boat.hull`
  not placed        boat.shaft: `boat.drive` has a `?` in its envelope
  places            boat.skeg-root: boat.skeg
  overlap           boat.skeg and boat.flange
  envelope          so far 4000 mm 1000 mm 700 mm; not yet in: `boat.drive`, `boat.prop`
  met so far        limit boat.external-envelope.height :at-most 900 mm: 700 mm
```

The tree, the connections and the open question (`boat.drive`: its envelope's length, width and height are `?`) read the same before and after.

Slice 2 writes the flange as `connect boat.drive :to boat.hull :as flange :envelope 300 mm 300 mm 50 mm` and then `connect boat.flange :on bottom :from top :at 1000 mm 0 mm`. Before slice 2 this brief was refused:

```
refused
  line 7  C0097 brief: line 7: a line on the connection `boat.flange` says the state it holds in: `connect boat.flange :allows turn :about z :when folding`
```

After slice 2, its boxes are the same as slice 1's after, and its connections read:

```
  fixed       boat.flange, boat.drive to boat.hull: rigid in every state, envelope 300 mm 300 mm 50 mm
              position in every state, on its bottom from the top at 1000 mm 0 mm
```

Moved to `:at -1000 mm 0 mm`, only three lines differ:
- the position line reads `at -1000 mm 0 mm`;
- `boat.flange  x 850..1150  y 350..650  z -50..0`;
- the overlap with the skeg is gone.

The interface line is unchanged. The delta, with section 5 "Where it goes" reading differently and section 4 "The drive" the same, lists under 5 `line 7  the position of `boat.flange`: connect boat.flange :on bottom :from top :at -1000 mm 0 mm`. No interface line is listed.

Slice 3 adds `:turned 90 deg :about z` to the slice 1 flange and gives it a 400 by 200 by 50 box. One line differs: `boat.flange  x 2800..3200  y 400..600` before, `x 2900..3100  y 300..700` after.

### briefs/proa.cad, as it stands now (read only)

I read the owner's file, as committed at 19aeda8 and unchanged while I read it, with the code before slice 1 and with the final code.

- **No interface that was not placed before is placed now.** The file has one connection with its own box, `proa.ama-stow`, and both its ends have boxes.
- **What reads differently, in folded, all from item 3:** `ama-stow` is turned 270 about x, so its 2440 by 750 by 310 box now stands with the ama: 750 high and 310 across.
  - `proa.hulls.ama`: z 280..1030 becomes z -160..590 (440 lower).
  - `proa.ama-stow`: y 3210..3960 z 1030..1340 becomes y 3430..3740 z 590..1340.
  - `proa.connector-blades` does not close: by 0 −1120 −810 (1382.2 mm apart) becomes by 0 −1120 −1250 (1678.4 mm apart).
  - Its `:chosen` text ("310 of air between its top and the pod beam's underside") was written to the old ruling. In the ama's own frame its envelope would read 2440 750 310 → 2440 310 750. That is the owner's call.

## Deviations (with reasons)

1. **A closure placed only on its host keeps `NotPlaced` and adds "; its own box stands on `<host>`".** A new `Closure` variant would grow the public API. Nothing is placed across the connection, so "not placed" is true of what is behind it.
2. **I read "the delta lists them apart" as the V&S delta.** There is no brief-against-brief delta. A list (rests-on, nothing, the delta in full) names each line of a connection that has a position line "the interface `x`" or "the position of `x`". A connection said on one line is listed as before, so the pinned briefs list identically.
3. **A `:when` position line keeps today's meaning and the one-line-per-state rule.** It makes the connection hold in that state, and its landing wins there. The report prints it on the position line, not in the interface's line.
4. **The sheet test of slice 1 was written after the code.** It was seen red against the old code before commit.

## Open questions

1. When the connection itself allows a movement (a slewing ring), should an interface's box be free to move with the part that brings it, rather than with its host as now? I left that unchanged: it is a ruling, not a session's call.
2. If the host is the unknown and the part that brings the interface is known, should the box be placed in the middle of that part's facing face? Today it is not drawn. The prompt said "on its host".
3. `proa.ama-stow` in `briefs/proa.cad`: should its envelope be restated in the ama's frame (see above)?

## R/T

Open questions raised 3 · halt no · A.12 bumps 0 · Appendix B checks added 0.

## Cleanup

- Removed a scratch worktree of 131dc63 under `/tmp/cc068/wt` and its target (169 MB), and `/tmp/cc068` itself after this receipt.
- No database touched. With 460 GB free, `target/` is kept.
- The untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak` are not mine and are left alone.
