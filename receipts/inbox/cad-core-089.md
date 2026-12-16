## ID
cad-core-089: three faults found in use. Dispatch T9: "The proa's domain, first cut in the app" (finding 1), "Finding 3, from the app", and "Rulings on cad-core-085" (OQ1, OQ2, OQ3 and the deviation). All five items built as ruled, in four slices, one commit each. check-item passed on this item's own run (156 s). Pushed to origin/main after the receipt commit (rule 19).

## Done
For each slice I wrote the fixture first and watched it fail, then made it pass. check-step was green on each slice, run on that slice's paths, given one by one.

1. **66076c9. Item 1: a requirement is matched by its verb, path, condition and state.**
   - A requirement's key is now its verb, its subject under the root, its conditions (`locked-to`, `clear-of`, `bears-on`, each with its node under the root) and its state (`:when`).
   - A design's further requirement of the same thing in another state, or under another condition, is listed as the design's own. The domain's requirement, where the design has none like it, is listed as left out. Neither is a departure.
   - Within one key, what is compared is unchanged: the gap (`:by`, where a `?` is the design's to give) and `:needs`.
   - Limits are matched as before, by measure, with the state compared within it. See open question 1.
   - Fixtures, on cad-core-080's kit:
     - The kit requires the float locked to the hull when sailing. The raft keeps that and adds that the float is clear of the hull when folded. Before the fix this read as a departure ("here, also clear of …"); after, it is the design's own.
     - A second test moves the requirement into another state, then puts it under another condition in the same state. Each reads as one left out and one its own.
2. **b47afb5. Item 2: `conduct` called first lists the domains of the repository the server was built from.**
   - Before any path has fixed the project, `conduct` lists the domains of `CAD_MCP_REPO` (the build's repository, which "behind its source" already reads) and names that repository in its heading.
   - Once a path has fixed the project, it lists that project's domains under `DOMAINS IN THIS PROJECT`, as before.
   - The server holds no current domain and writes nothing.
   - Where the build ran outside a repository, or that repository is gone, it falls back to the old base (the working directory's project) under the old heading.
   - The `conduct` tool's description gains one clause saying this. DESIGNING is untouched.
   - Fixture, over stdio, on a scratch repository: the server is started in a temp directory that is not the project, and its build repository is named as a scratch kit project. Before the fix, `conduct` said `none`; after, it lists kit v1 and v2. A `check` of an absolute path in a second scratch project then moves the list to that project. The scratch repository's files are compared byte for byte after the calls: none is written.
3. **22d3de5. Items 3 and 4: no test reads `briefs/`; one scan for a domain's designs.**
   - Item 3:
     - `a_brief_naming_no_domain_is_printed_as_before` no longer reads `briefs/toolroom-lathe.cad`. The lathe's copy beside the tests (`crates/cad-vocab/tests/toolroom-lathe-brief.cad`) was already in its list. `briefs/proa.cad` had been taken out in cad-core-085.
     - A new test, `no_test_names_a_file_under_briefs_or_domains`, takes the names in `briefs/` and `domains/` from the directory listing alone, never opening a file. It fails if any line of code under `crates/*/tests/**/*.rs` names one of them; comment lines are skipped. It was red on the lathe line before the fix.
     - The stdio tests of `conduct` that listed whatever the owner's `domains/` held now name a scratch build repository instead (slice 2).
   - Item 4:
     - `api::brief::domain::designs_made_from(domain, root, lexicon)` is the one scan, used by the server's `domain` and `check` and by the check-brief example. It returns each design by its path from the root, checked, with the version of the domain it names, checked.
     - The server's `cad_files`, `one_domain` and `designs_made_from`, and the example's copy, are gone.
     - Each caller still finds the root its own way, as before: the server by `.git` else `Cargo.toml`; the example by `.git` else the working directory.
     - cad-vocab's budget is now 121, with its reason on the budget line. The ratchet is green.
4. **5dc7576. Item 5: the `--in-full` "gone" list.**
   - Where a gone section is the design's own part of the V&S (named on its product line), each statement naming no section is listed under it as left resting on nothing that exists.
   - Fixture, on cad-core-080's raft (own part 2, its limit resting on 1.1): with 2 gone, the list was `none` before the fix. After, it lists the 14 unsectioned statements by line, and not the limit. 2.1 still lists none. A design with no own part still lists none.

### Each new line as the engine prints it
- Item 1, in a design's domain section. A requirement's entry now carries its condition and state, where it has them. One with neither (`require raft.hulls.hull`) prints as before.
  - `  its own    require raft.beams.float clear of raft.hulls.hull when folded`
  - `  left out   require raft.beams.float locked to raft.hulls.hull when sailing: the domain's; this design has none`
- Item 2, `conduct`, called before any path:
  - `DOMAINS IN THE REPOSITORY THIS SERVER WAS BUILT FROM, /Users/adamtc007/dev/cad-engine (no path has fixed the project yet)`
  - After it come the lines as before (`  proa  domains/proa_v1.cad, the latest`).
- Item 5, `--against <V&S> --in-full`, under a gone section that is the design's own part:
  - `      line 2  define raft.sailing :kind state` (one such line for each statement naming no section; the form is the existing one)

### The two proa designs' domain sections, before and after item 1 (read from copies under /tmp, never written)
The domain requires only `proa.ama.ama :needs trials`. Both designs add `:locked-to` the main hull `:when sailing` and `:clear-of` it `:when folded`.

`briefs/proa.cad` (the 39 footer):
- Before:
  - `domain  proa (../domains/proa_v1.cad): 20 of its 24 kinds here, 4 left out, 41 this design's own, 4 depart`
  - `  limits and requirements: 3 of its 4 here, 1 left out, 6 this design's own`
  - `  its own    limit proa.external-envelope.width, require proa.beam.pod-beam, require proa.skeleton.spine, require proa.lateral-plane.dagger-rudder, require proa.foils.lifting-foil, require proa.foils`
  - `  departs    proa.ama.ama: here, also locked to proa.main-hull.main-hull when sailing and clear of proa.main-hull.main-hull when folded; the domain's has none like it`
- After:
  - `domain  proa (../domains/proa_v1.cad): 20 of its 24 kinds here, 4 left out, 41 this design's own, 3 depart`
  - `  limits and requirements: 3 of its 4 here, 1 left out, 8 this design's own`
  - `  its own    limit proa.external-envelope.width, require proa.ama.ama locked to proa.main-hull.main-hull when sailing, require proa.ama.ama clear of proa.main-hull.main-hull when folded, require proa.beam.pod-beam, require proa.skeleton.spine, require proa.lateral-plane.dagger-rudder, require proa.foils.lifting-foil, require proa.foils`
  - The `proa.ama.ama` departure is gone.
- The three other departures are unchanged: `beam-root`, `ama-root` and `ama-side-shrouds`, each against the domain's single beam.

`briefs/proa-20.cad` (the 20 footer):
- Before:
  - `domain  proa (../domains/proa_v1.cad): 21 of its 24 kinds here, 3 left out, 43 this design's own, 4 depart`
  - `  limits and requirements: 4 of its 4 here, 0 left out, 6 this design's own`
  - `  its own    limit proa-20.external-envelope.width, require proa-20.beam.pod-beam, require proa-20.skeleton.spine, require proa-20.lateral-plane.dagger-rudder, require proa-20.foils.layout, require proa-20.foils`
  - `  departs    proa-20.ama.ama: here, also locked to proa-20.main-hull.main-hull when sailing and clear of proa-20.main-hull.main-hull when folded; the domain's has none like it`
- After:
  - `domain  proa (../domains/proa_v1.cad): 21 of its 24 kinds here, 3 left out, 43 this design's own, 3 depart`
  - `  limits and requirements: 4 of its 4 here, 0 left out, 8 this design's own`
  - `  its own    limit proa-20.external-envelope.width, require proa-20.ama.ama locked to proa-20.main-hull.main-hull when sailing, require proa-20.ama.ama clear of proa-20.main-hull.main-hull when folded, require proa-20.beam.pod-beam, require proa-20.skeleton.spine, require proa-20.lateral-plane.dagger-rudder, require proa-20.foils.layout, require proa-20.foils`
  - The `proa-20.ama.ama` departure is gone.

No other line of either report changed. Their `--rests-on nothing` and `--chosen` lists are the same, as are the domain's own report and its `--rests-on 27` and `--rests-on 11`, after every slice.

### Stop conditions: none met
- The frozen briefs read byte for byte as before after every slice: `examples/proa/proa-brief.cad` and the lathe's brief beside the tests, each with its report, `--rests-on nothing` and `--chosen`, compared from copies.
- Item 2 needed no current domain and no file written.
- Recorded facts: see Tests.

## Files
- crates/cad-vocab/src/brief/domain.rs (item 1's key; `designs_made_from`, `cad_files`, `family`)
- crates/cad-vocab/src/brief/print.rs (item 5)
- crates/cad-vocab/src/lib.rs (the re-export)
- crates/cad-vocab/examples/check_brief.rs (uses the one scan)
- crates/cad-vocab/tests/brief_domain.rs
- crates/cad-mcp/src/server.rs (`Paths::built`, `Paths::listed`, `CadServer::built_in` behind `test-fixtures`; the scan removed)
- crates/cad-mcp/Cargo.toml (the `test-fixtures` feature, and the self dev-dependency that turns it on)
- Cargo.lock (that dev-dependency)
- crates/cad-mcp/tests/stdio.rs
- public-api/budgets.txt, public-api/cad-vocab.txt
- receipts/inbox/cad-core-089.md

## Tests
- check-step was green on each of the four slices, run on each slice's paths one by one: 133 s, 32 s, 127 s and 137 s. The ratchet was run with slice 3 and is green.
- `scripts/check-item.sh`, once, before this receipt: **green, 156 s total**.
  - Stages: check-all 115 s, conformance 26 s, demos 2 s, the appendices' `--check` (lexicon 3 s, coverage 8 s, others under 1 s), owner-text 0 s, register-test 0 s.
  - Tests: 1,314 passed, 0 failed, 63 ignored (the ignored are the exit-tier tests).
  - Conformance: 0 facts differ (t6 53 examples, toolroom 49, proa 18).
- Not run: check-exit, since this item is not an exit.

## Deviations (with reasons)
1. **Existing tests' expectations changed by item 1 (brief_domain.rs, three tests).** These are the ruling's direct consequence: a requirement in another state than the domain's is now left out and the design's own, not a departure.
   - `limits_and_requirements_are_compared_as_kinds_are`: 4 depart became 3. The domain's float requirement is left out, and the raft's (when folded) is its own.
   - `a_question_mark_in_a_domains_limit_or_requirement_is_the_designs_to_give`: "2 of its 2" became "3 of its 3", the two float requirements now being two keys. A design without the clear-of requirement now shows it as left out, not as a departure.
   - `a_design_that_leaves_a_module_out_and_adds_its_own_is_reported_so`: the left-out requirement's entry now carries its condition and state.
2. **Existing stdio tests changed by item 2.**
   - `conduct_lists_the_projects_domains` used to rely on the working directory. It now fixes the project with a `check` of an absolute path first, as item 2 requires.
   - `the_conduct_is_a_tool_…` and `conduct_says_the_shape_a_products_vs_takes` used to list the owner's `domains/` through `conduct`. They now name an empty scratch build repository (item 3). The first now asserts the whole heading and the `none` line.
3. **New: a `test-fixtures` feature on cad-mcp, with `CadServer::built_in(repo)`.** The stdio test needs a scratch repository as "the repository the server was built from". That repository is compile-time (`CAD_MCP_REPO`), and the alternative, a runtime environment variable, would be a knob nobody ruled. The constructor is outside the default-feature surface: the ratchet's baseline and cad-mcp's 17 are unchanged. Rule 14 provides for a fixture behind `test-fixtures`.
4. **The heading when no path has fixed the project.** The item says to "say which project it is listing". I name the repository in the heading itself rather than adding a line under it, so the listed lines keep their form.
5. **`family` is still written twice.** cad-mcp keeps its own for `conduct`'s domain list (`domains_in`), which is not the designs scan. cad-vocab's copy is private to the scan.

## Open questions
1. **Limits.** The ruling says a requirement is matched "as a limit is by its measure and state". As built (cad-core-080), a limit is matched by its measure alone; its state is compared within the match. So a design's further limit on the domain's measure in another state still reads as a departure ("here, also at most … when …"). Should a limit's state join its key, as a requirement's now does? No proa design meets this today: every limit either matches the domain's state or measures something the domain does not.
2. **A build outside a repository.** With no path fixed and no build repository, `conduct` falls back to the working directory's project under the old heading, which does not say whose domains they are. Should it say so, or list none?

## R/T
Open questions raised: 2 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Notes for a later session
- A requirement's key is now its verb, its path, its conditions and its state (`Key` in domain.rs). `statements` counts keys, not paths, so two requirements at one path are counted twice.
- `conduct`'s list before any path comes from `Paths::built`. Tests name it with `CadServer::built_in` (cad-mcp, `test-fixtures`). No test may list the real repository's `domains/`.
- The designs scan is `api::brief::domain::designs_made_from`, the only file-reading function in api::brief. The caller finds the root.
- `no_test_names_a_file_under_briefs_or_domains` (brief_domain.rs) guards rule 20 (i) for tests.

## Cleanup
- Removed: /tmp/cad-core-089, this session's scratch (the copies of the owner's briefs, the domain and the V&S, the before and after reports, the gate log), about 1 MB.
- The tests remove their own scratch projects.
- `target/` is kept: 435 GB free, over the 200 GB line.
- No databases were touched. No owner's file was written.
