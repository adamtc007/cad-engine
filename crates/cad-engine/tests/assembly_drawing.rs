//! The assembly drawing, built (T3.4 steps 3 and 4; on the lathe's headstock
//! and the lathe since T4.6 step 0): examples/headstock.cad, the headstock's
//! links projected as one shape in a third-angle group at 1:2 on an A3
//! sheet; a balloon on each instance, its leader's tip on the instance's
//! projected centroid, its text the bill's item, the kernel's report of where
//! it is held against where the board placed it; the bill drawn as a table (a
//! sheet of cells drawn by `TechDraw::DrawViewSpreadsheet`); the housing's
//! length between the two caps' seats dimensioned between the two instances'
//! interfaces, resolved in the view as T2.4's are and measured 220. The DXF is
//! written headless (it carries the views and the dimension; TechDraw's DXF
//! writer writes no balloon and no table); SVG and PDF under the GUI.
//! Byte-stable. And examples/lathe.cad: the headstock as one item among the
//! bed and four tbd sub-assemblies.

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

use cad_board::api::{
    assembly::{InstanceId, InterfaceGeometry},
    core::Ops,
    drawing::ViewId,
};
use cad_engine::api::{
    build::{Persistent, build_file_with, check_design},
    outcome::{Executor, Failure, Outcome, Status},
};
use std::path::{Path, PathBuf};

const EXAMPLES: &str = "../../examples";
const HEADSTOCK: &str = include_str!("../../../examples/headstock.cad");
const LATHE: &str = include_str!("../../../examples/lathe.cad");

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

/// A scratch design directory holding every example's file, `top` written
/// as `src`; the path of `top` in it, and its output directory.
fn design(name: &str, src: &str, top: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/assembly-drawing").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(EXAMPLES).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    std::fs::write(dir.join(top), src).unwrap();
    (dir.join(top), dir.join("out"))
}

/// examples/headstock.cad, built.
fn built(name: &str) -> (Outcome, PathBuf) {
    let (path, out) = design(name, HEADSTOCK, "headstock.cad");
    let o = build_file_with(&path, &Persistent::new(), &out);
    (o, out)
}

/// examples/lathe.cad, built.
fn lathe(name: &str) -> (Outcome, PathBuf) {
    let (path, out) = design(name, LATHE, "lathe.cad");
    let o = build_file_with(&path, &Persistent::new(), &out);
    (o, out)
}

