## ID
cad-core-035 — dispatch EOP-DISPATCH-CAD-T5, item T5.4b box 1 (the cause), tranche T5, on "Rulings on cad-core-034-R9" item 1 (2026-10-31). Branch main from `76e0866`, no code changed, not pushed. **Stopped at the box with the cause stated. No halt.** Box 2 (the fix) not begun.

## Done
**The cause is found: a reply dropped by cancellation inside rmcp 3.5.1's `receive`.** It is none of the four named exactly; nearest is "a reply written after", but nothing is written at all. It is reproduced with the ids in order. Every test failure maps to it, and no failure happened without it.

### The cause
`AsyncRwTransport::receive` (`rmcp-3.5.1/src/transport/async_rw.rs:174-188`) answers well-formed JSON of the wrong shape itself, with the id-less `-32600`, from inside the future the service loop races in a `select!` (`service.rs:1413-1460`). Its own comment says that `select!` drops it whenever another branch is ready. It makes the line cancel-safe but not the reply:

1. A case that is valid JSON but no valid message arrives, for example mutation 122. `receive` parses it, clears `line_buf`, and awaits `self.write.lock()`.
2. The lock is held by the spawned task still writing the previous answer. The client already has that answer, which is why the test has moved on to the next case. Under load the task has not yet finished.
3. The task finishes, which at once frees the lock and makes `response_send_tasks.join_next()` ready. If `select!` takes that branch, the `receive` future is dropped at its `lock().await`.
4. The line is already cleared and the reply was never encoded. The request is gone, and no later step knows of it.

A request that parses is unaffected: it returns from `receive` before any await.

### The evidence
Instrumented out of tree: a scratch copy of rmcp, patched in with `--config patch.crates-io`, in a scratch worktree. It logged each line received, dispatch, invalid-request, write begin and end, EOF, and a drop guard on the reply's two awaits; the test logged each send and receive. Everything went to one append-only file per run, with times in µs. Failing run, mutation 122 (`S` server, `C` client, verbatim, times cut to the last 8 digits):

    57994603 S send-begin id=1000174
    57994780 C recv id=1000174
    57994867 C case mutation 122
    57994899 C send len=62 id=10122
    57994966 C send len=112 id=1000175
    57997483 S line id=10122
    57997571 S invalid-request id=10122 locking
    58002383 S send-written id=1000174
    58002617 S CANCELLED receive at lock-wait
    58002757 S line id=1000175
    58002804 S dispatched id=1000175
    58003640 C recv id=1000175
    58003670 S send-written id=1000175
    (60 s later, the same run:)  C TIMEOUT 60s waiting for the case's answer

So the server received 10122, and never wrote or dispatched it. It went on serving: 1000175 was answered, and the connection did not close. This also rules out the other named causes in this trace: there was no close, no partial write (nothing was begun for 10122), and no parsed-but-undispatched request (10122 did not parse as a message).

16 parallel copies × 100 = 1,600 runs, 104,000 invalid-request replies attempted:

| Drop point | Count | Result |
|---|---|---|
| `lock-wait`, the case has an id | 23 | **Reply lost.** These are the 23 test failures, one for one, in both directions. |
| `lock-wait`, the case has no id | 1 | The fixed case `an array`: the test does not wait for it. The same loss, not caught. |
| `framed-send` | 189 | Reply already encoded in the writer's buffer: 189 of 189 lines were seen by the client (a line with no id within the next 60 trace lines; a window check, not one-to-one). Not lost. |

Failing cases across the run included mutations 113, 121, 122, 133, 137, 147, 152, 174, 204 and 225.

**cad-core-017 F2 was this defect.** Its id-less `-32600` of mutations 180, 199 and 225 "answered at once when sent alone" were not slow answers. 180 and 225 are seen in these traces (180 dropped at `framed-send`, 225 lost); 199 was not traced. The 60 s wait cannot help a reply that no longer exists, and the fix should allow it narrowed back.

### Proposed for box 2 (not begun)
- **Fix:** cad-mcp's own stdio transport, where a reader task owns stdin, parsing and the `-32600` (through the same writer), and `receive` only awaits a channel, so dropping it can lose nothing. This is at the cause, with no wider wait and rmcp still pinned.
- **Fixture:** deterministic. Hold the write lock, send the bad line, drop `receive` mid-flight, release the lock, and assert the reply arrives. Red on rmcp's transport if that can be driven from a test, otherwise red on the load test.
- **Surface:** `main` needs the transport, so one name goes through `api`, with the baseline and budget line changed in the same commit.
- **Then:** `ANSWER_WAIT` narrowed back; check-step; check-item once; 8 parallel × 40 of 40.

## Files
`receipts/inbox/cad-core-035.md` only. All instrumentation was out of tree and is removed.

## Tests
No gate run: nothing to commit but this receipt, and check-step and check-item belong to box 2.

Load runs, instrumented binary, test-release profile, on `76e0866`:
- 8 parallel × 40 = 320 runs: 0 failures, 10 `framed-send` drops, 0 `lock-wait` drops.
- 16 parallel × 100 = 1,600 runs: 23 failures, all "a request with an id had no answer".
- 1 alone: pass.

Box time: about 6 minutes from the instrumentation script's timestamp to the last run, plus the reading before it, so inside the 20.

**Cleaned:** the scratch worktree, the rmcp copy, its target (514 MB), the traces (352 MB) and the `cad-mcp-protocol-*` directories these runs left in the temp directory. Repo `target/` kept: 579 GB free.

## Deviations (with reasons)
1. **Reproduced at 16 parallel copies, not the prompt's 8.** At 8 the instrumented binary gave 0 of 320, with only the harmless drop. The logging shifts the timing, so I raised the load rather than wait on luck. The uninstrumented binary at 8 parallel was not re-run in this box; box 2's red is that run.
2. **The trace is not kept in the repo:** 352 MB. The failing window is quoted above, and the instrumentation points are listed so it can be rebuilt.
3. **None of the four named causes is exact,** as stated under Done.

## Open questions
1. **Should the `-32600` carry the request's id when it can be read?** Today a request with a readable id gets an error with `id: null`, so a real client still cannot match it to its request, and the test accepts any null-id line as "its" answer (`tests/protocol.rs:160`). JSON-RPC 2.0 reserves null for an id that cannot be detected. Owning the transport makes this about one line. cad-asm-007 ruling 4 left to rmcp the `-32700` for a line that is not JSON; this is a different frame. Recommended: carry the id and tighten the test to require it. This needs a ruling because it changes what the header of `tests/protocol.rs` pins.
2. **Is owning the transport the ruled fix,** rather than vendoring a patched rmcp or going upstream? Recommended: own it, since it is small, keeps the pin, and leaves no fork. Whether a later rmcp has already fixed this has not been checked. Reporting it upstream would be outward-facing, so it is left to the owner.

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: T5.4b touches neither money nor the universe.
