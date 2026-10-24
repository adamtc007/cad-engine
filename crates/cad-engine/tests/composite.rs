//! Composite interfaces (T4.2 step 4; V&S Selection, the five-lobe shell):
//! one interface over several faces. A bore's nominal is the circle
//! inscribed in its faces, computed from their geometry and checked against
//! the nominal declared; a seat's is the plane its faces share; the mate
//! solver takes the composite as one site.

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

use cad_board::api::{
    assembly::{InterfaceGeometry, PartSource},
    board::PartId,
    core::Ops,
};
use cad_engine::api::{
    build::{Persistent, build, build_file_with},
    outcome::Status,
};
use std::path::Path;

const SHELL: &str = "\
\\ A five-lobe bearing shell: an Ø80 disc 40 long, its bore five arcs rung round.
xy sketch section :at 0 mm
  origin Ø80 mm circle :as rim
  0 mm -4 mm at Ø48 mm arc :as lobe
  lobe 5 off polar :about z
end-sketch
section 40 mm pad :as shell
shell.lobe faces-of expose :kind bore :nominal Ø40 mm :fit H7 :as bearing
";

/// The five lobes are one bore whose nominal is their inscribed circle,
/// Ø40 as declared; declared Ø42 it is a false claim, refused naming both.
#[test]
fn the_lobes_are_one_bore_of_their_inscribed_circle() {
    let o = build(SHELL, Path::new("target/composite-out/shell"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let bearing = o.interfaces().iter().find(|i| i.name == "bearing").unwrap();
    assert!(bearing.resolved, "{bearing:?}");
    assert_eq!(bearing.resolution.matches("Face").count(), 5, "{bearing:?}");
    let wrong = SHELL.replace("Ø40 mm :fit", "Ø42 mm :fit");
    let o = build(&wrong, Path::new("target/composite-out/shell-wrong"));
    assert_eq!(o.status(), Status::Failed);
    let refused = o
        .problems()
        .iter()
        .find(|p| p.kind.code() == "C0047")
        .map(|p| p.kind.message())
        .unwrap_or_default();
    assert!(
        refused.contains("Ø42") && refused.contains("Ø40"),
        "{refused}"
    );
}

const PIN: &str = "\
\\ A pin: an Ø40 journal 60 long, turned.
xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  60 mm journal :as journal
  Ø0 mm shoulder :as end-2
  origin line
end-sketch
profile revolve :about x :as pin
pin.journal face-of expose :kind journal :nominal Ø40 mm :fit g6 :as journal
";

const PAIR: &str = "\
\\ The pin's journal in the shell's lobed bore.
part \"shell.cad\" :as lobed-shell
part \"pin.cad\" :as turned-pin
lobed-shell instance :as shell-1
shell-1 ground
turned-pin instance :as pin-1
pin-1.journal shell-1.bearing mate :as running
";

/// The mate solver takes the lobed bore as one site: one cylinder, Ø40 on
/// the shell's axis, and the journal in it is a cylindrical joint (four
/// freedoms removed, the pin free to turn and slide).
#[test]
fn the_mate_solver_takes_the_lobed_bore_as_one_site() {
    let dir = Path::new("target/composite-out/pair");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("shell.cad"), SHELL).unwrap();
    std::fs::write(dir.join("pin.cad"), PIN).unwrap();
    std::fs::write(dir.join("pair.cad"), PAIR).unwrap();
    let o = build_file_with(&dir.join("pair.cad"), &Persistent::new(), &dir.join("out"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let b = o.board();
    let shell = b
        .iter::<PartId>()
        .into_iter()
        .filter_map(|p| b.get(p))
        .find(|p| p.name() == "lobed-shell")
        .unwrap();
    let PartSource::Made {
        facts: Some(facts), ..
    } = shell.source()
    else {
        panic!("{shell:?}");
    };
    let bearing = facts
        .interfaces
        .iter()
        .find(|i| i.name == "bearing")
        .unwrap();
    let Some(InterfaceGeometry::Cylinder(site)) = &bearing.geometry else {
        panic!("{bearing:?}");
    };
    assert!((site.diameter - 40.0).abs() < 1e-6, "{site:?}");
    assert!(
        site.point[0].abs() < 1e-6 && site.point[1].abs() < 1e-6,
        "{site:?}"
    );
    let a = o.assembly().unwrap();
    assert_eq!(a.mates.len(), 1);
    assert_eq!((a.dof.removed, a.dof.mobility), (4, 2), "{:?}", a.dof);
}

const STAND: &str = "\
\\ A stand: a block with a foot near each end, the feet's tops one seat.
xy sketch outline :at 0 mm
  origin 100 mm 40 mm rect
end-sketch
outline 20 mm pad :as block
xy sketch left :at 20 mm
  5 mm 5 mm at 15 mm 30 mm rect
end-sketch
left 10 mm pad :as left-foot
xy sketch right :at 20 mm
  80 mm 5 mm at 15 mm 30 mm rect
end-sketch
right 10 mm pad :as right-foot
left-foot top-of right-foot top-of union expose :kind face :as seat
";

const LID: &str = "\
\\ A lid, 100 by 40 by 5.
xy sketch outline :at 0 mm
  origin 100 mm 40 mm rect
end-sketch
outline 5 mm pad :as lid
lid bottom-of expose :kind face :as underside
";

const SEATED: &str = "\
\\ The lid on the stand's two feet.
part \"stand.cad\" :as stand
part \"lid.cad\" :as cover
stand instance :as stand-1
stand-1 ground
cover instance :as lid-1
lid-1.underside stand-1.seat mate :as seated
";

/// Two coplanar faces of two pads as one seat (T4.3 step 1, cad-core-002
/// deviation 16 carried): `a b union` makes the face set, the interface
/// takes the plane they share, and the lid seated on it is one planar
/// mate (three freedoms removed: it may slide and turn on the seat).
#[test]
fn two_feet_are_one_seat_end_to_end() {
    let dir = Path::new("target/composite-out/seated");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("stand.cad"), STAND).unwrap();
    std::fs::write(dir.join("lid.cad"), LID).unwrap();
    std::fs::write(dir.join("seated.cad"), SEATED).unwrap();
    let o = build_file_with(
        &dir.join("seated.cad"),
        &Persistent::new(),
        &dir.join("out"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let b = o.board();
    let stand = b
        .iter::<PartId>()
        .into_iter()
        .filter_map(|p| b.get(p))
        .find(|p| p.name() == "stand")
        .unwrap();
    let PartSource::Made {
        facts: Some(facts), ..
    } = stand.source()
    else {
        panic!("{stand:?}");
    };
    let seat = facts.interfaces.iter().find(|i| i.name == "seat").unwrap();
    let Some(InterfaceGeometry::Plane(site)) = &seat.geometry else {
        panic!("{seat:?}");
    };
    assert!(
        (site.origin[2] - 30.0).abs() < 1e-6 && (site.normal[2] - 1.0).abs() < 1e-9,
        "{site:?}"
    );
    let a = o.assembly().unwrap();
    assert_eq!(
        a.mates.iter().map(|m| m.state).collect::<Vec<_>>(),
        ["solved"]
    );
    assert_eq!((a.dof.removed, a.dof.mobility), (3, 3), "{:?}", a.dof);
    // the stand's own build: the seat is the two feet's tops
    let o = build(STAND, Path::new("target/composite-out/stand"));
    let seat = o.interfaces().iter().find(|i| i.name == "seat").unwrap();
    assert!(seat.resolved, "{seat:?}");
    assert_eq!(seat.resolution.matches("Face").count(), 2, "{seat:?}");
}
