//! T8.8 entry (cad-core-042): what the board does today with a closed loop.
//! A planar four-bar of four drawn bars on pin joints, and the same with two
//! bars as placeholders (tbd), built on the headless kernel. Nothing here is
//! kept as a design: the sources are written under `target/` by the test.
//! It records today's behaviour, so it asserts what is, not what should be;
//! a row that changes when T8.8 lands is the point of the fixture.
//!
//! The linkage, in the assembly's frame (each bar drawn where it stands):
//! ground O1 (0,0) – O2 (200,0); crank O1 – P (0,100); coupler P – Q
//! (200,150); rocker O2 – Q. Links 200, 100, 206.155, 150: Grashof, the
//! crank turns fully. Each pin is axis on axis with a face on a face
//! (revolute, 5 removed); the coupler's mates on the rocker close the loop.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use std::path::{Path, PathBuf};

use cad_engine::api::{
    build::build_file,
    outcome::{AssemblyFacts, Outcome},
};

/// A bar drawn where it stands: a plate from its corner, raised from its
/// level, a pivot bored at each of its two centres.
fn bar(corner: (i32, i32), w: i32, h: i32, level: i32, a: (i32, i32), b: (i32, i32)) -> String {
    let top = level + 10;
    format!(
        "library \"fittings.cad\"\n\
         8000 kg/m3 density\n\
         flat-plate :level {level} mm :corner {} mm {} mm :w {w} mm :h {h} mm :thick 10 mm :as plate\n\
         pin-bores :level {top} mm :centres {} mm {} mm :dia Ø10 mm :as first-bored\n\
         pin-bores :level {top} mm :centres {} mm {} mm :dia Ø10 mm :as second-bored\n\
         first-bored walls-of expose :kind axis :as first\n\
         second-bored walls-of expose :kind axis :as second\n\
         plate top-of expose :kind face :as top\n\
         plate bottom-of expose :kind face :as underside\n",
        corner.0, corner.1, a.0, a.1, b.0, b.1
    )
}

/// The same bar as a placeholder: its envelope and its interfaces by kind.
fn tbd(name: &str, w: i32, h: i32) -> String {
    format!(
        "tbd part :as {name} :envelope {w} mm {h} mm 10 mm\n\
         {name} expose :kind axis :as first\n\
         {name} expose :kind axis :as second\n\
         {name} expose :kind face :as top\n\
         {name} expose :kind face :as underside\n"
    )
}

/// The four bars' parts, the given ones as placeholders.
fn parts(dir: &Path, placeholders: &[&str], crank_along_x: bool) -> String {
    let crank = if crank_along_x {
        bar((-20, -20), 140, 40, 10, (0, 0), (100, 0))
    } else {
        bar((-20, -20), 40, 140, 10, (0, 0), (0, 100))
    };
    let bars = [
        (
            "ground-bar",
            bar((-20, -20), 240, 40, 0, (0, 0), (200, 0)),
            240,
            40,
        ),
        ("crank", crank, 40, 140),
        (
            "rocker",
            bar((180, -20), 40, 190, 10, (200, 0), (200, 150)),
            40,
            190,
        ),
        (
            "coupler",
            bar((-20, 80), 240, 90, 20, (0, 100), (200, 150)),
            240,
            90,
        ),
    ];
    let mut head = String::new();
    for (name, src, w, h) in bars {
        if placeholders.contains(&name) {
            head.push_str(&tbd(name, w, h));
        } else {
            std::fs::write(dir.join(format!("{name}.cad")), src).unwrap();
            head.push_str(&format!("part \"{name}.cad\" :as {name}\n"));
        }
    }
    head
}

