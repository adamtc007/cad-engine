# Pacific Proa — Vision & Scope

EOP-VS-PROA-001 · v0.23 DRAFT · 2026-12-10 · Adam Cearns

This is the design's own brief. It is source to the cad-engine programme, as a `.cad` file is; intent about the DSL stays in EOP-VS-CAD-DSL-001 ("Design intent: three levels, two translations", which defines the five kinds of statement used here and the rule for a valid brief). A session never changes a figure in this file; a figure is changed by the owner and recorded in the revision record.

## 1. Vision

A Pacific proa capable of crossing the Atlantic, Cowes to Barbados, with a crew of two or three and their stores, drawn and built by its owner (owner, 2026-12-03; 2026-12-05); that is why it is 39 ft long (owner, 2026-12-05 22:23Z; was 36 ft) and sails at full beam: the length buys payload and a cockpit for that crew, and keeps the ends wide enough to house the sleeping pods and stowage tubes fore and aft, which at 36 ft are too narrow (owner, 2026-12-06). Its baseline is Madness scaled to 39 ft (first scaled to 36 ft), with a lee pod and lifting foils added (9); it is built from Madness's plans, modified (5). Wave-piercing ends. A main hull with a lee pod, in the manner of Russell Brown's proas. Separate daggerboards in the main hull give the lateral plane; a heavy, load-carrying ama that stays in the water; and twin lifting foils to leeward as its performance answer in place of flying the ama: they lift to unload the main hull, control pitch and steer, and are disposable. It takes the ground, and is kept mostly deployed on a drying mooring at Bembridge. Its beams fold and deploy on the water, so that it sails at full beam and motors folded into a marina berth on two electric azimuth thrusters on the ama, which also assist righting. For the road the ama is detached ashore and the boat trailers without it.

## 2. Limits

Tested on every build once the words exist (cad-engine Q13).

| Limit | Figure | State |
| --- | --- | --- |
| Length overall | about 11.9 m (39 ft) (owner, 2026-12-05 22:23Z), so that the ends are wide enough for the sleeping pods and stowage tubes fore and aft (owner, 2026-12-06); was about 11.0 m (36 ft), and before that at most 8.0 m | every state |
| Overall width | 24 ft (7.32 m) (owner, 2026-12-10); the lee pod lies inside it (owner, 2026-12-06). Was 24 ft 7 in (7.49 m) (owner, 2026-12-06), the beam study's overall beam at 39 ft (9); before that `?`: full, for an Atlantic crossing (owner, 2026-12-03); Madness's scaled to 36 ft gave about 7.1 m overall (7.50 m deployed at 39 ft, 9), and the fold study used about 7.0 m (22 ft 11 in), neither ruled; was at least 5.0 m; the lee pod is additional to it | sailing |
| Overall width | at most 3.66 m (12 ft) (owner, 2026-12-10), set by a marina berth; was at most 3.96 m (13 ft) (owner, 2026-12-05 22:25Z); was at most 3.66 m (12 ft) (owner, 2026-12-03); was at most 2.55 m, set by trailer width | folded |
| Main hull width with its pods | not fixed (the earlier 1.5 m is withdrawn); bounded by the folded width, see 4.1 | every state |
| Ama width | about 0.69 m at 39 ft (the hull study, provisional; 9); was about 0.6 m (2 ft) at 36 ft (owner, 2026-12-03); was 0.55 m, as the reference's; the ama carries little displacement | every state |

What follows from these: the fold moves each beam inboard between two socket locations (how is open, Q60), all of it between the hull and the ama, on one side. At 39 ft it folds from 24 ft to the 12 ft limit (owner, 2026-12-10) (4.1). The fold's figures are in 4.1, and are still the beam study's for 24 ft 7 in and 13 ft, to be re-run (Q59); the width budget of v0.19 is withdrawn.

## 3. Structure

Names are the owner's. A part marked "n off" is one part, instanced.

| Part | Off | Notes | Envelope |
| --- | --- | --- | --- |
| main-hull | 1 | Wave-piercing ends; accommodation pod amidships; a lee pod, as on Russell Brown's proas; carries the hull-side stubs. Round, near-semicircular sections below the waterline, flat panels above; no flat keel panels; chosen for a wide payload window (owner, 2026-12-05). Skins wrapped on a structural skeleton (4.3) | about 11.9 m (39 ft) long (was 36 ft); at 39 ft see 9 ("At 39 ft"); the earlier figures at 36 ft were about 10.5 m on the waterline, 0.85 m wide there, about 0.5 m draft (provisional, from the hull concept of 2026-12-05); an ama-side (seat) pod is needed, and is not yet defined (owner, 2026-12-06; Q23); depth open |
| spine | 1 | The main hull's internal structural beam, end to end; carries the stem and stern stay fittings, the daggerboard and foil cassettes, the hull sockets and stubs, and the mast step (owner, 2026-12-05) (4.3) | Open |
| ring frame | `?` | Part of the spine; support the skin panels against green water, and transfer torsion between the spine and the skin; the two at the beams carry the hull socket, a foil cassette and the chainplates together (4.3) | Open |
| keel band | 1 | A solid, thick laminate along the half-moulds' centreline seam: the spine's bottom flange and the beaching wear zone; a tapered fillet into both hull halves (owner, 2026-12-05) (4.3) | Open |
| ama | 1 | Surface-piercing and wave-piercing, its deck lower than the main hull's (owner, 2026-12-10). Carries the ama-side stubs, and dense payload: anchors, batteries, stores, watermaker (owner, 2026-12-05) | Narrow and deep: about 8.67 m long, 0.69 m wide and 0.80 m deep at 39 ft (provisional, the hull study; 9); was about 0.6 m wide and 8.0 m long at 36 ft; it picks up displacement gradually as it is pressed down, so there is no snap roll |
| seat pod | 1 | On the main hull's ama side. Needed; what it is, its size and what it carries are not yet defined (owner, 2026-12-06; Q23). It no longer carries the beams' sockets (withdrawn 2026-12-03). Folded, the ama tucks in and under it a little (owner, 2026-12-10; 4.1) | `?` |
| beam | 2 | Identical; one piece, 3.96 m, carbon/Kevlar, about 0.45 m deep (owner, 2026-12-05 22:28Z); slides between two socket positions at each end (4.1) | Open |
| hull seat | 2, one per beam | Fixed: bonded into the combined ring frames at ±2.5 m; two socket positions 0.86 m apart (owner, 2026-12-05 22:28Z) | Open |
| ama stub | 2, one per beam | Fixed to the ama, 3.96 m long, with two socket positions 2.68 m apart and guide channels between them (owner, 2026-12-05 22:28Z) | Open |
| beam joint | 4, at each end of each beam | Sub-assembly: a circular titanium socket and plug, with two-level elastomer flex and a secondary strap, at 10× design load (4.2); where the fold's weight and complexity are concentrated | Open |
| guide channel | 4 sets | PTFE/nylon channels between the socket positions, at hull and ama; they guide the beam out, up and back and carry no sea load (owner, 2026-12-05 22:28Z) | Open |
| diagonal stay | 2, crossed, wire | Stopped the ama swinging fore and aft when the v0.19 sockets turned; whether still needed is open (Q24) | Open |
| daggerboard | 2 | Separate boards in the main hull, the lateral plane, each in a structural cassette bonded beside the spine (owner, 2026-12-05); a board is a fuse: it fails before its cassette, and a spare can be swapped in at sea | Identical; at about ±3.25 m from midships, outside the main cabin, 0.74 m² each at 39 ft (provisional; 9); was about ±3.0 m (owner, 2026-12-05 22:22Z) and 1.4 m span × 0.45 m chord at 36 ft |
| ama board | 1 | A single daggerboard in the ama, for redundancy of lateral plane and for balance, not for steering (owner, 2026-12-05 22:31Z) (4.4) | About 0.47 m², at the ama's midships, in its own watertight trunk (provisional; 9) |
| lifting foil | 2 | To leeward; the performance answer in place of flying the ama: lift assist to unload the main hull, and pitch control (owner, 2026-12-05) (was: to keep the boat effective when the ama flies, 2026-12-03). Disposable, being exposed to debris; lift and steer only, not the lateral plane (owner, 2026-12-05). A submerged L/T foil with a Moth-style wand on its strut head; the strut turns 180° at a shunt | In the combined beam frames, at about ±2.5 m; about 0.47 m² each at 39 ft (provisional; 9); was about ±2.3 m and 0.5 m² at 36 ft |

