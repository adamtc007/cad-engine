## ID

cad-core-001 · branch `main` · HEAD `5abeace` · pushed: no.

- **Parent:** EOP-DISPATCH-CAD-T4, item **T4.1** (board-core extracted). It carries cad-core-000 rulings 1, 2 and 4, the kernel profile for Euler deltas (ruled 2026-10-22 in conversation, recorded below), and the outline (ruled 2026-10-23, V&S "The outline").
- **Commits:** six step commits, the first on `c160c06`:

  | Step | Commit |
  | --- | --- |
  | 1 | `f5d8fa6` |
  | 2 | `95b20d7` |
  | 3 | `574fc24` |
  | 4 | `5352665` |
  | 5 | `388364b` |
  | 8 | `5abeace` |

  - Step 6 (CA on paper) is this receipt's section of that name.
  - Step 7 is the conformance re-record and check-item.
- **Owner commits during the session:** nine landed between steps 1 and 2 (`835ddf5` … `b670d0b`): Selection, imported parts, naming rules, the outline, "the board is the taxonomy", Snapshot and intent, Intent, T4.6, and "How this is built".
  - Each was read before the next step was committed (rule 12).
  - `36bf6e7` amended T4.1 to carry `outline(path)`. Asked how to treat it, the owner answered: add it as a step. That is step 8, done before check-item (deviation 1).
- **Kernel profile, ruled 2026-10-22 in conversation, recorded here:**
  - OCCT is the profile in use.
  - Appendix B prints the profile beside each row.
  - A second, unseamed profile (Parasolid, ShapeManager) is declared, with its bore and boss deltas, marked unverified.
  - No word changes.
- **check-item:** passed at `5abeace` + the conformance record, as one invocation of `scripts/check-item.sh`: 652 passed and 10 ignored per profile; conformance 0 of 14 differ (see Tests).

## Done

**No halt.** `board-core` is the board engine with no domain in it:
- one typed table over a schema, typed handles and the six operations;
- `Resolution` and `Query`;
- the Order with its cursor and the generic queries;
- `legal_moves`, BLAKE3 content hashes and the outline;
- the three traits Schema, Oracle and Order (cad-board implements Schema and Order; see deviation 8 on Oracle).

cad-board runs on it. Dependence is edges, `legal_moves` covers every word, validity is read once per content hash, the run cache can outlive a build, part files are confined to the project, and the Euler deltas carry a kernel profile. `outline(path)` reads the design as one tree, down to the sketch elements and across part files.

| Step | Commit | What |
| --- | --- | --- |
| 1 | `f5d8fa6` | board-core, the crate: table, handles, operations, Resolution, Order, Moves, Oracle, red then green on a toy schema. |
| 2 | `95b20d7` | cad-board on the core. Depends-on as edges. `legal_moves` over every word. The walker's 50 stops fall to 0. |
| 3 | `574fc24` | Content addressing (BLAKE3). The run cache keyed by it and allowed to outlive a build on disk. Validity once per content hash, the tip's every round. |
| 4 | `5352665` | The kernel profile for Euler deltas. Appendix B regenerated. |
| 5 | `388364b` | Part files a design names are confined to its project root (cad-core-000 ruling 2). |
| 6 | (this receipt) | CA on paper: its Schema, Oracle and Order; the core queries in CA; the gaps; UBO. |
| 8 | `5abeace` | `outline(path)`: the core query, cad-board's tree, the engine's graft of part files, the MCP `outline` tool. |
| 7 | (this receipt) | Conformance re-recorded (three facts of one example, below). `check-item.sh`, once. |

**Step 1 — board-core.**

- **The table.** `Table<S: Schema>` holds `Row`s (record, facts in canonical order, resolution) and typed `Edge`s.
  - Rows of the ordered kinds are numbered by their place in the order; the rest are numbered among their kind.
  - Edges are kept by kind, so two tables built in a different layer order are equal.
  - `link` never makes an edge twice.
  - `relink` replaces a node's edges of one kind, for edges a node derives from facts that narrow (deviation 2).
