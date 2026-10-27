## ID

cad-core-022: the T6 exit's session part, the tollgate.
- Governing text: `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md`, the T6 exit row and "Rulings on cad-core-021-R3 / -R4"
  (ruling 3: `sheet :page`; ruling 5: this item), its standing rulings, and the V&S "Status and evidence" and
  "Testing and gates".
- Base: main at `e92f431`. Nothing was pushed, signed or tagged, and Fusion is untouched (the fusion-spike stage
  skips itself, as standing ruling 5 says). The lexicon is still 80 words.
  - No `.dsl` pack, `AGENTS.md` or `docs/eop/*` file was edited, except the generated Appendix F block: your gloss of
    `sheet` moved it (step 0).
  - No owner commit landed during the session.

**The tollgate's session part is done.** Every act is done:
- **Step 0:** the GA's two sheets say "1 of 2" and "2 of 2".
- **check-exit:** green in one run at its default budgets, on attempt 5 (2431 s); every attempt is below.
- **Tier-3 and register runs:** green inside that run, with no proposal.
- **Release:** staged unsigned as `cad-engine-0.2.0-macos-arm64.tar.gz`, 7.5 MB.

Two of check-exit's reds were mine, ignored tests left stale by T6.6 and T6.7b; both are fixed. One was a hung GUI
render, with bpmn-lite's tollgate running on the same Mac.

## Done

| Act | State | Commit | Red first on |
| --- | --- | --- | --- |
| 0. `sheet :page` lowered to the Sheet field; the GA's two sheets "1 of 2" / "2 of 2"; re-rendered; conformance re-recorded | closed | `5b478dc` | `title_block.rs`: the lathe's two `sheet_number` fields were `["", ""]` |
| (release prep) the workspace at 0.2.0; `release.sh` writes RELEASES.md's v0.2.0 section as the notes' body | closed | `b02eabc` | the artefact would have been `cad-engine-0.1.0-…` with the template's empty owner slot |
| 1. check-exit green in one run | closed, attempt 5 | `13a9066`, `15bb723` (two stale ignored tests) | attempts 2–4 (below) |
| 2. tier-3 and register runs | closed, inside attempt 5 | — | — |
| 3. the release staged, unsigned | closed | — | — |
| 4. the exit facts | stated below, each with its command | — | — |
| 5. the owner's hand checklist | below | — | — |

### Step 0: the Sheet field (`5b478dc`)

- **How `:page` is carried:** from the source to the template's `sheet_number` text, the field the template labels
  "Sheet:".
  - cad-vocab reads `:page` into `TitleBlock::page` (cad-board).
  - cad-lower copies it to `Page::page`.
  - cad-freecad's emitter writes it into `EditableTexts`.
  - A sheet that gives no `:page` leaves the field blank, as before.
- **The lines:**
  - `examples/lathe.cad:72` gains `:page "1 of 2"` on `drawing`.
  - `examples/lathe.cad:82` gains `:page "2 of 2"` on `bill`.
  - `frame_fit.rs`'s copy of line 82 follows it.
- **Re-rendered by `cad-mcp render`:**
  - `demos/lathe/ga.svg` and `ga.pdf` (the SVG reads "1 of 2");
  - `demos/lathe/ga-bill.svg` and `ga-bill.pdf` (it reads "2 of 2").
  - Nothing else in those sheets moved: each SVG's diff is one line.
- **Conformance:** re-recorded, 5,417 facts. One fact moved:
  - `lathe fcstd.Assembly.FCStd.Document.xml` went from `34aadbcf532c4535` to `6732cf309be02cf8`.
  - The GA's two sheets are pages of one document, so the prompt's "two documents" is one fact.
  - The DXFs do not carry the template's texts, and the embedded template SVGs are unchanged.
- **Tests:**
  - `title_block.rs` `the_lathe_gas_two_sheets_say_which_sheet_each_is`: red, then green.
  - cad-vocab `bom.rs` `a_sheet_carries_its_page_as_written`.
  - cad-freecad `emit.rs`: the emitter's line `'sheet_number': '1 of 1'`.
- **Generated material updated:**
  - the public-API baselines of cad-board and cad-lower (a field each; no budget moves);
  - `impact.toml` (`title_block.rs` now reads `lathe.cad`);
  - Appendix F, regenerated for your gloss.

## check-exit: every attempt

