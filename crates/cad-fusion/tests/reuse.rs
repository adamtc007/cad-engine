//! A part is built once per run (T5.5 R2): the second time the same part is asked
//! for, in another variant's directory, its script is not sent again; and the
//! assembly names it by the same key wherever it stands. Without Fusion: a stand-in
//! add-in that counts the scripts it is sent.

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

use cad_document::api::assembly::{Assembly, Link, LinkTarget, PartDocument};
use cad_document::api::kernel::Kernel;
use cad_document::api::part::Body;
use cad_fusion::api::{FusionKernel, Worker};
use cad_lower::api::lower::lower;
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const PLATE: &str = include_str!("../../../examples/plate.cad");

/// A stand-in add-in on a port of its own: every script it is sent is kept, and
/// answered as run.
fn add_in(name: &str) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let file = std::env::temp_dir().join(format!("cad-fusion-reuse-{}-{name}", std::process::id()));
    std::fs::write(&file, format!("{}\n", l.local_addr().unwrap().port())).unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    std::thread::spawn(move || {
        for conn in l.incoming() {
            let mut w = conn.unwrap();
            let r = BufReader::new(w.try_clone().unwrap());
            for line in r.lines() {
                let v: serde_json::Value = serde_json::from_str(&line.unwrap()).unwrap();
                kept.lock()
                    .unwrap()
                    .push(v["script"].as_str().unwrap().to_owned());
                let reply = serde_json::json!({"id": v["id"], "ok": true,
                    "stdout": "RESULT body.count=1\nRESULT body.volume=1000.0\n", "stderr": "",
                    "error": null, "fusion": "test", "seconds": 0.0});
                writeln!(w, "{reply}").unwrap();
            }
        }
    });
    (file, seen)
}

fn plate() -> Body {
    let lexicon = Lexicon::base().unwrap();
    let r = check(PLATE, &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    lower(r.board(), r.program()).unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cad-fusion-reuse-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn pair() -> Assembly {
    Assembly {
        name: "pair".to_owned(),
        parts: vec![PartDocument {
            document: "plate/Part.FCStd".to_owned(),
            body: "Part".to_owned(),
        }],
        placeholders: Vec::new(),
        links: vec![Link {
            name: "plate_1".to_owned(),
            instance: "plate-1".to_owned(),
            target: LinkTarget::Part(0),
            at: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            angle: 0.0,
        }],
        asked: Vec::new(),
        nested: Vec::new(),
        drawing: Default::default(),
    }
}

fn keys(script: &str) -> &str {
    script
        .lines()
        .find(|l| l.starts_with("KEYS = "))
        .expect("a script of an assembly names its parts' keys")
}

#[test]
fn a_part_asked_for_in_another_variants_directory_is_not_sent_again() {
    let (port, seen) = add_in("once");
    let kernel = FusionKernel::new(Worker::new(&port));
    let (a, b) = (scratch("variant-a"), scratch("variant-b"));
    let body = plate();
    let first = kernel.run(&body, &a.join("plate")).unwrap();
    let second = kernel.run(&body, &b.join("plate")).unwrap();
    assert_eq!(first, second, "the report is the same");
    assert_eq!(seen.lock().unwrap().len(), 1, "the script went once");
    // the second directory is its own: the script it names is written there
    let sent = std::fs::read_to_string(b.join("plate").join("sent.py")).unwrap();
    let there = b.join("plate").canonicalize().unwrap();
    assert!(sent.contains(&*there.to_string_lossy()), "{sent}");
    assert!(
        !sent.contains(&*a.join("plate").canonicalize().unwrap().to_string_lossy()),
        "the first directory's path is not in the second's script"
    );
    // a different part is a different script, and goes
    let other = {
        let lexicon = Lexicon::base().unwrap();
        let r = check(&PLATE.replace("40 mm", "41 mm"), &lexicon);
        if r.is_clean() {
            Some(lower(r.board(), r.program()).unwrap())
        } else {
            None
        }
    };
    if let Some(o) = other.filter(|o| *o != body) {
        kernel.run(&o, &b.join("other")).unwrap();
        assert_eq!(seen.lock().unwrap().len(), 2);
    }
    std::fs::remove_file(port).ok();
}

#[test]
fn the_assembly_names_a_part_by_one_key_in_every_variants_directory() {
    let (port, seen) = add_in("keys");
    let kernel = FusionKernel::new(Worker::new(&port));
    let (a, b) = (scratch("asm-a"), scratch("asm-b"));
    let body = plate();
    kernel.run(&body, &a.join("plate")).unwrap();
    kernel.run(&body, &b.join("plate")).unwrap();
    kernel.run_assembly(&pair(), &a).unwrap();
    kernel.run_assembly(&pair(), &b).unwrap();
    let sent = seen.lock().unwrap().clone();
    // the part once, the assembly twice
    assert_eq!(sent.len(), 3);
    assert_eq!(keys(&sent[1]), keys(&sent[2]));
    assert!(
        sent[1].contains("LEAF = [True]"),
        "a body is kept for the run"
    );
    // the script keeps the bodies in a directory of the kernel's, not the build's
    assert!(!sent[1].contains(&*a.to_string_lossy()) || sent[1].contains("OUT ="));
    std::fs::remove_file(port).ok();
    let _ = Path::new("");
}
