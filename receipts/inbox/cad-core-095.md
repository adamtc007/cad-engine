# Receipt: cad-core-095 — a capability's variations under its module; a joint carried by a part (build)

## ID

cad-core-095, which resumes cad-core-094. It builds slices S1 to S5 of cad-core-093's answer 6, as ruled in "Rulings on cad-core-093" and "Rulings on cad-core-094" (dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`).

- Branch `main`. HEAD was 5eadf34 at the start.
- Commits:

  | Commit | Slice |
  | --- | --- |
  | 4894a13 | S1 |
  | c3d9306 | S2 |
  | baecc13 | S3 |
  | 5338d98 | S4 |
  | 9bde834 | S5 |

  Then this receipt. Each commit was made by path.
- `scripts/check-item.sh` **passed**: 156 s, 11 stages, 0 failed.
- **Not pushed.** Commits that are not this session's lie under mine on `main`, unpushed: the ruler's b2d94b9, decb47d and 5eadf34, and the receipts b3a6061 (cad-core-093) and 0f5c5a3 (cad-core-094). As the prompt says, the push is the ruler's.

## Done

**No stop condition was met.**

- **Frozen briefs and proa designs.** I built `check_brief` at HEAD and after every slice. Each time I ran it on the two frozen briefs, both proa designs, `briefs/toolroom-lathe.cad` and `domains/proa_v1.cad`. All six came from `git show HEAD:` copies in a `git init`ed `/tmp` directory, with the V&S files beside them. Every report was byte-identical to the HEAD build after S1, S2, S3 and S4. Timing lines were dropped before the diff.
  - After S5 I did not rerun them. S5 changes only glosses and the tool description, which none of the six reports prints.
- **Corpus facts.** check-item's conformance stage found 0 facts differing: t6 53 examples, toolroom 49, proa 18.
- **Existing assertions.** Only the seven ruled ones changed: `brief_variations.rs:119`; `conceptual_brief.rs:231`, `:1899`, `:1903`; `brief_interfaces.rs:135`, `:147`; and `:139`, which moves to an "admitted" assertion after the loop.
- **Lexicon.** No new slot or word.
- **Drawn designs.** A drawn design realises `boat.beam.folding.inner` and `.outer`, and `boat.beam.fixed.bar`, by name, with no change to `realise.rs`. One that draws the fixed beam is told "`folded` is a position of `boat.beam.folding`, which this design does not draw".

**By slice.** Each slice started with its fixture failing (red observed), except the proof tests, which pass with no code change, as 093 predicted.

- **S1: the checks** (`brief.rs`).
  - `node()` admits an alternative, and an interface, under a module. The refusals are reworded as 093 words them.
  - `connection()` admits a module as an end. A new `crosses()` check refuses an end that lies inside the module, in the words ``"`connect` joins a capability to what lies outside it, and `X` lies inside `M`: a capability's public side is what crosses it"``.
  - `clicked()` applies the same refusal to a click from a capability's interface to one inside it, as ruled on cad-core-094.
  - `choice()` words its refusal by the parent's kind: "one variation is chosen under a capability".
  - The carrier's end may be a module. 093's table expects `KIT2` to check in S1, which needs that.
  - Red observed: the trial was refused at line 8, and `KIT2` and the proa beam were refused at many lines.
- **S2: the carrier widened.**
  - `alternative_of` is replaced by `holder_of`, which returns the end and the holder: the alternative directly under that end, or the end itself where none lies between.
  - A click may be carried at both ends. A plain connection is still refused at both ends, with today's words.
  - An end is carried once in an arrangement and state. A new refusal reads ``"`H` carries `S` on `P`: an end carries a connection on one part in an arrangement"``. The alternative case keeps today's words, byte for byte.
  - `Carrier::alternative` is now an `Option`. `Connection::by` is now a `Vec`, one carrier per end carried. `carried`, `carries`, `not_carried` and the carrier records in `concept()` follow from this. In `boxes.rs`, a capability's interface is placed on its carrier, as an assembly's is.
  - The "lies inside neither end" refusal now ends "that is an assembly or a capability: …". `conceptual_brief.rs:1471` still matches it unchanged.
