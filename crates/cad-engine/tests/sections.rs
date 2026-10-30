//! Section views (T2.4 step 3): a view cut on a datum plane, seen square on
//! from a side of the view it is cut from, lowered to TechDraw's section view
//! with the plane the board resolved. A dimension in a section is drawn on
//! what the cut shows, matched to the section's own edges and vertices by
//! coincidence, and read back from the kernel.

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

use cad_engine::api::{
    build::build,
    outcome::{DimensionFacts, Failure, Outcome, Status},
};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

/// The housing: the block, its Ø40 bore, four Ø8 bolt holes on 80 × 50 in one pocket.
const HOUSING: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bored\nxy sketch bolts :at 60 mm\n  20 mm 15 mm at Ø8 mm circle\n  100 mm 15 mm at Ø8 mm circle\n  20 mm 65 mm at Ø8 mm circle\n  100 mm 65 mm at Ø8 mm circle\nend-sketch\nbolts through pocket :as holes\n";

/// The housing drawn from the top, a plane midway between its front and back
/// (through the bore's axis), and the section on it seen from below the top
/// view: looking at the cut from the front.
const SECTIONED: &str = "sheet :size A4 :as drawing\nholes drawing views :from top :scale 1:2 :at 70 mm 150 mm :as plan\nblock front-of block back-of mid-plane :as centre-plane\nplan top-of section-view :through centre-plane :from below :scale 1:2 :at 200 mm 150 mm :as section-a\n";

fn dimension<'a>(o: &'a Outcome, name: &str) -> &'a DimensionFacts {
    o.dimensions()
        .iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("{name}: {:?}", o.dimensions()))
}

/// A section through the bore's axis shows the bore as two lines; a diameter
/// across them is the bore's, Ø40: the board's number, and the kernel's.
#[test]
fn a_section_through_the_bore_shows_it_as_two_lines_and_its_diameter_reads_40() {
    let o = build(
        &format!(
            "{HOUSING}{SECTIONED}bored walls-of section-a dimension :kind diameter :as bore\n"
        ),
        &dir("section-bore"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let d = dimension(&o, "bore");
    assert_eq!(
        (
            d.view.as_str(),
            d.predicted,
            d.measured,
            d.view_refs.len(),
            d.refs.len()
        ),
        ("section-a", Some(40.0), Some(40.0), 2, 0),
        "{d:?}"
    );
    // drawn as a diameter: the distance across the two lines, marked so
    assert_eq!(d.text.as_deref(), Some("⌀40.00 mm"), "{d:?}");
    eprintln!("{d:?}");
}

fn first_check_problem(o: &Outcome) -> (&'static str, String) {
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    (problems[0].kind.code(), problems[0].kind.message())
}

/// A section is seen square on: seen from the left of the top view it would
/// look along x, and the plane through the bore's axis faces y. Refused once
/// the plane is placed, C0057; and the faces a mid-plane is between are
/// parallel, C0056.
#[test]
fn a_section_not_seen_square_on_or_a_mid_plane_of_crossing_faces_is_refused() {
    let o = build(
        &format!(
            "{HOUSING}{}",
            SECTIONED.replace(":from below", ":from left")
        ),
        &dir("section-not-square"),
    );
    assert_eq!(o.status(), Status::Failed);
    let (code, message) = first_check_problem(&o);
    assert_eq!(code, "C0057", "{message}");
    assert!(message.contains("not seen square on"), "{message}");
    let o = build(
        &format!(
            "{HOUSING}{}",
            SECTIONED.replace("block back-of mid-plane", "block left-of mid-plane")
        ),
        &dir("section-crossing-faces"),
    );
    assert_eq!(o.status(), Status::Failed);
    let (code, message) = first_check_problem(&o);
    assert_eq!(code, "C0056", "{message}");
    assert!(message.contains("not parallel"), "{message}");
}

/// `:through` names a datum plane; a section is on the board from the first
/// check, its plane placed once the kernel has shaped the faces it is made from.
#[test]
fn a_section_is_through_a_datum_plane_by_name() {
    let lexicon = Lexicon::base().expect("lexicon");
    let r = check(&format!("{HOUSING}{SECTIONED}"), &lexicon);
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.board().views().len(), 2);
    let r = check(
        &format!(
            "{HOUSING}{}",
            SECTIONED.replace(":through centre-plane", ":through block")
        ),
        &lexicon,
    );
    let first = r.problems().first().map(|p| p.kind.message());
    assert!(
        first
            .as_deref()
            .is_some_and(|m| m.contains("takes the name of a datum plane")),
        "{first:?}"
    );
}
