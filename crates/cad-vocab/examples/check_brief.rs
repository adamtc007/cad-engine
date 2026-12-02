//! Checks a brief standing by itself and prints its report (T8.8,
//! cad-core-050): the tree, the connections, where the design stands, the
//! boxes and the verdicts for each state and alternative, side by side, and
//! the open questions. No kernel. Run by `scripts/check-brief.sh <path>`.
//!
//! Exit 0 when the brief checks, a limit not met included (a breach is a
//! report, not an error); 1 when it is refused, each refusal printed at its
//! line; 2 when the file cannot be read. How long the check took goes to
//! stderr.

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: tool code

use std::process::ExitCode;
use std::time::Instant;

use cad_vocab::api::{brief::printed, check::check, lexicon::Lexicon};

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: check_brief <brief.cad>");
        return ExitCode::from(2);
    };
    let source = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("check_brief: {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let lexicon = Lexicon::base().expect("the base lexicon");
    let t = Instant::now();
    let report = printed(&check(&source, &lexicon));
    let took = t.elapsed();
    eprintln!(
        "check_brief: {path} checked in {:.2} ms",
        took.as_secs_f64() * 1000.0
    );
    match report {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(text) => {
            print!("{text}");
            ExitCode::from(1)
        }
    }
}
