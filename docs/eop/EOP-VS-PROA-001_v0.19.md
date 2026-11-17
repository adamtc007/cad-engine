# Pacific Proa — Vision & Scope

EOP-VS-PROA-001 · v0.19 DRAFT · 2026-11-17 · Adam Cearns

This is the design's own brief. It is source to the cad-engine programme, as a `.cad` file is; intent about the DSL stays in EOP-VS-CAD-DSL-001 ("Design intent: three levels, two translations", which defines the five kinds of statement used here and the rule for a valid brief). A session never changes a figure in this file; a figure is changed by the owner and recorded in the revision record.

## 1. Vision

A Pacific proa for Channel crossings, drawn by its owner. Wave-piercing ends. It takes the ground. Its beams fold and deploy on the water, so that it sails at full beam and berths or trails at road width.

## 2. Limits

Tested on every build once the words exist (cad-engine Q13).

| Limit | Figure | State |
| --- | --- | --- |
| Length overall | at most 8.0 m | every state |
| Width from the hull body's lee side to the ama's outer side | at least 5.0 m; the lee pod is additional to it | sailing |
| Overall width | at most 2.55 m (set by trailer width and by avoiding a berthing surcharge) | folded |
| Main hull width with its pods | not fixed (the earlier 1.5 m is withdrawn); bounded by the folded width, see 4.1 | every state |
| Ama width | 0.55 m, as the reference's; the ama carries little displacement | every state |

What follows from these: the fold takes up 2.45 m plus the lee pod's overhang, all of it between the hull's ama-side pod and the ama, on one side. The width budget is in 4.1.

## 3. Structure

Names are the owner's. A part marked "n off" is one part, instanced.

| Part | Off | Notes | Envelope |
| --- | --- | --- | --- |
| main-hull | 1 | Wave-piercing ends; accommodation pod amidships | 8.0 m long; A pod on each side; width with pods bounded by 4.1; below the waterline from displacement; depth open |
| ama | 1 | | Narrow and deep: 0.55 m wide; it picks up displacement gradually as it is pressed down, so there is no snap roll; length and depth open |
| beam | 2 | Identical; hull side to ama side; jointed | Open |
| beam socket | 4, one at each beam end | Sub-assembly: tapered seat, polyurethane liner, clamp | Open |
| ama clamp | 2 saddle pads, 2 latches | Holds the ama to the pod when folded | Open |
| diagonal stay | 2, crossed, wire | Stops the ama swinging fore and aft when sailing; strong | Open |
| fold joint | 2, one per beam | Sub-assembly: the folding hinge and its pad socket; where the fold's weight and complexity are concentrated | Open |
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
- The lee pod forms part of the cabin. It does not fold or detach: that is too complicated and structurally troublesome. Its main purpose is righting moment if the ama flies; it is storage, not seating.
- The ama-side pod is the seats and the helming lookout, as on CLC's proas (Russell Brown had material input into those, and the arrangement works).
- The ama-side pod carries the beams. The beams' hull-side sockets are on the pod, which moves them towards the ama and shortens the span that folds.
- When folded, the ama tucks under the pod. The ama stays afloat throughout.
- Each beam end seats in a tapered socket lined with polyurethane and is pulled down and clamped into it; the lining gives a little compliance. Seating is down and into the socket.
- The two sockets of a beam stand at the same height, so the beam is straight (ruled 2026-11-17; this replaces "the hull-side ends are higher, but not by much", which with vertical pins made one half step 200). The height itself is open, with the pod's depth at the seats.
- Two jobs, kept apart. Sailing: the two beams carry the ama, seated in their sockets. Folded: the ama clamps directly to the ama-side pod and the beams carry nothing. The reason: reducing the beam on the water and staying stable on a mooring when folded were costing a lot when one structure had to do both.
- Each beam has one joint: simpler.
- The two beams are about 3.7 m apart along the hull.
- How the unloaded beams get out of the way is not ruled. Three candidates: each beam has an elbow and the two fold flat towards each other, drawing the ama straight in (the working assumption: one step, low, inside the folded width; each half is about 1.74 m, so the two fit in 3.7 m with about 0.2 m to spare); the joint rises as a tent, standing about 1.7 m above the sockets; the beams slide inboard on rails as the ama is winched in, then are unpinned and stowed along the deck (a rigid beam of about 3.5 m is longer than the folded boat is wide).
- A single solid deck between hull and ama is not wanted: it has nowhere to stow.

