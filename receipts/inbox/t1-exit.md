# t1-exit

## ID
t1-exit · branch `main` · HEAD `120bbbd` plus `examples/spindle-housing.cad` (untracked at exit) · pushed: no · parent: EOP-DISPATCH-CAD-T1 item "T1 exit", tranche T1. Run by Adam in Zed's Agent panel on 2026-10-19 with the exit prompt; the agent's report is below, verified by the sandbox against the file on disk through `target/release/cad-mcp` over stdio.

## Done
The agent read all ten words from `vocabulary`, checked and built `plate.cad`, wrote `examples/spindle-housing.cad` (120 x 80 x 60 block, Ø40 through bore, four Ø8 bolt holes), was refused by `check` (C0037 x4: bolt circles not inside the first profile), rewrote the holes as four sketches and four pockets, checked clean (six sketches at DoF 0), and built: bbox 120 x 80 x 60, volume 488538.0605 = 576000 − 27840π, every feature predicted and kernel-agreed, unpredicted 0, kernel 1.1.4.

## Sandbox verification
`check` and `build` re-run on the committed file give identical answers (six sketches Balanced; Pad (8,12,6,6,1,0), Bore (10,15,7,9,1,1), Hole1..4 each +(2,3,1,3,0,1); volume 488538.0605; legal_moves at end = sketch).

## Deviations
1. The agent could not reach `cad-mcp` as a Zed context server ("the config registers the server with Zed, not with me"); it started the binary itself and spoke JSON-RPC over stdio from a script. The part was therefore built from Zed by the agent, but not through Zed's `context_servers` integration. Carried to T2.0.
2. One pocket for bore plus bolt holes was not expressible (a sketch is one outline and its holes); five pockets instead.

## Agent's findings (verbatim in substance)
1. Several separate profiles in one pocket cannot be written; separate cuts need separate sketches.
2. No relative placement and no pattern word: every position is an absolute coordinate worked out by hand.
3. A failed `check` omitted the erroring sketch (`Bore`) from its sketch list, so it gave no DoF for it.
4. Labels come back capitalised (`:as bore` → `Bore`), which is also why a sketch cannot share a name with a pocket label.

## Open questions
1. Zed context_servers wiring unverified (deviation 1).
2. Findings 1–4: which T2 items take them.