/// Built and nothing failed; each balloon where the board placed it, its
/// item the bill's; the housing's length 220, the board's number and the
/// kernel's; the DXF headless.
#[test]
fn the_headstock_is_drawn_with_its_balloons_table_and_length() {
    let (o, out) = built("drawn");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let a = o.assembly().unwrap();
    let balloons: Vec<(&str, &str, u32)> = a
        .balloons
        .iter()
        .map(|b| (b.name.as_str(), b.instance.as_str(), b.item))
        .collect();
    assert_eq!(
        balloons,
        [
            ("housing-balloon", "housing-1", 1),
            ("spindle-balloon", "spindle-1", 3),
            ("cap-1-balloon", "cap-1", 4),
            ("cap-2-balloon", "cap-2", 5),
            ("shell-1-balloon", "shell-1", 2),
            ("shell-2-balloon", "shell-2", 2),
        ]
    );
    // the shells in the section through the spindle's axis, where the cut
    // draws them (cad-core-007 ruling 3); the rest in the front view; the
    // bubble 20 mm up and right on the sheet: 40 in the view at 1:2
    for b in &a.balloons {
        let view = if b.instance.starts_with("shell") {
            "bearing-section"
        } else {
            "headstock-views.front"
        };
        assert_eq!(b.view, view, "{b:?}");
        assert!((b.bubble[0] - b.tip[0] - 40.0).abs() < 1e-6, "{b:?}");
        assert!((b.bubble[1] - b.tip[1] - 40.0).abs() < 1e-6, "{b:?}");
    }
    // the board's tips, held against the kernel's report in the build: the
    // caps at the bore's two ends, the housing between them
    let tip = |n: &str| a.balloons.iter().find(|b| b.name == n).unwrap().tip;
    assert!(tip("cap-1-balloon")[0] < tip("housing-balloon")[0]);
    assert!(tip("cap-2-balloon")[0] > tip("housing-balloon")[0]);
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "housing-length")
        .unwrap();
    assert!(d.resolution.starts_with("resolved"), "{d:?}");
    assert_eq!(d.view_refs.len(), 2, "{d:?}");
    assert!((d.predicted.unwrap() - 220.0).abs() < 1e-6, "{d:?}");
    assert!((d.measured.unwrap() - 220.0).abs() < 1e-3, "{d:?}");
    let x = &o.exports()[0];
    assert_eq!(
        (x.of.as_str(), x.format, x.executor),
        ("drawing", "dxf", Executor::Headless)
    );
    assert!(x.bytes > 0);
    // the document holds a balloon per instance and the table, drawn from a
    // sheet of cells
    let doc = common::normalised(&out.join("Assembly.FCStd"))["Document.xml"].clone();
    for ty in [
        "TechDraw::DrawViewBalloon",
        "TechDraw::DrawViewSection",
        "TechDraw::DrawViewSpreadsheet",
        "Spreadsheet::Sheet",
    ] {
        assert!(doc.contains(ty), "{ty}");
    }
    assert_eq!(doc.matches("type=\"TechDraw::DrawViewBalloon\"").count(), 6);
    // two rounds, the document saved over once: no backup is left beside it
    // (cad-asm-004 ruling 5)
    let backups: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".FCBak"))
        .collect();
    assert!(backups.is_empty(), "{backups:?}");
    // each balloon on an edge of its own instance the view draws (cad-asm-004
    // ruling 3; the shells, inside the housing, only in the section:
    // `a_balloon_on_an_instance_with_no_visible_edge_is_refused`)
    assert!(
        a.balloons.iter().all(|b| b.edge.is_some()),
        "{:?}",
        a.balloons
    );
}

/// cad-core-006 ruling 3: a balloon on an instance the view draws no edge
/// of (a shell inside the housing) is refused once the view is drawn, with
/// its reason; never a tip at the board's predicted centre naming no edge.
/// In the end view an edge of the cap's lies in the shell's box, and the box
/// rule took it for the shell's (receipt cad-core-007, open question 4); by
/// the kernel's drawing of each instance alone (cad-core-007 ruling 4) it is
/// the cap's, and the shell's balloon there is refused as in the front view.
#[test]
fn a_balloon_on_an_instance_with_no_visible_edge_is_refused() {
    let anchor = "spindle-1 headstock-views front-of balloon";
    assert!(HEADSTOCK.contains(anchor));
    for view in ["front-of", "right-of"] {
        let src = HEADSTOCK.replace(
            anchor,
            &format!(
                "shell-1 headstock-views {view} balloon :item auto :as shell-1-balloon\n{anchor}"
            ),
        );
        let (path, out) = design(&format!("hidden-{view}"), &src, "headstock.cad");
        let o = build_file_with(&path, &Persistent::new(), &out);
        assert_eq!(o.status(), Status::Failed, "{view}");
        let why: Vec<String> = o
            .failures()
            .iter()
            .filter_map(|f| {
                if let Failure::Check(p) = f {
                    Some(
                        p.iter()
                            .map(|p| (p.kind.code(), p.kind.message()))
                            .collect::<Vec<_>>(),
                    )
                } else {
                    None
                }
            })
            .flatten()
            .map(|(code, m)| format!("{code} {m}"))
            .collect();
        assert_eq!(
            why,
            [format!(
                "C0078 `balloon`: `shell-1` has no visible edge in `headstock-views.{}`: it is inside or behind what the view draws, so its tip has nothing of it to touch (a section that cuts it draws it)",
                view.trim_end_matches("-of")
            )],
            "{view}"
        );
    }
}

