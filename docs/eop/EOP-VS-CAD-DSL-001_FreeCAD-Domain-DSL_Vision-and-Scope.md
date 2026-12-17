# CAD Domain DSL — Vision & Scope

EOP-VS-CAD-DSL-001 · v0.3 DRAFT · 2026-12-11 · Adam Cearns (v0.1: 2026-10-19; v0.2: 2026-11-17)
**2026-12-15 (v0.3, added):** the known unknown is stated as intent in "The design brief", with what the proa's first run at 39 ft found, and opened as Q16. Later the same day: Q16 ruled (b) and built; and a part's interfaces said on the part, clicked together and held to match ("The design brief": "A part declares its interfaces"). 2026-12-16: a domain and designs made from it, and undefined as a first-class state ("The design brief": "A domain, and designs made from it"); the MCP server has thirteen tools.
**v0.3:** brought into agreement with itself after the brief level was built (2026-12-02 to 2026-12-07). The brief's words exist and are described as built: modules and capabilities, connections public and the rest private, what each statement rests on, the delta between two versions of a product's V&S, and `realise`. The lexicon table, the tools table, the open decisions and the status say what is so at this date. The worked example is marked as the 8 m boat of the proa's v0.19, kept as the engine's proof.
**v0.2:** the intent is restated around three levels (design brief, draughting set, instruction set) with the Pacific proa's folding beam as the worked example; the kernel is named as a commodity throughout (FreeCAD on OCCT and Fusion on ShapeManager are both built against); the lexicon table, the tranche table and the status are brought up to date. The file keeps its v0.1 name because scripts and README anchors cite it.
Living copy: https://claude.ai/code/artifact/ff1bdedc-62c8-4634-93d1-d6345953e99b (as of v0.2; from v0.3 this repository file is the record and the living copy is behind it).

## Intent

**The goal (owner, 2026-11-17): "an intent based dsl lexicon which can then 'do the draughting'".** A designer states what a thing is for, what it must fit within, what its parts are and what moves; the lexicon carries that statement down to drawn geometry on whichever CAD kernel is to hand. A feature that does not make a designer's intent land on a snapshot faster, more safely or more legibly is out of scope.

The owner's earlier statements, each of which still stands and each of which this goal serves:

- **2026-10-23:** this framework is AI, intent-based CAD draughting: it leverages existing CAD engines to make the moves, and the AI assists the end designer to draught up faster and more effectively.
- **2026-10-26:** "decouple the CAD engine from the designer / draughtsman — the CAD engine becomes a commodity, like AI code-language targets are: Rust or Java, pick the best one." Law 13 is this as a law; the second kernel (T5) is its test.
- **2026-10-26:** "it allows an LLM to bring all its skills and training to bear, in a constrained context, to plan the moves and submit them to be validated, then executed — AI does real work, not just research."
- **2026-10-26:** "cad-engine can be used to draught this machine tool" — the Fabricated Precision Toolroom Lathe (`docs/eop/EOP-VS-TOOLROOM-LATHE-001_v0.4.md`; that brief is the *design's* intent and is source to this programme, as a `.cad` file is).
- **2026-11-17:** the lexicon is CAD-platform agnostic, and the route from a designer's intent to draughting is in two steps (see "Design intent: three levels, two translations").
- **2026-12-02:** "the main thrust of this is to move the design up a level": the designer intends a folding proa, or a lathe built by assembly and not from castings; the AI knows what such a thing is; a V&S is built for the product "the same way we use a V&S for the workflow for developing these applications". What makes this different from high-level CAD drawing is that "it moves further up the value chain, to leverage AI to assist the design", with the product's brief as "the overarching bible".

**Three layers, kept apart** (owner, 2026-10-26: "the DSL is a language; the AI's intent divination is the magic; the DAG / SemOS DSL is a framework for designing domain-specific games — this one happens to be draughting with CAD"). The *language* is the lexicon and grammar: deterministic and checkable, with no intelligence in it, which is what lets a kernel beneath it be a commodity. The *game* is a position, the legal moves from it and a ledger of what was played, with geometry as the position and a kernel as referee; it is the same framework as the KYC/UBO, corporate-actions and BPMN programmes. The *divination* is the AI reading a designer's intent into a sequence of legal moves; it is the only layer where judgement lives, and it may be wrong because the game refuses a wrong move before the language reaches a kernel. The model never touches a CAD API: it proposes, the game rules, the language says, the kernel realises. Every move leaves its verdict, its receipt and its ruling trail.

**Proving cases.** A generic centre lathe designed top-down (T6, `examples/lathe.cad`, kept as the regression corpus); the owner's toolroom lathe from its own brief (T7); both built from unchanged source on a second kernel (T5). These proved the instruction level and the kernel's independence. From v0.2 the proving case for the intent level is the owner's Pacific proa, starting with its folding beam. The DSL is the program; a Rust runtime executes it; a kernel's own API sits below the DSL as the execution substrate, never as the place where design intent lives.

The lexicon is domain vocabulary for mechanical design: sketches, constraints, features, patterns, assemblies, drawings. Words compose into larger words, so a shop's own vocabulary (a dovetail, a T-slot, a bearing seat) is built from the base lexicon rather than coded by hand.

The governing metaphor, ruled 2026-10-19: **design the pieces from the chemistry, shape their edges, then fit them together.** Chemistry is the formal substrate (geometry and topology under conservation laws); pieces are parts made from it; shaped edges are the typed interfaces a part exposes; fitting is assembly at those edges, checked against the picture on the box. Every lexicon word is one of `make`, `expose`, `mate`, a compound of them, or a view of the result.

### The drawing office

The governing metaphor's second half, ruled 2026-10-20: pieces and shaped edges say *what* is made; the drawing office says *who* makes it. The **designer** (Adam) owns intent: requirements, fits, judgement. The **draughtsman** (Sage) is active: he lays out, proposes, queries and checks, acting freely inside the legal set and asking at every decision that is design. He is never the designer. The **board** is `cad-board`; the **instruments** are the base words; the office's **standard details** are the derived words; **conventions** are the vocabulary discipline and the interface fit classes; the **checker** who signs off is the ledgers, the kernel and rehearsal; the **red-pencil query** is `Ambiguous`, `Lost`, `Pending`, `NeedsRehearsal` and `legal_moves`; the **register** is git, the receipts and the runbook.

## Design intent: three levels, two translations

Ruled 2026-11-17 (owner: "the intent — design a pacific proa, dimensions, with a folding beam — that's an intent; then the AI needs to link the dsl intents to the dsl draughting set, and this suggests a two step approach").

**The requirement.** A designer's statement ("a Pacific proa, 8 m, with a beam that folds") and a kernel's operations (sketch, circle, pocket) are too far apart for one vocabulary to span. The 79 words the lexicon had when this was ruled sat at the kernel's end: in both lathes the intent is carried by comments and by `:as` names, and a requirement was not a word, so nothing checked it. The lexicon must also stay independent of the CAD platform (Law 13; FreeCAD and Fusion are both targets). Three levels answer this, with a translation between each pair.

| Level | What it says | Who writes it | Example | Sees a kernel |
| --- | --- | --- | --- | --- |
| 1 The design brief | What the thing is for, what it must fit within, its named parts, what moves, what is required of it | The designer, with the AI asking | folded width at most 2.55 m | Never |
| 2 The draughting set | What a draughtsman says: a lug, a bore of a fit, a keyway, a flange, a scarf, a laminate | The AI proposes, the board validates, the designer rules the design decisions | a lug with a Ø20 H7 bore through it | Never |
| 3 The instruction set | The base words of Appendix F: `sketch`, `circle`, `pad`, `pocket`, `expose`, `mate` | Nobody: it is what level 2 is defined in | `sketch … circle … end-sketch through pocket` | The only level that does |

**Brief to draughting set is refinement.** It needs judgement and is the AI's, in a constrained form: each step is a move the board validates, and each design decision is a question put to the designer. It may be wrong, because the board refuses a wrong move before anything is drawn.

**Draughting set to instruction set is definition.** A draughting word is a derived word, defined once in the DSL from other words (as `examples/shop.cad` does today for `bearing-seat`, `counterbore`, `t-slot`). Expanding it is deterministic, carries no judgement, involves no AI, and gives the same instructions on every kernel.

**Why the lines are drawn here.** Kernel independence requires that only one level faces a kernel. Repeatable builds require that nothing below the draughting set involves judgement. The designer's time requires that the brief can be checked before anything is drawn.

### The design brief

A brief is source: a `.cad` file, checked like any other. It holds five kinds of statement, kept apart because each has a different force. If they are mixed, a hint is tested as a requirement or a requirement is treated as a hint.

| Kind | Example | What the board does with it |
| --- | --- | --- |
| Limit | folded width at most 2.55 m | Tests it on every build |
| Named part with its envelope | the beam, within a stated box | Tests the part stays inside it |
| Ruled choice | the beam is vacuum-bagged GRP with carbon | Fixes which draughting words may be used on that part |
| Guidance | prefer carbon only where stiffness needs it | Steers the AI's proposals; never tested |
| Load case | the ama's weight; the righting moment under full sail | Recorded; gives a requirement such as "rigid" something to be measured against |

**How the five kinds are said today.** The brief's words are verbs over paths, the product then its parts (Q13): `define`, `limit`, `require`, `connect`, `prefer` and `choose`, and `realise` in a drawn design. A limit is `limit`, with a verdict on every check: met; not met, with the figure and by how much; or not yet testable, with the reason. A named part with its envelope is `define`. Of the ruled choices, the choice between alternatives is `choose`, with its reason, and a leaning towards one is `prefer`; a part's material and process have no word yet (Q14). Guidance beyond a preference, and a load case, have no word yet. A requirement that is not a limit is `require` (2026-12-14): judged from the boxes where the engine can (`:locked-to`, `:clear-of`, `:bears-on`), and recorded where it needs loads or a trial (`:needs`), reading not yet testable and never met. It is not yet judged on a drawn design.

**When a brief is valid** (owner, 2026-11-17: "the initial brief needs limits / dimensions — the box or frame or envelope within which something needs to fit — this I think is minimum"; "naming the parts (very important)"; without guidance "the intent is so vague as to be pointless"). Three things must be stated: the envelope of the whole in each of its states; every main part by name, with its own envelope; what moves on what. An unknown (`?`, Law 12) is allowed inside the frame and never on it. While a design is being sketched a `?` is taken wherever a brief takes a figure, a limit's bound included (ruled 2026-12-03 and 2026-12-06: gaps are normal at that stage, and each kind of gap has one way to be said); such a brief is checked and drawn, and is not yet valid.

**The manufacturing approach selects the draughting set.** The same beam in aluminium extrusion is cut lengths, drilled holes and bolted lugs; in laminate from a half mould it is draft, a split line and a laminate schedule; in glued timber it is laminations and scarfs. These are different level-2 vocabularies for one level-1 intent. The process is therefore a ruled choice per part, and it names the pack of draughting words the AI may use there. The requirement this answers: a brief must survive a change of process unedited.

**A requirement takes one of three forms**, which are Taguchi's three: at most (smaller is better), at least (larger is better), and a target (nominal is best, with a loss that grows with the deviation, where a limit only passes or fails). The brief's open values are his control factors; ranges the designer cannot control (sea state, payload, build variation) are declared as noise factors; an experiment is a batch of rebuilds over a table of values, which is cheap here because the design is source.

**What can be tested, stated plainly.** The engine measures geometry: envelope, mass from a stated density, clearance, interference at rest and through a motion, and the freedoms a set of mates leaves. It does not measure stiffness, strength or stability. A requirement that needs loads is recorded in the brief and reported as "not yet testable"; it is never reported as met. "Rigid" today means "no freedom left", nothing more.

**A brief is explored, not fixed in advance** (owner, 2026-12-02: "it's incremental, exploratory, cut and try: is the sub-assembly right, or is it two parts"; "the envelope is aspirational: we aim for that, but it may change as the creative design evolves; this is the main value add here"). The structure is a hierarchy of paths, the product then its parts (`proa.beam.socket`), and designing is either going down a level or saying something about an assembly or a part. Both are tried and changed many times. What that requires of the engine: a limit not met is reported and does not stop the work; an assembly or part can be regrouped, split or renamed without redrawing what is under it; one with nothing under it yet is a valid placeholder; and each change to the brief keeps its date and its reason, so the record of what was tried is the design's history.

**Connections** (owner, 2026-12-02: "software: it's interfaces; here it's connections"; "connect assembly (part) to other assembly (part)"). In the early phase assemblies and parts are sketches, drawn cheaply to see how they integrate: each is a box and its connections. A connection says which two it joins, where on each, what movement it allows and in which states it holds. It is the contract between an assembly or part and its neighbours, as an interface is between two pieces of software: the inside can be ripped out and redone as long as the connections hold. What one part offers is its interface, and it is said at two levels: in the brief, on the part it belongs to ("A part declares its interfaces", below), and in the draughting set, where the lexicon's `interface` reads the drawn one; `realise` ties the first to the second. What crosses between two parts is the connection: it is the brief's noun for the joint, and its verb is `connect`. A connection is named, and "named connection is the interface" (owner, 2026-12-02): what is later known about it, where it lands on each part, what it allows, how it is made, is said of that name, so a part's position follows from its connections and is never stated beside them. And a connection is itself a thing (owner, the same day: "a connection is a part that crosses assemblies: it has a foot in both camps"): it has its own name, may have its own size and its own parts, and one foot of it belongs to each of the two it joins. A beam's socket, a fold joint and a stay are all connections in this sense.

**Where a design stands is read from its connections** (owner, 2026-12-02: "these connections are key when they are fixed: even if the dimensions are still fluid, then we have the outline of the overall design; when the connectors are still being considered (one beam or two) then we are still in high-level conceptual"). So settling is said of the structure before it is said of any size: a design is conceptual while a connection is still being weighed, and has its outline once its connections are settled, whatever its dimensions are doing. More than one design can be active at once (owner, the same day: "twin beams and single: they are the connecting main beam assembly; put the parts that make that assembly, two or more alternatives"): an assembly and its connections to its neighbours are stated once, and what is inside it is given as alternatives, each built as boxes and reported against the same limits until `choose` settles one. An alternative is a different design; a state (sailing, folded) is the same design in another configuration, and the two are kept apart.

**Public and private** (owner, 2026-12-03: "the connection is the public part; the rest of the assembly (parts) are private"). An assembly's connections are what the rest of the design sees of it; its parts, its inner joints and its alternatives are private, and an alternative is swapped freely while the connections hold. So a connection is made to the assembly, once, and each alternative says privately which of its parts carries it and where it lands (`:carried-by`). An interface not yet decided is not an alternative: it is a connection still considered, said so on the connection with what is undecided (`:considered`). Where a design stands is therefore read from its public side: it has its outline when every connection is fixed, whatever alternatives are unchosen behind them, and it is conceptual while any connection is considered or an assembly's alternatives do not all carry the same connections. Gaps are of three kinds, and each has one way to be said: a figure not known (`?`), a private choice not made (alternatives), an interface not decided (a connection considered). The check lists all three as what is open.

**The known unknown: the interface and its position are two things** (owner, 2026-12-15: "some assemblies and parts are not specified or defined, but we 'know' how they integrate with the rest of the assemblies; this known unknown being handled is absolutely key"; "the interface is the socket or flange for the 360 drive; the geometry, or position, is space within the bounds of the whole proa envelope: two separate things"). In interim design a thing is often known by how it joins its neighbours long before it is itself defined. So two kinds of statement are kept apart, each open or settled without the other (owner, the same day, clarifying: the separation "is to allow the assemblies, or parts within assemblies, to be moved around, while say the socket or the 360 azimuth drive flange is fixed (as a spec)"; "all interfaces are fixed relative to the part or assembly envelope: the part or assembly internals are connected to the interfaces, and those interfaces move, then the rest of the part moves with them"). The interface is a specification, and it belongs to its part: its own size, what movement it allows, in which states it holds, how many there are, what crosses it, and where it sits on the part that brings it. It is fixed early, and both sides design to it. The position is where that interface attaches to the rest of the product (the drive's leg flange "bolts to the proa somewhere"): it stays free, and when it is moved the interface moves, the part fixed to it moves with it, and so does whatever hangs off the part, the whole being checked again for clearance and for the product's limits. An earlier wording of this paragraph read "space" as a volume reserved for an unknown part; that misread the owner's words and is withdrawn. The requirement this answers: a design must be checkable as a whole while some of its parts are not yet designed, so an unknown part may not hold back what is known about it, and may not make what stands behind it disappear. **What the proa's first run at 39 ft found** (briefs/proa.cad at EOP-VS-PROA-001 v0.23, 2026-12-15; 58 statements, 6 modules, 5 states). What already serves this: a part with no size, or an assembly with nothing in it, is accepted with its connection; the connection is public and shows at once as crossing between two modules; nothing else stalls, each limit being judged "so far" on what is placed; the unknown is listed as an open question by name and by which figure is missing; a requirement is judged through the chain of connections whatever the parts are (the ama locked to the hull when sailing: met); and alternatives sit behind one connection. What does not yet serve it, each found on the proa and none of them built for: (1) a connection fully stated, with its own box, is not placed while the part it carries has a `?` in its envelope (a drive's flange, 300 by 300 by 50 on the pod beam's underside, not placed because the drive is `? ? ?`), so the known is held back by the unknown; (2) an unknown part cannot reserve a space, there being a box or `?` and no bound between them, so what hangs off it is not placed and a clearance against it is not yet testable; sizes had to be guessed for the fork and the foils to keep the ama on the sheet; (3) a connection says where and how free and nothing else: how many (four beam sockets), and what crosses it (a load, power), are in `:chosen` prose the engine does not read; (4) only a landing of one face on a facing face places anything: a wire between two points (a shroud), a part standing inside another (the spine, a cassette in the hull) and a fold that is not a quarter-turn (the fold linkage, shown only as a gap of 1,382 mm) are named and not placed; (5) one of several copies cannot stand differently from the others in a state (one C-foil down, the other raised); (6) a measure between two sides (the sailing span) is not yet testable from boxes, though both boxes are placed. Found by the sandbox the same day, on small briefs: (7) an interface's specification and its position cannot be said apart, a position on a line of its own being refused; (8) a connection's box stands as its host stands, and not with the part that brings it. Of these, (1), (7) and (8) are the known unknown itself and are Q16; (2) to (6) are recorded here as findings for the owner to rule on at a dispatch item, each landing only with a design that uses it. **Built 2026-12-15** (Q16 ruled (b); cad-core-068): (1), (7) and (8). A stated interface is placed on its host whatever is behind it, the part behind still reading as not placed and nothing being guessed; its position is said on a line of its own, so a move reads as the position changed and the interface untouched; and its box stands and turns with the part that brings it. Finding (3) is answered by the next paragraph.

**A part declares its interfaces; a design clicks them together** (owner, 2026-12-15: "think of it as lego bricks: its pin and socket are the interface, and they are fixed in relation to the rest of the lego part; they can be moved as a unit, and clicked together to form the finished design"; "an interface has a matching 'other side', so they cross boundaries: the socket on the beams, they have to match"). The requirement: a joint's two sides are designed by different hands at different times, so each must be said where it belongs and the two held to each other by the engine, not by the reader. Each side is said once, on its own part or assembly: `define <part>.<name> :kind interface`, with what it offers (the kinds the draughting set mates: a face, a journal, a bore, a bolt circle and the rest), the face it sits on and where, its own box, how many (counted for each copy of its part), the movement it permits and what crosses it (a load, power). It is fixed on its part and moves and turns with it. A design clicks one side to its other side, `connect <interface> :to <interface> :as <name>`; the click is the position, and where the host's side fixes no place of its own the click's position line says it. The named connection is still the one thing that crosses (2026-12-02); each of its two feet is now said on its own part, and a click has no box of its own because each side has one. The engine holds the two sides to each other: kind, footprint, how many, movement and what crosses, and each line of the click allowing no more movement than its sides. It reports matched, matched so far (a `?`, or a kind not yet said, leaves that part open) or do not match with each difference named; an interface nothing joins, and a side left over where the counts differ, each reads "no other side". These are reported and never refused, and a click that does not match still places what it can: the brief is explored. "No other side" is not a gap and does not change where the design stands (a spare seat is allowed). An interface on an assembly is public, and each alternative says which of its parts carries it. `realise` ties a brief's interface to the drawn interface of the same kind, and a click to the mates that join them. The one-line `connect` between two parts stays alongside, for a joint sketched before its sides are known; one joint is said in one form or the other. Built by cad-core-070 and 071. Not yet: a state's own turn matched in that state; a side joined only in an alternative set aside still reads as joined; and the place of a drawn interface is judged where the check puts its part, not where each state's build does, being tested so far only on a part not yet made.

**Modules and capabilities** (owner, 2026-12-03: "we are merely grouping the assemblies under a capability"; a module "provides 'the' capability ... that is the 'intent'"). The product's V&S states the overarching intent; the capabilities are what that intent needs, and a module groups the assemblies that deliver one (the rig drives the hull by wind; the powertrain drives the wheels). A module is a grouping and no more: it has no box and no connections of its own, may be empty as a placeholder, and its public side is derived, being every connection that crosses it. A module nothing crosses is not yet part of the product, and is reported. What a module provides is prose for the AI, carried by the engine and not read into: its full text lives in the product's V&S, a section for each module, honed with the designer over several conversations, and the brief holds its headline (`:provides`).

**What each statement rests on** (owner, 2026-12-03: the vocabulary must be "bridgeable from the V&S down to the fully drafted parts level: traceability, and we need it to really work because the V&S will evolve in the early turns"). The product names its V&S (`:vision-and-scope`). Every other statement says the sections it rests on (`:rests-on`), what it holds chosen and why (`:chosen`), or both; a section named must be a numbered heading of that V&S. A drawn design says which path of the brief each of its instances realises (`realise`), and on every build each is judged against its box, in each state, with a limit's three verdicts. Asked what rests on a section, the check lists the statements, what is drawn under them, the part files and the designs to rebuild.

**When a product's V&S changes** (owner, 2026-12-05: "the V&S has changed: we need to delta it and impact-analyse the changes, then make them"; 2026-12-06: "where the V&S disagrees with itself the V&S must be corrected before anything else"). The brief stays naming the version it was written to. The check gives the delta against the new version, section by section: which read differently, which are gone, and which are new with nothing resting on them yet. Each statement listed is changed or said to stand, with the designer, and only then does the brief name the new version. A V&S that contradicts itself is corrected first. The brief that exists is carried forward change by change; it is not begun again.

**How a joint moves: intent first, then the interface that permits it** (owner, 2026-12-16: "the lexicon is totally key to being able to read a spec"; "it has to be very much clearer as to the movement limits"; "the geometry of the interface determines the movement … this has to have an audit trail … cause and effect"; "we need to lead with intent"). The requirement: a reader must be able to tell, from the brief alone, how each joined pair of parts may move, between what limits, and why. Three layers answer it. It holds for every product, not the proa alone: "any design with any moving parts needs to specify this intent" (a universal joint; a dog clutch sliding on a gear shaft).

*Intent.* The designer says the movement a joint is meant to have: "degrees of freedom - then limits by axis". One part against another has six freedoms, three slides and three turns. The intent states how many the joint leaves; for each, whether it is a turn or a slide, and its limit; and where the parts sit at each named position. The scale runs from a rod clamped at both ends (no freedom) to a rope secured at both ends (every freedom, limited only by its length): "its the other side of a rod". A limit may be on one freedom, or on the distance between the parts. Anything not yet decided is `?`, undefined being a first-class state.

*Means.* The interface, or the linkage, that permits the movement. It comes after the intent and may be undefined, undecided or several options: "the intent of the 360 azimuth drive is 360 rotation of the ducted prop around the drive shaft - I haven't specified the interface which allows the rotation"; "linkages can be undefined - or undecided - x options". The same member gives different freedoms by how its ends are held, so it is the interface's geometry, not the member, that decides.

*Verdict.* The movement in a state is what the interfaces engaged in that state leave free. The engine derives it and judges it against the intent: met, not met, or not yet testable where no means is given. Each line of movement in a report carries its cause, and a movement with no cause is said to have none.

What this replaces, and the cost it answers: a movement asserted on a connection in a general word (`:allows turn`), which names neither the limits nor the cause and could contradict the interface beside it unremarked ("allows is more general - allows red paint - allows holes to be drilled"). A machine tool's axes are the model for the wording: how many, of what kind, with what travel between stops; an axis's direction is said relative to its joint, not the world, since in a head of two rotary joints in series the second points differently as the first is set. Carried, to be taken up when a real case needs each: movements tied together (a leadscrew, gears, a linkage's path); positions that are steps and not a range; what holds or drives a freedom in each state; a face that is not one of a box's six; the layout's boxes, which turn only by quarter turns; and tolerance, the fit and play of a joint, which the owner has said is to be added later ("joint motion intent is one of the most critical aspects of any non static design - and tolerance needs to be added (later)", 2026-12-16).

**A domain, and designs made from it** (owner, 2026-12-15: "the engine executes bpmn, BUT a workflow is a separate bpmn template, which is used to clone same workflow instances. CAD is the execution engine, BUT a … domain (F1 car; proa; lathe) needs a template … to be defined"; "a pre-defined domain … is a massive time saver"; and of the blank canvas, 2026-12-16: "which we should still be able to do"). The requirement: the second design of a kind should not redo the first one's thinking, and the AI should have the kind's nouns before the conversation starts. A domain is the kind of thing, kept: first its definition (what it is, what it must do, its states), then its breakdown, interfaces first and then its assemblies and parts, many of them undefined (owner, 2026-12-16: "most of the proa time was me refining and clarifying the definition of a proa, and then allocating and breaking down into assemblies and parts for manufacture"; "the interfaces or connectors come before the rest of the assembly parts are defined"). The owner's test of what belongs to a domain (2026-12-16): can the design still be one of the kind without it? A proa without foils is a proa; a proa that cannot lie as a raft is not. And the rule that follows from it, in his rulings of the same day: **the domain states the need, and a design chooses the implementation** ("a beam does not have to fold: folding is a design implementation choice"; "a proa needs lateral plane and rudders; it does not have to choose to mount or house them in a cassette"). So a domain is the kind as such and is small; what a design adds beyond it, a fold, foils, is a capability of the design's, and the kind is still the kind with it or without. A domain is written in the brief's own words and needs no change to the engine: `define <name> :kind domain`, in `domains/<name>_v<n>.cad`. A figure it leaves to each design is `?`, which in a domain reads "each design gives it" and is not an open question; it places no boxes; and what is about structure is judged with no figure at all (the ama locked to the hull when sailing: met). A design names the domain it was made from (`:domain "<file>"`). It is template and instance, not class and subclass: a design holds every statement it has and reads by itself, and the domain is only ever compared against, an assembly or part of the design being the domain's where their paths are the same and by nothing else. What a design leaves out, what is its own and where it departs, in a kind, a limit or a requirement, are reported, never refused, and are not gaps. A domain is not prescriptive (owner, 2026-12-16: "the definition of a proa (generic) can be breached by a design instance, choosing to leave something out, or simply being silent on how the design implements it; same as adding a new assembly, part or capability doesn't invalidate it being a proa"): it guides and is compared against, and nothing in it is compulsory. A domain changes as a V&S does: a new version beside the old, a delta each design is worked through statement by statement, and a design saying when a later version of its domain is beside it. One V&S serves the kind and its designs: generic sections the domain rests on, and each design naming its own sections on its product line. The blank canvas stays: a design that names no domain is whole. What crosses a joint is any name, the domain's to say. In the app, `conduct` lists the project's domains, and the `domain` tool gives a domain's nouns, the designs made from it with where each stands, and the text to start a new one; the server keeps no current domain and writes no file. **Undefined is a first-class state** (owner, 2026-12-16: "it is how good designers think: they ignore detail, go after the big picture, then drill into details; and cad doesn't really like that"): a figure, a part with no size, an assembly with nothing in it, a part placed by its interface before it is designed, a connection still considered and a verdict not yet testable can each be said. Built by cad-core-079, 080 and 081. Not yet: a choice that is not a figure (a face, a movement, a kind of joint) left unsaid reads as its default and not as undecided; a kind of joint or a unit that is not mechanical waits on the draughting pack for its kind of thing (owner, 2026-12-15: "if it can be CAD, then it has, by definition, a standard lexicon, or it can't be drawn"); a design that is silent on something of its domain and one that has chosen to leave it out read the same; a design cannot yet be joined to a thing of another domain across an interface (owner, 2026-12-16: a launching trailer has a domain of its own "and that is connected to the 20 footer instance"; by the same joint, lifting foils would be a kind of their own, clicked into a boat's socket, and a boat without them has no such joint); and no domain of a real product is yet written.

**The shape of a product's V&S** (owner, 2026-12-16: "the structure of these, for a cad draughting project, needs to align to the domain … definition capability; they have a flow together"). The requirement: a statement of the brief must rest on a passage small and single enough that a change to it points at the statements it touches and at no others; and what is true of the kind must be written once, for every design of the kind. A product's V&S is the designer's own document and no session changes a figure in it; this is the shape it takes so that the engine can trace against it.

- **Part A, the kind.** The domain rests on it. It is in the two phases a domain is made in: the *definition* (what the kind is; what it must do; its states; its capabilities, each saying what it provides, how it works as ruled, and what is still thought or open), then the *breakdown* (the interfaces, first; the kinds of part, undefined allowed; the measures that are bounded, named without their bounds). It holds no figures. What belongs in it is settled by the owner's test: can the design still be one of the kind without it?
- **Part B, the designs,** as peers; none is described by what it takes from another. Each has its mission, its limits and sizes, what it has beyond the kind and what it leaves out. What several designs choose alike, without its being what makes the kind (a method of building, a material), is said once, between the kind and the designs.
- **Part C, working material:** the open questions, each marked as the kind's or a design's; what is superseded or withdrawn; the revision record.

The rules that make it traceable. One section, one subject, and small: the delta works by section, so a section of several thousand words flags every statement resting on it whenever a word of it moves. A ruling is said once, where it applies, and not again in a list of rulings. Each statement says its standing (ruled, proposed, thought, a study's figure, a guess) and whose words it is and when. What a statement used to say goes to the revision record and is not left inside it. What is thought or proposed stays with its subject and is not moved out of sight, undefined being a first-class state. A version is a file beside the last; a restructure is a version of its own that changes no ruling and no figure, and is shown to have changed none.

| In the V&S | In the domain or a design |
| --- | --- |
| A capability and what it provides | A module and its `:provides` |
| A kind of part | A part, its envelope `? ? ?` in the domain and given in each design |
| A row of the interfaces | An interface on its own part, and the click that joins two |
| A state | A state |
| A bounded measure; its figure | A `limit` with `?`; its bound in each design |
| A requirement | A `require` |
| A ruled choice | `:chosen` |
| An open question | A `?`, or a connection still considered |
| A section's number | `:rests-on` |

Where this stands: shown on one product. The proa's V&S was moved into this shape on 2026-12-16 (its v0.25 and then v0.26, from v0.24, by whole paragraphs so that nothing could change), reviewed by the design conversation and ruled on by the owner: the domain is named for the kind it is, the folding proa both boats are, and not for every proa; and the new sections take numbers the old version never used, so that a reference written before the move cannot land on the wrong section; its mixed paragraphs are not yet split and its definition of the kind is not yet written. The lathe's is not yet in this shape. The engine does not check a V&S's shape, and `conduct` does not yet tell the AI of it.

**The app** (owner, 2026-12-02: "no UI: intent is verbal", and it is a Claude conversation). The designer talks; the AI edits the brief, has the engine check it and shows the result. The AI's conduct is carried by the engine and fetched by a tool (`conduct`), because a server's instructions do not reach every kind of conversation; the engine says there which build it is and whether it is behind its source. A product's first act is a reading: from its V&S the AI writes the first brief (the capabilities as modules, the assemblies and parts as boxes, the named connections, and alternatives or considered connections where the V&S has not decided), every figure the V&S's, open, or marked as chosen.

### Refinement

A design is refined the way this programme refines software ("How this is built"), with the same roles.

| In the software programme | In a design |
| --- | --- |
| The V&S | The brief |
| The dispatch's scoreboard | The structure: parts, sub-assemblies and what is still `tbd` |
| A session executing a prompt | The AI proposing moves |
| The gate | The board, then the kernel |
| A receipt's open questions | The board's queries |
| The owner's ruling | The designer's decision, written into the brief |

Refinement is closing the board's questions one ruling at a time. A brief with open questions is a valid brief (Law 12); a brief whose frame is open is not.

### Worked example: the Pacific proa's folding beam

The owner's brief for the 8 m boat, as stated on 2026-11-17, in the notation of that date (`let`, `tbd part`, `:envelope`, `instance`, `ground`, `variant`); the lines marked *proposed* had no word then (Q13). The same brief in the words since built is `examples/proa/proa-brief.cad`, which the drawn platform realises; it is kept as the engine's proof. The boat itself has moved on in its own V&S (below), and this example is not revised to follow it.

```
\ Pacific proa: Channel crossings, wave-piercing ends, takes the ground

let length-overall   8000 mm
let deployed-width   5000 mm
let folded-width     2550 mm                  \ so 2450 mm is taken up by the fold

tbd part :as main-hull    :envelope length-overall ? ?        \ a pod each side; width bounded by the fold;
                                              \ below the waterline from displacement
tbd part :as ama          :envelope ? 550 mm ?
tbd part :as beam         :envelope ? ? ?     \ one part, two off, hull side to ama side
tbd part :as board-unit   :envelope ? ? ?     \ sub-assembly, two off: daggerboard with
                                              \ integrated rudder, cassette, crush block
tbd part :as mast         :envelope ? ? ?     \ single, stayed

main-hull instance :as hull      hull ground

\ proposed: ruled choices and guidance
\   hulls and beams: vacuum-bagged GRP, carbon where ruled
\   prefer carbon only where stiffness needs it

\ proposed: what moves, and the states
\   the ama moves on the hull through the beams' fold; linkage tbd (Farrier's is the reference)
variant :as sailing        \ beams deployed and locked, boards down
variant :as folded         \ afloat, the ama in the water
variant :as aground        \ boards raised

\ proposed: requirements
\   overall length  at-most   length-overall      in every state
\   overall width   at-least  deployed-width      sailing
\   overall width   at-most   folded-width        folded
\   the beams fold and deploy while afloat
\   aground: nothing below the hull bottoms
\   a board strike: the crush block yields before the hull shell    (not yet testable)
```

By the rule above this brief is not yet valid: the frame of the whole is closed, the parts' envelopes are open, and they are the first questions. What the board would ask from the brief alone, before anything is drawn:

- Each part's remaining envelope figures. Folded, the hull with its pods and the ama (550 mm) less the ama's overlap under the pod must sum to no more than 2550 mm; that one sum bounds the pods, the hull body and the folding span together.
- The linkage must take up all 2450 mm on one side (a trimaran shares it between two floats).
- Where the ama sits when folded, and whether it is still afloat at that attitude.
- What holds the beam when deployed: a hinge alone leaves a freedom.
- The travel the cassettes need for the boards to clear the hull bottoms.

One refinement step, as it was done (T8.4, receipt cad-core-038). The owner ruled a jointed beam with two vertical pins. The fold joint was drawn from the brief as two interleaved knuckles, a hinge pin and a lock pin, in eleven derived words and no new base word. The board reads joints one pair of parts at a time, so the hinge is the two knuckles mated axis on axis and leaf on leaf, and the pins are checked as consistent with it; the lock is the two pin holes mated as a pattern, which holds the turn at 0. Two variants carry the states: sailing, where the halves do not move on each other, and folding, with one turn of 0 to 180 degrees, swept clear. Built from one source on FreeCAD and on Fusion with every status equal, and recorded as a third corpus (cad-core-038-R1).

The hull's shape stays an envelope until the draughting set can say a hull; that is a named gap (Coverage: splines, loft). The proa's V&S is its own file, `docs/eop/EOP-VS-PROA-001_v0.NN.md` at its latest version, as the toolroom lathe's is: the boat is refined there, and this document changes only when the method does. `EOP-VS-PROA-001_v0.19.md` is kept beside it, because the 8 m brief and the drawn platform rest on it. The live brief is `briefs/proa.cad`, which no test or gate reads.

### Where the knowledge lives

Ruled 2026-11-17 (owner: the AI is trained to know what a blind threaded hole means and how it is drawn; the lexicon between the brief and the draughtsman's instructions "is the key to this approach working").

**The requirement.** What a draughtsman knows about a feature (for a blind threaded hole: the tapping drill for the thread, the extra depth for the tap's lead, the chamfer, the engagement the material needs, the wall left beneath, the callout) has to be applied the same way in every design and on every kernel. If the AI supplies it afresh each time, it is re-derived on every use, can differ between sessions, and nothing checks it.

**So the knowledge lives in the word.** A draughting word is named for its purpose (`tapped-hole`, `keyway`, `knuckle`), not its shape, and carries three things: the standards data it needs (the thread table, as fits already carry ISO 286), the instructions it expands to, and the checks that belong to it (edge distance, wall thickness, engagement). The AI's knowledge is spent once, when the word is written and ruled; after that the AI chooses the word and gives it its values, and the engine applies it.

**Where this stands** (T8.4, cad-core-038). The fold joint was drawn correctly in eleven derived words, and every one is named by shape (`flat-plate`, `pin-boss`, `bore-circles`). What a knuckle joint is stayed in the session and in the brief's prose, so the next design gains nothing from it. Three things are missing before a word can hold such knowledge: purpose-named words beyond the few in `shop.cad`; standards tables behind a word, and arithmetic so one size can follow from another (a `let` cannot yet do either); and checks attached to a word.

**Domain packs.** Each trade has its own draughting vocabulary: mechanical engineering, marine, joinery, building, and others. They share the instruction set and the common words (holes, fasteners, fits) and differ in their words, their standards, their checks and the kinds of requirement a brief states. Some also need geometry the instruction set does not yet say: a hull needs lofted surfaces. A pack is not trained into a model; it is built up and kept as source:

1. The AI drafts a word from what it knows and the standard it cites.
2. The word lands only with a design that uses it, and its checks are tested red then green.
3. The register proposes words from sequences that recur across designs.
4. Someone competent in the trade rules each word. This is the scarce step: the AI is broad and quick at drafting, and its figures in a specialist field are not to be trusted unruled.

This programme's pack is mechanical. The proa begins a marine one, of which only the metal fittings can be said today.

**Choosing the process is choosing the vocabulary** (owner, 2026-11-17: fabrication, machining, additive and assembly are domains "a designer of something implicitly chooses", and the choice "needs to map into the DSL", as in an IDE: "select your target language, then code"). The choice is made per part, because one design mixes them: on the proa the hull is laminated and the fittings are metal. It is stated once, at the head of the part, and does three things: it brings that process's words into scope; it makes a word from another process an error in that part; and it turns on that process's checks (for machining: tool access, inside corner radii, least wall; for additive: overhang, least feature, build volume; for fabrication: stock thicknesses, bend radii, weld access). How parts are joined (bolted, welded, bonded, pressed) is the same kind of choice, made at the assembly. Changing the process changes the part's draughting and leaves the brief as it was. Today `library` brings a file's words into scope by name and is the mechanism this grows from; refusing out-of-process words and process checks do not exist yet.

### What exists and what is proposed

**Exists and is used above:** `tbd` parts with envelopes, `?` unknowns and the query list (Law 12), `let`, `variant`, `instance`, `ground`, `mate`, mobility, interference at rest and swept, mass, and derived words through `library`. Since 2026-12-02 the brief's words also exist (the `brief` pack: `brief`, `define`, `limit`, `require`, `connect`, `prefer`, `choose`, `realise`), checked and drawn with no kernel.

**Proposed, and not in the lexicon:** `require` judged on a drawn design, and the conditions it does not yet have (a waterline, a keep-clear zone, a capacity); a part's material and process, guidance and load cases as statements of the brief; a draughting pack per manufacturing process (Q14); the handling of requirements that need loads (Q15); and the known unknown (Q16): a connection that stands by itself, placed on its host whatever is behind it, and a space an unknown part reserves, with the further findings of the proa's first run ("The design brief"). A word lands only by ruling at a dispatch item and only with a design that uses it; a word nothing draws is a liability.

**T8's intent (owner, 2026-11-17, stated "as written"):** the proa's folding beam taken from its brief to drawn parts through the three levels, on two kernels. Where that stands at v0.3: met for the 8 m boat through two of the three levels. The brief and the instruction set are joined by `realise`, on two kernels; the draughting set between them is a few derived words and not yet a pack (Q14).

## Vision

**The owner's statement of the value (2026-10-26):** "A draughtsman understands — grasps — the designer's assembly and the parts within it; then and only then does the drawing start. That is the value AI brings here, over running chains of functions." The hierarchy is intent → structure → parts → legal moves: the intent (the design's brief) constrains the structure (the mate tree, grounded, its datum stack and load paths); the structure decides which parts exist; a part's history and exposed interfaces decide which words are legal on it; the drawing is the last move and is legal only because every move above it was. The board does the grasping before a kernel call is made; a refusal at the structure is where the lexicon would be *wrong*, a refusal at a part where it is merely short. The lexicon is small for the same reason a draughtsman's moves are few: complete knowledge of when each is legal, not more functions.

**The owner's statement of the intent (2026-12-15):** "CAD is the LLM understanding HIL intent, and translating it into an executable draughted CAD file" (HIL: the human in the loop, the designer). And of a product's master V&S: it is "designed to support change (of direction) and refinement, and to enable AI to fully add its value". The requirement this answers: a design's intent moves, most of all in the early turns, and an AI's help is worth little if every change means stating the design to it again. So the thinking is left free and the landing is not: "free thinking, unconstrained, and funnelling it to draughting". A conversation may explore and change direction as it likes; what it decides lands as statements in a small vocabulary that an engine judges, each resting on the section of the V&S it answers, and each level down (the brief, the draughting set, the instruction set) narrows what can be said until a kernel builds it. What the framework is for is "the continuous linked auditable change that it supports, not a succession of prompt 'engineering'": the conversation can be thrown away, because what it decided is held in the V&S and in the source; a change at the top is followed down to the parts it touches, and a part is followed back up to the words that asked for it. Of where this stands beside other work, the owner the same day: "the idea is not new, but the execution and alignment with the LLM", "like the software workflow, I believe is novel". What is not yet shown of it is listed under "Not yet evidenced".

A part, an assembly and its drawings are a source file in a git repo. The file is checked, built and inspected from Zed, by Adam or by an agent, through an MCP server that is the DSL runtime. A CAD kernel is the compile target (FreeCAD on OCCT and Fusion on ShapeManager today; OCCT in-process is the direction): it produces the native document, STEP, STL and drawing output, and its application is opened only to look or to hand-finish.

What that means day to day:

- **Edit, don't drive.** Change intent by editing the source; never by mutating a live CAD session. History is git history.
- **Check before build.** Name resolution, units, references and sketch DoF are verified in Rust before a kernel runs.
- **Build is reproducible.** The same source always yields the same document; every build reports facts (solve state, feature health, volume, bounding box) that tests assert on.
- **The agent learns the language from the runtime.** The lexicon is discoverable through MCP, with signatures and examples, so no prompt has to teach it.
- **One vocabulary for mechanical design.** Every part, assembly and drawing capability is reachable through a lexicon word; where no word exists yet, the gap is explicit, not a silent drop to hand-written Python.

## Architectural laws

These hold across every tranche; a design that breaks one needs an explicit ruling. Laws 1–7 were written against FreeCAD, the first kernel; where they name it, read "the kernel in use" (Law 13 governs, and T5 built the same source on Fusion).

1. **Source is truth.** The DSL file owns design intent. FreeCAD documents are build outputs and are never edited to change intent.
2. **The runtime is Rust.** Parsing, checking, lowering, scheduling and reporting are Rust, all safe code, designed to test.
3. **The substrate is dumb.** Emitted Python only creates objects, sets properties, recomputes and reports. No logic, branching or computation lives in it. Every number it carries is a source token or a recorded kernel fact carried through the board as a reference and turned into a value at lowering (amended 2026-10-20 on receipt cad-ref-001).
4. **Lower to the document model.** The contract with FreeCAD is its object model: type names, properties, links and recompute. That is the stable seam; GUI commands and workbench helper scripts are not.
5. **Check before execute.** Every error that can be found without FreeCAD is found without FreeCAD, with a source span.
6. **Facts, not trust.** Every build returns a structured report; nothing is assumed to have worked.
7. **Own what FreeCAD does in Python.** Where FreeCAD's own implementation is Python behaviour (assembly joints first), the runtime does that job in Rust and lowers the result to native objects.
8. **Explicit gaps.** A capability with no lexicon word is reported as unsupported; a raw escape hatch exists but is marked, counted and visible in review.
9. **Ledgers are invariants.** The Euler–Poincaré balance, sketch DoF and assembly DoF are checked after every step; a step that unbalances a ledger is rejected before the oracle is asked.
10. **Identity is explicit.** Every reference resolution yields Resolved, Ambiguous or Lost as a first-class result. A silent re-bind to different topology is a defect, never a fallback.

**Law 11. The runtime is a stack machine** (ruled 2026-10-19). Words consume and produce typed values on the stack; named values are per-word operands, never ambient state; the board is the machine's only memory, changed only by a word's declared effect. The checker is the same machine run over types; the executor is the same machine with the oracle attached. A context word, mode flag or implicit current object is a breach. Departures need a ruling with a very good reason.

**Law 12. Incompleteness is a valid state** (ruled 2026-10-20). A missing dimension, feature, part or sub-assembly is a typed hole, and a drawing with holes is a valid drawing: `?` is a typed unknown wherever a value goes, carried by symbolic execution as an unknown of the right kind; `tbd` is a part or sub-assembly placeholder that declares its interfaces and nothing else, so layout and mating proceed against it; `Pending(query)` is a fourth resolution state, an open question rather than an error, and still explicit (Law 10); `check` reports the query list, `build` builds what is determined, stubs the rest and says so, `legal_moves` works throughout; the ledgers balance over what exists, and an unknown is a gap counted, never a guess.

A hole on the board is a **query**: the node that holds it, what is missing, the kind that fills it, a literal template or the words that would fill it, the later steps it blocks, and `holds_while`, the bound within which a carried prediction holds (a through hole stays strictly inside; a blind cut short of the far face), since carry is class-bounded (cad-ref-007). `check` lists queries and shows each as an information diagnostic at its span; `build` builds the determined prefix and reports `Partial`; `legal_moves` inside a hole returns its fills (ruled 2026-10-20 on receipt cad-ref-004).

**Law 13. The lexicon is substrate-independent** (ruled 2026-10-20). Source files and the lexicon never name FreeCAD, its object types, properties or Python; FreeCAD appears only in `cad-document` (the typed document model, a crate of its own since cad-core-076 and 077, 2026-12-16; it was in `cad-lower`), in `cad-lower` (the lowering to that model) and in `cad-freecad` (emitter and executor), and a breaking change in FreeCAD is absorbed there: the mappings move, the words do not (the rule-8 scan enforces the mechanical half). API changes are fully absorbed; behavioural changes in the kernel are detected, not absorbed: the runbook carries the kernel version, `build` compares prediction with fact, and a substrate upgrade shows up as mismatches to re-rule, never as silent drift. `examples/*.cad` with their recorded facts are the conformance suite for a version bump, run at a tranche exit.

**Law 14. The board never rules on what it cannot decide** (ruled 2026-10-22). Every move is one of three: provably legal at the intent tier (types, references, ledgers), provably illegal (a ledger unbalances, a reference is Lost, a mate over-constrains), or undecidable by rules (whether a fillet survives, a boolean on coincident faces, a cut crossing a footprint). The third class is never silently allowed or refused: it is named (`NeedsRehearsal`, `Pending`), counted in every build report (`settled`), and asked of the oracle, whose answer is a fact. The board is sound where it rules and honest where it cannot; it is not watertight over all states, and no board over a geometry kernel can be. The measure of the board at scale is therefore liveness, not soundness: the undecided fraction of moves and its cost in kernel calls, both bounded and both reported (the liveness ledger, T4 entry gate). **The default for the undecidable is optimistic: allow and verify, never allow and assume** (ruled 2026-10-22 on receipt cad-asm-007). A move the rules cannot decide is legal, marked, and asked of the kernel; the loop is transactional, so a refutation never half-updates the board, and per-feature validity names the step. The kernel does not always fail gracefully (it recomputes an invalid solid and reports it up to date), so read-back checks validity and solid count: the tip every round, each feature once per content hash (an unchanged shape is never re-checked), and every feature in full only when the tip is invalid, in a round that places the failing step (amended 2026-10-22 on receipt cad-core-000: OCCT's check is n³ on a face with many holes). Optimistic at check, paranoid at read-back. Refusal at check is reserved for what the ledgers and the reference type prove illegal.

### Substrate change detection

Law 13 is made mechanical by three detectors, one per level at which the substrate can move; none of them absorbs a change, each stops and names the row (ruled 2026-10-20).

| Level | What moves | Detector | Reports in |
| --- | --- | --- | --- |
| Source recipe | A property renamed, a new mandatory field, a changed edge-naming scheme in the GUI command that defines how an object is built (`CommandCreateDims.cpp`, the PartDesign and Sketcher command files) | `scripts/substrate-map.py` extracts, per lowering target, the type name and property set found in the pinned FreeCAD source and hashes the recipe; on a version bump it re-runs against the new commit and diffs | Appendix A, a recipe-hash column; changed rows marked |
| Runtime schema | What the installed binary exposes: `PropertiesList` and property types for every type the lowering creates (Q3's introspection) | A probe `cad-freecad` runs once per FreeCAD version and caches; `build` refuses with `SubstrateDrift` when the live schema differs from the pinned one for a type the design touches | The `build` report header: FreeCAD version, OCCT version, schema hash, drift list |
| Behaviour | Kernel results: Euler counts, volumes, solve states, placements, dimension values | `examples/*.cad` as the conformance suite: every example re-run, prediction against fact, outputs byte-stable once timestamps are stripped | A conformance report per version pair: predicted, settled, contradicted per feature |

Drift at any level is ruled, never patched silently: either a mapping moves in `cad-lower` or `cad-freecad` (the word is unchanged) or a kernel behaviour has changed and the V&S records it. The version pin is in every runbook because a runbook's facts are facts only against a named substrate. The first conformance run is FreeCAD 26.3 against 1.1.4 at the T2 exit.

**What "the same document" means.** FreeCAD makes two things afresh each run that are not timestamps: the document's `Uid` (a random UUID) and every object's id (a process starts its counter at a random number, and the ids reach the element map's tags, its numbered lines and each object's `id="…"`). Byte stability is therefore asserted on the `.FCStd`'s entries read one by one (so the zip's own timestamps drop out), with timestamps and the `Uid` stripped and each id renumbered as its object's place in the document; a DXF is compared byte for byte. A design that differs (a 60 mm cube) must fail the comparison (recorded 2026-10-20 on receipt cad-ref-005). The element map also writes the hex width of a nested id after its tag (`:H<id>:<len>`); it is renumbered with the id (cad-ref-007). A cross-document link's `<XLink … stamp="…">` is the linked document's modification time and is stripped as a timestamp (cad-asm-001). A PDF from the GUI renderer carries Qt's per-run fields (info and XMP dates, XMP DocumentID, trailer `/ID`); the conformance runner masks them and compares the rest (cad-asm-004). After a two-round build FreeCAD leaves `.FCBak` copies of the first round; headless runs set the backup preference off (ruled 2026-10-22). The checker lays out at most 4,096 pattern copies; above that the kernel settles the pattern (ruled 2026-10-21). OCCT's STEP writer numbers each `NEXT_ASSEMBLY_USAGE_OCCURRENCE` from a counter the process keeps across exports, so a persistent worker's ids run on; they are masked as timestamps are (cad-core-011). The recipe detector carries two hashes per lowering target: the set hash over the properties the lowering sets, whose drift stops a build, and the chain hash over every property declared along the type's class chain, whose drift is reported only.

### Snapshot and intent

A CAD file is a **snapshot**: realised state at a version, with no intent in it (no names, no interfaces, no choice points, no `?`; references are face indices; properties are a bag). The DSL is the **runbook**: intent-bearing moves that take one snapshot to the next. A design is a snapshot plus the moves applied to it, content-hashed; "source is truth" (Law 1) is the special case where the starting snapshot is empty (ruled 2026-10-23).

So the lexicon is intent-based draughting of a snapshot toward the designer's end state, and most real work starts from someone's existing model, not a blank sheet. **Brownfield:** adopt the file (import; outline it; name what matters), then apply moves against it; the result is a new snapshot and the runbook that produced it. Only the changes are intent, which is all anyone ever had intent about; the ledgers take the snapshot's counts as the opening balance. **Greenfield:** the same with an empty snapshot. **The GUI round trip:** two snapshots, the one we built and the one a user saved after dragging a hole, differ; the difference is read as a proposed move, offered to the designer, and the source is what changes. The file is never truth for intent; it is truth for the state at a version.

The snapshot is read three ways, none of which crosses the boundary: as a second, independent fact source beside the Python report (the `.brp` files are OCCT's documented BRep format; the STEP export is ISO 10303-21, kernel-neutral, readable in Rust), so a lying or drifting transport is caught; as the realised-tier reader for any kernel that can export STEP, which makes a second substrate an emitter plus an exporter rather than a report protocol inside its process (the enabler for T5); and as the diff input for the round trip above. Validity stays the kernel's.

This is the CA shape: a position is a snapshot of holdings, an event is a move, and the board makes the move legal against the position. State is a snapshot, intent is a move, the board decides legality; the outline is the snapshot read as a tree and the runbook is the difference between two outlines with the reasons attached.

## Layered architecture

Zed (Adam and the agent) edits DSL source in git and calls the MCP server (`vocabulary`, `check`, `build`, `inspect`, `render`, `export`, `legal_moves`). The MCP server fronts the DSL runtime (Rust, safe code): parser → checker → lowering → executor. The executor emits lowered ops over the dumb Python transport (create objects, set properties, recompute, report) into the FreeCAD document model (the C++ bus: objects, properties, links, dependency graph, recompute, undo), which drives the C++ capability units (Sketcher, PartDesign, Part/OCCT, TechDraw, App::Link) and yields outputs (.FCStd, STEP, STL, TechDraw PDF and SVG). Facts flow back up the same path.

Everything above the Python transport is Rust and testable without FreeCAD; everything below it is FreeCAD's native C++. Builds flow down as lowered operations and come back up as facts the runtime asserts on.

## Lexicon model

The lexicon is a set of typed words. Each word has a signature (inputs, outputs, units), a check rule, and a lowering to kernel operations. **Base words are the instruction set** (level 3 of "Design intent"): each lowers through `cad-lower`. **Derived words** are defined in the DSL from other words and carry no lowering of their own; the draughting set (level 2) is made of them. Appendix F is the generated list; this table is its packs.

| Pack | Words (87, Appendix F) | Notes |
| --- | --- | --- |
| sketch (13) | `xy`, `sketch`, `end-sketch`, `rect`, `circle`, `line`, `arc`, `origin`, `at`; turned profiles: `shoulder`, `journal`, `taper`, `relief` | Degrees of freedom accounted in Rust |
| feature (12) | `pad`, `pocket`, `revolve`, `groove`, `through`, `to-depth`, `linear`, `polar`, `fillet`, `chamfer`, `import`, `density` | Ordered feature history per part |
| datum (2) | `plane-at`, `mid-plane` | |
| reference (26) | `top-of`, `bottom-of`, `sides-of`, `front-of`, `back-of`, `left-of`, `right-of`, `walls-of`, `floor-of`, `edges-of`, `vertical`, `horizontal`, `around`, `centre-of`, `face-of`, `faces-of`, `between`, `nearest`, `largest`, `smallest`, `from`, `cylinders`, `planes`, `of-diameter`, `adopt`, `union` | Names resolved in Rust, never by index (Law 10) |
| interface (1) | `expose` | Kinds, nominal sizes and ISO 286 fits |
| assembly (12) | `tbd`, `part`, `instance`, `place`, `variant`, `frame-at`, `interface`, `mate`, `pressed`, `ground`, `bom`, `assembly` | Mating solved by the runtime (Law 7) |
| drawing (11) | `sheet`, `views`, `section-view`, `dimension`, `balloon`, `bom-table`, `finish`, `datum-mark`, `note`, `options-table`, `export` | References the model by name |
| library (2) | `library`, `let` | Definitions and named values shared across files |
| brief (8) | `brief`, `define`, `limit`, `require`, `connect`, `prefer`, `choose`, `realise` | The design brief (level 1): verb, subject, named values. A limit has a verdict, and so has a requirement: a condition judged from the boxes with no kernel (`:locked-to`, read from the connections in the state, a loop not yet testable; `:clear-of`, with `:by` for a least gap; `:bears-on`), met, not met with what was found and by how much, or not yet testable; one that needs loads or a trial (`:needs`, with what is required in `:says`) is recorded and reads not yet testable, never met; the tree, its modules, connections and alternatives are checked and drawn with no kernel, and the check says where the design stands, what each statement rests on, and the delta against another version of the product's V&S. A `connect` is the interface: its specification (what it joins, its own box, what it allows) on the line that makes it, its position (`:on`, `:from`, `:at`) there or on a line of its own on the connection's path, in every state or `:when` one; a stated interface is placed on its host whatever is behind it, its box standing with the part that brings it, turned with it (Q16, ruled 2026-12-15; cad-core-068). `brief` and `realise` are written in a drawn design: the first brings a brief in, the second says which path an instance realises. |

Not said, and named as such in the Coverage table: splines, sweep, loft, shell, draft, mirror; combining solids (`fuse`, `cut`, `common` were removed at T8.0 because no part of either corpus used them, and return with the first part that does). Machining, FEM, BIM and mesh work are out of scope (Scope).

Derived words are where the vocabulary grows: `bearing-seat`, `dovetail`, `t-slot` are defined once and reused. The surface syntax is concatenative (Q1, ruled 2026-10-19).

### Vocabulary discipline

Concatenative languages go write-only for three reasons; each has a countermeasure that is a rule of the lexicon, not advice.

| Failure | Rule |
| --- | --- |
| Stack effects are comments that drift | The contract is the signature. The checker verifies a word's declared effect against its use; a misdescribed word fails `check`. |
| Stack juggling (`swap rot over dup`) | No shuffling words in the base lexicon. A word taking more than two heterogeneous inputs takes named values (`:length 10 mm`), so a line reads left to right; like-unit groups (w h; x y) may stay positional (amended 2026-10-19 on receipt cad-vocab-001). No context words: everything a word consumes is on the stack or named. |
| Bare numbers | A literal carries its unit (`10 mm`, `5 deg`, `Ø20`); a bare number is an error. |
| Kernel-named verbs (`extrude-cut`) | Words are named for the drawing-office action: `bore`, `journal`, `shoulder`, `chamfer`. Test: a line that cannot be said aloud to a machinist is misnamed. |
| Long definitions | A word longer than about seven words is factored. |
| Undocumented words | Signature, one-line gloss and one example are mandatory; the reader refuses a definition without them, and `vocabulary` serves them. |

A definition may take **named values** (`:centre point2`, `:dia diameter`, `:depth length`), written by the caller after the word as for a base word; in the body a value stands where its key is written and is passed on by name; each is checked at the call (missing, unknown, wrongly typed); a key may not be a word; under rule 11 named values are not inputs, and `vocabulary` serves them in the signature (cad-core-005). A part whose name is a label in its own file is refused at check (C0084): the part's scope and its nodes' scope must not collide.

The target reading is drawing-office speech, which is already a concatenative vocabulary: `face, centre, drill, bore to 20 H7, chamfer 1 by 45`.

**How the lexicon is expected to grow** (owner, 2026-12-16: "I would expect the vocab to expand: as we cover new domains they will have specialist draughting functions, and we only have a few domains; I would then expect it to taper off"). The brief's words stay few: interfaces, the match and domains (2026-12-15 and 16) added none, being carried by `define` and `connect` taking new values. Growth is in the draughting set, a pack for each new kind of thing, and it steps up once for a kind and then levels, the second design of a kind using the first one's words.

**What draughting sessions found the lexicon does** (2026-10 and 2026-11, on the lathe and the proa's socket; recorded as found, and each to be tried before it is relied on). A definition's seven-word limit counts `:as` labels and sketch names as words, so a turned profile is factored into outline, then profile, then feature. A circle named inside a derived word's sketch cannot be referred to in that word: pattern the pocket instead. Two coaxial cones of one angle in one part are ambiguous to `face-of`; they are picked with `faces-of`. A part's name in an assembly may not equal a solid's `:as` name in its own file. A `pressed` instance cannot be placed by hand, and a lone cylinder mate keeps the child's own position along the axis, so such a part is drawn where it stands. `place :at` is in the assembly's frame; `:travel` is along the freedom in the parent's frame; an instance whose mates would turn it refuses `:at`, so a part that must sit by translation alone is drawn in the frame it lands in. A part file refuses `variant`; a variant's name may not equal a `let`; and every variant builds every part file the design names, used or not, so each new part adds kernel calls to every variant.

### Stack value types

The values on the stack are the board's layer 0 and 1 kinds (Length, Angle, Ratio, Diameter as a tagged Length; Point2, Point3, Direction, Axis, Plane, Placement), handles to board nodes (Sketch, Solid), reference sets (Faces, Edges) and operand kinds (Terminator; Count with unit `off`; Axis, a named operand of `polar :about` (the stack word `axis-through` was removed at T8.0); Corner, InterfaceKind, Fit and Size, named-value only; Interface, Part and Instance, board-node handles, Part being made or `tbd`; Point3, Rotation and Envelope, named-value only) (extended 2026-10-20 and 2026-10-21 on receipts cad-ref-002, cad-ref-003, cad-ref-004 and cad-asm-001). A word may declare several alternative input sets (`expose` takes a site of faces, of edges, or a `tbd` part). A named value may be declared `:optional`; `vocabulary` serves it marked. Datums and interfaces take `:as` like features; `expose` requires it. A compound value is one stack item, built by a constructor word and consumed as a unit (`12 mm 10 mm at` yields a Point2; `origin` is a Point2; `circle` is `( point2 diameter -- )`). A word's name operand and named values follow the word and belong to it (the FORTH parsing-word convention); nothing is carried forward (ruled 2026-10-19 on receipt cad-vocab-001-R2). Nothing on the stack is untyped; the checker verifies kinds, and reads numbers only for profile containment (holes strictly inside an outline), which the Euler delta depends on (amended 2026-10-19 on receipt cad-vocab-002). Vectors as arguments are everywhere in CAD, so this keeps stack depth shallow and words readable (ruled 2026-10-19).

## Substrate findings

FreeCAD's inter-module bus is C++, and its capability units are mostly clean C++; Python is the loader, the GUI command journal, and in a few places the implementation. Findings are from FreeCAD `main` at commit `871850d` (19 Oct 2026) and FreeCAD 1.1.4 on Adam's Mac.

| Area | App-layer files calling into Python | What that means for lowering |
| --- | --- | --- |
| Core App (document, properties, recompute, undo, signals) | n/a (native) | The real bus; the lowering target |
| Sketcher | 0 of 21 | Clean; lower directly |
| PartDesign | 1 of 42 | Clean; one datum helper takes the GIL |
| Part / OCCT wrapper | 3 of 96 | Clean |
| TechDraw | 9 of 68 | Mostly clean; leader, dimension-helper and cleanup paths build Python strings internally |
| Assembly | 2 of 6, joints are Python objects | Solver only sees joints whose Python proxy has `setJointConnectors`; avoid |

Three further constraints shape the runtime:

- **No Python-free host.** Every module registers its C++ types inside its Python module-init, and `App::Application` starts the interpreter. Any C++ extension still runs inside CPython.
- **No SDK or stable ABI.** Headers are not installed and the Mac bundle ships only libraries. A C++ plugin means a source build pinned to one FreeCAD version.
- **GUI commands are a Python journal.** PartDesign, Sketcher and TechDraw GUI commands emit Python strings (about 240, 64 and 255 call sites). That layer sits above the document model and is not a target.

Conclusion: the runtime lowers to the document model, using Python purely as transport for create, set, recompute and report.

### Fusion (ShapeManager) — findings (T5.4, cad-core-034-R2, 2026-10-31)

Fusion 2706.1.17 on Adam's Mac (measured there; held on 2707.1.23, cad-core-064, 2026-12-14), through the `cad-transport` add-in (a symlink in Fusion's AddIns folder to `substrate/fusion/cad-transport/`; the port file beside it in the repository). Measured, not read:

- **`BRepBody.isValid` is reference liveness, not geometry** — Fusion's own line: "Indicates if this object is still valid, i.e. hasn't been deleted or some other action done to invalidate the reference." It stayed True on a self-intersecting prism (hand-written STEP; volume ≈ 0 where the solid holds 2 cm³), on two boxes sharing one edge (V−E+F = 3 on one shell), on a height-0 box (`isSolid` False, shell open), and on a body removed with `removeFeatures`. **Ruled: the T5 row's "`isValid` as the validity read" is withdrawn.** On Fusion, validity is the board's own reads — `isSolid` and closed shells, the Euler ledger, volume against the prediction, `cad-inspect` on the tip's STEP; `Validity::RegenerationOnly` stands; `isValid` is at most "the reference still points at something", and not reliably that.
- **Feature health never left 0** in the probes; a fillet edited to a 50 cm radius on a 2 cm block was reported healthy. `FeatureHealth` is an open row until a build produces an Error; not forced.
- **Fusion updates itself** (2704.1.36 → 2706.1.17 across one reboot). A substrate that moves under the corpus shows up as kernel differences if nothing stops it: **ruled — the T5.5 conformance run refuses a Fusion version with no facts record** (`conformance/fusion-<version>.facts`); a new version is adopted by a recorded run, named, never by drift. The FreeCAD rule ("Substrate change detection", above) is the same rule.
- **The two-state revolve is FreeCAD's, not ShapeManager's** (cad-core-035-R6): the turned profile with a slanted line that came out in one of two states under load on FreeCAD (1 in 6; pinned at the emitter) built 24 of 24 identical on Fusion, 12 under full load — one profile, one machine, stated.
- **`carved` marks differ by source, not by kernel (cad-core-035-R7):** on OCCT the marks come from FreeCAD's element history, which under-marks a groove's walls (two of five on a bore with a cone, six of ten on a keyed pulley); on Fusion they are derived from the shapes before and after each step and are complete. No word reads the difference today (words select faces by name); a word that selects "the carved faces" would, and the OCCT path would then need the same derivation.
- **Fusion keeps no element history** (its script says so per step); face identity on Fusion is by geometry alone, per step, `Ambiguous`/`Lost` typed; `headstock-housing` resolved all ten interfaces that way (cad-core-034-R8). **Trap, cause found (cad-core-035-R6):** Fusion refuses a second distance dimension from the sketch's origin, in the same direction, to a point whose measured distance equals an earlier one's, at the moment the dimension is made (`VCS_SKETCH_OVER_CONSTRAINTS`), whatever value it is then given — measured in isolation, seven probes: equal values in opposite directions, equal diameters, and dimensions between the shapes' own ends are all accepted; only shared-origin equal distances refuse. The emitter draws the later point 0.01 mm away and lets the dimension bring it home; the several-circles sketch still takes the placed route. **And (cad-core-035-R8):** two fixed points made coincident over-constrain a sketch; a line that starts where an earlier one ends must take that end's point, the closing line joined to the first, only free ends fixed (circle centres fixed, diameters dimensioned, the word's offsets not carried — `fully_constrained=True` partly reflects the fixing). Placed sketches stay fixed rather than dimensioned through T5.4 (ruled): the source is the truth, the board holds the DoF ledger.
- **Trap with a stated unknown (cad-core-035-R3):** after a chamfer, a through-all cut raises `No target body found` though the body is present and solid; the emitter now names the body on every cut; the cause inside Fusion is not known. **Profile terms are rows until checked across designs:** the bevel's seam term on a circular rim (`(0,−2,0,+2,0,0)` — a conical face, periodic, one seam in OCCT, none in ShapeManager) was fitted from one design's mismatch; T5.5 checks every term against the generated designs on the recorded Fusion version.
- **The add-in's timeout answers in time** (cad-core-036-R1: a 6 s script at a 2 s limit answered `Timeout` at 2.07 s; the next request normal). **Open limit:** a script stuck inside a native Fusion call holds Python's GIL, and the add-in cannot answer it; only the worker's own clock (the request's timeout + 30 s) fires then, and the add-in is left to Fusion. Not observed; stated. **The whole machine on ShapeManager:** `toolroom-lathe-made` builds `Partial` as on OCCT, volume equal, 3910 s over 682 requests before part reuse across variants (ruled at -R1).
- **ShapeManager refuses a cut exactly tangent to an existing wall** (`ASM_WIRE_SELF_INTERSECTS2`; gen-10: a Ø20 hole tangent to a notch's wall — Ø19 and Ø21 build on both kernels, Ø20 builds on OCCT only). A kernel difference, catalogued; not nudged, not refused by the board (cad-core-036-R4). **Fusion pads along its sketch's normal, OCCT along the frame's:** a frame whose normal runs negative along its principal axis must set the extent direction, else the boss pads into the body and a Join merges it into nothing (R4's stated limit was the cause of six census failures). **A sub-assembly's script read back from a file is a channel hazard:** travel ends built into the same directory overwrote `sent.py`, and the parent read the last one — two nested distances wrong by 2 and 5.6 mm, found by hand arithmetic; later scripts are now named `sent-<name>.py`.
- **Fusion's box of a part turned off a right angle is looser than OCCT's** (cad-core-041): a stay on its diagonal, a knuckle at 45° or 135°. The volumes agree. The shared-facts test lists the eight rows exactly; no tolerance was widened.
- The Autodesk Fusion MCP connector exists on the Mac. It is not the transport (ruled 2026-10-31): read-only lookups through it (a documentation query, "is a document open") are allowed and said; no fact measured through it enters a receipt or a facts file.

### Direction: a kernel-direct substrate (OCCT in-process, in Rust) — owner's intent, 2026-10-31

**The key pivot (owner, 2026-11-01):** "the DSL intent-to-execution workbook / REPL makes this viable, where traditional UI-directed CAD does not — this is the key pivot." A kernel without a UI was always *possible* (OCCT has been a library for thirty years) and never *viable*, because the only way to drive a kernel was a human at a viewport, and a human at a viewport needs the application around the kernel — the document model, the sketcher UI, the feature tree, the drawing office, the scene graph; every wrapper this programme has measured as cost and as the source of every lie (`isValid`, the two-state revolve, the progress meter). The loop replaces the human at the viewport: the DSL is the function library, intent is divined into a plan, the REPL validates the plan against the board's ledgers before anything is built, the runtime executes it a step at a time, the snapshot is read back and rendered. Once the human at the viewport is replaced, the application has nothing left to do, and the kernel — one C++ library, pinned by hash, behind one worker — becomes what the Intent said it should be: a commodity, "pick the best one". The pivot is not a better CAD UI; it is that the workbook makes the UI unnecessary. **"No cruft"** (owner, the same day): everything measured as cost in T5 sat in a wrapper; the kernel was never the slow part and never the part that lied.

**The owner's words:** "it would be interesting to see if we could use Parasolid as the DSL runtime — that would be really cool"; on learning Parasolid is Siemens' and licensed to OEMs only: "update the V&S with intentions to port OCCT — research this while the Fusion tranches are running — see what the gaps are."

**Correction, 2026-11-17.** Fusion's kernel is Autodesk's ShapeManager, which Autodesk built from ACIS code; its own error codes carry the name (`ASM_…`) and its cache files are `.smt`. Until this date the programme's documents and comments called it Parasolid, which was the sandbox's error. Every measurement stands: the profile, the facts and the findings are what Fusion did. The owner's words above are kept as they were said, when the wrong name was in use.

**The owner's picture of the end state (2026-10-31):** "what's missing is OCCT — zero UI. But the DSL is the function library; all we need is the file inspector and a renderer to show snaps to the designer. So all actions are intentions to the AI: REPL, runbook, compile and execute; the CAD file re-rendered into a viewport; feedback to the designer." Read against the Vision above: the draughtsman is the AI, the lexicon is its instrument, `cad-inspect` is how it reads the board, the renderer is how the designer sees the board, and the kernel is the only thing under them that is not ours — a dependency, not an application. There is no CAD UI in the loop because there is no human draughting; the designer states intent and judges snapshots.

**The loop (owner, 2026-10-31):** "OCCT the target engine; inspect and render to feed back to the designer; designer intent to the AI / Sage — Sage plans the moves, the REPL validates them, then the DSL runtime runs them; step; new snapshot; render feedback to the designer; loop until done." Each role has one owner: the designer states intent and judges the rendered snapshot; Sage (the AI draughtsman) plans legal moves against the board; the REPL validates a plan against the ledgers before anything is built; the DSL runtime executes the validated plan on the kernel, one step at a time; `cad-inspect` reads the new snapshot from the STEP — the same statement of the solid from any kernel, which is why the game board is kernel-independent; the renderer shows it. The kernel is the only part that is not ours, and the file standard is what keeps it replaceable.

**What it is.** The applications are many; the kernels are four (Parasolid — Siemens; ACIS/ShapeManager — Spatial/Autodesk; CGM — Dassault; OCCT — open). Parasolid is not available outside an OEM licence. Fusion's kernel is Autodesk's ShapeManager, reachable only through the running application. OCCT is a C++ library one can link. A kernel-direct substrate lowers the document model straight to OCCT calls in the cad-engine process: no FreeCAD, no Python, no worker, no TechDraw. The board's ledgers already predict every fact the kernel will report; the kernel becomes a dependency and the document model becomes the whole CAD application. It is the logical end of the Intent ("the CAD engine becomes a commodity"): pinnable, headless, in-process, in Rust, and in the gate at check-step speed.

**Sequencing (ruled):** after the T5 exit. Two *applications* on two *kernels* is what proves the words are independent of any vendor's surface; the kernel-direct substrate then proves they are independent of any application at all. First probe: the plate built from the lowered model through the binding, its facts beside the FreeCAD-built plate's (counts, volume, Euler ledger must agree; digests are each path's own).

**Gaps, measured 2026-10-31 (sandbox), not read:**

| Need | FreeCAD gives it today | Kernel-direct | Gap |
| --- | --- | --- | --- |
| The kernel | OCCT 7.x inside FreeCAD 1.1.4 | `occt-sys` 7.8.1 vendors OCCT and builds it from source under cargo (cmake); `opencascade-sys` 0.3.0 wraps it with `cxx` bridges over ~45 headers; `opencascade` 0.3.0 is the safe API (bschwind, LGPL-2.1, 239 stars, 56 open issues, last push 2026-05; version 0.3.0 since) | **Maintenance:** one maintainer, slow release; the bridges are additive `cxx` files we would fork or vendor. **Version:** 7.8.1 vs FreeCAD's — the profile table is per kernel version either way (the Fusion rule: a version with no facts record is refused) |
| Solids: primitives, booleans, fillet/chamfer, offset, sweep/pipe, feat | PartDesign features | wrapped: `BRepPrimAPI`, `BRepAlgoAPI`/`BOPAlgo`, `BRepFilletAPI`, `BRepOffsetAPI`, `BRepFeat`, `BRepBuilderAPI`, `GProp` (volume, CoG), `BRepMesh`, `ShapeAnalysis`/`ShapeUpgrade` (healing), `TopExp` | none for the solids tier. **Built and run (sandbox, 2026-10-31):** `cargo build --release` compiled vendored OCCT 7.8.1 from source in ~38 min on 2 cores (one-off per machine); box − cylinder → **7 faces**, STEP written with 7 `ADVANCED_FACE`. Two things to catalogue from the first run: the safe crate's `edges()` yields face–edge incidences (30), not unique edges (15) — a binding semantic, not a kernel one; and OCCT's STEP writer prints its transfer statistics to stdout unless a silent `Message_Messenger` is attached — the progress-meter trap of Appendix A is OCCT's, and in-process it is ours to silence at start |
| Files | FreeCAD's Part import/export | `STEPControl`, `IGESControl`, STL, BRep text/binary — `cad-inspect` already reads STEP | none |
| Feature history, parameters, element naming | PartDesign's tree and 1.1's element map | **the board's already** (provenance names every face; `cad-inspect` is the snapshot) | none — this is the layer the programme built |
| Sketch constraint solving | Sketcher / `planegcs` (C++, LGPL, Eigen + Boost) | not in OCCT. `planegcs` is extractable: PyPI `planegcs` 0.9.6 (2026-10-10) builds FreeCAD's solver standalone with thin C++ wrappers; a Rust `cxx` binding over the same sources is ours to write. Alternative: `libslvs` (SolveSpace, GPL-3 — licence mismatch) | **a binding to write**; the words' semantics stay (the board emits the same constraints) |
| Drawings: projection, hidden lines, sections | TechDraw (`DrawViewPart`, `DrawViewSection`) on OCCT's `HLRBRep` | `HLRBRep` (`TKHLR`) exists in OCCT and is **not wrapped, not linked** by the binding; sections are a boolean with a half-space (wrapped) | **a bridge to write** (one header family) |
| Drawings: hatch, dimensions, balloons, marks, title block, sheet | TechDraw (and its Appendix A traps: hatch not drawable on export, balloons unfilled on first export) | nothing in the kernel; the sheet is ours to lay out from HLR's edges — the SVG the GUI renderer exports today becomes the emitter's own output | **the drawing office is ours to write**; the traps that are TechDraw's vanish with it |
| Appendix A traps | OCC progress meter on stdout (OCCT's indicator, attached by FreeCAD); two-state revolve (PartDesign; pinned at the emitter); blind-groove floor byte-unstable (OCCT: stays); TechDraw hatch and balloons (FreeCAD: gone) | in-process we attach no indicator; the revolve is ours to make one-state; the groove floor is the kernel's and is catalogued as before | fewer, and each one attributable to the kernel alone |
| Other Rust kernels | — | `truck` (NURBS B-rep, booleans unreliable, no fillets), `fornjot` (early) — not candidates for a profile table yet | none pursued |

**Shape (ruled 2026-10-31, on the owner's question "so we would use Rust unsafe to bind the compiled C++?"):** the kernel is reached through `cxx` bridges (`opencascade-sys`) and the safe `opencascade` crate; no cad-engine crate writes `unsafe`, and `unsafe_code = "forbid"` stays on all of them. The kernel does **not** run in the board's process: a C++ crash or UB must not take the board down or corrupt what Rust assumes intact. So the third substrate is **`cad-occt`, a Rust worker binary** that alone depends on the binding, speaks the facts protocol the FreeCAD worker speaks (JSON lines in; facts, counts, volume, a STEP of the tip out) behind the same `Oracle` trait, and is started by the gate like any binary. The board, `cad-vocab`, `cad-lower` and `cad-inspect` keep a dependency graph with no C++ in it. OCCT itself is vendored source (`occt-sys`), compiled once per machine under cargo and pinned by the lock file's hash — a stronger pin than FreeCAD's binary; a system OCCT (Homebrew) is not used, for the reason Fusion's self-update is refused.

**The renderer (owner's direction, 2026-10-31):** "read → render feedback: pan, zoom, isolate assemblies, connect assemblies — a game-board network / taxonomy traverse, parallelisable; not trivial but not unknown territory — gaming and automata research and libraries apply." The scene is the board's own outline, not a second structure: an instance is an entity with a mesh, a placement (the mate rows' frame), visibility and its board node; a configuration is a set of placements; isolate/hide/explode are filters and offsets along the mates' freedoms; pan/zoom/orbit a camera. Meshes are **tessellated once per part build by the kernel (`BRepMesh`) and cached under the run store's content digest**; an assembly render is matrices over cached meshes, instanced (one mesh, N placements — the six configurations for free). Pure-Rust parts: an ECS for the scene (`bevy_ecs` standalone or our own), `rayon` for the traverse, `wgpu` for the GPU path or a software rasteriser for headless PNGs in the gate, an ID buffer so every pixel maps back to a board node (**a snapshot carries names** — the designer and Sage talk about the picture in words, and "the bracket fouls the swivel" resolves to two nodes), a BVH (`parry3d`) for culling and nearness, `resvg`/`tiny-skia` to rasterise the sheets' SVG. Sections for a snapshot are a clip plane on triangles; for a drawing, the kernel's exact section and `HLRBRep`'s edges. **The arrow is one-way:** the kernel's STEP is the truth, `cad-inspect` reads it, the renderer projects it and never writes back. No viewport UI: a view is an intent ("the headstock from the front, sectioned on the spindle axis, covers off"), Sage emits the view request, the renderer answers with a named picture.
**The viewer target is WebAssembly in the browser (owner, 2026-10-31: "I would like to use wasm in the browser if we can — another stack machine").** The renderer crate is pure Rust and compiles to wasm unchanged (`wgpu` → WebGPU, WebGL2 fallback); the browser holds the scene data — cached meshes as binary buffers, the instance table, the ID buffer — so pan, zoom, orbit, isolate, section-plane and pick are local with no round trip, and a click resolves to a board node name: the designer's feedback channel. **It is a viewer, not an editor:** nothing in it changes the board; the only way to change the board is a validated move through the runtime. The board, the kernel worker, tessellation and `cad-inspect` stay native on the server; the browser receives projections and sends back intents and named references. (`cad-inspect`'s STEP reader is pure Rust and would compile to wasm for a standalone viewer; not needed for the loop.) The universe of shapes is finite and ours, so the mapping to pixels is deterministic and a conformance fact — same board, same view, same image — and the inverse problem, picture to CAD, is one the loop never has to solve.

**The scene: what crosses the line between server and viewer (ruled 2026-10-31, on the owner's question "does the server extract the struct from STEP with part names and ship it, or send STEP plus names and let wasm do the lot?").** **The struct, never the STEP.** Tessellation is the kernel's (OCCT does not go to the browser); the names are the board's, not the file's (shipping STEP with a side-car of names would solve element identity a second time); and the STEP is the truth, which the viewer must not hold (a projection cannot grow into an editor). The scene is **one Rust type in one small crate compiled on both sides** — native in the server, wasm in the browser — as the DSL types are shared today, so the server cannot ship what the viewer cannot read; the compiler says so. Its parts:

| Field | Content | Keyed / cached by |
| --- | --- | --- |
| `meshes` | per part: vertices, normals, triangles, **a face id per triangle** (a pixel names a face, not only an instance) — the kernel's `BRepMesh` output at build time | the run store's content digest; a part that did not change is never re-sent; the browser caches by digest |
| `instances` | per configuration: board node id, part digest, placement matrix (the mate rows' frame), visibility | the configuration |
| `edges` | feature edges for the outline overlay; for a sheet, `HLRBRep`'s projected edges as SVG | the part digest / the sheet |
| `view` | camera, section plane, isolate set, explode offsets along the mates' freedoms — what Sage asked for | the view request |

Upstream of the line (server, native): inspect, tessellate, place, name. Downstream (browser, wasm): rasterise, pick, pan, zoom, orbit, section, name back. A pick returns a board node id and a face id, which is the designer's feedback into the loop in the board's own terms. Binary on the wire (the mesh buffers), the tables as the type serialises; no second schema in another language.

**What it would prove:** every word drawn on three substrates with no `.cad` changed (Law 13), one of them pinned to a commit of the kernel and running in the gate; the drawing office in the board's own hands, so a sheet is a projection of the taxonomy and not an export from a third application.

## State model and the CAD data model

Legal moves need a fully defined state model: a typed graph of components and sub-components, with a DAG linking them. No such documented model exists, in FreeCAD or in the industry, so the programme has to define its own. This is its hardest problem.

### What FreeCAD actually stores

The test plate's `.FCStd` is a zip of 20 files:

- **`Document.xml`:** an object list (type, name) and, per object, a bag of typed properties. It declares `SchemaVersion="4"`, but no schema is published; the only XSD in the source tree is for user preferences. The format is described informally on the FreeCAD wiki.
- **13 `.brp` files:** OCCT BREP geometry cached per feature (`Shape`, `AddSubShape`, `SuppressedShape`), i.e. kernel output saved alongside intent.
- **`.Map.txt` files and `StringHasher.Table.txt`:** topological-naming element maps, encoded history strings such as `;:G;XTR;:Haee:7,E`, documented only by the source.

One `PartDesign::Pad` carries 34 properties, of which most are not design intent:

| Category | Pad properties | Count |
| --- | --- | --- |
| Intent | Profile, Length, Length2, Type, Type2, Direction, Midplane, Reversed, TaperAngle, TaperAngle2, Offset, Offset2, UpToFace, UpToFace2, UpToShape, UpToShape2, ReferenceAxis, SideType, UseCustomVector, AlongSketchNormal, AllowMultiFace | 21 |
| Structure | BaseFeature | 1 |
| Bindings | ExpressionEngine | 1 |
| Behaviour | Refine, FuzzyTolerance, Suppressed | 3 |
| Realised cache | Shape, AddSubShape, SuppressedShape | 3 |
| Presentation and derived | Label, Label2, Visibility, Placement, ShapeMaterial | 5 |

### Why that is not the model we need

1. **A meta-model, not a domain model.** The file says "objects with typed properties". What a Pad *is*, what it requires and what it produces live only in each type's C++ or Python source.
2. **Open world.** Any object can gain dynamic properties, and Python types define their schema at run time.
3. **Intent, realised geometry and UI state share one bag**, as the table shows.
4. **Untyped edges.** A link is an object plus a sub-element string (`Face3` or a mapped name). The DAG must be rebuilt by scanning link-typed properties, and an edge's meaning (profile, base, up-to-face) is only the property's name.
5. **Unstable topology references.** References to faces and edges depend on an undocumented naming encoding.
6. **Implicit validity.** Which states are legal, and what a feature needs, is buried in recompute code and discovered by failure.

The industry has no ready answer either. STEP AP242 is fully documented but carries realised geometry and annotation, not design history. ISO 10303-108 (parameters and constraints) and 10303-111 (construction history) do define history-based models; [NIST research](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7433.pdf) exchanged parametric models with them, but no mainstream CAD system adopted them.

### What we define instead

- **A runtime-owned domain model.** Components (part, body, sketch, feature, reference, parameter, instance, mate, sheet, view, annotation) with sub-components, joined by typed edges such as profile-of, base-of, references-face, instance-of, mates-with and views.
- **Three tiers of state.** Intent is declared and exact. Realised facts come from the kernel, are cached against the source hash, and are invalidated downstream of an edit. Presentation is outside the model.
- **Positional state.** State is evaluated at a cursor in an ordered feature history, like a typing environment at a line.
- **A contract per word.** Preconditions over the state graph, effect on it, and lowering. Legal moves are the lexicon filtered by preconditions at the cursor.
- **FreeCAD as target and fact source, never as model.** STEP 108 and 111 are read for vocabulary and edge types, not taken on as a dependency.
- **Grown word by word.** A word enters the lexicon only once its contract is expressed in the model.

Completeness test: the model is fully defined for a tranche when every lowering reads only model fields, and every realised fact the checker needs has a defined query.

## The board

The first task, as in KYC/UBO, is to build the board: the node types, their states, and the typed edges between them. The bottom layers are standardised and can be derived; the upper layers are ours to define.

Points are not the foundation. In a parametric model a point is an output of the solver or the kernel, not a stored input; what is stored is parameters, constraints, datums and operations. The board therefore splits into an intent tier (declared) and a realised tier (computed), bridged by typed references.

| Layer | Nodes | Edges | Tier | Source |
| --- | --- | --- | --- | --- |
| 0 Quantities | Length, Angle, Ratio, parameters, expressions | depends-on | Intent | Ours |
| 1 Geometry | Point, Direction, Axis, Frame; line, circle, ellipse, B-spline; plane, cylinder, cone, sphere, torus, B-spline surface | lies-in-frame | Both | Projected from ISO 10303-42 / OCCT `Geom` |
| 2 Topology (B-rep) | Vertex, Edge, Wire, Face, Shell, Solid, Compound | bounds, uses-geometry, orientation | Realised | Projected from ISO 10303-42 / OCCT `TopoDS` |
| 3 Datums | Origin, datum plane, axis, coordinate system | attached-to | Intent | Ours |
| 4 Sketch | 2D geometry and constraints on a frame | constraint kinds | Intent, solved to realised | Ours |
| 5 Feature | Pad, Pocket, Revolve, Hole, Fillet, Pattern and so on | profile-of, base-of, references-face, references-edge | Intent | Ours |
| 6 Body | Ordered feature history yielding one solid; material | contains, tip | Intent | Ours |
| 7 Interface | Named mating sites a part exposes: journal, bore, shoulder, bolt circle, axis, with kind, nominal and tolerance class | exposes, resolves-to (topology inside the part) | Intent, resolved to realised | Ours |
| 8 Assembly | Instance, placement, mate, sub-assembly | instance-of, mates-with (interface to interface), child-of | Intent, solved | Ours |
| 9 Drawing | Sheet, view, section, dimension, tolerance | projects, annotates | Intent plus realised | Ours; AP242 for annotation semantics |

ISO 10303-42 is the EXPRESS schema (Part 11 is the language, Part 21 the `.stp` file format) for geometric and topological resources. It is formal and machine-readable: the [ruststep](https://github.com/ricosjp/ruststep) toolchain generates Rust types from EXPRESS. Layers 1 and 2 are derived from it by projection, keeping its names and invariants for the subset FreeCAD and OCCT realise, not by adopting the whole schema.

What 10303-42 lacks, deliberately, is state. It describes a snapshot; its rules are structural invariants, not transitions. State per node type, and verbs whose preconditions and effects are over that state, are the programme's own contribution and the thing that separates this from an API: an agent can ask what the board state is at a cursor, which verbs are legal there and why, and what state each would produce, before anything executes.

| State example | Transitions |
| --- | --- |
| Sketch | Declared → Solved(dof n) → FullyConstrained → Consumed |
| Feature | Declared → Built(facts) or Failed(reason); Suppressed passes its base through |
| Realised face | Exists(version) → Referenced-by(feature) → Gone(version) |

The reference type that bridges the tiers ("top face of the `outline` pad", never `Face3`) is the most important type on the board. If it is right, moves such as "fillet these edges" are checkable; if it is wrong, everything above it is fragile.

## Selection: pointing without a pointer

A GUI names a face silently when the user clicks it; the pick is stored as an index and breaks on the next edit. With the draughtsman in the middle, pointing becomes language, and the source never holds a pick (ruled 2026-10-23). Four layers, from cheapest to last resort:

1. **Names given at creation.** `:as bore`, `:as journal-2`, names on profile elements, `expose … :as seat`. A draughtsman working from a drawing labels every diameter; Sage names things as it makes them, so later references are by name and most selection never happens.
2. **Selectors: pointing in words.** What was not named is described as to a machinist across the shop: `top-of`, `walls-of`, `front-of`, `edges-of vertical`, `centre-of`, and the turner's: `nearest chuck-end`, `largest`, `2nd from the tail`, `between a b`. Each is a word with a signature, resolves on the board, and survives an edit as long as the description still holds.
3. **Candidates on a picture.** A selector still Ambiguous returns its candidates; Sage renders the view with them ballooned (A, B, C) and asks which. The answer is written back into the source as the selector that would have picked it uniquely. Pointing restored, mediated, permanent.
4. **The real pointer, round-tripped** (the viewer link, Q7): a click in the FreeCAD GUI returns object and sub-element; the board maps it through provenance to a node; Sage writes the selector. The click becomes text; Law 1 holds.

**Provenance is what makes layers 1 and 2 cover almost everything.** Every face a kernel produces has one of a few origins, and each gives a name: a face swept from a profile element inherits the element's name or pattern index (a revolve maps each profile edge to exactly one face); a feature's caps are `top-of`, `bottom-of`, `floor-of`; a dress-up's faces are `fillet-of ( solid -- faces )`, the faces a fillet or chamfer made (the edges it consumed no longer exist at the tip, so a reference to them is Lost there; pick one face with `nearest`); a boolean's new face is `between a b`; a split face is its parent plus a side. Two identical journals are never ambiguous because they came from different profile edges, and an edit that moves one does not re-bind the other. The one honest limit is imported geometry with no history (a supplier's STEP): no names exist, so selection there is geometric description or a pick, and the pick still becomes a selector in the source rather than a stored index. Identity at the lowest scope we author, the sketch element, is the T4.2 design addition.

**Worked example: a five-lobe bearing shell.** The bore profile is one arc repeated in the sketch, `lobe-arc 5 off polar :about z`, making instances `lobe.1` … `lobe.5`; padded (a revolve about the shell's axis cannot make cylinders on other axes: cad-core-002), each arc sweeps to its own cylindrical face on its own axis, joined at five ridges. One lobe: `lobe.3 face-of`. All lobes: `lobe faces-of` (instances are sets). A ridge: `between lobe.2 lobe.3 edge-of`. The working surface is a **composite interface**, five faces acting as one bore, `lobe faces-of expose :kind bore :nominal Ø40 :fit H7 :as bearing`, whose nominal is the inscribed circle, not any lobe's radius; the spindle's journal mates into it as one site. Sage asks the designer only for a hand-tuned shell whose lobes are not identical and were not named, and then by a ballooned end view.

**Imported parts: adoption.** A body with no history (a supplier's STEP) enters the board as a base feature, `import "bearing-6208.step" :as bearing`, with its facts and no provenance. Its faces are named once, at adoption, by the geometric selectors, which are the only ones that work on it: `bearing largest cylinder-of expose :kind journal :nominal Ø80 :as od`. Those names are the part's provenance roots from then on: mates reference its interfaces, and a feature cut into the imported casting takes a named face as its sketch plane, the import standing where a pad would in the history. Assembly "as is" needs only the interfaces; the other faces are never named because nothing refers to them. The imported file is content-hashed, so a supplier revision re-runs every adoption selector and each name comes back Resolved or Lost (Law 10): a diff of what moved, which no GUI gives. The fragility is confined to the supplier's geometry changing, which is the change worth flagging (ruled 2026-10-23).

**The outline** (ruled 2026-10-23). The board is a taxonomy: assembly → sub-assemblies → instances → parts → features → sketches → elements, the atoms (sketch lines, arcs and circles with their constraints; an import's named roots), with interfaces, mates and drawings hanging off their levels. `outline(path)` reads it out as one tree, text and JSON, every node with its scope path (the naming rules made visible), its kind, its state (predicted or settled; Resolved, Ambiguous, Lost or Pending) and the facts the kernel returned; the reverse lookup gives a kernel element's path, which is provenance stated as a location. It is Sage's map before a move, the designer's parts list and feature tree in one with realised facts beside intent, and the naming rules' check: a tree the printer cannot print unambiguously is a collision.

**The board is the taxonomy; the BOM, the feature tree and the parts list are projections of it** (ruled 2026-10-23, Adam: "pretty key"). A bill of materials is the outline cut at the instance level, grouped by part, with counts. A feature tree is the outline cut at a part, in history order. A drawing's parts list is the BOM with balloons pointing into a view. The register reads the outline. Sage's first call on any design is the outline, and it is the same tree the designer scans. There is one thing to decompose, one thing to print and one thing to name against, and every other list in the system is derived from it, never kept beside it. This is the same shape as the KYC/UBO board, where an ownership structure is a taxonomy with facts on its nodes and a legal set at each level: the board core (T4.1) carries the outline as a core query for that reason.

**Naming rules** (ruled 2026-10-23). Ambiguous and Lost are safe outcomes; a wrong Resolved is the fatal one, and it comes from a guess (Law 10) or from two things answering to one name. So: scopes are nested and explicit (a design file; a part's interfaces; a sketch's elements; an assembly's instances) and a reference crosses a scope only by qualification (`bearing.od`, `profile.journal-2`, `cap-1 interface seat`); one name is one node within a scope, a second `:as` of it is an error, never a shadowing; names are write-once, a name whose node an edit removes goes Lost and stays Lost until the source changes; the dot is reserved for qualification and pattern index (`lobe.3`), so a user name may not contain one and can never collide with a derived one; derived names (`top-of block`) are selectors resolved at use, never stored, never in the namespace; provenance names are deterministic and documented here, and the kernel never invents one; Sage never assigns a name a reader cannot find in a file; names are case-sensitive and a second spelling of an existing name is a warning. A sketch element is named by its place by default (`outline.3`) and by `:as` when the author names it; both are provenance names (ruled 2026-10-23 on receipt cad-core-001).

## CAD fundamentals: the periodic table

The approach can be formalised, and must be, or it is flaky. The realised tier has a true periodic table with a conservation law; the sketch and assembly tiers have finite elements with a degrees-of-freedom ledger; the feature tier is compounds built from four reaction types. Two things cannot be formalised and are confined instead.

| Tier | Elements | Combination rules | Ledger | Status |
| --- | --- | --- | --- | --- |
| B-rep | 6 topology kinds (vertex, edge, wire, face, shell, solid); ~12 geometry kinds from ISO 10303-42 (line, circle, ellipse, parabola, hyperbola, B-spline; plane, cylinder, cone, sphere, torus, swept, B-spline surface) | Euler operators, proven complete for manifold solids (Braid, Hillyard, Stroud 1978; Mäntylä 1988) | Euler–Poincaré: V − E + F − (L − F) = 2(S − G) | Theorem |
| Sketch | point (2 DoF), line (4), circle (3), arc (5), ellipse, spline; ~15 constraint kinds | each constraint removes a known DoF count | DoF = 0 when fully constrained | Necessary, not sufficient (rigidity; degenerate tangencies); solver is the oracle for sufficiency |
| Assembly | rigid parts (6 DoF); ~8 mate kinds (fixed 6, revolute 5, cylindrical 4, planar 3, ball 3) | each mate removes a known DoF count | DoF = 0, or the designed mobility (Grübler–Kutzbach) | Necessary, not sufficient (parallelogram counter-examples) |
| Feature | open set of compounds (pad, pocket, fillet, hole, pattern) | four reactions: sweep a profile, boolean with the base, local operation on selected topology, transform | none; reduces to the tiers above | Framework (Shah and Mäntylä 1995), not a theorem |

Worked balance on the test plate after the Hole: V=10, E=15, F=7, L=9, S=1, G=1 (one through-hole); 10 − 15 + 7 − 2 = 0 = 2(1 − 1). It balances with the cylinder's seam edge included. The Outline sketch: 4 lines = 16 DoF, less 4 coincidents (8), 4 horizontal or vertical (4), one origin lock (2), two lengths (2) = 0.

**Confined, not formalised.** Geometric success (whether a fillet survives) is kinetics: the ledgers can balance and the operation still fail; it is settled only by rehearsal. Identity across edits (topological naming) has no complete solution in theory and is handled by heuristics in every kernel; FreeCAD 1.1.4's element-map names do not persist from one feature to the next (probed 2026-10-20), so identity across features is by provenance within the producing feature and geometric coincidence (1e-7 mm) to the tip; it is made explicit rather than rigorous: every reference resolution returns Resolved, Ambiguous or Lost, and a silent re-bind is a defect. Tolerance is part of the point type (OCCT coincidence is 1e-7 mm); equality is never bitwise.

The static layer is therefore sound: proven completeness, a proven invariant, two necessary-condition ledgers. The two unformalisable parts are confined to named places and never silent. That is a formal system with two declared oracles, which is enough to be reliable; pretending the oracles are not there is what makes systems flaky.

### Validity is tiered

A valid component and a valid composition are different questions, checked at different steps with different ledgers and oracles. Two intrinsically valid parts can fail to fit; an assembly failure never invalidates a part. Composition does not inherit validity: each tier has a closed-world check, and the step up requires a compatibility check at the interfaces.

| Question | CAD check | Oracle |
| --- | --- | --- |
| Is the sketch well-formed on its own | DoF ledger, then solve | Static, then solver |
| Is the part a valid solid on its own | Euler ledger; closed, manifold, no self-intersection, positive volume | Static, then kernel validity check |
| What does the part offer to others | Declared interfaces, each typed (cylinder, plane, axis), with nominal and tolerance class | Us |
| Do two interfaces fit | Kind match, nominal match, fit class (ISO 286: H7/g6) | Static |
| Does the assembly hold together | Mate DoF ledger to zero or the designed mobility | Static, then mate solver |
| Do parts occupy the same space | Interference: boolean common non-empty | Kernel |
| Can it be put together in some order | Assemblability, sequence planning | Later tranche, separate |

Design consequence: **mates reference interfaces, and interfaces reference topology.** Assembly never touches a raw face. Topological naming is thereby confined inside a part (resolving "journal" to its cylindrical face), while the assembly tier works in typed interfaces that survive internal edits as long as the interface still resolves. The lexicon follows: `make` yields a valid part, `expose` declares interfaces, `mate` composes at interfaces, and each carries a different legality check. Top-down design (skeleton first, parts derived) changes the order the tiers are satisfied in, not the tiers.


**Joints by mate pair (ruled 2026-10-21 on receipt cad-asm-002).** Mates reference interfaces; the joint a pair of instances forms is read from the mates between them, and the assembly ledger removes its degrees of freedom: journal-in-bore or axis-on-axis, cylindrical (4); face-on-face, planar (3); a bolt circle or bolt pattern alone, prismatic (5: the slide along the holes remains, named); either cylindrical mate with a face, revolute (5); a face with a bolt layout, fixed (6). More than 6 on one pair is over-constrained and refused at check; a closed loop (an instance joined to the ground by two mate paths) is not solved: the tree places the instance from its first path and the redundant mate is **verified** against that placement and reported Consistent or Inconsistent, never used to place (ruled 2026-10-24 on cad-core-005; until it lands the solver refuses the loop, Law 8). A journal pressed into a bore is `pressed`, a fixed joint (6), distinct from a running fit (cad-core-005 OQ2). **Two prismatic rows (ruled 2026-10-25 on cad-core-012):** two face-on-face mates on one pair whose normals are not parallel make a prismatic joint (5), the slide along the line their planes meet in (a tongue in a track, a dovetail); a journal-in-bore with a face parallel to the axis (a key on a flat) makes a prismatic joint (5), free along the axis only. **The tree's growth order (stated 2026-10-29 on cad-core-029-R4 finding 2):** the tree is grown from the grounded instance in the source's order of instances; the first path that reaches an instance places it and every later path verifies — so which mate places and which verifies is the author's to decide by the order written, and a loop that fails is read in that light. **The corner row (ruled 2026-10-25 at T6.4; stated here 2026-10-27 on cad-core-020):** three face-on-face mates on one pair whose normals are mutually non-parallel make a fixed joint (6) — a key in its keyway (`key-seated`, `key-sided`, `key-home`), a block in a corner. **The belt row (ruled 2026-10-26 on cad-core-015):** a face-on-face mate between two faces that carry pitch circles (`expose :kind face :pcd Ø120 mm`, the face in a groove's mid-plane), closing a loop, is a belt: verified coplanar, never used to place, removing no freedom, and coupling the two instances' turns by the ratio of the pitch circles, the mate's first end driven by its second (`a.groove b.groove mate`: a turns by b's pitch circle over a's per turn of b) — the report names the bodies through the sub-assemblies (`headstock-1's spindle-1 about x by 0.5 per turn of drive-1's motor-1's rotor-1 about x`). An imported body is one rigid part; an import carrying several bodies adopts as several (Law 8: a supplier's one-body motor has no rotor to turn). **The gear row (landed 2026-10-29 on cad-core-028; ruled on cad-core-023 M7).** Two interfaces of kind `gear` — `expose :kind gear :pcd Ø… :teeth n off` on an outside cylinder, the cylinder at least the pitch circle — mated. A mesh is a coupling row like the belt's: it removes no freedom, never places, and is a loop's mate, so its ends must be joined already by other mates or the ground (C0088, "gear mesh"). It is verified where the tree placed the instances: the two axes parallel and half the sum of the pitch circles apart (C0070 names the distance found and the distance a mesh stands at). The turns are coupled by the teeth: the first end turns by −teeth₂/teeth₁ per turn of the second, the sense reversed; the report says `a about x by -1.5 per turn of b about x`, and a driven line counts 0. Gears of two modules (pitch circle over teeth) do not mesh (refused at `mate`). The tooth form is not modelled (the helix ruling extended: the designation carries it); nor is the axial overlap of the two faces: two gears meet in the plane their layout puts them, which `mate` does not check. **The helical row (ruled 2026-10-25 at T6.3 entry):** a threaded interface carries its thread as a nominal (`:thread M16x2`, the pitch a fact of the part's `thread` feature); a journal-in-bore where both interfaces are threaded makes a helical joint (5): one freedom, the turn about the axis coupled to the travel along it by the lead, named `along x by 2 mm per turn about x`; threads that differ are refused at check, as fit classes are. **Nominals and names:** a freedom the mates leave is kept at zero from the part's frame, *or where the instance is placed by hand* — a `place` on a mated instance is its nominal along the freedoms its mates leave, and is refused (C0086) where the mates do not meet it; the freedoms are named in the frame's axes where the joint's face or axis is one of them (`tailstock-1 along x`), else by the face or the axis. The runtime solver (Law 7) places the tree outward from the ground in closed form; a freedom the mates leave is kept at zero from the part's frame and named in the mobility report. Grübler–Kutzbach is necessary, not sufficient, and the report says so. Interface names are scoped to the part that exposes them; an assembly addresses one through an instance (`cap-1 interface seat`). A `tbd` part may declare a fit class on what it exposes.

A `place :travel <from> <to>` is a travel along the joint's freedom, measured in the parent's frame (the frame the part is placed in), not the assembly's; a part carried by a moving parent travels with it, and its own travel reads in the parent's frame (ruled at cad-core-030).

## Planning and rehearsal

The value of the system is a runbook whose every move is legal before it is committed. That is achievable, but only by combining two different mechanisms, because the two tiers of state are predictable in different ways.

**The intent tier is fully predictable.** Each word's contract gives its preconditions and its effect on the intent graph. Chaining contracts is symbolic execution: a runbook of any length is checked against the intent graph in microseconds, with no FreeCAD involved. Most of a runbook's legality is settled here.

**The realised tier is not predictable from rules.** Whether a fillet survives, whether a boolean on coincident faces succeeds, whether an up-to-face terminator finds the intended face: only the kernel knows. No state model removes this limit.

**The kernel is cheap to ask.** The test plate recomputes headless in 0.4 s; with a persistent worker and incremental recompute each step costs a fraction of that. Look-ahead is therefore rehearsal rather than prediction: the planner builds the runbook symbolically, then plays it forward in a scratch document, checking at each step that the realised facts it predicted hold (after `pad`: one solid, a planar top face with four edges). A failing step returns facts, and the planner replans from that step with a verified prefix. Search plus an oracle, with OCCT as the evaluator.
The committed artefact is a **proof-carrying runbook**: each step with the facts that held when it ran. Those facts become the test assertions, so the runbook and the design-to-test suite are one artefact.

Where the risk concentrates:

- **References across edits.** A semantic reference that stops resolving after an upstream edit must fail the plan, never re-bind silently to another face.
- **Word classes by realised risk.** Primitives from fully constrained sketches rarely fail; dress-ups, booleans and terminators often do. Rehearsal budget goes where failure is likely.
- **Underspecified intent.** The legal set says what could come next, not what is wanted; the board tells the agent which questions matter.
- **Bounded search.** A retry with a smaller radius is a choice point: allowed, bounded in depth, and always surfaced in the runbook.
- **Determinism.** Same source, same OCCT version, same result; the FreeCAD version is pinned per project and recorded in the runbook.

In the boards-and-games framing, CAD is constructive-shape and Go-like: the legal set at a cursor is wide, so evaluation is the hard part. The realised tier adds a chess-like tactical layer, where a failing fillet is a refutation found only by reading it out. Rehearsal is perft with the kernel as evaluator; the runbook is the kifu.

### The execution loop

Execution is iterative: the DAG runs the sorted runbook one step at a time, restating the board after each step and re-validating what remains. It is the enumerate-and-advance kernel with the geometry kernel as oracle.

1. **Sort.** Topological order over the intent DAG; within a body, the feature history fixes the order. The runbook commits to one linearisation.
2. **Check the whole remaining suffix at the intent tier.** Symbolic and immediate; every remaining step must be well-typed against the board as it now stands.
3. **Resolve the next step's references** against the current realised graph. A reference that does not resolve stops the loop before execution.
4. **Fork, apply, ask the oracle.** Execute the step on a fork of the board; the kernel returns facts.
5. **Verify against the step's postcondition.** Match: commit the fork. Mismatch: discard it, report, replan from this step with a verified prefix.
6. **Restate the board incrementally.** Only the executed node and its dependents recompute; early cutoff stops propagation where values are unchanged.
7. **Return to step 2**, because new facts can invalidate later assumptions (a pad yielding two solids makes a later step that needs exactly one illegal).

Legality of the remaining plan advances as a staircase: the whole suffix is intent-legal at every iteration, but realised-legal only one step ahead, since realised preconditions cannot be checked until their facts exist. The runbook records the tier each step was verified at. Each iteration is transactional: fork, apply, verify, commit or discard, so the board never half-updates on a kernel failure. Rehearsal and committed execution are the same loop with a different commit policy.

### Limits on rehearsal

Ruled 2026-10-21. The runtime is a verifier, not a planner; the draughtsman (Sage, or Adam) searches the design space one move at a time through `legal_moves` and `queries`, and the runtime reads out the lines that are written.

| Limit | Rule | Why |
| --- | --- | --- |
| Where branching may happen | Only at a declared choice point in the source (`5 mm :or 3 mm fillet`), never invented by the runtime | A silent "tried 3 mm instead" is Law 10's silent re-bind in another coat |
| Branching factor | The alternatives written, typically 2–3 | Bounded by the author |
| Depth | Choice points in flight ≤ 2 (≤ 9 forks), never across a sub-assembly boundary | Beyond that the runbook cannot be explained to a reader |
| Budget | Kernel calls per build, not depth: a ceiling reported as `rehearsal_budget: used/limit` | The kernel is the cost; depth is a proxy |
| Outcome | Every path explored is in the runbook with its facts; the chosen one marked, the discarded kept as evidence | Proof-carrying runbook |

Most of a runbook is intent-tier predictable and costs no kernel call; the oracle is asked only where the realised tier is uncertain (dress-ups, booleans on coincident faces, up-to terminators, interference of overlapping bounds), so depth is cheap where it matters and the branching is the author's. The pruning that keeps assemblies tractable is the type system: a journal's candidates are the bores of matching nominal and fit, not every cylinder in the assembly.

## DAG requirements

Planning and rehearsal put requirements on the graph that a workflow or dependency DAG does not meet. Adam's ruling: the current SemOS constellation DAG will not do this, but the capability needed is the same across CA, UBO and CAD. The board engine is therefore a domain-agnostic core; each domain supplies its schema (node types, states, edges, verb contracts), its oracle for the realised tier (deterministic rules for CA, external documents and registries for UBO, a geometry kernel for CAD) and its ordering (event time, discovery order, feature history).

| Requirement | Forced by | Prior art |
| --- | --- | --- |
| Typed nodes carrying state; typed edges carrying meaning | Legal moves are computed from state and edge type | The CA board |
| Two graphs, one bridge: intent owned by us, realised derived from the oracle, joined by provenance edges | Topological naming needs each realised node to know which intent node produced it | OCCT element maps; ISO 10303-42 for realised node types |
| Order inside the graph: a body's feature chain is a total order over a subset of nodes | State is evaluated at a cursor | PartDesign Tip, made explicit |
| Incremental invalidation with early cutoff | Rehearsal replays steps; without cutoff every edit is a full rebuild | `salsa` (rust-analyzer's incremental engine) |
| Content addressing: node hash over content and dependency hashes | Keys the facts cache; makes "upstream unchanged" a hash compare; makes branches diffable | Merkle trees, Nix, Bazel |
| Cheap forks: branch, play N steps, keep or discard, without copying | Look-ahead is search | Persistent data structures (`im`, `rpds`), copy-on-write nodes |
| Sharing, not trees: one part node, many instances | Assemblies; derived words reused | Queries must count instances, not nodes |
| Queries as first-class: reachable-of-type-in-state from cursor, dependents-of, resolve-reference-at-version | `legal_moves`, invalidation and reference checks are all queries | Datalog-style layer over the graph |
| Gaps named by the CA and UBO walk-throughs (receipt cad-core-001, 2026-10-23), to close before those ports: a knowledge-time axis on the Order (CA is bitemporal); per-security partial orders beside the global one; versioned facts kept for audit rather than replaced; exact decimals in records that are hashed; an index by edge end at 10⁵ fan-out; edge attributes (UBO's fractions) and cycles without following them; a per-domain escaping rule for names holding dots | Porting the core to a second domain | The walk-throughs themselves |
| Versioned diff of realised graphs | Topological naming is matching faces between versions by provenance, with geometry as fallback | Element maps plus geometric matching |

Build order: the core is built against CAD only, because CAD is the superset (hardest oracle, hardest naming, cheapest rehearsal loop), with CA and UBO as paper walk-throughs to catch anything CAD-specific leaking into the core. Porting them follows; designing for three domains at once is how generic graph cores die of abstraction.

## MCP interface for Zed

The runtime ships as a stdio MCP server built on the Rust SDK (`rmcp`) and registered in Zed's `context_servers`. Its tools read and build source files; none of them mutates design intent. `export` and `render` write only to the output path they are given (amended 2026-10-20 on receipt cad-ref-006), and `export` refuses a `.cad` target. Since 2026-12-03 the same server is also registered with the Claude desktop app, where a conversation is the app ("The design brief").

| Tool | Input | Returns | Runs a kernel |
| --- | --- | --- | --- |
| `conduct` | none | How to conduct a design from a brief; which build the server is, and whether it is behind its source | No |
| `domain` | path, start | A domain's nouns; the designs made from it and where each stands; with `start`, the text of a new design | No |
| `vocabulary` | optional domain, optional path | Words, signatures, units, one example each | No |
| `check` | path; for a brief also `rests_on`, `chosen`, `against`, `in_full` | Diagnostics with line and column, DoF per sketch. For a brief standing by itself: its report and its sheets' names, or the list asked for (what rests on a section, what was chosen, the delta against another version of its V&S) | No |
| `queries` | path | The holes in a design (Law 12): each `?` and `tbd`, what is missing and what waits on it | No |
| `legal_moves` | path, cursor | Words whose preconditions hold at that point in the history, with the state each depends on | Only for realised-state preconditions |
| `outline` | path, optional element | The design as one tree, every element with its path, kind, phase and standing | Yes |
| `build` | path | Build report: per-feature facts, volume, bounding box, the kernel's version; a brief's verdicts where the design brings one in | Yes |
| `interfaces` | path | The interfaces a part offers, each with its kind, fit and resolution | Yes |
| `bom` | path | An assembly's bill of materials | Yes |
| `render` | path, name | A sheet or a view of a design as a PNG; one of a brief's sheets as SVG | For a design; not for a brief |
| `export` | path, format, to, optional sheet | STEP, STL, FCStd, DXF, SVG or PDF written to the file named | Yes |
| `inspect` | path of a STEP file | What the file holds, by the kernel-neutral reader: bodies, content hashes, topology counts | No |

Two executor backends sit behind `build`: a persistent headless `freecadcmd` worker for checks and tests, and an optional live backend that pushes to a running FreeCAD GUI so the result can be watched while editing. A tree-sitter grammar gives Zed highlighting and outline for DSL files.

## Scope

The end state (from v0.2) is a design taken from its brief to drawn parts and sheets through the three levels of "Design intent", on any supported kernel. Reached so far, at the instruction level: a generic centre lathe (T6) and the toolroom lathe (T7), each designed top-down as sub-assemblies with native assembly and drawings, and both built from unchanged source on a second kernel (T5). Delivery is by tranche.

**In scope:** the DSL and its lexicon, the Rust runtime (parser, checker, lowering, executor, reporting), the MCP server for Zed, the tree-sitter grammar, and native output on each supported kernel for every supported domain.

**Out of scope:** modifying a kernel or its application; a C++ plugin linked against FreeCAD internals; a replacement geometry kernel; driving FreeCAD's GUI commands; machining (CAM), FEM, BIM, Draft and Mesh, which are different games and would each need their own board; structural analysis (stiffness, strength, stability: a requirement that needs it is recorded and reported as not yet testable, see "Design intent"); automated CI on GitHub (the local release and debug gate on the Mac is the gate).

| Tranche | Scope | Exit gate |
| --- | --- | --- |
| T0 Runtime spine | Typed model, Python lowering, headless executor, report parsing | Done as proof of concept: 2 tests green |
| T1 Part modelling | Parser and checker for the chosen syntax; parameters, Sketcher and PartDesign base words; MCP `vocabulary`, `check`, `build`; Zed wiring | A real part (e.g. the spindle housing) built from source, checked and built from Zed |
| T2 References and drawings | Named topology references; TechDraw sheets, views, sections, dimensions; `render` and `export` | A dimensioned drawing regenerates unchanged from source |
| T3 Assembly | Runtime mate solver, App::Link instances with placements, BOM | A multi-part assembly placed by mates, tested in Rust |
| T4 Solid ops and derived vocabulary | Part/OCCT operations; word definitions; a library of shop words; the board core extracted for CA and UBO (rule 16); the register's first run; the lathe's first real parts | Derived words reused across two projects; the register's proposals ruled; liveness ledger within gate on the spindle |
| T5 A second substrate | Fusion 360 (ShapeManager) through an add-in transport; the `cad-inspect` STEP reader as the kernel-neutral reader of what was built; the kernel profile (Appendix A2); one facts file per kernel | 102 designs built on Fusion from unchanged source, every word unchanged, the same fact statuses as on OCCT (Law 13 tested). Exited 2026-11-17 (receipt cad-core-037) |
| T6 The generic lathe, complete | `examples/lathe.cad` with no `tbd`, every mate solved, drawings and a nested bill for the whole machine; the gaps a first part meets closed | Closed; kept as the regression corpus |
| T7 The toolroom lathe | The owner's machine from its own brief; the lexicon grown by ruling only | Closed 2026-10-30 (receipt cad-core-031) |
| T8 After the lathe | T8.0 nine unused words removed (88 → 79) and T8.1 their remnants: closed. The 8 m proa's fold joint, beam socket and platform drawn on two kernels (T8.4 to T8.7); a travel that opens a loop fails the build (T8.9); the brief level built and joined to the drawn design, with the app (T8.8, T8.10; 2026-12-02 to 2026-12-07; lexicon 79 → 87). Fusion 2707.1.23 adopted with no fact differing. Not exited. Carried: T8.2 kernel-direct OCCT probe; T8.3 a design draughted through moves alone; the draughting pack (Q14); `require` judged on a drawn design | T8's intent stated by the owner 2026-11-17 (see "Design intent") |
| Other workbenches | Out of scope; a workbench is admitted only with its own board, and none is planned | Per-workbench V&S addendum before build |

**T1 entry gate (added 2026-10-19):** the formal board specification exists in Rust before any parser work: element kinds, DoF table, the Euler delta per reaction (ruled 2026-10-19, was "Euler operator subset in use"), the three ledgers, and the reference result type; tested red-then-green on the plate, including the Euler balance above.

**T4 entry gate (added 2026-10-22, Law 14):** a liveness ledger exists and is measured before any lathe part is drawn, on a revolved part with 150 or more faces (a spindle: shoulders, journals, a relief, a taper) with every journal and shoulder exposed; the same part with two identical journals so Ambiguous arises and is resolved by provenance, not position; a composite seat, one interface over several faces (the five-lobe bearing shell's bore, see Selection), mated as one site; in-sketch repeats whose instance names inherit to the faces they sweep; the turner's selectors; an edit mid-history with every downstream interface re-resolving; kernel-call and wall-clock budgets for the whole. The ledger reports Resolved, Ambiguous, Lost and NeedsRehearsal counts per build beside the three ledgers. Lost near zero and NeedsRehearsal bounded is the gate; otherwise the row that frays (naming, footprints, composite sites, read-back matching) is fixed before T4 proceeds. **Passed 2026-10-23 (receipt cad-core-002):** on a 152-face spindle, Lost 0 and Ambiguous 0 on every row including the mid-history edit and the two identical journals; NeedsRehearsal 5, all cuts into a revolve, a bounded class promoted to predicted in T4.3.

**Proving ladder:** plate with a hole (T0, done) → spindle housing as a single part with declared interfaces (T1 and T2) → headstock sub-assembly mated at interfaces (T3) → the full lathe from assembly intent (T4 exit). Intent is specified top-down from the lathe's requirements; validity is satisfied bottom-up through the tiers.

Volume runs (large parts, many features, fuzzed sources) happen only at a tranche exit, never inline.

## Coverage: how completeness is measured here (ruled 2026-10-29)

**The owner's framing:** BPMN and CAD are "the same but different — BPMN is a fairly well-defined, much smaller domain; CAD is also well-defined, but larger." The method is the same in both programmes (a small lexicon, every move legal before the kernel or oracle is asked, a generator for what the hand corpus did not think of, typed refusals, named gaps); the *measure of completeness* is not, and this section says why and what it is here.

**BPMN is a closed domain.** Its element set is the standard's, its profile is Camunda's, its oracle is a running Camunda; "complete" has a denominator (67 elements, each a row of its Appendix C) and the generator walks a finite space under ruled ceilings. Coverage *is* the ledger, and the number (same / refused by design / difference) is the claim.

**CAD is well-defined but open.** There is no finite element set: geometry is unbounded, and what a draughtsman needs is set by the design in hand and by conventions, not by an enumerable spec. "Complete" therefore has no natural denominator and is measured four ways, because no one of them is the whole:

1. **The proving design, drawn whole** — binary: the toolroom lathe (EOP-VS-TOOLROOM-LATHE-001) from its brief to its sheet set, every `tbd` gone, every mate solved or verified, mobility and interference and mass as facts. (The generic lathe of T6 was the first instance; it stays as the regression corpus.)
2. **The conventions committed to** — each a row met or a row named in the Law 8 table. The commitment, as of T7:

| Area | Said by the lexicon (at the T7 exit) | Named as not said |
|---|---|---|
| Views (ISO 128; ISO 7200 title block; ISO 7573 parts list; ISO 5455 scales) | third-angle orthographic views, sections, balloons, sheet numbers, the parts list, scales | first-angle, auxiliary views, detail views, half and broken sections; hatching under the GUI renderer (Appendix A trap) |
| Dimensioning (ISO 129; ISO 286 fits) | linear and projected distances, Ø, angles, thread callouts; fits as nominals | radii and chamfer callouts; tolerance values on dimensions; GD&T frames (ISO 1101) |
| Datums and finish (ISO 5459; ISO 1302) | `datum-mark` A/B/C, `finish` (Ra or "ground") — T7.5 | datum targets, composite frames; texture beyond Ra |
| Modelling | sketch lines, arcs, circles, rectangles and the turned primitives; pad, pocket, revolve, groove, holes, linear and polar patterns, fillet, chamfer; STEP import and adopt; taper and thread as kinds (form never modelled) | splines, sweep, loft, shell, draft, mirror, sheet metal, surfacing; tooth and thread form (ruled never) |
| Assembly | every standard joint (fixed, revolute, slider, cylindrical, planar, pressed) and the coupling rows (helical, belt, gear); locked freedoms; travel ranges; interference at rest and swept; mass, centre of mass and the support polygon; TCP frames; variants | pin-slot and ball joints; springs and stiffness; motion studies; flexible sub-assemblies |

   Roughly: most of the assembly conventions a machine needs, about two thirds of the ISO drawing conventions, about a third of a general CAD feature menu — the gaps concentrated in annotation (tolerance, GD&T) and free-form geometry, which are a drawing standard's and a kernel profile's hard parts, not a lexicon's.
3. **The moves exercised** — Appendix G, the coverage census (generated): for every word its uses in the corpora, the kinds and slots it has been used with, and for the joint reader every (kind, kind) pair that has ever had a mate. A word under three uses or a kind pair with none is an untested move by definition; the list only shrinks, and the tier-3 generator is pointed at it. The combinations are where untested moves hide: a word proved on a pad is not proved on a revolve; a mate proved journal-in-bore is not proved taper-in-taper under a lock.
4. **The kernel's agreement** — with the board's predictions (the register: steps predicted of total, contradictions), with itself over builds (conformance, byte-stable), and across substrates (Appendix B's profile per kernel; the differential at T5). None of these is the kernel grading itself: `cad-inspect` (our STEP reader — counts, face kinds, an exact box, volume where the geometry allows, element identity by content hash; no kernel) reads the realised tier independently, and the facts carry its read beside the kernel's (`inspect.bbox` beside `body.bbox`). **The asymmetry with bpmn-lite (owner, 2026-10-29):** there we designed the data model and the engine, so the file is ours; here we are given both, so the file is the kernel's snapshot in time — half of the position the lexicon moves over (the other half the intent graph), read for facts and never for intent.

A claim of coverage in the README names which of the four it is making. None of them is "all CAD functions": the lexicon grows to what a design needs said, and this section's second table is the record of what it has chosen not to say.

## Testing and gates

Every word lands red then green, with small tests that assert facts, not file contents.

- **Checker tests (no FreeCAD):** parse errors with spans, unresolved names, unit mismatches, and predicted sketch DoF, e.g. a rectangle missing one dimension reports under-constrained by 1.
- **Build tests (headless FreeCAD):** solve state, feature health, solid count, volume and bounding box against values computed in Rust.
- **Red tests for intent gaps:** a deliberately broken source must fail loudly, as `under_constrained_sketch_is_caught` does today.
- **Lowering golden tests:** the emitted operations for a word are stable and reviewed, so a lowering change is visible in diff.
- **Gate:** `cargo test` in release and debug on the Mac. Volume and fuzz runs are tranche-exit only.

### Fuzzing is designed in

The lexicon is a functional domain language, and that is what makes it fuzzable: every invariant written for another reason is an oracle a fuzzer can test against without a human. Fuzzing has three tiers, each with its oracle (ruled 2026-10-22):

| Tier | Inputs | Oracle | Where it runs |
| --- | --- | --- | --- |
| 1 Reader and checker | Token-level mutation of examples and random streams (`cad-vocab/examples/fuzz.rs`, seeded) | No panic; every input a clean program or a diagnostic inside the source | Tranche exit, 600 s |
| 2 Board properties | **Legal programs generated by walking `legal_moves`** with random typed operands: the game generates its own tests to any depth | After every step the Euler ledger balances and DoF is never negative; every reference Resolved or honestly Ambiguous/Lost; `check` of a prefix equals the prefix of `check`; lowering is deterministic and the emitted script has no branch; the solver's placement is consistent with the mates' joint table | A few hundred programs with a fixed seed in the gate; volume at the exit |
| 3 Differential against the kernel | Generated legal designs, built | Predicted equals fact for every feature; every contradiction is a catalogue bug or a kernel behaviour to record; the undecided fraction (Law 14) measured | Tranche exit only; the register's input |

The MCP server is fuzzed at the protocol level (malformed and adversarial JSON-RPC: no panic, an error answer every time). Mutation alone is shallow (at T3 exit 92% of mutated inputs died at a diagnostic); the generator is what reaches deep board states, and its seed makes every claim re-runnable by a reader.

## Open decisions

Q1, Q2, Q8, Q12, Q13 and Q16 are ruled. Q9 is settled by construction at the T1 entry gate, and Q3, Q4 and Q5 by what T2 and T3 built (Status). Q14 and Q15, opened at v0.2 by "Design intent", are open. Q16, opened 2026-12-15 by the proa's first run at 39 ft, is open. Q6, Q7, Q10 and Q11 have no ruling recorded here.

| # | Decision | Options | Recommendation | Ruling |
| --- | --- | --- | --- | --- |
| Q1 | Surface syntax | Declarative named entities; concatenative (FORTH-style); hybrid | Concatenative. A FORTH-style word stream; the reader emits dsl-ast TypedAtoms, so the dependency graph is recovered from word contracts rather than declared syntax | Ruled 2026-10-19: concatenative, under the vocabulary discipline above |
| Q2 | Relationship to the existing `dsl` / SemOS work | Standalone crate; CAD as a domain pack on the SemOS DSL core | CAD is a domain on the dsl core. New concatenative reader in cad-vocab; dsl-ast AtomBag, dsl-diagnostics, semantic-decision-contracts and sem-os-walk reused by git tag, as the CA engine does | Ruled 2026-10-19 by consequence of Q1 |
| Q3 | Source of property schemas for typed lowering | Extract from C++ `ADD_PROPERTY_TYPE` macros; introspect a running FreeCAD (`PropertiesList`, property types) | Introspection, pinned per FreeCAD version, cross-checked against source | Settled by construction at T2: the schema probe pinned at `substrate/1.1.4.json` (Status) |
| Q4 | Assembly | FreeCAD Assembly workbench via Python joints; runtime mate solver lowering to App::Link | Runtime solver (law 7) | Settled by construction at T3: the runtime solver (Status) |
| Q5 | Topological naming | Rely on FreeCAD's element maps; resolve references in Rust from geometric queries | Rust-side named references, lowered to element-map names, with a check that they still resolve after rebuild | Settled by construction at T2: named references resolved in Rust (Law 10; Status) |
| Q6 | Escape hatch | None; marked raw-substrate word | Marked raw word, counted in every report | |
| Q7 | Live GUI backend | Headless only; plus an RPC addon in the GUI | Headless in T1; live backend in T2 | |
| Q8 | Repo and name | New repo; inside an existing workspace | ~/dev/cad-engine, SemOS core by git tag only, CA repo laws carried over, local release+debug gate | Ruled 2026-10-19 |
| Q9 | CAD domain model | Adopt FreeCAD's document meta-model; adopt STEP 10303-108/111; define our own typed component graph | Own model, lowered to FreeCAD; STEP 108/111 read for vocabulary and edge types only | Settled by construction at the T1 entry gate |
| Q10 | Realised-state tier | Rebuild on every check; cache build facts against the source hash; speculative scratch builds | Cache facts per source hash, invalidated downstream of an edit; scratch builds in the REPL for speculative legality | |
| Q11 | Fit with SemOS and Sage | CAD state as a SemOS data domain with the lexicon as verbs; separate system | Prototype the intent tier in SemOS once Q1 and Q9 settle; test whether SemOS can hold the realised tier | |
| Q12 | Board engine as a shared core | New core crate built against CAD, later adopted by CA and UBO; extend the constellation DAG in place; CAD-only graph | New core crate, CAD first, CA and UBO as paper walk-throughs during design | Ruled 2026-10-19: current DAG will not do it; capability is shared |
| Q13 | The brief's words (level 1) | Candidates in the worked example: a requirement word with three forms (`at-most`, `at-least`, `target`), a word for one part moving on another, named states, a part's material and process, guidance, a load case | Names in the designer's words, saying what and never how; each word lands only with a design that uses it | **Ruled 2026-12-02 (owner):** the verb names what the statement does in the brief: `define`, `limit`, `require`, `choose`, `prefer`; the subject is a path, the product then its parts (`proa.external-envelope.width`); the shape is verb, subject, then named values, with `:when` for the state on trial; a sixth verb, `connect`, joins one assembly or part to another; a limit not met does not stop the build and is noted on the design. Built 2026-12-02 to 2026-12-07; `realise` was added for a drawn design, and `require` was built from boxes on 2026-12-14 ("The design brief"). What the board checks (locked, clear, resting on) is a condition on a noun, added with the design that needs it. Evidence from T8.4 (cad-core-038), where each of these had to be a hand-written test: a requirement names two bodies and a state ("these two do not move on each other when sailing"); a turn needs its axis and its range; a distance at the end of a travel is a target; a sweep needs stations between the ends; "by one person, afloat" is not testable. From T8.7 (cad-core-041): "the ama cannot swing fore and aft" could not be asked of the board at all, because the beam halves are placeholders and the board does not close a loop through one. From T8.5 (cad-core-039): a freedom is denied by name, not by its absence from a list; a part's rise is a comparison between two states; "at least" is a bound on a travel, and only the range written is checked. |
| Q14 | The first draughting pack (level 2) | Machined and fabricated metal (what `shop.cad` already begins); laminated composite (the proa's beam: vacuum-bagged GRP with carbon) | Whichever the first T8 design needs; a second process on the same brief is the test that the brief did not change | Open. What it must provide is in "Where the knowledge lives": purpose-named words, standards tables and arithmetic behind them, and checks that belong to a word. Evidence (cad-core-038, cad-core-039): two fittings took thirty-seven definitions, because the seven-word limit counts labels and breaks one draughtsman's action into shape-named pieces; how a purpose-named word is measured is ruled with the pack. |
| Q15 | Requirements that need loads | Record them and report "not yet testable"; add an analysis step as a further referee beside the kernel | Record only; an analysis referee is its own tranche with its own V&S section | |
| Q16 | The known unknown: the interface and its position kept apart (owner, 2026-12-15; "The design brief") | (a) As now: one line says an interface's specification and where it lands; it is placed only when the part behind it has a box; its box stands as its host stands. (b) A stated interface is placed on its host whatever is behind it; its specification and its position are separate statements; its box stands with the part that brings it, and moves with it | (b). It is what interim design needs: the drive undesigned, its flange specified and placed, and the arrangement free to be moved while the specification holds. It brings the brief into line with Law 12, by which a placeholder declares its interfaces and layout proceeds against it. Cost: ruling 2 on cad-core-060, that a connection's box stands as the part it lands on stands, is reversed | **Ruled 2026-12-15 (owner): (b).** Option (c) of this row's first wording, a volume reserved for an unknown part, misread the owner and is withdrawn. Where on its own part an interface sits, other than the middle of a face, lands with the design that needs it. **Built 2026-12-15** (cad-core-068); where an interface sits on its own part is said by the interface itself (cad-core-070) |


## How this is built: the spec drives the implementation

An implementation is a snapshot of what the code does; it carries no intent. An AI pointed at a codebase can say what it does, and only guess what it was for, and every change made against a guessed intent compounds the drift. So this programme keeps intent as a first-class artefact beside the code and makes it the thing that directs the work (ruled 2026-10-23):

1. **One V&S, the only intent document.** What the system is for, the laws it must never break, the open decisions and their rulings, the appendices regenerated in place. Multi-owned and living; nothing of intent lives anywhere else.
2. **A dispatch per tranche, one owner from there down.** A scoreboard of intent items against execution; each item cites a dated ruling or a ratified section, never an open discussion; the plan drives the sessions, a finding never does.
3. **Sessions execute a prompt that names its rulings.** One commit per step, each behind a tiered gate the compiler and scripts enforce (format, lints, the public-API ratchet, the tests that prove the tranche still works); the full suite, fuzz and volume only at a tollgate.
4. **Receipts are the contract.** What was done, the files, the tests, every deviation with its reason, every open question, whether a halt condition was met. A session stops rather than guess when a question changes a law or a ruling.
5. **Rulings close the loop.** The owner reads the receipt, rules on each question, amends the V&S or the dispatch, and the next prompt carries the rulings. Nothing is applied by frequency or by a session's preference; every change to intent has a date and an author.
6. **The sessions are an instrument.** A generator finds where the board over-refuses, the ratchet finds surface sprawl, the ledgers find a wrong prediction, and each becomes a ruling, not an opinion.

What this buys: velocity that does not cost quality (cad-engine: four working days from an empty repository to a tested, fuzzed, byte-stable system that draws and dimensions a mated assembly from source, 24 receipts, every one ruled); an implementation whose every commit can name the sentence of intent it serves; and a handover that is the operating record itself, so a new reader, person or agent, continues from the scoreboard rather than dissecting the code. The same method built the corporate-actions and KYC/UBO boards; this document is the third instance, and the CAD file's lack of intent is the same problem the method solves for software.

## The viewer link

Superseded 2026-10-31 by "Direction: a kernel-direct substrate" (Substrate findings). The requirement is unchanged: the designer must see what was built and be able to point at it. The answer changed: the feedback is a rendered snapshot (the kernel's meshes carrying part names, in a browser viewer that looks and selects but does not edit), so no CAD application's GUI is needed in the loop. Three things carry over from the v0.1 text: a selection goes up to Sage as a board reference; a change comes down as a source edit and a re-render; a hand edit made in any CAD application is never absorbed silently and is read as a proposed move (Snapshot and intent). The FreeCAD GUI addon and journal capture described at v0.1 are not pursued.

## The register

The drawing office keeps a register; so does the board. Every build is proof-carrying, so every build leaves a structured record: per step, predicted or settled or contradicted; every refutation with its facts; every reference's resolution; every rehearsal fork kept or discarded; kernel calls against budget. That corpus (`conformance/*.facts`, the forks in each outcome, the receipts) is the feedback loop's input, and the register is the batch pass that reads it (ruled 2026-10-22 as a V&S capability).

| Pattern in the register | Meaning | Where the change lands |
| --- | --- | --- |
| A step class always `settled` with the same delta under the same stated conditions | A prediction we could make but do not | Appendix B: a catalogue row with its condition, promoted from "the kernel's to say" to predicted |
| Refutations recurring with a describable precondition (a fillet radius at or over half the wall; a cut within tolerance of an edge) | A kernel failure predictable from source | A check rule: a C-code with the condition stated, refused before the oracle is asked |
| The same word sequence across designs | A missing word | A derived word in a pack: the shop vocabulary growing by factoring |
| Words whose steps are refuted far more than others | Realised risk by word class | Rehearsal budget allocation; `legal_moves` ordering |
| Ambiguous or Lost clustering on a reference shape | A naming weakness | Provenance or interface design, targeted |

Two rules make the loop safe. Nothing is applied automatically: the pass emits proposals with the runbooks that support them, in the dispatch's shape, and the owner rules on each as on a receipt. And a promotion is a stated condition the ledger or checker verifies, never a frequency: "held in 40 of 40 runs" is evidence for a rule, not the rule (Laws 10 and 14). The register runs offline, at a tranche exit, over everything built since the last; it never feeds `legal_moves` without a ruling in between. SemOS decision contracts are the shape of a proposal; the CAD register is the richest instance because its oracle gives exact facts.

## The journal as oracle

FreeCAD's GUI does its work by emitting Python sentences (`doCommand`), with a minority of commands calling `addObject` directly (Appendix A). The journal is therefore a near-complete record of UI action → object → property, and it serves two purposes. **Test oracle:** record the journal (FreeCAD's macro recorder) while a human performs an operation in the GUI, normalise names and numbers, and diff it against what the lowering emits for the same word; every new word gets this check. **Reverse mapping:** a reader for the journal subset the lowering emits turns GUI actions into words, which is how the viewer link offers GUI edits back as source diffs. A word's lowering is a table-driven expansion into journal sentences (the macro reading of `cad-lower`). Ruled 2026-10-20.

## Status and evidence

**Since v0.3 (2026-12-15 and 16):** an interface said on its own part, clicked to its other side and held to match; a domain, and designs made from it; the MCP server has thirteen tools; the lexicon is still 87 words. The crates are to follow the capabilities (owner, 2026-12-16: "crates for domain capabilities", nouns being "the shared crates"; AGENTS rule 16), the reason being the agent, which should find its seam by reading one small surface: the first crate made by that rule is `cad-document`, what a kernel is handed and what it hands back, a noun crate depending on nothing else in the workspace, so that the compiler now keeps the FreeCAD emitter from reaching the board, the lexicon or the lowering (cad-core-076, 077); the public functions stand at 696 against 759 at the audit; a second audit and the refactor it leads to are planned.

**Status at v0.3 (2026-12-11).** The lexicon is 87 words (Appendix F): 79 at the instruction level and 8 of the brief. Three corpora, 120 designs, are built from one source on FreeCAD 1.1.4 and on Fusion, with one facts file for each kernel. The Fusion record is at 2707.1.23. Fusion updated itself from 2706.1.17, and on 2026-12-14 all 120 designs were built on the new version and 20,082 facts compared with the old record, none differing, before it was adopted (cad-core-064): Law 13 tested by the kernel moving itself. The brief level is built and joined to the drawn design: a brief is checked and drawn with no kernel in about a millisecond, and the 8 m proa's drawn platform realises its brief and builds `breached` on both kernels, the drawing and the brief having drifted apart, which is reported and not mended here. The app's three parts are built, and its test, the toolroom lathe's V&S read cold into a first brief, was run on 2026-12-03. T8 is not exited. The paragraph below is the record at v0.2.

**Status at v0.2 (2026-11-17).** The lexicon is 79 words (Appendix F), all at the instruction level. T6 and T7 are closed: the generic lathe and the toolroom lathe are drawn whole from source on FreeCAD 1.1.4. T5: 102 designs are built on Fusion 2706.1.17 (ShapeManager) from unchanged source, 14,660 facts with the same statuses as on OCCT, the kernel profile verified (Appendix A2); T5 exited on 2026-11-17 (receipt cad-core-037). T8.0 and T8.1 are closed.

**The app (owner, 2026-12-02): "no UI: intent is verbal", and it is a Claude conversation.** The designer talks; the AI edits the brief, has the engine check it, and shows the result. What that needs beside the engine: a picture of the boxes, the engine reachable from the conversation, and the agent's standing instructions. All three were built by 2026-12-07 ("The design brief": the app).

**Not yet evidenced.** (1) The draughting set as a pack: purpose-named words carrying standards data and checks (Q14); and a requirement judged on a drawn design. (2) Drawings laid out without hand-given positions. (3) The loop of "Direction": a design draughted through validated moves alone, with no editor (T8.3). (4) OCCT in-process (T8.2). (5) Any requirement that needs loads. (6) A brief carried from one version of its V&S to another by the delta: in hand on the proa, from v0.19.

The entries below are the record at each earlier exit and are not restated.

**T3 closed 2026-10-22** (receipts cad-asm-000 … cad-asm-007; EOP-DISPATCH-CAD-T3): parts as units and cross-document links; mates on interfaces with the ISO 286 fit, the assembly DoF ledger and the runtime solver (Law 7; 100 of 100 mates solved at volume, mobility 0); sub-assemblies, the nested BOM, balloons and a spreadsheet table on an ISO sheet; `:or` choice points with rehearsal by fork under a kernel budget; the legal-move generator reaching all 50 words, tier-2 properties over 15 M ledgers, protocol fuzz; the typed table carried three more layers with no method family returning, and the board-core boundary is proposed (T4). 608 tests. The T3 exit found the board over-conservative in three places (T4.0), which is Law 14's liveness measure doing its job.

**T2 closed 2026-10-21** (receipts cad-t2-000 … cad-ref-007; EOP-DISPATCH-CAD-T2). On Adam's Mac (macOS 27.0.1, arm64, Rust 1.98.1, FreeCAD 1.1.4, OCCT 7.8.1), 464 tests green in debug and release plus 3 GUI-renderer tests run under `FREECAD_GUI`; the public-API ratchet is in the gate.

- **Lexicon:** 37 words across layers 0–9; concatenative reader and checker; named references with Resolved / Ambiguous / Lost / Pending; frames on any planar face; datums; footprints; interfaces (bore, journal, shoulder, face, bolt-circle, bolt-pattern) with ISO 286 fits, resolved and checked at the tip; `?` unknowns and `tbd` parts (Law 12) with class-bounded symbolic carry; sheets, views, third-angle groups, sections, dimensions with read-back, DXF/STEP/STL/FCStd headless and SVG/PDF/PNG through the GUI renderer.
- **Proving ladder:** plate (T0) → spindle housing with interfaces and its dimensioned drawing on an ISO 5457 A4 sheet, byte-stable from source (T2 exit).
- **Ledgers:** Euler delta per reaction, computed and catalogued (Appendix B, `--check`); sketch DoF; assembly DoF table (unused until T3). The ledgers found two wrong predictions during T2 (a notch predicted as a hole; a profile reaching the pad's edge), both now the kernel's to settle.
- **Detectors (Law 13):** recipe hashes over 18 lowering targets (Appendix A; against FreeCAD 1.0.0, 17 moved), schema probe pinned at `substrate/1.1.4.json` with `SubstrateDrift`, conformance baseline `conformance/1.1.4.facts` (438 facts, 0 contradicted). A FreeCAD 26.3 run awaits a binary.
- **Volume run (T2 exit):** 24 M fuzzed inputs in 600 s, 0 panics after three fixes (two negative magnitudes, one count overflow); 9 examples × 5 builds byte-stable; a 64-hole, 8-datum housing checks in 0.35 ms and builds in 4.35 s.
- **MCP:** `vocabulary`, `check`, `build`, `legal_moves`, `interfaces`, `queries`, `export`, `render`; the T1 exit was a Zed agent writing the housing from `vocabulary` alone.
- **Known limits:** planar cuts in sections (wall thickness) are an explicit Law 8 gap; title-block fields show the template's defaults until T3.0; the GUI renderer is macOS-tested only.

---

# Appendix A — Substrate map: FreeCAD 1.1 UI command → object model → layer → DSL word


v0.1 · 2026-10-20 · extracted mechanically from FreeCAD `main` at `871850d` (the source the V&S substrate findings used), checked against FreeCAD 1.1.4 on the Mac. Parent: EOP-VS-CAD-DSL-001 (Substrate findings; Law 4, Law 13). This is the map the lowering is written against; it is re-extracted at a FreeCAD version bump (Law 13 conformance).

## Reading the map

FreeCAD's GUI commands do their work by emitting Python strings (`doCommand`) or by calling `addObject<T>` directly, so the GUI source is a complete record of which document objects each UI action creates and which properties it sets. The DSL does not drive commands (Law 4); it lowers to the same objects and properties. For each workbench the questions are: which object types exist, where they are created (Gui C++ via the journal, App C++, or Python), what the GUI sets on them, and which DSL word covers them.

"Layer" is where the *creation and configuration logic* lives. The object's own behaviour (recompute) is C++ in every case below except where marked Python.

## TechDraw (drawings) — in depth, for T2.4a and T2.4

Every TechDraw object is created from C++ (no Python creation anywhere in the module). Three things are not available headless and shape the executor design:

| Capability | Layer | Headless (`freecadcmd`) | Note |
| --- | --- | --- | --- |
| Page, template, views, projection groups, sections, details, dimensions as objects with computed values | App C++ | yes | `DrawViewDimension::getDimValue` and formatted value are App; `DrawViewPart` geometry (HLR) is App |
| Page export to DXF | App C++ (`TechDraw.writeDXFPage`, `DXFOutput`) | yes | whole page incl. views; dimensions as DXF entities |
| Single view edges as SVG | App C++ (`TechDraw.viewPartAsSvg`, `SVGOutput`) | yes | edges only; no template, no dimensions |
| Page as SVG or PDF (template + views + dimensions + annotations) | **Gui** (`MDIViewPage::saveSVG`, `QPrinter`, QGraphicsScene) | **no** | needs the GUI renderer: the live backend (V&S Q7), i.e. the `FreeCAD` GUI binary run with a script that opens, exports and quits |
| Dimension label placement, balloon placement | Gui (`QGIViewDimension`, `QGSPage`) | partly | a dimension's `X`/`Y` and a balloon's `OriginX/Y`, `X`/`Y` are App properties the lowering sets and reads back (T2.4, T3.4); the GUI's placement rules are copied, not called |
| Parameters (preferences) | App C++ (`ParamGet`) | yes | a `freecadcmd` run saves its parameters into the user's own `user.cfg` on exit, so a preference set in a script leaks into the user's FreeCAD; the engine runs every headless process with its own settings file (`-u`, pinned under `substrate/`) (cad-asm-005) |
| DXF of a page | App C++ (`writeDXFPage`) | yes | writes DrawViewPart, DrawViewAnnotation and DrawViewDimension only: no balloons, no spreadsheet table (Law 8 gap, ruled 2026-10-22) |

Consequence for the lexicon: a drawing's *model* (sheet, views, dimensions, their values) is built, checked and verified headless, and its DXF is exportable headless; `export svg|pdf` is a GUI-renderer step, run and verified separately. The V&S table's `render`/`export` tools must say which.

### Object recipes (what the GUI sets; the lowering sets the same)

| UI command | Objects created | Properties the GUI sets | Layer | DSL word |
| --- | --- | --- | --- | --- |
| TechDraw_PageDefault / PageTemplate | `TechDraw::DrawPage`, `TechDraw::DrawSVGTemplate` | `Page.Template = template`; `Template.Template = <svg path>` (A4/A3 ISO templates ship under `Mod/TechDraw/Templates`) | Gui C++ direct `addObject<T>` | `sheet` (T2.4a) |
| TechDraw_View | `TechDraw::DrawViewPart` | `Source = [solids]`, `XSource`, `Direction`, `XDirection`, `Scale`, `ScaleType`; then `Page.addView(view)` | Gui C++ journal | `views` (one side; `view` removed at T8.0) |
| TechDraw_ProjectionGroup | `TechDraw::DrawProjGroup` (+ `DrawProjGroupItem` per projection) | `Source`, `XSource`; `addProjection('Front')` then others; `Anchor.Direction/RotationVector/XDirection`; `ProjectionType` (First/Third angle) | Gui C++ journal | `view front top right` → one group (T2.4a) |
| TechDraw_SectionView | `TechDraw::DrawViewSection` | `BaseView`, `SectionDirection`, `SectionNormal`, `SectionOrigin`, `SectionSymbol`, `CutSurfaceDisplay` (on 1.1.4, under the GUI renderer, `CutSurfaceDisplay`/`FileHatchPattern` alone do not hatch: the cut face's ground is the view provider's default (`HatchColor`/`GeomHatchColor` fall back to (0,1,0,0) when no preference is set) and only `CutSurfaceDisplay = 'Color'` + `CutSurfaceColor` is obeyed — cad-core-021-R4, nine experiments) | Gui C++ (TaskSectionView) | `section-view` (T2.4) |
| TechDraw_DetailView | `TechDraw::DrawViewDetail` | `BaseView`, `AnchorPoint`, `Radius`, `Reference` | Gui C++ (TaskDetail) | T2.4 |
| TechDraw_*Dimension (Length, Horizontal, Vertical, Radius, Diameter, Angle, 3PtAngle, Area) | `TechDraw::DrawViewDimension` | `Type ∈ {Distance, DistanceX, DistanceY, DistanceZ, Radius, Diameter, Angle, Angle3Pt, Area}`, `MeasureType ∈ {True, Projected}`, `References2D = [(view, 'Edge3'), …]` (or `References3D`), `FormatSpec`; then `Page.addView(dim)` | Gui C++ (`dimMaker`) | `dimension` (T2.4a): references are our Resolved edges mapped to the view's 2D edge names — a second resolution step, view-side |
| TechDraw_ExtentDimension | `TechDraw::DrawViewDimExtent` | via `DrawDimHelper` (App C++ builds Python strings) | App C++ | later |
| TechDraw_Balloon | `TechDraw::DrawViewBalloon` | `SourceView`, `OriginX/Y`, `X/Y`, `Text`, `BubbleShape` | Gui C++ (`QGSPage::createBalloon` for the placement rule) | `balloon` (T3.4); a `tbd` instance's bubble is square |
| TechDraw_SpreadsheetView | `Spreadsheet::Sheet` + `TechDraw::DrawViewSpreadsheet` | cells by `Sheet.set` (App C++), `Source`, `CellEnd`, `Scale`, `X/Y` | App C++ | `bom-table` (T3.4); every cell quoted as text to escape locale formatting |
| TechDraw_LeaderLine, RichTextAnnotation, Annotation | `DrawLeaderLine`, `DrawRichAnno`, `DrawViewAnnotation` | leader creation builds Python strings inside App C++ (`DrawLeaderLine.cpp`) | App C++ / Gui | later |
| TechDraw_Hatch / GeometricHatch | `DrawHatch`, `DrawGeomHatch` | `Source`, `HatchPattern` | Gui C++ | T2.4 sections |
| TechDraw_ExportPageSVG / PDF | none | GUI render | Gui | `export` via the live backend |
| TechDraw_ExportPageDXF | none | `TechDraw.writeDXFPage(page, path)` | App C++ via Python module | `export dxf` headless |

Observed trap (cad-ref-005): TechDraw 1.1.4 with `MeasureType True` measures from one 3D edge or from two 3D vertices, and gives 0 between two edges; with `References2D` only it gives 0. The lowering therefore sets both reference sets and draws a two-line dimension between vertices (the lines' feet). A dimension's value is read back and refused if it is not the board's own number.

Observed trap (cad-core-003, FreeCAD 1.1.4): the Sketcher solver returns a constrained corner as 2.0 in some processes and 1.9999999999999998 in others for the same script (a dovetail flank of 9 over 4 reproduced it; 8 over 4 did not), so BREP bytes differ run to run below 1e-15; the conformance normaliser rounds BREP coordinates to 1e-9 before hashing (ruled 2026-10-24), and the finding is a candidate upstream report beside the hex-index one.

Observed traps (cad-core-002, FreeCAD 1.1.4): a `PartDesign::Groove`'s tool shape (`AddSubShape`) keeps no element history to its sketch, so a cut's faces name no element and resolution falls back to a subset test until the tool shape's own topology is reported (T4.3); and the element index of a face generated from an edge is written in decimal digits that read back as hexadecimal (element 10 comes back as `g16`), undone in `cad-freecad` and unit-tested, a wrong decode making a reference Ambiguous, never wrongly Resolved.

Observed trap (cad-core-000, FreeCAD 1.1.4): the first `exportPageAsSvg`/`exportPageAsPdf` of a page after it is opened can write its balloons' bubbles unfilled (the bubble item's brush not yet set; about 18% of renders, independent of settle time); any later export of the same page fills them. The renderer reads the fill back from the scene after each export (it agrees with the file), refuses an unfilled page, and on its retry writes the page once to a primer before the write it keeps (60 of 60 filled). A substrate fact, not the board's. Also: recompute success is not validity; FreeCAD runs `BRepCheck` only on request, so an invalid solid can stand `Up-to-date` until a later feature fails on it; the engine reads `isValid` itself (Law 14). Also (cad-core-010, ruled 2026-10-25): `Shape.BoundBox` of a solid with a spherical or toroidal face is not exact — it bounds the surface's control geometry, not the face (a torus R 20 r 5 reads ±27.06 against the solid's ±25); `cad-inspect`'s box is exact over the edges and says `bulging` where a face may pass them, and the conformance facts carry both (`body.bbox` the kernel's, `inspect.bbox` ours). A dimension never reads a bbox.

Observed fact (cad-core-017, FreeCAD 1.1.4): `Part.read` of a STEP holding several bodies gives `Solids` in the file's order, as `cad-inspect` reads them; `import … :as` names the body and the lowering takes `Solids[k]` by that order, the fixture holding each body's volume and box.

Observed trap (cad-core-025-R2, -026, FreeCAD 1.1.4): a `groove` whose section ends on the solid's faces (coplanar ends: a blind socket's floor, a receiver ending on a plate's faces) is not byte-stable run to run — the cone's parameterisation flips; a section run 1 mm past each face is stable over six fresh-store builds. The toolroom's sockets are written through; a Law 8 row says so for blind ones.

Observed trap (cad-core-026 finding 3, reproduced at cad-core-027 step 0, FreeCAD 1.1.4): a turned profile whose slanted line (a `taper`) meets the next line at a coincident point is not byte-stable run to run under load. The emitted sketch is exact (`LineSegment(V(-30,36.25),V(0,40))`, the next starting at `V(0,40)`); the solved sketch the document stores holds that shared point at x 9e-16 in one state (the usual, `qsm-cassette` digest 13e362…) and at x 0 in the other (3df283…), and the revolve's surfaces, the pockets after it and the document follow (15 `.FCStd` entries). Twelve builds on a quiet machine (six fresh processes, three repeats in one, two whole-corpus runs) gave the usual state every time; under fourteen busy cores the other came 1 in 6, and 2 in 18 with `OMP_NUM_THREADS=1` (not OpenMP). The likely mechanism, unproven: a slanted segment's end is rebuilt from its line (a point and a unit direction) and carries last-bit noise, the next segment's start is exact, and the sketcher keeps one of the two for the coincident point by an order the run does not fix. Not the emitter's: the script is the same bytes in both states (the run store keys on it). Fixed at the emitter (cad-core-027-R2 step 0e, ruled on cad-core-027 OQ2): the noise is the kernel's own — `Part.LineSegment(V(-30,36.25),V(0,40)).EndPoint.x` is 9.4e-16 before any solve — and the race was the solver's choice between that and the next line's exact start, joined by a coincidence. Where a slanted line meets a line the lowering now pins the slanted end at its own exact coordinate, the one the next line starts at, and emits no coincidence: 24 of 24 sketch solves and 12 of 12 builds under fourteen busy cores in one state (the exact one, 226391…), against 3 of 24 and 1 in 6 before. The Law 8 row is retired.

Observed trap (T1.3/T2.1 receipts and this map): TechDraw's own App code builds Python strings for leaders, dimension helpers and view cleanup (`runStringArg`). The lowering never calls those paths; it creates the objects and sets the properties above directly, so a change in those helpers cannot reach the DSL (Law 13).

### Explicit gaps (Law 8)

| Capability | What the DSL does today | Where it is | Ruled |
| --- | --- | --- | --- |
| A blind turned socket (a `groove` whose section ends on a face) | Built, but its floor's bytes are not stable run to run under 1.1.4 (Appendix A); the toolroom writes its sockets through | `groove` (`cad-lower`); the substrate | a Law 8 row (cad-core-026 finding 2): refuse-or-warn at check when a section ends on a face is T7.3's to propose |
| A bill whose rows are its parts' own, and an assembly's views, at the bare check | Ruled in the build's check where the parts' boxes and rows are known; the bare check says nothing of them | `check` (`cad-vocab`) | a T7 row (cad-core-021-R4 OQ4): the bare check names them `Pending` on the parts |
| A sheet whose table or view overruns its frame (the lathe GA's parts list over the front view and past the foot; the feed's views past the frame; the headstock's section over its title block) | Not checked: the board places what the source says and the kernel draws it; the fault is seen only in the picture | `sheet`, `view`, `bom-table` (`cad-board`, drawing) | ruled 2026-10-27 on cad-core-020 OQ1: refused at check (a table or view must lie inside the frame, the title block excluded) — T6.7b; the GA's bill moves to a second sheet |
| Balloons that touch or overlap a view; balloons of instances sharing a centroid in one view lie on one another (the bed's three plates, cad-core-025-R4) | Not checked; `balloon` takes no placement | `balloon` | a Law 8 row (cad-core-020, -025-R4); a `:at` offset or spreading is T7.5's when a sheet needs it |
| A section's cut faces drawn solid, not hatched | Under the GUI renderer the cut face's ground is a view-provider default no App property reaches (Appendix A, `TechDraw_SectionView`); the lowering can set the hatch pattern but not make it show | the GUI renderer's script (`cad-freecad`, `render_to_python`), not the lowering | ruled 2026-10-27 on cad-core-021-R4 OQ1: (c) for the T6 exit — the hero sheets have no section and the sub-assembly sheets say so in their READMEs; (a) renderer-side at T7 when a toolroom sheet's section must be read |
| A pad's side face partly fused with another's; a pad from a face sketch with a selector on it; a hole's walls cut in two by a later pocket (one cylinder cut into two faces is one wall) | Ambiguous at check, each saying why — `select` changes | `select` (`cad-board`) | carried to T7 (ruled 2026-10-26 on cad-core-019 OQ2); the toolroom lathe's own examples are their red |
| A thread's callout in a part's own view or section | Refused at check (`NoCallout`): a callout is one instance's threaded interface seen side-on in a view of the assembly; a part's view dimensions the faces it draws and draws no designation | `dimension` (`cad-vocab`, drawing pack) | ruled 2026-10-26 on cad-core-018: stands |
| Edge-on circles in a general view, everywhere they appear | Lost in the view; drawn in the section (the "turned part's lengths" row) | `resolve_in_section` | carried to T7, when the toolroom lathe hits it |
| `walls-of` on history complete (two equal coaxial holes) | Ambiguous; the second pattern is turned off the first's line | `select` | carried to T7 |
| `nearest` to a side face with earlier pads' sides in play; `walls-of largest` over a through dovetail; a second face sketch on a notched face; a face sketch's frame on a merged face and its sign (`centre-of` on a merged face is the merged face's centroid — the headstock cheek's bearing centre dropped 10 mm, cad-core-025-R2 finding 1) | Ambiguous at check, each saying why; the sketch's axes are now served in `outline` (P3) | `select`, `sketch` | carried to T7, each when a part needs it |
| A bolt layout of one (`:count 1 off`, no pitch circle); a slot as a bolt layout | Refused at check | `expose` | carried to T7 (§5.6 clamp matrix will say which) |
| A `through` pocket cutting every solid in its way; a mirror pair on an import | Each refused or Ambiguous at check, saying why | `feature`, `select` | carried to T7 (the groove-past-ends and coplanar-merge clauses retired 2026-10-28 on cad-core-025-R2: a groove's face resolves within its element's span; a face fused flush with earlier faces resolves from its feature and reports the merge) |
| A view's extent at check from a made sub-assembly's last known box; the slanted-line solver order | Findings, not shown to be substrate; no Appendix A line | the board | carried; a row until proven |
| An assembly-level cut (bearing bores line-bored in situ; half-bores lapped on their base) | Not sayable: every feature is a part's own, in the part's frame | `feature` pack | T7.1 — `machined`, ruled at entry (brief §3.1, §5.5) |
| A dowel pair as one location (one round, one relieved dowel) | Two `pressed` dowels and a face on one pair are refused as over-constrained (6+6+3) | the joint reader (`cad-board`, mate.rs) | T7.2 — the dowel-pair row, no word (brief §5.5) |
| A zone that is not a part (tool, work, guarding envelope) on a finished design | Only a `tbd` takes an `:envelope` | `assembly` pack | T7.4 — the envelope row on `part`/`instance`, no word (brief §5.8, §9.15) |
| Design-level named values shared across files (the brief's figures) | A nominal lives on one interface; a figure is written in each file that uses it | `library` pack | T7.0 — `let` (brief §3.1, §5.3, §6) |
| Drawing annotation: surface finish, datum letters, notes, a detail view | Not sayable; the sheets carry dimensions, balloons and the bill only | `drawing` pack | T7.1/T7.5 — `finish`, `datum-mark`, `note`, `detail-view` (brief §5.2, §5.4, §5.6) |
| GD&T tolerance frames; tolerance stack-up | Not sayable | — | out of T7: the board states geometry, not tolerance (brief §9.6) |
| Stiffness, deflection, microslip, modal, thermal, preload, repeatability | Not geometry: the kernel cannot state them | — | out, by name: a `note` carries them on the sheet; the brief owns them (brief §9, §10) |
| A redundant mate closing a loop (the spindle's second bearing) | Refused at check (`MateRefusal::ClosedLoop`); the file places the spindle from one bearing and the interference check stands in for the second | `solve` (`cad-board`) | T4 exit: verify, do not solve (cad-core-005 ruling 3) |
| A turned part's lengths in a general view (edge-on circles projected only in sections) | Lost in the view; drawn in the section | `resolve_in_section` (`cad-board`, drawing.rs) | T4 exit (cad-core-005 ruling 7) |
| Two equal coaxial holes read as one cylinder (`walls-of` Ambiguous) | The second pattern is turned off the first's line in headstock-housing.cad | `select` (`cad-board`) | T4 exit: count faces by history (cad-core-005 ruling 4) |
| A distance-x or distance-y between two lines whose ends, on the side drawn, lie apart (across the view or along its line of sight) | Refused at the build (`DimensionMismatch`): TechDraw's True `DistanceX`/`DistanceY` is `Measurement::length()`, the 3D distance between the two references (`DrawViewDimension::getTrueDimValue`, 1.1.4), not their component along the view's axis; the board's number is the component and stands | the lowering of `dimension` (`cad-lower`: `Measured::True` for vertex pairs; `cad-board`, drawing.rs, the ends on the side) | T4 exit: lower vertex-pair distance-x/y as `MeasureType = 'Projected'`, which measures along the view's axis (cad-core-006 ruling 1) |
| A thread's helix | Not modelled: a threaded journal or bore is a plain cylinder at the major diameter carrying its designation as a nominal (`:thread Tr16x4`); the pitch is read from the designation, never from geometry; drawings show the thread by its designation, not its form — `dimension :kind thread`, one instance's threaded interface seen side-on in an assembly's view, the designation across the major diameter (cad-core-017) | `expose` (`cad-vocab`, interface pack); the joint reader (helical row) | ruled 2026-10-25 on cad-core-014: stays unmodelled until a substrate makes a helix cheap and a design needs its form |

### Extract from FreeCAD's source (generated)

<!-- BEGIN GENERATED by scripts/substrate-map.py: do not edit by hand -->

Read from FreeCAD `871850d` by `scripts/substrate-map.py`; each object a GUI command or task panel creates (`journal`: a `doCommand` sentence; `direct`: `addObject<T>` in C++; `interpolated`: a journal sentence with the type filled in at run time), and the properties it sets, through the helpers it calls in its own module (for TechDraw, also the page's scene, `QGSPage.cpp`, and the App setters a command calls on an object, `setOrigin`, `setReferences2d`, …).

#### TechDraw, per command (generated)

| UI command | Objects created (how) | Properties set | DSL word |
| --- | --- | --- | --- |
| `TaskComplexSection (task panel)` | `TechDraw::DrawComplexSection` (journal) | `BaseView`, `Caption`, `CuttingToolWireObject`, `Direction`, `Label`, `ProjectionStrategy`, `Rotation`, `Scale`, `ScaleType`, `SectionDirection`, `SectionNormal`, `SectionOrigin`, `SectionSymbol`, `Source`, `XDirection`, `XSource` | `section-view` (T2.4) |
| `TaskDetail (task panel)` | `TechDraw::DrawViewDetail` (journal) | `BaseView`, `Caption`, `Direction`, `Reference`, `Scale`, `Source`, `XDirection` | T2.4 |
| `TaskHatch (task panel)` | `TechDraw::DrawHatch` (journal) | `HatchColor`, `HatchOffset`, `HatchPattern`, `HatchRotation`, `HatchScale`, `Source` | T2.4 sections |
| `TaskProjection (task panel)` | `TechDraw::FeatureProjection` (journal) | `Source` | — |
| `TaskSectionView (task panel)` | `TechDraw::DrawViewSection` (journal) | `BaseView`, `Caption`, `Direction`, `Label`, `Rotation`, `Scale`, `ScaleType`, `SectionDirection`, `SectionNormal`, `SectionOrigin`, `SectionSymbol`, `Source`, `XDirection` | `section-view` (T2.4) |
| `TaskWeldingSymbol (task panel)` | `TechDraw::DrawWeldSymbol` (direct) | `AllAround`, `AlternatingWeld`, `CenterText`, `FieldWeld`, `Leader`, `LeftText`, `RightText`, `SymbolFile`, `TailText`, `TileColumn` | — |
| `TechDraw_3PtAngleDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_AngleDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_Annotation` | `TechDraw::DrawViewAnnotation` (journal) | `Owner` | — |
| `TechDraw_ArchView` | `TechDraw::DrawViewArch` (journal) | `Scale`, `Source` | — |
| `TechDraw_AreaDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_Balloon` | `TechDraw::DrawViewBalloon` (journal) | `OriginX`, `OriginY`, `SourceView`, `Text`, `X`, `Y` | `balloon` (T3.4) |
| `TechDraw_BrokenView` | `TechDraw::DrawBrokenView` (journal) | `Breaks`, `Direction`, `Source`, `XDirection`, `XSource` | — |
| `TechDraw_ClipGroup` | `TechDraw::DrawViewClip` (journal) | — | — |
| `TechDraw_DiameterDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_DraftView` | `TechDraw::DrawViewDraft` (journal) | `Direction`, `Scale`, `Source` | — |
| `TechDraw_GeometricHatch` | `TechDraw::DrawGeomHatch` (journal) | `Label`, `Source` | T2.4 sections |
| `TechDraw_HorizontalDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_Image` | `TechDraw::DrawViewImage` (journal) | `ImageFile`, `Owner` | — |
| `TechDraw_LengthDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_PageDefault` | `TechDraw::DrawPage` (direct), `TechDraw::DrawSVGTemplate` (direct) | `Template` | `sheet` (T2.4a) |
| `TechDraw_PageTemplate` | `TechDraw::DrawPage` (direct), `TechDraw::DrawSVGTemplate` (direct) | `Template` | `sheet` (T2.4a) |
| `TechDraw_ProjectionGroup` | `TechDraw::DrawProjGroup` (journal) | `Direction`, `RotationVector`, `Source`, `XDirection`, `XSource` | `views` (T2.4) |
| `TechDraw_RadiusDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_SpreadsheetView` | `Spreadsheet::Sheet` (journal), `TechDraw::DrawViewSpreadsheet` (journal) | `ClaimSheetAsChild`, `Source` | `bom-table` (T3.4) |
| `TechDraw_Symbol` | `TechDraw::DrawViewSymbol` (journal) | `Owner`, `Symbol` | — |
| `TechDraw_VerticalDimension` | `TechDraw::DrawViewDimension` (journal) | `MeasureType`, `References2D`, `References3D`, `RenderingExtent`, `StandardAndStyle`, `Type` | `dimension` (T2.4a; `:on`, `?` T2.4) |
| `TechDraw_View` | `TechDraw::DrawProjGroupItem` (journal), `TechDraw::DrawViewArch` (journal), `TechDraw::DrawViewImage` (journal), `TechDraw::DrawViewSpreadsheet` (journal), `TechDraw::DrawViewSymbol` (journal) | `Direction`, `ImageFile`, `RotationVector`, `Scale`, `Source`, `Symbol`, `XDirection`, `XSource` | `bom-table` (T3.4), `views`, an item by `front-of` / `top-of` / `right-of` (T2.4) |

#### Every workbench with GUI commands (generated)

| Workbench | Gui files read | Commands and panels that create objects | Created direct | journal | interpolated |
| --- | --- | --- | --- | --- | --- |
| Assembly | 2 | 0 | 0 | 0 | 0 |
| CAM | 2 | 3 | 0 | 6 | 0 |
| Fem | 31 | 30 | 1 | 22 | 11 |
| Import | 1 | 0 | 0 | 0 | 0 |
| Inspection | 1 | 0 | 0 | 0 | 0 |
| Material | 2 | 0 | 0 | 0 | 0 |
| Measure | 3 | 1 | 1 | 0 | 0 |
| Mesh | 1 | 7 | 3 | 4 | 0 |
| MeshPart | 2 | 1 | 1 | 0 | 0 |
| Part | 14 | 25 | 0 | 26 | 0 |
| PartDesign | 31 | 34 | 0 | 8 | 28 |
| Points | 1 | 2 | 2 | 0 | 0 |
| ReverseEngineering | 1 | 6 | 3 | 4 | 0 |
| Robot | 15 | 4 | 0 | 4 | 0 |
| Sketcher | 16 | 3 | 0 | 3 | 0 |
| Spreadsheet | 1 | 2 | 1 | 1 | 0 |
| Surface | 6 | 6 | 0 | 6 | 0 |
| TechDraw | 33 | 28 | 5 | 30 | 0 |

<!-- END GENERATED by scripts/substrate-map.py -->

### Recipe hashes, per lowering target (generated)

<!-- BEGIN GENERATED recipes by scripts/substrate-map.py: do not edit by hand -->

Read from FreeCAD `871850d`: each type the lowering creates (the recipe table in `crates/cad-freecad/src/substrate.rs`), followed into its App-side C++ class chain. Two hashes per target: the **set hash**, over the properties the lowering sets, each with its type and enumeration values, whose drift stops a build (`SubstrateDrift`); and the **chain hash**, over the class chain and every property declared along it, whose drift is informational (the build header's chain drift; `scripts/substrate-map.py --check`). A hash that is not the one this table carried before is marked changed.

| Lowering target | Class chain (App C++; the core `App` classes are hashed, not listed) | The lowering sets (declared in) | Set hash | Chain hash |
| --- | --- | --- | --- | --- |
| `PartDesign::Body` | Body > BodyBase > Feature | `Tip` (BodyBase, PropertyLink), `BaseFeature` (BodyBase, PropertyLink) | `2d29e70b430e` | `43af54f21c3d` |
| `Sketcher::SketchObject` | SketchObject > Part2DObject > Feature > AttachExtension | `AttachmentSupport` (AttachExtension, PropertyLinkSubList), `MapMode` (AttachExtension, PropertyEnumeration), `AttachmentOffset` (AttachExtension, PropertyPlacement) | `3d93997e9210` | `744470fec57a` |
| `PartDesign::Line` | Line > Datum > Feature > AttachExtension | `MapMode` (AttachExtension, PropertyEnumeration), `Placement` (GeoFeature, PropertyPlacement) | `b93e45a4ffad` | `05f9a95d79e3` |
| `PartDesign::Plane` | Plane > Datum > Feature > AttachExtension | `MapMode` (AttachExtension, PropertyEnumeration), `Placement` (GeoFeature, PropertyPlacement) | `5e37cad4c995` | `b1ac971c9ffb` |
| `PartDesign::Pad` | Pad > FeatureExtrude > ProfileBased > FeatureAddSub > FeatureRefine > Feature > Feature > PreviewExtension | `Profile` (ProfileBased, PropertyLinkSub), `Length` (FeatureExtrude, PropertyLength) | `6e35a0ea4d41` | `1fd801ba505c` |
| `PartDesign::Pocket` | Pocket > FeatureExtrude > ProfileBased > FeatureAddSub > FeatureRefine > Feature > Feature > PreviewExtension | `Profile` (ProfileBased, PropertyLinkSub), `Type` (FeatureExtrude, PropertyEnumeration), `Length` (FeatureExtrude, PropertyLength), `UpToFace` (ProfileBased, PropertyLinkSub) | `4e09d4b18413` | `28056ab4ada2` |
| `PartDesign::Revolution` | Revolution > Revolved > ProfileBased > FeatureAddSub > FeatureRefine > Feature > Feature > PreviewExtension | `Profile` (ProfileBased, PropertyLinkSub), `ReferenceAxis` (Revolved, PropertyLinkSub), `Angle` (Revolved, PropertyAngle) | `5753f73a7216` | `5a93e8bd8280` |
| `PartDesign::Groove` | Groove > Revolved > ProfileBased > FeatureAddSub > FeatureRefine > Feature > Feature > PreviewExtension | `Profile` (ProfileBased, PropertyLinkSub), `ReferenceAxis` (Revolved, PropertyLinkSub), `Angle` (Revolved, PropertyAngle) | `cf4895f3e6cf` | `3f054a9e6441` |
| `Part::MultiFuse` | MultiFuse > Feature | `Shapes` (MultiFuse, PropertyLinkList), `Refine` (MultiFuse, PropertyBool) | `c7d95cacc1fd` | `706195457c53` |
| `Part::Cut` | Cut > Boolean > Feature | `Base` (Boolean, PropertyLink), `Tool` (Boolean, PropertyLink), `Refine` (Boolean, PropertyBool) | `0377b6458bc9` | `fbb4b628ab32` |
| `Part::Feature` | Feature | `Shape` (Feature, PropertyPartShape) | `4ffd5da18ba3` | `10bd3cf2a12c` |
| `Part::MultiCommon` | MultiCommon > Feature | `Shapes` (MultiCommon, PropertyLinkList), `Refine` (MultiCommon, PropertyBool) | `afc1d3a00ba5` | `2e08d1739330` |
| `PartDesign::Fillet` | Fillet > DressUp > FeatureAddSub > FeatureRefine > Feature > Feature > PreviewExtension | `Base` (DressUp, PropertyLinkSub), `Radius` (Fillet, PropertyQuantityConstraint) | `c75ffb49d5e1` | `6db2a07bc805` |
| `PartDesign::Chamfer` | Chamfer > DressUp > FeatureAddSub > FeatureRefine > Feature > Feature > PreviewExtension | `Base` (DressUp, PropertyLinkSub), `Size` (Chamfer, PropertyQuantityConstraint) | `b35edb4f2115` | `4f18b235f4ae` |
| `PartDesign::LinearPattern` | LinearPattern > Transformed > LinearPatternExtension > FeatureRefine > Feature > Feature > PreviewExtension | `Originals` (Transformed, PropertyLinkList), `Direction` (LinearPatternExtension, PropertyLinkSub), `Mode` (LinearPatternExtension, PropertyEnumeration), `Offset` (LinearPatternExtension, PropertyLength), `Occurrences` (LinearPatternExtension, PropertyIntegerConstraint) | `743f43bb40eb` | `8929b311bc29` |
| `PartDesign::PolarPattern` | PolarPattern > Transformed > PolarPatternExtension > FeatureRefine > Feature > Feature > PreviewExtension | `Originals` (Transformed, PropertyLinkList), `Axis` (PolarPatternExtension, PropertyLinkSub), `Angle` (PolarPatternExtension, PropertyAngle), `Occurrences` (PolarPatternExtension, PropertyIntegerConstraint) | `08b31e13ff95` | `bd058b33b69f` |
| `PartDesign::MultiTransform` | MultiTransform > Transformed > FeatureRefine > Feature > Feature > PreviewExtension | `Originals` (Transformed, PropertyLinkList), `Transformations` (MultiTransform, PropertyLinkList) | `0a33e6493dd2` | `cc5eca64338d` |
| `TechDraw::DrawPage` | DrawPage | `Template` (DrawPage, PropertyLink) | `653c35731b4a` | `b23916ee1def` |
| `TechDraw::DrawSVGTemplate` | DrawSVGTemplate > DrawTemplate | `Template` (DrawSVGTemplate, PropertyFile), `EditableTexts` (DrawTemplate, PropertyMap) | `84544013e1d5` | `14df700f0480` |
| `TechDraw::DrawProjGroup` | DrawProjGroup > DrawViewCollection > DrawView | `Source` (DrawProjGroup, PropertyLinkList), `ProjectionType` (DrawProjGroup, PropertyEnumeration), `ScaleType` (DrawView, PropertyEnumeration), `Scale` (DrawView, PropertyFloatConstraint), `X` (DrawView, PropertyDistance), `Y` (DrawView, PropertyDistance) | `0e1aaac82c6b` | `e43fafce50fc` |
| `TechDraw::DrawProjGroupItem` | DrawProjGroupItem > DrawViewPart > DrawView > CosmeticExtension | `Label` (DocumentObject, PropertyString), `Direction` (DrawViewPart, PropertyVector), `XDirection` (DrawViewPart, PropertyVector) | `5c209439636e` | `b51493723a84` |
| `TechDraw::DrawViewPart` | DrawViewPart > DrawView > CosmeticExtension | `Source` (DrawViewPart, PropertyLinkList), `Direction` (DrawViewPart, PropertyVector), `XDirection` (DrawViewPart, PropertyVector), `ScaleType` (DrawView, PropertyEnumeration), `Scale` (DrawView, PropertyFloatConstraint), `X` (DrawView, PropertyDistance), `Y` (DrawView, PropertyDistance) | `b6b3a35bf35f` | `f723b5793e38` |
| `TechDraw::DrawViewSection` | DrawViewSection > DrawViewPart > DrawView > CosmeticExtension | `BaseView` (DrawViewSection, PropertyLink), `SectionNormal` (DrawViewSection, PropertyVector), `SectionOrigin` (DrawViewSection, PropertyVector), `SectionDirection` (DrawViewSection, PropertyEnumeration), `Source` (DrawViewPart, PropertyLinkList), `Direction` (DrawViewPart, PropertyVector), `XDirection` (DrawViewPart, PropertyVector), `ScaleType` (DrawView, PropertyEnumeration), `Scale` (DrawView, PropertyFloatConstraint), `X` (DrawView, PropertyDistance), `Y` (DrawView, PropertyDistance) | `29a4d44003e2` | `d5c9b2ba52c3` |
| `TechDraw::DrawViewDimension` | DrawViewDimension > DrawView | `Type` (DrawViewDimension, PropertyEnumeration), `MeasureType` (DrawViewDimension, PropertyEnumeration), `References2D` (DrawViewDimension, PropertyLinkSubList), `References3D` (DrawViewDimension, PropertyLinkSubList), `FormatSpec` (DrawViewDimension, PropertyString), `Arbitrary` (DrawViewDimension, PropertyBool), `X` (DrawView, PropertyDistance), `Y` (DrawView, PropertyDistance) | `7e0a95350111` | `9342beb8f6de` |
| `App::Link` | Link > LinkExtension > LinkBaseExtension | `LinkedObject` (Link, PropertyXLink), `Placement` (Link, PropertyPlacement) | `ec6f7d91ecb0` | `aa795fa7e192` |
| `App::LinkGroup` | LinkGroup > LinkBaseExtension | `ElementList` (LinkGroup, PropertyLinkList) | `d15309c03904` | `0f8ab5031b95` |
| `TechDraw::DrawViewBalloon` | DrawViewBalloon > DrawView | `SourceView` (DrawViewBalloon, PropertyLink), `OriginX` (DrawViewBalloon, PropertyDistance), `OriginY` (DrawViewBalloon, PropertyDistance), `Text` (DrawViewBalloon, PropertyString), `X` (DrawView, PropertyDistance), `Y` (DrawView, PropertyDistance), `BubbleShape` (DrawViewBalloon, PropertyEnumeration) | `3ea9e9de08a0` | `76360e548381` |
| `Spreadsheet::Sheet` | Sheet | `cells` (Sheet, PropertySheet), `columnWidths` (Sheet, PropertyColumnWidths) | `8587c460dc37` | `d9b4b57c59df` |
| `TechDraw::DrawViewSpreadsheet` | DrawViewSpreadsheet > DrawViewSymbol > DrawView | `Source` (DrawViewSpreadsheet, PropertyLink), `CellEnd` (DrawViewSpreadsheet, PropertyString), `ScaleType` (DrawView, PropertyEnumeration), `Scale` (DrawView, PropertyFloatConstraint), `X` (DrawView, PropertyDistance), `Y` (DrawView, PropertyDistance) | `595f441654e2` | `f5809b16cb0b` |
| `Part::Box` | Box > Primitive > Feature > AttachExtension | `Length` (Box, PropertyLength), `Width` (Box, PropertyLength), `Height` (Box, PropertyLength) | `e22216263aa2` | `48f15b7b7696` |
| `Part::Cylinder` | Cylinder > Primitive > PrismExtension > Feature > AttachExtension | `Radius` (Cylinder, PropertyLength), `Height` (Cylinder, PropertyLength) | `f129c71bb4dc` | `9886e3648657` |

<!-- END GENERATED recipes by scripts/substrate-map.py -->

### View-side references (the T2.4a design point)

A dimension references edges *of a view* (`References2D`, names like `Edge3` in the view's 2D geometry), not edges of the solid. The view's 2D edges carry provenance to the 3D edges (`DrawViewPart::getVisibleEdges`, cosmetic/projection maps). The lowering therefore resolves a board edge reference twice: to the 3D edge (T2.1, kernel element map plus geometry) and then to the view's 2D edge via the view's projection of that 3D edge, with the same Resolved / Ambiguous / Lost discipline (an edge hidden in a view is Lost-in-view, not an error of the model).

## PartDesign, Sketcher, Part, Assembly — summary (the V&S findings, made per object)

| Workbench | How the UI creates objects | Object behaviour | DSL status |
| --- | --- | --- | --- |
| PartDesign | Gui C++ journal with the type name interpolated (`addObject('PartDesign::%s')`), so a grep for literal types undercounts; Body, Pad, Pocket, Hole, Fillet, Chamfer, patterns, primitives all C++ | C++ | pad, pocket, fillet, chamfer, linear/polar pattern, to-depth, up-to lowered (T1–T2.2) |
| Sketcher | Gui C++ journal (`addGeometry`, `addConstraint` with the constraint tuple) | C++ solver | sketch, rect, circle, constraints lowered (T1) |
| Part | mostly Python examples/tests in the module; the object types (`Part::Box`, `Part::Cylinder`, booleans, `Part::Feature`) are C++ | C++ | T4 (solid ops) |
| Assembly | `Assembly::AssemblyObject` and `AssemblyLink` C++; **joints are Python `FeaturePython`** created from Python commands; the solver duck-types the Python proxy | mixed | not used: runtime mate solver lowering to `App::Link` placements (V&S law 7, Q4) |

## What the DSL maps to, in one line per layer

- Source → lexicon (no FreeCAD names: Law 13, rule-8 scan).
- Board → typed document model, lowered by `cad-lower` and held in `cad-document` (object types and properties as in the recipes above, nothing from the Gui layer).
- `cad-freecad` → emitter (dumb Python: `addObject`, property sets, `addView`, `recompute`, report) and executors: headless `freecadcmd` for model, facts and DXF; the GUI binary, scripted, for SVG/PDF render.

## Re-extraction

`scripts/` gains `substrate-map.py` at the T2.4a item: it walks `Mod/*/Gui/Command*.cpp` and `Task*.cpp` for `addObject` types and property assignments per command and emits the tables above, so a FreeCAD version bump regenerates this map and diffs it (Law 13 conformance, tranche exit).

---

# Appendix A2 — Fusion (ShapeManager) substrate (generated)

<!-- BEGIN fusion-appendix: generated by scripts/fusion-appendix.py from substrate/fusion-<version>.json (the probed API types), substrate/fusion-<version>.profile (the kernel profile rows) and the "Fusion (ShapeManager) — findings" list under Substrate findings (the owner's prose, quoted); --check in check-item. Do not edit by hand. Markers added by the owner 2026-11-01 (ruling on cad-core-036-R3 OQ4). -->
Fusion 2707.1.23 on the Mac, through the `cad-transport` add-in (`substrate/fusion/`). Generated by `scripts/fusion-appendix.py` from `substrate/fusion-2707.1.23.json`, `substrate/fusion-2707.1.23.profile` and the findings list under Substrate findings; `--check` runs in check-item.

## A2.1 The API types probed

What the T5.1 probe pinned (`python3 -I substrate/fusion/send.py --probe`): every Fusion type the emitter or the add-in names, with its members and the first line of each member's documentation (in `substrate/fusion-2707.1.23.json`). 47 types, 1078 members; `--check` refuses a name the sources use that is not among them.

| type | properties | methods | other | member names |
|---|---|---|---|---|
| `adsk.core.Application` | 54 | 9 | 0 | 63 |
| `adsk.core.BoundingBox3D` | 4 | 8 | 0 | 12 |
| `adsk.core.Curve3DTypes` | 0 | 0 | 8 | 8 |
| `adsk.core.CustomEventHandler` | 0 | 2 | 0 | 2 |
| `adsk.core.DocumentTypes` | 0 | 0 | 1 | 1 |
| `adsk.core.Matrix3D` | 4 | 17 | 0 | 21 |
| `adsk.core.ObjectCollection` | 3 | 12 | 0 | 15 |
| `adsk.core.Point3D` | 5 | 15 | 0 | 20 |
| `adsk.core.SurfaceTypes` | 0 | 0 | 8 | 8 |
| `adsk.core.ValueInput` | 7 | 6 | 0 | 13 |
| `adsk.core.Vector3D` | 6 | 18 | 0 | 24 |
| `adsk.fusion.BRepBodies` | 3 | 5 | 0 | 8 |
| `adsk.fusion.BRepBody` | 40 | 16 | 0 | 56 |
| `adsk.fusion.BRepEdge` | 23 | 3 | 0 | 26 |
| `adsk.fusion.BRepFace` | 23 | 5 | 0 | 28 |
| `adsk.fusion.BRepLoop` | 11 | 3 | 0 | 14 |
| `adsk.fusion.BRepLump` | 15 | 4 | 0 | 19 |
| `adsk.fusion.BRepShell` | 17 | 4 | 0 | 21 |
| `adsk.fusion.BRepVertex` | 14 | 3 | 0 | 17 |
| `adsk.fusion.BooleanTypes` | 0 | 0 | 3 | 3 |
| `adsk.fusion.Component` | 74 | 16 | 0 | 90 |
| `adsk.fusion.ConstructionPlane` | 26 | 4 | 0 | 30 |
| `adsk.fusion.Design` | 47 | 16 | 0 | 63 |
| `adsk.fusion.DesignTypes` | 0 | 0 | 2 | 2 |
| `adsk.fusion.DimensionOrientations` | 0 | 0 | 3 | 3 |
| `adsk.fusion.DistanceExtentDefinition` | 5 | 3 | 0 | 8 |
| `adsk.fusion.ExportManager` | 2 | 17 | 0 | 19 |
| `adsk.fusion.ExtentDirections` | 0 | 0 | 3 | 3 |
| `adsk.fusion.ExtrudeFeature` | 39 | 14 | 0 | 53 |
| `adsk.fusion.ExtrudeFeatureInput` | 20 | 11 | 0 | 31 |
| `adsk.fusion.ExtrudeFeatures` | 3 | 7 | 0 | 10 |
| `adsk.fusion.FeatureOperations` | 0 | 0 | 5 | 5 |
| `adsk.fusion.Features` | 87 | 5 | 0 | 92 |
| `adsk.fusion.HoleFeature` | 36 | 20 | 0 | 56 |
| `adsk.fusion.HoleFeatureInput` | 12 | 15 | 0 | 27 |
| `adsk.fusion.HoleFeatures` | 3 | 8 | 0 | 11 |
| `adsk.fusion.PatternDistanceType` | 0 | 0 | 2 | 2 |
| `adsk.fusion.PhysicalProperties` | 8 | 7 | 0 | 15 |
| `adsk.fusion.Profile` | 11 | 4 | 0 | 15 |
| `adsk.fusion.Profiles` | 3 | 3 | 0 | 6 |
| `adsk.fusion.STEPExportOptions` | 7 | 2 | 0 | 9 |
| `adsk.fusion.Sketch` | 40 | 33 | 0 | 73 |
| `adsk.fusion.SketchCircles` | 3 | 8 | 0 | 11 |
| `adsk.fusion.SketchCurves` | 13 | 3 | 0 | 16 |
| `adsk.fusion.SketchLines` | 3 | 12 | 0 | 15 |
| `adsk.fusion.Sketches` | 3 | 7 | 0 | 10 |
| `adsk.fusion.TemporaryBRepManager` | 2 | 22 | 0 | 24 |
| **47 types** | 676 | 367 | 35 | 1078 |

## A2.2 The kernel profile rows

Each row of `substrate/fusion-2707.1.23.profile` is one step of one design: the B-rep counts Fusion reports, the counts of the STEP it writes, and the seam term between them (the profile's `Unseamed` delta against OCCT's). Grouped by word; the rows themselves are in the file.

| word | rows | designs | seam terms (V,E,F,L,S,G), B-rep − STEP, by rows | receipts |
|---|---|---|---|---|
| chamfer | 5 | 4 | `(0,-2,0,+2,0,0)`, `(0,-6,0,+6,0,0)` ×3, `(0,0,0,0,0,0)` | cad-core-035-R10, cad-core-035-R3 |
| drill through | 1 | 1 | `(0,-1,0,+1,0,0)` | cad-core-035-R12 |
| fillet | 4 | 4 | `(0,-5,0,+5,0,0)` ×3, `(0,0,0,0,0,0)` | cad-core-035-R10, cad-core-035-R11 |
| groove | 9 | 5 | `(0,-10,0,+10,0,0)`, `(0,-2,0,+2,0,0)`, `(0,-3,0,+3,0,0)`, `(0,-4,0,+4,0,0)` ×2, `(0,-5,0,+5,0,0)`, `(0,-8,0,+8,0,0)`, `(0,-9,0,+9,0,0)` ×2 | cad-core-035-R12, cad-core-035-R7, cad-core-035-R8 |
| import | 4 | 4 | `(0,-3,0,+3,0,0)` ×2, `(0,-7,0,+7,0,0)` ×2 | cad-core-035-R12 |
| linear pattern | 2 | 2 | `(0,-6,0,+6,0,0)` ×2 | cad-core-035-R5 |
| linear pattern of a linear | 2 | 2 | `(0,-8,0,+8,0,0)` ×2 | cad-core-035-R5 |
| pad | 16 | 16 | `(0,-1,0,+1,0,0)`, `(0,-2,0,+2,0,0)` ×2, `(0,0,0,0,0,0)` ×13 | cad-core-034-R3, cad-core-034-R4, cad-core-035-R10, cad-core-035-R11, cad-core-035-R12, cad-core-035-R3, cad-core-035-R4, cad-core-035-R5, cad-core-035-R9 |
| pad onto a body | 6 | 3 | `(-1,-11,0,+10,0,0)`, `(-3,-11,0,+8,0,0)`, `(-3,-7,0,+4,0,0)` ×2, `(0,0,0,0,0,0)` ×2 | cad-core-035-R11, cad-core-035-R12 |
| pad onto a face | 1 | 1 | `(0,0,0,0,0,0)` | cad-core-035-R11 |
| pocket | 9 | 1 | `(0,-1,0,+1,0,0)`, `(0,-10,0,+10,0,0)`, `(0,-11,0,+11,0,0)`, `(0,-15,0,+15,0,0)`, `(0,-19,0,+19,0,0)`, `(0,-2,0,+2,0,0)`, `(0,-20,0,+20,0,0)`, `(0,-24,0,+24,0,0)`, `(0,-6,0,+6,0,0)` | cad-core-034-R8 |
| pocket blind | 5 | 4 | `(0,-17,0,+17,0,0)`, `(0,-4,0,+4,0,0)`, `(0,-7,0,+7,0,0)`, `(0,-8,0,+8,0,0)`, `(0,-9,0,+9,0,0)` | cad-core-035-R7, cad-core-035-R8 |
| pocket through | 27 | 14 | `(-1,-4,0,+3,0,0)`, `(-3,-11,0,+8,0,0)`, `(0,-1,0,+1,0,0)` ×8, `(0,-17,0,+17,0,0)`, `(0,-2,0,+2,0,0)` ×3, `(0,-3,0,+3,0,0)` ×2, `(0,-4,0,+4,0,0)` ×3, `(0,-5,0,+5,0,0)` ×6, `(0,-6,0,+6,0,0)` ×2 | cad-core-034-R3, cad-core-034-R4, cad-core-035-R10, cad-core-035-R11, cad-core-035-R12, cad-core-035-R3, cad-core-035-R4, cad-core-035-R5, cad-core-035-R8, cad-core-035-R9 |
| pocket to depth | 9 | 6 | `(-1,-2,0,+1,0,0)`, `(0,-1,0,+1,0,0)` ×2, `(0,-3,0,+3,0,0)`, `(0,-4,0,+4,0,0)` ×2, `(0,-5,0,+5,0,0)` ×2, `(0,-9,0,+9,0,0)` | cad-core-034-R4, cad-core-035-R11, cad-core-035-R12, cad-core-035-R5, cad-core-035-R6 |
| polar | 1 | 1 | `(0,-17,0,+17,0,0)` | cad-core-035-R8 |
| polar pattern | 1 | 1 | `(0,-4,0,+4,0,0)` | cad-core-035-R5 |
| revolve | 9 | 8 | `(0,-1,0,+1,0,0)` ×2, `(0,-2,0,+2,0,0)`, `(0,-3,0,+3,0,0)` ×2, `(0,-4,0,+4,0,0)`, `(0,-8,0,+8,0,0)` ×2, `(0,-9,0,+9,0,0)` | cad-core-035-R12, cad-core-035-R6, cad-core-035-R7, cad-core-035-R8 |
| **17 words** | 111 | 29 | | |

Notes in the file:

- sketch.<object>.solve reads 0 where Fusion accepted every constraint the script added (it gives no solver code and raises on one it refuses). It says less than a solver's return, and is not improved (T5 rulings on cad-core-034-R6, ruling 2).
- feature.<object>.valid is isSolid and every shell closed; dof is not printed, Fusion gives no number.

## A2.3 Findings

Quoted from "Fusion (ShapeManager) — findings" under Substrate findings (the owner's prose, not rewritten here):

>
> Fusion 2706.1.17 on Adam's Mac (measured there; held on 2707.1.23, cad-core-064, 2026-12-14), through the `cad-transport` add-in (a symlink in Fusion's AddIns folder to `substrate/fusion/cad-transport/`; the port file beside it in the repository). Measured, not read:
>
> - **`BRepBody.isValid` is reference liveness, not geometry** — Fusion's own line: "Indicates if this object is still valid, i.e. hasn't been deleted or some other action done to invalidate the reference." It stayed True on a self-intersecting prism (hand-written STEP; volume ≈ 0 where the solid holds 2 cm³), on two boxes sharing one edge (V−E+F = 3 on one shell), on a height-0 box (`isSolid` False, shell open), and on a body removed with `removeFeatures`. **Ruled: the T5 row's "`isValid` as the validity read" is withdrawn.** On Fusion, validity is the board's own reads — `isSolid` and closed shells, the Euler ledger, volume against the prediction, `cad-inspect` on the tip's STEP; `Validity::RegenerationOnly` stands; `isValid` is at most "the reference still points at something", and not reliably that.
> - **Feature health never left 0** in the probes; a fillet edited to a 50 cm radius on a 2 cm block was reported healthy. `FeatureHealth` is an open row until a build produces an Error; not forced.
> - **Fusion updates itself** (2704.1.36 → 2706.1.17 across one reboot). A substrate that moves under the corpus shows up as kernel differences if nothing stops it: **ruled — the T5.5 conformance run refuses a Fusion version with no facts record** (`conformance/fusion-<version>.facts`); a new version is adopted by a recorded run, named, never by drift. The FreeCAD rule ("Substrate change detection", above) is the same rule.
> - **The two-state revolve is FreeCAD's, not ShapeManager's** (cad-core-035-R6): the turned profile with a slanted line that came out in one of two states under load on FreeCAD (1 in 6; pinned at the emitter) built 24 of 24 identical on Fusion, 12 under full load — one profile, one machine, stated.
> - **`carved` marks differ by source, not by kernel (cad-core-035-R7):** on OCCT the marks come from FreeCAD's element history, which under-marks a groove's walls (two of five on a bore with a cone, six of ten on a keyed pulley); on Fusion they are derived from the shapes before and after each step and are complete. No word reads the difference today (words select faces by name); a word that selects "the carved faces" would, and the OCCT path would then need the same derivation.
> - **Fusion keeps no element history** (its script says so per step); face identity on Fusion is by geometry alone, per step, `Ambiguous`/`Lost` typed; `headstock-housing` resolved all ten interfaces that way (cad-core-034-R8). **Trap, cause found (cad-core-035-R6):** Fusion refuses a second distance dimension from the sketch's origin, in the same direction, to a point whose measured distance equals an earlier one's, at the moment the dimension is made (`VCS_SKETCH_OVER_CONSTRAINTS`), whatever value it is then given — measured in isolation, seven probes: equal values in opposite directions, equal diameters, and dimensions between the shapes' own ends are all accepted; only shared-origin equal distances refuse. The emitter draws the later point 0.01 mm away and lets the dimension bring it home; the several-circles sketch still takes the placed route. **And (cad-core-035-R8):** two fixed points made coincident over-constrain a sketch; a line that starts where an earlier one ends must take that end's point, the closing line joined to the first, only free ends fixed (circle centres fixed, diameters dimensioned, the word's offsets not carried — `fully_constrained=True` partly reflects the fixing). Placed sketches stay fixed rather than dimensioned through T5.4 (ruled): the source is the truth, the board holds the DoF ledger.
> - **Trap with a stated unknown (cad-core-035-R3):** after a chamfer, a through-all cut raises `No target body found` though the body is present and solid; the emitter now names the body on every cut; the cause inside Fusion is not known. **Profile terms are rows until checked across designs:** the bevel's seam term on a circular rim (`(0,−2,0,+2,0,0)` — a conical face, periodic, one seam in OCCT, none in ShapeManager) was fitted from one design's mismatch; T5.5 checks every term against the generated designs on the recorded Fusion version.
> - **The add-in's timeout answers in time** (cad-core-036-R1: a 6 s script at a 2 s limit answered `Timeout` at 2.07 s; the next request normal). **Open limit:** a script stuck inside a native Fusion call holds Python's GIL, and the add-in cannot answer it; only the worker's own clock (the request's timeout + 30 s) fires then, and the add-in is left to Fusion. Not observed; stated. **The whole machine on ShapeManager:** `toolroom-lathe-made` builds `Partial` as on OCCT, volume equal, 3910 s over 682 requests before part reuse across variants (ruled at -R1).
> - **ShapeManager refuses a cut exactly tangent to an existing wall** (`ASM_WIRE_SELF_INTERSECTS2`; gen-10: a Ø20 hole tangent to a notch's wall — Ø19 and Ø21 build on both kernels, Ø20 builds on OCCT only). A kernel difference, catalogued; not nudged, not refused by the board (cad-core-036-R4). **Fusion pads along its sketch's normal, OCCT along the frame's:** a frame whose normal runs negative along its principal axis must set the extent direction, else the boss pads into the body and a Join merges it into nothing (R4's stated limit was the cause of six census failures). **A sub-assembly's script read back from a file is a channel hazard:** travel ends built into the same directory overwrote `sent.py`, and the parent read the last one — two nested distances wrong by 2 and 5.6 mm, found by hand arithmetic; later scripts are now named `sent-<name>.py`.
> - **Fusion's box of a part turned off a right angle is looser than OCCT's** (cad-core-041): a stay on its diagonal, a knuckle at 45° or 135°. The volumes agree. The shared-facts test lists the eight rows exactly; no tolerance was widened.
> - The Autodesk Fusion MCP connector exists on the Mac. It is not the transport (ruled 2026-10-31): read-only lookups through it (a documentation query, "is a document open") are allowed and said; no fact measured through it enters a receipt or a facts file.
<!-- END fusion-appendix -->

# Appendix B — Euler catalogue (generated)

The catalogue of operations and their Euler entries, generated from `crates/cad-board/src/delta.rs` by `scripts/euler-catalogue.py` into this section (ruled 2026-10-20: one V&S, no side documents). Parts are not catalogued; operations are, and parts are their sums. Each entry: operation × shape class × cut kind → (ΔV, ΔE, ΔF, ΔL, ΔS, ΔG), the conditions under which it holds, the kernel it was verified on and the receipt, or `gap` with the reason. First generated at T2.4a (receipt cad-ref-005, `b21aec4`): 19 computed rows plus the feature-kinds table, checkable with `scripts/euler-catalogue.py --check`. The hand table that stood here is carried in full by the generated rows below.
<!-- BEGIN GENERATED by scripts/euler-catalogue.py: do not edit by hand -->

Computed by `crates/cad-board/examples/euler_catalogue.rs` from the board's own delta functions: each entry is `postcondition(before, steps) − before` (from nothing for a pad, on a box for a cut), an n-gon's the linear form in n those give, checked at n = 3 to 8.

| Operation | Shape class | Entry (V,E,F,L,S,G) | Kernel profile | Conditions | Verified |
| --- | --- | --- | --- | --- | --- |
| pad from nothing | n-gon | (+2n,+3n,+n+2,+n+2,+1,0) | OCCT (seam edge on a periodic face) | closed profile, no base | kernel 1.1.4 (n = 4), cad-board-001-R2 |
| pad from nothing | circle | (+2,+3,+3,+3,+1,0) | OCCT (seam edge on a periodic face) | closed profile, no base; the cylinder's seam counted | 1.1.4 (the tube's pad), cad-vocab-002 |
| pad with holes in its profile | circle inside the outline | (+2,+3,+1,+3,0,+1) | OCCT (seam edge on a periodic face) | added per hole to the outline's pad; each hole strictly inside the outline and apart | 1.1.4 (two-hole slab, tube), cad-vocab-002 |
| pad with holes in its profile | n-gon inside the outline | (+2n,+3n,+n,+n+2,0,+1) | OCCT (seam edge on a periodic face) | as above | 1.1.4 (frame), cad-vocab-002 |
| through cut | circle | (+2,+3,+1,+3,0,+1) | OCCT (seam edge on a periodic face) | one solid; the profile strictly inside both end faces, judged against the one pad the history rests on (through more than one pad, or on a face the kernel has not framed yet, it is the kernel's: gen-33, cad-core-007 ruling 1, but a circle judged on the kernel's shape, below); seam counted | 1.1.4, cad-board-001-R2; cad-core-008 |
| through cut | n-gon | (+2n,+3n,+n,+n+2,0,+1) | OCCT (seam edge on a periodic face) | as above | 1.1.4, cad-ref-002 |
| through cut | circle on a framed plane face, judged on the kernel's shape | (+2,+3,+1,+3,0,+1) | OCCT (seam edge on a periodic face) | sketched on a framed plane face of the solid it goes into, its one circle strictly inside the face as the kernel shaped it (clear of every edge, an arc a fillet left cleared by its whole circle; inside by parity); leaving by one plane face, the nearest behind it facing the other way, the circle strictly inside that too; no other face meeting the cylinder from the entry on, past the exit too; apart from every earlier cut (a dress-up's change to the faces is in the shape judged); the face's name is not a condition | 1.1.4 (each side of a chamfered and filleted block, and a bossed one: `cad-engine/tests/catalogue.rs`), register v0.3 REG-A1/A4–A8, cad-core-009 |
| k disjoint through cuts, one pocket | circles | k × (+2,+3,+1,+3,0,+1) | OCCT (seam edge on a periodic face) | outlines apart | 1.1.4, cad-ref-002 |
| blind cut | circle | (+2,+3,+2,+3,0,0) | OCCT (seam edge on a periodic face) | one solid; depth short of the far face; inside the face it enters | 1.1.4, cad-ref-002 |
| blind cut | n-gon | (+2n,+3n,+n+1,+n+2,0,0) | OCCT (seam edge on a periodic face) | as above | 1.1.4, cad-ref-002 |
| blind cut by a ring (a groove) | circle in a circle | (+4,+6,+4,+6,0,0) | OCCT (seam edge on a periodic face) | the blind cut of the outer plus the island the inner leaves standing (the island has the blind cut's numbers) | 1.1.4 (Ø40/Ø20, 20 deep), cad-ref-003 |
| through cut from a blind cut's floor (a counterbore's shank) | circle on the floor of a blind circle | (+2,+3,+1,+3,0,+1) | OCCT (seam edge on a periodic face) | a pocket or hole of one circle, through, sketched on the floor of the cut before it (`floor-of`), its outline strictly inside that floor; the floor's cut blind, of one circle, predicted, and apart from every cut before it; anything else the shank crosses is the kernel's | 1.1.4 (the fixture plate's 4 and the shop housing's 2 shanks), cad-core-004 REG-A1, cad-core-005 |
| fillet / chamfer | 1 isolated straight edge | (+2,+3,+1,+1,0,0) | OCCT (seam edge on a periodic face) | convex edges between planar faces, no two sharing a vertex; none ending on or lying on a face a cut or a dress-up made (gen-58, cad-core-007 ruling 1); apart from every earlier cut and dress-up | 1.1.4, cad-vocab-002, cad-ref-001; cad-core-008 |
| fillet / chamfer | 2 isolated straight edges | (+4,+6,+2,+2,0,0) | OCCT (seam edge on a periodic face) | convex edges between planar faces, no two sharing a vertex; none ending on or lying on a face a cut or a dress-up made (gen-58, cad-core-007 ruling 1); apart from every earlier cut and dress-up | 1.1.4, cad-vocab-002, cad-ref-001; cad-core-008 |
| chamfer | a loop of n straight edges round one planar face (a pad's top) | (+n,+2n,+n,+n,0,0) | OCCT (seam edge on a periodic face) | every edge a line, convex between two planes, the loop round one planar face; no edge touching a face a cut or a dress-up made; apart from every earlier cut and dress-up | 1.1.4 (n = 4, the flange's top), register v0.2 REG-A1, cad-core-008 |
| fillet | two such loops of n, both ends of a prism's sides | (+2n,+4n,+2n,+2n,0,0) | OCCT (seam edge on a periodic face) | every edge a line, convex between two planes, the loop round one planar face; no edge touching a face a cut or a dress-up made; apart from every earlier cut and dress-up; the two loops apart by more than the radius each way (2r < t, the pad t long): at r ≥ t/2 the roundings meet across the side, the kernel's | 1.1.4 (n = 4, the flange 8 long at r 3), register v0.2 REG-A3, cad-core-008 |
| chamfer | a hole's rim: one full circle between a plane and the hole's wall | (+1,+2,+1,+1,0,0) | OCCT (seam edge on a periodic face) | written round the cut (`around`); the circle strictly inside the face by more than the size (every other edge of the face beyond the bevel's reach), the wall longer than the size; touching no face a cut or a dress-up made but its own wall; apart from every other earlier cut and dress-up | 1.1.4 (the spindle housing's lead-in), register v0.2 REG-A2, cad-core-008 |
| fillet | n straight edges of a prism's sides, each ending on a corner of a chamfer round its top | (+3n,+4n,+n,+n,0,0) | OCCT (seam edge on a periodic face) | lines, no two meeting, each between two planes no cut or dress-up made, ending at one end on two bevels and at the other on planes no cut or dress-up made; every dress-up the round meets a chamfer of one loop, predicted; every earlier cut apart from the edges filleted (else the kernel's) | 1.1.4 (n = 4, r under and over the bevel's size), register v0.3 REG-A2, cad-core-009 |
| linear / polar pattern | any pocket | (copies − 1) × the source's entry: (+2,+3,+1,+3,0,+1) for 2 of a through hole | OCCT (seam edge on a periodic face) | copies disjoint from each other and inside the face | 1.1.4, cad-vocab-002, cad-ref-002 |
| pad onto an existing solid (a boss) | n-gon standing on a face | (+2n,+3n,+n+1,+n+2,0,0) | OCCT (seam edge on a periodic face) | one outline and no hole, sketched on a face of the one pad before it and facing out of it, strictly inside that face; apart from every cut and dress-up before it | 1.1.4 (n = 4, the choice example's block), register v0.2 REG-A4, cad-core-008 |
| pad onto an existing solid (a boss) | circle standing on a face | (+2,+3,+2,+3,0,0) | OCCT (seam edge on a periodic face) | one outline and no hole, sketched on a face of the one pad before it and facing out of it, strictly inside that face; apart from every cut and dress-up before it | not verified (the blind circle's, cad-ref-002) |
| pad onto an existing solid (a boss) | circle on a framed plane face, judged on the kernel's shape | (+2,+3,+2,+3,0,0) | OCCT (seam edge on a periodic face) | sketched on a framed plane face of the solid it goes into, its one circle strictly inside the face as the kernel shaped it (clear of every edge, an arc a fillet left cleared by its whole circle; inside by parity); no other face meeting the cylinder it stands in; apart from every earlier cut (a dress-up's change to the faces is in the shape judged) | 1.1.4 (on the front, a side and the bottom of a chamfered and filleted block: `cad-engine/tests/catalogue.rs`), register v0.3 REG-A3, cad-core-009 |
| pad onto an existing solid | any other | gap: `NeedsRehearsal(BooleanWithBase)` | OCCT (seam edge on a periodic face) | contact decides; the kernel settles it | cad-vocab-002 |
| blind cut into an import's face | circle | (+2,+3,+2,+3,0,0) | OCCT (seam edge on a periodic face) | the sketch on one planar face of a body an import begins; circles, no hole; each strictly inside the face (clear of its edges, inside by parity) and its cylinder, to the depth, clear of every other face of the kernel's shape | 1.1.4 (the spigot cap's dowel), register v0.2 REG-A5, cad-core-008 |
| fuse | A and B apart | A + B, two solids (read back as two) | OCCT (seam edge on a periodic face) | their boxes strictly apart; each the last made of its body; how they lie judged from their pads' prisms | 1.1.4 (the housing and a block apart), cad-core-003 |
| fuse | B strictly inside A, or A inside B | the outer's own: 0, or B − A | OCCT (seam edge on a periodic face) | the inner's box strictly inside the outer's first pad, apart from all it had added; each the last made of its body; how they lie judged from their pads' prisms | not verified (the common's and the cut's, below) |
| common | B strictly inside A | B − A: B's own | OCCT (seam edge on a periodic face) | as above; each the last made of its body; how they lie judged from their pads' prisms | 1.1.4 (a block inside the housing), cad-core-003 |
| cut | B strictly inside A (a void) | B's counts added, a second shell | OCCT (seam edge on a periodic face) | as above; each the last made of its body; how they lie judged from their pads' prisms | 1.1.4 (a block inside the housing), cad-core-003 |
| cut | A and B apart | 0 | OCCT (seam edge on a periodic face) | their boxes strictly apart; each the last made of its body; how they lie judged from their pads' prisms | not verified |
| cut | B a prism through A's first pad | the through cut of B's profile: (+2,+3,+1,+3,0,+1) for a circle | OCCT (seam edge on a periodic face) | along A's pad's axis, B's outline strictly inside A's, beyond both its faces, apart from all A had added; no earlier cut crossing B; each the last made of its body; how they lie judged from their pads' prisms | 1.1.4 (the dowel through the bossed housing), cad-core-003 |
| cut | B a prism into A's first pad from one face | the blind cut of B's profile: (+2,+3,+2,+3,0,0) for a circle | OCCT (seam edge on a periodic face) | as above, beyond one face and ending short of the other; each the last made of its body; how they lie judged from their pads' prisms | not verified (the blind pocket's, cad-ref-002) |
| revolve from nothing | a turned profile on the axis: 3 lines along it, 2 shoulders, 2 ends | (+6,+9,+7,+9,+1,0) | OCCT (seam edge on a periodic face) | one profile, lines only, on one side of the axis, touching it; a full turn | 1.1.4 (the stepped shaft), cad-core-002 |
| revolve from nothing | each line along the axis off it (a cylinder), with its corner | (+1,+2,+1,+1,0,0) | OCCT (seam edge on a periodic face) | added to the profile's entry; a line on the axis adds nothing, a line from it (an end) is a disc | 1.1.4 (the stepped shaft, the collar), cad-core-002 |
| revolve from nothing | each slanted line off it (a cone), with its corner | (+1,+2,+1,+1,0,0) | OCCT (seam edge on a periodic face) | added to the profile's entry; a line on the axis adds nothing, a line from it (an end) is a disc | 1.1.4 (the nose taper), cad-core-002 |
| revolve from nothing | each line square to it off it (an annulus), with its corner | (+1,+1,+1,+2,0,0) | OCCT (seam edge on a periodic face) | added to the profile's entry; a line on the axis adds nothing, a line from it (an end) is a disc | 1.1.4 (the shoulders, the relief's wall), cad-core-002 |
| revolve from nothing | a ring clear of the axis (4 lines) | (+4,+6,+4,+6,+1,+1) | OCCT (seam edge on a periodic face) | the profile touching the axis nowhere: a hole through the middle | 1.1.4 (the washer), cad-core-002 |
| groove into a revolve | a box at a shoulder, its far wall running on into it | (+2,+3,+2,+3,0,0) | OCCT (seam edge on a periodic face) | the half-section less the groove's box, turned, less the half-section turned: four lines square to and along the axis, on the revolve's plane and side, about its axis; clear of the profile's ends and of the axis; open to the outside between its walls; what then runs on in one line is one face (refined); no earlier cut crossing (a through cut's footprint bounded at the face it leaves by) | 1.1.4 (the spindle's thread relief), cad-core-003 |
| groove into a revolve | a box clear of both ends of a cylinder | (+4,+6,+4,+6,0,0) | OCCT (seam edge on a periodic face) | the half-section less the groove's box, turned, less the half-section turned: four lines square to and along the axis, on the revolve's plane and side, about its axis; clear of the profile's ends and of the axis; open to the outside between its walls; what then runs on in one line is one face (refined); no earlier cut crossing (a through cut's footprint bounded at the face it leaves by) | 1.1.4 (the test shaft's body, the collar), cad-core-003 |
| cut into a revolve, square to its axis | circle, blind | (+2,+3,+2,+3,0,0) | OCCT (seam edge on a periodic face) | each outline's radii strictly inside the face square to the axis it enters (an annulus, or a disc for one about the axis), the material behind it to the floor; no earlier cut crossing (a through cut's footprint bounded at the face it leaves by) | 1.1.4 (the test shaft's centre drill), cad-core-003 |
| cut into a revolve, square to its axis | n-gon, blind | (+2n,+3n,+n+1,+n+2,0,0) | OCCT (seam edge on a periodic face) | as above | 1.1.4 (n = 4, the spindle's drive slot), cad-core-003 |
| cut into a revolve, square to its axis | circle, through | (+2,+3,+1,+3,0,+1) | OCCT (seam edge on a periodic face) | each outline's radii strictly inside the face square to the axis it enters (an annulus, or a disc for one about the axis), the material behind it up to a face square to the axis covering the radii it leaves by, nothing beyond; no earlier cut crossing (a through cut's footprint bounded at the face it leaves by) | 1.1.4 (the spindle's bolt circle, 8 holes), cad-core-003 |
| cut into a revolve, square to its axis | n-gon, through | (+2n,+3n,+n,+n+2,0,+1) | OCCT (seam edge on a periodic face) | as above | not verified (the n-gon through a pad's, cad-ref-002) |
| cut into a revolve from the side (a keyway) | rectangle, its sketch clear of the cylinder | (+8,+12,+5,+6,0,0) | OCCT (seam edge on a periodic face) | a rectangle along the axis, into one cylinder strictly inside its span along the axis, its floor's corners inside the cylinder, the material under it to the floor, clear of the seam's half-plane (the revolve's own plane, the profile's side); no earlier cut crossing (a through cut's footprint bounded at the face it leaves by) | 1.1.4 (the test shaft's keyway; a keyway 1 above the drive, probed), cad-core-003 |
| cut into a revolve from the side (a keyway) | rectangle, its sketch on the plane touching the cylinder | (+10,+14,+5,+6,0,0) | OCCT (seam edge on a periodic face) | as above, the line of contact across the profile: the kernel leaves a vertex where it meets each end wall's arc; no earlier cut crossing (a through cut's footprint bounded at the face it leaves by) | 1.1.4 (the spindle's keyway), cad-core-003 |
| cut into a revolve from its bore (a keyway in a hub) | rectangle along the axis, from the bore into the hub | (+8,+11,+3,+3,0,0) | OCCT (seam edge on a periodic face) | the solid's first feature a revolve and the bore a groove from its axis, on its plane, over the keyway's whole length; a rectangle along the axis cut from the bore outward, its floor across the bore's wall and short of the hub's outside; open at both ends of the bore; clear of the seam; apart from every other earlier cut; no earlier cut crossing (a through cut's footprint bounded at the face it leaves by) | 1.1.4 (the drive's and the motor's pulleys: `cad-engine/tests/catalogue.rs`), register v0.5 REG-A3 as ratified on cad-core-019, cad-core-019 |
| groove into a pad (a bore turned end to end) | a rectangle with one side on the axis: a cylinder | (+2,+3,+1,+3,0,+1) | OCCT (seam edge on a periodic face) | the body one pad of one rectangle with nothing after it but cuts; the axis a frame axis; the cylinder strictly inside the box's two end faces and spanning it; apart from every earlier cut, counted outline by outline (REG-A2): a through circle | 1.1.4 (the bearing blocks' and the half-nut's bores: `cad-engine/tests/catalogue.rs`), register v0.5 REG-A1, cad-core-019 |
| fillet / chamfer | edges meeting at a vertex | gap: the kernel settles (observed (+3,+5,+2,+2,0,0) for two on the plate) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4, cad-vocab-002 |
| fillet / chamfer | edges ending on, or lying on, a face an earlier cut or dress-up made | gap: `NeedsRehearsal(LocalOperation)` until its delta is catalogued (cad-core-007 ruling 1: allow and verify, never allow and assume); a face's history says what made it | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4 (tier 3, seed 20261024: gen-4, gen-6, gen-58 contradicted at b109a22; a chamfer round a top after its corners are rounded), cad-core-008 |
| chamfer / fillet | circular edge, but a chamfer of a hole's rim (above) | gap: the kernel settles (observed (+1,+2,+1,+1,0,0) on the housing) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4, cad-ref-001 |
| through cut | a profile reaching the edge of the pad (a notch) | gap: the kernel settles (observed (+4,+6,+2,+2,0,0) for a corner notch) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4, cad-ref-005 |
| a cut crossing an earlier cut or a dress-up | any | gap: `NeedsRehearsal`, the crossing named | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | cad-ref-003, cad-ref-004 |
| through cut by a ring | ring | refused at check (would split the solid, C0045) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | ruling on cad-ref-002 |
| revolve | an arc, a circle, or a slanted line from the axis (a cone to a point) | gap: `NotModelled`, the kernel settles | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | cad-core-002 |
| revolve onto a solid; a groove or a cut into a revolve the half-section cannot place | any other (a sketch cutting the cylinder it opens through, a groove at an end or closed inside, a cut over the seam or between faces) | gap: `NeedsRehearsal(BooleanWithBase)`, the kernel settles (a groove's footprint is the box about the axis its profile turns through) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4 (a keyway sketched below the body's top), cad-core-003 |
| ~~fuse / cut / common~~ | ~~any other (A and B meeting: a boss on a face, a tool across a face)~~ | struck: the words are removed (T8.0, T8.1); returns with the word | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4 (the boss on the housing), cad-core-003 |
| ~~cut, B holding A; common, A and B apart~~ | ~~nothing would be left~~ | struck: the words are removed (T8.0, T8.1); returns with the word (was C0081) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | cad-core-003 |
| import | any (a solid read from a STEP file, with no history) | gap: `Imported`, the kernel reads the file's counts; a cut into it is the kernel's to count too (`NeedsRehearsal(BooleanWithBase)`: it has no pad whose outline holds the cut), but a blind circle into a planar face of it (above) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4 (the turned cap, V6 E9 F6 L9 S1 G1), cad-core-003 |
| pattern of a cut into a revolve | copies turned off the world's axes | gap: `NeedsRehearsal(Transform)`, the kernel settles: a footprint holds outlines along the world's axes only, so the copies are not judged | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | 1.1.4 (the spindle's 24 drive slots), cad-core-003 |
| revolve | a profile across the axis, or two lines run on along one line | refused at check (no solid of revolution; one line drawn once, C0079) | OCCT (seam edge on a periodic face) | decided by the checker before a delta is asked | cad-core-002 |

The kernel profile (ruled 2026-10-22, receipt cad-core-001): the entries above assume OCCT (seam edge on a periodic face); the board predicts on the profile its kernel reports (T5.4a box iii). Under a profile with no seam on a periodic face (Parasolid, ShapeManager) the same features would count as below, an edge fewer and a loop more for each cylinder wall (a prism counts alike under both). Written out from the board's own delta functions (`postcondition_on`); verified only where the row says so, on the kernel's own B-rep. The STEP that kernel writes carries the seam all the same and counts as OCCT's does (Fusion 2706.1.17, cad-core-034-R3).

| Operation | Shape class | Entry (V,E,F,L,S,G) | Kernel profile | Verified |
| --- | --- | --- | --- | --- |
| pad from nothing (a boss) | circle | (+2,+2,+3,+4,+1,0) | no seam on a periodic face (Parasolid, ShapeManager) | verified |
| pad with holes in its profile | circle inside the outline | (+2,+2,+1,+4,0,+1) | no seam on a periodic face (Parasolid, ShapeManager) | verified |
| through cut (a bore) | circle | (+2,+2,+1,+4,0,+1) | no seam on a periodic face (Parasolid, ShapeManager) | verified: ShapeManager B-rep, Fusion 2706.1.17, the plate (cad-core-034-R3) |
| blind cut | circle | (+2,+2,+2,+4,0,0) | no seam on a periodic face (Parasolid, ShapeManager) | verified: ShapeManager B-rep, Fusion 2706.1.17, a plate's stopped bore (cad-core-034-R4) |
| blind cut by a ring (a groove) | circle in a circle | (+4,+4,+4,+8,0,0) | no seam on a periodic face (Parasolid, ShapeManager) | verified |
| revolve from nothing (the stepped shaft) | 3 cylinders, 2 annuli, 2 discs | (+6,+6,+7,+12,+1,0) | no seam on a periodic face (Parasolid, ShapeManager) | verified |

The reactions, and the numbers each one's delta depends on (`Reaction::depends_on`, cad-ref-004 ruling 2): a number not listed changes no count of the reaction within the shape class its word sets out, so a `?` there is carried on the counts before it, within the bound the class sets (`holds_while`).

| Reaction | Delta depends on | Within |
| --- | --- | --- |
| SweepProfile | nothing | a pad's length, a profile's diameter: the swept solid's counts are its profile's |
| BooleanWithBase | nothing | a cut's depth, a hole's diameter: while a through hole stays strictly inside the face it enters (Ø below twice the room to the edge), a blind cut short of the material behind its face, a pad's top at or below its sketch |
| LocalOperation | nothing | a fillet's radius, a chamfer's size: while the edges are apart and clear of every cut before |
| Transform | count | the number of copies: each adds a copy of the source's delta |

Feature kinds and the reactions they reduce to (the kinds table, layer 5):

| Feature | Reactions | Delta depends on |
| --- | --- | --- |
| Pad | SweepProfile, BooleanWithBase | nothing |
| Pocket | SweepProfile, BooleanWithBase | nothing |
| Revolve | SweepProfile, BooleanWithBase | nothing |
| Groove | SweepProfile, BooleanWithBase | nothing |
| Loft | SweepProfile, BooleanWithBase | nothing |
| Sweep | SweepProfile, BooleanWithBase | nothing |
| Hole | SweepProfile, BooleanWithBase | nothing |
| Fillet | LocalOperation | nothing |
| Chamfer | LocalOperation | nothing |
| Pattern | Transform, BooleanWithBase | count |
| Mirror | Transform, BooleanWithBase | count |
| Import |  | nothing |

<!-- END GENERATED by scripts/euler-catalogue.py -->

# Appendix F — Lexicon (generated)

<!-- BEGIN GENERATED by scripts/lexicon-appendix.py: do not edit by hand -->

Printed by `crates/cad-vocab/examples/lexicon_appendix.rs` from the base lexicon, every word as `vocabulary` serves it, in the order its pack writes it: the signature is the contract the check holds a use to, the gloss and the example the reader requires of every definition (AGENTS rule 11).

| Word | Pack | Signature | Gloss | Example |
| --- | --- | --- | --- | --- |
| `xy` | sketch | `( -- plane )` | the XY plane, as a value for sketch to draw on | `xy :at 0 mm sketch outline` |
| `sketch` | sketch | `( plane -- sketch ) or ( face -- sketch )` | open a sketch on the plane, or on one planar face from its centre or a :from corner, offset by :at along its normal, and name it | `block front-of sketch boss :from lower-left :at 0 mm` |
| `end-sketch` | sketch | `( sketch -- )` | close the open sketch and put it on the board | `end-sketch` |
| `rect` | sketch | `( corner w h -- )` | draw a w by h rectangle in the open sketch, its corner at the point | `origin 40 mm 20 mm rect` |
| `circle` | sketch | `( centre d -- )` | draw a circle of diameter d about the point in the open sketch, and name it if :as says | `12 mm 10 mm at Ø10 mm circle` |
| `line` | sketch | `( from to -- )` | draw a line between two points in the open sketch, from where the line before it ended; lines close into a profile where the last ends at the first's start | `40 mm 0 mm at 40 mm 120 mm at line :as journal-2` |
| `shoulder` | sketch | `( pen d -- pen )` | in a turned profile, its axis along x: a line square to the axis from the pen to the diameter given, Ø0 being the axis; the pen left at its end | `origin Ø40 mm shoulder :as end-face` |
| `journal` | sketch | `( pen length -- pen )` | in a turned profile: a line along the axis from the pen, the length given, at the diameter the pen is at; the pen left at its end | `60 mm journal :as journal-1` |
| `taper` | sketch | `( pen -- pen )` | in a turned profile: a line slanted from the pen to the diameter given over the length given along the axis; the pen left at its end | `taper :to Ø30 mm :over 20 mm :as nose` |
| `relief` | sketch | `( pen -- pen )` | in a turned profile: an undercut from the pen, in as deep as given and along as wide, the word after it rising out of it (a shoulder: the undercut at its root); two lines named by its name and 1 and 2 | `relief :depth 1 mm :width 3 mm :as undercut` |
| `arc` | sketch | `( centre d -- )` | draw an arc of the circle of diameter d about the point, its ends where it meets the arcs beside it once a repeat rings it round | `0 mm -4 mm at Ø48 mm arc :as lobe` |
| `origin` | sketch | `( -- point2 )` | the sketch origin, as a point | `origin 40 mm 20 mm rect` |
| `at` | sketch | `( x y -- point2 )` | the point x, y in the sketch plane | `12 mm 10 mm at Ø10 mm circle` |
| `pad` | feature | `( sketch length -- solid )` | raise a solid from a fully constrained sketch | `outline 10 mm pad` |
| `import` | feature | `( -- solid )` | a solid read from the STEP file named, relative to this one, and named by :as: a body of its own with no history, its faces named only by adopting them; its content is hashed as a part's is; :hash pins the body, cad-inspect's hash of its faces, and the check refuses it by name where the file's body differs | `import "cap.step" :as cap` |
| `density` | feature | `( rho -- )` | the material density of this part, in kg/m3: the part's nominal, from which the kernel's volume and centre of volume become a mass and a centre of mass, the part's alone and summed through its instances in an assembly's report; an imported body, which has no history to say it, takes it at `adopt :density` | `7850 kg/m3 density` |
| `pocket` | feature | `( sketch terminator -- solid )` | cut a sketch into the solid as far as the terminator says | `bore through pocket :as hole` |
| `revolve` | feature | `( sketch -- solid )` | turn a fully constrained profile a full turn about the sketch's x or y axis into a solid | `profile revolve :about x :as spindle` |
| `groove` | feature | `( sketch -- solid )` | turn a fully constrained profile a full turn about the sketch's x or y axis and cut it from the solid | `relief-cut groove :about x :as thread-relief` |
| `through` | feature | `( -- terminator )` | cut all the way through the solid | `bore through pocket` |
| `to-depth` | feature | `( depth -- terminator )` | cut to a depth from the sketch plane, and stop: a blind pocket | `bore 25 mm to-depth pocket :as blind` |
| `linear` | feature | `( feature -- solid ) or ( element count -- )` | repeat a feature in a row, count off at the spacing, along x or y; in a sketch, a named circle the count given, its copies named by its name and index | `hole1 linear :count 2 off :spacing 80 mm :along x :as row` |
| `polar` | feature | `( feature -- solid ) or ( element count -- )` | repeat a feature in a circle, count off, about z (the sketch's normal through its origin) or a datum axis; in a sketch, a named circle or arc the count given about z, its copies named by its name and index, arcs ringed round meeting each other; a circle's set turned :from an angle round the origin, its first included | `hole1 polar :count 6 off :about spindle :as bolts` |
| `fillet` | feature | `( edges radius -- solid )` | round the edges to a radius | `block sides-of edges-of vertical 5 mm fillet :as corners` |
| `chamfer` | feature | `( edges length -- solid )` | bevel the edges by a length | `bore around 1 mm chamfer :as lead-in` |
| `plane-at` | datum | `( face offset -- plane )` | a datum plane offset from one planar face along its normal | `block top-of 10 mm plane-at :as above` |
| `mid-plane` | datum | `( face other -- plane )` | a datum plane midway between two parallel planar faces | `block front-of block back-of mid-plane :as centre-plane` |
| `top-of` | reference | `( feature -- faces ) or ( group -- view )` | the face a pad ends on; of a projection group, its top view | `block top-of` |
| `bottom-of` | reference | `( feature -- faces )` | the face a pad starts from | `block bottom-of` |
| `sides-of` | reference | `( feature -- faces )` | the faces a pad sweeps out round its profile | `block sides-of` |
| `front-of` | reference | `( feature -- faces ) or ( group -- view )` | the one side of a pad that faces the front, -y; of a projection group, its front view | `block front-of` |
| `back-of` | reference | `( feature -- faces )` | the one side of a pad that faces the back, +y | `block back-of` |
| `left-of` | reference | `( feature -- faces )` | the one side of a pad that faces left, -x | `block left-of` |
| `right-of` | reference | `( feature -- faces ) or ( group -- view )` | the one side of a pad that faces right, +x; of a projection group, its right view | `block right-of` |
| `walls-of` | reference | `( feature -- faces )` | the faces a pocket cuts round its profile: the wall of a bore | `bore walls-of` |
| `edges-of` | reference | `( faces -- edges )` | the edges that bound those faces | `block sides-of edges-of` |
| `vertical` | reference | `( edges -- edges )` | keep the edges that run up the build axis | `block sides-of edges-of vertical` |
| `horizontal` | reference | `( edges -- edges )` | keep the edges that run across the build axis | `block top-of edges-of horizontal` |
| `around` | reference | `( feature -- edges )` | the rim a pocket leaves on the face it enters | `bore around` |
| `centre-of` | reference | `( face -- centre )` | the centre of mass of one planar face (a hole in it moves it), as a point in the sketch being drawn | `block top-of centre-of Ø40 mm circle` |
| `face-of` | reference | `( element -- faces )` | the one face a feature swept from an element of its sketch, the element named in the feature's scope | `spindle.journal-2 face-of` |
| `faces-of` | reference | `( element -- faces ) or ( feature -- faces )` | the faces a feature swept from an element of its sketch, or from each of a set a repeat made; of a feature, from every element of its sketch | `shell.lobe faces-of` |
| `between` | reference | `( a b -- edges )` | the edges where two sets of faces meet | `shell.lobe.2 face-of shell.lobe.3 face-of between` |
| `nearest` | reference | `( faces to -- faces ) or ( faces to -- faces ) or ( faces to -- faces )` | of the faces, the one nearest a face (an end) or a datum; faces as near as each other are candidates | `spindle.collar faces-of spindle.chuck-end face-of nearest` |
| `largest` | reference | `( faces -- faces )` | of the faces, the one of the largest area; faces as large as each other are candidates | `spindle faces-of largest` |
| `smallest` | reference | `( faces -- faces )` | of the faces, the one of the smallest area; faces as small as each other are candidates | `spindle faces-of smallest` |
| `from` | reference | `( faces end -- faces )` | of the faces, the nth counting out from an end, the nearest first; faces as far as each other are candidates | `spindle.shoulder faces-of spindle.tail face-of from :nth 2 off` |
| `floor-of` | reference | `( cut -- faces )` | the floor of a blind pocket or hole: the face at its depth, looking back out of it | `keyed floor-of` |
| `cylinders` | reference | `( faces -- faces )` | of the faces, the cylinders: a bore's wall, a spigot's, a flange's rim | `cap faces-of cylinders largest` |
| `planes` | reference | `( faces -- faces )` | of the faces, the planes: a seat, an end, a shoulder | `cap faces-of planes largest` |
| `of-diameter` | reference | `( faces d -- faces )` | of the faces, the cylinders of the diameter given | `cap faces-of Ø40 mm of-diameter` |
| `adopt` | reference | `( faces -- faces )` | name faces of an imported solid by :as, in the import's scope (`cap.od`): what the selectors before it found, found again by them whenever the file changes, Resolved or Lost by name; an import has no history to state its material, so the body's :density (kg/m3) is given here | `cap faces-of Ø40 mm of-diameter adopt :as od :density 7850 kg/m3` |
| `union` | reference | `( faces more -- faces )` | two sets of faces as one: a seat of several faces, one site | `left-foot top-of right-foot top-of union` |
| `expose` | interface | `( site -- interface ) or ( site -- interface ) or ( site -- interface ) or ( site -- interface ) or ( site -- interface )` | offer the faces or edges (or a tbd part, or in an assembly an instance's interface, outward as its part offers it) as an interface of a kind, its nominal size and ISO 286 fit (or, on a journal or bore, its thread designation: `:thread Tr16x4`, `:thread M16x2`, the geometry a plain cylinder at the major diameter, the helix not modelled), and name it; a bolt-circle's holes are :count on a :pcd (the first :at an angle), a bolt-pattern's :count across :across by :by, either tapped by :thread; a taper is a cone by its gauge :nominal and included :angle; a gear is a cylinder by its :pcd and :teeth, meshing another at half the sum of their pitch circles | `bore walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore` |
| `tbd` | assembly | `( -- part )` | a part not yet designed, named by :as: it offers interfaces by kind and nominal and nothing else, and takes the :envelope declared (Ø d and a length, a cylinder on its z axis; or three lengths, a box), if one is | `tbd part :as spindle :envelope Ø50 mm 300 mm` |
| `part` | assembly | `( -- part )` | a part made in the file named, relative to this one, and named by :as: built there as its own design, it brings its envelope, its volume and its interfaces with their geometry, and nothing of its history | `part "spindle-housing-interfaces.cad" :as housing` |
| `instance` | assembly | `( part -- instance )` | put the part on the assembly once, named by :as, where its own frame is until it is placed | `cap instance :as cap-1` |
| `place` | assembly | `( instance -- instance )` | set where the instance is: its part turned :rotate about x, y or z through its own origin by an angle, then moved :at x y z | `cap-1 place :at 0 mm 0 mm 80 mm :rotate x 180 deg` |
| `variant` | assembly | `( -- )` | a named alternative of the design: the lines after it, to the next blank line, are this variant's own — its instances, where they are placed, their mates and their balloons — and a name may open several such blocks; each variant builds as the design with its own lines and no other's, with its own mobility, interference and bill, the bill named by the variant | `variant :as direct-mount` |
| `frame-at` | assembly | `( axis face -- )` | a named frame on the assembly from an interface that has an axis (a bore, a journal, a taper) and one that has a plane, of the instances where their mates leave them: its origin is where the axis meets the plane, moved :offset along the plane's normal out of the material (a negative one into it), its two directions that normal (the tool vector) and the axis; resolved through the mates and so through a sub-assembly and an articulation, the frame stands wherever they leave its instances | `qsm-1.spindle-seat qsm-1.cassette-face frame-at :offset -195 mm :as qsm-tcp` |
| `interface` | assembly | `( instance -- interface )` | the interface named after it that the instance's part offers, as the part declares it: what a mate joins | `housing-1 interface bore` |
| `mate` | assembly | `( first second -- )` | join two instances at an interface of each, named by :as: a journal in a bore of its nominal (the fit reported), a face on a face, a bolt circle or pattern on its like, an axis on an axis | `spindle-1 interface journal housing-1 interface bore mate :as spindle-in-bore` |
| `pressed` | assembly | `( first second -- )` | press a journal into a bore of its nominal, named by :as: the two are one piece, a fixed joint, the fit reported | `bearing-1 interface bore spindle-1 interface journal pressed :as bearing-on` |
| `ground` | assembly | `( instance -- )` | fix the instance where it is placed: the assembly is placed from its mates outward from it | `housing-1 ground` |
| `bom` | assembly | `( -- )` | the bill of materials: the instances made so far collected by part, an item each in the order of its first instance, with the part's name, its file, how many, made or tbd, and its volume each; a sub-assembly one item, its own bill nested | `bom` |
| `assembly` | assembly | `( -- assembly )` | the assembly this file makes, its instances where they are placed, as one shape to draw on a sheet | `assembly drawing views :from front top right :scale 1:2 :at 90 mm 140 mm :as headstock-views` |
| `sheet` | drawing | `( -- sheet )` | a drawing sheet of a size (A4, A3), landscape, on the kernel's own template, named by :as; its title block says the :title, the drawing :number, who it is :drawn-by, its :revision, its :date as written, its :material and its :page ("1 of 2", the Sheet field), and the scale of its views; a field not given is left blank | `sheet :size A4 :title "Spindle housing" :number "SH-001" :revision "A" :date "2026-10-22" :drawn-by "AT" :as drawing` |
| `views` | drawing | `( solid sheet -- views ) or ( assembly sheet -- views )` | draw the finished part (or the assembly) on the sheet as a third-angle projection group, seen :from the sides named (front, top, right), the first the anchor the others are set out about, at one :scale, the anchor centred :at x y, and name it; front-of, top-of and right-of the group are its views | `housing drawing views :from front top right :scale 1:2 :at 90 mm 130 mm :as housing-views` |
| `section-view` | drawing | `( view -- section )` | cut the view :through a datum plane (in a view of the assembly, an instance's interface: `:through shell-1 interface bearing` cuts through a bore's or a journal's axis, or on a face's plane) and draw the cut seen :from the left, right, above or below of the view, square on, at a :scale, centred :at x y, and name it | `plan section-view :through centre-plane :from below :scale 1:2 :at 200 mm 150 mm :as section-a` |
| `dimension` | drawing | `( site view -- ) or ( site view -- ) or ( first second view -- ) or ( interface view -- )` | dimension the faces or edges as the view shows them (or, in a view of the assembly, between an interface of each of two instances): a distance across (x), up (y) or true, a diameter or a radius, the angle between two edges the view draws (:kind angle, ruled 2026-10-26), or a thread's designation as a callout on one threaded interface (:kind thread, from the interface's nominal; the helix is not modelled), drawn :on a side (below, above, left, right) if named, its label :offset dx dy from the view's centre if named, and name it | `cube front-of front-view dimension :kind distance-x :as width` |
| `export` | drawing | `( sheet -- ) or ( solid -- )` | write the sheet out :as dxf (headless) or svg or pdf (drawn by the GUI's renderer), or the solid :as step, stl or native (the kernel's own document, written with the kernel's extension) (headless), :to a file inside the build's output directory | `drawing export :as dxf :to cube-drawing.dxf` |
| `balloon` | drawing | `( instance view -- )` | point at the instance in a view of the assembly with a balloon showing its :item in the bill of materials (auto: the bill's), its leader on the instance's centroid, and name it | `cap-1 headstock-views front-of balloon :item auto :as cap-1-balloon` |
| `bom-table` | drawing | `( sheet -- )` | draw the bill of materials on the sheet as a table, an item a row, centred :at x y, and name it | `drawing bom-table :at 200 mm 120 mm :as parts-list` |
| `finish` | drawing | `( site view -- ) or ( interface view -- )` | mark the surface finish of the faces as the view shows them (or, in a view of the assembly, of an instance's interface) with the ISO 1302 symbol, material removal required: its :surface the process ("ground", "lapped", "honed", "scraped") or the roughness ("Ra 0.8", an ISO 1302 preferred value in µm), the symbol standing :at dx dy from the view's centre, and name it | `plate top-of plate-views front-of finish :surface "ground" :at 0 mm 20 mm :as ground-a` |
| `datum-mark` | drawing | `( site view -- ) or ( interface view -- )` | mark the faces as the view shows them (or, in a view of the assembly, an instance's interface) as a datum feature (ISO 5459): its :letter in the frame, one capital, not I, O or Q, once on a drawing, its triangle :at dx dy from the view's centre and its frame above it, and name it | `plate bottom-of plate-views front-of datum-mark :letter "A" :at 0 mm -20 mm :as datum-a` |
| `note` | drawing | `( sheet -- )` | write a note of :text on the sheet, its first line's start :at x y on the sheet, and name it | `drawing note :text "Tighten the clamp screws to 25 N m" :at 20 mm 40 mm :as torque-note` |
| `options-table` | drawing | `( sheet -- )` | draw the design's configurations on the sheet as a table, one row each: its name, its TCP, its whole mass, and its least support margin with the instance and the position, read from each configuration's build (filled at render), centred :at x y, and name it | `drawing options-table :at 300 mm 60 mm :as options` |
| `library` | library | `( -- )` | the definitions in the file named, relative to this one, in scope by their names from here on: served under the file's name, each checked where it is used; the file holds definitions only, and its content is hashed as a part's is | `library "shop.cad"` |
| `let` | library | `( -- )` | a named value of a library file, a name and one literal on its line: wherever the name is written after the library is brought in, in any file that brings it in, it stands as that literal, positional or named; a figure written once, and a changed let moves every fact that read it | `let centre-height 150 mm` |
| `brief` | brief | `( -- )` | the statements of the brief in the file named, relative to this one and within the project, made of this design: each path checked against its parts, and each statement given a verdict on every build, in each state it holds in — met; not met, with the figure and by how much; or not yet testable, with the reason; a limit not met does not stop the build, and the design's status says it was not met | `brief "../../briefs/proa.cad"` |
| `realise` | brief | `( -- )` | in a drawn design, say which path of its brief the instances named realise, or for a connection its instances or mates, or for an interface its drawn interfaces (instance.interface): one of several off by :copy; each is held inside its box at its place on every build | `realise proa.hulls.main-hull :by hull-1` |
| `define` | brief | `( -- ) groups (about :tilted :toward :all-round) (along :in-steps) (off :spaced :along) (on :at) (allows :about) (from :to)` | in a brief, name the product, once (:kind product), or in its place the domain, the template a kind of product's designs are made from, each ? in it each design's to give and each capability's variation each design's to choose (:kind domain), and on a design's product line the domain it was made from (:domain) and its own part of the V&S (:rests-on); or a module of it, one name under it, and the capability it provides (:kind module, :provides); or a node of it by its full path, an assembly or a part, how many off and the box it takes (:envelope, ? where not yet known), several off spaced along a side, an alternative of an assembly, or of a capability a variation, which a design takes with choose, or a state of the product or of a variation, a position, which :when finds by its last name, or by its path under the root where another state shares that, the product's keeping its bare name; or an interface of a part, an assembly or a capability (:kind interface), what it offers (:offers), where it sits on that part (:on a face, :at a place on it), its box, how many on each copy of the part, the movement it permits (:allows, :about), what crosses it, by name (:crosses), and the joints it serves, by path (:serves); a part may be the datum, the one the layout starts from and the rest is measured from (:datum); or a measure of it, square from a side of one part to a side of another (:from part.side :to part.side), for a limit to bound; or a freedom of a joint (:kind freedom), one of those it leaves, by its own name: how it goes, about a direction of the part the joint goes to (:about length, width or height, a turn, about the line through where the joint lands, as a door about its hinge), or along one (:along, a slide), each with its distance from where it rests to its far stop where it has one (:along height 5800 mm), positive toward the part's right, back or top and a turn anticlockwise seen from there; a movement with no single axis, a linkage's, as several such legs, where it ends from where it starts, a turn among them turning the part as it stands and the legs along saying where it ends; the direction leaning toward another extent (:tilted, :toward), going all round (:all-round) or resting only where it is set (:in-steps) | `define proa.main-hull :kind part :envelope 8000 mm 4100 mm ?` |
| `limit` | brief | `( -- )` | in a brief, bound a measure of the product at most or at least a length, in the state :when names or else in every state the design draws: the box round every instance (external-envelope.length along x, .width across y, .height up z), or a measure the brief defines; or a freedom of a joint, as far as it goes one way, an angle about or a length along, one stop to a line, for travel either side of where it rests or a stop on one side where its direction says no distance; or a joint's two measures, its distance, a length, and its angle, an angle; in a variation's position, judged only where the design takes that variation, and else said not judged, with why; matched to its domain's by its measure and its state, a further bound in another state the design's own, and compared only where the design takes the variation it is held in | `limit proa.external-envelope.width :at-most 2550 mm :when folded` |
| `require` | brief | `( -- ) groups (held :at)` | in a brief, state what is required of the product or a node of it, in the state :when names or else in every state: a condition judged from the boxes, locked to another node (:locked-to), clear of it (:clear-of, :by at least a gap) or bearing on it (:bears-on); or, where only loads or a trial can judge it, what it needs (:needs loads or trials) and what is required, in words (:says); recorded, and reported not yet testable, never met; or of a freedom of a joint, held in place in the state :when names (:held), where it stands there (:at, with :held where it is held there), or carried, taken by the joint and passed on in every state (:carried), each judged by what the means engaged in that state leave | `require proa.daggerboard :needs loads :says "on a strike the board fails before the cassette"` |
| `connect` | brief | `( -- ) groups (on :from :at :inside) (turned :about) (allows :about)` | in a brief, join one assembly or part to another :as a named connection, directly: rigid unless it allows a turn, a slide or both (:allows, :about the axis), or standing turned by quarter-turns (:turned, :about the axis); where it lands, its position, :on a face of the part it goes to, :from the facing face of the part it comes from, :at a place on that face from its centre, or :inside it, flush on that face from within, on the line that makes it or on a line of its own on the connection's path; in every state, or with :when only in the state named; a line on the connection's own path says how it holds in another state, or that it is let go in it (:released); a connection to an assembly or a capability, a line on its path says which part inside it carries it (:carried-by), and where it lands and how it stands, privately; or that it is still considered, and what is undecided (:considered); on the line that makes it, its own box where its size matters (:envelope, ? where not yet known), standing with the part it comes from, placed on the part it goes to whatever is behind it, what comes standing off by it; or click an interface of one part :to its other side on another, each side saying its own face and box, the click's :at saying where the side it goes to sits on its part where that side does not; the two sides held to each other and the match reported, never refused; on the line that makes it, how many of the six freedoms between the two parts it leaves (:freedoms, 0 to 6, ? not decided): said, the connection is a joint, each freedom is defined under it, its landing is where it rests and its place in a state where its freedoms' values put it, the connections between its two parts are its means, or those that say they serve it (:serves), and the report says in each state what they leave free and why | `connect proa.ama :to proa.main-hull :as ama-clamp :on bottom :from top :at 0 mm 425 mm :when folded` |
| `prefer` | brief | `( -- )` | in a brief, mark an alternative of an assembly, or a variation of a capability, as the working assumption, until one is chosen | `prefer proa.main-beam.twin` |
| `choose` | brief | `( -- )` | in a brief, settle which alternative of an assembly, or which variation of a capability, the design takes, and say why: the others stay in the record, set aside, their positions with them, so what is said outside them only in one of those is not judged, and says so; beside its domain, the design is compared with the variation it takes, and nothing is said of the others | `choose proa.main-beam.twin :because "two thin beams fold under the deck"` |

87 words.

<!-- END GENERATED by scripts/lexicon-appendix.py -->

# Appendix G — Coverage census (generated)

<!-- BEGIN GENERATED by scripts/coverage-appendix.py: do not edit by hand -->

Counted by `scripts/coverage-appendix.py` from the records `crates/cad-engine/examples/coverage.rs` prints: a use is a base word read in a corpus file (T6: `examples/*.cad`; the toolroom: `examples/toolroom-lathe/*.cad`), not standing as a named value; its kinds are its `:kind` values, its slots the named values written after it; the optional slots are its pack's `:optional` list. The pairs are the joint reader's, each mate's kinds as the check of its design reads them (a variant's mates with the rest). 87 words, 4855 uses, 252 mates.

## G.1 Words

| Word | Pack | T6 | Toolroom | Kinds used | Optional slots used | Optional slots never used |
| --- | --- | --- | --- | --- | --- | --- |
| `xy` | sketch | 111 | 92 | — | — | — |
| `sketch` | sketch | 138 | 139 | — | `:from` | — |
| `end-sketch` | sketch | 138 | 139 | — | — | — |
| `rect` | sketch | 59 | 32 | — | — | — |
| `circle` | sketch | 125 | 112 | — | — | — |
| `line` | sketch | 42 | 46 | — | — | — |
| `shoulder` | sketch | 40 | 117 | — | — | — |
| `journal` | sketch | 28 | 83 | — | — | — |
| `taper` | sketch | 5 | 5 | — | — | — |
| `relief` | sketch | 1 | 0 | — | — | — |
| `arc` | sketch | 1 | 0 | — | — | — |
| `origin` | sketch | 38 | 58 | — | — | — |
| `at` | sketch | 225 | 178 | — | — | — |
| `pad` | feature | 50 | 46 | — | — | — |
| `import` | feature | 3 | 1 | — | `:hash` | — |
| `density` | feature | 0 | 38 | — | — | — |
| `pocket` | feature | 66 | 60 | — | — | — |
| `revolve` | feature | 8 | 21 | — | — | — |
| `groove` | feature | 10 | 12 | — | — | — |
| `through` | feature | 40 | 20 | — | — | — |
| `to-depth` | feature | 26 | 40 | — | — | — |
| `linear` | feature | 6 | 0 | — | `:count` | — |
| `polar` | feature | 6 | 23 | — | `:count`, `:from` | — |
| `fillet` | feature | 5 | 0 | — | — | — |
| `chamfer` | feature | 6 | 0 | — | — | — |
| `plane-at` | datum | 2 | 4 | — | — | — |
| `mid-plane` | datum | 5 | 0 | — | — | — |
| `top-of` | reference | 63 | 27 | — | — | — |
| `bottom-of` | reference | 21 | 41 | — | — | — |
| `sides-of` | reference | 5 | 13 | — | — | — |
| `front-of` | reference | 50 | 63 | — | — | — |
| `back-of` | reference | 6 | 6 | — | — | — |
| `left-of` | reference | 14 | 11 | — | — | — |
| `right-of` | reference | 23 | 7 | — | — | — |
| `walls-of` | reference | 44 | 70 | — | — | — |
| `edges-of` | reference | 6 | 0 | — | — | — |
| `vertical` | reference | 4 | 0 | — | — | — |
| `horizontal` | reference | 2 | 0 | — | — | — |
| `around` | reference | 5 | 0 | — | — | — |
| `centre-of` | reference | 5 | 0 | — | — | — |
| `face-of` | reference | 51 | 113 | — | — | — |
| `faces-of` | reference | 13 | 5 | — | — | — |
| `between` | reference | 1 | 0 | — | — | — |
| `nearest` | reference | 3 | 0 | — | — | — |
| `largest` | reference | 4 | 1 | — | — | — |
| `smallest` | reference (written by the board) | 0 | 0 | — | — | — |
| `from` | reference (written by the board) | 0 | 0 | — | — | — |
| `floor-of` | reference | 8 | 1 | — | — | — |
| `cylinders` | reference | 0 | 1 | — | — | — |
| `planes` | reference | 4 | 1 | — | — | — |
| `of-diameter` | reference | 7 | 2 | — | — | — |
| `adopt` | reference | 11 | 2 | — | `:density` | — |
| `union` | reference | 5 | 0 | — | — | — |
| `expose` | interface | 166 | 291 | `axis`, `bolt-circle`, `bolt-pattern`, `bore`, `dog`, `face`, `gear`, `journal`, `shoulder`, `taper` | `:nominal`, `:fit`, `:count`, `:pcd`, `:at`, `:across`, `:by`, `:thread`, `:angle`, `:teeth` | — |
| `tbd` | assembly | 1 | 11 | — | `:envelope` | — |
| `part` | assembly | 32 | 66 | — | — | — |
| `instance` | assembly | 36 | 110 | — | — | — |
| `place` | assembly | 9 | 39 | — | `:at`, `:rotate`, `:travel` | — |
| `variant` | assembly | 0 | 33 | — | — | — |
| `frame-at` | assembly | 0 | 22 | — | `:offset` | — |
| `interface` | assembly | 4 | 1 | — | — | — |
| `mate` | assembly | 52 | 265 | — | — | — |
| `pressed` | assembly | 2 | 5 | — | — | — |
| `ground` | assembly | 9 | 8 | — | — | — |
| `bom` | assembly | 8 | 8 | — | — | — |
| `assembly` | assembly | 8 | 8 | — | — | — |
| `sheet` | drawing | 14 | 22 | — | `:title`, `:number`, `:drawn-by`, `:revision`, `:date`, `:material`, `:page` | — |
| `views` | drawing | 13 | 20 | — | — | — |
| `section-view` | drawing | 7 | 1 | — | — | — |
| `dimension` | drawing | 37 | 0 | `angle`, `diameter`, `distance-x`, `distance-y`, `radius`, `thread` | `:on`, `:offset` | — |
| `export` | drawing | 14 | 2 | — | — | — |
| `balloon` | drawing | 31 | 38 | — | — | — |
| `bom-table` | drawing | 8 | 7 | — | — | — |
| `finish` | drawing | 0 | 11 | — | — | — |
| `datum-mark` | drawing | 0 | 12 | — | — | — |
| `note` | drawing | 0 | 8 | — | — | — |
| `options-table` | drawing | 0 | 1 | — | — | — |
| `library` | library | 12 | 72 | — | — | — |
| `let` | library | 0 | 162 | — | — | — |
| `brief` | brief | 0 | 0 | — | — | — |
| `realise` | brief | 0 | 0 | — | — | `:copy` |
| `define` | brief | 0 | 0 | — | — | `:kind`, `:off`, `:envelope`, `:spaced`, `:along`, `:from`, `:to`, `:provides`, `:offers`, `:on`, `:at`, `:allows`, `:about`, `:crosses`, `:tilted`, `:toward`, `:all-round`, `:in-steps`, `:rests-on`, `:chosen`, `:vision-and-scope`, `:domain`, `:datum`, `:serves` |
| `limit` | brief | 0 | 0 | — | — | `:at-most`, `:at-least`, `:when`, `:rests-on`, `:chosen` |
| `require` | brief | 0 | 0 | — | — | `:locked-to`, `:clear-of`, `:by`, `:bears-on`, `:needs`, `:says`, `:held`, `:at`, `:carried`, `:when`, `:rests-on`, `:chosen` |
| `connect` | brief | 0 | 0 | — | — | `:to`, `:as`, `:on`, `:from`, `:at`, `:allows`, `:turned`, `:about`, `:released`, `:inside`, `:when`, `:carried-by`, `:considered`, `:envelope`, `:freedoms`, `:serves`, `:rests-on`, `:chosen` |
| `prefer` | brief | 0 | 0 | — | — | `:rests-on`, `:chosen` |
| `choose` | brief | 0 | 0 | — | — | `:rests-on` |

## G.2 Mate pairs

| Pair | T6 mates | Toolroom mates |
| --- | --- | --- |
| bore – journal | 10 | 57 |
| face – face | 25 | 74 |
| face – shoulder | 5 | 8 |
| bolt-circle – bolt-circle | 6 | 17 |
| bolt-pattern – bolt-pattern | 6 | 19 |
| axis – axis | 2 | 0 |
| taper – taper | 0 | 7 |
| gear – gear | 0 | 12 |
| dog – dog | 0 | 4 |

## G.3 Untested moves

A word under 3 uses, an optional slot never used, a pair with no mate: by definition, a move no corpus has made. The tier-3 generator is pointed at this list; the list only shrinks.

- `relief`: 1 use (under 3)
- `arc`: 1 use (under 3)
- `horizontal`: 2 uses (under 3)
- `between`: 1 use (under 3)
- `cylinders`: 1 use (under 3)
- `options-table`: 1 use (under 3)
- `brief`: 0 uses (under 3)
- `realise`: 0 uses (under 3)
- `realise :copy`: never used
- `define`: 0 uses (under 3)
- `define :kind`: never used
- `define :off`: never used
- `define :envelope`: never used
- `define :spaced`: never used
- `define :along`: never used
- `define :from`: never used
- `define :to`: never used
- `define :provides`: never used
- `define :offers`: never used
- `define :on`: never used
- `define :at`: never used
- `define :allows`: never used
- `define :about`: never used
- `define :crosses`: never used
- `define :tilted`: never used
- `define :toward`: never used
- `define :all-round`: never used
- `define :in-steps`: never used
- `define :rests-on`: never used
- `define :chosen`: never used
- `define :vision-and-scope`: never used
- `define :domain`: never used
- `define :datum`: never used
- `define :serves`: never used
- `limit`: 0 uses (under 3)
- `limit :at-most`: never used
- `limit :at-least`: never used
- `limit :when`: never used
- `limit :rests-on`: never used
- `limit :chosen`: never used
- `require`: 0 uses (under 3)
- `require :locked-to`: never used
- `require :clear-of`: never used
- `require :by`: never used
- `require :bears-on`: never used
- `require :needs`: never used
- `require :says`: never used
- `require :held`: never used
- `require :at`: never used
- `require :carried`: never used
- `require :when`: never used
- `require :rests-on`: never used
- `require :chosen`: never used
- `connect`: 0 uses (under 3)
- `connect :to`: never used
- `connect :as`: never used
- `connect :on`: never used
- `connect :from`: never used
- `connect :at`: never used
- `connect :allows`: never used
- `connect :turned`: never used
- `connect :about`: never used
- `connect :released`: never used
- `connect :inside`: never used
- `connect :when`: never used
- `connect :carried-by`: never used
- `connect :considered`: never used
- `connect :envelope`: never used
- `connect :freedoms`: never used
- `connect :serves`: never used
- `connect :rests-on`: never used
- `connect :chosen`: never used
- `prefer`: 0 uses (under 3)
- `prefer :rests-on`: never used
- `prefer :chosen`: never used
- `choose`: 0 uses (under 3)
- `choose :rests-on`: never used

<!-- END GENERATED by scripts/coverage-appendix.py -->
