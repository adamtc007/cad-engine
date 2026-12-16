# Receipt: cad-core-093 — ENTRY, design only: a capability's variations sit under its module

## ID

cad-core-093, entry item for reopened row T9.5. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`: "The owner on where a variation sits" (14:52 to 15:02) and "The owner on the skeleton and the main hull" (13:59). The owner's ruling of 2026-12-16: "so beam.folding or beam.fixed - i see it as a taxonomy."

Branch `main`. HEAD was b2d94b9 at the start (the ruler's commit carrying the dispatch section above it). Nothing built. One commit: this receipt, by path. **Not pushed**, as the prompt says.

## Done

**No stop condition is met.** The ruling can be met without a new word and without changing how either frozen brief reads:

- Every change below admits a form that the engine **refuses today**: an alternative under a module, an interface under a module, a module as a connection's end, a carrier with no alternative between it and its end, and a click carried at both ends.
- No accepted brief can hold any of these, so no accepted brief can read differently.
- The one slot this design leans on, `:carried-by`, already exists.

I read the code named and measured four facts on scratch briefs with the existing `target/test-release/examples/check_brief`, in `/tmp/cad093` (since removed):

1. **The trial `target/proa-trial/kit_v1.cad` is refused at line 8**, before any `connect`:
   `an alternative is an assembly's: `kit.beam` is a module`
   The `connect … kit.beam` refusal quoted in the dispatch comes after this one.
2. **`:turned ? deg` is admitted today.** It is an open question: "`p.hinge`: how far it is turned is `?` when folded (`:turned`)". So "the joint turned `? deg` when folded" needs nothing.
3. **A carrier with no alternative between it and its end is refused today.** The case is the spine carrying the main hull's side of `beam-root`:
   `` `p.main-hull.main-hull.spine` lies inside neither end of `p.beam-root` that is an assembly, in one of its alternatives: … ``
4. **A click carried at both ends is refused today:**
   `` `p.beam-root` is carried at one end, and `p.beam.beam.fixed.bar` carries it at the other ``
   This is the case where the beam's side is carried by a variation's part and the hull's side by the spine.

**What the reading of the code found.** The concept layer never asks what kind a variation's parent is. Each of these groups alternatives by `parent_of(alternative)` and calls that parent "the assembly":

- `boxes::combinations`
- `Concept::states`, `carries`, `differing` and `not_carried`
- the carrier records built in `concept()` (brief.rs ~2300)
- `Connection::carried`
- `domain::taken` and its three belonging tests

So the ruling is mostly a matter of what the **check** admits: `node()`, `connection()`, `carrier()` / `alternative_of()` and the text of `choice()`. Three things outside the check change: a carrier with no alternative, a click carried at both ends, and one line of `nouns`.

### 1. A variation directly under a module

**The form, as written.** These are the beam lines of the proa's domain that the owner's words call for. This is for illustration only; `domains/proa_v2.cad` is the design conversation's to write.

```
define  proa.beam :kind module :provides "joins the ama to the main hull" :rests-on "20, 23.3"
define  proa.beam.beam-root :kind interface :crosses load :rests-on "20, 23.3"
define  proa.beam.ama-root  :kind interface :crosses load :rests-on "20, 23.3"
connect proa.beam.beam-root :to proa.main-hull.main-hull.beam-root :as beam-root :rests-on "20, 23.3"
connect proa.ama.ama.ama-root :to proa.beam.ama-root :as ama-root :rests-on "20, 23.3"
connect proa.rig.mast :to proa.beam :as ama-side-shrouds :rests-on "23.4, 24"
\ fixed: one part carrying both roots; no positions
define  proa.beam.fixed :kind alternative :rests-on "23.3"
define  proa.beam.fixed.beam :kind part :envelope ? ? ? :rests-on "23.3"
connect proa.beam-root :carried-by proa.beam.fixed.beam :on front
connect proa.ama-root :carried-by proa.beam.fixed.beam :on back
connect proa.ama-side-shrouds :carried-by proa.beam.fixed.beam
\ folding: the pod beam carries the beam's root, the ama beam the ama's
define  proa.beam.folding :kind alternative :rests-on "27.8"
define  proa.beam.folding.deployed :kind state :rests-on "27.8"
define  proa.beam.folding.folded   :kind state :rests-on "27.8"
define  proa.beam.folding.pod-beam :kind part :envelope ? ? ? :rests-on "27.8"
define  proa.beam.folding.ama-beam :kind part :envelope ? ? ? :rests-on "27.8"
connect proa.beam-root :carried-by proa.beam.folding.pod-beam :on front
connect proa.ama-root :carried-by proa.beam.folding.ama-beam :on back
connect proa.ama-side-shrouds :carried-by proa.beam.folding.ama-beam
connect proa.beam.folding.ama-beam :to proa.beam.folding.pod-beam :as fold :on back :from front
connect proa.fold :turned ? deg :about x :on top :from bottom :when folded
limit   proa.external-envelope.width :at-most ? mm :when folded :rests-on "26, 27.8"
```

