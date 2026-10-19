# cad-mcp-001

## ID
cad-mcp-001 · branch `main` · HEAD `120bbbd` (code; this receipt is uncommitted in the worktree) · pushed: no · parent: EOP-DISPATCH-CAD-T1 item T1.4, tranche T1.
First step done as given: the gate passed and `dce97dd` committed ("cad-engine: rulings on cad-vocab-002; T1.3 closed; receipt filed"). One commit per numbered step, each on a green gate: step 1 `665a2a7`, step 2 `a935dba`, step 3 `04e0c45`, step 4 `120bbbd`.

## Done
1. Housekeeping (rulings 1 and 4): the Python emitter and its golden test moved to `cad-freecad` (`body_to_python`); `cad-lower` is the typed model plus `lower` and names no kernel. `Value::Solid` carries the `NodeId` of the feature that made it, and `:as` binds that identity. The rule-8 scan is a test (`cad-freecad/tests/rule8.rs`): `cad-freecad` is the only crate naming the kernel outside comments, in identifiers and strings.
2. The execution loop (ruling 5), new crate `cad-engine`: `build(source) -> Outcome` checks, lowers, executes, records the kernel's counts per feature on the board, and re-checks with them; a `NeedsRehearsal` feature becomes `Built` when the kernel reports it; a prediction/fact mismatch is `Failure::Mismatch` naming the feature; `legal_moves` at the end cursor is part of the Outcome.
3. MCP server, new crate `cad-mcp` (lib with `pub mod api;` plus a stdio binary) on `rmcp` 3.5.1, pinned `=3.5.1`: `vocabulary(domain?)`, `check(path)`, `build(path)`, `legal_moves(path, cursor?)`. No tool writes a source file (the kernel's files go to a scratch directory under the system temp dir, removed after the build).
4. Zed wiring: `docs/zed-context-server.md` (entry, build command, walk-through). **Zed itself was not run against it** (Tests, Deviation 9).

## Files
- Step 1: `crates/cad-freecad/src/{emit,lib}.rs`, `tests/{emit,rule8}.rs`, `tests/golden/plate.py` (moved); `crates/cad-lower/src/{lib,model,lower}.rs`; `crates/cad-vocab/src/check.rs`
- Step 2: `crates/cad-engine/` (new: `src/{lib,kernel,outcome,build}.rs`, `tests/engine.rs`); `crates/cad-vocab/src/{check,problem,lib}.rs` (`Known`, `check_with`, `Report.settled`, `Problem::is_error`); `crates/cad-board/src/board.rs` (`label`); `crates/cad-freecad/src/{counts,run}.rs`
- Step 3: `crates/cad-mcp/{Cargo.toml,src/{lib,main,server,answer}.rs,tests/stdio.rs}`; `crates/cad-vocab/src/{lexicon.rs,lexicon.dsl}` (`:domain` on every word, `Vocab.domain`); `crates/cad-board/src/{board,ledger}.rs` (`Board::sketch_dof`, `SketchDof::counts`); root `Cargo.toml` (`rmcp`, `schemars`, `serde`, `serde_json`, `tokio`, `cad-mcp`); `Cargo.lock`
- Step 4: `docs/zed-context-server.md`; `crates/cad-mcp/src/server.rs` (server name and instructions)

## Tests
- `scripts/check-all.sh` exited 0 (`check-all: green`) for every commit, `&&`-chained: fmt, clippy `-D warnings`, debug and release.
- At HEAD, debug (the gate runs release alike): cad-board 71; cad-vocab 122 (unit + integration); cad-lower 10; cad-freecad 17 (unit, emit, rule8, from_source, rehearsal, roundtrip); cad-engine 8; cad-mcp 11; 239 in the workspace, 0 failed, 0 ignored.
- Step 2 (`cad-engine/tests/engine.rs`): the plate's Outcome has `unpredicted` 0, status `Built`, features predicted and kernel-agreed; a multi-profile pad onto an existing solid (the BOSS case) is `Settled` by the kernel — Lug (18,27,13,15,1,0) — and the pocket after it is then legal and predicted (20,30,14,18,1,1), kernel-confirmed; a deliberately wrong prediction (stand-in kernel) fails with `Mismatch` naming the feature; a kernel that does not run, a sketch the kernel finds free, and a source with errors (never reaches the kernel) are each typed failures; only refusals that rest on a gap are retried.
- Step 3 (`cad-mcp/tests/stdio.rs`): a JSON-RPC client over an in-process duplex stream does the `initialize` handshake and `tools/call`. Asserted on `examples/plate.cad`: the four tools and no others are listed; `vocabulary` serves 10 words each with signature, gloss, example and domain, and filters by domain; `check` is clean, `Outline` and `Bore` at DoF 0 (`Balanced`); a bare-number source gives the diagnostic at line 3, column 3; `legal_moves` at the end is `sketch` only, after `Outline` is `pad` without `pocket` or `fillet`, at `start` is `sketch`; a missing file and an unknown cursor are errors; no tool changes the bytes of the source; `build` is `built`, volume 7214.6018 (8000 − 250π to 1e-3), bbox 40 × 20 × 10, `unpredicted` 0, one valid solid, kernel version 1.1.4, `Hole` (genus 1) predicted; a source with errors fails with the `check` failure and the diagnostics.
- Mutation check (red proven): `check` reporting `ok` always fails 1 test; `vocabulary` ignoring its domain filter fails 1; both restored byte-identical. The rule-8 scan caught my own `freecad_version` field and a tool description in `cad-mcp` before commit (Deviation 5).
- **Smoke test of the exact command in the doc:** `/bin/sh -c 'cd "$HOME/dev/cad-engine" && exec target/release/cad-mcp'` started from `/` with a Python JSON-RPC client over real pipes: server `cad-mcp`/`rmcp`; `vocabulary` 10 words; `check` ok with `Outline` 0 and `Bore` 0; `build` `built`, 7214.6018, [40, 20, 10], unpredicted 0, kernel 1.1.4.
- **Zed walk-through: not done.** Zed 1.24.3 is installed at `/Applications/Zed.app` and `/usr/local/bin/zed`, but this session cannot drive its Agent panel, and I did not edit the owner's `~/.config/zed/settings.json`. So the claim "`vocabulary` and `check` answer from a real Zed session" is **unverified**; only the stdio smoke test above stands in for it. The exit rehearsal needs the owner (or a session with GUI access) to add the entry from the doc and run the two calls.
- No review rounds run.

## Deviations
1. **The prompt's expectation that `legal_moves` at the end of the plate includes `pocket` is false for `plate.cad`:** both sketches are consumed by then, so only `sketch` is legal. I tested that, and tested a plate plus a free `spare` sketch (pocket and pad legal, fillet excluded); the `legal_moves` tool test asserts the real plate (`sketch`) and the cursor after `Outline` (`pad`).
2. **`legal_moves` (the tool) answers from `check`, not `build`:** no kernel run; so a `NeedsRehearsal` feature blocks what follows until `build` settles it (the `build` answer carries the settled `legal_moves`). Reason: the table says it needs the kernel "only for realised-state preconditions", and a check is quick.
3. **`cursor` is a label, `start` or `end`,** not a number: `Board` cursors are positions in a history and the labels are what the agent sees. Default `end`.
4. **New dependencies besides `rmcp`:** `tokio` (rmcp's runtime; `#[tokio::main]`, `spawn_blocking` for the kernel run, the tests' duplex), `serde`, `serde_json` (tool parameters and structured answers), `schemars` 1.0 (the `Parameters` schemas, the version rmcp itself uses). `rmcp` is `default-features = false`, features `server`, `macros`, `transport-io`. All resolved through the workspace table.
5. **The `build` field is `kernel_version`, not `freecad_version`,** and tool descriptions say "the kernel": the rule-8 scan refuses the kernel's name in strings outside `cad-freecad`.
6. **`:domain` is a new lexicon slot** (`sketch` or `feature`; default `general`), and `Vocab` carries it, so `vocabulary(domain?)` has something to filter on. `Board::sketch_dof` and `SketchDof::counts` are new read accessors for the per-sketch DoF.
7. **The entry in `context_servers` uses `/bin/sh -c 'cd … && exec …'` for the cwd:** I believe Zed's `command` has a path, args and env but no working-directory field; I did not check Zed's schema in this session (Open question 1).
8. **A scratch directory per `build`** (`$TMPDIR/cad-mcp-<pid>-<n>`) holds the kernel's output and is removed. The source tree is not written.
9. **Step 4's verification is partial** (Tests, "Zed walk-through: not done").
10. Receipt directory: `receipts/inbox/` as the earlier receipts, not `docs/eop/receipts/inbox/` as AGENTS.md rule 2 says (that path does not exist in this worktree).
11. Tests were written with the code (convention); red is proven by the mutations above.

## Open questions
1. Does Zed's `context_servers` entry take a working directory? If it does, the `sh -c cd` wrapper can go; if not, should paths in the tools be resolved against the file's own project root rather than the server's cwd?
2. Should `legal_moves` also run the loop (a kernel run) so its answer includes what the kernel settles, or stay a check-only tool and leave that to `build`?
3. `inspect`, `render` and `export` are in the V&S table but not in T1.4; which tranche item builds them?
4. `check` reports the sketch ledger, not the solver's DoF (no kernel); should it also say, after `build`, the solver's figure (`solver_dof`) beside the ledger's?
5. Who runs the Zed walk-through for the T1 exit rehearsal, given that it needs the GUI?

## R/T
Open questions raised: 5 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0 · tranche T1 running total: 32 open questions, 0 halts.

## INV
Not applicable: T1.4 touches neither the money nor the universe.
