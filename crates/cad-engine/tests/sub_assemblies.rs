//! Sub-assemblies (T3.4 step 1; cad-asm-001 ruling 6): a part file may
//! itself name parts. `part "headstock.cad" :as headstock` builds the
//! headstock as an assembly of its own, into its own directory, and brings it
//! onto this board as one unit with what its build recorded: the box its
//! links fill, its made parts' volume, how many instances it holds, its
//! mobility, and the interfaces it exposes outward (`cap-2 interface
//! bolt-holes expose`), placed where its instances are, in its own frame. Its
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

use cad_board::api::{InterfaceGeometry, PartFacts, PartSource};
use cad_engine::api::{Failure, Outcome, Persistent, Status, build_file_with, check_design};
use cad_vocab::api::Lexicon;
use std::path::{Path, PathBuf};

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");
const CAP: &str = include_str!("../../../examples/bearing-cap.cad");
const HEADSTOCK: &str = include_str!("../../../examples/headstock-capped.cad");

/// The headstock mated, above its drawing (T3.4 step 4; its own `base`
/// exposed outward): what these tests add to.
fn mated() -> &'static str {
    HEADSTOCK
        .split("\n\\ The drawing")
        .next()
        .expect("the mated headstock")
}

/// The headstock, exposing outward the housing's bore, the lower cap's bolt
/// holes (that cap is turned over), the tbd spindle's journal, and a face to
/// stand it by.
fn headstock() -> String {
    format!(
        "{}\nhousing-1 interface bore expose :kind bore :as spindle-bore\n\
         cap-2 interface bolt-holes expose :kind bolt-pattern :as hold-down\n\
         spindle-1 interface journal expose :kind journal :as spindle-journal\n\
         housing-1 interface bottom expose :kind face :as underside\n",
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
headstock-1 place :at 0 mm 0 mm 115 mm
headstock-1 interface underside bed-1 interface top mate :as on-the-bed
";

/// A scratch design directory holding the headstock and its parts, and a
/// top-level assembly.
fn design(name: &str, headstock: &str, top: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new("target/engine-out/sub-assemblies").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (f, src) in [
        ("spindle-housing-interfaces.cad", HOUSING),
        ("bearing-cap.cad", CAP),
        ("headstock.cad", headstock),
        ("lathe.cad", top),
    ] {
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

/// The headstock comes up as one unit: its facts are its own build's (four
/// instances, mobility 6, the spindle's envelope its placeholder volume, the
/// three made parts' volume), the interfaces it exposes are placed where its
/// instances are, and the whole is Partial for the tbd spindle and bed.
#[test]
fn a_sub_assembly_comes_up_as_one_unit_with_its_recorded_facts() {
    let (path, out) = design("unit", &headstock(), LATHE);
    let o = build_file_with(&path, &Persistent::new(), &out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    assert!(o.failures().is_empty());
    let f = facts(&o, "headstock");
    let a = f.assembly.as_ref().expect("a sub-assembly's facts");
    assert_eq!(a.instances, 4);
    assert_eq!(a.mobility, 6);
    let spindle = std::f64::consts::PI * 25.0 * 25.0 * 300.0;
    assert!(
        (a.placeholders - spindle).abs() < 1e-3,
        "{}",
        a.placeholders
    );
    // the made parts' volume: the housing and two caps, as each built alone
    let alone = |file: &str| {
        let src = std::fs::read_to_string(path.parent().unwrap().join(file)).unwrap();
        let dir = out.with_file_name(format!("alone-{file}"));
        let _ = std::fs::remove_dir_all(&dir);
        let o = cad_engine::api::build_with(&src, &Persistent::new(), &dir);
        o.kernel().unwrap().volume
    };
    let made = alone("spindle-housing-interfaces.cad") + 2.0 * alone("bearing-cap.cad");
    assert!(
        (f.volume - made).abs() < 1e-3,
        "{} against {made}",
        f.volume
    );
    // the box its links fill, the spindle's envelope among them
    assert!(near(f.envelope.min, [0.0, 0.0, -15.0]), "{:?}", f.envelope);
    assert!(
        near(f.envelope.max, [120.0, 225.0, 300.0]),
        "{:?}",
        f.envelope
    );
    let named: Vec<&str> = f.interfaces.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        named,
        [
            "base",
            "spindle-bore",
            "hold-down",
            "spindle-journal",
            "underside"
        ]
    );
    // the lower cap's outer face, the headstock's own `base`: turned over
    // with the cap, facing down at its underside
    match &f.interfaces[0].geometry {
        Some(InterfaceGeometry::Plane(p)) => {
            assert!(near(p.origin, [60.0, 40.0, -15.0]), "{p:?}");
            assert!(near(p.normal, [0.0, 0.0, -1.0]));
        }
        other => panic!("{other:?}"),
    }
    // the bore where the grounded housing has it (59 long: the lead-in's
    // chamfer takes the last millimetre)
    match &f.interfaces[1].geometry {
        Some(InterfaceGeometry::Cylinder(c)) => {
            assert!(near(c.point, [60.0, 40.0, 0.0]), "{c:?}");
            assert!(near(c.direction, [0.0, 0.0, 1.0]));
            assert_eq!((c.diameter, c.length), (40.0, 59.0));
        }
        other => panic!("{other:?}"),
    }
    // the turned-over cap's holes: (x, y, z) to (x, 80 − y, −z), each read
    // from its least end along the axis again
    match &f.interfaces[2].geometry {
        Some(InterfaceGeometry::Holes(hs)) => {
            assert_eq!(hs.len(), 4);
            assert!(
                hs.iter()
                    .any(|h| near(h.point, [20.0, 65.0, -15.0])
                        && near(h.direction, [0.0, 0.0, 1.0])),
                "{hs:?}"
            );
            assert!(hs.iter().all(|h| (h.length - 15.0).abs() < 1e-9));
        }
        other => panic!("{other:?}"),
    }
    // a tbd part's interface has no geometry, from above as inside
    assert_eq!(f.interfaces[3].geometry, None);
    // from above it is one rigid unit: two instances, nothing of its own mates
    let asm = o.assembly().expect("the lathe's facts");
    assert_eq!(asm.instances, 2);
    let mates: Vec<&str> = asm.mates.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(mates, ["on-the-bed"]);
    assert_eq!(asm.mates[0].state, "pending");
    assert_eq!(asm.dof.mobility, 6);
    // the total is of made parts: the headstock's, not its spindle's envelope
    assert!((asm.volume - made).abs() < 1e-3, "{}", asm.volume);
    let link = o
        .instances()
        .iter()
        .find(|i| i.name == "headstock-1")
        .unwrap();
    assert!(
        (link.volume.unwrap() - (made + spindle)).abs() < 1e-3,
        "{link:?}"
    );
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
        "a.ElementList = [doc.getObject('housing_1'), doc.getObject('cap_1'), doc.getObject('cap_2'), doc.getObject('spindle_1')]"
    ));
    for l in ["housing_1", "cap_1", "cap_2", "spindle_1"] {
        assert!(!py.contains(&format!("'{l}'")), "{l} in:\n{py}");
    }
}

/// From above only what it exposes is there: an interface of one of its
/// instances that it does not expose is refused, naming what it offers, and
/// its instances' names are unknown here; all before anything is built.
#[test]
fn a_sub_assemblys_instances_are_not_addressable_from_above() {
    let lex = Lexicon::base().unwrap();
    let asking = format!("{LATHE}headstock-1 interface bore bed-1 interface top mate :as bored\n");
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
        m.contains("bore") && m.contains("spindle-bore") && m.contains("underside"),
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
            "housing-1 interface bore expose :kind journal :as wrong-kind\n",
            "C0076",
            "that is a bore, not a journal",
        ),
        (
            "housing-1 interface bore expose :kind bore :nominal Ø42 mm :as wrong-size\n",
            "C0076",
            "its nominal is Ø40 mm, not Ø42 mm",
        ),
        (
            "housing-1 interface bore expose :kind bore :fit H8 :as wrong-fit\n",
            "C0076",
            "its fit is H7, not H8",
        ),
        (
            "cap-1 interface bolt-holes expose :kind bolt-pattern :count 4 off :as laid-again\n",
            "C0010",
            "the layout is carried",
        ),
    ] {
        let rep = cad_vocab::api::check_assembly(
            &format!("{}\n{line}", mated()),
            &lex,
            &cad_vocab::api::Parts::new(),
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
fn offers(lex: &Lexicon) -> cad_vocab::api::Offers {
    let mut o = cad_vocab::api::Offers::new();
    for (f, src) in [
        ("spindle-housing-interfaces.cad", HOUSING),
        ("bearing-cap.cad", CAP),
    ] {
        o.insert(f.to_owned(), cad_vocab::api::check(src, lex).offers());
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
