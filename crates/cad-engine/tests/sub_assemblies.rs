//! Sub-assemblies (T3.4 step 1; cad-asm-001 ruling 6): a part file may
//! itself name parts. `part "headstock.cad" :as headstock` builds the
//! headstock as an assembly of its own, into its own directory, and brings it
//! onto this board as one unit with what its build recorded: the box its
//! links fill, its made parts' volume, how many instances it holds, its
//! mobility, and the interfaces it exposes outward (`cap-2.bolts expose`),
//! placed where its instances are, in its own frame. Its
//! mates are not solved again; its instances are not addressable from above.
//! It lowers to a link to its own document's container of links, and a tbd
//! part inside it makes the whole Partial.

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

use cad_board::api::assembly::{InterfaceGeometry, PartFacts, PartSource};
use cad_engine::api::{
    build::{Persistent, build_file_with, check_design},
    outcome::{Failure, Outcome, Status},
};
use cad_vocab::api::lexicon::Lexicon;
use std::path::{Path, PathBuf};

const EXAMPLES: &str = "../../examples";
const HEADSTOCK: &str = include_str!("../../../examples/headstock.cad");

/// The headstock mated, above its drawing (examples/headstock.cad since T4.6
/// step 0; its own `base`, `feet` and `drive-end` exposed outward): what
/// these tests add to.
fn mated() -> &'static str {
    HEADSTOCK
        .split("\n\\ The drawing")
        .next()
        .expect("the mated headstock")
}

/// The headstock with a tbd chuck on the spindle's nose (its mate pending,
/// placed by hand clear meanwhile), exposing outward the spindle's second
/// journal, the nose cap's bolt holes (that cap is turned to face along the
/// bore), the chuck's register and the drive end's face.
fn headstock() -> String {
    format!(
        "{}\ntbd part :as chuck :envelope Ø150 mm 80 mm\n\
         chuck expose :kind bore :nominal Ø110 mm :as register\n\
         chuck instance :as chuck-1\n\
         chuck-1 place :at 260 mm 80 mm 110 mm :rotate y 90 deg\n\
         chuck-1.register spindle-1.flange-journal mate :as chuck-on-the-nose\n\
         spindle-1.bearing-2 expose :kind journal :as nose-journal\n\
         cap-2.bolts expose :kind bolt-circle :as nose-cap-bolts\n\
         chuck-1.register expose :kind bore :as chuck-register\n\
         housing-1.drive-end expose :kind face :as drive-face\n",
        mated()
    )
}

/// A lathe stub: the headstock as a sub-assembly, on a tbd bed it is mated to
/// (pending: the bed is not designed), placed by hand meanwhile.
const LATHE: &str = "part \"headstock.cad\" :as headstock
tbd part :as bed :envelope 1000 mm 200 mm 100 mm
bed expose :kind face :as top
headstock instance :as headstock-1
bed instance :as bed-1
bed-1 ground
headstock-1 place :at 0 mm 0 mm 100 mm
headstock-1 interface base bed-1 interface top mate :as on-the-bed
";

/// A scratch design directory holding every example's file, the headstock
/// (`headstock` its source) and a top-level assembly.
fn design(name: &str, headstock: &str, top: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/sub-assemblies").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(EXAMPLES).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    for (f, src) in [("headstock.cad", headstock), ("lathe.cad", top)] {
        std::fs::write(dir.join(f), src).unwrap();
    }
    (dir.join("lathe.cad"), dir.join("out"))
}

fn facts<'a>(o: &'a Outcome, name: &str) -> &'a PartFacts {
    let b = o.board();
    b.parts()
        .into_iter()
        .find_map(|id| {
            let p = b.part(id)?;
            match p.source() {
                PartSource::Made { facts, .. } if p.name() == name => facts.as_ref(),
                PartSource::Made { .. } | PartSource::Tbd { .. } => None,
            }
        })
        .expect("the part's facts")
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6)
}

