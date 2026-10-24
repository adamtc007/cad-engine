//! The headstock mated (T3.2 step 5), `examples/headstock.cad`: the housing
//! grounded; a bearing cap seated face-on-face on the housing's top and its
//! bolt pattern on the feet, another under the bottom; the tbd spindle's
//! journal in the bore, pending. It checks clean but for the pending, builds
//! Partial with each cap where the solver put it and the kernel agreeing,
//! the mobility reported (each cap 0, the spindle free as pending), the caps
//! clear of each other by bounds, the housing and cap pairs asked and none
//! interfering, and its documents byte-stable. An over-constrained variant,
//! a loop and a journal of the wrong nominal are refused at check, before
//! any part is built.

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

use cad_board::api::Ops;
use cad_board::api::Placement;
use cad_engine::api::{Failure, Outcome, Persistent, Status, build_file_with, check_design};
use cad_vocab::api::Lexicon;
use std::path::{Path, PathBuf};

const EXAMPLES: &str = "../../examples";
const HEADSTOCK: &str = include_str!("../../../examples/headstock-capped.cad");

/// The example as the gate builds it: its drawing's SVG and PDF, which only
/// the GUI renderer writes, left out.
fn headless(src: &str) -> String {
    src.lines()
        .filter(|l| !l.contains("export :as svg") && !l.contains("export :as pdf"))
        .map(|l| format!("{l}\n"))
        .collect()
}

fn build(out: &str) -> Outcome {
    let (path, out) = variant(out, &headless(HEADSTOCK));
    build_file_with(&path, &Persistent::new(), &out)
}

#[test]
fn the_headstock_checks_clean_but_for_the_pending_spindle() {
    let lexicon = Lexicon::base().expect("lexicon");
    let r = check_design(HEADSTOCK, &lexicon, Path::new(EXAMPLES));
    assert!(r.is_clean(), "{:?}", r.problems());
    // the mates are on the board, checked against the parts' own files
    assert_eq!(r.board().iter::<cad_board::api::MateId>().len(), 5);
    let queries: Vec<&str> = r.queries().iter().map(|q| q.node.as_str()).collect();
    assert_eq!(queries, ["spindle"], "{:?}", r.queries());
    // nothing is placed before the parts are built: there is no geometry
    assert!(
        r.board()
            .iter::<cad_board::api::InstanceId>()
            .iter()
            .all(|i| !r.board().get(*i).unwrap().solved())
    );
}

#[test]
fn the_headstock_is_placed_by_its_mates() {
    let o = build("a");
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    assert!(
        o.failures().is_empty() && o.problems().is_empty(),
        "{:?}",
        o.problems()
    );
    let at = |name: &str| {
        o.instances()
            .iter()
            .find(|i| i.name == name)
            .unwrap_or_else(|| panic!("no {name}"))
    };
    // each cap where its bolts are: on the top, and turned over under the bottom
    assert_eq!(
        at("cap-1").placement,
        Placement::new([0.0, 0.0, 60.0], [0.0, 0.0, 1.0], 0.0)
    );
    assert_eq!(
        at("cap-2").placement,
        Placement::new([0.0, 80.0, 0.0], [1.0, 0.0, 0.0], 180.0)
    );
    // the kernel's boxes agree with the solved placements (held as at T3.1)
    let bbox = |name: &str| at(name).bbox.map(|b| (b.min, b.max)).unwrap();
    let near = |(lo, hi): ([f64; 3], [f64; 3]), min: [f64; 3], max: [f64; 3]| {
        lo.iter().zip(min).all(|(a, b)| (a - b).abs() < 1e-3)
            && hi.iter().zip(max).all(|(a, b)| (a - b).abs() < 1e-3)
    };
    assert!(near(bbox("cap-1"), [0.0, 0.0, 60.0], [120.0, 80.0, 75.0]));
    assert!(near(bbox("cap-2"), [0.0, 0.0, -15.0], [120.0, 80.0, 0.0]));
    assert!(at("cap-1").state == "ok" && at("cap-2").state == "ok");
    let a = o.assembly().expect("the assembly's facts");
    // the mates: the caps solved, the spindle pending, its fit open
    let states: Vec<(&str, &str)> = a.mates.iter().map(|m| (m.name.as_str(), m.state)).collect();
    assert_eq!(
        states,
        [
            ("cap-1-seated", "solved"),
            ("cap-1-bolted", "solved"),
            ("cap-2-seated", "solved"),
            ("cap-2-bolted", "solved"),
            ("spindle-in-bore", "pending"),
        ]
    );
    assert_eq!(
        a.mates[4].fit.as_deref(),
        Some("open at Ø40 H7/no class: the journal's class is not given")
    );
    // the ledger: each cap 0, the spindle free as pending; after every mate
    let each: Vec<(&str, u32, bool)> = a
        .dof
        .each
        .iter()
        .map(|i| (i.name.as_str(), i.dof, i.pending))
        .collect();
    assert_eq!(
        each,
        [
            ("housing-1", 0, false),
            ("cap-1", 0, false),
            ("cap-2", 0, false),
            ("spindle-1", 6, true),
        ]
    );
    let after: Vec<i64> = a.dof.after.iter().map(|m| m.1).collect();
    assert_eq!(after, [15, 12, 9, 6, 6]);
    assert_eq!(
        (a.dof.mobility, a.dof.grounded, a.dof.removed, a.dof.pending),
        (6, 1, 12, 1)
    );
    assert!(a.dof.note.contains("necessary, not sufficient"));
    // interference: the caps clear of each other by bounds; the housing and
    // each cap asked, and none; the spindle's placeholder clear of them all
    let pair = |x: &str, y: &str| {
        a.interference
            .iter()
            .find(|i| i.a == x && i.b == y)
            .unwrap_or_else(|| panic!("no {x} {y}"))
    };
    let caps = pair("cap-1", "cap-2");
    assert!(caps.clear_by_bounds && caps.volume.is_none());
    for cap in ["cap-1", "cap-2"] {
        let p = pair("housing-1", cap);
        assert!(!p.clear_by_bounds && !p.interferes, "{p:?}");
        assert!(p.volume.is_some_and(|v| v.abs() < 1e-3), "{p:?}");
    }
    assert!(a.interference.iter().all(|i| !i.interferes));
    assert_eq!(
        a.interference.iter().filter(|i| i.clear_by_bounds).count(),
        4
    );
}

