//! The assembly drawing, built (T3.4 steps 3 and 4): examples/headstock.cad,
//! the headstock's links
//! projected as one shape in a third-angle group at 1:2 on an A3 sheet; a
//! balloon on each instance, its leader's tip on the instance's projected
//! centroid, its text the bill's item, the kernel's report of where it is
//! held against where the board placed it; the bill drawn as a table (a sheet
//! of cells drawn by `TechDraw::DrawViewSpreadsheet`); the centre distance of
//! the two caps' seats dimensioned between the two instances' interfaces,
//! resolved in the view as T2.4's are and measured 60. The DXF is written
//! headless (it carries the views and the dimension; TechDraw's DXF writer
//! writes no balloon and no table); SVG and PDF under the GUI. Byte-stable.
//! And examples/lathe-stub.cad: the headstock as one item on a tbd bed.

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

use cad_engine::api::{
    Executor, Failure, Outcome, Persistent, Status, build_file_with, check_design,
};
use std::path::{Path, PathBuf};

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");
const CAP: &str = include_str!("../../../examples/bearing-cap.cad");
const HEADSTOCK: &str = include_str!("../../../examples/headstock-capped.cad");

const LATHE: &str = include_str!("../../../examples/lathe-stub.cad");

/// An example as the gate builds it: its drawing's SVG and PDF, which only
/// the GUI renderer writes, left out.
fn headless(src: &str) -> String {
    src.lines()
        .filter(|l| !l.contains("export :as svg") && !l.contains("export :as pdf"))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// A scratch design directory holding the headstock (`headstock` its
/// source), its parts and the lathe stub; the path of `top` in it.
fn design(name: &str, headstock: &str, top: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/assembly-drawing").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (f, src) in [
        ("spindle-housing-interfaces.cad", HOUSING.to_owned()),
        ("bearing-cap.cad", CAP.to_owned()),
        ("headstock-capped.cad", headstock.to_owned()),
        ("lathe-stub.cad", headless(LATHE)),
    ] {
        std::fs::write(dir.join(f), src).unwrap();
    }
    (dir.join(top), dir.join("out"))
}

/// examples/headstock-capped.cad, headless, built.
fn built(name: &str) -> (Outcome, PathBuf) {
    let (path, out) = design(name, &headless(HEADSTOCK), "headstock-capped.cad");
    let o = build_file_with(&path, &Persistent::new(), &out);
    (o, out)
}

/// examples/lathe-stub.cad, headless, built.
fn lathe(name: &str) -> (Outcome, PathBuf) {
    let (path, out) = design(name, &headless(HEADSTOCK), "lathe-stub.cad");
    let o = build_file_with(&path, &Persistent::new(), &out);
    (o, out)
}

