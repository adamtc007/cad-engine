## ID
cad-core-035-R7 — dispatch EOP-DISPATCH-CAD-T5, T5.4's refusal census, `groove`, tranche T5, on "Rulings on cad-core-035-R6" items 2 and 3 (2026-11-01, `a7dabd9`). Branch main, code `a5d56fe`, `5cd015e`, `a3e5f53`, not pushed. **Stopped at the box. No Law 13 halt** (no `.cad` source or word changed).

## Done
**`groove` is `Built` on Fusion on `tailstock-quill`, and both pulleys are `Built` with it. `spindle` goes as far as its slot and stops there, named. Two terms of the no-seam profile were wrong for cuts on a turned body; both found by mismatch and fixed from measurement.**

### First commit (`a5d56fe`): the salt
`run_cache_salt_files` now leaves `*.profile`, `fusion-*` and `.DS_Store` out of `substrate/`; the check-step self-test holds that the table has no profile or `fusion-` file in it and still has `substrate/1.1.4.json`.
- **Red:** the old function lists 2 such files; the new assertion counts them (2 on the old code, 0 now).
- **Salt held:** the salt hash before, after appending a line to `fusion-2706.1.17.profile`, and after reverting it, is the same three times (`ad4e25c6…`).
- **`.DS_Store` was in the salt too** (`find substrate -type f`), so a Finder-made file in `substrate/` would also have gone the store cold. Left out in the same line; stated as a deviation below.
- **Times (check-all):** before, from R6: cold 685 s, warm 73 s, and cold at every box. After: this box's one cold run was check-step's `cad-engine` stage, 735 s (the salt moved once, with this commit, and a `cad-board` change reaches the whole crate). Then the profile was edited (13 rows, `a3e5f53`) and **check-all ran warm: 99 s**. check-step on the first commit: 7 s.

### Red, then green, live
Red, the four turned designs run through the loop on Fusion before the emitter had the word (`SURVEY` test, scratch, removed):

    spindle: Failed [Kernel("…relieved is not emitted: the word is not written yet")]
    tailstock-quill: Failed [Kernel("…bored is not emitted: the word is not written yet")]
    drive-pulley: Failed [Kernel("…bored is not emitted: the word is not written yet")]
    motor-pulley: Failed [Kernel("…bored is not emitted: the word is not written yet")]

### Which design serves (said, as ruled)
**`tailstock-quill`**: three features, the groove its only new word, and its bores are the case with a cone, a drift and a thread bore from the axis. `spindle` has the smaller groove (a ring relief) but needs six more words after it; the pulleys have three grooves each. The pulleys and the spindle go in the second commit.

### What was written
`Feature::Groove` is `Feature::Revolution`'s cut: the same axis (a world axis, a full turn), `CutFeatureOperation`, the body named by `participantBodies` (the Fusion trap of R3). A groove with no body before it, or a revolution onto one, is refused by name. Unit test: `a_groove_is_a_revolution_cut_from_the_body_before_it`. (Written with the code, so it did not fail first; the red is the survey above.)

### Green (`crates/cad-engine/tests/fusion_loop.rs`, `a_groove_on_its_own_design`, verbatim, cut)

    tailstock-quill: Built rounds 2 failures []
    tailstock-quill: valid true solids 1 volume 173193.8503 bbox [160.0, 40.0, 40.0]; OCCT volume 173193.8503 bbox 160.0000,40.0000,40.0000; kernel Some("2706.1.17")
    tailstock-quill: quill Facts { … Euler { vertices: 2, edges: 2, faces: 3, loops: 4, shells: 1, genus: 0 } } Predicted
    tailstock-quill: bored Facts { … Euler { vertices: 8, edges: 8, faces: 8, loops: 16, shells: 1, genus: 1 } } Settled
    tailstock-quill: keyed Facts { … Euler { vertices: 16, edges: 20, faces: 13, loops: 22, shells: 1, genus: 1 } } Settled

The volume is the design's hand figure, 173193.85 (its header). `bored` is `Settled` on Fusion **and on OCCT**: the board holds no prediction for a bore with a cone in it on either kernel; so there is no Fusion-only mismatch to quote for it. The kernel's own report (`RESULT feature.*` lines) was read through the test, not re-sent and quoted separately: see deviation 3.

### The profile rows (`substrate/fusion-2706.1.17.profile`; the live tests hold each step to its row)

