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

// ---------------------------------------------------------------------------
// S2: the boxes (B2): the inner box flush within, an `outside` line where
// it is not, and no overlap with the part it lies inside
// ---------------------------------------------------------------------------

/// The spine at its figures: flush on the skin's bottom from within, centred
/// across and along; it adds nothing to the envelope and overlaps nothing.
#[test]
fn the_spine_lies_inside_the_skin_at_its_figures() {
    let report = printed(&checked(HULL));
    assert!(
        report.contains(
            "boxes, sailing
  boat.hull.skin  x 0..11900  y 0..2440  z 0..1890
  boat.hull.spine  x 200..11700  y 1070..1370  z 0..1080
  places            boat.spine-in-hull: boat.hull.spine
  envelope          11900 mm 2440 mm 1890 mm
"
        ),
        "{report}"
    );
}

/// On a face other than the bottom, and off its centre: flush on the skin's
/// back from within, along it by `:at`.
#[test]
fn a_part_inside_lies_flush_on_the_face_named_from_within() {
    let r = checked(&HULL.replace(
        ":inside :on bottom :at 0 mm 0 mm",
        ":inside :on back :at 100 mm -200 mm",
    ));
    let report = printed(&r);
    assert!(
        report.contains("  boat.hull.spine  x 300..11800  y 2140..2440  z 205..1285\n"),
        "{report}"
    );
    assert!(!report.contains("overlap"), "{report}");
}

/// One past the skin: an `outside` line, by how much and along which of its
/// faces; a report, never a refusal; the envelope takes it in.
#[test]
fn a_part_past_the_box_it_lies_inside_is_reported_outside() {
    let r = checked(&HULL.replace(":at 0 mm 0 mm", ":at 240 mm 0 mm"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r);
    assert!(
        report.contains(
            "  outside           boat.hull.spine: past boat.hull.skin by 40 mm along its right\n"
        ),
        "{report}"
    );
    assert!(!report.contains("overlap"), "{report}");
    assert!(
        report.contains("  envelope          11940 mm 2440 mm 1890 mm\n"),
        "{report}"
    );
    // past two faces at once: both said, on one line
    let tall = HULL
        .replace("1080 mm\n", "1900 mm\n")
        .replace(":at 0 mm 0 mm", ":at -240 mm 0 mm");
    let report = printed(&checked(&tall));
    assert!(
        report.contains(
            "  outside           boat.hull.spine: past boat.hull.skin by 40 mm along its left and 10 mm along its top\n"
        ),
        "{report}"
    );
}

/// Two inner parts that overlap each other are reported; neither against
/// the skin they lie inside.
#[test]
fn two_parts_inside_one_are_checked_clear_of_each_other() {
    let two = format!(
        "{HULL}define boat.hull.tank :kind part :envelope 1000 mm 600 mm 400 mm
connect boat.hull.tank :to boat.hull.skin :as tank-in-hull :inside :on bottom :at 0 mm 0 mm
"
    );
    let report = printed(&checked(&two));
    assert!(
        report.contains("  overlap           boat.hull.spine and boat.hull.tank\n"),
        "{report}"
    );
    assert_eq!(report.matches("overlap").count(), 1, "{report}");
    // moved clear of the spine, along the bottom: nothing overlaps
    let clear = two.replace(
        ":as tank-in-hull :inside :on bottom :at 0 mm 0 mm",
        ":as tank-in-hull :inside :on bottom :at 0 mm 700 mm",
    );
    let report = printed(&checked(&clear));
    assert!(!report.contains("overlap"), "{report}");
}

/// A part inside a part inside a part: inside is not transitive. The sleeve
/// is exempt from the spine it lies inside, not from the skin.
#[test]
fn a_part_inside_a_part_inside_a_part_is_exempt_from_its_own_alone() {
    let three = format!(
        "{HULL}define boat.hull.sleeve :kind part :envelope 2000 mm 100 mm 100 mm
connect boat.hull.sleeve :to boat.hull.spine :as sleeve-in-spine :inside :on bottom :at 0 mm 0 mm
"
    );
    let report = printed(&checked(&three));
    assert!(
        report.contains("  boat.hull.sleeve  x 4950..6950  y 1170..1270  z 0..100\n"),
        "{report}"
    );
    assert!(
        report.contains("  overlap           boat.hull.skin and boat.hull.sleeve\n"),
        "{report}"
    );
    assert!(
        !report.contains("boat.hull.spine and boat.hull.sleeve"),
        "{report}"
    );
    assert!(!report.contains("outside"), "{report}");
}

/// Two parts landed face to face, outside, overlap as before: the
/// exemption is the inside landing's alone.
#[test]
fn a_part_landed_outside_is_not_exempt() {
    let report = printed(&checked(
        &HULL.replace(":inside :on bottom :at 0 mm 0 mm", ":on top :at 0 mm 0 mm"),
    ));
    assert!(
        report.contains("  boat.hull.spine  x 200..11700  y 1070..1370  z 1890..2970\n"),
        "{report}"
    );
    assert!(!report.contains("overlap"), "{report}");
    assert!(!report.contains("outside"), "{report}");
}