/// The headstock comes up as one unit: its facts are its own build's (seven
/// instances, mobility 3: the spindle's turn and the pending chuck's two, its
/// bore on the flange journal predicted cylindrical (cad-core-023 S2), the
/// chuck's envelope its placeholder volume, the made parts' volume), the
/// interfaces it exposes are placed where its instances are, and the whole is
/// Partial for the tbd chuck and bed.
#[test]
fn a_sub_assembly_comes_up_as_one_unit_with_its_recorded_facts() {
    let (path, out) = design("unit", &headstock(), LATHE);
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    assert!(o.failures().is_empty());
    let f = facts(&o, "headstock");
    let a = f.assembly.as_ref().expect("a sub-assembly's facts");
    assert_eq!(a.instances, 7);
    assert_eq!(a.mobility, 3);
    let chuck = std::f64::consts::PI * 75.0 * 75.0 * 80.0;
    assert!((a.placeholders - chuck).abs() < 1e-3, "{}", a.placeholders);
    // the made parts' volume: the housing, two shells, the spindle and the
    // two caps, as each built alone
    let alone = |file: &str| {
        let dir = out.with_file_name(format!("alone-{file}"));
        let _ = std::fs::remove_dir_all(&dir);
        let o = cad_engine::api::build::build_file(&path.with_file_name(file), &dir);
        o.kernel().unwrap().volume
    };
    let made = alone("headstock-housing.cad")
        + 2.0 * alone("bearing-shell.cad")
        + alone("spindle.cad")
        + alone("drive-cap.cad")
        + alone("nose-cap.cad");
    assert!(
        (f.volume - made).abs() < 1e-3,
        "{} against {made}",
        f.volume
    );
    // the box its links fill, from the spindle's drive end to the chuck's
    // envelope past its nose
    assert!(near(f.envelope.min, [-58.0, 0.0, 0.0]), "{:?}", f.envelope);
    assert!(
        near(f.envelope.max, [340.0, 160.0, 200.0]),
        "{:?}",
        f.envelope
    );
    let named: Vec<&str> = f.interfaces.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        named,
        [
            "base",
            "feet",
            "drive-end",
            "drive-step",
            "spindle-axis",
            "key-floor",
            "key-side",
            "key-end",
            "nose-journal",
            "nose-cap-bolts",
            "chuck-register",
            "drive-face"
        ]
    );
    // the housing's bottom, the headstock's own `base`: facing down
    match &f.interfaces[0].geometry {
        Some(InterfaceGeometry::Plane(p)) => {
            assert!(near(p.origin, [110.0, 80.0, 0.0]), "{p:?}");
            assert!(near(p.normal, [0.0, 0.0, -1.0]));
        }
        other => panic!("{other:?}"),
    }
    // the spindle's axis (T6.1), journal-1's, where the solver put the
    // spindle: 110 up on the bore's line
    match &f.interfaces[4].geometry {
        Some(InterfaceGeometry::Cylinder(c)) => {
            assert!(near(c.point, [-3.0, 80.0, 110.0]), "{c:?}");
            assert!(near(c.direction, [1.0, 0.0, 0.0]));
        }
        other => panic!("{other:?}"),
    }
    // the spindle's second journal where the solver put the spindle: on the
    // bore's axis, 160 to 200 along the housing, in the nose-end shell
    match &f.interfaces[8].geometry {
        Some(InterfaceGeometry::Cylinder(c)) => {
            assert!(near(c.point, [160.0, 80.0, 110.0]), "{c:?}");
            assert!(near(c.direction, [1.0, 0.0, 0.0]));
            assert_eq!((c.diameter, c.length), (40.0, 40.0));
        }
        other => panic!("{other:?}"),
    }
    // the nose cap's holes, turned with the cap to run along the bore: on
    // Ø132 about the axis, each read from its least end
    match &f.interfaces[9].geometry {
        Some(InterfaceGeometry::Holes(hs)) => {
            assert_eq!(hs.len(), 4);
            assert!(
                hs.iter()
                    .any(|h| near(h.point, [220.0, 80.0, 176.0])
                        && near(h.direction, [1.0, 0.0, 0.0])),
                "{hs:?}"
            );
            assert!(hs.iter().all(|h| (h.length - 10.0).abs() < 1e-9));
        }
        other => panic!("{other:?}"),
    }
    // a tbd part's interface has no geometry, from above as inside
    assert_eq!(f.interfaces[10].geometry, None);
    // from above it is one rigid unit: two instances, nothing of its own mates
    let asm = o.assembly().expect("the lathe's facts");
    assert_eq!(asm.instances, 2);
    let mates: Vec<&str> = asm.mates.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(mates, ["on-the-bed"]);
    assert_eq!(asm.mates[0].state, "pending");
    // pending on the tbd bed, its removal predicted: a face on a face, planar
    assert_eq!(asm.dof.mobility, 3);
    // the total is of made parts: the headstock's, not its chuck's envelope
    assert!((asm.volume - made).abs() < 1e-3, "{}", asm.volume);
    let link = o
        .instances()
        .iter()
        .find(|i| i.name == "headstock-1")
        .unwrap();
    assert!(
        (link.volume.unwrap() - (made + chuck)).abs() < 1e-3,
        "{link:?}"
    );
    // the headstock's own tbd chuck is listed, nested under the name the
    // lathe knows it by (cad-asm-004 ruling 6)
    let queries: Vec<&str> = o.queries().iter().map(|q| q.node.as_str()).collect();
    assert_eq!(queries, ["bed", "headstock.chuck"]);
    // the bed's top touches the headstock's underside: asked, and clear
    assert!(
        o.assembly()
            .unwrap()
            .interference
            .iter()
            .all(|i| !i.interferes)
    );
}