/// The loop: ground, crank and rocker on it, the coupler on the crank, and
/// the coupler's mates on the rocker closing the loop. `extra` is each
/// variant's own lines.
fn four_bar(
    case: &str,
    placeholders: &[&str],
    crank_along_x: bool,
    variants: &[(&str, &str)],
) -> Outcome {
    let dir = PathBuf::from(format!("target/four-bar-entry/{case}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/proa");
    std::fs::copy(examples.join("fittings.cad"), dir.join("fittings.cad")).unwrap();
    let mut src = parts(&dir, placeholders, crank_along_x);
    src.push_str(
        "ground-bar instance :as ground-1\n\
         ground-1 ground\n\
         crank instance :as crank-1\n\
         crank-1.first ground-1.first mate :as crank-pin\n\
         crank-1.underside ground-1.top mate :as crank-on-ground\n\
         rocker instance :as rocker-1\n\
         rocker-1.first ground-1.second mate :as rocker-pin\n\
         rocker-1.underside ground-1.top mate :as rocker-on-ground\n\
         coupler instance :as coupler-1\n\
         coupler-1.first crank-1.second mate :as coupler-pin\n\
         coupler-1.underside crank-1.top mate :as coupler-on-crank\n\
         coupler-1.second rocker-1.second mate :as loop-pin\n\
         coupler-1.underside rocker-1.top mate :as loop-on-rocker\n",
    );
    for (name, lines) in variants {
        src.push_str(&format!("\nvariant :as {name}\n{lines}\n"));
    }
    std::fs::write(dir.join("four-bar.cad"), &src).unwrap();
    build_file(&dir.join("four-bar.cad"), &dir.join("out"))
}

fn print(case: &str, o: &Outcome) {
    eprintln!("==== {case}: status {:?}", o.status());
    for f in o.failures() {
        eprintln!("  failure: {f:?}");
    }
    for (name, v) in o.variants() {
        eprintln!("-- variant {name}: {:?} {:?}", v.status(), v.failures());
        if let Some(a) = v.assembly() {
            show(a);
        }
        for i in v.instances() {
            eprintln!(
                "  instance {} ({}{}) {} at {:?}",
                i.name,
                i.part,
                if i.tbd { ", tbd" } else { "" },
                i.state,
                i.placement
            );
        }
    }
    if o.variants().is_empty()
        && let Some(a) = o.assembly()
    {
        show(a);
    }
}

fn show(a: &AssemblyFacts) {
    for m in &a.mates {
        eprintln!("  mate {} {} {:?}: {}", m.name, m.mating, m.ends, m.state);
    }
    eprintln!(
        "  ledger: {} instances, {} grounded, {} removed, mobility {}, pending {}",
        a.dof.instances, a.dof.grounded, a.dof.removed, a.dof.mobility, a.dof.pending
    );
    for e in &a.dof.each {
        eprintln!(
            "  dof {}: {} {:?} pending {}",
            e.name, e.dof, e.freedoms, e.pending
        );
    }
    for t in &a.travel {
        eprintln!(
            "  travel {} at {} {}: interferes {:?}, not swept {:?}, carried {:?}",
            t.instance, t.at, t.unit, t.interferes, t.not_swept, t.carried
        );
    }
    for i in a.interference.iter().filter(|i| i.interferes) {
        eprintln!("  clash {} {} {:?}", i.a, i.b, i.volume);
    }
}

/// A variant's assembly facts, by name.
fn variant<'a>(o: &'a Outcome, name: &str) -> &'a Outcome {
    &o.variants().iter().find(|(n, _)| n == name).unwrap().1
}

/// Each mate's state, in the order written.
fn states(o: &Outcome) -> Vec<String> {
    o.assembly()
        .unwrap()
        .mates
        .iter()
        .map(|m| format!("{} {}", m.name, m.state))
        .collect()
}

/// Each instance's freedoms against its parent in the tree, and the total.
fn ledger(o: &Outcome) -> (i64, Vec<(String, u32, bool)>) {
    let a = o.assembly().unwrap();
    let each = a
        .dof
        .each
        .iter()
        .map(|e| (e.name.clone(), e.dof, e.pending))
        .collect();
    (a.dof.mobility, each)
}

fn why(o: &Outcome) -> String {
    format!("{:?}", o.failures())
}

