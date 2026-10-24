//! The conformance runner (V&S "Substrate change detection", the behaviour
//! level): `examples/*.cad` are the conformance suite for a FreeCAD version
//! bump (Law 13). Every example is built on the installed FreeCAD and its
//! facts recorded: the status, per feature whether the board predicted it,
//! the kernel settled it or contradicted the prediction, the body's facts
//! (valid, solids, volume, bounding box), each dimension's value read back,
//! each interface's resolution, and the outputs, normalised as the V&S says
//! ("the same document"): the .FCStd's entries one by one with timestamps,
//! `Uid` and object ids taken out, a DXF and an SVG byte for byte, a PDF with
//! what its writer makes up afresh on every run taken out (its dates and its
//! ids), each as a digest.
//!
//!     conformance --record          write conformance/<version>.facts
//!     conformance [--baseline V]    compare with conformance/<V>.facts (default 1.1.4)
//!     conformance --repeat N        build each example N times: byte-stable?
//!                                   and was the machine quiet (load average)?
//!     ... --gui                     and draw SVG and PDF with the GUI renderer
//!     ... --only NAME               the one example (compare and repeat only)
//!
//! By default nothing is drawn by the GUI renderer and the SVG and PDF a design
//! asks for are left out: the claim is over the headless artefacts (FCStd,
//! DXF, STEP, STL) and the facts (cad-asm-007 ruling 1). `--gui` draws them and
//! adds their digests; `--record` without it keeps the baseline's GUI facts as
//! they were. Each run leaves `run.txt` in its directory: its status and every
//! failure in full; a run that differs is printed with both values in full.
//!
//! The comparison writes a report, `target/conformance/<version>-vs-<V>.md`:
//! predicted, settled and contradicted per feature, and every fact that
//! differs from the baseline; the exit status is 1 if any does. Nothing is
//! fixed: drift is ruled (V&S). Run by `scripts/conformance.sh`.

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

#[path = "../tests/common/mod.rs"]
mod common;

use cad_board::api::PartSource;
use cad_engine::api::{Failure, Kernel, Outcome, Persistent, Source, Status, build_file_with};
use cad_freecad::api::{Report, RunError};
use cad_lower::api::{Assembly, Body};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// The headless kernel, drawing nothing with the GUI renderer.
struct Headless(Persistent);

impl Kernel for Headless {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        self.0.run(body, out_dir)
    }

    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<Report, RunError> {
        self.0.run_assembly(a, out_dir)
    }

    fn draws(&self) -> bool {
        false
    }
}

/// A fact about a GUI-rendered artefact: claimed only under `--gui`.
fn is_gui(key: &str) -> bool {
    key.starts_with("export.") && (key.ends_with(".svg") || key.ends_with(".pdf"))
}

fn root() -> PathBuf {
    let r = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::canonicalize(&r).unwrap_or(r)
}

/// FNV-1a, 64 bits, as hex: a digest to compare, not a seal.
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
        while let Some(i) = out[at..].windows(marker.len()).position(|w| w == marker) {
            let start = at + i + marker.len();
            let stop = out[start..]
                .iter()
                .position(|b| *b == end)
                .map_or(out.len(), |n| start + n);
            out[start..stop].fill(b'#');
            at = stop;
        }
    }
    out
}

fn digest(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Each example by name and path: built from its file, so the parts an
/// assembly names are read beside it.
fn examples() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(root().join("examples"))
        .expect("examples/")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cad"))
        .map(|p| {
            let name = p
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            (name, p)
        })
        .collect();
    out.sort();
    out
}

fn status(s: Status) -> &'static str {
    match s {
        Status::Built => "built",
        Status::Partial => "partial",
        Status::Failed => "failed",
    }
}

/// The facts of one build of one example, by key, and how its features went.
struct Built {
    facts: BTreeMap<String, String>,
    predicted: usize,
    settled: usize,
    contradicted: usize,
}

