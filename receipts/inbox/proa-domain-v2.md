# Receipt: the proa's domain with variations, domains/proa_v2.cad (beam first)

Design conversation, 2026-12-16. Server build 0c1002c847c4 (conduct: current, tree clean).

## What was proposed, and what the owner ruled

- 14:52Z: one beam, two variations, fixed or folding. The pod beam and the ama beam are not variations.
- 14:53Z: the folding variation's two parts are named in the domain as the designs name them, pod-beam and ama-beam.
- 14:54Z: the folding beam has two positions, folded and deployed. The designs keep their transit state, `folding`, as their own.
- 15:00Z: "so beam.folding or beam.fixed - i see it as a taxonomy". Build c72ed582b322 refused alternatives under a module, so the owner chose to change the engine first (decision card, 15:02Z). That became cad-core-095.
- 16:27Z: go-ahead on build 0c1002c (cad-core-095). The main hull is an assembly. The spine carries the hull's end of the beam's root.

## What was written

- `domains/proa_v2.cad`, new, beside v1, which is unchanged.
  - `proa.beam` has `fixed` (part `beam`) and `folding` (parts `pod-beam` and `ama-beam`; positions `deployed` and `folded`; the joint `fold`, turned `? deg` when folded; the folded-width limit of `? mm`).
  - `beam-root`, `ama-root` and `ama-side-shrouds` are the capability's, each carried by a part of each variation. In folding, the shrouds land on the pod beam, as both designs have them (my choice).
  - `proa.main-hull.main-hull` is an assembly.
  - Nothing else changed. It still names V&S v0.30.
- `briefs/proa.cad` and `briefs/proa-20.cad` name the v2 domain.
  - Each takes `choose <R>.beam.folding`:
    - the 39 footer, "it folds afloat to motor into and out of a marina berth" (27.8);
    - the 20 footer, "it is there to prove the folding mechanism" (11.1).
  - The beam parts move under `beam.folding`. The product state `folded` becomes the position `beam.folding.folded`.
  - `beam-root` is carried by the pod beam and by the spine (`:at ? ?`). `ama-root` is carried by the ama beam, and `ama-side-shrouds` by the pod beam.
  - The hull's other joints (lee collar, dagger cassettes, foil sockets, hull-end shrouds and stays) are carried by a new part, `main-hull.main-hull.skin`, which holds the hull's old box and is the ground.
  - The spine and its connections moved under `main-hull.main-hull`. `fold-linkage` was renamed `fold`, the domain's name.

## The three engine reports

1. v2 alone: 0 errors, 44 statements, all resting on the V&S, 11 with something chosen. "domain outline: every connection fixed; 2 variations, each design's to choose (proa.beam.fixed; proa.beam.folding)".
2. v2 against v1. The tool refuses a domain asked alone: "no delta / `proa` names no domain (`:domain`): there is nothing to compare". Asked through the 39 footer: "4 read differently, 11 gone, 3 new, 23 read the same". The direction is reversed: v2's statements read as "was" and "gone", and v1's as "is" and "new".
3. The designs, each with 0 errors:
   - 39 footer: 148 statements. "27 of its 29 kinds here, 2 left out, 66 this design's own, 2 depart". It departs at mast-step and at fold (rigid in every state against "not said in every state"; and turn about x when folding).
   - 20 footer: 149 statements. "28 of its 29 kinds here, 1 left out, 64 this design's own, 2 depart", the same two.
   - beam-root, ama-root and ama-side-shrouds no longer depart.

## What the lexicon could not say, or read oddly

- No landing inside a part. The spine cannot be placed in the skin, and the beam root's place on it is `?`. So the pod beam, the ama beam, the ama and the mast are not placed in either design. On the 39 footer, the folded-width limit now reads "met so far 2440 mm" with the ama out of the box, and the earlier "ama-root does not close" no longer shows.
- A domain cannot be asked for its delta against another version of itself, only through a design, and that delta reads reversed.
- "interface proa-20.beam.ama-root: placed, on `proa-20.ama.ama.ama-root`; its part `proa-20.beam` is not" calls the module its part.
- Known: a carried side is still asked for its own `:on`.

## The domain's fold, v3: stopped (2026-12-16 ~16:50Z)

The owner's word at 16:34Z: "1 change the domain 2 folding is a version of a beam - and it has 2 positions deployed and folded". The domain should say only that the ama beam folds on the pod beam, in two positions, and that how the joint holds in each position is each design's.

Drafts are written but not committed: `domains/proa_v3.cad` (v2 with the fold changed; names V&S v0.34) and `docs/eop/EOP-VS-PROA-001_v0.34.md` (one 23.3 bullet in the owner's words, a how-differs mark and a revision row; nothing else changed). The briefs were pointed at v3 and checked, then put back on v2 and v0.33.

**What was tried, and what the engine printed (build 0c1002c847c4)**

1. `connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold :considered "…"` on one line was refused: "a connection is said considered on a line on its own path: `connect <name> :considered \"what is undecided\"`, not on `proa.beam.folding.ama-beam`'s".
2. A plain join, `connect … :as fold`, with no landing and no movement, then `connect proa.fold :considered "how the joint holds deployed and folded, a linkage or a socket, is each design's"`.
   - v3 alone: 0 errors. The engine reads it as "considered  proa.fold, … : rigid in every state", and the domain's stage drops to "conceptual: 1 connection considered (proa.fold)".
   - Both designs: 0 errors. The fold now departs on three lines instead of two:
     - "the domain's is rigid in every state; here, not said in every state"
     - "the domain's is rigid when folding; here, turn about x when folding"
     - "the domain's is rigid when folded; here, rigid, turned 270 deg about x when folded"
   - 39 footer: 27 of 29 kinds, 2 left out, 66 own, 2 depart. 20 footer: 28 of 29, 1 left out, 64 own, 2 depart.

**Finding for the engine.** A connection that states no movement reads "rigid in every state", and `:considered` does not change that. It also says "undecided", not "each design's". The lexicon has no way to say "joined, how it holds in each position is each design's". So a design's linkage departs from a domain that never said how the joint holds. Stopped here, as instructed.
