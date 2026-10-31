## ID
cad-core-034 — dispatch EOP-DISPATCH-CAD-T5, row T5.4 (the Fusion emitter and kernel profile), tranche T5, on "Un-parked" (owner, 2026-10-31). Branch main, code at `70e9437`, not pushed. **Stopped at step 0: the add-in is not up.**

## Done
Nothing landed: no code, no probe record, no step 1. The prompt and the un-parking ruling both say a step that finds Fusion not live STOPs. T5.4 stays open.

**Step 0, what the transport returned, verbatim:**

    $ python3 -I substrate/fusion/send.py --probe
    Fusion is not reachable: no /Users/adamtc007/dev/cad-engine/substrate/fusion/port (is the cad-transport add-in running?)
    exit=1

`send.py` was the client used, not `cad-fusion`'s `Worker`. Both find the add-in only through that port file (`worker.rs`: "no port file"), so the worker would refuse for the same reason. It was not built to show that.

**What is up and what is not:**
- Fusion itself is running: PID 1256, build directory `7698c9b1…`, listening on localhost ports 9766, 27182, 49535–49537. These are not cad-transport's, because the add-in writes its port to the file and the file is absent.
- Fusion answers. Autodesk's own MCP connector returned, for a read of the open documents, `{"message": "0 open document(s)", "results": [], "success": true}`. This read changed nothing and was not the probe.
- `substrate/fusion/port` is absent, so the add-in is either not installed or not running. The add-in's stop also removes the file, so the absence does not say which.
- Registration could not be settled from disk: `cad-transport` and `cad-engine` appear in neither `Fusion360_2704.1.36_cached_addins.xml` nor `…_addins_to_load.xml`, but both are dated 3 August, so they may be stale. `API/AddIns` under `Autodesk Fusion 360` is empty, which is expected either way (the README's install adds the folder in place, no copy).
- `CAD_FUSION` is unset in this session's shell. The ruling asks for `CAD_FUSION=1`; `send.py` does not read it, but the live test does.

**What the owner does to open step 0** (`substrate/fusion/README.md`, "Install"):
1. In Fusion, press Shift+S and open the **Add-Ins** tab.
2. If `cad-transport` is not listed, click **+** and choose `substrate/fusion/cad-transport/`.
3. Select it, tick **Run on Startup**, click **Run**.
4. `substrate/fusion/port` should now exist, and `python3 -I substrate/fusion/send.py --probe` should write `substrate/fusion-<version>.json`.

## Files
`receipts/inbox/cad-core-034.md` only.

## Tests
No gate run: nothing to gate. check-step and check-item did not run and Fusion's add-in was not started. The transport has never been run live (T5.3 closed built-not-measured), so step 0's first success will also be its first measurement.

Cleanup: nothing needed cleaning. No build, test run, database, worktree or scratch output.

## Deviations
1. **One read outside the prompt's route:** the MCP read quoted above, used only to tell "Fusion down" from "add-in down". The reason is that the receipt's remedy differs between the two.
2. **Not done, on purpose:** the add-in was not started or installed through Fusion's MCP script tool, and the probe and `isValid` tests were not run over it. Installing is the README's owner step, the prompt names the worker as the route and says STOP, and measurements taken over another channel would not measure the transport this item depends on.

## Open questions
1. Which is wanted: the owner starts cad-transport and this prompt is re-sent as `cad-core-034-R2` from step 0 (assumed, and what the dispatch says), or a ruling that Autodesk's MCP connector may stand in as the transport? The connector is reachable now, but its use would change T5.3's ruled shape (a dumb add-in on a socket, with the worker's timeouts and crash handling), so it needs a ruling and is not a session's call.

## R/T
Open questions raised 1 · halt yes (built nothing) · A.12 bumps 0 · Appendix B checks added 0. Tranche running total not recomputed here.

## INV
Not applicable: no money or universe; nothing ran.
