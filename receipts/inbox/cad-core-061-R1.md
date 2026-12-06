# Receipt cad-core-061-R1: the delta between two versions of a V&S; the live briefs parted from the engine's proof

## ID
cad-core-061-R1. Dispatch `docs/eop/EOP-DISPATCH-CAD-T8_v0.1.md`: "Rulings on cad-core-061" (ruling 1: a brief standing by itself is not a design of a corpus); "Owner's ruling (2026-12-05): a changed V&S is delta'd, its impact analysed, then the changes made"; "Finding (2026-12-05): the proa's V&S has moved under its brief, and the engine did not say so". Base `41aeb67`.

## Done
**Four slices, one commit each; check-item green, 128 s.** No halt. No recorded fact of any corpus differs, on either kernel. Nothing was recorded, and nothing under `briefs/` changed.

1. **B, the parting (`8d35594`).**
   - **Fixture first:** `crates/cad-engine/tests/corpus_designs.rs`. A corpus folder holding a brief standing by itself, a design that brings it in, a library of lets and a `.txt` lists `boat` and `sizes` and not `boat-brief`. A second test checks that the proa's corpus lists 18 designs, with no `proa-brief`.
   - **Red observed:** `["boat", "boat-brief", "sizes"]`. The runner's listing had first been moved, unchanged, into `cad_engine::api::conformance::corpus_designs`, so a test could reach it.
   - **The rule:** a `.cad` file that, checked alone with nothing beside it read, states a product (`concept().is_some()`) is left out of the corpus. A design that brings a brief in states no product of its own.
   - `examples/conformance.rs` lists each corpus through `corpus_designs`.
   - Then the patch `cad-core-061-slice1.patch`, applied as it stood, less its facts lines: `conformance/1.1.4.proa.facts` and the count in `shared_facts.rs` stay as recorded (120 designs).
   - The comment in `shared_facts.rs` now says why: a brief standing by itself is no design.
   - FreeCAD conformance on the proa: 18 examples, 0 facts differ.
   - `grep -rl "briefs/" crates/*/tests scripts/impact.py scripts/gate-lib.sh` names `stdio.rs` (the pinned instructions' text "write briefs/<product>.cad") and `impact.py` (the rule that a path under `briefs/` reaches nothing, and its self-test cases). Neither reads a file there.
2. **A, the delta (`a9e6429`).**
   - **Fixtures first:**
     - `crates/cad-vocab/tests/vs_delta.rs` uses two small versions of a small V&S: 1 the same (bar a trailing space), 2 changed, 3 gone, 4 new. It covers a brief standing by itself, the same version twice, a brief that names no V&S, and a refused brief.
     - `crates/cad-engine/tests/brief_delta.rs` asks the same of a design that brings the brief in, and checks that a version not read, or a design with no brief, has no delta.
   - **Red observed:** both failed to compile on the missing `delta` and `brief_delta` (confirmed for cad-engine by stashing its `src`).
   - **Code:**
     - `pack/brief.rs` sits beside `headings()`, which now uses the new `heading()`. `sections_of` gives each numbered section's text: its heading and every line under it down to the next numbered heading, each line's trailing space and the trailing blank lines left out.
     - `delta(report, named, against, against_path)` and `Delta::printed(drawn)` (`api::brief`, given text only) do the comparison.
     - `build::brief_delta(design, against)` (`api::build`) adds what is drawn under each section that reads differently. It reuses `brief_list`'s own code, now a private `Designed` type shared by both.
     - `--against <V&S>` is accepted by `check_brief`, `brief_list` and `scripts/check-brief.sh`.
3. **A through cad-mcp (`ec42fc5`).**
   - **Fixture first:** `stdio.rs::check_against_another_version_answers_with_the_delta`. It covers a brief (2.1 changed, 2 the same), the platform against v0.21 equal to `brief_delta`'s answer, and the refusal of `against` together with `rests_on`.
   - **Red observed:** the answer had no `list`.
   - **Code:** `check` takes `against` and answers `{"list": …}`. The brief case goes through `answer::brief_delta`; the design case through `build::brief_delta` on the blocking pool. The tool's description says so.
4. **C (`1786180`).** The paragraph was replaced word for word. **Red observed** first: `stdio.rs`'s pinned `DESIGNING` was updated before the server, and `a_client_is_told_how_to_design_from_a_brief` failed.

**Each sentence of C, tried against the engine before it was written:**
- "leave the brief naming the version it was written to": `briefs/proa.cad` names v0.19 and checks as it stands ("41 rest on the V&S", no open question).
- "Ask the check for the delta against the new version": `scripts/check-brief.sh briefs/proa.cad --against docs/eop/EOP-VS-PROA-001_v0.21.md` answers "12 read differently, 0 gone, 3 new, 0 read the same". cad-mcp's `check` answers the same asking (slice 3's test).
- "work through every statement it lists … change it, or say that it stands": every statement in the list is given by its line, 96 statement lines on the live brief.
- "Name the new version in the brief only when the list is done": a scratch copy of the live brief naming v0.21 (in `target/`, since removed; `briefs/` untouched) checks with no open question. Asked against v0.21 it answers "0 read differently, 0 gone, 0 new, 15 read the same; 15 sections: what rests on them stands".

