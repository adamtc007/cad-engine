# Receipt: cad-core-097 — a part placed inside another: `:inside` (build), S0 to S5

## ID

cad-core-097. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-096"; the design in `receipts/inbox/cad-core-096.md`, Part B and Finding 4; the owner's yes of 16:56 (4ca587a).

- Branch `main`. HEAD was 4ca587a at the start.
- Commits, one a slice, each made by path:

  | Commit | Slice |
  | --- | --- |
  | de58f28 | S0, a delta reads forward in time |
  | c1f6cb3 | S1, the slot |
  | c294040 | S2, the boxes |
  | b0aac8a | S3, carried sides on an inner carrier |
  | 9babc69 | S4, several off inside; Finding 4 |
  | edeeb06 | S5, the sheets |

  Then this receipt.
- `scripts/check-item.sh` **passed**: 155 s, 11 stages, 0 failed.
- **Not pushed.** The owner's commits lie unpushed under and between mine: 4ca587a, a3a5f12 and aafeb53 under S0, and ce549ac between S1 and S2 (origin/main is e85324e). The push is the ruler's, as the prompt says.
- No stop condition fired.

## Done

### Stop conditions, as checked

How I compared: `git show HEAD:` copies (by `git archive`) in a scratch project under `/tmp/cc097` with a `.git` marker, read by the `check_brief` built at the start and after each slice, and compared with `diff`, the timing line on stderr left out. The owner's a3a5f12 and aafeb53 (both proa briefs name V&S v0.34) landed during S0, so I made the copies twice: once from 4ca587a, compared after every slice, and once from HEAD after S5. Both comparisons give the same result.

- **Frozen briefs** (`crates/cad-vocab/tests/toolroom-lathe-brief.cad`, `examples/proa/proa-brief.cad`): byte for byte as before.
- **Both proa designs** (`briefs/proa.cad`, `briefs/proa-20.cad`), their `--chosen` list and their `--against domains/proa_v1.cad` deltas: byte for byte as before. So are their sheets, all nine of each, and the lathe's.
- **The lathe's brief** (`briefs/toolroom-lathe.cad`): byte for byte as before.
- **The proa domains**: `domains/proa_v1.cad` reads as before. `domains/proa_v2.cad` changes in **Finding 4's lines only**:
  ```
  62c62
  <               matched so far: 1 to 1, rigid, load crosses; open: `proa.ama.ama.ama-root` does not say what it offers; where `proa.beam.ama-root` sits on its part is not said
  ---
  >               matched so far: 1 to 1, rigid, load crosses; open: `proa.ama.ama.ama-root` does not say what it offers; the size of `proa.ama.ama.ama-root` is not said
  108,109d107
  <   `proa.beam.beam-root`: where it sits on its part is not said yet (`:on`)
  <   `proa.beam.ama-root`: where it sits on its part is not said yet (`:on`)
  ```
  Both of the domain's beam variations carry these two sides with an `:on`, so neither side is asked for its own. The match line then reads the footprint on the carriers' face and finds the next thing open, the ama root's size. I read the two dropped questions as Finding 4's lines: they are what the ruling's "is not asked" removes.
- **The delta, S0's lines:** only the backward case moves. `domains/proa_v1.cad --against domains/proa_v2.cad` now prints, after its heading, the same body as `proa_v2 --against proa_v1`: v2 is "is" and v1 "was". The heading still names what was asked. The receipt's two A1 cases (v2 against v1, alone and through the 39 footer) are unchanged.
- **Corpus facts:** 0 differ in check-item's conformance: t6 53, toolroom 49, proa 18.
- **Exemptions:** only the pairs B2 names. See Deviation 6 for the one B2 leaves open.
- **S1:** one new slot, `:inside`, and no new word.

### S0: a delta reads forward in time

The later version by its file's name (`_v<n>`) is "is" and the earlier "was", whichever is asked against which. Where neither name carries a version, the one asked is "is", as cad-core-096 had it.
- This needs the asked file's name even when a domain is asked alone, so `domain_delta` takes the path of the design or domain asked as its second argument (Deviation 1).
- `check_brief` passes it its `path`; the MCP `check … against` passes the path it resolved.
- The cad-core-080 upgrade case reads as it did before cad-core-096: a design on v1 asked against v2 gives v2 as "is". Its closing line ("only then does the design name …") is printed as before, because the version given is the later one.

### S1: the slot

