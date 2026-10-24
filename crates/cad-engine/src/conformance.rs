//! Conformance (V&S "Substrate change detection", the behaviour level; Law
//! 13): the facts a build is recorded by, one key and value each, the same
//! for the runner in the source tree (`examples/conformance.rs`) and for
//! `cad-mcp demo` from a release, which compares a demo's build with the
//! facts packed beside it (cad-core-006 ruling 9).
//!
//! What "the same document" means: a `.FCStd`'s entries compared one by one,
//! with what FreeCAD makes up afresh on every run taken out (the timestamps,
//! the document's `Uid`, the object ids and the widths a nested tag carries
//! after them); a DXF and an SVG byte for byte; a PDF with its writer's dates
//! and ids masked. Each is compared as a digest.

use crate::outcome::{Failure, Outcome, Source, Status};
use cad_board::api::{assembly::PartSource, board::PartId, core::Ops};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// The facts of one build, by key, and how its features went: a *Facts
/// record (AGENTS rule 14).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConformanceFacts {
    pub facts: BTreeMap<String, String>,
    pub predicted: usize,
    pub settled: usize,
    pub contradicted: usize,
}

/// A fact of one example that is not the baseline's: its key, the
/// baseline's value and the build's (either absent where only the other has
/// it). A *Facts record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactDifferenceFacts {
    pub key: String,
    pub baseline: Option<String>,
    pub now: Option<String>,
}

/// A fact about an artefact the GUI renderer draws (an SVG or a PDF): claimed
/// only when the run drew them.
fn is_drawn(key: &str) -> bool {
    key.starts_with("export.") && (key.ends_with(".svg") || key.ends_with(".pdf"))
}

fn status(s: Status) -> &'static str {
    match s {
        Status::Built => "built",
        Status::Partial => "partial",
        Status::Failed => "failed",
    }
}