A design takes one variation with `choose proa-20.beam.folding :because "…"`.

**What the engine would print.**

- The tree shows `beam  module`, with `beam-root` and `ama-root` (interface) and the two alternatives under it. `folding` has its two states under it, as positions.
- `nouns`:
  ```
  variations
    proa.beam: each design chooses one
      fixed  no positions
      folding  positions deployed, folded
  ```
- In a domain, under "each design gives it":
  `` `proa.beam`: which variation, each design chooses it (proa.beam.fixed; proa.beam.folding) ``
- In a design that has not chosen, under open questions:
  `` `proa-20.beam`: which alternative is not chosen yet, a private choice (…) ``
- In a design that chose fixed, the width limit reads under "not judged":
  `limit proa-20.external-envelope.width … : held only with proa-20.beam.folding; this design takes proa-20.beam.fixed`

**What changes in the kind and parent checks** (`node()` in `brief.rs`):

- **An alternative** may sit under a module as well as under an assembly. The refusal becomes:
  `an alternative is a capability's or an assembly's: `{parent}` is {kind}`
  (today: "an alternative is an assembly's: …").
- **An interface** may sit under a module: the capability's joint, its public side. The refusal becomes:
  `an interface is a part's, an assembly's or a capability's: …`
- **A state under an alternative**: no change in logic. The refusal's example path becomes the new form, `` `{p}.beam.folding.folded` ``.
- **Unchanged:**
  - a module is the product's, one name under it, and holds no module;
  - an alternative, a state and a module are not boxes (`:off` and `:envelope` refused);
  - nothing sits under an interface or a state.
- **Common parts.** A module that holds variations may still hold parts and assemblies that are not alternatives. These are common to every variation, as an assembly's are today: `node()` already lets an assembly or a part sit under anything but an interface or a state.

**`choice()`.** No change in logic: it finds the parent by path. Only its refusal is worded by the parent's kind:

- for a module: `` `{parent}` has `{other}` chosen already: one variation is chosen under a capability ``
- for an assembly: unchanged, byte for byte.

**What `Concept::states`, `combinations` and `taken` need:**

- **Logic: none.** All three find the parent by `parent_of` and never ask its kind.
  - `Concept::states` finds a position by its parent being an alternative. A shared last name is now named by a shorter path, `:when beam.folding.folded`.
  - `combinations` groups by parent. Its `c.domain` branch takes each variation alone, with the alternatives above it, as built in 092.
  - `taken` keys by `under_root(parent_of(alt))`. That is `beam` instead of `beam.beam`, so its lines read `chose      folds.beam.folding, the domain's variation of folds.beam`.
- **Wording: one line.** `domain::variations` (the `nouns` section) writes `, of {module}` after the parent. Where the parent **is** the module, that reads `proa.beam, of beam`, so the suffix is left out in that case. An assembly's line keeps it, byte for byte.
- **Tests: they are what is needed** (slice S4): the same five designs against the new kit, byte for byte.

### 2. Where the capability's joints live: one form

**The form.** A capability's joint, like an assembly's today, is written once, on the capability: a connection made to the module, or an interface under it clicked to its other side. A line on the connection's path, `:carried-by <part>`, says privately which part carries it. That part lies inside the end it carries:

- through the variation directly under that end, where the end has variations: each variation carries it on a part of its own (case a);
- or directly, where the end has none: one part carries it (case b).

`:carried-by` is today's slot. Three things widen:

1. **The end may be a module**, not only an assembly.
2. **A carrier needs no alternative between it and its end.** Where there is none, the end itself carries it, in every arrangement in which the part is included.
3. **A click may be carried at both ends**, each end by a part inside it, each carrier saying `:on` and `:at` for its own side (never `:from`, as today).

   A **plain connection** stays carried at one end only. Its landing (`:on` the part it goes to, `:from` the part it comes from) is one line and cannot be split between two carriers. The refusal "carried at one end, and … carries it at the other" stays for it.