/// It lowers to a link to the sub-assembly's own document, to the container
/// holding its links; its instances are no objects of this document.
#[test]
fn a_sub_assembly_is_a_link_to_its_own_documents_container() {
    let (path, out) = design("link", &headstock(), LATHE);
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let py = std::fs::read_to_string(out.join("Assembly.py")).unwrap();
    let opened: Vec<&str> = py
        .lines()
        .filter(|l| l.contains("App.openDocument("))
        .collect();
    assert_eq!(opened.len(), 1, "{py}");
    assert!(opened[0].ends_with("/headstock/Assembly.FCStd\")"), "{py}");
    assert!(
        py.lines()
            .any(|l| l == "l.LinkedObject = pd0.getObject('Assembly')"),
        "{py}"
    );
    // the headstock's own document, built in its own directory, holds its
    // links in that container
    let own = std::fs::read_to_string(out.join("headstock/Assembly.py")).unwrap();
    assert!(
        own.lines()
            .any(|l| l == "a = doc.addObject('App::LinkGroup', 'Assembly')")
    );
    assert!(own.contains(
        "a.ElementList = [doc.getObject('housing_1'), doc.getObject('shell_1'), doc.getObject('shell_2'), doc.getObject('spindle_1'), doc.getObject('cap_1'), doc.getObject('cap_2'), doc.getObject('chuck_1')]"
    ), "{own}");
    for l in [
        "housing_1",
        "shell_1",
        "shell_2",
        "spindle_1",
        "cap_1",
        "cap_2",
        "chuck_1",
    ] {
        assert!(!py.contains(&format!("'{l}'")), "{l} in:\n{py}");
    }
}

/// From above only what it exposes is there: an interface of one of its
/// instances that it does not expose is refused, naming what it offers, and
/// its instances' names are unknown here; all before anything is built.
#[test]
fn a_sub_assemblys_instances_are_not_addressable_from_above() {
    let lex = Lexicon::base().unwrap();
    let asking =
        format!("{LATHE}headstock-1 interface nose-end bed-1 interface top mate :as on-its-end\n");
    let (path, _) = design("hidden", &headstock(), &asking);
    let rep = check_design(
        &std::fs::read_to_string(&path).unwrap(),
        &lex,
        path.parent().unwrap(),
    );
    let refused = rep
        .problems()
        .iter()
        .find(|p| p.kind.code() == "C0063")
        .unwrap_or_else(|| panic!("{:?}", rep.problems()));
    let m = refused.kind.message();
    assert!(
        m.contains("nose-end") && m.contains("drive-face") && m.contains("nose-journal"),
        "{m}"
    );
    let naming = format!("{LATHE}cap-1 ground\n");
    let (path, _) = design("hidden-name", &headstock(), &naming);
    let rep = check_design(
        &std::fs::read_to_string(&path).unwrap(),
        &lex,
        path.parent().unwrap(),
    );
    assert!(
        rep.problems()
            .iter()
            .any(|p| p.kind.code() == "C0004" && p.kind.message().contains("cap-1")),
        "{:?}",
        rep.problems()
    );
}

