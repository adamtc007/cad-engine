# cad-core-060 — a connection carries its own envelope; "free to move" is a state's own movement

## ID
cad-core-060 · branch main · HEAD 23e1c16 (plus this receipt) · not pushed. Parent: dispatch EOP-DISPATCH-CAD-T8_v0.1, "Owner's ruling (2026-12-05): 'free to move' is a state's own movement"; "Owner's ruling (2026-12-02, after cad-core-049): a connection is a part with a foot in both camps"; "Rulings on cad-core-057" (point 7); "Rulings on cad-core-059". Slice commits: dec2db0 (1), 02b3850 (2), 23e1c16 (3). No stop condition met.

## Baseline run
`scripts/check-step.sh --paths crates/cad-vocab/tests crates/cad-mcp/tests` on the tree as found (the owner's `briefs/proa.cad` edit and the proa V&S rename v0.19 → v0.21 uncommitted): **green, 61 s**, 8 stages, 0 failed.

## Done
1. **A connection says its envelope (slice 1).** `connect A :to B :as <name> :envelope l w h` (`?` where not known). `connect` takes the one new named value; there is no new word. The envelope is said only on the line that makes the connection. A line on its path (a state's line, a carrier's line, a considered line) that says one is refused: "a connection's envelope is public, said once, on the line that makes it: `connect A :to B :as <name> … :envelope l w h`". Every alternative that carries the connection keeps that one envelope.
   - **Its box** stands on the face it lands on, at the landing's place, **as the part it goes to (B) stands**. A `:turned` landing turns what comes, not the connection. A connection landing on a part that is itself turned stands turned with it. The part it comes from lands on the box's far face, so it stands off by the connection's size along that direction. A gap is still measured to where that far face puts it.
   - **Rows.** There is one box for each pair of boxes the connection joins, labelled `name[n]` where there are several, in the order `realise :copy n` uses. Where A is the row, each box stands under A's copy; where B is the row, each stands on B's copy at the landing.
   - **Where the box shows.** Its boxes follow the parts' in `Arrangement::boxes()`. So they print in the report's boxes, are drawn in every view of the sheet (each `<rect>` marked `data-connection=""`), are listed in the parts list, and are counted in the external envelope and in the overlap check. The report's connection line ends `, envelope l w h`.
   - **`?`** in a connection's envelope is an open question ("`<name>`: its envelope's height is `?`") and places nothing across it. The connection's closure, and the part it would have placed, give that reason. A connection's box that is not drawn counts as not yet in, as a part not placed does, so a limit reads "met so far" and names it.
   - **No `:envelope`:** the connection has no size and no box, as before. A released connection draws no box, and nor does one an alternative does not carry.
2. **Fittings inside the connection's box (slice 2).** A `realise` line naming a sized connection's fittings is judged inside that copy's box, all of one line's instances together (as an assembly's are), with the usual verdicts. Free to move goes with the part the box stands on. A connection with no envelope has no box, and its line still gets no verdict. A part carried on a sized connection's fittings no longer gets the note "whose height the brief does not carry yet"; the note stays where the connection has no envelope. A connection box not drawn in a state says why from its closure (released, not placed).
3. **Free to move as ruled (slice 3).** What a connection carries is "free to move", and not judged, only where the connection allows the movement in that state and not in every one of the product's states. A brief with no states has only "every state", so nothing there is free. `Connection::moves_in_every(states)` decides; `free_to_move` treats a movement allowed in every state as holding still. The proa's sockets and fold joints turn only when folding, so they are unchanged.

## What the lathe's report now says of the saddle, the cross-slide and the rear carriage
`briefs/toolroom-lathe.cad` (unchanged). The brief's own printed report and its sheets are **byte-identical** before and after this item (base 4a73eff against 23e1c16; only the "checked in N ms" line differs). That report never printed "free to move". The ruling shows where a drawing realises the brief. The new test `the_lathe_s_brief_judges_what_its_slideways_carry` draws a design exactly at the brief's boxes and judges it, in every state (turning, milling, large-wheel-grinding, small-tool-grinding, orienting):

| path | before (cad-core-059) | now |
|---|---|---|
| toolroom-lathe.main-saddle | not yet testable: free to move in this state: across `toolroom-lathe.z1-axis`, which allows slide about x | met |
| toolroom-lathe.rotary-cross-slide.slide | not yet testable: free to move (across z1-axis, the nearest moving connection) | met |
| toolroom-lathe.rotary-cross-slide.flush-table | not yet testable: free to move | met |
| toolroom-lathe.rear-carriage | not yet testable: free to move in this state: across `toolroom-lathe.z2-axis`, which allows slide about x | met |

All of these are judged at the station their landing says: z1 at the bed's top centre, the cross-slide's ways and the table bearing at the saddle's and the slide's centres, z2 at 475 mm along. The orienting joints (`tilt-joint`, `first-swivel`, `second-swivel`) turn only when orienting, so what they carry is still free to move then and judged in the other states.

## Files
- crates/cad-vocab/src/pack/brief.dsl: `connect` takes `(envelope envelope)`; its gloss and comment; a comment on `realise` for the ruling and for fittings.
- crates/cad-vocab/src/pack/brief.rs: `Connection.envelope`, `envelope()`, `moves_in_every()`, `open_in` reading the envelope's `?`; the open question; the refusal; the report's connection line; `open_sides` shared with the parts' question.
- crates/cad-vocab/src/pack/brief/boxes.rs: the standoff in `offset`; `Edge.foot`; the connection's own boxes; `joints`, `undrawn`, `is_joint`; the envelope and not-yet-in counting them; `states_of`; `free_to_move` per the ruling.
- crates/cad-vocab/src/pack/brief/sheet.rs: `data-connection` on a connection's rect.
- crates/cad-vocab/src/pack/brief/realise.rs: `boxed`; connection lines judged as one box; `stands_on` only without an envelope; a missing connection box's reason.
- docs/eop/EOP-VS-CAD-DSL-001_…md: Appendix F (connect's gloss) and Appendix G (`:envelope` in connect's row; "`connect :envelope`: never used") regenerated.
- Tests: conceptual_brief.rs (4 new), brief_sheets.rs (1 new), realise.rs (4 new). No existing test changed.
- No brief under briefs/, no file under examples/, no facts file and no public-api baseline changed. Every addition is `pub(crate)` or `pub(super)`, and the ratchet is green.

## Tests
- Red first in every slice. Slice 1: the four conceptual_brief fixtures and the sheet fixture (`connect` takes no `:envelope`). Slice 2: both realise fixtures (no connection verdicts; the old height note). Slice 3: both fixtures (saddle and arm free across `ways`; the lathe's saddle free across `z1-axis`).
- check-step green on each slice: 125 s, 129 s, 125 s. Slice 1's first two runs were red on fmt, then on clippy (two closures, two shadowed names); both were fixed before the commit.
- **check-item green once: 112 s** (check-all 83 s, conformance 25 s). 0 facts differ in t6 (53), toolroom (49) and proa (18); the appendix checks are current.
- Stop conditions checked: no brief without a connection envelope reads differently (the proa's and the lathe's reports and sheets are byte-identical, above, and the existing conceptual_brief, brief_sheets and realise tests are unchanged and green); no proa facts row moved; no facts file changed.

## Deviations (with reasons)
1. **Sent out while the dispatch said "Held".** The ruling of 2026-12-05 held build sessions while the owner's trial was uncommitted. This prompt cites that section and gives its own guard (the baseline run, the facts stops), so I went ahead under the prompt. During the session the owner committed 32e4a50, 88304c4 and 8eb69f5: `briefs/proa.cad` is back on v0.19, and v0.21 is committed beside it. The commits in between did not touch this item's paths. I read each one before the next commit.
2. **A connection's box stands as the part it goes to stands.** The prompt says "its box stands on the face it lands on" and does not say which way it is turned. I took the reading that fits the socket: the seat stands on the pod while the beam turns on it.
3. **Any `?` in a connection's envelope places nothing across it,** even a side across the face, which would not change the standoff. This is the same rule as a part's (Law 12, never a guess). The owner will need to give the proa socket's footprint as well as its 135 height before the beams place.
4. **The lathe's "report" is the judged design test,** because the brief's printed report never showed free to move (above).

## Open questions
1. **A connection's box in the parts list.** Should a connection's box be listed apart from the parts on the sheet's parts list (now one list, marked only in the SVG)? It is the owner's or the sandbox's call when the proa socket is given its size.
2. **The new public V&S finding (32e4a50) and cad-core-061** came in while this item was open. They govern the proa's V&S, not the CAD V&S above this item, so they did not halt it.

## Notes for a later session (AGENTS rule 18)
- **Connection boxes are in `Arrangement::boxes()`, after the parts',** labelled by the connection's path (`[n]` for several). `is_joint(label)` tells them apart. `undrawn` holds a sized connection whose box cannot stand; it feeds `not_yet_in` and holds the envelope back.
- **The standoff is in `offset(.., between)`,** computed in `landed` from `standing_extent(axes_b, envelope)`. Change the turning convention there and in the box loop together.
- **"Moves in every state"** is `moves_in(Some(s))` for every declared state; with no states it is `moves_in(None)`. A state line cannot take a movement away (`moves_in` falls back to the every-state line).
- **To prove a brief reads the same**, run `check_brief` (and `--sheets`) from a worktree at the base with `CARGO_TARGET_DIR` set to the repo's target, and diff against now. Only the "checked in" line differs.
- **zsh:** write the `--paths` list out, not through a variable (cad-core-059's note still holds).

## Cleanup
- Removed: the scratch worktree `/tmp/cad060-base` (built in the repo's own target, so nothing extra), the report comparison in /tmp and the gate logs (`/tmp/cad060-*.log`, about 0.5 MB).
- `target/` kept: 465 GB free, over the 200 GB line.
- No database used. The owner's untracked `.DS_Store`, `substrate/.DS_Store` and `briefs/proa.cad.bak` are untouched.