- **S3: arrangements.**
  - A capability's joint that no part carries, where the capability has no variations, is an open question: ``"`kit.beam-root`: no part inside `kit.beam` carries it yet"``. It is not placed and not refused.
  - In a domain's arrangement, a `:locked-to` whose way runs through a capability with no variation taken now reads **each design's**. This uses a new verdict, `Required::EachDesigns`: a public variant, with the baseline and the budget reason in the same commit. The function count is unchanged at 121.
  - Proofs, with no logic change: the kit's four arrangements, the fixed design not judged when folded on the shorter path, and the beam's boxes per variation.
- **S4: comparison and `nouns`.**
  - `variations()` drops ", of {module}" where the parent is the module.
  - A domain's summary line now reads "N variations, each design's to choose (…)". A design's line is unchanged.
  - Proofs, with no logic change: the five designs and the renamed design.
  - New in `stdio.rs`: `nouns` of the new-form kit through the `domain` tool.
- **S5: glosses.**
  - Changed: the `define` gloss and the pack's notes on variations, modules and interfaces; the `connect` carried note and gloss; the `prefer` and `choose` glosses; the `domain` tool's description.
  - `limit`'s gloss is unchanged, since nothing in it names the old form (Deviations 3).
  - Appendix F was regenerated, changing the `define`, `connect`, `prefer` and `choose` rows. G is current; no signature changed.
  - The realise proof is in this commit (Deviations 2).

### The kit in the new form, checked as a domain (the build at 9bde834)

```
modules
  hull  provides "floats the crew"
    public   kit.beam-root, to beam
  float  provides "steadies the hull"
    public   kit.float-root, to beam
  beam  provides "joins the float to the hull"
    public   kit.beam-root, to hull
    public   kit.float-root, to float
    private  kit.hinge
tree
  kit  domain
    sailing  state
    hull  module
      hull  part, envelope ? ? ?
    float  module
      float  part, envelope ? ? ?
    beam  module
      fixed  alternative
        bar  part, envelope ? ? ?
      folding  alternative
        deployed  state
        folded  state
        inner  part, envelope ? ? ?
        outer  part, envelope ? ? ?
measures and limits
  kit.external-envelope.width  the box round every instance, across y
    at most ? mm when folded: each design gives it
connections
  fixed       kit.beam-root, kit.beam to kit.hull.hull: rigid in every state
                carried by kit.beam.fixed.bar: in every state, on its back from the front at 0 mm 0 mm
                carried by kit.beam.folding.inner: in every state, on its back from the front at 0 mm 0 mm
  fixed       kit.float-root, kit.float.float to kit.beam: rigid in every state
                carried by kit.beam.fixed.bar: in every state, on its bottom from the top at ? ?
                carried by kit.beam.folding.outer: in every state, on its bottom from the top at ? ?
  private     kit.hinge, kit.beam.folding.outer to kit.beam.folding.inner: rigid in every state, on its back from the front at 0 mm 0 mm; rigid, turned 180 deg about x when folded, on its top from the bottom at 0 mm 0 mm
domain  outline: every connection fixed; 2 variations, each design's to choose (kit.beam.fixed; kit.beam.folding)
sources  of 23 statements, 0 rest on the V&S, 0 hold something chosen, 23 say neither
requirements, sailing, taking kit.beam.fixed
  met               require kit.float.float :locked-to kit.hull.hull :when sailing: nothing between them is free to move in this state
requirements, sailing, taking kit.beam.folding
  met               require kit.float.float :locked-to kit.hull.hull :when sailing: nothing between them is free to move in this state
each design gives it
  `kit.hull.hull`: its envelope's length, width and height are `?`
  `kit.float.float`: its envelope's length, width and height are `?`
  `kit.beam.fixed.bar`: its envelope's length, width and height are `?`
  `kit.beam.folding.inner`: its envelope's length, width and height are `?`
  `kit.beam.folding.outer`: its envelope's length, width and height are `?`
  `kit.float-root`: where it lands on the bottom face is `?` along x and y (`:at`)
  `kit.float-root`: where it lands on the bottom face is `?` along x and y (`:at`)
  `kit.external-envelope.width`: its bound is `?` when folded (`:at-most`)
  `kit.beam`: which variation, each design chooses it (kit.beam.fixed; kit.beam.folding)
open questions
  none
```

Its `nouns` (`nouns_name_a_capabilitys_variations_under_its_own_path`, and through the MCP `domain` tool in `stdio.rs`):

```
variations
  kit.beam: each design chooses one
    fixed  no positions
    folding  positions deployed, folded
rests on
```

With a rudder that has two variations beside the beam, the domain's rudder-alone arrangement now reads (S3):

