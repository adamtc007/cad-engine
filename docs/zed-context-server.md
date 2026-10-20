# Zed context server: `cad-mcp`

`cad-mcp` is a stdio MCP server (rmcp 3.5.1). It reads `.cad` files and never writes one. Tools:

| Tool | Input | Answers |
| --- | --- | --- |
| `vocabulary` | `domain?` (`sketch` or `feature`) | each word with signature, gloss, example |
| `check` | `path` | diagnostics with line and column (each hole in the design, a `?` or a `tbd`, is an `info` diagnostic at its span, code `Q0001`, so Zed shows it inline; the structured list is beside it as `queries`); per-sketch DoF (a sketch that errored is listed with state `Errored` and its first problem's code); no kernel run |
| `build` | `path` | the execution loop's outcome: `status` (`built` only when the whole design is, `partial` when it has holes, a `?` or a `tbd` part, and what is determined was built, or `failed`, as when an interface is Lost at the tip, C0050), per-sketch solver DoF beside the ledger's (`solver_dof`), per-feature facts, volume, bounding box, `unpredicted` (features with neither a prediction nor a kernel fact at the end) and `settled` (features the board could not predict and the kernel did; never counted as unpredicted), kernel version, legal moves at the end, the interfaces, the `queries`, and the drawing's `dimensions` (each with its view, kind, its resolution in the view, the view's and the solid's edge or vertices it is drawn on, the board's `predicted` number and the kernel's `measured` value), and the `exports` (each sheet written, its `format`, `path` inside the build's output directory, `bytes`, and the `executor`: `headless` for DXF, `gui` for SVG and PDF, which only FreeCAD's GUI renderer draws) |
| `interfaces` | `path` | the interfaces the part offers, after a build: each with `kind`, `nominal`, `fit`, the `reference` it resolves through, its `resolution` in words, and `resolved` (Resolved, and of its kind and size) |
| `legal_moves` | `path`, `cursor?` (a sketch or feature label, `start`, or `end`) | the words the board allows there, with the nodes each depends on; at a node holding a `?`, or at a `tbd` part's name, `fills`: its query and the words that would fill it |
| `queries` | `path` | the holes in the design (Law 12): each `?` and `tbd`, with the `node` that holds it, what is `missing`, its `kind`, the words that `fills` it, the later steps and interfaces it `blocks`, and its `line` and `column`; no kernel |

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

The project root is fixed by the first absolute path the session uses: the nearest ancestor of
that file containing `.git`; if there is none, the nearest containing `Cargo.toml`; if there is
neither, the session has no root and only the working directory is a base. Later absolute paths
do not move it. So an agent that passes project-relative paths works whichever directory Zed
starts the server in, provided an absolute path went first or the wrapper's `cd` put the server
in the project.

## Walk-through

Open `examples/plate.cad` in Zed (File ▸ Open, or `zed ~/dev/cad-engine/examples/plate.cad`), open the
Agent panel, and check that `cad-mcp` shows a green dot in its settings list. Ask the agent: "Check
examples/plate.cad and then build it." The agent calls `check`, which answers with no diagnostics and
both sketches (`Outline`, `Bore`) at zero degrees of freedom, then `build`, which answers `built`,
a volume of 8000 − 250π mm³ (≈ 7214.6), a 40 × 20 × 10 bounding box and no unpredicted features. Ask it
for the vocabulary first if it should learn the words: `vocabulary` returns every word with its signature
and example.
