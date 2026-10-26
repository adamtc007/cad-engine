## ID

cad-core-019, answering the third and last T6.6 prompt (first-part gaps, third session).
- Governing text: `docs/eop/EOP-DISPATCH-CAD-T6_v0.1.md` (the T6.6 row as now written, "Rulings on cad-core-018",
  standing rulings 1–6); the V&S "Explicit gaps (Law 8)" table; register v0.5 rows REG-A1–A3, A3 as re-ruled.
- Base: main at `2c4e5e1`. Nothing was pushed, signed or tagged. Fusion is untouched. The lexicon is still 80 words,
  and `git diff 2c4e5e1 -- 'crates/cad-vocab/src/pack/*.dsl'` is empty.

**The item stops part way, inside the box.**
- Steps 1, 2, 3 and 5 are closed.
- Step 4 closed two of gap 11's five items, (d) and (e), and stopped between items: (a), (b) and (c) are not started.
- Conformance is re-recorded, and check-item passed once, green, in **71 s** with the store on.

## Done

| Step | State | Commit | Red first on |
| --- | --- | --- | --- |
| 1. REG-A1, a groove into a pad (`Board::groove_op`) | **closed** | `318b8c2` | `feed-bearing-block` `bored`: `Unpredicted { word: "groove", gap: NeedsRehearsal(BooleanWithBase) }` at check |
| 2. REG-A2, crossings counted truly after the groove | **closed** | `fa76c7a` | `feed-bearing-block` `bolted`: `Unpredicted { word: "pocket", crossing: Some("bored") }` |
| 3. REG-A3 as re-ruled, the pulleys' keyways | **closed** | `6ba3d86` | `drive-pulley` `keyed`: the kernel test returned `(Settled, [8,11,3,3,0,0])` with the rule stashed |
| 4(d). a section view and its balloons `predicted` though drawn | **closed** | `36e432a` | the feed's outline: `screw-section view predicted` and four balloons `predicted` |
| 4(e). a part wholly inside another has no balloon | **confirmed and pinned** (no red: deviation 2) | `fd6f0d9` | — |
| 4(a). a pad's side partly fused with another's, Ambiguous | **not started** (the box) | — | — |
| 4(b). a pad from a face sketch, and a selector on it, Ambiguous | **not started** (the box) | — | — |
| 4(c). a hole's walls cut in two by a later pocket, Ambiguous | **not started** (the box; one probe) | — | — |
| 5. the demo READMEs' figures come from the facts | **closed** | `3e47e21` | the headstock README with 101 and 19/2 written by hand: `figures.py --check` named both lines |

Two more commits:
- `74ae5c9`: conformance re-recorded. The headstock's and the lathe's READMEs were rewritten from the facts by step 5's
  hook.
- this receipt.

The register run after step 3 shows all three A rows predicted:
- "Facts and outcomes disagree" lists `feed-bearing-block` `bored` and `bolted`, `feed-half-nut` `bored` and `bolted`,
  `drive-pulley` `keyed`, `motor-pulley` `keyed` and `headstock-housing` `feet-holes`, each with facts `settled` and
  outcome `predicted`, before the re-record.
- Steps predicted went from 94 to 101 of 158.
- No REG-A proposal remains.
- There is one refutation, the old fillet across a wall.

### Where it stopped, for the next session

- **Step 4 (a), (b), (c).** None was started past one probe. The probe of (c) moved `tailstock-body.cad`'s
  `clamp-hole` before its `split`. At check alone it fails first on the file's `library "shop.cad"`: a library is read
  beside the file. So (c)'s red needs the kernel test's file context (`build_file` on a copy beside `shop.cad`), and
  then a change to `walls-of`: one cylinder cut into two faces is one wall, the reading cad-core-017 OQ5 ruled for
  lines. All three are selector changes. I judged they would not fit in the rest of the box with a gate run, so I
  stopped between items as the prompt allows.

## Each step's rule

