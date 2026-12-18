# EOP-DISPATCH-CAD-T9 v0.1 — interim design

Opened 2026-12-15 on the T8 exit (cad-core-067, receipt `t8-exit.md`, `ebeb4a9`; rulings `0e341f2`). T8's standing rulings carry, with AGENTS as it stands (rule 18: no private store; rule 19: a session pushes `main` on a green gate). **T9's intent is the owner's to state.** Until it is, its first row is the one he put first.

| Row | What | Status |
|---|---|---|
| **T9.1 — the known unknown** (V&S Q16, ruled 2026-12-15: option (b)). **Closed by cad-core-068, 2026-12-15; rulings below.** | An interface is a specification and belongs to its part; its position, where it attaches to the rest of the product, is free. A stated interface is placed on its host whatever is behind it; its specification and its position are separate statements; its box stands with the part that brings it | **open, cad-core-068** |
| **T9.2 — a part declares its interfaces; a design clicks them together** (owner, 2026-12-15, the Lego picture; below). **Closed by cad-core-070 and 071, 2026-12-15; rulings below.** | An interface said once on the part it belongs to, fixed on it and reusable (four beam sockets of one kind; one flange wherever the drive goes); `connect` joining one part's interface to another's. Entry first: it bears on the ruling of 2026-12-02 that the brief's noun is the named connection | candidate, after T9.1; entry first |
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

## Rulings on cad-core-069 (2026-12-15): T9.2's entry; the form, put to the owner

An entry item: nothing built, the receipt alone. Accepted. Its three deviations (it ran the check on scratch briefs, read a few files the prompt pointed at without naming, left the receipt uncommitted as asked) are each right and declared.

**The form, accepted by the ruler and put to the owner for his word before any build** (the vocabulary is his intent):

- An interface is said on the part or assembly it belongs to, by path: `define <part>.<name> :kind interface`, with what it offers (`:offers`), where it sits on its own part (`:on`, `:at`), its box, how many (`:off`, `:spaced`, counted once for each copy of its part), the movement it permits (`:allows`, `:about`) and what crosses it (`:crosses`).
- A design clicks one side to its other side with the verb it has: `connect <interface> :to <interface> :as <name>`. The click is the position; where the host's side does not fix its own place, the click's position line says it.
- The engine holds the two sides to each other: kind, footprint, how many, movement, what crosses.
- No new word. The ruling of 2026-12-02 stands: the named connection is still the one thing that crosses; each of its feet is now said on its own part.

One thing the ruler adds to the proposal: **`:offers` may be left unsaid.** Early in a design the kind of a joint is often not known. A side that does not say it is open on kind ("matched so far"), not a mismatch.

**Open questions**

1. *"No other side".* Reported, as proposed: one line for each interface nothing joins. Not a fourth kind of gap, and it does not change where the design stands: a spare seat is allowed. The owner may rule otherwise; that would change the V&S's "Gaps are of three kinds".
2. *"Do not match".* Reported, never refused, each difference named; the click still places what it can, and it reads as a limit not met does. The brief is explored (owner, 2026-11: build it and note what is breached). The drawn level goes on refusing a mate that cannot be made.
3. *A click between two interfaces has no box of its own.* Right: each side has its box. This also answers cad-core-068's open question 1 (a joint that moves has a box on each part) and question 2 (each side says where it is on its own part; nothing guessed).
4. *`:crosses` a closed list, `load` and `power`.* Accepted; another lands with the design that first needs it.
5. *The existing form stays alongside.* Yes, with no date for withdrawing it: a joint sketched before its sides are known is the conceptual phase. One joint is said in one form or the other.
6. *The V&S's sentence that `interface` belongs to the draughting set.* The ruler restates it when the build is ruled, not before: the V&S says what is.
7. *A part inside a part that is several off is counted once, not once for each copy.* A real finding, and against the owner's sense (a part moves as a unit, with what is in it). Not in this build: it may change how an existing brief reads. A row of its own, entry first.

**Deviation 1 of cad-core-068** is answered: `interface  <name>: placed, on <host>; its part <part> is not: <why>`. Built in the first item below.

**The build, on the owner's word, as two items** (seven slices is too much for one session):

