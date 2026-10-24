# Zed context server: `cad-mcp`

`cad-mcp` is a stdio MCP server (rmcp 3.5.1). It reads `.cad` files and never writes one; `export` and `render` write only the file they are given (V&S MCP table, amended 2026-10-20 on receipt cad-ref-006). Ten tools:

| Tool | Input | Answers | Kernel |
| --- | --- | --- | --- |
| `vocabulary` | `domain?`: one pack (`sketch`, `feature`, `datum`, `reference`, `interface`, `assembly`, `drawing`, `library`, or a file's or a library's own by its name); `path?`: a `.cad` file whose definitions, and its libraries', are served too | each word of the pack, or of all, with signature, gloss, example | no |
| `outline` | `path`, `at?` (a scope path; the whole design if omitted), `element?` (`feature:Element`) | the first call on any design (V&S: The outline, ruled 2026-10-23): builds it and answers with its taxonomy as one tree, as JSON (`outline`) and as text (`text`): the assembly's instances, each holding its part, a part made in a file of its own holding that file's own tree (its features in history order, each holding the sketch it is swept from, each sketch its elements, named by their place, `outline.3`; its interfaces), the drawing's nodes, a group's views named in the group (`housing-views.front`); every node with its `path` (its name qualified by every scope it is inside: an instance, a part, a sketch, a view group), `name`, `kind`, `phase` (`predicted`, or `settled` where the kernel ran it, a solver placed it or a reference resolved), `standing` (`Resolved`, `Ambiguous`, `Lost`, `Pending`, for a node that resolves, null otherwise) and `facts` (state, solids, Euler counts, DoF, the elements an interface holds, a choice point's alternatives and the one settled, an instance's placement, a part's file and volume); a part held a second time carries `same`, the path it is printed at in full, and nothing below it; `located`, the path of the kernel element `element` names: the interface or datum that holds it, else the feature whose shape it is in; a tree two nodes answer to one path in is refused (`invalid_params`), naming the path and both kinds, as is a name holding the qualifying dot | yes |
| `check` | `path` | diagnostics with line and column (each hole in the design, a `?` or a `tbd`, is an `info` diagnostic at its span, code `Q0001`, its message saying what is waiting on it and what the predictions carried past it hold while, so Zed shows it inline; a view of an assembly whose predicted extent at its scale runs over its sheet's title block or out of its drawing space is a `warning`, code `W0001`, at the word that makes it (a view of a part's solid is held so by `build`, once the part's box is a fact); the structured list is beside it as `queries`); per-sketch DoF (a sketch that errored is listed with state `Errored` and its first problem's code); for an assembly, its mates checked against the interfaces its parts' own files (beside it) declare: a pair of kinds that do not mate (C0066), a journal of another nominal than its bore (C0067, the fit named), bolt layouts unlike (C0068), an over-constrained pair or ground (C0069); a mate closing a loop is made and, once the parts are built, verified against where the tree placed its instances, refused if not met there (C0074) | no |
| `build` | `path` | the execution loop's outcome, with its `diagnostics` (among them `W0001` for a view of the part whose extent at its scale, from the body's box the kernel reported, runs over its sheet's title block or out of its drawing space): `status` (`built` only when the whole design is, `partial` when it has holes and what is determined was built, or `failed`, as when an interface is Lost at the tip, C0050, or the installed kernel is not the pinned substrate in a property the lowering sets, `substrate_drift`); the `worker` (how the last round was run: `started`, `reused`, or `restarted: why` in the FreeCAD process the server holds across calls, shared by `build`, `interfaces`, `export`, `render` and `bom`, stopped after five minutes idle and started again, and started again after a protocol error; `per-run` when `CAD_WORKER=off`; or `fallback: why` for the round a protocol error ended, or every round once no worker could be started), its `worker_pid` and the server's `worker_starts` (two builds in one session show one process, one start); every FreeCAD process, headless or the GUI renderer, runs on the engine's own settings, `substrate/headless-user.cfg` and `substrate/headless-system.cfg` copied into the cache and given with `-u` and `-s`, never the user's own (the GUI's page colour, theme and start page pinned, so its drawings do not depend on the machine); `stderr` (what the last round's FreeCAD process wrote to stderr, as written; a failed round's is in its `kernel` failure with its stdout); the `substrate` header (kernel version and revision, OCCT, the set hash over the properties the lowering sets and the chain hash `schema` over every property of its types, the pinned schema it was compared with, `drift` at the set level, `chain_drift` at the chain level, which is reported and never a refusal); per-sketch solver DoF beside the ledger's (`solver_dof`); per-feature facts (validity is read where it decides something, Law 14: the body's, the tip's, every round; each feature's own only when the tip is not one valid solid, in a second call that places the step, the `body` failure's label being the first feature whose own shape is not, and a feature whose content hash was read valid is not read again); volume; bounding box; `unpredicted` and `settled`; legal moves at the end; the `interfaces`; the `queries` (each with `holds_while`; an assembly's include each sub-assembly's own, nested under the name it is known by, `headstock.spindle`); the drawing's `dimensions` (each with its view, kind, resolution in the view, the edges or vertices it is drawn on, the board's `predicted` number, the kernel's `measured` value, its `text` and its `label` place); and the `exports` (each file written, its `format`, `path`, `bytes` and `executor`: `headless` for DXF, STEP, STL and FCStd, `gui` for SVG and PDF, kept only once the GUI reports every view drawn, every dimension valued and, read back after the page is written, every balloon's bubble drawn filled, else drawn once more with a longer settle); for an assembly (a file that names parts made in files of their own, read beside it, and places instances), each part built first as its own design, then the `instances` (each with its `part`, `tbd`, its placement `at`, `axis`, `angle`, its link's `state`, `bbox` and `volume`, held against the board's prediction) and the `assembly` (its `instances` count, the made parts' total `volume`; its `mates`, each with its `mating` kind pair, its two `ends` as `instance.interface`, its `state` (`solved` where the mate solver placed the instance it holds, outward from the grounded one; `pending` where it waits on a tbd part's interface) and, for a journal in a bore, its ISO 286 `fit` or why the fit is open; its `dof` ledger: `instances`, `grounded`, `removed`, `mobility`, `pending`, the mobility `after` every mate, `each` instance's `dof` and named `freedoms` left, and the `note` that Grübler–Kutzbach is necessary, not sufficient; and `interference`, each pair of placed shapes: `clear_by_bounds` (no `volume`) where their boxes are apart, else the `volume` they share as the kernel reports it, `interferes`, and `envelope` where one is a tbd placeholder; and the `bom` it records with `bom`, each item with its `item` number, `part`, `file`, `count`, `tbd` and `volume` each, a sub-assembly's own items `nested`; and on an assembly drawing (`assembly <sheet> views`), its `balloons`, each with its `view`, the `instance` it points at, the BOM `item` it shows and its leader's `tip` and its `bubble` in the view's coordinates, where the board placed them and the kernel reported them, the tip on the instance's visible `edge` nearest its predicted centre (by the kernel's name for it); a balloon on an instance the view draws no edge of is refused, C0078, a section that cuts it drawing it; a `bom-table` is drawn by TechDraw's spreadsheet view and is in SVG and PDF, not DXF, whose writer carries no balloon and no table; a dimension between two instances' interfaces is in the `dimensions`); a part file that names parts is a sub-assembly, built first as an assembly of its own and brought in as one unit (its `parts` entry has `sub_assembly`: its `instances`, `mobility` and the `placeholders` volume its link shows), offering only what it `expose`s outward from its instances; for a design with choice points (an interface's `:nominal Ø40 mm :or Ø42 mm` among them) (`5 mm :or 3 mm fillet`, two live at most: a choice point is in flight from its step through the last step that depends on it by reference or footprint crossing, and settled past it, so a part may hold more in sequence), the `choices` (each with its `step`, its `part` file in an assembly, its `alternatives` as written, the one `chosen`, the first in written order whose steps all verified, and the `refutations` of the others, each with what `refuted_by` it), the `forks` played (each with the `alternatives` taken, `verified`, `chosen`, the `tier` it was refuted at, `intent` or `realised`, its `refutation`, `features`, `volume`, `kernel_calls`, the `shared_rounds` served from the prefix a fork before it ran and the `repeated_rounds` answered from its own run of the same body), and the `rehearsal_budget` as `used/limit` (`CAD_REHEARSAL_BUDGET`, default 50; past it the build fails, `rehearsal_budget`, naming the choice point; with no survivor it fails, `no_survivor`, naming each refutation); on every build, the `kernel_budget` as `used/limit` (default 200, 50 while rehearsing, `CAD_REHEARSAL_BUDGET` overrides both; past it the build fails, `rehearsal_budget`, with no choice point named where it was not rehearsing) and the `shared_rounds` and `repeated_rounds` answered from an earlier run of the same lowered content into the same place (the content-addressed cache: the body's BLAKE3 hash with the substrate's schema hash), and the `kept_rounds` answered from a run an earlier build kept on disk (`CAD_RUN_CACHE=on`: `<out>/.cad-runs/`, while every file the run wrote still has its digest; off by default) | yes |
| `interfaces` | `path` | the interfaces the part offers, after a build: each with `kind`, `nominal`, `fit`, the `reference` it resolves through, its `resolution` in words, and `resolved` (Resolved, and of its kind and size); for an assembly, its `parts` too, each made one with its `file`, source `hash`, `envelope`, `volume`, `complete` (its own build was Built, not Partial) and the `interfaces` it brought with their `geometry` in its frame (`cylinder`: point, direction, diameter, length; `plane`: origin, normal; `holes`: one cylinder each), each tbd one with its `envelope` | yes |
| `legal_moves` | `path`, `cursor?` (a sketch or feature label, `start`, or `end`) | the words the board allows there, with the nodes each depends on; at a node holding a `?`, or at a `tbd` part's name, `fills`: its query and the words that would fill it; at a choice point's step, `fills`: the `choice`, its `kind` and the alternatives written, nothing else | no |
| `bom` | `path` | builds an assembly and answers with its bill of materials: the instances by part, an item each in the order of its first instance, with its `part`, `file` (none for a tbd part), `count`, `tbd` and `volume` each (a made part's, from its own build), a sub-assembly one item with its own items `nested` one level; `recorded` says whether the file writes `bom` (one that does not is listed all the same); the build's `status` and `failures` | yes |
| `queries` | `path` | the holes in the design (Law 12): each `?` and `tbd`, with the `node` that holds it, what is `missing`, its `kind`, the words that `fills` it, the later steps and interfaces it `blocks`, what the steps predicted past it `holds_while`, and its `line` and `column` | no |
| `export` | `path`, `format` (`step`, `stl`, `fcstd`, `dxf`, `svg`, `pdf`), `to` | builds the source and writes the finished part (a solid format, headless) or the one sheet (`dxf` headless; `svg`, `pdf` by the GUI's renderer) to `to`; the build's status and the export's facts: what was written (`of`), `format`, `executor`, `bytes` | yes |
| `render` | `path`, `name` (a sheet or a view) | builds the source and returns a PNG as image content beside its facts: a sheet drawn by the GUI's renderer (after the page reports every view drawn and every dimension valued; `retried` if it needed a second, longer settle), a view by its own projection, headless; `executor`, `rasteriser` (`rsvg-convert` first, else `cairosvg`, else macOS's `sips` or `qlmanage`), `bytes` | yes |

## Build

```
cd ~/dev/cad-engine && cargo build --release -p cad-mcp
```

## Working directory

Checked 2026-10-19 (T2.0): **Zed does not document a working directory for `context_servers`.**
The docs page (zed.dev/docs/ai/mcp) lists `command`, `args` and `env` for a local server and
nothing else; it does not mention `cwd`. Zed 1.24.3 ships no settings schema file in
`/Applications/Zed.app` (it is compiled into the binary), but the binary does carry a serde struct
`ContextServerCommand` "with 4 elements", which fits path, args, env and a timeout; I could not
read the field names from it, so that is an inference, not a quotation. Conclusion: not
supported, and the `sh -c cd` wrapper stays. The walk-through (Adam's) can refute this; if Zed
passes a cwd, the wrapper goes.

## The `context_servers` entry

Add to Zed's `settings.json`. The entry starts the binary through `sh` to fix the working
directory to the repository, so relative paths in `args` and the server's own cwd fallback work. If FreeCAD is not in
`/Applications`, set `FREECADCMD` under `env`.

```json
"context_servers": {
  "cad-mcp": {
    "command": "/bin/sh",
    "args": ["-c", "cd \"$HOME/dev/cad-engine\" && exec target/release/cad-mcp"],
    "env": {}
  }
}
```

## Paths

Tools take an absolute `path`, or a relative one. A relative path is looked for first under the
**project root**, then under the server's working directory; the first place that holds the file
wins, and if none does the error names the first place tried.

The project root is fixed by the first absolute path the session uses that lies in a project: the
nearest ancestor of that file containing `.git`; if there is none, the nearest containing
`Cargo.toml`. Until one is seen, the base is the working directory's own project root (or the
working directory, where it is in none). Later absolute paths do not move it. So an agent that
passes project-relative paths works whichever directory Zed starts the server in, provided an
absolute path went first or the wrapper's `cd` put the server in the project.

**The server reads and writes only inside the project** (cad-asm-007 ruling 3). Every path a tool
is given, read (`check`, `build`, `outline`, `interfaces`, `legal_moves`, `bom`, `queries`, `render`, `export`'s
source) or written (`export`'s `to`), absolute or relative, must lie inside the project root once
`.` and `..` are taken out and links followed; one outside it is an error answer (`invalid_params`,
"… is outside the project (…)"), nothing is read or written, and the root does not move. The part
files an assembly names are read beside it by the engine, which confines them the same way
(cad-core-000 ruling 2): each must lie inside the design's own project root (the nearest ancestor
of the design with `.git`, else `Cargo.toml`) once links are followed, or the build fails with a
`part` failure saying "… is outside the project (…)" and the part is not read.

A line on stdin that is not JSON at all, or that nests past the reader's limit, gets no answer:
rmcp's transport drops it, where JSON-RPC asks for a -32700 parse error. That framing is rmcp's,
not the server's to re-frame (cad-asm-007 ruling 4); a request it can read always gets an answer.

## Walk-through

Open `examples/plate.cad` in Zed (File ▸ Open, or `zed ~/dev/cad-engine/examples/plate.cad`), open the
Agent panel, and check that `cad-mcp` shows a green dot in its settings list. Ask the agent: "Check
examples/plate.cad and then build it." The agent calls `check`, which answers with no diagnostics and
both sketches (`Outline`, `Bore`) at zero degrees of freedom, then `build`, which answers `built`,
a volume of 8000 − 250π mm³ (≈ 7214.6), a 40 × 20 × 10 bounding box and no unpredicted features. Ask it
for the vocabulary first if it should learn the words: `vocabulary` returns every word with its signature
and example.