The width budget, with o the ama's overlap under the ama-side pod: folded, the lee pod's overhang, the hull body, the ama-side pod's overhang and the ama less its overlap sum to at most 2.55 m. With the ama at 0.55 m and the lee pod overhanging by p, the hull body and the ama-side pod together may be 2.0 m − p + o wide, and the folding span is 2.45 m + p − o whatever the ama's width. The ama-side socket must stay outboard of the pod's edge when folded, so o is less than the ama's width; and the ama-side pod must overhang by at least o. Every 100 mm given to the lee pod is taken from the ama-side pod or the hull body and adds 100 mm to the folding span. The distance from the hull body's centre to the ama's centre does not depend on the pods: it is 5.0 m less half the hull body and half the ama.

### 4.2 The fold joint and the beam socket: draughting brief

Draft of 2026-11-17, for the owner to rule. It follows from 4.1 with the flat elbow fold as the working assumption.

**What the fold joint is for.** It joins the two halves of a beam. Sailing, it makes them one beam. Folding, it lets them close flat against each other, like a hairpin, pointing along the hull towards the other beam.

**What it must do.**

1. Sailing: the two halves have no freedom between them.
2. Folding: one freedom only, a turn about a vertical pin, through 180 degrees.
3. Folded: the halves lie side by side. The sockets are then about 0.2 m apart, so the pin sits to one side of the beam, as a door hinge does.
4. It is made and broken afloat, by one person, without tools that can be dropped.

**Form (ruled 2026-11-17: "2 pins — that's simple and fool proof").** A knuckle on each half, the two interleaved, with two vertical pins: a hinge pin that stays, and a lock pin beside it. The hinge pin is held so that it can be withdrawn; it is not pressed in (ruled 2026-11-17). Both pins in, the joint is rigid; the lock pin out, it is a hinge. The up-and-down bending from the ama is carried across both pins either way.

**The beam socket** (4 off, one at each beam end; a sub-assembly of its own, separate from the fold joint). A tapered seat lined with polyurethane; the beam end is pulled down into it and clamped. For the flat fold each beam end must also turn about a vertical axis as the halves swing. So the socket has two states: lifted a little, the beam end turns in it; pulled down, it does not. How it is pulled down is open; the sandbox's provisional form, for the first drawing, is a single vertical draw bolt on the taper's axis, captive, eased to turn and tightened to seat.

**The diagonal stay (ruled 2026-11-17).** Two beams, each turning at both ends, make a parallelogram with the hull and the ama. Sailing, a diagonal stay stops the ama swinging fore and aft; it needs to be strong. The taper can therefore be round. The boat sails both ways, so the load on a diagonal reverses at each shunt, and a stay only pulls: the stays are a crossed pair, in tension, one working on each tack (ruled 2026-11-17). They are wire (ruled 2026-11-17), each with a turnbuckle and a quick release. Assumed for now: each runs from the hull-side socket of one beam to the ama-side socket of the other, about 5.1 m, to a lug on the socket's seat. They are let go before the beams fold.

**Mating parts.** Fold joint: beam half (hull side), beam half (ama side), hinge pin, lock pin. Beam socket: the ama-side pod or the ama, the beam end, the liner, the clamp.

**The ama clamp (ruled 2026-11-17).** Two saddle pads on the underside of the ama-side pod, one at each beam station, faced with polyurethane and shaped to the ama's deck. The ama is drawn in under them and held up into them by two over-centre latches hooking eyes on its deck. The reason: two floating bodies are being joined, so the seat must guide the ama in and tolerate misalignment, which pins or bolts do not; the pads take the push and the latches only hold. The pads fill the clearance between the ama's deck and the pod, so the ama is not lifted to clamp it.

