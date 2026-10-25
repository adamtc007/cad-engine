"""Send a script through cad-transport, the Fusion add-in, and print its
reply (T5.3; a client for the hand, cad-fusion's worker is the engine's).

    python3 -I substrate/fusion/send.py SCRIPT [TIMEOUT [OUT]]
    python3 -I substrate/fusion/send.py --probe     write substrate/fusion-<version>.json

With OUT, the script is sent with `OUT = "<OUT>"` ahead of it (the
directory a script such as spike-plate.py writes its STEP to). The port is the one the add-in wrote to substrate/fusion/port; without it
Fusion is not reachable, and that is said, not worked round."""
import json, socket, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent

def send(script, timeout):
    port_file = HERE / "port"
    if not port_file.is_file():
        sys.exit(f"Fusion is not reachable: no {port_file} (is the cad-transport add-in running?)")
    port = int(port_file.read_text().strip())
    with socket.create_connection(("127.0.0.1", port), timeout=timeout + 30) as s:
        s.sendall((json.dumps({"id": 1, "script": script, "timeout": timeout}) + "\n").encode())
        return json.loads(s.makefile("r", encoding="utf-8").readline())

def main():
    if sys.argv[1:] == ["--probe"]:
        reply = send((HERE / "probe.py").read_text(), 120)
        if not reply["ok"]:
            sys.exit(json.dumps(reply["error"]))
        line = next(l for l in reply["stdout"].splitlines() if l.startswith("RESULT probe="))
        probe = json.loads(line.removeprefix("RESULT probe="))
        out = HERE.parent / f"fusion-{probe['fusion']}.json"
        out.write_text(json.dumps(probe, indent=1, sort_keys=True) + "\n")
        print(out)
        return
    timeout = float(sys.argv[2]) if len(sys.argv) > 2 else 300.0
    script = Path(sys.argv[1]).read_text()
    if len(sys.argv) > 3:
        out = Path(sys.argv[3]).resolve()
        out.mkdir(parents=True, exist_ok=True)
        script = f"OUT = {json.dumps(str(out))}\n" + script
    print(json.dumps(send(script, timeout), indent=1))

main()