/// cad-core-007 ruling 3: a section of a view of the assembly is cut on an
/// instance's interface, `:through <instance> interface <name>` (as
/// `<instance>.<name>`, the same plane); a journal's plane runs through its
/// axis, square to the way the section looks, so seen from the left of the
/// front view, along the axis, there is none; a bolt circle gives no one
/// plane. Each refused with its reason, after the mates have placed it.
#[test]
fn a_section_through_an_interface_is_cut_on_its_plane_or_refused_with_why() {
    let written = "headstock-views front-of section-view :through shell-1 interface bearing";
    assert!(HEADSTOCK.contains(written));
    let refused = |name: &str, through: &str, from: &str| {
        let src = HEADSTOCK.replace(
            &format!("{written} :from below"),
            &format!("headstock-views front-of section-view :through {through} :from {from}"),
        );
        let (path, out) = design(name, &src, "headstock.cad");
        let o = build_file_with(&path, &Persistent::new(), &out);
        o.failures()
            .iter()
            .filter_map(|f| {
                if let Failure::Check(p) = f {
                    Some(p.iter().map(|p| p.kind.message()).collect::<Vec<_>>())
                } else {
                    None
                }
            })
            .flatten()
            .collect::<Vec<_>>()
    };
    // the dotted path is the same plane, and the journal the shell's bore
    // runs on is cut as the bore is: built, no refusal
    assert!(refused("dotted", "shell-1.bearing", "below").is_empty());
    assert!(refused("journal", "spindle-1 interface bearing-1", "below").is_empty());
    let along = refused("along", "spindle-1 interface bearing-1", "left");
    assert!(
        along.iter().any(|m| m.contains("`spindle-1 interface bearing-1` is a cylinder whose axis is not square to the way the section looks from the left")),
        "{along:?}"
    );
    let bolts = refused("bolts", "cap-1 interface bolts", "below");
    assert!(
        bolts.iter().any(|m| m
            .contains("`cap-1 interface bolts` is a pattern of holes, which gives no one plane")),
        "{bolts:?}"
    );
}

/// cad-core-008 ruling 4 (T5.1): a composite interface carries a datum of
/// its own, the axis of the circle inscribed in its lobes (V&S, composite
/// interfaces), so a section is cut through the shell's own `bearing`, its
/// five lobes one bore, rather than through the spindle's journal; the
/// shells ballooned in it. The example is written so from T5.1 (receipt
/// cad-core-009: it was cut so already at `4943258`, the datum the
/// composite's part build gives since T4.2).
#[test]
fn a_section_through_a_composite_interface_is_cut_on_its_inscribed_circles_axis() {
    let written = "headstock-views front-of section-view :through shell-1 interface bearing";
    assert!(HEADSTOCK.contains(written));
    let (o, _) = built("composite");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    // the datum: the inscribed circle, Ø40, not a lobe's Ø48 on its own axis
    let b = o.board();
    let shell = b
        .iter::<InstanceId>()
        .into_iter()
        .find(|i| b.get(*i).is_some_and(|i| i.name() == "shell-1"))
        .unwrap();
    let Some(InterfaceGeometry::Cylinder(datum)) = b.interface_at(shell, "bearing") else {
        panic!("{:?}", b.interface_at(shell, "bearing"));
    };
    assert!((datum.diameter - 40.0).abs() < 1e-6, "{datum:?}");
    // the section's plane through that axis
    let origin = b
        .iter::<ViewId>()
        .into_iter()
        .filter_map(|v| b.get(v))
        .find(|v| v.name() == "bearing-section")
        .and_then(|v| v.section()?.origin())
        .unwrap();
    let d = [0, 1, 2].map(|k| origin[k] - datum.point[k]);
    let t: f64 = (0..3).map(|k| d[k] * datum.direction[k]).sum();
    let off: f64 = (0..3)
        .map(|k| (d[k] - t * datum.direction[k]).powi(2))
        .sum::<f64>()
        .sqrt();
    assert!(off < 1e-6, "{origin:?} off the axis of {datum:?} by {off}");
    let a = o.assembly().unwrap();
    let shells: Vec<(&str, &str)> = a
        .balloons
        .iter()
        .filter(|b| b.instance.starts_with("shell"))
        .map(|b| (b.instance.as_str(), b.view.as_str()))
        .collect();
    assert_eq!(
        shells,
        [
            ("shell-1", "bearing-section"),
            ("shell-2", "bearing-section")
        ]
    );
    assert!(
        a.balloons.iter().all(|b| b.edge.is_some()),
        "{:?}",
        a.balloons
    );
}

