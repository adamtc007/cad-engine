# cad-transport — the Fusion add-in

The transport cad-engine reaches Fusion through (T5.3; dispatch T5). It is
dumb in the same way FreeCAD's worker is (Law 3): it runs the script it is
sent in Fusion's API and returns what the script printed. It decides
nothing. Each request gets a design document of its own, which is closed
unsaved afterwards. Fusion has no headless mode, so the add-in runs inside a
live Fusion.

## Install (once, by the owner)

1. Open Fusion.
2. Choose **Utilities → Scripts and Add-Ins** (Shift+S) and open the
   **Add-Ins** tab.
3. Click **+** (add an existing add-in) and choose the folder
   `substrate/fusion/cad-transport/` in this repository. Fusion runs the add-in
   from that folder; no copy is made.
4. Select **cad-transport**, tick **Run on Startup**, and click **Run**.

Once it is running, the add-in writes the localhost port it listens on to
`substrate/fusion/port`. Git ignores that file. When the add-in stops, it
deletes the file. If the file is missing, Fusion is not reachable, and every
client says so rather than working around it.

### Or install by link (the owner, 2026-10-31)

Fusion also loads add-ins from `~/Library/Application Support/Autodesk/Autodesk Fusion 360/API/AddIns/`.
A symlink there keeps Fusion running the add-in from the repository:

    ln -sfn ~/dev/cad-engine/substrate/fusion/cad-transport \
      "$HOME/Library/Application Support/Autodesk/Autodesk Fusion 360/API/AddIns/cad-transport"

Restart Fusion; the manifest's `runOnStartup` starts it. The add-in resolves its own
path with `realpath`, so the port file is written beside this folder in the repository,
not beside the link.

## Check it

    python3 -I substrate/fusion/send.py --probe

This sends `probe.py` through the transport. The probe reads Fusion's
version and the API types the emitter will set, and the client writes them
to `substrate/fusion-<version>.json`, the way cad-freecad's probe records
FreeCAD's types in `substrate/<version>.json`.

    python3 -I substrate/fusion/send.py some-script.py [timeout-seconds]

This sends any script and prints the reply.

## The protocol

The client sends one JSON line per request:
`{"id": …, "script": "…", "timeout": seconds}`.

The add-in answers each request with one JSON line:
`{"id", "ok", "stdout", "stderr", "error", "fusion", "seconds"}`.

`error` is `null` when the script ran. Otherwise it is
`{"type", "message", "traceback"}`:

- a script that raises reports the exception's type name;
- a run past its timeout reports `Timeout` (the add-in finishes that run
  before it reads the next request);
- a line that is not a request reports `Request`.

The script runs on Fusion's main thread, in a fresh namespace that holds
`adsk`, `app`, `doc`, `design` and `root`.

## What it does not do

These are Appendix A's lessons from FreeCAD's GUI, applied before any run:

- It changes no preference.
- It keeps no state from one request to the next, so no document can race
  another's.
- It shows no dialog.
- It never decides validity. `isValid` is reference liveness at most; validity is the board's reads (T5 rulings on cad-core-034-R2).
