//! The legal-move generator (V&S "Fuzzing is designed in", tier 2): prints
//! programs walked from an empty design by the board's legal moves, each
//! re-runnable from its seed.
//!
//!     generate --seed N --depth D --count K            K parts
//!     generate --seed N --depth D --count K --assembly K assemblies, each
//!                                                      with its 2–4 parts
//!     ... --out DIR                                    also write them as files
//!
//! Program k is seeded `N + k`. On stderr: how many, their mean and greatest
//! depth, the words of the base lexicon they use (of 50), and the moves the
//! checker refused on the way, by code. The walk itself is
//! `cad-vocab/tests/walk`, the property tests' too.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: an example is not library code

#[path = "../../cad-vocab/tests/walk/mod.rs"]
mod walk;

use cad_vocab::api::lexicon::Lexicon;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let value = |f: &str| {
        args.iter()
            .position(|a| a == f)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let number = |f: &str, d: u64| value(f).and_then(|v| v.parse().ok()).unwrap_or(d);
    let seed = number("--seed", 1);
    let depth = number("--depth", 40) as usize;
    let count = number("--count", 1);
    let assembly = args.iter().any(|a| a == "--assembly");
    let out = value("--out").map(PathBuf::from);
    let lexicon = Lexicon::base().expect("the base lexicon");
    let all = walk::words(&lexicon);
    let mut seen: Vec<String> = Vec::new();
    let mut depths = Vec::new();
    let mut refused: BTreeMap<&str, usize> = BTreeMap::new();
    let mut stopped = 0;
    let mut why_stopped: std::collections::BTreeMap<String, (usize, Vec<(u64, usize)>)> =
        Default::default();
    let mut stopped_at: Vec<usize> = Vec::new();
    for k in 0..count {
        let s = seed.wrapping_add(k);
        let mut files: Vec<(String, String)> = Vec::new();
        let (main, steps, w) = if assembly {
            let a = walk::assembly(s, depth, &lexicon);
            for p in &a.parts {
                files.push((p.file.clone(), p.walk.source()));
                seen.extend(walk::used(&p.walk.source(), &lexicon));
                for (_, code) in &p.walk.refused {
                    *refused.entry(code).or_default() += 1;
                }
            }
            (a.walk.source(), a.walk.steps.len(), a.walk)
        } else {
            let w = walk::part(s, depth, &lexicon);
            (w.source(), w.steps.len(), w)
        };
        seen.extend(walk::used(&main, &lexicon));
        for (_, code) in &w.refused {
            *refused.entry(code).or_default() += 1;
        }
        stopped += usize::from(w.nothing_legal);
        if w.nothing_legal {
            let e = why_stopped.entry(w.stopped.join("; ")).or_default();
            e.0 += 1;
            if e.1.len() < 3 {
                e.1.push((s, steps));
            }
            stopped_at.push(steps);
        }
        depths.push(steps);
        let name = if assembly {
            format!("assembly-{s}.cad")
        } else {
            format!("part-{s}.cad")
        };
        for (file, src) in &files {
            println!("\\ file {file} (of {name}, seed {s})\n{src}");
        }
        println!("\\ file {name}: seed {s}, {steps} moves\n{main}");
        if let Some(dir) = &out {
            let dir = if assembly {
                dir.join(format!("assembly-{s}"))
            } else {
                dir.clone()
            };
            std::fs::create_dir_all(&dir).expect("the output directory");
            for (file, src) in &files {
                std::fs::write(dir.join(file), src).expect("a part file");
            }
            std::fs::write(dir.join(&name), &main).expect("the program");
        }
    }
    seen.sort();
    seen.dedup();
    for (why, (n, first)) in &why_stopped {
        eprintln!(
            "generate: stopped {n} times where the board refuses: {why} (seed, moves: {first:?}, …)"
        );
    }
    if !stopped_at.is_empty() {
        eprintln!(
            "generate: those stopped at {:.1} moves on average",
            stopped_at.iter().sum::<usize>() as f64 / stopped_at.len() as f64
        );
    }
    let missing: Vec<&String> = all.iter().filter(|w| !seen.contains(w)).collect();
    let mean = depths.iter().sum::<usize>() as f64 / depths.len().max(1) as f64;
    eprintln!(
        "generate: {count} {} from seed {seed}, depth ≤ {depth}: mean {mean:.1} moves, max {}; {} stopped with nothing legal",
        if assembly { "assemblies" } else { "parts" },
        depths.iter().max().unwrap_or(&0),
        stopped
    );
    eprintln!(
        "generate: words used {} of {}{}",
        seen.len(),
        all.len(),
        if missing.is_empty() {
            String::new()
        } else {
            format!(
                " (not: {})",
                missing
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    );
    eprintln!("generate: refused on the way, by code: {refused:?}");
}
