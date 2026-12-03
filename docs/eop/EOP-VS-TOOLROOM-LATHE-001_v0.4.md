# Fabricated Precision Toolroom Lathe
## Vision & Scope — Version 0.4

**Document status:** Concept architecture baseline; a living document, revised as the design is explored  
**Revision date:** 3 December 2026  
**Revision purpose:** Record the first ruled figures from the conceptual brief (`briefs/toolroom-lathe.cad`): the machine envelope, the bed length and the saddle-to-table stack  
**Supersedes:** Version 0.3 concept architecture baseline

---

## 1. Vision

The project will create a compact, fabricated precision screw-cutting toolroom lathe whose capability comes from a small number of rigid, repeatable interfaces rather than from a collection of loosely mounted accessories.

Its defining capability extension is the ability to mount two complementary powered tools directly on the main saddle structure:

- an upsized Quick-Step Mill (QSM) spindle for milling, drilling, slotting, gear cutting, thread milling and related live-tool operations; and
- a purpose-designed modular grinder system, informed by the Hemingway toolpost-grinder concept, for accurate external, internal, form and tool grinding.

These are the principal additions to the screw-cutting lathe. Together they transform it from a predominantly single-process turning machine into a multi-machining toolroom platform, while retaining the accuracy, accessibility and operating character of a lathe.

The machine is intended to combine:

- the stiffness and direct load paths of a purpose-built toolroom lathe;
- the flexibility of interchangeable turning, milling, grinding and specialist tooling;
- rapid, repeatable tool presentation without routine re-indicating;
- electronically controlled motion where it adds capability, while retaining straightforward manual use; and
- a construction approach suited to a carefully fabricated, stress-relieved and finish-machined structure.

The governing design principle is:

> Standardise the machine interfaces; specialise the tooling cartridges.

The governing mechanical objective for powered tooling is:

> Make the selected spindle a rock-solid structural continuation of the locked Huron articulation, then package the motor and transmission around that load path rather than allowing them to create a cantilever above it.

The result should behave as one coherent machine system, not as a conventional lathe carrying improvised milling and grinding attachments.

## 2. Product intent

The lathe is aimed at high-quality prototype, model-engineering and small-batch toolroom work. Its foundation is an accurate screw-cutting lathe, not a miniature machining centre. The QSM and grinder extend that foundation so milling and grinding become normal machine capabilities rather than occasional attachment-based operations.

The intended workflow is to complete more of a component in one workholding and on one machine. Turning establishes the primary geometry; the QSM adds rotating-cutter operations; and the grinder adds abrasive finishing and specialised grinding. Their repeatable drop-in mounting makes the change of process quick enough to preserve the advantage of the original setup.

The machine will prioritise:

1. rigidity and geometric repeatability;
2. short, explicit structural load paths;
3. rapid interchange of pre-set tooling;
4. clean datum management;
5. serviceable, buildable mechanisms; and
6. future expansion through standard interfaces.

Universal fixturing convenience is secondary to these priorities. In particular, the primary powered-tool mounting surface is a solid, flush ground table with a blind threaded clamp matrix, not a general-purpose T-slotted milling table.

## 3. Core machine architecture

### 3.1 Fabricated bed and headstock direction

The structural baseline is:

- approximately 200 mm fabricated box-section bed;
- approximately 150 mm spindle centre height;
- fabricated and finish-machined headstock structure;
- approximately 60 mm plain-bearing spindle direction;
- approximately 35 mm spindle through-bore target; and
- D1-3 Camlock spindle nose direction for repeatable workholding.

These dimensions remain design targets until verified by stress, deflection, bearing, drive and envelope calculations.

### 3.2 Main saddle and rotary cross-slide

The main saddle is the primary cutting carriage and provides the Z1 axis. It carries a large, stiff rotary or quartering cross-slide that supports:

- conventional Radford-style drop-in turning-tool holders;
- the QSM powered milling cartridge;
- the large-wheel and small-tool grinder spindle cassettes; and
- future passive or powered auxiliary cartridges.

The rotary cross-slide is the principal live-tool platform. Its broad bearing and mounting surfaces are intended to carry side load and overturning moment directly into the saddle and bed without a tall compound-slide and toolpost stack.

The QSM and grinder are not secondary conveniences within this architecture. They are the main capability additions beyond screw cutting and conventional turning. Mounting both through the same stiff, repeatable cross-slide interface is what gives the machine a genuine multi-machining role.

### 3.3 Independent rear tooling carriage

A second carriage provides an independent Z2 axis and replaces the limitations of a conventional quill-only tailstock. Its purpose is not primarily to duplicate the QSM. It is a rigid, independently positioned tool-presentation system for:

- centres and conventional axial support;
- drilling, reaming and tapping;
- Coventry-style die heads;
- roller boxes;
- prepared threading and forming tools;
- measuring or probing tools; and
- other specialist cassettes.

The rear tooling carriage should support quick, repeatable tooling changes through a vertical cassette or Radford-derived interface. A rotating turret may be added only if its workflow benefit justifies the additional indexing, clamping, mass and accuracy requirements.

### 3.4 Machine envelope and ruled figures

The following figures were ruled on 3 December 2026 while the first conceptual brief was explored. Like the targets of 3.1, they stand until the design's exploration changes them; a change is ruled and recorded in section 13.

- **Machine envelope:** the whole machine, in every working configuration, shall fit within 1,200 mm along the bed, 1,000 mm across it and 1,000 mm high.
- **Bed length:** 1,200 mm.
- **Saddle-to-table stack:** main saddle 40 mm, cross-slide 30 mm and flush table 30 mm deep, so the table's ground mounting face stands 100 mm above the bed's top and 50 mm below the spindle axis at the 150 mm centre height.

## 4. Interface-led machine system

The machine architecture is organised around three repeatable interface families:

| Function | Standard interface | Purpose |
|---|---|---|
| Workholding | D1-3 Camlock spindle nose | Repeatable chuck, faceplate and fixture location |
| Turning tools | Radford-style drop-in holder | Fast, repeatable presentation of conventional cutting tools |
| Powered and auxiliary tools | Common modular drop-in holder | Repeatable mounting of QSM, grinder and future cartridges |

Together these interfaces form the machine's tooling system. Each one separates a stable machine datum from specialised tooling.

## 5. Common modular drop-in holder standard

### 5.1 Decision

The QSM milling system and grinder spindle cassettes will use the same machine-side drop-in holder and powered-carrier standard.

The common standard comprises:

- a common datum footprint;
- a common precision-dowel location scheme;
- a broad, flush ground mounting face;
- a common blind threaded clamp matrix;
- a controlled tool-centre-height datum; and
- a defined orientation convention.