- **Handles.** `Handle` and `Node`, plus `Stored`, whose hooks are the layer's checks and derivations: `unknown`, `admit`, `edges`, `incoming`, `initial`, `added`, `fact`, `recorded`, `resolve`.
- **Operations.** `Ops` (the six operations plus `link` and `edges`) applies to any board that `Holds` a table.
- **The traits.**
  - **Schema:** `Kind::ordered`, `Record::kind`, and `Fact` with `replaces`, `rank`, `tier`, `apply` and `query`. Also `Resolved::query`, and `EdgeKind` with `ALL` and `carries_dependence`, which says which end rests on which.
  - **Order:** `state_at`, `stands`, `base` and `made_at`, with the generic queries provided over dependence: `before`, `after`, `tip`, `depends_on`, `dependents`, `live_through`, `settled`, `producer`, `pending`, `blocked_by`, `blocked_upstream`, `first_blocked`, `queries` and `resolves_at`.
  - **Moves:** `verdict` and `legal_moves`, with `Verdict<Why, Step>`.
  - **Oracle:** `realise` up to a cursor and `resolve` at a version, with its `Validity` capability (`Analyzer | FeatureHealth | RegenerationOnly`).
- **Fact tiers.** A fact says its tier: `Tier::Source` or `Tier::Oracle`.
- **Moved from cad-board unchanged:** `Resolution`, `Candidates`, `LostReason`, `Query`, `Binding`, `Rebind` and `Cursor`.
- **Tests.** Red then green on a toy schema of two kinds (steps; references made of a step at a cursor), test-only. No core type knows a CAD kind.

**Step 2 — cad-board on the core.**

- **What cad-board provides.**
  - `Cad` is the Schema. `NodeKind` is public, as the core's row tag. `Record`, `Fact` and `Resolved` are reached only through the typed handles (deviation 6).
  - Every handle is a core `Handle`, with its layer's checks as `Stored` hooks.
  - `Board` holds the table and is the Order: a feature stands at the tip unless suppressed and is built on the tip before it; a reference was made at its cursor.
  - `Board` is also the Moves.
- **Facts by tier.**
  - *Source:* profile, cut, pattern, frame, footprint, pending (a hole), title block, placement, ground, items, settled.
  - *Oracle:* solved, state, check, geometry, measured, stub, placed, balloon placed and reported.
- **Dependence is edges** (cad-asm-005 ruling 2; cad-asm-006 OQ5). `dependents` and `live_through` are pure core queries.
  - A reference `depends-on` what it is made of.
  - A pattern `depends-on` its source.
  - A pocket `depends-on` the pad its depth was judged blind into, or whose `?` it is carried past.
  - A cut or dress-up `crosses` (a new edge kind, deviation 2) each earlier one its footprint meets, or every one until it has a footprint. These edges are relinked as facts narrow them.
