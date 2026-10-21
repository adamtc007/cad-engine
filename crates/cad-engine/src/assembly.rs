//! An assembly's build (T3.1; ruling 7 on cad-asm-000). Each part it names is
//! checked and built from its own file as its own design, into a directory of
//! its own under the build's (`parts::part_dir`); then the assembly is checked
//! again with what those builds recorded, and only that is on its board. A part
//! whose own build is Partial makes the assembly Partial; one that failed makes
//! it Failed, with that build's failures.

use std::collections::BTreeMap;
use std::path::Path;

use cad_vocab::api::{Lexicon, Parts, Problem, Report, check, check_assembly};

use crate::build::{failed, is_gap_refusal, legal_moves, rounds};
use crate::kernel::Kernel;
use crate::outcome::{Failure, Outcome, Status, dimensions, interfaces};
use crate::parts::{part_dir, part_facts};

pub(crate) fn build(
    source: &str,
    first: &Report,
    lexicon: &Lexicon,
    base: &Path,
    kernel: &dyn Kernel,
    out_dir: &Path,
) -> Outcome {
    let mut parts = Parts::new();
    let mut failures = Vec::new();
    // each file once, however many parts are made from it
    let mut built: BTreeMap<&str, Status> = BTreeMap::new();
    for pf in first.part_files() {
        if built.contains_key(pf.file.as_str()) {
            continue;
        }
        let failure = |why: String, failures: Vec<Failure>| Failure::Part {
            name: pf.name.clone(),
            file: pf.file.clone(),
            why,
            failures,
        };
        let path = base.join(&pf.file);
        let src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                failures.push(failure(
                    format!("cannot read {}: {e}", path.display()),
                    Vec::new(),
                ));
                continue;
            }
        };
        if !check(&src, lexicon).part_files().is_empty() {
            failures.push(failure(
                "it names parts of its own: a sub-assembly, which is not yet a word (an explicit gap)"
                    .to_owned(),
                Vec::new(),
            ));
            continue;
        }
        let o = rounds(&src, kernel, &part_dir(out_dir, &pf.file));
        built.insert(pf.file.as_str(), o.status());
        match part_facts(&o, &src) {
            Some(facts) => {
                parts.insert(pf.file.clone(), facts);
            }
            None if o.status() == Status::Failed => failures.push(failure(
                "its own build failed".to_owned(),
                o.failures().to_vec(),
            )),
            None => failures.push(failure(
                "its own build reported no body".to_owned(),
                Vec::new(),
            )),
        }
    }
    let rep = check_assembly(source, lexicon, &parts);
    let errors: Vec<Problem> = rep
        .problems()
        .iter()
        .filter(|p| p.is_error() || is_gap_refusal(p))
        .cloned()
        .collect();
    if !errors.is_empty() {
        failures.insert(0, Failure::Check(errors));
    }
    if !failures.is_empty() {
        return failed(rep, failures, 1);
    }
    // `Built` means the whole design is built: a part whose own build is
    // Partial, a tbd part, or any other open question makes it Partial
    let partial = built.values().any(|s| *s == Status::Partial);
    let status = if partial || !rep.queries().is_empty() {
        Status::Partial
    } else {
        Status::Built
    };
    Outcome {
        status,
        failures: Vec::new(),
        legal_moves: legal_moves(rep.board()),
        interfaces: interfaces(rep.board()),
        dimensions: dimensions(rep.board()),
        exports: Vec::new(),
        queries: rep.queries().to_vec(),
        kernel: None,
        features: Vec::new(),
        problems: rep.problems().to_vec(),
        unpredicted: rep.unpredicted(),
        settled: rep.settled().to_vec(),
        errored: rep.errored().to_vec(),
        board: rep.into_board(),
        dof: Vec::new(),
        rounds: 1,
        rendered: None,
        topology: None,
    }
}