The standard applies to the underside and machine-facing geometry of the holder. It does **not** require every toolhead to use the same spindle housing, bearing system, clamp bore or internal cartridge geometry.

### 5.2 Datum hierarchy

The interface will use an explicit datum hierarchy:

1. **Primary datum — ground mounting face.** Establishes seating, height and angular stability while providing the largest practical metal-to-metal contact area.
2. **Secondary datum — precision locating dowels.** Establishes repeatable planar position and orientation. The detail design should avoid an over-constrained fit and allow practical removal, cleaning and thermal behaviour.
3. **Tertiary restraint — clamp bolts.** Pulls the holder firmly onto the primary datum and supplies frictional resistance to cutting torque and lateral load.
4. **Optional safety feature — key or reaction pin.** May provide overload or anti-rotation insurance, but is not the primary precision-locating feature.

The datum stack is:

```text
tool spindle or working axis
            ↓
tool-specific cartridge geometry
            ↓
common drop-in holder
            ↓
precision dowels + ground seating face
            ↓
flush rotary cross-slide table
```

### 5.3 Common footprint

All compliant holders will share the same nominal external footprint, bottom contact geometry, dowel relationship, bolt relationship and reference orientation.

An 80 mm × 90 mm block, Ø10 mm dowels and M10 clamps are current packaging examples, not frozen requirements. Final sizes will be established by:

- cutter and wheel force estimates;
- overturning-moment calculations;
- available cross-slide envelope;
- required centre height;
- edge distance and thread engagement;
- removal and swarf-clearance needs; and
- measured repeatability from prototype coupons.

### 5.4 Flush ground mounting face

The rotary cross-slide will provide a solid, uninterrupted ground mounting face beneath the holder footprint. T-slots are deliberately excluded from this primary interface.

This approach provides:

- maximum practical contact area;
- a short and unambiguous datum stack;
- improved resistance to rocking and local surface deformation;
- better transmission of vibration into the main machine mass;
- easier cleaning and inspection of the seating surface; and
- a stable basis for pre-set tooling offsets.

Swarf-relief details may be added at non-datum edges, but must not compromise the primary seating lands.

### 5.5 Precision dowel location

Hardened, replaceable locating elements will establish repeatable holder position. The final arrangement may use one round dowel and one relieved or diamond dowel, or another kinematically appropriate scheme, to prevent binding and over-constraint.

The locating features shall:

- be protected from direct cutting and grinding debris;
- be cleanable without dismantling the cross-slide;
- resist damage during repeated changes;
- be replaceable or repairable; and
- locate the holder independently of bolt-clearance variation.

### 5.6 Blind threaded clamp matrix

The table will use blind threaded holes arranged as a standard clamp matrix. Blind holes preserve the integrity of the cross-slide body and prevent routine contamination through the table.

The clamp system shall:

- pull each holder directly onto the ground primary datum;
- use a repeatable tightening specification;
- provide adequate thread engagement and edge distance;
- keep bolt heads clear of the tool and work envelopes;
- tolerate repeated tool changes without damage to the table; and
- permit repair inserts if long-term service requires them.

Claims for clamp force will be based on the selected fastener, lubrication condition, tightening method, thread engagement and proof-load margin. No specific preload is frozen at this stage.

### 5.7 Repeatability and offsets

The common interface is intended to let a removed and replaced cartridge return closely enough to its established datum that stored DRO or control offsets remain useful.

Repeatability will be specified only after representative prototypes have been tested. “Zero setup” and sub-micron return are not baseline promises. The design objective is reliable toolroom repeatability with a defined verification procedure and a practical requalification threshold.

### 5.8 Huron-derived articulated Radford holder

The ability to articulate the powered-tool axis is included in the concept architecture. It has been judged to earn its additional mass, stack height and clamping complexity because it lets the QSM and grinder approach retained work from otherwise unavailable directions without breaking the primary lathe setup. It will be implemented as a custom Radford-style dowel-located tool holder rather than as a conventional geared Huron milling head.

The preferred assembly hierarchy is:

```text
rotary cross-slide
        ↓
common Radford-style dowel and clamp interface
        ↓
custom Huron-derived articulated holder
        ↓
common powered drive carrier
        ↓
process-specific transmission and spindle cassette
```

Only one Huron-derived articulated holder is required. It is a shared machine accessory, located on the rotary cross-slide through the standard Radford-style dowel interface. A common powered drive carrier is mounted after the articulation and contains the shared motor, encoder, electrical connection and drive-control functions. The QSM and grinder functions are created by alternative transmission-and-spindle cassettes fitted to this powered carrier; none duplicates the swivel mechanism or main motor.

The QSM and grinder transmission/spindle cassettes shall “look the same” to the common powered carrier but need not look the same as complete tools. Their common external definition comprises:

- the same cartridge datum face;
- the same pilot, dowel or locating-register geometry;
- the same fastening and positive-retention pattern;
- the same defined tool coordinate system and nominal cutting-point geometry relative to the holder datums;
- the same reference orientation and angular zero convention;
- compatible clearance and guarding zones; and
- defined limits for mass, centre of gravity, cutting torque and overturning moment.

Their housings beyond this common interface may differ. The QSM requires space for its multi-ratio transmission, ER25 spindle and higher cutting-torque reaction. The grinder requires a slender, balanced, sealed and grit-resistant spindle package. Neither tool should be made unnecessarily large, heavy or thermally compromised merely to imitate the other's outer form.

The QSM and grinder shall share a common nominal tool-centre point (TCP), tool-vector convention and gauge reference relative to the articulated holder. The QSM cutter tip, when set to the standard gauge length, and the grinder's active wheel-contact point, at its defined nominal dressed radius, shall resolve to the same TCP geometry.

The two physical spindle centre-lines do not have to coincide. A QSM cutter normally works on its spindle axis, whereas a grinding wheel normally works at a peripheral contact point offset from its spindle axis by the effective wheel radius. Each cartridge shall therefore own the transformation from its internal spindle geometry to the common external TCP.

Where practical, the common TCP should lie at, or close to, the intersection of the articulation axes. This minimises cutting-point translation as the holder is angled, reduces overturning moment and makes stored angular transformations more useful. If packaging prevents exact coincidence, the fixed displacement between the swivel-axis intersection and TCP shall be defined as part of the holder standard.

Actual QSM tool length, cutter radius, grinder wheel diameter and wheel wear remain tool-specific variables. They shall be established by presetting, touch-off or measurement and stored as tool offsets. A bench presetting fixture or master gauge should reproduce the cartridge datums and common TCP so either cartridge can be prepared away from the machine.

The articulated holder itself provides orientation only. It does not transmit rotary power through bevel gears or universal joints. The common motor and all process-specific transmission elements remain together on the output side of the locked articulation, avoiding a traditional driven Huron joint's backlash, heat and compliance. This removal of the drive from the swivel joints is what makes the inclusion credible: the articulation complexity is limited to precision orientation, positive location and high-force static clamping.

