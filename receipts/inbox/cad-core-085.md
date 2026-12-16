## ID
cad-core-085: the behaviour ruled and waiting (dispatch T9: "Rulings on cad-core-071" OQ4, "Rulings on cad-core-081" OQ1, 2, 4 and 5, "Rulings on cad-core-084" OQ1 and 2, and the owner's lines of 2026-12-16 09:34 and 10:19 to 10:25). Built as ruled, all seven items. check-item passed on this item's own run (155 s). Pushed to origin/main after the receipt commit.

## Done
Five slices, one commit each. For each slice I wrote the fixture first and watched it fail, then made it pass. check-step was green on each slice, run on that slice's paths.

1. **832b1cd. Item 1: a side joined only in an alternative that is set aside.**
   - Fixture: cad-core-071's kit, with its deck made an assembly of two alternatives. `kit.deck.beams` has the beams and sockets clicked to the hull's seats. `kit.deck.slab` is a plate clicked to nothing, and the slab is chosen.
   - Before the fix, the report said nothing about the seats, because a set-aside click counted as joining them.
   - `sides::unjoined` now counts only clicks that are not set aside. Where every click joining a side is set aside, the line names the alternative or alternatives that would have joined it.
2. **eec17b8. Items 2 and 3, on cad-core-081's scratch project, over stdio.**
   - Asked of a version that is not the latest, `domain` answers with one more key, `later`.
   - In its `designs` list, each design naming an older version than the latest gets an `older` line under it. To do this, `designs_of` now takes the file names beside the domain, a second argument.
   - `start` given a name that a design of this domain already has is refused. The refusal names each such design's file; where two designs share the name, both files are named.
3. **af3641a. Items 4 and 5, on cad-core-080's kit fixtures** (brief_domain.rs), and over stdio.
   - New `api::brief::domain::listed_with_designs(report, asking, designs)`. Asked a section of a domain, it gives `listed`'s list and then one line for each design whose own part of the V&S that section is: the design names the section, or one above it, on its product line.
   - The example behind `scripts/check-brief.sh --rests-on` and cad-mcp's `check` (`rests_on`) find the domain's designs in the project and pass them in. They find them the same way the `domain` tool does: the server's loop is factored into `designs_made_from`, and the example has its own copy.
   - Item 5: `Concept::resting_on`, which is what the V&S delta counts, now counts a design's statements naming no section as resting on its own part, as `sources` does.
4. **1b08817. Item 6.** The paragraph is in `DESIGNING`, word for word, between the paragraph on the build ("…until the designer has done what it says.") and DOMAINS. The test's copy of the text carries it too. The instructions are still under the 6 KiB the test allows.
5. **4add539. Item 7, renames with no behaviour change.**
   - `api::brief::brief` became `api::brief::concept`, and `#[allow(clippy::module_inception)]` is gone.
   - `Concept::standing()` became `stage()`, and `Report::realised()` became `realisations()`.
   - Their callers in cad-vocab (src, tests) and cad-engine (`build.rs`, `outcome.rs`, `tests/proa_platform.rs`) changed with them. cad-mcp named none of the three directly.

### Each new line as the engine prints it
- Item 1, in the report's `connections` section:
  `  no other side  kit.hull.seat: on `kit.hull`, 4 off; joined only in `kit.deck.beams`, which is set aside`
  Where several set-aside alternatives would have joined it: `joined only in `a` and `b`, which are set aside`.
- Item 2, the `domain` tool:
  - Under `later`: `a later version of this domain is beside it: domains/kit_v2.cad` (the path from the project root, as `file` gives it).
  - In `designs`, under the design's line: `    older  it names an older version of its domain; the latest is ../domains/kit_v2.cad` (the path as the design would write it).
- Item 3, the error message: `start boat: refused\n  `boat` is a design of this domain already: briefs/boat.cad\n`
  With two designs of the name: `…already: briefs/raft-b.cad and briefs/raft.cad`.
- Item 4, after the list, one line per design:
  `whose own part  raft  briefs/raft.cad: its product's line (line 1) names 2 as its own (:rests-on); each statement naming no section rests on it`
- Item 5, a delta summary line on a design whose own part is 2 and one of whose statements names 1.1:
  `  2  The raft: the same, 14 statements rest on it` (0 before).

### `conduct`'s new paragraph, as served
```
THE V&S. A product's V&S is the designer's document; never change a
figure in it. It is in three parts: the kind (what it is and must do,
then how it breaks down, interfaces first, with no figures); the
designs (each its mission, limits and sizes, what it adds and what it
leaves out, with what several designs choose alike said once between
the kind and the designs); and working material. The domain states the
need; a design chooses how to meet it: a proa needs a beam joining its
hulls, and that the beam folds is a design's choice. A domain does not
prescribe: a design may leave something out, be silent on it, or add
what it likes, and still be one of the kind. A statement rests on the
passage that holds the sentence it answers, on the kind for the need
and on the design for the choice, and may rest on both. Asked to
restructure a V&S, move whole paragraphs, add no word, make it a
version of its own, and show that nothing was lost.
```
`conduct_says_the_shape_a_products_vs_takes` asserts this exact text over stdio, once, between "says." and "DOMAINS.".

### Baselines and budget lines
| Line | Before | After | Commit |
|---|---|---|---|
| `public-api/cad-vocab.txt` | — | `designs_of` gains `&[String]` (1 line) | eec17b8 |
| `public-api/cad-vocab.txt` | — | `+ listed_with_designs` (1 line) | af3641a |
| budgets: `cad-vocab` | `119 # cad-core-084 slice 2: …` | `120 # cad-core-085 slice 3: listed_with_designs, a domain asked --rests-on names the designs whose own part the section is (ruled on cad-core-081, OQ4)` | af3641a |
| `public-api/cad-vocab.txt` | — | the three renames (166 diff lines, no count change) | 4add539 |

- No other crate's baseline moved. cad-mcp's surface is unchanged: its new functions are private.
- No ceiling moved. `api::brief::domain` has 6 names and `concept` 6.
- The clusters display now shows `brief=28 concept=6` rather than the inner `brief` overwriting the outer one (cad-core-084's cosmetic note); the counts were right before and are unchanged.

## Files
- `crates/cad-vocab/src/{lib.rs, brief.rs, check.rs, brief/{sides,domain,realise}.rs}`
- `crates/cad-vocab/examples/check_brief.rs`
- `crates/cad-vocab/tests/{brief_interfaces, brief_domain, brief_words, conceptual_brief, realise}.rs`
- `crates/cad-mcp/src/server.rs`, `crates/cad-mcp/tests/stdio.rs`
- `crates/cad-engine/src/{build.rs, outcome.rs}`, `crates/cad-engine/tests/proa_platform.rs`
- `public-api/{cad-vocab.txt, budgets.txt}`
- this receipt

`answer.rs` and `scripts/check-brief.sh` were not changed:
- answer.rs: the `realised` it calls is cad-engine's `Outcome::realised`.
- check-brief.sh: it already passes `--rests-on` through to the example, and its header already says what the list gives.

## Tests
- **check-step, each slice:** green, 136 s, 128 s, 130 s, 30 s and 137 s. Paths were passed one by one under bash (rule 20 (h)), and each run's plan named the crates and test files it ran.
- **check-item:** green, **155 s total** (check-all 113 s, conformance 27 s, coverage-appendix 8 s, lexicon-appendix 3 s, the rest 2 s or under).
  - Tests: 1,308 passed, 0 failed, 63 ignored.
  - Conformance: **0 facts differ** (t6 53, toolroom 49, proa 18).
- **Test count:** 1,359 `#[test]`/`#[tokio::test]` at 3ff9563 and 1,367 at HEAD (`git grep` over `crates/`), +8:
  - 1 in brief_interfaces;
  - 3 in brief_domain;
  - 4 in stdio (the older-version mark, the start refusal, rests_on of a domain, the paragraph).
- **Red before green, each slice:**
  - Slice 1: no line was said.
  - Slice 2: `later` was null, and `start boat` returned a text.
  - Slice 3: the missing name failed to compile, then a stub returning `listed` failed both assertions.
  - Slice 4: three tests that read the text failed.
  - Slice 5: the compiler named every caller.
- **The four briefs, byte for byte:**
  - What was compared: each one's report and its `--rests-on nothing`, `--chosen`, `--rests-on 2 / 4 / 22 / 23 / 27.8` lists (33 files).
  - For items 1 and 5 also: their V&S deltas, short and `--in-full` (12 files): `briefs/proa.cad` against v0.29 and v0.24, `examples/proa/proa-brief.cad` against v0.21 and v0.30, both lathe briefs against v0.4.
  - Method: the binary from before the item (saved aside) and the binary after each slice, run on the same bytes.
  - Where the files were read: from a scratch worktree under `/tmp/c085` holding copies. `briefs/proa.cad` was copied there fresh at every check, and `domains/proa_v1.cad` was copied there to read it beside. The owner's files were never written.
  - Result: identical after every slice. When `briefs/proa.cad` moved, the base was re-captured from its new state with the old binary and then compared.
  - **Neither item 1 nor item 5 changes any of them, so neither was left out.** `briefs/proa.cad` now names its own part (27, 28), but every one of its statements names its section, so the own part adds nothing to any count.

## Deviations (with reasons)
1. **The owner's work landed on `main` while the item ran.** Three commits came in between my slices:
   - 7dc34ed and ac2bc6e touch only the dispatch.
   - b70ccfe makes `briefs/proa.cad` a design of `domains/proa_v1.cad`, with its own part 27, 28.

   Because of b70ccfe, `brief_domain::a_brief_naming_no_domain_is_printed_as_before` failed on HEAD. It failed before any slice-3 code: it is the first failure in the stub run. That test's own premise is "every brief that names no domain". So in slice 3 I took `briefs/proa.cad` out of its list (with a comment saying why), and the test now asserts its premise of each brief it reads (`domain() == None`). The owner's file is untouched.

   The ruler may prefer a test of its own for the 39 footer as a design (its report beside `proa_v1` pinned), which I did not write: it would freeze a file the owner is still editing.
2. **`designs_of` gained a parameter** (the files beside the domain) rather than having the server mark the lines afterwards. That keeps the list's text in api::brief, with a one-line signature change in the baseline. Its four test callers in brief_domain pass `&[]`.
3. **Item 4 is served by cad-mcp's `check` too, not only the script.** The tool's description already says its `rests_on` answers "as scripts/check-brief.sh --rests-on" does, so the two have to agree. The project scan runs only when the brief asked of is a domain (`nouns(..).is_ok()`, the same test `conduct` uses).
4. **A slip of my own, caught before it counted:** my first try at the delta comparison wrote empty files (a shell slip in the file names). I saw this, rewrote it as a script, and ran it again; the numbers above are from the second run.
5. **The budget line's reason stays slice 3's** after slice 5. The renames change no count, and the line holds the last change to the number (rule 14). The renames' reason is in slice 5's commit message.

## Open questions
1. **The V&S delta `--in-full`, a design's own part gone.** Item 5 counts the design's unsectioned statements on its own part in the summary. In the `--in-full` "gone" list, though, the statements "left resting on nothing that exists" are still only those naming the gone section by name. If a design's own part is gone from the new version, should its statements naming no section be listed there too? Not built: the ruling named the count. No brief today is affected.
2. **A test for the 39 footer as a design of `proa_v1`** (deviation 1): the ruler's call, once the owner's edits settle.
3. **`designs_made_from` exists twice:** in cad-mcp's server and in the `check_brief` example. A crate holding the project scan (find the designs of a domain) would let both use one, but api::brief opens no file by rule. It is left as two small copies, the example being tool code. It goes with whatever cad-core-089 does about the project root.

## Notes for a later session
- **No other side:** `sides::unjoined` decides it. A click is "joining" a side only when it is not set aside. `set_aside_joining` finds the alternatives a set-aside click lies in, by the click's sides' paths.
- **The domain tool's later/older:** both come from `later_version` over the file names beside the asked domain. The server reads the directory; api::brief opens no file.
- **The comparison kit:** `/tmp/c085/{capture,compare,deltas}.sh` ran the saved old binary against each slice's binary on copies in a scratch worktree. It was removed at the end (see cleaning). Whoever needs it again: copy the owner's files into a worktree and never run a tool in place on `briefs/`.
- **Cleaning:** removed the scratch worktree `/tmp/c085/wt` (`git worktree remove`) and the rest of `/tmp/c085` (binaries, captures, the kit project), 79 MB. `target/` was kept (435 GB free). No databases, no fuzz output. The owner's untracked `briefs/proa-20.cad`, `briefs/proa.cad.bak` and `.DS_Store` files were left as found.