#[test]
fn the_mated_headstocks_documents_are_byte_stable() {
    for out in ["stable-a", "stable-b"] {
        let o = build(out);
        assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/headstock-mated/variants");
    for doc in [
        "Assembly.FCStd",
        "tbd-spindle.FCStd",
        "spindle-housing-interfaces/Part.FCStd",
        "bearing-cap/Part.FCStd",
    ] {
        assert_eq!(
            common::normalised(&root.join("stable-a/out").join(doc)),
            common::normalised(&root.join("stable-b/out").join(doc)),
            "{doc} differs"
        );
    }
}

/// A variant of the headstock beside copies of its parts' files.
fn variant(name: &str, src: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/headstock-mated/variants").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    for f in ["spindle-housing-interfaces.cad", "bearing-cap.cad"] {
        std::fs::copy(Path::new(EXAMPLES).join(f), dir.join(f)).expect("copy");
    }
    let path = dir.join("headstock.cad");
    std::fs::write(&path, src).expect("write");
    (path, dir.join("out"))
}

/// Red: an over-constrained variant, a loop and a journal of the wrong
/// nominal are each refused at check, by code, before any part is built.
#[test]
fn what_the_ledger_or_the_fit_refuses_is_refused_before_anything_is_built() {
    let lexicon = Lexicon::base().expect("lexicon");
    for (name, src, code, says) in [
        (
            "over-constrained",
            format!("{HEADSTOCK}cap-1 ground\n"),
            "C0069",
            "over-constrained",
        ),
        (
            "loop",
            format!(
                "{HEADSTOCK}spindle-1 interface journal cap-1 interface bore mate :as spindle-in-cap\n"
            ),
            "C0070",
            "not yet solved: closed loops",
        ),
        (
            "wrong-nominal",
            HEADSTOCK.replace(":nominal Ø40 mm :as journal", ":nominal Ø38 mm :as journal"),
            "C0067",
            "a Ø38 journal does not run in a Ø40 bore (H7/",
        ),
    ] {
        let (path, out) = variant(name, &src);
        let r = check_design(&src, &lexicon, path.parent().unwrap());
        let codes: Vec<&str> = r.problems().iter().map(|p| p.kind.code()).collect();
        assert_eq!(codes, [code], "{name}: {:?}", r.problems());
        let m = r.problems()[0].kind.message();
        assert!(m.contains(says), "{name}: {m}");
        let o = build_file_with(&path, &Persistent::new(), &out);
        assert_eq!(o.status(), Status::Failed, "{name}");
        assert!(
            matches!(o.failures(), [Failure::Check(p)] if p.iter().any(|p| p.kind.code() == code)),
            "{name}: {:?}",
            o.failures()
        );
        // refused at check: no part was built
        assert!(
            !out.join("bearing-cap").exists(),
            "{name}: a part was built"
        );
    }
}