The holder shall use:

- broad, large-diameter ground swivel faces;
- short axial spacing between swivel faces and the cartridge nose;
- positive clamping independent of the angular-setting mechanism;
- physical precision datums at the principal working positions;
- graduated or encoded setting for arbitrary intermediate angles;
- positive retention in every permitted orientation; and
- a structure proportioned for the QSM's maximum specified torque and overturning moment.

The joint is an adjustment mechanism when released and a static structural joint when cutting. Worms, screws or indexing mechanisms establish angle but shall not be relied upon to resist the cutting load after clamping.

The Huron-derived articulation is a committed capability; the number of swivel joints is not yet frozen. The 360-degree rotary cross-slide already provides one horizontal orientation degree of freedom. The first design study shall therefore compare:

1. a single large-diameter tilt joint used with cross-slide rotation; and
2. a fully independent two-plane Huron-style carrier.

The single-tilt arrangement is preferred if it provides the required tool-axis directions, because it reduces stack height, mass and the number of clamped interfaces. A second swivel is justified only where independent control of tool-axis azimuth and linear-feed direction provides a clear machining benefit.

For maximum-torque QSM work, the articulated holder should seat against positive cardinal-position datums, particularly at the normal radial and axial orientations. A simple fixed Radford base accepting the same cartridges may also be provided for the heaviest work; this creates a direct-mount mode without changing the cartridge standard.

### 5.9 Spindle-to-articulation structural integration

The final powered spindle is not a conventional toolpost attachment standing on top of the Huron carrier. When installed, it shall behave as a structural member locked directly into the Huron output body.

The preferred structural sequence is:

```text
locked Huron output body
          ↓
large-diameter ground receiver face and concentric register
          ↓
deeply supported spindle cassette body
          ↓
front spindle-bearing group
          ↓
short spindle nose
          ↓
cutter or grinding-wheel contact point
```

The spindle receiver shall use a broad ground face, a large concentric pilot or taper, positive angular orientation and high-force axial retention. The spindle cassette should enter or embrace the receiver over useful axial length so cutting moment is not reacted through a thin faceplate or a narrow cylindrical clamp alone.

The receiver interface shall:

- carry QSM cutting torque and overturning moment without microslip;
- locate the spindle axis repeatably relative to the Huron axes and common TCP;
- place the wheel or cutter as close as practical to the front bearing group;
- support cassette exchange without degrading the structural register;
- protect all locating faces from chips and grinding grit; and
- permit direct measurement of seating, runout and angular return.

#### 5.9.1 Drive-torque injection

Rotary power shall be introduced into the spindle at the rear, close to its drive-side bearing support. The drive reaction shall close locally through the spindle cassette and powered carrier.

```text
common motor
     ↓
QSM gearbox or grinder belt set
     ↓
rear spindle drive immediately beside rear bearing
     ↓
spindle shaft and tool

torque reaction returns through:
spindle housing → powered carrier → locked Huron faces
```

No working torque passes through the Huron indexing worm, angular-setting screw, bevel gears or an articulated drive shaft. The swivel faces are released only for orientation and are rigidly face-clamped before the motor can be used.

For the QSM Mk2, the multi-ratio gearbox and its spindle shall form one positively reacted assembly on the common powered carrier. For grinding, the selected belt and spindle cassette shall form the corresponding local drive loop without transmitting through the QSM gears.

#### 5.9.2 Mass and packaging

The final spindle should occupy the low, working side of the assembly. The common motor and, when fitted, the QSM gearbox should be placed above and inward from the spindle, on the proximal side nearest the Huron body and saddle.

The packaging objective is:

```text
        motor and gearbox mass
          [above + inward]
                 ↓
       ┌── Huron swivel axes ──┐
       │   powered carrier     │
       └──────────┬────────────┘
                  │
             low spindle
                  ↓
          short tool projection
```

This arrangement shall:

- keep the combined centre of gravity close to the swivel-axis intersection;
- avoid hanging the motor or gearbox beyond the spindle nose;
- reduce static overturning load on the Huron clamps;
- leave the cutter, wheel and work envelope unobstructed;
- keep belt or gear reactions within the common carrier;
- allow the QSM gearbox mass to sit on the structurally supported side of the spindle; and
- make the QSM Mk2, as the heaviest configuration, the packaging and clamp-load design case.

Exact “above”, “inward” and spindle-low positions depend on the selected tool orientation. The CAD requirement is that articulation shall not place the motor and gearbox centre of gravity unnecessarily outside the support polygon in any principal working position.

#### 5.9.3 Structural verification target

The powered-head design shall be analysed and tested as a complete assembly, including spindle bearings, cassette receiver, powered carrier, locked swivel faces and Radford base. Verification shall include:

- static tool-point deflection under the QSM proof load;
- angular displacement and microslip at each clamped interface;
- torque-reaction capacity at the QSM peak value;
- modal or impact testing with the QSM gearbox and motor fitted;
- thermal shift from the common motor, gearbox and spindle bearings;
- grinder vibration with both spindle cassettes; and
- remove/refit return of spindle axis and TCP.

#### 5.9.4 Kinematic ownership of the drive

The spindle drive is indirect: the common motor is offset from the working spindle and transmits power through the selected QSM gearbox or grinder belt set. However, no rotary drive crosses an articulating joint.

The common motor, selected transmission, final spindle cassette, pulley or gear centres, belt-tension mechanism and guard all belong to the terminal moving member on the output side of the final Huron articulation.

```text
machine-side Huron body
          ↓
final swivel face and clamp
          ↓
TERMINAL POWERED CRADLE — rotates as one rigid assembly
    ┌──────────────────────────────────────────┐
    │  motor → gearbox/belt → final spindle   │
    │            fixed centre geometry         │
    └──────────────────────────────────────────┘
                         ↓
                      tool TCP
```

When either Huron axis is released and repositioned, the entire terminal powered cradle follows it. The relationship between motor shaft, transmission and spindle axis therefore remains fixed at every articulation angle. After the swivel faces are clamped, the drive alignment is identical to its alignment before articulation.

The rejected alternative is to leave the motor on the fixed or intermediate Huron body and attempt to transmit rotation across the final moving joint. That arrangement would require bevel gears, a universal shaft, flexible coupling or a self-adjusting belt path, reintroducing the driven-Huron complexity that the concept is intended to avoid.

Only flexible services cross the articulation:

- motor power and encoder cable;
- temperature and vibration-sensor wiring;
- clean-air purge or oil-air line if required; and
- coolant or extraction services where fitted.

These services shall use controlled loops and strain relief suitable for the permitted angular travel. Continuous rotation is not required.