/// Today's behaviour on the four-bar (cad-core-042's table), asserted so
/// that the row T8.8 changes goes red; `--ignored --nocapture` prints it all.
#[test]
#[ignore = "T8.8 entry fixture (cad-core-042): builds on the kernel and records today's behaviour"]
fn four_bar_today() {
    let all_met = [
        "crank-pin solved",
        "crank-on-ground solved",
        "rocker-pin solved",
        "rocker-on-ground solved",
        "coupler-pin solved",
        "coupler-on-crank solved",
        "loop-pin consistent",
        "loop-on-rocker consistent",
    ];
    let tree_count = |pending: [bool; 3]| {
        (
            3,
            vec![
                ("ground-1".to_owned(), 0, false),
                ("crank-1".to_owned(), 1, pending[0]),
                ("rocker-1".to_owned(), 1, pending[1]),
                ("coupler-1".to_owned(), 1, pending[2]),
            ],
        )
    };

    // 1a. Drawn where it stands: placed, the loop verified; the ledger
    // counts the tree, 3, not the linkage's 1.
    let drawn = four_bar(
        "drawn",
        &[],
        false,
        &[
            ("at-rest", ""),
            ("crank-travel", "crank-1 place :travel 0 deg 30 deg"),
            (
                "crank-placed",
                "crank-1 place :at 0 mm 0 mm 0 mm :rotate z 30 deg",
            ),
        ],
    );
    print("drawn", &drawn);
    let rest = variant(&drawn, "at-rest");
    assert_eq!(states(rest), all_met);
    assert_eq!(ledger(rest), tree_count([false; 3]));

    // 1b. A travel of the crank carries the coupler with it rigidly and
    // leaves the rocker: at 30 deg the loop pin is pulled 129.41 mm apart,
    // and nothing says so (the loop is not verified at a travel's end).
    let travel = variant(&drawn, "crank-travel");
    assert_eq!(states(travel), all_met);
    let ends = &travel.assembly().unwrap().travel;
    assert_eq!(ends.len(), 2);
    for t in ends {
        assert!(t.not_swept.is_none() && t.interferes.is_empty(), "{t:?}");
    }
    // the crank and the coupler carried, the coupler turned with the crank
    let at30 = ends[1].carried.unwrap();
    assert!((at30.kg - ends[0].carried.unwrap().kg).abs() < 1e-9);
    assert!((at30.centre[0] - 14.1619).abs() < 1e-3, "{at30:?}");

    // 1c. Given one angle by hand, the board does not find the rest: the
    // coupler keeps its drawn turn, and the loop is refused 51.764 mm apart.
    let placed = variant(&drawn, "crank-placed");
    assert!(why(placed).contains("C0070"), "{}", why(placed));
    assert!(why(placed).contains("51.764 mm apart"), "{}", why(placed));

    // 1d. A bar drawn in its own frame is not turned to close the loop: its
    // free turn is kept at zero, and the loop is refused; turned by hand to
    // where it closes, it is met.
    let own = four_bar(
        "crank-own-frame",
        &[],
        true,
        &[
            ("at-rest", ""),
            (
                "crank-placed",
                "crank-1 place :at 0 mm 0 mm 0 mm :rotate z 90 deg",
            ),
        ],
    );
    print("crank in its own frame", &own);
    assert!(why(variant(&own, "at-rest")).contains("141.421 mm apart"));
    assert_eq!(states(variant(&own, "crank-placed")), all_met);

    // 1e. Two bars as placeholders: every mate that touches one is pending,
    // nothing is placed through them (their envelopes stand at their own
    // frame, clashing with the ground), and the ledger predicts the same 3.
    let rockers = four_bar(
        "rockers-tbd",
        &["crank", "rocker"],
        false,
        &[("at-rest", "")],
    );
    print("crank and rocker tbd", &rockers);
    let r = variant(&rockers, "at-rest");
    assert!(
        states(r).iter().all(|s| s.ends_with(" pending")),
        "{:?}",
        states(r)
    );
    assert_eq!(ledger(r), tree_count([true; 3]));
    let series = four_bar(
        "series-tbd",
        &["crank", "coupler"],
        false,
        &[("at-rest", "")],
    );
    print("crank and coupler tbd", &series);
    let s = variant(&series, "at-rest");
    assert_eq!(
        states(s),
        [
            "crank-pin pending",
            "crank-on-ground pending",
            "rocker-pin solved",
            "rocker-on-ground solved",
            "coupler-pin pending",
            "coupler-on-crank pending",
            "loop-pin pending",
            "loop-on-rocker pending",
        ]
    );
    assert_eq!(ledger(s), tree_count([true, false, true]));
}
