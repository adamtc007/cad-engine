//! The worker: the engine's end of the socket to the cad-transport add-in
//! in a live Fusion (T5.3 step 3), the same shape as cad-freecad's worker
//! (Law 3: it sends a script and reads the reply; it decides nothing about
//! either). It finds the add-in by the port the add-in wrote to its port
//! file; no file, or nothing listening, is `NotReachable`, never worked
//! round. A request has its timeout, and the socket waits that and a grace
//! for the reply; past it the connection is ended (what the add-in will
//! say is not known) and the request is `TimedOut`. A socket that drops
//! mid-request (Fusion quit or crashed, the add-in restarted) is opened
//! afresh from the port file, which a restarted add-in rewrites, and the
//! request sent once more (Appendix A's lesson: restarted once, reported);
//! a second drop is `Dropped`.

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::reply::{Reply, decode};

/// How long past a request's own timeout the socket waits for its reply:
/// the add-in's timeout is its own clock, and its reply has to travel.
#[cfg(not(test))]
const GRACE: Duration = Duration::from_secs(30);
#[cfg(test)]
const GRACE: Duration = Duration::from_millis(300);
/// How long a connection may take to open.
const CONNECT: Duration = Duration::from_secs(5);

/// Why a request got no reply.
#[derive(Debug)]
pub enum FusionError {
    /// No add-in to send to: no port file, or nothing listening on its port.
    NotReachable(String),
    /// No reply within the request's timeout and the grace.
    TimedOut(Duration),
    /// The socket dropped, and dropped again when the request was sent once more.
    Dropped(String),
    /// A reply that is not one, or not to the request sent.
    Protocol(String),
}

impl std::fmt::Display for FusionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FusionError::NotReachable(why) => write!(f, "Fusion is not reachable: {why}"),
            FusionError::TimedOut(t) => write!(f, "no reply from Fusion in {} s", t.as_secs_f64()),
            FusionError::Dropped(why) => write!(f, "the socket to Fusion dropped twice: {why}"),
            FusionError::Protocol(why) => write!(f, "not a reply from cad-transport: {why}"),
        }
    }
}

impl std::error::Error for FusionError {}

/// The port file the add-in writes: `CAD_FUSION_PORT_FILE`, else the
/// repository's `substrate/fusion/port`.
pub fn port_file() -> PathBuf {
    std::env::var_os("CAD_FUSION_PORT_FILE").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../substrate/fusion/port"),
        PathBuf::from,
    )
}

struct Open {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

/// The engine's end of the socket to the add-in.
pub struct Worker {
    port_file: PathBuf,
    open: Option<Open>,
    next: u64,
    resent: u32,
}

/// How one send went: a reply, or the socket dropped (worth sending again),
/// or an error that is not.
enum Sent {
    Reply(Reply),
    Dropped(String),
}

impl Worker {
    /// A worker that finds the add-in by `port_file`; it connects on its
    /// first request.
    pub fn new(port_file: impl Into<PathBuf>) -> Worker {
        Worker {
            port_file: port_file.into(),
            open: None,
            next: 1,
            resent: 0,
        }
    }

    /// How many requests have been sent a second time because the socket
    /// dropped.
    pub fn resent(&self) -> u32 {
        self.resent
    }

    fn connect(&mut self) -> Result<&mut Open, FusionError> {
        if self.open.is_none() {
            let text = std::fs::read_to_string(&self.port_file).map_err(|e| {
                FusionError::NotReachable(format!(
                    "no port file {} ({e}): is the cad-transport add-in running?",
                    self.port_file.display()
                ))
            })?;
            let port: u16 = text.trim().parse().map_err(|_| {
                FusionError::NotReachable(format!(
                    "{} does not hold a port: {text:?}",
                    self.port_file.display()
                ))
            })?;
            let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
            let writer = TcpStream::connect_timeout(&at, CONNECT)
                .map_err(|e| FusionError::NotReachable(format!("nothing answers on {at}: {e}")))?;
            let reader = BufReader::new(
                writer
                    .try_clone()
                    .map_err(|e| FusionError::NotReachable(format!("{at}: {e}")))?,
            );
            self.open = Some(Open { reader, writer });
        }
        self.open
            .as_mut()
            .ok_or_else(|| FusionError::NotReachable("no connection".to_owned()))
    }