All four sentences are true of the engine as built.

## The delta for the proa, v0.19 against v0.21
`scripts/check-brief.sh examples/proa/platform.cad --against docs/eop/EOP-VS-PROA-001_v0.21.md`: 302 lines, 18,795 bytes, 76 ms.

**Counts**
```
delta  ../../docs/eop/EOP-VS-PROA-001_v0.19.md, the V&S the brief names, against docs/eop/EOP-VS-PROA-001_v0.21.md
sections  12 read differently, 0 gone, 3 new, 0 read the same
```
**Reads differently** (the first twenty lines)
```
reads differently
  1  Vision
    resting on 1
      none
    modules whose capability rests on 1
      line 41  proa.beams provides "holds the ama at sailing width and folds it in, afloat": what is under it rests on its capability
    drawn under it, in platform.cad
      line 330  realise proa.beams.main-beam.twin-jointed.inner-half :by inboard-half-a inboard-half-b
      line 331  realise proa.beams.main-beam.twin-jointed.outer-half :by outboard-half-a outboard-half-b
    part files
      none
    designs to rebuild
      platform.cad
  2  Limits
    resting on 2
      line 29  define proa.hulls.main-hull :kind part :envelope 8000 mm 1100 mm 1500 mm
      line 36  define proa.hulls.ama :kind part :envelope 6000 mm 550 mm 1000 mm
      line 105  limit proa.external-envelope.length :at-most 8000 mm
      line 106  limit proa.external-envelope.width :at-most 2550 mm :when folded
      line 110  define proa.sailing-span :from main-hull.front :to ama.back
```
The sections that read differently are 1, 2, 3, 4, 4.1, 4.2, 5, 6, 7, 8, 9 and 10.

**Gone:** none (the part is not printed).

**New** (all of it)
```
new
  4.3  Hull structure and build (owner, 2026-12-05): nothing rests on it yet
  4.4  Boards and foils (owner, 2026-12-05): nothing rests on it yet
  4.5  Build and verification (owner, 2026-12-05): nothing rests on it yet
```
**Reads the same:** none (the part is not printed).

**Size through cad-mcp: 19,171 bytes.** That is `check` with `against`, where cad-mcp names both files by their absolute paths in the header line. The figure is the command's output with absolute paths, put into JSON the way cad-mcp's `text()` prints it (`{"list": …}`, indented). The equality of cad-mcp's `list` with `brief_delta`'s answer is asserted in `stdio.rs`.

## Files
- **Slice 1:**
  - `crates/cad-engine/src/conformance.rs`, `src/lib.rs`, `examples/conformance.rs`
  - `crates/cad-engine/tests/corpus_designs.rs` (new), `tests/impact.toml`
  - from the patch: `proa_brief.rs`, `proa_platform.rs`, `shared_facts.rs` (comment only), `crates/cad-mcp/tests/stdio.rs`, the cad-vocab `brief_sheets.rs`, `conceptual_brief.rs`, `realise.rs`, `crates/cad-vocab/tests/toolroom-lathe-brief.cad` (new), `examples/proa/platform.cad`, `examples/proa/proa-brief.cad` (new), `scripts/impact.py`
  - `public-api/budgets.txt`, `public-api/cad-engine.txt`
- **Slice 2:**
  - `crates/cad-vocab/src/pack/brief.rs`, `src/pack.rs`, `src/lib.rs`, `examples/check_brief.rs`, `tests/vs_delta.rs` (new)
  - `crates/cad-engine/src/build.rs`, `src/lib.rs`, `examples/brief_list.rs`, `tests/brief_delta.rs` (new), `tests/impact.toml`
  - `scripts/check-brief.sh`
  - `public-api/budgets.txt`, `cad-engine.txt`, `cad-vocab.txt`
- **Slice 3:** `crates/cad-mcp/src/answer.rs`, `src/server.rs`, `tests/stdio.rs`.
- **Slice 4:** `crates/cad-mcp/src/server.rs`, `tests/stdio.rs`.
- `receipts/inbox/cad-core-061-R1.md`.

