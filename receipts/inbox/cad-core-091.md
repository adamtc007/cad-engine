# Receipt: cad-core-091 — a capability's variations: states and positions (1 of 2)

## ID

cad-core-091, row T9.5 (dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-090", 2026-12-16, and the owner's "yes" of 13:30 after it). The design: receipt cad-core-090, answers 2 and 3, slices S1 to S4 of answer 8. Branch `main`; HEAD 69e3bc0 at the start; slices c6e1de1, e9dfb50, 47f0b1d, 67e61ef, d91b188; then the owner's `1f126a4`, then this receipt. **Not pushed.** check-item passed. But during the session the owner committed `1f126a4` ("V&S v0.31 and both proa briefs re-pointed to it") on `main`, between slice 5 and this receipt. Pushing `main` would publish that commit as well, and rule 19 says not to push when the tree holds work that is not the session's own. The owner, or the ruler, pushes.

## Done

1. A limit is matched to its domain's by its measure and its state; a design's further limit on the same measure in another state is its own (slice 1).
2. `conduct` says in every case whose domains it lists: the project a path fixed (named), the repository it was built from (named), or "NO PROJECT FOUND … no domains listed" (slice 2).
3. A state may sit under a variation, a position: `define kit.beam.beam.folding.folded :kind state`. `:when folded` finds it by its last name. A last name two states share is refused at the `:when`, naming both; the path under the root (`:when beam.beam.folding.folded`) is then taken (slice 3).
4. Positions are arrangements: for each combination, one per position of each variation it takes, after the product's states, not crossed with them or with each other. A statement said `:when` a position of a variation no arrangement takes is not judged, under a new `not judged` section, one line each. A connection every line of which holds only in one variation's positions is that variation's own. "Every state", for a movement that is no state's own, is the product's states plus the positions taken. A drawn design's state is matched to a position by its last name (slice 4).
5. The glosses of `define`, `limit` and `choose`, and a `;` note on `define`. Appendix F regenerated; G was current (no signature changed) (slice 5).

## The kit's report, each case of slices 3 and 4

These are the fixtures of `crates/cad-vocab/tests/brief_variations.rs` (`KIT` and `BOAT`, the receipt's kit in form 1). Each was run through `check_brief` from scratch copies in `/tmp/cad091-kit`, since removed. Only the lines that matter are shown.

**Slice 3.**

- **The kit as a domain** (`KIT`). Exit 0. The tree puts `deployed state` and `folded state` under `folding  alternative`. The report reads `domain  outline: every connection fixed; 2 alternatives not chosen behind them, private (kit.beam.beam.fixed; kit.beam.beam.folding)` and `requirements, sailing, taking kit.beam.beam.fixed` / `… folding`, each `met`. "Which alternative is not chosen yet" is still under open questions; that is cad-core-092's (S6).
- **Two positions named `folded`** (a `fixed.folded` added). Exit 1:
  ```
  line 24  C0097 brief: line 24: `:when folded` is the last name of two states, `kit.beam.beam.fixed.folded` and `kit.beam.beam.folding.folded`: name the one meant by its path under the root (`:when beam.beam.fixed.folded`)
  line 25  C0097 brief: line 25: (the same)
  ```
- **The same, each `:when` written `beam.beam.folding.folded`.** Exit 0, and it reads as the kit.
- **A path where the last name is no other state's.** Exit 1: `` `:when beam.beam.folding.folded`: no other state is `folded`, so it is named by its last name (`:when folded`) ``.
- **A state under an assembly.** Exit 1: `` a state is the product's, one name under it (`kit.folded`), or a variation's, one name under an alternative (`kit.beam.beam.folding.folded`), and `kit.beam.beam` is an assembly ``. A part and a module are refused in the same words.
- **A state declared after a `:when` has used its last name, sharing it.** Exit 1: `` `kit.beam.beam.fixed.folded` shares its last name with `kit.beam.beam.folding.folded`, and a line above names it `:when folded`: declare both before any line names either ``.
- **A product state `folded` beside the position.** The `:when folded` lines are refused, naming `kit.folded` and `kit.beam.beam.folding.folded` (see open question 1).

**Slice 4.** `BOAT` is the kit as a design. It has figures: the fixed bar is 2400 mm across, the folding beam is two halves of 1200 mm, and the folded width is limited to 2500 mm.

- **Chose folding.**
  ```
  boxes, sailing, taking boat.beam.beam.folding    envelope 4000 mm 3400 mm 800 mm; met require … :locked-to … :when sailing
  boxes, deployed, taking boat.beam.beam.folding   envelope 4000 mm 3400 mm 800 mm
  boxes, folded, taking boat.beam.beam.folding     envelope 4000 mm 2200 mm 600 mm; met limit boat.external-envelope.width :at-most 2500 mm :when folded: 2200 mm
  ```
  Sheets: `sailing--folding`, `deployed--folding`, `folded--folding`. No `not judged`.
- **Chose fixed.** One arrangement, `boxes, sailing, taking boat.beam.beam.fixed`, and:
  ```
  not judged
    connect boat.hinge :turned 180 deg :about x :on top :from bottom :when folded: held only with boat.beam.beam.folding; this design takes boat.beam.beam.fixed
    limit boat.external-envelope.width :at-most 2500 mm :when folded: held only with boat.beam.beam.folding; this design takes boat.beam.beam.fixed
  ```
  No "not met" anywhere. Before this slice it was arranged in `deployed` and `folded` as well, the limit judged against the fixed bar.
- **Chose fixed, with the folding beam, its positions and its lines deleted.** One arrangement, and no `not judged`.
- **Chose neither.** `sailing` taking fixed; `sailing` taking folding; `deployed` and `folded` taking folding only. Side by side, `sailing`. Before: 3 states × 2, that is 6.
- **Two capabilities with positions** (the folding beam chosen, and a rudder `kick-up` with `raised` and `down`, chosen). Five arrangements, each taking both: `sailing`, `deployed`, `folded`, `raised`, `down`. That is 1 + 2 + 2, the sum.
- **A connection held only `:when folded`, from the float to the folding beam's outer half** (the proa's `ama-stow`). The domain reads `outline`, not "alternatives do not carry the same connections". Written in every state, the old fault comes back: `` `kit.beam.beam.fixed` does not carry `kit.float-stow` ``.
- **"Every state".** The connection `float-root :allows turn :about y :when sailing` is checked against a drawn design with the fixed bar. With the fixed beam taken, its only state is sailing, so the float is judged at its station, `Met(0.0)`; before, it was "free to move in this state". With the folding beam taken, the turn is sailing's own.
- **`realise`.**
  - A drawing with the folding halves, drawn in `folded`, stands in the brief's `folded` (frame taken).
  - One with the fixed bar, in `folded`: `` `folded` is a position of `boat.beam.beam.folding`, which this design does not draw ``. Before: "the design draws no state …", which was wrong.
  - With two states named `folded`: `` the brief has two states whose last name is `folded`, `boat.beam.beam.fixed.folded` and `boat.beam.beam.folding.folded`: a drawn state is matched by its last name, and this one names neither alone ``.
  - So a drawn state is matched to a position by its last name, with the same Law 10 refusal, and needs no new ruling. That stop condition is not met.

## Files

- `crates/cad-vocab/src/brief/domain.rs`: the limit's key takes its state (slice 1).
- `crates/cad-mcp/src/server.rs`: `Paths::listed` names its project in all three cases; `base()` removed, now unused; `conduct`'s description (slice 2).
- `crates/cad-vocab/src/brief.rs`: `node()` admits a state under an alternative. `state_declared` resolves by last name and path. `position_named_above`, `below_root`, `last_name` added (slice 3). `Concept::states()`, `not_judged`, the `not judged` section, and `carries` leaving out a variation's own connection (slice 4).
- `crates/cad-vocab/src/brief/boxes.rs`: `arrange` adds the positions; `states_of` becomes `every_state(c, taking)` (slice 4).
- `crates/cad-vocab/src/brief/realise.rs`: the states by their `:when` names, and the two new reasons (slice 4).
- `crates/cad-vocab/src/pack/brief.dsl`; `docs/eop/EOP-VS-CAD-DSL-001_…md` Appendix F, by `scripts/lexicon-appendix.py` (slice 5).
- Tests:
  - `crates/cad-vocab/tests/brief_domain.rs`: one test added.
  - `crates/cad-vocab/tests/brief_variations.rs`: new, 12 tests.
  - `crates/cad-mcp/tests/stdio.rs`: three expectations now name the fixed project; one test added.
- `crates/cad-vocab/src/brief/sheet.rs` was read and **not changed**: a position's arrangement gets a sheet of its own by the existing naming. A test asserts it.
- No public item added: the ratchet shows every surface equal to its baseline, and cad-vocab at 121/121 functions.

## Tests

- **Every slice was red first, observed.**
  - Slice 1: the further limit read as a departure.
  - Slice 2: with no project, the working directory's `domains/` was listed as "THIS PROJECT".
  - Slice 3: the state under an alternative was refused.
  - Slice 4: the fixed-beam design was arranged in `folded`; "every state" was confirmed red by putting back the old reading; `realise` gave the wrong reason.
- `scripts/check-step.sh --paths …` passed on each slice, paths given one by one: 139 s, 36 s, 141 s, 137 s and 144 s. The ratchet was green on each.
- `scripts/check-item.sh`, once: **green, 152 s.** 11 stages, 0 failed; 1,328 tests passed, 0 failed, 63 ignored. Conformance: 0 facts differ (t6 53, toolroom 49, proa 18, and the single runs). Appendices F and G `--check` current.
- **Stop conditions, read only:**
  - **The frozen briefs:** the test that holds them byte for byte is green.
  - **`examples/proa/platform.cad`:** `check_brief` and `brief_list … --rests-on 4.2` give the same output as a build of 69e3bc0, which I built in a scratch worktree in `/tmp`. Only the timing line differs. Its verdicts are unchanged.
  - **The corpus:** conformance shows 0 facts differing (in check-item).
  - **The two proa designs:** read from copies, both HEAD and the owner's working-tree edits, against the same 69e3bc0 build. Each reads as it did but for one line: the domain section's `its own` now says `limit proa.external-envelope.width when folded` where it said `limit proa.external-envelope.width`. That is slice 1 saying the state it now matches by. Counts, departures and every other line are byte for byte the same: the 39 footer is 20 of 24, 4 left out, 41 own, 3 depart; the 20 footer is 21 of 24, 3 left out, 43 own, 3 depart. Their states are product states and read as before. No file under `briefs/` or `domains/` was written.

## Deviations (with reasons)

1. **`conduct` no longer falls back to the working directory's project** when no path has fixed one and the build's repository is not on disk. The ruled form names three cases. The fallback was a fourth that named no project ("THIS PROJECT"), so I took it out, with `Paths::base`, which nothing else used.
2. **A path in `:when` is taken only where the last name is shared.** Elsewhere it is refused, pointing to the last name. I read "the path under the root is then accepted" as "only then". It also keeps one spelling for each state, so lines compare by text as they always have.
3. **A state that would make an earlier `:when` ambiguous is refused at its `define`.** Without this, a line above it would change meaning silently (Law 10). It is not in the receipt's form.
4. **`not judged` lists every statement said `:when` such a position, the variation's own lines included** (the hinge's turn). That is the item's words taken literally. Narrowing it to statements outside the variation is open question 2.
5. **"Every state" for `moves_in_every`** takes in the positions of the variations an arrangement takes. This is the receipt's answer 2 ("What breaks"); the item text does not say it. Existing briefs have no positions, so they are unchanged.
6. **Files read beyond the prompt's list:**
  - `crates/cad-vocab/tests/realise.rs` and `crates/cad-mcp/tests/stdio.rs`, the existing fixtures;
  - `scripts/check-step.sh`, `scripts/check-brief.sh` and the two appendix scripts, to run the gate and the comparisons;
  - `docs/eop/EOP-RECEIPT-CONTRACT.md`;
  - cad-vocab's `Cargo.toml`, for `test-fixtures`;
  - a `grep` of the tests for the refusal texts I changed.

