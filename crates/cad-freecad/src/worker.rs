//! The persistent headless worker (T3.0): one `freecadcmd` kept alive for a
//! build session, so the rounds after the first skip the process start-up.
//! The same dumb transport as a per-run script (Law 3): the emitted script is
//! written as before, and the worker is only told, on its stdin, to run that
//! file; it creates, sets, recomputes and reports, in a fresh namespace, then
//! closes the documents it opened and prints an end marker. The driver below
//! has no logic of its own. Any protocol error (the process gone, no end
//! marker in time) ends the worker and the round is run per-run, the reason
//! reported; the next round starts a new one, saying why (cad-asm-000 ruling
//! 4: restarted on any protocol error, reported). A worker that cannot be
//! started at all is retired for per-run. One left idle for five minutes is
//! stopped, and the next round starts another. Each round reports the
//! worker's process id and how many the session has started, so that a
//! caller holding one session across calls (the MCP server) can show it is
//! the same worker. Headless per-run stays the default where the worker is
//! switched off (`CAD_WORKER=off`). What the process writes to its stderr (the
//! kernel's own messages, FreeCAD's progress) is read per request too, up to
//! the same end marker, and goes into the round's report, as a per-run round's
//! does (cad-asm-000 ruling 6). FreeCAD is named here only (rule 8).

use crate::run::{Report, RunError, STDERR, done, facts_of, take_facts};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

/// The marker a request's reply ends with.
const END: &str = "@@END@@";

/// How long the worker may take over a request, and to start.
#[cfg(not(test))]
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
#[cfg(test)]
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const START_TIMEOUT: Duration = Duration::from_secs(60);
/// How long a worker may sit idle before it is stopped (cad-asm-000 ruling
/// 4), and how often that is looked at.
const IDLE_TIMEOUT: Duration = Duration::from_secs(300);
const IDLE_CHECK: Duration = Duration::from_secs(15);
/// How long stderr may lag stdout's end marker (shorter in the tests, which
/// wait it out once).
#[cfg(not(test))]
const STDERR_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(test)]
const STDERR_TIMEOUT: Duration = Duration::from_secs(2);

/// What the worker runs: read a line, `RUN <script path>`, run the file in a
/// fresh namespace (a failure printed, not raised), close every document the
/// script left open, say it is finished, on stdout and then on stderr (on a
/// line of its own: the kernel may leave a line unfinished there). The scripts
/// write their own facts, to a file of their own (`run::facts_of`).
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
    print("\n@@END@@", file=sys.stderr, flush=True)
"#;