/// FNV-1a, 64 bits, as hex: a digest to compare, not a seal.
fn digest(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// A PDF with what Qt's writer makes up afresh on every run masked, and
/// nothing else: the creation and modification dates (the info dictionary's
/// and the XMP packet's), the XMP document id and the trailer's `/ID` (both
/// a random UUID). Each value is overwritten in place, its length kept.
fn pdf_normalised(bytes: &[u8]) -> Vec<u8> {
    const FIELDS: [(&[u8], u8); 7] = [
        (b"/CreationDate (", b')'),
        (b"/ModDate (", b')'),
        (b"xmp:CreateDate=\"", b'"'),
        (b"xmp:ModifyDate=\"", b'"'),
        (b"xmp:MetadataDate=\"", b'"'),
        (b"xmpMM:DocumentID=\"", b'"'),
        (b"/ID [", b']'),
    ];
    let mut out = bytes.to_vec();
    for (marker, end) in FIELDS {
        let mut at = 0;
        while let Some(start) = out
            .get(at..)
            .and_then(|rest| rest.windows(marker.len()).position(|w| w == marker))
            .and_then(|i| at.checked_add(i)?.checked_add(marker.len()))
        {
            let stop = out
                .get(start..)
                .and_then(|rest| rest.iter().position(|b| *b == end))
                .and_then(|n| start.checked_add(n))
                .unwrap_or(out.len());
            if let Some(span) = out.get_mut(start..stop) {
                span.fill(b'#');
            }
            at = stop;
        }
    }
    out
}

/// The entries of a `.FCStd` (a zip), by name, read with the system's
/// `unzip`.
fn entries(fcstd: &Path) -> Result<BTreeMap<String, Vec<u8>>, std::io::Error> {
    let list = Command::new("unzip").arg("-Z1").arg(fcstd).output()?;
    let mut out = BTreeMap::new();
    for name in String::from_utf8_lossy(&list.stdout).lines() {
        let body = Command::new("unzip")
            .arg("-p")
            .arg(fcstd)
            .arg(name)
            .output()?;
        out.insert(name.to_owned(), body.stdout);
    }
    Ok(out)
}

/// The ids of the document's objects, in the order the document lists them.
fn object_ids(document: &str) -> Vec<u64> {
    document
        .lines()
        .filter(|l| l.trim_start().starts_with("<Object type="))
        .filter_map(|l| {
            let (_, after) = l.split_once(" id=\"")?;
            after.split('"').next()?.parse().ok()
        })
        .collect()
}

/// `Document.xml` with its timestamps, its `Uid` and a cross-document link's
/// stamp taken out.
fn unstamped(text: &str) -> String {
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
            && let Some((head, after)) = line.split_once(" stamp=\"")
            && let Some((_, tail)) = after.split_once('"')
        {
            out.push_str(head);
            out.push_str(" stamp=\"(timestamp)\"");
            out.push_str(tail);
            out.push('\n');
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The text with each `:H<id>` (and `:H-<id>`) tag of an object id renumbered
/// to the object's place, `:H#k`, and the hex width after it, `:#`.
fn retagged(text: &str, ids: &[u64]) -> String {
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    let mut text = text.to_owned();
    for (k, id) in ids.iter().enumerate() {
        for sign in ["", "-"] {
            let tag = format!(":H{sign}{id:x}");
            let mut out = String::with_capacity(text.len());
            let mut rest = text.as_str();
            while let Some((before, after)) = rest.split_once(tag.as_str()) {
                out.push_str(before);
                if after.starts_with(|c: char| c.is_ascii_hexdigit()) {
                    // a longer id that begins with this one's digits
                    out.push_str(&tag);
                    rest = after;
                } else {
                    out.push_str(&format!(":H{sign}#{k}"));
                    // the number after it is hexadecimal (`:7`, `:18`, `:2a`:
                    // a revolve's run to `:9e`, cad-core-002)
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
    text
}

/// A numbered element-map line, `count kind n id flag ;names`, with its id
/// (the fourth field; negative for a feature's tool shape) renumbered.
fn renumbered_map_line(line: &str, ids: &[u64]) -> String {
    let fields: Vec<&str> = line.splitn(6, ' ').collect();
    match fields.as_slice() {
        [a, b, c, id, e, rest]
            if [a, b, c, e].iter().all(|f| f.parse::<u64>().is_ok()) && rest.starts_with(';') =>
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
}

/// One entry of a document, with what FreeCAD makes up afresh on every run
/// replaced, and nothing else:
///
/// * the timestamps, `CreationDate` and `LastModifiedDate`;
/// * the document's `Uid`, a random UUID;
/// * the object ids: a process starts its counter at a random number, and
///   the ids reach the element map's tags (`:H<hex id>`, `:H-<hex id>`), its
///   numbered lines (the fourth field) and the `id="…"` of each object (on
///   its `<Object>` lines, never a sketch geometry's `id`). Each becomes its
///   object's place in the document, so a changed reference still shows;
/// * the width a nested tag carries after it (`:H<id>:<width>`), renumbered
///   with the id (cad-ref-007 ruling 1), written `:H#k:#`;
/// * in a shape's BREP, every coordinate rounded to 1e-9 (cad-core-003
///   ruling 5): the solver's run-to-run noise is below 1e-15, and a real
///   change of geometry is not.
fn normalise(name: &str, bytes: &[u8], ids: &[u64]) -> String {
    let text = String::from_utf8_lossy(bytes).into_owned();
    let text = if name.ends_with(".brp") {
        rounded_brep(&text)
    } else {
        text
    };
    let mut out = String::with_capacity(text.len());
    if name == "Document.xml" {
        // an object's id is on its own `<Object …>` lines only: a sketch's
        // geometry is numbered `id="…"` too, from 0, and a process whose
        // counter starts low must not renumber it
        for line in unstamped(&text).lines() {
            let mut line = line.to_owned();
            if line.trim_start().starts_with("<Object ") {
                for (k, id) in ids.iter().enumerate() {
                    line = line.replace(&format!(" id=\"{id}\""), &format!(" id=\"#{k}\""));
                }
            }
            out.push_str(&line);
            out.push('\n');
        }
    } else {
        out = text;
        for (k, id) in ids.iter().enumerate() {
            out = out.replace(&format!(" id=\"{id}\""), &format!(" id=\"#{k}\""));
        }
    }
    retagged(&out, ids)
        .lines()
        .map(|line| renumbered_map_line(line, ids))
        .collect()
}

/// A BREP's text with every real number in it rounded to 1e-9 and written
/// one way (no trailing zeros, no `-0`); its integers (the topology's
/// indices and counts) as they are.
fn rounded_brep(text: &str) -> String {
    let real = |t: &str| {
        if !t.contains(['.', 'e', 'E']) {
            return None;
        }
        let v: f64 = t.parse().ok()?;
        let r = (v * 1e9).round() / 1e9;
        let s = format!("{r:.9}");
        let s = s.trim_end_matches('0').trim_end_matches('.');
        Some(if s == "-0" {
            "0".to_owned()
        } else {
            s.to_owned()
        })
    };
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let (body, end) = line.strip_suffix('\n').map_or((line, ""), |b| (b, "\n"));
        let words: Vec<String> = body
            .split(' ')
            .map(|t| real(t).unwrap_or_else(|| t.to_owned()))
            .collect();
        out.push_str(&words.join(" "));
        out.push_str(end);
    }
    out
}

/// A `.FCStd`'s entries by name, each normalised: what two builds of one
/// source must agree on, byte for byte. A document that cannot be read, or
/// holds no objects, is an error.
pub fn normalised_document(fcstd: &Path) -> Result<BTreeMap<String, String>, std::io::Error> {
    let all = entries(fcstd)?;
    let document = all
        .get("Document.xml")
        .map(|d| String::from_utf8_lossy(d).into_owned())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{}: no Document.xml", fcstd.display()),
            )
        })?;
    let ids = object_ids(&document);
    if ids.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{}: no objects in the document", fcstd.display()),
        ));
    }
    Ok(all
        .iter()
        .map(|(name, bytes)| (name.clone(), normalise(name, bytes, &ids)))
        .collect())
}

/// The features' facts: each feature predicted or settled, with its Euler
/// counts; each failure, a contradicted prediction by its feature.
fn feature_facts(o: &Outcome, f: &mut BTreeMap<String, String>) -> (usize, usize, usize) {
    let (mut predicted, mut settled, mut contradicted) = (0usize, 0usize, 0usize);
    for feat in o.features() {
        let e = feat.facts.euler;
        let source = match feat.source {
            Source::Predicted => {
                predicted = predicted.saturating_add(1);
                "predicted"
            }
            Source::Settled => {
                settled = settled.saturating_add(1);
                "settled"
            }
        };
        f.insert(
            format!("feature.{}", feat.label),
            format!(
                "{source} ({},{},{},{},{},{}) solids {}",
                e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus, feat.facts.solids
            ),
        );
    }
    for (i, failure) in o.failures().iter().enumerate() {
        if let Failure::Mismatch {
            feature,
            predicted: was,
            reported,
        } = failure
        {
            contradicted = contradicted.saturating_add(1);
            f.insert(
                format!("contradicted.{feature}"),
                format!("predicted {:?}, the kernel {:?}", was.euler, reported.euler),
            );
        } else {
            f.insert(format!("failure.{i}"), format!("{failure:?}"));
        }
    }
    (predicted, settled, contradicted)
}

/// The body, the liveness ledger, the drawing's dimensions and the
/// interfaces.
fn part_facts(o: &Outcome, f: &mut BTreeMap<String, String>) {
    if let Some(k) = o.kernel() {
        f.insert("body.valid".to_owned(), k.valid.to_string());
        f.insert("body.solids".to_owned(), k.solids.to_string());
        f.insert("body.volume".to_owned(), format!("{:.4}", k.volume));
        let [x, y, z] = k.bbox;
        f.insert("body.bbox".to_owned(), format!("{x:.4},{y:.4},{z:.4}"));
    }
    // the liveness ledger (T4.2): the standings and the steps the kernel
    // settled, never the wall-clock (a fact of the machine, not the build)
    let l = o.liveness();
    f.insert(
        "liveness".to_owned(),
        format!(
            "resolved {} ambiguous {} lost {} pending {} needs-rehearsal {}",
            l.resolved,
            l.ambiguous,
            l.lost,
            l.pending,
            l.needs_rehearsal.len()
        ),
    );
    for (step, why) in &l.needs_rehearsal {
        f.insert(format!("needs-rehearsal.{step}"), why.clone());
    }
    for d in o.dimensions() {
        f.insert(
            format!("dimension.{}", d.name),
            format!("{:?} drawn {:?}", d.measured, d.text),
        );
    }
    for i in o.interfaces() {
        f.insert(format!("interface.{}", i.name), i.resolution.clone());
    }
}

/// An assembly: each instance's link, the whole, and its own ledgers.
fn assembly_facts(o: &Outcome, f: &mut BTreeMap<String, String>) {
    for i in o.instances() {
        f.insert(
            format!("instance.{}", i.name),
            format!(
                "{} {} bbox {:?} volume {:?}",
                i.part,
                i.state,
                i.bbox.map(|b| (b.min, b.max)),
                i.volume
            ),
        );
    }
    if let Some(a) = o.assembly() {
        f.insert(
            "assembly".to_owned(),
            format!(
                "{} instances, volume {:.4}, dof {:?}",
                a.instances, a.volume, a.dof
            ),
        );
        for x in &a.interference {
            f.insert(
                format!("interference.{}.{}", x.a, x.b),
                match x.volume {
                    Some(v) => format!("{v:.4} interferes {}", x.interferes),
                    None => "clear by bounds".to_owned(),
                },
            );
        }
    }
}

/// Every build's kernel calls against its budget, and rehearsal at the
/// choice points: each settled, every fork with its facts.
fn budget_facts(o: &Outcome, f: &mut BTreeMap<String, String>) {
    let b = o.budget();
    f.insert(
        "kernel_budget".to_owned(),
        format!(
            "{}/{} shared {} repeated {}",
            b.used, b.limit, b.shared, b.repeated
        ),
    );
    if let Some(r) = o.rehearsal() {
        f.insert(
            "rehearsal_budget".to_owned(),
            format!("{}/{}", r.budget.0, r.budget.1),
        );
        for c in &r.choices {
            f.insert(
                format!("choice.{}", c.name),
                format!(
                    "{:?} of {:?}, refuted {:?}",
                    c.chosen.and_then(|n| c.alternatives.get(n)),
                    c.alternatives,
                    c.refutations
                ),
            );
        }
        for (n, k) in r.forks.iter().enumerate() {
            f.insert(
                format!("fork.{n}"),
                format!(
                    "{:?} verified {} chosen {} {} refuted {:?} volume {:?} calls {} shared {}",
                    k.alternatives,
                    k.verified,
                    k.chosen,
                    k.tier,
                    k.refutation,
                    k.volume.map(|v| format!("{v:.4}")),
                    k.kernel_calls,
                    k.shared
                ),
            );
        }
    }
}

/// The documents a build wrote in `out`: the part's, or an assembly's own,
/// its placeholders' and its parts' own.
fn documents(o: &Outcome) -> Vec<String> {
    let mut docs: Vec<String> = vec!["Assembly.FCStd".to_owned()];
    let b = o.board();
    for id in b.iter::<PartId>() {
        match b.get(id).map(|p| (p.name(), p.source())) {
            Some((_, PartSource::Made { file, .. })) => {
                let dir: Vec<&str> = file
                    .strip_suffix(".cad")
                    .unwrap_or(file.as_str())
                    .split('/')
                    .map(|c| if c == ".." { "up" } else { c })
                    .collect();
                docs.push(format!("{}/Part.FCStd", dir.join("/")));
            }
            Some((name, PartSource::Tbd { .. })) => {
                docs.push(format!("tbd-{}.FCStd", name.replace('-', "_")));
            }
            None => {}
        }
    }
    docs
}

/// The outputs, as the V&S's "same document": each `.FCStd` entry by entry,
/// normalised; each file written out, byte for byte.
fn output_facts(o: &Outcome, out: &Path, f: &mut BTreeMap<String, String>) {
    if let Ok(doc) = normalised_document(&out.join("Part.FCStd")) {
        for (name, text) in doc {
            f.insert(format!("fcstd.{name}"), digest(text.as_bytes()));
        }
    }
    for path in documents(o) {
        if let Ok(doc) = normalised_document(&out.join(&path)) {
            for (name, text) in doc {
                f.insert(format!("fcstd.{path}.{name}"), digest(text.as_bytes()));
            }
        }
    }
    for e in o.exports() {
        if let Ok(bytes) = std::fs::read(out.join(&e.path)) {
            let bytes = if e.format == "pdf" {
                pdf_normalised(&bytes)
            } else {
                bytes
            };
            f.insert(format!("export.{}", e.path), digest(&bytes));
        }
    }
}

/// The facts a build of an example is recorded by (`out` the directory it
/// was built into): its status; per feature, predicted or settled or
/// contradicted, with its Euler counts; every failure; the body; the
/// liveness ledger; each dimension and interface; an assembly's instances,
/// ledgers and interference; the kernel and rehearsal budgets; the documents
/// normalised and the exports, each as a digest.
pub fn conformance_facts(o: &Outcome, out: &Path) -> ConformanceFacts {
    let mut f = BTreeMap::new();
    f.insert("status".to_owned(), status(o.status()).to_owned());
    let (predicted, settled, contradicted) = feature_facts(o, &mut f);
    part_facts(o, &mut f);
    assembly_facts(o, &mut f);
    budget_facts(o, &mut f);
    output_facts(o, out, &mut f);
    ConformanceFacts {
        facts: f,
        predicted,
        settled,
        contradicted,
    }
}

/// A facts file (`conformance/<version>.facts`): `example`, `key`, `value`,
/// tab-separated, one a line; a line from `#` is a comment.
pub fn read_facts(text: &str) -> BTreeMap<(String, String), String> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut parts = l.splitn(3, '\t');
            Some((
                (parts.next()?.to_owned(), parts.next()?.to_owned()),
                parts.next()?.to_owned(),
            ))
        })
        .collect()
}

