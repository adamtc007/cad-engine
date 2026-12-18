# Pacific Proa — Vision & Scope

EOP-VS-PROA-001 · v0.43 · 2026-12-18 · Adam Cearns

This is the design's own brief, and source to the cad-engine programme as a `.cad` file is. It states what holds now. A session never changes a figure in it; a figure is changed by the owner.

**How to read it.** Part A is the proa: what is true of any proa, and nothing of these two boats. The test for Part A is the owner's: "can it still be described as a proa without this?" Then the pivot. Part B is the two designs made from it, the 39 footer and the 20 footer: the assemblies that make the capabilities manufacturable, with their figures. Above the pivot, what the boat does; below it, the thing that does it and can be drawn.

**How a figure is marked.** A figure with no mark is the owner's ruling. Otherwise it says which it is:
- **for now**: the owner's, and expected to change;
- **working assumption**: accepted by the owner to work with, not ruled;
- **proposed**: put to the owner, not ruled;
- **study**: from a study, provisional, to be re-run;
- **arithmetic**: worked from other figures here;
- **guess**: a placeholder so that drawing can start.

An open question sits under the boat it belongs to and says whose it is.

---

# PART A — THE PROA

## A1. What a proa is

A proa has two hulls of unequal size, joined by a beam. The **main hull** carries the rig, the helm and the pilot. The **ama** is the smaller hull, and it is always to windward.

A proa needs a **pilot**. Who or what the pilot is, a crew or a remote-controlled servo, is a design's choice.

A proa does not tack; it **shunts**. Either end is the bow in turn, so the main hull is double-ended, and whatever gives it lateral plane and steers it works from either end. The rig is reversed end for end at each shunt; the ama stays to windward.

A proa can **lie as a raft**. Without that it is not a proa.

Without foils it is still a proa. Without a fold, a motor, a crew area or buoyancy to leeward it is still a proa: each of those is a design's choice, and is in Part B.

## A2. Its capabilities

Each capability is what the boat does, what it joins, and its variations where it has any. How it is done is a design's, in Part B.

### A2.1 Carry the rig, the helm and the pilot

The main hull carries the rig, the helm and the pilot, and floats the greater part of the boat's weight. It is double-ended. It joins the beam on its windward side and takes the rig's loads. The helm is the control; the pilot works it. The pilot is a crew or a servo, as each design chooses.

### A2.2 Hold to windward against the rig

The ama, always to windward, gives the boat its righting moment by its weight and position. It stays in the water. It joins the beam at its outer end.

### A2.3 Join the hulls

The beam joins the ama to the main hull and carries every sailing load between them: bending, shear and twist. Its bending falls from hull to ama.

Variations: the beam is **fixed** or **folding**, each design taking one. A folding beam has two positions, **deployed** and **folded**. How the beam is held in each position is a design's.

### A2.4 Drive the boat by wind from either end

The rig drives the boat whichever end is the bow. It stands on the main hull or the beam, and is reversed at each shunt.

### A2.5 Resist leeway and steer, from either end

The lateral plane resists leeway, and the rudders steer, whichever end is the bow.

### A2.6 Lie as a raft

With no sail set and no propulsion, the boat lies to the weather as a raft and survives.

## A3. What the whole boat must do, in each condition

**Sailing.** The ama to windward and in the water. The ama is not materially mismatched to the main hull: it neither leads nor lags the hull's motion, since any mismatch is carried as twist in the beam.

**Shunting.** The rig is reversed end for end, and what was the stern becomes the bow. Lateral plane and steering change ends with it.

**Lying as a raft.** No sail set and no propulsion. The boat lies to the weather on its own, or to a drogue, and is hard to trip.

**Windage.** A proa lies more to the wind than to the tide, so its windage is to be considered throughout.

## A4. Its generic assemblies

The kinds of part any proa has, and the joins between them.

| Assembly | Does | Joins |
| --- | --- | --- |
| main hull | carries the rig, the helm and the pilot (A2.1) | the beam; the rig; the lateral plane and rudders |
| ama | holds to windward (A2.2) | the beam |
| beam | joins the hulls (A2.3) | the main hull at its root; the ama at its outer end |
| rig: mast, stays, sails | drives (A2.4) | a mast step; the stays' landings |
| lateral plane and rudders | resist leeway and steer from either end (A2.5) | their housings in the hulls |

| Join | Between | Carries |
| --- | --- | --- |
| beam root | beam and main hull | every load between the hulls |
| ama root | beam and ama | every load between the hulls |
| mast step | mast and the main hull or beam | the mast's compression, and its turning for the shunt |
| stay landings | the stays and the main hull or beam | the rig's tension |
| board and rudder housings | the boards and rudders and their hull | lift, steering, and a strike |

## A5. Its measures

The measures any proa is bounded by, with no figures here: length overall; overall width, sailing, and folded where it folds; displacement, loaded and empty; the spacing of the hulls and the righting moment it gives; sail area.

---

## ———— THE PIVOT: two designs made from it ————

---