The swappable spindle cassette register shall locate both the spindle axis and its pulley or gear plane. Belt tension shall be adjusted entirely within the terminal powered cradle, so changing Huron angle cannot change belt alignment or tension.

The default indirect-drive belt is a fine-pitch Poly-V or equivalent multi-rib belt. It is preferred for the common 1.5 kW motor drive, the QSM Mk2 input/final-drive study and the large-wheel grinder because it combines compact pulleys, useful power capacity, self-tracking and smoother transmission than a toothed belt.

Poly-V is not mandated for the 60,000 rpm small-tool spindle. That cassette shall compare a fine-pitch Poly-V drive with a thin endless flat spindle belt. The flat belt is preferred if testing shows lower rib-pass excitation, bending heat or bearing side load at maximum speed.

## 6. Common powered-carrier and spindle-cassette philosophy

The common holder and powered carrier form the machine-side system. The final transmission and spindle cassette is application-specific.

```text
RADFORD MACHINE INTERFACE
          ↓
HURON-DERIVED ARTICULATED HOLDER
          ↓
COMMON POWERED CARRIER
1.5 kW motor + encoder + drive control + utilities
          │
          ├── QSM Mk2 multi-ratio gearbox + ER25 milling spindle
          ├── approximately 1:1 drive + 100 mm-wheel grinding spindle
          ├── approximately 3:1 step-up + 10 mm-class grinding spindle
          └── future powered spindle cassettes
```

The common powered carrier is sized by the QSM duty and uses an approximately 1.5 kW continuous-duty reversible closed-loop motor. The provisional motor direction is a high-speed inverter or servo spindle motor with an encoder, forced cooling, a base region suited to approximately 6,000 rpm operation and an upper capability in the approximately 18,000–20,000 rpm class. Final values shall be selected from the combined QSM and grinder transmission study. Grinder cassettes use the same motor at lower commanded torque and with cassette-specific speed, acceleration and power limits.

The gearbox is not part of every power path. The QSM cassette contains or engages the multi-ratio reduction required for milling torque. The grinder cassettes take a smooth direct or step-up belt drive from the common motor and do not transmit grinding power through the QSM gear train. The common element is the controlled drive input, not compulsory use of a common transmission.

This separation allows the datum, articulation, motor and control system to remain stable while each transmission and spindle is optimised for its own speed, torque, sealing, thermal and service requirements.

The initial cartridge family is deliberately centred on the QSM and grinder because they supply the two most important complementary processes absent from a conventional screw-cutting lathe:

| Machine mode | Primary process contribution |
|---|---|
| Conventional lathe | Turning, facing, boring and screw cutting |
| QSM gearbox/spindle cassette | Milling and other geometrically controlled rotating-cutter work |
| Large-wheel grinder cassette | External and face grinding with wheels up to approximately 100 mm |
| Small-tool grinder cassette | Internal, mounted-point and approximately 10 mm-class grinding |

Other cartridges are future extensions. They do not dilute the priority of making the QSM and grinder fully integrated, routinely usable machine functions.

### 6.1 QSM Mk2 gearbox and milling-spindle cassette

The upsized QSM Mk2 cassette converts the common powered carrier into a general-purpose milling tool for operations that a static saddle tool cannot perform efficiently, including:

- keyways and slots;
- drilling and tapping;
- gear cutting;
- thread milling;
- slitting and small saw work;
- light face and end milling; and
- other indexed or spindle-synchronised operations.

Its cassette contains the eight- or nine-ratio gearbox and carries the ER25 milling spindle. The gearbox is a required part of the QSM Mk2 configuration because it converts the common high-speed motor's output into the low-speed torque and broad milling range that define the QSM duty. It uses a substantial precision housing and positive torque reaction suited to intermittent cutting loads and reversals. These tool-specific details sit beyond the common powered carrier and do not redefine the machine-side standard.

#### 6.1.1 Provisional uprated-QSM performance specification

The uprated QSM shall differ from a small high-speed live-tool spindle primarily through its low-speed torque. Its purpose is to keep a materially larger cutter or drill cutting steadily instead of allowing spindle speed to collapse as the load rises.

The provisional performance target is:

| Characteristic | Target |
|---|---:|
| Common drive motor continuous rating | Approximately 1.5 kW |
| Common drive motor short-duration rating | Approximately 2.0–2.2 kW, subject to thermal limits |
| Continuous power available at spindle | At least 1.2 kW through the principal working band |
| Overall working range | Approximately 100–8,000 rpm |
| Mechanical ratios | Eight or nine selectable ratios; nine preferred |
| Indicative nominal spindle speeds | 100, 160, 250, 400, 630, 1,000, 1,600, 2,500 and 4,000 rpm at the defined motor reference speed |
| Continuous low-speed spindle torque | At least 12 N·m over the principal drilling and heavy-cutting band |
| Short-duration low-speed spindle torque | At least 18 N·m, with drive and tool protection |
| Torque in the upper mechanical range below motor base speed | Approximately 4 N·m continuous |
| Torque at 8,000 rpm | At least 1.4–1.5 N·m continuous |
| Tool interface direction | ER25, providing useful capacity up to a 16 mm nominal shank |
| Rotation | Reversible, with closed-loop speed regulation |
| Normal maximum speed | 8,000 rpm continuous working target |
| Design-speed margin | Rotating assembly, bearings and guarding validated above normal maximum; 10,000 rpm is a design margin, not an initial duty claim |

These are spindle-output requirements after belt and bearing losses, not motor nameplate figures.

#### 6.1.2 Drive architecture

A mechanically selectable eight- or nine-ratio transmission is preferred to a two-range or single-ratio high-speed drive. Nine ratios are the current design preference. They allow the motor to remain within a strong, efficient and well-cooled speed band while the spindle covers slow drilling, general milling and small-tool thread milling.

Payne's choice of a comparatively costly multi-speed gearbox was functionally important rather than incidental. It allowed the original QSM to retain useful cutter torque over a very wide speed range, which is what made the unit a compact general milling spindle rather than merely a high-speed attachment. Modern closed-loop motor control can fill the gaps between ratios and regulate speed under load, but it does not repeal the underlying requirement: mechanical reduction is still needed if the uprated QSM is to drill and drive larger cutters without bogging down. The proposed eight- or nine-ratio transmission is therefore an electronically enhanced continuation of Payne's solution, not a rejection of it.

The modern design will retain Payne's multi-ratio principle. Electronic control will provide trimming and overlap around each selected mechanical ratio, smooth acceleration, speed regulation and the extension from the upper nominal mechanical speed to the 8,000 rpm working maximum. It will not be expected to provide the entire 80:1 spindle range electrically.

An indicative nine-speed geometric progression is:

