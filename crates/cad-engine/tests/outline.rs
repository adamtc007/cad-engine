//! The outline (V&S: The outline; Naming rules; ruled 2026-10-23): the
//! design's taxonomy read out as one tree, text and JSON, every node with
//! its scope path, kind, state and the facts the kernel returned, down to
//! the sketch elements; an assembly's parts each with their own file's tree;
//! the reverse lookup of a kernel element; and the printer's refusal of a
//! tree it cannot print unambiguously.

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

use cad_board::api::core::{Phase, Standing};
use cad_engine::api::{
    build::{build, build_file},
    outcome::{Outcome, Status},
};
use std::path::Path;

fn example(name: &str) -> Outcome {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../examples/{name}.cad"));
    build_file(&p, &Path::new("target/outline-out").join(name))
}

/// The plate: its features in history order, each holding the sketch it is
/// swept from, each sketch its elements; the kernel's facts on each.
#[test]
fn the_plate_reads_as_its_feature_tree_with_the_kernels_facts() {
    let o = example("plate");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let t = o.outline("plate").unwrap();
    assert_eq!(
        t.text("").unwrap(),
        "plate  design  settled\n\
         \x20 pad  pad  settled  state=built  solids=1  euler=V8 E12 F6 L6 S1 G0\n\
         \x20   outline  sketch  settled  dof=0\n\
         \x20     outline.1  line  settled  profile=1\n\
         \x20     outline.2  line  settled  profile=1\n\
         \x20     outline.3  line  settled  profile=1\n\
         \x20     outline.4  line  settled  profile=1\n\
         \x20 hole  pocket  settled  state=built  solids=1  euler=V10 E15 F7 L9 S1 G1\n\
         \x20   bore  sketch  settled  dof=0\n\
         \x20     bore.1  circle  settled  profile=1\n"
    );
    // the same tree as JSON, from any path down
    assert_eq!(
        t.json("bore").unwrap(),
        "{\"path\":\"bore\",\"name\":\"bore\",\"kind\":\"sketch\",\"phase\":\"settled\",\
         \"standing\":null,\"facts\":{\"dof\":\"0\"},\"children\":[{\"path\":\"bore.1\",\
         \"name\":\"1\",\"kind\":\"circle\",\"phase\":\"settled\",\"standing\":null,\
         \"facts\":{\"profile\":\"1\"},\"children\":[]}]}"
    );
    assert_eq!(t.at("nowhere"), None);
}

/// Before the kernel has spoken the tree is the same, predicted.
#[test]
fn a_design_not_yet_built_is_predicted() {
    let src = include_str!("../../../examples/plate.cad");
    let checked = cad_engine::api::build::check_design(
        src,
        &cad_vocab::api::lexicon::Lexicon::base().unwrap(),
        Path::new("."),
    );
    use cad_board::api::core::Outlines;
    let t = checked.board().outline("plate").unwrap();
    assert_eq!(t.root().phase(), Phase::Predicted);
    assert_eq!(t.at("hole").unwrap().phase(), Phase::Predicted);
    assert_eq!(t.at("outline.4").map(|e| e.kind()), Some("line"));
}

/// An assembly (examples/headstock.cad, since T4.6 step 0): each instance
/// holding its part, each part made in a file of its own holding that file's
/// tree, down to its sketch elements, every path qualified by the scopes it
/// is inside, the part transparent in its instance's (`cap-1.seat`;
/// cad-core-001 ruling 3); a part held twice is printed once and pointed at;
/// and in the lathe, a tbd part's interface is Pending.
#[test]
fn an_assembly_reads_down_through_each_parts_own_file() {
    let o = example("headstock");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let t = o.outline("headstock").unwrap();
    let cap = t.at("cap-1.drive-cap").unwrap();
    assert_eq!((cap.kind(), cap.phase()), ("part", Phase::Settled));
    assert!(
        cap.facts()
            .contains(&("file".to_owned(), "drive-cap.cad".to_owned()))
    );
    assert_eq!(t.at("cap-1.disc.rim").unwrap().kind(), "circle");
    assert_eq!(t.at("cap-1.drive-cap.disc.rim"), None);
    let seat = t.at("cap-1.seat").unwrap();
    assert_eq!(seat.standing(), Some(Standing::Resolved));
    let again = &t
        .root()
        .children()
        .iter()
        .find(|e| e.path() == "shell-2")
        .unwrap()
        .children()[0];
    assert_eq!(
        (again.path(), again.same()),
        ("shell-2.lobed-shell", Some("shell-1.lobed-shell"))
    );
    // a group's views are named in the group
    assert_eq!(t.at("headstock-views.front").unwrap().kind(), "view");
    let o = example("lathe");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let t = o.outline("lathe").unwrap();
    // the drive designed (T6.4): its own file read down to its parts
    assert_eq!(t.at("drive-1.drive").unwrap().kind(), "part");
    assert_eq!(t.at("drive-pulley-1.drive-pulley").unwrap().kind(), "part");
}

/// The reverse lookup: a kernel element a named interface holds is at the
/// interface's path; one no name holds, at the feature whose shape it is in.
#[test]
fn the_reverse_lookup_gives_a_kernel_elements_path() {
    let o = example("spindle-housing-interfaces");
    let t = o.outline("housing").unwrap();
    let at = |f: &str, e: &str| {
        o.locate(f, e)
            .and_then(|id| t.path_of(&id).map(str::to_owned))
    };
    assert_eq!(at("lead-in", "Face15").as_deref(), Some("bore"));
    assert_eq!(at("lead-in", "Face12").as_deref(), Some("feet"));
    assert_eq!(at("lead-in", "Face2").as_deref(), Some("lead-in"));
    assert_eq!(o.locate("no-such-feature", "Face1"), None);
}

/// Red: a second `:as` of a name is refused by the checker before any
/// tree is printed (Naming rules: one name is one node within a scope); the
/// printer's own refusal is the line behind it (cad-board's outline tests).
#[test]
fn a_second_name_in_one_scope_never_reaches_the_printer() {
    let src = format!(
        "{}hole walls-of expose :kind bore :nominal Ø10 mm :as hole\n",
        include_str!("../../../examples/plate.cad")
    );
    let o = build(&src, Path::new("target/outline-out/collision"));
    assert_eq!(o.status(), Status::Failed);
    assert!(
        o.problems()
            .iter()
            .any(|p| matches!(p.kind, cad_vocab::api::check::ProblemKind::NameTaken(_))),
        "{:?}",
        o.problems()
    );
    assert!(o.outline("plate").is_ok());
}
