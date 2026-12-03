# cad-core-054 — the conceptual level: the connection is public (halted: the proa's sockets are written per alternative)

## ID
cad-core-054 · branch main · parent fb45813 · not pushed. Dispatch EOP-DISPATCH-CAD-T8_v0.1: "Owner's ruling (2026-12-03): the connection is public, the rest of the assembly is private"; "The app's test (2026-12-03)".

## Done
Nothing built. **Halted before slice 1's fixture**, on the first stop condition: as `briefs/proa.cad` is written, the proa cannot read outline *because its alternatives carry the same connections*. Under the ruling it either reads conceptual or reads outline for an empty reason. The proa is held unchanged, and the only other way out would be a rule the ruling does not give. Both are working round the condition, which the prompt forbids. The reading of the brief and the two rulings it needs are below.

## Files
This receipt only.

## Tests
None run: no fixture, no red, no check-step, no check-item. `scripts/check-brief.sh` was run once on each brief to read its report as it stands (0.71 ms and 0.92 ms; no kernel). No facts file was touched.

## Deviations (with reasons)
No slice and no check-item: the halt comes before any change. Slices 1 and 2 do not depend on the proa. I still did not start them, because open question 2 changes slice 1's form (`:carried-by` needs `:when` and `:turned`), so code written now would be written twice.

## Why the proa trips the condition
Ruling 5 says one-piece and twin-jointed "carry the same sockets at hull and ama". That is true of the boat. It is not true of the brief, which writes each alternative's sockets as its own named connections, from that alternative's own part:

| interface | twin-jointed | one-piece |
|---|---|---|
| socket on the seat pod | `hull-side-sockets`: inner-half → seat-pod, on top | `beam-hull-sockets`: beam → seat-pod, on top |
| socket on the ama | `ama-side-sockets`: outer-half → ama, on top | `beam-ama-sockets`: beam → ama, on top |
| (inner joint) | `fold-joints`: outer-half → inner-half | none |

No connection in the proa names `proa.main-beam` as an end. That holds in the report today: every connection line names a part.

There are two readings of "the connections an assembly has". Both trip the condition:
- **(A) The connections written to the assembly.** `main-beam` has none, so its alternatives carry "the same connections", but only because neither carries any. The proa would read outline with its four sockets unseen, all of them private. That is "a reason other than its alternatives carrying the same connections".
- **(B) Every connection from outside the assembly to a part inside it.** Twin-jointed carries `hull-side-sockets` and `ama-side-sockets`; one-piece carries `beam-hull-sockets` and `beam-ama-sockets`. These are different connections, so the proa reads conceptual. Under reading B, the lathe's existing brief also changes meaning, so the second stop condition trips too.

Making the proa read outline for the right reason, without changing the file, would need a rule that matches differently named connections by the node and face they reach outside the assembly (both alternatives meet the seat pod's top and the ama's top). That contradicts "named connection is the interface" (owner, 2026-12-02): it would be the session re-ruling.

## Open questions
1. **Lift "briefs/proa.cad: unchanged" for this item?** The ruling's own reading of the proa needs the sockets written once, to the assembly, and carried by each alternative: `connect proa.main-beam :to proa.main-hull.seat-pod :as hull-side-sockets` and `connect proa.main-beam :to proa.ama :as ama-side-sockets`, each carried by `twin-jointed.inner-half` / `twin-jointed.outer-half` and by `one-piece.beam`. `beam-hull-sockets` and `beam-ama-sockets` would go; `fold-joints` stays private. The stop condition "no verdict of the proa other than where it stands" can still hold, because every landing keeps its figure. Recommended.
2. **`:carried-by` in a state.** The proa's sockets land and turn differently by state *and* by alternative. Folded, twin-jointed's hull-side socket stands turned 90 deg about z and lands at `790 mm 120 mm`, and its ama-side socket at `790 mm 105 mm`. One-piece has no folded line: it does not fold, and its ama socket does not close folded (cad-core-048). The form in the prompt (`connect <connection> :carried-by <part> :on … :from … :at …`) takes no `:when` and no `:turned`, and a `:turned` on the connection's own state line would turn the one-piece beam too. Proposed: a carrier line takes `:when`, `:turned` and `:about` as a connection's state line does, so the turn and the landing are per carrier and per state:
   `connect proa.hull-side-sockets :carried-by proa.main-beam.twin-jointed.inner-half :turned 90 deg :about z :on top :from bottom :at 790 mm 120 mm :when folded`
   The lathe needs none of this: its carrier seat has no state line.

