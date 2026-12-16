# Receipt: proa-20, step 4 (start the 20 footer)

## ID

Owner's message of 2026-12-16 12:22Z, step 4: start the 20 footer from the proa's domain. It serves the proa's design conversation (EOP-VS-PROA-001 v0.30, section 11). Written as asked at 12:35Z.

## Done

- Called `conduct`. The running server reports build 3ff9563f6847 with the tree modified, and says "a newer build is on disk: quit and reopen the app". I went ahead on the owner's word of 12:27Z, so every check below was run on that build.
- Called `domain` with the full path /Users/adamtc007/dev/cad-engine/domains/proa_v1.cad (the owner's workaround), with start `proa-20`. Wrote what it gave to briefs/proa-20.cad.
- Gave the product line `:rests-on "11, 27"`, because 11.3 takes every part of 27.
- Added the fold, the four beam sockets, the boards in cassettes, the spine-first structure and the lee collar. Their structure, names and interfaces are the 39 footer's statements; every figure is from section 11, and `?` where section 11 gives none.
- Left out the crossing and its stores, the accommodation and sleeping pods, the jury rig, the thrusters, and the 39 footer's storm provisions. The 20 footer keeps raft (the domain's state) and aground (27.6).
- The foils are both layouts as alternatives of `foils.layout`, neither chosen: `self-pitching` (a lifting foil and two end foils) and `c-foils` (the pair, one down at a time, in the end sockets). There are three sockets: the lifting-foil socket amidships, and the end-foil sockets at x = ±1500.
- Checked it.

## Report lines (check of briefs/proa-20.cad)

```
design  conceptual: 4 connections considered (proa-20.ama-board-cassette; proa-20.lifting-foil-socket; proa-20.end-foil-sockets; proa-20.skin-landings); `proa-20.foils.layout`'s alternatives do not carry the same connections (`proa-20.foils.layout.c-foils` does not carry `proa-20.lifting-foil-socket`)
sources  of 97 statements, 97 rest on the V&S, 11 hold something chosen, 0 say neither
its own part of the V&S  11, 27: each statement naming no section rests on it
domain  proa (../domains/proa_v1.cad): 21 of its 24 kinds here, 3 left out, 43 this design's own, 4 depart
  left out   proa-20.beam.beam, proa-20.beam.beam.beam-root, proa-20.beam.beam.ama-root: the domain's; this design has none
  limits and requirements: 4 of its 4 here, 0 left out, 6 this design's own
  departs    proa-20.beam-root: the domain's joins proa.beam.beam.beam-root to proa.main-hull.main-hull.beam-root; here, proa-20.beam.pod-beam.beam-root to proa-20.main-hull.main-hull.beam-root
  departs    proa-20.ama-root: the domain's joins proa.ama.ama.ama-root to proa.beam.beam.ama-root; here, proa-20.ama.ama.ama-root to proa-20.beam.ama-beam.ama-root
  departs    proa-20.ama-side-shrouds: the domain's joins proa.rig.mast to proa.beam.beam; here, proa-20.rig.mast to proa-20.beam.pod-beam
  departs    proa-20.ama.ama: here, also locked to proa-20.main-hull.main-hull when sailing and clear of proa-20.main-hull.main-hull when folded; the domain's has none like it
```

The fourth departure is the engine defect the owner named (a further requirement in another state reads as a departure). It is left as it reads.

The check gave no errors and no diagnostics. Only the ama is placed in the boxes, because every other box waits on a `?`. In every state, the length limit is met so far: 4300 against 6100. Folded, the width limit is met so far: 500 against 2030. Sailing, the span is not yet testable.

## Where each of the 97 statements came from

- **25 from the domain's start text:**
  - 11 as given;
  - 14 completed, with figures from section 11 added, or the 39 footer's :offers, :on and :at, or the 39 footer's ends for the beam's connections.
- **65 from the 39 footer:**
  - 58 at the same path;
  - 7 moved under `foils.layout`, so that both layouts can carry them.
- **7 new:** the layout assembly, its two alternatives, the c-foil part, and three `:carried-by` lines.

Four statements of the start text were dropped: `beam.beam`, its two interfaces, and its `beam-root` connection. The 39 footer's `pod-beam` and `ama-beam` replace them.

Not carried from the 39 footer:
- the sleeping pod and its cells (left out);
- the 39 footer's `:considered` on the end-foil sockets (swapped or turned, which the two alternatives now stand for). It is replaced by "whether a pair of sockets at each station (11.3, 3.4 point 13)".

