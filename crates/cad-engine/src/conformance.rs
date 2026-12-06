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

use crate::outcome::{Failure, Outcome, Source, Status, Verdict, VerdictFacts};
use cad_board::api::{assembly::PartSource, board::PartId, core::Ops, ledger::KernelProfile};
use cad_inspect::api::InspectFacts;
use cad_lower::api::lower::object_name;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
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
        Status::Breached => "breached",
        Status::Failed => "failed",
    }
}

/// A verdict as conformance records it: met, not met or not yet testable,
/// the figure and the bound to 1e-3 mm, by how much, or why.
fn verdict_line(v: &VerdictFacts) -> String {
    let mm = |x: Option<f64>| x.map_or_else(|| "?".to_owned(), |x| format!("{x:.3} mm"));
    match v.verdict {
        // a realised instance (cad-core-058): inside its box, or outside it by
        // how far, and where; no figure and no bound of a limit's
        Verdict::Met if v.figure.is_none() && v.bound.is_none() => "met: inside its box".to_owned(),
        // an alternative the brief set aside, drawn (cad-core-059): no figure
        Verdict::NotMet if v.figure.is_none() && v.bound.is_none() && v.by.is_none() => {
            format!("not met: {}", v.reason.as_deref().unwrap_or_default())
        }
        Verdict::NotMet if v.figure.is_none() && v.bound.is_none() => format!(
            "not met, by {}: {}",
            mm(v.by),
            v.reason.as_deref().unwrap_or_default()
        ),
        Verdict::Met => format!("met: {}, bound {}", mm(v.figure), mm(v.bound)),
        Verdict::NotMet => format!(
            "not met: {}, bound {}, by {}",
            mm(v.figure),
            mm(v.bound),
            mm(v.by)
        ),
        Verdict::NotYetTestable => format!(
            "not yet testable: {}",
            v.reason.as_deref().unwrap_or_default()
        ),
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
    // the part's mass at its stated density, T7.3: a part with none has no fact
    if o.assembly().is_none()
        && let Some(m) = o.mass()
    {
        f.insert("body.mass".to_owned(), mass_line(m));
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
        if let Some(t) = &i.thread {
            f.insert(format!("interface.{}.thread", i.name), t.clone());
        }
    }
}

/// A mass and its centre as a fact: kilograms to six places, mm to four.
fn mass_line(m: cad_board::api::assembly::MassFacts) -> String {
    let [x, y, z] = m.centre;
    format!("{:.6} kg at {x:.4},{y:.4},{z:.4}", m.kg)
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
        if let Some(m) = i.mass {
            f.insert(format!("instance.{}.mass", i.name), mass_line(m));
        }
    }
    if let Some(a) = o.assembly() {
        // the mass summed through the instances (T7.3), and what it leaves out
        // (no mass, no line: an assembly of parts that state no density has nothing to leave out)
        if let Some(m) = a.mass {
            f.insert("mass".to_owned(), mass_line(m));
            if !a.massless.is_empty() {
                f.insert("mass.left-out".to_owned(), a.massless.join(" "));
            }
        }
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
            // touching or apart, by the kernel's distance (T6.6)
            if let Some(d) = x.distance {
                f.insert(
                    format!("interference.{}.{}.distance", x.a, x.b),
                    format!("{d:.4} touching {}", x.touching),
                );
            }
        }
        // each travel's ends, and what interferes there (M4, T7.2)
        for t in &a.travel {
            let pairs: Vec<String> = t
                .interferes
                .iter()
                .map(|(x, y)| format!("{x}/{y}"))
                .collect();
            f.insert(
                format!("travel.{}.{}", t.instance, t.at),
                match &t.not_swept {
                    Some(why) => format!("not swept: {why}"),
                    None => format!("interferes [{}]", pairs.join(" ")),
                },
            );
            // the dogs a sleeve engages at this end (the dog row, T7.5b)
            if !t.engaged.is_empty() {
                let rings: Vec<String> =
                    t.engaged.iter().map(|(x, y)| format!("{x}/{y}")).collect();
                f.insert(
                    format!("travel.{}.{}.engaged", t.instance, t.at),
                    format!("[{}]", rings.join(" ")),
                );
            }
            // what the freedom carries, its centre of gravity against the
            // support polygon of the clamped faces (§5.9.2, T7.3)
            if let (Some(m), Some(margin)) = (t.carried, t.support_margin) {
                f.insert(
                    format!("travel.{}.{}.cog", t.instance, t.at),
                    format!(
                        "{} margin {margin:.4} mm {} left out [{}]",
                        mass_line(m),
                        if margin >= 0.0 { "inside" } else { "outside" },
                        t.carried_massless.join(" ")
                    ),
                );
            }
        }
        // each frame `frame-at` named, and each pair's separation and each
        // one's perpendicular distance to the other's axis line (T7.3: the
        // TCP at the axes' intersection, the centre height — numbers)
        let v3 = |v: [f64; 3]| format!("{:.4},{:.4},{:.4}", v[0], v[1], v[2]);
        for fr in &a.frames {
            f.insert(
                format!("frame.{}", fr.name),
                format!(
                    "origin {} normal {} axis {}",
                    v3(fr.origin),
                    v3(fr.normal),
                    v3(fr.axis)
                ),
            );
        }
        for (i, p) in a.frames.iter().enumerate() {
            for q in a.frames.iter().skip(i.saturating_add(1)) {
                let d = sub3(q.origin, p.origin);
                f.insert(
                    format!("frame.{}.{}", p.name, q.name),
                    format!(
                        "apart {:.4} by {}; {} {:.4} off the axis of {}; {} {:.4} off the axis of {}",
                        norm3(d),
                        v3(d),
                        q.name,
                        off_axis(d, p.axis),
                        p.name,
                        p.name,
                        off_axis(d, q.axis),
                        q.name
                    ),
                );
            }
        }
        // each bill table's drawn size on its sheet (cad-core-021 ruling 2)
        for t in &a.tables {
            f.insert(
                format!("table.{}.{}.extent", t.sheet, t.name),
                format!("{:.4},{:.4}", t.extent[0], t.extent[1]),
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
                docs.push(format!("{}/Part.FCStd", part_document_dir(file)));
            }
            Some((name, PartSource::Tbd { .. })) => {
                docs.push(format!("tbd-{}.FCStd", name.replace('-', "_")));
            }
            None => {}
        }
    }
    docs
}

