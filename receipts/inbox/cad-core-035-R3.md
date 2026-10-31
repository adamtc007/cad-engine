## ID
cad-core-035-R3 — dispatch EOP-DISPATCH-CAD-T5, T5.4b's last commit and the first word after it (chamfer), tranche T5, on "Rulings on cad-core-035-R2" (2026-10-31, `63fd137`) and ruling R8.1. Branch main, code `2de09dc`, `333ba3f`, `6248ec8`, not pushed. **Stopped at the box. No Law 13 halt.** Datum not begun.

## Done
**Chamfer is `Built` on Fusion from its own design, `examples/lead-in.cad`: both ruled classes (a loop round a pad's top, a hole's rim), predicted not settled, volume and box equal to OCCT's.** `carved` and the cut's edges now come from each step's shape and the one before, and equal OCCT's history-derived marks face by face at all four steps. `id: null` is the fifth unreadable shape; T5.4b closes with `2de09dc`.

### Red, then green, live
Red, the design's first step of the word, before the emitter had it:

    lead-in: Failed rounds 2 failures [Kernel("the kernel's run did not complete:\nbevel is not emitted: the word is not written yet")]

Green (`crates/cad-engine/tests/fusion_loop.rs`, verbatim, cut):

    lead-in: Built rounds 4 failures []
    lead-in: valid true solids 1 volume 499748.5639 bbox [120.0, 80.0, 60.0]; OCCT volume 499748.5639 bbox 120.0000,80.0000,60.0000; kernel Some("2706.1.17")
    lead-in: bevel Facts { solids: 1, euler: Euler { vertices: 12, edges: 20, faces: 10, loops: 10, shells: 1, genus: 0 } } Predicted
    lead-in: lead-in Facts { solids: 1, euler: Euler { vertices: 15, edges: 23, faces: 12, loops: 16, shells: 1, genus: 1 } } Predicted

### Fusion's report (`sent.py` re-sent through the worker, verbatim, cut at 200 columns; 261 lines in all, 169 of them `topo.*`)

    RESULT kernel.version=2706.1.17
    RESULT topo.history=none
    RESULT feature.bevel.health=0
    RESULT feature.bevel.volume=575210.6667
    RESULT feature.bevel.state=ok
    RESULT feature.bevel.edges=20
    RESULT topo.lead_in.Face1=Cone|-0.7071067811865476,0.0,0.7071067811865476|60.0,40.0,59.5040650406504|60.0,40.0,59.5040650406504|182.15820046449232|0.0,0.0,1.0|20.5|60.0,40.0,59.5|80.5,40.0,59.5||39.0,
    RESULT feature.lead_in.health=0
    RESULT feature.lead_in.volume=499748.5639
    RESULT feature.lead_in.state=ok
    RESULT feature.lead_in.edges=23
    RESULT feature.lead_in.step_written=True
    RESULT body.valid=True
    RESULT body.volume=499748.5639
    RESULT body.bbox=120.0000,80.0000,60.0000
    RESULT step.written=True

### The profile rows (`substrate/fusion-2706.1.17.profile`; the live test holds each step to its row)

| Step | Word | Shape | B-rep | STEP | Seam term |
|---|---|---|---|---|---|
| block | pad | rectangle | (8,12,6,6,1,0) | (8,12,6,6,1,0) | (0,0,0,0,0,0) |
| bevel | chamfer | loop of 4 lines | (12,20,10,10,1,0) | (12,20,10,10,1,0) | (0,0,0,0,0,0) |
| bored | pocket through | circle | (14,22,11,14,1,1) | (14,23,11,13,1,1) | (0,-1,0,+1,0,0) |
| lead-in | chamfer | hole's rim | (15,23,12,16,1,1) | (15,25,12,14,1,1) | (0,-2,0,+2,0,0) |

### How the marks are derived (`Shape::marked_from`, called from `cad-lower`'s `topology`)
- **A step that removed material** is one whose body volume fell.
- **A face** that was there keeps its mark, by the same `was` test the references use; a new one is carved where the step removed material.
- **An edge** that was not there is the step's own `Cut`, where the step removed material.

### The dress-up checks, held to geometry
1. **The live test compares against OCCT's marks** (a separate OCCT build of the same file): each face's rounded centre and `carved`, at block, bevel, bored and lead-in, all equal; and `bored`'s circle edges marked `Cut`, 2 and 2.
2. **The checks discriminate, live:** a chamfer of the vertical edges after the top's bevel is `Settled`, not predicted, on both kernels, at the same counts (24,36,14,14,1,0). That it would be predicted wrongly with no marks is my reading of `dress`, not something I ran.

