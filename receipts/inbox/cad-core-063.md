# Receipt cad-core-063: the server says itself whether it is behind

## ID
cad-core-063. Dispatch `docs/eop/EOP-DISPATCH-CAD-T8_v0.1.md`, "Rulings on cad-core-062" (points 2 and 5). Base `a998497`. One slice, one commit: `be94df3`. Not pushed.

## Done
1. **`conduct` says how the running server stands, when it is called**, on the line under the build line: `The running server: <standing>.` One of four:
   - **`a newer build is on disk: quit and reopen the app`**: the server's own file (`std::env::current_exe()`) was modified after the server started. The start is taken when the server is made (`CadServer::with_cwd`, which `new` calls).
   - **`behind its source: rebuild, then quit and reopen the app`**: `git -C <repo> rev-list -1 <built>..HEAD -- crates/` names a commit. That is a commit under `crates/` reachable from the head and not from the build's commit, so later than it and not an ancestor of it. A commit touching nothing under `crates/` is never listed.
   - **`current`**: neither of the above.
   - **`cannot tell: <why>`**: git is not found, the repository is gone, the path is no repository (git's own first line of stderr), the build ran outside a repository, the build names no commit, or the server's own file cannot be read. It is an answer, not an error, so `conduct` still answers in full.
   - A newer build on disk is said first, since reopening the app is the step either way.
   - The repository is the one the build ran in. `build.rs` now also emits `CAD_MCP_REPO` (`git rev-parse --show-toplevel`; empty outside a repository).
   - Git is run with `GIT_OPTIONAL_LOCKS=0` and stdin closed. It only reads history and takes no lock.
2. **The paragraph** "Before a first reading or a delta, compare the build ..." is replaced word for word by the ruled text, in `DESIGNING` (server.rs) and in the pinned copy (stdio.rs).
3. **`docs/zed-context-server.md`** says "Twelve tools". It gains rows for `conduct` and `inspect`. It names `check`'s inputs (`profile`, `rests_on`, `chosen`, `against`, `in_full`) and the brief's answers, and `render` on a brief's sheet.
4. **The `conduct` tool's description** says it answers with the build and how the server stands.

**Item 2's sentences tried against the engine as built**, before the commit, on `target/release/cad-mcp` (what the app launches), driven over stdio:
- Sentence 1, "call `conduct` and read what it says of the build": `conduct` says it on line 2.
- Sentence 2: the three phrases it quotes ("a newer build is on disk", "behind its source") are the very words `conduct` says. "say so and stop until the designer has done what it says" asks something of the AI only.
- All three were made to happen on the real binary (below). No sentence was reworded.

## Files
- `crates/cad-mcp/build.rs`
- `crates/cad-mcp/src/server.rs` (with its unit tests)
- `crates/cad-mcp/tests/stdio.rs`
- `docs/zed-context-server.md`
- Nothing else. No public surface changed: the ratchet was green with no baseline touched.

## Tests
- **Fixtures first, red observed.** I added four unit tests in `server.rs` against a stub `standing()` that always answered `current`. Three failed, as they should:
  - `a_build_written_since_the_server_started_is_newer_on_disk`
  - `only_a_later_commit_under_crates_leaves_it_behind`
  - `with_no_repository_or_no_git_it_cannot_tell_and_says_why`

  The fourth, `conduct_says_how_it_stands_under_the_build`, pins the four lines' wording. It passed at once, because the wording was written with the stub. Then I wrote the comparison, and all four went green.
- **What the fixtures use.**
  - A scratch git repository in the temp directory: commits to `crates/…`, `receipts/…`, `docs/…`. It never reads this repository's history.
  - A scratch file standing for the binary, with the start set one second before and one second after it was written.
  - A path that does not exist, an empty path, a plain directory, `/nonexistent/git`, and the commit `unknown`.
- **stdio.rs.**
  - The pinned `DESIGNING` has the new paragraph.
  - `the_conduct_is_a_tool_…` now holds that `conduct` is the instructions with one line added under the build, and that the line is one of the four.
  - `a_client_is_told_…` counts four tool names in the text (`conduct` is now named) and asserts check, render and conduct.
  - `it_lists_exactly_its_eleven_tools` is renamed `…_twelve_tools`. It already listed twelve.
  - These edits were made after the unit tests went green and were not seen red first.
- **The four cases on the real release binary**, as a client sees them (`conduct`'s lines 1 and 2, with round-trip times):
  - Started, built from the modified tree at `a998497`: `current` (10 ms).
  - Same running server, after the slice's commit `be94df3` (which touches `crates/`): `behind its source` (9 ms).
  - Same running server, after `cargo build --release -p cad-mcp`: `a newer build is on disk` (0 ms).
  - `PATH=/nonexistent`: `cannot tell` (1 ms).
  - The rebuilt binary started fresh at `be94df3`: `current` (9 ms).
  - **Speed:** at most 10 ms, against the 250 ms limit.
- **Gates.**
  - check-step on the four paths: green (32 s). Run again, `&&`-gated, for the commit: green.
  - check-item once: green, **total 99 s** (check-all 70, conformance 26; `0 facts differ`).
  - `git status` after check-item shows no tracked file changed, so no recorded fact or appendix differs.
- **Stop conditions:**
  - The server writes nothing and runs only `git rev-list`.
  - `conduct` answers in 10 ms or less.
  - Both sentences of item 2 hold.
  - No corpus fact differs.

## Deviations (with reasons)
- **Where the fixtures sit.** The comparison's fixtures are unit tests in `server.rs`, not in `tests/stdio.rs`. The comparison is crate-private. Reaching it from an integration test would put it, or a constructor taking a repository, on the public surface and grow the ratchet. stdio.rs holds the line's form over the wire.
- **Only `conduct` says how the server stands.** The `initialize` instructions keep only the build line, as before. They are fixed at connection, and item 1 asks it of `conduct` "when it is called". So `conduct` and `instructions` are no longer byte-equal. They differ by that one line.
- **The pinned-wording test and the stdio edits** were not observed red (see Tests).

## Open questions
1. **A build from a modified tree** is compared by its commit alone. Uncommitted edits under `crates/` that were later committed read as behind, which they are. Edits never committed are not seen. Nothing in the item asks for more.
2. **The app now running** (if it is still the cad-core-062 binary) has the old conduct and says nothing about how it stands. `target/release/cad-mcp` is built from `be94df3`. This receipt's commit touches only `receipts/`, so once the app is quit and reopened it will read `current`.

## The build lines as a client sees them
Line 1 is the build, line 2 how it stands. The rest of the answer is the instructions (tools, then the conduct with the new paragraph).

```
Build: commit a998497f3dbc, tree modified.
The running server: current.
```
```
Build: commit a998497f3dbc, tree modified.
The running server: behind its source: rebuild, then quit and reopen the app.
```
```
Build: commit a998497f3dbc, tree modified.
The running server: a newer build is on disk: quit and reopen the app.
```
```
Build: commit a998497f3dbc, tree modified.
The running server: cannot tell: git is not to be found: No such file or directory (os error 2).
```
Other reasons for "cannot tell", from the code:
- `no repository at <path>`
- `the server was built outside a repository`
- `the build names no commit`
- `git, in <repo>: <git's first line, e.g. fatal: not a git repository …>`
- `the server's own file <path> is not read: <error>`

## Notes for a later session (AGENTS rule 18)
- **The repository is fixed when the binary is built** (`CAD_MCP_REPO`, from `build.rs`). Moving the checkout makes the server answer `cannot tell: no repository at …` until it is rebuilt.
- **"Newer on disk"** compares the mtime of `current_exe()` with the time the first `CadServer` was made (`STARTED`, a `OnceLock`). Cargo replaces `target/release/cad-mcp` on every real rebuild, which moves the mtime. A no-op `cargo build` does not.
- **The paragraph and the four phrases are pinned together.** `Standing::said` in server.rs and the paragraph in `DESIGNING` quote each other's words. Change both, and stdio.rs's `DESIGNING` copy, together.
- **The drift-guard count** in `a_client_is_told_…` is now 4 (check, render, conduct, and "build" as a noun).

## Cleanup
- Removed: `/tmp/cc063` (the stdio driver, logs; under 1 MB). The unit tests remove their own `cad-mcp-063-*` scratch directories.
- `target/` kept: `df -h ~` shows 476 GB free, over the 200 GB line.
- No database, fuzz run or worktree.
- The owner's untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak` are untouched.