/// What it exposes is what its instance's part offers: another kind, another
/// nominal or fit, or a layout written again is refused at check, C0076 and
/// the named value; a sub-assembly that names itself through its parts is a
/// failure before anything is built.
#[test]
fn what_a_sub_assembly_exposes_is_its_instances_interface_as_it_is() {
    let lex = Lexicon::base().unwrap();
    for (line, code, says) in [
        (
            "spindle-1.bearing-2 expose :kind bore :as wrong-kind\n",
            "C0076",
            "that is a journal, not a bore",
        ),
        (
            "spindle-1.bearing-2 expose :kind journal :nominal Ø42 mm :as wrong-size\n",
            "C0076",
            "its nominal is Ø40 mm, not Ø42 mm",
        ),
        (
            "spindle-1.bearing-2 expose :kind journal :fit h6 :as wrong-fit\n",
            "C0076",
            "its fit is g6, not h6",
        ),
        (
            "cap-1.bolts expose :kind bolt-circle :count 4 off :as laid-again\n",
            "C0010",
            "the layout is carried",
        ),
    ] {
        let rep = cad_vocab::api::check::check_assembly(
            &format!("{}\n{line}", mated()),
            &lex,
            &cad_vocab::api::check::Parts::new(),
            &offers(&lex),
        );
        assert!(
            rep.problems()
                .iter()
                .any(|p| p.kind.code() == code && p.kind.message().contains(says)),
            "{line}: {:?}",
            rep.problems()
        );
    }
    // the headstock naming itself: refused, and nothing built
    let looping = format!("{}part \"headstock.cad\" :as again\n", headstock());
    let (path, out) = design("cycle", &looping, LATHE);
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Failed);
    let [Failure::Part { why, failures, .. }] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(why, "its own parts could not be read");
    assert!(
        matches!(failures.as_slice(), [Failure::Part { why, .. }] if why.contains("names itself")),
        "{failures:?}"
    );
    assert!(!out.join("Assembly.FCStd").exists());
}

/// The headstock's parts' interfaces, as their own files declare them.
fn offers(lex: &Lexicon) -> cad_vocab::api::check::Offers {
    let mut o = cad_vocab::api::check::Offers::new();
    for f in [
        "headstock-housing.cad",
        "bearing-shell.cad",
        "spindle.cad",
        "drive-cap.cad",
        "nose-cap.cad",
    ] {
        let src = std::fs::read_to_string(Path::new(EXAMPLES).join(f)).unwrap();
        o.insert(
            f.to_owned(),
            check_design(&src, lex, Path::new(EXAMPLES)).offers(),
        );
    }
    o
}

/// Its documents, and the lathe's, are the same over two builds.
#[test]
fn a_sub_assemblys_documents_are_byte_stable() {
    for name in ["stable-a", "stable-b"] {
        let (path, out) = design(name, &headstock(), LATHE);
        let o = build_file_with(&path, &Persistent::new(), &out);
        assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    }
    let root = Path::new("target/engine-out/sub-assemblies");
    for doc in ["out/Assembly.FCStd", "out/headstock/Assembly.FCStd"] {
        assert_eq!(
            common::normalised(&root.join("stable-a").join(doc)),
            common::normalised(&root.join("stable-b").join(doc)),
            "{doc}"
        );
    }
}

/// cad-core-006 ruling 6: a reference into a part that could not be read
/// adds nothing beyond the part's own failure, dotted (`headstock-1.base`)
/// as worded (`headstock-1 interface base`): one failure per unreadable part.
#[test]
fn a_dotted_reference_into_an_unreadable_part_is_as_quiet_as_the_worded_one() {
    let lex = Lexicon::base().unwrap();
    let looping = format!("{}part \"headstock.cad\" :as again\n", headstock());
    let worded = "headstock-1 interface base bed-1 interface top mate :as on-the-bed\n";
    assert!(LATHE.ends_with(worded));
    let dotted = LATHE.replace(worded, "headstock-1.base bed-1.top mate :as on-the-bed\n");
    let codes = |name: &str, top: &str| {
        let (path, _) = design(name, &looping, top);
        let rep = check_design(
            &std::fs::read_to_string(&path).unwrap(),
            &lex,
            path.parent().unwrap(),
        );
        rep.problems()
            .iter()
            .map(|p| (p.kind.code(), p.kind.message()))
            .collect::<Vec<_>>()
    };
    let (w, d) = (codes("quiet-worded", LATHE), codes("quiet-dotted", &dotted));
    // the check reads nothing of the part, so says nothing of it; the build
    // fails on the part alone
    assert_eq!(w, []);
    assert_eq!(d, w);
    let (path, out) = design("quiet-dotted-build", &looping, &dotted);
    let o = build_file_with(&path, &Persistent::new(), &out);
    let [Failure::Part { why, .. }] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(why, "its own parts could not be read");
}
