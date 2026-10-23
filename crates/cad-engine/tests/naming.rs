//! The naming rules as checker rules (T4.2 step 3; V&S Selection, naming
//! rules): the dot is reserved for qualification and a set's index; a
//! second spelling of a name in use is warned; a reference crosses a scope
//! only by qualification, and qualification resolves; names are
//! write-once, and a name whose node an edit removes is Lost and stays
//! Lost, never bound again to something else.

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

use cad_engine::api::build;
use cad_vocab::api::{Lexicon, check};
use std::path::Path;

fn codes(src: &str) -> Vec<&'static str> {
    check(src, &Lexicon::base().unwrap())
        .problems()
        .iter()
        .map(|p| p.kind.code())
        .collect()
}

const PLATE: &str = "xy sketch outline :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\n";

/// Red: a name with a dot in it is refused (C0080): a dot qualifies
/// (`profile.journal-2`) and indexes a set (`lobe.3`), and a user's name
/// must never collide with a derived one.
#[test]
fn a_name_may_not_contain_a_dot() {
    assert_eq!(
        codes(&format!("{PLATE}outline 10 mm pad :as plate.top\n")),
        ["C0080"]
    );
    assert_eq!(
        codes("xy sketch out.line :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\n"),
        ["C0080"]
    );
    let element = "xy sketch p :at 0 mm\n  origin Ø40 mm shoulder :as end.1\n  60 mm journal\n  Ø0 mm shoulder\n  origin line\nend-sketch\n";
    assert_eq!(codes(element), ["C0080"]);
}

/// A second spelling of a name in use is warned (W0002), and the source
/// still checks; a name differing only by case is C0039, as before; names
/// a digit apart are two names.
#[test]
fn a_second_spelling_of_a_name_is_warned() {
    let shaft = "xy sketch p :at 0 mm\n  origin Ø40 mm shoulder\n  60 mm journal :as journal-1\n  Ø50 mm shoulder\n  60 mm journal :as journal_1\n  Ø0 mm shoulder\n  origin line\nend-sketch\n";
    assert_eq!(codes(shaft), ["W0002"]);
    let apart = shaft.replace("journal_1", "journal-2");
    assert!(codes(&apart).is_empty(), "{:?}", codes(&apart));
    let by_case = format!("{PLATE}outline 10 mm pad :as base\n")
        + &PLATE.replace("sketch outline", "sketch Outline");
    assert_eq!(codes(&by_case), ["C0039"]);
}

/// `cap-1.seat` is `cap-1 interface seat`: the part is transparent in its
/// instance's scope (cad-core-001 ruling 3), and the headstock checks the
/// same either way, its mates and their DoF alike.
#[test]
fn an_instances_interface_is_named_through_the_instance() {
    let worded = std::fs::read_to_string("../../examples/headstock.cad").unwrap();
    let dotted = worded
        .replace("cap-1 interface seat", "cap-1.seat")
        .replace("housing-1 interface top", "housing-1.top")
        .replace("cap-2 interface seat", "cap-2.seat")
        .replace("housing-1 interface bottom", "housing-1.bottom");
    assert_ne!(worded, dotted);
    let lexicon = Lexicon::base().unwrap();
    let in_dir =
        |src: &str| cad_engine::api::check_design(src, &lexicon, Path::new("../../examples"));
    let (a, b) = (in_dir(&worded), in_dir(&dotted));
    let problems = |r: &cad_vocab::api::Report| {
        r.problems()
            .iter()
            .map(|p| p.kind.code())
            .collect::<Vec<_>>()
    };
    assert_eq!(problems(&a), problems(&b));
    use cad_board::api::{MateId, Ops};
    let mates = |r: &cad_vocab::api::Report| {
        let board = r.board();
        board
            .iter::<MateId>()
            .into_iter()
            .filter_map(|m| board.get(m).map(|m| format!("{m:?}")))
            .collect::<Vec<_>>()
    };
    assert_eq!(mates(&a), mates(&b));
    assert_eq!(mates(&a).len(), 5);
}

/// A name is write-once: the journal exposed as `j2` is the face swept from
/// `journal-2`; a later groove that turns the whole journal away leaves no
/// face of it, and `j2` is Lost (the outline says so), never bound to the
/// groove's new floor on the same axis.
#[test]
fn a_name_whose_face_an_edit_removes_stays_lost() {
    let src = "\
\\ A shaft whose second journal a groove turns away entirely.
xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  60 mm journal :as journal-1
  Ø50 mm shoulder :as shoulder-1
  80 mm journal :as body
  Ø40 mm shoulder :as shoulder-2
  60 mm journal :as journal-2
  Ø0 mm shoulder :as end-2
  origin line :as core
end-sketch
profile revolve :about x :as spindle
spindle.journal-2 face-of expose :kind journal :nominal Ø40 mm :as j2
xy sketch away :at 0 mm
  140 mm 15 mm at 210 mm 15 mm at line
  210 mm 15 mm at 210 mm 25 mm at line
  210 mm 25 mm at 140 mm 25 mm at line
  140 mm 25 mm at 140 mm 15 mm at line
end-sketch
away groove :about x :as turned-down
";
    let o = build(src, Path::new("target/naming-out/lost"));
    let t = o.outline("lost").unwrap();
    let text = t.text("").unwrap_or_default();
    let j2 = t.at("j2").unwrap_or_else(|| panic!("{text}"));
    assert_eq!(j2.standing().map(|s| s.name()), Some("Lost"), "{text}");
    assert!(
        o.problems().iter().any(|p| p.kind.code() == "C0050"),
        "{:?}",
        o.problems()
    );
}
