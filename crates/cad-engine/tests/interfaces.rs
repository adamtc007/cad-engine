//! Interfaces (layer 7): `expose` offers faces or edges as a mating site of a
//! kind, with a nominal size and an ISO 286 class; the interface resolves to
//! topology inside the part through its reference, and the topology is checked
//! against the kind and the size.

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
    outcome::{Failure, Outcome, Status},
};
use cad_vocab::api::{
    check::{ProblemKind, check},
    lexicon::Lexicon,
};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

/// The housing: the block, its Ø40 bore, four Ø8 bolt holes on 80 × 50 in one pocket.
const HOUSING: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bored\nxy sketch bolts :at 60 mm\n  20 mm 15 mm at Ø8 mm circle\n  100 mm 15 mm at Ø8 mm circle\n  20 mm 65 mm at Ø8 mm circle\n  100 mm 65 mm at Ø8 mm circle\nend-sketch\nbolts through pocket :as holes\n";

const BORE: &str = "bored walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore\n";
const TOP: &str = "block top-of expose :kind face :as top\n";
const FEET: &str = "holes walls-of expose :kind bolt-pattern :nominal Ø8 mm :count 4 off :across 80 mm :by 50 mm :as feet\n";

fn interface<'a>(o: &'a Outcome, name: &str) -> &'a cad_engine::api::outcome::InterfaceFacts {
    o.interfaces()
        .iter()
        .find(|i| i.name == name)
        .unwrap_or_else(|| panic!("{name}: {:?}", o.interfaces()))
}

