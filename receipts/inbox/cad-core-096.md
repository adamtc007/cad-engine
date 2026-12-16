# Receipt: cad-core-096 — findings from the proa's domain v2: two small fixes built, the third stopped; a part placed inside another (design only)

## ID

cad-core-096. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, last section ("The proa's domain v2 and both designs on it"), findings 1 to 4; the app's note `receipts/inbox/proa-domain-v2.md`.

- Branch `main`. HEAD was b3c2f34 at the start.
- Commits:

  | Commit | Item |
  | --- | --- |
  | 200a399 | A1 |
  | 30a6eca | A2 |

  Then this receipt. Each commit was made by path.
- **A3 is not built.** Its own stop clause fires: the frozen lathe brief holds the case (see A3 below).
- `scripts/check-item.sh` **passed**: 165 s, 11 stages, 0 failed.
- **Not pushed.** The owner's 34f372d and b3c2f34 lie unpushed under my commits, and A3 stopped. The push is the ruler's.

## Done

### Stop conditions

- **Frozen briefs.** Both read byte for byte as before after A1 and after A2: `crates/cad-vocab/tests/toolroom-lathe-brief.cad` and `examples/proa/proa-brief.cad`.
- **Proa designs.** The 39 footer reads byte for byte as before. The 20 footer changes only in A2's line, 9 times, once per arrangement (diff below).
- **Other reports.** `briefs/toolroom-lathe.cad` and `domains/proa_v2.cad` alone read as before.
- **Corpus facts.** 0 differ in check-item's conformance: t6 53, toolroom 49, proa 18.
- **How I compared.** Everything was read from `git show HEAD:` copies in `/tmp/cc096/p`, a scratch project with a `.git` marker and the PROA V&S files beside it. I ran the `check_brief` built at HEAD, after A1 and after A2, and compared with `cmp`.

### A1: a domain against another version of itself

Today's direction was the reverse of the ruling, so the note read it right and I changed it. Before, `domain_delta` printed the design's domain as "was" and the `--against` file as "is". The ruling is that the domain asked, or the design's domain, is "is", and the file after `--against` is "was". Asked through a design, the direction is now the same.

Before, `check-brief.sh domains/proa_v2.cad --against domains/proa_v1.cad` (exit 1):
```
no delta
  `proa` names no domain (`:domain`): there is nothing to compare
```
After (exit 0):
```
delta  `proa`, the domain asked, against domains/proa_v1.cad
statements  4 read differently, 3 gone, 11 new, 23 read the same
reads differently
  define main-hull.main-hull
    was   define proa.main-hull.main-hull :kind part :envelope ? ? ?
    is    define proa.main-hull.main-hull :kind assembly
  connect beam-root
    was   connect proa.beam.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root
    is    connect proa.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root
    is    connect proa.beam-root :carried-by proa.beam.fixed.beam :on front
    is    connect proa.beam-root :carried-by proa.beam.folding.pod-beam :on front
  …
```

Through the 39 footer, `briefs/proa.cad --against domains/proa_v1.cad`:
- Before: `statements  4 read differently, 11 gone, 3 new, 23 read the same`, with v2's lines as "was" and v1's as "is", ending `each is changed or said to stand; only then does the design name ../domains/proa_v1.cad`.
- After: `statements  4 read differently, 3 gone, 11 new, 23 read the same`, v2 as "is" and v1 as "was". There is no closing line; see Deviation 1.

When the domain is asked alone, the delta has no `here` lines, no "reads the same … the design's at them stand" block and no closing line, because there is no design. The version given must be a domain that checks, as before. The MCP server's `against` gets this case without any change of its own: it already passed a design naming no domain through to `domain_delta`.

### A2: the capability's interface line