| Attempt | Tree | Result | Cause | What I did |
| --- | --- | --- | --- | --- |
| 1 | `5b478dc` | stopped by me about 2 min in, inside check-item, nothing red | I found the workspace version still `0.1.0` | committed `b02eabc` so check-exit covers the release tree; re-ran |
| 2 | `b02eabc` | **red** at `gui render` (1209 s) | `a_sheet_renders_as_a_png_through_the_gui_renderer`: "FreeCAD run did not complete", empty output, after more than 60 s | outside T6's scope (below); re-ran once |
| 3 | `b02eabc` | **red** at `assembly drawing (ignored)` (1304 s); `gui render` green in 16 s | `the_examples_drawings_are_rendered_by_the_gui` expected one DXF from the lathe, but it has two since cad-core-021's second sheet | T6's own: fixed (`13a9066`) |
| 4 | `13a9066` | **red** at `lathe edits` (2392 s) | edit 19 widened the spindle's relief by 1 mm, moving the drive step the pulley is homed on since T6.6; `belted` refused, 1.000 mm apart (C0070) | T6's own: fixed (`15bb723`) |
| 5 | `15bb723` | **green**, 11 stages, 0 failed, 2431 s | — | — |

- **Attempt 2:** the PNG render's FreeCAD GUI hung, and Adam killed it as not responding. That is exactly an
  incomplete run with no output.
  - The load: bpmn-lite's own check-exit was running on the same Mac (load average about 11 when I started).
  - Alone, the stage was green in 7.8 s, and it was green in attempts 3, 4 and 5.
  - It is a load fault outside T6's scope, re-run once as the prompt says; the re-run passed that stage.
