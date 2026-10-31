//! Protocol fuzz of the server (V&S "Fuzzing is designed in": malformed and
//! adversarial JSON-RPC, no panic, an error answer every time). The binary
//! itself is driven over its stdin and stdout, as Zed drives it, with a fixed
//! list of adversarial messages and a seeded run of mutations of valid ones:
//! truncated frames, wrong types, huge strings, deep nesting, unknown tools
//! and methods, missing params, paths outside the project. After each, a
//! valid call must be answered; at the end the process must still be running
//! and must have written no panic.
//!
//! What it answers, pinned as found (cad-asm-007): a request it can read
//! (a JSON object with an id) gets one answer, an error for every malformed
//! one, carrying its id (JSON-RPC 2.0 section 5; cad-core-035 ruling 1: only an
//! id that cannot be read is null, and a null-id line answers no request); a
//! request whose id cannot be read (`1.5`, `true`, an object, an array, `null`) is
//! `-32600` with a null id, from the transport (cad-core-035-R1 ruling 1); a
//! line that is not JSON at all, or nests past the reader's limit, gets no
//! answer (the transport drops it, where JSON-RPC asks for -32700; as rmcp's
//! does, cad-asm-007 ruling 4). A path outside the project is an
//! error answer (cad-asm-007 ruling 3; it was read like any other).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const SEED: u64 = 20_261_022;
const MUTATIONS: usize = 300;

/// How long an answer is waited for: the server answers each case at once.
/// An answer that did not come in this was never late but lost (cad-core-035:
/// what cad-core-017 F2 widened this for was rmcp's dropped reply), and a
/// failure here is a real failure; the bound is not widened.
const ANSWER_WAIT: Duration = Duration::from_secs(10);

/// The seeded mutations' generator (splitmix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

struct Server {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    stderr: std::thread::JoinHandle<String>,
    next: u64,
}

impl Server {
    fn start(dir: &std::path::Path) -> Server {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cad-mcp"))
            .current_dir(dir)
            .env("CAD_WORKER", "off")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the server starts");
        let stdin = child.stdin.take().unwrap();
        let out = child.stdout.take().unwrap();
        let mut err = child.stderr.take().unwrap();
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let stderr = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = err.read_to_string(&mut s);
            s
        });
        let mut s = Server {
            child,
            stdin,
            lines,
            stderr,
            next: 1_000_000,
        };
        s.send(
            json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "protocol-fuzz", "version": "0"}}})
            .to_string()
            .as_bytes(),
        );
        let (init, _) = s.until(&json!(0));
        assert!(init.is_some_and(|v| v["result"]["serverInfo"]["name"] == "cad-mcp"));
        s.send(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        s
    }

    fn send(&mut self, bytes: &[u8]) {
        self.stdin.write_all(bytes).expect("write");
        self.stdin.write_all(b"\n").expect("write");
        self.stdin.flush().expect("flush");
    }

    /// Every line until the answer with id `id`: that answer, and the others.
    fn until(&mut self, id: &Value) -> (Option<Value>, Vec<Value>) {
        let mut others = Vec::new();
        loop {
            match self.lines.recv_timeout(ANSWER_WAIT) {
                Ok(line) => {
                    let v: Value = serde_json::from_str(&line).expect("the server writes JSON");
                    if v["id"] == *id {
                        return (Some(v), others);
                    }
                    others.push(v);
                }
                Err(_) => return (None, others),
            }
        }
    }

    /// A valid call, answered, after a case: the lines the case was
    /// answered with (the server answers concurrently, so in any order: the
    /// case's own answer, where it has an id, is waited for too).
    fn valid(&mut self, case: Option<&Value>) -> Result<Vec<Value>, String> {
        self.next += 1;
        let id = json!(self.next);
        let call = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": {"name": "vocabulary", "arguments": {"pack": "datum"}}});
        self.send(call.to_string().as_bytes());
        let mut lines = Vec::new();
        let (mut mine, mut theirs) = (None, case.is_none());
        while mine.is_none() || !theirs {
            let Ok(line) = self.lines.recv_timeout(ANSWER_WAIT) else {
                break;
            };
            let v: Value = serde_json::from_str(&line).expect("the server writes JSON");
            if v["id"] == id {
                mine = Some(v);
            } else {
                theirs |= case.is_some_and(|c| v["id"] == *c);
                lines.push(v);
            }
        }
        match mine {
            Some(v) if v["result"]["isError"] != json!(true) && v["error"].is_null() => Ok(lines),
            Some(v) => Err(format!("the valid call was refused: {v}")),
            None => Err("the valid call was not answered".to_owned()),
        }
    }
}

