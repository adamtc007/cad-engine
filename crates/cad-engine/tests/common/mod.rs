//! What "the same document" means (V&S, Substrate change detection): a
//! .FCStd's entries compared one by one, with what FreeCAD makes up afresh on
//! every run taken out. Shared by the drawings' byte-stability tests.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// The entries of a .FCStd (a zip), by name, read with the system's `unzip`.
fn entries(fcstd: &Path) -> BTreeMap<String, Vec<u8>> {
    let list = Command::new("unzip")
        .arg("-Z1")
        .arg(fcstd)
        .output()
        .expect("unzip lists the document");
    String::from_utf8_lossy(&list.stdout)
        .lines()
        .map(|name| {
            let body = Command::new("unzip")
                .arg("-p")
                .arg(fcstd)
                .arg(name)
                .output()
                .expect("unzip reads an entry");
            (name.to_owned(), body.stdout)
        })
        .collect()
}

/// The ids of the document's objects, in the order the document lists them.
fn object_ids(document: &str) -> Vec<u64> {
    document
        .lines()
        .filter(|l| l.trim_start().starts_with("<Object type="))
        .filter_map(|l| {
            let at = l.find(" id=\"")? + 5;
            l[at..].split('"').next()?.parse().ok()
        })
        .collect()
}

/// Replace what FreeCAD makes up afresh on every run, and nothing else:
///
/// * the timestamps, `CreationDate` and `LastModifiedDate`;
/// * the document's `Uid`, a random UUID;
/// * the object ids: a process starts its counter at a random number (probed:
///   three runs of one script gave 702, 3069 and 80), and the ids reach the
///   element map's tags (`:H<hex id>`, `:H-<hex id>`), its numbered lines
///   (the fourth field) and the `id="…"` of each object (on its `<Object>`
///   lines, never a sketch geometry's `id`). Each becomes its
///   object's place in the document, so a changed reference still shows;
/// * the width a nested tag carries after it (`:H<id>:<width>`), which counts
///   the hex digits of the ids nested inside and so moves with them: it is
///   renumbered with the id (cad-ref-007 ruling 1), written `:H#k:#`.
fn normalise(name: &str, bytes: &[u8], ids: &[u64]) -> String {
    let mut text = String::from_utf8_lossy(bytes).into_owned();
    if name == "Document.xml" {
        let mut out = String::with_capacity(text.len());
        let mut stamp = false;
        for line in text.lines() {
            let l = line.trim_start();
            if l.starts_with("<Property name=\"CreationDate\"")
                || l.starts_with("<Property name=\"LastModifiedDate\"")
            {
                stamp = true;
            } else if stamp && l.starts_with("<String value=") {
                out.push_str("<String value=\"(timestamp)\"/>\n");
                stamp = false;
                continue;
            }
            if l.starts_with("<Uuid value=") {
                out.push_str("<Uuid value=\"(uid)\"/>\n");
                continue;
            }
            // a link to another document carries that document's last
            // modification time (T3.1: `<XLink file=… stamp="…" …/>`)
            if l.starts_with("<XLink ")
                && let Some(at) = line.find(" stamp=\"")
                && let Some(len) = line[at + 8..].find('"')
            {
                out.push_str(&line[..at]);
                out.push_str(" stamp=\"(timestamp)\"");
                out.push_str(&line[at + 8 + len + 1..]);
                out.push('\n');
                continue;
            }
            out.push_str(line);
            out.push('\n');
        }
        text = out;
    }
    // an object's id is on its own `<Object …>` lines only: a sketch's
    // geometry is numbered `id="…"` too, from 0, and a process whose counter
    // starts low must not renumber it (seen at T3.2: ids 3 and 4)
    if name == "Document.xml" {
        let mut out = String::with_capacity(text.len());
        for line in text.lines() {
            let mut line = line.to_owned();
            if line.trim_start().starts_with("<Object ") {
                for (k, id) in ids.iter().enumerate() {
                    line = line.replace(&format!(" id=\"{id}\""), &format!(" id=\"#{k}\""));
                }
            }
            out.push_str(&line);
            out.push('\n');
        }
        text = out;
    } else {
        for (k, id) in ids.iter().enumerate() {
            text = text.replace(&format!(" id=\"{id}\""), &format!(" id=\"#{k}\""));
        }
    }
    for (k, id) in ids.iter().enumerate() {
        for sign in ["", "-"] {
            let tag = format!(":H{sign}{id:x}");
            let mut out = String::with_capacity(text.len());
            let mut rest = text.as_str();
            while let Some(at) = rest.find(&tag) {
                let after = &rest[at + tag.len()..];
                out.push_str(&rest[..at]);
                if after.starts_with(|c: char| c.is_ascii_hexdigit()) {
                    out.push_str(&tag);
                    rest = after;
                } else {
                    out.push_str(&format!(":H{sign}#{k}"));
                    // the number after it is hexadecimal (`:7`, `:18`, `:2a`:
                    // a revolve's run to `:9e`, cad-core-002)
                    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
                    rest = match after.strip_prefix(':') {
                        Some(w) if w.starts_with(hex) => {
                            out.push_str(":#");
                            w.trim_start_matches(hex)
                        }
                        _ => after,
                    };
                }
            }
            out.push_str(rest);
            text = out;
        }
    }
    // a numbered element-map line: `count kind n id flag ;names` (fourth
    // field), the id negative for a feature's tool shape (a revolve's, a
    // groove's: `-id`, cad-core-002)
    text.lines()
        .map(|line| {
            let fields: Vec<&str> = line.splitn(6, ' ').collect();
            match fields.as_slice() {
                [a, b, c, id, e, rest]
                    if [a, b, c, e].iter().all(|f| f.parse::<u64>().is_ok())
                        && rest.starts_with(';') =>
                {
                    let (sign, digits) = match id.strip_prefix('-') {
                        Some(d) => ("-", d),
                        None => ("", *id),
                    };
                    let id = digits
                        .parse::<u64>()
                        .ok()
                        .and_then(|n| ids.iter().position(|i| *i == n))
                        .map_or_else(|| (*id).to_owned(), |k| format!("{sign}#{k}"));
                    format!("{a} {b} {c} {id} {e} {rest}\n")
                }
                _ => format!("{line}\n"),
            }
        })
        .collect()
}

pub(crate) fn normalised(fcstd: &Path) -> BTreeMap<String, String> {
    let all = entries(fcstd);
    let document = String::from_utf8_lossy(all.get("Document.xml").expect("Document.xml"));
    let ids = object_ids(&document);
    assert!(!ids.is_empty(), "no objects in the document");
    all.iter()
        .map(|(name, bytes)| (name.clone(), normalise(name, bytes, &ids)))
        .collect()
}
