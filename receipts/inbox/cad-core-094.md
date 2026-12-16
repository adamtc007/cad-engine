# Receipt: cad-core-094 — HALTED at S1: two more assertions change than the receipt lists

## ID

cad-core-094, the build of cad-core-093's design (dispatch `docs/eop/EOP-DISPATCH-CAD-T9_v0.1.md`, "Rulings on cad-core-093"). Branch `main`. HEAD was decb47d at the start. **Halted** on the prompt's fourth stop condition: "an existing test's assertion has to change beyond the six the receipt lists." Nothing built is committed. One commit: this receipt, by path. **Not pushed**: the item halted (AGENTS rule 19).

## Done

**The stop.** S1 rewords the refusal of an interface under the wrong parent, as answer 1 of cad-core-093 designs it:

- today: "an interface is a part's or an assembly's: …"
- the design: "an interface is a part's, an assembly's or a capability's: …"

Three cases in `crates/cad-vocab/tests/brief_interfaces.rs` (`the_form_s_refusals_are_given_at_their_line`) assert the old text by substring. cad-core-093's answer 3 lists only one of them:

| Line | Case | In the receipt's list |
| --- | --- | --- |
| 135 | `define kit.seat :kind interface :on top` (`kit` is the product) | **no** |
| 139 | `define kit.rig.seat :kind interface :on top` (`kit.rig` is a module): becomes admitted | yes |
| 147 | `define kit.deck.light.seat :kind interface :on top` (`kit.deck.light` is an alternative) | **no** |

135 and 147 stay refused; only their text changes. The change is the same rewording that the design already rules, so this is a gap in the receipt's count rather than a change in behaviour. Still, it is an assertion beyond the list, and the prompt says not to work round it. Choosing a wording that keeps the old substring would be a work-round, so I did not.

**Measured before halting.** To give the ruler the whole set in one go, I made the S1 check change in the working tree, then reverted it. The change covered:

- `node()`: an alternative and an interface under a module, the two reworded refusals, and the state refusal's example path;
- `connection()`: a module as a plain connection's end, with the crossing refusal;
- `choice()`: its refusal worded by the parent's kind.

I updated the assertions to match and ran every test of `cad-vocab` and `cad-mcp` in the gate's profile: **592 passed, 0 failed**. With S1, these assertions change, and no others:

1. `brief_variations.rs:119`: the state refusal's example path (listed)
2. `conceptual_brief.rs:231`: "an alternative is a capability's or an assembly's: …" (listed)
3. `conceptual_brief.rs:1899`: the crossing refusal, ``… `cart.body.frame` lies inside `cart.body` …`` (listed)
4. `conceptual_brief.rs:1903`: the same (listed)
5. `brief_interfaces.rs:139`: the case removed, since it is now admitted (listed)
6. `brief_interfaces.rs:135`: the reworded interface refusal (**not listed**)
7. `brief_interfaces.rs:147`: the same (**not listed**)

`conceptual_brief.rs:235` and `:1471` did not change, as the design said.

**The other stop conditions at S1:** none met. I built `check_brief` with the S1 change and ran it on:

- the two frozen briefs (`examples/proa/proa-brief.cad`, `crates/cad-vocab/tests/toolroom-lathe-brief.cad`);
- both proa designs and `briefs/toolroom-lathe.cad`;
- `domains/proa_v1.cad`.

The designs and the domain were all read from `git show HEAD:` copies in `/tmp/cad094`. Every report matched the HEAD build byte for byte, apart from the first line's "checked in N ms".

**Not reached:** S2 to S5. That leaves out the kit in the new form as checked, the five designs' and the renamed design's domain sections, and the spine and pod-beam click. No build has any of them.

## Files

- `receipts/inbox/cad-core-094.md`: new, the only file committed.
- Changed and then restored, nothing kept: `crates/cad-vocab/src/brief.rs`, `crates/cad-vocab/tests/brief_interfaces.rs`, `conceptual_brief.rs`, `brief_variations.rs`. The tree is as at decb47d. `target/test-release/examples/check_brief` was rebuilt from HEAD, and its reports match the HEAD build again.
- Read: `AGENTS.md`, the dispatch section, `receipts/inbox/cad-core-093.md`, and the code of S1 and S2 in `brief.rs`. That code covered `node`, `connection`, `clicked`, `in_two_alternatives`, `carrier`, `alternative_of`, `choice`, `Connection` and `Carrier`, `carried`, `carries`, `differing`, `not_carried`, `module_of`, `sides_of`, the carrier records in `concept()`, and the uncarried-joint question. I also read the tests named above.

## Tests

- `cargo test --profile test-release -p cad-vocab -p cad-mcp`, with the S1 change and the seven assertions updated: 592 passed, 0 failed. Before that, with only the S1 change, `brief_interfaces` failed at the first case of the loop.
- `check_brief`, built three times: at HEAD, with S1, and at HEAD again. It ran on six briefs each time, and the outputs were compared with `diff`.
- No gate was run: nothing was committed but this receipt. `check-step` and `check-item` were not run, so nothing was pushed.

## Deviations (with reasons)

1. **I made S1's change before halting, and reverted it.** The stop shows up only when the rewording meets the tests. One run of the affected tests gives the ruler the full list of what changes, so the item halts once, not once per assertion found.
2. **I ran `cargo test` once outside a gate,** for the same reason. That is not a gate run and proves nothing for a commit.

## Open questions

1. **`brief_interfaces.rs:135` and `:147`: may their expected text take the reworded refusal?** That would make seven assertions in all, the five listed plus these two. Their cases stay refused, and only the words change. The other choice would be to keep the old words for a parent that is not a module, which I would not recommend: "a part's or an assembly's" would then be untrue of what is admitted.
2. **The count.** The prompt says "the six the receipt lists". I count five lines in cad-core-093's answer 3: 119, 231, 1899, 1903 and 139. If the sixth meant one of these, the ruling under 1 settles it.

**Notes for a later session** (AGENTS rule 18):

- **S1, as measured**, is these changes in `brief.rs`:
  - in `node()`, `Kind::Module` joins the interface arm and the alternative arm, and the two refusals take the receipt's words;
  - in `connection()`, the `Kind::Module` refusal arm goes and `Module` joins the admitted ends;
  - a new `crosses(s, to, before)` check runs after the self-connection check; it refuses when a module end has the other end `under` it;
  - in `choice()`, the rule's words are picked by `kind_at(parent) == Module`.

  This passes every `cad-vocab` and `cad-mcp` test once the seven assertions above are updated, and leaves all six reports byte-identical.
- `clicked()` does not yet check crossing for an interface under a module. S1 or S2 should refuse a click from a module's interface to an interface inside that module, in the crossing refusal's words.
- Baseline method: copy the HEAD files into a `git init`ed `/tmp` directory, with `briefs/`, `domains/` and `docs/eop/EOP-VS-PROA-*` beside them. Run the built `check_brief` on each file and `diff -I 'checked in'`.

## R/T

2 open questions · halt: yes (stop condition 4) · A.12 bumps: 0 · Appendix B checks added: 0.

## Cleanup

`/tmp/cad094` removed: three binaries' outputs, one HEAD binary copy and the test-file copies, about 5 MB. `target/` kept: 441 GB free, well over 200 GB. No database touched, no worktree made.
