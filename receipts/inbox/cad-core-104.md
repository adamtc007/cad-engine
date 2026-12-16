# Receipt: cad-core-104 — HALT at S1: F1's fold is not a simple hinge (build)

## ID

cad-core-104, row T9.6 continued. Dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-101" (2026-12-16) and the owner's answers of 22:06 beneath it. Source: receipt cad-core-101, Deviations 1, 5 and 10, Open questions 2, 3 and 6. Branch `main`. HEAD before this receipt: d683c2c.

**HALT at S1, on the prompt's stop condition "F1's folded place cannot be reached by one turn about the joint's landing".** No turn about any line parallel to the pod beam's length reaches F1's folded place. In fact no single turn about any line in any direction reaches it. The figures are under "The halt". It means the fold is not a simple hinge, which the owner should see.

Nothing is built. S1, S2 and S3 are not started; the stop condition says go no further, so S2 (the slider's rest) and S3 ("held more than once" only where held) are not built either, though neither depends on S1.

**Not pushed.** The item halted, and the gate was not run (rule 19). Commits not mine also lie on `main` past `origin/main`: cad-core-103's six (846c399 to d683c2c) and e0bf286.

**No build has any of this item.** The figures below are from the committed tests at d683c2c and from `crates/cad-vocab/src/brief/boxes.rs` as it is there.

## Done

- Found, before writing the fixture, that S1's required result cannot exist. A turn about the pod beam's length leaves every x unchanged, but the folded place is 2400 mm back along x.
- Checked the reading against the code. `boxes::motions` takes a leg's direction in the frame of the part the joint goes to (the pod beam). The report prints that length as "+ toward its right", and the beam's right lies along +x.
- Wrote this receipt. Nothing else changed.

## The halt

**What F1 says today.** These are from `f1_the_place_in_a_state_comes_from_the_value` and `f1_the_joint_its_legs_and_its_rest_are_listed`:

```
joint  proa.beam-fold: fold, about the pod beam's length 90 deg (+ anticlockwise seen from its right),
       along its length -2400 mm (+ toward its right), along its height 275 mm (+ up)
       at rest, on its right from the left
pod beam             x 0..2400     y 0..300   z 0..250
ama beam, deployed   x 2400..4800  y 0..300   z 0..250    centre (3600, 150, 125)
ama beam, folded     x 0..2400     y 25..275  z 250..550  centre (1200, 150, 400)
```

Read aloud: deployed, the ama beam carries on from the pod beam's right end, end to end. Folded, it lies on top of the pod beam, along it and turned on its side. It is centred across the pod beam, its 300 mm standing up.

**One turn about length cannot do it.**
- The pod beam's length is x. A turn about any line along x moves nothing in x, wherever that line is. The landing is only where the line passes through.
- So turned about length, the ama beam stays at x 2400..4800, wherever the hinge is put. Folded wants x 0..2400.
- The turn can be made right across the beam. A 90 deg turn about a line at y 12.5, z 262.5 brings the beam's section to y 25..275, z 250..550. That line is 12.5 mm above the pod's top face and 12.5 mm in from its y-0 side. That is not an edge of either beam.
- With the hinge on the pod's top edge (y 0, z 250), the same turn gives y 0..250, z 250..550: flush with the y-0 side, not centred.
- In every case the 2400 mm back along x is still needed.

**No single turn about any line does it.**
- Folded, the beam's section is 250 wide and 300 high, and its length still lies along x. Only four proper turns of the beam's own axes give that:
  - a ±90 deg turn about x, which keeps x, as above;
  - a half turn about (0, 1, 1);
  - a half turn about (0, 1, -1).
- A half turn moves a point only square to its axis. But the centre must move by (-2400, 0, 275), and that has a component along each of the two diagonals (±275/√2).
- So the fold is a screw (a turn together with a slide along it), not a hinge. The three-leg form says it as one: the turn and the slide along length.
- The brief agrees. Its considered linkage is "a linkage whose path turns the ama on its side **as it swings over the pod**": two motions.

**What the owner might rule** (not chosen by me):
- (a) **F1 keeps legs.** One turn about length and one slide along length -2400 mm, the turn through a line 12.5 mm above the pod's top and 12.5 mm in from its y-0 side. This needs the pivot ruling (S1's code), and the pivot is not an edge.
- (b) **The folded place moves to what a hinge gives.** A real hinge on the pod's top edge at its right end, `:about width 180 deg`, gives the ama beam folded at x 0..2400, y 0..300, z 250..500. That is on its back over the pod, not on its side: a different design.
- (c) **Two joints in series.** A hinge about width and a roll about length, each a simple hinge with its own landing. That needs an intermediate part, and so a change to the design.

**F3, F5 and F6** were not reached. One note for whoever builds the pivot: `settings_in_series_compose` in `brief_movement.rs` turns `kit.wrist.roll :about length` with the landing at the hand's bottom face, not its centre. Turned about the landing, its "set" box changes from `x 190..210 y 150..250 z 130..190`. That test's figures will move with the ruling, and so will the leaning turn's in `a_leaning_turn_is_placed_where_it_is_a_quarter_turn` (its landing is at the head's bottom face).

## Files

- `receipts/inbox/cad-core-104.md` (this receipt). No other file is touched.

## Tests

- **No test was written or run, and no gate was run.** No code or fixture changed, so nothing could reach a test. check-step and check-item have nothing to prove on a receipt alone.
- The S1 fixture was not written red. The halt was found by reading the committed figures and the turn's frame in `boxes.rs`, before the fixture: the one-leg form's required folded place does not exist to assert.
- The owner's files are untouched, so they read byte for byte as before: both frozen briefs, both proa designs, the lathe's brief and the committed domains. No recorded fact of any corpus was rebuilt.

## Deviations (with reasons)

1. **S2 and S3 are not built**, though they are independent of S1. The prompt's STOP says "write the receipt and go no further".
2. **No fixture was written red first.** Its required result is shown not to exist by the arithmetic above; a red test of an impossible figure would have proved nothing more.

## Open questions

1. **F1's fold is a screw, not a hinge.** Which of (a), (b) or (c) above is wanted? Or another folded place?
2. **May S2 and S3 go ahead without S1?** The slider's rest and "held more than once" only where held do not depend on the pivot.
3. **Is the turn about the landing still the rule for every turn?** The owner's 22:06 answer holds whatever F1 becomes. It moves the figures of two kit tests (named under "The halt"), F3's swivels possibly, and any joint whose landing is not at the moving part's centre line.

## R/T

3 open questions raised · halt yes · A.12 bumps 0 · Appendix B checks 0.

## Notes for a later session (AGENTS rule 18)

- **Where a turn is taken.** `boxes::motions` composes each leg: `rot = mul(turn_about(d, by), rot)` for a turn, `slide += d·by` for a slide. `d` comes from `movement::direction(l.axis, f.tilt)` in the frame of the joint's `to` part. The result is applied about the moving part's own centre by the `relate` closure in `arrangement()`. The pivot ruling changes that closure: turn about the landing point, not the centre.
- **What fixes the landing point.** It comes from the joint's connection: `:on … :from … :at …`, `Arrangement.sites`, and the offset functions near `boxes.rs:402` and `:424`.
- **The F1 figures.** For one turn about x of the deployed ama beam to land centred on the pod beam, the line is at y 12.5, z 262.5. It reaches only the section, never x.

## Cleanup

Nothing needed cleaning. No file was made outside this receipt, nothing was built, no database was touched and no worktree was made. The untracked `briefs/proa.cad.bak`, `domains/proa_v3.cad` and the `.DS_Store` files are not mine and were not touched.
