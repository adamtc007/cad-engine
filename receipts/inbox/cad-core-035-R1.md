## ID
cad-core-035-R1 — dispatch EOP-DISPATCH-CAD-T5, item T5.4b box 2 (the fix), tranche T5, on "Rulings on cad-core-035" (2026-10-31, `3585750`). Branch main, code `734ff55`, not pushed. **Stopped. No halt.** The words are not begun.

## Done
**The lost answer is fixed at its cause: `cad-mcp` owns its stdio transport.** A reader task owns stdin, the parsing and the `-32600`, which now carries the request's id; `receive` only awaits a channel, so dropping it loses nothing. `ANSWER_WAIT` is back from 60 s to 10 s.

### The fixture (`crates/cad-mcp/src/transport.rs`, deterministic)
The interleaving, in order: an answer sits in a gated writer and holds the write lock; a line that is no message arrives; `receive` is polled once and dropped, as `select!` drops it; the gate opens.

Red on rmcp 3.5.1's transport, verbatim, run before the new transport existed:

    assertion `left == right` failed: the reply was lost: [Object {"error": Object {"code": Number(-32603), "message": String("the previous answer")}, "id": Number(1), "jsonrpc": String("2.0")}]
      left: 1
     right: 2

Green on ours: two lines, the second with `id: 7`, code `-32600`.

The red stays as a pin, `rmcps_transport_loses_the_reply_when_receive_is_dropped`, which asserts the loss. An rmcp bump that fixes it turns that test red, and whether to keep our transport is then a ruling.

### The load test, uninstrumented, test-release profile

| Build | Parallel copies | Runs | Passed | Failed |
|---|---|---|---|---|
| `3585750`, before the fix | 8 | 320 | 307 | **13** |
| `3585750`, before the fix | 16 | not finished (Deviation 1) | | |
| `734ff55` tree, with the fix | 8 | 320 (40 each) | 320 | 0 |
| `734ff55` tree, with the fix | 16 | 640 (40 each) | 640 | 0 |

The fixed runs took 10 s and 16 s; the red run at 8 took 188 s, because each failure stalls for the old 60 s wait. These runs are under the tighter test: an answer must carry its request's id, and a late null-id line no longer counts.

### Does a later rmcp fix `receive`?
No released version I checked does: tags 3.6.0 and 3.8.0 (the latest, 2026-10-23) still build the reply inline in `receive`, and the changelog names no such fix, though `main`'s `receive` now holds a `pending_error_response` across calls, which looks like the fix, unreleased (source read through a fetch summary, not run; whether `main` carries the id not established). The upstream report remains the owner's.

## Files
- `crates/cad-mcp/src/transport.rs` (new): the transport and its fixtures.
- `crates/cad-mcp/src/lib.rs`, `src/main.rs`: `api::stdio_transport`, and the server serves on it.
- `crates/cad-mcp/tests/protocol.rs`: header re-pinned, the null-id acceptance removed, `ANSWER_WAIT` 10 s, a case judged by the line with its own id.
- `crates/cad-mcp/Cargo.toml`, `Cargo.lock`: `tokio-util` direct, for rmcp's own line decoder; tokio features `sync`, `io-std`, and `time` for tests.
- `public-api/cad-mcp.txt`, `public-api/budgets.txt`: one name, budget 14 → 15.

## Tests
- check-step green: 75 s.
- **check-item green, once, on `734ff55`: total 97 s** (run cache warm), 10 stages, 0 failed. 134 `test result: ok` lines and none failed; conformance 0 facts differ.

**Cleaned:** the red worktree and its target, the load scratch, the check-item log, and the `cad-mcp-protocol-*` directories from these runs. Repo `target/` kept: over 200 GB free. 214 older `cad-mcp-protocol-*` directories, not from these runs, are left in the temp directory.

## Deviations (with reasons)
1. **The unfixed build's red at 16 copies did not finish.** The combined command hit the 600 s tool limit with 8 done and 16 under way; I stopped its processes rather than spend another box. Box 1 owed the red at 8, and that ran: 13 of 320. Box 1's instrumented 16 (23 of 1,600) stands for the higher load.
2. **Two of my new transport tests had wrong expectations and were corrected, not the transport.** rmcp's decoder takes a custom method such as `textDocument/didOpen` as a notification and delivers it, and reads `id: 1.5` as a message with no id. Those lines were taken out of the tests, so neither behaviour is pinned here; OQ1 covers the second.
3. **`readable` in `tests/protocol.rs` no longer counts a `u64` id past `i64`.** The transport can only carry `i64` or string (rmcp's `NumberOrString`), so such an id gets null; no case generates one.
4. **Small differences from rmcp's reader, which the ruling's design implies:** at most 64 messages wait in the channel before the reader stops reading; a read or write failure goes to stderr, not `tracing`; a write is one `write_all` of the whole line under the lock, so the 189 "cancelled during the write" of box 1 can no longer occur. Lines are still decoded by rmcp's own codec, so its compatibility rules move with the pin.

## Open questions
1. **A request whose id rmcp's decoder cannot read as an id gets no answer at all.** `{"jsonrpc":"2.0","id":1.5,"method":"tools/list"}` decodes as a message with no id, reaches the service, and nothing is sent back. Only `1.5` was observed directly; the `id true`, object and array cases are held by the protocol test as unreadable, without pinning what happens to them. This is not the defect fixed here and is unchanged by it. It stays as pinned (`readable` calls these unreadable) unless ruled otherwise; the fix would be a check in `taken`. The V&S's fuzzing line says "an error answer every time", which it does not meet. Recommended: leave it out of T5.4b and rule it separately, so the words can resume.

## R/T
Open questions raised 1 · halt no · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: T5.4b touches neither money nor the universe.
