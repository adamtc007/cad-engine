//! The headstock mated (T3.2 step 5; on the lathe's headstock since T4.6
//! step 0, cad-core-005 ruling 8), `examples/headstock.cad`: the housing
//! grounded; a bearing shell seated and bolted in each end of its bore; the
//! spindle running in the drive-end shell; a cap seated and bolted over each
//! end. It checks clean, builds with each instance where the solver put it
//! and the kernel agreeing, the mobility reported after every mate (each
//! shell and cap 0, the spindle 1), the pairs that touch asked and none
//! interfering, the rest clear by bounds, and its documents byte-stable. An
//! over-constrained variant, a loop and a journal of the wrong nominal are
//! refused at check, before any part is built.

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

use cad_board::api::assembly::Placement;
use cad_board::api::core::Ops;
use cad_engine::api::{
    build::{Persistent, build_file_with, check_design},
    outcome::{Failure, Outcome, Status},
};
use cad_vocab::api::lexicon::Lexicon;
use std::path::{Path, PathBuf};

const EXAMPLES: &str = "../../examples";
const HEADSTOCK: &str = include_str!("../../../examples/headstock.cad");
const LATHE: &str = include_str!("../../../examples/lathe.cad");

fn build(out: &str) -> Outcome {
    let (path, out) = variant(out, "headstock.cad", HEADSTOCK);
    build_file_with(&path, &Persistent::new(), &out)
}

#[test]
fn the_headstock_checks_clean() {
    let lexicon = Lexicon::base().expect("lexicon");
    let r = check_design(HEADSTOCK, &lexicon, Path::new(EXAMPLES));
    assert!(r.is_clean(), "{:?}", r.problems());
    // the mates are on the board, checked against the parts' own files
    assert_eq!(
        r.board().iter::<cad_board::api::assembly::MateId>().len(),
        11
    );
    assert!(r.queries().is_empty(), "{:?}", r.queries());
    // nothing is placed before the parts are built: there is no geometry
    assert!(
        r.board()
            .iter::<cad_board::api::assembly::InstanceId>()
            .iter()
            .all(|i| !r.board().get(*i).unwrap().solved())
    );
}