**What is open.** The loads on the pads, latches and stays; how the stainless fittings are bonded into the laminate; every size (pin diameters, knuckle width, taper angle); the clamp that holds the ama to the pod.

## 5. Ruled choices

- Hulls and beams: vacuum-bagged GRP in foam sandwich, with some carbon fibre.
- Weight: as light as the reference, which is light; the folding parts are additional weight and complexity, and are kept together in one sub-assembly.
- Fittings (fold joints, pins, sockets): stainless steel, for now.
- Rig: a single stayed mast.
- Boards: twin daggerboards with integrated rudders, each held in a cassette.

## 6. Requirements

- The beams fold and deploy while afloat.
- The boat takes the ground.
- Folded, with the mast up and sails down, the boat is stable on a mooring and under motor. (Needs a stability calculation: recorded, not yet testable.)
- On a board strike, the cassette's crush structure yields before the hull shell. (Needs loads: recorded, not yet testable.)

## 7. Guidance

None stated yet.

## 8. Load cases

Payload as the reference: about 430 kg (two people cruising, with stores). Displacement follows from it and the empty weight; see open question 10. No structural load case is stated yet.

## 9. Reference design

The owner's reference is Chesapeake Light Craft's Madness, John Harris's 31 ft Pacific proa (figures from CLC's published page, converted). It is a reference for proportion and weight, not a parent design.

| | Madness | This boat |
| --- | --- | --- |
| Length overall | 9.35 m | 8.0 m |
| Overall beam, sailing | 6.10 m | 5.0 m plus the lee pod |
| Hull centre to ama centre | 4.39 m | about 4.3 m with a 0.9 m hull body (assumed) |
| Main hull width at the waterline | 0.72 m | from displacement |
| Main hull width including the lee pod | 2.51 m | 1.75 m plus the ama's overlap, both pods included (fixed by the folded width) |
| Ama | 6.83 m long, 0.55 m wide | 0.55 m wide; length open |
| Main hull design displacement | about 900 kg | open |
| Ama displacement at sailing lines | about 175 kg; up to 320 kg of water ballast | open |
| Empty weight | about 635 kg | open |
| Payload | about 430 kg | about 430 kg, matched |
| Draft, boards up / down | 0.43 m / 1.08 m | open |
| Sail area, cruising / racing | 27 / 34 m² | open |
| Beams | bolted; demounted for the road | fold on the water |

The reference's hull-to-ama spacing scaled to 8 m is 3.76 m; this boat's is wider, at about 4.3 m.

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
10. Displacement. Payload is ruled at about 430 kg. The reference's empty weight scaled by length cubed is about 400 kg; the fold joints add to that by an amount not yet known. A provisional design displacement of about 880 kg (an estimate, not a ruling), of which about 740 kg on the main hull and 140 kg on the ama in the reference's proportion. That gives a main hull about 0.7 m wide at the waterline, as the reference's. As first drawn (cad-engine T8.4, T8.5) at provisional sizes in solid stainless, a fold joint is 16.45 kg and a beam socket 15.94 kg, so two joints and four sockets are about 97 kg: roughly twice the allowance in this estimate, and a quarter of the empty weight. The sizes and the material are to be reconsidered before displacement is ruled.
11. Sail area, set from the righting moment this beam gives and not copied from the reference.
12. The beam attachment pads on hull and ama: their size and height, and whether enlarging them shortens the folding span.

13. The split of the width budget: lee pod overhang, hull body at the deck, ama-side pod overhang.
14. The ama's overlap under the pod and the heights that allow it. Proposed, above the water, for the owner to rule: ama deck 0.45 m; underside of the ama-side pod 0.60 m; hull-side socket 0.75 m; ama-side socket 0.55 m. On these the beam is about 3.5 m socket to socket.
15. Which of the three ways the beams move (4.1); what locks the joint when sailing; how the ama clamps to the pod.
16. The lee pod's overhang and volume, set by the righting moment it must give; it lengthens the fold by its overhang. The working assumption (not yet a ruling): lee pod 0.8 m, hull body 0.9 m, ama-side pod 0.6 m, ama 0.55 m with 0.3 m under the pod; folding span 2.95 m.

