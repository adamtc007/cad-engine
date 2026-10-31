## ID
cad-core-035-R2 — dispatch EOP-DISPATCH-CAD-T5, item T5.4b last box, tranche T5, on "Rulings on cad-core-035-R1" item 1 (2026-10-31, `db95ddf`). Branch main, code `d670991`, not pushed. **Stopped. No halt.** -R3 (chamfer) not begun; it waits on "go".

## Done
**A request whose id cannot be read is now answered.** `1.5`, `true`, an object and an array each get `-32600` with `id: null`, from the transport's own check in `taken`, before rmcp's decoder or the service sees the line. One legal-looking shape is still unanswered and was left alone: see OQ1.

Red, before the check, at both levels (verbatim, cut):

    id 1.5 reached the service: [Object {"jsonrpc": String("2.0"), "method": String("tools/list"), "params": Null}]
    id 1.5 had no answer

Green after: all four shapes in the transport's test and in the protocol test, which drives the real binary. The cause of the red: rmcp's decoder takes such a request as a message with no id, which the service never answers.

## Files
- `crates/cad-mcp/src/transport.rs`: `id_cannot_be_read`, checked first in `taken`; the fixture.
- `crates/cad-mcp/tests/protocol.rs`: the header re-pinned; `a_request_whose_id_cannot_be_read_is_answered_with_a_null_id`. `ANSWER_WAIT` unchanged at 10 s.

No public surface change.

## Tests
- check-step: 0 failed, 28 s.
- **check-item green, once, on `d670991`: total 91 s**, 10 stages, 0 failed. 134 `test result: ok` lines and none failed; conformance 0 facts differ.
- The load runs were not repeated: the ruling did not ask for them, and the check adds no await.

**Cleaned:** the check-item log and these runs' `cad-mcp-protocol-*` directories. Repo `target/` kept: 602 GB free.

## Deviations (with reasons)
1. **The check covers one shape beyond the four: a number past `i64`, such as `9223372036854775808`.** No answer could carry it (rmcp's ids are `i64` or string), so it is unreadable by the same rule; the transport's test pins it. This also settles R1's Deviation 3.
2. **The check runs on any object with such an id, not only one with a `method`.** A response-shaped or notification-shaped line with one also gets `-32600`. Such a line is malformed either way, and telling them apart would add a rule the ruling did not ask for.

## Open questions
1. **Does a request with `id: null` get an answer?** Today it does not: probed through the transport, `{"jsonrpc":"2.0","id":null,"method":"tools/list"}` reaches the service as a message with no id, the same path as the four shapes before this fix, and it was not sent to the binary. The ruling names null as an id JSON-RPC allows and does not list it among the four, so the check leaves it. It sits against the ruling's headline, "every request gets an answer". Recommended: treat it as the fifth shape, `-32600` with `id: null`, by dropping `!id.is_null()` from the check and adding it to the fixture, because MCP's own schema has no null request id (from memory, not checked here). It needs a ruling because JSON-RPC reads the other way, and a request with `id: null` could then not be told from one rmcp would treat as a notification.

## R/T
Open questions raised 1 · halt no · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: T5.4b touches neither money nor the universe.
