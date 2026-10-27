//! Law 12: incompleteness is a valid state. A value given as `?` is a typed
//! unknown: the source still checks, the board holds a query where it is, and
//! `build` builds what is determined and reports the rest pending, not failed.
//! A `tbd` part offers interfaces and is pending wherever it is asked.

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
    outcome::{Outcome, Source, Status},
};
use cad_vocab::api::{
    check::{NamedWhy, ProblemKind, check},
    lexicon::Lexicon,
};
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");

/// The dressed housing with the diameter of its bore not given.
fn open_bore() -> String {
    let src = HOUSING.replace("centre-of Ø40 mm circle", "centre-of Ø? mm circle");
    assert_ne!(src, HOUSING);
    src
}

fn interface<'a>(o: &'a Outcome, name: &str) -> &'a cad_engine::api::outcome::InterfaceFacts {
    o.interfaces()
        .iter()
        .find(|i| i.name == name)
        .unwrap_or_else(|| panic!("{name}: {:?}", o.interfaces()))
}

#[test]
fn the_housing_with_its_bore_open_checks_clean_with_one_query() {
    let r = check(&open_bore(), &Lexicon::base().expect("lexicon"));
    assert!(r.is_clean(), "{:?}", r.problems());
    assert_eq!(r.unpredicted(), 0);
    let [q] = r.queries() else {
        panic!("{:?}", r.queries());
    };
    assert_eq!(
        (q.node.as_str(), q.missing.as_str(), q.kind),
        (
            "centre",
            "the diameter of circle 1 in sketch `centre`",
            "diameter"
        )
    );
    // every later step is built on the bore, and every interface is claimed at the tip
    assert_eq!(
        q.blocks,
        [
            "bored", "holes", "corners", "lead-in", "bore", "top", "feet", "bottom"
        ]
    );
    assert_eq!(q.fills, ["Ø<n> mm"]);
    assert_eq!((q.loc.line, q.loc.col), (7, 26));
}

