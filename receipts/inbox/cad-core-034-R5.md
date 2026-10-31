## ID
cad-core-034-R5 — dispatch EOP-DISPATCH-CAD-T5, item T5.4a, box (i), tranche T5, on the rulings of 2026-10-31 (`0f40a8d`). Branch main, not pushed. **Stopped at box (i), as the prompt says.** Boxes (ii)–(iv) are not begun; Fusion was not touched in this box, so there is no Fusion report to quote.

## Done
`Kernel`, `Report` and `RunError` moved out of `cad-engine` to `cad_lower::api::kernel`. `Headless` and `Persistent`, FreeCAD's implementations, moved to `cad-freecad`. `cad-engine` now depends on the trait plus its existing `build_with`/`build_file_with`, which already take the substrate given; `build` still defaults to `Persistent`. `cad_engine::api::build` still re-exports all three names, so callers did not change. `cad-fusion` depends on neither `cad-engine` nor `cad-freecad`.

**OCCT path: conformance 0 differ.**

    conformance: t6: 48 examples, 0 facts differ from 1.1.4
    conformance: toolroom: 49 examples, 0 facts differ from 1.1.4

Run in the gate's default, the run store on. `emit.rs` and `lower.rs`, which salt the store, did not change.

**Why `cad-lower` and not a new crate:** the trait's methods all speak `Body` and `Assembly`, which are `cad-lower`'s, and rule 16 asks for a crate boundary only where a layer does not already fit.

**`hole` (asked for, and a correction of my R4):** `hole` is not a word. The lexicon has no `(word hole …)` entry, and neither corpus uses it: 0 uses in `examples/*.cad` (48 files) and 0 in `examples/toolroom-lathe/*.cad` (49 files), by a scan of each file's code with comments, strings, stack comments and `:key value` pairs removed. So there is no path through which its uses lower. What exists is the board kind `FeatureKind::Hole`, about 26 references in code, with `LowerError::Unsupported` in `cad-lower`, and one V&S line (the row at line 99 listing `hole` under part features). The corpus's holes are `pocket`, reached directly and through the shop's `drill-through` and `blind-bore`, which lower to `PocketThrough` and `PocketBlind`. My R4 wording, "`hole` lowers to Unsupported on any substrate", was right of the kind and wrong to call it a word, and the ruling carried that wording forward. See OQ1.

## Files
`crates/cad-lower/src/kernel.rs` (new), `crates/cad-lower/src/lib.rs`; `crates/cad-freecad/src/kernel.rs` (new), `src/lib.rs`, `src/run.rs`; `crates/cad-engine/src/kernel.rs` (deleted), `src/{assembly,build,cache,deliver,lib,realise,rehearse}.rs`; `public-api/{budgets,cad-engine,cad-freecad,cad-lower}.txt`; this receipt.

## Tests
check-step green, 647 s: `cad-engine` 596 s, `cad-mcp` 22 s, `cad-freecad` 14 s, the rest under 10 s. Conformance took 424 s by difference. check-item not run: the item is not ended. check-exit not run.

A first run of `cad-engine`'s suite without the gate's run cache was stopped at its 30-minute limit, by me not setting the cache; every test binary it finished had passed. It was not a hang, and I replaced it with the gate.

Cleanup: nothing needed cleaning; `target/` kept. Gate logs in `/tmp` only.

**Box time:** about 50 minutes on the clock, 11:52 to 12:42, of which about 48 was waiting on test runs (the 30-minute stopped run, then 18 minutes of gate and conformance).

## Deviations
1. **`RunError`'s messages are reworded,** because rule 8's test forbids the name in `cad-lower`: "launch freecadcmd" became "launch the kernel", "FreeCAD run did not complete" became "the kernel's run did not complete", and "the installed FreeCAD is not the pinned substrate" became "the installed kernel…". This is a user-visible text change on failure paths; no test or facts file held the old text, and conformance does not reach it.
2. **The trait's defaults changed.** `render`, `run_assembly` and `render_assembly` used to default to FreeCAD's. They cannot from `cad-lower`, so they now default to a new `RunError::NotOffered`. `Headless` and `Persistent` implement them, so the real path is unchanged. A test stand-in that implemented only `run` would now get `NotOffered` if asked to draw; no test in the suite failed on this, so none relied on it where it is asserted. `draws()` still defaults to true.
3. **The profile did not move in this box.** The ruling lists "the kernel's profile" among the types; `KernelProfile` is in `cad-board`, already neutral, and its method on the trait is box (iii)'s.
4. **Stand-ins in `cad-engine`'s tests and examples still import `Report` and `RunError` through `cad_freecad::api`,** which re-exports them. It is the same type; I left about ten test files unchurned. `outcome.rs`, `deliver.rs`, `cache.rs` and others still use `cad-freecad` for its other functions: `counts`, `topology`, `frame`, `substrate`, `render_png`. **That is the real remaining coupling and the subject of box (ii)** (OQ2).
5. Budgets moved with the code: `cad-lower` 8→14, `cad-freecad` 18→20, `cad-engine` 65→57.

## Open questions
1. **`FeatureKind::Hole`:** it has no word, no use and no lowering. Remove it at T8, or does it stay under the T8.1 ruling that "the substrate's kinds stay"? Proposed: a T8 removal candidate. The ruled word list for T5.4 reads "hole" next: since there is no such word, I will treat that step as discharged by the shop's hole words on their corpus designs unless told otherwise.
2. **Box (ii)'s shape:** the loop in `build.rs` reads a report through `cad-freecad`'s parsers (`counts`, `frame`, `datum_frame`, `topology`, `view_geometry`, `dimension_value`). Fusion's report must speak the same keys for them to work. Proposed: move those report parsers beside the trait, since they read `Report` rather than FreeCAD, keeping the key schema as the contract and having Fusion's script print it. Some of them read FreeCAD-specific shape (`topology`'s element-map lineage), and that part waits for box (iv).

## R/T
Open questions raised 2 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: no money or universe.