- **`blocked_by` is memoised.** Following dependence once per path was exponential on crossings: the generator went 0.65 s → 10 min. With memoisation it takes 1.1 s, and a 40-step dense test guards it.
- **`legal_moves` over every word** (cad-core-000 ruling 4).
  - `Word` grows 6 → 40: one per lexicon word that makes or records a node. The nine that only make stack values are ruled by their signature (deviation 3).
  - Every such lexicon entry `:binds` its word, and the checker asks the same verdict:
    - the feature words before their operands;
    - the rest once their operands type, and only when none is a stand-in (step 5's fix);
    - `bom`, `assembly` and `bom-table` keep their messages.
  - A fillet or chamfer is legal on a solid, because its phrase names the edges (`Why::NoEdgeReference` gone).
  - A face word's verdict rests on the sweeps that have that face:
    - `bottom-of` for a sweep from nothing;
    - the four sides for one four-sided outline drawn square to z;
    - Legal with no dependencies on a board holding a part or a view group (an assembly drawing).
- **The walker takes its moves and faces from the board and tries every face.**

  | Generator: seed 1, depth 40, 300 walks | Before | After |
  | --- | --- | --- |
  | Walks stopped early | **50** | **0** |
  | Mean moves | 39.2 | 40.0 |
  | Refused on the way | 0 | 0 |
  | Time | 0.65 s | 1.1 s |

  - Face words now used, from the 10-minute run before the memo fix: bottom-of 321, back-of 235, left-of 206.

**Step 3 — content addressing; the cache; validity.**

- **Hashes.** `Hash` is BLAKE3. `blake3` is a new workspace dependency, justified in Cargo.toml by the DAG requirement and cad-asm-001 ruling 8.
  - `Order::content_hash` covers a node's kind and record, its source-tier facts, the hashes of what it rests on and, for a step, what it is built on.
  - Oracle facts are what a hash keys, never content.
- **The run cache.** It is keyed by the BLAKE3 hash of the lowered body, with the substrate's schema hash and the directory.
  - With `CAD_RUN_CACHE=on`, a run outlives its build on disk at `<out>/.cad-runs/<key>.run` (the schema, the report, and the digests of the files the run wrote).
  - It answers a later build while every such file still has its digest. That shows as `BudgetFacts.kept`, and as `kept_rounds` in the MCP answer.
  - The cache is off by default (deviation 4).
- **Validity** (cad-core-000 ruling 1, Law 14 as amended).
  - The tip's validity (the body's own shape) is read every round.
  - A feature's own validity (`Body::valid_of`, emitted as dumb transport, `chk = [...]`) is read only when the tip is not one valid solid. That happens in a second call of the round, which places the step, and only for features whose content hash was not already seen valid.
  - Hashes seen valid are kept, on disk too when the cache is on.
- **The made plate, headless, first build:**

  | Seats | Before (cad-core-000) | After |
  | --- | --- | --- |
  | 10 | 0.80 s | 0.62 s |
  | 15 | 1.72 s | 1.13 s |
  | 20 | 3.41 s | 1.94 s |
  | 25 | 6.31 s | 3.10 s |
  | **50** | **59.6 s** | **17.4 s** |

  - Of the 59.6 s before, 41 s was `isValid` per feature.
  - An unchanged rebuild with the cache on takes 0.00–0.05 s, with 0 kernel calls and 1 run kept.
  - The 10-seat face-sketched plate (12 rounds) went 2.7 s → 2.1 s. Its rounds rewrite each other's files, so a rebuild is not answered from disk (deviation 5).

**Step 4 — the kernel profile for Euler deltas.**

- **Two profiles.** cad-board's delta table takes a `KernelProfile`:
  - `Occt`: a seam edge cuts each periodic face, so a cylinder wall is one loop. Verified, and the profile in use.
  - `Unseamed`: no seam, as Parasolid and ShapeManager represent it; each circle is a closed edge with one vertex. Declared, not verified. Each cylinder wall counts one edge fewer and one loop more: `per_periodic_wall` is (0, −1, 0, +1, 0, 0).
- **Nothing in use changes.** `Step::delta_on` and `postcondition_on` take the profile; `delta` and `postcondition` use `KernelProfile::IN_USE`. So no prediction, word or conformance fact changes (Law 13).
- **Appendix B.** The generator prints the profile beside each row, plus a second table: the boss, bore, blind cut, holed profile and groove under the unseamed profile, each marked unverified. `scripts/euler-catalogue.py` regenerated the generated block in place, and `--check` is current.

**Step 5 — part files confined to the project root** (cad-core-000 ruling 2).

- **The root.** It is the nearest ancestor of the design holding `.git`, else `Cargo.toml`, else the design's own directory. The part's path is canonicalised (links followed) before it is held against the root.
- **Outside it,** the build fails with a `Part` failure, "… is outside the project (…)", and nothing is read. An absolute path is already refused at check (C0061).
- **Checker fix found by this step's test:** a stand-in a refused word left behind had given `ground` a cascade C0007 (deviation 7).

