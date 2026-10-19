# Zed context server: `cad-mcp`

`cad-mcp` is a stdio MCP server (rmcp 3.5.1). It reads `.cad` files and never writes one. Tools:

| Tool | Input | Answers |
| --- | --- | --- |
| `vocabulary` | `domain?` (`sketch` or `feature`) | each word with signature, gloss, example |
| `check` | `path` | diagnostics with line and column; per-sketch DoF; no kernel run |
| `build` | `path` | the execution loop's outcome: per-feature facts, volume, bounding box, unpredicted count, kernel version, legal moves at the end |
| `legal_moves` | `path`, `cursor?` (a sketch or feature label, `start`, or `end`) | the words the board allows there, with the nodes each depends on |

## Build

```
cd ~/dev/cad-engine && cargo build --release -p cad-mcp
```

## The `context_servers` entry

Add to Zed's `settings.json`. Paths are relative to the server's working directory, so the entry
starts the binary through `sh` to fix that directory (`cwd`) to the repository. If FreeCAD is not in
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

The same in plain terms: command `/bin/sh`; args `-c 'cd $HOME/dev/cad-engine && exec target/release/cad-mcp'`;
cwd `$HOME/dev/cad-engine`. (Zed's `command` carries a path, args and env; a working directory is
set by the `cd`.)

## Walk-through

Open `examples/plate.cad` in Zed (File ▸ Open, or `zed ~/dev/cad-engine/examples/plate.cad`), open the
Agent panel, and check that `cad-mcp` shows a green dot in its settings list. Ask the agent: "Check
examples/plate.cad and then build it." The agent calls `check`, which answers with no diagnostics and
both sketches (`Outline`, `Bore`) at zero degrees of freedom, then `build`, which answers `built`,
a volume of 8000 − 250π mm³ (≈ 7214.6), a 40 × 20 × 10 bounding box and no unpredicted features. Ask it
for the vocabulary first if it should learn the words: `vocabulary` returns every word with its signature
and example.
