# Receipt cad-core-062: the delta's sections; the server names its build; the conduct reachable by a tool

## ID
cad-core-062. Dispatch `docs/eop/EOP-DISPATCH-CAD-T8_v0.1.md`: "Rulings on cad-core-061-R1" (1 to 3); "The trial's first turn" (2 to 4); "Owner's rulings (2026-12-06)" (1); "Finding (2026-12-06, the trial's new conversation)". Base `1de0d6c`. Commits: `32507c3` (slice 1), `79ef37c` (slice 2), `4e41c1a` (slice 3). Not pushed.

## Done
1. **Slice 1, items 1 and 2.** A section number may end in one lowercase letter on its last part (`4.2a`; `sections()` in `brief.rs`). `--rests-on 4.2` takes in `4.2a` as it takes in `4.2.1` (`under()`). A section's text ends at the next numbered heading, or the next unnumbered heading at its own level or above (`sections_of`, `hashes`). The text under such an unnumbered heading belongs to no section, so the revision record no longer reads as part of section 10.
2. **Slice 2, item 3.** `--against` answers with the counts line, then one line for each section: number and heading, how it reads, how many statements rest on it (modules included, children's included, as `--rests-on` counts) and, of a design, how many are drawn under it. `--in-full` (cad-mcp: `in_full`) gives the whole, byte for byte as before. Asked of `examples/proa/platform.cad` against v0.22 through cad-mcp, the first answer is 1,972 bytes (the test holds it under 4,096).
3. **Slice 3, items 4 to 6.**
   - `crates/cad-mcp/build.rs` reads the commit (12 characters) and whether the tracked tree was clean (untracked files do not count).
   - The server names the build in three places: the server information (`version` `0.2.0+<commit>`, `.modified` appended when not clean, and `description`), line 1 of the instructions, and the answer of the new tool `conduct`.
   - The two paragraphs of item 5 are in the conduct word for word, after "When the V&S changes ...".
   - `conduct` takes nothing and answers with `instructions()`, the one source of what a client is sent.
   - `check`, `build` and `render` (every tool whose description names a brief) begin with "Before your first use of a brief in a conversation, call `conduct` and follow it."

**Sentences of item 5 tried against the engine, before the commit.**
- I built `target/release/cad-mcp`, which is what the app's config launches, and sent it `initialize` and `conduct` over stdio.
- It named `79ef37c023aa`, tree modified, and the repository's latest commit was `79ef37c`. The two agree, so "behind" is decidable by comparing the two.
- After the slice-3 commit that same running binary would have been behind, and a rebuild names the new commit. So sentence 1 is true as built.
- Sentence 2 asks of the AI only, and the engine never writes a brief, which agrees with it. Neither sentence was reworded.

## Files
- `crates/cad-vocab/src/pack/brief.rs`, `crates/cad-vocab/tests/vs_delta.rs`, `crates/cad-vocab/examples/check_brief.rs`
- `crates/cad-engine/src/build.rs`, `crates/cad-engine/examples/brief_list.rs`, `crates/cad-engine/tests/brief_delta.rs`
- `crates/cad-mcp/build.rs` (new), `src/answer.rs`, `src/server.rs`, `tests/stdio.rs`
- `scripts/check-brief.sh`
- `public-api/cad-vocab.txt`, `cad-engine.txt`, `cad-mcp.txt`, `budgets.txt`
- Nothing under `briefs/`, `examples/` or `docs/`.

## Tests
- **Slice 1:** 3 new tests in `vs_delta.rs` (lettered section; `--rests-on` takes in the lettered section; the unnumbered heading). Red observed first (the `:rests-on "2.1a"` was refused), then green.
- **Slice 2:** 2 new in `vs_delta.rs`, one in `brief_delta.rs`, and the stdio delta test (with the under-4 KB proa check). The existing delta tests now pass `in_full`, and their expected text is unchanged. **Red was not observed first for slice 2:** I wrote the summary tests after its code. They hold the format, and the older whole-text tests held the in-full path unchanged.
- **Slice 3:** `the_server_names_its_build`, `the_conduct_is_a_tool_and_each_tool_that_reads_a_brief_sends_to_it`, the tool list at eleven, and the pinned `DESIGNING` copy with the two paragraphs. Red observed (4 failed), then green.
- **Gates:** check-step on the paths of each slice, green (123 s, 133 s, 27 s). check-item once: green, **total 138 s** (check-all 97, conformance 26). `git status` after check-item shows no tracked file changed, so no appendix or recorded fact differs.
- **Stop conditions:**
  - The live proa brief's report is unchanged by slice 1 (diff of the whole report before and after: only the timing line).
  - cad-mcp is in neither the run cache's salt nor any recorded fact, so naming the build changes none.
  - Both sentences of item 5 hold.
  - No corpus fact differs.

## Deviations (with reasons)
- **"Next heading at its own level or above"** is read for unnumbered headings only. A numbered heading of any level still ends the section above it, as it did, so `4` does not take in `4.1`'s text, and no recorded delta result moves. If the owner meant a parent to take in its children's text, that is a change to the delta's counts and wants a ruling.
- **Public surface:** the signatures `Delta::printed` (now `Option<drawn>`, `in_full`) and `brief_delta` (now `in_full`) changed, with baselines updated. The cad-mcp budget is raised 15 to 16 for the macro-generated `conduct_tool_attr` of the new tool. cad-vocab and cad-engine budgets are unchanged.
- **`a_client_is_told_...` test:** its drift guard counted two tool names in the conduct text, and the ruled paragraph says "build" as a noun, which is also the tool's name. It now counts three and asserts `check` and `render`.
- Red was not observed first for slice 2 (see Tests).

## Open questions
1. **Any commit makes the server "behind", docs and receipts included.** Sentence 1 compares commits. This receipt's own commit, or any owner edit to the V&S, makes the running server read as one commit behind though its code is identical. The designer then quits and reopens the app, and the app launches `target/release/cad-mcp`, which is rebuilt only by `cargo build --release -p cad-mcp`. **A quit and reopen brings the server up to date only if someone has rebuilt it after the latest commit.** Should the build name the commit that last touched the crates instead? That is a change to item 4's text, so I did not make it.
2. `docs/zed-context-server.md` still says "Ten tools" and lacks `conduct` and `in_full`. It was outside this item's paths; it is the execution layer's file.
3. The proa delta against v0.22 says 4.2a to 4.5 are new, so no statement of the live brief rests on them yet. Section 10 now reads differently only through v0.22's own edits, not through the revision record.

## The proa's delta, v0.19 against v0.22, as now printed (whole)
`scripts/check-brief.sh examples/proa/platform.cad --against docs/eop/EOP-VS-PROA-001_v0.22.md`
(`--in-full` adds the per-section lists; the design's proof stays on v0.19.)

```
delta  ../../docs/eop/EOP-VS-PROA-001_v0.19.md, the V&S the brief names, against docs/eop/EOP-VS-PROA-001_v0.22.md
sections  12 read differently, 0 gone, 6 new, 0 read the same
  1  Vision: reads differently, 1 statement rests on it, 2 drawn under it
  2  Limits: reads differently, 6 statements rest on it, 4 drawn under it
  3  Structure: reads differently, 9 statements rest on it, 6 drawn under it
  4  What moves, and the states: reads differently, 34 statements rest on it, 19 drawn under it
  4.1  The beam and its fold (owner, 2026-11-17; revised 2026-12-03 and 2026-12-05): reads differently, 21 statements rest on it, 12 drawn under it
  4.2  The beam joint: draughting brief (owner, 2026-12-03; revised 2026-12-05): reads differently, 22 statements rest on it, 13 drawn under it
  4.2a  Propulsion and power (owner, 2026-12-05): new, 0 statements rest on it, 0 drawn under it
  4.3  Hull structure and build (owner, 2026-12-05): new, 0 statements rest on it, 0 drawn under it
  4.4  Boards and foils (owner, 2026-12-05): new, 0 statements rest on it, 0 drawn under it
  4.4a  Steering (owner, 2026-12-05 22:31Z): new, 0 statements rest on it, 0 drawn under it
  4.4b  Storm survival: raft mode (owner, 2026-12-05 22:36Z): new, 0 statements rest on it, 0 drawn under it
  4.5  Build and verification (owner, 2026-12-05): new, 0 statements rest on it, 0 drawn under it
  5  Ruled choices: reads differently, 2 statements rest on it, 0 drawn under it
  6  Requirements: reads differently, 1 statement rests on it, 2 drawn under it
  7  Guidance: reads differently, 0 statements rest on it, 0 drawn under it
  8  Load cases: reads differently, 0 statements rest on it, 0 drawn under it
  9  Reference design: reads differently, 0 statements rest on it, 0 drawn under it
  10  Open questions: reads differently, 0 statements rest on it, 0 drawn under it
a section's statements: ask for them by the section (rests_on, --rests-on); the whole delta: in_full, --in-full
```

## The server's build line and `conduct`'s answer, as a client sees them
Server information, from `initialize` against the rebuilt binary (`target/release/cad-mcp`, built from `4e41c1a`, clean):

```
{"name": "cad-mcp", "version": "0.2.0+4e41c1a0c1dc", "description": "Build: commit 4e41c1a0c1dc, tree clean."}
```

`conduct` (id 2), the text of its answer, equal to the `instructions` of `initialize` (checked by the test and by hand):

```
Build: commit 4e41c1a0c1dc, tree clean.

Tools over .cad source files, which they never write. Call vocabulary first to learn the words and outline first on any design, then check, build, interfaces, bom, queries and legal_moves with a file path; inspect reads a STEP file; export writes the design to the file named by to, and render draws a sheet or a view as a PNG, or one of a brief's sheets as SVG.

DESIGNING FROM A BRIEF, IN CONVERSATION WITH A DESIGNER

The product's own Vision & Scope (prose) is the bible. You never change a
figure in it. The designer rules; a ruling goes into its revision record,
and the brief follows.

This server checks a brief and draws it; it never writes the brief's file.
You edit the brief's file yourself, with your own file tools.

First reading. Given a V&S and no brief, write briefs/<product>.cad: the
product, naming its V&S (:vision-and-scope); its states; the capabilities
its intent needs, each a module that :provides one; under them its
assemblies and parts as boxes; its named connections; alternatives where a
private choice is open, and a connection :considered where an interface is.
Every statement but the product's says where it comes from: :rests-on
"<sections of the V&S>", or what it holds chosen (:chosen "<what and why>";
on choose, its :because), or both. A figure not known is `?`. Never a
figure without one of these. Then check the brief, show a sheet, and list
back what is open and what you chose.

Each turn after that:
1. Say the designer's intent back as the statements you will change.
2. Edit the brief. Check it.
3. Report what changed in the verdicts, in plain words, with the figures.
4. Show the sheet where the change is seen (render, by the sheet's name).
5. Say anything you chose that the designer did not say.

When the V&S changes, leave the brief naming the version it was written
to. Ask the check for the delta against the new version, and work
through every statement it lists with the designer: change it, or say
that it stands. Name the new version in the brief only when the list is
done.

Before a first reading or a delta, compare the build this server names
with the repository's latest commit. If the server is behind, say so and
stop: the designer quits and reopens the app to bring it up to date.

Where a V&S disagrees with itself, say where, and have it corrected
before any statement of the brief is moved.

A limit not met is a finding, not an error: report it and by how much. Do
not move a figure to make a limit met. Where the structure itself is
undecided, keep the alternatives side by side; choose one only when the
designer does, with the designer's reason. Use the designer's names for
things. Ask when a valid brief needs something only the designer knows.
```

## Notes for a later session (AGENTS rule 18)
- **`build.rs` of cad-mcp:** the commit and tree flag are fixed when the build script runs. It re-runs on `.git/HEAD`, `.git/refs/heads`, `packed-refs`, `Cargo.toml`/`Cargo.lock`, and each crate's `src` and `Cargo.toml`; it never watches `target/` (a stray `crates/cad-mcp/target` exists). An edit outside those (a doc, a test) leaves a stale "clean" until the next real rebuild.
- **The app runs `target/release/cad-mcp`** (`claude_desktop_config.json`). To bring it to the latest commit: commit, `cargo build --release -p cad-mcp`, quit and reopen the app.
- **Section numbers:** a letter is allowed only on the last part (`4.2a`, not `4a.2` or `4.2ab`).
- **A design's delta** counts the lines drawn under a section through `Designed::lines_under` (`cad-engine/src/build.rs`), the same data `drawn_under` prints.
- The tests' `DESIGNING` copy in `stdio.rs` is the pinned conduct; change both together.

## Cleanup
- Removed: `/tmp/cc062-*` scratch (under 1 MB). `target/` kept: `df -h ~` shows 475 GB free, over the 200 GB line. No database, fuzz run or worktree. The owner's untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak` are untouched.
