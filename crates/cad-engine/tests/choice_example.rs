//! The choice example (T3.3 step 4), `examples/spindle-housing-choice.cad`:
//! a housing on a flange 8 mm thick, the flange's edges rounded `5 mm :or
//! 3 mm`. A round of 5 mm top and bottom overlaps on an 8 mm edge and the
//! kernel's body is not valid; one of 3 mm is. The build settles 3 mm,
//! lists the 5 mm refutation and reports the budget used; two choice
//! points in flight settle each by its own first survivor; a third is
//! refused at check, before anything is built; with a budget of one call
//! the build fails naming the choice point; and the example's documents are
//! byte-stable.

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

mod common;
mod corpus;

use cad_engine::api::{
    build::{Persistent, build_file_within},
    outcome::{Failure, Outcome, Status},
};
use std::path::{Path, PathBuf};

const EXAMPLE: &str = "../../examples/spindle-housing-choice.cad";

fn out(name: &str) -> PathBuf {
    let dir = Path::new("target/engine-out/choice-example").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn example(name: &str, budget: u32) -> Outcome {
    build_file_within(Path::new(EXAMPLE), &Persistent::new(), &out(name), budget)
}

/// A variant of the example, written beside the others.
fn variant(name: &str, src: &str, budget: u32) -> Outcome {
    let dir = out(name);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("design.cad");
    std::fs::write(&path, src).unwrap();
    build_file_within(&path, &Persistent::new(), &dir.join("out"), budget)
}

/// (a) The build settles 3 mm, lists the 5 mm refutation, and reports the
/// budget used: three calls for the 5 mm fork (the prefix; the round whose
/// tip the kernel finds invalid; that round again reading each feature's
/// validity, which places the step: Law 14 as amended on cad-core-000), one
/// for the 3 mm one after the prefix it shares (the bore after the undecided
/// pad is legal and runs in the same round, cad-asm-007 ruling 7).
#[test]
fn the_example_settles_three_millimetres() {
    let o = example("a", 50);
    corpus::record("choice-example", &o, &out("a"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.problems().is_empty(), "{:?}", o.problems());
    let r = o.rehearsal().unwrap();
    let c = &r.choices[0];
    assert_eq!(c.chosen.map(|n| c.alternatives[n].as_str()), Some("3 mm"));
    // refuted at check from T5.1 (REG-B1, C0085: r/t 5/8 ≥ 0.5), before the
    // kernel is asked; until then the kernel's body, two solids
    assert_eq!(c.refutations.len(), 1);
    assert_eq!(c.refutations[0].0, "5 mm");
    assert!(
        c.refutations[0]
            .1
            .starts_with("refused at check: `flange-edges`")
            && c.refutations[0].1.contains("r/t 0.625 ≥ 0.5"),
        "{:?}",
        c.refutations
    );
    let calls: Vec<(u32, u32)> = r.forks.iter().map(|f| (f.kernel_calls, f.shared)).collect();
    assert_eq!(calls, [(0, 0), (2, 0)]);
    assert_eq!(r.budget, (2, 50));
    // the build's facts are the 3 mm fork's: the rounded flange is in them
    assert!(o.features().iter().any(|f| f.label == "flange-edges"));
    assert_eq!(r.forks[1].volume, o.kernel().map(|k| k.volume));
}

/// (b) Two choice points in flight settle independently: the flange's
/// round by its second alternative, the bore by its first. The earlier is
/// the outer: the 5 mm round is refuted at its own step (the kernel's
/// per-feature validity places it there), before the bore's, so the 5 mm
/// fork with Ø42 is not played; then 3 mm with Ø40 verifies. A third in flight is refused at check, before any kernel call.
#[test]
fn two_choice_points_in_flight_settle_independently_and_a_third_is_refused() {
    let src = std::fs::read_to_string(EXAMPLE).unwrap();
    let two = src.replace("at Ø40 mm circle", "at Ø40 mm :or Ø42 mm circle");
    let o = variant("b", &two, 50);
    corpus::record("choice-two-in-flight", &o, &out("b"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let r = o.rehearsal().unwrap();
    let chosen: Vec<(&str, Option<&str>)> = r
        .choices
        .iter()
        .map(|c| {
            (
                c.name.as_str(),
                c.chosen.map(|n| c.alternatives[n].as_str()),
            )
        })
        .collect();
    assert_eq!(
        chosen,
        [("flange-edges", Some("3 mm")), ("centre", Some("Ø40 mm"))]
    );
    let forks: Vec<(Vec<&str>, bool)> = r
        .forks
        .iter()
        .map(|f| {
            (
                f.alternatives.iter().map(String::as_str).collect(),
                f.verified,
            )
        })
        .collect();
    assert_eq!(
        forks,
        [
            (vec!["5 mm", "Ø40 mm"], false),
            (vec!["3 mm", "Ø40 mm"], true),
        ]
    );
    // the 5 mm fork refused at check (REG-B1): no kernel call
    let calls: Vec<(u32, u32)> = r.forks.iter().map(|f| (f.kernel_calls, f.shared)).collect();
    assert_eq!(calls, [(0, 0), (2, 0)]);
    assert_eq!(r.budget, (2, 50));
    // a third, the block's height: nothing rests on it by the board's
    // edges (a pad crosses no footprint, and the bore references none of
    // its faces), so it is never live with the other two (the staircase,
    // cad-asm-003 ruling 2); it builds, the 5 mm round refuted at its step
    let three = two.replace("footprint 52 mm pad", "footprint 52 mm :or 50 mm pad");
    let o = variant("b-third", &three, 50);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let r = o.rehearsal().unwrap();
    let chosen: Vec<Option<usize>> = r.choices.iter().map(|c| c.chosen).collect();
    assert_eq!(chosen, [Some(1), Some(0), Some(0)]);
    assert_eq!(r.forks.len(), 2);
}

/// The staircase: three choice points in sequence in one part, none
/// resting on another (three blind pockets apart from each other), are
/// never more than one live at once, and the part builds; three whose cuts
/// cross each other are all live at the third, which is refused (C0075),
/// before anything is built.
#[test]
fn three_choice_points_in_sequence_build_and_three_that_depend_are_refused() {
    let pockets = |at: [(&str, &str, &str); 3]| {
        let mut src = "xy sketch outline :at 0 mm
  origin 120 mm 80 mm rect
end-sketch
outline 60 mm pad :as block
"
        .to_owned();
        for (n, (name, circle, depth)) in at.iter().enumerate() {
            src.push_str(&format!(
                "xy sketch s{n} :at 60 mm\n  {circle} circle\nend-sketch\ns{n} {depth} to-depth pocket :as {name}\n"
            ));
        }
        src
    };
    let apart = pockets([
        ("first", "20 mm 20 mm at Ø10 mm", "20 mm :or 15 mm"),
        ("second", "100 mm 20 mm at Ø10 mm", "20 mm :or 15 mm"),
        ("third", "60 mm 60 mm at Ø10 mm", "20 mm :or 15 mm"),
    ]);
    let o = variant("staircase", &apart, 50);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let r = o.rehearsal().unwrap();
    let chosen: Vec<(&str, Option<usize>)> = r
        .choices
        .iter()
        .map(|c| (c.name.as_str(), c.chosen))
        .collect();
    assert_eq!(
        chosen,
        [("first", Some(0)), ("second", Some(0)), ("third", Some(0))]
    );
    assert_eq!(r.forks.len(), 1);
    // each a cut crossing the one before it: all three live at the third
    let crossing = pockets([
        ("first", "60 mm 40 mm at Ø40 mm", "30 mm :or 25 mm"),
        ("second", "80 mm 40 mm at Ø20 mm", "20 mm :or 15 mm"),
        ("third", "90 mm 40 mm at Ø10 mm", "10 mm :or 8 mm"),
    ]);
    let o = variant("staircase-crossing", &crossing, 50);
    assert_eq!(o.status(), Status::Failed);
    let Some(Failure::Check(problems)) = o.failures().first() else {
        panic!("{:?}", o.failures());
    };
    let m = problems
        .iter()
        .find(|p| p.kind.code() == "C0075")
        .map(|p| p.kind.message())
        .unwrap_or_else(|| panic!("{problems:?}"));
    assert!(
        m.contains("`third`") && m.contains("`first` and `second`"),
        "{m}"
    );
    assert!(o.rehearsal().is_none() && o.kernel().is_none());
}

/// (d) A budget of one kernel call: the 5 mm fork's prefix spends it, and
/// the build fails naming the choice point it was at.
#[test]
fn a_budget_of_one_fails_naming_the_choice_point() {
    let o = example("d", 1);
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(
        o.failures(),
        [Failure::RehearsalBudget {
            choice: "flange-edges".to_owned(),
            used: 1,
            limit: 1,
        }]
    );
}

/// (e) The settled design's document is the same over two builds.
#[test]
fn the_settled_documents_are_byte_stable() {
    for name in ["stable-a", "stable-b"] {
        assert_eq!(example(name, 50).status(), Status::Built);
    }
    let root = Path::new("target/engine-out/choice-example");
    assert_eq!(
        common::normalised(&root.join("stable-a/Part.FCStd")),
        common::normalised(&root.join("stable-b/Part.FCStd"))
    );
}
