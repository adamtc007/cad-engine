//! The server driven over a byte stream by a JSON-RPC client, as Zed drives it:
//! newline-delimited messages, an `initialize` handshake, then `tools/call`.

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

use std::path::PathBuf;

use cad_mcp::api::CadServer;
use rmcp::ServiceExt;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, ReadHalf, WriteHalf};

struct Client {
    reader: BufReader<ReadHalf<DuplexStream>>,
    writer: WriteHalf<DuplexStream>,
    next: u64,
    /// What the server's answer to `initialize` told the client to do.
    instructions: String,
    /// What it told of itself: the server information's version.
    server_version: String,
}

impl Client {
    async fn start() -> Client {
        Client::start_in(std::env::current_dir().unwrap()).await
    }

    async fn start_in(cwd: PathBuf) -> Client {
        Client::serving(CadServer::with_cwd(cwd)).await
    }

    /// The binary's server: each design built into a directory of its own,
    /// the disk cache on.
    async fn start_kept() -> Client {
        Client::serving(CadServer::new()).await
    }

    async fn serving(server: CadServer) -> Client {
        let (server_end, client_end) = tokio::io::duplex(1 << 16);
        tokio::spawn(async move {
            let running = server.serve(server_end).await.expect("serve");
            let _ = running.waiting().await;
        });
        let (r, w) = tokio::io::split(client_end);
        let mut c = Client {
            reader: BufReader::new(r),
            writer: w,
            next: 1,
            instructions: String::new(),
            server_version: String::new(),
        };
        let init = c
            .request(
                "initialize",
                json!({
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": { "name": "test-client", "version": "0.0.0" }
                }),
            )
            .await;
        assert!(
            init["result"]["capabilities"]["tools"].is_object(),
            "{init}"
        );
        assert_eq!(init["result"]["serverInfo"]["name"], "cad-mcp", "{init}");
        c.instructions = init["result"]["instructions"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        c.server_version = init["result"]["serverInfo"]["version"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        c.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
            .await;
        c
    }

    async fn send(&mut self, v: &Value) {
        let mut line = v.to_string();
        line.push('\n');
        self.writer.write_all(line.as_bytes()).await.expect("write");
        self.writer.flush().await.expect("flush");
    }

    async fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
            .await;
        loop {
            let mut line = String::new();
            let n = self.reader.read_line(&mut line).await.expect("read");
            assert!(n > 0, "the server closed the stream");
            let v: Value = serde_json::from_str(&line).expect("json");
            if v["id"] == json!(id) {
                return v;
            }
        }
    }

    /// Call a tool; the answer is the JSON text of its first content block.
    async fn call(&mut self, tool: &str, args: Value) -> Value {
        let r = self
            .request("tools/call", json!({ "name": tool, "arguments": args }))
            .await;
        assert!(r["error"].is_null(), "{r}");
        assert_ne!(r["result"]["isError"], json!(true), "{r}");
        let text = r["result"]["content"][0]["text"].as_str().expect("text");
        serde_json::from_str(text).expect("the answer is JSON")
    }

    /// Call a tool whose answer is plain text; the text of its first block.
    async fn call_text(&mut self, tool: &str, args: Value) -> String {
        let r = self
            .request("tools/call", json!({ "name": tool, "arguments": args }))
            .await;
        assert!(r["error"].is_null(), "{r}");
        assert_ne!(r["result"]["isError"], json!(true), "{r}");
        r["result"]["content"][0]["text"]
            .as_str()
            .expect("text")
            .to_owned()
    }

    async fn call_error(&mut self, tool: &str, args: Value) -> Value {
        self.request("tools/call", json!({ "name": tool, "arguments": args }))
            .await
    }
}

fn plate() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/plate.cad")
        .to_string_lossy()
        .into_owned()
}

/// Line 3 has bare numbers, which the reader refuses at their line and column.
const BARE: &str = "xy sketch outline :at 0 mm\n  origin\n  40 20 rect\nend-sketch\n";

/// A file in the project (cargo's tmpdir for tests is under `target/`): the
/// server reads only inside the project (cad-asm-007 ruling 3).
fn scratch(name: &str, text: &str) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("cad-mcp-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p.to_string_lossy().into_owned()
}

#[tokio::test]
async fn it_lists_exactly_its_thirteen_tools() {
    let mut c = Client::start().await;
    let r = c.request("tools/list", json!({})).await;
    let mut names: Vec<&str> = r["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "bom",
            "build",
            "check",
            "conduct",
            "domain",
            "export",
            "inspect",
            "interfaces",
            "legal_moves",
            "outline",
            "queries",
            "render",
            "vocabulary"
        ]
    );
}

/// How an AI conducts a design from a brief (cad-core-053), as ruled; the
/// paragraph on a V&S change after the numbered turns (ruling 2 on
/// cad-core-056-R2; replaced, word for word, by cad-core-061's); the
/// paragraph on the build, replaced word for word by cad-core-063's; the
/// paragraph on domains, cad-core-078's answer 7 brought up to the rulings
/// since (cad-core-081); the paragraph on the V&S, word for word as ruled
/// (cad-core-085).
const DESIGNING: &str = r#"DESIGNING FROM A BRIEF, IN CONVERSATION WITH A DESIGNER

The product's own Vision & Scope (prose) is the bible. You never change a
figure in it. The designer rules; a ruling goes into its revision record,
and the brief follows.

This server checks a brief and draws it; it never writes the brief's file.
You edit the brief's file yourself, with your own file tools.

First reading. Given a V&S and no brief, write briefs/<product>.cad: the
product, naming its V&S (:vision-and-scope); its states; the capabilities
its intent needs, each a module that :provides one; under them its
assemblies and parts as boxes; its named connections; alternatives where a
private choice is open, and a connection :considered where an interface is.
Every statement but the product's says where it comes from: :rests-on
"<sections of the V&S>", or what it holds chosen (:chosen "<what and why>";
on choose, its :because), or both. A figure not known is `?`. Never a
figure without one of these. Then check the brief, show a sheet, and list
back what is open and what you chose.

