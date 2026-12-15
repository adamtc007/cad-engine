# cad-core-074 — the public surface narrowed: names only a crate's own tests read

## ID

cad-core-074, branch `main`, from `9659add`. Commits: 6d5472e (slice 1), 377eac4 (2), 6fcfc33 (3), ac52121 (4), the slice 5 commit after it, and this receipt. `scripts/check-item.sh` passed on the item's own run (check-item total 146s, 11 stages, 0 failed). **Pushed** to `origin/main` (rule 19), with this receipt.

## Done

Each crate's slice ran check-step green with the ratchet green; check-item once at the end.

1. **cad-vocab:** 11 names behind `test-fixtures` (`cfg(any(test, feature = "test-fixtures"))`, the feature that already existed): `Concept::{connections, arrangements, questions}`, `Connection::{name, ends, holding}`, `Arrangement::{clearances, envelope}`, `Realised::text`, `SketchItem::offset`, `Read::problems`.
2. **cad-engine:** feature `test-fixtures` added, with a self dev-dependency as cad-vocab does. 4 names behind it: `build_file`, `build_file_from_step`, `build_file_within` (their `api::build` re-export is now under the feature) and `Outcome::shapes`. `Budget::new` and `Budget::facts_from_step` (pub(crate)) took the same cfg, since only those entry points used them and `dead_code` fired.
3. **cad-fusion:** feature added the same way. 4 names behind it: `Fusion::new`, `Fusion::reply`, `Plan::new`, `SheetNotEmitted::sheet`.
4. **cad-freecad:** feature added the same way. 1 name behind it: `body_to_python` (the `api` re-export too).
5. **The twelve of cad-core-073**: two deleted, ten kept with a rule (table below).

## Files

