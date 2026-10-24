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

use cad_engine::api::build::{build, check_design};
use cad_vocab::api::{check::check, lexicon::Lexicon};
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
/// same either way, its mates and their DoF alike (on examples/headstock.cad,
/// written dotted, since T4.6 step 0).
#[test]
fn an_instances_interface_is_named_through_the_instance() {
    let dotted = std::fs::read_to_string("../../examples/headstock.cad").unwrap();
    let worded = dotted
        .replace(
            "cap-1.seat housing-1.drive-end",
            "cap-1 interface seat housing-1 interface drive-end",
        )
        .replace(
            "cap-2.seat housing-1.nose-end",
            "cap-2 interface seat housing-1 interface nose-end",
        )
        .replace(
            "spindle-1.bearing-1 shell-1.bearing",
            "spindle-1 interface bearing-1 shell-1 interface bearing",
        )
        .replace(
            "housing-1.bottom expose",
            "housing-1 interface bottom expose",
        );
    assert_ne!(worded, dotted);
    let lexicon = Lexicon::base().unwrap();
    let in_dir = |src: &str| {
        cad_engine::api::build::check_design(src, &lexicon, Path::new("../../examples"))
    };
    let (a, b) = (in_dir(&worded), in_dir(&dotted));
    let problems = |r: &cad_vocab::api::check::Report| {
        r.problems()
            .iter()
            .map(|p| p.kind.code())
            .collect::<Vec<_>>()
    };
    assert!(problems(&a).is_empty(), "{:?}", a.problems());
    assert_eq!(problems(&a), problems(&b));
    use cad_board::api::{assembly::MateId, core::Ops};
    let mates = |r: &cad_vocab::api::check::Report| {
        let board = r.board();
        board
            .iter::<MateId>()
            .into_iter()
            .filter_map(|m| board.get(m).map(|m| format!("{m:?}")))
            .collect::<Vec<_>>()
    };
    assert_eq!(mates(&a), mates(&b));
    assert_eq!(mates(&a).len(), 11);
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

/// Red, REG-E1 (cad-core-004; accepted 2026-10-24): a part named N whose own
/// file labels a node N is refused at check (C0084), at the `part` word, with
/// where the part's file labels the other and what it is: the instance's
/// scope is transparent (cad-core-001 ruling 3), so `shell-1.shell` would
/// answer to the part and to its pad. Named apart, the pair checks.
#[test]
fn a_part_named_as_a_node_of_its_own_file_is_refused() {
    let dir = Path::new("target/naming-out/part-names");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        dir.join("shell.cad"),
        "xy sketch section :at 0 mm\n  origin Ø80 mm circle :as rim\n  origin Ø40 mm circle\nend-sketch\nsection 40 mm pad :as shell\nshell top-of expose :kind face :as end-face\n",
    )
    .unwrap();
    let pair = |name: &str| {
        format!("part \"shell.cad\" :as {name}\n{name} instance :as shell-1\nshell-1 ground\n")
    };
    let lexicon = Lexicon::base().unwrap();
    let r = check_design(&pair("shell"), &lexicon, dir);
    let taken: Vec<_> = r
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0084")
        .collect();
    assert_eq!(taken.len(), 1, "{:?}", r.problems());
    assert_eq!(taken[0].loc.line, 1);
    let message = taken[0].kind.message();
    assert!(
        message.contains("a pad") && message.contains("line 5, column 23"),
        "{message}"
    );
    // an interface's name is in the instance's scope too
    let r = check_design(&pair("end-face"), &lexicon, dir);
    assert!(
        r.problems()
            .iter()
            .any(|p| p.kind.code() == "C0084" && p.kind.message().contains("an interface")),
        "{:?}",
        r.problems()
    );
    // a sketch's element is in the sketch's scope, not the file's
    let r = check_design(&pair("rim"), &lexicon, dir);
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = check_design(&pair("lobed-shell"), &lexicon, dir);
    assert!(r.is_clean(), "{:?}", r.problems());
}

/// The committed pair is named apart: it checks clean, and its outline prints.
#[test]
fn the_spindle_in_its_shell_is_named_apart() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let src = std::fs::read_to_string(examples.join("spindle-in-shell.cad")).unwrap();
    let r = check_design(&src, &Lexicon::base().unwrap(), &examples);
    assert!(
        !r.problems().iter().any(|p| p.is_error()),
        "{:?}",
        r.problems()
    );
}
