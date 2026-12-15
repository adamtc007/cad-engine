# cad-core-078 — receipt

## ID

cad-core-078. Entry item: a domain, and designs made from it (T9.3; dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Owner's statement (2026-12-15, evening)" and the owner's second statement after it). This is measurement and a proposal only. Nothing is built and nothing is committed. Not pushed: the prompt says no push, and with nothing built there is no gate to pass.

## Done

- Read what the prompt names, and nothing more. One exception is listed under Deviations.
- Ran `scripts/check-brief.sh` on `examples/proa/proa-brief.cad` (the 8 m) and on `briefs/proa.cad` (the 39 ft). Both files were only read.
- Wrote scratch briefs in `/tmp/cad-core-078/` and checked each one there:
  - `domain-q.cad`: the proa's domain as a brief whose figures are `?`.
  - `proa-20.cad`: a design made from it.
  - `heater-domain.cad`: an unlike domain.
  - `t2.cad` to `t7.cad`: probes of what `?` and the product line accept.
  The scratch briefs were removed afterwards. What they showed is quoted below.
- Found no reason to halt. The proposed form keeps every existing brief's meaning, needs no change to a law, and leaves every design readable by itself. There is one form, not two equal ones. Two smaller choices inside it are put to the owner (Open questions 1 and 2).

The answers follow, 1 to 10, in the prompt's order.

### 1. Measured: the 8 m brief beside the 39 ft brief

**Caution first.** The two briefs were not drawn from one V&S. The 8 m is `EOP-VS-PROA-001_v0.19`; the 39 ft is `v0.24`. Between those versions the owner regrouped the product's structure. Section 3 is now "Structure: assemblies, interfaces and parts", and on 2026-12-15 at 18:06Z the modules were set to follow the main assemblies. So the split below mixes two things: what differs because of size, and what differs because the V&S moved. Where the cause can be told, it is named.

| | 8 m (`examples/proa/proa-brief.cad`) | 39 ft (`briefs/proa.cad`) |
|---|---|---|
| Statements | 41: 19 define, 19 connect, 3 limit, 1 prefer | 88: 44 define, 34 connect, 3 limit, 8 require |
| Kinds | 1 product, 3 states, 4 modules, 1 assembly, 2 alternatives, 7 parts | 1 product, 5 states, 6 modules, 13 parts, 19 interfaces |
| Named connections | 7, all one-line or landings, no interfaces | 17: 9 clicks between interfaces, 8 one-line |
| Where the design stands | outline: 2 alternatives behind it, twin preferred | conceptual: 4 connections considered |

**What they share.** This is the evidence for what a domain holds.

- **The product and its frame.** Both use `proa`, with x along the hull, y across towards the ama, z up.
- **States.** Both have `sailing`, `folding` and `folded`, resting on V&S 4.
- **Modules, by the capability they provide:**
  - `rig` "drives the hull by wind" and `boards` "steers and resists leeway": the same words and the same `:rests-on` in both.
  - The 8 m's `beams` and the 39 ft's `ama-assembly` both "hold the ama at sailing width and fold it in, afloat": the same words under a different module name.
  - The 8 m's `hulls` "floats and carries the crew, their stores and the helm". The 39 ft's `skins` says the same, with a lead clause added.
- **Parts by role.** `main-hull` and `ama` are in both, though under different modules (the regrouping).
- **Joins by role.** Both have:
  - sockets joining the ama's beam to the hull side, let go to fold;
  - a fold that turns the beam;
  - an ama stowed under the hull-side structure when folded (`ama-clamp` in the 8 m, `ama-stow` in the 39 ft);
  - wires with no face to land on (`diagonal-stays` in the 8 m, the shrouds in the 39 ft).
- **Measures.** Both bound the same three measures: `external-envelope.length` in every state, `external-envelope.width` `:when folded`, and `sailing-span` `:when sailing`. The line `define proa.sailing-span :from main-hull.front :to ama.back` is word for word the same in both.

**Where they differ.** This is the evidence for what a design holds.

- **Figures.** Length 8000 vs 11900, folded width 2550 vs 3960, sailing span 5000 vs 6640, and every envelope and `:at`.
- **Counts and positions.** Two beams 3700 apart vs four beam sockets as two interfaces, 1840 apart.
- **Choices.**
  - 8 m: one-piece vs twin-jointed beam as alternatives, twin preferred; a fold about z, a hairpin.
  - 39 ft: no alternatives; a fold linkage turning about x, up and under; foil sockets that are tapers turning about z.
