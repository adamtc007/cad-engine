## ID

cad-core-007 · branch `main` · HEAD `357a143` (and this receipt's commit) · pushed: no · signed: no · tagged: no.

- **Parent:** EOP-DISPATCH-CAD-T4, the **T4 exit** row and its tollgate. It answers:
  - the rulings on cad-core-006 (2026-10-24): OQ1, OQ3, OQ4, OQ5, OQ6, OQ7, OQ9 (OQ2 needed nothing; OQ8 the owner's, done);
  - the rulings on cad-core-005 (2026-10-24): 1, 3, 4, 7 and OQ2 (`pressed`);
  - cad-core-001 rulings 1, 2, 5; cad-core-003 rulings 2, 4, 5; cad-core-004 rulings 4, 5;
  - rule 14 clusters (2026-10-23).
- **Commits:** one per step on `f7172ed`, each `&&`-gated on `scripts/check-step.sh`. None amended.

  | Step | Commit | What |
  | --- | --- | --- |
  | 1 | `afc593a` | release blockers: pins compiled in, `cad-mcp demo`, Projected distance-x/y, the `dist` profile, the probe's version |
  | 2 | `ee3c5f0` | `:centres [point2…]`, `pressed`, the loop mate verified, `walls-of` by history, edge-on circles in general views |
  | 3 | `e89b38b` | settled mates and views in the outline; the quiet dotted reference; a balloon with no visible edge refused |
  | 4 | `5e3ab2b` | rule 14 clusters: the ratchet's per-module report; four crates grouped by layer; `drawing` and `board` split |
  | 5 | `4a19c31` | `Oracle::realise` with an Input; rounds kept by hash; the MCP disk cache; export/render beside the file; W0004; BREP rounding; the corpus and `StepRecord` |
  | 6 | `9184d71` | the tollgate's runs: the spindle × 20 edits, the tier-3 differential run, the register reading the tests' corpus |
  | 6 fix | `1a232b1` | the loop mate's refusal back to C0070 (step 2 had put it on C0074, a bad choice point's); `codes.rs` |
  | 6 fix | `2be31d8` | the volume run's assembly (found by check-exit) |
  | 6 | `357a143` | `docs/eop/EOP-REGISTER-CAD-001_v0.2.md`, the register's second run |
  | — | this commit | this receipt |

- **Owner commits during the session:** none after `f7172ed`. Nothing staged by the owner; checked before each commit.
- **Halt:** none. No question here changes a law or a ruling.
- **check-exit (the tollgate):** **green** at `2be31d8`, one complete run, 23 min 42 s. It runs check-item first, so
  check-item passed inside it. Two earlier starts did not complete (deviation 1).
- **Release:** `target/package/cad-engine-0.1.0-macos-arm64.tar.gz` at `357a143`, clean tree, **sha256
  `8a4df3428b951616b8a3d9bc26f88770266b2e4282aa09b3796eb3ccf581976a`**, 2,498,510 bytes. Unsigned, not notarised,
  untagged. The script stopped at the artefact and printed the owner's steps (codesign, notarise, the notes' words, the
  tag `357a143`).
- **FreeCAD 26.3:** not installed (`/Applications/FreeCAD-26.3.app` is absent; only `FreeCAD.app`, 1.1.4). Its
  conformance was not run.

## Done

### Step 1 — release blockers (cad-core-006 rulings 1, 4, 7, 9)

- `substrate/`'s three pins are compiled into cad-freecad by `include_bytes!`. `CAD_SUBSTRATE_DIR` is a development
  override only, and the build-machine path fallback is gone. A unit test holds each pin to the committed file.