**Once per end.** An end is carried once per arrangement and state. Two carriers of the same end are refused unless they lie in two alternatives of one parent (`in_two_alternatives`, as built) or hold in different states. Today's rule ("an alternative carries a connection on one part") is the special case of this.

**(a) The beam's roots**, the capability's, carried by a part of the variation taken: the lines under 1.

**(b) The main hull's interface carried by an inner part.** The domain keeps `proa.main-hull.main-hull.beam-root` where it is. A design whose main hull is spine-first writes:

```
define  proa-20.main-hull.main-hull :kind assembly
define  proa-20.main-hull.main-hull.spine :kind part :envelope 7200 mm 300 mm 400 mm
define  proa-20.main-hull.main-hull.beam-root :kind interface :crosses load
connect proa-20.beam-root :carried-by proa-20.main-hull.main-hull.spine :on back :at ? ?
connect proa-20.beam-root :carried-by proa-20.beam.folding.pod-beam :on front
```

That is one click, `beam-root`, carried at its hull end by the spine (no alternative) and at its beam end by the pod beam (the variation taken).

**What `connect … :as beam-root` joins when an end is a capability's.**

- On the board, it joins the capability's public side to the other end, and nothing more.
- In each arrangement, `Connection::carried` puts in the carrier of the variation taken. The same happens for each carried end of a click.
- Where the variation taken carries nothing, the joint places nothing and reads today's line: `` `kit.beam.fixed` does not carry it ``. The variation is listed by `not_carried`, as an assembly's alternative is today.
- Where the end has no variations and no part inside it carries the joint, the joint places nothing. It is listed under open questions: `` `kit.beam-root`: no part inside `kit.beam` carries it yet ``. It is incomplete, not wrong (Law 12).
- **The end must cross the capability.** A connection from a module to a node inside that module is refused:
  `` `connect` joins a capability to what lies outside it, and `cart.body.frame` lies inside `cart.body`: a capability's public side is what crosses it ``

**What the match check compares.** Nothing new. It compares the two interfaces as declared: kind by the mate table, what crosses, the movement each permits, how many in all, and the footprint as each stands after the click. A carried side stands on its carrier's face, at its `:at`, and is counted once per copy of the carrier part, as an assembly's interface carried by an alternative is today (cad-core-071). The carrier's name is never compared: "public connection, private parts".

**What a design prints when the variation it takes carries the joint on a differently named part.** The joint does not depart: its ends and its public lines are the domain's, and the carrier line is private. The differently named part reads as a renamed part reads today, one left out and one its own. Against the kit under 5, a design that chose `fixed` and calls the bar `spar`:

```
domain  kit (../domains/kit_v1.cad): 9 of its 10 kinds here, 1 left out, 1 this design's own, 0 depart
  chose      renamed.beam.fixed, the domain's variation of renamed.beam
  left out   renamed.beam.fixed.bar: the domain's; this design has none
  its own    renamed.beam.fixed.spar
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
```

Case (b) reads the same way. The spine is the design's own, and the domain's `main-hull.main-hull.beam-root` and the click `beam-root` are here and do not depart. That is what clears 13:59's "two of the domain's interfaces read left out and their joints depart". One caveat: `domains/proa_v1.cad` states `main-hull.main-hull` as a **part**. A design that makes it an assembly departs once, "the domain's is a part; here, an assembly". The owner called the main hull "a generic proa domain assembly", so proa_v2 would say `:kind assembly` (open question 2).

**Set aside, and why:**

1. **The interface on each variation's own part, a click per variation.** The root would be the variation's, not the capability's, against the ruling. The hull's side would take one click per variation, and a design's own variation would read the domain's root as left out. It does not serve (b) at all.
2. **An implied assembly under the module**, reading `proa.beam.folding` as `proa.beam.<beam>.folding`. The printed paths would differ from the written ones, and a node would exist that no line defines (Law 10, Law 1).
3. **A slot naming the load path on the interface's `define`** (`:inside`, `:through`). That is a new word, a stop condition. One `define` line also cannot say a carrier that differs by variation.
4. **The domain re-homing the hull's interfaces onto the spine.** The domain would then state an implementation ("the domain states the need; a design chooses the implementation"), and every design not built spine-first would depart.
5. **Clicks only, no plain connection to a module.** This would force the kit (plain connections) and the shrouds ("a wire has no face") into interfaces. The carrier line is the same for both, so admitting both costs nothing.

