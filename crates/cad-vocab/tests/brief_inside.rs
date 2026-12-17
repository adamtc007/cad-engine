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

// ---------------------------------------------------------------------------
// S4 (B4, and ruling 4 on cad-core-096): several off inside. Each copy is
// checked to lie inside, the copies clear of each other; an inner part
// overlapping another inner part it is joined to directly (a ring frame
// round the spine) is reported once for each pair, by name, with no line for
// each state.
// ---------------------------------------------------------------------------

/// The hull in two states, with three ring frames inside the skin, joined
/// to the spine directly: the load path, placing nothing.
const FRAMED: &str = "define boat :kind product
define boat.sailing :kind state
define boat.aground :kind state
define boat.hull :kind assembly
define boat.hull.skin :kind part :envelope 11900 mm 2440 mm 1890 mm
define boat.hull.spine :kind part :envelope 11500 mm 300 mm 1080 mm
connect boat.hull.spine :to boat.hull.skin :as spine-in-hull :inside :on bottom :at 0 mm 0 mm
define boat.hull.frame :kind part :envelope 100 mm 2400 mm 1800 mm :off 3 :spaced 3000 mm :along length
connect boat.hull.frame :to boat.hull.skin :as frames-in-skin :inside :on bottom
connect boat.hull.frame :to boat.hull.spine :as ring-frames
";

#[test]
fn frames_several_off_inside_stand_evenly_within_and_clear_of_each_other() {
    let report = printed(&checked(FRAMED));
    assert!(
        report.contains(
            "  boat.hull.frame[1]  x 2900..3000  y 20..2420  z 0..1800
  boat.hull.frame[2]  x 5900..6000  y 20..2420  z 0..1800
  boat.hull.frame[3]  x 8900..9000  y 20..2420  z 0..1800
"
        ),
        "{report}"
    );
    assert_eq!(
        report
            .matches("  clear             boat.hull.frame: 2900 mm between copies\n")
            .count(),
        2,
        "{report}"
    );
    assert!(!report.contains("outside"), "{report}");
}

/// Spaced so the end copies stand past the skin: each copy is checked.
#[test]
fn each_copy_inside_is_checked_to_lie_within() {
    let report = printed(&checked(
        &FRAMED.replace(":spaced 3000 mm", ":spaced 5950 mm"),
    ));
    assert!(
        report.contains(
            "  outside           boat.hull.frame[1]: past boat.hull.skin by 50 mm along its left\n"
        ),
        "{report}"
    );
    assert!(
        report.contains(
            "  outside           boat.hull.frame[3]: past boat.hull.skin by 50 mm along its right\n"
        ),
        "{report}"
    );
    assert!(!report.contains("boat.hull.frame[2]: past"), "{report}");
}

/// The frames round the spine: one line for the pair, by name, after the
/// boxes; none in any state's boxes.
#[test]
fn inner_parts_joined_directly_and_overlapping_are_reported_once_for_the_pair() {
    let report = printed(&checked(FRAMED));
    assert!(
        !report.contains("  overlap           boat.hull.spine and boat.hull.frame["),
        "{report}"
    );
    assert_eq!(
        report
            .matches(
                "  overlap           boat.hull.spine and boat.hull.frame: both inside, joined directly by boat.ring-frames\n"
            )
            .count(),
        1,
        "{report}"
    );
    assert!(
        report.contains(
            "inside one another, overlapping where joined, once for each pair\n  overlap           boat.hull.spine and boat.hull.frame"
        ),
        "{report}"
    );
}

/// Not joined directly, two inner parts that overlap are reported in each
/// state, as any two boxes are.
#[test]
fn inner_parts_not_joined_overlap_in_each_state() {
    let report = printed(&checked(&FRAMED.replace(
        "connect boat.hull.frame :to boat.hull.spine :as ring-frames\n",
        "",
    )));
    assert_eq!(
        report
            .matches("  overlap           boat.hull.spine and boat.hull.frame[2]\n")
            .count(),
        2,
        "{report}"
    );
    assert!(!report.contains("once for each pair"), "{report}");
}

// ---------------------------------------------------------------------------
// S5: the sheets. A box inside another is drawn dashed, and marked so, in
// every view, so it is not mistaken for an overlap.
// ---------------------------------------------------------------------------

/// The line of the sheet drawing the box of `path` in its first view.
fn box_line<'a>(svg: &'a str, path: &str) -> &'a str {
    let open = format!("<rect data-box=\"{path}\"");
    let at = svg
        .find(&open)
        .unwrap_or_else(|| panic!("no box {path}:\n{svg}"));
    let rest = &svg[at..];
    &rest[..rest.find('\n').unwrap_or(rest.len())]
}

#[test]
fn a_box_inside_another_is_drawn_dashed_and_marked_inside() {
    let r = checked(HULL);
    let drawn = cad_vocab::api::brief::sheet::sheets(r.concept().unwrap());
    let svg = &drawn[0].1;
    let spine = box_line(svg, "boat.hull.spine");
    assert!(spine.contains(" data-inside=\"\""), "{spine}");
    assert!(spine.contains(" stroke-dasharray=\""), "{spine}");
    let skin = box_line(svg, "boat.hull.skin");
    assert!(!skin.contains("data-inside"), "{skin}");
    assert!(!skin.contains("dasharray"), "{skin}");
    // in each of the three views
    assert_eq!(svg.matches(" data-inside=\"\"").count(), 3, "{svg}");
}

// ---------------------------------------------------------------------------
// cad-core-109 S2: the inner part the datum (rulings on cad-core-108)
// ---------------------------------------------------------------------------

/// The spine, landed inside the skin off its centre (`:at 100 mm 50 mm`),
/// is the datum: the skin is placed from it by the same landing read the
/// other way, and both stand where they do with the skin as the start: skin
/// x 0..11900, y 0..2440, z 0..1890; spine x 300..11800, y 1120..1420,
/// z 0..1080.
#[test]
fn the_outer_is_placed_from_an_inner_datum_by_its_landing_read_the_other_way() {
    let off = HULL.replace(":at 0 mm 0 mm", ":at 100 mm 50 mm");
    let datum = off.replace("1080 mm\n", "1080 mm :datum\n");
    let want = [
        "  boat.hull.skin  x 0..11900  y 0..2440  z 0..1890",
        "  boat.hull.spine  x 300..11800  y 1120..1420  z 0..1080",
    ];
    for (brief, from) in [
        (
            &off,
            "boat.hull.skin, the first sized part written: no `:datum` is stated",
        ),
        (&datum, "boat.hull.spine, the datum (`:datum`)"),
    ] {
        let r = checked(brief);
        assert!(r.problems().is_empty(), "{:?}", problems(&r));
        let report = printed(&r);
        assert!(
            report.contains(&format!("laid out from  {from}\n")),
            "{report}"
        );
        let got: Vec<&str> = report
            .lines()
            .filter(|l| l.starts_with("  boat.hull.") && l.contains(" x "))
            .collect();
        assert_eq!(got, want, "{report}");
    }
}