/// What the kernel's report says of a solid, as `inspect_facts` holds a
/// STEP file's reading against it: the tip's counts, its faces' kinds where
/// the report shaped it, its volume.
struct Reported {
    counts: Option<cad_board::api::board::Facts>,
    kinds: Option<Vec<&'static str>>,
    volume: Option<f64>,
}

/// A count of each kind, `cylinder 1, plane 6`.
fn tally<'a>(kinds: impl Iterator<Item = &'a str>) -> String {
    let mut n: BTreeMap<&str, usize> = BTreeMap::new();
    for k in kinds {
        let c = n.entry(k).or_insert(0);
        *c = c.saturating_add(1);
    }
    n.iter()
        .map(|(k, c)| format!("{k} {c}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The STEP the run exported, read by cad-inspect, the kernel-neutral
/// reader (V&S "Snapshot and intent"; T5.2): its counts, face kinds,
/// volume and seams under `key`, and whether they agree with the kernel's
/// own report (`agrees`: `yes`, or `no:` and each fact that differs). A
/// torus or a sphere is `other` beside the report, which names only
/// planes, cylinders and cones.
fn inspected(
    profile: KernelProfile,
    key: &str,
    i: &InspectFacts,
    said: &Reported,
    f: &mut BTreeMap<String, String>,
) {
    let c = i.counts;
    let genus = c.genus.map_or_else(|| "?".to_owned(), |g| g.to_string());
    f.insert(
        format!("{key}.counts"),
        format!(
            "({},{},{},{},{},{genus}) solids {}",
            c.vertices, c.edges, c.faces, c.loops, c.shells, c.solids
        ),
    );
    f.insert(
        format!("{key}.faces"),
        tally(i.faces.iter().map(|x| x.kind.name())),
    );
    f.insert(
        format!("{key}.volume"),
        i.volume.map_or_else(
            || format!("unmeasured: {}", i.unmeasured.clone().unwrap_or_default()),
            |v| format!("{v:.4}"),
        ),
    );
    f.insert(format!("{key}.seams"), i.seams.to_string());
    let mut differ = Vec::new();
    if let Some(k) = said.counts {
        let e = k.euler;
        // a profile without seams leaves them out of the B-rep and the STEP writes
        // them, each a loop fewer and an edge more, a seam ending inside an edge a
        // vertex and an edge more besides (the loop reads that from the geometry)
        let seams = match profile {
            KernelProfile::Occt => 0,
            KernelProfile::Unseamed => i.seams,
        };
        let splits = match profile {
            KernelProfile::Occt => 0,
            KernelProfile::Unseamed => c.vertices.saturating_sub(e.vertices),
        };
        let same = c.vertices == e.vertices.saturating_add(splits)
            && c.edges == e.edges.saturating_add(seams).saturating_add(splits)
            && c.faces == e.faces
            && c.loops.saturating_add(seams) == e.loops
            && c.shells == e.shells
            && c.genus == Some(e.genus)
            && c.solids == k.solids;
        if !same {
            differ.push(format!(
                "counts: the report's ({},{},{},{},{},{}) solids {}",
                e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus, k.solids
            ));
        }
    }
    if let Some(kinds) = &said.kinds {
        let mine = tally(i.faces.iter().map(|x| match x.kind {
            cad_inspect::api::FaceKind::Plane => "plane",
            cad_inspect::api::FaceKind::Cylinder => "cylinder",
            cad_inspect::api::FaceKind::Cone => "cone",
            cad_inspect::api::FaceKind::Torus
            | cad_inspect::api::FaceKind::Sphere
            | cad_inspect::api::FaceKind::Other => "other",
        }));
        let theirs = tally(kinds.iter().copied());
        if mine != theirs {
            differ.push(format!("faces: the report's {theirs}"));
        }
    }
    if let (Some(v), Some(mine)) = (said.volume, i.volume) {
        // the report gives four places
        if (v - mine).abs() > 1e-4 + 1e-9 * v.abs() {
            differ.push(format!("volume: the report's {v:.4}"));
        }
    }
    f.insert(
        format!("{key}.agrees"),
        if differ.is_empty() {
            "yes".to_owned()
        } else {
            format!("no: {}", differ.join("; "))
        },
    );
}

/// A STEP file read by cad-inspect, one solid a step, each by its name
/// (cad-core-010 ruling 1): the tip's (the body's last step) under
/// `key`, with its exact box beside the kernel's (`key.bbox`, ruling 3);
/// each step's under `key.step.<label>`, against the counts the build
/// holds for it. A file not read is `key.refused`; a step it holds no solid
/// of, `key.step.<label>.missing`.
fn inspect_file(
    profile: KernelProfile,
    key: &str,
    step: &Path,
    body: &Reported,
    steps: &[(&str, Reported)],
    f: &mut BTreeMap<String, String>,
) {
    let Ok(text) = std::fs::read_to_string(step) else {
        return;
    };
    let solids = match cad_inspect::api::inspect_solids(&text) {
        Ok(s) => s,
        Err(e) => {
            f.insert(format!("{key}.refused"), e.to_string());
            return;
        }
    };
    // a kernel that writes a file a step (`<step>.step`, one solid) is read by it
    let dir = step.parent().unwrap_or(Path::new("."));
    let own = |label: &str| {
        std::fs::read_to_string(dir.join(format!("{}.step", object_name(label))))
            .ok()
            .and_then(|t| cad_inspect::api::inspect(&t).ok())
    };
    let alone: BTreeMap<&str, InspectFacts> = steps
        .iter()
        .filter_map(|(l, _)| own(l).map(|i| (*l, i)))
        .collect();
    let of = |label: &str| {
        let name = object_name(label);
        solids
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, i)| i)
            .or_else(|| alone.get(label))
    };
    // the tip: the last step's solid; where the build holds no step (it
    // failed), the file's last
    let tip = match steps.last() {
        Some((label, _)) => of(label),
        None => solids.last().map(|(_, i)| i),
    };
    if let Some(i) = tip {
        inspected(profile, key, i, body, f);
        f.insert(
            format!("{key}.bbox"),
            i.bounds.map_or_else(
                || "unmeasured: a curve not boxed exactly".to_owned(),
                |[x0, y0, z0, x1, y1, z1]| {
                    format!(
                        "{:.4},{:.4},{:.4}{}",
                        x1 - x0,
                        y1 - y0,
                        z1 - z0,
                        if i.bulging { " bulging" } else { "" }
                    )
                },
            ),
        );
    }
    for (label, said) in steps {
        let at = format!("{key}.step.{label}");
        match of(label) {
            Some(i) => inspected(profile, &at, i, said, f),
            None => {
                f.insert(format!("{at}.missing"), "no solid of its name".to_owned());
            }
        }
    }
}

/// The face kinds the report shaped a step with, where it did.
fn kinds_of(o: &Outcome, label: &str) -> Option<Vec<&'static str>> {
    use cad_board::api::shape::Surface;
    o.topology.as_ref()?.shape(label).map(|s| {
        s.faces
            .iter()
            .map(|x| match x.surface {
                Surface::Plane { .. } => "plane",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Cone { .. } => "cone",
                Surface::Other => "other",
            })
            .collect()
    })
}