    fn send_once(&mut self, id: u64, line: &str, wait: Duration) -> Result<Sent, FusionError> {
        let open = self.connect()?;
        if let Err(e) = open.writer.write_all(line.as_bytes()) {
            self.open = None;
            return Ok(Sent::Dropped(format!("sending: {e}")));
        }
        open.reader
            .get_ref()
            .set_read_timeout(Some(wait))
            .map_err(|e| FusionError::Protocol(e.to_string()))?;
        let mut reply = String::new();
        match open.reader.read_line(&mut reply) {
            Ok(0) => {
                self.open = None;
                Ok(Sent::Dropped("the add-in closed the connection".to_owned()))
            }
            Ok(_) => {
                let r = decode(&reply).map_err(FusionError::Protocol)?;
                if r.id() != Some(id) {
                    self.open = None;
                    return Err(FusionError::Protocol(format!(
                        "a reply to request {:?}, not to {id}",
                        r.id()
                    )));
                }
                Ok(Sent::Reply(r))
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                // what the add-in will say of it is not known: the
                // connection is ended, and the next request opens another
                self.open = None;
                Err(FusionError::TimedOut(wait))
            }
            Err(e) => {
                self.open = None;
                Ok(Sent::Dropped(format!("reading: {e}")))
            }
        }
    }

