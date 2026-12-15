# EOP-DISPATCH-CAD-T9 v0.1 — interim design

Opened 2026-12-15 on the T8 exit (cad-core-067, receipt `t8-exit.md`, `ebeb4a9`; rulings `0e341f2`). T8's standing rulings carry, with AGENTS as it stands (rule 18: no private store; rule 19: a session pushes `main` on a green gate). **T9's intent is the owner's to state.** Until it is, its first row is the one he put first.

| Row | What | Status |
|---|---|---|
| **T9.1 — the known unknown** (V&S Q16, ruled 2026-12-15: option (b)). **Closed by cad-core-068, 2026-12-15; rulings below.** | An interface is a specification and belongs to its part; its position, where it attaches to the rest of the product, is free. A stated interface is placed on its host whatever is behind it; its specification and its position are separate statements; its box stands with the part that brings it | **open, cad-core-068** |
| **T9.2 — a part declares its interfaces; a design clicks them together** (owner, 2026-12-15, the Lego picture; below) | An interface said once on the part it belongs to, fixed on it and reusable (four beam sockets of one kind; one flange wherever the drive goes); `connect` joining one part's interface to another's. Entry first: it bears on the ruling of 2026-12-02 that the brief's noun is the named connection | candidate, after T9.1; entry first |
| Findings (2) to (6) of the proa's first run at 39 ft (V&S, "The known unknown") | an unknown part reserving a volume; how many and what crosses, read by the engine; a wire between two points, a part inside another, a fold that is not a quarter-turn; one of several copies standing differently in a state; a measure between two sides from boxes | each for the owner to rule, with the design that uses it |
| `require` judged on a drawn design (rulings on cad-core-065, point 2) | T8.7's hand-written tests replaced by statements in the proof's brief; adds rows to the platform's facts on both kernels | carried |
| The draughting pack (V&S Q14) | purpose-named words with standards data and checks, for one process; entry first | waits on the owner naming a part of the 39 ft boat settled enough to draw |
| Mass and volume as `limit` with a unit (rulings on cad-core-065, point 3) | | carried |
| A statement that stands as of a version of its V&S | so a long delta can be worked across sittings | candidate |
| What T8 left carried | the fourteen rows of `t8-exit.md`'s list (OCCT in-process; a design draughted through moves alone; arithmetic on named values; the rest) | carried |

## Owner's ruling (2026-12-15): the known unknown — the interface is fixed, its position is free

The V&S gained "The known unknown" and Q16 this day (`a9ccd90`), from the proa's first run at 39 ft, and the owner asked the sandbox to review option (c) of Q16 against the brief pack, the check and `realise`, and to stop and report if it changed a law or an existing ruling. Before the review was done he clarified his intent, twice:

- "separating the assembly and part interfaces from their position within the total envelope is to allow the assemblies, or parts within assemblies, to be moved around, while say the socket or the 360 azimuth drive flange is fixed (as a spec)";
- "all interfaces are fixed relative to the part or assembly envelope: the part or assembly internals are connected to the interfaces, and those interfaces move, then the rest of the part moves with them. So interfaces are: beam sockets; the azimuth drive leg flange (bolts to the proa somewhere)".

The sandbox's reading, put to him: the interface is a specification and belongs to its part; the position is where it attaches to the rest of the product, and stays free; move the attachment and the part follows; a part may be unknown and still be placed by its interface. His answer: "push - and lets get the next zed session started".

What the review found, on small briefs:

1. **Move the attachment and the part follows: works today.** A part's place follows from where its connection lands (the ruling of 2026-12-02 holds).
2. **A stated interface is not placed while the part behind it is `?`.** A flange 300 by 300 by 50 on a hull's underside reads "not placed: the drive has a `?` in its envelope".
3. **The specification and the position cannot be said apart.** A position on a line of the connection's own is refused unless it names a state.
4. **A connection's box stands as its host stands,** not with the part that brings it.

Against the laws and the rulings:

- **No law changes.** Law 12 has a placeholder declare its interfaces and layout proceed against it; the brief level fell short of it, and this brings it into line.
- **One ruling is reversed:** rulings on cad-core-060, point 2, first half ("a connection's box stands turned as the part it lands on stands"). It stands with the part that brings it.
- **Option (c) of Q16's first wording is withdrawn.** It read the owner's "space" as a volume reserved for an unknown part; he meant position. The V&S paragraph and Q16 are corrected (this commit).