## Tests
- **check-step on each slice, green:**
  - slice 1: 104 s, then 6 s for a comment-only change to `shared_facts.rs`
  - slice 2: 80 s
  - slice 3: 25 s
  - slice 4: 29 s
  - Each run included `proa_platform.rs` and `shared_facts.rs`, by name or within cad-engine whole. Slices 3 and 4 ran cad-mcp's whole suite.
- **check-item once, green: 128 s**
  - stages: impact map 0, check-all 87, conformance 27, demos 2, substrate-map 1, euler-catalogue 0, lexicon-appendix 3, coverage-appendix 8, fusion-appendix 0, owner-text 0, register-test 0
  - conformance: t6 53 examples, toolroom 49, proa 18, each 0 facts differ from 1.1.4
  - `git diff f78e3dd..HEAD -- conformance/ briefs/` is empty
- New tests: corpus_designs 2, vs_delta 4, brief_delta 2, stdio `check_against_…` 1. The fixture of each slice was red first.

## Deviations (with reasons)
1. **The corpus rule lives in the library** (`cad_engine::api::conformance::corpus_designs`), not in the runner example. That way the fixture can test it. The surface grew by a reviewed diff:
   - cad-engine 66 → 68 (`corpus_designs`, `build::brief_delta`)
   - cad-vocab 126 → 128 (`brief::delta`, `Delta::printed`)
   - `Delta` carries no derives: they counted as hand-written functions and nothing needs them.
   - Cluster line: cad-vocab's `pack` now contributes 19 names to `api` (past 12). They are all `api::brief`, the brief pack's one seam, already grouped by layer.
2. **A section that reads differently lists its statements as `--rests-on` gives them**, so with the sections under it. A statement resting on 4.1 appears under 4 and under 4.1 when both changed. On the proa that is 96 statement lines for 41 statements. The prompt says "as --rests-on gives them"; I kept to that and did not de-duplicate.
3. **The header line names the other version as asked:** the command uses the path as given, cad-mcp the path it resolved (absolute where given absolute).
4. **My first slice-2 check-step run was invalid.** zsh did not split a `$P2` path list, so it ran the wrong plan. It was re-run with the paths written out (80 s, green), and only that run is counted. Cost: about 105 s.

## Open questions
1. **v0.21's `4.2a`, `4.4a` and `4.4b` are not numbered headings** under the engine's existing parse, where a section number is digits joined by dots, the same parse that checks `:rests-on`.
   - Their text therefore counts as part of 4.2 and 4.4, and the delta lists 3 new sections where the finding of 2026-12-05 counted 6.
   - Nothing is lost: what changed in them shows as 4.2 or 4.4 reading differently. But no statement can rest on `4.2a` (propulsion) as the engine stands.
   - Is a trailing letter to be a section number, for `:rests-on` and for the delta alike? That is a widening of the brief's reading, so it is the owner's call.
2. **`## Revision record` is unnumbered**, so by "down to the next numbered heading" it is part of section 10's text. Every new revision entry makes 10 read differently. Should a section instead end at the next heading of its own level or higher, numbered or not?
3. The prompt's line "nothing … recorded in this item" held. Fusion 2707.1.23 remains its own item (ruling 2 on cad-core-061).

## Notes for a later session (AGENTS rule 18)
- **The delta:**
  - `brief::delta` in `crates/cad-vocab/src/pack/brief.rs`, beside `headings()`, `heading()` and `sections_of()`.
  - Its printing is `Delta::printed(&dyn Fn(&str) -> String)`. The closure gives what is drawn under a section: empty for a brief, `Designed::drawn_under` for a design.
  - `Designed` in `crates/cad-engine/src/build.rs` holds a design checked in each state. Both `brief_list` and `brief_delta` use it.
- **A brief standing by itself is no corpus design:** `corpus_designs` in `crates/cad-engine/src/conformance.rs`. The test is "checked alone, it states a product". `toolroom-lathe/brief.cad` is a library of lets, not a product, and is still a design of its corpus.
- **The proof's brief** is `examples/proa/proa-brief.cad`, on v0.19. The live `briefs/proa.cad` is read by no test, map or gate script. `impact.py` sends a path under `briefs/` nowhere.
- **For the trial** (`briefs/proa.cad` to v0.21): `scripts/check-brief.sh briefs/proa.cad --against docs/eop/EOP-VS-PROA-001_v0.21.md` gives the list. Asked of `examples/proa/platform.cad`, it also gives what is drawn, but that design stays on v0.19 as the proof.
- **zsh:** a `--paths` list in a variable is not split. Write the paths out (the cad-core-059 note still holds).

## Cleanup
- Removed: `/tmp/cc061r1-*` (proof texts and gate logs, under 1 MB) and the scratch copy `target/cc061-trial/`.
- `target/` is kept: `df -h ~` shows 474 GB free, over the 200 GB line.
- No database or worktree was used. The owner's untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak` are untouched.
