//! The profile-term census (T5.5; T5 rulings on cad-core-035-R3, ruling 1): the
//! designs the tier-3 walk generates (the ones Appendix B is drawn from), built
//! on Fusion, every step held to the board's prediction on the profile Fusion
//! reports and to the STEP Fusion wrote of it. A term that holds on one design
//! and not the others is a finding, not a term. Written as a table by term (the
//! step's kind and profile), `target/fusion-out/profile-census.tsv`; the run
//! asserts that no step is contradicted, and names the ones that are.
//! Ignored: a live Fusion (`CAD_FUSION=1`), at the exit.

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
)] // AGENTS rule 7: test code

#[path = "../../cad-vocab/tests/walk/mod.rs"]
mod walk;

use cad_board::api::ledger::KernelProfile;
use cad_engine::api::{
    build::{build, build_with},
    outcome::{Failure, Source},
};
use cad_fusion::api::{FusionKernel, Worker, port_file};
use cad_vocab::api::lexicon::Lexicon;
use std::collections::BTreeMap;
use std::path::Path;

const SEED: u64 = 20_261_024;
const DEPTH: usize = 14;

/// How many designs: `DIFFERENTIAL_PARTS`, else 60, as the differential run.
fn parts() -> u64 {
    std::env::var("DIFFERENTIAL_PARTS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(60)
}

#[derive(Default)]
struct Term {
    steps: usize,
    predicted: usize,
    settled: usize,
    designs: std::collections::BTreeSet<u64>,
}

/// The word a step was made by: the last before `:as <label>` in the source.
fn word_of(src: &str, label: &str) -> String {
    let tail = format!(":as {label}");
    src.lines()
        .find(|l| l.trim_end().ends_with(&tail))
        .and_then(|l| l.trim_end().strip_suffix(&tail))
        .and_then(|l| l.split_whitespace().last())
        .unwrap_or("?")
        .to_owned()
}

/// What a failure is, by kind and by the word it is at, no numbers.
fn class(f: &Failure, src: &str) -> String {
    match f {
        Failure::Mismatch { feature, .. } => {
            format!("counts contradicted at {}", word_of(src, feature))
        }
        Failure::StepContradicts { feature, why } => format!(
            "STEP differs from the B-rep at {}: {}",
            word_of(src, feature),
            if why.contains("ends a seam inside no edge") {
                "a seam ends inside no edge"
            } else {
                "other"
            }
        ),
        Failure::Kernel(m) => format!(
            "the kernel refuses: {}",
            [
                "Through All Extrude",
                "ASM_BL_UNFIN_SHEET",
                "SELF_INTERSECTS",
                "ASM_",
            ]
            .into_iter()
            .find(|k| m.contains(k))
            .unwrap_or("other")
        ),
        Failure::Feature { state, .. } => {
            format!(
                "a feature not built: {}",
                state.split('!').next().unwrap_or("")
            )
        }
        Failure::Export { path, .. } => format!(
            "an export not written: .{}",
            path.rsplit('.').next().unwrap_or("?")
        ),
        Failure::Check(ps) => format!(
            "refused at check: {}",
            ps.iter()
                .find(|p| p.is_error())
                .map_or("?".to_owned(), |p| p.kind.code().to_owned())
        ),
        Failure::Lexicon(_)
        | Failure::Lower(_)
        | Failure::SubstrateDrift(_)
        | Failure::Sketch { .. }
        | Failure::Body { .. }
        | Failure::Frame { .. }
        | Failure::NoCounts { .. }
        | Failure::Unbalanced { .. }
        | Failure::Unsettled(_)
        | Failure::Drawing { .. }
        | Failure::Instance { .. }
        | Failure::Read { .. }
        | Failure::Part { .. }
        | Failure::DimensionMismatch { .. }
        | Failure::NoSurvivor { .. }
        | Failure::LoopOpen { .. }
        | Failure::RehearsalBudget { .. } => format!("{f:?}")
            .split(['(', ' ', '{'])
            .next()
            .unwrap_or("?")
            .to_owned(),
    }
}

#[test]
#[ignore = "drives a live Fusion for every generated design: CAD_FUSION=1, at the exit"]
fn every_profile_term_holds_across_the_generated_designs() {
    if std::env::var("CAD_FUSION").as_deref() != Ok("1") || !port_file().is_file() {
        eprintln!("skipped: CAD_FUSION is not 1, or no add-in's port file");
        return;
    }
    let lexicon = Lexicon::base().unwrap();
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fusion-out");
    let root = base.join("census-generated");
    let _ = std::fs::remove_dir_all(&root);
    let mut terms: BTreeMap<String, Term> = BTreeMap::new();
    // by class: the designs Fusion has it at, and the designs OCCT has it at too
    let mut classes: BTreeMap<String, (Vec<u64>, Vec<u64>)> = BTreeMap::new();
    let mut rows = String::from("design\tFusion\tOCCT\tFusion's failures (classes)\n");
    let mut built = 0usize;
    let mut failures = String::new();
    for k in 0..parts() {
        let src = walk::part(SEED + k, DEPTH, &lexicon).source();
        if src.is_empty() {
            continue;
        }
        let out = root.join(format!("gen-{k}"));
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("design.cad"), &src).unwrap();
        let kernel = FusionKernel::new(Worker::new(port_file()));
        let o = build_with(&src, &kernel, &out.join("fusion"));
        let occt = build(&src, &out.join("occt"));
        built += 1;
        for f in o.features() {
            let t = terms
                .entry(format!("{} | {}", f.record.kind(), f.record.profile()))
                .or_default();
            t.steps += 1;
            t.designs.insert(k);
            match f.source {
                Source::Predicted => t.predicted += 1,
                Source::Settled => t.settled += 1,
            }
        }
        let mine: Vec<String> = o.failures().iter().map(|f| class(f, &src)).collect();
        let theirs: Vec<String> = occt.failures().iter().map(|f| class(f, &src)).collect();
        for c in &mine {
            let e = classes.entry(c.clone()).or_default();
            e.0.push(k);
            if theirs.contains(c) {
                e.1.push(k);
            }
        }
        for f in occt.failures() {
            failures.push_str(&format!(
                "gen-{k}\tOCCT: {}\n",
                format!("{f:?}").replace('\n', " ")
            ));
        }
        for f in o.failures() {
            failures.push_str(&format!(
                "gen-{k}\t{}\n",
                format!("{f:?}").replace('\n', " ")
            ));
        }
        rows.push_str(&format!(
            "gen-{k}\t{:?}\t{:?}\t{}\n",
            o.status(),
            occt.status(),
            mine.join("; ")
        ));
    }
    let mut table =
        String::from("term (kind | profile of the step)\tsteps\tdesigns\tpredicted\tsettled\n");
    for (name, t) in &terms {
        table.push_str(&format!(
            "{name}\t{}\t{}\t{}\t{}\n",
            t.steps,
            t.designs.len(),
            t.predicted,
            t.settled
        ));
    }
    let mut by_class =
        String::from("class of failure on Fusion\tdesigns\talso on OCCT\tfirst designs\n");
    for (c, (f, both)) in &classes {
        by_class.push_str(&format!(
            "{c}\t{}\t{}\t{}\n",
            f.len(),
            both.len(),
            f.iter()
                .take(6)
                .map(|k| format!("gen-{k}"))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("profile-census.tsv"), &table).unwrap();
    std::fs::write(base.join("profile-census-designs.tsv"), &rows).unwrap();
    std::fs::write(base.join("profile-census-classes.tsv"), &by_class).unwrap();
    std::fs::write(base.join("profile-census-failures.tsv"), &failures).unwrap();
    eprintln!("census: {built} designs (seed {SEED}, depth {DEPTH})");
    eprint!("{table}\n{by_class}");
    // `Unseamed.verified()` may be true only if no step is contradicted (a count or a
    // STEP that differs); a design that stops for another reason (a refusal, an
    // export) has not shown its later steps, so nothing contradicted is necessary,
    // not yet sufficient, and the flag is set by the box that clears them
    let contradicted: usize = classes
        .iter()
        .filter(|(c, _)| c.starts_with("counts contradicted") || c.starts_with("STEP differs"))
        .map(|(_, (f, _))| f.len())
        .sum();
    assert!(
        !KernelProfile::Unseamed.verified() || contradicted == 0,
        "Unseamed.verified() says the census holds, and it does not: {by_class}"
    );
}