/// Each STEP file the build exported read by cad-inspect: a part's
/// `Part.step` (`inspect.*`), and an assembly's, each made part's in its
/// own directory (`inspect.<dir>.*`), each against what the kernel reported.
fn inspect_facts(
    profile: KernelProfile,
    o: &Outcome,
    out: &Path,
    f: &mut BTreeMap<String, String>,
) {
    let steps: Vec<(&str, Reported)> = o
        .features()
        .iter()
        .map(|x| {
            (
                x.label.as_str(),
                Reported {
                    counts: Some(x.facts),
                    kinds: kinds_of(o, &x.label),
                    volume: None,
                },
            )
        })
        .collect();
    let tip = o.features().last();
    inspect_file(
        profile,
        "inspect",
        &out.join("Part.step"),
        &Reported {
            counts: tip.map(|t| t.facts),
            kinds: tip.and_then(|t| kinds_of(o, &t.label)),
            volume: o.kernel().map(|k| k.volume),
        },
        &steps,
        f,
    );
    let b = o.board();
    for id in b.iter::<PartId>() {
        let Some(p) = b.get(id) else {
            continue;
        };
        let PartSource::Made { file, facts } = p.source() else {
            continue;
        };
        // a sub-assembly's document is an assembly's; its parts are its own
        if facts.as_ref().is_some_and(|x| x.assembly.is_some()) {
            continue;
        }
        let dir = part_document_dir(file);
        let part_steps: Vec<(&str, Reported)> = o
            .part_features()
            .iter()
            .filter(|(part, _)| part == p.name())
            .map(|(_, x)| {
                (
                    x.label.as_str(),
                    Reported {
                        counts: Some(x.facts),
                        kinds: None,
                        volume: None,
                    },
                )
            })
            .collect();
        inspect_file(
            profile,
            &format!("inspect.{dir}"),
            &out.join(&dir).join("Part.step"),
            &Reported {
                counts: part_steps.last().and_then(|(_, r)| r.counts),
                kinds: None,
                volume: facts.as_ref().map(|x| x.volume),
            },
            &part_steps,
            f,
        );
    }
}