`crates/cad-{vocab,engine,fusion,freecad}/{Cargo.toml,src/…}`, `crates/cad-board/src/{assembly,word,plate}.rs`, `public-api/{cad-vocab,cad-engine,cad-fusion,cad-freecad}.txt`, `public-api/budgets.txt`, `Cargo.lock` (the two self dev-dependencies; cad-engine's came into the slice 3 commit, since slice 2 did not stage it).

## Tests

check-step green on each slice (timings: 134s, 103s, ~110s, 702s, 157s; slice 4's 702s was a cold kernel run after cad-freecad changed). check-item: 1,257 passed, 0 failed, summed from the `test result` lines of its run; cad-core-071's receipt ruling says 1,258. The fall is 1, the one test deleted in slice 5. (The two sums may be made differently; the one-test difference is what I can see.) Conformance 0 differ; both appendices `--check` green. No test stopped running or dropped out of the impact map: every crate's integration tests get the feature from its own dev-dependency.

## The table

| crate | budget before | after | names moved | names left, and why |
|---|---|---|---|---|
| cad-vocab | 125 | **114** (not 98) | 11 of 27 | the rest stay public: names the crate's own `src` calls, which a feature gate cannot hide: `Arrangement::{state, taking, boxes, closures, overlaps, verdicts, requirements}`, `Concept::{unchosen, not_carried, preferred, standing, side_by_side, vision_and_scope}`, `Profile::{circle, rect}`, `check_chosen`, `check_with`; and `Concept::nodes`, read by cad-engine's `tests/proa_platform.rs`. (My count of what was listed differs from the audit's 27: the audit's "Concept 8" and mine of ten methods do not name the same set; the budget 114 is the ratchet's count.) |
| cad-engine | 66 | **62** (not 58) | 4 of 8 | `Candidate::mark`, `Outcome::mass`, `normalised_document` are called by the crate's own `src` (deliver, parts, conformance). `Outcome::not_emitted`: the field behind it is read only by that accessor, so with the accessor gated the field is dead code; gating the field would touch every write site. |
| cad-fusion | 18 | **14** | 4 of 4 | none |
| cad-freecad | 7 | **6** (not 5) | 1 of 2 | `run` is called by `kernel.rs`. |

The budgets are the true counts from the ratchet. The prompt's 98, 58 and 5 assumed all 41 names move; the rest of the 41 stayed, by the compiler's reading, as the prompt's "if the compiler disagrees" clause allows. The prompt names readers as "another crate, an example, a script"; a call from the crate's own library code is the same case (leave the name, say so), so I went on. **A later item could still narrow these** (e.g. a test-only wrapper, or a pub(crate) body plus a fixtures-only `pub` function); that needs a signature or code shape change, which this item forbids.

### Slice 5, name by name

| name | kept / deleted | tests | rule or reason |
|---|---|---|---|
| `Envelope::volume` | **deleted** | the two `volume` asserts in `an_envelope_is_a_box_from_the_origin_or_a_cylinder_on_z`; the test stays for its `bbox` asserts | no V&S rule named; arithmetic only |
| `Word::gloss` | **deleted** | `plate::every_stub_word_has_a_gloss` removed (the one test removed) | the real lexicon's glosses are checked in cad-vocab; this pinned a stub list |
| `sketch_geometry_table` | kept | `sketch_geometry_table_matches_v_and_s` | the V&S DoF table of sketch geometry (AGENTS rule 9, T1 entry gate: "the DoF table") |
| `constraint_table` | kept | `constraint_table_removes_one_or_two` | the V&S DoF table of constraints |
| `Layer::number`, `Layer::tier` | kept | `layers_number_as_the_v_and_s_board_table_with_its_tiers` | the V&S board table: ten layers, their numbers and tiers |
| `TopologyKind::is_element` | kept | `six_topology_elements` | the V&S periodic table: six topology elements, Compound a container (rule 9: element kinds) |
| `EdgeKind::layer`, `EdgeKind::crosses_tiers` | kept | `edges_cover_every_layer_and_only_references_cross_tiers`, `profile_and_base_edges_belong_to_features` | the V&S board table's layers and tiers: every layer has an edge kind, only face and edge references cross tiers |
| `AssemblyDof::check` | kept | about 12 ledger tests in `ledger.rs` | Law 9: ledgers are invariants (the balance read) |
| `select::resolve` | kept | the `select.rs` resolution tests, all through `ask` | Law 10: Resolved / Ambiguous / Lost; deleting it deletes the resolution tests of `resolve_at` |
| `Unemittable::object` | kept | about a dozen tests in `cad-fusion/src/emit.rs` | Law 8: explicit gaps; each refusal names the object it refused |

The ten kept are listed for the ruler to decide, as the ruling asks. I judged a rule "nameable" where a test's own name or comment says so (V&S board table, periodic table, DoF table) or where it is a Law; the weakest are `select::resolve` and `Unemittable::object`.

## Deviations (with reasons)

1. **Budgets 114 / 62 / 6, not 98 / 58 / 5**, for the reason in the table. Not a stop: no signature, test or text changed.
2. **`Budget::new` and `Budget::facts_from_step` (cad-engine, pub(crate)) gated** with the same cfg, which no list named. Without it `clippy -D warnings` failed with `dead_code`.
3. **`Envelope::volume`: the asserts were deleted, not the whole test**, as the test also pins `bbox`.
4. **`Cargo.lock` for cad-engine's self dev-dependency went in slice 3's commit.**
5. The `probe` method: to find readers outside, I gated each name under a feature nobody enables and ran `cargo check --workspace --all-targets --keep-going`; the errors outside the crate and its own tests were the readers. Feature unification inside a plain workspace build hides them otherwise.

## Open questions

1. The ten kept names of slice 5: right to keep, by the rule named for each?
2. The names left public because the crate's own `src` calls them (table): leave, or take them up in an item that may reshape them?

Notes for a later session: a name read only by a crate's tests but also called by its library can't go behind a feature; that was the larger part of the 41. cad-engine/fusion/freecad now have `test-fixtures` and a self dev-dependency; a new integration test there needs nothing more.

## Cleanup

Scratch files in `/tmp` only (`gate.py`, `ungate.py`, step outputs); no fuzz, database or worktree made. `df -h ~` shows 444 GB free (over 200 GB), so `cargo clean` was not run and `target/` is kept.