#[test]
fn the_housing_with_its_bore_open_builds_the_block_and_holds_the_rest() {
    let o = build(&open_bore(), &dir("holes-bore"));
    assert_eq!(
        o.status(),
        Status::Partial,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert!(o.failures().is_empty());
    // upstream of the first pending step: built and verified
    let built: Vec<(&str, Source)> = o
        .features()
        .iter()
        .map(|f| (f.label.as_str(), f.source))
        .collect();
    assert_eq!(built, [("block", Source::Predicted)]);
    let k = o.kernel().expect("kernel facts");
    assert!((k.volume - 576000.0).abs() < 1e-3, "{}", k.volume);
    // the bore is pending with its query, and so is its interface
    let [q] = o.queries() else {
        panic!("{:?}", o.queries());
    };
    assert_eq!(q.missing, "the diameter of circle 1 in sketch `centre`");
    let bore = interface(&o, "bore");
    assert!(!bore.resolved);
    assert_eq!(
        bore.resolution,
        "pending: the diameter of circle 1 in sketch `centre` (`centre`)"
    );
    assert!(o.interfaces().iter().all(|i| !i.resolved));
    // filled in, it is the dressed housing
    let o = build(HOUSING, &dir("holes-bore-filled"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.queries().is_empty());
    let v = o.kernel().expect("kernel facts").volume;
    assert!((v - 487186.5705).abs() < 1e-3, "{v}");
}

/// Downstream symbolic carry (cad-ref-004 ruling 2), on the housing with its
/// bore's diameter open. The bore is a through hole whatever its diameter while
/// it stays strictly inside the top (Ø < 80 mm, the room from the top's centre
/// to its edge), so its delta is carried; the bolt holes clear the bore at that
/// bound, so theirs is too, and the corners' fillets are clear of it. What
/// depends on the diameter waits: the lead-in on the bore's rim, and the
/// bore's own interface. Nothing past the `?` is built until it is given.
#[test]
fn the_housing_with_its_bore_open_predicts_the_bolt_holes_and_holds_what_the_diameter_decides() {
    let o = build(&open_bore(), &dir("holes-bore-carried"));
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let state = |name: &str| {
        let b = o.board();
        let id = b.find(name).expect(name);
        b.feature_state(id, b.cursor_after(name).expect(name))
            .cloned()
    };
    let filled = build(HOUSING, &dir("holes-bore-carried-filled"));
    assert_eq!(filled.status(), Status::Built, "{:?}", filled.failures());
    let facts = |name: &str| {
        filled
            .features()
            .iter()
            .find(|f| f.label == name)
            .map(|f| f.facts)
            .expect(name)
    };
    // carried: the same counts the kernel gives once the diameter is 40
    for name in ["bored", "holes", "corners"] {
        assert_eq!(
            state(name),
            Some(cad_board::api::board::FeatureState::Built(facts(name))),
            "{name}"
        );
    }
    assert_eq!(
        state("lead-in"),
        Some(cad_board::api::board::FeatureState::Unpredicted(
            cad_board::api::ledger::Gap::NeedsValue
        ))
    );
    let [q] = o.queries() else {
        panic!("{:?}", o.queries());
    };
    assert_eq!(
        q.holds_while,
        ["Ø < 80 mm, so `bored` stays strictly inside the face it enters"]
    );
    // nothing past the `?` is built: the block alone
    assert_eq!(
        o.features()
            .iter()
            .map(|f| f.label.as_str())
            .collect::<Vec<_>>(),
        ["block"]
    );
    // a bolt hole the bore could reach at its bound is not carried: it needs the value
    let near = open_bore().replace("20 mm 15 mm at Ø8 mm circle", "30 mm 30 mm at Ø8 mm circle");
    let o = build(&near, &dir("holes-bore-near"));
    let b = o.board();
    let holes = b.find("holes").expect("holes");
    assert_eq!(
        b.feature_state(holes, b.cursor_after("holes").expect("cursor")),
        Some(&cad_board::api::board::FeatureState::Unpredicted(
            cad_board::api::ledger::Gap::NeedsValue
        ))
    );
}

/// The block, and a bearing cap not yet designed that offers its bore.
const WITH_A_CAP: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\ntbd part :as bearing-cap\nbearing-cap expose :kind bore :nominal Ø40 mm :as cap-bore\n";

#[test]
fn a_tbd_part_offers_interfaces_and_is_pending_wherever_it_is_asked() {
    let r = check(WITH_A_CAP, &Lexicon::base().expect("lexicon"));
    assert!(r.is_clean(), "{:?}", r.problems());
    let [q] = r.queries() else {
        panic!("{:?}", r.queries());
    };
    assert_eq!(
        (q.node.as_str(), q.kind, q.blocks.as_slice()),
        ("bearing-cap", "part", &["cap-bore".to_owned()][..])
    );
    assert!(q.fills.iter().any(|w| w == "sketch"), "{:?}", q.fills);
    // the part's own history is all determined and built, but the design is
    // not whole while the cap is tbd: Partial (cad-ref-004 ruling 4)
    let o = build(WITH_A_CAP, &dir("holes-tbd"));
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    assert!(o.failures().is_empty());
    assert_eq!(
        o.features()
            .iter()
            .map(|f| f.label.as_str())
            .collect::<Vec<_>>(),
        ["block"]
    );
    assert_eq!(o.queries().len(), 1);
    let cap = interface(&o, "cap-bore");
    assert!(!cap.resolved);
    assert_eq!(
        (cap.kind, cap.nominal, cap.reference.as_str()),
        ("bore", Some(40.0), "bearing-cap (tbd)")
    );
    assert!(
        cap.resolution.starts_with("pending: the part itself"),
        "{cap:?}"
    );
    // a tbd part offers kind, nominal and fit (ruling 5 on cad-asm-002), and every
    // slot a made site of its kind takes (cad-core-023 S1): a bore takes no count
    let r = check(
        &WITH_A_CAP.replace(":nominal Ø40 mm", ":nominal Ø40 mm :fit H7"),
        &Lexicon::base().expect("lexicon"),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = check(
        &WITH_A_CAP.replace(":nominal Ø40 mm", ":nominal Ø40 mm :count 4"),
        &Lexicon::base().expect("lexicon"),
    );
    assert!(
        r.problems().iter().any(|p| matches!(
            &p.kind,
            ProblemKind::NamedValue { key, why: NamedWhy::Unknown, .. } if key == "count"
        )),
        "{:?}",
        r.problems()
    );
    // it stands in for a part, and nothing else
    let r = check("tbd gearbox :as g\n", &Lexicon::base().expect("lexicon"));
    assert_eq!(r.problems()[0].kind.code(), "C0049", "{:?}", r.problems());
}