#[test]
fn the_headstock_is_placed_by_its_mates() {
    let o = build("a");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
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
    // the drive-end shell and the caps where their seats and bolts are: on
    // the bore's axis, 110 up, turned to face along it
    assert_eq!(
        at("shell-1").placement,
        Placement::new([0.0, 80.0, 110.0], [0.0, 1.0, 0.0], 90.0)
    );
    assert_eq!(
        at("cap-2").placement,
        Placement::new([220.0, 80.0, 110.0], [0.0, 1.0, 0.0], 90.0)
    );
    assert_eq!(at("spindle-1").placement.at(), [-58.0, 80.0, 110.0]);
    // the kernel's boxes agree with the solved placements (held as at T3.1)
    let bbox = |name: &str| at(name).bbox.map(|b| (b.min, b.max)).unwrap();
    let near = |(lo, hi): ([f64; 3], [f64; 3]), min: [f64; 3], max: [f64; 3]| {
        lo.iter().zip(min).all(|(a, b)| (a - b).abs() < 1e-3)
            && hi.iter().zip(max).all(|(a, b)| (a - b).abs() < 1e-3)
    };
    assert!(near(
        bbox("shell-1"),
        [0.0, 40.0, 70.0],
        [40.0, 120.0, 150.0]
    ));
    assert!(near(
        bbox("shell-2"),
        [160.0, 40.0, 70.0],
        [200.0, 120.0, 150.0]
    ));
    assert!(near(
        bbox("cap-1"),
        [-10.0, 20.0, 50.0],
        [0.0, 140.0, 170.0]
    ));
    assert!(near(
        bbox("cap-2"),
        [220.0, 5.0, 35.0],
        [230.0, 155.0, 185.0]
    ));
    assert!(o.instances().iter().all(|i| i.state == "ok"));
    let a = o.assembly().expect("the assembly's facts");
    // the mates: every one solved but the second bearing, which closes a
    // loop and is verified (consistent); the running journal's fit stated
    assert!(
        a.mates
            .iter()
            .all(|m| m.state == "solved" || (m.name == "running-2" && m.state == "consistent")),
        "{:?}",
        a.mates
    );
    let running = a.mates.iter().find(|m| m.name == "running").unwrap();
    assert_eq!(
        running.fit.as_deref(),
        Some("Ø40 H7/g6: a clearance fit, clearance 9 to 50 µm")
    );
    // the ledger: each shell and cap 0, the spindle 1; after every mate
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
            ("shell-1", 0, false),
            ("shell-2", 0, false),
            ("cap-1", 0, false),
            ("cap-2", 0, false),
            ("spindle-1", 1, false),
        ]
    );
    let after: Vec<i64> = a.dof.after.iter().map(|m| m.1).collect();
    assert_eq!(after, [27, 24, 21, 18, 14, 13, 13, 10, 7, 4, 1]);
    assert_eq!(
        (a.dof.mobility, a.dof.grounded, a.dof.removed, a.dof.pending),
        (1, 1, 29, 0)
    );
    assert!(a.dof.note.contains("necessary, not sufficient"));
    // interference: the pairs that touch asked, and none; the shells and
    // caps at opposite ends clear by bounds
    let pair = |x: &str, y: &str| {
        a.interference
            .iter()
            .find(|i| i.a == x && i.b == y)
            .unwrap_or_else(|| panic!("no {x} {y}"))
    };
    for (x, y) in [
        ("shell-1", "shell-2"),
        ("cap-1", "cap-2"),
        ("shell-1", "cap-2"),
    ] {
        let p = pair(x, y);
        assert!(p.clear_by_bounds && p.volume.is_none(), "{p:?}");
    }
    for part in ["shell-1", "shell-2", "spindle-1", "cap-1", "cap-2"] {
        let p = pair("housing-1", part);
        assert!(!p.clear_by_bounds && !p.interferes, "{p:?}");
        assert!(p.volume.is_some_and(|v| v.abs() < 1e-3), "{p:?}");
    }
    assert!(a.interference.iter().all(|i| !i.interferes));
    assert_eq!(
        a.interference.iter().filter(|i| i.clear_by_bounds).count(),
        5
    );
}