The 20 footer, before (×9):
```
  interface         proa-20.beam.ama-root: placed, on `proa-20.ama.ama.ama-root`; its part `proa-20.beam` is not: `proa-20.beam.folding.ama-beam` has a `?` in its envelope
```
After (×9):
```
  interface         proa-20.beam.ama-root: placed, on `proa-20.ama.ama.ama-root`; its capability `proa-20.beam` is not: `proa-20.beam.folding.ama-beam` has a `?` in its envelope
```
The kind is looked up by the side's label. A capability's interface is labelled by its module even though its carrier is the box that stands. A part's side reads as before: the existing assertions in `brief_interfaces.rs:565`, `:630` and `:631` and `conceptual_brief.rs:3423` are unchanged and pass.

### A3: stopped, not built

**Proposed line.** A limit met so far names what the measure lacks, counting only the parts fitted in that state:
```
  met so far        limit proa.external-envelope.width :at-most 3960 mm :when folded: 2440 mm, without `proa.ama.ama`, `proa.beam.folding.pod-beam`, `proa.beam.folding.ama-beam`, … (not placed)
```

**Why it stops.** The frozen lathe brief holds this case in every arrangement.
- `toolroom-lathe.workholding` is a top-level part with `:envelope ? …`. It is not placed, so it bears on the length: a chuck stands off the spindle nose.
- Meanwhile the lathe prints `met so far        limit toolroom-lathe.external-envelope.length :at-most 1200 mm: 1200 mm`. This is 60 "met so far" lines in all.
- Under the proposal, the first would become `… : 1200 mm, without `toolroom-lathe.headstock.main-spindle`, `toolroom-lathe.workholding` (not placed)`.
- No reading of "bears on its measure" catches the ama in the 39 footer's folded width without also catching the workholding: both are unplaced parts of unknown place.

So the frozen brief would change, and under the prompt's clause I stopped and built nothing. The ruling needed is either to let the frozen lathe brief's met-so-far lines change, or to choose another form that leaves them alone, such as a line under the limit only where a requirement ties a part to it.

**Seen on the way, not changed.** The envelope's "not yet in" list counts parts not fitted in that state, for example the lathe's `powered-carrier` while turning. They are not missing from any measure, and the proposal leaves them out.

## Part B: a part placed inside another (design only, no code)

What I measured, from copies of the designs (rule 20 (i)):
- Today `:on bottom :from bottom` is refused: "a box is not turned: the face it comes from faces the face it goes to, so `:on bottom` takes `:from top`". No other slot or word says "inside". A landing is always face to face, outside.
- An interface's own `:envelope` stands outward from its face, and the part that comes lands on its far face. Tested: a hull root 300 deep on the back face (y 1000) puts the beam at y 1300.

### B1: how a design says it

**It cannot be said with the lexicon as it stands.** The least addition is one flag slot on `connect`'s landing, `:inside`, in the same family as `:released`:

```
connect proa.main-hull.main-hull.spine :to proa.main-hull.main-hull.skin :as spine-in-hull :inside :on bottom :at 0 mm 0 mm
```

Read aloud: "the spine to the skin, as spine-in-hull: inside it, on its bottom, at its centre".
- The part it comes from lies inside the box of the part it goes to. The face named by `:on` is that part's face, and the inner part's like face lies flush on it from within. So `:from` is refused with `:inside`, because it is that same face.
- `:at` works as on any landing, along the face from its centre; `?` is allowed and is an open question.
- `:inside` can be written on the line that makes the connection or on its own position line, in every state or `:when` one.
- `:allows` may go with it, a slide inside. `:turned` is refused with it in the first slice: an inside part stands as the outer one does.
- What the engine prints: the connection's line in the tree reads `… rigid in every state, inside it, on its bottom at 0 mm 0 mm`, and in the boxes `places proa.spine-in-hull: proa.main-hull.main-hull.spine`.

Set aside:
1. **Admitting `:on bottom :from bottom` to mean inside.** It needs no new word, but a slip of the pen would silently place a part inside where today it is refused (Law 5), and it does not read aloud to a machinist (rule 11).
2. **A node slot, `define … :inside <path>`.** That is a second way to place, apart from connections, and it would still need a face and a place.
3. **A new verb `place … :in`.** It is a word where a slot does.
4. **A box on the assembly itself.** An assembly has none; the skin is the envelope by the designs' own choice.