    /// Send `script` to run within `timeout`, and read its reply; sent once
    /// more, on a fresh connection, if the socket drops.
    pub fn send(&mut self, script: &str, timeout: Duration) -> Result<Reply, FusionError> {
        let id = self.next;
        self.next = self.next.saturating_add(1);
        let line = format!(
            "{}\n",
            serde_json::json!({"id": id, "script": script, "timeout": timeout.as_secs_f64()})
        );
        let wait = timeout.saturating_add(GRACE);
        let started = std::time::Instant::now();
        let sent = self.send_once(id, &line, wait);
        if std::env::var_os("CAD_FUSION_TRACE").is_some() {
            let how = match &sent {
                Ok(Sent::Reply(r)) => {
                    format!("add-in {:.1} s, ok {}", r.seconds(), r.error().is_none())
                }
                Ok(Sent::Dropped(w)) => format!("dropped: {w}"),
                Err(e) => format!("{e}"),
            };
            if let Ok(Sent::Reply(r)) = &sent {
                for l in r
                    .stdout()
                    .lines()
                    .filter(|l| l.starts_with("RESULT seconds."))
                {
                    eprintln!("FUSION request {id}: {l}");
                }
            }
            eprintln!(
                "FUSION request {id}: {} bytes, {:.1} s, {how}",
                line.len(),
                started.elapsed().as_secs_f64()
            );
        }
        match sent? {
            Sent::Reply(r) => Ok(r),
            Sent::Dropped(_) => {
                self.resent = self.resent.saturating_add(1);
                match self.send_once(id, &line, wait)? {
                    Sent::Reply(r) => Ok(r),
                    Sent::Dropped(why) => Err(FusionError::Dropped(why)),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    /// A listener on a port of the system's choosing, its port written to a
    /// port file of the test's own; each connection handled by `serve` with
    /// its index, the request it read and the stream to answer on.
    fn add_in(
        serve: impl Fn(usize, String, &mut TcpStream) + Send + 'static,
    ) -> (PathBuf, thread::JoinHandle<()>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let file = std::env::temp_dir().join(format!(
            "cad-fusion-port-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&file, format!("{}\n", l.local_addr().unwrap().port())).unwrap();
        let h = thread::spawn(move || {
            for (k, s) in l.incoming().enumerate().take(4) {
                let mut s = s.unwrap();
                let mut line = String::new();
                if BufReader::new(s.try_clone().unwrap())
                    .read_line(&mut line)
                    .unwrap()
                    == 0
                {
                    return;
                }
                serve(k, line, &mut s);
            }
        });
        (file, h)
    }

    fn answer(request: &str, stdout: &str) -> String {
        let v: serde_json::Value = serde_json::from_str(request).unwrap();
        format!(
            "{}\n",
            serde_json::json!({"id": v["id"], "ok": true, "stdout": stdout, "stderr": "", "error": null, "fusion": "test", "seconds": 0.0})
        )
    }

    #[test]
    fn a_request_is_sent_and_its_reply_read() {
        let (file, _h) = add_in(|_, req, s| {
            let v: serde_json::Value = serde_json::from_str(&req).unwrap();
            assert_eq!(v["script"], "print(1)");
            assert_eq!(v["timeout"], 5.0);
            s.write_all(answer(&req, "RESULT done=True\n").as_bytes())
                .unwrap();
        });
        let mut w = Worker::new(&file);
        let r = w.send("print(1)", Duration::from_secs(5)).unwrap();
        assert_eq!(r.results()["done"], "True");
        assert_eq!(w.resent(), 0);
    }

    /// Appendix A's lesson: a socket that drops mid-request is opened
    /// afresh and the request sent once more, and that is counted.
    #[test]
    fn a_socket_that_drops_once_is_reopened_and_the_request_sent_again() {
        let (file, _h) = add_in(|k, req, s| {
            if k == 0 {
                // the first connection dies without a reply
                return;
            }
            s.write_all(answer(&req, "RESULT again=1\n").as_bytes())
                .unwrap();
        });
        let mut w = Worker::new(&file);
        let r = w.send("x", Duration::from_secs(5)).unwrap();
        assert_eq!(r.results()["again"], "1");
        assert_eq!(w.resent(), 1);
    }

    #[test]
    fn a_socket_that_drops_twice_is_dropped() {
        let (file, _h) = add_in(|_, _, _| {});
        let mut w = Worker::new(&file);
        let e = w.send("x", Duration::from_secs(5)).unwrap_err();
        assert!(matches!(e, FusionError::Dropped(_)), "{e}");
    }

    #[test]
    fn no_reply_within_the_timeout_and_grace_is_timed_out() {
        let (file, _h) = add_in(|_, _, _| thread::sleep(Duration::from_secs(3)));
        let mut w = Worker::new(&file);
        let e = w.send("x", Duration::from_millis(100)).unwrap_err();
        assert!(matches!(e, FusionError::TimedOut(_)), "{e}");
    }

    #[test]
    fn no_port_file_or_nothing_listening_is_not_reachable() {
        let mut w = Worker::new("/nonexistent/cad-fusion/port");
        let e = w.send("x", Duration::from_secs(1)).unwrap_err();
        assert!(matches!(e, FusionError::NotReachable(_)), "{e}");
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        drop(l);
        let file = std::env::temp_dir().join(format!("cad-fusion-dead-{}", std::process::id()));
        std::fs::write(&file, port.to_string()).unwrap();
        let e = Worker::new(&file)
            .send("x", Duration::from_secs(1))
            .unwrap_err();
        assert!(matches!(e, FusionError::NotReachable(_)), "{e}");
    }

    #[test]
    fn a_reply_to_another_request_is_refused() {
        let (file, _h) = add_in(|_, _, s| {
            s.write_all(answer(r#"{"id": 99}"#, "").as_bytes()).unwrap();
        });
        let e = Worker::new(&file)
            .send("x", Duration::from_secs(5))
            .unwrap_err();
        assert!(matches!(e, FusionError::Protocol(_)), "{e}");
    }
}