### 3. An alternative under an assembly: kept beside the new form

**Kept.** Both frozen briefs use it, and today's designs use it for `proa.foils.form.wing`:

- `examples/proa/proa-brief.cad`: `proa.beams.main-beam.one-piece` / `.twin-jointed`, carried sockets;
- `crates/cad-vocab/tests/toolroom-lathe-brief.cad`: `articulated-holder.single-tilt` / `.two-plane`, carried `carrier-seat`, the assembly directly under the product with no module.

Replacing the old form would change how they read, which is a stop condition. The machinery is one and the same; only the parent differs.

What each means to a reader:

- **`proa.beam.folding`, a variation under a capability:** one way the whole capability is provided, its parts, positions and limits its own. The capability's joints are carried by a part of it, and a design takes one.
- **`proa.foils.form.wing`, an alternative under an assembly:** one way to make one thing inside a capability. The rest of the capability is common, and the assembly's joints are carried by a part of it.

**cad-core-091 and 092's tests and fixtures.**

- `KIT` in `crates/cad-vocab/tests/brief_variations.rs` (22 tests) and the kit in `crates/cad-mcp/tests/stdio.rs` (~line 2698) stay in the assembly form. They become the regression proof that the old form reads byte for byte. They are not rewritten.
- One assertion changes text: `brief_variations.rs:119`, the state refusal's example path (`kit.beam.beam.folding.folded` → `kit.beam.folding.folded`).
- `brief_variations.rs:913` and `stdio.rs:2746` (`kit.beam.beam, of beam`) are unchanged: their parent is an assembly.
- The new form gets its own fixture, `KIT2` (answer 5), and its own test file (S1).
- Other existing assertions that change, all on refusals of forms that become admitted or reworded:

  | Test | Today | After |
  | --- | --- | --- |
  | `conceptual_brief.rs:231` | "an alternative is an assembly's: …" | "… a capability's or an assembly's: …" |
  | `conceptual_brief.rs:1899`, `:1903` | "a module has no connections of its own" | the crossing refusal under 2; still refused |
  | `brief_interfaces.rs:139` | `kit.rig.seat` refused | admitted; the case moves to an "admitted" assertion |

- `conceptual_brief.rs:1471` keeps its substring. The widened text begins "`rig.base` lies inside neither end of `rig.arm-socket` that is an assembly or a capability: …", and `rig.base` **is** an end, not inside one, so it is still refused.
- `conceptual_brief.rs:235` (`choose` under an assembly) is unchanged.

### 4. The module shape ruled 2026-12-03 (cad-core-055)

**Holds:**

- one name under the product, never nested;
- no box (`:off` and `:envelope` refused);
- `:provides` is prose the engine carries and does not read;
- every part inside it is private;
- **its public side is what crosses it**: now checked, since a connection from a module to a node inside it is refused.

**Changes:**

- **"no connections of its own" is lifted.** A module may be a connection's end and may hold interfaces, its public side. Each is carried privately by a part inside it. This is the owner's "public connection, private parts", moved from the capability's one assembly up to the capability.
- **A module may hold alternatives directly**, its variations (the ruling), beside any common parts and assemblies.
- The gloss's `;` note on `define` for modules, and the `connect` note "a connection to an assembly is written once, to it", gain "or to a capability".

### 5. The kit of cad-core-091 in the new form, and the five designs of 092

The rewrite is mechanical: `kit.beam.beam` becomes `kit.beam`, and the line `define kit.beam.beam :kind assembly` goes. `made(name)` and `without` work on it unchanged.

