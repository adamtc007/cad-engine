# cad-core-039 — T8.5: the proa's beam socket, drawn

## Step 0: the words (written before any design file)

**Words to use.** Base: `let`, `library`, `density`, `xy`, `sketch` (on a plane, and on a face), `end-sketch`, `at`, `origin`, `circle`, `shoulder`, `journal`, `taper`, `line`, `revolve`, `groove`, `pad`, `pocket`, `through`, `polar`, `face-of`, `walls-of`, `top-of`, `bottom-of`, `expose` (`:kind taper`, `face`, `bore`, `journal` with `:thread`, `axis`, `bolt-circle`), `tbd`, `part`, `instance`, `place` (`:at`, `:rotate`, `:travel`), `ground`, `variant`, `mate`, `pressed`, `bom`. The existing derived words reused: `pin-boss` (the draw bolt's shank and head, raised in the socket's frame) and `pin-bores` (the hinge pin's cross hole for its clip). No base word is added and no pack is changed.

**Derived words needed** (in `examples/proa/fittings.cad`), each a drawing-office action, factored into an outline and a feature as the eleven are:
- `flanged-seat`: turn the socket's seat, a flange at its foot and a round body above it.
- `taper-socket`: bore the seat's tapered socket from its mouth, with the tapped hole through its floor.
- `taper-sleeve`: turn the liner, a cone outside and a cone inside.
- `tapered-plug`: turn the beam end's plug, a cone under a neck and a round head.
- `bolt-bore`: bore a bolt's clearance hole on a turned part's axis, counterbored for its head.
- `drill-circle`: drill a ring of holes through a face, on a circle about its centre (the seat's six for the pod, the plug's four for the beam).

How the board is to read it (stated before building, so the build can prove it wrong). The plug's cone in the liner's cone is taper in taper, a revolute joint (cad-core-023 S4). The liner is held in the seat by its cone and its foot on the seat's floor, the D1 row, so it is fixed. The tight draw bolt is `pressed` in the seat's tapped hole: the board reads a threaded journal pressed into its bore as fixed. When the bolt is eased it is `mate`d there instead, which is the helical row, and the plug is carried on the bolt by its axis and the bolt head's face, a revolute joint.