```text
100 – 160 – 250 – 400 – 630 – 1,000 – 1,600 – 2,500 – 4,000 rpm
```

These are nominal gearbox speeds at a defined reference motor speed, not mandatory exact values. They give an approximately 1.6:1 step between adjacent ratios. A controlled motor-speed window can provide overlapping coverage between steps, while operation above the motor base speed can extend the upper mechanical ratio to 8,000 rpm in the constant-power region.

The gearbox should preferably use positive dog engagement or another unambiguous, torque-capable selector system. Ratio selection need not occur under power. The final arrangement may use a compact 3 × 3 selection scheme, compound gearing or another layout that provides the required ratios without excessive cartridge height, backlash, noise or rotating inertia.

The intended characteristic is:

- mechanical torque multiplication at low spindle speed, with output limited to protect the spindle, collet, cutter and holder interface;
- approximately constant spindle power above the motor base speed;
- closed-loop compensation for cutting-load changes;
- deliberate current, torque and acceleration limits to protect small cutters; and
- a positive spindle lock or other safe provision for collet tightening.

The electronic speed range must not be used as a substitute for mechanical selection. A nominally powerful electronically controlled spindle can still bog down or overheat during drilling if the selected mechanical ratio leaves the motor operating too slowly.

#### 6.1.3 Design-centre tooling

The initial duty envelope is:

- 4–10 mm carbide thread mills;
- 3–12 mm general end mills;
- light use of 12–16 mm end mills or cutters where engagement is appropriate;
- HSS and carbide drilling through the normal ER25 capacity;
- arbors for small slitting saws and similar cutters; and
- intermittent toolroom cuts rather than continuous production roughing.

An 8,000 rpm working maximum is valuable because it gives a 4 mm thread mill approximately 100 m/min surface speed and a 6 mm thread mill approximately 150 m/min. It also covers small carbide drills without turning the QSM into a specialised ultra-high-speed spindle. Higher speeds would add balance, bearing, lubrication and guarding demands while providing limited benefit for the principal drilling and general milling duty.

The cartridge is not initially required to drive a 20 mm solid drill through steel or to duplicate a conventional milling machine's sustained roughing capacity. If that becomes a requirement, the torque, collet system, spindle bearings, holder footprint and machine load loop must be reassessed together.

#### 6.1.4 QSM proof tests

Before the performance specification is frozen, the prototype shall demonstrate:

- a 16 mm HSS drill in representative mild steel at an appropriate speed and feed without stalling or uncontrolled speed collapse;
- a representative 12–16 mm milling cutter in steel without more than 10% steady-state speed droop at the defined proof cut;
- a 4–6 mm carbide thread mill at 6,000–8,000 rpm with acceptable vibration, runout and thermal behaviour;
- repeatable reversal and speed recovery without drive instability;
- acceptable bearing and motor temperature through a representative intermittent toolroom duty cycle; and
- safe containment, guarding and overspeed margin for the high range.

The final proof-cut geometry, material, feed, engagement and duration shall be recorded so that “will not bog down” becomes a reproducible acceptance test.

### 6.2 Purpose-designed grinder spindle cassettes

The grinder cassettes use the same powered carrier, Huron articulation, datum system and TCP convention as the QSM, but use process-specific transmissions and spindle arrangements optimised for:

- high rotational speed;
- balance and low vibration;
- controlled thermal growth;
- abrasive-dust exclusion;
- belt or motor isolation; and
- easy cleaning and service.

Seals, wipers, labyrinths and sacrificial covers are grinder-specific cartridge provisions. They must protect both the grinder internals and the common machine interface.

The Hemingway Dynamic Toolpost Grinder is the reference concept, not a frozen cartridge design. Its approximately 6,000–26,000 rpm pulley-selected range demonstrates the need to accommodate materially different wheel diameters. The enlarged lathe, articulated holder and common-TCP requirement justify a fresh grinder layout rather than an automatic scale-up of the existing kit.

#### 6.2.1 Grinder speed problem

The grinder has a related but different speed-range problem from the QSM:

- the QSM requires mechanical reduction to preserve torque for larger cutters and drills;
- the grinder requires spindle speed to rise as wheel diameter falls so that useful abrasive surface speed is maintained; and
- the grinder should avoid gear-mesh excitation where a smooth belt drive can provide the required range.

The relationship is:

```text
wheel surface speed = π × wheel diameter × spindle speed
```

At a nominal 30 m/s wheel surface speed, the approximate spindle requirements are:

| Wheel diameter | Spindle speed |
|---:|---:|
| 100 mm | 5,700 rpm |
| 75 mm | 7,600 rpm |
| 50 mm | 11,500 rpm |
| 32 mm | 17,900 rpm |
| 25 mm | 22,900 rpm |
| 20 mm | 28,600 rpm |
| 12 mm | 47,700 rpm |
| 10 mm | 57,300 rpm |

This shows that a 6,000–26,000 rpm spindle is well matched to approximately 25–100 mm wheels, but does not provide normal grinding surface speed for genuinely small internal points. A single spindle should not be forced to cover 6,000–60,000 rpm unless the bearing, rotor, collet, motor and guarding design make that range credible.

#### 6.2.2 Preferred grinder architecture study

The grinder must support both small tooling/internal wheels and external or face grinding with wheels up to approximately 100 mm. It is not intended to reproduce the sustained stock-removal duty of a Shipman-style surface grinder, but the 100 mm wheel is a required part of its toolroom envelope. The spindle system must therefore cover approximately 6,000–60,000 rpm while maintaining the selected wheel surface speed.

The preferred architecture is one common grinder drive carrier with swappable spindle cassettes:

1. **Large-wheel spindle cassette:** approximately 6,000–20,000 rpm, with a stiff face-flange nose, larger bearing set, approximately 1:1 drive and guards for wheels up to approximately 100 mm.
2. **Small-tool spindle cassette:** approximately 15,000–60,000 rpm, with a dedicated high-speed collet or quill interface, compact hybrid bearing set, approximately 3:1 step-up drive and guards for wheels and mounted points of approximately 10–25 mm.
3. **Optional micro-grinding cassette:** approximately 60,000–100,000 rpm only if wheels materially below 10 mm later become a serious requirement.

All spindle cassettes shall resolve their active cutting points to the same common Huron-holder TCP. The common carrier retains the motor location, machine-side datums, electrical connection and control architecture. Each cassette owns its spindle, bearings, pulley, wheel interface, guard and permitted speed range.

This separation avoids forcing one bearing and nose design to support a 100 mm wheel while also operating at 60,000 rpm. It also provides inherent overspeed protection by making the large-wheel spindle physically incapable of the small-tool spindle's maximum speed.