### B2: the boxes and what is checked

- **The inner part's box.** Its own `:envelope`, its `:on` face on the outer's `:on` face, on the inner side, centred at `:at`. For the 39 footer's spine (11500 × 300 × 1080, at 0 0 on the bottom), in the skin's frame from its centre: x −5750..5750, y −150..150, z 0..1080. The skin is x −5950..5950, y −1220..1220, z 0..1890.
- **The outer part's box.** Unchanged, its own envelope. The external envelope is the union of the boxes as today, so an inner part that fits adds nothing.
- **Inside its envelope.** Each face of the inner box lies within the outer's, within the tolerance. Otherwise a line in the boxes reads `outside  proa.main-hull.main-hull.spine: past proa.main-hull.main-hull.skin by 40 mm along its right`. That is a report, never a refusal, as an overlap is.
- **Clear of the others inside.** The overlap check today pairs every two boxes neither of which is under the other.
  - Exempt: the pair (inner, the outer it lies inside), and the pair (a box of an interface carried by the inner, that outer). B3 is why.
  - Not exempt: two inner parts, and an inner part against anything outside. So spine against sleeping pod is still checked, as is spine against ama.
  - Inside is not transitive in the first slice. A part inside the spine is exempt from the spine, not from the skin. It is still checked to lie inside the spine, and so, by the boxes, inside the skin.

### B3: a carried interface on an inner carrier

The side is placed as today: on the carrier's face, at the carrier line's `:at`. Here that face is the spine's back (y +150), inside the skin.
- **Its own `:envelope`.** Where the side has one, its box stands outward from the face and the part that comes lands on its far face, as measured above. The 39 footer's hull-side `beam-root` would then take `:envelope 1250 mm 1070 mm 250 mm`: the root's run across the hull, from the spine's back at y 150 to the skin's back at y 1220. The pod beam then lands just outside the skin, which is what the 20 footer's `:chosen` on the pod beam says ("the overhang beyond the hull's flare … its root runs on across the hull to the spine, inside the hull's box").
- **Overlap.** The side's box is exempt from overlap with the skin (B2). The engine checks that it ends within the skin's face; past it is an `outside` line.
- **Without an `:envelope`.** The pod beam lands on the spine's face and its overlap with the skin is reported. That is true of the boxes as written, and it tells the design what to say.

### B4: several off inside (the row "a part inside a part several off")

Counted as today: `:off n` copies spaced `:spaced` `:along` a side, standing evenly about where the landing puts them. The landing is an inside one, so each copy is checked to lie inside the outer, and the copies are checked clear of each other and of the other inner parts.
- `:off ?` stays an open question; the engine does not guess (Law 12). It may state the fact alongside: "at 914 mm apart, at most 13 lie inside `skin`'s 11900 mm".
- The ring frames land inside the skin: `connect proa.main-hull.ring-frame :to proa.main-hull.main-hull.skin :as frames-in-skin :inside :on bottom`. The domain's own words have the skin bonded to every frame, so this is a true joint. It is not "inside the spine": a frame goes round the spine. The existing `ring-frames` joint to the spine stays as the load path and places nothing.
- **Open question.** A ring frame's box contains its hole, so every frame overlaps the spine. Either report it (a fact of the boxes, Law 6, but 13 lines × 9 arrangements) or exempt two inner parts joined directly by a connection. I recommend reporting it once per pair, by name, with no lines per state. The ruler decides.

### B5: what the two designs would read

I made proxy copies in `/tmp`. The spine was landed face to face on the skin (`:on bottom`), which places it wrongly but gives the same placement graph as `:inside`. A second copy also gave the root's place on the spine (`:at 0 mm 0 mm` for `? ?`). Only which parts place is meaningful; the figures are not.

**39 footer, the spine landed inside.** Only the spine and `spine-in-hull` place (9 of 9 arrangements, from 0).
- The pod beam still is not placed, because the beam root's place on the spine is `:at ? ?` in the design. Its reason stays "where it sits on `…spine` is `?` (`:at`)".
- So the ama, the ama beam, the mast and the ama board stay out. The folded width still reads "met so far 2440 mm".

