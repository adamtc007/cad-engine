//! Each kernel round of a build, timed: the build loop run on one source with
//! the session's worker (the default), or per-run with `CAD_WORKER=off`. Used
//! to measure what the persistent worker saves (T3.0), beside `scale`.
//!
//!     cargo run --release -p cad-engine --example rounds -- examples/spindle-housing-drawing.cad [TIMES]
//!     CAD_WORKER=off cargo run --release -p cad-engine --example rounds -- FILE [TIMES]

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

use cad_document::api::part::Body;
use cad_engine::api::{
    build::{Kernel, Persistent, build_with},
    outcome::Status,
};
use cad_freecad::api::{Report, RunError};
use std::cell::RefCell;
use std::path::Path;
use std::time::{Duration, Instant};

/// The headless kernel, each round timed.
struct Timed(RefCell<Vec<Duration>>, Persistent);

impl Kernel for Timed {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out_dir: &Path) -> Result<Report, RunError> {
        let started = Instant::now();
        let r = self.1.run(body, out_dir);
        self.0.borrow_mut().push(started.elapsed());
        r
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(file) = args.get(1) else {
        eprintln!("rounds: a .cad file");
        std::process::exit(2);
    };
    let times: usize = args.get(2).and_then(|t| t.parse().ok()).unwrap_or(3);
    let src = std::fs::read_to_string(file).expect("the source");
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/rounds");
    let mut totals = Vec::new();
    for n in 1..=times {
        let _ = std::fs::remove_dir_all(&out);
        let kernel = Timed(RefCell::new(Vec::new()), Persistent::new());
        let started = Instant::now();
        let o = build_with(&src, &kernel, &out);
        let total = started.elapsed();
        let rounds: Vec<String> = kernel
            .0
            .borrow()
            .iter()
            .map(|t| format!("{:.2}", t.as_secs_f64()))
            .collect();
        let worker = o.kernel().map_or("—", |k| k.worker.as_str());
        println!(
            "rounds: {file} build {n}: {:?}, {} rounds [{}] s, {:.2} s in all, worker {worker}",
            o.status(),
            o.rounds(),
            rounds.join(", "),
            total.as_secs_f64()
        );
        totals.push(total.as_secs_f64());
        if o.status() != Status::Built {
            std::process::exit(1);
        }
    }
    let mean = totals.iter().sum::<f64>() / totals.len() as f64;
    println!("rounds: mean {mean:.2} s over {times} builds");
}