- **cad-core-070:** the interface on its part, the click, and the boxes (the receipt's S1 to S3), with the wording above.
- **cad-core-071:** the match, interfaces on assemblies, `realise`, and the documents (S4 to S7).

Row added: a part inside a part several off, counted for each copy (entry first).

**Owner, 2026-12-15, to the form above: "yes".** The form stands as put. "No other side" stays as ruled (a report, not a gap); he did not rule otherwise. cad-core-070 is issued.

## Owner (2026-12-15): a public-surface audit

"can we instruct a pub audit - a bad code smell if they are littered all over the place - and often an indication that we are missing a crate?" Where it stands: `public-api/budgets.txt` holds 805 public functions over nine crates (cad-board 362, board-core 167, cad-vocab 128, cad-engine 66, cad-lower 24, cad-freecad 20, cad-fusion 19, cad-mcp 16, cad-inspect 3). The ratchet stops the number growing; nothing has asked whether the number is right, or what its shape says about where the crate boundaries are. **cad-core-072, entry: measure and propose, build nothing.** It runs after cad-core-070 returns and before cad-core-071, because 071 would make cad-board's mate table public for cad-vocab to use, and a thing two crates both need is the smell the owner names.

## Rulings on cad-core-070 (2026-12-15): T9.2, 1 of 2

Accepted as built: 3d4a0ef, f342f5f, 078fc80, receipt 96774d3, pushed by the session under rule 19. Gate green once: 1,241 tests, 0 failed; 120 corpus designs, 0 facts differing; the two frozen briefs and the two under `briefs/` read byte for byte as before. No stop condition met. Every box the entry predicted came out as predicted.

**Scoreboard, the owner's Lego statement against what is built**

| Intent | Stands |
|---|---|
| The pin and socket are the interface, fixed on the part | Built: `define <part>.<name> :kind interface`, counted for each copy of its part |
| Moved as a unit | Built: each side's box stands, moves and turns with its own part |
| Clicked together | Built: `connect <interface> :to <interface> :as <name>`; the click is the position |
| The other side has to match | Not built: cad-core-071 |
| A side on an assembly; the brief's side tied to the drawn one | Not built: cad-core-071 |

**Deviations**

1. *`Ty::Crossing`, one more public line.* The ruler's error, not the session's: the prompt said no public surface grows and the ruled form needed a slot type in a public table. Accepted as built. Whether that table should be public at all is cad-core-072's to say.
2. *An interface on an assembly refused as not read yet.* Right. 071.
3. *Two refusals not listed* (`:about` without `:allows`; a crossing said twice). Accepted.
4. *Sides that do not face each other are reported, not refused.* Right, by the ruling on "do not match".
5. *A quarter-turn carries its sign.* Accepted; see question 2.
6. to 11. Accepted as declared.

**Open questions**

1. *A part several off, placed copy by copy by a click, whose own `:spaced` then disagrees.* Reported, in 071 with the match: the part says one spacing and its interfaces put it at another. One line, both figures. Never refused.
2. *The sign of a turn.* **Right-handed about its axis**, as both kernels have it: +90 about z takes the part's length to the product's width. One consequence to carry: until now 90 and 270 drew the same box, and for an interface off its part's centre they no longer do. When the proa's ama is said in the new form, which of its sides becomes the bottom when folded (owner, 2026-12-15: "90 degrees so side becomes bottom") is decided by that sign, and is the owner's to confirm then.
3. *Sides of unequal count.* 071's match reads the pairing and says which are left with no other side.

**Next:** cad-core-072 (the public-surface audit, entry), then cad-core-071.

## Rulings on cad-core-072 (2026-12-15): the public-surface audit

An entry item: nothing built, the receipt alone. Accepted, method and all (every public name marked in a scratch copy and the compiler asked who uses it). Its deviations are right and declared.

**What it found, against the owner's two suspicions**

| Suspicion (owner) | Found |
|---|---|
| Public names littered about | 759 hand-written public functions, not the 798 the ratchet counts: its counter has two faults (39 too many). 52 have no caller outside their crate (4 have none at all). 41 more are read only by their own crate's tests. 22% of the surface is not needed |
| A missing crate | One: **the kernel's document**, what a kernel is handed and what it hands back. Today it sits in cad-lower, so cad-freecad and cad-fusion depend on the lowering and the board to get at it. As its own crate the compiler would hold the emitters off the board (Law 3) |
| | No pair of crates shows code in the wrong crate. cad-board's 108 names for cad-vocab alone are the board's write side and the check is its one writer: a right boundary |

**Open questions**

1. *board-core has one dependent, against rule 16's wording.* Put to the owner; the ruler's recommendation is to keep it as a crate (its 38 contract methods are a clean seam, and folding it back is churn for no narrowing) and correct rule 16's sentence.
2. *A name read only by its own crate's tests.* A fixture, by rule 14 as it stands: it goes behind `test-fixtures`, out of `api`. A name an example or a gate script needs stays.
3. *`KernelProfile`'s home.* Not ruled here: the new crate's own entry item measures both homes and the owner chooses.
4. *`Order::before`, called by nothing.* It leaves the trait, with the narrowing.
5. *The macro-made tool functions in cad-mcp's budget.* No: the budget counts hand-written functions. The tool surface is the V&S's table of twelve.

**`Mating::of` (the case in hand).** It stays in cad-board; cad-vocab already depends on the board and a second copy of the table would be the smell. cad-core-071 exposes one reading, `InterfaceKind::mates_with`, and nothing more.

**The order, accepted**

- **cad-core-073** (smaller model): the ratchet's counter put right and the budgets set to the true counts; then the 52 narrowed, a commit for each crate.
- **cad-core-071**: the match (T9.2, 2 of 2), with `mates_with`.
- **cad-core-074** (smaller model): the 41 test-only names behind `test-fixtures`.
- Rows added: `Ty` out of cad-vocab's public surface (three problem variants carry its printed name instead); **the kernel's document as a crate, entry first, on the owner's word.**

**Owner, 2026-12-15, to the two put to him on cad-core-072: "1 agree 2 agree".** (1) The kernel's document is taken up as a crate, entry first, after cad-core-071; `KernelProfile`'s home is measured there and is his to choose. (2) `board-core` stays a crate; AGENTS rule 16's sentence is corrected to say so.

## Rulings on cad-core-073 (2026-12-15): the public surface narrowed

Accepted as built: d31cdb2, 5a81926, 591e86b, 4fb508c, 7590268, 92bd756, receipt 29bdd82, pushed under rule 19. Gate green once; no test changed; no stop condition met. The fixed counter gave exactly the audit's figures.

| | Before | After |
|---|---|---|
| Public functions budgeted, nine crates | 805 | 706 |
| board-core | 167 | 127 |
| cad-board | 362 | 320 |
| cad-freecad | 20 | 7 |
| cad-fusion | 19 | 18 |
| cad-vocab | 128 | 125 |

**Deviations**

1. *board-core 127, not 128.* Right: `Order::before` had a default body and was counted. The audit's note was wrong by one; the true count stands.
2. *Twelve names marked for tests only instead of deleted.* Right against the prompt's two clauses, which pulled opposite ways (delete on dead code; change no test): the ruler's wording. See the question.
3. *The ratchet has no `--self-test`.* The ruler's error: the flag was copied from the audit's receipt into the prompt without being tried. What the session ran in its place is accepted.
4. Accepted.

**Open question**

1. *The twelve names only their own file's tests call.* A function nothing but its own test calls is not in the product, and a test of it pins nothing the product does. In cad-core-074 each is deleted with the tests of it, and listed in the receipt by name, unless the session can name the rule of the V&S it states: then it is kept, listed, and the ruler decides.

**Next:** cad-core-071, the match.

## Rulings on cad-core-071 (2026-12-15): T9.2 closes

Accepted as built: 59db370, 1abff7c, 45ff4ac, b64b30c, receipt 996654d, pushed under rule 19. Gate green once: 1,258 tests, 0 failed; 120 corpus designs, 0 facts differing; the four briefs read byte for byte as before; the 8 m platform's verdicts unchanged. No stop condition met. cad-board's public functions 321, by the one method ruled.

**Scoreboard, the owner's words of 2026-12-15 against what is built**

| Intent | Stands |
|---|---|
| The interface is a specification, fixed on its part | Built (068, 070) |
| Its position is free; the part moves as a unit | Built (068, 070) |
| A part not yet designed is still placed by its interface | Built (068, 070) |
| Clicked together to form the design | Built (070) |
| The other side has to match | Built (071): kind, footprint, how many, movement, what crosses; no other side; reported, never refused |
| Bridgeable down to the drawn part (2026-12-03) | Built for a part not yet made; not yet shown on a made part with its interface drawn (question 3) |

**Deviations.** All ten accepted. On 1: the `design` line does not count mismatches, as it does not count limits not met; the match's own line says it. On 7: a click's copies are its pairs of sides.

**Open questions**

1. *A click turned in one state only.* Matched through its every-state turn for now. A state's own turn matched in that state lands with the brief that needs it. Row.
2. *The axis of a movement.* Each side's axis is its own part's and turns with its part, as its box does (cad-core-068, item 3). Right as built for an upright host; a host itself turned is the same row as 1.
3. *Where a drawn interface is judged.* It should be where each state's build puts it, as an instance's box is. Not built, and tested only on a part not yet made, because no fixture has a made part with its interface drawn. It lands with the first part of the 39 ft boat that is drawn (the draughting pack's row, waiting on the owner naming that part). Said in the V&S as not yet.
4. *A side joined only in an alternative set aside.* Not right as built: set aside is not in the design, so that side has no other side, and the line should say which alternative would have joined it. Row, with 1 and 2: one small item.

**The V&S, by the ruler** (the same commit): "Connections" restated (an interface is said at two levels; the connection is what crosses); the known unknown marked built; a paragraph "A part declares its interfaces; a design clicks them together" in "The design brief"; Q16's row marked built. Appendix checks all current.

**Next:** cad-core-074 (the test-only names); then the kernel's document as a crate, entry first. The trial now has the form to say the 39 ft boat's interfaces in (its V&S v0.24, section 3).

## Rulings on cad-core-074 (2026-12-15): the test-only names; the audit's narrowing closes

Accepted as built: 6d5472e, 377eac4, 6fcfc33, ac52121, ae63dcf, receipt e212022, pushed under rule 19. Gate green once; no test stopped running; no stop condition met.

**Public functions budgeted, nine crates: 805 at the audit, 687 now** (board-core 127, cad-board 321, cad-engine 62, cad-freecad 6, cad-fusion 14, cad-inspect 3, cad-lower 24, cad-mcp 16, cad-vocab 114). cad-board's one rise is the method ruled for the match.

**Deviations**

1. *Budgets 114, 62 and 6, not 98, 58 and 5.* Right, and the audit's list was wrong here, not the session: 21 of its 41 "test-only" names are also called by their own crate's library code, which the audit's count of outside callers did not separate. A feature cannot hide what the crate itself uses. The true counts stand.
2. to 5. Accepted.

**Open questions**

1. *The ten kept of the twelve.* Kept. None is public; each is a test's way into a table or a law of the V&S, and removing them buys nothing.
2. *The 21 left public because their own crate calls them and only its tests read them from outside.* Left. Narrowing them means a second function beside each for the tests, which is more code to say less. Closed; not carried.

**What is left of the audit:** `Ty` out of cad-vocab's public surface (a row); the kernel's document as a crate (cad-core-075, entry).

## Owner (2026-12-15): the V&S's Vision paragraph

The ruler put the owner's statement of the intent into the V&S's Vision (92f6b21: the LLM understanding the designer's intent and translating it into an executable draughted file; free thinking funnelled to draughting; continuous linked auditable change, not a succession of prompts). Owner, on reading it: "that v&s works".

## Rulings on cad-core-075 (2026-12-15): the kernel's document as a crate, entry

An entry item: nothing built in the repository, the receipt alone; both homes for `KernelProfile` built and measured in a scratch copy, then removed. Accepted. Its deviations are right and declared, the judgement on `Fcstd` among them.

**What it found.** The crate is `cad-document`: the part, drawing and assembly documents a kernel is handed, the report and counts it hands back, and the contract between them. No cycle either way. Public functions stay 687: the move narrows nothing; what it buys is what the compiler then refuses.

**Open questions**

1. *`KernelProfile`'s home.* The owner's. The ruler recommends (i), in the new crate with the board depending on it: the profile is what a kernel says of itself, the new crate then depends on nothing else in the workspace, no board type can become a field of a document, and cad-freecad's library can no longer reach the board, the lexicon or the lowering. (ii) leaves the whole board under the document and both emitters. cad-fusion reaches the board either way (its oracle is a board oracle); that is as designed and is said, not hidden.
2. *`SolidFormat::Fcstd` moving with the document.* It moves as it is, by the T5 ruling on `fcstd`. Not a halt. A neutral name is not taken up: it would change every stored key for no change in what is built.
3. *Law 13's sentence naming cad-lower.* Restating the crate's name is carrying the ruling, not changing the law: the law says what holds, the name says where it sits. The ruler restates it when the build is ruled.
4. *The step gate not following a re-export to cad-vocab and cad-mcp.* Accepted as it is: one small file, and the item gate runs everything.

**The build, on the owner's word on question 1, as two items:** cad-core-076 (the crate made and the files moved, behind re-exports so no consumer changes: the receipt's slice 1); cad-core-077 (smaller model: consumers' imports, the re-exports dropped, the comments, and the item gate from a cold store: slices 2 to 4). The final gate rebuilds every corpus design from source, because moving the files changes the run store's salt: long, the Mac on mains.

## Owner's statement (2026-12-15, evening): a domain, and designs made from it

"the wrinkle here is similar to bpmn: the engine executes bpmn, BUT a workflow is a separate bpmn template, which is used to clone same workflow instances. CAD is the execution engine, BUT a board or domain (F1 car; proa; lathe; etc) needs a template or board or domain to be defined: say a list of assembly / part 'types'. So I have a proa board, which makes designing another proa repeatable, and more importantly gives the LLM, via MCP / intent mapping to dsl, a vocabulary to do the draughting. This is the last piece to the puzzle. We need cad engine to a) define a domain or board, b) allow HIL to pick a board as context, then start another design. Bit like proa: now that has one V&S, BUT I am draughting a 39 footer and a 20 footer. See the problem."

Recorded as stated; nothing ruled and nothing built. The ruler's reading and the questions it raises were put to the owner the same evening. One thing noted at once: "board" already names something in the engine and the V&S (what every move is judged on), so the new thing needs a word of its own; "domain" is the owner's other word for it.

**Owner, the same evening, to the ruler's reading:** "domain intent is the generic proa V&S part; the fork is 2 designs from that, 39 footer and 20 footer, where the details of the domain assembly and parts (list) are defined: that's the separation, I think. So I think we really need a domain definition vocabulary, such that anyone could define a template (new domain) for a class (hate object orientated shit) or genus: a PCB, an induction heater, a GPU chip, you get the idea. Then the HIL fires up a cad session, declares the domain, and will see all designs (instances) of that domain, or create a new one. This I think is the workflow, and the extensibility of the CAD engine."

Taken from it: (1) the domain's intent is the generic part of the product's V&S; each design's details are said apart, and a design is made from the domain; (2) the domain is defined in the vocabulary, by anyone, with no change to the engine; (3) the session's workflow: declare the domain, see its designs, open one or start one; (4) a template and its instances, as a workflow definition and its runs, not a class and its subclasses. **Row T9.3 — a domain, and designs made from it. Entry first: cad-core-078.** It goes ahead of the kernel's-document crate (076, 077), which waits on the owner's word on `KernelProfile`'s home.

**Owner, 2026-12-15 20:19, to the ruler's "honest limit" on T9.3:** "design is interfaces, envelopes, and assemblies and parts can be undefined: that is fine. And yes, fully draughting a gpu mask: massive job. This as it stands is upstream of that. But no reason why that part / sub-part level design cannot be behind the DSL: if it can be CAD, then it has, by definition, a standard lexicon, or it can't be drawn."

Taken from it, and correcting the ruler: (1) a domain and a design are complete as interfaces and envelopes, with assemblies and parts undefined; that is the design level and not a shortfall of it. (2) What lies below the brief for a kind of product the engine cannot yet draught is not out of reach: it is a lexicon pack not yet written. Anything that can be drawn has a standard vocabulary, and that vocabulary goes behind the DSL as the mechanical one has. So the domain's extensibility has two parts: the domain itself, defined in the brief's words by anyone; and, below it, a draughting pack for its kind of thing (V&S Q14 is the first of these). cad-core-078's answer 9 is read in that sense.

## Rulings on cad-core-078 (2026-12-15): T9.3's entry; the form, put to the owner

An entry item: nothing built, the receipt alone. Accepted; its four deviations are right and declared. No stop condition met.

**What it measured.** The 8 m and 39 ft briefs share their states, their capabilities word for word, the same three bounded measures and the same kinds of joint; they differ in figures, counts, positions, choices and in kinds one has and the other lacks. A brief with every figure `?` checks cleanly, its clicks read "matched so far", and a requirement that is about structure (the ama locked to the hull when sailing) reads met with no figure at all. So a domain's structural verdicts hold for every design that keeps its connections.

**The form, accepted by the ruler and put to the owner for his word before any build**

- A domain is a brief that says it is one: `define proa :kind domain`, in `domains/<name>_v<n>.cad`. Its `?` reads "each design gives it", not as an open question. No boxes.
- A design names the domain it was made from: `:domain "<file>"` on its product line. It holds every statement it has and reads by itself; the domain is only ever compared against. Nothing is inherited.
- A design's assembly or part is the domain's where their paths under the root are the same, and by nothing else.
- Reported, never refused, and not a gap: what a design leaves out, what is its own, and where it departs (the domain says a value and the design says another).
- A domain changes as a V&S does: a new version beside the old, a delta each design is worked through, and only then does the design name the new version.
- One V&S for the product: generic sections the domain rests on, and a section for each design.
- The session: `conduct` lists the project's domains; one new tool, `domain`, gives a domain's nouns, the designs made from it and where each stands, and the starting text of a new design. The server holds no current domain and writes no file.
- No new verb.

**Open questions**

1. *The kind's spelling.* `:kind domain`: the owner's word.
2. *A design's own sections of the V&S.* `:rests-on` on a design's product line, read as on a module. No new word. The refusal "the product rests on nothing" stays for a product with no domain and for a domain.
3. *The domain's version.* In the file name, as the V&S has it, so a change can be shown as what changed.
4. *The proa V&S's shape.* The owner's and the trial's: the 39 footer's own details set out as a section of its own, as section 11 is for the 20 footer.
5. *A limit whose bound is `?` is not listed among the open questions.* A defect; fixed in the first build item, under the stop clause that no frozen brief reads differently.

**Answer 9, corrected by the owner's words of 20:19.** The receipt says a new thing crossing a joint, a new kind of joint, a new unit or a new measure each needs an engine change, so "anyone, with no change to the engine" holds only for names. That is a fault in what is built, not a limit of the intent, and the ruler made part of it: `:crosses` was accepted as a closed list of two (cad-core-069, question 4). Ruled now:

- **What crosses a joint is a name, and the domain's to say.** `:crosses` takes any names; the match holds the two sides to the same names; a design using one its domain does not is a departure, reported. The closed list goes, and `Ty::Crossing` with it. In the first build item.
- **A kind of joint that is not mechanical** (a connector, a pin header), **and a figure in a unit that is not a length or an angle** (a current, a frequency): these are the draughting pack below the domain, by the owner's rule that what can be drawn has a vocabulary. Rows, with Q14; not this build. Until then such a side leaves `:offers` unsaid and reads "matched so far", and such a figure is recorded with `:says`.

**The build, on the owner's word, as three items, then the proa's own domain**

- **cad-core-079:** a domain read and reported; a design names its domain, and what it leaves out, adds and departs in; `:crosses` as names; the limit's `?` listed.
- **cad-core-080:** a domain's change as a delta; a design's own sections of the V&S.
- **cad-core-081:** the session: `conduct` and the `domain` tool.
- Then `domains/proa_v1.cad` and the two designs, by the owner in the app.

**Owner, 2026-12-15 21:22:** to the domain's form, "yes": it stands as put, `:kind domain` with it; cad-core-079 is issued. To `KernelProfile`'s home (cad-core-075, question 1), "option i for the new crate": **ruled (i)**, in `cad-document` with cad-board depending on it; cad-core-076 follows cad-core-079 (one build session in the tree at a time).

## Rulings on cad-core-079 (2026-12-15): T9.3, 1 of 3

Accepted as built: fef0105, dbe1496, 727f597, b4731ca, receipt 290a7da, pushed under rule 19. Gate green once; 0 facts differing; the four existing briefs read byte for byte as before, after every slice. No stop condition met. cad-vocab's public functions 116 (two for the report beside its domain); `Ty::Crossing` gone.

**Scoreboard, the owner's words of 2026-12-15 (evening) against what is built**

| Intent | Stands |
|---|---|
| A domain is defined in the vocabulary | Built: `define <name> :kind domain`; its `?` reads "each design gives it"; structural verdicts with no figure |
| A design is made from a domain, and reads by itself | Built: `:domain "<file>"`; nothing inherited; left out, its own and departs reported, never refused |
| Anyone, with no change to the engine | Built for names, structure and what crosses a joint (any name). Not for a kind of joint or a unit that is not mechanical: the pack below, a row |
| The generic part of the V&S, and each design's own | Not built: cad-core-080 |
| A domain changes, and each design is worked through the change | Not built: cad-core-080 |
| Declare the domain, see its designs, open one or start one | Not built: cad-core-081 |
| The proa's own domain, the 39 and the 20 | Not written: the owner's, in the app, after 081 |

**Deviations**

1. *Two private notes read, against rule 18.* The seventh time. Recorded; nothing built rests on them. The harness puts the notes in front of the session at its start; the rule cannot stop that, only the notes being removed can. Put to the owner.
2. *Slice 2's code before its fixture.* Declared; the rule stands.
3. to 5. Accepted.

**Open questions**

1. *A domain does not print its limits.* It should: its measures and their bounds are among its nouns. Listed, each with its bound or "each design gives it". In 080.
2. *What the comparison leaves out.* Prose is not compared: right, the V&S's own delta is where prose changes are found. A crossing the domain leaves unsaid is each design's to say: right. But a domain's requirements and limits are what hold for every design of the kind, so a design that leaves one out, adds its own or states one differently is reported as kinds are. In 080.
3. *A requirement's `:by ?`.* Listed as a question in a design and under "each design gives it" in a domain, as a limit's bound now is; under the same stop clause. In 080.
4. *A drawn design that brings a domain in.* Refused: a drawn design realises a design, not a domain. In 080.
5. *The count of departures.* By path, not by line.
6. *Where `check_brief` takes the project to end.* As built.
7. As designed: 080's.

## Rulings on cad-core-080 (2026-12-16): T9.3, 2 of 3

Accepted as built: a38555d, 8f686eb, 765209c, 03c353f, receipt 0c20b18, pushed under rule 19. Gate green once; 0 facts differing; the four existing briefs read byte for byte as before; the 8 m platform's verdicts unchanged. No stop condition met. cad-vocab's public functions 119.

**Scoreboard, the owner's words of 2026-12-15 (evening)**

| Intent | Stands |
|---|---|
| A domain is defined in the vocabulary | Built (079); its measures, limits and requirements listed (080) |
| A design is made from a domain, and reads by itself | Built (079); limits and requirements compared too (080) |
| The generic part of the V&S, and each design's own | Built (080): `:rests-on` on a design's product line |
| A domain changes, and each design is worked through it | Built (080): the delta against another version; "a later version is beside it" |
| Declare the domain, see its designs, open one or start one | Not built: cad-core-081 |
| The proa's own domain, the 39 and the 20 | Not written: the owner's, in the app, after 081 |

**Deviations.** All five accepted. On 5: the session started before the note store was moved aside; a new, empty `memory` folder was made by the harness at 22:24 and nothing has been written in it.

**Open questions**

1. *A design's statement resting on another design's section.* Reported too. It needs the other designs of the domain in hand, which is 081's.
2. *The `sources` line.* A design's statements count as resting on its own part of the V&S, as what lies under a module rests on its capability. In 081, under the stop clause that no existing brief reads differently.
3. *The delta's closing line.* It gives the path as the design would write it, from the design's own file.
4. *`--rests-on <section>`* names the design whose own part the section is. In 081.

**The ratchet's review line.** cad-vocab's `pack` now puts 24 names into `api` against a review mark of 12, and the crate's public functions have gone 114, 116, 119 over two items. Each addition was needed and justified; the shape is what wants looking at. Row, with `Ty`: the brief's readers given a seam of their own, one small item after 081.

## Owner (2026-12-16): why the public surface matters, and what good separation is

On the vocabulary: "I would expect the vocab to expand: as we cover new domains they will have specialist draughting functions, and we only have a few domains; I would then expect it to taper off." (The lexicon, 87 words, did not grow in T9; what rose was cad-vocab's public functions, a different count.)

On the audit: "this is the one thing that poisons ai coding - not as bad as java spring runtime di - but it doesn't help - and this is the primary reason I am focused on it - more than it's just lazy coding." And: "I want crates for domain capabilities - this is my thinking - and this is my definition of good functional separation."

Recorded as stated. It bears on AGENTS rule 16, which today draws a crate boundary by a second consumer or a release cadence, not by capability; nothing is re-ruled until the owner says. Where the audit stands by the measure that fits his reason (what a session must read to find its seam): seven modules put more than 12 names into a crate's surface (cad-lower `model` 36, cad-engine `outcome` 32, cad-vocab `pack` 25, cad-board `assembly` 19, cad-vocab `check` 18, cad-board's re-export of board-core 17, cad-board `kinds` 16); cad-board as a whole is 321 functions and 201 names, judged "boundary right" by cad-core-072 and not challenged by the ruler.

**Owner, 2026-12-16 08:31, to the ruler's view of separation:** "Yes - and nouns are the shared crates often - functions usually are easier to group into a functional capability set - but lets reframe it - and then lets plan a second audit and follow up with a crate refactor … I agree with your more detailed view - lets make it so." AGENTS rule 16 is reframed in the same commit: a crate is one capability, or a set of nouns capabilities share; three tests of a boundary; one consistent state stays one crate with seams.

**Row T9.4 — the crates follow the capabilities.** The order, as the ruler recommended and for the owner's word: (1) cad-core-081, which finishes the domain (T9.3); (2) cad-core-076 and 077, `cad-document`, already ruled and by the new rule a noun crate; (3) a second audit, entry: the system's capabilities and nouns named, what each must and must not know, the design brief measured first as a crate of its own, the seven modules past the review mark, cad-board as a whole, and the review line made a ratchet; (4) the refactor, one crate an item, each ruled from the audit.

## Owner (2026-12-16 08:38 and 08:41): a product's V&S and its domain flow together; what makes one domain differ from another

"I want you to review the latest proa v&s: the structure of these, for a cad draughting project, needs to align to the domain / board definition capability; they have a flow together." And: "the reason for domain board differences will come down to the structure 'shape' that will end up being draughted, and how that is broken down (into assemblies and parts, and interfaces) … there has to be a reason why one domain / board doesn't suit all, and it comes down to not starting with a completely blank canvas? which we should still be able to do btw; but a pre-defined domain board is a massive time saver."

Taken from it: (1) a domain is a breakdown, kept: how a kind of thing is divided into assemblies, parts and interfaces; domains differ because breakdowns do. (2) The blank canvas stays: a design that names no domain is whole, as every brief is today. (3) A product's V&S is shaped to its domain: a generic part the domain rests on, and a part for each design. The ruler's review of EOP-VS-PROA-001 v0.24 against that was given to the owner the same morning (the 20 footer defined by reference to the 39; generic and design-specific mixed in every section; the capabilities stated only in the brief; four assemblies in the V&S against six modules in the brief; sections too large to trace against; history inside the statements); a move map is offered, nothing in the proa V&S changed.

## Owner (2026-12-16 08:50): two phases, and undefined as a first-class state

"most of the proa time was me refining and clarifying the definition of a proa, and then allocating and breaking down into assemblies and parts for manufacture (this is the second phase really); and to do that the domain model / board must accommodate 'tbd', and the interfaces or connectors come before the rest of the assembly parts are defined … it has to handle undefined as a first class state. This is a little nebulous, but it is how good designers think: they ignore detail, go after the big picture, then drill into details; and cad doesn't really like that."

Taken from it: (1) a domain is made in two phases, the **definition** of the kind of thing (what it is, what it must do, how it behaves) and then its **breakdown** for manufacture (interfaces first, then assemblies and parts); the ruler's "a domain is a breakdown, kept" was half of it. (2) Undefined is a state a design is allowed to be in, said and not hidden. Where the engine stands on (2): built for a figure (`?`), a part with no size, an assembly with nothing in it, a part not yet designed but placed by its interface, a connection still considered, alternatives, verdicts "met so far" and "not yet testable". **Not built: a choice that is not a figure cannot be said to be undefined.** A face, a movement, a kind left out is read as its default (the centre, rigid, one off), so "not yet decided" and "decided: the default" read the same (cad-core-078, answer 2). Row added: undefined said for a choice, not only for a figure; entry first.

## The proa V&S: move map, v0.24 to the domain's shape (ruler, 2026-12-16; for the owner's word; nothing in the proa V&S is changed)

What v0.24 is, by measure: 44,591 words; a design log kept by topic, with rulings, thoughts, proposals, studies and superseded material interleaved in each section (one paragraph of 4.4 is 6,391 words; 4.1 has 52 paragraphs of which about a dozen are superseded). Sections 1 to 10 are written as the 39 footer; section 11 says what the 20 footer takes from it.

**The shape proposed (v0.25, a restructure only: no ruling and no figure changes)**

- **Part A, the proa: the domain. No figures.**
  - *A-I, the definition* (phase one): A1 what it is; A2 what it must do; A3 its states; A4 its capabilities, a section each (skeleton; ama and its fold; skins; rig; boards and steering; foils and their sockets), each saying what it provides, how it works as ruled, and what is still thought or open.
  - *A-II, the breakdown* (phase two): A5 the interfaces, first; A6 each capability's kinds of part, undefined allowed; A7 the measures that are bounded, named without bounds; A8 how it is built and proved.
- **Part B, the designs, as peers:** B0 the designs and their order; B1 the 39 footer; B2 the 20 footer. Each: its mission, its limits and sizes, what it has beyond the domain, what it leaves out, its own requirements, its studies' figures.
- **Part C, working material:** C1 open questions, each marked domain, 39 or 20; C2 superseded and withdrawn; C3 the reconciliation, worked off and then removed; C4 the revision record, with the "was …" history lifted out of the statements into it.

**The map**

| v0.24 | Goes to | Note |
|---|---|---|
| 1 Vision | A1 (a Pacific proa that folds afloat, owner-drawn, wave-piercing, lee collar, the ama in the water); B1 (the Atlantic, the crew, why 39 ft) | Splits |
| 2 Limits | A7 (the measures: length, sailing width, folded width, ama width); B1 (every figure) | Splits; the history to C4 |
| 3 assemblies table | A4 headings and A6 | "R, the removable parts" is replaced by the brief's capabilities: rig, boards, foils |
| 3 part tables | A6 (the kind, what it is for); B1, B2 (how many, envelope) | "4 on the 39 footer; 2 on the 20" becomes a line in each design |
| 3.1 Initial sizes | B1 | Whole |
| 3.2 Interfaces | A5 | Nearly whole; the "Where" column to B1 |
| 3.3 Superseded parts | C2 | Whole |
| 3.4 Reconciliation | C3 | Whole |
| 4 what moves; states | A3 | Sailing, folding, folded to A3; aground and raft: the owner's call (below) |
| 4.1 The beam and its fold | A4 ama and its fold (the ruled fold, the sockets' form, one main beam, the lee collar to A4 skins, the stays to A4 rig); B1 (the widths across the boat, the 39 ft arithmetic); C2 (the sliding beam, the fold path, the knee) | 52 paragraphs: about 22 ruled or known, 12 thought or proposed, 12 superseded, 6 figures |
| 4.2 The beam joint | C2 | Written for the sliding beam; superseded 2026-12-11 |
| 4.2a Propulsion and power | B1 | Parked; not taken by the 20 footer |
| 4.3 Hull structure and build | A4 skeleton (the spine takes the primary loads, load paths, ring bulkheads, keel band); A4 skins (hull form); A8 (build); B1 (the spine's sizing, rescaled to 39 ft, frames' stations, end tubes, double bottom, cabin and roof, accommodation) | 26 paragraphs, about half principle and half the 39's study figures |
| 4.4 Boards and foils | A4 boards (dagger rudders, the ama board); A4 foils (the one 6,391-word paragraph, broken into ruled, thought and each boat's part) | The largest job |
| 4.4a Steering | A4 boards and steering; B1 (the crossing's self-steering) | |
| 4.4b Raft mode | B1 | Not taken by the 20 footer |
| 4.4c Jury rig | B1, as thought | Not taken by the 20 footer |
| 4.4d Righting from inversion | A4, as thought | To be proved on the 20 footer, so it is the kind's |
| 4.5 Build and verification | A8 (the structural core first; the test plan); B0 (the 20 footer is the structural test) | |
| 5 Ruled choices | Each line to the capability it rules in A4; build to A8; the 39's own (watermaker, thrusters, raft, double bottom) to B1 | The section dissolves: a ruled choice is said once, where it applies |
| 6 Requirements | A2 (folds afloat; takes the ground; the spine carries the bending; a board strike fails the board first; a foil lost without hull damage; works without its foils; the ama not mismatched); B1 (the crossing, the mooring at Bembridge, watermaker, self-steering, hurricane, unsinkable); B0 (the proof of concept is the structural test) | Splits by line |
| 7 Guidance | A4 skeleton (spine first) | |
| 8 Load cases | B1 | |
| 9 Reference design | B1 | Madness scaled is the 39's reference for size |
| 10 Open questions | C1, each marked | |
| 11.1, 11.2, 11.2a, 11.4a, 11.5 | B2 | |
| 11.3 What it takes from the 39 footer | B2, restated as what it leaves out of the domain and what it adds | The inheritance goes |
| 11.4 Its brief | B0, restated: each design has its own brief naming the domain | |
| Revision record | C4 | |

**For the owner to say before it is done:** (1) aground and raft: states of every proa of the kind, or the 39 footer's; (2) foils: a capability of the kind that a design may leave out; (3) the lee collar, spine first and the foam-sandwich build: the kind's rulings, both boats taking them; (4) thought and proposed material stays inside its capability's section under "open", not moved to Part C, undefined being first class; (5) the V&S takes the brief's six capabilities in place of "removable parts"; (6) who does the restructure, the ruler or the app.

**How it is proved to have changed nothing:** every sentence of v0.24 is found in v0.25 (by script); every figure of v0.24 is found in v0.25; the brief's `:rests-on` are moved to the new numbers in the same commit and every one is found; the brief's report is otherwise the same. The delta of v0.24 against v0.25 will read every section as different, once, the numbers having changed.

**Owner, 2026-12-16 08:58, to the six questions on the proa V&S's shape:** "1 - this is a classic boundary decision - I would say raft is all proa - and ability to take ground - or beach is proa instance specific - the 20 foot for sure takes to the beach - and in this case the 39 foot as well - but not all proa will be designed to take the ground. 2 yes optional. 3 now these are instance specific manufacturing choices, so a proa may use them, or may not, and still be a proa. 4 agreed. 5 yes. 6 - you do it as a new v&s version - the app conversing with me I will prompt to post change review - to check my design intent is still there."

**Done: `docs/eop/EOP-VS-PROA-001_v0.25.md`** (the ruler, by a script, so that it can be shown to have changed nothing). Every paragraph and table row of v0.24 is in it word for word, once (checked: none missing, none twice; the four bold sub-headings of v0.24's section 3 are replaced by section headings). Part A, the proa (1 to 8); Part B, what both designs choose (9), the 39 footer (10), the 20 footer (11, its numbers as they were); Part C, open questions, superseded, reconciliation, where each section of v0.24 went (15), the revision record. What his answer 3 did to the shape: the spine-first structure, the hull form, the lee collar and the build are not the kind's, so they sit in a section of what both designs choose (9), and Part A's skeleton and skins say little of their own yet. What v0.25 does not do, by design: no paragraph is split, so Part A still holds figures and paragraphs about both boats (the 6,391-word foil paragraph whole in 4.6); section 1, what a proa of this kind is, has no text of its own, v0.24 never having said it apart from the 39 footer; the open questions are not yet marked by whose they are; section numbers inside the text are still v0.24's. A paragraph is in "superseded" only where v0.24 itself labels it so.

**The brief is not touched and still names v0.24** (a change from the map above, which said the brief's references would move in the same commit): one section of v0.24 now lies in several of v0.25, so a statement is re-pointed to the one it truly rests on, statement by statement, by the owner in the app with section 15; that is where the sharper tracing is gained, and a mechanical re-pointing would have thrown it away. The engine reads v0.25's sections (checked with `--against`).

## Rulings on cad-core-081 (2026-12-16): T9.3, 3 of 3; T9.3 closes

Accepted as built: 1262846, fc61975, 60df696, receipt 95c195c, pushed under rule 19. Gate green once; 0 facts differing; the four existing briefs read byte for byte as before. No stop condition met. The server holds no current domain and writes no file. Thirteen tools. No note store read or written: the first receipt with nothing to confess (the folder is still empty).

**Scoreboard, the owner's words of 2026-12-15 and 16 on the domain**

| Intent | Stands |
|---|---|
| A domain is defined in the vocabulary, by anyone, with no engine change | Built (079) for names, structure and what crosses a joint |
| A design is made from a domain, and reads by itself; template and instance | Built (079, 080) |
| The generic part of the V&S, and each design's own | Built (080) |
| A domain changes, and each design is worked through it | Built (080) |
| Declare the domain, see its designs, open one or start one | Built (081): `conduct` lists the domains; the `domain` tool |
| The domain gives the LLM its nouns | Built (081): the `domain` tool's first answer |
| The blank canvas stays | As it was: a design naming no domain is whole |
| Undefined as a first-class state | Built for figures, sizes, parts behind interfaces, considered connections, verdicts; **not** for a choice that is not a figure (row) |
| A product's V&S shaped to its domain | The proa's v0.25 written by the ruler, for the owner's review in the app |
| The proa's own domain, the 39 and the 20 | Not written: the owner's, in the app |

**Deviations.** All accepted; the loosened `conduct` test is right (it would have gone red the day the proa's domain is written).

**Open questions**

1. *The `domain` tool saying a later version is beside the one asked for.* Yes.
2. *`start` given a name a design already has.* Refused, naming the design and its file: two designs of one name are the ambiguity the tool itself reports.
3. *Where designs are looked for.* The project, as built.
4. *`--rests-on <section>` asked of a domain.* It names the designs whose own part the section is.
5. *The V&S delta counting a design's statements as resting on its own part.* Yes, as `sources` now does.
6. *A design kept outside `briefs/`.* As built: the tool gives text, and `conduct` says where it goes.

1, 2, 4 and 5 go with the small item on cad-vocab's seam. cad-vocab's public functions are 122 and its `pack` puts 27 names into the surface: the first thing the second audit looks at.

**Owner (2026-12-16 09:04): the test of what is the domain's.** "the test for proa generic is: can the design still be a proa without 'it'? can it be a proa without foils? - yes - can it be a proa without being able to lie a hull (raft)? no". Recorded in the cad V&S and at the head of the proa's v0.25. What it shows about what is built: a domain today lists its kinds and a design that leaves any of them out is reported the same way. By the test there are two sorts: what a design cannot be without (the raft) and what it may leave out (the foils). **Row: a domain says which of its kinds a design cannot be one of the kind without; leaving one of those out reads differently from leaving out one it may.** For the owner: whether what a proa can be without belongs in the domain at all (marked as may-be-left-out, so the second boat and the LLM still get its nouns), or only what it cannot be without.

**The cad V&S, by the ruler** (the same commit): "A domain, and designs made from it" in "The design brief", with undefined as a first-class state and what is not yet built; the `domain` tool in the table of tools. Appendix checks current.

**Owner (2026-12-16 09:11), to the ruler's question on what a proa can be without:** "so proa instance can have things (assemblies / parts) not in the domain - so foils - a proa can be a proa without foils - and the proa domain / board probably should leave foils out (or make them optional) - so the 20 footer may have launching trailer wheels as part of its design - they are not part of the proa domain - so yes add anything - and possibly that is a new capability - we have a launching trailer domain board - and that is connected to the 20 footer instance??"

Taken from it: (1) a design adds what it likes beyond its domain: built ("its own", reported, never refused). (2) What a kind can be without is left out of its domain, or marked as may-be-left-out: not decided; the row stands. (3) New: a capability a design adds may itself be of a kind with its own domain (a launching trailer), **connected** to the design. The ruler's reading, for the owner: that is two things joined by an interface, each side said on its own part, as everything else in the brief is joined; not a design made from two domains at once. If so, it also answers (2): foils would be a kind of their own, joined to a boat at the foil socket, and a boat without foils simply has no such joint. Row: a design joined to a thing of another domain, across an interface; entry first, when a design needs it. Nothing built.

**Owner (2026-12-16 09:21):** "Is the V&S structure that cad app requires documented in the cad app V&S - as opposed to just the proa domain?" It was not: it was in this dispatch and in the proa's v0.25 only. Written into the cad V&S the same morning, "The shape of a product's V&S" in "The design brief". Row: `conduct` tells the AI the shape a product's V&S takes (with the small item on cad-vocab's seam).

## The app's review of the proa's v0.25 (2026-12-16; `receipts/inbox/proa-vs-v0.25-review.md`)

Read-only, by the design conversation at the owner's request; committed here as a record. Its check agrees with the ruler's: 501 of v0.24's 506 lines are in v0.25 once and unaltered, the five others being the version line and the four group labels replaced by headings. What it found, in the ruler's order of weight:

1. **Applied strictly, the owner's test empties Part A.** A proa can be a proa without a fold, without boards in cassettes, without foils or their sockets, without a spine, without righting itself. What is left is small and is nowhere written: two hulls of unequal size joined by a beam, the ama always to windward, a boat that shunts and so is double-ended with its rig and steering working from either end, buoyancy to leeward, and lying as a raft. Almost all that the 20 footer takes from the 39 (the fold, the sockets, the spine, the boards) is then in "what both designs choose" (9). **So the breakdown that saves the second boat its time is not "a proa"; it is this kind of proa, and the V&S's section 9 has no counterpart in the engine**, which knows a domain and its designs and nothing between. For the owner: one domain named for what it is; or two, the narrower made from the wider (a domain naming a domain: not known to work, entry first).
2. **A contradiction the owner must rule:** raft is every proa's, and 11.3 says the 20 footer does not take the raft mode.
3. **About 235 section numbers inside the text are v0.24's and now land on other sections.** The ruler's numbering reused v0.24's numbers for different sections; that is the cause.
4. Two of the restructure's own passages (the head paragraph, the table of 15) lack the "(v0.25:" mark; one italic of the ruler's overstates a ruling ("sailing, folding, folded and raft are every proa's": only raft was ruled).
5. Live rulings inside paragraphs v0.24 labels superseded (the flex kept for the new sockets), and superseded matter outside 13; contradictions v0.24 already held (a test article built first against the ruling that none is; the C-foil pair against three self-pitching foils "as the direction").
6. A draft of section 1 in the owner's words; twenty paragraphs to split, largest first; and, on foils as a kind of their own, that the socket is something a proa can be without, joins three kinds (boat, foil, drive), and that the match by equality would have to become "the leg needs no more than the socket gives".

Nothing is changed on the strength of it until the owner rules 1 and 2.

**Owner (2026-12-16 09:30), on the review's two questions:** "1 - agree your suggestion. 2 - the capability to raft / lie a hull - the 20 footer has that - by being a proa - if you follow, its design instance makes it capable." Ruled: (1) one domain, named for what it is: this kind of proa, the folding proa both boats are; the test of what is in it is whether a boat can be one of these without it; what makes any boat a proa is the opening of its definition. A domain made from a wider domain (a proa, then a folding proa) is a row, entry first, and is not needed to go on. (2) Lying as a raft is the kind's capability and every design of it has it; "the raft mode" that 11.3 says the 20 footer does not take is the 39 footer's storm provisions.

**Done: `docs/eop/EOP-VS-PROA-001_v0.26.md`**, by the same script from v0.24 again (every paragraph and row once, word for word; none missing, none twice). What changed from v0.25: the spine-first skeleton and the lee collar are in Part A, being this kind's breakdown; sections are numbered from 20, so no v0.24 number means something else and a reference in the text can no longer land on the wrong section (11 and its parts keep their numbers; section 33 says where each v0.24 section went); every word of the restructure's own is marked "(v0.26:"; the ruler's overstated italic on the states is corrected; the note about the document itself is at the front; the review's findings on live matter inside superseded paragraphs, and on the two standing contradictions, are noted where they sit. Still by design: no paragraph split; section 20 unwritten (the app's draft is in its review, for the owner to correct); the brief untouched and naming v0.24. The engine reads its sections. v0.25 is kept, as a version is.

**Owner (2026-12-16 09:34): a domain is not prescriptive.** "domains need not be prescriptive - the definition of a proa (generic) can be breached by a design instance - choosing to leave something out - or simply being silent on how the design implements 'it'; same as adding a new assembly / part / capability doesn't invalidate it being a proa."

Taken from it: a domain guides and is compared against; it never refuses, and no part of it is compulsory. That is as built (left out, its own and departs are reported, never refused, and are not gaps). **The row "a domain says which of its kinds a design cannot be without" is withdrawn**: there is no such kind. What remains of it is smaller and belongs to the row on undefined: a design that is *silent* on something of its domain and one that has *chosen* to leave it out read the same today ("left out"); whether to tell them apart is for the entry on undefined said for a choice.

## The app's review of the proa's v0.26 (2026-12-16; `receipts/inbox/proa-vs-v0.26-review.md`)

Read-only; committed as a record. v0.26 passes the same line check as v0.25 (501 of 506, the same five), and no v0.24 reference can now land on a section of the 20s. It gives: a draft of section 20 in two halves, each sentence marked as the owner's ruling, as read from the V&S but never ruled of the kind, or as the reviewer's; what is still in the wrong part with the domain as the folding proa; an order for splitting and a method (cut only at clause boundaries, add no word, each half marked with where the other is, so that a checker can show the halves are the original in order), with a first split shown; and both standing contradictions quoted by date. On those: the test article is settled by the owner's own text of 2026-12-14 (the 2026-12-05 item is superseded as to "built first", its test plan passing to the 39 footer's skeleton); the foils are open by the owner's own ruling of 2026-12-15 15:08Z until the 20 footer's trials, three foils being "the direction" and the pair of C-foils the layout it came from.

Nothing in it bears on the engine beyond what is already a row. Two things the ruler put to the owner on it: (1) v0.26 placed the spine-first skeleton and the lee collar in Part A on the strength of the owner's "agree your suggestion", against his words an hour earlier that they are each design's manufacturing choices; the app has read them as ruled of the kind; for the owner to confirm. (2) The foil layout that is open until trials is what the brief's alternatives are for: both kept, neither withdrawn, the choice made when the 20 footer has tried them.

**Owner (2026-12-16 09:44), on the spine-first skeleton and the lee collar:** "They are both boat choices - neither are needed for a proa - there are alternative solutions." Ruled: each design's, in "what both designs choose"; not the kind's. The ruler's v0.26 had put them in Part A on the owner's "agree your suggestion", which he did not mean so; owned up to him and corrected. **`docs/eop/EOP-VS-PROA-001_v0.27.md`**: again from v0.24 by the script, word for word (none missing, none twice); as v0.26 but for those two, back in 27 (27.2 structure: spine first; 27.4 the lee collar), and their part rows with them. v0.25 and v0.26 are kept, as versions are. The app's splits are to be written from v0.27.

## The proa's V&S v0.28, written by the design conversation (2026-12-16), checked by the ruler

On the owner's rulings of 09:46Z given in the app (section 20 as drafted less the two sentences on the skeleton and the lee collar; the test article labelled; both foil layouts kept; the splitting method agreed). Written from v0.27: section 20 is in, in two halves (what makes any boat a proa; what makes one of this kind, the folding proa), each sentence carrying its ruling's date or the v0.24 section it was read from; the mixed paragraphs are split, the 6,391-word foil paragraph broken at its dated entries; two headings added (27.7 the rig both designs choose; 28.10 the 39 footer's storm survival).

**The ruler's check, by script, v0.27 against v0.28:** 29 lines of v0.27 are no longer as they were (the split ones) and 96 lines are new outside section 20; **no word of v0.24's is lost and no figure is lost**; what is added outside section 20 is about 300 tokens, of which the repeated table headers, the v0.28 revision row, and the repeated subject or attribution at each cut (the app counts 93 words at the cuts). Section 20 is 365 words, new, the owner's as ruled. The engine reads its sections. Committed as the app left it.

**Left for the owner by v0.28's own note:** where unsinkability belongs ("Flooded, with its crew …" in 21 and "Unsinkable:" in 23.7); righting from inversion (23.8) and the jury mast sockets (in 24) still where v0.26 put them; the open questions not yet marked by whose they are. **Then:** the brief re-pointed to v0.28 statement by statement (section 33), and `domains/` cut from it.

**Owner (2026-12-16 10:02):** "Yes a boat can be a proa without being unsinkable. The jury mast sockets are an instance design detail - on proa 39 only - a proa does not need a jury rig to be a proa." **`docs/eop/EOP-VS-PROA-001_v0.29.md`**, by the ruler: v0.28 with three moves and nothing else (checked line for line): "Flooded, with its crew …" from 21 to 28.1; "Unsinkable:" from 23.7 to 28.10; the jury mast sockets' row from the interfaces (24) to 28.7; each marked where it now stands. Righting from inversion (23.8) is left in Part A, the owner not having ruled on it.

## Rulings on cad-core-076 (2026-12-16): the kernel's document becomes a crate, 1 of 2

Accepted as built: 970f6f3, receipt 7a36671, pushed under rule 19. `crates/cad-document` exists and depends on no other crate of the workspace; `model.rs`, `kernel.rs` and `counts.rs` moved as renames; `KernelProfile` in it, the board depending on it and re-exporting it where it was; cad-lower re-exports every moved name, so no consumer changed. Budgets as ruled: cad-document 15, cad-lower 11, cad-board 319; the total unchanged. Test count unchanged; both emitters' golden tests byte for byte; 0 facts differing in the three corpora. No stop condition met. No note store read or written.

**Deviations.** All five accepted. On 1: the ruler's prompt said the item gate would run from a cold store; the step gate ran first and took the cold run (723 s, of which 655 s rebuilding from source), so the item gate was warm (159 s). The facts compared were made from source by this commit, in this session.

**Open question.** *Is that proof enough, or should 077's gate run with the store off?* Enough. A second cold run would test nothing the first did not, and the gate is the gate. 077 changes the salt again, so its first gate after the change runs cold by itself; no store-off run is asked for.

**The measured cost of a cold run: about 12 minutes.** The ruler's estimate to the owner was 20 to 40.

**Next:** cad-core-077 (smaller model): the consumers' imports, the dependency edges removed, the re-exports dropped, the comments. Law 13's sentence is restated by the ruler when 077 is ruled.

## Owner (2026-12-16 10:19): the domain is the generic proa; folding and foils are added capabilities

"the V&S proa changes are to align to the cad engine domain / board definition, which splits a generic definition of a design domain, e.g. a proa, from the specific instances of a proa design, e.g. the 39 footer and the 20 footer. The test for the generic domain board definition (assemblies and parts == capabilities: ama and main hull, rig, beams) is: can a proa still be described as a proa without the generic design capabilities being implemented? It does NOT preclude additional design capabilities, e.g. folding or foils: a proa can still be a proa without them; but with the addition of those features or capabilities it's still a proa. So the V&S top level is the domain; then each design, or instance, is forked."

**This is not what v0.26 to v0.29 hold.** Those make Part A "the folding proa", with the fold, the beam sockets and the boards in it, on the ruler's reading of the owner's "agree your suggestion" at 09:30. By this statement the domain is the proa as such (main hull, ama, beams, rig), and folding is an added capability as foils are. The ruler has now misread that "agree" twice (the spine and the lee collar at 09:44, and this) and has put it to the owner to confirm before anything more is moved. If confirmed: Part A is the proa; the fold, its sockets, the boards in cassettes, the spine-first structure and the lee collar are capabilities these two designs add, each its own section between the kind and the designs; and the row "a design joined to a thing of another domain" is how such an added capability would be given a domain of its own.

**Owner (2026-12-16 10:25), on boards:** "Boards are lateral plane and steerable foils (rudders); a cassette is a design decision. A proa needs lateral plane and rudders; it does not have to choose to mount or house them in a cassette; the cassette housing is an implementation choice." Ruled, and with his statement of 10:19 taken as the ruling on the whole: **the domain is the proa as such.** What it needs is the domain's (a main hull, an ama, the beam joining them, a rig, lateral plane and rudders working from either end, buoyancy to leeward, lying as a raft). How a design answers a need, and what it adds beyond, is the design's: the fold with its pod beam, forked beam, sockets and linkage; boards housed in cassettes; foils and their sockets; the spine-first structure; the lee collar. The pattern, in his terms: the domain states the need; a design chooses the implementation. v0.30 of the proa's V&S is to be written so, by the design conversation, by whole paragraphs and with no word changed, and checked by the ruler.

**Owner (2026-12-16 10:25, again):** "a beam does not have to fold - folding is a design implementation choice." Confirmed in his own words: the beam is the proa's; that it folds is a design's.

## Rulings on cad-core-077 (2026-12-16): the kernel's document becomes a crate, 2 of 2

Accepted as built: eed9e62, fa6c9a5, ef618d5, receipt 3ad36fe, pushed under rule 19. Every consumer names the document from `cad-document`; cad-lower's re-exports are gone and its surface is the lowering and the report's readers (13 names, 11 functions, from 64 names). Budgets as ruled (cad-document 15, cad-lower 11, cad-board 319). Test count 1,300 before and after; the emitters' golden tests pass; 0 facts differing. No stop condition met.

**What the compiler now enforces** (`cargo tree -e normal`): cad-freecad's library depends on cad-document and nothing else of the workspace, so it cannot name the board, the lexicon or the lowering. cad-fusion keeps the board, its oracle being a board oracle, as measured and said in cad-core-075.

**Deviations.** All four accepted. The first step gate ran no tests because zsh did not split the path list; the session saw it and ran it again (AGENTS rule 20 gains a clause). `api::report` stands as the name of the report's readers.

**By the ruler, the same commit:** Law 13's sentence and the architecture's line now name `cad-document` as where the typed document model is; the V&S's status says the crate is made and what it buys; the owner's rule "the domain states the need, and a design chooses the implementation" is in the domain's paragraph.

**Where the review marks stand after it:** cad-lower is off the list. Still past 12: cad-document `model` 36 (moved whole, as measured); cad-engine `outcome` 32; cad-vocab `pack` 27 and `check` 18; cad-board `assembly` 19, its re-export of board-core 17, `kinds` 16. **Next in Zed: the second audit (T9.4, step 3), entry.**

## The proa's V&S v0.30, written by the design conversation (2026-12-16), checked by the ruler

On the owner's rulings of 10:19 to 10:25 and his yes to the headings: Part A is the proa as such (20 what a proa is; 23.1 the main hull, 23.2 the ama, 23.3 the beam joining them, 23.4 the rig, 23.5 lateral plane and rudders working from either end, 23.6 buoyancy to leeward, 23.7 lying as a raft). What these two designs add is in 27, a section each, and each set out as a small domain of its own (its requirements, what moves and its states, the capability, its interfaces, its kinds of part): 27.8 the fold, 27.9 boards housed in cassettes, 27.10 foils and their sockets, 27.11 righting from inversion, beside the spine-first structure, the hull form, the lee collar, the build and taking the ground. **The ruler's check, v0.29 against v0.30:** 10 lines no longer as they were, 29 new; no word lost, no figure lost; what is added is repeated table headers and the marks. The engine reads its sections. Committed as the app left it. The brief still names v0.24.

## Rulings on cad-core-082 (2026-12-16): the second audit, entry (T9.4)

An entry item: nothing built, the receipt alone; accepted, with its method (every public name's readers counted by the compiler in a scratch copy). Its deviations are right and declared; the stop clause was read rightly (it binds a crate proposed, and none that cycles is proposed).

**What it found, by the owner's measure (what must a session read to find its seam)**

| | Found |
|---|---|
| The system | Eleven capabilities and four sets of nouns, each said in one sentence. Every crate is one of them but cad-vocab, which is four capabilities and a noun set (reading source; the lexicon; the check; the brief; the checked program) |
| The brief as a crate of its own | **It cycles with the check.** The check's machine and its report hold the brief's types, and the brief's words are methods on the check's machine, which Rust will not let another crate add. Three ways of breaking it measured: a hook the engine wires at run time; the brief's readers above the check; the brief's nouns below it. The first is the indirection the owner wants rid of; the other two put the brief in two crates and widen the surface |
| cad-board | `Board` has 67 public methods of which 11 are the board's own; a session on the assembly has 45 of other layers' in front of it. A crate a layer still cycles through the one table |
| Dead names | 8 of the 16 kinds enums are read by nothing |
| Reaching too far | cad-lower depends on all of cad-vocab and reads only the program's types; 15 names are used for two or three different public types |

**Open questions**

1. Read rightly.
2. *The eight kinds enums nothing reads.* Out of the public surface. Deleted where nothing reads them, tests included; kept for tests only where a test pins a table of the V&S (as ruled on cad-core-074).
3. *The board's layers.* The first seam now: each layer's `impl Board` block moved into that layer's module, no public change. Reaching a layer through the board (`board.assembly()`) is a design with a raise in it: a row, taken up when the first seam has shown what a session then sees.
4. *The check's seven entries.* Kept; the three only tests use go behind `test-fixtures`. One entry is a change of design, not asked for.
5. *A ceiling above its count.* Fails until the line is lowered, so no slack is held.
6. *cad-lower off cad-vocab.* Not now: about 25 more public names to stop one edge is the wrong way round.

**For the owner: the brief.** He asked for crates for capabilities, and the brief is the capability most worth it; the audit says a crate costs either a hook or the brief in two. The ruler's recommendation: the seam now (the brief a top-level module of cad-vocab, its surface six groups none past 12, the check's door into it a listed few), which is needed whichever way it ends; and, if the owner still wants the compiler to hold the line, a later entry that builds the third way in a scratch copy: the brief's nouns and its judging as a crate below the check, the check its one writer, as the check is the board's. That is the owner's own rule (nouns shared, capabilities functions over them) and the shape the board already has; the audit counted its cost from declarations and did not build it.

**The plan, accepted, as items**

- **cad-core-083** (smaller model): the ceilings ratchet.
- **cad-core-084**: the brief's seam in cad-vocab, with `Ty` out of the surface.
- **cad-core-085** (smaller model): the behaviour ruled and waiting: cad-core-081's questions 1, 2, 4 and 5; `conduct` telling the AI the shape a product's V&S takes and that the domain states the need.
- **cad-core-086** (smaller model): cad-board: the dead kinds; each layer's `impl Board` block to its layer.
- **cad-core-087** (smaller model): cad-engine's `outcome` and cad-document's `model` split by what they describe.
- **cad-core-088** (smaller model): board-core's surface grouped; the check's given types.
- Same names used for different types are renamed as each item touches them.

**Owner (2026-12-16 11:35), on the brief:** "seam now". Ruled: the brief becomes a top-level module of cad-vocab with a grouped surface (cad-core-084). Whether its nouns and judging later become a crate below the check is a row, entry first, taken up only on the owner's word once the seam is in and can be looked at.

## Rulings on cad-core-083 (2026-12-16): the review line becomes a ratchet

Accepted as built: a33a72b, receipt 5a62076, pushed under rule 19. `public-api/ceilings.txt` holds seven ceilings at today's counts (36, 32, 27, 19, 18, 17, 16) and `scripts/public-api-clusters.py` fails on a module past 12 with no line, a count above its ceiling, a count below it, and a line for a module no longer past the mark; its self-test runs from the step gate. AGENTS rule 14 says a ceiling may fall and may not rise without a ruling. The ratchet is green on the tree. No stop condition met.

**Deviations.** Accepted. The item commit failed silently on an untracked file and the receipt went up first; seen and put right by the session, the log showing the receipt before the item. The reasons on the ceiling lines name the plan's items, which is what they are for.

**Next:** cad-core-084, the brief's seam.

## Rulings on cad-core-084 (2026-12-16): the brief's seam; `Ty` out of the surface

Accepted as built: four slice commits and the receipt, pushed at 984a819 under rule 19. The brief is `crate::brief`, out from among the packs; `api::brief` is its one door in six groups of 6, 7, 4, 4, 5 and 1 names; the check's way in is the seven entries listed at the head of `brief.rs`, and the compiler holds that list, the brief's other crate-wide names being made private to it. `Ty` is out of the public surface, the three problem kinds carrying its printed name. cad-vocab's public functions 119; the `pack` ceiling gone; `check` at 15. Proved unchanged: the four briefs' reports, lists and 31 sheets; every problem text on 127 corpus files and on 242 mutated copies (2,855 texts of the three kinds touched); 1,300 tests; 0 facts differing. No stop condition met.

**One thing that should not have happened, owned up to by the session:** a helper of its own copied `briefs/proa.cad` back over itself while the owner's app was working in that file. The bytes were the same and the ruler has checked the file since: it names v0.30 and holds the owner's five rulings on what rests where. But a session wrote to an owner's file. AGENTS rule 20 gains a clause: an owner's file is compared from a copy and never written, even with its own bytes.

**Deviations.** Otherwise accepted: the budget and ceiling lines moved in the commit that changed each count, as the ratchet now requires; `Report::stack()`, a test's reader of `Ty` the audit missed, returns printed names.

**The renames.** `Delta` to `VsDelta` (the delta between two versions of a V&S; a domain's is `domain_delta`), `Standing` to `Stage`, `Realised` to `Realisation`: accepted.

**Open questions**

1. *`api::brief::brief`.* Renamed `api::brief::concept`; the local allow goes.
2. *The methods after the renames.* `Concept::stage()` and `Report::realisations()`, in cad-core-085.

**Next:** cad-core-085, the behaviour ruled and waiting.

## The proa's domain, first cut in the app (2026-12-16 12:13): what the engine said, and two findings

The design conversation wrote `domains/proa_v1.cad` (the proa as such) and renamed the 39 footer's modules to the domain's (`skins` to `main-hull`, `ama-assembly` to `ama`, `boards` to `lateral-plane`, and the two beam interfaces). Compared: 18 of the domain's 24 kinds here, 6 left out, 41 its own, 4 depart. Left out: the beam and its part, its two joints' sides, buoyancy to leeward, the stays. Its own: the fold's states and parts, the skeleton, the cassettes, the foils and sockets, the lee collar, the folded width. That reads as the owner described the model: the domain states the need and the design's choices show as its own.

**Finding 1, a fault.** The ama's fold requirements read as a **departure** on `ama.ama`, not as the design's own. A requirement is matched to the domain's by verb and path alone, so a design's further requirement of the same thing in another state (clear of the hull when folded) collides with the domain's (locked to the hull when sailing). It should be matched also by its condition and its state, as a limit is by its measure and state; a further one is the design's own. Into cad-core-085 if it has not started, else the item after.

**Finding 2, the case the owner named at 09:34.** The stays read "left out". The 39 footer has not chosen to have none; its V&S says their fittings are open. Silent and chosen-to-leave-out read the same. Already a row (undefined said for a choice); this is its first real instance.

**Finding 3, from the app (2026-12-16 12:25), a fault of cad-core-081:** `conduct`, called first in a conversation as its own text asks, does not list the project's domains. It looks for `domains/` under the root that the first absolute path of the session fixes, and failing that under the server's working directory, which the desktop app does not set to the repository. So the list is empty exactly when it is wanted, before any path has been given. Ruled: with no root yet fixed, `conduct` lists the domains of the repository the server was built from, which it already knows for "behind its source"; and it says which project it is listing. With finding 1 (a requirement in another state) this makes **cad-core-089**, after 085. Until then the app gives the `domain` tool the domain's absolute path.

The same message: the server read "behind its source" after a restart, cad-core-085 having committed engine changes since the last build. Rebuilt by the ruler at af3641a between two of 085's slices, the tree clean. It will read behind again as 085 commits its last slices; that is the line doing its job, and one rebuild follows when 085 is ruled.

## Rulings on cad-core-085 (2026-12-16): the behaviour ruled and waiting

Accepted as built: five slice commits and the receipt, pushed at 836a786 under rule 19. A side joined only in an alternative set aside reads "no other side", naming the alternative; the `domain` tool says when a later version is beside the one asked for and marks designs on an older one; `start` refuses a name a design already has; `--rests-on` asked of a domain names the designs whose own part the section is; the V&S delta counts a design's unsectioned statements as resting on its own part; `conduct` serves the paragraph THE V&S word for word; the three renames. cad-vocab's public functions 120. Gate green once: 1,308 tests; 0 facts differing; the four briefs read byte for byte as before after every slice, compared from copies, no owner's file written. No stop condition met.

**Deviation.** One existing test was edited: `a_brief_naming_no_domain_is_printed_as_before` read `briefs/proa.cad`, and went red on HEAD when the owner made that brief a design. The session took the file out of the test's list. Right as far as it went; the fault is older and the ruler's to name: **a test read a file under `briefs/`**, which the dispatch has said since cad-core-061 that no test does. cad-core-089 takes both of `briefs/`'s files out of every test.

**Open questions**

1. *The `--in-full` list of what is gone, when a design's own part is gone.* It includes the design's unsectioned statements. In 089.
2. *A test pinning the 39 footer as a design of the proa.* No: `briefs/` and `domains/` are the owner's and no test reads them.
3. *The scan for a domain's designs, written twice.* One implementation. In 089.

## The 20 footer started in the app (2026-12-16; `receipts/inbox/proa-20-step4.md`, kept as a record)

`briefs/proa-20.cad`, made with the `domain` tool's start text and the owner's rulings, on the build the owner allowed for this step. As the engine reads it: 97 statements, all resting on the V&S; its own part 11 and 27; 21 of the proa's 24 kinds here, 3 left out (the single beam and its two joints), 43 its own, 4 depart; conceptual, the two foil layouts being alternatives that do not carry the same connections. Its `?` list is nineteen figures, each said with what it waits on, the main hull's height first ("every placement waits on this"); the rest of the design checks.

**Where its 97 statements came from: 25 from the domain's start text (11 as given, 14 completed), 65 from the 39 footer (58 as they were, 7 moved under the foil layout), 7 new.** Two thirds of the second boat was carried over from the first by hand, because what the two share beyond being proas (the fold, the sockets, the cassettes, the spine, the lee collar) is in no domain. That is the measured case for the row "a design joined to a thing of another domain": the fold and the foils as kinds of their own.

**Five places section 11 disagrees with the domain or with 27, for the owner:** the foil sockets in pairs (27.10, ruled) or three (11.3); the domain's raft requirement names a drogue and its hard points, which are the 39 footer's storm provisions and should not be in the domain's wording; the 20 footer's limits as figures, taken from 11.2a against 11.5 holding them open; the mast step on the root of the pod beam (11.4a) against the main hull (the domain); whether it has stays apart from its hull-end shrouds.

**Owner (2026-12-16 12:39):** to commit the 20 footer: yes (done by the ruler, the file untouched). And, correcting the ruler: "the fold is not a kind of its own - it's a variation of a beam."

Taken from it: the ruler's reading that the fold (and by the same reasoning the foils) wants a domain of its own, joined at an interface, is withdrawn for the fold. **A capability has variations.** The proa needs a beam; a fixed beam and a folding beam are variations of it, and a design takes one. The ruler's reading of what that asks of the engine, put to the owner and not built: a variation is an alternative under its capability, which the brief already has (`:kind alternative`, `choose`); if the domain may hold a capability's known variations, each with its own parts, interfaces and states, a design made from the domain chooses one and gets its breakdown, and the 65 of 97 statements the 20 footer carried over by hand come from the domain. Whether a domain's alternatives work so today (in the start text, in the comparison, in what "left out" then means) is not known: entry first. The launching trailer stays what it was, a thing of another kind joined to a design.

## Owner (2026-12-16 12:45): variations under a capability; and positions that move by design

"Yes - we both don't know domain alternatives work today - so for a new design the HIL either picks an existing domain / board (proa), or it's a blank sheet of domain paper. When a design chooses one variation, then that's the current design decision: the comparison doesn't then do anything, it's not being asked, a decision has been made. Any variation has to sit under a main capability: beam.folding then has 2 states, folded, deployed. But this is a good point: the interfaces are fixed, but the relative position of the assemblies moves, by design. This is a bit of a gap: most designs have dynamic positions, e.g. gear boxes. Need to consider this aspect."

Ruled, in his words: (1) a variation is an alternative under its capability, held in the domain, and a design chooses one; (2) a new design starts from a domain or from a blank sheet; (3) once a design has chosen a variation the comparison says nothing of the others: they are not "left out", a decision has been made; (4) a variation sits under a main capability and may have states of its own (`beam.folding`: folded, deployed).

**Row T9.5 — a capability's variations in a domain. Entry first: cad-core-090.**

**Positions that move by design: noted as the owner's, to be considered, not yet a row with a form.** Where the engine stands, so the gap can be seen: a brief has states, and in each state a connection may be placed differently, turned, released, or allowed a turn or a slide about an axis; requirements are judged state by state; "free to move" is said where a movement is allowed in one state only. So a design with a few named positions is covered (the proa sailing, folding, folded). What is not: states belong to the whole product, not to the capability or variation whose they are, so two things that move independently multiply (a gearbox: which gear, and the clutch in or out); a movement has no range and nothing is checked along it, only at the states; movements are not coupled (a ratio between two shafts); and a movement that is not a turn or a slide about x, y or z cannot be placed (finding 4 of the proa's run). The lathe, with its gearbox and sliding dogs, is the design that will ask for it; the drawn level already has a travel along a mate's freedom.

## Rulings on cad-core-089 (2026-12-16): three faults found in use

Accepted as built: 66076c9, b47afb5, 22d3de5, 5dc7576 and the receipt, pushed under rule 19. A requirement is matched to its domain's by verb, path, condition and state, a further one being the design's own; `conduct` called before any path lists the domains of the repository the server was built from and names it; no test reads `briefs/` or `domains/`, and a test now fails if one names a file there; the scan for a domain's designs is one function; the `--in-full` list of what is gone takes in a design's unsectioned statements. cad-vocab's public functions 121. Gate green once: 1,314 tests; 0 facts differing; the two frozen briefs byte for byte as before. No stop condition met. On the two proa designs, read from copies: the `ama.ama` departure is gone, the ama's two requirements read as the design's own, departures 4 to 3; nothing else changed.

**Deviations.** Accepted: the tests whose expectations the ruling changes; a `test-fixtures` feature on cad-mcp so a test can name a scratch repository as the one built from.

**Open questions**

1. *A limit is matched by its measure alone, its state compared after.* The ruler was wrong to say limits were already matched by measure and state. They should be: a design's further limit on the same measure in another state is its own. With the variations' build.
2. *The server built outside a repository.* `conduct` says in every case which project's domains it lists, and where it can find no project it says so and lists none.

**Owner (2026-12-16 12:59):** "yes - agree - variation is where we specify position / orientation change options." Ruled: the positions a thing can take and the turns it can make are said of the variation that has them (the folding beam: folded, deployed), not of the whole product. Carried into cad-core-090's intent; and it is where the wider matter of positions that move by design starts from: movement belongs to the capability whose variation it is.

## Rulings on cad-core-090 (2026-12-16): a capability's variations in a domain, entry (T9.5)

An entry item: nothing built, the receipt alone; accepted. (The tree also held the owner's app's uncommitted edits to the two proa designs; the session read HEAD copies and touched neither.)

**What it measured.** A domain can already hold a capability's variations as alternatives, and the start text already gives them all. But: the comparison cannot see a choice (choosing reads as not choosing; deleting what was not chosen reads "left out", piece by piece, against the owner's ruling); a domain with five two-way capabilities is refused outright (32 combinations, the cap 16); and **a design that chose the fixed beam is still judged in the folding beam's `folded` state**, its folded-width limit reading "not met", because a state is the whole product's. Against the real case: 44 of the 20 footer's 65 carried-over statements would have come from a domain holding the folding beam, the cassettes, the lee collar and the spine-first structure as variations; 61 with the foils.

**The form, accepted by the ruler and put to the owner for his word before any build.** No new word. A variation is an alternative of the capability's assembly (`proa.beam.beam.folding`: the capability, the thing, the variation), and a state may sit under it (`proa.beam.beam.folding.folded`): the one widening. A design takes one with `choose`. Positions add and do not multiply: each is judged by itself with the rest of the product as it always stands, so two capabilities with positions give their sum, and no pairing is named. A statement held only in a position of a variation the design did not take is not judged and says so in one line. The comparison is with the variation taken, and nothing is said of the others.

**Open questions**

1. *The path.* `beam.beam.folding`, the receipt's form 1: the owner's `beam.folding` read as the capability and its variation, with the thing's own name between. Alternatives directly under a module would reverse the module's ruled shape (2026-12-03) for nothing gained.
2. *Two positions or three.* The owner's.
3. *A product state that takes positions of several variations* (`:takes`). Held until a design asks: the lathe, where "positions that move by design" is taken up.
4. *A domain's variations judged each alone.* Yes: it follows from positions adding, and it lifts the cap for a domain only.
5. *Structure as a variation.* The owner's, with the ruler's recommendation: a variation of the main hull's capability, the hull's interfaces being public on its assembly and carried by the variation's part (`:carried-by`), which is the ruling of 2026-12-03 doing what it was made for.
6. *Aground, and the foils.* Aground stays each design's own product state (owner, 08:58: taking the ground is each design's). Whether the foils are a capability of the proa's domain, with variations, is the owner's.

**Starting a design:** every variation, none chosen, as built: the choice is a named open question and the designer sees every known way.

**The build, on the owner's word, as two items:** cad-core-091 (a limit matched by measure and state; `conduct` naming its project; a state under a variation; positions as arrangements: the receipt's S1 to S4) and cad-core-092 (the comparison by variation; a domain's variations each alone; the glosses and appendices: S5 to S7).

**Owner (2026-12-16 13:30), to the variations' form: "yes".** The form stands as put; cad-core-091 is issued. Taken as his word on the form only: the three matters put with it (two positions or three for the folding beam; the spine-first structure as a variation of the main hull; the foils as a capability of the proa's domain) are about what the proa's domain says, not about the engine, are not answered, and do not hold up the build.

## The proa's V&S v0.31 and both designs re-pointed (the design conversation, committed by it as 1f126a4, 2026-12-16)

The owner, 13:31: "the skeleton was basically an intention - there was no concrete design (manufacture) - I have now started to remediate that." v0.31 holds the tidy-ups ruled earlier (the folded width to the fold's section; 11.3 restated from the engine's own list for the 20 footer, the old text kept beside it; each open question marked as the proa's, the 39 footer's, the 20 footer's or both) and the owner's new rulings on the structure, 12:59 to 13:44: all the loads are in the skeleton, the skins' torsion a bonus; the main hull built male over the skeleton, its ring frames the formers; the ama a monocoque; the skeleton's interfaces named (stay points, dagger cassettes, a sleeping pod each end on both boats, six foil sockets in pairs, the windward pod and beam, four camlock-style sockets, the mast step on the pod beam's root for now, ring frames about 3 ft apart for now). **The ruler's check, v0.30 against v0.31:** 71 lines no longer as they were (the open questions, now marked; the keel band), 89 new; no figure lost; one added, the owner's. As the engine reads the designs on it: the 39 footer 96 statements, all resting on the V&S, 18 of the domain's 24 kinds here, 49 its own, 5 depart; the 20 footer 101 statements, all resting, 19 of 24, 51 its own, 5 depart. What moved since the morning: the beam's root and the mast step now land on the skeleton's spine, not on the main hull, so two of the domain's interfaces read left out and their joints depart. That is the case cad-core-090's question 5 names: where another capability's joint lands depends on the structure chosen.

The sixteen empty lock files the app's shell had renamed aside in `.git` (it cannot delete) are removed by the ruler, at the owner's word; `git fsck` is clean.

## Rulings on cad-core-091 (2026-12-16): a capability's variations, states and positions (1 of 2)

Accepted as built: five slice commits and the receipt 8e7999b; not pushed by the session, the owner's commit having landed on `main` under it (rule 19, rightly read). A limit is matched by measure and state; `conduct` names the project whose domains it lists or says it finds none; a state may sit under a variation, found by its last name, a shared last name refused with both named; positions are arrangements, one for each position of each variation taken, not crossed; a statement held only in a position of a variation not taken is not judged and says so. Gate green once; the frozen briefs byte for byte as before. No stop condition met.

**Deviations.** All accepted, among them: `conduct` no longer falls back to the working directory's project unnamed; a state that would make an earlier `:when` ambiguous is refused where it is declared.

**Open questions**

1. *A product state and a position with one last name.* The product's state keeps the bare name; the position is named by its path.
2. *"Not judged" and the variation's own lines.* A statement wholly inside a variation not taken is left unsaid; the line is for statements outside it that hold only in its position (the lee collar released when folded).
3. *`locked-to` and a movement held in every state.* As it is; noted for when positions that move by design is taken up.

1 and 2 go into cad-core-092.

## The owner on the skeleton and the main hull (2026-12-16 13:59)

"spine first is how the main hull (a generic proa domain assembly) is designed to be manufactured."

**Read as:** the main hull is the domain's assembly, and the domain says nothing of how it is made. Spine first is a design's way of making it. So the skeleton is not a capability beside the main hull: its spine, frames, pods and tubes are the main hull's own parts, with the skins. The joints other capabilities make (the beam's root, the mast step, the stays, the cassettes, the foil sockets) are the main hull's interfaces, as the domain has them; which part inside carries each is the design's. Both designs today hold `proa.skeleton` as a module beside `proa.main-hull`, with those interfaces on the spine, which is why two of the domain's interfaces read left out and their joints depart.

**What follows.** (i) The two designs are restated by the design conversation: the skeleton's parts under the main hull, the interfaces on the main hull. No domain change is needed for this. (ii) Carried to the build: whether a design can say which inner part carries an interface of its assembly (the load path, "all the loads are in the skeleton"), in the lexicon as it stands or by a word to be ruled. Not added to cad-core-092.

## The owner on the foils (2026-12-16 14:16 to 14:22)

Worked through with the ruler, the owner deciding: "t - make it so."

**Ruled.** One foil for each socket, an inverted T, wholly under water, on the sprung stanchion of the proa's V&S 27.10. The elastomer sets the foil's tilt by itself ("the elastomeric sprung stanchion auto adjusts the foil tilt"). Each stanchion is turned 180 degrees at the shunt ("we still need 180 deg stanchion rotation on shunt"), so the lifting part always meets the water nose first and may be asymmetric front to back, and cambered. The stanchion's own section is the same on both faces. Section, chord, span and area are not yet given.

**Set aside, with the reason.** A continuous C held in two sockets: it cannot turn, so it would need a section the same at both edges and its tilt set by hand at each shunt, at a cost in drag and in reserve before the stall. A split C on turning stanchions: its tips point in on one tack and out on the other, and each half bends and twists its stanchion; its self-adjustment comes from crossing the surface, which a foil under the hull does not do while the hull is in the water, and the spring already does that work. The C is the one to return to if the hull is ever meant to fly.

**What follows.** The design conversation restates the foils in both designs and writes the V&S's next version on the owner's word. The stanchion's turn at the shunt is a position that changes by design (two positions, one for each bow): a case for the row "positions that move by design".

## Rulings on cad-core-092 (2026-12-16): a capability's variations, the comparison (2 of 2)

Accepted as built: four slice commits and the receipt 4233c0f; not pushed by the session, the ruler's commit lying under its slices (rule 19). A design is compared with the domain's variations it takes and nothing is said of the others ("chose", "not chosen", its own variation, and one guidance line for a design that is silent); a domain's variations are each design's to choose, judged each alone and not crossed, so a domain is not capped; the start text gives every variation, none chosen; `nouns` shows variations and their positions. Gate green once, 1,339 tests, no fact differing; the frozen briefs and both proa designs read as before. No stop condition met. **T9.5 is built.**

**Deviations.** All accepted. 4 (what belongs to a variation is wider than the entry's words) and 5 (a nested variation is taken with those it lies in) are the right readings.

**Open questions**

1. *A domain's stage line.* Yes: a domain's says its variations are each design's to choose. A wording item, with the next engine change.
2. *A requirement through another capability, in a domain.* The other capabilities stand as each design's to choose, unjudged; "not yet testable" there would read as a fault the domain does not have. Held until the proa's domain with variations shows the case; then built with 1.

**Next.** The proa's domain rewritten with variations (`domains/proa_v2.cad`, with the delta against v1), by the design conversation with the owner: the beam's variations first, since three of each design's four departures are the one beam of v1 against the two beams the designs hold.

## The owner on the foils, restated (2026-12-16 14:26 to 14:31): replaces the inverted T of 14:22

The owner: "I am thinking t foil connected between the 2 stanchions - where the t wing tips are in a rotating housing / bearing / flat socket - such that they can flip 180"; then "yes - also the stanchions are wing shaped fore and aft - less drag - and I am thinking pulley at the wing tip with cable around - running up the stanchion - to provide the force to alter the wing pitch and the 180 flip - this leads the possibility of stress gauge related feedback up the (dyneema) cables and dynamic control ... a passive self adjusting one simply doesn't give me the performance - and as long as I can retract them or leave them in neutral when I can't monitor them - then I think that's the compromise."

**Ruled.** At each station one wing across the boat between a pair of stanchions, wholly under water. The stanchions are fixed in their sockets and do not turn; their section is the same at both edges, a wing shape fore and aft. The wing turns in a bearing at each tip, about the athwartships axis: a small turn sets its pitch, and a turn of about half a circle at the shunt points its nose at the new bow. Because that flip puts the top underneath, the wing's section is the same top and bottom, nose first, without camber; lift comes from its pitch. A pulley at the wing's tip and a cable (Dyneema) up the stanchion drive both the pitch and the flip. The pitch is controlled, not left to a spring: the load read from the cables, and the pitch set from it. When the foils cannot be watched they are retracted or left in neutral. Sizes, sections and the control are not yet given.

**Set aside, with the reason.** The inverted T on a turning sprung stanchion (14:22): six turning spindles, and a passive spring "simply doesn't give me the performance". The sprung stanchion of the proa's V&S 27.10 as the thing that sets the tilt: the same reason. Whether an elastomer stays in the cable's run to take shocks is not said.

**What follows.** The sockets no longer allow a turn; the joint that moves is the wing in its tip bearings, about the width, with positions that change by design (one for each bow, and neutral). The design conversation restates the foils from this, not from the T.

## The owner on the foils' drive and control (2026-12-16 14:31 to 14:34)

Asked: "Bowden cable?", then "pull pull and also dynamic strain gauges - to give lift feedback?", then "ok yes" to the ruler's proposal.

**Ruled.** The drive is a closed pull-pull loop of Dyneema, round the pulley at the wing's tip and straight up inside the stanchion to a drum at its head; the drive and its sensing sit at the stanchion's head. Lift is read from the stanchions, each of a pair separately; the wing's pitch is read at the wing. The control holds a target lift by turning the wing, and lets go to neutral on any fault: with the pivot near the nose a slack loop lets the wing trail at no lift. How the gauges are fitted (bonded bridges, fibres in the laminate, or a load pin at each socket), the target and its limit are not yet given.

**Set aside, with the reason.** A Bowden cable for the measured run: friction in the sheath makes the tension at the top differ from the tension at the wing, and small corrections lag; kept as a possibility only for a hand override led to the helm. Lift read from the cables: the cable feels the wing's twisting moment, not its lift.

## The owner on where a variation sits (2026-12-16 14:52 to 15:02, with the design conversation): reverses cad-core-090's question 1

As the design conversation reports his words: "so beam.folding or beam.fixed - i see it as a taxonomy" (15:00); and at 15:02, change the engine first, so that a capability's variations sit directly under its module. For the proa's domain, to be written once that is built: one beam, two variations, fixed or folding (14:52); the folding variation's parts are a pod beam and an ama beam (14:53); folding has two positions, folded and deployed, each design keeping its own state for the beam in transit (14:54).

**What this reverses.** cad-core-090's question 1 was ruled as a variation being an alternative of the capability's assembly (`proa.beam.beam.folding`), and 091 and 092 built that. The owner's reading is the taxonomy: capability, then variation (`proa.beam.folding`). The ruler's ruling was by the engine's existing shape, not by the owner's nouns; the owner's stands.

**What the engine refuses today** (build c72ed58, the design conversation's trial): "an alternative is an assembly's: `kit.beam` is a module"; and "`connect` joins an assembly or a part, and `kit.beam` is a module: a module has no connections of its own, its public side is what crosses it".

**The questions this opens, for an entry (cad-core-093, design only).** (1) An alternative directly under a module, with its positions, parts and limits. (2) Where the capability's joints live when its parts differ by variation: the roots are the capability's, common to every variation, each carried by a part of the variation taken. This is the same need as the row carried at 13:59 (which inner part of the main hull carries its interface): one answer should serve both. (3) What becomes of an alternative under an assembly, which the frozen briefs and today's designs use. (4) The glosses.

**Row T9.5 reopened** for this; the proa's `domains/proa_v2.cad` waits on it.

## Rulings on cad-core-093 (2026-12-16): entry, a capability's variations under its module

Accepted as the design (receipt b3a6061, no code). No stop condition met: no new word, both frozen briefs read as today, since every change admits a form the engine refuses now. The form: an alternative and an interface may sit under a module; a module may be a connection's end, crossing it only; the capability's joint is written once on the capability, and `:carried-by` (today's slot) says which part carries it, through the variation taken where there are variations, directly where there are none. One form serves the beam's roots and the main hull's interface carried by the spine (13:59). The carrier's name is never compared: public connection, private parts. An alternative under an assembly stays beside the new form; 091 and 092's fixtures stay as the proof of it.

**Open questions**

1. *A click carried at both ends.* Ruled with the item. It widens cad-core-054-R1 for a click only; a plain connection stays carried at one end.
2. *The main hull in the proa's next domain.* An assembly, in the owner's words ("a generic proa domain assembly"). For the design conversation when it writes `proa_v2`. Carried as a row: whether a design that makes an assembly of what its domain states as a part departs at all, the domain stating the need and the design the implementation.
3. *A capability's joint that no part carries, where there are no variations.* An open question, not placed, not refused: undefined is a first-class state.
4. *The two questions held from cad-core-092.* Ruled as proposed: a domain's summary line says its variations are each design's to choose (S4); in a domain, a requirement whose way runs through a capability with no variation taken reads "each design's", not "not yet testable" (S3).

**Next.** cad-core-094 builds slices S1 to S5 as the receipt has them, with its six stop conditions.

## Rulings on cad-core-094 (2026-12-16): halted at S1, rightly

The session stopped on its fourth stop condition: S1 changes seven existing assertions, and cad-core-093's receipt listed five (the ruler's prompt said six, by miscount). The two unlisted are `brief_interfaces.rs` lines 135 and 147: cases that stay refused, whose refusal's wording changes from "a part's or an assembly's" to "a part's, an assembly's or a capability's". Nothing built was committed. Measured before stopping: with S1 in, 592 tests pass and the two frozen briefs, both proa designs, the lathe's brief and the proa's domain read byte for byte as a build of HEAD.

1. *Lines 135 and 147.* They take the new wording: the old would be untrue once a capability can hold an interface. Seven assertions change, those seven and no others.
2. *The count.* Seven, as named in the halt receipt.

Added to the build: a click from a capability's interface to one inside that capability is refused, as a plain connection is (the gap the receipt's notes name). cad-core-095 resumes from S1.

## Rulings on cad-core-095 (2026-12-16): a capability's variations under its module; a joint carried by a part

Accepted as built: five slice commits and the receipt 2789d1f; not pushed by the session, the ruler's commits lying under its own (rule 19). An alternative and an interface may sit under a module; a module may be a connection's end, crossing it only; a capability's joint is written once and carried by a part, through the variation taken or directly; a click may be carried at both ends; a capability's joint no part carries is an open question; in a domain a requirement through a capability with no variation taken reads "each design's"; a domain's summary line says its variations are each design's to choose. Gate green once, 1,362 tests, no fact differing; the two frozen briefs, both proa designs, the lathe's brief and the proa's domain byte for byte as before; the seven ruled assertions and no others changed; no new word. The five designs and the renamed-part design read as cad-core-093 predicted. No stop condition met. **Row T9.5 closed again**, in the owner's form.

**Deviations.** All accepted. 4: the public verdict `Required::EachDesigns` is the ruled line's own; the function budget is unchanged at 121.

**Open questions.** None. Carried from its notes as rows: a carried side is still asked for its own `:on` where its carrier gives one (cad-core-071's behaviour; the proa's beam will show it); a requirement of another kind (`:clear-of`, `:bears-on`) through a capability with no variation taken in a domain reads "not placed".

**Next.** The design conversation writes `domains/proa_v2.cad` in the new form: the beam a capability with `fixed` and `folding`; the main hull an assembly.

## The owner on pushing (2026-12-16 16:28)

"after review of the receipt - if the code report comes back clean - then you should push as a matter of course." So: when the ruler accepts a build session's receipt clean (gate green, no stop condition met, rulings committed), the ruler pushes `main` without waiting for the word. Never a force, a tag or another branch. A halted item waits until settled. The design conversation's commits on `main` go with such a push.

## The proa's domain v2 and both designs on it (the design conversation, 34f372d, 2026-12-16)

`domains/proa_v2.cad`: the beam a capability with `fixed` and `folding`, folding's parts a pod beam and an ama beam, positions folded and deployed; the main hull an assembly. Both designs take `folding`. As the engine reads them: the 39 footer 27 of the domain's 29 kinds here, 2 left out, 2 depart (before: 19 of 24, 4 depart); the 20 footer 28 of 29, 1 left out, 2 depart (before: 20 of 24, 4). The beam's root, the ama's root and the ama-side shrouds no longer depart. What departs: the mast step on the pod beam's root (the owner's "for now", a true departure), and the fold, which the domain states rigid in every state and the designs hold by a linkage only in transit and when folded, the sockets holding it when deployed.

**Findings from use, for the build** (note `receipts/inbox/proa-domain-v2.md`):

1. *A part inside another has no landing.* The spine cannot be placed in the skin, so what it carries (the beam, and through it the ama and the mast) is not placed in either design. With the ama out of the picture the 39 footer's folded-width limit reads "met so far 2440 mm", where before it showed the ama's root not closing: true by the letter, misleading to read.
2. *A domain cannot be compared with another version of itself* asked alone; asked through a design the direction reads reversed.
3. *A wording:* an interface of a capability is told "its part `proa-20.beam` is not", naming the module as a part.
4. *Known:* a carried side is still asked for its own `:on`.

1 is the row "a part inside a part" met for real; it goes to an entry. 2 to 4 are small and go to a build item with it.

## Rulings on cad-core-096 (2026-12-16): findings from the proa's domain v2

Accepted: A1 (200a399) and A2 (30a6eca) built, gate green once, no fact differing; both frozen briefs, the 39 footer, the lathe's design and the proa's domain byte for byte as before, the 20 footer changed only in A2's line. A3 stopped on its own clause and built nothing, rightly; the session's reading that the stop held A3 alone is accepted, and Part B (design only) stands.

**Open questions**

1. *A3, "met so far" naming what the measure lacks.* Withdrawn. The frozen lathe brief holds the case in every arrangement, and "met so far" already says the verdict is not final. The cure for the proa's case is Part B: once the spine is placed the ama is in the measure and the limit is judged truly.
2. *A1, the direction.* The later version by its file name is "is", the earlier "was", whichever is asked against which: a delta always reads forward in time. The ruler's wording in the prompt gave the upgrade case backwards. Rebuilt with the next item.
3. *B1, `:inside`.* The ruler's recommendation is yes, as designed; a new word in the lexicon is the owner's to pass. Held for his word.
4. *B4, ring frames overlapping the spine.* Reported once for each pair, by name, with no line for each state.
5. *The envelope's "not yet in" list counting parts not fitted in that state.* A defect; carried as a row.

Finding 4 (a carried side asked for its own `:on`): not asked where every carrier taken gives one; where both are said and differ the carrier's governs and the match line names both. In S4 as proposed.

Pushed by the ruler on this acceptance, with the design conversation's 34f372d (the owner's ruling of 16:28).

**The owner, 16:56, on question 3: "yes".** `:inside` is passed as cad-core-096's B1 has it: a flag on a connection's landing, the part it comes from lying inside the box of the part it goes to. cad-core-097 builds it.

## The owner on the domain's fold (2026-12-16 16:34), and the finding it met

"1 change the domain 2 folding is a version of a beam - and it has 2 positions deployed and folded." The proa's V&S v0.34 (a3a5f12) says so in 23.3; both designs name it (aafeb53).

**The finding** (the design conversation, on build 0c1002c; note `receipts/inbox/proa-domain-v2.md`). The domain cannot say "joined; how it holds in each position is each design's". A connection that states no movement reads "rigid in every state", `:considered` does not change that and means undecided, not each design's; so a design's linkage departs from a domain that never said how the joint holds. `domains/proa_v3.cad` stays a draft, uncommitted, until the engine can say it. This is the row "undefined said for a choice that is not a figure", met for real.

**The ruler's proposed form, for the owner's word.** `?` already stands for a figure not given, and in a domain reads "each design gives it". The same mark for how a joint moves: `:allows ?` on a connection or its position line. In a domain it reads "how it moves is each design's" and the comparison does not weigh the design's movement against it; in a design it is an open question. A connection that says nothing stays rigid, so no brief written today reads differently. No new word.

## Rulings on cad-core-097 (2026-12-16): a part placed inside another, `:inside`

Accepted as built: slices S0 to S5 and the receipt bb4d377; not pushed by the session, the owner's and the ruler's commits lying under and between its own (rule 19). `:inside` on a connection's landing places the part it comes from within the box of the part it goes to, flush on the face named; it is checked to lie inside (an `outside` line, a report, never a refusal) and clear of the other inner parts; an interface carried by an inner part is exempt from the outer; several off inside are counted and placed; inner parts joined directly and overlapping are named once for each pair; an inside box is drawn dashed on the sheets. A delta reads forward in time. A carried side is not asked for its own `:on` where every carrier gives one. Gate green once, 1,390 tests, no fact differing; both frozen briefs, both proa designs and their sheets, the lathe's brief and `proa_v1` byte for byte as before; `proa_v2` changed only in Finding 4's lines. No stop condition met. Function budget unchanged at 121.

**Deviations.** All accepted; 2 (`:inside` without `:on` refused) is right: with no face there is no landing to read.

**Open questions**

1. *A part's own interface on an inner part,* and 2. *a connection's own `:envelope` on an inside landing:* each should be exempt from the outer as a carried side is, by the same reasoning. No design writes either; held as rows until one does.
3. *The 39 footer's hull `beam-root` without an `:envelope`.* The design's to say; passed to the design conversation.

**What it does for the proa** (the session's copies): with the spine landed inside the skin and the beam root's place on it given, the 39 footer places the spine and pod beam in every arrangement, the ama beam and ama in 8 of 9, the ama board in 5 of 9; with the root's run across the hull given as its envelope the folded width reads 3960 mm, at its limit. The 20 footer gains nothing until its spine has a size.

Pushed by the ruler on this acceptance, with the proa's V&S v0.34 (a3a5f12) and the briefs naming it (aafeb53).

## The owner on how a joint moves (2026-12-16 18:38 to 18:59): the governing statement for T9.6

Asked what `:allows` was meant to say, the owner worked it through; his words in order: "allows is more general - allows red paint - allows holes to be drilled - lets think this through better"; "think FORTH vocab - the lexicon - is totally key to being able to read a spec"; "we need to be more descriptive [than] turns and slides - think machine tool - 5 axis 6 axis 3 axis … the movement of the beam - 1 axis - limit 90 degrees between stops - it has to be very much clearer as to the movement limits"; "the huron milling head - as a complex example"; "anything that is unconstrained is not attached to interface both sides - it follows that anything whose interface is connected to another assembly part will have a defined movement - a hinge - or a piece of rope … I think the geometry of the interface determines the movement … this has to have an audit trail … cause and effect"; "linkages can be undefined - or undecided - x options - designer specifies intent … we need to lead with intent - the intent of the 360 azimuth drive is 360 rotation of the ducted prop around the drive shaft - I haven't specified the interface which allows the rotation"; "degrees of freedom - then limits by axis - that allows all cases I think - for intent"; "a rope secured at both ends allows almost infinite (unconstrained) degrees of freedom - its the other side of a rod - clamped both sides of the interface - zero degrees of freedom"; "lets record this - its very important description of structural intent for joints or connections - I think we need to test it - say proa mast halyards as one eg".

**Recorded in the cad V&S**, Vision, "How a joint moves: intent first, then the interface that permits it": intent (freedoms, limits, positions), means (the interface, which may be undefined), verdict (the movement in a state is what the engaged interfaces leave free, derived, with its cause).

**What it supersedes.** The ruler's `:allows ?` (17:09), then `:free`, then `:turns` and `:slides`: each renamed an assertion; none gave limits or a cause. `:allows` is to go, by a design the owner reads before any code. cad-core-098 as drafted at 17:09 is withdrawn.

**Row T9.6, opened: a joint's movement, intent then means.** Entry cad-core-098, design only. Fixtures: the proa's folding beam; the azimuth drive (intent with no means); the Huron head (two rotary joints in series, one face inclined); the proa's mast halyards (the owner's test). Standing for every new word from here: the receipt shows real lines read aloud as sentences. `domains/proa_v3.cad` stays the design conversation's draft until this is built.

**The owner, 19:02:** "universal joints - sliding dog clutch on a gear shaft … any design with any movement parts needs to specify this intent." Two fixtures added to cad-core-098: F5, a universal joint between two shafts (two freedoms left, the turn carried through); F6, a dog clutch sliding on a gear shaft (one slide between positions, turning with the shaft; the gear free on the shaft in neutral, locked to it when the dogs engage: the interface engaged in a state deciding the movement, as the proa's sockets do).

**The owner, 19:08:** "joint motion intent is one of the most critical aspects of any non static design - and tolerance needs to be added (later)." Carried as a row under T9.6: tolerance, the fit and play of a joint, after the intent, means and verdict are built. Not in cad-core-098.

## Rulings on cad-core-098 (2026-12-16): entry, how a joint moves

The design is accepted in substance (receipt committed by the session, no code): the three layers hold, all six fixtures are stated, the table of causes and the derivation with its cause on every line stand, and the nine slices are the plan's basis. Its surface is not passed. It proposed two verbs, `moves` and `axis`.

**The owner on the words (20:06 to 20:08):** "axis follows a path - its a path follows an axis"; "function noun - this is the way"; "s-expressions .... i think like that function argument". An axis is a line a movement goes about or along; it is not the movement, and a linkage's movement has none. And a line of the lexicon is a function applied to its arguments: a noun does not stand in the function's place.

**Read as** (the ruler's reading, put to the owner at 20:07 and answered by the last line above): one freedom of a joint is a noun, with a path, declared like any other; the functions over it are those the lexicon has. `connect` joins two parts as a named joint and says how many freedoms it leaves; `define … :kind freedom` declares one and how it goes; `limit` bounds it ("degrees of freedom - then limits by axis"); `require` says it is held, or where it is set, in a state, and returns the verdict. No `moves`, no `axis`. A connection that says nothing leaves no freedom, as today.

**Still the owner's, not yet answered:** the table of causes and its seven kinds; a seated taper read as fixed; a bolted joint read as rigid; whether a moving part with no stated intent keeps a design from standing fixed; the two frozen briefs' eleven lines.

**Ruled by the ruler:** a plain connection with no interfaces reads "no means said" for movement; `:about` on an interface is said in the part's own length, width and height; the board's reading of dogs and gears and the verdict's stand side by side.

cad-core-099 restates the form, design only.

**The owner, 20:11, on the four held questions:** "1 - yes - provisionally - lets start with that 2 agree 3 agree 4 agree."

1. The table of causes and its seven kinds (hinge, slideway, spline, clamp, rope end on an eye, rope over a sheave, cleat) are passed provisionally, as the place to start; they are expected to be tuned in use.
2. A taper driven home reads as fixed, held one way along its axis; something meant to turn on a cone is a bearing and is said as one. A bolted joint, bolts made up with a face on a face, reads as rigid.
3. A freedom found that no stated intent covers keeps the design from standing fixed, and is listed as an open question.
4. The two frozen briefs: the build reads the old word until its last slice; the owner sees their before and after and decides then.

## Rulings on cad-core-099 (2026-12-16): entry, how a joint moves, function then noun

Accepted as the design (receipt 4ea8dd2, no code). Nothing of cad-core-098 needed a new verb; no stop. The form: `connect … :freedoms <0..6|?>` on the connection that is the joint; `define <joint>.<name> :kind freedom`, going `:about` a direction (a turn), `:along` one (a slide) or `:along path`, with `:tilted … :toward`, `:all-round`, `:in-steps`; `limit` on a freedom and on the joint's two measures; `require` on a freedom, in a state.

**The owner, 20:23, on its five questions:** "1 agree 2 - yes 3 agree 4 agree 5 yep - lets start there."

1. The form is passed provisionally, with 2 and 3 as changed below.
2. Set and held are one line: `require <freedom> :held :at <figure> :when <state>`; `:held` alone where no figure is given; `:at` alone where it is set and not held.
3. A freedom the joint takes and passes on has its own word, not `:held`: `require <freedom> :carried`. `:held` means held in place. The word is the ruler's, provisional; the build's receipt shows its lines read aloud for the owner.
4. The check for a freedom no stated intent covers runs only in a brief that states a joint, until the owner has seen the before and after.
5. The joint's two measures are `distance` and `angle`, to start.

**The ruler's case against, put to the owner and left open:** intent and means are both `connect`, told apart only by `:freedoms`; `:along path` is a keyword in a direction's place; position lines still say the world's x where freedoms say the part's length. Not answered: whether intent should have a word of its own. The build keeps `connect … :freedoms`.

**On the table and the board.** The owner's rulings of 20:11 (a taper driven home fixed; a bolted joint rigid) differ from cad-board's `Mating::joint` on those two pairings. The board is not changed in this row: the brief's table reads the two as ruled, the test names them as the two differences, and aligning the board is carried.

**The build is two items.** cad-core-100: 098's slices S0 to S4 in 099's form (the fixtures red, the form read, the table, the passed kinds, the derivation with its causes). cad-core-101: S5 to S8 (limits and notes, the boxes from the intent, the old words, the frozen briefs for the owner's before and after, the uncovered freedom).

## The owner on how a movement is said (2026-12-16 20:35 to 20:39): for cad-core-101

"intent to dsl - needs to be a smooth transition - hence my focus on the syntax"; "the FORTH test: function params / stack machine execution, terse syntax - clear semantics - and if you cant read it and understand - something is wrong"; "'path' - too woolly - axis degrees of freedom - a map basically"; "direction and distance sort of idea"; "in 3d".

**Read as.** A movement is a direction and a distance, in three dimensions, as on a map. The direction is said in the length, width and height of the part moved against; the distance is a length for a slide, an angle for a turn. A freedom states its own: `define <joint>.<name> :kind freedom :along height 5800 mm`; `… :about length 90 deg`; `… :about height :all-round`. A movement with no single axis is several such legs on the one freedom (a turn about one direction and distances along others): where the part ends from where it starts. Any direction in three dimensions is reached by its components, or by `:tilted … :toward`.

**What it replaces, in cad-core-101:** `:along path`; the encoded position line for a joint that states its movement; and the two `limit` lines where travel runs from rest to one stop. `limit` stays for travel either side of rest and for a one-sided stop. cad-core-100, already issued, builds the fold fixture with `:along path`; 101 corrects it.

**The ruler's case against, on record:** several legs say where a movement ends, not its route; a reader may take three legs for three freedoms, the count alone guarding it; which way is positive must be stated. And, carried as a thought and no more: the Forth answer to "one thought, many lines" is a word defined from the primitives, a domain's own (`folds`), once the primitives are right.

## Rulings on cad-core-100 (2026-12-16): how a joint moves, the form, the table, the derivation (1 of 2)

Accepted as built: slices S0 to S4 and the receipt cd8d50f; not pushed by the session, the ruler's commits lying under and between its own (rule 19). `connect … :freedoms`, the kind `freedom`, `limit` and `require` on a freedom are read and checked; the table of causes is in cad-board beside `Mating::joint`, which is unchanged and differs on the two named pairings alone; the seven kinds are read in a brief (the drawn level refuses them still); the movement in each state is derived by rank and intersection from what is engaged, each line with its cause, saying "from the table, not the geometry" where that is so. Gate green once, 1,415 tests, no fact differing; both frozen briefs, both proa designs, the lathe's brief and the committed domains byte for byte as before. No stop condition met. The halyard stays red for 101: a rope's pairings are not counted by rank.

**Budget.** cad-board 319 to 325, for the table (`Mating::freedoms` and what it returns): passed, the table being a capability of the board (rule 16) and read from outside it.

**Deviations.** All accepted. 5 (a joint not judged in the "every state" arrangement where the brief names states) and 8 (`:in-steps` with no `:at` refused) are right.

**Open questions**

1. *Which side's axis a click is read about.* The side it goes to; the other only where that side says none. It is the part moved against, as a freedom's direction is.
2. *Copies on one axis or on parallel axes.* As built, for now; the line already says it is from the table. Carried: an interface's copies saying how they lie.
3. *The every-state arrangement.* As built.
4. *"released".* Lists only the means whose engaging would change the verdict. In 101.
5. *A tilted face's slides.* Named in plain words, not "and 1 more". In 101.

Pushed by the ruler on this acceptance.

## The owner on nesting (2026-12-16 21:18 to 21:20): row T9.7 opened

"so the s-expression function arguments nested ….."; asked which, nested values or nested statements: "both - the intent / context needs to be traceable back - thats the reason for nesting."

**Read as.** A line of the brief is a function applied to its arguments, and an argument may itself be an expression. Two levels. A value is an expression: `(about length 90 deg)`, a direction and a distance as one thing. A statement sits inside the statement it belongs to: a freedom inside its joint, what is required of it inside the freedom. The reason is not brevity: what encloses a statement is its context, the intent it answers, and so the trail back from any line to why it is there is the nesting itself.

**The ruler's case against, on record.** The reader, both frozen briefs, the corpus and both proa designs are one statement to a line; each statement is traced (`:rests-on`) and compared by its path, so a nested form must come to the same paths and statements or the audit it is for is broken. A tree gives a statement one context, and some have two: an interface is its part's and also the means of a joint. Which relation the nesting carries, and which stays a reference, is the design's hard question. Deep nesting reads badly.

**Row T9.7: the brief written nested.** Entry cad-core-102, design only, on the six movement fixtures and a page of the 39 footer, both forms side by side for the owner. It does not change cad-core-101, whose meaning is the same in either form.

## T9's definition of done, and the order of work (2026-12-16 21:26 to 21:30)

The owner asked what T9's exit is; none was written. The ruler's proposal, and the owner's two decisions on it: "plan an allows refactor - that closes it. nesting agree - before."

**Done is, each shown by the engine or the gate:**
1. The proa's domain states the kind and nothing of the means; against it both designs depart only where the owner says they do.
2. A joint's movement is stated as intent and derived with its cause; the six fixtures pass; the proa's joints are written so.
3. A design can be started from the domain (shown: the 20 footer).
4. A change is traced end to end: V&S version, domain version and its delta, both designs re-read (shown).
5. Every statement in both designs rests on the V&S, and its context is traceable back by where it sits: the brief written nested (T9.7), inside T9 by the owner's decision.
6. `:allows` is gone: no file holds it and the engine refuses it, pointing to the form that replaces it.
7. The crates and files follow capabilities: the three parked items, and `brief.rs` and `boxes.rs` split, around the reader as it stands after nesting.
8. The exit gate green once; no public budget above today's without a ruling.
9. The cad V&S consolidated to a new version.
10. Every open row closed or named as carried into T10. Then the owner's tag.

**Carried to T10:** the lathe as the second domain; tolerance; movements tied together; a face not one of a box's six; boxes that turn only by quarter turns; the board's table aligned with the taper and bolt rulings; a domain's own defined words; the earlier carried rows.

**Order.** cad-core-101 (movement, second half) -> cad-core-102's design read by the owner -> the nested reader built -> `:allows` removed -> files split -> the proa's domain v3 and both designs written once, by the design conversation -> exit gate, V&S.

**The `:allows` refactor, planned (one build item, after the nested form is settled so nothing is written twice).** (a) The rule of rewriting, stated and tested: each use, on a connection or on an interface's side, to a joint's `:freedoms` and its freedom, the world's x, y, z turned into the length, width and height of the part moved against. (b) The tests and the corpus's briefs rewritten by that rule; reports compared, only movement's lines differing. (c) The two frozen briefs' eleven lines rewritten, on the owner's word here ("that closes it"), their before and after and their reports' before and after in the receipt, and the frozen record re-taken. (d) The word removed from the pack; a brief that says it is refused with the form to use. (e) The owner's files (both proa designs, the lathe's brief, the proa's domains) rewritten by the same rule by the design conversation, a change of notation and not of meaning, so the domains' earlier versions are rewritten in place and say so. A use that does not map (a taper said to turn, now a contradiction) is listed for the owner, not forced.

**The owner, 21:35, on four questions put to him:**

1. *What the nesting shows, where a thing has two parents* (an interface is on a part and serves a joint): **the joint it serves.** The nesting carries the intent, why the thing is there; which part it is on is said by name. cad-core-102 designs to this, and says what it does to a path's meaning.
2. *The two frozen briefs' eleven lines:* **rewritten, and shown after.** The session rewrites them; the receipt shows every line and each report before and after.
3. *The word for a freedom the joint takes and passes on:* **`:driven`**, in place of the ruler's `:carried` (`require <freedom> :driven`). cad-core-101 builds `:carried`; the word is changed in the next build item.
4. *The proa's earlier domain versions:* **rewritten in place, marked** as a change of notation and not of meaning.

## Rulings on cad-core-102 and its R2 (2026-12-16): entry, the brief written nested

The session began before the owner's 21:35 ruling, designed nesting by where a thing is (its path), and halted rightly on finding the ruling, which was the alternative it had set aside. **The fault was the ruler's:** the recommendation put to the owner ("the joint it serves") places a many-to-many relation where only a one-parent relation fits. Measured on the fixtures: names collide under the joint in four of six (`clamps`; `retainer`, `clamp`; `yoke`, `cups`; `splines`); the clutch's dogs serve two joints; the halyard's connections and the lee collar's bolt ropes serve none by their parts.

**The owner, 21:40, the question put again with the finding:** nest where a thing is, and name what it serves; the word is `:serves`; the reader is built whole, not in part. This replaces answer 1 of 21:35.

**Ruled.** The first receipt's design stands: a statement sits inside the thing its path is under, so every statement and path is as today and the two forms are equal (249 statements of the six fixtures and the 39 footer's first 80 expand back the same, on the session's prototype). What a thing serves is a slot, in both forms: `:serves <joint> [<joint> …]` on an interface's `define` and on a connection that is a means. The derivation takes the stated joints where given and finds them by their ends where not; a stated one the ends contradict is reported, not refused. Its open questions: (2) `:rests-on` is inherited by path, in both forms, the printer leaving out what is inherited; (3) an encloser resolved by the reader, every statement reaching the engine with its full path, is no context word; (4) depth five; (5) references written in full, for now, with shorter references carried as a row; (6) the product's line flat and the file as the product; (7) yes, `--trail <path>` prints a statement's trail: each encloser up to its capability's `:provides`, each step's `:rests-on`, and what it serves.

cad-core-103 builds it, after cad-core-101.

## Rulings on cad-core-101 (2026-12-16): how a joint moves, direction and distance, limits, the old words (2 of 2)

Accepted as built: slices S5a to S8 and the receipt f8ad027; not pushed by the session, others' commits lying under and between its own (rule 19). A freedom's direction carries its distance, several legs on one freedom where there is no single axis, the positive way printed; `:along path` and `limit … :from :to` are gone; a joint's place in a state comes from its freedom's value there. Stops come from a slideway's ends, a rope's reach is checked against its length, "held more than once" is noted; the halyard is green. A joint's value places its part where the turn is a quarter turn, and says why where it is not. In a brief that states a joint, `:locked-to`, the match line and realise read the derivation, and a freedom no intent covers is an open question that keeps the design from standing fixed. `:allows` is still read; a brief that states no joint reads as before. Gate green once, 1,434 tests, no fact differing; both frozen briefs, both proa designs, the lathe's brief and the committed domains byte for byte as before. No stop condition met. **Row T9.6 is built**, the `:allows` refactor and the word `:driven` outstanding.

**Deviations.** All accepted. 2 and 7 (tests not all seen red, the code having gone in a slice earlier) are noted, not waved through as a habit. 4 (a freedom with no value in a state drawn at rest) stands for now.

**Open questions**

1. *The proa's `:when folded` lines, for the `:allows` item.* A joint's value moves the part that carries it, as it moves a part joined directly; a carrier line may still say which part carries in a state, and where it sits comes from the value. The item stops if a line maps to neither.
2. *Where a slide rests on a slideway,* and 3. *about what a turn turns:* put to the owner.
4. *Several legs in the first leg's unit.* As built.
5. *The rope by rank, in tension.* As built, the line saying a rope pulls and does not push; a one-way reading is carried to T10.
6. *"Held more than once".* Printed only where a freedom is held. In the next item.

Pushed by the ruler on this acceptance.

**The owner, 22:06, on cad-core-101's questions 2 and 3:**

3. *About what a turn turns:* **about where the joint is.** A turn is about the line, in the direction said, through the place where the two parts meet (the joint's landing), as a door turns about its hinge; not about the part's own centre. A simple hinge then needs no legs along.
2. *Where a slide rests on a slideway:* **a slider says where it rests.** A click on a slideway can say its place along the track, so the halyard rests lowered and is hoisted `:along height 5800 mm`, as the owner wrote it.

cad-core-104 builds both, with question 6 ("held more than once" only where a freedom is held), before the nested reader (cad-core-103).

## Rulings on cad-core-103 (2026-12-16): the brief written nested, halted at S4, rightly

Accepted: S0 to S4 built and committed, gate green once (1,448 tests, no fact differing); both frozen briefs, both proa designs, the lathe's brief and both domains give byte-identical reports, twelve compared. The nested reader rewrites a nested brief line for line into the flat statements the engine reads; values group in brackets; `--print nested|flat` prints a brief in the other form. The six fixtures give the same verdicts in both forms. S5 to S8 not started.

**The halt.** "An expansion puts a reference before its maker in a committed brief": both proa designs, printed nested, name the state `folded` before the line that declares it (the ama's requirement `:when folded`, the ama written before the beam; the 20 footer's collar bolt ropes released `:when folded`, inside a connection made before the beam). cad-core-102 had measured only the 39 footer's first 80 statements; these lie later.

**The owner, 22:52:** declare before use stands, and the printer reorders. The reader's rule is unchanged in both forms. When the engine prints a brief nested it orders the tree so that each maker comes before what names it, keeping the written order wherever it can; statements and paths are as they were. Where no order can do it (a ring of references), the line is written after, outside its parent, with its full path, and the print says so.

**Open questions.** 2: the standing ruling holds, no test reads `briefs/` or `domains/`; the session checks them in memory and reports. 3: a direction bracketed with its distance, `(about length 90 deg)`, confirmed. **Budget:** cad-vocab 121 to 123, the two printing functions, passed.

Pushed by the ruler, the halt being settled. cad-core-104 (the pivot, the slider's rest) runs next, then cad-core-105 finishes this item: the reordering, S5 to S8.

## Rulings on cad-core-104 (2026-12-17): halted at S1, rightly; the fixture was not the owner's fold

The session stopped on the stop set for it: F1's folded place cannot be reached by one turn about the joint's landing. Its figures: the fixture folds the ama beam back along the pod beam's own length (deployed x 2400..4800, folded x 0..2400), so the movement is a turn about that length and a slide of 2400 mm along it, which no turn about any line gives. Nothing was built.

**The fault is in the fixture, and in the ruler's review of it.** F1 was written by cad-core-098's session as an illustration and passed through 099, 100 and 101 unchecked against the proa's V&S 27.8, which says the fold is Farrier-style: the ama's forked beam is lifted from its four sockets and folded up and under, the ama coming onto its side under the pod beam's end.

**The owner, 2026-12-17 09:45:** the fold all happens in the plane seen from astern: a turn about a fore-and-aft line, the ama moving inboard and down; nothing moves along the boat's length. And a linkage, having no one hinge line, is written as legs: where the part ends from where it starts. A simple hinge stays one turn about where its joint is (his ruling of 22:06, which stands).

**Ruled.** F1 is restated to the V&S: one freedom, its legs a turn about the pod beam's width (the fore-and-aft direction) and distances along its length and its height, none along its width; the fixture's figures are the session's own and are said to be. The pivot rule is proved on a simple hinge, a new small fixture, not on the fold. S2 and S3 go ahead. The two existing tests whose figures move with the pivot rule are expected to. cad-core-106 builds it; cad-core-105 (the nested reader's remainder) follows.

## Rulings on cad-core-106 (2026-12-17): the pivot and the fold built; halted at S3, rightly

Accepted: S1 (b47c273) and S2 (23fa369), gate green once (1,450 tests, no fact differing); both frozen briefs, both proa designs, the lathe's brief and both committed domains unchanged byte for byte, their reports the same. A turn that is a freedom's only leg is about the line through the joint's landing, proved on a hatch whose hinge lies off its centre (opened: x 600..620, z 100..700; under the centre rule it stood half through its coaming). A turn among several legs turns the part as it stands, the other legs saying where it ends; the gloss says both. F1 is restated to the proa's V&S 27.8: a quarter turn about the pod beam's width, inboard and down, nothing along its width, the figures said to be the session's. S3 halted on its own stop: no existing slot says where a slider rests. S4 not built.

**The owner, 2026-12-17 10:00:** a slider rests at the start of its track; no new slot.

**Ruled.** A slider clicked to a slideway rests with its own end at the track's start, the start being the end that positive travel leaves from; that is the freedom's nought. The travel is the track's length less the slider's. Anywhere else is said by the freedom's value in a state. The session's proposed offset on the click is not built. The halyard's fixture is to have the sail's head as the slider, a short part, not the whole sail as one stiff box: a box that long on a track that long has no travel, and a sail lowered is not a rigid thing 2900 mm below its track. Its figures are the session's and are said to be.

**Deviations.** All accepted; 1 and 3 (the fold's twin fixture and its considered text restated with it) are right. **Open question 3:** the two kit fixtures are rewritten so the hinge line lies on an edge and the parts do not overlap; a fixture should be a thing that could be made.

Pushed by the ruler, the halt being settled. cad-core-107 builds S3 as ruled and S4, with cad-core-105's remainder of the nested reader after it.

## Rulings on cad-core-107 (2026-12-17): a slider rests at its track's start; the notes

Accepted as built and pushed by the session on its green gate (1,452 tests, no fact differing): a slider clicked to a slideway rests with its end at the track's start, the freedom's nought, the stops judged from there to the track's length less the slider's; the halyard's slider is the sail's head, lowered at the track's foot and hoisted `:along height 5600 mm`; "held more than once" only where a freedom is held; the two kit fixtures hinged at an edge, nothing overlapping. Every slice's tests seen red first. The owner's files and their reports unchanged. No stop condition met.

**Deviations.** All accepted.

**Open questions.** 1: where a freedom is written against the track's own direction, the slider rests at the far end: the start is the end positive travel leaves from, by the freedom, as ruled. 2: the slider's length is its own side's envelope where one is given, the whole part's where not. Both small; built with cad-core-105.

**Row T9.6 stands built** but for the word `:driven` (in 105) and the `:allows` refactor.

## Rulings on cad-core-105 (2026-12-17): the reordering built; halted at S1, rightly

Accepted: S0 (1baa3f9, the two rulings from cad-core-107) and S1 (60591d4, the nested print orders each maker before what names it, a ring's line going to the margin and saying so); gate green once (1,455 tests, no fact differing); read flat, every owner's file and frozen brief is byte for byte as before. S2 to S5 not built. A refusal receipt (958420f) stands as the record of a prompt the owner pasted in part, the ruler having given it as an addition; prompts are given whole from here.

**The halt.** The 20 footer, printed nested in the ruled order and read back, gives different verdicts: the same statements, but the boxes are laid out from the tree's first sized box, every main-hull part there having a `?` in its envelope, so the first is the ama as written and the pod beam as reordered; the length limit is met at 4300 mm one way and 1250 mm the other. The 39 footer, the lathe's brief, both domains and both frozen briefs read back alike.

**What it shows.** The order a brief is written in does a job nobody stated: it picks the part the layout starts from. The ruler's recommendation of 22:52 (the printer reorders) rested on order not mattering.

**The owner, 2026-12-17 12:05,** against the ruler's recommendation to stop reordering: reorder, and make the layout's starting part explicit. The word is `:datum`, on that part's own line. A brief that does not say reads as today, and says so.

**Ruled.** `:datum` is a flag on a part's `define`: the part the layout starts from, what the rest is measured from; one in a design; a second is refused. Stated, the layout starts there whatever the order written; if it has no size yet, nothing is placed and the report says why. Not stated, the layout starts from the first sized part written, as today, and the report names it and says it was not stated; the nested print then keeps that part first among the sized parts, a line that cannot follow its maker without moving it going to the margin. Names listed in another order within one line of a report are not a different verdict, but the print is to keep them as written where it can.

Pushed by the ruler, the halt being settled. cad-core-108 builds `:datum` and S2 to S5.

## The owner on the datum, and on the boats (2026-12-17 12:06 to 13:57)

**For the engine.** "the key datums should be off the skeleton - for both 39 and 20"; "everything does literally hang off the skeleton - thats sort of the point. the skin is not a datum - nor actually is it a critical dimension (thickness)." So in both designs the `:datum` is the spine, which lies inside the skin: the layout must start from a part that lies inside another and place the outer from it. The skeleton's interfaces are the local datums for what joins them, as interfaces already are. The proa as such names no datum, spine-first being each design's way of making the main hull. Added to cad-core-108's first slice.

**For the boats, recorded in the proa's V&S v0.35 and v0.36 by the design conversation** (462b234, e21e8ec, b4b2d25), not repeated here: the fold a four-bar, a quarter turn seen from astern; the 20 footer's skeleton scaled from the 39's, fore and aft by length and the sections by displacement; the 20 footer a day sailer with two storage pods in place of sleeping pods; ring frames at the same spacing on both; the hull semicircular below the waterline with a knuckle and flare above; the foil stanchions external, above the waterline, in cassettes, made to break off; the foils an add-on the 39 footer may sail without; the end foils about 15% of the length in, on a ring frame; a wing kept, held by separate stanchions or by extended twin dagger boards, not chosen; a foil station takes a drive leg. The ruler's check of both versions against their predecessors: no figure lost.

**Rows these open, carried to T10:** a hull's width at a station, at the waterline and at the deck (the brief holds a hull as a box); a design judged with a capability fitted and not fitted; a domain's own defined words (a direction such as "inboard" for a signed distance).

**The ruler's review, changed.** Three movement fixtures written by sessions were things that could not be made, and one was shown to the owner as his fold. A fixture that claims to be the owner's names the V&S section it is drawn from and is checked against it before it is shown; a fixture is a thing that could be made. Prompts are given whole.

## Rulings on cad-core-108 (2026-12-17): `:datum` built; halted at S1 on the stop set for it

Accepted: S1 (7e986f6), gate green once (1,460 tests, no fact differing). `:datum` is read on a part's `define`, a second refused naming the first; the layout starts from it whatever the order written; a datum with no size places nothing and says why. The "not stated" line is built and held back; with it held, every owner's file and both frozen briefs read byte for byte as before. S2 to S7 not built.

**The halt.** Measured before holding: every brief that lays out boxes gains that one line, before its first `boxes,` block, and nothing else. The frozen briefs would read `laid out from  proa.hulls.main-hull, the first sized part written: no \`:datum\` is stated` and the same naming `toolroom-lathe.bed`.

**The owner, 2026-12-17 14:40:** yes, the frozen briefs' reports gain the line. The rule is every brief's alike; the frozen record is re-taken with the one line, its before and after in the receipt.

**Open questions.** 2: a datum that lies in an alternative an arrangement does not take places nothing there and says so, as built. 3: S2 builds on a fixture hull (a spine landed `:inside` a skin, the spine the datum), not on the owner's designs.

**A finding for the design conversation, not the engine.** The spine cannot yet be the datum in either design: in the 39 footer the spine's connection to the skin has no landing, so the skin is never reached from it (39 box lines fall to 9); in the 20 footer the spine has no size. Both are the designs' to give.

Pushed by the ruler, the halt being settled. cad-core-109 builds the rest.

## The owner on the proa's V&S (2026-12-17 14:46 to 14:51): to be rewritten clean

"so the proa - there have been a lot of mind changing - I don't think it is necessary to keep history - I know how we got here. also its essential we have the generic proa capabilities there - and the generic proa assemblies - then a clear pivot to the proa instance design - 20 and 39 footers in this case - again - the domain <> board and the V&S struct - domain top - we are designing a proa - then proa design instance - with the actual draughtable assemblies."

**Read as.** The proa's V&S is rewritten as what holds now. Superseded text and the marks of how each passage changed go; the versions are in the repository's history. Its order follows the domain and its designs: first the proa as such, its capabilities and its generic assemblies; then a plain turn to the designs, the 39 footer and the 20 footer, each with the assemblies that can be drawn. This is the shape the cad V&S gives a product's V&S, with the working material no longer carried.

**How, and by whom.** An audit by a session that has not seen the document (prompt `proa-vs-audit-v0.38`, read only) lists what is current, what contradicts, what is missing. The owner rules on its findings. The design conversation writes the clean version. The ruler checks it: every figure that is current in v0.38 is in the new version or is named as retired. The two designs are then rewritten once, against the new section numbers, with the nested form, the datum and the joints.

**The ruler's points, put to the owner:** a choice's reason, and why an alternative was not taken, are not history and stay, briefly, beside the choice (his rule of 2026-11-10); what both designs choose alike is said once, not twice; the section numbers change, so every statement's `:rests-on` in both designs is remapped in the same pass.

**The owner, 14:54, on the three points and the shape put to him:** "yes - I agree (broadly) - lets target that." The target: Part A, the proa (what it is; its capabilities, each with what it provides, its variations and what it joins; its generic assemblies; its measures); the pivot; Part B, the designs (common to both; the 39 footer; the 20 footer, each with what it is for, its choices and why, its assemblies with figures, its interfaces, what is open). No working part; open questions sit with the boat they are of. A reason stays beside its choice. Agreed broadly, so the detail is settled when the audit's findings are ruled.

## Rulings on cad-core-109 (2026-12-17): the nested reader finished; `:datum` complete

Accepted as built: slices S1 to S7 and the receipt 50d6de1; not pushed by the session, others' commits lying under and between its own (rule 19). The "not stated" line is on every brief, each frozen brief gaining that one line and no other. A datum that lies inside another part stands where that part would put it, and the outer is placed from it: on a hull with a spine inside its skin the boxes are the same whichever is the start; measured on a copy of the 39 footer with the spine landed inside and marked the datum, all 71 box lines match the skin-first layout. The nested print keeps the layout's starting part first where no datum is stated. `:rests-on` is inherited by path in both forms. `:serves` is read in both forms and reported against what the ends give. `--trail` prints a statement's enclosers, what each rests on and what it serves. `:carried` is `:driven`. Gate green once, 1,473 tests, no fact differing; the owner's files gain the one line and nothing else. No stop condition met. **Rows T9.6 and T9.7 are built**, the `:allows` refactor outstanding.

**Deviations.** All accepted. The public surface gained one variant, the ruled `--trail`; the function budget is unchanged at 123.

**Open questions**

1. *Names within one line.* As built: the order of names in a line is not a verdict, and the print keeps the written order wherever no reference forces a move.
2. *`:serves` on an interface of the joint's own part, a ring in the nested print.* As built, the line at the margin: declare before use stands in both forms. Where it reads better, what a means serves is said on its connection, which is written after the joint.
3. *`--trail` of an interface that serves no joint.* It says "serves no joint found", as a connection does. With the next item.

Pushed by the ruler on this acceptance, with the design conversation's and the audit's commits.

## The proa's V&S audited, and the owner's rulings on its findings (2026-12-17 15:04 to 15:53)

**The audit** (`receipts/inbox/proa-vs-audit-v0.38.md`, a session that had not seen the document, read only): 165 findings. About 30% of the document's 60,000 words are current, 45% superseded or history. Beyond the document's state it found the design itself undecided or not working in places: the pod beam 260 mm above the spine it is rooted in; a skeleton given all the torsion with less than half the path for it; a fold that may not fit its limit; self-steering acting on parts since removed; a wing under the hull that cannot be raised clear for drying out; no settled frame stations, loads or safety factor; shrouds landing on the beam sockets; a cabin of two lengths.

**The owner's rulings and directions on them**, to be written into the proa's V&S by the design conversation, not repeated here: three assemblies, a centre (cabin and windward pod, no central spine) and two identical end skeletons, joined at the cabin's ends (a direction); the beam sockets in the centre; the fold without a hinge, each beam in a channel with a hoop, winch and ram, the channels carrying no sailing load; both sockets on each beam on vertical faces, one closing plane; windward pod only, RIB floats fore and aft; self-steering by trial; foils pulled up or removed; frame spacing by offshore panel strength; the 39 footer's cabin 10 ft, two seating levels; the cabin to be proved by a full-sized mock-up.

**For the engine.** The datum ruled this morning was the spine; with three assemblies there is no one spine, and what the datum now is has not been said. cad-core-109's proof (a spine inside a skin) holds in general and is no longer the owner's boat. The fold through a hoop has two freedoms, the water supplying the second constraint afloat: a case for the movement derivation that no fixture has.

**The rewrite.** The design conversation writes the proa's V&S clean, in the shape agreed at 14:54, from the audit's list of what is current and these rulings; the two designs stay on v0.38 until they are rewritten once, after the `:allows` word is gone.

## Rulings on cad-core-110 (2026-12-17): the rewriting printer built; halted at S3, rightly

Accepted: S1 (605463c), gate green once (1,479 tests, no fact differing). `--print flat|nested` writes `:allows` in the form that replaces it, only where the rewritten brief still checks and every box, closure and limit verdict stays the same; any other use is left and named with its line and reason; a brief with no `:allows` prints byte for byte. S2 not needed by S3 and not built; S3 and S4 measured, nothing applied; S5 not done.

**The halt.** Rewriting the engine's own test briefs changed verdicts that are not about movement: a design's departure from its domain vanished, the comparison reading no freedom; a design's stage moved from outline to conceptual, the uncovered-freedom check switching on once a joint is stated; and `:locked-to` read met across a joint whose freedom is free and has no means said. Measured besides: the lathe's frozen brief's eight lines all map; the proa's frozen brief's three do not (a fold joint's half turn about where it lands lays one half on the other; the sockets' quarter turn is one alternative's alone, and a joint's value is every alternative's). Of the owner's files, 9 of 13 lines rewrite in each design, all 8 in the lathe's brief, all 3 in each domain.

**Open questions**

1. *The comparison reads no freedom.* It is to read them: a freedom is a noun under its joint and is compared by its path as any kind is, here, left out, its own; a joint's count of freedoms and how each goes (about or along, its direction, its distance) are compared where both say, a `?` in the domain being each design's to give. Where one side says `:allows` and the other a joint's freedoms, the comparison says the movement cannot be compared until both are in one form, and names the printer. Built before any fixture is rewritten.
2. *`:locked-to` across a joint with no means said.* A fault of cad-core-101's: it reads not yet testable there, as the derivation does.
3. *The uncovered-freedom check switching on.* A movement finding, and the rewrite may change it: a brief that now states a joint is judged as one. Its count goes in the receipt for each file; the owner sees the frozen briefs' before and after (his ruling of 2026-12-16 20:23).
4. *The proa's frozen brief's folded lines.* In order: the joint landed where the hinge is, at the halves' edge, so one turn about it gives the folded place (the owner: a simple hinge is one turn about where the joint is); failing that, legs; and where a value holds in one alternative only, a state under that alternative (cad-core-091's form). If none gives the frozen boxes, the three lines are left, listed, and the file stops there.
5. *A joint's value moving its carrier.* Built with 4.
6. *The tests of the old word.* Those that test a behaviour that remains are converted now to the freedoms' readings; those that test only the word's reading go when the word goes.
7. *A `?` turn not placed before and after, for a different reason.* The same layout.

Pushed by the ruler, the halt being settled. cad-core-111 builds the three mends, then the rewrites.

## Rulings on cad-core-111 (2026-12-18): three mends and ruling 7 built; halted at S4, rightly

Accepted: S1 (9a03f1a) `:locked-to` across a joint free with no means said reads not yet testable; S2 (522e0ec) the domain comparison reads freedoms; S3 (d544a4b) a joint's value moves the part that carries it; ruling 7 (f56a554). Gate green once: 1,488 tests, no fact differing. With these in, 12 of 13 lines rewrite in each of the owner's designs (110 gave 9); the one left is the fold, made `:when folding`. S4 was applied to find the stop and reverted; S5 to S7 not done.

**The halt.** `realise` is judged from a drawn design, and no printed report shows it. Rewritten, a slide allowed in every state reads "free to move, set by no value: not yet testable" where it read met; three of SLIDES's six verdicts change, and the lathe's frozen brief the same way.

**Deviations.** 3 (the narrowest reading of ruling 2), 4 (a connection that is no joint leaves no freedom), 5 (an interface's side is read as its connection is), 6: all stand.

**Open questions**

1. *`realise` over a free part.* Neither a value written nor the tests moved. The owner's rulings already say where a free slider is: it rests at the start of its track (2026-12-17), and it may be anywhere along the travel its freedom states. So a part free to slide is realised where it is drawn at rest, and anywhere along its stated travel; the verdict says which ("met: at rest, free along length 400 mm"). Drawn off its travel, or beyond it, not met. With the travel `?`, met at rest and not yet testable elsewhere along the direction. The rewrite invents no value. A part free to turn reads as it does today, not yet testable; a turn judged within its stated angle is carried to T10 with tied movements.
2. *RIG.* Stays on `:allows`, the word's own test, until the word goes. Beside it a fixture written by hand in ruling 5's form (a state under the one alternative) proves the behaviour that remains.
3. *The printer's check.* It reads the drawn verdicts too: the design drawn at its boxes, each part realised, before and after; a use that changes one is left and named.

Pushed by the ruler, the halt being settled. cad-core-112 builds 1 and 3, then S4 to S7 as cad-core-111 stated them.

