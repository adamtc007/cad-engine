//! Checks a brief standing by itself and prints its report (T8.8,
//! cad-core-050): the tree, the connections, where the design stands, the
//! boxes and the verdicts for each state and alternative, side by side, and
//! the open questions. No kernel. Run by `scripts/check-brief.sh <path>`.
//!
//! Exit 0 when the brief checks, a limit not met included (a breach is a
//! report, not an error); 1 when it is refused, each refusal printed at its
//! line; 2 when the file cannot be read. How long the check took goes to
//! stderr.
//!
//! The V&S the product names (`:vision-and-scope`, cad-core-056) is read
//! here, from beside the brief's file, and its text handed to the report;
//! a file not read is reported as not found.
//!
//! The domain a design names (`:domain`, cad-core-079) is read and checked
//! here, from beside the brief's file and within the project (the nearest
//! directory above the brief holding `.git`, else the current directory),
//! and the report has its domain section; a domain not read, outside the
//! project, refused or no domain refuses the design.
//!
//! With `--rests-on <section>`, `--rests-on nothing` or `--chosen`
//! (cad-core-056), the list alone: the statements resting on that section
//! and the modules whose capability does; the statements that say neither;
//! each thing chosen, with its text. Asked a section of a domain, the
//! designs made from it in the project (each `.cad` file whose product line
//! names this domain, or a version of it beside it) are read here, and each
//! whose own part of the V&S the section is is named (cad-core-085).
//!
//! With `--trail <path>` (cad-core-109; rulings on cad-core-102, question
//! 7), a statement's trail: the node or connection at the path, then each
//! thing its path is under up to its capability's `:provides`, each step's
//! `:rests-on`, said or inherited, and what it serves.
//!
//! With `--against <V&S>` (cad-core-061), the delta between the V&S the
//! brief names and the version given, section by section: one line for
//! each section, how it reads (differently, gone, new, the same) and how
//! many statements rest on it (cad-core-062). With `--in-full`, the whole:
//! the sections that read differently with the statements resting on each,
//! those gone with the statements left resting on nothing, those new, and
//! how many read the same. Exit 2 where either version is not read.
//!
//! With `--against <domain.cad>` (cad-core-080), asked of a design that
//! names its domain: the delta between that domain, read from beside the
//! brief within the project, and the version given, statement by statement
//! by verb and path, each with the design's statements at that path: the
//! later version by its file's name as it is, the earlier as it was,
//! whichever is asked (cad-core-097). Asked of a domain, the delta between
//! it and the version given, read the same way (cad-core-096). A
//! design whose domain has a later version beside it (`<name>_v<n>.cad`,
//! by the version in the name) says so in one line of its report.
//!
//! With `--sheets <dir>` (cad-core-051), a brief that checks also has its
//! boxes drawn: one SVG per state and alternative, written into the
//! directory (made if it is not there), their paths printed after the
//! report.

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: tool code

use std::process::ExitCode;
use std::time::Instant;

use cad_vocab::api::{
    brief::{
        domain::{designs_made_from, domain_delta, later_version, listed_with_designs, nouns},
        print::{Asking, delta, in_flat_form, in_nested_form, printed_beside_later},
        sheet::sheets,
    },
    check::check,
    lexicon::Lexicon,
};