1. **REG-A1** (`cad-board/src/board.rs`, `pad_bore` and `pad_box`; `turned_rect` factored out of `groove_box`).
   - When a groove has no lathe under it, it is predicted where all of these hold:
     - the body is one pad of one rectangle, with nothing after it but cuts (`pad_box`, the box from the pad's
       footprint);
     - the groove's profile is four lines, a rectangle square to the axis and along it, one side on the axis;
     - its footprint (the cylinder it turns, `groove_footprint`) lies along a frame axis;
     - the circle is strictly inside the box's cross-section, and the span covers the box along the axis;
     - `crossing` is `None`: it is apart from every earlier cut.
   - Then the steps are a through circle's: `Sweep` and `Boolean`, `Circle`, `SubtractiveThrough`, which is
     (+2,+3,+1,+3,0,+1).
   - The first pad of a body records no `Blank`, so `pad_box` takes "the first in its chain", not `blank()`.
2. **REG-A2** (`cad-board/src/footprint.rs`, `crosses`).
   - The groove already had its `Footprint` (`groove_footprint`, recorded at check). What counted the bolt holes as
     crossing the bore was the cross-axis test: it took **one box round all four holes**, and that box meets the bore.
   - Cuts along different axes now cross where the boxes of one outline of each meet (`each()`). That is still
     conservative, and sound, because a cut's material is the union of its outlines' prisms.
   - So the four Ø9 holes are apart from the Ø12 bore, which gives (+8,+12,+4,+12,0,+4) on both blocks. The headstock
     housing's `feet-holes` moved the same way, a third step the register had settled alike.