## The two briefs read public and private: what is written the wrong way round
- **proa, the beam sockets** (above): four connections from private parts for two public interfaces. This is the same fault the ruling names in the lathe (point 2), and it is why the proa cannot pass this item unchanged.
- **lathe, the carrier's seat:** `carrier-on-tilt-output` and `carrier-on-huron-output`, one seat written twice, as the ruling says.
- **lathe, undecided interfaces only in comments:** `table-bearing` ("rotary or quartering", V&S 3.2) and `rear-cassette-interface` ("a vertical cassette or Radford-derived interface", V&S 3.3), as the app's test found.
- **Already the right way round:** the lathe's `common-drop-in` runs from `articulated-holder.base`. The base is the assembly's own part and outside both alternatives, so the connection is public as written. The lathe's `tilt-joint`, `first-swivel` and `second-swivel`, and the proa's `fold-joints`, are inner joints: private, as written.
- **proa, the diagonal stays:** the comment says each stay runs "from the hull-side socket of one beam to the ama-side socket of the other", but the stays are written seat-pod → ama with no landing. They are public as written, and they do not reach the sockets because the sockets are not yet public.

## The briefs' reports (unchanged: nothing was changed)
proa:
```
  considered  proa.hull-side-sockets, proa.main-beam.twin-jointed.inner-half to proa.main-hull.seat-pod: …
  considered  proa.fold-joints, … outer-half to … inner-half: …
  considered  proa.ama-side-sockets, proa.main-beam.twin-jointed.outer-half to proa.ama: …
  considered  proa.beam-hull-sockets, proa.main-beam.one-piece.beam to proa.main-hull.seat-pod: …
  considered  proa.beam-ama-sockets, proa.main-beam.one-piece.beam to proa.ama: …
design  conceptual: 2 alternatives not chosen (proa.main-beam.one-piece; proa.main-beam.twin-jointed, preferred)
open questions
  `proa.diagonal-stays`: where it lands is not said yet (`:on`, `:from`, `:at`)
```
lathe:
```
design  conceptual: 2 alternatives not chosen (toolroom-lathe.articulated-holder.single-tilt, preferred; toolroom-lathe.articulated-holder.two-plane)
open questions
  `toolroom-lathe.headstock.main-spindle`: its envelope's length is `?`
  `toolroom-lathe.workholding`: its envelope's length, width and height are `?`
  `toolroom-lathe.spindle-bearings`: where it lands is not said yet (`:on`, `:from`, `:at`)
```

## R/T
Open questions 2 · halt yes · A.12 bumps 0 · Appendix B checks 0.

## Notes for the redo
- Today `Holding::Considered` marks a connection inside an alternative not yet chosen (`Concept::holding`, brief.rs). Item 2 gives "considered" to a connection said undecided, so a connection inside an alternative needs a name of its own, e.g. `Holding::Private` ordered Fixed < Private < Considered < SetAside. Tests that pin the old meaning: conceptual_brief.rs `a_connection_inside_an_alternative_is_considered_until_chosen` (line ~189) and `a_connection_is_named_…` (line ~491).
- conceptual_brief.rs `a_part_with_a_question_mark_or_no_envelope_is_an_open_question` pins the fixture PROA's questions list exactly. Item 4 adds the alternative-not-chosen line to it.
- That fixture `PROA` (conceptual_brief.rs, top) already writes the beam the public way: `connect proa.main-beam :to proa.main-hull :as hull-socket`. It is the shape question 1 recommends for the file.
- `boxes::arrangement` filters connections by `included(ends)` and lands through `Connection::landing_in`. A carried connection can be resolved per combination before the edges are built: a clone with the assembly end replaced by the carrier taken in that combination and the carrier's landing put in. The edge, placement and closure code then runs unchanged. An alternative with no carrier gives `Closure::NotPlaced("`<alt>` does not carry it")`.
- The parser's path-line rule ("a line on a connection says the state it holds in", `connection()`) must admit `:carried-by` and `:considered` lines without `:when`. Neither changes what an existing brief means: both are new keys.
- Changing connect's signature restales Appendices F and G: regenerate both (`scripts/lexicon-appendix.py`, `scripts/coverage-appendix.py`). It also changes `public-api/cad-vocab.txt` and the budget line.
- sheet.rs reads neither holding nor questions, so brief_sheets.rs should not move unless a landing moves.

## Cleanup
Removed the scratch reports in /tmp/cc054 (two text files, a few KB). Nothing was built beyond check-brief's warm example; no test or database run, so nothing else needed cleaning.