const USAGE: &str = "usage: check_brief <brief.cad> [--sheets <dir> | --rests-on <section>|nothing | --chosen | --trail <path> | --against <V&S> [--in-full] | --against <domain.cad> | --print nested|flat]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [path, flag, form] = args.as_slice()
        && flag == "--print"
    {
        return print(path, form);
    }
    let in_full = args.last().is_some_and(|a| a == "--in-full");
    let said: Vec<&String> = args.iter().filter(|a| *a != "--in-full").collect();
    if let [path, flag, other] = said.as_slice()
        && *flag == "--against"
    {
        if other.ends_with(".cad") {
            return against_domain(path, other);
        }
        return against(path, other, in_full);
    }
    let (path, sheets_dir, asking) = match args.as_slice() {
        [path] => (path.clone(), None, None),
        [path, flag, dir] if flag == "--sheets" => (path.clone(), Some(dir.clone()), None),
        [path, flag, s] if flag == "--rests-on" && s == "nothing" => {
            (path.clone(), None, Some(Asking::Nothing))
        }
        [path, flag, s] if flag == "--rests-on" => {
            (path.clone(), None, Some(Asking::RestsOn(s.clone())))
        }
        [path, flag] if flag == "--chosen" => (path.clone(), None, Some(Asking::Chosen)),
        [path, flag, p] if flag == "--trail" => {
            (path.clone(), None, Some(Asking::Trail(p.clone())))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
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
    let checked = check(&source, &lexicon);
    if let Some(asking) = asking {
        // asked of a domain, the designs made from it (cad-core-085)
        let found = if nouns(&checked, None).is_ok() {
            designs_in_project(&path, &lexicon)
        } else {
            Vec::new()
        };
        let designs: Vec<(&str, &cad_vocab::api::check::Report)> =
            found.iter().map(|(f, r, _)| (f.as_str(), r)).collect();
        let list = listed_with_designs(&checked, &asking, &designs);
        eprintln!(
            "check_brief: {path} checked in {:.2} ms",
            t.elapsed().as_secs_f64() * 1000.0
        );
        return match list {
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
    // the V&S the product names, read from beside the brief's file
    // (cad-core-056): api::brief is given its text, never a path to open
    let vs = checked
        .concept()
        .and_then(|c| c.vision_and_scope())
        .and_then(|v| {
            let at = std::path::Path::new(&path)
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."));
            std::fs::read_to_string(at.join(v)).ok()
        });
    // the domain the design names (cad-core-079): read and checked here,
    // within the project; api::brief compares, never opens a file
    let named = checked.concept().and_then(|c| c.domain());
    let found = named.and_then(|d| within_project(&path, d));
    let domain = found
        .as_ref()
        .and_then(|at| std::fs::read_to_string(at).ok())
        .map(|text| check(&text, &lexicon));
    // a later version beside it (cad-core-080), by the version in its name
    let later = named.zip(found.as_ref()).and_then(|(n, at)| {
        let beside: Vec<String> = std::fs::read_dir(at.parent()?)
            .ok()?
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .collect();
        later_version(n, &beside)
    });
    let report = printed_beside_later(&checked, vs.as_deref(), domain.as_ref(), later.as_deref());
    let took = t.elapsed();
    eprintln!(
        "check_brief: {path} checked in {:.2} ms",
        took.as_secs_f64() * 1000.0
    );
    match report {
        Ok(text) => {
            print!("{text}");
            let Some(dir) = sheets_dir else {
                return ExitCode::SUCCESS;
            };
            let drawing = Instant::now();
            let drawn_sheets = checked.concept().map(sheets).unwrap_or_default();
            let took_drawing = drawing.elapsed();
            let dir = std::path::Path::new(&dir);
            if let Err(e) = std::fs::create_dir_all(dir) {
                eprintln!("check_brief: {}: {e}", dir.display());
                return ExitCode::from(2);
            }
            println!("sheets");
            for (name, svg) in drawn_sheets {
                let file = dir.join(format!("{name}.svg"));
                if let Err(e) = std::fs::write(&file, svg) {
                    eprintln!("check_brief: {}: {e}", file.display());
                    return ExitCode::from(2);
                }
                println!("  {}", file.display());
            }
            eprintln!(
                "check_brief: sheets drawn in {:.2} ms",
                took_drawing.as_secs_f64() * 1000.0
            );
            ExitCode::SUCCESS
        }
        Err(text) => {
            print!("{text}");
            ExitCode::from(1)
        }
    }
}

/// The delta between the V&S the brief at `path` names, read from beside
/// it, and the version at `other` (cad-core-061).
fn against(path: &str, other: &str, in_full: bool) -> ExitCode {
    let read = |p: &std::path::Path| std::fs::read_to_string(p);
    let source = match read(std::path::Path::new(path)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("check_brief: {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let given = match read(std::path::Path::new(other)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("check_brief: {other}: {e}");
            return ExitCode::from(2);
        }
    };
    let lexicon = Lexicon::base().expect("the base lexicon");
    let t = Instant::now();
    let checked = check(&source, &lexicon);
    let named = checked
        .concept()
        .and_then(|c| c.vision_and_scope())
        .map(|v| {
            std::path::Path::new(path)
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join(v)
        });
    let named_text = match &named {
        Some(at) => match read(at) {
            Ok(s) => s,
            Err(e) => {
                eprintln!(
                    "check_brief: {}, the V&S the brief names: {e}",
                    at.display()
                );
                return ExitCode::from(2);
            }
        },
        None => String::new(),
    };
    let answer = delta(&checked, &named_text, &given, other).map(|d| d.printed(None, in_full));
    eprintln!(
        "check_brief: {path} against {other} in {:.2} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    match answer {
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

/// The delta between the domain the design at `path` names, read from
/// beside it within the project, and the version at `other` (cad-core-080);
/// where `path` is a domain, between it and `other` (cad-core-096).
fn against_domain(path: &str, other: &str) -> ExitCode {
    let read = |p: &std::path::Path| std::fs::read_to_string(p);
    let (source, given) = match (
        read(std::path::Path::new(path)),
        read(std::path::Path::new(other)),
    ) {
        (Ok(s), Ok(g)) => (s, g),
        (Err(e), _) => {
            eprintln!("check_brief: {path}: {e}");
            return ExitCode::from(2);
        }
        (_, Err(e)) => {
            eprintln!("check_brief: {other}: {e}");
            return ExitCode::from(2);
        }
    };
    // a drawn design realises a design, and is made from no domain
    if source
        .lines()
        .any(|l| l.trim_start().starts_with("brief \""))
    {
        print!(
            "no delta\n  {path} is a drawn design: a design made from a domain is a brief; ask it of the brief\n"
        );
        return ExitCode::from(1);
    }
    let lexicon = Lexicon::base().expect("the base lexicon");
    let t = Instant::now();
    let checked = check(&source, &lexicon);
    let named = checked.concept().and_then(|c| c.domain());
    let named_text = match named.map(|d| (d, within_project(path, d))) {
        Some((_, Some(at))) => match read(&at) {
            Ok(s) => s,
            Err(e) => {
                eprintln!(
                    "check_brief: {}, the domain the design names: {e}",
                    at.display()
                );
                return ExitCode::from(2);
            }
        },
        Some((d, None)) => {
            eprintln!(
                "check_brief: {d}, the domain the design names, is not found within the project"
            );
            return ExitCode::from(2);
        }
        None => String::new(),
    };
    let answer = domain_delta(
        &checked,
        path,
        &check(&named_text, &lexicon),
        &check(&given, &lexicon),
        other,
    );
    eprintln!(
        "check_brief: {path} against {other} in {:.2} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    match answer {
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

/// The file `named` from beside the brief at `brief`, where it lies within
/// the project: the nearest directory above the brief holding `.git`, else
/// the current directory. `None` where it is not found or lies outside.
fn within_project(brief: &str, named: &str) -> Option<std::path::PathBuf> {
    let here = std::fs::canonicalize(brief).ok()?;
    let at = std::fs::canonicalize(here.parent()?.join(named)).ok()?;
    let root = here
        .ancestors()
        .skip(1)
        .find(|d| d.join(".git").exists())
        .map(std::path::Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())?;
    at.starts_with(&root).then_some(at)
}

/// The designs made from the domain at `domain` in the project (the nearest
/// directory above it holding `.git`, else the current directory), as
/// `designs_made_from` finds them (cad-core-089: the scan, one
/// implementation, the server's too).
fn designs_in_project(
    domain: &str,
    lexicon: &Lexicon,
) -> Vec<(
    String,
    cad_vocab::api::check::Report,
    Option<cad_vocab::api::check::Report>,
)> {
    let Ok(here) = std::fs::canonicalize(domain) else {
        return Vec::new();
    };
    let Some(root) = here
        .ancestors()
        .skip(1)
        .find(|d| d.join(".git").exists())
        .map(std::path::Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())
    else {
        return Vec::new();
    };
    designs_made_from(&here, &root, lexicon)
}

/// `--print nested|flat` (cad-core-103): the brief in that form, to standard
/// output, never in place; each statement the nested print moved from its
/// written place to standard error. A brief that does not check is refused
/// as the report refuses it, and nothing is printed. Either form writes
/// `:allows` in the form that replaces it (cad-core-110), each use left as
/// written named on standard error with its line and why.
fn print(path: &str, form: &str) -> ExitCode {
    if form != "nested" && form != "flat" {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let source = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("check_brief: {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let lexicon = Lexicon::base().expect("the base lexicon");
    let checked = check(&source, &lexicon);
    if !checked.problems().is_empty() {
        println!("refused");
        for p in checked.problems() {
            println!("  {}", p.kind.message());
        }
        return ExitCode::from(1);
    }
    // `:allows` in the form that replaces it, each use left as written
    // said (cad-core-110)
    if form == "flat" {
        let (text, left) = in_flat_form(&source, &lexicon);
        print!("{text}");
        for l in &left {
            eprintln!("check_brief: {l}");
        }
        return ExitCode::SUCCESS;
    }
    let (text, moved) = in_nested_form(&source, &lexicon);
    print!("{text}");
    for m in &moved {
        if m.starts_with("not rewritten: ") {
            eprintln!("check_brief: {m}");
        } else {
            eprintln!("check_brief: moved from its written place: {m}");
        }
    }
    ExitCode::SUCCESS
}