3. **REG-A3 as re-ruled** (`board.rs` `bore_keyway` and `ring`; `delta.rs` `Step::Keyway`; `section.rs` widens
   `meets` and `Lathe::along` to `pub(crate)`).
   - A pocket into a turned part is a keyway where all of these hold:
     - one four-sided profile, its footprint one rectangle of finite depth, along a world axis square to the
       revolve's;
     - sketched off the axis and cut toward it, the floor on the same side;
     - **the bore** is an earlier groove from the axis, drawn on the revolve's plane, covering the keyway's length;
     - the walls are inside the bore (half-width < r), and the floor is across the bore's wall
       (|floor| < √(r² − half²));
     - the band from the bore to the keyway's farthest corner is solid in the revolve's own section over the
       keyway's length, and clear just beyond each end: **open at both ends**;
     - the seam's half-plane misses the keyway's cross-section;
     - every other earlier cut is apart: a groove about the same axis by its ring (along, and its least radius
       beyond the keyway's reach), anything else by its footprint.
   - Then the step is `Step::Keyway`, (+8,+11,+3,+3,0,0), the delta both pulleys settled.
   - The ruled condition did not name "open at both ends" or "clear of the seam"; the delta depends on both (open
     question 1). A keyway 20 long in the 30 hub is left to the kernel: it is Settled, held in the same test.
4. **(d) Drawn sections and balloons settled.**
   - `cad-vocab`: a section view joins the views whose geometry is recorded once the kernel draws them
     (`section_views`, `record_drawn_views`).
   - `cad-board` `outline.rs`: a balloon is settled where the kernel's page reported it back
     (`Balloon::reported`). The fact folds into the record, which is why `has_settled` never saw it.
   - **(e)**: the lathe GA test now reads the saved sheet. The parts list holds row 8, `drive-key`, `drive-key.cad`,
     and there is no `key_balloon`. The sheet names the key, so nothing more is needed.
5. **Demo figures** (`demos/figures.py`).
   - The figures it covers:
     - the `facts` block's lines;
     - the liveness row (`N resolved, N ambiguous, N lost[, N pending]`);
     - "N references resolved and N lost";
     - the kernel-calls row (`N of M`, `N rounds repeated`).
   - Each is written from `conformance/1.1.4.facts` by `--write`, which `scripts/conformance.sh --record` runs after a
     green record. `--check` names each line that differs, and `demos/run.sh` runs it for every demo.
   - A moved fact now rewrites its READMEs in the same `--record`, so the demos stage stays green. The re-record did
     exactly this to the headstock and lathe READMEs (needs-rehearsal 6 → 5, 13 → 12).

## V&S Law 8 rows (docs/eop is the owner's)

- **None proposed retired.** None of this item's closures is a row of the V&S gaps table. The A rows are the
  register's, and gap 11's five are dispatch items, not V&S rows.
- **Proposed for the register v0.5's ruling column:** REG-A1, A2 and A3 have landed. The covering tests are
  `cad-vocab/tests/register_a.rs` (three tests, at check) and `cad-engine/tests/catalogue.rs`
  `register_v05_rows_are_predicted_and_the_kernel_agrees` (on the kernel, with the short-keyway negative).
- **Proposed for the dispatch's T6.6 row:**
  - (d) is closed by `feed.rs` `the_feeds_section_and_balloons_are_settled_in_the_outline`.
  - (e) is confirmed by `lathe_assembly.rs` `the_lathe_builds_what_is_determined_and_waits_on_the_rest` (the bill row
    on the saved sheet).

## Files

| File | What |
| --- | --- |
| `crates/cad-board/src/board.rs` | `pad_bore`, `pad_box`, `turned_rect` (step 1); `bore_keyway`, `ring` and the keyway branch in `postcondition` (step 3) |
| `crates/cad-board/src/footprint.rs` | `bounds` `pub(crate)`; `crosses` outline by outline across axes, `each`; a unit test (step 2) |
| `crates/cad-board/src/delta.rs` | `Step::Keyway` and its delta (step 3) |
| `crates/cad-board/src/section.rs` | `meets`, `Lathe::along` widened to `pub(crate)` (step 3) |
| `crates/cad-board/src/outline.rs` | a balloon settled where reported (4d) |
| `crates/cad-vocab/src/check.rs`, `pack/drawing.rs` | `section_views`; drawn sections recorded (4d) |
| `crates/cad-vocab/tests/register_a.rs` | new: REG-A1 (two tests, with the negatives), REG-A2 |
| `crates/cad-engine/tests/catalogue.rs` | the v0.5 rows on the kernel, and the short keyway |
| `crates/cad-engine/tests/feed.rs` | the section and balloons settled |
| `crates/cad-engine/tests/lathe_assembly.rs` | the key's row on the saved sheet |
| `crates/cad-engine/tests/impact.toml` | regenerated (`scripts/impact.py`): catalogue reaches the four examples |
| `public-api/cad-board.txt` | `+ Step::Keyway` |
| `demos/figures.py` | new (step 5) |
| `demos/run.sh`, `scripts/conformance.sh` | the check and the hook (step 5) |
| `conformance/1.1.4.facts`, `demos/headstock/README.md`, `demos/lathe/README.md` | re-recorded |
| `receipts/inbox/cad-core-019.md` | this receipt |

No owner file was touched. The owner's commits during the session were `f3e9584`, `1e8b82a`, `2f43c76`, `2b7cb38`,
`65df49c`, `0e330a6` and `00905f5`. None is in a commit of mine; every commit named its paths.

## Budgets

| Crate | Line | Change |
| --- | --- | --- |
| board-core | 167/167 | none |
| cad-board | 335/335 | no function: `Step::Keyway` is a variant, so the baseline gains one line and the budget does not move |
| cad-engine | 63/63 | none |
| cad-freecad | 18/18 | none |
| cad-fusion | 14/14 | none |
| cad-inspect | 3/3 | none |
| cad-lower | 7/7 | none |
| cad-mcp | 12/12 | none |
| cad-vocab | 81/81 | none |

Clusters: no new names, since a variant is not one. The review lines are the ones before this item (cad-vocab `check`
17, and the rest as listed by the ratchet).

## Tests

- **New:**
  - `register_a.rs`: `reg_a1_the_bearing_blocks_bore_is_predicted`;
    `reg_a1_holds_on_the_half_nut_and_nowhere_past_its_condition` (a bore short of the far end, and one Ø24 tangent
    to the top, are both left to the kernel); `reg_a2_the_bolt_holes_through_the_bored_block_are_predicted`.
  - `footprint.rs`: `cuts_along_different_axes_cross_outline_by_outline`.
  - `catalogue.rs`: `register_v05_rows_are_predicted_and_the_kernel_agrees` (six steps Predicted and agreed by the
    kernel; the short keyway Settled).
  - `feed.rs`: `the_feeds_section_and_balloons_are_settled_in_the_outline`.
- **Amended:** `lathe_assembly.rs` `the_lathe_builds_what_is_determined_and_waits_on_the_rest` (the bill on the sheet).
- **check-item:** 902 passed, 0 failed, 13 ignored; conformance 48 examples, 0 differ; demos all green;
  substrate-map and euler-catalogue `--check` green.

## Conformance moves (+18, −32), by step

- **Step 1:** `feed-bearing-block` and `feed-half-nut` `feature.bored`, settled → predicted, (10,15,7,9,1,1).
- **Step 2:** both blocks' `feature.bolted`, settled → predicted, (18,27,11,21,1,5). `headstock-housing`
  `feature.feet-holes`, settled → predicted, (56,84,49,78,1,5).
- **Step 3:** `drive-pulley` `feature.keyed`, predicted (22,34,17,22,1,1); `motor-pulley` `feature.keyed`, predicted
  (20,31,15,19,1,1).
- **Liveness and the needs-rehearsal lines that went with them:**
  - feed 5 → 1 (four lines gone);
  - feed-bearing-block 2 → 0;
  - feed-half-nut 2 → 0;
  - headstock 6 → 5;
  - headstock-housing 5 → 4;
  - drive 9 → 8;
  - drive-pulley 4 → 3;
  - motor-pulley 4 → 3;
  - lathe 13 → 12.
- **Step 4:** no fact. The outline is not in the facts.
- **Step 5:** no fact. Its hook rewrote two READMEs.

## Gate timings (store on, every run warm)

| Run | Time |
| --- | --- |
| check-step, steps 1 / 2 / 3 / 4(d) / 4(e) / 5 | 99 s / 98 s / 98 s / 97 s / 10 s / 6 s |
| the register run (`collect` and `report`), after steps 1, 2 and 3 | 125 s each |
| conformance `--record` | 68 s |
| **check-item, once** | **71 s** |

check-item's stage table:

| Stage | Time |
| --- | --- |
| impact map | 1 s |
| check-all | 59 s |
| conformance | 6 s |
| demos | 2 s |
| substrate-map | 1 s |
| euler-catalogue | 2 s |
| register-test | 0 s |
| **total** | **71 s** |

Cold against warm: nothing ran cold this session. Every kernel build was a store hit or a single new run, because
the store's salt does not reach `cad-board`. The cold figures stand as cad-core-018 gave them: the lathe test file
168.8 s cold and 3.15 s warm.

## Deviations (with reasons)

1. **Step 4 stopped between items**, with (a), (b) and (c) not done (above). Cause: the box, and the prompt's "stop
   between them if not".
2. **(e) has no red.** The behaviour was already right: the sheet's parts list names the key. The step is a pin on the
   saved sheet, not a fix.
3. **REG-A2's change is not the one the prompt names.** The groove's `Footprint` already existed. The false crossing
   was the cross-axis box round all outlines (step 2's rule). It also moved a third step, the housing's feet holes,
   which the kernel agrees with.
4. **REG-A3's red is on the kernel, not at check.** The pulley's V-groove before the keyway is the kernel's to say, so
   check alone has no base for `keyed`. The red is the catalogue test with the rule stashed. The rule also adds two
   conditions the re-ruling did not word: open at both ends, and clear of the seam (open question 1).
5. **REG-A1's "the box" is read as one pad of one rectangle with only cuts after it.** Anything else is left to the
   kernel.
6. **A probe test was written into `register_a.rs` while step 1's check-step ran,** and removed while it was still
   running. check-step's `register_a` binary ran the two committed tests only (its log lists them), so the gate ran on
   the committed tree.
7. **Runs beyond check-step and check-item:**
   - the register run three times (the prompt asks for each);
   - one catalogue run with the rule stashed (step 3's red);
   - single test files by name while working.
   - No full suite and no `--no-fail-fast` run.
8. **Seven owner commits landed during the session** (Files). I read them under AGENTS rule 12 as not changing T6.6:
   - V&S Intent and Vision statements (`f3e9584`, `2b7cb38`, `65df49c`, `0e330a6`, `00905f5`);
   - the T7 audit row (`1e8b82a`);
   - T7 standing ruling 5 (`2f43c76`). It binds T7 ("T6 facts stable" across T7) and says nothing about T6.6's own
     moves.

## Open questions

1. **REG-A3's two further conditions.** Should the re-ruled row read "…its floor across the bore's wall, **open at both
   ends of the bore, clear of the seam**, apart from every other earlier cut"? The delta (+8,+11,+3,+3) is the open
   keyway's, and a keyway over the seam is not the same topology. **Recommendation:** ratify. A keyway short of the end
   is already shown to stay the kernel's.
2. **Gap 11 (a), (b) and (c).** Should they resume on the owner's go (a cad-core-019-R2), or be carried as Law 8 rows
   to T7 like the other sixteen? **Recommendation:** carry them to T7. All three are `select` changes, and the
   toolroom lathe will meet them with its own examples. T6.6 can then close and T6.7 begin.
3. **Appendix B and `Step::Keyway`.** `euler-catalogue --check` is green because the catalogue example does not
   enumerate the keyway. Should the example gain the keyway row, and REG-A1's groove-into-a-pad, so Appendix B is
   regenerated in place? **Recommendation:** yes, by the session your go names, since the appendix is the V&S's.
4. **When is a balloon "drawn"?** I settle a balloon where the kernel's page reported it back (`reported`), not where
   the board placed it from the kernel's view (`placed`). **Recommendation:** `reported`, because it is the kernel's
   own fact.

## Findings

- `Board::blank` is false for a body's first pad (no `Blank` fact; it is recorded only for a new body's first solid
  after another). A rule that needs "the first solid" should walk `Order::base`, as `pad_box` and `bore_keyway` do.
- A groove's footprint is the box of its ring (`groove_footprint`: a full circle to its outer radius). A cut inside a
  ring's inner radius always "crosses" it by footprint. `bore_keyway` reads grooves by their ring instead; a general
  inner radius on `Footprint` would let every rule do so.
- The register corpus always shows "1 failed, 1 partial": `spindle-housing-plugged` (the broken-reference demo,
  failing by design) and `headstock-parts` (partial, by design).

**For T6.7** (the README re-read as a stranger):
- A demo README's build figures are generated now. Hand edits are overwritten at the next `--record`, and `demos/run.sh`
  reds a hand edit that disagrees.
- The `facts` block is part of the README; a stranger may take it for decoration.
- The register's "1 failed, 1 partial" is by design; say so where the register is introduced.
- The test outputs land under `crates/cad-engine/target/…` (relative paths in tests), not under `target/`.

## Cleanup

- Removed my `/tmp` logs and copies (check-step, check-item, register reports, the facts copy, the README copy).
- Kept `target/` (11 GB): `df -h ~` shows 615 GB free, above the 200 GB line. The register corpus is in
  `target/register`, and the new test outputs (`reg-v05-*`) are in `crates/cad-engine/target/catalogue-out`; both are
  build output inside a `target/`.
- `crates/cad-engine/target/zz-probe*` came from an earlier session and is left.
- No worktree, database or fuzz target was made.
