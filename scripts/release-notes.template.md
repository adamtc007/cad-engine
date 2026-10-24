# cad-engine {{VERSION}}

<!-- The owner's words: what this release is, for the FreeCAD forum and Discord. -->

Built from `{{COMMIT}}` with {{RUSTC}}, on {{MACOS}} ({{ARCH}}). The binary is not signed yet (the owner signs and
notarises it, then tags the commit).

## What is in the tarball

| Path | What |
| --- | --- |
| `cad-mcp` | the MCP server Zed starts (stdio): `vocabulary`, `outline`, `check`, `build`, `interfaces`, `legal_moves`, `bom`, `queries`, `export`, `render` |
| `examples/` | the designs, which are also the conformance suite for a FreeCAD version |
| `demos/` | six canned demos, each with a README (what to say to Sage, what to expect, what to look at, the facts) |
| `substrate/` | the pinned FreeCAD schema and the engine's own FreeCAD settings: set `CAD_SUBSTRATE_DIR` to this directory |
| `conformance/` | the facts every example built on FreeCAD {{FREECAD}}, and the report of this release's run against them |
| `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `docs/zed-context-server.md` | how to start, the licences, the server's tools in full |

## Tested with

- FreeCAD {{FREECAD}}, OCCT {{OCCT}}
- {{MACOS}} ({{ARCH}})
- The gate at `{{COMMIT}}`: <!-- the owner: check-item / check-exit result, tests passed / failed / ignored -->

## Conformance on FreeCAD {{FREECAD}}

{{CONFORMANCE}}

## Known limits

See the README, "Limits, and what is measured". `demos/run.sh` needs the source tree (it builds the conformance
runner); from the tarball, ask Sage to build a demo's example instead.

## Licence

MIT OR Apache-2.0. cad-engine does not link against FreeCAD: it runs `freecadcmd` as a separate program.