- `(inside flag)` is on `connect`, with a comment and the gloss in `brief.dsl`; the example is unchanged. Appendices F and G are regenerated. G now lists `connect :inside: never used`, which is true until a design writes it.
- Read anywhere a landing is: on the line that makes the connection or on its position line, in every state or `:when` one. `:allows` may go with it. Printed `… rigid in every state, inside it, on its bottom at 0 mm 0 mm`, and on a position line `position in every state, inside it, on its bottom at 0 mm ?`.
- Refused, each with its own message:
  - with `:from`;
  - with `:turned`;
  - without `:on` (Deviation 2);
  - with `:released`, by the existing "a released connection holds nothing" refusal;
  - on a click;
  - on a connection whose end is an assembly or a module, on its making line or on a line on its path;
  - on a `:carried-by` line.

### S2: the boxes (B2)

- **Where the inner box goes.** It lies flush on the outer's `:on` face from within, along that face by `:at`, with its own like face on that face. A connection's own `:envelope` stands it further in, and its own box is drawn within.
- **The `outside` line.** Where the inner box is not wholly inside the outer, one line names each face of the outer it crosses: `outside  boat.hull.spine: past boat.hull.skin by 40 mm along its right`, or `… by 40 mm along its left and 10 mm along its top`. It is a report, never a refusal, and the envelope takes the box in.
- **Overlap.** The pair (inner, the outer it lies inside) is exempt, for each copy. Two inner parts are checked against each other, and so is an inner part against anything outside.
- **Not transitive.** A part inside the spine is exempt from the spine, not from the skin.

### S3: carried sides on an inner carrier (B3)

The side stands on the carrier's face, as before; for an inner carrier that face lies inside. Where the side has its own box:
- the box is exempt from the part its carrier lies inside;
- it is checked to end within that part (`outside  boat.hull.root: past boat.hull.skin by 30 mm along its back`).

Without a box of its own, the part that comes lands on the carrier's face, and its overlap with the outer part is reported.

### S4: several off inside (B4), and Finding 4

- **Several off.** Each copy is landed inside, checked to lie within (an `outside` line for each copy that does not) and exempt from the outer. The copies are checked clear of each other, as before (`clear … between copies`).
- **Ruling 4.** Where two parts are both landed inside and joined directly by a connection holding there, and their boxes overlap, the overlap is not a line in any state's boxes. It is said once for each pair, by path, after all the boxes:
  ```
  inside one another, overlapping where joined, once for each pair
    overlap           boat.hull.spine and boat.hull.frame: both inside, joined directly by boat.ring-frames
  ```
- **Finding 4, as ruled.**
  - A carried side is not asked for its own `:on`, in the open questions or in the match line, where every carrier of the clicks made to it gives one. A carrier gives one by its line in every state, or by each of its state lines.
  - Where the side says a face and a carrier says another, the carrier's places it (as before) and the match line names both, after what is open: `` `boat.hull.root` says it sits on its part's top, and `boat.hull.spine` carries it on its back, which governs``.
  - Where a carrier gives no face, the side is asked, as before.

### S5: the sheets

A box landed inside another, or the box of an interface an inner part carries, is drawn dashed and marked `data-inside=""` in each view. The joined-pair overlaps no longer have a note on the sheet, because they are not in the arrangement's overlaps.

### The two proa designs with the spine landed `:inside` and the beam root's place given

The build is edeeb06 (S5), with `check_brief` built from it. The copies are of HEAD's designs (v0.34), in `/tmp/cc097`, since removed. Two changes were made to each copy, and nothing else:
- `connect …spine :to …skin :as spine-in-hull :inside :on bottom :at 0 mm 0 mm`;
- the spine's carrier line for `beam-root` given `:at 0 mm 0 mm` for `:at ? ?`, as cad-core-096's B5 did.

The figures are only as true as that `0 0`. Which parts place is the meaningful part.

**39 footer, spine landed `:inside` only.** Only the spine and `spine-in-hull` place, 9 of 9 arrangements. "No connection with a landing reaches it" stays at 88 lines. The folded width reads `met so far … :when folded: 2440 mm`, as before.

**39 footer, with the root's place on the spine given.** Places that did not, by arrangement:

