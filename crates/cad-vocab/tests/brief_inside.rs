//! A part placed inside another: `:inside` (cad-core-097; the design of
//! receipt cad-core-096, Part B, and the rulings on cad-core-096; the owner's
//! yes, 16:56). A flag on a connection's landing: the part it comes from
//! lies inside the box of the part it goes to, its like face flush on the
//! face `:on` names, from within.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

fn checked(brief: &str) -> Report {
    check(brief, &Lexicon::base().expect("lexicon"))
}

fn problems(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

fn printed(r: &Report) -> String {
    cad_vocab::api::brief::print::printed(r, None).unwrap()
}

/// A hull: the skin, and the spine landed inside it on its bottom, at its
/// centre (the 39 footer's figures, B2).
const HULL: &str = "define boat :kind product
define boat.sailing :kind state
define boat.hull :kind assembly
define boat.hull.skin :kind part :envelope 11900 mm 2440 mm 1890 mm
define boat.hull.spine :kind part :envelope 11500 mm 300 mm 1080 mm
connect boat.hull.spine :to boat.hull.skin :as spine-in-hull :inside :on bottom :at 0 mm 0 mm
";

// ---------------------------------------------------------------------------
// S1: the slot, read and checked
// ---------------------------------------------------------------------------

/// The landing reads "inside it, on its bottom".
#[test]
fn a_part_landed_inside_another_reads_inside_it_on_its_face() {
    let r = checked(HULL);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r);
    assert!(
        report.contains(
            "boat.spine-in-hull, boat.hull.spine to boat.hull.skin: rigid in every state, inside it, on its bottom at 0 mm 0 mm\n"
        ),
        "{report}"
    );
}

/// `:inside` on a position line of its own, in every state or when a
/// state: as on the line that makes it.
#[test]
fn inside_is_said_on_a_position_line_too() {
    let every = HULL.replace(
        ":as spine-in-hull :inside :on bottom :at 0 mm 0 mm",
        ":as spine-in-hull\nconnect boat.spine-in-hull :inside :on bottom :at 0 mm ?",
    );
    let r = checked(&every);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r);
    assert!(
        report.contains("position in every state, inside it, on its bottom at 0 mm ?\n"),
        "{report}"
    );
    let when = HULL.replace(
        ":as spine-in-hull :inside :on bottom :at 0 mm 0 mm",
        ":as spine-in-hull\nconnect boat.spine-in-hull :inside :on bottom :when sailing",
    );
    let r = checked(&when);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert!(
        printed(&r).contains("position when sailing, inside it, on its bottom at 0 mm 0 mm\n"),
        "{}",
        printed(&r)
    );
}

/// A slide inside is allowed: `:allows` goes with it.
#[test]
fn a_slide_inside_is_allowed() {
    let r = checked(&HULL.replace(
        ":inside :on bottom",
        ":allows slide :about x :inside :on bottom",
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert!(
        printed(&r).contains("slide about x in every state, inside it, on its bottom"),
        "{}",
        printed(&r)
    );
}

/// Each refusal, at its own line.
#[test]
fn inside_is_refused_with_from_turned_released_or_no_face() {
    let base = "define boat :kind product
define boat.sailing :kind state
define boat.hull :kind assembly
define boat.hull.skin :kind part :envelope 11900 mm 2440 mm 1890 mm
define boat.hull.spine :kind part :envelope 11500 mm 300 mm 1080 mm
";
    for (line, says) in [
        (
            "connect boat.hull.spine :to boat.hull.skin :as s :inside :on bottom :from top",
            "`:inside` lands the part within, its own face flush on the face `:on` names: no `:from`",
        ),
        (
            "connect boat.hull.spine :to boat.hull.skin :as s :inside :on bottom :turned 90 deg :about z",
            "a part inside another stands as that part does: no `:turned` with `:inside`",
        ),
        (
            "connect boat.hull.spine :to boat.hull.skin :as s :inside",
            "`:inside` says the face it lies flush on within, `:on <face>`",
        ),
        (
            "connect boat.hull.spine :to boat.hull.skin :as s :inside :at 0 mm 0 mm",
            "`:inside` says the face it lies flush on within, `:on <face>`",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let found = problems(&r);
        assert!(found.iter().any(|p| p.contains(says)), "{line}: {found:?}");
    }
    let released = format!(
        "{base}connect boat.hull.spine :to boat.hull.skin :as s :inside :on bottom\nconnect boat.s :released :inside :on bottom :when sailing\n"
    );
    let found = problems(&checked(&released));
    assert!(
        found.iter().any(|p| p.contains(
            "a released connection holds nothing in that state: no landing, movement or turn"
        )),
        "{found:?}"
    );
}

/// A connection to an assembly or a capability is carried: `:inside` is
/// refused on it, and on a carrier's line.
#[test]
fn inside_is_refused_to_an_assembly_a_capability_and_on_a_carriers_line() {
    let base = "define boat :kind product
define boat.hull :kind module :provides \"floats the crew\"
define boat.hull.skin :kind part :envelope 11900 mm 2440 mm 1890 mm
define boat.rig :kind assembly
define boat.rig.mast :kind part :envelope 200 mm 200 mm 9000 mm
define boat.beam :kind assembly
define boat.beam.fixed :kind alternative
define boat.beam.fixed.bar :kind part :envelope 3000 mm 200 mm 200 mm
";
    for (line, says) in [
        (
            "connect boat.rig.mast :to boat.beam :as m :inside :on bottom",
            "`:inside` lands a part inside a part's box, and `boat.beam` is an assembly: a connection to it is carried by a part inside it (`:carried-by`)",
        ),
        (
            "connect boat.rig :to boat.hull.skin :as m :inside :on bottom",
            "`:inside` lands a part inside a part's box, and `boat.rig` is an assembly: a connection to it is carried by a part inside it (`:carried-by`)",
        ),
        (
            "connect boat.rig.mast :to boat.hull :as m :inside :on bottom",
            "`:inside` lands a part inside a part's box, and `boat.hull` is a module: a connection to it is carried by a part inside it (`:carried-by`)",
        ),
        (
            "connect boat.rig.mast :to boat.beam :as m\nconnect boat.m :inside :on bottom",
            "`:inside` lands a part inside a part's box, and `boat.beam` is an assembly: a connection to it is carried by a part inside it (`:carried-by`)",
        ),
        (
            "connect boat.rig.mast :to boat.beam :as m\nconnect boat.m :carried-by boat.beam.fixed.bar :inside :on top",
            "a carrier's line says where the connection lands on the face of its part, outside it: no `:inside`",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let found = problems(&r);
        assert!(found.iter().any(|p| p.contains(says)), "{line}: {found:?}");
    }
}

/// A click has no landing: `:inside` is refused on it.
#[test]
fn inside_is_refused_on_a_click() {
    let brief = "define boat :kind product
define boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define boat.float :kind part :envelope 3000 mm 400 mm 400 mm
define boat.hull.seat :kind interface :offers face :on back
define boat.float.foot :kind interface :offers face :on front
connect boat.float.foot :to boat.hull.seat :as seat :inside
";
    let found = problems(&checked(brief));
    assert!(
        found.iter().any(|p| p.contains(
            "a click has no landing: each side says its own face, and nothing lands inside"
        )),
        "{found:?}"
    );
}
