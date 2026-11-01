## ID
cad-core-036-R1 — T5.5 box 1: the made file on Fusion, the transport's timeout, `EdgeInfo`'s endpoints. Box 2 not started (STOP after box 1, as ruled).

## Done
1. **`toolroom-lathe-made` is a long build, not a hang. Partial, as OCCT's; volume 49090731.0264 equal to OCCT's; 3909.6 s.**
   - Measured with a new `CAD_FUSION_TRACE=1` line per request (size, seconds as the engine saw it, seconds the add-in took). The run was 682 requests. Of them about 100 per variant are 0.3–0.5 s part builds (a few up to 14 s), and one per variant is the assembly's document: 586 KB of script, 90–116 s in the add-in, all under the 300 s `BUILD_TIMEOUT`. Six variants × (100 builds + one ~110 s assembly) plus the engine's own work between requests is about 65 minutes. My two earlier runs were killed at 30 minutes, before the first variant's twin was done: they were not hung.
   - No Fusion dialog: every request answered `ok`, and the add-in answered the next. Status Partial is OCCT's (one pending, the `tbd`), the same as `toolroom-lathe`.
2. **The timeout did not fire because no request lapsed; the path is not broken.** Probed live: a 6 s script sent with a 2 s timeout returns `Timeout` ("not finished in 2.0 s") at 2.07 s, and the next request runs (the add-in waits for the lapsed script before it, as documented). The engine's end is tested already (`no_reply_within_the_timeout_and_grace_is_timed_out`, timeout plus 30 s). One limit I did not fix, only name: a script stuck in a native Fusion call that holds Python's GIL cannot let the add-in's listener thread answer; the engine's own clock (timeout + 30 s, `TimedOut`) is then the only one. No such request was seen. No fixture added, as nothing was broken.
3. **`EdgeInfo` gains `ends: [Vec3; 2]`** (both kernels already reported each edge's start and end vertex; `cad-lower` read them for lines only). A closed edge has its one vertex twice. The split test is now "within the arc": counter-clockwise about the circle's axis from the edge's start to its end, clear of both ends. New fixture in `build.rs`: an arc the seam's end is within is accepted, the same arc reversed is refused ("inside no edge"); the closed-edge fixtures carry their vertex. The ratchet baseline `public-api/cad-board.txt` is updated; the budget line is unchanged.

## Files
`crates/cad-board/src/topology.rs` (+ the fixtures in `drawing.rs`, `frame.rs`, `framing.rs`, `select.rs`), `crates/cad-lower/src/topology.rs` and `tests/lower.rs`, `crates/cad-vocab/src/{check,dressed}.rs`, `crates/cad-engine/src/build.rs`, `crates/cad-fusion/src/worker.rs` (the trace), `public-api/cad-board.txt`.

## Tests
check-step green, 135 s. Live (Fusion 2706.1.17, `CAD_FUSION=1`): the made file through the loop, 3909.6 s; the timeout probe by `send.py`. The arc is Parasolid's convention (counter-clockwise from start to end); it holds on the two fixtures and the corpus's closed edges, not measured on a Fusion arc edge of a corpus part.

## Deviations (with reasons)
- No red run of the arc fixture against the old rule: the old rule has no endpoints to ask, so it accepts the reversed arc by construction.
- The made file's options table on Fusion is part of box 2.
- The timeout fix asked for "if broken": it is not, so there is no fixture for it.

## Open questions
1. The made file takes about an hour on Fusion (OCCT: minutes warm). `fusion-2706.1.17.facts` records it once; the record run is therefore about 1 h 20 min. Run it as one background job in box 2, or record the 101 and run the made file's variants separately?
2. The assembly's document is rebuilt for every variant (each part again, ~100 requests × 6). Reusing a part's component across variants would cut this a lot; not done (ruled box 1 did not ask).

Cleanup: scratch `/tmp/slow.py`, `/tmp/quick.py`, `/tmp/made.log` removed; `target/` kept (disk over the 200 GB threshold). No databases or worktrees.