## Open questions

1. **A product state and a position with one last name.** The product state's path under the root is its last name, so it cannot be named at all, and every `:when` of that name is refused. Should the second `define` be refused instead, or should the product state keep the bare name and the position take its path?
2. **`not judged` and the variation's own lines.** Should a statement wholly inside the variation not taken (the hinge's turn, a set-aside variation's own limit) be left unsaid, and the line kept for statements outside it (the proa's lee collar `released :when folded`)?
3. **`locked-to` and a movement held in every state.** `require … :locked-to` still reads a movement in its state directly (cad-core-066), not through "no state's own". So a slideway in every state, positions included, is still "free to move" to a requirement, while a drawn design is judged at its station. This is unchanged here. Is it meant?

**Notes for a later session** (AGENTS rule 18):

- **Where a state's name is decided.** `Concept::states()` in `brief.rs` is the one place. It gives the name `:when` uses (the last name, or the path under the root where the last name is shared) and the alternative the state is a position of. `arrange`, `every_state`, `not_judged`, `carries` and `realise` all read it.
- **What cad-core-092 changes.** The arrangements a domain gets come from `combinations` (crossed), then the positions. Judging a domain's variations each alone (S6) changes `combinations` for a domain only. The positions loop after it needs no change.
- **The baseline.** A HEAD build for comparison is cheapest as a `git worktree add --detach /tmp/…` with its own `CARGO_TARGET_DIR`, building only the two examples (about a minute).

## R/T

3 open questions raised · halt: no · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

- The scratch worktree `/tmp/cad091-base` (removed with `git worktree remove`) and its target `/tmp/cad091-base-target`, 276 MB.
- The copies and outputs in `/tmp/cad091-*`.
- `target/` kept: 445 GB free, so no `cargo clean`.
- No database touched.
