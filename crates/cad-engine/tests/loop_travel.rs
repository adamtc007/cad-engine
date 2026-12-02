//! T8.9 (cad-core-043): a travel that opens a loop is a failure.
//! The loop's mates are verified at each end of every travel (the stations
//! the sweep reads); a mate not met there fails the build, named, with its
//! gap. It is not refused at check: whether a loop opens is the positions'
//! to say. A travel on a part in no loop, and one that keeps its loop
//! closed, build as before.
//!
//! The four-bar is cad-core-042's: ground O1 (0,0) – O2 (200,0); crank O1 –
//! P (0,100); coupler P – Q (200,150); rocker O2 – Q; each pin axis on axis
//! with a face on a face (revolute). The sources are written under
//! `target/` by the test; nothing here is kept as a design.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)] // AGENTS rule 7: test code

use std::path::{Path, PathBuf};

use cad_engine::api::{
    build::build_file,
    outcome::{Outcome, Status},
};

/// A plate drawn where it stands, from its corner, raised from its level,
/// a pivot bored at each of its centres, the first and (where two) the
/// second; its top and underside offered as faces.
fn bar(corner: (i32, i32), w: i32, h: i32, level: i32, centres: &[(i32, i32)]) -> String {
    let top = level + 10;
    let mut s = format!(
        "library \"fittings.cad\"\n\
         8000 kg/m3 density\n\
         flat-plate :level {level} mm :corner {} mm {} mm :w {w} mm :h {h} mm :thick 10 mm :as plate\n",
        corner.0, corner.1
    );
    for (name, (x, y)) in ["first", "second"].iter().zip(centres) {
        s.push_str(&format!(
            "pin-bores :level {top} mm :centres {x} mm {y} mm :dia Ø10 mm :as {name}-bored\n\
             {name}-bored walls-of expose :kind axis :as {name}\n"
        ));
    }
    s.push_str(
        "plate top-of expose :kind face :as top\n\
         plate bottom-of expose :kind face :as underside\n",
    );
    s
}

