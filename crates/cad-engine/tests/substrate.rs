//! The runtime schema level of substrate change detection (V&S "Substrate
//! change detection"): a build reports the substrate it stood on in its
//! header, and refuses (SubstrateDrift) when the installed FreeCAD's schema
//! is not the pinned one for a type the design touches, or its version has
//! none pinned. The pinned schemas are pointed elsewhere by the environment,
//! which a test cannot set for itself without unsafe code: so the refusals run
//! in a child of this binary, given the variable, and `the_child` does nothing
//! unless it is that child.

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
    outcome::{Failure, Status},
};
use std::path::{Path, PathBuf};
use std::process::Command;

const PLATE: &str = include_str!("../../../examples/plate.cad");

fn out() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("target/engine-out/substrate")
}

/// Run `the_child` in a child of this binary, the pins in `pins`, expecting `case`.
fn child(case: &str, pins: &Path) {
    let status = Command::new(std::env::current_exe().expect("this binary"))
        .args(["--exact", "the_child", "--nocapture"])
        .env("CAD_SUBSTRATE_DIR", pins)
        .env("CAD_SUBSTRATE_CASE", case)
        .status()
        .expect("the child runs");
    assert!(status.success(), "the child for {case} failed");
}

#[test]
fn a_build_reports_its_substrate_and_refuses_one_that_is_not_pinned() {
    let o = build(PLATE, &out().join("pinned"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let s = o
        .kernel()
        .and_then(|k| k.substrate.clone())
        .expect("the header");
    assert_eq!((s.kernel.as_str(), s.occt.as_str()), ("1.1.4", "7.8.1"));
    assert_eq!((s.set_hash.len(), s.schema.len()), (16, 16), "{s:?}");
    assert_ne!(s.set_hash, s.schema, "two hashes over two sets");
    assert!(s.pinned.ends_with("substrate/1.1.4.json"), "{s:?}");
    assert!(s.drift.is_empty() && s.chain_drift.is_empty(), "{s:?}");

    // the pinned schema as committed, with the pocket's `Type` values moved
    // and the pad's `Length` taken out: the plate touches both, and the
    // binary's own `Length` is then a property the pin does not have
    let pinned = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../substrate/1.1.4.json"),
    )
    .expect("the pinned schema");
    let (head, pad) = pinned
        .split_once("\"PartDesign::Pad\": {")
        .expect("the pad in the pinned schema");
    let tampered = format!(
        "{head}\"PartDesign::Pad\": {{{}",
        pad.replacen("   \"Length\": \"App::PropertyLength\",\n", "", 1)
    )
    .replace("ThroughAll, UpToFirst", "Through, UpToFirst");
    assert_ne!(tampered, pinned);
    let pins = out().join("tampered-pins");
    std::fs::create_dir_all(&pins).expect("dir");
    std::fs::write(pins.join("1.1.4.json"), tampered).expect("write");
    child("tampered", &pins);
    // a property the lowering never sets, moved: the chain level, reported and
    // the build goes on (a pad's `Refine`, taken out of the pin)
    let (head, pad) = pinned
        .split_once("\"PartDesign::Pad\": {")
        .expect("the pad in the pinned schema");
    let chain = format!(
        "{head}\"PartDesign::Pad\": {{{}",
        pad.replacen("   \"Refine\": \"App::PropertyBool\",\n", "", 1)
    );
    assert_ne!(chain, pinned);
    let pins = out().join("chain-pins");
    std::fs::create_dir_all(&pins).expect("dir");
    std::fs::write(pins.join("1.1.4.json"), chain).expect("write");
    child("chain", &pins);
    // a version with nothing pinned is refused by that alone
    let none = out().join("no-pins");
    std::fs::create_dir_all(&none).expect("dir");
    let _ = std::fs::remove_file(none.join("1.1.4.json"));
    child("unpinned", &none);
}

#[test]
fn the_child() {
    let Ok(case) = std::env::var("CAD_SUBSTRATE_CASE") else {
        return;
    };
    let o = build(PLATE, &out().join(&case));
    if case == "chain" {
        assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
        let s = o
            .kernel()
            .and_then(|k| k.substrate.clone())
            .expect("the header");
        assert!(s.drift.is_empty(), "{s:?}");
        assert!(
            s.chain_drift
                .iter()
                .any(|d| d == "PartDesign::Pad.Refine: new (App::PropertyBool)"),
            "{:?}",
            s.chain_drift
        );
        return;
    }
    assert_eq!(o.status(), Status::Failed);
    let [Failure::SubstrateDrift(drift)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    match case.as_str() {
        "tampered" => {
            assert!(
                drift
                    .iter()
                    .any(|d| d.starts_with("PartDesign::Pocket.Type: ")),
                "{drift:?}"
            );
            assert!(
                drift
                    .iter()
                    .any(|d| d == "PartDesign::Pad.Length: new (App::PropertyLength)"),
                "{drift:?}"
            );
        }
        "unpinned" => assert!(drift[0].contains("has no pinned schema"), "{drift:?}"),
        other => panic!("no such case: {other}"),
    }
    eprintln!("{case}: {drift:#?}");
}