**39 footer, with the root's place on the spine also given.** These place in every arrangement where they are fitted:
- the pod beam and `beam-root` (9 of 9 each), and `beam-sockets` (7 of 7);
- the ama beam, the ama and `ama-root` (8 of 9 each; in `folding` they are not fitted, by the design);
- the ama board (5 of 9) and `ama-stow`.

The "no connection with a landing reaches it" lines go from 88 to 36. Still not placed:
- the mast (`mast-step` `:at ?`);
- the ring frames, the foil frames, the pods and the tubes (each has `?`s, and none lands inside the skin yet; B4);
- the foil wings and stanchions, and `fold` in `folding`.

**20 footer.** Nothing more places, even with both changes, because the spine's own envelope is `? ? ?`. The reasons move:
- `spine-in-hull`'s "where it lands is not said yet" goes;
- `beam-root` now reads "`…spine` has a `?` in its envelope";
- the pod beam's reason moves on to its `beam-sockets` `?` along z.

**So.** The inside landing removes the engine's gap. What remains is the designs' own `?`s: the root's place on the spine in both designs, and the 20 footer's spine size.

### B6: slices, tests, what could break, stop conditions

- **S1. The slot.** `:inside` on `connect` (`brief.dsl`: signature, gloss, example), read and checked. It is refused:
  - with `:from` or `:turned`;
  - on a click, which has no landing;
  - on a connection to an assembly or a capability, which is carried instead;
  - on a `:carried-by` line.

  Glosses, Appendices F and G regenerated (rule 20 (a)). Tests are refusals in a new `brief_inside.rs`.
- **S2. Boxes.** Place the inner box flush within, with the `outside` line and the overlap exemption. Tests: the spine at its figures, one past the skin, two inner parts overlapping, a part inside a part inside a part.
- **S3. Carried sides on an inner carrier** (B3): the side's box exempt from the outer, checked to end within its face. Tests: the beam root with and without an `:envelope`.
- **S4. Several off inside** (B4), and finding 4 below.
- **S5. Sheets.** Draw an inside box dashed, so it is not mistaken for an overlap.

What could break: the frozen briefs, the proa designs and the corpus are untouched until a design writes `:inside`. The risk is the overlap exemption reaching pairs it should not, which is what S2's tests are for.

Stop conditions:
- either frozen brief, either proa design, the lathe's brief or the proa domain changes by a byte, all of them read from copies;
- any corpus fact differs;
- an exemption is needed for a pair not named in B2;
- S1 needs a second new slot.

### Finding 4: a carried side asked for its own `:on`

Measured on a copy of the 39 footer, with `:on back :at 0 mm 645 mm` dropped from `main-hull.main-hull.beam-root`'s define:
- the match line changes to `open: where `proa.main-hull.main-hull.beam-root` sits on its part is not said`;
- an open question appears, `where it sits on its part is not said yet (`:on`)`;
- yet the carrier line says `:on back`.

A carried side should not be asked for its own `:on` where every carrier taken gives one. The carrier's `:on` and `:at` are where it sits (cad-core-071), so asking again invites a second answer that may disagree.
- It is asked only in an arrangement whose carrier says none.
- Where both are said and differ, the carrier's governs placement, and the match line names both, as a departure does.

This falls in S4, after S3, because S3 makes the carrier's face the side's place, and finding 4 is the same code path. It changes no frozen brief: neither of them has a carried side.

## Files

- `crates/cad-vocab/src/brief/domain.rs` (A1): `domain_delta` takes a domain asked alone. The direction is reversed. The body moves into a private `delta`, and there is a new private `earlier`.
- `crates/cad-vocab/examples/check_brief.rs` and `scripts/check-brief.sh` (A1): docs only.
- `crates/cad-vocab/tests/brief_domain.rs` (A1): two new tests and two changed assertions.
- `crates/cad-vocab/src/brief/boxes.rs` (A2): the interface line names a capability.
- `crates/cad-vocab/tests/brief_capabilities.rs` (A2): one new test.
- `receipts/inbox/cad-core-096.md`: this receipt.

