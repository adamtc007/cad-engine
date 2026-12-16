# Review: EOP-VS-PROA-001 v0.26 against v0.24

2026-12-16 · read-only review at the owner's request (thread "Review V&S v0.25 restructure"), answering the owner's five questions on v0.26. No other file was changed. "Read" marks what was read in the files; "inferred" marks judgement.

## conduct

Called first. Build 3f74377, tree clean, the running server current. No file under domains/ says `:kind domain`.

## 1. Every line of v0.24 present once and unaltered (read)

Compared line by line, as for v0.25, leaving out headings, table separator rows and the "(v0.26:" italic lines.

- v0.24 has 506 such lines. 501 appear in v0.26 exactly as many times as in v0.24: none altered, none duplicated.
- The same 5 are missing as in v0.25: the version line, and the four bold group labels `**S. The skeleton** (4.3, 7)`, `**A. The ama and its folding beam** (4.1)`, `**K. The skins** (4.3)` and `**R. The removable parts**`.
- Added: 73 italic lines, the head note among them, now carrying the "(v0.26:" marker; the table of 33, now marked as the restructure's own; the revision rows for v0.25 and v0.26; repeated table headers (the states table split between 22 and 27.4, the parts table over several places).
- The numbering holds. v0.24 had no section above 11, so none of the about 235 section references in the text can land on a section of the 20s, and 11 and 11.x still mean what they meant.

## 2. Section 20: a draft for the owner to correct

Marks: **[R]** the owner's ruling; **[V]** read from the V&S as fact, but never ruled as the kind; **[M]** the reviewer's.

