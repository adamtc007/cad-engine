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
//! Two corpora, each its own group (cad-core-024): the T6 lathe's
//! `examples/*.cad` in `conformance/<version>.facts`, and the toolroom
//! lathe's `examples/toolroom-lathe/*.cad` in
//! `conformance/<version>.toolroom.facts`.
//!
//!     conformance --record          write each corpus's facts file
//!     conformance [--baseline V]    compare with each corpus's V facts (default 1.1.4)
//!     ... --corpus t6|toolroom      the one corpus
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

use cad_engine::api::{
    build::{Persistent, build_file_with},
    conformance::{conformance_facts, differences, read_facts},
    outcome::Status,
};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// A fact about a GUI-rendered artefact: claimed only under `--gui`.
fn is_gui(key: &str) -> bool {
    key.starts_with("export.") && (key.ends_with(".svg") || key.ends_with(".pdf"))
}

fn root() -> PathBuf {
    let r = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::canonicalize(&r).unwrap_or(r)
}

/// The corpora (cad-core-024): the T6 lathe's `examples/*.cad`, recorded in
/// `conformance/<version>.facts`, and the toolroom lathe's
/// `examples/toolroom-lathe/*.cad`, in `conformance/<version>.toolroom.facts`:
/// each its own group, so one corpus's facts never move the other's. A
/// partial build is a fact, and so is a refusal.
const CORPORA: [(&str, &str); 2] = [("t6", "examples"), ("toolroom", "examples/toolroom-lathe")];

/// The facts file a corpus is recorded in, for a version.
fn facts_file(corpus: &str, version: &str) -> String {
    match corpus {
        "t6" => format!("{version}.facts"),
        other => format!("{version}.{other}.facts"),
    }
}

/// Each example of a corpus by name and path: built from its file, so the
/// parts an assembly names are read beside it.
fn examples(dir: &str) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(root().join(dir))
        .expect("the corpus directory")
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
    let which = value("--corpus");
    let mut failed = false;
    for (corpus, dir) in CORPORA
        .into_iter()
        .filter(|(c, _)| which.as_ref().is_none_or(|w| w == c))
    {
        let mut lines = Vec::new();
        let mut table = Vec::new();
        // the version from the substrate probe (cad-core-006 ruling 7): a run
        // whose builds all fail before the kernel reports still knows it
        let version =
            cad_freecad::api::kernel_version().unwrap_or_else(|_| String::from("unknown"));
        let mut header = String::new();
        let mut unstable = Vec::new();
        let mut timings = Vec::new();
        let load_before = load_average();
        let only = value("--only");
        assert!(
            only.is_none() || !flag("--record"),
            "--record records every example"
        );
        for (name, path) in examples(dir)
            .into_iter()
            .filter(|(n, _)| only.as_ref().is_none_or(|o| o == n))
        {
            let mut first: Option<BTreeMap<String, String>> = None;
            for k in 0..repeat {
                let out = match corpus {
                    "t6" => work.join("runs").join(&name),
                    other => work.join("runs").join(other).join(&name),
                }
                .join(k.to_string());
                let _ = std::fs::remove_dir_all(&out);
                let started = std::time::Instant::now();
                let o = if gui {
                    build_file_with(&path, &Persistent::new(), &out)
                } else {
                    build_file_with(&path, &Persistent::undrawn(), &out)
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
                let b = conformance_facts(&o, &out);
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
                "{corpus}: {} examples x {repeat} builds, {:.1} s in all; byte-stable: {}; {}",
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
            failed |= !unstable.is_empty();
            continue;
        }
        let facts_dir = root().join("conformance");
        if flag("--record") {
            std::fs::create_dir_all(&facts_dir).expect("conformance/");
            let path = facts_dir.join(facts_file(corpus, &version));
            let mut text = format!(
                "# conformance facts: every {dir}/*.cad built on {header}\n# example\tkey\tvalue (scripts/conformance.sh --record)\n"
            );
            // without --gui the drawn artefacts were not drawn: their facts stay as
            // recorded, for each drawing an example still asks for (a retired
            // example's, or an export it no longer writes, go with it; T4.6)
            let asks = |e: &str, k: &str| {
                let file = k.trim_start_matches("export.");
                std::fs::read_to_string(root().join(dir).join(format!("{e}.cad")))
                    .is_ok_and(|src| src.contains(&format!(":to {file}")))
            };
            let mut all: BTreeMap<(String, String), String> = if gui {
                BTreeMap::new()
            } else {
                read_facts(&std::fs::read_to_string(&path).unwrap_or_default())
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
            continue;
        }
        let base = read_facts(
            &std::fs::read_to_string(facts_dir.join(facts_file(corpus, &baseline)))
                .unwrap_or_default(),
        );
        let live: BTreeMap<String, BTreeMap<String, String>> =
            lines.iter().fold(BTreeMap::new(), |mut m, l| {
                let mut p = l.splitn(3, '\t');
                if let (Some(e), Some(k), Some(v)) = (p.next(), p.next(), p.next()) {
                    m.entry(e.to_owned())
                        .or_insert_with(BTreeMap::new)
                        .insert(k.to_owned(), v.to_owned());
                }
                m
            });
        let mut report = String::new();
        writeln!(
            report,
            "# Conformance: the {corpus} corpus ({dir}), kernel {version} against {baseline}\n"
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
            // the drawn artefacts are claimed only under --gui
            let d = differences(&base, name, live.get(name).unwrap_or(&BTreeMap::new()), gui);
            for x in &d {
                differing.push(format!(
                    "| {name} | `{}` | {} | {} |",
                    x.key,
                    x.baseline
                        .as_ref()
                        .map_or("—".to_owned(), |v| format!("`{v}`")),
                    x.now.as_ref().map_or("—".to_owned(), |v| format!("`{v}`"))
                ));
            }
            writeln!(report, "| {name} | {p} | {s} | {c} | {} |", d.len()).unwrap();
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
        let path = work.join(match corpus {
            "t6" => format!("{version}-vs-{baseline}.md"),
            other => format!("{version}-vs-{baseline}.{other}.md"),
        });
        std::fs::write(&path, &report).expect("write the report");
        println!(
            "conformance: {corpus}: {} examples, {} facts differ from {baseline}; report {}",
            table.len(),
            differing.len(),
            path.display()
        );
        failed |= !differing.is_empty();
    }
    std::process::exit(i32::from(failed));
}