17. As first assembled (cad-engine T8.7), at the working-assumption figures and the drawn fittings: the sailing width comes to 4974, 26 short of 5000; folded it is 2550 with the ama's deck on both pads and 300 under the pod; the elbows are 226 apart; nothing clashes through the fold. Ruled 2026-11-17: each beam half is 13 longer.
18. The sockets stand at 750 and 550 and the pins are vertical, so one half of each beam must step 200. Ruled 2026-11-17: one height (4.1).
19. The ama-side pod is only 50 deep where the seats stand (underside 600, seat foot 650). To be thought through (owner, 2026-11-17); it sets the sockets' common height.
20. The hinge pin stands off the beam's line, so the elbow goes over centre: the ama moves out about 6 mm before it comes in. Ruled 2026-11-17: kept; the beam has to be pushed past centre to fold.

## Revision record

| Version | Date | Change |
| --- | --- | --- |
| v0.1 | 2026-11-17 | First draft, from the owner's statements of 2026-11-17 |
| v0.2 | 2026-11-17 | Reference design added (CLC Madness); what sets the folded width; three open questions added |
| v0.3 | 2026-11-17 | Sailing width raised from 4.0 m to 5.0 m (owner); the fold now takes up 2.45 m |
| v0.4 | 2026-11-17 | The beam and its fold: pod on the ama side, the ama tucks under it, tapered polyurethane-lined sockets, a jointed beam (owner) |
| v0.5 | 2026-11-17 | The 1.5 m hull width limit withdrawn; a lee pod as well as the ama-side pod (owner); the width budget |
| v0.6 | 2026-11-17 | The lee pod is additional to the 5.0 m sailing width and is fixed, part of the cabin (owner) |
| v0.7 | 2026-11-17 | What each pod is for: lee pod for righting moment and storage; ama-side pod for seats and the helm (owner) |
| v0.8 | 2026-11-17 | Ama narrowed to the reference's 0.55 m (owner) |
| v0.9 | 2026-11-17 | The ama's form: narrow and deep, taking up displacement gradually (owner); the width split and two joints as the working assumption |
| v0.10 | 2026-11-17 | Payload and lightness matched to the reference; foam sandwich; the fold joint named as a sub-assembly (owner) |
| v0.11 | 2026-11-17 | The ama clamps to the pod when folded, so the beams are unloaded; one joint per beam; beams about 3.5 m apart; stable on a mooring when folded as a requirement (owner) |
| v0.12 | 2026-11-17 | Beams about 3.7 m apart (owner); the fold joint and beam socket draughting brief, in draft |
| v0.13 | 2026-11-17 | Two pins; a diagonal stay; stainless fittings (owner) |
| v0.14 | 2026-11-17 | The stays are a crossed pair, in tension (owner) |
| v0.15 | 2026-11-17 | The hinge pin is held so it can be withdrawn (owner); the fold joint drawn on two kernels (cad-engine T8.4): 16.45 kg at provisional sizes; a provisional form for the socket's clamp |
| v0.16 | 2026-11-17 | The beam socket drawn on two kernels (cad-engine T8.5): 15.94 kg; the fold hardware's weight at provisional sizes noted against displacement |
| v0.17 | 2026-11-17 | The stays are wire; the ama clamp is saddle pads and over-centre latches (owner); the stays' attachment assumed |
| v0.18 | 2026-11-17 | The platform assembled in three states on two kernels (cad-engine T8.7); four open questions from it |
| v0.19 | 2026-11-17 | Each beam half 13 longer; both sockets at one height, the beam straight; the over-centre elbow kept (owner); the pod's depth at the seats left open |