Each turn after that:
1. Say the designer's intent back as the statements you will change.
2. Edit the brief. Check it.
3. Report what changed in the verdicts, in plain words, with the figures.
4. Show the sheet where the change is seen (render, by the sheet's name).
5. Say anything you chose that the designer did not say.

When the V&S changes, leave the brief naming the version it was written
to. Ask the check for the delta against the new version, and work
through every statement it lists with the designer: change it, or say
that it stands. Name the new version in the brief only when the list is
done.

Before a first reading or a delta, call `conduct` and read what it says
of the build. If it says a newer build is on disk, or that the server is
behind its source, say so and stop until the designer has done what it
says.

THE V&S. A product's V&S is the designer's document; never change a
figure in it. It is in three parts: the kind (what it is and must do,
then how it breaks down, interfaces first, with no figures); the
designs (each its mission, limits and sizes, what it adds and what it
leaves out, with what several designs choose alike said once between
the kind and the designs); and working material. The domain states the
need; a design chooses how to meet it: a proa needs a beam joining its
hulls, and that the beam folds is a design's choice. A domain does not
prescribe: a design may leave something out, be silent on it, or add
what it likes, and still be one of the kind. A statement rests on the
passage that holds the sentence it answers, on the kind for the need
and on the design for the choice, and may rest on both. Asked to
restructure a V&S, move whole paragraphs, add no word, make it a
version of its own, and show that nothing was lost.

DOMAINS. A domain is the template for a kind of product (a proa, a lathe,
an induction heater): its kinds of assembly and part, its modules and what
each provides, its interfaces and how they click, its states, its
measures, limits and requirements, with few figures or none. A design is
made from one and names it (:domain), and names its own sections of the
V&S on its product line (:rests-on). `conduct` lists the project's
domains. At the start, ask the designer which domain; call `domain` with
its file, and say back its designs by name and where each stands; open
one (check its brief) or start one: ask its name, call `domain` with
start, write what it gives to briefs/<name>.cad, then fill its figures
from the designer and from the design's own section of the V&S, never
from another design. Use the domain's names for things. A design may
leave out a kind, a limit or a requirement of its domain, add its own, or
depart from it: say so, it is not a fault. Do not edit the domain while
working on a design; a change the domain needs is put to the designer,
and made in a new version of it. When a later version of the domain is
beside a design, ask the check for the delta against it, and work
through it as for a V&S.

Where a V&S disagrees with itself, say where, and have it corrected
before any statement of the brief is moved.

A limit not met is a finding, not an error: report it and by how much. Do
not move a figure to make a limit met. Where the structure itself is
undecided, keep the alternatives side by side; choose one only when the
designer does, with the designer's reason. Use the designer's names for
things. Ask when a valid brief needs something only the designer knows."#;

/// A client is told in its first exchange how to design from a brief: no
/// document beside the V&S. The tools the text names are in the tool list, so
/// the instructions cannot drift from the engine.
#[tokio::test]
async fn a_client_is_told_how_to_design_from_a_brief() {
    let mut c = Client::start().await;
    let told = c.instructions.clone();
    // the build at its head (cad-core-062), then the tools, then the conduct
    assert!(told.starts_with("Build: commit "), "{told}");
    assert!(told.contains("\n\nTools over .cad source files"), "{told}");
    assert!(told.ends_with(&format!("\n\n{DESIGNING}")), "{told}");
    assert!(told.len() < 6 * 1024, "{} bytes", told.len());

    let r = c.request("tools/list", json!({})).await;
    let words: Vec<String> = DESIGNING
        .split(|ch: char| !(ch.is_ascii_alphabetic() || ch == '_'))
        .map(str::to_ascii_lowercase)
        .collect();
    let named: Vec<&str> = r["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .filter(|n| words.iter().any(|w| w == n))
        .collect();
    // the text names four tools, `check`, `render`, `conduct` and `domain`
    // (cad-core-081), and says "build" (cad-core-063's paragraph, word for
    // word) and "interfaces" (the paragraph on domains) as nouns, each also
    // a tool's name: one renamed or dropped leaves fewer
    assert_eq!(named.len(), 6, "{named:?}");
    assert!(
        named.contains(&"check")
            && named.contains(&"render")
            && named.contains(&"conduct")
            && named.contains(&"domain"),
        "{named:?}"
    );
}

/// Each named value the instructions use is one the lexicon's brief pack
/// takes (cad-core-056-R2), read from the lexicon: a brief verb asked for a
/// value it does not take answers with the values its signature takes.
#[test]
fn each_named_value_the_instructions_use_is_the_lexicons() {
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let verbs: Vec<String> = lexicon
        .vocabulary(Some("brief"))
        .into_iter()
        .map(|v| v.name)
        // the two a drawn design takes, not a brief's statements (cad-core-058)
        .filter(|n| n != "brief" && n != "realise")
        .collect();
    assert_eq!(
        verbs,
        ["define", "limit", "require", "connect", "prefer", "choose"]
    );
    // what each verb takes, as its signature in the lexicon says
    let mut taken: Vec<String> = Vec::new();
    for verb in &verbs {
        let report = cad_vocab::api::check::check(
            &format!("define boat :kind product\n{verb} boat.hull :not-a-value 1\n"),
            &lexicon,
        );
        let said = report
            .problems()
            .iter()
            .map(|p| p.kind.message())
            .find(|m| m.contains("takes no `:not-a-value`; it takes "))
            .unwrap_or_else(|| panic!("{verb}: no list of what it takes"));
        let list = said.rsplit("it takes ").next().unwrap();
        taken.extend(list.split(", ").map(|k| k.trim().to_owned()));
    }
    let used: Vec<&str> = DESIGNING
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-' || ch == ':'))
        .filter(|w| w.starts_with(':') && w.len() > 1)
        .collect();
    assert_eq!(
        used,
        [
            ":vision-and-scope",
            ":provides",
            ":considered",
            ":rests-on",
            ":chosen",
            ":because",
            ":domain",
            ":rests-on"
        ]
    );
    for v in used {
        assert!(
            taken.iter().any(|t| t == v),
            "{v} is no brief value: {taken:?}"
        );
    }
}

/// The tools never write `.cad` source (cad-core-053): `export` refuses a
/// target whose name ends in .cad, whatever its case (the Mac's file names
/// take no notice of it), and the file there is as it was. Refused before
/// anything is built.
#[tokio::test]
async fn export_refuses_a_cad_target_and_leaves_it_as_it_was() {
    let mut c = Client::start().await;
    for name in ["kept.cad", "kept-too.CAD"] {
        let to = scratch(name, BARE);
        let r = c
            .call_error(
                "export",
                json!({ "path": plate(), "format": "step", "to": to }),
            )
            .await;
        let message = r["error"]["message"].as_str().unwrap_or_default();
        assert!(message.contains("never write .cad source"), "{r}");
        assert_eq!(std::fs::read_to_string(&to).unwrap(), BARE);
    }
}

/// `export` builds the file and writes the design where it is told: the
/// plate as STEP, headless.
#[tokio::test]
async fn export_writes_the_finished_part_where_it_is_told() {
    let mut c = Client::start().await;
    let to = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("cad-mcp-export-{}.step", std::process::id()));
    let _ = std::fs::remove_file(&to);
    let r = c
        .call(
            "export",
            json!({ "path": plate(), "format": "step", "to": to.to_string_lossy() }),
        )
        .await;
    assert_eq!(r["status"], "built", "{r}");
    assert_eq!(r["export"]["format"], "step", "{r}");
    assert_eq!(r["export"]["executor"], "headless", "{r}");
    let written = std::fs::read_to_string(&to).expect("the STEP file");
    assert!(written.starts_with("ISO-10303-21;"));
    assert_eq!(r["export"]["bytes"], json!(written.len()), "{r}");
    let _ = std::fs::remove_file(&to);
}

/// `render` of a view returns the picture as a PNG, with its facts: drawn
/// headless, and by what it was rasterised.
#[tokio::test]
async fn render_returns_a_views_picture_as_a_png() {
    let mut c = Client::start().await;
    let src = scratch(
        "render.cad",
        "xy sketch outline :at 0 mm\n  origin 50 mm 50 mm rect\nend-sketch\noutline 50 mm pad :as cube\nsheet :size A4 :as drawing\ncube drawing views :from front :scale 1:1 :at 80 mm 150 mm :as front-view\n",
    );
    let r = c
        .request(
            "tools/call",
            json!({ "name": "render", "arguments": { "path": src, "name": "front-view.front" } }),
        )
        .await;
    let content = r["result"]["content"].as_array().expect("content");
    let facts: Value =
        serde_json::from_str(content[0]["text"].as_str().expect("text")).expect("json");
    assert_eq!(facts["picture"]["executor"], "headless", "{facts}");
    assert_eq!(content[1]["type"], "image", "{r}");
    assert_eq!(content[1]["mimeType"], "image/png", "{r}");
    // a PNG's signature, in base64
    assert!(
        content[1]["data"]
            .as_str()
            .is_some_and(|d| d.starts_with("iVBORw0KGgo")),
        "{r}"
    );
}

#[tokio::test]
async fn vocabulary_serves_every_word_with_signature_gloss_and_example() {
    let mut c = Client::start().await;
    let all = c.call("vocabulary", json!({})).await;
    let words = all["words"].as_array().unwrap();
    assert_eq!(words.len(), 87);
    for w in words {
        for key in ["word", "domain", "signature", "gloss", "example"] {
            assert!(w[key].as_str().is_some_and(|s| !s.is_empty()), "{w}");
        }
    }
    let pad = words.iter().find(|w| w["word"] == "pad").unwrap();
    assert_eq!(pad["domain"], "feature");
    assert_eq!(pad["binds"], "pad");
    // a side of a pad is a face; of a projection group, a view
    let front = words.iter().find(|w| w["word"] == "front-of").unwrap();
    assert_eq!(
        front["signature"],
        "( feature -- faces ) or ( group -- view )"
    );
}

#[tokio::test]
async fn vocabulary_filters_by_domain() {
    let mut c = Client::start().await;
    let features = c.call("vocabulary", json!({ "domain": "feature" })).await;
    let names: Vec<&str> = features["words"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["word"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"pad") && names.contains(&"pocket"),
        "{names:?}"
    );
    assert!(!names.contains(&"rect"), "{names:?}");
    let none = c.call("vocabulary", json!({ "domain": "nonesuch" })).await;
    assert!(none["words"].as_array().unwrap().is_empty());
}

/// `vocabulary` serves one pack of the lexicon (AGENTS rule 16): the
/// assembly pack's nine words, each under its pack.
#[tokio::test]
async fn vocabulary_serves_one_pack() {
    let mut c = Client::start().await;
    let r = c.call("vocabulary", json!({ "domain": "assembly" })).await;
    let words = r["words"].as_array().unwrap();
    let names: Vec<&str> = words.iter().map(|w| w["word"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "tbd",
            "part",
            "instance",
            "place",
            "variant",
            "frame-at",
            "interface",
            "mate",
            "pressed",
            "ground",
            "bom",
            "assembly"
        ]
    );
    assert!(words.iter().all(|w| w["domain"] == "assembly"), "{r}");
}

/// With a file, `vocabulary` serves that file's own definitions too, under
/// the file's name as their pack (T4.3 step 3; rule 11).
#[tokio::test]
async fn vocabulary_serves_a_files_definitions_under_its_name() {
    let path = scratch(
        "bracket.cad",
        ": slab ( sketch -- solid )\n  gloss \"the profile padded 10 thick\" example \"outline slab :as left\"\n  10 mm pad :as top ;\n",
    );
    let mut c = Client::start().await;
    let r = c
        .call("vocabulary", json!({ "path": path, "domain": "bracket" }))
        .await;
    let words = r["words"].as_array().unwrap();
    assert_eq!(words.len(), 1, "{r}");
    assert_eq!(words[0]["word"], "slab");
    assert_eq!(words[0]["signature"], "( sketch -- solid )");
    assert_eq!(words[0]["gloss"], "the profile padded 10 thick");
    assert_eq!(words[0]["example"], "outline slab :as left");
    let all = c.call("vocabulary", json!({ "path": path })).await;
    assert_eq!(all["words"].as_array().unwrap().len(), 88, "{all}");
}

/// T5.4a box (v): a check speaks the kernel it is asked for. The plate under
/// `unseamed` predicts the seamless counts; `occt`, the seam's; not asked, as
/// it always answered; a profile that is not one, refused.
#[tokio::test]
async fn a_check_predicts_on_the_profile_it_is_asked_for() {
    let mut c = Client::start().await;
    let hole = |r: &Value| {
        let p = r["predicted"].as_array().unwrap();
        let h = p.iter().find(|f| f["feature"] == "hole").unwrap();
        let e = &h["facts"]["euler"];
        (e["edges"].as_u64().unwrap(), e["loops"].as_u64().unwrap())
    };
    let r = c
        .call("check", json!({ "path": plate(), "profile": "unseamed" }))
        .await;
    assert_eq!(hole(&r), (14, 10));
    assert!(r["profile"].as_str().unwrap().contains("no seam"));
    let r = c
        .call("check", json!({ "path": plate(), "profile": "occt" }))
        .await;
    assert_eq!(hole(&r), (15, 9));
    let r = c.call("check", json!({ "path": plate() })).await;
    assert!(r.get("predicted").is_none() && r.get("profile").is_none());
    c.call_error("check", json!({ "path": plate(), "profile": "nurbs" }))
        .await;
}

#[tokio::test]
async fn check_of_the_plate_is_clean_with_both_sketches_fully_constrained() {
    let mut c = Client::start().await;
    let r = c.call("check", json!({ "path": plate() })).await;
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["errors"], 0);
    assert_eq!(r["diagnostics"], json!([]));
    assert_eq!(r["unpredicted"], 0);
    let sketches = r["sketches"].as_array().unwrap();
    let names: Vec<&str> = sketches
        .iter()
        .map(|s| s["sketch"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["outline", "bore"]);
    for s in sketches {
        assert_eq!(s["dof"], 0, "{s}");
        assert_eq!(s["ledger"], "Balanced", "{s}");
        assert_eq!(s["geometry_dof"], s["constraint_dof"]);
    }
}

#[tokio::test]
async fn check_reports_line_and_column_of_an_error() {
    let mut c = Client::start().await;
    let bad = scratch("bare.cad", BARE);
    let r = c.call("check", json!({ "path": bad })).await;
    assert_eq!(r["ok"], false, "{r}");
    let d = &r["diagnostics"][0];
    assert_eq!(d["severity"], "error");
    assert_eq!(d["line"], 3, "{d}");
    assert_eq!(d["column"], 3, "{d}");
    assert!(d["code"].as_str().unwrap().starts_with('C'));
    assert!(!d["message"].as_str().unwrap().is_empty());
}

/// A brief standing by itself (T8.8, cad-core-050): with no limit or with a
/// limit not met, the answer carries, under `brief`, the report
/// `scripts/check-brief.sh` prints, and `ok` stays true (a breach is a report,
/// not an error); a refused brief is `ok` false with its refusal. A design
/// that is no brief has no `brief`.
const SMALL_BRIEF: &str = "define  boat :kind product
define  boat.folded :kind state
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm
define  boat.float :kind part :envelope 3000 mm 400 mm 400 mm
connect boat.float :to boat.hull :as clamp :on back :from front
limit   boat.external-envelope.width :at-most 1200 mm :when folded
";

#[tokio::test]
async fn check_of_a_brief_answers_with_the_report_the_command_prints() {
    let mut c = Client::start().await;
    let r = c
        .call(
            "check",
            json!({ "path": scratch("small-brief.cad", SMALL_BRIEF) }),
        )
        .await;
    assert_eq!(r["ok"], true, "{r}");
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let printed = cad_vocab::api::brief::print::printed(
        &cad_vocab::api::check::check(SMALL_BRIEF, &lexicon),
        None,
    )
    .unwrap();
    assert_eq!(r["brief"], json!(printed), "{r}");
    assert!(
        printed.contains("not met           limit boat.external-envelope.width"),
        "{printed}"
    );
    let bad = SMALL_BRIEF.replace(":to boat.hull", ":to boat.mast");
    let r = c
        .call("check", json!({ "path": scratch("bad-brief.cad", &bad) }))
        .await;
    assert_eq!(r["ok"], false, "{r}");
    assert_eq!(r["diagnostics"][0]["line"], 5, "{r}");
    let r = c.call("check", json!({ "path": plate() })).await;
    assert!(r.get("brief").is_none(), "{r}");
}

/// A conversation reads the report on every turn and shows one sheet at a
/// time (cad-core-052): `check` on a brief names its sheets under
/// `brief_sheets`, small enough to be read inline, and `render` with one of
/// those names returns that SVG, the bytes `api::brief::sheet::sheets` draws. A name
/// the brief does not have is refused with the names it has. A refused brief
/// and a design that is no brief have no `brief_sheets`.
#[tokio::test]
async fn a_briefs_sheets_are_named_by_check_and_drawn_by_render() {
    let mut c = Client::start_in(repo()).await;
    let proa = repo().join("examples/proa/proa-brief.cad");
    let path = proa.to_string_lossy().into_owned();
    let r = c
        .request(
            "tools/call",
            json!({ "name": "check", "arguments": { "path": path } }),
        )
        .await;
    let answer = r["result"]["content"][0]["text"].as_str().expect("text");
    assert!(answer.len() < 16 * 1024, "{} bytes", answer.len());
    let answer: Value = serde_json::from_str(answer).expect("json");

    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let source = std::fs::read_to_string(&proa).unwrap();
    let report = cad_vocab::api::check::check(&source, &lexicon);
    let drawn = cad_vocab::api::brief::sheet::sheets(report.concept().unwrap());
    let names: Vec<&str> = drawn.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names.len(), 6, "{names:?}");
    assert_eq!(answer["brief_sheets"], json!(names), "{answer}");

    let svg = &drawn
        .iter()
        .find(|(n, _)| n == "folded--twin-jointed")
        .unwrap()
        .1;
    let r = c
        .request(
            "tools/call",
            json!({ "name": "render", "arguments": { "path": path, "name": "folded--twin-jointed" } }),
        )
        .await;
    assert_eq!(
        r["result"]["content"],
        json!([{ "type": "text", "text": svg }]),
        "{r}"
    );

    let r = c
        .call_error("render", json!({ "path": path, "name": "folded" }))
        .await;
    let message = r["error"]["message"].as_str().expect("refused");
    for n in &names {
        assert!(message.contains(n), "{n}: {message}");
    }

    let bad = SMALL_BRIEF.replace(":to boat.hull", ":to boat.mast");
    let bad = scratch("bad-sheeted-brief.cad", &bad);
    let mut c = Client::start().await;
    let r = c.call("check", json!({ "path": bad })).await;
    assert_eq!(r["ok"], false, "{r}");
    assert!(r.get("brief_sheets").is_none(), "{r}");
    let r = c
        .call_error("render", json!({ "path": bad, "name": "folded" }))
        .await;
    assert!(
        r["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("boat.mast")),
        "{r}"
    );
    let r = c.call("check", json!({ "path": plate() })).await;
    assert!(r.get("brief_sheets").is_none(), "{r}");
}

/// At the end of the plate the feature layer offers a new sketch, a dress-up
/// (its phrase names the edges) or a pattern, and every other layer's words
/// are ruled on too (cad-core-000 ruling 4): a face of the pad, the hole's
/// walls, a sheet; nothing needing a view or an instance.
#[tokio::test]
async fn legal_moves_at_the_end_of_the_plate_cover_every_layer() {
    let mut c = Client::start().await;
    let r = c.call("legal_moves", json!({ "path": plate() })).await;
    assert_eq!(r["cursor"], "end");
    let words: Vec<&str> = r["legal_moves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["word"].as_str().unwrap())
        .collect();
    let features: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| ["sketch", "pad", "pocket", "fillet", "chamfer", "pattern"].contains(w))
        .collect();
    // the fillet, a class the register found undecided, after the rest (REG-D1)
    assert_eq!(features, ["sketch", "chamfer", "pattern", "fillet"], "{r}");
    for w in ["top-of", "walls-of", "sheet"] {
        assert!(words.contains(&w), "{w}: {r}");
    }
    for w in ["view", "mate"] {
        assert!(!words.contains(&w), "{w}: {r}");
    }
}

/// cad-core-007 ruling 2: `legal_moves` says of each face a sketch may be
/// drawn on whether the board states its frame. The plate's top is framed
/// from its prism, its lower-left corner at the origin 10 up, 40 by 20; once
/// the block's corners are rounded the board cannot frame its top (the
/// kernel's face has no lower-left corner), so that face sketch is
/// `needs-rehearsal`, not a move the kernel then refuses.
#[tokio::test]
async fn legal_moves_state_each_faces_frame_or_that_it_needs_rehearsal() {
    let mut c = Client::start().await;
    let r = c.call("legal_moves", json!({ "path": plate() })).await;
    let faces = r["faces"].as_array().unwrap();
    let top = faces.iter().find(|f| f["face"] == "pad top-of").unwrap();
    assert_eq!(top["frame"]["origin"], json!([0.0, 0.0, 10.0]), "{r}");
    assert_eq!(top["frame"]["u"], json!([1.0, 0.0, 0.0]), "{r}");
    assert_eq!(top["frame"]["size"], json!([40.0, 20.0]), "{r}");
    let src = "xy sketch s :at 0 mm\n  origin 60 mm 40 mm rect\nend-sketch\ns 20 mm pad :as block\nblock sides-of edges-of vertical 5 mm fillet :as corners\n";
    let r = c
        .call(
            "legal_moves",
            json!({ "path": scratch("rounded.cad", src) }),
        )
        .await;
    let faces = r["faces"].as_array().unwrap();
    let top = faces.iter().find(|f| f["face"] == "block top-of").unwrap();
    assert_eq!(top["frame"], "needs-rehearsal", "{r}");
}

#[tokio::test]
async fn legal_moves_after_the_first_sketch_allows_pad_and_not_pocket_or_fillet() {
    let mut c = Client::start().await;
    let r = c
        .call(
            "legal_moves",
            json!({ "path": plate(), "cursor": "outline" }),
        )
        .await;
    let words: Vec<&str> = r["legal_moves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["word"].as_str().unwrap())
        .collect();
    assert!(words.contains(&"pad"), "{r}");
    assert!(
        !words.contains(&"pocket") && !words.contains(&"fillet"),
        "{r}"
    );
    let start = c
        .call("legal_moves", json!({ "path": plate(), "cursor": "start" }))
        .await;
    assert_eq!(start["legal_moves"][0]["word"], "sketch", "{start}");
}

#[tokio::test]
async fn a_missing_file_and_an_unknown_cursor_are_errors_not_answers() {
    let mut c = Client::start().await;
    let r = c
        .call_error("check", json!({ "path": "/no/such/file.cad" }))
        .await;
    assert!(
        r["error"].is_object() || r["result"]["isError"] == json!(true),
        "{r}"
    );
    let r = c
        .call_error(
            "legal_moves",
            json!({ "path": plate(), "cursor": "Nonesuch" }),
        )
        .await;
    assert!(
        r["error"].is_object() || r["result"]["isError"] == json!(true),
        "{r}"
    );
}

#[tokio::test]
async fn no_tool_mutates_the_source() {
    let mut c = Client::start().await;
    let before = std::fs::read(plate()).unwrap();
    c.call("vocabulary", json!({})).await;
    c.call("check", json!({ "path": plate() })).await;
    c.call("legal_moves", json!({ "path": plate() })).await;
    assert_eq!(std::fs::read(plate()).unwrap(), before);
}

#[tokio::test]
async fn build_of_the_plate_reports_facts_volume_bbox_and_version() {
    let mut c = Client::start().await;
    let before = std::fs::read(plate()).unwrap();
    let r = c.call("build", json!({ "path": plate() })).await;
    assert_eq!(r["status"], "built", "{r}");
    assert_eq!(r["failures"], json!([]));
    assert_eq!(r["unpredicted"], 0);
    assert_eq!(r["solids"], 1);
    assert_eq!(r["valid"], true);
    let volume = r["volume"].as_f64().unwrap();
    let expect = 8000.0 - 250.0 * std::f64::consts::PI;
    assert!((volume - expect).abs() < 1e-3, "{volume} vs {expect}");
    let bbox: Vec<f64> = r["bbox"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    for (got, want) in bbox.iter().zip([40.0, 20.0, 10.0]) {
        assert!((got - want).abs() < 1e-6, "{bbox:?}");
    }
    assert!(
        r["kernel_version"].as_str().is_some_and(|v| !v.is_empty()),
        "{r}"
    );
    let features = r["features"].as_array().unwrap();
    assert_eq!(features.len(), 2);
    assert_eq!(features[1]["feature"], "hole");
    assert_eq!(features[1]["facts"]["euler"]["genus"], 1);
    assert_eq!(features[1]["source"], "predicted");
    assert_eq!(std::fs::read(plate()).unwrap(), before);
}

/// A block with a Ø20 bore through, the bore and the top offered as interfaces.
const OFFERED: &str = "xy sketch outline :at 0 mm\n  origin 40 mm 30 mm rect\nend-sketch\noutline 20 mm pad :as block\nxy sketch centre :at 20 mm\n  20 mm 15 mm at Ø20 mm circle\nend-sketch\ncentre through pocket :as bored\nbored walls-of expose :kind bore :nominal Ø20 mm :fit H7 :as bore\nblock top-of expose :kind face :as top\n";

#[tokio::test]
async fn interfaces_lists_kind_nominal_fit_and_resolution() {
    let mut c = Client::start().await;
    let r = c
        .call(
            "interfaces",
            json!({ "path": scratch("offered.cad", OFFERED) }),
        )
        .await;
    assert_eq!(r["status"], "built", "{r}");
    let list = r["interfaces"].as_array().unwrap();
    assert_eq!(list.len(), 2, "{r}");
    assert_eq!(list[0]["interface"], "bore");
    assert_eq!(list[0]["kind"], "bore");
    assert_eq!(list[0]["nominal"], 20.0);
    assert_eq!(list[0]["fit"], "H7");
    assert_eq!(list[0]["reference"], "bored walls-of");
    assert_eq!(list[0]["resolved"], true, "{r}");
    assert!(
        list[0]["resolution"]
            .as_str()
            .unwrap()
            .starts_with("resolved to Face")
    );
    assert_eq!(list[1]["interface"], "top");
    assert_eq!(list[1]["fit"], Value::Null);
    // a wrong nominal is listed as not resolved to what it declares, and the build fails
    let wrong = c
        .call(
            "interfaces",
            json!({ "path": scratch("wrong.cad", &OFFERED.replace("Ø20 mm :fit", "Ø18 mm :fit")) }),
        )
        .await;
    assert_eq!(wrong["status"], "failed", "{wrong}");
    assert_eq!(wrong["interfaces"][0]["resolved"], false, "{wrong}");
}

/// The server holds one worker across calls (cad-asm-000 ruling 4): a
/// second build, an export and a bom in the same session run in the
/// worker the first started, the same process, one start.
#[tokio::test]
async fn two_builds_in_a_session_share_the_servers_worker() {
    let mut c = Client::start().await;
    let first = c.call("build", json!({ "path": plate() })).await;
    let second = c.call("build", json!({ "path": plate() })).await;
    assert_eq!(first["worker"], "started", "{first}");
    assert_eq!(second["worker"], "reused", "{second}");
    assert!(first["worker_pid"].as_u64().is_some(), "{first}");
    assert_eq!(first["worker_pid"], second["worker_pid"]);
    assert_eq!(second["worker_starts"], 1);
}

#[tokio::test]
async fn build_of_a_source_with_errors_fails_with_the_diagnostics() {
    let mut c = Client::start().await;
    let bad = scratch("bare2.cad", BARE);
    let r = c.call("build", json!({ "path": bad })).await;
    assert_eq!(r["status"], "failed", "{r}");
    assert_eq!(r["failures"][0]["kind"], "check");
    assert_eq!(r["diagnostics"][0]["line"], 3);
}

fn housing() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/spindle-housing.cad")
        .to_string_lossy()
        .into_owned()
}

#[tokio::test]
async fn labels_keep_the_case_written_in_the_source() {
    let mut c = Client::start().await;
    let r = c.call("check", json!({ "path": housing() })).await;
    assert_eq!(r["ok"], true, "{r}");
    let names: Vec<&str> = r["sketches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["sketch"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["block", "centre", "bolt1", "bolt2", "bolt3", "bolt4"]
    );
    let b = c.call("build", json!({ "path": housing() })).await;
    assert_eq!(b["status"], "built", "{b}");
    let features: Vec<&str> = b["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["feature"].as_str().unwrap())
        .collect();
    assert_eq!(
        features,
        ["pad", "bore", "hole1", "hole2", "hole3", "hole4"]
    );
    let volume = b["volume"].as_f64().unwrap();
    let expect = 576000.0 - 24000.0 * std::f64::consts::PI - 3840.0 * std::f64::consts::PI;
    assert!((volume - expect).abs() < 1e-3, "{volume} vs {expect}");
}

/// The T1-exit first draft: the bolt circle lies outside the first profile.
const FIRST_DRAFT: &str = "xy sketch block :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nblock 60 mm pad\nxy sketch bore :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\n  78 mm 40 mm at Ø8 mm circle\nend-sketch\nbore through pocket\n";

#[tokio::test]
async fn a_sketch_that_errors_still_appears_in_the_sketch_list_with_its_state() {
    let mut c = Client::start().await;
    let r = c
        .call(
            "check",
            json!({ "path": scratch("draft.cad", FIRST_DRAFT) }),
        )
        .await;
    assert_eq!(r["ok"], false, "{r}");
    let sketches = r["sketches"].as_array().unwrap();
    let names: Vec<&str> = sketches
        .iter()
        .map(|s| s["sketch"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["block", "bore"], "{r}");
    assert_eq!(sketches[0]["state"], "Checked");
    assert_eq!(sketches[0]["dof"], 0);
    let bore = &sketches[1];
    assert_eq!(bore["state"], "Errored", "{bore}");
    assert_eq!(bore["code"], "C0038");
    assert_eq!(bore["line"], 5);
    assert!(
        bore["dof"].is_null(),
        "an errored sketch has no DoF: {bore}"
    );
    // the same through build
    let b = c
        .call(
            "build",
            json!({ "path": scratch("draft2.cad", FIRST_DRAFT) }),
        )
        .await;
    assert_eq!(b["status"], "failed");
    assert_eq!(b["sketches"][1]["state"], "Errored", "{b}");
}

#[tokio::test]
async fn build_reports_the_solvers_dof_beside_the_ledgers_and_check_does_not() {
    let mut c = Client::start().await;
    let b = c.call("build", json!({ "path": plate() })).await;
    let sketches = b["sketches"].as_array().unwrap();
    assert_eq!(sketches.len(), 2);
    for s in sketches {
        assert_eq!(s["dof"], 0, "{s}");
        assert_eq!(s["solver_dof"], 0, "{s}");
    }
    let k = c.call("check", json!({ "path": plate() })).await;
    for s in k["sketches"].as_array().unwrap() {
        assert!(s.get("solver_dof").is_none(), "check is ledger-only: {s}");
    }
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[tokio::test]
async fn a_relative_path_resolves_against_the_servers_cwd_when_no_absolute_one_was_seen() {
    let mut c = Client::start_in(repo()).await;
    let r = c
        .call("check", json!({ "path": "examples/plate.cad" }))
        .await;
    assert_eq!(r["ok"], true, "{r}");
    // and a different cwd does not find it
    let mut c = Client::start_in(std::env::temp_dir()).await;
    let r = c
        .call_error("check", json!({ "path": "examples/plate.cad" }))
        .await;
    assert!(r["error"].is_object(), "{r}");
}

/// A fresh project directory under the system temp dir, with the given marker entries.
fn project(name: &str, markers: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cad-mcp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sub/deeper")).unwrap();
    for m in markers {
        let p = dir.join(m);
        if m.ends_with(".git") {
            std::fs::create_dir_all(p).unwrap();
        } else {
            std::fs::write(p, "").unwrap();
        }
    }
    std::fs::write(dir.join("first.cad"), std::fs::read(plate()).unwrap()).unwrap();
    std::fs::write(dir.join("sub/second.cad"), BARE).unwrap();
    dir
}

#[tokio::test]
async fn a_relative_path_resolves_against_the_project_root_of_the_first_absolute_path() {
    let dir = project("root", &[".git"]);
    let mut c = Client::start_in(std::env::temp_dir()).await; // the cwd is no help
    // nothing absolute seen yet: a relative path is the cwd's
    let r = c.call_error("check", json!({ "path": "first.cad" })).await;
    assert!(r["error"].is_object(), "{r}");
    // the first absolute path fixes the root, from a file two levels below it
    let deep = dir.join("sub/second.cad").to_string_lossy().into_owned();
    c.call("check", json!({ "path": deep })).await;
    let r = c.call("check", json!({ "path": "first.cad" })).await;
    assert_eq!(r["ok"], true, "{r}");
    let r = c.call("check", json!({ "path": "sub/second.cad" })).await;
    assert_eq!(r["ok"], false, "{r}");
    assert_eq!(r["diagnostics"][0]["line"], 3);
    // a later absolute path elsewhere is outside it, refused, and does not move it
    let other = scratch("elsewhere.cad", BARE);
    let r = c.call_error("check", json!({ "path": other })).await;
    assert!(
        r["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("outside the project")),
        "{r}"
    );
    let r = c.call("check", json!({ "path": "first.cad" })).await;
    assert_eq!(r["ok"], true, "{r}");
}

#[tokio::test]
async fn the_root_is_the_nearest_git_ancestor_else_the_nearest_cargo_toml() {
    // .git above, a nearer Cargo.toml below: .git wins
    let dir = project("both", &[".git", "sub/Cargo.toml"]);
    let mut c = Client::start_in(std::env::temp_dir()).await;
    let deep = dir.join("sub/second.cad").to_string_lossy().into_owned();
    c.call("check", json!({ "path": deep })).await;
    let r = c.call("check", json!({ "path": "first.cad" })).await;
    assert_eq!(r["ok"], true, "{r}");
    // no .git: the Cargo.toml is the root, so first.cad (above it) is not found
    let dir = project("cargo", &["sub/Cargo.toml"]);
    let mut c = Client::start_in(std::env::temp_dir()).await;
    let deep = dir.join("sub/deeper/x.cad").to_string_lossy().into_owned();
    std::fs::write(&deep, BARE).unwrap();
    c.call("check", json!({ "path": deep })).await;
    let r = c.call("check", json!({ "path": "second.cad" })).await;
    // the root is `sub`: its second.cad (bare numbers, line 3) is found; first.cad, above it, is not
    assert_eq!(r["diagnostics"][0]["line"], 3, "{r}");
    let r = c.call_error("check", json!({ "path": "first.cad" })).await;
    assert!(r["error"].is_object(), "{r}");
}

#[tokio::test]
async fn with_neither_marker_only_the_cwd_is_a_base() {
    let dir = project("none", &[]);
    let mut c = Client::start_in(dir.clone()).await;
    let abs = dir.join("sub/second.cad").to_string_lossy().into_owned();
    c.call("check", json!({ "path": abs })).await;
    // no root, so "first.cad" is the cwd's, which happens to be the project directory
    let r = c.call("check", json!({ "path": "first.cad" })).await;
    assert_eq!(r["ok"], true, "{r}");
    // and "sub/second.cad" is found from the cwd too, but "second.cad" is not
    let r = c.call_error("check", json!({ "path": "second.cad" })).await;
    assert!(r["error"].is_object(), "{r}");
}

#[tokio::test]
async fn a_project_relative_path_works_from_a_file_below_the_project_root() {
    // the first absolute path is examples/plate.cad; the agent then says examples/spindle-housing.cad
    let mut c = Client::start_in(std::env::temp_dir()).await;
    c.call("check", json!({ "path": plate() })).await;
    let r = c
        .call("check", json!({ "path": "examples/spindle-housing.cad" }))
        .await;
    assert_eq!(r["ok"], true, "{r}");
    let r = c
        .call_error("check", json!({ "path": "examples/nonesuch.cad" }))
        .await;
    assert!(r["error"].is_object(), "{r}");
}

#[tokio::test]
async fn references_are_symbolic_in_check_and_resolved_in_build() {
    let mut c = Client::start().await;
    let src = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bore\nblock top-of\nblock sides-of edges-of vertical\nbore around\n";
    let path = scratch("refs.cad", src);
    let k = c.call("check", json!({ "path": path })).await;
    assert_eq!(k["ok"], true, "{k}");
    let refs = k["references"].as_array().unwrap();
    assert_eq!(refs.len(), 5);
    assert!(refs.iter().all(|r| r["state"] == "Unresolved"), "{k}");
    assert_eq!(refs[0]["reference"], "block top-of");
    let b = c.call("build", json!({ "path": path })).await;
    assert_eq!(b["status"], "built", "{b}");
    let refs = b["references"].as_array().unwrap();
    assert!(refs.iter().all(|r| r["state"] == "Resolved"), "{b}");
    let corners = refs
        .iter()
        .find(|r| r["reference"] == "block sides-of edges-of vertical")
        .unwrap();
    assert_eq!(corners["elements"].as_array().unwrap().len(), 4);
    let rim = refs
        .iter()
        .find(|r| r["reference"] == "bore around")
        .unwrap();
    assert_eq!(rim["elements"].as_array().unwrap().len(), 1);
}
fn dressed() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/spindle-housing-dressed.cad")
        .to_string_lossy()
        .into_owned()
}

#[tokio::test]
async fn the_dressed_housing_checks_without_errors_and_builds() {
    let mut c = Client::start().await;
    let k = c.call("check", json!({ "path": dressed() })).await;
    // no kernel yet: the references are symbolic, and the words that wait on them say so, as warnings
    assert_eq!(k["ok"], true, "{k}");
    assert_eq!(k["errors"], 0);
    // `check` has no kernel: the bore on the block's top not yet framed (so
    // its circle is not judged inside the face, T5.0), the bolt holes after
    // it (they may cross it), the fillet and the chamfer of a circle are
    // undecided here, legal and waiting (cad-asm-007 ruling 7); `build` settles them
    assert_eq!(k["unpredicted"], 7, "{k}");
    let sev: Vec<&str> = k["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["severity"].as_str().unwrap())
        .collect();
    assert!(sev.iter().all(|s| *s == "warning"), "{k}");
    let names: Vec<&str> = k["sketches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["sketch"].as_str().unwrap())
        .collect();
    // the bore's sketch is the shop word's, in the use's scope (`drill-through :as bore`)
    assert_eq!(
        names,
        [
            "footprint",
            "bore.spot.spot",
            "bolt1",
            "bolt2",
            "bolt3",
            "bolt4"
        ]
    );
    let b = c.call("build", json!({ "path": dressed() })).await;
    assert_eq!(b["status"], "built", "{b}");
    assert_eq!(b["unpredicted"], 0);
    // the lead-in, a chamfer of the bore's rim, is predicted (REG-A2, T5.0)
    assert_eq!(b["settled"], json!([]));
    let pi = std::f64::consts::PI;
    let expect =
        576000.0 - 24000.0 * pi - 3840.0 * pi - 100.0 * (1.0 - pi / 4.0) * 60.0 - pi * 61.0 / 3.0;
    assert!((b["volume"].as_f64().unwrap() - expect).abs() < 1e-3, "{b}");
    let refs = b["references"].as_array().unwrap();
    assert!(refs.iter().all(|r| r["state"] == "Resolved"), "{b}");
    let lead_in = b["features"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["feature"] == "lead-in")
        .unwrap();
    assert_eq!(lead_in["source"], "predicted");
}

/// A plate whose hole's diameter is not given, and a cover not yet designed.
const OPEN: &str = "xy sketch outline :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\noutline 10 mm pad :as plate\nxy sketch bore :at 10 mm\n  12 mm 10 mm at Ø? mm circle\nend-sketch\nbore through pocket :as hole\ntbd part :as cover\ncover expose :kind face :as seat\n";

#[tokio::test]
async fn queries_lists_every_hole_with_what_it_blocks_and_what_fills_it() {
    let mut c = Client::start().await;
    let r = c
        .call(
            "queries",
            json!({ "path": scratch("open-queries.cad", OPEN) }),
        )
        .await;
    let list = r["queries"].as_array().unwrap();
    assert_eq!(list.len(), 2, "{r}");
    assert_eq!(list[0]["node"], "bore");
    assert_eq!(
        list[0]["missing"],
        "the diameter of circle 1 in sketch `bore`"
    );
    assert_eq!(list[0]["kind"], "diameter");
    assert_eq!(list[0]["blocks"], json!(["hole"]));
    assert_eq!(list[0]["fills"], json!(["Ø<n> mm"]));
    // the hole through it is carried, while the circle stays inside the top
    assert_eq!(
        list[0]["holds_while"],
        json!(["Ø < 20 mm, so `hole` stays strictly inside the face it enters"])
    );
    assert_eq!(list[1]["holds_while"], json!([]));
    assert_eq!(
        (list[0]["line"].clone(), list[0]["column"].clone()),
        (json!(6), json!(18))
    );
    assert_eq!(list[1]["node"], "cover");
    assert_eq!(list[1]["kind"], "part");
    assert_eq!(list[1]["blocks"], json!(["seat"]));
    // check is clean: an open question is not an error, but each is an info
    // diagnostic at its span, so the editor shows the hole inline
    let k = c
        .call(
            "check",
            json!({ "path": scratch("open-queries.cad", OPEN) }),
        )
        .await;
    assert_eq!(k["ok"], true, "{k}");
    assert_eq!(k["errors"], 0, "{k}");
    let diagnostics = k["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 2, "{k}");
    assert!(
        diagnostics
            .iter()
            .all(|d| d["severity"] == "info" && d["code"] == "Q0001"),
        "{k}"
    );
    let bore = &diagnostics[0];
    assert_eq!(
        (bore["line"].clone(), bore["column"].clone()),
        (json!(6), json!(18))
    );
    assert!(
        bore["end_column"].as_u64() > bore["column"].as_u64(),
        "{bore}"
    );
    assert_eq!(
        bore["message"],
        "pending (Law 12): the diameter of circle 1 in sketch `bore`; filled by Ø<n> mm; waiting on it: hole; predicted while Ø < 20 mm, so `hole` stays strictly inside the face it enters"
    );
    assert_eq!(diagnostics[1]["line"], 9, "{k}");
    // alongside the structured list, which is the queries tool's
    assert_eq!(k["queries"], r["queries"], "{k}");
}

#[tokio::test]
async fn legal_moves_inside_a_hole_names_what_would_fill_it() {
    let mut c = Client::start().await;
    let path = scratch("open-moves.cad", OPEN);
    let r = c
        .call("legal_moves", json!({ "path": path, "cursor": "bore" }))
        .await;
    assert_eq!(
        r["fills"]["missing"], "the diameter of circle 1 in sketch `bore`",
        "{r}"
    );
    assert_eq!(r["fills"]["fills"], json!(["Ø<n> mm"]));
    // the placeholder is no node of the history: its fills are the words that draw a part
    let r = c
        .call("legal_moves", json!({ "path": path, "cursor": "cover" }))
        .await;
    let words: Vec<&str> = r["fills"]["fills"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    // a part is drawn, or made in a file of its own (T3.1)
    assert_eq!(words, ["xy", "sketch", "pad", "part"], "{r}");
    // a cursor that is no hole has no fills
    let r = c
        .call("legal_moves", json!({ "path": path, "cursor": "plate" }))
        .await;
    assert_eq!(r["fills"], Value::Null, "{r}");
}

#[tokio::test]
async fn a_build_with_a_hole_is_partial_and_lists_its_queries() {
    let mut c = Client::start().await;
    let r = c
        .call("build", json!({ "path": scratch("open-build.cad", OPEN) }))
        .await;
    assert_eq!(r["status"], "partial", "{r}");
    assert_eq!(r["failures"], json!([]), "{r}");
    let built: Vec<&str> = r["features"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f["feature"].as_str())
        .collect();
    assert_eq!(built, ["plate"]);
    assert_eq!(r["volume"], 8000.0);
    assert_eq!(r["queries"].as_array().map(Vec::len), Some(2), "{r}");
}

fn headstock() -> String {
    format!(
        "{}/../../examples/headstock-parts.cad",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// An assembly over MCP (T3.1 step 5): `build` reads its parts beside it and
/// answers with its instances and the assembly's facts; `interfaces` lists
/// the parts' interfaces at the assembly level, with their geometry.
#[tokio::test]
async fn an_assemblys_build_carries_its_instances_and_interfaces_its_parts() {
    let mut c = Client::start().await;
    let r = c.call("build", json!({ "path": headstock() })).await;
    assert_eq!(r["status"], "partial", "{r}");
    let instances = r["instances"].as_array().expect("instances");
    let names: Vec<&str> = instances
        .iter()
        .filter_map(|i| i["instance"].as_str())
        .collect();
    assert_eq!(names, ["housing-1", "cap-1", "cap-2", "spindle-1"], "{r}");
    assert_eq!(r["assembly"]["instances"], 4);
    assert_eq!(r["assembly"]["dof"]["mobility"], 24);
    assert!(
        r["assembly"]["interference"]
            .as_array()
            .expect("pairs")
            .iter()
            .all(|p| p["interferes"] == false),
        "{r}"
    );
    let r = c.call("interfaces", json!({ "path": headstock() })).await;
    let parts = r["parts"].as_array().expect("parts");
    let cap = parts
        .iter()
        .find(|p| p["part"] == "cap")
        .unwrap_or_else(|| panic!("{r}"));
    assert_eq!(cap["file"], "bearing-cap.cad");
    let kinds: Vec<&str> = cap["interfaces"]
        .as_array()
        .expect("interfaces")
        .iter()
        .filter_map(|i| i["kind"].as_str())
        .collect();
    assert_eq!(kinds, ["bore", "face", "face", "bolt-pattern"], "{r}");
    assert_eq!(
        cap["interfaces"][0]["geometry"]["cylinder"]["diameter"], 40.0,
        "{r}"
    );
    let spindle = parts
        .iter()
        .find(|p| p["part"] == "spindle")
        .expect("spindle");
    assert_eq!(spindle["tbd"], true);
    assert_eq!(spindle["envelope"]["max"], json!([25.0, 25.0, 300.0]));
    // the spindle's declared journal is the assembly board's own interface
    assert_eq!(r["interfaces"][0]["interface"], "journal");
}

/// The mated headstock, drawn (T3.4; examples/headstock.cad since T4.6
/// step 0), beside every example's file, in a directory of the test's own.
fn headstock_mated() -> String {
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/mcp-headstock");
    std::fs::create_dir_all(&dir).unwrap();
    // written whole and renamed into place: two tests may ask at once
    let put = |name: &str, text: String| {
        let tmp = dir.join(format!("{name}.{:?}", std::thread::current().id()));
        std::fs::write(&tmp, text).unwrap();
        std::fs::rename(&tmp, dir.join(name)).unwrap();
    };
    for e in std::fs::read_dir(&examples).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad") {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            put(&name, std::fs::read_to_string(&p).unwrap());
        }
    }
    dir.join("headstock.cad").to_string_lossy().into_owned()
}

/// The build answer for the mated headstock (T3.2 step 5; the lathe's
/// headstock since T4.6 step 0) carries the mates with their states and the
/// fit, the mobility after every mate and each
/// instance's freedoms, and the interference clear by bounds or asked; the
/// check answer checks the mates against the parts' own files.
#[tokio::test]
async fn build_of_the_headstock_answers_with_mates_mobility_and_the_fit() {
    let mut c = Client::start().await;
    let checked = c.call("check", json!({ "path": headstock_mated() })).await;
    let errors: Vec<&Value> = checked["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["severity"] == "error")
        .collect();
    assert!(errors.is_empty(), "{checked}");
    let r = c.call("build", json!({ "path": headstock_mated() })).await;
    assert_eq!(r["status"], "built", "{r}");
    // every build reports its kernel calls against its budget, and the
    // rounds answered from an earlier run (cad-asm-003 rulings 4 and 5)
    assert!(
        r["kernel_budget"]
            .as_str()
            .is_some_and(|b| b.ends_with("/200")),
        "{r}"
    );
    assert!(r["repeated_rounds"].as_u64().is_some(), "{r}");
    // the liveness ledger beside the three (T4.2): nothing Lost or
    // Ambiguous, the calls stated
    let l = &r["liveness"];
    assert_eq!(
        (l["lost"].as_u64(), l["ambiguous"].as_u64()),
        (Some(0), Some(0)),
        "{l}"
    );
    assert!(l["resolved"].as_u64().is_some_and(|n| n > 0), "{l}");
    assert!(l["kernel_calls"].as_u64().is_some_and(|n| n > 0), "{l}");
    assert!(l["wall_clock_ms"].as_u64().is_some(), "{l}");
    let a = &r["assembly"];
    let mates = a["mates"].as_array().unwrap();
    assert_eq!(mates.len(), 11, "{a}");
    assert_eq!(mates[0]["mate"], "shell-1-seated");
    assert_eq!(mates[0]["mating"], "face-on-face");
    assert!(
        mates
            .iter()
            .all(|m| m["state"] == "solved"
                || (m["mate"] == "running-2" && m["state"] == "consistent")),
        "{a}"
    );
    assert_eq!(mates[4]["mate"], "running");
    assert!(
        mates[4]["fit"]
            .as_str()
            .is_some_and(|f| f.contains("H7/g6") && f.contains("clearance")),
        "{a}"
    );
    assert_eq!(a["dof"]["mobility"], 1);
    let after: Vec<i64> = a["dof"]["after"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["mobility"].as_i64().unwrap())
        .collect();
    assert_eq!(after, [27, 24, 21, 18, 14, 13, 13, 10, 7, 4, 1]);
    let spindle = &a["dof"]["each"][5];
    assert_eq!(
        (spindle["instance"].as_str(), spindle["dof"].as_i64()),
        (Some("spindle-1"), Some(1))
    );
    assert_eq!(spindle["pending"], false);
    assert!(
        a["dof"]["note"]
            .as_str()
            .is_some_and(|n| n.contains("necessary, not sufficient"))
    );
    let clear = a["interference"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["a"] == "cap-1" && i["b"] == "cap-2")
        .unwrap();
    assert_eq!(clear["clear_by_bounds"], true);
}

fn choice_example() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/spindle-housing-choice.cad")
        .to_string_lossy()
        .into_owned()
}

/// The build answer carries the choice points (T3.3): each with its
/// alternatives, the one chosen and what refuted the others; every fork
/// played, the chosen one marked; and the budget, `used/limit`.
#[tokio::test]
async fn build_of_a_design_with_a_choice_point_carries_the_choices() {
    let mut c = Client::start().await;
    let r = c.call("build", json!({ "path": choice_example() })).await;
    assert_eq!(r["status"], "built", "{r}");
    let choice = &r["choices"][0];
    assert_eq!(choice["choice"], "flange-edges", "{r}");
    assert_eq!(choice["alternatives"], json!(["5 mm", "3 mm"]));
    assert_eq!(choice["chosen"], "3 mm");
    assert_eq!(choice["refutations"][0]["alternative"], "5 mm");
    assert!(
        choice["refutations"][0]["refuted_by"]
            .as_str()
            .unwrap()
            .contains("REG-B1"),
        "{r}"
    );
    let forks: Vec<(bool, bool)> = r["forks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["verified"] == json!(true), f["chosen"] == json!(true)))
        .collect();
    assert_eq!(forks, [(false, false), (true, true)]);
    // the 5 mm fork refused at check (REG-B1, T5.1): no kernel call (was 4/50)
    assert_eq!(r["rehearsal_budget"], "2/50");
    // a design with no choice point answers as it did
    let r = c.call("build", json!({ "path": plate() })).await;
    assert!(
        r["choices"].is_null() && r["rehearsal_budget"].is_null(),
        "{r}"
    );
}

/// `legal_moves` at a choice point lists the alternatives written as its
/// fills, and nothing else: the runtime invents none.
#[tokio::test]
async fn legal_moves_at_a_choice_point_lists_the_alternatives_as_the_fills() {
    let mut c = Client::start().await;
    let path = scratch(
        "choice-moves.cad",
        "xy sketch outline :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\noutline 10 mm :or 12 mm pad :as plate\n",
    );
    let r = c
        .call("legal_moves", json!({ "path": path, "cursor": "plate" }))
        .await;
    assert_eq!(r["fills"]["choice"], "plate", "{r}");
    assert_eq!(r["fills"]["kind"], "length");
    assert_eq!(r["fills"]["fills"], json!(["10 mm", "12 mm"]));
}

/// `CAD_REHEARSAL_BUDGET` overrides the budget: at one kernel call, the
/// example's build fails naming the choice point it was at. The server is
/// run as Zed runs it, a process of its own with its environment.
#[test]
fn the_rehearsal_budget_is_read_from_the_environment() {
    use std::io::{BufRead, Write};
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_cad-mcp"))
        .env("CAD_REHEARSAL_BUDGET", "1")
        // the binary keeps its runs on disk; a test counts its own calls
        .env("CAD_RUN_CACHE", "off")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("the server starts");
    let mut stdin = child.stdin.take().unwrap();
    for m in [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": { "name": "test-client", "version": "0.0.0" } } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
            "name": "build", "arguments": { "path": choice_example() } } }),
    ] {
        writeln!(stdin, "{m}").unwrap();
    }
    stdin.flush().unwrap();
    let out = std::io::BufReader::new(child.stdout.take().unwrap());
    let answer = out
        .lines()
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .find(|v| v["id"] == json!(2))
        .expect("an answer to the build");
    let _ = child.kill();
    let _ = child.wait();
    let text = answer["result"]["content"][0]["text"].as_str().unwrap();
    let r: Value = serde_json::from_str(text).unwrap();
    assert_eq!(r["status"], "failed", "{r}");
    assert_eq!(r["failures"][0]["kind"], "rehearsal_budget", "{r}");
    assert_eq!(r["failures"][0]["feature"], "flange-edges");
    assert_eq!(r["rehearsal_budget"], "1/1");
}

/// `bom` (T3.4 step 2) builds an assembly and answers with its bill of
/// materials: the headstock's parts by first instance, the shells counted,
/// the made parts' volumes from their own builds, each with its file.
#[tokio::test]
async fn bom_lists_the_headstocks_parts_by_first_instance() {
    let mut c = Client::start().await;
    let r = c.call("bom", json!({ "path": headstock_mated() })).await;
    assert_eq!(r["status"], "built", "{r}");
    // the headstock writes `bom` (T3.4 step 4): the bill is the one recorded
    assert_eq!(r["recorded"], true);
    let items = r["bom"].as_array().expect("items");
    let rows: Vec<(u64, &str, u64, bool)> = items
        .iter()
        .map(|i| {
            (
                i["item"].as_u64().unwrap(),
                i["part"].as_str().unwrap(),
                i["count"].as_u64().unwrap(),
                i["tbd"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (1, "housing", 1, false),
            (2, "lobed-shell", 2, false),
            (3, "lathe-spindle", 1, false),
            (4, "drive-cap", 1, false),
            (5, "nose-cap", 1, false)
        ]
    );
    assert!(items.iter().all(|i| i["volume"].as_f64().unwrap() > 0.0));
    assert_eq!(items[1]["file"], "bearing-shell.cad");
}

/// The server reads and writes only inside the project (cad-asm-007 ruling
/// 3): a file outside it, or a relative path that climbs out of it, is an
/// error answer, and an export told to write outside it writes nothing.
#[tokio::test]
async fn a_path_outside_the_project_is_an_error_answer_read_or_write() {
    let mut c = Client::start_in(repo()).await;
    for path in ["/etc/hosts", "../../../../../../../../etc/hosts"] {
        let r = c.call_error("check", json!({ "path": path })).await;
        assert!(
            r["error"]["message"]
                .as_str()
                .is_some_and(|m| m.contains("outside the project")),
            "{path}: {r}"
        );
        // the answer does not echo the file
        assert!(!r.to_string().contains("localhost"), "{r}");
    }
    let to = std::env::temp_dir().join(format!("cad-mcp-outside-{}.step", std::process::id()));
    let _ = std::fs::remove_file(&to);
    let r = c
        .call_error(
            "export",
            json!({ "path": plate(), "format": "step", "to": to.to_string_lossy() }),
        )
        .await;
    assert!(r["error"].is_object(), "{r}");
    assert!(!to.exists(), "written outside the project");
    // inside it, as before
    let r = c
        .call("check", json!({ "path": "examples/plate.cad" }))
        .await;
    assert_eq!(r["ok"], true, "{r}");
}

/// `outline` (T4.1 step 8, ruled 2026-10-23) builds the design and answers
/// with its taxonomy: the plate's features, sketches and elements, each
/// with its path and state; from a path; the reverse lookup of a hole face.
#[tokio::test]
async fn outline_reads_the_plate_as_its_tree_and_locates_a_face() {
    let mut c = Client::start().await;
    let r = c.call("outline", json!({ "path": plate() })).await;
    assert_eq!(r["status"], "built", "{r}");
    let tops: Vec<&str> = r["outline"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["path"].as_str().unwrap())
        .collect();
    assert_eq!(tops, ["pad", "hole"]);
    assert_eq!(r["outline"]["phase"], "settled");
    assert!(
        r["text"]
            .as_str()
            .unwrap()
            .contains("bore.1  circle  settled"),
        "{r}"
    );
    let r = c
        .call(
            "outline",
            json!({ "path": plate(), "at": "outline", "element": "hole:Face7" }),
        )
        .await;
    assert_eq!(r["outline"]["children"].as_array().unwrap().len(), 4, "{r}");
    assert_eq!(r["located"], "hole");
}

/// cad-core-001 ruling 5: the server's disk cache is on. A design built
/// twice is built into a directory of its own, and the second build is
/// answered from the runs the first kept there: no kernel call.
#[tokio::test]
async fn the_servers_builds_are_answered_from_disk() {
    let mut c = Client::start_kept().await;
    let first = c.call("build", json!({ "path": plate() })).await;
    assert_eq!(first["status"], "built", "{first}");
    let again = c.call("build", json!({ "path": plate() })).await;
    assert_eq!(again["status"], "built", "{again}");
    assert!(
        again["kernel_budget"].as_str().unwrap().starts_with("0/"),
        "{again}"
    );
    assert!(again["kept_rounds"].as_u64().unwrap() >= 1, "{again}");
}

/// `inspect` (T7.5, ruled 2026-10-29: "cad-inspect — defo a function"): a
/// STEP file's facts by the kernel-neutral reader, over MCP and as `cad-mcp
/// inspect <file.step>`, one answer: the supplier's motor's two bodies by
/// name, each with its content hash (what `import :hash` pins), its faces by
/// kind, its box and its volume. No kernel runs.
#[tokio::test]
async fn inspect_reads_a_step_files_bodies_with_their_hashes() {
    let motor = repo().join("examples/motor.step");
    let mut c = Client::start().await;
    let r = c
        .call("inspect", json!({ "path": motor.to_string_lossy() }))
        .await;
    let bodies = r["bodies"].as_array().expect("bodies");
    let names: Vec<&str> = bodies.iter().map(|b| b["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["stator", "rotor"], "{r}");
    let stator = &bodies[0];
    assert_eq!(
        stator["hash"],
        "e7d69bb7c3a8837d55161705ca7a68303eed0a35b4284edd915520304f65a3d9"
    );
    assert_eq!(
        stator["faces_by_kind"],
        json!({ "cylinder": 7, "plane": 4 })
    );
    assert_eq!(
        stator["box"],
        json!([-204.0, -60.0, -60.0, -72.0, 60.0, 60.0])
    );
    assert!((stator["volume"].as_f64().unwrap() - 734_821.663_267).abs() < 1e-3);
    assert!(stator["unmeasured"].is_null());
    assert_ne!(bodies[1]["hash"], stator["hash"]);
    // the command line answers the same
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_cad-mcp"))
        .arg("inspect")
        .arg(&motor)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let cli: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(cli["bodies"], r["bodies"]);
    // a file the reader cannot read says why
    let r = c.call("inspect", json!({ "path": plate() })).await;
    assert!(r["error"].is_string(), "{r}");
}

/// A small V&S beside the brief (cad-core-056): numbered headings, one not.
const SOURCED_VS: &str = "# EOP-VS-BOAT-001

## 1. Vision

## 2. Limits

### 2.1 Width

## Revision record
";

/// A brief whose statements say what they rest on, its product naming the V&S.
const SOURCED_BRIEF: &str = "define  boat :kind product :vision-and-scope \"sourced-vs.md\"
define  boat.hull  :kind part :envelope 4000 mm 1000 mm 500 mm :rests-on \"2.1, 7\" :chosen \"1000 across, from the width budget\"
define  boat.float :kind part :envelope 3000 mm 400 mm 400 mm
connect boat.float :to boat.hull :as clamp :on back :from front
limit   boat.external-envelope.width :at-most 1200 mm :rests-on \"2\"
";

/// `check` reads the V&S the product names, beside the brief, and reports a
/// section it does not have, or the file not found; asked what rests on a
/// section, on nothing, or what was chosen, it answers with the list alone,
/// as `scripts/check-brief.sh --rests-on`, `--chosen` print it.
#[tokio::test]
async fn check_of_a_brief_says_what_its_statements_rest_on() {
    let mut c = Client::start().await;
    scratch("sourced-vs.md", SOURCED_VS);
    let brief = scratch("sourced-brief.cad", SOURCED_BRIEF);
    let r = c.call("check", json!({ "path": brief })).await;
    let report = r["brief"].as_str().expect("the report");
    assert!(
        report.contains(
            "sources  of 4 statements, 2 rest on the V&S, 1 holds something chosen, 2 say neither\n"
        ),
        "{report}"
    );
    assert!(
        report.ends_with(
            "open questions\n  `7` is no numbered heading of `sourced-vs.md` (line 2)\n"
        ),
        "{report}"
    );
    // a limit's verdict names the limit, not what it rests on
    assert!(
        report.contains("not met           limit boat.external-envelope.width :at-most 1200 mm: 1400 mm, by 200 mm\n"),
        "{report}"
    );
    let missing = scratch(
        "sourced-missing.cad",
        &SOURCED_BRIEF.replace("sourced-vs.md", "no-such-vs.md"),
    );
    let r = c.call("check", json!({ "path": missing })).await;
    assert!(
        r["brief"].as_str().unwrap().contains(
            "`no-such-vs.md`, the V&S `boat` names, is not found: the sections its statements rest on are not checked"
        ),
        "{r}"
    );
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let checked = cad_vocab::api::check::check(SOURCED_BRIEF, &lexicon);
    use cad_vocab::api::brief::print::{Asking, listed};
    for (args, asking) in [
        (
            json!({ "path": brief, "rests_on": "2" }),
            Asking::RestsOn("2".to_owned()),
        ),
        (
            json!({ "path": brief, "rests_on": "nothing" }),
            Asking::Nothing,
        ),
        (json!({ "path": brief, "chosen": true }), Asking::Chosen),
    ] {
        let r = c.call("check", args).await;
        assert_eq!(
            r,
            json!({ "list": listed(&checked, &asking).unwrap() }),
            "{r}"
        );
    }
    let r = c
        .call("check", json!({ "path": brief, "rests_on": "2" }))
        .await;
    assert_eq!(
        r["list"],
        "resting on 2
  line 2  define boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
  line 5  limit boat.external-envelope.width :at-most 1200 mm
modules whose capability rests on 2
  none
",
        "{r}"
    );
    // one asking at a time, and only of a brief
    let r = c
        .call_error(
            "check",
            json!({ "path": brief, "rests_on": "2", "chosen": true }),
        )
        .await;
    assert!(
        r["error"].is_object() || r["result"]["isError"] == json!(true),
        "{r}"
    );
    let r = c
        .call_error("check", json!({ "path": plate(), "chosen": true }))
        .await;
    assert!(
        r["error"].is_object() || r["result"]["isError"] == json!(true),
        "{r}"
    );
}

/// Asked rests_on of a drawn design that brings its brief in (cad-core-058):
/// the brief's list, then what is drawn under the section, the part files
/// and the designs to rebuild, as scripts/check-brief.sh prints it of the
/// design; no kernel.
#[tokio::test]
async fn check_of_a_drawn_design_says_what_is_drawn_under_a_section() {
    let mut c = Client::start().await;
    let platform = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/proa/platform.cad")
        .to_string_lossy()
        .into_owned();
    let r = c
        .call("check", json!({ "path": platform, "rests_on": "4.2" }))
        .await;
    let list = r["list"].as_str().unwrap();
    let want = cad_engine::api::build::brief_list(
        std::path::Path::new(&platform),
        &cad_vocab::api::brief::print::Asking::RestsOn("4.2".to_owned()),
    )
    .unwrap();
    assert_eq!(list, want);
    assert!(list.starts_with("resting on 4.2\n"), "{list}");
    assert!(
        list.contains("drawn under it, in platform.cad\n  line 276  realise proa.fold-joints :copy 1 :by lock-pin-a (sailing only)\n"),
        "{list}"
    );
    assert!(
        list.ends_with("designs to rebuild\n  platform.cad\n  fold-joint.cad\n  socket.cad\n"),
        "{list}"
    );
}

/// Asked `against` another version of the V&S (cad-core-061), `check`
/// answers with the delta alone, as `scripts/check-brief.sh --against`
/// prints it: of a brief, the sections changed, gone, new and the same,
/// with the statements on each; of a drawn design, what is drawn under each
/// section that reads differently as well. One asking at a time.
#[tokio::test]
async fn check_against_another_version_answers_with_the_delta() {
    let mut c = Client::start().await;
    scratch("delta-vs.md", SOURCED_VS);
    let brief = scratch(
        "delta-brief.cad",
        &SOURCED_BRIEF.replace("sourced-vs.md", "delta-vs.md"),
    );
    let next = scratch(
        "delta-vs-next.md",
        &SOURCED_VS.replace("### 2.1 Width\n", "### 2.1 Width\n\nAt most 1.2 m.\n"),
    );
    let r = c
        .call(
            "check",
            json!({ "path": brief, "against": next, "in_full": true }),
        )
        .await;
    assert_eq!(
        r["list"],
        format!(
            "delta  delta-vs.md, the V&S the brief names, against {next}
sections  1 reads differently, 0 gone, 0 new, 2 read the same
reads differently
  2.1  Width
    resting on 2.1
      line 2  define boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
    modules whose capability rests on 2.1
      none
reads the same
  2 sections: what rests on them stands
"
        ),
        "{r}"
    );
    // not asked in full: one line for each section (cad-core-062)
    let r = c
        .call("check", json!({ "path": brief, "against": next }))
        .await;
    let first = r["list"].as_str().unwrap();
    assert!(
        first.contains("  2.1  Width: reads differently, 1 statement rests on it\n"),
        "{first}"
    );
    assert!(!first.contains("resting on 2.1"), "{first}");
    // of a drawn design: as brief_delta gives it
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let platform = root.join("examples/proa/platform.cad");
    let v21 = root.join("docs/eop/EOP-VS-PROA-001_v0.21.md");
    let r = c
        .call(
            "check",
            json!({ "path": platform.to_string_lossy(), "against": v21.to_string_lossy() }),
        )
        .await;
    let want = cad_engine::api::build::brief_delta(&platform, &v21, false).unwrap();
    assert_eq!(r["list"].as_str().unwrap(), want);
    // the proa's, against v0.22: the first answer is under 4 KB (cad-core-062)
    let v22 = root.join("docs/eop/EOP-VS-PROA-001_v0.22.md");
    let r = c
        .call(
            "check",
            json!({ "path": platform.to_string_lossy(), "against": v22.to_string_lossy() }),
        )
        .await;
    let first = r["list"].as_str().unwrap();
    assert!(first.len() < 4096, "{} bytes\n{first}", first.len());
    assert!(first.contains(" drawn under it"), "{first}");
    // one asking at a time
    let r = c
        .call_error(
            "check",
            json!({ "path": brief, "against": next, "rests_on": "2" }),
        )
        .await;
    assert!(
        r["error"].is_object() || r["result"]["isError"] == json!(true),
        "{r}"
    );
}

/// The server says which build it is (cad-core-062): the commit it was built
/// from and whether the tree was clean, in its server information and at the
/// head of its instructions.
#[tokio::test]
async fn the_server_names_its_build() {
    let c = Client::start().await;
    let head = c.instructions.lines().next().unwrap_or_default();
    let named: Vec<&str> = head
        .strip_prefix("Build: commit ")
        .and_then(|r| r.strip_suffix('.'))
        .map(|r| r.split(", tree ").collect())
        .unwrap_or_default();
    let [commit, tree] = named.as_slice() else {
        panic!("the head of the instructions names no build: {head}");
    };
    assert!(
        *commit == "unknown"
            || (commit.len() == 12 && commit.chars().all(|c| c.is_ascii_hexdigit())),
        "{head}"
    );
    assert!(["clean", "modified", "unknown"].contains(tree), "{head}");
    assert!(
        c.server_version
            .starts_with(&format!("{}+{commit}", env!("CARGO_PKG_VERSION"))),
        "{} / {head}",
        c.server_version
    );
}

/// The conduct reaches every conversation (cad-core-062): a server's
/// instructions are not delivered over a link, tool descriptions are. So
/// `conduct`, taking nothing, answers with the instructions a client is
/// sent, one text, the build at its head and, on the line under it, how the
/// running server stands (cad-core-063); and each tool whose description
/// names a brief begins by sending the reader to it.
#[tokio::test]
async fn the_conduct_is_a_tool_and_each_tool_that_reads_a_brief_sends_to_it() {
    // built, as far as conduct knows, from a scratch repository with no
    // domains: no test reads the owner's domains/ (cad-core-089)
    let built = project("conduct-tool", &[".git"]);
    let mut c = Client::serving(
        CadServer::with_cwd(std::env::current_dir().unwrap()).built_in(built.clone()),
    )
    .await;
    let told = c.instructions.clone();
    let said = c.call_text("conduct", json!({})).await;
    let (build, rest) = told.split_once('\n').unwrap();
    let (standing, after) = said
        .strip_prefix(&format!("{build}\n"))
        .and_then(|s| s.split_once('\n'))
        .unwrap_or_else(|| panic!("{said}"));
    // the instructions, then the domains (cad-core-081): before any path,
    // the build's repository's, named (cad-core-089)
    assert!(
        after.ends_with(&format!(
            "{rest}\n\nDOMAINS IN THE REPOSITORY THIS SERVER WAS BUILT FROM, {} (no path has fixed the project yet)\n  none: no file under domains/ says `:kind domain`\n",
            built.display()
        )),
        "{after}"
    );
    let _ = std::fs::remove_dir_all(&built);
    assert!(said.starts_with("Build: commit "), "{said}");
    assert!(said.contains(&format!("\n\n{DESIGNING}\n\n")), "{said}");
    // one of the four, whichever this test's own build is
    let how = standing
        .strip_prefix("The running server: ")
        .and_then(|s| s.strip_suffix('.'))
        .unwrap_or_else(|| panic!("{standing}"));
    assert!(
        [
            "current",
            "a newer build is on disk: quit and reopen the app",
            "behind its source: rebuild, then quit and reopen the app",
        ]
        .contains(&how)
            || how
                .strip_prefix("cannot tell: ")
                .is_some_and(|why| !why.is_empty()),
        "{standing}"
    );

    let r = c.request("tools/list", json!({})).await;
    let tools = r["result"]["tools"].as_array().unwrap();
    let sentence =
        "Before your first use of a brief in a conversation, call `conduct` and follow it.";
    let mut naming: Vec<&str> = Vec::new();
    for t in tools {
        let (name, d) = (
            t["name"].as_str().unwrap(),
            t["description"].as_str().unwrap_or_default(),
        );
        if name != "conduct" && d.to_ascii_lowercase().contains("brief") {
            naming.push(name);
            assert!(d.starts_with(sentence), "{name}: {d}");
        }
    }
    naming.sort_unstable();
    assert_eq!(naming, ["build", "check", "domain", "render"]);
    let conduct = tools
        .iter()
        .find(|t| t["name"] == "conduct")
        .expect("conduct is a tool");
    assert!(
        conduct["inputSchema"]["properties"].is_null()
            || conduct["inputSchema"]["properties"]
                .as_object()
                .is_some_and(|p| p.is_empty()),
        "{conduct}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-081 (receipt cad-core-078, answer 7 and slice S5; rulings on
// cad-core-078 to 080): the session. The designer declares the domain, sees
// its designs, opens one or starts one. `domain` gives a domain's nouns, the
// designs made from it in the project and, asked `start`, the text of a new
// design; the server holds no current domain and writes no file.
// ---------------------------------------------------------------------------

/// The kit, a small domain, its version and its V&S path left to fill.
const KIT: &str = "define  kit :kind domain :vision-and-scope \"../docs/kit-vs.md\"
define  kit.sailing :kind state
define  kit.folding :kind state
define  kit.folded :kind state
define  kit.hulls :kind module :provides \"floats and carries the crew\" :rests-on \"1\"
define  kit.hulls.hull :kind part :envelope ? ? ?
define  kit.beams :kind module :provides \"holds the float at its width\" :rests-on \"1\"
define  kit.beams.beam :kind part :envelope ? ? ?
define  kit.beams.float :kind part :envelope ? ? ?
define  kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load
define  kit.beams.beam.socket :kind interface :offers face :on bottom :crosses load
connect kit.beams.beam.socket :to kit.hulls.hull.seat :as seat
connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top
require kit.beams.float :locked-to kit.hulls.hull :when sailing
limit   kit.external-envelope.width :at-most ? mm :when folded :rests-on \"1.1\"
";

/// The kit's V&S: the generic section, then the raft's.
const KIT_VS: &str = "# The kit: vision and scope

## 1. The kit

### 1.1 Limits

## 2. The raft

### 2.1 Its sizes
";

/// A design made from the kit, its figures given; it turns its float when folding.
const RAFT: &str = "define  raft :kind product :domain \"../domains/kit_v1.cad\" :vision-and-scope \"../docs/kit-vs.md\" :rests-on \"2\"
define  raft.sailing :kind state
define  raft.folding :kind state
define  raft.folded :kind state
define  raft.hulls :kind module :provides \"floats and carries the crew\" :rests-on \"1\"
define  raft.hulls.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define  raft.beams :kind module :provides \"holds the float at its width\" :rests-on \"1\"
define  raft.beams.beam :kind part :envelope 400 mm 2400 mm 200 mm
define  raft.beams.float :kind part :envelope 3000 mm 400 mm 400 mm
define  raft.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
define  raft.beams.beam.socket :kind interface :offers face :on bottom :crosses load
connect raft.beams.beam.socket :to raft.hulls.hull.seat :as seat
connect raft.beams.float :to raft.beams.beam :as float-mount :on bottom :from top
connect raft.float-mount :allows turn :about y :when folding
require raft.beams.float :locked-to raft.hulls.hull :when sailing
limit   raft.external-envelope.width :at-most 2400 mm :when folded :rests-on \"1.1\"
";

/// A design made from the kit's second version that leaves the beams out
/// and adds a rig.
const BOAT: &str = "define  boat :kind product :domain \"../domains/kit_v2.cad\"
define  boat.sailing :kind state
define  boat.folding :kind state
define  boat.folded :kind state
define  boat.hulls :kind module :provides \"floats and carries the crew\"
define  boat.hulls.hull :kind part :envelope 6000 mm 1200 mm 800 mm
define  boat.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
define  boat.rig :kind module :provides \"drives the hull by wind\"
define  boat.rig.mast :kind part :envelope 200 mm 200 mm 7000 mm
connect boat.rig.mast :to boat.hulls.hull :as mast-step :on top :from bottom
limit   boat.external-envelope.width :at-most 2500 mm :when folded
";

/// The scratch project: the kit in two versions, its V&S, and three designs
/// (one on v1, two on v2, two sharing the root name `raft`), and a drawn
/// part that is no brief.
fn kit_project(name: &str) -> PathBuf {
    let dir = project(name, &[".git"]);
    for d in ["domains", "briefs", "docs"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let v2 = KIT
        .replacen(
            "define  kit.beams.float :kind part :envelope ? ? ?",
            "define  kit.hulls.float :kind part :envelope ? ? ?",
            1,
        )
        .replace("kit.beams.float :to", "kit.hulls.float :to")
        .replace("require kit.beams.float", "require kit.hulls.float");
    for (file, text) in [
        ("domains/kit_v1.cad", KIT.to_owned()),
        ("domains/kit_v2.cad", v2),
        ("docs/kit-vs.md", KIT_VS.to_owned()),
        ("briefs/raft.cad", RAFT.to_owned()),
        ("briefs/boat.cad", BOAT.to_owned()),
        (
            "briefs/raft-b.cad",
            RAFT.replace("kit_v1.cad", "kit_v2.cad"),
        ),
    ] {
        std::fs::write(dir.join(file), text).unwrap();
    }
    dir
}

/// Every file under `dir`, by its path from it, sorted: what the server
/// must leave as it found it.
fn files(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                let rel = p.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
                out.push((rel, std::fs::read(&p).unwrap()));
            }
        }
    }
    out.sort();
    out
}

#[tokio::test]
async fn domain_gives_its_nouns_and_the_designs_made_from_it() {
    let dir = kit_project("domain-designs");
    let before = files(&dir);
    let mut c = Client::start().await;
    let v1 = dir
        .join("domains/kit_v1.cad")
        .to_string_lossy()
        .into_owned();
    let r = c.call("domain", json!({ "path": v1 })).await;
    eprintln!("domain v1:\n{}", serde_json::to_string_pretty(&r).unwrap());
    assert_eq!(r["domain"], "kit", "{r}");
    assert_eq!(r["file"], "domains/kit_v1.cad", "{r}");
    let nouns = r["nouns"].as_str().unwrap();
    for said in [
        "modules\n  hulls  provides \"floats and carries the crew\"\n",
        "tree\n  kit  domain\n",
        "        seat  interface, offers face, on its top at ? ?, crosses load\n",
        "measures and limits\n  kit.external-envelope.width  the box round every instance, across y\n    at most ? mm when folded: each design gives it\n",
        "connections\n  fixed       kit.seat, ",
        "  met               require kit.beams.float :locked-to kit.hulls.hull :when sailing",
        "rests on\n",
        "  line 5  kit.hulls: 1\n",
        "  line 6  kit.hulls.hull: nothing said\n",
        "  line 15  kit.external-envelope.width: 1.1\n",
    ] {
        assert!(nouns.contains(said), "{said}\n---\n{nouns}");
    }
    let designs = r["designs"].as_str().unwrap();
    assert!(
        designs.starts_with("designs  3 made from it in the project\n  boat  briefs/boat.cad, on ../domains/kit_v2.cad: outline; "),
        "{designs}"
    );
    assert!(
        designs.contains("\n  raft  briefs/raft.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 1 departs\n"),
        "{designs}"
    );
    assert!(
        designs.contains("\n  raft  briefs/raft-b.cad, on ../domains/kit_v2.cad: outline; "),
        "{designs}"
    );
    assert!(
        designs.ends_with("ambiguous  raft: briefs/raft-b.cad and briefs/raft.cad name the same root; neither is chosen\n"),
        "{designs}"
    );
    assert!(r["start"].is_null(), "{r}");
    // asked of the second version, the same designs: each names its own version
    let v2 = dir
        .join("domains/kit_v2.cad")
        .to_string_lossy()
        .into_owned();
    let r2 = c.call("domain", json!({ "path": v2 })).await;
    assert_eq!(r2["designs"], r["designs"], "{r2}");
    // a design is no domain
    let raft = dir.join("briefs/raft.cad").to_string_lossy().into_owned();
    let e = c.call_error("domain", json!({ "path": raft })).await;
    assert!(
        e["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("is no domain")),
        "{e}"
    );
    // the server wrote nothing
    assert_eq!(files(&dir), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn domain_with_start_gives_a_new_designs_text_that_checks_as_a_design() {
    let dir = kit_project("domain-start");
    let before = files(&dir);
    let mut c = Client::start().await;
    let v1 = dir
        .join("domains/kit_v1.cad")
        .to_string_lossy()
        .into_owned();
    let r = c
        .call("domain", json!({ "path": v1, "start": "skiff" }))
        .await;
    eprintln!(
        "domain v1, start skiff:\n{}",
        serde_json::to_string_pretty(&r).unwrap()
    );
    assert_eq!(r["start"]["file"], "briefs/skiff.cad", "{r}");
    let text = r["start"]["text"].as_str().unwrap();
    assert!(
        text.starts_with(
            "define skiff :kind product :domain \"../domains/kit_v1.cad\" :vision-and-scope \"../docs/kit-vs.md\"\n"
        ),
        "{text}"
    );
    for said in [
        "define skiff.hulls :kind module :provides \"floats and carries the crew\" :rests-on \"1\"\n",
        "define skiff.hulls.hull :kind part :envelope ? ? ?\n",
        "connect skiff.beams.float :to skiff.beams.beam :as float-mount :on bottom :from top\n",
        "limit skiff.external-envelope.width :at-most ? mm :when folded :rests-on \"1.1\"\n",
    ] {
        assert!(text.contains(said), "{said}\n---\n{text}");
    }
    assert!(!text.contains("kit."), "{text}");
    // the server wrote nothing; the caller writes the file, and it checks
    assert_eq!(files(&dir), before);
    let skiff = dir.join("briefs/skiff.cad");
    std::fs::write(&skiff, text).unwrap();
    let r = c
        .call("check", json!({ "path": skiff.to_string_lossy() }))
        .await;
    assert_eq!(r["ok"], true, "{r}");
    let report = r["brief"].as_str().unwrap();
    assert!(
        report
            .contains("\ndomain  kit (../domains/kit_v1.cad): every kind here; nothing departs\n"),
        "{report}"
    );
    // a fourth design now listed
    let r = c.call("domain", json!({ "path": v1 })).await;
    assert!(
        r["designs"]
            .as_str()
            .unwrap()
            .starts_with("designs  4 made from it in the project\n"),
        "{r}"
    );
    // a name that is no name is refused
    let e = c
        .call_error("domain", json!({ "path": v1, "start": "Skiff 2" }))
        .await;
    assert!(
        e["error"].is_object() || e["result"]["isError"] == json!(true),
        "{e}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// `conduct` lists the project's domains, by name and file, the latest
/// version marked (cad-core-081): the project a path has fixed
/// (cad-core-089: before one has, the build's repository's).
#[tokio::test]
async fn conduct_lists_the_projects_domains() {
    let dir = kit_project("conduct-domains");
    std::fs::write(dir.join("domains/notes.cad"), SMALL_BRIEF).unwrap();
    std::fs::write(
        dir.join("domains/bad_v1.cad"),
        "define  bad :kind domain\ndefine  bad.x :kind nonesuch\n",
    )
    .unwrap();
    let mut c = Client::start_in(dir.clone()).await;
    let first = dir.join("first.cad").to_string_lossy().into_owned();
    assert_eq!(c.call("check", json!({ "path": first })).await["ok"], true);
    let said = c.call_text("conduct", json!({})).await;
    eprintln!(
        "conduct, its domains:\n{}",
        said.rsplit("\n\n").next().unwrap()
    );
    assert!(
        said.ends_with(&format!(
            "\n\nDOMAINS IN THE PROJECT A PATH HAS FIXED, {}\n  bad  domains/bad_v1.cad, the latest, refused: check it by itself\n  kit  domains/kit_v1.cad\n  kit  domains/kit_v2.cad, the latest\n",
            dir.display()
        )),
        "{said}"
    );
    // none, where domains/ holds no domain
    let bare = project("conduct-none", &[".git"]);
    let mut c = Client::start_in(bare.clone()).await;
    let first = bare.join("first.cad").to_string_lossy().into_owned();
    assert_eq!(c.call("check", json!({ "path": first })).await["ok"], true);
    let said = c.call_text("conduct", json!({})).await;
    assert!(
        said.ends_with(&format!(
            "\n\nDOMAINS IN THE PROJECT A PATH HAS FIXED, {}\n  none: no file under domains/ says `:kind domain`\n",
            bare.display()
        )),
        "{said}"
    );
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&bare);
}

/// `conduct` called first, before any path has fixed the project, lists the
/// domains of the repository the server was built from, and says which it
/// is listing (cad-core-089; the dispatch's finding 3): the server started
/// in a directory that is not the project, the build's repository a scratch
/// one. Once a path has fixed the project, that project's, as before.
#[tokio::test]
async fn conduct_called_first_lists_the_domains_of_the_repository_it_was_built_from() {
    let built = kit_project("conduct-built");
    let elsewhere =
        std::env::temp_dir().join(format!("cad-mcp-conduct-cwd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&elsewhere);
    std::fs::create_dir_all(&elsewhere).unwrap();
    let before = files(&built);
    let mut c =
        Client::serving(CadServer::with_cwd(elsewhere.clone()).built_in(built.clone())).await;
    let said = c.call_text("conduct", json!({})).await;
    let listed = said.rsplit("\n\n").next().unwrap();
    eprintln!("conduct, called first:\n{listed}");
    assert_eq!(
        listed,
        format!(
            "DOMAINS IN THE REPOSITORY THIS SERVER WAS BUILT FROM, {} (no path has fixed the project yet)\n  kit  domains/kit_v1.cad\n  kit  domains/kit_v2.cad, the latest\n",
            built.display()
        ),
        "{said}"
    );
    // a path fixes the project: its domains, as before
    let other = project("conduct-fixed", &[".git"]);
    std::fs::create_dir_all(other.join("domains")).unwrap();
    std::fs::write(
        other.join("domains/skiff_v1.cad"),
        KIT.replace("kit", "skiff"),
    )
    .unwrap();
    let first = other.join("first.cad").to_string_lossy().into_owned();
    let r = c.call("check", json!({ "path": first })).await;
    assert_eq!(r["ok"], true, "{r}");
    let said = c.call_text("conduct", json!({})).await;
    assert!(
        said.ends_with(&format!(
            "\n\nDOMAINS IN THE PROJECT A PATH HAS FIXED, {}\n  skiff  domains/skiff_v1.cad, the latest\n",
            other.display()
        )),
        "{said}"
    );
    assert_eq!(files(&built), before, "conduct writes nothing");
    let _ = std::fs::remove_dir_all(&built);
    let _ = std::fs::remove_dir_all(&other);
    let _ = std::fs::remove_dir_all(&elsewhere);
}

/// `conduct` says in every case which project's domains it lists
/// (cad-core-091, rulings on cad-core-089 open question 2): where no path has
/// fixed the project and the repository the server was built from is not on
/// this disk, it finds no project and lists none, and says so; it does not
/// list the working directory's domains as a project's.
#[tokio::test]
async fn conduct_with_no_project_found_says_so_and_lists_none() {
    let gone = std::env::temp_dir().join(format!("cad-mcp-conduct-gone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&gone);
    // the working directory holds a domains/ of its own, not a project's
    let elsewhere =
        std::env::temp_dir().join(format!("cad-mcp-conduct-none-cwd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&elsewhere);
    std::fs::create_dir_all(elsewhere.join("domains")).unwrap();
    std::fs::write(elsewhere.join("domains/kit_v1.cad"), KIT).unwrap();
    let mut c = Client::serving(CadServer::with_cwd(elsewhere.clone()).built_in(gone)).await;
    let said = c.call_text("conduct", json!({})).await;
    let listed = said.rsplit("\n\n").next().unwrap();
    eprintln!("conduct, no project:\n{listed}");
    assert_eq!(
        listed,
        "NO PROJECT FOUND: no path has fixed the project, and the repository this server was built from is not on this disk; no domains listed\n",
        "{said}"
    );
    let _ = std::fs::remove_dir_all(&elsewhere);
}

/// A design whose domain has a later version beside it says so in its
/// report (cad-core-080, cad-core-081); one naming the latest does not.
#[tokio::test]
async fn check_says_a_later_version_of_the_designs_domain_is_beside_it() {
    let dir = kit_project("check-later");
    let mut c = Client::start().await;
    let raft = dir.join("briefs/raft.cad").to_string_lossy().into_owned();
    let r = c.call("check", json!({ "path": raft })).await;
    let report = r["brief"].as_str().unwrap();
    assert!(
        report.contains(
            "\ndomain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs\n  a later version of its domain is beside it: ../domains/kit_v2.cad\n"
        ),
        "{report}"
    );
    let raft_b = dir.join("briefs/raft-b.cad").to_string_lossy().into_owned();
    let r = c.call("check", json!({ "path": raft_b })).await;
    let report = r["brief"].as_str().unwrap();
    assert!(!report.contains("a later version"), "{report}");
    // and against it, the delta's closing line names it as the design would
    let v2 = dir
        .join("domains/kit_v2.cad")
        .to_string_lossy()
        .into_owned();
    let r = c
        .call("check", json!({ "path": raft, "against": v2 }))
        .await;
    assert!(
        r["list"]
            .as_str()
            .unwrap()
            .ends_with("only then does the design name ../domains/kit_v2.cad\n"),
        "{r}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// cad-core-085, slice 2 (rulings on cad-core-081, open questions 1 and 2):
// the `domain` tool asked of a version that is not the latest says a later
// one is beside it, and marks each design naming an older version than the
// latest; `start` given a name a design of the domain already has is
// refused, naming the design and its file.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn domain_asked_of_an_older_version_says_a_later_one_is_beside_it() {
    let dir = kit_project("domain-later");
    let before = files(&dir);
    let mut c = Client::start().await;
    let at = |f: &str| dir.join(f).to_string_lossy().into_owned();
    let r = c
        .call("domain", json!({ "path": at("domains/kit_v1.cad") }))
        .await;
    eprintln!("domain v1:\n{}", serde_json::to_string_pretty(&r).unwrap());
    assert_eq!(
        r["later"], "a later version of this domain is beside it: domains/kit_v2.cad",
        "{r}"
    );
    // each design naming an older version than the latest is marked
    let designs = r["designs"].as_str().unwrap();
    assert!(
        designs.contains(
            "\n  raft  briefs/raft.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 1 departs\n    older  it names an older version of its domain; the latest is ../domains/kit_v2.cad\n"
        ),
        "{designs}"
    );
    assert_eq!(designs.matches("    older  ").count(), 1, "{designs}");
    // asked of the latest, nothing is said of a later one; the designs the same
    let r2 = c
        .call("domain", json!({ "path": at("domains/kit_v2.cad") }))
        .await;
    assert!(r2["later"].is_null(), "{r2}");
    assert_eq!(r2["designs"], r["designs"], "{r2}");
    assert_eq!(files(&dir), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn start_given_a_name_a_design_already_has_is_refused() {
    let dir = kit_project("domain-start-taken");
    let before = files(&dir);
    let mut c = Client::start().await;
    let v1 = dir
        .join("domains/kit_v1.cad")
        .to_string_lossy()
        .into_owned();
    let e = c
        .call_error("domain", json!({ "path": v1, "start": "boat" }))
        .await;
    eprintln!("start boat:\n{e}");
    let message = e["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains(
            "start boat: refused\n  `boat` is a design of this domain already: briefs/boat.cad\n"
        ),
        "{e}"
    );
    // two designs of the name: both named
    let e = c
        .call_error("domain", json!({ "path": v1, "start": "raft" }))
        .await;
    let message = e["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains(
            "`raft` is a design of this domain already: briefs/raft-b.cad and briefs/raft.cad\n"
        ),
        "{e}"
    );
    // a name no design has is started as before
    let r = c
        .call("domain", json!({ "path": v1, "start": "skiff" }))
        .await;
    assert_eq!(r["start"]["file"], "briefs/skiff.cad", "{r}");
    assert_eq!(files(&dir), before);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `check` asked rests_on of a domain names the designs whose own part of
/// the V&S the section is (cad-core-085; rulings on cad-core-081, open
/// question 4): the raft names §2 as its own, in either version.
#[tokio::test]
async fn rests_on_asked_of_a_domain_names_the_designs_whose_own_part_it_is() {
    let dir = kit_project("domain-rests-on");
    let before = files(&dir);
    let mut c = Client::start().await;
    let v1 = dir
        .join("domains/kit_v1.cad")
        .to_string_lossy()
        .into_owned();
    let r = c
        .call("check", json!({ "path": v1, "rests_on": "2.1" }))
        .await;
    let list = r["list"].as_str().unwrap();
    assert_eq!(
        list,
        "resting on 2.1\n  none\nmodules whose capability rests on 2.1\n  none\n\
whose own part  raft  briefs/raft-b.cad: its product's line (line 1) names 2 as its own (:rests-on); each statement naming no section rests on it\n\
whose own part  raft  briefs/raft.cad: its product's line (line 1) names 2 as its own (:rests-on); each statement naming no section rests on it\n",
        "{r}"
    );
    let r = c
        .call("check", json!({ "path": v1, "rests_on": "1" }))
        .await;
    assert!(
        !r["list"].as_str().unwrap().contains("whose own part"),
        "{r}"
    );
    assert_eq!(files(&dir), before);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `conduct` serves the paragraph on the V&S word for word (cad-core-085;
/// the owner's lines of 2026-12-16 09:34 and 10:19 to 10:25), between the
/// paragraph on the build and the paragraph on domains.
#[tokio::test]
async fn conduct_says_the_shape_a_products_vs_takes() {
    let built = project("conduct-vs", &[".git"]);
    let mut c = Client::serving(
        CadServer::with_cwd(std::env::current_dir().unwrap()).built_in(built.clone()),
    )
    .await;
    let said = c.call_text("conduct", json!({})).await;
    let para = "THE V&S. A product's V&S is the designer's document; never change a\nfigure in it. It is in three parts: the kind (what it is and must do,\nthen how it breaks down, interfaces first, with no figures); the\ndesigns (each its mission, limits and sizes, what it adds and what it\nleaves out, with what several designs choose alike said once between\nthe kind and the designs); and working material. The domain states the\nneed; a design chooses how to meet it: a proa needs a beam joining its\nhulls, and that the beam folds is a design's choice. A domain does not\nprescribe: a design may leave something out, be silent on it, or add\nwhat it likes, and still be one of the kind. A statement rests on the\npassage that holds the sentence it answers, on the kind for the need\nand on the design for the choice, and may rest on both. Asked to\nrestructure a V&S, move whole paragraphs, add no word, make it a\nversion of its own, and show that nothing was lost.\n";
    assert!(
        said.contains(&format!(
            "says.\n\n{para}\nDOMAINS. A domain is the template"
        )),
        "{said}"
    );
    assert_eq!(said.matches("THE V&S. ").count(), 1, "{said}");
    let _ = std::fs::remove_dir_all(&built);
}

/// A domain whose beam capability has two variations, `fixed` and
/// `folding`, the folding beam with two positions (cad-core-091's kit).
const VARIED: &str = "define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides \"floats the crew\"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.beam :kind module :provides \"joins the float to the hull\"
define kit.beam.beam :kind assembly
connect kit.beam.beam :to kit.hull.hull :as beam-root
define kit.beam.beam.fixed :kind alternative
define kit.beam.beam.fixed.bar :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.beam.fixed.bar :on back :from front
define kit.beam.beam.folding :kind alternative
define kit.beam.beam.folding.deployed :kind state
define kit.beam.beam.folding.folded :kind state
define kit.beam.beam.folding.inner :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.beam.folding.inner :on back :from front
limit kit.external-envelope.width :at-most ? mm :when folded
";

/// The `domain` tool on a domain with variations (cad-core-092): its nouns
/// name each capability's variations and their positions, which variation
/// is each design's to choose, not an open question; a design that chose
/// the fixed beam counts nothing of the folding beam; the start text has
/// every variation, none chosen; and the tool's description says so.
#[tokio::test]
async fn domain_names_a_capabilitys_variations_and_counts_a_design_by_its_choice() {
    let dir = project("domain-variations", &[".git"]);
    for d in ["domains", "briefs"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    let design = VARIED
        .replace("kit.", "skiff.")
        .replacen(
            "define kit :kind domain",
            "define skiff :kind product :domain \"../domains/kit_v1.cad\"",
            1,
        )
        .lines()
        .filter(|l| !l.contains("folding") && !l.contains(":when folded"))
        .map(|l| format!("{l}\n"))
        .collect::<String>()
        + "choose skiff.beam.beam.fixed :because \"it is simplest\"\n";
    std::fs::write(dir.join("domains/kit_v1.cad"), VARIED).unwrap();
    std::fs::write(dir.join("briefs/skiff.cad"), design).unwrap();
    let mut c = Client::start().await;
    let path = dir
        .join("domains/kit_v1.cad")
        .to_string_lossy()
        .into_owned();
    let r = c
        .call("domain", json!({ "path": path, "start": "dory" }))
        .await;
    let nouns = r["nouns"].as_str().unwrap();
    for said in [
        "variations\n  kit.beam.beam, of beam: each design chooses one\n    fixed  no positions\n    folding  positions deployed, folded\nrests on\n",
        "  `kit.beam.beam`: which variation, each design chooses it (kit.beam.beam.fixed; kit.beam.beam.folding)\n",
        "open questions\n  none\n",
    ] {
        assert!(nouns.contains(said), "{said}\n---\n{nouns}");
    }
    let designs = r["designs"].as_str().unwrap();
    assert!(
        designs.contains(
            "  skiff  briefs/skiff.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 0 depart\n"
        ),
        "{designs}"
    );
    let start = r["start"]["text"].as_str().unwrap_or_default();
    assert!(
        start.contains("define dory.beam.beam.folding.folded :kind state\n")
            && !start.contains("choose"),
        "{r}"
    );
    let tools = c.request("tools/list", json!({})).await;
    let d = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "domain")
        .and_then(|t| t["description"].as_str())
        .unwrap()
        .to_owned();
    for said in [
        "under `variations`",
        "each design chooses it",
        "judged each alone",
        "compared with the variations it takes",
        "every variation, none chosen",
    ] {
        assert!(d.contains(said), "{said}\n---\n{d}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The beam's variations directly under its capability (cad-core-095; the
/// form of receipt cad-core-093, answer 5): the kit of `VARIED` with
/// `kit.beam.beam` gone.
const VARIED_UNDER_MODULE: &str = "define kit :kind domain
define kit.sailing :kind state
define kit.hull :kind module :provides \"floats the crew\"
define kit.hull.hull :kind part :envelope ? ? ?
define kit.beam :kind module :provides \"joins the float to the hull\"
connect kit.beam :to kit.hull.hull :as beam-root
define kit.beam.fixed :kind alternative
define kit.beam.fixed.bar :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.fixed.bar :on back :from front
define kit.beam.folding :kind alternative
define kit.beam.folding.deployed :kind state
define kit.beam.folding.folded :kind state
define kit.beam.folding.inner :kind part :envelope ? ? ?
connect kit.beam-root :carried-by kit.beam.folding.inner :on back :from front
limit kit.external-envelope.width :at-most ? mm :when folded
";

/// The `domain` tool on a domain whose variations sit under the capability:
/// its nouns name them under the capability's own path, and which is each
/// design's to choose.
#[tokio::test]
async fn domain_names_the_variations_under_a_capability_by_its_own_path() {
    let dir = project("domain-capability-variations", &[".git"]);
    std::fs::create_dir_all(dir.join("domains")).unwrap();
    std::fs::write(dir.join("domains/kit_v1.cad"), VARIED_UNDER_MODULE).unwrap();
    let mut c = Client::start().await;
    let path = dir
        .join("domains/kit_v1.cad")
        .to_string_lossy()
        .into_owned();
    let r = c.call("domain", json!({ "path": path })).await;
    let nouns = r["nouns"].as_str().unwrap();
    for said in [
        "variations\n  kit.beam: each design chooses one\n    fixed  no positions\n    folding  positions deployed, folded\nrests on\n",
        "  `kit.beam`: which variation, each design chooses it (kit.beam.fixed; kit.beam.folding)\n",
        "open questions\n  none\n",
    ] {
        assert!(nouns.contains(said), "{said}\n---\n{nouns}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