| Design | Step | Word | B-rep | STEP | Seam term |
|---|---|---|---|---|---|
| tailstock-quill | quill | revolve | (2,2,3,4,1,0) | (2,3,3,3,1,0) | (0,-1,0,+1,0,0) |
| | bored | groove | (8,8,8,16,1,1) | (8,12,8,12,1,1) | (0,-4,0,+4,0,0) |
| | keyed | pocket blind | (16,20,13,22,1,1) | (16,24,13,18,1,1) | (0,-4,0,+4,0,0) |
| drive-pulley | pulley | revolve | (4,4,5,8,1,0) | (4,6,5,6,1,0) | (0,-2,0,+2,0,0) |
| | bored | groove | (6,6,6,12,1,1) | (6,9,6,9,1,1) | (0,-3,0,+3,0,0) |
| | recessed | groove | (10,10,10,20,1,1) | (10,15,10,15,1,1) | (0,-5,0,+5,0,0) |
| | grooved | groove | (14,14,14,28,1,1) | (14,23,14,19,1,1) | (0,-9,0,+9,0,0) |
| | keyed | pocket blind | (20,24,17,30,1,1) | (20,32,17,22,1,1) | (0,-8,0,+8,0,0) |
| motor-pulley | five rows | | in the table | | |

13 rows. Each groove's term is one seam per periodic wall it leaves (the bores' cone, drift and thread bore; the pulleys' bore, recess, vee): STEP counts the seam edge Fusion's own B-rep does not, so edges −n and loops +n.

### Carved, from the shapes before and after (the cut's walls)
Fusion keeps no history (`topo.history none`); `carved` comes from `Shape::marked_from`. Compared against OCCT's history-derived marks, face by face, on the quill:

- `quill`: equal (nothing carved).
- **`bored`: Fusion marks five faces carved, OCCT two.** Fusion's five are every wall the cut made (the socket's cone at x 36.49, the annulus where the socket ends at 76, the drift at 98, the annulus where the thread bore begins at 120, the thread bore at 140). OCCT marks 36.49 and 140 only. Quoted:

        Fusion: 120 true, 140 true, 36.49 true, 76 true, 98 true
        OCCT:   120 false, 140 true, 36.49 true, 76 false, 98 false

