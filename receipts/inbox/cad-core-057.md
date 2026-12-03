# cad-core-057 — ENTRY: the brief's tree mapped onto a drawn design

## ID
cad-core-057 · branch main · HEAD abe7941 · nothing committed but this receipt · not pushed. Parent: dispatch EOP-DISPATCH-CAD-T8_v0.1, "Owner's statement (2026-12-03): the vocabulary carries intent from the V&S to the drafted part" (the scoreboard's fourth link, brief -> drawn design); "Owner's ruling (2026-12-03): the connection is public, the rest of the assembly is private"; "Rulings on cad-core-056-R2" (next: this link, entry first).

Measured and proposed; nothing built. No stop condition met. No kernel run was needed: the drawn platform's boxes are read from the recorded facts (`conformance/1.1.4.proa.facts`), and the checks were made through `cad-mcp`'s `check` tool, which runs no kernel. The brief word was found from its `:op` in one step (`lexicon.rs:251` -> `check.rs:3468` -> `pack/brief.rs:1844`, `brief` and `resolve_brief`; verdicts in `cad-engine/src/build.rs` about 230-335).

## Done
1. The four findings, each with its evidence, and the table of drawn instances against the brief's paths (below).
2. A proposal: one brief-pack word, `realise <path> :by <instances or mates>`, written in the drawn design. Two other options are costed against it.
3. Scratch in /tmp only. It has been removed.

## Findings

### 1. What a drawn design knows of a brief today
- `brief "<file>"` (`pack/brief.rs:1844-1907`) reads one file beside the design (a second one is refused, and so is one inside a definition). The file must be a relative `.cad` path. Its hash goes with the design's libraries, and its statements are parsed into drafts. It also computes `self.concept = concept(&drafts)` (line 1906), so a drawn design that brings in a conceptual brief carries the brief's whole concept report.
- `resolve_brief` (lines 1916-1986) throws away everything conceptual. Its comment at 1923-1926 says so: "the tree, its connections and choices are the concept's; a verdict is a limit's or a measure's (T8.8: mapping the tree onto a drawn design is a later slice)". Statements whose verb is `connect`, `prefer` or `choose` are skipped, as is any `define` of the product or of a node. Only `limit` and the measure `define :from :to` are kept.
- Each side named in a measure is resolved against the design's **part names** (`side_of`, 1993-2063): the part must have one instance, and the side must be an interface it exposes. A placeholder's side is "not yet testable … no place until T8.8", even though the build's facts hold a box for every placeholder instance.
- On a build (`build.rs` about 230-335) each limit is judged in each state. The state is found by matching `:when` to the variant name. The figure is the fold of every instance's bounding box along one axis. A limit not met makes the status `breached`.
- Tried in /tmp: the drawn platform with `briefs/proa.cad` brought in.
  - The check refuses one line: the brief's line 110, "`main-hull.front`: `main-hull` is no part of this design". With that one path renamed to the design's parts, the design checks, and the report under `brief` is the conceptual report from the brief alone: modules, tree, connections, `outline`, and boxes for each alternative. It is not related to a single drawn instance, and nothing is checked against the drawing.
  - Asked `rests_on` of that drawn design, `cad-mcp` refuses: "is no brief: rests_on and chosen are asked of a brief". The cause is that `server.rs:396-402` checks with `check_source`, which does not read the files beside the design, so it has no concept.
  - A brief outside the design's directory is not read either. `brief "../../briefs/c.cad"` gives "it was not read: a brief is read beside the file that names it".
- **In sum:** a drawn design sees the brief's limits and measures, and only through its own part names. It sees nothing of modules, boxes, named connections, alternatives or sources. It carries the concept as a report beside the drawing, unconnected to it.

### 2. The two proa briefs
| | `examples/proa/proa-brief.cad` (10 lines, brought in) | `briefs/proa.cad` (111 lines, conceptual) |
|---|---|---|
| product | `define proa :kind product`, with no V&S | the same, with `:vision-and-scope` |
| states | none (`:when` names the drawn variants) | sailing, folding, folded |
| modules, tree, envelopes, `:off` | none | 4 modules; main-hull, its pods, ama; main-beam with 2 alternatives |
| connections, landings, `:carried-by` | none | 7 named connections |
| prefer / choose | none | `prefer … twin-jointed` |
| sources | none (`\` comments only) | `:rests-on` / `:chosen` on all 41 statements |
| limits | length ≤ 8000; width ≤ 2550 folded | the same two |
| measure | `sailing-beam :from hull-body.lee-side :to ama.outer-side`, named by **the design's** parts and interfaces, so it is proa jargon a brief should not name (owner's ruling on names, 2) | `sailing-span :from main-hull.front :to ama.back`, named by **the brief's** paths and box faces |

What `proa-brief.cad` holds that the conceptual brief does not: only the measure's link to the drawing, which is the very link this item is about. **Can one file serve both?** Mechanically, today, nearly: one measure line has to name the design's parts, and the rest is ignored by the build. With the proposal below, yes: the measure `:from main-hull.front` resolves through what realises `main-hull`, and `proa-brief.cad` is retired. Where that one file lives is OQ3.

### 3. The drawn platform against `briefs/proa.cad`
All 40 drawn instances answer to a path, the fittings as feet of a connection (owner's ruling of 2026-12-02: "a connection is a part with a foot in both camps"). Sizes are drawn vs brief, x × y × z, from `platform-sizes.cad` / `fold-sizes.cad` and the brief's `:envelope`.

| Brief path | Kind | Drawn (instances; mates) | Size, drawn vs brief |
|---|---|---|---|
| `proa` | product | `platform.cad` | — |
| `proa.sailing` / `.folding` / `.folded` | state | variants `sailing` / `folding` / `folded`, matched by name | — |
| `proa.hulls`, `proa.beams` | module | none: the design has no grouping | — |
| `proa.hulls.main-hull` | part | `hull-body` (tbd): `hull-1` | 8000×**900**×1500 vs 8000×1100×1500 |
| `proa.hulls.main-hull.lee-pod` | part | `lee-pod` (tbd): `lee-pod-1` | **4500**×800×600 vs 2400×800×600 |
| `proa.hulls.main-hull.seat-pod` | part | `ama-pod` (tbd; **renamed**): `ama-pod-1` | **4500×600**×50 vs 4000×400×50 |
| `proa.hulls.ama` | part | `ama` (tbd): `ama-1` | 5850×550×600 vs 6000×550×1000 (fits) |
| `proa.beams.main-beam` | assembly | none as a thing: beams a and b by name suffix | — |
| `…main-beam.twin-jointed` | alternative | drawn, implicitly | — |
| `…twin-jointed.inner-half` (2 off) | part | `inboard-half` (tbd): `inboard-half-a`, `-b` | 160×1740×**200** vs 160×1740×160 |
| `…twin-jointed.outer-half` (2 off) | part | `outboard-half` (tbd): `outboard-half-a`, `-b` | 160×1740×**400** vs 160×1740×160 |
| `proa.lee-pod-joint` | connection | mate `lee-pod-on-hull` | — |
| `proa.seat-pod-joint` | connection | mate `ama-pod-on-hull` | — |
| `proa.hull-side-sockets` (×2) | connection | `inboard-seat-a/b`, `inboard-liner-a/b`, `inboard-plug-a/b`, `inboard-bolt-a/b`; feet `inboard-seat-*-on-pod`/`-bolted` (on `ama-pod-1`) and `inboard-half-*-on-plug`/`-bolted` (on the half) | the socket's stack (mouth 750, beam underside 785 above the water) is not in the brief |
| `proa.ama-side-sockets` (×2) | connection | `outboard-seat-a/b`, `outboard-liner-*`, `outboard-plug-*`, `outboard-bolt-*`; feet on `ama-1` and on the outboard halves | the same |
| `proa.fold-joints` (×2) | connection (private) | `inboard-knuckle-a/b`, `outboard-knuckle-a/b`, `hinge-pin-a/b`, `lock-pin-a/b`; feet `*-half-*-on-end`/`-under`/`-sided` | — |
| `proa.ama-clamp` | connection, folded | `pad-a`, `pad-b`; feet `pad-*-under-pod`, and folded `ama-on-pad-a/b` | — |
| `proa.diagonal-stays` | connection, released folding/folded | `stay-1`, `stay-2`, `inboard-lug-a/b`, `outboard-lug-a/b`; mates only lug to stay | the lugs are grounded by hand and **mated to neither** seat-pod nor ama |
| `…main-beam.one-piece`, `….one-piece.beam` | alternative, part | **nothing drawn** | — |
| `proa.rig`, `proa.boards` | module | **nothing drawn**, and nothing is in them | — |
| limits (length, width folded) | limit | judged today by the build | met |
| `proa.sailing-span` | measure | via `hull-1` and `ama-1`, once mapped | — |

- **Drawn but answering to no path:** none, once the connections own their fittings (8 parts + 8 + 8 + 8 + 2 pads + 6 stays and lugs = 40).
- **Brief paths with nothing drawn:** the one-piece alternative and its beam; the rig and boards modules; the modules and main-beam as things.

Where each drawn box stands against its brief box in **sailing**, twin-jointed. Drawn boxes come from the facts; the frame is aligned at the hull's stern, lee side and bottom (drawn = brief − (4000, 450, 500)):

| Instance | Outside its box by |
|---|---|
| `hull-1` | none |
| `lee-pod-1` | x 1050 (each end), z 200 |
| `ama-pod-1` | x 250, y 200 |
| `ama-1` | y 64 |
| `inboard-half-a`, `-b` | y 30, z 175 |
| `outboard-half-a`, `-b` | y 74, z 175 |

Under the same mapping, the sailing span (hull front to ama back) reads 4974 mm, not met by 26: the figure cad-core-041 found by hand.

### 4. What a drawn part could be checked against, and what the engine already has
- **Size against the box's envelope.** There are two sources:
  - Check time, no kernel: a placeholder's `:envelope`.
  - Build time: every instance's bounding box per state (`build.rs:305-318` uses `i.bbox`; recorded as `platform instance.<name> … bbox`).
  The brief's boxes per state and alternative come from `boxes` in the brief's check (plain arithmetic, about 1 ms). Both halves exist; nothing joins them.
- **Place against the box's place.** The same two sets of boxes, plus one thing missing: the relation between the brief's frame and the drawing's. Both use x along, y toward the ama, z up, but the origins differ (the brief's stern, lee side and hull bottom; the drawing's mid-hull, centre line and water). The frames are stated only in `\` comments; nothing reads them.
- **A drawn mate against a named connection.** The check has the mate graph (named mates, interface offers from the part files, the DoF ledger) without a kernel. A connection's realisers can be checked, at check time:
  - each foot lands on a realiser of the part the connection names on that side, or of the part it is `:carried-by`;
  - the connection crosses to nothing else. This is the public/private rule made checkable.
  Movement (`:allows turn :about z :when folding`, rigid sailing) can be read against the per-state DoF facts (`InstanceDofFacts.freedoms`). In sailing the drawn plug keeps "about z" (the stays hold it, `socket.cad:8`), so a movement check would report the brief's "rigid" as not met. I would keep movement out of the first slice (OQ5).
- **Can an interface a part declares answer to a connection's name?** No. An interface is one side (`deck-a`, `bolts-a`), and a connection has two feet. One foot of a connection is a **mate** (two interfaces), and a whole connection is either one mate (`lee-pod-on-hull`) or a set of instances and their crossing mates (a socket). The connection's name therefore answers to mates or instances, never to one `expose`.

## Proposal

### Option A (I would take it): `realise`, one brief-pack word written in the drawn design
```
brief "proa-brief.cad"                    \ the conceptual brief itself, one file
realise proa.hulls.main-hull :by hull-1
realise proa.hulls.main-hull.lee-pod :by lee-pod-1
realise proa.hulls.main-hull.seat-pod :by ama-pod-1
realise proa.hulls.ama :by ama-1
realise proa.beams.main-beam.twin-jointed.inner-half :by inboard-half-a inboard-half-b
realise proa.beams.main-beam.twin-jointed.outer-half :by outboard-half-a outboard-half-b
realise proa.lee-pod-joint :by lee-pod-on-hull
realise proa.seat-pod-joint :by ama-pod-on-hull
realise proa.hull-side-sockets :copy 1 :by inboard-seat-a inboard-liner-a inboard-plug-a inboard-bolt-a
realise proa.hull-side-sockets :copy 2 :by inboard-seat-b inboard-liner-b inboard-plug-b inboard-bolt-b
…ama-side-sockets ×2, fold-joints ×2, ama-clamp, diagonal-stays (18 lines in all)
```
- **The form.** Verb, subject (a brief path), and named values. `:by` takes instances, or mates for a connection made by one mate. A part `:off n` takes its n instances in copy order. Law 10: the order is said, never matched by nearest.
- **Checked at check time, with no kernel. Refused with a C-code** when:
  - the path is no path of the brief;
  - a name is no instance or mate of the design;
  - an instance realises two paths;
  - the count is not the part's `:off`;
  - one design draws two alternatives of one assembly;
  - a connection's feet do not land on the realisers of what it joins, or it crosses into a third.
- **Judged on every build, in each state the brief and the design share.** Each realised instance must stand **inside its box at its place**: one test covers size and place. The verdict is met, not met with the figure and by how much, or not yet testable with the reason (a `?` in the envelope, a landing not said, a state not drawn).
  - A failure reads like a limit's: `realise proa.hulls.main-hull.lee-pod :by lee-pod-1 @ sailing  not met: outside its box by 1050 mm along x and 200 mm up z (drawn x 1750..6250 z 1100..1700; box x 2800..5200 z 900..1500)`.
  - As for a limit, not met is `breached`, not `failed`.
  - The frame comes from the brief's root part: the instance realising `main-hull` sets the translation, and the report prints it (OQ2).
- **The measure.** `define proa.sailing-span :from main-hull.front :to ama.back` resolves through `realise` to the faces of `hull-1`'s and `ama-1`'s boxes, so it becomes testable from facts. That retires the "placeholder has no place until T8.8" reason.
- **How an alternative is told.** The alternative is the one the realised paths lie under: the report says "draws proa.beams.main-beam.twin-jointed; one-piece not drawn". Two alternatives of one assembly in one design are refused. If the brief later `choose`s one-piece, the verdict reads "draws twin-jointed, set aside (chosen one-piece: <because>)", not met. `prefer` alone is no fault.
- **Report lines that are not faults (Law 12):**
  - a path with nothing realising it is listed "not drawn";
  - a drawn instance answering to no path is listed "answers to no path".
- **What `--rests-on 4.2` would then list of the drawn design** (asked of the design; `cad-mcp` reads it with `check_design`, which reads the files beside it):
  - the brief's list as today;
  - then "drawn": each `realise` line whose path is listed, or lies under a listed node, with its instances;
  - the part files they are made from (`seat.cad`, `liner.cad`, `plug.cad`, `draw-bolt.cad`, `knuckle-hull.cad`, `knuckle-ama.cad`, `hinge-pin.cad`, `lock-pin.cad`, `saddle-pad.cad`, `stay.cad`, `stay-lug.cad`, and the halves under twin-jointed);
  - the designs to rebuild and prove: `platform`, and every corpus design that brings those part files in (`socket.cad`, `fold-joint.cad`).
  That is the owner's "impact assessed … and tested / proven" made a list.
- **Costs:**
  - **Words:** +1, `realise`, in the brief pack (6 -> 7), with one optional slot (`:copy`). It is the second brief-pack word a design may take, after `brief`. It lowers nothing, so the kernel cache's salt is unchanged. Appendix F and G are regenerated.
  - **Files:**
    - `crates/cad-vocab/src/pack/brief.dsl`, `pack/brief.rs` (parse, resolve against the board, the crossing test), `check.rs` (let `Op::Realise` through in a design), `lexicon.rs`;
    - `crates/cad-engine/src/build.rs` (box verdicts, frame, the measure through `realise`);
    - `crates/cad-mcp/src/server.rs` and `answer.rs` (`rests_on` of a design);
    - public-api baselines if `Report` gains an accessor;
    - fixtures in the brief tests; `crates/cad-engine/tests/proa_platform.rs`;
    - `examples/proa/platform.cad` (+18 lines; its `brief` line) and `examples/proa/proa-brief.cad` (becomes the conceptual brief).
  - **Facts: yes.** `conformance/1.1.4.proa.facts`, the platform's rows only: the `brief.*` rows change text (the conceptual brief's statements, the measure renamed) and `realise` rows are added per state. Both kernels' records are re-recorded for the platform. That needs a kernel run in the build item.
  - **Status:** on its first build the platform goes `breached`. The boxes above are out by 30-1050 mm, and the sailing span is short by 26. That is the link working, and it is OQ1.

### Option B: `:realises <path>` on `instance` and on `mate`
- No new word, but two signature changes in the assembly pack (Appendix F and G stale), and brief paths threaded through the assembly vocabulary.
- It must be per instance, not per part: `taper-seat` is used by both socket connections, so a part-level tag cannot tell them apart. That means about 40 lines edited in `platform.cad`, the mapping is scattered, and a connection's copies are grouped only implicitly by shared tag.
- The same checks and the same facts cost as A. It serves the intent as well but reads worse, and it blurs the line that keeps brief statements out of the drawing's words.

### Option C: the brief names its drawing (`:drawn-by "platform.cad" hull-1`)
- It inverts the owner's statement ("a drawn part says which box it realises"). A brief served by several designs (the lathe's six configurations) grows a line per design, and every rename in a drawing edits the brief.
- Rejected.

**I would take A:** one word, one line per path, in one block that can be read at a glance. It keeps the brief free of the drawing, and it gives `--rests-on` a drawn list without touching any existing word.

## Files
- `receipts/inbox/cad-core-057.md` (this receipt). No source, example, brief or facts file was changed.

## Tests
- No gate was run, as the prompt said: nothing was changed.
- Commands used, none of which ran a kernel:
  - `scripts/check-brief.sh briefs/proa.cad --rests-on 4.1` (1.21 ms);
  - `cad-mcp` (`target/test-release`) `check` on scratch copies in /tmp of `platform.cad`, the whole text and a sailing-only cut, with `proa-brief.cad`, with `briefs/proa.cad`, with `briefs/proa.cad` at `../../`, and asked `rests_on 4.2`;
  - a read of `conformance/1.1.4.proa.facts` for the platform's instance boxes and brief rows.
- The whole-text check of `platform.cad` is refused for C0092, C0019, C0069 and C0071 with either brief. Those errors are the same with and without the conceptual brief: they come from reading three variants as one text, which the build never does. That is why the sailing-only cut was used.

## Deviations (with reasons)
1. I read `examples/proa/platform-sizes.cad`, `fold-sizes.cad` (one grep), two other dispatch rulings (2026-12-02: "named connection is the interface"; "a connection is a part with a foot in both camps"), `docs/eop/EOP-RECEIPT-CONTRACT.md`, `cad-engine/src/build.rs` (the verdicts), `cad-mcp/src/server.rs` (`check`, `resolve`) and the platform's rows of the proa facts file.
   - Reason: finding 3's sizes need the named values; finding 4 turns on the second ruling; the brief's verdicts are carried out in `build.rs`; and the facts give the drawn boxes without a kernel run. Each read stopped at what the finding needed.
2. The sailing boxes are those recorded in the facts. The folding and folded boxes would need the per-variant outcome, which the facts file does not split by instance. That is a kernel run, and I did not make it. What it would have told: the same comparison for the other two states, with the ama clamp's and the fold's boxes against the brief's turned boxes.

## Open questions
1. **Brief or drawing.** With A wired, the platform is `breached`: lee pod 2100 longer than its box, seat pod 500 longer and 200 wider, hull 200 narrower, halves 40 and 240 deeper, socket stack 135 not in the brief, span 26 short. Should the slice land with the platform breached (a breach is a report), or does one side move first, and which?
2. **Frame.** Should the translation be taken from the instance realising the brief's root part (as proposed), or stated with `:at` on that `realise` line? Rotation is assumed the same either way.
3. **One file, where.** `brief` reads only beside the design (`../../briefs/` is not read). Should `briefs/proa.cad` move to `examples/proa/proa-brief.cad`, entering the proa corpus's inputs, or should `brief` learn to read a path upward?
4. **Copies.** For a connection or part `:off n`: `:copy n` (proposed), or the report's own `[n]` written in the path?
5. **Movement.** Keep `:allows` and rigid out of the first slice? The drawn socket leaves a turn about z in sailing, which the brief calls rigid, so including it reds the platform on a point the stays settle.
6. **Inheritance for `--rests-on`.** Does a drawn instance rest on what its path's ancestors rest on (the alternative, the assembly), or only on its own line? Today's brief list counts each statement's own line.
7. **The socket's height.** It is the owner's "a connection may carry an envelope" follow-up (2026-12-02). Without it, every beam box is out in z by the socket stack. Does that slice come before this one?

## R/T
Open questions raised 7 · halt no · A.12 bumps 0 · Appendix B checks added 0.

## Notes for a later session (AGENTS rule 18)
- `resolve_brief` skips everything but `limit` and the measure `define` (`pack/brief.rs:1921-1926`). The concept is still computed for a drawn design (line 1906), and `cad-mcp` then answers the concept report under `brief`.
- `cad-mcp check` with `rests_on` uses `check_source`, which does not read the brief beside the design, so a drawn design is "no brief". It needs `check_design` with the base directory.
- The facts' `instance.<name> … bbox` rows for `platform` are the sailing state's (`ama-1` y 3974 = `ama-sailing-y`).
- The platform's frame is mid-hull, centre line, water; the conceptual brief's is stern, lee side, hull bottom. The offset is (4000, 450, 500) at the hull's lee side, given that the hull is 900 wide drawn and 1100 in the brief.

## Cleanup
- /tmp/cad057 and /tmp/cad057s, the scratch copies and the MCP driver, were removed: well under 1 MB.
- Nothing was built and no test was run, so `target/` is untouched. No database was used.