```
define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides "floats the crew"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.float :kind module :provides "steadies the hull"
define kit.float.float :kind part :envelope ? ? ?
define kit.beam :kind module :provides "joins the float to the hull"
connect kit.beam :to kit.hull.hull :as beam-root
connect kit.float.float :to kit.beam :as float-root
define kit.beam.fixed :kind alternative
define kit.beam.fixed.bar :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.fixed.bar :on back :from front
connect kit.float-root :carried-by kit.beam.fixed.bar :on bottom :from top :at ? ?
define kit.beam.folding :kind alternative
define kit.beam.folding.deployed :kind state
define kit.beam.folding.folded :kind state
define kit.beam.folding.inner :kind part :envelope ? ? ?
define kit.beam.folding.outer :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.folding.inner :on back :from front
connect kit.float-root :carried-by kit.beam.folding.outer :on bottom :from top :at ? ?
connect kit.beam.folding.outer :to kit.beam.folding.inner :as hinge :on back :from front
connect kit.hinge :turned 180 deg :about x :on top :from bottom :when folded
limit   kit.external-envelope.width :at-most ? mm :when folded
require kit.float.float :locked-to kit.hull.hull :when sailing
```

**Kinds:**

- **Common, 8:** sailing, hull, hull.hull, float, float.float, beam, and the connections beam-root and float-root.
- **Fixed, 2:** fixed, bar.
- **Folding, 6:** folding, deployed, folded, inner, outer, and the connection hinge.

**The expected domain sections** (`beside_kit`, the domain file `../domains/kit_v1.cad`):

**Chose folding** (`choose folds.beam.folding …`, with fixed kept; the same with `without(…, ["beam.fixed"])`):
```
domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      folds.beam.folding, the domain's variation of folds.beam
```
`designs`: `folds  boats/b.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 0 depart`

**Chose fixed** (with folding kept; the same with `without(…, ["beam.folding", "hinge", ":when folded"])`):
```
domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  chose      fixed.beam.fixed, the domain's variation of fixed.beam
```
`designs`: `outline; 0 left out, 0 its own, 0 depart`

**Chose none** (the start text as given):
```
domain  kit (../domains/kit_v1.cad): every kind here; nothing departs
  not chosen neither.beam: the domain's 2 variations (fixed, folding) are here, each compared
```
Its open question: `` `neither.beam`: which alternative is not chosen yet, a private choice (neither.beam.fixed; neither.beam.folding) ``

**Its own variation** (`without(…, ["beam.fixed", "beam.folding", "hinge", ":when folded"])`, plus `own.beam.telescopic` with part `tube` carrying both roots, chosen):
```
domain  kit (../domains/kit_v1.cad): 8 of its 8 kinds here, 0 left out, 2 this design's own, 0 depart
  chose      own.beam.telescopic, this design's own variation of own.beam
  its own    own.beam.telescopic, own.beam.telescopic.tube
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
```
`designs`: `outline; 0 left out, 2 its own, 0 depart`

**Silent** (`without(…, ["beam.fixed", "beam.folding", "beam-root", "float-root", "hinge", ":when folded"])`: the module stands with nothing under it):
```
domain  kit (../domains/kit_v1.cad): 6 of its 8 kinds here, 2 left out, 0 this design's own, 0 depart
  left out   silent.beam-root, silent.float-root: the domain's; this design has none
  variations silent.beam: the domain's 2 (fixed, folding); this design has none of them
  limits and requirements: 1 of its 1 here, 0 left out, 0 this design's own
```
`designs`: `outline; 2 left out, 0 its own, 0 depart`

092's silent design left out 3 (`beam.beam` too). Here the capability's one assembly no longer exists, so it is 2.

**The kit's `nouns`:**
```
variations
  kit.beam: each design chooses one
    fixed  no positions
    folding  positions deployed, folded
rests on
```

### 6. Slices for the build

Each slice is committed `&&`-gated on `scripts/check-step.sh --paths …`, with the test files named one by one (AGENTS 20h). `scripts/check-item.sh` runs once before the receipt. The new test file is `crates/cad-vocab/tests/brief_capabilities.rs`, holding `KIT2` and the proa beam of answer 1 as fixtures.

