//! The made base plate of the T3 exit's volume run at a given number of
//! seats (cad-asm-007 ruling 5: the topology report's cost), each built
//! headless and each kernel round timed. `--face` sketches the seats on the
//! plate's top face instead of on `xy` at its height (cad-asm-007 ruling 7:
//! a face sketch after an undecided cut waits for the kernel, never refused).
//!
//!     cargo run --release -p cad-engine --example plates -- 10 15 20 25 50
//!     cargo run --release -p cad-engine --example plates -- --face 10
//!     cargo run --release -p cad-engine --example plates -- --face --check 10
//!
//! `--check` checks each without the kernel and lists what the checker says.
//! `--again` builds each a second time into the same directory, unchanged:
//! with `CAD_RUN_CACHE=on` the second is answered from the runs the first
//! kept on disk (cad-core-001 step 3).
//!
//! Each build's last script is left in `target/plates/<seats>/`.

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

/// The headless kernel, each run timed.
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

/// A deck 220 mm a seat, and at each seat four Ø8 holes through it.
fn plate(seats: usize, on_face: bool) -> String {
    let mut s = format!(
        "\\ A made base plate: a deck and {seats} bolt-pattern seats.\n\
         xy sketch outline :at 0 mm\n  origin {} mm 220 mm rect\nend-sketch\n\
         outline 20 mm pad :as plate\n",
        220 * seats
    );
    for k in 0..seats {
        let (x, y) = (20 + 220 * k, 20);
        if on_face {
            s.push_str(&format!(
                "plate top-of sketch holes-{k} :from lower-left :at 0 mm\n"
            ));
        } else {
            s.push_str(&format!("xy sketch holes-{k} :at 20 mm\n"));
        }
        for (dx, dy) in [(20, 15), (100, 15), (20, 65), (100, 65)] {
            s.push_str(&format!("  {} mm {} mm at Ø8 mm circle\n", x + dx, y + dy));
        }
        s.push_str(&format!(
            "end-sketch\nholes-{k} through pocket :as bolted-{k}\n"
        ));
    }
    s.push_str("plate top-of expose :kind face :as deck\n");
    for k in 0..seats {
        s.push_str(&format!(
            "bolted-{k} walls-of expose :kind bolt-pattern :nominal Ø8 mm :count 4 off :across 80 mm :by 50 mm :as seat-{k}\n"
        ));
    }
    s
}

fn main() {
    let (mut on_face, mut check_only, mut again) = (false, false, false);
    let mut sizes = Vec::new();
    for a in std::env::args().skip(1) {
        if a == "--face" {
            on_face = true;
        } else if a == "--check" {
            check_only = true;
        } else if a == "--again" {
            again = true;
        } else {
            sizes.push(a.parse::<usize>().expect("a number of seats"));
        }
    }
    let mut failed = false;
    for seats in sizes {
        if check_only {
            let lexicon = Lexicon::base().expect("lexicon");
            let r = check(&plate(seats, on_face), &lexicon);
            println!(
                "plates: {seats} seats checked: {} problems, {} errors",
                r.problems().len(),
                r.problems().iter().filter(|p| p.is_error()).count()
            );
            for p in r.problems() {
                println!(
                    "  {} line {}: {}",
                    p.kind.code(),
                    p.loc.line,
                    p.kind.message()
                );
            }
            continue;
        }
        let out = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/plates")
            .join(seats.to_string());
        let _ = std::fs::remove_dir_all(&out);
        for pass in 0..(1 + usize::from(again)) {
            let kernel = Timed(RefCell::new(Vec::new()), Persistent::new());
            let started = Instant::now();
            let o = build_with(&plate(seats, on_face), &kernel, &out);
            let total = started.elapsed();
            let rounds = kernel.0.borrow();
            let in_kernel: Duration = rounds.iter().sum();
            let each: Vec<String> = rounds
                .iter()
                .map(|t| format!("{:.2}", t.as_secs_f64()))
                .collect();
            let b = o.budget();
            println!(
                "plates: {seats} seats{}{}: {:?} in {} rounds, {:.2} s ({:.2} s in the kernel: {} s; calls {}, kept {})",
                if on_face { " on the face" } else { "" },
                if pass > 0 { ", again" } else { "" },
                o.status(),
                o.rounds(),
                total.as_secs_f64(),
                in_kernel.as_secs_f64(),
                each.join(" + "),
                b.used,
                b.kept
            );
            for f in o.failures() {
                println!("  failure: {f:?}");
            }
            failed |= o.status() != Status::Built;
        }
    }
    std::process::exit(i32::from(failed));
}
