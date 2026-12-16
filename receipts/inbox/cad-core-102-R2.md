# Receipt: cad-core-102-R2 — the brief written nested: HALT under the owner's 21:35 ruling

## ID

cad-core-102-R2. This is not a re-issued prompt. It corrects the record of the same session.

The owner's ruling "on four questions" (dispatch, commit `c9faf23`, 21:34Z) landed in the tree after this session's prompt was issued and before the first receipt, `receipts/inbox/cad-core-102.md` (R1), was committed. I saw it only when committing. R1 proposes that enclosure carries the path, which is the alternative the ruling sets aside, and so R1 says "no stop condition is met". Under the ruling, that is wrong. Rule 2 forbids overwriting a receipt, so R1 stands as written and this one says what changes. Committed by path. Not pushed (the prompt says so). No gate run.

**HALT. The prompt's stop condition is met.** The owner's ruling (point 1): where a thing has two parents, "the nesting shows the joint it serves … which part it is on is said by name". Under it, a nested form cannot keep both the same paths and the same statements. Below is the case, and what each way does to a path's meaning, which the owner asked for. I do not design round it.

## Done

- Read the dispatch's new paragraph (`c9faf23`) and nothing else new. Checked, on the fixtures as R1 read them (`37d270c`), which interface names would meet under one joint.
- Wrote this receipt.

## The case

The ruling puts an interface inside the joint it serves, and a means connection too. Today the flat form says neither "this interface serves that joint" nor "this connection is a means of that joint". The derivation finds the means by their parts, in parallel and in series (cad-core-100 S4). So exactly one of two things is true, and each breaks something.

**(i) The enclosure gives the path, as it does for every other statement.** An interface becomes `<root>.<joint>.<name>`, for example `proa.beam-fold.sockets`. Then:

1. **Paths change.** Every interface and every means connection that a joint encloses gets a new path. Each `connect proa.<means> …` line names something new, so the domain comparison (keyed by path under the root) and the delta between versions see each one as gone and new.
2. **Names collide.** The two sides of a joint use the same interface name on their own parts, and under the joint those paths become one. This happens in four of the six fixtures:

   | fixture | name | parts | joint |
   |---|---|---|---|
   | F1 | `clamps` | `pod-beam.clamps`, `ama-beam.clamps` | `beam-fold` |
   | F3 | `retainer` | `ram.retainer`, `body.retainer` | `first-swivel` |
   | F3 | `clamp` | `ram.clamp`, `body.clamp` | `first-swivel` |
   | F5 | `yoke` | `input.yoke`, `output.yoke` | `cardan` |
   | F5 | `cups` | `input.cups`, `output.cups` | `cardan` |
   | F6 | `splines` | `clutch.splines`, `shaft.splines` | `select`, a click, whose ends are the joint's own |

   A path is then not unique without renaming. That breaks Law 10: identity would be lost or would need a silent re-bind.
3. **One parent fails.** cad-core-100's F6 report lists `box.second-dogs` under both `select` and `first-on-shaft`. F4's `halyard-shackle`, `halyard-sheave` and `halyard-cleat` join neither of the hoist's two parts. Proa's `collar-bolt-ropes` serves no joint, and it joins two modules. Under (i), the author's choice of encloser would decide a path.

**(ii) The path stays as today (`<part>.<name>`), said by name as the ruling puts it, and the enclosure carries only "serves this joint".** Paths keep their meaning. But the nesting then says a relation that no flat statement says. Printed flat, that relation is lost; the delta cannot see it move; the domain comparison cannot compare it; it is not traced (Law 1: the source would hold a fact the statements do not). To keep the two forms equal, the flat statement must gain it: a reference on the interface or means connection naming the joint it serves, checked against what the derivation reaches by parts. That is a new slot, and a change to the statements. The one-parent cases of (i) point 3 remain: either several joints may be named, or the author names one.

So, under the ruling: the path's present meaning holds only with a new relation in the statements (ii), or the path's meaning changes and names collide (i). Either way, "the same statements and paths" (R1's answer 3) does not hold for interfaces and means.

## What of R1 stands, and what falls

**Stands:**
- the value level (`(about length 90 deg)`, the group in the signature);
- the nesting of every statement with one parent: parts, states, variations, freedoms in their joint, limits and requirements in what they bound, a connection's own lines in the connection, choices in their alternative;
- the tokens, with `(head` kept apart from the stack comment `( a -- b )`;
- `said` as the expanded text, the indent guard, one form to a file, the depth of five, and the printer;
- the counts, as measured;
- R1's evidence for the case above (the F6 report, F4, the collar bolt ropes).

**Falls:**
- R1's interface and connection rows in answer 2's table;
- "enclosure carries the path, and only the path";
- "no stop condition is met";
- the means placed at the product's level;
- the nested texts of F1, F3 to F6 and the 39 footer, where they put interfaces in their parts.

**Superseded by points 2 and 4 of the same ruling:**
- R1 answer 6's "the frozen briefs: no": the owner rules them rewritten and shown after;
- R1 answer 6's cost of leaving earlier domain versions alone: they are rewritten in place, marked as a change of notation.

**Also:** cad-core-101 S5a (`796b3dd`) has since rewritten F1 and F4 (legs in place of `:along path` and the two-limit travel). R1's flat texts of those two fixtures are the earlier form, as R1's deviation 2 said.

## Files

- `receipts/inbox/cad-core-102-R2.md` (this receipt). R1, `receipts/inbox/cad-core-102.md`, is unchanged.

## Tests

None run, and no gate (the prompt forbids it). The collisions were found by listing the fixtures' interface names at `37d270c` and grouping them by the joint they serve.

## Deviations (with reasons)

1. **I read the dispatch paragraph added after my prompt (`c9faf23`).** It is the owner's word on this very item ("cad-core-102 designs to this"), and the dispatch governs (rule 1). R1 could not be left saying the opposite with no word in the record.
2. **R1 is not overwritten** (rule 2). This R2 corrects it.

## Open questions

1. **(The halt.) Which way: (i) the joint's path, or (ii) the part's path with a new reference to the joint served?**
   - Under (i): how are colliding names on the two sides of a joint told apart? And which joint encloses a means that serves two (F6's dogs), or none (F4's halyard, proa's collar bolt ropes)?
   - Under (ii): what is the reference's word? May it name several joints? And is it checked against the derivation, so that the joint named must be reachable by parts?
2. **Can R1's design go ahead for the statements with one parent** (answer 7's S0 to S4, with interfaces and means held back until 1 is ruled)? Or does the item wait whole?

## R/T

R: the case, with the fixtures' collisions named. T: the owner's choice between (i) and (ii).

## Notes for a later session (rule 18)

- Under the 21:35 ruling, interfaces and means sit in the joint they serve. That is the open choice above. The rest of R1's design does not depend on it.
- The fixtures' interface names repeat across a joint's two sides by design (`clamps`, `retainer`, `clamp`, `yoke`, `cups`, `splines`). Any scheme that names an interface from its joint must deal with that.

## Cleanup

`/tmp/cc102/` removed at the end of the session. Nothing built, no `target/` or database touched.
