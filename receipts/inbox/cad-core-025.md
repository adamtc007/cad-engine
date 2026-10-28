## ID

cad-core-025 — **T7.1, bed, headstock, spindle** (EOP-DISPATCH-CAD-T7 v0.1, row T7.1; rulings on cad-core-023 of 2026-10-27: 6 S4 `:kind taper`, 7 S3 the dowel-pair row, 9 P2; rulings on cad-core-024 of 2026-10-27: OQ5; the owner's edit `d2e56d9`).
- Branch `main`, from `d2e56d9`. Step commit `81641bf` (step 1).
- Not pushed, signed or tagged. Fusion parked.
- The lexicon is 81 and stays 81: step 1 adds a kind, a slot reading and a mate row, and no word.
- **Stopped on the 20-minute box (STOP rule).** Only step 1 landed. Steps 2–9, the conformance `--record` and check-item were not run. The owner says "go" for the rest.

## Done

- **Step 1 (S4), `:kind taper`:**
  - A cone is an interface, given by its gauge `:nominal` and included `:angle`.
  - It resolves on a `taper` sketch feature's face. The check reads one cone; its included angle must match the declared one to 0.001°, and the gauge must be the cone's largest bounding circle (ISO 702: the gauge line is at the large end).
  - Taper in taper is a revolute joint (5); with its flange face it is fixed (6).
  - A mate whose tapers differ in gauge or angle is refused C0067, as a fit's nominal is.
- The spindle's D1-3 nose is `:kind taper` in `examples/toolroom-lathe/spindle.cad`, **Resolved**.
- **Not done in step 1:** the receiver's taper is not Resolved (deviation 2).

### Red then green (step 1)

| | Result |
|---|---|
| Red | `toolroom.rs::the_spindle_nose_is_a_d1_3_taper_resolved_on_its_cone`, with the code stashed: refused at check, `NamedValue { key: "kind", why: NotOneOf { given: "taper" } }` at `spindle.cad:38` (before this, the audit wrote the nose as a journal: C0047). |
| Green | `nose-taper`: kind `taper`, nominal Ø53.975, resolved. The structure test (`toolroom-lathe.cad`, mobility 16) is unchanged and green. |
| Unit | `mate.rs::a_taper_seats_in_a_taper_of_its_gauge_and_angle`: one gauge and angle pair as `Tapers` with joint Revolute. Another angle or gauge is refused `MateRefusal::Taper`. An undeclared angle is open, not wrong. Taper does not pair with journal. |

## Files

All in `81641bf`.

- **Code:**
  - `crates/cad-board/src/interface.rs`: `InterfaceKind::Taper`, `Layout::Cone { angle }` and `Layout::cone`, the cone check.
  - `crates/cad-board/src/mate.rs`: `Mating::Tapers`, `MateRefusal::Taper`.
  - `crates/cad-board/src/solve.rs`:
    - joint rows: taper alone revolute, taper with a face fixed;
    - `Site::Cone`, with its verification;
    - placement: the axis narrowing the seat's way, and the gauge points met unless a flange face says where along the axis.
  - `crates/cad-board/src/assembly.rs`: `InterfaceGeometry::Cone`, placed; `signed` made `pub(crate)`.
  - `crates/cad-board/src/drawing/in_view.rs`
  - `crates/cad-engine/src/parts.rs`: the cone's gauge point and narrowing direction, read from the kernel's cone (Center, Radius, SemiAngle).
  - `crates/cad-vocab/src/pack/interface.rs`: `:angle` required on a taper, refused elsewhere; read as `Layout::Cone`.
  - `crates/cad-vocab/src/types.rs`: `taper` among the interface kinds.
  - `crates/cad-vocab/src/problem.rs`: C0067.
  - `crates/cad-vocab/src/pack/drawing.rs`
  - `crates/cad-mcp/src/answer.rs`: `{"cone": …}`.
- **Tests:**
  - `crates/cad-engine/tests/toolroom.rs` (new test);
  - `crates/cad-vocab/tests/properties.rs` and `walk/mod.rs` (the closed enums' new arms);
  - `crates/cad-mcp/tests/stdio.rs` (the word counts, deviation 5);
  - `crates/cad-engine/tests/impact.toml` (regenerated).
- **Baselines:**
  - `public-api/cad-board.txt`: +9 lines (the variants above and `Layout::cone`);
  - `public-api/budgets.txt`: cad-board 339 → 340 (`Layout::cone`).
- **Toolroom:**
  - `examples/toolroom-lathe/spindle.cad`: the nose exposed as a taper; the `taper` sketch line's end Ø51.2 → Ø51.225, the exact 1:4 over 11 mm;
  - `examples/toolroom-lathe/brief.cad`: one new `let` (below).
- **Not touched:** no owner file, no `.dsl` pack, no T6 `.cad`.

## Tests

- **check-step on step 1:** green at `81641bf`: 66 s, 8 stages, 0 failed (fmt 1, clippy 1, ratchet 5, impact map 0, pure 2, cad-engine 31, cad-freecad 7, cad-mcp 19).
  - Earlier runs on the same tree:
    - run 1 failed at clippy (`shadow_unrelated`, fixed);
    - run 2 failed at the stale impact map (regenerated);
    - run 3 had fmt, clippy (926 s), ratchet, impact map and the pure crates (1838 s) all green, but was killed at the 2-hour limit while compiling the kernel stage.
  - The Mac's load average was 30–40 throughout from other sessions, so these times are load, not the gate.
- **The step's kernel tests by name:** `cargo test --release -p cad-engine --test toolroom`, 2 passed.
- **Conformance:** not run. The toolroom facts for `spindle.cad` will move: its nose is now an interface, resolved, and the sketch end moves 0.025 mm. No T6 example reads any changed file.
- **check-item:** not run (the item stopped at step 1).

## Exit facts of standing ruling 5, as they stand

1. **Packs:** `git diff 15bb723 -- 'crates/cad-vocab/src/pack/*.dsl'` touches `interface.dsl` (the owner's `7c3cafc` comment and `d2e56d9`, which adds the `:angle` slot, the taper gloss and the `:thread` note) and `library.dsl` (the owner's `let`, `3ed9752`). These are the owner's edits only: no existing signature or meaning changed.
2. **No T6 `.cad` edited:** `git diff --stat 15bb723 -- 'examples/*.cad'` is empty.
3. **T6 facts:** `conformance/1.1.4.facts` is unchanged since `15bb723`. The T6 comparison was not re-run this item. Step 1's code changes no existing kind's path: a new enum arm everywhere, and the kind table only gains `taper`.

## Kinds, slots, rows and checks added (Law 8 rows proposed retired)

| Added | Law 8 row proposed retired | Covering test |
|---|---|---|
| `:kind taper` (`:nominal` the gauge, `:angle` included, required) | the carried cone row ("a cone has no kind"; refused C0047 as a round) | `toolroom.rs::the_spindle_nose_is_a_d1_3_taper_resolved_on_its_cone` |
| taper-in-taper → revolute; with a flange face → fixed; gauge or angle differ → C0067 | — (S4) | `mate.rs::a_taper_seats_in_a_taper_of_its_gauge_and_angle` |

## Brief figures this item needed and lacked (new `;; tbd` lets)

- `d1-3-taper-angle 14.25 deg`: the D1 taper's included angle (1:4 on the diameter, 7°7'30" a side). See OQ1.

## Deviations (with reasons)

1. **Stopped at step 1 (STOP rule).**
   - The 20-minute box for step 1 was exceeded by the code itself: S4 reached the kind table, the cone check, the mate table, the joint table, the solver's placement and verification, the kernel-geometry reader and the checker.
   - Then by the gate: over three hours under a load of 30–40.
   - Steps 2–9, `--record` and check-item are not done.
2. **The receiver's taper is not Resolved.** The made carrier body (`carrier-body.cad`) has its receiver along the part's z.
   - The only cut that makes a cone is `groove`, which turns about the sketch's x or y in an `xy` sketch. A cone socket along z can't be cut without re-framing the part (finding 1).
   - Which the receiver is, pilot or taper, is also the owner's A7 (`receiver-register-dia ;; tbd A7 (pilot, or taper?)`).
   - The structure's tbd receiver and the cassettes' registers are left as bore/journal, so the structure's mobility facts don't move before A7.
3. **`:angle` is carried in `Layout::Cone`, not a new `PartInterface` field.** It follows the precedent of `Layout::Pitch` (the belt row): a kind's shape data in the layout. That keeps the plain record `PartInterface` unchanged (rule 14: adding a field means touching ~20 literal constructors) and the surface growth to one fn.
4. **C0067 is reused** for a taper mismatch, as the ruling says ("refused … as fit classes are"). No new code was made.
5. **`cad-mcp/tests/stdio.rs` restated, 80 → 81 and 81 → 82 words.** These two tests were red on `d2e56d9` itself. They counted the lexicon before the owner's `let` entry (`3ed9752`). The fourth check-step run found them, and nothing in step 1 changes a word.
6. **The gate took four runs.** Run 4 is the one recorded: 66 s once the release build was cached. The earlier runs' times are load, not the gate.

## Findings (a finding does not change the plan)

1. **A cone socket can only be cut about the sketch's x or y** (`groove :about x|y` in an `xy` sketch). A part framed with its bore along z, as every plate is, cannot take a taper socket without a face sketch whose axes are known. This is P3's seam, and it bears on the D1-6 socket in `cross-slide.cad` (T7.2).
2. **The ratchet stage (`cargo public-api`) took 1 075 s** under load, against 4 s once cached. That is load, but it dominates a step's gate whenever a crate's surface changes.

## Open questions (each with a recommendation)

1. **The D1-3 angle.** The ruling's text ("included `:angle`, D1-3 … 7.125 deg") pairs the word *included* with 7°7'30", which is the D1 taper's **half** angle (1:4 on the diameter; included 14°15'). **Recommend:** keep `:angle` as the included angle, as ruled, and correct the example to 14.25 deg in `interface.dsl`'s comment (the owner's file). Implemented that way here.
2. **A7, pilot or taper at the receiver:** the owner's, before the receiver is drawn as a taper. **Recommend:** a taper (§5.9 "positive … embrace over useful length"), with `receiver-taper-angle` a new tbd `let`.
3. **The stdio word counts:** accept the restatement. The owner's `let` commit left them red.
4. **"go":** resume at step 1's receiver (after A7), then steps 2–9.

## T7.2 entry list (seen coming)

- The D1-6 socket in the cross-slide and the inverted module nose: a taper along z needs finding 1 resolved (P3's face-sketch axes, step 5) or a re-framed part.
- The rotary table's cardinal datums: `:at` on an axis (cad-core-023 §3.2). Still no line.
- The flush table's tapped matrix: P5 (step 6, not landed) and P6.
- The holders on the table: the dowel-pair row (step 2, not landed) before any holder is written.
- A4, A5 and A6 are the owner's before T7.2.

## R/T

open questions raised 4 · halt no (STOP rule, not a halt) · A.12 bumps 0 · Appendix B checks added 0.

## Cleanup

- No Postgres touched.
- `target/` kept: 587 GB free.
- Removed: `/tmp/cad025-step1.log`.
- No worktree made.