- `cad-mcp demo <name>|all [--root DIR]` builds a demo's example headless from a release. It compares every fact with
  the packed `conformance/1.1.4.facts` and checks the facts its README states, a ```facts block that `demos/run.sh`
  reads too. To make that one code path, the conformance facts moved from the runner into cad-engine
  (`conformance.rs`).
- A distance-x/y between two vertices is lowered `MeasureType 'Projected'`, with no References3D. The bed's height is
  drawn on the front view's right and reads back 160.
- A stripped `dist` profile is what `release.sh` builds (5.8 MB, against 8.7 MB for release).
- The runner takes the report's version from the substrate probe.

### Step 2 — cad-core-005 rulings 1, 3, 4, 7 and OQ2

- `:centres [point2…]` is a variadic named value (`Ty::Points`): one or more points, two lengths each, no two the
  same, refused at the call. A definition's body says the word that takes it once per point, labelled `name.1…n`.
  - `drill-through`, `blind-bore` and `hole-circle` in `shop.cad` drill a pattern.
  - The bed's four seat bolts are one `blind-bore :centres`.
- `pressed`, an assembly word (the lexicon now has 80): a journal pressed into a bore, a fixed joint (6). Any other
  pair is refused, C0066.
- A mate that closes a loop is made and never used to place: the tree places by BFS from the ground as before.
  - Once the parts are built, `Board::verify` checks it against where the tree placed its instances: axes colinear,
    planes opposed and coplanar, holes matched. The answer is Consistent, or Inconsistent with the gap, C0070.
  - The headstock's second bearing is the mate `running-2`, and it is consistent. The red case is a seat 60.000 mm
    away.
- `walls-of` a cut counts its faces by the kernel's history, by geometry only where the history names none. The second
  of two coaxial holes has walls of its own, and the headstock-housing's 3-4-5 turn is removed.
- A plane face seen edge-on in a general view, whose circles about its normal reach as far as its boundary does, is
  drawn as a computed line. A dimension on it is measured in the view (Projected). The spindle's overall length, 308,
  is read back in its front view.

### Step 3 — outline and quiet (cad-core-006 rulings 3, 5, 6)

- In the outline, a mate is `settled` where it placed its instance, or where it closes a loop and was verified met.
  - Every view the kernel drew is recorded in the check replay, so a drawn view is settled, and a view-group is
    settled once all its views are.
  - The lathe's `on-the-seat`, `bolted-down` and `lathe-views.right` now read settled.
- A dotted reference into an unreadable part is unknown, as the worded one is: check says nothing, and the build fails
  on the part alone.
- A balloon on an instance the view draws no edge of is refused once the view is drawn, C0078 with the reason. The
  headstock's two shells are no longer ballooned (deviation 3).

### Step 4 — rule 14 clusters

- The ratchet reports each source module's names in `api` (`scripts/public-api-clusters.py`), with a review line past
  12. It refuses a crate past 40 names that still exports any directly in `api`.
- `drawing` (32) is split into `drawing` 8, `drawing::sheet` 9, `drawing::dimension` 6 and `drawing::in_view` 9.
- `board` (18) is split into `board` 10, `word` 3 and `operand` 5.
- Every consumer's paths were rewritten to the groups. The same items are reachable, and no name was added or removed.

The cluster table after grouping:

| Crate | Names | Groups | Source modules (names each) |
| --- | --- | --- | --- |
| board-core | 39 | flat | outline 8, schema 8, resolution 6, handle 5, table 4, oracle 3 (`Realised` added), moves 2, order 2, hash 1 |
| cad-board | 195 | board 29, ledger 20, kinds 16, shape 20, select 21, assembly 34, drawing 38, core 17 | board_core::api 17, kinds 16, assembly 15, select 11, topology 11, board 10, delta 9, drawing::in_view 9, drawing::sheet 9, drawing 8, interface 7, balloon 6, dof 6, drawing::dimension 6, mate 6, reference 6, ledger 5, operand 5, choice 4, frame 4, table 4, bom 3, element 3, expansion 3, solve 3, word 3, adopt 2, datum 2, footprint 2 |
| cad-engine | 48 | build 12, outcome 30, conformance 6 | outcome 29, build 6, conformance 6, kernel 3, deliver 2, assembly 1, candidates 1 |
| cad-freecad | 22 | flat | run 6, topology 6, picture 3, substrate 3, counts 2, emit 1, worker 1 |
| cad-lower | 47 | part 16, drawing 17, assembly 9, lower 5 | model 33, assembly 9, lower 5 |
| cad-mcp | 1 | flat | server 1 |
| cad-vocab | 46 | read 9, lexicon 4, program 12, check 21 | check 17, program 8, reader 5, geom 4, lexicon 4, problem 4, types 4 |

Modules still past 12, each justified rather than split:

- **cad-board `kinds` (16):** the closed kinds enums, plain records on rule 14's list.
- **cad-board `assembly` (15):** the part, the instance and their geometry records (`*Facts`, the sites), plain
  records that live with what they describe.
- **cad-board's board-core re-export (17):** the core's traits and types (6 added in step 5 for the Oracle), one
  `core` group.
- **cad-engine `outcome` (29):** `Outcome` and its `*Facts` records, plus `StepRecord`.
- **cad-lower `model` (33):** the document model, on rule 14's list. In `api` it is split into `part` and `drawing`.
- **cad-vocab `check` (17):** the six check entry points, what they are given and `Report`. The named-values
  machinery is `pub(crate)`.

### Step 5 — the carry-overs

- **`Oracle::realise` takes a domain Input** (cad-core-001 ruling 1).
  - board-core: `type Input`, and `Realised<S>` in place of the `type_complexity` allow it carried.
  - cad-board's typed constructors: `Board::built_fact` and `built_counts`.
  - The engine's round calls the kernel as `Kernelled::realise`, its Input the lowered body and its labels. The facts
    it returns are each feature's reported facts.
- **Each round's files are kept in `<out>/.cad-runs/<key>/` and put back from there**, so every round of a
  multi-round build is answered from disk (ruling 2).
- **The MCP server builds each design into a directory of its own with the disk cache on** (`build_file_kept`), and
  `CAD_RUN_CACHE=off` turns it off. The tests' server and the register's collector keep it off (ruling 5).
- **`export` and `render` take the design's path** and read its parts, libraries and imports beside it (cad-core-003
  ruling 2).
- **A library's own warnings are one W0004 at the `library` line:** a count by code, with the library named for the
  detail (ruling 4).
- **The normaliser rounds a BREP's real numbers to 1e-9 before hashing** (ruling 5).
- **Tests write their outcomes as facts under `CAD_CORPUS`,** which check-exit sets. Every feature carries a
  `StepRecord` (kind, profile, extent with a dress-up's selectors, placed, length). The build's answer carries it, and
  the register reads it instead of parsing those fields from the source (cad-core-004 rulings 4, 5).

### Step 6 — the tollgate

- **The bounded volume run, the spindle edited 20 times in a row.** Every edit built, with Lost 0 and Ambiguous 0
  throughout:

  | Edits | Status | Resolved | Ambiguous | Lost | Pending | Needs-rehearsal | Kernel calls |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | each of 1–20 | Built | 40 | 0 | 0 | 0 | 1 | 5 |

  The edits, in order:
  1. journal-1 40 → 42;
  2. the relief's depth 1 → 1.5;
  3. the body 120 → 126;
  4. journal-2 40 → 42;
  5. the flange rim 20 → 22;
  6. the taper over 30 → 34;
  7. the keyway's rectangle moved and narrowed;
  8. the keyway's depth 4 → 3.5;
  9. the bolt holes Ø8 → Ø7;
  10. the slot width 6 → 5;
  11. the slot depth 3 → 2.5;
  12. the slots 24 → 20;
  13. the bolts 8 → 12;
  14. the flange face Ø60 → Ø62;
  15. the relief's width 3 → 4;
  16. the bolt circle's radius 42 → 41;
  17. journal-1 back to 40;
  18. the body to 118;
  19. journal-2 back to 40;
  20. the bolts back to 8.

  The full table is in `crates/cad-engine/target/spindle-edits/liveness.md`.
- **Tier 3, the differential run:** seed 20261024, 60 generated designs at depth 14, in 30 s.
  - 27 built and 33 failed.
  - 126 features: 87 predicted, 39 settled by the kernel, so the **undecided fraction is 0.310**.
  - **4 contradicted** (open question 1).
  - Other failures: Body 1, Kernel 2, Unbalanced 1.
  - 59 refusals at check once the kernel had spoken, every one a move the walk found legal: C0043 38, C0004 12,
    C0041 3, C0006 2, C0047 2, C0054 2. Most are a sketch on `top-of` a face with no lower-left corner after a
    dress-up, and the unknown words that cascade from it (open question 2).
- **The register's second run, v0.2** (`docs/eop/EOP-REGISTER-CAD-001_v0.2.md`, beside v0.1, the Ruling column empty).
  It read 27 examples, 85 test outcomes and 30 receipts. **9 proposals, 55 evidence-only rows.** The proposals:
  - REG-A1: Appendix B row, a chamfer of `top-of edges-of horizontal` → (+4,+8,+4,+4,0,0), 8 generated designs in 8
    families;
  - REG-A2: a chamfer of the edges `around` a cut → (+1,+2,+1,+1,0,0);
  - REG-A3: a fillet of `sides-of edges-of horizontal` → (+8,+16,+8,+8,0,0);
  - REG-A4: a pad of 4 lines on a plane → (+8,+12,+5,+6,0,0), promoted from `NeedsRehearsal(BooleanWithBase)`;
  - REG-A5: a to-depth pocket of a circle on `faces-of planes largest` → (+2,+3,+2,+3,0,0);
  - REG-C1 `stock`, REG-C2 `drill-through` and REG-C3 `round-corners`: re-proposed, already ruled in v0.1
    (open question 5);
  - REG-D1: the rehearsal budget by word class, also re-proposed.
- **check-exit green:** the GUI tests, `conformance --repeat 3 --gui` (byte-stable), the 600-second fuzz run (0
  panics), the two volume runs (byte-stable), the 20 edits, the differential run and the register.

### The T4 exit row items not in this prompt

- **Derived words across two projects:** done at T4.3, where `shop.cad` serves the fixture plate and the spindle
  housing. Its words now drill patterns too.
- **v0.1's proposals:** ruled, and the accepted ones landed at T4.5 (REG-A1, C2, C4, D1, E1).
- **The liveness ledger within the gate:** the 20 edits and the conformance liveness facts show it.
- **board-core consumed by CA on paper:** done at T4.1 (cad-core-001). This session gave its Oracle the Input that CA's
  event and terms need.

## Files

- **board-core:** `src/oracle.rs`, `toy.rs`, `lib.rs` (Input, `Realised`).
- **cad-board:**
  - `src/`: `lib.rs` (the grouped `api`), `board.rs`, `word.rs` (new), `operand.rs` (new), `drawing.rs`,
    `drawing/{sheet,dimension,in_view}.rs` (new), `mate.rs`, `solve.rs`, `select.rs`, `outline.rs`, `table.rs`,
    `section.rs`, `turned.rs`, `choice.rs`, `plate.rs`;
  - `examples/euler_catalogue.rs`.
- **cad-vocab:**
  - `src/`: `lib.rs`, `types.rs`, `check.rs`, `problem.rs`, `lexicon.rs`, `pack.rs`, `pack/{assembly.rs,assembly.dsl,drawing.rs,library.rs}` and the other packs (paths only);
  - `tests/`: `codes.rs` (new), `mates.rs`, and every other test (paths only);
  - `examples/fuzz.rs`.
- **cad-lower:** `src/lib.rs`, `lower.rs` (Projected), `assembly.rs`, `tests/lower.rs`.
- **cad-freecad:** `src/substrate.rs`, `run.rs`, `lib.rs`, `emit.rs`, `topology.rs`; its tests (paths, render
  paths).
- **cad-engine:**
  - `src/`: `lib.rs`, `build.rs`, `cache.rs`, `conformance.rs` (new in step 1), `realise.rs` (new), `deliver.rs`,
    `outcome.rs`, `assembly.rs`, `kernel.rs`, and the rest (paths only);
  - `examples/conformance.rs`;
  - `tests/`: `differential.rs`, `spindle_edits.rs` and `corpus/mod.rs` (new); `turned_lengths.rs`, `bed.rs`,
    `headstock_layout.rs`, `headstock_mated.rs`, `naming.rs`, `assembly_drawing.rs`, `lathe_assembly.rs`,
    `sub_assemblies.rs`, `library.rs`, `deliver.rs`, `turned.rs`, `import.rs`, `rehearsal.rs`,
    `choice_example.rs`, `volume.rs`, and every other test (paths only).
- **cad-mcp:** `src/main.rs`, `demo.rs` (new in step 1), `server.rs`, `answer.rs`; `tests/stdio.rs`.
- **examples:** `shop.cad`, `bed.cad`, `headstock.cad`, `headstock-housing.cad`, `spigot-cap-import.cad`,
  `spindle-housing-{blind,dressed,patterned}.cad`.
- **demos:** every README (the facts blocks), `demos/run.sh`, and the headstock and lathe READMEs.
- **scripts:** `release.sh`, `check-exit.sh`, `check-public-api-ratchet.sh`, `public-api-clusters.py` (new),
  `register.py`, `release-notes.template.md`.
- **Other:**
  - `Cargo.toml` (the `dist` profile);
  - `README.md`;
  - `docs/zed-context-server.md`;
  - `conformance/1.1.4.facts`;
  - `public-api/*`;
  - `docs/eop/EOP-REGISTER-CAD-001_v0.2.md` (new, written by its script);
  - `receipts/inbox/cad-core-007.md`.
- **Not touched:** `AGENTS.md`, and every other file under `docs/eop/`. Appendix B was not regenerated: nothing landed
  in the catalogue this session. No CI files.
- **Budgets, line by line:**
  - cad-engine 46 → 51 (step 1: `conformance_facts`, `differences`, `normalised_document`, `read_facts`,
    `Persistent::undrawn`), then 51 → 57 (step 5: `build_file_kept` and `StepRecord`'s five accessors);
  - cad-freecad 17 → 18 (step 1: `kernel_version`);
  - cad-board 307 → 310 (step 2: `Mate::pressed`, `Board::redundant_mates`, `Board::verify`), then 310 → 312 (step 5:
    `Board::built_fact`, `Board::built_counts`);
  - board-core, cad-lower, cad-mcp and cad-vocab unchanged.
- **Conformance re-recorded three times, each a fact a ruling moves:**
  - **Step 1:** 31 digests, where the measure became Projected or the bed's height moved. Listed in `afc593a`.
  - **Step 2:** 1997 → 1940 facts. Every change is in four examples:
    - bed: tapped-1…4 become `tapped`; liveness 48 → 27 resolved; kernel budget 6 → 3; its documents;
    - headstock-housing: the nose bolts moved, and its documents with them;
    - headstock: the `assembly` fact (11 mates, `after` 27 24 21 18 14 13 13 10 7 4 1), the housing's documents;
    - lathe: the bed's and the headstock's documents; liveness 51 → 30; kernel budget 28 → 25.
  - **Step 3:** one value, the headstock's `Assembly.FCStd` `Document.xml` (the two balloons gone).
  - **Step 5:** 543 values, every one a `.brp` digest (of 830; the rest had nothing to round). A second run differs
    in 0.

## Tests

- **check-exit at `2be31d8`: green**, 23 min 42 s, exit 0.
- **check-item, its first stage:** green.
  - check-all, debug and release: **1522 passed, 0 failed, 24 ignored.** At cad-core-006 it was 1480 / 0 / 20,
    counted the same way.
  - Conformance: 27 examples, 0 facts differ.
  - Demos: 6 green.
  - Appendices A and B current; the register's tests 7 passed.
- **The rest of check-exit:**
  - `conformance --repeat 3 --gui`: 27 examples × 3 builds, byte-stable, load average 5.56 → 4.56 (quiet at most 7.0);
  - the GUI render tests and the ignored assembly-drawing tests;
  - fuzz: 9,721,901 inputs in 600 s, 0 panics, 0 diagnostics outside the source;
  - volume (a) 51 instances and (a2) 55 instances with 100 mates solved, both byte-stable;
  - the spindle's 20 edits;
  - the differential run;
  - the register's collect and v0.2.
- **check-step:** green on every step commit.
- **`release.sh` at `357a143`:**
  - it builds the `dist` profile;
  - the binary links libSystem and libiconv only;
  - conformance 0 differ;
  - `cad-mcp demo all` from the staged tree: 6 green.
- **New tests, red first:**
  - `turned_lengths.rs` (general-view length): it failed EdgeCount(44), then passed;
  - the headstock loop red case (the mate 60 mm away);
  - `a_journal_pressed_into_a_bore_is_fixed`;
  - the coaxial-walls unit test;
  - `a_dotted_reference_…_quiet` (C0004 and C0062 before the fix);
  - `a_balloon_on_an_instance_with_no_visible_edge_is_refused`;
  - `a_librarys_warnings_are_summarised_once_at_its_line`;
  - `export_and_render_read_what_a_design_names_beside_its_file`;
  - `every_round_of_a_multi_round_build_is_answered_from_disk`;
  - `the_servers_builds_are_answered_from_disk`;
  - `a_breps_coordinates_are_rounded…`;
  - `a_round_realises_its_body_as_a_fact_on_each_feature`;
  - `codes.rs` (red on the C0074 collision);
  - the settled-outline tests, in `headstock_mated.rs` and `lathe_assembly.rs`;
  - the ignored runs `spindle_edits.rs` and `differential.rs`.

## Deviations (with reasons)

1. **check-exit was started three times; it completed once, green.**
   - The first start I stopped in its first minutes, to fix a code collision I found while drafting this receipt:
     step 2 had given an inconsistent loop mate C0074, which is a bad choice point's. It is now C0070, the code a
     loop-closing mate has had, and `codes.rs` holds every code to one problem (`1a232b1`).
   - The second ran 21 min and failed in `volume.rs`, which had not run since cad-core-005. Its assembly named a part
     `cube`, which that part's own pad is called (C0084, REG-E1), and it did not copy `shop.cad` beside the housings
     (`2be31d8`).
   - The tollgate's numbers are the third run's, on one tree.
2. **check-item ran as check-exit's first stage, not as a separate run.** check-exit begins with check-item; a second
   run on the same tree would add about 15 min and prove nothing more.
3. **The headstock's shells are no longer ballooned** (4 balloons, not 6). Ruling 3 refuses a balloon on an instance
   with no visible edge, and the shells show none in either view. A section of an assembly view is not a word yet:
   it needs a datum plane, and an assembly has no faces to make one from (open question 3).
4. **"No visible edge" is the existing box rule** (cad-asm-004 ruling 3): an edge inside the instance's predicted box.
   - In the end view, an edge of the cap's falls in the shell's box and is taken for the shell's, so the refusal's
     test is on the front view.
   - A depth-ordered rule (the nearer box takes the edge) hid the lathe's leadscrew, which lies in the open track,
     and I reverted it (open question 4).
5. **The edge-on line is computed only where the face's circles reach its ends.** A face whose straight edges reach
   them, like the bed seat's top with its tapped holes, is still drawn by its own edges, which are the solid's.
6. **"Each round in a hash-keyed directory":** the round still runs in the build's own directory, because the
   documents carry their paths and an assembly's links name the parts' documents by path. Its files are kept in
   `.cad-runs/<key>/` and put back from there.
7. **`Oracle::realise` is the round's kernel call**, and its facts are each feature's reported facts. The board is
   still rebuilt from source each round by the check replay (Law 1), so the facts reach the next round's board by
   label (`Known`), not by key. `resolve` returns None: references resolve on the report's shapes, in the check.
8. **The MCP disk cache covers build, outline, interfaces and bom,** in a kept directory per design. `export` and
   `render` still build in a scratch directory, because they copy one file out and remove the rest. Tests keep the
   cache off: `CadServer::with_cwd` is the tests' server, and `new()` is the binary's.
9. **`StepRecord` has no ratios.** The register's across-a-wall template still reads the pad's length from the
   source, and a step's word and definition chain are still parsed from it (open question 6).
10. **`StepRecord` has private fields and accessors**, because adding a plain record to rule 14's list is a ruling.
    `FeatureFacts` lost `Eq`, since `StepRecord`'s length is an f64.
11. **The v0.2 register is in `docs/eop/`.** The prompt asks for the proposals there, beside v0.1, which was written
    the same way at T4.4. That sits against the prompt's own rule that `docs/eop/*` is the owner's except Appendix B.
    v0.2's ids are its own, and v0.1 is untouched.
12. **The 20 edits are ones that move no other feature.** Lengthening the drive or the thread leaves the relief, drawn
    at fixed coordinates, mid-thread, and splits the thread's face in two: Ambiguous, as Law 10 wants. So those are
    not among them.
13. **The differential run records contradictions rather than failing the gate.** The V&S says each is "a catalogue
    bug or a kernel behaviour to record". The run asserts that every one is a failure the build names; none passes
    silently.
14. **`export` and `render` take a path, not source.** That is an API change; the MCP server and the tests moved
    with it.
15. **The headstock-housing's nose bolts are back on the drive bolts' lines,** so `shell-2` is placed at −90° about y.
16. **A loop-closing mate checked without its parts' facts is "unverified".** It is verified once they are built.
17. **`git add` was used for new files only**, each by name, before `git commit -- <paths>`.

## Open questions

1. **The four tier-3 contradictions.** Each balances; the counts differ:
   - gen-4 `ft4` and gen-6 `ft12`: a fillet of `sides-of edges-of vertical` after a chamfer of the top edges,
     +4 V and +4 E;
   - gen-33 `ft7`: a through pocket on a block with a boss, the kernel far fewer (12/19/9 against 20/31/13);
   - gen-58 `ft5`: a fillet of the vertical edges of a block with a blind pocket, +2 V and +2 E.

   Should a dress-up whose edges end on an earlier dress-up's or cut's faces be `NeedsRehearsal` until its delta is
   catalogued? And are gen-33 and gen-58 catalogue bugs to fix?
2. **The 59 refusals once the kernel spoke** (C0043 38: a sketch on a face with no lower-left corner). Should
   `legal_moves` offer a face sketch only on a face whose frame the board can state, or leave it the kernel's?
3. **A section of an assembly view:** a datum plane from an instance's interface, so that the shells can be
   ballooned?
4. **A balloon's visible edge:** the box rule mistakes the cap's edge for the shell's in the end view. Should the edge
   be attributed per instance, by the kernel?
5. **The register's v0.2 does not read v0.1's rulings,** so it re-proposes REG-C1 (rejected), C3 (not yet) and D1.
   Should it subtract what is ruled?
6. **Which conditions should `StepRecord` carry as ratios** (r/t across a wall, depth over thickness), so the register
   parses no source at all?
7. **A base-word ruling for `drill-through` and `blind-bore`,** now that they drill patterns used across projects
   (REG-C2 said it is earned at an exit).
8. **FreeCAD 26.3 is not installed.** Its conformance waits for a binary (`FREECAD_NEXT`).

## R/T

Open questions raised 8 · halt no · check-exit green at `2be31d8` (1522 / 0 / 24; conformance 27 examples, 0 differ,
×3 byte-stable; fuzz 0 panics; 20 edits Lost 0 Ambiguous 0; tier 3: 60 designs, undecided fraction 0.310, 4
contradictions recorded) · Appendix A rows 0 · Appendix B rows 0 · C-codes: W0004 added, C0070 re-used, C0074 one
problem again · register v0.2: 9 proposals · conformance 1997 → 1940 facts · budgets cad-board 307 → 312, cad-engine
46 → 57, cad-freecad 17 → 18 · artefact `cad-engine-0.1.0-macos-arm64.tar.gz` at `357a143` (sha256 `8a4df342…`),
unsigned, untagged.