- **Things one has and the other lacks.**
  - Only the 39 ft: the `skeleton` and `foils` modules; spine, end tubes, pod beam, fork, lee collar, mast, boards and foils as parts; the `aground` and `raft` states; 8 requirements; interfaces said on their parts and clicked.
  - Only the 8 m: lee pod, seat pod, and the beam assembly with its alternatives.
- **Cause.** Most of the structural difference is the V&S's move from v0.19 to v0.24, not size. That covers the modules regrouped, interfaces said on their parts (cad-core-070, after v0.19's brief was frozen) and the requirement word (2026-12-14). What can be read as size alone is the figures and counts, and the 39 ft's extra states and foils. That is the V&S growing richer, and a 20 ft design could leave them out.

**What the split says.** A domain holds:

- the kinds (states, modules with what they provide, assemblies, parts, alternatives);
- the interfaces and how they click: kind, face, movement, what crosses, how each is released by state;
- the measures that are bounded;
- the requirements.

A design holds:

- figures, counts, spacings and positions;
- choices between alternatives;
- the kinds it leaves out or adds.

This holds cleanly only within one version of the domain. Across a regrouping (`hulls.main-hull` becoming `skins.main-hull`), matching by path reads the change as one node gone and one new. That is right under Law 10, because a rename is never inferred, but it is the domain-change report's job (answer 6).

### 2. The lead: a domain is a brief whose figures are `?`

Scratch `domain-q.cad` had 29 statements: three states, four modules, four parts with `:envelope ? ? ?`, three interface clicks with `:at ? ?`, `:off ?` and `:spaced ?`, a row of dagger rudders `? off`, two limits `:at-most ? mm`, and two requirements.

**What holds:**

- It checks, exit 0, with no refusal. Every unknown figure is held.
- Every click between interfaces is checked with no figure: "matched so far: face on face, rigid, load crosses; open: the size … is not said; how many … is `?`".
- **A structural requirement is judged with no figure.** `require proa.ama-assembly.ama :locked-to proa.skins.main-hull :when sailing` reads **met**: "nothing between them is free to move in this state". A domain's structural verdicts therefore hold for each design that keeps its connections.
- A design made from the domain is the same statements under its own root with figures given. Scratch `proa-20.cad` was `domain-q` with the root renamed `proa-20`, one figure given, the `boards` module left out and a `rig` module added. It checks as a brief by itself.
- Comparing the two by verb and by path under the root, mechanically, gives exactly:
  - left out: `boards`, `boards.dagger-rudder`, both `dagger-cassettes` sides and their click;
  - its own: `rig`, `rig.mast`.
  Nothing else is reported, and no figure reads as a difference. A design can be made from a domain and compared with it statement by statement.

**What breaks:**

1. **The report reads the domain as an unsized design.** It says `design  outline`, lists all 16 `?` as open questions, and gives "not placed … has a `?` in its envelope" for every part in every state, and "envelope not yet: no box is placed". In a domain those figures are not questions. They are each design's to give. The report cannot tell a template from a design not yet sized, because nothing in the file says which it is.
2. **`?` covers figures only.** Tested in `t2` and `t3`: `:on ?`, `:offers ?`, `:allows ?` and `:kind ?` are each refused ("`:on` names a face …", "`:offers` names a interface-kind …").
   - Leaving a value out is no substitute where the brief gives it a default: `:at` left out is the face's centre, `:off` left out is 1, `:allows` left out is rigid. In a domain, "left out" would therefore claim the default for every design.
   - So a choice that is not a figure, such as the fold's axis (about z in the 8 m, about x in the 39 ft), cannot be left open in the domain. Either the domain says it, and a design that differs departs, or the domain leaves the whole statement out and each design adds its own.
   - This is acceptable, because departures are reported and never refused (ruled for this entry). It does mean a domain holds the structure and the joins, and a mechanism that varies is said by each design.