- **`keyed`: Fusion ten, OCCT six** (OCCT leaves the keyway's floor and the same three bore faces unmarked).
- By geometry Fusion's are the right ones: each is a wall of the cut. The test holds OCCT's marks to be among Fusion's, and the counts (5/2, 10/6), so a change on either side shows. **This is a mismatch with OCCT's history, not with the geometry; whose is right is the owner's reading (OQ1).**

### The other three turned designs, each named

| Design | Result | Where |
|---|---|---|
| `tailstock-quill` | **Built** | volume equal to OCCT's |
| `drive-pulley` | **Built** | volume 136363.4534, equal to OCCT's; `keyed` Predicted |
| `motor-pulley` | **Built** | volume 39519.1024, equal to OCCT's; `keyed` Predicted |
| `spindle` | **stopped at a word** | `slot is not emitted: a line or arc on a turned frame`: a sketch of lines (a rectangle) placed on a face of a turned body (the nose end). Its circle on the flange face, its groove and its keyway are past. |

### Two mismatches the survey found, quoted (the prediction on the no-seam profile)
With the groove in, three designs failed at `keyed`, a pocket in a turned body: not a word, a prediction. Quoted:

    spindle keyed:      predicted (28,32,24,42,1,0)  reported (26,30,24,42,1,0)     V −2, E −2
    drive-pulley keyed: predicted (22,25,17,31,1,1)  reported (20,24,17,30,1,1)     V −2, E −1, L −1
    motor-pulley keyed: predicted (20,23,15,27,1,1)  reported (18,22,15,26,1,1)     V −2, E −1, L −1

**Two causes, two terms, each in the profile's delta (cad-board `delta.rs`), the form R3's OQ1 ruled a prediction fix:**
1. **A cut whose plane touches a cylinder (`Step::Touch`)**: the board's note says OCCT "leaves a vertex where that line meets each end wall's arc (FreeCAD 1.1.4, the spindle's keyway)", two vertices and two edges. Fusion leaves none: exactly the spindle's −2, −2. Under `Unseamed` the term is zero. Red: `a_touch_splits_an_edge_on_occt_and_nothing_without_a_seam`.
2. **A keyway open at both ends of a bore (`Step::Keyway`)**: it breaks the bore's wall through, so with no seam the wall is one loop round the notch. Its own per-wall term (E −1, L +1) is then paid twice over: the measured delta is (+6,+10,+3,+2) against OCCT's (+8,+11,+3,+3), so the `Unseamed` delta is (6,10,3,2,0,0). Exactly both pulleys' (−2,−1,−1). Red: `a_keyway_open_at_both_ends_leaves_no_seam_term_for_the_wall_it_breaks`. The Euler ledger balances both ways (8−11+3−3 = 6−10+3−2 = −3).

OCCT's deltas are unchanged. After both, the three failures are gone: the spindle goes on to its slot, the pulleys are Built.

## Files
- `scripts/gate-lib.sh`, `scripts/check-step.sh`: the salt and its self-test (`a5d56fe`).
- `crates/cad-fusion/src/emit.rs`: `Groove` (the revolve's cut, body named); unit test.
- `crates/cad-board/src/delta.rs`: the `Unseamed` terms of `Step::Touch` and `Step::Keyway`; two unit tests. No public surface change (`public-api` equal, budgets unchanged).
- `crates/cad-engine/tests/fusion_loop.rs`: two live tests. `crates/cad-engine/tests/impact.toml`: regenerated (twice: a new design in the live test's set).
- `substrate/fusion-2706.1.17.profile`: 13 rows.

`git diff a7dabd9 -- examples crates/cad-vocab/src/pack` is empty: no design, word or source changed, and no new corpus file this time.

## Tests
- check-step per commit, 0 failed: **7 s** (`a5d56fe`), **42 s** (`5cd015e`; a stale impact map failed it once first, regenerated), **810 s** (`a3e5f53`; `cad-engine` 735 s, the cold run, see above).
- **check-item green on `a3e5f53`, once: total 143 s**, 10 stages, 0 failed (check-all 99 s warm, conformance 28 s), 134 test-result-ok lines, conformance **0 facts differ on both corpora** (t6 53 examples, toolroom 49).
- Live, `CAD_FUSION=1`, serial, on `a3e5f53`: `fusion_loop` **17 of 17** and `fusion.rs` **3 of 3**.

**Cleaned:** the scratch survey test (removed from the tree), `target/fusion-out/loop` (3.3 MB), the gate logs in `/tmp`. Repo `target/` kept: 586 GB free.

## Deviations (with reasons)
1. **Two prediction terms changed, which is more than the ruled box asked.** They were found by the pulleys' and the spindle's mismatches, not chosen, and sit under R3's OQ1 ruling (a prediction fix, the term a row until T5.5). Each is fitted to the measurements: the Touch term to one design (the spindle), the Keyway term to two (both pulleys), one kernel version. `Unseamed.verified()` stays false.
2. **`.DS_Store` left out of the salt** beside the profile: the ruling was the profile and `fusion-*` only. Same line, same cause (a file that is not an input moved the store). It was in the salt list (`substrate/.DS_Store` is untracked here); I did not measure that it moved the store before.
3. **The Fusion `RESULT` lines for the groove steps are not quoted raw.** I did not re-send `sent.py` and keep the report; the quoted lines are the test's own output (the facts read from that report, the volume and the rows against STEP). The raw report is a re-send away.
4. **The unit test for the groove did not fail first;** the red is the live survey (all four designs, "not written yet"). Same as the datum and chamfer boxes.
5. **The `Settled` steps on the quill and pulleys carry no Fusion-only prediction to check;** the board predicts neither cone bores nor the recess on either kernel. The seam rows are the whole of what the loop says about them.
6. **check-step cost 810 s on the delta commit.** A `cad-board` source edit reaches the whole `cad-engine` crate by the impact map, and the store was cold for the salt's one move. Stated as a number, per R5's ruling on OQ3; it should not recur on a profile-only commit.

## Limits, stated
- **Groove is written for a turned body only:** a world axis, a full turn, the first feature the revolve. A groove into a pad (the board's `pad_bore` case) is not reached by any design.
- **A ring groove has no row of its own.** A groove that cuts a spindle's relief (a ring off the axis, `spindle`'s `relieved`) was passed by the spindle (no mismatch) but the spindle stops later, so that class has no row of its own yet.
- **The spindle's later steps are unmeasured:** `bolts` (circle on the flange face, polar) and `drive-slots` (24 polar) lie past the slot.
- **OCCT's `carved` marks are the history's, which is incomplete on a groove.** Fusion's are derived and complete by the wall test; I did not check them against a second source.

## Open questions
1. **`carved`: is OCCT's under-marking of a groove's walls a finding for the V&S?** Fusion marks every wall of a cut; OCCT's history marks two of five (bores) and six of ten. Nothing reads the difference today (the words select by name). Proposed: state it in the V&S beside the other kernel differences; no code change.
2. **The spindle's stop:** a sketch of lines on a turned frame (`slot`). Is it the next word, ahead of `fillet`, nested loops and pad-onto-body, by the census order? It unblocks `spindle` and, with the bolts and slots after it, tests the polar pattern on a pocket of a turned body.
3. **The two prediction terms:** keep as written (fitted to measurement, row until T5.5), or hold the `Unseamed` profile unpredicted for a pocket in a turned body until more designs say? I kept them since the alternative is a Failed build.

## R/T
Open questions raised 3 · halt no (box stop) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: this touches neither money nor the universe.