/// A tbd part with no envelope is drawn as nothing: a balloon on it has
/// nothing to point at, and says so once the views are drawn.
#[test]
fn a_balloon_on_an_instance_drawn_as_nothing_is_refused() {
    let tbd = with_tbd_drive(LATHE);
    let lathe = tbd.replace(
        "tbd part :as drive :envelope 160 mm 160 mm 160 mm",
        "tbd part :as drive",
    );
    assert_ne!(lathe, tbd);
    let (path, out) = design("nothing", &lathe, "lathe.cad");
    let o = build_file_with(&path, &Persistent::new(), &out);
    let why: Vec<String> = o
        .failures()
        .iter()
        .filter_map(|f| {
            if let Failure::Check(p) = f {
                Some(p.iter().map(|p| p.kind.message()).collect::<Vec<_>>())
            } else {
                None
            }
        })
        .flatten()
        .collect();
    assert!(
        why.iter().any(|m| m.contains("drawn as nothing")),
        "{:?}",
        o.failures()
    );
}

/// Two builds, one document.
#[test]
fn the_drawn_headstocks_document_is_byte_stable() {
    for name in ["stable-a", "stable-b"] {
        let (o, _) = built(name);
        assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/assembly-drawing");
    assert_eq!(
        common::normalised(&root.join("stable-a/out/Assembly.FCStd")),
        common::normalised(&root.join("stable-b/out/Assembly.FCStd")),
    );
}

/// The lathe: clean at check, no query (its drive designed at T6.4, no tbd
/// left); Built; the headstock bolted on the seat, the tailstock on the rear
/// way, the carriage on the front way (T6.2), the feed in the track (T6.3),
/// the drive on the bed's end and the spindle's pulley on its journal
/// (T6.4), nothing pending; the bill with the headstock's, the tailstock's,
/// the carriage's, the feed's and the drive's nested; a balloon on each, its
/// item the bill's; the DXF headless.
#[test]
fn the_lathe_holds_the_headstock_as_one_item_among_pending_sub_assemblies() {
    let (path, _) = design("lathe-check", LATHE, "lathe.cad");
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let r = check_design(LATHE, &lexicon, path.parent().unwrap());
    assert!(r.is_clean(), "{:?}", r.problems());
    let queries: Vec<&str> = r.queries().iter().map(|q| q.node.as_str()).collect();
    assert!(queries.is_empty(), "{queries:?}");
    let (o, _) = lathe("lathe");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    // built, the same: nothing nested asks
    assert!(o.queries().is_empty(), "{:?}", o.queries());
    let a = o.assembly().unwrap();
    let pending: Vec<&str> = a
        .mates
        .iter()
        .filter(|m| m.state == "pending")
        .map(|m| m.name.as_str())
        .collect();
    assert!(pending.is_empty(), "{pending:?}");
    let bom = a.bom.as_ref().unwrap();
    let items: Vec<(u32, &str, bool, usize)> = bom
        .iter()
        .map(|i| (i.item, i.part.as_str(), i.tbd, i.nested.len()))
        .collect();
    assert_eq!(
        items,
        [
            (1, "lathe-bed", false, 0),
            (2, "headstock", false, 5),
            (3, "tailstock", false, 4),
            (4, "carriage", false, 3),
            (5, "feed", false, 3),
            (6, "drive", false, 3),
            (7, "drive-pulley", false, 0),
            (8, "drive-key", false, 0)
        ]
    );
    let balloons: Vec<(&str, u32)> = a
        .balloons
        .iter()
        .map(|b| (b.instance.as_str(), b.item))
        .collect();
    assert_eq!(
        balloons,
        [
            ("bed-1", 1),
            ("headstock-1", 2),
            ("tailstock-1", 3),
            ("carriage-1", 4),
            ("feed-1", 5),
            ("drive-1", 6),
            ("drive-pulley-1", 7)
        ]
    );
    let x = &o.exports()[0];
    assert_eq!((x.format, x.executor), ("dxf", Executor::Headless));
}

/// The lathe's document, and the headstock's under it, are the same over
/// two builds.
#[test]
fn the_lathes_documents_are_byte_stable() {
    for name in ["lathe-a", "lathe-b"] {
        let (o, _) = lathe(name);
        assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/assembly-drawing");
    for doc in [
        "out/Assembly.FCStd",
        "out/headstock/Assembly.FCStd",
        "out/tailstock/Assembly.FCStd",
    ] {
        assert_eq!(
            common::normalised(&root.join("lathe-a").join(doc)),
            common::normalised(&root.join("lathe-b").join(doc)),
            "{doc}"
        );
    }
}

/// SVG and PDF, by the GUI, of both examples with those exports added: the
/// balloons and the table drawn with the views, the headstock in the
/// lathe's. The lathe's DXFs are two, a sheet each: its GA and its bill
/// (cad-core-021).
#[test]
#[ignore = "starts the GUI renderer: run with --ignored"]
fn the_examples_drawings_are_rendered_by_the_gui() {
    for (name, top, src, stem, dxfs) in [
        ("rendered", "headstock.cad", HEADSTOCK, "headstock", 1),
        ("rendered-lathe", "lathe.cad", LATHE, "lathe", 2),
    ] {
        let src = format!(
            "{src}drawing export :as svg :to {stem}.svg\ndrawing export :as pdf :to {stem}.pdf\n"
        );
        let (path, out) = design(name, &src, top);
        let o = build_file_with(&path, &Persistent::new(), &out);
        assert_ne!(o.status(), Status::Failed, "{name}: {:?}", o.failures());
        let made: Vec<(&str, Executor)> =
            o.exports().iter().map(|x| (x.format, x.executor)).collect();
        let mut want = vec![("dxf", Executor::Headless); dxfs];
        want.extend([("svg", Executor::Gui), ("pdf", Executor::Gui)]);
        assert_eq!(made, want, "{name}");
        let svg = std::fs::read_to_string(out.join(format!("{stem}.svg"))).unwrap();
        assert!(svg.len() > 1000);
    }
}

/// A view is held against its sheet at check (cad-asm-004 ruling 7; refused
/// since the frame-fit row, cad-core-021, a warning before): the lathe on A4
/// at 1:10, its group at 90, 20, puts its right view over the title block, a
/// refusal naming it (C0089) before anything is built (from
/// what is predicted then: the tbd drive's envelope, the one tbd left since
/// the feed was designed at T6.3, which moved the group from 65, 50; a made
/// part's box is its own build's) and again in the build, with every part's
/// box (which there puts the front and top over it too: the board's boxes at
/// check are the drive's alone); on A3, as the example has it, nothing is
/// said.
#[test]
fn a_view_over_the_title_block_is_refused_at_check() {
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let tbd = with_tbd_drive(LATHE);
    let a4 = tbd.replacen("sheet :size A3", "sheet :size A4", 1).replace(
        ":scale 1:5 :at 130 mm 150 mm :as lathe-views",
        ":scale 1:10 :at 90 mm 20 mm :as lathe-views",
    );
    assert_ne!(a4, tbd);
    let (path, _) = design("a4", &a4, "lathe.cad");
    let r = check_design(&a4, &lexicon, path.parent().unwrap());
    let red: Vec<String> = r
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0089")
        .map(|p| p.kind.message())
        .collect();
    assert_eq!(red.len(), 1, "{:?}", r.problems());
    assert!(
        red[0].contains("`lathe-views.right`") && red[0].contains("over the title block"),
        "{red:?}"
    );
    assert!(r.has_errors(), "a refusal: {:?}", r.problems());
    // built: refused at its check, nothing run
    let o = build_file_with(&path, &Persistent::new(), &path.with_file_name("out"));
    assert_eq!(o.status(), Status::Failed, "{:?}", o.failures());
    let built: Vec<String> = o
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0089")
        .map(|p| p.kind.message())
        .collect();
    assert!(
        built.iter().any(|w| w.contains("`lathe-views.right`")),
        "{built:?}"
    );
    let (path, _) = design("a3", LATHE, "lathe.cad");
    let r = check_design(LATHE, &lexicon, path.parent().unwrap());
    assert!(
        r.problems().iter().all(|p| p.kind.code() != "C0089"),
        "{:?}",
        r.problems()
    );
}