3. **Nothing in a design says it was made from a domain.** `:domain` is refused today ("`define` takes no `:domain`", `t7`). A copy made by hand drifts, and nothing reports it.
4. **A gap found along the way, which predates this item.** A limit whose bound is `?` reads "not yet testable … its bound is `? mm`", but it is not listed under open questions. In `t3` the list reads `none`. `define`'s note in `brief.dsl` says each `?` "is an open question by name and by which figure", and a limit's bound is among them. This is recorded here and not fixed.

**Verdict on the lead.** It holds for figures, with one change: the file must say it is a domain, so that its `?` reads as "each design gives it" and not as an open question. It breaks for a choice that is not a figure. That choice stays the domain's, or becomes a design's own statement.

### 3. The proposed form

There are two new values and one widened one. No new verb, so the six verbs and Q13 stand.

| What | Form | Why no existing word carries it |
|---|---|---|
| The file is a domain | `define proa :kind domain` (a new value of `:kind`, in the domain file's product place) | Nothing in a file says "template". Inferring it from the folder would be how, not what. Calling it `product` gives the misreading in 2.1. |
| A design names its domain | `:domain "<file>"` on the design's product line | No existing value says "made from". `brief "…"` brings statements in, which is the inheritance this proposal refuses. `:vision-and-scope` names prose, not statements. |
| A design's own part of the V&S | `:rests-on "<sections>"` on a **design's** product line, read as on a module: everything under it rests on those sections too | `:rests-on` carries it. The cost is narrowing the refusal "the product rests on nothing: it is its V&S" (cad-core-056) for a design only. A domain's product line keeps the refusal. The alternative is a new value `:details` (Open question 2). |

The meaning of `?` stays one meaning: not known here. In a domain the report words it as "each design gives it". In a design it is an open question, as now.

**The proa's domain** (`domains/proa_v1.cad`), drawn from `briefs/proa.cad`. A representative part is shown, and the rest follows line for line with every figure taken out:

```
define  proa :kind domain :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.24.md"
define  proa.sailing :kind state :rests-on "4, 4.1"
define  proa.folding :kind state :rests-on "4, 4.1"
define  proa.folded  :kind state :rests-on "4, 4.1"
define  proa.skins :kind module :provides "the hull's skin and form, landed on the skeleton's frames; floats and carries the crew, their stores and the helm" :rests-on "3, 4.1, 4.3"
define  proa.skins.main-hull :kind part :envelope ? ? ? :rests-on "3"
define  proa.skeleton :kind module :provides "carries every concentrated load to the spine, and its interfaces set the layout" :rests-on "3, 3.2, 4.3, 7"
define  proa.skeleton.pod-beam :kind part :envelope ? ? ? :rests-on "3"
define  proa.ama-assembly :kind module :provides "holds the ama at sailing width and folds it in, afloat" :rests-on "1, 3, 3.2, 4.1, 6"
define  proa.ama-assembly.ama :kind part :envelope ? ? ? :rests-on "3"
define  proa.ama-assembly.ama-beam :kind part :envelope ? ? ? :rests-on "3"
define  proa.skeleton.pod-beam.beam-sockets :kind interface :offers face :on back :at ? ? :off ? :spaced ? :along length :crosses load :rests-on "3, 3.2, 4.1"
define  proa.ama-assembly.ama-beam.beam-sockets :kind interface :offers face :on front :off ? :spaced ? :along length :crosses load :rests-on "3, 3.2, 4.1"
connect proa.ama-assembly.ama-beam.beam-sockets :to proa.skeleton.pod-beam.beam-sockets :as beam-sockets :rests-on "3.2, 4.1"
connect proa.beam-sockets :released :when folding :rests-on "4, 4.1"
connect proa.beam-sockets :released :when folded :rests-on "4, 4.1"
define  proa.rig :kind module :provides "drives the hull by wind" :rests-on "3, 5"
define  proa.boards :kind module :provides "steers and resists leeway" :rests-on "3, 4, 5"
define  proa.foils :kind module :provides "lifts part of the hull's weight and steadies its pitch" :rests-on "4.4, 5"
limit   proa.external-envelope.length :at-most ? mm :rests-on "2"
limit   proa.external-envelope.width :at-most ? mm :when folded :rests-on "2"
define  proa.sailing-span :from main-hull.front :to ama.back :rests-on "2"
limit   proa.sailing-span :at-least ? mm :when sailing :rests-on "2"
require proa.ama-assembly.ama :locked-to proa.skins.main-hull :when sailing :rests-on "4, 4.1"
require proa.skeleton.spine :needs loads :says "the spine carries the bending and every concentrated load without the skin; the skin carries all the torsion" :rests-on "6, 7"
```

Choices that are not figures, and that the two proas make differently, are left out of the domain. Each design says its own:

- the fold linkage's movement and turn;
- the ama's stow;
- where the shrouds land.

Section 2 (Limits) is shown above as the domain's because both briefs bound those three measures. Whether section 2 is generic in the V&S is the owner's call (answer 5).

**The 39 ft, a design made from it** (`briefs/proa-39.cad`). It is `briefs/proa.cad`'s 88 statements as they stand, with the product line changed. The root may stay `proa`; see answer 8.

```
define  proa-39 :kind product :domain "../domains/proa_v1.cad" :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.24.md" :rests-on "2, 3.1"
define  proa-39.skins.main-hull :kind part :envelope 11900 mm 2440 mm 1890 mm :rests-on "2, 3, 3.1"
define  proa-39.skeleton.pod-beam.beam-sockets :kind interface :offers face :on back :at 0 mm -155 mm :off 2 :spaced 1840 mm :along length :crosses load :rests-on "3, 3.1, 4.1, 5"
connect proa-39.fold-linkage :turned 270 deg :about x :on top :from bottom :at 0 mm 355 mm :when folded :rests-on "4, 4.1" :chosen "…"
limit   proa-39.external-envelope.length :at-most 11900 mm :rests-on "2"
…every other statement of briefs/proa.cad, in full…
```

**The 20 ft, a design made from it** (`briefs/proa-20.cad`). Its figures are V&S 11.2a's. This entry read only the headings, so they are shown as `?`.

```
define  proa-20 :kind product :domain "../domains/proa_v1.cad" :vision-and-scope "../docs/eop/EOP-VS-PROA-001_v0.24.md" :rests-on "11"
define  proa-20.skins.main-hull :kind part :envelope ? ? ? :rests-on "3, 11.2a"
define  proa-20.skeleton.pod-beam.beam-sockets :kind interface :offers face :on back :at ? ? :off ? :spaced ? :along length :crosses load :rests-on "3.2, 11.3"
define  proa-20.rig :kind module :provides "drives the hull by wind" :rests-on "11.4a"
…
```

If, for example, the 20 ft carries no foils, `proa-20.foils` is simply not written. The report says it is left out, and nothing is refused.

**An unlike domain: an induction heater.** It was checked on scratch with `:kind product` in place of `domain`: exit 0, both clicks "matched so far: bolt pattern on bolt pattern, 1 to 1, rigid, power crosses", and the trial requirement recorded.

```
define  induction-heater :kind domain
define  induction-heater.heating :kind state
define  induction-heater.power :kind module :provides "turns mains into high-frequency current"
define  induction-heater.power.inverter :kind part :envelope ? ? ?
define  induction-heater.tank :kind module :provides "resonates the current through the work coil"
define  induction-heater.tank.capacitor-bank :kind part :envelope ? ? ?
define  induction-heater.tank.work-coil :kind part :envelope ? ? ?
define  induction-heater.power.inverter.tank-busbar :kind interface :offers bolt-pattern :on right :at ? ? :crosses power
define  induction-heater.tank.capacitor-bank.tank-busbar :kind interface :offers bolt-pattern :on left :crosses power
connect induction-heater.tank.capacitor-bank.tank-busbar :to induction-heater.power.inverter.tank-busbar :as tank-busbar
require induction-heater.tank.work-coil :clear-of induction-heater.power.inverter :by ? mm
require induction-heater.tank :needs trials :says "the tank holds resonance at full power without the capacitors overheating"
```

Nothing in the form is about boats. The domain-specific nouns are all paths, written by whoever writes the domain.

**No inheritance, and how a design stays readable by itself:**

- A design file holds every statement it has. Its tree, boxes, verdicts and open questions come from its own lines only. Nothing is read from the domain into it.
- The domain is only ever **compared against**. Remove `:domain` and the design's report is the same, minus the one domain section (answer 6).
- Starting a design is a copy made once. The LLM writes the start text, as a workflow run is made from its definition. Afterwards the design runs on its own lines.
- The owner's BPMN picture holds in this: the design is made from a definition at a version, and that version is named. It differs in one way: the design carries its statements, as a run carries its variables, instead of looking them up. The halt condition on readability requires that.
- A design's node matches the domain's node **by path under the root** (`proa-39.skins.main-hull` with `proa.skins.main-hull`). Nothing else is used: no nearest match, and no rename inferred (Law 10).

### 4. Where they live, and how a design names its domain

- **Domains** live at `domains/<domain>_v<n>.cad` at the project root, beside `briefs/`. They are outside `examples/` and every corpus: a new corpus file needs a Fusion record, and a domain builds nothing.
- **Designs** stay in `briefs/<design>.cad`, as briefs do now.
- A design names its domain by a relative path on its product line, `:domain "../domains/proa_v1.cad"`. It is read as `:vision-and-scope` and `brief` are read: relative to the file, within the project, and refused if it is not a `.cad` file, is not read, or is not a domain.
- A domain does not list its designs. The designs are found by reading the project's `.cad` files whose product line names it (answer 7). That way the domain never has to be edited when a design is started.
- The version is in the file name, as with the V&S, so that a domain change can be shown as a delta (answer 6).
- The alternative is a content-hash pin, `:domain "…" :hash "…"`, after `import`. It costs more for less: a hash tells that the domain changed, but not what changed, because the old text is gone. Open question 3.

### 5. The V&S: one or two

**Proposed: one V&S per product, as the owner ruled.** It has generic sections and a section, or a set of sections, for each design. The V&S already has this shape:

- §11 is "Annex: the 20 ft proof of concept", with 11.2a its initial sizes, 11.3 "What it takes from the 39 footer" and 11.4 "Its brief".
- The 39 ft's own details sit in the body: 3.1 "Initial sizes", and from the headings likely 2 "Limits" and 9 "Reference design". Only headings were read.

How it works:

- The domain names the V&S (`:vision-and-scope`), and its statements rest on the generic sections.
- A design names the same V&S and says which sections are its own on its product line (`:rests-on "11"`). Its statements rest on its own sections and on the generic ones.
- The check reports, never refuses:
  - a **domain** statement resting on a section some design claims as its own ("rests on 3.1, which is `proa-39`'s");
  - a **design** statement resting on another design's section.

| | One V&S | Two (the domain's, and one per design) |
|---|---|---|
| The owner's rule | kept | broken, unless "product" is read as the domain |
| `:rests-on` | as now: one document | each statement must say which document; a new value, or two V&S on the product line |
| Joint rulings (11.3, "what it takes from the 39 footer") | have a home | belong to neither file |
| Cost | each design's edit makes a new version for all. Each other design's delta then lists that section as "differently, 0 statements": one line per section, already counted by the delta. The owner may want the 39 ft's details (2, 3.1) moved into a section of their own. | a design's edit touches only its own file, at the cost of all the above |

Two V&S buy only the quieter delta, and the delta already says "0 statements" for a section nothing rests on.

### 6. Change

**A design that departs from its domain.** Every check of a design that names a domain has one section, after `sources`:

```
domain  proa (../domains/proa_v1.cad): 31 of its 34 kinds here, 3 left out, 2 this design's own, 1 departs
  left out   proa-20.foils, proa-20.foils.lifting-foil, proa-20.foils.end-foil: the domain's; this design has none
  its own    proa-20.rig.outboard-bracket
  departs    proa-20.beam-sockets: the domain's is released when folding; here, turn about z when folding
```

- A **departure** is a path both files have, where the domain states a value that is not `?`, and the design states it differently, or leaves it out where leaving it out has a default.
- A `?` in the domain is the design's to give. Any value there, or a `?`, is not a departure.
- A kind that differs (the domain's part is the design's assembly) is a departure. Splitting a part is exploring, and is allowed.
- As "no other side" is (cad-core-071), none of these lines is a gap, a refusal or a change to where the design stands (ruled for this entry). Asked of a design with nothing different, the section reads `domain  proa (…): every kind here; nothing departs`.

**When the domain changes.** The domain's owner writes `domains/proa_v2.cad`. Each design keeps naming v1, as a brief keeps naming the V&S version it was written to, and three things happen:

1. Each design's check adds a line: `a later version of its domain is beside it: proa_v2.cad`. This echoes `conduct`'s "a newer build is on disk".
2. Checked `against` v2, a design is answered with the delta. For each statement of the domain, by verb and path, it says whether it reads differently, is gone or is new, and gives the design's statement at that path, or `none here`.
   - A regrouping (`hulls.main-hull` becoming `skins.main-hull`) reads as gone and new, never re-bound.
   - The designer goes through the list. Each item is changed or said to stand, and only then does the design name v2.
   - This is the ruled V&S workflow (2026-12-05 and 06; cad-core-061 and 062), applied a second time.
3. Asked of the domain, `domain` lists its designs and the version each one names.

### 7. The session: MCP

- **`conduct`, changed.** It lists the project's domains: each file under `domains/` whose product line is `:kind domain`, by name and file, with its latest version. It adds the paragraph drafted below to `DESIGNING`. It still takes nothing.
- **`domain`, new**, with `path`, and optionally `start` (a design's name). Its answer has three parts:
  - The nouns: the tree of kinds; each module with what it `:provides`; each interface with its kind, face, movement and what crosses; the clicks; the states; the bounded measures; the requirements; and what each rests on.
  - The designs made from it in the project. For each: its name, file, the domain version it names, where it stands, and its counts of left out, own and departs. Two designs with one root name are both listed and flagged as ambiguous. Neither is picked (Law 10).
  - With `start`, the text of a new design: every statement of the domain under the new root, `?` kept, `:rests-on` carried, and the product line naming the domain. The server never writes it (TOOLS: "which they never write"). The LLM writes the file.
- **`check`, changed.**
  - A domain file is answered as a domain: tree, interfaces "matched so far", structural verdicts, `?` worded "each design gives it", and no boxes.
  - A design gets the domain section from answer 6.
  - `against` also takes a domain version.
- **`vocabulary`, unchanged.** A domain's nouns are paths, not words: it brings no words, so it is not a pack (AGENTS rule 16).
- **No session state.** The server holds no "current domain". Each call names its files, and declaring the domain belongs to the conversation (Law 11's spirit: no mode flags).
- **How the nouns reach the LLM.** `conduct`'s list of domains comes before any design is spoken of. `conduct` then says to call `domain` before the first statement. Later, MCP resources (one per domain) could put the nouns in a client's context before the first turn. That is not proposed for the first build.

What `conduct` would add to `DESIGNING`:

> DOMAINS. A domain is the template for a kind of product (a proa, a lathe, an induction heater): its kinds of assembly and part, its modules and what each provides, its interfaces and how they click, its states, its measures and its requirements, with few figures or none. A design is made from one and names it (:domain). At the start, ask the designer which domain; call `domain` with its file, and say back its designs by name and where each stands; open one (check its brief) or start one: ask its name, call `domain` with start, write what it gives to briefs/<name>.cad, then fill its figures from the designer and from the design's own section of the V&S, never from another design. Use the domain's names for things. A design may leave out a kind of its domain or add its own: say so, it is not a fault. Do not edit the domain while working on a design; a change the domain needs is put to the designer, and made in a new version of it. When a later version of the domain is beside a design, work through the delta as for a V&S.

### 8. How every existing brief keeps reading exactly as it does

- No existing file has `:kind domain` or `:domain`. Both are new and optional, so every existing report is byte for byte the same. Each slice's gate holds this (answer 10).
- The frozen files are not touched: `examples/proa/proa-brief.cad`, which `examples/proa/platform.cad` brings in, and the lathe's `crates/cad-vocab/tests/toolroom-lathe-brief.cad`.
- `briefs/proa.cad` and `briefs/toolroom-lathe.cad` stay as they are until the owner chooses. No drawn design brings `briefs/proa.cad` in (a grep found only `platform.cad`'s `brief "proa-brief.cad"`).
- Making `briefs/proa.cad` the 39 ft design takes one change: `:domain` (and `:rests-on`) added to its product line. The root may stay `proa`, because matching is by path under the root whatever the root is called. Renaming it `proa-39` is optional, and costs nothing while no drawn design realises it.

### 9. What stays out of reach

The brief level is generic in its structure: tree, modules, states, connections, alternatives, statements resting on the V&S, requirements recorded. It is mechanical in its measures:

- boxes in mm with six faces;
- landings face to face;
- movement as turn or slide about x, y or z;
- limits on extents and on face-to-face measures;
- requirements judged from boxes (locked, clear by a gap, bears on);
- `:crosses` limited to `load` and `power`;
- `:offers` limited to the mate table's mechanical kinds: journal, bore, shoulder, bolt-circle, bolt-pattern, face, axis, taper, gear, dog.

Every level below the brief is mechanical only: the draughting set (sketch, feature, datum, reference, interface, assembly, drawing, library), the instruction set, `cad-lower` and the kernel.

What a non-mechanical domain **could** do:

- Name its kinds and capabilities (an induction heater's inverter, tank and coil).
- Box its parts, say its joints as interfaces of the existing kinds (a busbar as a bolt pattern with power crossing), and check that they match.
- Check enclosure envelopes and clearances.
- Record what only trials or loads can judge.
- List its designs and report departures.

What it **could not** do:

- Say a crossing other than load or power: no coolant, no signal.
- Use a joint kind that is not in the mate table: no connector, no pin header.
- State a figure in any unit but length or angle: no frequency, current, temperature or power rating as a judged limit.
- Measure anything electrical or thermal.
- Go below the brief except through its mechanical parts.

A PCB's nets and layers and a GPU's floorplan have no level below the brief at all. So "a domain is defined by anyone, with no change to the engine" holds for **nouns and structure**. It does not hold for a new joint kind, crossing, unit or measure. Each of those is a closed enum and a row of the mate table, so it is an engine change.

### 10. The build as slices

Each slice is gated by `scripts/check-step.sh` at every step and `scripts/check-item.sh` before its receipt. Every slice's tests include one golden test: every existing brief's report (the four files of answer 8, plus the corpus briefs) is byte-identical before and after.

1. **S1: a domain read and reported.**
   - Code: `crates/cad-vocab/src/pack/brief.rs` (`Kind`, product-line reading in `read_statement`, `concept`, `Shown`); `brief.dsl`, the gloss of `define`; the `check_brief` example.
   - Tests: `crates/cad-vocab/tests/brief_domain.rs`, red then green.
   - Stop if: any existing line of a report changes; or a domain needs boxes placed.
   - Touches: Law 12 and the `?` rulings (2026-12-03, 06; cad-core-056-R2); cad-core-056 (the product line).
   - Gate trap: a signature or gloss change stales Appendices F and G of the V&S, and regenerating them writes an owner file.
2. **S2: a design names its domain, and departures are reported.**
   - Code: `:domain` read on the product line (refused unless it is a relative `.cad` file, within the project, that is a domain); a new `brief/domain.rs`, the comparison by path under the root; the report section; `check_brief` and `cad-mcp` `check` reading the domain beside the design, as each reads the V&S.
   - Stop if: matching needs anything but the path (Law 10); or a design's own report needs the domain to read its own lines.
   - Touches: this entry's ruling (reported, never refused); cad-core-071 ("no other side" is not a gap, as the model for departures).
3. **S3: domain change.**
   - Code: a delta of domain statements, as `Delta` (cad-core-061 and 062); `scripts/check-brief.sh --against` sending a `.cad` file to the domain delta; the "later version beside it" line.
   - Stop if: the owner rules against versioned domain files. Then the hash pin is re-ruled first.
   - Touches: the V&S change workflow (2026-12-05 and 06).
4. **S4: the design's part of the V&S.**
   - Code: a design's product line takes `:rests-on`; the two "rests on a design's section" report lines; `--rests-on` lists by design.
   - Stop if: the owner keeps "the product rests on nothing" for designs too. Then `:details` (Open question 2).
   - Touches: cad-core-056; the owner's rule of one V&S per product. It may wait on the owner restructuring EOP-VS-PROA-001, which this slice never edits.
5. **S5: MCP.**
   - Code: `crates/cad-mcp/src/server.rs` (`conduct`'s domain list and the `DESIGNING` paragraph; the new `domain` tool; `check`'s descriptions) and `answer.rs`; the `cad-vocab` api additions, with the public-api ratchet baselines and the budget line in the same commit.
   - Stop if: the server would need to hold a current domain; or write a file; or a new report record needs to be a plain record. Naming one in AGENTS rule 14 is a ruling.
   - Touches: AGENTS rules 14 and 16; cad-core-062 and 063 (`conduct`).
6. **S6: the proa's domain written** (the owner's, or a ruled item).
   - What: `domains/proa_v1.cad` drawn from `briefs/proa.cad`, and that file made a design by its product line.
   - Stop if: the domain cannot be drawn without the 39 ft's figures. That would mean the V&S has not yet split generic from design (answer 5).

## Files

- `receipts/inbox/cad-core-078.md`: this receipt, the only change. It is not committed; it is left for the owner as the earlier entry receipts were.
- `git status` before and after also shows `.DS_Store`, `briefs/proa.cad.bak` and `substrate/.DS_Store`, untracked. They were there at the start of the session, are not this session's, and were left alone.

## Tests

No gate was run, and none applies: nothing is built. `check-step` and `check-item` were not run, so there is no stage timing table. The measurements were `scripts/check-brief.sh` runs, about 2 ms each, warm on test-release:

| Brief | Exit | Result |
|---|---|---|
| `examples/proa/proa-brief.cad` | 0 | outline; 41 statements |
| `briefs/proa.cad` | 0 | conceptual; 88 statements |
| scratch `domain-q.cad` | 0 | outline; `:locked-to` met with no figure; 16 open questions, all figures |
| scratch `proa-20.cad` | 0 | path comparison: left out `boards`, its own `rig` |
| scratch heater (as `product`) | 0 | both clicks matched so far |
| scratch `heater-domain.cad` | 1 | refused: `:kind` names a noun-kind |
| `t2`, `t3`, `t5`, `t6`, `t7` | 1 | refused: `?` for `:on`/`:offers`/`:allows`/`:kind`; defined twice; product stated once; product rests on nothing; `define` takes no `:domain` |
| `t3` without its refused line | 0 | a limit bound `?` gives open questions `none` (answer 2, point 4) |

**Cleanup:** I removed the scratch directory `/tmp/cad-core-078` (the scratch briefs and a copy of EOP-VS-PROA-001 v0.24, under 1 MB) and the `/tmp/cad078-*` report files. `target/` is kept, since `df -h ~` shows 444 GB free, above the 200 GB line. No database was touched, and no worktree was made.

## Deviations (with reasons)

1. **A grep outside the reading list.** `grep` over `examples/`, `crates/` and `briefs/` for `brief "`, to answer 8 (which drawn designs bring a brief in). It found only `examples/proa/platform.cad`.
2. **Read `scripts/check-brief.sh`'s header** to run the measurements the prompt asks for.
3. **Copied EOP-VS-PROA-001 v0.24 into the scratch directory**, so the check could test `:rests-on` sections against it. Only its headings were read, as the prompt says. For that reason the 20 ft's figures (11.2a) are shown as `?` in answer 3, not read.
4. **Ran `check-brief.sh` on the frozen 8 m brief and the live 39 ft brief.** Read-only. Their bytes are unchanged.

## Open questions

1. **The kind's name.** Is it `:kind domain` in the domain file's product place? Ruled: "the new thing is a domain"; the value's spelling is for the owner.
2. **A design's own V&S sections.** Should they be said by `:rests-on` on a design's product line, narrowing cad-core-056's refusal "the product rests on nothing" for a design only? Or by a new value, `:details "<sections>"`, which leaves that refusal whole? The receipt proposes `:rests-on`, after the module's precedent.
3. **The domain's version.** Should it be in the file name (`proa_v1.cad`, so that a change is a delta, as for the V&S)? Or pinned by content hash, which shows that it changed but not what?
4. **The V&S.** Will the owner set the 39 ft's details out as a design section, as §11 is for the 20 ft (2 "Limits", 3.1 "Initial sizes" and possibly 9)? Or should a design be allowed to name body sections as its own?
5. **A gap, which predates this item.** A limit whose bound is `?` is not listed under open questions (answer 2, point 4). Is it a fix for a later item, or left as is?

**Notes for a later session** (AGENTS rule 18):

- `check-brief` on a scratch brief outside the repository works. `:vision-and-scope` resolves relative to the brief, so copy the V&S beside it to test `:rests-on`.
- Matching by root-stripped path is the whole comparison. `awk '{s=$2; sub("^"root"([.]|$)","",s); print $1" "s}'` over the statement lines reproduced left-out and own exactly on the scratch pair.
- `?` is held for figures only (envelope, bound, `:off`, `:spaced`, `:at`, `:turned`). Faces, kinds, movement and interface kinds are refused as `?`.
- A structural `:locked-to` is judged with no box placed.