| | What | Code | Tests (red first) | Rulings touched |
| --- | --- | --- | --- | --- |
| S1 | The checks: an alternative and an interface under a module; a module as a connection's end, crossing it only; the reworded refusals; `choice()`'s refusal by the parent's kind | `brief.rs` `node()`, `connection()`, `choice()` | `brief_capabilities.rs`: the trial refused at line 8 today, then `KIT2` and the proa beam check with no problem; the crossing refusal; `conceptual_brief.rs` 231, 1899, 1903 and `brief_interfaces.rs` 139 changed as listed under 3; `brief_variations.rs:119` | cad-core-055 (module shape), the owner's ruling of 2026-12-16 |
| S2 | The carrier widened: a module end; a part with no alternative between it and its end, carried by the end itself; a click carried at both ends, each by a part inside it; once per end per arrangement and state | `brief.rs` `carrier()`, `alternative_of()` (becomes "the carrier's holder"); `concept()` carrier records (`Carrier::alternative` becomes `Option`); `Connection::carried`; `carries`, `not_carried`, `differing` | `brief_capabilities.rs`: the spine case (b) and pod beam (a) as one click; a plain connection still refused at both ends; two carriers of one end in one arrangement refused; `conceptual_brief.rs:1471` still green unchanged | cad-core-054-R1 (carried at one end), cad-core-071 |
| S3 | Arrangements: a module end replaced by its carrier; an uncarried module joint places nothing and is an open question; positions per variation under a module (no logic change: proof) | `brief/boxes.rs` (where `carried` is used); `brief.rs` questions | `brief_capabilities.rs`: `KIT2`'s arrangements, one per variation, folding's two positions; `fixed` not judged in `folded` with the shortened path; the boxes of the beam per variation | cad-core-091 (positions), cad-core-092 (domain each alone) |
| S4 | Comparison and `nouns`: no logic change in `taken` (proof); `variations()` drops `, of {module}` where the parent is the module | `brief/domain.rs` `variations()` | `brief_capabilities.rs`: the five designs and `renamed` byte for byte (answer 5 and answer 2); `crates/cad-mcp/tests/stdio.rs`: one test, `nouns` of `KIT2` | cad-core-092 |
| S5 | Glosses: `define` (the `;` notes on variations and modules, the `:gloss`), `connect` (the carried note and `:gloss`), `choose`, `limit`; the `domain` tool's description; Appendix F regenerated; G checked, since no signature changes (AGENTS 20a: regenerate both if one does) | `pack/brief.dsl`, `crates/cad-mcp/src/server.rs`, `scripts/lexicon-appendix.py`, `scripts/coverage-appendix.py` | `brief_words.rs` as it stands; appendix `--check` | rule 13 (appendices in place) |

**What could break:**

- **Every site that compares `Carrier::alternative`** once it is an `Option`. The compiler finds them; `carries` and `not_carried` are the subtle ones, because a carrier with no alternative carries in **every** arrangement that includes its part.
- **`clicked()`'s "one other side in a state and arrangement"** where a module's side meets the hull's side from two variations. It is covered by `in_two_alternatives`, which reads the variation's parent without asking its kind.
- **`realise.rs`**: a drawn design realising a path under a module's variation, and a carried end of a click. Its paths are found by name, so the expected change is none; the test is a drawn design realising `kit.beam.folding.inner`.
- **`sides_of` / the module's public side.** A connection made to the module itself is already counted as the module's (`module_of(module) == module`). The listing must not list it twice where a carrier inside is also the module's.
- **The `--against` domain delta (cad-core-080).** A design moving from `beam.beam.folding` to `beam.folding` reads as gone and new, never re-bound. That is meant (Law 10), and it will be loud on the proa designs when they move to v2.

**Stop conditions I would set:**

- either frozen brief's report changes by one byte (`a_brief_naming_no_domain_is_printed_as_before`, and `toolroom-lathe-brief.cad` and `examples/proa/proa-brief.cad` printed before and after);
- either proa design's `check_brief` output, from `git show HEAD:` copies, differs from a HEAD build (they use only the assembly form);
- any corpus fact differs;
- an existing test's assertion has to change beyond the six lines listed under 3;
- a slice needs a slot or word not in the lexicon;
- `realise` cannot match a path under a module's variation without a new ruling.

### 7. The two questions held from cad-core-092

1. **A domain's summary line** ("N alternatives not chosen behind them, private"). This falls in **S4**, where a domain's other lines are worded. It is independent of the new form and is built only if ruled. My proposed line:
   `domain  outline: every connection fixed; 2 variations, each design's to choose (kit.beam.fixed; kit.beam.folding)`
2. **A requirement through another capability reading "not yet testable" in a domain.** This falls in **S3**, the arrangements. The new form makes it more likely: a capability's joints are now carried only by its variations, so in an arrangement that takes another capability's variation alone, this capability's joints place nothing. My proposal, if ruled: in a domain's arrangement, a requirement whose way runs through a capability with no variation taken in that arrangement reads one line, not "not yet testable":
   `` each design's: its way runs through `kit.beam`, whose variation each design chooses ``
   Not built unless ruled.