/// Every fact of `example` that is not the baseline's, in key order: the
/// build's `facts` against `baseline` (as `read_facts` reads it). With
/// `drawn` false the SVG and PDF digests are claimed by neither side
/// (cad-asm-007 ruling 1).
pub fn differences(
    baseline: &BTreeMap<(String, String), String>,
    example: &str,
    facts: &BTreeMap<String, String>,
    drawn: bool,
) -> Vec<FactDifferenceFacts> {
    let claimed = |k: &String| drawn || !is_drawn(k);
    let was: BTreeMap<&String, &String> = baseline
        .iter()
        .filter(|((e, k), _)| e == example && claimed(k))
        .map(|((_, k), v)| (k, v))
        .collect();
    let now: BTreeMap<&String, &String> = facts.iter().filter(|(k, _)| claimed(k)).collect();
    let keys: std::collections::BTreeSet<&String> = was.keys().chain(now.keys()).copied().collect();
    keys.into_iter()
        .filter_map(|k| {
            let (b, n) = (was.get(k).copied(), now.get(k).copied());
            (b != n).then(|| FactDifferenceFacts {
                key: k.clone(),
                baseline: b.cloned(),
                now: n.cloned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// cad-core-003 ruling 5: a shape's coordinates are rounded to 1e-9
    /// before hashing, so noise far below it is not a change and a change
    /// of geometry is; the topology's integers are untouched.
    #[test]
    fn a_breps_coordinates_are_rounded_to_a_nanometre_before_hashing() {
        let a = "1 0 0 0 1 0\n2 120.00000000000001 -1.7763568394002505e-15 60 1e-07\n";
        let b = "1 0 0 0 1 0\n2 120 0 60.000000000000007 1.0000000000000001e-07\n";
        let moved = "1 0 0 0 1 0\n2 120.000001 0 60 1e-07\n";
        let n = |t: &str| normalise("Part.Shape.brp", t.as_bytes(), &[]);
        assert_eq!(n(a), n(b));
        assert_eq!(n(a), "1 0 0 0 1 0\n2 120 0 60 0.0000001\n");
        assert_ne!(n(a), n(moved));
        // only a shape's BREP: any other entry keeps its numbers as written
        assert_eq!(normalise("Document.xml", a.as_bytes(), &[]), a);
    }

    #[test]
    fn a_pdfs_dates_and_ids_are_masked_in_place() {
        let pdf = b"<< /CreationDate (D:2026) /ID [<ab> <cd>] >> xmp:CreateDate=\"x\"";
        let n = pdf_normalised(pdf);
        assert_eq!(n.len(), pdf.len());
        assert_eq!(
            String::from_utf8(n).unwrap(),
            "<< /CreationDate (######) /ID [#########] >> xmp:CreateDate=\"#\""
        );
    }

    #[test]
    fn an_object_id_is_renumbered_to_its_place_in_tags_and_map_lines() {
        let ids = [702, 703];
        assert_eq!(retagged("a:H2be:7,F b:H-2bf", &ids), "a:H#0:#,F b:H-#1");
        // a longer id that begins with the same digits is left
        assert_eq!(retagged(":H2bef", &ids), ":H2bef");
        assert_eq!(
            renumbered_map_line("1 2 3 -703 0 ;Face1", &ids),
            "1 2 3 -#1 0 ;Face1\n"
        );
    }

    #[test]
    fn the_differences_are_each_side_of_one_example_only() {
        let baseline = read_facts(
            "# head\nplate\tstatus\tbuilt\nplate\texport.p.svg\t1\nother\tstatus\tfailed\n",
        );
        let mut facts = BTreeMap::new();
        facts.insert("status".to_owned(), "built".to_owned());
        facts.insert("body.volume".to_owned(), "1.0000".to_owned());
        let d = differences(&baseline, "plate", &facts, false);
        assert_eq!(
            d,
            [FactDifferenceFacts {
                key: "body.volume".to_owned(),
                baseline: None,
                now: Some("1.0000".to_owned()),
            }]
        );
        assert_eq!(differences(&baseline, "plate", &facts, true).len(), 2);
    }
}