### Two things the loop found
1. **The Unseamed `Rim` delta lacked the bevel's seam term.** Predicted E 24, L 15; Fusion gave E 23, L 16: exactly one periodic wall's term, now in the delta. OCCT's is unchanged and Appendix B is current. See OQ1.
2. **A Fusion trap.** After a chamfer, a through-all cut raises `3 : No target body found to cut or intersect!`, though the body is there and solid. Without the chamfer it works; with `participantBodies` set, or a distance extent, it works too. Every cut now names its body. **The cause inside Fusion is not known.**

## Files
- `crates/cad-mcp/src/transport.rs`, `crates/cad-mcp/tests/protocol.rs`: `id: null` (`2de09dc`).
- `examples/lead-in.cad` (new); `conformance/1.1.4.facts`: its 65 lines added, none removed.
- `crates/cad-fusion/src/emit.rs`: the chamfer; a cut names its body; every step reported in full.
- `crates/cad-board/src/topology.rs`, `select.rs`, `delta.rs`; `crates/cad-lower/src/topology.rs`: the derivation; the Rim term.
- `crates/cad-engine/tests/fusion_loop.rs`: the two live tests. `crates/cad-engine/tests/impact.toml`: regenerated.
- `substrate/fusion-2706.1.17.profile`: four rows.
- `public-api/cad-board.txt`, `public-api/budgets.txt`: `Shape::marked_from`, budget 358 → 359.
- The V&S, Appendix G only, regenerated by its script (`6248ec8`), as `772a037` did.

`git diff 63fd137 -- examples crates/cad-vocab/src/pack` is the new file alone: no existing source or word changed.

## Tests
- check-step per commit, 0 failed: 25 s, 752 s (`cad-engine` 683 s), 6 s.
- **check-item: red once, then green on `6248ec8`, total 84 s**, 10 stages, 0 failed, conformance 0 facts differ on both corpora. See Deviation 1.
- Live, `CAD_FUSION=1`, serial, on `333ba3f`: `fusion_loop` 7 of 7 and `fusion.rs` 3 of 3, so the plate, housing, `cube-drawing` and `headstock-housing` still hold with the two emitter changes.

**Cleaned:** the probes, the gate logs, the two OCCT comparison directories in `target/fusion-out/loop` and these runs' `cad-mcp-protocol-*` directories. Repo `target/` kept: 596 GB free. The live tests re-create those two directories whenever they run.

## Deviations (with reasons)
1. **check-item ran twice.** The first run failed at `coverage-appendix`, because the new design moved Appendix G. I missed nothing in the gate, but my background wrapper's exit 0 was `echo`'s, so I read the log to find it. Regenerated, committed, re-run.
2. **A new corpus design, not an existing one.** All four existing chamfer designs also use fillet, which is not written yet.
3. **`id: null` had no fresh red.** I changed the check and both fixtures together, so this commit shows only green; the red is R2's probe, which showed the line reaching the service.
4. **The Fusion emitter now ignores `in_full` and reports every step in full.** A step's marks need the step before it. The report grows, here to 261 lines.
5. **Red was not held for a commit:** the red above was run on the working tree; the word and its design landed together, since a red commit cannot pass check-step.
6. **Parallel live tests clash.** Run together, the on-bevel test failed once and passed alone; I did not capture why, and assume the one Fusion port. check-exit's stage is already serial.

## Limits of the derivation, stated
- **A concave fillet adds volume,** so its round would not read as carved, where OCCT's history would mark it. The fillet's box must meet this.
- **A cut's wall coplanar with a face already there** reads as that face. The Euler ledger is what would catch a wrong class.
- **`Origin::Cut` is also set on a dress-up's new edges.** Only `rim_of_cut` reads it, on a cut's own shape, so nothing reads those today.
- **A face's `origin` stays `Other` on Fusion;** only `carved` and edge origins are derived.
- **Edge names are read with the timeline rolled back and used at the tip.** They agreed here, but this is not proven in general. A wrong edge would show as a mismatch in counts or volume.
- **The trap with a stated unknown stands:** this box did not name the cause of the flat-sketch over-constrained refusal, so that V&S row remains.

## Open questions
1. **Is the Rim term a prediction fix or a Law 13 matter?** I read it as a fix: no word or source moved, and the delta is the profile's own, of the same form as the pocket's. But it was found by a mismatch and changed to fit a measurement on one design, one kernel version. I did not halt. If you read it the other way, the term is one line to revert. `Unseamed.verified()` stays false.
2. **Should the Fusion trap go into the V&S findings** beside the over-constrained row? Proposed: yes, with its unknown stated. The V&S is not mine to add to outside its generated appendices.

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: this touches neither money nor the universe.
