# Receipt: cad-core-108 — the layout's starting part, `:datum`; and what is left of the nested reader (build)

## ID

cad-core-108, row T9.7. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-105" and "The owner on the datum, and on the boats" (its first paragraph); "Rulings on cad-core-102 and its R2" and "Rulings on cad-core-103". Branch `main`. HEAD before: be78be5.

**HALT at S1, on the prompt's first stop condition: "either frozen brief's report changes by a byte, the 'not stated' line included".** Both frozen briefs lay out boxes and state no datum, so both would gain the ruled "not stated" line. The line and where it falls are under "The halt". I did not work round it. S1 is committed with that line held back. S2 to S7 are not built.

| commit | slice |
| --- | --- |
| 7e986f6 | S1, `:datum` read, checked and laid out from; the not-stated line held |
| (this receipt) | |

**The build that has it:** `main` at 7e986f6. Every print below is from `check_brief` built at 7e986f6 in the test-release profile.

**check-item green; not pushed.** `scripts/check-item.sh` ran once, at 7e986f6: green, **164 s** (check-all 122 s, conformance 27 s, coverage appendix 9 s). 1,460 test results passed, 0 failed, 64 ignored (cad-core-105: 1,455 and 63; the one new ignored test is the held line's). Conformance: t6 53 examples, toolroom 49, proa 18; 0 facts differ from 1.1.4. The item halted, so under rule 19 it is not pushed. Separately, the owner's commits lie on `main` unpushed: 462b234 to be78be5 under mine, 0c1e4db under mine and 9b6ce12 (V&S v0.38) over it. The push is the ruler's.

**The other stop conditions.**
- **No recorded fact of any corpus differs** (conformance above).
- **No owner file or frozen brief reads differently, by a byte**, at 7e986f6 against the build at be78be5. I compared both frozen briefs, both proa designs, the lathe's brief and both committed domains: each report, `--print nested` with its stderr, `--rests-on nothing` and `--chosen`, and three `--against` reports, the timing line aside. Every one is identical. The `:datum` code changes nothing in a brief that does not state one, and the not-stated line is held.
- **No word or slot was needed** beyond `:datum`, which is ruled.
- S2's condition (a box moving when the layout starts from an inner part) was not reached.

## The halt

**The ruled line, built and measured before it was held.** With the line in, each brief with boxes gained exactly one line and nothing else changed. In every case it comes just before the first `boxes,` block, after the design's sources and domain lines:

| file | report line | the line |
| --- | --- | --- |
| `examples/proa/proa-brief.cad` (frozen) | 51 | `laid out from  proa.hulls.main-hull, the first sized part written: no `:datum` is stated` |
| `crates/cad-vocab/tests/toolroom-lathe-brief.cad` (frozen) | 55 | `laid out from  toolroom-lathe.bed, the first sized part written: no `:datum` is stated` |
| `briefs/toolroom-lathe.cad` | 55 | `laid out from  toolroom-lathe.bed, the first sized part written: no `:datum` is stated` |
| `briefs/proa.cad` (the 39 footer) | 179 | `laid out from  proa.main-hull.main-hull.skin, the first sized part written: no `:datum` is stated` |
| `briefs/proa-20.cad` (the 20 footer) | 179 | `laid out from  proa-20.ama.ama, the first sized part written: no `:datum` is stated` |
| `domains/proa_v1.cad`, `domains/proa_v2.cad` | — | none (a domain has no boxes) |

Where the arrangements' starting parts differ, the line lists each, followed by the arrangements it holds in (`; in sailing, taking …`). No file here has more than one.

**Why I did not work round it.** The ruling says the report names the part and says it was not stated, and the prompt says to stop if a frozen brief would gain the line. Both do, because each lays out boxes and neither can state a datum. A line printed only in some cases, or anywhere but the report, would be a different rule. That choice is the ruler's (open question 1).

**What is held, exactly.** In `brief.rs`, the report's `said` gives no line for `Ok((_, false))`, the starting part not stated. Restoring the ruled line takes one match arm: `Ok((p, false)) => Some(format!("{p}, the first sized part written: no `:datum` is stated"))`. The arrangement already carries the part (`Arrangement::ground`). The test `with_no_datum_the_report_names_the_starting_part` (`brief_datum.rs`) says the ruled line and is `#[ignore]`d with the reason. I saw it red with the line held and green with it in.

## Done

### S1, `:datum` (7e986f6)

- **The pack** (`pack/brief.dsl`): `(datum flag)` on `define`, a note, and a clause in the gloss: "a part may be the datum, the one the layout starts from and the rest is measured from (:datum)". Appendices F and G are regenerated: the signature row, the slot list, and "`define :datum`: never used".
- **The reader** (`brief.rs`):
  - `Draft::datum`, read as a flag.
  - Refused on anything but a part's `define`: "`:datum` is said on a part's `define`: the part the layout starts from".
  - A second datum is refused, naming the first: "`bench.frame`: the datum is `bench.top` already (line 2): a design starts from one part".
  - `Concept::datum` holds the stated part's path.
- **The layout** (`brief/boxes.rs`, `arrangement`):
  - Stated, the boxes are placed breadth first from the datum's box, wherever the datum stands in the tree. The datum stands as the first box did, its low corner at the origin.
  - Not stated, from the tree's first sized box, as before.
  - A datum with a `?` in its envelope places nothing. Each part that has a box but is not reached says why: "the datum `bench.top` has a `?` in its envelope, so nothing is placed".
  - `Arrangement::ground` records which part the layout started from and whether it was stated, or why nothing was placed (`type Ground`).
- **The report:** one line before the boxes, `laid out from  <part>, the datum (`:datum`)`, or `laid out from  nothing: <why>`. The not-stated form is held (above).
- **The nested print** carries `:datum` as written, `(define top :kind part :envelope 1800 mm 700 mm 40 mm :datum)`, and reads back to the same report. I checked this by hand on the fixture. The printer's order is unchanged; that was S3.

**The fixture** (in `tests/brief_datum.rs`): a bench whose top stands on a leg frame, with a vice bolted to the top at its back right. One version is written top first, the other vice first.
- With `:datum` on the top, both orders give the same boxes:
  - top x 0..1800, y 0..700, z 0..40;
  - frame x 50..1750, y 50..650, z −860..0;
  - vice x 1450..1750, y 400..600, z 40..190.
- Without a datum, the vice-first version starts from the vice: vice x 0..300, y 0..200, z 0..150, and top x −1450..350, y −400..300, z −40..0.

**Red first.** All five tests failed before the change. `:datum` was no slot, so each brief was refused.

### `:datum` read aloud (three lines)

- `define bench.top :kind part :envelope 1800 mm 700 mm 40 mm :datum`: "Define the bench's top, a part, eighteen hundred by seven hundred by forty millimetres, the datum."
- `define boat.hull.spine :kind part :envelope 11500 mm 300 mm 1080 mm :datum`: "Define the hull's spine, a part, eleven thousand five hundred by three hundred by a thousand and eighty millimetres, the datum."
- `(define bed :kind part :envelope 1200 mm 200 mm 200 mm :datum)`, nested under `toolroom-lathe`: "Define the lathe's bed, a part, twelve hundred by two hundred by two hundred millimetres, the datum."

### The owner's datum, the spine, measured in memory

Nothing here is built for it. These are facts for the ruling on S2. I made a copy of each proa design in `/tmp`, with `:datum` added on the spine's line only, and `domains/` and `docs/eop/` copied beside it. The owner's files were not written.
- **The 39 footer:** `laid out from  proa.main-hull.main-hull.spine, the datum`. The box lines over all states fall from 39 to 9. The skin is not placed, because `spine-in-hull` (line 292) has no landing (its report already says "where it lands is not said yet"). The skin's own line then reads "`proa.fore-foil-sockets`: `proa.main-hull.main-hull.fore-foil-sockets` is 2 off: its spacing is `?`". S2 needs an `:inside` landing on `spine-in-hull`, and that is the owner's to write.
- **The 20 footer:** the spine is `:envelope ? ? ?`, so `laid out from  nothing: the datum `proa-20.main-hull.main-hull.spine` has a `?` in its envelope, so nothing is placed`. The box lines fall from 9 to 0.

### Not built (the halt)

S2 (a datum inside another part), S3 (the nested print as ruled; the 20 footer's read-back), S4 (`:rests-on` inherited), S5 (`:serves`), S6 (`--trail`), S7 (`:driven`).

## The 39 footer printed nested; the 20 footer's verdicts read back

Not given; S3 was not reached. At 7e986f6, `--print nested` of every owner file, with its stderr, is byte for byte what it was at be78be5. So cad-core-105's section "The 39 footer printed nested by the engine, in full" and its halt's 20 footer comparison still stand as printed there.

## `--trail`, `:serves`, `:driven`

Not built; the item halted at S1. There is no `--trail` print and no `:serves` or `:driven` line to show or read aloud.

## Files

- **New:** `crates/cad-vocab/tests/brief_datum.rs`.
- **Changed:** `crates/cad-vocab/src/brief.rs`, `crates/cad-vocab/src/brief/boxes.rs`, `crates/cad-vocab/src/pack/brief.dsl`, `docs/eop/EOP-VS-CAD-DSL-001_FreeCAD-Domain-DSL_Vision-and-Scope.md` (Appendices F and G, by their scripts only).
- **Public API:** unchanged. No baseline or budget moved. `Arrangement::ground` and `Ground` are `pub(super)`.
- **Not touched:** `domains/`, `briefs/`, `docs/eop/EOP-VS-PROA-*`, and the owner's untracked files (`briefs/proa.cad.bak`, `domains/proa_v3.cad`, `.DS_Store`).

## Tests

- **Step gate:** `bash scripts/check-step.sh --paths …`, the five paths one by one. It was red first on clippy (`type_complexity`, `shadow_unrelated`), fixed, then green in **144 s**.
- **Item gate:** `scripts/check-item.sh`, once, at 7e986f6: green, **164 s**. 1,460 passed, 0 failed, 64 ignored. 0 facts differ.
- **New, `brief_datum.rs`:** five pass, all seen red first:
  - `a_stated_datum_gives_the_same_boxes_in_either_order`;
  - `with_no_datum_the_layout_starts_from_the_first_sized_part`;
  - `an_unsized_datum_places_nothing_and_says_why`;
  - `a_second_datum_is_refused_naming_the_first`;
  - `a_datum_is_a_part_s`.

  One more, `with_no_datum_the_report_names_the_starting_part`, is ignored: it is the held line.
- **The owner's files** were measured by the session, never by a test (cad-core-089), as under "The other stop conditions".

## Deviations (with reasons)

1. **S1 is committed in part.** The not-stated line is held, and its test is ignored with the reason. Everything else in S1 is committed: it changes no brief written today, and it is what S2 builds on. cad-core-105 committed the slice it halted in on the same grounds, and that was accepted.
2. **"The first sized part written" is built as the tree's first sized box, as today.** That is depth first, each node's children in written order. In a flat brief it can differ from the first line written, for example where a part is defined later under an assembly defined earlier. The ruling says "as today", so I kept today's.
3. **A datum not in an arrangement** (under an alternative that arrangement does not take) places nothing in it, and says "the datum `…` is not in this arrangement, so nothing is placed". That is not ruled; it is treated as the unsized case (open question 2). No fixture has it.
4. **I measured the owner's datum in memory**, the spine on both proa designs, beyond the slice. These are facts for the ruling on S2, and nothing was built on them.
5. **The owner's app changed both proa designs during the session** (V&S v0.36 to v0.37, then v0.38 in 9b6ce12). To keep the comparison fair, I re-ran it with both builds on the files as they then stood.

## Open questions

1. **The halt.** Both frozen briefs would gain `laid out from  <part>, the first sized part written: no `:datum` is stated` (lines above). Which rules?
   - (a) The frozen briefs gain the line, and the freeze is re-taken with it.
   - (b) The line is printed only where the starting part could differ by order. I have not designed this.
   - (c) The line goes somewhere other than the report.
   - (d) Something else.
2. **A datum under an alternative that an arrangement does not take:** does that arrangement place nothing (as built), start from the first sized part, or is it refused?
3. **The owner's datum on the proa designs:** neither design can be laid out from the spine as it stands. In the 39 footer `spine-in-hull` has no landing. In the 20 footer the spine is `? ? ?`. Is S2's fixture (the hull of `brief_inside.rs`, the spine landed `:inside` the skin on its bottom) the case to build against while the owner's designs say neither?

## R/T

R: `:datum` is built: read, checked (a part's, one in a design), laid out from whatever the order written, and an unsized datum places nothing and says why. It is proven on a bench that could be made, and every owner file and frozen brief reads byte for byte as before. T: the ruled not-stated line would change both frozen briefs (the halt). S2 to S7 wait on the ruling.

## Notes for a later session (AGENTS rule 18)

- **The start is one `match` in `boxes.rs` `arrangement`** ("breadth first from the datum …"). It gives `root` and `ground`, and `unreached_why` is the one reason for what nothing reaches. The report's line is in `brief.rs`, just before the arrangements are written. Its `said` closure is where the held not-stated line goes back in.
- **S2 starting point:** the datum is placed at its low corner, as the first box was. An inner datum will need the outer placed so that every box matches the outer-first layout: the `:inside` landing read the other way (`inward` gives the inner's centre from the outer's). Check it against `brief_inside.rs`'s hull (skin 11900 × 2440 × 1890, spine 11500 × 300 × 1080 inside on its bottom at 0 0).
- **Comparing owner files:** symlinking `domains/` into a `/tmp` copy makes the domain "not read … within the project". Copy `domains/` and `docs/eop/` instead. The timing line is `check_brief: <file> … in <n> ms`; strip it with `grep -v -E '^check_brief: .* in [0-9.]+ ms$'`.
- **The owner's app commits to `main` mid-session** (9b6ce12 landed over 7e986f6). Measure both builds on the files as they stand at the time, not against a stored baseline.

## Cleanup

- `/tmp/cc108` (the builds, the copies of the tree, the snapshots and the scripts) is removed after this receipt is committed.
- `target/` is kept: 434 GB free, above 200 GB.
- No database touched, no fuzz run, no worktree made; no other repository touched.
