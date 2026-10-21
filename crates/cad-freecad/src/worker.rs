//! The persistent headless worker (T3.0): one `freecadcmd` kept alive for a
//! build session, so the rounds after the first skip the process start-up.
//! The same dumb transport as a per-run script (Law 3): the emitted script is
//! written as before, and the worker is only told, on its stdin, to run that
//! file; it creates, sets, recomputes and reports, in a fresh namespace, then
//! closes the documents it opened and prints an end marker. The driver below
//! has no logic of its own. Any protocol error (the process gone, no end
//! marker in time, no start) retires the worker and the round is run per-run,
//! the reason reported; headless per-run stays the default where the worker is
//! switched off (`CAD_WORKER=off`). FreeCAD is named here only (rule 8).

use crate::run::{Report, RunError, done, freecadcmd};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

/// The marker a request's reply ends with.
const END: &str = "@@END@@";

/// How long the worker may take over a request, and to start.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
const START_TIMEOUT: Duration = Duration::from_secs(60);

/// What the worker runs: read a line, `RUN <script path>`, run the file in a
/// fresh namespace (a failure printed, not raised), close every document the
/// script left open, say it is finished. The scripts print their own facts.
const DRIVER: &str = r#"import sys, traceback
import FreeCAD as App
print("@@READY@@", flush=True)
for line in sys.stdin:
    verb, _, path = line.rstrip("\n").partition(" ")
    if verb != "RUN":
        continue
    try:
        exec(compile(open(path).read(), path, "exec"), {"__name__": "__worker__"})
    except BaseException:
        traceback.print_exc(file=sys.stdout)
    for name in list(App.listDocuments()):
        try:
            App.closeDocument(name)
        except Exception:
            pass
    print("@@END@@", flush=True)
"#;

struct Live {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

enum State {
    /// Not started yet.
    Idle,
    Live(Live),
    /// Retired: per-run from here, and why.
    Retired(String),
}

/// A build session's headless kernel: one worker process for all its rounds.
pub struct Session {
    state: Mutex<State>,
}

impl Default for Session {
    fn default() -> Self {
        Session::new()
    }
}

/// Whether the worker is switched off (`CAD_WORKER=off`).
fn off() -> bool {
    std::env::var("CAD_WORKER").is_ok_and(|v| v == "off")
}

fn start(driver: &Path) -> Result<Live, String> {
    let mut command = Command::new(freecadcmd());
    command
        .arg("-c")
        .arg(format!("exec(open({:?}).read())", driver.to_string_lossy()));
    spawn(command)
}

/// Start `command` as a worker and wait for it to say it is ready.
fn spawn(mut command: Command) -> Result<Live, String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("could not start: {e}"))?;
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("no pipes".to_owned());
    };
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let live = Live {
        child,
        stdin,
        lines,
    };
    loop {
        match live.lines.recv_timeout(START_TIMEOUT) {
            Ok(l) if l == "@@READY@@" => return Ok(live),
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => return Err("did not start in time".to_owned()),
            Err(RecvTimeoutError::Disconnected) => return Err("exited at start".to_owned()),
        }
    }
}

/// One request: the file to run, and what it printed until the end marker.
fn request(live: &mut Live, script: &Path) -> Result<String, String> {
    writeln!(live.stdin, "RUN {}", script.to_string_lossy())
        .and_then(|()| live.stdin.flush())
        .map_err(|e| format!("could not send: {e}"))?;
    let mut text = String::new();
    loop {
        match live.lines.recv_timeout(REQUEST_TIMEOUT) {
            Ok(l) if l == END => return Ok(text),
            Ok(l) => {
                text.push_str(&l);
                text.push('\n');
            }
            Err(RecvTimeoutError::Timeout) => return Err("no reply in time".to_owned()),
            Err(RecvTimeoutError::Disconnected) => return Err("exited mid-request".to_owned()),
        }
    }
}

impl Session {
    pub fn new() -> Session {
        Session {
            state: Mutex::new(State::Idle),
        }
    }

    /// [`run`](crate::run::run) in this session's worker.
    pub fn run(&self, body: &cad_lower::api::Body, out_dir: &Path) -> Result<Report, RunError> {
        crate::run::run_in(body, out_dir, Some(self))
    }