/// Partial (the spindle is tbd) and nothing failed; each balloon where the
/// board placed it, its item the bill's; the seats' centre distance 60, the
/// board's number and the kernel's; the DXF headless.
#[test]
fn the_headstock_is_drawn_with_its_balloons_table_and_seat_dimension() {
    let (o, out) = built("drawn");
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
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
            ("cap-1-balloon", "cap-1", 2),
            ("cap-2-balloon", "cap-2", 2),
            ("spindle-balloon", "spindle-1", 3),
        ]
    );
    // the bubble 20 mm up and right on the sheet: 40 in the view at 1:2
    for b in &a.balloons {
        assert_eq!(b.view, "headstock-views.front");
        assert!((b.bubble[0] - b.tip[0] - 40.0).abs() < 1e-6, "{b:?}");
        assert!((b.bubble[1] - b.tip[1] - 40.0).abs() < 1e-6, "{b:?}");
    }
    // the board's tips, held against the kernel's report in the build: the
    // caps' seats 60 apart in the view, the housing between them
    let tip = |n: &str| a.balloons.iter().find(|b| b.name == n).unwrap().tip;
    assert!(tip("cap-1-balloon")[1] > tip("housing-balloon")[1]);
    assert!(tip("cap-2-balloon")[1] < tip("housing-balloon")[1]);
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "seat-centres")
        .unwrap();
    assert!(d.resolution.starts_with("resolved"), "{d:?}");
    assert_eq!(d.view_refs.len(), 2, "{d:?}");
    assert!((d.predicted.unwrap() - 60.0).abs() < 1e-6, "{d:?}");
    assert!((d.measured.unwrap() - 60.0).abs() < 1e-3, "{d:?}");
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
        "TechDraw::DrawViewSpreadsheet",
        "Spreadsheet::Sheet",
    ] {
        assert!(doc.contains(ty), "{ty}");
    }
    assert_eq!(doc.matches("type=\"TechDraw::DrawViewBalloon\"").count(), 4);
    // two rounds, the document saved over once: no backup is left beside it
    // (cad-asm-004 ruling 5)
    let backups: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".FCBak"))
        .collect();
    assert!(backups.is_empty(), "{backups:?}");
    // each balloon on an edge of its own instance (cad-asm-004 ruling 3)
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
    let headstock = HEADSTOCK.replace(
        "tbd part :as spindle :envelope Ø50 mm 300 mm",
        "tbd part :as spindle",
    );
    assert_ne!(headstock, HEADSTOCK);
    let (path, out) = design("nothing", &headless(&headstock), "headstock-capped.cad");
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
        assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/assembly-drawing");
    assert_eq!(
        common::normalised(&root.join("stable-a/out/Assembly.FCStd")),
        common::normalised(&root.join("stable-b/out/Assembly.FCStd")),
    );
}

/// The lathe stub: clean at check but for the tbd bed's query (the
/// headstock's own tbd spindle is its own build's, and the build lists it,
/// nested); Partial; the headstock's
/// base on the bed's top pending; the bill with the headstock's nested; a
/// balloon on each, the bed's item 1; the DXF headless.
#[test]
fn the_lathe_stub_holds_the_headstock_as_one_item_on_a_pending_bed() {
    let (path, _) = design("lathe-check", &headless(HEADSTOCK), "lathe-stub.cad");
    let lexicon = cad_vocab::api::Lexicon::base().unwrap();
    let src = std::fs::read_to_string(&path).unwrap();
    let r = check_design(&src, &lexicon, path.parent().unwrap());
    assert!(r.is_clean(), "{:?}", r.problems());
    let queries: Vec<&str> = r.queries().iter().map(|q| q.node.as_str()).collect();
    assert_eq!(queries, ["bed"]);
    let (o, _) = lathe("lathe");
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    // the headstock's own tbd spindle is listed, nested under the name the
    // lathe knows it by (cad-asm-004 ruling 6)
    let built: Vec<&str> = o.queries().iter().map(|q| q.node.as_str()).collect();
    assert_eq!(built, ["bed", "headstock.spindle"]);
    let a = o.assembly().unwrap();
    let mates: Vec<(&str, &str)> = a.mates.iter().map(|m| (m.name.as_str(), m.state)).collect();
    assert_eq!(mates, [("on-the-bed", "pending")]);
    let bom = a.bom.as_ref().unwrap();
    let items: Vec<(u32, &str, bool, usize)> = bom
        .iter()
        .map(|i| (i.item, i.part.as_str(), i.tbd, i.nested.len()))
        .collect();
    assert_eq!(items, [(1, "bed", true, 0), (2, "headstock", false, 3)]);
    let balloons: Vec<(&str, u32)> = a
        .balloons
        .iter()
        .map(|b| (b.instance.as_str(), b.item))
        .collect();
    assert_eq!(balloons, [("bed-1", 1), ("headstock-1", 2)]);
    let x = &o.exports()[0];
    assert_eq!((x.format, x.executor), ("dxf", Executor::Headless));
}

