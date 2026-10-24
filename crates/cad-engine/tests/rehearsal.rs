//! Rehearsal over choice points (T3.3 step 3; V&S: Planning and rehearsal,
//! "Limits on rehearsal"): the build forks at a choice point, plays each
//! alternative forward through the rounds, the checker first and then the
//! kernel, and settles the choice by the first alternative in written order
//! whose steps all verify. Every fork is kept with its facts, the chosen one
//! marked; a choice with no survivor fails naming each refutation; the
//! kernel calls are counted against the build's budget, and past it the
//! build fails naming the choice point it was at.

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

mod corpus;

use cad_board::api::board::ChoiceId;
use cad_board::api::core::Ops;
use cad_engine::api::{
    build::{Persistent, build_file_within},
    outcome::{Failure, Outcome, Status},
};
use std::path::Path;

/// A housing on a flange 8 mm thick, the flange's edges rounded: a round
/// of 5 mm top and bottom overlaps on an 8 mm edge, and the kernel's body
/// is not valid; one of 3 mm is.
fn housing(radius: &str) -> String {
    format!(
        "xy sketch base :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
base 8 mm pad :as flange
flange sides-of edges-of horizontal {radius} fillet :as flange-edges
xy sketch footprint :at 8 mm
  20 mm 10 mm at 120 mm 80 mm rect
end-sketch
footprint 52 mm pad :as block
"
    )
}

fn build(name: &str, src: &str, budget: u32) -> Outcome {
    let dir = Path::new("target/engine-out/rehearsal").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("design.cad");
    std::fs::write(&path, src).unwrap();
    build_file_within(&path, &Persistent::new(), &dir.join("out"), budget)
}

/// 5 mm is refuted by the kernel, 3 mm verifies: the build settles 3 mm,
/// keeps the 5 mm fork as evidence, and the board's choice point says so.
#[test]
fn a_choice_settles_by_the_first_alternative_that_verifies() {
    let o = build("settles", &housing("5 mm :or 3 mm"), 50);
    corpus::record(
        "rehearsal-settles",
        &o,
        Path::new("target/engine-out/rehearsal/settles"),
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let r = o.rehearsal().expect("rehearsed");
    let c = &r.choices[0];
    assert_eq!(
        (
            c.name.as_str(),
            c.step.as_str(),
            &c.alternatives[..],
            c.chosen
        ),
        (
            "flange-edges",
            "flange-edges",
            &["5 mm".to_owned(), "3 mm".to_owned()][..],
            Some(1)
        )
    );
    assert_eq!(c.refutations.len(), 1);
    assert_eq!(c.refutations[0].0, "5 mm");
    // refused at check from T5.1 (REG-B1), the kernel never asked
    assert!(c.refutations[0].1.contains("REG-B1"), "{c:?}");
    let forks: Vec<(&[String], bool, bool, &str)> = r
        .forks
        .iter()
        .map(|f| (&f.alternatives[..], f.verified, f.chosen, f.tier))
        .collect();
    assert_eq!(
        forks,
        [
            (&["5 mm".to_owned()][..], false, false, "intent"),
            (&["3 mm".to_owned()][..], true, true, "realised"),
        ]
    );
    // the chosen fork's facts are the build's; the refuted one's volume was never read
    assert_eq!(r.forks[1].volume, o.kernel().map(|k| k.volume));
    assert!(
        r.forks[1]
            .features
            .iter()
            .any(|f| f.label == "flange-edges")
    );
    // the first fork was refused at check and ran no round (REG-B1, T5.1),
    // so the second has no prefix to share (until then: one round served)
    assert_eq!((r.forks[0].kernel_calls, r.forks[1].shared), (0, 0));
    let calls: u32 = r.forks.iter().map(|f| f.kernel_calls).sum();
    assert_eq!(r.budget, (calls, 50));
    let b = o.board();
    let id = b.iter::<ChoiceId>()[0];
    assert_eq!(b.get(id).unwrap().settled(), Some(1));
}

/// Red: a choice none of whose alternatives verify fails the build, naming
/// each with what refuted it.
#[test]
fn a_choice_with_no_survivor_fails_naming_each_refutation() {
    let o = build("no-survivor", &housing("5 mm :or 6 mm"), 50);
    corpus::record(
        "rehearsal-no-survivor",
        &o,
        Path::new("target/engine-out/rehearsal/no-survivor"),
    );
    assert_eq!(o.status(), Status::Failed);
    let [
        Failure::NoSurvivor {
            choice,
            refutations,
        },
    ] = o.failures()
    else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(choice, "flange-edges");
    assert_eq!(refutations.len(), 2);
    assert!(refutations[0].starts_with("5 mm: ") && refutations[1].starts_with("6 mm: "));
    let r = o.rehearsal().unwrap();
    assert_eq!(r.choices[0].chosen, None);
    assert!(r.forks.iter().all(|f| !f.verified && !f.chosen));
}

/// Red: past the build's budget of kernel calls the build fails naming the
/// choice point it was at, with the calls made.
#[test]
fn past_its_budget_the_build_fails_naming_the_choice_point() {
    let o = build("budget", &housing("5 mm :or 3 mm"), 1);
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(
        o.failures(),
        [Failure::RehearsalBudget {
            choice: "flange-edges".to_owned(),
            used: 1,
            limit: 1,
        }]
    );
    assert_eq!(o.rehearsal().unwrap().budget, (1, 1));
}

/// A design with no choice point is not rehearsed, but it has a budget all
/// the same (cad-asm-003 ruling 4): within it, built, its calls reported;
/// at none, refused at its first call, naming no choice point.
#[test]
fn a_design_with_no_choice_point_is_not_rehearsed_but_has_a_budget() {
    let o = build("plain", &housing("3 mm"), 10);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.rehearsal().is_none());
    let b = o.budget();
    assert_eq!(b.limit, 10);
    assert!(b.used >= 1 && b.used <= 10, "{b:?}");
    let o = build("plain-none", &housing("3 mm"), 0);
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(
        o.failures(),
        [Failure::RehearsalBudget {
            choice: String::new(),
            used: 0,
            limit: 0,
        }]
    );
}

/// A plain build answers an unchanged lowered body from its earlier run
/// (cad-asm-003 ruling 5): the interfaces housing's round after its
/// dress-ups' facts are learned asks the kernel again of a body it has run,
/// and is answered from that run, counted as repeated; the document is the
/// one that run wrote.
#[test]
fn a_plain_build_answers_an_unchanged_body_from_its_run() {
    let src = include_str!("../../../examples/spindle-housing-interfaces.cad");
    let o = build("cached", src, 200);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let b = o.budget();
    assert_eq!((b.used, b.limit, b.shared, b.repeated), (4, 200, 0, 1));
    assert!(Path::new("target/engine-out/rehearsal/cached/out/Part.FCStd").is_file());
}