# PART B — THE DESIGNS

## B1. Common to both designs

What both boats choose alike is said here once. A figure is each boat's, in B2 or B3.

### B1.1 The two boats and their order

- The **20 footer** is built first, as the proof of concept. The **39 footer** is the boat for the Atlantic crossing.
- No separate test article is built. The 20 footer is the structural test, with its hydrodynamics. Then the 39 footer's skeleton is designed, built, strain-gauged and proof-loaded to its design load.
- Both are the owner's own designs. Russell Brown's proas (Jzerro) and CLC's Madness are references for size and staying, not build bases.
- Both choose a crew as their pilot, and are never without one. That is these boats' choice, not true of a proa as such; a model proa's pilot is a servo.
- The rig's loads are monitored on both: load cells or strain gauges on the stays, in the same system as the structural gauges.

### B1.2 Structure: the skeleton

**The rule.** The skeleton carries every load, torsion included; carrying them is its purpose. The skin is sized for the ocean's panel loads, to ISO 12215-5 design category A. The skin will add torsional stiffness, but that is a bonus and is not counted on.

**How it is built.** The skeleton is built first. Its ring frames are the male formers over which the skin is laid, as one layup. This is a manufacturing decision.

**The skin and the frames.** The skin is epoxied to each ring frame. Any join in the skin (the foam's butt joins) falls on the middle of a ring frame where possible. So each ring frame is an interface: a bonded joint with the skin.

**Its parts (present direction, not settled: the owner has "not thought through properly").** The skeleton is in three:
- a **centre assembly**: the cabin and the windward pod, one assembly. Its main loads are to windward: the mast step, the pod beam and the sockets in it. It has no central spine;
- two **end skeletons**, identical, fore and aft, each with its end pods integral as structure. They join the centre assembly at the cabin's ends.

The two joins between the centre and the ends carry the whole hull's bending, shear and twist. They are open (B2.8, B3.6).

**The end pods are structure.** Closed cells bonded to the frames and the topsides. They add torsional stiffness between each end skeleton and its ring frames, and are watertight compartments. Each boat's pods are in its own section.

**Ring frames.** The frames carry the skin and shape it below the waterline, at the knuckle and at the deck. Their stations are set by the skin's panel strength offshore: "whatever that comes out as". Each station that carries a concentrated load (a cassette, a socket, a stay landing) is on a frame.

**Datums.** The key datums are the skeleton's, on both boats. The skin is not a datum, and its thickness is not a critical dimension. **The datum, on both boats, is the centre skeleton** (owner, 2026-12-18). Its origin is at midships, on the lee side, at the waterline.

**A drawn part** that puts a concentrated load or bending into the skin, or does not trace its load to the skeleton, is against the rule. Where a part is landed on the skin, its load is carried through to a frame.

### B1.3 Hull form

- **Below the waterline: semicircular**, not chined. The reason: most payload for the drag, a wide payload window and little sensitivity to load. A longer, rounder hull sinks less for each extra kilogram, so stores cost some acceleration and some wetted area and bring no cliff edge.
- **A pronounced knuckle** a little above the waterline, to win room for crew and stores. Above it the hull flares out to the deck.
- **The deck's flare is carried toward the bows.** The hull tapers to a vee at the ends but narrows less at the deck than at the waterline, so the deck width tapers more slowly.
- **Wave-piercing ends,** fine below the water, with enough buoyancy picked up as an end is immersed to bring it back without coming up like a cork.
- **No flat keel panel.** Two hulls cannot tip, so the boat takes the ground on its keel band; the keel band is the wear zone.
- **The ama:** straight and round, its wave-piercing ends tapered, a monocoque.

### B1.4 Buoyancy to leeward

Russell Brown's lee pod is replaced by **RIB floats fore and aft**: twin inflatable floats, like a RIB's tubes, on bolt ropes along the main hull's lee side, with a gap between them at the middle of the cabin's lee side. They give buoyancy high and to leeward, so that the boat is not capsized when pressed, and nothing else.

- Deflated, they cost no folded width.
- They are removable, so they can be sized to the voyage (thought): more volume offshore, much less or none inshore.
- Costs, against a lee pod: no accommodation to leeward; a float can go soft unnoticed, so more than one chamber and a check before sailing; fabric ages.
- Their bolt-rope landings are carried through the skin to the frames (B1.2).

### B1.5 The beam and the fold

Both boats have a folding beam.

**The pod beam.** One fixed beam on the main hull, to windward: the windward pod, part of the centre assembly. It is long fore and aft, and its end is at the folded width limit. It is properly engineered and not designed to fail.

**The ama beams.** Two beams, not one forked piece. Each runs from the ama to the pod beam in a **channel at one of the pod's edges**, fore and aft. They overlap the pod beam either side of it, in line with the mast step. Deployed, they reach out to the ama at the sailing width.

**Folded: the working assumptions.** The folded maximum beam is the windward edge of the pod beam. The ama beams end vertical and the ama lies on its side, that side now its bottom, in the water. The ama's attachment to its beams does not move.

**How it moves: no linkage and no hinge.** "Benefit is no hinge to fail."
- The beams run in their channels, which constrain them while folding and unfolding.
- A winch pulls the beams up, and lets them down to extend; a tackle pulls them apart; gravity drops the ama down. The crew can shove the beam ends up to help.
- A ram in the middle may be needed to deploy and stow.
- At the channels' windward ends, a hoop or bridge stops the beams popping out and still lets them tip down.
- The channels are lined with ultra-high-modulus polyethylene strips.
- **The channels never carry a sailing load.** Every sailing load is in the sockets.
- The 39 footer needs a power-assisted winch and ram. The 20 footer proves the geometry by hand.

**The sockets.** Every sailing load between the ama beams and the pod beam is carried in sockets.
- Each beam lands in **two sockets, both on vertical faces**, so that they close and open in the same plane. With the sockets vertical, the hinge edge loads the outer socket side to side, not only pulling it apart.
- **Folded, there is no separate socket:** the beam's taper nearest the ama seats in the same outer socket, standing on its vertical face. One socket is enough folded, since the ama then only has to stop the boat capsizing and handle motoring into or out of a berth.
- Each socket is **a robust socket and taper, large in diameter, so that it seats itself.** A metal face, with flex behind it and no strap.
- Held, for the initial build, by **four screw pins** driven with a socket gun; ganged cam pins are a later option.
- The sockets' material, factor and specification are to be engineered.

**When it folds.** Afloat, in calm water, at near-zero speed. It folds properly only afloat. It folds to motor into and out of a marina berth; the boat lives deployed.

**Folded, the boat must** be stable on a mooring and under motor, with the mast up and the sails down.

**Considered, and its cost:** a folding linkage (Farrier-style, or a four-bar) costs a hinge that can fail at sea.

### B1.6 The rig

- **One mast, stayed**, a moderate carbon wing mast, fully rotating for the shunt, with a Bermudan main and a furling jib at each end. Twin masts would cost windward performance: in the owner's view they do not perform as a Bermudan with jibs does.
- **The step is to windward, on the pod beam's root**, for now. Its place is a working assumption, each boat's (B2.4, B3.4).
- **Windward shrouds** land at the pod beam's end, on the pod's side of the beam channels, so the fold never touches the rig and the mast stays up folded.
- **To leeward**, stays land on the lee deck edge toward the hull's ends and through to the skeleton. The narrow staying angle is accepted: caught aback, the boom swings over toward the ama and the load is small. The case to provide for is being caught aback with the sheet made fast, so the mainsheet can always be let fly under load.
- **The stays are separate from the jib furling**, so that a furler is not a point of failure for the mast.
- No diagonal stays between hull and ama.
- How many stays in all, four or six, is open (B2.8, B3.6).

**Alternative, considered, not chosen: a crab claw rig,** on both boats, for a different purpose on each: on the 39 footer a jury rig (B2.7), on the 20 footer a quick rig (B3.2). From the rig study (proposed): on Marchaj's wind-tunnel data a crab claw is strong reaching and weak to windward. Peaked up, its upper yard nearer upright and its nose down, it has a longer luff and should point higher, at the cost of more height for the same area.

### B1.7 Lateral plane and steering

- **Twin dagger boards in the main hull,** each in a structural cassette, give the lateral plane. They are Russell Brown's dagger rudders, and **they steer**: the boat's main steering. Why: it works, and Brown has proven it.
- The lateral plane is theirs almost alone, since the round hull gives next to none. That is wanted in a storm: boards up, the boat is very hard to trip.
- **A board is a fuse.** Each board sits in a crush box and the crush box in the cassette. On a strike the board and crush box fail first, then the cassette, and never the hull. A smashed board and its crush box come out together and a spare goes in, at sea.
- **A single trim board in the ama,** in a cassette like the main hull's, so a plain board, a tabbed board or a rudder can be dropped in. It trims the balance; the dagger rudders steer. Whether it is trimmed by a tab or by turning the board is open.
- **Self-steering** is by balance: whether the proa can be balanced by the daggers and the ama trim board is to be found by trial.

### B1.8 Foils: an option, parked

Foils are not part of either design. They are an add-on, for performance and for managing pitch, and **both boats must work without them.** The owner has parked them "as an option. I need to think more on the use case."

Where the thinking stopped, so that it is not redone:
- One wing at each of three stations, across the boat between two stanchions.
- The stanchions external, on a ring frame above the waterline, outside the hull, in cassettes like the dagger rudders', made to break off without breaching the hull.
- The middle station amidships; the end stations about 15% of the length in from each end, on a ring frame.
- Actively managed: since a proa must shunt, a fit-and-forget, self-adjusting foil seems impossible.
- A foil station would also take an azimuth drive's leg in place of a stanchion.
- On the 20 footer the foils would be removed when not wanted. A wing under the hull cannot be raised clear of the keel to dry out.

What the owner first had in mind (owner, 2026-12-18): the Birdyfish dinghy's curved foils either side of the hull, self-regulating by their shape. They do not carry over as they are: a Birdyfish tacks and always moves bow first; a proa shunts, so the water's direction reverses. A proa needs them on the lee side only. Foils stay parked.

### B1.9 Build, materials and weight

- **Foam sandwich,** vacuum-bagged GRP with some carbon fibre. Where carbon is used is open.
- **The main hull is built male over its skeleton** (B1.2), the skin laid as one layup, epoxied to each ring frame, its joins on the frames where possible. **The ama is a monocoque**, its loads being much lower.
- Fittings stainless steel, for now.
- **Weight:** as light as the references. Empty weight is a hard target, not to be exceeded. Every sub-assembly is weighed as it is built and a running total is kept against the target. The target's value is open.

### B1.10 Taking the ground and the mooring

- The boat **dries out deployed and locked**, and can be beached. The bottoms are reinforced: the keel band on the main hull, a flat, sacrificial bearing strip on the ama.
- **Aground:** the boards raised; nothing below the hull bottoms; the main hull on its keel band and the ama on its strip. The hull and windward pod carry the boat; the ama carries only its own weight.
- Folded, the ama is on its side, so drying out folded is to be looked at.
- For the road, the ama is detached ashore.

### B1.11 Righting from inversion (thought, not ruled)

The 20 footer is to prove whether this works; it is the owner's scenario, and none of it is a rule.

Inverted, after the storm has blown out, the fold brings the ama in under the pod beam. The ama is flooded and sinks, swinging the main hull up and round. A RIB-style roll on the pod beam's upper side, or a bladder at the pod beam's end, is then inflated to bring the pod beam to the surface and drop the main hull back upright. The pod beam's void may be flooded and blown. Batteries and an electric pump, for water and for air, are needed.

The mast is the difficulty: a standing mast hangs its whole length under the inverted boat, so it may be laid over on a pivot at the deck first. Each stage is to be a place the boat can rest, so the order matters and the timing does not. What has to be shown first is the stability calculation.

---

## B2. The 39 footer

### B2.1 What it is for

A Pacific proa that crosses the Atlantic, **Cowes to Barbados**, with a crew of two or three and their stores, drawn and built by its owner.

Why 39 ft: the length buys payload and room for the crew, and keeps the ends full enough for the end pods. At 36 ft the ends are too narrow.

**Its requirements:**
- **Unsinkable:** flooded, with its crew, it floats upright or inverted, with margin, taking no credit for the ama. The margin is provisional. The cells are pressure-tested.
- It **self-steers for the whole crossing with no electrical power.** How is open (B1.7).
- It survives a hurricane lying as a raft, with no power for 36 h or more.
- It folds afloat to motor into and out of a 13 ft marina berth.
- A watermaker is fitted, so about 80 to 100 L of water is carried.
- The ama is the payload store: anchors, batteries, stores, watermaker. It earns its keep as a load carrier, its dense stores giving the base righting moment; an optional smaller water-ballast tank makes up for stores consumed.
- Its length fits in a 40 ft shipping container. That the whole boat fits is a preference, not a limit.

### B2.2 Its choices, each with its reason

- **Crew:** normally two, three at most for sleeping, hot-bunking in the two sleeping pods on watches. "Fit a 3 person crew - 4 at a pinch."
- **Accommodation:** one central cabin (B2.5). The hull's ends are not habitable except for the end pods: in each end a sleeping pod above a sealed stowage tube. The reason: the pods are structure and buoyancy as well as berths.
- **Unsinkable by its cells:** the end pods do double duty as structure and as buoyancy. All have hatches. The sleeping pods are normally open for air, and their hatches are dogged in a storm and whenever the drogue is out. The stowage tubes are sealed.
- **Double bottom and diagonal straps:** a sealed double bottom under the cabin sole for buoyancy, and diagonal tension straps for torsion with the skin holed. **Held:** both stand as they are, depending on the torsion re-run for a closed centre assembly (B2.8).
- **Foils:** not fitted (B1.8). The boat is designed to work without them.
- **Power:** a 48 V LiFePO4 bank, which is also the house bank, in the ama.
- **Steering on the crossing:** the electric autopilot stays, but battery and recharge cannot be relied on, so steering with no power is a primary, not a backup (B2.1).
- **Motoring folded:** how the boat is propelled into a berth is open (B2.8). The ama thrusters were parked because, with the ama on its side, they would be out of the water.

### B2.3 Its limits

| Limit | Figure | State |
| --- | --- | --- |
| Length overall | about 11.9 m (39 ft); folded, nothing reaches beyond the hull's ends | every state |
| Overall width | at least 6.64 m (21 ft 9 in), from the hull's lee side to the ama's outer side, the floats not counted | sailing |
| Overall width | at most 3.96 m (13 ft), the floats deflated: a marina berth, and a usual beam for a 39 ft monohull | folded |
| Ama width | about 0.75 m, round (arithmetic) | every state |

### B2.4 Its assemblies, with figures

The working frame, until the skeleton's datum is chosen (B1.2): x along the hull from midships; y across from the main hull's lee side toward the ama; z up from the loaded waterline.

| Assembly or part | Figure | Mark |
| --- | --- | --- |
| Main hull | 11.9 m overall, 11.34 m on the waterline, 0.92 m wide there | length ruled; waterline and width study |
| Main hull, section | keel at z = −0.54 m, deck at z = +0.54 m; lee side at y = 0; centreline at y = 0.71 m; windward edge at the flare at y = 2.44 m at most (8 ft) | 8 ft owner; depths study; centreline guess |
| Knuckle | 500 mm above the design waterline | owner |
| Weights | full load 2,610 kg with three crew; empty 1,765 kg; the ama 690 kg loaded | study |
| Centre assembly: cabin | 10 ft long, its ends at about ±1.5 m; about 8 ft wide, 3 ft to leeward and 5 ft to windward into the pod beam | length owner; width "say ? 8 foot", owner, tentative |
| Pod beam | its end at y = 3.96 m (13 ft); 2.44 m (8 ft) fore and aft at the cabin, 1.83 m (6 ft) at its end; underside at z = +0.80 m; 0.50 m deep | end and lengths ruled; underside arithmetic; depth guess |
| Ama beams, 2 | each from the ama to the pod beam, in a channel at the pod's edge; length and lap `?` | form owner; figures open |
| Beam sockets, 4 | two to each beam, on vertical faces; at most about 300 mm across; four screw pins each, M12 | size and pins owner; M12 proposed; stations open |
| Ama | straight and round, 8.1 m long, 0.75 m across, ends tapered; centre at y = 6.26 m, 5.55 m from the hull's centreline; about 2.0 m³ | form ruled; 5.55 m follows from the ruled width; length thought; width and volume arithmetic |
| Lee floats, 2 | each 0.30 m across and 2.5 m long, outboard of y = 0, a gap of 1.0 m amidships | guess, an inshore size |
| End skeletons, 2 | identical, fore and aft, end pods integral; single-spine study: 11.5 m long, 1.08 m deep amidships, 0.87 m at the ends, caps 0.30 m wide | study of a single central spine, to be re-run for the three-part skeleton |
| Sleeping pods, 2 | 2.0 m long, one in each end; about x = ±2.6 to ±4.77 m | length owner; stations study |
| Stowage tubes | sealed, low near the keel, under each sleeping pod; about x = ±2.6 to ±4.4 m; "whatever fits" | owner; stations study; one or two per end held (B2.8) |
| Collision bulkheads | x = ±4.4 m | study |
| Double bottom | under the cabin sole | held (B2.2) |
| Torsion basis | 325 kN·m, the owner's ama-bounded rule scaled to this ama | owner; the path for it open (B2.8) |
| Dagger rudders, 2 | 0.74 m² each, 1.60 m span by 0.46 m chord; cassette 0.54 m long | study; station open (B2.8) |
| Ama trim board | 0.47 m², 1.2 m by 0.39 m, at the ama's midships, in a cassette | study |
| Mast | about 12 m; about 43 m² of sail, cruising; step at x = 0, y = 1.97 m, 1.26 m to windward of the hull's centreline, on the pod beam's root | length and area arithmetic, the reference scaled; step working assumption ("to windward - lets say the hull lee edge") |
| Windward shrouds, 2 | at the pod beam's end, y = 3.96 m, on the pod side of the beam channels | owner; x open |
| Lee stays | to the lee deck edge, y = 0, toward the ends, about x = ±4.5 m | where owner; stations guess; count open |

### B2.5 The cabin and accommodation

**The cabin.** About 10 ft long. "Sort of Dragonfly 40 size, eg tight."
- The knuckle is 500 mm above the design waterline. From there the flare expands rapidly to seat depth, then tapers out to the cabin's width: about 8 ft, 3 ft to the leeward side and 5 ft to windward into the pod beam (tentative).
- It seats **four on the lower level**, with **two helming stations** above in the pod, for crew up to 2 m tall ("no hobbits here").

Heights above the waterline, **proposed** by the engine's ruler and accepted by the owner to use, not ruled:

| Level | Height |
| --- | --- |
| Footwell floor | about +0.05 m |
| Lower seats, on the knuckle | about +0.50 m |
| Roof over the lower seats | about +1.70 m |
| Helm seats | about +0.95 m |
| Canopy over the helm | about +2.10 m |

These are to be proved by a **full-size mock-up** of the cabin: "need to sit in it, move about."

**The end pods.** In each end a sleeping pod, 2 m long, above a sealed stowage tube near the keel. The sleeping pods are where the crew sleep, hot-bunking on watches. Living in a closed pod, its hatch dogged, needs air: proposed, a fan per pod drawing through twin snorkels with check valves, a CO₂ alarm, and gasketed hatches dogged from both sides.

**An idea being considered (the owner's thought, not a ruling):** each end pod loses its top where it meets the cabin, so the pod's end is a seat facing into the cabin. Its cost: it opens a closed tube at the join between an end and the centre, which is where the hull is loaded hardest.

### B2.6 Its interfaces

| Interface | Between | Carries | State |
| --- | --- | --- | --- |
| centre to end skeletons, 2 | the centre assembly and each end skeleton, at the cabin's ends | the whole hull's bending, shear and twist | present direction; open (B2.8) |
| pod beam root | the pod beam and the centre assembly | the whole of the ama's load into the hull | fixed, properly engineered, not designed to fail |
| beam sockets, 4 | each ama beam's tapers and the pod beam's vertical faces | every sailing load between ama and hull; folded, the outer socket alone | form owner; specification open |
| beam channels, 2 | each ama beam and the pod's edge | the beam's guidance while folding; never a sailing load | owner |
| ama root | each ama beam and the ama | the ama's loads into the beams; it does not move when folding | owner |
| mast step | the mast on the pod beam's root | the mast's compression and its rotation | for now |
| shroud landings | the windward shrouds at the pod beam's end | the rig's tension | owner |
| lee stay landings | the lee stays at the lee deck edge, through to the skeleton | the rig's tension | owner; count open |
| dagger cassettes, 2 | each dagger rudder's crush box in its cassette, in the end skeleton | lift, steering, and a strike | owner; station open |
| ama board cassette | the trim board in the ama | the board's lift | owner |
| lee float bolt ropes | the floats on the hull's lee side, through to the frames | the floats' buoyancy | owner |
| ring frame to skin, at each frame | the skin epoxied to each ring frame; the skin's butt joins at the middle of a frame where possible | a bonded joint: the skin's panel loads into the frame | owner |
| skin to end pods | the skin on the end pods | the skin's panel loads | owner |
| anchor and drogue hard points, 4 | at both ends of the hull and of the ama | the drogue and the anchor | owner; the padeyes proposed (B2.7) |

### B2.7 Storm survival and the jury rig

**Raft mode is hurricane survival.** Bare poles; boards up, so the boat is very hard to trip; no power assumed for 36 h or more. The boat lies to a **series drogue** streamed from whichever hull end is downwind. Anchor and drogue share the same hard points, at both ends.

Proposed by the storm-survival study, not ruled:
- About 110 cones of 5 in on 120 m of 14 mm nylon, a 30 m leader and 8 to 10 kg of tail chain.
- A bridle from the hull end and the ama end, so the boat lies 10 to 20° off end-on with the ama to windward, the ama leg trimmable from a hull winch.
- Four identical titanium padeyes, 25 kN working and 75 kN ultimate.
- Sea room 60 to 80 nm.

**The jury rig.** The main mast is expected to be lost in a capsize, so the boat carries a rig to get home under. Three alternatives, none chosen:
- **Crab claw** (proposed): short spars, the mast, sail and yards stowed in the ama or a storage tube, rigged at sea after the storm abates and the Bermudan rig is cleared away. The mast about 5 m above the deck, 4.5 m above the tack, a 5.5 m stick with 0.6 m in its socket; two yards of about 8.5 m giving about 25 m².
- **Twin poles** (thought): carbon poles dropped into two keel-to-deck sockets in the main hull, a mainsail on each. Proposed: unstayed; a pole with about 1 m of bury wants 5 to 6 m of length, so it is in sleeved pieces or stows in the ama.
- **One pole in the mast's socket** (thought): the step is expected to survive the mast snapping a few feet above it.

### B2.8 What is open, and whose

**The owner's:**
- Whether the 10 ft cabin is the whole of the cockpit, or there is an open cockpit as well.
- Whether each end skeleton keeps a central web, and whether a keel band runs the full length.
- How many stays, four or six.
- The dagger cassettes' station. In earlier figures: ±2.6 m, 2.98 to 3.52 m, and about ±3.25 m. Beside it, the cabin's ends, where the hull joins, are at about ±1.5 m.
- What propels the boat folded into a berth: whether a drive leg goes in a dagger cassette, and whether the ama thrusters are retired.
- The empty-weight target.
- The cabin's width, "say ? 8 foot".

**For the structure, to be worked:**
- The torsion re-run for a closed centre assembly. Without the skin, about 145 kN·m is shown (straps and double bottom), against the 325 kN·m to carry.
- The two joins between the centre and the ends, which carry the whole hull's bending, shear and twist.
- What the datum is, now that there is no single spine.
- Design loads, a safety factor, and the frame stations that follow from them.
- The double bottom, the straps, and one stowage tube per end or two: held until the torsion is re-run.

**For the fold, to be worked:**
- Its geometry: the folded beam's height, how far it slides through the hoop, and whether it stays within the 13 ft limit.
- The power-assisted winch and ram.
- The folded stability, and the windage at the berth.

**For the rig and steering:**
- Sail area for the crossing; the mast's section; the jibs' furling; the boom.
- The balance, centre of effort against centre of lateral resistance, from either end; whether the daggers and the ama trim board can balance the boat without power, by trial.
- The crab claw's pointing, and what area a mast 5 m above the deck supports.

---

## B3. The 20 footer

### B3.1 What it proves

- The basic hydrodynamics of the hull and the ama: their motions, and that the ama neither leads nor lags.
- The fold: its geometry, worked by hand.
- The skeleton carrying all the loads, separate from the skin. It is the structural test.
- The RIB floats.
- The build: male over the skeleton.
- **Righting from inversion,** a major use case (B1.11), with the mast.
- What scale limits: it proves the geometry, the mechanisms, the load paths and the build. It does not by itself prove the 39 footer's strength, or its behaviour at sea at full size.

### B3.2 Its choices, each with its reason

- **A day sailer, and an open hull.** A cockpit about 7 ft long, to allow a hammock berth for a night (tentative). Crew of two; day sailing it can carry four, a large load for its size. When it is rough, two at most, or one.
- **Its skeleton is scaled down from the 39 footer's,** in the same three parts (B1.2).
- **Fatter than the 39 footer, by displacement.** The crew and their gear do not shrink, so it carries far more for its size and needs more volume than a half-scale hull. Displacement sets its fatness; fore and aft, it scales. An ama of relatively greater volume.
- **Two storage pods,** one in each end, and no other end tubes. They are too small to sleep in and are used for storage. They are kept because the skeleton uses them as structure: they add torsional stiffness between the end skeletons and the ring frames. No double bottom.
- **Foils:** not fitted (B1.8).
- **The rig:** a performance craft. A single stayed mast, as the 39 footer's; a moderate wing, fully rotating; a furling jib at each end, separate from the stays; it sails well under the main alone. Proposed, for the owner to rule: about 20 m² in all, a main of about 13 to 14 m² and a jib of about 6 m² at each end; a mast of about 8 to 8.5 m, a beach catamaran's size, stepped on a ball that is also the pivot for laying it over.
- **Alternative, not chosen: a crab claw quick rig,** "a quick rig to deploy and get under way with": a carbon pole of about 12 ft (tentative) dropped into a mast tube, the top and bottom yards attached, the nose secured to the bow. Proposed: the mast about 3 m above the deck, for about 10 to 12 m².

### B3.3 Its limits

| Limit | Figure | State |
| --- | --- | --- |
| Length overall | about 6.1 m (20 ft) | every state |
| Overall width | about 3.5 m (11 ft 6 in); 3.44 m from the hull's lee side to the ama's outer side | sailing; owner, unchanged |
| Overall width | at most 2.1 m, inside a trailer's 2.55 m | folded; owner (the 2.03 m of v0.41 retired) |

### B3.4 Its assemblies, with figures

Settled by the owner with the engine's ruler on 2026-12-18, 10:45 to 11:30Z. **owner** is the owner's answer that day; **arithmetic** is the ruler's working from his answers. A row not restated that day keeps its figure and mark from v0.41. The frame is the datum's (B1.2): x along the hull from midships, y across from the main hull's lee side toward the ama, z up from the waterline.

| Assembly or part | Figure | Mark |
| --- | --- | --- |
| Weights | design load 500 kg; empty 300 kg | owner |
| Ama's share | about 15%, 75 kg: about 50 kg of structure, the rest stores and the battery | 15% and 75 kg arithmetic; what it is, owner |
| Main hull | 6.1 m overall; below the waterline semicircular, radius 0.275 m: 0.55 m wide and 0.275 m draught at the design load; 5.8 m on the waterline; about 4 cm deeper with four aboard | arithmetic from the load; the 0.66 m and 0.39 m of v0.41 retired |
| Main hull, section | lee side at y = 0; centreline at y = 0.275 m; keel at z = −0.275 m; 1.25 m across at seat level, so its windward edge at y = 1.25 m | centreline and keel arithmetic; 1.25 m owner |
| Main hull, above the waterline | a deep well, bailed, not self-draining; sole at z = −0.10 m; seats on the knuckle at z = +0.25 m; gunwale at z = +0.50 m; the footwell 0.55 m wide | owner |
| Cockpit | 7 ft (2.13 m); the centre runs x = −1.07 to +1.07 m | owner |
| Centre skeleton | four frames, tied by the two footwell sides as twin girders, 0.55 m apart and 0.35 m deep; the datum (B1.2) | owner |
| End skeletons, 2 | in each end, its storage tube (the storage pod, B3.2) is the spine, about 0.30 m across, ringed by its frames, running to x = ±2.30 m; joined to the centre at the cockpit's end | owner; the tube's end arithmetic |
| Ring frames | x = ±0.625 m (the pod beam's edges: channels and sockets); ±1.07 m (the joins); ±1.35 m (the dagger cassettes' far side); ±2.30 m (the lee stay landings, the end of each storage tube). Longest gap 0.95 m | arithmetic, from what lands on them |
| Pod beam | 1.25 m fore and aft at the hull, its edges at x = ±0.625 m; its end `?`, inside the folded width; 0.94 m at its end; 0.25 m deep; underside at z = +0.45 m | edges arithmetic; 0.94 m and depth arithmetic, underside guess, as v0.41 |
| Ama beams, 2 | each about 2.3 m long, lapping the pod beam by about 1.1 m; in channels at the pod's edges | owner |
| Beam sockets, 4 | inner about y = 0.9 m, outer about y = 1.95 m; about 0.15 m across; four screw pins each | stations arithmetic; size arithmetic, as v0.41 |
| Folded | each ama beam stands upright at the pod beam's end, about 2.4 m above the water; the ama under the pod beam at about y = 1.6 m. The beam is lashed; how it is held is decided after a trial | positions arithmetic; lashing and trial owner |
| Folded, at the outer socket | the point of the beam there is 0.45 m from its ama end, which is **neither of its sailing tapers**. So here the 20 footer departs from B1.5, where folded the beam's taper nearest the ama seats in the outer socket | arithmetic; owner |
| Ama | straight and round, 4.3 m long, 0.45 m across, about 0.5 m³; its outer side at y = 3.44 m | length, width and outer side owner; volume arithmetic |
| Lee floats, 2 | each 0.15 m across and 1.3 m long | arithmetic, as v0.41 |
| Dagger rudders, 2 | 0.19 m² each; their cassettes between the frames at ±1.07 and ±1.35 m | area arithmetic, as v0.41; station arithmetic |
| Ama trim board | 0.12 m², in a cassette | arithmetic, as v0.41 |
| Mast | about 8.2 m; about 20 m² of sail; step at y = 1.0 m, on the pod beam's root | proposed, as v0.41 |
| Windward shrouds, 2 | at the pod beam's end, on the pod side of the beam channels | owner; x open |
| Lee stays | to the lee deck edge, at the frames at x = ±2.30 m | owner; station arithmetic |

### B3.5 Its interfaces

As the 39 footer's (B2.6), without the double bottom, the jury rig's sockets and the hard points' padeyes, and with its two storage pods in place of the sleeping pods and stowage tubes. Each figure is its own (B3.4).

| Interface | Between | Carries | State |
| --- | --- | --- | --- |
| centre to end skeletons, 2 | the centre skeleton's frames at x = ±1.07 m and each end's storage tube | the whole hull's bending, shear and twist | owner; the join's design open (B3.6) |
| pod beam root | the pod beam and the centre skeleton, on the frames at x = ±0.625 m | the whole of the ama's load into the hull | fixed, properly engineered, not designed to fail |
| beam sockets, 4 | each ama beam's tapers and the pod beam's vertical faces, inner about y = 0.9 m, outer about y = 1.95 m | every sailing load between ama and hull | form owner; stations arithmetic |
| folded beam at the outer socket, 2 | each ama beam, upright, at the pod beam's end, at a point that is neither sailing taper | the folded ama; lashed | owner; how it is held after a trial |
| beam channels, 2 | each ama beam and the pod's edge, at x = ±0.625 m, under the hoop | the beam's guidance while folding; never a sailing load | owner |
| ama root | each ama beam and the ama | the ama's loads into the beams; it does not move when folding | owner |
| mast step | the mast on the pod beam's root | the mast's compression and its rotation | for now |
| shroud landings | the windward shrouds at the pod beam's end | the rig's tension | owner |
| lee stay landings | the lee stays at the lee deck edge, on the frames at x = ±2.30 m | the rig's tension | owner; station arithmetic |
| dagger cassettes, 2 | each dagger rudder's crush box in its cassette, between the frames at ±1.07 and ±1.35 m | lift, steering, and a strike | owner; station arithmetic |
| ama board cassette | the trim board in the ama | the board's lift | owner |
| lee float bolt ropes | the floats on the hull's lee side, through to the frames | the floats' buoyancy | owner |
| ring frame to skin, at each frame | the skin epoxied to each ring frame; the skin's butt joins at the middle of a frame where possible | a bonded joint: the skin's panel loads into the frame | owner |

### B3.6 What is open, and whose

**The owner's:**
- Its rig's sizes (proposed in B3.2).
- How many stays, four or six (B1.6).
- How the folded beam is held, decided after a trial.

**To be worked:**
- Its displacement curves and pitching.
- For each end, the curve of buoyancy gained against immersion, set against the sail's bow-down push. Proposed: about 20 m² in 20 knots pushes the bow down with some 3 to 4 kN·m.
- The ama's match to the hull, set for the rough-weather state, two or one aboard in the hull.
- The stages of its trials: hull and ama first, then the fold, then the righting trials. Proposed, before any actuator: a motion sensor at each end of the hull and one on the ama, logging pitch, heave and their rates.
- Its structure: the torsion path, the two joins between the centre and the ends, and design loads, as the 39 footer's (B2.8).

**A note, the righting check (arithmetic):** full sail to about 15 knots with one crew sitting out; reef above.

---

This version replaces v0.42, which replaced v0.41, which replaced v0.40, which replaced v0.38. The earlier versions, with the history of how each ruling was reached, stay in the repository.