> **What makes any boat a proa.**
> A proa has two hulls of unequal size, joined by a beam. [M]
> The main hull carries the rig, the crew and the helm; the ama is the smaller hull, and it is always to windward. [V: "the ama is always to windward", 23.2 "Known: the fold carries…" and 30]
> It does not tack; it shunts. Either end is the bow in turn, so the main hull is double-ended, and what gives lateral plane and steers works from either end. [V: the shunt throughout; "sharp at both ends", 23.6]
> Pressed, it would be capsized to leeward, so it carries buoyancy high and to leeward. [V: 23.3 "Major design decision: a lee collar…"]
> The ama neither leads nor lags the main hull's motion. [V: 21, owner 2026-12-14 15:07Z, ruled as a requirement of these boats]
> It can lie as a raft. Without that it is not a proa. [R, 2026-12-16]
> Without foils it is still a proa. [R, 2026-12-16]
>
> **What makes one of this kind: the folding proa.**
> Its ama's beam folds and deploys while afloat, in calm water. [V: 21, the first requirement]
> It sails at full beam and folds to motor into and out of a marina berth. [V: 27.4 "The boat lives deployed…" and 28.1's vision; the berth's width is each design's]
> It has one fixed beam on the main hull, the pod beam. The ama's beam is forked, and sits down on four sockets on the pod beam. A linkage lifts it out and folds it up and under, and that linkage carries no sailing load. [R, 2026-12-11 14:54Z]
> The fold carries the beam's bending across a wide face or an overlap, not through a hinge pin. [V: "Known", 2026-12-10]
> A skeleton carries every concentrated load: the beam's, the rig's and the boards'. The skin, bonded to its ring frames, carries the torsion. [R, 2026-12-05 20:35Z; kind: R, 2026-12-16]
> The skeleton's interfaces set the layout; the ama and its fold land on it, and the skins on its frames. [R, 2026-12-15 18:06Z]
> The lateral plane is boards in structural cassettes, and a board is the fuse. It steers by dagger rudders. [R, 2026-12-05; 2026-12-11 15:05Z]
> Buoyancy to leeward that costs no folded width: the lee collar. [R, 2026-12-10, 2026-12-11; kind: R, 2026-12-16]
> It lies as a raft deployed and locked. [V: the Raft row, 22]
> It may carry foils in sockets in its skeleton. [R, 2026-12-16]
> The kind does not prescribe. A design may leave out any of this, be silent on how it does it, or add what it likes, and still be one of the kind. [R, 2026-12-16 09:34Z]
> This is the definition, the first phase. From 23 on is the breakdown: interfaces first, then parts, which are often undefined. [R, 2026-12-16]

The first sentence of each half is [M]; the rest are as marked.

## 3. Still in the wrong part, the domain being the folding proa (inferred; the italics already flag some)

- **21:**
  - "The boat survives a hurricane…": the hurricane and 36 h are the 39 footer's.
  - "Flooded, with its crew, the boat floats upright or inverted…": unsinkability is a 2026-12-06 ruling for the 39 footer, so it is the owner's to place.
- **22:** the "Raft (storm)" row's contents (hurricane, 36 h, vane towers) are the 39 footer's.
- **23.1:**
  - "Structure: a central spine…" holds "panels to ISO 12215-5, category A", the 39 footer's ocean category.
  - "2026-12-11: what the rulings…", "The spine's construction", "The end tubes are structure…" ("four") and "Findings from the spine study" are the 39 footer's study figures.
  - "Keel band." holds "half-moulded" and "beaching wear zone": build and taking the ground, both for 27.
- **23.2:**
  - "Beams and fold:…" has the 13 ft.
  - "Ama: the primary payload store…" lists the crossing's anchors, batteries, stores and watermaker.
  - "Ama: straight and round…" is hull form, ruled each design's.
  - "The main pod beam is long fore and aft…" (8 ft) and "At the hinge end the pod is still about 6 ft…" carry the 39 footer's figures.
  - "One main beam, ruled 2026-12-11… slide superseded" and its eight sub-items: the slide half belongs in 31.
- **23.3:** "Major design decision: a lee collar…" holds the 39 footer's matter: "a 39 ft, 24 ft proa", the Atlantic fixed pod, the tube arithmetic.
- **23.4:**
  - "Rig: a single stayed carbon wing mast…" and the mast row of 25.4: the rig type is both designs' choice, for 27. The kind keeps only that the windward shrouds land on the fixed beam's end, not on the folding part.
  - "Jzerro's staying, looked up…" is reference material, for 28.9 or Part C.
- **23.5:**
  - "Steering: all options provisioned…" and the list under "Every steering option is provisioned" (the crossing's vane, the foil struts) are the 39 footer's, and partly superseded.
  - "Daggerboards are the lateral plane…" carries figures.
- **23.7:** all of it beyond the capability, as its italic says.
- **23.8:** a folding proa can be one without righting from inversion, so this belongs in 27. The fold makes it possible; it does not require it.
- **24:** "jury mast sockets, 2" belongs in 28.7; the 20 footer takes no jury rig.
- **25.6:** "drive leg" belongs with 28.6 propulsion, or with a drive kind.

**In Part B, but belonging to the kind:**

- 27.4 "The boat lives deployed…": "It folds afloat to motor into and out of a marina berth" is the kind's purpose; the 13 ft is the 39 footer's.
- 27.3 "Weight: as light as the reference…": "the folding parts … are kept together in one sub-assembly" is the kind's breakdown.
- 28.2 "What follows from these: the fold lifts the ama's forked beam…" and 28.4 "Across the boat, from the main hull's lee side…": the kind's arrangement, with the 39 footer's figures.
- 28.6 "Windage. A proa lies more to the wind than to the tide": any proa's, for 20.
- 28.1's vision, for "Its beam folds and deploys on the water, so that it sails at full beam and motors folded into a marina berth."

## 4. The order of splitting, and the first split

**Proposed order:**

1. The two requirement lines in 21, so that 20 and 21 have their content.
2. The Sailing and Raft rows of 22.
3. The kind's sentences held in Part B: 27.4, 27.3, 28.1, 28.2, 28.4; Windage moves whole.
4. 23.3, the lee collar.
5. 23.1, the spine paragraphs.
6. 23.2: its figures out to 28; the slide half to 31; 31's flex ruling back to 23.2.
7. 23.4 and 23.5.
8. The rows of 25.
9. 23.7: a few sentences stay, the rest moves whole to 28.
10. 27.1, once ruled (5 below).
11. Last, the 6,391-word paragraph, after the ruling on whether foils are a kind of their own.

**The method proposed.** Cut only at clause boundaries; add no word. Every word of the original lands in exactly one half. Only the subject and the attribution may repeat, as a stamp. Each half carries an italic "(v0.27: split from …; the other half is in …)" line. A checker can then confirm that the halves, less the repeats, are the original in order.

**The first split: 21, "The boat survives a hurricane…"**

Before (21):

> - The boat survives a hurricane in raft mode, under bare poles on a drogue, with no power for 36 h or more (owner, 2026-12-05); the shared anchor and drogue hard points and the beams carry the drogue's load (4.4b). (Needs loads: recorded, not yet testable.)

After, in 21 (the kind):

> - The boat survives in raft mode, under bare poles on a drogue (owner, 2026-12-05); the shared anchor and drogue hard points and the beams carry the drogue's load (4.4b). (Needs loads: recorded, not yet testable.)
> *(v0.27: split from v0.24 section 6, "The boat survives a hurricane…"; the 39 footer's half is in 28.1.)*

After, in 28.1 (the 39 footer):

> - The boat survives a hurricane …, with no power for 36 h or more (owner, 2026-12-05).
> *(v0.27: split from v0.24 section 6, "The boat survives a hurricane…"; the kind's half is in 21.)*

Moved to the 39 footer: "a hurricane" and "with no power for 36 h or more". Repeated as the stamp: "The boat survives" and "(owner, 2026-12-05)". "Shared anchor and drogue hard points" is kept with the kind; the owner may want that clause in the 39 footer's half.

## 5. The two contradictions, quoted

**A test article built first.**

- 2026-12-05 (27.1, "The structural core is the key assembly…"): "**The structural core is the key assembly, and is built first, as a test article:** the spine, the beams, the sockets and the fold mechanism. It is stress-tested with strain gauges before any skin is built (owner, 2026-12-05)."
- 2026-12-14 12:44Z (27.1, "The 20 ft proof of concept is the structural test…"): "The 20 ft proof of concept is the structural test; no separate full-size test article is built. … (Was: built and strain-gauged as a test article before the skins, owner, 2026-12-05.)"
- 2026-12-14 12:40Z and 12:44Z (27.1, "Ruled 2026-12-14 12:40Z…"): "Ruled 2026-12-14 12:44Z (owner): no separate full-size test article is built first. … So what is said above of the test article now applies to the 39 footer's own skeleton, after the 20 footer, the 20 footer's loads being about a fourteenth of its."
- Also 23.1, "Spine first…": "(4.5; was: built and jig-tested first, as the test article)".

Read: the owner's 2026-12-14 text already settles it. The 2026-12-05 item is superseded as to "built first", and its test plan carries over to the 39 footer's skeleton. What is left to rule is only whether to label it so, and whether the test plan moves to 28.

**The C-foil pair against three self-pitching foils.**

- 2026-12-11 15:01Z (23.6): "**Ruled 2026-12-11 15:01Z (owner): each is a C-foil**".
- 2026-12-14 15:49Z (23.6): "**Ruled (owner, 2026-12-14 15:49Z): one foil down at a time, the forward one; the after one is retracted; nothing is tacked.** This settles the layout left undecided at 15:32Z: two foils toward the ends, not one amidships."
- 2026-12-15 14:49Z (23.6): "(thought, reopening the layout ruled at 15:49Z on 2026-12-14; to be ruled after the 20 footer has tried it)".
- 2026-12-15 15:08Z, ruled (23.6): "What stays thought, to be ruled after the 20 footer's trials: the layout, a central lifting foil with end foils, or the pair toward the ends ruled on 2026-12-14; and what trims the end foils, their shape, a wand, or motion sensors and an actuator."
- 2026-12-15 15:20Z (23.6): "**The direction (owner, 2026-12-15 15:20Z), for both boats, to be proved on the 20 footer:** three foils, each in its own socket into the skeleton. … This replaces, as the direction, the pair of C-foils toward the ends with one down at a time (ruled 2026-12-14 15:49Z), which stays in the record as the layout it came from".
- Still stating the pair as current: 23.6 "Foils: twin lifting foils to leeward…"; the lifting foil row of 25.6; 22, "Each daggerboard moves in its cassette; each lifting foil, a C-foil…"; and 28.1's vision ("they are C-foils … One is down at a time, the forward one (owner, 2026-12-14; 4.4)").

Read: the 15:08Z ruling made the layout open until the 20 footer's trials, and 15:20Z set the three foils as the direction to try. What is left to rule: is the pair now withdrawn, or kept as an alternative beside the three until the trials? And is the C-foil of 2026-12-11 still a rule, given that 16:09Z mentions only "the central C-foil round the hull"?
