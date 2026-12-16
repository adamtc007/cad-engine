//! The scale part of the bounded volume run (V&S Scope: at a tranche exit
//! only): a generated housing with 64 bolt holes in a pattern (8 along x,
//! then 8 along y) and 8 datums, checked once without the kernel and built
//! once, each kernel round timed, as the build loop runs it.
//!
//!     cargo run --release -p cad-engine --example scale
//!     CAD_WORKER=off cargo run --release -p cad-engine --example scale   # per-run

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
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::cell::RefCell;
use std::path::Path;
use std::time::{Duration, Instant};

/// The headless kernel (the session's worker, or per-run with `CAD_WORKER=off`),
/// each run timed.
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

fn source() -> String {
    let mut s = String::from(
        "\\ A generated housing 400 x 280 x 60: a Ø60 bore, 64 bolt holes Ø6 in an 8 x 8 pattern clear of it, 8 datum planes.\n\
         xy sketch footprint :at 0 mm\n  origin 400 mm 280 mm rect\nend-sketch\n\
         footprint 60 mm pad :as block\n\
         xy sketch centre :at 60 mm\n  300 mm 140 mm at Ø60 mm circle\nend-sketch\n\
         centre through pocket :as bored\n\
         xy sketch bolt :at 60 mm\n  20 mm 35 mm at Ø6 mm circle\nend-sketch\n\
         bolt through pocket :as hole\n\
         hole linear :count 8 off :spacing 25 mm :along x :as row\n\
         row linear :count 8 off :spacing 30 mm :along y :as holes\n",
    );
    for k in 1..=8 {
        s.push_str(&format!(
            "block top-of {} mm plane-at :as datum-{k}\n",
            5 * k
        ));
    }
    s
}

fn main() {
    let src = source();
    let lexicon = Lexicon::base().expect("lexicon");
    let started = Instant::now();
    let r = check(&src, &lexicon);
    let checked = started.elapsed();
    println!(
        "scale: check {:.2} ms, {} datums, {} problems, {} queries, board {} nodes",
        checked.as_secs_f64() * 1000.0,
        r.board().datums().len(),
        r.problems().len(),
        r.queries().len(),
        r.board().names().len()
    );
    for p in r.problems() {
        println!(
            "  problem {} at line {}: {}",
            p.kind.code(),
            p.loc.line,
            p.kind.message()
        );
    }
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/scale");
    let _ = std::fs::remove_dir_all(&out);
    let kernel = Timed(RefCell::new(Vec::new()), Persistent::new());
    let started = Instant::now();
    let o = build_with(&src, &kernel, &out);
    let total = started.elapsed();
    let rounds = kernel.0.borrow();
    let kernel_time: Duration = rounds.iter().sum();
    println!(
        "scale: build {:?} in {} rounds, {:.2} s in all ({:.2} s in the kernel, {:.1} ms checking and lowering)",
        o.status(),
        o.rounds(),
        total.as_secs_f64(),
        kernel_time.as_secs_f64(),
        (total - kernel_time).as_secs_f64() * 1000.0
    );
    for (i, t) in rounds.iter().enumerate() {
        println!("  round {}: kernel {:.2} s", i + 1, t.as_secs_f64());
    }
    for f in o.features() {
        println!("  {} {:?} {:?}", f.label, f.source, f.facts.euler);
    }
    if let Some(k) = o.kernel() {
        println!("  kernel worker: {}", k.worker);
        println!(
            "  body: valid {}, solids {}, volume {:.4}",
            k.valid, k.solids, k.volume
        );
    }
    for f in o.failures() {
        println!("  failure: {f:?}");
    }
    std::process::exit(i32::from(o.status() != Status::Built));
}
