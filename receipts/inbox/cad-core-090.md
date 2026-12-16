# Receipt: cad-core-090 — ENTRY: a capability's variations in a domain

## ID

cad-core-090, entry item of row T9.5 (dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`: "Owner (2026-12-16 12:45): variations under a capability", the owner's lines of 12:39 and 12:59, "The 20 footer started in the app", "Rulings on cad-core-089" open questions 1 and 2). Branch `main`, HEAD 0e85afe at the start and at the end. Nothing built, nothing committed, **not pushed** (as the prompt says).

## Done

I measured the behaviour on scratch briefs in `/tmp/cad090` (a git-initialised scratch project outside the repository) and propose one form. No stop condition is met; the reasons are under 3. Answers 1 to 8 follow, in order.

### 1. Measured: a domain holding a capability's variations, today

The kit domain, `/tmp/cad090/kit/domains/kit_v1.cad`, is written in today's words. A beam module holds one assembly, `kit.beam.beam`, with two alternatives. `fixed` has one part, `bar`. `folding` has two parts, `inner` and `outer`, and a joint, `hinge`, turned 180° about x `:when folded`. The public connections `beam-root` and `float-root` are made to the assembly and carried by a part of each alternative (`:carried-by`). The states `deployed` and `folded` have to be the **product's**, because a state under an alternative is refused today ("a state is the product's, one name under it"). There is a limit `:when folded` with bound `?`, and a requirement `:locked-to` when sailing.

**Does it check?** Yes, with exit 0. It reads `domain outline: every connection fixed; 2 alternatives not chosen behind them, private`, and both alternatives are judged side by side ("requirements, sailing, taking kit.beam.beam.fixed" and "… taking kit.beam.beam.folding"). Two faults showed up:

- The domain lists `kit.beam.beam: which alternative is not chosen yet, a private choice` under **open questions**. In a domain that is each design's to choose, as a `?` is each design's to give.
- A domain with five capabilities of two variations each is **refused**: "`k` has 32 combinations of alternatives not chosen, and at most 16 are weighed at once". (Scratch `five.cad`.) A domain holds unchosen variations by nature, so the cap of 16 refuses a domain of modest size.

A second scratch domain, `beamkit_v1.cad`, holds the proa's beam in the form proposed under 3, with today's product states. It checks, but reads **conceptual**: "`proa.beam.beam`'s alternatives do not carry the same connections (`proa.beam.beam.fixed` does not carry `proa.ama-stow`)". The folding variation's own stowing connection reaches a part of another capability (the ama). Today that makes it public, so the fixed variation is faulted for not carrying it.

**What the `domain` tool's start text gives** (the cad-mcp binary at `target/release`, called over stdio with `start: skiff`): every statement of the domain in order under the new root, so **both variations, neither chosen**, and the three states at the product. It writes no `choose` and no `prefer` unless the domain has one.

**Designs made from it, as the comparison reads them today** (each made from the start text):

| Design | What it does | Today's `domain` line |
| --- | --- | --- |
| `folds` | chooses `folding`, keeps `fixed` set aside | `every kind here; nothing departs` |
| `foldonly` | chooses `folding`, deletes `fixed` | `15 of its 17 kinds here, 2 left out` (fixed, fixed.bar) |
| `fixedkeep` | chooses `fixed`, keeps `folding` set aside | `every kind here; nothing departs` |
| `fixedonly` | chooses `fixed`, deletes the folding variation, its hinge and its two states | `11 of its 17 kinds here, 6 left out` (deployed, folded, folding, inner, outer, hinge), and `left out limit …external-envelope.width` |
| `neither` | chooses neither (the start text as given) | `every kind here; nothing departs`; under open questions, "which alternative is not chosen yet" |
| `own` | deletes both and chooses its own `telescopic` | `9 of its 17 kinds here, 8 left out, 2 this design's own` |
| `silent` | has the beam module and nothing under it | `6 of its 17 kinds here, 11 left out`, every piece of both variations listed |
| `onepiece` | makes `beam.beam` a part | `8 left out, 1 departs` ("the domain's is an assembly; here, a part") |

So, today:

- **A choice is invisible to the comparison.** Choosing reads the same as not choosing. Deleting the variation set aside reads as "left out", piece by piece, which is the opposite of the owner's ruling (3).
- **The fault that matters most:** `fixedfig` (fixed chosen, the folded limit given 2500 mm) is judged in `folded`, a state the fixed beam does not have, and is breached: `not met … :when folded: 3350 mm, by 850 mm`. A design that chose a fixed beam is held to the folding beam's position.

### 2. A state that belongs to a variation

**What it would take.**

- **(a)** `define <variation>.<name> :kind state` is admitted under an alternative, as well as at the product. Today `node()` in `brief.rs` refuses it.
- **(b)** `:when <name>` resolves by the state's last name, as it does today. A name that is the last name of two states (two positions, or a position and a product state) is refused at check naming both. It then takes the path under the root, `:when beam.beam.folding.folded` (Law 10). I measured that the reader already takes a dotted word in `:when`: it answered "names no state", not a token error.
- **(c)** The arrangements in `boxes.rs` (`arrange`, today the product's states × the combinations of unchosen alternatives) gain, for each combination, one arrangement per **position of a variation it takes**. That arrangement holds the every-state lines and the lines `:when` that position. Positions are not crossed with product states or with each other.
- **(d)** A statement `:when` a position of a variation that the arrangement does not take is not judged. It gets one line, "held only with `kit.beam.beam.folding`; this design takes `kit.beam.beam.fixed`". That is not a gap and not a fault.
- **(e)** A connection whose every line holds only in positions of one variation is that variation's own. It is not a public connection the other variations must carry. This is the `ama-stow` case under 1.

**What a design that chose fixed says of folded and deployed.** Nothing. They are under `beam.beam.folding`, which is set aside or absent. Its `limit … :when folded`, kept set aside, reads "held only with …". If deleted along with the variation, it is gone, as the design's own line. Either way `fixedfig` is no longer breached.

**Two capabilities with positions of their own** (the beam folded or deployed; a rudder raised or down) combine **by sum, not by product**: each position is judged with the rest of the product in its every-state lines, one position at a time. That makes N₁ + N₂ arrangements, not N₁ × N₂, and no pairing needs naming. A pairing that matters (folded *and* raised, to trailer) is a product state that **takes** both. No existing word or slot carries that:

- `:when` puts a statement in one state; it does not make a state out of two.
- `choose` and `prefer` pick variations, not positions.

So the one addition proposed, held back until a design asks for it (the lathe: gear × clutch), is a slot on a product state's `define`: `define kit.trailering :kind state :takes folded raised`. It is not in the slices under 8 unless ruled.

**What breaks, or must be re-read:**

- `state_declared` and `states_of` read the product's states by last name.
- `moves_in_every`: "a movement allowed in every one of the product's states is no state's own". "Every state" becomes the product's states plus the positions taken. Existing briefs have no positions, so they are unchanged.
- The sheets: one per arrangement, so a position gets a sheet of its own.
- `realise`: a drawn design's state is matched to the brief's by name (`realise.rs` around line 1210). A drawn design that draws `folded` must find a position. By last name, with the same Law 10 refusal, this needs no new ruling; if it cannot be done so, the slice stops.
- The combination cap: see 5 and slice S6.
- The `ama-stow` publicity: (e) above.

### 3. The proposed form

**Form 1, proposed: a variation is an alternative of the capability's assembly.** The capability is a module. It holds one assembly, named for the thing, whose public side (its interfaces and the connections made to it) every variation keeps. Each variation is `:kind alternative` under that assembly, with its own parts, inner joints and **its own states**. A design takes one with `choose`, as today.

Words added: **none**. One widening: a state may sit under an alternative. Everything else (`:carried-by`, `choose`, set aside, side by side) is today's checked machinery, measured under 1.

**Form 2, considered and not proposed: alternatives directly under the module** (`proa.beam.folding`, as the owner spelt it). It would need a module to carry public interfaces and connections of its own. That reverses the module's ruled shape ("one name under the product, no box and no connections of its own", owner 2026-12-03, cad-core-055) and would need `:carried-by` from a module. Form 1 costs one path segment (`beam.beam.folding`) and changes no ruling. So the two forms are **not** equally good, and this is no halt. The owner's `beam.folding` is read as shorthand for `beam.beam.folding` (open question 1).

**The kit, in the proposed form:**

```
define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides "floats the crew"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.float :kind module :provides "steadies the hull"
define kit.float.float :kind part :envelope ? ? ?
define kit.beam :kind module :provides "joins the float to the hull"
define kit.beam.beam :kind assembly
connect kit.beam.beam :to kit.hull.hull :as beam-root
connect kit.float.float :to kit.beam.beam :as float-root
\ variation: fixed
define kit.beam.beam.fixed :kind alternative
define kit.beam.beam.fixed.bar :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.beam.fixed.bar :on back :from front
connect kit.float-root :carried-by kit.beam.beam.fixed.bar :on bottom :from top :at ? ?
\ variation: folding; two parts, a joint, two positions
define kit.beam.beam.folding :kind alternative
\ new: a state may be a variation's (refused today)
define kit.beam.beam.folding.deployed :kind state
define kit.beam.beam.folding.folded :kind state
define kit.beam.beam.folding.inner :kind part :envelope ? ? ?
define kit.beam.beam.folding.outer :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.beam.folding.inner :on back :from front
connect kit.float-root :carried-by kit.beam.beam.folding.outer :on bottom :from top :at ? ?
connect kit.beam.beam.folding.outer :to kit.beam.beam.folding.inner :as hinge :on back :from front
connect kit.hinge :turned 180 deg :about x :on top :from bottom :when folded
\ the folding beam's, because its :when is a state of that variation
limit   kit.external-envelope.width :at-most ? mm :when folded
require kit.float.float :locked-to kit.hull.hull :when sailing
```

**The proa's beam** (a part of `domains/proa_v2`, if ruled; read from `domains/proa_v1.cad` and 27.8; written as `/tmp/cad090/form/domains/beamkit_v1.cad`, which checks with today's product states):

```
define  proa.beam :kind module :provides "joins the ama to the main hull" :rests-on "20, 23.3"
define  proa.beam.beam :kind assembly :rests-on "23.3"
define  proa.beam.beam.beam-root :kind interface :crosses load :rests-on "20, 23.3"
define  proa.beam.beam.ama-root  :kind interface :crosses load :rests-on "20, 23.3"
connect proa.beam.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root :rests-on "20, 23.3"
connect proa.ama.ama.ama-root :to proa.beam.beam.ama-root :as ama-root :rests-on "20, 23.3"
connect proa.rig.mast :to proa.beam.beam :as ama-side-shrouds :rests-on "23.4, 24"
\ fixed
define  proa.beam.beam.fixed :kind alternative :rests-on "23.3"
define  proa.beam.beam.fixed.beam :kind part :envelope ? ? ? :rests-on "23.3"
connect proa.beam-root :carried-by proa.beam.beam.fixed.beam :on front
connect proa.ama-root :carried-by proa.beam.beam.fixed.beam :on bottom :at ? ?
connect proa.ama-side-shrouds :carried-by proa.beam.beam.fixed.beam
\ folding: the pod beam, the forked ama beam, four sockets, the linkage; deployed and folded (27.8)
define  proa.beam.beam.folding :kind alternative :rests-on "27.8"
define  proa.beam.beam.folding.deployed :kind state :rests-on "27.8"
define  proa.beam.beam.folding.folded   :kind state :rests-on "27.8"
define  proa.beam.beam.folding.pod-beam :kind part :envelope ? ? ? :rests-on "27.8"
define  proa.beam.beam.folding.ama-beam :kind part :envelope ? ? ? :rests-on "27.8"
connect proa.beam-root :carried-by proa.beam.beam.folding.pod-beam :on front
connect proa.ama-root :carried-by proa.beam.beam.folding.ama-beam :on bottom :at ? ?
connect proa.ama-side-shrouds :carried-by proa.beam.beam.folding.pod-beam
define  proa.beam.beam.folding.pod-beam.beam-sockets :kind interface :offers face :on back :off 2 :spaced ? mm :along length :crosses load :rests-on "27.8"
define  proa.beam.beam.folding.ama-beam.beam-sockets :kind interface :offers face :on front :off 2 :spaced ? mm :along length :crosses load :rests-on "27.8"
connect proa.beam.beam.folding.ama-beam.beam-sockets :to proa.beam.beam.folding.pod-beam.beam-sockets :as beam-sockets :rests-on "27.8"
connect proa.beam-sockets :released :when folded :rests-on "27.8"
connect proa.beam.beam.folding.ama-beam :to proa.beam.beam.folding.pod-beam :as fold-linkage :rests-on "27.8"
connect proa.fold-linkage :turned 270 deg :about x :on top :from bottom :at 0 mm ? mm :when folded :rests-on "27.8"
connect proa.ama.ama :to proa.beam.beam.folding.pod-beam :as ama-stow :turned 270 deg :about x :on bottom :from top :at 0 mm ? mm :envelope ? mm ? mm ? mm :when folded :rests-on "27.8"
limit   proa.external-envelope.width :at-most ? mm :when folded :rests-on "26, 27.8"
require proa.ama.ama :locked-to proa.main-hull.main-hull :when deployed :rests-on "27.8"
require proa.ama.ama :clear-of proa.main-hull.main-hull :when folded :rests-on "27.8"
require proa.beam.beam.folding.pod-beam :needs loads :says "the single beam is properly engineered: it is not designed to fail, and no second load path is sought" :rests-on "27.8"
```

Notes on that text:

- `ama-stow` is the variation's own by rule 2(e): its one line holds only `:when folded`.
- The designs have a third position, `folding`, in which the linkage `:allows turn`; the owner named two. See open question 2.

**No inheritance.** A design still holds every statement it has: the variation it takes, written out, and a `choose` line. Whether it keeps the variations it set aside is its own affair, and under 4 both read the same. **A design stays readable without its domain**: the variation, its states and its choice are all in the design's own lines.

**Stop conditions:**

- **An existing brief's meaning:** kept, under 7.
- **A law:** none changed. Law 10: resolution by last name or path, refused where ambiguous. Law 11: a state is not a mode flag, no more than the product's states are. Law 12: an unchosen variation is "each design chooses", never a guess.
- **A design unreadable without its domain:** no.
- **Two forms equally good:** no, by the reasons above.

### 4. The comparison, by the owner's ruling: report lines

The rule:

- The domain's kinds and statements that belong to a variation are compared **only if the design takes that variation**. A statement belongs to a variation if its subject or either end is under it, or its `:when` is one of its states.
- The totals count the domain's common kinds plus those of the variations the design takes.
- Nothing is said of the variations not taken.

Each line is given with the same kit design measured today:

- **Chose a variation the domain has** (`folds`, `foldonly`; today `foldonly` reads 2 left out):
  ```
  domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
    chose      foldonly.beam.beam.folding, the domain's variation of foldonly.beam.beam
  ```
  With `fixedonly` (today 6 left out and the folded limit left out), the same two lines naming `fixed`. The limits read 1 of its 1, because the folded limit is the folding variation's.
- **Chose none yet** (`neither`; the start text as given):
  ```
  domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
    not chosen neither.beam.beam: the domain's 2 variations (fixed, folding) are here, each compared
  ```
  Under open questions, as today: "`neither.beam.beam`: which alternative is not chosen yet". In a design that is a gap; in a domain it moves under "each design chooses it".
- **Has an implementation of its own** (`own`; today 8 left out):
  ```
  domain  kit (../domains/kit_v1.cad): 9 of its 9 kinds here, 0 left out, 2 this design's own, 0 depart
    chose      own.beam.beam.telescopic, this design's own variation of own.beam.beam
    its own    own.beam.beam.telescopic, own.beam.beam.telescopic.tube
  ```
- **Is silent** (`silent`; today 11 left out, piece by piece):
  ```
  domain  kit (../domains/kit_v1.cad): 6 of its 9 kinds here, 3 left out, 0 this design's own, 0 depart
    left out   silent.beam.beam, silent.beam-root, silent.float-root: the domain's; this design has none
    variations silent.beam.beam: the domain's 2 (fixed, folding); this design has none of them
  ```
  The design's choice of an implementation is unsaid. The variations are named once, as guidance, and not counted. Silent is still not told apart from chosen-to-leave-out; that is the separate row.

The `domain` tool's `designs` list (`designs_of`) takes the same counts.

### 5. Starting a design when a capability has variations

| | **All variations, none chosen** (today's behaviour) | **Only after choosing** (`start` takes the variations chosen) |
| --- | --- | --- |
| To a session | One call, a longer text. The session then chooses, or leaves unchosen, with the designer. Setting aside or deleting reads the same under 4. A domain past 16 combinations gives a start text that is refused until one is chosen, unless the cap is handled (S6). | It must put every choice to the designer before the file exists: one question per capability with variations, all before any check. |
| To the designer | Sees every known way the kind has been built, which is the "massive time saver". Can stay with the big picture, the choice being a named open question (owner: "undefined is first class"). | A smaller file, already decided. But the designer must decide implementations before seeing the whole, which is against "ignore detail, go after the big picture". |

**Recommended: all of them, none chosen.** It is the start text as built (it needs no change) and it keeps the choice a visible, named open question. A design that has chosen can delete the variations it set aside, at no cost in the comparison. The cap is handled in S6.

### 6. Against the real case: the 20 footer's 65 carried-over statements

Counted statement by statement against the table in `receipts/inbox/proa-20-step4.md`, with the 20 footer at HEAD (md5 7a95130c…, the receipt's). This is a classification, not a run. If the proa's domain held the folding beam, boards in cassettes, the lee collar and the spine-first structure as variations, **44 of the 65** would have come from the domain, each with `?` where the 20 footer gives section 11's figures, like the 14 "completed" ones:

- **Folding beam: 19.** Rows 2, 3 (folding, folded, as its positions); 20, 21 (the two beams); 23, 24 (the root); 25 to 29 (the sockets); 30, 31 (the linkage); 32 (ama-stow); 33; 86 (the folded width limit); 89, 90, 91.
- **Lee collar: 5.** Rows 9 to 13. Row 13, `released :when folded`, names the folding beam's position from another capability's variation; it is judged only when both are taken (rule 2(d)).
- **Spine-first structure: 8.** Rows 14, 15, 16, 81 to 84, and 92. Row 16 is now the owner's sleeping pods, 13:03Z, uncommitted: firmly 7.
- **Boards in cassettes: 12.** Rows 45 to 48, 50, 51 to 54, 58, 93, and 56 (`released :when folded`, as row 13).

**Not from the domain: 21.**

- The 17 foil statements (59, 62, 63, 66 to 68, 70 to 75, 78 to 80, 94, 95), because the foils were not in the four. As a variation of their own they would give 61.
- The `aground` state and its two releases (4, 49, 57). Aground is a product state of 27.6, not a variation's position.
- The ama board's trim `:considered` (55), which is the 20 footer's own question.

The 4 domain statements the 20 footer dropped (`beam.beam` and its interfaces and click) become the fixed variation's and are not dropped: the design sets them aside or deletes them.

The paths would not be the 39 footer's. `beam.pod-beam` becomes `beam.beam.folding.pod-beam`, and the lee collar, cassettes and skeleton each gain an assembly and a variation segment. Read by the delta, that is gone and new, never re-bound (Law 10).

### 7. How every existing brief keeps reading as it does

- **No existing brief has a state under an alternative**, because it is refused today. Every product state keeps its meaning. With no positions, `arrange`, `moves_in_every`, the sheets and `realise` are unchanged.
- **The comparison changes only for a design whose domain has alternatives.** `domains/proa_v1.cad` has none, and no test file holds both `:kind domain` and `:kind alternative` (by grep). So `briefs/proa.cad` and `briefs/proa-20.cad` read as they do. Their current lines, from HEAD copies: the 39 footer 20 of 24, 4 left out, 41 own, 3 depart; the 20 footer 21 of 24, 3 left out, 43 own, 3 depart.
- **Matching a limit by measure and state** (ruled on cad-core-089 open question 1) leaves both proa designs the same. The domain's two limits are `external-envelope.length` in every state and `sailing-span :when sailing`, and both designs have the same two. Their `external-envelope.width :when folded` is their own either way.
- **Unchosen alternatives in a design** stay crossed and capped exactly as today (the 20 footer's `foils.layout` is one assembly, so it is unchanged). Only a domain stops crossing (S6).

**What would change in the proa's domain and designs** (read only; nothing written):

- A `proa_v2.cad` beside v1 would hold:
  - `beam.beam` as an assembly with `fixed` and `folding`;
  - an assembly with a lee-collar variation under `leeward-buoyancy`;
  - one with a cassettes variation under `lateral-plane`;
  - a structure capability, a new module, with `spine-first`.
- The designs would each gain a `choose` per capability, move their parts under the variation's path, and lose the product states `folding` and `folded` to the beam's positions.
- Each `:when folded` line keeps its words.
- Worked through by the domain delta (cad-core-080), statement by statement.

### 8. The build as slices

Each slice is gated by `scripts/check-step.sh` with its own test files named. The item is gated by `scripts/check-item.sh`. Every slice stops if either frozen brief's report changes or if a corpus problem text changes.

| | What | Code areas | Stops if | Rulings it touches |
| --- | --- | --- | --- | --- |
| S1 | A limit matched by its measure **and its state**; a design's further limit on the same measure in another state is its own | `brief/domain.rs` `statements()` (drop the `filter(\|_\| required)` on `when`), `Key::said` | Either proa design's line changes (shown under 7 not to) | cad-core-089 OQ1; cad-core-080 |
| S2 | `conduct` says in every case which project's domains it lists: the root fixed by a path (named), the repository it was built from (named, as now), or "no project found: no domains listed" | `cad-mcp/src/server.rs` `listed()`, `domains_in()`; `conducted` text | A test would have to read `domains/` (rule: no test reads it); use the `test-fixtures` scratch repository | cad-core-089 OQ2; cad-core-081 |
| S3 | A state under an alternative: admitted, resolved by last name, refused where ambiguous, with the path under the root accepted | `brief.rs` `node()`, `state_declared()`, `Concept` (a state's owner) | A product state's reading changes | cad-core-047 (states are the product's), cad-core-049 |
| S4 | Positions as arrangements: one per position of a variation taken, not crossed; `:when` a position not taken reads "held only with …"; a connection held only in one variation's positions is that variation's own | `brief/boxes.rs` `arrange`, `states_of`, `free_to_move` / `moves_in_every`; `brief.rs` `carries`, `differing`; `brief/sheet.rs`; `brief/realise.rs` (state matching) | `realise` cannot match a drawn state to a position by its last name without a new ruling | cad-core-054-R1 (public/private), cad-core-058 ruling 1 and cad-core-060 (free to move), cad-core-066 |
| S5 | The comparison by variation: lines "chose", "not chosen", "its own variation", and the silent "variations" line; totals over the common kinds plus the variations taken; `designs_of` counts the same | `brief/domain.rs` `compared`, `kinds`, `statements_compared`, `Section` Display, `designs_of` | A design without variations reads differently | owner 12:45 (3); cad-core-079, -080 (left out, own, departs), -085 |
| S6 | A domain's variations: "each design chooses it", not an open question; a domain's alternatives judged each alone, not crossed (no cap); the start text unchanged (all variations); `nouns` shows each capability's variations and positions | `brief.rs` questions and `too_many_combinations` (skip a domain); `brief/boxes.rs` `combinations` (a domain); `brief/domain.rs` `nouns`; the MCP `domain` description | The cap's refusal text changes for a design | cad-core-079, -081; the combination cap (cad-core-050) |
| S7 | The pack's glosses (`define`, `limit`, `choose`) say all of the above; Appendices F and G regenerated (AGENTS 20a); the public-API ratchet lines moved in the commits that move them | `pack/brief.dsl`, `scripts/lexicon-appendix.py`, `scripts/coverage-appendix.py`, `public-api/` | An appendix is out of step | rule 14 (ratchet), rule 13 (appendices in place) |

`:takes` (pairing positions in a product state) is **not** a slice until ruled (open question 3).

## Files

- `receipts/inbox/cad-core-090.md`: new; the only file this session wrote in the repository.
- **Read only:** `AGENTS.md`; the dispatch's named parts; the V&S's "Public and private" and "A domain, and designs made from it"; `crates/cad-vocab/src/pack/brief.dsl`; `crates/cad-vocab/src/brief.rs` and `brief/{domain,boxes,realise}.rs` (the parts named); `domains/proa_v1.cad`; `briefs/proa.cad`; `briefs/proa-20.cad`; `receipts/inbox/proa-20-step4.md`. Also `crates/cad-mcp/src/server.rs` (how `start` and `conduct` list), `scripts/check-brief.sh` and `docs/eop/EOP-RECEIPT-CONTRACT.md`, to run the tools and to write this receipt.
- **Scratch, outside the repository:**
  - `/tmp/cad090/`: the kit domain and eight designs, `five.cad`, `beamkit_v1.cad`, and HEAD copies of the proa's domain, both designs and the V&S, made with `git show` and `cp`, never written back;
  - a 25-line stdio MCP driver.
  - Removed at the end; the kit's text is under 1 and 3.

## Tests

- **No tests were run; nothing was built** (entry item).
- `scripts/check-brief.sh` was run on the scratch briefs and on HEAD copies of the proa designs.
- The `domain` tool was run from the existing `target/release/cad-mcp`.
- **The prompt's gate, `git status` showing the receipt alone, is not met as written, and not by this session.** `git status` shows the receipt as untracked. It also shows `briefs/proa.cad` and `briefs/proa-20.cad` modified: the owner's app was editing both during this session (sleeping pods, ring frames, and interfaces moved onto the skeleton, 13:03Z). And it shows `.DS_Store`, `briefs/proa.cad.bak` and `substrate/.DS_Store` untracked, which were there at the session's start. None of these were touched.
- The receipt is left uncommitted so that the gate reads as the prompt states it.

## Deviations (with reasons)

1. **Files read beyond the list.** I read `crates/cad-mcp/src/server.rs` (`domain`'s `start` and `conduct`'s listing, for 5 and S2), `scripts/check-brief.sh` (to run the measure) and the receipt contract. Without them the measurement and the slices could not be stated.
2. **The proa count (6) is by classification** against the step-4 receipt's per-statement table, not by a run. A run would have needed a proa v2 domain written in a form that does not yet check (states under a variation).
3. **The gate under Tests** is not met as written, because of the owner's own edits in progress. Reported, not touched.

## Open questions

1. **The path.** Is the owner's `beam.folding` read as `beam.beam.folding` (capability, its one assembly, its variation: Form 1, no ruling moved)? Or should a module hold alternatives directly (Form 2, which reverses the module's ruled shape of cad-core-055)?
2. **The folding beam's positions.** Is it two (deployed, folded), as the owner said, or three, keeping `folding`, the transit in which the linkage allows its turn, as both designs have? A transit is where "positions that move by design" begins.
3. **`:takes`.** Is a product state that takes positions of several variations (`define kit.trailering :kind state :takes folded raised`) ruled now, or held until the lathe asks?
4. **A domain's variations judged each alone, not crossed** (S6). Ruled? It removes the cap of 16 for a domain only; a design's unchosen alternatives stay crossed and capped.
5. **Structure as a variation.** The owner's 13:03Z change puts other capabilities' interfaces on the skeleton's parts (`beam-root` on `skeleton.spine`). If the spine-first structure is a variation, where another capability's interface lands depends on it. That is a click whose far end differs by variation. Either the structure is a variation of the main hull's capability, with the hull's interfaces carried by the spine (`:carried-by`), or such a click reads as a departure. Which?
6. **Aground and the foils.** Should aground be a position of the cassettes variation, or stay a product state? Should the foils be a capability with variations in the proa's domain? These decide 3 and 17 of the 21 not counted under 6.

**Notes for a later session** (AGENTS rule 18):

- A scratch project needs `git init` so that `:domain` resolves "within the project". `scripts/check-brief.sh <file>` then gives the domain section.
- The `domain` tool's start text can be had without the app by driving `target/release/cad-mcp` over stdio: send `initialize`, then `tools/call domain {path, start}`.
- `:when` already reads a dotted word, so S3 needs no reader change.
- `arrange` in `boxes.rs` is the one place states × combinations is formed; `too_many_combinations` in `brief.rs` is the cap.

## R/T

6 open questions raised · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

`/tmp/cad090` removed. No `target/` cleaned: no tests ran, and 434 GB is free.