## Files

- `receipts/inbox/cad-core-093.md`: new; the only file written in the repository.
- **Read:**
  - `AGENTS.md` (rules 14, 16, 18, 20);
  - the two dispatch sections named;
  - receipts cad-core-090 (answers 1, 4, 5, and the rest for context) and cad-core-092 (Notes, and the five sections);
  - `crates/cad-vocab/src/brief.rs`: `node()`, `connection()`, `clicked()`, `carrier()`, `alternative_of()`, `choice()`, `state_declared()`, `Concept::states`, `carries`, `differing`, `not_carried`, `module_of`, `sides_of`, the carrier records in `concept()`, `Connection::carried`, the domain/design question lines;
  - `brief/boxes.rs` `combinations`;
  - `brief/domain.rs` `Taken`, `taken`, `kept`, `connection_departs`, `Section`'s `Display`, `variations`;
  - `pack/brief.dsl`: the `define`, `connect`, `choose` and `limit` entries;
  - `target/proa-trial/kit_v1.cad`.
- **Read beyond the list** (Deviations 1).

## Tests

None run, nothing built, no gate run (entry item). `target/test-release/examples/check_brief`, already built (14:13), was run directly on four scratch briefs in `/tmp/cad093`, a git-initialised scratch directory outside the repository, for the four measurements under Done. `cargo` was not invoked.

## Deviations (with reasons)

1. **Read beyond the prompt's list:**
   - `KIT`, `made`, `without`, `beside_kit` and the five design tests in `crates/cad-vocab/tests/brief_variations.rs`: answer 5 asks for "the kit of cad-core-091" and "the same five designs", which live there, not in the 092 receipt.
   - a grep over the tests for the refusal texts the design changes, and the `RIG` fixture and the carrier refusal list in `conceptual_brief.rs`: to say under 3 which assertions change.
   - `brief_domain.rs` around `a_brief_naming_no_domain_is_printed_as_before`: to find which two briefs are frozen.
   - a grep of `examples/proa/proa-brief.cad`, `toolroom-lathe-brief.cad`, `briefs/proa*.cad` (HEAD) and `domains/proa_v1.cad` for alternatives, modules and carriers: to show the old form is in use and must stay.
   - `scripts/check-brief.sh`: to run the existing binary without `cargo`.
   - None of these was written.
2. **Ran the existing `check_brief` binary on scratch briefs.** The prompt forbids running a gate, and this is no gate. It confirmed the refusal texts and the `? deg` admission that the design rests on. Nothing in the repository was built or written.
3. **The kit's "silent" design reads 2 left out, not 092's 3.** This is not a change to the rule: the capability's one assembly no longer exists in the new form.

## Open questions

1. **A click carried at both ends** is the one widening of cad-core-054-R1's "carried at one end" (S2). It is needed for 13:59 and the beam's root together. Ruled with the item, or held?
2. **The main hull in proa_v2: `:kind assembly` or `:kind part`.** The owner's words are "a generic proa domain assembly", and v1 says part. As a part, every spine-first design departs once ("the domain's is a part; here, an assembly"). This is the design conversation's to write; noted so the domain is written with it in mind.
3. **An uncarried capability joint with no variations** (S3): an open question and not placed, as proposed, or refused at check?
4. **The two 092 questions** (answer 7): ruled for S4 and S3, or left held?

**Notes for a later session** (AGENTS rule 18):

- The concept layer groups alternatives by `parent_of` and never asks the parent's kind. The work is in the check functions of `brief.rs` (`node`, `connection`, `carrier` / `alternative_of`, `choice`) and the `Carrier` record. Read those first.
- `target/test-release/examples/check_brief` can be run directly on a scratch brief in a `git init`ed `/tmp` directory, with no `cargo`: seconds, no build. Check its time against the last commit to `crates/cad-vocab/src`.
- The frozen briefs are `crates/cad-vocab/tests/toolroom-lathe-brief.cad` and `examples/proa/proa-brief.cad` (`brief_domain.rs`, `a_brief_naming_no_domain_is_printed_as_before`). Both use alternatives under assemblies with `:carried-by`.
- `:turned ? deg` is already admitted; it is an open question, not a refusal.

## R/T

4 open questions raised · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

`/tmp/cad093` removed (four scratch briefs, a few KB). No `target/` cleaned: nothing was built, and 441 GB is free. No database touched. No worktree made.
