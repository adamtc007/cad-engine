# EOP receipt contract (inbox layer)

Every outbound prompt ends with the block below. The full receipt (`docs/eop/receipts/<item>.md`, with `Production callers`, reviews, logs) is unchanged and still required for a landed sub-item; this is the short summary the sandbox reads first.

```
When done, write receipts/inbox/<PROMPT-ID>.md in this worktree:
## ID            — the PROMPT-ID, branch, HEAD commit, pushed yes/no, and its parent: the dispatch item and tranche it serves, and the ruling (date) it answers if any — AGENTS.md rule 8; the sweep halts a receipt that names neither
## Done          — what landed, in three lines or fewer
## Files         — paths touched (code, docs, migrations)
## Tests         — gate result (debug/release pass/fail/ignored), check-all, review rounds and verdicts
## Deviations    — anything not as the prompt or the V&S said, each with its reason
## Open questions — rulings needed, one line each, numbered
## R/T           — rulings per tranche (V&S §13.2, CA-38), this receipt's four counts:
                   open questions raised · halt (yes/no) · A.12 bumps · Appendix B checks added
                   and the tranche's running total, beside the plan's series (§0)
## INV           — for a tranche that touches the money or the universe (V&S §11.1, CA-39):
                   INV-1..10 pass/fail per board at the tier run, before edge coverage
If you redo a task, write <PROMPT-ID>-R2.md, never overwrite.
```

**R/T** (v0.17, ruled 2026-10-08): the counts are the receipt's own — an open question is counted where it is raised, a halt where the receipt built nothing or stopped before landing, an A.12 bump or an Appendix B check where it lands. The sandbox adds the row to the plan's §0 series; three rising tranches halt new boards (CA-38).

PROMPT-ID is the dispatch item (`C4.9-R3`, `C4.9-R3-fix`, `K1.2`), set by the sandbox in the prompt.

## The sweep
`scripts/sweep-receipts.sh` copies every `receipts/inbox/*.md` from every git worktree of this repo into `~/eop-inbox/` (never overwriting). Run it by hand after a session reports, or from a hook. Accepted receipts are moved to `~/eop-inbox/done/` by the sandbox when the reconciliation is accepted, so they are never re-read.

## "Check the inbox" (the sandbox's verb)
Read every receipt in `~/eop-inbox/` (not `done/`); match each ID to the scoreboard (`EOP-PLAN-CA-GAME-001_Capability` §0, `EOP-PLAN-SEMOS-CORE-001` §0, `C4.md`); flag every deviation against the V&S and the dispatch; list the open questions that need a ruling; draft the next prompts; on acceptance, move the receipts to `done/`.

## Build and landing are two sessions (ruled 2026-10-09)

A build session ends at its review commit with its receipt written — it does not run the exit tier or the gate. A landing session starts on a fresh context and runs the exit tier and the gate first, fills the receipt's `## Tests` and `## INV`, lands, merges and files the inbox copy; it may then begin the next build. Two build sessions died in the exit tier with their receipts unfilled; a landing session has nothing else to hold.

The receipt is written as the work goes, not at the end: a `## ID` and `## Done` that stop mid-sentence are a receipt; a complete receipt that was never written is not.