```
requirements, sailing, taking kit.rudder.fixed
  each design's     require kit.float.float :locked-to kit.hull.hull :when sailing: its way runs through `kit.beam`, whose variation each design chooses
```

### The five designs' domain sections and the renamed design's (`brief_capabilities.rs`, asserted byte for byte, the build at 9bde834)

Each matches cad-core-093's answer 5 and answer 2 exactly.

**Chose folding** (the same with the fixed beam deleted), listed as `folds  boats/b.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 0 depart`:
```
domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      folds.beam.folding, the domain's variation of folds.beam
```

**Chose fixed** (the same with the folding beam, the hinge and `:when folded` deleted), listed as `outline; 0 left out, 0 its own, 0 depart`:
```
domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      fixed.beam.fixed, the domain's variation of fixed.beam
```

**Chose none.** Its open question is ``  `neither.beam`: which alternative is not chosen yet, a private choice (neither.beam.fixed; neither.beam.folding)``.
```
domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  not chosen neither.beam: the domain's 2 variations (fixed, folding) are here, each compared
```

**Its own variation**, listed as `outline; 0 left out, 2 its own, 0 depart`:
```
domain  kit (../domains/kit_v1.cad): 8 of its 8 kinds here, 0 left out, 2 this design's own, 0 depart
  chose      own.beam.telescopic, this design's own variation of own.beam
  its own    own.beam.telescopic, own.beam.telescopic.tube
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
```

**Silent**, listed as `outline; 2 left out, 0 its own, 0 depart`:
```
domain  kit (../domains/kit_v1.cad): 6 of its 8 kinds here, 2 left out, 0 this design's own, 0 depart
  left out   silent.beam-root, silent.float-root: the domain's; this design has none
  variations silent.beam: the domain's 2 (fixed, folding); this design has none of them
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
```

**Renamed**: chose fixed, with the bar called `spar`. Listed as `outline; 1 left out, 1 its own, 0 depart`; the joints do not depart.
```
domain  kit (../domains/kit_v1.cad): 9 of its 10 kinds here, 1 left out, 1 this design's own, 0 depart
  chose      renamed.beam.fixed, the domain's variation of renamed.beam
  left out   renamed.beam.fixed.bar: the domain's; this design has none
  its own    renamed.beam.fixed.spar
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
```

### The spine case and the pod-beam case as one click (`PROA_BEAM` plus `SPINE` in `brief_capabilities.rs`, the build at 9bde834)

The proa's beam of 093's answer 1 is written as a domain. Its `main-hull.main-hull` is an assembly holding `beam-root` and the spine, and the spine carries the hull's side:

```
connections
  fixed       proa.beam-root, proa.beam.beam-root to proa.main-hull.main-hull.beam-root: rigid in every state
              matched so far: 1 to 1, rigid, load crosses; open: `proa.beam.beam-root` does not say what it offers; where `proa.main-hull.main-hull.beam-root` sits on its part is not said
                carried by proa.beam.fixed.beam: in every state, on its front from the back at 0 mm 0 mm
                carried by proa.beam.folding.pod-beam: in every state, on its front from the back at 0 mm 0 mm
                carried by proa.main-hull.main-hull.spine: in every state, on its back from the front at ? ?
  fixed       proa.ama-root, proa.ama.ama.ama-root to proa.beam.ama-root: rigid in every state
              matched so far: 1 to 1, rigid, load crosses; open: `proa.ama.ama.ama-root` does not say what it offers; where `proa.beam.ama-root` sits on its part is not said
                carried by proa.beam.fixed.beam: in every state, on its back from the front at 0 mm 0 mm
                carried by proa.beam.folding.ama-beam: in every state, on its back from the front at 0 mm 0 mm
  fixed       proa.ama-side-shrouds, proa.rig.mast to proa.beam: rigid in every state
                carried by proa.beam.fixed.beam: in every state
                carried by proa.beam.folding.ama-beam: in every state
  private     proa.fold, proa.beam.folding.ama-beam to proa.beam.folding.pod-beam: rigid in every state, on its back from the front at 0 mm 0 mm; rigid, turned ? deg about x when folded, on its top from the bottom at 0 mm 0 mm
domain  outline: every connection fixed; 2 variations, each design's to choose (proa.beam.fixed; proa.beam.folding)
```

The click is carried at its hull end by the spine, with no alternative between, and at its beam end by the variation's part.

## Files