There is no change to the public surface or the budgets: no new public function, and `domain_delta`'s signature is the same.

## Tests

- **A1, new:**
  - `a_domain_asked_alone_is_compared_with_another_version_of_itself`;
  - `through_a_design_its_domain_is_as_it_is_and_the_version_given_as_it_was`.

  Both were **red at HEAD**, with the source stashed and the tests run: 48 passed, 2 failed. Both are green after.
- **A1, changed with the ruling:**
  - `a_design_against_a_later_version_of_its_domain_is_answered_with_the_delta` (`brief_domain.rs`, the whole expected text: was and is swapped, gone and new swapped);
  - `a_design_that_left_a_part_out_has_none_here_where_it_goes` (its two `contains`).

  `the_deltas_closing_line_gives_the_path_from_the_designs_file` is unchanged and passes: v2 is later than v1, so the closing line stays.
- **A2, new:** `a_capabilitys_interface_placed_while_its_carrier_is_not_names_its_capability`. **Red at HEAD**: it printed "its part `boat.beam`". Green after.
- **Step gates:** `scripts/check-step.sh --paths …` for each commit, run under bash with the paths given one by one. A1: green, 143 s. A2: green, 134 s. A1's first run was red on fmt and was fixed before the commit.
- **Item gate:** `scripts/check-item.sh`, once. Green, **165 s**: check-all 118 s, conformance 30 s, coverage-appendix 9 s. 1,365 test results, 0 failed; 0 facts differing.

## Deviations (with reasons)

1. **The closing line is not always printed.** The delta's last line, "each is changed or said to stand; only then does the design name <version>", is now left out where the version given is the earlier one by its file's name (`_v<n>`).
   - With the new direction, the note's own case, the 39 footer on v2 against v1, would otherwise tell the design to name v1.
   - Where the given version is later, or either carries no version, the line is printed as before.
   - This was not in the prompt; I judged a misleading line to be exactly what the findings are against.
2. **A3 is not built.** Its own clause stopped it.
3. **The scope of A3's "stop".** I read A3's "stop" as stopping A3. A1 and A2 come before it and were already committed, and Part B is text only. I did write Part B. If the ruler meant the whole item to halt at A3, Part B can be set aside; nothing in the tree depends on it.

## Open questions

1. **A3.** May the frozen lathe brief's met-so-far lines change, to name what the measure lacks? Or should the verdict take another form that leaves them alone?
2. **A1, the upgrade case.** The ruled direction makes the original cad-core-080 case, a design on v1 asked against a newer v2, read v1 as "is" and v2 as "was", that is, backwards in time. An alternative is that the later version by file name is "is" either way. That gives the note's case as ruled and the upgrade case as before. I built the ruling as written.
3. **B1.** The slot `:inside`, and the four forms I set aside.
4. **B4.** Ring frames overlapping the spine: report them, or exempt two inner parts joined directly?
5. **The envelope's "not yet in" list** counts parts not fitted in that state. Is that a defect for a later item?

## Notes for a later session (AGENTS rule 18)

- `afloat` in `boxes.rs` holds the side's **label**, which for a capability's interface is the module's path, while `part_of`'s path is the carrier. Look a kind up by the label.
- The delta's direction lives in `domain_delta` alone. The MCP `against` goes through `answer::domain_delta_of`, which passes a design naming no domain, and so a domain, straight to it.
- `receipts/inbox/proa-domain-v2.md` changed in the tree during this session, not by me. Also untracked and not mine: `docs/eop/EOP-VS-PROA-001_v0.34.md`, `domains/proa_v3.cad`, `briefs/proa.cad.bak`. None was touched or committed.

## Cleanup

- Removed `/tmp/cc096`: the scratch project, the saved binaries and the reports.
- `target/` is kept: 436 GiB free, over the 200 GB line.
- No databases were touched. No worktrees were made.