- **Attempts 3 and 4:** the two reds were ignored tests that only check-exit runs, left stale by my T6.7b change (the
  lathe's second sheet) and by T6.6's `pulley-home`. They are T6's own, so I fixed them and re-ran in full each time.
- **Before attempt 5:** I ran the stages still unseen standalone once, to find any further stale test in one pass
  rather than one 40-minute attempt at a time (deviation 4). Those were lathe edits (520 s), the differential run
  (44 s) and the register's collect and proposals.

### check-exit's stage table (attempt 5, `15bb723`, the green run)

```
---- stage timing (check-exit)
  check-item                                     899 s
  conformance --repeat 3 --gui                   198 s
  gui render                                      12 s
  assembly drawing (ignored)                      50 s
  fusion spike                                     0 s
  fuzz                                           600 s
  volume                                          11 s
  lathe edits                                    523 s
  differential                                    44 s
  register collect                                94 s
  register proposals                               0 s
  total                                         2431 s
check-exit total: 2431s, 11 stages, 0 failed; slowest: check-item 899s, fuzz 600s, lathe edits 523s
```

Inside it:
- **check-item:** 899 s.
  - check-all 792 s: the test-release workspace suite 766 s, cad-mcp unstored 20 s, the ratchet 5 s.
  - Conformance 67 s: 48 examples, 0 facts differ from 1.1.4.
  - Demos 38 s.
  - The substrate-map, euler-catalogue and lexicon-appendix `--check` stages, the owner-text stage and the
    register's self-test: all green.
- **Conformance `--repeat 3 --gui`:** 48 examples × 3 builds, 186.3 s, byte-stable. The machine was quiet: load 4.38
  before and 2.73 after, on 14 cores.
- **Fuzz:** 8,709,613 inputs in 600 s, seed 0x13528a3.
  - 976,254 clean and 7,733,359 with a diagnostic.
  - 0 panics, and 0 with a diagnostic outside the source.
  - 62 distinct diagnostics.
- **Volume:** `fifty_instances_check_and_build_and_regenerate_byte_stable` and
  `fifty_instances_placed_by_mates_on_a_made_base_plate`, both ok.
- **Lathe edits:** 20 edits, each `Built`, with Lost 0 and Ambiguous 0 throughout. The last row: resolved 91,
  needs-rehearsal 12, 64 kernel calls.
- **Budgets:** none of the stages has a long option, and none was run longer than its default (`FUZZ_SECONDS` unset,
  so 600).

## Step 2: the tier-3 and register runs (inside attempt 5)

- **Tier 3, the differential run:**
  - 60 generated designs (seed 20261024, depth 14): 54 built, 6 failed. The failures are 3 refused at check once the
    kernel spoke (C0004 ×1, C0041 ×3), 2 Body and 1 Kernel.
  - 235 features: 179 predicted and 56 settled by the kernel, an undecided fraction of 0.238.
  - **Contradicted: 0.**
- **The register** (`target/register/EOP-REGISTER-CAD-001_v0.4.md`, written at `15bb723`):
  - **Builds:** 48 examples, 46 built, **1 failed** (`spindle-housing-plugged`, the broken-reference demo) and
    **1 partial** (`headstock-parts`, the T3.2 example with its `tbd` spindle, outside the lathe): the by-design 1
    failed / 1 partial. There were 36 part instances built inside assemblies and 234 kernel calls; the most against
    its budget was 64/200.
  - **Steps:** **290 predicted of 406**, 116 settled by the kernel.
  - **The tests' corpus:** 85 outcomes, 248 steps, **189 predicted of 248**, 0 contradictions.
  - **Proposals: 0.** 139 pieces of evidence are not proposed, and 8 ruled before are subtracted.
- **Finding:** in the collect, `lathe outline` came back `failed` while `lathe build` was `built`.
  - This is the second sighting of cad-core-020's finding. The outline call read the bed's `footprint` sketch with an
    empty solve state (`solve: ""`) under load.
  - The build counts are not affected (they come from `build`). The lathe's outline steps may be missing from the
    step totals.
  - Not chased: a finding, not a ruling. It is a T7 entry candidate (open question 2).

## Step 3: the release, staged unsigned

`scripts/release.sh` has no `--dry-run`. It already stops at the artefact and never signs, tags or pushes, so it is
the staging step and I ran it as it stands, on a clean tree at `15bb723`, in 2 m 50 s.
- **The binary:** `cad-mcp` is built in `dist`, locked.
  - `otool -L` shows system libraries only.
  - `codesign -dv` shows `Signature=adhoc`, `linker-signed`: not Developer ID signed.
- **Conformance:** 48 examples, 0 differ.
- **The demos from the staged tree:** all 6 green (lathe, plate, spindle-housing-drawing, spindle-housing-choice,
  broken-reference, headstock).

**What the release would contain:**

| Path | Size |
| --- | --- |
| `target/package/cad-engine-0.2.0-macos-arm64.tar.gz` | 7,487,171 bytes (108 entries) |
| its SHA-256 | `a6dca3e716967875642c719f44bc48ad2d820804ad6973df85795fe661806f44` |
| `cad-mcp` (arm64, unsigned) | 6.1 MB |
| `demos/` | 10 MB, of which `lathe/ga.svg`/`.pdf` and `lathe/ga-bill.svg`/`.pdf` are 1.9 MB and `lathe/sheets/` 7.5 MB |
| `demos/lathe/sheets/`: the five sub-assemblies' sheets, drawn by the staged `cad-mcp render` | `headstock.svg` 553,149 / `.pdf` 1,520,563; `tailstock` 353,011 / 1,014,954; `carriage` 354,433 / 1,418,354; `feed` 403,745 / 1,122,958; `drive` 259,597 / 458,768 |
| `examples/` | 308 KB |
| `conformance/` (`1.1.4.facts` and `report-1.1.4.md`) | 356 KB |
| `substrate/` (`1.1.4.json`, the headless cfgs, `fusion/` as committed) | 72 KB |
| `README.md`, `RELEASE-NOTES.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `docs/zed-context-server.md` | 12 K, 12 K, 4 K, 12 K, 20 K |
| unpacked in all | 17 MB |

- **The sub-assembly sheets match:** `carriage.pdf` and `drive.pdf` are exactly the sizes of the files removed from
  the repository at `f158866`.
- **The notes' body:** `RELEASE-NOTES.md` carries RELEASES.md's v0.2.0 section verbatim, from "The lathe is a machine
  now" through "Tested with", below your `<!-- The owner's words … -->` marker, with the template's tables and the
  conformance report after it. No `{{…}}` placeholder is left.
- **A seam to see:** the body has its own "### Tested with" and the template adds "## Tested with". That is yours to
  merge when you write the notes' own words.

## Step 4: the exit facts

| Fact | Command that shows it |
| --- | --- |
| **The lexicon is 80 words.** | `cargo run -q -p cad-vocab --example lexicon_appendix \| tail -1` prints `80 words.`; Appendix F's `--check` was green in check-item |
| **The packs changed only additively since `1f2a2ee`:** 2 files, 7 lines replaced, 3 comment lines added (below). No word added or removed, no slot removed or renamed, no input form removed. | `git diff 1f2a2ee -- 'crates/cad-vocab/src/pack/*.dsl'` |
| **No T6 `.cad` file was edited to accommodate a word.** Every pack change is one of your owner commits, and each example that uses a new slot or form came after it, written to it (below). | `git log --oneline 1f2a2ee..HEAD -- 'crates/cad-vocab/src/pack/*.dsl'`; `git log -S'<slot>' --reverse -- examples/` |
| **The lathe has no `tbd`.** It checks clean with no query left. No file the lathe reads has a `tbd` line; the only `tbd` lines in `examples/` are `headstock-parts.cad:4`, a T3.2 example outside the lathe, and the word in `carriage-saddle.cad`'s comment on line 11. | `cargo test --profile test-release -p cad-engine --test lathe_assembly the_lathe_checks_clean_with_no_tbd_left`; `grep -l '\btbd\b' examples/*.cad` |
| **The mobility report names eight lines and nothing else:** spindle about x (driven by the rotor, 0.5 a turn); tailstock along x; quill along x; clamp screw about y; carriage along x (driven by the leadscrew, 4 mm a turn); cross-slide along y; leadscrew about x; rotor about x. That is 6 freedoms with each driven one counted at its driver; the tailstock off its rail goes red as planar. | `cargo test --profile test-release -p cad-engine --test lathe_assembly the_lathes_report_names_exactly_the_machines_freedoms` |
| **Interference: none over the sweeps.** Both slides and the cross-slide, at five places each over their travels, each a whole build with every pair checked. | `cargo test --profile test-release -p cad-engine --test lathe_assembly the_slides_swept_over_their_travels_interfere_nowhere` |
| **Conformance: 48 examples, 0 differ on 1.1.4,** and byte-stable over 3 builds with the GUI's. | `scripts/conformance.sh` (check-item); `scripts/conformance.sh --repeat 3 --gui` (check-exit) |
| **FreeCAD 26.3 is not installed.** `/Applications/FreeCAD.app` is the only FreeCAD; `freecadcmd --version` prints `FreeCAD 1.1.4 Revision: 20260928`. `FREECAD_NEXT` is unset, and conformance says "no second FreeCAD to compare". | `mdfind "kMDItemCFBundleIdentifier == 'org.freecad.FreeCAD'"`; `/Applications/FreeCAD.app/Contents/Resources/bin/freecadcmd --version` |

All four lathe tests ran green inside attempt 5's check-item.

**Every changed pack line since `1f2a2ee`, by kind:**

| Pack, word | Line | Kind |
| --- | --- | --- |
| `drawing.dsl`, `sheet` | `:optional` gains `(page text)` | new optional slot (`e92f431`) |
| `drawing.dsl`, `sheet` | `; :page (ruled 2026-10-27 …)` | comment added |
| `drawing.dsl`, `sheet` | `:gloss` names `:page` | gloss text |
| `drawing.dsl`, `dimension` | `:also-inputs` gains `[(interface interface) (view view)]` | new alternative input form; existing forms unchanged (`f50c48c`) |
| `drawing.dsl`, `dimension` | `:gloss` admits `:kind angle` and `:kind thread` | gloss text |
| `interface.dsl`, `expose` | `:also-inputs` gains `[(site plane)]` | new alternative input form (`608f04c`) |
| `interface.dsl`, `expose` | `; a datum plane … is a site (ruled 2026-10-26 …)` | comment added |
| `interface.dsl`, `expose` | `:optional` gains `(thread thread)` | new optional slot (`7dad3f8`) |
| `interface.dsl`, `expose` | `; :pcd is admitted on :kind face … (ruled 2026-10-26 …)` | comment added (`68aaa7e`: a kind admitted on an existing slot, no signature change) |
| `interface.dsl`, `expose` | `:gloss` names the thread, the datum plane and the groove's pitch circle | gloss text |

Two lines are a kind beyond the prompt's three: the new input forms of `dimension` and `expose`. Each widens a
signature with an alternative shape and leaves every existing form as it was, so a source that checked before checks
the same.

**The owner commits that added slots or forms, and the examples that used them**, each example commit after its
owner commit:

| Owner commit | What | First example use |
| --- | --- | --- |
| `7dad3f8` | `expose :thread` | `ff2fc6e` (T6.3 step 1, `feed-leadscrew.cad`); `ee81d61` (`feed-half-nut.cad`) |
| `68aaa7e` | `:pcd` on `:kind face` | `9c9a451` (T6.5 step 1, `drive-pulley.cad`, `motor-pulley.cad`) |
| `f50c48c` | `dimension` on one interface; `:kind angle` / `:kind thread` | `86f0b92` (T6.6 gap 1, `carriage.cad`); `7c9266d` (gap 2, `feed.cad`) |
| `608f04c` | `expose` on a datum plane | `f8a883a` (T6.6 gap 6, `drive-pulley.cad`) |
| `e92f431` | `sheet :page` | `5b478dc` (this item, `lathe.cad`) |

## Step 5: what the owner must do by hand

- [ ] **Record the GIF.** Run the script T6.7 wrote, which drives Zed and FreeCAD, while you screen-record. Put the
  GIF where the README's first screen links it.
- [ ] **Edit the `<!-- draft -->` sentences.**
  - Find them with `grep -rn '<!-- draft' README.md RELEASES.md demos/`.
  - They include the gloss of "the DAG / SemOS DSL".
  - RELEASES.md's figure "101 of the corpus's 158 steps are predicted" is from an earlier register run. This run
    reads 290 of 406 (examples) and 189 of 248 (the tests' corpus); restate it or keep it, your call (open question 1).
- [ ] **Write the notes' own words.** Edit `target/package/cad-engine-0.2.0-macos-arm64/RELEASE-NOTES.md`: fill the
  owner-words marker, merge the two "Tested with" sections, and in the gate line put check-exit green at `15bb723` in
  2431 s.
- [ ] **Sign and notarise:**
  `codesign --force --options runtime --timestamp --sign "Developer ID Application: …" target/package/cad-engine-0.2.0-macos-arm64/cad-mcp`,
  then
  `ditto -c -k target/package/cad-engine-0.2.0-macos-arm64/cad-mcp /tmp/cad-mcp.zip && xcrun notarytool submit /tmp/cad-mcp.zip --keychain-profile <profile> --wait`.
- [ ] **Re-tar and re-hash after signing:**
  `tar -C target/package -czf target/package/cad-engine-0.2.0-macos-arm64.tar.gz cad-engine-0.2.0-macos-arm64 && (cd target/package && shasum -a 256 cad-engine-0.2.0-macos-arm64.tar.gz > cad-engine-0.2.0-macos-arm64.tar.gz.sha256)`.
  Or re-run `scripts/release.sh` and sign before its tar step.
- [ ] **Tag v0.2.0:** `git tag -s v0.2.0 15bb723 -m "cad-engine v0.2.0 — the lathe complete (T6)"`, or at this
  receipt's commit if you prefer the receipt inside it.
- [ ] **Push:** `git push origin main v0.2.0`.
- [ ] **Publish the release:** upload the tarball and its `.sha256`, with `RELEASE-NOTES.md` as the body, for example
  `gh release create v0.2.0 target/package/cad-engine-0.2.0-macos-arm64.tar.gz{,.sha256} -F target/package/cad-engine-0.2.0-macos-arm64/RELEASE-NOTES.md`.
- [ ] **Post the forum post:** from `demos/lathe/forum-post.md` (edit its draft lines first), with the GIF and
  `demos/lathe/ga.svg`.
- [ ] **Conformance on 26.3, when installed:** `FREECAD_NEXT=/Applications/FreeCAD-26.3.app scripts/conformance.sh`.
  This one is a fact, not a hand step: 26.3 is not installed now.
- [ ] **Rule the order of T7 (the toolroom lathe) and the Fusion un-park.** T7 first is the default; cad-core-023 (the
  T7 audit) waits on it.

## Files

- `5b478dc`:
  - `crates/cad-board/src/drawing/sheet.rs`
  - `crates/cad-vocab/src/pack/drawing.rs`
  - `crates/cad-lower/src/model.rs` and `lower.rs`
  - `crates/cad-freecad/src/emit.rs`
  - tests: `crates/cad-engine/tests/title_block.rs` and `frame_fit.rs`, `crates/cad-freecad/tests/emit.rs`,
    `crates/cad-vocab/tests/bom.rs`
  - `crates/cad-engine/tests/impact.toml`
  - `examples/lathe.cad`
  - `demos/lathe/ga.svg`, `ga.pdf`, `ga-bill.svg`, `ga-bill.pdf`
  - `conformance/1.1.4.facts`
  - `public-api/cad-board.txt` and `cad-lower.txt`
  - the V&S's Appendix F block (generated)
- `b02eabc`: `Cargo.toml`, `Cargo.lock`, `README.md` (the install path's version), `scripts/release.sh`.
- `13a9066`: `crates/cad-engine/tests/assembly_drawing.rs`.
- `15bb723`: `crates/cad-engine/tests/lathe_edits.rs`.
- This receipt: `receipts/inbox/cad-core-022.md`.

## Tests

- **check-step**, before each commit, all green:
  - `5b478dc`: 388 s (the first run was red on fmt, my test's line; fixed);
  - `b02eabc`: 44 s;
  - `13a9066`: 15 s;
  - `15bb723`: 11 s.
- **check-exit:** green at `15bb723`, 2431 s (table above).
- **check-item:** ran inside it, 899 s, so it was not run again on its own.
- **Red first:**
  - `the_lathe_gas_two_sheets_say_which_sheet_each_is` was `["", ""]`;
  - `the_examples_drawings_are_rendered_by_the_gui` and `the_lathe_holds_every_reference_through_twenty_edits` were
    red in check-exit attempts 3 and 4.

## Deviations (with reasons)

1. **The workspace version bump to 0.2.0, and the notes' body from RELEASES.md (`b02eabc`).** Neither was named in
   the prompt.
   - Without the bump, the staged artefact would be `cad-engine-0.1.0`, and `cad-mcp` would serve 0.1.0 under a
     v0.2.0 tag.
   - Without the change to `release.sh`, the template's owner slot would be empty, not the prompt's "RELEASES.md's
     v0.2.0 notes as the body".
   - I made the change before check-exit, so the green run covers the tree that is staged.
2. **Check-exit attempt 1 was stopped by me** (no red), to put the version bump under it.
3. **Two ignored tests changed in T6's scope** (`13a9066`, `15bb723`).
   - `assembly_drawing`'s expectation follows the lathe's second sheet.
   - `lathe_edits`' edit 19 is a depth change, not a width change. The width moved the faces the pulley is homed on
     and broke the test's own premise, "None moves a face another part is mated to". The check that refused it is
     correct.
4. **Stages run standalone outside a gate,** between attempts 4 and 5: lathe edits, differential and the register's
   collect and proposals, plus the GUI render once after attempt 2. AGENTS rule 3(e) has the gate as the gate. I did
   it so a further stale ignored test would show in one pass and not cost another 40-minute check-exit; there was
   none.
5. **The 20-minute box.** check-exit is a gate its script allows hours for ("Hours are allowed here only"), and the
   item asks for it green in one run. I counted its run time as the gate's, not as a step's working time, and did not
   stop at 20 minutes while it ran. The work between runs (the two fixes) was minutes each.
6. **`release.sh` has no `--dry-run`.** As it stands it is the staging step without signing, so I ran it as is rather
   than add a flag.

## Open questions

1. **RELEASES.md's "101 of the corpus's 158 steps are predicted".** This run's register reads 290 of 406 over the
   examples and 189 of 248 over the tests' corpus.
   - Recommendation: restate it as "290 of the examples' 406 steps", and say the register counts every example's
     steps.
   - It is your draft text, so I left it.
2. **The lathe's outline read under load, now seen twice:** a sketch solve state read back as `""`.
   - Recommendation: a T7 entry row. The outline call should retry a kernel read that comes back empty, or report it
     as a fact (Law 6), not as a failed outline. The register's steps then cannot silently drop a design.
3. **Check-exit and another repository's tollgate on one Mac.** The GUI render hung while bpmn-lite's check-exit ran.
   - Recommendation: a standing note that GUI stages run with no other session's GUI or tollgate live. Or the stage
     reads the load average first, as conformance `--repeat` already does ("machine quiet").

## Cleanup

- **Removed:** `target/cc022/` (my logs, 1.3 MB), after taking this receipt's figures from it, and
  `target/cc022/corpus-probe` before attempt 5.
- **Kept:**
  - `target/package/` (the staged release, 7.5 MB tarball and 17 MB tree), for you to sign;
  - `target/register/` (the register's v0.4 run at `15bb723`).
- **Not cleaned:** `target/` itself. `df -h ~` shows 606 GB free, above the 200 GB line, so it stays for the next
  session's build.
- No stash and no worktree. The tree is clean after this commit. No other repository was touched; bpmn-lite's run and
  your FreeCAD GUI were left alone.