| ama thruster | 2 | Electric, ducted, 3 kW azimuth pods turning through 360°, one near each end of the ama, on its inboard face (pivot at about ±2.9 m) (owner, 2026-12-05). Each leg tilts 90° along the ama's side, and the stowed position is the righting position, prop axis vertical. Mounts and ama frames sized for 6 kW: 5 kN·m about any axis plus 7 kN shear | Open |
| mast | 1 | Single, stayed as Jzerro's is (owner, 2026-12-10); a carbon wing mast, moderate, not extreme (owner, 2026-12-05); rotates both ways for the shunt; its step on the spine or on a mast arm to windward is open (Q48, the rig study) | Open |

Withdrawn 2026-12-05 (owner): the knee fold of 2026-12-03 (hull stub, 12 ft mid-beam with a knee, ama stub; the crutches and the tongue). Withdrawn 2026-12-03 (owner): the beam socket at each beam end (tapered, polyurethane-lined, turning); the fold joint (elbow, two pins); the ama clamp (saddle pads and latches). Withdrawn 2026-12-05 (owner): the board-unit (daggerboard with integrated rudder).

## 4. What moves, and the states

- The ama moves on the main hull when each beam is released at both ends and slides inboard between its socket positions, out, up and back along guide channels (4.1). The hull seats and the ama stubs do not move on their hulls. (The knee fold and, before it, the parallelogram hinge of Farrier's trimarans are withdrawn.)
- Each daggerboard moves in its cassette; each lifting foil's strut turns 180° at a shunt, and its wand sets its lift.

| State | What holds |
| --- | --- |
| Sailing | Each beam locked in its outboard socket positions at hull and ama; boards down. The usual state, under way and drying out on the mooring |
| Folding | Afloat, at near-zero speed, both beams together; the joints released; each beam moves out, up and back along its guide channels, which carry no sea load |
| Folded | Afloat, the ama in the water; each beam locked in its inboard socket positions at hull and ama; at most 12 ft (3.66 m) overall; motors in and out on the ama's thrusters |
| Aground | Boards and foils raised; nothing below the hull bottoms; the main hull on its keel band and the ama on its bearing strip. No flat bottom is needed: two hulls cannot tip (owner, 2026-12-05). The usual state on the drying mooring at Bembridge, deployed and locked |
| Raft (storm) | Hurricane survival mode (owner, 2026-12-05 22:36Z): deployed and locked, no sail set (bare poles), no power assumed for 36 h or more; lying to a series drogue from the downwind hull end (4.4b). Proposed, provisional: foils and boards up, vane towers folded |

### 4.1 The beam and its fold (owner, 2026-11-17; revised 2026-12-03 and 2026-12-05)

Figures are the beam study's baseline, https://claude.ai/artifact/HR3UdVrzfvRgVAXFzzTFZ2, at 39 ft; provisional unless marked as the owner's.

- The main hull carries a lee pod, in the manner of Russell Brown's proas (Jzerro). It forms part of the cabin. It does not fold or detach. Its main purpose is righting moment if the ama flies; it is storage, not seating.
- The boat lives deployed, on a drying mooring, and dries out deployed and locked. It folds afloat to motor into and out of a marina berth of 12 ft (3.66 m) (owner, 2026-12-10; was 13 ft, 2026-12-05; was 12 ft, 2026-12-03). For the road the ama is detached ashore (owner, 2026-12-03), so no trailer width is set by the fold.
- **The beams and their fold are open** (owner, 2026-12-10); the sliding beam below is a candidate, no longer the baseline. This is a living document: it records what is known, what is thought and what is not known.
  - Known: the overall width must come down by half, 24 ft to 12 ft.
  - Known: the fold carries the beam's bending over an overlap in a socket, not through a hinge pin (owner, 2026-12-10). Why: at the beam root's 490 kN·m (9) a hinge with knuckles the beam's 0.45 m depth apart sees about 1,090 kN at each, an overlap of 1.28 m about 380 kN; and the ama is always to windward, so its load reverses and a stay under the beam relieves it one way only. A beam that swings back on hinges, as the Dragonfly 40's do, costs that against this requirement.
  - Thought: a camlock-style socket is structurally the best joint.
  - Thought: two socket locations at each end of a beam. Retracted, at the edge of the ama and of the main hull; extended, at the ends of stub beams on the ama and on the main hull.
  - Not known: how to move a beam between its two socket locations safely on the water (Q60).
  - The rows of 3 for the beam, hull seat, ama stub and guide channel, and the Folding state above, describe the sliding-beam candidate.
- **Candidate, was the baseline: fixed stubs with a sliding beam** (owner, 2026-12-05 22:28Z; open again 2026-12-10). The hull seats are fixed, bonded into the combined ring frames at ±2.5 m. The ama carries a fixed stub of 3.96 m with twin socket positions and guide channels between them. Each beam is one piece, 3.96 m of carbon/Kevlar about 0.45 m deep, and slides between the twin socket positions at each end: 0.86 m apart at the hull, 2.68 m apart in the ama stub.
- **The fold path** is out, up and back, in PTFE/nylon guide channels that carry no sea load. The beam overlaps each seat by about 1.28 m. The fold is made afloat at near-zero speed, both beams together.
- Deployed, 24 ft overall; folded, at most 12 ft (owner, 2026-12-10; was 24 ft 7 in and 13 ft).
- **Folded, the ama tucks in and under the hull's pod or pods a little** (owner, 2026-12-10), so that the 12 ft is met: the ama is surface-piercing and wave-piercing, and its deck is lower than the main hull's. This restores the tuck withdrawn 2026-12-03; the pod carrying the beams' sockets and the ama clamping to the pod stay withdrawn. The owner's observation of Jzerro (2026-12-10, not checked): its beam connections go down at about 70° into the top of the ama, which shows its ama's topsides are low.
- **Not yet re-run at 24 ft and 12 ft** (Q59): the beam and ama stub of 3.96 m, the socket spacings of 0.86 m and 2.68 m, the 1.28 m overlap and the beam system's weight, here and in 3 and 9, are the beam study's for 24 ft 7 in folding to 13 ft. The fold now takes up 3.66 m, where the two spacings give 3.54 m; and a 3.96 m beam is longer than the 3.66 m folded limit.
- The beam's bending falls roughly linearly from hull to ama; the hull socket takes the root moment.
- Whether the ama-side (seat) pod stays is open (Q23).
- A single solid deck between hull and ama is not wanted: it has nowhere to stow.

Withdrawn 2026-12-03 (owner), from v0.19: the ama-side pod carrying the beams' sockets; the ama tucking under the pod and clamping to it (the tuck restored 2026-12-10, owner; not the clamp), the beams unloaded when folded; tapered polyurethane-lined sockets at both beam ends; one elbow joint per beam and the three candidates for moving the beams; the width budget in o, the ama's overlap under the pod; the 2.55 m trailer width. Withdrawn 2026-12-03, before written here: the single stub sliding on rails on the beam's top deck (v3), and the mid-beam clamped flat onto the stubs. Withdrawn 2026-12-05 (owner, 2026-12-05 22:28Z): the knee fold (v4: a 12 ft mid-beam with a knee between fixed stubs, its halves parked on crutches), the 12 ft folded width (restored 2026-12-10, owner), and 8 ft 6 in.

### 4.2 The beam joint: draughting brief (owner, 2026-12-03; revised 2026-12-05)

At each end of each beam, 4 off. Figures are the beam study's baseline, https://claude.ai/artifact/HR3UdVrzfvRgVAXFzzTFZ2, provisional.

1. A circular titanium socket and plug (owner, 2026-12-05 22:28Z). The faces are metal to metal, pulled together by cam studs; the cams hold the faces against bending.
2. Twin cones carry all the lateral load (owner, 2026-12-03); no credit is taken for face friction. A thin polymer liner in the cone only, never under the clamped face.
3. Two-level elastomer flex (owner, 2026-12-05 22:28Z): stage 1 in the socket (small travel, stiff); stage 2 in the socket's mount to the hull or ama, larger and damped, mostly at the ama end. Metal stops close before 10×, so the 10× load is carried metal to metal.
4. A secondary strap at each joint.
5. Material: titanium (Ti-6Al-4V). It galls on itself and in threads: liner, and studs with MoS₂ or anti-seize. Removable for inspection between crossings.
6. Factors: the joints at 10× design (J1 about 490 kN·m ultimate); the hull socket and the ring frames at least 610 kN·m, plus the foils' roll moment.
7. The fold mechanism and guide channels are sized for the fold's transition loads only.

Mass of the beam system, both beams: about 380 kg.

**The drying mooring.** Dry out deployed and locked; folded is also acceptable. The ama has a flat, sacrificial bearing strip; the hull and pod carry the boat, the ama only its own weight.

**What is open.** The joints' sizes; the elastomer cartridges' stiffness and damping, to be set by strain-gauge trials (4.5); the fold's drive and gear; whether the diagonal stays are still needed.

### 4.2a Propulsion and power (owner, 2026-12-05)

- **Thrusters, not an outboard.** The boat enters a berth and is pushed sideways into it, in the manner of a Voith Schneider ferry, and the thrusters also assist righting. So: two electric, ducted azimuth pods turning through 360°, on the ama, giving most thrust at low speed. An outboard does not do this.
- **Two 3 kW pods**, joystick-controlled together (owner, 2026-12-05), one near each end of the ama on its inboard face, pivots at about ±2.9 m. Mounts and ama frames sized for 6 kW (5 kN·m about any axis plus 7 kN shear), leaving room to grow. Each leg tilts 90° along the ama's side; stowed is the righting position, prop axis vertical.
- **Expected** (from the ama thruster concept of 2026-12-05 (https://claude.ai/artifact/MrbK3JKuHKW8SrZnkMGyDn), provisional): about 1.7 kN total, holding the boat beam-on in about 25 kn steady wind; about 8.8 kN·m of righting moment.
- **Power.** A 48 V LiFePO4 bank, which is also the house bank, and the motor controllers are in the ama, in boxes rated to 10 m depth. Only two CAN cables (one per beam) and a 48 V house feed cross the beams, with wet-mate connectors at J1 and J2. The system weighs about 150 kg, nearly all in the ama, which suits the ama as the payload store.
- **Windage.** A proa lies more to the wind than to the tide; the boat's windage is to be considered throughout (owner).

### 4.3 Hull structure and build (owner, 2026-12-05)

- **The central spine takes all the primary loads: the rig's, the daggerboards', the foils' and the beams'** (decided, owner, 2026-12-05). The main hull is mainly a structural skeleton and partly monocoque: the rig, the boards and the beam connections are the highly stressed parts, and the skins much less so. So the spine runs end to end and carries the stem and stern stay fittings, the daggerboard and foil cassettes, the hull sockets and stubs, and the mast step. The skins are wrapped around it.
- **Load paths** (ruled, owner, 2026-12-05 20:35Z). The ring bulkheads are part of the spine. The spine carries the bending and every concentrated load: the rig's, the daggerboards', the foils' and the beams'. The skin carries all the torsion: it is primary torsion structure, not margin. This replaces the earlier rule of the same day that the spine carries every load with the skin as bonus margin. The skin is still not counted for bending, so a punctured skin costs torsional stiffness, not the bending path (Q50). The spine is still where the owner expects the material and weight saving.
- **The spine's construction** (provisional, from the spine study of 2026-12-05, revised 20:41Z after the owner's rulings (https://claude.ai/artifact/4hroHtaLapXjZB5ZmXMTWj), not ruled; it supersedes the study's closed box): an I-section girder on the centreline, full depth from keel band to deck; caps of unidirectional carbon, the bottom cap being the keel band; one web of ±45° carbon over PVC foam; hard-point inserts where the stays, cassettes, sockets and mast step bear. The ring bulkheads are part of it, and diagonal bracing runs between the frames (owner, 2026-12-05). The build method is open (Q45); the study proposes pultruded caps, flat-infused webs, a vacuum-bagged wrap and a 60 °C tent post-cure, with no prepreg.
- **Rescaled to 39 ft** (the spine study, 22:24Z, provisional; it supersedes the 36 ft figures below, which are kept for the record): spine 11.5 m long, 1.08 m deep midships, 0.87 m at the ends; caps 300 mm wide, 1,750 mm² (sag ultimate about 450 kN·m); web 1.24 mm ±45° on 18 mm H80; torsion basis 325 kN·m, the owner's ama-bounded rule scaled to the larger ama (ruled, owner, 2026-12-05 22:31Z), skin flow about 185 N/mm; straps 360 mm², get-home about 145 kN·m; end cells about 260 kN·m; frames at 0, ±2.5 (beam frames), ±2.98, ±3.52, ±4.77, ±5.74 m; beam frames about 700 kN·m, pending the beam study's socket figure at 39 ft; cassettes 47 kN·m, at x = 2.98–3.52 m; mast arm 1.26 m offset, about 225 kN·m at its root (Q48); structural system about 425 kg, against about 320 kg for a like-for-like monocoque.
- **The spine's sizing** (provisional, from the spine study of 2026-12-05, revised 20:41Z after the owner's rulings (https://claude.ai/artifact/4hroHtaLapXjZB5ZmXMTWj), not ruled):
  - Caps: 280 mm pultruded UD, 1,410 mm² to ±3.4 m, then 35% of that at the ends; sized by stiffness (rig sag 10 mm or less). The bottom cap is the keel band, with a 4 mm glass wear layer.
  - Web: one, 1.24 mm ±45° carbon on 15 mm H80 foam; framed openings up to 40% of the depth allowed. H200 only as rings round the hard points; no bolt through foam. The girder about 78 kg.
  - Torsion, in the skin: basis 250 kN·m (owner's ruling). The shell flow is about 167 N/mm, needing 0.86–1.26 mm of ±45° glass in total. The skin's floor is set by ISO 12215-5 category A, not by torsion (Q37); if that schedule falls short, one ply of 600 g ±45° carbon per face over ±2.3 m (14 kg at most). The frames hand torsion to the skin through 100 mm flanges (about 300 N/mm at the local 450 kN·m).
  - Diagonal bracing: 24 tension-only UD carbon straps of 270 mm², in a triangle (both sides and under the deck), in 4 bays between ±2.3 m. With the skin whole they share about 32% of the torsion; with the skin holed they give a get-home torsion of about 110 kN·m, about 4.4° of twist at working load. About 29 kg.
  - Frames (revised 22:23Z, after the daggerboards moved): 0 (mast, with the mast arm), ±2.3 m (the combined beam frames: a transverse box rated 540 kN·m, the joint 450), ±2.75 m (partial, the cassette's inboard end), ±3.25 m (the cassette's outboard end; replaces the ring at ±3.4 m), ±4.4 m (collision), ±5.3 m (end blocks with titanium tangs). The daggerboard frames at ±1.2 m are gone.
  - Each daggerboard cassette is a watertight trunk on the windward side of the stepped web, in the stowage cell, at x = 2.75–3.25 m; the keel band stays continuous; the board's roll moment goes into the closed end cells (provisional, 22:23Z).
  - End tubes (owner: four, two in each end, a bunk and a stowage tube; the spine study's proposal, revised 20:44Z, provisional): bays at x = ±2.4 to ±4.4 m. Two tubes side by side do not fit with the web on the centreline, so in those bays the full-depth web runs between the pair, stepped 130 mm to windward onto the cap's edge, the caps unchanged on the centreline: a channel section, the step carried at the beam frame and the collision frame. No keel girder. The bunk to leeward, about 0.57 m wide at the head and 0.43 m at the feet, about 0.5 m to the deck; entry from the pod through the hull's leeward side at x = 2.4–3.0 m, and a deck hatch at the head, also the escape. Stowage to windward, about 0.31 m wide. The widths rest on the study's assumed hull and are to be checked against the stretched lines.
  - Tube arrangement (owner, 2026-12-06 15:45Z): in each end the sealed stowage tube is low, near the keel, and the sleeping pod is above it. Each sleeping pod is 2 m long, for the crew; the low stowage tubes take whatever fits (owner, 18:38Z). This stacks the tubes and supersedes the side-by-side layout (bunk to leeward) of the spine study's proposal above; the cells' sections and torsion figures are to be re-run. Re-run by the spine study (provisional, 2026-12-06 15:48Z): per end, x = ±2.6 to ±4.77 m, two sealed low stowage tubes either side of a low centreline web, the keel band up to a structural floor about 0.49 m above the keel; one sleeping pod above, full width with no web through it (about 0.8 m wide at the head, 0.6 m at the feet, about 0.55 m floor to deck); a two-storey closed box of about 0.66 m², about 275 kN·m per end; the board cassettes at x = 2.98–3.52 m against the windward walls. The pods are bonded to the topsides as one laminate (−15 kg); the low tubes are kept separate from the bottom skin (crush and puncture). Pod entry through the inboard end diaphragm; the deck escape hatch framed (50 mm surround, +2 plies); sole and floor hatches in torsion bays are bolted structural lids (about 12 × M6 on 300 × 300 mm), one per bay.
  - Double bottom and straps (owner: double bottom 2026-12-06 15:49Z; straps restored 23:46Z): the end cells lie outboard of the beam frames, so they cannot carry the cabin bay's 325 kN·m. The low tubes continue through the cabin as a sealed double bottom under the sole, x = ±2.5 m, kept for buoyancy, and the diagonal tension straps are kept as well (restored, owner, 23:46Z). Provisional, from the spine study's correction of 23:47Z (its earlier figures of 1.5 m³, 165 kN·m and 24% were wrong): with the sole at WL−0.29 m the double bottom is about 0.61 m³ gross, about 5% of the intact torsion and about 60 kN·m get-home on its own; with the straps (360 mm², about 29 kg) about 145 kN·m get-home with the skin holed. Intact torsion is carried by the combined hull, pod and roof cell of option C+ (about 2.4 m², shear flow about 68 N/mm at 325 kN·m). Spine system about 425–440 kg at 39 ft.
  - Cabin and roof (owner, 2026-12-06, option C+, 19:39Z; replaces option C, pod roof only, chosen earlier that day): one cabin for x = ±2.35 m under a roof at WL+1.35 m spanning the lee pod and the hull's leeward deck strip, y = −1.57 to −0.15 m. The leeward deck strip and the topside above WL+0.25 m are cut away there, so the pod, the roof and the hull form one closed torsion cell and the pod becomes primary structure. Both caps stay on the centreline; the web sits at y = +0.15 m for the full length. Provisional, agreed by the spine, hull, rig and accommodation studies, not ruled: the beam frames at ±2.5 m as closed rings round hull and pod; a laminated roof-to-deck corner at y = −0.15 m; the lee pod over x = ±2.75 m with full-height strut turrets; a 0.07 m deck crown in the end bays; a pop-top over the galley, its raised top at most WL+1.65 m; berths as two pipe cots in the pod and a sling in each sleeping pod; escape hatches in the pod's outer wall at x = 0 and in each sleeping pod's leeward flare, sills at WL+0.30 m or higher; about +120 kg of fit-out. The roof's windage costs the thrusters their berthing margin at 25 kn (Q49).
  - The end tubes are structure: they earn their keep (owner, 2026-12-05 20:45Z). They need not be cylinders; they add torsional stiffness to the hull and spine through the ring bulkheads, and are watertight compartments (owner, 20:47Z). Proposed by the spine study, provisional: each end's pair is two closed trapezoidal cells. The floor, the outer walls (following the topside flare about 25 mm inboard, separate from the skin) and the shared web are minimum-gauge carbon sandwich; the deck over the end bay is the cells' roof and counts as spine there. The cells are bonded to the beam frame and the collision frame. Per end: 0.53 m² enclosed, about 221 kN·m of torsion capacity, GJ about 1.3e7 N·m², nearly doubling the end bays' torsional stiffness; with the bottom or topsides holed, the ends keep about 220 kN·m. The main torsion bay, between the beam frames, is the cabin, so its get-home is the straps' and double bottom's, about 145 kN·m (Q50; revised 2026-12-06, provisional).
  - Watertight compartments, per end: the forepeak, the bunk cell, the stowage cell, and the under-floor void, sealed or foam-filled. Hatches gasketed, dogged and openable from both sides. About +9 kg for the boat, mostly hatches. The end bays' 0° plies are dropped and the caps taper from x = 2.6 m (the earlier proposal of 20:45Z).
  - The structural system about 305 kg against about 240 kg for a reinforced monocoque, like for like: about +65 kg (Q41).
- **Findings from the spine study:** (1) in service the skin would carry about 60% of the torsion anyway, being stiffer; answered by the ruling above: the skin carries all of it, and its ±45° plies and frame bonds are sized as primary structure (Q47). (2) The mast arm, carrying the mast step 1.16 m to windward, conflicts with "the mast stepped on the spine" (Q48).
- **The skin is still strained.** Bonded to the frames, it will carry load whether counted or not, so the skins and bond lines are checked for the strain they will see: peel at the frame flanges, and the cut-outs for the cassettes and sockets.
- **Accommodation** (owner, 2026-12-05): a central main cabin. The main hull's ends are not habitable, except for four tubes, two in each end: in each end one is a bunk and one is stowage, the stowage tube low near the keel and the sleeping pod above it (owner, 2026-12-06). Normal crew is two; at most three, hot-bunking in the two sleeping pods on watches, as the Royal Navy shared hammocks (owner, 2026-12-06).
- **Ring bulkheads** are part of the spine, and the rounded hull skin is bonded to them (decided, owner, 2026-12-05). They carry torsion into and out of the skin and support the skin panels, against green water among other loads. The panels are sized to ISO 12215-5, design category A (offshore) (decided, owner, 2026-12-05). At each beam, one ring frame carries the hull socket, a foil cassette and the chainplates together (agreed with the fold study; sized provisionally at about 560 kN·m until a frame analysis).
- **Keel band.** Along the centreline seam where the two half-moulded skins meet, a solid, thick laminate: the spine's bottom flange and the beaching wear zone. It has a tapered fillet into both hull halves, the core bevelled at 1:3 and the plies stepped.
- **Hull form.** Round, near-semicircular sections below the waterline, for least wetted area and most payload per unit of drag; flat panels above. The reason (owner, 2026-12-05): a wide payload window and low sensitivity to load. A longer, rounder hull sinks less for each extra kilogram, so about 500 kg of crossing stores costs some acceleration and some wetted area but brings no performance cliff edge; a near-V canoe hull does. The price is a dearer build (moulds, core, labour) than the plans' cheap flat-plywood hull. Jzerro had a very small payload window, a trade-off its designer accepted knowingly. Beaching and drying out need no flat keel panels, because two hulls cannot tip; the keel band takes the wear.
- **Build.** From Madness's plans, stretched to 39 ft (was 36 ft). Foam sandwich in place of Madness's plywood, laid in female half-moulds, in the manner Farrier's boats are built, for the main hull and the ama. The pod and the beams are sub-assemblies. The spine and frames are the jig: the skins can be tweaked as they are bonded onto them.

### 4.4 Boards and foils (owner, 2026-12-05)

- **Daggerboards** are the lateral plane: two separate boards in the main hull, each in a structural cassette: a watertight trunk beside the spine's web in the end bay's stowage cell (4.3). A board is a fuse. It fails before its cassette and the hull, and a spare can be swapped in at sea. Provisional (provisional, from the hull concept of 2026-12-05): two identical boards at about ±3.0 m, outside the main cabin (owner, 2026-12-05 22:22Z), 1.4 m span × 0.45 m chord (0.63 m² each); at 39 ft these are superseded by about ±3.25 m and 0.74 m² each (9); fuse at about 20 kN·m, cassette at about 40 kN·m.
- **Lifting foils** are the performance answer in place of flying the ama (owner, 2026-12-05): with a heavy, load-carrying ama in the water, they lift to unload the main hull and control its pitch. They also steer. They are disposable, being exposed to debris, and are not the lateral plane. Each is a submerged L/T foil with a Moth-style mechanical wand on its strut head; the strut turns 180° at a shunt, so only the leading unit's wand is live. Surface-piercing foils were rejected offshore (ventilation, weak pitch control). Provisional (provisional, from the hull concept of 2026-12-05): about 0.5 m² each, in the beams' ring frames at about ±2.3 m, about 1.0 m to leeward.
- **Ama board** (owner, 2026-12-05 22:31Z): a single daggerboard in the ama, for redundancy of lateral plane and for balance, not for steering. Provisional (from the hull concept of 2026-12-05): about 0.47 m² (about 1.2 m × 0.39 m), at the ama's midships, in its own watertight trunk, not in the battery bay; fuse about 12 kN·m, cassette about 24 kN·m; raised by an electric hoist on the ama's 48 V bank over CAN, with a manual backup.

### 4.4a Steering (owner, 2026-12-05 22:31Z)

Every steering option is provisioned. The electric autopilot stays, but on the crossing battery capacity and recharge cannot be relied on, so a zero-power windvane is a full primary, not a backup. Proposed by the hull concept of 2026-12-05, provisional:

- Two pilot drives, one on each foil strut's stock, with a clutch, on CAN.
- A trim tab of about 20% chord on each foil strut (a tube-in-tube stock beside the flap's pushrod), so the pilot can steer on the tab at about 2–5 W.
- Two fixed vane heads on folding towers at the main hull's ends, in clean air (the pod roof is under the boom), each linked about 3 m to the strut tab at its own end.
- Board balancing (4.4) does the heavy work; sheet-to-tiller blocks are fitted.
- The spare strut comes with its tab.
- Steering adds about 55 kg.
- Known weakness: on apparent wind the vane wanders in surges, so the boat reefs earlier under vane.

### 4.4b Storm survival: raft mode (owner, 2026-12-05 22:36Z)

Raft mode is the hurricane survival mode (owner). No sail is set (owner, 22:39Z), and no power is assumed for 36 h or more. The boat lies to a series drogue. The anchor and the drogue share the same hard points, at both ends (owner, 22:37Z).

Proposed by the storm-survival study of 2026-12-05, provisional:

- Foils and boards up, vane towers folded.
- A series drogue of about 110 cones of 5 in on 120 m of 14 mm nylon, a 30 m leader and 8–10 kg of tail chain.
- It streams from whichever hull end is downwind, on a bridle from the hull end and the ama end, its apex about 2 m to the pod side, so the boat lies 10–20° off end-on with the ama to windward; the ama leg is trimmable from a hull winch.
- Four identical titanium padeyes, shared by anchor and drogue: the hull ends on the spine's end frames at ±5.74 m, the ama ends at about ±4.3 m; 25 kN working, 75 kN ultimate. The drogue governs; storm anchoring is about 18 kN. No padeyes at the beam centres. The spine study (provisional) places each hull-end padeye above the waterline, bolted into the solid spine end block, rated within ±45° sideways and ±35° vertically; the caps carry at least 70% forward of the collision bulkheads (about +5 kg); no clash with the forestay tang or the vane tower's base.
- Beams: in-plane bending at the hull socket of about 42 kN·m design, 85 kN·m ultimate per beam, from the ama leg; the sliding beam's axial lock holds at least 25 kN ultimate both ways.
- Sea room: allow 60–80 nm (drift about 1.5 kn).
- **Unsinkable** (owner, 2026-12-06 15:41Z): the boat is an unsinkable raft under a drogue, and the end tubes do double duty, as structure and as buoyancy. All four tubes have hatches. The two sleeping tubes are normally open, for ventilation; the two stowage tubes, used for dry stowage, are sealed (owner, 15:43Z). The bunk tubes' hatches are dogged in a storm, and whenever the drogue is out or the boat is unattended at sea (proposed). Proposed by the spine study at 39 ft, provisional (rechecked 15:43Z): flooded sinking weight about 900 kg with three crew on deck, 1,080 kg with 20% margin. With all four cells sealed and the under-floor voids foam-filled, no credit for the cores: about 2,435 kg of lift (2.3×). In normal use, bunk tubes open: the stowage cells (about 535 kg net of their stores) plus the voids give about 1,135 kg (1.05×), floating just; about 2× with the sandwich cores counted. Without the foam-filled voids and with no core credit, the boat sinks in normal use, so the study proposes the foam-filled under-floor voids (about 0.6 m³, 18 kg) as a requirement, not an option (owner to rule, Q55). Superseded by the stacked layout's re-run (15:48Z, provisional): with the double bottom (ruled, Q56), corrected 23:47Z: about 2.0× in normal use with the pods open (1.2× with no core credit) and about 3.3× in a storm; without the double bottom 1.1×; without the double bottom and the forepeak foam, it sinks. No credit is taken for the ama, provided its flooded net weight stays at 150–300 kg.
- **Living in a closed bunk cell** (proposed by the spine study, provisional; for when a sleeping tube's hatch is shut): each bunk cell has a 12 V fan of at least 4 m³/h per person, drawing through twin snorkel lines with float-ball check valves, one to the deck and one to the hull bottom, so one is dry upright or inverted; a CO₂ alarm (a sealed 0.7 m³ cell reaches 1% CO₂ in about 20 minutes); gasketed hatches dogged from both sides, with ports; a hand bilge pump per cell; cells pressure-tested at 0.1 bar; about +2 kg per bunk cell.
- Ama thrusters in raft mode (proposed by the thruster study, provisional): both pods stowed and pinned in their cradles; a Raft setting on the joystick mixer locks out Berth and Transit and keeps only Righting armed, so the battery's righting reserve survives 36 h of house use. Thrust is not used to hold the lie (about 5 kN·m of yaw against about 70 kN·m from the bridle). A faired fence about 0.15 m high on each cradle's end-facing edge takes green water (about 2.3 kN·m on the stowed pod, inside the 5 kN·m stow lock) and guards against a slack drogue leg, the ama-end padeye being about 0.5 m from the stowed pod. On drogue recovery only the upwind-end pod runs, at low power. At 39 ft the pod pivots move to about ±3.1 m.

### 4.5 Build and verification (owner, 2026-12-05)

- This V&S is the cad-engine DSL programme's project: the design is driven from it, through its brief, down to drawn parts (owner, 2026-12-05).
- **The structural core is the key assembly, and is built first, as a test article:** the spine, the beams, the sockets and the fold mechanism. It is stress-tested with strain gauges before any skin is built (owner, 2026-12-05). What it shows feeds back into the V&S before the moulds are committed.
- **Test plan, in outline** (a proposal, not yet ruled in detail):
  1. Proof-load the article to the design load, not to ultimate, so it remains usable.
  2. Take ultimate and fatigue on coupons, or on a sacrificial socket and joint, not on the article.
  3. Strain-gauge rosettes at the socket and joint faces, on the spine near the ring bulkheads, and at the beam roots. Once a skin panel is on, gauges on the skin and spine together measure the actual spine-to-skin load split.
  4. Measure the stiffness of the elastomer cartridges, if they are fitted (Q35).
  5. Run the fold cycle on the article: the effort, the seating of each joint, and the gauges' readings before and after.
- The measured figures may let the joints come down from 10× (Q32), and set the compliance (Q35).

## 5. Ruled choices

- Build basis: Madness's plans, bought under CLC's one-boat licence (modifications allowed if the boat is not called a Madness), stretched to 39 ft (owner, 2026-12-05; 39 ft at 22:23Z, was 36 ft).
- Hulls and beams: vacuum-bagged GRP in foam sandwich, with some carbon fibre, in place of the plans' plywood; female half-moulds for the main hull and the ama (owner, 2026-12-05).
- Structure: a central spine, its ring bulkheads part of it, takes the bending and all rig, daggerboard, foil and beam loads; the rounded skin, bonded to the ring bulkheads, carries all torsion (ruled 20:35Z) and is supported by them; panels to ISO 12215-5, category A; a solid keel band (4.3) (owner, 2026-12-05).
- Weight: as light as the reference, which is light; the folding parts are additional weight and complexity, and are kept together in one sub-assembly.
- Beam joints: circular titanium sockets and plugs, metal-to-metal faces on cam studs, twin cones for lateral load, two-level elastomer flex and a secondary strap, at 10× the design load (owner, 2026-12-03; 2026-12-05).
- Fold: fixed stubs with a sliding beam between twin socket positions; guide channels carry no sea load (owner, 2026-12-05).
- Other fittings (guides, drive): stainless steel, for now.
- Rig: a single stayed carbon wing mast, moderate, not extreme, with a bermudan main and jibs (owner, 2026-12-05). Twin masts are rejected: in the owner's view they do not perform as a bermudan with jibs does, a conclusion the owner believes Russell Brown also reached.
- Boards: two separate daggerboards in the main hull, the lateral plane, each in a structural cassette; the board is the fuse (owner, 2026-12-05). (Was twin daggerboards with integrated rudders.)
- Foils: twin lifting foils to leeward, the performance answer in place of flying the ama: lift assist to unload the main hull, pitch control and steering; disposable; not the lateral plane (owner, 2026-12-05).
- Steering: all options provisioned; the electric autopilot stays, and a zero-power windvane is a full primary for the crossing, since battery and recharge cannot be relied on (owner, 2026-12-05 22:31Z) (4.4a).
- Ama board: a single daggerboard in the ama, in its own watertight trunk (owner, 2026-12-05 22:31Z) (4.4).
- Double bottom: a sealed double bottom under the cabin sole, continuing the low stowage tubes, for buoyancy, and the diagonal tension straps kept as well (owner, 2026-12-06; straps restored 23:46Z).
- Storm survival: raft mode, bare poles, lying to a series drogue; anchor and drogue share the same hard points at both ends (owner, 2026-12-05 22:36–22:39Z) (4.4b).
- Unsinkable: the boat floats flooded, upright or inverted, the end tubes are structure and buoyancy; the stowage tubes sealed, the sleeping tubes open for ventilation, all four with hatches (owner, 2026-12-06) (4.4b).
- Ama: the primary payload store; it must earn its keep as a load carrier. It carries the dense payload: anchors, batteries, stores, watermaker (owner, 2026-12-05).
- The ama stays in the water: flying it is not a performance goal (owner, 2026-12-05). As the primary load carrier, its dense stores give the base righting moment; an optional, smaller water-ballast tank is the adjustable part, making up for stores consumed (owner, 2026-12-05). (The owner notes that a passive ama, ballasted with water only, wastes its capacity.)
- Propulsion: two electric 3 kW ducted azimuth pods on the ama, joystick-controlled, for berthing and righting assistance; no outboard. Power from a 48 V LiFePO4 bank in the ama, also the house bank (owner, 2026-12-05).
- Watermaker: mandatory, so the water carried is reduced to about 80–100 L (owner, 2026-12-05).
- Weight: the spine, foam sandwich and rounder hulls are chosen in part to save weight against the plans' plywood, and the round hull gives more volume and is less sensitive to load (owner, 2026-12-05). The owner reports that Jzerro's owner is cutting weight after overloading led to damage; this boat keeps a hard empty-weight target.

## 6. Requirements

- The beams fold and deploy while afloat, both together, in calm water.
- The boat crosses the Atlantic, Cowes to Barbados, with two or three crew and their stores (owner, 2026-12-05); at most three, hot-bunking in two sleeping pods on watches (owner, 2026-12-06).
- The boat is kept deployed on a drying mooring at Bembridge, and dries out there deployed and locked; it can be beached. The bottoms are reinforced for it (the keel band) (owner, 2026-12-05).
- For trailering, the ama is detached ashore (owner, 2026-12-03).
- The boat takes the ground.
- Folded, with the mast up and sails down, the boat is stable on a mooring and under motor. (Needs a stability calculation: recorded, not yet testable.)
- The spine, beams, sockets and fold are built and strain-gauged as a test article, and proof-loaded to the design load, before the skins are built (4.5) (owner, 2026-12-05).
- Empty weight: a hard target, not to be exceeded; every sub-assembly is weighed as it is built and the running total kept against the target (owner, 2026-12-05). The target's value is open (Q41).
- The rig's loads are monitored: load cells or strain gauges on the shrouds and forestays, in the same system as the structural gauges (4.5) (owner, 2026-12-05).
- A watermaker is fitted; about 80–100 L of water is carried (owner, 2026-12-05).
- The spine, its ring bulkheads part of it, carries the bending and every concentrated load without the skin; the skin carries all the torsion (ruled, owner, 2026-12-05 20:35Z). What load the boat must carry with the skin punctured is open (Q50).
- The skins and their bond lines are checked for the strain they see from the spine's deflection: peel at the frame flanges, and the cassette and socket cut-outs (owner, 2026-12-05).
- On a board strike, the board fails before its cassette, and the cassette before the hull shell; a spare board can be fitted at sea. (Needs loads: recorded, not yet testable.)
- A lifting foil can be lost to debris without damage to the hull. (Needs loads: recorded, not yet testable.)
- The boat self-steers for the whole crossing with no electrical power: the windvane is a primary (owner, 2026-12-05). (Needs sea trials: recorded, not yet testable.)
- The boat survives a hurricane in raft mode, under bare poles on a drogue, with no power for 36 h or more (owner, 2026-12-05); the shared anchor and drogue hard points and the beams carry the drogue's load (4.4b). (Needs loads: recorded, not yet testable.)
- Flooded, with its crew, the boat floats upright or inverted, with margin, taking no credit for the ama (owner, 2026-12-06; margin provisional) (4.4b). The cells are pressure-tested.

## 7. Guidance

- **Spine first: the governing principle for the cad-engine design** (owner, 2026-12-05). The structure is designed from the spine outward. The spine, its ring bulkheads part of it, carries the bending and every concentrated load; the skin carries all the torsion (4.3, ruled 20:35Z). The spine is designed, built and jig-tested first, as the test article of 4.5, and everything else (sockets, cassettes, mast step, skins, pod) is placed and sized from it. A brief or drawn part that puts a concentrated load or bending into the skin, or does not trace that load path to the spine, is against this principle; torsion is traced to the skin through the ring bulkheads.

## 8. Load cases

Payload as the reference was about 430 kg (two people cruising, with stores). For the crossing (2026-12-05), provisional (provisional, from the hull concept of 2026-12-05): full load about 2,275 kg with three crew, of which about 825 kg payload, about 295 kg of it in the ama; the ama about 690 kg at rest. Not ruled; see Q31. Structural loads in the fold study and the hull concept are working figures, not stated load cases.

## 9. Reference design

The owner's baseline is Chesapeake Light Craft's Madness, a 31 ft Pacific proa "designed by John C. Harris at Chesapeake Light Craft, with lots of input from Russell Brown" (CLC's page; figures from it, converted), scaled to 36 ft and then to 39 ft (owner, 2026-12-05), with the lee pod and the lifting foils added (owner, 2026-12-03). Scaled by length, 36/31 or about 1.16; weights by its cube, about 1.57. The scaled figures below are arithmetic, not rulings. Russell Brown's Jzerro, also 36 ft (about 1,450 kg, 3,200 lb, figures being checked), is a second reference for size.

| | Madness | Madness at 36 ft | This boat |
| --- | --- | --- | --- |
| Length overall | 9.35 m | 10.85 m | about 11.9 m (39 ft; was 36 ft, and 8.0 m before that) |
| Overall beam, sailing | 6.10 m | 7.08 m | 24 ft (7.32 m) (owner, 2026-12-10); was 24 ft 7 in (about 7.5 m) (owner, 2026-12-06), the beam study's figure at 39 ft; before that `?`: full, about 7.0 m in the fold study (was 5.0 m plus the lee pod) |
| Hull centre to ama centre | 4.39 m | 5.10 m | about 5.3 m in the hull study |
| Main hull width at the waterline | 0.72 m | 0.84 m | from displacement |
| Main hull width including the lee pod | 2.51 m | 2.91 m | open; the pod's outer edge 1.425 m to leeward of the hull's centreline in the hull study |
| Ama | 6.83 m long, 0.55 m wide | 7.93 m long, 0.64 m wide | 8.67 × 0.69 × 0.80 m at 39 ft (below, provisional); was about 0.6 m (2 ft) wide (owner, 2026-12-03) |
| Main hull design displacement | about 900 kg | about 1,410 kg | open |
| Ama displacement at sailing lines | about 175 kg; up to 320 kg of water ballast | about 275 kg; up to 500 kg of ballast | open |
| Empty weight | about 635 kg | about 995 kg | open |
| Payload | about 430 kg | | about 825 kg for the crossing, three crew (provisional, from the hull concept of 2026-12-05; Q31) |
| Draft, boards up / down | 0.43 m / 1.08 m | 0.50 m / 1.25 m | open |
| Sail area, cruising / racing | 27 / 34 m² | 36 / 46 m² | open |
| Beams | bolted; demounted for the road | | slide between twin socket positions on fixed stubs on the water; the ama detached ashore for the road |

**At 39 ft** (re-run 2026-12-05 by the hull study, https://claude.ai/artifact/De4aXPurKZ5DbedM8s7Y6s, and the beam study, https://claude.ai/artifact/HR3UdVrzfvRgVAXFzzTFZ2; all provisional, not ruled; they supersede the 36 ft figures elsewhere in this document where they differ):

| | At 39 ft |
| --- | --- |
| Main hull | 11.34 m on the waterline, 0.92 m wide there, 0.54 m draft |
| Full load / empty | about 2,610 kg (three crew) / about 1,765 kg |
| Righting moment | about 43 kN·m |
| Ama | 8.67 × 0.69 × 0.80 m |
| Daggerboards | 0.74 m² each, at about ±3.25 m; a single ama board of 0.47 m² at ama midships, included (owner, 22:31Z) |
| Lifting foils | 0.47 m² each |
| Combined beam frames | at ±2.5 m |
| Overall beam, sailing | 24 ft (7.32 m); ruled (owner, 2026-12-10); the beam study's figure was 24 ft 7 in (about 7.5 m) |
| Beam root, at 10× | about 490 kN·m; hull socket about 610 kN·m |
| Fold, knee (v4) | withdrawn 2026-12-05 (owner) |
| Fold, sliding beam | a candidate, was the baseline (owner, 2026-12-05; open again 2026-12-10): 3.96 m beam, 1.28 m overlap each end, 13 ft folded; beam system about 380 kg; at 24 ft 7 in, not yet re-run at 24 ft and 12 ft (Q59) |
| Container | 2.14 m wide; a high-cube container is needed |

The folded target is 12 ft, 3.66 m (owner, 2026-12-10; was 13 ft, 3.96 m, 2026-12-05 22:25Z); the fold baseline was the sliding beam on fixed stubs (owner, 22:28Z); the beams and their fold are open again (owner, 2026-12-10; 4.1).

## 10. Open questions

By the rule for a valid brief, this brief is not yet valid: the frame of the whole is closed; the parts' envelopes are open.

1. Displacement, and from it the main hull's form below the waterline.
2. The envelope of each part: main hull depth; ama length and depth; beam section and length; daggerboard; mast.
3. The fold linkage: its type, where the ama sits when folded, and whether it is still afloat at that attitude. Answered 2026-12-05 (4.1): a one-piece beam slides between twin socket positions on fixed stubs; the ama stays afloat.
4. Where the folded linkage and the beams stow. Answered 2026-12-05: the beams stay in their seats, slid inboard.
5. What locks a beam when deployed. Answered 2026-12-05 (4.2): circular titanium sockets and plugs on cam studs.
6. Superseded (from v0.19; kept for the record). Whether the accommodation pod overhangs the hull, and on which side; it counts inside the 1.5 m.
7. The travel the cassettes need for the boards to clear the hull bottoms when aground.
8. Where carbon is used.
9. Superseded (from v0.19; kept for the record). Names for the two beams and the two board-units as instances, on a boat that has no fixed bow.
10. Superseded (from v0.19; kept for the record). Displacement. Payload is ruled at about 430 kg. The reference's empty weight scaled by length cubed is about 400 kg; the fold joints add to that by an amount not yet known. A provisional design displacement of about 880 kg (an estimate, not a ruling), of which about 740 kg on the main hull and 140 kg on the ama in the reference's proportion. That gives a main hull about 0.7 m wide at the waterline, as the reference's. As first drawn (cad-engine T8.4, T8.5) at provisional sizes in solid stainless, a fold joint is 16.45 kg and a beam socket 15.94 kg, so two joints and four sockets are about 97 kg: roughly twice the allowance in this estimate, and a quarter of the empty weight. The sizes and the material are to be reconsidered before displacement is ruled.
11. Sail area, set from the righting moment this beam gives and not copied from the reference.
12. Superseded 2026-12-03 (4.1). The beam attachment pads on hull and ama: their size and height, and whether enlarging them shortens the folding span.

13. Superseded (from v0.19; kept for the record). The split of the width budget: lee pod overhang, hull body at the deck, ama-side pod overhang.
14. Superseded 2026-12-03 (4.1). The ama's overlap under the pod and the heights that allow it. Proposed, above the water, for the owner to rule: ama deck 0.45 m; underside of the ama-side pod 0.60 m; hull-side socket 0.75 m; ama-side socket 0.55 m. On these the beam is about 3.5 m socket to socket.
15. Superseded 2026-12-03 (4.1, 4.2). Which of the three ways the beams move (4.1); what locks the joint when sailing; how the ama clamps to the pod.
16. Superseded (from v0.19; kept for the record). The lee pod's overhang and volume, set by the righting moment it must give; it lengthens the fold by its overhang. The working assumption (not yet a ruling): lee pod 0.8 m, hull body 0.9 m, ama-side pod 0.6 m, ama 0.55 m with 0.3 m under the pod; folding span 2.95 m.

17. Superseded 2026-12-03 (4.1). As first assembled (cad-engine T8.7), at the working-assumption figures and the drawn fittings: the sailing width comes to 4974, 26 short of 5000; folded it is 2550 with the ama's deck on both pads and 300 under the pod; the elbows are 226 apart; nothing clashes through the fold. Ruled 2026-11-17: each beam half is 13 longer.
18. Superseded 2026-12-03 (4.1). The sockets stand at 750 and 550 and the pins are vertical, so one half of each beam must step 200. Ruled 2026-11-17: one height (4.1).
19. Superseded 2026-12-03 (4.1). The ama-side pod is only 50 deep where the seats stand (underside 600, seat foot 650). To be thought through (owner, 2026-11-17); it sets the sockets' common height.
20. Superseded 2026-12-03 (4.1). The hinge pin stands off the beam's line, so the elbow goes over centre: the ama moves out about 6 mm before it comes in. Ruled 2026-11-17: kept; the beam has to be pushed past centre to fold.

21. The sailing width. Answered 2026-12-06 (owner): 24 ft 7 in, the beam study's overall beam (2, 9). The lee pod lies inside that width (owner, 2026-12-06). Revised 2026-12-10 (owner): 24 ft.
22. Superseded 2026-12-05 (the knee fold withdrawn). The crutches and the tongue.
23. The ama-side (seat) pod. Answered 2026-12-06 (owner): it is needed. Open: what it is, its size and what it carries.
24. Whether the diagonal stays are still needed, now that the beam is locked rigid at its joints.
25. The folded boat's stability under motor, and its windage at the berth.
26. The lifting foils: where, how large, and whether they are the board-units' boards. Answered 2026-12-05 (4.4): separate from the daggerboards; size and place provisional.
27. The hull and pod widths at the deck, which set the hull-side stub's reach.
28. The joints' sizes at 39 ft and 10× (J1 about 490 kN·m), and the loads drying out on uneven ground.
29. The fold's gear: the drive that moves both beams together along the guide channels, and how it is locked.
30. Whether Q10's provisional displacement (at 8.0 m) is replaced by Madness's scaled to 39 ft (was 36 ft; the 39 ft figures are in 9).
31. The payload and stores for an Atlantic crossing, and from them the design displacement. Provisional 2026-12-05 (8): about 2,275 kg full load, three crew.
32. Whether the hull socket, hull, ama and stub roots are also taken to 10×, or a strength hierarchy is set so that the weak link is chosen; and the weight that follows.
33. Crew: two or three.
34. The beam's fold. Answered 2026-12-05 (owner): fixed stubs with a sliding beam (4.1); the knee fold withdrawn.
35. The joints' compliance. Answered 2026-12-05 (owner): two-level elastomer flex, stage 1 in the socket and stage 2 in the mount, mostly at the ama end (4.2); stiffness and damping to be set by trials.
36. The weight: full load at about 2,275 kg is about a quarter over the hull's coastal displacement with the 10× beams; grow the hull, or revisit 10× (Q32).
37. The number and places of the ring bulkheads; the spine's section; the keel band's laminate; the panel scantlings to ISO 12215-5 category A. Proposed 2026-12-05 by the spine study (4.3): the frames and the section there; not ruled.
38. The foils' rake and trim gear; whether the trailing unit's flap is hand-set; the spare boards' and foils' stowage.
39. The test article's rig and loading: how the design load is applied, the gauge plan in detail, and the pass criteria. Proposed 2026-12-05 by the spine study: proof to working load, 8 load cases, about 165 gauge channels; not ruled.
40. The rig: the wing mast rotating both ways for the shunt; a jib at each end; the mast step and its rotation bearing on the spine; the mast's sealed buoyancy (the inversion drill assumes about 0.30 m³); sail area (Q11). The owner suggests (2026-12-06, to confirm): furling jibs and a slab-reefed main on the moderate wing mast.
41. The empty-weight target: its value, and the margin held against it through the build. Proposed for the owner to rule: not above the provisional empty weight with the 10× beams, about 1,390 kg (hull concept, 2026-12-05), and lower if Q32 or Q36 brings the beams down.
42. The rig's load sensing: which stays and fittings, and its alarms.
43. The lee foils' purpose. Answered 2026-12-05 (owner): they stay, as the performance answer in place of flying the ama: lift assist and pitch control (4.4). Their size stays provisional, pending the hull study.
44. The ama's water-ballast tank: whether fitted, and its size.
45. The spine: its section, caps, webs, foam density, inserts and build method (prepreg, or infusion or wet lay-up under vacuum bag); proposed 2026-12-05 by the spine study (4.3): pultruded caps, flat-infused webs, vacuum-bagged wrap, 60 °C post-cure, no prepreg; not ruled.
46. The spine's torsion basis. Answered 2026-12-05 (owner): 250 kN·m between the beam frames, 450 kN·m locally; superseded for the spine at 20:35Z: the skin carries all torsion (4.3). At 39 ft: 325 kN·m, scaled to the larger ama (ruled, owner, 22:31Z).
47. The skin's share of torsion. Answered 2026-12-05 (owner): the skin carries all torsion, as primary structure; its ±45° plies and the frame bonds are to be sized by the spine study.
48. The mast step: on the spine, or on a mast arm 1.16 m to windward. Moved to the rig study (2026-12-06).
49. The thrusters' sizes and pods by make; the batteries' capacity; the wet-mate connectors at J1 and J2; the windage of the boat at the berth and on the mooring.
50. The damaged-skin case: whether the spine alone carries full ultimate, or a get-home load, with the skin punctured. Proposed by the spine study: get-home, about 110 kN·m of torsion carried by the diagonal straps; not ruled.
51. The end tubes. Answered 2026-12-05 (owner): four, two in each end, one bunk and one stowage per end; 2026-12-06 (owner): stacked, the stowage tube low near the keel, the sleeping pod above; crew at most three, hot-bunking. Proposed by the spine study: the web stepped 130 mm to windward in those bays (4.3); the widths to be checked against the stretched lines. Sleeping pods 2 m long; stowage tubes whatever fits (owner, 2026-12-06).
52. The rescale to 39 ft. Re-run 2026-12-05 by the hull, beam and spine studies (9; 4.3), provisional. The folded target is 13 ft and the fold baseline the sliding beam (owner). Revised 2026-12-10 (owner): the folded target is 12 ft, the sailing width 24 ft; the beam study's fold figures not yet re-run (Q59).
53. Steering. Answered 2026-12-05 (owner): all options, the windvane a full primary (4.4a). Open: the vane's make or design, the tab linkage and its ratio, the pilot drives by make, the vane towers' fold, and whether the ama board's hoist is worth its weight.
54. Raft mode. Answered 2026-12-05 (owner): hurricane survival, bare poles, a drogue on shared anchor and drogue hard points at both ends (4.4b). Proposed by the storm-survival study, not ruled: the drogue's size and bridle, the four titanium padeyes at 25/75 kN, the beams' in-plane load and the sliding beam's axial lock.
55. Unsinkability. Answered 2026-12-06 (owner): an unsinkable raft, the end tubes buoyancy; stowage tubes sealed, sleeping tubes open, all with hatches (4.4b). Open: the margin required in normal use with the bunk tubes open (about 1.05× without core credit), whether the foam-filled under-floor voids become a requirement (proposed), the ama's flooded weight limit, and the sealed cells' ventilation and CO₂ gear.
56. The double bottom. Answered 2026-12-06 (owner): yes, the low stowage tubes run through the cabin as a sealed double bottom under the sole (4.3). At first it replaced the diagonal straps; at 23:46Z, after the spine study corrected its figures, the owner restored the straps alongside it.
57. The cabin roof. Answered 2026-12-06 (owner): option C+, one cabin spanning the lee pod and the hull's leeward deck strip (4.3). Open: the layout and hatches as proposed, and the berthing margin lost to the roof's windage (Q49).
58. The beam frames' station. ±2.5 m is an opening spacing (owner, 2026-12-06): it and the spine study's ±2.3 m (4.3) are both provisional, and the station is set when the stress is worked.
59. The fold at 24 ft and 12 ft (owner, 2026-12-10). The beam study's fold figures are for 24 ft 7 in folding to 13 ft (4.1; 3; 9): the beam's and the ama stub's length, the socket spacings at hull and ama, the overlap and the beam system's weight are to be re-run. Until then they stand as recorded and do not meet the folded limit. Also to settle, with the seat pod (Q23): how far the ama tucks under the pod, and the height of the pod's underside over the ama's deck and its stub.
60. The beams and their fold, open again (owner, 2026-12-10; 4.1). Not known: how a beam moves between its retracted and extended socket locations safely on the water. Thought: camlock-style sockets; two locations at each end, at the hulls' edges and at the ends of stub beams on the ama and the main hull. The sliding beam is a candidate (Q59).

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
| v0.20 | 2026-12-03 | Atlantic-crossing capable, hence 36 ft at full beam; Madness scaled to 36 ft as the baseline, with the pod and foils; ama about 0.6 m wide; a Brown-style lee pod; twin leeward lifting foils; lives deployed on a drying mooring; folds afloat to motor into a 12 ft marina berth, the ama detached ashore for trailering; sailing width full, open; each beam a fixed hull stub, a 12 ft mid-beam with a knee whose halves park on crutches at 30° or more, and an ama stub, folding to about 10 ft 11 in; rectangular titanium dual-contact camlocks at J1, K and J2, PEEK-lined cones, at 10× design load; elbow fold, turning sockets, polyurethane liners, the ama clamp and the 2.55 m width withdrawn (owner) |
| v0.21 | 2026-12-05 | Mission Cowes to Barbados, two or three crew; built from Madness's plans stretched to 36 ft, foam sandwich in female half-moulds, pod and beams as sub-assemblies; round underwater sections, no flat keel; a central spine taking all rig, board, foil and beam loads, the skin bonded to ring bulkheads, panels to ISO 12215-5 category A, a keel band; separate daggerboards as the lateral plane and fuses, swappable at sea; lifting foils disposable, lift and steer, submerged L/T with a wand; the ama carries dense payload; drying mooring at Bembridge; crossing weights provisional; v5 sliding beam and two-stage sockets recorded as open; this V&S as the cad-engine DSL project; the structural core built first as a strain-gauged test article, with a test plan in outline; a single carbon wing mast with a bermudan main and jibs, twin masts rejected; watermaker mandatory, about 80–100 L water carried; rig load sensing; the ama the primary payload store; a hard empty-weight target, every sub-assembly weighed; the ama stays in the water, not flown, its stores the base righting moment and an optional smaller water-ballast tank the adjustable part; the foils as the performance answer instead, lift assist and pitch control; the round, longer hull's reason recorded: a wide payload window at a dearer build; the spine with braced ring frames sized to carry all loads alone, the skin a bonus margin for damage tolerance, its strain and bond lines checked; spine first as the governing principle for the cad-engine design, the spine's construction provisional; the spine study's sizing recorded as provisional, with its two findings (skin share of torsion, mast arm) open; two 3 kW electric azimuth thrusters on the ama for berthing and righting, 48 V bank and controllers in the ama, no outboard; the spine's torsion basis ruled at 250 kN·m between the beam frames, 450 locally, then superseded: the ring bulkheads are part of the spine, the spine carries bending and concentrated loads, the skin carries all torsion; diagonal bracing between the frames; the spine study's revised sizing (I-section girder, straps) recorded as provisional; a central main cabin, the hull's ends not habitable except four tubes, two each end (a bunk and a stowage tube), normal crew two; the thrusters joystick-controlled; the end tubes made structure: closed trapezoidal cells adding torsional stiffness through the ring bulkheads, four watertight compartments per end; the daggerboards moved to about ±3.0 m, outside the main cabin, their cassettes in the end cells; length 39 ft (was 36 ft), the spine, hull, ama, boards, foils, beam and fold re-run at 39 ft, provisional; folded width 13 ft (3.96 m), was 12 ft; torsion basis 325 kN·m at 39 ft; the fold baseline fixed stubs with a sliding beam, circular titanium sockets with two-level elastomer flex; the knee fold withdrawn (owner); steering: all options, electric pilot kept, a zero-power windvane a full primary for the crossing, pilot drives and trim tabs on the foil struts, vane heads on folding towers at the hull ends, about 55 kg, provisional; a single ama board included, in its own watertight trunk (owner); raft mode as hurricane survival: bare poles, no power, a series drogue from the downwind hull end; anchor and drogue sharing hard points at both ends (owner); the drogue, padeyes and beam loads provisional |
| v0.22 | 2026-12-06 | The boat unsinkable: a raft under a drogue, the end tubes structure and buoyancy, the stowage tubes sealed, the sleeping tubes open for ventilation, all four with hatches (owner); flooded buoyancy, the optional foam-filled voids and the sealed cells' ventilation, CO₂ alarm, hatches and pumps provisional; the end tubes stacked, sealed stowage low near the keel with the sleeping pod above; crew at most three, hot-bunking on watches (owner); the stacked cells re-run, and a sealed double bottom through the cabin, for buoyancy, with the diagonal straps restored after the study's figures were corrected (owner), its figures provisional; furling jibs and a slab-reefed main suggested (owner, to confirm); the reason for 39 ft recorded: ends wide enough for the sleeping pods and stowage tubes fore and aft (owner); remaining 36 ft references brought to 39 ft or marked as history; sleeping pods 2 m long, the stowage tubes whatever fits (owner); the cabin roof option C+ (owner): one cabin spanning the lee pod and the hull's leeward deck strip, the pod primary torsion structure, caps on the centreline; its layout, hatches and +120 kg provisional; the V&S brought into agreement with itself before the brief is moved (owner, 2026-12-06): the sailing width ruled at 24 ft 7 in; the seat pod needed and not yet defined, with its row; the ama, daggerboard and foil figures of sections 2 and 3 brought to the 39 ft figures of 9; the ama board given its row; the mast step shown as open; the reference to the withdrawn width budget removed; questions 6, 9, 10, 13 and 16 marked superseded; the ±2.3 m and ±2.5 m frame stations recorded as a question; the 24 ft 7 in takes in the lee pod; the beam frames' ±2.5 m an opening spacing, to be set when the stress is worked (owner, 2026-12-06) |
| v0.23 | 2026-12-10 | Sailing width 24 ft (7.32 m), was 24 ft 7 in; folded width at most 12 ft (3.66 m), was 13 ft (owner); sections 2, 4, 4.1 and 9 and questions 21 and 52 brought to them; the beam study's fold figures (3.96 m beam and stub, 0.86 m and 2.68 m socket spacings, 1.28 m overlap, about 380 kg) left as recorded and marked not yet re-run, question 59; the single mast stayed as Jzerro's is (owner); the ama surface-piercing and wave-piercing, its deck lower than the main hull's, tucking in and under the hull's pod or pods a little when folded (owner); the owner's observation of Jzerro's beam connections recorded; the beams and their fold open again, the sliding beam a candidate and no longer the baseline: known, the width halves and the bending is carried over an overlap in a socket, not through a hinge pin; thought, camlock-style sockets at two locations each end; not known, the move between them on the water, question 60 (owner) |