fn facts_of(o: &Outcome, out: &Path) -> Built {
    let mut f = BTreeMap::new();
    f.insert("status".to_owned(), status(o.status()).to_owned());
    let (mut predicted, mut settled, mut contradicted) = (0, 0, 0);
    for feat in o.features() {
        let e = feat.facts.euler;
        let source = match feat.source {
            Source::Predicted => {
                predicted += 1;
                "predicted"
            }
            Source::Settled => {
                settled += 1;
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
            predicted,
            reported,
        } = failure
        {
            contradicted += 1;
            f.insert(
                format!("contradicted.{feature}"),
                format!(
                    "predicted {:?}, the kernel {:?}",
                    predicted.euler, reported.euler
                ),
            );
        } else {
            f.insert(format!("failure.{i}"), format!("{failure:?}"));
        }
    }
    if let Some(k) = o.kernel() {
        f.insert("body.valid".to_owned(), k.valid.to_string());
        f.insert("body.solids".to_owned(), k.solids.to_string());
        f.insert("body.volume".to_owned(), format!("{:.4}", k.volume));
        f.insert(
            "body.bbox".to_owned(),
            format!("{:.4},{:.4},{:.4}", k.bbox[0], k.bbox[1], k.bbox[2]),
        );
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
    // an assembly: each instance's link, the whole, and its own ledgers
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
    // every build's kernel calls against its budget, and the rounds the
    // content-addressed cache answered
    let b = o.budget();
    f.insert(
        "kernel_budget".to_owned(),
        format!(
            "{}/{} shared {} repeated {}",
            b.used, b.limit, b.shared, b.repeated
        ),
    );
    // rehearsal at the choice points: each settled, every fork with its facts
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
    // the outputs, as the V&S's "same document": the .FCStd entry by entry,
    // normalised; each file written out, byte for byte
    let fcstd = out.join("Part.FCStd");
    if fcstd.is_file() {
        for (name, text) in common::normalised(&fcstd) {
            f.insert(format!("fcstd.{name}"), digest(text.as_bytes()));
        }
    }
    // an assembly's own document, its placeholders' and its parts' own
    let mut docs: Vec<String> = vec!["Assembly.FCStd".to_owned()];
    for id in o.board().parts() {
        match o.board().part(id).map(|p| (p.name(), p.source())) {
            Some((_, PartSource::Made { file, .. })) => {
                let dir: Vec<&str> = file
                    .strip_suffix(".cad")
                    .unwrap_or(file)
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
    for doc in docs {
        let path = out.join(&doc);
        if path.is_file() {
            for (name, text) in common::normalised(&path) {
                f.insert(format!("fcstd.{doc}.{name}"), digest(text.as_bytes()));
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
    Built {
        facts: f,
        predicted,
        settled,
        contradicted,
    }
}

fn read_facts(path: &Path) -> BTreeMap<(String, String), String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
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

/// The machine's one-minute load average, where it can be read (`sysctl
/// vm.loadavg` on macOS, `/proc/loadavg` elsewhere).
fn load_average() -> Option<f64> {
    let text = std::fs::read_to_string("/proc/loadavg").ok().or_else(|| {
        std::process::Command::new("sysctl")
            .args(["-n", "vm.loadavg"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    })?;
    text.split(|c: char| c.is_whitespace() || c == '{')
        .find(|w| !w.is_empty())
        .and_then(|w| w.parse().ok())
}

/// Whether the machine was quiet while the builds ran: byte stability is
/// claimed on a quiet machine only, because the GUI renderer races under
/// load (cad-asm-006 ruling 3). Quiet is a one-minute load average at most
/// half the cores', before the builds and after them.
fn quiet(before: Option<f64>, after: Option<f64>) -> String {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let limit = cores as f64 / 2.0;
    match (before, after) {
        (Some(b), Some(a)) => format!(
            "machine {}: load average {b:.2} before, {a:.2} after, {cores} cores (quiet at most {limit:.1})",
            if b <= limit && a <= limit {
                "quiet"
            } else {
                "NOT quiet"
            }
        ),
        _ => "machine: load average unreadable, quiet not known".to_owned(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let value = |f: &str| {
        args.iter()
            .position(|a| a == f)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let repeat: usize = value("--repeat").and_then(|n| n.parse().ok()).unwrap_or(1);
    let gui = flag("--gui");
    let baseline = value("--baseline").unwrap_or_else(|| "1.1.4".to_owned());
    let work = root().join("target/conformance");
    let mut lines = Vec::new();
    let mut table = Vec::new();
    let mut version = String::from("unknown");
    let mut header = String::new();
    let mut unstable = Vec::new();
    let mut timings = Vec::new();
    let load_before = load_average();
    let only = value("--only");
    assert!(
        only.is_none() || !flag("--record"),
        "--record records every example"
    );
    for (name, path) in examples()
        .into_iter()
        .filter(|(n, _)| only.as_ref().is_none_or(|o| o == n))
    {
        let mut first: Option<BTreeMap<String, String>> = None;
        for k in 0..repeat {
            let out = work.join("runs").join(&name).join(k.to_string());
            let _ = std::fs::remove_dir_all(&out);
            let started = std::time::Instant::now();
            let o = if gui {
                build_file_with(&path, &Persistent::new(), &out)
            } else {
                build_file_with(&path, &Headless(Persistent::new()), &out)
            };
            timings.push((name.clone(), started.elapsed()));
            // the run's own report: its status and every failure in full
            let mut run = format!("status {}\n", status(o.status()));
            for f in o.failures() {
                writeln!(run, "failure {f:?}").unwrap();
            }
            let _ = std::fs::create_dir_all(&out);
            let _ = std::fs::write(out.join("run.txt"), &run);
            if let Some(s) = o.kernel().and_then(|k| k.substrate.clone()) {
                version = s.kernel.clone();
                header = format!(
                    "kernel {} ({}), OCCT {}, set hash {}, chain hash {}, pinned {}{}{}",
                    s.kernel,
                    s.revision,
                    s.occt,
                    s.set_hash,
                    s.schema,
                    if s.pinned.is_empty() {
                        "none".to_owned()
                    } else {
                        s.pinned
                            .strip_prefix(&format!("{}/", root().display()))
                            .unwrap_or(&s.pinned)
                            .to_owned()
                    },
                    if s.drift.is_empty() {
                        String::new()
                    } else {
                        format!(", set drift: {}", s.drift.join("; "))
                    },
                    if s.chain_drift.is_empty() {
                        String::new()
                    } else {
                        format!(", chain drift: {}", s.chain_drift.join("; "))
                    }
                );
            }
            let b = facts_of(&o, &out);
            match &first {
                None => {
                    table.push((name.clone(), b.predicted, b.settled, b.contradicted));
                    first = Some(b.facts);
                }
                Some(f) => {
                    let keys: std::collections::BTreeSet<&String> =
                        f.keys().chain(b.facts.keys()).collect();
                    let differs: Vec<String> = keys
                        .into_iter()
                        .filter(|key| f.get(*key) != b.facts.get(*key))
                        .map(|key| {
                            format!(
                                "{key}: run 0 {:?}, run {k} {:?}",
                                f.get(key),
                                b.facts.get(key)
                            )
                        })
                        .collect();
                    if !differs.is_empty() {
                        unstable.push(format!(
                            "{name} run {k} ({}):\n      {}",
                            out.join("run.txt").display(),
                            differs.join("\n      ")
                        ));
                    }
                }
            }
        }
        for (key, v) in first.unwrap_or_default() {
            lines.push(format!("{name}\t{key}\t{v}"));
        }
    }
    if repeat > 1 {
        let total: f64 = timings.iter().map(|(_, t)| t.as_secs_f64()).sum();
        println!(
            "{} examples x {repeat} builds, {:.1} s in all; byte-stable: {}; {}",
            table.len(),
            total,
            if unstable.is_empty() { "yes" } else { "no" },
            quiet(load_before, load_average())
        );
        for (name, _, _, _) in &table {
            let t: Vec<f64> = timings
                .iter()
                .filter(|(n, _)| n == name)
                .map(|(_, t)| t.as_secs_f64())
                .collect();
            let min = t.iter().copied().fold(f64::INFINITY, f64::min);
            let max = t.iter().copied().fold(0.0, f64::max);
            println!("  {name}: {min:.2}–{max:.2} s");
        }
        for u in &unstable {
            println!("  unstable: {u}");
        }
        std::process::exit(i32::from(!unstable.is_empty()));
    }
    let facts_dir = root().join("conformance");
    if flag("--record") {
        std::fs::create_dir_all(&facts_dir).expect("conformance/");
        let path = facts_dir.join(format!("{version}.facts"));
        let mut text = format!(
            "# conformance facts: every examples/*.cad built on {header}\n# example\tkey\tvalue (scripts/conformance.sh --record)\n"
        );
        // without --gui the drawn artefacts were not drawn: their facts stay as
        // recorded, for each drawing an example still asks for (a retired
        // example's, or an export it no longer writes, go with it; T4.6)
        let asks = |e: &str, k: &str| {
            let file = k.trim_start_matches("export.");
            std::fs::read_to_string(root().join("examples").join(format!("{e}.cad")))
                .is_ok_and(|src| src.contains(&format!(":to {file}")))
        };
        let mut all: BTreeMap<(String, String), String> = if gui {
            BTreeMap::new()
        } else {
            read_facts(&path)
                .into_iter()
                .filter(|((e, k), _)| is_gui(k) && asks(e, k))
                .collect()
        };
        for l in &lines {
            let mut p = l.splitn(3, '\t');
            if let (Some(e), Some(k), Some(v)) = (p.next(), p.next(), p.next()) {
                all.insert((e.to_owned(), k.to_owned()), v.to_owned());
            }
        }
        for ((e, k), v) in &all {
            writeln!(text, "{e}\t{k}\t{v}").unwrap();
        }
        std::fs::write(&path, text).expect("write the facts");
        println!(
            "conformance: recorded {} facts to {}{}",
            all.len(),
            path.display(),
            if gui {
                ""
            } else {
                " (the GUI's kept as they were)"
            }
        );
        return;
    }
    // the drawn artefacts are claimed only under --gui
    let base: BTreeMap<(String, String), String> =
        read_facts(&facts_dir.join(format!("{baseline}.facts")))
            .into_iter()
            .filter(|((_, k), _)| gui || !is_gui(k))
            .filter(|((e, _), _)| only.as_ref().is_none_or(|o| o == e))
            .collect();
    let live: BTreeMap<(String, String), String> = lines
        .iter()
        .filter_map(|l| {
            let mut p = l.splitn(3, '\t');
            Some((
                (p.next()?.to_owned(), p.next()?.to_owned()),
                p.next()?.to_owned(),
            ))
        })
        .collect();
    let mut report = String::new();
    writeln!(
        report,
        "# Conformance: kernel {version} against {baseline}\n"
    )
    .unwrap();
    writeln!(
        report,
        "Built on {header}; {}.\n",
        if gui {
            "SVG and PDF drawn by the GUI renderer"
        } else {
            "headless artefacts only (no SVG or PDF drawn: `--gui` adds them)"
        }
    )
    .unwrap();
    writeln!(
        report,
        "| Example | Predicted | Settled | Contradicted | Facts differing from {baseline} |"
    )
    .unwrap();
    writeln!(report, "| --- | --- | --- | --- | --- |").unwrap();
    let mut differing = Vec::new();
    for (name, p, s, c) in &table {
        let keys: std::collections::BTreeSet<&String> = base
            .keys()
            .chain(live.keys())
            .filter(|(e, _)| e == name)
            .map(|(_, k)| k)
            .collect();
        let mut n = 0;
        for key in keys {
            let k = (name.clone(), key.clone());
            let (was, now) = (base.get(&k), live.get(&k));
            if was != now {
                n += 1;
                differing.push(format!(
                    "| {name} | `{key}` | {} | {} |",
                    was.map_or("—".to_owned(), |v| format!("`{v}`")),
                    now.map_or("—".to_owned(), |v| format!("`{v}`"))
                ));
            }
        }
        writeln!(report, "| {name} | {p} | {s} | {c} | {n} |").unwrap();
    }
    writeln!(report).unwrap();
    if differing.is_empty() {
        writeln!(report, "Every fact is the baseline's.").unwrap();
    } else {
        writeln!(report, "| Example | Fact | {baseline} | {version} |").unwrap();
        writeln!(report, "| --- | --- | --- | --- |").unwrap();
        for d in &differing {
            writeln!(report, "{d}").unwrap();
        }
    }
    std::fs::create_dir_all(&work).expect("target/conformance");
    let path = work.join(format!("{version}-vs-{baseline}.md"));
    std::fs::write(&path, &report).expect("write the report");
    println!(
        "conformance: {} examples, {} facts differ from {baseline}; report {}",
        table.len(),
        differing.len(),
        path.display()
    );
    std::process::exit(i32::from(!differing.is_empty()));
}