A 50,000 rpm capability is a credible minimum for the primary cartridge, not an excessive headline speed. At that speed a 12 mm wheel produces approximately 31 m/s surface speed and a 10 mm wheel only approximately 26 m/s. A 60,000 rpm design target raises those values to approximately 38 m/s and 31 m/s respectively. Wheels materially below 10 mm may require a later 80,000–100,000 rpm micro-grinding cartridge if normal grinding surface speeds are required.

The grinder does not initially require the QSM's eight- or nine-ratio geared transmission. Its lower cutting torque and greater sensitivity to vibration favour:

- a dynamically balanced spindle cartridge;
- smooth belt drive with limited pulley ranges;
- electronically controlled speed within each range;
- a directly measured spindle speed;
- speed limiting matched to the fitted wheel's marked maximum operating speed;
- grinder-specific wheel guards and containment; and
- a wheel-diameter or dressed-radius offset held in the tool data.

The preferred drive hierarchy for the common grinder carrier is:

1. one encoder-equipped, inverter-rated high-speed motor shared by the two spindle cassettes;
2. a dedicated pulley and belt set attached to each spindle cassette; and
3. cassette-specific speed limits and constant-surface-speed control.

An indicative two-range belt arrangement is:

```text
encoder-equipped high-speed motor, approximately 5,000–20,000 rpm
                    ↓
       selectable smooth-belt drive
          ┌─────────┴─────────┐
       direct              step-up
       ~1:1                  ~3:1
          └─────────┬─────────┘
                    ↓
       selected grinder spindle cassette
          approximately 6,000–60,000 rpm across the family
```

The large-wheel cassette uses the direct range; the small-tool cassette uses the step-up range. Their envelopes overlap around approximately 15,000–20,000 rpm. The inverter varies speed continuously within the fitted cassette's range to maintain the commanded wheel surface speed as the wheel is dressed smaller.

Range selection occurs only with the machine stopped and is achieved by exchanging the complete spindle cassette, its matched pulley/belt set and its guard. It is expected to occur no more than once per grinding session, so rapid or powered changing is not a requirement.

The design shall prioritise smooth running, balance, stiffness and unambiguous range identification over change speed. This is a single-user toolroom machine, so automatic identification and interlocking of pulley, wheel, arbor and guard are not requirements. The operator shall select and verify the correct spindle cassette, drive set, guard and controller speed ceiling as part of the written setup procedure.

Dedicated matched pulley-and-belt sets can optimise each spindle cassette without leaving a large unused pulley rotating at 60,000 rpm:

- **large-wheel set:** nominally approximately 1:1 for the 6,000–20,000 rpm band;
- **small-wheel set:** nominally approximately 3:1 step-up for the 15,000–60,000 rpm band.

The two sets may use different matched belt lengths if this improves wrap, pulley diameter or bearing load. Quick change is not required; correct assembly and dynamic behaviour take priority.

Each spindle cassette shall locate on a broad ground face with precision dowels or another kinematically appropriate register, positive retention and repeatable belt alignment. Radial grub screws, poorly controlled keys or other features that create eccentricity are unsuitable at the high-range speed. Each spindle and pulley assembly shall be individually balanced for its maximum shaft speed, permanently identified with its permitted range and verified after installation by a defined runout and vibration check.

Each spindle cassette and pulley set shall carry permanent, plainly visible identification of its permitted speed range. The operator selects the corresponding controller profile manually; automatic recognition is not required.

A precision flat belt or fine multi-rib belt is preferred because no angular synchronisation is required. The belt system shall be designed for low excitation, controlled tension, adequate wrap, acceptable bearing side load and safe containment at maximum belt speed. A toothed belt should be used only if testing shows that its tooth-passing excitation does not impair finish.

An intermediate gear gearbox is not preferred. The 10:1 spindle range does justify mechanical range selection, but two belt ratios provide it without gear-mesh frequencies, lubricant disturbance, heat and unnecessary torque multiplication. A geared range box would be reconsidered only if packaging proves that safe, adequately wrapped and dynamically satisfactory pulley ratios cannot be achieved.

A purchased or purpose-designed inverter motor-spindle is a higher-cost alternative. Direct motorisation removes belt side load and can improve smoothness, but a true 10:1 operating range may require special winding, cooling or drive provisions. The two-range external-motor belt system remains the preferred buildable baseline.

Final speed limits shall be determined from the approved wheels and mounted points, not merely from spindle capability. The spindle, flange, arbor and guard must all be rated for the selected operating speed.

#### 6.2.3 Constant wheel surface-speed control

Constant wheel surface speed is a governing requirement for the redesigned grinder. Constant spindle rpm is insufficient because dressing and wear reduce wheel diameter, lowering abrasive surface speed and changing the wheel's effective cutting behaviour.

The normal design target shall be a high but wheel-appropriate surface-speed band, provisionally 30–35 m/s for general toolroom vitrified wheels. Operation toward or above approximately 43 m/s shall be enabled only for wheels, bonds, flanges and guards specifically approved for that duty. The selected operating point must always remain within the wheel manufacturer's marked maximum operating speed.

The grinder control shall calculate commanded spindle speed from:

```text
spindle rpm = 60,000 × selected surface speed (m/s)
              ─────────────────────────────────────
                    π × current wheel diameter (mm)
```

Each wheel record should contain:

- wheel identity, abrasive and bond;
- new diameter and current dressed diameter;
- selected working surface speed;
- marked maximum rpm and/or maximum surface speed;
- fitted flange or arbor identity;
- applicable guard; and
- accumulated dressing or service information.

After dressing, the operator or measuring system shall update the effective wheel diameter. The control shall then increase rpm as required to retain the selected surface speed, subject to independent limits for wheel, spindle, flange and guard.

The safety architecture shall include:

- direct spindle-speed measurement independent of motor command;
- a hard overspeed trip;
- a wheel-specific software speed ceiling;
- an operator checklist confirming wheel identity, diameter, arbor, overhang, guard, spindle cassette and selected speed profile;
- controlled acceleration through any resonant bands; and
- a documented wheel inspection, mounting, ring-test where applicable and speed-verification procedure.

The spindle drive and pulley ranges shall overlap sufficiently that the target surface speed can be held across the intended wheel-diameter family without operating the motor continuously in a weak or thermally unsuitable region.

#### 6.2.4 Grinder spindle, tool interface and belts

The swappable spindle cassettes need not share the same spindle nose. They share the grinder-carrier datum and common TCP geometry; each nose is optimised for its wheel family. ER is convenient for cylindrical-shank mounted points, but a 100 mm wheel requires a short, positively located flange arbor, while a 60,000 rpm mounted point requires a collet, nut and complete rotating assembly specifically balanced and rated for that speed.

Where a spindle cassette requires interchangeable arbors, the preferred nose is a small proprietary grinding-spindle interface comprising:

