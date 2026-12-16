## ID
cad-core-083 — the review line becomes a ratchet. Check-item passed on this item's run (106 s); pushed to origin/main after the receipt commit.

## Done
- `public-api/ceilings.txt`: one line per module past 12, counts read from `scripts/public-api-clusters.py` on today's tree (all seven match the dispatch's 36, 32, 27, 19, 18, 17, 16; no stop).
- `scripts/public-api-clusters.py` reads it and fails, each with a one-line fix: a module past 12 with no line; a count above its ceiling; a count below its ceiling (lower the line); a line for a module at or below 12. Also fails a malformed or duplicate line, or a missing file. The old "review:" print is now "ceiling:".
- `--self-test`: a fixture tree in a temp dir, one green case for the line matching, one green for 12 names with no line, four red (no line, above, below, stale line).
- `scripts/impact.py` SELF_TESTS maps the script to its `--self-test`, so check-step runs it when the script changes.
- AGENTS rule 14: one sentence in the Clusters clause (replaces the "review line in the receipt" wording).
- Comment in `check-public-api-ratchet.sh` updated.

## Files
AGENTS.md, public-api/ceilings.txt, scripts/public-api-clusters.py, scripts/impact.py, scripts/check-public-api-ratchet.sh, this receipt.

## Tests
- `public-api-clusters.py --self-test`: green (6 cases, below).
- `check-public-api-ratchet.sh`: green on the tree as it stands.
- check-step on the five paths, passed one by one: green, 8 s.
- check-item: green, 106 s total (check-all 74 s, conformance 27 s).

ceilings.txt as written:
```
cad-document model 36
cad-engine outcome 32
cad-vocab pack 27
cad-board assembly 19
cad-vocab check 18
cad-board board_core::api 17
cad-board kinds 16
```
(each with a `# reason` naming the item that splits it: 084 for pack, 086 for assembly and kinds, 087 for model and outcome, 088 for check and board_core::api.)

Self-test output:
```
self-test ok   green: 14 names, ceiling 14 (exit 0, want 0)
self-test ok   green: 12 names, no line (exit 0, want 0)
self-test ok   red: 14 names, no line (exit 1, want 1)
self-test ok   red: 15 names, ceiling 14 (exit 1, want 1)
self-test ok   red: 13 names, ceiling 14 (exit 1, want 1)
self-test ok   red: 12 names, line left (exit 1, want 1)
public-api-clusters --self-test: green
```

## Deviations (with reasons)
- Added the `scripts/impact.py` SELF_TESTS line: without it check-step would only syntax-check the script, not run its self-test (item 3 asked for that).
- The reasons on the ceiling lines name the later items (084, 086–088) from the dispatch plan; they are the plan's, not a ruling of this session.
- The self-test prints the script's normal per-fixture lines along with its verdicts (noisy, not wrong).

## Open questions
None.

## Notes for a later session
- A ceiling is keyed `<crate> <module>`, the module as the script prints it (`board_core::api`, `drawing::in_view` style). When an item splits or shrinks a module, lower or delete its line in the same commit; the ratchet is red otherwise.
- Cleaning: nothing needed cleaning (no fuzz or scratch output; target/ kept for the next session).
