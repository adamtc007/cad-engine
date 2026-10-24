//! An assembly's re-exposed interface stands with the instance's resolution
//! (cad-core-004 OQ6, ruled 2026-10-24): `cap-2 interface top expose` is
//! resolved where the cap's own build resolved its `top`, and a placeholder's
//! interface exposed outward is pending, its question; never "unresolved",
//! which the register counted it as.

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

use cad_board::api::{
    core::{Ops, Standing},
    select::RefId,
};
use cad_engine::api::{
    build::build_file,
    outcome::{Outcome, Status},
};
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// Each reference exposed from an instance, with where it stands.
fn exposed(o: &Outcome) -> Vec<(String, Option<Standing>, String)> {
    let b = o.board();
    b.iter::<RefId>()
        .into_iter()
        .filter(|r| b.describe_ref(*r).ends_with("(exposed)"))
        .map(|r| (b.describe_ref(r), b.standing(r), b.describe_resolution(r)))
        .collect()
}

#[test]
fn a_made_parts_interface_exposed_outward_stands_as_its_part_resolved_it() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("exposed-made");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        examples().join("bearing-cap.cad"),
        dir.join("bearing-cap.cad"),
    )
    .unwrap();
    std::fs::write(
        dir.join("capped.cad"),
        "part \"bearing-cap.cad\" :as cap\ncap instance :as cap-2\ncap-2 ground\ncap-2 interface top expose :kind face :as base\n",
    )
    .unwrap();
    let o = build_file(&dir.join("capped.cad"), &dir.join("out"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_eq!(
        exposed(&o),
        [(
            "cap-2 (exposed)".to_owned(),
            Some(Standing::Resolved),
            "exposed from `cap-2`: resolved in its part's own build".to_owned()
        )]
    );
    // counted as it stands
    assert_eq!(o.liveness().lost, 0);
    let t = o.outline("capped").unwrap();
    assert_eq!(
        t.at("base").and_then(|e| e.standing()),
        Some(Standing::Resolved)
    );
}

#[test]
fn a_placeholders_interface_exposed_outward_is_pending() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("exposed-tbd");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("held.cad"),
        "tbd part :as spindle :envelope Ø50 mm 300 mm\nspindle expose :kind journal :nominal Ø40 mm :as journal\nspindle instance :as spindle-1\nspindle-1 ground\nspindle-1 interface journal expose :kind journal :as drive\n",
    )
    .unwrap();
    let o = build_file(&dir.join("held.cad"), &dir.join("out"));
    assert_ne!(o.status(), Status::Failed, "{:?}", o.failures());
    let e = exposed(&o);
    assert_eq!(e.len(), 1, "{e:?}");
    assert_eq!(e[0].1, Some(Standing::Pending), "{e:?}");
}