#[test]
fn the_housing_exposes_its_bore_top_and_feet_all_resolved() {
    let o = build(&format!("{HOUSING}{BORE}{TOP}{FEET}"), &dir("interfaces"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(o.interfaces().len(), 3);
    let bore = interface(&o, "bore");
    assert_eq!(
        (bore.kind, bore.nominal, bore.fit),
        ("bore", Some(40.0), Some("H7"))
    );
    assert!(bore.resolved, "{bore:?}");
    assert_eq!(bore.reference, "bored walls-of");
    assert!(bore.resolution.starts_with("resolved to Face"), "{bore:?}");
    let top = interface(&o, "top");
    assert_eq!((top.kind, top.nominal, top.fit), ("face", None, None));
    assert!(top.resolved, "{top:?}");
    let feet = interface(&o, "feet");
    assert_eq!((feet.kind, feet.nominal), ("bolt-pattern", Some(8.0)));
    assert!(feet.resolved, "{feet:?}");
    // four walls
    assert_eq!(
        feet.resolution
            .trim_start_matches("resolved to ")
            .split(' ')
            .count(),
        4,
        "{feet:?}"
    );
}

fn mismatch(o: &Outcome) -> (String, String, String) {
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    let ProblemKind::InterfaceMismatch {
        interface,
        expected,
        found,
        ..
    } = &problems[0].kind
    else {
        panic!("{:?}", problems[0]);
    };
    (interface.clone(), expected.clone(), found.clone())
}

#[test]
fn a_bore_declared_the_wrong_size_fails_naming_the_interface() {
    let o = build(
        &format!("{HOUSING}{}", BORE.replace("Ø40", "Ø38")),
        &dir("interfaces-wrong"),
    );
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(
        mismatch(&o),
        ("bore".to_owned(), "Ø38".to_owned(), "Ø40".to_owned())
    );
    // and it is listed as not resolved to what it declares
    let bore = interface(&o, "bore");
    assert!(!bore.resolved);
    assert!(bore.resolution.contains("declares Ø38"), "{bore:?}");
}

#[test]
fn a_kind_the_topology_is_not_fails_naming_the_interface() {
    let o = build(
        &format!("{HOUSING}block top-of expose :kind bore :nominal Ø40 mm :as bore\n"),
        &dir("interfaces-kind"),
    );
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(mismatch(&o).0, "bore");
    // feet on the wrong centres too
    let o = build(
        &format!("{HOUSING}{}", FEET.replace("80 mm", "90 mm")),
        &dir("interfaces-centres"),
    );
    assert_eq!(mismatch(&o).0, "feet");
}

#[test]
fn a_fit_is_from_the_table_and_for_the_kind() {
    let lexicon = Lexicon::base().expect("lexicon");
    let shaft_class = check(&format!("{HOUSING}{}", BORE.replace("H7", "g6")), &lexicon);
    assert!(
        shaft_class.problems().iter().any(|p| matches!(&p.kind, ProblemKind::FitNotForKind { interface, fit: "g6", .. } if interface == "bore")),
        "{:?}",
        shaft_class.problems()
    );
    let unknown = check(&format!("{HOUSING}{}", BORE.replace("H7", "H5")), &lexicon);
    assert!(
        unknown.problems().iter().any(|p| p.kind.code() == "C0013"
            || matches!(&p.kind, ProblemKind::NamedValue { key, .. } if key == "fit")),
        "{:?}",
        unknown.problems()
    );
    // a bore needs its diameter
    let bare = check(
        &format!("{HOUSING}bored walls-of expose :kind bore :as bore\n"),
        &lexicon,
    );
    assert!(
        bare.problems()
            .iter()
            .any(|p| matches!(&p.kind, ProblemKind::NamedValue { key, .. } if key == "nominal")),
        "{:?}",
        bare.problems()
    );
}

/// The block and its bore, with six Ø6 holes polar about the bore's axis: a
/// pitch circle of Ø60, the first hole at 0° (on +x of the axis).
const SIX_POLAR: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bored\nxy sketch bolt :at 60 mm\n  90 mm 40 mm at Ø6 mm circle\n  75 mm 65.98076211 mm at Ø6 mm circle\n  45 mm 65.98076211 mm at Ø6 mm circle\n  30 mm 40 mm at Ø6 mm circle\n  45 mm 14.01923789 mm at Ø6 mm circle\n  75 mm 14.01923789 mm at Ø6 mm circle\nend-sketch\nbolt through pocket :as bolts\n";

const FLANGE: &str = "bolts walls-of expose :kind bolt-circle :nominal Ø6 mm :count 6 off :pcd Ø60 mm :at 0 deg :as flange\n";

#[test]
fn six_polar_bolts_are_a_bolt_circle_on_their_pitch_circle() {
    let o = build(&format!("{SIX_POLAR}{FLANGE}"), &dir("interfaces-flange"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let flange = interface(&o, "flange");
    assert_eq!((flange.kind, flange.nominal), ("bolt-circle", Some(6.0)));
    assert!(flange.resolved, "{flange:?}");
    assert_eq!(
        flange
            .resolution
            .trim_start_matches("resolved to ")
            .split(' ')
            .count(),
        6,
        "{flange:?}"
    );
    // no first angle: any equal spacing on the circle
    let o = build(
        &format!("{SIX_POLAR}{}", FLANGE.replace(" :at 0 deg", "")),
        &dir("interfaces-flange-any"),
    );
    assert!(interface(&o, "flange").resolved, "{:?}", o.failures());
}

#[test]
fn a_bolt_circle_on_the_wrong_pitch_circle_or_angle_fails_naming_it() {
    let o = build(
        &format!("{SIX_POLAR}{}", FLANGE.replace("Ø60", "Ø64")),
        &dir("interfaces-flange-pcd"),
    );
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(
        mismatch(&o),
        (
            "flange".to_owned(),
            "on a Ø64 pitch circle".to_owned(),
            "on a Ø60 pitch circle, its radius -2 mm from the declared Ø64's".to_owned()
        )
    );
    // 30° is between two holes 60° apart
    let o = build(
        &format!("{SIX_POLAR}{}", FLANGE.replace("0 deg", "30 deg")),
        &dir("interfaces-flange-at"),
    );
    let (name, expected, _) = mismatch(&o);
    assert_eq!(
        (name.as_str(), expected.as_str()),
        ("flange", "equally spaced, the first at 30°")
    );
    // a pitch circle is a bolt circle's; across and by are a bolt pattern's
    let lexicon = Lexicon::base().expect("lexicon");
    let r = check(
        &format!(
            "{SIX_POLAR}bolts walls-of expose :kind bolt-circle :nominal Ø6 mm :count 6 off :across 60 mm :by 60 mm :as flange\n"
        ),
        &lexicon,
    );
    let keys: Vec<&str> = r
        .problems()
        .iter()
        .filter_map(|p| {
            if let ProblemKind::NamedValue { key, .. } = &p.kind {
                Some(key.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(keys, ["pcd", "across", "by"], "{:?}", r.problems());
}

/// An interface is a claim about the finished piece: it is resolved at the
/// tip, wherever `expose` was written. A later cut that takes its face away
/// leaves it Lost there, listed with why, and a false claim fails the build:
/// C0050 at the `expose` (cad-ref-004 ruling 1).
#[test]
fn an_interface_is_resolved_at_the_tip_and_a_later_cut_can_lose_it() {
    // exposed before the counterbore that opens the bore out to Ø50, all through
    let opened = format!(
        "{HOUSING}{BORE}xy sketch wider :at 60 mm\n  60 mm 40 mm at Ø50 mm circle\nend-sketch\nwider through pocket :as opened\n"
    );
    let o = build(&opened, &dir("interfaces-tip-lost"));
    assert_eq!(o.status(), Status::Failed, "{:?}", o.problems());
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    let [lost] = problems.as_slice() else {
        panic!("{problems:?}");
    };
    assert_eq!(lost.kind.code(), "C0050");
    assert!(
        matches!(&lost.kind, ProblemKind::InterfaceLost { interface, detail }
            if interface == "bore" && detail.starts_with("lost: ")),
        "{lost:?}"
    );
    // at the `expose`, on the line after the housing
    let expose_line = u32::try_from(HOUSING.lines().count() + 1).expect("a line number");
    assert_eq!(lost.loc.line, expose_line, "{lost:?}");
    let bore = interface(&o, "bore");
    assert!(!bore.resolved, "{bore:?}");
    assert!(bore.resolution.starts_with("lost: "), "{bore:?}");
    // a later cut that leaves the bore alone: still resolved, at the tip
    let o = build(
        &format!(
            "{HOUSING}{BORE}{TOP}xy sketch dowel :at 60 mm\n  10 mm 40 mm at Ø6 mm circle\nend-sketch\ndowel 10 mm to-depth pocket :as pin\n"
        ),
        &dir("interfaces-tip-kept"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert!(interface(&o, "bore").resolved, "{:?}", o.interfaces());
    // the top has a hole in it now, but it is one face still, at the tip
    let top = interface(&o, "top");
    assert!(top.resolved, "{top:?}");
}

/// An interface Ambiguous at the tip is an error too (ruling 4 on
/// cad-ref-005): a slot across the whole top, cut after `top` was exposed,
/// leaves the top two faces, and a claim names one thing. C0054 at the
/// `expose`; the build fails, as it does for Lost.
#[test]
fn an_interface_ambiguous_at_the_tip_fails_the_build() {
    let block = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\n";
    let slot = "xy sketch slot :at 60 mm\n  -10 mm 30 mm at 140 mm 20 mm rect\nend-sketch\nslot 10 mm to-depth pocket :as groove\n";
    let o = build(
        &format!("{block}{TOP}{slot}"),
        &dir("interfaces-tip-ambiguous"),
    );
    assert_eq!(o.status(), Status::Failed, "{:?}", o.problems());
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    let [split] = problems.as_slice() else {
        panic!("{problems:?}");
    };
    assert_eq!(split.kind.code(), "C0054");
    assert!(
        matches!(&split.kind, ProblemKind::InterfaceAmbiguous { interface, detail }
            if interface == "top" && detail.starts_with("ambiguous: ")),
        "{split:?}"
    );
    assert_eq!(split.loc.line, 5, "{split:?}");
    let top = interface(&o, "top");
    assert!(!top.resolved, "{top:?}");
}
