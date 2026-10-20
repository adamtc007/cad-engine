//! Interfaces (layer 7): `expose` offers faces or edges as a mating site of a
//! kind, with a nominal size and an ISO 286 class; the interface resolves to
//! topology inside the part through its reference, and the topology is checked
//! against the kind and the size.

use cad_engine::api::{Failure, Outcome, Status, build};
use cad_vocab::api::{Lexicon, ProblemKind, check};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

/// The housing: the block, its Ø40 bore, four Ø8 bolt holes on 80 × 50 in one pocket.
const HOUSING: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bored\nxy sketch bolts :at 60 mm\n  20 mm 15 mm at Ø8 mm circle\n  100 mm 15 mm at Ø8 mm circle\n  20 mm 65 mm at Ø8 mm circle\n  100 mm 65 mm at Ø8 mm circle\nend-sketch\nbolts through pocket :as holes\n";

const BORE: &str = "bored walls-of expose :kind bore :nominal Ø40 mm :fit H7 :as bore\n";
const TOP: &str = "block top-of expose :kind face :as top\n";
const FEET: &str = "holes walls-of expose :kind bolt-circle :nominal Ø8 mm :count 4 off :across 80 mm :by 50 mm :as feet\n";

fn interface<'a>(o: &'a Outcome, name: &str) -> &'a cad_engine::api::InterfaceFacts {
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
    assert_eq!((feet.kind, feet.nominal), ("bolt-circle", Some(8.0)));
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
