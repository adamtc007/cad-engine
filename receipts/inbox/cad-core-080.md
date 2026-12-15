# cad-core-080 — receipt

## ID

cad-core-080. A domain's change, and a design's own part of the V&S (2 of 3; T9.3; dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-078" and "Rulings on cad-core-079"). The design comes from receipt cad-core-078 (answers 5 and 6, slices S3 and S4 of answer 10) and from receipt cad-core-079's notes for a later session. Built in four slice commits, `a38555d`, `8f686eb`, `765209c` and `03c353f`, plus this receipt's commit. Each slice's check-step passed. `scripts/check-item.sh` passed once on this item's own run, in 128 s. Pushed to `origin main` after the receipt's commit (AGENTS rule 19).

## Done

1. **A domain lists its measures and limits** (slice 1, item 1). A domain's report has a new section, `measures and limits`, after `tree`. It lists each measure the domain defines or limits, in the order first written:
   - with what it is: the box round every instance and its axis, or `from <side> to <side>`;
   - under it, each limit on it: `at most|at least <figure> mm[ when <state>]`, or `… ? mm …: each design gives it` where the bound is `?`;
   - `no limit` where a defined measure has none.

   A design's report has no such section.
2. **Limits and requirements compared, as kinds are** (slice 1, item 2).
   - **How they match.** A limit is matched by its verb and its measure's path under the root. A requirement is matched by its verb and its subject's path under the root.
   - **How they are reported.** The domain section has one more line, `limits and requirements: <here> of its <n> here, <left out> left out, <own> this design's own`. Under it come a `left out` line and an `its own` line, each item named by its verb and the design's path.
   - **When a path departs.** All the statements at one verb and path are compared. A path departs when one of the domain's statements there has no like among the design's, or one of the design's has none among the domain's. The line gives both values: `the domain's requires …; here, …`, `the domain's is at most 2500 mm when folded; here, at most 2600 mm when folded`, or `…; here, none like it`.
   - **What is compared.** A limit: its state, its bound and its figure. A requirement: its conditions (`:locked-to`, `:clear-of` with `:by`, `:bears-on`), each with its node's path under the root; its `:needs`; and its state. A `?` in the domain is the design's to give. Prose (`:says`, `:provides`, `:chosen`, `:rests-on`) is still not compared.
   - **Departures are counted by path**, across kinds and statements: a path that departs on two lines counts once (rulings on cad-core-079, question 5).
   - The short form, `every kind here; nothing departs`, now also needs no limit or requirement left out, of its own or departing.
3. **A requirement's `:by ?`** (slice 1, item 3). In a design it is an open question: "`<subject>`: the gap it keeps clear of `<node>` by is `?`[ when <state>] (`:by`)". In a domain it is listed under "each design gives it". None of the four existing briefs has `:by ?`, so item 3 was not left out.
4. **A drawn design that brings a domain in is refused** (slice 1, item 4). `brief "<file>"` naming a domain is refused at the file's token with C0097: "`<name>` is a domain: a drawn design realises a design made from it, not the domain (`define <name> :kind product :domain \"…\"`)". A design made from a domain is brought in as any brief is.
5. **A domain's change** (slice 2, item 5).
   - **The delta.** `api::brief::domain_delta(design, named, against, against_path)` answers a design checked against another version of its domain. It works statement by statement, by verb and path under the root. A connection's lines go under the connection's path (`:as`), and the product's own line under the root. Each statement that reads differently (`was`, `is`), is gone (`was`) or is new (`is`) is listed with the design's statements at that path (`here`), or `here  none here`. Then come how many read the same, and the line "each is changed or said to stand; only then does the design name <the version given>". Two versions are compared by their words, with each path taken under its root.
   - **Regrouping.** A regrouping reads as gone and new, never re-bound: the float moved from `beams` to `hulls` is `define beams.float` gone and `define hulls.float` new.
   - **The later version.** `api::brief::later_version(named, beside)` finds the latest `<name>_v<n>.cad` among the files beside the domain a design names. `printed_beside_later(report, vs, domain, later)` adds one line to the domain section, `a later version of its domain is beside it: <path>`. `printed_beside` is `printed_beside_later(…, None)`.
   - **Who uses them.** The `check_brief` example uses both. `scripts/check-brief.sh <design> --against <domain.cad>` goes to the domain delta, a drawn design included (it is answered "no delta: … ask it of the brief"). cad-mcp's `check` passes a `.cad` `against` through to the domain delta (`answer::domain_delta_of`). It reads the named domain as it does for the report (`domain_of`), and answers "no delta … not found beside it" where that domain was not read.
6. **A design's own part of the V&S** (slice 3, item 6).
   - **What it takes.** A design's product line, one that names its domain, takes `:rests-on "<sections>"`. It is reported after `sources` as `its own part of the V&S  <sections>`, and checked against the V&S's numbered headings as any section rested on is. A section the V&S lacks is an open question at the product's line.
   - **The refusal.** A product with no domain, and a domain, keep "the product rests on nothing: it is its V&S; its statements say what they rest on". So does `:chosen` on any product line.
   - **Reported, never refused.** Each statement of the domain resting on a section the design names as its own, or on one under it: `on its own  line <n> of the domain rests on <s>, this design's own part of the V&S (<own>): <statement>`, in the domain section.
7. **define's gloss** (slice 4, item 7). The gloss adds "and its own part of the V&S (:rests-on)" to the design's product line. Its notes now say what this item built, and its `?` note lists `:by ? mm`. `scripts/lexicon-appendix.py` regenerated Appendix F in place (define's row only). `scripts/coverage-appendix.py`: Appendix G was current, since no signature changed. Both `--check` pass. No prose of the V&S was touched.

**Stop conditions: none met.**

- **The four existing briefs read byte for byte as before.** Their reports were captured before the first edit (`examples/proa/proa-brief.cad` and `crates/cad-vocab/tests/toolroom-lathe-brief.cad`, the two frozen; `briefs/proa.cad` and `briefs/toolroom-lathe.cad`) and compared after every slice: identical each time. The test `a_brief_naming_no_domain_is_printed_as_before` still holds `printed_beside` to `printed` for all four.
- **`examples/proa/platform.cad`'s verdicts are unchanged.** `proa_platform.rs` and `proa_brief.rs` pass in check-all, and conformance is 0 differ.
- **Matching used verb and path only.**
- **0 facts differ in any corpus:** t6 53, toolroom 49 and proa 18 examples, 0 differ from 1.1.4.

### The kit domain's report (`KIT`, tests/brief_domain.rs; `scripts/check-brief.sh domains/kit_v1.cad`)

```
modules
  hulls  provides "floats and carries the crew"
    public   kit.seat, to beams
  beams  provides "holds the float at its width"
    public   kit.seat, to hulls
    private  kit.float-mount
tree
  kit  domain
    sailing  state
    folding  state
    folded  state
    hulls  module
      hull  part, envelope ? ? ?
        seat  interface, offers face, on its top at ? ?, crosses load
    beams  module
      beam  part, envelope ? ? ?
        socket  interface, offers face, on its bottom, crosses load
      float  part, envelope ? ? ?
measures and limits
  kit.external-envelope.width  the box round every instance, across y
    at most ? mm when folded: each design gives it
connections
  fixed       kit.seat, kit.beams.beam.socket to kit.hulls.hull.seat: rigid in every state
              matched so far: face on face, 1 to 1, rigid, load crosses; open: the size of `kit.beams.beam.socket` is not said
  fixed       kit.float-mount, kit.beams.float to kit.beams.beam: rigid in every state, on its bottom from the top at 0 mm 0 mm
domain  outline: each design made from it gives its figures
sources  of 14 statements, 0 rest on the V&S, 0 hold something chosen, 14 say neither
requirements, sailing
  met               require kit.beams.float :locked-to kit.hulls.hull :when sailing: nothing between them is free to move in this state
each design gives it
  `kit.hulls.hull`: its envelope's length, width and height are `?`
  `kit.beams.beam`: its envelope's length, width and height are `?`
  `kit.beams.float`: its envelope's length, width and height are `?`
  `kit.hulls.hull.seat`: where it sits on its part's top is `?` along x and y (`:at`)
  `kit.external-envelope.width`: its bound is `?` when folded (`:at-most`)
open questions
  none
```

### Each design against v2 (`KIT_V2`: the float moved from `beams` to `hulls`, a requirement added, the seat's movement changed)

The raft (`RAFT`), `scripts/check-brief.sh briefs/raft.cad --against domains/kit_v2.cad`:

```
delta  ../domains/kit_v1.cad, the domain the design names, against domains/kit_v2.cad
statements  2 read differently, 2 gone, 3 new, 11 read the same
reads differently
  define hulls.hull.seat
    was   define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load
    is    define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load :allows turn :about z
    here  define raft.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
  connect float-mount
    was   connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top
    is    connect kit.hulls.float :to kit.beams.beam :as float-mount :on bottom :from top
    here  connect raft.beams.float :to raft.beams.beam :as float-mount :on bottom :from top
    here  connect raft.float-mount :allows turn :about y :when folding
gone
  define beams.float
    was   define kit.beams.float :kind part :envelope ? ? ?
    here  define raft.beams.float :kind part :envelope 3000 mm 400 mm 400 mm
  require beams.float
    was   require kit.beams.float :locked-to kit.hulls.hull :when sailing
    here  require raft.beams.float :locked-to raft.hulls.hull :when sailing
new
  define hulls.float
    is    define kit.hulls.float :kind part :envelope ? ? ?
    here  none here
  require hulls.float
    is    require kit.hulls.float :locked-to kit.hulls.hull :when sailing
    here  none here
  require hulls.hull
    is    require kit.hulls.hull :needs trials :says "it floats level with two aboard"
    here  none here
reads the same
  11 statements: the design's at them stand
each is changed or said to stand; only then does the design name domains/kit_v2.cad
```

The boat (`BOAT`, which left the beams out):

```
delta  ../domains/kit_v1.cad, the domain the design names, against domains/kit_v2.cad
statements  2 read differently, 2 gone, 3 new, 11 read the same
reads differently
  define hulls.hull.seat
    was   define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load
    is    define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load :allows turn :about z
    here  define boat.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
  connect float-mount
    was   connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top
    is    connect kit.hulls.float :to kit.beams.beam :as float-mount :on bottom :from top
    here  none here
gone
  define beams.float
    was   define kit.beams.float :kind part :envelope ? ? ?
    here  none here
  require beams.float
    was   require kit.beams.float :locked-to kit.hulls.hull :when sailing
    here  none here
new
  define hulls.float
    is    define kit.hulls.float :kind part :envelope ? ? ?
    here  none here
  require hulls.float
    is    require kit.hulls.float :locked-to kit.hulls.hull :when sailing
    here  none here
  require hulls.hull
    is    require kit.hulls.hull :needs trials :says "it floats level with two aboard"
    here  none here
reads the same
  11 statements: the design's at them stand
each is changed or said to stand; only then does the design name domains/kit_v2.cad
```

### The two designs' reports of slice 3 (`KIT_VS`: §1 generic, §2 the raft's, §3 the boat's; the domain's float, by a slip, on 2.1)

The raft, `:rests-on "2"`, from `sources` to the boxes:

```
sources  of 15 statements, 0 rest on the V&S, 0 hold something chosen, 15 say neither
its own part of the V&S  2
domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  on its own  line 9 of the domain rests on 2.1, this design's own part of the V&S (2): define kit.beams.float :kind part :envelope ? ? ?
  limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
```

The boat, `:rests-on "3"`:

```
sources  of 10 statements, 0 rest on the V&S, 0 hold something chosen, 10 say neither
its own part of the V&S  3
domain  kit (../domains/kit_v1.cad): 6 of its 12 kinds here, 6 left out, 3 this design's own, 0 depart
  left out   boat.beams, boat.beams.beam, boat.beams.beam.socket, boat.beams.float, boat.seat, boat.float-mount: the domain's; this design has none
  its own    boat.rig, boat.rig.mast, boat.mast-step
  limits and requirements: 1 of its 2 here, 1 left out, 0 this design's own
  left out   require boat.beams.float: the domain's; this design has none
```

Both reports end `open questions\n  none`.

## Files

- `crates/cad-vocab/src/pack/brief.rs`: `Concept` gains `measures`, `lines` and `own`. Also here: the `measures and limits` section; the `:by ?` question; the refusal of a domain under `brief`; the product line's `:rests-on`; `unfound` taking the design's own sections; `printed_beside_later`; `limit_said`.
- `crates/cad-vocab/src/pack/brief/domain.rs`: limits and requirements compared, the count by path, `later`, `on_own`, `later_version` and `domain_delta`.
- `crates/cad-vocab/src/pack.rs`, `crates/cad-vocab/src/lib.rs`: the three new names re-exported in `api::brief`.
- `crates/cad-vocab/src/pack/brief.dsl`: define's gloss and notes.
- `crates/cad-vocab/examples/check_brief.rs`: `--against <domain.cad>` and the later-version line.
- `scripts/check-brief.sh`: the domain delta's usage and routing.
- `crates/cad-mcp/src/server.rs`, `crates/cad-mcp/src/answer.rs`: `check`'s `against` passing a `.cad` through.
- `crates/cad-vocab/tests/brief_domain.rs`: 18 tests added (33 in all). Four of cad-core-079's expected sections and `KIT_REPORT` gained their new lines.
- `public-api/cad-vocab.txt`, `public-api/budgets.txt`: cad-vocab 116 → 119.
- `docs/eop/EOP-VS-CAD-DSL-001_…md`: Appendix F, by its generator.
- `receipts/inbox/cad-core-080.md`: this receipt.

## Tests

- **Red first, each slice.**
  - Slice 1: 9 of 22 failed before the code.
  - Slice 2: the test file did not compile; the three functions did not exist.
  - Slice 3: 3 of 33 failed. The fourth, the refusal kept, passed already, as it should.
  - Slice 4: no new test; the change is the gloss.
- **Green after.** `brief_domain.rs`: 33 passed.
- **check-step**, each slice: green, at 141 s, 129 s, 141 s and 142 s. Slice 3's first run was red on clippy (`shadow_unrelated`), was fixed, and was green on its second run.
- **check-item**, once: green.

```
check-item: green
  impact map                                       0 s
  check-all                                       98 s
  conformance                                     26 s
  demos                                            2 s
  substrate-map                                    1 s
  euler-catalogue                                  0 s
  lexicon-appendix                                 1 s
  coverage-appendix                                0 s
  fusion-appendix                                  0 s
  owner-text                                       0 s
  register-test                                    0 s
  total                                          128 s
```

- **Ratchet cluster review line** (AGENTS rule 14): cad-vocab's `pack` now contributes 24 names to `api`, 21 before. The three new names are the brief's report and delta functions. They belong with `printed`, `printed_beside` and `delta` in `api::brief`, which is the seam a caller reads to find them. Splitting `brief` out of `pack`'s re-exports is a narrowing for its own item.

**Cleanup:** I removed `/tmp/cad080`: the before/after reports and two scratch projects with copies of the test fixtures, under 1 MB. `target/` is kept: `df -h ~` shows 459 GB free, above the 200 GB line. No database was touched and no worktree made. The `caffeinate` started at the owner's request in this session (pid 96765, tied to Zed) is the owner's and left running. `.DS_Store`, `briefs/proa.cad.bak` and `substrate/.DS_Store` were untracked at the start, are not this session's, and were left alone.

## Deviations (with reasons)

1. **Two fixtures corrected before the code that met them.**
   - Slice 1's `?` test first said "3 of its 3" limits and requirements, which counts statements. It was changed to "2 of its 2" before the code was written, so that limits and requirements count by path, as kinds do.
   - Slice 1's departure test used `:offers pin`, which is no interface kind. It became `bore`.
2. **The `--chosen` and `--rests-on nothing` outputs of the four briefs were not captured before.** cad-core-079 did capture them. The prompt's stop names each brief's report, and those were compared byte for byte. The listing code (`listed`, `Source`) is untouched by this item.
3. **The later-version line is not in cad-mcp's `check` report.** cad-mcp still calls `printed_beside`, because the prompt allows cad-mcp changes only where `against` is passed through. `printed_beside_later` and `later_version` are in `api` for cad-core-081. The `against` field's schema text and `check`'s description were not changed either: that is MCP tool text, which this item leaves out.
4. **The owner committed `0f605c6` (AGENTS rule 20, gate traps) mid-session.** It was read after slice 1's commit. Nothing here was redone: rule 20 (a), (d) and (g) were kept from then on.
5. **The prompt's line on private notes.** This session neither read nor wrote a note store. The harness still put the store's index in front of the session at its start, as deviation 1 of cad-core-079 describes. Nothing built rests on it.

## Open questions

1. **A design's statements resting on another design's section.** Receipt cad-core-078 (answer 5) proposed reporting this too. The prompt's item 6 names only the domain's statements, so only those are reported.
2. **`sources` and the design's own part.** A design's `sources` line counts its statements, not its product line, so a design whose product rests on §2 still reads "0 rest on the V&S" when no statement says one. Should a design's statements count as resting on its own part, as what lies under a module rests on its capability?
3. **The delta's closing line names the version as the caller gave it** (`domains/kit_v2.cad` from the project root). The path the design would write is `../domains/kit_v2.cad`. Should the line give the path from the design's file?
4. **`--rests-on <section>` does not list the design whose own part the section is.** cad-core-078 slice S4 said "`--rests-on` lists by design". It was not in this prompt.

## Notes for a later session

- The comparison of limits and requirements is `brief/domain.rs::statements_compared`. It groups by `(verb, path under root)`, and `alike` is the one place that says what is compared and where a `?` is the design's to give.
- The domain delta reads `Concept::lines`, which keeps each statement's verb, its path (a connection's line under `:as`) and its text. `by_path` groups them. A new verb needs no change there.
- `printed_beside_later` is where cad-core-081's `domain` tool and `conduct` should get the later-version line. `later_version` takes the file names beside the domain, so the caller lists the directory and the api opens nothing.
- A design's own sections are `Concept::own`, from the product line's `:rests-on`. `unfound` checks them at the product's line (the line `made_from` carries).
- Rule 20 (d): don't write a scratch test under `crates/*/tests` while a gate runs. The receipt's reports here came from scratch projects in /tmp (a `.git` directory makes `within_project` find the root).