/// The lathe stub's document, and the headstock's under it, are the same
/// over two builds.
#[test]
fn the_lathe_stubs_documents_are_byte_stable() {
    for name in ["lathe-a", "lathe-b"] {
        let (o, _) = lathe(name);
        assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/assembly-drawing");
    for doc in ["out/Assembly.FCStd", "out/headstock-capped/Assembly.FCStd"] {
        assert_eq!(
            common::normalised(&root.join("lathe-a").join(doc)),
            common::normalised(&root.join("lathe-b").join(doc)),
            "{doc}"
        );
    }
}

/// SVG and PDF, by the GUI, of both examples as written: the balloons and
/// the table drawn with the views, the headstock in the lathe stub's.
#[test]
#[ignore = "starts the GUI renderer: run with --ignored"]
fn the_examples_drawings_are_rendered_by_the_gui() {
    for (name, top, stem) in [
        ("rendered", "headstock-capped.cad", "headstock"),
        ("rendered-lathe", "lathe-stub.cad", "lathe-stub"),
    ] {
        let (path, out) = design(name, HEADSTOCK, top);
        std::fs::write(path.with_file_name("lathe-stub.cad"), LATHE).unwrap();
        let o = build_file_with(&path, &Persistent::new(), &out);
        assert_eq!(o.status(), Status::Partial, "{name}: {:?}", o.failures());
        let made: Vec<(&str, Executor)> =
            o.exports().iter().map(|x| (x.format, x.executor)).collect();
        assert_eq!(
            made,
            [
                ("dxf", Executor::Headless),
                ("svg", Executor::Gui),
                ("pdf", Executor::Gui)
            ]
        );
        let svg = std::fs::read_to_string(out.join(format!("{stem}.svg"))).unwrap();
        assert!(svg.len() > 1000);
    }
}

/// A view is held against its sheet at check (cad-asm-004 ruling 7): the
/// headstock on A4 at 1:2, as cad-asm-004 first laid it, puts its right
/// view over the title block, a warning naming it (W0001) before anything
/// is built (from what is predicted then: the tbd spindle's envelope; a
/// made part's box is its own build's) and again in the build, with every
/// part's box; on A3, as the example has it, nothing is said.
#[test]
fn a_view_over_the_title_block_is_a_warning_at_check() {
    let lexicon = cad_vocab::api::Lexicon::base().unwrap();
    let a4 = HEADSTOCK
        .replace("sheet :size A3", "sheet :size A4")
        .replace(
            ":at 100 mm 165 mm :as headstock-views",
            ":at 60 mm 110 mm :as headstock-views",
        );
    assert_ne!(a4, HEADSTOCK);
    let (path, _) = design("a4", &headless(&a4), "headstock-capped.cad");
    let r = check_design(&headless(&a4), &lexicon, path.parent().unwrap());
    let red: Vec<String> = r
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "W0001")
        .map(|p| p.kind.message())
        .collect();
    assert_eq!(red.len(), 1, "{:?}", r.problems());
    assert!(
        red[0].contains("`headstock-views.right`") && red[0].contains("over the title block"),
        "{red:?}"
    );
    assert!(
        !r.has_errors(),
        "a warning, not an error: {:?}",
        r.problems()
    );
    // built, the parts' own boxes known: the same, and the front clear
    let o = build_file_with(&path, &Persistent::new(), &path.with_file_name("out"));
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let built: Vec<String> = o
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "W0001")
        .map(|p| p.kind.message())
        .collect();
    assert_eq!(built.len(), 1, "{built:?}");
    assert!(built[0].contains("`headstock-views.right`"), "{built:?}");
    let (path, _) = design("a3", &headless(HEADSTOCK), "headstock-capped.cad");
    let r = check_design(&headless(HEADSTOCK), &lexicon, path.parent().unwrap());
    assert!(
        r.problems().iter().all(|p| p.kind.code() != "W0001"),
        "{:?}",
        r.problems()
    );
}
