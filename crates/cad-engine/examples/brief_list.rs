//! What a drawn design's brief rests on, asked of the design (cad-core-058;
//! ruling 6 on cad-core-057), with no kernel: the brief's own list; asked a
//! section, what is drawn under it, the part files those instances are made
//! from, and the designs to rebuild. Run by `scripts/check-brief.sh
//! <design.cad> --rests-on <section>` (or `nothing`, or `--chosen`) where the
//! file is a design that brings its brief in.
//!
//! With `--against <V&S>` (cad-core-061), the delta between the V&S the
//! brief names and the version given, and under each section that reads
//! differently what is drawn under it, the part files and the designs to
//! rebuild.
//!
//! Exit 0 with the list; 1 where the design is refused or brings in no
//! brief, the refusal printed; 2 on a usage error. How long it took goes to
//! stderr.

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: tool code

use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use cad_engine::api::build::{brief_delta, brief_list};
use cad_vocab::api::brief::print::Asking;

const USAGE: &str = "usage: brief_list <design.cad> --rests-on <section>|nothing | --chosen | --against <V&S> [--in-full]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let in_full = args.last().is_some_and(|a| a == "--in-full");
    let against: Vec<&String> = args.iter().filter(|a| *a != "--in-full").collect();
    if let [path, flag, other] = against.as_slice()
        && *flag == "--against"
    {
        let t = Instant::now();
        let answer = brief_delta(Path::new(path), Path::new(other), in_full);
        eprintln!(
            "brief_list: {path} against {other} in {:.2} ms",
            t.elapsed().as_secs_f64() * 1000.0
        );
        return match answer {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(text) => {
                print!("{text}");
                ExitCode::from(1)
            }
        };
    }
    let (path, asking) = match args.as_slice() {
        [path, flag, s] if flag == "--rests-on" && s == "nothing" => (path, Asking::Nothing),
        [path, flag, s] if flag == "--rests-on" => (path, Asking::RestsOn(s.clone())),
        [path, flag] if flag == "--chosen" => (path, Asking::Chosen),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let t = Instant::now();
    let list = brief_list(Path::new(path), &asking);
    eprintln!(
        "brief_list: {path} checked in {:.2} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    match list {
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