- New: `crates/cad-vocab/tests/brief_capabilities.rs`, with 22 tests.
- Changed:
  - `crates/cad-vocab/src/brief.rs`
  - `crates/cad-vocab/src/brief/boxes.rs`
  - `crates/cad-vocab/src/brief/domain.rs`
  - `crates/cad-vocab/src/brief/sheet.rs`: the new verdict's arm
  - `crates/cad-vocab/src/pack/brief.dsl`
  - `crates/cad-mcp/src/server.rs`
  - `crates/cad-mcp/tests/stdio.rs`: one test
  - `crates/cad-vocab/tests/brief_interfaces.rs`, `conceptual_brief.rs`, `brief_variations.rs`: the seven assertions
  - `public-api/cad-vocab.txt`: one line, `Required::EachDesigns`
  - `public-api/budgets.txt`: the cad-vocab reason, number unchanged
  - The V&S's Appendix F, regenerated by `scripts/lexicon-appendix.py`
- `receipts/inbox/cad-core-095.md`: this receipt.
- Not touched: `domains/`, `briefs/`, `docs/eop/EOP-VS-PROA-*`.

## Tests

- `scripts/check-step.sh --paths …`, with paths given one by one, was green on each slice:

  | Slice | Time |
  | --- | --- |
  | S1 | 151 s |
  | S2 | 141 s |
  | S3 | 130 s |
  | S4 | 130 s |
  | S5 | 133 s |

  S1 and S2 were each red once first: S1 on fmt, S2 on clippy `shadow_unrelated`. Both were fixed and rerun.
- S5 ran both appendix `--check`s, F and G: current. The ratchet ran in each check-step.
- `scripts/check-item.sh`, once: **green, total 156 s.**
  - check-all: 124 s, 1362 tests passed, 0 failed.
  - conformance: 29 s, 0 facts differ.
  - demos, substrate map, Euler catalogue, the three appendices, owner text and register: green.

## Deviations (with reasons)

1. **S1 also lets a carrier's end be a module.** That is a token in `alternative_of`, which S2 then replaced. 093's table expects `KIT2` and the proa beam to check with no problem in S1, which needs it.
2. **The realise proof went into S5's commit,** not a slice of its own. The table names it only under "what could break", with no slice. It needed no code, and S5 was the next commit.
3. **`limit`'s gloss is unchanged.** Nothing in it names the assembly form or the long path, so it already reads true for the new form.
4. **A public variant, `Required::EachDesigns`, was added** for the ruled "each design's" line. The ruling names a verdict that is neither met, not met nor not yet testable. The baseline changes in the same commit, and the budget line's reason is updated; the function count is unchanged.
5. **Ran `cargo test -p cad-vocab -p cad-mcp` and `check_brief` between steps,** outside a gate. That was to see red and to diff the six reports before each gated commit. It proves nothing for a commit.

## Open questions

None that block.

## Notes for a later session (AGENTS rule 18)

- **A carried side still asks for its own `:on`.** A side of a capability or an assembly whose own `define` says no `:on` is still asked "where it sits on its part is not said yet (`:on`)", and its click reads "matched so far … not said", even where its carrier says `:on`. This is cad-core-071's behaviour, unchanged here. The proa beam shows it (above).
- **A plain connection carried at both ends.** `Connection::by` holds one carrier per end. `landing_in`, `turn_in` and `moves_in` read `by.first()`, which is right only because a plain connection is carried at one end. If that ever widens, those three need the end.
- **`Connection::untaken`** gives the carried end with no variation taken in an arrangement. `locked_to` uses it in a domain alone. A design's arrangements always take a variation of each group, so it never fires there.
- **The "does not carry it" message is empty** where nothing of that end is taken: ``"`kit.beam-root`:  does not carry it"``. That happens only in a domain's arrangement, where S3 now says "each design's" for `:locked-to`. Another requirement kind (`:clear-of`, `:bears-on`) through such an end would read "not placed", which is not this item's.
- **Baseline method for the stop conditions:**
  1. Copy the HEAD files (`briefs/`, `domains/`, `docs/eop/EOP-VS-PROA-*`, both frozen briefs) into a `git init`ed `/tmp` directory.
  2. Keep a copy of the HEAD `check_brief`.
  3. Rebuild after each slice and `diff` the outputs, with the "checked in" lines dropped.

## R/T

0 open questions · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

- `/tmp/cad095` removed: baseline copies, scratch briefs, gate logs and outputs, about 6 MB.
- `target/` kept: 437 GB free, over the 200 GB line.
- No database touched; no worktree made.