/// The parts, each written to its own file, and the assembly's source from
/// `body`; built, its variants each an outcome of its own.
fn build(case: &str, parts: &[(&str, String)], body: &str) -> Outcome {
    let dir = PathBuf::from(format!("target/loop-travel/{case}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/proa");
    std::fs::copy(examples.join("fittings.cad"), dir.join("fittings.cad")).unwrap();
    let mut src = String::new();
    for (name, part) in parts {
        std::fs::write(dir.join(format!("{name}.cad")), part).unwrap();
        src.push_str(&format!("part \"{name}.cad\" :as {name}\n"));
    }
    src.push_str(body);
    std::fs::write(dir.join(format!("{case}.cad")), &src).unwrap();
    build_file(&dir.join(format!("{case}.cad")), &dir.join("out"))
}

fn ground_bar() -> (&'static str, String) {
    (
        "ground-bar",
        bar((-20, -20), 240, 40, 0, &[(0, 0), (200, 0)]),
    )
}

fn crank() -> (&'static str, String) {
    ("crank", bar((-20, -20), 40, 140, 10, &[(0, 0), (0, 100)]))
}

/// The ground, and the crank pinned on it at O1.
const CRANK_ON_GROUND: &str = "ground-bar instance :as ground-1\n\
     ground-1 ground\n\
     crank instance :as crank-1\n\
     crank-1.first ground-1.first mate :as crank-pin\n\
     crank-1.underside ground-1.top mate :as crank-on-ground\n";

/// The crank's travel, 0 to 30 deg about its pin.
const CRANK_TRAVEL: &str = "crank-1 place :travel 0 deg 30 deg\n";

fn why(o: &Outcome) -> String {
    format!("{:?}", o.failures())
}

/// The four-bar's crank travelled 30 deg: the tree carries the coupler with
/// the crank and leaves the rocker, so at 30 deg the loop's pin is 129.41
/// mm apart (cad-core-042, 1b). The build fails there, naming the mate and
/// stating the gap; the 0 deg end, where the loop is closed, says nothing.
#[test]
#[ignore = "T8.9 (cad-core-043) slice 1: red observed (the build passes, Built, no failure); un-ignored with the verification"]
fn a_travel_that_opens_the_four_bar_fails_with_the_gap() {
    let o = build(
        "four-bar",
        &[
            ground_bar(),
            crank(),
            (
                "rocker",
                bar((180, -20), 40, 190, 10, &[(200, 0), (200, 150)]),
            ),
            (
                "coupler",
                bar((-20, 80), 240, 90, 20, &[(0, 100), (200, 150)]),
            ),
        ],
        &format!(
            "{CRANK_ON_GROUND}\
             rocker instance :as rocker-1\n\
             rocker-1.first ground-1.second mate :as rocker-pin\n\
             rocker-1.underside ground-1.top mate :as rocker-on-ground\n\
             coupler instance :as coupler-1\n\
             coupler-1.first crank-1.second mate :as coupler-pin\n\
             coupler-1.underside crank-1.top mate :as coupler-on-crank\n\
             coupler-1.second rocker-1.second mate :as loop-pin\n\
             coupler-1.underside rocker-1.top mate :as loop-on-rocker\n\
             {CRANK_TRAVEL}"
        ),
    );
    assert_eq!(o.status(), Status::Failed, "{}", why(&o));
    let failures = why(&o);
    // one failure: the loop's pin at the 30 deg end, and nothing else (the
    // face on the rocker stays met: the turn is in its plane)
    assert_eq!(o.failures().len(), 1, "{failures}");
    assert!(failures.contains("LoopOpen"), "{failures}");
    assert!(failures.contains("\"loop-pin\""), "{failures}");
    assert!(failures.contains("\"crank-1\""), "{failures}");
    assert!(failures.contains("30 deg"), "{failures}");
    assert!(failures.contains("the two axes are 129.41"), "{failures}");
    assert!(!failures.contains("loop-on-rocker"), "{failures}");
}

/// The same crank with nothing closing a loop through it (the coupler and
/// the rocker left off): its travel builds as before, the crank carried to
/// 30 deg, no failure.
#[test]
fn a_travel_on_a_part_in_no_loop_is_unchanged() {
    let o = build(
        "open-chain",
        &[ground_bar(), crank()],
        &format!("{CRANK_ON_GROUND}{CRANK_TRAVEL}"),
    );
    assert_eq!(o.status(), Status::Built, "{}", why(&o));
    let ends = &o.assembly().unwrap().travel;
    assert_eq!(ends.len(), 2);
    for t in ends {
        assert!(t.not_swept.is_none() && t.interferes.is_empty(), "{t:?}");
    }
}

/// A loop the travel keeps closed: a bracket grounded over O1, its bore on
/// the crank's pin axis, so the crank's pin runs in two grounded bores (the
/// leadscrew's shape, T6.3). The bracket's mate closes the loop through the
/// ground; turned about that axis, the crank keeps it met at both ends, and
/// the build passes.
#[test]
fn a_travel_that_keeps_its_loop_closed_passes() {
    let o = build(
        "held-twice",
        &[
            ground_bar(),
            crank(),
            ("bracket", bar((-20, -20), 40, 40, 30, &[(0, 0)])),
        ],
        &format!(
            "{CRANK_ON_GROUND}\
             bracket instance :as bracket-1\n\
             bracket-1 ground\n\
             crank-1.first bracket-1.first mate :as crank-in-bracket\n\
             {CRANK_TRAVEL}"
        ),
    );
    assert_eq!(o.status(), Status::Built, "{}", why(&o));
    let a = o.assembly().unwrap();
    let state = |name: &str| a.mates.iter().find(|m| m.name == name).map(|m| m.state);
    assert_eq!(state("crank-in-bracket"), Some("consistent"));
    assert_eq!(a.travel.len(), 2);
    for t in &a.travel {
        assert!(t.not_swept.is_none() && t.interferes.is_empty(), "{t:?}");
    }
}