    /// Run `script` (already written) in the worker, starting it if this is
    /// the first round; the report says how the round was run: `started`,
    /// `reused`, `per-run` (the worker is off), or `fallback: why` once a
    /// protocol error has retired it.
    pub(crate) fn execute(&self, script: &Path) -> Result<Report, RunError> {
        let per_run = |how: String| {
            let mut r = crate::run::run_headless(script)?;
            r.insert("kernel.worker".to_owned(), how);
            Ok(r)
        };
        if off() {
            return per_run("per-run".to_owned());
        }
        let Ok(mut state) = self.state.lock() else {
            return per_run("fallback: the worker's lock was poisoned".to_owned());
        };
        let mut how = "reused";
        if matches!(*state, State::Idle) {
            let driver = script.with_extension("worker.py");
            *state = std::fs::write(&driver, DRIVER)
                .map_err(|e| format!("could not write the driver: {e}"))
                .and_then(|()| start(&driver))
                .map_or_else(State::Retired, State::Live);
            how = "started";
        }
        let reply = match &mut *state {
            State::Live(live) => request(live, script),
            State::Retired(why) => {
                let why = why.clone();
                drop(state);
                return per_run(format!("fallback: {why}"));
            }
            State::Idle => Err("not started".to_owned()),
        };
        match reply {
            Ok(text) => {
                let mut r = done(text)?;
                r.insert("kernel.worker".to_owned(), how.to_owned());
                Ok(r)
            }
            Err(why) => {
                *state = State::Retired(why.clone());
                drop(state);
                per_run(format!("fallback: {why}"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in worker: a shell that says it is ready, then runs `body`.
    fn stand_in(body: &str) -> Live {
        let mut c = Command::new("sh");
        c.arg("-c").arg(format!("echo @@READY@@; {body}"));
        spawn(c).expect("the stand-in starts")
    }

    fn script(name: &str, text: &str) -> std::path::PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/worker-tests");
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join(name);
        std::fs::write(&path, text).expect("write");
        path
    }

    /// A request is the lines printed up to the end marker, and the next
    /// request starts from there.
    #[test]
    fn a_reply_ends_at_the_marker_and_the_next_request_starts_after_it() {
        let mut w =
            stand_in("while read verb path; do echo \"RESULT seen=$path\"; echo @@END@@; done");
        let first = request(&mut w, Path::new("/a.py")).expect("first");
        let second = request(&mut w, Path::new("/b.py")).expect("second");
        assert_eq!(first, "RESULT seen=/a.py\n");
        assert_eq!(second, "RESULT seen=/b.py\n");
    }

    /// A worker that is gone is a protocol error, named; one that never
    /// started is too.
    #[test]
    fn a_worker_that_is_gone_is_a_protocol_error() {
        let mut gone = stand_in("read line; exit 0");
        let why = request(&mut gone, Path::new("/a.py")).expect_err("it exited mid-request");
        assert_eq!(why, "exited mid-request");
        let mut c = Command::new("sh");
        c.arg("-c").arg("exit 0");
        assert_eq!(spawn(c).err().as_deref(), Some("exited at start"));
    }

    /// On a protocol error the round is run per-run, the answer is the same
    /// facts, and the worker stays retired, the reason in each round's report.
    #[test]
    fn a_protocol_error_runs_the_round_per_run_and_says_so() {
        let py = script(
            "done.py",
            "print('RESULT done=True', flush=True)\nprint('RESULT x=1', flush=True)\n",
        );
        let session = Session {
            state: Mutex::new(State::Live(stand_in("read line; exit 0"))),
        };
        let first = session.execute(&py).expect("per-run answers");
        assert_eq!(
            first.get("kernel.worker").map(String::as_str),
            Some("fallback: exited mid-request")
        );
        assert_eq!(first.get("x").map(String::as_str), Some("1"));
        let second = session.execute(&py).expect("still per-run");
        assert_eq!(
            second.get("kernel.worker").map(String::as_str),
            Some("fallback: exited mid-request")
        );
    }

    /// The real worker: the first round starts it, the next reuses it, a
    /// script that raises is a failed round and not a dead worker, and the
    /// documents of one round are not there in the next.
    #[test]
    fn the_real_worker_is_started_once_and_reused() {
        let session = Session::new();
        let round = "import FreeCAD as App\nn = len(App.listDocuments())\ndoc = App.newDocument('rt')\nprint('RESULT docs_before=%d' % n, flush=True)\nprint('RESULT done=True', flush=True)\n";
        let py = script("round.py", round);
        let first = session.execute(&py).expect("first round");
        assert_eq!(
            first.get("kernel.worker").map(String::as_str),
            Some("started")
        );
        assert_eq!(first.get("docs_before").map(String::as_str), Some("0"));
        let second = session.execute(&py).expect("second round");
        assert_eq!(
            second.get("kernel.worker").map(String::as_str),
            Some("reused")
        );
        assert_eq!(second.get("docs_before").map(String::as_str), Some("0"));
        let bad = script("bad.py", "raise ValueError('a script that fails')\n");
        assert!(
            matches!(session.execute(&bad), Err(RunError::Incomplete(t)) if t.contains("a script that fails"))
        );
        let third = session.execute(&py).expect("the worker lives on");
        assert_eq!(
            third.get("kernel.worker").map(String::as_str),
            Some("reused")
        );
    }
}
