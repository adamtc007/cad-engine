//! A bounded token-level fuzz of the reader and the checker (V&S Scope: a
//! volume run, at a tranche exit only, never inline). No kernel. Each input
//! is read and checked under `catch_unwind`: no input may panic, and every
//! input is a clean program or has a diagnostic, each at a place inside the
//! source; each diagnostic and query is rendered too. Inputs are made from
//! tokens: the lexicon's words, the tokens of every example, literals with
//! and without units, named keys, `?`, and odd tokens; as random streams, or
//! as an example mutated (tokens deleted, duplicated, swapped, replaced,
//! inserted, two examples spliced, a line cut). Deterministic by its seed.
//!
//!     cargo run --release -p cad-vocab --example fuzz -- [SECONDS] [SEED]
//!
//! A panicking input is written to `target/fuzz/panic-<n>.cad`; one that has
//! not finished in 5 s, to `target/fuzz/hang.cad`, and the run stops there.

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

use cad_vocab::api::{check::check, lexicon::Lexicon, read::read};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// xorshift64*: a small deterministic generator.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }

    fn pick<'a>(&mut self, v: &'a [String]) -> &'a str {
        &v[self.below(v.len())]
    }
}

const ODD: &[&str] = &[
    "?",
    "Ø?",
    "? mm",
    "0 mm",
    "-0 mm",
    "1e999 mm",
    "-5 mm",
    "0.0000001 mm",
    "99999999 mm",
    "1:0",
    "0:1",
    "1:2",
    "4 off",
    "0 off",
    "-1 off",
    "Ø0 mm",
    "Ø-8 mm",
    "45 deg",
    "mm",
    "deg",
    ":",
    ";",
    ": w",
    "( -- )",
    "( a b -- c )",
    "(",
    ")",
    "--",
    "\\",
    "\\ a comment",
    ":as",
    ":as x",
    ":at",
    ":from",
    ":kind",
    ":to",
    ":to ../x.dxf",
    ":to /tmp/x.dxf",
    "end-sketch",
    "tbd",
    "part",
    "\u{0}",
    "\u{feff}",
    "é",
    "Ø",
    "∅",
    "⌀",
    "\"",
    "'",
    "\t",
    "\n",
    "\n\n",
    "12345678901234567890",
    "-",
    "+",
    ".",
    "..",
    "1.",
    ".5 mm",
    "1..2 mm",
    "x",
    "y",
    "z",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seconds: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(600);
    let seed: u64 = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x5eed_cad0_0007);
    let lexicon = Lexicon::base().expect("lexicon");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sources: Vec<String> = std::fs::read_dir(root.join("examples"))
        .expect("examples")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "cad"))
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect();
    sources.sort();
    // the pool: every word, every example's tokens, the odd ones
    let mut pool: Vec<String> = lexicon
        .vocabulary(None)
        .into_iter()
        .flat_map(|v| {
            let mut t = vec![v.name.clone()];
            t.extend(v.example.split_whitespace().map(str::to_owned));
            t
        })
        .collect();
    for s in &sources {
        pool.extend(s.split_whitespace().map(str::to_owned));
    }
    pool.extend(ODD.iter().map(|s| (*s).to_owned()));
    pool.sort();
    pool.dedup();
    let tokens: Vec<Vec<String>> = sources
        .iter()
        .map(|s| {
            s.split_inclusive('\n')
                .flat_map(|line| {
                    let mut t: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
                    t.push("\n".to_owned());
                    t
                })
                .collect()
        })
        .collect();
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(seed | 1);
    let started = Instant::now();
    let bound = Duration::from_secs(seconds);
    let (mut n, mut clean, mut diagnosed, mut panics, mut misplaced, mut bytes) =
        (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut longest = 0usize;
    let mut seen: BTreeMap<&'static str, u64> = BTreeMap::new();
    let out = root.join("target/fuzz");
    // a watchdog: an input that has not finished in 5 s is written out and the run stops
    let current = Arc::new(Mutex::new(String::new()));
    let done = Arc::new(AtomicU64::new(0));
    {
        let (current, done, out) = (Arc::clone(&current), Arc::clone(&done), out.clone());
        std::thread::spawn(move || {
            let mut last = u64::MAX;
            let mut since = Instant::now();
            loop {
                std::thread::sleep(Duration::from_millis(500));
                let n = done.load(Ordering::Relaxed);
                if n != last {
                    last = n;
                    since = Instant::now();
                } else if since.elapsed() > Duration::from_secs(5) {
                    let src = current.lock().map(|s| s.clone()).unwrap_or_default();
                    let _ = std::fs::create_dir_all(&out);
                    let _ = std::fs::write(out.join("hang.cad"), src);
                    println!(
                        "fuzz: an input ran past 5 s after {n} inputs; written to target/fuzz/hang.cad"
                    );
                    std::process::exit(2);
                }
            }
        });
    }
    while started.elapsed() < bound {
        let src = match rng.below(3) {
            // a random stream of tokens
            0 => {
                let len = 1 + rng.below(80);
                (0..len)
                    .map(|_| {
                        let t = rng.pick(&pool).to_owned();
                        if rng.below(6) == 0 { t + "\n" } else { t + " " }
                    })
                    .collect::<String>()
            }
            // an example, mutated token by token
            1 | 2 => {
                let mut t = tokens[rng.below(tokens.len())].clone();
                for _ in 0..1 + rng.below(6) {
                    if t.is_empty() {
                        t.push(rng.pick(&pool).to_owned());
                    }
                    let i = rng.below(t.len());
                    match rng.below(7) {
                        0 => {
                            t.remove(i);
                        }
                        1 => {
                            let d = t[i].clone();
                            t.insert(i, d);
                        }
                        2 if i + 1 < t.len() => t.swap(i, i + 1),
                        3 => t[i] = rng.pick(&pool).to_owned(),
                        4 => t.insert(i, rng.pick(&pool).to_owned()),
                        5 => {
                            let other = &tokens[rng.below(tokens.len())];
                            let j = rng.below(other.len());
                            t.truncate(i);
                            t.extend(other[j..].iter().cloned());
                        }
                        _ => t.truncate(i),
                    }
                }
                t.iter()
                    .map(|x| {
                        if x == "\n" {
                            x.clone()
                        } else {
                            format!("{x} ")
                        }
                    })
                    .collect()
            }
            _ => String::new(),
        };
        if let Ok(mut c) = current.lock() {
            c.clone_from(&src);
        }
        n += 1;
        done.store(n, Ordering::Relaxed);
        bytes += src.len() as u64;
        longest = longest.max(src.len());
        let lines = src.lines().count().max(1) as u64;
        let ran = catch_unwind(AssertUnwindSafe(|| {
            let _ = read(&src);
            let r = check(&src, &lexicon);
            let _ = r.diagnostics("fuzz.cad");
            for p in r.problems() {
                let _ = p.kind.message();
            }
            for q in r.queries() {
                let _ = q.message();
            }
            let inside = r
                .problems()
                .iter()
                .all(|p| u64::from(p.loc.line) <= lines + 1 && p.loc.line >= 1);
            let found: Vec<&'static str> = r.problems().iter().map(|p| p.kind.code()).collect();
            (r.is_clean(), inside, found)
        }));
        match ran {
            Ok((true, _, _)) => clean += 1,
            Ok((false, inside, found)) => {
                diagnosed += 1;
                for c in found {
                    *seen.entry(c).or_default() += 1;
                }
                if !inside {
                    misplaced += 1;
                    if misplaced <= 5 {
                        std::fs::create_dir_all(&out).expect("target/fuzz");
                        std::fs::write(out.join(format!("misplaced-{misplaced}.cad")), &src)
                            .expect("write");
                    }
                }
            }
            Err(_) => {
                panics += 1;
                std::fs::create_dir_all(&out).expect("target/fuzz");
                std::fs::write(out.join(format!("panic-{panics}.cad")), &src).expect("write");
            }
        }
    }
    let secs = started.elapsed().as_secs_f64();
    println!(
        "fuzz: {n} inputs in {secs:.0} s ({:.0}/s), seed {seed:#x}, pool {} tokens, {} bytes read (longest {longest}): {clean} clean, {diagnosed} with a diagnostic, {panics} panics, {misplaced} with a diagnostic outside the source",
        n as f64 / secs,
        pool.len(),
        bytes
    );
    println!("fuzz: {} distinct diagnostics seen:", seen.len());
    for (code, count) in &seen {
        println!("  {code} {count}");
    }
    std::process::exit(i32::from(panics > 0 || misplaced > 0));
}