## Owner's statement (2026-12-15, while cad-core-068 was out): Lego

Owner: "think of it as lego bricks - its pin and socket are the interface - and they are fixed in relation to the rest of the lego part - they can be moved as a unit - and clicked together to form the finished design".

It confirms the ruling above and cad-core-068 as issued: the interface fixed on its part, the part moved as a unit, the position free until it is clicked in. It also says one thing more than the brief can today. A Lego joint is two things, a pin on one brick and a socket on the other, each belonging to its own brick and fixed on it; the brief has one named connection with a foot in both camps (2026-12-02). Where the two differ: an interface declared once on its part can be used many times and carried to another host unchanged, and a kit of standard interfaces is where a draughting pack begins at the brief's level (Q14). Row T9.2 holds it, entry first, since it bears on a ruling.

The owner, the same day, to the above: "the implication is clear - an interface has a matching 'other side' - so they cross boundaries - the socket on the beams - they have to match". So T9.2 carries a check as well as a form: the two sides of a joint are each declared on their own part, and the engine holds them to each other (the kind, the size, how many, what movement, what crosses); a side with no other side, or two that do not match, is reported. The drawn level already does this for a mate (two parts' declared interfaces, their kind and their ISO 286 fit, since T3); T9.2 is the same rule one level up, and `realise` is what would tie a brief's interface to the drawn one.

## Rulings on cad-core-068 (2026-12-15): T9.1 closes

Accepted as built: commits 7d92513, 8207ee1, bd0508d, f0839f2, receipt c042662, pushed by the session under AGENTS rule 19. Gate green once: 1,227 tests, 0 failed; 120 corpus designs, 0 facts differing; the 8 m proof brief and the lathe's brief read byte for byte as before. No stop condition met.

**Scoreboard, the owner's intent against what is built**

| Intent (owner, 2026-12-15) | Stands |
|---|---|
| The interface is a specification, fixed early | Built: the interface line, with its own box and movement |
| Its position is free, and said apart | Built: `connect <name> :on … :from … :at …` on a line of its own; a move reads as the position changed, the interface untouched |
| A part not yet designed is still placed by its interface | Built for the interface's own box (drawn, counted, judged for overlap). The part behind and what hangs off it wait, each saying why. Nothing guessed |
| The interface is fixed on its part and moves with it | Built: its box stands and turns with the part that brings it (reverses cad-core-060, point 2, first half) |
| Each interface has a matching other side, and they must match | Not built: T9.2 |

**Deviations**

1. *"not placed … ; its own box stands on `<host>`".* Accepted for this item, for the reason given (no wider public surface). The wording is not the owner's sense: the interface **is** placed; it is the part behind it that is not. It is put right in T9.2, where an interface becomes a thing said on its own part and gets its own line in the report. Carried there, not a separate item.
2. *"The delta" read as the V&S delta.* Right: there is no other. Accepted.
3. *A `:when` position line means what it did.* Right, and it is what the stop clause protected. Accepted.
4. *Slice 1's sheet test written after the code, then seen red against the old code.* Accepted, and rightly declared. The rule stands: fixture first.

**Open questions**

1. *A connection that itself allows a movement (a slewing ring): whose is the box?* Not ruled here, and nothing changes now. It is the two-sides question: a joint that moves has a side fixed on each part, and one box cannot be both. T9.2's entry answers it.
2. *The host unknown, the part that brings the interface known: draw the box in the middle of that part's face?* No. The middle of a face is a guess, and nothing is guessed. Under T9.2 each side says where it is on its own part, and the question goes away.
3. *`proa.ama-stow` in `briefs/proa.cad`.* The brief is the owner's and the app's; no session changes it. What the ruler found, tried on a scratch copy and left no trace of: the folded state now reads the ama 440 mm lower than the brief's `:chosen` text means, and `connector-blades` 1,678.4 mm apart instead of 1,382.2. Restating the one envelope in the ama's own frame, `:envelope 2440 mm 310 mm 750 mm`, gives back every figure as it read before (ama z 280..1030, the stow box y 3210..3960 z 1030..1340, 1,382.2 mm). Put to the owner; his word, or the trial's hand.

**Next:** T9.2, entry first (measure and propose, build nothing).