| # | Line | Statement | From |
| --- | --- | --- | --- |
| 1 | 23 | `define sailing :kind state` | start, as given |
| 2 | 24 | `define folding :kind state` | 39 footer |
| 3 | 25 | `define folded :kind state` | 39 footer |
| 4 | 26 | `define aground :kind state` | 39 footer |
| 5 | 27 | `define raft :kind state` | start, as given |
| 6 | 32 | `define main-hull :kind module` | start, as given |
| 7 | 33 | `define main-hull.main-hull :kind part` | start, completed |
| 8 | 36 | `define leeward-buoyancy :kind module` | start, as given |
| 9 | 37 | `define leeward-buoyancy.lee-collar :kind part` | 39 footer |
| 10 | 38 | `define main-hull.main-hull.collar-bolt-ropes :kind interface` | 39 footer |
| 11 | 39 | `define leeward-buoyancy.lee-collar.collar-bolt-ropes :kind interface` | 39 footer |
| 12 | 40 | `connect leeward-buoyancy.lee-collar.collar-bolt-ropes :as collar-bolt-ropes` | 39 footer |
| 13 | 41 | `connect collar-bolt-ropes :when folded :released` | 39 footer |
| 14 | 48 | `define skeleton :kind module` | 39 footer |
| 15 | 49 | `define skeleton.spine :kind part` | 39 footer |
| 16 | 50 | `define skeleton.stowage-tube :kind part` | 39 footer |
| 17 | 53 | `define ama :kind module` | start, as given |
| 18 | 55 | `define ama.ama :kind part` | start, completed |
| 19 | 59 | `define beam :kind module` | start, as given |
| 20 | 60 | `define beam.pod-beam :kind part` | 39 footer |
| 21 | 62 | `define beam.ama-beam :kind part` | 39 footer |
| 22 | 65 | `define main-hull.main-hull.beam-root :kind interface` | start, completed |
| 23 | 66 | `define beam.pod-beam.beam-root :kind interface` | 39 footer |
| 24 | 67 | `connect beam.pod-beam.beam-root :as beam-root` | 39 footer |
| 25 | 71 | `define beam.pod-beam.beam-sockets :kind interface` | 39 footer |
| 26 | 72 | `define beam.ama-beam.beam-sockets :kind interface` | 39 footer |
| 27 | 73 | `connect beam.ama-beam.beam-sockets :as beam-sockets` | 39 footer |
| 28 | 74 | `connect beam-sockets :when folding :released` | 39 footer |
| 29 | 75 | `connect beam-sockets :when folded :released` | 39 footer |
| 30 | 77 | `connect beam.ama-beam :as fold-linkage :when folding` | 39 footer |
| 31 | 78 | `connect fold-linkage :when folded` | 39 footer |
| 32 | 80 | `connect ama.ama :as ama-stow :when folded` | 39 footer |
| 33 | 83 | `define beam.ama-beam.ama-root :kind interface` | 39 footer |
| 34 | 84 | `define ama.ama.ama-root :kind interface` | start, completed |
| 35 | 85 | `connect ama.ama.ama-root :as ama-root` | start, completed |
| 36 | 90 | `define rig :kind module` | start, as given |
| 37 | 91 | `define rig.mast :kind part` | start, completed |
| 38 | 92 | `define main-hull.main-hull.mast-step :kind interface` | start, completed |
| 39 | 93 | `define rig.mast.mast-step :kind interface` | start, completed |
| 40 | 94 | `connect rig.mast.mast-step :as mast-step` | start, completed |
| 41 | 97 | `connect rig.mast :as ama-side-shrouds` | start, completed |
| 42 | 98 | `connect rig.mast :as hull-end-shrouds` | start, completed |
| 43 | 99 | `connect rig.mast :as stays` | start, as given |
| 44 | 104 | `define lateral-plane :kind module` | start, as given |
| 45 | 105 | `define lateral-plane.dagger-rudder :kind part` | 39 footer |
| 46 | 106 | `define main-hull.main-hull.dagger-cassettes :kind interface` | 39 footer |
| 47 | 107 | `define lateral-plane.dagger-rudder.dagger-cassettes :kind interface` | 39 footer |
| 48 | 108 | `connect lateral-plane.dagger-rudder.dagger-cassettes :as dagger-cassettes` | 39 footer |
| 49 | 109 | `connect dagger-cassettes :when aground :released` | 39 footer |
| 50 | 110 | `connect dagger-cassettes :when raft :released` | 39 footer |
| 51 | 111 | `define lateral-plane.ama-board :kind part` | 39 footer |
| 52 | 112 | `define ama.ama.ama-board-cassette :kind interface` | 39 footer |
| 53 | 113 | `define lateral-plane.ama-board.ama-board-cassette :kind interface` | 39 footer |
| 54 | 114 | `connect lateral-plane.ama-board.ama-board-cassette :as ama-board-cassette` | 39 footer |
| 55 | 115 | `connect ama-board-cassette :considered` | 39 footer |
| 56 | 116 | `connect ama-board-cassette :when folded :released` | 39 footer |
| 57 | 117 | `connect ama-board-cassette :when aground :released` | 39 footer |
| 58 | 118 | `connect ama-board-cassette :when raft :released` | 39 footer |
| 59 | 127 | `define foils :kind module` | 39 footer |
| 60 | 128 | `define foils.layout :kind assembly` | new |
| 61 | 129 | `define foils.layout.self-pitching :kind alternative` | new |
| 62 | 130 | `define foils.layout.self-pitching.lifting-foil :kind part` | 39 footer, moved under the layout |
| 63 | 131 | `define foils.layout.self-pitching.end-foil :kind part` | 39 footer, moved under the layout |
| 64 | 132 | `define foils.layout.c-foils :kind alternative` | new |
| 65 | 133 | `define foils.layout.c-foils.c-foil :kind part` | new |
| 66 | 134 | `define main-hull.main-hull.lifting-foil-socket :kind interface` | 39 footer |
| 67 | 135 | `define foils.layout.lifting-foil-socket :kind interface` | 39 footer, moved under the layout |
| 68 | 136 | `connect foils.layout.lifting-foil-socket :as lifting-foil-socket` | 39 footer, moved under the layout |
| 69 | 137 | `connect lifting-foil-socket :carried-by foils.layout.self-pitching.lifting-foil` | new |
| 70 | 138 | `connect lifting-foil-socket :considered` | 39 footer |
| 71 | 139 | `connect lifting-foil-socket :when aground :released` | 39 footer |
| 72 | 140 | `connect lifting-foil-socket :when raft :released` | 39 footer |
| 73 | 141 | `define main-hull.main-hull.end-foil-sockets :kind interface` | 39 footer |
| 74 | 142 | `define foils.layout.end-foil-sockets :kind interface` | 39 footer, moved under the layout |
| 75 | 143 | `connect foils.layout.end-foil-sockets :as end-foil-sockets` | 39 footer, moved under the layout |
| 76 | 144 | `connect end-foil-sockets :carried-by foils.layout.self-pitching.end-foil` | new |
| 77 | 145 | `connect end-foil-sockets :carried-by foils.layout.c-foils.c-foil` | new |
| 78 | 146 | `connect end-foil-sockets :considered` | 39 footer |
| 79 | 147 | `connect end-foil-sockets :when aground :released` | 39 footer |
| 80 | 148 | `connect end-foil-sockets :when raft :released` | 39 footer |
| 81 | 151 | `connect skeleton.spine :as spine-in-hull` | 39 footer |
| 82 | 152 | `connect skeleton.stowage-tube :as stowage-tube-cells` | 39 footer |
| 83 | 153 | `connect main-hull.main-hull :as skin-landings` | 39 footer |
| 84 | 154 | `connect skin-landings :considered` | 39 footer |
| 85 | 159 | `limit external-envelope.length` | start, completed |
| 86 | 160 | `limit external-envelope.width :when folded` | 39 footer |
| 87 | 161 | `define sailing-span` | start, as given |
| 88 | 162 | `limit sailing-span :when sailing` | start, completed |
| 89 | 165 | `require ama.ama :when sailing :locked-to main-hull.main-hull` | 39 footer |
| 90 | 166 | `require ama.ama :when folded :clear-of main-hull.main-hull` | 39 footer |
| 91 | 167 | `require beam.pod-beam :needs loads` | 39 footer |
| 92 | 168 | `require skeleton.spine :needs loads` | 39 footer |
| 93 | 169 | `require lateral-plane.dagger-rudder :needs loads` | 39 footer |
| 94 | 170 | `require foils.layout :needs loads` | 39 footer, moved under the layout |
| 95 | 171 | `require foils :needs trials` | 39 footer |
| 96 | 172 | `require ama.ama :needs trials` | start, completed |
| 97 | 173 | `require beam :needs loads` | start, as given |

