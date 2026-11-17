# Pacific Proa — Vision & Scope

EOP-VS-PROA-001 · v0.5 DRAFT · 2026-11-17 · Adam Cearns

This is the design's own brief. It is source to the cad-engine programme, as a `.cad` file is; intent about the DSL stays in EOP-VS-CAD-DSL-001 ("Design intent: three levels, two translations", which defines the five kinds of statement used here and the rule for a valid brief). A session never changes a figure in this file; a figure is changed by the owner and recorded in the revision record.

## 1. Vision

A Pacific proa for Channel crossings, drawn by its owner. Wave-piercing ends. It takes the ground. Its beams fold and deploy on the water, so that it sails at full beam and berths or trails at road width.

## 2. Limits

Tested on every build once the words exist (cad-engine Q13).

| Limit | Figure | State |
| --- | --- | --- |
| Length overall | at most 8.0 m | every state |
| Overall width | at least 5.0 m | sailing |
| Overall width | at most 2.55 m (set by trailer width and by avoiding a berthing surcharge) | folded |
| Main hull width with its pods | not fixed (the earlier 1.5 m is withdrawn); bounded by the folded width, see 4.1 | every state |
| Ama width | at most 0.8 m | every state |

What follows from these: the fold takes up 2.45 m, all of it between the hull's ama-side pod and the ama, on one side. The width budget is in 4.1.

## 3. Structure

Names are the owner's. A part marked "n off" is one part, instanced.

| Part | Off | Notes | Envelope |
| --- | --- | --- | --- |
| main-hull | 1 | Wave-piercing ends; accommodation pod amidships | 8.0 m long; A pod on each side; width with pods bounded by 4.1; below the waterline from displacement; depth open |
| ama | 1 | | 0.8 m wide at most; length and depth open |
| beam | 2 | Identical; hull side to ama side; carries the fold linkage | Open |
| board-unit | 2 | Sub-assembly: daggerboard with integrated rudder, cassette, crush block | Open |
| mast | 1 | Single, stayed | Open |

## 4. What moves, and the states

- The ama moves on the main hull through the beams' fold. The linkage is to be decided; a parallelogram hinge mechanism of the kind Farrier's trimarans use is the reference.
- Each daggerboard with its rudder moves in its cassette.

| State | What holds |
| --- | --- |
| Sailing | Beams deployed and locked; boards down |
| Folded | Afloat, the ama in the water; inside the folded width |
| Aground | Boards raised; nothing below the hull bottoms |

### 4.1 The beam and its fold (owner, 2026-11-17)

- The main hull carries two pods: one on the lee side, as on CLC's proas, and one on the ama side.
- The ama-side pod carries the beams. The beams' hull-side sockets are on the pod, which moves them towards the ama and shortens the span that folds.
- When folded, the ama tucks under the pod. The ama stays afloat throughout.
- Each beam end seats in a tapered socket lined with polyurethane and is pulled down and clamped into it; the lining gives a little compliance. Seating is down and into the socket.
- The hull-side beam ends are higher than the ama-side ends, but not by much.
- The beam is jointed. It may fold at the hull side and at the ama side if one joint does not take up enough. A single solid deck between hull and ama is not wanted: it has nowhere to stow.

The width budget, with o the ama's overlap under the ama-side pod: folded, the lee pod's overhang, the hull body, the ama-side pod's overhang and the ama less its overlap sum to at most 2.55 m. With the ama at 0.8 m, the hull with both pods may be 1.75 m + o wide, and the folding span is 2.45 m − o. The ama-side socket must stay outboard of the pod's edge when folded, so o is less than the ama's width; and the ama-side pod must overhang by at least o. Every 100 mm given to the lee pod is taken from the ama-side pod or the hull body, and moves the hull body 100 mm nearer the ama when sailing.

## 5. Ruled choices

- Hulls and beams: vacuum-bagged GRP, with some carbon fibre.
- Rig: a single stayed mast.
- Boards: twin daggerboards with integrated rudders, each held in a cassette.