struct Live {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    /// What it writes to stderr, line by line.
    errors: Receiver<String>,
    /// When it last answered (or started).
    last: Instant,
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

enum State {
    /// Not started yet; or stopped, and why (a protocol error, idle).
    Idle(Option<String>),
    Live(Live),
    /// Retired: it could not be started; per-run from here, and why.
    Retired(String),
}

/// The session's worker and how many it has started.
struct Inner {
    state: State,
    starts: u32,
    /// Whether a thread is watching for the worker going idle.
    watched: bool,
}

/// A build session's headless kernel: one worker process for all its rounds,
/// or, held across calls, for all of them.
pub(crate) struct Session {
    inner: Arc<Mutex<Inner>>,
    idle: Duration,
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
    let mut command =
        crate::run::headless().map_err(|e| format!("could not copy its settings: {e}"))?;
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
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not start: {e}"))?;
    let (Some(stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("no pipes".to_owned());
    };
    let live = Live {
        child,
        stdin,
        lines: reader(stdout),
        errors: reader(stderr),
        last: Instant::now(),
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

/// A thread reading `pipe` line by line into a channel.
fn reader(pipe: impl std::io::Read + Send + 'static) -> Receiver<String> {
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(pipe).lines() {
            let Ok(line) = line else { break };
            if send.send(line).is_err() {
                break;
            }
        }
    });
    lines
}

/// What the worker wrote to stderr for the request just answered: every line
/// up to the end marker (those written at start-up go with the first). The
/// marker is written on a line of its own, so where the line before it was
/// finished it leaves an empty line, which is the marker's and dropped.
fn errors(live: &Live) -> Result<String, String> {
    let mut lines: Vec<String> = Vec::new();
    loop {
        match live.errors.recv_timeout(STDERR_TIMEOUT) {
            Ok(l) if l == END => break,
            Ok(l) => lines.push(l),
            Err(RecvTimeoutError::Timeout) => return Err("no end to stderr in time".to_owned()),
            Err(RecvTimeoutError::Disconnected) => {
                return Err("stderr closed mid-request".to_owned());
            }
        }
    }
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    Ok(lines.iter().map(|l| format!("{l}\n")).collect())
}

/// One request: the file to run, and what it printed until the end marker,
/// on stdout and on stderr.
fn request(live: &mut Live, script: &Path) -> Result<(String, String), String> {
    writeln!(live.stdin, "RUN {}", script.to_string_lossy())
        .and_then(|()| live.stdin.flush())
        .map_err(|e| format!("could not send: {e}"))?;
    let mut text = String::new();
    loop {
        match live.lines.recv_timeout(REQUEST_TIMEOUT) {
            // the marker ends the reply where it ends a line: the kernel may
            // have left the line unfinished before it (its progress meter)
            Ok(l) if l.ends_with(END) => {
                let before = l.trim_end_matches(END);
                if !before.is_empty() {
                    text.push_str(before);
                    text.push('\n');
                }
                return Ok((text, errors(live)?));
            }
            Ok(l) => {
                text.push_str(&l);
                text.push('\n');
            }
            Err(RecvTimeoutError::Timeout) => return Err("no reply in time".to_owned()),
            Err(RecvTimeoutError::Disconnected) => return Err("exited mid-request".to_owned()),
        }
    }
}

/// Watch `inner` for its worker going idle past `idle`, and stop it; the
/// thread ends with the session.
fn watch(inner: Weak<Mutex<Inner>>, idle: Duration) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(IDLE_CHECK.min(idle));
            let Some(inner) = inner.upgrade() else { break };
            let Ok(mut held) = inner.lock() else { break };
            if let State::Live(live) = &held.state
                && live.last.elapsed() >= idle
            {
                // dropping it ends the process
                held.state = State::Idle(Some(format!("idle {} s", idle.as_secs())));
            }
        }
    });
}

impl Session {
    pub(crate) fn new() -> Session {
        Session::idle_after(IDLE_TIMEOUT)
    }

    fn idle_after(idle: Duration) -> Session {
        Session {
            inner: Arc::new(Mutex::new(Inner {
                state: State::Idle(None),
                starts: 0,
                watched: false,
            })),
            idle,
        }
    }

    /// [`run`](crate::run::run) in this session's worker.
    pub(crate) fn run(
        &self,
        body: &cad_document::api::part::Body,
        out_dir: &Path,
    ) -> Result<Report, RunError> {
        crate::run::run_in(body, out_dir, Some(self))
    }

    /// [`run_assembly`](crate::run::run_assembly) in this session's worker.
    pub(crate) fn run_assembly(
        &self,
        a: &cad_document::api::assembly::Assembly,
        out_dir: &Path,
    ) -> Result<Report, RunError> {
        crate::run::run_assembly_in(a, out_dir, Some(self))
    }