| Box | Arrangements placed |
| --- | --- |
| `proa.main-hull.main-hull.spine` | 9 of 9 |
| `proa.beam.folding.pod-beam` | 9 of 9 |
| `proa.beam.folding.ama-beam` | 8 of 9 |
| `proa.ama.ama` | 8 of 9 |
| `proa.lateral-plane.ama-board` | 5 of 9 |
| `proa.ama-stow` (the connection's box) | 1 of 9 |

Connections now placing: `spine-in-hull` 9, `beam-root` 9, `ama-root` 7, `beam-sockets` 7, `ama-board-cassette` 5, `fold` 1, `ama-stow` 1. "No connection with a landing reaches it" goes from 88 lines to 36.

- **Still not placed:** the mast (`mast-step` `:at ?`), the ring frames (`:off ?`), the foil frames and wings (`?` in their envelopes), the stanchions and foil sockets (`:spacing ?`), and the sleeping pods and stowage tubes. None of these lands inside the skin yet.
- **New in the boxes:** `overlap proa.main-hull.main-hull.skin and proa.beam.folding.pod-beam` in all 9 arrangements, plus in `folded` the ama beam and `ama-stow` against the skin. The hull's `beam-root` has no `:envelope` in the design, so the pod beam lands on the spine's back, inside the skin. This is B3's "without an `:envelope`" case, said as the boxes have it.
- **The folded-width verdict:** `met so far        limit proa.external-envelope.width :at-most 3960 mm :when folded: 2890 mm`. It was 2440 mm. The pod beam, the ama beam, the ama and `ama-stow` are now in it.
- **A third copy**, which goes beyond the prompt and is shown only as a measure: also give the hull's `beam-root` B3's `:envelope 1250 mm 1070 mm 250 mm`. Then the pod beam lands just outside the skin (y 2440..3960), no overlap is left in any arrangement, and the folded width reads `met so far … : 3960 mm`, exactly at its limit, with parts still not in.

**20 footer.** Nothing more places in either copy, because the spine's envelope is `? ? ?`. The reasons move, 9 of 9 each:
- `spine-in-hull`: "where it lands is not said yet" → "`…spine` has a `?` in its envelope", and its open question goes;
- `beam-root` (with the `:at` given): "where it sits on `…spine` is `?` (`:at`)" → "`…spine` has a `?` in its envelope";
- the pod beam's reason moves on to `beam-sockets`: "where it sits on its part's back is `?` along z".

Its folded width reads 500 mm, met so far, as before.

## Files

- `crates/cad-vocab/src/brief/domain.rs`: S0. `domain_delta` takes the asked path; `forward` is new and private.
- `crates/cad-vocab/examples/check_brief.rs`, `scripts/check-brief.sh`: S0, the path passed in and the docs.
- `crates/cad-mcp/src/answer.rs`, `crates/cad-mcp/src/server.rs`: S0, the path passed in.
- `public-api/cad-vocab.txt`: S0, `domain_delta`'s signature. The count is unchanged (121) and `budgets.txt` is untouched.
- `crates/cad-vocab/src/pack/brief.dsl`: S1, the slot, its comment and its gloss.
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: S1, Appendices F and G regenerated by their scripts.
- `crates/cad-vocab/src/brief.rs`:
  - S1: `Draft::inside`, `Landing::inside`, `inside_refusal`;
  - S2: `Connection::inside_in`;
  - S4: `Carrier::face`, `Concept::carrying` and `carried_face`, the question rule, and the once-for-each-pair section.
- `crates/cad-vocab/src/brief/boxes.rs`:
  - S2: `inward`, `past`, the `outside` line, the exemption;
  - S3: carried sides;
  - S4: `joined`;
  - S5: `is_inside`.
- `crates/cad-vocab/src/brief/sides.rs`: S4, Finding 4's match line.
- `crates/cad-vocab/src/brief/sheet.rs`: S5, the dashed box.
- Tests: `crates/cad-vocab/tests/brief_inside.rs` (new), `brief_domain.rs`, `brief_capabilities.rs`.
- `receipts/inbox/cad-core-097.md`: this receipt.

## Tests

Each slice's tests were written first and run red before the code.

| Slice | Red before the code | Tests |
| --- | --- | --- |
| S0 | 4 of 52 | `brief_domain.rs`: two new, `a_domain_asked_against_a_later_version_reads_forward_in_time` and `through_a_design_the_later_version_is_as_it_is_whichever_is_asked`; two restored to their pre-096 text under the ruled direction, `a_design_against_a_later_version_of_its_domain_is_answered_with_the_delta` and `a_design_that_left_a_part_out_has_none_here_where_it_goes`. Every call takes the new argument. |
| S1 | 6 of 6 | `brief_inside.rs`: the reading, the position line, a slide inside, and the refusals in three tests. |
| S2 | 4 of 6 | `brief_inside.rs`: the spine at its figures; flush on another face; one past the skin (one face, two faces); two inner parts overlapping; three deep, not transitive; outside not exempt. The two passing at red are guards that hold either way. |
| S3 | 2 of 3 | `brief_capabilities.rs`: the root carried by the spine with a box; past the skin; without a box, the overlap said. |
| S4 | B4: 1 of 4; Finding 4: 2 of 3 | `brief_inside.rs`: frames several off inside; each copy checked; joined pair once; not joined, each state. `brief_capabilities.rs`: not asked where every carrier gives a face; asked where one does not; both said and differing. |
| S5 | 1 of 1 | `brief_inside.rs`: dashed and marked, in three views. |

- **Step gates:** `scripts/check-step.sh --paths …` under bash, paths one by one, for each commit, all green: S0 131 s, S1 131 s, S2 144 s, S3 142 s, S4 134 s, S5 132 s. The first runs of S2 and S3 were red on clippy (`type_complexity`, `shadow_unrelated`), fixed before the commit. S1's run included the ratchet (green).
- **Item gate:** `scripts/check-item.sh`, once. Green, **155 s**: check-all 112 s, conformance 27 s, coverage-appendix 8 s. 1,390 test results passed, 0 failed; 0 facts differ.

## Deviations (with reasons)

1. **`domain_delta`'s signature changed (S0).** A domain asked alone came with no file name, and "the later by its file's name" needs one. The path of the design or domain asked is now its second argument. The public-api baseline changes by that line in S0's commit, with the count unchanged.
2. **`:inside` without `:on` is refused (S1).** B6 lists four refusals, and this one is not among them. B1 says the face named by `:on` is the one it lies flush on, so with no face there is no inside landing to read. The alternative was to carry it as a landing with no face, which says nothing.
3. **B4's tests are in `brief_inside.rs`.** The prompt put S4 in `brief_capabilities.rs`. Finding 4's tests are there; several off inside has nothing of capabilities in it.
4. **The form of ruling 4's line is mine.** It is a section after all the boxes, once for each pair by path, naming the joining connection. The ruling gave what, not where.
5. **Finding 4's "names both" is a trailing clause of the match line, not a "do not match".** The carrier's face governs, so the sides are judged on it and the verdict stands. The disagreement is named after what is open.
6. **B3's exemption is taken literally: interfaces carried (`:carried-by`) by the inner part.** A part's own interface defined on an inner part is not exempt from the outer, and its overlap is reported. B2 names "an interface carried by the inner", and in this lexicon "carried" is the `:carried-by` term. See Open question 1.
7. **Not built:** B4's optional fact for `:off ?` ("at most 13 lie inside"). B4 says the engine "may state" it, and the ruling did not take it up. The `outside` lines and ruling 4's pairs are not drawn as notes on the sheets; S5 asks only for the dashed box.

## Open questions

1. A part's own interface on an inner part (Deviation 6): should it be exempt from the outer, as a carried one is? No design writes the case today.
2. A connection's own `:envelope` on an inside landing stands the inner part further in, and its box is drawn within the outer. That box is not exempt from the outer, so it would be reported as an overlap. B2 does not name it, and no design writes it. Should it be exempt?
3. The 39 footer's hull `beam-root` has no `:envelope`. With the root's place given, the pod beam lands on the spine and overlaps the skin in every arrangement. With B3's `:envelope 1250 mm 1070 mm 250 mm` the folded width reads 3960 mm, at its limit. That is the design's to say, not the engine's.

## Notes for a later session (AGENTS rule 18)

- **The landing.** `Landing::inside` is part of the landing, so anything that reads `landing_in(when)` sees it. Inside, `sides()` gives `(on, on)`. The inward offset is `inward` in `boxes.rs`, beside `offset`.
- **The exemption and the joined pairs** are built from the connection's edges in one loop before the overlap pairs, in `within` (labels) and `inners` (paths). Ruling 4's pairs are kept by base path in `Arrangement::joined`, and the report prints them once after the boxes.
- **Finding 4.** `Concept::carried_face(side)` gives a face only where at least one carrier exists and every carrier gives one. `sides::matched` and the open questions read it; the boxes already read the carrier's face first.
- **`domain_delta(design, design_path, named, against, against_path)`.** `forward` picks is/was by `earlier` on file names.
- **The owner's commits.** a3a5f12, aafeb53 and ce549ac landed during this session, by the owner, and none was touched. The untracked `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.

## Cleanup

- Removed `/tmp/cc097` (48 MB): the scratch project, the saved binaries, the reports and the copies.
- `target/` is kept: 436 GiB free, over the 200 GB line.
- No databases were touched, and no worktrees were made.