#[test]
fn the_mated_headstocks_documents_are_byte_stable() {
    for out in ["stable-a", "stable-b"] {
        let o = build(out);
        assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/headstock-mated/variants");
    for doc in [
        "Assembly.FCStd",
        "headstock-housing/Part.FCStd",
        "bearing-shell/Part.FCStd",
        "spindle/Part.FCStd",
        "drive-cap/Part.FCStd",
        "nose-cap/Part.FCStd",
    ] {
        assert_eq!(
            common::normalised(&root.join("stable-a/out").join(doc)),
            common::normalised(&root.join("stable-b/out").join(doc)),
            "{doc} differs"
        );
    }
}

/// The lathe as it stood before the drive was designed (T6.4): the drive a
/// tbd part with its envelope and the interface it will offer, placed by
/// hand, its mate pending; no spindle pulley, no belt. What a tbd does on the
/// lathe's drawing is still proved on it.
fn with_tbd_drive(lathe: &str) -> String {
    let swaps = [
        (
            "part \"drive.cad\" :as drive                                                  ( -- part )\npart \"drive-pulley.cad\" :as drive-pulley                                    ( -- part )\npart \"drive-key.cad\" :as drive-key                                          ( -- part )\n",
            "tbd part :as drive :envelope 160 mm 160 mm 160 mm\ndrive expose :kind bore :nominal Ø30 mm :as pulley\n",
        ),
        (
            "drive-1.mount-foot bed-1.left-end mate :as drive-on-the-end                 ( interface interface -- )\ndrive-1.mount-bolts bed-1.motor-mount-bolts mate :as drive-bolted           ( interface interface -- )\ndrive-pulley instance :as drive-pulley-1                                    ( part -- instance )\ndrive-pulley-1.bore headstock-1.drive-end pressed :as driven                ( interface interface -- )\ndrive-pulley-1.hub-end headstock-1.drive-step mate :as pulley-home          ( interface interface -- )\ndrive-pulley-1.groove drive-1.motor-groove mate :as belted                  ( interface interface -- )\ndrive-key instance :as key-1                                                ( part -- instance )\nkey-1.seat headstock-1.key-floor mate :as key-seated                        ( interface interface -- )\nkey-1.side headstock-1.key-side mate :as key-sided                          ( interface interface -- )\nkey-1.end headstock-1.key-end mate :as key-home                             ( interface interface -- )\ndrive-pulley-1.key-side key-1.drive-side mate :as keyed                     ( interface interface -- )\n",
            "drive-1 place :at -230 mm 40 mm 190 mm\ndrive-1.pulley headstock-1.drive-end mate :as driven\n",
        ),
        (
            "drive-pulley-1 lathe-views front-of balloon :item auto :as drive-pulley-balloon          ( instance view -- )\n",
            "",
        ),
    ];
    let mut src = lathe.to_owned();
    for (now, then) in swaps {
        assert!(src.contains(now), "{now}");
        src = src.replace(now, then);
    }
    src
}

/// A variant of an example (`top`, its source `src`) beside copies of every
/// example's file.
fn variant(name: &str, top: &str, src: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/headstock-mated/variants").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    for e in std::fs::read_dir(EXAMPLES).expect("examples") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, dir.join(p.file_name().expect("name"))).expect("copy");
        }
    }
    let path = dir.join(top);
    std::fs::write(&path, src).expect("write");
    (path, dir.join("out"))
}

/// Red: an over-constrained variant, a face pair `pressed` and a journal of
/// the wrong nominal are each refused at check, by code, before any part is
/// built.
#[test]
fn what_the_ledger_or_the_fit_refuses_is_refused_before_anything_is_built() {
    let lexicon = Lexicon::base().expect("lexicon");
    for (name, top, src, code, says) in [
        (
            "over-constrained",
            "headstock.cad",
            format!("{HEADSTOCK}cap-1 ground\n"),
            "C0069",
            "over-constrained",
        ),
        (
            "pressed-faces",
            "headstock.cad",
            format!("{HEADSTOCK}cap-1.seat housing-1.drive-end pressed :as cap-1-pressed\n"),
            "C0066",
            "`pressed` presses a journal into a bore",
        ),
        (
            "wrong-nominal",
            "lathe.cad",
            with_tbd_drive(LATHE).replace(
                "drive expose :kind bore :nominal Ø30 mm :as pulley",
                "drive expose :kind bore :nominal Ø28 mm :fit H7 :as pulley",
            ),
            "C0067",
            "a Ø30 journal does not run in a Ø28 bore (H7/",
        ),
    ] {
        let (path, out) = variant(name, top, &src);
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
            !out.join("headstock-housing").exists() && !out.join("bed").exists(),
            "{name}: a part was built"
        );
    }
}

/// cad-core-006 ruling 5: in the outline, a mate the solver placed its
/// instance by is settled, and so is the loop-closing `running-2`, verified
/// met; a view the kernel drew is settled, and its group with it.
#[test]
fn a_solved_mate_and_a_drawn_view_are_settled_in_the_outline() {
    let o = build("settled");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let t = o.outline("headstock").unwrap();
    let text = t.text("").unwrap();
    for path in [
        "shell-1-seated",
        "running",
        "located",
        "running-2",
        "cap-2-bolted",
        "headstock-views",
        "headstock-views.front",
        "headstock-views.right",
    ] {
        assert_eq!(
            t.at(path).map(|e| e.phase()),
            Some(cad_board::api::core::Phase::Settled),
            "{path}: {text}"
        );
    }
}
