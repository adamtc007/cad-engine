"""cad-transport: the Fusion add-in cad-engine sends its scripts through
(T5.3 step 1). Dumb transport (Law 3; dispatch T5 standing ruling 2): it
executes what it is sent and reports; it decides nothing.

On start it listens on a localhost TCP port the system picks, and writes
the port number to `substrate/fusion/port` (beside this folder); on stop
it removes the file. A request is one line of JSON:

    {"id": <any>, "script": "<the emitted script>", "timeout": <seconds>}

and its reply one line of JSON:

    {"id": <the request's>, "ok": true|false, "stdout": "...", "stderr": "...",
     "error": null | {"type": "...", "message": "...", "traceback": "..."},
     "fusion": "<Fusion's version>", "seconds": <elapsed>}

Each request is run on Fusion's main thread (its API is not to be called
from another), one at a time, in a design document of its own made for
it and closed unsaved after it, in a fresh namespace holding `adsk`,
`app`, `doc`, `design` and `root`; what the script prints is the report.
A script that raises is an error of its type (`ok` false); one that does
not finish within its timeout is a `Timeout` error, and the connection's
next request waits for it. A malformed request is a `Request` error.

What it does not do, from Appendix A's lessons with FreeCAD's GUI: it
sets no preference and keeps no state between requests (each has its own
document, so none races another's); it shows no dialog; and it reads no
validity for the script: a script that wants validity reads it itself."""

import contextlib
import io
import json
import os
import queue
import socket
import threading
import time
import traceback

import adsk.core
import adsk.fusion

EVENT = "cad-engine.cad-transport.run"
PORT_FILE = os.path.join(os.path.dirname(os.path.dirname(os.path.realpath(__file__))), "port")

app = None
event = None
handlers = []
server = None
pending = queue.Queue()
stopping = threading.Event()


class Request:
    """A request waiting for the main thread, and its reply when made."""

    def __init__(self, body):
        self.body = body
        self.reply = None
        self.done = threading.Event()


def execute(body):
    """Run one request's script in a design document of its own."""
    started = time.monotonic()
    out, err = io.StringIO(), io.StringIO()
    error = None
    doc = None
    try:
        doc = app.documents.add(adsk.core.DocumentTypes.FusionDesignDocumentType)
        design = adsk.fusion.Design.cast(app.activeProduct)
        space = {
            "__name__": "__cad_transport__",
            "adsk": adsk,
            "app": app,
            "doc": doc,
            "design": design,
            "root": design.rootComponent,
        }
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            exec(compile(body["script"], "<cad-engine script>", "exec"), space)
    except BaseException as e:  # reported, never raised into Fusion
        error = {"type": type(e).__name__, "message": str(e), "traceback": traceback.format_exc()}
    finally:
        if doc is not None:
            try:
                doc.close(False)
            except BaseException as e:
                if error is None:
                    error = {"type": "Close", "message": str(e), "traceback": traceback.format_exc()}
    return {
        "id": body.get("id"),
        "ok": error is None,
        "stdout": out.getvalue(),
        "stderr": err.getvalue(),
        "error": error,
        "fusion": app.version,
        "seconds": round(time.monotonic() - started, 3),
    }


class RunHandler(adsk.core.CustomEventHandler):
    """On the main thread: run every request waiting."""

    def notify(self, args):
        while True:
            try:
                r = pending.get_nowait()
            except queue.Empty:
                return
            r.reply = execute(r.body)
            r.done.set()


def failure(rid, kind, message):
    return {"id": rid, "ok": False, "stdout": "", "stderr": "",
            "error": {"type": kind, "message": message, "traceback": ""},
            "fusion": app.version if app else "", "seconds": 0.0}


def serve(conn):
    """One connection: a request a line, a reply a line, in order."""
    with conn:
        lines = conn.makefile("r", encoding="utf-8", newline="\n")
        for line in lines:
            if stopping.is_set():
                return
            try:
                body = json.loads(line)
                if not isinstance(body, dict) or not isinstance(body.get("script"), str):
                    raise ValueError("a request is an object with a script")
                timeout = float(body.get("timeout", 300))
            except (ValueError, TypeError) as e:
                reply = failure(None, "Request", str(e))
            else:
                r = Request(body)
                pending.put(r)
                app.fireCustomEvent(EVENT, "")
                if not r.done.wait(timeout):
                    conn.sendall((json.dumps(failure(body.get("id"), "Timeout", f"not finished in {timeout} s")) + "\n").encode("utf-8"))
                    # the next request waits for this one
                    r.done.wait()
                    continue
                reply = r.reply
            conn.sendall((json.dumps(reply) + "\n").encode("utf-8"))


def listen(sock):
    while not stopping.is_set():
        try:
            conn, _ = sock.accept()
        except OSError:
            return
        # one connection at a time: requests are run one at a time anyway;
        # a client that goes away mid-request ends its connection, not the add-in
        try:
            serve(conn)
        except OSError:
            pass


def run(context):
    global app, event, server
    app = adsk.core.Application.get()
    event = app.registerCustomEvent(EVENT)
    h = RunHandler()
    event.add(h)
    handlers.append(h)
    server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    server.bind(("127.0.0.1", 0))
    server.listen(1)
    with open(PORT_FILE, "w") as f:
        f.write(f"{server.getsockname()[1]}\n")
    threading.Thread(target=listen, args=(server,), daemon=True).start()


def stop(context):
    stopping.set()
    try:
        os.remove(PORT_FILE)
    except OSError:
        pass
    if server is not None:
        server.close()
    if app is not None:
        for h in handlers:
            event.remove(h)
        app.unregisterCustomEvent(EVENT)