## The `?` list, and what each waits on

| `?` | Waits on |
| --- | --- |
| main hull's height (envelope 6100 × 1250 × ?) | Section 11 gives no deck height, and the 20 footer has no cabin roof. It waits on the hull's lines and displacement curves (11.5). Every placement waits on this. |
| spine: length, width, height | the ring frames' stations (Q64) |
| stowage tubes (the two end tubes): box and spacing | which two tubes (11.3, Q68), and the frames' stations |
| lee collar: spacing of the two floats | Their place along the hull: 11.2a gives the floats only, 0.15 × 1.3 m. |
| collar bolt ropes: height on the hull's front, and spacing | the hull's depth, and the floats' place |
| beam root: height on the hull's back | the hull's depth; the pod beam's underside at z = +0.45 m in 11.2a is a guess, in 3.1's frame |
| beam sockets: height on the pod beam's end, and spacing | the hull's depth; 11.2a gives the faceplate (0.15 m, four screw pins) but not the sockets' spacing |
| ama beam: width across the tines' tails, and depth | the tines' section: 11.2a gives only the tines' spacing (0.94 and 1.17 m) and the reach (1.16 m) |
| fold linkage: folded place on the pod beam | the linkage's geometry (Q60) |
| ama stow: folded place, and its box | the linkage's geometry (Q60) |
| mast: section (length, width) | the rig of 11.4a, proposed, for the owner to rule (11.5: the rig's sizes) |
| mast step: x | the rig of 11.4a; 11.2a gives y = 1.0 m only |
| dagger rudders: box | Their chord, span and thickness: 11.2a gives only 0.19 m² each, at x = ±1.35 m. |
| dagger cassettes: y on the hull's bottom | where the cassettes sit beside the spine (frames, Q64) |
| ama board: box | Its chord, span and thickness: 11.2a gives only 0.12 m². |
| ama board cassette: x and y on the ama's bottom | Its place: section 11 gives none. |
| lifting foil and end foils: chord and span | Each foil's size and station (11.5): 11.2a gives 0.12 and 0.04 m², with legs of about 0.6 m. |
| c-foils: box | Their size: section 11 gives none. |
| lifting-foil and end-foil sockets: y on the hull's bottom | whether in pairs (11.3, 3.4 point 13; see contradiction 1), and the stations' frames |

The check also lists these as open; they are not figures:
- the shrouds, stays, spine-in-hull, stowage-tube-cells and skin-landings: where each lands, said in words;
- which foil layout: not chosen;
- three `:considered`: how the ama board is trimmed, the socket pairs (twice), and the frames' stations.

## Where section 11 disagrees with the domain or with section 27

1. **Socket pairs.**
   - 27.10, ruled 2026-12-15 16:09Z: "at each foil station there is a pair of sockets, one each side of the hull, so six sockets at the three stations".
   - 11.3: "the foil sockets (three stations; whether in pairs, 3.4 point 13)", which leaves it open.
   - Drawn: three sockets, as the owner said, each with a `:considered` on the pair.
2. **The raft requirement.**
   - The domain's requirement on `beam` (21, 23.7): "the boat survives in raft mode, under bare poles on a drogue; the shared anchor and drogue hard points and the beams carry the drogue's load".
   - 11.3 does not take "the raft mode", and the v0.28 note at section 11 reads that as the 39 footer's storm provisions.
   - The drogue and its hard points are storm provisions. Kept as the start text gives it.
3. **Limits.**
   - 11.5 holds "its limits as figures" open.
   - 11.2a gives 6.1 m overall, "folded at most 2.03 m" and 3.44 m sailing from the hull's lee side to the ama's outer side.
   - Used as the three limits; the owner to confirm.
4. **Mast step.**
   - 11.4a: the step "on the root of the pod beam".
   - The domain: `mast-step` on the main hull, as the 39 footer has it.
   - Kept on the main hull, at y = 1000 (375 to windward of the middle of the hull's box).
5. **Stays.**
   - 11.4a: "the two shrouds toward the hull's ends hold the mast", with the stays separate from the jib furling.
   - So the 20 footer may have no stays apart from its hull-end shrouds, but the domain's `stays` connection is in.
   - Kept, as the start text gives it.

## Files

- briefs/proa-20.cad: new, untracked, md5 7a95130c8105d54b27f9d03eced6417c.
- receipts/inbox/proa-20-step4.md: this receipt.

Untouched: briefs/proa.cad, domains/proa_v1.cad and the V&S. Nothing is committed. The trial copies used for counting are in target/proa-trial/cls, which is gitignored.

## Tests

`check` on briefs/proa-20.cad: no errors, no diagnostics, ok.

## Deviations (with reasons)

These are chosen here, and not said by the owner:
- The two end tubes are named `stowage-tube`, after the 39 footer's, because the sleeping pods are left out; which two tubes is still Q68.
- The foils' parts sit at `foils.layout.<alternative>.…`, because an alternative has to be a node of an assembly. So they do not share the 39 footer's `proa.foils.lifting-foil` paths. The connection names (`lifting-foil-socket`, `end-foil-sockets`) and the hull-side interfaces do match.
- The C-foils sit in the two end sockets and leave the middle one empty. That is why the check says the alternatives do not carry the same connections.
- The foil-lost requirement is on `foils.layout`, not on `foils.lifting-foil`.
- The main hull and ama modules keep the domain's `:provides`, not the 39 footer's.
- Two figures are arithmetic from 11.2a:
  - the mast step at 375 from the middle of the hull's 1250;
  - the ama root at 580 on the fork's bottom, half its 1160 reach, so that the ama's centre lands at y = 3190.

## Open questions

- Contradictions 1 to 5 above.
- Whether the 11.2a figures stand as limits (contradiction 3).
- The next step waits for the owner's word: the tidy-ups a to d, as V&S v0.31.