- a precision external or internal taper for concentric location;
- a ground flat contact face for axial location and moment support;
- an internal thread or draw mechanism used only for axial retention; and
- interchangeable, individually balanced tool adapters.

The spindle family shall include:

1. **High-speed small-tool spindle:** a compact, symmetrical collet system for standard 3 mm, 3.175 mm and 6 mm shanks. An ER11-derived nose may be considered only if its collet, nut, spindle and fitted tool are validated as an assembly at 60,000 rpm. A dedicated high-speed draw-in collet is preferred.
2. **Large-wheel spindle:** a short taper-and-face-located flange set for wheels up to approximately 100 mm, with correct blotters, clamping faces, positive drive and guard relationship.
3. **Grinding-quill adapters:** short, stiff and individually identified quills for the high-speed spindle where the standard collet arrangement is unsuitable.

The taper and face establish geometry; the retention thread or draw mechanism supplies clamp force. Threads, keys and grub screws shall not be used as the primary concentric location.

The spindle bearing concept shall use a stiff wheel-end bearing group and controlled thermal expansion toward the drive end. The provisional direction is a compact 30–40 mm class cartridge using precision hybrid angular-contact bearings, non-contact labyrinth sealing and air purge. Permanent grease lubrication is preferred if bearing-life and thermal calculations support 60,000 rpm; oil-air lubrication remains the higher-complexity alternative. The wheel and pulley overhangs shall be kept immediately adjacent to their respective bearing groups.

Because both pulley pairs and belts are changed between grinding sessions, the two ranges need not use the same belt technology:

- **Large-wheel range, approximately 1:1:** a small precision V-belt or multi-rib belt may provide robust power transmission, self-tracking and controlled slip at approximately 6,000–20,000 rpm.
- **Small-wheel range, approximately 3:1:** a thin endless flat spindle belt is preferred for minimum cyclic excitation, low bending loss and smooth operation at spindle speeds up to 60,000 rpm.

A toothed timing belt is not preferred because no phase relationship is required and tooth engagement can introduce periodic excitation into the finish. Final belt type, width, pulley diameter, crown or groove form, tension and permissible belt speed shall be selected from supplier calculations and verified by spindle vibration testing.

Each pulley-belt set shall be balanced and validated as a complete drive configuration. Belt tension shall be repeatable and limited so that the high-speed spindle bearings are not unnecessarily preloaded by radial drive force.

### 6.3 Future cartridges

The interface should permit future tooling without redesigning the cross-slide, including compact boring heads, high-speed spindles, tool-setting instruments, inspection probes, special guides and purpose-built fixtures.

New cartridges are compliant when they respect the common datums, footprint, fastening pattern, centre-height convention, mass envelope and defined load limits.

## 7. Structural rationale and load path

### 7.1 Governing principle

For both the QSM and the grinder, overall system rigidity is dominated by the complete structural loop, not by the spindle cartridge considered in isolation.

The principal cutting-load path is:

```text
cutter or grinding wheel
          ↓
short spindle nose and front bearing group
          ↓
deep spindle-cassette receiver
          ↓
common powered carrier
          ↓
locked Huron swivel faces
          ↓
Radford-style dowel base
          ↓
flush ground table interface
          ↓
rotary cross-slide
          ↓
main saddle and its broad way/bearing lands
          ↓
200 mm fabricated box bed
          ↓
headstock, spindle and workpiece
```

The spindle and powered carrier must still be fit for their local speed and load duty, but further increasing spindle stiffness has diminishing value if compliance exists in the cassette receiver, locked Huron faces, holder seating, rotary cross-slide, saddle support or bed loop.

The associated drive-torque path is intentionally separate from the articulation mechanism:

```text
1.5 kW common motor
          ↓
selected gearbox or belt transmission
          ↓
rear spindle drive beside its bearing support
          ↓
tool/work interface

reaction: spindle housing → powered carrier → locked Huron faces
```

### 7.2 Design implication

Development effort will therefore prioritise:

- broad and stable holder contact;
- a large, deeply supported spindle-cassette receiver;
- local injection of spindle torque adjacent to the rear bearing support;
- motor and gearbox placement above and inward, close to the swivel axes;
- positive, repeatable location;
- adequate and consistent clamp preload;
- low rotary-cross-slide overturning compliance;
- broad saddle support and controlled clearances;
- a stiff saddle-to-bed connection;
- bed and headstock continuity; and
- minimisation of unnecessary height, forward mass and cantilever.

The QSM and grinder are interchangeable transmission/spindle cassettes within this load path. When clamped, each spindle becomes part of the structural system; the complete rigidity still depends on the powered carrier, locked articulation, Radford base, cross-slide, saddle and bed acting together.

### 7.3 Rigidity versus vibration

Static rigidity and dynamic behaviour will be assessed separately. The grinder is likely to be more sensitive to balance, bearing condition, belt excitation, local resonance and abrasive contamination than to static cutting-force deflection. The QSM is likely to place greater demands on torque reaction, intermittent-load response and holder seating.

The shared base standard must support both duty profiles without forcing identical cartridge internals.

## 8. Functional scope

### 8.1 In scope for the concept

- fabricated 200 mm-class box bed and integrated headstock structure;
- plain-bearing main spindle concept with D1-3 workholding interface;
- main Z1 saddle and rotary/quartering cross-slide;
- Radford-style conventional toolholding;
- common drop-in powered-tool interface;
- Huron-derived articulated Radford holder, subject to single- versus two-plane configuration study;
- common 1.5 kW powered carrier and QSM Mk2 gearbox/milling-spindle cassette;
- common grinder drive carrier with large-wheel and small-tool spindle cassettes;
- independent Z2 rear tooling carriage;
- interchangeable rear tooling cassettes;
- spindle encoder and electronic leadscrew/control integration; and
- provision for repeatable tool-offset management.

### 8.2 Not yet committed

- production CNC automation;
- automatic tool changing;
- a full indexed rear turret;
- a universal T-slotted milling table;
- one universal Ø40 bore for every cartridge;
- a specific Urwick-style key as the primary locating datum;
- sub-micron cartridge interchangeability;
- final motor, bearing, belt or control selections; and
- final footprint, dowel, fastener and hole-matrix dimensions.

## 9. Engineering requirements for the next design phase

The next phase shall convert the interface decision into a verified specification by completing:

1. a cross-slide and holder envelope study at the target centre height;
2. worst-case force and overturning-moment estimates for QSM operations;
3. vibration and contamination assessment for grinder operation;
4. holder, dowel and clamp finite-element or equivalent hand-calculation checks;
5. bolt-preload, thread-engagement and fatigue calculations;
6. a datum-tolerance and thermal stack-up;
7. spindle-to-work and cartridge-to-spindle alignment procedures;
8. a representative interface coupon or prototype base;
9. repeated remove/refit measurement under clean and shop-contaminated conditions;
10. tests for burr sensitivity, swarf exclusion and recoverability after minor damage; and
11. a controlled tightening and inspection procedure.