    /// Run `script` (already written) in the worker, starting it if none is
    /// live; the report says how the round was run: `started` (the first),
    /// `restarted: why` (after a protocol error or idling), `reused`,
    /// `per-run` (the worker is off), or `fallback: why` (this round, after a
    /// protocol error; or every round, once a worker could not be started),
    /// with the worker's process id and the session's start count.
    pub(crate) fn execute(&self, script: &Path) -> Result<Report, RunError> {
        let per_run = |how: String| {
            let mut r = crate::run::run_headless(script)?;
            r.insert("kernel.worker".to_owned(), how);
            Ok(r)
        };
        if off() {
            return per_run("per-run".to_owned());
        }
        let Ok(mut held) = self.inner.lock() else {
            return per_run("fallback: the worker's lock was poisoned".to_owned());
        };
        let mut how = "reused".to_owned();
        if let State::Idle(why) = &held.state {
            how = why
                .as_ref()
                .map_or_else(|| "started".to_owned(), |w| format!("restarted: {w}"));
            let driver = script.with_extension("worker.py");
            held.state = std::fs::write(&driver, DRIVER)
                .map_err(|e| format!("could not write the driver: {e}"))
                .and_then(|()| start(&driver))
                .map_or_else(State::Retired, State::Live);
            if matches!(held.state, State::Live(_)) {
                held.starts = held.starts.saturating_add(1);
                if !held.watched {
                    held.watched = true;
                    watch(Arc::downgrade(&self.inner), self.idle);
                }
            }
        }
        let starts = held.starts;
        let (reply, pid) = match &mut held.state {
            State::Live(live) => {
                let _ = std::fs::remove_file(facts_of(script));
                let reply = request(live, script);
                live.last = Instant::now();
                (reply, live.child.id())
            }
            State::Retired(why) => {
                let why = why.clone();
                drop(held);
                return per_run(format!("fallback: {why}"));
            }
            State::Idle(_) => (Err("not started".to_owned()), 0),
        };
        match reply {
            Ok((text, stderr)) => {
                let mut r = done(&take_facts(script), text + &stderr)?;
                r.insert("kernel.worker".to_owned(), how);
                r.insert("kernel.worker_pid".to_owned(), pid.to_string());
                r.insert("kernel.worker_starts".to_owned(), starts.to_string());
                r.insert(STDERR.to_owned(), stderr);
                Ok(r)
            }
            Err(why) => {
                // the worker is ended (dropping it); the next round starts another
                held.state = State::Idle(Some(why.clone()));
                drop(held);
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

    /// A script whose `R` writes a fact to its facts file, as the emitted
    /// scripts' does.
    fn script(name: &str, text: &str) -> std::path::PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/worker-tests");
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join(name);
        let prelude = format!(
            "_facts = open({:?}, 'w')\ndef R(k, v): _facts.write(f'RESULT {{k}}={{v}}\\n'); _facts.flush()\n",
            facts_of(&path).to_string_lossy()
        );
        std::fs::write(&path, prelude + text).expect("write");
        path
    }

    /// A request is the lines printed up to the end marker, and the next
    /// request starts from there.
    #[test]
    fn a_reply_ends_at_the_marker_and_the_next_request_starts_after_it() {
        let mut w = stand_in(
            "while read verb path; do echo \"RESULT seen=$path\"; echo @@END@@; echo @@END@@ >&2; done",
        );
        let first = request(&mut w, Path::new("/a.py")).expect("first");
        let second = request(&mut w, Path::new("/b.py")).expect("second");
        assert_eq!(first.0, "RESULT seen=/a.py\n");
        assert_eq!(second.0, "RESULT seen=/b.py\n");
    }

    /// The kernel's progress meter leaves its line unfinished on stdout, and
    /// the end marker printed after it lands on that line (cad-core-026 step
    /// 0: once the facts left stdout, nothing else ended the meter's line
    /// first): the reply ends there all the same, not after a timeout.
    #[test]
    fn a_reply_ends_at_a_marker_on_the_kernels_unfinished_line() {
        let mut w = stand_in(
            "while read verb path; do printf '\\t(76 %%'; echo @@END@@; echo @@END@@ >&2; done",
        );
        let first = request(&mut w, Path::new("/a.py")).expect("first");
        let second = request(&mut w, Path::new("/b.py")).expect("second");
        assert_eq!(first.0, "\t(76 %\n");
        assert_eq!(second.0, "\t(76 %\n");
    }

    /// What a request wrote to stderr is its own, up to the end marker there:
    /// the next request's starts after it (cad-asm-000 ruling 6).
    #[test]
    fn a_requests_stderr_is_read_up_to_its_own_end_marker() {
        let mut w = stand_in(
            "while read verb path; do echo \"warning for $path\" >&2; echo @@END@@; printf 'unfinished' >&2; echo >&2; echo @@END@@ >&2; done",
        );
        let first = request(&mut w, Path::new("/a.py")).expect("first");
        let second = request(&mut w, Path::new("/b.py")).expect("second");
        assert_eq!(first.1, "warning for /a.py\nunfinished\n");
        assert_eq!(second.1, "warning for /b.py\nunfinished\n");
        // a stderr with no end marker is a protocol error, named
        let mut mute = stand_in("read line; echo @@END@@; sleep 30");
        let why = request(&mut mute, Path::new("/a.py")).expect_err("no end to stderr");
        assert_eq!(why, "no end to stderr in time");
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
        let py = script("done.py", "R('done', True)\nR('x', 1)\n");
        let session = Session::new();
        if let Ok(mut held) = session.inner.lock() {
            held.state = State::Live(stand_in("read line; exit 0"));
            held.starts = 1;
        }
        let first = session.execute(&py).expect("per-run answers");
        assert_eq!(
            first.get("kernel.worker").map(String::as_str),
            Some("fallback: exited mid-request")
        );
        assert_eq!(first.get("x").map(String::as_str), Some("1"));
        // the next round starts a new worker, and says why
        let second = session.execute(&py).expect("a new worker");
        assert_eq!(
            second.get("kernel.worker").map(String::as_str),
            Some("restarted: exited mid-request")
        );
        assert_eq!(
            second.get("kernel.worker_starts").map(String::as_str),
            Some("2")
        );
    }

    /// A worker idle past its timeout is stopped, and the next round starts
    /// another, saying so; the process ids differ.
    #[test]
    fn an_idle_worker_is_stopped_and_the_next_round_restarts_it() {
        let py = script("idle.py", "R('done', True)\n");
        let session = Session::idle_after(Duration::from_millis(200));
        let first = session.execute(&py).expect("first round");
        assert_eq!(
            first.get("kernel.worker").map(String::as_str),
            Some("started")
        );
        std::thread::sleep(Duration::from_millis(900));
        let second = session.execute(&py).expect("after idling");
        assert_eq!(
            second.get("kernel.worker").map(String::as_str),
            Some("restarted: idle 0 s")
        );
        assert_ne!(
            first.get("kernel.worker_pid"),
            second.get("kernel.worker_pid")
        );
        assert_eq!(
            second.get("kernel.worker_starts").map(String::as_str),
            Some("2")
        );
    }

    /// The real worker: the first round starts it, the next reuses it, a
    /// script that raises is a failed round and not a dead worker, and the
    /// documents of one round are not there in the next.
    #[test]
    fn the_real_worker_is_started_once_and_reused() {
        let session = Session::new();
        let round = "import FreeCAD as App\nn = len(App.listDocuments())\ndoc = App.newDocument('rt')\nR('docs_before', n)\nR('done', True)\n";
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
        assert_eq!(
            first.get("kernel.worker_pid"),
            second.get("kernel.worker_pid")
        );
        assert_eq!(
            second.get("kernel.worker_starts").map(String::as_str),
            Some("1")
        );
        assert_eq!(second.get("docs_before").map(String::as_str), Some("0"));
        let bad = script("bad.py", "raise ValueError('a script that fails')\n");
        assert!(
            matches!(session.execute(&bad), Err(RunError::Incomplete(t)) if t.contains("a script that fails"))
        );
        // what the process wrote to stderr goes with the round's report, and
        // with a failing round's Incomplete (cad-asm-000 ruling 6): written at
        // the file descriptor, as the kernel's own messages are
        let noisy = script(
            "noisy.py",
            "import os\nos.write(2, b'the kernel says: noted\\n')\nR('done', True)\n",
        );
        let r = session.execute(&noisy).expect("a noisy round");
        assert!(
            r.get(STDERR)
                .is_some_and(|e| e.contains("the kernel says: noted")),
            "{r:?}"
        );
        let failing = script(
            "failing.py",
            "import os\nos.write(2, b'the kernel says: no solid\\n')\nraise SystemExit(3)\n",
        );
        match session.execute(&failing) {
            Err(RunError::Incomplete(t)) => assert!(t.contains("the kernel says: no solid"), "{t}"),
            other => panic!("a failing round is Incomplete: {other:?}"),
        }
        let quiet = session.execute(&py).expect("the next round");
        assert!(
            quiet
                .get(STDERR)
                .is_some_and(|e| !e.contains("the kernel says")),
            "a round's stderr is its own: {quiet:?}"
        );
        let third = session.execute(&py).expect("the worker lives on");
        assert_eq!(
            third.get("kernel.worker").map(String::as_str),
            Some("reused")
        );
    }
}