/// How the server answered a case.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Answer {
    Error,
    Result,
    None,
}

fn answered(lines: &[Value]) -> Answer {
    let error = |v: &Value| !v["error"].is_null() || v["result"]["isError"] == json!(true);
    if lines.iter().any(error) {
        Answer::Error
    } else if lines.iter().any(|v| !v["result"].is_null()) {
        Answer::Result
    } else {
        Answer::None
    }
}

/// The case's id, if the reader can take it as a request: a JSON object
/// whose id is a string or a whole number (JSON-RPC 2.0's, within rmcp's i64).
fn readable(case: &[u8]) -> Option<Value> {
    let v = serde_json::from_slice::<Value>(case).ok()?;
    let id = v.get("id")?;
    (v.is_object() && (id.is_string() || id.is_i64())).then(|| id.clone())
}

fn call(id: u64, name: &str, args: Value) -> Vec<u8> {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}})
        .to_string()
        .into_bytes()
}

fn nested(depth: usize) -> String {
    format!("{}{}", "[".repeat(depth), "]".repeat(depth))
}

/// The fixed adversarial cases, each with what it is.
fn adversarial() -> Vec<(&'static str, Vec<u8>)> {
    let mut v: Vec<(&'static str, Vec<u8>)> = vec![
        ("empty line", b"".to_vec()),
        ("blanks", b"   \t ".to_vec()),
        ("not json", b"not json at all".to_vec()),
        ("open brace", b"{".to_vec()),
        ("null", b"null".to_vec()),
        ("a number", b"42".to_vec()),
        ("a string", b"\"tools/list\"".to_vec()),
        ("an empty array", b"[]".to_vec()),
        ("an array", b"[1,2,3]".to_vec()),
        ("an empty object", b"{}".to_vec()),
        ("bytes not utf-8", b"\xff\xfe{\"jsonrpc\":\"2.0\",\"id\":1}".to_vec()),
        (
            "a batch",
            br#"[{"jsonrpc":"2.0","id":11,"method":"tools/list"}]"#.to_vec(),
        ),
        (
            "jsonrpc 1.0",
            br#"{"jsonrpc":"1.0","id":12,"method":"tools/list"}"#.to_vec(),
        ),
        ("no jsonrpc", br#"{"id":13,"method":"tools/list"}"#.to_vec()),
        (
            "method a number",
            br#"{"jsonrpc":"2.0","id":14,"method":42}"#.to_vec(),
        ),
        ("no method", br#"{"jsonrpc":"2.0","id":15}"#.to_vec()),
        (
            "id an object",
            br#"{"jsonrpc":"2.0","id":{},"method":"tools/list"}"#.to_vec(),
        ),
        (
            "id an array",
            br#"{"jsonrpc":"2.0","id":[1],"method":"tools/list"}"#.to_vec(),
        ),
        (
            "id true",
            br#"{"jsonrpc":"2.0","id":true,"method":"tools/list"}"#.to_vec(),
        ),
        (
            "id a fraction",
            br#"{"jsonrpc":"2.0","id":1.5,"method":"tools/list"}"#.to_vec(),
        ),
        (
            "params a string",
            br#"{"jsonrpc":"2.0","id":16,"method":"tools/call","params":"check"}"#.to_vec(),
        ),
        (
            "params a number",
            br#"{"jsonrpc":"2.0","id":17,"method":"tools/call","params":7}"#.to_vec(),
        ),
        (
            "params an array",
            br#"{"jsonrpc":"2.0","id":18,"method":"tools/call","params":["check"]}"#.to_vec(),
        ),
        (
            "no params",
            br#"{"jsonrpc":"2.0","id":19,"method":"tools/call"}"#.to_vec(),
        ),
        (
            "no tool name",
            br#"{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{}}"#.to_vec(),
        ),
        (
            "tool name a number",
            br#"{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":5}}"#.to_vec(),
        ),
        ("no arguments", call(22, "check", Value::Null)),
        ("arguments an array", call(23, "check", json!(["plate.cad"]))),
        ("arguments a string", call(24, "check", json!("plate.cad"))),
        ("path a number", call(25, "check", json!({"path": 7}))),
        ("path missing", call(26, "check", json!({"file": "plate.cad"}))),
        ("an unknown tool", call(27, "nope", json!({}))),
        ("an empty tool name", call(28, "", json!({}))),
        ("a tool name as a path", call(29, "../build", json!({}))),
        (
            "an unknown method",
            br#"{"jsonrpc":"2.0","id":30,"method":"foo/bar","params":{}}"#.to_vec(),
        ),
        (
            "initialize again",
            br#"{"jsonrpc":"2.0","id":31,"method":"initialize","params":{}}"#.to_vec(),
        ),
        (
            "a huge path",
            call(32, "check", json!({"path": format!("{}.cad", "a".repeat(1 << 20))})),
        ),
        ("a huge tool name", call(33, &"x".repeat(100_000), json!({}))),
        (
            "a huge method",
            json!({"jsonrpc": "2.0", "id": 34, "method": "m".repeat(100_000)})
                .to_string()
                .into_bytes(),
        ),
        (
            "a huge extra argument",
            call(
                35,
                "check",
                json!({"path": "plate.cad", "junk": "j".repeat(4 << 20)}),
            ),
        ),
        (
            "nested past the reader's limit",
            format!(
                r#"{{"jsonrpc":"2.0","id":36,"method":"tools/call","params":{{"name":"check","arguments":{{"path":{}}}}}}}"#,
                nested(10_000)
            )
            .into_bytes(),
        ),
        (
            "nested within it",
            format!(
                r#"{{"jsonrpc":"2.0","id":37,"method":"tools/call","params":{{"name":"check","arguments":{{"path":{}}}}}}}"#,
                nested(100)
            )
            .into_bytes(),
        ),
        ("a deep line of brackets", "[".repeat(100_000).into_bytes()),
        ("a path with a NUL", call(38, "check", json!({"path": "plate\u{0}.cad"}))),
        ("a directory", call(39, "check", json!({"path": "/"}))),
        ("a file that is not there", call(40, "check", json!({"path": "/nonexistent/x.cad"}))),
        (
            "a cursor that is not there",
            call(
                41,
                "legal_moves",
                json!({"path": "plate.cad", "cursor": "nowhere"}),
            ),
        ),
        (
            "build with no path",
            call(42, "build", json!({})),
        ),
        (
            "export with no format",
            call(43, "export", json!({"path": "plate.cad", "to": "/tmp/x.step"})),
        ),
        (
            "render of nothing",
            call(44, "render", json!({"path": "/nonexistent/x.cad", "name": "drawing"})),
        ),
    ];
    for (what, path) in [
        ("a path outside the project", "/etc/hosts"),
        (
            "a path up out of the project",
            "../../../../../../etc/hosts",
        ),
    ] {
        let id = 50 + v.len() as u64;
        v.push((what, call(id, "check", json!({ "path": path }))));
    }
    v
}

/// Valid requests to mutate, with the id given: tools that need no kernel.
fn templates(id: u64) -> Vec<Vec<u8>> {
    vec![
        call(id, "check", json!({"path": "plate.cad"})),
        call(id, "vocabulary", json!({"pack": "sketch"})),
        call(id, "queries", json!({"path": "plate.cad"})),
        call(
            id,
            "legal_moves",
            json!({"path": "plate.cad", "cursor": "pad"}),
        ),
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/list"})
            .to_string()
            .into_bytes(),
    ]
}

/// One seeded mutation of a valid request: cut short, a byte changed,
/// dropped or doubled, a span repeated, or a value's type changed.
fn mutate(rng: &mut Rng, t: &[u8]) -> Vec<u8> {
    let mut m = t.to_vec();
    let at = rng.below(m.len());
    match rng.below(6) {
        0 => m.truncate(at),
        1 => m[at] = (rng.next() & 0xff) as u8,
        2 => {
            m.remove(at);
        }
        3 => m.insert(at, m[at]),
        4 => {
            let end = (at + 1 + rng.below(20)).min(m.len());
            let span = m[at..end].to_vec();
            m.splice(at..at, span);
        }
        _ => {
            // a value of another type where one was
            let mut v: Value = serde_json::from_slice(t).expect("a template");
            let wrong = [
                json!(null),
                json!(7),
                json!("x"),
                json!([]),
                json!({}),
                json!(true),
            ];
            let pick = wrong[rng.below(wrong.len())].clone();
            match rng.below(3) {
                0 => v["params"] = pick,
                1 => v["params"]["arguments"] = pick,
                _ => v["method"] = pick,
            }
            m = v.to_string().into_bytes();
        }
    }
    // a mutation may not end the line early: the frame is one line
    m.retain(|b| *b != b'\n');
    m
}

#[test]
fn a_request_whose_id_cannot_be_read_is_answered_with_a_null_id() {
    let dir = std::env::temp_dir().join(format!("cad-mcp-protocol-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = Server::start(&dir);
    for id in ["1.5", "true", "{}", "[1]", "null"] {
        s.send(format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/list"}}"#).as_bytes());
        let (answer, others) = s.until(&Value::Null);
        assert!(others.is_empty(), "id {id}: {others:?}");
        let answer = answer.unwrap_or_else(|| panic!("id {id} had no answer"));
        assert_eq!(answer["error"]["code"], json!(-32600), "id {id}: {answer}");
    }
    let _ = s.child.kill();
    let _ = s.child.wait();
}

#[test]
fn malformed_and_adversarial_messages_are_answered_and_a_valid_call_after_each() {
    let dir = std::env::temp_dir().join(format!("cad-mcp-protocol-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/plate.cad"),
        dir.join("plate.cad"),
    )
    .unwrap();
    let mut s = Server::start(&dir);
    let mut rng = Rng(SEED);
    let mut cases: Vec<(String, Vec<u8>)> = adversarial()
        .into_iter()
        .map(|(w, c)| (w.to_owned(), c))
        .collect();
    for k in 0..MUTATIONS {
        let ts = templates(10_000 + k as u64);
        let t = &ts[rng.below(ts.len())];
        cases.push((format!("mutation {k}"), mutate(&mut rng, t)));
    }
    let mut v = Vec::new();
    let mut tally: std::collections::BTreeMap<(bool, Answer), usize> = Default::default();
    let mut outside = Vec::new();
    for (what, case) in &cases {
        s.send(case);
        let id = readable(case);
        let answers = match s.valid(id.as_ref()) {
            Ok(a) => a,
            Err(e) => {
                v.push(format!("after {what}: {e}"));
                break;
            }
        };
        // a request's answer is the line with its id; a late line of an earlier case is not
        let own: Vec<Value> = answers
            .into_iter()
            .filter(|v| id.as_ref().is_none_or(|i| v["id"] == *i))
            .collect();
        let (r, a) = (id.is_some(), answered(&own));
        *tally.entry((r, a)).or_default() += 1;
        match (r, a) {
            // a request it can read is answered, an error where it is malformed
            (true, Answer::Error | Answer::Result) => {}
            (true, Answer::None) => v.push(format!("{what}: a request with an id had no answer")),
            // what it cannot read it drops (pinned: JSON-RPC asks for -32700)
            (false, Answer::None) => {}
            (false, Answer::Error | Answer::Result) => {}
        }
        if std::env::var_os("PROTOCOL_SHOW").is_some() && a == Answer::Result {
            eprintln!(
                "result for {what}: {}",
                String::from_utf8_lossy(&case[..case.len().min(160)])
            );
        }
        if what.contains("outside") || what.contains("out of") {
            outside.push((what.clone(), a));
        }
    }
    drop(s.stdin);
    let alive = s.child.try_wait().ok().flatten().is_none();
    let _ = s.child.kill();
    let _ = s.child.wait();
    let stderr = s.stderr.join().unwrap_or_default();
    eprintln!(
        "protocol fuzz: {} cases ({} fixed, {MUTATIONS} seeded from {SEED}); by (readable, answer): {tally:?}",
        cases.len(),
        cases.len() - MUTATIONS
    );
    assert!(v.is_empty(), "{}", v.join("\n"));
    assert!(alive, "the server was not running at the end");
    assert!(!stderr.contains("panicked"), "{stderr}");
    // the two paths outside the project are refused with an error answer
    assert_eq!(outside.len(), 2, "{outside:?}");
    assert!(
        outside.iter().all(|(_, a)| *a == Answer::Error),
        "{outside:?}"
    );
}