## 6. Requirements

- The beams fold and deploy while afloat.
- The boat takes the ground.
- On a board strike, the cassette's crush structure yields before the hull shell. (Needs loads: recorded, not yet testable.)

## 7. Guidance

None stated yet.

## 8. Load cases

None stated yet. The first figure needed is displacement, which sets the main hull below the waterline.

## 9. Reference design

The owner's reference is Chesapeake Light Craft's Madness, John Harris's 31 ft Pacific proa (figures from CLC's published page, converted). It is a reference for proportion and weight, not a parent design.

| | Madness | This boat |
| --- | --- | --- |
| Length overall | 9.35 m | 8.0 m |
| Overall beam, sailing | 6.10 m | 5.0 m |
| Hull centre to ama centre | 4.39 m | open: depends on the split between the two pods |
| Main hull width at the waterline | 0.72 m | from displacement |
| Main hull width including the lee pod | 2.51 m | 1.75 m plus the ama's overlap, both pods included |
| Ama | 6.83 m long, 0.55 m wide | 0.8 m wide at most |
| Main hull design displacement | about 900 kg | open |
| Ama displacement at sailing lines | about 175 kg; up to 320 kg of water ballast | open |
| Empty weight | about 635 kg | open |
| Payload | about 430 kg | open |
| Draft, boards up / down | 0.43 m / 1.08 m | open |
| Sail area, cruising / racing | 27 / 34 m² | open |
| Beams | bolted; demounted for the road | fold on the water |

At 5.0 m this boat's beam is 62 % of its length against the reference's 65 %. The reference's hull-to-ama spacing scaled to 8 m is 3.76 m; this boat's depends on how wide the lee pod is.

## 10. Open questions

By the rule for a valid brief, this brief is not yet valid: the frame of the whole is closed; the parts' envelopes are open.

1. Displacement, and from it the main hull's form below the waterline.
2. The envelope of each part: main hull depth; ama length and depth; beam section and length; board-unit; mast.
3. The fold linkage: its type, where the ama sits when folded, and whether it is still afloat at that attitude.
4. Where the folded linkage and the beams stow: the folded gap is 0.25 m at the width maxima, and a one-piece beam is longer than the folded boat is wide.
5. What locks a beam when deployed.
6. Whether the accommodation pod overhangs the hull, and on which side; it counts inside the 1.5 m.
7. The travel the cassettes need for the boards to clear the hull bottoms when aground.
8. Where carbon is used.
9. Names for the two beams and the two board-units as instances, on a boat that has no fixed bow.
10. Displacement and payload: scaled from the reference by length cubed, about 680 kg all-up (an estimate, not a ruling); with the reference's payload carried unscaled, nearer 800 to 850 kg.
11. Sail area, set from the righting moment this beam gives and not copied from the reference.
12. The beam attachment pads on hull and ama: their size and height, and whether enlarging them shortens the folding span.

13. The split of the width budget: lee pod overhang, hull body at the deck, ama-side pod overhang.
14. The ama's overlap under the pod, and the two heights that allow it: the ama's deck and the pod's underside.
15. One joint in the beam or two, and where; what guides the fold; how high the folded beams may stand.
16. Whether the 5.0 m sailing width includes the lee pod.

## Revision record

| Version | Date | Change |
| --- | --- | --- |
| v0.1 | 2026-11-17 | First draft, from the owner's statements of 2026-11-17 |
| v0.2 | 2026-11-17 | Reference design added (CLC Madness); what sets the folded width; three open questions added |
| v0.3 | 2026-11-17 | Sailing width raised from 4.0 m to 5.0 m (owner); the fold now takes up 2.45 m |
| v0.4 | 2026-11-17 | The beam and its fold: pod on the ama side, the ama tucks under it, tapered polyurethane-lined sockets, a jointed beam (owner) |
| v0.5 | 2026-11-17 | The 1.5 m hull width limit withdrawn; a lee pod as well as the ama-side pod (owner); the width budget |