/// The directory a made part's documents are in, under the assembly's.
fn part_document_dir(file: &str) -> String {
    file.strip_suffix(".cad")
        .unwrap_or(file)
        .split('/')
        .map(|c| if c == ".." { "up" } else { c })
        .collect::<Vec<_>>()
        .join("/")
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
    conformance_facts_on(KernelProfile::Occt, o, out)
}

/// As [`conformance_facts`], the STEP files the kernel wrote read against its
/// B-rep on the profile it reports: under [`KernelProfile::Unseamed`] a STEP's
/// seams are the difference and not a disagreement (T5.5).
pub fn conformance_facts_on(profile: KernelProfile, o: &Outcome, out: &Path) -> ConformanceFacts {
    let mut f = BTreeMap::new();
    f.insert("status".to_owned(), status(o.status()).to_owned());
    let (predicted, settled, contradicted) = feature_facts(o, &mut f);
    part_facts(o, &mut f);
    assembly_facts(o, &mut f);
    budget_facts(o, &mut f);
    output_facts(o, out, &mut f);
    inspect_facts(profile, o, out, &mut f);
    // the brief's verdicts (T8.10, ruling 8 on cad-core-044): a verdict that
    // changes is a fact that changes
    for v in o.brief() {
        f.insert(
            format!(
                "brief.{} @ {}",
                v.statement,
                v.state.as_deref().unwrap_or("the design")
            ),
            verdict_line(v),
        );
    }
    // what the design realises of its brief, state by state (cad-core-058)
    for r in o.realised() {
        let at = r.state.as_deref().unwrap_or("the design");
        let listed = |v: &[String]| {
            if v.is_empty() {
                "none".to_owned()
            } else {
                v.join(", ")
            }
        };
        f.insert(
            format!("realise.frame @ {at}"),
            match r.frame {
                Some([x, y, z]) => {
                    format!("brief = drawn + ({x:.3}, {y:.3}, {z:.3}) mm, {}", r.from)
                }
                None => format!("not taken: {}", r.from),
            },
        );
        f.insert(format!("realise.draws @ {at}"), r.draws.join(" / "));
        f.insert(format!("realise.not-drawn @ {at}"), listed(&r.not_drawn));
        f.insert(
            format!("realise.answers-to-no-path @ {at}"),
            listed(&r.unanswered),
        );
    }
    // a design of alternatives (`variant`, T7.2): each variant's facts under
    // its name, built where it was, its bill named by it
    let (mut predicted, mut settled, mut contradicted) = (predicted, settled, contradicted);
    if !o.variants().is_empty() {
        // each variant spends a budget of its own; the design's total beside
        f.insert(
            "kernel_budget.design".to_owned(),
            o.budget().total.to_string(),
        );
    }
    for (name, v) in o.variants() {
        let vf = conformance_facts_on(profile, v, &out.join(format!("variant-{name}")));
        for (k, value) in vf.facts {
            f.insert(format!("variant.{name}.{k}"), value);
        }
        if let Some(bill) = v.assembly().and_then(|a| a.bom.as_ref()) {
            f.insert(
                format!("variant.{name}.bill"),
                bill.iter()
                    .map(|i| format!("{} {}", i.count, i.part))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        predicted = predicted.saturating_add(vf.predicted);
        settled = settled.saturating_add(vf.settled);
        contradicted = contradicted.saturating_add(vf.contradicted);
    }
    ConformanceFacts {
        facts: f,
        predicted,
        settled,
        contradicted,
    }
}

/// The designs of a corpus, by name and path, in name order: each `.cad`
/// file in `dir` (the parts an assembly names are read beside it), but a
/// brief standing by itself (ruling 1 on cad-core-061): it lowers nothing
/// and no kernel sees it; it is an input of the designs that bring it in.
pub fn corpus_designs(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .map(|d| {
            d.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|e| e == "cad"))
                .filter(|p| !stands_alone_as_a_brief(p))
                .map(|p| {
                    let name = p
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    (name, p)
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// Whether the file at `p` is a brief standing by itself: checked alone,
/// with nothing beside it read, it states a product. A design that brings
/// a brief in states none of its own; a file not read is no brief.
fn stands_alone_as_a_brief(p: &Path) -> bool {
    let Ok(source) = std::fs::read_to_string(p) else {
        return false;
    };
    let Ok(lexicon) = cad_vocab::api::lexicon::Lexicon::base() else {
        return false;
    };
    cad_vocab::api::check::check(&source, &lexicon)
        .concept()
        .is_some()
}

/// The facts record of a Fusion version, `fusion-<version>.facts` in `dir`: a
/// version with none is refused, and is adopted by a recorded run, named, never
/// by drift (T5 standing ruling 3; V&S "Substrate change detection").
pub fn fusion_record(dir: &Path, version: &str, record: bool) -> Result<PathBuf, String> {
    let at = dir.join(format!("fusion-{version}.facts"));
    if record || at.is_file() {
        Ok(at)
    } else {
        Err(format!(
            "Fusion {version} has no facts record ({}): refused. A new version is adopted by a recorded run: scripts/conformance.sh --substrate fusion --record",
            at.display()
        ))
    }
}

/// Fusion's one facts file after a corpus alone is recorded: the rows of the
/// corpus `dir` (`None` for the T6 corpus, whose designs carry no directory;
/// `Some("proa")` for the designs named `proa/<name>`) are the `new` ones, and
/// every other corpus's rows stay as `existing` has them.
pub fn fusion_corpus_replaced(
    existing: &BTreeMap<(String, String), String>,
    dir: Option<&str>,
    new: &BTreeMap<(String, String), String>,
) -> BTreeMap<(String, String), String> {
    let in_corpus = |design: &str| match dir {
        None => !design.contains('/'),
        Some(d) => design
            .strip_prefix(d)
            .is_some_and(|rest| rest.starts_with('/')),
    };
    existing
        .iter()
        .filter(|((e, _), _)| !in_corpus(e))
        .chain(new)
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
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

/// `a - b`, componentwise.
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = x - y;
    }
    out
}

fn norm3(v: [f64; 3]) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

/// How far the point `d` from a line's origin is from the line along `axis`
/// (a unit direction).
fn off_axis(d: [f64; 3], axis: [f64; 3]) -> f64 {
    let along: f64 = d.iter().zip(axis).map(|(x, a)| x * a).sum();
    let mut perpendicular = [0.0; 3];
    for ((o, x), a) in perpendicular.iter_mut().zip(d).zip(axis) {
        *o = x - along * a;
    }
    norm3(perpendicular)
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

#[cfg(test)]
mod fusion_record_tests {
    use super::fusion_record;

    fn dir(name: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("cad-fusion-record-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_version_with_a_record_is_read() {
        let d = dir("known");
        std::fs::write(d.join("fusion-2706.1.17.facts"), "").unwrap();
        assert_eq!(
            fusion_record(&d, "2706.1.17", false).unwrap(),
            d.join("fusion-2706.1.17.facts")
        );
    }

    #[test]
    fn a_version_with_none_is_refused_and_named() {
        let d = dir("unknown");
        std::fs::write(d.join("fusion-2706.1.17.facts"), "").unwrap();
        let why = fusion_record(&d, "2707.0.1", false).unwrap_err();
        assert!(why.contains("Fusion 2707.0.1 has no facts record"), "{why}");
        assert!(why.contains("--record"), "{why}");
    }

    #[test]
    fn a_recorded_run_adopts_a_new_version() {
        let d = dir("adopt");
        assert_eq!(
            fusion_record(&d, "2707.0.1", true).unwrap(),
            d.join("fusion-2707.0.1.facts")
        );
    }
}

#[cfg(test)]
mod fusion_corpus_tests {
    use super::fusion_corpus_replaced;
    use std::collections::BTreeMap;

    fn facts(rows: &[(&str, &str, &str)]) -> BTreeMap<(String, String), String> {
        rows.iter()
            .map(|(e, k, v)| ((e.to_string(), k.to_string()), v.to_string()))
            .collect()
    }

    #[test]
    fn a_corpus_recorded_alone_replaces_its_rows_and_leaves_the_others() {
        let existing = facts(&[
            ("bed", "status", "built"),
            ("toolroom-lathe/bed", "status", "built"),
            ("proa/old-pin", "status", "built"),
        ]);
        let new = facts(&[
            ("proa/hinge-pin", "status", "built"),
            ("proa/fold-joint", "status", "built"),
        ]);
        let got = fusion_corpus_replaced(&existing, Some("proa"), &new);
        let names: Vec<&str> = got.keys().map(|(e, _)| e.as_str()).collect();
        assert_eq!(
            names,
            [
                "bed",
                "proa/fold-joint",
                "proa/hinge-pin",
                "toolroom-lathe/bed"
            ]
        );
    }

    #[test]
    fn the_t6_corpus_is_the_rows_with_no_directory() {
        let existing = facts(&[
            ("bed", "status", "old"),
            ("gone", "status", "built"),
            ("proa/pin", "status", "built"),
        ]);
        let new = facts(&[("bed", "status", "new")]);
        let got = fusion_corpus_replaced(&existing, None, &new);
        assert_eq!(got.len(), 2);
        assert_eq!(got[&("bed".to_owned(), "status".to_owned())], "new");
        assert!(got.contains_key(&("proa/pin".to_owned(), "status".to_owned())));
    }
}