**Step 8 — `outline(path)`** (ruled 2026-10-23, V&S "The outline"; the owner's step, before check-item).

- **board-core: `Outlines<S>` builds the tree; `Outline::of` checks it.**
  - The tree follows the edges the schema says nest: `EdgeKind::nests` returns `Nesting::{FromHoldsTo, ToHoldsFrom}`.
  - The roots are the namespace nodes nothing holds, in table order (the order first).
  - The domain says what each node is called, whether it opens a scope, its atoms and how its facts read.
  - Every node gets its **scope path**: a name qualified by every scope it is inside.
  - The printer refuses what it cannot print unambiguously (`Collision`): two nodes at one path, a name holding the qualifying dot, or a nameless node.
  - Output is text and JSON, from any path.
  - `path_of` is the reverse lookup.
  - A node held twice is printed in full once and as `same: <path>` after.
  - `Resolved::standing` and `Resolution::standing` give Resolved / Ambiguous / Lost / Pending.
- **cad-board: the taxonomy.**
  - What nests: a feature holds its profile (`profile-of`); a part what it exposes; an instance its part (`instance-of`); a view group its views (`contains`, now linked).
  - In the namespace: the history, datums, interfaces, parts, instances, mates and the drawing's nodes.
  - Not in it: references (selectors, resolved at use) and exports (named by their path). A choice point shows on its step (deviation 9).
  - A sketch's atoms are its elements, named by their place (`outline.3`), from the profiles it holds (open question 4).
  - Facts are shown by name: state, solids, Euler counts, DoF, the elements an interface holds, a choice's alternatives and the one settled, an instance's placement, a part's file and volume. An interface's or datum's standing is its reference's.
  - `Board::locate` is the reverse lookup: a kernel element maps to the interface or datum whose resolution holds it, else to the feature whose shape it is in.
  - `Board::tree_with` grafts each part made in a file of its own with that file's own tree.
  - The board alone cannot tell a prediction from a kernel fact, so the history is settled only where the engine says the kernel ran it (deviation 10).
  - `footprint::Outline` is renamed `Region`, since the word now means the taxonomy.
- **cad-engine and cad-mcp.**
  - `Outcome::outline(design)` and `Outcome::locate(feature, element)`. Each part file's own tree is kept from its build and grafted under its part.
  - The MCP tool `outline {path, at?, element?}` returns JSON, text and `located`. The server's instructions say to call it first on any design.
  - `docs/zed-context-server.md` documents it, and its tool count is corrected from "Eight" to "Ten".
- **What it reads.**
  - The plate: `pad` → `outline` → `outline.1…4`, and `hole` → `bore` → `bore.1`, each settled with the kernel's facts.
  - The headstock, from the assembly down to each part's sketch elements across three files. `cap-2.cap` is `same` as `cap-1.cap`, and `spindle-1.spindle.journal` is Pending.
  - The lathe stub nests a sub-assembly's tree one level deeper.
  - The examples showed two real naming problems, both fixed:
    - a group's views were stored as `housing-views.front` (the printer refused the dot): they are now named in the group;
    - a choice point shared its fillet's name: it now shows on the fillet.
  - The checker already refuses a second `:as` (`NameTaken`), so the printer's own refusal is tested on a board made by hand.

**Step 7 — conformance, re-recorded.**

- **Before re-recording,** a compare against the baseline showed **3 facts of 1 example** differing; the other 13 examples were unchanged.
- **What moved is exactly what was expected:**

  | Fact (spindle-housing-choice) | Before | After |
  | --- | --- | --- |
  | `fork.0` (the refuted 5 mm fork) | `calls 2` | `calls 3` |
  | `kernel_budget` | `3/50 shared 1 repeated 1` | `4/50 shared 1 repeated 1` |
  | `rehearsal_budget` | `3/50` | `4/50` |

  - All three are the validity reads (step 3): the fork's body is invalid, so the round makes the second call that reads each feature's own validity and places the step at `flange-edges`. The refutation text is unchanged.
  - The kernel-call counts of the cache did not move any recorded fact: conformance builds run with the disk cache off, and the in-build shared and repeated counts are unchanged.
- **Every other example's facts are unchanged.**
- **Recorded:** `scripts/conformance.sh --record` wrote 752 facts to `conformance/1.1.4.facts`, keeping the GUI's as they were.

**Ratchet, before → after per crate** (hand-written fns, `public-api/budgets.txt`):

| Crate | Before | After | Change |
| --- | --- | --- | --- |
| board-core | — | **165** | new: 121 at step 1, 127 at step 3, 165 at step 8 |
| cad-board | 307 | **281** | 274 at step 2, 278 at step 4, 281 at step 8 |
| cad-engine | 38 | **39** | 37 at step 2 (`word_name` gone), 39 at step 8 (`outline`, `locate`) |
| cad-freecad | 17 | 17 | |
| cad-lower | 6 | 6 | `Body::valid_of` is a plain-record field |
| cad-mcp | 11 | **12** | the `outline` tool |
| cad-vocab | 68 | 68 | |

- cad-board's api names went 173 → 155 at step 2. Step 8 re-exports the core's six outline types.

## CA on paper (step 6)

Nothing coded. The board is CA's in the same three traits, with the same core queries.

**Schema.**

- **Kinds:**
  - `Event`, the ordered kind (a corporate action: a dividend, split, merger or rights issue, as announced and as amended);
  - `Option` (one of an event's choices: cash, stock, both, or lapse);
  - `Security`;
  - `Account`;
  - `Position` (an account's holding of a security as of a date);
  - `Election` (a holder's choice of an option for a position, with a quantity);
  - `Entitlement` (what a position is due under an option);
  - `Movement` (a cash or stock movement that pays an entitlement);
  - `Rate` (a price, ratio or FX fixing an entitlement needs).
- **Records:**
  - an event's terms as announced: kind, security, ex, record and pay dates, its options and their ratios or rates;
  - a position's account, security and quantity;
  - an election's position, option and quantity;
  - an entitlement's position and option;
  - a movement's amount, currency and value date.
- **Facts by tier:**
  - *Source* (given by the announcement or the holder): the terms, an amendment, an election received, a default option, an instruction to cancel.
  - *Oracle:* the position at record date as the books report it; a rate fixed by its publisher; the entitlement's amounts as the rules compute them (rounding, cash in lieu of fractions, tax withheld); a custodian's settlement confirmation.
- **Edges and what they carry:**

  | Edge | Carries dependence | Nests |
  | --- | --- | --- |
  | `on` (event → security) | no | |
  | `option-of` (option → event) | ToOnFrom: an option rests on its event | the event holds it |
  | `held-in` (position → account) | | the account holds it |
  | `of-security` (position → security) | no | |
  | `elects` (election → position; election → option) | FromOnTo | |
  | `entitles` (entitlement → position; entitlement → option) | FromOnTo | the position holds it |
  | `uses-rate` (entitlement → rate) | FromOnTo | |
  | `pays` (movement → entitlement) | FromOnTo | |
  | `amends` (event → event) | ToOnFrom | |

- **What resolves.** An election's reference to an option resolves at the announcement version it was made against:
  - Resolved: the option still stands;
  - Ambiguous: an amendment split it into two;
  - Lost: it was withdrawn (`ProducerGone`), never re-bound to another option (Law 10);
  - Pending: the holder has not elected (`missing: "election"`, `kind: "option"`, Law 12).

**Oracle.**

- **Deterministic rules** compute an entitlement from position × ratio, with the event's rounding, fraction and tax rules. **Market data** fixes rates. **The books and the custodian** report positions and settlements.
- **Validity capability:**
  - The rules are `RegenerationOnly`: a computed entitlement is valid unless the computation refused.
  - A custodian's confirmations are `FeatureHealth`: a status per movement, at no extra cost.
  - The reconciliation is the `Analyzer` analogue: entitlements summing to the event's total, positions conserved through a split, movements equal to entitlements. It is a full check at a cost, read on the tip every round and on a step once per content hash. It is the Euler ledger's role in CA.

**Order: event time.**

- **Steps** are events on the time line: announcement, ex, record, election deadline, pay, and amendments.
- **The cursor** is a point in event time.
- **The trait's four methods in CA:**
  - `state_at`: an event's state there (announced, ex'd, recorded, elected, paid, or cancelled).
  - `stands`: the event is not cancelled (CAD's suppressed).
  - `base`: the event before it on the same security, whose positions it is built on (a split before a dividend).
  - `made_at`: an election was made when it was received.

**Each core query in CA.**

- **`tip(at)`:** the latest standing event on the security as of a date, which the next one is built on.
- **`dependents(n)`:** what an amended rate or ratio invalidates: the entitlements and movements under it, and later events on the security whose positions rest on it.
- **`live_through(n)`:** the elections and positions a change does not touch, which stay valid through it.
- **`pending`, `queries`, `blocked_by`, `first_blocked`:** an entitlement waiting on an unelected holder or an unpublished FX fixing; the payment run that waits on it; the first event a missing election holds up.
- **`resolves_at`:** the announcement version an election's option reference is asked at.
- **`legal_moves`:**
  - elect only between announcement and deadline, and only an option that stands;
  - no movement before record date;
  - no second election past the quantity held;
  - cancel only an unpaid event.
- **`content_hash`:** an entitlement keyed by its inputs (terms, position, rates). Recompute only what moved; the run cache is the calculation cache.
- **`outline`:**
  - account → positions → entitlements by option;
  - event → options;
  - a holder's statement and an event's entitlement report are projections of it, as the BOM is of CAD's.

**Gaps named.**

1. **Two times.**
   - CA is bitemporal: valid time (ex, record and pay dates) and knowledge time (when an amendment was learned). The core's Order has one total order and one cursor.
   - A second cursor dimension, or an order of (knowledge, valid) pairs, is needed before CA ports.
2. **One global order.** Events on different securities are independent, but `before` and `after` serialise every step. `base` is per security (the domain's), so dependence is right, but `cursors` and `steps` are global.
3. **Facts replace.** `Fact::replaces` drops the old value. CA must keep every version of a term for audit (an amended rate beside the one it replaced). The core needs versioned facts, or the domain must model amendments as nodes, as `amends` does above.
4. **Exact numbers.** Content hashes read a record's `Debug`, which suits CAD's f64 mm. CA's quantities are decimal money with currency, so the domain's records must carry exact decimals for the hash to be stable.
5. **Scale.**
   - `rests_on` and `all_edges` scan one edge list: O(E) per query.
   - One event fans out to 10⁵ positions, each with entitlements.
   - The table needs an index by edge end before CA volume.
6. **Names.**
   - Positions are identified by (account, security), not by an `:as` name. Their scope path would be `account.security`.
   - An account or ISIN containing a dot would be refused by the printer. CA's names need an escaping rule, or the dot rule must be per domain.

**UBO, in one paragraph.**

- **The shape.** An ownership structure is the core's taxonomy almost as it stands.
  - Entities are kinds: natural person, company, trust, partnership.
  - `owns` and `controls` edges nest a company over its shareholders.
  - The outline is the ownership chart.
- **Facts and the oracle.**
  - Declared shareholdings are source-tier facts.
  - Registry extracts and verified documents are the oracle's.
  - Validity is `FeatureHealth`: each document has a verification status.
- **Resolution, Law 10 for KYC.** An entity reference resolves to a registry record:
  - Ambiguous: two "J. Smith"s;
  - Lost: dissolved;
  - Pending: a document requested.
  - "Never a silent re-bind" is KYC's "never match silently".
- **The order is weak:** an ownership chart is as of a date, so Order is mostly unordered, with assertion time.
- **Two gaps.**
  - The core's edges carry no data, and UBO's carry a fraction (the percentage owned). Beneficial ownership is the product of fractions along each path to a natural person, which needs edge attributes.
  - Cross-holdings make cycles. They are legal in UBO, and the outline shows a cycle without following it. Percentages through a cycle need a solver: an oracle, as CAD's mate solver is.

## Files

Every path is in `git diff --stat c160c06..5abeace` plus the conformance record. Of the owner's files, only the V&S Appendix B generated block was touched, regenerated by its script, by precedent.

- **New crate `crates/board-core`:** `Cargo.toml`; `src/` `lib.rs`, `schema.rs`, `table.rs`, `handle.rs`, `order.rs`, `moves.rs`, `oracle.rs`, `resolution.rs`, `hash.rs`, `outline.rs`, `toy.rs` (test-only).
- **cad-board** (`src/`):
  - `table.rs`, `board.rs`, `kinds.rs` (Crosses; nests), `reference.rs` (re-exports the core's types), `delta.rs` (KernelProfile), `outline.rs` (new);
  - `drawing.rs` (a group contains its views), `footprint.rs`, `choice.rs`, `plate.rs`, `assembly.rs`, `balloon.rs`, `bom.rs`, `datum.rs`, `interface.rs`, `mate.rs`, `select.rs`, `solve.rs`, `lib.rs`;
  - `examples/euler_catalogue.rs`.
- **cad-vocab:**
  - `src/` `check.rs`, `choice.rs`, `lexicon.rs`, `problem.rs`, `pack/*.rs`, `pack/*.dsl` (`:binds`);
  - tests `choices.rs`, `walk/mod.rs`, plus one line each in `assembly_drawing.rs`, `bom.rs`, `mates.rs`, `plate.rs`, `properties.rs`.
- **cad-lower:** `src/` `model.rs` (`Body::valid_of`), `lower.rs`, `assembly.rs`.
- **cad-freecad:**
  - `src/emit.rs` (`chk`);
  - tests `emit.rs`, `properties.rs`, `roundtrip.rs`, and the golden `plate.py`.
- **cad-engine:**
  - `src/` `cache.rs`, `build.rs`, `outcome.rs`, `assembly.rs`, `deliver.rs`, `parts.rs`, `rehearse.rs`, `lib.rs`;
  - `examples/plates.rs` (`--again`);
  - tests `validity.rs`, `confined.rs` and `outline.rs` (all new), plus `engine.rs`, `choice_example.rs`, `headstock_mated.rs`, `rehearsal.rs`.
- **cad-mcp:**
  - `src/` `answer.rs`, `server.rs` (the `outline` tool);
  - tests `stdio.rs`.
- **Scripts:** `scripts/check-step.sh` (`-p board-core`) and `scripts/public-api-lib.sh` (the awk fix).
- **Ratchet:** `public-api/` (budgets and baselines; `board-core.txt` new).
- **Conformance:** `conformance/1.1.4.facts`.
- **Docs:**
  - `docs/zed-context-server.md`;
  - the V&S Appendix B generated block, regenerated in place by its script;
  - no other V&S line.
- **Workspace:** `Cargo.toml` (the `board-core` member; `blake3`) and `Cargo.lock`.

## Tests

- **check-step:** green before every step commit, plus the test files each step touched, run by name.
- **check-item:** passed, as one invocation of `scripts/check-item.sh` at `5abeace` + the conformance record:
  - `check-all.sh`: green, **652 passed and 10 ignored per profile** (debug and release), 0 failed. cad-core-000 had 617.
  - fmt, clippy `-D warnings` and the ratchet are green (all budgets equal).
  - Conformance, single run, headless: **0 of 14 examples' facts differ** from 1.1.4, after the re-record.
  - `substrate-map.py --check` and `euler-catalogue.py --check`: both current.
- **New tests:**
  - board-core: 21 (the toy schema; 3 of them the outline's);
  - cad-board: the crossings, the dependence edges, the kernel profile, and 2 for the outline (the plate's tree; the printer's refusal);
  - cad-vocab: 2 for the dependence the checker links;
  - cad-engine: `validity.rs` 3, `confined.rs` 3, `outline.rs` 5, and the cache's unit test;
  - cad-mcp: the `outline` tool, and the tool list (ten).
- **Not run:** check-exit (no repeats, GUI tests, fuzz or volume runs), as rule 3 says for an item that is not an exit.

## Deviations (with reasons)

1. **The outline as step 8.** `36bf6e7` amended T4.1 mid-session to carry `outline(path)`. Since the V&S changed above an open item (rule 12), I asked rather than halt or absorb it, and the owner chose to add it as a step. It was done after step 5 and before check-item, so check-item and conformance cover it.
2. **`relink` and the `Crosses` edge kind** were not in the prompt.
   - Crossings are dependence a node derives from facts that arrive later: a cut crosses every earlier one until its footprint narrows that.
   - So the core needed one operation that replaces a node's edges of one kind. `Crosses` carries that dependence as an edge, as the item asks dependence to be.
3. **`Word` has 40 entries, not 49.** The nine words that make only stack values (`xy`, `end-sketch`, `rect`, `circle`, `through`, `to-depth`, `up-to`, `origin`, `at`) do not act on the board, so `legal_moves` does not offer them; their signature rules them.
4. **The disk cache is off by default** (`CAD_RUN_CACHE=on`). With it on, a test's or a conformance run's kernel calls would depend on what an earlier run left in its out directory. The prompt allows the cache to outlive a build; it does not say it must by default.
5. **A multi-round build is not answered from disk.** Its rounds rewrite each other's output files, so a kept run's digests no longer match by the time it is asked. A single-round build is kept (the 50-seat plate's rebuild is 0.05 s). See open question 2.
6. **`Record`, `Fact` and `Resolved` are public but not re-exported.** They are the schema's associated types, so they must be public, but they are reached only through the typed handles, as the layer files are. `NodeKind` is re-exported, as the dispatch asks.
7. **The checker fix in step 5.** A word's post-typing verdict is not asked when an operand is a stand-in a refused word left (`Unknown` or `Poison`). Without the fix, a refused `part` gave `ground` a cascade C0007. That is a behaviour change in diagnostics only, and it removes a spurious error.
8. **cad-board does not implement `Oracle`; only the toy does.**
   - The core's `realise(board, upto)` returns `S::Fact`s. CAD's realising lowers the checked *program* (cad-vocab's), not the board alone, then runs FreeCAD through the engine's rounds.
   - cad-board cannot name the kernel (rule 8), and cad-engine cannot build a `cad_board` `Fact` (deviation 6).
   - The engine's rounds loop is CAD's oracle in fact, but not through the trait. See open question 1.
9. **Choice points and exports are not outline nodes.**
   - A choice point is its step's (the source writes it in the step's phrase, `5 mm :or 3 mm fillet :as flange-edges`), so it shares the step's name. It shows on the step as `choice` and `settled`.
   - An export is an action on a file, named by its path, which holds dots.
10. **The outline's history phase comes from the engine.** The board holds a feature's predicted state and the kernel's fact in one record, and cannot tell them apart. So a sketch or feature is settled only where the engine reports that the kernel ran it. A check-only board reads as predicted throughout.
11. **Import roots are not among the atoms.** `import` does not exist yet (T4.3). The outline will take an import's named roots as atoms when it does.
12. **The drawing's nodes print at the design's level.** A view's sheet is a field of its record, not an edge, so a sheet does not hold its views in the tree; a view group does, by the `contains` edge this step links. The dispatch names four taxonomy edges, and sheets are not among them.
13. **The ratchet's awk** (`scripts/public-api-lib.sh`) ended a trait impl at its associated types, and so counted the core traits' methods as hand-written (514 fns). Fixed; no committed count moved.

## Open questions

1. **CAD's Oracle through the trait.** Should `Oracle::realise` take the program (a domain input beside the board), with cad-board exposing fact constructors for the engine to record? Or does the engine's rounds loop stay CAD's oracle outside the trait?
2. **Multi-round builds on disk.** Should each round run in a directory of its own (keyed by its hash) so a multi-round build can be answered from disk too, or is single-round keeping enough?
3. **A part under an instance.** Its interface prints as `cap-1.cap.seat`, while the language writes `cap-1 interface seat`. Should the part be transparent in the instance's scope (`cap-1.seat`)?
4. **Sketch elements named by their place** (`outline.3`) until T4.2 gives them identity. Is that the provenance name to document in the V&S naming rules, or should the outline print atoms without a path until then?
5. **The disk cache's default for the MCP server.** On for the server (where rebuilds of an unchanged design are common), off for tests and conformance?
6. **CA's two times** (gap 1): does the core grow a second cursor dimension before CA ports, or does CA model knowledge time as nodes?
7. **AttachedTo carries no dependence** (a sketch attached to a face). The face's reference carries it. Should the edge carry it too, for a sketch on a datum?

## R/T

Open questions raised: 7 · halt: no · A.12 bumps: 0 · Appendix B checks added: 0 (Appendix B regenerated in place: the profile column and the unseamed table, no new check).