The design phase shall additionally complete:

12. a spindle-receiver diameter, engagement-length and clamp-load study;
13. a motor/gearbox centre-of-gravity and articulation moment study in all principal orientations;
14. a local torque-reaction analysis from motor through final spindle; and
15. a packaging study proving tool access with the motor and gearbox located above and inward from the spindle.

## 10. Acceptance criteria for the interface prototype

Before the common holder standard is frozen, the prototype shall demonstrate:

- unambiguous seating with no perceptible rocking;
- repeatable installation by a normal workshop procedure;
- measurable and stable return of position and orientation;
- adequate resistance to the calculated QSM torque and moment envelope;
- acceptable grinder vibration at the intended speed range;
- no loss of datum quality after repeated change cycles;
- practical cleaning of the face, dowels and blind holes;
- safe bolt engagement and tightening margins; and
- compatibility with at least one QSM base and one grinder base whose upper cartridge geometries differ.

Numerical tolerances will be added after force analysis and prototype measurement establish credible limits.

## 11. Key risks and controls

| Risk | Consequence | Design control |
|---|---|---|
| Dowel system is over-constrained | Difficult fitting, false seating or thermal bind | Use a kinematically appropriate locating scheme and tolerance study |
| Chips or grinding grit reach the datum face | Loss of repeatability and local damage | Edge relief, covers, wipers and a defined cleaning procedure |
| Clamp preload varies by operator | Variable rigidity or bolt overload | Defined fasteners, lubrication state, torque method and inspection |
| Holder footprint is too small | Rocking or local surface stress | Size from calculated moment and contact-pressure limits |
| Tool axis is too high above the table | Excess cantilever and chatter | Fix centre-height convention and minimise cartridge stack height |
| Commonality compromises cartridge duty | Poor QSM torque capacity or grinder behaviour | Standardise only the machine-facing interface; specialise internals |
| Rotary joint dominates compliance | Added cartridge stiffness produces little benefit | Analyse and test the complete load loop |
| Articulated holder adds excessive stack or joint compliance | Reduced QSM torque capacity and chatter | Use large clamped faces, minimise joint count and retain a direct fixed-base option |
| Spindle cassette behaves as a surface-mounted accessory | Tool-point deflection and interface microslip | Use a large face/register, deep body engagement and high-force retention |
| Motor and gearbox mass lies beyond the spindle support | Excess static swivel load and poor dynamic behaviour | Package mass above and inward with the centre of gravity close to the swivel axes |
| Belt or gearbox reaction bends the spindle body | Runout shift and chatter under power | Inject torque beside the rear bearing and close the reaction loop through the powered carrier |
| Grinding contamination damages the machine | Accelerated wear and datum degradation | Grinder-specific guarding, extraction and protected interfaces |

## 12. Measures of success

The concept succeeds when:

- the machine performs accurate conventional turning without compromise from auxiliary-tool provisions;
- the QSM and grinder demonstrably transform the screw-cutting lathe into a useful multi-machining platform rather than behaving as occasional accessories;
- a component can progress from turning to milling or grinding without surrendering its primary workholding datum;
- QSM and grinder cartridges can be exchanged through one robust, repeatable interface;
- the same cartridges can be presented through the Huron-derived holder at useful angular orientations without routine re-indication;
- every selected spindle seats as a rigid continuation of the Huron output body rather than as a cantilevered accessory;
- the common motor and QSM gearbox are carried close to the swivel axes without obstructing the tool/work envelope;
- returning a prepared cartridge requires verification rather than a full re-indication routine under normal conditions;
- milling and grinding loads pass through a short, demonstrably stiff structural loop;
- the rear carriage presents specialised tooling independently of the main saddle; and
- future tooling can be added by designing a compliant cartridge rather than modifying the machine structure.

## 13. Revision record

| Version | Date | Summary |
|---|---|---|
| 0.1 | Prior concept baseline | Established fabricated toolroom-lathe direction, rotary cross-slide, QSM, Radford tooling and independent rear tooling carriage |
| 0.2 | 22 August 2026 | Adopted the common QSM/TPG drop-in holder standard; defined datum hierarchy, flush ground face, precision dowels, blind clamp matrix, specialised cartridge philosophy and complete structural load-path rationale; added the provisional uprated-QSM torque, speed, tooling and proof-test envelope; defined the Huron-derived articulated Radford holder |
| 0.3 | 22 August 2026 | Established the shared 1.5 kW articulated powered carrier; made the QSM Mk2 gearbox a process-specific cassette; separated large- and small-wheel grinder spindles; defined the spindle receiver, local torque-injection path and above/inward mass arrangement; and placed the complete indirect drive on the terminal side of the final Huron articulation |
| 0.4 | 3 December 2026 | Recorded the first figures ruled from the conceptual brief: the machine envelope (1,200 × 1,000 × 1,000 mm), the bed length (1,200 mm) and the saddle-to-table stack (40 + 30 + 30 mm, the table's face 50 mm below the spindle axis); added section 3.4; the document declared living |

---

## 14. Version 0.3 design decision summary

The QSM and grinder system share one precision machine-side mounting standard, one Huron-derived articulation and one approximately 1.5 kW powered carrier. The selected final assembly is a QSM Mk2 gearbox/ER25 spindle, a direct-drive large-wheel grinder spindle or a step-up small-tool grinder spindle. Each final spindle honours the same TCP convention while retaining bearings, nose geometry, guarding and transmission suited to its duty.

The defining v0.3 mechanical decision is that the selected spindle must lock into the Huron output body as a deeply supported structural member. Rotary power is injected into the rear of that spindle beside its bearing support. The common motor and QSM gearbox mass are packaged above and inward, close to the swivel axes, so they do not create an avoidable cantilever beyond the working spindle.

The drive is indirect but kinematically self-contained: the motor, selected gearbox or belt set and final spindle all mount on the terminal powered cradle beyond the last Huron swivel. They articulate together, so spindle-drive alignment and belt or gear centre distances do not change with head angle. No rotating shaft or transmission crosses a moving Huron joint.

This common interface integrates the two principal additions that transform the screw-cutting lathe into a multi-machining toolroom platform: the QSM supplies rotating-cutter capability and the grinder supplies abrasive finishing capability. Their value lies not merely in being mountable, but in being quick, repeatable and structurally native to the machine.

The decision is justified because the decisive rigidity is created by the complete path through the spindle receiver, powered carrier, locked Huron faces, Radford holder, flush table, rotary cross-slide, saddle and 200 mm box bed. The spindle is structurally integral when installed, but it remains one element within the complete machine loop.
